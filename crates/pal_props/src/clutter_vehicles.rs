//! Vehicles: sedan, pickup, parcel van, tractor and a clinker boat. All invented, nose toward -Z.
//!
//! Road bodies are sheet metal lofts. [`Body`] is the lower shell: a rounded-rectangle plan ring swept up a side profile, with wheel
//! arches cut out of the lower edge and a crowned deck (bonnet / boot) on top. [`Cab`] is the glasshouse: a tapered ring with rounded,
//! gasketed windows let into it. Shut lines, trim and lamps are placed through the same surface maps, so they always follow the metal.
use super::util::*;
use super::{px, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub static PROPS: &[Prop] = &[
    px("car_sedan", sedan, 2.4, 1.5, true, false), px("car_pickup", pickup, 2.7, 1.5, true, false),
    px("car_sedan.b", sedan_b, 2.4, 1.5, true, false), px("car_sedan.c", sedan_c, 2.4, 1.5, true, false), px("car_sedan.d", sedan_d, 2.4, 1.5, true, false), px("car_sedan.e", sedan_e, 2.4, 1.5, true, false),
    px("car_pickup.b", pickup_b, 2.7, 1.5, true, false), px("car_pickup.c", pickup_c, 2.7, 1.5, true, false), px("van", van, 2.8, 1.5, true, false),
    px("tractor", tractor, 2.2, 1.5, true, false), px("boat_small", boat, 2.5, 1.5, true, false),
];

const SEAM: S = s(Mat::Rubber, 0x2B3040);
const WELL: S = s(Mat::Rubber, 0x30333F);
const TYRE: S = s(Mat::Rubber, 0x34363F);
const TRIM: S = s(Mat::Fabric, 0x5A4A48);
const LINING: S = s(Mat::Fabric, 0x4A4E5C);
const SEAT: S = s(Mat::Leather, 0x9A5A3C);
const LENS: S = s(Mat::Plastic, 0xF6EDD2);
const INDIC: S = s(Mat::Plastic, 0xF0A03A);
/// Opaque stand-in for glass over a dark cabin, used once the interior is dropped.
const PANE: S = s(Mat::Plastic, 0x35444F);
/// Dried mud with salt in it.
const MUD: S = s(Mat::Plaster, 0xA08E72);
/// A door from another car, or one that stood in the sun: near the body colour, never equal to it.
const FADED: S = s(Mat::MetalPainted, 0xDEDACB).tint();

// ---------------------------------------------------------------- surface helpers
/// Quad sheet over an index grid; outward normal = dP/di x dP/dj. Normals come later from [`fin`].
fn sheet(nu: usize, nv: usize, p: impl Fn(usize, usize) -> Vec3, keep: impl Fn(usize, usize) -> bool) -> MeshData {
    let mut m = MeshData::new();
    for j in 0..nv { for i in 0..nu { m.verts.push(Vertex::new(p(i, j), Vec3::Y, Vec2::ZERO)) } }
    let mut tri = |a: usize, b: usize, c: usize| { let q = [a, b, c].map(|i| m.verts[i].p()); if (q[1] - q[0]).cross(q[2] - q[0]).length_squared() > 1e-13 { m.idx.extend([a as u32, b as u32, c as u32]) } };
    for j in 0..nv - 1 { for i in 0..nu - 1 { if keep(i, j) { let a = j * nu + i; tri(a, a + 1, a + nu + 1); tri(a, a + nu + 1, a + nu) } } }
    m
}
fn fin(m: MeshData, hard: f32) -> MeshData { m.smooth_normals(hard).uv_box() }
/// Turn every triangle toward the direction wanted at its centroid.
fn face(mut m: MeshData, want: impl Fn(Vec3) -> Vec3) -> MeshData {
    for c in m.idx.chunks_mut(3) { let q = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); if (q[1] - q[0]).cross(q[2] - q[0]).dot(want((q[0] + q[1] + q[2]) / 3.0)) < 0.0 { c.swap(1, 2) } }
    m
}
fn flip(mut m: MeshData) -> MeshData { for c in m.idx.chunks_mut(3) { c.swap(1, 2) } for v in &mut m.verts { let n = -v.n(); v.set_n(n) } m }
/// Bend a flat mesh (XY plane, depth along +Z) onto a surface: f(x, y, depth).
fn wrap(mut m: MeshData, out: Vec3, f: impl Fn(Vec3) -> Vec3) -> MeshData { let flat = m.clone(); for v in &mut m.verts { v.pos = f(v.p()).into() }
    let mut fl = 0.0; for (c, d) in m.idx.chunks(3).zip(flat.idx.chunks(3)) { let n = |m: &MeshData, c: &[u32]| { let q = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); (q[1] - q[0]).cross(q[2] - q[0]) }; fl += n(&m, c).dot(out) * n(&flat, d).z }
    if fl < 0.0 { for c in m.idx.chunks_mut(3) { c.swap(1, 2) } } fin(m, 30.0) }
/// Closed section swept along a path of (position, outward) pairs, capped. Section x = outward, y = up.
fn sweep(path: &[(Vec3, Vec3)], sec: &[Vec2], hard: f32) -> MeshData {
    let n = sec.len(); let c = sec.iter().sum::<Vec2>() / n as f32; let at = |i: usize, q: Vec2| path[i].0 + path[i].1 * q.x + Vec3::Y * q.y;
    let mut m = sheet(path.len(), n + 1, |i, j| at(i, sec[j % n]), |_, _| true);
    for (i, d) in [(0, path[0].0 - path[1].0), (path.len() - 1, path[path.len() - 1].0 - path[path.len() - 2].0)] { let mut f = MeshData::new(); f.verts.push(Vertex::new(at(i, c), Vec3::Y, Vec2::ZERO)); for q in sec { f.verts.push(Vertex::new(at(i, *q), Vec3::Y, Vec2::ZERO)) } for j in 0..n as u32 { f.idx.extend([0, 1 + j, 1 + (j + 1) % n as u32]) } m.append(&face(f, |_| d)); }
    let (q0, q1) = (at(0, sec[0]), at(0, sec[1])); let nrm = (at(1, sec[0]) - q0).cross(at(1, sec[1]) - q0); let out = (q0 + q1) * 0.5 - at(0, c);
    let k = (path.len() - 1) * n * 2; let bad = nrm.dot(out) < 0.0; if bad { for c in m.idx.chunks_mut(3).take(k) { c.swap(1, 2) } }
    fin(m, hard)
}
/// Rounded-rectangle plan ring: half width, front z, rear z, corner radius.
#[derive(Clone, Copy)]
struct Ring { w: f32, zf: f32, zr: f32, r: f32 }
impl Ring {
    /// (x, z) at `s`: 0 front centre, 1..2 front corner, 2..3 flank, 3..4 rear corner, 5 rear centre. Negative s mirrors to -X.
    fn at(&self, s: f32) -> Vec2 { if s < 0.0 { let q = self.at(-s); return vec2(-q.x, q.y) } let Ring { w, zf, zr, r } = *self;
        if s <= 1.0 { vec2(s * (w - r), zf) } else if s <= 2.0 { let a = (s - 1.0) * FRAC_PI_2; vec2(w - r + r * a.sin(), zf + r - r * a.cos()) } else if s <= 3.0 { vec2(w, lerp(zf + r, zr - r, s - 2.0)) } else if s <= 4.0 { let a = (s - 3.0) * FRAC_PI_2; vec2(w - r + r * a.cos(), zr - r + r * a.sin()) } else { vec2((5.0 - s) * (w - r), zr) } }
    /// Outward plan normal as (x, z).
    fn n(s: f32) -> Vec2 { let q = s.abs(); let a = if q <= 1.0 { 0.0 } else if q <= 2.0 { q - 1.0 } else if q <= 3.0 { 1.0 } else if q <= 4.0 { q - 2.0 } else { 2.0 } * FRAC_PI_2; vec2(a.sin() * s.signum(), -a.cos()) }
    /// Half width at z (narrows through the corners).
    fn half(&self, z: f32) -> f32 { let d = (z - self.zf).min(self.zr - z); if d >= self.r { self.w } else { let q = self.r - d.max(0.0); self.w - self.r + (self.r * self.r - q * q).max(0.0).sqrt() } }
}
/// Eased 1 -> 0 as z runs from `a` to `b`.
fn fade(z: f32, a: f32, b: f32) -> f32 { let k = saturate((z - a) / (b - a)); 1.0 - k * k * (3.0 - 2.0 * k) }

// ---------------------------------------------------------------- lower shell
struct Arch { z: f32, y: f32, r: f32 }
struct Body {
    g: Ring, sill: f32,
    /// z -> shoulder height.
    top: &'static [(f32, f32)],
    /// (v, side inset, nose setback, tail setback) from sill v=0 to shoulder v=1.
    prof: &'static [[f32; 4]],
    /// Plan taper toward the ends, and how much the nose and tail faces bow outward at their centre.
    bow: f32, crown: (f32, f32), arches: &'static [Arch],
    /// Deck section: (|t|, height above the shoulder); t = x / half width.
    deck: &'static [(f32, f32)],
}
impl Body {
    fn col(&self, v: f32, c: usize) -> f32 { for w in self.prof.windows(2) { if v <= w[1][0] { return lerp(w[0][c], w[1][c], saturate((v - w[0][0]) / (w[1][0] - w[0][0]))) } } self.prof[self.prof.len() - 1][c] }
    fn topy(&self, z: f32) -> f32 { key(self.top, z) }
    fn v(&self, z: f32, y: f32) -> f32 { (y - self.sill) / (self.topy(z) - self.sill) }
    /// Reference plan point + profile height -> world. `off` pushes outward along the plan.
    fn p(&self, x: f32, z: f32, v: f32) -> Vec3 {
        let g = &self.g; let mid = (g.zf + g.zr) * 0.5; let half = (g.zr - g.zf) * 0.5; // each setback fades over at least 1.9x its own depth, or the surface would fold back on itself
        let e = self.prof[self.prof.len() - 1]; let len = |back: f32| (0.22 + g.r * 0.4).max(1.9 * back); let (a, b) = (g.zf + g.r * 0.6, g.zr - g.r * 0.6); let kf = fade(z, a, a + len(e[2] + self.crown.0)); let kr = fade(z, b, b - len(e[3] + self.crown.1)); let q = (x / g.w) * (x / g.w);
        vec3(x * (1.0 - self.col(v, 1) / g.w) * (1.0 - self.bow * ((z - mid) / half).powi(2)), lerp(self.sill, self.topy(z), v), z + (self.col(v, 2) + self.crown.0 * q) * kf - (self.col(v, 3) + self.crown.1 * q) * kr)
    }
    fn side(&self, z: f32, y: f32, off: f32) -> Vec3 { self.p(self.g.w, z, self.v(z, y)) + Vec3::X * off }
    fn nose(&self, x: f32, y: f32, off: f32) -> Vec3 { self.p(x, self.g.zf, self.v(self.g.zf, y)) - Vec3::Z * off }
    fn tail(&self, x: f32, y: f32, off: f32) -> Vec3 { self.p(x, self.g.zr, self.v(self.g.zr, y)) + Vec3::Z * off }
    /// Point on the bonnet / boot, t = -1..1 across.
    fn deckp(&self, t: f32, z: f32, off: f32) -> Vec3 { let g = &self.g; let k = (1.0 - fade(z, g.zf, g.zf + 0.4)) * (1.0 - fade(z, g.zr, g.zr - 0.4)); self.p(t * g.half(z), z, 1.0) + Vec3::Y * (key(self.deck, t.abs()) * k + off) }
    fn low(&self, z: f32) -> f32 { self.arches.iter().fold(self.sill, |y, a| { let d = z - a.z; if d.abs() < a.r { y.max(a.y + (a.r * a.r - d * d).sqrt()) } else { y } }) }
    fn rows(&self, lod: u8) -> Vec<f32> { let all: Vec<f32> = self.prof.iter().map(|p| p[0]).collect(); match lod { 0 => all, 1 => vec![0.0, self.crease(), 0.90, 1.0], _ => vec![0.0, self.crease(), 1.0] } }
    /// Height (v) of the widest line of the flank.
    fn crease(&self) -> f32 { self.prof.iter().min_by(|a, b| a[1].total_cmp(&b[1])).map_or(0.7, |p| p[0]) }
    /// Half-loop columns front centre -> rear centre as reference plan points, and whether the deck needs a row there. `cuts` are z stations that must exist.
    fn cols(&self, lod: u8, ts: &[f32], cuts: &[f32]) -> Vec<(Vec2, bool)> {
        let g = &self.g; let (nc, na, gap) = match lod { 0 => (if g.r < 0.1 { 2 } else if g.r < 0.12 { 4 } else { 5 }, 16, 0.42), 1 => (2, 6, 1.2), _ => (1, 3, 9.0) };
        let mut z = vec![g.zf + g.r, g.zr - g.r]; z.extend_from_slice(cuts); if lod < 2 { z.extend(self.top.iter().map(|t| t.0).filter(|t| *t > g.zf + g.r && *t < g.zr - g.r)) } let main = z.clone();
        for a in self.arches { for i in 0..=na { z.push(a.z - a.r * (i as f32 / na as f32 * PI).cos()) } if lod == 0 { z.extend([a.z - a.r - 0.09, a.z + a.r + 0.09]) } } // the last pair keeps lip AO from smearing along the doors
        z.sort_by(f32::total_cmp); z.dedup_by(|a, b| (*a - *b).abs() < 5e-4); let mut zs = vec![(z[0], true)]; let mut at = z[0];
        for w in z.windows(2) { let n = ((w[1] - w[0]) / gap).ceil().max(1.0) as usize; for i in 1..=n { let q = lerp(w[0], w[1], i as f32 / n as f32); let must = i == n && main.iter().any(|m| (m - w[1]).abs() < 1e-3); let row = must || q - at > gap * 0.8; if row { at = q } zs.push((q, row)) } }
        let pos: Vec<f32> = ts.iter().copied().filter(|t| *t >= 0.0).collect(); let at = |s: f32| (g.at(s), true); let mut o: Vec<(Vec2, bool)> = pos.iter().map(|t| at(*t)).collect(); o.extend((1..nc).map(|i| at(1.0 + i as f32 / nc as f32))); o.extend(zs.iter().map(|z| (vec2(g.w, z.0), z.1))); o.extend((1..nc).map(|i| at(3.0 + i as f32 / nc as f32))); o.extend(pos.iter().rev().map(|t| at(5.0 - *t))); o
    }
    /// Whole painted shell. `open`: z range where the deck is only a ledge outside |t| = the second-last deck key (None = no deck at all).
    fn shell(&self, lod: u8, cuts: &[f32], open: Option<(f32, f32)>) -> MeshData {
        let mut half: Vec<f32> = match lod { 2 => vec![0.0, 1.0], 1 => vec![0.0, 0.7, self.deck[self.deck.len() - 2].0, 1.0], _ => self.deck.iter().map(|d| d.0).collect() }; half.sort_by(f32::total_cmp); half.dedup();
        let ts: Vec<f32> = half.iter().rev().map(|t| -t).chain(half.iter().skip(1).copied()).collect();
        let mut cs = cuts.to_vec(); if let (Some((a, b)), true) = (open, lod < 2) { cs.extend([a, b]) } let cols = self.cols(lod, &ts, &cs); let rows = self.rows(lod);
        let side = sheet(rows.len(), cols.len(), |i, j| { let c = cols[j].0; let v = if c.x > self.g.w - 1e-4 { rows[i].max(self.v(c.y, self.low(c.y))) } else { rows[i] };
            // a column the deck has no row for sits on the deck's straight edge, or hairline cracks show along the shoulder
            if i + 1 == rows.len() && !cols[j].1 && open.is_some() { let (a, b) = ((0..j).rev().find(|q| cols[*q].1).unwrap_or(0), (j + 1..cols.len()).find(|q| cols[*q].1).unwrap_or(cols.len() - 1)); let (a, b) = (cols[a].0, cols[b].0); return self.p(a.x, a.y, 1.0).lerp(self.p(b.x, b.y, 1.0), (c.y - a.y) / (b.y - a.y)) }
            self.p(c.x, c.y, v) }, |_, _| true);
        let mut m = side.mirrored_x();
        if let Some((a, b)) = open { let n = half.len(); let d: Vec<f32> = cols[n - 1..=cols.len() - n].iter().filter(|c| c.1).map(|c| c.0.y).collect(); let led = half[n - 2] - 1e-4;
            m.append(&sheet(d.len(), ts.len(), |i, j| self.deckp(ts[j], d[i], 0.0), |i, j| { let z = (d[i] + d[i + 1]) * 0.5; lod > 1 || !(z > a && z < b) || (ts[j].abs() > led && ts[j + 1].abs() > led) })); }
        fin(m, 22.0)
    }
    /// Raised or inked line following the flank; points are (z, y).
    fn trace(&self, path: &[Vec2], w: f32, off: f32) -> MeshData {
        let mut q = vec![path[0]]; for s in path.windows(2) { let (va, vb) = (self.v(s[0].x, s[0].y), self.v(s[1].x, s[1].y)); let mut ts: Vec<f32> = self.prof.iter().map(|p| (p[0] - va) / (vb - va)).filter(|t| t.is_finite() && *t > 0.02 && *t < 0.98).collect(); ts.push(1.0); ts.sort_by(f32::total_cmp); q.extend(ts.iter().map(|t| s[0].lerp(s[1], *t))) }
        wrap(ribbon(&q, w, 0.0, false), Vec3::X, |v| self.side(v.x, v.y, off))
    }
    /// Slim raised colour band along the flank from z0 to z1, its front end cut at 45 degrees. Spans v-heights y0..y1.
    fn flash(&self, z0: f32, z1: f32, y0: f32, y1: f32, clip: f32, lod: u8) -> MeshData {
        let n = [9, 3, 1][lod as usize]; let e = 0.011; let zs = |i: usize, top: bool| { let a = if top { z0 + clip } else { z0 }; if i == 0 { a } else { lerp(z0 + clip, z1, (i - 1) as f32 / n as f32) } };
        let pr = [(y0, 0.0), (y0 + 0.003, e), (y1 - 0.003, e), (y1, 0.0)]; let mut m = sheet(n + 2, 4, |i, j| self.side(zs(i, j > 1), pr[j].0, pr[j].1 - 0.001), |_, _| true);
        if lod < 2 { for (i, d) in [(0, -Vec3::Z), (n + 1, Vec3::Z)] { let q = sheet(2, 2, |a, b| self.side(zs(i, b == 1), pr[b * 3].0, if a == 0 { -0.001 } else { e }), |_, _| true); m.append(&face(q, |_| d)); } }
        let top = self.side((z0 + z1) * 0.5, y1, 0.0).y; fin(face(m, move |p| if (p.z - z0).abs() < clip && p.x < 0.0 { -Vec3::Z } else { vec3(1.0, if p.y > top - 0.003 { 0.4 } else { 0.0 }, if p.z < z0 + clip { -0.2 } else { 0.0 }) }), 30.0)
    }
    /// Flared lip, dark well and inner wall for one arch, down to the sill.
    fn arch(&self, k: &mut K, a: &Arch, inner: f32, flare: f32, lip: S) {
        let a0 = -((a.y - self.sill) / a.r).asin(); let n = [18, 7, 3][k.lod as usize]; let th = lin(a0, PI - a0, n); let r = a.r;
        let ring = |r: f32, t: f32, o: f32| { let (z, y) = (a.z + r * t.cos(), (a.y + r * t.sin()).max(self.sill + 0.002)); self.side(z, y, o) };
        if k.lod < 2 { let pr: &[(f32, f32)] = if k.hi() { &[(-0.012, -1.5), (-0.012, 0.75), (0.02, 1.0), (0.062, 0.0)] } else { &[(-0.012, 0.0), (0.02, 1.0), (0.055, 0.0)] };
            let m = sheet(th.len(), pr.len(), |i, j| ring(r + pr[j].0, th[i], pr[j].1 * flare), |_, _| true); k.put(fin(m, 40.0), lip) }
        if k.lod == 2 { return } let rr = r - 0.012; let m = sheet(th.len(), 2, |i, j| { let q = ring(rr, th[i], -0.02); if j == 0 { q } else { vec3(inner, q.y, q.z) } }, |_, _| true); k.put(fin(face(m, |p| vec3(0.0, a.y - 0.1 - p.y, a.z - p.z)), 40.0), WELL);
        let mut f = MeshData::new(); f.verts.push(Vertex::new(vec3(inner, a.y, a.z), Vec3::X, Vec2::ZERO)); for t in &th { let q = ring(rr, *t, 0.0); f.verts.push(Vertex::new(vec3(inner, q.y, q.z), Vec3::X, Vec2::ZERO)) } for i in 1..th.len() as u32 { f.idx.extend([0, i, i + 1]) } k.put(fin(face(f, |_| Vec3::X), 40.0), WELL);
    }
    /// Bar wrapped round the nose (`front`) or tail; section (outward, up) relative to the skin at height y.
    fn bumper(&self, k: &mut K, front: bool, y: f32, reach: f32, sec: &[Vec2], p: S) {
        if k.lod == 2 { let (a, b) = sec.iter().fold((Vec2::MAX, Vec2::MIN), |q, v| (q.0.min(*v), q.1.max(*v))); let e = if front { self.nose(0.0, y, 0.0).z - 0.02 } else { self.tail(0.0, y, 0.0).z + 0.02 }; k.b(vec3(0.0, y, e), vec3(self.g.w * 1.96, b.y - a.y, 0.12), 0.0, p); return }
        let n = if k.hi() { 4 } else { 1 }; let sec: Vec<Vec2> = if k.hi() { sec.to_vec() } else { let (a, b) = sec.iter().fold((Vec2::MAX, Vec2::MIN), |q, v| (q.0.min(*v), q.1.max(*v))); vec![vec2(a.x, b.y), b, vec2(b.x, a.y), a] }; let mut ss: Vec<f32> = lin(-1.0, 1.0, if k.hi() { 4 } else { 1 }); for i in 1..=n { let q = 1.0 + i as f32 / n as f32; ss.push(q); ss.insert(0, -q) } if k.lod < 2 { ss.push(2.0 + reach); ss.insert(0, -2.0 - reach) }
        let path: Vec<(Vec3, Vec3)> = ss.iter().map(|&s0| { let s = if front { s0 } else { s0.signum() * (5.0 - s0.abs()) }; let q = self.g.at(s); let n = Ring::n(s); (self.p(q.x, q.y, self.v(q.y, y)), vec3(n.x, 0.0, n.y)) }).collect(); k.put(sweep(&path, &sec, 40.0), p)
    }
}

