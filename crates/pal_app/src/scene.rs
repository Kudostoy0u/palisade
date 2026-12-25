//! Builds the FrameScene for a match: skinned actors with held gear, build pieces, loot, vehicles, projectiles, storm.
//! Persistent state here is purely visual (animators, previous transforms for motion vectors, flashes).
use crate::{assets::*, connect::backs, play::*, threads};
use pal_build::BuildWorld;
use pal_character::Animator;
use pal_cloth::canopy::Canopy;
use pal_fx::{Emitter, Fx};
use pal_core::{scene::*, skeleton::*, *};
use rayon::prelude::*;
use std::collections::HashMap;

mod events;
mod figure;
mod people;
mod pieces;
mod pose;
mod sites;
mod things;
pub use figure::{held_mesh, submit_actor};
use pose::Posing;
use sites::Sites;

pub struct ActorVis {
    /// what he wears besides the outfit
    pub wear: Wear, /// of the one on screen: what moves on the back, and the water gauge; nobody else's is ever shown
    own_back: Option<backs::Own>, pub anim: Animator, /// reactions waiting for the next pose (feel.rs)
    pub cue: crate::feel::Cue, lag: f32, prev_root: Option<Mat4>, pub prev_item: Option<(MeshId, Mat4)>, prev_parts: [Option<Mat4>; pal_character::PARTS], prev_glider: Option<Mat4>, prev_pack: Option<Mat4>, flash: f32, land: f32, dead_t: f32, fall_t: f32, /// made at the first glide
    canopy: Option<Box<Canopy>>, /// the same for gliders made of pieces (wings.rs)
    wing: crate::wings::Trail, fresh: bool, detail: u8, seated: bool, visible: bool, root: Mat4, /// visible and posed this frame: footsteps come from the drawn feet, not from the simulation
    stepping: bool, step: Option<(Surface, f32)>, air: f32, /// cape and coat hem
    cape: Option<crate::connect::cape::Worn>, /// long hair
    pub hair: crate::connect::hair::Worn,
}
impl ActorVis { fn new() -> Self { ActorVis { wear: Wear::default(), own_back: None, anim: Animator::new(), cue: Default::default(), lag: 0.0, prev_root: None, prev_item: None, prev_parts: Default::default(), prev_glider: None, prev_pack: None, flash: 0.0, land: 0.0, dead_t: 0.0, fall_t: 0.0, canopy: None, wing: Default::default(), fresh: false, detail: 0, visible: false, root: Mat4::IDENTITY, stepping: false, seated: false, step: None, air: 0.0, cape: None, hair: Default::default() } } }

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key { Pickup(u32), Shot(u32), Supply(u32), Chute(u32), Courier, Rotor(u8) }
#[derive(Default)]
pub struct Stage { pub actors: Vec<ActorVis>, prev: HashMap<Key, Mat4>, next: HashMap<Key, Mat4>, placed: HashMap<u32, f32>, /// worn look each piece had last frame
    worn: HashMap<u32, u8>, sites: Option<Sites>, pub shaking: Vec<u32>, shake_scan: f32, frame: u32, /// skeletons solved this frame, and feet that touched down (actor, where, on what, how loud)
    pub posed: u32, pub steps: Vec<(ActorId, Vec3, Surface, f32)>, pub anim_ms: f32, pub drawn_actors: u32, /// the player's own glider, linear: canvas, trim
    pub canvas: [Vec4; 2],
    /// he has earned and chosen one
    pub canvas_chosen: bool, /// who is in the air this picture, and the number of his glider (0 = stock), for its sound
    pub flown: Vec<(ActorId, u8)>,
    /// `glider N` in a script: the player flies this one, counted as `Wear::glider`
    pub try_glider: Option<u8>,
    /// the player's own trail in the air, as his settings have it (pal_fx::Trail); `None` = none
    pub trail: Option<usize>,
    /// newest pickup drawn so far; and where somebody was just eliminated: what they drop (newer than .1) stays hidden for .2 seconds, clear of the effect
    newest: u32, falls: Vec<(Vec3, u32, f32)> }

