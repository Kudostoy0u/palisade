//! Sculpting toolkit for characters: sparse surface nets, attribute-aware reduction, crisp paint cuts,
//! surface-conforming straps/patches and profile tables. Everything here works in model space (bind pose).
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use rayon::prelude::*;
use std::collections::HashMap;

pub type Rgb = [u8; 3];
pub type Field<'a> = dyn Fn(Vec3) -> f32 + Sync + 'a;

/// Mirror helper: right-hand side position (+X) of `p`.
pub fn ax(p: Vec3) -> Vec3 { vec3(p.x.abs(), p.y, p.z) }
pub fn bump(x: f32, w: f32) -> f32 { let q = x / w; (-q * q).exp() }

/// Table of N channels keyed by one coordinate; monotone-ish smooth interpolation, resampled uniformly for speed.
pub struct Prof<const N: usize> { lo: f32, k: f32, t: Vec<[f32; N]> }
impl<const N: usize> Prof<N> {
    /// rows: (key ascending, channels)
    pub fn new(rows: &[(f32, [f32; N])]) -> Self {
        const S: usize = 160;
        let (lo, hi) = (rows[0].0, rows[rows.len() - 1].0);
        let n = rows.len();
        // finite-difference tangents, limited to avoid overshoot
        let tan = |i: usize, c: usize| -> f32 {
            if i == 0 || i + 1 == n { return 0.0 }
            let (a, b) = ((rows[i].1[c] - rows[i - 1].1[c]) / (rows[i].0 - rows[i - 1].0), (rows[i + 1].1[c] - rows[i].1[c]) / (rows[i + 1].0 - rows[i].0));
            if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
        };
        let end = |i: usize, c: usize| -> f32 {
            if n < 2 { return 0.0 }
            if i == 0 { (rows[1].1[c] - rows[0].1[c]) / (rows[1].0 - rows[0].0) } else if i + 1 == n { (rows[i].1[c] - rows[i - 1].1[c]) / (rows[i].0 - rows[i - 1].0) } else { tan(i, c) }
        };
        let t = (0..=S).map(|s| {
            let x = lerp(lo, hi, s as f32 / S as f32);
            let i = rows.iter().rposition(|r| r.0 <= x).unwrap_or(0).min(n.saturating_sub(2));
            let h = rows[i + 1].0 - rows[i].0; let u = ((x - rows[i].0) / h).clamp(0.0, 1.0);
            let (u2, u3) = (u * u, u * u * u);
            std::array::from_fn(|c| (2.0 * u3 - 3.0 * u2 + 1.0) * rows[i].1[c] + (u3 - 2.0 * u2 + u) * h * end(i, c) + (3.0 * u2 - 2.0 * u3) * rows[i + 1].1[c] + (u3 - u2) * h * end(i + 1, c))
        }).collect();
        Prof { lo, k: S as f32 / (hi - lo), t }
    }
    pub fn at(&self, x: f32) -> [f32; N] {
        let f = ((x - self.lo) * self.k).clamp(0.0, self.t.len() as f32 - 1.001); let i = f as usize; let u = f - i as f32;
        std::array::from_fn(|c| self.t[i][c] + (self.t[i + 1][c] - self.t[i][c]) * u)
    }
    pub fn lo(&self) -> f32 { self.lo }
    pub fn hi(&self) -> f32 { self.lo + (self.t.len() - 1) as f32 / self.k }
}

/// Signed radial distance to a superellipse with separate front/back depth. u right, v forward.
pub fn super_ell(u: f32, v: f32, a: f32, front: f32, back: f32, n: f32) -> f32 {
    let b = if v > 0.0 { front } else { back };
    let r = (u * u + v * v).sqrt(); if r < 1e-5 { return -a.min(b) }
    let k = ((u.abs() / a).powf(n) + (v.abs() / b).powf(n)).powf(1.0 / n);
    r * (1.0 - 1.0 / k.max(0.05)) * 0.92
}

pub fn grad(f: &Field, p: Vec3, e: f32) -> Vec3 {
    // tetrahedral differences
    let (a, b, c, d) = (vec3(1., -1., -1.), vec3(-1., -1., 1.), vec3(-1., 1., -1.), vec3(1., 1., 1.));
    (a * f(p + a * e) + b * f(p + b * e) + c * f(p + c * e) + d * f(p + d * e)) / (4.0 * e)
}
/// Move `p` onto the iso-surface f = iso. Returns (point, normal).
pub fn project(f: &Field, mut p: Vec3, iso: f32) -> (Vec3, Vec3) {
    let mut n = Vec3::Y;
    for _ in 0..7 { let g = grad(f, p, 0.002); n = g.normalize_or(n); let s = (f(p) - iso) / g.length().max(0.35); p -= n * s.clamp(-0.03, 0.03); if s.abs() < 1e-4 { break } }
    (p, grad(f, p, 0.004).normalize_or(n))
}
/// March from `o` along `d` until the surface f = iso is hit (start outside).
pub fn cast(f: &Field, o: Vec3, d: Vec3, max: f32, iso: f32) -> Option<Vec3> {
    let mut t = 0.0; let mut prev = f(o) - iso;
    while t < max { let step = (prev * 0.6).clamp(0.002, 0.02); t += step; let v = f(o + d * t) - iso; if v <= 0.0 { let k = prev / (prev - v).max(1e-6); return Some(o + d * (t - step + step * k)) } prev = v; }
    None
}

