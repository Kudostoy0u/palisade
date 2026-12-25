//! Modelling helper for clutter: a small "pen" that builds the same prop at three detail levels.
//! LOD1/2 drop bevels, lower segment counts and skip parts too small to see, so silhouettes never melt.
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

/// Surface description: material, sRGB tint, flags (bit0 primary tint, bit1 secondary), emissive.
#[derive(Clone, Copy)]
pub struct S { pub m: Mat, pub c: [u8; 3], pub f: u8, pub e: u8 }
pub const fn s(m: Mat, hex: u32) -> S { S { m, c: [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8], f: 0, e: 0 } }
impl S {
    pub const fn tint(mut self) -> S { self.f |= 1; self }
    pub const fn tint2(mut self) -> S { self.f |= 2; self }
    pub const fn glow(mut self, e: u8) -> S { self.e = e; self }
    pub fn k(mut self, k: f32) -> S { self.c = mul_rgb(self.c, k); self }
    pub fn mat(mut self, m: Mat) -> S { self.m = m; self }
}
// Shared palette
pub const TIMBER: S = s(Mat::WoodRough, 0xC29562);
pub const TIMBER_D: S = s(Mat::WoodRough, 0x8C6240);
pub const TIMBER_G: S = s(Mat::WoodRough, 0xB09C84);
pub const STEEL: S = s(Mat::MetalPainted, 0x8D9BA3);
pub const GALV: S = s(Mat::MetalBare, 0xB9C4C6);
pub const DARK: S = s(Mat::MetalPainted, 0x3B4152);
pub const BLACK: S = s(Mat::Rubber, 0x2A2D38);
pub const CHROME: S = s(Mat::MetalBare, 0xD9DEE2);
pub const CONC: S = s(Mat::Concrete, 0xC4BFB4);
pub const CONC_D: S = s(Mat::Concrete, 0x9B968E);
pub const CORAL: S = s(Mat::MetalPainted, 0xEE6345);
pub const AMBER: S = s(Mat::MetalPainted, 0xD9993A);
pub const TEAL: S = s(Mat::MetalPainted, 0x2B9A98);
pub const INK: S = s(Mat::MetalPainted, 0x26345A);
pub const CREAM: S = s(Mat::MetalPainted, 0xE9DDC3);
pub const RUST: S = s(Mat::MetalPainted, 0xA9552F);
pub const OXBLOOD: S = s(Mat::MetalPainted, 0xA8443A);
pub const GLASS: S = s(Mat::Glass, 0x8FC3CF);
pub const GLASS_D: S = s(Mat::Glass, 0x3F5F6E);
/// Near-white paint: takes the instance tint cleanly.
pub const PAINT: S = s(Mat::MetalPainted, 0xF4F1EA).tint();
pub const LAMP: S = s(Mat::Emissive, 0xFFE2A8).glow(70);
pub const TAIL: S = s(Mat::Plastic, 0xD03428);

pub fn t(x: f32, y: f32, z: f32) -> Mat4 { Mat4::from_translation(vec3(x, y, z)) }
pub fn rx(a: f32) -> Mat4 { Mat4::from_rotation_x(a) }
pub fn ry(a: f32) -> Mat4 { Mat4::from_rotation_y(a) }
pub fn rz(a: f32) -> Mat4 { Mat4::from_rotation_z(a) }

