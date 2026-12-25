//! Clocks on towers, stations and in people's rooms that tell the player something true: while the Squall waits, the long hand goes round once; at twelve the wall sets off, the big clocks strike once for
//! every time it has moved in this match, and the hands stand still until it comes to rest. The short hand counts the moves. All of it follows from the storm alone, so everybody sees and hears
//! the same without a word on the network.
use crate::Drawn;
use pal_core::mesh::*;
use pal_core::*;
use pal_sim::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// The one switch. false: the hands stand where the model has them, and nothing strikes.
pub const RUN: bool = true;
/// Seconds between two strokes.
const STROKE: f32 = 1.7;
const INK: [u8; 3] = [0x25, 0x2C, 0x3C];

/// A dial in the prop's own metres: its middle, how often the prop has it (each a quarter turn further), where the model's own hands lie (nearest and farthest from the middle, and between
/// which depths towards the reader), the depth of ours, how much further out the long one lies, its length
/// and thickness, how far they are drawn, and whether it strikes.
struct Face { at: Vec3, sides: usize, ring: (f32, f32), slab: (f32, f32), depth: f32, step: f32, long: f32, thick: f32, reach: f32, bell: bool }
static SPECS: [(&str, Face); 4] = [("clutter/clock_tower", Face { at: Vec3::new(0.0, 12.25, -2.8), sides: 4, ring: (0.12, 1.15), slab: (0.13, 0.21), depth: 0.15, step: 0.035, long: 0.98, thick: 0.024, reach: 240.0, bell: true }),
    ("city/clock", Face { at: Vec3::ZERO, sides: 1, ring: (0.0, 0.925), slab: (0.674, 0.711), depth: 0.69, step: 0.035, long: 1.0, thick: 0.024, reach: 240.0, bell: true }),
    ("clutter/wall_clock_round", Face { at: Vec3::ZERO, sides: 1, ring: (0.0, 0.2), slab: (0.0655, 0.0665), depth: 0.0645, step: 0.0016, long: 0.165, thick: 0.001, reach: 32.0, bell: false }),
    ("clutter/wall_clock_case", Face { at: Vec3::new(0.0, 0.225 * 0.85, 0.0), sides: 1, ring: (0.0, 0.1), slab: (0.1296, 0.1305), depth: 0.1286, step: 0.0012, long: 0.078, thick: 0.0008, reach: 32.0, bell: false })];
impl Face {
    fn turn(&self, side: usize) -> Quat { Quat::from_rotation_y(side as f32 * FRAC_PI_2) }
    /// Does this corner of the model belong to one of its painted hands?
    fn owns(&self, p: Vec3) -> bool { (0..self.sides).any(|s| { let q = self.turn(s).inverse() * p - self.at; let r = q.truncate().length(); r >= self.ring.0 && r <= self.ring.1 && -q.z >= self.slab.0 && -q.z <= self.slab.1 }) }
}
fn name_of(prop: &str, long: bool, side: usize) -> String { format!("clock/{prop}/{}/{side}", if long { "long" } else { "short" }) }
/// Points up, turns about Z, read from -Z. A shaft with a lozenge near its end, and a short tail.
fn hand(len: f32, w: f32, thick: f32) -> MeshData {
    let mut m = MeshData::new(); let bevel = if thick > 0.01 { 0.006 } else { 0.0 }; let mut put = |c: Vec2, s: Vec2, turn: f32, d: f32| { m.append(&bbox(vec3(s.x, s.y, d), bevel, 1).paint(Mat::MetalPainted, INK).rz(turn).at(c.extend(0.0))); };
    let tip = w * 1.5; put(vec2(0.0, len * 0.37), vec2(w, len * 0.98), 0.0, thick); put(vec2(0.0, len * 0.7), vec2(tip, tip), std::f32::consts::FRAC_PI_4, thick * 1.25); put(vec2(0.0, len * 0.93), vec2(w * 0.5, len * 0.14), 0.0, thick); m
}
/// After every prop is registered: takes the painted hands out of the models and makes those that move.
pub fn register(reg: &mut MeshRegistry) {
    if !RUN { return }
    for (name, f) in &SPECS { let Some(id) = reg.get(name) else { continue }; if reg.get(&name_of(name, true, 0)).is_some() { continue }
        if let Some(a) = reg.meshes.get_mut(id.0 as usize) { for l in &mut a.lods { let v = &l.verts; let idx: Vec<u32> = l.idx.chunks_exact(3).filter(|t| !t.iter().all(|i| v.get(*i as usize).is_some_and(|v| f.owns(v.p())))).flatten().copied().collect(); l.idx = idx } }
        for s in 0..f.sides { for long in [true, false] { reg.add_lods(&name_of(name, long, s), vec![(if long { hand(f.long, f.long * 0.076, f.thick) } else { hand(f.long * 0.68, f.long * 0.122, f.thick) }, f.reach)], vec![]); } } }
}
/// (short hand, long hand), radians clockwise from twelve as the reader sees it.
pub fn hands(s: &Storm) -> (f32, f32) {
    let Some(p) = STORM_PHASES.get(s.phase as usize).filter(|_| s.active) else { return (s.phase as f32 / 12.0 * TAU, 0.0) };
    if s.shrinking { return ((s.phase + 1) as f32 / 12.0 * TAU, 0.0) } let k = (1.0 - s.timer / p.wait.max(1.0)).clamp(0.0, 1.0); ((s.phase as f32 + k) / 12.0 * TAU, k * TAU)
}