/// Surface nets on a sparse block grid. Normals come from the field gradient with radius `ne`.
pub fn nets(lo: Vec3, hi: Vec3, cell: f32, ne: f32, f: &Field) -> MeshData {
    const B: usize = 4;
    let d = ((hi - lo) / cell).ceil().as_uvec3() + 2;
    let (nx, ny, nz) = (d.x as usize, d.y as usize, d.z as usize);
    let at = |i: usize, j: usize, k: usize| lo + vec3(i as f32, j as f32, k as f32) * cell;
    let mut g = vec![1.0f32; nx * ny * nz];
    let skip = cell * B as f32 * 0.87 * 2.0;
    g.par_chunks_mut(nx * ny * B).enumerate().for_each(|(bk, slab)| {
        let k0 = bk * B; let ks = slab.len() / (nx * ny);
        for j0 in (0..ny).step_by(B) { for i0 in (0..nx).step_by(B) {
            let c = at(i0, j0, k0) + Vec3::splat(cell * (B as f32 - 1.0) * 0.5); let v = f(c); let far = v.abs() > skip;
            for k in 0..ks { for j in j0..(j0 + B).min(ny) { for i in i0..(i0 + B).min(nx) { slab[k * nx * ny + j * nx + i] = if far { v } else { f(at(i, j, k0 + k)) } } } }
        } }
    });
    let id = |i: usize, j: usize, k: usize| k * nx * ny + j * nx + i;
    let mut vid = vec![u32::MAX; g.len()];
    let mut m = MeshData::new();
    for k in 0..nz - 1 { for j in 0..ny - 1 { for i in 0..nx - 1 {
        let c: [f32; 8] = std::array::from_fn(|q| g[id(i + (q & 1), j + (q >> 1 & 1), k + (q >> 2))]);
        let neg = c.iter().filter(|x| **x < 0.0).count(); if neg == 0 || neg == 8 { continue }
        let (mut s, mut n) = (Vec3::ZERO, 0.0);
        for a in 0..8usize { for bit in [1usize, 2, 4] { let b = a | bit; if b == a || (c[a] < 0.0) == (c[b] < 0.0) { continue }
            let t = c[a] / (c[a] - c[b]); let q = |a: usize| vec3((a & 1) as f32, (a >> 1 & 1) as f32, (a >> 2) as f32); s += q(a).lerp(q(b), t); n += 1.0 } }
        vid[id(i, j, k)] = m.verts.len() as u32; m.verts.push(Vertex::new(at(i, j, k) + s / n * cell, Vec3::Y, Vec2::ZERO));
    } } }
    for k in 1..nz - 1 { for j in 1..ny - 1 { for i in 1..nx - 1 {
        let a = g[id(i, j, k)] < 0.0;
        for x in 0..3 {
            let (b, q) = match x {
                0 => (id(i + 1, j, k), [id(i, j - 1, k - 1), id(i, j, k - 1), id(i, j, k), id(i, j - 1, k)]),
                1 => (id(i, j + 1, k), [id(i - 1, j, k - 1), id(i - 1, j, k), id(i, j, k), id(i, j, k - 1)]),
                _ => (id(i, j, k + 1), [id(i - 1, j - 1, k), id(i, j - 1, k), id(i, j, k), id(i - 1, j, k)]),
            };
            if a == (g[b] < 0.0) { continue }
            let v = q.map(|x| vid[x]); if v.contains(&u32::MAX) { continue }
            // split along the shorter diagonal: cleaner creases
            let l = |a: u32, b: u32| m.verts[a as usize].p().distance_squared(m.verts[b as usize].p());
            let t = if l(v[0], v[2]) <= l(v[1], v[3]) { [v[0], v[1], v[2], v[0], v[2], v[3]] } else { [v[0], v[1], v[3], v[1], v[2], v[3]] };
            if a { m.idx.extend(t) } else { m.idx.extend([t[0], t[2], t[1], t[3], t[5], t[4]]) }
        }
    } } }
    m.verts.par_iter_mut().for_each(|v| {
        let p0 = v.p(); let mut p = p0; let e = cell * 0.35;
        for _ in 0..2 { let gr = grad(f, p, e); let l = gr.length(); if l < 0.2 { break } p -= gr / l * (f(p) / l.max(0.5)).clamp(-e, e); }
        if p.distance(p0) > cell { p = p0 }
        v.pos = p.into(); v.set_n(grad(f, p, ne).normalize_or(Vec3::Y));
    });
    m
}

