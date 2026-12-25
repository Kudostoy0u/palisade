//! What grows wild and can be eaten: windfall apple, saltberry bush (full and picked), tincap mushrooms, cabbage. pal_sandbox places and registers them
//! under its own names (`sandbox/<name>`); the paint is in bake/forage.rs. Every plant stands on y = 0 with its origin in the middle, turned only about Y.
//! The painter needs to know where a point lies on its leaf, berry or cap, so the shapes are described here and both sides ask the same description.
use crate::tk::*;
use pal_core::math::{lerp, noise2, noise3, Rng};
use pal_core::mesh::{lathe, sphere, tube};
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const APPLE: Pt = pt(Mat::Flat, 0xCF3B26, 0.0);
pub const STEM: Pt = pt(Mat::Flat, 0x6E4E30, 0.0);
pub const APPLE_LEAF: Pt = pt(Mat::Flat, 0x5C8A38, 0.0);
pub const TWIG: Pt = pt(Mat::Flat, 0x8E4C3A, 0.0);
pub const SALT_LEAF: Pt = pt(Mat::Flat, 0x7F9C72, 0.0);
pub const BERRY: Pt = pt(Mat::Flat, 0xE2553F, 0.0);
pub const CAP: Pt = pt(Mat::Flat, 0x9DAEB6, 0.0);
pub const GILL: Pt = pt(Mat::Flat, 0xB9916F, 0.0);
pub const STALK: Pt = pt(Mat::Flat, 0xE4D7BC, 0.0);
pub const HEART: Pt = pt(Mat::Flat, 0xC6D98C, 0.0);
pub const WRAP: Pt = pt(Mat::Flat, 0xA9C676, 0.0);
pub const OUTER: Pt = pt(Mat::Flat, 0x6F9C63, 0.0);

/// A blade that grows from its foot along +Z with its upper side to +Y. `bend` and `cup` are curvatures (1 / radius) along and across it: positive curls the
/// tip and the sides upwards. `ruffle` is the height of the waves at the margin.
#[derive(Clone, Copy)]
pub struct Leaf { pub at: Mat4, pub len: f32, pub w: f32, pub bend: f32, pub cup: f32, pub ruffle: f32, pub thick: f32, pub broad: bool, pub phase: f32 }
impl Leaf {
    /// Half width at `t` (0 foot .. 1 tip).
    pub fn half(&self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0); self.w * if self.broad { (t.powf(0.5) * (1.0 - t.powi(7)).max(0.0).sqrt()).max(0.22 * (1.0 - t)) } else { ((PI * t.powf(1.30)).sin().max(0.0)).powf(0.75).max(0.13 * (1.0 - t)) }
    }
    fn wave(&self, u: f32, t: f32) -> f32 { self.ruffle * u * u * t * ((t * 12.0 + self.phase).sin() + 0.4 * (t * 23.0 + u * 2.0 + self.phase * 2.0).sin()) }
    /// Point `h` above the middle of the blade, in the plant's space; `u` runs from -1 to 1 across.
    pub fn point(&self, u: f32, t: f32, h: f32) -> Vec3 {
        let (s, x, h) = (t * self.len, u * self.half(t), h + self.wave(u, t)); let arc = |k: f32, s: f32, h: f32| if k.abs() < 1e-3 { (s, h) } else { let a = k * s; (a.sin() * (1.0 / k - h), 1.0 / k - a.cos() * (1.0 / k - h)) };
        let (x, up) = arc(self.cup, x, h); let (z, y) = arc(self.bend, s, up); self.at.transform_point3(vec3(x, y, z))
    }
    /// Where a point lies on this blade: across, along, and how far away it is (metres). The inverse of `point`.
    pub fn find(&self, p: Vec3) -> (f32, f32, f32) {
        let q = self.at.inverse().transform_point3(p); let flat = |k: f32, s: f32, h: f32| if k.abs() < 1e-3 { (s, h) } else { let (a, b) = (s * k, 1.0 - h * k); (a.atan2(b) / k, (1.0 - a.hypot(b)) / k) };
        let (s, up) = flat(self.bend, q.z, q.y); let (x, h) = flat(self.cup, q.x, up); let t = s / self.len; let half = self.half(t).max(self.w * 0.10); let u = x / half;
        (u.clamp(-1.0, 1.0), t.clamp(0.0, 1.0), (h - self.wave(u.clamp(-1.0, 1.0), t.clamp(0.0, 1.0))).abs() + (u.abs() - 1.0).max(0.0) * half + (t - t.clamp(0.0, 1.0)).abs() * self.len)
    }
    /// Solid blade with a thin rim, `nu` (even) by `nv` fields on each side.
    fn mesh(&self, nu: usize, nv: usize) -> MeshData {
        let mut m = MeshData::new(); for side in [1.0f32, -1.0] { let first = m.verts.len() as u32;
            for j in 0..=nv { for i in 0..=nu { let (u, s) = (i as f32 / nu as f32 * 2.0 - 1.0, j as f32 / nv as f32); let t = s - 0.62 * (s * TAU).sin() / TAU; let belly = (1.0 - u * u) * (1.0 - 0.6 * t); m.verts.push(Vertex::new(self.point(u, t, side * self.thick * 0.5 * belly), Vec3::Y, vec2(u * self.half(t), t * self.len))) } }
            let id = |i: usize, j: usize| first + (j * (nu + 1) + i) as u32;
            for j in 0..nv { for i in 0..nu { let (a, b, c, d) = (id(i, j), id(i + 1, j), id(i, j + 1), id(i + 1, j + 1)); for t in [[a, c, b], [b, c, d]] { let q = t.map(|k| Vec3::from(m.verts[k as usize].pos)); if (q[1] - q[0]).cross(q[2] - q[0]).length() < 1e-9 { continue } m.idx.extend(if side > 0.0 { t } else { [t[0], t[2], t[1]] }) } } } }
        m.compact().smooth_normals(75.0)
    }
}
/// The leaf nearest to a point: its number, across, along.
pub fn nearest(l: &[Leaf], p: Vec3) -> (usize, f32, f32) { let (mut best, mut o) = (f32::MAX, (0, 0.0, 0.0)); for (i, q) in l.iter().enumerate() { let (u, t, d) = q.find(p); if d < best { (best, o) = (d, (i, u, t)) } } o }
fn put(at: Vec3, turn: f32, lift: f32) -> Mat4 { Mat4::from_translation(at) * Mat4::from_rotation_y(turn) * Mat4::from_rotation_x(-lift) }

