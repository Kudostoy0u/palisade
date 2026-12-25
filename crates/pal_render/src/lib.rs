//! The renderer. See docs/DESIGN.md; the graphics system behind it is in gpu/, nothing else here names one.
//!
//! **Start with** [`Renderer`] ([`Renderer::render`] draws one `FrameScene`), [`RenderSettings`] (scale, upscaler, limits), [`RenderStats`] (what the
//! last frame cost). Shaders are in `src/shaders/`.
//!
//! **Not here:** knowledge of the match: whatever is drawn comes in the `FrameScene`, and pal_app fills that.
//!
//! Frame graph (one command list up to bloom, a second for the window's picture):
//!   shadow cascades (far ones amortised) + overhead sky-visibility map -> amortised cloud dome (compute)
//!   -> single tile pass: G-buffer (memoryless), decals, deferred sun/sky/fog, point lights
//!   -> half-res GTAO -> composite + water, glass, squall, holograms, particles -> temporal upscale -> bloom -> grade + UI at native res.
mod assets;
mod cull;
mod frame;
mod gpu;
mod hulls;
#[cfg(target_os = "macos")] mod in_use;
#[cfg(target_os = "macos")] pub use in_use::InUse;
mod light;
mod scaler;
mod slim;
mod trace;
mod post;
use assets::*;
use bytemuck::{Pod, Zeroable};
use cull::*;
use frame::*;
use gpu::*;
use scaler::Scaler;
use pal_core::{glam::*, material::{MaterialTextures, MATS, M_CUTOUT}, scene::*, *};
use rayon::prelude::*;
use std::sync::Arc;
use std::time::Instant;