/// Chamfered box: 24 verts, 44 tris, face-weighted normals so chamfers read as soft highlights. bevel 0 -> 12 tris.
/// `long_v`: run texture V along the longest axis (wood grain).
pub fn cbox(size: Vec3, bevel: f32, long_v: bool) -> MeshData {
    let h = size * 0.5; let b = bevel.min(h.min_element() * 0.9).max(0.0); let mut m = MeshData::new();
    let long = if size.x >= size.y && size.x >= size.z { 0 } else if size.y >= size.z { 1 } else { 2 };
    let corner = |ax: usize, c: usize| { let sg = vec3(if c & 1 == 0 { -1.0 } else { 1.0 }, if c & 2 == 0 { -1.0 } else { 1.0 }, if c & 4 == 0 { -1.0 } else { 1.0 }); let mut p = sg * (h - b); p[ax] = sg[ax] * h[ax]; p };
    for ax in 0..3 { for c in 0..8 { let p = corner(ax, c); let mut n = Vec3::ZERO; n[ax] = p[ax].signum(); let (u, v) = match ax { 0 => (2, 1), 1 => (0, 2), _ => (0, 1) };
        let (u, v) = if long_v && u == long { (v, u) } else { (u, v) }; m.verts.push(Vertex::new(p, n, vec2(p[u], -p[v]))); } }
    let id = |ax: usize, c: usize| (ax * 8 + c) as u32;
    let MeshData { verts, idx, .. } = &mut m;
    let mut face = |q: &[u32]| { let p: Vec<Vec3> = q.iter().map(|&i| verts[i as usize].p()).collect(); let c = p.iter().sum::<Vec3>() / p.len() as f32; let n = (p[1] - p[0]).cross(p[2] - p[0]); let fl = n.dot(c) < 0.0;
        for i in 1..q.len() - 1 { if fl { idx.extend([q[0], q[i + 1], q[i]]) } else { idx.extend([q[0], q[i], q[i + 1]]) } } };
    for ax in 0..3 { let (u, v) = (1usize << ((ax + 1) % 3), 1usize << ((ax + 2) % 3)); for sd in [0usize, 1 << ax] { face(&[id(ax, sd), id(ax, sd | u), id(ax, sd | u | v), id(ax, sd | v)]) } }
    if b > 0.0 {
        for ax in 0..3 { let (u, v) = ((ax + 1) % 3, (ax + 2) % 3); for k in 0..4usize { let c = ((k & 1) << u) | ((k >> 1) << v); let e = 1 << ax; face(&[id(u, c), id(u, c | e), id(v, c | e), id(v, c)]) } }
        for c in 0..8 { face(&[id(0, c), id(1, c), id(2, c)]) }
    }
    m
}
/// Cylinder/cone along +Y from y=0, bevelled caps with flat normals. `caps` bit0 bottom, bit1 top.
pub fn cyl(r0: f32, r1: f32, h: f32, segs: u32, bevel: f32, caps: u8) -> MeshData {
    let mut m = MeshData::new(); let b = bevel.min(h * 0.45).min(r0.max(r1) * 0.6); let sl = (r0 - r1) / h; let (b0, b1) = (b.min(r0 * 0.9), b.min(r1 * 0.9));
    let mut ring = |r: f32, y: f32, nf: &dyn Fn(f32) -> Vec3, cap: bool| { let o = m.verts.len() as u32; for i in 0..=segs { let a = i as f32 / segs as f32 * TAU; let p = vec3(a.cos() * r, y, a.sin() * r); m.verts.push(Vertex::new(p, nf(a), if cap { vec2(p.x, p.z) } else { vec2(a * r0.max(r1), -y) })) } o };
    let side = |a: f32| vec3(a.cos(), sl, a.sin()); let up = |_: f32| Vec3::Y; let dn = |_: f32| -Vec3::Y;
    let s0 = ring(r0, if caps & 1 > 0 { b0 } else { 0.0 }, &side, false); let s1 = ring(r1, if caps & 2 > 0 { h - b1 } else { h }, &side, false);
    let c0 = if caps & 1 > 0 { Some(ring((r0 - b0).max(1e-4), 0.0, &dn, true)) } else { None }; let c1 = if caps & 2 > 0 { Some(ring((r1 - b1).max(1e-4), h, &up, true)) } else { None };
    let idx = &mut m.idx; let mut band = |lo: u32, hi: u32| for i in 0..segs { let (a, d) = (lo + i, hi + i); idx.extend([a, d, a + 1, a + 1, d, d + 1]) };
    band(s0, s1); if b > 0.0 { if let Some(c) = c0 { band(c, s0) } if let Some(c) = c1 { band(s1, c) } }
    if let Some(c) = c0 { for i in 1..segs - 1 { m.idx.extend([c, c + i, c + i + 1]) } } if let Some(c) = c1 { for i in 1..segs - 1 { m.idx.extend([c, c + i + 1, c + i]) } }
    m
}
/// Parametric surface; outward normal = dP/du x dP/dv. UVs box-projected in metres.
pub fn grid(us: &[f32], vs: &[f32], hard: f32, f: impl Fn(f32, f32) -> Vec3) -> MeshData {
    let mut m = MeshData::new(); let w = us.len() as u32;
    for v in vs { for u in us { m.verts.push(Vertex::new(f(*u, *v), Vec3::Y, Vec2::ZERO)) } }
    for j in 0..vs.len() as u32 - 1 { for i in 0..w - 1 { let a = j * w + i; let q = [a, a + 1, a + w + 1, a + w].map(|i| m.verts[i as usize].p());
        if (q[1] - q[0]).cross(q[2] - q[0]).length_squared() > 1e-14 { m.idx.extend([a, a + 1, a + w + 1]) } if (q[2] - q[0]).cross(q[3] - q[0]).length_squared() > 1e-14 { m.idx.extend([a, a + w + 1, a + w]) } } }
    m.smooth_normals(hard).uv_box()
}
pub fn lin(a: f32, b: f32, n: usize) -> Vec<f32> { (0..=n).map(|i| lerp(a, b, i as f32 / n as f32)).collect() }
/// Append reversed copy so thin sheets are visible from both sides.
pub fn two_sided(m: MeshData) -> MeshData { let mut o = m.clone(); for v in &mut o.verts { let n = -v.n(); v.set_n(n) } for c in o.idx.chunks_mut(3) { c.swap(1, 2) } m.with(o) }
/// Piecewise-linear lookup in a key table sorted by x.
pub fn key(tab: &[(f32, f32)], x: f32) -> f32 { if x <= tab[0].0 { return tab[0].1 } for w in tab.windows(2) { if x <= w[1].0 { return lerp(w[0].1, w[1].1, (x - w[0].0) / (w[1].0 - w[0].0).max(1e-6)) } } tab[tab.len() - 1].1 }
/// Same but eased between keys.
pub fn keys(tab: &[(f32, f32)], x: f32) -> f32 { if x <= tab[0].0 { return tab[0].1 } for w in tab.windows(2) { if x <= w[1].0 { let k = (x - w[0].0) / (w[1].0 - w[0].0).max(1e-6); return lerp(w[0].1, w[1].1, k * k * (3.0 - 2.0 * k)) } } tab[tab.len() - 1].1 }
/// Rounded-corner path: replaces interior corners with small arcs.
pub fn bend(p: &[Vec3], r: f32, n: usize) -> Vec<Vec3> {
    let mut o = vec![p[0]]; for i in 1..p.len() - 1 { let (a, b, c) = (p[i - 1], p[i], p[i + 1]); let (u, w) = ((a - b).normalize_or_zero(), (c - b).normalize_or_zero()); let r = r.min(a.distance(b) * 0.45).min(c.distance(b) * 0.45);
        for k in 0..=n { let q = k as f32 / n as f32; let (s0, s1) = (b + u * r, b + w * r); o.push(s0.lerp(b, q).lerp(b.lerp(s1, q), q)) } } o.push(p[p.len() - 1]); o
}
/// Rectangle outline with the upper -X corner cut at 45 deg (reads upper-right from the front).
pub fn clipped(w: f32, h: f32, c: f32) -> Vec<Vec2> { let (x, y) = (w * 0.5, h * 0.5); vec![vec2(-x, -y), vec2(x, -y), vec2(x, y), vec2(-x + c, y), vec2(-x, y - c)] }
pub fn circle(r: f32, n: usize) -> Vec<Vec2> { (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; vec2(a.cos() * r, a.sin() * r) }).collect() }
/// Rounded rectangle outline (CCW).
pub fn rrect(w: f32, h: f32, r: f32, n: usize) -> Vec<Vec2> { let mut o = vec![]; for (q, (sx, sy)) in [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0f32)].iter().enumerate() { for i in 0..=n { let a = (q as f32 + i as f32 / n as f32) * PI * 0.5; o.push(vec2(sx * (w * 0.5 - r) + a.cos() * r, sy * (h * 0.5 - r) + a.sin() * r)) } } o }