/// Radius of the apple, and how it lies: on its side, stem up to the right.
pub const APPLE_R: f32 = 0.066;
pub fn apple_pose() -> Mat4 { Mat4::from_translation(vec3(0.0, APPLE_R * 0.945, 0.0)) * Mat4::from_rotation_x(0.2) * Mat4::from_rotation_z(0.5) }
pub fn apple_leaf() -> Leaf { Leaf { at: apple_pose() * put(vec3(0.0060, APPLE_R * 1.02, 0.0030), 0.9, 0.30), len: 0.078, w: 0.0225, bend: -9.0, cup: 14.0, ruffle: 0.0016, thick: 0.0016, broad: false, phase: 0.4 } }
pub fn apple_asm() -> Asm {
    let r = APPLE_R; let mut a = Asm::default();
    let p: Vec<Vec2> = (0..=20).map(|i| { let a = i as f32 / 20.0; let th = (a - 0.5) * PI; let x = if i == 0 || i == 20 { 0.0 } else { th.cos().max(0.0).powf(0.8) * (0.94 + 0.10 * a) };
        vec2(x * r, (th.sin() * 0.88 - if a > 0.5 { 0.34 * (-x * x * 9.0).exp() } else { -0.16 * (-x * x * 12.0).exp() }) * r) }).collect();
    let mut body = lathe(&p, 30); for v in &mut body.verts { let a = v.pos[2].atan2(v.pos[0]); let k = 1.0 + 0.030 * (a * 5.0).cos() * (0.6 - v.pos[1] / r).clamp(0.0, 1.0) + 0.020 * (a + 0.7).sin(); v.pos[0] *= k; v.pos[2] *= k }
    a.add(body.smooth_normals(60.0).transform(apple_pose()).pt(APPLE));
    // thin where it hung, thicker at the twig
    a.add(tube(&spline(&[vec3(0.0, r * 0.42, 0.0), vec3(0.003, r * 0.85, 0.002), vec3(0.010, r * 1.12, 0.004), vec3(0.020, r * 1.34, 0.006)], 2), &[0.0034, 0.0027, 0.0024, 0.0024, 0.0025, 0.0031, 0.0044], 8).transform(apple_pose()).pt(STEM));
    // dried flower at the lower end
    for k in 0..5 { let t = k as f32 / 5.0 * TAU; a.add(tube(&[vec3(t.cos() * 0.0030, -r * 0.70, t.sin() * 0.0030), vec3(t.cos() * 0.0062, -r * 0.79, t.sin() * 0.0062), vec3(t.cos() * 0.0100, -r * 0.82, t.sin() * 0.0100)], &[0.0020, 0.0017, 0.0004], 4).transform(apple_pose()).pt(STEM)); }
    a.add(apple_leaf().mesh(4, 9).pt(APPLE_LEAF)); a
}

