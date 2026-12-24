//! Hard-surface kit on top of pal_core::mesh: plates with real holes, auto-bevelled turnings, ring skins,
//! painted wear edges and an AO bake that ignores vertices buried inside other parts.
//! Gun space: x right, y up, f FORWARD (world z = -f). `plate` profiles are drawn in (f, y).
use pal_core::material::Mat;
use pal_core::mesh::*;
use pal_core::math::{fbm3, lerp, saturate, Rng};
use glam::*;
use rayon::prelude::*;
use std::collections::HashMap;
use std::f32::consts::{FRAC_PI_2, TAU};

/// Marker stored in `wind` between construction and `pt()`: vertex belongs to a chamfer (gets the wear colour).
const EDGE: u8 = 1;

pub const fn g(x: f32, y: f32, f: f32) -> Vec3 { Vec3::new(x, y, -f) }

/// Paint scheme entry: material, body colour, edge-wear strength, vertex flags.
#[derive(Clone, Copy)]
pub struct Pt { pub mat: Mat, pub col: u32, pub wear: f32, pub flag: u8, pub emis: u8 }
pub const fn pt(mat: Mat, col: u32, wear: f32) -> Pt { Pt { mat, col, wear, flag: 0, emis: 0 } }
impl Pt {
    /// Primary tint slot (rarity / instance tint). Author the colour near white.
    pub const fn tint(self) -> Pt { Pt { flag: 1, ..self } }
    pub const fn glow(self, e: u8) -> Pt { Pt { emis: e, ..self } }
    pub const fn hue(self, col: u32) -> Pt { Pt { col, ..self } }
}

pub trait Kit: Sized {
    /// Paint a part (once): body colour, lighter chamfers, flags.
    fn pt(self, p: Pt) -> MeshData;
    /// Rotate a +Y turning so that it points forward (-Z).
    fn fwd(self) -> MeshData;
    /// Rotate a +Y turning so that it points to +X.
    fn right(self) -> MeshData;
    /// Move by gun-space (x, y, forward).
    fn go(self, x: f32, y: f32, f: f32) -> MeshData;
    /// Mirror to both sides.
    fn both(self) -> MeshData;
    /// Position warp; normals are recomputed.
    fn warp(self, f: impl Fn(Vec3) -> Vec3) -> MeshData;
}
impl Kit for MeshData {
    fn pt(self, p: Pt) -> MeshData {
        let mut m = self.paint(p.mat, rgb(p.col));
        let hot = mix_rgb(rgb(p.col), [255, 246, 226], p.wear);
        for v in &mut m.verts { if v.wind == EDGE { let k = saturate(0.62 + 1.5 * fbm3(v.p() * 34.0, 2, 5)); v.col[..3].copy_from_slice(&mix_rgb(rgb(p.col), hot, k)); } v.wind = 0; v.flags |= p.flag; v.emis = p.emis; }
        m
    }
    fn fwd(self) -> MeshData { self.rx(-FRAC_PI_2) }
    fn right(self) -> MeshData { self.rz(-FRAC_PI_2) }
    fn go(self, x: f32, y: f32, f: f32) -> MeshData { self.at(g(x, y, f)) }
    fn both(self) -> MeshData { self.mirrored_x() }
    fn warp(mut self, f: impl Fn(Vec3) -> Vec3) -> MeshData { for v in &mut self.verts { v.pos = f(v.p()).into(); } self.smooth_normals(50.0) }
}

/// Accumulates painted parts.
#[derive(Default)]
pub struct Asm(pub MeshData);
impl Asm {
    /// PAL_PARTS=1 prints `line tris` per part: use it to find where a budget goes.
    #[track_caller]
    pub fn add(&mut self, m: MeshData) -> &mut Self { if std::env::var_os("PAL_PARTS").is_some() { let l = std::panic::Location::caller(); eprintln!("part {}:{} {}", l.file().rsplit('/').next().unwrap_or(""), l.line(), m.tris()) } self.0.append(&m); self }
    /// Tessellate, grade and bake. `edge` = max edge length, `ao` = AO reach, both metres.
    pub fn done(self, edge: f32, ao: f32, ground: bool) -> MeshData { bake(grade(tessellate(self.0, edge), 0.12), 48, ao, ground) }
}

fn area(p: &[Vec2]) -> f32 { (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum::<f32>() * 0.5 }
fn volume(m: &MeshData) -> f32 { let c = m.verts.first().map_or(Vec3::ZERO, |v| v.p()); m.idx.chunks(3).map(|t| { let [a, b, d] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p() - c); a.dot(b.cross(d)) }).sum() }
/// Orient a closed part outwards, then compute face-weighted normals (chamfers read as rounded edges).
fn seal(mut m: MeshData, angle: f32) -> MeshData {
    let mut idx = Vec::with_capacity(m.idx.len()); for t in m.idx.chunks(3) { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); if (b - a).cross(c - a).length_squared() > 1e-18 { idx.extend_from_slice(t) } } m.idx = idx;
    if volume(&m) < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } } m.smooth_normals(angle) }

