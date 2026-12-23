use glam::*;
use std::f32::consts::{PI, TAU};

pub fn yaw_dir(yaw: f32) -> Vec3 { vec3(-yaw.sin(), 0.0, -yaw.cos()) }
pub fn yaw_right(yaw: f32) -> Vec3 { vec3(yaw.cos(), 0.0, -yaw.sin()) }
pub fn look_dir(yaw: f32, pitch: f32) -> Vec3 { yaw_dir(yaw) * pitch.cos() + Vec3::Y * pitch.sin() }
pub fn look_rot(yaw: f32, pitch: f32) -> Quat { Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch) }
pub fn dir_to_yaw_pitch(d: Vec3) -> (f32, f32) {
    ((-d.x).atan2(-d.z), d.y.atan2((d.x * d.x + d.z * d.z).sqrt()))
}
pub fn wrap_angle(a: f32) -> f32 { let mut a = (a + PI) % TAU; if a < 0.0 { a += TAU } a - PI }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn saturate(x: f32) -> f32 { x.clamp(0.0, 1.0) }
pub fn smoothstep(a: f32, b: f32, x: f32) -> f32 { let t = saturate((x - a) / (b - a)); t * t * (3.0 - 2.0 * t) }
pub fn remap(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 { c + (d - c) * saturate((x - a) / (b - a)) }
/// Frame-rate independent exponential approach; `rate` in 1/s.
pub fn damp(a: f32, b: f32, rate: f32, dt: f32) -> f32 { lerp(b, a, (-rate * dt).exp()) }
pub fn damp3(a: Vec3, b: Vec3, rate: f32, dt: f32) -> Vec3 { b + (a - b) * (-rate * dt).exp() }
pub fn damp_angle(a: f32, b: f32, rate: f32, dt: f32) -> f32 { a + wrap_angle(b - a) * (1.0 - (-rate * dt).exp()) }

/// Damped spring (semi-implicit). freq in Hz, damping ratio 1 = critical.
#[derive(Clone, Copy, Default, Debug)]
pub struct Spring { pub x: f32, pub v: f32 }
impl Spring {
    pub fn update(&mut self, target: f32, freq: f32, damping: f32, dt: f32) -> f32 {
        let w = freq * TAU;
        let f = 1.0 + 2.0 * dt * damping * w;
        let hoo = dt * w * w;
        let det = 1.0 / (f + dt * hoo);
        let x = (f * self.x + dt * self.v + dt * hoo * target) * det;
        self.v = (self.v + hoo * (target - self.x)) * det;
        self.x = x;
        x
    }
}

/// Small, fast, deterministic RNG (splitmix-seeded xorshift64*).
#[derive(Clone, Debug)]
pub struct Rng(u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        let mut z = seed.wrapping_add(0x9E3779B97F4A7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        Rng((z ^ (z >> 31)) | 1)
    }
    pub fn u32(&mut self) -> u32 {
        self.0 ^= self.0 >> 12; self.0 ^= self.0 << 25; self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 32) as u32
    }
    pub fn f(&mut self) -> f32 { (self.u32() >> 8) as f32 / 16777216.0 }
    pub fn range(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
    pub fn below(&mut self, n: usize) -> usize { (self.u32() as u64 * n.max(1) as u64 >> 32) as usize }
    pub fn chance(&mut self, p: f32) -> bool { self.f() < p }
    pub fn pick<'a, T>(&mut self, s: &'a [T]) -> &'a T { &s[self.below(s.len())] }
    pub fn in_disc(&mut self) -> Vec2 { let a = self.f() * TAU; let r = self.f().sqrt(); vec2(a.cos() * r, a.sin() * r) }
    pub fn on_sphere(&mut self) -> Vec3 {
        let z = self.range(-1.0, 1.0); let a = self.f() * TAU; let r = (1.0 - z * z).sqrt();
        vec3(r * a.cos(), z, r * a.sin())
    }
    pub fn weighted(&mut self, w: &[f32]) -> usize {
        let mut t = self.f() * w.iter().sum::<f32>();
        for (i, x) in w.iter().enumerate() { if t < *x { return i } t -= x; }
        w.len() - 1
    }
}

fn h2(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ s.wrapping_mul(0xcb1ab31f);
    h ^= h >> 13; h = h.wrapping_mul(0x5bd1e995); h ^= h >> 15; h = h.wrapping_mul(0x27d4eb2d); h ^ (h >> 16)
}
fn h3(x: i32, y: i32, z: i32, s: u32) -> u32 { h2(x ^ z.wrapping_mul(0x1b873593), y.wrapping_add(z.wrapping_mul(0x3c6ef372)), s) }
pub fn hash2(x: i32, y: i32, seed: u32) -> f32 { (h2(x, y, seed) >> 8) as f32 / 16777216.0 }
fn quint(t: f32) -> f32 { t * t * t * (t * (t * 6.0 - 15.0) + 10.0) }
fn wrapi(i: i32, p: i32) -> i32 { if p > 0 { i.rem_euclid(p) } else { i } }

