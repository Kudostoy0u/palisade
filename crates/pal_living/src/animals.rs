//! Gulls. A handful sits on a roof ridge or on the sand, looks about, and goes up with a cry when somebody comes too close, when a shot falls or something
//! blows up. They circle, and come back when it has been quiet for a while. So they tell everybody who looks up that somebody is there.
//! They belong to the match: the same for all players, and bots hear them. Nobody can hurt them; they are always gone in time.
//! One flock is one small state; where each bird is follows from it and the time, so nothing is stepped per bird.
use pal_core::{glam::Vec3Swizzles, math::*, mesh::*, phys::*, *};
use pal_sim::*;
use std::f32::consts::{PI, TAU};

pub const NAMES: [&str; 6] = ["animals/gull_sit", "animals/gull_body", "animals/gull_arm_l", "animals/gull_arm_r", "animals/gull_hand_l", "animals/gull_hand_r"];
/// Something alive to draw. `id` stays the same for the same part of the same animal: for motion vectors.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Beast { pub id: u32, pub mesh: MeshId, pub pos: Vec3, pub rot: Quat }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mood { /// on their perches
    Sit, /// up and circling
    Up, /// on the way down
    Land, /// their roof is gone, so they go too
    Leave }
#[derive(Clone, Debug)]
pub struct Flock { pub at: Vec3, pub mood: Mood, /// seconds in this mood
    pub t: f32, stay: f32, off: Vec2, turn: f32, seed: u32, spread: f32, on: Option<u32>, birds: u8, perch: [(Vec3, f32); MOST], gone: bool }
const MOST: usize = 6; const FLOCKS: usize = 44; const APART: f32 = 75.0;
/// climbing, landing, circle: seconds, metres, radians per second
const CLIMB: f32 = 3.0; const DOWN: f32 = 4.6; const ROUND: f32 = 14.0; const HIGH: f32 = 13.0; const OMEGA: f32 = 0.5;
const SHOULDER: Vec3 = Vec3::new(0.055, 0.045, -0.035); const ARM: f32 = 0.27;

