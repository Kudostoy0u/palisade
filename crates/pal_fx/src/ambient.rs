//! Life around the camera: motes in the light, leaves, seeds, wind gusts over grass, midges, lamp-flies, snow, surf, birds, free-fall wind, and the Squall's wall.
use crate::{sim::*, *};
use pal_core::math::smoothstep;
use std::f32::consts::TAU;

#[derive(Clone, Copy)]
struct Flock { c: Vec3, r: f32, a: f32, w: f32, n: usize, seed: f32, alpha: f32 }
#[derive(Default)]
pub struct Ambience { acc: [f32; 16], /// wind front: a point on it, seconds left
    gust: (Vec3, f32), next_gust: f32, /// midge cloud: centre, seconds left
    swarm: (Vec3, f32), prev: Option<Vec3>, speed: Vec3, flocks: Vec<Flock>, next_flock: f32, bolt: f32, /// strobing lightning: position, direction up the wall, seconds left, sprite, height
    bolts: Vec<(Vec3, f32, u32, f32)>, feet: std::collections::HashMap<ActorId, (bool, Vec3, Vec3, f32)> }
impl Ambience {
    /// Alternates feet, derives the walking direction from the previous step, and tells whether this step sets off from standing.
    pub fn foot(&mut self, a: ActorId, p: Vec3, t: f32) -> (bool, Vec3, bool) { let f = self.feet.entry(a).or_insert((false, p, -Vec3::Z, -9.0)); let d = (p - f.1) * vec3(1.0, 0.0, 1.0); if d.length_squared() > 0.01 && d.length_squared() < 16.0 { f.2 = d.normalize() } let off = t - f.3 > 0.7; f.0 = !f.0; f.1 = p; f.3 = t; (f.0, f.2, off) }
    pub(crate) fn tick(&mut self, i: usize, n: f32) -> usize { self.acc[i] = (self.acc[i] + n).min(60.0); let k = self.acc[i] as usize; self.acc[i] -= k as f32; k }
}
/// The painted flocks circling 55 to 120 m away. Off: shots pass through them, and the birds of `pal_living` can be hit (qa/BASICS.md row 93). They may come back beyond 300 m, where nobody can shoot them.
pub(crate) const FLOCKS: bool = false;
impl Fx {
    /// Random point in a disc around a spot ahead of the camera, where things will actually be seen.
    pub(crate) fn around(&mut self, r: f32) -> Vec3 { let d = self.rng.in_disc() * r; let f = self.cam.fwd(); let c = self.cam.pos + vec3(f.x, 0.0, f.z) * r * 0.55; vec3(c.x + d.x, 0.0, c.z + d.y) }
    /// A speck of dust. It is bright only where it scatters sunlight towards the camera, so the air glitters when you look into the light.
    pub(crate) fn mote(&mut self, p: Vec3, k: f32, z1: f32) {
        let to = (p - self.cam.pos).normalize_or(SUN); let s = to.dot(SUN).max(0.0); let glint = 0.55 + 1.9 * s * s * s; let z = self.r(z1 * 0.4, z1); let l = self.r(3.0, 6.0); let c = hex(0xFFEFC4, 1.3 * glint);
        let e = Spawn { pos: p, vel: self.wind * 0.12 - Vec3::Y * 0.03, size: (z, z), life: l, col: (c, c), alpha: (0.55 + 0.35 * glint).min(1.0) * k, sprite: spr::GLOW_CORE, additive: 0.55, fade: (0.25, 0.7), swirl: 0.22, wind: 0.14, drag: 1.0, soft: 0.0, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&e)
    }
    /// Out under the sky, and on a free way for as long as it will drift.
    pub(crate) fn outdoors(&self, p: Vec3, v: Vec3, secs: f32, open: &dyn Fn(Vec3, Vec3) -> bool) -> bool { open(p, p + Vec3::Y * 25.0) && open(p, p + v * secs) }
    pub(crate) fn step_ambient(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32, open: &dyn Fn(Vec3, Vec3) -> bool, storm: Option<StormViz>, cut: bool) {
        let cam = self.cam.pos; let prev = self.amb.prev.unwrap_or(cam); let v = (cam - prev) / dt; self.amb.prev = Some(cam); let jump = cut || (cam - prev).length() > 20.0; self.amb.speed = if jump { Vec3::ZERO } else { self.amb.speed + (v - self.amb.speed) * (dt * 6.0).min(1.0) };
        let g0 = ground(cam.x, cam.z); let alt = cam.y - g0.max(0.0); let low = 1.0 - smoothstep(14.0, 38.0, alt); let sea = g0 < -1.0; let inside = storm.map_or(0.0, |s| if s.active { smoothstep(-2.0, 6.0, (vec2(cam.x, cam.z) - s.center).length() - s.radius) } else { 0.0 });
        let b = self.biome.unwrap_or_else(|| { let s = smoothstep(self.snow_line - 12.0, self.snow_line + 12.0, g0); Biome { forest: 0.5 * (1.0 - s), meadow: 0.6 * (1.0 - s), snow: s, autumn: 0.2 } }); let calm = low * (1.0 - inside * 0.8) * if sea { 0.0 } else { 1.0 };
        // the first frame after a cut pre-fills the air so nothing visibly starts up
        let warm = if jump || self.amb.acc[7] == 0.0 { 60.0 } else { 1.0 }; self.amb.acc[7] = 1.0; let dtw = dt * warm;
        for _ in 0..self.amb.tick(0, dtw * 15.0 * calm * b.meadow.max(b.forest * 0.5)) { let q = self.around(13.0); let y = ground(q.x, q.z); if y < 0.0 { continue } let h = self.r(0.3, 3.4); self.mote(vec3(q.x, y + h, q.z), 1.0, 0.07) }
        // under trees the light comes down through fixed gaps in the canopy (picked per 5 m cell), slanted like the sun: a faint shaft, and dust only inside it
        for _ in 0..self.amb.tick(8, dtw * 13.0 * calm * smoothstep(0.52, 0.85, b.forest)) { let q = self.around(17.0); let (i, j) = ((q.x / 5.0).floor(), (q.z / 5.0).floor()); let g = |k: u32| math::hash2(i as i32, j as i32, k); if g(601) > 0.36 { continue } let (x, z) = ((i + 0.25 + 0.5 * g(602)) * 5.0, (j + 0.25 + 0.5 * g(603)) * 5.0); let y = ground(x, z); if y < 0.0 { continue } let up = SUN / SUN.y; let foot = vec3(x, y, z);
            if self.rng.chance(0.13) { let c = hex(0xFFE9B8, 1.0); let s = Spawn { pos: foot + up * 3.4, size: (1.3, 1.5), life: 6.0, col: (c, c), alpha: 0.16, sprite: spr::BEAM, additive: 0.8, stretch: Stretch::Fixed(up * -7.4), fade: (0.4, 0.6), soft: 1.2, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
            let h = self.r(0.2, 6.0); let o = self.rng.in_disc() * 0.55; self.mote(foot + up * h + vec3(o.x, 0.0, o.y), 1.0, 0.06) }
        self.gusts(dt, ground, open, calm * b.meadow.max(b.forest * 0.35) * (1.0 - b.snow), b, jump); self.insects(dt, ground, calm * (1.0 - b.snow), b, jump);
        self.drifting(dtw, ground, open, calm, low, b);
        // surf: probe spots near the waterline, find which way the beach climbs, and let the froth run up it in sets
        if cam.y < 45.0 { let set = 0.35 + 0.65 * smoothstep(-0.3, 0.8, (self.time * 1.25).sin()); for _ in 0..self.amb.tick(4, dt * 48.0) {
            let mut q = self.around(34.0); let mut y = ground(q.x, q.z); if !(-3.0..1.2).contains(&y) || !self.rng.chance(set) { continue } let c = hex(0xF2F7EE, 1.12); let k = self.r(0.7, 1.3); let g = vec3(ground(q.x + 0.6, q.z) - y, 0.0, ground(q.x, q.z + 0.6) - y); let slope = g.length() / 0.6; let land = g.normalize_or(self.wind.normalize_or(Vec3::X));
            // slide the probe down or up the beach to the waterline
            if slope < 0.02 { continue } let want = self.r(-0.22, -0.03); let hop = (want - y) / slope; if hop.abs() > 12.0 { continue } q += land * hop; y = ground(q.x, q.z); if !(-0.8..0.0).contains(&y) { continue } let along = vec3(-land.z, 0.0, land.x); let near = self.dist(q) < 26.0;
            // the break itself (the renderer draws the foam sheets): overlapping flat lumps that merge into one low roll, and ragged tongues of spray where it trips
            let l = self.r(1.8, 3.6); let v = land * self.r(0.7, 1.3); let n = if near { 6 } else { 2 };
            for i in 0..n { let u = (i as f32 + 0.5 + self.r(-0.3, 0.3)) / n as f32 - 0.5; let z = self.r(0.2, 0.34) * (1.1 - 1.1 * u.abs()) * k; let len = l / n as f32 * self.r(1.5, 2.3); let bend = land * (0.25 - u * u) * 0.5; let life = self.r(1.3, 2.0); let s = Spawn { pos: vec3(q.x, 0.05, q.z) + along * u * l + bend, vel: v * self.r(0.9, 1.1), size: (z, z * 1.5), life, col: (c, c), alpha: 0.5, sprite: self.smoke_sprite(), lit: 1.0, drag: 0.7, fade: (0.25, 0.4), soft: 0.08, stretch: Stretch::Fixed(along * len), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) }
            if near && self.rng.chance(0.55) { for _ in 0..3 { let o = along * self.r(-0.7, 0.7) * k; let h = self.r(0.2, 0.42) * k; let s = Spawn { alpha: 0.26, accel: -1.8, fade: (0.15, 0.3), prio: Prio::Ambient, ..self.puff(vec3(q.x, 0.08, q.z) + o, Vec3::Y * 0.9 + self.wind * 0.4, (h, h * 1.9), 0.8, (c, c), 0.26) }; self.pool.add(&s) }
                for _ in 0..10 { let v = cone(&mut self.rng, Vec3::Y, 0.5) * self.r(1.4, 3.0) + self.wind * 0.6; let z = self.r(0.025, 0.055); let o = along * self.r(-0.6, 0.6); let s = Spawn { pos: vec3(q.x, 0.08, q.z) + o, vel: v, size: (z, z), life: 0.8, col: (c, c), sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -9.0, stretch: Stretch::Vel(0.03, z, z * 3.0), hit: Hit::Die, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) } }
        } }
        // free fall: hair-thin streaks of air rush past. Not under a wing, whose tips show the speed: there they hung in the empty sky like scratches
        let sp = self.amb.speed.length(); if alt > 25.0 && sp > 24.0 && !self.emitters.values().any(|e| e.is_wing_near(cam)) { let k = smoothstep(24.0, 50.0, sp); let dir = self.amb.speed / sp; for _ in 0..self.amb.tick(5, dt * (12.0 + 30.0 * k) * smoothstep(0.0, 0.1, k)) { let o = self.sph(); let o = (o - self.cam.fwd() * o.dot(self.cam.fwd())).normalize_or(Vec3::Y) * self.r(4.2, 8.5); let ahead = (self.cam.fwd() + dir * 0.35).normalize_or(dir); let q = cam + ahead * self.r(9.0, 20.0) + dir * sp * 0.12 + (o - ahead * o.dot(ahead)); let s = Spawn { pos: q, size: (0.03, 0.024), life: 0.26, col: (Vec3::ONE * 1.1, Vec3::ONE * 1.1), alpha: 0.1 + 0.24 * k, sprite: spr::VEIL, additive: 0.2, stretch: Stretch::Fixed(dir * (0.4 + sp * 0.045)), fade: (0.25, 0.5), soft: 0.0, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) } }
        if let Some(s) = storm { if s.active { self.squall(dt, s, inside, ground) } }
    }
    /// A wind front crosses the view at the speed of the renderer's grass wave (4.2 m/s): clippings and seeds lift off where the grass bows.
    fn gusts(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32, open: &dyn Fn(Vec3, Vec3) -> bool, k: f32, b: Biome, jump: bool) {
        if jump { self.amb.gust.1 = 0.0; self.amb.next_gust = 0.4 } self.amb.gust.1 -= dt; self.amb.next_gust -= dt; let dir = self.wind.normalize_or(WIND); let side = vec3(-dir.z, 0.0, dir.x);
        if self.amb.next_gust <= 0.0 && k > 0.1 { let f = self.cam.fwd(); let c = self.cam.pos + vec3(f.x, 0.0, f.z) * 13.0; self.amb.gust = (c - dir * 13.0, 6.2); self.amb.next_gust = self.r(8.5, 14.0) }
        if self.amb.gust.1 <= 0.0 { return } self.amb.gust.0 += dir * 4.2 * dt; let env = smoothstep(0.0, 0.8, self.amb.gust.1) * smoothstep(6.2, 5.4, self.amb.gust.1) * k; let g = self.amb.gust.0;
        for _ in 0..self.amb.tick(10, dt * 25.0 * env) {
            let u = self.r(-15.0, 15.0); let q = g + side * u + dir * (self.r(-1.6, 1.6) - u * u * 0.012); let y = ground(q.x, q.z); if y < -0.01 || self.mix_at(q, b).snow() > 0.3 { continue }
            if !self.outdoors(vec3(q.x, y + 0.3, q.z), dir * 3.6 + Vec3::Y * 0.4, 2.0, open) { continue } let (sp, z, c) = match self.rng.below(5) { 0 => (spr::SEED, 0.08, Vec3::ONE * 1.1), 1 => (spr::GRASS_BIT, 0.12, hex(0xC2B356, 1.0)), _ => (spr::GRASS_BIT, 0.13, hex(0x9CC34E, 1.05)) }; let v = dir * self.r(2.8, 5.0) + Vec3::Y * self.r(0.8, 2.0); let s = Spawn { pos: vec3(q.x, y + 0.3, q.z), vel: v, size: (z, z), life: self.rng.clone().range(1.2, 2.4), col: (c, c), sprite: sp, rot: self.r(0.0, TAU), spin: self.r(-7.0, 7.0), lit: 1.0, fade: (0.06, 0.75), drag: 0.9, wind: 2.2, accel: -1.0, swirl: 1.0, soft: 0.0, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s)
        }
    }
    /// Midges dance in one spot by day; lamp-flies drift and blink at dusk and, a few, in deep forest shade.
    fn insects(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32, k: f32, b: Biome, jump: bool) {
        let (c, left) = self.amb.swarm; let far = (c - self.cam.pos).length() > 26.0; self.amb.swarm.1 = if jump || far { 0.0 } else { left - dt };
        if self.amb.swarm.1 <= 0.0 && k > 0.2 { let q = self.around(9.0); let y = ground(q.x, q.z); if y > -0.01 { self.amb.swarm = (vec3(q.x, y + self.rng.clone().range(1.3, 2.1), q.z), self.rng.clone().range(14.0, 26.0)) } }
        let day = 1.0 - self.dusk; if self.amb.swarm.1 > 0.0 { let c = self.amb.swarm.0 + vec3((self.time * 0.7).sin(), (self.time * 1.1).sin() * 0.4, (self.time * 0.5).cos()) * 0.25; for _ in 0..self.amb.tick(11, dt * 9.0 * k * day * (b.meadow + b.forest).min(1.0)) { let o = self.sph() * vec3(0.4, 0.55, 0.4) * self.r(0.2, 1.0); let lit = self.rng.chance(0.3); let col = if lit { hex(0xFFF0C8, 1.6) } else { hex(0x3A3630, 0.8) }; let v = self.sph() * 0.8; let s = Spawn { pos: c + o, vel: v, size: (0.03, 0.03), life: 1.9, col: (col, col), sprite: spr::GLOW_CORE, drag: 2.0, swirl: 1.3, fade: (0.15, 0.8), soft: 0.0, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s) } }
        let dusk = self.dusk.max(0.35 * smoothstep(0.6, 0.9, b.forest)); for _ in 0..self.amb.tick(12, dt * 9.0 * k * dusk) { let q = self.around(15.0); let y = ground(q.x, q.z); if y < -0.01 { continue } let p = vec3(q.x, y + self.r(0.4, 2.2), q.z); let v = self.sph() * 0.35;
            // three blinks along one path: the body moves on while the lamp is off
            for i in 0..3 { let t = i as f32 * 1.15; let c = hex(0xD8F07A, 3.0); let s = Spawn { pos: p + v * t, vel: v, delay: t, size: (0.05, 0.075), life: 0.75, col: (c, c), sprite: spr::EMBER, additive: 0.8, drag: 0.3, swirl: 0.3, fade: (0.35, 0.5), soft: 0.0, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&s); let s = Spawn { size: (0.3, 0.45), col: (c * 0.35, c * 0.35), alpha: 0.5, sprite: spr::GLOW, ..s }; self.pool.add(&s) } }
    }
    fn squall(&mut self, dt: f32, s: StormViz, inside: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let cam = self.cam.pos; let c = vec2(cam.x, cam.z) - s.center; let r = c.length(); let edge = (r - s.radius).abs(); let ang = c.y.atan2(c.x); let sheet = hex(0x939AB0, 1.0);
        let at = |a: f32, r: f32| s.center + vec2(a.cos(), a.sin()) * r;
        if edge < 95.0 { let near = 1.0 - smoothstep(40.0, 95.0, edge); for _ in 0..self.amb.tick(6, dt * 85.0 * near) {
            let a = ang + self.r(-1.0, 1.0) * (55.0 / s.radius.max(20.0)).min(1.2); let q = at(a, s.radius + self.r(-1.5, 3.0)); let y = ground(q.x, q.y).max(0.0); let tan = vec3(-a.sin(), 0.0, a.cos()); let out = vec3(a.cos(), 0.0, a.sin()); let h = self.r(0.0, 1.0); let p = vec3(q.x, y + 0.3 + h * h * 11.0, q.y); let v = tan * self.r(7.0, 13.0) - out * self.r(0.0, 2.0) + Vec3::Y * self.r(0.0, 1.8);
            match self.rng.below(10) { 0..=3 => { let k = self.r(0.9, 1.6); let e = Spawn { drag: 0.2, sprite: spr::DUST, fade: (0.35, 0.45), stretch: Stretch::Vel(1.3, 9.0 * k, 17.0 * k), soft: 1.2, ..self.puff(p, v, (1.5 * k, 3.0 * k), 1.7, (sheet, sheet * 1.2), 0.42) }; self.pool.add(&e) } 4..=6 => { let c = hex(*self.rng.pick(&[0x7B8A4A, 0x8C6B42, 0x6B7A52]), 0.9); let z = self.r(0.12, 0.26); let white = self.mix_at(p, self.biome.unwrap_or(Biome { forest: 0.5, meadow: 0.5, snow: 0.0, autumn: 0.2 })).snow() > 0.5; let c = if white { Vec3::ONE } else { c }; let sp = if white { spr::SNOW_CLUMP } else { *self.rng.pick(&[spr::LEAF_A, spr::LEAF_B, spr::GRASS_BIT]) }; let e = Spawn { pos: p, vel: v * 1.2, size: (z, z), life: 1.8, col: (c, c), sprite: sp, rot: h * 6.0, spin: self.r(-12.0, 12.0), lit: 1.0, fade: (0.1, 0.8), swirl: 3.0, drag: 0.3, soft: 0.0, ..Default::default() }; self.pool.add(&e) } _ => { let e = Spawn { pos: p, vel: v * 1.5, size: (0.12, 0.06), life: 0.8, col: (hex(CORAL, 7.0), hex(0xC04A60, 4.0)), sprite: spr::SPARK, additive: 1.0, stretch: Stretch::Vel(0.07, 0.2, 1.6), fade: (0.1, 0.5), swirl: 3.0, drag: 0.3, soft: 0.0, ..Default::default() }; self.pool.add(&e) } }
        } }
        if inside > 0.05 { let dir = vec3(-ang.sin(), -0.24, ang.cos()); for _ in 0..self.amb.tick(5, dt * 95.0 * inside) { let o = self.sph() * vec3(11.0, 5.0, 11.0) + self.cam.fwd() * 7.0 - dir * 5.0; let spark = self.rng.chance(0.16); let z = if spark { 0.05 } else { 0.032 }; let e = Spawn { pos: cam + o, vel: dir * self.r(13.0, 21.0), size: (z, z), life: 0.65, col: if spark { (hex(CORAL, 6.0), hex(CORAL, 3.0)) } else { (hex(0xCDD5E6, 1.3), hex(0xCDD5E6, 1.3)) }, alpha: if spark { 0.9 } else { 0.55 }, sprite: if spark { spr::SPARK } else { spr::GLOW }, additive: if spark { 1.0 } else { 0.2 }, stretch: Stretch::Vel(0.05, 0.1, 1.1), fade: (0.15, 0.6), swirl: 1.5, soft: 0.0, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&e) } for _ in 0..self.amb.tick(7, dt * 5.0 * inside).min(2) { let o = self.sph() * vec3(14.0, 1.0, 14.0) + self.cam.fwd() * 9.0; let q = cam + o; let y = ground(q.x, q.z).max(0.0); let e = Spawn { drag: 0.3, sprite: spr::DUST, fade: (0.35, 0.45), stretch: Stretch::Vel(1.3, 7.0, 13.0), soft: 1.0, prio: Prio::Ambient, ..self.puff(vec3(q.x, y + 0.8, q.z), vec3(dir.x, 0.0, dir.z) * 8.0, (1.2, 2.6), 1.5, (sheet, sheet * 1.2), 0.3) }; self.pool.add(&e) } self.amb.acc[7] = self.amb.acc[7].max(0.01) }
        // lightning crawling along the wall
        self.amb.bolt -= dt; if self.amb.bolt <= 0.0 && edge < 420.0 { self.amb.bolt = self.r(0.3, 1.4); let span = (170.0 / s.radius.max(30.0)).min(1.3); let a = ang + self.r(-1.0, 1.0) * span; let q = at(a, s.radius + 1.0); let y = ground(q.x, q.y).max(0.0); let h = self.r(16.0, 34.0); let sp = if self.rng.chance(0.5) { spr::ARC_A } else { spr::ARC_B }; if self.amb.bolts.len() < 6 { self.amb.bolts.push((vec3(q.x, y + self.rng.clone().range(0.0, 14.0), q.y), 0.34, sp, h)) } }
        let mut bs = std::mem::take(&mut self.amb.bolts); bs.retain_mut(|(p, t, sp, h)| { let on = [1.0, 0.3, 0.95, 0.15, 0.7, 0.4, 0.2, 0.1][(((0.34 - *t) * 22.0) as usize).min(7)]; let m = *p + Vec3::Y * *h * 0.5; let jag = Vec3::Y * *h; self.draw(m, *h * 0.62, *sp, hex(0xFFD2C4, 7.0), on, 1.0, jag, 0.0); self.draw(m, *h * 1.5, spr::GLOW, hex(CORAL, 1.2), on * 0.45, 1.0, Vec3::ZERO, 0.0); self.held.push(PointLight { pos: *p + Vec3::Y * 4.0, radius: 38.0, color: hex(0xFF9A88, 7.0) * on }); *t -= dt; *t > 0.0 }); self.amb.bolts = bs;
    }
    pub(crate) fn draw_birds(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let cam = self.cam.pos; self.amb.next_flock -= dt;
        if self.amb.flocks.len() < 3 && self.amb.next_flock <= 0.0 { let a = if self.amb.flocks.is_empty() { let f = self.cam.fwd(); f.z.atan2(f.x) + self.r(-0.45, 0.45) } else { self.r(0.0, TAU) }; let d = self.r(55.0, 120.0); let (x, z) = (cam.x + a.cos() * d, cam.z + a.sin() * d); let y = ground(x, z).max(0.0) + self.r(16.0, 34.0); let w = 7.5 / 30.0 * if self.rng.chance(0.5) { 1.0 } else { -1.0 }; let f = Flock { c: vec3(x, y, z), r: self.r(22.0, 46.0), a, w, n: 5 + self.rng.below(6), seed: self.r(0.0, 50.0), alpha: 0.0 }; self.amb.flocks.push(f); self.amb.next_flock = 2.5 }
        let mut fl = std::mem::take(&mut self.amb.flocks); let (wind, time) = (self.wind, self.time);
        fl.retain_mut(|f| {
            f.a += f.w * dt; f.c += wind * dt * 0.4; let d = (f.c - cam).length(); f.alpha = (f.alpha + if d < 330.0 { dt } else { -dt } * 0.6).min(1.0); if f.alpha < 0.0 || (d > 420.0) { return false }
            for i in 0..f.n { let k = i as f32; let row = (i as f32 * 0.5).ceil(); let side = if i % 2 == 0 { 1.0 } else { -1.0 }; let a = f.a - f.w.signum() * row * 0.075 + (time * 0.31 + k).sin() * 0.02; let r = f.r + side * row * 1.9 + (time * 0.5 + k * 2.0).sin() * 0.7; let p = f.c + vec3(a.cos() * r, (time * 0.4 + k * 1.7).sin() * 0.9 + (a * 2.0).sin() * 3.0, a.sin() * r);
                // flap in bouts, glide in between; wing beats squash the quad so two sprites read as a full cycle
                let ph = time * 6.2 + k * 1.3 + f.seed; let bout = smoothstep(-0.2, 0.2, (time * 0.55 + k * 0.4 + f.seed).sin()); let fl = ph.sin() * bout + 0.35 * (1.0 - bout); let sp = if fl > 0.0 { spr::BIRD_UP } else { spr::BIRD_DOWN }; let up = vec3(0.0, 0.62 + 0.5 * fl.abs(), 0.0); let tan = vec3(-a.sin(), 0.0, a.cos()) * f.w.signum(); let right = self.cam.rot * Vec3::X; let foreshort = 0.55 + 0.45 * (1.0 - tan.dot(right).abs()); let far = f.alpha * (1.0 - smoothstep(260.0, 400.0, (p - cam).length()));
                self.draw(p, 4.2 * foreshort, sp, hex(0xFFF6EA, 0.8), far, 0.0, up * 2.7, 0.0) } true });
        self.amb.flocks = fl;
    }
}