/// `sdf_mesh` for a costly field: asks it only near the surface. The field is first asked in the middle of blocks of 4 cells; where that value is larger
/// than the way to the farthest neighbour of the block (with half as much again in reserve), no surface can pass and the value stands for the whole block.
pub fn field(min: Vec3, max: Vec3, cell: f32, f: impl Fn(Vec3) -> f32 + Sync) -> MeshData {
    let n = (((max - min) / cell).ceil().as_uvec3() + 2) / 4 + 1; let side = cell * 4.0; let far = cell * 3.0 * 1.732 * 1.5; let (nx, ny) = (n.x as usize, n.y as usize);
    let mid: Vec<f32> = (0..nx * ny * n.z as usize).into_par_iter().map(|i| f(min + vec3((i % nx) as f32 + 0.5, (i / nx % ny) as f32 + 0.5, (i / nx / ny) as f32 + 0.5) * side)).collect();
    sdf_mesh(min, max, cell, |p| { let b = (p - min) / side; if b.min_element() >= 0.0 { let b = b.as_uvec3(); if b.cmplt(n).all() { let m = mid[(b.z as usize * ny + b.y as usize) * nx + b.x as usize]; if m.abs() > far { return m } } } f(p) }, |_, _, _| {})
}
static KEPT: std::sync::Mutex<std::collections::BTreeMap<&'static str, MeshData>> = std::sync::Mutex::new(std::collections::BTreeMap::new());
/// A costly piece that several meshes of one gun share: built once, until `forget`. Only for pieces that are always the same.
pub fn kept(name: &'static str, f: impl FnOnce() -> MeshData) -> MeshData {
    if let Some(m) = KEPT.lock().ok().and_then(|k| k.get(name).cloned()) { return m } let m = f(); if let Ok(mut k) = KEPT.lock() { k.insert(name, m.clone()); } m
}
pub fn keep(name: &'static str, m: MeshData) { if let Ok(mut k) = KEPT.lock() { k.insert(name, m); } }
pub fn forget() { if let Ok(mut k) = KEPT.lock() { k.clear() } }
/// Signed distance to a closed outline (negative inside). A field in space asks for the same point of its outlines again for every x, so the last
/// answers of this thread are kept: an entry counts only for the same point and the same outline (place, length, three corners).
pub fn poly(p: Vec2, o: &[Vec2]) -> f32 {
    type Kept = ([u32; 8], usize, f32); thread_local! { static KEPT: std::cell::RefCell<([Kept; 8], usize)> = const { std::cell::RefCell::new(([([0; 8], 0, 0.0); 8], 0)) } }
    let n = o.len(); if n < 3 { return f32::MAX } let (a, b, c) = (o[0], o[n / 2], o[n - 1]);
    let key = [p.x, p.y, a.x, a.y, b.x, b.y, c.x, c.y].map(f32::to_bits); let id = o.as_ptr() as usize ^ n;
    KEPT.with_borrow_mut(|(kept, next)| { if let Some(k) = kept.iter().find(|k| k.1 == id && k.0 == key) { return k.2 } let d = outline(p, o); kept[*next] = (key, id, d); *next = (*next + 1) % kept.len(); d })
}
fn outline(p: Vec2, o: &[Vec2]) -> f32 {
    let mut d = f32::MAX; let mut s = 1.0f32; let n = o.len();
    for i in 0..n { let (a, b) = (o[i], o[(i + n - 1) % n]); let (e, w) = (b - a, p - a); let q = w - e * (w.dot(e) / e.length_squared().max(1e-12)).clamp(0.0, 1.0); d = d.min(q.length_squared()); let c = [p.y >= a.y, p.y < b.y, e.x * w.y > e.y * w.x]; if c == [true; 3] || c == [false; 3] { s = -s } }
    s * d.sqrt()
}
/// Round polygon corners: (x, y, radius). `n` segments per corner.
pub fn rnd(p: &[(f32, f32, f32)], n: u32) -> Vec<Vec2> {
    let k = p.len(); let v = |i: usize| vec2(p[i % k].0, p[i % k].1); let mut o = vec![];
    for i in 0..k { let (a, b, c, r) = (v(i + k - 1), v(i), v(i + 1), p[i].2); let (d0, d1) = ((a - b).normalize_or_zero(), (c - b).normalize_or_zero());
        let half = d0.dot(d1).clamp(-1.0, 1.0).acos() * 0.5;
        if r <= 0.0 || half > 1.55 { o.push(b); continue }
        let t = (r / half.tan()).min(a.distance(b) * 0.48).min(c.distance(b) * 0.48); let (s, e) = (b + d0 * t, b + d1 * t);
        for j in 0..=n { let u = j as f32 / n as f32; o.push(s.lerp(b, u).lerp(b.lerp(e, u), u)); } }
    o
}
pub fn pts(p: &[(f32, f32)]) -> Vec<Vec2> { p.iter().map(|q| vec2(q.0, q.1)).collect() }
/// Rounded rectangle by centre and size.
pub fn rrect(cx: f32, cy: f32, w: f32, h: f32, r: f32, n: u32) -> Vec<Vec2> { let (a, b) = (w * 0.5, h * 0.5); rnd(&[(cx - a, cy - b, r), (cx + a, cy - b, r), (cx + a, cy + b, r), (cx - a, cy + b, r)], n) }
/// Parallelogram slot: rectangle sheared by `sh` along x over its height.
pub fn slot(cx: f32, cy: f32, w: f32, h: f32, sh: f32, r: f32) -> Vec<Vec2> { let (a, b, s) = (w * 0.5, h * 0.5, sh * 0.5); rnd(&[(cx - a - s, cy - b, r), (cx + a - s, cy - b, r), (cx + a + s, cy + b, r), (cx - a + s, cy + b, r)], 2) }
pub fn ngon(cx: f32, cy: f32, r: f32, n: u32, phase: f32) -> Vec<Vec2> { (0..n).map(|i| { let a = (i as f32 + phase) / n as f32 * TAU; vec2(cx + a.cos() * r, cy + a.sin() * r) }).collect() }
/// Knurled disc outline.
pub fn knurl(r0: f32, r1: f32, n: u32) -> Vec<Vec2> { (0..n * 4).map(|i| { let a = (i as f32 + 0.5) / (n * 4) as f32 * TAU; let r = if i % 4 < 2 { r1 } else { r0 }; vec2(a.cos() * r, a.sin() * r) }).collect() }

fn seg_cross(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let e = 1e-7; if a.distance(c) < e || a.distance(d) < e || b.distance(c) < e || b.distance(d) < e { return false }
    let o = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p); (o(a, b, c) > 0.0) != (o(a, b, d) > 0.0) && (o(c, d, a) > 0.0) != (o(c, d, b) > 0.0)
}
/// Ear clipping that tolerates the duplicated vertices of hole bridges (points on an ear's border block it unless they coincide with a corner).
fn ears(p: &[Vec2]) -> Vec<u32> {
    let mut id: Vec<usize> = (0..p.len()).collect(); let mut out = vec![]; let c2 = |a: Vec2, b: Vec2, c: Vec2| (b - a).perp_dot(c - a);
    while id.len() > 3 { let n = id.len(); let mut best: Option<(f32, usize)> = None;
        for eps in [1e-7f32, 0.0, -1e-6] { for i in 0..n { let (a, b, c) = (p[id[(i + n - 1) % n]], p[id[i]], p[id[(i + 1) % n]]); let ar = c2(a, b, c); if ar <= 0.0 { continue } let d = a.distance(c); if best.is_some_and(|x| x.0 <= d) { continue }
                let (ea, eb, ec) = (a.distance(b) * eps, b.distance(c) * eps, d * eps);
                if id.iter().any(|&k| { let q = p[k]; q.distance(a) > 1e-7 && q.distance(b) > 1e-7 && q.distance(c) > 1e-7 && c2(a, b, q) > -ea && c2(b, c, q) > -eb && c2(c, a, q) > -ec }) { continue } best = Some((d, i)); }
            if best.is_some() { break } }
        let i = best.map_or_else(|| (0..n).min_by(|&x, &y| { let w = |i: usize| c2(p[id[(i + n - 1) % n]], p[id[i]], p[id[(i + 1) % n]]).abs(); w(x).total_cmp(&w(y)) }).unwrap_or(0), |b| b.1);
        out.extend([id[(i + n - 1) % n] as u32, id[i] as u32, id[(i + 1) % n] as u32]); id.remove(i); }
    if id.len() == 3 { out.extend(id.iter().map(|&i| i as u32)) } out
}
/// Triangulate a CCW outline with CW holes; loops are indexed consecutively. Edge-flipped towards Delaunay so baked AO interpolates well.
fn tri_holes(loops: &[Vec<Vec2>]) -> Vec<u32> {
    let all: Vec<Vec2> = loops.iter().flatten().copied().collect(); let mut base = vec![0u32]; for l in loops { base.push(base[base.len() - 1] + l.len() as u32) }
    let mut ring: Vec<u32> = (0..loops[0].len() as u32).collect(); let mut left: Vec<usize> = (1..loops.len()).collect();
    while !left.is_empty() {
        let mut best = (f32::MAX, 0usize, 0usize, 0u32);
        for (li, &h) in left.iter().enumerate() { for j in base[h]..base[h + 1] { for (i, &r) in ring.iter().enumerate() { let (a, b) = (all[r as usize], all[j as usize]); let d = a.distance(b); if d >= best.0 { continue }
            let hit = loops.iter().any(|l| (0..l.len()).any(|q| seg_cross(a, b, l[q], l[(q + 1) % l.len()]))); if !hit { best = (d, li, i, j) } } } }
        if best.0 == f32::MAX { break }
        let h = left.remove(best.1); let n = loops[h].len() as u32; let j0 = best.3 - base[h]; let mut ins: Vec<u32> = (0..=n).map(|k| base[h] + (j0 + k) % n).collect(); ins.push(ring[best.2]);
        let at = best.2 + 1; ring.splice(at..at, ins);
    }
    let poly: Vec<Vec2> = ring.iter().map(|&i| all[i as usize]).collect(); let mut t: Vec<u32> = ears(&poly).iter().map(|&i| ring[i as usize]).collect();
    let want: f32 = loops.iter().map(|l| area(l)).sum(); let got: f32 = t.chunks(3).map(|c| (all[c[1] as usize] - all[c[0] as usize]).perp_dot(all[c[2] as usize] - all[c[0] as usize]).abs() * 0.5).sum();
    if cfg!(debug_assertions) && (want - got).abs() > want.abs() * 0.02 + 1e-8 { eprintln!("pal_gear: bad cap triangulation, area {want} vs {got}, outline starts {:?}", &loops[0][..3.min(loops[0].len())]); }
    for _ in 0..12 { let mut flips = 0; let mut em: HashMap<(u32, u32), usize> = HashMap::new(); let n = t.len() / 3; for k in 0..n { for e in 0..3 { em.insert((t[k * 3 + e], t[k * 3 + (e + 1) % 3]), k); } } let mut used = vec![false; n];
        for k in 0..n { for e in 0..3 { if used[k] { break } let (a, b, c) = (t[k * 3 + e], t[k * 3 + (e + 1) % 3], t[k * 3 + (e + 2) % 3]); let Some(&o) = em.get(&(b, a)) else { continue }; if used[o] || o == k { continue }
            let Some(q) = (0..3).find(|&q| t[o * 3 + q] == b) else { continue }; let d = t[o * 3 + (q + 2) % 3]; let v = |i: u32| all[i as usize]; if d == c || v(d).distance(v(c)) < 1e-7 { continue }
            let ang = |p: Vec2, l: Vec2, r: Vec2| (l - p).normalize_or_zero().dot((r - p).normalize_or_zero()).clamp(-1.0, 1.0).acos();
            if ang(v(c), v(a), v(b)) + ang(v(d), v(a), v(b)) <= std::f32::consts::PI + 1e-3 { continue }
            if (v(a) - v(c)).perp_dot(v(d) - v(c)) <= 1e-10 || (v(d) - v(c)).perp_dot(v(b) - v(c)) <= 1e-10 { continue }
            t[k * 3] = c; t[k * 3 + 1] = a; t[k * 3 + 2] = d; t[o * 3] = c; t[o * 3 + 1] = d; t[o * 3 + 2] = b; used[k] = true; used[o] = true; flips += 1; } }
        if flips == 0 { break } }
    t
}
/// Offset a loop to its left by `b`; edges that would invert (corner radius < bevel) collapse onto their neighbours' intersection.
fn inset_loop(p: &[Vec2], b: f32) -> Vec<Vec2> {
    let n = p.len(); let dir: Vec<Vec2> = (0..n).map(|i| (p[(i + 1) % n] - p[i]).normalize_or_zero()).collect(); let mut dead = vec![false; n];
    let meet = |e: usize, f: usize| -> Vec2 { // intersection of offset lines of edges e and f
        let (a, d, c, g) = (p[e] + dir[e].perp() * b, dir[e], p[f] + dir[f].perp() * b, dir[f]); let k = d.perp_dot(g); let v = p[f];
        let q = if k.abs() < 0.02 { c } else { a + d * ((c - a).perp_dot(g) / k) }; let l = q - v; if e + 1 == f || (e == n - 1 && f == 0) { v + l.clamp_length_max(b * 2.5) } else { q } };
    let mut out = vec![Vec2::ZERO; n];
    for _ in 0..n { for i in 0..n { let mut e = (i + n - 1) % n; let mut f = i; while dead[e] && e != f { e = (e + n - 1) % n } while dead[f] && f != e { f = (f + 1) % n } out[i] = meet(e, f); }
        let mut worst = (0.0f32, n); for i in 0..n { if dead[i] { continue } let l = (out[(i + 1) % n] - out[i]).dot(dir[i]); if l < worst.0 - 1e-7 { worst = (l, i) } }
        if worst.1 == n || dead.iter().filter(|d| !**d).count() <= 3 { break } dead[worst.1] = true; }
    out
}
/// Extrude an XY outline with holes along Z (centred), chamfering outline and hole rims on both faces.
pub fn slab(outer: &[Vec2], holes: &[Vec<Vec2>], depth: f32, bevel: f32) -> MeshData {
    let mut loops: Vec<Vec<Vec2>> = vec![outer.to_vec()]; if area(&loops[0]) < 0.0 { loops[0].reverse() } for h in holes { let mut h = h.clone(); if area(&h) > 0.0 { h.reverse() } loops.push(h) }
    for l in &mut loops { l.dedup_by(|a, b| a.distance(*b) < 1e-6); while l.len() > 3 && l[0].distance(l[l.len() - 1]) < 1e-6 { l.pop(); } }
    let b = bevel.min(depth * 0.49).max(0.0); let hz = depth * 0.5;
    let inset: Vec<Vec<Vec2>> = loops.iter().map(|p| inset_loop(p, b)).collect();
    // cap loops drop points that the inset merged
    let cap: Vec<Vec<Vec2>> = if b > 0.0 { inset.iter().map(|l| { let mut c = l.clone(); c.dedup_by(|a, b| a.distance(*b) < 1e-6); while c.len() > 3 && c[0].distance(c[c.len() - 1]) < 1e-6 { c.pop(); } c }).collect() } else { loops.clone() };
    let mut m = MeshData::new(); let caps = &cap; let tri = tri_holes(caps);
    for s in [1.0f32, -1.0] { let o = m.verts.len() as u32; for q in caps.iter().flatten() { m.verts.push(Vertex::new(q.extend(hz * s), Vec3::Z * s, vec2(q.x * s, -q.y))) }
        for t in tri.chunks(3) { if s > 0.0 { m.idx.extend([o + t[0], o + t[1], o + t[2]]) } else { m.idx.extend([o + t[0], o + t[2], o + t[1]]) } } }
    for (p, q) in loops.iter().zip(&inset) { let n = p.len(); let mut l = 0.0;
        let rings: Vec<(&Vec<Vec2>, f32, &Vec<Vec2>, f32, bool)> = if b > 0.0 { vec![(q, hz, p, hz - b, true), (p, hz - b, p, b - hz, false), (p, b - hz, q, -hz, true)] } else { vec![(p, hz, p, -hz, false)] };
        for i in 0..n { let j = (i + 1) % n; let d = p[i].distance(p[j]); for (r0, z0, r1, z1, edge) in &rings { let o = m.verts.len() as u32;
            for (c, z, u) in [(r0[i], *z0, l), (r0[j], *z0, l + d), (r1[j], *z1, l + d), (r1[i], *z1, l)] { let mut v = Vertex::new(c.extend(z), Vec3::Y, vec2(z, u)); v.wind = if *edge { EDGE } else { 0 }; m.verts.push(v) } m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]); } l += d; } }
    seal(m, 50.0)
}
/// Side-profile plate: outline in (forward, y), thickness across x, centred on x = 0.
pub fn plate(outer: &[Vec2], holes: &[Vec<Vec2>], width: f32, bevel: f32) -> MeshData { slab(outer, holes, width, bevel).ry(FRAC_PI_2) }
/// Plan-view plate: outline in (x, forward), thickness along y, centred on y = 0.
pub fn deck(outer: &[Vec2], holes: &[Vec<Vec2>], thick: f32, bevel: f32) -> MeshData { slab(outer, holes, thick, bevel).rx(-FRAC_PI_2) }
/// Box (x, y, z extents) with every edge chamfered: 60 tris.
pub fn block(x: f32, y: f32, z: f32, b: f32) -> MeshData { let b = b.min(x * 0.34).min(y * 0.34).min(z * 0.45); let (a, c) = (x * 0.5, y * 0.5);
    slab(&pts(&[(-a + b, -c), (a - b, -c), (a, -c + b), (a, c - b), (a - b, c), (-a + b, c), (-a, c - b), (-a, -c + b)]), &[], z, b) }
