//! Item pictures: a small path tracer with a fixed photo studio, plus the inked miniatures, packed into `UiTex::Items`.
//! Positions of all cells: `pal_core::item_atlas`. Everything is lit in PICTURE space (x right, y up, z towards the viewer), so every item shares one light.
//! `atlas()` keeps one cache file with a key per cell (mesh bytes + recipe + this source + textures): changing one mesh re-renders only its own cells.
//! Look at it: `cargo test --release -p pal_app item_icons -- --ignored --nocapture` writes shots/pal_icons/sheet.png.
use pal_core::{item_atlas::{self as at, Cell, Mark}, material::*, math::*, mesh::*, *};
use crate::baked_skin::{painted, tangents, Skin, Skins};
use rayon::prelude::*;
use std::{borrow::Cow, f32::consts::*, path::Path, time::Instant};

// ------------------------------------------------------------------------------------------------ geometry
#[derive(Clone, Copy)] struct Node { lo: Vec3, hi: Vec3, a: u32, n: u32, ax: u32 }
#[derive(Clone, Copy)] struct Tri { p: Vec3, e1: Vec3, e2: Vec3, id: u32 }
#[derive(Clone, Copy)] struct Ref { lo: Vec3, hi: Vec3, c: Vec3, t: Tri }
/// t, barycentrics of corners 1 and 2, triangle.
type Hit = (f32, f32, f32, u32);
/// Binned-SAH tree with ordered traversal (the bake tree in pal_core is a plain median split).
struct Bvh { nodes: Vec<Node>, tris: Vec<Tri> }
impl Bvh {
    fn new(m: &MeshData) -> Bvh {
        let mut t: Vec<Ref> = m.idx.chunks_exact(3).enumerate().filter_map(|(i, c)| {
            let [a, b, d] = [0, 1, 2].map(|k| m.verts[c[k] as usize].p()); if (b - a).cross(d - a).length_squared() < 1e-20 { return None }
            let (lo, hi) = (a.min(b).min(d), a.max(b).max(d)); Some(Ref { lo, hi, c: (lo + hi) * 0.5, t: Tri { p: a, e1: b - a, e2: d - a, id: i as u32 } }) }).collect();
        let mut nodes = Vec::with_capacity(t.len()); if !t.is_empty() { let n = t.len(); Self::split(&mut t, 0, n, 0, &mut nodes) } Bvh { nodes, tris: t.into_iter().map(|x| x.t).collect() }
    }
    fn split(t: &mut [Ref], a: usize, b: usize, depth: usize, nodes: &mut Vec<Node>) {
        let (mut lo, mut hi, mut cl, mut ch) = (Vec3::MAX, Vec3::MIN, Vec3::MAX, Vec3::MIN); for x in &t[a..b] { lo = lo.min(x.lo); hi = hi.max(x.hi); cl = cl.min(x.c); ch = ch.max(x.c) }
        let id = nodes.len(); nodes.push(Node { lo, hi, a: a as u32, n: (b - a) as u32, ax: 0 }); if b - a <= 3 || depth > 60 { return }
        const B: usize = 12; let e = ch - cl; let ax = if e.x > e.y && e.x > e.z { 0 } else if e.y > e.z { 1 } else { 2 }; if e[ax] < 1e-9 { return }
        let bin = |c: Vec3| (((c[ax] - cl[ax]) / e[ax] * B as f32) as usize).min(B - 1); let mut bs = [(Vec3::MAX, Vec3::MIN, 0usize); B]; for x in &t[a..b] { let q = &mut bs[bin(x.c)]; q.0 = q.0.min(x.lo); q.1 = q.1.max(x.hi); q.2 += 1 }
        let area = |l: Vec3, h: Vec3| { let d = (h - l).max(Vec3::ZERO); d.x * d.y + d.y * d.z + d.z * d.x }; let sum = |r: &[(Vec3, Vec3, usize)]| r.iter().fold((Vec3::MAX, Vec3::MIN, 0), |o, x| (o.0.min(x.0), o.1.max(x.1), o.2 + x.2)); let mut best = (f32::MAX, 0);
        for s in 1..B { let (l, r) = (sum(&bs[..s]), sum(&bs[s..])); if l.2 == 0 || r.2 == 0 { continue } let c = area(l.0, l.1) * l.2 as f32 + area(r.0, r.1) * r.2 as f32; if c < best.0 { best = (c, s) } }
        let mid = if best.1 == 0 { (a + b) / 2 } else { let mut i = a; for j in a..b { if bin(t[j].c) < best.1 { t.swap(i, j); i += 1 } } i };
        Self::split(t, a, mid, depth + 1, nodes); let r = nodes.len() as u32; Self::split(t, mid, b, depth + 1, nodes); nodes[id].a = r; nodes[id].n = 0; nodes[id].ax = ax as u32;
    }
    /// Nearest hit, or with `any` the first one found.
    fn hit(&self, o: Vec3, d: Vec3, max: f32, any: bool) -> Option<Hit> {
        if self.nodes.is_empty() { return None } let inv = d.recip(); let mut best = max; let mut out = None; let mut st = [0u32; 96]; let mut sp = 1;
        while sp > 0 { sp -= 1; let i = st[sp] as usize; let n = &self.nodes[i]; let (t0, t1) = ((n.lo - o) * inv, (n.hi - o) * inv); if t0.min(t1).max_element().max(0.0) > t0.max(t1).min_element().min(best) { continue }
            if n.n == 0 { let (near, far) = if d[n.ax as usize] > 0.0 { (i as u32 + 1, n.a) } else { (n.a, i as u32 + 1) }; if sp + 2 <= st.len() { st[sp] = far; st[sp + 1] = near; sp += 2 } continue }
            for t in &self.tris[n.a as usize..(n.a + n.n) as usize] {
                let h = d.cross(t.e2); let det = t.e1.dot(h); if det.abs() < 1e-16 { continue } let f = 1.0 / det; let s = o - t.p; let u = s.dot(h) * f; if !(0.0..=1.0).contains(&u) { continue }
                let q = s.cross(t.e1); let v = d.dot(q) * f; if v < 0.0 || u + v > 1.0 { continue } let k = t.e2.dot(q) * f; if k > 1e-6 && k < best { best = k; out = Some((k, u, v, t.id)); if any { return out } } } }
        out
    }
}

// ------------------------------------------------------------------------------------------------ materials
/// A material layer reduced to 256 x 256: linear albedo; normal xy and roughness.
pub(crate) struct Tex { alb: Vec<Vec3>, nrm: Vec<Vec3>, mean: Vec3 }
const TN: usize = 256;
pub(crate) type Lib = Vec<Option<Tex>>;
fn to_lin(c: f32) -> f32 { if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
pub(crate) fn to_srgb(c: f32) -> f32 { let c = c.clamp(0.0, 1.0); if c <= 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 } }
pub(crate) fn byte_lin(c: u8) -> f32 { static T: std::sync::OnceLock<[f32; 256]> = std::sync::OnceLock::new(); T.get_or_init(|| std::array::from_fn(|i| to_lin(i as f32 / 255.0)))[c as usize] }
impl Tex {
    fn load(m: Mat) -> Tex {
        let b = pal_textures::paint(m); let n = b.alb.len().isqrt(); let k = (n / TN).max(1); let w = 1.0 / (k * k) as f32; let cell = |i: usize| { let (x, y) = (i % TN * k, i / TN * k); (0..k * k).map(move |j| (y + j / k) * n + x + j % k) };
        let mut t = Tex { mean: Vec3::ONE, alb: (0..TN * TN).into_par_iter().map(|i| cell(i).map(|j| { let a = b.alb[j]; vec3(to_lin(a[0]), to_lin(a[1]), to_lin(a[2])) }).sum::<Vec3>() * w).collect(),
            nrm: (0..TN * TN).into_par_iter().map(|i| { let s = cell(i).map(|j| { let q = b.nrm[j]; vec3(q[0], q[1], q[2]) }).sum::<Vec3>() * w; vec3(s.x * 2.0 - 1.0, s.y * 2.0 - 1.0, s.z) }).collect() }; t.mean = t.alb.iter().sum::<Vec3>() / t.alb.len() as f32; t
    }
    fn at(&self, uv: Vec2) -> (Vec3, Vec3) {
        let p = uv * TN as f32 - 0.5; let f = p.floor(); let t = p - f; let i = |x: f32| (x as i64).rem_euclid(TN as i64) as usize; let (x0, x1, y0, y1) = (i(f.x), i(f.x + 1.0), i(f.y), i(f.y + 1.0));
        let (mut a, mut n) = (Vec3::ZERO, Vec3::ZERO); for (j, w) in [(y0 * TN + x0, (1.0 - t.x) * (1.0 - t.y)), (y0 * TN + x1, t.x * (1.0 - t.y)), (y1 * TN + x0, (1.0 - t.x) * t.y), (y1 * TN + x1, t.x * t.y)] { a += self.alb[j] * w; n += self.nrm[j] * w } (a, n)
    }
}
/// How much of a layer's grain survives: textures are made for things metres away, on a picture 500 pixels wide hard surfaces would look like felt.
fn calm(m: Mat) -> f32 { match m { Mat::WoodRough => 0.24, Mat::Fabric => 0.35, Mat::MetalBare | Mat::GunMetal | Mat::MetalPainted | Mat::Plastic | Mat::GunPolymer => 0.22, Mat::Flat => 0.06, _ => 0.55 } }
/// Only the layers that will be seen. Painted up front: painting is itself parallel and must not run inside a lazy lock.
pub(crate) fn library(used: &[bool]) -> Lib { MATS.par_iter().map(|m| used[m.mat as usize].then(|| Tex::load(m.mat))).collect() }