/// Quadric reduction to `target` triangles. `imp(p)` >= 0 scales how much normal detail matters there.
pub fn reduce(m: &MeshData, target: usize, imp: &Field) -> MeshData {
    if m.tris() <= target { return m.clone() }
    let Ok(ad) = meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&m.verts), 32, 0) else { return m.clone() };
    let at: Vec<f32> = m.verts.iter().flat_map(|v| { let n = v.n() * imp(v.p()); [n.x, n.y, n.z] }).collect();
    let idx = meshopt::simplify_with_attributes_and_locks(&m.idx, &ad, &at, &[1.0; 3], 12, &vec![false; m.verts.len()], target * 3, 1.0, meshopt::SimplifyOptions::None, None);
    let mut o = m.clone(); o.idx = idx; unfold(&mut o); let mut o = o.compact(); right_normals(&mut o); o
}
/// Reduction can fold a sliver over its neighbour: the face then points into the body and is culled, which reads as a black notch.
/// Swap the edge it shares with a neighbour wherever that leaves both faces pointing the way their vertex normals do.
fn unfold(m: &mut MeshData) {
    let side = |m: &MeshData, t: [u32; 3]| { let q = t.map(|i| m.verts[i as usize]); let g = (q[1].p() - q[0].p()).cross(q[2].p() - q[0].p()); let n = q[0].n() + q[1].n() + q[2].n(); (g.normalize_or_zero().dot(n.normalize_or_zero()), g.length()) };
    for _ in 0..6 {
        let mut edge: std::collections::BTreeMap<(u32, u32), usize> = Default::default();
        for (i, t) in m.idx.chunks_exact(3).enumerate() { for k in 0..3 { edge.insert((t[k], t[(k + 1) % 3]), i); } }
        let nt = m.idx.len() / 3; let mut used = vec![false; nt]; let mut swaps = 0;
        for i in 0..nt {
            if used[i] { continue } let t = [m.idx[i * 3], m.idx[i * 3 + 1], m.idx[i * 3 + 2]]; if side(m, t).0 >= 0.0 { continue }
            let mut best: Option<(f32, usize, [u32; 3], [u32; 3])> = None;
            for k in 0..3 { let (a, b, c) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]); let Some(&j) = edge.get(&(b, a)) else { continue }; if used[j] || j == i { continue }
                let Some(&d) = m.idx[j * 3..j * 3 + 3].iter().find(|x| **x != a && **x != b) else { continue }; if d == c || edge.contains_key(&(c, d)) || edge.contains_key(&(d, c)) { continue }
                let (n0, n1) = ([a, d, c], [d, b, c]); let (s0, s1) = (side(m, n0), side(m, n1)); let q = s0.0.min(s1.0); if q > 0.15 && s0.1.min(s1.1) > 1e-9 && best.as_ref().map_or(true, |x| q > x.0) { best = Some((q, j, n0, n1)) } }
            if let Some((_, j, n0, n1)) = best { m.idx[i * 3..i * 3 + 3].copy_from_slice(&n0); m.idx[j * 3..j * 3 + 3].copy_from_slice(&n1); used[i] = true; used[j] = true; swaps += 1; }
        }
        if swaps == 0 { break }
    }
    // what no swap can mend: pull one corner of the folded face onto its neighbour, if fewer faces around it point the wrong way afterwards
    for _ in 0..4 {
        let nt = m.idx.len() / 3; let tri = |m: &MeshData, i: usize| [m.idx[i * 3], m.idx[i * 3 + 1], m.idx[i * 3 + 2]]; let bad: Vec<usize> = (0..nt).filter(|&i| side(m, tri(m, i)).0 < -0.1).collect(); if bad.is_empty() { break }
        let mut fan: Vec<Vec<usize>> = vec![vec![]; m.verts.len()]; for (k, v) in m.idx.iter().enumerate() { fan[*v as usize].push(k / 3) }
        let mut touched = vec![false; m.verts.len()]; let mut done = 0;
        for i in bad {
            let t = tri(m, i); if t.iter().any(|v| touched[*v as usize]) { continue } let mut best: Option<(i32, f32, u32, u32)> = None;
            for k in 0..3 { for (u, v) in [(t[k], t[(k + 1) % 3]), (t[(k + 1) % 3], t[k])] { let len = m.verts[u as usize].p().distance(m.verts[v as usize].p()); if len > 0.030 { continue }
                let (mut was, mut now) = (0, 0); for &j in &fan[u as usize] { let q = tri(m, j); was += (side(m, q).0 < 0.0) as i32; if q.contains(&v) { continue } let q = q.map(|x| if x == u { v } else { x }); let r = side(m, q); now += (r.0 < 0.05 || r.1 < 1e-9) as i32 }
                let gain = was - now; if gain > 0 && best.map_or(true, |b| gain > b.0 || gain == b.0 && len < b.1) { best = Some((gain, len, u, v)) } } }
            if let Some((_, _, u, v)) = best { for &j in &fan[u as usize] { for x in tri(m, j) { touched[x as usize] = true } for k in 0..3 { if m.idx[j * 3 + k] == u { m.idx[j * 3 + k] = v } } } done += 1; }
        }
        m.idx = m.idx.chunks_exact(3).filter(|t| t[0] != t[1] && t[1] != t[2] && t[2] != t[0]).flatten().copied().collect(); if done == 0 { break }
    }
}
/// On a thin sheet the reduction can leave a corner of the inner side in the middle of the outer side: its normal then points into the body and paints a black blotch.
/// Faces that disagree with the normal of a corner get the normal they have themselves (on a copy of the corner if other faces do agree with it).
fn right_normals(m: &mut MeshData) {
    let nt = m.idx.len() / 3; let mut sum = vec![(glam::Vec3::ZERO, 0u32, 0u32); m.verts.len()]; let mut bad = vec![];
    for i in 0..nt { let t = [0, 1, 2].map(|k| m.idx[i * 3 + k] as usize); let q = t.map(|v| m.verts[v].p()); let g = (q[1] - q[0]).cross(q[2] - q[0]);
        for (k, v) in t.into_iter().enumerate() { sum[v].2 += 1; if g.normalize_or_zero().dot(m.verts[v].n()) < -0.25 { sum[v].0 += g; sum[v].1 += 1; bad.push((i * 3 + k, v)) } } }
    let mut copy = vec![u32::MAX; m.verts.len()];
    for (at, v) in bad { let (g, n, all) = sum[v]; let g = g.normalize_or_zero(); if g == glam::Vec3::ZERO { continue }
        if copy[v] == u32::MAX { let mut x = m.verts[v]; x.nrm = [(g.x * 127.0) as i8, (g.y * 127.0) as i8, (g.z * 127.0) as i8, x.nrm[3]]; if n == all { m.verts[v] = x; copy[v] = v as u32 } else { copy[v] = m.verts.len() as u32; m.verts.push(x) } }
        m.idx[at] = copy[v]; }
}
pub fn area(m: &MeshData) -> f32 { m.idx.chunks(3).map(|t| { let p = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (p[1] - p[0]).cross(p[2] - p[0]).length() * 0.5 }).sum() }

