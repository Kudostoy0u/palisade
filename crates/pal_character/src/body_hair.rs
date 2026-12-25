//! Hair: scalp caps with carved flow, chunky locks, curls, braids and beards. All fields are in model space.
use super::{face::*, rig::*, sculpt::*};
use pal_core::math::sdf::{cone, ellipsoid, si, ss, su};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::skeleton::*;
use pal_core::*;
use std::f32::consts::PI;

/// Hairline height (face space y) at azimuth 0 = front, 45, 80 (sideburn), 115 (behind the ear), 180 (nape).
#[derive(Clone, Copy)]
pub struct Line(pub [f32; 5]);
impl Default for Line { fn default() -> Self { Line([0.070, 0.056, -0.004, -0.006, -0.062]) } }
impl Line {
    pub fn at(&self, q: Vec3) -> f32 { let a = q.x.abs().atan2(q.z).to_degrees(); let k = [0.0, 45.0, 80.0, 115.0, 180.0]; let i = (0..4).rev().find(|i| a >= k[*i]).unwrap_or(0); let t = smoothstep(0.0, 1.0, (a - k[i]) / (k[i + 1] - k[i])); lerp(self.0[i], self.0[i + 1], t) }
}
/// Point on the skull (lifted) from azimuth (deg, + = right, 0 = front) and elevation (deg, 90 = crown).
pub fn scalp(h: &Head, az: f32, el: f32, lift: f32) -> Vec3 {
    let (a, e) = (az.to_radians(), el.to_radians()); let c = Head::world(vec3(0.0, 0.028, -0.004)); let d = vec3(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos()); let f = |p: Vec3| h.skull(p);
    cast(&f, c + d * 0.22, -d, 0.22, lift).unwrap_or(c + d * 0.1)
}
/// Point on the skull (lifted) in polar coordinates round a crown given by azimuth and elevation: `turn` 0 = down the back, + = to the right (deg), `r` = angle away from the crown (deg).
pub fn whorl(h: &Head, crown: (f32, f32), turn: f32, r: f32, lift: f32) -> Vec3 {
    let (a, e) = (crown.0.to_radians(), crown.1.to_radians()); let c = Head::world(vec3(0.0, 0.028, -0.004)); let n = vec3(a.sin() * e.cos(), e.sin(), -a.cos() * e.cos()); let down = (Vec3::NEG_Y + n * n.y).normalize_or(Vec3::Z); let right = down.cross(n).normalize_or(Vec3::X); let right = if right.x < 0.0 { -right } else { right };
    let (t, r) = (turn.to_radians(), r.to_radians()); let d = n * r.cos() + (down * t.cos() + right * t.sin()) * r.sin(); let f = |p: Vec3| h.skull(p); cast(&f, c + d * 0.22, -d, 0.22, lift).unwrap_or(c + d * 0.1)
}
/// Thin hair layer following the skull. `groove(q)` returns carved relief (metres, + = raised).
pub fn cap<'a>(h: &'a Head, line: Line, thick: f32, groove: impl Fn(Vec3) -> f32 + Sync + 'a) -> impl Fn(Vec3) -> f32 + Sync + 'a {
    move |p: Vec3| { let q = Head::local(p); let l = line.at(q); let e = q.y - l; let t = thick * (0.14 + 0.86 * smoothstep(0.0, 0.034, e)); let mut d = h.skull(p) - t; if d < 0.02 { d -= groove(q) * smoothstep(0.0, 0.012, e) } si(d, -e * 0.8, 0.005) }
}
pub fn head_box() -> (Vec3, Vec3) { (vec3(-0.13, 1.58, -0.15), vec3(0.13, 1.90, 0.15)) }
/// Mesh a hair field, colour it with depth-dependent tone and add it head-locked.
pub fn hair_mesh(f: &Field, lo: Vec3, hi: Vec3, cell: f32, tris: usize, col: Rgb) -> MeshData { hair_paint(f, reduce(&nets(lo, hi, cell, 0.0024, f), tris, &|_| 0.28), col) }
/// The same for a head whose hair edge is looked at closely: nothing is spent on the part of the volume buried in the skull, and the edge keeps its line (a notch there shows the dark skin under the hair).
pub fn hair_mesh_on(h: &Head, f: &Field, lo: Vec3, hi: Vec3, cell: f32, tris: usize, col: Rgb) -> MeshData {
    let m = cull_inside(nets(lo, hi, cell, 0.0024, f), &|p| h.skull(p), 0.005); hair_paint(f, reduce(&m, tris, &|p| 0.28 + 0.60 * smoothstep(0.0045, 0.0015, h.skull(p).abs())), col)
}
fn hair_paint(f: &Field, m: MeshData, col: Rgb) -> MeshData {
    set_paint(m, Mat::Hair, col).map(|v| { let q = Head::local(v.p()); let (p, n) = (v.p(), v.n()); let x = n.any_orthonormal_vector(); let y = n.cross(x); let r = 0.0055; let lap = (f(p + x * r) + f(p - x * r) + f(p + y * r) + f(p - y * r)) * 0.25 / r; // valleys between masses go deep, crests catch light
        let k = 0.95 + 0.10 * smoothstep(-0.05, 0.12, q.y) + 0.06 * noise3(v.p() * 70.0, 9) + ((lap - 0.06) * 1.5).clamp(-0.45, 0.22); let c = mul_rgb([v.col[0], v.col[1], v.col[2]], k); v.col[..3].copy_from_slice(&c) })
}
/// One carved lock from root through via points; root width -> tip. `out` pushes flat side away from the head centre.
pub fn tuft(path: &[Vec3], w: f32, taper: &[f32], flat: f32, col: Rgb) -> MeshData { tuft_n(path, w, taper, flat, col, 5) }
pub fn tuft_n(path: &[Vec3], w: f32, taper: &[f32], flat: f32, col: Rgb, segs: u32) -> MeshData {
    let c = Head::world(vec3(0.0, 0.02, 0.0)); let ws: Vec<f32> = taper.iter().map(|t| t * w).collect(); let n = (path.len() * 2).clamp(5, 7);
    set_paint(lock(&curve(path, n), &ws, flat, |p| (p - c).normalize_or(Vec3::Y), segs), Mat::Hair, col).map(|v| { let k = v.uv[1] / 0.3; v.uv = [v.uv[0] / 0.3, k] })
}
/// Cluster of springy curls filling an ellipsoid shell: smooth union of carved balls.
pub struct Curls { b: Vec<(Vec3, f32, Vec3)>, c: Vec3, r: Vec3 }
impl Curls {
    pub fn new(c: Vec3, r: Vec3, n: usize, size: f32, seed: u64) -> Self { let mut g = Rng::new(seed); let b = (0..n).map(|i| { let z = 1.0 - 2.0 * (i as f32 + 0.5) / n as f32; let a = i as f32 * 2.39996; let s = (1.0 - z * z).sqrt(); let d = vec3(s * a.cos(), z, s * a.sin()); (c + d * r * g.range(0.90, 1.06), size * g.range(0.82, 1.2), g.on_sphere()) }).collect(); Curls { b, c, r } }
    pub fn sdf(&self, p: Vec3) -> f32 {
        let mut d = ellipsoid(p, self.c, self.r * 0.96); if d > 0.06 { return d - 0.03 }
        for (c, r, ax) in &self.b { let q = p - *c; let l = q.length(); if l > r * 2.2 { continue } // spiral groove on each curl
            let g = (q.normalize_or(Vec3::Y).dot(*ax).clamp(-1.0, 1.0).acos() * 3.2).sin().abs(); d = su(d, l - r * (0.90 + 0.13 * g), 0.0035) }
        d }
}
/// Plaited braid along a path: alternating crossed lobes. Returns mesh; bind it to the dangle joint yourself.
pub fn braid(path: &[Vec3], r0: f32, r1: f32, lobes: usize, col: Rgb) -> MeshData {
    let p = curve(path, lobes * 2 + 2); let mut m = MeshData::new(); let n = lobes * 2;
    for i in 0..n { let t = i as f32 / n as f32; let r = lerp(r0, r1, t); let (a, b) = (p[i], p[(i + 2).min(p.len() - 1)]); let d = (b - a).normalize_or(Vec3::NEG_Y); let out = (a - Head::world(Vec3::ZERO)).reject_from(d).normalize_or(Vec3::Z); let sd = d.cross(out).normalize_or(Vec3::X); let s = if i % 2 == 0 { 1.0 } else { -1.0 };
        let q = [a + sd * s * r * 0.95 - d * r * 0.4, a + sd * s * r * 0.55 + d * r * 0.5 + out * r * 0.35, a - sd * s * r * 0.35 + d * r * 1.5 + out * r * 0.1]; m.append(&lock(&curve(&q, 6), &[r * 0.45, r * 0.72, r * 0.70, r * 0.35], 0.80, move |_| out, 6)); }
    let mut o = set_paint(m, Mat::Hair, col); for v in &mut o.verts { v.uv = [v.uv[0] / 0.3, v.uv[1] / 0.3] } o
}
/// Beard field: jaw mass of thickness `t`, dropping `drop` below the chin; `cheek` raises the cheek line.
pub fn beard<'a>(h: &'a Head, t: f32, drop: f32, cheek: f32) -> impl Fn(Vec3) -> f32 + Sync + 'a {
    move |p: Vec3| { let q = Head::local(p); let a = q.x.abs(); let line = lerp(0.040, -0.046 + cheek, smoothstep(0.010, 0.056, q.z)) - 0.024 * smoothstep(0.012, 0.034, a) * smoothstep(0.078, 0.052, a) * smoothstep(0.030, 0.060, q.z) + 0.0060 * (noise3(q * 130.0, 9) - 0.5) + 0.0060 * (noise3(q * 48.0, 19) - 0.5); // cheek line dips below the cheekbone, edge is broken
        // thin where it runs into the sideburn, full from the jaw on
        let back = smoothstep(-0.006, 0.020, q.z + 0.006 * (noise3(q * 90.0, 23) - 0.5)); let mut d = h.sdf(p); let tt = t * (0.12 + 0.88 * smoothstep(line, line - lerp(0.012, 0.034, smoothstep(0.026, 0.044, a)), q.y)) * back - 0.0014 * (1.0 - back); d -= tt; if d > 0.05 { return d }
        if drop > 0.0 { d = su(d, ellipsoid(q, vec3(0.0, -0.112 - drop * 0.45, 0.070), vec3(0.034, 0.024 + drop * 0.6, 0.026)), 0.020) }
        let ang = q.x.atan2(q.z + 0.01); let flow = (ang * 30.0 + 2.0 * noise3(q * 60.0, 4) + q.y * 40.0 * q.x.signum()).sin().abs(); d -= 0.0024 * (flow - 0.5);
        d = si(d, q.y - line, 0.005); d = si(d, -0.010 - q.z, 0.006); d = d.max(-0.150 - drop - q.y); let low = -0.108 - 0.35 * (q.z - 0.078).min(0.0); let _ = low;
        // clear the mouth
        let m = ellipsoid(vec3(a, q.y, q.z), vec3(0.0, -0.0715 - h.f.open * 0.8 + h.corner(q.x) * 0.9, 0.098), vec3(0.0235 * h.f.mouth_w + 0.002, 0.0105 * h.f.lip.max(0.8) + h.f.open * 0.9, 0.030)); ss(d, m, 0.004) }
}
/// Two swept moustache halves lying on the upper lip.
pub fn moustache(h: &Head, w: f32, len: f32, droop: f32, col: Rgb) -> MeshData {
    let f = |p: Vec3| h.sdf(p); let mut m = MeshData::new(); for s in [1.0f32, -1.0] { let p: Vec<Vec3> = [(0.0015, -0.0555, 1.0), (0.012, -0.0565, 1.0), (0.024 * len, -0.0640 - droop * 0.4, 1.0), (0.031 * len, -0.0760 - droop, 1.0)].iter().map(|(x, y, _)| { let o = Head::world(vec3(x * s, *y, 0.16)); cast(&f, o, Vec3::Z, 0.18, -0.001).unwrap_or(o) }).collect(); m.append(&lock(&curve(&p, 9), &[w * 0.75, w * 1.05, w * 0.85, w * 0.22], 0.85, |p| grad(&f, p, 0.004), 7)); }
    let mut o = set_paint(m, Mat::Hair, col); for v in &mut o.verts { v.uv = [v.uv[0] / 0.3, v.uv[1] / 0.3] } o
}
/// Weights for hair that hangs behind the head: 1 at `full`, 0 at `free` (distance measured by `t`).
pub fn sway(t: f32) -> [f32; JN] { let mut w = [0.0; JN]; let t = t.clamp(0.0, 1.0); w[J::HairA as usize] = t; w[J::Head as usize] = 1.0 - t; w }
/// Combed-back or parted grooves: ridges running front-to-back, `n` per half turn.
pub fn combed(n: f32, depth: f32, seed: u32) -> impl Fn(Vec3) -> f32 + Sync { move |q: Vec3| { let a = q.x.atan2(q.y + 0.03); let w = (a * n / PI * 2.0 + 0.9 * noise3(vec3(q.x * 22.0, q.y * 22.0, q.z * 10.0), seed) + 6.0 * q.z * a.signum() * 0.2) * PI; depth * (w.sin().abs().powf(0.7) - 0.55) } }
pub fn cone_f(p: Vec3, a: Vec3, b: Vec3, r0: f32, r1: f32) -> f32 { cone(p, a, b, r0, r1) }
/// Attach a hair mesh to the head.
pub fn wear(kit: &mut Kit, m: MeshData, imp: f32, last: u8) { let c = charts_hair(m); kit.bone(c, J::Head, imp, last) }
/// Planar UVs for sculpted hair with strands along V.
pub fn charts_hair(m: MeshData) -> MeshData { m.map(|v| { let q = Head::local(v.p()); let a = q.x.atan2(q.z); v.uv = [a * 0.09 / 0.3, (q.y - q.z * 0.5) / 0.3] }) }

