//! Persistent, self-expiring emitters: re-submit every frame with `Fx::emitter`.
use crate::{sim::*, *};
use pal_core::math::{self, smoothstep};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug)]
pub enum Emitter {
    /// floor loot, `pos` = item position. Within 15 m its rarity stands over it as 1 to 5 stakes. Common gets a faint ring only; better rarities get taller, busier beams
    Pickup(Rarity), /// unopened salvage locker
    Chest, /// unopened supply crate: signal smoke, plus a tall locator beam
    Supply, /// courier downwash; `pos` = hull centre, value = rotor radius
    Rotor(f32), /// wing-tip ribbons; actor feet position, velocity, view yaw
    Glider { vel: Vec3, yaw: f32 }, /// while bandaging (false) / charging a shield (true); feet position
    Heal(bool), /// weak point marker for the harvesting player
    WeakPoint, Campfire, /// piece still under construction: centre, half extents, material
    Building { half: Vec3, res: Resource }, /// smoke from a lived-in house; `pos` = rim of the stack. Submit within about 260 m
    Chimney, /// dust turning in the light that falls through a window or a hole in a roof: `pos` = middle of the lit volume
    LightShaft { half: Vec3 },
}
#[derive(Clone, Copy)]
pub struct State { kind: Emitter, pos: Vec3, prev: Vec3, fade: f32, acc: f32, seen: bool, age: f32, /// weak point: the side it was picked from
    face: Vec3 }