/// Cut a mesh along g = 0. Returns (g < 0, g >= 0). Cut edges coincide exactly, so the seam is watertight.
pub fn split(m: &MeshData, g: &Field) -> (MeshData, MeshData) {
    let mut val: Vec<f32> = m.verts.iter().map(|v| g(v.p())).collect();
    if val.iter().all(|v| *v >= 0.0) { return (MeshData::new(), m.clone()) }
    if val.iter().all(|v| *v < 0.0) { return (m.clone(), MeshData::new()) }
    // snap vertices that sit almost on the cut to avoid slivers
    let mut minlen = vec![f32::MAX; m.verts.len()];
    for t in m.idx.chunks(3) { for k in 0..3 { let (a, b) = (t[k] as usize, t[(k + 1) % 3] as usize); let (va, vb) = (val[a], val[b]); if (va < 0.0) != (vb < 0.0) { let s = va / (va - vb); minlen[a] = minlen[a].min(s); minlen[b] = minlen[b].min(1.0 - s); } } }
    for (v, s) in val.iter_mut().zip(&minlen) { if *s < 0.12 { *v = 0.0 } }
    let mut verts = m.verts.clone(); let mut cut: HashMap<(u32, u32), u32> = HashMap::new();
    let mut mid = |a: u32, b: u32, verts: &mut Vec<Vertex>| -> u32 {
        let k = (a.min(b), a.max(b));
        *cut.entry(k).or_insert_with(|| {
            let (va, vb) = (verts[k.0 as usize], verts[k.1 as usize]); let (mut l, mut h) = (0.0f32, 1.0f32); let (mut gl, mut gh) = (val[k.0 as usize], val[k.1 as usize]); let mut t = gl / (gl - gh);
            for _ in 0..3 { let gm = g(va.p().lerp(vb.p(), t)); if (gm < 0.0) == (gl < 0.0) { l = t; gl = gm } else { h = t; gh = gm } let d = gl - gh; t = if d.abs() > 1e-9 { l + (h - l) * (gl / d).clamp(0.05, 0.95) } else { (l + h) * 0.5 }; }
            let mut v = va; v.pos = va.p().lerp(vb.p(), t).into(); v.set_n(va.n().lerp(vb.n(), t)); v.uv = [lerp(va.uv[0], vb.uv[0], t), lerp(va.uv[1], vb.uv[1], t)];
            v.col = std::array::from_fn(|i| lerp(va.col[i] as f32, vb.col[i] as f32, t) as u8);
            verts.push(v); verts.len() as u32 - 1
        })
    };
    let (mut ia, mut ib) = (vec![], vec![]);
    for t in m.idx.chunks(3) {
        let s = [0, 1, 2].map(|k| val[t[k] as usize]); let neg = s.iter().any(|x| *x < 0.0); let pos = s.iter().any(|x| *x > 0.0);
        if !neg { ib.extend_from_slice(t); continue } if !pos { ia.extend_from_slice(t); continue }
        let (mut pa, mut pb) = (vec![], vec![]);
        for k in 0..3 { let (i, j) = (t[k], t[(k + 1) % 3]); let (vi, vj) = (s[k], s[(k + 1) % 3]);
            if vi <= 0.0 { pa.push(i) } if vi >= 0.0 { pb.push(i) }
            if (vi < 0.0 && vj > 0.0) || (vi > 0.0 && vj < 0.0) { let c = mid(i, j, &mut verts); pa.push(c); pb.push(c) } }
        for (p, o) in [(&pa, &mut ia), (&pb, &mut ib)] { for k in 1..p.len().saturating_sub(1) { o.extend([p[0], p[k], p[k + 1]]) } }
    }
    let mk = |idx: Vec<u32>| MeshData { verts: verts.clone(), idx, skin: vec![] }.compact();
    (mk(ia), mk(ib))
}