/// Direction towards the sun, as in pal_render's `sun_dir()` (which is not available on the build box).
pub const SUN: Vec3 = Vec3::new(0.593_830, 0.662_349, 0.456_792);
/// Cheap view test: sphere against the four side planes.
pub struct View { pos: Vec3, fwd: Vec3, right: Vec3, up: Vec3, tx: f32, ty: f32, cx: f32, cy: f32 }
impl View {
    pub fn new(c: &Camera, aspect: f32) -> View { let ty = (c.fov_y * 0.5).tan(); let tx = ty * aspect; View { pos: c.pos, fwd: c.fwd(), right: c.rot * Vec3::X, up: c.rot * Vec3::Y, tx, ty, cx: (1.0 + tx * tx).sqrt(), cy: (1.0 + ty * ty).sqrt() } }
    pub fn sees(&self, p: Vec3, r: f32) -> bool { let d = p - self.pos; let z = d.dot(self.fwd); z > -r && d.dot(self.right).abs() < z * self.tx + r * self.cx && d.dot(self.up).abs() < z * self.ty + r * self.cy }
}
/// Stable identity for a persistent effect: what kind of thing, and which one.
fn key(kind: u64, id: u32) -> u64 { kind << 32 | id as u64 }
fn trs(p: Vec3, q: Quat, s: f32) -> Mat4 { Mat4::from_scale_rotation_translation(Vec3::splat(s), q, p) }
pub fn lin(c: [u8; 3]) -> Vec3 { Vec3::from(c.map(|x| (x as f32 / 255.0).powf(2.2))) }

const DROP_WAIT: f32 = 0.4;

impl Stage {
    /// This actor hangs under a glider made of pieces, not under the stock canopy.
    pub fn framed(&self, id: ActorId) -> bool { self.actors.get(id as usize).is_some_and(|v| v.visible && v.canopy.is_none() && v.anim.glide_air().open > 0.0) }
    pub fn new(actors: usize) -> Stage { Stage { actors: (0..actors).map(|_| ActorVis::new()).collect(), ..Default::default() } }
    /// The middle of the left palm as it was drawn this frame.
    pub fn palm_at(&self, i: usize) -> Option<Vec3> { self.actors.get(i).filter(|v| v.visible).map(|v| v.root.transform_point3(v.anim.left_palm())) }
    /// Where the thing in the hand of this actor was drawn this frame.
    pub fn held_at(&self, i: usize) -> Option<Mat4> { self.actors.get(i).filter(|v| v.visible).and_then(|v| v.prev_item).map(|p| p.1) }
    pub fn build(&mut self, m: &Match, a: &Assets, cam: &Camera, aspect: f32, dt: f32, time: f32, fx: &mut Fx, out: &mut FrameScene, cmds: &mut Vec<(u32, bool)>) {
        self.falls.retain_mut(|f| { f.2 -= dt; f.2 > 0.0 }); self.frame = self.frame.wrapping_add(1); std::mem::swap(&mut self.prev, &mut self.next); self.next.clear();
        let v = View::new(cam, aspect); self.actors(m, a, cam, &v, dt, time, fx, out); self.pieces(m, cam, &v, dt, fx, out); self.sites.get_or_insert_with(|| Sites::find(a)).emit(m, cam, &v, fx); self.loot(m, a, cam, &v, time, fx, out); self.vehicles(m, a, time, fx, out); self.objects(m, a, dt, time, out, cmds);
        let s = &m.sim.storm;
        // Fade the distant weather front in over the first eight seconds after
        // the flight. Preserve the immediate boundary cue if someone crosses.
        out.storm_opacity = if s.phase == 0 && !s.shrinking {
            let age = pal_sim::STORM_PHASES[0].wait - s.timer;
            let pos = m.viewed().mv.pos;
            let margin = s.radius - vec2(pos.x,pos.z).distance(s.center);
            Some(pal_core::math::smoothstep(0.,8.,age).max(1. - pal_core::math::smoothstep(0.,45.,margin)))
        } else { None };
        out.storm_focus = Some(m.viewed().mv.pos); out.storm = crate::transition::clearing_squall(s.radius, m.decided_for).map(|radius| StormViz { center: s.center, radius, active: s.active });
    }
    fn moving(&mut self, k: Key, mesh: Option<MeshId>, x: Mat4, out: &mut FrameScene, f: impl FnOnce(&mut Instance)) {
        let Some(mesh) = mesh else { return }; let mut i = Instance::new(x); i.prev = self.prev.get(&k).copied().unwrap_or(x); f(&mut i); self.next.insert(k, x); out.instances.push((mesh, i))
    }

}

/// Seconds on the ground after which a fallen player goes, and how long that takes.
const GONE_AT: f32 = 2.6; const GONE_IN: f32 = 0.4;
impl ActorVis {
    pub fn lobby() -> Self { ActorVis::new() }
    pub fn after_draw(&mut self, root: Mat4) { self.prev_root = Some(root) }
}