// ---------------------------------------------------------------- glasshouse
/// Window in ring space: s from/to, h from/to, corner radius in metres.
type Win = [f32; 5];
struct Cab { b: Ring, t: Ring, /// buried base height; the shell comes up to about y0 + `lap`
    y0: f32, lap: f32, y1: f32, bulge: f32, crown: (f32, f32) }
impl Cab {
    fn p(&self, s: f32, h: f32, d: f32) -> Vec3 { let q = self.b.at(s).lerp(self.t.at(s), h); let n = Ring::n(s); let w = lerp(self.b.w, self.t.w, h); let (zf, zr) = (lerp(self.b.zf, self.t.zf, h), lerp(self.b.zr, self.t.zr, h)); let o = self.bulge * 4.0 * h * (1.0 - h) - d; let e = (q.x / w).powi(2);
        vec3(q.x + n.x * o, lerp(self.y0, self.y1, h), q.y + n.y * o + self.crown.0 * e * fade(q.y, zf, zf + self.b.r + 0.3) - self.crown.1 * e * fade(q.y, zr, zr - self.b.r - 0.3)) }
    /// Rounded loop inside a window cell: (point on the cell edge, point on the loop) in (s, h).
    fn hole(&self, w: &Win, inset: f32, lod: u8) -> Vec<(Vec2, Vec2)> {
        let (c, e) = (vec2((w[0] + w[1]) * 0.5, (w[2] + w[3]) * 0.5), 0.02); let m = vec2(self.p(c.x + e, c.y, 0.0).distance(self.p(c.x - e, c.y, 0.0)), self.p(c.x, c.y + e, 0.0).distance(self.p(c.x, c.y - e, 0.0))) / (2.0 * e);
        let (nc, nu) = if lod == 0 { (3, 2) } else { (1, 1) }; let cor = [(vec2(w[0], w[2]), vec2(1.0, 1.0)), (vec2(w[1], w[2]), vec2(-1.0, 1.0)), (vec2(w[1], w[3]), vec2(-1.0, -1.0)), (vec2(w[0], w[3]), vec2(1.0, -1.0))]; let r = w[4];
        let arc = |k: usize, i: usize| { let (p, g) = cor[k]; let a = i as f32 / nc as f32 * FRAC_PI_2; let (u, v) = if k % 2 == 0 { (1.0 - a.sin(), 1.0 - a.cos()) } else { (1.0 - a.cos(), 1.0 - a.sin()) }; let rr = (r - inset).max(0.004); let (u, v) = if k % 2 == 0 { (v, u) } else { (v, u) }; p + g * (vec2(u, v) * rr + inset) / m };
        let mut o = vec![]; for k in 0..4 { for i in 0..=nc { o.push((cor[k].0, arc(k, i))) } let nx = (k + 1) % 4; let n = if k % 2 == 0 { nu } else { 1 }; for i in 1..n { let t = i as f32 / n as f32; o.push((cor[k].0.lerp(cor[nx].0, t), arc(k, nc).lerp(arc(nx, 0), t))) } } o
    }
    /// Flank point by world z and y.
    fn side(&self, z: f32, y: f32, off: f32) -> Vec3 { let h = (y - self.y0) / (self.y1 - self.y0); let e = |g: &Ring| (g.zf + g.r, g.zr - g.r); let ((a0, a1), (b0, b1)) = (e(&self.b), e(&self.t)); self.p(2.0 + (z - lerp(a0, b0, h)) / (lerp(a1, b1, h) - lerp(a0, b0, h)), h, -off) }
    fn band(&self, l: &[(Vec2, f32)], l2: &[(Vec2, f32)]) -> MeshData { let n = l.len(); let at = |q: (Vec2, f32)| self.p(q.0.x, q.0.y, q.1); sheet(n + 1, 2, |i, j| at(if j == 0 { l[i % n] } else { l2[i % n] }), |_, _| true) }
    fn away(&self) -> impl Fn(Vec3) -> Vec3 { let z = (self.b.zf + self.b.zr + self.t.zf + self.t.zr) * 0.25; let (a, b) = (z - 0.25, z + 0.25); let y = lerp(self.y0, self.y1, 0.3); move |p: Vec3| p - vec3(0.0, y, p.z.clamp(a, b)) }
    /// Skin at depth d with every window left open. `wins` ordered front -> rear; the first and last straddle the centre line.
    fn skin(&self, wins: &[Win], lod: u8, d: f32) -> MeshData {
        let mut m = MeshData::new(); let pt = |s: f32, h: f32| self.p(s, h, d); let grid2 = |ss: &[f32], hs: &[f32]| sheet(hs.len(), ss.len(), |i, j| pt(ss[j], hs[i]), |_, _| true);
        let base: &[f32] = if lod == 0 { &[0.0, self.lap / (self.y1 - self.y0)] } else { &[0.0] };
        let pillar = |p: f32, a: f32, w: &Win| { let mut ss = vec![p, a]; for c in [1.0, 2.0, 3.0, 4.0] { let nc = [4, 2, 1][lod as usize]; for i in 0..=nc { ss.push(if c == 1.0 || c == 3.0 { c + i as f32 / nc as f32 } else { c }) } } if lod == 0 && self.b.zr - self.b.zf > 3.0 { ss.extend(lin(2.0, 3.0, 5)) } ss.retain(|x| *x >= p - 1e-5 && *x <= a + 1e-5); ss.sort_by(f32::total_cmp); ss.dedup_by(|x, y| (*x - *y).abs() < 1e-3);
            grid2(&ss, &if lod == 2 { vec![0.0, 1.0] } else { base.iter().copied().chain([w[2], w[3], 1.0]).collect::<Vec<_>>() }).mirrored_x() };
        let mut prev: Option<f32> = None;
        for w in wins { let ctr = w[0] < 0.0 || w[1] > 5.0; let n = if lod == 0 { 3 } else { 1 }; let ss = lin(w[0], w[1], n); let mut part = grid2(&ss, &base.iter().copied().chain([w[2]]).collect::<Vec<_>>()).with(grid2(&ss, &[w[3], 1.0])); if lod < 2 { let l: Vec<_> = self.hole(w, 0.0, lod).iter().map(|q| ((q.0, d), (q.1, d))).collect(); let (a, b): (Vec<_>, Vec<_>) = l.into_iter().unzip(); part.append(&self.band(&a, &b)); }
            m.append(&if ctr { part } else { part.mirrored_x() });
            if let Some(p) = prev { m.append(&pillar(p, w[0], w)); }
            prev = Some(w[1]); }
        if let (Some(p), Some(w)) = (prev, wins.last()) { if p < 5.0 { m.append(&pillar(p, 5.0, w)); } }
        face(m, self.away())
    }
    /// Real car glass is slightly domed. Leaning the normals outward from the middle keeps the sun's glint a spot; on a flat pane it fills the whole window.
    fn domed(&self, m: MeshData, w: &Win) -> MeshData {
        let c = self.p((w[0] + w[1]) * 0.5, (w[2] + w[3]) * 0.5, 0.0); let ctr = w[0] < 0.0 || w[1] > 5.0; let far = m.verts.iter().map(|v| { let p = v.p(); vec3(if ctr { p.x } else { p.x.abs() }, p.y, p.z).distance(c) }).fold(0.05, f32::max);
        m.map(|v| { let p = v.p(); let c = vec3(if ctr { c.x } else { c.x.abs() * p.x.signum() }, c.y, c.z); v.set_n(v.n() + (p - c) / far * 0.24) })
    }
    /// Pillars, gaskets, lining and glass.
    fn build(&self, k: &mut K, wins: &[Win], paint: S) {
        let lod = k.lod; k.put(fin(self.skin(wins, lod, 0.0), 30.0), paint); if k.hi() { k.put(fin(flip(self.skin(wins, 1, 0.03)), 30.0), LINING) }
        for w in wins { let ctr = w[0] < 0.0 || w[1] > 5.0; let dup = |m: MeshData| if ctr { m } else { m.mirrored_x() };
            if lod == 2 { let m = sheet(2, 2, |i, j| self.p(w[j], w[2 + i], 0.0), |_, _| true); k.put(fin(face(dup(m), self.away()), 30.0), PANE); continue }
            let pane = |ins: f32, d: f32| { let l = self.hole(w, ins, lod); let mut f = MeshData::new(); f.verts.push(Vertex::new(self.p((w[0] + w[1]) * 0.5, (w[2] + w[3]) * 0.5, d), Vec3::Y, Vec2::ZERO)); for q in &l { f.verts.push(Vertex::new(self.p(q.1.x, q.1.y, d), Vec3::Y, Vec2::ZERO)) } let n = l.len() as u32; for i in 0..n { f.idx.extend([0, 1 + i, 1 + (i + 1) % n]) } fin(face(dup(f), self.away()), 60.0) };
            if lod == 1 { k.put(pane(0.0, 0.0), PANE); continue }
            let lp = |ins: f32, d: f32| self.hole(w, ins, 0).iter().map(|q| (q.1, d)).collect::<Vec<_>>(); let (a, b, c) = (lp(-0.004, -0.001), lp(0.008, -0.008), lp(0.022, 0.016)); let (cs, ch) = ((w[0] + w[1]) * 0.5, (w[2] + w[3]) * 0.5); let nr = self.p(cs, ch, -0.1) - self.p(cs, ch, 0.0); k.put(fin(face(dup(self.band(&a, &b)).with(dup(self.band(&b, &c))), |p| if ctr { nr } else { vec3(nr.x * p.x.signum(), nr.y, nr.z) }), 50.0), SEAM); k.put(self.domed(pane(0.02, 0.013), w), GLASS); }
    }
    /// Crowned roof panel with a drip edge, plus headliner. Returns nothing; top centre is y1 + 0.075 + crown.
    fn roof(&self, k: &mut K, crown: f32, p: S) {
        let pr: &[(f32, f32)] = match k.lod { 0 => &[(0.01, -0.014), (-0.024, -0.010), (-0.022, 0.012), (0.018, 0.046), (0.08, 0.07)], 1 => &[(-0.01, -0.012), (-0.02, 0.012), (0.06, 0.068)], _ => &[(-0.02, -0.01), (0.05, 0.065)] };
        let nc = [4, 2, 1][k.lod as usize]; let ts: Vec<f32> = match k.lod { 0 => vec![0.0, 0.5, 1.0], 1 => vec![0.0, 0.6, 1.0], _ => vec![0.0, 1.0] }; let ns = [3, 1, 1][k.lod as usize];
        let mut ss: Vec<f32> = ts.clone(); ss.extend((1..=nc).map(|i| 1.0 + i as f32 / nc as f32)); ss.extend((1..=ns).map(|i| 2.0 + i as f32 / ns as f32)); ss.extend((1..=nc).map(|i| 3.0 + i as f32 / nc as f32)); ss.extend(ts.iter().rev().skip(1).map(|t| 5.0 - t));
        let at = |s: f32, i: usize| self.p(s, 1.0, pr[i].0) + Vec3::Y * pr[i].1; let mut m = sheet(pr.len(), ss.len(), |i, j| at(ss[j], i), |_, _| true).mirrored_x();
        let rows = &ss[ts.len() - 1..=ss.len() - ts.len()]; let all: Vec<f32> = ts.iter().rev().map(|t| -t).chain(ts.iter().skip(1).copied()).collect(); let last = pr.len() - 1; let (z0, z1) = (at(0.0, last).z, at(5.0, last).z);
        let deck = |i: usize, t: f32, e: f32| { let n = rows.len() - 1; let q = at(rows[i], last); let q = if i == 0 { at(t.abs(), last) } else if i == n { at(5.0 - t.abs(), last) } else { q }; let x = if i == 0 || i == n { q.x * t.signum() } else { q.x * t }; let kz = if i == 0 || i == n { 1.0 } else { ((q.z - z0) / (z1 - z0) * 2.0 - 1.0).powi(2) }; vec3(x, q.y + crown * (1.0 - t * t) * (1.0 - kz) + e, q.z) };
        m.append(&sheet(rows.len(), all.len(), |i, j| deck(i, all[j], 0.0), |_, _| true)); k.put(fin(m, 32.0), p);
        if k.hi() { let g = self.t; let g = Ring { w: g.w - 0.02, zf: g.zf + 0.05, zr: g.zr - 0.05, r: g.r }; let zs = [g.zf, g.zf + g.r * 0.3, g.zf + g.r, g.zr - g.r, g.zr - g.r * 0.3, g.zr]; let m = sheet(6, 2, |i, j| vec3((j as f32 * 2.0 - 1.0) * g.half(zs[i]), self.y1 - 0.004, zs[i]), |_, _| true); k.put(fin(flip(m), 30.0), s(Mat::Fabric, 0xB9AF9C)) }
    }
}