/// A painted region: everything with g < 0 gets this material and colour, cut crisply.
pub struct Zone<'a> { pub g: Box<Field<'a>>, pub mat: Mat, pub col: Rgb }
pub fn zone<'a>(mat: Mat, col: Rgb, g: impl Fn(Vec3) -> f32 + Sync + 'a) -> Zone<'a> { Zone { g: Box::new(g), mat, col } }
/// Paint base then cut zones; later zones win.
pub fn paint_zones(m: MeshData, mat: Mat, col: Rgb, zones: &[Zone]) -> MeshData {
    let mut base = m; let mut done: Vec<MeshData> = vec![];
    for z in zones.iter().rev() { let (a, b) = split(&base, &*z.g); if !a.idx.is_empty() { done.push(set_paint(a, z.mat, z.col)) } base = b; if base.idx.is_empty() { break } }
    let mut o = set_paint(base, mat, col); for d in done { o.append(&d); } o
}
pub fn set_paint(mut m: MeshData, mat: Mat, c: Rgb) -> MeshData { for v in &mut m.verts { v.mat = mat as u8; v.col = [c[0], c[1], c[2], v.col[3]]; } m }

/// Remove triangles that lie deeper than `depth` inside `f` (hidden under another layer).
pub fn cull_inside(mut m: MeshData, f: &Field, depth: f32) -> MeshData {
    let ins: Vec<bool> = m.verts.par_iter().map(|v| f(v.p()) < -depth).collect();
    m.idx = m.idx.chunks(3).filter(|t| !t.iter().all(|i| ins[*i as usize])).flatten().copied().collect(); m.compact()
}

/// Smooth open curve through points (Catmull-Rom), `n` samples.
pub fn curve(p: &[Vec3], n: usize) -> Vec<Vec3> {
    let m = p.len(); if m < 3 { return (0..n).map(|i| p[0].lerp(p[m - 1], i as f32 / (n - 1) as f32)).collect() }
    (0..n).map(|i| { let f = i as f32 / (n - 1) as f32 * (m - 1) as f32; let k = (f as usize).min(m - 2); let u = f - k as f32;
        let q = |j: i32| -> Vec3 { if j < 0 { p[0] * 2.0 - p[1] } else if j as usize >= m { p[m - 1] * 2.0 - p[m - 2] } else { p[j as usize] } };
        let (a, b, c, d) = (q(k as i32 - 1), q(k as i32), q(k as i32 + 1), q(k as i32 + 2));
        (b * 2.0 + (c - a) * u + (a * 2.0 - b * 5.0 + c * 4.0 - d) * u * u + (b * 3.0 - a - c * 3.0 + d) * u * u * u) * 0.5 }).collect()
}
/// Closed smooth curve.
pub fn ring(p: &[Vec3], n: usize) -> Vec<Vec3> {
    let m = p.len() as i32; (0..n).map(|i| { let f = i as f32 / n as f32 * m as f32; let k = f as i32; let u = f - k as f32; let q = |j: i32| p[j.rem_euclid(m) as usize];
        let (a, b, c, d) = (q(k - 1), q(k), q(k + 1), q(k + 2));
        (b * 2.0 + (c - a) * u + (a * 2.0 - b * 5.0 + c * 4.0 - d) * u * u + (b * 3.0 - a - c * 3.0 + d) * u * u * u) * 0.5 }).collect()
}