/// Sculpted hair: a carved cap plus big overlapping masses, each a chain of (point, radius) in world space. Tight unions leave the valleys that make clumps read.
pub struct Mass { pub p: Vec<(Vec3, f32)>, lo: Vec3, hi: Vec3 }
impl Mass { pub fn new(path: &[Vec3], r: &[f32]) -> Self { let c = curve(path, 7); let p: Vec<(Vec3, f32)> = c.iter().enumerate().map(|(i, q)| { let t = i as f32 / 6.0 * (r.len() - 1) as f32; let k = (t as usize).min(r.len() - 2); (*q, lerp(r[k], r[k + 1], t - k as f32)) }).collect(); let (mut lo, mut hi) = (Vec3::splat(1e3), Vec3::splat(-1e3)); for (q, r) in &p { lo = lo.min(*q - *r - 0.012); hi = hi.max(*q + *r + 0.012) } Mass { p, lo, hi } } }
pub fn massed<'a>(base: impl Fn(Vec3) -> f32 + Sync + 'a, ms: Vec<Mass>, k: f32) -> impl Fn(Vec3) -> f32 + Sync + 'a {
    move |p: Vec3| { let mut d = base(p); for m in &ms { if p.cmplt(m.lo).any() || p.cmpgt(m.hi).any() { continue } let mut e = 1e3f32; for w in m.p.windows(2) { e = e.min(cone(p, w[0].0, w[1].0, w[0].1, w[1].1)) } d = su(d, e, k) } d }
}

