//! Plants for the green pots of Lanternmouth's arcades: `pot_citrus` (a dwarf orange tree in layers) and `pot_canna` (broad leaves, orange flowers).
//! Only the plant: origin on the ground in the middle of the pot, stems start at `EARTH`, nothing is wider than 0.65 m or taller than 2.1 m, no collider (the pot has one).
//! Every leaf is drawn from its own random numbers, so the far levels keep a part of the same leaves, only larger: outline and gaps stay where they were.
use super::{crop::OPAQUE, util::*, Entry};
use glam::*;
use pal_core::{math::*, mesh::*, Mat};
use std::f32::consts::TAU;

/// Height at which the stems leave the earth in the pot.
const EARTH: f32 = 0.42;
const TOP: f32 = 2.05;
/// It stands under a roof: the tips move by a finger's width.
const WIND: f32 = 55.0;
/// Where each level ends, in metres.
const REACH: [f32; 3] = [13.0, 40.0, 260.0];

fn sway(y: f32) -> u8 { (WIND * saturate((y - EARTH) / (TOP - EARTH))) as u8 }
fn own(seed: u64, i: usize) -> Rng { Rng::new(seed.wrapping_mul(7919).wrapping_add(i as u64 * 104729)) }
/// True for `k` of `n` things, spread evenly.
fn keep(i: usize, n: usize, k: usize) -> bool { (i + 1) * k / n > i * k / n }

/// Vertex of a leaf or petal: the opaque middle of the leaf card, so it is lit from both sides like all foliage.
fn green(m: &mut MeshData, p: Vec3, n: Vec3, c: Rgb, ao: f32) -> u32 {
    let mut v = Vertex::new(p, n.normalize_or(Vec3::Y), OPAQUE); v.mat = Mat::Leaves as u8; v.col = [c[0], c[1], c[2], (saturate(ao) * 255.0) as u8]; v.wind = sway(p.y);
    m.verts.push(v); m.verts.len() as u32 - 1
}

/// One leaf from `a` along `d`, seen from `n`. `w` = half width, `droop` = how far the tip hangs (share of the length), `c` = blade and midrib.
struct Leaf { a: Vec3, d: Vec3, n: Vec3, l: f32, w: f32, droop: f32, c: [Rgb; 2], ao: f32 }
impl Leaf {
    fn at(&self, t: f32) -> Vec3 { self.a + self.d * self.l * t - Vec3::Y * self.l * self.droop * t * t }
    /// Shortened until tip and corners stay inside the space the arcade leaves.
    fn fit(mut self) -> Leaf { while [0.45f32, 1.0].iter().any(|t| { let q = self.at(*t); vec2(q.x, q.z).length() + if *t < 1.0 { self.w } else { 0.0 } > 0.64 || q.y > 2.12 }) && self.l > 0.02 { self.l *= 0.92; self.w *= 0.96 } self }
    /// `rings` = (place along the leaf, share of the full width). None: a flat kite of two triangles.
    fn build(&self, m: &mut MeshData, rings: &[(f32, f32)]) {
        let s = self.d.cross(self.n).normalize_or(Vec3::X); let up = s.cross(self.d).normalize_or(Vec3::Y); let [blade, rib] = self.c; let base = green(m, self.a, up, mul_rgb(rib, 0.85), self.ao * 0.8);
        if rings.is_empty() {
            let q = self.at(0.45); let e = [green(m, q - s * self.w, up - s * 0.4, blade, self.ao), green(m, q + s * self.w, up + s * 0.4, blade, self.ao), green(m, self.at(1.0), up, blade, self.ao)];
            m.idx.extend([base, e[1], e[0], e[0], e[1], e[2]]); return
        }
        let mut prev: Option<[u32; 3]> = None;
        for (t, w) in rings { // the halves rise from the midrib like a shallow gutter
            let q = self.at(*t); let hw = self.w * w; let lift = up * hw * 0.38; let e = [green(m, q - s * hw + lift, up + s * 0.5, blade, self.ao), green(m, q, up, rib, self.ao), green(m, q + s * hw + lift, up - s * 0.5, blade, self.ao)];
            match prev { None => m.idx.extend([base, e[1], e[0], base, e[2], e[1]]), Some(b) => for i in 0..2 { m.idx.extend([b[i], b[i + 1], e[i + 1], b[i], e[i + 1], e[i]]) } }
            prev = Some(e);
        }
        if let Some(b) = prev { let z = green(m, self.at(1.0), up, mul_rgb(blade, 1.08), self.ao); m.idx.extend([b[0], b[1], z, b[1], b[2], z]) }
    }
}

