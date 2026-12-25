//! Street and garden props: fences, walls, posts, signs, pumps, play equipment.
//! Tiling pieces run along X at exactly 5 m (picket 2.5 m); posts reach y = -0.5 so they stay planted on slopes.
use super::util::*;
use super::{px, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};
use std::collections::HashMap;

// ---------- shared by street and yard ----------
pub const CREAM_W: S = s(Mat::WoodPainted, 0xEFE4CB);
pub const CORAL_W: S = s(Mat::WoodPainted, 0xEE6345);
pub const INK_W: S = s(Mat::WoodPainted, 0x2C3B62);
pub const ROPE: S = s(Mat::Fabric, 0xD9C391);
pub const MUSTARD: S = s(Mat::MetalPainted, 0xD8A038);
/// Deterministic 0..1 from two integers (stable across LODs, unlike `K::hash`).
pub fn h2(a: i32, b: i32) -> f32 { hash2(a, b, 23) }
/// Symmetric jitter -1..1.
pub fn j2(a: i32, b: i32) -> f32 { h2(a, b) * 2.0 - 1.0 }

/// Convex solid from planar faces (any winding). Face-weighted normals, box UVs per face (grain along Y).
pub fn solid(faces: &[Vec<Vec3>]) -> MeshData {
    let mut m = MeshData::new(); let (mut c, mut n) = (Vec3::ZERO, 0.0); for p in faces.iter().flatten() { c += *p; n += 1.0 } c /= n;
    for f in faces { let nn = (1..f.len() - 1).map(|i| (f[i] - f[0]).cross(f[i + 1] - f[0])).sum::<Vec3>(); let fc = f.iter().sum::<Vec3>() / f.len() as f32; let flip = nn.dot(fc - c) < 0.0; let a = nn.abs(); let o = m.verts.len() as u32;
        for p in f { let uv = if a.y > a.x && a.y > a.z { vec2(p.x, p.z) } else if a.x > a.z { vec2(p.z, -p.y) } else { vec2(p.x, -p.y) }; m.verts.push(Vertex::new(*p, Vec3::Y, uv)) }
        for i in 1..f.len() as u32 - 1 { if flip { m.idx.extend([o, o + i + 1, o + i]) } else { m.idx.extend([o, o + i, o + i + 1]) } } }
    m.smooth_normals(50.0)
}
/// Prism between two matching convex rings. `caps` bit0 first ring, bit1 second.
pub fn prism(a: &[Vec3], b: &[Vec3], caps: u8) -> MeshData { let n = a.len(); let mut f: Vec<Vec<Vec3>> = (0..n).map(|i| { let j = (i + 1) % n; vec![a[i], a[j], b[j], b[i]] }).collect(); if caps & 1 > 0 { f.push(a.to_vec()) } if caps & 2 > 0 { f.push(b.to_vec()) } solid(&f) }
/// Board from y = 0 to `l`: width X, thickness Z, chamfered on the front (-Z). `sh` = rise of the top cut across the width.
pub fn plank(w: f32, l: f32, d: f32, bev: f32, sh: f32, caps: u8) -> MeshData {
    let (x, z) = (w * 0.5, d * 0.5); let b = bev.min(x * 0.8).min(z * 1.6);
    let sec = if b > 0.0 { vec![vec2(-x + b, -z), vec2(x - b, -z), vec2(x, -z + b), vec2(x, z), vec2(-x, z), vec2(-x, -z + b)] } else { vec![vec2(-x, -z), vec2(x, -z), vec2(x, z), vec2(-x, z)] };
    let a: Vec<Vec3> = sec.iter().map(|q| vec3(q.x, 0.0, q.y)).collect(); let t: Vec<Vec3> = sec.iter().map(|q| vec3(q.x, l + sh * q.x / w, q.y)).collect(); prism(&a, &t, caps)
}
/// Board from y = 0 to `l` with extra section rings `e` from both ends, so AO behind posts stays local.
fn plank_cut(w: f32, l: f32, d: f32, bev: f32, e: f32) -> MeshData { plank(w, e, d, bev, 0.0, 1).with(plank(w, l - 2.0 * e, d, bev, 0.0, 0).at(Vec3::Y * e)).with(plank(w, e, d, bev, 0.0, 2).at(Vec3::Y * (l - e))) }
/// Board from a to b whose chamfered face looks along `front`.
pub fn brd(k: &mut K, a: Vec3, b: Vec3, front: Vec3, w: f32, d: f32, bev: f32, sh: f32, p: S) { let m = plank(w, a.distance(b), d, k.bev(bev), sh, 3); lay(k, m, a, b, front, p) }
/// Place a `plank`-style mesh (grain +Y, face -Z) so it runs a -> b facing `front`.
pub fn lay(k: &mut K, m: MeshData, a: Vec3, b: Vec3, front: Vec3, p: S) {
    let y = (b - a).normalize_or(Vec3::Y); let z = -(front - y * front.dot(y)).normalize_or(Vec3::Z); let x = y.cross(z);
    k.put(m.transform(Mat4::from_cols(x.extend(0.0), y.extend(0.0), z.extend(0.0), a.extend(1.0))), p)
}
/// Convex XY outline extruded along Z (centred), chamfered on the front (-Z) and, with `back`, on +Z too.
pub fn slab(poly: &[Vec2], d: f32, bev: f32, back: bool) -> MeshData {
    let n = poly.len(); let mut p = poly.to_vec(); if (0..n).map(|i| p[i].perp_dot(p[(i + 1) % n])).sum::<f32>() < 0.0 { p.reverse() } let z = d * 0.5; let at = |q: &[Vec2], z: f32| -> Vec<Vec3> { q.iter().map(|v| v.extend(z)).collect() };
    if bev <= 0.0 { return prism(&at(&p, -z), &at(&p, z), 3) }
    let ins: Vec<Vec2> = (0..n).map(|i| { let (e0, e1) = ((p[i] - p[(i + n - 1) % n]).normalize_or_zero().perp(), (p[(i + 1) % n] - p[i]).normalize_or_zero().perp()); let m = (e0 + e1).normalize_or(e0); p[i] + m * (bev / m.dot(e0).max(0.4)) }).collect();
    let mut f = vec![at(&ins, -z)]; let mut band = |a: Vec<Vec3>, b: Vec<Vec3>| for i in 0..n { let j = (i + 1) % n; f.push(vec![a[i], a[j], b[j], b[i]]) };
    band(at(&ins, -z), at(&p, -z + bev)); if back { band(at(&p, -z + bev), at(&p, z - bev)); band(at(&p, z - bev), at(&ins, z)); f.push(at(&ins, z)) } else { band(at(&p, -z + bev), at(&p, z)); f.push(at(&p, z)) } solid(&f)
}
/// Chamfered box whose eight corners are each nudged by up to `amt` metres: stones, sacks, hewn timber.
pub fn rough(size: Vec3, bev: f32, amt: f32, seed: i32) -> MeshData {
    let mut m = cbox(size, bev, false); for (i, v) in m.verts.iter_mut().enumerate() { let c = (i % 8) as i32; v.pos = (v.p() + vec3(j2(seed, c), j2(seed, c + 8), j2(seed, c + 16)) * amt).into() } let n = m.idx.len(); let u: Vec<Vertex> = m.idx.iter().map(|i| m.verts[*i as usize]).collect(); m.verts = u; m.idx = (0..n as u32).collect(); m.smooth_normals(58.0)
}
/// Flat ribbons (thin wires, straw, stitching) between point pairs, visible from both sides, facing +-`n`.
pub fn wires(l: &[(Vec3, Vec3)], w: f32, n: Vec3) -> MeshData {
    let mut m = MeshData::new(); for (a, b) in l { let sd = (*b - *a).cross(n).normalize_or(Vec3::X) * w * 0.5; for s in [1.0f32, -1.0] { let o = m.verts.len() as u32; for (p, u) in [(*a - sd, vec2(0.0, 0.0)), (*a + sd, vec2(w, 0.0)), (*b + sd, vec2(w, a.distance(*b))), (*b - sd, vec2(0.0, a.distance(*b)))] { m.verts.push(Vertex::new(p + n * s * 0.0012, (n * s + sd / w * 0.4).normalize(), u)) }
        let q = [o, o + 1, o + 2, o, o + 2, o + 3]; let nn = (sd * 2.0).cross(*b - *a); if (nn.dot(n) > 0.0) == (s > 0.0) { m.idx.extend(q) } else { m.idx.extend([q[0], q[2], q[1], q[3], q[5], q[4]]) } } } m
}
/// Sheet with real thickness: the sheet plus a reversed copy `d` behind it. At a hard bend the vertices of both faces move to one common corner,
/// otherwise the strips of the copy come apart there and daylight shows through.
pub fn thick(m: MeshData, d: f32) -> MeshData {
    let at = |v: &Vertex| v.pos.map(|x| (x * 2000.0).round() as i32);
    let mut sum: HashMap<[i32; 3], Vec3> = HashMap::new(); for v in &m.verts { *sum.entry(at(v)).or_insert(Vec3::ZERO) += v.n() }
    let mut o = m.clone();
    for v in &mut o.verts { let n = v.n(); let mean = sum[&at(v)].normalize_or(n); v.pos = (v.p() - mean * (d / mean.dot(n).max(0.4))).into(); v.set_n(-n) }
    for c in o.idx.chunks_mut(3) { c.swap(1, 2) } m.with(o)
}
/// `n` helical rope turns round a vertical post, rising from `c`.
pub fn turns(k: &mut K, c: Vec3, r: f32, n: f32, rope: f32) { if k.lod == 2 { return } let q = if k.hi() { 9.0 } else { 6.0 }; let m = (n * q).ceil() as i32; let p: Vec<Vec3> = (0..=m).map(|i| { let u = i as f32 / m as f32; let a = u * n * TAU; c + vec3(a.cos() * (r + rope * 0.55), u * n * rope * 2.05, a.sin() * (r + rope * 0.55)) }).collect(); k.tube(&p, &[rope], 5, ROPE) }
/// Flat nail head (4 tris), LOD0 only.
pub fn nail(k: &mut K, c: Vec3, n: Vec3, r: f32, p: S) { if k.lod > 0 { return } let mut m = MeshData::new(); for i in 0..6 { let a = i as f32 / 6.0 * TAU; m.verts.push(Vertex::new(vec3(a.cos() * r, 0.0, a.sin() * r), Vec3::Y, vec2(a.cos() * r, a.sin() * r))) } m.idx = vec![0, 2, 1, 0, 3, 2, 0, 4, 3, 0, 5, 4]; k.put(m.rot(Quat::from_rotation_arc(Vec3::Y, n)).at(c), p) }
/// Leaf clump card centred on `c`, looking along `n`, rolled by `roll`.
pub fn leaf(m: &mut MeshData, c: Vec3, n: Vec3, roll: f32, sz: f32, col: [u8; 3], wind: u8, ao: u8) {
    let u = Quat::from_axis_angle(n, roll) * n.any_orthonormal_vector(); let v = n.cross(u); let o = m.verts.len() as u32; let lit = (n + Vec3::Y * 0.35).normalize();
    for (x, y) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] { let mut q = Vertex::new(c + (u * x + v * y) * sz, (lit + (u * x + v * y) * 0.7).normalize(), vec2(x + 0.5, 0.5 - y)); q.mat = Mat::Leaves as u8; q.col = [col[0], col[1], col[2], ao]; q.wind = wind; m.verts.push(q) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3])
}

