//! The shadow bake of every model, and its search tree: the nearest triangle on a short ray, and which one.
//! In a file of its own because it only sets the vertex shade when the game starts: no painted pack depends on it, while tk.rs is in the key of all of them.
//! The tree is the private `AoTree` of pal_core::mesh plus the triangle's number. mesh.rs is in the key of every pack, the outfits' too; when it changes for
//! another reason, make that one public and drop this one.
use pal_core::glam::*;
use pal_core::math::{lerp, saturate, Rng};
use pal_core::{MeshData, Vertex};
use rayon::prelude::*;
use std::collections::HashMap;

/// AO bake. Vertices buried inside another part would go black and bleed into visible faces, so they borrow from visible neighbours.
pub fn bake(mut m: MeshData, rays: usize, dist: f32, ground: bool) -> MeshData {
    let tree = Tree::new(&m); let mut rng = Rng::new(11); let dirs: Vec<Vec3> = (0..rays).map(|_| rng.on_sphere()).collect();
    let fnrm: Vec<Vec3> = m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (b - a).cross(c - a) }).collect();
    // neighbours that differ only in colour or uv lie in the same shadow
    let mut seen: HashMap<([u32; 3], [i8; 4]), u32> = HashMap::new(); let mut once: Vec<&Vertex> = vec![]; let of: Vec<u32> = m.verts.iter().map(|v| *seen.entry((v.pos.map(f32::to_bits), v.nrm)).or_insert_with(|| { once.push(v); once.len() as u32 - 1 })).collect();
    let shade: Vec<f32> = once.par_iter().map(|v| { let n = v.n(); let o = v.p() + n * (dist * 0.012); let (mut occ, mut back) = (0.0, 0);
        for d in &dirs { let d = (*d * 0.97 + n).normalize_or(n); let mut t = dist * 1.0001; if let Some((h, id)) = tree.hit(o, d, dist) { t = h; if fnrm[id as usize].dot(d) > 0.0 { back += 1; } }
            if ground && d.y < -1e-4 { let q = -o.y / d.y; if q > 0.0 { t = t.min(q) } } if t < dist { occ += 1.0 - t / dist * 0.75 } }
        if back * 2 > rays { -1.0 } else { (1.0 - occ / rays as f32).clamp(0.0, 1.0) } }).collect(); let mut ao: Vec<f32> = of.iter().map(|&i| shade[i as usize]).collect();
    for _ in 0..3 { let mut acc = vec![(0.0f32, 0.0f32); ao.len()]; for t in m.idx.chunks(3) { for k in 0..3 { let i = t[k] as usize; if ao[i] >= 0.0 { continue } for q in 1..3 { let j = t[(k + q) % 3] as usize; if ao[j] >= 0.0 { acc[i].0 += ao[j]; acc[i].1 += 1.0 } } } } for (a, s) in ao.iter_mut().zip(acc) { if *a < 0.0 && s.1 > 0.0 { *a = s.0 / s.1 * 0.8 } } }
    for (v, a) in m.verts.iter_mut().zip(ao) { v.col[3] = (lerp(0.2, 1.0, saturate(if a < 0.0 { 0.35 } else { a * 1.12 })) * 255.0) as u8; } m
}

pub struct Tree { nodes: Vec<Node>, tris: Vec<[Vec3; 3]>, ids: Vec<u32> }
/// Inner node: `n` = 0, the left child follows directly, `a` is the right one. Leaf: `n` triangles from `a` on.
#[derive(Clone, Copy)] struct Node { lo: Vec3A, hi: Vec3A, a: u32, n: u32 }
struct Tri { corner: [Vec3; 3], id: u32, lo: Vec3A, hi: Vec3A, mid: Vec3A }
type Box3 = (Vec3A, Vec3A);
const NONE: Box3 = (Vec3A::splat(f32::MAX), Vec3A::splat(f32::MIN));
fn grow(b: &mut Box3, lo: Vec3A, hi: Vec3A) { b.0 = b.0.min(lo); b.1 = b.1.max(hi) }
fn area(b: &Box3) -> f32 { let d = (b.1 - b.0).max(Vec3A::ZERO); d.x * d.y + d.y * d.z + d.z * d.x }