impl Flock {
    fn h(&self, k: usize, n: i32) -> f32 { hash2(self.seed as i32 ^ (k as i32 * 131), n, 77) }
    fn circle(&self, k: usize, t: f32) -> Vec3 { let r = ROUND * (0.7 + 0.6 * self.h(k, 1)); let a = self.turn * OMEGA * (0.85 + 0.3 * self.h(k, 2)) * t + self.h(k, 3) * 1.6 + self.off.y.atan2(self.off.x); let c = self.at + vec3(self.off.x, 0.0, self.off.y) * 8.0; c + vec3(a.cos() * r, HIGH * (0.8 + 0.5 * self.h(k, 4)) + (t * 0.7 + self.h(k, 5) * TAU).sin() * 0.9, a.sin() * r) }
    fn ease(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
    /// Where bird `k` is, `t` seconds into the mood.
    fn place(&self, k: usize, t: f32) -> Vec3 { let p = self.perch[k % MOST].0; match self.mood {
        Mood::Sit => p,
        Mood::Up => { let t = (t - self.h(k, 6) * 0.45).max(0.0); let q = self.circle(k, t); let s = Self::ease(t / CLIMB); vec3(lerp(p.x, q.x, s), lerp(p.y, q.y, 1.0 - (1.0 - (t / CLIMB).min(1.0)).powi(2)), lerp(p.z, q.z, s)) }
        Mood::Land => { let q = self.circle(k, self.stay + t - self.h(k, 6) * 0.45); let s = Self::ease((t - self.h(k, 6) * 0.9) / DOWN); vec3(lerp(q.x, p.x, s), lerp(q.y, p.y, 1.0 - (1.0 - s).powf(1.5)), lerp(q.z, p.z, s)) }
        Mood::Leave => { let t = (t - self.h(k, 6) * 0.45).max(0.0); let w = Vec2::from_angle(self.off.y.atan2(self.off.x) + self.h(k, 3) * 0.5 - 0.25) * t * t / (t + 2.0) * 9.5; p + vec3(w.x, 2.6 * t * t / (t + 0.7) * 1.1 + self.h(k, 4) * t * 0.4, w.y) } } }
    /// Is bird `k` on its feet?
    fn sits(&self, k: usize, t: f32) -> bool { match self.mood { Mood::Sit => true, Mood::Up | Mood::Leave => t < self.h(k, 6) * 0.45, Mood::Land => t > DOWN + self.h(k, 6) * 0.9 } }
    /// How close this body may come before they go up; 0 = it does not count. Height counts almost double: footsteps below a roof matter less.
    fn alarmed_by(&self, a: &Actor, wide: f32) -> bool { if !a.alive { return false } let r = match a.mv.mode { MoveMode::Ground if a.seat.is_some() => 20.0, MoveMode::Ground => if a.mv.crouch { 2.5 } else if a.mv.vel.xz().length() > 6.5 { 11.0 } else { 6.5 }, _ => 16.0 }; let d = a.mv.pos - self.at; vec3(d.x, d.y * 1.8, d.z).length() < (r + self.spread) * wide }
}
pub struct Animals { pub flocks: Vec<Flock>, mesh: [Option<MeshId>; 6], time: f32 }
impl Animals {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Animals { Animals { flocks: settle(sim, reg), mesh: NAMES.map(|n| reg.get(n)), time: 0.0 } }
    /// After the sim's step.
    pub fn step(&mut self, sim: &mut Sim, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        self.time += DT; let tick = sim.tick; let n = sim.events.len();
        for i in 0..self.flocks.len() { let f = &mut self.flocks[i]; if f.gone { continue } f.t += DT;
            let calm = matches!(f.mood, Mood::Sit | Mood::Land); let mut who: Option<(Option<ActorId>, Vec3)> = None;
            if calm { // each flock looks round ten times a second, and listens always
                let wide = if f.mood == Mood::Land { 1.5 } else { 1.0 }; if (tick + i as u64) % 6 == 0 { who = sim.actors.iter().find(|a| f.alarmed_by(a, wide)).map(|a| (Some(a.id), a.mv.pos)) }
                if who.is_none() { for e in sim.events.get(..n).unwrap_or(&[]) { let near = |p: Vec3, r: f32| p.distance_squared(f.at) < r * r; match *e { GameEvent::Shot { actor, muzzle, .. } if near(muzzle, 45.0) => { who = Some((Some(actor), muzzle)); break } GameEvent::Explosion { pos, .. } if near(pos, 90.0) => { who = Some((None, pos)); break } _ => {} } } } }
            let homeless = f.mood != Mood::Leave && f.on.is_some_and(|o| !sim.objects.get(o as usize).is_some_and(|o| o.alive)); let from = who.map_or(f.at, |w| w.1);
            if who.is_some() || homeless { let sat = f.mood == Mood::Sit; let a = (f.at - from).xz(); f.off = a.normalize_or(Vec2::from_angle(f.h(0, 9) * TAU)); f.turn = if hash2(tick as i32, i as i32, 3) < 0.5 { 1.0 } else { -1.0 }; f.stay = 20.0 + 14.0 * hash2(tick as i32, i as i32, 4);
                if homeless { f.mood = Mood::Leave } else if sat { f.mood = Mood::Up } else { continue } f.t = 0.0; let (pos, count, actor) = (f.at, f.birds, who.and_then(|w| w.0)); sim.events.push(GameEvent::Living(LivingEvent::GullsUp { flock: i as u32, pos, count, actor })); if let Some(a) = actor { if heard.len() < 64 { heard.push((a, pos, 32.0)) } } continue }
            match f.mood {
                // a turned-back landing would jump: they only come down once nobody is near, and then they do land
                Mood::Up if f.t >= f.stay => { if sim.actors.iter().any(|a| f.alarmed_by(a, 1.7)) || blocked(f, &sim.phys) { f.stay += 6.0 } else { f.mood = Mood::Land; f.stay = f.t; f.t = 0.0 } }
                Mood::Land if f.t > DOWN + 1.0 => { f.mood = Mood::Sit; f.t = 0.0 } Mood::Leave if f.t > 16.0 => f.gone = true, _ => {} } }
    }
    pub fn draw(&self, eye: Vec3, range: f32, alpha: f32, mut out: impl FnMut(Beast)) { let Some(m) = self.mesh.iter().copied().collect::<Option<Vec<MeshId>>>() else { return };
        for (i, f) in self.flocks.iter().enumerate() { if f.gone || f.at.distance_squared(eye) > (range + 30.0).powi(2) { continue } let t = f.t + alpha.clamp(0.0, 1.0) * DT;
            for k in 0..(f.birds as usize).min(MOST) { let id = (i * MOST * 8 + k * 8) as u32; let p = f.place(k, t);
                if f.sits(k, t) { // looks about: a new direction now and then, a small bow
                    let s = self.time * (0.22 + 0.12 * f.h(k, 11)) + f.h(k, 12) * 9.0; let turn = |n: f32| (hash2(n as i32, k as i32 + i as i32 * 9, 5) - 0.5) * 1.9; let a = Flock::ease((s.fract() - 0.86) / 0.14); let bow = (s.fract() * 11.0).sin().max(0.0).powi(6) * 0.16 * (f.h(k, 13) + 0.2);
                    out(Beast { id, mesh: m[0], pos: p, rot: Quat::from_rotation_y(f.perch[k].1 + lerp(turn(s.floor()), turn(s.floor() + 1.0), a)) * Quat::from_rotation_x(-bow) }); continue }
                let v = (f.place(k, t + 0.04) - p) / 0.04; let w = (f.place(k, t + 0.3) - f.place(k, t + 0.26)) / 0.04; let yaw = (-v.x).atan2(-v.z); let mut turn = (-w.x).atan2(-w.z) - yaw; turn = (turn + PI).rem_euclid(TAU) - PI;
                let flare = if f.mood == Mood::Land { Flock::ease((t - f.h(k, 6) * 0.9) / DOWN * 3.0 - 2.0) } else { 0.0 }; let pitch = (v.y.atan2(v.xz().length()) * 0.6).clamp(-0.5, 0.7) * (1.0 - flare) + flare * 0.55; let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z((turn * 1.1).clamp(-0.7, 0.7)) * Quat::from_rotation_x(pitch);
                // hard strokes on the way up and just before landing, else some strokes and a long glide
                let work = if f.mood == Mood::Up { 1.0 - Flock::ease((t - CLIMB) / 1.5) } else if f.mood == Mood::Leave { 1.0 } else { flare }; let bout = Flock::ease((t * 0.42 + f.h(k, 7) * TAU).sin() * 2.5 - 0.4).max(work); let ph = t * TAU * lerp(2.6, 4.4, work) + f.h(k, 8) * TAU; let up = lerp(0.1, 0.12 + 0.72 * ph.sin(), bout); let hand = lerp(-0.16, 0.6 * (ph - 1.2).sin() - 0.12, bout); let bob = Vec3::Y * (-ph.cos() * 0.035 * bout);
                let pos = p + Vec3::Y * 0.16 + bob; out(Beast { id, mesh: m[1], pos, rot });
                for s in [0usize, 1] { let q = if s == 0 { -1.0 } else { 1.0 }; let r = rot * Quat::from_rotation_z(up * q); let at = pos + rot * vec3(SHOULDER.x * q, SHOULDER.y, SHOULDER.z); out(Beast { id: id + 1 + s as u32, mesh: m[2 + s], pos: at, rot: r }); out(Beast { id: id + 3 + s as u32, mesh: m[4 + s], pos: at + r * vec3(ARM * q, 0.0, 0.0), rot: r * Quat::from_rotation_z(hand * q) }) } } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for f in &self.flocks { u(f.mood as u64 | (f.gone as u64) << 4); u(f.t.to_bits() as u64); u(f.stay.to_bits() as u64) } }
}
/// Has somebody built something where they want to sit?
fn blocked(f: &Flock, phys: &PhysWorld) -> bool { f.perch.iter().take(f.birds as usize).any(|p| phys.raycast(p.0 + Vec3::Y * 2.5, Vec3::NEG_Y, 2.35, |_| false).is_some()) }

/// Where flocks sit: ridges of roofs near the water, and open sand. The same places in every match on this island.
fn settle(sim: &Sim, reg: &MeshRegistry) -> Vec<Flock> {
    let hf = &sim.world.terrain.hf; let phys = &sim.phys; let ridge: Vec<bool> = reg.meshes.iter().map(|m| m.name.starts_with("kit/") && m.name.split(['/', '.']).nth(2) == Some("roof_ridge")).collect();
    let coast = |p: Vec2, r: f32| (0..10).any(|k| { let q = p + Vec2::from_angle(k as f32 / 10.0 * TAU) * r; hf.height(q.x, q.y) < -0.4 });
    let mut spots: Vec<(Vec3, Option<u32>, f32)> = vec![]; for (i, o) in sim.world.objects.iter().enumerate() { if ridge.get(o.mesh.0 as usize) == Some(&true) && (coast(o.pos.xz(), 60.0) || coast(o.pos.xz(), 120.0)) { spots.push((o.pos, Some(i as u32), yaw_of(o.rot))) } }
    let mut rng = Rng::new(0x6011); let half = (hf.n - 1) as f32 * hf.spacing * 0.5; let mid = hf.origin + Vec2::splat(half); for _ in 0..6000 { let p = mid + vec2(rng.range(-half, half), rng.range(-half, half)); let y = hf.height(p.x, p.y); if (0.35..1.7).contains(&y) && coast(p, 14.0) && (hf.height(p.x + 2.0, p.y) - y).abs() < 0.5 && (hf.height(p.x, p.y + 2.0) - y).abs() < 0.5 { spots.push((vec3(p.x, y, p.y), None, rng.range(0.0, TAU))) } }
    for i in (1..spots.len()).rev() { spots.swap(i, rng.below(i + 1)) } let mut all: Vec<Flock> = vec![];
    // roofs and sand in turn, so that neither takes every place
    for want in [true, false, true, false] { for &(p, on, yaw) in &spots { if on.is_some() != want || all.len() >= if want { FLOCKS } else { FLOCKS - 8 } || all.iter().filter(|f| f.on.is_some() == want).count() >= FLOCKS / 2 + 4 || all.iter().any(|f| f.at.xz().distance_squared(p.xz()) < APART * APART) { continue }
        let n = 3 + rng.below(4); let mut perch = [(p, yaw); MOST]; let mut got = 0; for k in 0..n * 3 { if got == n { break } let q = if on.is_some() { let d = Quat::from_rotation_y(yaw) * Vec3::X; p + d * (k as f32 * 0.62 - n as f32 * 0.8 + rng.range(-0.14, 0.14)) } else { p + yaw_dir(rng.range(0.0, TAU)) * rng.range(0.6, 3.4) };
            let Some(h) = phys.raycast(q + Vec3::Y * 6.0, Vec3::NEG_Y, 9.0, |_| false) else { continue }; let good = if let Some(i) = on { h.nrm.y > 0.3 && h.pos.y > p.y - 0.5 && matches!(h.owner, Owner::Object(o) if o == i || ridge.get(sim.world.objects[o as usize].mesh.0 as usize) == Some(&true)) } else { h.owner == Owner::Terrain && h.pos.y > 0.2 };
            if good && perch[..got].iter().all(|x| x.0.distance_squared(h.pos) > 0.2) { perch[got] = (h.pos, rng.range(-PI, PI)); got += 1 } }
        if got < 3 { continue } let at = perch[..got].iter().map(|p| p.0).sum::<Vec3>() / got as f32; let spread = perch[..got].iter().map(|p| p.0.distance(at)).fold(0.0, f32::max); all.push(Flock { at, mood: Mood::Sit, t: 0.0, stay: 0.0, off: Vec2::X, turn: 1.0, seed: rng.below(1 << 30) as u32, spread, on, birds: got as u8, perch, gone: false }) } }
    all
}
fn yaw_of(q: Quat) -> f32 { let d = q * Vec3::NEG_Z; (-d.x).atan2(-d.z) }

// ---------------------------------------------------------------- the bird. Origin: between the shoulders in the air, between the feet when it sits. Front = -Z
const WHITE: [u8; 3] = [0xF1, 0xEC, 0xE0]; const SLATE: [u8; 3] = [0x6C, 0x7E, 0x96]; const INK: [u8; 3] = [0x27, 0x30, 0x45]; const BILL: [u8; 3] = [0xEE, 0xA8, 0x3A]; const FOOT: [u8; 3] = [0xE8, 0x78, 0x58];
/// Rings along the body: (z, y, half width, half height), front first.
fn hull(rows: &[(f32, f32, f32, f32)], segs: u32) -> MeshData { let mut m = MeshData::new(); let n = segs + 1;
    for (i, r) in rows.iter().enumerate() { for k in 0..=segs { let a = k as f32 / segs as f32 * TAU; let p = vec3(a.sin() * r.2, r.1 + a.cos() * r.3, r.0); m.verts.push(Vertex::new(p, vec3(a.sin(), a.cos(), 0.0), vec2(a * 0.1, r.0))); if i > 0 && k > 0 { let b = i as u32 * n + k; m.idx.extend([b - n - 1, b - n, b, b - n - 1, b, b - 1]) } } }
    let (f, l) = (rows[0], rows[rows.len() - 1]); for (r, i, z) in [(f, 0u32, -1.0f32), (l, rows.len() as u32 - 1, 1.0)] { let c = m.verts.len() as u32; m.verts.push(Vertex::new(vec3(0.0, r.1, r.0), Vec3::Z * z, Vec2::ZERO)); for k in 1..=segs { let b = i * n + k; if z < 0.0 { m.idx.extend([c, b, b - 1]) } else { m.idx.extend([c, b - 1, b]) } } }
    m.smooth_normals(70.0) }
fn paint(m: MeshData, f: impl Fn(Vec3) -> [u8; 3]) -> MeshData { m.paint(Mat::Flat, WHITE).map(|v| { let c = f(v.p()); for k in 0..3 { v.col[k] = c[k] } }) }
fn head(c: Vec3) -> MeshData { let mut m = paint(hull(&[(-0.062, 0.0, 0.012, 0.014), (-0.05, 0.004, 0.03, 0.032), (-0.02, 0.008, 0.043, 0.045), (0.015, 0.006, 0.043, 0.045), (0.045, 0.0, 0.034, 0.036)], 12), |_| WHITE);
    m.append(&hull(&[(-0.128, -0.02, 0.003, 0.006), (-0.118, -0.012, 0.008, 0.013), (-0.09, -0.005, 0.0095, 0.014), (-0.05, -0.002, 0.014, 0.017)], 8).paint(Mat::Plastic, BILL)); m.append(&bbox(vec3(0.012, 0.007, 0.016), 0.0, 1).paint(Mat::Plastic, [0xD8, 0x4A, 0x34]).at(vec3(0.0, -0.021, -0.107)));
    for s in [-1.0f32, 1.0] { m.append(&sphere(0.0085, 8).paint(Mat::Plastic, INK).at(vec3(s * 0.034, 0.018, -0.032))); } m.at(c) }
fn tail(a: Vec3, tilt: f32) -> MeshData { let mut m = MeshData::new(); for s in [1.0f32, -1.0] { let b = m.verts.len() as u32; let y = s * 0.005; for p in [vec3(-0.028, y, 0.0), vec3(0.028, y, 0.0), vec3(0.062, y * 0.3, 0.115), vec3(0.022, y * 0.3, 0.128), vec3(-0.022, y * 0.3, 0.128), vec3(-0.062, y * 0.3, 0.115)] { m.verts.push(Vertex::new(p, Vec3::Y * s, p.xz())) } for t in [[0u32, 2, 1], [0, 3, 2], [0, 4, 3], [0, 5, 4]] { if s > 0.0 { m.idx.extend(t.map(|i| b + i)) } else { m.idx.extend([t[0], t[2], t[1]].map(|i| b + i)) } } } paint(m, |_| WHITE).rx(tilt).at(a) }
fn body() -> MeshData { let mut m = paint(hull(&[(-0.17, 0.03, 0.03, 0.032), (-0.12, 0.018, 0.05, 0.05), (-0.05, 0.004, 0.068, 0.064), (0.03, 0.0, 0.066, 0.06), (0.1, 0.008, 0.045, 0.042), (0.16, 0.018, 0.022, 0.018)], 14), |p| if p.y > 0.04 && p.z > -0.1 && p.z < 0.12 { SLATE } else { WHITE }); m.append(&head(vec3(0.0, 0.038, -0.205))); m.append(&tail(vec3(0.0, 0.02, 0.135), 0.05)); for s in [-1.0f32, 1.0] { m.append(&cylinder(0.006, 0.005, 0.1, 6, 0.0).paint(Mat::Plastic, FOOT).rx(PI * 0.5).at(vec3(s * 0.024, -0.04, 0.05))); } m }
fn sitting() -> MeshData { let y = 0.17; let mut m = paint(hull(&[(-0.115, 0.055, 0.03, 0.045), (-0.09, 0.04, 0.052, 0.066), (-0.03, 0.015, 0.072, 0.078), (0.04, 0.0, 0.068, 0.068), (0.11, -0.004, 0.044, 0.042), (0.17, 0.0, 0.02, 0.016)], 14), |_| WHITE);
    m.append(&paint(hull(&[(0.0, 0.0, 0.034, 0.034), (0.04, 0.0, 0.036, 0.038), (0.08, 0.0, 0.044, 0.05), (0.13, 0.0, 0.05, 0.058)], 12), |_| WHITE).rx(1.3).at(vec3(0.0, 0.162, -0.112))); m.append(&head(vec3(0.0, 0.155, -0.125))); m.append(&tail(vec3(0.0, 0.0, 0.14), -0.06));
    // folded wings: slate shells along the sides, ink tips crossed over the tail
    for s in [-1.0f32, 1.0] { m.append(&paint(hull(&[(-0.085, 0.02, 0.012, 0.03), (-0.05, 0.022, 0.024, 0.056), (0.03, 0.02, 0.026, 0.054), (0.11, 0.02, 0.017, 0.032), (0.17, 0.024, 0.011, 0.017), (0.25, 0.034, 0.003, 0.004)], 10), |p| if p.z > 0.135 { INK } else if p.z > 0.115 { WHITE } else { SLATE }).ry(s * -0.13).at(vec3(s * 0.052, 0.0, 0.0))); }
    let mut m = m.rx(0.14).at(Vec3::Y * y); for s in [-1.0f32, 1.0] { m.append(&cylinder(0.0065, 0.006, 0.12, 6, 0.0).paint(Mat::Plastic, FOOT).at(vec3(s * 0.028, 0.0, 0.012))); let mut f = MeshData::new(); for q in [1.0f32, -1.0] { let b = f.verts.len() as u32; for p in [vec3(0.0, 0.007, 0.012), vec3(-0.03, 0.004, -0.05), vec3(0.0, 0.004, -0.058), vec3(0.03, 0.004, -0.05)] { f.verts.push(Vertex::new(p, Vec3::Y * q, p.xz())) } if q > 0.0 { f.idx.extend([b, b + 2, b + 1, b, b + 3, b + 2]) } else { f.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]) } } m.append(&f.paint(Mat::Plastic, FOOT).at(vec3(s * 0.028, 0.0, 0.0))); } m }
