//! What furniture is full of: the second layer when something in a house breaks. The parts themselves are meshes (`Fx::shatter`), the dust is
//! `object_destroyed`; this adds the one thing that tells you what it was: loose pages, stuffing, glass, water, stalks.
use crate::{sim::*, *};
use pal_core::living::{BreakKind, LivingEvent, LooseKind};
use std::f32::consts::TAU;

impl Fx {
    /// Call for every `LivingEvent`, like `event` for a `GameEvent`.
    pub fn living(&mut self, e: &LivingEvent, cam: &Camera) {
        self.cam = *cam; self.view = View::new(cam);
        match *e {
            LivingEvent::Broke { what, pos, half, .. } => if ok(pos) && ok(half) { self.contents(what, pos, half.abs().min(Vec3::splat(3.0))) },
            // a door run open slams against its stop: the dust that sat on the frame
            LivingEvent::DoorStop { pos, loud, .. } => if ok(pos) && loud > 0.7 && self.dist(pos) < 30.0 { for _ in 0..self.n(4.0, pos) { let v = self.sph() * 0.5; let o = vec3(self.r(-0.4, 0.4), self.r(0.2, 1.0), self.r(-0.4, 0.4)); self.dust(pos + o, v, (0.08, 0.4), 0.6, hex(0xCFC6B4, 1.0), 0.3) } },
            LivingEvent::TreeCrack { object, pos, dir, radius, .. } => if ok(pos) && ok(dir) && radius.is_finite() { self.tree_crack(object, pos, dir, radius) },
            LivingEvent::TreeFall { pos, dir, height, .. } => if ok(pos) && ok(dir) && height.is_finite() { self.tree_fall(pos, dir, height) },
            LivingEvent::TreeDown { from, to, crown, speed, surface, leaf, .. } => if ok(from) && ok(to) && crown.is_finite() && speed.is_finite() { self.tree_down(from, to, crown, speed, surface, leaf) },
            LivingEvent::TreeBreak { from, to, crown, leaf, .. } => if ok(from) && ok(to) && crown.is_finite() { self.tree_break(from, to, crown, leaf) },
            LivingEvent::BirdHit { pos, dir, .. } => if ok(pos) && ok(dir) { self.feathers(pos, dir) },
            LivingEvent::LampOut { pos, .. } => if ok(pos) { self.lamp_out(pos) },
            LivingEvent::Goal { pos, .. } => if ok(pos) { self.goal(pos) },
            LivingEvent::Mown { pos, dir, wide, .. } => if ok(pos) && ok(dir) && wide.is_finite() { self.chaff(pos, dir, wide.clamp(0.5, 6.0)) },
            LivingEvent::Crumbled { pos, .. } => if ok(pos) { self.crumble(pos) },
            LivingEvent::Knocked { what, pos, speed, .. } => if ok(pos) && speed > 4.0 && what != LooseKind::BeachBall { self.scuff(pos - Vec3::Y * 0.1, 5.0) },
            LivingEvent::Bounced { pos, speed, .. } => if ok(pos) && speed > 3.0 { self.scuff(pos - Vec3::Y * 0.1, 3.0) },
            _ => {}
        }
    }
    /// A bird is gone in a puff of down; long feathers rock to the ground after it. White, a few slate and ink like the wings. Never blood.
    fn feathers(&mut self, p: Vec3, dir: Vec3) {
        if self.dist(p) > 140.0 { return } let push = dir.clamp_length_max(1.0);
        // birds sit on roofs, so most are hit from far away: down and feathers grow a little with the distance, or nobody sees them
        let far = (self.dist(p) / 12.0).clamp(1.0, 2.2);
        for _ in 0..self.n(11.0, p).max(7) { let v = self.sph() * 1.7 + push * 1.2; let s = Spawn { lit: 1.0, ..self.puff(p, v, (0.24 * far, 0.95 * far), 0.75, (hex(0xFFFAF0, 1.15), hex(0xE6E8EC, 1.0)), 0.85) }; self.pool.add(&s) }
        for i in 0..self.n(48.0, p).max(30) {
            let long = i % 3 == 0; let v = self.sph() * self.r(0.8, if long { 3.2 } else { 2.2 }) + push * self.r(0.5, 3.4) + Vec3::Y * self.r(0.2, 1.4); let z = far * if long { self.r(0.10, 0.17) } else { self.r(0.045, 0.085) };
            let c = hex(*self.rng.pick(&[0xF6F1E6u32, 0xF6F1E6, 0xF6F1E6, 0xE9E2D4, 0x7D8EA5, 0x2F3850]), 1.0) * self.r(0.92, 1.05); let life = if long { self.r(2.2, 4.0) } else { self.r(1.2, 2.4) };
            let s = Spawn { pos: p + self.sph() * 0.09, vel: v, size: (z, z), life, col: (c, c), sprite: if long { spr::LEAF_B } else { spr::SNOW_CLUMP }, rot: self.r(0.0, TAU), spin: self.r(-3.5, 3.5), lit: 1.0, soft: 0.0, fade: (0.0, 0.8), drag: 3.4, accel: -3.0, swirl: 1.1, wind: 0.2, hit: Hit::Bounce(0.0), ..Default::default() }; self.pool.add(&s)
        }
    }
    /// Wheat goes into a harvester, four times a second: broken stalks jump at the reel, chaff and dust blow out behind the machine and drift off.
    fn chaff(&mut self, p: Vec3, dir: Vec3, wide: f32) {
        if self.dist(p) > 160.0 { return } let side = dir.cross(Vec3::Y).normalize_or(Vec3::X); let gold = hex(0xE6C56C, 1.0);
        for _ in 0..self.n(16.0, p) { let q = p + side * self.r(-wide, wide) - Vec3::Y * self.r(0.0, 0.5); let v = dir * self.r(-0.4, 1.0) + Vec3::Y * self.r(1.6, 3.4) + self.sph() * 0.6; let (z, l, k) = (self.r(0.08, 0.17), self.r(0.7, 1.4), self.r(0.85, 1.1)); self.leaf_as(spr::LEAF_B, q, v, z, l, gold * k) }
        for _ in 0..self.n(5.0, p) { let q = p + side * self.r(-wide, wide) - Vec3::Y * 0.2; self.dust(q, -dir * 0.6 + Vec3::Y * 0.9, (0.6, 2.3), 1.8, hex(0xD2AE66, 1.0), 0.38) }
        let back = p - dir * 9.0 + Vec3::Y * 0.9; for _ in 0..self.n(15.0, p) { let v = -dir * self.r(1.4, 3.0) + Vec3::Y * self.r(0.0, 0.9) + side * self.r(-0.9, 0.9); let (z, l) = (self.r(0.07, 0.15), self.r(1.2, 2.6)); self.leaf_as(spr::LEAF_B, back, v, z, l, gold * 1.05) }
        /* the colour of straw, not of steam */ for _ in 0..self.n(4.5, p) { let v = -dir * self.r(1.2, 2.4) + side * self.r(-0.7, 0.7) + Vec3::Y * self.r(0.0, 0.4); self.dust(back, v, (0.8, 3.4), 2.8, hex(0xCFA75A, 1.0), 0.42) }
    }
    /// A ball in the net: a handful of paper goes up.
    fn goal(&mut self, p: Vec3) { if self.dist(p) > 80.0 { return } for i in 0..self.n(30.0, p) { let v = Vec3::Y * self.r(2.0, 5.0) + self.sph() * 1.8; let (z, l) = (self.r(0.03, 0.06), self.r(0.9, 1.7)); self.chip(spr::STONE_CHIP, p, v, z, l, hex([0xE8603C, 0xE8B03C, 0x2B9A98, 0xF1EADB][i % 4], 1.0)) } }
    /// A sand castle falls apart: lumps roll out, dry sand hangs in the air for a moment.
    /// A bulb goes: one white flash, a handful of sparks that fall, splinters of glass and a wisp of smoke.
    fn lamp_out(&mut self, p: Vec3) {
        if self.dist(p) > 80.0 { return } self.lights.add(p, 5.0, hex(0xFFF0C8, 6.0), 0.09);
        for _ in 0..self.n(12.0, p) { let v = self.sph() * 2.6 + Vec3::Y * 0.8; let (z, l) = (self.r(0.02, 0.045), self.r(0.35, 0.9)); self.chip(spr::EMBER, p, v, z, l, hex(0xFFC46A, 5.0)) }
        for _ in 0..self.n(9.0, p) { let v = self.sph() * 1.6; let (z, l) = (self.r(0.02, 0.05), self.r(0.5, 1.0)); self.chip(spr::STONE_CHIP, p, v, z, l, hex(0xDDEBEA, 1.0)) }
        for _ in 0..self.n(3.0, p) { let v = Vec3::Y * 0.4 + self.sph() * 0.15; self.dust(p, v, (0.08, 0.4), 1.1, hex(0xC9C6C0, 1.0), 0.3) }
    }
    fn crumble(&mut self, p: Vec3) {
        if self.dist(p) > 60.0 { return } let c = hex(0xE2C48E, 1.0);
        for _ in 0..self.n(22.0, p) { let (o, v) = self.from_box(vec3(0.35, 0.2, 0.35), 1.8, 2.1); let (z, l) = (self.r(0.02, 0.07), self.r(0.5, 1.0)); let k = self.r(0.85, 1.05); self.chip(spr::STONE_CHIP, p + o, v, z, l, c * k) }
        for _ in 0..self.n(6.0, p) { let v = self.sph() * 0.7 + Vec3::Y * 0.5; self.dust(p, v, (0.2, 0.8), 0.9, c, 0.35) }
    }
    fn scuff(&mut self, p: Vec3, n: f32) { if self.dist(p) > 30.0 { return } for _ in 0..self.n(n, p) { let v = self.sph() * 0.5 + Vec3::Y * 0.4; self.dust(p, v, (0.06, 0.28), 0.5, hex(0xD9C6A2, 1.0), 0.28) } }
    fn contents(&mut self, what: BreakKind, p: Vec3, h: Vec3) {
        let d = self.dist(p); if d > 70.0 { return }
        match what {
            BreakKind::Books => for _ in 0..self.n(11.0, p) {
                // pages: thrown up, then they rock down on the air
                let (o, v) = self.from_box(h, 1.2, 2.6); let z = self.r(0.13, 0.2); let c = hex(0xF3EBD6, 1.0) * self.r(0.86, 1.04); let life = self.r(1.8, 3.0);
                let s = Spawn { pos: p + o, vel: v, size: (z, z), life, col: (c, c), sprite: spr::FABRIC, rot: self.r(0.0, TAU), spin: self.r(-3.0, 3.0), lit: 1.0, soft: 0.0, fade: (0.0, 0.85), drag: 2.6, accel: -2.6, swirl: 1.5, hit: Hit::Bounce(0.0), ..Default::default() }; self.pool.add(&s)
            },
            BreakKind::Cushion => for i in 0..self.n(16.0, p) {
                let (o, v) = self.from_box(h, 1.0, 2.2); let z = self.r(0.05, 0.13); let c = hex(0xF4EFE4, 1.0) * self.r(0.9, 1.05); let life = self.r(0.9, 1.9);
                let s = Spawn { pos: p + o, vel: v, size: (z, z * 1.15), life, col: (c, c), sprite: if i % 4 == 0 { spr::FABRIC } else { spr::SNOW_CLUMP }, rot: self.r(0.0, TAU), spin: self.r(-1.5, 1.5), lit: 1.0, soft: 0.0, fade: (0.0, 0.7), drag: 3.0, accel: -2.2, swirl: 0.8, hit: Hit::Bounce(0.0), ..Default::default() }; self.pool.add(&s)
            },
            BreakKind::Screen => { self.glass(p, h, 12.0); self.crackle(p, 9.0) }
            BreakKind::Lamp => { self.glass(p + Vec3::Y * h.y * 0.6, h * 0.5, 7.0); self.lights.add(p + Vec3::Y * h.y * 0.6, 3.0, hex(0xFFE2A8, 3.0), 0.09) }
            BreakKind::Appliance => { self.crackle(p, 11.0); for i in 0..4 { let v = vec3(self.r(-0.3, 0.3), 2.4, self.r(-0.3, 0.3)); let s = Spawn { delay: i as f32 * 0.09, ..self.puff(p + Vec3::Y * h.y * 0.5, v, (0.08, 0.5), 0.6, (Vec3::ONE, Vec3::ONE), 0.35) }; self.pool.add(&s) } }
            BreakKind::Crockery => for _ in 0..self.n(14.0, p) { let (o, v) = self.from_box(h, 1.4, 2.4); let (z, l) = (self.r(0.025, 0.07), self.r(0.7, 1.3)); let c = *self.rng.pick(&[0xF2EEE6u32, 0xF2EEE6, 0x9EC4CF]); self.chip(spr::STONE_CHIP, p + o, v, z, l, hex(c, 1.15)) },
            BreakKind::Straw => for _ in 0..self.n(20.0, p) {
                let (o, v) = self.from_box(h, 1.4, 2.8); let z = self.r(0.08, 0.17); let c = hex(0xE6C66A, 1.0) * self.r(0.8, 1.1); let life = self.r(0.8, 1.6);
                let s = Spawn { accel: -5.0, drag: 2.4, swirl: 0.6, ..self.chip_of(spr::GRASS_BIT, p + o, v, z, life, c) }; self.pool.add(&s)
            },
            // a broken pipe: it stands up strong and sinks to a dribble in three seconds, with a wet patch that stays a while
            BreakKind::Plumbing => {
                let q = p - Vec3::Y * h.y * 0.6; let c = hex(0xDDF3F5, 1.1);
                for i in 0..9 { let t = i as f32 / 9.0; let l = (0.85 - 0.6 * t) * self.r(0.85, 1.1); let lean = vec3(self.r(-0.14, 0.14), 1.0, self.r(-0.14, 0.14)); let s = Spawn { pos: q, delay: t * 2.8, size: (0.16, 0.34 - 0.1 * t), life: 0.5, col: (c, c), alpha: 0.75, sprite: spr::SPLASH, lit: 1.0, ease: 2.5, fade: (0.12, 0.45), soft: 0.05, stretch: Stretch::Anchored(lean * l, 0.5, 1.0), ..Default::default() }; self.pool.add(&s) }
                for i in 0..self.n(80.0, p) {
                    let t = (i as f32 / 80.0).powf(1.3); let k = 1.0 - 0.8 * t; let v = vec3(self.r(-0.8, 0.8), self.r(3.0, 4.4) * k, self.r(-0.8, 0.8)); let z = self.r(0.03, 0.065);
                    let s = Spawn { pos: q, vel: v, delay: t * 3.0, size: (z, z * 0.8), life: 1.0, col: (c, c), alpha: 0.9, sprite: spr::DROPLET, lit: 1.0, soft: 0.0, accel: -9.8, stretch: Stretch::Vel(0.05, z, z * 6.0), hit: Hit::Die, floor: p.y - h.y, ..Default::default() }; self.pool.add(&s)
                }
                self.decals.add(p - Vec3::Y * h.y, Vec3::Y, 1.7, 0.0, spr::GLOW, vec4(0.1, 0.12, 0.14, 0.4), 9.0)
            }
            BreakKind::Timber | BreakKind::Goods | BreakKind::Tin => {}
        }
    }
    /// A point in the box and a speed that leads out of it and up.
    fn from_box(&mut self, h: Vec3, out: f32, up: f32) -> (Vec3, Vec3) { let u = vec3(self.r(-1.0, 1.0), self.r(-0.6, 1.0), self.r(-1.0, 1.0)); let v = vec3(u.x, 0.0, u.z) * out * self.r(0.5, 1.4) + Vec3::Y * up * self.r(0.4, 1.2); (u * h * 0.8, v) }
    fn glass(&mut self, p: Vec3, h: Vec3, n: f32) { for _ in 0..self.n(n, p) { let (o, v) = self.from_box(h, 1.6, 2.4); let (z, l) = (self.r(0.03, 0.09), self.r(0.6, 1.1)); self.chip(spr::GLASS_SHARD, p + o, v, z, l, Vec3::ONE * 1.2) } }
    fn crackle(&mut self, p: Vec3, n: f32) { self.lights.add(p, 3.4, hex(0x9FD8FF, 4.0), 0.12); for _ in 0..self.n(n, p) { let v = (self.sph() + Vec3::Y * 0.6) * self.r(1.5, 4.5); self.spark(p, v, 0.022, 0.35, hex(0xBFE6FF, 7.0), -11.0) } }
}