// ------------------------------------------------------------------------------------------------ studio
struct Lamp { dir: Vec3, col: Vec3, half: f32 }
/// Large warm key from the upper left front, a coral strip high behind the right shoulder that draws the upper edge, a cool kicker from below left.
fn lamps() -> [Lamp; 3] { [Lamp { dir: vec3(-0.50, 0.70, 0.62).normalize(), col: vec3(1.0, 0.93, 0.80) * 3.0, half: 0.30 }, Lamp { dir: vec3(0.42, 0.66, -0.62).normalize(), col: vec3(1.0, 0.66, 0.48) * 6.5, half: 0.24 }, Lamp { dir: vec3(-0.78, -0.42, -0.36).normalize(), col: vec3(0.55, 0.82, 1.0) * 1.6, half: 0.24 }] }
/// For people: the key is warmer and nearer to the camera, so that the eyes are not in shadow; cool strips behind both shoulders draw the outline.
fn portrait_lamps() -> [Lamp; 3] { [Lamp { dir: vec3(-0.46, 0.52, 0.86).normalize(), col: vec3(1.0, 0.90, 0.74) * 3.3, half: 0.34 }, Lamp { dir: vec3(0.62, 0.50, -0.60).normalize(), col: vec3(0.62, 0.84, 1.0) * 6.0, half: 0.24 }, Lamp { dir: vec3(-0.80, 0.30, -0.52).normalize(), col: vec3(0.62, 0.84, 1.0) * 3.2, half: 0.24 }] }
/// The studio without its lamps: cool ceiling, warm floor bounce, a dim card behind the camera.
fn walls(d: Vec3) -> Vec3 { let up = d.y * 0.5 + 0.5; vec3(0.40, 0.33, 0.36).lerp(vec3(0.74, 0.86, 1.05), up * up * (3.0 - 2.0 * up)) * (0.72 + 0.28 * d.z.max(0.0)) }
/// What a polished surface sees: walls with a dark flag at the horizon (contrast on metal), the lamps as crisp panels, one long softbox overhead.
fn mirror(d: Vec3, l: &[Lamp; 3]) -> Vec3 {
    let mut c = walls(d) * (0.55 + 0.95 * smoothstep(0.02, 0.24, (d.y - 0.10).abs())); for (l, k) in l.iter().zip([1.7, 1.3, 1.2]) { c += l.col * k * smoothstep(l.half.cos() - 0.06, l.half.cos() + 0.01, d.dot(l.dir)) }
    c + vec3(1.0, 0.98, 0.94) * 2.2 * (1.0 - smoothstep(0.02, 0.10, (d.y - 0.80).abs())) * smoothstep(-0.2, 0.3, d.z)
}
fn basis(n: Vec3) -> (Vec3, Vec3) { let a = if n.x.abs() > 0.8 { Vec3::Y } else { Vec3::X }; let t = n.cross(a).normalize(); (t, n.cross(t)) }
fn cone(d: Vec3, half: f32, u: Vec2) -> Vec3 { let c = 1.0 - u.x * (1.0 - half.cos()); let s = (1.0 - c * c).max(0.0).sqrt(); let (t, b) = basis(d); let a = u.y * TAU; t * (s * a.cos()) + b * (s * a.sin()) + d * c }
fn cosine(n: Vec3, u: Vec2) -> Vec3 { let r = u.x.sqrt(); let a = u.y * TAU; let (t, b) = basis(n); t * (r * a.cos()) + b * (r * a.sin()) + n * (1.0 - u.x).max(0.0).sqrt() }
/// Low-discrepancy points, shifted per pixel; four independent pairs per sample.
struct Seq { i: f32, s: [f32; 8] }
impl Seq {
    fn new(x: u32, y: u32) -> Seq { let mut h = (x.wrapping_mul(0x9E37_79B9) ^ y.wrapping_mul(0x85EB_CA6B)) | 1; Seq { i: 0.0, s: std::array::from_fn(|_| { h ^= h << 13; h ^= h >> 17; h ^= h << 5; (h.wrapping_mul(0x2545_F491) >> 8) as f32 / 16777216.0 }) } }
    fn d2(&self, k: usize) -> Vec2 { const A: [(f32, f32); 4] = [(0.754_877_7, 0.569_840_3), (0.819_172_5, 0.671_043_6), (0.618_034, 0.414_213_56), (0.324_717_96, 0.732_050_8)]; vec2((self.s[k * 2] + self.i * A[k].0).fract(), (self.s[k * 2 + 1] + self.i * A[k].1).fract()) }
}

/// How one thing is posed: turn about Y, tip about X (top towards the viewer), then roll in the picture, all in degrees. `stretch` exaggerates in model space.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pose { pub yaw: f32, pub tip: f32, pub roll: f32, pub stretch: Vec3, pub fill: f32, pub shift: Vec2, /// camera distance in radii: small = dramatic
    pub dist: f32, /// stands on something (shadow on the ground) or floats before the backdrop
    pub stands: bool, pub exposure: f32, /// `fill` is length against the tile's DIAGONAL (long things), not extent against its side
    pub long: bool, /// lift of dark gun steel, and strength of one small sharp highlight, for things that would be a single dark mass
    pub steel: f32, pub gloss: f32, /// real guns: brightness of their steel, which then stays neutral with a thin bright edge; 0 = the warm and cool studio of all other things
    pub arms: f32, /// portraits: where the face is, in the space of the mesh; warm key, cool light on the edges, the face a little brighter than the clothes
    pub face: Option<Vec3> }
pub(crate) const POSE: Pose = Pose { yaw: 0.0, tip: 0.0, roll: 0.0, stretch: Vec3::ONE, fill: 0.88, shift: Vec2::ZERO, dist: 4.2, stands: false, exposure: 1.15, long: false, steel: 1.0, gloss: 0.0, arms: 0.0, face: None };
/// Linear rgb + coverage, and the strength of the ground shadow.
pub(crate) struct Film { w: u32, h: u32, px: Vec<Vec4>, sh: Vec<f32>, pub plain: bool }

struct Set<'a> { m: MeshData, /// the baked surface, and the tangent of every vertex in picture space
    skin: Option<(&'a Skin, Vec<Vec3>)>, tan: Vec<(Vec3, Vec3)>, bvh: Bvh, lib: &'a Lib, lamps: [Lamp; 3], r: f32, eps: f32, steel: f32, gloss: f32, arms: f32, /// `Pose::face` in picture space
    face: Option<Vec3> }
