//! Metal renderer. See docs/DESIGN.md.
//!
//! Frame graph (one MTLCommandBuffer up to bloom, a second for the drawable):
//!   shadow cascades (far ones amortised) + overhead sky-visibility map -> amortised cloud dome (compute)
//!   -> single tile pass: G-buffer (memoryless), decals, deferred sun/sky/fog, point lights
//!   -> half-res GTAO -> composite + water, glass, squall, holograms, particles -> MetalFX temporal upscale -> bloom -> grade + UI at native res.
#![cfg(target_os = "macos")]
mod assets;
mod cull;
mod frame;
mod gpu;
mod light;
mod scaler;
mod post;
use assets::*;
use bytemuck::{Pod, Zeroable};
use cull::*;
use frame::*;
use gpu::*;
use scaler::Scaler;
use objc2::rc::Retained;
use objc2_core_foundation::CGSize;
use objc2_metal::*;
use objc2_metal_fx::*;
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer};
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
pub const PARTS: [&str; 19] = ["grass", "shadows", "static", "cutout", "terrain", "ao", "clouds", "skyvis", "moving", "transparent", "lights", "decals", "ui", "bloom", "water", "squall", "metalfx", "new_final", "new_ao"];
/// Triangles by average size on screen (or in the shadow map): under 0.25 px, 1, 4, 16, above. `off_edge`: of objects smaller than two shadow texels.
#[derive(Clone, Copy, Default, Debug)]
pub struct GeoRow { pub view: u32, pub mesh: u32, pub lod: u32, pub still: bool, pub count: u32, pub tris: u64, pub cutout: u64, pub size: [u64; 5], pub off_edge: u64 }
/// macOS: 0 nominal, 1 fair, 2 serious, 3 critical.
pub fn thermal_state() -> i32 { objc2_foundation::NSProcessInfo::processInfo().thermalState().0 as i32 }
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
    const C: &str = include_str!("shaders/common.metal");
    let src: [(&str, &str); 7] = [("mesh", include_str!("shaders/mesh.metal")), ("terrain", include_str!("shaders/terrain.metal")), ("light", include_str!("shaders/light.metal")), ("trans", include_str!("shaders/trans.metal")), ("post", include_str!("shaders/post.metal")), ("sky", include_str!("shaders/sky.metal")), ("sky_staged", concat!("#define STAGED\n", include_str!("shaders/sky.metal")))];
    // PAL_SHADERS=<folder> replaces the .metal files found there (comparing versions, proving that a test catches a fault)
    let dir = std::env::var_os("PAL_SHADERS").map(std::path::PathBuf::from); let get = |n: &str, s: &str| dir.as_ref().and_then(|d| std::fs::read_to_string(d.join(format!("{n}.metal"))).ok()).unwrap_or_else(|| s.to_string()); let c = get("common", C);
    let libs: Vec<Lib> = src.par_iter().map(|(n, s)| g.library(n, &format!("{c}\n#line 1\n{}", get(n, s)))).collect::<Result<_, _>>()?;
    let z = Some(MTLPixelFormat::Depth32Float); let zs = Some(MTLPixelFormat::Depth16Unorm); let gb = GBUF.to_vec(); let tr = vec![HDR, MTLPixelFormat::R8Unorm]; let fin = vec![MTLPixelFormat::BGRA8Unorm];
    let k = |kind: Kind, cut: bool, fx: bool| vec![(0, kind != Kind::Static), (1, kind == Kind::Skin), (2, cut), (3, fx)]; let mut p: Vec<Pso> = vec![];
    let mk = |lib, vs, fs, consts, color: &Vec<Fmt>, depth, blend, label| Pso { lib, vs, fs, consts, color: color.clone(), depth, blend, label }; let kinds = [Kind::Static, Kind::Dyn, Kind::Skin];
    for kd in kinds { for cut in [false, true] { for fx in [false, true] { p.push(mk(0, "mesh_vs", Some("mesh_fs"), k(kd, cut, fx), &gb, z, Blend::Off, "mesh")) } } }
    for kd in kinds { for cut in [false, true] { p.push(mk(0, "shadow_vs", if cut { Some("shadow_fs") } else { None }, k(kd, cut, false), &vec![], zs, Blend::Off, "mesh shadow")) } }
    while p.len() < P::Terrain as usize { let c = p[0].clone(); p.push(c) }
    p.push(mk(1, "terrain_vs", Some("terrain_fs"), vec![], &gb, z, Blend::Off, "terrain")); p.push(mk(1, "terrain_shadow_vs", None, vec![], &vec![], zs, Blend::Off, "terrain shadow")); p.push(mk(1, "grass_vs", Some("grass_fs"), vec![], &gb, z, Blend::Off, "grass")); p.push(mk(1, "decal_vs", Some("decal_fs"), vec![], &gb, z, Blend::Off, "decal"));
    p.push(mk(2, "fs_vs", Some("light_fs"), vec![], &gb, z, Blend::Off, "light")); p.push(mk(2, "plight_vs", Some("plight_fs"), vec![], &gb, z, Blend::Off, "point light"));
    p.push(mk(3, "fs_vs", Some("comp_fs"), vec![], &tr, z, Blend::Off, "composite")); p.push(mk(3, "water_vs", Some("water_fs"), vec![], &tr, z, Blend::Off, "water")); p.push(mk(3, "storm_vs", Some("storm_fs"), vec![], &tr, z, Blend::Premul, "squall")); p.push(mk(3, "part_vs", Some("part_fs"), vec![], &tr, z, Blend::Premul, "particles"));
    p.push(mk(4, "fs_vs", Some("final_fs"), vec![], &fin, None, Blend::Off, "final")); p.push(mk(4, "ui_vs", Some("ui_fs"), vec![], &fin, None, Blend::Alpha, "ui"));
    for kd in kinds { p.push(mk(0, "mesh_vs", Some("glass_fs"), k(kd, false, false), &tr, z, Blend::Premul, "glass")) } for kd in [Kind::Dyn, Kind::Skin] { p.push(mk(0, "mesh_vs", Some("holo_fs"), k(kd, false, true), &tr, z, Blend::Premul, "hologram")) }
    for kd in [Kind::Dyn, Kind::Skin] { for fx in [false, true] { let mut c = k(kd, false, fx); c.push((4, true)); p.push(mk(0, "mesh_vs", Some("mesh_fs"), c, &gb, z, Blend::Off, "hero mesh")) } }
    p.push(mk(3, "water_vs", Some("water_fs"), vec![(8, true)], &tr, z, Blend::Off, "plain water")); debug_assert_eq!(p.len(), P::WaterPlain as usize + 1);
    let (r, c) = rayon::join(|| p.par_iter().map(|p| g.render_pso(&libs, p)).collect::<Result<Vec<_>, _>>(), || [(5usize, "clouds_cs"), (2, "ao_cs"), (2, "ao_blur_cs"), (4, "taa_cs"), (4, "bloom_down_cs"), (4, "bloom_up_cs"), (4, "expo_cs"), (6, "clouds_cs")].par_iter().map(|(l, n)| g.compute_pso(&libs[*l], n, &[])).collect::<Result<Vec<_>, _>>());
    let c = c?; Ok(Pipes { post: post::Post::new(g, &libs[2], &libs[4])?, r: r?, clouds: c[0].clone(), ao: c[1].clone(), blur: c[2].clone(), taa: c[3].clone(), down: c[4].clone(), up: c[5].clone(), expo: c[6].clone(), clouds_staged: c[7].clone() })
}