/// Flat webbing/belt laid over `f`: follows the surface, rounded edges, UV in metres (u across, v along).
pub struct Strap { pub width: f32, pub thick: f32, /// gap between surface and strap underside
    pub lift: f32, pub closed: bool, /// how strongly the strap spans hollows (0 = shrink-wrapped, 1 = taut)
    pub taut: f32 }
impl Default for Strap { fn default() -> Self { Strap { width: 0.035, thick: 0.004, lift: 0.0, closed: false, taut: 0.4 } } }
pub fn strap(f: &Field, path: &[Vec3], s: &Strap) -> MeshData {
    let n = path.len();
    let mut pts: Vec<(Vec3, Vec3)> = path.iter().map(|p| project(f, *p, s.lift)).collect();
    // taut: relax towards neighbours but never below the surface
    for _ in 0..(s.taut * 14.0) as usize { let old = pts.clone(); for i in 0..n { if !s.closed && (i == 0 || i == n - 1) { continue } let (a, b) = (old[(i + n - 1) % n].0, old[(i + 1) % n].0); let mut p = old[i].0.lerp((a + b) * 0.5, 0.6); let d = f(p) - s.lift; if d < 0.0 { p += old[i].1 * -d } pts[i].0 = p; } }
    let nn: Vec<Vec3> = (0..n).map(|i| { let g = |j: usize| pts[j].1; if s.closed { (g((i + n - 1) % n) + g(i) * 2.0 + g((i + 1) % n)).normalize_or(Vec3::Y) } else { (g(i.saturating_sub(1)) + g(i) * 2.0 + g((i + 1).min(n - 1))).normalize_or(Vec3::Y) } }).collect();
    let hw = s.width * 0.5;
    if s.taut >= 0.5 { // webbing under tension bridges quilting and folds: raise the flat section clear of the surface
        let side: Vec<Vec3> = (0..n).map(|i| { let t = if s.closed { pts[(i + 1) % n].0 - pts[(i + n - 1) % n].0 } else { pts[(i + 1).min(n - 1)].0 - pts[i.saturating_sub(1)].0 }; nn[i].cross(t).normalize_or(Vec3::X) }).collect();
        for _ in 0..2 { for i in 0..n { let up = [-1.0f32, -0.55, 0.0, 0.55, 1.0].iter().map(|k| s.lift - f(pts[i].0 + side[i] * hw * *k)).fold(0.0, f32::max); pts[i].0 += nn[i] * up.min(0.03); } }
        let old = pts.clone(); for i in 0..n { if !s.closed && (i == 0 || i == n - 1) { continue } let m = (old[(i + n - 1) % n].0 + old[(i + 1) % n].0) * 0.5; let k = (m - pts[i].0).dot(nn[i]); if k > 0.0 { pts[i].0 += nn[i] * k * 0.7 } } }
    let b = (s.thick * 0.45).min(hw * 0.4);
    // profile across: (offset, height)
    let full = [(-hw, -0.004), (-hw, s.thick - b), (-hw + b, s.thick), (0.0, s.thick * 1.05), (hw - b, s.thick), (hw, s.thick - b), (hw, -0.004)]; let slim = [(-hw, -0.003), (-hw + b * 0.5, s.thick), (hw - b * 0.5, s.thick), (hw, -0.003)]; let prof: &[(f32, f32)] = if s.width < 0.030 { &slim } else { &full };
    let mut m = MeshData::new(); let mut len = 0.0; let cnt = if s.closed { n + 1 } else { n };
    for i in 0..cnt { let k = i % n; let t = if s.closed { pts[(k + 1) % n].0 - pts[(k + n - 1) % n].0 } else { pts[(k + 1).min(n - 1)].0 - pts[k.saturating_sub(1)].0 }.normalize_or(Vec3::X);
        if i > 0 { len += pts[k].0.distance(pts[i - 1].0) }
        let side = nn[k].cross(t).normalize_or(Vec3::X);
        for &(o, h) in prof { let mut q = pts[k].0 + side * o; let d = f(q) - s.lift; // conform edges
            q -= nn[k] * d.clamp(-0.02, 0.012) * if d < 0.0 { 1.0 } else if s.taut >= 0.5 { 0.25 } else { 0.8 - s.taut * 0.5 }; q += nn[k] * h; m.verts.push(Vertex::new(q, Vec3::Y, vec2(o, len))); } }
    let w = prof.len() as u32; for j in 0..cnt as u32 - 1 { for i in 0..w - 1 { let a = j * w + i; m.idx.extend([a, a + w, a + 1, a + 1, a + w, a + w + 1]); } }
    if !s.closed { let e = (cnt as u32 - 1) * w; for i in 1..w - 1 { m.idx.extend([0, i, i + 1]); m.idx.extend([e, e + i + 1, e + i]); } }
    m = fix_winding(m, |p| { let k = nearest(&pts, p); nn[k] }, 3); m.smooth_normals(52.0)
}
fn nearest(p: &[(Vec3, Vec3)], q: Vec3) -> usize { let mut b = (f32::MAX, 0); for (i, x) in p.iter().enumerate() { let d = x.0.distance_squared(q); if d < b.0 { b = (d, i) } } b.1 }
/// Flip the whole mesh if most triangles face against `out`.
fn fix_winding(mut m: MeshData, out: impl Fn(Vec3) -> Vec3, step: usize) -> MeshData {
    let mut s = 0.0; for t in m.idx.chunks(3).step_by(step) { let p = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let c = (p[0] + p[1] + p[2]) / 3.0; s += (p[1] - p[0]).cross(p[2] - p[0]).dot(out(c)); }
    if s < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } } m
}