// ---------------------------------------------------------------- shared parts
/// Road wheel; origin at the axle end, outer face toward +X. Tyre squats slightly so it meets the ground flat.
fn wheel(k: &mut K, c: Vec3, r: f32, w: f32, rim: S, band: Option<S>, lugs: bool) {
    let c = vec3(c.x, c.y - 0.006, c.z); let big = r > 0.6; let lay = |m: MeshData| m.rz(-FRAC_PI_2).at(c).map(|v| if v.pos[1] < 0.0 { v.pos[1] = 0.0 }); let la = |p: &[(f32, f32)], n: u32| lathe(&p.iter().map(|q| vec2(q.0 * r, q.1 * w)).collect::<Vec<_>>(), n);
    match k.lod {
        0 => { let tread: &[(f32, f32)] = if lugs { &[(0.6, -0.42), (0.95, -0.46), (1.0, -0.10), (0.94, -0.05), (0.94, 0.05), (1.0, 0.10), (1.0, 0.36), (0.93, 0.46), (0.83, 0.5)] } else if big { &[(0.6, -0.40), (0.86, -0.50), (0.945, -0.44), (0.955, 0.0), (0.945, 0.44), (0.86, 0.50), (0.83, 0.5)] } else { &[(0.6, -0.40), (0.93, -0.47), (1.0, -0.32), (1.0, 0.32), (0.935, 0.46), (0.83, 0.5)] }; let st = 22; let back = big || w < 0.23 && lugs; k.put(lay(la(tread, st)), TYRE);
            k.put(lay(la(&[(0.83, 0.5), (0.72, 0.485)], st)), band.unwrap_or(TYRE)); k.put(lay(la(&[(0.72, 0.485), (0.61, 0.38)], st)), TYRE);
            if back { k.put(lay(la(&[(0.0, -0.22), (0.62, -0.38)], 14)), IRON) }
            let hub: &[(f32, f32)] = if big { &[(0.64, 0.38), (0.625, 0.46), (0.575, 0.43), (0.55, 0.10), (0.30, 0.02), (0.24, 0.12), (0.10, 0.14)] } else { &[(0.64, 0.38), (0.625, 0.47), (0.565, 0.44), (0.54, 0.28), (0.34, 0.25), (0.2, 0.34)] }; k.put(lay(la(hub, 17)), rim); let cap: &[(f32, f32)] = if big { &[(0.13, 0.10), (0.115, 0.30), (0.0, 0.32)] } else { &[(0.225, 0.3), (0.205, 0.39), (0.0, 0.445)] }; k.put(lay(la(cap, 10)), if big { IRON } else { CHROME });
            for i in 0..8 { let a = i as f32 / 8.0 * TAU; let m = sheet(2, 3, |u, v| { let q = (v as f32 - 1.0) * 0.17; let r = r * if u == 0 { 0.49 } else { 0.40 } + if v == 1 { if u == 0 { 0.008 } else { -0.008 } } else { 0.0 }; vec3(r * (a + q).cos(), if big { 0.085 } else { 0.272 } * w, r * (a + q).sin()) }, |_, _| true); k.put(lay(fin(face(m, |_| Vec3::Y), 30.0)), SEAM) } }
        1 => { k.put(lay(la(&[(0.7, -0.46), (1.0, -0.34), (1.0, 0.34), (0.83, 0.5)], if big { 16 } else { 13 })), TYRE); if let Some(b) = band { k.put(lay(la(&[(0.83, 0.5), (0.72, 0.48)], 13)), b); k.put(lay(la(&[(0.72, 0.48), (0.62, 0.40)], 13)), TYRE) } else { let n = if big { 16 } else { 13 }; k.put(lay(la(&[(0.83, 0.5), (0.62, 0.40)], n)), TYRE) } if lugs || big { k.put(lay(la(&[(0.0, -0.30), (0.72, -0.44)], 8)), IRON) } k.put(lay(la(&[(0.62, 0.40), (0.24, 0.26), (0.0, 0.42)], if big { 16 } else { 13 })), rim) }
        _ => { let n = if big { 8 } else if lugs { 6 } else { 7 }; let tyre: &[(f32, f32)] = if lugs || big { &[(0.0, -0.36), (1.0, -0.4), (1.0, 0.4), (0.64, 0.45)] } else { &[(1.0, -0.4), (1.0, 0.4), (0.64, 0.45)] }; k.put(lay(la(tyre, n)), TYRE); k.put(lay(la(&[(0.64, 0.45), (0.0, 0.36)], n)), rim) }
    }
}
/// Number plate, one clipped corner. Faces -Z; `back` turns it round.
fn plate(k: &mut K, c: Vec3, txt: &str, back: bool) { if k.lod > 1 { return } k.at(t(c.x, c.y, c.z) * ry(if back { PI } else { 0.0 }), |k| { k.board(Vec3::ZERO, 0.46, 0.15, 0.014, CREAM, if k.hi() { Some(INK) } else { None }); if k.hi() { let m = lettering(txt, 0.085, 0.003, 1.35, false).ry(PI).at(vec3(0.0, 0.0, -0.0075)); k.put(m, INK) } }) }
/// The island's lamp bar: one long dark housing with a clipped corner, square lenses let into its ends, slots between. Faces -Z, `back` turns it round.
fn light_bar(k: &mut K, c: Vec3, w: f32, h: f32, back: bool) {
    k.at(t(c.x, c.y, c.z) * ry(if back { PI } else { 0.0 }), |k| { let (a, lw) = (if back { TAIL } else { LENS }, w * 0.155); let x = w * 0.5 - lw * 0.5 - 0.055;
        if k.lod == 2 { k.b(vec3(0.0, 0.0, 0.10), vec3(w, h, 0.26), 0.0, INK); for sx in [-1.0, 1.0] { k.b(vec3(sx * x, 0.0, -0.032), vec3(lw, h * 0.6, 0.02), 0.0, a) } return }
        k.ex(&clipped(w, h, h * 0.42), 0.27, 0.014, t(0.0, 0.0, 0.105), INK);
        for sx in [-1.0, 1.0f32] { let l = if sx < 0.0 { h * 0.52 } else { h * 0.6 }; k.b(vec3(sx * x, if sx < 0.0 { -h * 0.03 } else { 0.0 }, -0.032), vec3(lw, l, 0.022), 0.008, a); k.b(vec3(sx * (x - lw * 0.5 - 0.05), 0.0, -0.031), vec3(0.05, h * 0.52, 0.018), 0.005, INDIC) }
        if k.hi() && !back { let u = x - lw * 0.5 - 0.12; for i in 0..3 { k.b(vec3(0.0, (i as f32 - 1.0) * h * 0.23, -0.033), vec3(u * 2.0, h * 0.09, 0.012), 0.0, DARK.k(1.5)) } } })
}
/// Mud thrown up by the wheels: drops stretched along their flight, many and large at the arch, few and small further back and higher up.
/// No edge anywhere; the soft darkening towards the ground comes from [`dusty`]. z0..z1 is the flank they may land on, y1 the highest drop, `off` the distance from the skin.
fn splash(k: &mut K, b: &Body, z0: f32, z1: f32, y1: f32, off: f32, seed: i32) {
    if k.lod > 1 { return } let (back, front) = if k.hi() { (42, 8) } else { (12, 2) };
    for sg in [1.0, -1.0f32] { let mut o = MeshData::new(); for (ai, a) in b.arches.iter().enumerate() { for i in 0..back + front { let r = |s: u32| hash2(i + ai as i32 * 97, seed + if sg > 0.0 { 0 } else { 40 }, s);
        let rear = i < back; let far = r(21).powf(2.4) * if rear { 0.78 } else { 0.16 }; let up = r(22).powf(1.7); let z = a.z + if rear { a.r + 0.07 + far } else { -a.r - 0.07 - far }; let y = b.sill + 0.05 + (y1 - b.sill) * up * (1.0 - 0.45 * far);
        let w = (0.015 * (1.0 - 0.7 * far) * (1.0 - 0.55 * up) * (0.4 + 0.8 * r(23) * r(23))).max(0.0036); let l = w * (1.05 + 0.8 * r(24)); if z - l < z0 || z + l > z1 || y - l < b.low(z).max(b.sill) + 0.012 || y + l > b.topy(z) - 0.06 { continue }
        let d = vec2(z - a.z, y - a.y + 0.25 + 0.2 * r(25)).normalize(); let n = vec2(-d.y, d.x); let c = vec2(z, y); let at = |q: Vec2| { let p = b.side(q.x, q.y, off); vec3(p.x * sg, p.y, p.z) }; let h = l * 0.45;
        if w < 0.0095 { let q = [c - d * l, c + n * w, c - n * w, c + d * l]; o.append(&sheet(2, 2, |u, v| at(q[u * 2 + v]), |_, _| true)); } else { let q = [c - d * l + n * w * 0.35, c - d * l - n * w * 0.35, c - d * h + n * w * 0.9, c - d * h - n * w * 0.9, c + d * h + n * w, c + d * h - n * w * 0.9, c + d * l + n * w * 0.4, c + d * l - n * w * 0.4]; o.append(&sheet(4, 2, |u, v| at(q[u * 2 + v]), |_, _| true)); } } } if !o.idx.is_empty() { k.put(fin(face(o, |_| Vec3::X * sg), 40.0), MUD) } }
}
/// Pressed crease along the flank at height y, in the pieces between arches and door gaps. The piece on the faded panel (side, z range) takes its colour.
fn crease(k: &mut K, b: &Body, y: f32, parts: &[(f32, f32)], other: Option<(f32, f32, f32)>) {
    if k.lod > 1 { return } for sg in [1.0, -1.0f32] { for &(a, e) in parts { if e - a < 0.45 { continue } let c = (e - a) * 0.28; let zs = [a, a + c, e - c, e]; let pr = [(-0.042f32, 0.0f32), (0.0, 0.0105), (0.020, 0.0)];
        let m = sheet(3, 4, |i, j| { let (dy, o) = pr[i]; let tip = j == 0 || j == 3; let q = b.side(zs[j], y + dy * if tip { 0.06 } else { 1.0 }, if j == 0 || j == 3 { 0.0 } else { o } + 0.0028); vec3(q.x * sg, q.y, q.z) }, |_, _| true);
        let p = match other { Some((s, z0, z1)) if s == sg && a > z0 - 0.05 && e < z1 + 0.05 => FADED, _ => PAINT }; k.put(fin(face(m, |_| Vec3::X * sg), 12.0), p) } }
}
/// How much road dirt lies on a point, 0 to 1: full at the ground, reaching up to about 1.1 m in tongues. The rule of the vehicles one can drive (pal_vehicle
/// models/kit.rs), but softer: these flanks have few rows of points, and a strong edge would look like two-tone paint.
fn road_dirt(p: Vec3) -> f32 {
    let tongue = 0.20 * noise3(p * vec3(1.6, 0.5, 2.6), 13) + 0.09 * noise3(p * 6.5, 14);
    (1.0 - smoothstep(0.24, 1.08, p.y + tongue)) * (0.85 + 0.3 * noise3(p * 3.1, 15))
}
/// Road dirt on everything already drawn. Costs no triangles. Tinted paint can only be darkened, the rest leans toward dry earth.
fn dusty(k: &mut K) {
    const EARTH: [f32; 3] = [150.0, 124.0, 92.0];
    // sun-bleached tops: tinted paint cannot go lighter than its tint, so the flanks step back instead
    for v in &mut k.m.verts { if v.flags & 1 != 0 && v.mat == Mat::MetalPainted as u8 { let f = lerp(0.86, 1.0, smoothstep(0.45, 0.95, v.n().y)); for c in &mut v.col[..3] { *c = (*c as f32 * f) as u8 } } }
    for v in &mut k.m.verts { if v.mat == Mat::Glass as u8 || v.mat == Mat::Emissive as u8 { continue } let g = road_dirt(v.p()).clamp(0.0, 1.0); if g <= 0.0 { continue }
        let on_tyre = if v.mat == Mat::Rubber as u8 { 0.5 } else { 1.0 };
        for (j, less) in [1.0, 0.92, 0.72].into_iter().enumerate() { let c = v.col[j] as f32; v.col[j] = if v.flags & 1 != 0 { c * (1.0 - 0.40 * g) * lerp(1.0, less, g) } else { lerp(c, EARTH[j], 0.62 * g * on_tyre) }.clamp(0.0, 255.0) as u8 } }
}
/// One flank panel in the faded tone; `sg` picks the side.
fn faded(k: &mut K, b: &Body, sg: f32, z: (f32, f32), y: (f32, f32)) {
    if k.lod > 1 { return } let ys = lin(y.0, y.1, if k.hi() { 5 } else { 2 }); let m = sheet(ys.len(), 3, |i, j| { let q = b.side(lerp(z.0, z.1, j as f32 * 0.5), ys[i], 0.0022); vec3(q.x * sg, q.y, q.z) }, |_, _| true); k.put(fin(face(m, |_| Vec3::X * sg), 30.0), FADED)
}
/// Paint scraped off a bumper: small bare patches, (x, height above its middle, width). `d` is how far the bumper's face stands off the skin at height `y`.
fn scuffs(k: &mut K, b: &Body, front: bool, y: f32, d: f32, at: &[(f32, f32, f32)]) {
    if !k.hi() { return } for (i, (x, dy, w)) in at.iter().enumerate() { let p = if front { b.nose(*x, y, d) } else { b.tail(*x, y, d) }; let c = [s(Mat::MetalPainted, 0x8D7F74), RUST, STEEL][i % 3]; k.br(p + vec3(0.0, *dy, if front { 0.003 } else { -0.003 }), vec3(*w, 0.022 + 0.012 * (i % 2) as f32, 0.01), 0.0, Quat::from_rotation_z(0.12 - 0.09 * i as f32), c) }
}
/// Flat dark floor pan, narrow between the wheels; at LOD2 one core box that also fills the arches.
fn underpan(k: &mut K, y: f32, w: f32, l: f32, mid: f32) { if k.lod == 2 { k.b(vec3(0.0, y + 0.2, 0.0), vec3(w + 0.2, 0.42, l), 0.0, WELL); return } k.b(vec3(0.0, y, 0.0), vec3(w, 0.07, l), 0.0, WELL); k.b(vec3(0.0, y + 0.005, 0.0), vec3(1.62, 0.05, mid), 0.0, WELL) }
/// Inward-facing open-topped box: cabin liner.
fn tub(k: &mut K, a: Vec3, b: Vec3, p: S) { let mut m = flip(cbox(b - a, 0.0, false)); let v = m.verts.clone(); let keep: Vec<u32> = m.idx.chunks(3).filter(|c| v[c[0] as usize].nrm[1] > -100).flatten().copied().collect(); m.idx = keep; k.put(m.at((a + b) * 0.5), p) }
/// Bench seat with squab, two cushions' worth of shape and a rolled top. Faces -Z.
fn bench(k: &mut K, c: Vec3, w: f32, h: f32, p: S) { k.b(c + vec3(0.0, 0.09, -0.02), vec3(w, 0.17, 0.5), 0.0, p); k.br(c + vec3(0.0, 0.16 + h * 0.5, 0.26), vec3(w, h, 0.15), 0.05, Quat::from_rotation_x(0.2), p) }
fn steering(k: &mut K, c: Vec3, r: f32, tilt: f32) { k.at(t(c.x, c.y, c.z) * rx(tilt), |k| { k.put(tube(&lin(0.0, TAU, 11).iter().map(|a| vec3(a.cos() * r, 0.0, a.sin() * r)).collect::<Vec<_>>(), &[0.013], 4), SEAM); k.c(vec3(0.0, -0.02, 0.0), 0.035, 0.03, 0.03, 6, 0.0, CHROME); k.b(Vec3::ZERO, vec3(r * 1.9, 0.012, 0.03), 0.0, SEAM); k.rod(vec3(0.0, -0.3, 0.0), Vec3::ZERO, 0.018, 4, DARK) }) }
fn mirror(k: &mut K, c: Vec3) { k.rod(c, c + vec3(0.09, 0.07, -0.02), 0.011, 6, CHROME); k.b(c + vec3(0.13, 0.10, -0.02), vec3(0.15, 0.10, 0.05), 0.018, CHROME); k.b(c + vec3(0.13, 0.10, 0.007), vec3(0.12, 0.075, 0.004), 0.0, s(Mat::MetalBare, 0xA9C4CE)) }
fn wipers(k: &mut K, c: &Cab, l: f32) { for x in [-0.12, 0.42] { let a = c.p(x, 0.09, -0.02); let e = c.p(x - l, 0.42, -0.022); k.rod(a, a.lerp(e, 0.55), 0.007, 5, SEAM); k.beam(a.lerp(e, 0.30), e, 0.012, 0.016, 0.0, SEAM); k.b(a, vec3(0.04, 0.03, 0.04), 0.0, SEAM) } }
/// D-shaped bumper section.
fn bar(d: f32, h: f32) -> Vec<Vec2> { vec![vec2(-0.02, h * 0.42), vec2(d * 0.6, h * 0.5), vec2(d, h * 0.28), vec2(d, -h * 0.28), vec2(d * 0.6, -h * 0.5), vec2(-0.02, -h * 0.42)] }

// ---------------------------------------------------------------- survey runabout: upright tail, raised lookout roof, spare wheel and crate on the boot
const SEDAN: Body = Body { g: Ring { w: 0.89, zf: -2.12, zr: 2.12, r: 0.22 }, sill: 0.25,
    top: &[(-2.12, 0.86), (-1.9, 0.885), (-0.8, 0.945), (1.2, 0.955), (1.9, 0.935), (2.12, 0.915)],
    prof: &[[0.0, 0.085, 0.10, 0.10], [0.08, 0.042, 0.05, 0.05], [0.40, 0.018, 0.012, 0.015], [0.70, 0.0, 0.0, 0.0], [0.91, 0.058, 0.035, 0.035], [0.97, 0.085, 0.06, 0.06], [1.0, 0.13, 0.10, 0.10]],
    bow: 0.04, crown: (0.07, 0.05), arches: &[Arch { z: -1.33, y: 0.33, r: 0.41 }, Arch { z: 1.30, y: 0.33, r: 0.41 }],
    deck: &[(0.0, 0.055), (0.34, 0.05), (0.72, 0.016), (0.77, 0.003), (0.86, 0.018), (1.0, 0.0)] };
