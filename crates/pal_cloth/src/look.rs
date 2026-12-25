//! From pattern to picture: a two-sided mesh with thickness, sewn hems, folds in relief and trims, skinned to the simulation nodes.
//! Weights ease in and out between nodes, which makes the drawn surface pass through every node with the node's own slope: round, not faceted.
use crate::pattern::*;
use glam::*;
use pal_core::{math::*, mesh::*, Mat};
use std::{f32::consts::PI, sync::Arc};

/// (material, sRGB) at pattern position (u, v)
pub type Paint = Arc<dyn Fn(f32, f32) -> (Mat, [u8; 3]) + Send + Sync>;
/// metres outward at (u, v)
pub type Relief = Arc<dyn Fn(f32, f32) -> f32 + Send + Sync>;
/// Things sewn on.
#[derive(Clone)]
pub enum Trim {
    /// a raised strip along a line of (u, v) points on the outside: stitching, binding, tape
    Strip { panel: usize, path: Vec<Vec2>, width: f32, lift: f32, mat: Mat, col: [u8; 3] },
    /// a stiff thing that rides on the cloth; modelled around the origin, +Z away from the cloth, +Y toward the pins
    Stud { panel: usize, at: Vec2, mesh: MeshData },
}
#[derive(Clone)]
pub struct Look {
    /// metres, drawn thicker than life so an edge reads at 3 m
    pub thick: f32, /// width of the folded hem along the free edges, metres; 0 = raw edge
    pub hem: f32, /// standing folds, one entry per panel (the last one repeats); same for the two paints
    pub relief: Vec<Relief>, pub outside: Vec<Paint>, pub inside: Vec<Paint>, pub trims: Vec<Trim>,
    /// quads per cell for the first two LODs, and the four hand-over distances
    pub quads: [usize; 2], pub dist: [f32; 4],
    /// texture repeats relative to the material's natural size
    pub weave: f32,
}
impl Look {
    pub fn plain(mat: Mat, out: [u8; 3], lining: [u8; 3]) -> Look { Look { thick: 0.006, hem: 0.030, relief: vec![Arc::new(|_, _| 0.0)], outside: vec![Arc::new(move |_, _| (mat, out))], inside: vec![Arc::new(move |_, _| (mat, lining))], trims: vec![], quads: [4, 2], dist: [11.0, 30.0, 85.0, 420.0], weave: 2.2 } }
    pub fn build(&self, c: &Cloth) -> Vec<(MeshData, f32)> { (0..4).map(|l| (self.lod(c, l), self.dist[l])).collect() }
    fn lod(&self, c: &Cloth, lod: usize) -> MeshData {
        let mut o = MeshData::new(); let mut base = 0; let flat: Relief = Arc::new(|_, _| 0.0);
        for (k, p) in c.panels.iter().enumerate() {
            let s = Surf { p, base, coarse: lod >= 2, relief: pick(&self.relief, k).unwrap_or(&flat).clone(), hem: self.hem, flip: flip(p) }; o.append(&self.sheet(&s, k, lod));
            if lod < 2 { for t in &self.trims { match t { Trim::Strip { panel, path, width, lift, mat, col } if *panel == k => { o.append(&strip(&s, self.thick, path, *width, *lift, *mat, *col, lod)); } Trim::Stud { panel, at, mesh } if *panel == k => { o.append(&stud(&s, self.thick, *at, mesh)); } _ => {} } } }
            base += p.nodes.len()
        }
        o
    }
    fn sheet(&self, s: &Surf, k: usize, lod: usize) -> MeshData {
        let p = s.p; let (nu, nv) = match lod { 0 | 1 => ((p.cols - 1) * self.quads[lod].max(1), (p.rows - 1) * self.quads[lod].max(1)), 2 => (p.cols - 1, p.rows - 1), _ => ((p.cols - 1) / 2, (p.rows - 1) / 2) };
        let paint = |f: Option<&Paint>, u: f32, v: f32| f.map_or((Mat::Fabric, [200; 3]), |f| f(u, v)); let (out, ins) = (pick(&self.outside, k), pick(&self.inside, k)); let mut m = MeshData::new(); let half = self.thick * 0.5; let w = nu + 1;
        let vert = |m: &mut MeshData, u: f32, v: f32, h: f32, n: Vec3, side: bool| {
            let pt = (p.cut)(u, v); let (mat, c) = paint(if side { out } else { ins }, u, v); let uv = vec2(pt.x, -pt.y) * (self.weave / mat.info().tile_m);
            let mut x = Vertex::new(s.point(u, v) + s.normal(u, v) * h, n, uv); x.mat = mat as u8; x.col = [c[0], c[1], c[2], (s.shade(u, v, side) * 255.0) as u8]; m.verts.push(x); m.skin.push(s.skin(u, v));
        };
        // thick at the edges, where it shows; further in the lining lies close behind the outside, so that it cannot come through a sharp crease
        let lining = |u: f32, v: f32| { let e = s.edge(u, v).min((p.cut)(u, v).distance((p.cut)(u, 0.0))); -lerp(half, 0.0006, smoothstep(0.03, 0.09, e)) };
        for side in [true, false] {
            let b = m.verts.len() as u32; let sg = if side { 1.0 } else { -1.0 };
            for j in 0..=nv { for i in 0..=nu { let (u, v) = (i as f32 / nu as f32, j as f32 / nv as f32); vert(&mut m, u, v, if side { half } else { lining(u, v) }, s.bumped(u, v) * sg, side) } }
            for j in 0..nv { for i in 0..nu { let a = b + (j * w + i) as u32; quad(&mut m, [a, a + 1, a + 1 + w as u32, a + w as u32], s.bumped((i as f32 + 0.5) / nu as f32, (j as f32 + 0.5) / nv as f32) * sg) } }
        }
        // rounded edge all the way round
        let g = |i: usize, j: usize| vec2(i as f32 / nu as f32, j as f32 / nv as f32); let mut ring: Vec<Vec2> = (0..nu).map(|i| g(i, 0)).collect(); ring.extend((0..nv).map(|j| g(nu, j))); ring.extend((1..=nu).rev().map(|i| g(i, nv))); ring.extend((1..=nv).rev().map(|j| g(0, j)));
        let seg = [4, 2, 1, 1][lod.min(3)]; let b = m.verts.len() as u32; let c = ring.len(); let mid = s.point(0.5, 0.5); let mut outs = vec![];
        for r in 0..=c {
            let (a, q, z) = (ring[r % c], ring[(r + 1) % c], ring[(r + c - 1) % c]); let n = s.normal(a.x, a.y); let here = s.point(a.x, a.y);
            let mut e = (s.point(q.x, q.y) - s.point(z.x, z.y)).cross(n).normalize_or(Vec3::X); if e.dot(here - mid) < 0.0 { e = -e } outs.push(e);
            for k in 0..=seg { let (sn, cs) = (PI * k as f32 / seg as f32).sin_cos(); let i = m.verts.len(); vert(&mut m, a.x, a.y, half * cs, (n * cs + e * sn).normalize_or(n), k * 2 <= seg); m.verts[i].pos = (m.verts[i].p() + e * half * sn).into(); }
        }
        for r in 0..c { for k in 0..seg { let (i, j) = (b + (r * (seg + 1) + k) as u32, b + ((r + 1) * (seg + 1) + k) as u32); let (sn, cs) = (PI * (k as f32 + 0.5) / seg as f32).sin_cos(); let a = ring[r]; quad(&mut m, [i, i + 1, j + 1, j], s.normal(a.x, a.y) * cs + (outs[r] + outs[r + 1]) * 0.5 * sn) } }
        m
    }
}
fn pick<T>(v: &[T], k: usize) -> Option<&T> { v.get(k).or(v.last()) }
fn quad(m: &mut MeshData, q: [u32; 4], n: Vec3) { let p = q.map(|i| m.verts[i as usize].p()); let c = (p[2] - p[0]).cross(p[3] - p[1]); if c.dot(n) >= 0.0 { m.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]) } else { m.idx.extend([q[0], q[2], q[1], q[0], q[3], q[2]]) } }
/// Same rule as the solver's: which way the pattern's front faces when worn.
fn flip(p: &Panel) -> f32 { let k = (p.rows / 2) * p.cols + p.cols / 2; let n = &p.nodes; let c = (n[k + 1].pose - n[k - 1].pose).cross(n[k + p.cols].pose - n[k - p.cols].pose); if c.dot(n[k].out) < 0.0 { -1.0 } else { 1.0 } }
struct Surf<'a> { p: &'a Panel, base: usize, coarse: bool, relief: Relief, hem: f32, flip: f32 }
impl Surf<'_> {
    fn normal(&self, u: f32, v: f32) -> Vec3 { let c = &self.p.cut; let [a, b, d, f] = span(u, v, 0.004); ((c(b, v) - c(a, v)).cross(c(u, f) - c(u, d)) * self.flip).normalize_or(Vec3::Z) }
    /// metres to the nearest free edge (the pinned top edge does not count)
    fn edge(&self, u: f32, v: f32) -> f32 { let c = &self.p.cut; let q = c(u, v); q.distance(c(u, 1.0)).min(q.distance(c(0.0, v))).min(q.distance(c(1.0, v))) }
    /// standing folds, plus the doubled cloth of the hem with the seam pulled in at its inner line
    fn height(&self, u: f32, v: f32) -> f32 { let r = (self.relief)(u, v); if self.hem <= 0.0 { return r } let e = self.edge(u, v) / self.hem; r + 0.0022 * (1.0 - smoothstep(0.80, 0.98, e)) - 0.0016 * (1.0 - smoothstep(0.0, 0.16, (e - 1.0).abs())) }
    fn point(&self, u: f32, v: f32) -> Vec3 { (self.p.cut)(u, v) + self.normal(u, v) * self.height(u, v) }
    fn bumped(&self, u: f32, v: f32) -> Vec3 { let [a, b, d, f] = span(u, v, 0.006); ((self.point(b, v) - self.point(a, v)).cross(self.point(u, f) - self.point(u, d)) * self.flip).normalize_or(Vec3::Z) }
    /// painted-in occlusion: valleys between folds, the hem seam, and the sheltered inside
    fn shade(&self, u: f32, v: f32, side: bool) -> f32 {
        let r = &self.relief; let e = 0.035; let m = (r((u - e).max(0.0), v) + r((u + e).min(1.0), v)) * 0.5 - r(u, v); let m = if side { m } else { -m }; let a = 1.0 - (m * 48.0).clamp(0.0, 0.50); let a = if side { a } else { a * lerp(0.55, 0.82, v) };
        let k = if self.hem > 0.0 { 0.22 * (1.0 - smoothstep(0.0, 0.18, (self.edge(u, v) / self.hem - 1.0).abs())) } else { 0.0 }; (a * (1.0 - k)).clamp(0.2, 1.0)
    }
    fn skin(&self, u: f32, v: f32) -> SkinAttr {
        let st = if self.coarse { 2 } else { 1 }; let f = |x: f32, n: usize| { let c = (n - 1) / st; let g = x.clamp(0.0, 1.0) * c as f32; let i = (g as usize).min(c - 1); let t = g - i as f32; (i * st, t * t * (3.0 - 2.0 * t)) }; let ((i, a), (j, b)) = (f(u, self.p.cols), f(v, self.p.rows));
        let id = |i: usize, j: usize| (self.base + j * self.p.cols + i) as u8; let mut w = [(1.0 - a) * (1.0 - b), a * (1.0 - b), (1.0 - a) * b, a * b].map(|x| (x * 255.0).round() as i32); let big = (0..4).max_by_key(|k| w[*k]).unwrap_or(0); w[big] += 255 - w.iter().sum::<i32>();
        SkinAttr { joints: [id(i, j), id(i + st, j), id(i, j + st), id(i + st, j + st)], weights: w.map(|x| x.clamp(0, 255) as u8) }
    }
}
fn span(u: f32, v: f32, e: f32) -> [f32; 4] { [(u - e).max(0.0), (u + e).min(1.0), (v - e).max(0.0), (v + e).min(1.0)] }
#[allow(clippy::too_many_arguments)]
fn strip(s: &Surf, thick: f32, path: &[Vec2], width: f32, lift: f32, mat: Mat, col: [u8; 3], lod: usize) -> MeshData {
    let mut m = MeshData::new(); if path.len() < 2 { return m }
    let pts: Vec<Vec2> = if lod == 0 || path.len() < 5 { path.to_vec() } else { let mut p: Vec<Vec2> = path.iter().step_by(2).copied().collect(); if path.len() % 2 == 0 { p.extend(path.last()) } p }; let k = 1.0 / mat.info().tile_m; let mut len = 0.0; let mut last: Option<Vec3> = None;
    for (i, a) in pts.iter().enumerate() {
        let (b, c) = (pts[i.max(1) - 1], pts[(i + 1).min(pts.len() - 1)]); let n = s.bumped(a.x, a.y); let q = s.point(a.x, a.y) + n * (thick * 0.5); let t = (s.point(c.x, c.y) - s.point(b.x, b.y)).normalize_or(Vec3::X); let e = n.cross(t).normalize_or(Vec3::Y); if let Some(l) = last { len += q.distance(l) } last = Some(q);
        for (x, y, nn) in [(-0.5, -0.0006, -e), (-0.34, lift, n - e * 0.5), (0.34, lift, n + e * 0.5), (0.5, -0.0006, e)] { let mut v = Vertex::new(q + e * (width * x) + n * y, nn, vec2(x * width, len) * k); v.mat = mat as u8; v.col = [col[0], col[1], col[2], 245]; m.verts.push(v); m.skin.push(s.skin(a.x, a.y)) }
    }
    for i in 0..pts.len() - 1 { for j in 0..3u32 { let a = i as u32 * 4 + j; let n = m.verts[a as usize].n() + m.verts[a as usize + 1].n(); quad(&mut m, [a, a + 1, a + 5, a + 4], n) } }
    let e = m.verts.len() as u32 - 4; let d = m.verts[4].p() - m.verts[0].p(); quad(&mut m, [0, 1, 2, 3], -d); let d = m.verts[e as usize].p() - m.verts[e as usize - 4].p(); quad(&mut m, [e, e + 1, e + 2, e + 3], d); m
}
fn stud(s: &Surf, thick: f32, at: Vec2, mesh: &MeshData) -> MeshData {
    let n = s.bumped(at.x, at.y); let up = (s.point(at.x, (at.y - 0.02).max(0.0)) - s.point(at.x, (at.y + 0.02).min(1.0))).normalize_or(Vec3::Y); let x = up.cross(n).normalize_or(Vec3::X); let y = n.cross(x);
    let mut m = mesh.clone().transform(Mat4::from_cols(x.extend(0.0), y.extend(0.0), n.extend(0.0), (s.point(at.x, at.y) + n * thick * 0.5).extend(1.0))); m.skin = vec![s.skin(at.x, at.y); m.verts.len()]; m
}