/// Turning about +Y from a hard-cornered (radius, y) profile listed bottom to top along the outside; every corner is bevelled by `bevel`.
pub fn turn(profile: &[(f32, f32)], bevel: f32, segs: u32) -> MeshData {
    let p = pts(profile); let n = p.len(); let mut r: Vec<(Vec2, Vec2, bool)> = vec![]; let mut prev = p[0];
    for i in 1..n { if i == n - 1 { r.push((prev, p[i], false)); break } let (a, b, c) = (p[i - 1], p[i], p[i + 1]); let t = bevel.min(a.distance(b) * 0.45).min(c.distance(b) * 0.45); let (d0, d1) = ((b - a).normalize_or_zero(), (c - b).normalize_or_zero());
        if t < 1e-5 || d0.dot(d1) > 0.95 { r.push((prev, b, false)); prev = b; continue } let (s, e) = (b - d0 * t, b + d1 * t); r.push((prev, s, false)); r.push((s, e, d0.perp_dot(d1) > 0.0)); prev = e; }
    let mut m = MeshData::new(); let mut len = 0.0;
    for (a, b, edge) in r { let d = a.distance(b); if d < 1e-7 { continue } let o = m.verts.len() as u32; let w = segs + 1;
        for (q, l) in [(a, len), (b, len + d)] { for s in 0..=segs { let an = (s % segs) as f32 / segs as f32 * TAU; let mut v = Vertex::new(vec3(an.cos() * q.x, q.y, an.sin() * q.x), Vec3::Y, vec2(s as f32 / segs as f32 * TAU * a.x.max(b.x), -l)); v.wind = if edge { EDGE } else { 0 }; m.verts.push(v) } }
        for i in 0..segs { let k = o + i; if a.x > 1e-6 { m.idx.extend([k, k + w, k + 1]) } if b.x > 1e-6 { m.idx.extend([k + 1, k + w, k + w + 1]) } } len += d; }
    seal(m, 50.0)
}
/// Solid cylinder from y = 0 to h.
pub fn rod(r: f32, h: f32, bevel: f32, segs: u32) -> MeshData { turn(&[(0.0, 0.0), (r, 0.0), (r, h), (0.0, h)], bevel, segs) }
/// Hollow tube with a real bore `depth` deep at the top end.
pub fn bored(r: f32, bore: f32, h: f32, depth: f32, bevel: f32, segs: u32) -> MeshData { turn(&[(0.0, 0.0), (r, 0.0), (r, h), (bore, h), (bore, h - depth), (0.0, h - depth)], bevel, segs) }
/// Skin consecutive closed rings (same point count) into a closed solid with flat end caps.
pub fn skin(rings: &[Vec<Vec3>], angle: f32) -> MeshData {
    let w = rings[0].len() as u32; let mut m = MeshData::new(); let mut l = 0.0; let mid = |r: &Vec<Vec3>| r.iter().copied().sum::<Vec3>() / r.len() as f32;
    for (i, r) in rings.iter().enumerate() { if i > 0 { l += mid(r).distance(mid(&rings[i - 1])).max(r[0].distance(rings[i - 1][0])) } let mut u = 0.0; for s in 0..=w { let p = r[(s % w) as usize]; if s > 0 { u += p.distance(r[(s - 1) as usize]) } m.verts.push(Vertex::new(p, Vec3::Y, vec2(u, l))) } }
    for j in 0..rings.len() as u32 - 1 { for i in 0..w { let a = j * (w + 1) + i; m.idx.extend([a, a + 1, a + w + 2, a, a + w + 2, a + w + 1]); } }
    for (r, flip) in [(&rings[0], true), (&rings[rings.len() - 1], false)] { let c = mid(r); if r.iter().all(|p| p.distance(c) < 1e-6) { continue } let nn = (0..r.len()).map(|i| (r[i] - c).cross(r[(i + 1) % r.len()] - c)).sum::<Vec3>().normalize_or(Vec3::Y); let (ux, uy) = nn.any_orthonormal_pair();
        let o = m.verts.len() as u32; m.verts.push(Vertex::new(c, Vec3::Y, Vec2::ZERO)); for p in r.iter() { let d = *p - c; m.verts.push(Vertex::new(*p, Vec3::Y, vec2(d.dot(ux), d.dot(uy)))) } for i in 0..w { let (a, b) = (o + 1 + i, o + 1 + (i + 1) % w); if flip { m.idx.extend([o, b, a]) } else { m.idx.extend([o, a, b]) } } }
    seal(m, angle)
}
/// Superellipse ring: centre, half-axis vectors, exponent (2 = ellipse, 4+ = squircle).
pub fn ring(c: Vec3, u: Vec3, v: Vec3, e: f32, n: u32) -> Vec<Vec3> { (0..n).map(|i| { let a = (i as f32 + 0.5) / n as f32 * TAU; let (s, k) = a.sin_cos(); let q = |x: f32| x.signum() * x.abs().powf(2.0 / e); c + u * q(k) + v * q(s) }).collect() }
/// Ergonomic grip/limb: stations of (centre, half width x, half depth along `v`), rounded ends.
pub fn grip(st: &[(Vec3, f32, f32)], v: Vec3, e: f32, n: u32) -> MeshData {
    let mut r = vec![]; let k = st.len(); let d0 = (st[0].0 - st[1].0).normalize_or(Vec3::Y); let d1 = (st[k - 1].0 - st[k - 2].0).normalize_or(Vec3::Y);
    let mut push = |c: Vec3, w: f32, d: f32| r.push(ring(c, Vec3::X * w, v.normalize() * d, e, n)); let b0 = st[0].1.min(st[0].2) * 0.35; let b1 = st[k - 1].1.min(st[k - 1].2) * 0.35;
    push(st[0].0 + d0 * b0, st[0].1 - b0, st[0].2 - b0); for s in st { push(s.0, s.1, s.2) } push(st[k - 1].0 + d1 * b1, st[k - 1].1 - b1, st[k - 1].2 - b1); skin(&r, 55.0)
}
/// Socket-head screw facing +Y.
pub fn screw(r: f32) -> MeshData { let mut m = turn(&[(r, -r * 0.5), (r, r * 0.38), (r * 0.52, r * 0.38), (r * 0.42, 0.0), (0.0, 0.0)], 0.0, 8); for v in &mut m.verts { if v.pos[1] > r * 0.3 && vec2(v.pos[0], v.pos[2]).length() > r * 0.8 { v.wind = EDGE } } m }
/// Screws on the +X face at gun-space (y, f), mirrored to both sides.
pub fn screws(x: f32, r: f32, at: &[(f32, f32)]) -> MeshData { let mut m = MeshData::new(); for (y, f) in at { m.append(&screw(r).right().go(x + r * 0.16, *y, *f).both()); } m }
/// Accessory rail: toothed profile along forward from f0 to f1, base at y.
pub fn rail(f0: f32, f1: f32, y: f32, w: f32, h: f32, teeth: u32) -> MeshData {
    let mut p = vec![vec2(f0, y), vec2(f1, y), vec2(f1, y + h)]; let k = (f1 - f0) / teeth as f32; for i in (0..teeth).rev() { let a = f0 + k * i as f32; if i + 1 < teeth { p.push(vec2(a + k, y + h)); } p.push(vec2(a + k * 0.42, y + h)); if i > 0 { p.push(vec2(a + k * 0.42, y + h * 0.5)); p.push(vec2(a, y + h * 0.5)); } }
    p.push(vec2(f0, y + h)); p.dedup_by(|a, b| a.distance(*b) < 1e-6); plate(&p, &[], w, h * 0.18)
}
/// Bank of ribs raised on +X: `n` ribs along forward, sheared; mirrored. Grip texture and cocking serrations.
#[allow(clippy::too_many_arguments)]
pub fn ribs(x: f32, y: f32, f: f32, len: f32, h: f32, n: u32, shear: f32, out: f32) -> MeshData { let mut m = MeshData::new(); let k = len / n as f32; for i in 0..n { let c = f - len * 0.5 + k * (i as f32 + 0.5); let s = slot(c, y, k * 0.52, h, shear, 0.0); m.append(&plate(&s, &[], out * 2.0, out * 0.5).at(vec3(x, 0.0, 0.0)).both()); } m }
pub fn cable(p: &[Vec3], r: f32, segs: u32) -> MeshData { let c = spline(p, 5); tube(&c, &[r], segs) }
/// Catmull-Rom through points.
pub fn spline(p: &[Vec3], sub: u32) -> Vec<Vec3> { let n = p.len(); let at = |i: i32| p[i.clamp(0, n as i32 - 1) as usize]; let mut o = vec![]; for i in 0..n as i32 - 1 { let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2)); for s in 0..sub { let t = s as f32 / sub as f32; o.push(0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)); } } o.push(p[n - 1]); o }