impl Set<'_> {
    /// Vertex colour (linear), material, uv, emission at a hit.
    fn paint(&self, (_, u, v, id): Hit) -> (Vec3, Mat, Vec2, f32) {
        let c = &self.m.idx[id as usize * 3..][..3]; let (mut col, mut uv, mut em) = (Vec3::ZERO, Vec2::ZERO, 0.0); for (k, b) in [1.0 - u - v, u, v].into_iter().enumerate() { let q = &self.m.verts[c[k] as usize]; col += vec3(byte_lin(q.col[0]), byte_lin(q.col[1]), byte_lin(q.col[2])) * b; uv += Vec2::from(q.uv) * b; em += q.emis as f32 / 255.0 * b }
        if let Some((skin, _)) = self.skin.as_ref().filter(|_| painted(uv)) { col *= skin.colour(uv) } (col, Mat::from_u8(self.m.verts[c[0] as usize].mat), uv, em)
    }
    fn shade(&self, o: Vec3, dir: Vec3, hit: Hit, s: &Seq) -> Vec3 {
        let (t, u, v, id) = hit; let (vc, mat, uv, em) = self.paint(hit); let ix = &self.m.idx[id as usize * 3..][..3]; let q = [0, 1, 2].map(|k| &self.m.verts[ix[k] as usize]); let b = [1.0 - u - v, u, v]; let r = self.r;
        let gn = (q[1].p() - q[0].p()).cross(q[2].p() - q[0].p()).normalize_or(Vec3::Z); let gn = if gn.dot(dir) > 0.0 { -gn } else { gn }; let mut n = (q[0].n() * b[0] + q[1].n() * b[1] + q[2].n() * b[2]).normalize_or(gn); if n.dot(gn) < 0.0 { n = -n }
        let info = mat.info(); let skin = self.skin.as_ref().filter(|_| painted(uv)).map(|(s, t)| (s.at(uv), (0..3).map(|k| t[ix[k] as usize] * b[k]).sum::<Vec3>())); let (tx, nm) = self.lib[mat as usize].as_ref().filter(|_| skin.is_none()).map_or((Vec3::ONE, vec3(0.0, 0.0, 0.6)), |l| { let (a, n) = l.at(uv); let k = calm(mat); (l.mean.lerp(a, k), vec3(n.x * k, n.y * k, n.z)) }); let (tu, tv) = self.tan[id as usize]; n = match &skin { Some((p, t)) => (*t * p.normal.x + n.cross(*t) * p.normal.y + n * p.normal.z).normalize_or(n), None => (n + (tu * nm.x + tv * nm.y) * 0.8).normalize_or(n) }; let nd = n.dot(dir); if nd > -0.02 { n = (n - dir * (nd + 0.02)).normalize_or(gn) }
        let base = vc * tx * if mat == Mat::GunMetal && skin.is_none() { self.steel } else { 1.0 }; if info.flags & M_EMISSIVE != 0 || em > 0.02 { let e = if em > 0.02 { (em * 8.0).min(2.0) } else { 1.2 }; return base * (0.35 + e * (0.55 + 0.45 * n.dot(-dir).max(0.0))) }
        let metal = match mat { Mat::MetalBare => 0.92, Mat::GunMetal => 0.80, _ => info.metallic }; let rough = (nm.z * match mat { Mat::Plastic | Mat::Glass => 0.55, Mat::GunPolymer => 0.72, Mat::MetalPainted | Mat::Flat => 0.66, Mat::MetalBare | Mat::GunMetal => 0.80, _ => 1.0 }).clamp(0.12, 0.95); let (metal, rough) = skin.as_ref().map_or((metal, rough), |(p, _)| (p.metal, p.rough.clamp(0.12, 0.95)));
        let p = o + dir * t + gn * self.eps; let vao = 0.45 + 0.55 * (0..3).map(|k| q[k].col[3] as f32 * b[k]).sum::<f32>() / 255.0; let vao = vao * skin.as_ref().map_or(1.0, |(p, _)| 0.35 + 0.65 * p.open); let mut dif = Vec3::ZERO;
        for (i, l) in self.lamps.iter().enumerate() { let ld = cone(l.dir, l.half, s.d2(i)); let k = n.dot(ld); if k > 0.0 && gn.dot(ld) > 0.0 && self.bvh.hit(p, ld, r * 4.0, true).is_none() { dif += l.col * k } }
        // one bounce: open sky of the studio, or the colour of the neighbouring part
        let hd = cosine(n, s.d2(3)); let h2 = if gn.dot(hd) > 0.0 { self.bvh.hit(p, hd, r * 1.2, false) } else { None };
        dif += match h2 { None => walls(hd), Some(h) => { let c = self.paint(h); c.0 * vec3(0.55, 0.50, 0.56) * (0.25 + 0.75 * (h.0 / (r * 0.6)).min(1.0)) + c.0 * if c.3 > 0.02 { c.3 * 5.0 } else { 0.0 } } } * vao;
        // one glossy ray (GGX), weighted with Fresnel
        let a2 = (rough * rough).max(0.01).powi(2); let e = s.d2(1); let ct = ((1.0 - e.x) / (1.0 + (a2 - 1.0) * e.x)).max(0.0).sqrt(); let st = (1.0 - ct * ct).max(0.0).sqrt(); let (tt, bb) = basis(n); let hv = tt * (st * (e.y * TAU).cos()) + bb * (st * (e.y * TAU).sin()) + n * ct; let rd = dir - hv * (2.0 * dir.dot(hv));
        let f0 = Vec3::splat(0.045).lerp(base, metal); let fr = f0 + (Vec3::ONE - f0).max(Vec3::ZERO) * (1.0 - rough * 0.7) * (1.0 - n.dot(-dir).clamp(0.0, 1.0)).powi(5);
        let sp = if gn.dot(rd) <= 0.0 { Vec3::ZERO } else { match self.bvh.hit(p, rd, r * 1.2, false) { None => mirror(rd, &self.lamps), Some(h) => { let c = self.paint(h); c.0 * (0.45 + if c.3 > 0.02 { c.3 * 6.0 } else { 0.0 }) } } };
        // the key falls off across the object, so no large plane is one flat value; a grazing edge light draws the upper outline
        let q = o + dir * t; let fall = 1.0 + 0.34 * ((q.y * 0.80 - q.x * 0.60) / r).clamp(-1.0, 1.0); let fall = fall * self.face.map_or(1.0, |f| 0.94 + 0.42 * (-(q - f).length_squared() / 0.030).exp()); let edge = (1.0 - n.dot(-dir).clamp(0.0, 1.0)).powf(2.2) * (n.y * 0.85 + n.x * 0.35).max(0.0) * vao;
        if self.arms > 0.0 {
            let grey = vc.max_element() < 0.5 /* cream and white are paint */ && vc.max_element() - vc.min_element() < 0.42 * vc.max_element(); let lum = |c: Vec3| c.dot(vec3(0.30, 0.59, 0.11)); let rim = edge.powf(1.5) * 1.5;
            let v = self.arms * (0.42 + 0.58 * metal) * lum((base * dif * ((1.0 - metal) * 0.50 + metal * 0.12) + fr * sp.min(Vec3::splat(2.5)) * vao) * fall);
            return if grey { Vec3::splat(0.92 * v / (1.0 + 1.6 * v)) * vec3(0.99, 1.0, 1.015) + vec3(1.0, 0.985, 0.96) * rim }
                else { (base * dif * 0.50 + fr * sp.min(Vec3::splat(2.0)) * 0.35 * vao) * fall + (Vec3::splat(0.12) + base) * vec3(1.0, 0.93, 0.84) * rim }
        }
        (base * dif * ((1.0 - metal) * 0.50 + metal * 0.12) + fr * sp.min(Vec3::splat(5.0)) * vao) * fall + (Vec3::splat(0.35) + base) * if self.face.is_some() { vec3(0.74, 0.90, 1.06) } else { vec3(1.0, 0.84, 0.72) } * edge * (1.9 + self.gloss)
            + if self.gloss > 0.0 && rough < 0.75 { let l = self.lamps[0].dir; let h = (l - dir).normalize_or(n); if self.bvh.hit(p, l, r * 4.0, true).is_none() { vec3(1.0, 0.96, 0.88) * (n.dot(h).max(0.0).powi(260) * 9.0 * self.gloss) } else { Vec3::ZERO } } else { Vec3::ZERO }
    }
}
/// Trace a mesh into w x h pixels; its picture bounds fill `fill` of the frame.
fn shoot(m: &MeshData, p: &Pose, lib: &Lib, size: (u32, u32), spp: u32) -> Film { shoot_painted(m, None, p, lib, size, spp) }
/// The same with a baked surface: `skin` and the tangents of the mesh's vertices (`baked_skin::tangents`).
pub(crate) fn shoot_painted(m: &MeshData, skin: Option<(&Skin, &[Vec3])>, p: &Pose, lib: &Lib, (w, h): (u32, u32), spp: u32) -> Film {
    let rot = Quat::from_rotation_z(p.roll.to_radians()) * Quat::from_rotation_x(p.tip.to_radians()) * Quat::from_rotation_y(p.yaw.to_radians()); let (a, b) = m.bounds();
    let face = p.face.map(|f| rot * ((f - (a + b) * 0.5) * p.stretch)); let mut m = m.clone().at((a + b) * -0.5).scaled(p.stretch).rot(rot); m.skin.clear(); let skin = skin.filter(|(_, t)| t.len() == m.verts.len()).map(|(s, t)| (s, t.iter().map(|t| (rot * (*t * p.stretch)).normalize_or_zero()).collect())); let r = m.verts.iter().map(|v| v.p().length()).fold(0.01, f32::max); let d = r * p.dist; let eye = vec3(0.0, 0.0, d);
    let (lo, hi) = m.verts.iter().map(|v| { let q = v.p(); q.truncate() / (d - q.z) }).fold((Vec2::MAX, Vec2::MIN), |(l, h), q| (l.min(q), h.max(q))); let ext = (hi - lo).max(Vec2::splat(1e-6)); let side = if p.long { 0.88 } else { p.fill }; let mut sc = (w as f32 * side / ext.x).min(h as f32 * side / ext.y);
    if p.long { let len = (0..36).map(|i| { let a = Vec2::from_angle(i as f32 * PI / 36.0); let (l, h) = m.verts.iter().map(|v| { let q = v.p(); q.truncate().dot(a) / (d - q.z) }).fold((f32::MAX, f32::MIN), |(l, h), q| (l.min(q), h.max(q))); h - l }).fold(1e-6, f32::max); sc = sc.min(vec2(w as f32, h as f32).length() * p.fill / len) } let mid = (lo + hi) * 0.5; let org = vec2(w as f32, h as f32) * (Vec2::splat(0.5) + p.shift);
    let tan = m.idx.chunks_exact(3).map(|c| { let v = [0, 1, 2].map(|k| &m.verts[c[k] as usize]); let (e1, e2) = (v[1].p() - v[0].p(), v[2].p() - v[0].p()); let u = v.map(|v| Vec2::from(v.uv)); let (d1, d2) = (u[1] - u[0], u[2] - u[0]); let s = d1.perp_dot(d2); if s.abs() < 1e-12 { return (Vec3::ZERO, Vec3::ZERO) } (((e1 * d2.y - e2 * d1.y) / s).normalize_or_zero(), ((e2 * d1.x - e1 * d2.x) / s).normalize_or_zero()) }).collect();
    let up = rot * Vec3::Y; let gy = m.verts.iter().map(|v| v.p().dot(up)).fold(f32::MAX, f32::min); let set = Set { bvh: Bvh::new(&m), m, skin, tan, lib, lamps: if face.is_some() { portrait_lamps() } else { lamps() }, r, eps: r * 2e-4, steel: p.steel, gloss: p.gloss, arms: p.arms, face }; let key = set.lamps[0].dir.lerp(up, 0.35).normalize();
    let mut px = vec![Vec4::ZERO; (w * h) as usize]; let mut sh = vec![0.0f32; (w * h) as usize]; let g = spp.isqrt().max(1); let all = (g * g) as f32;
    px.par_chunks_mut(w as usize).zip(sh.par_chunks_mut(w as usize)).enumerate().for_each(|(y, (row, srow))| for x in 0..w as usize {
        let (mut c, mut n, mut occ) = (Vec3::ZERO, 0.0, 0.0); let mut s = Seq::new(x as u32, y as u32);
        for i in 0..g * g { s.i = i as f32; let j = vec2((i % g) as f32 + 0.5, (i / g) as f32 + 0.5) / g as f32; let q = (vec2(x as f32, y as f32) + j - org) * vec2(1.0, -1.0) / sc + mid; let dir = q.extend(-1.0).normalize();
            if let Some(hit) = set.bvh.hit(eye, dir, 1e9, false) { c += set.shade(eye, dir, hit, &s).min(Vec3::splat(6.0)); n += 1.0 }
            else if p.stands { let k = dir.dot(up); if k < -1e-3 { let q = eye + dir * ((gy - eye.dot(up)) / k) + up * set.eps; let near = 1.0 - smoothstep(r * 0.75, r * 1.25, (q - up * gy).length());
                if near > 0.0 { let hit = |d: Vec3, l: f32| set.bvh.hit(q, d, r * l, true).is_some() as u8 as f32; occ += (hit(cone(key, 0.45, s.d2(0)), 3.0) * 0.42 + hit(cosine(up, s.d2(3)), 0.7) * 0.58) * near } } } }
        if n > 0.0 { row[x] = (c / n * p.exposure).extend(n / all) } srow[x] = occ / (all - n).max(1.0);
    });
    Film { w, h, px, sh, plain: p.arms > 0.0 }
}