/// Splat layers in shader order (LAYER in terrain.metal)
const GROUND: [Mat; 8] = [Mat::Grass, Mat::Meadow, Mat::Dirt, Mat::Sand, Mat::Rock, Mat::Snow, Mat::Asphalt, Mat::Farmland];
/// Lists of one frame, kept so that a frame allocates nothing once they have grown to the size of the scene.
#[derive(Default)]
struct Scratch { dynr: Vec<DynObj>, insts: Vec<Instance>, nodes: [Vec<NodeU>; 6], tiles: [Vec<GTile>; 3], order: Vec<u32>, parts: Vec<Particle>, decs: Vec<DecU>, near: Vec<(f32, u32)>, pl: Vec<[f32; 8]> }
pub struct Renderer {
    scratch: Scratch,
    g: Gpu, layer: Retained<CAMetalLayer>, win_size: (u32, u32), pipes: Pipes, meshes: Meshes, mats: Buf, alb: Tex, nrm: Tex, /// 2K array for what players see close up
    hi: Option<(Tex, Tex)>, slot: Vec<u8>, noise: Tex, wnm: Tex, vol: Tex, atlas: Tex, ui_tex: [Tex; 7], grass_ib: Buf, grass_first: [u32; 3], patch_ib: Buf,
    shadow: Tex, top: Tex, clouds: Clouds, dss: [Dss; 4], world: Option<World>, win: Option<Targets>, off: Option<Targets>, ring: Ring, sync: Arc<Sync>, timers: Timers, tick: usize, casc: Vec<Cascade>, lists: Vec<List>, settings: RenderSettings, scale: f32, stats: RenderStats, metalfx: bool, early: bool, took: Option<bool>, pub init_ms: f32,
    /// last GPU-side error, if any (validation, OOM); rendering continues
    pub last_error: Option<String>, /// light of the last frame of a match or a staged scene
    lit: SceneLight, expo: Buf, scaler: Scaler, last_end: f64, #[doc(hidden)] pub dbg: [f32; 2],
    /// render object classes instead of colour (see light.metal); for the look check only
    #[doc(hidden)] pub mask: bool,
    heroes: std::collections::HashMap<u32, Hero>, lod_hero: std::collections::HashMap<u32, u32>, /// 0 scene, 1 portrait, 2 portrait coverage
    studio: u8, sent: u64, slot_seq: [Option<(u64, u64)>; FRAMES], covered: f64, prev_end: f64, costs: Option<Vec<FrameCost>>, off_parts: u32, tune: Tuning, /// wait for the display; shortest time between two pictures in seconds (0 = none); frame time the automatic resolution aims at
    vsync: bool, spacing: f64, want_ms: f32, /// (frame, when it was shown) since the last `take_shown`; None = not measured
    shown: Option<Arc<std::sync::Mutex<Vec<(u64, f64)>>>>, /// picture for the next frame, taken early by `wait_ready`
    next: Option<Retained<objc2::runtime::ProtocolObject<dyn CAMetalDrawable>>>,
}
// SAFETY: Metal objects may be used from any thread; the renderer is only ever driven through &mut self.
unsafe impl Send for Renderer {}
enum Dst { Layer, Offscreen }
const Z_WRITE: usize = 0; const Z_READ: usize = 1; const Z_ALWAYS: usize = 2; const Z_SHADOW: usize = 3;