const SEDAN_CAB: Cab = Cab { b: Ring { w: 0.755, zf: -0.82, zr: 1.34, r: 0.16 }, t: Ring { w: 0.65, zf: -0.40, zr: 1.25, r: 0.11 }, y0: 0.915, lap: 0.075, y1: 1.45, bulge: 0.010, crown: (0.06, 0.04) };
/// Several small cars and pick-ups that differ in their number plates and in what they carry; pal_world out.rs picks one by place.
fn sedan(k: &mut K) { small_car(k, "K 114", true) }
fn sedan_b(k: &mut K) { small_car(k, "T 308", false) }
fn sedan_c(k: &mut K) { small_car(k, "R 52", true) }
fn sedan_d(k: &mut K) { small_car(k, "H 771", false) }
fn sedan_e(k: &mut K) { small_car(k, "S 246", false) }
fn small_car(k: &mut K, number: &str, loaded: bool) {
    let (b, c) = (&SEDAN, &SEDAN_CAB); let lod = k.lod;
    k.put(b.shell(lod, &[], Some((-0.735, 1.27))), PAINT);
    c.build(k, &[[-1.0, 1.0, 0.15, 0.92, 0.07], [2.02, 2.475, 0.18, 0.91, 0.05], [2.545, 2.86, 0.18, 0.91, 0.05], [4.08, 5.92, 0.26, 0.86, 0.05]], PAINT);
    c.roof(k, 0.03, PAINT); lookout(k);
    k.mir(|k| { for a in b.arches { b.arch(k, a, 0.52, 0.03, INK); wheel(k, vec3(0.745, 0.335, a.z), 0.335, 0.215, CREAM, None, false) } });
    underpan(k, 0.27, 1.08, 4.0, 1.75);
    // steel bumpers faced with a bolted timber plank
    for f in [true, false] { b.bumper(k, f, 0.42, 0.02, &bar(0.06, 0.13), DARK); if lod < 2 { let p = if f { b.nose(0.0, 0.42, 0.075) } else { b.tail(0.0, 0.42, 0.075) }; k.b(p, vec3(1.22, 0.095, 0.05), 0.012, TIMBER); if k.hi() { for x in [-0.52, 0.52] { k.bolt(p + vec3(x, 0.0, if f { -0.026 } else { 0.026 }), if f { -Vec3::Z } else { Vec3::Z }, 0.02, STEEL) } } } }
    let p = b.nose(0.0, 0.69, 0.0); light_bar(k, p, 1.34, 0.19, false); let q = b.tail(0.0, 0.73, 0.0); light_bar(k, q, 1.30, 0.17, true);
    plate(k, b.nose(0.0, 0.42, 0.108), number, false); plate(k, b.tail(0.0, 0.565, 0.018), number, true);
    if lod < 2 { k.mir(|k| k.put(b.flash(-0.86, 0.84, 0.31, 0.45, 0.10, k.lod), INK)) }
    if loaded { boot_load(k) } faded(k, b, -1.0, (-0.72, 0.21), (0.35, 0.915)); crease(k, b, 0.635, &[(-0.85, -0.745), (-0.715, 0.205), (0.235, 0.815)], Some((-1.0, -0.72, 0.21))); splash(k, b, -2.0, 2.0, 0.78, 0.0125, 3); scuffs(k, b, true, 0.42, 0.061, &[(-0.7, 0.02, 0.09), (0.66, -0.02, 0.07)]); scuffs(k, b, false, 0.42, 0.061, &[(0.69, 0.02, 0.1)]);
    if k.hi() { sedan_detail(k, b, c) } dusty(k);
    // colliders: hull, bonnet and boot tops, glasshouse with raked screens
    k.sb(vec3(0.0, 0.50, 0.0), vec3(1.74, 0.82, 4.30)); k.sramp(vec3(0.0, 0.915, -2.05), vec3(0.0, 1.0, -0.74), 1.5, 0.2); k.sramp(vec3(0.0, 1.0, 1.28), vec3(0.0, 0.965, 2.08), 1.5, 0.2);
    k.sb(vec3(0.0, 1.22, 0.34), vec3(1.36, 0.66, 1.42)); k.sramp(vec3(0.0, 0.96, -0.80), vec3(0.0, 1.52, -0.38), 1.34, 0.3); k.sramp(vec3(0.0, 1.52, 1.03), vec3(0.0, 0.96, 1.33), 1.34, 0.3);
}
/// Raised roof over the rear seats with a slot window facing forward and a ranging pole strapped to its side.
fn lookout(k: &mut K) {
    let side = [vec2(-1.17, 1.49), vec2(-1.10, 1.635), vec2(-0.40, 1.635), vec2(-0.20, 1.50)]; k.ex(&side, 0.98, 0.02, ry(FRAC_PI_2), PAINT); if k.lod == 2 { return }
    let (a, b) = (vec3(0.0, 1.507, 0.204), vec3(0.0, 1.622, 0.38)); let (m, d) = ((a + b) * 0.5, (b - a).normalize()); k.br(m + vec3(0.0, 0.007, -0.005), vec3(0.8, 0.012, 0.13), 0.0, Quat::from_rotation_arc(Vec3::Z, d), SEAM); k.br(m + vec3(0.0, 0.012, -0.008), vec3(0.74, 0.012, 0.095), 0.0, Quat::from_rotation_arc(Vec3::Z, d), s(Mat::MetalBare, 0x9FC0CC));
    k.bands(vec3(0.545, 1.575, -0.22), vec3(0.545, 1.575, 1.22), 0.026, 8); if k.hi() { for z in [0.5, 0.98] { k.b(vec3(0.53, 1.565, z), vec3(0.1, 0.085, 0.035), 0.0, SEAM) } }
}
/// Low rack on the boot lid: spare wheel lying flat, a strapped salvage crate beside it.
fn boot_load(k: &mut K) {
    if k.lod < 2 { for z in [1.52, 1.92] { k.b(vec3(0.0, 1.012, z), vec3(1.26, 0.03, 0.05), 0.0, DARK) } }
    let c = vec3(-0.31, 1.026, 1.72); k.lathe(c, &[(0.0, 0.0), (0.27, 0.0), (0.305, 0.045), (0.305, 0.12), (0.27, 0.165), (0.19, 0.16)], 16, TYRE); k.lathe(c, &[(0.195, 0.158), (0.15, 0.09), (0.07, 0.09), (0.05, 0.12), (0.0, 0.125)], 14, CREAM);
    let c = vec3(0.34, 1.026, 1.72); k.b(c + Vec3::Y * 0.125, vec3(0.5, 0.25, 0.46), 0.012, TIMBER); if k.lod == 2 { return } k.b(c + Vec3::Y * 0.262, vec3(0.53, 0.03, 0.49), 0.008, TIMBER_D); for x in [-0.14, 0.14] { k.b(c + vec3(x, 0.142, 0.0), vec3(0.035, 0.282, 0.505), 0.0, SEAM) }
    if k.hi() { for (x, z) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0f32)] { k.b(c + vec3(x * 0.243, 0.12, z * 0.223), vec3(0.04, 0.22, 0.04), 0.0, DARK) } }
}
fn sedan_detail(k: &mut K, b: &Body, c: &Cab) {
    let deckline = |k: &mut K, pts: &[Vec2]| k.put(wrap(ribbon(pts, 0.014, 0.0, false), Vec3::Y, |v| b.deckp(v.x, v.y, 0.003)), SEAM);
    k.mir(|k| {
        let l = |k: &mut K, p: &[Vec2]| k.put(b.trace(p, 0.014, 0.004), SEAM);
        l(k, &[vec2(-0.72, 0.925), vec2(-0.74, 0.42), vec2(-0.66, 0.34), vec2(0.22, 0.34), vec2(0.22, 0.925)]);
        l(k, &[vec2(0.22, 0.34), vec2(0.80, 0.34), vec2(0.845, 0.46), vec2(0.93, 0.66), vec2(1.03, 0.79), vec2(1.05, 0.925)]);
        for z in [0.11, 0.87] { let p = b.side(z, 0.72, 0.0); k.b(p + vec3(0.002, 0.0, 0.0), vec3(0.01, 0.045, 0.17), 0.0, SEAM); k.b(p + vec3(0.02, 0.004, 0.0), vec3(0.03, 0.026, 0.15), 0.009, CHROME) }
        mirror(k, b.side(-0.62, 0.92, -0.05));
    });
    // fuel flap with the clipped corner, right flank only
    k.put(b.trace(&[vec2(1.45, 0.845), vec2(1.62, 0.845), vec2(1.62, 0.905), vec2(1.49, 0.905), vec2(1.45, 0.875), vec2(1.45, 0.845)], 0.009, 0.004), SEAM);
    for sg in [-1.0, 1.0] { deckline(k, &[vec2(sg * 0.78, -2.02), vec2(sg * 0.765, -1.7), vec2(sg * 0.765, -1.2), vec2(sg * 0.765, -0.86)]); deckline(k, &[vec2(sg * 0.765, 1.42), vec2(sg * 0.765, 1.75), vec2(sg * 0.79, 2.04)]) }
    for (w, z) in [(0.78, -2.02), (0.79, 2.04), (0.765, 1.42)] { deckline(k, &lin(-w, w, 8).iter().map(|x| vec2(*x, z)).collect::<Vec<_>>()) }
    // off-centre air box and cowl louvres
    let p = b.deckp(0.36, -1.45, 0.0); k.ex(&clipped(0.30, 0.10, 0.04), 0.46, 0.012, t(p.x, p.y + 0.03, p.z), PAINT); k.ex(&clipped(0.24, 0.055, 0.025), 0.012, 0.0, t(p.x, p.y + 0.036, p.z - 0.232), SEAM);
    for i in 0..5 { for sg in [-1.0, 1.0] { let p = b.deckp(sg * (0.16 + i as f32 * 0.085), -0.99, 0.0); k.b(p, vec3(0.022, 0.01, 0.12), 0.0, SEAM) } }
    wipers(k, c, 0.42);
    // cabin
    tub(k, vec3(-0.70, 0.31, -0.74), vec3(0.70, 0.93, 0.90), TRIM); k.b(vec3(0.0, 0.985, 1.05), vec3(1.26, 0.06, 0.42), 0.0, TRIM); k.b(vec3(0.0, 0.90, -0.595), vec3(1.30, 0.22, 0.23), 0.03, s(Mat::Plastic, 0x55413F)); k.b(vec3(0.0, 0.93, -0.478), vec3(1.1, 0.06, 0.02), 0.0, CREAM);
    bench(k, vec3(0.0, 0.42, -0.04), 1.26, 0.48, SEAT); bench(k, vec3(0.0, 0.42, 0.64), 1.26, 0.46, SEAT); steering(k, vec3(-0.36, 1.0, -0.38), 0.17, 0.95);
    k.rod(vec3(-0.45, 0.24, 1.7), vec3(-0.45, 0.24, 2.16), 0.032, 10, GALV);
    // whip aerial in ranging colours
    let p = b.deckp(0.86, -0.98, 0.0); k.c(p - Vec3::Y * 0.005, 0.022, 0.012, 0.03, 8, 0.0, CHROME); k.rod(p, p + vec3(0.0, 0.42, 0.10), 0.005, 5, CHROME); k.bands(p + vec3(0.0, 0.42, 0.10), p + vec3(0.0, 0.67, 0.16), 0.007, 5);
}
// ---------------------------------------------------------------- pickup (Lantern Motors)
const PICK: Body = Body { g: Ring { w: 0.93, zf: -2.40, zr: 0.50, r: 0.17 }, sill: 0.36,
    top: &[(-2.40, 1.03), (-2.18, 1.06), (-0.9, 1.115), (0.5, 1.12)],
    prof: &[[0.0, 0.07, 0.09, 0.0], [0.08, 0.035, 0.04, 0.0], [0.42, 0.015, 0.008, 0.0], [0.70, 0.0, 0.0, 0.0], [0.91, 0.052, 0.02, 0.0], [0.97, 0.075, 0.045, 0.0], [1.0, 0.12, 0.09, 0.02]],
    bow: 0.02, crown: (0.05, 0.0), arches: &[Arch { z: -1.55, y: 0.39, r: 0.47 }],
    deck: &[(0.0, 0.085), (0.42, 0.075), (0.66, 0.02), (0.72, 0.004), (0.86, 0.018), (1.0, 0.0)] };
const BED: Body = Body { g: Ring { w: 0.93, zf: 0.55, zr: 2.42, r: 0.06 }, sill: 0.42, top: &[(0.55, 1.17), (2.42, 1.17)],
    prof: &[[0.0, 0.05, 0.03, 0.03], [0.07, 0.025, 0.0, 0.0], [0.36, 0.012, 0.0, 0.0], [0.70, 0.0, 0.0, 0.0], [1.0, 0.045, 0.0, 0.0]],
    bow: 0.0, crown: (0.0, 0.0), arches: &[Arch { z: 1.50, y: 0.39, r: 0.47 }], deck: &[(0.0, 0.0), (1.0, 0.0)] };
