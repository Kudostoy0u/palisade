//! Asset pipeline: every registry, the material arrays, the island and the item icons, generated in parallel and cached by content key.
use crate::{cli::Opts, paths::Paths, world_cache};
use pal_cloth::canopy::Wing;
use pal_core::{material::MaterialTextures, *};
use crate::gfx::{RenderInit, Renderer};
use rayon::prelude::*;
use std::{path::{Path, PathBuf}, sync::{Arc, Mutex}, time::Instant};

/// A gun in pieces: what the hands must know about it, and its meshes, the body first and then one per part in the order of `GunRig::parts`.
pub struct GunMeshes { pub rig: pal_character::GunRig, pub body: MeshId, pub parts: [Option<MeshId>; pal_character::PARTS] }
fn gun_meshes(k: ItemKind, r: &MeshRegistry) -> Option<GunMeshes> {
    use pal_character::{GunRig, RigPart, Role}; let g = pal_gear::guns::parts::gun(k.mesh_name())?; let body = r.get(&format!("{}_body", g.mesh))?; let mut rig = GunRig { fore: pal_character::Fore::of(g.mesh), left: g.sockets.left_hand, sight: g.sockets.sight.y, ..Default::default() }; let mut parts = [None; pal_character::PARTS];
    for (n, p) in g.parts.iter().take(pal_character::PARTS).enumerate() { rig.parts[n] = Some(RigPart { role: Role::of(p.name), pivot: p.pivot, axis: p.axis, travel: p.travel, hand: p.hand }); parts[n] = Some(r.get(&format!("{}_{}", g.mesh, p.name))?) }
    Some(GunMeshes { rig, body, parts })
}
/// Mesh handles the scene needs every frame, resolved once. Missing art is logged and simply not drawn.
pub struct Ids {
    pub items: [Option<MeshId>; ITEM_KINDS], pub guns: [Option<GunMeshes>; ITEM_KINDS], pub outfits: Vec<Option<MeshId>>, /// without cape and back gear, for people in seats; the ordinary outfit where there is none
    pub seated: Vec<Option<MeshId>>, pub backpacks: Vec<Option<MeshId>>,
    pub chest_closed: Option<MeshId>, pub chest_open: Option<MeshId>, pub bonded_closed: Option<MeshId>, pub bonded_open: Option<MeshId>, pub ammo_box: Option<MeshId>, pub crate_: Option<MeshId>, pub chute: Option<MeshId>,
    pub glider: Option<MeshId>, /// the glider in flight, with a sail that moves
    pub sail: Option<MeshId>, pub courier: Option<MeshId>, pub rotor: Option<MeshId>, pub rocket: Option<MeshId>,
}
impl Ids {
    fn new(r: &MeshRegistry) -> Ids {
        let g = |n: &str| { let i = r.get(n); if i.is_none() { crate::warn!("assets", "missing mesh {n}") } i };
        Ids { items: std::array::from_fn(|i| { let k = ItemKind::ALL[i]; match k.borrows() { Some(l) => r.get(k.mesh_name()).or_else(|| r.get(l.mesh_name())), None => g(k.mesh_name()) } }), guns: std::array::from_fn(|i| gun_meshes(ItemKind::ALL[i], r)), /* unfinished items show the model they borrow, silently */ outfits: (0..pal_character::OUTFITS).map(|i| g(&format!("outfit/{i}"))).collect(), seated: (0..pal_character::OUTFITS).map(|i| r.get(&format!("outfit/{i}/seated"))).collect(), backpacks: ["a", "b", "c"].map(|c| g(&format!("gear/backpack_{c}"))).to_vec(),
            chest_closed: g("gear/chest_closed"), chest_open: g("gear/chest_open"), bonded_closed: g("gear/bonded_closed"), bonded_open: g("gear/bonded_open"), ammo_box: g("gear/ammo_box"), crate_: g("gear/supply_crate"), chute: g("gear/supply_chute"),
            glider: g("gear/glider"), sail: g(SAIL), courier: g("gear/courier"), rotor: g("gear/courier_rotor"), rocket: g("gear/rocket") }
    }
}
const SAIL: &str = "gear/glider/sail";
pub struct Assets { /// how the flying glider hangs on its bones, shared by everybody (scene.rs)
    pub wing: Option<Arc<Wing>>, pub reg: Arc<MeshRegistry>, pub world: Arc<WorldData>, /// moving cape and hem of outfit 0, see `connect::cape`
    pub cape: Option<crate::connect::cape::Wardrobe>, pub ids: Ids, /// glass of every mesh (ending.rs)
    pub panes: Arc<crate::ending::Panes> }