/// A plate laid on the surface: outline in local (u right, v up) metres around `c`, looking along -`n0`.
/// `puff` adds a pillow bulge in the middle. UVs are metres.
pub struct Plate { pub thick: f32, pub puff: f32, pub lift: f32, pub inset: f32, pub rows: usize }
impl Default for Plate { fn default() -> Self { Plate { thick: 0.006, puff: 0.004, lift: 0.0, inset: 0.004, rows: 3 } } }
/// Where the rim passes the end of the surface, it is laid on the nearest place instead of hanging in the air.
pub fn plate(f: &Field, c: Vec3, n0: Vec3, up: Vec3, outline: &[Vec2], s: &Plate) -> MeshData {
    let n0 = n0.normalize(); let r = up.cross(n0).normalize(); let u = n0.cross(r);
    let cen = outline.iter().copied().sum::<Vec2>() / outline.len() as f32; let k = outline.len();
    let mut m = MeshData::new();
    let put = |q: Vec2, h: f32, m: &mut MeshData| { let o = c + r * q.x + u * q.y + n0 * 0.06; let p = cast(f, o, -n0, 0.16, s.lift).unwrap_or_else(|| (0..4).fold(c + r * q.x + u * q.y, |p, _| p - grad(f, p, 0.004).normalize_or(n0) * (f(p) - s.lift))); let g = grad(f, p, 0.006).normalize_or(n0); let g = (g + n0 * 0.6).normalize(); m.verts.push(Vertex::new(p + g * h, g, vec2(q.x, -q.y))); };
    let scale = outline.iter().map(|q| q.distance(cen)).fold(0.0, f32::max).max(1e-4);
    // rings: skirt (sunk), edge, inset edge, inner rings
    let mut rings: Vec<(f32, f32)> = vec![(1.0, -0.004), (1.0, s.thick * 0.6), (1.0 - s.inset * 0.5 / scale, s.thick)];
    for i in 0..s.rows { let t = i as f32 / s.rows as f32; let x = (1.0 - s.inset / scale) * (0.86 - 0.80 * t * t); rings.push((x, s.thick + s.puff * (1.0 - x.powi(4)))); }
    for (x, h) in &rings { for q in outline { put(cen + (*q - cen) * *x, *h, &mut m) } }
    put(cen, s.thick + s.puff, &mut m);
    for j in 0..rings.len() - 1 { for i in 0..k { let i2 = (i + 1) % k; let (a, b, c2, d) = ((j * k + i) as u32, (j * k + i2) as u32, ((j + 1) * k + i) as u32, ((j + 1) * k + i2) as u32); m.idx.extend([a, b, c2, b, d, c2]); } }
    let l = ((rings.len() - 1) * k) as u32; let e = (rings.len() * k) as u32; for i in 0..k as u32 { m.idx.extend([l + i, l + (i + 1) % k as u32, e]) }
    fix_winding(m, |_| n0, 1).smooth_normals(55.0)
}
/// Rounded-rectangle outline, CCW.
pub fn rrect(w: f32, h: f32, r: f32, seg: usize) -> Vec<Vec2> {
    let r = r.min(w * 0.5).min(h * 0.5); let mut o = vec![];
    for (sx, sy, a0) in [(1.0, 1.0, 0.0f32), (-1.0, 1.0, 90.0), (-1.0, -1.0, 180.0), (1.0, -1.0, 270.0)] { for i in 0..=seg { let a = (a0 + 90.0 * i as f32 / seg as f32).to_radians(); o.push(vec2(sx * (w * 0.5 - r) + a.cos() * r, sy * (h * 0.5 - r) + a.sin() * r)); } }
    o
}
/// Add midpoints so long plate edges conform to curved bodies.
pub fn densify(o: &[Vec2], max: f32) -> Vec<Vec2> { let n = o.len(); let mut r = vec![]; for i in 0..n { let (a, b) = (o[i], o[(i + 1) % n]); let k = (a.distance(b) / max).ceil().max(1.0) as usize; for j in 0..k { r.push(a.lerp(b, j as f32 / k as f32)) } } r }

