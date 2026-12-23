use crate::mesh::*;
use glam::*;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub struct MeshId(pub u32);

/// Collision primitive in mesh-local space. Doorways/windows must be real gaps between boxes.
#[derive(Clone, Copy, Debug)]
pub enum Shape {
    Box { c: Vec3, h: Vec3, rot: Quat },
    /// Vertical cylinder, base centre + radius + height.
    Cyl { c: Vec3, r: f32, h: f32 },
    Sphere { c: Vec3, r: f32 },
}
impl Shape {
    pub fn boxy(c: Vec3, size: Vec3) -> Shape { Shape::Box { c, h: size * 0.5, rot: Quat::IDENTITY } }
}
#[derive(Clone, Default, Debug)]
pub struct MeshAsset {
    pub name: String,
    /// lods[0] is full detail. Used while camera distance < lod_dist[i]; past the last distance the mesh is culled.
    pub lods: Vec<MeshData>,
    pub lod_dist: Vec<f32>,
    pub shapes: Vec<Shape>,
    pub min: Vec3,
    pub max: Vec3,
}
#[derive(Default)]
pub struct MeshRegistry { pub meshes: Vec<MeshAsset>, names: HashMap<String, MeshId> }
impl MeshRegistry {
    pub fn new() -> Self { Self::default() }
    /// Register with explicit LODs: (mesh, max distance).
    pub fn add_lods(&mut self, name: &str, lods: Vec<(MeshData, f32)>, shapes: Vec<Shape>) -> MeshId {
        let (min, max) = lods[0].0.bounds(); let id = MeshId(self.meshes.len() as u32);
        assert!(self.names.insert(name.into(), id).is_none(), "duplicate mesh {name}");
        let (l, d): (Vec<_>, Vec<_>) = lods.into_iter().map(|(m, d)| (m.optimized(), d)).unzip();
        self.meshes.push(MeshAsset { name: name.into(), lods: l, lod_dist: d, shapes, min, max }); id
    }
    /// Register with automatic LODs (simplification) scaled to object size.
    pub fn add(&mut self, name: &str, m: MeshData, shapes: Vec<Shape>) -> MeshId {
        let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let t = m.tris();
        let mut l = vec![(m.clone(), (r * 14.0).max(12.0))];
        if t > 300 { l.push((m.simplified(0.4, 0.02), (r * 40.0).max(35.0))); l.push((m.simplified(0.12, 0.06), (r * 160.0).clamp(60.0, 1600.0))); } else { l[0].1 = (r * 160.0).clamp(60.0, 1600.0) }
        self.add_lods(name, l, shapes)
    }
    pub fn id(&self, name: &str) -> MeshId { self.get(name).unwrap_or_else(|| panic!("unknown mesh {name}")) }
    pub fn get(&self, name: &str) -> Option<MeshId> { self.names.get(name).copied() }
    pub fn asset(&self, id: MeshId) -> &MeshAsset { &self.meshes[id.0 as usize] }
    pub fn names_with<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = (&'a str, MeshId)> + 'a { self.meshes.iter().enumerate().filter(move |(_, m)| m.name.starts_with(prefix)).map(|(i, m)| (m.name.as_str(), MeshId(i as u32))) }
    pub fn merge(&mut self, o: MeshRegistry) { for m in o.meshes { let id = MeshId(self.meshes.len() as u32); assert!(self.names.insert(m.name.clone(), id).is_none(), "duplicate mesh {}", m.name); self.meshes.push(m) } }

    /// Put a hero mesh in place of the ordinary one with the same name; its id stays. False (and no change) if the name is unknown.
    /// Empty `shapes` or `lod_dist` keep the old ones.
    pub fn replace(&mut self, mut m: MeshAsset) -> bool {
        let Some(id) = self.get(&m.name) else { return false }; let o = &mut self.meshes[id.0 as usize];
        if m.shapes.is_empty() { m.shapes = std::mem::take(&mut o.shapes) } if m.lod_dist.is_empty() { m.lod_dist = std::mem::take(&mut o.lod_dist) } *o = m; true
    }

    pub fn save(&self, path: &std::path::Path) -> std::io::Result<()> { std::fs::write(path, self.to_bytes()) }
    pub fn load(path: &std::path::Path) -> Option<Self> { Self::from_bytes(&std::fs::read(path).ok()?) }
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut o: Vec<u8> = vec![]; let u = |o: &mut Vec<u8>, x: usize| o.extend((x as u32).to_le_bytes()); let f = |o: &mut Vec<u8>, x: &[f32]| for v in x { o.extend(v.to_le_bytes()) };
        u(&mut o, self.meshes.len());
        for m in &self.meshes { u(&mut o, m.name.len()); o.extend(m.name.as_bytes()); f(&mut o, &m.min.to_array()); f(&mut o, &m.max.to_array()); u(&mut o, m.shapes.len());
            for s in &m.shapes { match s { Shape::Box { c, h, rot } => { u(&mut o, 0); f(&mut o, &c.to_array()); f(&mut o, &h.to_array()); f(&mut o, &rot.to_array()) } Shape::Cyl { c, r, h } => { u(&mut o, 1); f(&mut o, &c.to_array()); f(&mut o, &[*r, *h, 0., 0., 0., 0., 0.]) } Shape::Sphere { c, r } => { u(&mut o, 2); f(&mut o, &c.to_array()); f(&mut o, &[*r, 0., 0., 0., 0., 0., 0.]) } } }
            u(&mut o, m.lods.len()); for (l, d) in m.lods.iter().zip(&m.lod_dist) { f(&mut o, &[*d]); u(&mut o, l.verts.len()); u(&mut o, l.idx.len()); u(&mut o, l.skin.len()); o.extend_from_slice(bytemuck::cast_slice(&l.verts)); o.extend_from_slice(bytemuck::cast_slice(&l.idx)); o.extend_from_slice(bytemuck::cast_slice(&l.skin)); } }
        o
    }
    pub fn from_bytes(d: &[u8]) -> Option<Self> {
        let mut p = 0usize; let mut r = MeshRegistry::new();
        fn take<'a>(d: &'a [u8], p: &mut usize, n: usize) -> Option<&'a [u8]> { let s = d.get(*p..*p + n)?; *p += n; Some(s) }
        fn u(d: &[u8], p: &mut usize) -> Option<usize> { Some(u32::from_le_bytes(take(d, p, 4)?.try_into().ok()?) as usize) }
        fn f<const N: usize>(d: &[u8], p: &mut usize) -> Option<[f32; N]> { let s = take(d, p, 4 * N)?; Some(std::array::from_fn(|i| f32::from_le_bytes(s[i * 4..i * 4 + 4].try_into().unwrap()))) }
        for _ in 0..u(d, &mut p)? { let n = u(d, &mut p)?; let name = String::from_utf8(take(d, &mut p, n)?.to_vec()).ok()?; let (min, max) = (f::<3>(d, &mut p)?.into(), f::<3>(d, &mut p)?.into()); let mut shapes = vec![];
            for _ in 0..u(d, &mut p)? { let k = u(d, &mut p)?; let c: Vec3 = f::<3>(d, &mut p)?.into(); let q = f::<7>(d, &mut p)?; shapes.push(match k { 0 => Shape::Box { c, h: vec3(q[0], q[1], q[2]), rot: Quat::from_xyzw(q[3], q[4], q[5], q[6]) }, 1 => Shape::Cyl { c, r: q[0], h: q[1] }, _ => Shape::Sphere { c, r: q[0] } }) }
            let (mut lods, mut lod_dist) = (vec![], vec![]);
            for _ in 0..u(d, &mut p)? { lod_dist.push(f::<1>(d, &mut p)?[0]); let (a, b, c) = (u(d, &mut p)?, u(d, &mut p)?, u(d, &mut p)?); lods.push(MeshData { verts: pc(take(d, &mut p, a * 32)?), idx: pc(take(d, &mut p, b * 4)?), skin: pc(take(d, &mut p, c * 8)?) }) }
            r.names.insert(name.clone(), MeshId(r.meshes.len() as u32)); r.meshes.push(MeshAsset { name, lods, lod_dist, shapes, min, max }); }
        Some(r)
    }
}

