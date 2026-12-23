//! Sculpting vocabulary for high-detail sources. Displacements are metres OUTWARD: a field becomes `body(p) - folds.at(p)`.
//! Order of work: big folds first ([`Folds::drape`], [`Folds::pull`]), then compression ([`Folds::bunch`]), then seams. Fine texture belongs in the painter.
use glam::*;
use pal_core::math::sdf::*;
use pal_core::math::*;
use pal_core::mesh::{tube, MeshData};
use std::f32::consts::{PI, TAU};

/// Central-difference gradient (tetrahedron, four samples).
pub fn grad(f: &crate::Field, p: Vec3, e: f32) -> Vec3 { let k = [vec3(1.0, -1.0, -1.0), vec3(-1.0, -1.0, 1.0), vec3(-1.0, 1.0, -1.0), Vec3::ONE]; k.iter().map(|d| *d * f(p + *d * e)).sum() }

/// One fold: a ridge along a quadratic curve. The lee side falls faster than the windward side, as in real cloth.
#[derive(Clone, Copy)]
struct Fold { p: [Vec3; 9], w0: f32, w1: f32, h: f32, side: Vec3, fade: (f32, f32), lo: Vec3, hi: Vec3 }
#[derive(Clone, Default)]
pub struct Folds { f: Vec<Fold> }
impl Folds {
    pub fn new() -> Self { Self::default() }
    /// Ridge from `a` via `mid` to `b`; width grows from `w.0` to `w.1`, `h` high, fading over the first and last share `fade` of the length.
    pub fn ridge(&mut self, a: Vec3, mid: Vec3, b: Vec3, w: (f32, f32), h: f32, side: Vec3, fade: (f32, f32)) -> &mut Self {
        let p: [Vec3; 9] = std::array::from_fn(|i| { let t = i as f32 / 8.0; a * (1.0 - t).powi(2) + mid * 2.0 * t * (1.0 - t) + b * t * t }); let r = w.0.max(w.1) * 3.2; let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |s, q| (s.0.min(*q), s.1.max(*q)));
        self.f.push(Fold { p, w0: w.0, w1: w.1, h, side, fade, lo: lo - r, hi: hi + r }); self
    }
    /// Cloth pulled tight between two points (button to armpit, strap to waist): `n` sharp ridges that fan out towards `b`.
    pub fn pull(&mut self, a: Vec3, b: Vec3, spread: Vec3, n: usize, w: f32, h: f32, seed: u64) -> &mut Self {
        let mut r = Rng::new(seed); for i in 0..n { let k = (i as f32 + 0.5) / n as f32 - 0.5; let k = k + r.range(-0.12, 0.12) / n as f32; let e = b + spread * k * 2.0; let l = r.range(0.72, 1.0); let e = a.lerp(e, l); let m = a.lerp(e, 0.5) + spread * k * r.range(0.1, 0.5) - Vec3::Y * a.distance(b) * r.range(0.0, 0.08); self.ridge(a, m, e, (w * 0.55, w * r.range(0.9, 1.4)), h * r.range(0.65, 1.0), spread.normalize_or(Vec3::Y), (0.18, 0.55)); } self
    }
    /// Compression rings round a limb (inside of elbow, back of knee, boot top): alternating half rings with a zig-zag, strongest at `dir`.
    pub fn bunch(&mut self, c: Vec3, axis: Vec3, r: f32, dir: Vec3, n: usize, pitch: f32, h: f32, seed: u64) -> &mut Self {
        let mut g = Rng::new(seed); let ax = axis.normalize_or(Vec3::Y); let d = (dir - ax * dir.dot(ax)).normalize_or(ax.any_orthonormal_vector()); let s = ax.cross(d);
        for i in 0..n { let k = i as f32 - (n as f32 - 1.0) * 0.5; let o = c + ax * (k * pitch + g.range(-0.2, 0.2) * pitch); let tilt = if i % 2 == 0 { 1.0 } else { -1.0 } * pitch * g.range(0.35, 0.8); let reach = g.range(1.0, 1.45); let turn = g.range(-0.35, 0.35); let at = |a: f32, z: f32| o + (d * (a + turn).cos() + s * (a + turn).sin()) * r + ax * z; self.ridge(at(-reach, -tilt), at(0.0, 0.0) * 1.0 + d * r * 0.45, at(reach, tilt), (pitch * 0.30, pitch * 0.38), h * g.range(0.7, 1.0) * (1.0 - 0.35 * (k / n as f32 * 2.0).abs()), ax, (0.35, 0.35)); } self
    }
    /// Hanging cloth: broad folds that start flat at `top` and open towards the hem. `at(u, v)` maps 0..1 around and 0..1 down onto the cloth.
    pub fn drape(&mut self, at: impl Fn(f32, f32) -> Vec3, n: usize, w: f32, h: f32, seed: u64) -> &mut Self {
        let mut r = Rng::new(seed); for i in 0..n { let u = (i as f32 + 0.5 + r.range(-0.28, 0.28)) / n as f32; let v0 = r.range(0.05, 0.3); let u1 = u + r.range(-0.25, 0.25) / n as f32; let (a, m, b) = (at(u, v0), at((u + u1) * 0.5, 0.55), at(u1, 1.0)); let side = (at(u1 + 0.02, 0.9) - at(u1 - 0.02, 0.9)).normalize_or(Vec3::X); self.ridge(a, m * 2.0 - (a + b) * 0.5, b, (w * 0.5, w * r.range(0.9, 1.25)), h * r.range(0.6, 1.0), side, (0.5, 0.0)); } self
    }
    pub fn at(&self, p: Vec3) -> f32 {
        let (mut up, mut dn) = (0.0f32, 0.0f32);
        for f in &self.f { if p.cmplt(f.lo).any() || p.cmpgt(f.hi).any() { continue } let mut b = (f32::MAX, 0.0, Vec3::ZERO); for i in 0..8 { let (a, c) = (f.p[i], f.p[i + 1]); let e = c - a; let t = ((p - a).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0); let q = p - a - e * t; let d = q.length_squared(); if d < b.0 { b = (d, (i as f32 + t) / 8.0, q) } }
            let w = lerp(f.w0, f.w1, b.1); let d = b.0.sqrt(); let lee = if b.2.dot(f.side) > 0.0 { 0.72 } else { 1.25 }; let x = d / (w * lee); let e = (if f.fade.0 > 0.0 { smoothstep(0.0, f.fade.0, b.1) } else { 1.0 }) * (if f.fade.1 > 0.0 { 1.0 - smoothstep(1.0 - f.fade.1, 1.0, b.1) } else { 1.0 }); up = up.max(f.h * e * (-x * x).exp()); dn = dn.max(f.h * 0.45 * e * (-(d / (w * 1.9) - 0.75).powi(2) * 5.0).exp()) }
        up - dn * (1.0 - saturate(up / dn.max(1e-6) * 0.5))
    }
    pub fn len(&self) -> usize { self.f.len() }
    pub fn is_empty(&self) -> bool { self.f.is_empty() }
}

