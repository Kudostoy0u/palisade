//! Guns whose fire is one thing and not a row of single flashes, the breath behind a rocket tube, and the shockwave grenade.
use crate::*;
use pal_core::math::smoothstep;
use std::f32::consts::TAU;

/// The turning barrels of one actor. Kept while they fire and until they have cooled down.
pub(crate) struct Barrel { actor: ActorId, /// the place of the muzzle; for the watched player as seen from the camera, so that the fire stays on the gun between two shots
    at: Vec3, dir: Vec3, mine: bool, /// seconds since the last shot, how long the fire has been burning, warmth 0..1, smoke owed
    since: f32, burn: f32, heat: f32, acc: f32, shots: u32 }
/// The fire burns on for this long after a shot: a little more than the pause between two of them (16 a second).
const HOLD: f32 = 0.085;
impl Fx {
    /// One bullet of the minigun. The fire itself is drawn by `step_barrels`; here come only the things that belong to a single shot.
    pub(crate) fn barrel_shot(&mut self, actor: ActorId, p: Vec3, dir: Vec3, mine: bool, port: Option<Vec3>) {
        let at = if mine { self.to_lens(p - self.cam.pos) } else { p }; let d = if mine { self.to_lens(dir) } else { dir };
        let i = match self.barrels.iter().position(|b| b.actor == actor) { Some(i) => i, None => { if self.barrels.len() >= 32 { self.barrels.remove(0); } self.barrels.push(Barrel { actor, at, dir: d, mine, since: 9.0, burn: 0.0, heat: 0.0, acc: 0.0, shots: 0 }); self.barrels.len() - 1 } };
        let b = &mut self.barrels[i]; (b.at, b.dir, b.mine) = (at, d, mine); if b.since > 0.25 { b.burn = 0.0 } b.since = 0.0; b.heat = (b.heat + 0.03).min(1.0); b.shots = b.shots.wrapping_add(1); let odd = b.shots % 3 == 0;
        let right = dir.cross(Vec3::Y).normalize_or(Vec3::X); self.casing(port.unwrap_or(p - dir * 0.62 - Vec3::Y * 0.05), right, 0.045, hex(0xC2924E, 1.05));
        if odd { for _ in 0..self.n(1.0, p) { let v = sim::cone(&mut self.rng, dir, 0.22) * self.r(9.0, 18.0); self.spark(p, v, 0.02, 0.14, hex(0xFFC46A, 8.0), -6.0) } }
    }
    pub(crate) fn has_barrel(&self, actor: ActorId) -> bool { self.barrels.iter().any(|b| b.actor == actor) }
    pub(crate) fn move_barrel(&mut self, actor: ActorId, p: Vec3, dir: Vec3) { let (at, d) = (self.to_lens(p - self.cam.pos), self.to_lens(dir)); if let Some(b) = self.barrels.iter_mut().find(|b| b.actor == actor) { (b.at, b.dir) = if b.mine { (at, d) } else { (p, dir) } } }
    /// The barrels are let go: what is hot starts to smoke at once.
    pub(crate) fn barrel_spin(&mut self, actor: ActorId, up: bool) { if !up { if let Some(b) = self.barrels.iter_mut().find(|b| b.actor == actor) { b.since = b.since.max(HOLD); b.acc += 1.0 } } }
    fn lens(&self) -> (Vec3, Vec3, Vec3) { let f = self.view.fwd; let r = f.cross(Vec3::Y).normalize_or(Vec3::X); (r, r.cross(f), f) }
    fn to_lens(&self, v: Vec3) -> Vec3 { let (r, u, f) = self.lens(); vec3(v.dot(r), v.dot(u), v.dot(f)) }
    fn from_lens(&self, v: Vec3) -> Vec3 { let (r, u, f) = self.lens(); r * v.x + u * v.y + f * v.z }
    pub(crate) fn step_barrels(&mut self, dt: f32) {
        if self.barrels.is_empty() || dt <= 0.0 { return } let mut bs = std::mem::take(&mut self.barrels); let t = self.time;
        bs.retain_mut(|b| {
            b.since += dt; let (p, dir) = if b.mine { (self.cam.pos + self.from_lens(b.at), self.from_lens(b.dir).normalize_or(self.view.fwd)) } else { (b.at, b.dir) }; let d = self.dist(p); let hot = b.since < HOLD;
            if hot && d < 420.0 {
                b.burn += dt; let far = (d / 60.0).clamp(1.0, 3.0); let mine = if b.mine { 0.6 + 0.4 * smoothstep(1.2, 3.2, d) } else { 1.0 };
                // smooth noise, faster than the eye follows and slower than the frames, so it burns instead of blinking; it leans back a little between two bullets
                let w = |f: f32, o: f32| (t * f + o).sin(); let o = b.actor as f32 * 1.7; let beat = 1.0 - 0.28 * smoothstep(0.012, 0.07, b.since); let k = (0.82 + 0.16 * w(71.0, o) + 0.1 * w(113.0, o * 2.0)) * beat * (0.55 + 0.45 * smoothstep(0.0, 0.05, b.burn));
                let right = dir.cross(Vec3::Y).normalize_or(Vec3::X); let up = right.cross(dir); let col = hex(0xFFC060, 8.0); let l = 0.78 * k * far.min(1.6);
                self.draw(p + dir * l * 0.46, 0.25 * mine * far, spr::JET, col, 0.95, 1.0, dir * l, 0.0); self.draw(p + dir * l * 0.7, 0.36 * mine * far, spr::JET, hex(0xFF8A3A, 3.0), 0.5, 1.0, dir * l * 1.5, 0.0);
                // short tongues between the barrels, going round with them
                for i in 0..3 { let a = t * 31.0 + o + i as f32 * TAU / 3.0; let u = (dir * 0.55 + (right * a.cos() + up * a.sin()) * 0.85).normalize_or(dir); let q = l * (0.62 + 0.16 * w(90.0, i as f32 * 2.1)); self.draw(p + u * q * 0.42, 0.22 * mine * far, spr::JET, col * 0.8, 0.8, 1.0, u * q, 0.0) }
                // from behind one looks along the fire and sees only its width: a ragged star stands at the mouth and turns with the barrels
                self.draw(p + dir * 0.08, 0.92 * k * mine * far, spr::STAR_A, col, 0.85, 1.0, Vec3::ZERO, t * 31.0 + o);
                self.draw(p + dir * 0.06, 0.46 * mine * far * (0.9 + 0.2 * k), spr::GLOW_CORE, col * 0.8, 0.8 * k, 1.0, Vec3::ZERO, 0.0); self.draw(p + dir * 0.12, 0.95 * mine * far, spr::GLOW, col * 0.07, 0.5 * k, 1.0, Vec3::ZERO, 0.0);
                if d < 160.0 { self.held.push(PointLight { pos: p + dir * 0.4, radius: 4.2, color: hex(0xFFB860, 4.6) * k }) }
            }
            // thin smoke: while firing it is torn forwards and aside, afterwards it climbs from the barrels until they are cold
            if d < 90.0 && b.heat > 0.12 { b.acc += dt * if hot { 7.0 * b.heat } else { 5.0 + 11.0 * b.heat } * smoothstep(0.1, 0.35, b.heat); let c = hex(0xDAD6CE, 1.0); while b.acc >= 1.0 { b.acc -= 1.0; if self.n(1.0, p) == 0 { continue }
                let side = self.sph(); let q = if hot { let v = dir * self.r(1.5, 3.2) + side * 0.7 + Vec3::Y * 0.4; self.puff(p + dir * 0.35, v, (0.12, 0.6), 0.55, (c, c), 0.24) }
                    else { let a = 0.2 + 0.26 * b.heat; let v = Vec3::Y * self.r(0.35, 0.75) + side * 0.09; let life = self.r(0.8, 1.4); let o = p - dir * self.r(0.0, 0.22); Spawn { sprite: spr::WISP, drag: 0.8, accel: 0.35, swirl: 0.5, ..self.puff(o, v, (0.07, 0.34), life, (c, c), a) } }; self.pool.add(&q) } }
            if !hot { b.heat -= dt * 0.38 } b.heat > 0.0 || hot
        }); self.barrels = bs;
    }
    /// 0 = bare soil, sand or rock, 1 = meadow or forest floor. Without a known region it counts as half.
    fn grassy(&self, p: Vec3) -> f32 { if self.drift.is_none() && self.biome.is_none() { 0.5 } else { self.mix_at(p, self.biome.unwrap_or(Biome { forest: 0.0, meadow: 0.0, snow: 0.0, autumn: 0.0 })).green() } }
    /// The breath behind a rocket tube: a cone out of the funnel, and what it lifts off the ground. Behind the watched player stands the camera, so his goes down and aside and is gone sooner.
    pub(crate) fn back_blast(&mut self, muzzle: Vec3, dir: Vec3, mine: bool) {
        let end = muzzle - dir * 1.05; let right = dir.cross(Vec3::Y).normalize_or(Vec3::X); let k = if mine { 0.55 } else { 1.0 }; let pale = hex(0xE8E2D8, 1.0);
        let l = 1.5 * k; let jet = Spawn { pos: end - dir * l * 0.46, vel: -dir * 2.0, size: (0.5 * k, 0.3 * k), life: 0.075, col: (hex(0xFFB050, 8.0), hex(0xC04A22, 1.0)), sprite: spr::JET, additive: 1.0, soft: 0.0, fade: (0.0, 0.4), stretch: Stretch::Fixed(-dir * l), prio: Prio::High, ..Default::default() }; self.pool.add(&jet);
        for i in 0..self.n(16.0, end).max(5) { let s = if i % 2 == 0 { 1.0 } else { -1.0 }; let u = if mine { (-dir * 0.45 + right * s * self.r(0.6, 1.1) - Vec3::Y * self.r(0.25, 0.7)).normalize_or(-Vec3::Y) } else { sim::cone(&mut self.rng, -dir, 0.17) };
            let v = u * self.r(12.0, 27.0) * if mine { 0.6 } else { 1.0 }; let life = self.r(0.17, 0.3) * if mine { 0.85 } else { 1.0 }; let c = pale.lerp(hex(0xA89880, 1.0), self.r(0.1, 0.8)); let z = self.r(0.45, 1.15) * if mine { 0.7 } else { 1.0 }; let long = u * z * self.r(1.4, 2.4); let q = Spawn { delay: 0.01 * (i / 4) as f32, drag: 5.0, sprite: if i % 3 == 0 { spr::WISP } else { spr::DUST }, stretch: Stretch::Fixed(long), ..self.puff(end + u * 0.12, v, (0.16, z), life, (c, c), if mine { 0.26 } else { 0.48 }) }; self.pool.add(&q) }
        // the shoulder is about 1.45 m above the ground; higher up the blast finds nothing to lift, and the dust stays thin enough for that not to matter
        let foot = vec3(end.x, muzzle.y - 1.4, end.z); let flat = vec3(-dir.x, 0.0, -dir.z).normalize_or(-Vec3::Z); if dir.y > -0.6 { let green = self.grassy(foot);
            for _ in 0..self.n(3.0 + 11.0 * (1.0 - green), foot) { let a = self.r(-0.5, 0.5) * if mine { 1.6 } else { 1.0 }; let u = flat * a.cos() + right * a.sin(); let v = u * self.r(5.0, 12.0) + Vec3::Y * 0.12; let l = self.r(0.28, 0.5); let o = foot + u * self.r(0.3, 1.1) + Vec3::Y * 0.08; let z = self.r(0.3, 0.6); let q = Spawn { stretch: Stretch::Fixed(u * z * self.r(2.2, 3.6)), ..self.dust_of(o, v, (0.14, z), l, hex(0xC7B08A, 1.0), if mine { 0.26 } else { 0.4 }) }; self.pool.add(&q) }
            for i in 0..self.n(16.0 * green, foot) { let a = self.r(-0.6, 0.6) * if mine { 1.6 } else { 1.0 }; let u = flat * a.cos() + right * a.sin(); let v = u * self.r(4.0, 11.0) + Vec3::Y * self.r(0.3, 1.5); let o = foot + u * self.r(0.2, 1.4) + Vec3::Y * 0.1; let z = self.r(0.07, 0.13); let c = hex(if i % 3 == 0 { 0x86A83C } else { 0x9CC34E }, 1.0); let q = Spawn { drag: 2.4, accel: -6.0, ..self.chip_of(spr::GRASS_BIT, o, v, z, 0.7, c) }; self.pool.add(&q) } }
    }
    /// Air that pushes: a pale front running out over the ground and the dust, blades and leaves it takes along. No fire, no spark, no mark on the ground, because it hurts nobody.
    pub(crate) fn shockwave(&mut self, p: Vec3, r: f32) {
        let r = r.clamp(1.0, 12.0); let air = hex(0xE6F3F2, 1.0); let c = p + Vec3::Y * 0.35;
        self.flash(spr::GLOW_CORE, c, (0.5, 1.7), 0.07, air * 2.6, 0.8);
        // the front: a ring on the ground and two in the air that reach the edge together, so the reach can be read
        self.decals.anim(p, Vec3::Y, (r * 0.3, r * 2.05), 0.0, spr::RING, vec4(1.25, 1.35, 1.35, 0.62), 0.34);
        for (delay, a) in [(0.0, 0.55), (0.05, 0.3)] { let q = Spawn { pos: c, delay, size: (r * 0.25, r * 1.95), life: 0.3, col: (air * 1.5, air), alpha: a, sprite: spr::RING, additive: 0.35, soft: 0.9, ease: 2.2, fade: (0.0, 0.25), prio: Prio::High, ..Default::default() }; self.pool.add(&q) }
        let green = self.grassy(p);
        for i in 0..self.n(64.0 * (1.0 - green), p) { let a = i as f32 * 2.399 + self.r(-0.3, 0.3); let u = vec3(a.cos(), 0.0, a.sin()); let v = u * r * self.r(1.7, 3.8) + Vec3::Y * self.r(0.1, 0.7); let l = self.r(0.28, 0.6); let z = self.r(0.4, 1.3); let al = self.r(0.2, 0.44); let side = vec3(-u.z, 0.0, u.x); let long = side * z * self.r(1.2, 2.6) + Vec3::Y * self.r(-0.1, 0.2); let c = hex(0xCDBE98, 1.0) * self.r(0.86, 1.06); let q = Spawn { stretch: Stretch::Fixed(long), ..self.dust_of(p + u * 0.35 + Vec3::Y * 0.16, v, (0.3, z), l, c, al) }; self.pool.add(&q) }
        for i in 0..self.n(18.0, p) { let a = i as f32 * 2.399 + 0.6; let u = vec3(a.cos(), self.r(0.05, 0.75), a.sin()).normalize_or(Vec3::Y); let l = self.r(0.5, 1.0); let v = u * r * 3.0; let q = Spawn { pos: c + u * 0.7, vel: v, size: (0.1, 0.05), life: 0.24, col: (air * 1.2, air), alpha: 0.5, sprite: spr::VEIL, stretch: Stretch::Fixed(u * l), lit: 0.6, soft: 0.1, drag: 4.0, fade: (0.0, 0.3), ..Default::default() }; self.pool.add(&q) }
        for i in 0..self.n(18.0 + 60.0 * green, p) { let a = self.r(0.0, TAU); let v = vec3(a.cos(), 0.0, a.sin()) * r * self.r(1.0, 3.4) + Vec3::Y * self.r(0.6, 3.6); let z = self.r(0.07, 0.13); let col = hex(if i % 3 == 0 { 0x86A83C } else { 0x9CC34E }, 1.0); let q = Spawn { drag: 1.6, accel: -7.0, ..self.chip_of(if i % 4 == 0 { spr::LEAF_B } else { spr::GRASS_BIT }, p + Vec3::Y * 0.12, v, z, 1.1, col) }; self.pool.add(&q) }
    }
}
