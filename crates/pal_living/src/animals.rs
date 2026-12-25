//! Gulls, crows and sparrows. Gulls: a handful sits on a roof ridge or on the sand, looks about, and goes up with a cry when somebody comes too close, when a shot falls or something
//! blows up. They circle, and come back when it has been quiet for a while. So they tell everybody who looks up that somebody is there.
//! They belong to the match: the same for all players, and bots hear them. A shot or a blast that meets one turns it into a burst of feathers; the others fly on
//! without it.
//! Crows stand on open ground inland and make off in one line, straight away from whoever comes: the sky gives him away. Sparrows sit on roof ridges inland.
//! One flock is one small state; where each bird is follows from it and the time, so nothing is stepped per bird.
use pal_core::{glam::Vec3Swizzles, math::*, mesh::*, phys::*, *};
use crate::{aim, loose::off};
use pal_sim::*;
use std::f32::consts::{PI, TAU};

pub const NAMES: [&str; 6] = ["animals/gull_sit", "animals/gull_body", "animals/gull_arm_l", "animals/gull_arm_r", "animals/gull_hand_l", "animals/gull_hand_r"];
/// What differs from one bird to the next: size against the gull, how far from their place they circle, how high, and the way they are heard (metres).
struct Kind { mesh: &'static str, size: f32, away: f32, high: f32, round: f32, heard: f32, most: usize, apart: f32 }
const KINDS: [Kind; 3] = [Kind { mesh: "gull", size: 1.0, away: 8.0, high: 1.0, round: 1.0, heard: 32.0, most: FLOCKS, apart: APART },
    Kind { mesh: "crow", size: 0.92, away: 62.0, high: 0.9, round: 0.8, heard: 30.0, most: 26, apart: 120.0 }, Kind { mesh: "sparrow", size: 0.42, away: 22.0, high: 0.4, round: 0.5, heard: 14.0, most: 24, apart: 90.0 }];
const PARTS: [&str; 6] = ["sit", "body", "arm_l", "arm_r", "hand_l", "hand_r"];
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
pub struct Flock { pub kind: BirdKind, pub at: Vec3, pub mood: Mood, /// seconds in this mood
    pub t: f32, stay: f32, off: Vec2, turn: f32, seed: u32, spread: f32, on: Option<u32>, birds: u8, /// bit k: bird k was hit and is gone for good
    lost: u8, perch: [(Vec3, f32); MOST], pub gone: bool }
/// How near a shot must pass to the middle of a bird.
const HIT: f32 = 0.24; /// from the bird hospital to the locker on its ledge
const LEDGE: Vec3 = Vec3::new(16.2, -0.1, 2.0);
const MOST: usize = 6; const FLOCKS: usize = 44; const APART: f32 = 75.0;
/// climbing, landing, circle: seconds, metres, radians per second
const CLIMB: f32 = 3.0; const DOWN: f32 = 4.6; const ROUND: f32 = 14.0; const HIGH: f32 = 13.0; const OMEGA: f32 = 0.5;
const SHOULDER: Vec3 = Vec3::new(0.055, 0.045, -0.035); const ARM: f32 = 0.27;

impl Flock {
    fn k(&self) -> &'static Kind { &KINDS[(self.kind as usize).min(2)] }
    /// Is bird `k` part of this flock and still alive?
    pub fn has(&self, k: usize) -> bool { k < self.birds as usize && self.lost >> k & 1 == 0 }
    fn left(&self) -> u8 { self.birds.saturating_sub(self.lost.count_ones() as u8) }
    fn h(&self, k: usize, n: i32) -> f32 { hash2(self.seed as i32 ^ (k as i32 * 131), n, 77) }
    fn circle(&self, k: usize, t: f32) -> Vec3 { let r = ROUND * self.k().round * (0.7 + 0.6 * self.h(k, 1)); let a = self.turn * OMEGA * (0.85 + 0.3 * self.h(k, 2)) * t + self.h(k, 3) * 1.6 + self.off.y.atan2(self.off.x); let c = self.at + vec3(self.off.x, 0.0, self.off.y) * self.k().away; c + vec3(a.cos() * r, HIGH * self.k().high * (0.8 + 0.5 * self.h(k, 4)) + (t * 0.7 + self.h(k, 5) * TAU).sin() * 0.9, a.sin() * r) }
    fn ease(x: f32) -> f32 { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
    /// Where bird `k` is, `t` seconds into the mood.
    pub fn place(&self, k: usize, t: f32) -> Vec3 { let p = self.perch[k % MOST].0; match self.mood {
        Mood::Sit => p,
        Mood::Up => { let t = (t - self.h(k, 6) * 0.45).max(0.0); let q = self.circle(k, t); let s = Self::ease(t / CLIMB); vec3(lerp(p.x, q.x, s), lerp(p.y, q.y, 1.0 - (1.0 - (t / CLIMB).min(1.0)).powi(2)), lerp(p.z, q.z, s)) }
        Mood::Land => { let q = self.circle(k, self.stay + t - self.h(k, 6) * 0.45); let s = Self::ease((t - self.h(k, 6) * 0.9) / DOWN); vec3(lerp(q.x, p.x, s), lerp(q.y, p.y, 1.0 - (1.0 - s).powf(1.5)), lerp(q.z, p.z, s)) }
        Mood::Leave => { let t = (t - self.h(k, 6) * 0.45).max(0.0); let w = Vec2::from_angle(self.off.y.atan2(self.off.x) + self.h(k, 3) * 0.5 - 0.25) * t * t / (t + 2.0) * 9.5; p + vec3(w.x, 2.6 * t * t / (t + 0.7) * 1.1 + self.h(k, 4) * t * 0.4, w.y) } } }
    /// Is bird `k` on its feet?
    fn sits(&self, k: usize, t: f32) -> bool { match self.mood { Mood::Sit => true, Mood::Up | Mood::Leave => t < self.h(k, 6) * 0.45, Mood::Land => t > DOWN + self.h(k, 6) * 0.9 } }
    /// How close this body may come before they go up; 0 = it does not count. Height counts almost double: footsteps below a roof matter less.
    fn alarmed_by(&self, a: &Actor, wide: f32) -> bool { if !a.alive { return false } let r = match a.mv.mode { MoveMode::Ground if a.seat.is_some() => 20.0, MoveMode::Ground => if a.mv.crouch { 2.5 } else if a.mv.vel.xz().length() > 6.5 { 11.0 } else { 6.5 }, _ => 16.0 }; let d = a.mv.pos - self.at; vec3(d.x, d.y * 1.8, d.z).length() < (r + self.spread) * wide }
}
pub struct Animals { pub crabs: crate::crabs::Crabs, pub fish: crate::fish::Fish, pub flocks: Vec<Flock>, /// as they sat when the match was made
    home: Vec<Flock>, mesh: [[Option<MeshId>; 6]; 3], time: f32 }
impl Animals {
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Animals { let flocks = settle(sim, reg); Animals { crabs: crate::crabs::Crabs::new(sim, reg), fish: crate::fish::Fish::new(sim, reg), home: flocks.clone(), flocks, mesh: std::array::from_fn(|k| std::array::from_fn(|i| reg.get(&name_of(k, i)))), time: 0.0 } }
    /// The Courier leaves: every bird sits where it sat, none was hit.
    pub(crate) fn restore(&mut self) { self.flocks.clone_from(&self.home); self.crabs.restore(); self.fish.restore() }
    /// After the sim's step.
    pub fn step(&mut self, sim: &mut Sim, from: usize, heard: &mut Vec<(ActorId, Vec3, f32)>) {
        self.time += DT; let tick = sim.tick; self.crabs.step(sim); self.fish.step(sim); self.struck(sim, from); let n = sim.events.len();
        for i in 0..self.flocks.len() { let f = &mut self.flocks[i]; if f.gone { continue } f.t += DT;
            let calm = matches!(f.mood, Mood::Sit | Mood::Land); let mut who: Option<(Option<ActorId>, Vec3)> = None;
            if calm { // each flock looks round ten times a second, and listens always
                let wide = if f.mood == Mood::Land { 1.5 } else { 1.0 }; if (tick + i as u64) % 6 == 0 { who = sim.actors.iter().find(|a| f.alarmed_by(a, wide)).map(|a| (Some(a.id), a.mv.pos)) }
                if who.is_none() { for e in sim.events.get(..n).unwrap_or(&[]) { let near = |p: Vec3, r: f32| p.distance_squared(f.at) < r * r; match *e { GameEvent::Shot { actor, muzzle, .. } if near(muzzle, 45.0) => { who = Some((Some(actor), muzzle)); break } GameEvent::Explosion { pos, .. } if near(pos, 90.0) => { who = Some((None, pos)); break } _ => {} } } } }
            let homeless = f.mood != Mood::Leave && f.on.is_some_and(|o| !sim.objects.get(o as usize).is_some_and(|o| o.alive)); let from = who.map_or(f.at, |w| w.1);
            if who.is_some() || homeless { let sat = f.mood == Mood::Sit; let a = (f.at - from).xz(); f.off = a.normalize_or(Vec2::from_angle(f.h(0, 9) * TAU)); f.turn = if hash2(tick as i32, i as i32, 3) < 0.5 { 1.0 } else { -1.0 }; f.stay = 20.0 + 14.0 * hash2(tick as i32, i as i32, 4);
                if homeless { f.mood = Mood::Leave } else if sat { f.mood = Mood::Up } else { continue } f.t = 0.0; let (pos, count, actor, kind) = (f.at, f.left(), who.and_then(|w| w.0), f.kind); sim.events.push(GameEvent::Living(if kind == BirdKind::Gull { LivingEvent::GullsUp { flock: i as u32, pos, count, actor } } else { LivingEvent::BirdsUp { flock: i as u32, kind, pos, count, actor } })); if let Some(a) = actor { if heard.len() < 64 { heard.push((a, pos, f.k().heard)) } } continue }
            match f.mood {
                // a turned-back landing would jump: they only come down once nobody is near, and then they do land
                Mood::Up if f.t >= f.stay => { if sim.actors.iter().any(|a| f.alarmed_by(a, 1.7)) || blocked(f, &sim.phys) { f.stay += 6.0 } else { f.mood = Mood::Land; f.stay = f.t; f.t = 0.0 } }
                Mood::Land if f.t > DOWN + 1.0 => { f.mood = Mood::Sit; f.t = 0.0 } Mood::Leave if f.t > 16.0 => f.gone = true, _ => {} } }
    }
    /// Birds that a shot or a blast of this tick meets, where they are drawn at that moment. A wall in between has already ended the shot.
    fn struck(&mut self, sim: &mut Sim, from: usize) { let lines = &aim::lines(sim, from);
        let n = sim.events.len(); for e in from.min(n)..n { let (a, b, r, wide, actor) = match sim.events[e] { GameEvent::Tracer { actor, from, to, .. } => (from, to, HIT, 0.0, Some(actor)), GameEvent::Explosion { pos, radius } => (pos, pos, radius, radius, None), _ => continue }; let line = aim::of(lines, e);
            // a blast takes all it reaches; a bullet takes one bird: the one nearest to the crosshair, or else the one nearest to the bullet's own line
            let mut best: Option<(bool, f32, usize, usize, Vec3)> = None; let dir = (b - a).normalize_or_zero();
            for i in 0..self.flocks.len() { let f = &mut self.flocks[i]; if f.gone { continue } let reach = wide + match f.mood { Mood::Sit => f.spread + 1.0, Mood::Leave => 160.0, _ => 36.0 + f.k().away }; if off(f.at, a, b) > reach && line.is_none_or(|l| { let (o, q) = l.far(); off(f.at, o, q) > reach }) { continue }
                for k in 0..(f.birds as usize).min(MOST) { if f.lost >> k & 1 == 1 { continue } let pos = f.place(k, f.t) + if f.mood == Mood::Sit { Vec3::Y * (0.17 * f.k().size) } else { Vec3::ZERO };
                    if wide > 0.0 { if off(pos, a, b) <= r { f.lost |= 1 << k; sim.events.push(GameEvent::Living(LivingEvent::BirdHit { flock: i as u32, bird: k as u8, pos, dir, actor })) } continue }
                    let near = r * f.k().size.max(0.6); let (sight, own) = (line.and_then(|l| l.on(&sim.phys, pos, near)).unwrap_or(f32::MAX), off(pos, a, b));
                    let c = if sight <= near { (false, sight, i, k, pos) } else if own <= near { (true, own, i, k, pos) } else { continue }; if best.is_none_or(|b| (c.0, c.1) < (b.0, b.1)) { best = Some(c) } }
                if f.left() == 0 { f.gone = true } }
            if let Some((_, _, i, k, pos)) = best { let f = &mut self.flocks[i]; f.lost |= 1 << k; if f.left() == 0 { f.gone = true } sim.events.push(GameEvent::Living(LivingEvent::BirdHit { flock: i as u32, bird: k as u8, pos, dir, actor })) } }
    }
    /// Birds hit in this match.
    pub fn lost(&self) -> u32 { self.flocks.iter().map(|f| f.lost.count_ones()).sum() }
    pub fn draw(&self, eye: Vec3, range: f32, alpha: f32, mut out: impl FnMut(Beast)) { self.crabs.draw(eye, range, alpha, &mut out); self.fish.draw(eye, range, alpha, &mut out); let set: [Option<[MeshId; 6]>; 3] = std::array::from_fn(|k| { let m = &self.mesh[k]; Some([m[0]?, m[1]?, m[2]?, m[3]?, m[4]?, m[5]?]) });
        for (i, f) in self.flocks.iter().enumerate() { let Some(m) = set[(f.kind as usize).min(2)] else { continue }; let big = f.k().size; if f.gone || f.at.distance_squared(eye) > (range + 22.0 + f.k().away).powi(2) { continue } let t = f.t + alpha.clamp(0.0, 1.0) * DT;
            for k in (0..(f.birds as usize).min(MOST)).filter(|k| f.lost >> k & 1 == 0) { let id = (i * MOST * 8 + k * 8) as u32; let p = f.place(k, t);
                if f.sits(k, t) { // looks about: a new direction now and then, a small bow
                    let s = self.time * (0.22 + 0.12 * f.h(k, 11)) + f.h(k, 12) * 9.0; let turn = |n: f32| (hash2(n as i32, k as i32 + i as i32 * 9, 5) - 0.5) * 1.9; let a = Flock::ease((s.fract() - 0.86) / 0.14); let bow = (s.fract() * 11.0).sin().max(0.0).powi(6) * 0.16 * (f.h(k, 13) + 0.2);
                    out(Beast { id, mesh: m[0], pos: p, rot: Quat::from_rotation_y(f.perch[k].1 + lerp(turn(s.floor()), turn(s.floor() + 1.0), a)) * Quat::from_rotation_x(-bow) }); continue }
                let v = (f.place(k, t + 0.04) - p) / 0.04; let w = (f.place(k, t + 0.3) - f.place(k, t + 0.26)) / 0.04; let yaw = (-v.x).atan2(-v.z); let mut turn = (-w.x).atan2(-w.z) - yaw; turn = (turn + PI).rem_euclid(TAU) - PI;
                let flare = if f.mood == Mood::Land { Flock::ease((t - f.h(k, 6) * 0.9) / DOWN * 3.0 - 2.0) } else { 0.0 }; let pitch = (v.y.atan2(v.xz().length()) * 0.6).clamp(-0.5, 0.7) * (1.0 - flare) + flare * 0.55; let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_z((turn * 1.1).clamp(-0.7, 0.7)) * Quat::from_rotation_x(pitch);
                // hard strokes on the way up and just before landing, else some strokes and a long glide
                let work = if f.mood == Mood::Up { 1.0 - Flock::ease((t - CLIMB) / 1.5) } else if f.mood == Mood::Leave { 1.0 } else { flare }; let bout = Flock::ease((t * 0.42 + f.h(k, 7) * TAU).sin() * 2.5 - 0.4).max(work); let ph = t * TAU * lerp(2.6, 4.4, work) * big.powf(-0.7) + f.h(k, 8) * TAU; let up = lerp(0.1, 0.12 + 0.72 * ph.sin(), bout); let hand = lerp(-0.16, 0.6 * (ph - 1.2).sin() - 0.12, bout); let bob = Vec3::Y * (-ph.cos() * 0.035 * bout);
                let pos = p + Vec3::Y * (0.16 * big) + bob * big; out(Beast { id, mesh: m[1], pos, rot });
                for s in [0usize, 1] { let q = if s == 0 { -1.0 } else { 1.0 }; let r = rot * Quat::from_rotation_z(up * q); let at = pos + rot * (vec3(SHOULDER.x * q, SHOULDER.y, SHOULDER.z) * big); out(Beast { id: id + 1 + s as u32, mesh: m[2 + s], pos: at, rot: r }); out(Beast { id: id + 3 + s as u32, mesh: m[4 + s], pos: at + r * vec3(ARM * big * q, 0.0, 0.0), rot: r * Quat::from_rotation_z(hand * q) }) } } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { self.crabs.hash(u); self.fish.hash(u); for f in &self.flocks { u(f.mood as u64 | (f.gone as u64) << 4 | (f.lost as u64) << 8); u(f.t.to_bits() as u64); u(f.stay.to_bits() as u64) } }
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
        if got < 3 { continue } let at = perch[..got].iter().map(|p| p.0).sum::<Vec3>() / got as f32; let spread = perch[..got].iter().map(|p| p.0.distance(at)).fold(0.0, f32::max); all.push(Flock { kind: BirdKind::Gull, at, mood: Mood::Sit, t: 0.0, stay: 0.0, off: Vec2::X, turn: 1.0, seed: rng.below(1 << 30) as u32, spread, on, birds: got as u8, lost: 0, perch, gone: false }) } }
    inland(sim, &ridge, &coast, &mut all); all.extend(healed(sim, reg)); all
}
/// One gull that the bird hospital in the cape has let go again: it still sits on the ledge outside, beside the locker, and looks over the lagoon. Last in the list, so that every other flock keeps its place and number.
fn healed(sim: &Sim, reg: &MeshRegistry) -> Option<Flock> {
    let cave = reg.get("east/cave")?; let c = sim.world.objects.iter().find(|o| o.mesh == cave)?.pos; let locker = c + LEDGE; let out = |k: i32| yaw_dir(-PI * 0.75 + k as f32 * 0.35);
    // the first level place an arm's length and a half from the locker, seen from the side of the water, with air above it
    let (at, _) = (0..18).map(|k| if k % 2 == 0 { k / 2 } else { -(k + 1) / 2 }).flat_map(|k| [1.7f32, 2.3].map(|r| locker + out(k) * r)).find_map(|q| { let h = sim.phys.raycast(q + Vec3::Y * 2.5, Vec3::NEG_Y, 4.0, |_| false)?;
        let level = h.nrm.y > 0.95 && (h.pos.y - locker.y).abs() < 0.8 && [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z].iter().all(|d| sim.phys.raycast(h.pos + *d * 0.25 + Vec3::Y, Vec3::NEG_Y, 2.0, |_| false).is_some_and(|g| (g.pos.y - h.pos.y).abs() < 0.12)); level.then_some((h.pos, h.owner)) })?;
    Some(Flock { kind: BirdKind::Gull, at, mood: Mood::Sit, t: 0.0, stay: 0.0, off: Vec2::X, turn: 1.0, seed: 0x6EA1, spread: 0.0, on: None, birds: 1, lost: 0, perch: [(at, -PI * 0.75); MOST], gone: false })
}
/// Crows on open ground and sparrows on roofs, away from the shore. Their own dice, so that the gulls keep their places.
fn inland(sim: &Sim, ridge: &[bool], coast: &impl Fn(Vec2, f32) -> bool, all: &mut Vec<Flock>) {
    let hf = &sim.world.terrain.hf; let phys = &sim.phys; let mut rng = Rng::new(0xC4_0375); let half = (hf.n - 1) as f32 * hf.spacing * 0.5; let mid = hf.origin + Vec2::splat(half);
    let mut roofs: Vec<(Vec3, f32)> = sim.world.objects.iter().filter(|o| ridge.get(o.mesh.0 as usize) == Some(&true) && !coast(o.pos.xz(), 60.0)).map(|o| (o.pos, yaw_of(o.rot))).collect(); for i in (1..roofs.len()).rev() { roofs.swap(i, rng.below(i + 1)) }
    let level = |p: Vec2, y: f32| [Vec2::X, Vec2::Y].iter().all(|d| (hf.height(p.x + d.x * 3.0, p.y + d.y * 3.0) - y).abs() < 0.6);
    let open: Vec<(Vec3, f32)> = (0..2500).filter_map(|_| { let p = mid + vec2(rng.range(-half, half), rng.range(-half, half)); let y = hf.height(p.x, p.y); ((2.0..48.0).contains(&y) && level(p, y) && !coast(p, 40.0)).then_some((vec3(p.x, y, p.y), 0.0)) }).collect();
    for (kind, spots, ground) in [(BirdKind::Crow, &open, true), (BirdKind::Sparrow, &roofs, false)] { let q = &KINDS[kind as usize]; let mut got = 0;
        for &(p, yaw) in spots { if got == q.most { break } if all.iter().any(|f| f.at.xz().distance(p.xz()) < if f.kind == kind { q.apart } else { 45.0 }) { continue }
            let want = 4 + rng.below(3); let mut perch = [(p, yaw); MOST]; let mut n = 0; for k in 0..want * 3 { if n == want { break } let at = if ground { p + yaw_dir(rng.range(0.0, TAU)) * rng.range(0.8, 5.0) } else { p + Quat::from_rotation_y(yaw) * Vec3::X * (k as f32 * 0.31 - want as f32 * 0.5 + rng.range(-0.08, 0.08)) };
                let Some(h) = phys.raycast(at + Vec3::Y * 6.0, Vec3::NEG_Y, 9.0, |_| false) else { continue }; let good = if ground { h.owner == Owner::Terrain } else { h.nrm.y > 0.3 && h.pos.y > p.y - 0.5 && matches!(h.owner, Owner::Object(o) if sim.world.objects.get(o as usize).is_some_and(|o| ridge.get(o.mesh.0 as usize) == Some(&true))) };
                if good && perch[..n].iter().all(|x| x.0.distance_squared(h.pos) > if ground { 0.4 } else { 0.03 }) { perch[n] = (h.pos, rng.range(-PI, PI)); n += 1 } }
            if n < 4 { continue } let at = perch[..n].iter().map(|p| p.0).sum::<Vec3>() / n as f32; let spread = perch[..n].iter().map(|p| p.0.distance(at)).fold(0.0, f32::max); got += 1;
            let on = if ground { None } else { phys.raycast(perch[0].0 + Vec3::Y, Vec3::NEG_Y, 2.0, |_| false).and_then(|h| match h.owner { Owner::Object(o) => Some(o), _ => None }) };
            all.push(Flock { kind, at, mood: Mood::Sit, t: 0.0, stay: 0.0, off: Vec2::X, turn: 1.0, seed: rng.below(1 << 30) as u32, spread, on, birds: n as u8, lost: 0, perch, gone: false }) } }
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
fn name_of(kind: usize, part: usize) -> String { format!("animals/{}_{}", KINDS[kind.min(2)].mesh, PARTS[part.min(5)]) }
/// The gull's shape in the colours of the other two. Crow: ink all over with a blue shine on the back; sparrow: brown back, cream belly.
fn dress(kind: usize, m: MeshData) -> MeshData { if kind == 0 { return m } m.map(|v| { let c = [v.col[0], v.col[1], v.col[2]]; let up = v.n().y > 0.2; let n = if kind == 1 { match c { BILL | FOOT | INK => [0x1B, 0x1D, 0x26], SLATE => [0x2B, 0x31, 0x44], _ if up => [0x2E, 0x33, 0x45], _ => [0x22, 0x25, 0x31] } } else { match c { BILL => [0x4A, 0x3A, 0x33], FOOT => [0xB0, 0x7A, 0x60], INK => [0x3E, 0x2C, 0x26], SLATE => [0x8A, 0x5E, 0x40], _ if up => [0x9A, 0x6A, 0x48], _ => [0xDD, 0xCB, 0xAC] } }; v.col[..3].copy_from_slice(&n) }) }
pub fn register(reg: &mut MeshRegistry) { crate::crabs::register(reg); crate::fish::register(reg); if reg.get(NAMES[0]).is_some() { return } let far = |m: &MeshData| m.simplified(0.35, 0.06);
    for (kind, q) in KINDS.iter().enumerate() { let k = Vec3::splat(1.18 * q.size); for (i, m) in [sitting(), body(), flip(arm()), arm(), flip(hand()), hand()].into_iter().enumerate() { let m = dress(kind, m).scaled(k); let f = far(&m); reg.add_lods(&name_of(kind, i), vec![(m, 22.0 * q.size.max(0.6)), (f, 190.0 * q.size)], vec![]); } } }
