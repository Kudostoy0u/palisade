//! Fuel stops, burning ground, charge pools, hoses and cargo lines (`pal_core::sandbox`). Lasting things arrive as `Ambience` every frame.
use crate::{sim::*, *};
use pal_core::{math::{saturate, smoothstep}, sandbox::{Ambience, AmbienceKind, Food, SandboxEvent}};
use std::f32::consts::TAU;

pub(crate) struct Lasting { a: Ambience, seen: bool, age: f32, acc: [f32; 3] }
const MAX_LASTING: usize = 64;
impl Lasting { fn tick(&mut self, i: usize, n: f32) -> usize { self.acc[i] = (self.acc[i] + n.max(0.0)).min(10.0); let k = self.acc[i] as usize; self.acc[i] -= k as f32; k } }
pub(crate) fn sane(e: &SandboxEvent) -> bool {
    use SandboxEvent as S;
    match *e {
        S::FuelHit { pos, nrm, .. } => ok(pos) && ok(nrm), S::FuelBlast { pos, radius, .. } | S::CellBurst { pos, radius, .. } => ok(pos) && radius.is_finite(), S::LineRelease { pos, vel, .. } => ok(pos) && ok(vel),
        S::EatStart { pos, .. } | S::EatEnd { pos, .. } | S::EatStop { pos, .. } | S::FuelAlarm { pos, .. } | S::FireOut { pos } | S::RefuelStart { pos, .. } | S::RefuelStop { pos, .. } | S::PoolEnter { pos, .. } | S::PoolLeave { pos, .. } | S::PoolPulse { pos, .. } | S::PoolFull { pos, .. } | S::LineAttach { pos, .. } | S::LineBlocked { pos, .. } | S::LineSnap { pos, .. } => ok(pos),
    }
}
fn flame_pair(i: bool) -> u32 { if i { spr::FLAME_A } else { spr::FLAME_B } }

