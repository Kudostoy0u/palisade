//! Mesh container and modelling toolkit (bevelled boxes, lathes, lofts, extrusions, SDF surface nets, AO bake, LOD).
use crate::material::Mat;
use crate::math::*;
use bytemuck::{Pod, Zeroable};
use glam::*;
use rayon::prelude::*;
use std::collections::HashMap;
use std::f32::consts::TAU;

/// 32 bytes, uploaded verbatim to the GPU.
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub nrm: [i8; 4],
    pub uv: [f32; 2],
    /// sRGB tint, a = baked ambient occlusion (255 = open).
    pub col: [u8; 4],
    pub mat: u8,
    /// wind sway weight 0..255
    pub wind: u8,
    /// emissive strength 0..255 (vertex colour * emis/255 * 8)
    pub emis: u8,
    /// bit0: colour is a "primary skin tint" slot, bit1: secondary slot (multiplied by instance tint / tint2)
    pub flags: u8,
}
impl Vertex {
    pub fn p(&self) -> Vec3 { Vec3::from(self.pos) }
    pub fn n(&self) -> Vec3 { vec3(self.nrm[0] as f32, self.nrm[1] as f32, self.nrm[2] as f32) / 127.0 }
    pub fn set_n(&mut self, n: Vec3) { let n = n.normalize_or(Vec3::Y) * 127.0; self.nrm = [n.x.round() as i8, n.y.round() as i8, n.z.round() as i8, 0] }
    pub fn new(p: Vec3, n: Vec3, uv: Vec2) -> Self {
        let mut v = Vertex { pos: p.into(), uv: uv.into(), col: [255; 4], ..Default::default() }; v.set_n(n); v
    }
}
#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug, Default)]
pub struct SkinAttr { pub joints: [u8; 4], pub weights: [u8; 4] }

#[derive(Clone, Default, Debug)]
pub struct MeshData { pub verts: Vec<Vertex>, pub idx: Vec<u32>, /// empty, or one per vertex
    pub skin: Vec<SkinAttr> }

pub fn rgb(hex: u32) -> [u8; 3] { [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8] }
pub fn mix_rgb(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] { std::array::from_fn(|i| lerp(a[i] as f32, b[i] as f32, saturate(t)) as u8) }
pub fn mul_rgb(a: [u8; 3], k: f32) -> [u8; 3] { a.map(|c| (c as f32 * k).clamp(0.0, 255.0) as u8) }

