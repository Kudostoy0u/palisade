//! Far LODs: one closed skin wrapped around all layers, so nothing pokes through and the silhouette stays whole.
use super::sculpt::grad;
use pal_core::mesh::*;
use pal_core::*;
use std::collections::HashMap;

fn closest(p: Vec3, t: &[Vec3; 3]) -> (f32, Vec3) {
    // barycentric closest point (Ericson)
    let (a, b, c) = (t[0], t[1], t[2]); let (ab, ac, ap) = (b - a, c - a, p - a); let (d1, d2) = (ab.dot(ap), ac.dot(ap)); let r = |w: Vec3| ((a * w.x + b * w.y + c * w.z - p).length(), w);
    if d1 <= 0.0 && d2 <= 0.0 { return r(vec3(1., 0., 0.)) }
    let bp = p - b; let (d3, d4) = (ab.dot(bp), ac.dot(bp)); if d3 >= 0.0 && d4 <= d3 { return r(vec3(0., 1., 0.)) }
    let vc = d1 * d4 - d3 * d2; if vc <= 0.0 && d1 >= 0.0 && d3 <= 0.0 { let v = d1 / (d1 - d3); return r(vec3(1.0 - v, v, 0.)) }
    let cp = p - c; let (d5, d6) = (ab.dot(cp), ac.dot(cp)); if d6 >= 0.0 && d5 <= d6 { return r(vec3(0., 0., 1.)) }
    let vb = d5 * d2 - d1 * d6; if vb <= 0.0 && d2 >= 0.0 && d6 <= 0.0 { let w = d2 / (d2 - d6); return r(vec3(1.0 - w, 0., w)) }
    let va = d3 * d6 - d5 * d4; if va <= 0.0 && d4 - d3 >= 0.0 && d5 - d6 >= 0.0 { let w = (d4 - d3) / ((d4 - d3) + (d5 - d6)); return r(vec3(0., 1.0 - w, w)) }
    let s = va + vb + vc; if s.abs() < 1e-20 { return r(vec3(1., 0., 0.)) } r(vec3(va / s, vb / s, vc / s))
}