/// The bush: red runners, thick grey-green leaves, berries in trusses over the ends. Full and picked share every number, so a picked bush keeps its shape.
pub struct Bush { pub twigs: Vec<[Vec3; 3]>, pub leaves: Vec<Leaf>, /// centre, radius, ripeness
    pub berries: Vec<(Vec3, f32, f32)> }
pub fn bush() -> Bush {
    let mut g = Rng::new(77); let mut b = Bush { twigs: vec![], leaves: vec![], berries: vec![] };
    for k in 0..13 { let a = k as f32 * 2.4 + g.range(-0.2, 0.2); let inner = k % 3 == 0; let len = if inner { g.range(0.10, 0.17) } else { g.range(0.22, 0.33) }; let d = vec3(a.cos(), 0.0, a.sin()); let top = if inner { g.range(0.20, 0.27) } else { g.range(0.10, 0.18) }; let end = d * len + Vec3::Y * top; let mid = d * len * 0.45 + Vec3::Y * top * 0.95; b.twigs.push([d * 0.012 + Vec3::Y * 0.004, mid, end]);
        let on = |t: f32| mid * (2.0 * t * (1.0 - t)) + end * t * t; let face = FRAC_PI_2 - a;
        for q in 0..6 { let t = 0.26 + q as f32 * 0.148; let side = if q == 5 { 0.0 } else if q % 2 == 0 { 1.0 } else { -1.0 }; let l = g.range(0.105, 0.140) * (1.0 - 0.05 * q as f32);
            b.leaves.push(Leaf { at: put(on(t.min(1.0)), face + side * g.range(0.75, 1.05), g.range(0.20, 1.00) * if q == 5 { -0.25 } else { 1.0 }), len: l, w: l * g.range(0.29, 0.36), bend: -g.range(3.0, 7.0), cup: g.range(9.0, 16.0), ruffle: 0.0016, thick: 0.0060, broad: false, phase: g.range(0.0, 6.0) }); }
        for q in 0..3 { let t = q as f32 * 2.1 + a; let o = vec3(t.cos() * 0.024, 0.030 + 0.012 * (q % 2) as f32, t.sin() * 0.024) + vec3(g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0)) * 0.006; let (r, ripe) = (g.range(0.0205, 0.0265), g.f()); if k % 2 == 0 { b.berries.push((end + o, r, ripe)) } } }
    b
}
fn saltberry_asm(full: bool) -> Asm {
    let b = bush(); let mut a = Asm::default(); let q = |t: &[Vec3; 3], s: f32| t[0] * (1.0 - s) * (1.0 - s) + t[1] * 2.0 * s * (1.0 - s) + t[2] * s * s;
    for t in &b.twigs { let p: Vec<Vec3> = (0..=5).map(|i| q(t, i as f32 / 5.0)).collect(); a.add(tube(&p, &[0.0085, 0.0075, 0.0066, 0.0056, 0.0048, 0.0036], 5).pt(TWIG)); }
    for l in &b.leaves { a.add(l.mesh(2, 5).pt(SALT_LEAF)); }
    if full { for (c, r, _) in &b.berries { a.add(sphere(*r, 10).at(*c).pt(BERRY)); let foot = b.twigs.iter().map(|t| t[2]).min_by(|x, y| x.distance(*c).total_cmp(&y.distance(*c))).unwrap_or(*c); a.add(tube(&[foot, *c - Vec3::Y * r * 0.6], &[0.0022, 0.0018], 3).pt(TWIG)); } }
    // moves with the wind, more the higher it is
    for v in &mut a.0.verts { v.pos[1] = v.pos[1].max(0.0); v.wind = (v.pos[1] * 260.0).clamp(0.0, 70.0) as u8 } a
}
pub fn saltberry_full() -> Asm { saltberry_asm(true) }
pub fn saltberry_bare() -> Asm { saltberry_asm(false) }

