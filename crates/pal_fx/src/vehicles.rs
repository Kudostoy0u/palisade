//! Vehicles: dust, spray and tyre marks from the wheels, exhaust, engine smoke and fire, bow wave and wake of the skiff, and the one-shot events.
//! Lasting effects read a `VehicleSnapshot` per frame; a vehicle whose snapshots stop is forgotten.
use crate::{events::{ground_dust, hitting}, sim::*, *};
use pal_core::math::{saturate, smoothstep};
use std::f32::consts::TAU;

/// One vehicle between frames: emission debts, last positions, distance since the last tyre stamp, age of the current stage.
pub(crate) struct Car { s: VehicleSnapshot, seen: bool, fresh: bool, prev: [Vec3; 4], stamp: [f32; 4], acc: [f32; 16], engine: bool, stage: u8, stage_age: f32, /// where the boat was: place on the water, right-hand side, age, strength
    trail: std::collections::VecDeque<(Vec3, Vec3, f32, f32)> }
const MAX_CARS: usize = 32;
/// How much dust a rolling wheel raises, and how much a sliding one.
fn loose(s: Surface) -> (f32, f32) { use Surface::*; match s { Sand | Snow => (1.0, 1.2), Dirt => (0.9, 1.2), Grass | Foliage => (0.3, 0.9), Water => (0.0, 0.0), _ => (0.04, 0.8) } }
fn sound(s: &VehicleSnapshot) -> bool {
    ok(s.pos) && ok(s.vel) && ok(s.exhaust) && ok(s.bonnet) && s.rot.is_finite() && s.rot.length_squared() > 0.5 && [s.rpm, s.load, s.wade, s.plane, s.health, s.fuse.unwrap_or(1.0)].iter().all(|x| x.is_finite()) && s.wheels.iter().all(|w| ok(w.contact) && ok(w.nrm) && w.skid.is_finite() && w.load.is_finite())
}
pub(crate) fn sane(e: &VehicleEvent) -> bool {
    use VehicleEvent as V;
    match *e {
        V::Impact { pos, nrm, speed, .. } => ok(pos) && ok(nrm) && speed.is_finite(), V::Smash { pos, dir, speed, .. } | V::Ram { pos, dir, speed, .. } => ok(pos) && ok(dir) && speed.is_finite(), V::Land { pos, speed, air, .. } => ok(pos) && speed.is_finite() && air.is_finite(), V::Splash { pos, speed, .. } => ok(pos) && speed.is_finite(),
        V::Enter { pos, .. } | V::Exit { pos, .. } | V::EngineStart { pos, .. } | V::LiftOff { pos, .. } | V::GunSpin { pos, .. } | V::EngineStop { pos, .. } | V::EngineStall { pos, .. } | V::Shift { pos, .. } | V::Horn { pos, .. } | V::Condition { pos, .. } | V::FireWarning { pos, .. } | V::WreckBlast { pos, .. } | V::Recover { pos, .. } | V::Refuelled { pos, .. } => ok(pos), V::Gun { muzzle, to, .. } => ok(muzzle) && ok(to), V::SeatChange { .. } => true,
    }
}
impl Car {
    fn new(s: &VehicleSnapshot) -> Car { Car { s: *s, seen: true, fresh: true, prev: s.wheels.map(|w| w.contact), stamp: [0.0; 4], acc: [0.0; 16], engine: s.engine, stage: s.stage, stage_age: 0.0, trail: Default::default() } }
    fn tick(&mut self, i: usize, n: f32) -> usize { self.acc[i] = (self.acc[i] + n.max(0.0)).min(20.0); let k = self.acc[i] as usize; self.acc[i] -= k as f32; k }
}