/// Wrap `src` at voxel size `cell`; returns a closed mesh with paint, AO and skin copied from the nearest outer surface.
pub fn wrap(src: &MeshData, cell: f32) -> MeshData {
    let off = cell * 0.95; let (lo, hi) = src.bounds(); let pad = off + cell * 2.5; let (lo, hi) = (lo - pad, hi + pad);
    let d = ((hi - lo) / cell).ceil().as_uvec3() + 1; let (nx, ny, nz) = (d.x as usize, d.y as usize, d.z as usize); let id = |i: usize, j: usize, k: usize| (k * ny + j) * nx + i;
    let mut g = vec![(off * 2.0, u32::MAX); nx * ny * nz]; let r = off + cell * 1.3;
    for (t, c) in src.idx.chunks(3).enumerate() { let q = [0, 1, 2].map(|k| src.verts[c[k] as usize].p()); let (a, b) = (q[0].min(q[1]).min(q[2]) - r - lo, q[0].max(q[1]).max(q[2]) + r - lo); let (a, b) = ((a / cell).max(Vec3::ZERO).as_uvec3(), (b / cell).as_uvec3());
        for k in a.z as usize..=(b.z as usize).min(nz - 1) { for j in a.y as usize..=(b.y as usize).min(ny - 1) { for i in a.x as usize..=(b.x as usize).min(nx - 1) { let p = lo + vec3(i as f32, j as f32, k as f32) * cell; let e = closest(p, &q).0; let v = &mut g[id(i, j, k)]; if e < v.0 { *v = (e, t as u32) } } } } }
    // flood the outside so enclosed pockets count as solid
    let mut out = vec![false; g.len()]; let mut st = vec![(0usize, 0usize, 0usize)]; out[0] = true;
    while let Some((i, j, k)) = st.pop() { let mut go = |i: usize, j: usize, k: usize| { let n = id(i, j, k); if !out[n] && g[n].0 >= off { out[n] = true; st.push((i, j, k)) } };
        if i > 0 { go(i - 1, j, k) } if i + 1 < nx { go(i + 1, j, k) } if j > 0 { go(i, j - 1, k) } if j + 1 < ny { go(i, j + 1, k) } if k > 0 { go(i, j, k - 1) } if k + 1 < nz { go(i, j, k + 1) } }
    let val: Vec<f32> = g.iter().zip(&out).map(|(v, o)| if *o { (v.0 - off).max(1e-5) } else { -(v.0 - off).abs().max(1e-5) }).collect();
    let f = |p: Vec3| -> f32 { let q = ((p - lo) / cell).clamp(Vec3::ZERO, vec3(nx as f32 - 1.001, ny as f32 - 1.001, nz as f32 - 1.001)); let b = q.floor(); let t = q - b; let (i, j, k) = (b.x as usize, b.y as usize, b.z as usize); let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        l(l(l(val[id(i, j, k)], val[id(i + 1, j, k)], t.x), l(val[id(i, j + 1, k)], val[id(i + 1, j + 1, k)], t.x), t.y), l(l(val[id(i, j, k + 1)], val[id(i + 1, j, k + 1)], t.x), l(val[id(i, j + 1, k + 1)], val[id(i + 1, j + 1, k + 1)], t.x), t.y), t.z) };
    let mut m = sdf_nets(&val, (nx, ny, nz), lo, cell); m.skin.reserve(m.verts.len());
    for v in &mut m.verts { let p = v.p(); let n = grad(&f, p, cell * 0.8).normalize_or(Vec3::Y); v.set_n(n);
        // nearest source triangle among the surrounding grid nodes
        let q = ((p - lo) / cell).as_uvec3(); let mut best = (f32::MAX, Vec3::X, 0usize); for a in 0..8u32 { let n = id((q.x + (a & 1)) as usize, (q.y + (a >> 1 & 1)) as usize, (q.z + (a >> 2)) as usize); let t = g[n].1; if t == u32::MAX { continue } let c = &src.idx[t as usize * 3..t as usize * 3 + 3]; let e = closest(p, &[0, 1, 2].map(|k| src.verts[c[k] as usize].p())); if e.0 < best.0 { best = (e.0, e.1, t as usize * 3) } }
        let c = &src.idx[best.2..best.2 + 3]; let k = if best.1.x >= best.1.y && best.1.x >= best.1.z { 0 } else if best.1.y >= best.1.z { 1 } else { 2 }; let s = src.verts[c[k] as usize]; let ao: f32 = (0..3).map(|j| src.verts[c[j] as usize].col[3] as f32 * best.1[j]).sum();
        v.uv = s.uv; v.col = [s.col[0], s.col[1], s.col[2], ao.clamp(0.0, 255.0) as u8]; v.mat = s.mat; v.emis = s.emis; v.flags = s.flags; v.pos = (p - n * (off * 0.86)).into(); m.skin.push(src.skin[c[k] as usize]); }
    m
}
fn sdf_nets(g: &[f32], (nx, ny, nz): (usize, usize, usize), lo: Vec3, cell: f32) -> MeshData {
    let id = |i: usize, j: usize, k: usize| (k * ny + j) * nx + i; let mut vid = vec![u32::MAX; g.len()]; let mut m = MeshData::new();
    for k in 0..nz - 1 { for j in 0..ny - 1 { for i in 0..nx - 1 { let c: [f32; 8] = std::array::from_fn(|q| g[id(i + (q & 1), j + (q >> 1 & 1), k + (q >> 2))]); let neg = c.iter().filter(|x| **x < 0.0).count(); if neg == 0 || neg == 8 { continue }
        let (mut s, mut n) = (Vec3::ZERO, 0.0); for a in 0..8usize { for bit in [1usize, 2, 4] { let b = a | bit; if b == a || (c[a] < 0.0) == (c[b] < 0.0) { continue } let t = c[a] / (c[a] - c[b]); let q = |a: usize| vec3((a & 1) as f32, (a >> 1 & 1) as f32, (a >> 2) as f32); s += q(a).lerp(q(b), t); n += 1.0 } }
        vid[id(i, j, k)] = m.verts.len() as u32; m.verts.push(Vertex::new(lo + (vec3(i as f32, j as f32, k as f32) + s / n) * cell, Vec3::Y, Vec2::ZERO)); } } }
    for k in 1..nz - 1 { for j in 1..ny - 1 { for i in 1..nx - 1 { let a = g[id(i, j, k)] < 0.0; for x in 0..3 {
        let (b, q) = match x { 0 => (id(i + 1, j, k), [id(i, j - 1, k - 1), id(i, j, k - 1), id(i, j, k), id(i, j - 1, k)]), 1 => (id(i, j + 1, k), [id(i - 1, j, k - 1), id(i - 1, j, k), id(i, j, k), id(i, j, k - 1)]), _ => (id(i, j, k + 1), [id(i - 1, j - 1, k), id(i, j - 1, k), id(i, j, k), id(i - 1, j, k)]) };
        if a == (g[b] < 0.0) { continue } let v = q.map(|x| vid[x]); if v.contains(&u32::MAX) { continue } if a { m.idx.extend([v[0], v[1], v[2], v[0], v[2], v[3]]) } else { m.idx.extend([v[0], v[2], v[1], v[0], v[3], v[2]]) } } } } }
    m
}
/// Reduce a wrapped shell, spending triangles where shape or colour changes, then split vertices so each triangle has one material.
pub fn shell_lod(m: &MeshData, target: usize) -> MeshData {
    let Ok(ad) = meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&m.verts), 32, 0) else { return m.clone() };
    let at: Vec<f32> = m.verts.iter().flat_map(|v| { let n = v.n() * 0.10; let c = [0, 1, 2].map(|i| v.col[i] as f32 / 255.0 * 0.45); [n.x, n.y, n.z, c[0], c[1], c[2]] }).collect();
    let mut idx = meshopt::simplify_with_attributes_and_locks(&m.idx, &ad, &at, &[1.0; 6], 24, &vec![false; m.verts.len()], target * 3, 1.0, meshopt::SimplifyOptions::None, None);
    if idx.len() > target * 4 { idx = meshopt::simplify(&idx, &ad, target * 3, 1.0, meshopt::SimplifyOptions::None, None) }
    let mut o = MeshData::new(); let mut seen: HashMap<(u32, u8), u32> = HashMap::new();
    for t in idx.chunks(3) { let v = [0, 1, 2].map(|k| m.verts[t[k] as usize]); let lead = if v[1].mat == v[2].mat { v[1] } else { v[0] };
        for k in 0..3 { let id = *seen.entry((t[k], lead.mat)).or_insert_with(|| { let mut w = v[k]; if w.mat != lead.mat { w.mat = lead.mat; w.col = [lead.col[0], lead.col[1], lead.col[2], w.col[3]]; w.emis = lead.emis; w.flags = lead.flags } o.verts.push(w); o.skin.push(m.skin[t[k] as usize]); o.verts.len() as u32 - 1 }); o.idx.push(id) } }
    o
}