/// The three caps of a family: place, height, radius, seed.
pub fn caps() -> [(Mat4, f32, f32, u32); 3] {
    [(Mat4::from_rotation_z(0.05), 0.150, 0.085, 3), (Mat4::from_translation(vec3(0.085, 0.0, 0.050)) * Mat4::from_rotation_y(0.7) * Mat4::from_rotation_z(-0.22), 0.100, 0.060, 5), (Mat4::from_translation(vec3(-0.070, 0.0, 0.055)) * Mat4::from_rotation_x(-0.25), 0.065, 0.038, 9)]
}
/// How a cap sits on its stalk.
pub fn tip() -> Mat4 { Mat4::from_rotation_x(0.12) }
/// Outer side of a cap at `d` = 0 (middle) .. 1 (rim), in radii and heights.
pub fn dome(d: f32) -> f32 { 0.79 + 0.39 * (1.0 - d.powf(2.3)).max(0.0).powf(0.62) }
pub fn tincap_asm() -> Asm {
    let mut a = Asm::default();
    for (at, h, r, seed) in caps() {
        let wob = move |p: Vec3| { let t = p.z.atan2(p.x); let d = vec2(p.x, p.z).length() / r; let k = 1.0 + 0.045 * noise2(vec2(t.cos(), t.sin()) * 1.6, seed) * d; vec3(p.x * k, p.y + 0.035 * r * noise2(vec2(t.cos(), t.sin()) * 2.3, seed + 9) * d * d, p.z * k) };
        let stalk = lathe(&[vec2(0.0, 0.0), vec2(r * 0.31, 0.0), vec2(r * 0.355, h * 0.035), vec2(r * 0.355, h * 0.085), vec2(r * 0.31, h * 0.17), vec2(r * 0.25, h * 0.28), vec2(r * 0.20, h * 0.44), vec2(r * 0.18, h * 0.62), vec2(r * 0.21, h * 0.84)], 18).warp(move |p| p + vec3(1.0, 0.0, 0.4) * r * 0.10 * (p.y / h * PI).sin()); a.add(stalk.smooth_normals(60.0).transform(at).pt(STALK));
        // torn skirt
        let mut skirt = lathe(&[vec2(r * 0.18, h * 0.610), vec2(r * 0.28, h * 0.590), vec2(r * 0.41, h * 0.550), vec2(r * 0.43, h * 0.558), vec2(r * 0.32, h * 0.615), vec2(r * 0.18, h * 0.665)], 18); for v in &mut skirt.verts { let t = v.pos[2].atan2(v.pos[0]); let d = vec2(v.pos[0], v.pos[2]).length() / r; v.pos[1] -= h * 0.06 * ((d - 0.30) / 0.12).clamp(0.0, 1.0) * noise2(vec2(t.cos(), t.sin()) * 4.0, seed + 4); } a.add(skirt.smooth_normals(60.0).transform(at).pt(STALK));
        let under = lathe(&[vec2(r * 0.17, h * 0.84), vec2(r * 0.45, h * 0.845), vec2(r * 0.78, h * 0.80), vec2(r * 0.955, h * 0.755)], 28); a.add(under.warp(wob).smooth_normals(60.0).transform(at * tip()).pt(GILL));
        let mut p = vec![vec2(r * 0.955, h * 0.755), vec2(r * 0.990, h * 0.760)]; p.extend([1.0f32, 0.97, 0.90, 0.79, 0.65, 0.48, 0.30, 0.13].map(|d| vec2(r * d, h * dome(d)))); p.push(vec2(0.0, h * dome(0.0))); a.add(lathe(&p, 28).warp(wob).smooth_normals(60.0).transform(at * tip()).pt(CAP));
    }
    for v in &mut a.0.verts { v.pos[1] = v.pos[1].max(0.0) } a
}

