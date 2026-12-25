//! Knocked down, not out: a hand flare lies beside him and its thin smoke tells it from afar. While a mate helps, a chalk ring closes round both, and it opens outwards when he stands again.
use crate::{sim::*, *};
use pal_core::math::{self, smoothstep};
use std::f32::consts::TAU;

/// Half a circle of coral means "half way up".
const RING: f32 = 0.95; const PARTS: usize = 30;
impl Fx {
    /// The moment he goes down (`p` = feet): his knees and hands hit the ground, and a short coral ring runs out. Small beside an elimination: no crest, no light over the head.
    pub fn went_down(&mut self, p: Vec3) {
        if !ok(p) { return } self.decals.anim(p, Vec3::Y, (0.5, 3.2), 0.0, spr::RING, hex(CORAL_AIR, 1.0).extend(0.85), 0.45);
        for i in 0..self.n(12.0, p) { let a = i as f32 * 2.4; let o = vec3(a.cos(), 0.0, a.sin()); let c = hex(0xB9A88C, 1.0); let v = o * self.r(0.8, 1.8) + Vec3::Y * self.r(0.1, 0.4); let l = self.r(0.4, 0.7); let s = Spawn { drag: 3.0, fade: (0.1, 0.4), ..self.puff(p + o * 0.35 + Vec3::Y * 0.1, v, (0.2, 0.65), l, (c, c), 0.34) }; self.pool.add(&s) }
        let st = Spawn { pos: p + self.beside(p) + Vec3::Y * 0.12, size: (0.55, 0.2), life: 0.12, col: (hex(0xFFD9B0, 3.0), hex(CORAL, 2.4)), sprite: spr::STAR_B, additive: 0.8, fade: (0.0, 0.3), prio: Prio::High, ..Default::default() }; self.pool.add(&st);
    }
    /// A fallen player leaves: once, when his body begins to fade. Cell light comes out of the whole figure at the same moment (`body` = his joints, lying), rises a little and is gone within a second.
    pub fn body_gone(&mut self, body: &[Vec3]) {
        let body: Vec<Vec3> = body.iter().copied().filter(|p| ok(*p)).collect(); let Some(first) = body.first().copied() else { return }; if self.dist(first) > 160.0 { return } let mid = body.iter().sum::<Vec3>() / body.len() as f32; let (light, pale) = (hex(AQUA, 2.6), hex(CHALK, 1.8));
        for p in &body {
            for _ in 0..self.n(5.0, *p) { let o = self.sph() * 0.16; let v = o * 2.0 + Vec3::Y * self.r(0.5, 1.6); let z = self.r(0.05, 0.10); let l = self.r(0.4, 0.7); let late = self.r(0.0, 0.2); let c = if self.rng.chance(0.65) { light } else { pale };
                let q = Spawn { pos: *p + o + Vec3::Y * 0.06, vel: v, delay: late, size: (z, z * 0.3), life: l, col: (c, c * 0.7), sprite: spr::GLOW_CORE, additive: 0.8, soft: 0.0, drag: 1.6, swirl: 0.9, wind: 0.4, fade: (0.05, 0.5), prio: Prio::High, ..Default::default() }; self.pool.add(&q) }
            let q = Spawn { pos: *p + Vec3::Y * 0.08, size: (0.35, 0.6), life: 0.4, col: (hex(AQUA, 1.3), hex(AQUA, 0.9)), alpha: 0.28, sprite: spr::GLOW, additive: 0.85, soft: 0.15, fade: (0.25, 0.6), prio: Prio::High, ..Default::default() }; self.pool.add(&q)
        }
        self.lights.add(mid + Vec3::Y * 0.5, 3.2, hex(AQUA, 1.6), 0.4);
    }
    /// He stands again (`p` = feet): the ring opens, cream and coral stakes rise once, 0.7 s in all.
    pub fn helped_up(&mut self, p: Vec3) {
        if !ok(p) { return } self.decals.anim(p, Vec3::Y, (1.9, 4.2), 0.0, spr::RING, hex(0xF6E8CF, 1.1).extend(0.9), 0.5); self.lights.add(p + Vec3::Y, 3.0, hex(CORAL, 2.0), 0.35);
        for i in 0..self.n(16.0, p) { let a = i as f32 * TAU / 16.0; let o = vec3(a.cos(), 0.0, a.sin()); let z = self.r(0.12, 0.2); let c = if i % 2 == 0 { hex(CORAL_AIR, 1.15) } else { hex(0xF6E8CF, 1.2) }; let v = o * self.r(0.5, 0.9) + Vec3::Y * self.r(1.3, 2.3); let t = self.r(-0.12, 0.12);
            let s = Spawn { pos: p + o * RING * 0.8 + Vec3::Y * 0.15, vel: v, delay: 0.01 * i as f32, size: (z, z * 0.5), life: 0.6, col: (c, c), sprite: spr::STAKE, rot: t, additive: 0.1, fade: (0.1, 0.5), drag: 1.4, soft: 0.05, ..Default::default() }; self.pool.add(&s) }
    }
    /// The flare lies at the same place for the same spot, never under him.
    fn beside(&self, p: Vec3) -> Vec3 { let a = (p.x * 0.7 + p.z * 1.3).sin() * 0.6; vec3(a.cos(), 0.0, a.sin()) * 0.75 }
    /// One picture of somebody who is down: `f` how far it has faded in, `n` new wisps in this picture. Returns nothing; `left` runs from 1 to 0, `done` is the share of the help, if a mate is there.
    pub(crate) fn lies(&mut self, p: Vec3, f: f32, t: f32, left: f32, done: Option<f32>, wisps: usize, ground: &dyn Fn(f32, f32) -> f32) {
        let d = self.dist(p); if d > 160.0 { return } let floor = |q: Vec3| { let g = ground(q.x, q.z); vec3(q.x, if (g - p.y).abs() < 0.6 { g } else { p.y }, q.z) }; let left = left.clamp(0.0, 1.0);
        // the flare burns lower and beats faster the less he has left
        let beat = 0.72 + 0.28 * (t * math::lerp(13.0, 5.0, left)).sin(); let k = f * beat * (0.55 + 0.45 * left); let at = floor(p + self.beside(p)) + Vec3::Y * 0.09; let big = (d / 18.0).clamp(1.0, 2.4);
        self.draw(at, 0.55 * big, spr::GLOW, hex(CORAL, 2.2), k * 0.8, 0.95, Vec3::ZERO, 0.0); self.draw(at, 0.15 * big, spr::GLOW_CORE, hex(0xFFE2C0, 4.0), k, 1.0, Vec3::ZERO, 0.0); if d < 45.0 { self.held.push(PointLight { pos: at + Vec3::Y * 0.25, radius: 2.8, color: hex(CORAL_AIR, 1.6) * k }) }
        // a thread, not a cloud: it must not hide him or whoever comes for him
        for _ in 0..wisps { let c = hex(0xF08468, 1.0); let v = Vec3::Y * self.r(1.2, 1.32) + self.sph() * 0.05; /* all at nearly the same speed: one thread without gaps */ let l = self.r(1.5, 2.1); let s = Spawn { wind: 0.7, drag: 0.35, fade: (0.12, 0.35), swirl: 0.2, prio: Prio::High, ..self.puff(at + Vec3::Y * 0.1, v, (0.11 * big, 0.42 * big), l, (c, c.lerp(Vec3::ONE, 0.45)), 0.55) }; self.pool.add(&s) }
        let Some(done) = done.map(|x| x.clamp(0.0, 1.0)) else { return }; if d > 60.0 { return }
        let w = (d * 0.006).clamp(0.05, 0.14); let step = TAU / PARTS as f32; let l = RING * step; let q = |a: f32| p + vec3(a.sin(), 0.0, -a.cos()) * RING;
        for i in 0..PARTS { let a = (i as f32 + 0.5) * step; let on = smoothstep(i as f32, i as f32 + 1.0, done * PARTS as f32); let c = floor(q(a)) + Vec3::Y * 0.07; let dir = vec3(a.cos(), 0.0, a.sin());
            let (col, al) = (hex(0xF6E8CF, 1.0).lerp(hex(CORAL_AIR, 1.25), on), 0.22 + 0.73 * on); self.thread(c - dir * l * 0.5, c + dir * l * 0.5, w, col, al * f, 0.0, 0.0) }
    }
}
