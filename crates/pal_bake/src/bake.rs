//! High-to-low baking: every texel of the game mesh finds its own part's sculpt (signed-distance field or dense mesh), never another part's.
//! Everything here works on the supersampled grid `r` x `r`; [`Low`] grids carry the slow, smooth quantities (occlusion, curvature, thickness).
use crate::unwrap::*;
use crate::Src;
use glam::*;
use pal_core::hero;
use pal_core::math::{lerp, Rng};
use pal_core::mesh::*;
use rayon::prelude::*;
use std::collections::HashMap;

pub const NONE: u32 = u32::MAX;
/// Per-part constants the baker needs.
pub struct BakePart<'a> { pub high: &'a Src<'a>, pub reach: f32, pub ao_skip: Vec<u32>, pub ao_dist: f32 }

pub struct Frame { pub p: Vec3, /// interpolated, NOT normalised: exactly what the shader sees
    pub n: Vec3, pub t: Vec3 }
pub struct Maps {
    pub r: usize, /// triangle per texel or NONE
    pub tri: Vec<u32>, pub pos: Vec<Vec3>, pub nrm: Vec<Vec3>, /// texels whose ray found no sculpt and fell back to the game mesh
    pub missed: usize, /// per part: texels without a sculpt surface in reach, all texels
    pub per_part: Vec<(usize, usize)>,
    pub low: Low }
/// Half-resolution smooth quantities: ambient occlusion, edge curvature x radius, form curvature x radius, thickness.
pub struct Low { pub n: usize, pub v: Vec<[f32; 4]>, pub ok: Vec<u8> }
impl Low {
    /// Bilinear over valid cells. `u` in 0..1.
    pub fn at(&self, u: Vec2) -> [f32; 4] {
        let q = u * self.n as f32 - 0.5; let b = q.floor(); let f = q - b; let (mut s, mut w) = ([0.0; 4], 0.0);
        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let (x, y) = (b.x as i32 + dx, b.y as i32 + dy); if x < 0 || y < 0 || x >= self.n as i32 || y >= self.n as i32 { continue } let i = y as usize * self.n + x as usize; if self.ok[i] == 0 { continue }
            let k = (if dx == 0 { 1.0 - f.x } else { f.x }) * (if dy == 0 { 1.0 - f.y } else { f.y }) + 1e-4; w += k; for (a, b) in s.iter_mut().zip(self.v[i]) { *a += b * k } }
        if w > 0.0 { s.map(|x| x / w) } else { [1.0, 0.0, 0.0, 1.0] }
    }
}

pub fn uv(m: &MeshData, i: u32) -> Vec2 { Vec2::from(m.verts[i as usize].uv) }
pub fn tri_of(m: &MeshData, t: u32) -> [u32; 3] { let i = t as usize * 3; [m.idx[i], m.idx[i + 1], m.idx[i + 2]] }
pub fn bary(m: &MeshData, t: u32, q: Vec2) -> Vec3 { let c = tri_of(m, t).map(|i| uv(m, i)); let a = (c[1] - c[0]).perp_dot(c[2] - c[0]); let a = if a.abs() < 1e-14 { 1e-14 } else { a }; let u = (c[1] - q).perp_dot(c[2] - q) / a; let v = (c[2] - q).perp_dot(c[0] - q) / a; vec3(u, v, 1.0 - u - v) }
pub fn frame(m: &MeshData, t: u32, b: Vec3) -> Frame { let c = tri_of(m, t); let mut f = Frame { p: Vec3::ZERO, n: Vec3::ZERO, t: Vec3::ZERO }; for k in 0..3 { let v = &m.verts[c[k] as usize]; let (n, t) = hero::decode(v.nrm); f.p += v.p() * b[k]; f.n += n * b[k]; f.t += t * b[k] } f }