impl MeshData {
    pub fn new() -> Self { Self::default() }
    pub fn tris(&self) -> usize { self.idx.len() / 3 }
    pub fn bounds(&self) -> (Vec3, Vec3) {
        self.verts.iter().fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |(a, b), v| (a.min(v.p()), b.max(v.p())))
    }
    pub fn append(&mut self, o: &MeshData) -> &mut Self {
        let b = self.verts.len() as u32; let skinned = !o.skin.is_empty() || !self.skin.is_empty();
        if skinned { self.skin.resize(self.verts.len(), SkinAttr { joints: [0; 4], weights: [255, 0, 0, 0] }); }
        self.verts.extend_from_slice(&o.verts); self.idx.extend(o.idx.iter().map(|i| i + b));
        if skinned { if o.skin.is_empty() { self.skin.resize(self.verts.len(), SkinAttr { joints: [0; 4], weights: [255, 0, 0, 0] }) } else { self.skin.extend_from_slice(&o.skin) } }
        self
    }
    pub fn with(mut self, o: MeshData) -> Self { self.append(&o); self }
    pub fn transform(mut self, m: Mat4) -> Self {
        let nm = Mat3::from_mat4(m).inverse().transpose();
        for v in &mut self.verts { v.pos = m.transform_point3(v.p()).into(); let n = nm * v.n(); v.set_n(n); }
        if m.determinant() < 0.0 { for t in self.idx.chunks_mut(3) { t.swap(1, 2) } }
        self
    }
    pub fn at(self, p: Vec3) -> Self { self.transform(Mat4::from_translation(p)) }
    pub fn rot(self, q: Quat) -> Self { self.transform(Mat4::from_quat(q)) }
    pub fn rx(self, a: f32) -> Self { self.rot(Quat::from_rotation_x(a)) }
    pub fn ry(self, a: f32) -> Self { self.rot(Quat::from_rotation_y(a)) }
    pub fn rz(self, a: f32) -> Self { self.rot(Quat::from_rotation_z(a)) }
    pub fn scaled(self, s: Vec3) -> Self { self.transform(Mat4::from_scale(s)) }
    /// Union of self and its X mirror image.
    pub fn mirrored_x(self) -> Self { let o = self.clone().scaled(vec3(-1.0, 1.0, 1.0)); self.with(o) }
    /// Set material and tint, and rescale existing metre-based UVs to that material's tile size.
    /// Primitives emit UVs in METRES; call `paint` exactly once per primitive.
    pub fn paint(mut self, m: Mat, c: [u8; 3]) -> Self {
        let k = 1.0 / m.info().tile_m;
        for v in &mut self.verts { v.mat = m as u8; v.col = [c[0], c[1], c[2], v.col[3]]; v.uv = [v.uv[0] * k, v.uv[1] * k]; }
        self
    }
    pub fn emissive(mut self, s: u8) -> Self { for v in &mut self.verts { v.emis = s } self }
    pub fn flag(mut self, f: u8) -> Self { for v in &mut self.verts { v.flags |= f } self }
    pub fn map(mut self, mut f: impl FnMut(&mut Vertex)) -> Self { for v in &mut self.verts { f(v) } self }
    /// Rigidly bind everything to one joint.
    pub fn bind(mut self, joint: u8) -> Self { self.skin = vec![SkinAttr { joints: [joint, 0, 0, 0], weights: [255, 0, 0, 0] }; self.verts.len()]; self }
    /// Box-projected UVs in metres (call before paint).
    pub fn uv_box(mut self) -> Self {
        for v in &mut self.verts { let (p, n) = (v.p(), v.n().abs());
            v.uv = if n.y > n.x && n.y > n.z { [p.x, p.z] } else if n.x > n.z { [p.z, -p.y] } else { [p.x, -p.y] }; }
        self
    }
    /// Multiply tint by vertical gradient and slight noise: cheap painterly variation. lo/hi are multipliers at bottom/top.
    pub fn gradient_y(mut self, lo: f32, hi: f32) -> Self {
        let (a, b) = self.bounds();
        for v in &mut self.verts { let k = lerp(lo, hi, saturate((v.pos[1] - a.y) / (b.y - a.y).max(1e-4))); let c = mul_rgb([v.col[0], v.col[1], v.col[2]], k); v.col[..3].copy_from_slice(&c); }
        self
    }
    /// Push vertices along normals by noise.
    pub fn displace(mut self, amp: f32, freq: f32, seed: u32) -> Self {
        for v in &mut self.verts { let p = v.p(); v.pos = (p + v.n() * fbm3(p * freq, 3, seed) * amp).into(); } self
    }
    /// Merge identical positions and recompute normals; edges sharper than `angle_deg` stay hard.
    pub fn smooth_normals(mut self, angle_deg: f32) -> Self {
        let cosa = angle_deg.to_radians().cos();
        let key = |p: [f32; 3]| p.map(|x| (x * 8192.0).round() as i64);
        let mut groups: HashMap<[i64; 3], Vec<(usize, Vec3)>> = HashMap::new();
        let mut fns = Vec::with_capacity(self.tris());
        for (t, c) in self.idx.chunks(3).enumerate() {
            let [a, b, d] = [0, 1, 2].map(|k| self.verts[c[k] as usize].p()); let n = (b - a).cross(d - a); fns.push(n);
            for k in 0..3 { groups.entry(key(self.verts[c[k] as usize].pos)).or_default().push((t, n)); }
        }
        let has_skin = !self.skin.is_empty();
        let mut out = MeshData::new(); let mut seen: HashMap<(u32, [i8; 4]), u32> = HashMap::new();
        for (t, c) in self.idx.chunks(3).enumerate() { let fnn = fns[t].normalize_or_zero();
            for k in 0..3 { let i = c[k] as usize; let mut n = Vec3::ZERO;
                for (_, g) in &groups[&key(self.verts[i].pos)] { if g.normalize_or_zero().dot(fnn) >= cosa { n += *g } }
                let mut v = self.verts[i]; v.set_n(if n.length_squared() > 0.0 { n } else { fnn });
                let id = *seen.entry((c[k], v.nrm)).or_insert_with(|| { out.verts.push(v); if has_skin { out.skin.push(self.skin[i]) } out.verts.len() as u32 - 1 });
                out.idx.push(id);
            } }
        self = out; self
    }
    /// Bake ray-traced AO into col.a (multiplying). `ground` adds an occluding plane at y=0 for props that stand on terrain.
    pub fn bake_ao(mut self, rays: usize, dist: f32, ground: bool) -> Self {
        let bvh = AoTree::new(&self);
        let mut rng = Rng::new(7); let dirs: Vec<Vec3> = (0..rays).map(|_| rng.on_sphere()).collect();
        self.verts.par_iter_mut().for_each(|v| {
            let n = v.n(); let o = v.p() + n * (dist * 0.01).max(0.003); let mut occ = 0.0;
            for d in &dirs { let d = (*d * 0.98 + n).normalize_or(n);
                let mut h = bvh.hit(o, d, dist); if ground && d.y < -1e-4 { let t = -o.y / d.y; if t > 0.0 && t < dist { h = Some(h.unwrap_or(dist).min(t)) } }
                if let Some(t) = h { occ += 1.0 - (t / dist) * 0.7 } }
            let ao = (1.0 - occ / rays as f32).clamp(0.12, 1.0); v.col[3] = (v.col[3] as f32 * ao) as u8;
        });
        self
    }
    /// Quadric simplification keeping attributes. `ratio` of triangles to keep; `err` relative error cap (0.02 = 2% of extents).
    pub fn simplified(&self, ratio: f32, err: f32) -> MeshData {
        if self.idx.is_empty() { return self.clone() }
        let ad = meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&self.verts), 32, 0).unwrap();
        let target = ((self.tris() as f32 * ratio) as usize).max(4) * 3;
        let mut idx = meshopt::simplify(&self.idx, &ad, target, err, meshopt::SimplifyOptions::None, None);
        if idx.len() > target * 3 / 2 { idx = meshopt::simplify_sloppy(&self.idx, &ad, target, err * 3.0, None); }
        let mut m = self.clone(); m.idx = idx; m.compact()
    }
    pub fn compact(&self) -> MeshData {
        let mut map = vec![u32::MAX; self.verts.len()]; let mut o = MeshData::new();
        for &i in &self.idx { let i = i as usize; if map[i] == u32::MAX { map[i] = o.verts.len() as u32; o.verts.push(self.verts[i]); if !self.skin.is_empty() { o.skin.push(self.skin[i]) } } o.idx.push(map[i]); }
        o
    }
    /// Vertex-cache/fetch optimise. Registry calls this automatically.
    pub fn optimized(mut self) -> MeshData { if self.idx.is_empty() { return self } self.idx = meshopt::optimize_vertex_cache(&self.idx, self.verts.len()); self.compact() }
}