// ---------- fences, walls, hedges ----------
fn fence_wood(k: &mut K) {
    k.jit = 0.09; let f = -Vec3::Z; let lo = k.lod == 2;
    // rows of long boards; joints fall on the posts at +-1.25 and on the tile edge
    let rows: [(f32, f32, &[f32]); 5] = [(0.13, 0.215, &[-2.5, 1.25, 2.5]), (0.365, 0.225, &[-2.5, -1.25, 1.25, 2.5]), (0.60, 0.205, &[-2.5, -1.25, 2.5]), (0.83, 0.22, &[-2.5, 1.25, 2.5]), (1.06, 0.20, &[-2.5, -1.25, 2.5])];
    if lo { for (y, h) in [(0.25, 0.45), (0.72, 0.44), (1.06, 0.2)] { brd(k, vec3(-2.5, y, -0.03), vec3(2.5, y, -0.03), f, h, 0.035, 0.0, 0.0, TIMBER) } }
    else { for (r, (y, h, xs)) in rows.iter().enumerate() { for (i, w) in xs.windows(2).enumerate() { let id = (r * 7 + i) as i32; let e = |x: f32, q: i32| if x.abs() > 2.4 { *y } else { y + j2(id, q) * 0.018 }; let new = r == 1 && i == 1;
        let p = if new { s(Mat::WoodRough, 0xE0BC86) } else if h2(id, 9) < 0.3 { TIMBER_G.k(0.98) } else if h2(id, 9) > 0.75 { TIMBER.k(0.9) } else { TIMBER };
        let g = 0.004; let (a, b) = (vec3(w[0] + if w[0] > -2.4 { g } else { 0.0 }, e(w[0], 1), -0.032 - h2(id, 4) * 0.008), vec3(w[1] - if w[1] < 2.4 { g } else { 0.0 }, e(w[1], 2), -0.032 - h2(id, 5) * 0.008)); let (h, l) = (h * (1.05 + j2(id, 3) * 0.03), a.distance(b)); let m = if k.hi() || l > 2.0 { plank_cut(h, l, 0.036, k.bev(0.011), 0.17) } else { plank(h, l, 0.036, 0.0, 0.0, 3) }; lay(k, m, a, b, f, p) } } }
    for (i, x) in [-1.25f32, 1.25].into_iter().enumerate() { let q = i as i32; let ln = j2(q, 40) * 0.02; let top = 1.24 + 0.03 * q as f32;
        k.at(t(x, 0.0, 0.055) * rz(ln), |k| { let m = plank(0.15, top + 0.5, 0.13, k.bev(0.016), 0.05, 2).ry(PI); k.put(m.at(-Vec3::Y * 0.5), TIMBER_D.k(1.12)); // cream-dipped head
            let m = plank(0.158, 0.13, 0.138, k.bev(0.016), 0.05, 2).ry(PI); k.put(m.at(Vec3::Y * (top - 0.125)), CREAM_W) });
        if !lo { k.at(t(x, 0.0, -0.066) * rz(-ln * 0.7), |k| { let m = plank(0.115, 1.17, 0.032, k.bev(0.01), 0.03, 3); k.put(m.at(Vec3::Y * 0.02), TIMBER_D.k(1.2)); for y in [0.14, 0.36, 0.6, 0.83, 1.06] { k.bolt(vec3(0.0, y, -0.016), f, 0.017, DARK) } }) } }
    // one repair: a short diagonal batten on the back
    if !lo { brd(k, vec3(-0.75, 0.16, 0.008), vec3(0.45, 1.05, 0.008), Vec3::Z, 0.12, 0.03, 0.01, 0.0, s(Mat::WoodRough, 0xD8B07A)) }
    k.sb(vec3(0.0, 0.35, 0.0), vec3(5.0, 1.7, 0.16));
}
fn fence_picket(k: &mut K) {
    k.jit = 0.035; let n = if k.lod == 2 { 6 } else { 13 }; let p = 2.5 / n as f32; let w = p * 0.62; let rise = [0.0f32, 0.085, -0.04, 0.045]; // Palisade rhythm 5:7:4:6
    for i in 0..n { let x = -1.25 + (i as f32 + 0.5) * p; let h = 0.86 + rise[i as usize % 4]; let (l, r) = if i % 2 == 0 { (h - w * 0.62, h) } else { (h, h - w * 0.62) }; let u = w * 0.5; let y0 = 0.05 + h2(i, 3) * 0.02;
        let q = if i % 2 == 0 { vec![vec2(-u, y0), vec2(u, y0), vec2(u, r), vec2(u * 0.35, r), vec2(-u, l)] } else { vec![vec2(-u, y0), vec2(u, y0), vec2(u, r), vec2(-u * 0.35, l), vec2(-u, l)] };
        let m = slab(&q, 0.026, k.bev(0.008), false).rz(j2(i, 5) * 0.022); k.put(m.at(vec3(x, 0.0, -0.026)), if i == 4 { CREAM_W.k(0.9) } else { CREAM_W }) }
    for y in [0.24f32, 0.66] { brd(k, vec3(-1.25, y, 0.01), vec3(1.25, y, 0.01), Vec3::Z, 0.085, 0.045, 0.01, 0.0, CREAM_W.k(0.93)) }
    k.at(t(0.0, 0.0, 0.075), |k| { let b = k.bev(0.012); let m = plank(0.115, 1.45, 0.105, b, 0.0, 0).ry(PI); k.put(m.at(-Vec3::Y * 0.5), CREAM_W); let m = plank(0.15, 0.035, 0.14, b, 0.0, 3).ry(PI); k.put(m.at(Vec3::Y * 0.945), CREAM_W);
        let q = 0.0575; let m = prism(&[vec3(-q, 0.0, -q), vec3(q, 0.0, -q), vec3(q, 0.0, q), vec3(-q, 0.0, q)], &[vec3(-q, 0.03, -q), vec3(q, 0.09, -q), vec3(q, 0.09, q), vec3(-q, 0.03, q)], 2); k.put(m.at(Vec3::Y * 0.98), CORAL_W) });
    k.sb(vec3(0.0, 0.22, 0.0), vec3(2.5, 1.44, 0.12));
}
fn fence_chain(k: &mut K) {
    let (x1, y0, y1) = (2.455f32, 0.12f32, 2.12f32); let (pitch, w) = match k.lod { 0 => (0.2, 0.011), 1 => (0.4, 0.02), _ => (0.8, 0.036) }; let mut l = vec![]; let h = y1 - y0;
    // two families of straight 45-degree wires, slightly apart so they read as woven
    let n = ((2.0 * x1 + h) / pitch).ceil() as i32; for d in 0..2 { for i in 0..n { let c = -x1 - h + (i as f32 + 0.5) * pitch; let (a, b) = ((-x1 - c).max(0.0), (x1 - c).min(h)); if b - a < 0.02 { continue } let sx = if d == 0 { 1.0 } else { -1.0 }; let z = (d as f32 - 0.5) * 0.012; l.push((vec3(sx * (c + a), y0 + a, z), vec3(sx * (c + b), y0 + b, z))) } }
    k.put(wires(&l, w, Vec3::Z), s(Mat::MetalBare, 0xAEBBC0));
    let g = s(Mat::MetalPainted, 0x7D929C); let r = 0.036;
    for x in [-x1, x1] { k.rod(vec3(x, -0.5, 0.0), vec3(x, 2.2, 0.0), r + 0.006, 8, g); k.dome(vec3(x, 2.2, 0.0), r + 0.012, 0.04, 8, INK) }
    k.rod(vec3(0.0, -0.5, 0.045), vec3(0.0, y1, 0.045), r * 0.85, 7, g);
    for y in [y0, y1] { k.rod(vec3(-x1, y, 0.0), vec3(x1, y, 0.0), r * 0.8, 7, g) } k.rod(vec3(-x1, 1.12, 0.022), vec3(x1, 1.12, 0.022), 0.014, 5, g);
    if k.hi() { for x in [-x1, x1] { for y in [0.35, 1.12, 1.9] { k.c(vec3(x, y - 0.03, 0.0), r + 0.018, r + 0.018, 0.06, 7, 0.0, GALV) } } for x in [-1.6f32, -0.8, 0.8, 1.6] { k.b(vec3(x, y1, 0.0), vec3(0.03, 0.075, 0.075), 0.0, GALV) } }
    // enamel lot plate wired to the mesh, one clipped corner
    if k.lod < 2 { let m = slab(&clipped(0.56, 0.36, 0.085), 0.02, k.bev(0.005), false); k.put(m.at(vec3(1.25, 1.5, -0.03)), CORAL); k.text(vec3(1.25, 1.5, -0.041), "K 7", 0.17, 0.006, CREAM) }
    k.sb(vec3(0.0, 0.85, 0.0), vec3(5.0, 2.7, 0.1));
}
fn hedge(k: &mut K) {
    // lumpy opaque core, then leaf cards over it
    let sz = |x: f32, y: f32| { let e = 1.0 - 0.10 * (x * 2.1 + 0.6).sin().abs(); let r = smoothstep(1.32, 0.95, y) * 0.35 + 0.65; (0.36 * e * r * lerp(1.06, 0.94, y / 1.3), 1.0 + 0.05 * (x * 1.7).sin() + 0.03 * (x * 4.3 + 1.0).cos()) };
    let nx = match k.lod { 0 => 10, 1 => 6, _ => 3 }; let prof: &[(f32, f32)] = &[(0.86, 0.0), (1.0, 0.35), (0.94, 0.80), (0.62, 1.02), (0.0, 1.08), (-0.62, 1.02), (-0.94, 0.80), (-1.0, 0.35), (-0.86, 0.0)];
    // The core stays inside the leaves, ends included; its light green comes out dark, because the leaves shade it in the bake.
    let us = lin(2.26, -2.26, nx); let vs = lin(0.0, 8.0, if k.lod == 2 { 4 } else { 8 }); let m = grid(&us, &vs, 80.0, |x, v| { let (a, b) = prof[v as usize]; let (d, h) = sz(x, b); vec3(x, b * h - if b == 0.0 { 0.25 } else { 0.0 }, -a * d) });
    let m = m.map(|v| { let g = saturate(v.pos[1] / 1.2); let c = mix_rgb([84, 134, 60], [112, 164, 70], g); v.col[..3].copy_from_slice(&c) }); let cols: Vec<[u8; 4]> = m.verts.iter().map(|v| v.col).collect(); let mut m = m.paint(Mat::Flat, [255; 3]); for (v, c) in m.verts.iter_mut().zip(cols) { v.col = c } k.raw(m);
    for x in [-1.0f32, 1.0] { let m = solid(&[vec![vec3(x * 2.26, -0.2, -0.30), vec3(x * 2.26, 0.80, -0.32), vec3(x * 2.26, 1.0, -0.2), vec3(x * 2.26, 1.0, 0.2), vec3(x * 2.26, 0.80, 0.32), vec3(x * 2.26, -0.2, 0.30)], vec![vec3(0.0, 0.0, 0.0); 3]]); k.put(m, s(Mat::Flat, 0x62983F)) }
    let (nx, s0) = match k.lod { 0 => (20, 0.64f32), 1 => (8, 0.98), _ => (4, 1.5) }; let mut m = MeshData::new(); let mut id = 0;
    let tone = |id: i32, lit: f32| mix_rgb(mix_rgb([74, 122, 52], [142, 188, 72], saturate(lit)), [172, 190, 78], (h2(id, 7) - 0.72).max(0.0) * 1.4);
    // faces: rows up each side, two on top, a few on the ends
    let rows: &[(f32, f32, f32)] = if k.lod == 2 { &[(1.0, 0.55, 0.1), (-1.0, 0.55, 0.1), (0.0, 1.17, 1.0)] } else if k.lod == 0 { &[(1.0, 0.22, -0.1), (1.0, 0.58, 0.08), (1.0, 0.94, 0.4), (-1.0, 0.22, -0.1), (-1.0, 0.58, 0.08), (-1.0, 0.94, 0.4), (0.5, 1.2, 1.2), (-0.5, 1.2, 1.2), (1.0, 1.10, 0.85), (-1.0, 1.10, 0.85)] } else { &[(1.0, 0.22, -0.1), (1.0, 0.58, 0.08), (1.0, 0.94, 0.4), (-1.0, 0.22, -0.1), (-1.0, 0.58, 0.08), (-1.0, 0.94, 0.4), (0.5, 1.2, 1.2), (-0.5, 1.2, 1.2)] };
    for (r, (sd, y, up)) in rows.iter().enumerate() { for i in 0..nx { id += 1; let x = -2.5 + (i as f32 + 0.5 + j2(id, 1) * 0.35 + if r % 2 == 0 { 0.2 } else { -0.2 }) * 5.0 / nx as f32; let x = x.clamp(-2.26, 2.26); let y = y + j2(id, 2) * 0.09; let (d, h) = sz(x, y); let top = *up > 1.0;
        let n = vec3(j2(id, 3) * 0.45, up + j2(id, 4) * 0.35, sd * if top { 0.5 } else { 1.0 } + j2(id, 5) * 0.2).normalize(); let c = vec3(x, y * h, sd * if top { 0.2 } else { d + 0.04 }); let q = s0 * (0.85 + 0.35 * h2(id, 6));
        leaf(&mut m, c, n, h2(id, 8) * TAU, q, tone(id, y * 0.55 + up * 0.28 + j2(id, 10) * 0.18), (20.0 + 50.0 * y) as u8, (255.0 * (0.62 + 0.3 * saturate(y))) as u8); } }
    // both ends: rows of leaves on a rounded face, so a hedge that stops at a gate is closed; in a row they vanish inside the neighbour
    let (rows, cols, q0) = match k.lod { 0 => (5, 3, 0.52f32), 1 => (3, 2, 0.74), _ => (1, 1, 1.25) };
    for e in [-1.0f32, 1.0] { for i in 0..rows * cols { id += 1; let (v, w) = (((i / cols) as f32 + 0.5) / rows as f32, if cols == 1 { 0.0 } else { (i % cols) as f32 / (cols - 1) as f32 * 2.0 - 1.0 }); let y = 0.06 + 1.12 * v + j2(id, 2) * 0.06;
        let x = 2.30 + 0.12 * (1.0 - w * w * 0.8) * (1.0 - 0.5 * v * v) + j2(id, 5) * 0.03; leaf(&mut m, vec3(e * x, y, w * (0.27 - 0.08 * v) + j2(id, 1) * 0.05), vec3(e, 0.1 + 0.75 * v * v + j2(id, 3) * 0.2, w * 0.6 + j2(id, 4) * 0.3).normalize(), h2(id, 8) * TAU, q0 * (0.9 + 0.25 * h2(id, 6)), tone(id, y * 0.55 + 0.1 + j2(id, 10) * 0.18), (20.0 + 50.0 * y) as u8, (255.0 * (0.62 + 0.3 * saturate(y))) as u8) } }
    // stray shoots combed downwind
    if k.lod < 2 { for i in 0..if k.hi() { 16 } else { 5 } { id += 1; let x = -2.2 + 4.4 * h2(id, 1); let sz = 0.26 + 0.2 * h2(id, 2); let b = vec3(x, 1.2 + sz * 0.3, j2(id, 3) * 0.2); leaf(&mut m, b, vec3(j2(id, 4), 0.35, if i % 2 == 0 { 1.0 } else { -1.0 }).normalize(), h2(id, 5) * TAU, sz, tone(id, 1.15), 110, 245) } }
    k.raw(m); k.sb(vec3(0.0, 0.45, 0.0), vec3(5.0, 1.5, 0.8));
}
/// Stones out of the fields, bleached by the sun. Neutral `Concrete`, because `Rock` brings the violet of the cliffs along and a wall then looks like crystal.
const FIELD_STONE: [S; 6] = [s(Mat::Concrete, 0xC9BCA2), s(Mat::Concrete, 0xB6A88F), s(Mat::Concrete, 0xD6CBB4), s(Mat::Concrete, 0xA39884), s(Mat::Concrete, 0xBFB5A3), s(Mat::Concrete, 0xAEA583)];
pub fn field_stone(id: i32) -> S { FIELD_STONE[(h2(id, 31) * 5.99) as usize] }
/// How far the courses of a wall reach past its 5 m, by turns left and right: neighbours lock into each other instead of meeting in a straight joint.
pub const TOOTH: f32 = 0.07;
/// Dry stone field wall, top at 1.25 m: hides a crouching player and gives cover from the shoulders down to a standing one; a jump clears it.
/// Flat stones in courses, big ones below, each wall (`seed`) laid differently; all share size, teeth and collider.
fn field_wall(k: &mut K, seed: i32) {
    k.jit = 0.07;
    if k.lod == 2 { for (y, h) in [(-0.25f32, 0.5f32), (0.545, 1.09)] { k.b(vec3(0.0, y, 0.0), vec3(5.0, h, 0.5), 0.0, s(Mat::Concrete, 0xA99D87)) } for i in 0..4 { k.put(rough(vec3(1.25, 0.16, 0.5), 0.0, 0.004, i + 60).at(vec3(-1.875 + 1.25 * i as f32, 1.17, 0.0)), field_stone(i + 9 + seed)) } return }
    k.b(vec3(0.0, 0.29, 0.0), vec3(4.84, 1.56, 0.30), 0.0, FIELD_CORE); field_courses(k, seed, |_| true);
    k.sb(vec3(0.0, 0.375, 0.0), vec3(5.0, 1.75, 0.5));
}
/// Behind the joints of a field wall: earth and small stones in shadow.
pub const FIELD_CORE: S = s(Mat::Concrete, 0x665D4F);
/// The stones of a field wall, course by course and then the caps, for a panel from x -2.5 to 2.5. `stands` says by its middle which stone is still there, so that
/// a broken wall is the same wall with stones missing (region_farm.rs, `wall_stone_end`).
pub fn field_courses(k: &mut K, seed: i32, stands: impl Fn(Vec2) -> bool) {
    let mut id = seed * 400;
    // one course: (bottom, height, depth, shift, mean length of a stone)
    let mut course = |k: &mut K, y0: f32, h: f32, depth: f32, shift: f32, mean: f32| { let (mut x, end) = (-2.5 + shift, 2.5 + shift);
        while x < end - 1e-3 { id += 1; let mut l = mean * (0.62 + 0.80 * h2(id, 1)); if end - x - l < mean * 0.5 { l = end - x } if !stands(vec2(x + l * 0.5, y0 + h * 0.5)) { x += l; continue }
            let two = h > 0.19 && h2(id, 2) > 0.80; let parts: &[(f32, f32)] = if two { &[(0.0, 0.54), (0.54, 0.46)] } else { &[(0.0, 1.0)] };
            for (i, (a, part)) in parts.iter().enumerate() { let q = id * 3 + i as i32; let size = vec3(l - 0.012, h * part - 0.010, depth + 0.035 * j2(q, 3));
                let (lo, hi) = (-2.5 + shift - x - l * 0.5, end - x - l * 0.5); let m = rough(size, k.bev(0.030), 0.016, q).rz(j2(q, 4) * 0.022).map(|v| v.pos[0] = v.pos[0].clamp(lo, hi));
                k.put(m.at(vec3(x + l * 0.5, y0 + h * (a + part * 0.5), j2(q, 5) * 0.018)), field_stone(q).k(if y0 > 1.0 { 0.86 } else { 0.95 })) }
            x += l } };
    for (r, (y0, h, depth, mean)) in [(-0.50f32, 0.42f32, 0.56f32, 0.72f32), (-0.08, 0.31, 0.55, 0.60), (0.23, 0.26, 0.53, 0.52), (0.49, 0.22, 0.51, 0.46), (0.71, 0.20, 0.49, 0.44), (0.91, 0.18, 0.47, 0.40)].into_iter().enumerate() {
        if r == 0 && !k.hi() { continue } course(k, y0, h, depth, if r % 2 == 0 { TOOTH } else { -TOOTH }, mean) }
    course(k, 1.09, 0.16, 0.57, 0.0, 0.58); // cap stones, slightly proud
}
fn wall_stone(k: &mut K) { field_wall(k, 0) }
fn wall_stone_b(k: &mut K) { field_wall(k, 1) }
fn wall_stone_c(k: &mut K) { field_wall(k, 2) }