/// Smooth normals inside charts and across soft chart borders, then UV tangents. `soft[part]` = cosine above which a border stays smooth.
pub fn shade_frames(u: &mut Unwrapped, soft: &[f32]) { shade_frames_flat(u, soft, &[]) }
/// The same, but parts marked in `flat` weight every face by the area lying in its plane at that corner: a narrow chamfer then takes the whole
/// turn and the big wall beside it stays flat. For modelled hard surfaces; sculpted shapes keep plain corner angles.
pub fn shade_frames_flat(u: &mut Unwrapped, soft: &[f32], flat: &[bool]) {
    let m = &mut u.mesh; let nt = m.idx.len() / 3; let fnn: Vec<Vec3> = (0..nt).map(|t| { let p = tri_of(m, t as u32).map(|i| m.verts[i as usize].p()); (p[1] - p[0]).cross(p[2] - p[0]) }).collect();
    let mut g: HashMap<(u32, [i32; 3]), Vec<(u32, f32)>> = HashMap::new(); let key = |p: [f32; 3]| p.map(|x| (x * 20000.0).round() as i32);
    for t in 0..nt { let c = tri_of(m, t as u32); let p = c.map(|i| m.verts[i as usize].p()); for k in 0..3 { let a = (p[(k + 1) % 3] - p[k]).normalize_or_zero().dot((p[(k + 2) % 3] - p[k]).normalize_or_zero()).clamp(-1.0, 1.0).acos(); g.entry((u.charts[u.tri_chart[t] as usize].part, key(p[k].into()))).or_default().push((t as u32, a)) } }
    let mut nn = vec![Vec3::ZERO; m.verts.len()]; let mut tt = nn.clone();
    // Sculpted parts: vertices on both sides of a chart border belong together when the faces meet at less than 80 degrees (or `soft`), so the border cannot show
    // as an edge of light. Joined along edges, not by comparing averages: those differ from side to side.
    if flat.iter().any(|f| !f) {
        fn root(up: &mut [u32], mut i: u32) -> u32 { while up[i as usize] != i { up[i as usize] = up[up[i as usize] as usize]; i = up[i as usize] } i }
        let mut up: Vec<u32> = (0..m.verts.len() as u32).collect(); let mut e: HashMap<(u32, [i32; 3], [i32; 3]), Vec<(u32, u32, u32)>> = HashMap::new(); let part = |t: usize| u.charts[u.tri_chart[t] as usize].part;
        for t in 0..nt { let c = tri_of(m, t as u32); for k in 0..3 { let (a, b) = (c[k], c[(k + 1) % 3]); let (ka, kb) = (key(m.verts[a as usize].pos), key(m.verts[b as usize].pos)); if ka < kb { e.entry((part(t), ka, kb)).or_default().push((t as u32, a, b)) } else { e.entry((part(t), kb, ka)).or_default().push((t as u32, b, a)) } } }
        for ((pt, _, _), v) in &e { let [(t, a, b), (q, c, d)] = v[..] else { continue }; let lim = soft[*pt as usize].min(80f32.to_radians().cos()); if fnn[t as usize].normalize_or_zero().dot(fnn[q as usize].normalize_or_zero()) <= lim { continue } for (x, y) in [(a, c), (b, d)] { let (x, y) = (root(&mut up, x), root(&mut up, y)); up[x.max(y) as usize] = x.min(y) } }
        let mut sum = vec![Vec3::ZERO; m.verts.len()]; for t in 0..nt { let c = tri_of(m, t as u32); let p = c.map(|i| m.verts[i as usize].p()); for k in 0..3 { let a = (p[(k + 1) % 3] - p[k]).normalize_or_zero().dot((p[(k + 2) % 3] - p[k]).normalize_or_zero()).clamp(-1.0, 1.0).acos(); sum[root(&mut up, c[k]) as usize] += fnn[t].normalize_or_zero() * a } }
        for t in 0..nt { if !flat.get(part(t) as usize).copied().unwrap_or(true) { for i in tri_of(m, t as u32) { nn[i as usize] = sum[root(&mut up, i) as usize].normalize_or_zero() } } }
    }
    let mut own = vec![Vec3::ZERO; m.verts.len()]; for t in 0..nt { for i in tri_of(m, t as u32) { own[i as usize] += fnn[t].normalize_or_zero() } }
    for t in 0..nt { let ch = u.tri_chart[t]; let part = u.charts[ch as usize].part; let c = tri_of(m, t as u32); for i in c { let i = i as usize; if nn[i] != Vec3::ZERO { continue } let me = own[i].normalize_or_zero(); let mut n = Vec3::ZERO;
        let list = &g[&(part, key(m.verts[i].pos))]; let hard = flat.get(part as usize).copied().unwrap_or(false);
        let area = |f: Vec3| if hard { list.iter().map(|&(r, _)| { let x = fnn[r as usize]; if x.normalize_or_zero().dot(f) > 0.9995 { x.length() } else { 0.0 } }).sum::<f32>() } else { 1.0 };
        for &(q, a) in list { let f = fnn[q as usize].normalize_or_zero(); if u.tri_chart[q as usize] == ch || f.dot(me) > soft[part as usize] { n += f * a * area(f) } } nn[i] = n.normalize_or(me) } }
    for t in 0..nt { let c = tri_of(m, t as u32); let p = c.map(|i| m.verts[i as usize].p()); let q = c.map(|i| uv(m, i)); let (d1, d2) = (q[1] - q[0], q[2] - q[0]); let k = d1.perp_dot(d2); if k.abs() < 1e-16 { continue } let v = ((p[1] - p[0]) * d2.y - (p[2] - p[0]) * d1.y) / k; let a = fnn[t].length(); for i in c { tt[i as usize] += v.normalize_or_zero() * a } }
    for (v, (n, t)) in m.verts.iter_mut().zip(nn.into_iter().zip(tt)) { v.set_n(n); let n = v.n(); hero::set_tangent(&mut v.nrm, (t - n * n.dot(t)).normalize_or(hero::basis(n.normalize_or(Vec3::Y)).0)) }
}