/// A piece of the right wing from x = 0 to `len`: front and back edge over 0..1, slightly arched, ink at the tip.
fn wing(len: f32, lead: impl Fn(f32) -> f32, trail: impl Fn(f32) -> f32, col: impl Fn(Vec2) -> [u8; 3]) -> MeshData { let (nx, nz) = (6u32, 4u32); let mut m = MeshData::new();
    for s in [1.0f32, -1.0] { let b = m.verts.len() as u32; for i in 0..=nx { let u = i as f32 / nx as f32; for j in 0..=nz { let v = j as f32 / nz as f32; let p = vec3(u * len, (v * PI).sin() * (0.018 + s * 0.007) * (1.0 - u * 0.4) * if s > 0.0 { 1.0 } else { 0.9 }, lerp(lead(u), trail(u), v)); m.verts.push(Vertex::new(p, Vec3::Y * s, p.xz())); if i > 0 && j > 0 { let c = b + i * (nz + 1) + j; let (a, d, e) = (c - 1, c - nz - 1, c - nz - 2); if s < 0.0 { m.idx.extend([e, a, c, e, c, d]) } else { m.idx.extend([e, c, a, e, d, c]) } } } } }
    let m = m.smooth_normals(60.0); m.paint(Mat::Flat, WHITE).map(|v| { let p = v.p(); let under = v.n().y < 0.0; let c = col(vec2(p.x / len, p.z)); let c = if under && c == SLATE { WHITE } else { c }; for k in 0..3 { v.col[k] = c[k] } }) }