impl Tree {
    pub fn new(m: &MeshData) -> Self {
        let mut t: Vec<Tri> = m.idx.chunks_exact(3).enumerate().map(|(id, c)| {
            let q = [0, 1, 2].map(|k| m.verts[c[k] as usize].p()); let (lo, hi) = (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2]));
            Tri { corner: [q[0], q[1] - q[0], q[2] - q[0]], id: id as u32, lo: lo.into(), hi: hi.into(), mid: ((lo + hi) * 0.5).into() } }).collect();
        let mut nodes = Vec::with_capacity(t.len()); if !t.is_empty() { build(&mut t, 0, 0, &mut nodes) }
        Tree { nodes, ids: t.iter().map(|x| x.id).collect(), tris: t.into_iter().map(|x| x.corner).collect() }
    }
    /// (distance, number of the triangle) of the nearest hit closer than `max`; of two at the same distance the one that comes first in the mesh.
    pub fn hit(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, u32)> {
        if self.nodes.is_empty() { return None }
        let (oa, inv) = (Vec3A::from(o), Vec3A::from(d.recip())); let (mut best, mut id) = (max, None);
        let enter = |n: &Node| { let (a, b) = ((n.lo - oa) * inv, (n.hi - oa) * inv); (a.min(b).max_element().max(0.0), a.max(b).min_element()) };
        let mut stack = [(0u32, 0.0f32); 96]; let mut sp = 0; let r = enter(&self.nodes[0]); if r.0 <= r.1.min(best) { stack[0] = (0, r.0); sp = 1 }
        while sp > 0 { sp -= 1; let (i, near) = stack[sp]; if near > best { continue } let n = self.nodes[i as usize];
            if n.n == 0 { // both children, the nearer one on top of the stack
                let (p, q) = (i + 1, n.a); let (a, b) = (enter(&self.nodes[p as usize]), enter(&self.nodes[q as usize])); let (ha, hb) = (a.0 <= a.1.min(best), b.0 <= b.1.min(best));
                let (first, second) = if a.0 <= b.0 { ((hb, q, b.0), (ha, p, a.0)) } else { ((ha, p, a.0), (hb, q, b.0)) };
                for (hit, k, t) in [first, second] { if hit { stack[sp] = (k, t); sp += 1 } } continue }
            for k in n.a..n.a + n.n { let [p, e1, e2] = self.tris[k as usize]; let h = d.cross(e2); let det = e1.dot(h); if det.abs() < 1e-12 { continue }
                let s = (o - p) / det; let u = s.dot(h); if !(0.0..=1.0).contains(&u) { continue } let c = s.cross(e1); let v = d.dot(c); if v < 0.0 || u + v > 1.0 { continue }
                let t = e2.dot(c); let i = self.ids[k as usize];
                if t > 1e-5 && (t < best || t == best && id.is_some_and(|j| i < j)) { best = t; id = Some(i) } } }
        id.map(|i| (best, i))
    }
}
/// Splits where the surface to be searched becomes smallest (12 bins per axis). From level 60 on it halves the list instead: no tree gets deeper than the stack of `hit`.
fn build(t: &mut [Tri], at: usize, level: u32, nodes: &mut Vec<Node>) {
    const BINS: usize = 12; let (mut bb, mut cb) = (NONE, NONE); for x in t.iter() { grow(&mut bb, x.lo, x.hi); grow(&mut cb, x.mid, x.mid) }
    // flat boxes: a grazing ray must not be lost to rounding
    let pad = bb.0.abs().max(bb.1.abs()) * 1e-6 + 1e-5; let id = nodes.len(); nodes.push(Node { lo: bb.0 - pad, hi: bb.1 + pad, a: at as u32, n: t.len() as u32 }); if t.len() <= 2 { return }
    let d = cb.1 - cb.0; let (mut best, mut cut) = (area(&bb) * t.len() as f32, None);
    for ax in 0..3 { if d[ax] < 1e-6 || level >= 60 { continue } let k = BINS as f32 * 0.9999 / d[ax]; let bin = |x: &Tri| (((x.mid[ax] - cb.0[ax]) * k) as usize).min(BINS - 1);
        let mut bins = [(NONE, 0u32); BINS]; for x in t.iter() { let b = &mut bins[bin(x)]; grow(&mut b.0, x.lo, x.hi); b.1 += 1 }
        let mut right = [f32::MAX; BINS]; let (mut r, mut n) = (NONE, 0); for i in (1..BINS).rev() { if bins[i].1 > 0 { grow(&mut r, bins[i].0.0, bins[i].0.1); n += bins[i].1 } if n > 0 { right[i] = area(&r) * n as f32 } }
        let (mut l, mut n) = (NONE, 0); for i in 0..BINS - 1 { if bins[i].1 > 0 { grow(&mut l, bins[i].0.0, bins[i].0.1); n += bins[i].1 } if n == 0 || right[i + 1] == f32::MAX { continue } let c = area(&l) * n as f32 + right[i + 1]; if c < best { best = c; cut = Some((ax, i, k)) } } }
    let mid = match cut {
        Some((ax, i, k)) => { let mut m = 0; for j in 0..t.len() { if (((t[j].mid[ax] - cb.0[ax]) * k) as usize).min(BINS - 1) <= i { t.swap(j, m); m += 1 } } m }
        None if t.len() <= 4 => return, None => t.len() / 2 };
    if mid == 0 || mid == t.len() { return }
    let (l, r) = t.split_at_mut(mid); build(l, at, level + 1, nodes); nodes[id].a = nodes.len() as u32; nodes[id].n = 0; build(r, at + mid, level + 1, nodes)
}