/// Ray acceleration for one part's dense mesh.
pub struct HighMesh { bvh: TriBvh, m: MeshData, len: f32 }
pub enum High<'a> { Field(&'a crate::Field<'a>), Mesh(Box<HighMesh>) , Own }
impl<'a> High<'a> {
    pub fn new(s: &'a Src<'a>) -> High<'a> { match s { Src::Field(f) => High::Field(&**f), Src::Mesh(m) => High::Mesh(Box::new(HighMesh { bvh: TriBvh::new(m), m: m.clone(), len: 0.0 })), Src::Own => High::Own } }
    /// Nearest sculpt surface along +-n within `reach`: (point, normal).
    pub fn find(&self, p: Vec3, n: Vec3, reach: f32, e: f32) -> Option<(Vec3, Vec3)> {
        match self {
            High::Own => None,
            High::Field(f) => {
                let f0 = f(p); let dir = if f0 > 0.0 { -1.0 } else { 1.0 }; let (mut a, mut fa) = (0.0f32, f0); if f0.abs() < 1e-6 { return Some((p, crate::sculpt::grad(*f, p, e).normalize_or(n))) }
                while a < reach { let step = (fa.abs() * 0.8).clamp((e * 0.7).min(reach * 0.3), reach * 0.35); let b = a + step; let fb = f(p + n * (dir * b));
                    if (fb < 0.0) != (f0 < 0.0) { let (mut a, mut b, mut fa, mut fb) = (a, b, fa, fb); for _ in 0..5 { let k = (fa / (fa - fb)).clamp(0.05, 0.95); let c = lerp(a, b, k); let fc = f(p + n * (dir * c)); if (fc < 0.0) == (f0 < 0.0) { a = c; fa = fc } else { b = c; fb = fc } } let q = p + n * (dir * lerp(a, b, (fa / (fa - fb)).clamp(0.0, 1.0))); return Some((q, crate::sculpt::grad(*f, q, e).normalize_or(n))) }
                    a = b; fa = fb }
                None
            }
            High::Mesh(h) => { let _ = h.len; // outermost front face within reach: details standing proud must win over the body below
                let mut o = p + n * reach; let mut left = reach * 2.0; let mut best: Option<(f32, Vec3, Vec3)> = None;
                for _ in 0..6 { let Some((t, tr)) = h.bvh.hit_tri(o, -n, left) else { break }; let q = o - n * t; let c = tri_of(&h.m, tr); let v = c.map(|i| h.m.verts[i as usize]); let (a, b, d) = (v[0].p(), v[1].p(), v[2].p()); let g = (b - a).cross(d - a); let l = g.length_squared().max(1e-24);
                    if g.dot(n) > 0.0 { let w = vec3((b - q).cross(d - q).dot(g) / l, (d - q).cross(a - q).dot(g) / l, (a - q).cross(b - q).dot(g) / l); let nn = (v[0].n() * w.x + v[1].n() * w.y + v[2].n() * w.z).normalize_or(g.normalize_or(n)); let k = (q - p).dot(n); if best.is_none() || k > 0.0 && best.is_some_and(|b| b.0 < 0.0) { best = Some((k, q, nn)) } break }
                    o = q - n * 1e-5; left -= t + 1e-5; if left <= 0.0 { break } }
                best.map(|b| (b.1, b.2)) }
        }
    }
}