/// Split edges longer than `l` (edge-consistent, so no cracks). Gives baked AO and tone somewhere to live.
pub fn tess(mut m: MeshData, l: f32) -> MeshData {
    let l2 = l * l; for _ in 0..7 { let mut mid: HashMap<(u32, u32), u32> = HashMap::new(); let mut idx = Vec::with_capacity(m.idx.len() * 2); let mut any = false; let old = std::mem::take(&mut m.idx);
        for c in old.chunks(3) { let long = [0, 1, 2].map(|i| { let (a, b) = (c[i], c[(i + 1) % 3]); m.verts[a as usize].p().distance_squared(m.verts[b as usize].p()) > l2 });
            if !long.contains(&true) { idx.extend_from_slice(c); continue } any = true;
            let md: [u32; 3] = std::array::from_fn(|i| { if !long[i] { return u32::MAX } let (a, b) = (c[i], c[(i + 1) % 3]); let k = (a.min(b), a.max(b)); *mid.entry(k).or_insert_with(|| { let (p, q) = (m.verts[a as usize], m.verts[b as usize]); let mut v = p; v.pos = ((p.p() + q.p()) * 0.5).into(); v.set_n(p.n() + q.n()); v.uv = [(p.uv[0] + q.uv[0]) * 0.5, (p.uv[1] + q.uv[1]) * 0.5]; m.verts.push(v); m.verts.len() as u32 - 1 }) });
            match long.iter().filter(|x| **x).count() {
                3 => idx.extend([c[0], md[0], md[2], md[0], c[1], md[1], md[2], md[1], c[2], md[0], md[1], md[2]]),
                1 => { let i = long.iter().position(|x| *x).unwrap_or(0); idx.extend([c[i], md[i], c[(i + 2) % 3], md[i], c[(i + 1) % 3], c[(i + 2) % 3]]) }
                _ => { let i = long.iter().position(|x| !*x).unwrap_or(0); let (a, b, d) = (c[i], c[(i + 1) % 3], c[(i + 2) % 3]); let (p, q) = (md[(i + 1) % 3], md[(i + 2) % 3]); idx.extend([a, b, p, a, p, q, q, p, d]) }
            } }
        m.idx = idx; if !any { break } }
    m
}