impl Fx {
    /// Submit every vehicle once per frame, before `update`.
    pub fn vehicle(&mut self, s: &VehicleSnapshot) {
        if !sound(s) { return } if let Some(c) = self.cars.iter_mut().find(|c| c.s.id == s.id) { c.s = *s; c.seen = true } else if self.cars.len() < MAX_CARS { self.cars.push(Car::new(s)) }
    }
    pub(crate) fn step_vehicles(&mut self, dt: f32) {
        if self.cars.is_empty() { return } let mut cars = std::mem::take(&mut self.cars); cars.retain(|c| c.seen);
        // a convoy shares the budget of four
        let near = cars.iter().filter(|c| self.dist(c.s.pos) < 120.0).count().max(1) as f32; let share = (4.0 / near).min(1.0);
        for c in &mut cars {
            c.seen = false; let d = self.dist(c.s.pos); let behind = d > 14.0 && (c.s.pos - self.cam.pos).dot(self.view.fwd) < 0.0; let lod = share * (1.0 - smoothstep(60.0, 240.0, d) * 0.8) * if behind { 0.3 } else { 1.0 };
            if c.s.stage != c.stage { c.stage = c.s.stage; c.stage_age = 0.0 } c.stage_age += dt; let e = dt * lod;
            if d < 320.0 && dt > 0.0 { if c.s.kind == VehicleKind::Skiff { self.wake(c, e) } else if c.s.kind == VehicleKind::Plane && c.s.airborne { } else { self.wheels(c, dt, e, d) } if d < 70.0 { self.exhaust(c, e) } self.trouble(c, e, d) }
            c.prev = c.s.wheels.map(|w| w.contact); c.engine = c.s.engine; c.fresh = false;
        }
        self.cars = cars;
    }
    fn wheels(&mut self, c: &mut Car, dt: f32, e: f32, d: f32) {
        let s = c.s; let v = vec3(s.vel.x, 0.0, s.vel.z); let sp = v.length(); let dir = v.normalize_or(s.rot * -Vec3::Z); let truck = s.kind == VehicleKind::Truck; let big = if truck { 1.25 } else { 1.0 }; let right = s.rot * Vec3::X;
        for i in 0..4 {
            let w = s.wheels[i]; let from = c.prev[i]; let path = w.contact - from; let jump = c.fresh || path.length() > 4.0; if !w.grounded { c.stamp[i] = 0.0; continue } let sf = w.surface.unwrap_or(Surface::Dirt); let skid = saturate(w.skid); let side = if (w.contact - s.pos).dot(right) < 0.0 { -1.0 } else { 1.0 };
            let at = |t: f32| if jump { w.contact } else { from + path * t };
            if s.wade > 0.06 || sf == Surface::Water {
                // through water: a fan to each side, low and white
                let k = saturate(sp / 11.0); let col = hex(0xE4F3F4, 1.1); for _ in 0..c.tick(i, e * 75.0 * k) { let u = self.r(0.0, 1.0); let q = at(u) + Vec3::Y * (s.wade.clamp(0.0, 0.8) + 0.05); let vel = right * side * self.r(1.0, 4.0) * k + dir * sp * self.r(0.1, 0.45) + Vec3::Y * self.r(1.2, 4.2) * k; let z = self.r(0.04, 0.1); let p = Spawn { pos: q, vel, size: (z, z * 0.8), life: 0.7, col: (col, col), sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -11.0, stretch: Stretch::Vel(0.035, z, z * 4.0), hit: Hit::Die, ..Default::default() }; self.pool.add(&p) }
                for _ in 0..c.tick(4 + i, e * 12.0 * k) { let u = self.r(0.0, 1.0); let q = at(u) + Vec3::Y * (s.wade.clamp(0.0, 0.8) + 0.05); let v2 = right * side * 1.6 * k + dir * sp * 0.25 + Vec3::Y * 1.2 * k; let white = Vec3::splat(1.05); let p = Spawn { sprite: spr::DUST, accel: -2.6, stretch: Stretch::Fixed(dir * self.r(0.9, 1.8) + right * side * 0.5), ..self.puff(q, v2, (0.22, 0.85 * big), 0.65, (white, white), 0.36) }; self.pool.add(&p) }
                if sp > 0.6 && self.rng.chance((dt * 2.2).min(1.0)) { let q = vec3(w.contact.x, w.contact.y + s.wade.max(0.0), w.contact.z); self.ripple(q, (0.25, 1.2), 0.08, 0.4, 1.0) }
                c.stamp[i] = 0.0; continue
            }
            let (roll, slide) = loose(sf); let amount = roll * smoothstep(3.0, 20.0, sp) + slide * skid * saturate(sp / 5.0 + 0.3 * s.load.max(0.0)); let hard = roll < 0.1;
            if amount > 0.03 {
                // rubber smoke on hard ground, the ground itself everywhere else
                let col = if hard { hex(0xE2DFDB, 1.0) } else { ground_dust(sf) }; let rear = (w.contact - s.pos).dot(s.rot * -Vec3::Z) < 0.0; let k = if rear { 1.0 } else { 0.55 };
                for _ in 0..c.tick(i, e * 24.0 * amount.min(1.4) * k) { let u = self.r(0.0, 1.0); let vel = dir * sp * self.r(0.05, 0.2) + right * side * self.r(0.0, 0.8) + Vec3::Y * self.r(0.4, 1.3); let z = self.r(0.9, 1.7) * big * (0.65 + 0.4 * amount.min(1.2)); let life = self.r(0.8, 1.5); let p = Spawn { wind: 0.9, ..self.dust_of(at(u) + Vec3::Y * 0.12 - dir * 0.2, vel, (0.3 * big, z), life, col, (0.22 + 0.3 * amount).min(0.55)) }; self.pool.add(&p) }
                let h = hitting(sf); if !hard && !h.chips.is_empty() && d < 60.0 { for _ in 0..c.tick(8 + i, e * 11.0 * amount.min(1.3) * k) { let u = self.r(0.0, 1.0); let sp2 = *self.rng.pick(h.chips); let vel = -dir * self.r(1.0, 4.0) + right * self.r(-1.2, 1.2) + Vec3::Y * self.r(1.5, 4.0); let z = h.chip_size * self.r(0.6, 1.1); self.chip(sp2, at(u) + Vec3::Y * 0.08, vel, z, 0.8, h.chip_col) } }
            }
            // tyre marks: sliding anywhere, rolling only where the ground takes a print
            let (a, col) = match sf { Surface::Snow => (0.5, vec3(3.0, 3.7, 5.0)), Surface::Sand => (0.42, vec3(3.0, 2.3, 1.5)), Surface::Dirt => (0.45, vec3(1.7, 1.25, 0.9)), Surface::Grass => (0.55 * skid, vec3(1.5, 1.15, 0.75)), Surface::Water | Surface::Foliage => (0.0, Vec3::ONE), _ => (0.75 * smoothstep(0.2, 0.6, skid), Vec3::splat(0.7)) }; let a = a * (0.7 + 0.5 * skid).min(1.0) * w.load.clamp(0.4, 1.0);
            let size = if truck { 0.66 } else { 0.54 }; let gap = size * 0.92; if a < 0.05 || d > 75.0 || jump { c.stamp[i] = 0.0; continue }
            let len = path.length(); let step = path.normalize_or_zero(); let mut t = gap - c.stamp[i]; let rot = (-step.x).atan2(-step.z); while t <= len { self.decals.mark(from + step * t, w.nrm.normalize_or(Vec3::Y), size, rot, spr::TREAD, col.extend(a), if roll > 0.8 { 9.0 } else { 14.0 }); t += gap } c.stamp[i] = len - (t - gap);
        }
    }
    fn exhaust(&mut self, c: &mut Car, e: f32) {
        let s = c.s; let back = s.rot * Vec3::Z; let start = s.engine && !c.engine; if !s.engine { return } let work = s.load.max(0.0); let hot = work * s.rpm;
        // almost nothing at a steady speed, a short thicker burst when she pulls away; a damaged engine smokes darker and all the time, so it can be told from behind
        let sp = s.vel.length(); let pull = work * (1.0 - smoothstep(2.0, 11.0, sp)); let hurt = if s.stage >= 1 { 1.0 } else { 0.0 }; let burst = if start { 1.0 } else { pull };
        let grey = hex(0xA8A3A0, 1.0).lerp(hex(0x575154, 1.0), saturate(0.3 * hot + 0.6 * hurt)); let n = c.tick(12, e * (5.0 + 14.0 * pull + 16.0 * hurt)) + if start { 6 } else { 0 };
        for _ in 0..n { let t = self.rng.f() * e; let k = 0.7 + 0.7 * burst + 0.4 * hurt; let v = s.vel * 0.82 + back * self.r(0.5, 1.4) + Vec3::Y * self.r(0.15, 0.5) + self.sph() * 0.2; let l = self.r(0.22, 0.4) * (1.0 + 0.7 * burst + 0.7 * hurt); let a = 0.09 + 0.26 * burst + 0.34 * hurt; let z = self.r(0.2, 0.34) * k;
            let q = Spawn { drag: 1.6, fade: (0.12, 0.1), sprite: if self.rng.chance(0.6) { spr::WISP } else { self.smoke_sprite() }, stretch: Stretch::Fixed(back * (z * 1.4 + 0.02 * sp)), ..self.puff(s.exhaust - s.vel * t, v, (0.06, z), l, (grey, grey), a) }; self.pool.add(&q) }
    }
    /// Smoke, fire and the smouldering wreck. The fire grows as the fuse runs down, so the danger can be read from a distance.
    fn trouble(&mut self, c: &mut Car, e: f32, d: f32) {
        let s = c.s; if s.stage < 2 { return } let up = Vec3::Y; let p = s.bonnet; let burn = if s.stage == 3 { 1.0 - saturate(s.fuse.unwrap_or(4.0) / 6.0) } else { 0.0 };
        let (rate, col, end, size, life, a) = match s.stage { 2 => (7.0, hex(0xA9A5A6, 1.0), hex(0xC8C5C6, 1.0), 1.5, 1.7, 0.42), 3 => (11.0 + 7.0 * burn, hex(0x3E383B, 1.0), hex(0x767074, 1.0), 2.5, 2.2, 0.7), _ => (6.0 * (1.0 - 0.6 * smoothstep(4.0, 34.0, c.stage_age)), hex(0x4A4447, 1.0), hex(0x8E898C, 1.0), 2.4, 3.0, 0.5 * (1.0 - 0.6 * smoothstep(20.0, 40.0, c.stage_age))) };
        for _ in 0..c.tick(13, e * rate) { let o = self.sph() * 0.22; let v = up * self.r(1.2, 2.3) + s.vel * 0.3 + o; let l = life * self.r(0.8, 1.15); let q = Spawn { accel: 1.0, drag: 1.0, wind: 1.0, swirl: 0.5, fade: (0.1, 0.3), prio: Prio::High, ..self.puff(p + o + up * 0.15, v, (0.35, size), l, (col, end), a) }; self.pool.add(&q) }
        if s.stage == 3 || (s.stage == 4 && c.stage_age < 14.0) {
            let k = if s.stage == 3 { 0.8 + 0.7 * burn } else { 0.75 * (1.0 - c.stage_age / 14.0) };
            for _ in 0..c.tick(15, e * 20.0 * k) { let o = self.sph() * vec3(0.5, 0.12, 0.5) * k; let z = self.r(0.4, 0.7) * (0.55 + 0.5 * k); let sp = if self.rng.chance(0.5) { spr::FIRE_A } else { spr::FIRE_B }; let q = Spawn { pos: p + o + up * 0.05, vel: up * self.r(0.8, 1.7) + s.vel * 0.75, size: (z, z * 0.55), life: 0.42, col: (hex(0xFFDDA6, 2.1), hex(0xE4622C, 0.9)), sprite: sp, rot: self.r(0.0, TAU), spin: self.r(-2.0, 2.0), additive: 0.3, fade: (0.12, 0.45), soft: 0.25, prio: Prio::High, ..Default::default() }; self.pool.add(&q) }
            for _ in 0..c.tick(14, e * 24.0 * k) { let o = self.sph() * vec3(0.5, 0.1, 0.5) * k; let z = self.r(0.22, 0.62) * (0.6 + 0.6 * k); let l = self.r(0.22, 0.46); let sp = if self.rng.chance(0.5) { spr::FLAME_A } else { spr::FLAME_B }; let q = Spawn { pos: p + o + up * z * 0.55, vel: up * self.r(1.0, 2.0) + s.vel * 0.75, size: (z, z * 0.5), life: l, col: (hex(0xFFD9A0, 1.9), hex(0xFF7A38, 1.2)), sprite: sp, additive: 0.35, fade: (0.15, 0.5), stretch: Stretch::Fixed((up + o * 0.5) * z * self.r(1.4, 2.2)), soft: 0.2, prio: Prio::High, ..Default::default() }; self.pool.add(&q); if self.rng.chance(0.3) { let v = up * self.r(1.5, 3.5) + self.sph() * 0.8; let z = self.r(0.05, 0.11); let q = Spawn { pos: p + o, vel: v, size: (z, z * 0.3), life: 1.1, col: (hex(0xFFB055, 7.0), hex(0xE0451E, 3.0)), sprite: spr::EMBER, additive: 1.0, swirl: 1.5, drag: 0.8, accel: 0.8, wind: 0.8, soft: 0.0, ..Default::default() }; self.pool.add(&q) } }
            let fl = 1.0 + 0.2 * (self.time * 13.0 + s.id as f32).sin() + 0.12 * (self.time * 29.0).sin(); if d < 120.0 { self.held.push(PointLight { pos: p + up * 0.5, radius: 5.0 + 3.0 * k, color: hex(0xFF8F42, 4.0) * k * fl }) } self.draw(p + up * 0.3, 2.0 * k + 0.4, spr::GLOW, hex(0xFF8A3A, 1.1), 0.35 * fl * k.min(1.0), 0.9, Vec3::ZERO, 0.0);
        }
    }
    /// Skiff: 0 and 1 are the bow, 2 the stern, 3 the screw.
    fn wake(&mut self, c: &mut Car, e: f32) {
        let s = c.s; let v = vec3(s.vel.x, 0.0, s.vel.z); let sp = v.length(); let dir = v.normalize_or(s.rot * -Vec3::Z); let right = s.rot * Vec3::X; let pl = saturate(s.plane); let col = hex(0xEEF6F2, 1.12); let up = Vec3::Y; let k = smoothstep(1.0, 13.0, sp);
        let at = |c: &Car, i: usize, t: f32| { let w = c.s.wheels[i].contact; let p = w - c.prev[i]; if c.fresh || p.length() > 4.0 { w } else { c.prev[i] + p * t } };
        if k > 0.01 && !s.airborne {
            for i in 0..2 { if !s.wheels[i].grounded && pl < 0.3 { continue } let side = if i == 0 { -1.0 } else { 1.0 };
                // at the bow: a low lip of torn water and clear drops, nothing that stands higher than the lower half of the hull
                for _ in 0..c.tick(i, e * 30.0 * k) { let u = self.r(0.0, 1.0); let out = right * side * self.r(1.8, 3.6) * (0.4 + 0.6 * k) + dir * sp * 0.45 + up * self.r(0.4, 1.1); let z = self.r(0.07, 0.13); let l = self.r(0.22, 0.4); let q = Spawn { accel: -5.0, fade: (0.05, 0.3), sprite: spr::WISP, stretch: Stretch::Fixed(dir * self.r(0.3, 0.7) + right * side * 0.25), ..self.puff(at(c, i, u) + up * 0.05, out, (z, z * 2.2), l, (col, col), 0.5) }; self.pool.add(&q) }
                for _ in 0..c.tick(4 + i, e * 60.0 * k) { let u = self.r(0.0, 1.0); let vel = right * side * self.r(1.5, 5.0) * k + dir * sp * self.r(0.2, 0.6) + up * self.r(1.0, 3.2) * k; let z = self.r(0.03, 0.08); let q = Spawn { pos: at(c, i, u) + up * 0.1, vel, size: (z, z * 0.7), life: 0.75, col: (col, col), sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -10.0, stretch: Stretch::Vel(0.035, z, z * 4.0), hit: Hit::Die, ..Default::default() }; self.pool.add(&q) }
            }
        }
        self.boat_trail(c, e, k);
        // screw: boils at standstill, throws a tail when she planes
        let work = if s.engine { s.load.abs().max(0.25 * s.rpm) } else { 0.0 }; if work > 0.05 { for _ in 0..c.tick(3, e * 40.0 * work) { let u = self.r(0.0, 1.0); let back = -dir * if sp < 1.0 && s.gear < 0 { -1.6 } else { 1.6 }; let tail = pl * k; let q0 = at(c, 3, u); let o = right * self.r(-0.25, 0.25);
            if self.rng.chance(0.55) { let vel = back * self.r(0.4, 1.6) * work + dir * sp * 0.4 * tail + up * (0.8 + self.r(0.4, 2.0) * tail) + o * 2.0; let z = self.r(0.03, 0.07); let q = Spawn { pos: q0 + o + up * 0.08, vel, size: (z, z * 0.7), life: 0.6, col: (col, col), sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -10.0, stretch: Stretch::Vel(0.035, z, z * 4.0), hit: Hit::Die, ..Default::default() }; self.pool.add(&q) }
            else { let z = self.r(0.1, 0.2); let vel = back * work + dir * sp * 0.3 * tail + up * (0.3 + 0.9 * tail) + o; let q = Spawn { accel: -5.0, fade: (0.06, 0.3), ..self.puff(q0 + o + up * 0.04, vel, (z * 0.6, z * 2.0), 0.36, (col, col), 0.42) }; self.pool.add(&q) } } }
    }

