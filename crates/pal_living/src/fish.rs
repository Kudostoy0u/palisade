//! Small shoals in the shallows of the sea. They swim their round along the shore, all with their noses the same way; when somebody wades in, a bullet hits the water or something blows up they
//! burst apart towards the deep and gather again after a while. So a player on the beach sees at once where somebody is in the water.
//! Like the crabs: one shoal is one small state, where each fish is follows from it and the time. Nobody can hurt or catch these; the rod has fish of its own (`pal_sandbox`).
use crate::animals::Beast;
use pal_core::{glam::Vec3Swizzles, math::*, mesh::*, *};
use pal_sim::*;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Off: no fish, nothing else changes.
pub const FISH: bool = true;
/// body and tail, silver and amber
pub const NAMES: [&str; 4] = ["animals/fish_silver", "animals/fish_silver_tail", "animals/fish_amber", "animals/fish_amber_tail"];
const SHOALS: usize = 34; const APART: f32 = 55.0; const MOST: usize = 13; /// they are drawn up to here
const SEEN: f32 = 50.0;
/// metres a second along the round
const PACE: f32 = 0.55; /// how far they burst apart
const BURST: f32 = 4.5; /// how quickly, one over seconds; and how long they take to gather
const SNAP: f32 = 2.6; const GATHER: f32 = 6.0; /// seconds in which they get going
const START: f32 = 0.25; const TURN: f32 = 0.2;
/// Beasts of the flocks have numbers far below this, the crabs' begin at 1 << 20.
const FIRST: u32 = 1 << 21;

#[derive(Clone, Debug)]
pub struct Shoal { /// the middle of its round, at the depth where it swims
    pub at: Vec3, /// the round's half axes, the first one along the shore
    along: Vec2, across: Vec2, /// to the deep
    pub out: Vec2, /// seconds that it has swum
    pub t: f32, /// seconds since they burst apart, `None` in quiet, and how long they stay so
    pub fled: Option<f32>, stay: f32, seed: i32, pub n: usize, amber: bool }