const FONT: &[(char, &str)] = &[('A', "00 05 16 36 45 40|03 43"), ('B', "03 33 44 45 36 06 00 30 41 42 33"), ('C', "45 36 16 05 01 10 30 41"), ('D', "00 06 36 45 41 30 00"), ('E', "40 00 06 46|03 33"), ('F', "00 06 46|03 33"), ('G', "45 36 16 05 01 10 30 41 43 23"), ('H', "00 06|40 46|03 43"), ('I', "00 06"), ('J', "46 41 30 10 01"), ('K', "00 06|46 03 40"), ('L', "06 00 40"), ('M', "00 06 23 46 40"), ('N', "00 06 40 46"), ('O', "01 05 16 36 45 41 30 10 01"), ('P', "00 06 36 45 44 33 03"), ('Q', "01 05 16 36 45 41 30 10 01|22 40"), ('R', "00 06 36 45 44 33 03|23 40"), ('S', "45 36 16 05 04 13 33 42 41 30 10 01"), ('T', "06 46|26 20"), ('U', "06 01 10 30 41 46"), ('V', "06 20 46"), ('W', "06 10 23 30 46"), ('X', "00 46|06 40"), ('Y', "06 23 46|23 20"), ('Z', "06 46 00 40"), ('0', "01 05 16 36 45 41 30 10 01"), ('1', "04 26 20|00 40"), ('2', "05 16 36 45 44 00 40"), ('3', "05 16 36 45 44 33 42 41 30 10 01|13 33"), ('4', "36 02 42|30 36"), ('5', "46 06 03 33 42 41 30 00"), ('6', "45 36 16 05 01 10 30 41 42 33 03"), ('7', "06 46 10"), ('8', "13 04 05 16 36 45 44 33 13 02 01 10 30 41 42 33"), ('9', "01 10 30 41 45 36 16 05 04 13 43"), ('-', "13 33"), ('.', "00 01"), ('&', "40 04 05 16 25 24 02 01 10 20 42"), ('>', "01 33 05"), ('<', "31 03 35")];
/// Raised ribbon along a polyline in the XY plane, facing +Z, mitred. Repeat the first point to close it.
pub fn ribbon(p: &[Vec2], w: f32, d: f32, sides: bool) -> MeshData {
    let n = p.len(); let closed = n > 2 && p[0].distance(p[n - 1]) < 1e-4; let mut off = vec![]; let e = |a: usize, b: usize| (p[b] - p[a]).normalize_or_zero().perp();
    for i in 0..n { let (a, b) = if closed && (i == 0 || i == n - 1) { (e(n - 2, n - 1), e(0, 1)) } else if i == 0 { (e(0, 1), e(0, 1)) } else if i == n - 1 { (e(n - 2, n - 1), e(n - 2, n - 1)) } else { (e(i - 1, i), e(i, i + 1)) };
        let m = (a + b).normalize_or(a); off.push(m * (w * 0.5 / m.dot(a).max(0.72))) }
    let mut m = MeshData::new(); let mut quad = |q: [Vec3; 4]| { let nn = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Z); let o = m.verts.len() as u32; for v in q { m.verts.push(Vertex::new(v, nn, vec2(v.x, -v.y))) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) };
    for i in 0..n - 1 { let (l0, r0, l1, r1) = (p[i] + off[i], p[i] - off[i], p[i + 1] + off[i + 1], p[i + 1] - off[i + 1]); quad([r0.extend(d), r1.extend(d), l1.extend(d), l0.extend(d)]);
        if sides { quad([r0.extend(0.0), r1.extend(0.0), r1.extend(d), r0.extend(d)]); quad([l1.extend(0.0), l0.extend(0.0), l0.extend(d), l1.extend(d)]);
            if !closed && i == 0 { quad([l0.extend(0.0), r0.extend(0.0), r0.extend(d), l0.extend(d)]) } if !closed && i == n - 2 { quad([r1.extend(0.0), l1.extend(0.0), l1.extend(d), r1.extend(d)]) } } }
    m
}
/// Block lettering (A-Z 0-9 - . & < >), height `h`, centred on origin, reads from +Z.
pub fn lettering(txt: &str, h: f32, depth: f32, weight: f32, sides: bool) -> MeshData {
    let u = h / 6.0; let mut x = 0.0; let mut m = MeshData::new();
    for ch in txt.chars() { if ch == ' ' { x += 3.0 * u; continue } let Some((_, d)) = FONT.iter().find(|f| f.0 == ch) else { continue }; let mut w = 0.0f32;
        for l in d.split('|') { let p: Vec<Vec2> = l.split(' ').map(|c| { let b = c.as_bytes(); let q = vec2((b[0] - b'0') as f32, (b[1] - b'0') as f32); w = w.max(q.x); vec2(x + q.x * u, q.y * u) }).collect(); m.append(&ribbon(&p, weight * u, depth, sides)); }
        x += (w + 2.0) * u; }
    m.at(vec3(-(x - 2.0 * u) * 0.5, -h * 0.5, 0.0))
}

