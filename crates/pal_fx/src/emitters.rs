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
    LightShaft { half: Vec3 }, /// weak point on something narrow: how far the surface reaches to the left and to the right of `pos` as the camera sees it, in metres. The mark stays inside
    WeakPointOn { left: f32, right: f32 }, /// knocked down, not out; feet. `left`: strength, 1 to 0. `done`: how far a mate has helped him up, None = nobody there
    Downed { left: f32, done: Option<f32> }, /// the fire on top of a tower, five metres tall; `pos` = middle of its bed. Submit from any distance
    Beacon,
}
#[derive(Clone, Copy)]
pub struct State { kind: Emitter, pos: Vec3, prev: Vec3, fade: f32, acc: f32, seen: bool, age: f32, /// weak point: the side it was picked from
    face: Vec3, /// glider: heading of the last picture, and how fast it turns to the right in rad/s
    head: Vec3, turn: f32, /// glider: pulled open, the puff of air is still to come
    pull: bool }
impl State {
    pub fn new(kind: Emitter, pos: Vec3) -> State { State { kind, pos, prev: pos, fade: 0.0, acc: 0.0, seen: true, age: 0.0, face: Vec3::ZERO, head: Vec3::ZERO, turn: 0.0, pull: false } }
    pub fn is_mark_in(&self, c: Vec3, h: Vec3) -> Option<Vec3> { let d = (self.pos - c).abs(); (matches!(self.kind, Emitter::WeakPoint) && d.cmple(h + Vec3::splat(0.4)).all()).then_some(self.pos) }
    pub fn is_wing_near(&self, c: Vec3) -> bool { matches!(self.kind, Emitter::Glider { .. }) && self.pos.distance_squared(c) < 225.0 }
    pub fn touch(&mut self, kind: Emitter, pos: Vec3) { self.kind = kind; self.pos = pos; self.seen = true }
}
/// Off switch: the puff of air when a glider opens.
pub const GUST_OPEN: bool = true;
/// The same for gliders with a frame (they send their wing tips). They unfold first, so their puff comes `FRAME_STANDS` seconds after the pull.
pub const GUST_FRAMED: bool = true;
const FRAME_STANDS: f32 = 0.41;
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
                    let w = (d * 0.0052).clamp(0.026, 0.075); let (cr, cu) = (self.cam.rot * Vec3::X, self.cam.rot * Vec3::Y); let c = hex((a as u32) << 16 | (b as u32) << 8 | c as u32, 1.0); let base = p + up * (0.74 + 0.35 * lift + 2.0 * w);
                    for i in 0..=q { let x = (i as f32 - q as f32 * 0.5) * 1.65 * w; self.draw(base + cr * x, 1.7 * w, if i % 2 == 0 { spr::MARK } else { spr::MARK_R }, c, marks, 0.0, cu * (4.0 * w), 0.0) }
                }
                if d < 32.0 { for _ in 0..tick([0.0, 1.5, 2.5, 5.0, 9.0][q]) { let o = self.rng.in_disc() * 0.32; let z = self.r(0.03, 0.08); let e = Spawn { pos: p + vec3(o.x, -0.05, o.y), vel: up * self.r(0.4, 0.9), size: (z, z * 0.4), life: 1.3, col: (col.lerp(Vec3::ONE, 0.25) * 4.0, col * 3.0), sprite: spr::SPARKLE, additive: 1.0, fade: (0.2, 0.5), soft: 0.0, swirl: 0.25, prio: Prio::Ambient, ..Default::default() }; self.pool.add(&e) } }
            }
            Emitter::Chest => {
                if d > 90.0 { return } let g = hex(AMBER, 1.0); let pulse = 0.8 + 0.2 * (t * 2.1).sin(); let k = f * pulse * (1.0 - smoothstep(65.0, 90.0, d)); self.draw(p + up * 0.5, 1.7, spr::GLOW, g * 1.2, k * 0.42, 0.9, Vec3::ZERO, 0.0); let rt = self.cam.rot * Vec3::X; // a gleam across the screen says "here" from afar; close by it would lie on the lid like a stain
                let far = smoothstep(9.0, 16.0, d); self.draw(p + up * 0.56 + (self.cam.pos - p).normalize_or(up) * 0.3, 0.2, spr::GLOW, g * 2.4, k * 0.7 * far, 0.8, rt * 1.5, 0.0);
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
                let h = vec3(vel.x, 0.0, vel.z).normalize_or_zero(); if dt > 0.0 { let w = if s.head == Vec3::ZERO || h == Vec3::ZERO { 0.0 } else { (-s.head.cross(h).y).clamp(-1.0, 1.0).asin() / dt }; s.head = h; s.turn += (w.clamp(-5.0, 5.0) - s.turn) * (dt * 9.0).min(1.0) }
                if d > 160.0 { return } let v = vel.length(); let bank = (s.turn * v / 24.0).atan().clamp(-0.7, 0.7); let (bs, bc) = bank.sin_cos(); let rt = math::yaw_right(yaw); let (wing, mast) = (rt * bc - up * bs, up * bc + rt * bs);
                if let Some(i) = self.opened.iter().position(|o| o.0.distance(p) < 3.0) { self.opened.remove(i); s.pull = true; s.age = 0.0 }
                let tips = self.tips.iter().rev().find(|t| t.0 == key).map(|t| t.1);
                if s.pull { match tips {
                    None => { s.pull = false; if GUST_OPEN { self.gust_open(p, vel) } }
                    Some(t) if s.age >= FRAME_STANDS => { s.pull = false; if GUST_OPEN && GUST_FRAMED { self.gust_under(t, vel) } }
                    Some(_) => {} } }
                // air is torn off the tips only when the wing works: both at speed, the outer one earlier and longer in a turn
                // not while it unfolds: the tips swing about then and would draw loops. It stands 0.56 s after the pull
                let stands = smoothstep(0.55, 0.9, s.age);
                let fast = smoothstep(15.0, 22.5, v); for (i, side) in [-1.0f32, 1.0].into_iter().enumerate() { let k = fast.max(smoothstep(0.22, 0.45, -side * bank) * smoothstep(8.0, 12.0, v)); let end = self.tips.iter().rev().find(|t| t.0 == key).map_or(p + mast * 2.55 + wing * side * 1.75, |t| t.1[i]); self.lay(key.wrapping_mul(2) + i as u64, end, f * k * stands) }
                // rounding out: the last 3 m stir up what lies below, weakly, so the landing spot stays visible
                let q = p + vel * 0.12; let y = ground(q.x, q.z); let low = 1.0 - smoothstep(0.6, 3.0, p.y - y.max(0.0)); if d < 60.0 && low > 0.0 && v > 5.0 { for _ in 0..tick(26.0 * low) {
                    let o = self.rng.in_disc() * 1.3; let at = vec3(q.x + o.x, y.max(0.0) + 0.06, q.z + o.y); let out = vec3(o.x, 0.0, o.y) * 1.1 + h * self.r(1.0, 2.6); let m = self.mix_at(at, self.biome.unwrap_or(Biome { forest: 0.3, meadow: 0.7, snow: 0.0, autumn: 0.2 }));
                    if y < -0.05 { let z = self.r(0.03, 0.06); let c = hex(0xF2F7EE, 1.1); let e = Spawn { pos: at, vel: out + up * self.r(0.8, 2.0), size: (z, z), life: 0.6, col: (c, c), sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -9.0, stretch: Stretch::Vel(0.03, z, z * 3.0), ..Default::default() }; self.pool.add(&e) }
                    else if m.green() > 0.5 && self.rng.chance(0.65) { let z = self.r(0.07, 0.12); let e = Spawn { pos: at, vel: out + up * self.r(0.7, 1.8), size: (z, z), life: self.r(0.6, 1.0), col: (hex(0x9CC34E, 1.0), hex(0x9CC34E, 1.0)), sprite: spr::GRASS_BIT, lit: 1.0, soft: 0.0, accel: -3.0, drag: 1.2, rot: self.r(0.0, 6.28), spin: self.r(-8.0, 8.0), ..Default::default() }; self.pool.add(&e) }
                    else { let c = if m.snow() > 0.5 { hex(0xF4F8FC, 1.0) } else { hex(0xC9B58A, 1.05) }; let e = Spawn { drag: 2.0, ..self.puff(at, out + up * 0.35, (0.2, 0.75), 0.7, (c, c), if m.green() > 0.5 { 0.12 } else { 0.24 }) }; self.pool.add(&e) } } }
            }
            Emitter::Heal(sh) => { let c = if sh { hex(CYAN, 3.2) } else { hex(LEAF, 1.5) }; if d < 60.0 { for _ in 0..tick(11.0) { let a = self.r(0.0, TAU); let o = vec3(a.cos(), 0.0, a.sin()) * self.r(0.35, 0.55); let z = self.r(0.1, 0.2); let e = Spawn { pos: p + o + up * self.r(0.1, 0.8), vel: up * self.r(0.7, 1.4) + o.cross(up) * 0.8, size: (z, z * 0.5), life: 0.9, col: (c, c), sprite: if sh { *self.rng.pick(&[spr::SHIELD_SHARD_B, spr::SPARKLE]) } else { *self.rng.pick(&[spr::STAKE, spr::STAKE, spr::SPARKLE]) }, rot: if sh { 0.0 } else { self.r(-0.12, 0.12) }, additive: if sh { 0.9 } else { 0.15 }, fade: (0.15, 0.5), ..Default::default() }; self.pool.add(&e) } } }
            Emitter::WeakPoint | Emitter::WeakPointOn { .. } => {
                if self.mark_off.is_some_and(|q| q.distance_squared(p) < 0.01) { return }
                let to = (self.cam.pos - p).normalize_or(up);
                if s.prev.distance_squared(p) > 0.01 || s.face == Vec3::ZERO { s.age = 0.0; let who = self.traces.iter().map(|t| t.feet).filter(|q| q.distance(p) < 4.5).min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))); let u = who.map_or(self.cam.pos, |q| q) - p; s.face = vec3(u.x, 0.0, u.z).normalize_or(to); }
                // Paint on the surface, from the side of the one who strikes; it stays there when the camera goes round. On top of it the same mark once more, facing the camera and unlit: the renderer
                // keeps decals off everything that moves, and a tree shakes for 0.18 s after every blow; and in the shade paint alone turns grey. From the side only the paint is left, so nothing hangs beside the trunk.
                let pop = 1.0 + 0.45 * (1.0 - (s.age * 7.0).min(1.0)).powi(2); let z = 0.46 * (d / 3.5).clamp(0.9, 1.25) * pop; let a = smoothstep(0.0, 0.4, f);
                // a thin trunk gets a narrow, tall mark in its middle, never arms that stand in the air on both sides
                let (l, r) = if let Emitter::WeakPointOn { left, right } = s.kind { (left.clamp(0.03, 0.5), right.clamp(0.03, 0.5)) } else { (0.5, 0.5) }; let w = z.min((l + r) * 1.08); let h = z.min(w * 1.8);
                let (lo, hi) = (w * 0.5 - l, r - w * 0.5); let aside = if lo < hi { 0.0f32.clamp(lo, hi) } else { (r - l) * 0.5 }; let rt = self.cam.rot * Vec3::X;
                let at = p + to * 0.1 + rt * aside; let front = smoothstep(0.55, 0.8, vec3(to.x, 0.0, to.z).normalize_or(s.face).dot(s.face)); self.decals.once.push(Decal { pos: p, nrm: s.face, size: z.min(w * 1.4), rot: 0.1, sprite: spr::CHALK, color: Vec3::ONE.extend(if w < z { a * (1.0 - front) } else { a }) });
                let tall = if h - w > 0.01 { (up * (h - w)).to_array() } else { [0.0; 3] };
                if front > 0.0 { if let Some(q) = self.view.depth(at, z) { self.now.push((q, Particle { pos: at.to_array(), size: w, color: [0.95, 0.95, 0.95, a * front], stretch: tall, rot: 0.1, sprite: spr::CHALK, additive: 0.0, lit: 0.0, soft: 0.0 })) } }
            }
            Emitter::Downed { left, done } => { let n = tick(9.0); self.lies(p, f, t, left, done, n, ground) }
            Emitter::Beacon => { let n = tick(beacon::RATE); self.beacon(p, f, t, d, n) }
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
pub(crate) struct Ribbon { key: u64, head: Vec3, live: bool, wide: bool, idle: f32, pts: std::collections::VecDeque<(Vec3, f32, f32)> }
const RIBBON_SECS: f32 = 0.8; const RIBBON_STEP: f32 = 0.55;
impl Fx {
    /// A chosen trail: the same ribbon, 1.5 times as wide and denser.
    pub(crate) fn lay_wide(&mut self, key: u64, p: Vec3, k: f32) { self.lay(key, p, k); if let Some(r) = self.ribbons.iter_mut().find(|r| r.key == key) { r.wide = true } }
    fn lay(&mut self, key: u64, p: Vec3, k: f32) {
        let i = match self.ribbons.iter().position(|r| r.key == key) { Some(i) => i, None => { if self.ribbons.len() >= 112 { return } self.ribbons.push(Ribbon { key, head: p, live: true, wide: false, idle: 0.0, pts: Default::default() }); self.ribbons.len() - 1 } }; let r = &mut self.ribbons[i];
        if r.head.distance(p) > 6.0 { r.pts.clear() } r.head = p; r.live = true; if r.pts.back().is_none_or(|b| b.0.distance(p) >= RIBBON_STEP) { r.pts.push_back((p, 0.0, k)); if r.pts.len() > 64 { r.pts.pop_front(); } }
    }
    pub(crate) fn step_ribbons(&mut self, dt: f32) {
        let mut rs = std::mem::take(&mut self.ribbons);
        rs.retain_mut(|r| {
            r.idle = if std::mem::take(&mut r.live) { 0.0 } else { r.idle + dt }; for q in &mut r.pts { q.1 += dt } while r.pts.front().is_some_and(|q| q.1 > RIBBON_SECS) { r.pts.pop_front(); } if r.pts.is_empty() && r.idle > 0.2 { return false }
            // newest first; the open end follows the wing tip itself while the glider flies
            let off = 1.0 - smoothstep(0.0, 0.3, r.idle); let mut a = if r.idle == 0.0 { Some((r.head, 0.0, r.pts.back().map_or(0.0, |q| q.2))) } else { None };
            for q in r.pts.iter().rev() { if let Some(b) = a { let v = q.0 - b.0; let l = v.length(); if l < 0.02 { a = Some(*q); continue } let t = (b.1 + q.1) * 0.5 / RIBBON_SECS; let m = (b.0 + q.0) * 0.5; let w = (0.05 + 0.13 * t) * if r.wide { 1.5 } else { 1.0 };
                // thins towards the camera, so it never smears across the lens
                let near = smoothstep(2.0, 6.0, self.dist(m)); let al = if r.wide { 0.95 } else { 0.7 } * b.2.min(q.2) * smoothstep(0.0, 0.1, t) * (1.0 - t).powf(1.4) * near * off; self.thread(b.0, q.0, w, Vec3::ONE * 1.05, al, 0.15, 0.6) } a = Some(*q) }
            true
        });
        self.ribbons = rs;
    }
    /// One piece of a line made of many, `a` to `b`. Each piece is a soft blob 3.3 times as long as its share, so the sum is even at any distance:
    /// pieces with hard ends lose them in the small mip levels and the line turns into beads.
    pub(crate) fn thread(&mut self, a: Vec3, b: Vec3, w: f32, col: Vec3, alpha: f32, additive: f32, lit: f32) {
        let v = b - a; let l = v.length(); if l < 1e-4 || alpha <= 0.004 { return } let long = l * 3.3; let w = (w * 1.6).min(long * 0.9); let m = (a + b) * 0.5;
        if let Some(z) = self.view.depth(m, long) { self.now.push((z, Particle { pos: m.to_array(), size: w, color: [col.x, col.y, col.z, alpha], stretch: (v / l * (long - w)).to_array(), rot: 0.0, sprite: spr::GLOW, additive, lit, soft: 0.0 })) }
    }
}
