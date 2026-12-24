//! Painting toolkit: tiling noise, stroke fields, stamps, ribbons, leaves, and the shared "finish" pass that turns
//! colour + height into baked albedo / normal / roughness / AO. Colours are painted in sRGB 0..1.
//! All lengths and heights are in UNITS: 1024 units span one tile whatever the pixel resolution. `scale()` pixels cover one unit (1 = 1K, 2 = 2K layer),
//! so a layer looks the same at both sizes and only gains detail.
use pal_core::math::*;
use pal_core::{vec2, vec3, Vec2, Vec3};
use rayon::prelude::*;
use std::cell::Cell;
use std::f32::consts::TAU;
use std::sync::OnceLock;

/// Units per tile (not pixels).
pub const N: usize = 1024;
pub const NF: f32 = N as f32;

thread_local! { static SCALE: Cell<usize> = const { Cell::new(1) } }
/// Pixels per unit of the layer being painted on this thread.
#[inline(always)] pub fn scale() -> usize { SCALE.with(|s| s.get()) }
/// Run `f` with a pixel scale. Restores the previous one, so a job stolen by a waiting rayon worker cannot disturb the job it interrupts.
pub fn with_scale<R>(k: usize, f: impl FnOnce() -> R) -> R { struct G(usize); impl Drop for G { fn drop(&mut self) { SCALE.with(|s| s.set(self.0)) } } let _g = G(SCALE.with(|s| s.replace(k))); f() }
/// One-pixel anti-aliased coverage of a signed distance in units (positive = inside).
#[inline(always)] pub fn aa(d: f32) -> f32 { (d * scale() as f32 + 0.5).clamp(0.0, 1.0) }