/// Everything the renderer wants at creation.
pub struct GpuData { pub materials: MaterialTextures, pub items: Image, /// meshes with their own baked textures
    pub hero: Vec<hero::HeroSet> }

#[derive(Default)]
pub struct Progress(Mutex<(String, f32)>);
impl Progress {
    pub fn set(&self, label: &str, f: f32) { let mut p = self.0.lock().unwrap_or_else(|e| e.into_inner()); if !label.is_empty() { p.0 = label.into() } p.1 = p.1.max(f) }
    fn add(&self, f: f32) { self.0.lock().unwrap_or_else(|e| e.into_inner()).1 += f }
    pub fn get(&self) -> (String, f32) { self.0.lock().unwrap_or_else(|e| e.into_inner()).clone() }
}

type Register = fn(&mut MeshRegistry);
/// Props of the island's regions, one list per designer (docs/REGIONS.md). A new region only needs its line in `pal_props::REGIONS`.
fn regions(reg: &mut MeshRegistry) {
    let all: Vec<_> = pal_props::REGIONS.iter().flat_map(|(key, list)| list.iter().map(move |q| (*key, q))).collect(); let built: Vec<_> = all.par_iter().map(|(_, q)| pal_props::clutter::build(q)).collect();
    for ((key, q), (l, s)) in all.into_iter().zip(built) { reg.add_lods(&format!("{key}/{}", q.name), l, s); }
}
/// What is made from the meshes of other groups. Not cached: it takes milliseconds.
fn finish(reg: &mut MeshRegistry) { pal_props::lobby_disc::register(reg); pal_living::models::register(reg); pal_living::shards::register(reg); pal_fx::register(reg); pal_world::register(reg) } // after the merge: the open fridge is made from the closed one
const GROUPS: [(&str, &str, Register); 9] = [
    ("gear", env!("PAL_KEY_GEAR"), pal_gear::register), ("nature", env!("PAL_KEY_NATURE"), pal_props::nature::register), ("kit", env!("PAL_KEY_KIT"), pal_props::kit::register),
    ("clutter", env!("PAL_KEY_CLUTTER"), pal_props::clutter::register), ("regions", env!("PAL_KEY_REGIONS"), regions), ("build", env!("PAL_KEY_BUILD"), pal_build::register), ("character", env!("PAL_KEY_CHARACTER"), pal_character::register),
    ("vehicle", env!("PAL_KEY_VEHICLE"), pal_vehicle::models::register), ("sandbox", env!("PAL_KEY_SANDBOX"), pal_sandbox::register), // placed by the match, not by the island: keep it out of `content_key`
];
/// Changes whenever any generated content could change.
pub fn content_key() -> u64 { GROUPS.iter().filter(|g| !matches!(g.0, "sandbox" | "vehicle")).map(|g| g.1).chain([env!("PAL_KEY_WORLD")]).flat_map(|s| s.bytes()).fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }

/// Finished content inside the app bundle (tools/bundle.sh puts it there). Read only; what is missing is generated into the player's cache.
pub(crate) fn shipped() -> Option<PathBuf> { std::env::current_exe().ok().and_then(|e| Some(e.parent()?.parent()?.join("Resources/content"))).filter(|d| d.is_dir()) }
/// "Preview 23:55 baa89609" in an app that is not a stamped release (`release.sh preview` writes the file), else None. Shown in the window title and the menu.
pub fn preview_name() -> Option<String> {
    let text = std::fs::read_to_string(shipped()?.join("preview.txt")).ok()?;
    Some(text.trim().chars().take(60).collect::<String>()).filter(|t| !t.is_empty())
}
/// The names of all generated files this program asks for, for tools/bundle.sh.
pub fn content_files(seed: u64) -> Vec<String> {
    let mut v: Vec<String> = GROUPS.iter().map(|(n, k, _)| format!("mesh_{n}_{k}.bin")).collect();
    v.extend([format!("textures_{}", env!("PAL_KEY_TEXTURES")), format!("world_{seed}_{:016x}.bin", content_key()), "items_cells.bin".into()]);
    v.extend(env!("PAL_HERO").split(',').filter_map(|p| p.split_once(':')).map(|(a, k)| format!("hero_{a}_{k}.bin"))); v
}