    /// Foam that lies flat behind the boat: the two arms of the V, and between them the churned road of the screw, which is dense at the stern and opens into holes.
    fn boat_trail(&mut self, c: &mut Car, dt: f32, k: f32) {
        const SECS: f32 = 2.8; for q in &mut c.trail { q.2 += dt } while c.trail.front().is_some_and(|q| q.2 > SECS) { c.trail.pop_front(); }
        let s = c.s; let stern = (s.wheels[2].contact + s.wheels[3].contact) * 0.5; let y = s.wheels[0].contact.y.max(stern.y) + 0.02; let head = vec3(stern.x, y, stern.z); let r = s.rot * Vec3::X; let r = vec3(r.x, 0.0, r.z).normalize_or(Vec3::X);
        if c.trail.back().is_some_and(|q| q.0.distance(head) > 6.0) { c.trail.clear() }
        if k > 0.02 && !s.airborne && dt > 0.0 && c.trail.back().is_none_or(|q| q.0.distance(head) > 0.5) { c.trail.push_back((head, r, 0.0, k)); if c.trail.len() > 110 { c.trail.pop_front(); } }
        let cam = self.cam.pos; let near = |p: Vec3| smoothstep(2.0, 5.0, p.distance(cam)); let far = self.dist(s.pos) > 70.0;
        for m in [1.0f32, -1.0] { let mut a: Option<(Vec3, f32, f32)> = None;
            for q in c.trail.iter().rev() { let t = q.2 / SECS; let u = q.0.x * 1.3 + q.0.z * 1.7 + m * 5.1; let wob = (u * 1.9).sin() * 0.6 + (u * 4.3 + 1.0).sin() * 0.4; let clump = 0.5 + 0.5 * ((u * 1.6 + 0.7).sin() * 0.55 + (u * 3.9).sin() * 0.45);
                let out = m * (0.75 + 1.5 * q.2 * (1.0 - 0.18 * q.2)) + m * wob * (0.07 + 0.34 * t); let b = q.0 + q.1 * out; let hole = smoothstep(0.05 + 0.5 * t, 0.4 + 0.5 * t, clump); let g = hole * q.3;
                if let Some((p, pt, pg)) = a { if p.distance(b) < 3.0 { let (t, g) = ((t + pt) * 0.5, (g + pg) * 0.5); let fade = smoothstep(0.0, 0.03, t) * (1.0 - t).powf(1.4) * near(b); let w = (0.1 + 0.18 * t) * (0.6 + 0.8 * clump); self.crest(p, b, w, 0.6 * g * fade); let i = q.1 * m * -(0.16 + 0.35 * t); self.crest(p + i, b + i * (1.0 + 0.5 * wob), w * 0.6, 0.45 * g * (1.0 - clump * 0.7) * fade) } }
                a = Some((b, t, g)) } }
        // the road: patches of all lengths that lie across and along, each with its own end; what a patch is hangs on its place, so it stays the same patch until it is gone
        let h = |n: f32| (n.sin() * 43758.547).fract().abs(); let each = if far { 4 } else if self.dist(s.pos) > 28.0 { 8 } else { 15 };
        for q in &c.trail { let t = q.2 / SECS; let n = q.0.x * 12.9898 + q.0.z * 78.233; let ahead = q.1.cross(Vec3::Y);
            for j in 0..each { let n = n + j as f32 * 37.719; let (a, b, g, l, m) = (h(n), h(n + 1.7), h(n + 3.1), h(n + 4.9), h(n + 6.3)); let end = 0.3 + 0.7 * a; if t >= end { continue } let age = t / end;
                let side = (b * 2.0 - 1.0) * (0.5 + 0.75 * t); let turn = (g - 0.5) * 0.9; let dir = ahead * turn.cos() + q.1 * turn.sin(); let half = dir * (0.05 + 0.2 * l * l) * (1.0 + 0.6 * t); let m0 = q.0 + q.1 * side + ahead * (m - 0.5) * 0.7;
                let al = (0.22 + 0.4 * m) * q.3 * smoothstep(0.0, 0.05, age) * (1.0 - age).powf(0.8) * near(m0); self.crest(m0 - half, m0 + half, 0.07 + 0.13 * m + 0.08 * t, al) } }
    }