pub struct RenderInit<'a> { pub reg: &'a MeshRegistry, pub materials: &'a MaterialTextures, pub fx_atlas: &'a Image, pub font: (u32, u32, &'a [u8]), pub icons: &'a Image, pub items: &'a Image }
/// `passes` are GPU milliseconds per [`PASS_NAMES`] entry; `gpu_ms` is the whole frame. `scale` is the current internal resolution scale.
#[derive(Clone, Copy, Debug, Default)]
pub struct RenderStats { pub gpu_ms: f32, pub cpu_ms: f32, pub draws: u32, pub tris: u64, pub scale: f32, pub passes: [f32; 12] }
/// What one finished frame cost on the GPU, straight from its timestamps (nothing smoothed). `interval_ms`: since the previous frame ended; frames back
/// to back, this is the price of a frame. `busy_ms`: time in which only this frame can have kept the GPU busy, so waiting for the CPU does not count.
/// `vert`/`frag` per [`PASS_NAMES`] entry; passes overlap on this GPU, so they add up to more than the frame. Compute passes are in `vert`.
#[derive(Clone, Copy, Default, Debug)]
pub struct FrameCost { /// `Renderer::frame_id` of the frame
    pub id: u64, pub end: f64, pub interval_ms: f32, pub busy_ms: f32, pub vert: [f32; 12], pub frag: [f32; 12] }
/// Parts of the frame that [`Renderer::leave_out`] can skip, to measure what they cost. Bit = position.
pub const PARTS: [&str; 21] = ["grass", "shadows", "static", "cutout", "terrain", "ao", "clouds", "skyvis", "moving", "transparent", "lights", "decals", "ui", "bloom", "water", "squall", "metalfx", "new_final", "new_ao", "new_lens", "hidden"];
/// Place of `new_lens` in [`PARTS`]: left out, spheres decide what touches the cone around the player.
const NEW_LENS: u32 = 19;
/// Place of `hidden` in [`PARTS`]: left out, what stands behind walls and hills is drawn as well.
const HIDDEN: u32 = 20;
/// Triangles by average size on screen (or in the shadow map): under 0.25 px, 1, 4, 16, above. `off_edge`: of objects smaller than two shadow texels.
#[derive(Clone, Copy, Default, Debug)]
pub struct GeoRow { pub view: u32, pub mesh: u32, pub lod: u32, pub still: bool, pub count: u32, pub tris: u64, pub cutout: u64, pub size: [u64; 5], pub off_edge: u64 }
/// Leaving out what stands behind walls and hills is OFF; `PAL_HIDE_BEHIND_WALLS=1` in the environment turns it on.
/// It is right in every picture, but saves less than it costs on the processor: docs/MEASURED.md, with the condition for its return.
fn show_hidden() -> u32 { (std::env::var_os("PAL_HIDE_BEHIND_WALLS").is_none() as u32) << HIDDEN }
/// macOS: 0 nominal, 1 fair, 2 serious, 3 critical.
pub fn thermal_state() -> i32 { gpu::thermal_level() }
const VIEWS: usize = 6 + FAR_MAPS; // lists of things to draw: camera, four cascades, sky visibility, dynamic things of the far cascades
pub const PASS_NAMES: [&str; 12] = ["shadow0", "shadow1", "shadow2", "shadow3", "skyvis", "clouds", "gbuffer+light", "ao", "transparent", "upscale", "bloom", "final+ui"];
#[derive(Clone, Copy, Debug)]
pub struct RenderSettings { /// internal resolution scale (upper limit when `dynamic`)
    pub scale: f32, pub dynamic: bool, /// kept for compatibility: the scaler now reacts to frame completion (see scaler.rs)
    pub target_ms: f32, /// 0 off, 1 low, 2 medium, 3 high
    pub shadows: u8, /// blade density 0..1
    pub grass: f32 }
impl Default for RenderSettings { fn default() -> Self { RenderSettings { scale: 0.67, dynamic: true, target_ms: 11.0, shadows: 3, grass: 1.0 } } }

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
struct GTile { o: [f32; 2], n: f32, segs: f32 }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
struct DecU { r: [[f32; 4]; 3], color: [f32; 4], misc: [f32; 4] }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
struct CloudU { org: [u32; 2], ext: [u32; 2], time: f32, dim: f32, pad: [f32; 2] }

const CLOUD_DIM: u32 = 1536;
/// Three dome maps: two shown (crossfading), one being marched a few rows per frame.
struct Clouds { tex: Vec<Tex>, row: u32, time: f32, ready: bool }

const GRASS_LODS: [(u32, f32); 3] = [(7, 16.0), (5, 36.0), (3, 76.0)];
const GRASS_BLADES: [u32; 3] = [640, 384, 144];
fn blades(n: u32, k: f32) -> u32 { (n as f32 * k).round() as u32 }
struct Pipes { post: post::Post, r: Vec<Rps>, clouds: Cps, /// the same for staged light
    clouds_staged: Cps, ao: Cps, blur: Cps, taa: Cps, down: Cps, up: Cps, expo: Cps }
#[repr(usize)] #[derive(Clone, Copy)]
enum P { Terrain = 24, TerrainShadow, Grass, Decal, Light, PLight, Comp, Water, Storm, Part, Final, Ui, /// one per Kind
    Glass, Holo = 39, HoloK, /// (Dyn, Skin) x (plain, fx)
    Hero, WaterPlain = 45 }
fn geo(kind: Kind, cut: bool, fx: bool) -> usize { kind as usize * 4 + cut as usize * 2 + fx as usize }
fn geo_shadow(kind: Kind, cut: bool) -> usize { 12 + kind as usize * 2 + cut as usize }

fn build_pipes(g: &Gpu) -> Result<Pipes, String> {
    let sh = Shaders::new(g)?;
    let z = Some(Fmt::Depth32f); let zs = Some(Fmt::Depth16); let gb = GBUF.to_vec(); let tr = vec![HDR, Fmt::R8]; let fin = vec![WindowSurface::FORMAT];
    let k = |kind: Kind, cut: bool, fx: bool| vec![(0, kind != Kind::Static), (1, kind == Kind::Skin), (2, cut), (3, fx)]; let mut p: Vec<Pso> = vec![];
    let mk = |module, vs, fs, consts, color: &Vec<Fmt>, depth, blend, label| Pso { module, vs, fs, consts, color: color.clone(), depth, blend, label }; let kinds = [Kind::Static, Kind::Dyn, Kind::Skin];
    for kd in kinds { for cut in [false, true] { for fx in [false, true] { p.push(mk(Module::Mesh, "mesh_vs", Some("mesh_fs"), k(kd, cut, fx), &gb, z, Blend::Off, "mesh")) } } }
    for kd in kinds { for cut in [false, true] { p.push(mk(Module::Mesh, "shadow_vs", if cut { Some("shadow_fs") } else { None }, k(kd, cut, false), &vec![], zs, Blend::Off, "mesh shadow")) } }
    while p.len() < P::Terrain as usize { let c = p[0].clone(); p.push(c) }
    p.push(mk(Module::Terrain, "terrain_vs", Some("terrain_fs"), vec![], &gb, z, Blend::Off, "terrain")); p.push(mk(Module::Terrain, "terrain_shadow_vs", None, vec![], &vec![], zs, Blend::Off, "terrain shadow")); p.push(mk(Module::Terrain, "grass_vs", Some("grass_fs"), vec![], &gb, z, Blend::Off, "grass")); p.push(mk(Module::Terrain, "decal_vs", Some("decal_fs"), vec![], &gb, z, Blend::Off, "decal"));
    p.push(mk(Module::Light, "fs_vs", Some("light_fs"), vec![], &gb, z, Blend::Off, "light")); p.push(mk(Module::Light, "plight_vs", Some("plight_fs"), vec![], &gb, z, Blend::Off, "point light"));
    p.push(mk(Module::Trans, "fs_vs", Some("comp_fs"), vec![], &tr, z, Blend::Off, "composite")); p.push(mk(Module::Trans, "water_vs", Some("water_fs"), vec![], &tr, z, Blend::Off, "water")); p.push(mk(Module::Trans, "storm_vs", Some("storm_fs"), vec![], &tr, z, Blend::Premul, "squall")); p.push(mk(Module::Trans, "part_vs", Some("part_fs"), vec![], &tr, z, Blend::Premul, "particles"));
    p.push(mk(Module::Post, "fs_vs", Some("final_fs"), vec![], &fin, None, Blend::Off, "final")); p.push(mk(Module::Post, "ui_vs", Some("ui_fs"), vec![], &fin, None, Blend::Alpha, "ui"));
    for kd in kinds { p.push(mk(Module::Mesh, "mesh_vs", Some("glass_fs"), k(kd, false, false), &tr, z, Blend::Premul, "glass")) } for kd in [Kind::Dyn, Kind::Skin] { p.push(mk(Module::Mesh, "mesh_vs", Some("holo_fs"), k(kd, false, true), &tr, z, Blend::Premul, "hologram")) }
    for kd in [Kind::Dyn, Kind::Skin] { for fx in [false, true] { let mut c = k(kd, false, fx); c.push((4, true)); p.push(mk(Module::Mesh, "mesh_vs", Some("mesh_fs"), c, &gb, z, Blend::Off, "hero mesh")) } }
    p.push(mk(Module::Trans, "water_vs", Some("water_fs"), vec![(8, true)], &tr, z, Blend::Off, "plain water")); debug_assert_eq!(p.len(), P::WaterPlain as usize + 1);
    let (r, c) = rayon::join(|| p.par_iter().map(|p| sh.pipeline(g, p)).collect::<Result<Vec<_>, _>>(), || [(Module::Sky, "clouds_cs"), (Module::Light, "ao_cs"), (Module::Light, "ao_blur_cs"), (Module::Post, "taa_cs"), (Module::Post, "bloom_down_cs"), (Module::Post, "bloom_up_cs"), (Module::Post, "expo_cs"), (Module::SkyStaged, "clouds_cs")].par_iter().map(|(m, n)| sh.compute(g, *m, n, &[(10, *m == Module::SkyStaged)])).collect::<Result<Vec<_>, _>>());
    let c = c?; Ok(Pipes { post: post::Post::new(g, &sh)?, r: r?, clouds: c[0].clone(), ao: c[1].clone(), blur: c[2].clone(), taa: c[3].clone(), down: c[4].clone(), up: c[5].clone(), expo: c[6].clone(), clouds_staged: c[7].clone() })
}

/// Splat layers in shader order (LAYER in terrain.metal)
const GROUND: [Mat; 8] = [Mat::Grass, Mat::Meadow, Mat::Dirt, Mat::Sand, Mat::Rock, Mat::Snow, Mat::Asphalt, Mat::Farmland];
/// Lists of one frame, kept so that a frame allocates nothing once they have grown to the size of the scene.
#[derive(Default)]
struct Scratch { dynr: Vec<DynObj>, insts: Vec<Instance>, nodes: [Vec<NodeU>; 6], tiles: [Vec<GTile>; 3], order: Vec<u32>, parts: Vec<Particle>, decs: Vec<DecU>, near: Vec<(f32, u32)>, pl: Vec<[f32; 8]> }
pub struct Renderer {
    scratch: Scratch,
    trace: trace::Trace, movers: Vec<(Vec2, Vec2, bool)>, g: Gpu, surface: WindowSurface, win_size: (u32, u32), pipes: Pipes, meshes: Meshes, mats: Buf, alb: Tex, nrm: Tex, /// 2K array for what players see close up
    hi: Option<(Tex, Tex)>, slot: Vec<u8>, noise: Tex, wnm: Tex, vol: Tex, atlas: Tex, ui_tex: [Tex; 8], grass_ib: Buf, grass_first: [u32; 3], patch_ib: Buf,
    shadow: Tex, top: Tex, clouds: Clouds, world: Option<World>, win: Option<Targets>, off: Option<Targets>, ring: Ring, sync: Arc<Sync>, timers: Timers, tick: usize, casc: Vec<Cascade>, lists: Vec<List>, /// what stands behind walls, see pal_core::hidden
    solid: Vec<Vec<hidden::Face>>, hidden: hidden::Hidden, settings: RenderSettings, scale: f32, stats: RenderStats, metalfx: bool, early: bool, took: Option<bool>, pub init_ms: f32,
    /// last GPU-side error, if any (validation, OOM); rendering continues
    pub last_error: Option<String>, /// light of the last frame of a match or a staged scene
    lit: SceneLight, expo: Buf, scaler: Scaler, /// what `Sync::progress` said at the latest look
    seen: (f64, u64, f64), #[doc(hidden)] pub dbg: [f32; 2],
    /// render object classes instead of colour (see light.metal); for the look check only
    #[doc(hidden)] pub mask: bool,
    heroes: std::collections::HashMap<u32, Hero>, lod_hero: std::collections::HashMap<u32, u32>, /// 0 scene, 1 portrait, 2 portrait coverage
    studio: u8, sent: u64, slot_seq: [Option<(u64, u64)>; FRAMES], covered: f64, prev_end: f64, costs: Option<Vec<FrameCost>>, off_parts: u32, tune: Tuning, /// wait for the display; shortest time between two pictures in seconds (0 = none); frame time the automatic resolution aims at
    vsync: bool, spacing: f64, want_ms: f32, /// (frame, when it was shown) since the last `take_shown`; None = not measured
    shown: Option<Shown>, /// picture for the next frame, taken early by `wait_ready`
    next: Option<Picture>,
}
// SAFETY: the graphics objects in gpu/ may be used from any thread; the renderer is only ever driven through &mut self.
unsafe impl Send for Renderer {}
enum Dst { Window, Offscreen }

impl Renderer {
    pub fn new(init: &RenderInit) -> Result<Renderer, String> { Renderer::with_quality(init, &Tuning::default()) }
    /// As [`Self::new`] for a given quality. Texture size is fixed from here on; everything else can change later through [`Self::set_quality`].
    pub fn with_quality(init: &RenderInit, tune: &Tuning) -> Result<Renderer, String> { let small = if tune.half_textures { half_materials(init.materials) } else { None }; let mut r = Renderer::build(&RenderInit { materials: small.as_ref().unwrap_or(init.materials), ..*init })?; r.tune.half_textures = tune.half_textures; r.set_quality(tune); Ok(r) }
    /// Take over another set of quality values. Costs a few milliseconds when something changed, nothing otherwise.
    pub fn set_quality(&mut self, t: &Tuning) {
        let t = Tuning { half_textures: self.tune.half_textures, shadow_res: t.shadow_res.clamp(512, 4096), shadow_taps: t.shadow_taps.clamp(1, 12), blades: t.blades.clamp(0.1, Tuning::BLADES_MAX), lights: t.lights.min(32), cloud_rows: [1, 2, 3, 4, 6, 8, 12, 16].into_iter().rev().find(|r| *r <= t.cloud_rows).unwrap_or(1), ..*t }; if t == self.tune { return } let was = std::mem::replace(&mut self.tune, t);
        if t.shadow_res != was.shadow_res { self.sync.drain(); match self.g.tex(TexDesc::new(t.shadow_res, t.shadow_res, Fmt::Depth16).rt().layers((RADII.len() + FAR_MAPS) as u32), "shadow cascades") { Ok(x) => { self.shadow = x; self.casc.iter_mut().for_each(|c| c.valid = false) } Err(e) => { self.tune.shadow_res = was.shadow_res; self.last_error = Some(e) } } }
        if t.lod != was.lod { self.meshes.tab.set_detail(t.lod) } if t.cloud_rows != was.cloud_rows { self.clouds.ready = false }
        self.use_metalfx(t.metalfx && std::env::var_os("PAL_NO_METALFX").is_none());
    }
    /// The quality in use.
    pub fn quality(&self) -> Tuning { self.tune }
    /// When pictures reach the display: with its refresh or as soon as they are done, and at most `limit` a second (0 = as many as it shows).
    /// The automatic resolution then aims at that rate.
    pub fn set_pacing(&mut self, vsync: bool, limit: f32, refresh: f32) {
        if vsync != self.vsync { self.vsync = vsync; self.surface.set_vsync(vsync) } let limit = if limit.is_finite() && limit >= 1.0 { limit } else { 0.0 };
        self.spacing = if limit > 0.0 && (!vsync || limit < refresh - 1.0) { 1.0 / limit as f64 } else { 0.0 }; self.want_ms = scaler::wanted_ms(vsync, limit, refresh);
    }
    fn build(init: &RenderInit) -> Result<Renderer, String> {
        let t0 = Instant::now(); let g = Gpu::new()?;
        // shader compilation and noise synthesis dominate; do both off to the side of the uploads
        let (pipes, rest) = rayon::join(|| build_pipes(&g), || -> Result<_, String> { Ok(()) }); let pipes = pipes?; rest?;
        let (noise, wnm, vol) = assets::noise(&g)?; let meshes = Meshes::new(&g, init.reg)?; let (alb, nrm) = material_textures(&g, init.materials)?;
        let white = image(&g, &Image { w: 1, h: 1, px: vec![[255; 4]] }, false, 1, "white")?; let ui_tex = [white.clone(), font(&g, init.font)?, image(&g, init.icons, false, 1, "icons")?, image(&g, init.items, false, 4, "items")?, white.clone(), white.clone(), white.clone(), white];
        let surface = WindowSurface::new(&g);
        let mut ib: Vec<u32> = vec![]; let mut grass_first = [0; 3]; for (l, (v, _)) in GRASS_LODS.iter().enumerate() { grass_first[l] = ib.len() as u32; for b in 0..blades(GRASS_BLADES[l], Tuning::BLADES_MAX) { let o = b * v; let rows = (v - 1) / 2; for r in 0..rows - 1 { let a = o + r * 2; ib.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]) } let a = o + (rows - 1) * 2; ib.extend([a, a + 1, o + v - 1]) } }
        let n = PATCH as u32; let mut pb: Vec<u32> = vec![]; for y in 0..n { for x in 0..n { let a = y * (n + 1) + x; let (b, c, d) = (a + 1, a + n + 1, a + n + 2); pb.extend([a, d, b, a, c, d]) } }
        let shadow = g.tex(TexDesc::new(Tuning::default().shadow_res, Tuning::default().shadow_res, Fmt::Depth16).rt().layers((RADII.len() + FAR_MAPS) as u32), "shadow cascades")?; let top = g.tex(TexDesc::new(TOP_RES, TOP_RES, Fmt::Depth16).rt(), "sky visibility")?;
        let ctex = (0..3).map(|_| g.tex(TexDesc::new(CLOUD_DIM, CLOUD_DIM, HDR).rw(), "cloud dome")).collect::<Result<_, _>>()?;
        // as `tune` below says: `set_quality` does nothing while the wanted values equal it
        let metalfx = Tuning::default().metalfx && std::env::var_os("PAL_NO_METALFX").is_none();
        Ok(Renderer { trace: Default::default(), movers: vec![], scratch: Scratch::default(), shown: None, next: None, early: false, surface, win_size: (0, 0), pipes, mats: g.buf_with(&mat_table(&[]), "materials")?, hi: None, slot: vec![], expo: g.buf_with(&[[1.0f32, 0.0, 1.0, 0.0]], "eye adaptation")?, alb, nrm, noise, wnm, vol, atlas: image(&g, init.fx_atlas, true, 5, "fx atlas")?, ui_tex, grass_ib: g.buf_with(&ib, "grass indices")?, grass_first, patch_ib: g.buf_with(&pb, "patch indices")?, shadow, top, clouds: Clouds { tex: ctex, row: 0, time: 0.0, ready: false }, world: None, win: None, off: None, ring: Ring::new(&g, 8 << 20)?, sync: Arc::new(Sync::default()), timers: Timers::new(&g), tick: 0, casc: vec![Cascade::default(); 5], lists: (0..VIEWS).map(|_| List::default()).collect(), solid: vec![], hidden: Default::default(), settings: RenderSettings::default(), scale: 0.67, stats: RenderStats::default(), metalfx, took: None, init_ms: t0.elapsed().as_secs_f32() * 1000.0, last_error: None, lit: SceneLight::day(), scaler: Scaler::default(), seen: (0.0, 0, 0.0), mask: false, heroes: Default::default(), lod_hero: Default::default(), studio: 0, tune: Tuning::default(), vsync: true, spacing: 0.0, want_ms: 1000.0 / 60.0, dbg: [1.0, 1.0], sent: 0, slot_seq: [None; FRAMES], covered: 0.0, prev_end: 0.0, costs: None, off_parts: show_hidden() | match std::env::var("PAL_PASSES").as_deref() { Ok("old") => 0b11 << 17, Ok("old_final") => 1 << 17, Ok("old_ao") => 1 << 18, Ok("old_lens") => 1 << NEW_LENS, _ => 0 }, meshes, g })
    }
    /// For the window: a pointer to what it shows (on the Mac the layer of the view).
    pub fn layer(&self) -> *mut std::ffi::c_void { self.surface.raw() }
    pub fn resize(&mut self, w: u32, h: u32) { let s = (w.max(16), h.max(16)); if s != self.win_size { self.win_size = s; self.next = None; self.surface.resize(s.0, s.1); self.sync.drain(); self.win = None } }
    /// The solid parts of all meshes, by mesh number (`pal_core::hidden::load`). Call before `set_world`; without them nothing is left out.
    pub fn set_solid(&mut self, faces: Vec<Vec<hidden::Face>>) { self.solid = faces }
    pub fn set_world(&mut self, w: Arc<WorldData>) { self.sync.drain(); self.world = None; match World::new(&self.g, &self.meshes, &self.solid, w) { Ok(w) => { self.ui_tex[UiTex::Map as usize] = w.map.clone(); self.world = Some(w) } Err(e) => { eprintln!("pal_render: set_world: {e}"); self.last_error = Some(e) } } self.casc.iter_mut().for_each(|c| c.valid = false); self.reset_history() }
    /// A picture of the loading screen into `UiTex::PictureA` or `PictureB`; `None` gives the memory back.
    pub fn set_ui_picture(&mut self, tex: UiTex, picture: Option<&Image>) -> Result<(), String> {
        if !matches!(tex, UiTex::PictureA | UiTex::PictureB | UiTex::Wares) {
            return Err(format!("{tex:?} is not a picture"));
        }
        let new = match picture {
            Some(picture) if tex == UiTex::Wares => image(&self.g, picture, false, 4, "wares")?, // shown smaller than drawn
            Some(picture) => image(&self.g, picture, false, 1, "loading picture")?,
            None => self.ui_tex[UiTex::None as usize].clone(),
        };
        self.sync.drain();
        self.ui_tex[tex as usize] = new;
        Ok(())
    }
    /// Hide destroyed objects / restore; index into WorldData.objects.
    pub fn set_object_visible(&mut self, i: u32, v: bool) { if let Some(w) = &mut self.world { if let Some(&s) = w.slot.get(i as usize) { if let Some(x) = w.vis.visible.get_mut(s as usize) { *x = v; w.vis.walls.set_visible(s, v) } } } }
    /// Make every world object visible again (new match).
    pub fn show_all_objects(&mut self) { if let Some(w) = &mut self.world { w.vis.visible.fill(true); w.vis.walls.show_all() } }
    pub fn settings(&mut self) -> &mut RenderSettings { &mut self.settings }
    pub fn stats(&self) -> RenderStats { self.stats }
    /// Keep the cost of every frame from now on (`true`) or stop. `take_costs` hands them over in the order they were drawn.
    #[doc(hidden)] pub fn log_costs(&mut self, on: bool) { self.sync.drain(); for k in 0..FRAMES { self.collect((self.tick + k) % FRAMES) } self.costs = on.then(|| Vec::with_capacity(4096)) }
    /// Waits for the GPU, then returns every frame since the last call.
    #[doc(hidden)] pub fn take_costs(&mut self) -> Vec<FrameCost> { self.sync.drain(); for k in 0..FRAMES { self.collect((self.tick + k) % FRAMES) } self.costs.as_mut().map(std::mem::take).unwrap_or_default() }
    /// The frames finished so far, without waiting for the GPU: for long runs in a window.
    #[doc(hidden)] pub fn ready_costs(&mut self) -> Vec<FrameCost> { self.costs.as_mut().map(|c| std::mem::replace(c, Vec::with_capacity(4096))).unwrap_or_default() }
    /// Time (ms) between the ends of the latest frames (up to 255): the price of a frame when they are drawn back to back.
    #[doc(hidden)] pub fn intervals(&self) -> Vec<f32> { self.sync.ends().windows(2).map(|w| ((w[1] - w[0]) * 1e3) as f32).collect() }
    /// What the latest frame drew, one row per view (0 camera, 1..=4 cascades, 5 sky visibility, 6 and 7 the dynamic things of cascades 2 and 3), mesh LOD and kind.
    #[doc(hidden)] pub fn geometry(&self, h: f32, fov_y: f32, cam: Vec3) -> Vec<GeoRow> {
        let mut out = vec![]; let tab = &self.meshes.tab; let px = h * 0.5 / (fov_y * 0.5).tan(); let vis = self.world.as_ref().map(|w| &w.vis);
        for (view, l) in self.lists.iter().enumerate() { for r in &l.runs { let g = &tab.lods[r.lod as usize]; let Some(mesh) = tab.table.iter().position(|m| (m.lod0..m.lod0 + m.lods).contains(&r.lod)) else { continue }; let m = &tab.table[mesh];
            let per: u32 = g.count.iter().sum::<u32>() / 3; let mut row = GeoRow { view: view as u32, mesh: mesh as u32, lod: r.lod - m.lod0, still: r.kind == Kind::Static, count: r.count, tris: per as u64 * r.count as u64, cutout: g.count[1] as u64 / 3 * r.count as u64, ..Default::default() };
            // Average size of a triangle on screen: half the surface faces away, and a mesh fills roughly half of the circle around it.
            if let (Kind::Static, Some(v)) = (r.kind, vis) { for e in l.entries.iter().skip(r.base as usize).take(r.count as usize) { if let Some(o) = v.objs.get((e & 0x3f_ffff) as usize) { let k = if view == 0 { px / o.c.distance(cam).max(o.r) } else if view < 5 { self.tune.shadow_res as f32 * 0.5 / RADII[view - 1] } else { continue }; let a = std::f32::consts::PI * (o.r * k).powi(2) * 0.5 / (per as f32 * 0.5).max(1.0); let i = if a < 0.25 { 0 } else if a < 1.0 { 1 } else if a < 4.0 { 2 } else if a < 16.0 { 3 } else { 4 }; row.size[i] += per as u64; row.off_edge += (view > 0 && !self.lists[0].entries.is_empty() && o.r * k < 1.0) as u64 * per as u64 } } } out.push(row) } } out
    }
    /// Bits of [`PARTS`] that are not drawn. For measuring only.
    #[doc(hidden)] pub fn leave_out(&mut self, parts: u32) { self.off_parts = parts; let fx = self.tune.metalfx && parts >> 16 & 1 == 0 && std::env::var_os("PAL_NO_METALFX").is_none(); self.use_metalfx(fx) }
    /// Read back, not wished: is the switch on, and was the picture of the latest frame in the layer taken by `wait_ready` (None: no such frame yet)?
    #[doc(hidden)] pub fn order_now(&self) -> (bool, Option<bool>) { (self.early, self.took) }
    /// Read the timestamps of the finished frame that used this slot.
    fn collect(&mut self, slot: usize) {
        self.timers.resolve(slot, 0b1001_0101_1111); let Some((id, sp)) = self.slot_seq[slot].take().and_then(|(q, id)| Some((id, self.sync.span(q)?))) else { return };
        let mut c = FrameCost { id, end: sp[3], interval_ms: if self.prev_end > 0.0 { ((sp[3] - self.prev_end) * 1e3) as f32 } else { 0.0 }, ..Default::default() }; self.prev_end = sp[3];
        for (a, b) in [(sp[0], sp[1]), (sp[2], sp[3])] { c.busy_ms += ((b - a.max(self.covered)).max(0.0) * 1e3) as f32; self.covered = self.covered.max(b) }
        let Some(v) = &mut self.costs else { return }; let r = &self.timers.raw; let d = |a: f64, b: f64| if a > 0.0 && b > a && b - a < 200.0 { (b - a) as f32 } else { 0.0 };
        for p in 0..12 { c.vert[p] = d(r[p][0], r[p][1]); c.frag[p] = d(r[p][2], r[p][3]) } c.vert[9] = d(r[8][3], r[10][0]); v.push(c)
    }
    fn reset_history(&mut self) { for t in [&mut self.win, &mut self.off].into_iter().flatten() { t.fresh = true } }

    /// Number of the newest frame given to `render`.
    pub fn frame_id(&self) -> u64 { self.tick as u64 }
    /// Record when frames appear on the display (seconds, 0 = never shown). For the latency benchmark.
    pub fn track_shown(&mut self) { self.shown = Some(Default::default()) }
    pub fn take_shown(&self) -> Vec<(u64, f64)> { self.shown.as_ref().map_or(vec![], |q| std::mem::take(&mut *q.lock().unwrap_or_else(|e| e.into_inner()))) }
    /// Switch for `wait_ready`. Off until a full match in the window has shown that it causes no late pictures.
    pub fn set_early_wait(&mut self, on: bool) { self.early = on }
    /// Wait here, not inside `render`, until the next frame can be drawn at once. Call it after `render`, before new input is collected:
    /// the next frame then shows input that is one refresh younger. Does nothing unless `set_early_wait(true)`.
    pub fn wait_ready(&mut self) { if !self.early || self.win_size.0 == 0 || self.next.is_some() { return } self.sync.wait_free(); self.next = pool(|| self.surface.acquire()) }
    /// Render and present in the window.
    pub fn render(&mut self, s: &FrameScene) {
        if self.win_size.0 == 0 { return } self.dynamic_scale();
        let need = self.settings.scale.clamp(0.34, 1.0); let stale = self.win.as_ref().map_or(true, |t| (t.aw as f32 / t.w as f32 - need).abs() > 0.012); if stale { self.sync.drain(); self.win = None; match Targets::new(&self.g, self.win_size.0, self.win_size.1, need, false, self.metalfx) { Ok(t) => self.win = Some(t), Err(e) => { self.last_error = Some(e); return } } }
        if let Some(mut t) = self.win.take() { if let Err(e) = self.frame(s, &mut t, Dst::Window) { self.last_error = Some(e) } self.win = Some(t) }
    }
    /// One frame into a persistent offscreen target (benchmarks, motion tests). History carries over between calls of equal size.
    pub fn render_offscreen(&mut self, s: &FrameScene, w: u32, h: u32) {
        let hi = self.settings.scale.clamp(0.34, 1.0); if self.settings.dynamic { self.dynamic_scale() } else { self.scale = hi } let stale = self.off.as_ref().map_or(true, |t| t.w != w.max(16) || t.h != h.max(16) || (t.aw as f32 / t.w as f32 - hi).abs() > 0.012); if stale { self.sync.drain(); self.off = None; match Targets::new(&self.g, w, h, hi, true, self.metalfx) { Ok(t) => self.off = Some(t), Err(e) => { eprintln!("pal_render: {e}"); self.last_error = Some(e); return } } }
        if let Some(mut t) = self.off.take() { if let Err(e) = self.frame(s, &mut t, Dst::Offscreen) { eprintln!("pal_render: {e}"); self.last_error = Some(e) } self.off = Some(t) }
    }
    /// Read back the last offscreen frame.
    pub fn read_offscreen(&mut self) -> Image {
        self.sync.drain(); let Some(t) = &self.off else { return Image::new(1, 1) }; let Some(out) = &t.out else { return Image::new(1, 1) }; let mut im = Image::new(t.w, t.h);
        match self.g.read(out, t.w, t.h) { Ok(px) => for (d, s) in im.px.iter_mut().zip(&px) { *d = [s[2], s[1], s[0], 255] }, Err(e) => self.last_error = Some(e) } im
    }
    /// Render to an image, no window needed (tests, screenshots). Runs enough frames for temporal convergence.
    pub fn capture(&mut self, s: &FrameScene, w: u32, h: u32) -> Image { let dynamic = std::mem::replace(&mut self.settings.dynamic, false); let im = self.capture_fixed(s, w, h); self.settings.dynamic = dynamic; im }
    fn capture_fixed(&mut self, s: &FrameScene, w: u32, h: u32) -> Image {
        let mut s = s.clone(); for i in &mut s.instances { i.1.prev = i.1.xform } for i in &mut s.skinned { i.inst.prev = i.inst.xform } s.prev_bones = s.bones.clone(); s.dt = 0.0; s.cut = true; for _ in 0..40 { self.render_offscreen(&s, w, h); s.cut = false } self.read_offscreen()
    }
    /// Two-resolution materials (`pal_textures::build_material_set`), replacing the ones given to `new`. To avoid uploading twice, pass `base` to `new`
    /// and call this before the first frame. On an error the renderer keeps what it had.
    pub fn set_materials(&mut self, hi: &MaterialTextures, base: &MaterialTextures, slot: &[u8]) -> Result<(), String> {
        for m in MATS { let s = *slot.get(m.mat as usize).ok_or_else(|| format!("materials: no slot for {}", m.name))?; let (top, l) = (s & 128 != 0, (s & 127) as u32); if l >= if top { hi.layers } else { base.layers } { return Err(format!("materials: layer of {} out of range", m.name)) }
            if top && m.flags & M_CUTOUT != 0 { return Err(format!("materials: cutout {} must be in the 1K array (shadows sample it there)", m.name)) } if !top && GROUND.contains(&m.mat) { return Err(format!("materials: ground layer {} must be in the 2K array", m.name)) } }
        let small = if self.tune.half_textures { half_materials(base).zip(half_materials(hi)) } else { None }; let (base, hi) = small.as_ref().map_or((base, hi), |s| (&s.0, &s.1)); let b = material_textures(&self.g, base)?; let h = material_textures(&self.g, hi)?; let t = self.g.buf_with(&mat_table(slot), "materials")?; self.sync.drain(); (self.alb, self.nrm) = b; self.hi = Some(h); self.mats = t; self.slot = slot.to_vec(); Ok(())
    }
    /// Gives meshes their own textures, replacing earlier sets of the same name. A bad set is skipped (its mesh keeps the shared materials) and reported.
    pub fn set_hero(&mut self, reg: &MeshRegistry, sets: &[pal_core::hero::HeroSet]) -> Result<(), String> {
        let mut bad = vec![]; for s in sets { let Some((id, m)) = reg.get(&s.name).and_then(|id| self.meshes.tab.table.get(id.0 as usize).map(|m| (id.0, *m))) else { bad.push(format!("hero '{}': no such mesh", s.name)); continue };
            let small = if self.tune.half_textures { half_hero(s) } else { None }; match hero(&self.g, small.as_ref().unwrap_or(s)) { Ok(h) => { self.lod_hero.retain(|_, v| *v != id); for i in 0..s.lods.clamp(1, m.lods.max(1)) { self.lod_hero.insert(m.lod0 + i, id); }
                for n in &s.also { if let Some(m2) = reg.get(n).and_then(|x| self.meshes.tab.table.get(x.0 as usize)) { for i in 0..s.lods.clamp(1, m2.lods.max(1)) { self.lod_hero.insert(m2.lod0 + i, id); } } } // same textures, other body
                self.heroes.insert(id, h); } Err(e) => bad.push(e) } }
        if bad.is_empty() { Ok(()) } else { Err(bad.join("; ")) }
    }
    /// MetalFX or the built-in temporal upscaler; for comparing them.
    #[doc(hidden)] pub fn use_metalfx(&mut self, on: bool) { if self.metalfx != on { self.sync.drain(); self.metalfx = on; self.off = None; self.win = None } }
    /// The next picture without a window starts from nothing: no earlier frames, the first jitter, a new sky. Two equal scenes then give two equal pictures.
    #[doc(hidden)]
    pub fn restart(&mut self) {
        self.sync.drain();
        self.off = None;
        (self.clouds.row, self.clouds.ready) = (0, false);
    }
    /// GPU bytes held by hero textures.
    pub fn hero_bytes(&self) -> usize { self.heroes.values().map(|h| h.bytes).sum() }
    /// Studio picture on a transparent background (straight alpha): `s` holds only the subject, near the origin, and its camera. The key light comes
    /// from 41 degrees up, `key_yaw` radians to the camera's left. Blocks for some tens of milliseconds: call it while loading.
    pub fn portrait(&mut self, s: &FrameScene, key_yaw: f32, w: u32, h: u32) -> Image {
        let (w, h) = (w.clamp(16, 4096), h.clamp(16, 4096)); let f = s.cam.rot * Vec3::NEG_Z; let sun = sun_dir(); let turn = Quat::from_rotation_y((-sun.x).atan2(-sun.z) - (f.x).atan2(f.z) + key_yaw); let q = Mat4::from_quat(turn);
        let mut s = s.clone(); s.cam.pos = turn * s.cam.pos; s.cam.rot = turn * s.cam.rot; for i in &mut s.instances { i.1.xform = q * i.1.xform } for i in &mut s.skinned { i.inst.xform = q * i.inst.xform } for l in &mut s.lights { l.pos = turn * l.pos } s.storm = None; s.ui = UiDrawList::default(); s.decals.clear();
        let (world, scale) = (self.world.take(), std::mem::replace(&mut self.settings.scale, 1.0)); self.studio = 1; let mut im = self.capture(&s, w, h); self.studio = 2; s.particles.clear(); let mk = self.capture(&s, w, h); self.studio = 0; self.world = world; self.settings.scale = scale;
        // edge pixels were filtered against black: take their colour from the nearest solid neighbour
        let src = im.px.clone(); let at = |i: usize| mk.px.get(i).map_or(0, |p| p[0]); for y in 0..h as i32 { for x in 0..w as i32 { let i = (y * w as i32 + x) as usize; let a = at(i); if a < 250 && a > 0 { let mut b = (i32::MAX, i); for dy in -2..=2 { for dx in -2..=2 { let (u, v) = (x + dx, y + dy); if u < 0 || v < 0 || u >= w as i32 || v >= h as i32 { continue } let j = (v * w as i32 + u) as usize; if at(j) >= 250 && dx * dx + dy * dy < b.0 { b = (dx * dx + dy * dy, j) } } } if let (Some(o), Some(c)) = (im.px.get_mut(i), src.get(b.1)) { *o = *c } } if let Some(o) = im.px.get_mut(i) { o[3] = a } } }
        im
    }
    /// (exposure, average luminance, target): for tuning tools
    #[doc(hidden)] pub fn exposure(&self) -> [f32; 4] { self.sync.drain(); let mut o = [0f32; 4]; read_buf(&self.expo, &mut o); o }
    fn dynamic_scale(&mut self) {
        let hi = self.settings.scale.clamp(0.34, 1.0); let now = self.sync.progress(); let was = std::mem::replace(&mut self.seen, now); let n = now.1.saturating_sub(was.1);
        self.scaler.limit(hi);
        if !self.settings.dynamic { self.scaler = Scaler::at(hi) } else if n > 0 && was.1 > 0 { self.scaler.seen(self.want_ms, ((now.0 - was.0) * 1e3) as f32, ((now.2 - was.2) * 1e3) as f32, n as u32, hi); }
        self.scale = self.scaler.scale.min(hi);
    }

    /// Portraits keep the day: their sun is turned by the camera.
    fn light(&self, s: &FrameScene) -> SceneLight { light::of(if self.studio > 0 { None } else { s.light }) }
    fn uniforms(&self, s: &FrameScene, t: &Targets, rw: u32, rh: u32, cut: bool) -> FrameU {
        let c = &s.cam; let asp = t.w as f32 / t.h as f32; let p = c.proj(asp); let v = c.view(); let n = (8.0 / self.scale.max(0.34).powi(2)).ceil() as u32; let i = t.frame % n.clamp(8, 64) + 1; let (jx, jy) = (halton(i, 2) - 0.5, halton(i, 3) - 0.5); let jn = vec2(jx * 2.0 / rw as f32, -jy * 2.0 / rh as f32); // pixels right/down
        let j = Mat4::from_translation(vec3(jn.x, jn.y, 0.0)); let vp_nj = p * v; let ty = (c.fov_y * 0.5).tan(); let (r, u, f) = (c.rot * Vec3::X, c.rot * Vec3::Y, c.fwd()); let pt = if cut { s.time } else { t.prev_time };
        let (mut storm, mut out) = (Vec4::ZERO, 0.0); if let Some(z) = s.storm { storm = vec4(z.center.x, z.center.y, z.radius.max(0.5), if z.active { s.storm_opacity.unwrap_or(1.0) } else { 0.0 }); if z.active { out = { let p = s.storm_focus.unwrap_or(c.pos); let d = vec2(p.x,p.z).distance(z.center) - z.radius; if d > 0.0 { 0.45 + 0.55 * pal_core::math::smoothstep(0.,2.,d) } else { 0.0 } } } }
        let l = self.light(s); let terr = self.world.as_ref().map_or(vec4(-1e5, -1e5, 1.0, 2.0), |w| { let h = &w.data.terrain.hf; vec4(h.origin.x, h.origin.y, 1.0 / h.spacing, h.n as f32) }); let q = self.settings.shadows; let dim = 1.0 - 0.45 * out;
        let mut u_ = FrameU { vp: j * vp_nj, vp_nj, prev_vp: if cut { vp_nj } else { t.prev_vp }, view: v, cam: c.pos.extend(s.time), cam_r: (r * ty * asp).extend(0.0), cam_u: (u * ty).extend(0.0), cam_f: f.extend(if s.thermal { pal_core::math::smoothstep(0.35, 1.0, s.scope) } else { 0.0 }), prev_cam: if cut { c.pos } else { t.prev_cam }.extend(pt), size: vec4(rw as f32, rh as f32, 1.0 / rw as f32, 1.0 / rh as f32), alloc: vec4(t.aw as f32, t.ah as f32, 1.0 / t.aw as f32, 1.0 / t.ah as f32),
            jit: vec4(jn.x, jn.y, (rw as f32 / t.w as f32).log2() - 0.35, (t.frame % 4096) as f32), sun: l.dir.extend(c.near), sun_col: (l.sun * dim).extend(0.0), amb_sky: (l.sky * (1.0 - 0.25 * out)).extend(0.0), amb_hor: vec4(0.0, 0.0, 0.0, 1.32 * (1.0 - 0.3 * out)), amb_gnd: (l.ground * dim).extend(0.0),
            fog: vec4(l.haze_density, 0.0035, match self.studio { 1 => -1.0, 2 => 2.0, _ => self.mask as u32 as f32 }, out), storm, terr, wind: vec4(0.83, 0.557, 1.0 + 0.9 * out, 0.0), misc: vec4(self.clouds.row as f32 / CLOUD_DIM as f32, s.lights.len().min(self.tune.lights as usize) as f32, 1.0, if q >= 3 { self.tune.shadow_taps as f32 } else if q == 2 { 5.0 } else { 3.0 }), grass: vec4(self.settings.grass.clamp(0.0, 1.5), GRASS_LODS[2].1, self.tune.blades, 1.0 / self.tune.blades), out_size: vec4(t.w as f32, t.h as f32, 1.0 / t.w as f32, 1.0 / t.h as f32), csm: [Mat4::IDENTITY; 5], csm_p: [Vec4::ZERO; 5], near: vec4(s.clear, s.open, light::unlit(&l), s.girth), holes: s.holes, movers: [UVec4::ZERO; FAR_MAPS * 8], sky: light::SkyU::new(&l) };
        for (i, k) in self.casc.iter().enumerate() { u_.csm[i] = k.tex; let r = match i { 0 => 2.6, 1 => 1.9, 2 => 1.5, 3 => 1.3, _ => 2.6 / 104.0 }; u_.csm_p[i] = vec4(k.texel, k.depth.max(1.0), (k.valid && q > 0) as u32 as f32, r) } u_
    }

    fn frame(&mut self, s: &FrameScene, t: &mut Targets, dst: Dst) -> Result<(), String> {
        let sync = self.sync.clone(); sync.acquire(); let r = pool(|| self.frame_inner(s, t, dst)); if let Err(e) = &r { sync.abort(); return Err(e.clone()) } r
    }
    /// Plants bend away from everybody (on foot or at the wheel) who moves close to the ground.
    fn bend(&mut self, s: &FrameScene, cut: bool) -> bool {
        let Some(w) = self.world.as_ref() else { return false }; if cut && s.dt > 0.0 { self.trace.clear() } /* a still picture (`capture`) starts with a cut too, but its time stands still: it must show the trail that is there */ let hf = &w.data.terrain.hf; let eye = vec2(s.cam.pos.x, s.cam.pos.z);
        self.movers.clear(); for k in &s.movers { if k.pos.is_finite() && k.vel.is_finite() && (k.pos.y - hf.height(k.pos.x, k.pos.z)).abs() < 1.2 { self.movers.push((vec2(k.pos.x, k.pos.z), vec2(k.vel.x, k.vel.z), k.vehicle)) } }
        for p in &s.pushes { if (p.pos.y - hf.height(p.pos.x, p.pos.z)).abs() < 0.8 * p.radius + 0.5 { self.trace.push(*p) } }
        self.trace.step(eye, s.dt, &self.movers)
    }
    fn frame_inner(&mut self, s: &FrameScene, t: &mut Targets, dst: Dst) -> Result<(), String> {
        let t0 = Instant::now(); let g = self.g.clone(); let slot = self.tick % FRAMES; self.tick += 1; self.collect(slot); let off_parts = self.off_parts; let has = move |k: u32| off_parts >> k & 1 == 0; let mut blocked = 0.0f32; if let Some(e) = self.sync.take_error() { self.last_error = Some(e) }
        let cut = s.cut || t.fresh; let bent = self.bend(s, cut); let (rw, rh) = (((t.w as f32 * self.scale).round() as u32).clamp(8, t.aw), ((t.h as f32 * self.scale).round() as u32).clamp(8, t.ah)); let cam = s.cam;
        // cascades: the nearest every frame; of the others only the world is amortised, their dynamic things have layers of their own.
        // The second costs most (leaves), so it has the odd frames alone and the others share the even ones
        let sun = self.light(s); if self.studio == 0 { if light::jumped(&self.lit, &sun) { self.casc.iter_mut().for_each(|c| c.valid = false); self.clouds.ready = false } self.lit = sun }
        let n = t.frame; let lod = |i: usize| match i { 0 => true, 1 => n % 2 == 1, 2 => n % 2 == 0, 3 => n % 4 == 2, _ => n % 8 == 4 }; let mut live = [false; VIEWS - 1]; for i in 0..5 { if self.settings.shadows == 0 { self.casc[i].valid = false; continue } if cut || !self.casc[i].valid || lod(i) { self.casc[i] = cascade_to(i, &cam, self.tune.shadow_res, sun.dir); live[i] = true } }
        // dynamic objects
        let tab = &self.meshes.tab.table; let mut sc = std::mem::take(&mut self.scratch); let Scratch { dynr, insts, nodes, tiles, order, parts, decs, near, pl } = &mut sc; dynr.clear(); insts.clear(); for n in nodes.iter_mut() { n.clear() } for t in tiles.iter_mut() { t.clear() } order.clear(); parts.clear(); decs.clear(); near.clear(); pl.clear();
        for (m, i) in &s.instances { add_inst(tab, insts, dynr, *m, i, None) } for k in &s.skinned { if (k.bone_base + k.bone_count) as usize <= s.bones.len() { add_inst(tab, insts, dynr, k.mesh, &k.inst, Some(k.bone_base)) } }
        // visibility for all views in parallel
        let mut views = [View::OFF; VIEWS]; views[0] = View::camera(&cam, t.w as f32 / t.h as f32); t.swap = if cut { 0.0 } else { cull::swap_band(t.swap, cam.pos.distance(t.prev_cam), s.dt) }; views[0].swap = t.swap; views[0].lens_by_sphere = !has(NEW_LENS); views[0].dt = if cut { 0.0 } else { s.dt }; views[0].hole = s.holes[2]; if s.open > 0.0 { views[0].lens = Some((cam.pos, cam.pos + cam.fwd() * s.clear - cam.rot * Vec3::X * 0.34, s.open)) } for i in 0..5 { if live[i] { views[i + 1] = View { take: match i { 4 => Take::Still, i if i >= FIRST_FAR => Take::World, _ => Take::All }, ..self.casc[i].view.unwrap_or(View::OFF) } } }
        for k in 0..FAR_MAPS { let c = &self.casc[FIRST_FAR + k]; if c.valid { views[6 + k] = View { take: Take::Dynamic, ..c.view.unwrap_or(View::OFF) } } }
        let zoom = (cam.fov_y * 0.5).tan() / 0.514; let world = self.world.as_ref(); let (tabs, wv) = (&self.meshes.tab, world.map(|w| &w.vis)); let zoom = zoom.min(1.15);
        // what stands behind walls and hills is left out of the camera's view; a hidden house still throws its shadow
        // (not while the view passes through a house wall: what stands behind that wall is then seen)
        let height = |w: &World| w.data.terrain.hf.height(cam.pos.x, cam.pos.z);
        let through = s.holes[2].w > 0.0;
        let skip = (has(HIDDEN) && !through).then_some(world).flatten().map(|w| (&w.vis, height(w)));
        let (rest, hidden) = (&views, &mut self.hidden);
        let list = |i: usize, l: &mut List, hidden: Option<&hidden::Hidden>| l.build(&rest[i], cam.pos, zoom, tabs, wv, hidden, dynr);
        if let Some((camera, others)) = self.lists.split_first_mut() {
            let (lod, aspect) = (self.tune.lod.clamp(0.25, 1.0), t.w as f32 / t.h as f32);
            // the look into the depth picture runs beside the lists of the shadows, not before them
            rayon::join(
                || {
                    if let Some((vis, height)) = skip {
                        let ty = (cam.fov_y * 0.5).tan();
                        let open = vec2(ty * aspect, ty);
                        hidden.look(&vis.walls, (&vis.hills, height), cam.pos, cam.rot, open, zoom / lod, rest[0].lens);
                    }
                    list(0, camera, skip.is_some().then_some(&*hidden))
                },
                || others.par_iter_mut().enumerate().for_each(|(i, l)| list(i + 1, l, None)),
            );
        }
        if let Some(w) = world { for (i, v) in views.iter().enumerate() { if v.on && i < 5 { w.terrain_nodes(cam.pos, &|a, b| v.aabb(a, b), &mut nodes[i]) } } }
        if let (Some(w), true) = (world, self.settings.grass > 0.01 && has(0)) { grass_tiles(w, cam.pos, &views[0], tiles) }
        // ring data
        let sz = std::mem::size_of::<Instance>(); let need = 65536 + insts.len() * sz + (s.bones.len() * 2) * 64 + self.lists.iter().map(|l| l.entries.len() * 4 + 512).sum::<usize>() + nodes.iter().map(|n| n.len() * 16 + 512).sum::<usize>() + tiles.iter().map(|n| n.len() * 16 + 512).sum::<usize>() + s.particles.len() * 64 + trace::N * trace::N * 8 + s.decals.len() * 80 + s.ui.verts.len() * std::mem::size_of::<UiVertex>() + 4096;
        self.ring.begin(&g, slot, need)?; let mut u = self.uniforms(s, t, rw, rh, cut); u.wind.w = bent as u32 as f32;
        for k in 0..FAR_MAPS { let l = &self.lists[6 + k]; live[5 + k] = !l.runs.is_empty(); for e in &l.entries { if let Some(o) = dynr.get((e & 0x3f_ffff) as usize) { mark_movers(&mut u.movers[k * 8..][..8], &self.casc[FIRST_FAR + k], self.tune.shadow_res, o.c, o.r) } } }
        let ring = &mut self.ring; let fu = ring.push(&[u]).off; let di = ring.push(insts).off; let bones = ring.push(&s.bones).off; let pb = ring.push(if s.prev_bones.len() == s.bones.len() && !cut { &s.prev_bones } else { &s.bones }).off;
        let tr = if bent { ring.push(self.trace.table()).off } else { fu }; let mut lo = [0usize; VIEWS]; for (o, l) in lo.iter_mut().zip(&self.lists) { *o = ring.push(&l.entries).off } let no: [usize; 6] = std::array::from_fn(|i| ring.push(&nodes[i]).off); let to: [usize; 3] = std::array::from_fn(|i| ring.push(&tiles[i]).off);
        order.extend(0..s.particles.len() as u32); let key = |i: u32| (Vec3::from(s.particles[i as usize].pos) - cam.pos).length_squared(); order.sort_unstable_by(|a, b| key(*b).total_cmp(&key(*a))); parts.extend(order.iter().map(|&i| s.particles[i as usize])); let po = ring.push(parts).off;
        decs.extend(s.decals.iter().filter(|d| views[0].sphere(d.pos, d.size) && d.pos.distance(cam.pos) < 120.0 * d.size.max(0.5)).map(decal)); let deo = ring.push(decs).off; near.extend(s.lights.iter().enumerate().filter(|(_, l)| views[0].sphere(l.pos, l.radius)).map(|(i, l)| (l.pos.distance(cam.pos) - l.radius, i as u32))); near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))); pl.extend(near.iter().take(self.tune.lights as usize).map(|n| { let l = &s.lights[n.1 as usize]; [l.pos.x, l.pos.y, l.pos.z, l.radius.max(0.05), l.color.x, l.color.y, l.color.z, 0.0] })); let plo = ring.push(pl).off;
        let uio = ring.push(&s.ui.verts).off; let wato = world.map(|w| ring.push(&w.water).off); let hullo = ring.push(&[hulls::HullU::new(&s.hulls, cam.pos)]).off; let rb = self.ring.buf().clone();

        // ---- encode ----
        let mut draws = 0u32; let mut tris = 0u64; let cb = g.commands("scene")?;
        let bind_geo = |e: &RenderPass, list: usize| { e.vb(0, &rb, fu); e.vb(2, &rb, lo[list]); if let Some(w) = world { e.vb(3, &w.inst, 0) } else { e.vb(3, &rb, di) } e.vb(4, &rb, di); e.vb(5, &self.meshes.skin, 0); e.vb(6, &rb, bones); e.vb(7, &rb, pb); e.vb(9, &rb, tr) };
        let dress = |r: &Run| -> Option<&Hero> { if r.kind == Kind::Static { return None } self.lod_hero.get(&r.lod).and_then(|m| self.heroes.get(m)) };
        let run = |e: &RenderPass, r: &Run, class: usize| -> u32 { let l = &self.meshes.tab.lods[r.lod as usize]; if l.count[class] == 0 { return 0 } e.vb(1, if l.skinned { &self.meshes.skin_vb } else { &self.meshes.vb }, 0); e.indexed(&self.meshes.ib, l.first[class], l.count[class], l.base_v, r.count, r.base); 1 };
        for i in 0..VIEWS - 1 { if !live[i] || !has(if i == 4 { 7 } else { 1 }) { continue } let mover = i > 4; let map = if mover { FIRST_FAR + i - 5 } else { i }; let slice = match i { 4 => 0, i if i > 4 => i - 1, _ => i };
            let target = Target { tex: if i == 4 { &self.top } else { &self.shadow }, layer: slice, load: Load::Clear(1.0), store: true }; let (label, timer) = if mover { ("shadow of dynamic things", None) } else { (PASS_NAMES[i], Some(i)) };
            let e = cb.render_pass(&PassDesc { label, color: &[], depth: Some(target), timer }, &mut self.timers, slot)?; e.depth(Depth::Shadow); e.depth_clamp(); e.depth_bias(1.0, 1.6, 0.02);
            bind_geo(&e, i + 1); e.vbytes(8, &self.casc[map].vp); e.fb(1, &self.mats, 0); e.ft(0, &self.alb); let l = &self.lists[i + 1]; tris += l.tris; let mut cur = usize::MAX; let mut curc = 9;
            for class in 0..2 { for r in &l.runs { if self.meshes.tab.lods[r.lod as usize].count[class] == 0 { continue } let p = geo_shadow(r.kind, class == 1); if p != cur { cur = p; e.pipeline(&self.pipes.r[p]) } if class != curc { curc = class; e.cull(if class == 0 { Cull::Back } else { Cull::None }) } draws += run(&e, r, class) } }
            if let (Some(w), false) = (world, nodes.get(i + 1).is_none_or(|n| n.is_empty())) { e.pipeline(&self.pipes.r[P::TerrainShadow as usize]); e.cull(Cull::None); e.vb(1, &rb, no[i + 1]); e.vb(2, &w.heights, 0); let c = (PATCH * PATCH * 6) as u32; e.indexed(&self.patch_ib, 0, c, 0, nodes[i + 1].len() as u32, 0); draws += 1; tris += (c / 3) as u64 * nodes[i + 1].len() as u64 }
            e.end();
        }
        if has(6) { // clouds
            let rows = self.tune.cloud_rows; let pipe = if self.lit == SceneLight::day() { &self.pipes.clouds } else { &self.pipes.clouds_staged }; let c = &mut self.clouds; let e = cb.compute_pass("clouds", Some(5), &mut self.timers, slot)?; e.b(0, &rb, fu); e.t(0, &self.noise); e.t(1, &self.vol); let span = CLOUD_DIM as f32 / rows as f32 / 60.0;
            let go = |t: usize, row: u32, rows: u32, time: f32| { e.t(2, &c.tex[t]); e.bytes(1, &CloudU { org: [0, row], ext: [CLOUD_DIM, rows], time, dim: CLOUD_DIM as f32, pad: [0.0; 2] }); e.run(pipe, CLOUD_DIM, rows) };
            if !c.ready || (s.time - c.time).abs() > span * 8.0 { go(0, 0, CLOUD_DIM, s.time); go(1, 0, CLOUD_DIM, s.time + span); c.time = s.time + span * 2.0; c.row = 0; c.ready = true } go(2, c.row, rows, c.time); c.row += rows; if c.row >= CLOUD_DIM { c.row = 0; c.tex.rotate_left(1); c.time += span } e.end();
        }
        // nearest eight people part the grass
        let mut push = [[0f32; 4]; 8]; let mut far = [1600.0f32; 8]; for k in &s.skinned { let p = k.inst.xform.w_axis.truncate(); let d = p.distance_squared(s.cam.pos); let Some(i) = far.iter().position(|f| d < *f) else { continue }; far.copy_within(i..7, i + 1); push.copy_within(i..7, i + 1); far[i] = d; push[i] = [p.x, p.y, p.z, 0.62] }
        let clip = Rect { x: 0, y: 0, w: rw as usize, h: rh as usize };
        { // single tile pass: G-buffer, decals, lighting
            let c = |tex, store| Target { tex, layer: 0, load: Load::Clear(0.0), store }; let color = [c(&t.hdr, true), c(&t.alb, false), c(&t.nrm, false), c(&t.misc, false), c(&t.mot, true), c(&t.zc, true)];
            let e = cb.render_pass(&PassDesc { label: "gbuffer", color: &color, depth: Some(c(&t.depth, true)), timer: Some(6) }, &mut self.timers, slot)?; e.viewport(rw, rh); e.scissor(clip); e.depth(Depth::Write); bind_geo(&e, 0); e.fb(0, &rb, fu); e.fb(1, &self.mats, 0); let ground = self.hi.as_ref().map_or((&self.alb, &self.nrm), |h| (&h.0, &h.1)); e.ft(0, &self.alb); e.ft(1, &self.nrm); e.ft(14, ground.0); e.ft(15, ground.1); e.ft(2, &self.noise); e.ft(3, &self.shadow); match world { Some(w) => { e.fb(2, &w.heights, 0); e.ft(5, &w.spa); e.ft(7, &w.tint) } None => { e.fb(2, &self.mats, 0); e.ft(5, &self.noise); e.ft(7, &self.noise) } } e.ft(8, &self.top); e.ft(9, &self.clouds.tex[0]); e.ft(10, &self.clouds.tex[1]);
            let l = &self.lists[0]; tris += l.tris; let mut cur = usize::MAX; let mut geom = |class: usize| { e.cull(if class == 0 { Cull::Back } else { Cull::None }); for fx in [false, true] { for r in &l.runs { if r.holo || r.fx != fx || self.meshes.tab.lods[r.lod as usize].count[class] == 0 || !has(if class == 1 { 3 } else if r.kind == Kind::Static { 2 } else { 8 }) { continue } let h = if class == 0 { dress(r) } else { None }; let p = if h.is_some() { P::Hero as usize + (r.kind as usize - 1) * 2 + fx as usize } else { geo(r.kind, class == 1, fx) }; if p != cur { cur = p; e.pipeline(&self.pipes.r[p]) } if let Some(h) = h { for (k, t) in h.tex.iter().enumerate() { e.ft(11 + k, t) } e.fbytes(3, &[h.ways, 0, 0, 0]) } draws += run(&e, r, class) } } };
            geom(0);
            if let Some(w) = world { e.cull(Cull::Back); e.ft(0, ground.0); e.ft(1, ground.1); e.pipeline(&self.pipes.r[P::Terrain as usize]); e.vb(1, &rb, no[0]); e.vb(2, &w.heights, 0); e.ft(4, &w.nmap); e.ft(5, &w.spa); e.ft(6, &w.spb); e.ft(7, &w.tint); let c = (PATCH * PATCH * 6) as u32; if !nodes[0].is_empty() && has(4) { e.indexed(&self.patch_ib, 0, c, 0, nodes[0].len() as u32, 0); draws += 1; tris += (c / 3) as u64 * nodes[0].len() as u64 }
                e.cull(Cull::None); e.pipeline(&self.pipes.r[P::Grass as usize]); let lay = |m: Mat| self.slot.get(m as usize).map_or(m as u32, |s| (*s & 127) as u32); e.vbytes(8, &[lay(Mat::Grass), lay(Mat::Meadow), (mip_count(ground.0)).saturating_sub(4), 0]); e.vt(0, ground.0); e.vt(2, &self.noise); e.vt(4, &w.nmap); e.vt(5, &w.spa); e.vt(7, &w.tint); e.vbytes(4, &push); for k in 0..3 { if tiles[k].is_empty() { continue } let (v, b) = (GRASS_LODS[k].0, blades(GRASS_BLADES[k], self.tune.blades)); let c = b * ((v - 1) / 2 * 2 - 1) * 3; e.vb(1, &rb, to[k]); e.vbytes(3, &[k as u32, v]); e.indexed(&self.grass_ib, self.grass_first[k], c, 0, tiles[k].len() as u32, 0); draws += 1; tris += (c / 3) as u64 * tiles[k].len() as u64 }
                bind_geo(&e, 0); e.ft(0, &self.alb); e.ft(1, &self.nrm); cur = usize::MAX; }
            let mut geom = |class: usize| { e.cull(Cull::None); for fx in [false, true] { for r in &l.runs { if r.holo || r.fx != fx || self.meshes.tab.lods[r.lod as usize].count[class] == 0 || !has(if class == 1 { 3 } else if r.kind == Kind::Static { 2 } else { 8 }) { continue } let h = if class == 0 { dress(r) } else { None }; let p = if h.is_some() { P::Hero as usize + (r.kind as usize - 1) * 2 + fx as usize } else { geo(r.kind, class == 1, fx) }; if p != cur { cur = p; e.pipeline(&self.pipes.r[p]) } if let Some(h) = h { for (k, t) in h.tex.iter().enumerate() { e.ft(11 + k, t) } e.fbytes(3, &[h.ways, 0, 0, 0]) } draws += run(&e, r, class) } } }; geom(1);
            e.depth(Depth::Always); if !decs.is_empty() && has(11) { e.cull(Cull::Front); e.depth_clamp(); e.pipeline(&self.pipes.r[P::Decal as usize]); e.vb(1, &rb, deo); e.fb(1, &rb, deo); e.ft(0, &self.atlas); e.inst(36, decs.len(), 0); draws += 1 }
            e.cull(Cull::None); e.pipeline(&self.pipes.r[P::Light as usize]); e.tri(); if !pl.is_empty() && has(10) { e.cull(Cull::Front); e.depth_clamp(); e.pipeline(&self.pipes.r[P::PLight as usize]); e.vb(1, &rb, plo); e.fb(1, &rb, plo); e.inst(36, pl.len(), 0); draws += 1 }
            e.end();
        }
        if has(5) { let e = cb.compute_pass("ao", Some(7), &mut self.timers, slot)?; e.b(0, &rb, fu); if has(18) { self.pipes.post.ao(&e, t, rw, rh, self.tune.ao[0]) } else { e.t(0, &t.zc); e.t(1, &t.ao[0]); e.run(&self.pipes.ao, rw / 2, rh / 2); e.t(0, &t.ao[0]); e.t(1, &t.ao[1]); e.run(&self.pipes.blur, rw / 2, rh / 2); } e.end(); }
        { // composite + transparents
            let color = [Target::new(&t.hdr2, Load::Any), Target::new(&t.react, Load::Any)];
            let e = cb.render_pass(&PassDesc { label: "transparent", color: &color, depth: Some(Target::new(&t.depth, Load::Keep)), timer: Some(8) }, &mut self.timers, slot)?; e.viewport(rw, rh); e.scissor(clip); e.fb(0, &rb, fu); e.vb(0, &rb, fu); e.ft(0, &t.hdr); e.ft(1, &t.zc); e.ft(2, &t.ao[1]); e.depth(Depth::Always); e.pipeline(&self.pipes.r[P::Comp as usize]); e.tri();
            e.depth(Depth::Read); e.ft(3, &self.noise); e.ft(5, &self.shadow); e.ft(6, &self.wnm); e.vt(3, &self.noise); e.vt(5, &self.shadow);
            if let (Some(w), Some(o), false) = (world, wato, self.mask || !has(14)) { e.pipeline(&self.pipes.r[if self.tune.rich_water { P::Water } else { P::WaterPlain } as usize]); e.vb(1, &rb, o); e.fb(2, &w.heights, 0); e.fb(3, &rb, hullo); e.ft(4, &self.clouds.tex[0]); e.inst(6, w.water.len(), 0); draws += 1 }
            let storm = !self.mask && has(15) && s.storm.map_or(false, |z| z.active && z.radius > 0.5); if storm { match world { Some(w) => e.fb(2, &w.heights, 0), None => e.fb(2, &self.mats, 0) } e.pipeline(&self.pipes.r[P::Storm as usize]); for m in [Cull::Back, Cull::Front] { e.cull(m); e.inst(192 * 6, 1, 0) } draws += 2 }
            // glass and previews
            bind_geo(&e, 0); e.ft(2, &self.noise); e.ft(3, &self.shadow); e.cull(Cull::None); let l = &self.lists[0]; for r in l.runs.iter().filter(|r| !r.holo && has(9) && self.meshes.tab.lods[r.lod as usize].count[2] > 0) { e.pipeline(&self.pipes.r[P::Glass as usize + r.kind as usize]); draws += run(&e, r, 2) } e.cull(Cull::Back); for r in l.runs.iter().filter(|r| r.holo) { e.pipeline(&self.pipes.r[if r.kind == Kind::Skin { P::HoloK } else { P::Holo } as usize]); for c in 0..3 { draws += run(&e, r, c) } }
            if !parts.is_empty() && has(9) { e.cull(Cull::None); e.pipeline(&self.pipes.r[P::Part as usize]); e.vb(1, &rb, po); e.ft(2, &self.atlas); e.inst(6, parts.len(), 0); draws += 1; tris += parts.len() as u64 * 2 } e.end();
        }
        // upscale
        let j = vec2(u.jit.x * 0.5 * rw as f32, -u.jit.y * 0.5 * rh as f32); let up = if let Some(m) = &t.scaler {
            let k = self.dbg; m.run(&cb, &UpscaleInput { color: &t.hdr2, depth: &t.depth, motion: &t.mot, reactive: &t.react, out: &t.up[1], w: rw, h: rh, jitter: [k[0] * j.x, k[0] * j.y], motion_scale: [k[1] * rw as f32, k[1] * rh as f32], reset: cut }); t.up[1].clone()
        } else { let (h, o) = (t.up[t.which].clone(), t.up[1 - t.which].clone()); t.which = 1 - t.which; let e = cb.compute_pass("taau", None, &mut self.timers, slot)?; e.b(0, &rb, fu); e.bytes(1, &[cut as u32 as f32, 0.0, 0.0, 0.0]); e.t(0, &t.hdr2); e.t(1, &t.mot); e.t(2, &t.zc); e.t(3, &h); e.t(4, &o); e.t(5, &t.react); e.run(&self.pipes.taa, t.w, t.h); e.end(); o };
        { let e = cb.compute_pass("bloom", Some(10), &mut self.timers, slot)?; let bu = |w: u32, h: u32| [w as f32, h as f32, 1.0 / w as f32, 1.0 / h as f32];
            if has(13) && self.tune.glow { for i in 0..BLOOM { let (x, w, h) = &t.bloom[i]; e.bytes(0, &bu(*w, *h)); e.bytes(1, &((i == 0) as u32)); e.t(0, if i == 0 { &up } else { &t.bloom[i - 1].0 }); e.t(1, x); e.run(&self.pipes.down, *w, *h) }
            for i in (0..BLOOM - 1).rev() { let (x, w, h) = &t.bloom[i]; e.bytes(0, &bu(*w, *h)); e.t(0, if i == BLOOM - 2 { &t.bloom[i + 1].0 } else { &t.bloom_up[i + 1] }); e.t(1, x); e.t(2, &t.bloom_up[i]); e.run(&self.pipes.up, *w, *h) } }
            let k = if cut { 1.0 } else { 1.0 - (-(if s.dt > 0.0 { s.dt.min(0.1) } else { 1.0 / 60.0 }) * 9.0).exp() }; e.bytes(0, &[k, (self.studio > 0) as u32 as f32, sun.exposure, 0.0]); e.b(1, &self.expo, 0); e.t(0, &up); e.run(&self.pipes.expo, 1, 1); e.end(); }
        cb.submit(&self.sync, 0, false);
        // ---- final, UI, present ----
        let cb2 = g.commands("final")?; let picture = match dst { Dst::Window => { let w = Instant::now(); self.took = Some(self.next.is_some()); let d = self.next.take().or_else(|| self.surface.acquire()); blocked = w.elapsed().as_secs_f32() * 1e3; d } _ => None }; let target = match (&picture, &t.out) { (Some(d), _) => Some(d.texture()), (None, Some(o)) => Some(o.clone()), _ => None };
        if let Some(target) = target {
            let e = cb2.render_pass(&PassDesc { label: "final+ui", color: &[Target::new(&target, Load::Any)], depth: None, timer: Some(11) }, &mut self.timers, slot)?;
            let calm = has(17) && s.hurt <= 0.0 && s.heal <= 0.0 && s.scope <= 0.0 && s.saturation_loss <= 0.0 && u.fog.w <= 0.0 && !self.mask && self.studio != 2; e.pipeline(if calm { &self.pipes.post.calm } else { &self.pipes.r[P::Final as usize] }); let f = |x: f32| x.clamp(0.0, 1.0); e.fbytes(0, &[[f(s.hurt), f(s.heal), f(s.scope), f(s.saturation_loss)], [if self.mask || self.studio == 2 { -1.0 } else { s.time % 1000.0 }, u.fog.w, if t.scaler.is_some() { 0.32 } else { 0.5 } * self.tune.sharpen, if self.tune.glow { 0.16 } else { 0.0 }], [self.tune.vignette, self.tune.gamma, 0.0, 0.0]]); e.fb(1, &self.expo, 0); e.ft(0, &up); e.ft(1, &t.bloom_up[0]); e.tri();
            if !s.ui.cmds.is_empty() && has(12) { e.pipeline(&self.pipes.r[P::Ui as usize]); e.vb(0, &rb, uio); e.vbytes(1, &[1.0 / t.w as f32, 1.0 / t.h as f32, 0.0, 0.0]); let (mut lt, mut ls) = (99, None); let full = Rect { x: 0, y: 0, w: t.w as usize, h: t.h as usize };
                for c in &s.ui.cmds { if c.count < 3 || (c.first + c.count) as usize > s.ui.verts.len() { continue } let r = match c.scissor { None => full, Some([x, y, w, h]) => { let (x0, y0) = ((x.max(0.0) as usize).min(t.w as usize), (y.max(0.0) as usize).min(t.h as usize)); let (x1, y1) = (((x + w).max(0.0) as usize).min(t.w as usize), ((y + h).max(0.0) as usize).min(t.h as usize)); if x1 <= x0 || y1 <= y0 { continue } Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } } };
                    if ls != Some(r) { ls = Some(r); e.scissor(r) } if lt != c.tex as usize { lt = c.tex as usize; e.ft(0, &self.ui_tex[lt]) } e.range(c.first as usize, c.count as usize); draws += 1 } }
            e.end();
        }
        if let Some(p) = &picture { cb2.present(p, self.spacing, self.shown.clone().map(|q| (q, self.tick as u64))) }
        cb2.submit(&self.sync, 1, true); self.slot_seq[slot] = Some((self.sent, self.tick as u64)); self.sent += 1;
        self.scratch = sc; t.prev_vp = u.vp_nj; t.prev_cam = cam.pos; t.prev_time = s.time; t.frame = t.frame.wrapping_add(1); t.fresh = false;
        let r = &self.timers.raw; let gap = (r[10][0] - r[8][3]) as f32; let mut p = self.timers.ms; p[9] = if gap > 0.0 && gap < 50.0 { gap } else { 0.0 }; self.stats = RenderStats { gpu_ms: self.sync.gpu_ms(), cpu_ms: t0.elapsed().as_secs_f32() * 1000.0 - blocked, draws, tris, scale: self.scale, passes: p }; Ok(())
    }
}
impl Drop for Renderer { fn drop(&mut self) { self.sync.drain() } }