// ------------------------------------------------------------------------------------------------ darkroom
/// Filmic curve, blacks that stop near L* 22 (they sit in a bright field), then a little extra colour: these pictures compete with a bright world.
fn grade(c: Vec3, plain: bool) -> Vec3 { let c = c * 0.80; let q = (c * (c * 2.51 + 0.03) / (c * (c * 2.43 + 0.59) + 0.14)).clamp(Vec3::ZERO, Vec3::ONE); let s = vec3(to_srgb(q.x), to_srgb(q.y), to_srgb(q.z)); let s = s + if plain { vec3(0.110, 0.112, 0.118) } else { vec3(0.165, 0.180, 0.260) } * (1.0 - s.max_element()).powi(3); let l = s.dot(vec3(0.3, 0.59, 0.11)); (Vec3::splat(l) + (s - l) * 1.16).clamp(Vec3::ZERO, Vec3::ONE) }
fn blur(v: &[f32], w: usize, h: usize, sig: f32) -> Vec<f32> {
    let r = (sig * 2.6).ceil() as i64; let k: Vec<f32> = (-r..=r).map(|i| (-(i * i) as f32 / (2.0 * sig * sig)).exp()).collect(); let s: f32 = k.iter().sum();
    let pass = |v: &[f32], dx: i64, dy: i64| -> Vec<f32> { (0..w * h).into_par_iter().map(|i| { let (x, y) = ((i % w) as i64, (i / w) as i64); let mut a = 0.0; for (j, k) in k.iter().enumerate() { let o = j as i64 - r; let (x, y) = (x + dx * o, y + dy * o); if x >= 0 && y >= 0 && x < w as i64 && y < h as i64 { a += v[y as usize * w + x as usize] * k } } a / s }).collect() }; pass(&pass(v, 1, 0), 0, 1)
}
fn over(top: Vec4, bot: Vec4) -> Vec4 { let a = top.w + bot.w * (1.0 - top.w); if a < 1e-5 { return Vec4::ZERO } ((top.truncate() * top.w + bot.truncate() * bot.w * (1.0 - top.w)) / a).extend(a) }
fn bytes(v: Vec4) -> [u8; 4] { v.to_array().map(|x| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8) }
const SHADE: Vec3 = Vec3::new(0.045, 0.055, 0.13);
/// Portrait: the item over its own soft shadow, which falls on the backdrop (floating) or on the ground (standing).
pub(crate) fn develop(f: &Film, stands: bool) -> Image {
    let (w, h) = (f.w as usize, f.h as usize); let k = w as f32 / 512.0; let a: Vec<f32> = f.px.iter().map(|p| p.w).collect(); let near = blur(&a, w, h, 4.0 * k); let far = if stands { blur(&f.sh, w, h, 2.5 * k) } else { blur(&a, w, h, 15.0 * k) };
    let get = |v: &[f32], x: usize, y: usize, dx: f32, dy: f32| { let (x, y) = (x as i64 - (dx * k).round() as i64, y as i64 - (dy * k).round() as i64); if x < 0 || y < 0 || x >= w as i64 || y >= h as i64 { 0.0 } else { v[y as usize * w + x as usize] } }; let mut im = Image::new(f.w, f.h);
    for y in 0..h { for x in 0..w { let i = y * w + x; let edge = (x.min(w - 1 - x).min(y).min(h - 1 - y) as f32 / (if stands { 52.0 } else { 14.0 } * k)).min(1.0); let edge = edge * edge * (3.0 - 2.0 * edge);
        let s = if stands { 1.0 - (1.0 - far[i] * 0.70) * (1.0 - near[i] * 0.30) } else { 1.0 - (1.0 - get(&far, x, y, 11.0, 17.0) * 0.50) * (1.0 - get(&near, x, y, 3.0, 5.0) * 0.42) }; im.px[i] = bytes(over(grade(f.px[i].truncate(), f.plain).extend(f.px[i].w), SHADE.extend(s * edge))) } }
    im
}
/// Miniature: a firm ink outline `r` pixels wide.
fn ink(f: &Film, r: f32) -> Image {
    let (w, h) = (f.w as i64, f.h as i64); let n = r.ceil() as i64 + 1; let mut im = Image::new(f.w, f.h);
    for y in 0..h { for x in 0..w { let mut a = 0.0f32; for dy in -n..=n { for dx in -n..=n { let (u, v) = (x + dx, y + dy); if u >= 0 && v >= 0 && u < w && v < h { a = a.max(f.px[(v * w + u) as usize].w * (r + 0.5 - ((dx * dx + dy * dy) as f32).sqrt()).clamp(0.0, 1.0)) } } }
        let i = (y * w + x) as usize; let p = f.px[i]; im.px[i] = bytes(over(grade(p.truncate(), f.plain).extend(p.w), vec3(0.050, 0.075, 0.150).extend(a * 0.94))) } }
    im
}

