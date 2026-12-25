//! Shared vegetation toolkit: seamless limbs with root flare, blob canopies made of leaf cards, bent strips, uv helpers.
//! Conventions: wind weight 0 at the ground rising to ~200 at outer tips; col.a = baked openness; everything leans to +X (prevailing wind).
use glam::*;
use pal_core::{math::*, mesh::*, Mat, Shape};
use std::f32::consts::{PI, TAU};

/// LOD0..n with their switch distances, and colliders.
pub struct Built { pub lods: Vec<(MeshData, f32)>, pub shapes: Vec<Shape> }
pub type Rgb = [u8; 3];

/// Catmull-Rom through `c`, resampled to n points.
pub fn spline(c: &[Vec3], n: usize) -> Vec<Vec3> {
    let m = c.len() - 1; let g = |i: i32| c[i.clamp(0, m as i32) as usize];
    (0..n).map(|k| { let u = k as f32 / (n - 1) as f32 * m as f32; let i = (u as usize).min(m - 1) as i32; let t = u - i as f32; let (a, b, p, q) = (g(i - 1), g(i), g(i + 1), g(i + 2));
        0.5 * (2.0 * b + (p - a) * t + (2.0 * a - 5.0 * b + 4.0 * p - q) * t * t + (3.0 * b - a - 3.0 * p + q) * t * t * t) }).collect()
}
/// Point at fraction t (0..1, by index) of a polyline.
pub fn along(p: &[Vec3], t: f32) -> Vec3 { let u = saturate(t) * (p.len() - 1) as f32; let i = (u as usize).min(p.len() - 2); p[i].lerp(p[i + 1], u - i as f32) }

/// Swept limb with a seamless bark UV, open bottom, closed tip. `rad(t, angle)` radius; `col(t, angle, pos, normal)` tint; `wind(t)` weight.
/// angle 0..TAU is world-stable: 0 = +X, PI/2 = +Z for vertical limbs. t runs 0..1 along the path.
pub fn limb(path: &[Vec3], segs: u32, rad: impl Fn(f32, f32) -> f32, col: impl Fn(f32, f32, Vec3, Vec3) -> Rgb, wind: impl Fn(f32) -> f32) -> MeshData {
    let n = path.len(); let mut m = MeshData::new(); let tile = Mat::Bark.info().tile_m;
    let tan = |i: usize| (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Y);
    let mut x = { let t = tan(0); let c = if t.x.abs() > 0.9 { Vec3::Y } else { Vec3::X }; (c - t * c.dot(t)).normalize() };
    let circ = TAU * rad(0.35, 0.0).max(0.01); let reps = (circ / tile).round().max(1.0); let mut len = 0.0; let mut pos = vec![];
    for i in 0..n { let t = tan(i); x = (x - t * x.dot(t)).normalize_or(t.any_orthonormal_vector()); let y = x.cross(t); if i > 0 { len += path[i].distance(path[i - 1]) } let f = i as f32 / (n - 1) as f32;
        for s in 0..=segs { let a = (s % segs) as f32 / segs as f32 * TAU; let r = rad(f, a); let p = path[i] + (x * a.cos() + y * a.sin()) * r; pos.push(p);
            let mut v = Vertex::new(p, Vec3::Y, vec2(s as f32 / segs as f32 * reps, -len / tile)); v.mat = Mat::Bark as u8; v.wind = wind(f).clamp(0.0, 255.0) as u8; m.verts.push(v); } }
    let w = segs as usize + 1; for i in 0..n { for s in 0..w { let sm = s % segs as usize; let (l, r) = ((sm + segs as usize - 1) % segs as usize, (sm + 1) % segs as usize); let du = pos[i * w + r] - pos[i * w + l]; let dv = pos[(i + 1).min(n - 1) * w + sm] - pos[i.saturating_sub(1) * w + sm];
        let nn = dv.cross(du).normalize_or((pos[i * w + sm] - path[i]).normalize_or(Vec3::Y)); let f = i as f32 / (n - 1) as f32; let c = col(f, sm as f32 / segs as f32 * TAU, pos[i * w + s], nn); let v = &mut m.verts[i * w + s]; v.set_n(nn); v.col = [c[0], c[1], c[2], 255]; } }
    for j in 0..n as u32 - 1 { for i in 0..segs { let a = j * (segs + 1) + i; let b = a + segs + 1; m.idx.extend([a, b, a + 1, a + 1, b, b + 1]); } }
    let e = (n as u32 - 1) * (segs + 1); let mut tip = m.verts[e as usize]; tip.pos = (path[n - 1] + tan(n - 1) * rad(1.0, 0.0) * 0.6).into(); tip.set_n(tan(n - 1)); let k = m.verts.len() as u32; m.verts.push(tip); for i in 0..segs { m.idx.extend([e + i, k, e + i + 1]) }
    m
}