// ---------- primitives (UVs in metres, centred at origin unless noted) ----------

/// Rounded/bevelled box. size = full extents, bevel in metres, segs 1 = chamfer look, 2-3 = round.
pub fn bbox(size: Vec3, bevel: f32, segs: u32) -> MeshData {
    let h = size * 0.5; let b = bevel.min(h.min_element() * 0.999).max(0.0); let mut m = MeshData::new();
    let coords = |hh: f32| -> Vec<f32> { if b <= 0.0 { return vec![-hh, hh] } let mut c = vec![]; for i in 0..=segs { c.push(-hh + b * i as f32 / segs as f32) } for i in 0..=segs { c.push(hh - b + b * i as f32 / segs as f32) } c };
    for f in 0..6 { let ax = f / 2; let s = if f % 2 == 0 { 1.0 } else { -1.0 }; let (u, v) = ((ax + 1) % 3, (ax + 2) % 3);
        let (cu, cv) = (coords(h[u]), coords(h[v])); let base = m.verts.len() as u32;
        for y in &cv { for x in &cu { let mut p = Vec3::ZERO; p[ax] = s * h[ax]; p[u] = *x; p[v] = *y;
            let inner = p.clamp(-h + b, h - b); let d = p - inner; let mut n = Vec3::ZERO; n[ax] = s; if b > 0.0 { n = d.normalize_or(n) }
            let q = if b > 0.0 { inner + n * b } else { p };
            let uv = match ax { 0 => vec2(q.z * -s, -q.y), 1 => vec2(q.x, q.z * s), _ => vec2(q.x * s, -q.y) };
            m.verts.push(Vertex::new(q, n, uv)); } }
        let w = cu.len() as u32; for j in 0..cv.len() as u32 - 1 { for i in 0..w - 1 { let a = base + j * w + i; let q = [a, a + 1, a + w + 1, a + w];
            if s > 0.0 { m.idx.extend([q[0], q[1], q[2], q[0], q[2], q[3]]) } else { m.idx.extend([q[0], q[2], q[1], q[0], q[3], q[2]]) } } } }
    m
}
/// Surface of revolution about Y. profile = (radius, y) listed bottom -> top along the outside. Smooth except where angle > 40 deg.
pub fn lathe(profile: &[Vec2], segs: u32) -> MeshData {
    let mut m = MeshData::new(); let mut len = 0.0;
    for (i, p) in profile.iter().enumerate() { if i > 0 { len += p.distance(profile[i - 1]) }
        for s in 0..=segs { let a = s as f32 / segs as f32 * TAU; m.verts.push(Vertex::new(vec3(a.cos() * p.x, p.y, a.sin() * p.x), Vec3::Y, vec2(a * p.x.max(0.02), -len))); } }
    let w = segs + 1; for j in 0..profile.len() as u32 - 1 { for i in 0..segs { let a = j * w + i;
        if profile[j as usize].x > 1e-6 { m.idx.extend([a, a + w, a + 1]) } if profile[j as usize + 1].x > 1e-6 { m.idx.extend([a + 1, a + w, a + w + 1]) } } }
    m.smooth_normals(40.0)
}
/// Cylinder along Y from y=0 to y=h with bevelled caps.
pub fn cylinder(r0: f32, r1: f32, h: f32, segs: u32, bevel: f32) -> MeshData {
    let b = bevel.min(r0.min(r1) * 0.9).min(h * 0.45);
    if b > 0.0 { lathe(&[vec2(0.0, 0.0), vec2(r0 - b, 0.0), vec2(r0, b), vec2(r1, h - b), vec2(r1 - b, h), vec2(0.0, h)], segs) }
    else { lathe(&[vec2(0.0, 0.0), vec2(r0, 0.0), vec2(r1, h), vec2(0.0, h)], segs) }
}
pub fn sphere(r: f32, segs: u32) -> MeshData { let n = segs / 2; let p: Vec<Vec2> = (0..=n).map(|i| { let a = (i as f32 / n as f32 - 0.5) * std::f32::consts::PI; vec2((a.cos() * r).max(0.0) * if i == 0 || i == n { 0.0 } else { 1.0 }, a.sin() * r) }).collect(); lathe(&p, segs) }
/// Swept tube along a path with per-point radius; closed rounded-ish ends. Good for limbs, branches, cables, pipes.
pub fn tube(path: &[Vec3], radii: &[f32], segs: u32) -> MeshData { loft(path, |i, a| { let r = radii[i.min(radii.len() - 1)]; vec2(a.cos() * r, a.sin() * r) }, segs) }
/// General loft: cross-section(point index, angle) -> offset in the moving frame. Caps both ends.
pub fn loft(path: &[Vec3], sec: impl Fn(usize, f32) -> Vec2, segs: u32) -> MeshData {
    let n = path.len(); let mut m = MeshData::new(); let tan = |i: usize| (path[(i + 1).min(n - 1)] - path[i.saturating_sub(1)]).normalize_or(Vec3::Y);
    let mut x = tan(0).any_orthonormal_vector(); let mut len = 0.0;
    for i in 0..n { let t = tan(i); x = (x - t * x.dot(t)).normalize_or(t.any_orthonormal_vector()); let y = t.cross(x); if i > 0 { len += path[i].distance(path[i - 1]) }
        let rr = sec(i, 0.0).length(); for s in 0..=segs { let a = s as f32 / segs as f32 * TAU; let o = sec(i, a); m.verts.push(Vertex::new(path[i] + x * o.x + y * o.y, Vec3::Y, vec2(a * rr, -len))); } }
    let w = segs + 1; for j in 0..n as u32 - 1 { for i in 0..segs { let a = j * w + i; m.idx.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]); } }
    for (ring, flip) in [(0u32, true), (n as u32 - 1, false)] { let c = m.verts.len() as u32; m.verts.push(Vertex::new(path[ring as usize], Vec3::Y, Vec2::ZERO));
        for i in 0..segs { let a = ring * w + i; if flip { m.idx.extend([c, a + 1, a]) } else { m.idx.extend([c, a, a + 1]) } } }
    m.smooth_normals(50.0)
}
fn area2(p: &[Vec2]) -> f32 { (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum() }
/// Ear-clipping triangulation of a simple CCW polygon.
pub fn triangulate(p: &[Vec2]) -> Vec<u32> {
    let mut id: Vec<u32> = (0..p.len() as u32).collect(); let mut out = vec![]; let mut guard = 0;
    while id.len() > 3 && guard < 10000 { guard += 1; let n = id.len(); let mut cut = false;
        for i in 0..n { let (a, b, c) = (id[(i + n - 1) % n], id[i], id[(i + 1) % n]); let (pa, pb, pc) = (p[a as usize], p[b as usize], p[c as usize]);
            if (pb - pa).perp_dot(pc - pb) <= 1e-9 { continue }
            if id.iter().any(|&k| k != a && k != b && k != c && { let q = p[k as usize]; (pb - pa).perp_dot(q - pa) > 1e-9 && (pc - pb).perp_dot(q - pb) > 1e-9 && (pa - pc).perp_dot(q - pc) > 1e-9 }) { continue }
            out.extend([a, b, c]); id.remove(i); cut = true; break }
        if !cut { let (a, b, c) = (id[0], id[1], id[2]); out.extend([a, b, c]); id.remove(1); } }
    if id.len() == 3 { out.extend([id[0], id[1], id[2]]) } out
}
/// Extrude an XY polygon (any winding) along Z by `depth` (centred), with chamfered edges. The workhorse for gun parts, signs, trims.
pub fn extrude(poly: &[Vec2], depth: f32, bevel: f32) -> MeshData {
    let mut p = poly.to_vec(); if area2(&p) < 0.0 { p.reverse() } let n = p.len(); let b = bevel.min(depth * 0.49); let hz = depth * 0.5;
    let inset: Vec<Vec2> = (0..n).map(|i| { let (a, c, d) = (p[(i + n - 1) % n], p[i], p[(i + 1) % n]); let e0 = (c - a).normalize_or_zero(); let e1 = (d - c).normalize_or_zero(); let (n0, n1) = (e0.perp(), e1.perp()); let m = (n0 + n1).normalize_or(n0); c + m * (b / m.dot(n0).max(0.35)) }).collect();
    let mut m = MeshData::new(); let rings: Vec<(&[Vec2], f32)> = if b > 0.0 { vec![(&inset, hz), (&p, hz - b), (&p, -hz + b), (&inset, -hz)] } else { vec![(&p, hz), (&p, -hz)] };
    let cap = if b > 0.0 { &inset } else { &p }; let tri = triangulate(cap);
    for (s, z) in [(1.0f32, hz), (-1.0, -hz)] { let o = m.verts.len() as u32; for q in cap { m.verts.push(Vertex::new(q.extend(z), Vec3::Z * s, vec2(q.x * s, -q.y))) } for t in tri.chunks(3) { if s > 0.0 { m.idx.extend([o + t[0], o + t[1], o + t[2]]) } else { m.idx.extend([o + t[0], o + t[2], o + t[1]]) } } }
    for w in rings.windows(2) { let mut l = 0.0; for i in 0..n { let j = (i + 1) % n; let o = m.verts.len() as u32; let d = p[i].distance(p[j]);
        for (q, z, u) in [(w[0].0[i], w[0].1, l), (w[0].0[j], w[0].1, l + d), (w[1].0[j], w[1].1, l + d), (w[1].0[i], w[1].1, l)] { m.verts.push(Vertex::new(q.extend(z), Vec3::Y, vec2(u, z))) } l += d; m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]); } }
    m.smooth_normals(35.0)
}
/// One double-sided-by-material card: width x height, base at y=0, facing +Z, uv 0..1 (v=1 at base). Do not `paint` it with tiling mats; use `card_paint`.
pub fn card(w: f32, h: f32) -> MeshData { let mut m = MeshData::new(); for (x, y, u, v) in [(-0.5, 0.0, 0.0, 1.0), (0.5, 0.0, 1.0, 1.0), (0.5, 1.0, 1.0, 0.0), (-0.5, 1.0, 0.0, 0.0)] { m.verts.push(Vertex::new(vec3(x * w, y * h, 0.0), Vec3::Z, vec2(u, v))) } m.idx = vec![0, 1, 2, 0, 2, 3]; m }

