//! Simulated cloth on people (pal_cloth): Datum's survey cape and coat hem, in the match and on the title screen. Picture only, nothing flows back into the game.
//! The body is a second mesh without the modelled stand-ins; beyond `FAR` the ordinary outfit is drawn, stand-ins included, and the cloth costs nothing.
use pal_character::{body::hero::Datum, Animator};
use pal_cloth::{wardrobe, ClothSim, Detail, Inputs, Rig, Wind};
use pal_core::*;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};

const BARE: &str = "outfit/0/bare";
/// Metres (as seen through a scope) to which the cloth moves at all.
const FAR: f32 = 55.0;
/// The switch: `false` draws the ordinary outfit, and nothing of this file runs.
pub const CAPE: bool = false;
/// Loads the cloth all the same, for pictures and measurements; then `cape on` and `cape off` in a script put it on and take it off.
const TRY: &str = "PALISADE_CAPE";
static ON: AtomicBool = AtomicBool::new(true);

pub fn wanted() -> bool { CAPE || std::env::var_os(TRY).is_some() }

pub struct Wardrobe { rig: Arc<Rig>, pub bare: MeshId, ids: Vec<Option<MeshId>> }
impl Wardrobe {
    /// While loading, after the groups are merged. None if the outfit is not there: the ordinary mesh is drawn then.
    pub fn new(reg: &mut MeshRegistry) -> Option<Wardrobe> {
        let bare = reg.get(BARE)?; let hero = Datum::new(); let mut a = Animator::new(); for _ in 0..120 { a.update(&AnimInput { grounded: true, ..Default::default() }, 1.0 / 60.0, 0, &|_, _| 0.0) }
        let rig = wardrobe::datum(reg.asset(bare).lods.first()?, &hero.cape_pins(), &hero.tail_pins(), &a.palette); if rig.garments.iter().any(|g| reg.get(&g.cloth.name).is_some()) { return None }
        rig.register(reg); let ids = rig.ids(reg); Some(Wardrobe { rig: Arc::new(rig), bare, ids })
    }
}
/// What one person wears.
pub struct Worn { sim: ClothSim, on: bool }
/// Where one person is this frame.
pub struct Wearer<'a> { pub outfit: u8, /// metres to the camera, scope counted; 0 = the one the player watches; None = not drawn
    pub dist: Option<f32>, pub bones: &'a [Mat4], pub root: Mat4, /// a point below the feet
    pub ground: Option<Vec3>, /// height of the surface around a swimmer
    pub water: Option<f32> }
/// Does the cloth of this person move at this distance?
fn near(outfit: u8, dist: f32) -> bool { dist < FAR && outfit as usize % pal_character::OUTFITS_READY == 0 && ON.load(Ordering::Relaxed) }
/// Every frame for every actor, after its pose, with the time since that actor's last pose.
pub fn dress(worn: &mut Option<Worn>, w: Option<&Wardrobe>, p: &Wearer, time: f32, dt: f32) {
    let near = p.dist.filter(|d| near(p.outfit, *d));
    let (Some(w), Some(d)) = (w, near) else { if let Some(c) = worn { c.on = false } return };
    let c = worn.get_or_insert_with(|| Worn { sim: ClothSim::new(w.rig.clone()), on: false }); if !c.on { c.sim.reset(); c.on = true }
    if dt <= 0.0 { c.sim.freeze(); return }
    // Full costs six times Near: only the person in the middle of the picture gets it.
    let level = if d < 0.01 { Detail::Full } else if d < 30.0 { Detail::Near } else { Detail::Far };
    // In water there is no wind and no floor to lie on; what is below the surface floats and trails.
    c.sim.set_water(p.water); let (wind, ground) = if p.water.is_some() { (Wind::CALM, None) } else { (Wind::default(), p.ground.map(|g| (g, Vec3::Y))) };
    c.sim.update(&Inputs { bones: p.bones, root: p.root, time, wind, ground, extra: &[] }, dt.min(0.1), level)
}
/// Not in the picture at all, or in the Courier.
pub fn off(worn: &mut Option<Worn>) { if let Some(c) = worn { c.on = false } }
/// The body mesh to draw instead of the ordinary one.
pub fn body(worn: &Option<Worn>, w: Option<&Wardrobe>) -> Option<MeshId> { worn.as_ref().filter(|c| c.on).and(w).map(|w| w.bare) }
/// With the body's own instance, so that cloth dissolves, flashes and fades with it.
pub fn submit(worn: &Option<Worn>, w: Option<&Wardrobe>, inst: scene::Instance, out: &mut scene::FrameScene) { if let (Some(c), Some(w)) = (worn.as_ref().filter(|c| c.on), w) { c.sim.submit(&w.ids, inst, out) } }
pub fn cheat(on: bool) { ON.store(on, Ordering::Relaxed) }

#[cfg(test)]
mod t { use super::*;
    #[test] fn cloth_goes_on_and_comes_off_and_bones_stay_in_step() {
        let mut reg = MeshRegistry::new(); pal_character::body::register(&mut reg); let t = std::time::Instant::now(); let w = Wardrobe::new(&mut reg).unwrap(); println!("wardrobe {:.0} ms", t.elapsed().as_secs_f32() * 1e3); assert!(w.ids.iter().all(|i| i.is_some()) && w.ids.len() == 2);
        let mut a = Animator::new(); let ai = AnimInput { grounded: true, ..Default::default() }; let mut worn = None; let mut out = scene::FrameScene::default(); let inst = scene::Instance::new(Mat4::IDENTITY);
        let on = |worn: &mut Option<Worn>, a: &Animator, outfit: u8, dist: Option<f32>, t: f32| dress(worn, Some(&w), &Wearer { outfit, dist, bones: &a.palette, root: Mat4::IDENTITY, ground: Some(Vec3::ZERO), water: None }, t, 1.0 / 60.0);
        for f in 0..90 { a.update(&ai, 1.0 / 60.0, 0, &|_, _| 0.0); on(&mut worn, &a, 0, Some(0.0), f as f32 / 60.0) }
        assert_eq!(body(&worn, Some(&w)), Some(w.bare)); submit(&worn, Some(&w), inst, &mut out); assert_eq!(out.skinned.len(), 2); assert_eq!(out.bones.len(), out.prev_bones.len()); assert!(out.bones.iter().all(|m| m.is_finite()));
        // too far, another outfit, not drawn: the ordinary body
        for (o, d) in [(0, Some(80.0)), (1, Some(5.0)), (0, None)] { on(&mut worn, &a, o, d, 2.0); assert_eq!(body(&worn, Some(&w)), None); out.skinned.clear(); submit(&worn, Some(&w), inst, &mut out); assert!(out.skinned.is_empty()) }
    }
}
