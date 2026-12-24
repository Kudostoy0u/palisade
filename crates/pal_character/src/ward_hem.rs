//! Thin cloth on bare skin in the far versions of an outfit: no cloth of its own, but paint on the wrapped skin with a clean hem.
use super::rig::{Kit, Part};
use super::shell::{shell_lod, wrap};
use pal_core::math::lerp;
use pal_core::mesh::*;
use pal_core::*;
use rayon::prelude::*;
use std::collections::HashMap;

/// Name of a part that is thin cloth on bare skin; set it with `Kit::tag`.
pub const OVER: &str = "over";

/// All versions of an outfit with parts named `OVER`, near to far. The first two keep that cloth; the far ones wear it as paint.
pub fn levels(mut kit: Kit, targets: &[usize]) -> Vec<MeshData> {
    // the second version lifts parts without charts a little, so that cloth stays on top of skin that has lost its hollows
    kit.parts.iter_mut().filter(|p| p.name == OVER).for_each(|p| p.chart = false);
    let mut parts = kit.parts.clone();
    let mut out = kit.finish(&targets[..targets.len().min(1)]);
    // the near version holds the same corners in the same order, now shaded: the far ones start from them
    let mut at = 0;
    for p in &mut parts {
        let n = p.m.verts.len();
        p.m.verts.copy_from_slice(&out[0].verts[at..at + n]);
        at += n;
    }
    let mut solid = MeshData::new();
    parts.iter().filter(|p| p.last >= 2).for_each(|p| { solid.append(&p.m); });
    let cloth: Vec<&Part> = parts.iter().filter(|p| p.name == OVER).collect();
    let skin = paint_hems(&wrap(&solid, 0.0165), &cloth);
    out.extend(targets.iter().skip(1).map(|t| shell_lod(&skin, *t)));
    out
}

fn on_segment(p: Vec3, [a, b]: &[Vec3; 2]) -> Vec3 {
    let ab = *b - *a;
    *a + ab * ((p - *a).dot(ab) / ab.length_squared().max(1e-12)).clamp(0.0, 1.0)
}

fn distance(p: Vec3, t: &[Vec3; 3]) -> f32 {
    let n = (t[1] - t[0]).cross(t[2] - t[0]).normalize_or_zero();
    let inside = |k: usize| (t[(k + 1) % 3] - t[k]).cross(p - t[k]).dot(n) >= 0.0;
    if n != Vec3::ZERO && (0..3).all(inside) {
        return (p - t[0]).dot(n).abs();
    }
    (0..3).map(|k| on_segment(p, &[t[k], t[(k + 1) % 3]]).distance(p)).fold(f32::MAX, f32::min)
}