/// Which triangle owns each texel centre.
fn raster(m: &MeshData, r: usize) -> Vec<u32> {
    let nt = m.idx.len() / 3; let bands = 64; let bh = r.div_ceil(bands); let mut o = vec![NONE; r * r]; let bb: Vec<(f32, f32)> = (0..nt).map(|t| { let c = tri_of(m, t as u32).map(|i| uv(m, i).y * r as f32); (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2])) }).collect();
    o.par_chunks_mut(bh * r).enumerate().for_each(|(b, out)| { let (y0, y1) = (b * bh, ((b + 1) * bh).min(r)); for t in 0..nt { if bb[t].1 < y0 as f32 || bb[t].0 > y1 as f32 { continue } let c = tri_of(m, t as u32).map(|i| uv(m, i) * r as f32); let (lo, hi) = (c[0].min(c[1]).min(c[2]), c[0].max(c[1]).max(c[2]));
        for y in (lo.y.max(0.0) as usize).max(y0)..=(hi.y as usize).min(y1 - 1) { for x in lo.x.max(0.0) as usize..=(hi.x as usize).min(r - 1) { let w = bary(m, t as u32, vec2(x as f32 + 0.5, y as f32 + 0.5) / r as f32); if w.min_element() >= -1e-5 { out[(y - y0) * r + x] = t as u32 } } } } });
    o
}