/// Ellipsoidal leaf mass.
#[derive(Clone, Copy, Debug)]
pub struct Blob { pub c: Vec3, pub r: Vec3 }
impl Blob {
    pub fn k(&self, p: Vec3) -> f32 { ((p - self.c) / self.r).length() }
    pub fn out(&self, p: Vec3) -> Vec3 { ((p - self.c) / (self.r * self.r)).normalize_or(Vec3::Y) }
}
/// Leaf colour ramp (sRGB, final look before texture), hue jitter 0..1 toward `alt`, snow load 0..1.
#[derive(Clone, Copy)]
pub struct Palette { pub dark: Rgb, pub mid: Rgb, pub lite: Rgb, pub alt: Rgb, pub jitter: f32, pub snow: f32 }
impl Palette { pub fn at(&self, t: f32) -> Rgb { if t < 0.5 { mix_rgb(self.dark, self.mid, t * 2.0) } else { mix_rgb(self.mid, self.lite, t * 2.0 - 1.0) } } }

/// A canopy: union of blobs, with analytic light penetration used for colour and AO.
pub struct Crown { pub blobs: Vec<Blob>, pub c: Vec3, pub r: Vec3, dirs: Vec<Vec3> }
impl Crown {
    pub fn new(blobs: Vec<Blob>) -> Self {
        let (lo, hi) = blobs.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |a, b| (a.0.min(b.c - b.r), a.1.max(b.c + b.r)));
        let dirs = (0..18).map(|i| { let y = 1.0 - (i as f32 + 0.5) / 18.0 * 1.35; let a = i as f32 * 2.39996; let r = (1.0 - y * y).max(0.0).sqrt(); vec3(a.cos() * r, y, a.sin() * r) }).collect();
        Crown { blobs, c: (lo + hi) * 0.5, r: (hi - lo) * 0.5, dirs }
    }
    pub fn inside(&self, p: Vec3) -> f32 { self.blobs.iter().map(|b| b.k(p)).fold(9.0, f32::min) }
    /// 0 = buried, 1 = fully open sky.
    pub fn light(&self, p: Vec3) -> f32 {
        let s = self.r.max_element() / 4.0; let (mut sum, mut wt) = (0.0, 0.0);
        for d in &self.dirs { let w = 0.35 + d.y.max(0.0); let mut path = 0.0; for (t, l) in [(0.3f32, 0.4f32), (0.75, 0.55), (1.4, 0.8), (2.4, 1.2)] { let q = p + *d * t * s; if self.blobs.iter().any(|b| { let k = (q - b.c) / b.r; k.length_squared() < 0.9 }) { path += l } } sum += w * (-path * 0.95f32).exp(); wt += w }
        sum / wt
    }
    /// Merge nearest blobs until at most n remain (for far LODs).
    pub fn merged(&self, n: usize) -> Crown {
        let mut b = self.blobs.clone();
        while b.len() > n { let mut best = (0, 1, f32::MAX); for i in 0..b.len() { for j in i + 1..b.len() { let d = b[i].c.distance(b[j].c) + (b[i].r.x + b[j].r.x) * 0.4; if d < best.2 { best = (i, j, d) } } }
            let q = b.swap_remove(best.1); let p = b[best.0]; let (lo, hi) = ((p.c - p.r).min(q.c - q.r), (p.c + p.r).max(q.c + q.r)); b[best.0] = Blob { c: (lo + hi) * 0.5, r: (hi - lo) * 0.5 * 0.94 }; }
        Crown::new(b)
    }
    #[allow(dead_code)]
    /// Scatter ~n leaf-cluster cards of about `size` metres over the blobs.
    pub fn leaves(&self, n: usize, size: (f32, f32), pal: &Palette, mat: Mat, seed: u64) -> MeshData {
        let mut r = Rng::new(seed); let mut m = MeshData::new(); let area: Vec<f32> = self.blobs.iter().map(|b| b.r.x * b.r.z + b.r.y * (b.r.x + b.r.z)).collect(); let mut cnt = vec![0u32; self.blobs.len()]; let hue: Vec<f32> = self.blobs.iter().map(|_| r.f()).collect();
        let mut made = 0; let mut tries = 0;
        while made < n && tries < n * 6 { tries += 1; let bi = r.weighted(&area); let b = self.blobs[bi]; cnt[bi] += 1; let i = cnt[bi] as f32 + bi as f32 * 0.37;
            let y = 1.0 - 2.0 * ((i * 0.7548777).fract()); let a = (i * 0.5698403).fract() * TAU + r.range(-0.3, 0.3); let q = (1.0 - y * y).max(0.0).sqrt(); let dir = vec3(a.cos() * q, y, a.sin() * q);
            if dir.y < -0.45 && r.chance(0.5) { continue } let deep = r.chance(0.13); let p = b.c + dir * b.r * if deep { r.range(0.35, 0.65) } else { r.range(0.78, 1.0) };
            if self.blobs.iter().enumerate().any(|(j, o)| j != bi && o.k(p) < 0.72) { continue }
            let out = (b.out(p) + (p - self.c) / self.r * 0.45 + Vec3::Y * 0.12).normalize(); let face = (b.out(p) + r.on_sphere() * 0.62).normalize(); let sz = r.range(size.0, size.1) * if deep { 1.15 } else { 1.0 };
            let up = face.any_orthonormal_vector(); let roll = r.f() * TAU; let u = Quat::from_axis_angle(face, roll) * up; let v = face.cross(u); let fold = sz * r.range(0.04, 0.16); let base = m.verts.len() as u32; let jit = (r.f() - 0.5) * pal.jitter; let alt = saturate((hue[bi] * 0.6 + r.f() * 0.4 - 0.45) * 1.6 * pal.jitter);
            for (k, (cu, cv)) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)].iter().enumerate() {
                let q = p + (u * *cu + v * *cv) * sz - face * if k % 2 == 0 { fold } else { -fold * 0.3 }; let nn = (out * 1.3 + (q - b.c) / b.r * 0.6).normalize();
                let li = self.light(p.lerp(q, 0.6) + out * 0.1); let t = saturate(li * 0.95 + nn.y * 0.26 - 0.10 + jit * 0.6); let mut c = mix_rgb(pal.at(t), pal.alt, alt * 0.55);
                if pal.snow > 0.0 { let s = smoothstep(0.42, 0.8, nn.y * 0.55 + li * 0.65 + jit * 0.8 - (1.0 - pal.snow) * 0.5); c = mix_rgb(c, [238, 244, 251], s) }
                let mut vv = Vertex::new(q, nn, vec2(cu + 0.5, cv + 0.5)); vv.mat = mat as u8; vv.col = [c[0], c[1], c[2], (255.0 * lerp(0.42, 1.0, saturate(li * 1.25))) as u8]; vv.wind = wind_at(q, self.c.y + self.r.y, self.r.x) as u8; m.verts.push(vv); }
            m.idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]); made += 1; }
        m
    }
    /// Opaque low-poly filler so distant canopies stay solid; `k` shrinks the blobs. 20 tris per blob (8 when `coarse`).
    pub fn cores(&self, k: f32, pal: &Palette, coarse: bool) -> MeshData { let mut o = MeshData::new(); for b in &self.blobs { let m = if coarse { octa() } else { ico() }.map(|v| { let d = v.p(); let p = b.c + d * b.r * k; let li = self.light(p + d * b.r * 0.4); let c = pal.at(saturate(li * 0.6 + d.y * 0.22 - 0.05)); let c = if pal.snow > 0.0 && d.y > 0.3 { mix_rgb(c, [238, 244, 251], pal.snow) } else { c }; v.set_n((d / b.r + (p - self.c) / self.r * 0.3).normalize_or(Vec3::Y)); v.pos = p.into(); v.mat = Mat::Flat as u8; v.uv = [d.x + d.z, d.y]; v.col = [c[0], c[1], c[2], 200]; v.wind = wind_at(p, self.c.y + self.r.y, self.r.x) as u8; }); o.append(&m); } o }
}
/// The same shell with the middle of the leaf card on every face (`ur` = radius on the card). It takes the leaf colour as leaves do and thins out with them
/// right before the camera; as plain solid colour it stayed behind in the air as mint lumps (BASICS 110).
pub fn leafy(m: &MeshData, ur: f32) -> MeshData {
    let mut o = MeshData::new();
    for (i, t) in m.idx.chunks(3).enumerate() { let id = o.verts.len() as u32; for q in 0..3 { let a = (i * 5) as f32 + q as f32 * TAU / 3.0; let mut v = m.verts[t[q] as usize]; v.uv = [0.49 + a.cos() * ur, 0.46 + a.sin() * ur]; v.mat = Mat::Leaves as u8; o.verts.push(v) } o.idx.extend([id, id + 1, id + 2]) }
    o
}
/// Canopy sway weight for a point: height squared plus reach.
pub fn wind_at(p: Vec3, top: f32, reach: f32) -> f32 { let h = saturate(p.y / top.max(0.1)); (30.0 + 110.0 * h * h + 70.0 * saturate(vec2(p.x, p.z).length() / reach.max(0.1)) * h).min(230.0) }