/// Cluster of leaves cut out of the leaf card, `c` its middle, facing `n`, `hw` half its width. It gives a cushion its body, the single leaves in front of it give the outline.
fn cluster(m: &mut MeshData, c: Vec3, n: Vec3, roll: f32, hw: f32, col: Rgb, ao: f32) {
    let x = Quat::from_axis_angle(n, roll) * n.any_orthonormal_vector(); let y = n.cross(x); let b = m.verts.len() as u32;
    for (u, v) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let mut p = c + (x * u + y * v) * hw - n * hw * 0.22; let out = vec2(p.x, p.z).length() / 0.64; if out > 1.0 { p.x /= out; p.z /= out } p.y = p.y.min(2.12); let i = green(m, p, n + (x * u + y * v) * 0.35, col, ao); m.verts[i as usize].uv = [u * 0.5 + 0.5, v * 0.5 + 0.5] }
    m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
}

/// Stem or branch with `segs` sides, open at the ends.
fn stem(m: &mut MeshData, path: &[Vec3], r: [f32; 2], segs: u32, c: [Rgb; 2]) {
    let n = path.len(); let b = m.verts.len() as u32;
    for (i, p) in path.iter().enumerate() { let t = i as f32 / (n - 1) as f32; let d = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Y); let x = d.any_orthonormal_vector(); let y = d.cross(x);
        for k in 0..segs { let a = k as f32 / segs as f32 * TAU; let o = x * a.cos() + y * a.sin(); let mut v = Vertex::new(*p + o * lerp(r[0], r[1], t), o, vec2(k as f32 * 0.03, p.y)); v.mat = Mat::Flat as u8; let c = mix_rgb(c[0], c[1], t); v.col = [c[0], c[1], c[2], 225]; v.wind = sway(p.y); m.verts.push(v) } }
    for i in 0..n as u32 - 1 { for k in 0..segs { let (p, q) = (b + i * segs + k, b + i * segs + (k + 1) % segs); m.idx.extend([p, q, p + segs, q, q + segs, p + segs]) } }
}

/// Round fruit: `sides` around, one ring between the poles for four sides, two for five, three for more.
fn fruit(m: &mut MeshData, c: Vec3, r: f32, sides: u32, col: Rgb) {
    let wind = sway(c.y); let mut put = |n: Vec3, k: f32| { let mut v = Vertex::new(c + n * r, n, Vec2::ZERO); v.mat = Mat::Flat as u8; let q = mul_rgb(col, k); v.col = [q[0], q[1], q[2], 240]; v.wind = wind; m.verts.push(v); m.verts.len() as u32 - 1 };
    let rings: &[f32] = match sides { 4 => &[0.0], 5 => &[0.5, -0.5], _ => &[0.72, 0.0, -0.72] }; let top = put(Vec3::Y, 0.80); let rows: Vec<Vec<u32>> = rings.iter().map(|y| (0..sides).map(|k| put(hdir(k as f32 / sides as f32 * TAU) * (1.0 - y * y).sqrt() + Vec3::Y * *y, 1.0)).collect()).collect(); let low = put(-Vec3::Y, 0.88);
    for k in 0..sides as usize { let j = (k + 1) % sides as usize; let last = rows.len() - 1; m.idx.extend([top, rows[0][j], rows[0][k], low, rows[last][k], rows[last][j]]); for w in rows.windows(2) { m.idx.extend([w[0][k], w[0][j], w[1][k], w[0][j], w[1][j], w[1][k]]) } }
}

const BARK: [Rgb; 2] = [[112, 92, 72], [98, 108, 62]];

/// Cushions of leaves at the ends of the boughs: middle and radius. Air stays between them, so sky and wall show through.
const CUSHIONS: [(Vec3, f32); 6] = [(vec3(0.03, 1.83, 0.02), 0.22), (vec3(0.33, 1.60, 0.10), 0.22), (vec3(-0.31, 1.56, -0.14), 0.23), (vec3(0.06, 1.36, -0.34), 0.21), (vec3(-0.14, 1.24, 0.33), 0.22), (vec3(0.31, 1.13, -0.14), 0.17)];
/// Fruit: cushion, angle, height in the cushion.
const FRUIT: [(usize, f32, f32); 9] = [(1, 0.9, -0.45), (2, 3.4, -0.40), (4, 1.3, -0.35), (0, 5.2, -0.30), (3, 4.4, -0.45), (1, 5.6, -0.15), (4, 2.6, -0.60), (2, 1.9, -0.55), (0, 2.2, -0.50)];