/// Outline of a part named `OVER`: its triangles and the open edges round it.
struct Hem { paint: Vertex, tris: Vec<[Vec3; 3]>, rim: Vec<[Vec3; 2]>, lo: Vec3, hi: Vec3 }
impl Hem {
    const REACH: f32 = 0.06;
    fn new(p: &Part) -> Hem {
        // charts split corners: weld them by position, or every seam would count as an open edge
        let key = |i: u32| p.m.verts[i as usize].pos.map(|x| (x * 4000.0).round() as i32);
        let edge = |a: u32, b: u32| if key(a) < key(b) { (key(a), key(b)) } else { (key(b), key(a)) };
        let mut uses: HashMap<_, u32> = HashMap::new();
        for t in p.m.idx.chunks(3) { for k in 0..3 { *uses.entry(edge(t[k], t[(k + 1) % 3])).or_insert(0) += 1 } }
        let at = |i: u32| p.m.verts[i as usize].p();
        let rim = p.m.idx.chunks(3).flat_map(|t| (0..3).map(move |k| (t[k], t[(k + 1) % 3]))).filter(|(a, b)| uses.get(&edge(*a, *b)) == Some(&1)).map(|(a, b)| [at(a), at(b)]).collect();
        let tris = p.m.idx.chunks(3).map(|t| [at(t[0]), at(t[1]), at(t[2])]).collect();
        let (lo, hi) = p.m.bounds();
        Hem { paint: p.m.verts.first().copied().unwrap_or_default(), tris, rim, lo: lo - Self::REACH, hi: hi + Self::REACH }
    }
    /// Distance from the hem along the surface at `p` with normal `n`: negative on the cloth, never more than `REACH` beside it.
    fn side(&self, p: Vec3, n: Vec3) -> f32 {
        if p.cmplt(self.lo).any() || p.cmpgt(self.hi).any() { return Self::REACH }
        let Some((cloth, over)) = self.tris.iter().map(|t| (distance(p, t), t)).min_by(|a, b| a.0.total_cmp(&b.0)) else { return Self::REACH };
        // an arm that hangs beside the cloth looks the other way or is too far off
        if cloth > 0.045 || (over[1] - over[0]).cross(over[2] - over[0]).dot(n) <= 0.0 { return Self::REACH }
        let Some(near) = self.rim.iter().map(|e| on_segment(p, e)).min_by(|a, b| a.distance_squared(p).total_cmp(&b.distance_squared(p))) else { return Self::REACH };
        let along = (near - p).reject_from_normalized(n.normalize_or(Vec3::Y)).length();
        if cloth + 0.001 < near.distance(p) { -along } else { along.min(Self::REACH) }
    }
    fn is_mine(&self, v: &Vertex) -> bool { v.mat == self.paint.mat && v.col[..3] == self.paint.col[..3] }
}
/// Paints thin cloth on the wrapped skin `w`. Triangles are cut along the hem and the corners there doubled, so the edge is a clean
/// line and stays one when `shell_lod` reduces the mesh (it moves seams only along themselves).
fn paint_hems(w: &MeshData, cloth: &[&Part]) -> MeshData {
    let over: Vec<Hem> = cloth.iter().map(|p| Hem::new(p)).collect();
    // per corner: distance from the nearest hem, and whose hem it is
    let side: Vec<(f32, usize)> = w.verts.par_iter().map(|v| {
        let (k, d) = over.iter().map(|h| h.side(v.p(), v.n())).enumerate().min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0, 1.0));
        (if d.abs() < 0.0015 { 0.0 } else { d }, k) // no slivers beside the hem
    }).collect();
    let cloth = |v: &Vertex| over.iter().any(|h| h.is_mine(v));
    let bare: Vec<&Vertex> = w.verts.iter().zip(&side).filter(|(v, s)| s.0 > 0.0 && v.mat == Mat::Skin as u8 && !cloth(v)).map(|(v, _)| v).collect();
    let repaint = |mut v: Vertex, on: bool, k: usize| {
        let from = if on && (v.mat == Mat::Skin as u8 || cloth(&v)) { Some(&over[k].paint) }
            else if !on && cloth(&v) { bare.iter().min_by(|a, b| a.p().distance_squared(v.p()).total_cmp(&b.p().distance_squared(v.p()))).copied() } else { None };
        if let Some(f) = from { v.mat = f.mat; v.col = [f.col[0], f.col[1], f.col[2], v.col[3]]; v.emis = f.emis; v.flags = f.flags }
        v
    };
    let mut o = MeshData::new();
    // corner (i, i) or cut of the edge (i, j), once for each side of the hem
    let mut made: HashMap<(u32, u32, bool), u32> = HashMap::new();
    for t in w.idx.chunks(3) {
        let d = [0, 1, 2].map(|k| side[t[k] as usize]);
        let owner = d.iter().min_by(|a, b| a.0.total_cmp(&b.0)).map_or(0, |s| s.1);
        for on in [false, true] {
            let sign = if on { -1.0 } else { 1.0 };
            if on && d.iter().all(|s| s.0 >= 0.0) { continue }
            let mut poly: Vec<u32> = vec![];
            for k in 0..3 {
                let (i, j, a, b) = (t[k], t[(k + 1) % 3], d[k].0, d[(k + 1) % 3].0);
                let mut corner = |i: u32, j: u32, u: f32| {
                    let (i, j, u) = if i <= j { (i, j, u) } else { (j, i, 1.0 - u) };
                    let id = *made.entry((i, j, on)).or_insert_with(|| {
                        let (p, q) = (w.verts[i as usize], w.verts[j as usize]);
                        let mut v = if u < 0.5 { p } else { q };
                        v.pos = p.p().lerp(q.p(), u).into(); v.set_n(p.n().lerp(q.n(), u)); v.uv = [lerp(p.uv[0], q.uv[0], u), lerp(p.uv[1], q.uv[1], u)];
                        o.verts.push(repaint(v, on, owner)); o.skin.push(w.skin[if u < 0.5 { i } else { j } as usize]);
                        o.verts.len() as u32 - 1
                    });
                    poly.push(id)
                };
                if a * sign >= 0.0 { corner(i, i, 0.0) }
                if a * b < 0.0 { corner(i, j, a / (a - b)) }
            }
            if !on && d.iter().any(|s| s.0 < 0.0) && !d.iter().any(|s| s.0 > 0.0) { continue }
            for k in 2..poly.len() { o.idx.extend([poly[0], poly[k - 1], poly[k]]) }
        }
    }
    o.compact()
}
