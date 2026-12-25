//! Long hair that moves (pal_cloth::hair), in the match, on the title screen and in the lobby. Picture only, nothing flows back into the game.
//!
//! Outfits with loose hair have a second mesh whose hair hangs on extra bones behind the skeleton's. It is drawn for people whose hair was combed this
//! frame; everybody else, and every outfit without loose hair, is drawn as before.
use crate::{assets::Assets, scene::ActorVis};
use pal_cloth::{hair::{Hair, HairRig, Wearer}, Wind};
use pal_core::*;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc};

/// The switch: `false` draws the ordinary outfits, and nothing of this file runs. `hair on` and `hair off` in a script do the same for a running game.
pub const HAIR: bool = true;
static ON: AtomicBool = AtomicBool::new(true);
/// Metres (as seen through a scope) to which hair is simulated. Over the last ones it blends into the animator's single bend.
pub const FAR: f32 = 25.0;
const BLEND: f32 = 4.0;

struct Head {
    rig: Arc<HairRig>,
    mesh: MeshId,
}

/// The outfits whose hair can move, by outfit number.
#[derive(Default)]
pub struct Heads(Vec<Option<Head>>);

impl Heads {
    /// While loading, after the baked meshes are in place, so that both versions share uvs and textures.
    pub fn new(reg: &mut MeshRegistry, hero: &mut [hero::HeroSet]) -> Heads {
        if !HAIR { return Heads::default() }
        let head = |i: usize| {
            let name = format!("outfit/{i}");
            let outfit = reg.get(&name).map(|id| reg.asset(id))?;
            let rig = HairRig::new(&outfit.lods)?;
            let moving = format!("{name}/hair");
            if reg.get(&moving).is_some() { return None }
            let lods = rig.lods.iter().cloned().zip(outfit.lod_dist.iter().copied()).collect();
            let mesh = reg.add_lods(&moving, lods, vec![]);
            for set in hero.iter_mut().filter(|s| s.name == name || s.also.contains(&name)) { set.also.push(moving.clone()) }
            Some(Head { rig: Arc::new(rig), mesh })
        };
        Heads((0..pal_character::OUTFITS_READY).map(head).collect())
    }
    fn of(&self, outfit: u8) -> Option<&Head> { self.0.get(outfit as usize % pal_character::OUTFITS_READY)?.as_ref() }
}

/// The hair of one person on the screen.
#[derive(Default)]
pub struct Worn {
    hair: Option<Hair>,
    /// Was it combed since the last picture?
    on: bool,
    /// Seconds of this head's own, for gusts of wind.
    time: f32,
}

/// Once a frame for everybody who was posed, with the time since the last pose. `dist`: metres to the camera, None = not drawn.
pub fn comb(worn: &mut Worn, a: &Assets, outfit: u8, dist: Option<f32>, palette: &[Mat4], root: Mat4, wind: Wind, dt: f32) {
    let near = dist.filter(|d| *d < FAR && ON.load(Ordering::Relaxed));
    let (Some(head), Some(dist)) = (a.hair.of(outfit), near) else { return off(worn) };
    // another outfit, another head
    if worn.hair.as_ref().is_some_and(|h| !Arc::ptr_eq(h.rig(), &head.rig)) { off(worn); worn.hair = None }
    let hair = worn.hair.get_or_insert_with(|| Hair::new(head.rig.clone()));
    if !worn.on { hair.reset() }
    worn.on = true;
    if dt <= 0.0 { return hair.freeze() }
    worn.time += dt;
    let detail = 1.0 - math::smoothstep(FAR - BLEND, FAR, dist);
    hair.update(&Wearer { palette, root, wind, time: worn.time, detail, worn: &[] }, dt.min(0.1))
}

/// The same for people on the title screen and in the lobby: close to the camera, in half the usual breeze.
pub fn comb_at_home(vis: &mut ActorVis, a: &Assets, outfit: u8, root: Mat4, dt: f32) {
    let wind = Wind::default();
    comb(&mut vis.hair, a, outfit, Some(0.0), &vis.anim.palette, root, Wind { mean: wind.mean * 0.5, ..wind }, dt)
}

/// Not in the picture, or in a place where the ordinary mesh is drawn.
pub fn off(worn: &mut Worn) { worn.on = false }

/// Puts the hair's bones behind the skeleton's, which must be the last ones in `out`. Gives the mesh to draw and its number of bones.
pub fn submit(worn: &Worn, a: &Assets, outfit: u8, out: &mut scene::FrameScene) -> Option<(MeshId, u32)> {
    let hair = worn.hair.as_ref().filter(|_| worn.on)?;
    let head = a.hair.of(outfit).filter(|h| Arc::ptr_eq(&h.rig, hair.rig()))?;
    let (now, last) = hair.bones();
    out.bones.extend_from_slice(now);
    out.prev_bones.extend_from_slice(last);
    Some((head.mesh, (skeleton::JN + now.len()) as u32))
}

/// `hair on|off` in a script.
pub fn cheat(on: bool) { ON.store(on, Ordering::Relaxed) }
