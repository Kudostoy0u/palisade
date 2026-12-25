//! Heavy and mechanical things of the sandbox: the roof of a fuel stop that comes down, the grappler's hook, launch pads, digging.
use crate::{events::ground_dust, sim::*, *};
use pal_core::sandbox::SandboxEvent;
use std::f32::consts::TAU;

const CONCRETE: u32 = 0xC9C1B4; const HOT: u32 = 0xFFC46A;
/// The long end of a tilted slab that lies on the ground: its middle, half the length of the edge along it, and the way out from under the slab.
pub(crate) fn low_edge(pos: Vec3, half: Vec3, rot: Quat) -> (Vec3, Vec3, Vec3) {
    let x = rot * Vec3::X; let s = if x.y > 0.0 { -1.0 } else { 1.0 }; let end = pos + x * s * half.x - rot * Vec3::Y * half.y; let along = rot * Vec3::Z * half.z; let out = vec3(x.x * s, 0.0, x.z * s).normalize_or(Vec3::X); (end, along, out)
}
pub(crate) fn sane(e: &SandboxEvent) -> Option<bool> { use SandboxEvent as S; Some(match *e {
    S::RoofBreak { pos, half, rot, secs } => ok(pos) && ok(half) && rot.is_finite() && secs.is_finite(), S::RoofDown { pos, half, rot } => ok(pos) && ok(half) && rot.is_finite(),
    S::HookShot { pos, vel, .. } | S::HookOff { pos, vel, .. } | S::Launched { pos, vel, .. } => ok(pos) && ok(vel), S::HookBite { pos, nrm, .. } => ok(pos) && ok(nrm),
    S::HookMiss { pos, .. } | S::PadPlaced { pos, .. } | S::PadBroken { pos } | S::FireLit { pos, .. } | S::FireDown { pos } | S::Blowhole { pos, .. } | S::Dig { pos, .. } | S::CacheOpen { pos, .. } => ok(pos), _ => return None }) }

