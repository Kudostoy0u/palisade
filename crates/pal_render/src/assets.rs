//! GPU-side meshes, materials, procedural noise and the uploaded world (static objects, terrain, water).
use crate::gpu::*;
use bytemuck::{Pod, Zeroable};
use pal_core::{hidden::{Face, Hills, Walls}, material::*, math::*, *};
use rayon::prelude::*;

/// Index ranges by shading class: opaque, cutout, glass.
#[derive(Clone, Copy, Default, Debug)]
pub struct LodGpu { pub base_v: u32, pub first: [u32; 3], pub count: [u32; 3], pub skinned: bool }
#[derive(Clone, Copy, Default, Debug)]
pub struct MeshGpu {
    /// a tree one can see through (larch): its needles stay round somebody who stands in it, only those between lens and player go
    pub airy: bool, pub center: Vec3, /// half the size of the box around the mesh, metres
    pub half: Vec3, pub radius: f32, pub y: [f32; 2], pub lod0: u32, pub lods: u32, pub dist: [f32; 5], pub tint_all: bool, /// wear is modelled (build pieces): the drawn cracks only support it
    pub worn: bool, /// battered walls and crops: their shadow is drawn from a simpler level in the second range
    pub battered: bool, /// name ends in `_ns`: casts no shadow (things inside a window opening)
    pub no_shadow: bool, /// `dist` for things that stand in the world, at the chosen detail; plants never change with it
    pub near: [f32; 5], pub plant: bool, /// has a collider and no leaf cards (a tub with a shrub): nobody stands inside it, and its leaves fade like its core
    pub potted: bool }
/// CPU-side lookup shared with the culling threads.
pub struct MeshTab { pub table: Vec<MeshGpu>, pub lods: Vec<LodGpu>, /// factor on the reach of a chunk
    pub far: f32 }
impl MeshTab {
    /// Detail of the standing world: where shapes get simpler, and where things under half a metre end. What people, vehicles, loot and player builds look like
    /// at a distance never depends on it, and neither does where a house, a rock or a plant ends: nobody gains sight of an opponent.
    pub fn set_detail(&mut self, k: f32) {
        let k = if k.is_finite() { k.clamp(0.25, 4.0) } else { 1.0 }; self.far = k.max(1.0);
        for m in &mut self.table { m.near = m.dist; if m.plant || k == 1.0 { continue } let n = (m.lods as usize).clamp(1, 5); let end = if m.radius < 0.5 { m.dist[n - 1] * k } else { m.dist[n - 1] }; for d in &mut m.near[..n - 1] { *d = (*d * k).min(end) } m.near[n - 1] = end }
    }
}
pub struct Meshes { /// per mesh: how far wind may move it, metres
    pub sway: Vec<f32>, pub tab: MeshTab, pub vb: Buf, pub skin_vb: Buf, pub skin: Buf, pub ib: Buf }

#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct MatU { tile: f32, metal: f32, spec: f32, brk: f32, flags: u32, slot: u32, look: f32, p: u32 }