fn citrus() -> Built {
    let level = |lod: usize| {
        let mut m = MeshData::new(); let fork = [vec3(0.02, 0.98, 0.0), vec3(-0.02, 1.22, -0.02)]; let trunk = [Vec3::Y * EARTH, vec3(0.035, 0.68, 0.015), fork[0], fork[1]];
        if lod < 2 { stem(&mut m, &trunk, [0.036, 0.020], [6, 4][lod], BARK) } else { stem(&mut m, &[trunk[0], trunk[3]], [0.036, 0.024], 3, BARK) }
        for (i, (c, _)) in CUSHIONS.iter().enumerate() { let from = if c.y > 1.45 { fork[1] } else { fork[0] - Vec3::Y * 0.04 * i as f32 }; let mid = from.lerp(*c, 0.5) + (*c - from).with_y(0.0) * 0.14; if lod < 2 { let p = [from, mid, *c]; stem(&mut m, if lod == 0 { &p } else { &p[..2] }, [0.017, 0.006], 3, BARK) } }
        for (k, (c, r)) in CUSHIONS.iter().enumerate() {
            let cards = [11, 9, 6][lod]; for i in 0..cards {
                let mut g = own(907 + k as u64, i); let y = 1.0 - 1.6 * (i as f32 + 0.5) / cards as f32; let d = hdir(i as f32 * 2.39996 + k as f32) * (1.0 - y * y).max(0.0).sqrt() + Vec3::Y * y;
                cluster(&mut m, *c + d * vec3(1.0, 0.75, 1.0) * *r * g.range(0.34, 0.80), (d + Vec3::Y * 0.25 + hdir(g.f() * TAU) * 0.35).normalize(), g.f() * TAU, *r * g.range(0.62, 0.76) * [1.0, 1.08, 1.25][lod], mul_rgb(mix_rgb([60, 104, 50], [104, 156, 66], saturate(0.5 + y * 0.6)), g.range(0.90, 1.08)), lerp(0.62, 1.0, saturate(0.5 + y * 0.6)));
            }
            // single leaves on the outside, seen one by one; a young pale one here and there
            let n = 17; let kept = [17, 7, 0][lod]; for i in 0..n {
                if !keep(i, n, kept) { continue }
                let mut g = own(923 + k as u64, i); let y = 1.0 - 1.7 * (i as f32 + 0.5) / n as f32; let d = hdir(i as f32 * 2.39996 + 0.6 * k as f32) * (1.0 - y * y).max(0.0).sqrt() + Vec3::Y * y; let root = *c + d * vec3(1.0, 0.75, 1.0) * *r * g.range(0.72, 0.92); let dir = (d * 0.7 + hdir(g.f() * TAU) * 0.6 + Vec3::Y * g.range(-0.05, 0.4)).normalize_or(Vec3::Y);
                let young = i % 8 == 3 && y > 0.0; let blade = mul_rgb(if young { [122, 164, 70] } else { mix_rgb([50, 90, 42], [82, 130, 54], saturate(0.5 + y * 0.6)) }, g.range(0.88, 1.10)); let size = [1.0, 1.3, 1.0][lod];
                Leaf { a: root, d: dir, n: d + Vec3::Y * 0.9, l: g.range(0.105, 0.140) * size, w: g.range(0.028, 0.035) * size, droop: g.range(0.10, 0.34), c: [blade, mix_rgb(blade, [178, 204, 120], 0.35)], ao: lerp(0.7, 1.0, saturate(0.5 + y * 0.5)) }.fit().build(&mut m, if lod == 0 { &[(0.28, 0.90), (0.64, 0.84)] } else { &[] });
            }
        }
        for (k, a, y) in &FRUIT[..[9, 7, 4][lod]] { let (c, r) = CUSHIONS[*k]; fruit(&mut m, c + (hdir(*a) * 0.94 + Vec3::Y * *y) * r, [0.043, 0.045, 0.054][lod], [8, 5, 4][lod], mix_rgb([244, 138, 34], [236, 108, 30], (*a * 3.0).sin() * 0.5 + 0.5)) }
        (m, REACH[lod])
    };
    Built { lods: (0..3).map(level).collect(), shapes: vec![] }
}

/// Shoots of the canna: angle, distance from the middle, height, lean outwards, flower or bud.
const SHOOTS: [(f32, f32, f32, f32, bool); 7] = [(0.3, 0.05, 1.98, 0.10, true), (1.4, 0.14, 1.62, 0.20, true), (2.5, 0.12, 1.80, 0.18, true), (3.5, 0.17, 1.34, 0.24, false), (4.3, 0.11, 1.70, 0.17, true), (5.2, 0.16, 1.46, 0.22, false), (6.0, 0.17, 1.22, 0.25, false)];