const PICK_CAB: Cab = Cab { b: Ring { w: 0.80, zf: -0.93, zr: 0.46, r: 0.14 }, t: Ring { w: 0.69, zf: -0.60, zr: 0.37, r: 0.12 }, y0: 1.08, lap: 0.075, y1: 1.74, bulge: 0.014, crown: (0.055, 0.02) };
fn pickup(k: &mut K) { pickup_truck(k, "L 27") }
fn pickup_b(k: &mut K) { pickup_truck(k, "M 640") }
fn pickup_c(k: &mut K) { pickup_truck(k, "P 93") }
fn pickup_truck(k: &mut K, number: &str) {
    let (b, d, c) = (&PICK, &BED, &PICK_CAB); let lod = k.lod;
    k.put(b.shell(lod, &[], Some((-0.84, 0.40))), PAINT); k.put(d.shell(lod, &[], None), PAINT);
    c.build(k, &[[-1.0, 1.0, 0.13, 0.91, 0.07], [2.05, 2.93, 0.15, 0.90, 0.06], [4.1, 5.9, 0.2, 0.86, 0.06]], PAINT); c.roof(k, 0.03, PAINT);
    k.mir(|k| { b.arch(k, &b.arches[0], 0.52, 0.03, INK); d.arch(k, &d.arches[0], 0.62, 0.03, INK); for z in [-1.55, 1.50] { wheel(k, vec3(0.775, 0.39, z), 0.39, 0.25, CREAM, None, true) } });
    // chassis rails, running boards
    underpan(k, 0.39, 1.10, 4.5, 1.9); if lod < 2 { k.mir(|k| k.b(vec3(0.82, 0.375, -0.32), vec3(0.26, 0.05, 1.38), 0.014, INK)) }
    // bed: liner, planked floor, wheel boxes, capped rails
    let (z0, z1, fy) = (0.63, 2.345, if lod == 2 { 0.89 } else { 0.68 }); tub(k, vec3(-0.83, fy - 0.02, z0), vec3(0.83, 1.17, z1), PAINT);
    if lod < 2 { let n = if lod == 0 { 6 } else { 3 }; let w = 1.632 / n as f32; for i in 0..n { k.b(vec3((i as f32 - (n - 1) as f32 * 0.5) * w, fy - 0.004, (z0 + z1) * 0.5), vec3(w - 0.017, 0.035, z1 - z0 - 0.02), 0.0, if i % 2 == 0 { TIMBER_G } else { TIMBER }) } k.mir(|k| k.b(vec3(0.725, 0.785, 1.50), vec3(0.24, 0.23, 0.88), 0.04, INK)); }
    if lod == 2 { // capping rail as one frame: outer face, top, inner face
        let (o, i) = ((0.917, z0 - 0.095, z1 + 0.082), (0.807, z0 + 0.005, z1 - 0.018)); let q = |f: (f32, f32, f32), y: f32, c: usize| { let c = c % 4; vec3(if c == 0 || c == 3 { -f.0 } else { f.0 }, y, if c < 2 { f.1 } else { f.2 }) };
        let m = sheet(4, 5, |a, c| [q(o, 1.155, c), q(o, 1.205, c), q(i, 1.205, c), q(i, 1.155, c)][a], |_, _| true); k.put(fin(face(m, |p| { let e = vec3(p.x / 0.862, 0.0, (p.z - 1.4875) / 0.90); if p.y > 1.19 || p.y < 1.17 { return Vec3::Y } let d = e.x.abs().max(e.z.abs()); let ax = if e.x.abs() > e.z.abs() { vec3(e.x.signum(), 0.0, 0.0) } else { vec3(0.0, 0.0, e.z.signum()) }; ax * (d - 1.0) }), 30.0), INK)
    } else { k.mir(|k| k.b(vec3(0.862, 1.18, (z0 + z1) * 0.5), vec3(0.11, 0.05, z1 - z0 + 0.16), 0.018, INK)); k.b(vec3(0.0, 1.178, z0 - 0.045), vec3(1.66, 0.05, 0.10), 0.0, INK); k.b(vec3(0.0, 1.178, z1 + 0.032), vec3(1.66, 0.05, 0.10), 0.018, INK) }
    // tool locker across the front of the bed
    if lod < 2 { k.b(vec3(0.0, 0.86, 0.85), vec3(1.40, 0.34, 0.38), 0.02, AMBER) } if k.hi() { k.ex(&clipped(1.46, 0.43, 0.10), 0.035, 0.01, t(0.0, 1.045, 0.85) * rx(-FRAC_PI_2), AMBER); for x in [-0.4, 0.4] { k.b(vec3(x, 0.98, 1.045), vec3(0.07, 0.10, 0.02), 0.0, CHROME) } }
    // bumpers
    b.bumper(k, true, 0.50, 0.02, &bar(0.09, 0.17), CREAM); if lod < 2 { k.b(vec3(0.0, 0.52, 2.50), vec3(1.70, 0.13, 0.10), 0.02, CREAM) } if k.hi() { for x in [-0.36, 0.36] { let p = b.nose(x, 0.50, 0.09); k.b(p, vec3(0.08, 0.24, 0.07), 0.02, INK) } k.rod(vec3(0.0, 0.40, 2.40), vec3(0.0, 0.40, 2.56), 0.03, 5, SEAM); k.ball(vec3(0.0, 0.47, 2.54), 0.032, 6, CHROME) }
    // the island's lamp bar over a clipped intake with upright bars; square tail lamps
    let p = b.nose(0.0, 0.90, 0.0); light_bar(k, p, 1.40, 0.18, false); for sx in [-1.0, 1.0f32] { k.b(vec3(sx * 0.80, 0.80, 2.43), vec3(0.12, 0.17, 0.05), 0.01, TAIL); if lod < 2 { k.b(vec3(sx * 0.80, 0.685, 2.43), vec3(0.12, 0.045, 0.045), 0.0, INDIC) } }
    if lod < 2 { let p = b.nose(0.0, 0.70, 0.0); k.ex(&clipped(0.92, 0.21, 0.07), 0.05, 0.009, t(0.0, p.y, p.z), CREAM); k.ex(&clipped(0.85, 0.15, 0.05), 0.056, 0.0, t(0.0, p.y, p.z), SEAM); if k.hi() { for i in 0..9 { let x = (i as f32 - 4.0) * 0.09; k.b(vec3(x, p.y - if i == 0 { 0.015 } else { 0.0 }, p.z - 0.03), vec3(0.03, if i == 0 { 0.115 } else { 0.145 }, 0.024), 0.0, PAINT) } } }
    // hoop behind the cab with ranging bands and a work lamp
    let hy = 1.96; k.pipe(&[vec3(-0.80, 1.16, 0.60), vec3(-0.70, hy, 0.60), vec3(0.70, hy, 0.60), vec3(0.80, 1.16, 0.60)], 0.12, 0.028, 6, INK);
    if lod < 2 { k.mir(|k| k.bands(vec3(0.785, 1.28, 0.60), vec3(0.735, 1.68, 0.60), 0.033, 6)); if k.hi() { k.rod(vec3(-0.755, 1.52, 0.60), vec3(0.755, 1.52, 0.60), 0.018, 6, INK); k.at(t(0.34, hy + 0.10, 0.60), |k| { k.rod(vec3(0.0, -0.09, 0.0), Vec3::ZERO, 0.014, 6, INK); k.at(rx(-FRAC_PI_2), |k| k.lathe(Vec3::ZERO, &[(0.0, -0.09), (0.045, -0.075), (0.082, 0.0), (0.082, 0.02), (0.0, 0.03)], 8, AMBER)); k.at(t(0.0, 0.0, -0.028) * rx(-FRAC_PI_2), |k| k.c(Vec3::ZERO, 0.066, 0.05, 0.016, 9, 0.0, LENS)) }) } }
    plate(k, b.nose(0.0, 0.50, 0.105), number, false); plate(k, vec3(0.0, 0.56, 2.556), number, true);
    faded(k, b, -1.0, (-0.79, 0.35), (0.47, 1.075)); crease(k, b, 0.71, &[(-1.0, -0.83), (-0.795, 0.345), (0.375, 0.485)], Some((-1.0, -0.79, 0.35))); crease(k, d, 0.71, &[(0.57, 0.95), (2.05, 2.34)], None); splash(k, b, -2.2, 0.46, 0.92, 0.0045, 5); splash(k, d, 0.60, 2.38, 0.95, 0.0045, 9); scuffs(k, b, true, 0.50, 0.091, &[(-0.7, 0.025, 0.11), (0.62, -0.02, 0.08), (0.74, 0.02, 0.06)]); if k.hi() { for (x, w) in [(-0.7, 0.12), (0.55, 0.08)] { k.b(vec3(x, 0.535, 2.549), vec3(w, 0.03, 0.006), 0.0, RUST) } }
    if k.hi() { pickup_detail(k, b, d, c) } dusty(k);
    // hull, bonnet, cab with raked screen, bed floor and four separate walls, tool locker
    k.sb(vec3(0.0, 0.64, -0.97), vec3(1.84, 0.82, 2.94)); k.sramp(vec3(0.0, 1.10, -2.32), vec3(0.0, 1.19, -0.9), 1.5, 0.2); k.sb(vec3(0.0, 1.45, -0.08), vec3(1.52, 0.80, 0.98)); k.sramp(vec3(0.0, 1.14, -0.92), vec3(0.0, 1.82, -0.56), 1.5, 0.3);
    k.sb(vec3(0.0, 0.52, 1.50), vec3(1.84, 0.34, 1.86)); for x in [-0.87, 0.87] { k.sb(vec3(x, 0.94, 1.48), vec3(0.12, 0.52, 1.90)) } k.sb(vec3(0.0, 0.94, 0.58), vec3(1.86, 0.52, 0.12)); k.sb(vec3(0.0, 0.88, 2.41), vec3(1.86, 0.64, 0.16)); k.sb(vec3(0.0, 0.87, 0.85), vec3(1.42, 0.40, 0.42));
}
fn pickup_detail(k: &mut K, b: &Body, d: &Body, c: &Cab) {
    let deckline = |k: &mut K, pts: &[Vec2]| k.put(wrap(ribbon(pts, 0.015, 0.0, false), Vec3::Y, |v| b.deckp(v.x, v.y, 0.006)), SEAM);
    k.mir(|k| { k.put(b.trace(&[vec2(-0.80, 1.09), vec2(-0.82, 0.56), vec2(-0.74, 0.46), vec2(0.36, 0.46), vec2(0.36, 1.09)], 0.015, 0.004), SEAM);
        let p = b.side(0.22, 0.84, 0.0); k.b(p + vec3(0.002, 0.0, 0.0), vec3(0.01, 0.05, 0.19), 0.0, SEAM); k.b(p + vec3(0.022, 0.004, 0.0), vec3(0.032, 0.03, 0.17), 0.009, CHROME);
        mirror(k, b.side(-0.72, 1.09, -0.05)); deckline(k, &[vec2(0.74, -2.30), vec2(0.735, -2.23), vec2(0.73, -2.18), vec2(0.72, -1.826), vec2(0.72, -1.4), vec2(0.72, -0.98)]);
        // stake pockets and tie hooks along the bed
        for z in [0.80, 2.20] { let p = d.side(z, 1.02, 0.0); k.b(p, vec3(0.03, 0.13, 0.07), 0.0, INK) } });
    deckline(k, &lin(-0.74, 0.74, 8).iter().map(|x| vec2(*x, -2.30)).collect::<Vec<_>>());
    for i in 0..3 { for sg in [-1.0, 1.0] { let p = b.deckp(sg * (0.18 + i as f32 * 0.09), -1.10, 0.0); k.b(p, vec3(0.026, 0.012, 0.14), 0.0, SEAM) } }
    // door lettering, both sides, and the tailgate
    for sg in [1.0, -1.0f32] { for (txt, h, y, p) in [("LANTERN", 0.10, 0.97, INK), ("MOTORS", 0.055, 0.862, INK)] { k.put(wrap(lettering(txt, h, 0.004, 1.3, false), Vec3::X * sg, |v| { let q = b.side(-0.30 - sg * v.x, y + v.y, v.z + 0.001); vec3(q.x * sg, q.y, q.z) }), p) } }
    let zt = 2.42; k.ex(&clipped(1.26, 0.34, 0.09), 0.014, 0.005, t(0.0, 0.94, zt + 0.004) * ry(PI), PAINT); k.at(t(0.0, 0.95, zt + 0.0115) * ry(PI), |k| { let m = lettering("LANTERN", 0.145, 0.004, 1.3, false).ry(PI); k.put(m, INK) });
    for x in [-0.695, 0.695] { k.b(vec3(x, 0.90, zt + 0.003), vec3(0.014, 0.50, 0.006), 0.0, SEAM); k.b(vec3(x, 1.10, zt + 0.016), vec3(0.11, 0.035, 0.035), 0.0, CHROME) }
    wipers(k, c, 0.40);
    tub(k, vec3(-0.74, 0.44, -0.84), vec3(0.74, 1.09, 0.42), TRIM); k.b(vec3(0.0, 1.06, -0.69), vec3(1.36, 0.22, 0.26), 0.03, s(Mat::Plastic, 0x55413F)); k.b(vec3(0.0, 1.09, -0.555), vec3(1.1, 0.06, 0.02), 0.0, CREAM);
    bench(k, vec3(0.0, 0.60, 0.05), 1.34, 0.52, SEAT); steering(k, vec3(-0.38, 1.17, -0.42), 0.19, 0.8); k.rod(vec3(0.5, 0.36, 1.9), vec3(0.5, 0.36, 2.46), 0.035, 9, GALV);
}

// ---------------------------------------------------------------- parcel van (Pilchard Post)
/// The front is one plane from bumper to windscreen, leaning back 1 in 10; [`VAN_CAP`] cuts its upper corner at 45 degrees in side view.
const VAN: Body = Body { g: Ring { w: 0.93, zf: -2.34, zr: 2.32, r: 0.12 }, sill: 0.27, top: &[(-2.34, 1.09), (2.32, 1.09)],
    prof: &[[0.0, 0.085, 0.07, 0.06], [0.07, 0.04, 0.03, 0.03], [0.42, 0.015, 0.034, 0.006], [0.76, 0.0, 0.062, 0.0], [0.93, 0.035, 0.076, 0.012], [0.975, 0.055, 0.080, 0.02], [1.0, 0.085, 0.084, 0.035]],
    bow: 0.02, crown: (0.03, 0.02), arches: &[Arch { z: -1.42, y: 0.34, r: 0.42 }, Arch { z: 1.45, y: 0.34, r: 0.42 }],
    deck: &[(0.0, 0.05), (0.5, 0.04), (0.80, 0.012), (0.92, 0.012), (1.0, 0.0)] };
const VAN_CAB: Cab = Cab { b: Ring { w: 0.855, zf: -2.253, zr: 2.29, r: 0.12 }, t: Ring { w: 0.7863, zf: -2.179, zr: 2.2213, r: 0.12 }, y0: 1.06, lap: 0.06, y1: 1.80, bulge: 0.0, crown: (0.03, 0.02) };
/// Everything above the windows: sides carry on, the front turns back at 45 degrees.
const VAN_CAP: Cab = Cab { b: Ring { w: 0.7903, zf: -2.183, zr: 2.2253, r: 0.12 }, t: Ring { w: 0.765, zf: -1.95, zr: 2.20, r: 0.12 }, y0: 1.80, lap: 0.0, y1: 2.03, bulge: 0.0, crown: (0.03, 0.02) };
fn van(k: &mut K) {
    let (b, c) = (&VAN, &VAN_CAB); let lod = k.lod;
    k.put(b.shell(lod, &[], Some((-2.14, 2.10))), PAINT);
    c.build(k, &[[-1.0, 1.0, 0.15, 0.91, 0.07], [2.03, 2.285, 0.17, 0.90, 0.06], [4.12, 4.90, 0.31, 0.90, 0.06]], PAINT); VAN_CAP.roof(k, 0.04, PAINT);
    let cap = &VAN_CAP; let nc = [4, 2, 1][lod as usize]; let mut ss = if lod == 2 { vec![0.0, 1.0] } else { vec![0.0, 0.5, 1.0] }; for c in [1.0, 3.0] { ss.extend((1..=nc).map(|i| c + i as f32 / nc as f32)); if c < 2.0 { ss.push(3.0) } } if lod < 2 { ss.push(4.5) } ss.push(5.0); ss.dedup();
    let rows: &[(f32, f32)] = if lod == 2 { &[(-0.05, 0.0), (1.0, 0.0)] } else { &[(-0.05, 0.016), (-0.05, 0.0), (1.0, 0.0)] }; let m = sheet(ss.len(), rows.len(), |i, j| cap.p(ss[i], rows[j].0, rows[j].1), |_, _| true).mirrored_x(); k.put(fin(face(m, |p| { let q = p - vec3(0.0, 1.6, p.z.clamp(-1.6, 1.8)); if p.y < 1.79 { vec3(q.x, -0.2, q.z) } else { q } }), 25.0), PAINT);
    if lod < 2 { for x in [-0.42, 0.0, 0.42] { k.br(cap.p(x / 0.65, 0.5, -0.006), vec3(0.11, 0.05, 0.03), 0.006, Quat::from_rotation_x(PI * 0.25), INDIC) } }
    k.mir(|k| for a in b.arches { b.arch(k, a, 0.54, 0.022, PAINT); wheel(k, vec3(0.785, 0.34, a.z), 0.34, 0.22, CREAM, None, false) });
    underpan(k, 0.29, 1.10, 4.4, 1.95);
    for f in [true, false] { b.bumper(k, f, 0.43, 0.02, &bar(0.075, 0.13), CREAM) }
    let p = b.nose(0.0, 0.745, -0.016); light_bar(k, p, 1.36, 0.20, false); for sx in [-1.0, 1.0f32] { let q = b.tail(sx * 0.72, 0.76, 0.0); k.b(q, vec3(0.12, 0.24, 0.05), 0.01, TAIL); if lod < 2 { let q = b.tail(sx * 0.72, 0.605, 0.0); k.b(q, vec3(0.12, 0.05, 0.045), 0.0, INDIC) } }
    // cream swage on the belt, livery panel with one clipped corner
    k.mir(|k| k.put(b.flash(-2.15, 2.12, 0.985, 1.035, 0.045, k.lod), CREAM));
    let (zc, yc, pw, ph) = (0.62, 1.57, 2.55, 0.62); let n = [5, 2, 1][lod as usize];
    for sg in [1.0, -1.0f32] { let map = |v: Vec3| { let q = c.side(zc - sg * v.x, yc + v.y, v.z); vec3(q.x * sg, q.y, q.z) };
        let cl = 0.15; let (x0, x1) = (-pw * 0.5, pw * 0.5); let xs: Vec<f32> = std::iter::once(x0).chain(lin(x0 + cl, x1, n)).collect(); let hh = |x: f32| ph * 0.5 - (x0 + cl - x).max(0.0);
        for (ins, d, p) in [(-0.022, 0.006, INK), (0.0, 0.010, CREAM)] { if lod == 2 && ins < 0.0 { continue } let g = |i: usize, top: bool| { let x = xs[i]; let y = if top { hh(x) - ins } else { -ph * 0.5 + ins }; vec3(if i == 0 { x + ins } else if i == xs.len() - 1 { x - ins } else { x }, y, d) }; k.put(fin(face(sheet(xs.len(), 2, |i, j| map(g(i, j == 1)), |_, _| true), |_| Vec3::X * sg), 30.0), p) }
        if lod < 2 { for (txt, h, x, y) in [("PILCHARD", 0.215, 0.235, 0.125), ("POST", 0.215, -0.10, -0.155)] { k.put(wrap(lettering(txt, h, 0.004, 1.35, false), Vec3::X * sg, |v| map(vec3(v.x + x, v.y + y, 0.0135 + v.z))), INK) } }
        if lod < 2 { for (y, x1) in [(-0.10, 1.16), (-0.205, 0.98)] { if lod == 1 && x1 < 1.0 { continue } k.put(wrap(ribbon(&[vec2(0.34, y), vec2(x1, y)], 0.045, 0.003, false), Vec3::X * sg, |v| map(vec3(v.x, v.y, 0.0135 + v.z))), CORAL) } }
        // folded envelope with a fin
        if lod < 2 { let w = 0.032; let (ex, ew, eh) = (-0.88, 0.40, 0.27); let q = |x: f32, y: f32| vec2(ex + x * ew * 0.5, y * eh * 0.5 - 0.01); for l in [vec![q(-1.0, -1.0), q(1.0, -1.0), q(1.0, 1.0), q(-1.0, 1.0), q(-1.0, -1.0)], vec![q(-1.0, 1.0), q(0.0, -0.1), q(1.0, 1.0)], vec![q(-0.35, 1.06), q(0.25, 1.75), q(0.35, 1.06)]].into_iter().take(if lod == 0 { 3 } else { 2 }) { k.put(wrap(ribbon(&l, w, 0.003, false), Vec3::X * sg, |v| map(vec3(v.x, v.y, 0.0135 + v.z))), CORAL) } } }
    plate(k, b.nose(0.0, 0.43, 0.09), "P 306", false); plate(k, b.tail(0.0, 0.62, 0.012), "P 306", true);
    faded(k, b, 1.0, (-0.61, 0.61), (0.39, 1.05)); crease(k, b, 0.66, &[(-0.93, -0.815), (-0.785, -0.635), (-0.605, 0.605), (0.635, 0.96), (1.94, 2.17)], Some((1.0, -0.61, 0.61))); splash(k, b, -2.2, 2.18, 0.82, 0.0045, 7); scuffs(k, b, true, 0.43, 0.076, &[(-0.72, 0.02, 0.12), (0.6, -0.015, 0.07), (0.76, 0.02, 0.05)]); scuffs(k, b, false, 0.43, 0.076, &[(0.7, 0.02, 0.1), (-0.5, -0.01, 0.06)]);
    if k.hi() { van_detail(k, b, c) } dusty(k);
    k.sb(vec3(0.0, 0.66, 0.0), vec3(1.82, 0.84, 4.62)); k.sb(vec3(0.0, 1.44, 0.03), vec3(1.62, 0.76, 4.40)); k.sb(vec3(0.0, 2.0, 0.16), vec3(1.54, 0.36, 4.06));
}
fn van_detail(k: &mut K, b: &Body, c: &Cab) {
    k.mir(|k| { let l = |k: &mut K, p: &[Vec2]| k.put(b.trace(p, 0.014, 0.004), SEAM); let u = |k: &mut K, p: &[Vec2]| k.put(wrap(ribbon(p, 0.014, 0.0, false), Vec3::X, |v| c.side(v.x, v.y, 0.005)), SEAM);
        l(k, &[vec2(-2.06, 1.07), vec2(-2.06, 0.42), vec2(-1.93, 0.42)]); l(k, &[vec2(-0.90, 0.37), vec2(-0.80, 0.47), vec2(-0.80, 1.07)]); u(k, &[vec2(-0.795, 1.09), vec2(-0.785, 1.74)]); u(k, &[vec2(-2.05, 1.09), vec2(-2.04, 1.74)]);
        let p = b.side(-0.94, 0.88, 0.0); k.b(p + vec3(0.002, 0.0, 0.0), vec3(0.01, 0.05, 0.18), 0.0, SEAM); k.b(p + vec3(0.022, 0.004, 0.0), vec3(0.032, 0.03, 0.16), 0.009, CHROME);
        mirror(k, c.side(-2.02, 1.20, -0.04)); });
    // kerb-side sliding door
    k.put(b.trace(&[vec2(-0.62, 1.07), vec2(-0.62, 0.38), vec2(0.62, 0.38), vec2(0.62, 1.07)], 0.014, 0.004), SEAM); let p = b.side(-0.48, 0.88, 0.0); k.b(p + vec3(0.022, 0.0, 0.0), vec3(0.034, 0.17, 0.035), 0.009, CHROME); k.b(b.side(0.62, 0.955, 0.008), vec3(0.03, 0.035, 2.4), 0.006, INK);
    // rear doors
    let up = |x: f32, y: f32| { let h = (y - c.y0) / (c.y1 - c.y0); let q = c.p(5.0, h, 0.0); vec3(x, y, q.z) }; let ys = |a: f32, e: f32| lin(a, e, 5).iter().map(|y| vec2(0.0, *y)).collect::<Vec<_>>();
    k.put(wrap(ribbon(&b.prof[1..].iter().map(|p| vec2(0.0, lerp(b.sill, 1.09, p[0]))).collect::<Vec<_>>(), 0.014, 0.0, false), Vec3::Z, |v| b.tail(v.x, v.y, 0.004)), SEAM); k.put(wrap(ribbon(&ys(1.12, 1.98), 0.014, 0.0, false), Vec3::Z, |v| up(v.x, v.y) + Vec3::Z * 0.006), SEAM); k.b(b.tail(0.09, 0.88, 0.02), vec3(0.03, 0.16, 0.035), 0.009, CHROME);
    for x in [-0.74, 0.74] { for y in [0.52, 0.94] { k.b(b.tail(x, y, 0.0), vec3(0.05, 0.09, 0.03), 0.0, CHROME) } }
    for (txt, x) in [("PILCHARD", -0.385), ("POST", 0.38)] { k.at(t(x, 1.16, up(0.0, 1.16).z + 0.006) * rx(-0.09), |k| { let m = lettering(txt, 0.075, 0.003, 1.3, false); k.put(m, CREAM) }) }
    wipers(k, c, 0.46); k.at(t(0.0, 0.965, b.nose(0.0, 0.965, 0.006).z) * rx(0.0985), |k| k.text(Vec3::ZERO, "PILCHARD POST", 0.085, 0.004, CREAM));
    // roof: vent and two load bars
    k.b(vec3(0.0, 2.155, -0.55), vec3(0.46, 0.07, 0.52), 0.02, CREAM); k.b(vec3(0.0, 2.14, -0.825), vec3(0.36, 0.05, 0.03), 0.0, SEAM); for z in [0.35, 1.55] { k.b(vec3(0.0, 2.165, z), vec3(1.42, 0.03, 0.05), 0.008, INK); k.mir(|k| k.b(vec3(0.68, 2.115, z), vec3(0.05, 0.10, 0.07), 0.0, INK)) }
    // cab interior and a dark bulkhead
    tub(k, vec3(-0.78, 0.36, -2.18), vec3(0.78, 1.02, -0.72), TRIM); k.b(vec3(0.0, 1.03, -2.04), vec3(1.40, 0.24, 0.30), 0.03, s(Mat::Plastic, 0x55413F)); bench(k, vec3(0.0, 0.62, -1.30), 1.40, 0.56, SEAT); steering(k, vec3(-0.38, 1.20, -1.76), 0.20, 0.55); k.b(vec3(0.0, 1.40, 0.70), vec3(1.40, 1.20, 2.76), 0.0, LINING);
    k.rod(vec3(-0.5, 0.25, 1.95), vec3(-0.5, 0.25, 2.36), 0.032, 9, GALV);
}
// ---------------------------------------------------------------- tractor (Dunnock Seed Co.)
const STRAW: S = s(Mat::MetalPainted, 0xE3BE63);
/// Dunnock Seed Co. livery: oxblood panels, straw roof and wheels, navy frame. Fixed colours, the tint does not touch them.
const SEED: S = s(Mat::MetalPainted, 0x8C3530);
const IRON: S = s(Mat::MetalPainted, 0x5D6877);
const HOOD: Body = Body { g: Ring { w: 0.37, zf: -1.80, zr: -0.20, r: 0.11 }, sill: 1.02, top: &[(-1.80, 1.40), (-1.55, 1.44), (-0.20, 1.52)],
    prof: &[[0.0, 0.012, 0.0, 0.0], [0.08, 0.0, 0.0, 0.0], [0.60, 0.006, 0.015, 0.0], [0.84, 0.03, 0.04, 0.012], [0.95, 0.065, 0.075, 0.02], [1.0, 0.11, 0.12, 0.03]], bow: 0.05, crown: (0.05, 0.0), arches: &[], deck: &[(0.0, 0.05), (0.45, 0.04), (0.8, 0.016), (1.0, 0.0)] };
