//! Meshes with their own baked textures. Written by pal_bake, drawn by pal_render (`Renderer::set_hero`), cached by pal_app. Owner: Hero pipeline.
//! Tangent frame: `Vertex.nrm[3]` stores the tangent as an angle about the normal ([`tangent`]). B = N x T (always right-handed).
//! mesh.metal mirrors [`tangent`]; interpolated N and T are NOT renormalised per pixel. The baker does the same, so errors cancel.
use crate::asset::*;
use glam::*;
use std::f32::consts::PI;
use std::path::Path;

/// All textures are square with a full mip chain, largest mip first, blocks tightly packed; albedo is an array (every mip of way 0, then way 1...).
/// Uv is a unique 0..1 unwrap. `Vertex.mat` still picks flags and shading class, but tiling textures are not sampled.
#[derive(Clone, Default, Debug)]
pub struct HeroSet {
    /// mesh name in the registry
    pub name: String, pub size: u32, pub mips: u32,
    /// colourways = albedo layers. `Instance.fx.y = -n` selects layer n
    pub ways: u32,
    /// LODs 0..lods use this set; later ones keep the shared materials
    pub lods: u32,
    /// repeats of the tiling detail normal (cloth, leather) across the atlas, 0 = none
    pub detail: f32,
    /// other meshes in the registry with UVs in the same atlas (a hero without cape, a gun's bolt and magazine); they draw with this set too
    pub also: Vec<String>,
    /// BC7 sRGB, a = thickness (0 thin .. 1 thick)
    pub albedo: Vec<u8>,
    /// BC5 unorm, tangent-space xy
    pub normal: Vec<u8>,
    /// BC7 linear: ambient occlusion, roughness, metalness, spare (255)
    pub orm: Vec<u8>,
}
impl HeroSet {
    /// Bytes of one layer with all mips (16-byte blocks).
    pub fn layer_bytes(&self) -> usize { (0..self.mips.min(16)).map(|m| { let b = (self.size >> m).max(1).div_ceil(4) as usize; b * b * 16 }).sum() }
    /// The same set without its `n` largest mips: a quarter of the memory per step. For items nobody holds close to the camera.
    pub fn coarser(&self, n: u32) -> HeroSet {
        let n = n.min(self.mips.saturating_sub(1)); let cut: usize = (0..n).map(|m| { let b = (self.size >> m).max(1).div_ceil(4) as usize; b * b * 16 }).sum(); let l = self.layer_bytes(); if n == 0 || !self.valid() { return self.clone() }
        let f = |v: &[u8]| -> Vec<u8> { v.chunks_exact(l).flat_map(|c| c[cut..].iter().copied()).collect() };
        HeroSet { name: self.name.clone(), size: self.size >> n, mips: self.mips - n, ways: self.ways, lods: self.lods, detail: self.detail, also: self.also.clone(), albedo: f(&self.albedo), normal: f(&self.normal), orm: f(&self.orm) }
    }
    pub fn valid(&self) -> bool { let l = self.layer_bytes(); self.ways > 0 && self.mips > 0 && self.albedo.len() == l * self.ways as usize && self.normal.len() == l && self.orm.len() == l }
}
/// Meshes plus their texture sets, one file per hero asset.
#[derive(Default)]
pub struct HeroPack { pub reg: MeshRegistry, pub sets: Vec<HeroSet> }

/// Orthonormal basis of a unit normal (Duff et al. 2017), mirrored in mesh.metal.
pub fn basis(n: Vec3) -> (Vec3, Vec3) {
    let s = if n.z >= 0.0 { 1.0 } else { -1.0 }; let a = -1.0 / (s + n.z); let b = n.x * n.y * a;
    (vec3(1.0 + s * n.x * n.x * a, s * b, -s * n.x), vec3(b, s + n.y * n.y * a, -n.y))
}
/// Tangent stored in `Vertex.nrm[3]`: an angle about the normal, `w` = nrm[3] / 127. Bitangent = cross(n, t).
pub fn tangent(n: Vec3, w: f32) -> Vec3 { let (a, b) = basis(n); let (s, c) = (w * PI).sin_cos(); a * c + b * s }
/// (unit normal, unit tangent) exactly as the vertex shader decodes them.
pub fn decode(nrm: [i8; 4]) -> (Vec3, Vec3) { let f = |i: usize| (nrm[i] as f32 / 127.0).max(-1.0); let n = vec3(f(0), f(1), f(2)).normalize_or(Vec3::Y); (n, tangent(n, f(3))) }
/// Set the fourth component so that [`decode`] returns the direction closest to `t`.
pub fn set_tangent(nrm: &mut [i8; 4], t: Vec3) { nrm[3] = 0; let (a, b) = basis(decode(*nrm).0); nrm[3] = (t.dot(b).atan2(t.dot(a)) / PI * 127.0).round().clamp(-127.0, 127.0) as i8 }