#[cfg(test)]
mod tests {
    use super::*; use pal_core::{mesh::TriBvh, math::Rng, Vertex};
    /// The same answers as pal_core's plain tree, except where that one loses a grazing hit on a flat box.
    #[test] fn the_nearest_triangle_is_found() {
        let mut r = Rng::new(3); let mut m = MeshData::new(); for i in 0..2000u32 { let c = vec3(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)); for _ in 0..3 { m.verts.push(Vertex::new(c + r.on_sphere() * 0.2, Vec3::Y, Vec2::ZERO)) } m.idx.extend([i * 3, i * 3 + 1, i * 3 + 2]) }
        let (a, b) = (TriBvh::new(&m), Tree::new(&m)); let (mut hits, mut other) = (0, 0); for _ in 0..20_000 { let (o, d) = (r.on_sphere(), r.on_sphere()); let (x, y) = (a.hit_tri(o, d, 0.5), b.hit(o, d, 0.5)); hits += y.is_some() as u32; other += (x.map(|h| h.1) != y.map(|h| h.1)) as u32; }
        assert!(hits > 5_000 && other <= 2, "{hits} hits, {other} different"); assert!(Tree::new(&MeshData::new()).hit(Vec3::ZERO, Vec3::Y, 1.0).is_none());
    }
    /// A thousand triangles in one place cannot be split by their middles: the tree must stay shallow all the same.
    #[test] fn a_pile_in_one_place_is_no_trouble() {
        let mut m = MeshData::new(); for i in 0..1000u32 { for p in [Vec3::ZERO, Vec3::X, Vec3::Z] { m.verts.push(Vertex::new(p, Vec3::Y, Vec2::ZERO)) } m.idx.extend([i * 3, i * 3 + 1, i * 3 + 2]) }
        assert!(Tree::new(&m).hit(vec3(0.2, 1.0, 0.2), Vec3::NEG_Y, 2.0).is_some_and(|h| (h.0 - 1.0).abs() < 1e-5));
    }
}