const COWL: Body = Body { g: Ring { w: 0.37, zf: -1.80, zr: -1.50, r: 0.11 }, sill: 0.62, top: &[(-1.80, 1.02), (-1.50, 1.02)],
    prof: &[[0.0, 0.05, 0.05, 0.0], [0.10, 0.02, 0.015, 0.0], [0.94, 0.0, 0.0, 0.0], [1.0, 0.012, 0.012, 0.0]], bow: 0.0, crown: (0.05, 0.0), arches: &[], deck: &[(0.0, 0.0), (1.0, 0.0)] };
const TRAC_CAB: Cab = Cab { b: Ring { w: 0.68, zf: -0.16, zr: 1.34, r: 0.12 }, t: Ring { w: 0.62, zf: -0.06, zr: 1.24, r: 0.16 }, y0: 1.60, lap: 0.0, y1: 2.42, bulge: 0.0, crown: (0.05, 0.03) };
/// Big chevron-lugged driving tyre: wheel plus raked bars alternating left and right.
fn lugged(k: &mut K, c: Vec3, r: f32, w: f32, rim: S, n: u32) {
    wheel(k, c, r, w, rim, None, false); if !k.hi() { return }
    let mut m = MeshData::new(); for i in 0..n * 2 { let sd = if i % 2 == 0 { 1.0 } else { -1.0f32 }; let a = i as f32 / (n * 2) as f32 * TAU; let da = 0.26;
        let at = |x: f32, a: f32, r: f32| vec3(x * w, r * a.cos(), r * a.sin()); let (hw, hw2) = (0.040, 0.052); let (r0, r1, rs) = (r * 0.93, r * 1.0, r * 0.86);
        // centre end, shoulder, sidewall toe; lead and trail edges
        let e = |s: f32| { let q = [(0.02 * sd, a, r0, r1), (0.44 * sd, a + da, r0, r1 * 0.985), (0.52 * sd, a + da + 0.03, rs, rs * 1.005)]; q.map(|(x, a, lo, hi)| (at(x, a + s * hw / r, hi), at(x, a + s * hw2 / r, lo - 0.01))) }; let (l, t) = (e(-1.0), e(1.0));
        let mut q = |p: [Vec3; 4]| { let o = m.verts.len() as u32; for v in p { m.verts.push(Vertex::new(v, Vec3::Y, Vec2::ZERO)) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) };
        for j in 0..2 { q([l[j].0, t[j].0, t[j + 1].0, l[j + 1].0]); q([l[j].1, l[j].0, l[j + 1].0, l[j + 1].1]); q([t[j].0, t[j].1, t[j + 1].1, t[j + 1].0]) } q([l[0].1, t[0].1, t[0].0, l[0].0]); }
    // orient: tops outward, flanks away from the bar's own middle
    let bars: Vec<Vec3> = m.verts.chunks(28).map(|v| v.iter().map(|x| x.p()).sum::<Vec3>() / v.len() as f32 * vec3(1.0, 0.9, 0.9)).collect(); let per = 14; for (i, t) in m.idx.chunks_mut(3).enumerate() { let q = [0, 1, 2].map(|j| m.verts[t[j] as usize].p()); if (q[1] - q[0]).cross(q[2] - q[0]).dot((q[0] + q[1] + q[2]) / 3.0 - bars[i / per]) < 0.0 { t.swap(1, 2) } }
    k.put(fin(m, 20.0).at(vec3(c.x, c.y - 0.006, c.z)).map(|v| if v.pos[1] < 0.0 { v.pos[1] = 0.0 }), TYRE);
}
fn tractor(k: &mut K) {
    let lod = k.lod; let (rw, rz1, fw, fz) = (0.80, 0.70, 0.42, -1.28); let c = &TRAC_CAB;
    k.put(HOOD.shell(lod, &[], Some((-1.0, -1.0))), SEED); if lod < 2 { k.put(COWL.shell(lod, &[], None), SEED) } else { k.b(vec3(0.0, 0.83, -1.65), vec3(0.73, 0.44, 0.30), 0.0, SEED); k.b(vec3(0.0, 1.02, -1.80), vec3(0.46, 0.60, 0.05), 0.0, SEAM) }
    // spine: gearbox, engine block, sump, front axle beam
    if lod == 2 { k.b(vec3(0.0, 0.79, -0.27), vec3(0.42, 0.50, 2.54), 0.0, IRON) } else { k.b(vec3(0.0, 0.80, 0.42), vec3(0.46, 0.46, 1.16), 0.05, IRON); k.b(vec3(0.0, 0.78, -0.62), vec3(0.40, 0.52, 0.98), 0.03, IRON); k.b(vec3(0.0, 0.62, -1.22), vec3(0.26, 0.24, 0.70), 0.02, IRON); k.rod(vec3(-0.80, 0.80, rz1), vec3(0.80, 0.80, rz1), 0.12, 10, IRON) } if lod < 2 { k.b(vec3(0.0, 0.46, fz), vec3(1.10, 0.10, 0.12), 0.02, IRON) }
    k.mir(|k| { lugged(k, vec3(0.85, rw, rz1), rw, 0.45, STRAW, 10); wheel(k, vec3(0.62, fw, fz), fw, 0.22, STRAW, None, true) }); fender(k, 0.85, rw, rz1, SEED); k.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| fender(k, 0.85, rw, rz1, s(Mat::MetalPainted, 0x94483E))); // the left guard has seen more sun
    // footplates and dash scuttle
    if lod < 2 { k.b(vec3(0.0, 0.70, 0.02), vec3(1.16, 0.05, 0.56), 0.0, INK) } k.b(vec3(0.0, 1.26, -0.13), vec3(0.64, 0.46, 0.16), 0.03, SEED);
    // framed cab with a painted canopy
    if lod == 2 { k.b(vec3(0.0, 2.475, 0.59), vec3(1.29, 0.12, 1.36), 0.0, STRAW) } else { c.roof(k, 0.05, STRAW) } k.mir(|k| { for (s0, z) in [(1.5, -0.10), (3.5, 1.24)] { let (a, e) = (c.p(s0, 0.0, 0.02), c.p(s0, 1.0, 0.03)); let foot = if s0 < 2.0 { vec3(0.60, 0.72, z - 0.02) } else { vec3(0.66, 1.30, z + 0.03) }; if lod == 2 { k.pipe(&[foot, e], 0.0, 0.03, 4, INK) } else { k.pipe(&[foot, a, e], 0.05, 0.03, 6, INK) } } });
    if lod < 2 { k.b(vec3(0.0, 1.17, 0.70), vec3(0.50, 0.12, 0.44), 0.04, SEAM) } k.br(vec3(0.0, 1.40, 0.93), vec3(0.50, 0.40, 0.09), 0.035, Quat::from_rotation_x(0.16), SEAM);
    // nose: upright intake with one clipped corner under the lamp bar
    let nz = COWL.nose(0.0, 0.9, 0.0).z; if lod < 2 { k.ex(&clipped(0.50, 0.66, 0.11), 0.03, 0.008, t(0.0, 1.02, nz + 0.004), INK); k.ex(&clipped(0.43, 0.59, 0.09), 0.036, 0.0, t(0.0, 1.02, nz + 0.004), SEAM); if k.hi() { for i in 0..6 { let x = (i as f32 - 2.5) * 0.066; k.b(vec3(x, if i == 0 { 0.985 } else { 1.02 }, nz - 0.015), vec3(0.022, if i == 0 { 0.50 } else { 0.57 }, 0.022), 0.0, SEED) } } }
    light_bar(k, vec3(0.0, 1.27, nz - 0.03), 0.94, 0.15, false);
    // front weights
    for i in 0..[4, 1, 0][lod as usize] { let n = if lod == 0 { 4.0 } else { 1.0 }; let w = 0.50 / n; k.b(vec3((i as f32 - (n - 1.0) * 0.5) * w, 0.60, -1.90), vec3(w - 0.012, 0.24, 0.16), 0.02, INK) }
    // exhaust: silencer and stack with ranging bands
    let ex = vec3(0.24, 1.40, -0.92); let e0 = if lod < 2 { k.rod(ex, ex + vec3(0.0, 0.18, 0.0), 0.032, 8, IRON); 0.18 } else { 0.0 }; k.c(ex + vec3(0.0, e0, 0.0), 0.065, 0.065, 0.54 - e0, 10, 0.02, IRON); k.bands(ex + vec3(0.0, 0.54, 0.0), ex + vec3(0.0, 1.02, 0.0), 0.036, 8);
    if k.hi() { tractor_detail(k, rz1, fz, ex, c) } dusty(k);
    // colliders: nose + bonnet, spine, two crossed boxes per rear wheel, front wheels, seat, canopy and posts
    k.sb(vec3(0.0, 1.05, -1.0), vec3(0.76, 0.92, 1.62)); k.sb(vec3(0.0, 0.80, 0.42), vec3(1.16, 0.50, 1.20)); k.sb(vec3(0.0, 1.34, 0.82), vec3(0.52, 0.52, 0.42)); k.sb(vec3(0.0, 1.28, -0.12), vec3(0.66, 0.50, 0.18)); k.sb(vec3(0.0, 0.60, -1.90), vec3(0.52, 0.26, 0.18));
    k.mir(|k| { k.sb(vec3(0.86, 0.84, rz1), vec3(0.50, 1.68, 0.96)); k.sb(vec3(0.86, 0.80, rz1), vec3(0.48, 0.98, 1.58)); k.sb(vec3(0.62, 0.42, fz), vec3(0.24, 0.84, 0.68)); k.sb(vec3(0.62, 1.55, -0.10), vec3(0.08, 1.70, 0.09)); k.sb(vec3(0.64, 1.85, 1.24), vec3(0.08, 1.12, 0.09)) });
    k.sb(vec3(0.0, 2.47, 0.59), vec3(1.26, 0.13, 1.34));
}
/// Mudguard over a rear wheel: rolled-edge arc plus the inner guard panel.
fn fender(k: &mut K, x: f32, r: f32, zc: f32, p: S) {
    let n = [12, 6, 3][k.lod as usize]; let (a0, a1) = (0.12, 2.62); let th = lin(a0, a1, n); let (x0, x1) = (x - 0.31, x + 0.24); let rr = r + 0.075; let at = |x: f32, r: f32, a: f32| vec3(x, r * a.sin() + 0.80, zc - r * a.cos());
    let sec: &[(f32, f32)] = if k.hi() { &[(x0, rr), (x1 - 0.03, rr + 0.012), (x1, rr - 0.005), (x1 + 0.006, rr - 0.05), (x1 - 0.012, rr - 0.05), (x1 - 0.03, rr - 0.018), (x0, rr - 0.022)] } else { &[(x0, rr), (x1, rr), (x1, rr - 0.05), (x0, rr - 0.03)] };
    let mut m = sheet(th.len(), sec.len() + 1, |i, j| { let q = sec[j % sec.len()]; at(q.0, q.1, th[i]) }, |_, _| true);
    for (i, s) in [(0, -1.0), (th.len() - 1, 1.0f32)] { let mut f = MeshData::new(); for q in sec { f.verts.push(Vertex::new(at(q.0, q.1, th[i]), Vec3::Y, Vec2::ZERO)) } for j in 1..sec.len() as u32 - 1 { f.idx.extend([0, j, j + 1]) } let tan = at(0.0, 1.0, th[i] + 0.01) - at(0.0, 1.0, th[i]); m.append(&face(f, |_| tan * s)); }
    k.put(fin(m, 35.0), p);
    let mut poly: Vec<Vec2> = th.iter().map(|a| { let q = at(0.0, rr - 0.012, *a); vec2(q.z, q.y) }).collect(); poly.push(vec2(zc + 0.45, 0.98)); poly.push(vec2(zc - 0.42, 0.98)); k.ex(&poly, 0.03, 0.0, t(x0 + 0.005, 0.0, 0.0) * ry(-FRAC_PI_2), p);
}
fn tractor_detail(k: &mut K, rz1: f32, fz: f32, ex: Vec3, c: &Cab) {
    // engine furniture, both flanks different
    k.b(vec3(0.0, 1.02, -0.66), vec3(0.34, 0.10, 0.84), 0.015, STEEL); for i in 0..4 { let z = -0.96 + i as f32 * 0.20; k.rod(vec3(0.16, 0.98, z), vec3(0.27, 1.01, z), 0.024, 6, RUST); k.b(vec3(-0.205, 0.80, z), vec3(0.03, 0.16, 0.10), 0.0, STEEL); k.pipe(&[vec3(-0.17, 1.0, z), vec3(-0.25, 0.97, z), vec3(-0.27, 0.89, -0.38 + i as f32 * 0.02)], 0.0, 0.008, 4, GALV) }
    k.pipe(&[vec3(0.27, 1.00, -0.31), vec3(0.27, 1.02, -1.01), ex + vec3(0.0, 0.02, 0.0)], 0.0, 0.034, 7, RUST); k.c(vec3(-0.27, 0.56, -0.34), 0.055, 0.055, 0.17, 8, 0.012, AMBER); k.b(vec3(-0.27, 0.86, -0.36), vec3(0.12, 0.13, 0.16), 0.0, STEEL);
    k.at(t(0.0, 0.92, -1.14) * rx(-FRAC_PI_2), |k| { k.c(Vec3::ZERO, 0.13, 0.13, 0.03, 9, 0.0, SEAM); for i in 0..5 { k.at(ry(i as f32 / 5.0 * TAU), |k| k.br(vec3(0.17, 0.03, 0.0), vec3(0.18, 0.01, 0.07), 0.0, Quat::from_rotation_x(0.5), STRAW)) } }); k.c(vec3(0.24, 0.74, -1.02), 0.06, 0.06, 0.14, 8, 0.01, STEEL);
    k.pipe(&[vec3(0.10, 1.10, -1.18), vec3(0.18, 0.98, -1.30), vec3(0.16, 0.92, -1.50)], 0.0, 0.025, 6, SEAM); for z in [-0.88, -0.36] { for sg in [-1.0, 1.0] { k.b(vec3(sg * 0.212, 0.60, z), vec3(0.03, 0.05, 0.05), 0.0, GALV) } }
    // bonnet: cream lettering over the seed row (four grains), side louvres, catch
    k.mir(|k| for i in 0..4 { let q = HOOD.side(-1.36 + i as f32 * 0.17, 1.11, 0.002); let o: Vec<Vec2> = circle(1.0, 9).iter().map(|p| vec2(p.x * 0.052, p.y * 0.026)).collect(); k.ex(&o, 0.008, 0.0, t(q.x, q.y, q.z) * ry(FRAC_PI_2) * rz(0.35), STRAW) });
    for sg in [1.0, -1.0f32] { k.put(wrap(lettering("DUNNOCK", 0.125, 0.004, 1.35, false), Vec3::X * sg, |v| { let q = HOOD.side(-1.02 - sg * v.x, 1.235 + v.y, v.z + 0.001); vec3(q.x * sg, q.y, q.z) }), CREAM); for i in 0..4 { let q = HOOD.side(-0.55 + i as f32 * 0.075, 1.24, 0.0); k.b(vec3(q.x * sg, q.y, q.z), vec3(0.012, 0.16, 0.026), 0.0, SEAM) } }
    k.b(HOOD.deckp(0.0, -1.50, 0.0), vec3(0.07, 0.05, 0.10), 0.012, CHROME); k.c(HOOD.deckp(0.0, -0.55, -0.01), 0.055, 0.05, 0.035, 10, 0.008, CHROME);
    // rain flap
    k.br(ex + vec3(0.0, 1.045, 0.018), vec3(0.085, 0.008, 0.085), 0.0, Quat::from_rotation_x(-0.55), IRON);
    // controls
    k.b(vec3(0.0, 1.40, -0.045), vec3(0.46, 0.14, 0.02), 0.0, SEAM); for x in [-0.14, 0.0, 0.14] { k.at(t(x, 1.40, -0.035) * rx(FRAC_PI_2), |k| k.c(Vec3::ZERO, 0.045, 0.042, 0.012, 8, 0.0, CREAM)) } steering(k, vec3(0.0, 1.60, 0.20), 0.21, 0.62);
    for (x, z, h) in [(0.20, 0.30, 0.30), (0.28, 0.38, 0.24), (-0.24, 0.32, 0.28)] { k.rod(vec3(x, 0.95, z), vec3(x * 1.05, 0.98 + h, z - 0.05), 0.009, 5, GALV); k.ball(vec3(x * 1.05, 0.99 + h, z - 0.05), 0.026, 5, CORAL) } for x in [-0.36, 0.30, 0.42] { k.br(vec3(x, 0.82, -0.12), vec3(0.09, 0.012, 0.11), 0.0, Quat::from_rotation_x(0.5), STEEL) }
    k.pipe(&[vec3(0.0, 1.02, 0.52), vec3(0.0, 1.06, 0.86), vec3(0.0, 1.12, 0.74)], 0.03, 0.022, 6, INK);
    // steps, hub nuts, king pins, steering link
    k.mir(|k| { k.b(vec3(0.60, 0.46, -0.10), vec3(0.24, 0.035, 0.22), 0.0, INK); k.b(vec3(0.50, 0.58, -0.10), vec3(0.03, 0.26, 0.06), 0.0, INK); k.rod(vec3(0.49, 0.34, fz), vec3(0.49, 0.62, fz), 0.03, 6, IRON); k.rod(vec3(0.47, 0.60, fz), vec3(0.20, 0.72, -0.60), 0.014, 6, GALV); for i in 0..6 { let a = i as f32 / 6.0 * TAU; k.bolt(vec3(0.905, 0.795 + 0.15 * a.cos(), rz1 + 0.15 * a.sin()), Vec3::X, 0.024, GALV) }
        let q = vec3(0.90, 1.545, 0.22); k.at(t(q.x, q.y, q.z + 0.03), |k| { k.b(vec3(0.0, 0.02, 0.03), vec3(0.07, 0.05, 0.05), 0.0, INK); k.b(vec3(0.0, 0.075, 0.03), vec3(0.09, 0.07, 0.06), 0.0, INDIC) }) });
    // windscreen pane and frame
    let (a, b, d, e) = (c.p(1.0, 0.06, 0.02), c.p(1.0, 0.90, 0.02), c.p(-1.0, 0.90, 0.02), c.p(-1.0, 0.06, 0.02)); for (p, q) in [(a, b), (b, d), (d, e), (e, a)] { k.beam(p, q, 0.03, 0.03, 0.0, INK) } let m = sheet(2, 2, |i, j| [[a, b], [e, d]][j][i], |_, _| true); let m = fin(face(m, |_| -Vec3::Z), 30.0); let mid = (a + d) * 0.5; let m = m.map(|v| { let p = v.p(); v.set_n(v.n() + (p - mid) * 0.3) }); k.put(fin(flip(m.clone()).at(vec3(0.0, 0.0, 0.004)), 30.0), GLASS); k.put(m, GLASS); // seen from the seat too
    k.beam(c.p(1.5, 0.95, 0.03), c.p(3.5, 0.95, 0.03), 0.03, 0.03, 0.0, INK); k.beam(c.p(-1.5, 0.95, 0.03), c.p(-3.5, 0.95, 0.03), 0.03, 0.03, 0.0, INK);
    // rear: lamps, plate, linkage, drawbar
    k.mir(|k| { k.b(vec3(0.80, 1.36, 1.385), vec3(0.18, 0.12, 0.05), 0.01, INK); k.b(vec3(0.80, 1.36, 1.412), vec3(0.13, 0.075, 0.02), 0.0, TAIL); k.rod(vec3(0.22, 0.62, 0.95), vec3(0.34, 0.44, 1.50), 0.024, 7, IRON); k.rod(vec3(0.24, 1.04, 1.02), vec3(0.32, 0.50, 1.36), 0.013, 5, GALV); k.rod(vec3(0.16, 1.02, 0.96), vec3(0.25, 1.05, 1.06), 0.022, 6, IRON) }); k.b(vec3(0.0, 0.50, 1.30), vec3(0.10, 0.04, 0.52), 0.008, IRON); k.c(vec3(0.0, 0.52, 1.50), 0.025, 0.025, 0.12, 8, 0.0, CHROME); k.rod(vec3(0.0, 0.98, 1.00), vec3(0.0, 0.76, 1.46), 0.02, 6, STRAW);
    k.at(t(0.0, 0.78, 1.0) * rx(FRAC_PI_2), |k| k.c(Vec3::ZERO, 0.07, 0.06, 0.07, 10, 0.01, SEAM)); plate(k, vec3(0.0, 1.12, 1.03), "D 9", true); k.b(vec3(0.0, 1.10, 1.00), vec3(0.10, 0.20, 0.03), 0.0, INK);
    // tool box on the left footplate
    k.b(vec3(-0.46, 0.79, 0.16), vec3(0.16, 0.13, 0.26), 0.012, INK);
}

