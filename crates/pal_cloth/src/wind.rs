//! Ambient wind: a steady direction with slow gusts, and eddies that travel with the air so they run along a cloth instead of shaking it.
use glam::*;

#[derive(Clone, Copy, Debug)]
pub struct Wind { /// world-space mean velocity, m/s
    pub mean: Vec3, /// 0 = steady, 1 = gusts from calm to double
    pub gust: f32 }
/// The prevailing westerly from the art bible: a light breeze toward +X.
impl Default for Wind { fn default() -> Self { Wind { mean: vec3(2.6, 0.0, 0.7), gust: 0.7 } } }
impl Wind {
    pub const CALM: Wind = Wind { mean: Vec3::ZERO, gust: 0.0 };
    /// Air velocity at a world position. Gust fronts cross the map at the wind's own speed, so flags along a street answer one after another.
    pub fn at(&self, p: Vec3, time: f32) -> Vec3 {
        let s = self.mean.length(); if !(s > 1e-3 && s.is_finite() && p.is_finite() && time.is_finite()) { return Vec3::ZERO }
        let d = self.mean / s; let q = time - p.dot(d) / s.max(1.0);
        let g = 0.55 * (q * 0.61).sin() + 0.30 * (q * 1.37 + 1.3).sin() + 0.15 * (q * 2.9 + 4.0).sin(); let turn = 0.28 * (q * 0.43 + 2.0).sin() + 0.12 * (q * 1.1).sin();
        Quat::from_rotation_y(turn * self.gust) * self.mean * (1.0 + g * self.gust).max(0.05)
    }
}
/// The part of an airflow that reaches the cloth: honest up to a sprint, then levelling off so a 50 m/s dive streams instead of exploding.
pub fn soften(u: Vec3) -> Vec3 { let s = u.length(); if !s.is_finite() { return Vec3::ZERO } if s <= 7.0 { return u } u * ((7.0 + 7.0 * (1.0 - (-(s - 7.0) / 14.0).exp())) / s) }
/// Eddies: three travelling waves with unrelated periods, zero mean, about unit amplitude.
pub(crate) fn eddy(p: Vec3A, along: Vec3A, speed: f32, t: f32) -> Vec3A {
    let s = p.dot(along) * 7.5 - t * (1.6 + speed * 1.15); let (a, b, c) = (s + p.y * 2.3, s * 1.73 + p.x * 4.1 + 1.9, s * 0.51 - p.z * 3.7 + 4.2);
    let (sa, sb, sc) = (a.sin(), b.sin(), c.sin()); vec3a(0.5 * sb + 0.6 * sc, 0.35 * sa - 0.3 * sb, 0.6 * sa + 0.45 * sc)
}

/// How a small flag or a tail of hair in a breeze goes up and down and to and fro, each about -1..1. Three beats that never meet again make a gust, not
/// a pendulum; there is always one of them moving.
pub fn flutter(time: f32) -> (f32, f32) {
    let rise = 0.50 * (time * 4.7).sin() + 0.32 * (time * 7.9 + 1.3).sin() + 0.18 * (time * 2.3 + 4.0).sin();
    let sway = 0.50 * (time * 4.1 + 0.7).sin() + 0.30 * (time * 6.7 + 2.9).sin() + 0.20 * (time * 1.9).sin();
    (rise, sway)
}