fn arm() -> MeshData { wing(ARM, |u| -0.07 - 0.02 * u, |u| 0.105 - 0.015 * u, |p| if p.y > 0.075 { WHITE } else { SLATE }) }
fn hand() -> MeshData { wing(0.36, |u| -0.09 + 0.17 * u * u, |u| 0.09 + 0.1 * u * (1.0 - u * 0.1), |p| if p.x > 0.62 && p.x < 0.72 && p.y > 0.05 { WHITE } else if p.x > 0.5 { INK } else { SLATE }) }
fn flip(m: MeshData) -> MeshData { let mut m = m.map(|v| { v.pos[0] = -v.pos[0]; v.nrm[0] = v.nrm[0].saturating_neg() }); for t in m.idx.chunks_exact_mut(3) { t.swap(1, 2) } m }
/// After `models::register`.
pub fn register(reg: &mut MeshRegistry) { if reg.get(NAMES[0]).is_some() { return } let k = Vec3::splat(1.18); let far = |m: &MeshData| m.simplified(0.35, 0.06);
    for (n, m) in NAMES.iter().zip([sitting(), body(), flip(arm()), arm(), flip(hand()), hand()]) { let m = m.scaled(k); let f = far(&m); reg.add_lods(n, vec![(m, 22.0), (f, 190.0)], vec![]); } }