    pub(crate) fn vehicle_event(&mut self, e: &VehicleEvent) {
        use VehicleEvent as V; let up = Vec3::Y;
        match *e {
            V::Impact { pos, nrm, speed, surface, .. } => {
                let k = saturate((speed - 2.0) / 16.0); if k <= 0.0 || self.dist(pos) > 200.0 { return } let n = nrm.normalize_or(up); let h = hitting(surface); let soft = matches!(surface, Surface::Grass | Surface::Dirt | Surface::Sand | Surface::Snow | Surface::Foliage | Surface::Water);
                if !soft { for _ in 0..self.n(5.0 + 24.0 * k, pos) { let v = cone(&mut self.rng, n, 1.1) * self.r(2.0, 5.0 + 7.0 * k); self.spark(pos + n * 0.05, v, 0.04, 0.5, hex(0xFFC46A, 8.0), -12.0) } if k > 0.35 { self.flash(spr::STAR_B, pos + n * 0.15, (0.5 + 0.6 * k, 0.3), 0.06, hex(0xFFE2B0, 6.0), 0.9) } }
                for _ in 0..self.n(3.0 + 8.0 * k, pos) { let v = cone(&mut self.rng, n, 0.9) * self.r(1.0, 3.5); let z = 0.5 + 1.1 * k; self.dust(pos + n * 0.1, v, (0.2, z), 0.7, h.dust, 0.3 + 0.25 * k) } if !h.chips.is_empty() { for _ in 0..self.n(3.0 + 9.0 * k, pos) { let sp = *self.rng.pick(h.chips); let v = cone(&mut self.rng, n, 0.9) * self.r(1.5, 3.0 + 4.0 * k) + up * 1.2; self.chip(sp, pos + n * 0.08, v, h.torn() * 1.3, 1.0, h.chip_col) } }
                if k > 0.45 { for _ in 0..self.n(10.0 * k, pos) { let v = cone(&mut self.rng, n + up * 0.6, 0.8) * self.r(1.5, 5.0); let z = self.r(0.05, 0.12); self.chip(spr::GLASS_SHARD, pos + up * 0.5, v, z, 1.0, Vec3::ONE) } for _ in 0..self.n(3.0 * k, pos) { let v = cone(&mut self.rng, n + up, 0.8) * self.r(1.5, 4.0); self.chip(spr::METAL_SHARD_B, pos, v, 0.24, 1.5, hex(0xC9C6BE, 1.2)) } }
            }
            V::Smash { pos, dir, speed, surface, .. } => { let k = saturate(speed / 18.0); let h = hitting(surface); let d = dir.normalize_or(up); for _ in 0..self.n(4.0 + 7.0 * k, pos) { let v = (d + self.sph() * 0.6) * self.r(1.0, 5.0) * (0.4 + k) + up; let o = self.sph() * 0.5; self.dust(pos + o, v, (0.3, 1.5), 0.8, h.dust, 0.45) } if !h.chips.is_empty() { for _ in 0..self.n(5.0 + 9.0 * k, pos) { let sp = *self.rng.pick(h.chips); let v = (d + self.sph() * 0.5) * self.r(2.0, 5.0 + 7.0 * k) + up * 2.0; let o = self.sph() * 0.5; self.chip(sp, pos + o, v, h.torn() * 1.5, 1.2, h.chip_col) } } }
            V::Land { pos, speed, air, surface, .. } => { let hit = speed.max(air * 9.0); if hit < 1.5 { return } if surface == Surface::Water { return self.splash(pos, (0.8 + hit * 0.12).min(2.4)) } let c = ground_dust(surface); let k = saturate(hit / 14.0); for i in 0..self.n(8.0 + 20.0 * k, pos) { let a = i as f32 * 2.4; let d = vec3(a.cos(), 0.0, a.sin()); let v = d * self.r(0.6, 2.5 + 4.0 * k) + up * self.r(0.2, 1.4); let o = d * self.r(0.5, 1.8); let z = self.r(0.6, 1.0 + 1.2 * k); let l = self.r(0.6, 1.1); self.dust(pos + o + up * 0.1, v, (0.3, z), l, c, 0.3 + 0.25 * k) } let h = hitting(surface); if k > 0.35 && !h.chips.is_empty() { for _ in 0..self.n(12.0 * k, pos) { let sp = *self.rng.pick(h.chips); let o = self.sph() * vec3(1.2, 0.0, 1.2); let v = o * 1.2 + up * self.r(2.0, 4.5); self.chip(sp, pos + o + up * 0.1, v, h.chip_size * 1.2, 1.0, h.chip_col) } } }
            V::Splash { pos, speed, .. } => { let k = (0.9 + speed.abs() * 0.12).min(3.2); self.splash(pos, k); for i in 0..self.n(6.0 + 5.0 * k, pos) { let a = i as f32 * 2.4; let d = vec3(a.cos(), 0.0, a.sin()); let c = hex(0xE9F5F4, 1.1); let v = d * self.r(1.5, 2.6) * k.sqrt() + up * self.r(1.0, 2.6) * k.sqrt(); let q = Spawn { accel: -4.0, ..self.puff(pos + d * 0.5, v, (0.3 * k, 0.9 * k), 0.8, (c, c), 0.45) }; self.pool.add(&q) } }
            // a bump, not a wound: dust and a hard white blink
            V::Ram { pos, dir, speed, .. } => { let k = saturate(speed / 14.0); let d = dir.normalize_or(up); self.flash(spr::STAR_A, pos, (0.45 + 0.5 * k, 0.25), 0.07, hex(CHALK, 3.0), 0.9); for _ in 0..self.n(4.0 + 6.0 * k, pos) { let v = (d + self.sph() * 0.7) * self.r(1.0, 4.0) * (0.4 + k); self.dust(pos, v, (0.18, 0.7), 0.5, hex(0xD8CFB8, 1.0), 0.45) } }
            V::Condition { stage, pos, .. } => match stage {
                1 => for _ in 0..self.n(5.0, pos) { let v = self.sph() * 1.8 + up * 2.0; self.chip(spr::METAL_SHARD_A, pos, v, 0.13, 1.1, hex(0xC9C6BE, 1.2)) },
                2 => { let c = hex(0xDAD7D6, 1.0); for _ in 0..self.n(8.0, pos) { let v = up * self.r(1.5, 3.5) + self.sph() * 1.1; let q = self.puff(pos, v, (0.25, 1.3), 0.9, (c, c), 0.5); self.pool.add(&q) } }
                3 => { self.lights.add(pos + up * 0.4, 7.0, hex(0xFFA050, 8.0), 0.3); self.flash(spr::GLOW, pos + up * 0.3, (1.2, 2.4), 0.22, hex(0xFF9A4A, 2.4), 0.8); for _ in 0..self.n(9.0, pos) { let u = self.sph() * 0.5; let z = self.r(0.6, 1.1); let q = Spawn { pos: pos + u * 0.5, vel: up * self.r(1.5, 3.2) + u * 2.0, size: (z * 0.5, z), life: 0.45, col: (hex(0xFFE0B0, 2.4), hex(0xE8622E, 1.0)), sprite: if self.rng.chance(0.5) { spr::FIRE_A } else { spr::FIRE_B }, rot: self.r(0.0, TAU), additive: 0.3, ease: 2.0, fade: (0.0, 0.4), drag: 2.0, prio: Prio::High, ..Default::default() }; self.pool.add(&q) } }
                _ => {} },
            V::FireWarning { pos, .. } => { self.lights.add(pos + up * 0.6, 9.0, hex(AMBER, 9.0), 0.35); self.flash(spr::GLOW_CORE, pos + up * 0.4, (0.6, 1.5), 0.16, hex(AMBER, 3.0), 0.8); for _ in 0..self.n(14.0, pos) { let v = cone(&mut self.rng, up, 0.7) * self.r(3.0, 7.5); self.spark(pos, v, 0.05, 0.6, hex(0xFFB55A, 8.0), -9.0) } }
            V::WreckBlast { kind, pos, .. } => self.wreck(kind, pos),
            V::Recover { pos, .. } => for i in 0..self.n(12.0, pos) { let a = i as f32 * 2.4; let d = vec3(a.cos(), 0.0, a.sin()); let v = d * 2.0 + up * 0.5; self.dust(pos + d, v, (0.3, 1.2), 0.8, hex(0xC8BFA4, 1.0), 0.4) },
            // a few amber drips off the nozzle
            V::Refuelled { pos, .. } => for _ in 0..self.n(6.0, pos) { let v = self.sph() * 0.8 + up * 1.4; let q = Spawn { pos, vel: v, size: (0.05, 0.03), life: 0.6, col: (hex(AMBER, 1.6), hex(AMBER, 1.2)), sprite: spr::DROPLET, lit: 0.6, soft: 0.0, accel: -9.0, stretch: Stretch::Vel(0.03, 0.05, 0.16), hit: Hit::Die, ..Default::default() }; self.pool.add(&q) },
            V::EngineStall { pos, .. } => { let c = hex(0x7B7577, 1.0); for _ in 0..self.n(5.0, pos) { let v = up * self.r(0.8, 1.6) + self.sph() * 0.5; let q = self.puff(pos + up * 0.4, v, (0.2, 0.9), 0.9, (c, c), 0.4); self.pool.add(&q) } }
            // the guns of a plane: a star and a jet before the cone, a light, an empty case, a little smoke, and a thick slow tracer, so that a run is seen from the ground and from the pilot's camera
            V::Gun { muzzle, to, left, .. } => {
                let d = (to - muzzle).normalize_or(up); let far = self.dist(muzzle); let c = hex(0xFFB04A, 11.0);
                if far < 400.0 { self.flash(spr::STAR_A, muzzle + d * 0.10, (1.05, 0.55), 0.055, c, 0.95); self.flash(spr::GLOW_CORE, muzzle + d * 0.42, (0.62, 0.30), 0.05, hex(0xFFD08A, 8.0), 0.9); self.lights.add(muzzle + d * 0.4, 7.0, hex(0xFFA850, 9.0), 0.06) }
                if far < 40.0 { let side = d.cross(up).normalize_or(Vec3::X); self.casing(muzzle - d * 1.52 + up * 0.10, if left { side } else { -side }, 0.085, hex(0xE8B65A, 1.2)); let v = d * 2.0 + up * 0.5; let g = hex(0xDCD8D0, 1.0); let q = self.puff(muzzle + d * 0.2, v, (0.18, 0.7), 0.35, (g, g), 0.22); self.pool.add(&q) }
                let len = muzzle.distance(to); if len > 0.8 { let tail = 24.0f32; self.tracers.add(Tracer { from: muzzle, dir: d, len, head: (tail * 0.35).min(len), speed: 300.0f32.min((len + tail * 0.65) / 0.05), tail, width: 0.17, col: hex(0xFFC25E, 6.5) }) }
            }
            V::LiftOff { pos, speed, .. } => { let k = saturate(speed / 30.0); for i in 0..self.n(10.0 * k, pos) { let a = i as f32 * 2.4; let d = vec3(a.cos(), 0.0, a.sin()); let v = d * self.r(0.8, 2.6) + up * self.r(0.2, 0.8); self.dust(pos + d * 0.8, v, (0.3, 1.3), 0.9, hex(0xC8BFA4, 1.0), 0.35) } }
            V::Enter { .. } | V::Exit { .. } | V::SeatChange { .. } | V::GunSpin { .. } | V::EngineStart { .. } | V::EngineStop { .. } | V::Shift { .. } | V::Horn { .. } => {}
        }
    }
    /// What the fireball of `Explosion` does not show: panels, tyre strips and glass coming down, and a longer scorch.
    fn wreck(&mut self, kind: VehicleKind, p: Vec3) {
        let up = Vec3::Y; let boat = kind == VehicleKind::Skiff; let c = p + up * 0.7; let paints = [hex(0xEFE3C8, 1.0), hex(0xD9A441, 1.0), hex(0x7C4A66, 1.0), hex(0x2BB5AA, 1.0)]; let paint = paints[kind as usize % paints.len()] * 1.25;
        for i in 0..self.n(12.0, p).max(4) { let v = (self.sph() * 0.8 + up * 0.9) * self.r(4.0, 9.0); let z = self.r(0.45, 0.95); let l = self.r(1.8, 2.8); let sp = if boat && i % 2 == 0 { spr::PLANK } else { spr::SCRAP }; let col = if i % 3 == 0 { hex(0x4E4A4C, 1.0) } else { paint }; let q = Spawn { spin: self.r(-11.0, 11.0), accel: -15.0, drag: 0.35, prio: Prio::High, ..self.chip_of(sp, c, v, z, l, col) }; self.pool.add(&q); if i % 3 == 0 { for j in 0..5 { let t = 0.06 * j as f32; let a = hex(0x4A4448, 1.0); let q = Spawn { delay: t, ..self.puff(c + v * t - up * 7.5 * t * t, v * 0.12, (0.2, 0.8), 0.9, (a, a.lerp(Vec3::splat(0.6), 0.5)), 0.5) }; self.pool.add(&q) } } }
        if !boat { for _ in 0..self.n(7.0, p) { let v = (self.sph() + up * 0.8) * self.r(3.0, 7.0); let z = self.r(0.2, 0.42); let k = hex(0x2B2829, 1.0); let q = Spawn { hit: Hit::Bounce(0.55), ..self.chip_of(spr::FABRIC, p + up * 0.4, v, z, 2.2, k) }; self.pool.add(&q) } }
        for _ in 0..self.n(16.0, p) { let v = (self.sph() + up * 0.6) * self.r(3.0, 8.0); let z = self.r(0.06, 0.14); self.chip(spr::GLASS_SHARD, c, v, z, 1.3, Vec3::ONE) }
        if !boat { let r = self.r(0.0, TAU); self.decals.add(p, up, 4.6, r, spr::SCORCH, vec4(1.0, 1.0, 1.0, 0.85), 45.0) }
    }
}
