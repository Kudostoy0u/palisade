//! Leaf heaps: who jumps into one lands softly however high he came from, leaves fly, and everybody near hears it. Crouched deep inside nobody sees him.
//! The heap itself is the grove's mesh (`grove/leaf_heap`), without colliders; this is only what it does.
use crate::*;

/// Off: a heap is only something to look at, and the fall behind it hurts.
pub const ON: bool = true;
/// The mesh, where its crest lies seen from its origin, and how far the leaves reach to the sides and to the front. Behind the crest is a wall.
const MESH: &str = "grove/leaf_heap";
const CREST: f32 = 1.0;
const REACH: Vec2 = vec2(6.0, 10.0);
/// How much of the speed the leaves take per second, and what they leave him.
const DRAG: f32 = 4.5;
const SLOW: f32 = 4.0;
/// Seconds between two rustles of somebody who moves inside, and the speed from which he is heard.
const RUSTLE: f32 = 0.35;
const LOUD: f32 = 1.2;
/// Leaves over the head of whoever hides, metres.
const COVER: f32 = 0.25;

/// `pos` = origin of the mesh, on the ground.
#[derive(Clone, Copy, Debug)]
pub struct Heap { pub pos: Vec3, pub rot: Quat }
impl Heap {
    /// Metres of leaves over the ground at a place, 0 beside the heap. The same outline as the mesh.
    pub fn height(&self, p: Vec3) -> f32 { let q = self.rot.inverse() * (p - self.pos); let (x, z) = ((q.x / REACH.x).abs(), ((q.z - CREST).min(0.0) / REACH.y).abs()); if q.z > CREST + 1.5 { return 0.0 } (5.2 * (1.0 - x * x * x - z * z * z).max(0.0).powf(0.62) - 0.3).max(0.0) }
    fn holds(&self, p: Vec3) -> bool { let h = self.height(p); h > 0.05 && p.y > self.pos.y - 1.5 && p.y < self.pos.y + h }
}
#[derive(Default)]
pub struct Heaps { pub list: Vec<Heap>, /// per actor: seconds to the next rustle; below 0 = he was not in the leaves
    next: Vec<f32> }
impl Heaps {
    pub fn new(spots: &[Heap], actors: usize) -> Heaps { Heaps { list: if ON { spots.to_vec() } else { vec![] }, next: vec![-1.0; actors] } }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { if !self.list.is_empty() { for n in &self.next { u(n.to_bits() as u64) } } }
}
/// Wherever the island has such a heap.
pub(crate) fn find(w: &WorldData, reg: &MeshRegistry) -> Vec<Heap> { let Some(m) = reg.get(MESH) else { return vec![] }; w.objects.iter().filter(|o| o.mesh == m).map(|o| Heap { pos: o.pos, rot: o.rot }).collect() }

impl Sandbox {
    /// Right before the body moves: brakes it in the leaves and forgets how high it came from. At 24 m/s one tick is 0.4 m, so the whole way of the tick counts.
    pub(crate) fn leaves(&mut self, sim: &mut Sim, i: usize) {
        if self.heaps.list.is_empty() { return } let (Some(a), Some(next)) = (sim.actors.get_mut(i), self.heaps.next.get_mut(i)) else { return }; if !a.alive || a.mv.mode != MoveMode::Ground { *next = -1.0; return }
        let (p, v) = (a.mv.pos, a.mv.vel); let Some(h) = self.heaps.list.iter().find(|h| xz(h.pos).distance_squared(xz(p)) < 15.0 * 15.0) else { *next = -1.0; return };
        // knee-deep at the edge: there he only walks
        let Some(at) = (0..=8).map(|k| p + v * (DT * k as f32 / 8.0)).find(|q| h.holds(*q)) else { *next = -1.0; return };
        let speed = v.length(); if !a.mv.grounded && v.y < 0.0 { a.mv.fall_from = p.y; if speed > SLOW { a.mv.vel = v * (-DRAG * DT).exp().max(SLOW / speed) } }
        let first = *next < 0.0; *next -= DT; if first { *next = RUSTLE } else if *next < 0.0 { *next = if speed > LOUD { RUSTLE } else { 0.0 } } else { return } if !first && speed < LOUD || self.ghost && !first { return }
        // a handful of leaves where he moves, and all round him when he drops in from above
        let top = vec3(at.x, (at.y + 0.6).min(h.pos.y + h.height(at)), at.z); let mut puff = |q: Vec3| sim.events.push(GameEvent::Impact { pos: q, nrm: Vec3::Y, surface: Surface::Foliage });
        if first && v.y < -6.0 { for k in 0..7 { let d = Vec2::from_angle(k as f32 * 0.9) * 0.9; puff(top + vec3(d.x, 0.2, d.y)) } } else { puff(top) }
    }
    /// `hides` for everybody, by actor id: what `AiDirector::hide` wants before the bots think.
    pub fn hidden(&self, sim: &Sim) -> [bool; 128] { let mut v = [false; 128]; if self.heaps.list.is_empty() { return v } for a in &sim.actors { if let Some(d) = v.get_mut(a.id as usize) { *d = self.hides(sim, a.id) } } v }
    /// He sits so deep in leaves that nobody can see him from outside: crouched and not moving much. For the eyes of bots.
    pub fn hides(&self, sim: &Sim, id: ActorId) -> bool {
        let Some(a) = sim.actors.get(id as usize) else { return false }; let p = a.mv.pos; a.alive && a.crouch_t > 0.6 && self.heaps.list.iter().any(|h| h.holds(p) && p.y + 1.1 + COVER < h.pos.y + h.height(p))
    }
}