impl Meshes {
    pub fn new(g: &Gpu, reg: &MeshRegistry) -> Result<Meshes, String> {
        let (mut table, mut lods) = (Vec::with_capacity(reg.meshes.len()), vec![]); let (mut nv, mut ns, mut ni) = (0usize, 0usize, 0usize);
        for m in &reg.meshes {
            let mut e = MeshGpu { center: (m.min + m.max) * 0.5, half: (m.max - m.min) * 0.5, radius: ((m.max - m.min) * 0.5).length().max(0.02), y: [m.min.y, m.max.y], lod0: lods.len() as u32, lods: m.lods.len().min(5) as u32, dist: [0.0; 5], tint_all: false, worn: m.name.starts_with("build/"), airy: m.name.contains("/larch_"), battered: m.name.starts_with("nature/crop_") || m.name.starts_with("build/") && (m.name.contains("/worn1") || m.name.contains("/worn2")), no_shadow: m.name.ends_with("_ns"), near: [0.0; 5], plant: m.name.starts_with("nature/"), potted: !m.shapes.is_empty() && !m.lods.iter().any(|l| l.verts.iter().any(|v| MATS.get(v.mat as usize).is_some_and(|i| i.flags & M_CUTOUT != 0))) };
            for (i, l) in m.lods.iter().take(5).enumerate() { e.dist[i] = m.lod_dist.get(i).copied().unwrap_or(1e9); let sk = !l.skin.is_empty();
                lods.push(LodGpu { base_v: if sk { ns } else { nv } as u32, first: [ni as u32; 3], count: [0; 3], skinned: sk }); if sk { ns += l.verts.len() } else { nv += l.verts.len() } ni += l.idx.len(); }
            e.tint_all = m.lods.first().map_or(true, |l| l.verts.iter().all(|v| v.flags & 3 == 0)); e.near = e.dist; table.push(e);
        }
        let (vb, skin_vb, skin, ib) = (g.buf(nv * 32, "verts")?, g.buf(ns * 32, "skinned verts")?, g.buf(ns * 8, "skin")?, g.buf(ni * 4, "indices")?);
        let class = |m: u8| { let f = MATS.get(m as usize).map_or(0, |m| m.flags); if f & M_GLASS != 0 { 2 } else if f & M_CUTOUT != 0 { 1 } else { 0 } };
        for (m, e) in reg.meshes.iter().zip(&table) { for (i, l) in m.lods.iter().take(5).enumerate() {
            let r = &mut lods[e.lod0 as usize + i]; let first = r.first[0]; let mut p: [Vec<u32>; 3] = Default::default();
            for t in l.idx.chunks_exact(3) { if t.iter().all(|&i| (i as usize) < l.verts.len()) { p[class(l.verts[t[0] as usize].mat)].extend_from_slice(t) } }
            let mut o = first; for k in 0..3 { r.first[k] = o; r.count[k] = p[k].len() as u32; write_buf(&ib, o as usize * 4, &p[k]); o += p[k].len() as u32; }
            if r.skinned { write_buf(&skin_vb, r.base_v as usize * 32, &l.verts); write_buf(&skin, r.base_v as usize * 8, &l.skin[..l.skin.len().min(l.verts.len())]) } else { write_buf(&vb, r.base_v as usize * 32, &l.verts) }
        } }
        // wind_off in common.metal moves a vertex of weight w by at most 0.38 w^2 + 0.08 w
        let sway = reg.meshes.iter().map(|m| { let w = m.lods.iter().flat_map(|l| &l.verts).map(|v| v.wind).max().unwrap_or(0) as f32 / 255.0; 0.4 * w * w + 0.1 * w }).collect();
        Ok(Meshes { sway, tab: MeshTab { table, lods, far: 1.0 }, vb, skin_vb, skin, ib })
    }
}
/// The materials, and behind them the colourways of the outfits (see pal_core::colourway), one row in the size of a material.
/// `slot` as in pal_textures::MaterialSet: layer, bit 7 = in the 2K array. Empty = every material is its own layer of one array.
pub fn mat_table(slot: &[u8]) -> Vec<MatU> {
    MATS.iter().enumerate().map(|(i, m)| { use Mat::*; let spec = match m.mat { Fabric | Knit | Carpet | Hay => 0.35, Leaves | Needles | Fern | Flower => 1.0, Bark | WoodRough | Dirt => 0.5, Skin => 0.8, _ => 1.0 }; MatU { tile: m.tile_m, metal: m.metallic, spec, brk: matches!(m.mat, Rock | Dirt | Asphalt | Concrete) as u32 as f32, flags: m.flags, slot: slot.get(i).map_or(i as u32, |s| *s as u32), look: match m.name { "Knit" => 0.60, "Fabric" => 0.40, "Leather" => 0.12, "Hair" => 0.80, "Eye" => 1.0, _ => 0.0 }, p: pal_core::colourway::class(m.mat) | (MATS.len() as u32) << 8 } }).chain(pal_core::colourway::table().into_iter().map(bytemuck::cast)).collect()
}
/// The same texture set without its largest level: a quarter of the memory. Data is laid out layer by layer, each with its levels, in blocks of 4 x 4.
fn without_top(data: &[u8], size: u32, mips: u32, layers: u32) -> Option<Vec<u8>> {
    if mips < 3 || size < 64 { return None } let level = |m: u32| { let b = (size >> m).max(1).div_ceil(4) as usize; b * b * 16 }; let (top, all) = (level(0), (0..mips).map(level).sum::<usize>()); if data.len() != all * layers.max(1) as usize { return None }
    Some(data.chunks_exact(all).flat_map(|l| l[top..].iter().copied()).collect())
}
pub fn half_materials(m: &MaterialTextures) -> Option<MaterialTextures> { let f = |d: &[u8]| without_top(d, m.size, m.mips, m.layers); Some(MaterialTextures { size: m.size / 2, mips: m.mips - 1, layers: m.layers, albedo: f(&m.albedo)?, nrm: f(&m.nrm)? }) }
pub fn half_hero(s: &pal_core::hero::HeroSet) -> Option<pal_core::hero::HeroSet> { (s.mips >= 3 && s.size >= 64 && s.valid()).then(|| s.coarser(1)) }
pub fn material_textures(g: &Gpu, m: &MaterialTextures) -> Result<(Tex, Tex), String> {
    let up = |data: &[u8], fmt, label: &str| -> Result<Tex, String> { let d = TexDesc::new(m.size, m.size, fmt).layers(m.layers.max(1)).mips(m.mips.max(1)); let t = g.tex(d, label)?; g.upload(&t, d, data, (4, 16), false)?; Ok(t) };
    Ok((up(&m.albedo, Fmt::Bc7Srgb, "albedo")?, up(&m.nrm, Fmt::Bc7, "nrm")?))
}
/// Per-asset textures on the GPU: albedo array, normal, orm.
pub struct Hero { pub tex: [Tex; 3], pub ways: u32, pub bytes: usize }
pub fn hero(g: &Gpu, s: &pal_core::hero::HeroSet) -> Result<Hero, String> {
    let n: usize = (0..s.mips.min(16)).map(|m| { let b = (s.size >> m).max(1).div_ceil(4) as usize; b * b * 16 }).sum(); let ways = s.ways.max(1);
    if !s.size.is_power_of_two() || !(4..=4096).contains(&s.size) || s.mips == 0 || s.mips > s.size.ilog2() + 1 || ways > 16 || s.albedo.len() != n * ways as usize || s.normal.len() != n || s.orm.len() != n { return Err(format!("hero '{}': data does not match {} px, {} mips, {} ways", s.name, s.size, s.mips, ways)) }
    let up = |data: &[u8], fmt, layers: u32, label: &str| -> Result<Tex, String> { let d = TexDesc::new(s.size, s.size, fmt).layers(layers).mips(s.mips);
        let t = g.tex(d, label)?; g.upload(&t, d, data, (4, 16), false)?; Ok(t) };
    Ok(Hero { ways, bytes: n * (ways as usize + 2), tex: [up(&s.albedo, Fmt::Bc7Srgb, ways.max(1), "hero albedo")?, up(&s.normal, Fmt::Bc5, 1, "hero normal")?, up(&s.orm, Fmt::Bc7, 1, "hero orm")?] })
}
pub fn image(g: &Gpu, i: &Image, srgb: bool, mips: u32, label: &str) -> Result<Tex, String> {
    if i.w == 0 || i.h == 0 { return image(g, &Image { w: 1, h: 1, px: vec![[255; 4]] }, srgb, 1, label) }
    let d = TexDesc::new(i.w, i.h, if srgb { Fmt::Rgba8Srgb } else { Fmt::Rgba8 }).rt().mips(mips.clamp(1, full_mips(i.w, i.h))); let t = g.tex(d, label)?; g.upload(&t, d, bytemuck::cast_slice(&i.px), (1, 4), true)?; Ok(t)
}
pub fn font(g: &Gpu, f: (u32, u32, &[u8])) -> Result<Tex, String> { let one = [0u8]; let (w, h, px) = if f.0 == 0 || f.1 == 0 { (1, 1, &one[..]) } else { f }; let d = TexDesc::new(w, h, Fmt::R8).rt(); let t = g.tex(d, "font")?; g.upload(&t, d, px, (1, 1), true)?; Ok(t) }