// ---------------------------------------------------------------- clinker boat
/// Hull surface: t 0 stem -> 1 transom, u 0 keel -> 1 sheer, `o` metres outward. Right-hand side.
fn hull(tt: f32, u: f32, o: f32) -> Vec3 {
    let b = spline(&[(0.0, 0.0), (0.12, 0.33), (0.30, 0.64), (0.55, 0.80), (0.78, 0.77), (1.0, 0.64)], tt); let kl = spline(&[(0.0, 0.15), (0.10, 0.055), (0.28, 0.03), (0.8, 0.032), (1.0, 0.065)], tt); let sh = spline(&[(0.0, 0.94), (0.3, 0.76), (0.62, 0.67), (1.0, 0.71)], tt);
    let (p, q) = (lerp(0.92, 0.50, smoothstep(0.0, 0.45, tt)), lerp(1.05, 1.75, smoothstep(0.0, 0.5, tt))); let z = lerp(-1.86 - 0.42 * u.powf(0.8), 1.86 + 0.10 * u, tt);
    let f = |u: f32| vec2(b * u.powf(p), kl + (sh - kl) * u.powf(q)); let a = f(u); let d = (f((u + 0.02).min(1.0)) - f((u - 0.02).max(0.0))).normalize_or(Vec2::Y); let n = vec2(d.y, -d.x); let fl = 1.0 - (1.0 - tt / 0.10).clamp(0.0, 1.0) * 0.55;
    vec3(a.x + 0.022 + n.x * o * fl, a.y + n.y * o * fl, z - if tt < 0.02 { o * 0.3 } else { 0.0 })
}
/// Smooth curve through a key table (cubic Hermite, finite-difference tangents): no flats at the keys.
fn spline(t: &[(f32, f32)], x: f32) -> f32 { let n = t.len(); let i = t[1..n - 1].iter().take_while(|k| k.0 < x).count(); let sl = |a: usize, b: usize| (t[b].1 - t[a].1) / (t[b].0 - t[a].0); let tan = |i: usize| if i == 0 { sl(0, 1) * 1.4 - sl(1, 2) * 0.4 } else if i == n - 1 { sl(n - 2, n - 1) } else { (sl(i - 1, i) + sl(i, i + 1)) * 0.5 };
    let h = t[i + 1].0 - t[i].0; let k = saturate((x - t[i].0) / h); let (k2, k3) = (k * k, k * k * k); t[i].1 * (2.0 * k3 - 3.0 * k2 + 1.0) + tan(i) * h * (k3 - 2.0 * k2 + k) + t[i + 1].1 * (3.0 * k2 - 2.0 * k3) + tan(i + 1) * h * (k3 - k2) }