pub fn ico() -> MeshData { let g = 1.618034f32; let v = [(-1., g, 0.), (1., g, 0.), (-1., -g, 0.), (1., -g, 0.), (0., -1., g), (0., 1., g), (0., -1., -g), (0., 1., -g), (g, 0., -1.), (g, 0., 1.), (-g, 0., -1.), (-g, 0., 1.)]; let mut m = MeshData::new(); for (x, y, z) in v { let p = vec3(x, y, z).normalize(); m.verts.push(Vertex::new(p, p, Vec2::ZERO)) } m.idx = vec![0, 11, 5, 0, 5, 1, 0, 1, 7, 0, 7, 10, 0, 10, 11, 1, 5, 9, 5, 11, 4, 11, 10, 2, 10, 7, 6, 7, 1, 8, 3, 9, 4, 3, 4, 2, 3, 2, 6, 3, 6, 8, 3, 8, 9, 4, 9, 5, 2, 4, 11, 6, 2, 10, 8, 6, 7, 9, 8, 1]; m }
pub fn octa() -> MeshData { let mut m = MeshData::new(); for p in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z, Vec3::Y, -Vec3::Y] { m.verts.push(Vertex::new(p, p, Vec2::ZERO)) } for i in 0..4u32 { let j = (i + 1) % 4; m.idx.extend([i, 4, j, j, 5, i]) } m }