/// Plain RGBA8 image.
#[derive(Clone, Default)]
pub struct Image { pub w: u32, pub h: u32, pub px: Vec<[u8; 4]> }
impl Image {
    pub fn new(w: u32, h: u32) -> Self { Image { w, h, px: vec![[0; 4]; (w * h) as usize] } }
    pub fn save_png(&self, path: impl AsRef<std::path::Path>) -> std::io::Result<()> {
        if let Some(d) = path.as_ref().parent() { std::fs::create_dir_all(d)?; }
        let mut e = png::Encoder::new(std::io::BufWriter::new(std::fs::File::create(path)?), self.w, self.h); e.set_color(png::ColorType::Rgba); e.set_depth(png::BitDepth::Eight);
        e.write_header()?.write_image_data(bytemuck::cast_slice(&self.px))?; Ok(())
    }
    pub fn blit(&mut self, o: &Image, x: u32, y: u32) { for j in 0..o.h.min(self.h.saturating_sub(y)) { for i in 0..o.w.min(self.w.saturating_sub(x)) { self.px[((y + j) * self.w + x + i) as usize] = o.px[(j * o.w + i) as usize] } } }
}
fn pc<T: bytemuck::Pod>(b: &[u8]) -> Vec<T> { let mut v = vec![T::zeroed(); b.len() / std::mem::size_of::<T>()]; bytemuck::cast_slice_mut(&mut v).copy_from_slice(b); v }