// ------------------------------------------------------------------------------------------------ still lifes modelled here
fn bar(size: Vec3, bevel: f32, at: Vec3, m: Mat, c: u32) -> MeshData { bbox(size, bevel, 2).paint(m, rgb(c)).at(at) }
/// A lashed bundle of palings: four boards with cut tops in front (heights 5:7:4:6, like our stakes), three behind, two turns of cream rope.
fn palings() -> MeshData {
    let mut o = MeshData::new(); let t = 0.050;
    for (x, z, w, h, up, c, tip) in [(-0.150, -0.056, 0.104, 0.66, 1.0f32, 0x9A6A3C, false), (-0.030, -0.054, 0.110, 0.58, -1.0, 0xB07C48, false), (0.095, -0.056, 0.104, 0.70, 1.0, 0x8C6240, false), (-0.186, 0.0, 0.112, 0.60, 1.0, 0xD39A58, false), (-0.062, 0.004, 0.116, 0.76, -1.0, 0xC08649, true), (0.062, -0.002, 0.112, 0.55, 1.0, 0xE0AE6C, false), (0.182, 0.003, 0.108, 0.68, -1.0, 0xB97D42, false)] {
        let board = |y0: f32, y1: f32, g: f32| { let (l, r) = if up > 0.0 { (y1, y1 - w) } else { (y1 - w, y1) }; extrude(&[vec2(-w * 0.5 - g, y0), vec2(w * 0.5 + g, y0), vec2(w * 0.5 + g, r), vec2(-w * 0.5 - g, l)], t + g * 2.0, 0.007) };
        let lean = (h * 40.0f32).sin() * 0.022; let pl = |m: MeshData| m.rz(lean).at(vec3(x, -0.33, z)); o.append(&pl(board(0.0, h, 0.0).paint(Mat::WoodRough, rgb(c)))); if tip { o.append(&pl(board(h - 0.175, h + 0.002, 0.002).paint(Mat::Flat, rgb(0xF0674A)))); }
        // fresh saw cut on the sloping top
        let a = -up * FRAC_PI_4; o.append(&pl(bar(vec3(w * SQRT_2 - 0.012, 0.004, t - 0.010), 0.001, Vec3::ZERO, Mat::Flat, if tip { 0xFF8A68 } else { 0xF3D6A6 }).rz(a).at(vec3(0.0, h - w * 0.5 + 0.0015, 0.0)))); }
    let rope = |p: &[Vec3], r: f32| tube(p, &[r], 10).paint(Mat::Flat, rgb(0xFFF3D6));
    for y in [-0.175, 0.060] { for k in 0..3 { let y = y + (k as f32 - 1.0) * 0.033; let (rx, z0, z1, c) = (0.256, -0.100, 0.046, 0.026); let p = [(-rx, z0 + c), (-rx, z1 - c), (-rx + c, z1), (0.0, z1 + 0.004), (rx - c, z1), (rx, z1 - c), (rx, z0 + c), (rx - c, z0), (-rx + c, z0), (-rx, z0 + c)].map(|(x, z)| vec3(x, y + x * 0.03, z)); o.append(&rope(&p, 0.0185)); }
        o.append(&sphere(0.040, 14).paint(Mat::Flat, rgb(0xFFF3D6)).at(vec3(0.03, y, 0.066))); o.append(&rope(&[vec3(0.03, y, 0.075), vec3(0.075, y - 0.045, 0.074), vec3(0.085, y - 0.115, 0.062)], 0.0165)); } o
}
/// Two kiln blocks, clay below and cream crossing it, each with a pressed panel.
fn clay() -> MeshData {
    let mut o = MeshData::new(); let s = vec3(0.44, 0.185, 0.25); let (w, d, t, y) = (0.33, 0.145, 0.018, s.y * 0.5);
    for (c, k, p, r) in [(0xD4704A, 0xA04A30, vec3(0.0, 0.0, 0.0), 0.0f32), (0xDAB48E, 0xB08A62, vec3(-0.015, 0.190, 0.010), 0.62)] { let mut m = bar(s, 0.020, Vec3::ZERO, Mat::Flat, c).with(bar(vec3(w, 0.004, d), 0.0, vec3(0.0, y + 0.0002, 0.0), Mat::Flat, k));
        for (sx, sz, x, z) in [(w + t, t, 0.0, d * 0.5), (w + t, t, 0.0, -d * 0.5), (t, d + t, w * 0.5, 0.0), (t, d + t, -w * 0.5, 0.0)] { m.append(&bar(vec3(sx, 0.018, sz), 0.006, vec3(x, y + 0.004, z), Mat::Flat, c)); }
        // the lot mark, four short stakes, pressed into the long side
        for (i, h) in [0.050, 0.070, 0.040, 0.060].into_iter().enumerate() { m.append(&bar(vec3(0.020, h, 0.006), 0.002, vec3(-0.135 + i as f32 * 0.032, -0.035 + h * 0.5, s.z * 0.5 + 0.001), Mat::Flat, k)); } o.append(&m.ry(r).at(p)); } o
}
fn facet(m: &mut MeshData, q: [Vec3; 4], n: Vec3, c: [[u8; 3]; 4], mat: Mat) { let o = m.verts.len() as u32; for k in 0..4 { let mut v = Vertex::new(q[k], n, vec2(q[k].x, q[k].z + q[k].y)); v.col = [c[k][0], c[k][1], c[k][2], 255]; v.mat = mat as u8; m.verts.push(v) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) }
/// A thick flat plate, `s` = length, thickness, width; the corner at +X +Z is cut. Steel carries one light-to-dark streak and a bright bevel;
/// `paint` covers it except along the front edge and the cut corner, where it is worn to steel.
fn plate(s: Vec3, cut: f32, paint: Option<u32>, phase: f32) -> MeshData {
    let (l, t, w) = (s.x * 0.5, s.y * 0.5, s.z * 0.5); let k = l + w - cut; let bv = 0.010; let (mut o, mut rim) = (MeshData::new(), MeshData::new());
    let steel = |p: Vec3| { let f = ((p.x * 0.85 + p.z * 0.52) * 13.0 + phase).sin() * 0.5 + 0.5; mix_rgb(rgb(0x586873), rgb(0xFBFDFE), smoothstep(0.12, 0.88, f)) };
    let wear = |p: Vec3| { let a = p.x - p.z; 0.026 + 0.010 * (a * 31.0 + 0.6).sin() + 0.007 * (a * 73.0).sin() + 0.004 * (a * 167.0).sin() + if p.x + p.z > k - 0.05 { 0.010 } else { 0.0 } };
    // `d` is the way from the worn edges over the surface
    let mut cell = |q: [Vec3; 4], n: Vec3, d: f32, dim: f32| { let m = (q[0] + q[2]) * 0.5; match paint { Some(c) if d > wear(m) => facet(&mut o, q, n, [mul_rgb(rgb(c), dim); 4], Mat::MetalPainted), _ => facet(&mut o, q, n, q.map(|p| mul_rgb(steel(p), dim)), Mat::MetalBare) } };
    let (nx, nz) = (150, 130); let at = |i: i32, j: i32| { let z = lerp(-w + bv, w - bv, j as f32 / nz as f32); let x1 = (l - bv).min(k - bv * SQRT_2 - z); vec3(lerp(-l + bv, x1, i as f32 / nx as f32), t, z) };
    for j in 0..nz { for i in 0..nx { let q = [at(i, j), at(i, j + 1), at(i + 1, j + 1), at(i + 1, j)]; let m = (q[0] + q[2]) * 0.5; cell(q, Vec3::Y, (w - m.z).min((k - m.x - m.z) / SQRT_2), 1.0) } }
    let ring = |d: f32| { let e = k - d * SQRT_2; [vec2(-l + d, -w + d), vec2(-l + d, w - d), vec2(e - w + d, w - d), vec2(l - d, e - l + d), vec2(l - d, -w + d)] }; let (out, inn) = (ring(0.0), ring(bv));
    for e in 0..5 { let f = (e + 1) % 5; let d = out[f] - out[e]; if d.length() < 1e-4 { continue } let n = vec3(-d.y, 0.0, d.x).normalize(); let worn = e == 1 || e == 2; let ns = (d.length() / 0.005).ceil() as i32;
        for i in 0..ns { let (a, b) = (i as f32 / ns as f32, (i + 1) as f32 / ns as f32); let g = |r: &[Vec2; 5], a: f32, y: f32| { let p = r[e].lerp(r[f], a); vec3(p.x, y, p.y) };
            for h in 0..12 { let (y0, y1) = (lerp(-t, t - bv, h as f32 / 12.0), lerp(-t, t - bv, (h + 1) as f32 / 12.0)); cell([g(&out, a, y0), g(&out, b, y0), g(&out, b, y1), g(&out, a, y1)], n, if worn { (t - y1) * 1.5 } else { 1.0 }, 0.80) }
            let q = [g(&out, a, t - bv), g(&out, b, t - bv), g(&inn, b, t), g(&inn, a, t)]; facet(&mut rim, q, (n + Vec3::Y).normalize(), [if paint.is_some() && !worn { rgb(0x8AD0CE) } else { rgb(0xFFFFFF) }; 4], if paint.is_some() && !worn { Mat::MetalPainted } else { Mat::MetalBare }); } }
    o.append(&rim); o
}
/// Three thick, flat hull plates stepped like stairs: two of bare steel, the top one teal, worn at its edges, with a cut corner and four large rivets in a row.
fn hull() -> MeshData {
    let s = vec3(0.44, 0.120, 0.42); let mut o = MeshData::new();
    for (i, (cut, paint, phase)) in [(0.0, None, 0.4), (0.0, None, 2.2), (0.115, Some(0x07505A), 1.0)].into_iter().enumerate() { let k = i as f32; let mut m = plate(s, cut, paint, phase);
        if i == 2 { for j in 0..4 { m.append(&rivet().scaled(Vec3::splat(1.15)).at(vec3(-s.x * 0.5 + 0.062, s.y * 0.5, (j as f32 - 1.5) * 0.103))); } } o.append(&m.at(vec3(-0.085 * (k - 1.0), (s.y + 0.004) * k, -0.060 * (k - 1.0)))); } o
}
fn rivet() -> MeshData { lathe(&[vec2(0.028, 0.0), vec2(0.026, 0.010), vec2(0.016, 0.020), vec2(0.0, 0.023)], 18).paint(Mat::MetalBare, rgb(0xF4F1E4)) }
fn turned(p: &[(f32, f32)], m: Mat, c: u32) -> MeshData { lathe(&p.iter().map(|(x, y)| vec2(*x, *y)).collect::<Vec<_>>(), 28).paint(m, rgb(c)) }
fn cartridge(r: f32, case: f32, tip: f32, ogive: f32, c: u32) -> MeshData {
    let mut p = vec![(0.0, case - 0.001), (r * 0.76, case - 0.001)]; for i in 1..=8 { let t = i as f32 / 8.0; p.push((r * 0.76 * (1.0 - t.powf(ogive)).max(0.0), case + tip * t)) }
    turned(&[(0.0, 0.0), (r * 1.10, 0.0), (r * 1.10, r * 0.18), (r * 0.92, r * 0.26), (r * 0.92, r * 0.42), (r, r * 0.55), (r, case - r * 0.5), (r * 0.80, case), (0.0, case)], Mat::MetalBare, 0xE3AE4E).with(turned(&p, Mat::MetalPainted, c))
}
fn shell() -> MeshData { let r = 0.05; turned(&[(0.0, 0.0), (r * 1.14, 0.0), (r * 1.14, r * 0.22), (r * 1.02, r * 0.30), (r * 1.02, r * 1.1), (0.0, r * 1.1)], Mat::MetalBare, 0xE3AE4E).with(turned(&[(0.0, r), (r, r), (r, r * 3.3), (r * 0.86, r * 3.5), (r * 0.5, r * 3.42), (0.0, r * 3.42)], Mat::Plastic, 0xF0674A)).with(cylinder(r * 1.015, r * 1.015, r * 0.35, 28, 0.0).paint(Mat::Plastic, rgb(0xF6EBD0)).at(vec3(0.0, r * 2.5, 0.0))) }
/// The loose rounds of the ammunition counters: number, length and tip tell them apart, then colour.
fn rounds(k: ItemKind) -> Option<MeshData> { use ItemKind::*; let row = |m: MeshData, n: i32, gap: f32| { let mut o = MeshData::new(); for i in 0..n { let k = i as f32 - (n - 1) as f32 * 0.5; o.append(&m.clone().at(vec3(k * gap, 0.0, -0.02 * k))); } o };
    Some(match k { AmmoLight => row(cartridge(0.05, 0.12, 0.085, 2.4, 0xD9764A), 3, 0.122), AmmoMedium => row(cartridge(0.05, 0.20, 0.16, 1.7, 0x3D61A8), 2, 0.130), AmmoHeavy => row(cartridge(0.062, 0.33, 0.23, 1.45, 0x7C8C9A), 1, 0.0), AmmoShells => row(shell(), 2, 0.130), _ => return None }) }