// ---------- posts and signs ----------
fn lamp_post(k: &mut K) {
    let p = s(Mat::MetalPainted, 0x33466E); let lo = k.lod == 2; let sg = if k.hi() { 10 } else { 8 };
    k.c(vec3(0.0, -0.3, 0.0), 0.27, 0.25, 0.38, 8, 0.03, CONC);
    let prof: &[(f32, f32)] = if lo { &[(0.17, 0.05), (0.13, 0.62), (0.075, 0.75), (0.055, 3.95)] } else { &[(0.19, 0.07), (0.19, 0.14), (0.155, 0.19), (0.125, 0.55), (0.145, 0.58), (0.145, 0.65), (0.1, 0.74), (0.088, 1.9), (0.068, 3.95)] }; k.lathe(Vec3::ZERO, prof, sg, p);
    k.bands(vec3(0.0, 1.35, 0.0), vec3(0.0, 2.1, 0.0), 0.102, 10);
    // ladder rest and number plate
    k.rod(vec3(-0.34, 3.55, 0.0), vec3(0.34, 3.55, 0.0), 0.02, 6, p); if k.hi() { for x in [-0.34, 0.34] { k.ball(vec3(x, 3.55, 0.0), 0.032, 6, AMBER) } }
    if !lo { let m = slab(&clipped(0.30, 0.2, 0.05), 0.02, k.bev(0.005), false); k.put(m.at(vec3(0.0, 2.42, -0.096)), CORAL); k.text(vec3(0.0, 2.42, -0.107), "24", 0.12, 0.005, CREAM) }
    // storm lantern: dish, four stiles, tapered lamp, broad hood with a raised crown
    k.lathe(vec3(0.0, 3.9, 0.0), &[(0.0, 0.0), (0.07, 0.0), (0.09, 0.05), (0.15, 0.1), (0.15, 0.13), (0.0, 0.13)], sg, p);
    k.lathe(vec3(0.0, 4.03, 0.0), &[(0.095, 0.0), (0.15, 0.36), (0.0, 0.36)], 8, LAMP); if !lo { for i in 0..4 { let a = (i as f32 + 0.5) * PI * 0.5; let d = vec3(a.cos(), 0.0, a.sin()); k.beam(d * 0.125 + Vec3::Y * 4.02, d * 0.19 + Vec3::Y * 4.42, 0.03, 0.03, 0.0, p) } k.ring(vec3(0.0, 4.2, 0.0), 0.155, 0.012, 10, p) }
    let h: &[(f32, f32)] = if lo { &[(0.0, 0.0), (0.31, 0.0), (0.0, 0.3)] } else { &[(0.0, 0.0), (0.31, -0.03), (0.315, 0.0), (0.2, 0.09), (0.12, 0.13), (0.12, 0.2), (0.05, 0.25), (0.022, 0.29), (0.03, 0.34), (0.0, 0.37)] }; k.lathe(vec3(0.0, 4.41, 0.0), h, sg, p);
    k.sc(vec3(0.0, -0.3, 0.0), 0.2, 0.95); k.sc(vec3(0.0, 0.65, 0.0), 0.09, 4.1);
}
fn power_pole(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); k.jit = 0.06;
    let path: Vec<Vec3> = if lo { vec![vec3(0.0, -0.8, 0.0), vec3(0.05, 9.0, 0.0)] } else { vec![vec3(0.0, -0.8, 0.0), vec3(0.0, 0.6, 0.0), vec3(-0.02, 3.5, 0.01), vec3(0.01, 6.5, 0.0), vec3(0.05, 9.0, 0.0)] }; k.tube(&path, if lo { &[0.18, 0.12] } else { &[0.19, 0.175, 0.16, 0.14, 0.12] }, 9, s(Mat::WoodRough, 0x86664A));
    k.bands(vec3(-0.012, 1.55, 0.004), vec3(-0.015, 2.3, 0.006), 0.178, 9);
    for (y, w) in [(8.25f32, 1.2f32), (7.35, 0.85)] { k.b(vec3(0.03, y, -0.17), vec3(w * 2.0, 0.13, 0.11), 0.015, TIMBER_G); for e in [-1.0f32, 1.0] { if !lo { k.beam(vec3(0.03, y - 0.52, -0.12), vec3(0.03 + e * w * 0.55, y - 0.05, -0.2), 0.045, 0.014, 0.0, GALV) }
        for q in [0.92f32, 0.5] { let x = 0.03 + e * w * q; let gl = s(Mat::Plastic, 0x4FA79F); if !hi { k.c(vec3(x, y + 0.06, -0.17), 0.055, 0.035, 0.19, 5, 0.0, gl); continue } if hi { k.rod(vec3(x, y - 0.1, -0.17), vec3(x, y + 0.12, -0.17), 0.013, 5, DARK) }
            k.lathe(vec3(x, y + 0.075, -0.17), &[(0.03, 0.0), (0.064, 0.03), (0.036, 0.065), (0.055, 0.095), (0.034, 0.12), (0.036, 0.15), (0.0, 0.17)], 7, gl) } } }
    // transformer can on the back
    k.at(t(0.02, 6.05, 0.4), |k| { let c = s(Mat::MetalPainted, 0x7F98A0); k.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.2, 0.0), (0.23, 0.05), (0.23, 0.78), (0.25, 0.8), (0.25, 0.85), (0.12, 0.93), (0.0, 0.94)], 12, c); if !lo { for i in 0..5 { let a = (i as f32 / 4.0 - 0.5) * 2.2 + PI * 0.5; k.at(ry(-a), |k| k.b(vec3(0.255, 0.4, 0.0), vec3(0.07, 0.56, 0.022), 0.0, c.k(0.9))) } for x in [-0.1, 0.1] { k.lathe(vec3(x, 0.9, 0.0), &[(0.03, 0.0), (0.045, 0.05), (0.03, 0.08), (0.04, 0.12), (0.0, 0.17)], 7, CREAM) } for y in [0.18, 0.62] { k.b(vec3(0.0, y, -0.25), vec3(0.3, 0.06, 0.09), 0.0, DARK) } }
        if hi { for x in [-0.1f32, 0.1] { k.pipe(&[vec3(x, 1.06, 0.0), vec3(x * 1.4, 1.35, -0.1), vec3(x * 2.2, 1.36, -0.5)], 0.1, 0.01, 5, BLACK) } } });
    if hi { for i in 0..7 { let y = 2.75 + i as f32 * 0.42; let e = if i % 2 == 0 { 1.0f32 } else { -1.0 }; k.rod(vec3(e * 0.1, y, 0.0), vec3(e * 0.34, y + 0.02, 0.0), 0.014, 5, GALV) } k.pipe(&[vec3(0.13, 0.0, 0.13), vec3(0.13, 3.0, 0.13), vec3(0.1, 5.9, 0.12)], 0.0, 0.028, 6, DARK) }
    if !lo { let m = slab(&clipped(0.24, 0.34, 0.055), 0.016, k.bev(0.004), false); k.put(m.at(vec3(-0.01, 2.62, -0.172)), CREAM); k.text(vec3(-0.01, 2.68, -0.181), "P", 0.12, 0.004, INK); k.text(vec3(-0.01, 2.53, -0.181), "208", 0.08, 0.004, INK) }
    k.sc(vec3(0.0, -0.8, 0.0), 0.18, 9.7); k.sb(vec3(0.03, 8.25, -0.17), vec3(2.4, 0.13, 0.12)); k.sb(vec3(0.03, 7.35, -0.17), vec3(1.7, 0.13, 0.12)); k.sc(vec3(0.02, 6.05, 0.4), 0.25, 0.95);
}
fn sign_road(k: &mut K) {
    let lo = k.lod == 2; k.c(vec3(0.0, -0.4, 0.05), 0.15, 0.13, 0.46, 8, 0.02, CONC); k.rod(vec3(0.0, 0.0, 0.05), vec3(0.0, 2.52, 0.05), 0.036, 8, GALV.k(0.95)); k.bands(vec3(0.0, 0.62, 0.05), vec3(0.0, 1.12, 0.05), 0.046, 8); if !lo { k.dome(vec3(0.0, 2.52, 0.05), 0.044, 0.035, 8, INK) }
    // main plate: SLOW over a tide wave
    let d = 0.03; let m = slab(&clipped(1.06, 0.72, 0.17), d, k.bev(0.008), true); k.put(m.at(vec3(0.0, 2.1, -0.005)), CORAL); let m = slab(&clipped(0.97, 0.63, 0.145), 0.012, 0.0, false); k.put(m.at(vec3(0.0, 2.1, -0.024)), CREAM);
    k.text(vec3(0.0, 2.2, -0.03), "SLOW", 0.22, 0.007, INK); if !lo { let n = if k.hi() { 18 } else { 9 }; let w: Vec<Vec2> = (0..=n).map(|i| { let u = i as f32 / n as f32; vec2((u - 0.5) * 0.74, (u * TAU * 3.0).sin() * 0.036) }).collect(); k.line(&w, 0.05, 0.007, t(0.0, 1.94, -0.03) * ry(PI), TEAL) }
    let m = slab(&clipped(0.4, 0.22, 0.05), 0.024, k.bev(0.006), true); k.put(m.at(vec3(0.0, 1.58, -0.002)), CORAL); k.text(vec3(0.0, 1.58, -0.014), "K 24", 0.1, 0.006, CREAM);
    if k.hi() { for y in [1.58, 1.9, 2.3] { k.b(vec3(0.0, y, 0.055), vec3(0.11, 0.045, 0.1), 0.006, GALV) } for (x, y) in [(-0.4f32, 1.86f32), (0.44, 1.86), (0.44, 2.36)] { k.bolt(vec3(x, y, -0.03), -Vec3::Z, 0.014, GALV) } }
    k.sc(vec3(0.0, -0.4, 0.05), 0.07, 2.95); k.sb(vec3(0.0, 2.1, 0.0), vec3(1.06, 0.72, 0.06));
}