/// Small rocks and the log collide with upright boxes only. `false` gives back the tilted ones, which fit a little closer but let feet sink in (QA-019).
pub const UPRIGHT: bool = true;

// ---------------------------------------------------------------- cards without empty corners
/// Cards are cut close round what is painted on them: the GPU shades every pixel of a card, also those it then throws away (BASICS: forest frame time).
/// `false` gives back the full squares. `nature_cut -- outline` prints new outlines when a texture changes; the test below says when that is needed.
pub const TIGHT_CARDS: bool = false;
/// Outline of `Mat::Leaves` in (u, v): encloses all paint down to mip 4 with a texel to spare. For cards seen near.
const LEAVES_NEAR: [[f32; 2]; 7] = [[0.1484, 0.0078], [0.6988, 0.0078], [0.9995, 0.4060], [0.9850, 0.8243], [0.6083, 0.9613], [0.1210, 0.9223], [0.0023, 0.6652]];
/// The same down to mip 5, for the second level of detail.
const LEAVES_MID: [[f32; 2]; 7] = [[0.0156, 0.5469], [0.1504, 0.0078], [0.7094, 0.0078], [1.0000, 0.3711], [1.0000, 0.8047], [0.6647, 0.9724], [0.0156, 0.9134]];
/// Outline of `Mat::Needles`, down to mip 5: boughs keep it at every level of detail.
const NEEDLES: [[f32; 2]; 9] = [[0.1106, 0.3360], [0.4844, 0.0156], [0.5469, 0.0156], [0.9460, 0.3577], [0.9948, 0.7967], [0.5234, 1.0000], [0.4141, 1.0000], [0.0912, 0.8709], [0.0237, 0.6234]];