// ------------------------------------------------------------------------------------------------ recipes
/// Portrait pose. Long things climb from lower left to upper right, muzzle towards the viewer; compact ones stand three-quarter.
/// An unfinished item uses the pose of the item it borrows from; a finished one without its own fails a test below.
fn pose(k: ItemKind) -> Pose { own_pose(k).or_else(|| k.borrows().and_then(own_pose)).unwrap_or(COMPACT) }
const COMPACT: Pose = Pose { fill: 0.74, shift: vec2(-0.035, -0.030), ..POSE };
fn own_pose(k: ItemKind) -> Option<Pose> {
    if let Some(p) = arms(k.mesh_name()) { return Some(p) }
    use ItemKind::*; // everything sits a little up and left: the lower right corner belongs to the count
    // the HUD puts the rarity stakes in the upper left corner (32 % x 17 % of the tile) and the count at the lower right
    // (lowest 27 %, from 74 % of the width; three digits on guns from 56 %): sizes and shifts keep both free
    let gun = Pose { yaw: -109.0, tip: 11.0, roll: 45.0, stretch: vec3(1.36, 1.24, 0.80), dist: 3.6, fill: 0.72, shift: vec2(-0.030, -0.005), exposure: 1.25, long: true, ..POSE }; let c = COMPACT; let stand = Pose { yaw: 212.0, tip: 22.0, stands: true, dist: 3.6, ..c };
    Some(match k {
        Pickaxe => Pose { yaw: 68.0, /* the maul leads, the blade trails */ tip: 6.0, roll: -45.0, stretch: vec3(1.75, 0.68, 0.96), exposure: 1.45, fill: 0.75, shift: vec2(0.004, 0.0), ..gun }, AssaultRifle => Pose { exposure: 1.12, fill: 0.69, shift: vec2(-0.045, -0.071), ..gun }, PumpShotgun => Pose { gloss: 0.6, ..gun }, TacShotgun => Pose { fill: 0.69, shift: vec2(-0.030, -0.022), ..gun }, Smg => Pose { stretch: vec3(1.28, 1.14, 0.92), exposure: 1.08, steel: 3.6, gloss: 1.0, fill: 0.69, shift: vec2(-0.062, -0.006), ..gun }, Pistol => Pose { yaw: -114.0, roll: 24.0, stretch: vec3(1.15, 1.0, 1.05), fill: 0.76, exposure: 1.05, long: false, ..gun },
        Sniper => Pose { stretch: vec3(1.60, 1.50, 0.66), fill: 0.75, exposure: 1.12, ..gun }, Launcher => Pose { yaw: -114.0, stretch: vec3(1.05, 1.05, 0.90), fill: 0.69, shift: vec2(-0.046, -0.007), ..gun }, ShockwaveGrenade => Pose { yaw: 150.0, tip: 24.0, roll: 22.0, fill: 0.74, dist: 3.7, exposure: 1.30, ..POSE }, Grenade => Pose { yaw: 205.0, tip: 14.0, roll: -20.0, ..c }, Bandage => Pose { yaw: 222.0, tip: 20.0, roll: -16.0, stretch: vec3(1.12, 0.92, 1.0), exposure: 0.86, shift: vec2(-0.039, 0.030), ..c }, Medkit => Pose { yaw: 208.0, tip: 18.0, fill: 0.76, shift: vec2(-0.037, 0.000), exposure: 0.98, ..stand },
        ShieldSmall => Pose { yaw: 196.0, tip: 18.0, roll: -26.0, stretch: vec3(1.10, 0.92, 1.10), exposure: 1.0, shift: vec2(0.002, -0.014), ..c }, ShieldBig => Pose { yaw: 196.0, tip: 16.0, roll: -30.0, fill: 0.78, exposure: 1.0, ..c }, AmmoLight => Pose { shift: vec2(-0.039, 0.024), ..stand }, AmmoMedium => Pose { shift: vec2(-0.039, 0.016), ..stand }, AmmoRockets => Pose { shift: vec2(-0.039, 0.016), exposure: 1.42, ..stand }, AmmoHeavy => stand, AmmoShells => Pose { exposure: 1.38, ..stand },
        Wood => Pose { yaw: 24.0, tip: 12.0, roll: -28.0, fill: 0.86, shift: Vec2::ZERO, exposure: 1.08, ..c }, Brick => Pose { yaw: 28.0, tip: 30.0, fill: 0.81, shift: Vec2::ZERO, exposure: 1.05, ..stand }, Metal => Pose { yaw: 38.0, tip: 42.0, fill: 0.86, shift: Vec2::ZERO, dist: 3.2, exposure: 0.92, ..stand }, BuildPlan => Pose { yaw: 22.0, tip: 12.0, roll: 7.0, exposure: 1.42, fill: 0.74, shift: vec2(0.020, 0.030), ..c }, 
        // drum and hook are what a player knows the grappler by; the pad is shown as the case one carries, bottles and target in front
        Grappler => Pose { yaw: -110.0, tip: 14.0, roll: 36.0, fill: 0.74, dist: 3.7, exposure: 1.60, arms: 1.75, long: true, ..POSE },
        SpikeTrap => Pose { yaw: 24.0, tip: 49.0, fill: 0.80, dist: 3.7, exposure: 1.45, stands: true, ..POSE },
        LaunchPad => Pose { yaw: 28.0, tip: 16.0, fill: 0.74, dist: 3.7, exposure: 1.40, stands: true, ..POSE }, _ => return tackle(k.mesh_name()),
    })
}
/// The rod and the seven catches, by mesh name: nose and rod tip climb to the upper right, seen from their right side (+X), the side they are made for.
fn tackle(mesh: &str) -> Option<Pose> {
    let f = Pose { yaw: -104.0, tip: 8.0, roll: 36.0, dist: 4.2, fill: 0.68, shift: vec2(-0.004, 0.012), exposure: 1.10, long: true, ..POSE };
    Some(match mesh { "gear/tide_rod" => Pose { yaw: -110.0, tip: 12.0, roll: 41.0, dist: 3.6, fill: 0.72, shift: vec2(-0.010, 0.010), exposure: 1.12, long: true, ..POSE },
        "gear/fish_wireling" => Pose { yaw: -110.0, roll: 38.0, stretch: vec3(1.6, 1.55, 0.74), fill: 0.72, exposure: 1.42, gloss: 0.5, ..f }, "gear/fish_sprat" => Pose { stretch: vec3(1.2, 1.25, 0.95), ..f }, "gear/fish_char" => Pose { stretch: vec3(1.1, 1.18, 0.92), ..f }, "gear/fish_dab" | "gear/fish_bream" => Pose { roll: 30.0, fill: 0.635, shift: vec2(-0.004, 0.024), ..f }, m if m.starts_with("gear/fish_") => f, _ => return None })
}
/// The rod is 1.9 m long and as thin as a finger: drawn true it is a scratch. For the picture its grips and blank are shortened and thickened, and
/// the reel, by which people know it, is enlarged on its foot. Same parts, same order, whole outline.
fn stub(m: &MeshData) -> MeshData {
    let mut m = m.clone(); let len = |f: f32| { let (mut o, mut a) = (0.0, -0.31f32); for (b, k) in [(0.076, 0.45), (0.236, 1.15), (0.384, 0.50), (0.52, 0.42), (9.0, 0.30)] { let e = f.clamp(a, b); o += (e - a) * k; a = b; } o + (f + 0.31).min(0.0) };
    let bend = |f: f32| 0.105 * saturate((f - 0.36) / 1.225).powf(1.7); let seat = len(0.150);
    for v in &mut m.verts { let (q, n) = (v.p(), v.n()); let f = -q.z; let up = q.y - bend(f);
        if (0.03..0.245).contains(&f) && up > 0.0225 { let k = 1.65; v.pos = [q.x * k, 0.034 + (up - 0.0225) * k, -(seat + (f - 0.150) * k)]; continue }
        // the grips and the blank grow thick, the guide rings only a little, or they would stand like a comb
        let k = 1.9; let ring = f > 0.40 && Vec2::new(q.x, up).length() > 0.0175; if ring { v.pos = [q.x * 1.25, 0.0155 * k + (up - 0.0155) * 1.25 + bend(f), -len(f)]; continue }
        let kz = ((len(f + 0.004) - len(f - 0.004)) / 0.008).max(0.1); v.pos = [q.x * k, up * k + bend(f), -len(f)]; v.set_n(vec3(n.x / k, n.y / k, n.z / kz).normalize_or(n)); } m
}
/// Side profile for the feed.
fn feed_pose(k: ItemKind) -> Pose {
    use ItemKind::*; let p = Pose { yaw: -98.0, tip: 6.0, long: false, stretch: vec3(1.2, 1.18, 0.90), fill: 0.86, dist: 6.0, exposure: 1.35, ..POSE }; let q = pose(k);
    match k { Pickaxe => Pose { yaw: 80.0, roll: -90.0, stretch: vec3(1.3, 0.78, 1.0), ..p }, Pistol => Pose { stretch: vec3(1.1, 1.0, 1.05), ..p }, k if k.is_gun() => p, k if tackle(k.mesh_name()).is_some() => Pose { stretch: q.stretch, ..p }, _ => Pose { roll: q.roll, yaw: q.yaw, tip: q.tip, stretch: Vec3::ONE, ..p } }
}
fn small_pose(k: ItemKind) -> Pose { let p = match k { ItemKind::AmmoRockets => Pose { yaw: -110.0, tip: 14.0, roll: 38.0, stretch: vec3(1.25, 1.25, 0.85), ..POSE }, k if rounds(k).is_some() => Pose { yaw: -18.0, tip: 12.0, roll: -24.0, ..POSE }, k => pose(k) }; Pose { fill: 0.86, stands: false, long: false, shift: Vec2::ZERO, exposure: p.exposure * 1.15, ..p } }

#[derive(Clone, Copy, PartialEq, Debug)] enum Look { Portrait, Ink(f32) }
struct Job<'a> { cell: Cell, key: u64, mesh: Cow<'a, MeshData>, pose: Pose, look: Look, /// place in the unpacked surfaces
    skin: Option<usize> }