impl Shoal {
    fn h(&self, k: usize, n: i32) -> f32 { hash2(self.seed ^ (k as i32 * 977), n, 47) }
    /// How far apart they are, 0..1.
    fn spread(&self, f: Option<f32>) -> f32 { let Some(f) = f else { return 0.0 }; if f < self.stay { 1.0 - (-SNAP * f * f / (f + START)).exp() } else { let x = ((f - self.stay) / GATHER).clamp(0.0, 1.0); 1.0 - x * x * (3.0 - 2.0 * x) } }
    /// The middle of the shoal, `t` seconds into its round.
    fn middle(&self, t: f32) -> Vec2 { let a = t * PACE / self.along.length().max(1.0); self.at.xz() + self.along * a.cos() + self.across * a.sin() }
    /// Where fish `k` is, `ahead` seconds from now.
    pub fn place(&self, k: usize, ahead: f32) -> Vec3 { self.place_if(k, ahead, self.fled) }
    fn place_if(&self, k: usize, ahead: f32, fled: Option<f32>) -> Vec3 {
        let t = self.t + ahead; let (mid, next) = (self.middle(t), self.middle(t + 0.5)); let f = (next - mid).normalize_or(Vec2::X); let side = f.perp(); let w = |n: i32, slow: f32| (t * slow * (0.8 + 0.4 * self.h(k, n)) + self.h(k, n + 1) * TAU).sin();
        let (a, b) = ((self.h(k, 1) - 0.5) * 2.0 + 0.16 * w(2, 0.9), (self.h(k, 4) - 0.5) * 1.3 + 0.12 * w(5, 1.1)); let p = mid + f * a + side * b;
        let far = self.spread(fled.map(|x| (x + ahead).max(0.0))); let fan = (self.h(k, 8) - 0.5) * 1.5; let p = p + Vec2::from_angle(fan).rotate(self.out) * (far * BURST * (0.65 + 0.35 * self.h(k, 9))); vec3(p.x, self.at.y + (self.h(k, 7) - 0.5) * 0.22 + 0.025 * w(10, 0.7), p.y)
    }
    fn alarmed_by(&self, a: &Actor, mid: Vec2) -> bool { a.alive && a.mv.pos.y < 1.2 && { let r = if a.mv.vel.xz().length() > 6.5 { 6.0 } else { 4.0 }; a.mv.pos.xz().distance_squared(mid) < r * r } }
}
#[derive(Default)]
pub struct Fish { pub shoals: Vec<Shoal>, home: Vec<Shoal>, mesh: Option<[MeshId; 4]> }
impl Fish {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Fish { let [Some(a), Some(b), Some(c), Some(d)] = NAMES.map(|n| reg.get(n)) else { return Fish::default() }; if !FISH { return Fish::default() } let shoals = settle(sim); Fish { home: shoals.clone(), shoals, mesh: Some([a, b, c, d]) } }
    pub(crate) fn restore(&mut self) { self.shoals.clone_from(&self.home) }
    /// After the sim's step.
    pub fn step(&mut self, sim: &Sim) {
        for (i, s) in self.shoals.iter_mut().enumerate() { s.t += DT; if let Some(f) = &mut s.fled { *f += DT } if s.fled.is_some_and(|f| f > s.stay + GATHER) { s.fled = None }
            // apart already, or on the way back: whoever stands there keeps them apart
            let mid = s.middle(s.t); let look = (sim.tick + i as u64).is_multiple_of(6) && s.fled.is_none_or(|f| f < s.stay); let someone = look && sim.actors.iter().any(|a| s.alarmed_by(a, mid));
            if let Some(f) = s.fled { if someone { s.stay = s.stay.max(f + 2.0) } continue }
            let near = |p: Vec3, r: f32| p.xz().distance_squared(mid) < r * r; let fright = someone || sim.events.iter().any(|e| match *e { GameEvent::Explosion { pos, .. } => near(pos, 25.0), GameEvent::Impact { pos, .. } => near(pos, 4.0) && pos.y < 1.0, _ => false });
            if fright { s.fled = Some(0.0); s.stay = 6.0 + 6.0 * hash2(sim.tick as i32, s.seed, 7) } }
    }
    pub fn draw(&self, eye: Vec3, range: f32, alpha: f32, mut out: impl FnMut(Beast)) { let Some(m) = self.mesh else { return }; let far = range.min(SEEN); let now = alpha.clamp(0.0, 1.0) * DT;
        for (i, s) in self.shoals.iter().enumerate().filter(|(_, s)| s.at.distance_squared(eye) < far * far) { for k in 0..s.n {
            let (p, q) = (s.place(k, now), s.place(k, now + 0.03)); let v = (q - p) / 0.03; let fast = v.length();
            // to gather they turn round: always over the same side, so that nobody flips when it stands still for a moment
            let f = (s.middle(s.t + now + 0.5) - s.middle(s.t + now)).normalize_or(Vec2::X).perp() * (0.35 * (s.spread(s.fled.map(|x| x + now)) * 4.0).min(1.0)); let mut yaw = (-v.x - f.x).atan2(-v.z - f.y);
            // frightened: a moment to turn from the way they swam
            if let Some(x) = s.fled.map(|x| x + now).filter(|x| *x < TURN) { let v = s.place_if(k, now + 0.03, None) - s.place_if(k, now, None); let was = (-v.x).atan2(-v.z); yaw = was + wrap_angle(yaw - was) * smoothstep(0.0, TURN, x) } let tilt = (v.y / fast.max(0.1)).clamp(-0.5, 0.5).asin();
            // the tail drives it: a slow beat in quiet, a quick one in flight. The body swings a little against it
            let beat = (s.t + now) * TAU * (1.7 + 0.5 * s.h(k, 11)) + s.h(k, 12) * TAU; let hard = (fast / 1.5).clamp(0.35, 1.0); let rot = Quat::from_rotation_y(yaw - 0.1 * hard * beat.sin()) * Quat::from_rotation_x(tilt); let id = FIRST + ((i * MOST + k) * 2) as u32; let of = s.amber as usize * 2;
            out(Beast { id, mesh: m[of], pos: p, rot }); out(Beast { id: id + 1, mesh: m[of + 1], pos: p + rot * vec3(0.0, 0.0, HINGE), rot: rot * Quat::from_rotation_y(0.55 * hard * (beat - 0.9).sin()) }) } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for s in &self.shoals { u(s.t.to_bits() as u64 | (s.fled.unwrap_or(-1.0).to_bits() as u64) << 32); u(s.stay.to_bits() as u64) } }
}
/// Shallow open water along the shore, the same places in every match on this island.
fn settle(sim: &Sim) -> Vec<Shoal> {
    let hf = &sim.world.terrain.hf; let half = (hf.n - 1) as f32 * hf.spacing * 0.5; let mid = hf.origin + Vec2::splat(half); let mut rng = Rng::new(0xF158); let mut all: Vec<Shoal> = Vec::with_capacity(SHOALS); let deep = |p: Vec2| -hf.height(p.x, p.y);
    for _ in 0..60000 { if all.len() == SHOALS { break } let p = mid + vec2(rng.range(-half, half), rng.range(-half, half)); let d = deep(p); if !(0.7..2.2).contains(&d) || all.iter().any(|s| s.at.xz().distance_squared(p) < APART * APART) { continue }
        let slope = vec2(deep(p + Vec2::X * 2.0) - deep(p - Vec2::X * 2.0), deep(p + Vec2::Y * 2.0) - deep(p - Vec2::Y * 2.0)); let Some(out) = slope.try_normalize() else { continue }; let shore = out.perp(); if !(4..12).any(|k| deep(p - out * k as f32) < -0.1) { continue } // seen from the beach
        let mut s = Shoal { at: Vec3::ZERO, along: shore * rng.range(3.0, 5.5), across: out * rng.range(0.8, 1.6), out, t: 60.0 * rng.f(), fled: None, stay: 0.0, seed: rng.below(1 << 30) as i32, n: 8 + rng.below(MOST - 7), amber: rng.chance(0.35) }; let y = -(d * 0.45).clamp(0.3, 0.7); s.at = vec3(p.x, y, p.y);
        // room for the whole round and for the way they burst apart: water under every fish, nothing of the world in the way, nothing over them that hides them
        let free = |q: Vec2| deep(q) > 0.22 - y && sim.phys.raycast(vec3(q.x, 9.0, q.y), Vec3::NEG_Y, 9.0 - y + 0.15, |_| false).is_none();
        if (0..16).all(|i| { let a = i as f32 / 16.0 * TAU; let m = s.at.xz() + s.along * a.cos() + s.across * a.sin(); [m, m + shore * 1.3, m - shore * 1.3, m - out * 0.9].into_iter().chain([-0.75f32, 0.0, 0.75].map(|f| m + Vec2::from_angle(f).rotate(out) * BURST)).all(free) }) { all.push(s) } }
    all
}
/// where the tail is joined on, metres behind the middle
const HINGE: f32 = 0.088;
fn tint(m: MeshData, f: impl Fn(Vec3) -> [u8; 3]) -> MeshData { m.paint(Mat::Plastic, [200, 200, 200]).map(|v| { let c = f(v.p()); v.col[..3].copy_from_slice(&c) }) }
/// 0.28 m from nose to tail, the nose to -Z, high and narrow; dark from above, bright from the side.
fn body(c: [[u8; 3]; 3]) -> MeshData { let look = |p: Vec3| { if p.z < -0.088 && p.z > -0.094 && p.y.abs() < 0.02 { return mul_rgb(c[1], 0.7) } if p.y > 0.018 { c[0] } else if p.y > -0.014 { c[1] } else { c[2] } };
    let hull = sphere(1.0, 20).rx(FRAC_PI_2).map(|v| { let p = v.p(); let z = p.z; let thin = 1.0 - 0.62 * smoothstep(0.0, 1.0, z); v.pos = [p.x * 0.026 * thin, p.y * 0.046 * thin + 0.004 * (1.0 - z * z), z * 0.105 - 0.01] }).smooth_normals(80.0); let mut m = tint(hull, look);
    for s in [-1.0f32, 1.0] { m.append(&sphere(0.0068, 10).smooth_normals(80.0).paint(Mat::Plastic, [0x14, 0x14, 0x1C]).at(vec3(s * 0.0165, 0.008, -0.088))); m.append(&tint(sphere(1.0, 8).scaled(vec3(0.002, 0.011, 0.022)).rx(0.5).ry(s * 0.5).at(vec3(s * 0.027, -0.012, -0.03)), |_| c[1])); }
    // fins on the back and under the belly
    m.append(&tint(sphere(1.0, 10).scaled(vec3(0.0025, 0.02, 0.036)).rx(-0.22).at(vec3(0.0, 0.044, -0.004)), |_| c[0])); m.append(&tint(sphere(1.0, 8).scaled(vec3(0.0022, 0.013, 0.018)).rx(0.4).at(vec3(0.0, -0.032, 0.04)), |_| c[2])); m }
/// The forked tail, turned about its root.
fn tail(c: [[u8; 3]; 3]) -> MeshData { let mut m = tint(sphere(1.0, 8).scaled(vec3(0.006, 0.013, 0.02)).at(vec3(0.0, 0.0, 0.008)), |_| c[1]); for s in [-1.0f32, 1.0] { m.append(&tint(sphere(1.0, 10).scaled(vec3(0.0025, 0.013, 0.04)).rx(-s * 0.62).at(vec3(0.0, s * 0.021, 0.044)), |_| c[0])); } m }
pub fn register(reg: &mut MeshRegistry) { if reg.get(NAMES[0]).is_some() { return }
    for (i, c) in [[[0x2E, 0x4A, 0x5C], [0xC4, 0xD4, 0xDC], [0xF2, 0xF4, 0xEE]], [[0x6A, 0x3C, 0x22], [0xE8, 0x9A, 0x3C], [0xF8, 0xDC, 0xA0]]].into_iter().enumerate() { for (k, m) in [body(c), tail(c)].into_iter().enumerate() { let f = m.simplified(0.25, 0.04); reg.add_lods(NAMES[i * 2 + k], vec![(m, 9.0), (f, SEEN + 8.0)], vec![]); } } }