/// Split every edge longer than `max`, conformingly.
pub fn tessellate(mut m: MeshData, max: f32) -> MeshData {
    for _ in 0..5 { let mut mid: HashMap<(u32, u32), u32> = HashMap::new(); let mut out = Vec::with_capacity(m.idx.len() * 2); let mut any = false; let idx = std::mem::take(&mut m.idx);
        for t in idx.chunks(3) { let mut e = [None; 3];
            for k in 0..3 { let (a, b) = (t[k], t[(k + 1) % 3]); if m.verts[a as usize].p().distance(m.verts[b as usize].p()) <= max { continue } any = true;
                e[k] = Some(*mid.entry((a.min(b), a.max(b))).or_insert_with(|| { let (p, q) = (m.verts[a as usize], m.verts[b as usize]); let mut v = p; v.pos = ((p.p() + q.p()) * 0.5).into(); v.set_n(p.n() + q.n()); v.uv = [(p.uv[0] + q.uv[0]) * 0.5, (p.uv[1] + q.uv[1]) * 0.5]; for c in 0..4 { v.col[c] = ((p.col[c] as u16 + q.col[c] as u16) / 2) as u8 } m.verts.push(v); m.verts.len() as u32 - 1 })); }
            let (a, b, c) = (t[0], t[1], t[2]);
            match e { [None, None, None] => out.extend([a, b, c]), [Some(x), Some(y), Some(z)] => out.extend([a, x, z, x, b, y, z, y, c, x, y, z]),
                [Some(x), None, None] => out.extend([a, x, c, x, b, c]), [None, Some(y), None] => out.extend([b, y, a, y, c, a]), [None, None, Some(z)] => out.extend([c, z, b, z, a, b]),
                [Some(x), Some(y), None] => out.extend([x, b, y, a, x, y, a, y, c]), [None, Some(y), Some(z)] => out.extend([y, c, z, b, y, z, b, z, a]), [Some(x), None, Some(z)] => out.extend([a, x, z, x, b, z, b, c, z]) } }
        m.idx = out; if !any { break } }
    m
}
/// AO bake. Vertices buried inside another part would go black and bleed into visible faces, so they borrow from visible neighbours.
pub fn bake(mut m: MeshData, rays: usize, dist: f32, ground: bool) -> MeshData {
    let bvh = TriBvh::new(&m); let mut rng = Rng::new(11); let dirs: Vec<Vec3> = (0..rays).map(|_| rng.on_sphere()).collect();
    let fnrm: Vec<Vec3> = m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (b - a).cross(c - a) }).collect();
    let mut ao: Vec<f32> = m.verts.par_iter().map(|v| { let n = v.n(); let o = v.p() + n * (dist * 0.012); let (mut occ, mut back) = (0.0, 0);
        for d in &dirs { let d = (*d * 0.97 + n).normalize_or(n); let mut t = dist * 1.0001; if let Some((h, id)) = bvh.hit_tri(o, d, dist) { t = h; if fnrm[id as usize].dot(d) > 0.0 { back += 1; } }
            if ground && d.y < -1e-4 { let q = -o.y / d.y; if q > 0.0 { t = t.min(q) } } if t < dist { occ += 1.0 - t / dist * 0.75 } }
        if back * 2 > rays { -1.0 } else { (1.0 - occ / rays as f32).clamp(0.0, 1.0) } }).collect();
    for _ in 0..3 { let mut acc = vec![(0.0f32, 0.0f32); ao.len()]; for t in m.idx.chunks(3) { for k in 0..3 { let i = t[k] as usize; if ao[i] >= 0.0 { continue } for q in 1..3 { let j = t[(k + q) % 3] as usize; if ao[j] >= 0.0 { acc[i].0 += ao[j]; acc[i].1 += 1.0 } } } } for (a, s) in ao.iter_mut().zip(acc) { if *a < 0.0 && s.1 > 0.0 { *a = s.0 / s.1 * 0.8 } } }
    for (v, a) in m.verts.iter_mut().zip(ao) { v.col[3] = (lerp(0.2, 1.0, saturate(if a < 0.0 { 0.35 } else { a * 1.12 })) * 255.0) as u8; } m
}
/// Whole-object painterly grade: cooler/darker belly, warmer top.
pub fn grade(mut m: MeshData, k: f32) -> MeshData { let (a, b) = m.bounds(); for v in &mut m.verts { if v.emis > 0 { continue } let d = 1.0 + 0.09 * fbm3(v.p() * (3.0 / (b - a).length().max(1e-3)), 2, 9); let t = saturate((v.pos[1] - a.y) / (b.y - a.y).max(1e-4)); let s = lerp(1.0 - k, 1.0 + k * 0.4, t) * d; let w = [lerp(0.97, 1.02, t), 1.0, lerp(1.05, 0.97, t)]; for c in 0..3 { v.col[c] = (v.col[c] as f32 * s * w[c]).clamp(0.0, 255.0) as u8 } } m }