/// Where a narrow wooden part lies on its texture: squeeze in U, then a shift, that put it on one single board, clear of the edges of that board and, if the part is
/// shorter than the tile, of its butt joint. Without it a seam runs down the middle of pickets, handles and rims. None = wide enough to show several boards.
/// Counts, seeds and the place of the joint are those of pal_textures wood.rs (`planks`, `rough`, `painted`; `Boards::at`).
fn on_one_board(m: &MeshData, mat: Mat, j: f32) -> Option<(f32, Vec2)> {
    let (n, seed) = match mat { Mat::WoodPlanks => (8, 400), Mat::WoodRough => (6, 430), Mat::WoodPainted => (8, 460), _ => return None };
    let (mut lo, mut hi) = (Vec2::MAX, Vec2::MIN); for v in &m.verts { let q = Vec2::from(v.uv); lo = lo.min(q); hi = hi.max(q) }
    let tile = mat.info().tile_m; let wide = tile / n as f32; let (size, mid) = (hi - lo, (lo + hi) * 0.5); if size.x > wide * 1.3 { return None }
    let i = ((j * 97.3).fract() * n as f32) as i32; let joint = -(texture_hash(i, 1, seed) + (i & 1) as f32 * 0.5) * tile; let room = tile - 0.06 - size.y;
    let v = if room > 0.0 { joint + tile * 0.5 + ((j * 41.9).fract() - 0.5) * room } else { (j * 91.7).fract() * 5.0 };
    let squeeze = (0.84 * wide / size.x.max(1e-4)).min(1.0); Some((squeeze, vec2((i as f32 + 0.5) * wide - mid.x * squeeze, v - mid.y)))
}
/// `hf` of pal_textures canvas.rs, which is not a dependency of this crate.
fn texture_hash(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x8da6b343) ^ (y as u32).wrapping_mul(0xd8163841) ^ s.wrapping_mul(0xcb1ab31f);
    h ^= h >> 13; h = h.wrapping_mul(0x5bd1e995); h ^= h >> 15; h = h.wrapping_mul(0x27d4eb2d); ((h ^ (h >> 16)) >> 8) as f32 / 16777216.0
}
/// The pen. `lod` 0 = full detail; `m` accumulates geometry, `shapes` colliders (only LOD0's are kept).
pub struct K { pub lod: u8, pub m: MeshData, pub shapes: Vec<Shape>, r: f32, xf: Vec<Mat4>, n: u32, /// per-part brightness jitter
    pub jit: f32, /// longest edge wanted on broad parts (0 = leave alone); slender beams and rods get 5x that, they gain nothing from it
    pub tl: f32 }