/// One lock as a field: an oval section swept along the scalp, wide side to the head, narrowing and lifting towards the tip. `split` parts its outer half into strands of uneven length.
pub struct Sweep { p: Vec<Vec3>, y: Vec<Vec3>, w: Vec<f32>, h: f32, c: Vec3, r: f32, n: usize, ends: [f32; 5], grain: f32, len: f32 }
/// Where a point lies on a lock: signed distance, direction root to tip, position along it 0..1, distance across in metres, strand number.
#[derive(Clone, Copy)]
pub struct OnLock { pub d: f32, pub dir: Vec3, pub t: f32, pub side: f32, pub strand: u32 }
impl Sweep {
    pub fn new(path: &[Vec3], w: f32, taper: &[f32], h: f32) -> Self {
        let n = 10; let p = curve(path, n); let hc = Head::world(vec3(0.0, 0.02, 0.0));
        let y = (0..n).map(|i| { let t = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y); let o = (p[i] - hc).normalize_or(Vec3::Y); (o - t * o.dot(t)).normalize_or(Vec3::Z) }).collect();
        let ws = (0..n).map(|i| { let f = i as f32 / (n - 1) as f32 * (taper.len() - 1) as f32; let k = (f as usize).min(taper.len() - 2); w * lerp(taper[k], taper[k + 1], f - k as f32) }).collect();
        let c = p.iter().copied().sum::<Vec3>() / n as f32; let r = p.iter().map(|q| q.distance(c)).fold(0.0, f32::max) + w * 1.3; let len = p.windows(2).map(|q| q[0].distance(q[1])).sum::<f32>().max(1e-4); Sweep { p, y, w: ws, h, c, r, n: 1, ends: [1.0; 5], grain: 0.0002, len }
    }
    /// Parts the outer half into `n` strands (at most 5), each ending somewhere between `short` and the full length.
    pub fn split(mut self, n: usize, short: f32, r: &mut Rng) -> Self { self.n = n.clamp(1, 5); for e in &mut self.ends { *e = r.range(short, 1.0) } let k = (r.range(0.0, self.n as f32) as usize).min(self.n - 1); self.ends[k] = 1.0; self }
    /// Depth of the strand relief along the lock (metres).
    pub fn grain(mut self, g: f32) -> Self { self.grain = g; self }
    pub fn sdf(&self, q: Vec3) -> f32 { let far = q.distance(self.c) - self.r; if far > 0.012 { return far } self.probe(q).d }
    /// Signed distance (approximate) with shallow, uneven strands along the lock (regular ones read as corduroy), and the place on it.
    pub fn probe(&self, q: Vec3) -> OnLock {
        const FROM: f32 = 0.42; let mut best = OnLock { d: f32::MAX, dir: Vec3::NEG_Y, t: 0.0, side: 0.0, strand: 0 }; let m = self.p.len() - 1; let wm = self.w[self.w.len() / 2].max(0.0012);
        for i in 0..m { let (a, b) = (self.p[i], self.p[i + 1]); let ab = b - a; let t = ((q - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0);
            let y = self.y[i].lerp(self.y[i + 1], t); let w = lerp(self.w[i], self.w[i + 1], t).max(0.0012); let h = self.h * (0.35 + 0.65 * (w / wm).min(1.0)); let r = q - (a + ab * t); let v = r.dot(y); let u = (r - y * v).length(); let dir = ab.normalize_or(Vec3::Y); let side = r.dot(dir.cross(y)); let tt = (i as f32 + t) / m as f32;
            let mut d = (((u / w).powi(2) + (v / h).powi(2)).sqrt() - 1.0) * w.min(h); let mut strand = 0;
            if self.n > 1 && tt > FROM { let part = smoothstep(FROM, FROM + 0.26, tt); let mut e = f32::MAX; let fw = wm / self.n as f32; let over = (r - y * v - dir.cross(y) * side).length();
                for k in 0..self.n { let x = ((tt - FROM) / (self.ends[k] - FROM)).max(0.0); let c = ((k as f32 + 0.5) / self.n as f32 * 2.0 - 1.0) * wm * (1.0 + 0.10 * part); let sw = (fw * 1.12 * (1.0 - x.min(1.0).powi(3)).max(0.0).sqrt()).max(0.0010); let sh = (self.h * (0.80 - 0.10 * (k % 2) as f32) * (0.35 + 0.65 * (sw / fw).min(1.0))).max(0.0012);
                    let g = ((((side - c) / sw).powi(2) + (over / sw).powi(2) + (v / sh).powi(2)).sqrt() - 1.0) * sw.min(sh) + (tt - self.ends[k]).max(0.0) * self.len; if g < e { e = g; strand = k as u32 } }
                d = lerp(d, e, part) }
            let ph = self.c.x * 210.0 + self.c.z * 170.0; d -= self.grain * ((side * 1130.0 + 2.6 * (side * 290.0 + ph).sin()).sin() + 0.6 * (side * 2100.0 + 3.0 * (tt * 3.0 + ph).sin()).sin()) * 0.7 * smoothstep(0.0, 0.5, v / h);
            if d < best.d { best = OnLock { d, dir, t: tt, side, strand } } }
        best
    }
}

