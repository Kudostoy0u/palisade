//! Tension folds: cloth hangs from, bunches at or fans out of points of strain. All in unrolled limb space (metres), positive = raised.
use super::sculpt::bump;
use pal_core::math::{noise3, smoothstep};
use pal_core::*;
use std::f32::consts::{PI, TAU};

/// Periodic fold profile (period 1): full round crest, narrow valley. Zero mean, about -0.62..0.38.
pub fn ridge(x: f32) -> f32 { let s = (x * PI).sin(); (s * s + 0.012).sqrt().powf(0.80) - 0.66 }
fn n(p: Vec2, f: f32, seed: u32) -> f32 { noise3(vec3(p.x * f, p.y * f, seed as f32 * 3.7), seed) }
fn wrapd(x: f32, wrap: f32) -> f32 { x - wrap * (x / wrap).round() }

/// Folds radiating from a strain point: `dir` is the direction they run, `spread` the half angle, `len` how far they carry, `n` how many.
#[derive(Clone, Copy)]
pub struct Fan { pub at: Vec2, pub dir: Vec2, pub spread: f32, pub len: f32, pub n: f32, pub h: f32, pub seed: u32 }
impl Fan {
    pub fn at(&self, uv: Vec2, wrap: f32) -> f32 {
        let q = vec2(wrapd(uv.x - self.at.x, wrap), uv.y - self.at.y); let r = q.length(); if r > self.len { return 0.0 }
        let d = self.dir.normalize_or(Vec2::Y); let a = d.perp_dot(q).atan2(d.dot(q)); let t = a / self.spread; if t.abs() > 1.0 { return 0.0 }
        let k = r / self.len; let env = smoothstep(0.02, 0.20, k) * (1.0 - k).powf(0.8) * (1.0 - t * t).powf(0.6);
        // every fold has its own reach, so the ends never line up
        let ph = t * self.n * 0.5 + 0.22 * n(uv, 16.0, self.seed) + 0.25 * k; let own = 0.70 + 0.45 * noise3(vec3(ph.floor() * 1.7, 0.0, 0.5), self.seed + 9);
        self.h * env * own * ridge(ph) * 1.6
    }
}
/// Compression folds round a tube (sleeve over a cuff, trouser over a gaiter): zigzag rings that break into diamonds.
#[derive(Clone, Copy)]
pub struct Buckle { pub y0: f32, pub y1: f32, pub pitch: f32, /// corners per turn
    pub corners: f32, pub zig: f32, pub h: f32, pub phase: f32, pub seed: u32 }
impl Buckle {
    pub fn at(&self, uv: Vec2, wrap: f32) -> f32 {
        let t = (uv.y - self.y0) / (self.y1 - self.y0); if !(0.0..=1.0).contains(&t) { return 0.0 }
        let env = smoothstep(0.0, 0.45, t) * smoothstep(1.0, 0.86, t); let th = uv.x / wrap * TAU + self.phase;
        let tri = (th * self.corners * 0.5).sin().asin() / (PI * 0.5); let ph = (uv.y + self.zig * tri) / self.pitch + 0.35 * n(uv, 11.0, self.seed);
        let brk = 0.55 + 0.45 * (th * self.corners * 0.5 + PI * ph.floor()).cos(); self.h * env * brk * ridge(ph) * 1.6
    }
}
/// Hanging flutes: `cnt` per turn, deeper towards the free edge (`t` 0 at the pin, 1 at the hem).
pub fn flutes(th: f32, t: f32, cnt: f32, h: f32, seed: u32) -> f32 { let w = th * cnt / TAU + 0.45 * noise3(vec3(th.cos() * 1.6, th.sin() * 1.6, 0.4 * t), seed); h * t.clamp(0.0, 1.2).powf(0.8) * (w * TAU).sin() }
/// Stitched seam: a groove with the cloth puckering either side. `d` = distance across, `u` = along.
pub fn seam(d: f32, u: f32, depth: f32) -> f32 { -depth * bump(d, 0.0022) + depth * 0.55 * bump(d.abs() - 0.0060, 0.0040) * (1.0 + 0.45 * (u * TAU / 0.013).sin() * bump(d, 0.011)) }
/// Quilted padding: cells `a` x `b` with pillowed centres.
pub fn quilt(u: f32, v: f32, a: f32, b: f32, h: f32) -> f32 { let c = |x: f32, p: f32| (x / p * PI).sin().abs(); h * ((c(u, a) * c(v, b)).max(0.0).powf(0.38) - 0.6) }
/// Distance from `p` to a polyline and the arc position there.
pub fn line(p: Vec3, l: &[Vec3]) -> (f32, f32) {
    let (mut b, mut u, mut s) = (1e3f32, 0.0, 0.0);
    for w in l.windows(2) { let e = w[1] - w[0]; let q = e.length().max(1e-6); let t = ((p - w[0]).dot(e) / (q * q)).clamp(0.0, 1.0); let d = (p - w[0] - e * t).length(); if d < b { b = d; u = s + q * t } s += q }
    (b, u)
}
