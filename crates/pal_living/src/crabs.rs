//! Crabs on the wet sand. A handful potters about, each round its own hole: a few quick steps sideways, a rest, a few steps back. When somebody comes, shoots or something blows up, they all run
//! home at once and are gone; when it has been quiet for a while they look out again. An empty beach full of holes says that somebody has just been here.
//! Like the flocks (`animals`): one cast is one small state, where each crab is follows from it and the time. They cannot be hurt, make no event and nobody bumps into them.
use crate::animals::Beast;
use pal_core::{glam::Vec3Swizzles, math::*, mesh::*, phys::*, *};
use pal_sim::*;
use std::f32::consts::{PI, TAU};

/// Off: no crabs, nothing else changes.
pub const CRABS: bool = true;
pub const NAMES: [&str; 4] = ["animals/crab", "animals/crab_legs_a", "animals/crab_legs_b", "animals/crab_hole"];
const MOST: usize = 5; const CASTS: usize = 40; const APART: f32 = 45.0; /// they are drawn up to here
const SEEN: f32 = 45.0;
/// places round the hole that a crab visits, the hole itself first; seconds from one to the next, and the part of it that it walks
const STOPS: usize = 6; const BEAT: f32 = 2.6; const WALK: f32 = 0.45; /// metres a second on the run; seconds to dig in or come out
const DASH: f32 = 2.4; const DIG: f32 = 0.35; /// metres for one round of the legs
const STRIDE: f32 = 0.2;
/// Beasts of the flocks have numbers far below this.
const FIRST: u32 = 1 << 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mood { /// pottering about
    Out, /// running home, digging in
    Home }
#[derive(Clone, Debug)]
pub struct Cast { pub at: Vec3, pub mood: Mood, /// seconds in this mood
    pub t: f32, stay: f32, seed: i32, n: usize, stops: [[Vec3; STOPS]; MOST], /// where each one was when they were frightened
    from: [(Vec3, f32); MOST] }