/// Mesh the zero set of `f` (negative inside) with surface nets. `attr(pos, normal, vertex)` fills colour/material/uv.
/// Runs in parallel; use cell 0.012-0.02 for characters, larger for rocks. Follow with `.simplified()` for LODs.
pub fn sdf_mesh(min: Vec3, max: Vec3, cell: f32, f: impl Fn(Vec3) -> f32 + Sync, attr: impl Fn(Vec3, Vec3, &mut Vertex) + Sync) -> MeshData {
    let d = ((max - min) / cell).ceil().as_uvec3() + 2; let (nx, ny, nz) = (d.x as usize, d.y as usize, d.z as usize);
    let at = |i: usize, j: usize, k: usize| min + vec3(i as f32, j as f32, k as f32) * cell;
    let g: Vec<f32> = (0..nz).into_par_iter().flat_map_iter(|k| { let f = &f; (0..ny).flat_map(move |j| (0..nx).map(move |i| f(at(i, j, k)))) }).collect();
    let id = |i: usize, j: usize, k: usize| k * nx * ny + j * nx + i;
    let mut vid = vec![u32::MAX; nx * ny * nz]; let mut m = MeshData::new();
    for k in 0..nz - 1 { for j in 0..ny - 1 { for i in 0..nx - 1 {
        let c: [f32; 8] = std::array::from_fn(|q| g[id(i + (q & 1), j + (q >> 1 & 1), k + (q >> 2))]); let neg = c.iter().filter(|x| **x < 0.0).count(); if neg == 0 || neg == 8 { continue }
        let mut s = Vec3::ZERO; let mut n = 0.0; for a in 0..8usize { for bit in [1usize, 2, 4] { let b = a | bit; if b == a { continue } if (c[a] < 0.0) != (c[b] < 0.0) { let t = c[a] / (c[a] - c[b]); let pa = vec3((a & 1) as f32, (a >> 1 & 1) as f32, (a >> 2) as f32); let pb = vec3((b & 1) as f32, (b >> 1 & 1) as f32, (b >> 2) as f32); s += pa.lerp(pb, t); n += 1.0 } } }
        vid[id(i, j, k)] = m.verts.len() as u32; m.verts.push(Vertex::new(at(i, j, k) + s / n * cell, Vec3::Y, Vec2::ZERO)); } } }
    for k in 1..nz - 1 { for j in 1..ny - 1 { for i in 1..nx - 1 { let a = g[id(i, j, k)] < 0.0;
        for ax in 0..3 { let (b, q) = match ax { 0 => (id(i + 1, j, k), [id(i, j - 1, k - 1), id(i, j, k - 1), id(i, j, k), id(i, j - 1, k)]), 1 => (id(i, j + 1, k), [id(i - 1, j, k - 1), id(i - 1, j, k), id(i, j, k), id(i, j, k - 1)]), _ => (id(i, j, k + 1), [id(i - 1, j - 1, k), id(i, j - 1, k), id(i, j, k), id(i - 1, j, k)]) };
            if a == (g[b] < 0.0) { continue } let v = q.map(|x| vid[x]); if v.contains(&u32::MAX) { continue }
            if a { m.idx.extend([v[0], v[1], v[2], v[0], v[2], v[3]]) } else { m.idx.extend([v[0], v[2], v[1], v[0], v[3], v[2]]) } } } } }
    let e = cell * 0.5; m.verts.par_iter_mut().for_each(|v| { let mut p = v.p();
        let grad = |p: Vec3| vec3(f(p + Vec3::X * e) - f(p - Vec3::X * e), f(p + Vec3::Y * e) - f(p - Vec3::Y * e), f(p + Vec3::Z * e) - f(p - Vec3::Z * e)) / (2.0 * e);
        for _ in 0..2 { let gr = grad(p); let step = (f(p) / gr.length_squared().max(0.05)).clamp(-e, e); p -= gr * step; }
        let n = grad(p).normalize_or(Vec3::Y); v.pos = p.into(); v.set_n(n); let a = n.abs(); v.uv = if a.y > a.x && a.y > a.z { [p.x, p.z] } else if a.x > a.z { [p.z, -p.y] } else { [p.x, -p.y] }; attr(p, n, v); });
    m
}