impl State {
    pub fn new(kind: Emitter, pos: Vec3) -> State { State { kind, pos, prev: pos, fade: 0.0, acc: 0.0, seen: true, age: 0.0, face: Vec3::ZERO } }
    pub fn is_mark_in(&self, c: Vec3, h: Vec3) -> Option<Vec3> { let d = (self.pos - c).abs(); (matches!(self.kind, Emitter::WeakPoint) && d.cmple(h + Vec3::splat(0.4)).all()).then_some(self.pos) }
    pub fn touch(&mut self, kind: Emitter, pos: Vec3) { self.kind = kind; self.pos = pos; self.seen = true }
}
impl Fx {
    pub(crate) fn step_emitters(&mut self, dt: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let mut m = std::mem::take(&mut self.emitters);
        // stable order keeps the output deterministic (HashMap iteration is not)
        let mut keys: Vec<u64> = m.keys().copied().collect(); keys.sort_unstable();
        for k in keys { if let Some(s) = m.get_mut(&k) { s.age += dt; s.fade = if s.seen { (s.fade + dt * 4.0).min(1.0) } else { s.fade - dt * 3.0 }; s.seen = false; if s.fade <= 0.0 && dt > 0.0 && s.age > dt { m.remove(&k); continue } self.run(k, s, dt, ground); s.prev = s.pos } }
        self.emitters = m;
    }
    fn run(&mut self, key: u64, s: &mut State, dt: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let (p, f, d) = (s.pos, s.fade, self.dist(s.pos)); let t = self.time + (key % 97) as f32 * 0.37; let up = Vec3::Y;
        let mut tick = |rate: f32| { s.acc = (s.acc + rate * dt).min(6.0); let n = s.acc as usize; s.acc -= n as f32; n };
        match s.kind {
            Emitter::Pickup(r) => {
                if d > 75.0 { return } let q = r as usize; let [a, b, c] = r.color(); let col = hex((a as u32) << 16 | (b as u32) << 8 | c as u32, 1.0); let pulse = 0.88 + 0.12 * (t * 2.6).sin(); let calm = f * smoothstep(0.45, 0.9, s.age); let marks = calm * smoothstep(15.0, 13.0, d); let far = calm * (1.0 - smoothstep(50.0, 75.0, d)) * pulse * math::lerp(1.0, 0.62, marks); // a dropped item lights up only after the moment that dropped it
                let h = [0.0, 1.2, 1.8, 2.5, 3.4][q]; // from a few metres on the grass tips hide what lies at their foot: light and stakes rise above them
                let lift = smoothstep(3.0, 8.0, d); self.draw(p + up * (0.02 + 0.4 * lift), 1.0 + 0.45 * lift, spr::GLOW, col * 1.5, far * if q == 0 { 0.3 } else { 0.72 }, 0.45, Vec3::ZERO, 0.0);
                if q > 0 { // painted as much as it glows: light alone is lost before a bright lawn or sky
                    self.draw(p + up * (h * 0.5 - 0.25), (0.36 + 0.06 * q as f32).max(d * 0.026), spr::BEAM, col * (1.7 + 0.25 * q as f32), far * 0.92, 0.4, up * h, 0.0) }
                if q >= 3 { self.draw(p + up * (h * 0.44 - 0.2), 0.11, spr::BEAM, col.lerp(Vec3::ONE, 0.6) * 3.0, far * 0.7, 1.0, up * h * 0.9, 0.0) }
                // near by the rarity is counted, not guessed from a colour: 1 to 5 upright stakes over the item, all one height, tops cut alternately. The beam steps back for them
                if marks > 0.01 {
                    let w = (d * 0.0052).clamp(0.026, 0.075); let (cr, cu) = (self.cam.rot * Vec3::X, self.cam.rot * Vec3::Y); let c = hex([0xB4BEC0, 0x62C236, 0x3DAEEA, 0xAE5AE0, 0xF2A233][q], 1.0); let base = p + up * (0.74 + 0.35 * lift + 2.0 * w);
                    for i in 0..=q { let x = (i as f32 - q as f32 * 0.5) * 1.65 * w; self.draw(base + cr * x, 1.7 * w, if i % 2 == 0 { spr::MARK } else { spr::MARK_R }, c, marks, 0.0, cu * (4.0 * w), 0.0) }
                }
                if d < 32.0 { for _ in 0..tick([0.0, 1.5, 2.5, 5.0, 9.0][q]) { let o = self.rng.in_disc() * 0.32; let z = self.r(0.03, 0.08); let e = Spawn { pos: p + vec3(o.x, -0.05, o.y), vel: up * self.r(0.4, 0.9), size: (z, z * 0.4), life: 1.3, col: (col.lerp(Vec3::ONE, 0.25) * 4.0, col * 3.0), sprite: spr::SPARKLE, additive: 1.0, fade: (0.2, 0.5), soft: 0.0, swirl: 0.25, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&e) } }
            }
            Emitter::Chest => {
                if d > 90.0 { return } let g = hex(AMBER, 1.0); let pulse = 0.8 + 0.2 * (t * 2.1).sin(); let k = f * pulse * (1.0 - smoothstep(65.0, 90.0, d)); self.draw(p + up * 0.5, 1.7, spr::GLOW, g * 1.2, k * 0.42, 0.9, Vec3::ZERO, 0.0); let rt = self.cam.rot * Vec3::X; self.draw(p + up * 0.56 + (self.cam.pos - p).normalize_or(up) * 0.3, 0.2, spr::GLOW, g * 2.4, k * 0.7, 0.8, rt * 1.5, 0.0);
                if d < 30.0 { self.held.push(PointLight { pos: p + up * 0.6, radius: 2.6, color: g * 1.3 * k }); for _ in 0..tick(7.0) { let o = self.rng.in_disc() * 0.5; let z = self.r(0.03, 0.075); let e = Spawn { pos: p + vec3(o.x, 0.4, o.y), vel: up * self.r(0.35, 0.7), size: (z, z * 0.4), life: 2.4, col: (hex(0xFFDFA0, 5.0), hex(0xFF9A3A, 3.0)), sprite: if self.rng.chance(0.6) { spr::SPARKLE } else { spr::EMBER }, additive: 1.0, fade: (0.2, 0.5), soft: 0.0, swirl: 0.35, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&e) } }
            }
            Emitter::Supply => {
                if d > 700.0 { return } let h = 60.0; let (w, c, m) = (3.6 + d * 0.022, hex(CORAL_AIR, 0.95), p + up * 25.0);
                // the spark sprite has a hard solid core and a rim that leans to orange. Laid both ways it is a solid ribbon: only near-opaque coral stays coral in front of a blue sky, a soft halo turns pink
                for s in [h, -h] { self.draw(m, w, spr::SPARK, c, f, 0.0, up * s, 0.0) }
                for _ in 0..tick(if d < 160.0 { 9.0 } else { 3.5 }) { let o = self.sph() * 0.2; let a = hex(CORAL_AIR, 1.0); let l = self.r(3.0, 4.4); let v = up * self.r(1.8, 2.6) + o; let e = Spawn { drag: 0.55, accel: 0.35, wind: 1.0, swirl: 0.5, fade: (0.05, 0.35), prio: Prio::High, ..self.puff(p + up * 1.1 + o, v, (0.5, 3.4), l, (a, hex(0xFF9A70, 1.0)), 0.78) }; self.pool.add(&e) }
            }
            Emitter::Rotor(r) => {
                let g = ground(p.x, p.z).max(0.0); let h = p.y - g; if d > 260.0 { return } let k = f * (1.0 - smoothstep(r * 2.0, r * 6.0, h));
                if k > 0.02 { for _ in 0..tick(46.0 * k) { let a = self.r(0.0, TAU); let u = vec3(a.cos(), 0.0, a.sin()); let q = p + u * r * self.rng.clone().range(0.5, 1.1); let y = ground(q.x, q.z); let c = if y < 0.0 { Vec3::ONE } else { hex(0xC8BB95, 1.0) }; let v = (u + vec3(-u.z, 0.0, u.x) * 0.45) * self.r(6.0, 11.0) + up * 0.4; self.dust(vec3(q.x, y.max(0.0) + 0.3, q.z), v, (0.7, 2.8), 1.2, c, 0.42 * k); if y > 0.0 && self.rng.chance(0.4) { self.chip(spr::GRASS_BIT, vec3(q.x, y + 0.2, q.z), v * 0.7 + up * 2.5, 0.12, 1.2, hex(0x8FC24A, 1.0)) } } }
                // blurred tip vapour while airborne
                let v = (s.pos - s.prev) / dt.max(1e-3); if v.length() > 8.0 && d < 200.0 { for i in 0..2 { let side = if i == 0 { 1.0 } else { -1.0 }; let rt = v.normalize_or(-Vec3::Z).cross(up).normalize_or(Vec3::X); let c = Vec3::ONE; let len = (v.length() * dt * 1.6).max(0.3); let e = Spawn { pos: p + rt * side * r * 1.9 + up * 0.8, size: (0.12, 0.5), life: 0.9, col: (c, c), alpha: 0.16 * f, sprite: spr::GLOW, stretch: Stretch::Fixed(v.normalize_or(up) * len), lit: 1.0, fade: (0.05, 0.1), ..Default::default() }; self.pool.add(&e) } }
            }
            Emitter::Glider { vel, yaw } => {
                if d > 160.0 { return } let k = f * smoothstep(5.0, 15.0, vel.length()); let rt = math::yaw_right(yaw); for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() { self.lay(key.wrapping_mul(2) + i as u64, p + up * 2.55 + rt * side * 1.75, k) }
            }
            Emitter::Heal(sh) => { let c = if sh { hex(CYAN, 3.2) } else { hex(LEAF, 1.5) }; if d < 60.0 { for _ in 0..tick(11.0) { let a = self.r(0.0, TAU); let o = vec3(a.cos(), 0.0, a.sin()) * self.r(0.35, 0.55); let z = self.r(0.1, 0.2); let e = Spawn { pos: p + o + up * self.r(0.1, 0.8), vel: up * self.r(0.7, 1.4) + o.cross(up) * 0.8, size: (z, z * 0.5), life: 0.9, col: (c, c), sprite: if sh { *self.rng.pick(&[spr::SHIELD_SHARD_B, spr::SPARKLE]) } else { *self.rng.pick(&[spr::STAKE, spr::STAKE, spr::SPARKLE]) }, rot: if sh { 0.0 } else { self.r(-0.12, 0.12) }, additive: if sh { 0.9 } else { 0.15 }, fade: (0.15, 0.5), ..Default::default() }; self.pool.add(&e) } } }
            Emitter::WeakPoint => {
                if self.mark_off.is_some_and(|q| q.distance_squared(p) < 0.01) { return }
                let to = (self.cam.pos - p).normalize_or(up);
                if s.prev.distance_squared(p) > 0.01 || s.face == Vec3::ZERO { s.age = 0.0; let who = self.traces.iter().map(|t| t.feet).filter(|q| q.distance(p) < 4.5).min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))); let u = who.map_or(self.cam.pos, |q| q) - p; s.face = vec3(u.x, 0.0, u.z).normalize_or(to); }
                // Paint on the surface, from the side of the one who strikes; it stays there when the camera goes round. On top of it the same mark once more, facing the camera and unlit: the renderer
                // keeps decals off everything that moves, and a tree shakes for 0.18 s after every blow; and in the shade paint alone turns grey. From the side only the paint is left, so nothing hangs beside the trunk.
                let pop = 1.0 + 0.45 * (1.0 - (s.age * 7.0).min(1.0)).powi(2); let z = 0.46 * (d / 3.5).clamp(0.9, 1.25) * pop; let a = smoothstep(0.0, 0.4, f);
                self.decals.once.push(Decal { pos: p, nrm: s.face, size: z, rot: 0.1, sprite: spr::CHALK, color: Vec3::ONE.extend(a) });
                let at = p + to * 0.1; let front = smoothstep(0.55, 0.8, vec3(to.x, 0.0, to.z).normalize_or(s.face).dot(s.face)); if front > 0.0 { if let Some(q) = self.view.depth(at, z) { self.now.push((q, Particle { pos: at.to_array(), size: z, color: [0.95, 0.95, 0.95, a * front], stretch: [0.0; 3], rot: 0.1, sprite: spr::CHALK, additive: 0.0, lit: 0.0, soft: 0.0 })) } }
            }
            Emitter::Campfire => {
                if d > 110.0 { return } let k = 1.0 + 0.18 * (t * 11.0).sin() + 0.1 * (t * 23.0).sin(); self.held.push(PointLight { pos: p + up * 0.55, radius: 6.0, color: hex(0xFF9A4A, 3.2) * k * f }); self.draw(p + up * 0.45, 1.6, spr::GLOW, hex(0xFF8A3A, 1.2), 0.4 * f * k, 1.0, Vec3::ZERO, 0.0);
                for _ in 0..tick(if d < 45.0 { 24.0 } else { 10.0 }) { let o = self.rng.in_disc() * 0.17; let h = self.r(0.55, 0.95) * (1.0 - o.length() * 2.6); let e = Spawn { pos: p + vec3(o.x, 0.04, o.y), vel: up * 0.25, size: (0.5, 0.26), life: 0.42, col: (Vec3::splat(1.5), hex(0xFFA060, 1.3)), sprite: if self.rng.chance(0.5) { spr::FLAME_A } else { spr::FLAME_B }, additive: 0.3, fade: (0.15, 0.4), stretch: Stretch::Anchored(up * h, 0.55, 1.15), soft: 0.1, ..Default::default() }; self.pool.add(&e); if self.rng.chance(0.35) { self.spark(p + up * 0.4, vec3(o.x, 1.4, o.y), 0.022, 0.8, hex(0xFFA54A, 6.0), 1.0) } if self.rng.chance(0.16) { let c = hex(0xB9B4B4, 1.0); let q = Spawn { accel: 0.7, ..self.puff(p + up * 1.0, up * 0.9, (0.25, 1.2), 2.2, (c, c), 0.2) }; self.pool.add(&q) } }
            }
            Emitter::Building { half, res } => { if d < 45.0 { let bit = match res { Resource::Wood => spr::SPLINTER_A, Resource::Brick => spr::BRICK_CHIP_A, Resource::Metal => spr::METAL_SHARD_A }; for _ in 0..tick(6.0) { let o = vec3(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)) * half; let z = self.r(0.07, 0.15); let c = if self.rng.chance(0.4) { hex(AQUA, 1.8) } else { hex(CHALK, 1.5) }; let e = Spawn { pos: p + o, vel: up * 0.25, size: (z, z * 0.3), life: 0.4, col: (c, c), sprite: spr::SPARKLE, additive: 0.5, soft: 0.0, fade: (0.2, 0.4), prio: Prio::Ambient, ..Default::default() }; self.pool.add(&e); if self.rng.chance(0.3) { self.chip(bit, p + o, self.wind * 0.2, 0.07, 0.6, Vec3::ONE) } } } }
            Emitter::Chimney => {
                if d > 280.0 { return } let far = 1.0 - smoothstep(210.0, 280.0, d); let breath = 0.75 + 0.25 * (t * 0.6).sin();
                for _ in 0..tick(if d < 90.0 { 2.6 } else { 1.3 }) { let k = self.r(0.8, 1.2) * if d < 90.0 { 1.0 } else { 1.3 }; let o = self.rng.in_disc() * 0.1; let l = self.r(6.0, 8.5); let v = up * self.r(1.0, 1.5) + self.wind * 0.12; let e = Spawn { ease: 1.0, drag: 0.42, accel: 0.16, wind: 1.0, swirl: 0.28, fade: (0.1, 0.22), soft: 0.4, spin: self.r(-0.16, 0.16), prio: Prio::Ambient, ..self.puff(p + vec3(o.x, 0.1, o.y), v, (0.3 * k, 2.5 * k), l, (hex(0xD9D2C8, 1.0), hex(0xE9E8EA, 1.0)), 0.46 * far * breath * f) }; self.pool.add(&e) }
            }
            Emitter::LightShaft { half } => {
                if d > 28.0 { return } let k = f * (1.0 - smoothstep(18.0, 28.0, d)); let vol = (half.x * half.y * half.z * 8.0).abs().clamp(1.0, 40.0);
                for _ in 0..tick(2.2 * vol.sqrt()) { let o = vec3(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0)) * half; self.mote(p + o, k, 0.06) }
            }
        }
    }
}