fn add_inst(tab: &[MeshGpu], insts: &mut Vec<Instance>, dynr: &mut Vec<DynObj>, mesh: MeshId, i: &Instance, bones: Option<u32>) {
    let Some(m) = tab.get(mesh.0 as usize) else { return }; let mut i = *i; let sc = i.xform.x_axis.xyz().length().max(i.xform.y_axis.xyz().length()).max(i.xform.z_axis.xyz().length()); if !sc.is_finite() || !(sc > 1e-5) || insts.len() >= 1 << 22 { return }
    let y = |v: f32| (((v + 32.0) / 64.0).clamp(0.0, 1.0) * 65535.0) as u32; i.tint.w = f32::from_bits(bones.unwrap_or(0)); i.tint2.w = f32::from_bits(y(m.y[0]) | y(m.y[1]) << 16); if m.worn && i.fx.z > 0.01 && i.fx.y < 0.5 { i.fx.z += 1.0 } let f = i.fx; let r = m.radius * sc * if bones.is_some() { 1.45 } else { 1.0 };
    dynr.push(DynObj { c: i.xform.transform_point3(m.center), r, mesh: mesh.0, inv_scale: 1.0 / sc, skin: bones.is_some(), moves: !i.xform.abs_diff_eq(i.prev, 1e-3), fx: f.x < 0.999 || (bones.is_some() && f.x > 1.5) || f.z.abs() > 0.004 || f.w > 0.001 || f.y < -0.5, holo: f.y > 0.5 }); insts.push(i);
}
fn decal(d: &Decal) -> DecU { let n = d.nrm.normalize_or(Vec3::Y); let a = if n.y.abs() > 0.95 { /* square to n: the shader turns the rows back by their transpose, and far from the middle of the map a slip of 0.01 moves the box by metres */ (Vec3::X - n * n.x).normalize() } else { Vec3::Y.cross(n).normalize() }; let b = n.cross(a); let (s, c) = d.rot.sin_cos(); let (x, y) = (a * c + b * s, b * c - a * s); let k = 1.0 / d.size.max(0.01); let kz = 1.0 / (d.size * 0.6).clamp(0.12, 2.0); let row = |v: Vec3, k: f32| [v.x * k, v.y * k, v.z * k, -v.dot(d.pos) * k]; DecU { r: [row(x, k), row(y, k), row(n, kz)], color: d.color.into(), misc: [(d.sprite % 64) as f32, d.size, 0.0, 0.0] } }
fn grass_tiles(w: &World, cam: Vec3, v: &View, out: &mut [Vec<GTile>; 3]) {
    let r = GRASS_LODS[2].1; let hf = &w.data.terrain.hf; let (cx, cz) = ((cam.x / 4.0).floor() as i32, (cam.z / 4.0).floor() as i32); let k = (r / 4.0).ceil() as i32; let ext = (hf.n - 1) as f32 * hf.spacing; let tint = &w.data.terrain.tint; let n = hf.n as i32;
    for z in cz - k..=cz + k { for x in cx - k..=cx + k { let o = vec2(x as f32, z as f32) * 4.0; let q = o - hf.origin; if q.x < 0.0 || q.y < 0.0 || q.x + 4.0 > ext || q.y + 4.0 > ext { continue } let near = vec2(cam.x.clamp(o.x, o.x + 4.0), cam.z.clamp(o.y, o.y + 4.0)).distance(vec2(cam.x, cam.z)); if near > r { continue }
        let g = |a: f32, b: f32| hf.height(o.x + a, o.y + b); let h = [g(0.0, 0.0), g(4.0, 0.0), g(0.0, 4.0), g(4.0, 4.0), g(2.0, 2.0)]; let (lo, hi) = h.iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(*h), a.1.max(*h))); if hi < 0.3 || (cam.y - hi).abs() > r + 60.0 || !v.aabb(vec3(o.x - 0.5, lo - 0.5, o.y - 0.5), vec3(o.x + 4.5, hi + 1.2, o.y + 4.5)) { continue }
        let (i, j) = (((q.x + 2.0) / hf.spacing) as i32, ((q.y + 2.0) / hf.spacing) as i32); let e = (3.0 / hf.spacing).ceil() as i32; let mut any = tint.len() != (n * n) as usize; for (a, b) in [(0, 0), (e, e), (-e, e), (e, -e), (-e, -e), (e, 0), (-e, 0), (0, e), (0, -e)] { let (a, b) = ((i + a).clamp(0, n - 1), (j + b).clamp(0, n - 1)); any |= tint.get((b * n + a) as usize).map_or(false, |t| t[3] > 8) } if !any { continue }
        let l = if near < GRASS_LODS[0].1 { 0 } else if near < GRASS_LODS[1].1 { 1 } else { 2 }; out[l].push(GTile { o: o.into(), n: 0.0, segs: 0.0 }) } }
}

