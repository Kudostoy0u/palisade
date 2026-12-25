//! Driftwood fires and burning barrels, and what a blowhole and a trampoline leave behind besides their jet and their throw.
use crate::{sandbox::Lasting, sim::*, *};
use pal_core::math::{lerp, smoothstep};
use std::f32::consts::TAU;

const FLAME: (u32, u32) = (0xFF8A48, 0xB83A1C); const ASH: u32 = 0xD8D2CA;
/// `size` of an `Ambience` from here on is an open fire on the ground, below it one that burns in a barrel.
const OPEN: f32 = 0.35;
impl Fx {
    /// A fire in a barrel: `rim` = middle of the open top, `k` = how strongly it burns, `key` = one number per barrel. Every picture, for as long as it burns.
    pub fn barrel_fire(&mut self, key: u32, rim: Vec3, k: f32) {
        use pal_core::sandbox::{Ambience, AmbienceKind}; self.sandbox(&[Ambience { key: key | 0x7B00_0000, kind: AmbienceKind::Campfire, pos: rim, dir: Vec3::Y, size: 0.24, k }])
    }
    /// One picture of a fire. The flames stand in a ring round the wood, lean to its middle and meet in a tip of about a metre; bits of them tear off. Sparks climb with the hot air. Over it stands a pale
    /// column that bends with the wind and tells the whole island where somebody warms himself.
    pub(crate) fn campfire(&mut self, l: &mut Lasting, dt: f32, d: f32) {
        let a = l.a; if d > 620.0 || a.k < 0.01 { return } let open = a.size >= OPEN; let ring = if open { a.size * 0.62 } else { a.size }; let up = Vec3::Y; let wind = self.wind;
        let t = self.time + (a.key % 97) as f32 * 0.73; let k = a.k * smoothstep(0.0, 0.3, l.age + dt); let beat = 1.0 + 0.13 * (t * 8.3).sin() + 0.08 * (t * 19.0 + 1.0).sin() + 0.05 * (t * 31.0).sin(); let base = a.pos;
        if d < 130.0 { // the light wanders a little with the flames, so shadows and faces round the fire are never still
            let o = vec3((t * 5.1).sin() * 0.12, 0.72 + 0.1 * (t * 6.7).sin(), (t * 4.3).cos() * 0.12); self.held.push(PointLight { pos: base + o, radius: if open { 8.0 } else { 6.0 }, color: hex(0xFF8E42, 5.6) * k * beat * (1.0 - smoothstep(100.0, 130.0, d)) }) }
        if d < 260.0 { let z = (ring * 5.0).max(d * 0.03); self.draw(base + up * 0.42, z, spr::GLOW, hex(0xFF7A30, 0.9), 0.34 * k * beat, 0.95, Vec3::ZERO, 0.0); self.draw(base + up * 0.1, ring * 2.7, spr::GLOW, hex(0xFFB060, 2.2), 0.62 * k * beat, 0.8, Vec3::ZERO, 0.0);
            let few = 1.0 - 0.68 * smoothstep(22.0, 90.0, d); let big = 1.0 + 0.35 * smoothstep(22.0, 90.0, d);
            for _ in 0..l.tick(0, dt * 40.0 * few * (0.45 + 0.55 * k)) {
                // the outer ones low and red, the inner ones tall and bright
                let u = self.r(0.0, 1.0).sqrt(); let g = self.r(0.0, TAU); let o = vec3(g.cos(), 0.0, g.sin()) * u * ring * 1.12; let inner = 1.0 - u; let lick = 0.72 + 0.28 * (t * 3.1 + g * 2.0).sin(); let h = lerp(0.62, 1.62, inner) * self.r(0.75, 1.2) * lick * (0.35 + 0.65 * k) * big * if open { 1.0 } else { 0.78 };
                let w = h * self.r(0.42, 0.56) + 0.1; let life = 0.2 + 0.15 * h + self.r(0.0, 0.08); let sway = vec3((t * 2.7 + g).sin(), 0.0, (t * 2.2 - g).cos()) * 0.12; let lean = up - o * (0.75 / ring.max(0.1)) * 0.42 + wind * 0.14 + sway; let one = self.rng.chance(0.5);
                let s = Spawn { pos: base + o - up * 0.06, vel: up * 0.45 + wind * 0.12, size: (w, w * 0.5), life, col: (vec3(1.7, 1.12, 0.5).lerp(vec3(1.6, 0.72, 0.26), u), hex(FLAME.0, 1.25).lerp(hex(FLAME.1, 1.0), u)), alpha: 1.0, sprite: if one { spr::FLAME_A } else { spr::FLAME_B }, additive: 0.06, fade: (0.16, 0.4), soft: 0.1, stretch: Stretch::Anchored(lean * h, 0.5, 1.2), ..Default::default() }; self.pool.add(&s) }
            if d < 90.0 { for _ in 0..l.tick(1, dt * 7.0 * k) { // tips that tear off: born inside the top of the flames and burnt out within half a metre, or a tongue hangs alone in the air
                let g = self.r(0.0, TAU); let o = vec3(g.cos(), 0.0, g.sin()) * 0.1; let z = self.r(0.11, 0.21); let h = z * self.r(1.3, 1.8); let v = up * self.r(1.1, 1.8) + wind * 0.4 + self.sph() * 0.3; let one = self.rng.chance(0.5); let e = self.r(0.62, 1.0) * if open { 1.25 } else { 1.0 }; let life = self.r(0.16, 0.26);
                let s = Spawn { pos: base + o + up * e * (0.4 + 0.6 * k), vel: v, size: (z, z * 0.3), life, col: (vec3(1.65, 0.95, 0.4), hex(FLAME.0, 1.0)), sprite: if one { spr::FLAME_A } else { spr::FLAME_B }, additive: 0.25, fade: (0.1, 0.35), soft: 0.05, stretch: Stretch::Fixed((up + wind * 0.16) * h), swirl: 0.6, ..Default::default() }; self.pool.add(&s) } }
            if d < 70.0 { for i in 0..l.tick(2, dt * 11.0 * k) { // sparks: most go out at once, every fifth climbs over the heads
                let o = self.rng.in_disc() * ring; let far = i % 5 == 0; let v = up * if far { self.r(2.2, 3.6) } else { self.r(1.0, 2.4) } + wind * 0.5 + self.sph() * 0.5; let life = if far { self.r(1.5, 2.6) } else { self.r(0.4, 1.0) };
                let s = Spawn { accel: 0.5, drag: 0.5, wind: 0.8, swirl: 1.5, hit: Hit::None, prio: Prio::Ambient, ..Self::spark_of(base + vec3(o.x, 0.35, o.y), v, 0.024, life, hex(0xFFA54A, 6.5), 0.5) }; self.pool.add(&s) } }
        }
        // smoke: one unbroken strand. Every piece is a tall wisp that reaches over the one before it, narrow and dense over the wood, wide and nearly gone at the top. Far away fewer and larger ones, so that it
        // costs the same from everywhere
        let big = (d / 90.0).clamp(1.0, 2.6); let rate = if open { 6.5 } else { 5.0 } / big; let warm = if d < 90.0 { hex(0xC2B0A4, 1.0) } else { hex(ASH, 0.95) }; let top = hex(if open { 0xECEAEC } else { 0x9A9496 }, 1.0);
        for _ in 0..l.tick(3, dt * rate * (0.4 + 0.6 * k)) {
            let o = self.rng.in_disc() * ring * 0.35; let rise = if open { self.r(1.9, 2.3) } else { self.r(1.2, 1.5) }; let life = if open { self.r(6.0, 7.8) } else { self.r(2.6, 3.6) }; let wide = if open { 3.4 } else { 1.5 } * self.r(0.85, 1.15);
            // three times the way to the next piece, so that no gap is ever seen between two of them
            let tall = up * (3.0 * rise / rate).max(1.0) + wind * 0.35; let a = if open { 0.21 } else { 0.26 } * (0.4 + 0.6 * k);
            let s = Spawn { ease: 1.0, drag: 0.05, accel: 0.02, wind: 0.5, swirl: 0.22, fade: (0.10, 0.22), soft: 0.4, rot: 0.0, spin: 0.0, stretch: Stretch::Fixed(tall), ..self.puff(base + vec3(o.x, 1.1, o.y), up * rise + wind * 0.4, (0.34 * big.sqrt(), wide * big.sqrt()), life, (warm, top), a) }; self.pool.add(&s)
        }
    }
    /// Wood catches: the fire stands at once higher than it will burn, throws sparks and a first ball of smoke.
    pub(crate) fn fire_lit(&mut self, p: Vec3) {
        let up = Vec3::Y; self.lights.add(p + up * 0.8, 9.0, hex(0xFFA050, 9.0), 0.5);
        for i in 0..self.n(20.0, p) { let g = i as f32 * 2.4; let u = self.r(0.0, 1.0); let o = vec3(g.cos(), 0.0, g.sin()) * u * 0.34; let h = lerp(1.7, 0.7, u) * self.r(0.8, 1.15); let w = h * 0.55; let t = self.r(0.0, 0.2); let life = self.r(0.28, 0.5); let s = Spawn { pos: p + o, vel: up * 0.9, delay: t, size: (w * 0.7, w), life, col: (vec3(1.5, 1.25, 0.95), hex(FLAME.0, 1.1)), sprite: if i % 2 == 0 { spr::FLAME_A } else { spr::FLAME_B }, additive: 0.25, fade: (0.15, 0.4), soft: 0.1, stretch: Stretch::Anchored((up - o * 0.8 + self.wind * 0.12) * h, 0.4, 1.2), prio: Prio::High, ..Default::default() }; self.pool.add(&s) }
        for _ in 0..self.n(26.0, p) { let v = (self.sph() * 0.55 + up) * self.r(2.0, 5.0); let life = self.r(0.6, 1.5); let s = Spawn { swirl: 1.2, wind: 0.6, ..Self::spark_of(p + up * 0.3, v, 0.028, life, hex(0xFFB45C, 7.0), -1.5) }; self.pool.add(&s) }
        for _ in 0..self.n(7.0, p) { let v = self.sph() * 0.5 + up * self.r(1.6, 2.8); let z = self.r(1.2, 1.9); let c = hex(0x8F8784, 1.0); let s = Spawn { delay: 0.12, ..self.puff(p + up * 0.8, v, (0.4, z), 1.9, (c, hex(ASH, 1.0)), 0.45) }; self.pool.add(&s) }
    }
    /// It falls in: the last sparks jump and grey smoke pours out.
    pub(crate) fn fire_down(&mut self, p: Vec3) {
        let up = Vec3::Y; self.lights.add(p + up * 0.4, 4.0, hex(0xFF7A38, 3.0), 0.6);
        for _ in 0..self.n(18.0, p) { let v = (self.sph() * 0.9 + up * 0.7) * self.r(1.0, 2.8); let life = self.r(0.5, 1.2); self.spark(p + up * 0.25, v, 0.026, life, hex(0xFF8A3A, 5.0), -5.0) }
        for i in 0..self.n(12.0, p) { let o = self.rng.in_disc() * 0.3; let v = up * self.r(0.7, 1.7) + vec3(o.x, 0.0, o.y); let z = self.r(0.8, 1.6); let l = self.r(2.0, 3.4); let c = hex(0xA8A19D, 1.0); let s = Spawn { delay: 0.09 * i as f32, wind: 0.9, drag: 0.7, ..self.puff(p + vec3(o.x, 0.2, o.y), v, (0.25, z), l, (c, hex(ASH, 1.0)), 0.42) }; self.pool.add(&s) }
    }
    /// Before the jet: the rock shakes. Grit hops on it and dust is pressed out of the ground round the collar.
    pub(crate) fn rock_shakes(&mut self, p: Vec3, secs: f32) {
        let up = Vec3::Y; for i in 0..self.n(30.0, p) { let g = i as f32 * 2.4; let d = vec3(g.cos(), 0.0, g.sin()); let t = self.r(0.0, 1.0).sqrt() * secs; let out = self.r(1.0, 2.6);
            if i % 3 == 0 { let v = d * self.r(0.4, 1.2) + up * 0.15; let z = self.r(0.3, 0.6); let s = Spawn { delay: t, ..self.dust_of(p + d * out + up * 0.05, v, (0.1, z), 0.7, hex(0xC9BCA2, 1.0), 0.34) }; self.pool.add(&s) }
            else { let v = up * self.r(0.8, 1.9) + self.sph() * 0.3; let z = self.r(0.025, 0.055); let s = Spawn { delay: t, ..self.chip_of(spr::STONE_CHIP, p + d * out + up * 0.06, v, z, 0.7, hex(0xA79D8C, 1.0)) }; self.pool.add(&s) } }
    }
    /// After the jet: the rock is wet for a while, a low mist drifts off, and whoever has the sun behind him sees a rainbow in the spray.
    pub(crate) fn jet_leaves(&mut self, p: Vec3, secs: f32) {
        for (z, a) in [(5.6, 0.34), (3.4, 0.3)] { let rot = self.r(0.0, TAU); self.decals.add(p + Vec3::Y * 0.05, Vec3::Y, z, rot, spr::GLOW, vec4(0.05, 0.065, 0.075, a), 9.0) }
        for _ in 0..self.n(16.0, p) { let o = self.rng.in_disc() * 2.4; let t = secs * 0.6 + self.r(0.0, 0.9); let z = self.r(2.2, 3.8); let l = self.r(2.4, 4.0); let h = self.r(0.3, 5.0); let c = Vec3::splat(1.08); let v = self.wind * 0.5 - Vec3::Y * 0.25; let s = Spawn { delay: t, accel: 0.0, drag: 0.6, wind: 1.0, fade: (0.25, 0.35), prio: Prio::Ambient, sprite: spr::GLOW, additive: 0.25, ..self.puff(p + vec3(o.x, h, o.y), v, (z * 0.6, z), l, (c, c), 0.12) }; self.pool.add(&s) }
        self.burst(BurstKind::Rainbow, p, secs + 2.6)
    }
    /// The bow lies on a cone round the line from the sun through the eye, so everybody sees his own, and only with the sun behind him. Ours stands higher than the real one: at noon that would lie under the horizon.
    pub(crate) fn rainbow(&mut self, p: Vec3, t: f32) {
        let k = smoothstep(0.12, 0.35, t) * smoothstep(1.0, 0.6, t) * (1.0 - self.dusk).clamp(0.0, 1.0); let eye = self.cam.pos; let flat = vec2(p.x - eye.x, p.z - eye.z).length(); if k <= 0.01 || !(5.0..140.0).contains(&flat) { return }
        let sun = vec3(SUN.x, 0.0, SUN.z).normalize_or(Vec3::X) * 0.99 + Vec3::Y * 0.139; let anti = -sun; let right = anti.cross(Vec3::Y).normalize_or(Vec3::X); let high = right.cross(anti); const PARTS: i32 = 40; let step = std::f32::consts::PI / PARTS as f32;
        for (b, c) in [0xFF5A48u32, 0xFFA83C, 0xFFE95A, 0x6EDC6A, 0x4FA8FF, 0x9A6CF0].into_iter().enumerate() { let (sa, ca) = (42.6 - 0.62 * b as f32).to_radians().sin_cos();
            for i in 0..PARTS { let (sp, cp) = ((i as f32 + 0.5) * step - std::f32::consts::FRAC_PI_2).sin_cos(); let ray = anti * ca + (right * sp + high * cp) * sa; let s = flat / vec2(ray.x, ray.z).length().max(0.2); let q = eye + ray * s; let o = q - p; let side = vec2(o.x, o.z).length();
                let a = k * 0.3 * smoothstep(10.0, 4.0, side) * smoothstep(0.0, 2.0, o.y) * smoothstep(25.0, 18.0, o.y); if a < 0.01 { continue } let along = right * cp - high * sp; let w = s * 0.62f32.to_radians() * 1.7; let l = s * sa * step; self.thread(q - along * l * 0.5, q + along * l * 0.5, w, hex(c, 1.15), a, 0.45, 0.0) } }
    }
    /// Somebody bounces off the cloth: dust is shaken out of its seams on all four sides and grit jumps on it.
    pub(crate) fn seams(&mut self, p: Vec3) {
        let up = Vec3::Y; for i in 0..self.n(40.0, p) { let g = i as f32 * 2.4 + self.r(-0.9, 0.9); let d = vec3(g.cos(), 0.0, g.sin()); let c = hex(0xE6D6B4, 1.0);
            if i % 4 == 0 { let v = up * self.r(1.2, 3.2) + self.sph() * 0.5; let z = self.r(0.02, 0.045); self.chip(spr::STONE_CHIP, p + d * self.rng.clone().range(0.1, 0.7) + up * 0.05, v, z, 0.7, c * 0.9) }
            else { let o = self.r(0.95, 1.6); let v = d * self.r(0.5, 1.9) + up * self.r(-0.5, 0.5); let z = self.r(0.8, 1.35); let l = self.r(0.55, 1.05); let s = Spawn { accel: -0.8, sprite: spr::DUST, fade: (0.12, 0.05), ..self.dust_of(p + d * o - up * 0.06, v, (0.42, z), l, c, 0.3) }; self.pool.add(&s) } }
    }
    /// A blowhole between two jets: dark wet ground with an uneven edge round the stones, shallow puddles, and steam that thickens. In the last second and a half it hisses and bubbles over the rim.
    pub(crate) fn wet_rest(&mut self, l: &mut sandbox::Lasting, dt: f32, d: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let a = l.a; if d > 90.0 { return } let far = 1.0 - smoothstep(65.0, 90.0, d); let r = a.size.clamp(1.0, 6.0); let up = Vec3::Y; let seed = (a.key % 97) as f32; let h = |n: f32| ((seed * 7.13 + n * 12.9898).sin() * 43758.547).fract().abs();
        let lie = |x: f32, z: f32| { let e = 0.3; let y = ground(x, z); let n = vec3(ground(x - e, z) - ground(x + e, z), 2.0 * e, ground(x, z - e) - ground(x, z + e)).normalize_or(up); (vec3(x, y, z), n) };
        // the mound itself reaches as far as `size` and takes no marks: all of this lies on the sand around it
        // wettest right after the jet, a little paler when the next one is due
        let wet = (0.80 - 0.16 * a.k) * far; for i in 0..9 { let n = i as f32; let t = n * TAU / 9.0 + 0.5 * h(n); let q = r * (1.02 + 0.15 * h(n + 20.0)); let (p, nrm) = lie(a.pos.x + t.cos() * q, a.pos.z + t.sin() * q); if (p.y - a.pos.y).abs() > 1.5 { continue }
            self.decals.once.push(Decal { pos: p, nrm, size: r * (0.80 + 0.36 * h(n + 40.0)), rot: TAU * h(n + 60.0), sprite: [spr::SMOKE_A, spr::SMOKE_B, spr::SMOKE_D][i % 3], color: vec4(0.21, 0.155, 0.085, wet) }) }
        // three puddles in the hollows: a dark rim, and the sky in them
        for i in 0..3 { let n = i as f32; let t = seed + n * TAU / 3.0 + 0.9 * h(n + 80.0); let q = r * (1.06 + 0.11 * h(n + 90.0)); let (p, nrm) = lie(a.pos.x + t.cos() * q, a.pos.z + t.sin() * q); if (p.y - a.pos.y).abs() > 1.5 || nrm.y < 0.93 { continue } let z = 0.55 + 0.45 * h(n + 100.0); let rot = TAU * h(n + 110.0); let full = far * (1.0 - 0.35 * a.k);
            self.decals.once.push(Decal { pos: p, nrm, size: z * 1.16, rot, sprite: spr::SNOW_CLUMP, color: vec4(0.10, 0.085, 0.06, 0.85 * far) }); self.decals.once.push(Decal { pos: p, nrm, size: z, rot, sprite: spr::SNOW_CLUMP, color: hex(0x627F88, 1.0).extend(0.55 * full) }) }
        if d > 60.0 { return } let soon = smoothstep(0.84, 0.9, a.k); let c = Vec3::splat(1.05);
        for _ in 0..l.tick(0, dt * (1.2 + 5.0 * a.k * a.k + 16.0 * soon)) { let o = self.rng.in_disc() * 0.32; let v = up * (self.r(0.5, 0.9) + 1.1 * soon) + vec3(o.x, 0.0, o.y) * 0.5; let life = self.r(1.2, 1.9); let q = Spawn { sprite: spr::WISP, wind: 0.35, drag: 0.6, accel: 0.25, swirl: 0.25, fade: (0.2, 0.4), stretch: Stretch::Fixed(up * 0.35), ..self.puff(a.pos + vec3(o.x, 0.12, o.y), v, (0.16, 0.6 + 0.3 * soon), life, (c, c), 0.16 + 0.10 * a.k + 0.16 * soon) }; self.pool.add(&q) }
        for _ in 0..l.tick(1, dt * 22.0 * soon) { let o = self.rng.in_disc() * 0.4; let z = self.r(0.03, 0.07); let v = up * self.r(1.0, 2.2) + vec3(o.x, 0.0, o.y) * 2.0; let s = Spawn { pos: a.pos + vec3(o.x, 0.12, o.y), vel: v, size: (z, z * 0.7), life: 0.5, col: (c, c), alpha: 0.9, sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -9.0, hit: Hit::Die, floor: a.pos.y, ..Default::default() }; self.pool.add(&s) }
    }
    /// The lamp over the Squall Table: `k` brings it up and lets it go. A warm pool on the table and a glow that shows through the windows.
    pub(crate) fn table_lamp(&mut self, a: &pal_core::sandbox::Ambience, d: f32) {
        if a.k <= 0.004 || d > 260.0 { return } let k = a.k * a.k * (3.0 - 2.0 * a.k) * (1.0 - smoothstep(200.0, 260.0, d)); let r = a.size.clamp(0.3, 4.0); let c = hex(0xFFC46E, 1.0); let z = 0.16 + d * 0.004;
        self.draw(a.pos, z, spr::GLOW_CORE, c * 3.6, 0.9 * k, 1.0, Vec3::ZERO, 0.0); self.draw(a.pos + a.dir * 0.05, z * 2.6 + 0.25, spr::GLOW, c * 1.2, 0.32 * k, 1.0, Vec3::ZERO, 0.0);
        if d < 40.0 { self.draw(a.pos + a.dir * r * 0.5, r * 0.8, spr::GLOW, c, 0.07 * k, 1.0, a.dir * r, 0.0) }
        self.held.push(PointLight { pos: a.pos + a.dir * r * 0.35, radius: r * 3.2, color: c * 7.0 * k })
    }
}