/// Vertex on the straight way from `a` to `b`: everything a card interpolates, so a cut card shows what the whole one showed.
fn between(a: &Vertex, b: &Vertex, t: f32) -> Vertex {
    let mut v = *a; let byte = |x: u8, y: u8| lerp(x as f32, y as f32, t).round() as u8; v.pos = a.p().lerp(b.p(), t).into(); v.set_n(a.n().lerp(b.n(), t).normalize_or(a.n()));
    v.uv = Vec2::from(a.uv).lerp(Vec2::from(b.uv), t).into(); for c in 0..4 { v.col[c] = byte(a.col[c], b.col[c]) } v.wind = byte(a.wind, b.wind); v
}
/// Cut leaf cards (four vertices each, corners in the order (0,0) (1,0) (1,1) (0,1), folded along the first diagonal) to the outline of level `lod` (0 or 1).
/// The fold stays an edge, so the surface that is left lies exactly where it was. 7 triangles for a card instead of 2.
pub fn tight(m: MeshData, lod: usize) -> MeshData { if TIGHT_CARDS && lod < 2 { cut(m, lod) } else { m } }
fn cut(m: MeshData, lod: usize) -> MeshData {
    let o = if lod == 0 { &LEAVES_NEAR } else { &LEAVES_MID }; let n = o.len(); let mut out = MeshData::new();
    // the two halves of the outline: on the side of corner 1 (u > v) and of corner 3, each from fold to fold
    let side = |i: usize| o[i % n][0] - o[i % n][1]; let cross = |i: usize| { let (p, q) = (Vec2::from(o[i % n]), Vec2::from(o[(i + 1) % n])); p.lerp(q, side(i) / (side(i) - side(i + 1))) };
    let Some(up) = (0..n).find(|i| side(*i) <= 0.0 && side(i + 1) > 0.0) else { return m }; let Some(down) = (up + 1..up + n).find(|i| side(*i) > 0.0 && side(i + 1) <= 0.0) else { return m };
    let mut ring = vec![cross(up)]; ring.extend((up + 1..=down).map(|i| Vec2::from(o[i % n]))); let far = ring.len() as u32; ring.push(cross(down)); ring.extend((down + 1..=up + n).map(|i| Vec2::from(o[i % n])));
    for q in m.verts.chunks_exact(4) { let id = out.verts.len() as u32; let k = ring.len() as u32;
        // weights inside a half: u >= v lies on corners 0, 1, 2 and u < v on 0, 2, 3
        for p in &ring { let (a, b) = (p.x.max(p.y), p.x.min(p.y)); let foot = between(&q[0], &q[if p.x >= p.y { 1 } else { 3 }], a); let top = between(&q[0], &q[2], a); out.verts.push(if a > 0.0 { between(&foot, &top, b / a) } else { q[0] }) }
        for i in 1..far { out.idx.extend([id, id + i, id + i + 1]) } for i in far..k - 1 { out.idx.extend([id, id + i, id + i + 1]) } }
    out
}
/// How far the needles reach from the midrib of a strip, left and right (0..1), at each of `n` even steps from root (v = 1) to tip (v = 0): straight between the steps, never inside the outline.
fn needle_reach(n: usize) -> Vec<[f32; 2]> {
    let at = |v: f32| { let (mut lo, mut hi) = (0.5f32, 0.5f32); for i in 0..NEEDLES.len() { let (p, q) = (NEEDLES[i], NEEDLES[(i + 1) % NEEDLES.len()]); let (a, b) = (p[1].min(q[1]), p[1].max(q[1])); if b - a < 1e-6 { if (v - a).abs() < 1e-3 { lo = lo.min(p[0].min(q[0])); hi = hi.max(p[0].max(q[0])) } } else if v >= a && v <= b { let u = lerp(p[0], q[0], (v - p[1]) / (q[1] - p[1])); lo = lo.min(u); hi = hi.max(u) } } [1.0 - 2.0 * lo, 2.0 * hi - 1.0] };
    let step = |i: usize| 1.0 - i as f32 / (n - 1) as f32; let mut w: Vec<[f32; 2]> = (0..n).map(|i| at(step(i))).collect();
    // shortfall of the straight line between the two ends of step `i` against the outline, on side `s`
    let miss = |w: &[[f32; 2]], i: usize, s: usize| (0..=32).map(|k| { let t = k as f32 / 32.0; at(lerp(step(i), step(i + 1), t))[s] - lerp(w[i][s], w[i + 1][s], t) }).fold(0.0, f32::max);
    // widen both ends of a step until it clears; an end at the edge of the card stays there and the other one goes on
    for i in 0..n - 1 { for s in 0..2 { for _ in 0..200 { let m = miss(&w, i, s); if m < 1e-4 { break } for q in [i, i + 1] { w[q][s] = (w[q][s] + m + 0.002).min(1.0) } } } }
    // then take back what was too much, the inner rows first: they count on both sides
    for q in (1..n - 1).chain([0, n - 1]) { for s in 0..2 { while w[q][s] >= 0.01 { let was = w[q][s]; w[q][s] -= 0.01; if (q.saturating_sub(1)..(q + 1).min(n - 1)).any(|i| miss(&w, i, s) > 1e-4) { w[q][s] = was; break } } } }
    w
}