// ---------- street furniture ----------
fn mailbox(k: &mut K) {
    let c = CORAL; let lo = k.lod == 2; k.b(vec3(0.0, 0.0, 0.0), vec3(0.5, 0.12, 0.46), 0.015, CONC);
    for x in [-0.19f32, 0.19] { for z in [-0.17f32, 0.17] { k.b(vec3(x, 0.2, z), vec3(0.06, 0.32, 0.06), 0.008, INK) } }
    // body: one shoulder rounded, the other clipped
    let mut o = vec![vec2(-0.26, 0.34), vec2(0.26, 0.34), vec2(0.26, 1.06)]; let n = if k.hi() { 7 } else { 3 }; for i in 1..=n { let a = i as f32 / n as f32 * PI * 0.5; o.push(vec2(0.06 + 0.2 * a.cos(), 1.06 + 0.2 * a.sin())) } o.extend([vec2(-0.12, 1.26), vec2(-0.26, 1.12)]);
    let m = slab(&o, 0.44, k.bev(0.02), true); k.put(if k.lod == 1 { tess(m, 0.4) } else { m }, c);
    let hood: Vec<Vec2> = o.iter().map(|v| vec2(v.x * 1.07, 0.76 + (v.y - 0.76) * 1.07)).filter(|v| v.y > 1.0).collect(); let mut h = vec![vec2(-0.278, 1.0), vec2(0.278, 1.0)]; h.extend(hood); if !lo { k.put(slab(&h, 0.08, k.bev(0.012), true).at(vec3(0.0, 0.0, -0.225)), c.k(0.97)) }
    k.b(vec3(0.0, 0.39, 0.0), vec3(0.545, 0.13, 0.465), 0.012, INK); k.b(vec3(0.0, 0.92, -0.005), vec3(0.535, 0.028, 0.452), 0.006, CREAM);
    // letter flap with a brass pull, dark mouth above it
    k.b(vec3(0.0, 1.135, -0.262), vec3(0.36, 0.05, 0.02), 0.0, s(Mat::Rubber, 0x20263C)); if !lo { k.br(vec3(0.0, 1.075, -0.28), vec3(0.38, 0.09, 0.018), 0.006, Quat::from_rotation_x(-0.32), CREAM); k.rod(vec3(-0.07, 1.055, -0.305), vec3(0.07, 1.055, -0.305), 0.011, 5, AMBER) }
    // Pilchard Post: an envelope with a tail fin
    k.at(t(-0.02, 0.69, -0.222) * ry(PI), |k| { let e = [vec2(-0.13, -0.085), vec2(0.13, -0.085), vec2(0.13, 0.085), vec2(-0.13, 0.085)]; k.ex(&e, 0.012, 0.0, t(0.0, 0.0, 0.0), CREAM); let f = [vec2(0.13, 0.0), vec2(0.215, 0.085), vec2(0.19, 0.0), vec2(0.215, -0.085)]; k.ex(&f, 0.012, 0.0, t(0.0, 0.0, 0.0), CREAM); if !lo { k.line(&[vec2(-0.13, 0.082), vec2(0.0, -0.015), vec2(0.13, 0.082)], 0.018, 0.004, t(0.0, 0.0, 0.006), INK) } });
    k.text(vec3(0.0, 0.52, -0.222), "POST", 0.085, 0.006, CREAM);
    // collection flag on the clipped side
    if !lo { k.b(vec3(-0.275, 0.82, 0.05), vec3(0.018, 0.34, 0.035), 0.004, GALV); let f = slab(&clipped(0.17, 0.12, 0.03), 0.014, k.bev(0.003), true).ry(PI * 0.5); k.put(f.at(vec3(-0.277, 0.95, -0.04)), AMBER) }
    k.sb(vec3(0.0, 0.62, 0.0), vec3(0.54, 1.25, 0.46));
}
fn dumpster(k: &mut K) {
    let c = TEAL; let lo = k.lod == 2; let hi = k.hi();
    // tub: side profile in (z, y), front leans out at the top
    let tub = |g: f32| vec![vec2(-0.44 - g, 0.17), vec2(0.5 + g, 0.17), vec2(0.5 + g, 1.2), vec2(-0.6 - g, 0.98), vec2(-0.6 - g, 0.9)]; let side = |p: Vec<Vec2>, w: f32, b: f32| slab(&p, w, b, true).ry(-PI * 0.5);
    let m = side(tub(0.0), 1.8, k.bev(0.02)); k.put(if lo { m } else { tess(m, if hi { 0.42 } else { 0.9 }) }, c); k.at(t(0.0, 1.098, -0.05) * rx(-0.197), |k| k.b(Vec3::ZERO, vec3(1.7, 0.006, 0.98), 0.0, s(Mat::Flat, 0x1F3E48))); // in this frame outline x -> world z
    k.b(vec3(0.0, 0.21, 0.02), vec3(1.86, 0.09, 1.04), 0.015, c.k(0.8));
    if !lo { for x in [-0.86f32, -0.43, 0.43, 0.86] { let m = plank(0.075, 0.74, 0.05, k.bev(0.012), 0.0, 3).rx(-0.185); k.put(m.at(vec3(x, 0.24, -0.475)), c.k(0.95)); k.b(vec3(x, 0.66, 0.51), vec3(0.075, 0.9, 0.04), 0.01, c.k(0.95)) } }
    // rolled rim and fork pockets
    k.beam(vec3(-0.95, 0.955, -0.615), vec3(0.95, 0.955, -0.615), 0.075, 0.075, 0.016, c.k(1.08)); for e in [-1.0f32, 1.0] { k.beam(vec3(e * 0.93, 0.955, -0.6), vec3(e * 0.93, 1.19, 0.5), 0.07, 0.07, 0.014, c.k(1.08)); k.b(vec3(e * 0.95, 0.62, 0.0), vec3(0.12, 0.17, 0.72), 0.015, c.k(0.9)); if hi { k.b(vec3(e * 0.95, 0.62, -0.365), vec3(0.08, 0.12, 0.012), 0.0, s(Mat::Rubber, 0x22303A)) } }
    // two lids, one not quite shut over a sack
    let ld = s(Mat::Plastic, 0x3A4766); for (x, a) in [(-0.46f32, 0.0f32), (0.46, 0.34)] { k.at(t(x, 1.262, 0.5) * rx(-0.197 + a), |k| { let o = [vec2(-0.44, 0.0), vec2(0.44, 0.0), vec2(0.44, 1.13), vec2(-0.27, 1.13), vec2(-0.44, 0.96)]; k.put(slab(&o, 0.04, k.bev(0.012), true).rx(-PI * 0.5), ld); if !lo { for q in [-0.2f32, 0.12] { k.b(vec3(q, 0.026, -0.52), vec3(0.09, 0.03, 0.8), 0.01, ld.k(1.12)) } k.b(vec3(0.05, 0.03, -1.08), vec3(0.3, 0.03, 0.04), 0.0, AMBER) } }) }
    if hi { let m = rough(vec3(0.5, 0.2, 0.3), 0.06, 0.03, 4); k.put(m.at(vec3(0.42, 1.06, -0.3)), s(Mat::Fabric, 0xCDBB95)) }
    if !lo { k.rod(vec3(-0.9, 1.235, 0.51), vec3(0.9, 1.235, 0.51), 0.022, 6, DARK) }
    if !lo { for x in [-0.74f32, 0.74] { for z in [-0.32f32, 0.4] { k.at(t(x, 0.0, z), |k| { k.rod(vec3(-0.032, 0.085, 0.0), vec3(0.032, 0.085, 0.0), 0.085, 10, BLACK); if hi { k.rod(vec3(-0.036, 0.085, 0.0), vec3(0.036, 0.085, 0.0), 0.035, 6, GALV); for e in [-0.045f32, 0.045] { k.b(vec3(e, 0.13, 0.0), vec3(0.012, 0.12, 0.05), 0.0, DARK) } } }) } } }
    k.at(t(0.0, 0.62, -0.555) * rx(-0.185), |k| { k.text(vec3(-0.02, 0.0, 0.0), "K 35", 0.23, 0.006, CREAM) }); k.at(t(0.645, 0.62, -0.555) * rx(-0.185), |k| k.mark(Vec3::ZERO, 0.22, 0.006, CREAM)); k.at(t(-0.645, 0.62, -0.555) * rx(-0.185), |k| { let m = slab(&clipped(0.3, 0.2, 0.05), 0.008, 0.0, false); k.put(m, CORAL) });
    k.sb(vec3(0.0, 0.5, 0.0), vec3(1.92, 1.0, 1.16)); let (a, b) = (vec3(0.0, 1.03, -0.62), vec3(0.0, 1.27, 0.52)); k.sramp(a, b, 1.84, 0.3);
}
fn trash_can(k: &mut K) {
    let g = s(Mat::MetalBare, 0xAEBCC0); let lo = k.lod == 2; let n = match k.lod { 0 => 28, 1 => 14, _ => 8 }; // fluted wall
    let us = lin(0.0, TAU, n); let ph = move |u: f32| if lo { 0.0 } else { ((u / TAU * n as f32).round() as i32 % 2) as f32 * 0.016 }; let vs = [0.06, 0.12, 0.74, 0.8]; let vs: &[f32] = if lo { &[0.06, 0.8] } else { &vs };
    let m = grid(&us, vs, 30.0, |u, y| { let r = 0.235 + 0.05 * y / 0.8 + if y > 0.1 && y < 0.78 { ph(u) } else { 0.0 }; vec3(u.cos() * r, y, -u.sin() * r) }); let m = m.map(|v| if v.n().dot(vec3(v.pos[0], 0.0, v.pos[2])) < 0.0 { let q = -v.n(); v.set_n(q) }); let m = fix(m); k.put(m, g);
    if lo { for (y, h, c) in [(0.4f32, 0.12f32, CORAL), (0.52, 0.08, INK)] { let m = grid(&us, &[y, y + h], 30.0, |u, y| { let r = 0.247 + 0.05 * y / 0.8; vec3(u.cos() * r, y, -u.sin() * r) }).map(|v| if v.n().dot(vec3(v.pos[0], 0.0, v.pos[2])) < 0.0 { let q = -v.n(); v.set_n(q) }); k.put(fix(m), c) } } else { k.lathe(Vec3::ZERO, &[(0.0, 0.0), (0.245, 0.0), (0.255, 0.03), (0.25, 0.08)], 16, g.k(0.8)); k.ring(vec3(0.0, 0.8, 0.0), 0.29, 0.016, 16, g); for (y, h, c) in [(0.4f32, 0.12f32, CORAL), (0.52, 0.04, CREAM), (0.56, 0.04, INK)] { let q = if k.hi() { 0.268 } else { 0.282 }; k.c(vec3(0.0, y, 0.0), q + y * 0.05, q + (y + h) * 0.05, h, 18, 0.0, c) } }
    k.at(t(0.012, 0.815, 0.0) * rz(-0.045) * rx(0.03), |k| { k.lathe(Vec3::ZERO, if lo { &[(0.35, -0.03), (0.28, 0.07), (0.0, 0.12)] } else { &[(0.29, -0.03), (0.318, -0.03), (0.322, 0.012), (0.3, 0.03), (0.275, 0.034), (0.25, 0.066), (0.14, 0.1), (0.0, 0.108)] }, 18, g.k(1.05)); k.pipe(&[vec3(-0.075, 0.08, 0.0), vec3(-0.075, 0.16, 0.0), vec3(0.075, 0.16, 0.0), vec3(0.075, 0.08, 0.0)], 0.03, 0.013, 6, INK) });
    if k.hi() { for e in [-1.0f32, 1.0] { k.pipe(&[vec3(e * 0.28, 0.66, -0.07), vec3(e * 0.345, 0.64, -0.07), vec3(e * 0.345, 0.64, 0.07), vec3(e * 0.28, 0.66, 0.07)], 0.025, 0.01, 5, DARK) } }
    k.sc(Vec3::ZERO, 0.3, 0.94);
}
/// Flip triangles whose winding disagrees with their vertex normals.
fn fix(mut m: MeshData) -> MeshData { let v = &m.verts; for c in m.idx.chunks_mut(3) { let p = [0, 1, 2].map(|i| v[c[i] as usize]); if (p[1].p() - p[0].p()).cross(p[2].p() - p[0].p()).dot(p[0].n() + p[1].n() + p[2].n()) < 0.0 { c.swap(1, 2) } } m }
fn billboard(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); let y = 5.0; let bg = MUSTARD;
    for x in [-2.4f32, 2.4] { k.b(vec3(x, 3.0, 0.27), vec3(0.3, 7.2, 0.3), 0.03, TIMBER_D); if !lo { k.b(vec3(x, -0.05, 0.27), vec3(0.62, 0.5, 0.62), 0.04, CONC); k.beam(vec3(x, 3.6, 0.42), vec3(x, 0.0, 1.7), 0.16, 0.16, 0.02, TIMBER_D.k(1.1)); k.b(vec3(x, 0.0, 1.72), vec3(0.45, 0.35, 0.45), 0.03, CONC) } }
    if !lo { for z in [0.27f32] { k.beam(vec3(-2.4, 0.9, z), vec3(2.4, 2.9, z), 0.05, 0.12, 0.0, TIMBER_D); k.beam(vec3(2.4, 0.9, z + 0.06), vec3(-2.4, 2.9, z + 0.06), 0.05, 0.12, 0.0, TIMBER_D) } }
    // panel: ink frame, five painted sheets with visible joints, one clipped corner
    let m = slab(&clipped(7.76, 3.76, 0.84), 0.16, k.bev(0.03), true); k.put(m.at(vec3(0.0, y, 0.04)), INK);
    let w = 7.5; for i in 0..if lo { 1 } else { 5 } { let n = if lo { 1.0 } else { 5.0 }; let sw = w / n; let x = w * 0.5 - (i as f32 + 0.5) * sw; let o = if i as f32 == n - 1.0 { clipped(sw - 0.012, 3.5, 0.78) } else { let (a, b) = (sw * 0.5 - 0.006, 1.75); vec![vec2(-a, -b), vec2(a, -b), vec2(a, b), vec2(-a, b)] }; let m = slab(&o, 0.03, k.bev(0.008), false); k.put(m.at(vec3(x, y, -0.05 - h2(i, 2) * 0.004)), bg.k(1.0 + j2(i, 3) * 0.04)) }
    // the bowl with a wave rim, spoon and steam (Gannet & Oats)
    k.at(t(2.05, y - 0.1, -0.07) * ry(PI), |k| { let n = if hi { 16 } else if lo { 5 } else { 8 }; let mut o: Vec<Vec2> = (0..=n).map(|i| { let a = PI + i as f32 / n as f32 * PI; vec2(a.cos() * 1.3, a.sin() * 1.15 + 0.12) }).collect(); let q = if hi { 24 } else if lo { 2 } else { 12 }; for i in 1..q { let u = 1.0 - i as f32 / q as f32; o.push(vec2((u - 0.5) * 2.6, 0.12 + 0.12 * (u * TAU * 2.5).sin())) }
        k.ex(&o, 0.02, 0.0, t(0.0, 0.0, 0.0), INK); if !lo { k.ex(&[vec2(-0.55, -1.25), vec2(0.55, -1.25), vec2(0.42, -1.0), vec2(-0.42, -1.0)], 0.02, 0.0, t(0.0, 0.0, 0.0), INK); let wv: Vec<Vec2> = (0..=q).map(|i| { let u = i as f32 / q as f32; vec2((u - 0.5) * 2.6, 0.24 + 0.12 * (u * TAU * 2.5).sin()) }).collect(); k.line(&wv, 0.12, 0.012, t(0.0, 0.0, 0.0), CREAM);
        for (i, x) in [-0.55f32, 0.0, 0.55].iter().enumerate() { let h = [0.7f32, 0.95, 0.6][i]; let q = if hi { 10 } else { 5 }; let p: Vec<Vec2> = (0..=q).map(|j| { let u = j as f32 / q as f32; vec2(x + 0.09 * (u * TAU).sin(), 0.55 + u * h) }).collect(); k.line(&p, 0.11, 0.012, t(0.0, 0.0, 0.0), CREAM) } } });
    k.text(vec3(-1.35, y + 0.55, -0.066), "GOOD", 0.94, 0.02, INK); k.text(vec3(-1.35, y - 0.72, -0.066), "OATS", 0.94, 0.02, INK); if lo { for q in [0.55f32, -0.72] { k.b(vec3(-1.35, y + q, -0.07), vec3(3.2, 0.5, 0.02), 0.0, INK) } }
    // painter's catwalk with rail, and three hooded lamps
    k.b(vec3(0.0, 2.98, -0.42), vec3(7.4, 0.06, 0.72), 0.012, TIMBER_G); if !lo { for x in [-3.4f32, -1.15, 1.15, 3.4] { k.beam(vec3(x, 2.92, -0.75), vec3(x, 2.92, 0.12), 0.07, 0.09, 0.0, DARK); k.beam(vec3(x, 2.9, -0.7), vec3(x, 2.55, 0.12), 0.05, 0.05, 0.0, DARK) }
        for x in [-2.5f32, 0.0, 2.5] { k.pipe(&[vec3(x, 2.95, -0.7), vec3(x, 3.0, -1.35), vec3(x, 3.25, -1.5)], 0.18, 0.025, 6, DARK); k.at(t(x, 3.3, -1.47) * rx(0.75), |k| { k.lathe(Vec3::ZERO, &[(0.19, 0.12), (0.12, 0.02), (0.05, -0.05), (0.0, -0.06)].map(|a: (f32, f32)| (a.0, a.1)).iter().rev().copied().collect::<Vec<_>>(), 9, INK); k.c(vec3(0.0, 0.07, 0.0), 0.13, 0.15, 0.03, 8, 0.0, LAMP) }) } }
    if hi { for x in [-3.2f32, -1.6, 0.0, 1.6, 3.2] { k.b(vec3(x, y, 0.15), vec3(0.09, 3.5, 0.08), 0.0, TIMBER_G) } for q in [-1.2f32, 1.2] { k.b(vec3(0.0, y + q, 0.21), vec3(7.3, 0.14, 0.07), 0.0, TIMBER_D) } let m = slab(&clipped(0.5, 0.3, 0.07), 0.02, 0.0, false); k.put(m.at(vec3(2.4, 1.55, 0.11)), CORAL); k.text(vec3(2.4, 1.55, 0.1), "K 60", 0.15, 0.005, CREAM) }
    k.sb(vec3(0.0, y, 0.05), vec3(7.76, 3.76, 0.3)); k.sb(vec3(0.0, 2.98, -0.42), vec3(7.4, 0.08, 0.72)); for x in [-2.4f32, 2.4] { k.sb(vec3(x, 1.5, 0.27), vec3(0.3, 3.4, 0.3)); k.sb(vec3(x, -0.05, 0.27), vec3(0.62, 0.5, 0.62)); let (a, b) = (vec3(x, 3.6, 0.42), vec3(x, 0.0, 1.7)); let d = b - a; k.sbr((a + b) * 0.5, vec3(0.16, 0.16, d.length()), Quat::from_rotation_arc(Vec3::Z, d.normalize())) }
}
/// The two faces read differently, so a pair with one pump turned round shows two sums and two bays.
fn gas_pump(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); k.b(vec3(0.0, 0.03, 0.0), vec3(1.4, 0.26, 1.0), 0.04, CONC); if !lo { k.b(vec3(0.0, 0.165, 0.0), vec3(0.94, 0.02, 0.62), 0.0, CONC_D) }
    let cab = |w0: f32, w1: f32, y0: f32, y1: f32, d0: f32, d1: f32| { let r = |w: f32, y: f32, d: f32| vec![vec3(-w, y, -d), vec3(w, y, -d), vec3(w, y, d), vec3(-w, y, d)]; prism(&r(w0 * 0.5, y0, d0 * 0.5), &r(w1 * 0.5, y1, d1 * 0.5), 2) }; // tapering cabinet
    k.put(cab(0.76, 0.7, 0.16, 0.4, 0.5, 0.48), INK); k.put(cab(0.7, 0.63, 0.4, 1.36, 0.46, 0.4), AMBER); k.b(vec3(0.0, 1.38, 0.0), vec3(0.72, 0.06, 0.48), 0.014, INK);
    // head: clipped plate with a lamp in it
    let m = slab(&clipped(0.7, 0.42, 0.13), 0.36, k.bev(0.02), true); k.put(m.at(vec3(0.0, 1.62, 0.0)), AMBER);
    for (f, sum, bay) in [(0.0f32, "07.35", "BAY 2"), (PI, "12.60", "BAY 1")] { if lo { k.at(ry(f), |k| k.b(vec3(0.0, 1.0, -0.215), vec3(0.44, 0.6, 0.03), 0.0, CREAM)); continue } k.at(ry(f), |k| { let y = 1.62; let m = slab(&clipped(0.58, 0.31, 0.1), 0.02, 0.0, false); k.put(m.at(vec3(0.0, y, -0.18)), s(Mat::Plastic, 0xF3EAD2)); if !lo { k.b(vec3(0.05, y + 0.055, -0.19), vec3(0.4, 0.1, 0.012), 0.0, INK); k.text(vec3(0.05, y + 0.055, -0.197), sum, 0.065, 0.003, CREAM); k.text(vec3(0.05, y - 0.075, -0.19), "FUEL", 0.075, 0.004, INK) }
        // front panel with the lamp of Lantern Motors
        k.at(t(0.0, 0.92, -0.218) * rx(0.03), |k| { if !lo { let m = slab(&clipped(0.48, 0.62, 0.1), 0.02, k.bev(0.005), false); k.put(m, CREAM) } k.at(t(0.0, 0.02, -0.012) * ry(PI), |k| { let p = |v: &[(f32, f32)]| v.iter().map(|a| vec2(a.0, a.1)).collect::<Vec<_>>(); k.ex(&p(&[(-0.07, -0.12), (0.07, -0.12), (0.105, 0.07), (-0.105, 0.07)]), 0.01, 0.0, t(0.0, 0.0, 0.0), AMBER); k.ex(&p(&[(-0.14, 0.07), (0.14, 0.07), (0.05, 0.15), (-0.05, 0.15)]), 0.012, 0.0, t(0.0, 0.0, 0.0), INK); k.ex(&p(&[(-0.095, -0.16), (0.095, -0.16), (0.075, -0.12), (-0.075, -0.12)]), 0.012, 0.0, t(0.0, 0.0, 0.0), INK) }); if hi { k.text(vec3(0.0, -0.23, -0.01), bay, 0.07, 0.004, INK) } }) }) }
    // crown lamp
    k.c(vec3(0.0, 1.83, 0.0), 0.075, 0.095, 0.17, 8, 0.0, LAMP); k.lathe(vec3(0.0, 2.0, 0.0), &[(0.13, 0.0), (0.135, 0.02), (0.05, 0.085), (0.0, 0.1)], 9, INK);
    if !lo { for e in [-1.0f32, 1.0] { k.b(vec3(e * 0.35, 1.12, -0.06), vec3(0.1, 0.24, 0.12), 0.012, INK); k.pipe(&[vec3(e * 0.33, 1.5, 0.1), vec3(e * 0.52, 1.46, 0.1), vec3(e * 0.55, 0.42, 0.08), vec3(e * 0.47, 0.36, -0.02), vec3(e * 0.44, 1.02, -0.06)], 0.09, 0.02, 6, BLACK); { k.beam(vec3(e * 0.42, 1.0, -0.06), vec3(e * 0.43, 1.2, -0.1), 0.045, 0.06, 0.008, if e < 0.0 { CORAL } else { TEAL }); k.rod(vec3(e * 0.43, 1.18, -0.1), vec3(e * 0.42, 1.22, -0.2), 0.013, 6, CHROME) } } }
    if !lo { for x in [-0.6f32, 0.6] { k.bands(vec3(x, 0.14, -0.38), vec3(x, 0.72, -0.38), 0.05, 8); k.dome(vec3(x, 0.72, -0.38), 0.05, 0.04, 8, INK) } }
    k.sb(vec3(0.0, 0.03, 0.0), vec3(1.4, 0.26, 1.0)); k.sb(vec3(0.0, 1.0, 0.0), vec3(0.74, 1.7, 0.46));
}
/// Fuel stop roof. It is drawn in two halves so that a blast can bring the slab down: [`canopy_slab`] and [`canopy_posts`] share this origin.
fn gas_canopy(k: &mut K) {
    canopy_slab(k); canopy_posts(k, 1.0); canopy_posts(k, -1.0); if k.hi() { k.pipe(&[vec3(4.6, 4.6, 0.2), vec3(4.2, 4.3, 0.1), vec3(3.86, 4.1, 0.0), vec3(3.86, 0.2, 0.0)], 0.2, 0.05, 7, AMBER) }
    k.sb(vec3(0.0, 4.89, 0.75), vec3(10.0, 0.6, 5.5)); k.sb(vec3(0.75, 4.89, -2.75), vec3(8.5, 0.6, 1.5)); k.sbr(vec3(-3.75, 4.89, -2.25), vec3(1.5 * 2f32.sqrt(), 0.6, 1.06), Quat::from_rotation_y(PI * 0.25)); k.sb(vec3(-2.1, 5.38, 1.4), vec3(1.2, 0.4, 1.0)); k.sb(vec3(3.7, 5.6, -3.42), vec3(1.25, 0.86, 0.16)); for x in [-3.6f32, 3.6] { k.sb(vec3(x, 0.0, 0.0), vec3(0.95, 0.4, 0.95)); k.sc(vec3(x, 0.2, 0.0), 0.23, 4.5) }
}
/// The slab after a pump has blown under it: lamps out, soot from below, battens hanging. No colliders, pal_sandbox moves it and brings its own.
fn gas_canopy_roof(k: &mut K) {
    canopy_slab(k); if k.lod < 2 { for (x, z, l, a, b) in [(-2.8f32, -1.2f32, 1.7f32, 0.5f32, 0.1f32), (0.0, 0.9, 2.1, -0.38, -0.12), (1.4, -1.9, 1.3, 0.75, 0.2), (2.8, 1.6, 1.6, -0.6, 0.05)] { k.at(t(x, 4.57, z) * rz(b) * rx(a), |k| k.b(vec3(0.0, 0.0, l * 0.5 * -a.signum()), vec3(0.09, 0.05, l), 0.0, CREAM.k(0.9))) } }
    soot(k, |p, n| if n.y < -0.3 { 0.24 } else if p.y < 4.56 { 0.3 } else if n.y > 0.5 { 0.8 } else { 0.48 + 0.3 * saturate((p.y - 4.6) / 0.6) });
}
/// What stays standing: one column with its brackets and bent beams, and on the other island a torn stump. No colliders either.
fn gas_canopy_frame(k: &mut K) {
    canopy_posts(k, -1.0); let x = 3.6; k.b(vec3(x, 0.0, 0.0), vec3(0.95, 0.4, 0.95), 0.05, CONC); if k.lod < 2 { k.c(vec3(x, 0.2, 0.0), 0.3, 0.27, 0.1, 12, 0.02, INK) }
    // the stump: a tube torn open, its rim in teeth, dark inside
    let n = k.segs(14) as usize; let rim = |i: usize| { let i = i % n; let r = hash2(i as i32, 3, 21); (0.27 + 0.3 * r, 0.228 + 0.05 * hash2(i as i32, 5, 21)) }; let at = |i: usize, r: f32, y: f32| { let a = i as f32 / n as f32 * TAU; vec3(x + a.cos() * r, y, a.sin() * r) };
    let mut m = MeshData::new(); for i in 0..n { let (a, b) = (rim(i), rim(i + 1)); let q = [at(i, 0.23, 0.18), at(i, a.1, a.0), at(i + 1, b.1, b.0), at(i + 1, 0.23, 0.18)]; let e = (q[2] - q[0]).cross(q[1] - q[0]).normalize_or(Vec3::Y) * -1.0; let o = m.verts.len() as u32; for v in q { m.verts.push(Vertex::new(v, e, Vec2::ZERO)) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } let m = m.uv_box(); let inner = { let mut q = m.clone().map(|v| { v.pos[0] = x + (v.pos[0] - x) * 0.93; v.pos[2] *= 0.93; let n = -v.n(); v.set_n(n) }); for c in q.idx.chunks_mut(3) { c.swap(1, 2) } q }; k.put(m, CREAM); k.put(inner, DARK);
    if k.lod < 2 { for (z, dx, dz, h) in [(0.12f32, -0.35f32, 0.25f32, 4.98f32), (-0.12, 0.3, -0.38, 4.9), (0.0, 0.38, 0.12, 5.02)] { k.tube(&[vec3(-3.6, 4.5, z), vec3(-3.6 + dx * 0.25, 4.75, z + dz * 0.2), vec3(-3.6 + dx * 0.7, h - 0.06, z + dz * 0.7), vec3(-3.6 + dx, h - 0.12, z + dz)], &[0.05, 0.045, 0.04, 0.035], 6, INK) } k.pipe(&[vec3(3.86, 0.2, 0.0), vec3(3.87, 0.42, 0.02), vec3(3.97, 0.52, 0.08)], 0.08, 0.05, 7, AMBER) }
    soot(k, |p, _| if p.x > 0.0 { 0.5 } else { 1.0 - 0.62 * saturate((p.y - 0.8) / 3.2) });
}
/// Blackens what is already drawn (factor by place and normal, with a little patchiness) and puts its lamps out.
fn soot(k: &mut K, f: impl Fn(Vec3, Vec3) -> f32) { for v in &mut k.m.verts { let p = v.p(); let r = hash2((p.x * 3.0).round() as i32 * 57 + (p.y * 3.0).round() as i32, (p.z * 3.0).round() as i32, 31); let g = (f(p, v.n()) * (0.8 + 0.4 * r)).min(1.0); if v.emis > 0 || v.mat == Mat::Emissive as u8 { v.emis = 0; v.mat = Mat::Plastic as u8 } for (j, q) in [1.0, 0.95, 0.9].iter().enumerate() { v.col[j] = (v.col[j] as f32 * g * if g < 0.9 { *q } else { 1.0 }) as u8 } } }
fn canopy_slab(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); let plan = |g: f32| -> Vec<Vec2> { vec![vec2(-5.0 - g, 3.5 + g), vec2(-5.0 - g, -2.0 - g * 0.41), vec2(-3.5 - g * 0.41, -3.5 - g), vec2(5.0 + g, -3.5 - g), vec2(5.0 + g, 3.5 + g)] };
    let lay = |g: f32, y0: f32, y1: f32| { let p = plan(g); let r = |y: f32| p.iter().map(|v| vec3(v.x, y, v.y)).collect::<Vec<_>>(); prism(&r(y0), &r(y1), 3) };
    k.put(lay(-0.03, 4.672, 5.058), CREAM); k.put(lay(0.0, 4.6, 4.67), INK); k.put(lay(0.03, 5.06, 5.16), AMBER); if lo { k.put(lay(-0.12, 5.16, 5.2), CREAM) } else { k.put(lay(-0.12, 5.16, 5.2), s(Mat::Corrugated, 0xD8D2C2)); for i in 0..5 { let x = -3.0 + 1.75 * i as f32; k.b(vec3(x, 5.215, 0.2), vec3(0.1, 0.05, 6.3), 0.0, CREAM.k(0.9)) } k.b(vec3(-2.1, 5.36, 1.4), vec3(1.1, 0.34, 0.9), 0.03, STEEL); k.b(vec3(-2.1, 5.55, 1.4), vec3(1.2, 0.06, 1.0), 0.015, INK); if hi { for i in 0..4 { k.b(vec3(-2.1, 5.27 + 0.065 * i as f32, 0.945), vec3(0.9, 0.03, 0.03), 0.0, DARK) } } k.c(vec3(2.4, 5.18, 1.6), 0.16, 0.16, 0.34, 9, 0.0, GALV); k.lathe(vec3(2.4, 5.52, 1.6), &[(0.0, 0.0), (0.25, 0.0), (0.0, 0.13)], 9, INK) }
    // soffit battens and light panels
    if !lo { for i in 0..7 { let x = -4.2 + 1.4 * i as f32; k.b(vec3(x, 4.585, 0.25), vec3(0.09, 0.05, 6.2), 0.0, CREAM.k(0.92)) } for x in [-2.1f32, 0.7, 3.5] { for z in [-1.7f32, 1.7] { k.b(vec3(x - 0.7, 4.58, z), vec3(1.15, 0.05, 0.5), 0.0, DARK); k.b(vec3(x - 0.7, 4.57, z), vec3(1.02, 0.05, 0.38), 0.0, LAMP) } } }
    // fascia lettering with the lamp badge
    for (f, x) in [(0.0f32, -0.5f32), (PI, 0.0)] { k.at(ry(f) * t(x, 4.865, -3.475), |k| { k.text(vec3(0.0, 0.0, 0.0), "LANTERN MOTORS", 0.36, 0.02, INK); if lo { k.b(vec3(0.0, 0.0, 0.0), vec3(4.4, 0.16, 0.03), 0.0, INK) } }) }
    k.at(t(3.7, 5.35, -3.42), |k| { let m = slab(&clipped(1.25, 1.35, 0.28), 0.14, k.bev(0.02), true); k.put(m, INK); if !lo { let m = slab(&clipped(1.1, 1.2, 0.24), 0.02, 0.0, false); k.put(m.at(vec3(0.0, 0.0, -0.075)), AMBER) } k.at(t(0.0, 0.0, -0.09) * ry(PI), |k| { let p = |v: &[(f32, f32)]| v.iter().map(|a| vec2(a.0 * 3.2, a.1 * 3.2)).collect::<Vec<_>>(); k.ex(&p(&[(-0.07, -0.12), (0.07, -0.12), (0.105, 0.07), (-0.105, 0.07)]), 0.02, 0.0, t(0.0, 0.0, 0.0), s(Mat::Emissive, 0xFFE9B8).glow(40)); k.ex(&p(&[(-0.14, 0.07), (0.14, 0.07), (0.05, 0.15), (-0.05, 0.15)]), 0.024, 0.0, t(0.0, 0.0, 0.0), INK); k.ex(&p(&[(-0.095, -0.16), (0.095, -0.16), (0.075, -0.12), (-0.075, -0.12)]), 0.024, 0.0, t(0.0, 0.0, 0.0), INK) }) });
}
/// One kerbed island with its banded column and knee brackets; `sg` picks the side.
fn canopy_posts(k: &mut K, sg: f32) {
    let lo = k.lod == 2; let x = 3.6 * sg; k.b(vec3(x, 0.0, 0.0), vec3(0.95, 0.4, 0.95), 0.05, CONC); if lo { k.c(vec3(x, 0.18, 0.0), 0.23, 0.19, 4.44, 12, 0.0, CREAM) } else { k.lathe(vec3(x, 0.0, 0.0), &[(0.23, 0.31), (0.229, 0.45), (0.218, 1.72), (0.217, 1.95), (0.2, 3.7), (0.197, 4.33)], 12, CREAM) } k.bands(vec3(x, 0.55, 0.0), vec3(x, 1.7, 0.0), 0.245, 12);
    if !lo { k.c(vec3(x, 0.2, 0.0), 0.3, 0.27, 0.1, 12, 0.02, INK); k.c(vec3(x, 4.34, 0.0), 0.22, 0.42, 0.27, 12, 0.0, INK); for z in [-1.0f32, 1.0] { k.beam(vec3(x, 3.75, z * 0.16), vec3(x, 4.58, z * 1.25), 0.1, 0.12, 0.015, INK) } }
}
fn traffic_cone(k: &mut K) {
    let rb = s(Mat::Rubber, 0x39415C); let cr = s(Mat::Plastic, 0xEE6345); let p = clipped(0.42, 0.42, 0.09); let r = |g: f32, y: f32| p.iter().map(|v| vec3(v.x * g, y, v.y * g)).collect::<Vec<_>>();
    k.put(prism(&r(1.0, 0.0), &r(1.0, 0.032), 0), rb); k.put(prism(&r(1.0, 0.032), &r(0.93, 0.048), 2), rb); if k.hi() { for (x, z) in [(0.16f32, 0.16f32), (0.16, -0.16), (-0.16, -0.16)] { k.b(vec3(x, 0.052, z), vec3(0.05, 0.014, 0.05), 0.0, rb.k(1.15)) } }
    k.at(t(0.0, 0.046, 0.0) * rz(-0.02), |k| { let rad = |y: f32| lerp(0.138, 0.032, y / 0.68); let sg = 14; if k.lod < 2 { k.lathe(Vec3::ZERO, &[(0.172, 0.0), (0.166, 0.016), (0.142, 0.03), (0.0, 0.03)], sg, cr.k(0.95)) }
        // ranging bands up the cone 3:1:1, each sleeve slightly proud of the next
        for (a, b, c, g) in [(0.0f32, 0.408f32, cr, 0.0f32), (0.408, 0.544, s(Mat::Plastic, 0xEFE4CB), 0.004), (0.544, 0.68, s(Mat::Plastic, 0x2C3B62), 0.0)] { k.lathe(Vec3::ZERO, &[(rad(a) + g - 0.006, a), (rad(a) + g, a + 0.004), (rad(b) + g, b - 0.004), (rad(b) + g - 0.006, b)], sg, c) } k.lathe(vec3(0.0, 0.68, 0.0), &[(0.027, 0.0), (0.036, 0.008), (0.034, 0.026), (0.016, 0.026), (0.0, 0.004)], sg, s(Mat::Plastic, 0x2C3B62)) });
    k.sb(vec3(0.0, 0.025, 0.0), vec3(0.42, 0.05, 0.42)); k.sc(vec3(0.0, 0.04, 0.0), 0.11, 0.36); k.sc(vec3(0.0, 0.4, 0.0), 0.06, 0.35);
}
fn barrier_road(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); let pl = |h: u32| s(Mat::Plastic, h); let prof = [vec2(-0.25, 0.04), vec2(0.25, 0.04), vec2(0.25, 0.2), vec2(0.105, 0.44), vec2(0.085, 0.88), vec2(-0.085, 0.88), vec2(-0.105, 0.44), vec2(-0.25, 0.2)]; // waisted section; split into two convex halves
    let (lowr, up): (Vec<Vec2>, Vec<Vec2>) = (vec![prof[0], prof[1], prof[2], prof[3], prof[6], prof[7]], vec![prof[6], prof[3], prof[4], prof[5]]);
    for (a, b, c) in [(-0.985f32, 0.2f32, pl(0xEE6345)), (0.2, 0.59, pl(0xEFE4CB)), (0.59, 0.985, pl(0x2C3B62))] { let (w, x) = (b - a - 0.012, (a + b) * 0.5); for q in [&lowr, &up] { let m = slab(q, w, k.bev(0.018), true).ry(PI * 0.5); k.put(m.at(vec3(x, 0.0, 0.0)), c) } }
    if !lo { k.b(vec3(0.0, 0.5, 0.0), vec3(1.95, 0.7, 0.12), 0.0, pl(0x9E4632)); for x in [-0.55f32, 0.0] { k.b(vec3(x, 0.1, 0.0), vec3(0.24, 0.13, 0.515), 0.0, pl(0x6B2C24)) } for z in [-1.0f32, 1.0] { k.b(vec3(-0.4, 0.665, z * 0.095), vec3(0.95, 0.2, 0.024), 0.008, pl(0xF08062)) } k.at(t(-0.4, 0.665, -0.108), |k| k.text(Vec3::ZERO, "KEEP LEFT", 0.105, 0.005, CREAM)); k.at(ry(PI) * t(0.4, 0.665, -0.108), |k| k.text(Vec3::ZERO, "KEEP RIGHT", 0.105, 0.005, CREAM)) }
    // lugs that hook neighbours together, filler cap, amber lamp
    if !lo { for (x, y) in [(-0.99f32, 0.62f32), (-0.99, 0.32), (0.99, 0.47)] { k.b(vec3(x, y, 0.0), vec3(0.05, 0.09, 0.1), 0.01, DARK) } k.c(vec3(-0.72, 0.87, 0.0), 0.05, 0.045, 0.03, 8, 0.0, DARK); } k.b(vec3(0.78, 0.9, 0.0), vec3(0.16, 0.05, 0.1), 0.01, DARK); k.c(vec3(0.78, 0.92, 0.0), 0.066, 0.05, 0.12, 8, 0.02, s(Mat::Emissive, 0xF6A93C).glow(45)); if hi { for x in [-0.6f32, 0.6] { k.b(vec3(x, 0.03, 0.0), vec3(0.3, 0.06, 0.44), 0.01, BLACK) } } else if !lo { k.b(vec3(0.0, 0.03, 0.0), vec3(1.6, 0.06, 0.42), 0.0, BLACK) }
    k.sb(vec3(0.0, 0.15, 0.0), vec3(1.98, 0.3, 0.5)); k.sb(vec3(0.0, 0.58, 0.0), vec3(1.98, 0.62, 0.22));
}
fn planter(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); let ring = |g: f32, y: f32| clipped(1.4, 0.6, 0.15).iter().map(|v| vec3((v.x) * (1.0 - g / 0.7), y, v.y * (1.0 - g / 0.3))).collect::<Vec<_>>();
    let m = prism(&ring(0.05, 0.0), &ring(0.0, 0.5), 0); k.put(if hi { tess(m, 0.4) } else { m }, CONC); k.put(prism(&ring(-0.03, 0.46), &ring(-0.03, 0.57), 3), CONC.k(1.05)); if !lo { k.put(prism(&ring(-0.03, 0.57), &ring(-0.015, 0.585), 2), CONC.k(1.05)); k.put(prism(&ring(0.055, 0.585), &ring(0.055, 0.592), 2), s(Mat::Flat, 0x5E4632)) }
    if hi { for i in 0..7 { let id = i + 3; k.put(rough(vec3(0.16, 0.06, 0.13), 0.02, 0.02, id).at(vec3(-0.5 + 0.16 * i as f32, 0.6, j2(id, 2) * 0.12)), s(Mat::Flat, 0x6B5038)) } }
    k.put(prism(&ring(0.038, 0.13), &ring(0.028, 0.23), 0), TEAL.mat(Mat::Flat)); if !lo { k.at(t(0.3, 0.345, -0.302) * rx(-0.1), |k| k.mark(Vec3::ZERO, 0.15, 0.012, INK)) }
    // leafy mound, then flowers in two colours
    let mut m = MeshData::new(); let n = match k.lod { 0 => 56, 1 => 16, _ => 6 }; for i in 0..n { let id = i + 50; let x = (i as f32 + 0.5) / n as f32 * 1.2 - 0.6; let e = (1.0 - (x / 0.68).powi(2)).max(0.1).sqrt(); let a = j2(id, 1) * 1.5; let nn = vec3(x * 0.6, 0.55 + 0.5 * a.cos(), a.sin()).normalize(); let l = h2(id, 4); leaf(&mut m, vec3(x, 0.62 + 0.16 * e * a.cos(), a.sin() * 0.2), nn, h2(id, 3) * TAU, if hi { 0.25 } else if lo { 0.7 } else { 0.46 }, mix_rgb([78, 126, 56], [150, 190, 82], l), 40, 220) }
    let nf = match k.lod { 0 => 16, 1 => 8, _ => 0 }; for i in 0..nf { let id = i + 90; let x = (i as f32 + 0.5) / nf as f32 * 1.1 - 0.55 + j2(id, 1) * 0.05; let c = [[244, 236, 214], [240, 120, 88], [236, 176, 70]][(h2(id, 2) * 2.99) as usize]; let h = if hi { 0.27 + 0.07 * h2(id, 3) } else { 0.32 }; let q = card(h, h).ry(h2(id, 5) * PI).rx(j2(id, 6) * 0.2).card_paint(Mat::Flower, c, 70).map(|v| { v.set_n(vec3(0.1, 1.0, -0.15)); }); m.append(&q.at(vec3(x, 0.6 + 0.05 * h2(id, 7), j2(id, 4) * 0.16))); }
    k.raw(m); k.sb(vec3(0.0, 0.29, 0.0), vec3(1.42, 0.58, 0.64));
}
fn market_stall(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); k.jit = 0.08; let f = -Vec3::Z; let cl = s(Mat::Fabric, 0xF4EFE4).tint(); let cr = s(Mat::Fabric, 0xF1E7CF);
    // counter: plank front, thick top with a clipped end
    let n = if lo { 1 } else { 9 }; for i in 0..n { let w = 2.66 / n as f32; let x = -1.33 + (i as f32 + 0.5) * w; brd(k, vec3(x, 0.03 + h2(i, 2) * 0.02, -0.52), vec3(x + j2(i, 1) * 0.008, 0.86, -0.53), f, w - 0.012, 0.03, 0.008, 0.0, if h2(i, 4) > 0.7 { TIMBER_G } else { TIMBER }) }
    if !lo { for e in [-1.0f32, 1.0] { k.b(vec3(e * 1.31, 0.44, 0.0), vec3(0.04, 0.84, 1.02), 0.008, TIMBER.k(0.92)) } k.b(vec3(0.0, 0.3, 0.05), vec3(2.6, 0.035, 0.9), 0.0, TIMBER_G) }
    let top = clipped(2.86, 1.24, 0.2).iter().map(|v| vec2(v.x, -v.y)).collect::<Vec<_>>(); k.put(slab(&top, 0.06, k.bev(0.012), true).rx(PI * 0.5).at(vec3(0.0, 0.89, 0.0)), TIMBER.k(1.06));
    // posts and rails
    for x in [-1.42f32, 1.42] { for (z, h) in [(-0.66f32, 2.02f32), (0.62, 2.55)] { k.at(t(x, 0.0, z) * rz(j2((x * 9.0) as i32, (z * 9.0) as i32) * 0.012), |k| { let m = plank(0.085, h, 0.085, k.bev(0.012), 0.0, 2); k.put(m, TIMBER_D.k(1.15)); if !lo { k.b(vec3(0.0, 0.05, 0.0), vec3(0.13, 0.1, 0.13), 0.012, INK_W) } }) } if !lo { k.beam(vec3(x, 1.92, -0.7), vec3(x, 2.42, 0.66), 0.06, 0.08, 0.0, TIMBER_D.k(1.1)) } } if !lo { k.beam(vec3(-1.5, 2.0, -0.62), vec3(1.5, 2.0, -0.62), 0.07, 0.09, 0.012, TIMBER_D.k(1.1)); k.beam(vec3(-1.5, 2.525, 0.6), vec3(1.5, 2.525, 0.6), 0.07, 0.09, 0.012, TIMBER_D.k(1.1)) }
    // awning in 3:1 stripes, sagging between the rails, scalloped front hem
    let mut x = -1.6f32; let mut i = 0; let mut cut = vec![]; let fat = if lo { 2.0 } else { 1.0 }; while x < 1.59 { let w = fat * if i % 2 == 0 { 0.48 } else { 0.16 }; cut.push((x, (x + w).min(1.6), i % 2 == 0)); x += w; i += 1 } let nv = match k.lod { 0 => 5, 1 => 3, _ => 1 };
    let pt = |x: f32, v: f32| { let z = lerp(-1.28, 0.78, v); let y = lerp(1.93, 2.7, v) - 0.10 * (v * PI).sin() - 0.03 * (x / 1.6 * PI * 0.5 + PI * 0.5).sin() * (v * PI).sin(); vec3(x, y, z) };
    let mut a = [MeshData::new(), MeshData::new()]; for (x0, x1, tn) in &cut { let m = &mut a[*tn as usize]; let us = if hi && *tn { vec![*x0, (*x0 + *x1) * 0.5, *x1] } else { vec![*x0, *x1] }; let top = grid(&us, &lin(1.0, 0.0, nv), 80.0, |u, v| pt(u, v)); m.append(&thick(top.map(|v| if v.n().y < 0.0 { let q = -v.n(); v.set_n(q) }).at(Vec3::ZERO), 0.006));
        let q = if hi { 6 } else { 3 }; if !lo { let (c, r) = ((*x0 + *x1) * 0.5, (*x1 - *x0) * 0.5); let mut o = vec![vec2(*x1, 0.0), vec2(*x0, 0.0), vec2(*x0, -0.13)]; for i in 1..q { let t = PI + i as f32 / q as f32 * PI; o.push(vec2(c + r * t.cos(), -0.13 + t.sin() * r.min(0.11))) } o.push(vec2(*x1, -0.13)); let t = triangulate(&o); let mut s = MeshData::new(); for v in &o { s.verts.push(Vertex::new(vec3(v.x, 1.93 + v.y, -1.285 - v.y * 0.12), f, *v)) } s.idx = t; m.append(&thick(s, 0.006)); } }
    let [b, w] = a; k.put(fix(b), cr); k.put(fix(w), cl);
    // name board on the counter front
    if !lo { let m = slab(&clipped(1.86, 0.32, 0.075), 0.03, k.bev(0.008), false); k.put(m.at(vec3(0.0, 0.52, -0.562)), INK_W); k.text(vec3(0.0, 0.52, -0.578), "PEARS TODAY", 0.165, 0.008, CREAM) }
    // produce crates tipped toward the customer
    let fr = [(0xC9C24A, 0x9FB24A), (0xE2693E, 0xE88B3C), (0x8A4A72, 0x6F3D63)]; for (i, x) in [-0.92f32, 0.0, 0.92].into_iter().enumerate() { let (a, b) = fr[i]; if lo { k.b(vec3(x, 1.0, -0.22), vec3(0.76, 0.18, 0.54), 0.0, s(Mat::Flat, a)); continue } k.at(t(x, 0.98, -0.22) * ry(j2(i as i32, 60) * 0.05) * rx(-0.24), |k| { k.b(vec3(0.0, 0.02, 0.0), vec3(0.78, 0.03, 0.56), 0.0, TIMBER_G); for z in [-0.28f32, 0.28] { k.b(vec3(0.0, 0.085, z), vec3(0.8, 0.13, 0.025), 0.005, TIMBER_G.k(1.08)) } for q in [-0.4f32, 0.4] { k.b(vec3(q, 0.085, 0.0), vec3(0.025, 0.13, 0.56), 0.005, TIMBER_G.k(1.04)) }
        if hi { for r in 0..3 { for c in 0..5 { let id = r * 5 + c + i as i32 * 20; let rr = 0.072 + 0.012 * h2(id, 1); let m = sphere(rr, 6).map(|v| { let n = v.p(); v.set_n(n) }).scaled(vec3(1.0, 1.0 + 0.15 * h2(id, 2), 1.0)).ry(h2(id, 3) * 3.0); k.put(m.at(vec3(-0.3 + 0.15 * c as f32 + (r % 2) as f32 * 0.04, 0.12 + 0.035 * h2(id, 4), -0.18 + 0.17 * r as f32)), s(Mat::Flat, if h2(id, 5) > 0.5 { a } else { b })) } } } else { k.b(vec3(0.0, 0.1, 0.0), vec3(0.72, 0.16, 0.5), 0.0, s(Mat::Flat, a)) } }) }
    if hi { k.at(t(1.18, 0.92, 0.32), |k| { k.b(vec3(0.0, 0.05, 0.0), vec3(0.26, 0.1, 0.22), 0.012, TEAL); k.rod(vec3(0.0, 0.1, 0.0), vec3(0.0, 0.2, 0.0), 0.014, 6, GALV); k.lathe(vec3(0.0, 0.19, 0.0), &[(0.0, 0.0), (0.1, 0.01), (0.15, 0.045), (0.14, 0.045), (0.0, 0.02)], 10, CHROME) }); for (i, (x, h)) in [(-1.12f32, 0.3f32), (-0.95, 0.22)].into_iter().enumerate() { k.put(rough(vec3(0.3, h, 0.26), 0.05, 0.02, i as i32 + 7).at(vec3(x - 0.1 * i as f32, h * 0.5 - 0.01 + 0.3 * i as f32, 0.8 - 0.05 * i as f32)), s(Mat::Fabric, 0xCDB88C)) } }
    k.sb(vec3(0.0, 0.46, 0.0), vec3(2.86, 0.92, 1.24)); k.sramp(vec3(0.0, 1.95, -1.28), vec3(0.0, 2.68, 0.78), 3.2, 0.06); for x in [-1.42f32, 1.42] { k.sb(vec3(x, 1.05, -0.66), vec3(0.09, 2.1, 0.09)); k.sb(vec3(x, 1.25, 0.62), vec3(0.09, 2.5, 0.09)) }
}