/// Round cord (piping, rope, lace, wire) with optional surface projection.
pub fn cord(path: &[Vec3], r: f32, segs: u32) -> MeshData { tube(path, &vec![r; path.len()], segs) }
pub fn cord_on(f: &Field, path: &[Vec3], r: f32, lift: f32, segs: u32) -> MeshData { let p: Vec<Vec3> = path.iter().map(|q| project(f, *q, lift + r * 0.4).0).collect(); cord(&p, r, segs) }
/// Tapered lock/strand: elliptical cross-section `w` x `h`, flattened against `out`.
pub fn lock(path: &[Vec3], w: &[f32], flat: f32, out: impl Fn(Vec3) -> Vec3, segs: u32) -> MeshData {
    let n = path.len(); let mut m = MeshData::new(); let mut len = 0.0;
    let wi = |t: f32| { let f = t * (w.len() - 1) as f32; let i = (f as usize).min(w.len() - 2); lerp(w[i], w[i + 1], f - i as f32) };
    for i in 0..n { let t = (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Y); let o = out(path[i]); let y = (o - t * o.dot(t)).normalize_or(Vec3::Z); let x = y.cross(t);
        if i > 0 { len += path[i].distance(path[i - 1]) } let r = wi(i as f32 / (n - 1) as f32);
        for s in 0..=segs { let a = s as f32 / segs as f32 * std::f32::consts::TAU; let (sn, cs) = a.sin_cos(); // slightly peaked top reads as a carved clump
            let hh = flat * r * (sn * (1.0 + 0.25 * sn.max(0.0) * (1.0 - cs.abs()))); m.verts.push(Vertex::new(path[i] + x * cs * r + y * hh, Vec3::Y, vec2(cs * r, len))); } }
    let w1 = segs + 1; for j in 0..n as u32 - 1 { for i in 0..segs { let a = j * w1 + i; m.idx.extend([a, a + 1, a + w1, a + 1, a + w1 + 1, a + w1]); } }
    for (rg, end) in [(0u32, 0usize), (n as u32 - 1, n - 1)] { let c = m.verts.len() as u32; m.verts.push(Vertex::new(path[end], Vec3::Y, Vec2::ZERO)); for i in 0..segs { let a = rg * w1 + i; if rg == 0 { m.idx.extend([c, a + 1, a]) } else { m.idx.extend([c, a, a + 1]) } } }
    let (a, b) = (path[0], path[n - 1]); let _ = (a, b);
    fix_winding(m, |p| { let k = path.iter().enumerate().min_by(|x, y| x.1.distance_squared(p).total_cmp(&y.1.distance_squared(p))).map(|x| x.0).unwrap_or(0); p - path[k] }, 1).smooth_normals(60.0)
}
/// Orientation taking local +Y to `n`, local -Z roughly towards `fwd`.
pub fn face(n: Vec3, fwd: Vec3) -> Quat { let y = n.normalize(); let x = y.cross(-fwd).normalize_or(y.any_orthonormal_vector()); let z = x.cross(y); Quat::from_mat3(&Mat3::from_cols(x, y, z)) }
/// Orientation taking local +Z to `n` and +Y to `up` (for extrusions laid on a surface).
pub fn facez(n: Vec3, up: Vec3) -> Quat { let z = n.normalize(); let x = up.cross(z).normalize_or(z.any_orthonormal_vector()); Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) }

/// A sculpted fold: ridge along a->b (bowed by `bow`), soft on top with a tight crease on its lower side.
#[derive(Clone, Copy)]
pub struct Fold { pub a: Vec3, pub b: Vec3, pub w: f32, pub h: f32 }
pub fn folds(fs: &[Fold], p: Vec3) -> f32 {
    let mut s = 0.0;
    for f in fs { let ab = f.b - f.a; let l2 = ab.length_squared(); let t = ((p - f.a).dot(ab) / l2).clamp(0.0, 1.0); let q = p - f.a - ab * t; let d2 = q.length_squared(); let r = f.w * 2.6; if d2 > r * r { continue }
        let tp = (t * (1.0 - t) * 4.0).sqrt(); let down = q.y - ab.y * q.dot(ab) / l2; let d = d2.sqrt(); let sd = if down < 0.0 { -d } else { d };
        s += f.h * tp * (bump(sd, f.w) - 0.55 * bump(sd + f.w * 1.25, f.w * 0.55)); }
    s
}