fn canna() -> Built {
    let level = |lod: usize| {
        let mut m = MeshData::new(); let coat: [Rgb; 2] = [[124, 150, 74], [156, 186, 92]];
        for (k, (a, r, h, lean, open)) in SHOOTS.iter().enumerate() {
            let out = hdir(*a); let at = |t: f32| out * (r + lean * t * t) + Vec3::Y * lerp(EARTH, *h, t); let path: Vec<Vec3> = if lod == 0 { (0..4).map(|i| at(i as f32 / 3.0)).collect() } else { vec![at(0.0), at(1.0)] }; stem(&mut m, &path, [0.017, 0.008], [5, 3, 3][lod], coat);
            let n = 6; let kept = [6, 6, 3][lod];
            for i in 0..n {
                if !keep(i, n, kept) { continue }
                // leaves stand alternately, long and flat at the foot, short and upright near the flower
                let mut g = own(941 + k as u64, i); let t = 0.10 + 0.72 * i as f32 / (n - 1) as f32; let b = *a + if i % 2 == 0 { 0.55 } else { -0.95 } + (k * i) as f32 * 0.37 + g.range(-0.4, 0.4); let rise = lerp(1.35, 2.3, t); let dir = (hdir(b) + Vec3::Y * rise).normalize(); let l = lerp(0.62, 0.38, t) * g.range(0.90, 1.08); let q = g.range(0.88, 1.10); let blade = mul_rgb(mix_rgb([70, 122, 56], [112, 160, 68], t), q);
                Leaf { a: at(t), d: dir, n: Vec3::Y - hdir(b) * 0.6, l, w: l * 0.23 * [1.0, 1.05, 1.25][lod], droop: g.range(0.32, 0.60), c: [blade, mix_rgb(blade, [196, 206, 120], 0.45)], ao: lerp(0.55, 1.0, t.sqrt()) }.fit().build(&mut m, [&[(0.14, 0.60), (0.36, 0.98), (0.60, 0.94), (0.82, 0.58)][..], &[(0.42, 1.0)][..], &[][..]][lod]);
            }
            // flower: broad petals in two storeys, or a slim bud
            let tip = at(1.0); let petals = if *open { [12, 7, 4][lod] } else { [3, 1, 0][lod] };
            for i in 0..petals { let mut g = own(971 + k as u64, i); let low = (i / 4) as f32; let b = i as f32 * 2.2 + *a; let dir = if *open { (hdir(b) * g.range(0.7, 1.0) + Vec3::Y * (1.3 - 0.45 * low)).normalize() } else { (hdir(b) * 0.18 + Vec3::Y).normalize() }; let c = mix_rgb([255, 148, 44], [246, 96, 40], g.f());
                Leaf { a: tip - Vec3::Y * (0.01 + 0.055 * low), d: dir, n: Vec3::Y - hdir(b) * 0.4, l: if *open { g.range(0.115, 0.15) } else { 0.12 } * [1.0, 1.15, 1.5][lod], w: if *open { 0.044 } else { 0.016 } * [1.0, 1.2, 1.6][lod], droop: if *open { 0.35 } else { 0.0 }, c: [c, [255, 190, 84]], ao: 1.0 }.fit().build(&mut m, if lod == 0 { &[(0.38, 0.72), (0.74, 0.96)] } else { &[] }); }
        }
        (m, REACH[lod])
    };
    Built { lods: (0..3).map(level).collect(), shapes: vec![] }
}

pub fn entries() -> Vec<Entry> { vec![("pot_citrus", citrus), ("pot_canna", canna)] }

#[cfg(test)]
mod t {
    use super::*;
    /// What Lanternmouth measured out: the plant fits its pot and the arcade, and costs no more than agreed.
    #[test]
    fn fits_the_pot() {
        for (n, f) in entries() { let b = f(); let tris: Vec<usize> = b.lods.iter().map(|l| l.0.tris()).collect(); println!("{n} {tris:?}"); assert!(b.shapes.is_empty() && tris[0] <= 1700 && tris[1] <= 560 && tris[2] <= 140, "{n} {tris:?}");
            for (m, _) in &b.lods { for v in &m.verts { let p = v.p(); let r = vec2(p.x, p.z).length(); assert!(p.is_finite() && p.y >= EARTH - 0.01 && p.y <= 2.15 && r <= 0.65, "{n} {p}"); assert!(p.y > 0.55 || r < 0.33, "{n} through the rim {p}") } } }
    }
}
