//! Finds where a strap, plate or pouch ends: hard edges between a wide face and the narrow cut edge beside it, as sewing lines for [`crate::paint::Look::sewn`].
use crate::paint::Seam;
use pal_core::glam::*;
use pal_core::mesh::MeshData;
use std::collections::BTreeMap;

/// Styles of the lines returned by [`rims`]: 0 rim of a wide face, room for stitches; 1 fold between two wide faces; 2 rim of a face too slim to be sewn.
/// Along 0 and 2 the wide face lies on the positive side, the cut edge on the negative.
/// `keep` picks triangles by their first vertex, `deg` is the smallest angle that counts as an edge, faces slimmer than `cut` metres are cut edges.
pub fn rims(m: &MeshData, keep: impl Fn(&pal_core::mesh::Vertex) -> bool, deg: f32, cut: f32) -> Vec<Seam> {
    let mut ids: BTreeMap<[i32; 3], usize> = BTreeMap::new(); let mut pos: Vec<Vec3> = vec![];
    let mut weld = |p: Vec3| { let k = (p * 20000.0).round().as_ivec3().to_array(); *ids.entry(k).or_insert_with(|| { pos.push(p); pos.len() - 1 }) };
    let f: Vec<[usize; 3]> = m.idx.chunks_exact(3).filter(|c| keep(&m.verts[c[0] as usize])).map(|c| [0, 1, 2].map(|k| weld(m.verts[c[k] as usize].p()))).filter(|t| t[0] != t[1] && t[1] != t[2] && t[0] != t[2]).collect();
    let cr: Vec<Vec3> = f.iter().map(|t| (pos[t[1]] - pos[t[0]]).cross(pos[t[2]] - pos[t[0]])).collect();
    let mut edges: BTreeMap<(usize, usize), Vec<(usize, bool)>> = BTreeMap::new(); for (i, t) in f.iter().enumerate() { for k in 0..3 { let (a, b) = (t[k], t[(k + 1) % 3]); edges.entry((a.min(b), a.max(b))).or_default().push((i, a < b)) } }
    let lim = deg.to_radians().cos(); let sharp = |a: usize, b: usize| cr[a].normalize_or_zero().dot(cr[b].normalize_or_zero()) < lim;
    let mut up: Vec<usize> = (0..f.len()).collect(); fn root(up: &mut [usize], mut i: usize) -> usize { while up[i] != i { up[i] = up[up[i]]; i = up[i] } i }
    for e in edges.values() { if let [a, b] = e[..] { if !sharp(a.0, b.0) { let (x, y) = (root(&mut up, a.0), root(&mut up, b.0)); up[x.max(y)] = x.min(y) } } }
    let reg: Vec<usize> = (0..f.len()).map(|i| root(&mut up, i)).collect(); let mut area = vec![0.0f32; f.len()]; let mut rim = vec![0.0f32; f.len()]; for (i, c) in cr.iter().enumerate() { area[reg[i]] += c.length() * 0.5 }
    for (k, e) in &edges { let l = pos[k.0].distance(pos[k.1]); match e[..] { [a, b] if reg[a.0] != reg[b.0] => { rim[reg[a.0]] += l; rim[reg[b.0]] += l } [a] => rim[reg[a.0]] += l, _ => {} } }
    let width = |i: usize| 2.0 * area[reg[i]] / rim[reg[i]].max(1e-6);
    let mut dirs: [Vec<(usize, usize)>; 3] = Default::default();
    for (k, e) in &edges { let [a, b] = e[..] else { continue }; if reg[a.0] == reg[b.0] { continue } let (na, nb) = (width(a.0) < cut, width(b.0) < cut); if na && nb { continue }
        let (st, by) = if na || nb { let (n, w) = if na { (a, b) } else { (b, a) }; (if width(w.0) < 0.020 { 2 } else { 0 }, n) } else { (1, a) }; dirs[st].push(if by.1 { (k.0, k.1) } else { (k.1, k.0) }) }
    let mut out = vec![];
    for (style, es) in dirs.iter().enumerate() {
        let mut from: BTreeMap<usize, Vec<usize>> = BTreeMap::new(); let mut into = vec![0u32; pos.len()]; for (i, e) in es.iter().enumerate() { from.entry(e.0).or_default().push(i); into[e.1] += 1 }
        let mut used = vec![false; es.len()]; let mut order: Vec<usize> = (0..es.len()).collect(); order.sort_by_key(|&i| (into[es[i].0] > 0, i));
        for s in order { if used[s] { continue } used[s] = true; let mut path = vec![pos[es[s].0], pos[es[s].1]]; let mut at = es[s].1;
            while let Some(v) = from.get(&at) { let d = (path[path.len() - 1] - path[path.len() - 2]).normalize_or_zero(); let q = path[path.len() - 1];
                let Some((dot, i)) = v.iter().filter(|&&i| !used[i]).map(|&i| ((pos[es[i].1] - q).normalize_or_zero().dot(d), i)).max_by(|a, b| a.0.total_cmp(&b.0)) else { break }; if dot < 0.2 { break } used[i] = true; at = es[i].1; path.push(pos[at]) }
            out.push(Seam { path, style }) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::Seams;
    use pal_core::mesh::{bbox, Vertex};
    /// A flat plate: the rim of its broad faces is found on all four sides, stitches would land on the broad face and the cut edge is on the negative side.
    #[test] fn a_plate_has_rims_with_the_broad_face_on_the_positive_side() {
        let m = bbox(vec3(0.100, 0.006, 0.080), 0.0, 0); let r = rims(&m, |_: &Vertex| true, 40.0, 0.010); assert!(!r.is_empty() && r.iter().all(|s| s.style == 0));
        let len: f32 = r.iter().flat_map(|s| s.path.windows(2)).map(|w| w[0].distance(w[1])).sum(); assert!((len - 0.72).abs() < 0.01, "{len}");
        let s = Seams::new(&r, 0.02);
        for (x, z) in [(0.045, 0.0), (-0.045, 0.0), (0.0, 0.035), (0.0, -0.035)] { for up in [1.0f32, -1.0] { let h = s.at(vec3(x, 0.003 * up, z), Vec3::Y * up); assert!((h.d - 0.005).abs() < 1e-3, "{x} {z} {up}: {}", h.d) } }
        let h = s.at(vec3(0.050, 0.001, 0.0), Vec3::X); assert!(h.d < -0.001 && h.d > -0.004, "{}", h.d);
    }
}