impl Renderer {
    pub fn new(init: &RenderInit) -> Result<Renderer, String> { Renderer::with_quality(init, &Tuning::default()) }
    /// As [`Self::new`] for a given quality. Texture size is fixed from here on; everything else can change later through [`Self::set_quality`].
    pub fn with_quality(init: &RenderInit, tune: &Tuning) -> Result<Renderer, String> { let small = if tune.half_textures { half_materials(init.materials) } else { None }; let mut r = Renderer::build(&RenderInit { materials: small.as_ref().unwrap_or(init.materials), ..*init })?; r.tune.half_textures = tune.half_textures; r.set_quality(tune); Ok(r) }
    /// Take over another set of quality values. Costs a few milliseconds when something changed, nothing otherwise.
    pub fn set_quality(&mut self, t: &Tuning) {
        let t = Tuning { half_textures: self.tune.half_textures, shadow_res: t.shadow_res.clamp(512, 4096), shadow_taps: t.shadow_taps.clamp(1, 12), blades: t.blades.clamp(0.1, Tuning::BLADES_MAX), lights: t.lights.min(32), cloud_rows: [1, 2, 3, 4, 6, 8, 12, 16].into_iter().rev().find(|r| *r <= t.cloud_rows).unwrap_or(1), ..*t }; if t == self.tune { return } let was = std::mem::replace(&mut self.tune, t);
        if t.shadow_res != was.shadow_res { self.sync.drain(); match self.g.tex(TexDesc::new(t.shadow_res, t.shadow_res, MTLPixelFormat::Depth16Unorm).rt().layers((RADII.len() + FAR_MAPS) as u32), "shadow cascades") { Ok(x) => { self.shadow = x; self.casc.iter_mut().for_each(|c| c.valid = false) } Err(e) => { self.tune.shadow_res = was.shadow_res; self.last_error = Some(e) } } }
        if t.lod != was.lod { self.meshes.tab.set_detail(t.lod) } if t.cloud_rows != was.cloud_rows { self.clouds.ready = false }
        self.use_metalfx(t.metalfx && std::env::var_os("PAL_NO_METALFX").is_none());
    }
    /// The quality in use.
    pub fn quality(&self) -> Tuning { self.tune }
    /// When pictures reach the display: with its refresh or as soon as they are done, and at most `limit` a second (0 = as many as it shows).
    /// The automatic resolution then aims at that rate.
    pub fn set_pacing(&mut self, vsync: bool, limit: f32, refresh: f32) {
        if vsync != self.vsync { self.vsync = vsync; self.layer.setDisplaySyncEnabled(vsync) } let limit = if limit.is_finite() && limit >= 1.0 { limit } else { 0.0 };
        self.spacing = if limit > 0.0 && (!vsync || limit < refresh - 1.0) { 1.0 / limit as f64 } else { 0.0 }; self.want_ms = if limit > 0.0 { 1000.0 / limit.max(20.0) } else { 1000.0 / 60.0 };
    }
    fn build(init: &RenderInit) -> Result<Renderer, String> {
        let t0 = Instant::now(); let g = Gpu::new()?;
        // shader compilation and noise synthesis dominate; do both off to the side of the uploads
        let (pipes, rest) = rayon::join(|| build_pipes(&g), || -> Result<_, String> { Ok(()) }); let pipes = pipes?; rest?;
        let (noise, wnm, vol) = assets::noise(&g)?; let meshes = Meshes::new(&g, init.reg)?; let (alb, nrm) = material_textures(&g, init.materials)?;
        let white = image(&g, &Image { w: 1, h: 1, px: vec![[255; 4]] }, false, 1, "white")?; let ui_tex = [white.clone(), font(&g, init.font)?, image(&g, init.icons, false, 1, "icons")?, image(&g, init.items, false, 4, "items")?, white.clone(), white.clone(), white];
        let layer = CAMetalLayer::new(); layer.setDevice(Some(&g.dev)); layer.setPixelFormat(MTLPixelFormat::BGRA8Unorm); layer.setFramebufferOnly(true); layer.setMaximumDrawableCount(3); layer.setDisplaySyncEnabled(true); layer.setOpaque(true);
        let cs = objc2_core_graphics::CGColorSpace::with_name(Some(unsafe { objc2_core_graphics::kCGColorSpaceSRGB })); layer.setColorspace(cs.as_deref());
        let mut ib: Vec<u32> = vec![]; let mut grass_first = [0; 3]; for (l, (v, _)) in GRASS_LODS.iter().enumerate() { grass_first[l] = ib.len() as u32; for b in 0..blades(GRASS_BLADES[l], Tuning::BLADES_MAX) { let o = b * v; let rows = (v - 1) / 2; for r in 0..rows - 1 { let a = o + r * 2; ib.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]) } let a = o + (rows - 1) * 2; ib.extend([a, a + 1, o + v - 1]) } }
        let n = PATCH as u32; let mut pb: Vec<u32> = vec![]; for y in 0..n { for x in 0..n { let a = y * (n + 1) + x; let (b, c, d) = (a + 1, a + n + 1, a + n + 2); pb.extend([a, d, b, a, c, d]) } }
        let shadow = g.tex(TexDesc::new(Tuning::default().shadow_res, Tuning::default().shadow_res, MTLPixelFormat::Depth16Unorm).rt().layers((RADII.len() + FAR_MAPS) as u32), "shadow cascades")?; let top = g.tex(TexDesc::new(TOP_RES, TOP_RES, MTLPixelFormat::Depth16Unorm).rt(), "sky visibility")?;
        let ctex = (0..3).map(|_| g.tex(TexDesc::new(CLOUD_DIM, CLOUD_DIM, MTLPixelFormat::RGBA16Float).rw(), "cloud dome")).collect::<Result<_, _>>()?; use MTLCompareFunction as Cf;
        let dss = [g.depth_state(Cf::Greater, true)?, g.depth_state(Cf::GreaterEqual, false)?, g.depth_state(Cf::Always, false)?, g.depth_state(Cf::LessEqual, true)?];
        let metalfx = std::env::var_os("PAL_NO_METALFX").is_none();
        Ok(Renderer { scratch: Scratch::default(), shown: None, next: None, early: false, layer, win_size: (0, 0), pipes, mats: g.buf_with(&mat_table(&[]), "materials")?, hi: None, slot: vec![], expo: g.buf_with(&[[1.0f32, 0.0, 1.0, 0.0]], "eye adaptation")?, alb, nrm, noise, wnm, vol, atlas: image(&g, init.fx_atlas, true, 5, "fx atlas")?, ui_tex, grass_ib: g.buf_with(&ib, "grass indices")?, grass_first, patch_ib: g.buf_with(&pb, "patch indices")?, shadow, top, clouds: Clouds { tex: ctex, row: 0, time: 0.0, ready: false }, dss, world: None, win: None, off: None, ring: Ring::new(&g, 8 << 20)?, sync: Arc::new(Sync::default()), timers: Timers::new(&g), tick: 0, casc: vec![Cascade::default(); 5], lists: (0..VIEWS).map(|_| List::default()).collect(), settings: RenderSettings::default(), scale: 0.67, stats: RenderStats::default(), metalfx, took: None, init_ms: t0.elapsed().as_secs_f32() * 1000.0, last_error: None, lit: SceneLight::day(), scaler: Scaler::default(), last_end: 0.0, mask: false, heroes: Default::default(), lod_hero: Default::default(), studio: 0, tune: Tuning::default(), vsync: true, spacing: 0.0, want_ms: 1000.0 / 60.0, dbg: [1.0, 1.0], sent: 0, slot_seq: [None; FRAMES], covered: 0.0, prev_end: 0.0, costs: None, off_parts: match std::env::var("PAL_PASSES").as_deref() { Ok("old") => 0b11 << 17, Ok("old_final") => 1 << 17, Ok("old_ao") => 1 << 18, _ => 0 }, meshes, g })
    }
    /// Raw CAMetalLayer pointer to attach to the NSView.
    pub fn layer(&self) -> *mut std::ffi::c_void { Retained::as_ptr(&self.layer) as *mut _ }
    pub fn resize(&mut self, w: u32, h: u32) { let s = (w.max(16), h.max(16)); if s != self.win_size { self.win_size = s; self.next = None; self.layer.setDrawableSize(CGSize { width: s.0 as f64, height: s.1 as f64 }); self.sync.drain(); self.win = None } }
    pub fn set_world(&mut self, w: Arc<WorldData>) { self.sync.drain(); self.world = None; match World::new(&self.g, &self.meshes, w) { Ok(w) => { self.ui_tex[UiTex::Map as usize] = w.map.clone(); self.world = Some(w) } Err(e) => { eprintln!("pal_render: set_world: {e}"); self.last_error = Some(e) } } self.casc.iter_mut().for_each(|c| c.valid = false); self.reset_history() }
    /// A picture of the loading screen into `UiTex::PictureA` or `PictureB`; `None` gives the memory back.
    pub fn set_ui_picture(&mut self, tex: UiTex, picture: Option<&Image>) -> Result<(), String> {
        if !matches!(tex, UiTex::PictureA | UiTex::PictureB) {
            return Err(format!("{tex:?} is not a picture"));
        }
        let new = match picture {
            Some(picture) => image(&self.g, picture, false, 1, "loading picture")?,
            None => self.ui_tex[UiTex::None as usize].clone(),
        };
        self.sync.drain();
        self.ui_tex[tex as usize] = new;
        Ok(())
    }
    /// Hide destroyed objects / restore; index into WorldData.objects.
    pub fn set_object_visible(&mut self, i: u32, v: bool) { if let Some(w) = &mut self.world { if let Some(&s) = w.slot.get(i as usize) { if let Some(x) = w.vis.visible.get_mut(s as usize) { *x = v } } } }
    /// Make every world object visible again (new match).
    pub fn show_all_objects(&mut self) { if let Some(w) = &mut self.world { w.vis.visible.fill(true) } }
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
    #[doc(hidden)] pub fn leave_out(&mut self, parts: u32) { self.off_parts = parts; let fx = parts >> 16 & 1 == 0 && std::env::var_os("PAL_NO_METALFX").is_none(); self.use_metalfx(fx) }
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
    /// Record when frames appear on the display (Metal's presentedTime, 0 = never shown). For the latency benchmark.
    pub fn track_shown(&mut self) { self.shown = Some(Default::default()) }
    pub fn take_shown(&self) -> Vec<(u64, f64)> { self.shown.as_ref().map_or(vec![], |q| std::mem::take(&mut *q.lock().unwrap_or_else(|e| e.into_inner()))) }
    /// Switch for `wait_ready`. Off until a full match in the window has shown that it causes no late pictures.
    pub fn set_early_wait(&mut self, on: bool) { self.early = on }
    /// Wait here, not inside `render`, until the next frame can be drawn at once. Call it after `render`, before new input is collected:
    /// the next frame then shows input that is one refresh younger. Does nothing unless `set_early_wait(true)`.
    pub fn wait_ready(&mut self) { if !self.early || self.win_size.0 == 0 || self.next.is_some() { return } self.sync.wait_free(); self.next = objc2::rc::autoreleasepool(|_| self.layer.nextDrawable()) }
    /// Render and present to the layer.
    pub fn render(&mut self, s: &FrameScene) {
        if self.win_size.0 == 0 { return } self.dynamic_scale();
        let need = self.settings.scale.clamp(0.34, 1.0); let stale = self.win.as_ref().map_or(true, |t| (t.aw as f32 / t.w as f32 - need).abs() > 0.012); if stale { self.sync.drain(); self.win = None; match Targets::new(&self.g, self.win_size.0, self.win_size.1, need, false, self.metalfx) { Ok(t) => self.win = Some(t), Err(e) => { self.last_error = Some(e); return } } }
        if let Some(mut t) = self.win.take() { if let Err(e) = self.frame(s, &mut t, Dst::Layer) { self.last_error = Some(e) } self.win = Some(t) }
    }
    /// One frame into a persistent offscreen target (benchmarks, motion tests). History carries over between calls of equal size.
    pub fn render_offscreen(&mut self, s: &FrameScene, w: u32, h: u32) {
        let hi = self.settings.scale.clamp(0.34, 1.0); if self.settings.dynamic { self.dynamic_scale() } else { self.scale = hi } let stale = self.off.as_ref().map_or(true, |t| t.w != w.max(16) || t.h != h.max(16) || (t.aw as f32 / t.w as f32 - hi).abs() > 0.012); if stale { self.sync.drain(); self.off = None; match Targets::new(&self.g, w, h, hi, true, self.metalfx) { Ok(t) => self.off = Some(t), Err(e) => { eprintln!("pal_render: {e}"); self.last_error = Some(e); return } } }
        if let Some(mut t) = self.off.take() { if let Err(e) = self.frame(s, &mut t, Dst::Offscreen) { eprintln!("pal_render: {e}"); self.last_error = Some(e) } self.off = Some(t) }
    }
    /// Read back the last offscreen frame.
    pub fn read_offscreen(&mut self) -> Image {
        self.sync.drain(); let Some(t) = &self.off else { return Image::new(1, 1) }; let Some(out) = &t.out else { return Image::new(1, 1) }; let mut im = Image::new(t.w, t.h); let row = t.w as usize * 4;
        let r = (|| -> Result<(), String> { let b = self.g.buf(row * t.h as usize, "readback")?; let cb = self.g.cmd("readback")?; let e = cb.blitCommandEncoder().ok_or("blit")?;
            // SAFETY: buffer sized for the whole texture; CPU reads after completion.
            unsafe { e.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(out, 0, 0, MTLOrigin { x: 0, y: 0, z: 0 }, size(t.w, t.h, 1), &b, 0, row, row * t.h as usize); e.endEncoding(); cb.commit(); cb.waitUntilCompleted(); let s = std::slice::from_raw_parts(b.contents().as_ptr() as *const [u8; 4], im.px.len()); for (d, s) in im.px.iter_mut().zip(s) { *d = [s[2], s[1], s[0], 255] } } Ok(()) })(); if let Err(e) = r { self.last_error = Some(e) } im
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
        let (hi, end) = (self.settings.scale.clamp(0.34, 1.0), self.sync.last_end()); let dt = if self.last_end > 0.0 { ((end - self.last_end) * 1000.0) as f32 } else { 0.0 };
        if !self.settings.dynamic { self.scaler = Scaler::at(hi) } else if end > self.last_end { self.scaler.step_for(self.want_ms, dt, self.sync.gpu_ms(), hi); } self.scale = self.scaler.scale.min(hi); self.last_end = end;
    }

    /// Portraits keep the day: their sun is turned by the camera.
    fn light(&self, s: &FrameScene) -> SceneLight { light::of(if self.studio > 0 { None } else { s.light }) }
    fn uniforms(&self, s: &FrameScene, t: &Targets, rw: u32, rh: u32, cut: bool) -> FrameU {
        let c = &s.cam; let asp = t.w as f32 / t.h as f32; let p = c.proj(asp); let v = c.view(); let n = (8.0 / self.scale.max(0.34).powi(2)).ceil() as u32; let i = t.frame % n.clamp(8, 64) + 1; let (jx, jy) = (halton(i, 2) - 0.5, halton(i, 3) - 0.5); let jn = vec2(jx * 2.0 / rw as f32, -jy * 2.0 / rh as f32); // pixels right/down
        let j = Mat4::from_translation(vec3(jn.x, jn.y, 0.0)); let vp_nj = p * v; let ty = (c.fov_y * 0.5).tan(); let (r, u, f) = (c.rot * Vec3::X, c.rot * Vec3::Y, c.fwd()); let pt = if cut { s.time } else { t.prev_time };
        let (mut storm, mut out) = (Vec4::ZERO, 0.0); if let Some(z) = s.storm { storm = vec4(z.center.x, z.center.y, z.radius.max(0.5), z.active as u32 as f32); if z.active { out = pal_core::math::smoothstep(-1.5, 5.0, vec2(c.pos.x, c.pos.z).distance(z.center) - z.radius) } }
        let l = self.light(s); let terr = self.world.as_ref().map_or(vec4(-1e5, -1e5, 1.0, 2.0), |w| { let h = &w.data.terrain.hf; vec4(h.origin.x, h.origin.y, 1.0 / h.spacing, h.n as f32) }); let q = self.settings.shadows; let dim = 1.0 - 0.45 * out;
        let mut u_ = FrameU { vp: j * vp_nj, vp_nj, prev_vp: if cut { vp_nj } else { t.prev_vp }, view: v, cam: c.pos.extend(s.time), cam_r: (r * ty * asp).extend(0.0), cam_u: (u * ty).extend(0.0), cam_f: f.extend(0.0), prev_cam: if cut { c.pos } else { t.prev_cam }.extend(pt), size: vec4(rw as f32, rh as f32, 1.0 / rw as f32, 1.0 / rh as f32), alloc: vec4(t.aw as f32, t.ah as f32, 1.0 / t.aw as f32, 1.0 / t.ah as f32),
            jit: vec4(jn.x, jn.y, (rw as f32 / t.w as f32).log2() - 0.35, (t.frame % 4096) as f32), sun: l.dir.extend(c.near), sun_col: (l.sun * dim).extend(0.0), amb_sky: (l.sky * (1.0 - 0.25 * out)).extend(0.0), amb_hor: vec4(0.0, 0.0, 0.0, 1.32 * (1.0 - 0.3 * out)), amb_gnd: (l.ground * dim).extend(0.0),
            fog: vec4(l.haze_density, 0.0035, match self.studio { 1 => -1.0, 2 => 2.0, _ => self.mask as u32 as f32 }, out), storm, terr, wind: vec4(0.83, 0.557, 1.0 + 0.9 * out, 0.0), misc: vec4(self.clouds.row as f32 / CLOUD_DIM as f32, s.lights.len().min(self.tune.lights as usize) as f32, 1.0, if q >= 3 { self.tune.shadow_taps as f32 } else if q == 2 { 5.0 } else { 3.0 }), grass: vec4(self.settings.grass.clamp(0.0, 1.5), GRASS_LODS[2].1, self.tune.blades, 1.0 / self.tune.blades), out_size: vec4(t.w as f32, t.h as f32, 1.0 / t.w as f32, 1.0 / t.h as f32), csm: [Mat4::IDENTITY; 5], csm_p: [Vec4::ZERO; 5], near: vec4(s.clear, s.open, light::unlit(&l), 0.0), movers: [UVec4::ZERO; FAR_MAPS * 8], sky: light::SkyU::new(&l) };
        for (i, k) in self.casc.iter().enumerate() { u_.csm[i] = k.tex; let r = match i { 0 => 2.6, 1 => 1.9, 2 => 1.5, 3 => 1.3, _ => 2.6 / 104.0 }; u_.csm_p[i] = vec4(k.texel, k.depth.max(1.0), (k.valid && q > 0) as u32 as f32, r) } u_
    }

    fn frame(&mut self, s: &FrameScene, t: &mut Targets, dst: Dst) -> Result<(), String> {
        let sync = self.sync.clone(); sync.acquire(); let r = objc2::rc::autoreleasepool(|_| self.frame_inner(s, t, dst)); if let Err(e) = &r { sync.abort(); return Err(e.clone()) } r
    }
    fn frame_inner(&mut self, s: &FrameScene, t: &mut Targets, dst: Dst) -> Result<(), String> {
        let t0 = Instant::now(); let g = self.g.clone(); let slot = self.tick % FRAMES; self.tick += 1; self.collect(slot); let off_parts = self.off_parts; let has = move |k: u32| off_parts >> k & 1 == 0; let mut blocked = 0.0f32; if let Some(e) = self.sync.take_error() { self.last_error = Some(e) }
        let cut = s.cut || t.fresh; let (rw, rh) = (((t.w as f32 * self.scale).round() as u32).clamp(8, t.aw), ((t.h as f32 * self.scale).round() as u32).clamp(8, t.ah)); let cam = s.cam;
        // cascades: near two every frame; of the others only the world is amortised, their dynamic things have layers of their own
        let sun = self.light(s); if self.studio == 0 { if light::jumped(&self.lit, &sun) { self.casc.iter_mut().for_each(|c| c.valid = false); self.clouds.ready = false } self.lit = sun }
        let n = t.frame; let lod = |i: usize| match i { 0 | 1 => true, 2 => n % 2 == 0, 3 => n % 4 == 1, _ => n % 8 == 3 }; let mut live = [false; VIEWS - 1]; for i in 0..5 { if self.settings.shadows == 0 { self.casc[i].valid = false; continue } if cut || !self.casc[i].valid || lod(i) { self.casc[i] = cascade_to(i, &cam, self.tune.shadow_res, sun.dir); live[i] = true } }
        // dynamic objects
        let tab = &self.meshes.tab.table; let mut sc = std::mem::take(&mut self.scratch); let Scratch { dynr, insts, nodes, tiles, order, parts, decs, near, pl } = &mut sc; dynr.clear(); insts.clear(); for n in nodes.iter_mut() { n.clear() } for t in tiles.iter_mut() { t.clear() } order.clear(); parts.clear(); decs.clear(); near.clear(); pl.clear();
        for (m, i) in &s.instances { add_inst(tab, insts, dynr, *m, i, None) } for k in &s.skinned { if (k.bone_base + k.bone_count) as usize <= s.bones.len() { add_inst(tab, insts, dynr, k.mesh, &k.inst, Some(k.bone_base)) } }
        // visibility for all views in parallel
        let mut views = [View::OFF; VIEWS]; views[0] = View::camera(&cam, t.w as f32 / t.h as f32); if s.open > 0.0 { views[0].lens = Some((cam.pos, cam.pos + cam.fwd() * s.clear - cam.rot * Vec3::X * 0.34, s.open)) } for i in 0..5 { if live[i] { views[i + 1] = View { take: match i { 4 => Take::Still, i if i >= FIRST_FAR => Take::World, _ => Take::All }, ..self.casc[i].view.unwrap_or(View::OFF) } } }
        for k in 0..FAR_MAPS { let c = &self.casc[FIRST_FAR + k]; if c.valid { views[6 + k] = View { take: Take::Dynamic, ..c.view.unwrap_or(View::OFF) } } }
        let zoom = (cam.fov_y * 0.5).tan() / 0.514; let world = self.world.as_ref(); let (tabs, wv) = (&self.meshes.tab, world.map(|w| &w.vis)); self.lists.par_iter_mut().zip(&views).for_each(|(l, v)| l.build(v, cam.pos, zoom.min(1.15), tabs, wv, dynr));
        if let Some(w) = world { for (i, v) in views.iter().enumerate() { if v.on && i < 5 { w.terrain_nodes(cam.pos, &|a, b| v.aabb(a, b), &mut nodes[i]) } } }
        if let (Some(w), true) = (world, self.settings.grass > 0.01 && has(0)) { grass_tiles(w, cam.pos, &views[0], tiles) }
        // ring data
        let sz = std::mem::size_of::<Instance>(); let need = 65536 + insts.len() * sz + (s.bones.len() * 2) * 64 + self.lists.iter().map(|l| l.entries.len() * 4 + 512).sum::<usize>() + nodes.iter().map(|n| n.len() * 16 + 512).sum::<usize>() + tiles.iter().map(|n| n.len() * 16 + 512).sum::<usize>() + s.particles.len() * 64 + s.decals.len() * 80 + s.ui.verts.len() * std::mem::size_of::<UiVertex>() + 4096;
        self.ring.begin(&g, slot, need)?; let mut u = self.uniforms(s, t, rw, rh, cut);
        for k in 0..FAR_MAPS { let l = &self.lists[6 + k]; live[5 + k] = !l.runs.is_empty(); for e in &l.entries { if let Some(o) = dynr.get((e & 0x3f_ffff) as usize) { mark_movers(&mut u.movers[k * 8..][..8], &self.casc[FIRST_FAR + k], self.tune.shadow_res, o.c, o.r) } } }
        let ring = &mut self.ring; let fu = ring.push(&[u]).off; let di = ring.push(insts).off; let bones = ring.push(&s.bones).off; let pb = ring.push(if s.prev_bones.len() == s.bones.len() && !cut { &s.prev_bones } else { &s.bones }).off;
        let mut lo = [0usize; VIEWS]; for (o, l) in lo.iter_mut().zip(&self.lists) { *o = ring.push(&l.entries).off } let no: [usize; 6] = std::array::from_fn(|i| ring.push(&nodes[i]).off); let to: [usize; 3] = std::array::from_fn(|i| ring.push(&tiles[i]).off);
        order.extend(0..s.particles.len() as u32); let key = |i: u32| (Vec3::from(s.particles[i as usize].pos) - cam.pos).length_squared(); order.sort_unstable_by(|a, b| key(*b).total_cmp(&key(*a))); parts.extend(order.iter().map(|&i| s.particles[i as usize])); let po = ring.push(parts).off;
        decs.extend(s.decals.iter().filter(|d| views[0].sphere(d.pos, d.size) && d.pos.distance(cam.pos) < 120.0 * d.size.max(0.5)).map(decal)); let deo = ring.push(decs).off; near.extend(s.lights.iter().enumerate().filter(|(_, l)| views[0].sphere(l.pos, l.radius)).map(|(i, l)| (l.pos.distance(cam.pos) - l.radius, i as u32))); near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))); pl.extend(near.iter().take(self.tune.lights as usize).map(|n| { let l = &s.lights[n.1 as usize]; [l.pos.x, l.pos.y, l.pos.z, l.radius.max(0.05), l.color.x, l.color.y, l.color.z, 0.0] })); let plo = ring.push(pl).off;
        let uio = ring.push(&s.ui.verts).off; let wato = world.map(|w| ring.push(&w.water).off); let rb = self.ring.buf().clone();

        // ---- encode ----
        let mut draws = 0u32; let mut tris = 0u64; let cb = g.cmd("scene")?;
        let bind_geo = |e: &Renc, list: usize| { e.vb(0, &rb, fu); e.vb(2, &rb, lo[list]); if let Some(w) = world { e.vb(3, &w.inst, 0) } else { e.vb(3, &rb, di) } e.vb(4, &rb, di); e.vb(5, &self.meshes.skin, 0); e.vb(6, &rb, bones); e.vb(7, &rb, pb) };
        let dress = |r: &Run| -> Option<&Hero> { if r.kind == Kind::Static { return None } self.lod_hero.get(&r.lod).and_then(|m| self.heroes.get(m)) };
        let run = |e: &Renc, r: &Run, class: usize| -> u32 { let l = &self.meshes.tab.lods[r.lod as usize]; if l.count[class] == 0 { return 0 } e.vb(1, if l.skinned { &self.meshes.skin_vb } else { &self.meshes.vb }, 0); e.indexed(&self.meshes.ib, l.first[class], l.count[class], l.base_v, r.count, r.base); 1 };
        for i in 0..VIEWS - 1 { if !live[i] || !has(if i == 4 { 7 } else { 1 }) { continue } let mover = i > 4; let map = if mover { FIRST_FAR + i - 5 } else { i }; let slice = match i { 4 => 0, i if i > 4 => i - 1, _ => i };
            let d = MTLRenderPassDescriptor::new(); let a = d.depthAttachment(); a.setTexture(Some(if i == 4 { &self.top } else { &self.shadow })); a.setSlice(slice); a.setLoadAction(MTLLoadAction::Clear); a.setStoreAction(MTLStoreAction::Store); a.setClearDepth(1.0); if !mover { self.timers.render(slot, i, &d) }
            let e = cb.renderCommandEncoderWithDescriptor(&d).ok_or("shadow encoder")?; e.setLabel(Some(&ns(if mover { "shadow of dynamic things" } else { PASS_NAMES[i] }))); e.setDepthStencilState(Some(&self.dss[Z_SHADOW])); e.setDepthClipMode(MTLDepthClipMode::Clamp); e.setDepthBias_slopeScale_clamp(1.0, 1.6, 0.02); e.setFrontFacingWinding(MTLWinding::CounterClockwise);
            bind_geo(&e, i + 1); e.vbytes(8, &self.casc[map].vp); e.fb(1, &self.mats, 0); e.ft(0, &self.alb); let l = &self.lists[i + 1]; tris += l.tris; let mut cur = usize::MAX; let mut curc = 9;
            for class in 0..2 { for r in &l.runs { if self.meshes.tab.lods[r.lod as usize].count[class] == 0 { continue } let p = geo_shadow(r.kind, class == 1); if p != cur { cur = p; e.setRenderPipelineState(&self.pipes.r[p]) } if class != curc { curc = class; e.setCullMode(if class == 0 { MTLCullMode::Back } else { MTLCullMode::None }) } draws += run(&e, r, class) } }
            if let (Some(w), false) = (world, nodes.get(i + 1).is_none_or(|n| n.is_empty())) { e.setRenderPipelineState(&self.pipes.r[P::TerrainShadow as usize]); e.setCullMode(MTLCullMode::None); e.vb(1, &rb, no[i + 1]); e.vb(2, &w.heights, 0); let c = (PATCH * PATCH * 6) as u32; e.indexed(&self.patch_ib, 0, c, 0, nodes[i + 1].len() as u32, 0); draws += 1; tris += (c / 3) as u64 * nodes[i + 1].len() as u64 }
            e.endEncoding();
        }
        if has(6) { // clouds
            let rows = self.tune.cloud_rows; let pipe = if self.lit == SceneLight::day() { &self.pipes.clouds } else { &self.pipes.clouds_staged }; let c = &mut self.clouds; let d = MTLComputePassDescriptor::new(); self.timers.compute(slot, 5, &d); let e = cb.computeCommandEncoderWithDescriptor(&d).ok_or("compute")?; e.setLabel(Some(&ns("clouds"))); e.b(0, &rb, fu); e.t(0, &self.noise); e.t(1, &self.vol); let span = CLOUD_DIM as f32 / rows as f32 / 60.0;
            let go = |t: usize, row: u32, rows: u32, time: f32| { e.t(2, &c.tex[t]); e.bytes(1, &CloudU { org: [0, row], ext: [CLOUD_DIM, rows], time, dim: CLOUD_DIM as f32, pad: [0.0; 2] }); e.run(pipe, CLOUD_DIM, rows) };
            if !c.ready || (s.time - c.time).abs() > span * 8.0 { go(0, 0, CLOUD_DIM, s.time); go(1, 0, CLOUD_DIM, s.time + span); c.time = s.time + span * 2.0; c.row = 0; c.ready = true } go(2, c.row, rows, c.time); c.row += rows; if c.row >= CLOUD_DIM { c.row = 0; c.tex.rotate_left(1); c.time += span } e.endEncoding();
        }
        // nearest eight people part the grass
        let mut push = [[0f32; 4]; 8]; let mut far = [1600.0f32; 8]; for k in &s.skinned { let p = k.inst.xform.w_axis.truncate(); let d = p.distance_squared(s.cam.pos); let Some(i) = far.iter().position(|f| d < *f) else { continue }; far.copy_within(i..7, i + 1); push.copy_within(i..7, i + 1); far[i] = d; push[i] = [p.x, p.y, p.z, 0.62] }
        let vpt = MTLViewport { originX: 0.0, originY: 0.0, width: rw as f64, height: rh as f64, znear: 0.0, zfar: 1.0 }; let clip = MTLScissorRect { x: 0, y: 0, width: rw as usize, height: rh as usize };
        { // single tile pass: G-buffer, decals, lighting
            let d = MTLRenderPassDescriptor::new(); for (i, x) in [&t.hdr, &t.alb, &t.nrm, &t.misc, &t.mot, &t.zc].into_iter().enumerate() { let a = unsafe { d.colorAttachments().objectAtIndexedSubscript(i) }; a.setTexture(Some(x)); a.setLoadAction(MTLLoadAction::Clear); a.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 }); a.setStoreAction(if (1..4).contains(&i) { MTLStoreAction::DontCare } else { MTLStoreAction::Store }) }
            let a = d.depthAttachment(); a.setTexture(Some(&t.depth)); a.setLoadAction(MTLLoadAction::Clear); a.setClearDepth(0.0); a.setStoreAction(MTLStoreAction::Store); self.timers.render(slot, 6, &d);
            let e = cb.renderCommandEncoderWithDescriptor(&d).ok_or("main encoder")?; e.setLabel(Some(&ns("gbuffer"))); e.setViewport(vpt); e.setScissorRect(clip); e.setFrontFacingWinding(MTLWinding::CounterClockwise); e.setDepthStencilState(Some(&self.dss[Z_WRITE])); bind_geo(&e, 0); e.fb(0, &rb, fu); e.fb(1, &self.mats, 0); let ground = self.hi.as_ref().map_or((&self.alb, &self.nrm), |h| (&h.0, &h.1)); e.ft(0, &self.alb); e.ft(1, &self.nrm); e.ft(14, ground.0); e.ft(15, ground.1); e.ft(2, &self.noise); e.ft(3, &self.shadow); match world { Some(w) => { e.fb(2, &w.heights, 0); e.ft(5, &w.spa); e.ft(7, &w.tint) } None => { e.fb(2, &self.mats, 0); e.ft(5, &self.noise); e.ft(7, &self.noise) } } e.ft(8, &self.top); e.ft(9, &self.clouds.tex[0]); e.ft(10, &self.clouds.tex[1]);
            let l = &self.lists[0]; tris += l.tris; let mut cur = usize::MAX; let mut geom = |class: usize| { e.setCullMode(if class == 0 { MTLCullMode::Back } else { MTLCullMode::None }); for fx in [false, true] { for r in &l.runs { if r.holo || r.fx != fx || self.meshes.tab.lods[r.lod as usize].count[class] == 0 || !has(if class == 1 { 3 } else if r.kind == Kind::Static { 2 } else { 8 }) { continue } let h = if class == 0 { dress(r) } else { None }; let p = if h.is_some() { P::Hero as usize + (r.kind as usize - 1) * 2 + fx as usize } else { geo(r.kind, class == 1, fx) }; if p != cur { cur = p; e.setRenderPipelineState(&self.pipes.r[p]) } if let Some(h) = h { for (k, t) in h.tex.iter().enumerate() { e.ft(11 + k, t) } e.fbytes(3, &[h.ways, 0, 0, 0]) } draws += run(&e, r, class) } } };
            geom(0);
            if let Some(w) = world { e.setCullMode(MTLCullMode::Back); e.ft(0, ground.0); e.ft(1, ground.1); e.setRenderPipelineState(&self.pipes.r[P::Terrain as usize]); e.vb(1, &rb, no[0]); e.vb(2, &w.heights, 0); e.ft(4, &w.nmap); e.ft(5, &w.spa); e.ft(6, &w.spb); e.ft(7, &w.tint); let c = (PATCH * PATCH * 6) as u32; if !nodes[0].is_empty() && has(4) { e.indexed(&self.patch_ib, 0, c, 0, nodes[0].len() as u32, 0); draws += 1; tris += (c / 3) as u64 * nodes[0].len() as u64 }
                e.setCullMode(MTLCullMode::None); e.setRenderPipelineState(&self.pipes.r[P::Grass as usize]); let lay = |m: Mat| self.slot.get(m as usize).map_or(m as u32, |s| (*s & 127) as u32); e.vbytes(8, &[lay(Mat::Grass), lay(Mat::Meadow), (ground.0.mipmapLevelCount() as u32).saturating_sub(4), 0]); e.vt(0, ground.0); e.vt(2, &self.noise); e.vt(4, &w.nmap); e.vt(5, &w.spa); e.vt(7, &w.tint); e.vbytes(4, &push); for k in 0..3 { if tiles[k].is_empty() { continue } let (v, b) = (GRASS_LODS[k].0, blades(GRASS_BLADES[k], self.tune.blades)); let c = b * ((v - 1) / 2 * 2 - 1) * 3; e.vb(1, &rb, to[k]); e.vbytes(3, &[k as u32, v]); e.indexed(&self.grass_ib, self.grass_first[k], c, 0, tiles[k].len() as u32, 0); draws += 1; tris += (c / 3) as u64 * tiles[k].len() as u64 }
                bind_geo(&e, 0); e.ft(0, &self.alb); e.ft(1, &self.nrm); cur = usize::MAX; }
            let mut geom = |class: usize| { e.setCullMode(MTLCullMode::None); for fx in [false, true] { for r in &l.runs { if r.holo || r.fx != fx || self.meshes.tab.lods[r.lod as usize].count[class] == 0 || !has(if class == 1 { 3 } else if r.kind == Kind::Static { 2 } else { 8 }) { continue } let h = if class == 0 { dress(r) } else { None }; let p = if h.is_some() { P::Hero as usize + (r.kind as usize - 1) * 2 + fx as usize } else { geo(r.kind, class == 1, fx) }; if p != cur { cur = p; e.setRenderPipelineState(&self.pipes.r[p]) } if let Some(h) = h { for (k, t) in h.tex.iter().enumerate() { e.ft(11 + k, t) } e.fbytes(3, &[h.ways, 0, 0, 0]) } draws += run(&e, r, class) } } }; geom(1);
            e.setDepthStencilState(Some(&self.dss[Z_ALWAYS])); if !decs.is_empty() && has(11) { e.setCullMode(MTLCullMode::Front); e.setDepthClipMode(MTLDepthClipMode::Clamp); e.setRenderPipelineState(&self.pipes.r[P::Decal as usize]); e.vb(1, &rb, deo); e.fb(1, &rb, deo); e.ft(0, &self.atlas); e.inst(36, decs.len(), 0); draws += 1 }
            e.setCullMode(MTLCullMode::None); e.setRenderPipelineState(&self.pipes.r[P::Light as usize]); e.tri(); if !pl.is_empty() && has(10) { e.setCullMode(MTLCullMode::Front); e.setDepthClipMode(MTLDepthClipMode::Clamp); e.setRenderPipelineState(&self.pipes.r[P::PLight as usize]); e.vb(1, &rb, plo); e.fb(1, &rb, plo); e.inst(36, pl.len(), 0); draws += 1 }
            e.endEncoding();
        }
        if has(5) { let d = MTLComputePassDescriptor::new(); self.timers.compute(slot, 7, &d); let e = cb.computeCommandEncoderWithDescriptor(&d).ok_or("compute")?; e.setLabel(Some(&ns("ao"))); e.b(0, &rb, fu); if has(18) { self.pipes.post.ao(&e, t, rw, rh, self.tune.ao[0]) } else { e.t(0, &t.zc); e.t(1, &t.ao[0]); e.run(&self.pipes.ao, rw / 2, rh / 2); e.t(0, &t.ao[0]); e.t(1, &t.ao[1]); e.run(&self.pipes.blur, rw / 2, rh / 2); } e.endEncoding(); }
        { // composite + transparents
            let d = MTLRenderPassDescriptor::new(); for (i, x) in [&t.hdr2, &t.react].into_iter().enumerate() { let a = unsafe { d.colorAttachments().objectAtIndexedSubscript(i) }; a.setTexture(Some(x)); a.setLoadAction(MTLLoadAction::DontCare); a.setStoreAction(MTLStoreAction::Store) } let a = d.depthAttachment(); a.setTexture(Some(&t.depth)); a.setLoadAction(MTLLoadAction::Load); a.setStoreAction(MTLStoreAction::Store); self.timers.render(slot, 8, &d);
            let e = cb.renderCommandEncoderWithDescriptor(&d).ok_or("transparent encoder")?; e.setLabel(Some(&ns("transparent"))); e.setViewport(vpt); e.setScissorRect(clip); e.setFrontFacingWinding(MTLWinding::CounterClockwise); e.fb(0, &rb, fu); e.vb(0, &rb, fu); e.ft(0, &t.hdr); e.ft(1, &t.zc); e.ft(2, &t.ao[1]); e.setDepthStencilState(Some(&self.dss[Z_ALWAYS])); e.setRenderPipelineState(&self.pipes.r[P::Comp as usize]); e.tri();
            e.setDepthStencilState(Some(&self.dss[Z_READ])); e.ft(3, &self.noise); e.ft(5, &self.shadow); e.ft(6, &self.wnm); e.vt(3, &self.noise); e.vt(5, &self.shadow);
            if let (Some(w), Some(o), false) = (world, wato, self.mask || !has(14)) { e.setRenderPipelineState(&self.pipes.r[if self.tune.rich_water { P::Water } else { P::WaterPlain } as usize]); e.vb(1, &rb, o); e.fb(2, &w.heights, 0); e.ft(4, &self.clouds.tex[0]); e.inst(6, w.water.len(), 0); draws += 1 }
            let storm = !self.mask && has(15) && s.storm.map_or(false, |z| z.active && z.radius > 0.5); if storm { match world { Some(w) => e.fb(2, &w.heights, 0), None => e.fb(2, &self.mats, 0) } e.setRenderPipelineState(&self.pipes.r[P::Storm as usize]); for m in [MTLCullMode::Back, MTLCullMode::Front] { e.setCullMode(m); e.inst(192 * 6, 1, 0) } draws += 2 }
            // glass and previews
            bind_geo(&e, 0); e.ft(2, &self.noise); e.ft(3, &self.shadow); e.setCullMode(MTLCullMode::None); let l = &self.lists[0]; for r in l.runs.iter().filter(|r| !r.holo && has(9) && self.meshes.tab.lods[r.lod as usize].count[2] > 0) { e.setRenderPipelineState(&self.pipes.r[P::Glass as usize + r.kind as usize]); draws += run(&e, r, 2) } e.setCullMode(MTLCullMode::Back); for r in l.runs.iter().filter(|r| r.holo) { e.setRenderPipelineState(&self.pipes.r[if r.kind == Kind::Skin { P::HoloK } else { P::Holo } as usize]); for c in 0..3 { draws += run(&e, r, c) } }
            if !parts.is_empty() && has(9) { e.setCullMode(MTLCullMode::None); e.setRenderPipelineState(&self.pipes.r[P::Part as usize]); e.vb(1, &rb, po); e.ft(2, &self.atlas); e.inst(6, parts.len(), 0); draws += 1; tris += parts.len() as u64 * 2 } e.endEncoding();
        }
        // upscale
        let j = vec2(u.jit.x * 0.5 * rw as f32, -u.jit.y * 0.5 * rh as f32); let up = if let Some(m) = &t.scaler { // SAFETY: textures match the descriptor formats/sizes and carry the usages MetalFX asked for.
            unsafe { m.setColorTexture(Some(&t.hdr2)); m.setDepthTexture(Some(&t.depth)); m.setMotionTexture(Some(&t.mot)); m.setOutputTexture(Some(&t.up[1])); m.setReactiveMaskTexture(Some(&t.react)); m.setInputContentWidth(rw as usize); m.setInputContentHeight(rh as usize); m.setPreExposure(1.0); let js = self.dbg[0]; m.setJitterOffsetX(js * j.x); m.setJitterOffsetY(js * j.y); m.setMotionVectorScaleX(self.dbg[1] * rw as f32); m.setMotionVectorScaleY(self.dbg[1] * rh as f32); m.setDepthReversed(true); m.setReset(cut); m.encodeToCommandBuffer(&cb); } t.up[1].clone()
        } else { let (h, o) = (t.up[t.which].clone(), t.up[1 - t.which].clone()); t.which = 1 - t.which; let e = cb.computeCommandEncoder().ok_or("compute")?; e.setLabel(Some(&ns("taau"))); e.b(0, &rb, fu); e.bytes(1, &[cut as u32 as f32, 0.0, 0.0, 0.0]); e.t(0, &t.hdr2); e.t(1, &t.mot); e.t(2, &t.zc); e.t(3, &h); e.t(4, &o); e.t(5, &t.react); e.run(&self.pipes.taa, t.w, t.h); e.endEncoding(); o };
        { let d = MTLComputePassDescriptor::new(); self.timers.compute(slot, 10, &d); let e = cb.computeCommandEncoderWithDescriptor(&d).ok_or("compute")?; e.setLabel(Some(&ns("bloom"))); let bu = |w: u32, h: u32| [w as f32, h as f32, 1.0 / w as f32, 1.0 / h as f32];
            if has(13) && self.tune.glow { for i in 0..BLOOM { let (x, w, h) = &t.bloom[i]; e.bytes(0, &bu(*w, *h)); e.bytes(1, &((i == 0) as u32)); e.t(0, if i == 0 { &up } else { &t.bloom[i - 1].0 }); e.t(1, x); e.run(&self.pipes.down, *w, *h) }
            for i in (0..BLOOM - 1).rev() { let (x, w, h) = &t.bloom[i]; e.bytes(0, &bu(*w, *h)); e.t(0, if i == BLOOM - 2 { &t.bloom[i + 1].0 } else { &t.bloom_up[i + 1] }); e.t(1, x); e.t(2, &t.bloom_up[i]); e.run(&self.pipes.up, *w, *h) } }
            let k = if cut { 1.0 } else { 1.0 - (-(if s.dt > 0.0 { s.dt.min(0.1) } else { 1.0 / 60.0 }) * 9.0).exp() }; e.bytes(0, &[k, (self.studio > 0) as u32 as f32, sun.exposure, 0.0]); e.b(1, &self.expo, 0); e.t(0, &up); e.run(&self.pipes.expo, 1, 1); e.endEncoding(); }
        on_done(&cb, &self.sync, 0, false); cb.commit();
        // ---- final, UI, present ----
        let cb2 = g.cmd("final")?; let drawable = match dst { Dst::Layer => { let w = Instant::now(); self.took = Some(self.next.is_some()); let d = self.next.take().or_else(|| self.layer.nextDrawable()); blocked = w.elapsed().as_secs_f32() * 1e3; d } _ => None }; let target = match (&drawable, &t.out) { (Some(d), _) => Some(d.texture()), (None, Some(o)) => Some(o.clone()), _ => None };
        if let Some(target) = target {
            let d = MTLRenderPassDescriptor::new(); let a = unsafe { d.colorAttachments().objectAtIndexedSubscript(0) }; a.setTexture(Some(&target)); a.setLoadAction(MTLLoadAction::DontCare); a.setStoreAction(MTLStoreAction::Store); self.timers.render(slot, 11, &d); let e = cb2.renderCommandEncoderWithDescriptor(&d).ok_or("final encoder")?; e.setLabel(Some(&ns("final+ui")));
            let calm = has(17) && s.hurt <= 0.0 && s.heal <= 0.0 && s.scope <= 0.0 && s.saturation_loss <= 0.0 && u.fog.w <= 0.0 && !self.mask && self.studio != 2; e.setRenderPipelineState(if calm { &self.pipes.post.calm } else { &self.pipes.r[P::Final as usize] }); let f = |x: f32| x.clamp(0.0, 1.0); e.fbytes(0, &[[f(s.hurt), f(s.heal), f(s.scope), f(s.saturation_loss)], [if self.mask || self.studio == 2 { -1.0 } else { s.time % 1000.0 }, u.fog.w, if t.scaler.is_some() { 0.32 } else { 0.5 } * self.tune.sharpen, if self.tune.glow { 0.16 } else { 0.0 }], [self.tune.vignette, self.tune.gamma, 0.0, 0.0]]); e.fb(1, &self.expo, 0); e.ft(0, &up); e.ft(1, &t.bloom_up[0]); e.tri();
            if !s.ui.cmds.is_empty() && has(12) { e.setRenderPipelineState(&self.pipes.r[P::Ui as usize]); e.vb(0, &rb, uio); e.vbytes(1, &[1.0 / t.w as f32, 1.0 / t.h as f32, 0.0, 0.0]); let (mut lt, mut ls) = (99, None); let full = MTLScissorRect { x: 0, y: 0, width: t.w as usize, height: t.h as usize };
                for c in &s.ui.cmds { if c.count < 3 || (c.first + c.count) as usize > s.ui.verts.len() { continue } let r = match c.scissor { None => full, Some([x, y, w, h]) => { let (x0, y0) = ((x.max(0.0) as usize).min(t.w as usize), (y.max(0.0) as usize).min(t.h as usize)); let (x1, y1) = (((x + w).max(0.0) as usize).min(t.w as usize), ((y + h).max(0.0) as usize).min(t.h as usize)); if x1 <= x0 || y1 <= y0 { continue } MTLScissorRect { x: x0, y: y0, width: x1 - x0, height: y1 - y0 } } };
                    let k = (r.x, r.y, r.width, r.height); if ls != Some(k) { ls = Some(k); e.setScissorRect(r) } if lt != c.tex as usize { lt = c.tex as usize; e.ft(0, &self.ui_tex[lt]) } unsafe { e.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, c.first as usize, c.count as usize) } draws += 1 } }
            e.endEncoding();
        }
        if let (Some(d), Some(q)) = (&drawable, &self.shown) { let (q, id) = (q.clone(), self.tick as u64); let b = block2::RcBlock::new(move |d: std::ptr::NonNull<objc2::runtime::ProtocolObject<dyn MTLDrawable>>| { // SAFETY: Metal passes the drawable that was shown.
            let t = unsafe { d.as_ref() }.presentedTime(); q.lock().unwrap_or_else(|e| e.into_inner()).push((id, t)) }); let d: &objc2::runtime::ProtocolObject<dyn CAMetalDrawable> = d; // SAFETY: Metal copies the block; what it captures is Send + Sync.
            unsafe { d.addPresentedHandler(block2::RcBlock::as_ptr(&b)) } }
        if let Some(d) = &drawable { let d: &objc2::runtime::ProtocolObject<dyn CAMetalDrawable> = d; let d = objc2::runtime::ProtocolObject::from_ref(d); if self.spacing > 0.0 { cb2.presentDrawable_afterMinimumDuration(d, self.spacing) } else { cb2.presentDrawable(d) } }
        on_done(&cb2, &self.sync, 1, true); cb2.commit(); self.slot_seq[slot] = Some((self.sent, self.tick as u64)); self.sent += 1;
        self.scratch = sc; t.prev_vp = u.vp_nj; t.prev_cam = cam.pos; t.prev_time = s.time; t.frame = t.frame.wrapping_add(1); t.fresh = false;
        let r = &self.timers.raw; let gap = (r[10][0] - r[8][3]) as f32; let mut p = self.timers.ms; p[9] = if gap > 0.0 && gap < 50.0 { gap } else { 0.0 }; self.stats = RenderStats { gpu_ms: self.sync.gpu_ms(), cpu_ms: t0.elapsed().as_secs_f32() * 1000.0 - blocked, draws, tris, scale: self.scale, passes: p }; Ok(())
    }
}
impl Drop for Renderer { fn drop(&mut self) { self.sync.drain() } }