/// Subdivide until edges are shorter than `len`; splitting is decided per edge, so the surface stays closed.
fn tessellate(m: &MeshData, tag: &[u32], len: f32) -> (Vec<Vec3>, Vec<Vec3>, Vec<[u32; 3]>, Vec<u32>) {
    let mut p: Vec<Vec3> = m.verts.iter().map(|v| v.p()).collect(); let mut n: Vec<Vec3> = m.verts.iter().map(|v| v.n()).collect(); let mut f: Vec<[u32; 3]> = (0..m.idx.len() / 3).map(|t| tri_of(m, t as u32)).collect(); let mut g = tag.to_vec();
    for _ in 0..7 { let mut mid: HashMap<(u32, u32), u32> = HashMap::new(); let (mut f2, mut g2) = (Vec::with_capacity(f.len() * 2), vec![]);
        for (t, c) in f.iter().zip(&g) { let e: [u32; 3] = std::array::from_fn(|k| { let (a, b) = (t[k].min(t[(k + 1) % 3]), t[k].max(t[(k + 1) % 3])); let (pa, pb) = (p[a as usize], p[b as usize]); if pa.distance_squared(pb) < len * len { return NONE } *mid.entry((a, b)).or_insert_with(|| { p.push((pa + pb) * 0.5); n.push((n[a as usize] + n[b as usize]).normalize_or(Vec3::Y)); p.len() as u32 - 1 }) });
            let mut push = |x: [u32; 3]| { f2.push(x); g2.push(*c) };
            match e.iter().filter(|x| **x != NONE).count() { 0 => push(*t), 3 => { push([t[0], e[0], e[2]]); push([e[0], t[1], e[1]]); push([e[2], e[1], t[2]]); push(e) }
                1 => { let k = e.iter().position(|x| *x != NONE).unwrap_or(0); push([t[k], e[k], t[(k + 2) % 3]]); push([e[k], t[(k + 1) % 3], t[(k + 2) % 3]]) }
                _ => { let k = e.iter().position(|x| *x == NONE).unwrap_or(0); let (a, b, d) = (t[k], t[(k + 1) % 3], t[(k + 2) % 3]); let (x, y) = (e[(k + 1) % 3], e[(k + 2) % 3]); push([a, b, x]); push([a, x, y]); push([y, x, d]) } } }
        let same = f2.len() == f.len(); f = f2; g = g2; if same || f.len() > 1_500_000 { break } }
    (p, n, f, g)
}

fn cosine_dirs(k: usize) -> Vec<Vec3> { (0..k).map(|i| { let u = (i as f32 + 0.5) / k as f32; let a = i as f32 * 2.399_963_1; let r = u.sqrt(); vec3(r * a.cos(), r * a.sin(), (1.0 - u).sqrt()) }).collect() }