/// Generate or load everything on the calling thread plus the global rayon pool. `Err` is a message fit for the player.
pub fn load(o: &Opts, paths: &Paths, prog: &Progress) -> Result<(Assets, GpuData), String> {
    let t0 = Instant::now(); let shipped = shipped(); let file = |n: String| { let c = paths.cache.join(&n); match &shipped { Some(d) if !o.bake && !c.exists() && d.join(&n).exists() => d.join(n), _ => c } }; let mut keep = vec![];
    prog.set("Unpacking field kit", 0.02);
    let names: Vec<PathBuf> = GROUPS.iter().map(|(n, k, _)| { let f = format!("mesh_{n}_{k}.bin"); keep.push(f.clone()); file(f) }).collect();
    let tex_dir = format!("textures_{}", env!("PAL_KEY_TEXTURES")); keep.push(tex_dir.clone()); let tex_dir = file(tex_dir);
    let world_file = format!("world_{}_{:016x}.bin", o.world_seed, content_key()); keep.push(world_file.clone()); let world_file = file(world_file);
    let items_file = "items_cells.bin".to_string(); keep.push(items_file.clone()); let items_file = file(items_file); // keyed per picture inside
    let packs: Vec<(&str, String)> = env!("PAL_HERO").split(',').filter_map(|p| p.split_once(':')).filter(|p| !HERO_LATER.contains(&p.0) || std::env::var_os("PAL_HERO_DIR").is_some()).map(|(a, k)| (a, format!("hero_{a}_{k}.bin"))).collect(); keep.extend(packs.iter().map(|p| p.1.clone()));
    paths.prune_cache(&keep);

    let guard = |what: &str, f: &mut dyn FnMut()| -> Result<(), String> { std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| format!("{what} failed: {}", crate::crash::payload(&*e))) };
    let (mut materials, mut world_side): (Option<MaterialTextures>, Result<(MeshRegistry, WorldData, Image), String>) = (None, Err("not started".into())); let mut mat_err = Ok(());
    rayon::join(
        || { mat_err = guard("Materials", &mut || { let _ = std::fs::create_dir_all(&tex_dir); let t = Instant::now(); materials = Some(pal_textures::build_materials(&tex_dir)); prog.add(0.3); crate::info!("assets", "materials {:.2}s", t.elapsed().as_secs_f32()) }) },
        || world_side = (|| {
            let regs: Vec<Result<MeshRegistry, String>> = GROUPS.par_iter().zip(&names).map(|((n, _, f), path)| {
                let t = Instant::now();
                if !o.no_cache { if let Some(r) = MeshRegistry::load(path) { prog.add(0.04); crate::info!("assets", "{n}: {} meshes from cache {:.2}s", r.meshes.len(), t.elapsed().as_secs_f32()); return Ok(r) } }
                let mut r = MeshRegistry::new(); guard(n, &mut || f(&mut r))?;
                if !o.no_cache { if let Err(e) = save_registry(&r, path) { crate::warn!("assets", "cannot cache {n}: {e}") } }
                prog.add(0.04); crate::info!("assets", "{n}: {} meshes built {:.2}s", r.meshes.len(), t.elapsed().as_secs_f32()); Ok(r)
            }).collect();
            let mut reg = MeshRegistry::new(); for r in regs { reg.merge(r?) } finish(&mut reg);
            prog.set("Charting the Shoals", 0.0);
            let (world, items) = rayon::join(|| -> Result<WorldData, String> {
                let t = Instant::now();
                if !o.no_cache { if let Some(w) = world_cache::load(&world_file, &reg) { crate::info!("assets", "world from cache {:.2}s", t.elapsed().as_secs_f32()); return Ok(w) } }
                let mut w = None; guard("Island", &mut || { let mut i = pal_world::generate(o.world_seed, &reg); pal_living::furnish(&mut i, &reg, o.world_seed); w = Some(i) })?; let w = w.ok_or("Island missing")?;
                if !o.no_cache { if let Err(e) = world_cache::save(&w, &reg, &world_file) { crate::warn!("assets", "cannot cache world: {e}") } }
                crate::info!("assets", "world built {:.2}s: {} objects, {} loot, {} places", t.elapsed().as_secs_f32(), w.objects.len(), w.loot.len(), w.pois.len()); Ok(w)
            }, || item_sheet(&reg, o, &items_file));
            if o.bake { planted(o.world_seed, &reg)? }
            if o.bake && !o.no_cache { crate::item_icons::verify(&reg, &items_file)? } // a bake without every picture is a failed bake (QA-018)
            prog.add(0.2); Ok((reg, world?, items)) // hero meshes come later: the pictures are drawn from the ordinary ones, whose uvs fit the shared materials
        })());
    mat_err?; let (mut reg, world, items) = world_side?; let cape = if crate::connect::cape::wanted() { let t = Instant::now(); let c = crate::connect::cape::Wardrobe::new(&mut reg); crate::info!("assets", "cloth {:.2}s", t.elapsed().as_secs_f32()); c } else { None }; // before the packs: they replace near meshes by name
    let mut hero = hero_packs(&mut reg, &packs, paths, o); let wing = sail(&mut reg, &mut hero);
    crate::info!("assets", "all content ready in {:.2}s ({:.0} MB resident)", t0.elapsed().as_secs_f32(), crate::threads::rss_mb());
    let ids = Ids::new(&reg);
    Ok((Assets { cape, wing, panes: Arc::new(crate::ending::panes(&reg)), reg: Arc::new(reg), world: Arc::new(world), ids }, GpuData { materials: materials.ok_or("Materials missing")?, items, hero }))
}
/// The glider once more as a skinned mesh. Made after the baked meshes are in place, so that both have the same uvs and draw with the same textures.
fn sail(reg: &mut MeshRegistry, hero: &mut [hero::HeroSet]) -> Option<Arc<Wing>> {
    let rigid = reg.get("gear/glider").map(|i| reg.asset(i)).filter(|a| !a.lods.is_empty())?; let wing = Wing::new(&rigid.lods);
    let lods = wing.lods.iter().cloned().zip(rigid.lod_dist.iter().copied()).collect(); reg.add_lods(SAIL, lods, vec![]);
    for s in hero.iter_mut().filter(|s| s.name == "gear/glider") { s.also.push(SAIL.into()) } Some(Arc::new(wing))
}
fn save_registry(r: &MeshRegistry, path: &std::path::Path) -> std::io::Result<()> { let tmp = path.with_extension(format!("tmp{}", std::process::id())); r.save(&tmp)?; std::fs::rename(&tmp, path) }