/// Gradient noise in about [-1,1]. `period` > 0 makes it tile every `period` units (integer lattice).
pub fn noise2p(p: Vec2, period: i32, seed: u32) -> f32 {
    let i = p.floor(); let f = p - i; let (ix, iy) = (i.x as i32, i.y as i32);
    let g = |dx: i32, dy: i32| {
        let a = h2(wrapi(ix + dx, period), wrapi(iy + dy, period), seed) as f32 / u32::MAX as f32 * TAU;
        a.cos() * (f.x - dx as f32) + a.sin() * (f.y - dy as f32)
    };
    let (u, v) = (quint(f.x), quint(f.y));
    lerp(lerp(g(0, 0), g(1, 0), u), lerp(g(0, 1), g(1, 1), u), v) * 1.5
}
pub fn noise2(p: Vec2, seed: u32) -> f32 { noise2p(p, 0, seed) }
pub fn fbm2(p: Vec2, oct: u32, seed: u32) -> f32 { fbm2p(p, oct, 0, seed) }
pub fn fbm2p(mut p: Vec2, oct: u32, mut period: i32, seed: u32) -> f32 {
    let (mut a, mut s, mut n) = (0.5, 0.0, 0.0);
    for o in 0..oct { s += a * noise2p(p, period, seed + o * 17); n += a; a *= 0.5; p *= 2.0; period *= 2; }
    s / n
}
pub fn ridged2(mut p: Vec2, oct: u32, seed: u32) -> f32 {
    let (mut a, mut s, mut n) = (0.5, 0.0, 0.0);
    for o in 0..oct { let v = 1.0 - noise2(p, seed + o * 31).abs(); s += a * v * v; n += a; a *= 0.5; p = p * 2.03 + 7.7; }
    s / n
}
pub fn noise3(p: Vec3, seed: u32) -> f32 {
    let i = p.floor(); let f = p - i; let (ix, iy, iz) = (i.x as i32, i.y as i32, i.z as i32);
    let g = |x: i32, y: i32, z: i32| {
        let h = h3(ix + x, iy + y, iz + z, seed); let q = f - vec3(x as f32, y as f32, z as f32);
        let u = if h & 8 == 0 { q.x } else { q.y };
        let v = if h & 4 == 0 { q.y } else if h & 2 == 0 { q.x } else { q.z };
        (if h & 1 == 0 { u } else { -u }) + (if h & 16 == 0 { v } else { -v })
    };
    let (u, v, w) = (quint(f.x), quint(f.y), quint(f.z));
    let a = lerp(lerp(g(0,0,0), g(1,0,0), u), lerp(g(0,1,0), g(1,1,0), u), v);
    let b = lerp(lerp(g(0,0,1), g(1,0,1), u), lerp(g(0,1,1), g(1,1,1), u), v);
    lerp(a, b, w) * 0.9
}
pub fn fbm3(mut p: Vec3, oct: u32, seed: u32) -> f32 {
    let (mut a, mut s, mut n) = (0.5, 0.0, 0.0);
    for o in 0..oct { s += a * noise3(p, seed + o * 13); n += a; a *= 0.5; p = p * 2.0 + 3.1; }
    s / n
}
/// Cellular noise: (F1, F2, cell id in 0..1). Optional tiling period.
pub fn worley2p(p: Vec2, period: i32, seed: u32) -> (f32, f32, f32) {
    let i = p.floor(); let f = p - i; let (mut f1, mut f2, mut id) = (9.0f32, 9.0f32, 0.0);
    for y in -1..=1 { for x in -1..=1 {
        let (cx, cy) = (wrapi(i.x as i32 + x, period), wrapi(i.y as i32 + y, period));
        let d = (vec2(x as f32 + hash2(cx, cy, seed), y as f32 + hash2(cx, cy, seed + 1)) - f).length();
        if d < f1 { f2 = f1; f1 = d; id = hash2(cx, cy, seed + 2) } else if d < f2 { f2 = d }
    } }
    (f1, f2, id)
}
pub fn worley2(p: Vec2, seed: u32) -> (f32, f32, f32) { worley2p(p, 0, seed) }

/// Signed-distance helpers for organic modelling with `mesh::sdf_mesh`.
pub mod sdf {
    use glam::*;
    pub fn sphere(p: Vec3, c: Vec3, r: f32) -> f32 { (p - c).length() - r }
    pub fn ellipsoid(p: Vec3, c: Vec3, r: Vec3) -> f32 {
        let q = p - c; let k0 = (q / r).length(); let k1 = (q / (r * r)).length();
        if k1 < 1e-6 { -r.min_element() } else { k0 * (k0 - 1.0) / k1 }
    }
    pub fn rbox(p: Vec3, c: Vec3, h: Vec3, r: f32) -> f32 {
        let q = (p - c).abs() - h + r; q.max(Vec3::ZERO).length() + q.max_element().min(0.0) - r
    }
    pub fn capsule(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 { cone(p, a, b, r, r) }
    /// Capsule with linearly varying radius.
    pub fn cone(p: Vec3, a: Vec3, b: Vec3, ra: f32, rb: f32) -> f32 {
        let ab = b - a; let t = ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
        (p - a - ab * t).length() - (ra + (rb - ra) * t)
    }
    pub fn torus(p: Vec3, c: Vec3, axis: Vec3, big: f32, r: f32) -> f32 {
        let q = p - c; let h = q.dot(axis); let d = (q - axis * h).length() - big; (d * d + h * h).sqrt() - r
    }
    /// Smooth union / subtraction / intersection, k = blend radius in metres.
    pub fn su(a: f32, b: f32, k: f32) -> f32 { let h = (k - (a - b).abs()).max(0.0) / k; a.min(b) - h * h * k * 0.25 }
    pub fn ss(a: f32, b: f32, k: f32) -> f32 { -su(-a, b, k) }
    pub fn si(a: f32, b: f32, k: f32) -> f32 { -su(-a, -b, k) }
}