impl Fx {
    /// Everything of the sandbox that lasts, every frame before `update`. What is no longer in the list stops by itself.
    pub fn sandbox(&mut self, all: &[Ambience]) {
        for a in all { if !(ok(a.pos) && ok(a.dir) && a.size.is_finite() && a.k.is_finite()) { continue } let a = Ambience { size: a.size.clamp(0.0, 40.0), k: saturate(a.k), dir: a.dir.normalize_or(Vec3::Y), ..*a };
            if let Some(l) = self.lasting.iter_mut().find(|l| l.a.key == a.key && l.a.kind == a.kind) { l.a = a; l.seen = true } else if self.lasting.len() < MAX_LASTING { self.lasting.push(Lasting { a, seen: true, age: 0.0, acc: [0.0; 3] }) } }
    }
    pub(crate) fn step_sandbox(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let mut all = std::mem::take(&mut self.lasting); all.retain(|l| l.seen);
        for l in &mut all { l.seen = false; let d = self.dist(l.a.pos); match l.a.kind { AmbienceKind::Fire => self.burning(l, dt, d), AmbienceKind::FuelLeak => self.leak(l, dt, d, ground), AmbienceKind::FuelAlarm => self.alarm(l, dt, d), AmbienceKind::Hose => self.hose(l, d), AmbienceKind::Pool => self.pool_of_charge(l, dt, d), AmbienceKind::Trolley => self.trolley(l, dt, d) } l.age += dt }
        self.lasting = all;
    }
    /// Burning ground: the flames fill the circle that hurts and stop at its edge, tall in the middle and low at the rim. One light for the whole patch.
    fn burning(&mut self, l: &mut Lasting, dt: f32, d: f32) {
        let a = l.a; if d > 200.0 { return } let r = a.size.clamp(0.3, 8.0); let k = a.k * smoothstep(0.0, 0.25, l.age + dt); let up = Vec3::Y; let t = self.time + (a.key % 97) as f32 * 0.7; let beat = 1.0 + 0.14 * (t * 9.0).sin() + 0.09 * (t * 21.0).sin(); let lod = 1.0 - 0.6 * smoothstep(30.0, 140.0, d); let area = r * r;
        self.held.push(PointLight { pos: a.pos + up * 0.9, radius: 3.0 + r * 2.4, color: hex(0xFF8E3C, 4.2) * k * beat }); if let Some(z) = self.view.depth(a.pos + up * 0.6, r * 1.5) { let c = hex(0xFF7A30, 0.8); self.now.push((z, Particle { pos: (a.pos + up * 0.6).to_array(), size: r * 2.3, color: [c.x, c.y, c.z, 0.3 * k * beat], stretch: [0.0; 3], rot: 0.0, sprite: spr::GLOW, additive: 1.0, lit: 0.0, soft: 1.2 })) }
        // a carpet of low broad flames that touch each other, and taller tongues standing in it
        for _ in 0..l.tick(0, dt * (26.0 + 15.0 * area) * k * lod) { let tall = self.rng.chance(0.62);
            let u = self.r(0.0, 1.0).sqrt(); let g = self.r(0.0, TAU); let rim = smoothstep(0.35, 1.0, u); let h = (0.5 + 0.3 * r) * self.r(0.7, 1.15) * if tall { 1.25 - 0.7 * rim } else { 0.62 - 0.2 * rim } * (0.45 + 0.55 * k); let w = if tall { h * self.r(0.75, 1.05) } else { h * self.r(2.0, 3.0) }; let e = (r * u).min((r - w * 0.4).max(0.0)); let one = self.rng.chance(0.5); let sp = if tall { flame_pair(one) } else if one { spr::FIRE_A } else { spr::FIRE_B }; let life = self.r(0.36, 0.56);
            let s = Spawn { pos: a.pos + vec3(g.cos() * e, 0.0, g.sin() * e), vel: up * 0.3, size: (w, w * 0.55), life, col: if tall { (vec3(1.45, 1.25, 1.0), hex(0xFF8A48, 1.15)) } else { (vec3(1.5, 0.95, 0.6), hex(0xB83A1C, 0.9)) }, alpha: if tall { 1.0 } else { 0.42 }, sprite: sp, additive: 0.2, fade: (0.18, 0.4), soft: 0.12, stretch: Stretch::Anchored((up + self.wind * 0.12) * h, 0.5, 1.15), ..Default::default() }; self.pool.add(&s) }
        for _ in 0..l.tick(1, dt * (1.5 + 1.1 * r) * k * lod) { let o = self.rng.in_disc() * r * 0.5; let v = up * self.r(1.4, 2.2); let life = self.r(1.8, 2.8); let c = hex(0x4B4648, 1.0); let z = 0.4 + 0.22 * r; let s = Spawn { accel: 0.7, drag: 0.5, wind: 1.0, swirl: 0.4, fade: (0.2, 0.3), ..self.puff(a.pos + vec3(o.x, 0.7 + 0.25 * r, o.y), v, (z, z * 3.0), life, (c, c.lerp(Vec3::splat(0.5), 0.5)), 0.42) }; self.pool.add(&s) }
        if d < 60.0 { for _ in 0..l.tick(2, dt * 5.0 * r * k) { let o = self.rng.in_disc() * r * 0.7; let v = vec3(o.x * 0.2, self.r(1.5, 3.4), o.y * 0.2) + self.wind * 0.5; let life = self.r(0.6, 1.3); self.spark(a.pos + vec3(o.x, 0.3, o.y), v, 0.026, life, hex(0xFFA54A, 6.0), 0.8) } }
    }
    /// A thin jet that sags to the ground, weaker as the tank empties, with a stain that grows where it lands.
    fn leak(&mut self, l: &mut Lasting, dt: f32, d: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let a = l.a; if d > 110.0 || a.k < 0.02 { return } let v = a.dir * (a.size.max(0.3) * (0.4 + 0.6 * a.k) / 0.5) + Vec3::Y * 0.4; let c = hex(0xF0C470, 1.25); let at = |t: f32| a.pos + v * t - Vec3::Y * 4.9 * t * t; let floor = |p: Vec3| ground(p.x, p.z).max(a.pos.y - 3.0); let mut p = a.pos; let mut end = p; let wob = 1.0 + 0.12 * (self.time * 37.0).sin();
        for i in 1..=12 { let q = at(i as f32 * 0.055); let m = (p + q) * 0.5; let s = q - p; let n = s.length(); if n > 1e-3 { let w = (0.034 + 0.004 * i as f32) * wob; self.draw(m, w, spr::VEIL, c, 0.9 - 0.045 * i as f32, 0.1, s * 1.07, 0.0) } end = q; if q.y <= floor(q) { end.y = floor(q); break } p = q }
        if d > 45.0 { return }
        for _ in 0..l.tick(0, dt * 26.0 * (0.4 + 0.6 * a.k)) { let o = self.sph() * vec3(1.0, 0.4, 1.0); let z = self.r(0.014, 0.034); let s = Spawn { pos: end + Vec3::Y * 0.03, vel: o + Vec3::Y * self.r(0.7, 1.7), size: (z, z * 0.7), life: 0.5, col: (c, c), alpha: 0.9, sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -10.0, stretch: Stretch::Vel(0.03, z, z * 3.0), hit: Hit::Die, floor: end.y, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
        for _ in 0..l.tick(1, dt * 0.8) { let o = self.rng.in_disc() * 0.25; let rot = self.r(0.0, TAU); let z = self.r(0.9, 1.5); self.decals.add(end + vec3(o.x, 0.0, o.y), Vec3::Y, z, rot, spr::GLOW, vec4(0.07, 0.055, 0.04, 0.45), 9.0) }
    }
    /// About to blow: hot air climbs off the tank, steam whistles out of the seams and the light beats faster and faster.
    fn alarm(&mut self, l: &mut Lasting, dt: f32, d: f32) {
        let a = l.a; if d > 160.0 { return } let k = a.k; let up = Vec3::Y; let z = a.size.clamp(0.4, 1.6); let beat = (l.age * (5.0 + 20.0 * k)).sin() * 0.5 + 0.5; let m = a.pos + up * 0.5;
        self.held.push(PointLight { pos: m + up * 0.6, radius: 4.5, color: hex(0xFF5A30, 1.0 + 4.5 * k) * beat });
        for _ in 0..l.tick(0, dt * (5.0 + 14.0 * k)) { let o = self.rng.in_disc() * 0.4 * z; let h = self.r(0.7, 1.4); let v = up * self.r(1.0, 2.0); let s = Spawn { pos: m + vec3(o.x, 0.3, o.y), vel: v, size: (0.3, 0.7), life: 0.8, col: (hex(0xFFE2C0, 1.2), hex(0xFFD8C0, 1.1)), alpha: 0.1 + 0.12 * k, sprite: spr::WISP, additive: 0.5, swirl: 0.9, fade: (0.3, 0.4), stretch: Stretch::Fixed(up * h), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
        for _ in 0..l.tick(1, dt * 26.0 * k * k) { let g = self.r(0.0, TAU); let u = vec3(g.cos(), 0.35, g.sin()); let h = self.r(-0.2, 0.7); let v = u * self.r(2.5, 5.0); let c = Vec3::ONE; let s = Spawn { drag: 5.0, sprite: spr::DUST, ease: 3.0, stretch: Stretch::Anchored(u.normalize_or(up) * 1.1, 0.3, 1.0), ..self.puff(m + u * 0.35 * z + up * h, v * 0.3, (0.05, 0.34), 0.34, (c, c), 0.5) }; self.pool.add(&s) }
        for _ in 0..l.tick(2, dt * 14.0 * k * k) { let v = (self.sph() + up) * self.r(1.0, 3.5); self.spark(m + up * 0.3, v, 0.024, 0.45, hex(0xFFB45C, 7.0), -9.0) }
    }
    fn hose(&mut self, l: &mut Lasting, d: f32) {
        let a = l.a; if d > 90.0 || a.size < 0.05 { return } let n = 10; let b = a.pos + a.dir * a.size; let sag = (0.12 + 0.12 * a.size).min(0.8); let at = |i: usize| { let t = i as f32 / n as f32; a.pos.lerp(b, t) - Vec3::Y * sag * 4.0 * t * (1.0 - t) }; let c = hex(0x2C2A31, 1.0);
        for i in 0..n { let (p, q) = (at(i), at(i + 1)); if let Some(z) = self.view.depth((p + q) * 0.5, 0.5) { self.now.push((z, Particle { pos: ((p + q) * 0.5).to_array(), size: 0.1, color: [c.x, c.y, c.z, 0.96], stretch: ((q - p) * 1.1).to_array(), rot: 0.0, sprite: spr::VEIL, additive: 0.0, lit: 1.0, soft: 0.0 })) } }
    }
    fn pool_of_charge(&mut self, l: &mut Lasting, dt: f32, d: f32) {
        let a = l.a; if d > 120.0 { return } let r = a.size.clamp(0.4, 12.0); let c = hex(AQUA, 1.0); let near = 1.0 - smoothstep(80.0, 120.0, d); let beat = 0.85 + 0.15 * (self.time * 1.7 + a.key as f32).sin(); let up = Vec3::Y;
        self.held.push(PointLight { pos: a.pos + up * 0.5, radius: r + 2.5, color: c * (1.2 + 1.6 * a.k) * beat * near }); if d > 55.0 { return }
        // bubbles swell, burst and leave a small ring; motes of charge drift up from there
        for _ in 0..l.tick(0, dt * (0.9 + 0.5 * r) * (1.0 + 1.5 * a.k)) { let o = self.rng.in_disc() * r * 0.82; let p = a.pos + vec3(o.x, 0.0, o.y); let z = self.r(0.05, 0.12); let s = Spawn { pos: p + up * 0.02, size: (z * 0.3, z), life: 0.55, col: (c * 1.3, c * 1.6), alpha: 0.7, sprite: spr::DROPLET, lit: 0.4, soft: 0.0, ease: 2.0, fade: (0.2, 0.9), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s); self.ripple_in(p, 0.55, (z * 0.5, z * 4.0), 0.03, 0.4, 0.8) }
        for _ in 0..l.tick(1, dt * (1.5 + r) * (0.6 + 1.8 * a.k)) { let o = self.rng.in_disc() * r * 0.85; let z = self.r(0.03, 0.07); let v = up * self.r(0.25, 0.6); let s = Spawn { pos: a.pos + vec3(o.x, 0.05, o.y), vel: v, size: (z, z * 0.3), life: 1.9, col: (c * 4.0, hex(CYAN, 2.5)), sprite: spr::SPARKLE, additive: 1.0, soft: 0.0, swirl: 0.3, fade: (0.2, 0.5), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
    }
    fn trolley(&mut self, l: &mut Lasting, dt: f32, d: f32) { let a = l.a; if d > 70.0 { return } for _ in 0..l.tick(0, dt * 12.0 * a.k * a.k) { let v = -a.dir * self.r(1.0, 4.0) + self.sph() * 0.9; self.spark(a.pos, v, 0.02, 0.28, hex(0xFFC46A, 6.0), -8.0) } }

    pub(crate) fn sandbox_event(&mut self, e: &SandboxEvent) {
        use SandboxEvent as S; let up = Vec3::Y;
        match *e {
            S::FuelHit { pos, nrm, .. } => { let n = nrm.normalize_or(up); let c = hex(0xF0C470, 1.25); for _ in 0..self.n(12.0, pos) { let v = cone(&mut self.rng, n, 0.45) * self.r(2.0, 6.0); let z = self.r(0.02, 0.05); let s = Spawn { pos: pos + n * 0.03, vel: v, size: (z, z * 0.6), life: 0.6, col: (c, c), sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -10.0, stretch: Stretch::Vel(0.03, z, z * 4.0), hit: Hit::Die, ..Default::default() }; self.pool.add(&s) } }
            // the explosion itself is `GameEvent::Explosion`; this is the fuel it throws about
            S::FuelBlast { pos, radius, drum, .. } => { let r = radius.clamp(1.0, 12.0); for i in 0..self.n(if drum { 10.0 } else { 18.0 }, pos).max(4) { let g = i as f32 * 2.4 + self.r(-0.3, 0.3); let v = vec3(g.cos(), 0.0, g.sin()) * r * self.r(0.5, 1.25) + up * self.r(4.0, 9.5); let z = self.r(0.3, 0.62); let life = self.r(0.8, 1.3); let sp = flame_pair(i % 2 == 0);
                let s = Spawn { pos: pos + up * 0.8, vel: v, delay: 0.03, size: (z, z * 0.4), life, col: (hex(0xFFE2B0, 2.6), hex(0xFF7A34, 1.3)), sprite: sp, additive: 0.35, soft: 0.05, accel: -13.0, drag: 0.35, stretch: Stretch::Vel(-0.09, z, z * 2.8), hit: Hit::Bounce(0.12), fade: (0.0, 0.6), prio: Prio::High, ..Default::default() }; self.pool.add(&s) } }
            S::FireOut { pos } => { for _ in 0..self.n(7.0, pos) { let o = self.rng.in_disc() * 1.2; let v = up * self.r(0.5, 1.3); let life = self.r(1.4, 2.4); let c = hex(0xA8A3A2, 1.0); let s = Spawn { accel: 0.4, wind: 1.0, fade: (0.15, 0.3), ..self.puff(pos + vec3(o.x, 0.15, o.y), v, (0.3, 1.4), life, (c, c), 0.36) }; self.pool.add(&s) } }
            S::EatEnd { food, pos, .. } => { if self.dist(pos) > 30.0 { return } let c = match food { Food::Apple => hex(0xF2E3AE, 1.0), Food::Saltberry => hex(0x7A5AA8, 1.0), Food::Tincap => hex(0xE6D8C2, 1.0), Food::Cabbage => hex(0xA8CC6A, 1.0) }; for _ in 0..self.n(6.0, pos) { let v = self.sph() * 0.5 + up * 0.5; let z = self.r(0.015, 0.035); self.chip(spr::STONE_CHIP, pos + up * 1.52, v, z, 0.7, c) } }
            S::PoolEnter { pos, .. } => self.splash(pos, 0.45), S::PoolLeave { pos, .. } => self.ripple(pos, (0.2, 1.1), 0.06, 0.4, 1.0),
            S::PoolPulse { pos, .. } => { self.ripple(pos, (0.25, 1.4), 0.07, 0.5, 0.9); self.motes(pos, 7.0, 0.45) }
            S::PoolFull { pos, .. } => { self.motes(pos, 16.0, 0.55); self.lights.add(pos + up, 3.5, hex(AQUA, 2.6), 0.35) }
            S::CellBurst { pos, radius, .. } => { let r = radius.clamp(0.5, 12.0); self.flash(spr::SHIELD_WEB, pos + up * 0.4, (0.5, 1.5), 0.2, hex(AQUA, 2.4), 0.8); self.lights.add(pos + up * 0.5, r + 2.0, hex(AQUA, 5.0), 0.35); self.ripple(pos + up * 0.03, (0.3, r), 0.13, 0.55, 0.55);
                for _ in 0..self.n(16.0, pos) { let v = (self.sph() + up * 0.7) * self.r(2.0, 5.5); let z = self.r(0.05, 0.13); self.shard(pos + up * 0.4, v, z, 0.6, 2.4) } for _ in 0..self.n(18.0, pos) { let v = cone(&mut self.rng, up, 0.8) * self.r(2.0, 5.0); let z = self.r(0.03, 0.07); let c = hex(AQUA, 1.2); let s = Spawn { pos: pos + up * 0.3, vel: v, size: (z, z * 0.6), life: 0.8, col: (c, c), sprite: spr::DROPLET, lit: 0.6, soft: 0.0, accel: -11.0, stretch: Stretch::Vel(0.03, z, z * 3.4), hit: Hit::Die, floor: pos.y, ..Default::default() }; self.pool.add(&s) } }
            S::LineAttach { pos, .. } => self.grind(pos, 5.0), S::LineBlocked { pos, .. } => self.grind(pos, 10.0), S::LineSnap { pos, .. } => self.grind(pos, 18.0),
            S::EatStart { .. } | S::EatStop { .. } | S::FuelAlarm { .. } | S::RefuelStart { .. } | S::RefuelStop { .. } | S::LineRelease { .. } => {}
        }
    }
    fn motes(&mut self, p: Vec3, n: f32, r: f32) { for i in 0..self.n(n, p) { let g = i as f32 * 2.4; let h = self.r(0.1, 1.2); let z = self.r(0.05, 0.11); let v = Vec3::Y * self.r(0.9, 1.9); let s = Spawn { pos: p + vec3(g.cos() * r, h, g.sin() * r), vel: v, size: (z, z * 0.3), life: 0.7, col: (hex(AQUA, 4.0), hex(CYAN, 2.6)), sprite: spr::SPARKLE, additive: 1.0, soft: 0.0, fade: (0.15, 0.5), ..Default::default() }; self.pool.add(&s) } }
    fn grind(&mut self, p: Vec3, n: f32) { for _ in 0..self.n(n, p) { let v = (self.sph() + Vec3::Y * 0.3) * self.r(1.5, 5.0); self.spark(p, v, 0.024, 0.35, hex(0xFFC46A, 7.0), -10.0) } }
}