impl Fx {
    pub(crate) fn yard(&mut self, e: &SandboxEvent) -> bool {
        use SandboxEvent as S; let up = Vec3::Y;
        match *e {
            S::RoofBreak { pos, half, rot, secs } => self.roof_groans(pos, half.abs().min(Vec3::splat(12.0)), rot, secs.clamp(0.3, 4.0)),
            S::RoofDown { pos, half, rot } => self.roof_lies(pos, half.abs().min(Vec3::splat(12.0)), rot),
            // compressed air and a short tongue of it along the line: a tool, not a gun, so no fire
            S::HookShot { pos, vel, .. } => { let d = vel.normalize_or(Vec3::NEG_Z); let c = Vec3::splat(1.05); for i in 0..9 { let u = i as f32 / 8.0; let v = d * (0.6 + 6.5 * u) + self.sph() * (0.2 + 0.5 * u); let z = self.r(0.05, 0.08) + 0.03 * u; let l = self.r(0.16, 0.3); let s = Spawn { drag: 9.0, fade: (0.0, 0.15), stretch: Stretch::Fixed(d * (0.16 + 0.22 * u)), sprite: if i % 3 == 0 { spr::WISP } else { self.smoke_sprite() }, ..self.puff(pos + d * 0.06 * i as f32, v, (z, z * 2.6), l, (c, c), 0.4 - 0.18 * u) }; self.pool.add(&s) } }
            // the hook bites: sparks back along the normal, a few chips and a thumb of dust
            S::HookBite { pos, nrm, .. } => { let n = nrm.normalize_or(up); let o = pos + n * 0.04; self.flash(spr::STAR_B, o, (0.34, 0.16), 0.05, hex(0xFFEFD0, 3.0), 0.8); self.lights.add(o + n * 0.3, 2.4, hex(HOT, 1.6), 0.1);
                for _ in 0..self.n(12.0, pos) { let v = cone(&mut self.rng, n, 0.9) * self.r(2.5, 7.0); let l = self.r(0.2, 0.4); self.spark(o, v, 0.026, l, hex(HOT, 7.0), -12.0) }
                for _ in 0..self.n(7.0, pos) { let v = cone(&mut self.rng, n, 0.8) * self.r(1.5, 4.0) + up; let z = self.r(0.03, 0.07); let c = hex(CONCRETE, self.rng.clone().range(0.6, 0.95)); self.chip(spr::STONE_CHIP, o, v, z, 0.7, c) }
                for _ in 0..self.n(4.0, pos) { let v = cone(&mut self.rng, n, 0.7) * self.r(0.5, 1.6); self.dust(o, v, (0.08, 0.32), 0.42, hex(CONCRETE, 0.95), 0.4) } }
            // thrown up: the air leaves flat along the ground in uneven tongues, and a few streaks go up with the body. A pad does more than a trampoline
            S::FireLit { pos, .. } => self.fire_lit(pos), S::FireDown { pos } => self.fire_down(pos),
            S::Launched { pos, vel, pad, .. } => { if !pad { self.seams(pos) } let k = if pad { 1.0 } else { 0.55 }; let m = 5 + self.rng.below(2) as usize; let a0 = self.r(0.0, TAU); let c = hex(0xE6DFCF, 1.0);
                for i in 0..self.n(44.0 * k, pos) { let a = a0 + ((i % m) as f32 + self.r(-0.22, 0.22)) * TAU / m as f32; let d = vec3(a.cos(), 0.0, a.sin()); let v = d * self.r(1.5, 6.5) * k + up * self.r(0.1, 0.6); let z = self.r(0.14, 0.36) * (0.7 + 0.5 * k); self.dust(pos + d * 0.45 + up * 0.08, v, (0.08, z), 0.5, c, 0.4) }
                let d = vel.normalize_or(up); for _ in 0..self.n(if pad { 13.0 } else { 4.0 }, pos) { let a = self.r(0.0, TAU); let t = self.r(0.0, 0.3); let o = vec3(a.cos(), 0.0, a.sin()) * self.r(0.45, 0.8); let l = self.r(0.5, 1.1); let w = self.r(0.03, 0.05); let s = Spawn { pos: pos + o + vel * t * 0.7 + up * self.r(0.3, 0.9), delay: t, vel: vel * self.r(0.5, 0.75), drag: 1.6, life: self.rng.clone().range(0.2, 0.34), size: (w * 2.4, w), col: (Vec3::ONE, Vec3::ONE), alpha: 0.34, sprite: spr::GLOW, additive: 0.15, soft: 0.1, fade: (0.2, 0.3), stretch: Stretch::Fixed(d * l * 1.5), ..Default::default() }; self.pool.add(&s) } }
            S::PadPlaced { pos, .. } => { let a0 = self.r(0.0, TAU); for i in 0..self.n(20.0, pos) { let a = a0 + (i % 5) as f32 * 1.257 + self.r(-0.42, 0.42); let d = vec3(a.cos(), 0.0, a.sin()); let v = d * self.r(0.4, 2.6) + up * self.r(0.05, 0.4); let z = self.r(0.1, 0.3); let (o, l) = (self.r(0.35, 0.7), self.r(0.25, 0.5)); self.dust(pos + d * o + up * 0.06, v, (0.06, z), l, hex(0xCDBF9F, 1.0), 0.36) } }
            S::PadBroken { pos } => { for _ in 0..self.n(16.0, pos) { let v = (self.sph() + up * 0.8) * self.r(1.6, 4.6); let z = self.r(0.07, 0.17); let (sp, c) = (*self.rng.pick(&[spr::METAL_SHARD_A, spr::METAL_SHARD_B, spr::FABRIC]), *self.rng.pick(&[0xB9C0C6, 0x25324A, 0xF06A4F, 0xEDE6D8])); let l = self.r(0.7, 1.2); self.chip(sp, pos + up * 0.25, v, z, l, hex(c, 1.0)) }
                for _ in 0..self.n(9.0, pos) { let v = (self.sph() + up * 0.4) * self.r(2.0, 6.0); self.spark(pos + up * 0.2, v, 0.024, 0.3, hex(HOT, 6.0), -12.0) } for _ in 0..self.n(8.0, pos) { let v = self.sph() * 1.3 + up * 0.5; let z = self.r(0.3, 0.55); self.dust(pos + up * 0.2, v, (0.12, z), 0.6, hex(CONCRETE, 1.0), 0.42) } }
            S::Blowhole { pos, jet, secs } => if jet { self.blow_jet(pos, secs) } else { self.blow_gurgle(pos, secs) },
            // each blow throws the earth towards the digger's side and up; the last one more
            S::Dig { pos, left, .. } => { let k = if left == 0 { 1.4 } else { 1.0 }; self.earth(pos, k) }
            S::CacheOpen { pos, .. } => { self.earth(pos, 0.6); for i in 0..self.n(12.0, pos) { let a = i as f32 * 2.4; let o = vec3(a.cos(), 0.0, a.sin()) * self.r(0.1, 0.4); let z = self.r(0.04, 0.09); let s = Spawn { pos: pos + o + up * 0.15, vel: up * self.r(0.7, 1.7), delay: 0.02 * i as f32, size: (z, z * 0.4), life: self.rng.clone().range(0.8, 1.3), col: (hex(0xFFE3A8, 6.0), hex(0xFFB45A, 3.0)), sprite: spr::SPARKLE, additive: 1.0, soft: 0.0, drag: 0.8, fade: (0.15, 0.5), ..Default::default() }; self.pool.add(&s) } self.lights.add(pos + up * 0.5, 2.6, hex(0xFFD79A, 2.2), 0.4) }
            _ => return false
        }
        true
    }
    /// The hole fills: rings and foam in it, and spurts that get higher towards the end, so a player sees when to step on or off.
    fn blow_gurgle(&mut self, p: Vec3, secs: f32) {
        let up = Vec3::Y; let secs = if secs.is_finite() { secs.clamp(0.2, 4.0) } else { 1.4 }; self.rock_shakes(p, secs); let c = Vec3::splat(1.08);
        for i in 0..3 { self.ripple_in(p + up * 0.04, secs * 0.3 * i as f32, (0.2, 1.0), 0.07, 0.4, 0.7) }
        for i in 0..self.n(64.0, p) { let u = self.r(0.0, 1.0).sqrt(); let o = self.rng.in_disc() * 0.5; let h = 1.2 + 3.6 * u * u; let v = up * self.r(0.4, 1.0) * h + vec3(o.x, 0.0, o.y) * 1.2; let z = self.r(0.03, 0.08); let q = p + vec3(o.x, 0.05, o.y);
            if i % 3 == 0 { let z = self.r(0.16, 0.34); let s = Spawn { delay: u * secs, accel: -7.0, drag: 1.0, ..self.puff(q, v * 0.8, (0.1, z), 0.5, (c, c), 0.42) }; self.pool.add(&s) } else { let s = Spawn { pos: q, vel: v, delay: u * secs, size: (z, z * 0.6), life: 0.8, col: (c, c), alpha: 0.9, sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -11.0, stretch: Stretch::Vel(0.03, z, z * 4.0), hit: Hit::Die, floor: p.y, ..Default::default() }; self.pool.add(&s) } }
    }
    /// The column: a dense foot, a shaft that tears into tongues on the way up, a head that falls apart, and drizzle that comes down round it for a second more.
    fn blow_jet(&mut self, p: Vec3, secs: f32) {
        let up = Vec3::Y; let secs = if secs.is_finite() { secs.clamp(0.2, 4.0) } else { 1.1 }; let (white, shade) = (Vec3::splat(1.12), vec3(0.8, 0.93, 1.0)); const G: f32 = 15.0; let top = (2.0 * G * 20.0f32).sqrt();
        // the shaft itself: long overlapping threads of dense water, so there is no gap between one puff and the next
        for i in 0..self.n(150.0, p) { let t = (i as f32 + self.rng.f()) / 150.0 * secs; let o = self.rng.in_disc() * 0.3; let v = up * top * self.r(0.9, 1.06) + vec3(o.x, 0.0, o.y) * 1.1; let z = self.r(0.3, 0.46); let l = self.r(0.85, 1.2);
            let s = Spawn { pos: p + vec3(o.x, 0.2, o.y), vel: v, delay: t, accel: -G, drag: 0.03, life: l, size: (z, z * 2.4), col: (white, white.lerp(shade, 0.7)), alpha: 0.5, sprite: spr::GLOW, lit: 1.0, soft: 0.1, fade: (0.02, 0.35), stretch: Stretch::Vel(0.16, 0.6, 4.2), prio: Prio::High, ..Default::default() }; self.pool.add(&s) }
        // spray that peels off it and tears
        for i in 0..self.n(150.0, p) { let t = self.rng.f() * secs; let o = self.rng.in_disc(); let edge = o.length(); let v = up * top * self.r(0.7, 1.05) * (1.0 - 0.22 * edge) + vec3(o.x, 0.0, o.y) * self.r(0.8, 2.4); let z = self.r(0.2, 0.5); let l = self.r(0.8, 1.7); let k = self.rng.f();
            let s = Spawn { delay: t, accel: -G, drag: 0.06, lit: 1.0, fade: (0.0, 0.3), stretch: Stretch::Vel(0.09, 0.4, 2.8), sprite: if i % 2 == 0 { spr::WISP } else { self.smoke_sprite() }, ..self.puff(p + vec3(o.x, 0.0, o.y) * 0.45 + up * 0.1, v, (z, z * 3.4), l, (white.lerp(shade, k * 0.6), white.lerp(shade, k)), 0.4) }; self.pool.add(&s) }
        // the foot, where it leaves the rock
        for _ in 0..self.n(60.0, p) { let t = self.rng.f() * secs; let a = self.r(0.0, TAU); let d = vec3(a.cos(), 0.0, a.sin()); let v = d * self.r(1.0, 3.4) + up * self.r(1.5, 6.0); let z = self.r(0.3, 0.75); let l = self.r(0.4, 0.8); let s = Spawn { delay: t, accel: -9.0, drag: 1.4, ..self.puff(p + d * 0.45 + up * 0.1, v, (0.16, z), l, (white, shade), 0.46) }; self.pool.add(&s) }
        // drops that fly out of the shaft, and the drizzle from its head
        for i in 0..self.n(150.0, p) { let t = self.rng.f() * secs; let a = self.r(0.0, TAU); let d = vec3(a.cos(), 0.0, a.sin()); let head = i % 2 == 0; let h = if head { self.r(9.0, 19.0) } else { 0.3 }; let v = if head { d * self.r(0.6, 3.4) + up * self.r(-1.0, 3.0) } else { d * self.r(1.0, 3.5) + up * self.r(6.0, 17.0) }; let z = self.r(0.03, 0.075);
            let s = Spawn { pos: p + d * 0.4 + up * h, vel: v, delay: t + if head { h / top * 1.6 } else { 0.0 }, size: (z, z * 0.8), life: 2.4, col: (white, white), alpha: 0.85, sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -G * 0.8, drag: 0.15, stretch: Stretch::Vel(0.028, z, z * 6.0), hit: Hit::Die, floor: p.y, ..Default::default() }; self.pool.add(&s) }
        self.jet_leaves(p, secs); for i in 0..4 { self.ripple_in(p + up * 0.04, secs * 0.28 * i as f32, (0.6, 2.6), 0.09, 0.4, 0.9) }
    }
    fn earth(&mut self, p: Vec3, k: f32) {
        let up = Vec3::Y; let a0 = self.r(0.0, TAU);
        for _ in 0..self.n(12.0 * k, p) { let a = a0 + self.r(-0.9, 0.9); let v = vec3(a.cos(), 0.0, a.sin()) * self.r(0.6, 2.4) + up * self.r(2.0, 4.0); let z = self.r(0.04, 0.11); let c = hex(*self.rng.pick(&[0x7A5B3A, 0x8E6B44, 0x5F4730]), 1.0); let l = self.r(0.6, 1.0); self.chip(spr::STONE_CHIP, p + up * 0.08, v, z, l, c) }
        for _ in 0..self.n(6.0 * k, p) { let a = a0 + self.r(-1.0, 1.0); let v = vec3(a.cos(), 0.0, a.sin()) * self.r(0.4, 1.6) + up * self.r(0.5, 1.5); let z = self.r(0.2, 0.4); let l = self.r(0.35, 0.6); self.dust(p + up * 0.1, v, (0.09, z), l, ground_dust(Surface::Dirt), 0.45) }
    }
    /// The warning: grit and thin curtains of dust run off all four edges, more and more, and the column heads spark in three jerks.
    fn roof_groans(&mut self, pos: Vec3, h: Vec3, rot: Quat, secs: f32) {
        let up = Vec3::Y; let groan = secs * 0.44; let c = hex(CONCRETE, 1.0);
        let edge = |fx: &mut Fx| { let u = fx.r(-1.0, 1.0); let s = if fx.rng.chance(0.5) { 1.0 } else { -1.0 }; let l = if fx.rng.chance(h.x / (h.x + h.z).max(0.1)) { vec3(u * h.x, -h.y, s * h.z) } else { vec3(s * h.x, -h.y, u * h.z) }; pos + rot * l };
        for _ in 0..self.n(90.0, pos) { let q = edge(self); let t = self.r(0.0, 1.0).sqrt() * groan * 1.3; let z = self.r(0.04, 0.13); let v = self.sph() * 0.4 - up * 0.3; let k = self.rng.clone().range(0.6, 1.0); let s = Spawn { delay: t, accel: -12.0, ..self.chip_of(spr::STONE_CHIP, q, v, z, 1.3, c * k) }; self.pool.add(&s) }
        // threads of fine dust that pour from a few cracks, each crack again and again: that is what makes curtains
        let mut cracks = [Vec3::ZERO; 11]; for q in &mut cracks { *q = edge(self) }
        for i in 0..self.n(170.0, pos) { let t = self.r(0.0, 1.0).sqrt() * groan * 1.45; let o = self.rng.in_disc() * 0.12; let q = cracks[i % cracks.len()] + vec3(o.x, 0.0, o.y); let v = self.sph() * 0.12 - up * self.r(2.2, 4.2); let z = self.r(0.14, 0.26); let l = self.r(0.6, 1.0); let len = self.r(0.5, 1.2);
            let s = Spawn { delay: t, drag: 0.8, accel: -2.5, fade: (0.06, 0.4), sprite: if i % 2 == 0 { spr::WISP } else { spr::DUST }, stretch: Stretch::Fixed(-up * len), soft: 0.1, ..self.puff(q, v, (z, z * 2.4), l, (c * 0.6, c * 0.78), 0.9) }; self.pool.add(&s) }
        for (i, t) in [0.02, 0.4, 0.8].into_iter().enumerate() { for sx in [-1.0f32, 1.0] { let q = pos + rot * vec3(sx * h.x * 0.72, -h.y - 0.05, 0.0); let f = Spawn { pos: q, delay: t * groan, size: (0.8, 0.4), life: 0.07, col: (hex(0xFFE7BC, 4.0), hex(HOT, 3.0)), sprite: spr::STAR_B, additive: 0.85, soft: 0.0, prio: Prio::High, ..Default::default() }; self.pool.add(&f); for _ in 0..self.n(9.0 + 5.0 * i as f32, pos) { let u = self.sph(); let v = vec3(u.x, -u.y.abs() * 0.6, u.z) * self.r(1.5, 5.0); let l = self.r(0.3, 0.6); let e = Spawn { delay: t * groan + self.rng.f() * 0.07, ..Self::spark_of(q, v, 0.05, l, hex(HOT, 8.0), -10.0) }; self.pool.add(&e) } } }
    }
    /// It lies: the air under the slab is pressed out along the end that hit, low and wide; grit, torn sheet and sparks along the edge; a second, smaller puff when it settles.
    fn roof_lies(&mut self, pos: Vec3, h: Vec3, rot: Quat) {
        let up = Vec3::Y; let (end, along, out) = low_edge(pos, h, rot); let c = hex(0xCBBFA8, 1.0); let side = along.normalize_or(Vec3::Z);
        for (n, delay, push) in [(120.0, 0.0, 1.0), (34.0, 0.16, 0.45)] { for i in 0..self.n(n, pos) {
            // mostly outwards, some round both corners, some back under the slab
            let u = self.r(-1.0, 1.0); let d = if i % 6 == 0 { side * u.signum() } else if i % 6 == 1 { -out } else { (out + side * u * 0.55).normalize_or(out) }; let v = d * self.r(2.5, 9.5) * push + up * self.r(0.2, 1.2); let z = self.r(0.28, 0.85) * (0.6 + 0.4 * push); let l = self.r(0.45, 1.3);
            let s = Spawn { delay, drag: 2.6, ..self.dust_of(end + along * u + d * 0.2 + up * 0.18, v, (0.25, z), l, c * self.rng.clone().range(0.84, 1.08), 0.42) }; self.pool.add(&s) } }
        for _ in 0..self.n(34.0, pos) { let u = self.r(-1.0, 1.0); let v = out * self.r(0.5, 5.0) + side * u * 1.5 + up * self.r(1.5, 5.0); let z = self.r(0.04, 0.12); let l = self.r(0.8, 1.4); let k = self.rng.clone().range(0.6, 0.95); self.chip(spr::STONE_CHIP, end + along * u + up * 0.1, v, z, l, hex(CONCRETE, k)) }
        for _ in 0..self.n(18.0, pos) { let u = self.r(-1.0, 1.0); let v = out * self.r(1.0, 5.5) + side * u * 2.0 + up * self.r(2.0, 5.5); let z = self.r(0.12, 0.3); let l = self.r(1.0, 1.7); let sp = if self.rng.chance(0.5) { spr::METAL_SHARD_A } else { spr::METAL_SHARD_B }; let c = hex(*self.rng.pick(&[0xB9C0C6, 0xD9DCDD, 0xE0573F]), 1.0); self.chip(sp, end + along * u + up * 0.15, v, z, l, c) }
        for _ in 0..self.n(22.0, pos) { let u = self.r(-1.0, 1.0); let v = out * self.r(1.0, 6.0) + up * self.r(0.5, 3.5) + side * self.r(-2.0, 2.0); let l = self.r(0.3, 0.55); self.spark(end + along * u + up * 0.06, v, 0.032, l, hex(HOT, 7.0), -12.0) }
    }
}