/// Loose hair as slim locks laid over a close cap: each one dark at the root, lighter at the tip, a little different from its neighbour. The locks carry the direction, the cap only closes the gaps.
pub struct Locks { pub m: MeshData, /// middle line and half width of every lock
    pub paths: Vec<(Vec<Vec3>, f32)>, col: Rgb, tip: Rgb, r: Rng }
impl Locks {
    pub fn new(col: Rgb, tip: Rgb, seed: u64) -> Self { Locks { m: MeshData::new(), paths: vec![], col, tip, r: Rng::new(seed) } }
    /// One lock along `path`, `w` = half width, `flat` = thickness over width, `n` rings with `segs` sides.
    pub fn lay(&mut self, path: &[Vec3], w: f32, flat: f32, n: usize, segs: u32) {
        self.paths.push((curve(path, 9), w)); let c = Head::world(vec3(0.0, 0.02, 0.0)); let shade = self.r.range(0.86, 1.12); let light = self.r.range(0.35, 0.75);
        let m = lock(&curve(path, n), &[w * 0.30, w * 0.95, w, w * 0.62, w * 0.05], flat, |p| (p - c).normalize_or(Vec3::Y), segs); let ring = segs as usize + 1; let last = m.verts.len() - 1; let (col, tip) = (self.col, self.tip);
        let mut m = set_paint(m, Mat::Hair, col); for (i, v) in m.verts.iter_mut().enumerate() {
            let u = if i == last { 1.0 } else { ((i / ring) as f32 / (n - 1) as f32).min(1.0) }; let over = (i % ring) as f32 / segs as f32; let top = (over * 2.0 * PI).sin(); // the side that lies on the head stays dark
            let k = shade * lerp(0.66, 1.0, smoothstep(0.0, 0.45, u)) * (0.86 + 0.16 * top); let c = mul_rgb(mix_rgb(col, tip, light * smoothstep(0.30, 1.0, u)), k); v.col[..3].copy_from_slice(&c); v.uv = [v.uv[0] / 0.3, v.uv[1] / 0.3] }
        self.m.append(&m);
    }
    /// The same through points on the scalp given as (azimuth, elevation, height over the skull).
    pub fn on(&mut self, h: &Head, p: &[(f32, f32, f32)], w: f32, flat: f32, n: usize, segs: u32) { let q: Vec<Vec3> = p.iter().map(|(a, e, l)| scalp(h, *a, *e, *l)).collect(); self.lay(&q, w, flat, n, segs) }
    pub fn rng(&mut self) -> &mut Rng { &mut self.r }
}