// ---------- playground ----------
fn slide(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); let c = TEAL; let bar = s(Mat::MetalPainted, 0xEE6345); let nv = match k.lod { 0 => 16, 1 => 8, _ => 3 };
    let path = |v: f32| -> (f32, f32) { let z = lerp(0.88, -1.95, v); let y = keys(&[(0.0, 1.83), (0.08, 1.80), (0.86, 0.36), (1.0, 0.24)], v); (z, y) }; let sec: &[(f32, f32)] = if lo { &[(-0.36, 0.2), (-0.32, 0.0), (0.32, 0.0), (0.36, 0.2)] } else { &[(-0.4, 0.2), (-0.36, 0.215), (-0.335, 0.17), (-0.31, 0.03), (-0.26, 0.0), (0.26, 0.0), (0.31, 0.03), (0.335, 0.17), (0.36, 0.215), (0.4, 0.2)] };
    let us: Vec<f32> = (0..sec.len()).map(|i| i as f32).collect(); let m = grid(&us, &lin(0.0, 1.0, nv), 50.0, |u, v| { let (x, h) = sec[u as usize]; let (z, y) = path(v); vec3(x, y + h, z) }); k.put(thick(m, 0.012), c);
    if !lo { for v in [0.3f32, 0.62] { let (z, y) = path(v); for x in [-0.36f32, 0.36] { k.rod(vec3(x, y + 0.02, z), vec3(x * 1.25, -0.25, z), 0.026, 7, bar) } } let (z, _) = path(0.95); k.b(vec3(0.0, 0.05, z), vec3(0.5, 0.34, 0.1), 0.02, bar) }
    // platform and ladder, with a clipped number panel each side
    k.b(vec3(0.0, 1.8, 1.24), vec3(0.86, 0.07, 0.8), 0.015, TIMBER); for x in [-0.42f32, 0.42] { for z in [0.88f32, 1.6] { k.rod(vec3(x, -0.35, z), vec3(x, 2.62, z), 0.032, 8, bar) } if lo { k.rod(vec3(x, 1.8, 1.72), vec3(x, 0.0, 2.3), 0.03, 4, bar) } else { k.pipe(&[vec3(x, 2.6, 0.88), vec3(x, 2.62, 1.6), vec3(x, 1.8, 1.72), vec3(x, -0.3, 2.3)], 0.12, 0.03, 8, bar) } let m = slab(&clipped(0.62, 0.5, 0.12), 0.03, k.bev(0.008), true).ry(PI * 0.5); k.put(m.at(vec3(x, 2.16, 1.24)), MUSTARD) }
    k.at(ry(-PI * 0.5) * t(1.24, 2.16, -0.438), |k| k.text(Vec3::ZERO, "3", 0.3, 0.006, INK)); k.at(ry(PI * 0.5) * t(-1.24, 2.16, -0.438), |k| k.text(Vec3::ZERO, "3", 0.3, 0.006, INK));
    k.rod(vec3(-0.42, 2.61, 0.88), vec3(0.42, 2.61, 0.88), 0.03, 8, bar); for i in 0..if lo { 0 } else { 5 } { let v = (i as f32 + 0.6) / 5.0; let y = 1.72 * v; let z = lerp(2.22, 1.74, y / 1.8); k.b(vec3(0.0, y, z), vec3(0.84, 0.045, 0.14), 0.01, TIMBER) } if hi { for x in [-0.42f32, 0.42] { for z in [0.88f32, 1.6] { k.dome(vec3(x, 2.62, z), 0.042, 0.04, 8, INK) } } }
    k.sramp(vec3(0.0, 0.26, -1.95), vec3(0.0, 0.38, -1.55), 0.74, 0.1); k.sramp(vec3(0.0, 0.38, -1.55), vec3(0.0, 1.84, 0.86), 0.74, 0.1); k.sb(vec3(0.0, 1.8, 1.24), vec3(0.9, 0.08, 0.8)); k.sramp(vec3(0.0, 0.0, 2.3), vec3(0.0, 1.82, 1.66), 0.84, 0.12); for x in [-0.42f32, 0.42] { k.sb(vec3(x, 2.22, 1.24), vec3(0.06, 0.8, 0.78)); k.sb(vec3(x, 0.88, 1.24), vec3(0.06, 1.76, 0.06)) }
}
fn swing_set(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); let fr = s(Mat::MetalPainted, 0x2F9C98); k.rod(vec3(-1.86, 2.36, 0.0), vec3(1.86, 2.36, 0.0), 0.055, 9, fr); if !lo { for x in [-1.87f32, 1.87] { k.rod(vec3(x - 0.02, 2.36, 0.0), vec3(x + 0.02, 2.36, 0.0), 0.075, 9, INK) } }
    for e in [-1.0f32, 1.0] { for z in [-1.0f32, 1.0] { let (a, b) = (vec3(e * 1.68, 2.34, 0.0), vec3(e * 1.86, -0.3, z * 0.92)); k.rod(a, b, 0.045, 8, fr); let q = |y: f32| a.lerp(b, (2.34 - y) / 2.64); if !lo { k.bands(q(0.25), q(0.8), 0.052, 8) } let d = b - a; k.sbr((a + b) * 0.5, vec3(0.09, 0.09, d.length()), Quat::from_rotation_arc(Vec3::Z, d.normalize())) } if !lo { k.rod(vec3(e * 1.775, 1.0, -0.46), vec3(e * 1.775, 1.0, 0.46), 0.028, 7, fr); let m = slab(&clipped(0.5, 0.32, 0.08), 0.02, k.bev(0.005), true).ry(PI * 0.5); k.put(m.at(vec3(e * 1.72, 1.86, 0.0)), CORAL) } }
    k.sb(vec3(0.0, 2.36, 0.0), vec3(3.8, 0.11, 0.11));
    // one plank seat mid-sway, one tyre-rubber sling
    for (i, (x, a, tw)) in [(-0.72f32, 0.16f32, 0.05f32), (0.76, -0.05, -0.14)].into_iter().enumerate() { k.at(t(x, 2.31, 0.0) * rx(a), |k| { for e in [-0.23f32, 0.23] { let ce = |y: f32| vec3(e * (1.0 - 0.0 * y), -y, e * tw); if hi { k.b(vec3(e, 0.0, 0.0), vec3(0.05, 0.1, 0.05), 0.0, DARK) } let n = if hi { 9 } else { 1 }; let mut l0 = vec![]; let mut l1 = vec![]; for j in 0..n { let (y0, y1) = (0.03 + 1.76 * j as f32 / n as f32, 0.03 + 1.76 * (j + 1) as f32 / n as f32); if j % 2 == 0 { l0.push((ce(y0), ce(y1))) } else { l1.push((ce(y0), ce(y1))) } } let w = if hi { 0.026 } else { 0.03 }; k.put(wires(&l0, w, Vec3::X), GALV); if !l1.is_empty() { k.put(wires(&l1, w, Vec3::Z), GALV) } else if !lo { k.put(wires(&l0, w, Vec3::Z), GALV) } if hi { k.put(wires(&[(ce(0.03), ce(1.79))], 0.01, vec3(0.7, 0.0, 0.7)), GALV) } }
        if i == 0 { k.at(t(0.0, -1.81, 0.0) * ry(tw), |k| { k.b(Vec3::ZERO, vec3(0.56, 0.045, 0.24), 0.012, CORAL_W); if hi { for e in [-0.22f32, 0.22] { k.b(vec3(e, -0.032, 0.0), vec3(0.04, 0.025, 0.2), 0.0, DARK) } } }) } else { let m = grid(&lin(-1.0, 1.0, if hi { 8 } else { 3 }), &[0.0, 1.0], 80.0, |u, v| vec3(u * 0.235, -1.79 - 0.1 * (1.0 - u * u), u * 0.235 * tw + (0.5 - v) * 0.2)); k.put(thick(m, 0.012), BLACK.k(1.3)) } }) } // the seats have no collider: they hang at knee height and give way
}
fn basketball_hoop(k: &mut K) {
    let lo = k.lod == 2; let hi = k.hi(); k.b(vec3(0.0, 0.0, 0.66), vec3(0.72, 0.3, 0.72), 0.04, CONC); k.rod(vec3(0.0, 0.1, 0.66), vec3(0.0, 3.35, 0.66), 0.085, 10, INK); k.bands(vec3(0.0, 0.6, 0.66), vec3(0.0, 1.5, 0.66), 0.097, 10); k.pipe(&[vec3(0.0, 3.2, 0.66), vec3(0.0, 3.62, 0.62), vec3(0.0, 3.68, 0.1)], 0.25, 0.07, 9, INK);
    if !lo { for x in [-0.42f32, 0.42] { k.beam(vec3(0.0, 2.9, 0.62), vec3(x, 3.25, 0.05), 0.045, 0.045, 0.0, INK) } k.b(vec3(0.0, 3.45, 0.06), vec3(1.1, 0.08, 0.05), 0.0, DARK); k.b(vec3(0.0, 3.0, 0.06), vec3(0.5, 0.2, 0.05), 0.0, DARK) }
    let bd = |w: f32, h: f32| clipped(w, h, 0.25); k.put(slab(&bd(1.84, 1.16), 0.05, k.bev(0.012), true).at(vec3(0.0, 3.42, 0.0)), CORAL); k.put(slab(&bd(1.72, 1.04), 0.012, 0.0, false).at(vec3(0.0, 3.42, -0.028)), CREAM_W);
    k.at(t(0.0, 3.3, -0.034) * ry(PI), |k| { let (w, h) = (0.3, 0.23); k.line(&[vec2(-w, -h), vec2(w, -h), vec2(w, h), vec2(-w, h), vec2(-w, -h)], 0.05, 0.004, t(0.0, 0.0, 0.0), INK); }); if !lo { k.mark(vec3(-0.6, 3.72, -0.034), 0.2, 0.005, TEAL) }
    let o = vec3(0.0, 3.05, -0.36); let rim = s(Mat::MetalPainted, 0xE9512F); if lo { k.b(o, vec3(0.44, 0.03, 0.44), 0.0, rim) } else { k.ring(o, 0.235, 0.017, 16, rim) } k.b(vec3(0.0, 3.05, -0.075), vec3(0.2, 0.12, 0.09), 0.012, s(Mat::MetalPainted, 0xD8482A)); if !lo { for x in [-0.09f32, 0.09] { k.beam(vec3(x, 2.96, -0.04), vec3(x, 3.04, -0.16), 0.02, 0.02, 0.0, DARK) } }
    // net: two tapering families of cord
    let n = if hi { 10 } else { 6 }; if !lo { let rr = [0.225f32, 0.185, 0.15, 0.135]; let mut m = MeshData::new(); for d in [0.5f32, -0.5] { for i in 0..n { for r in 0..3 { let p = |q: usize| { let a = (i as f32 + d * q as f32) / n as f32 * TAU; o + vec3(a.cos() * rr[q], -0.14 * q as f32, a.sin() * rr[q]) }; let (a, b) = (p(r), p(r + 1)); let c = (a + b) * 0.5 - o; m.append(&wires(&[(a, b)], if hi { 0.013 } else { 0.02 }, vec3(c.x, 0.0, c.z).normalize())); } } } k.put(m, s(Mat::Fabric, 0xF1EBDC)) }
    k.sb(vec3(0.0, 0.0, 0.66), vec3(0.72, 0.3, 0.72)); k.sc(vec3(0.0, 0.1, 0.66), 0.095, 3.6); k.sb(vec3(0.0, 3.42, 0.0), vec3(1.84, 1.16, 0.08)); k.sb(vec3(0.0, 3.66, 0.35), vec3(0.14, 0.14, 0.6)); for e in [-1.0f32, 1.0] { k.sb(o + vec3(e * 0.235, 0.0, 0.0), vec3(0.04, 0.04, 0.47)) } k.sb(o + vec3(0.0, 0.0, -0.235), vec3(0.47, 0.04, 0.04));
}