impl K {
    pub fn new(lod: u8, r: f32) -> K { K { lod, m: MeshData::new(), shapes: vec![], r, xf: vec![Mat4::IDENTITY], n: 0, jit: 0.05, tl: 0.0 } }
    /// True at full detail: gate fiddly parts with it.
    pub fn hi(&self) -> bool { self.lod == 0 }
    pub fn segs(&self, n: u32) -> u32 { match self.lod { 0 => n, 1 => (n * 6 / 10).max(5), _ => (n * 4 / 10).max(4) } }
    pub fn bev(&self, b: f32) -> f32 { if self.lod == 0 { b } else { 0.0 } }
    fn top(&self) -> Mat4 { self.xf[self.xf.len() - 1] }
    /// Run `f` in a child frame.
    pub fn at(&mut self, m: Mat4, f: impl FnOnce(&mut K)) { let q = self.top() * m; self.xf.push(q); f(self); self.xf.pop(); }
    /// Build once as is, once mirrored in X (colliders too).
    pub fn mir(&mut self, f: impl Fn(&mut K)) { f(self); self.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), &f) }
    /// Repeat n times around Y.
    pub fn around(&mut self, n: u32, f: impl Fn(&mut K, u32)) { for i in 0..n { self.at(ry(i as f32 / n as f32 * TAU), |k| f(k, i)) } }
    /// Deterministic 0..1 value, advances each call.
    pub fn hash(&mut self) -> f32 { self.n += 1; hash2(self.n as i32, 71, 5) }
    /// Paint and append a raw mesh whose UVs are in metres. Too-small parts vanish at LOD1/2.
    pub fn put(&mut self, m: MeshData, p: S) {
        let j = self.hash(); if m.idx.is_empty() { return }
        if self.lod > 0 { let (a, b) = m.bounds(); let mut e = (b - a).to_array(); e.sort_by(|x, y| y.total_cmp(x)); if (e[0] * e[1]).sqrt() < self.r * if self.lod == 1 { 0.022 } else { 0.075 } { return } }
        let (squeeze, off) = on_one_board(&m, p.m, j).unwrap_or((1.0, vec2(j * 7.3, (j * 91.7).fract() * 5.0))); let kk = 1.0 + (j - 0.5) * 2.0 * self.jit * if p.f != 0 { 0.4 } else { 1.0 };
        let m = m.map(|v| { v.uv[0] = v.uv[0] * squeeze + off.x; v.uv[1] += off.y }).paint(p.m, mul_rgb(p.c, kk)).flag(p.f).emissive(p.e); let x = self.top();
        let m = if self.tl > 0.0 && self.lod < 2 { let l = self.tl * if self.lod == 1 { 2.2 } else { 1.0 }; let (a, b) = m.bounds(); let dg = (b - a).length(); let ar: f32 = m.idx.chunks(3).map(|c| { let [p, q, r] = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); (q - p).cross(r - p).length() * 0.5 }).sum();
            // mean girth: slender beams, rods and cables gain nothing from extra rows of vertices
            tess(m, if ar / dg.max(1e-3) < l * 1.6 || p.m == Mat::Glass { (l * 5.0).max(dg * 0.35) } else { l }) } else { m };
        self.m.append(&m.transform(x));
    }
    /// Append something already painted (cards etc).
    pub fn raw(&mut self, m: MeshData) { let x = self.top(); self.m.append(&m.transform(x)); }
    fn woody(p: S) -> bool { matches!(p.m, Mat::WoodPlanks | Mat::WoodRough | Mat::WoodPainted | Mat::WoodFloor | Mat::Hay) }
    /// Chamfered box by centre and size.
    pub fn b(&mut self, c: Vec3, size: Vec3, bev: f32, p: S) { self.br(c, size, bev, Quat::IDENTITY, p) }
    pub fn br(&mut self, c: Vec3, size: Vec3, bev: f32, q: Quat, p: S) { let m = cbox(size, self.bev(bev), Self::woody(p)); self.put(m.rot(q).at(c), p) }
    /// Box spanning two points: length along a->b, `w` across (horizontal-ish), `h` thick.
    pub fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32, bev: f32, p: S) {
        let d = b - a; let z = d.normalize_or(Vec3::Z); let x = if z.y.abs() > 0.999 { Vec3::X } else { Vec3::Y.cross(z).normalize() }; let y = z.cross(x);
        let m = cbox(vec3(w, h, d.length()), self.bev(bev), Self::woody(p)); self.put(m.transform(Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), ((a + b) * 0.5).extend(1.0))), p)
    }
    /// Soft, properly rounded box (cushions, bodies). segs 2 = 300 tris.
    pub fn rb(&mut self, c: Vec3, size: Vec3, r: f32, segs: u32, p: S) { self.rbr(c, size, r, segs, Quat::IDENTITY, p) }
    pub fn rbr(&mut self, c: Vec3, size: Vec3, r: f32, segs: u32, q: Quat, p: S) { let m = match self.lod { 0 => bbox(size, r, segs), 1 => cbox(size, r * 0.7, false), _ => cbox(size, 0.0, false) }; self.put(m.rot(q).at(c), p) }
    /// Upright cylinder from base centre.
    pub fn c(&mut self, base: Vec3, r0: f32, r1: f32, h: f32, segs: u32, bev: f32, p: S) { let m = cyl(r0, r1, h, self.segs(segs), self.bev(bev), 3); self.put(m.at(base), p) }
    /// Cylinder between two points.
    pub fn rod(&mut self, a: Vec3, b: Vec3, r: f32, segs: u32, p: S) { let d = b - a; let slim = d.length() > r * 14.0; let caps = if self.hi() && r > 0.012 && !(slim && r < 0.08) { 3 } else { 0 }; let m = cyl(r, r, d.length().max(1e-4), self.segs(segs), if r > 0.03 && !slim { self.bev(r * 0.25) } else { 0.0 }, caps); self.put(m.rot(Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y))).at(a), p) }
    pub fn cone(&mut self, a: Vec3, b: Vec3, r0: f32, r1: f32, segs: u32, p: S) { let d = b - a; let m = cyl(r0, r1, d.length(), self.segs(segs), self.bev(r0.min(r1) * 0.25), 3); self.put(m.rot(Quat::from_rotation_arc(Vec3::Y, d.normalize_or(Vec3::Y))).at(a), p) }
    /// Swept pipe with rounded corners.
    pub fn pipe(&mut self, pts: &[Vec3], bendr: f32, r: f32, segs: u32, p: S) { let path = if bendr > 0.0 && self.lod < 2 { bend(pts, bendr, if self.hi() { 4 } else { 1 }) } else { pts.to_vec() }; let m = tube(&path, &[r], self.segs(segs)); self.put(m, p) }
    pub fn tube(&mut self, pts: &[Vec3], radii: &[f32], segs: u32, p: S) { let m = tube(pts, radii, self.segs(segs)); self.put(m, p) }
    /// Surface of revolution, (radius, y) bottom -> top.
    pub fn lathe(&mut self, at: Vec3, prof: &[(f32, f32)], segs: u32, p: S) { let q: Vec<Vec2> = prof.iter().map(|a| vec2(a.0, a.1)).collect(); let m = lathe(&q, self.segs(segs)); self.put(m.at(at), p) }
    /// Extruded XY polygon, thickness along Z, centred.
    pub fn ex(&mut self, poly: &[Vec2], depth: f32, bev: f32, x: Mat4, p: S) { let m = extrude(poly, depth, self.bev(bev)); self.put(m.transform(x), p) }
    pub fn ball(&mut self, c: Vec3, r: f32, segs: u32, p: S) { let m = sphere(r, self.segs(segs).max(6)); self.put(m.at(c), p) }
    /// Half-ellipsoid dome of radius r, height h.
    pub fn dome(&mut self, c: Vec3, r: f32, h: f32, segs: u32, p: S) { let n = if self.hi() { 6 } else { 3 }; let prof: Vec<(f32, f32)> = (0..=n).map(|i| { let a = i as f32 / n as f32 * PI * 0.5; (if i == n { 0.0 } else { a.cos() * r }, a.sin() * h) }).collect(); self.lathe(c, &prof, segs, p) }
    /// Torus around Y.
    pub fn ring(&mut self, c: Vec3, big: f32, r: f32, segs: u32, p: S) { let n = self.segs(segs); let k = if self.hi() { 7 } else { 4 }; let m = grid(&lin(0.0, TAU, n as usize), &lin(0.0, TAU, k), 60.0, |u, v| { let q = big + r * v.cos(); vec3(u.cos() * q, -v.sin() * r, u.sin() * q) }); self.put(m.at(c), p) }
    /// Raised text readable from -Z (the front). Dropped at LOD2.
    pub fn text(&mut self, c: Vec3, txt: &str, h: f32, depth: f32, p: S) { if self.lod > 1 { return } let hi = self.hi(); let m = lettering(txt, h, depth, 1.25, hi).ry(PI).at(c); self.put(m, p) }
    /// Text readable from +Z.
    pub fn text_b(&mut self, c: Vec3, txt: &str, h: f32, depth: f32, p: S) { self.at(t(c.x, c.y, c.z) * ry(PI), |k| k.text(Vec3::ZERO, txt, h, depth, p)) }
    /// Flat raised stripe/pictogram line in XY facing +Z, placed by `x`.
    pub fn line(&mut self, pts: &[Vec2], w: f32, depth: f32, x: Mat4, p: S) { let m = ribbon(pts, w, depth, self.hi()).transform(x); self.put(m, p) }
    // ---- house signatures (docs/ART_BIBLE.md section 1) ----
    /// Ranging band: coral/cream/ink cuffs in 3:1:1 lengths around a post between a and b (r = post radius).
    pub fn bands(&mut self, a: Vec3, b: Vec3, r: f32, segs: u32) { for (f0, f1, p) in [(0.0, 0.6, CORAL), (0.6, 0.8, CREAM), (0.8, 1.0, INK)] { let (p0, p1) = (a.lerp(b, f0), a.lerp(b, f1)); let m = cyl(r, r, p0.distance(p1), self.segs(segs), 0.0, 3); self.put(m.rot(Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y))).at(p0), p) } }
    /// The Palisade mark (four stakes 5:7:4:6 and one rail) as raised geometry facing -Z, height h.
    pub fn mark(&mut self, c: Vec3, h: f32, depth: f32, p: S) { if self.lod > 1 { return } self.at(t(c.x, c.y, c.z) * ry(PI), |k| { let u = h / 7.0; for (i, sh) in [5.0, 7.0, 4.0, 6.0].iter().enumerate() { let x = (i as f32 - 1.5) * 1.7 * u; let (l, r) = if i % 2 == 0 { (sh - 1.0, *sh) } else { (*sh, sh - 1.0) }; let q = [vec2(x - u * 0.5, 0.0), vec2(x + u * 0.5, 0.0), vec2(x + u * 0.5, r * u), vec2(x - u * 0.5, l * u)].map(|v| v - vec2(0.0, h * 0.5)); k.ex(&q, depth, 0.0, t(0.0, 0.0, depth * 0.5), p) } k.b(vec3(0.0, h * -0.1, depth * 0.5), vec3(7.2 * u, u * 0.8, depth * 1.2), 0.0, p) }) }
    /// Sign board w x h with ONE clipped corner (upper outer = -X side, i.e. right-hand when read from the front), optional contrasting rim.
    pub fn board(&mut self, c: Vec3, w: f32, h: f32, d: f32, face: S, rim: Option<S>) { let cl = w.min(h) * 0.22; if let Some(r) = rim { let e = w.min(h) * 0.05; self.ex(&clipped(w + e * 2.0, h + e * 2.0, cl + e), d * 0.8, d * 0.2, t(c.x, c.y, c.z + d * 0.15), r) } self.ex(&clipped(w, h, cl), d, d * 0.2, t(c.x, c.y, c.z), face) }
    /// Small bolt head (LOD0 only).
    pub fn bolt(&mut self, c: Vec3, n: Vec3, r: f32, p: S) { if self.lod > 0 { return } self.put(cyl(r, r * 0.8, r * 0.7, 6, 0.0, 2).rot(Quat::from_rotation_arc(Vec3::Y, n)).at(c), p) }
    // ---- colliders (transformed by the current frame) ----
    pub fn sb(&mut self, c: Vec3, size: Vec3) { self.sbr(c, size, Quat::IDENTITY) }
    pub fn sbr(&mut self, c: Vec3, size: Vec3, q: Quat) { let m = self.top(); let (mut m2, mut q) = (m, q); if m.determinant() < 0.0 { m2 = m * Mat4::from_scale(vec3(-1.0, 1.0, 1.0)); q = Quat::from_xyzw(q.x, -q.y, -q.z, q.w) }
        let (sc, r, _) = m2.to_scale_rotation_translation(); self.shapes.push(Shape::Box { c: m.transform_point3(c), h: size * 0.5 * sc.abs(), rot: (r * q).normalize() }) }
    /// Sloped slab whose TOP surface runs a -> b, width w, thickness th.
    pub fn sramp(&mut self, a: Vec3, b: Vec3, w: f32, th: f32) { let d = b - a; let z = d.normalize(); let x = Vec3::Y.cross(z).normalize(); let y = z.cross(x); let q = Quat::from_mat3(&Mat3::from_cols(x, y, z)); self.sbr((a + b) * 0.5 - y * th * 0.5, vec3(w, th, d.length()), q) }
    /// Vertical cylinder collider from base centre.
    pub fn sc(&mut self, base: Vec3, r: f32, h: f32) { let c = self.top().transform_point3(base); self.shapes.push(Shape::Cyl { c, r, h }) }
}
/// Final treatment: tessellate, painterly tone variation, ground grime, AO.
pub fn finish(m: MeshData, lod: u8, r: f32, tl: f32, ground: bool) -> MeshData {
    let m = match lod { 0 => tess(m, tl), 1 => tess(m, tl * 2.2), _ => m };
    let m = m.map(|v| { let f = Mat::from_u8(v.mat).info().flags; if v.emis > 0 || f & (material::M_GLASS | material::M_CUTOUT) != 0 { return } let p = v.p(); let mut k = 1.0 + 0.09 * fbm3(p * (1.6 / r.max(0.5)).max(0.35), 2, 11); let g = if ground { (1.0 - (p.y / (r * 0.35).clamp(0.12, 1.2)).max(0.0)).max(0.0) } else { 0.0 }; k *= 1.0 - 0.2 * g;
        let c = mul_rgb([v.col[0], v.col[1], v.col[2]], k); let c = if v.flags == 0 { mix_rgb(c, [120, 100, 78], g * 0.25) } else { c }; v.col[..3].copy_from_slice(&c) });
    // AO lives on vertices, so a corner buried in a neighbour would blacken its whole face: lift the floor as vertices get sparser.
    let fl = [0.3f32, 0.6, 0.72][lod.min(2) as usize]; m.bake_ao(match lod { 0 => 40, 1 => 24, _ => 16 }, (r * 0.45).clamp(0.2, 2.2), ground).map(|v| v.col[3] = if v.mat == Mat::Glass as u8 { 255 } else { ((fl + (1.0 - fl) * v.col[3] as f32 / 255.0) * 255.0) as u8 })
}