/// Close-cut curly hair: small coils packed over a cap, each with its own spiral.
pub struct Coils { b: Vec<(Vec3, f32, Vec3)>, line: Line }
impl Coils {
    /// `n` coils spread evenly over the head above `line`, radius `side` near the hairline growing to `top` on the crown.
    pub fn new(h: &Head, line: Line, n: usize, side: f32, top: f32, seed: u64) -> Self {
        let mut r = Rng::new(seed); let c = Head::world(vec3(0.0, 0.02, 0.0)); let mut b = vec![];
        for i in 0..n { let el = lerp(-0.62, 0.995, (i as f32 + 0.5) / n as f32).asin().to_degrees() + r.range(-2.0, 2.0); let az = (i as f32 * 137.508 + 180.0).rem_euclid(360.0) - 180.0; let p = scalp(h, az, el.min(89.0), 0.0); let q = Head::local(p); let e = q.y - line.at(q); let e = e + 0.010 * (noise3(p * 60.0, 13) - 0.5); if e < -0.0005 { continue }
            let rad = lerp(side, top, smoothstep(0.030, 0.085, q.y)) * r.range(0.82, 1.18) * lerp(0.72, 1.0, smoothstep(0.0, 0.020, e)); let out = (p - c).normalize_or(Vec3::Y); b.push((p + out * rad * 0.75, rad, (out + r.on_sphere() * 0.55).normalize_or(out))) }
        Coils { b, line }
    }
    pub fn sdf(&self, h: &Head, thick: f32, p: Vec3) -> f32 {
        let base = h.skull(p); if base > 0.045 { return base - 0.025 } let q = Head::local(p); let e = q.y - self.line.at(q) + 0.008 * (noise3(p * 75.0, 29) - 0.5); let mut d = si(base - thick * (0.10 + 0.90 * smoothstep(0.0, 0.022, e)), -e * 0.8, 0.005);
        for (c, r, ax) in &self.b { let q = p - *c; let l2 = q.length_squared(); if l2 > (r * 2.0).powi(2) { continue } let l = l2.sqrt(); let x = ax.any_orthonormal_vector(); let (u, v) = (q.dot(x), q.dot(ax.cross(x))); let g = (v.atan2(u) + vec2(u, v).length() / r * 7.5).sin(); d = su(d, l - r * (0.96 + 0.10 * g), 0.0022) }
        d
    }
}
/// Everything that grew on one head: slim locks, coils, a cap and a beard. Answers where a strand runs, for the baker.
#[derive(Default)]
pub struct Grown { pub locks: Vec<(Vec<Vec3>, f32)>, pub coils: Option<Coils>, pub line: Line, pub thick: f32, /// thickness, drop below the chin, cheek line
    pub beard: Option<[f32; 3]> }