// ---- profiles across a line at signed distance `d` metres (positive = right piece), `s` metres along it
/// Two panels sewn together: groove, slight swell on both sides, and the pucker the thread pulls every `pitch`.
pub fn seam(d: f32, s: f32, depth: f32, pitch: f32) -> f32 { let a = d.abs(); let g = -depth * (-(a / 0.0016).powi(2)).exp(); let sw = depth * 0.55 * (-((a - 0.005) / 0.004).powi(2)).exp(); let pk = depth * 0.5 * (s / pitch * TAU + (s * 37.0).sin()).cos() * (-(a / 0.009).powi(2)).exp(); g + sw + pk }
/// Turned hem of width `w`: thicker band, soft roll at the edge (d = 0 at the edge, positive inwards) and a ridge at the stitch line.
pub fn hem(d: f32, w: f32, t: f32) -> f32 { if d < 0.0 { return 0.0 } t * (1.0 - smoothstep(w, w + 0.002, d)) + t * 0.6 * (-((d - 0.002) / 0.002).powi(2)).exp() - t * 0.5 * (-((d - w * 0.82) / 0.0012).powi(2)).exp() }
/// Round cord sewn into a seam.
pub fn piping(d: f32, r: f32) -> f32 { (r * r - d * d).max(0.0).sqrt() - 0.4 * r * (-((d.abs() - r * 1.3) / (r * 0.4)).powi(2)).exp() }
/// Diamond quilting: `q` metres on the cloth. Returns (height, distance to the nearest stitch line).
pub fn quilt(q: Vec2, size: f32, depth: f32) -> (f32, f32) { let r = vec2(q.x + q.y, q.x - q.y) / (size * 2f32.sqrt()); let c = (r - r.round()).abs() * size; let d = c.min_element(); let k = vec2((r.x * PI).sin(), (r.y * PI).sin()); (depth * (k.x * k.y).abs().sqrt(), d) }
/// Lacing between two eyelet rows: tubes over `rows` crossings. `at(side -1..1, k 0..1)` gives a point on the boot, `n` the outward direction.
pub fn laces(rows: usize, r: f32, at: impl Fn(f32, f32) -> Vec3, n: impl Fn(Vec3) -> Vec3) -> MeshData {
    let mut o = MeshData::new(); for i in 0..rows { let (a, b) = (i as f32 / rows as f32, (i as f32 + 1.0) / rows as f32); for s in [-1.0, 1.0] { let lift = if (i % 2 == 0) == (s > 0.0) { 2.0 } else { 0.9 }; let path: Vec<Vec3> = (0..=8).map(|k| { let t = k as f32 / 8.0; let p = at(lerp(-s, s, t), lerp(a, b, t)); p + n(p) * r * (0.6 + lift * (t * PI).sin()) }).collect(); o.append(&tube(&path, &[r], 7)); } } o
}
/// Lock of hair: a tapering clump with strand grooves. Smooth-union several for a hairstyle.
pub fn clump(p: Vec3, root: Vec3, mid: Vec3, tip: Vec3, r: f32, strands: f32, seed: u32) -> f32 {
    let (mut b, mut at) = (f32::MAX, (0.0, Vec3::ZERO, Vec3::Y)); let q = |t: f32| root * (1.0 - t).powi(2) + mid * 2.0 * t * (1.0 - t) + tip * t * t; let mut a = root; for i in 0..7 { let c = q((i + 1) as f32 / 7.0); let e = c - a; let t = ((p - a).dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0); let v = p - a - e * t; let d = v.length(); if d < b { b = d; at = ((i as f32 + t) / 7.0, v, e.normalize_or(Vec3::Y)) } a = c }
    let (t, v, e) = at; let w = r * (0.55 + 1.1 * t * (1.0 - t) * 1.6) * (1.0 - t.powi(3)).max(0.04).sqrt(); let (x, y) = pal_core::hero::basis(e); let an = v.dot(y).atan2(v.dot(x)); let g = (an * strands + (hash2(seed as i32, 1, 5) + t * 0.4) * TAU).sin() * 0.5 + (an * strands * 2.3 + seed as f32).sin() * 0.3; b - w * (1.0 + g * 0.09)
}
/// Finger nail: slightly raised plate on a finger tip; combine with `min`. `f` = direction of the finger, `up` = back of the hand.
pub fn nail(p: Vec3, tip: Vec3, f: Vec3, up: Vec3, r: f32) -> f32 { let s = f.cross(up).normalize_or(Vec3::X); let q = p - tip - up * r * 0.72; let l = vec3(q.dot(s), q.dot(up) + q.dot(s).powi(2) / (r * 2.6), q.dot(f) + r * 0.35); let d = vec3(l.x.abs() - r * 0.52, l.y.abs() - r * 0.13, l.z.abs() - r * 0.62); d.max(Vec3::ZERO).length() + d.max_element().min(0.0) - r * 0.12 }
/// Knuckle swell plus two skin creases across the finger.
pub fn knuckle(p: Vec3, c: Vec3, f: Vec3, up: Vec3, r: f32) -> f32 { let q = p - c; let z = q.dot(f); let u = saturate(q.dot(up) / r); let g = (-(z / (r * 0.7)).powi(2)).exp(); r * (0.14 * g * (0.4 + 0.6 * u) - 0.05 * u * ((-(z / (r * 0.10)).powi(2)).exp() + (-((z - r * 0.28) / (r * 0.08)).powi(2)).exp() * 0.7)) }
/// Outer ear about `r` high, `out` = away from the head, `front` = towards the face. Union with the head, k about 0.004.
pub fn ear(p: Vec3, c: Vec3, out: Vec3, front: Vec3, r: f32) -> f32 {
    let up = Vec3::Y; let q = p - c; let o = (out - front * 0.45).normalize_or(out); let l = vec3(q.dot(front), q.dot(up), q.dot(o)) / r; let l = vec3(l.x + l.y * 0.18, l.y, l.z - 0.12 * l.x.min(0.0).abs()); let bowl = ellipsoid(l, Vec3::ZERO, vec3(0.34, 0.52, 0.12)); let rim = (vec2((l.xy() / vec2(0.36, 0.55)).length() - 0.86, (l.z - 0.12) / 0.4)).length() * 0.36 - 0.052; let rim = if l.x > 0.22 && l.y < 0.12 { rim + (l.x - 0.22) * 0.8 } else { rim };
    let inner = (vec2((((l.xy() - vec2(0.05, -0.05)) / vec2(0.24, 0.36)).length() - 0.8) * 0.26, l.z - 0.09)).length() - 0.035; let lobe = sphere(l, vec3(0.08, -0.47, 0.04), 0.105); let tragus = sphere(l, vec3(0.24, -0.06, 0.08), 0.07); let hole = sphere(l, vec3(0.15, -0.1, 0.13), 0.12); su(su(ss(su(bowl, rim, 0.05), -hole, 0.05), su(inner, lobe, 0.08), 0.05), tragus, 0.06) * r
}
/// Contour of `g = 0` on a mesh as polylines (closed ones repeat the first point): turns a pattern mask into a sewing line.
pub fn contour(m: &MeshData, g: &dyn Fn(Vec3) -> f32) -> Vec<Vec<Vec3>> {
    use std::collections::HashMap; let v: Vec<f32> = m.verts.iter().map(|v| { let x = g(v.p()); if x == 0.0 { 1e-9 } else { x } }).collect(); let key = |p: Vec3| (p * 20000.0).round().as_ivec3(); let mut ends: HashMap<IVec3, Vec<usize>> = HashMap::new(); let mut seg: Vec<(Vec3, Vec3)> = vec![];
    for c in m.idx.chunks(3) { let c = [c[0] as usize, c[1] as usize, c[2] as usize]; let mut q = vec![]; for k in 0..3 { let (a, b) = (c[k], c[(k + 1) % 3]); if (v[a] < 0.0) != (v[b] < 0.0) { let (pa, pb) = (m.verts[a].p(), m.verts[b].p()); q.push(pa.lerp(pb, v[a] / (v[a] - v[b]))) } } if q.len() == 2 && key(q[0]) != key(q[1]) { for p in &q { ends.entry(key(*p)).or_default().push(seg.len()) } seg.push((q[0], q[1])) } }
    let mut used = vec![false; seg.len()]; let mut out = vec![];
    for i in 0..seg.len() { if used[i] { continue } used[i] = true; let mut l = std::collections::VecDeque::from([seg[i].0, seg[i].1]); for back in [false, true] { loop { let e = if back { l[0] } else { l[l.len() - 1] }; let Some(j) = ends.get(&key(e)).and_then(|v| v.iter().copied().find(|j| !used[*j])) else { break }; used[j] = true; let n = if key(seg[j].0) == key(e) { seg[j].1 } else { seg[j].0 }; if back { l.push_front(n) } else { l.push_back(n) } } } out.push(l.into()) }
    out
}