/// Bent card strip following `path` (uv v = 1 at path[0], 0 at the end), half-width `w(t)`, edges pushed along `-normal` by `droop(t)` (inverted V when > 0).
/// `side` is the lateral direction at the root. `cols` = 1 flat or 2 with a centre ridge. `attr(t, s in -1..1, pos, strip normal, vertex)` fills colour, normal, wind.
pub fn strip(path: &[Vec3], side: Vec3, cols: u32, w: impl Fn(f32) -> f32, droop: impl Fn(f32) -> f32, mat: Mat, attr: impl Fn(f32, f32, Vec3, Vec3, &mut Vertex)) -> MeshData {
    let n = path.len(); let mut m = MeshData::new(); let mut sd = side;
    for i in 0..n { let t = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Y); sd = (sd - t * sd.dot(t)).normalize_or(t.any_orthonormal_vector()); let nn = { let c = sd.cross(t); if c.y < 0.0 { -c } else { c } }; let f = i as f32 / (n - 1) as f32;
        for c in 0..=cols { let s = c as f32 / cols as f32 * 2.0 - 1.0; let e = if cols == 1 { 0.0 } else { s.abs() }; let p = path[i] + sd * s * w(f) - nn * droop(f) * e; let mut v = Vertex::new(p, nn, vec2(s * 0.5 + 0.5, 1.0 - f)); v.mat = mat as u8; attr(f, s, p, (nn + sd * s * 0.5).normalize(), &mut v); m.verts.push(v); } }
    // needles: draw both edges in to where the paint ends. Same triangles, less empty area
    if TIGHT_CARDS && mat == Mat::Needles && n > 1 { static REACH: std::sync::OnceLock<Vec<Vec<[f32; 2]>>> = std::sync::OnceLock::new(); let known = REACH.get_or_init(|| (0..=12).map(|n| if n > 1 { needle_reach(n) } else { vec![] }).collect()); let reach = known.get(n).cloned().unwrap_or_else(|| needle_reach(n)); let k = cols as usize + 1; for (i, w) in reach.iter().enumerate() { let row = &mut m.verts[i * k..][..k]; let (l, r) = (row[0], row[k - 1]); let mid = if cols == 2 { row[1] } else { between(&l, &r, 0.5) }; row[0] = between(&mid, &l, w[0]); row[k - 1] = between(&mid, &r, w[1]) } }
    let k = cols + 1; for i in 0..n as u32 - 1 { for c in 0..cols { let a = i * k + c; m.idx.extend([a, a + 1, a + k, a + 1, a + k + 1, a + k]) } } m
}
/// Per-triangle box projection (duplicates vertices at projection seams) for tiling materials; writes final uv = metres / tile. Call last, not before `paint`.
pub fn box_uv(m: &MeshData) -> MeshData {
    let mut o = MeshData::new(); let mut map = std::collections::HashMap::new();
    for t in m.idx.chunks(3) { let p = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let n = (p[1] - p[0]).cross(p[2] - p[0]).abs(); let ax = if n.y > n.x * 0.9 && n.y > n.z * 0.9 { 1u8 } else if n.x > n.z { 0 } else { 2 };
        for k in 0..3 { let id = *map.entry((t[k], ax)).or_insert_with(|| { let mut v = m.verts[t[k] as usize]; let k = 1.0 / Mat::from_u8(v.mat).info().tile_m; let p = v.p() * k; v.uv = match ax { 1 => [p.x, p.z], 0 => [p.z, -p.y], _ => [p.x, -p.y] }; o.verts.push(v); o.verts.len() as u32 - 1 }); o.idx.push(id) } }
    o
}
/// Root flare multiplier: buttress lobes that die out by height `h`.
pub fn flare(y: f32, a: f32, h: f32, amp: f32, lobes: f32, ph: f32) -> f32 { let e = (-(y.max(-0.3) + 0.05).max(0.0) / h * 2.2).exp(); 1.0 + amp * e * (0.45 + 0.55 * (0.5 + 0.5 * (a * lobes + ph + (a * 2.0 + ph).sin() * 0.6).cos()).powf(1.3)) }
/// Bark tint: base with moss at the damp side near the ground, lighter crest / darker groove, slight height gradient.
pub fn bark_col(base: Rgb, moss: f32, ph: f32) -> impl Fn(f32, f32, Vec3, Vec3) -> Rgb { move |_, a, p, n| { let g = fbm3(p * vec3(2.2, 0.7, 2.2), 2, 77); let k = 0.92 + 0.14 * g + 0.10 * saturate(p.y / 5.0) - 0.22 * (-(p.y.max(0.0)) * 2.2).exp() + 0.05 * n.y; let c = mul_rgb(base, k); let m = moss * saturate((a - 1.3 + ph).cos() * 0.5 + 0.35 + g * 0.6 + n.y * 0.6) * smoothstep(2.6, 0.1, p.y); mix_rgb(c, [118, 138, 62], m) } }
pub fn hdir(a: f32) -> Vec3 { vec3(a.cos(), 0.0, a.sin()) }
#[allow(dead_code)]
pub fn trunk_shape(r: f32, h: f32) -> Shape { Shape::Cyl { c: vec3(0.0, -0.3, 0.0), r, h: h + 0.3 } }
#[allow(dead_code)] pub const HALF_PI: f32 = PI * 0.5;