#[cfg(test)]
mod decal_tests {
    use super::*;
    /// The vertex shader turns the box of a mark back into the world with the transpose of its rows. That is only right while the rows stand square to each other: 800 m from the middle of the map a slip of 0.01 moves the box by 8 m, and the mark is gone.
    #[test] fn a_mark_far_out_on_a_slope_lies_where_it_belongs() {
        for (i, nrm) in [Vec3::Y, vec3(0.0175, 0.9992, 0.036), vec3(-0.226, 0.974, 0.009), vec3(0.3, 0.955, 0.0), vec3(0.5, 0.8, 0.2), vec3(1.0, 0.0, 0.0), Vec3::NEG_Y].into_iter().enumerate() {
            let pos = vec3(294.0, 0.7, 783.5); let u = decal(&Decal { pos, nrm, size: 0.54, rot: i as f32 * 0.7, sprite: 0, color: Vec4::ONE }); let row = |r: [f32; 4]| (vec3(r[0], r[1], r[2]), r[3]); let [x, y, z] = u.r.map(row);
            let (a, b, n) = (x.0 * 0.54, y.0 * 0.54, z.0 * (0.54f32 * 0.6)); for v in [a, b, n] { assert!((v.length() - 1.0).abs() < 1e-4, "normal {nrm}: a row of length {}", v.length()) } for (v, w) in [(a, b), (b, n), (n, a)] { assert!(v.dot(w).abs() < 1e-4, "normal {nrm}: rows not square, {}", v.dot(w)) } assert!(a.cross(b).dot(n) > 0.999, "normal {nrm}: mirrored");
            for c in 0..8 { let q = vec3((c & 1) as f32, (c >> 1 & 1) as f32, (c >> 2) as f32) - 0.5; let part = |(v, t): (Vec3, f32), q: f32| v * ((q - t) / v.length_squared()); let corner = part(x, q.x) + part(y, q.y) + part(z, q.z);
                assert!(corner.distance(pos) < 0.6, "normal {nrm}: a corner lies {} m off", corner.distance(pos)) }
        }
    }
}
