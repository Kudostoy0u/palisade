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
/// Thin hair layer following the skull. `groove(q)` returns carved relief (metres, + = raised).
pub fn cap<'a>(h: &'a Head, line: Line, thick: f32, groove: impl Fn(Vec3) -> f32 + Sync + 'a) -> impl Fn(Vec3) -> f32 + Sync + 'a {
    move |p: Vec3| { let q = Head::local(p); let l = line.at(q); let e = q.y - l; let t = thick * (0.30 + 0.70 * smoothstep(0.0, 0.035, e)); let mut d = h.skull(p) - t; if d < 0.02 { d -= groove(q) * smoothstep(0.0, 0.012, e) } si(d, -e * 0.8, 0.005) }
}
pub fn head_box() -> (Vec3, Vec3) { (vec3(-0.13, 1.58, -0.15), vec3(0.13, 1.90, 0.15)) }
/// Mesh a hair field, colour it with depth-dependent tone and add it head-locked.
pub fn hair_mesh(f: &Field, lo: Vec3, hi: Vec3, cell: f32, tris: usize, col: Rgb) -> MeshData {
    let m = reduce(&nets(lo, hi, cell, 0.0024, f), tris, &|_| 0.28); set_paint(m, Mat::Hair, col).map(|v| { let q = Head::local(v.p()); let (p, n) = (v.p(), v.n()); let x = n.any_orthonormal_vector(); let y = n.cross(x); let r = 0.0055; let lap = (f(p + x * r) + f(p - x * r) + f(p + y * r) + f(p - y * r)) * 0.25 / r; // valleys between masses go deep, crests catch light
        let k = 0.95 + 0.10 * smoothstep(-0.05, 0.12, q.y) + 0.06 * noise3(v.p() * 70.0, 9) + ((lap - 0.06) * 1.5).clamp(-0.45, 0.22); let c = mul_rgb([v.col[0], v.col[1], v.col[2]], k); v.col[..3].copy_from_slice(&c) })
}
/// One carved lock from root through via points; root width -> tip. `out` pushes flat side away from the head centre.
pub fn tuft(path: &[Vec3], w: f32, taper: &[f32], flat: f32, col: Rgb) -> MeshData {
    let c = Head::world(vec3(0.0, 0.02, 0.0)); let ws: Vec<f32> = taper.iter().map(|t| t * w).collect(); let n = (path.len() * 2).clamp(5, 7);
    set_paint(lock(&curve(path, n), &ws, flat, |p| (p - c).normalize_or(Vec3::Y), 5), Mat::Hair, col).map(|v| { let k = v.uv[1] / 0.3; v.uv = [v.uv[0] / 0.3, k] })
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
    move |p: Vec3| { let q = Head::local(p); let a = q.x.abs(); let line = lerp(0.004, -0.046 + cheek, smoothstep(0.004, 0.072, q.z)) - 0.024 * smoothstep(0.012, 0.034, a) * smoothstep(0.078, 0.052, a) * smoothstep(0.030, 0.060, q.z) + 0.0016 * noise3(q * 110.0, 9); // cheek line dips below the cheekbone, edge is broken
        
        let mut d = h.sdf(p); let tt = t * (0.35 + 0.65 * smoothstep(line, line - 0.030, q.y)); d -= tt; if d > 0.05 { return d }
        if drop > 0.0 { d = su(d, ellipsoid(q, vec3(0.0, -0.112 - drop * 0.45, 0.070), vec3(0.034, 0.024 + drop * 0.6, 0.026)), 0.020) }
        let ang = q.x.atan2(q.z + 0.01); let flow = (ang * 30.0 + 2.0 * noise3(q * 60.0, 4) + q.y * 40.0 * q.x.signum()).sin().abs(); d -= 0.0024 * (flow - 0.5);
        d = si(d, q.y - line, 0.005); d = si(d, 0.006 - q.z - 0.10 * (q.y + 0.03).max(0.0), 0.006); d = d.max(-0.150 - drop - q.y); let low = -0.108 - 0.35 * (q.z - 0.078).min(0.0); let _ = low;
        // clear the mouth
        let m = ellipsoid(vec3(a, q.y, q.z), vec3(0.0, -0.0705, 0.098), vec3(0.0235 * h.f.mouth_w + 0.002, 0.0125 * h.f.lip.max(0.8), 0.030)); ss(d, m, 0.004) }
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