#[cfg(test)]
mod tests {
    use super::*;
    /// Every texel of `m` that is drawn (alpha 0.5, mips 0..=`mip`) as (u, v).
    fn paint(m: Mat, mip: usize) -> Vec<Vec2> { pal_textures::mip_chain(pal_textures::paint(m)).0.iter().take(mip + 1).flat_map(|l| { let n = l.len().isqrt(); l.iter().enumerate().filter(|(_, p)| p[3] >= 128).map(move |(i, _)| vec2((i % n) as f32 + 0.5, (i / n) as f32 + 0.5) / n as f32) }).collect() }
    #[test]
    fn no_painted_leaf_is_cut_off() {
        for (m, mip, o) in [(Mat::Leaves, 4, &LEAVES_NEAR[..]), (Mat::Leaves, 5, &LEAVES_MID[..]), (Mat::Needles, 5, &NEEDLES[..])] { for p in paint(m, mip) { for i in 0..o.len() { let (a, b) = (Vec2::from(o[i]), Vec2::from(o[(i + 1) % o.len()])); assert!((b - a).perp_dot(p - a) >= -1e-4, "{m:?} paints at {p}, outside its outline: run nature_cut -- outline") } } }
        for n in [2, 3, 4, 5, 7] { let w = needle_reach(n); for p in paint(Mat::Needles, 5) { let t = (1.0 - p.y) * (n - 1) as f32; let i = (t as usize).min(n - 2); let f = t - i as f32; let s = p.x * 2.0 - 1.0; assert!(s >= -lerp(w[i][0], w[i + 1][0], f) - 1e-4 && s <= lerp(w[i][1], w[i + 1][1], f) + 1e-4, "{n} steps: needles at {p} stand outside the strip") } }
    }
    #[test]
    fn a_cut_card_lies_in_the_whole_one() {
        let mut m = MeshData::new(); for (u, v, z) in [(0.0f32, 0.0f32, -0.1f32), (1.0, 0.0, 0.03), (1.0, 1.0, -0.1), (0.0, 1.0, 0.03)] { m.verts.push(Vertex::new(vec3(u, v, z), Vec3::Z, vec2(u, v))) } m.idx = vec![0, 1, 2, 0, 2, 3];
        for lod in 0..2 { let c = cut(m.clone(), lod); assert_eq!(c.tris(), 7); let mut area = 0.0; for v in &c.verts { let (u, w) = (v.uv[0], v.uv[1]); assert!((v.pos[0] - u).abs() < 1e-4 && (v.pos[1] - w).abs() < 1e-4 && (v.pos[2] - lerp(-0.1, 0.03, (u - w).abs())).abs() < 1e-4, "{:?} {:?}", v.pos, v.uv) }
            for t in c.idx.chunks(3) { let p = [0, 1, 2].map(|k| Vec2::from(c.verts[t[k] as usize].uv)); let a = (p[1] - p[0]).perp_dot(p[2] - p[0]) * 0.5; assert!(a >= -1e-6, "turned over"); area += a } assert!(area > 0.75 && area < 0.83, "level {lod} covers {area}") }
    }
}