/// (2D utility noise, water slopes, cloud volume)
pub fn noise(g: &Gpu) -> Result<(Tex, Tex, Tex), String> {
    const N: usize = 512; let q = |x: f32| (x.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    let px: Vec<[u8; 4]> = (0..N * N).into_par_iter().map(|i| { let p = vec2((i % N) as f32, (i / N) as f32) / N as f32;
        let a = fbm2p(p * 5.0, 5, 5, 11) * 0.62 + 0.5; let (f1, f2, _) = worley2p(p * 14.0 + vec2(noise2p(p * 14.0, 14, 5), noise2p(p * 14.0, 14, 6)) * 0.18, 14, 3); let b = fbm2p(p * 9.0, 4, 9, 71) * 0.62 + 0.5; let c = fbm2p(p * 37.0, 3, 37, 91) * 0.6 + 0.5; [q(a), q(f2 - f1), q(b), q(c)] }).collect();
    let d = TexDesc::new(N as u32, N as u32, Fmt::Rgba8).rt().mips(10); let n2 = g.tex(d, "noise")?; g.upload(&n2, d, bytemuck::cast_slice(&px), (1, 4), true)?;
    // sharpened crests: sum of tileable ridged waves, stored as slopes
    let hs: Vec<f32> = (0..N * N).into_par_iter().map(|i| { let p = vec2((i % N) as f32, (i / N) as f32) / N as f32; let r = |v: f32| 1.0 - (v * 1.25).abs().min(1.0); r(noise2p(p * 6.0, 6, 21)) * 0.5 + r(noise2p(p * 13.0, 13, 22)) * 0.27 + r(noise2p(p * 27.0, 27, 23)) * 0.13 + noise2p(p * 55.0, 55, 24) * 0.05 }).collect();
    let px: Vec<[u8; 4]> = (0..N * N).into_par_iter().map(|i| { let (x, y) = (i % N, i / N); let h = |x: usize, y: usize| hs[(y % N) * N + x % N]; let k = 13.0; [q(h(x, y)), 128, q((h(x + 1, y) - h(x + N - 1, y)) * k * 0.5 + 0.5), q((h(x, y + 1) - h(x, y + N - 1)) * k * 0.5 + 0.5)] }).collect();
    let w = g.tex(d, "water slopes")?; g.upload(&w, d, bytemuck::cast_slice(&px), (1, 4), true)?;
    const V: usize = 64; let vol: Vec<[f32; 2]> = (0..V * V * V).into_par_iter().map(|i| { let p = vec3((i % V) as f32, (i / V % V) as f32, (i / V / V) as f32) / V as f32; let w = |f: i32, s: u32| 1.0 - worley3p(p * f as f32, f, s);
        let wf = w(4, 1) * 0.6 + w(8, 2) * 0.28 + w(16, 3) * 0.12; let wd = w(6, 5) * 0.62 + w(12, 6) * 0.38; [wf, wd] }).collect();
    // equalise so thresholds in the shader map directly to volume fractions
    let eq = |c: usize| { let mut o: Vec<u32> = (0..vol.len() as u32).collect(); o.sort_unstable_by(|a, b| vol[*a as usize][c].total_cmp(&vol[*b as usize][c])); let mut r = vec![0u8; o.len()]; for (k, i) in o.iter().enumerate() { r[*i as usize] = (k * 255 / o.len()) as u8 } r }; let (e0, e1) = (eq(0), eq(1)); let vol: Vec<[u8; 2]> = e0.into_iter().zip(e1).map(|(a, b)| [a, b]).collect();
    let d = TexDesc::new(V as u32, V as u32, Fmt::Rg8).depth3(V as u32); let v = g.tex(d, "cloud volume")?; g.upload(&v, d, bytemuck::cast_slice(&vol), (1, 2), false)?; Ok((n2, w, v))
}
fn worley3p(p: Vec3, per: i32, seed: u32) -> f32 {
    let i = p.floor(); let f = p - i; let mut m = 9.0f32; for z in -1..=1 { for y in -1..=1 { for x in -1..=1 { let c = ivec3(i.x as i32 + x, i.y as i32 + y, i.z as i32 + z); let w = ivec3(c.x.rem_euclid(per), c.y.rem_euclid(per), c.z.rem_euclid(per)); let k = w.z * 131 + w.y; let o = vec3(hash2(w.x, k, seed), hash2(w.x, k, seed + 50), hash2(w.x, k, seed + 90)); m = m.min((vec3(x as f32, y as f32, z as f32) + o - f).length_squared()) } } } m.sqrt().min(1.0)
}

// ---------- world ----------
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
/// `yr`: height a low crop ducks from (0 = it does not, -1 = nobody can hide in it: `airy`, `potted`) and height of the whole thing, metres.
pub struct StaticInst { r: [[f32; 4]; 3], tint: [u8; 4], seed: u32, yr: [f32; 2] }
#[derive(Clone, Copy)]
pub struct CullObj { pub c: Vec3, /// half the size of the upright box around it in the world, metres
    pub half: Vec3, /// x and z of the thing's own origin: the foot of a post, also when its arm moves the middle of the box
    pub stem: Vec2, pub r: f32, pub mesh: u32, pub inv_scale: f32 }
#[derive(Clone, Copy)]
pub struct Chunk { /// the box around its objects with their wind: middle, half size
    pub bounds: (Vec3, Vec3), pub first: u32, pub count: u32, pub min: Vec3, pub max: Vec3, pub max_dist: f32, pub max_r: f32 }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct NodeU { pub o: [f32; 2], pub cell: f32, pub range: f32 }
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct WaterU { pub rect: [f32; 4], pub lvl: [f32; 4] }

/// Static objects sorted by chunk, as seen by the culling threads.
pub struct WorldVis { /// per object: how far wind may move it, metres
    pub sway: Vec<f32>, /// what hides other things
    pub walls: Walls, pub hills: Hills, pub objs: Vec<CullObj>, pub chunks: Vec<Chunk>, pub visible: Vec<bool> }
pub struct World {
    pub data: std::sync::Arc<WorldData>, pub inst: Buf, pub vis: WorldVis, /// WorldData index -> sorted slot
    pub slot: Vec<u32>,
    pub heights: Buf, pub nmap: Tex, pub spa: Tex, pub spb: Tex, pub tint: Tex, pub map: Tex, pub water: Vec<WaterU>,
    /// min/max height pyramid; level k covers PATCH << k cells
    pyr: Vec<(usize, Vec<[f32; 2]>)>,
}
pub const PATCH: usize = 32;
const CHUNK: f32 = 48.0;

/// The ground is drawn from its finest cells up to this distance, metres; every coarser level reaches twice as far.
fn fine_until(spacing: f32) -> f32 { (spacing * PATCH as f32 * 2.6).max(75.0) }

impl World {
    pub fn new(g: &Gpu, meshes: &Meshes, solid: &[Vec<Face>], data: std::sync::Arc<WorldData>) -> Result<World, String> {
        let o = &data.objects; let key = |p: Vec3| ((p.z / CHUNK).floor() as i32, (p.x / CHUNK).floor() as i32);
        let mut order: Vec<u32> = (0..o.len() as u32).filter(|&i| (o[i as usize].mesh.0 as usize) < meshes.tab.table.len()).collect(); order.sort_by_key(|&i| { let w = &o[i as usize]; (key(w.pos), w.mesh.0) });
        let mut slot = vec![u32::MAX; o.len()]; let (mut inst, mut objs, mut chunks) = (Vec::with_capacity(order.len()), Vec::<CullObj>::with_capacity(order.len()), Vec::<Chunk>::new()); let mut last = None; let mut sway: Vec<f32> = Vec::with_capacity(order.len());
        for (s, &i) in order.iter().enumerate() { let w = &o[i as usize]; let m = &meshes.tab.table[w.mesh.0 as usize]; slot[i as usize] = s as u32;
            let x = Mat4::from_scale_rotation_translation(Vec3::splat(w.scale), w.rot, w.pos); let (c, r) = (x.transform_point3(m.center), m.radius * w.scale.abs());
            let rows = x.transpose(); inst.push(StaticInst { r: [rows.x_axis.into(), rows.y_axis.into(), rows.z_axis.into()], tint: w.tint, seed: i, yr: [{ let h = m.y[1] * w.scale.abs(); if m.battered && !m.worn && h < 1.7 { h } else if m.airy || m.potted { -1.0 } else { 0.0 } }, m.y[1] * w.scale.abs()] }); let turn = Mat3::from_quat(w.rot); let half = (turn.x_axis.abs() * m.half.x + turn.y_axis.abs() * m.half.y + turn.z_axis.abs() * m.half.z) * w.scale.abs(); objs.push(CullObj { c, half, stem: vec2(w.pos.x, w.pos.z), r, mesh: w.mesh.0, inv_scale: 1.0 / w.scale.abs().max(1e-3) });
            sway.push(meshes.sway[w.mesh.0 as usize]); let k = key(w.pos); if last != Some(k) { last = Some(k); chunks.push(Chunk { bounds: (Vec3::ZERO, Vec3::ZERO), first: s as u32, count: 0, min: Vec3::splat(f32::MAX), max: Vec3::splat(f32::MIN), max_dist: 0.0, max_r: 0.0 }) }
            if let Some(h) = chunks.last_mut() { h.count += 1; h.min = h.min.min(c - r); h.max = h.max.max(c + r); h.max_r = h.max_r.max(r); h.max_dist = h.max_dist.max(m.dist[(m.lods.max(1) - 1) as usize] * w.scale.abs()) } }
        for c in &mut chunks {
            let all = c.first as usize..(c.first + c.count) as usize;
            let (lo, hi) = objs[all.clone()].iter().zip(&sway[all]).fold((Vec3::MAX, Vec3::MIN), |(lo, hi), (o, s)| {
                (lo.min(o.c - o.half - *s), hi.max(o.c + o.half + *s))
            });
            c.bounds = ((lo + hi) * 0.5, (hi - lo) * 0.5);
        }
        let walls = Walls::new(order.iter().enumerate().map(|(s, &i)| {
            let w = &o[i as usize];
            let faces = solid.get(w.mesh.0 as usize).map_or(&[][..], |f| &f[..]);
            (s as u32, faces, w.pos, w.rot, w.scale.abs())
        }));
        let t = &data.terrain; let n = t.hf.n; if t.hf.h.len() != n * n || n < 2 { return Err("terrain heightfield size mismatch".into()) }
        let sp = t.hf.spacing; let nm: Vec<[u8; 4]> = (0..n * n).into_par_iter().map(|k| { let (i, j) = ((k % n) as i32, (k / n) as i32); let h = |a, b| t.hf.at(i + a, j + b); let nn = vec3(h(-1, 0) - h(1, 0), 2.0 * sp, h(0, -1) - h(0, 1)).normalize();
            let mut occ = 0.0; for (rr, w) in [(3, 0.6f32), (8, 0.4)] { let mut s = 0.0; for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)] { s += ((h(a * rr, b * rr) - h(0, 0)) / (rr as f32 * sp)).max(-0.15) } occ += w * (s / 8.0).max(0.0) }
            let q = |x: f32| ((x * 0.5 + 0.5) * 255.0 + 0.5) as u8; [q(nn.x), q(nn.y), q(nn.z), ((1.0 - (occ * 1.3).min(0.55)) * 255.0) as u8] }).collect();
        let field = |px: &[[u8; 4]], label: &str| -> Result<Tex, String> { let fix; let px = if px.len() == n * n { px } else { fix = vec![[128u8, 128, 128, 0]; n * n]; &fix[..] }; let d = TexDesc::new(n as u32, n as u32, Fmt::Rgba8).rt().mips(full_mips(n as u32, n as u32).min(8)); let t = g.tex(d, label)?; g.upload(&t, d, bytemuck::cast_slice(px), (1, 4), true)?; Ok(t) };
        let cells = n - 1; let mut pyr: Vec<(usize, Vec<[f32; 2]>)> = vec![]; let m0 = cells.div_ceil(PATCH);
        pyr.push((m0, (0..m0 * m0).into_par_iter().map(|k| { let (x, y) = (k % m0 * PATCH, k / m0 * PATCH); let (mut lo, mut hi) = (f32::MAX, f32::MIN); for j in y..=(y + PATCH).min(cells) { for i in x..=(x + PATCH).min(cells) { let h = t.hf.h[j * n + i]; lo = lo.min(h); hi = hi.max(h) } } [lo, hi] }).collect()));
        while let Some((m, p)) = pyr.last().filter(|p| p.0 > 1) { let (m, k) = (*m, m.div_ceil(2)); let v = (0..k * k).map(|q| { let (x, y) = (q % k * 2, q / k * 2); let mut r = [f32::MAX, f32::MIN]; for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { if x + a < m && y + b < m { let c = p[(y + b) * m + x + a]; r = [r[0].min(c[0]), r[1].max(c[1])] } } r }).collect(); pyr.push((k, v)) }
        let mut water = vec![WaterU { rect: [0.0, 0.0, 9000.0, 9000.0], lvl: [0.0, 1.0, 0.0, 0.0] }]; water.extend(data.water.iter().map(|w| WaterU { rect: [w.center.x, w.center.y, w.half.x, w.half.y], lvl: [w.level, 0.0, 0.0, 0.0] }));
        Ok(World { inst: g.buf_with(&inst, "static instances")?, vis: WorldVis { sway, walls, hills: Hills::new(&t.hf, fine_until(t.hf.spacing)), visible: vec![true; objs.len()], objs, chunks }, slot, heights: g.buf_with(&t.hf.h, "heights")?, nmap: field(&nm, "terrain normals")?, spa: field(&t.splat_a, "splat a")?, spb: field(&t.splat_b, "splat b")?, tint: field(&t.tint, "terrain tint")?, map: image(g, &data.map, false, 12, "map")?, water, pyr, data })
    }
    /// CDLOD node selection. `vis(min, max)` culls; LOD always follows the main camera so shadows match the visible surface.
    pub fn terrain_nodes(&self, cam: Vec3, vis: &dyn Fn(Vec3, Vec3) -> bool, out: &mut Vec<NodeU>) { let l = self.pyr.len() - 1; let k = self.pyr[l].0; for y in 0..k { for x in 0..k { self.node(l, x, y, cam, vis, out) } } }
    fn range(&self, l: usize) -> f32 { fine_until(self.data.terrain.hf.spacing) * (1u32 << l) as f32 }
    fn node(&self, l: usize, x: usize, y: usize, cam: Vec3, vis: &dyn Fn(Vec3, Vec3) -> bool, out: &mut Vec<NodeU>) {
        let hf = &self.data.terrain.hf; let (m, p) = &self.pyr[l]; if x >= *m || y >= *m { return } let h = p[y * m + x]; let s = (PATCH << l) as f32 * hf.spacing; let o = hf.origin + vec2(x as f32, y as f32) * s; let (lo, hi) = (vec3(o.x, h[0], o.y), vec3(o.x + s, h[1], o.y + s)); if !vis(lo, hi) { return }
        let d = (cam - cam.clamp(lo, hi)).length(); if l > 0 && d < self.range(l - 1) { for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { self.node(l - 1, x * 2 + a, y * 2 + b, cam, vis, out) } return }
        out.push(NodeU { o: o.into(), cell: hf.spacing * (1u32 << l) as f32, range: self.range(l) });
    }
}