/// Radius and centre height of the cabbage's heart.
pub const HEAD: (f32, f32) = (0.124, 0.136);
/// Leaves of the cabbage: those pressed to the heart, and the open ones round it.
pub fn cabbage_leaves() -> (Vec<Leaf>, Vec<Leaf>) {
    let mut g = Rng::new(31); let (r, cy) = HEAD; let (mut wrap, mut open) = (vec![], vec![]);
    for k in 0..7 { let q = r + 0.004 + 0.0024 * k as f32; let a = k as f32 * 2.4 + g.range(-0.15, 0.15); wrap.push(Leaf { at: put(Vec3::Y * (cy - q), a, 0.0), len: q * (2.95 - 0.13 * k as f32), w: q * 1.12, bend: 1.0 / q, cup: 1.0 / q, ruffle: 0.0014, thick: 0.0050, broad: true, phase: g.range(0.0, 6.0) }); }
    for (n, len, w, lift, bend, out, y) in [(5, 0.290, 0.150, 0.62f32, 3.4f32, 0.086, 0.014), (6, 0.300, 0.160, 0.30, -2.2, 0.064, 0.008)] {
        for k in 0..n { let a = k as f32 / n as f32 * TAU + g.range(-0.15, 0.15) + len * 9.0; let s = g.range(0.90, 1.08); open.push(Leaf { at: put(vec3(a.sin() * out, y, a.cos() * out), a, lift + g.range(-0.08, 0.08)), len: len * s, w: w * s, bend: bend + g.range(-0.5, 0.5), cup: g.range(3.5, 5.5), ruffle: 0.0130, thick: 0.0050, broad: true, phase: g.range(0.0, 6.0) }) } }
    (wrap, open)
}
pub fn cabbage_asm() -> Asm {
    let (r, cy) = HEAD; let (wrap, open) = cabbage_leaves(); let mut a = Asm::default(); let mut heart = sphere(r, 20); for v in &mut heart.verts { let p = Vec3::from(v.pos); let k = 1.0 + 0.02 * noise3(p * 14.0, 3); v.pos = (p * k).into() } a.add(heart.smooth_normals(60.0).at(Vec3::Y * cy).pt(HEART));
    for l in &wrap { a.add(l.mesh(6, 9).pt(WRAP)); } for l in &open { a.add(l.mesh(6, 10).pt(OUTER)); }
    // stump under the head; what would hang into the ground lies on it
    a.add(lathe(&[vec2(0.0, 0.0), vec2(0.030, 0.0), vec2(0.026, 0.020), vec2(0.034, 0.045)], 12).pt(HEART)); for v in &mut a.0.verts { if v.pos[1] < 0.006 { v.pos[1] = lerp(0.006, v.pos[1], 0.12) } } a
}

/// Model and distance steps of one plant, as pal_sandbox registers it. `far` is where it disappears.
pub fn steps(name: &str) -> Option<Vec<(MeshData, f32)>> {
    let (a, far, ao) = match name { "sandbox/apple" => (apple_asm(), 60.0, 0.05), "sandbox/saltberry" => (saltberry_full(), 85.0, 0.12), "sandbox/saltberry_bare" => (saltberry_bare(), 85.0, 0.12), "sandbox/tincap" => (tincap_asm(), 60.0, 0.06), "sandbox/cabbage" => (cabbage_asm(), 80.0, 0.12), _ => return None };
    let wind: Vec<u8> = a.0.verts.iter().map(|v| v.wind).collect(); let mut m = a.done(1.0, ao, true); if m.verts.len() == wind.len() { for (v, w) in m.verts.iter_mut().zip(wind) { v.wind = w } }
    let (b, c) = (m.simplified(0.40, 0.03), m.simplified(0.14, 0.08)); Some(vec![(m, far * 0.16), (b, far * 0.4), (c, far)])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_point_on_a_leaf_is_found_again() {
        let (w, o) = cabbage_leaves(); let all: Vec<Leaf> = w.into_iter().chain(o).chain(bush().leaves).chain([apple_leaf()]).collect();
        for l in &all { for (u, t) in [(0.0f32, 0.3f32), (0.5, 0.6), (-0.7, 0.8), (0.9, 0.45)] { let (a, b, d) = l.find(l.point(u, t, 0.0)); assert!((a - u).abs() < 0.03 && (b - t).abs() < 0.03 && d < 0.002, "{u} {t} came back as {a} {b}, {d} away") } }
    }
    #[test] fn forage_sizes() {
        for (n, most) in [("apple", 2_600), ("saltberry", 6_000), ("saltberry_bare", 5_000), ("tincap", 3_500), ("cabbage", 5_000)] { let s = steps(&format!("sandbox/{n}")).unwrap(); let (a, b) = s[0].0.bounds(); println!("forage {n} {:?} tris {a:?} {b:?}", s.iter().map(|m| m.0.tris()).collect::<Vec<_>>()); assert!(s[0].0.tris() <= most, "{n} {}", s[0].0.tris()); assert!(a.y > -0.001 && a.y < 0.01, "{n} does not stand on the ground"); }
        assert!(steps("sandbox/saltberry").unwrap()[0].0.verts.iter().any(|v| v.wind > 40), "the bush does not move");
    }
}
