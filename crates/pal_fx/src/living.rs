//! What furniture is full of: the second layer when something in a house breaks. The parts themselves are meshes (`Fx::shatter`), the dust is
//! `object_destroyed`; this adds the one thing that tells you what it was: loose pages, stuffing, glass, water, stalks.
use crate::{sim::*, *};
use pal_core::living::{BreakKind, LivingEvent};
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
            _ => {}
        }
    }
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