const MAGIC: usize = 0x3352_4850;
impl HeroPack {
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let mut o = vec![]; let u = |o: &mut Vec<u8>, x: usize| o.extend((x as u32).to_le_bytes()); let mesh = self.reg.to_bytes();
        u(&mut o, MAGIC); u(&mut o, mesh.len()); o.extend(mesh); u(&mut o, self.sets.len());
        for s in &self.sets { u(&mut o, s.name.len()); o.extend(s.name.as_bytes()); for x in [s.size, s.mips, s.ways, s.lods, s.detail.to_bits()] { u(&mut o, x as usize) } u(&mut o, s.also.len()); for a in &s.also { u(&mut o, a.len()); o.extend(a.as_bytes()) } for b in [&s.albedo, &s.normal, &s.orm] { u(&mut o, b.len()); o.extend_from_slice(b) } }
        u(&mut o, MAGIC); std::fs::write(path, o)
    }
    /// None on any mismatch, truncation or damage.
    pub fn load(path: &Path) -> Option<HeroPack> { Self::from_bytes(&std::fs::read(path).ok()?) }
    pub fn from_bytes(d: &[u8]) -> Option<HeroPack> {
        fn take<'a>(d: &'a [u8], p: &mut usize, n: usize) -> Option<&'a [u8]> { let s = d.get(*p..p.checked_add(n)?)?; *p += n; Some(s) }
        fn u(d: &[u8], p: &mut usize) -> Option<usize> { Some(u32::from_le_bytes(take(d, p, 4)?.try_into().ok()?) as usize) }
        let mut p = 0; if u(d, &mut p)? != MAGIC || d.len() < 8 || d[d.len() - 4..] != (MAGIC as u32).to_le_bytes() { return None }
        let n = u(d, &mut p)?; let reg = MeshRegistry::from_bytes(take(d, &mut p, n)?)?; let mut sets = vec![];
        for _ in 0..u(d, &mut p)? {
            let n = u(d, &mut p)?; let name = String::from_utf8(take(d, &mut p, n)?.to_vec()).ok()?; let mut v = [0u32; 5]; for x in &mut v { *x = u(d, &mut p)? as u32 } let mut also = vec![]; for _ in 0..u(d, &mut p)? { let n = u(d, &mut p)?; also.push(String::from_utf8(take(d, &mut p, n)?.to_vec()).ok()?) }
            let mut b = || -> Option<Vec<u8>> { let n = u(d, &mut p)?; Some(take(d, &mut p, n)?.to_vec()) }; let (albedo, normal, orm) = (b()?, b()?, b()?);
            let s = HeroSet { name, size: v[0], mips: v[1], ways: v[2], lods: v[3], detail: f32::from_bits(v[4]), also, albedo, normal, orm }; if !s.valid() { return None } sets.push(s)
        }
        (u(d, &mut p)? == MAGIC && p == d.len()).then_some(HeroPack { reg, sets })
    }
}
#[cfg(test)]
mod tests { use super::*;
    #[test] fn tangent_angle_round_trip() { let mut r = crate::math::Rng::new(5); for _ in 0..5000 { let n = r.on_sphere(); let t = n.cross(r.on_sphere()).normalize(); let mut q = [(n.x * 127.0).round() as i8, (n.y * 127.0).round() as i8, (n.z * 127.0).round() as i8, 0]; set_tangent(&mut q, t); let (n2, t2) = decode(q); assert!(n2.dot(t2).abs() < 1e-4 && (t2.length() - 1.0).abs() < 1e-4); assert!(t2.dot(t) > 0.999, "{t} {t2}"); } }
    #[test] fn coarser_drops_the_largest_mips() {
        let mut s = HeroSet { name: "a".into(), size: 16, mips: 5, ways: 2, lods: 1, ..Default::default() }; let l = s.layer_bytes(); let lay = |k: u8| -> Vec<u8> { let mut v = vec![k; 256]; v.resize(l, k + 100); v }; s.albedo = [lay(1), lay(2)].concat(); s.normal = lay(3); s.orm = lay(4);
        let c = s.coarser(1); assert!(c.valid()); assert_eq!((c.size, c.mips, c.ways), (8, 4, 2)); let h = c.layer_bytes(); assert!(c.albedo[..h].iter().all(|x| *x == 101) && c.albedo[h..].iter().all(|x| *x == 102)); assert!(s.coarser(9).valid()); assert_eq!(s.coarser(0).albedo, s.albedo);
    }
    #[test] fn pack_round_trip_and_damage() {
        let mut p = HeroPack::default(); p.reg.add("a", crate::mesh::bbox(Vec3::ONE, 0.1, 1), vec![]); let mut s = HeroSet { name: "a".into(), size: 16, mips: 5, ways: 2, lods: 1, also: vec!["b".into()], ..Default::default() }; let l = s.layer_bytes(); s.albedo = vec![1; l * 2]; s.normal = vec![2; l]; s.orm = vec![3; l]; p.sets.push(s);
        let f = std::env::temp_dir().join(format!("pal_hero_{}.bin", std::process::id())); p.save(&f).unwrap(); let q = HeroPack::load(&f).unwrap(); assert_eq!(q.sets[0].albedo.len(), l * 2); assert_eq!(q.sets[0].also, ["b"]); assert!(q.reg.get("a").is_some());
        let d = std::fs::read(&f).unwrap(); let _ = std::fs::remove_file(&f); for n in (0..d.len()).step_by(37) { assert!(HeroPack::from_bytes(&d[..n]).is_none()) }
        let mut r = MeshRegistry::new(); let id = r.add("a", crate::mesh::bbox(Vec3::ONE, 0.0, 1), vec![]); for m in q.reg.meshes { assert!(r.replace(m)) } assert_eq!(r.id("a"), id); assert!(!r.replace(MeshAsset { name: "zz".into(), ..Default::default() }));
    } }