pub struct Quality { pub rays: usize }
/// Project, then occlusion, curvature and thickness.
pub fn bake(u: &Unwrapped, parts: &[BakePart], size: usize, ss: usize, q: &Quality) -> Maps {
    let m = &u.mesh; let r = size * ss; let tri = raster(m, r); let high: Vec<High> = parts.par_iter().map(|p| High::new(p.high)).collect(); let part = |t: u32| u.charts[u.tri_chart[t as usize] as usize].part as usize;
    let cell = |c: &Chart| c.inv.x_axis.length() / r as f32; // metres per supersampled texel
    let geo: Vec<(Vec3, Vec3, bool)> = (0..r * r).into_par_iter().map(|i| { let t = tri[i]; if t == NONE { return (Vec3::ZERO, Vec3::ZERO, true) } let b = bary(m, t, vec2((i % r) as f32 + 0.5, (i / r) as f32 + 0.5) / r as f32); let f = frame(m, t, b); let n = f.n.normalize_or(Vec3::Y); let k = part(t); let e = (cell(&u.charts[u.tri_chart[t as usize] as usize]) * 0.6).max(2e-5);
        match high[k].find(f.p, n, parts[k].reach, e) { Some((p, hn)) if hn.dot(n) > -0.2 => (p, hn, true), _ => (f.p, n, matches!(high[k], High::Own)) } }).collect();
    let mut per_part = vec![(0, 0); parts.len()]; for (t, g) in tri.iter().zip(&geo) { if *t != NONE { let c = &mut per_part[part(*t)]; c.1 += 1; if !g.2 { c.0 += 1 } } }
    let missed = geo.iter().filter(|g| !g.2).count(); let pos: Vec<Vec3> = geo.iter().map(|g| g.0).collect(); let nrm: Vec<Vec3> = geo.iter().map(|g| g.1).collect(); drop(geo);
    // ---- smooth quantities on a half-size grid
    let ln = size / 2; let st = r / ln; let pick: Vec<u32> = (0..ln * ln).into_par_iter().map(|i| { let (x, y) = (i % ln * st, i / ln * st); let c = st / 2; let mut best = (usize::MAX, NONE); for b in 0..st { for a in 0..st { let j = (y + b) * r + x + a; if tri[j] != NONE { let d = a.abs_diff(c) + b.abs_diff(c); if d < best.0 { best = (d, j as u32) } } } } best.1 }).collect();
    let pts: Vec<u32> = (0..pick.len() as u32).filter(|i| pick[*i as usize] != NONE).collect();
    // occluders: the game mesh, refined and pulled onto the sculpt
    let step = (u.charts.iter().map(|c| c.inv.x_axis.length() / size as f32).fold(f32::MAX, f32::min) * 4.0).clamp(1e-4, 0.006); let tag: Vec<u32> = (0..m.idx.len() as u32 / 3).map(|t| part(t) as u32).collect(); let (mut op, on, of, og) = tessellate(m, &tag, step.max(0.0008) * 1.5);
    let mut vp = vec![0u32; op.len()]; for (f, g) in of.iter().zip(&og) { for v in f { vp[*v as usize] = *g } }
    op.par_iter_mut().enumerate().for_each(|(i, p)| { let k = vp[i] as usize; let n = on[i].normalize_or(Vec3::Y); if let Some((q, h)) = high[k].find(*p, n, parts[k].reach, step * 0.4) { if h.dot(n) > -0.2 { *p = q } } });
    let mut skips: Vec<Vec<u32>> = vec![]; let grp: Vec<usize> = parts.iter().map(|p| { let mut s = p.ao_skip.clone(); s.sort_unstable(); skips.iter().position(|x| *x == s).unwrap_or_else(|| { skips.push(s); skips.len() - 1 }) }).collect();
    let bvh: Vec<TriBvh> = skips.par_iter().map(|s| { let mut o = MeshData { verts: op.iter().map(|p| Vertex { pos: (*p).into(), ..Default::default() }).collect(), idx: vec![], skin: vec![] }; for (f, g) in of.iter().zip(&og) { if !s.contains(g) { o.idx.extend(f) } } TriBvh::new(&o) }).collect();
    let dirs = cosine_dirs(q.rays); let bias = step * 0.7;
    let occ: Vec<[f32; 2]> = pts.par_iter().map(|&i| { let j = pick[i as usize] as usize; let t = tri[j]; let k = part(t); let (p, n) = (pos[j], nrm[j]); let gn = { let c = tri_of(m, t).map(|i| m.verts[i as usize].n()); (c[0] + c[1] + c[2]).normalize_or(n) }; let n = (n * 0.6 + gn * 0.4).normalize_or(gn); let (a, b) = hero::basis(n); let rot = pal_core::math::hash2(i as i32, 7, 3) * std::f32::consts::TAU; let (s, c) = rot.sin_cos(); let dist = parts[k].ao_dist; let o = p + gn * bias; let mut occ = 0.0;
        for d in &dirs { let d = vec2(d.x * c - d.y * s, d.x * s + d.y * c).extend(d.z); let w = a * d.x + b * d.y + n * d.z; if let Some(h) = bvh[grp[k]].hit(o, w, dist) { let x = h / dist; occ += (1.0 - x * x).max(0.0) } }
        let mut th = 0.0; let o = p - gn * bias; for d in dirs.iter().step_by((dirs.len() / 8).max(1)) { let w = -(a * d.x + b * d.y + n * d.z); th += bvh[grp[k]].hit(o, w, 0.03).unwrap_or(0.03) / 0.03 } [1.0 - occ / dirs.len() as f32, th / dirs.len().div_ceil((dirs.len() / 8).max(1)) as f32] }).collect();
    // curvature from neighbours in space, so chart borders do not matter
    let curve = |rad: &(dyn Fn(usize) -> f32 + Sync), thin: usize| -> Vec<f32> { let rmax = (0..parts.len()).map(rad).fold(1e-4, f32::max); let key = |p: Vec3| (p / rmax).floor().as_ivec3(); let mut h: HashMap<IVec3, Vec<u32>> = HashMap::new(); for &i in &pts { let (x, y) = (i as usize % ln, i as usize / ln); if x % thin != 0 || y % thin != 0 { continue } let j = pick[i as usize]; h.entry(key(pos[j as usize])).or_default().push(j) }
        pts.par_iter().map(|&i| { let j = pick[i as usize] as usize; let k = part(tri[j]); let rr = rad(k); let (p, n) = (pos[j], nrm[j]); let c = key(p); let (mut s, mut w) = (0.0, 0.0); for dz in -1..=1 { for dy in -1..=1 { for dx in -1..=1 { if let Some(v) = h.get(&(c + ivec3(dx, dy, dz))) { for &q in v { let q = q as usize; let d = pos[q] - p; let l = d.length_squared(); if l > rr * rr || l < 1e-12 || part(tri[q]) != k { continue } let nq = nrm[q]; if nq.dot(n) < -0.5 { continue } let g = 1.0 - l / (rr * rr); s += g * (nq - n).dot(d) / l; w += g } } } } } if w > 0.0 { s / w * rr } else { 0.0 } }).collect() };
    let mpt = |k: usize| u.charts.iter().find(|c| c.part as usize == k).map_or(1e-3, |c| c.inv.x_axis.length() / size as f32); let mpts: Vec<f32> = (0..parts.len()).map(mpt).collect();
    let (edge, form) = rayon::join(|| curve(&|k| (mpts[k] * 6.0).max(0.0012), 1), || curve(&|k| (mpts[k] * 20.0).max(0.004), 3));
    let mut v = vec![[1.0, 0.0, 0.0, 1.0]; ln * ln]; let mut ok = vec![0u8; ln * ln]; for (a, &i) in pts.iter().enumerate() { v[i as usize] = [occ[a][0], edge[a], form[a], occ[a][1]]; ok[i as usize] = 1 }
    // light blur of the ray noise inside the chart, then one ring of padding
    let ch = |i: usize| u.tri_chart[tri[pick[i] as usize] as usize]; let mut b = v.clone(); b.par_iter_mut().enumerate().for_each(|(i, o)| { if ok[i] == 0 { return } let (x, y) = ((i % ln) as i32, (i / ln) as i32); let c = ch(i); let (mut s, mut w) = ([0.0f32; 4], 0.0); for dy in -1..=1 { for dx in -1..=1 { let (a, b) = (x + dx, y + dy); if a < 0 || b < 0 || a >= ln as i32 || b >= ln as i32 { continue } let j = b as usize * ln + a as usize; if ok[j] == 0 || ch(j) != c { continue } let k = 1.0 / (1 + dx * dx + dy * dy) as f32; w += k; for z in 0..4 { s[z] += v[j][z] * k } } } let e = o[1]; *o = s.map(|x| x / w); o[1] = lerp(e, o[1], 0.5) });
    let (src, sok) = (b.clone(), ok.clone()); for i in 0..ln * ln { if sok[i] == 1 { continue } let (x, y) = ((i % ln) as i32, (i / ln) as i32); let (mut s, mut w) = ([0.0f32; 4], 0.0); for dy in -1..=1 { for dx in -1..=1 { let (a, c) = (x + dx, y + dy); if a < 0 || c < 0 || a >= ln as i32 || c >= ln as i32 { continue } let j = c as usize * ln + a as usize; if sok[j] == 1 { w += 1.0; for z in 0..4 { s[z] += src[j][z] } } } } if w > 0.0 { b[i] = s.map(|x| x / w); ok[i] = 1 } }
    let _ = Rng::new(0); Maps { r, tri, pos, nrm, missed, per_part, low: Low { n: ln, v: b, ok } }
}