/// Search tree for `bake_ao` only: same triangle test and same answer as `TriBvh::hit`, but split where it saves most work and walked nearest child first.
struct AoTree { nodes: Vec<AoNode>, tris: Vec<[Vec3; 3]> }
#[derive(Clone, Copy)] struct AoNode { lo: Vec3A, hi: Vec3A, a: u32, n: u32 }
struct AoTri { t: [Vec3; 3], lo: Vec3A, hi: Vec3A, c: Vec3A }
impl AoTree {
    fn new(m: &MeshData) -> Self {
        let mut t: Vec<AoTri> = m.idx.chunks_exact(3).map(|c| { let q = [0, 1, 2].map(|k| m.verts[c[k] as usize].p()); let (lo, hi) = (q[0].min(q[1]).min(q[2]), q[0].max(q[1]).max(q[2])); AoTri { t: [q[0], q[1] - q[0], q[2] - q[0]], lo: lo.into(), hi: hi.into(), c: ((lo + hi) * 0.5).into() } }).collect();
        let mut nodes = Vec::with_capacity(t.len()); if !t.is_empty() { Self::build(&mut t, 0, &mut nodes) } AoTree { nodes, tris: t.into_iter().map(|x| x.t).collect() }
    }
    fn build(t: &mut [AoTri], at: usize, nodes: &mut Vec<AoNode>) {
        const B: usize = 12; let e = (Vec3A::splat(f32::MAX), Vec3A::splat(f32::MIN)); let grow = |b: &mut (Vec3A, Vec3A), lo: Vec3A, hi: Vec3A| { b.0 = b.0.min(lo); b.1 = b.1.max(hi) }; let area = |b: &(Vec3A, Vec3A)| { let d = (b.1 - b.0).max(Vec3A::ZERO); d.x * d.y + d.y * d.z + d.z * d.x };
        let (mut bb, mut cb) = (e, e); for x in t.iter() { grow(&mut bb, x.lo, x.hi); grow(&mut cb, x.c, x.c) } let id = nodes.len(); let pad = bb.0.abs().max(bb.1.abs()) * 1e-6 + 1e-5; /* flat boxes: a grazing ray must not be lost to rounding */ nodes.push(AoNode { lo: bb.0 - pad, hi: bb.1 + pad, a: at as u32, n: t.len() as u32 }); if t.len() <= 2 { return }
        let d = cb.1 - cb.0; let (mut best, mut cut) = (area(&bb) * t.len() as f32, None);
        for ax in 0..3 { if d[ax] < 1e-6 { continue } let k = B as f32 * 0.9999 / d[ax]; let mut bins = [(e, 0u32); B]; for x in t.iter() { let b = &mut bins[(((x.c[ax] - cb.0[ax]) * k) as usize).min(B - 1)]; grow(&mut b.0, x.lo, x.hi); b.1 += 1 }
            let mut right = [0.0f32; B]; let (mut r, mut n) = (e, 0); for i in (1..B).rev() { if bins[i].1 > 0 { grow(&mut r, bins[i].0.0, bins[i].0.1); n += bins[i].1 } right[i] = if n > 0 { area(&r) * n as f32 } else { f32::MAX } }
            let (mut l, mut n) = (e, 0); for i in 0..B - 1 { if bins[i].1 > 0 { grow(&mut l, bins[i].0.0, bins[i].0.1); n += bins[i].1 } if n == 0 || right[i + 1] == f32::MAX { continue } let c = area(&l) * n as f32 + right[i + 1]; if c < best { best = c; cut = Some((ax, i, k)) } } }
        let mid = match cut { Some((ax, i, k)) => { let mut m = 0; for j in 0..t.len() { if (((t[j].c[ax] - cb.0[ax]) * k) as usize).min(B - 1) <= i { t.swap(j, m); m += 1 } } m } None if t.len() <= 4 => return, None => t.len() / 2 }; if mid == 0 || mid == t.len() { return }
        let (l, r) = t.split_at_mut(mid); Self::build(l, at, nodes); nodes[id].a = nodes.len() as u32; nodes[id].n = 0; Self::build(r, at + mid, nodes)
    }
    fn hit(&self, o: Vec3, d: Vec3, max: f32) -> Option<f32> {
        if self.nodes.is_empty() { return None } let (oa, inv) = (Vec3A::from(o), Vec3A::from(d.recip())); let (mut best, mut any) = (max, false); let enter = |n: &AoNode| { let (a, b) = ((n.lo - oa) * inv, (n.hi - oa) * inv); (a.min(b).max_element().max(0.0), a.max(b).min_element()) };
        let mut deep = Vec::<(u32, f32)>::new(); let mut stack = [(0u32, 0.0f32); 64]; let mut sp = 0; let r = enter(&self.nodes[0]); if r.0 <= r.1.min(best) { stack[0] = (0, r.0); sp = 1 }
        loop { let (i, near) = if let Some(x) = deep.pop() { x } else if sp > 0 { sp -= 1; stack[sp] } else { break }; if near > best { continue } let n = self.nodes[i as usize];
            if n.n == 0 { let (p, q) = (i + 1, n.a); let (a, b) = (enter(&self.nodes[p as usize]), enter(&self.nodes[q as usize])); let (ha, hb) = (a.0 <= a.1.min(best), b.0 <= b.1.min(best)); let mut push = |x: (u32, f32)| if sp < 64 { stack[sp] = x; sp += 1 } else { deep.push(x) };
                if ha && hb { if a.0 <= b.0 { push((q, b.0)); push((p, a.0)) } else { push((p, a.0)); push((q, b.0)) } } else if ha { push((p, a.0)) } else if hb { push((q, b.0)) } continue }
            for [p, e1, e2] in &self.tris[n.a as usize..(n.a + n.n) as usize] { let (e1, e2) = (*e1, *e2); let h = d.cross(e2); let det = e1.dot(h); if det.abs() < 1e-12 { continue } let s = (o - *p) / det; let u = s.dot(h); if !(0.0..=1.0).contains(&u) { continue } let c = s.cross(e1); let v = d.dot(c); if v < 0.0 || u + v > 1.0 { continue } let t = e2.dot(c); if t > 1e-5 && t < best { best = t; any = true } } }
        any.then_some(best)
    }
}
/// Triangle BVH for bakes and offline ray queries.
pub struct TriBvh { nodes: Vec<(Vec3, Vec3, u32, u32)>, tris: Vec<[Vec3; 3]>, pub tri_ids: Vec<u32> }
impl TriBvh {
    pub fn new(m: &MeshData) -> Self {
        let mut t: Vec<(u32, [Vec3; 3])> = m.idx.chunks(3).enumerate().map(|(i, c)| (i as u32, [0, 1, 2].map(|k| m.verts[c[k] as usize].p()))).collect();
        let mut nodes = vec![]; let n = t.len(); if n > 0 { Self::build(&mut t, 0, n, &mut nodes); }
        TriBvh { nodes, tri_ids: t.iter().map(|x| x.0).collect(), tris: t.into_iter().map(|x| x.1).collect() }
    }
    fn build(t: &mut [(u32, [Vec3; 3])], a: usize, b: usize, nodes: &mut Vec<(Vec3, Vec3, u32, u32)>) -> u32 {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)); for x in &t[a..b] { for p in x.1 { lo = lo.min(p); hi = hi.max(p) } }
        let id = nodes.len(); nodes.push((lo, hi, a as u32, (b - a) as u32)); if b - a > 4 { let e = hi - lo; let ax = if e.x > e.y && e.x > e.z { 0 } else if e.y > e.z { 1 } else { 2 }; let mid = (a + b) / 2;
            t[a..b].select_nth_unstable_by(mid - a, |p, q| (p.1[0][ax] + p.1[1][ax] + p.1[2][ax]).total_cmp(&(q.1[0][ax] + q.1[1][ax] + q.1[2][ax]))); Self::build(t, a, mid, nodes); let r = Self::build(t, mid, b, nodes); nodes[id].2 = r; nodes[id].3 = 0; } id as u32
    }
    pub fn hit(&self, o: Vec3, d: Vec3, max: f32) -> Option<f32> { self.hit_tri(o, d, max).map(|h| h.0) }
    /// (distance, original triangle index)
    pub fn hit_tri(&self, o: Vec3, d: Vec3, max: f32) -> Option<(f32, u32)> {
        if self.nodes.is_empty() { return None } let inv = d.recip(); let (mut best, mut bt) = (max, None); let mut st = [0u32; 64]; let mut sp = 1;
        while sp > 0 { sp -= 1; let i = st[sp] as usize; let (lo, hi, a, n) = self.nodes[i]; let (t0, t1) = ((lo - o) * inv, (hi - o) * inv); if t0.min(t1).max_element().max(0.0) > t0.max(t1).min_element().min(best) { continue }
            if n == 0 { st[sp] = i as u32 + 1; st[sp + 1] = a; sp += 2; continue }
            for k in a..a + n { let [p, q, r] = self.tris[k as usize]; let (e1, e2) = (q - p, r - p); let h = d.cross(e2); let det = e1.dot(h); if det.abs() < 1e-12 { continue } let s = (o - p) / det; let u = s.dot(h); if !(0.0..=1.0).contains(&u) { continue } let c = s.cross(e1); let v = d.dot(c); if v < 0.0 || u + v > 1.0 { continue } let t = e2.dot(c); if t > 1e-5 && t < best { best = t; bt = Some(self.tri_ids[k as usize]) } } }
        bt.map(|b| (best, b))
    }
}
/// Paint a card mesh (uv already 0..1): sets material + colour + wind without rescaling UVs.
impl MeshData { pub fn card_paint(mut self, m: Mat, c: [u8; 3], wind: u8) -> Self { for v in &mut self.verts { v.mat = m as u8; v.col = [c[0], c[1], c[2], v.col[3]]; v.wind = wind } self } }
#[cfg(test)]
mod ao_tree_tests { use super::*;
    /// The bake's tree must answer exactly like `TriBvh`, grazing rays along flat boxes included.
    #[test] fn ao_tree_equals_tri_bvh() { let mut m = MeshData::new(); let mut r = Rng::new(3); let mut f = |a: f32, b: f32| r.range(a, b);
        for i in 0..400 { let o = m.verts.len() as u32; let c = vec3(f(-3.0, 3.0), if i % 4 == 0 { 0.5 } else { f(-1.0, 2.0) }, f(-3.0, 3.0)); let big = if i % 40 == 0 { 4.0 } else { 0.3 }; for _ in 0..3 { let q = c + vec3(f(-big, big), if i % 4 == 0 { 0.0 } else { f(-big, big) }, f(-big, big)); m.verts.push(Vertex::new(q, Vec3::Y, Vec2::ZERO)) } m.idx.extend([o, o + 1, o + 2]) }
        let (a, b) = (TriBvh::new(&m), AoTree::new(&m)); let mut hits = 0; for _ in 0..20000 { let o = vec3(f(-3.0, 3.0), f(-1.0, 2.0), f(-3.0, 3.0)); let d = vec3(f(-1.0, 1.0), f(-1.0, 1.0), f(-1.0, 1.0)).normalize_or(Vec3::Y); let (x, y) = (a.hit(o, d, 2.0), b.hit(o, d, 2.0)); hits += x.is_some() as u32; /* faces in one plane: either may answer, the seventh digit differs */ assert!(x.is_some() == y.is_some() && (x.unwrap_or(0.0) - y.unwrap_or(0.0)).abs() < 2e-6, "{x:?} {y:?} {o} {d}") } assert!(hits > 1000);
        assert!(AoTree::new(&MeshData::new()).hit(Vec3::ZERO, Vec3::Y, 1.0).is_none()) }
    /// Every triangle, no tree at all.
    fn all(m: &MeshData, o: Vec3, d: Vec3, max: f32) -> Option<f32> { let (mut best, mut any) = (max, false); for c in m.idx.chunks_exact(3) { let q = [0, 1, 2].map(|k| m.verts[c[k] as usize].p()); let (p, e1, e2) = (q[0], q[1] - q[0], q[2] - q[0]);
        let h = d.cross(e2); let det = e1.dot(h); if det.abs() < 1e-12 { continue } let s = (o - p) / det; let u = s.dot(h); if !(0.0..=1.0).contains(&u) { continue } let c = s.cross(e1); let v = d.dot(c); if v < 0.0 || u + v > 1.0 { continue } let t = e2.dot(c); if t > 1e-5 && t < best { best = t; any = true } } any.then_some(best) }
    fn soup(seed: u64, n: usize) -> MeshData { let mut m = MeshData::new(); let mut r = Rng::new(seed); for i in 0..n { let o = m.verts.len() as u32; let c = vec3(r.range(-1.5, 1.5), r.range(-1.0, 1.0), r.range(-1.5, 1.5)); let flat = i % 3; for _ in 0..3 { let mut q = c + vec3(r.range(-0.4, 0.4), r.range(-0.4, 0.4), r.range(-0.4, 0.4)); if flat < 2 { q[flat] = c[flat] } m.verts.push(Vertex::new(q, Vec3::Y, Vec2::ZERO)) } m.idx.extend([o, o + 1, o + 2]) } m }
    #[test] fn ao_tree_equals_every_triangle() { let mut hits = 0; for seed in 0..4 { let m = soup(seed, 300); let t = AoTree::new(&m); let mut r = Rng::new(seed + 90); for _ in 0..500 { let o = vec3(r.range(-1.5, 1.5), r.range(-1.0, 1.0), r.range(-1.5, 1.5)); let d = r.on_sphere(); let (x, y) = (t.hit(o, d, 2.0), all(&m, o, d, 2.0)); hits += y.is_some() as u32; assert_eq!(x, y, "{o} {d}") } } assert!(hits > 400, "{hits}") }
    /// The one vertex in which the bakes differed (a vehicle, 23 December): the ray grazes the edge of a triangle that lies in one plane. `TriBvh` lost it there, so that vertex got 7 of 255 too bright; the test against every triangle finds it.
    #[test] fn ao_tree_keeps_the_grazing_hit() { let mut m = soup(5, 200); let p = vec3(-0.102000006, 0.16793565, -1.6300004); let n = m.verts.len() as u32; for q in [p, p + vec3(0.0, 0.025999993, 0.0), p + vec3(0.20400001, 0.025999993, 0.0)] { m.verts.push(Vertex::new(q, Vec3::Z, Vec2::ZERO)) }
        let mut one = MeshData::new(); one.verts = m.verts[n as usize..].to_vec(); one.idx = vec![0, 1, 2]; m.idx.extend([n, n + 1, n + 2]); let (o, d) = (vec3(0.25712726, 0.39024964, -0.6748358), vec3(-0.19253562, -0.19755411, -0.96119833));
        assert!(all(&one, o, d, 1.17).is_some_and(|t| (t - 0.9937226).abs() < 1e-5)); assert_eq!(AoTree::new(&one).hit(o, d, 1.17), all(&one, o, d, 1.17)); assert_eq!(AoTree::new(&m).hit(o, d, 1.17), all(&m, o, d, 1.17)) }
}