/// A ribbon of thin air behind a wing tip: a line of points that age, drawn as one strip whose width and opacity change smoothly along it.
pub(crate) struct Ribbon { key: u64, head: Vec3, live: bool, idle: f32, pts: std::collections::VecDeque<(Vec3, f32, f32)> }
const RIBBON_SECS: f32 = 0.95; const RIBBON_STEP: f32 = 0.55;
impl Fx {
    fn lay(&mut self, key: u64, p: Vec3, k: f32) {
        let i = match self.ribbons.iter().position(|r| r.key == key) { Some(i) => i, None => { if self.ribbons.len() >= 48 { return } self.ribbons.push(Ribbon { key, head: p, live: true, idle: 0.0, pts: Default::default() }); self.ribbons.len() - 1 } }; let r = &mut self.ribbons[i];
        if r.head.distance(p) > 6.0 { r.pts.clear() } r.head = p; r.live = true; if r.pts.back().is_none_or(|b| b.0.distance(p) >= RIBBON_STEP) { r.pts.push_back((p, 0.0, k)); if r.pts.len() > 64 { r.pts.pop_front(); } }
    }
    pub(crate) fn step_ribbons(&mut self, dt: f32) {
        let mut rs = std::mem::take(&mut self.ribbons);
        rs.retain_mut(|r| {
            r.idle = if std::mem::take(&mut r.live) { 0.0 } else { r.idle + dt }; for q in &mut r.pts { q.1 += dt } while r.pts.front().is_some_and(|q| q.1 > RIBBON_SECS) { r.pts.pop_front(); } if r.pts.is_empty() && r.idle > 0.2 { return false }
            // newest first; the open end follows the wing tip itself while the glider flies
            let off = 1.0 - smoothstep(0.0, 0.3, r.idle); let mut a = if r.idle == 0.0 { Some((r.head, 0.0, r.pts.back().map_or(0.0, |q| q.2))) } else { None };
            for q in r.pts.iter().rev() { if let Some(b) = a { let v = q.0 - b.0; let l = v.length(); if l < 0.02 { a = Some(*q); continue } let t = (b.1 + q.1) * 0.5 / RIBBON_SECS; let m = (b.0 + q.0) * 0.5; let w = (0.035 + 0.1 * t).min(l * 0.9);
                // thins towards the camera, so it never smears across the lens. The renderer adds one width to the length, and a cell keeps 1/16 empty at its ends
                let near = smoothstep(2.5, 9.0, self.dist(m)); let al = 0.4 * b.2.min(q.2) * smoothstep(0.0, 0.1, t) * (1.0 - t).powf(1.4) * near * off; let len = (l * 1.075 - w).max(0.01); self.draw_soft(m, w, spr::VEIL, Vec3::ONE * 1.05, al, v / l * len) } a = Some(*q) }
            true
        });
        self.ribbons = rs;
    }
    pub(crate) fn draw_soft(&mut self, pos: Vec3, size: f32, sprite: u32, col: Vec3, a: f32, stretch: Vec3) { if a > 0.004 { if let Some(z) = self.view.depth(pos, stretch.length()) { self.now.push((z, Particle { pos: pos.to_array(), size, color: [col.x, col.y, col.z, a], stretch: stretch.to_array(), rot: 0.0, sprite, additive: 0.15, lit: 0.6, soft: 0.0 })) } } }
}