pub static PROPS: &[Prop] = &[
    px("fence_wood", fence_wood, 2.6, 2.6, true, false), px("fence_picket", fence_picket, 1.4, 1.3, true, false), px("fence_chain", fence_chain, 2.8, 5.2, true, false), px("hedge", hedge, 2.7, 2.0, true, false), px("wall_stone", wall_stone, 2.6, 2.0, true, false), px("wall_stone.b", wall_stone_b, 2.6, 2.0, true, false), px("wall_stone.c", wall_stone_c, 2.6, 2.0, true, false),
    px("lamp_post", lamp_post, 2.6, 1.3, true, false), px("power_pole", power_pole, 4.5, 2.6, true, false), px("sign_road", sign_road, 1.4, 1.6, true, false),
    px("mailbox", mailbox, 0.7, 0.7, true, false), px("dumpster", dumpster, 1.3, 1.0, true, false), px("trash_can", trash_can, 0.6, 0.6, true, false), px("billboard", billboard, 4.6, 4.0, true, false), px("gas_pump", gas_pump, 1.0, 0.9, true, false), px("gas_canopy", gas_canopy, 6.5, 5.0, true, false), px("gas_canopy_roof", gas_canopy_roof, 6.5, 5.0, false, false), px("gas_canopy_frame", gas_canopy_frame, 6.5, 5.0, true, false),
    px("traffic_cone", traffic_cone, 0.45, 0.5, true, false), px("barrier_road", barrier_road, 1.2, 1.3, true, false), px("planter", planter, 0.8, 0.8, true, false), px("market_stall", market_stall, 2.0, 1.5, true, false),
    px("slide", slide, 2.2, 1.5, true, false), px("swing_set", swing_set, 2.4, 1.4, true, false), px("basketball_hoop", basketball_hoop, 2.0, 1.3, true, false),
];