/// Colour-clean LOD chain. Every connected part is welded and simplified on its own (so paints never smear into each other) and parts too
/// small to read at the switch distance are dropped. Returns (mesh, max distance); colliders are unaffected.
pub fn part_lods(m: &MeshData) -> Vec<(MeshData, f32)> {
    let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let d2 = (r * 160.0).clamp(60.0, 1600.0); if m.tris() < 300 { return vec![(m.clone(), d2)] }
    // error stays well under a pixel (0.65 mm per metre at 1440p) at each switch distance, with headroom for scoped views
    let (d0, d1) = ((r * 14.0).max(12.0), (r * 40.0).max(35.0)); vec![(m.clone(), d0), (reduce(m, d0 * 0.0012, d0 * 0.0002), d1), (reduce(m, d1 * 0.0009, d1 * 0.00013), d2)]
}
/// Drop parts with a bounding diagonal below `min`; simplify the rest to within `err` metres and rebuild normals.
pub fn reduce(m: &MeshData, min: f32, err: f32) -> MeshData {
    let mut id: HashMap<[i32; 3], u32> = HashMap::new(); let key: Vec<u32> = m.verts.iter().map(|v| { let n = id.len() as u32; *id.entry(v.pos.map(|x| (x * 16384.0).round() as i32)).or_insert(n) }).collect();
    let mut up: Vec<u32> = (0..id.len() as u32).collect(); fn root(up: &mut [u32], mut i: u32) -> u32 { while up[i as usize] != i { up[i as usize] = up[up[i as usize] as usize]; i = up[i as usize] } i }
    for t in m.idx.chunks(3) { let q = root(&mut up, key[t[0] as usize]); for k in 1..3 { let c = root(&mut up, key[t[k] as usize]); up[c as usize] = q } }
    // welded vertices: position, area-weighted colour, everything else from the largest incident face
    let mut acc = vec![([0.0f32; 4], 0.0f32, 0.0f32); id.len()]; let mut w: Vec<Vertex> = vec![Vertex::default(); id.len()];
    for t in m.idx.chunks(3) { let [p, q, r] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let ar = (q - p).cross(r - p).length().max(1e-12); for &i in t { let v = &m.verts[i as usize]; let k = key[i as usize] as usize; for c in 0..4 { acc[k].0[c] += v.col[c] as f32 * ar } acc[k].1 += ar; if ar > acc[k].2 { acc[k].2 = ar; w[k] = *v } } }
    for (v, a) in w.iter_mut().zip(&acc) { if a.1 > 0.0 { for c in 0..4 { v.col[c] = (a.0[c] / a.1) as u8 } } }
    let mut parts: Vec<(u32, Vec<u32>)> = vec![]; let mut slot: HashMap<u32, usize> = HashMap::new();
    for t in m.idx.chunks(3) { let q = root(&mut up, key[t[0] as usize]); let s = *slot.entry(q).or_insert_with(|| { parts.push((q, vec![])); parts.len() - 1 }); let k = [key[t[0] as usize], key[t[1] as usize], key[t[2] as usize]]; if k[0] != k[1] && k[1] != k[2] && k[0] != k[2] { parts[s].1.extend(k) } }
    let done: Vec<MeshData> = parts.par_iter().filter_map(|(_, idx)| { let p = MeshData { verts: w.clone_from_idx(idx), idx: remap(idx), skin: vec![] }; let (a, b) = p.bounds(); let e = b - a; if e.length() < min || p.idx.is_empty() { return None }
        let err = err.min(e.min_element().max(1e-4) * 0.35); let ad = meshopt_adapter(&p)?; let idx = meshopt::simplify(&p.idx, &ad, 3, err / e.max_element(), meshopt::SimplifyOptions::None, None); if idx.len() < 12 { return None }
        Some(MeshData { idx, ..p }.compact().smooth_normals(42.0)) }).collect();
    let mut o = MeshData::new(); for d in &done { o.append(d); } if o.idx.is_empty() { m.clone() } else { o }
}
trait FromIdx { fn clone_from_idx(&self, idx: &[u32]) -> Vec<Vertex>; }
impl FromIdx for Vec<Vertex> { fn clone_from_idx(&self, idx: &[u32]) -> Vec<Vertex> { let mut s: HashMap<u32, ()> = HashMap::new(); idx.iter().filter(|i| s.insert(**i, ()).is_none()).map(|&i| self[i as usize]).collect() } }
fn remap(idx: &[u32]) -> Vec<u32> { let mut s: HashMap<u32, u32> = HashMap::new(); idx.iter().map(|&i| { let n = s.len() as u32; *s.entry(i).or_insert(n) }).collect() }
fn meshopt_adapter(m: &MeshData) -> Option<meshopt::VertexDataAdapter<'_>> { meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&m.verts), std::mem::size_of::<Vertex>(), 0).ok() }
/// Hollow ring about +Y, centred on y = 0.
pub fn hoop(ri: f32, ro: f32, h: f32, bevel: f32, segs: u32) -> MeshData { let c = h * 0.5; turn(&[(ri, -c), (ro, -c), (ro, c), (ri, c), (ri, -c)], bevel.min((ro - ri) * 0.45), segs) }
/// Rectangle by centre and size with ONE clipped corner (the house signature): upper rear corner in side view.
pub fn clip_rect(cx: f32, cy: f32, w: f32, h: f32, cut: f32) -> Vec<Vec2> { let (a, b) = (w * 0.5, h * 0.5); pts(&[(cx - a, cy - b), (cx + a, cy - b), (cx + a, cy + b), (cx - a + cut, cy + b), (cx - a, cy + b - cut)]) }