pub(crate) fn fold(mut h: u64, b: &[u8]) -> u64 { let mut c = b.chunks_exact(8); for w in &mut c { h = (h ^ u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]])).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29) } for b in c.remainder() { h = (h ^ *b as u64).wrapping_mul(0x100_0000_01b3) } h }
/// How the bundles of material stand before the camera.
fn bundle(k: ItemKind) -> Pose {
    let stand = Pose { yaw: 212.0, tip: 24.0, stands: true, dist: 3.6, fill: 0.74, exposure: 1.10, ..COMPACT };
    match k { ItemKind::Brick => Pose { yaw: 206.0, ..stand }, ItemKind::Metal => Pose { tip: 28.0, exposure: 1.30, ..stand }, _ => stand }
}
/// Anything in this file or in the textures changes every key; a mesh changes only its own.
fn seed() -> u64 { fold(fold(0xcbf2_9ce4_8422_2325, include_str!("item_icons.rs").as_bytes()), env!("PAL_KEY_TEXTURES").as_bytes()) }
/// Every mesh that a picture may show with its own painted surface.
fn surfaces(sets: &[hero::HeroSet]) -> Skins {
    Skins::unpack(sets, ItemKind::ALL.iter().map(|k| k.mesh_name()).chain(["gear/launch_pad_folded", "gear/rocket", "gear/glider", "gear/backpack_a", "gear/backpack_b", "gear/backpack_c", "gear/chest_closed", "gear/ammo_box", "gear/supply_crate"]).map(|n| (n, 0)))
}
fn jobs<'r>(reg: &'r MeshRegistry, sets: &[hero::HeroSet], skins: &Skins) -> Vec<Job<'r>> {
    let base = seed(); let get = |n: &str| reg.get(n).map(|i| &reg.asset(i).lods[0]).filter(|m| !m.idx.is_empty()).map(Cow::Borrowed); let mut v: Vec<Job> = vec![];
    fn add<'a>(v: &mut Vec<Job<'a>>, base: u64, cell: Cell, m: Option<Cow<'a, MeshData>>, p: Pose, l: Look) { if let Some(m) = m { let key = fold(fold(fold(base, bytemuck::cast_slice(&m.verts)), bytemuck::cast_slice(&m.idx)), format!("{p:?}{l:?}").as_bytes()); v.push(Job { cell, key, mesh: m, pose: p, look: l, skin: None }) } }
    for k in ItemKind::ALL {
        // a held item under this budget is still a stand-in: its cells stay transparent and the HUD shows an empty slot
        if (k.is_gun() || k == ItemKind::Pickaxe) && get(k.mesh_name()).is_none_or(|m| m.idx.len() / 3 < 4000) { crate::warn!("assets", "no picture for {k:?}: its model is not finished"); continue }
        let src = || match k { ItemKind::LaunchPad => get("gear/launch_pad_folded").or_else(|| get(k.mesh_name())), ItemKind::Wood => Some(Cow::Owned(palings())), ItemKind::Brick => Some(Cow::Owned(clay())), ItemKind::Metal => Some(Cow::Owned(hull())), _ => get(k.mesh_name()).map(|m| if k.mesh_name() == "gear/tide_rod" { Cow::Owned(stub(&m)) } else { m }) }; let mini = if k == ItemKind::AmmoRockets { get("gear/rocket") } else { rounds(k).map(Cow::Owned) };
        // materials: the slot shows the bundle that lies on the ground, the counter keeps its simpler drawing
        let (big, stand) = match k { ItemKind::Wood | ItemKind::Brick | ItemKind::Metal => (get(k.mesh_name()), bundle(k)), _ => (src(), pose(k)) };
        add(&mut v, base, at::portrait(k), big, stand, Look::Portrait); add(&mut v, base, at::feed(k), src(), feed_pose(k), Look::Ink(3.2)); add(&mut v, base, at::small(k), mini.or_else(src), small_pose(k), Look::Ink(5.0));
    }
    for (kn, k) in [("wall", PieceKind::Wall), ("floor", PieceKind::Floor), ("ramp", PieceKind::Ramp), ("pyramid", PieceKind::Pyramid)] { for (r, rn) in ["wood", "brick", "metal"].into_iter().enumerate() {
        add(&mut v, base, at::piece(k, r), get(&format!("build/{rn}/{kn}/0")), Pose { yaw: 32.0, tip: if k == PieceKind::Wall { 14.0 } else { 26.0 }, fill: 0.86, stands: true, dist: 3.8, exposure: 0.80, ..POSE }, Look::Portrait) } }
    let pack = Pose { yaw: 26.0, tip: 12.0, ..POSE }; let boxy = Pose { yaw: 210.0, tip: 24.0, ..POSE };
    for (m, n, p) in [(Mark::Locker, "gear/chest_closed", boxy), (Mark::AmmoBox, "gear/ammo_box", boxy), (Mark::SupplyCrate, "gear/supply_crate", boxy), (Mark::Courier, "gear/courier", Pose { yaw: -128.0, tip: 34.0, roll: 14.0, dist: 3.4, ..POSE }), (Mark::Glider, "gear/glider", Pose { yaw: 205.0, tip: 30.0, ..POSE }), (Mark::PackA, "gear/backpack_a", pack), (Mark::PackB, "gear/backpack_b", pack), (Mark::PackC, "gear/backpack_c", pack)] {
        add(&mut v, base, at::mark(m), get(n), Pose { fill: 0.86, exposure: 1.3, ..p }, Look::Ink(5.0)); if let Some(c) = at::pack(m) { add(&mut v, base, c, get(n), p, Look::Portrait) } }
    // things modelled here (rounds, palings) are Owned and keep the shared materials; a mesh of the registry brings its name along
    for j in &mut v { if let Cow::Borrowed(m) = &j.mesh { let name = reg.meshes.iter().find(|a| a.lods.first().is_some_and(|l| std::ptr::eq(l, *m))).map(|a| a.name.as_str()); j.skin = name.and_then(|n| skins.find(sets, n, 0)); j.key = fold(j.key, &skins.key(j.skin).to_le_bytes()) } }
    v // no backdrops in the sheet: the HUD draws its own fields
}
pub(crate) const SPP: u32 = 64;
fn run(j: &Job, lib: &Lib, skins: &Skins) -> Image { let size = (j.cell[2], j.cell[3]); let film = match j.skin { Some(i) => shoot_painted(&j.mesh, Some((skins.get(i), &tangents(&j.mesh))), &j.pose, lib, size, SPP), None => shoot(&j.mesh, &j.pose, lib, size, SPP) }; match j.look { Look::Portrait => develop(&film, j.pose.stands), Look::Ink(r) => ink(&film, r) } }

/// The whole sheet. With a cache path, unchanged cells come from the file, and the file is rewritten only when something was drawn.
pub fn atlas(reg: &MeshRegistry, cache: Option<&Path>) -> Image { atlas_painted(reg, &[], cache) }
/// The same with the baked surfaces: `reg` after the packs have replaced its near meshes, and their sets.
pub fn atlas_painted(reg: &MeshRegistry, sets: &[hero::HeroSet], cache: Option<&Path>) -> Image {
    let t = Instant::now(); let skins = surfaces(sets); let js = jobs(reg, sets, &skins); let mut out = Image::new(at::WIDTH, at::HEIGHT); let mut stale: Vec<&Job> = js.iter().collect();
    if let Some((px, keys)) = cache.and_then(read) { out.px = px; stale.retain(|j| !keys.contains(&(j.key, j.cell))) } if stale.is_empty() { return out }
    let mut used = vec![false; MATS.len()]; for j in &stale { for v in &j.mesh.verts { used[Mat::from_u8(v.mat) as usize] = true } } let lib = library(&used); let t1 = t.elapsed().as_secs_f32();
    let done: Vec<Image> = stale.par_iter().map(|j| run(j, &lib, &skins)).collect(); for (j, im) in stale.iter().zip(&done) { out.blit(im, j.cell[0], j.cell[1]) }
    if let Some(p) = cache { if let Err(e) = write(p, &out, &js) { crate::warn!("assets", "cannot cache item pictures: {e}") } }
    crate::info!("assets", "item pictures: {} of {} drawn in {:.2}s (materials {t1:.2}s)", stale.len(), js.len(), t.elapsed().as_secs_f32()); out
}
/// The baked sheet as it is, even if some pictures are older than their models: the game reads, only the bake draws (minutes of processor time).
pub fn baked(path: &Path) -> Option<Image> { read(path).map(|(px, _)| Image { w: at::WIDTH, h: at::HEIGHT, px }) }
/// The real gun types, by mesh name. True length and height, 8 % more width at most: people know these outlines.
fn arms(mesh: &str) -> Option<Pose> {
    let g = Pose { yaw: -108.0, tip: 14.0, roll: 41.0, stretch: vec3(1.08, 1.0, 1.0), dist: 3.8, fill: 0.73, shift: vec2(-0.017, -0.026), exposure: 1.80, long: true, arms: 1.60, ..POSE };
    Some(match mesh {
        "gear/battle_rifle" => g,
        "gear/tac" => Pose { yaw: -106.0, roll: 43.0, exposure: 1.70, fill: 0.80, shift: vec2(-0.005, -0.010), arms: 1.85, ..g },
        "gear/pistol" => Pose { yaw: -114.0, tip: 14.0, roll: 26.0, exposure: 1.65, long: false, fill: 0.70, arms: 1.75, ..g },
        "gear/smg" => Pose { yaw: -108.0, exposure: 1.80, arms: 1.75, ..g },
        "gear/ar" => Pose { exposure: 1.75, arms: 1.80, ..g },
        "gear/launcher" => Pose { yaw: -106.0, roll: 43.0, fill: 0.81, shift: vec2(-0.005, -0.010), arms: 1.55, ..g },
        "gear/bullpup_rifle" => Pose { yaw: -106.0, exposure: 1.95, arms: 1.55, ..g },
        "gear/heavy_shotgun" => Pose { yaw: -106.0, exposure: 1.50, arms: 2.10, ..g },
        "gear/minigun" => Pose { yaw: -112.0, tip: 10.0, roll: 32.0, exposure: 1.55, fill: 0.71, arms: 1.95, ..g },
        "gear/combat_shotgun" => Pose { yaw: -128.0, tip: 12.0, roll: 38.0, exposure: 1.70, fill: 0.70, arms: 1.75, ..g },
        "gear/compact_smg" => Pose { yaw: -110.0, roll: 30.0, exposure: 1.80, fill: 0.66, arms: 1.75, ..g },
        "gear/heavy_pistol" => Pose { yaw: -114.0, tip: 14.0, roll: 26.0, exposure: 1.60, long: false, fill: 0.72, arms: 1.75, ..g },
        "gear/heavy_sniper" => Pose { yaw: -116.0, tip: 15.0, roll: 41.0, exposure: 1.65, fill: 0.81, shift: vec2(-0.005, -0.010), arms: 1.85, ..g },
        "gear/burst_rifle" => Pose { yaw: -106.0, exposure: 1.75, arms: 1.75, ..g },
        "gear/marksman_rifle" => Pose { yaw: -107.0, exposure: 1.70, fill: 0.80, shift: vec2(-0.005, -0.010), arms: 1.75, ..g },
        "gear/revolver" => Pose { yaw: -112.0, tip: 14.0, roll: 34.0, exposure: 1.75, long: false, fill: 0.72, arms: 1.75, ..g },
        "gear/light_machine_gun" => Pose { yaw: -110.0, exposure: 1.70, fill: 0.76, arms: 1.75, ..g },
        "gear/pump" => Pose { yaw: -106.0, roll: 43.0, exposure: 1.60, fill: 0.81, shift: vec2(-0.005, -0.010), arms: 1.95, ..g },
        "gear/sniper" => Pose { yaw: -107.0, exposure: 1.65, fill: 0.81, shift: vec2(-0.005, -0.010), arms: 1.80, ..g },
        _ => return None })
}