struct Clock { object: u32, kind: usize }
#[derive(Default)]
pub struct Clocks { all: Vec<Clock>, meshes: Vec<Vec<[MeshId; 2]>>, /// the storm in the last tick: the wall was moving; None before the first
    moving: Option<bool>, /// strokes still to come, and seconds to the next
    left: u32, wait: f32, now: (f32, f32), was: (f32, f32) }
impl Clocks {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Clocks {
        if !RUN { return Clocks::default() } let mut meshes = vec![]; let mut of = vec![usize::MAX; reg.meshes.len()];
        for (name, f) in &SPECS { let ids: Option<Vec<[MeshId; 2]>> = (0..f.sides).map(|s| Some([reg.get(&name_of(name, false, s))?, reg.get(&name_of(name, true, s))?])).collect(); if let (Some(id), Some(_)) = (reg.get(name), &ids) { of[id.0 as usize] = meshes.len() } meshes.push(ids.unwrap_or_default()) }
        let all = sim.world.objects.iter().enumerate().filter_map(|(i, o)| of.get(o.mesh.0 as usize).filter(|k| **k != usize::MAX).map(|k| Clock { object: i as u32, kind: *k })).collect(); let now = hands(&sim.storm); Clocks { all, meshes, moving: None, left: 0, wait: 0.0, now, was: now }
    }
    pub fn count(&self) -> usize { self.all.len() }
    /// After the sim's step, on the server, on every player's machine and in a match alone.
    pub fn step(&mut self, sim: &mut Sim) {
        if self.all.is_empty() { return } self.was = self.now; self.now = hands(&sim.storm); let moving = sim.storm.shrinking; let was = self.moving.replace(moving);
        if moving && was == Some(false) { self.left = (sim.storm.phase + 1).min(12); self.wait = 0.0 }
        if self.left == 0 { return } self.wait -= DT; if self.wait > 0.0 { return } self.wait += STROKE; self.left -= 1;
        for c in &self.all { let Some(f) = SPECS.get(c.kind).filter(|f| f.1.bell) else { continue }; if sim.objects.get(c.object as usize).is_none_or(|o| !o.alive) { continue } let Some(o) = sim.world.objects.get(c.object as usize) else { continue };
            let pos = o.pos + o.rot * (f.1.at * vec3(0.0, 1.0, if f.1.sides > 1 { 0.0 } else { 1.0 })) * o.scale; sim.events.push(GameEvent::Living(LivingEvent::BellRung { object: c.object, pos, count: 1, actor: None })) }
    }
    pub(crate) fn restore(&mut self) { self.left = 0; self.moving = None }
    pub fn draw(&self, w: &WorldData, eye: Vec3, alpha: f32, alive: impl Fn(u32) -> bool, mut f: impl FnMut(Drawn)) {
        // round the short way, also past twelve
        let mix = |a: f32, b: f32| { let d = (b - a + TAU * 0.5).rem_euclid(TAU) - TAU * 0.5; a + d * alpha }; let turn = [mix(self.was.0, self.now.0), mix(self.was.1, self.now.1)];
        for c in &self.all { let (Some(o), Some((_, face)), Some(sides)) = (w.objects.get(c.object as usize), SPECS.get(c.kind), self.meshes.get(c.kind)) else { continue }; if o.pos.distance_squared(eye) > face.reach * face.reach || !alive(c.object) { continue }
            for (s, ids) in sides.iter().enumerate() { let q = o.rot * face.turn(s); for (k, id) in ids.iter().enumerate() { let at = face.at - Vec3::Z * (face.depth + face.step * k as f32); f(Drawn::new(c.object, *id, o.pos + q * at * o.scale, q * Quat::from_rotation_z(turn[k]))) } } }
    }
}