impl Grown {
    pub fn cap(&self, h: &Head, p: Vec3) -> f32 { cap(h, self.line, self.thick, |q| 0.0009 * noise3(q * 170.0, 3))(p) }
    pub fn coiled(&self, h: &Head, p: Vec3) -> f32 { match &self.coils { Some(c) => c.sdf(h, self.thick, p), None => self.cap(h, p) } }
    pub fn beard(&self, h: &Head, p: Vec3) -> f32 { match self.beard { Some([t, drop, cheek]) => beard(h, t, drop, cheek)(p), None => h.sdf(p) } }
    /// Direction root to tip, place along the strand 0..1, distance across it in metres, number of the strand.
    pub fn flow(&self, p: Vec3) -> (Vec3, f32, f32, u32) {
        let mut best = (f32::MAX, Vec3::NEG_Y, 0.5, 0.0, 0u32); let c0 = Head::world(vec3(0.0, 0.02, 0.0));
        for (i, (q, w)) in self.locks.iter().enumerate() { let m = q.len() - 1; for k in 0..m { let ab = q[k + 1] - q[k]; let t = ((p - q[k]).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0); let r = p - q[k] - ab * t; let d = r.length() / w; if d < best.0 { let dir = ab.normalize_or(Vec3::NEG_Y); let side = dir.cross((p - c0).normalize_or(Vec3::Y)).normalize_or(Vec3::X); best = (d, dir, (k as f32 + t) / m as f32, r.dot(side), i as u32) } } }
        if let Some(c) = &self.coils { for (i, (b, r, ax)) in c.b.iter().enumerate() { let q = p - *b; let d = q.length() / r; if d < best.0 { let rho = q - *ax * q.dot(*ax); best = (d, ax.cross(q).normalize_or(Vec3::NEG_Y), (rho.length() / r).min(1.0), rho.length(), 1000 + i as u32) } } }
        if best.0 > 2.5 { let n = (p - c0).normalize_or(Vec3::Y); let down = (Vec3::NEG_Y - n * n.dot(Vec3::NEG_Y)).normalize_or(Vec3::Z); let side = down.cross(n); return (down, 0.4, p.dot(side), 0) } // beard and cropped sides fall down
        (best.1, best.2, best.3, best.4 + 1)
    }
}