/// The turn that puts a crab's side along `d`, left or right, whichever is nearer to `near`: it goes back as it came, without turning round.
fn side(d: Vec3, near: f32) -> f32 { if d.xz().length_squared() < 1e-6 { return near } let a = (-d.z).atan2(d.x); a + PI * ((near - a) / PI).round() }
fn smooth(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
impl Cast {
    fn h(&self, k: usize, n: i32) -> f32 { hash2(self.seed ^ (k as i32 * 977), n, 91) }
    /// Crab `k` `t` seconds into the mood: where, which way it is turned, and how far it is out of the sand (0..1).
    pub fn place(&self, k: usize, t: f32) -> (Vec3, f32, f32) { let k = k.min(MOST - 1); let s = &self.stops[k]; let base = self.h(k, 3) * TAU; match self.mood {
        Mood::Out => { let t = t - self.h(k, 0) * 2.5; let up = (t / DIG).clamp(0.0, 1.0); let b = (t - DIG - 0.8).max(0.0) / (BEAT * (0.8 + 0.5 * self.h(k, 1))); let i = b.floor(); let go = |n: f32| if n < 1.0 { s[0] } else { s[(hash2(n as i32, self.seed ^ k as i32, 5) * STOPS as f32) as usize % STOPS] };
            let (f, turn) = (smooth((b - i) / WALK), smooth((b - i - 0.8) / 0.2)); let yaw = |n: f32| side(go(n + 1.0) - go(n), base); (go(i).lerp(go(i + 1.0), f), lerp(yaw(i), yaw(i + 1.0), turn), up) }
        Mood::Home => { let (from, was) = self.from[k]; let way = from.distance(s[0]); let t = t - self.h(k, 2) * 0.22; let d = (t * DASH).clamp(0.0, way); (if way > 1e-3 { from.lerp(s[0], d / way) } else { s[0] }, lerp(was, side(s[0] - from, was), smooth(t / 0.12)), 1.0 - ((t - way / DASH) / DIG).clamp(0.0, 1.0)) } } }
    fn alarmed_by(&self, a: &Actor, wide: f32) -> bool { if !a.alive { return false } let r = match a.mv.mode { MoveMode::Ground if a.seat.is_some() => 16.0, MoveMode::Ground => if a.mv.crouch { 1.6 } else if a.mv.vel.xz().length() > 6.5 { 8.0 } else { 5.0 }, _ => 12.0 }; a.mv.pos.distance_squared(self.at) < ((r + 1.0) * wide).powi(2) }
}
#[derive(Default)]
pub struct Crabs { pub casts: Vec<Cast>, home: Vec<Cast>, mesh: Option<[MeshId; 4]> }
impl Crabs {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Crabs { let [Some(a), Some(b), Some(c), Some(d)] = NAMES.map(|n| reg.get(n)) else { return Crabs::default() }; if !CRABS { return Crabs::default() } let casts = settle(sim); Crabs { home: casts.clone(), casts, mesh: Some([a, b, c, d]) } }
    pub(crate) fn restore(&mut self) { self.casts.clone_from(&self.home) }
    /// After the sim's step.
    pub fn step(&mut self, sim: &Sim) {
        for (i, c) in self.casts.iter_mut().enumerate() { c.t += DT; let look = (sim.tick + i as u64) % 6 == 0;
            match c.mood {
                Mood::Out => { let near = |p: Vec3, r: f32| p.distance_squared(c.at) < r * r; let fright = look && sim.actors.iter().any(|a| c.alarmed_by(a, 1.0)) || sim.events.iter().any(|e| match *e { GameEvent::Shot { muzzle, .. } => near(muzzle, 24.0), GameEvent::Explosion { pos, .. } => near(pos, 60.0), GameEvent::Impact { pos, .. } => near(pos, 5.0), _ => false });
                    if fright { let from = std::array::from_fn(|k| { let p = c.place(k, c.t); (p.0, p.1) }); c.from = from; c.mood = Mood::Home; c.t = 0.0; c.stay = 14.0 + 12.0 * hash2(sim.tick as i32, c.seed, 7) } }
                Mood::Home => if look && c.t > c.stay { let shut = c.stops[..c.n].iter().any(|s| sim.phys.raycast(s[0] + Vec3::Y * 0.6, Vec3::NEG_Y, 0.5, |_| false).is_some()); if shut || sim.actors.iter().any(|a| c.alarmed_by(a, 1.6)) { c.stay = c.t + 5.0 } else { c.mood = Mood::Out; c.t = 0.0 } } } }
    }
    pub fn draw(&self, eye: Vec3, range: f32, alpha: f32, mut out: impl FnMut(Beast)) { let Some(m) = self.mesh else { return }; let far = range.min(SEEN);
        for (i, c) in self.casts.iter().enumerate().filter(|(_, c)| c.at.distance_squared(eye) < far * far) { let t = c.t + alpha.clamp(0.0, 1.0) * DT; for k in 0..c.n { let id = FIRST + ((i * MOST + k) * 4) as u32; let yaw = c.h(k, 3) * TAU; out(Beast { id: id + 3, mesh: m[3], pos: c.stops[k][0], rot: Quat::from_rotation_y(yaw) });
            let (p, yaw, up) = c.place(k, t); if up <= 0.0 { continue }
            // the legs' step follows from the way gone sideways, so it stops where the crab stops
            let go = (c.place(k, t + 0.03).0 - p).xz().length() / 0.03; let q = p - c.stops[k][0]; let gone = (yaw.cos() * q.x - yaw.sin() * q.z) * TAU / STRIDE; let bob = (gone * 2.0).sin() * 0.004 * (go * 2.0).min(1.0); let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x((1.0 - up) * 0.5); let pos = p - Vec3::Y * ((1.0 - up) * 0.13 - bob); out(Beast { id, mesh: m[0], pos, rot });
            for s in [0usize, 1] { let a = gone + s as f32 * PI; let w = (go * 3.0).min(1.0); let q = rot * Quat::from_rotation_z(a.sin() * 0.16 * w); out(Beast { id: id + 1 + s as u32, mesh: m[1 + s], pos: pos + rot * vec3(a.sin() * 0.016 * w, a.cos().max(0.0) * 0.012 * w, 0.0), rot: q }) } } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for c in &self.casts { u(c.mood as u64 | (c.t.to_bits() as u64) << 8); u(c.stay.to_bits() as u64) } }
}
/// Level wet sand by the sea, the same places in every match on this island.
fn settle(sim: &Sim) -> Vec<Cast> {
    let hf = &sim.world.terrain.hf; let half = (hf.n - 1) as f32 * hf.spacing * 0.5; let mid = hf.origin + Vec2::splat(half); let mut rng = Rng::new(0xC4AB); let mut all: Vec<Cast> = Vec::with_capacity(CASTS);
    // free sand under the open sky: nothing of the world above it
    let sand = |p: Vec2| { let h = sim.phys.raycast(vec3(p.x, 14.0, p.y), Vec3::NEG_Y, 14.0, |_| false)?; (h.owner == Owner::Terrain && h.nrm.y > 0.97 && (0.22..1.5).contains(&h.pos.y) && sim.surface_at(Owner::Terrain, h.pos) == Surface::Sand).then_some(h.pos) };
    for _ in 0..30000 { if all.len() == CASTS { break } let p = mid + vec2(rng.range(-half, half), rng.range(-half, half)); if !(0.3..1.3).contains(&hf.height(p.x, p.y)) || all.iter().any(|c| c.at.xz().distance_squared(p) < APART * APART) || !(0..8).any(|k| { let q = p + Vec2::from_angle(k as f32 / 8.0 * TAU) * 9.0; hf.height(q.x, q.y) < -0.1 }) { continue } let Some(at) = sand(p) else { continue };
        let mut c = Cast { at, mood: Mood::Out, t: 60.0 * rng.f(), stay: 0.0, seed: rng.below(1 << 30) as i32, n: 0, stops: [[at; STOPS]; MOST], from: [(at, 0.0); MOST] }; let want = 3 + rng.below(MOST - 2);
        for _ in 0..want * 4 { if c.n == want { break } let Some(hole) = sand(p + Vec2::from_angle(rng.range(0.0, TAU)) * rng.range(0.3, 2.8)) else { continue }; if c.stops[..c.n].iter().any(|s| s[0].distance_squared(hole) < 0.9) { continue }
            let mut s = [hole; STOPS]; for q in s.iter_mut().skip(1) { if let Some(x) = sand(hole.xz() + Vec2::from_angle(rng.range(0.0, TAU)) * rng.range(0.25, 0.7)) { *q = x } } c.stops[c.n] = s; c.n += 1 }
        if c.n >= 3 { all.push(c) } }
    all
}

const SHELL: [u8; 3] = [0xC8, 0x5A, 0x3E]; const BACK: [u8; 3] = [0x8E, 0x3A, 0x34]; const BELLY: [u8; 3] = [0xF0, 0xD2, 0xA8]; const TIP: [u8; 3] = [0x3A, 0x24, 0x2C];
fn tint(m: MeshData, f: impl Fn(Vec3) -> [u8; 3]) -> MeshData { m.paint(Mat::Flat, SHELL).map(|v| { let p = v.p(); let c = mul_rgb(f(p), 0.9 + 0.2 * hash2((p.x * 260.0).round() as i32, (p.z * 260.0 + p.y * 90.0).round() as i32, 17)); for k in 0..3 { v.col[k] = c[k] } }) }
/// Shell, claws and eyes; feet at y = 0, front to -Z, 16 cm across the shell.
fn body() -> MeshData {
    // a flat wide shell: broadest before the middle, with a blunt edge
    let shell = sphere(1.0, 26).map(|v| { let p = v.p(); let wide = 1.0 - 0.22 * (p.z * 0.5 + 0.5).powi(2); v.pos = [p.x * 0.082 * wide, if p.y > 0.0 { p.y * 0.036 } else { p.y * 0.02 }, p.z * 0.058] }).smooth_normals(75.0);
    let mut m = tint(shell, |p| if p.y < -0.004 { BELLY } else if p.y > 0.024 || (p.x.abs() - 0.034).hypot(p.z + 0.004) < 0.013 && p.y > 0.0 { BACK } else { SHELL }).at(vec3(0.0, 0.049, 0.0));
    for s in [-1.0f32, 1.0] { let big = if s > 0.0 { 1.0 } else { 0.76 }; // one claw is larger
        m.append(&tint(tube(&[vec3(s * 0.05, 0.044, -0.034), vec3(s * 0.092, 0.05, -0.052), vec3(s * 0.08, 0.04, -0.082)], &[0.0105, 0.0135, 0.0115], 10), |_| SHELL));
        let hand = sphere(1.0, 12).scaled(vec3(0.019, 0.022, 0.027)).at(vec3(0.0, 0.0, -0.016)).with(tube(&[vec3(0.009, 0.002, -0.034), vec3(0.015, 0.003, -0.054), vec3(0.006, 0.002, -0.076)], &[0.0095, 0.0075, 0.002], 7)).with(tube(&[vec3(-0.009, 0.001, -0.034), vec3(-0.013, 0.002, -0.052), vec3(-0.004, 0.001, -0.07)], &[0.008, 0.006, 0.002], 7)); m.append(&tint(hand, |p| if p.z < -0.056 { TIP } else if p.y < -0.012 { mix_rgb(SHELL, BELLY, 0.45) } else { SHELL }).scaled(Vec3::splat(big)).ry(s * 0.5).at(vec3(s * 0.08, 0.038, -0.08)));
        m.append(&tint(tube(&[vec3(s * 0.02, 0.062, -0.044), vec3(s * 0.024, 0.084, -0.052)], &[0.0042, 0.0036], 6), |_| SHELL)); m.append(&sphere(0.0076, 12).smooth_normals(80.0).paint(Mat::Plastic, TIP).at(vec3(s * 0.024, 0.087, -0.052))); }
    m
}
/// Four of the eight legs: every second one, so that the two sets step in turn. Turned about the feet's middle on the ground.
fn legs(set: usize) -> MeshData { let mut m = MeshData::new();
    for (j, s) in [-1.0f32, 1.0].into_iter().enumerate() { for i in (0..4).filter(|i| (i + j) % 2 == set) { let f = i as f32 / 3.0; let a = lerp(-0.55, 0.75, f); let d = vec3(s * a.cos(), 0.0, a.sin()); let long = 1.0 - 0.16 * (f - 0.4).abs(); let hip = vec3(s * 0.056, 0.042, lerp(-0.026, 0.036, f)); let knee = hip + d * (0.054 * long) + Vec3::Y * 0.02; let foot = hip + d * (0.115 * long); let foot = vec3(foot.x, 0.0, foot.z);
        m.append(&tint(tube(&[hip, knee], &[0.0088, 0.0074], 8).smooth_normals(80.0), |_| SHELL)); m.append(&tint(tube(&[knee, knee.lerp(foot, 0.55) + d * 0.006, foot], &[0.0076, 0.0054, 0.0016], 8).smooth_normals(80.0), |p| if p.y < 0.016 { TIP } else { SHELL })); } }
    m }
/// A hole with the little heap that was thrown out of it.
fn hole() -> MeshData { let (n, wet, dark) = (22usize, [0xA8u8, 0x8C, 0x66], [0x1C, 0x16, 0x14]); let ring = |r: f32, y: f32, k: usize| { let a = k as f32 / n as f32 * TAU; vec3(a.cos() * r, y, a.sin() * r) }; let mut m = MeshData::new();
    let rows = [(0.105f32, -0.004f32), (0.066, 0.012), (0.046, 0.010), (0.036, 0.002)]; for (i, (r, y)) in rows.iter().enumerate() { for k in 0..=n { let rough = 1.0 + 0.16 * (hash2((k % n) as i32, i as i32, 3) - 0.5); m.verts.push(Vertex::new(ring(r * rough, *y, k), Vec3::Y, Vec2::ZERO)); if i > 0 && k > 0 { let w = n as u32 + 1; let b = i as u32 * w + k as u32; m.idx.extend([b - w - 1, b - 1, b, b - w - 1, b, b - w]) } } }
    let c = m.verts.len() as u32; m.verts.push(Vertex::new(vec3(0.0, 0.001, 0.0), Vec3::Y, Vec2::ZERO)); let e = 3 * (n as u32 + 1); for k in 1..=n as u32 { m.idx.extend([c, e + k, e + k - 1]) }
    let mut m = m.smooth_normals(80.0).paint(Mat::Flat, wet).map(|v| { let c = if v.p().xz().length() < 0.041 { dark } else { wet }; for k in 0..3 { v.col[k] = c[k] } });
    for k in 0..7 { let a = hash2(k, 1, 9) * 1.9; let r = 0.1 + 0.09 * hash2(k, 2, 9); m.append(&sphere(0.009 + 0.007 * hash2(k, 3, 9), 6).paint(Mat::Flat, wet).at(vec3(a.cos() * r, 0.004, a.sin() * r))); } m }
pub fn register(reg: &mut MeshRegistry) { if reg.get(NAMES[0]).is_some() { return } let k = Vec3::splat(1.15);
    for (n, m, near) in [(NAMES[0], body(), 9.0), (NAMES[1], legs(0), 9.0), (NAMES[2], legs(1), 9.0), (NAMES[3], hole(), 8.0)] { let m = m.scaled(k); let f = m.simplified(0.4, 0.03); reg.add_lods(n, vec![(m, near), (f, SEEN + 5.0)], vec![]); } }