/// Release check: the file exists, fits this build, every finished item has a picture, and every picture that this registry can give is up to date. The error names what is missing.
pub fn verify(reg: &MeshRegistry, sets: &[hero::HeroSet], path: &Path) -> Result<(), String> {
    let Some((px, keys)) = read(path) else { return Err(format!("item pictures: {} is missing or unreadable", path.display())) }; let mut bad = vec![];
    for k in ItemKind::ALL.into_iter().filter(|k| k.def().ready) { let c = at::portrait(k); if !(0..c[3]).any(|y| (0..c[2]).any(|x| px[((c[1] + y) * at::WIDTH + c[0] + x) as usize][3] > 200)) { bad.push(format!("{k:?} has no picture")) } }
    let old = jobs(reg, sets, &surfaces(sets)).iter().filter(|j| !keys.contains(&(j.key, j.cell))).count(); if old > 0 { bad.push(format!("{old} pictures are older than their models")) }
    if bad.is_empty() { Ok(()) } else { Err(format!("item pictures: {}", bad.join(", "))) }
}
const MAGIC: u64 = 0x5041_4C49_434F_4E31;
/// Header (magic, width, height, count), then key and cell of every picture, then raw pixels. Anything odd means "draw it again".
fn read(p: &Path) -> Option<(Vec<[u8; 4]>, Vec<(u64, Cell)>)> {
    let d = std::fs::read(p).ok()?; let u = |i: usize| d.get(i * 8..i * 8 + 8).map(|b| u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])); if u(0)? != MAGIC || u(1)? != at::WIDTH as u64 || u(2)? != at::HEIGHT as u64 { return None } let n = u(3)? as usize; if n > 4096 { return None }
    let keys = (0..n).map(|i| { let (a, b) = (u(5 + i * 3)?, u(6 + i * 3)?); Some((u(4 + i * 3)?, [a as u32, (a >> 32) as u32, b as u32, (b >> 32) as u32])) }).collect::<Option<Vec<_>>>()?;
    let px = d.get((4 + n * 3) * 8..)?; (px.len() == (at::WIDTH * at::HEIGHT * 4) as usize).then(|| (px.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect(), keys))
}
fn write(p: &Path, im: &Image, js: &[Job]) -> std::io::Result<()> {
    let mut h = vec![MAGIC, at::WIDTH as u64, at::HEIGHT as u64, js.len() as u64]; for j in js { let c = j.cell.map(u64::from); h.extend([j.key, c[0] | c[1] << 32, c[2] | c[3] << 32]) }
    let mut b: Vec<u8> = Vec::with_capacity(h.len() * 8 + im.px.len() * 4); for v in h { b.extend(v.to_le_bytes()) } b.extend_from_slice(bytemuck::cast_slice(&im.px)); crate::paths::write_atomic(p, &b)
}

#[cfg(test)] mod tests { use super::*;
    /// Draws the real sheet and shows that a second run comes from the cache.
    #[test] #[ignore] fn sheet() {
        let mut reg = MeshRegistry::new(); pal_gear::register(&mut reg); let mut b = MeshRegistry::new(); pal_build::register(&mut b); reg.merge(b); let out = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shots/pal_icons"); let _ = std::fs::create_dir_all(&out); let c = std::env::temp_dir().join(format!("items_test_{}.bin", std::process::id()));
        let t = Instant::now(); let a = atlas(&reg, Some(&c)); println!("drawn in {:.2}s, {} threads", t.elapsed().as_secs_f32(), rayon::current_num_threads()); let t = Instant::now(); let b = atlas(&reg, Some(&c)); println!("from cache in {:.3}s", t.elapsed().as_secs_f32()); assert!(a.px == b.px); assert!(baked(&c).is_some_and(|i| i.px == a.px)); assert_eq!(verify(&reg, &[], &c), Ok(())); assert!(verify(&reg, &[], Path::new("/nonexistent")).is_err()); assert!(verify(&MeshRegistry::new(), &[], &c).is_ok()); let _ = std::fs::remove_file(&c); a.save_png(out.join("sheet.png")).unwrap();
        // small mips read across the border of a cell: nothing may be drawn on it
        for k in ItemKind::ALL { let c = at::portrait(k); let on = (0..c[2]).flat_map(|i| [(i, 0), (i, c[3] - 1), (0, i.min(c[3] - 1)), (c[2] - 1, i.min(c[3] - 1))]).filter(|(x, y)| a.px[((c[1] + y) * a.w + c[0] + x) as usize][3] > 0).count(); assert!(on == 0, "{k:?}: {on} pixels on the border of its cell") }
        for k in ItemKind::ALL { let c = at::portrait(k); let n = (0..c[3]).flat_map(|y| (0..c[2]).map(move |x| (x, y))).filter(|(x, y)| a.px[((c[1] + y) * a.w + c[0] + x) as usize][3] > 250).count(); println!("{k:?} covers {:.0} %", n as f32 / (c[2] * c[3]) as f32 * 100.0) }
    }
    /// The HUD samples small mips, so a portrait that fills its cell would bleed into its neighbour: poses must leave a margin.
    // limit: test nothing_is_drawn_in_the_backdrop_row is gone, its row left the sheet with the 384 px cells; portraits_are_framed_with_a_margin guards the bleeding, QA yes
    #[test] fn portraits_are_framed_with_a_margin() { let mut reg = MeshRegistry::new(); pal_gear::register(&mut reg); let v = jobs(&reg, &[], &surfaces(&[])); assert!(v.len() > 60); for j in v.iter().filter(|j| j.cell[2] == at::CELL) { assert!(j.pose.fill <= 0.88, "{:?}", j.cell) } }
    /// Whoever sets an item to `ready` also gives it a pose here: a borrowed or a default one shows the wrong side of it.
    #[test] fn finished_items_have_their_own_pose() { for k in ItemKind::ALL { assert!(!k.def().ready || own_pose(k).is_some(), "{k:?} is ready but has no pose of its own in item_icons.rs"); assert!(k.borrows().is_none_or(|l| own_pose(l).is_some()), "{k:?} borrows from an item without a pose") } }
    /// Rod and catches before they are items: portraits, small pictures and feed profiles in one strip.
    #[test] #[ignore] fn fishing() {
        let mut reg = MeshRegistry::new(); pal_gear::register(&mut reg); let lib = library(&vec![true; MATS.len()]); let mut o = Image::new(4096, 640);
        for (i, n) in ["tide_rod", "fish_sprat", "fish_dab", "fish_bream", "fish_brass", "fish_wireling", "fish_char", "fish_perch"].iter().enumerate() { let n = format!("gear/{n}"); let a = &reg.asset(reg.id(&n)).lods[0]; let m = if n == "gear/tide_rod" { stub(a) } else { a.clone() }; let p = tackle(&n).unwrap(); let x = i as u32 * 512;
            o.blit(&develop(&shoot(&m, &p, &lib, (512, 512), SPP), p.stands), x, 0); o.blit(&ink(&shoot(&m, &Pose { fill: 0.86, long: false, shift: Vec2::ZERO, exposure: p.exposure * 1.15, ..p }, &lib, (128, 128), SPP), 5.0), x, 512); o.blit(&ink(&shoot(&m, &Pose { yaw: -98.0, tip: 6.0, stretch: p.stretch, fill: 0.86, dist: 6.0, exposure: 1.35, ..POSE }, &lib, (256, 128), SPP), 3.2), x + 200, 512); }
        o.save_png(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shots/pal_icons/fishing.png")).unwrap();
    }
}