fn add_inst(tab: &[MeshGpu], insts: &mut Vec<Instance>, dynr: &mut Vec<DynObj>, mesh: MeshId, i: &Instance, bones: Option<u32>) {
    let Some(m) = tab.get(mesh.0 as usize) else { return }; let mut i = *i; let sc = i.xform.x_axis.xyz().length().max(i.xform.y_axis.xyz().length()).max(i.xform.z_axis.xyz().length()); if !sc.is_finite() || !(sc > 1e-5) || insts.len() >= 1 << 22 { return }
    let y = |v: f32| (((v + 32.0) / 64.0).clamp(0.0, 1.0) * 65535.0) as u32; i.tint.w = f32::from_bits(bones.unwrap_or(0)); i.tint2.w = f32::from_bits(y(m.y[0]) | y(m.y[1]) << 16); if m.worn && i.fx.z > 0.01 && i.fx.y < 0.5 { i.fx.z += 1.0 } let f = i.fx; let r = m.radius * sc * if bones.is_some() { 1.45 } else { 1.0 };
    dynr.push(DynObj { c: i.xform.transform_point3(m.center), r, mesh: mesh.0, inv_scale: 1.0 / sc, skin: bones.is_some(), moves: !i.xform.abs_diff_eq(i.prev, 1e-3), fx: f.x < 0.999 || f.z.abs() > 0.004 || f.w > 0.001 || f.y < -0.5, holo: f.y > 0.5 }); insts.push(i);
}
fn decal(d: &Decal) -> DecU { let n = d.nrm.normalize_or(Vec3::Y); let a = if n.y.abs() > 0.95 { Vec3::X } else { Vec3::Y.cross(n).normalize() }; let b = n.cross(a); let (s, c) = d.rot.sin_cos(); let (x, y) = (a * c + b * s, b * c - a * s); let k = 1.0 / d.size.max(0.01); let kz = 1.0 / (d.size * 0.6).clamp(0.12, 2.0); let row = |v: Vec3, k: f32| [v.x * k, v.y * k, v.z * k, -v.dot(d.pos) * k]; DecU { r: [row(x, k), row(y, k), row(n, kz)], color: d.color.into(), misc: [(d.sprite % 64) as f32, d.size, 0.0, 0.0] } }
fn grass_tiles(w: &World, cam: Vec3, v: &View, out: &mut [Vec<GTile>; 3]) {
    let r = GRASS_LODS[2].1; let hf = &w.data.terrain.hf; let (cx, cz) = ((cam.x / 4.0).floor() as i32, (cam.z / 4.0).floor() as i32); let k = (r / 4.0).ceil() as i32; let ext = (hf.n - 1) as f32 * hf.spacing; let tint = &w.data.terrain.tint; let n = hf.n as i32;
    for z in cz - k..=cz + k { for x in cx - k..=cx + k { let o = vec2(x as f32, z as f32) * 4.0; let q = o - hf.origin; if q.x < 0.0 || q.y < 0.0 || q.x + 4.0 > ext || q.y + 4.0 > ext { continue } let near = vec2(cam.x.clamp(o.x, o.x + 4.0), cam.z.clamp(o.y, o.y + 4.0)).distance(vec2(cam.x, cam.z)); if near > r { continue }
        let g = |a: f32, b: f32| hf.height(o.x + a, o.y + b); let h = [g(0.0, 0.0), g(4.0, 0.0), g(0.0, 4.0), g(4.0, 4.0), g(2.0, 2.0)]; let (lo, hi) = h.iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(*h), a.1.max(*h))); if hi < 0.3 || (cam.y - hi).abs() > r + 60.0 || !v.aabb(vec3(o.x - 0.5, lo - 0.5, o.y - 0.5), vec3(o.x + 4.5, hi + 1.2, o.y + 4.5)) { continue }
        let (i, j) = (((q.x + 2.0) / hf.spacing) as i32, ((q.y + 2.0) / hf.spacing) as i32); let e = (3.0 / hf.spacing).ceil() as i32; let mut any = tint.len() != (n * n) as usize; for (a, b) in [(0, 0), (e, e), (-e, e), (e, -e), (-e, -e), (e, 0), (-e, 0), (0, e), (0, -e)] { let (a, b) = ((i + a).clamp(0, n - 1), (j + b).clamp(0, n - 1)); any |= tint.get((b * n + a) as usize).map_or(false, |t| t[3] > 8) } if !any { continue }
        let l = if near < GRASS_LODS[0].1 { 0 } else if near < GRASS_LODS[1].1 { 1 } else { 2 }; out[l].push(GTile { o: o.into(), n: 0.0, segs: 0.0 }) } }
}