pub const fn hex(c: u32) -> Vec3 { Vec3::new((c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0) }
pub fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 { a + (b - a) * t.clamp(0.0, 1.0) }
/// Positive = warmer (towards sun), negative = cooler (towards sky).
pub fn warm(c: Vec3, k: f32) -> Vec3 { c * vec3(1.0 + k, 1.0 + k * 0.15, 1.0 - k) }
pub fn grey(v: f32) -> Vec3 { Vec3::splat(v) }
/// Smooth ramp through palette stops.
pub fn ramp(p: &[Vec3], t: f32) -> Vec3 { let t = t.clamp(0.0, 1.0) * (p.len() - 1) as f32; let i = (t as usize).min(p.len() - 2); mix(p[i], p[i + 1], t - i as f32) }

#[inline(always)]
pub fn hs(x: i32, y: i32, s: u32) -> u32 {
    let mut h = (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ s.wrapping_mul(0xcb1ab31f);
    h ^= h >> 13; h = h.wrapping_mul(0x5bd1e995); h ^= h >> 15; h = h.wrapping_mul(0x27d4eb2d); h ^ (h >> 16)
}
#[inline(always)] pub fn hf(x: i32, y: i32, s: u32) -> f32 { (hs(x, y, s) >> 8) as f32 / 16777216.0 }
#[inline(always)] fn wi(i: i32, p: i32) -> i32 { if p > 0 { i.rem_euclid(p) } else { i } }

/// Gradient noise about [-1,1] with independent periods per axis (0 = not periodic). Trig-free variant of `noise2p`.
#[inline(always)]
pub fn gn(x: f32, y: f32, px: i32, py: i32, s: u32) -> f32 {
    let (xf, yf) = (x.floor(), y.floor()); let (fx, fy) = (x - xf, y - yf); let (ix, iy) = (xf as i32, yf as i32);
    let (x0, x1, y0, y1) = (wi(ix, px), wi(ix + 1, px), wi(iy, py), wi(iy + 1, py));
    let g = |cx: i32, cy: i32, dx: f32, dy: f32| { let h = hs(cx, cy, s); ((h & 0xffff) as f32 / 32767.5 - 1.0) * dx + ((h >> 16) as f32 / 32767.5 - 1.0) * dy };
    let q = |t: f32| t * t * t * (t * (t * 6.0 - 15.0) + 10.0); let (u, v) = (q(fx), q(fy));
    let a = lerp(g(x0, y0, fx, fy), g(x1, y0, fx - 1.0, fy), u); let b = lerp(g(x0, y1, fx, fy - 1.0), g(x1, y1, fx - 1.0, fy - 1.0), u);
    lerp(a, b, v) * 1.9
}
#[inline]
pub fn fb(mut x: f32, mut y: f32, mut px: i32, mut py: i32, oct: u32, s: u32) -> f32 {
    let (mut a, mut o, mut n) = (0.5, 0.0, 0.0);
    for i in 0..oct { o += a * gn(x, y, px, py, s + i * 17); n += a; a *= 0.5; x *= 2.0; y *= 2.0; px *= 2; py *= 2; }
    o / n
}
/// Square-tile helper: `f` features per tile.
#[inline] pub fn tn(u: f32, v: f32, f: i32, oct: u32, s: u32) -> f32 { fb(u * f as f32, v * f as f32, f, f, oct, s) }

pub struct Vor { pub f1: f32, pub edge: f32, pub id: u32, pub d: Vec2 }
/// Voronoi with true distance to cell border.
pub fn vor(x: f32, y: f32, px: i32, py: i32, jit: f32, s: u32) -> Vor {
    let (xf, yf) = (x.floor(), y.floor()); let f = vec2(x - xf, y - yf); let (ix, iy) = (xf as i32, yf as i32);
    let site = |i: i32, j: i32| { let h = hs(wi(ix + i, px), wi(iy + j, py), s); (h, vec2(i as f32 + 0.5 + ((h & 0xffff) as f32 / 65535.0 - 0.5) * jit, j as f32 + 0.5 + ((h >> 16) as f32 / 65535.0 - 0.5) * jit) - f) };
    let (mut b, mut bi, mut bj, mut id, mut bd) = (9.0f32, 0, 0, 0, Vec2::ZERO);
    for j in -1..=1 { for i in -1..=1 { let (h, d) = site(i, j); let l = d.length_squared(); if l < b { b = l; bi = i; bj = j; id = h; bd = d } } }
    let mut e = 9.0f32;
    for j in -1..=1 { for i in -1..=1 { let (h, d) = site(bi + i, bj + j); if h == id && i == 0 && j == 0 { continue } let q = d - bd; let l = q.length(); if l > 1e-4 { e = e.min((bd + d).dot(q) * 0.5 / l) } } }
    Vor { f1: b.sqrt(), edge: e, id, d: -bd }
}
pub fn idf(id: u32, k: u32) -> f32 { hf(id as i32, k as i32, 0x51) }

/// Upper envelope of randomly tilted domes picks the facet; `flat` 0..1 then removes that much of the dome so each facet is a nearly flat plane
/// with small ledges between neighbours: reads as chiselled rock. Returns (height, plane tilt, id).
pub fn facets(x: f32, y: f32, px: i32, py: i32, tilt: f32, k: f32, flat: f32, s: u32) -> (f32, Vec2, u32) {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32); let mut best = (-99.0f32, Vec2::ZERO, 0u32); let mut lift = 0.0;
    for j in -2..=2 { for i in -2..=2 {
        let h = hs(wi(ix + i, px), wi(iy + j, py), s); let h2 = hs(h as i32, 1, 7); let u = |b: u32| (b & 0xffff) as f32 / 65536.0;
        let d = vec2(x - (ix + i) as f32 - u(h), y - (iy + j) as f32 - u(h >> 16)); let g = vec2(u(h2) - 0.5, u(h2 >> 16) - 0.5) * tilt;
        let q = k * d.length_squared(); let v = u(h.wrapping_mul(0x9E3779B1) >> 12) * 0.35 + g.dot(d) - q; if v > best.0 { best = (v, g - d * (0.3 * k), h); lift = q * flat }
    } }
    (best.0 + lift, best.1, best.2)
}

/// `wrapx`, cutouts only: strokes that leave on the left come back on the right (strips).
pub struct Canvas { pub c: Vec<Vec3>, pub h: Vec<f32>, pub r: Vec<f32>, pub ao: Vec<f32>, pub a: Vec<f32>, pub wrapx: bool, k: usize, n: usize }
#[derive(Clone, Copy)] pub struct Px { pub c: Vec3, pub h: f32, pub r: f32 }

impl Canvas {
    pub fn new(c: Vec3, r: f32) -> Self { let k = scale(); let n = N * k; let m = n * n; Canvas { c: vec![c; m], h: vec![0.0; m], r: vec![r; m], ao: vec![], a: vec![], wrapx: false, k, n } }
    pub fn cutout(c: Vec3, r: f32) -> Self { let mut s = Self::new(c, r); s.a = vec![0.0; s.n * s.n]; s.ao = vec![1.0; s.n * s.n]; s }
    /// Pixel index of a (wrapping) position in units.
    pub fn at(&self, p: Vec2) -> usize { let f = |v: f32| (v * self.k as f32).floor() as i32 as usize & (self.n - 1); f(p.y) * self.n + f(p.x) }
    /// Per-pixel fill, rows in parallel: f(x, y, u, v, &mut Px), x and y in pixels (only for stroke fields and per-pixel hashes).
    pub fn each(&mut self, f: impl Fn(usize, usize, f32, f32, &mut Px) + Sync) {
        let (n, k) = (self.n, self.k); let i = 1.0 / n as f32; let b = n * 16;
        self.c.par_chunks_mut(b).zip(self.h.par_chunks_mut(b)).zip(self.r.par_chunks_mut(b)).enumerate().for_each(|(j, ((c, h), r))| with_scale(k, || for q in 0..c.len() {
            let (x, y) = (q % n, j * 16 + q / n); let mut p = Px { c: c[q], h: h[q], r: r[q] }; f(x, y, (x as f32 + 0.5) * i, (y as f32 + 0.5) * i, &mut p); c[q] = p.c; h[q] = p.h; r[q] = p.r; }));
    }
    #[inline(always)]
    fn put(&mut self, x: i32, y: i32, cov: f32, p: Px) {
        let n = self.n as i32; let i = if self.a.is_empty() { (y & (n - 1)) as usize * self.n + (x & (n - 1)) as usize }
        else if self.wrapx { if y < 0 || y >= n { return } y as usize * self.n + (x & (n - 1)) as usize }
        else { if x < 3 || y < 3 || x > n - 4 || y > n - 1 { return } y as usize * self.n + x as usize };
        let k = if self.a.is_empty() { cov } else { let a = self.a[i]; let na = cov + a * (1.0 - cov); self.a[i] = na; cov / na.max(1e-4) };
        self.c[i] = self.c[i] + (p.c - self.c[i]) * k; self.r[i] += (p.r - self.r[i]) * k; self.h[i] += (p.h - self.h[i]) * k;
    }
    /// Stamp a round-ish shape: f(offset in units, current pixel) for every pixel within `e` units of `c` (wrapping, opaque canvases).
    pub fn stamp(&mut self, c: Vec2, e: f32, mut f: impl FnMut(Vec2, &mut Px)) {
        let (k, n) = (self.k as f32, self.n as i32); let o = (c * k).floor(); let e = (e * k).ceil() as i32;
        for y in -e..=e { for x in -e..=e { let i = ((o.y as i32 + y) & (n - 1)) as usize * self.n + ((o.x as i32 + x) & (n - 1)) as usize; let mut p = Px { c: self.c[i], h: self.h[i], r: self.r[i] }; f(vec2(x as f32, y as f32) / k, &mut p); self.c[i] = p.c; self.h[i] = p.h; self.r[i] = p.r; } }
    }
    /// Tapered stroke along a quadratic Bezier (units; wraps on opaque canvases). shade(t 0..1 along, s -1..1 across).
    pub fn ribbon(&mut self, p: [Vec2; 3], segs: usize, w: impl Fn(f32) -> f32, shade: impl Fn(f32, f32) -> Px) {
        let at = |t: f32| p[0] * ((1.0 - t) * (1.0 - t)) + p[1] * (2.0 * t * (1.0 - t)) + p[2] * (t * t); let kf = self.k as f32;
        for k in 0..segs {
            let (t0, t1) = (k as f32 / segs as f32, (k + 1) as f32 / segs as f32); let (a, b) = (at(t0), at(t1)); let ab = b - a; let l2 = ab.length_squared().max(1e-6); let pr = ab.perp() / l2.sqrt();
            let m = w(t0).max(w(t1)) + 1.0; let (lo, hi) = ((a.min(b) - m) * kf, (a.max(b) + m) * kf);
            for y in lo.y.floor() as i32..=hi.y.ceil() as i32 { for x in lo.x.floor() as i32..=hi.x.ceil() as i32 {
                let q = vec2(x as f32 + 0.5, y as f32 + 0.5) / kf - a; let mut f = q.dot(ab) / l2;
                if (f < 0.0 && k > 0) || (f > 1.0 && k + 1 < segs && f > 1.15) { continue } f = f.clamp(0.0, 1.0);
                let t = t0 + (t1 - t0) * f; let d = (q - ab * f).length(); let ww = w(t); let cov = ((ww - d) * kf + 0.5).clamp(0.0, 1.0) * (ww * kf).clamp(0.0, 1.0); if cov <= 0.02 { continue }
                self.put(x, y, cov, shade(t, (q.dot(pr) / ww.max(0.5)).clamp(-1.0, 1.0)));
            } }
        }
    }
    /// Hairline that only multiplies colour and roughness (no relief), for scratches on any surface.
    pub fn hairline(&mut self, a: Vec2, b: Vec2, w: f32, k: f32, dr: f32) {
        let kf = self.k as f32; let n = self.n as i32; let ab = b - a; let l2 = ab.length_squared().max(1e-6); let (lo, hi) = ((a.min(b) - w - 1.0) * kf, (a.max(b) + w + 1.0) * kf);
        for y in lo.y as i32 - 1..=hi.y as i32 + 1 { for x in lo.x as i32 - 1..=hi.x as i32 + 1 {
            let q = vec2(x as f32 + 0.5, y as f32 + 0.5) / kf - a; let t = (q.dot(ab) / l2).clamp(0.0, 1.0); let ww = w * (1.0 - (t * 2.0 - 1.0).powi(4)); let c = ((ww - (q - ab * t).length()) * kf + 0.5).clamp(0.0, 1.0) * (ww * kf).min(1.0); if c <= 0.0 { continue }
            let i = (y & (n - 1)) as usize * self.n + (x & (n - 1)) as usize; self.c[i] *= 1.0 + k * c; self.r[i] += dr * c;
        } }
    }
    pub fn leaf(&mut self, l: &Leaf, shade: impl Fn(f32, f32) -> Px) {
        l.scan(1.0, self.k as f32, |x, y, s, t, d| self.put(x, y, aa(d), shade(s, t)));
    }
    /// Soft darkening of whatever is already painted beneath a leaf-shaped object.
    pub fn leaf_shadow(&mut self, l: &Leaf, off: Vec2, soft: f32, k: f32, tint: Vec3) {
        let mut m = l.clone(); m.base += off; let has_a = !self.a.is_empty(); let (n, ni) = (self.n, self.n as i32);
        m.scan(soft, self.k as f32, |x, y, _, _, d| {
            let x = if self.wrapx { x & (ni - 1) } else { x }; let i = if has_a { if x < 0 || y < 0 || x >= ni || y >= ni { return } y as usize * n + x as usize } else { (y & (ni - 1)) as usize * n + (x & (ni - 1)) as usize };
            let f = smoothstep(-soft, soft, d) * k; self.c[i] = self.c[i] * (Vec3::ONE + (tint - Vec3::ONE) * f); if !self.ao.is_empty() { self.ao[i] *= 1.0 - f * 0.45 }
        });
    }
    /// Painterly pass: overlay brush strokes whose colour is picked from the existing picture at the stroke centre.
    pub fn brush(&mut self, b: &Brush, ang: impl Fn(f32, f32) -> f32) {
        let src = self.c.clone(); let mut r = Rng::new(b.seed as u64);
        let js: Vec<(f32, f32)> = (0..b.count).map(|_| (r.range(-1.0, 1.0), r.range(-1.0, 1.0))).collect();
        let (c, h) = (&mut self.c, &mut self.h);
        b.scan(ang, |i, id, ctr, m| { let j = js[id]; let k = m * b.op; let col = warm(src[ctr] * (1.0 + j.0 * b.val), j.1 * b.hue); c[i] = c[i] + (col - c[i]) * k; h[i] += (j.0 * b.relief) * k; });
    }
}

#[derive(Clone)]
pub struct Brush { pub count: usize, pub len: f32, pub wid: f32, pub op: f32, pub val: f32, pub hue: f32, pub relief: f32, pub seed: u32 }
impl Brush {
    /// Visit every texel of every stroke (wrapping): f(index, stroke id, centre index, mask).
    pub fn scan(&self, ang: impl Fn(f32, f32) -> f32, mut f: impl FnMut(usize, usize, usize, f32)) {
        let sc = scale(); let (kf, n) = (sc as f32, N * sc); let ni = n as i32 - 1; let mut r = Rng::new(self.seed as u64 ^ 0xA5A5); let g = (self.count as f32).sqrt().ceil().max(1.0); let gi = g as usize;
        // jittered grid in shuffled order: even coverage without visible rows
        let mut ord: Vec<usize> = (0..gi * gi).collect(); for i in (1..ord.len()).rev() { let j = r.below(i + 1); ord.swap(i, j) }
        for (id, &o) in ord.iter().take(self.count).enumerate() {
            let p = vec2((o % gi) as f32 + r.f(), (o / gi) as f32 + r.f()) / g * NF; let a = ang(p.x / NF, p.y / NF) + r.range(-0.22, 0.22); let d = vec2(a.cos(), a.sin());
            let (l, w) = (self.len * r.range(0.6, 1.25) * 0.5, self.wid * r.range(0.6, 1.3) * 0.5); let seed = r.u32();
            let (cx, cy) = ((p.x * kf) as i32, (p.y * kf) as i32); let ctr = (cy & ni) as usize * n + (cx & ni) as usize; let ex = ((d.x.abs() * l + d.y.abs() * w) * kf).ceil() as i32; let ey = ((d.y.abs() * l + d.x.abs() * w) * kf).ceil() as i32;
            let bend = r.range(-0.25, 0.25) * w / l;
            let mut br = [0.0f32; 17]; for (i, b) in br.iter_mut().enumerate() { *b = hf(i as i32, 0, seed) }
            for y in -ey..=ey { for x in -ex..=ex {
                let q = vec2(x as f32, y as f32) / kf; let s = q.dot(d) / l; let t = (q.perp_dot(d) + bend * s * s * l) / w; if s.abs() > 1.0 || t.abs() > 1.0 { continue }
                let bi = (t * 0.5 + 0.5) * 15.99; let b = lerp(br[bi as usize], br[bi as usize + 1], bi.fract());
                let end = 1.0 - smoothstep(0.55 + b * 0.35, 0.72 + b * 0.28, if s > 0.0 { s } else { -s * 1.05 }); let side = 1.0 - smoothstep(0.7, 1.0, t.abs());
                let m = end * side * (0.7 + 0.3 * b); if m <= 0.01 { continue }
                f((cy + y & ni) as usize * n + (cx + x & ni) as usize, id, ctr, m);
            } }
        }
    }
    /// Scalar field of overlapping strokes in [-1,1].
    pub fn field(&self, ang: impl Fn(f32, f32) -> f32) -> Vec<f32> {
        let n = N * scale(); let mut o = vec![0.0f32; n * n]; let mut r = Rng::new(self.seed as u64 + 99); let v: Vec<f32> = (0..self.count).map(|_| r.range(-1.0, 1.0)).collect();
        self.scan(ang, |i, id, _, m| o[i] += (v[id] - o[i]) * m * 0.85); o
    }
}

/// Stroke fields shared by many materials (computed once per resolution): broad swirling, fine swirling, tiny dabs, long vertical.
pub struct Strokes { n: usize, broad: Vec<f32>, fine: Vec<f32>, dab: Vec<f32>, vert: Vec<f32> }
impl Strokes {
    /// Fields for the current `scale()`. Built on plain threads: rayon could steal a job that waits for this very cell.
    pub fn get() -> &'static Strokes {
        static S: [OnceLock<Strokes>; 2] = [OnceLock::new(), OnceLock::new()]; let k = scale().clamp(1, 2);
        S[k - 1].get_or_init(|| { let b = |count, len, wid, seed| Brush { count, len, wid, op: 1.0, val: 0.0, hue: 0.0, relief: 0.0, seed };
            std::thread::scope(|t| { let job = |br: Brush, a: fn(f32, f32) -> f32| t.spawn(move || with_scale(k, || br.field(a)));
                let (p, q, d, v) = (job(b(900, 190.0, 52.0, 11), |u, v| tn(u, v, 2, 2, 5) * 2.2 + 0.5), job(b(3200, 100.0, 22.0, 12), |u, v| tn(u, v, 3, 2, 6) * 2.5 - 0.6), job(b(14000, 34.0, 7.5, 14), |u, v| tn(u, v, 4, 2, 7) * 2.6 + 1.0), job(b(2600, 260.0, 15.0, 13), |_, _| TAU * 0.25));
                let n = N * k; let g = |h: std::thread::ScopedJoinHandle<'_, Vec<f32>>| h.join().unwrap_or_else(|_| vec![0.0; n * n]); Strokes { n, broad: g(p), fine: g(q), dab: g(d), vert: g(v) } }) })
    }
    #[inline(always)] fn i(&self, x: usize, y: usize) -> usize { (y & (self.n - 1)) * self.n + (x & (self.n - 1)) }
    pub fn broad(&self, x: usize, y: usize) -> f32 { self.broad[self.i(x, y)] }
    pub fn fine(&self, x: usize, y: usize) -> f32 { self.fine[self.i(x, y)] }
    /// Small dabs, 15 cm on a 4 m tile: the medium detail that 2K layers resolve.
    pub fn dab(&self, x: usize, y: usize) -> f32 { self.dab[self.i(x, y)] }
    pub fn vert(&self, x: usize, y: usize) -> f32 { self.vert[self.i(x, y)] }
    pub fn horz(&self, x: usize, y: usize) -> f32 { self.vert[self.i(y, x)] }
}

#[derive(Clone)]
pub struct Leaf { pub base: Vec2, pub ang: f32, pub len: f32, pub hw: f32, pub bend: f32, pub shape: fn(f32) -> f32 }
impl Leaf {
    /// f(pixel x, y, s along 0..1, t across -1..1, approx inside distance in units)
    fn scan(&self, pad: f32, k: f32, mut f: impl FnMut(i32, i32, f32, f32, f32)) {
        let d = vec2(self.ang.cos(), self.ang.sin()); let n = d.perp(); let tip = self.base + d * self.len + n * (self.bend * self.len); let mid = self.base + d * self.len * 0.5 + n * (self.bend * self.len * 0.25);
        let m = self.hw + pad + 2.0; let (lo, hi) = ((self.base.min(tip).min(mid) - m) * k, (self.base.max(tip).max(mid) + m) * k);
        for y in lo.y as i32..=hi.y as i32 { for x in lo.x as i32..=hi.x as i32 {
            let q = vec2(x as f32 + 0.5, y as f32 + 0.5) / k - self.base; let s = q.dot(d) / self.len; let e = pad / self.len; if s < -e || s > 1.0 + e { continue }
            let sc = s.clamp(0.0, 1.0); let t = q.dot(n) - self.bend * self.len * sc * sc; let w = (self.shape)(sc) * self.hw; let over = (sc - s).abs() * self.len;
            let din = (w - t.abs()) * 0.8 - over; if din < -pad { continue } f(x, y, sc, (t / w.max(1.0)).clamp(-1.0, 1.0), din);
        } }
    }
}
pub fn ovate(s: f32) -> f32 { let a = (s * 1.0).powf(0.55); let b = (1.0 - s).powf(0.8); (a * b * 1.75).min(1.0) }
pub fn lance(s: f32) -> f32 { ((s + 0.02).powf(0.4) * (1.0 - s).powf(0.75) * 1.55).min(1.0) }
pub fn petal(s: f32) -> f32 { ((s * 1.3).min(1.0).powf(0.6) * (1.0 - s.powi(6)).max(0.0).sqrt()).min(1.0) }

/// Two-pass wrapping box blur (about gaussian, sigma ~ r pixels) of a square power-of-two field.
pub fn blur(src: &[f32], r: usize) -> Vec<f32> {
    let n = src.len().isqrt(); let q = n - 1; let mut a = src.to_vec(); let mut t = vec![0.0f32; n * n]; let k = 1.0 / (2 * r + 1) as f32; let band = 64;
    for _ in 0..2 {
        t.par_chunks_mut(n).zip(a.par_chunks(n)).for_each(|(out, row)| { let mut s: f32 = (0..=2 * r).map(|i| row[(n + i - r) & q]).sum(); for x in 0..n { out[x] = s * k; s += row[(x + r + 1) & q] - row[(x + n - r) & q]; } });
        a.par_chunks_mut(n * band).enumerate().for_each(|(b, out)| { let y0 = b * band; let mut s = vec![0.0f32; n]; for i in 0..=2 * r { let row = &t[((y0 + n + i - r) & q) * n..][..n]; for x in 0..n { s[x] += row[x] } }
            for (j, o) in out.chunks_mut(n).enumerate() { let y = y0 + j; let (add, sub) = (&t[((y + r + 1) & q) * n..][..n], &t[((y + n - r) & q) * n..][..n]); for x in 0..n { o[x] = s[x] * k; s[x] += add[x] - sub[x]; } } });
    }
    a
}

/// How height feeds back into the painting.
#[derive(Clone, Copy)]
pub struct Fin { pub edge: f32, pub cav: f32, pub light: f32, pub ao: f32, pub ns: f32, pub scale: f32, pub er: usize, pub soft: bool }
impl Default for Fin { fn default() -> Self { Fin { edge: 0.10, cav: 0.22, light: 0.06, ao: 1.0, ns: 1.0, scale: 4.0, er: 3, soft: false } } }

/// Baked level-0 texture data. rgb sRGB 0..1 + alpha; normal xy, roughness, AO.
pub struct Baked { pub alb: Vec<[f32; 4]>, pub nrm: Vec<[f32; 4]>, pub cutout: bool }

/// Cutout strips that keep the edge, cavity and AO passes of solid ground: finished as solid, coverage put back afterwards.
pub fn finish_strip(mut cv: Canvas, f: Fin) -> Baked { let a = std::mem::take(&mut cv.a); let mut b = finish(cv, f); for (p, a) in b.alb.iter_mut().zip(a) { p[3] = a } b.cutout = true; b }
/// `scale` = typical relief in units; edge/cavity terms are normalised by it. `er` = edge highlight radius.
/// Alpha is height remapped so that its 0.5 % / 50 % / 99.5 % quantiles land on 0 / 0.5 / 1: every layer competes fairly in height-based blending.
pub fn finish(mut cv: Canvas, f: Fin) -> Baked {
    let (n, k) = (cv.n, cv.k); let kf = k as f32;
    if f.soft { cv.h = blur(&cv.h, k) } // anti-alias hard ledges before differentiating
    let cut = !cv.a.is_empty(); let mut alb = vec![[0.0f32; 4]; n * n]; let mut nrm = vec![[0.0f32; 4]; n * n];
    let (b1, b2) = if cut { (vec![], vec![]) } else { (blur(&cv.h, f.er * k), blur(&cv.h, 14 * k)) };
    let mut q: Vec<f32> = cv.h.iter().step_by(61).copied().collect(); q.sort_by(f32::total_cmp); let at = |p: f32| q[((q.len() - 1) as f32 * p) as usize]; let (lo, mid, hi) = (at(0.005), at(0.5), at(0.995)); let (s0, s1) = (0.5 / (mid - lo).max(1e-3), 0.5 / (hi - mid).max(1e-3)); let is = 1.0 / f.scale.max(0.05);
    alb.par_chunks_mut(n).zip(nrm.par_chunks_mut(n)).enumerate().for_each(|(y, (ar, nr))| { let (up, dn) = (((y + n - 1) & (n - 1)) * n, ((y + 1) & (n - 1)) * n); for x in 0..n {
        let i = y * n + x; let (xl, xr) = (y * n + ((x + n - 1) & (n - 1)), y * n + ((x + 1) & (n - 1))); let h = cv.h[i];
        let (gx, gy) = if cut { let d = |j: usize, s: f32| if cv.a[j] > 0.5 { ((cv.h[j] - h) * s * kf).clamp(-1.0, 1.0) } else { 0.0 }; ((d(xr, 1.0) + d(xl, -1.0)) * 0.5, (d(dn + x, 1.0) + d(up + x, -1.0)) * 0.5) } else { ((cv.h[xr] - cv.h[xl]) * 0.5 * kf, (cv.h[dn + x] - cv.h[up + x]) * 0.5 * kf) };
        let mut c = cv.c[i]; let mut ao = 1.0;
        if !cut {
            let e = ((h - b1[i]) * is * 2.0).clamp(-1.0, 1.0); let m = ((b2[i] - h) * is).clamp(-0.5, 1.5);
            c = if e > 0.0 { mix(c, c * 1.25 + vec3(0.10, 0.085, 0.055), e * f.edge * 4.0) } else { c * (Vec3::ONE + vec3(1.0, 0.9, 0.72) * (e * f.cav * 1.6)) };
            let l = (-gx * 0.45 - gy * 0.9).clamp(-1.0, 1.0) * f.light; c = c * (1.0 + l * 1.6) + if l > 0.0 { vec3(0.05, 0.035, 0.0) * l } else { vec3(0.05, 0.02, -0.03) * l };
            c *= Vec3::ONE - vec3(1.0, 0.95, 0.82) * (m.max(0.0) * f.cav * 0.55); ao = (1.0 - (m.max(0.0) * 0.5 + (-e).max(0.0) * 0.35) * f.ao).clamp(0.25, 1.0);
        }
        if !cv.ao.is_empty() { ao *= cv.ao[i] }
        let nv = vec3(-gx * f.ns, -gy * f.ns, 1.0).normalize(); let hh = if h < mid { 0.5 - (mid - h) * s0 } else { 0.5 + (h - mid) * s1 };
        ar[x] = [c.x.clamp(0.015, 0.985), c.y.clamp(0.015, 0.985), c.z.clamp(0.015, 0.985), if cut { cv.a[i] } else { hh.clamp(0.0, 1.0) }];
        nr[x] = [nv.x, nv.y, cv.r[i].clamp(0.05, 1.0), ao.clamp(0.1, 1.0)];
    } });
    Baked { alb, nrm, cutout: cut }
}
