//! The fire on top of a tower: a landmark that is read from the other end of the island, and that somebody may stand beside.
use crate::{sim::*, *};
use pal_core::math::{lerp, smoothstep};
use std::f32::consts::TAU;

/// Middle of the ring the outer tongues stand on, metres; height of the tallest one in the middle and of the lowest at the rim.
const RING: f32 = 1.45; const TALL: f32 = 5.0; const LOW: f32 = 2.5;
/// Pieces a second near by; far away half of them, a little larger.
pub(crate) const RATE: f32 = 30.0;

impl Fx {
    /// One picture of it. `p` = middle of the fire bed, `n` = pieces that are due (`RATE` a second), `f` = 0 to 1. The smoke leaves above the tips, so whoever stands at the fire bed has none in his face.
    pub(crate) fn beacon(&mut self, p: Vec3, f: f32, t: f32, d: f32, n: usize) {
        if d > 1500.0 { return } let up = Vec3::Y; let wind = self.wind; let beat = 1.0 + 0.10 * (t * 5.3).sin() + 0.07 * (t * 13.0 + 1.0).sin() + 0.05 * (t * 23.0).sin(); let away = smoothstep(60.0, 260.0, d);
        if d < 260.0 { self.held.push(PointLight { pos: p + up * 2.2 + vec3((t * 3.1).sin() * 0.3, 0.0, (t * 2.7).cos() * 0.3), radius: 22.0, color: hex(0xFF8E42, 9.0) * f * beat * (1.0 - smoothstep(200.0, 260.0, d)) }) }
        // the glow says "fire" long after the tongues have become a few pixels
        self.draw(p + up * 2.0, (9.0f32).max(d * 0.03), spr::GLOW, hex(0xFF7A30, 0.9), 0.36 * f * beat, 0.95, Vec3::ZERO, 0.0); self.draw(p + up * 0.7, 5.2, spr::GLOW, hex(0xFFB060, 2.2), 0.55 * f * beat, 0.8, Vec3::ZERO, 0.0);
        for _ in 0..n {
            if away < 0.5 || self.rng.chance(0.6) {
                // the outer ones low and red, the inner ones tall and bright; all lean the way the tower's fire always has
                let u = self.r(0.0, 1.0).sqrt(); let g = self.r(0.0, TAU); let o = vec3(g.cos(), 0.0, g.sin()) * u * RING; let lick = 0.78 + 0.22 * (t * 2.1 + g * 2.0).sin(); let h = lerp(TALL, LOW, u) * self.r(0.8, 1.12) * lick * (1.0 + 0.12 * away); let w = h * self.r(0.36, 0.48);
                let life = self.r(0.5, 0.75); let lean = up - o * (0.30 / RING) + vec3(0.18, 0.0, 0.0) + wind * 0.05 + vec3((t * 1.7 + g).sin(), 0.0, (t * 1.4 - g).cos()) * 0.07; let one = self.rng.chance(0.5);
                let s = Spawn { pos: p + o - up * 0.15, vel: up * 0.9 + wind * 0.15, size: (w, w * 0.5), life, col: (vec3(1.8, 1.15, 0.5).lerp(vec3(1.65, 0.72, 0.26), u), hex(0xFF8A48, 1.25).lerp(hex(0xB83A1C, 1.0), u)), alpha: f, sprite: if one { spr::FLAME_A } else { spr::FLAME_B }, additive: 0.06, fade: (0.18, 0.45), soft: 0.2, stretch: Stretch::Anchored(lean * h, 0.5, 1.2), ..Default::default() }; self.pool.add(&s);
            }
            // tips that tear off, and sparks that race up between them
            if d < 220.0 && self.rng.chance(0.14) { let g = self.r(0.0, TAU); let z = self.r(0.4, 0.75); let v = up * self.r(3.6, 5.4) + wind * 0.5; let e = self.r(3.0, 4.4); let life = self.r(0.3, 0.5); let one = self.rng.chance(0.5);
                let s = Spawn { pos: p + vec3(g.cos() * 0.35 + 0.5, e, g.sin() * 0.35), vel: v, size: (z, z * 0.3), life, col: (vec3(1.65, 0.95, 0.4), hex(0xFF8A48, 1.0)), alpha: f, sprite: if one { spr::FLAME_A } else { spr::FLAME_B }, additive: 0.25, fade: (0.1, 0.35), soft: 0.05, stretch: Stretch::Fixed((up + wind * 0.1) * z * 1.7), swirl: 0.8, ..Default::default() }; self.pool.add(&s) }
            if d < 160.0 && self.rng.chance(0.22) { let o = self.rng.in_disc() * RING; let v = up * self.r(3.0, 6.5) + wind * 0.6 + self.sph() * 0.8; let life = self.r(1.2, 2.8); let s = Spawn { accel: 0.6, drag: 0.4, wind: 0.9, swirl: 1.8, hit: Hit::None, prio: Prio::Ambient, ..Self::spark_of(p + vec3(o.x, 1.4, o.y), v, 0.045, life, hex(0xFFA54A, 6.5), 0.5) }; self.pool.add(&s) }
            // the column: tall wisps, each reaching over the one before it, narrow over the tips and nearly gone sixty metres up
            if d < 1100.0 && self.rng.chance(0.07) { let o = self.rng.in_disc() * 0.5; let rise = self.r(3.0, 3.6); let life = self.r(11.0, 14.0); let k = self.r(0.9, 1.2);
                let s = Spawn { ease: 1.0, drag: 0.03, accel: 0.02, wind: 0.6, swirl: 0.3, fade: (0.08, 0.25), soft: 0.5, rot: 0.0, spin: 0.0, stretch: Stretch::Fixed(up * 6.5 + wind * 0.6), ..self.puff(p + vec3(o.x + 0.8, TALL + 0.4, o.y), up * rise + wind * 0.5, (1.3 * k, 6.0 * k), life, (hex(0xB8A69A, 1.0), hex(0xE6E3E4, 1.0)), 0.30 * f) }; self.pool.add(&s) }
        }
    }
}