/// The item pictures. Drawing them takes minutes of processor time, so only `--bake` (on the build box) does it. Without a baked file the slots stay empty.
fn item_sheet(reg: &MeshRegistry, o: &Opts, path: &Path) -> Image {
    use item_atlas::*;
    // Playing only reads: drawing the pictures takes minutes of processor time and belongs to the bake.
    let im = if o.bake || o.no_cache { Some(crate::item_icons::atlas(reg, if o.no_cache { None } else { Some(path) })) } else { crate::item_icons::baked(path) };
    let Some(mut im) = im else { crate::warn!("assets", "no baked item pictures: slots stay empty"); return Image::new(8, pal_ui::ITEM_ROWS) };
    pal_ui::draw::measure_items(&im.px, im.w); // real outlines, for even margins in the slots
    // The portraits are the first rows. Until the interface reads the whole sheet it gets exactly the rows it knows.
    if pal_ui::ITEM_ROWS < ROWS { im.h = pal_ui::ITEM_ROWS * CELL; im.px.truncate((im.w * im.h) as usize) } im
}
/// Packs whose baker has not released them yet.
/// `pal_world` leaves a field bare, without a word, when its plant has no mesh: that is how promotion 2 shipped a farm without crops. A bake says so and fails.
fn planted(seed: u64, reg: &MeshRegistry) -> Result<(), String> {
    let mut bare: Vec<String> = pal_world::pois::author(seed).crops.iter().map(|f| format!("nature/crop_{}_a", f.kind.mesh())).filter(|n| reg.get(n).is_none()).collect(); bare.sort(); bare.dedup();
    if bare.is_empty() { Ok(()) } else { Err(format!("planted fields without a mesh: {}", bare.join(", "))) }
}
const HERO_LATER: &[&str] = &[];
/// Put baked meshes in place of the ordinary ones and return their textures. A pack is taken whole or not at all: its uvs make no sense on the
/// shared materials. Missing packs are baked by scripts/bake.sh, which reads the `hero missing` lines.
/// `PAL_HERO_DIR=<dir>` (while painting) takes the newest pack of each asset from there, whatever its key.
fn hero_packs(reg: &mut MeshRegistry, packs: &[(&str, String)], paths: &Paths, o: &Opts) -> Vec<hero::HeroSet> {
    if o.no_cache { return vec![] } let t = Instant::now(); let dev = std::env::var_os("PAL_HERO_DIR").map(PathBuf::from);
    let newest = |asset: &str| { let d = dev.as_ref()?; let pre = format!("hero_{asset}_"); std::fs::read_dir(d).ok()?.flatten().filter(|e| e.file_name().to_string_lossy().starts_with(&pre)).max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok()).map(|e| { crate::warn!("assets", "{asset}: development pack {}", e.path().display()); e.path() }) };
    let shipped = shipped(); let mut out = vec![];
    let read: Vec<Option<hero::HeroPack>> = packs.par_iter().map(|(a, f)| newest(a).into_iter().chain(shipped.iter().map(|d| d.join(f))).chain([paths.cache.join(f)]).find(|p| p.exists()).and_then(|p| {
        let h = hero::HeroPack::load(&p); if h.is_none() { crate::warn!("assets", "UNREADABLE PACK for {a}: {} is there but cannot be read", p.display()) } h })).collect();
    for ((asset, _), pack) in packs.iter().zip(read) {
        let Some(p) = pack else { if o.bake { println!("hero missing {asset}") } else { crate::info!("assets", "no baked textures for {asset}: shared materials") } continue };
        if p.sets.is_empty() || p.sets.iter().any(|s| !s.valid() || p.reg.get(&s.name).is_none()) || p.reg.meshes.iter().any(|m| reg.get(&m.name).is_none() || m.lods.is_empty()) { crate::warn!("assets", "baked textures for {asset} do not fit this game: shared materials"); continue }
        for mut m in p.reg.meshes {
            // A pack may hold only the near versions; the ordinary far ones stay, on the shared materials.
            if let Some(old) = reg.get(&m.name).map(|i| reg.asset(i)) { let n = m.lods.len(); if n < old.lods.len() { m.lods.extend_from_slice(&old.lods[n..]); m.lod_dist = old.lod_dist.clone() } } reg.replace(m);
        } out.extend(p.sets)
    }
    crate::info!("assets", "{} hero sets, {:.1} MB, {:.2}s", out.len(), out.iter().map(|s| s.albedo.len() + s.normal.len() + s.orm.len()).sum::<usize>() as f32 / 1e6, t.elapsed().as_secs_f32()); out
}