fn smoothstep(a: f32, b: f32, x: f32) -> f32 { let k = saturate((x - a) / (b - a)); k * k * (3.0 - 2.0 * k) }
/// One strake = one long plank: the boards of the wood textures run along V, so V follows the hull and the strake's width stays inside a single board.
/// The grain is drawn out lengthwise so that a strake shows at most one or two butt joints. `nu` = points across, as given to `sheet`.
fn planked(mut m: MeshData, nu: usize, board: f32) -> MeshData { for (i, v) in m.verts.iter_mut().enumerate() { v.uv = [((i % nu) as f32 / (nu - 1) as f32 - 0.5) * board * 0.7, v.pos[2] * 0.45] } m.smooth_normals(28.0) }
/// Grain along a bent timber (gunwale, stem, ribs): V is the way along `path`, U goes round the section. Box-projected, the grain would run across it.
fn lengthwise(mut m: MeshData, path: &[Vec3]) -> MeshData {
    for v in &mut m.verts { let p = v.p(); let (mut best, mut gone) = ((f32::MAX, 0.0, Vec3::Z, Vec3::ZERO), 0.0);
        for w in path.windows(2) { let d = w[1] - w[0]; let l = d.length().max(1e-5); let u = ((p - w[0]).dot(d) / (l * l)).clamp(0.0, 1.0); let off = p - (w[0] + d * u); if off.length() < best.0 { best = (off.length(), gone + u * l, d / l, off) } gone += l }
        let (_, along, d, off) = best; let side = d.cross(Vec3::Y).normalize_or(Vec3::X); v.uv = [off.dot(side) + off.dot(side.cross(d)), along] }
    m
}
/// The fenders: how far along the hull (0 bow, 1 stern) and on which side.
const FENDERS: [(f32, f32); 2] = [(0.44, 1.0), (0.62, -1.0)];
fn boat(k: &mut K) {
    let lod = k.lod; let (nt, ns) = [(12, 7), (7, 4), (4, 2)][lod as usize]; let ts: Vec<f32> = (0..=nt).map(|i| (i as f32 / nt as f32).powf(1.25)).collect(); let us: Vec<f32> = (0..=ns).map(|i| (i as f32 / ns as f32).powf(0.92)).collect();
    let red = s(Mat::WoodPainted, 0xA8443A); let body = s(Mat::WoodPainted, 0xF4F1EA).tint(); let cream = s(Mat::WoodPainted, 0xE9DDC3); let lap = |t: f32| if lod == 0 { 0.017 } else { 0.012 } * smoothstep(0.0, 0.16, t); // the laps run out towards the bow, so the planks meet the stem flush
    k.mir(|k| for j in 0..ns { let (u0, u1) = (us[j], us[j + 1]); let p = if u1 < 0.45 { red } else if j == ns - 1 && lod < 2 { cream } else { body };
        // overlapping strake: lower edge stands proud of the one beneath, inside face steps the same way
        let out: &[(f32, f32)] = if lod < 2 && j > 0 { &[(0.0, -0.3), (0.0, 1.0), (1.0, 0.0)] } else { &[(0.0, if lod == 2 { 0.0 } else { 1.0 }), (1.0, 0.0)] };
        let m = sheet(out.len(), ts.len(), |i, q| hull(ts[q], lerp(u0, u1, out[i].0), out[i].1 * lap(ts[q])), |_, _| true); let m = planked(m, out.len(), 0.25); k.put(m, p);
        if lod < 2 { let ins: &[(f32, f32)] = if k.hi() { &[(1.0, -0.030), (0.0, -0.014), (0.0, -0.030)] } else { &[(1.0, -0.022), (0.0, -0.022)] }; let m = sheet(ins.len(), ts.len(), |i, q| hull(ts[q], lerp(u0, u1, ins[i].0), ins[i].1), |_, _| true); let m = planked(m, ins.len(), 1.0 / 3.0); k.put(m, TIMBER) } else { let m = sheet(2, ts.len(), |i, q| hull(ts[q], [u1, u0][i], -0.02), |_, _| true); k.put(fin(m, 28.0), TIMBER) } });
    // transom, keel and stem
    let zt = |u: f32| hull(1.0, u, 0.0).z; let prof: Vec<Vec2> = { let h: Vec<Vec2> = lin(0.0, 1.0, if lod == 0 { 8 } else { 3 }).iter().map(|u| { let q = hull(1.0, *u, 0.004); vec2(q.x, q.y) }).collect(); let mut o: Vec<Vec2> = h.clone(); let top = h[h.len() - 1]; o.push(vec2(0.20, top.y + 0.0)); if lod < 2 { o.extend([vec2(0.17, top.y - 0.07), vec2(-0.17, top.y - 0.07)]) } o.push(vec2(-0.20, top.y)); o.extend(h.iter().rev().map(|q| vec2(-q.x, q.y))); o };
    let tilt = ((zt(1.0) - zt(0.0)) / 0.65).atan(); k.ex(&prof, 0.045, 0.008, t(0.0, 0.0, zt(0.0) - 0.01) * rx(tilt), body);
    let kp: Vec<Vec3> = { let n = if lod == 0 { 5 } else { 2 }; let mut o: Vec<Vec3> = lin(1.0, 0.0, n).iter().map(|u| { let q = hull(0.0, *u, 0.0); vec3(0.0, q.y + if *u > 0.99 { 0.05 } else { 0.0 }, q.z - 0.012) }).collect(); o.extend([0.12, 0.3, 0.7, 1.0].iter().map(|t| { let q = hull(*t, 0.0, 0.0); vec3(0.0, q.y - 0.004, q.z + if *t > 0.99 { 0.02 } else { 0.0 }) })); o };
    let m = { let n = kp.len(); let nr = |i: usize| { let d = (kp[(i + 1).min(n - 1)] - kp[i.saturating_sub(1)]).normalize(); vec3(0.0, d.z, -d.y) * -1.0 }; let sec = [(-0.040, 0.040), (0.040, 0.040), (0.028, -0.036), (-0.028, -0.036)]; let mut m = sheet(n, 5, |i, j| { let q = sec[j % 4]; let w = kp[i] - nr(i) * q.1; vec3(q.0, w.y.max(0.0), w.z) }, |_, _| true); for i in [0, n - 1] { let mut f = MeshData::new(); for q in sec { let w = kp[i] - nr(i) * q.1; f.verts.push(Vertex::new(vec3(q.0, w.y.max(0.0), w.z), Vec3::Y, Vec2::ZERO)) } f.idx = vec![0, 1, 2, 0, 2, 3]; m.append(&face(f, |_| if i == 0 { Vec3::Y } else { Vec3::Z })); } let kp = &kp; face(m, |p| { let mut b = (f32::MAX, Vec3::ZERO); for w in kp.windows(2) { let d = w[1] - w[0]; let q = w[0] + d * saturate((vec3(0.0, p.y, p.z) - w[0]).dot(d) / d.length_squared()); let e = p.distance(q); if e < b.0 { b = (e, q) } } p - b.1 }) }; k.put(lengthwise(fin(m, 30.0), &kp), TIMBER_D);
    // gunwale and rubbing strake
    k.mir(|k| { let path: Vec<(Vec3, Vec3)> = ts.iter().map(|t| { let q = hull(*t, 1.0, 0.0); let e = hull((t + 0.02).min(1.0), 1.0, 0.0) - hull((t - 0.02).max(0.0), 1.0, 0.0); (q, vec3(e.z, 0.0, -e.x).normalize()) }).collect(); let mid: Vec<Vec3> = path.iter().map(|p| p.0).collect(); k.put(lengthwise(sweep(&path, &[vec2(-0.045, 0.022), vec2(0.026, 0.022), vec2(0.036, 0.004), vec2(0.026, -0.03), vec2(-0.045, -0.02)], 30.0), &mid), TIMBER_D) });
    // bottom boards and thwarts
    let half = |tt: f32, y: f32| { let (mut a, mut b) = (0.0, 1.0); for _ in 0..14 { let m = (a + b) * 0.5; if hull(tt, m, 0.0).y < y { a = m } else { b = m } } hull(tt, a, -0.03).x }; let tz = |z: f32, y: f32| { let mut t = 0.5; for _ in 0..12 { let (mut a, mut b) = (0.0, 1.0); for _ in 0..12 { let m = (a + b) * 0.5; if hull(t, m, 0.0).y < y { a = m } else { b = m } } t = saturate(t + (z - hull(t, a, 0.0).z) / 3.9) } t };
    let fy = 0.115; if lod < 2 { for i in 0..5 { let x = (i as f32 - 2.0) * 0.155; let fit = |z: f32| half(tz(z, fy - 0.02), fy - 0.02) > x.abs() + 0.075; let (mut z0, mut z1) = (-1.3, 1.70); while !fit(z0) && z0 < 0.0 { z0 += 0.05 } while !fit(z1) && z1 > 0.3 { z1 -= 0.05 } k.b(vec3(x, fy, (z0 + z1) * 0.5), vec3(0.135, 0.022, z1 - z0), 0.0, if i % 2 == 0 { TIMBER } else { TIMBER_G }) } }
    for (z, d) in [(-1.12, 0.24), (-0.05, 0.27), (1.05, 0.27)] { let y = 0.44; let yb = y - 0.03; let w = half(tz(z - d * 0.5, yb), yb).min(half(tz(z + d * 0.5, yb), yb)) - [0.012, 0.03, 0.09][lod as usize]; k.b(vec3(0.0, y, z), vec3(w * 2.0, 0.036, d), 0.008, TIMBER); if k.hi() { let (x0, x1) = (half(tz(z - 0.02, y), y) - 0.012, half(tz(z - 0.02, y + 0.17), y + 0.17) - 0.012); k.mir(|k| k.ex(&[vec2(x0, 0.0), vec2(x0 - 0.16, 0.0), vec2(x1 - 0.045, 0.17), vec2(x1, 0.17)], 0.035, 0.0, t(0.0, y + 0.018, z), TIMBER_D)); k.b(vec3(0.0, (y + fy) * 0.5, z), vec3(0.05, y - fy, 0.08), 0.0, TIMBER_D) } }
    if lod < 2 { motor(k, vec3(0.0, hull(1.0, 1.0, 0.0).y - 0.07, zt(0.9) + 0.01)) } else { k.b(vec3(0.0, 0.80, 2.02), vec3(0.24, 0.40, 0.30), 0.0, INK) }
    if k.hi() { boat_detail(k, fy) } else if lod == 1 { k.ring(vec3(0.0, fy + 0.07, -0.66), 0.17, 0.05, 16, cream) }
    // colliders: floor, planks laid on the drawn hull (five along, two up, each side), transom, thwarts, motor, fenders. Fenders and the raised leg of the motor go
    // down to the ground: a thin thing at knee height presses walkers into itself instead of stopping them
    k.sb(vec3(0.0, 0.08, 0.25), vec3(1.0, 0.12, 3.2)); k.mir(|k| for w in [0.0f32, 0.10, 0.22, 0.42, 0.70, 1.0].windows(2) { for (u0, u1) in [(0.22f32, 0.58f32), (0.58, 1.0)] {
        let [a, b, c, d] = [(w[0], u0), (w[1], u0), (w[0], u1), (w[1], u1)].map(|(t, u)| hull(t, u, 0.0)); let (along, up) = ((b + d - a - c) * 0.5, (c + d - a - b) * 0.5); let z = along.normalize_or(Vec3::Z); let x = up.cross(z).normalize_or(Vec3::X); let y = z.cross(x);
        k.sbr((a + b + c + d) * 0.25 - x * 0.03, vec3(0.06, up.length() + 0.02, along.length() + 0.02), Quat::from_mat3(&Mat3::from_cols(x, y, z))) } });
    k.sb(vec3(0.0, 0.40, 1.92), vec3(1.24, 0.62, 0.10)); for z in [-1.12, -0.05, 1.05] { k.sb(vec3(0.0, 0.44, z), vec3(1.30 - if z < -1.0 { 0.4 } else { 0.0 }, 0.05, 0.27)) } k.sb(vec3(0.0, 0.86, 2.08), vec3(0.26, 0.34, 0.40)); k.sb(vec3(0.0, 0.31, 2.25), vec3(0.12, 0.62, 0.58));
    for (tt, sg) in FENDERS { let q = hull(tt, 1.0, 0.0); k.sc(vec3((q.x + 0.075) * sg, 0.0, q.z), 0.055, 0.60) }
}
/// Outboard, clamped on the transom and tilted up out of the water. `c` = top of the transom notch.
fn motor(k: &mut K, c: Vec3) {
    k.b(c + vec3(0.0, -0.03, 0.0), vec3(0.20, 0.17, 0.11), 0.015, IRON); if k.hi() { for x in [-0.06, 0.06] { k.rod(c + vec3(x, -0.06, -0.05), c + vec3(x, -0.06, -0.12), 0.012, 6, GALV); k.b(c + vec3(x, -0.06, -0.125), vec3(0.07, 0.018, 0.012), 0.0, GALV) } }
    k.at(t(c.x, c.y + 0.02, c.z + 0.03) * rx(-0.92), |k| {
        // cowl: stout tapered block with a cream waist, powerhead forward of the pivot when tilted
        let cowl = [vec2(-0.15, 0.0), vec2(0.17, 0.0), vec2(0.20, 0.06), vec2(0.17, 0.25), vec2(0.06, 0.30), vec2(-0.12, 0.27), vec2(-0.18, 0.08)]; k.ex(&cowl, 0.25, 0.045, t(0.0, 0.11, 0.06) * ry(-FRAC_PI_2), INK); k.b(vec3(0.0, 0.115, 0.07), vec3(0.235, 0.05, 0.32), 0.012, CREAM); if k.hi() { k.c(vec3(0.0, 0.395, 0.05), 0.045, 0.035, 0.03, 10, 0.008, CORAL); for q in [1.0f32, -1.0] { k.at(t(0.126 * q, 0.26, 0.07) * ry(FRAC_PI_2 * q), |k| { let m = lettering("LUMBRY 6", 0.05, 0.003, 1.3, false); k.put(m, CREAM) }) } }
        k.cone(vec3(0.0, 0.10, 0.06), vec3(0.0, -0.36, 0.06), 0.065, 0.045, 9, IRON); k.b(vec3(0.0, -0.36, 0.09), vec3(0.17, 0.016, 0.26), 0.005, IRON); k.b(vec3(0.0, -0.47, 0.07), vec3(0.035, 0.24, 0.12), 0.01, IRON); k.tube(&[vec3(0.0, -0.50, -0.05), vec3(0.0, -0.50, 0.02), vec3(0.0, -0.50, 0.15), vec3(0.0, -0.50, 0.19)], &[0.012, 0.042, 0.038, 0.026], 8, IRON);
        if k.hi() { k.at(t(0.0, -0.50, 0.20) * rz(0.5), |k| for i in 0..3 { k.at(rz(i as f32 / 3.0 * TAU), |k| k.ex(&[vec2(-0.016, 0.018), vec2(0.016, 0.018), vec2(0.046, 0.062), vec2(0.044, 0.108), vec2(0.012, 0.140), vec2(-0.030, 0.118), vec2(-0.040, 0.070)], 0.011, 0.003, ry(0.5), s(Mat::MetalPainted, 0x8E7650))) }); k.ex(&[vec2(-0.05, 0.0), vec2(0.06, 0.0), vec2(0.03, -0.12), vec2(-0.02, -0.12)], 0.014, 0.0, t(0.0, -0.53, 0.07) * ry(-FRAC_PI_2), IRON);
            // tiller with a ranging-band grip
            k.rod(vec3(0.0, 0.10, -0.08), vec3(0.0, 0.09, -0.30), 0.016, 7, IRON); k.bands(vec3(0.0, 0.09, -0.30), vec3(0.0, 0.085, -0.50), 0.023, 8) }
    });
}
fn boat_detail(k: &mut K, fy: f32) {
    let cream = s(Mat::Fabric, 0xEFE3C6);
    // steamed ribs
    k.mir(|k| for t0 in [0.18, 0.32, 0.46, 0.60, 0.74, 0.88] { let us = [0.04, 0.2, 0.4, 0.62, 0.82, 0.985]; let w = 0.0055; let m = sheet(4, us.len(), |i, j| { let (dt, o) = [(-w, -0.028), (-w, -0.052), (w, -0.052), (w, -0.028)][i]; hull(t0 + dt, us[j], o) }, |_, _| true); let mid: Vec<Vec3> = us.iter().map(|u| hull(t0, *u, -0.04)).collect(); k.put(lengthwise(fin(m, 30.0), &mid), TIMBER_D) });
    // rope coil on the boards, painter run up to the stem ring
    for (y, r) in [(0.045, 0.185), (0.11, 0.165)] { k.ring(vec3(0.04, fy + y, -0.68), r, 0.034, 12, cream) } k.pipe(&[vec3(0.17, fy + 0.11, -0.78), vec3(0.15, 0.40, -0.965), vec3(0.12, 0.482, -1.02), vec3(0.07, 0.482, -1.23), vec3(0.03, 0.66, -1.72), vec3(0.0, 0.90, -2.18)], 0.0, 0.015, 5, cream); k.at(t(0.0, 0.93, -2.20) * rx(FRAC_PI_2), |k| k.ring(Vec3::ZERO, 0.035, 0.009, 8, GALV));
    // oars laid along the thwarts, ranging bands on the looms
    for (x, a, sg) in [(0.24, 0.03, 1.0), (0.37, 0.0, -1.0f32)] { k.at(t(x, 0.485, 0.22) * ry(a), |k| { let (p, q) = (vec3(0.0, 0.0, 1.10 * sg), vec3(0.0, 0.0, -0.80 * sg)); k.rod(p, q, 0.022, 7, TIMBER_G); k.bands(vec3(0.0, 0.0, 0.62 * sg), vec3(0.0, 0.0, 0.92 * sg), 0.026, 6); k.ex(&[vec2(-0.02, 0.0), vec2(0.02, 0.0), vec2(0.062, 0.12), vec2(0.066, 0.42), vec2(0.035, 0.46), vec2(-0.062, 0.46), vec2(-0.062, 0.12)], 0.018, 0.005, t(0.0, 0.0, -0.74 * sg) * rx(-FRAC_PI_2 * sg), CREAM) }) }
    // rowlocks, registration, name
    k.mir(|k| { let q = hull(0.56, 1.0, 0.0); k.b(q + vec3(-0.005, 0.03, 0.0), vec3(0.055, 0.03, 0.16), 0.006, TIMBER_D); k.pipe(&[q + vec3(0.0, 0.12, -0.05), q + vec3(0.0, 0.055, -0.035), q + vec3(0.0, 0.055, 0.035), q + vec3(0.0, 0.12, 0.05)], 0.0, 0.010, 5, GALV) });
    for sg in [1.0, -1.0f32] { k.put(wrap(lettering("SH 41", 0.082, 0.003, 1.4, false), Vec3::X * sg, |v| { let t0 = 0.20 - sg * v.x / 4.1; let sheer = hull(t0, 1.0, 0.0).y; let u = 0.925 + v.y / sheer / 1.6; let q = hull(t0, u, 0.017 * saturate((1.0 - u) / 0.132) + 0.005 + v.z); vec3(q.x * sg, q.y, q.z) }), INK) }
    let z = hull(1.0, 0.72, 0.0).z; for (txt, x) in [("GREY", -0.395), ("SEAL", 0.395)] { k.at(t(0.0, 0.52, z + 0.0215) * rx(0.15) * t(x, 0.03, 0.0), |k| { let m = lettering(txt, 0.085, 0.003, 1.35, false); /* clear of the motor in the middle */ k.put(m, CREAM) }) }
    // two banded fenders hung over the side
    for (t0, sg) in FENDERS { let q = hull(t0, 1.0, 0.0); let x = (q.x + 0.075) * sg; k.bands(vec3(x, 0.50, q.z), vec3(x, 0.22, q.z), 0.052, 8); k.pipe(&[vec3(x, 0.49, q.z), vec3(x, q.y + 0.03, q.z), vec3(x - sg * 0.12, q.y + 0.03, q.z)], 0.0, 0.008, 4, cream) }
    // fish box and bailer
    k.at(t(-0.28, fy + 0.012, 0.50) * ry(0.12), |k| { for z in [-0.17, 0.17] { k.b(vec3(0.0, 0.09, z), vec3(0.42, 0.18, 0.018), 0.0, TIMBER_G) } for x in [-0.20, 0.20] { k.b(vec3(x, 0.09, 0.0), vec3(0.018, 0.18, 0.33), 0.0, TIMBER_G) } k.b(vec3(0.0, 0.012, 0.0), vec3(0.40, 0.02, 0.33), 0.0, TIMBER) }); k.put(two_sided(cyl(0.085, 0.11, 0.17, 10, 0.0, 1)).at(vec3(0.27, fy + 0.012, 0.62)), CORAL);
}

#[cfg(test)]
mod tests {
    use super::*; use pal_preview::*; use pal_core::phys::ray_shape;
    /// Whoever walks up to the boat is stopped by what he sees: from the side, from ahead and from astern, at the height of legs and hips.
    #[test] fn boat_stops_where_it_is_drawn() {
        let q = PROPS.iter().find(|q| q.name == "boat_small").expect("boat_small"); let (l, shapes) = super::super::build(q); let bvh = TriBvh::new(&l[0].0); let (mut n, mut bad, mut worst) = (0, 0, 0.0f32);
        let mut ray = |o: Vec3, d: Vec3| { let s = shapes.iter().filter_map(|s| ray_shape(s, o, d, 8.0)).map(|h| h.0).min_by(f32::total_cmp); let Some(m) = bvh.hit(o, d, 8.0) else { return }; n += 1; let e = s.map_or(9.0, |s| (s - m).abs()); worst = worst.max(e); if e > 0.10 { bad += 1; println!("{e:.2} m at {:?}", o + d * m) } };
        for y in [0.25f32, 0.35, 0.45, 0.55] { for i in 0..35 { let z = -1.75 + i as f32 * 0.10; for e in [-1.0f32, 1.0] { ray(vec3(4.0 * e, y, z), -Vec3::X * e) } } for i in 0..9 { let x = -0.4 + i as f32 * 0.1; ray(vec3(x, y, 5.0), -Vec3::Z); ray(vec3(x, y, -5.0), Vec3::Z) } }
        println!("boat_small: {bad} of {n} rays off by more than 0.10 m, worst {worst:.2} m"); assert!(bad * 50 <= n, "{bad} of {n}, worst {worst}")
    }
    fn made(q: &Prop, lod: usize) -> MeshData { super::super::build(q).0[lod].0.clone() }
    /// What a back-face culling renderer shows: drop triangles facing away, then blend glass over the rest.
    fn culled(m: &MeshData, eye: Vec3, glass: bool) -> MeshData { let mut o = m.clone(); o.idx = m.idx.chunks(3).filter(|c| { let q = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); (q[1] - q[0]).cross(q[2] - q[0]).dot(eye - q[0]) > 0.0 && (glass || m.verts[c[0] as usize].mat != Mat::Glass as u8) }).flatten().copied().collect(); o.compact() }
    /// `NAME=car_sedan LOD=0 cargo test -p pal_props inspect -- --ignored`: shots/pal_props/vehicle_NAME.png, six culled views with see-through glass.
    #[test] #[ignore] fn inspect() {
        let name = std::env::var("NAME").unwrap_or("car_sedan".into()); let lod = std::env::var("LOD").ok().and_then(|x| x.parse().ok()).unwrap_or(0); let q = PROPS.iter().find(|p| p.name == name).expect("name"); let tn = super::super::tints(&name)[0];
        let m = made(q, lod).map(|v| if v.flags & 1 != 0 { for i in 0..3 { v.col[i] = (v.col[i] as u32 * tn[i] as u32 / 255) as u8 } }); let m = m.ry(PI); let (a, b) = m.bounds(); let c = (a + b) * 0.5; let r = (b - a).length() * 0.5;
        let mut o = Image::new(2400, 1300); for (i, (y, p, d)) in [(0.6f32, 0.25f32, 2.2f32), (-1.57, 0.05, 2.2), (3.7, 0.3, 2.2), (0.0, 0.06, 1.7), (3.14, 0.06, 1.7), (-0.45, 0.62, 2.0)].iter().enumerate() { let eye = c + vec3(y.sin() * p.cos(), p.sin(), y.cos() * p.cos()) * r * d; let sh = Shot { eye, target: c, fov_deg: 46.0, size: (800, 650), ..Default::default() };
            let mut im = render(&[culled(&m, eye, false)], &sh); let g = render(&[culled(&m, eye, true)], &sh); for (x, y) in im.px.iter_mut().zip(&g.px) { for j in 0..3 { x[j] = ((x[j] as u32 * 65 + y[j] as u32 * 35) / 100) as u8 } } o.blit(&im, i as u32 % 3 * 800, i as u32 / 3 * 650) }
        o.save_png(format!("{}/../../shots/pal_props/vehicle_{name}.png", env!("CARGO_MANIFEST_DIR"))).unwrap();
    }
    /// From outside, the first surface a ray meets must face the viewer (no inverted sheets, no holes into a shell).
    #[test] fn faces_point_outward() { for q in PROPS { for lod in 0..3 { let m = made(q, lod); let bvh = TriBvh::new(&m); let (a, b) = m.bounds(); let c = (a + b) * 0.5; let mut g = Rng::new(5); let (mut hit, mut bad) = (0, vec![]);
        for _ in 0..6000 { let mut d = g.on_sphere(); d.y = -d.y.abs() * 0.8; let d = d.normalize(); let p = c + (b - a) * 0.5 * vec3(g.range(-1., 1.), g.range(-1., 1.), g.range(-1., 1.)); if let Some((dist, i)) = bvh.hit_tri(p - d * 12.0, d, 40.0) { hit += 1; let t = &m.idx[i as usize * 3..][..3]; let q = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); if (q[1] - q[0]).cross(q[2] - q[0]).dot(d) > 0.0 { bad.push((d, p - d * 12.0 + d * dist, m.verts[t[0] as usize].col)) } } }
        assert!(bad.len() * if lod == 2 { 150 } else { 400 } < hit, "{} lod{lod}: {} of {hit} rays meet a back face, e.g. {:?}", q.name, bad.len(), &bad[..bad.len().min(6)]) } } }
}