/// Fonts and icons are needed before anything else, to draw the loading screen.
pub struct UiArt { pub font: (u32, u32, Vec<u8>), pub icons: Image }
/// The renderer may be built on the loader thread and then moved to the main thread.
pub struct Moved<T>(pub T);
// SAFETY: the value is constructed on one thread and handed over exactly once through a channel; Metal objects have no thread affinity.
unsafe impl<T> Send for Moved<T> {}

pub fn make_renderer(a: &mut Assets, g: &GpuData, ui: &UiArt, fx_atlas: &Image) -> Result<Renderer, String> { make_renderer_at(a, g, ui, fx_atlas, &Tuning::default()) }
/// The same for a graphics quality; the size of textures is settled here for the whole run.
pub fn make_renderer_at(a: &mut Assets, g: &GpuData, ui: &UiArt, fx_atlas: &Image, tune: &Tuning) -> Result<Renderer, String> {
    let t = Instant::now();
    let mut r = Renderer::with_quality(&RenderInit { reg: &a.reg, materials: &g.materials, fx_atlas, font: (ui.font.0, ui.font.1, &ui.font.2), icons: &ui.icons, items: &g.items }, tune)?;
    let t1 = t.elapsed().as_secs_f32(); r.set_world(a.world.clone()); if let Err(e) = r.set_hero(&a.reg, &g.hero) { crate::warn!("assets", "hero textures: {e}") }
    crate::info!("assets", "renderer {t1:.2}s, world upload {:.2}s", t.elapsed().as_secs_f32() - t1);
    // Geometry now lives in GPU buffers; keep only names, bounds and collision shapes on the CPU.
    if let Some(reg) = Arc::get_mut(&mut a.reg) { for m in &mut reg.meshes { for l in &mut m.lods { *l = MeshData::default() } } }
    Ok(r)
}
/// A renderer that knows only fonts and icons, for the loading screen.
pub fn boot_renderer(ui: &UiArt) -> Result<Renderer, String> {
    let layers = material::MATS.len() as u32; let block = [0u8; 16].repeat(layers as usize);
    let mats = MaterialTextures { size: 4, mips: 1, layers, albedo: block.clone(), nrm: block }; let one = Image { w: 8, h: 8, px: vec![[255; 4]; 64] };
    Renderer::new(&RenderInit { reg: &MeshRegistry::new(), materials: &mats, fx_atlas: &one, font: (ui.font.0, ui.font.1, &ui.font.2), icons: &ui.icons, items: &one })
}
#[cfg(test)] mod tests { use super::*;
    /// Every mesh the island asks for is one the game registers: against the real list, not `pal_props::register`.
    #[test] fn every_name_on_the_island_is_known() {
        let regs: Vec<_> = GROUPS.par_iter().map(|(_, _, f)| { let mut r = MeshRegistry::new(); f(&mut r); r }).collect(); let mut reg = MeshRegistry::new(); for r in regs { reg.merge(r) } finish(&mut reg);
        let g = pal_world::generate_full(pal_world::ISLAND_SEED, &reg); assert!(g.missing.is_empty(), "the island asks for {} meshes the game does not register: {}", g.missing.len(), g.missing.join(", ")); planted(pal_world::ISLAND_SEED, &reg).unwrap();
    }
    /// Against the island and the meshes the game really uses: every street lamp has a dark version, and a shot into its glass brings it.
    #[test] fn street_lamps_of_the_island_go_out() {
        let regs: Vec<_> = GROUPS.par_iter().map(|(_, _, f)| { let mut r = MeshRegistry::new(); f(&mut r); r }).collect(); let mut reg = MeshRegistry::new(); for r in regs { reg.merge(r) } finish(&mut reg);
        let mut w = pal_world::generate(pal_world::ISLAND_SEED, &reg); pal_living::furnish(&mut w, &reg, pal_world::ISLAND_SEED); let post = reg.id("clutter/lamp_post"); let w = Arc::new(w);
        let mut sim = pal_sim::Sim::new(w.clone(), &reg, &pal_sim::SimConfig { seed: 3, bots: 1, ground_start: true }); let mut live = pal_living::Living::new(&sim, &reg); let m = &reg.asset(post).lods[0];
        let v: Vec<Vec3> = m.verts.iter().filter(|v| v.emis > 24).map(|v| v.p()).collect(); println!("{} lamps shine, {} posts, {} glowing corners of {}", live.lamps.count(), w.objects.iter().filter(|o| o.mesh == post).count(), v.len(), m.verts.len());
        let glass = v.iter().sum::<Vec3>() / v.len().max(1) as f32; let (mut n, mut out) = (0, 0); for (i, o) in w.objects.iter().enumerate().filter(|(_, o)| o.mesh == post) { n += 1; let c = o.pos + o.rot * (glass * o.scale); let e = sim.events.len(); sim.events.push(GameEvent::Tracer { actor: 0, item: ItemKind::Pistol, from: c + vec3(3.0, -1.5, 2.0), to: c });
            live.lamps.step(&mut sim, e); match live.look(&w, i as u32, 0.0) { Some(d) if reg.asset(d.mesh).name.starts_with("dark/") => out += 1, d => println!("{i} at {} scale {}: {:?}", o.pos, o.scale, d.map(|d| reg.asset(d.mesh).name.to_string())) } }
        assert!(n > 10 && out == n, "{out} of {n} went out");
    }
}
