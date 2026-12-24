//! Hero asset pipeline: sculpt -> unwrap -> bake -> paint -> compressed texture set. Owner: Hero pipeline.
//! ```ignore
//! let b = Hero::new("outfit_0", 2048).ways(2)
//!     .part(Part::new("coat", low, Src::field(|p| coat(p))).look(Look::new([0x34466f, 0x7a3b2e], 0.85, 0.0).light(0.8).sewn(vec![Stitch::felled(0xd8c8a0)]).weave(Weave::Twill, 0.003, 0.5)).seams(contour(..)))
//!     .bake();
//! ```
//! Parts never see each other's sculpt; they do shade each other (`ao_skip` opts out, for cloth that moves).
pub mod bake; pub mod bc5; pub mod crease; pub mod key; pub mod noise;
pub mod paint; pub mod preview; pub mod sculpt; pub mod unwrap;
pub use paint::*;
pub use unwrap::Chart;
use bake::*;
use glam::*;
use pal_core::hero::*;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::Image;
use rayon::prelude::*;
use std::time::Instant;
use unwrap::*;

pub type Field<'a> = dyn Fn(Vec3) -> f32 + Sync + Send + 'a;
/// Where the detail comes from.
pub enum Src<'a> { /// the game mesh itself (painter still adds height)
    Own, /// dense mesh with smooth normals
    Mesh(MeshData), /// signed distance, metres, negative inside
    Field(Box<Field<'a>>) }
impl<'a> Src<'a> { pub fn field(f: impl Fn(Vec3) -> f32 + Sync + Send + 'a) -> Self { Src::Field(Box::new(f)) } }

pub struct Part<'a> {
    pub name: String, pub mesh: MeshData, pub src: Src<'a>, pub look: Look<'a>, /// texel density relative to 1 (face 2, soles 0.5)
    pub density: f32, /// chart breaks at edges sharper than this (degrees)
    pub hard: f32, /// edges flatter than this stay smooth across chart borders (degrees)
    pub soft: f32, pub grain: Vec3, /// how far the sculpt may be from the game mesh, metres
    pub reach: f32, pub label: Option<Box<LabelFn<'a>>>, pub cost: Option<Box<ScalarFn<'a>>>, /// names of parts that must not shade this one
    pub ao_skip: Vec<String>, pub ao_dist: f32, pub seams: Vec<Seam>,
}
impl<'a> Part<'a> {
    pub fn new(name: &str, mesh: MeshData, src: Src<'a>) -> Self { Part { name: name.into(), mesh, src, look: Look::new(0xb0b0b0, 0.8, 0.0), density: 1.0, hard: 75.0, soft: 50.0, grain: Vec3::Y, reach: 0.012, label: None, cost: None, ao_skip: vec![], ao_dist: 0.18, seams: vec![] } }
    pub fn look(mut self, l: Look<'a>) -> Self { self.look = l; self }
    pub fn density(mut self, d: f32) -> Self { self.density = d; self }
    pub fn grain(mut self, g: Vec3) -> Self { self.grain = g; self }
    pub fn reach(mut self, r: f32) -> Self { self.reach = r; self }
    pub fn hard(mut self, deg: f32, soft: f32) -> Self { self.hard = deg; self.soft = soft; self }
    /// Chart ids chosen by the artist; charts never cross a change of label.
    pub fn label(mut self, f: impl Fn(Vec3, Vec3) -> u32 + Sync + Send + 'a) -> Self { self.label = Some(Box::new(f)); self }
    /// Cheap places for UV slits: return 0.1 where a seam is hidden, 1 elsewhere.
    pub fn cost(mut self, f: impl Fn(Vec3) -> f32 + Sync + Send + 'a) -> Self { self.cost = Some(Box::new(f)); self }
    pub fn seam(mut self, path: Vec<Vec3>, style: usize) -> Self { self.seams.push(Seam { path, style }); self }
    pub fn seams(mut self, v: Vec<Vec<Vec3>>, style: usize) -> Self { self.seams.extend(v.into_iter().map(|path| Seam { path, style })); self }
    pub fn no_shade_from(mut self, v: &[&str]) -> Self { self.ao_skip.extend(v.iter().map(|s| s.to_string())); self }
}

pub struct Hero<'a> { pub name: String, pub size: u32, pub ways: u32, pub lods: u32, /// 2 for final quality, 1 for drafts
    pub ss: u32, pub rays: usize, pub parts: Vec<Part<'a>>, /// (mesh name, part names, true = all parts except these)
    pub shares: Vec<(String, Vec<String>, bool)> }
pub struct Stats { pub tris: usize, pub charts: usize, pub texel_mm: f32, pub fill: f32, pub stretch: f32, pub missed: f32, pub bytes: usize, pub secs: [f32; 4], /// parts with more than 1 % of their texels missed: their game mesh lies outside `reach` of the sculpt
    pub off: Vec<(String, f32)>, /// triangles whose corners carry different materials (the shader picks one)
    pub mixed: usize, /// triangles facing against their own vertex normals, per part: they are culled and look like small black holes
    pub flipped: Vec<(String, usize)>, /// mean painted colour in colourway 0 and mean colour of the game mesh, linear, per part
    pub tone: Vec<(String, Vec3, Vec3)> }
/// Triangles of `m` that face away from their shading normals (slivers folded over by a mesh reduction).
pub fn flipped(m: &MeshData) -> usize { m.idx.chunks_exact(3).filter(|c| { let v = |k: usize| &m.verts[c[k] as usize]; let p = |k: usize| Vec3::from(v(k).pos); let g = (p(1) - p(0)).cross(p(2) - p(0)); let n = (0..3).map(|k| { let n = v(k).nrm; vec3(n[0] as f32, n[1] as f32, n[2] as f32).normalize_or_zero() }).sum::<Vec3>(); g.length() > 1e-8 && g.normalize().dot(n.normalize_or_zero()) < -0.2 }).count() }
pub struct Baked { pub mesh: MeshData, /// further meshes that use the same set
    pub also: Vec<(String, MeshData)>, pub set: HeroSet, pub albedo: Vec<Image>, pub normal: Image, pub orm: Image, /// chart colours, for looking at the unwrap
    pub layout: Image, pub stats: Stats }

impl<'a> Hero<'a> {
    pub fn new(name: &str, size: u32) -> Self { Hero { name: name.into(), size, ways: 1, lods: 1, ss: 2, rays: 96, parts: vec![], shares: vec![] } }
    pub fn part(mut self, p: Part<'a>) -> Self { self.parts.push(p); self }
    /// A second mesh on the same textures that lacks some parts (the hero without his stand-in cape).
    pub fn without(mut self, mesh: &str, parts: &[&str]) -> Self { self.shares.push((mesh.into(), parts.iter().map(|s| s.to_string()).collect(), true)); self }
    /// A further mesh with only these parts, on the same textures (a gun's bolt); the main mesh stays whole.
    pub fn only(mut self, mesh: &str, parts: &[&str]) -> Self { self.shares.push((mesh.into(), parts.iter().map(|s| s.to_string()).collect(), false)); self }
    pub fn ways(mut self, n: u32) -> Self { self.ways = n.max(1); self }
    pub fn draft(mut self) -> Self { self.ss = 1; self.rays = 32; self }
    pub fn bake(self) -> Baked {
        let t0 = Instant::now(); let (size, ss) = (self.size as usize, self.ss.max(1) as usize);
        let up: Vec<UnwrapPart> = self.parts.iter().map(|p| UnwrapPart { mesh: &p.mesh, density: p.density, hard: p.hard, label: p.label.as_deref(), cost: p.cost.as_deref(), grain: p.grain }).collect();
        let mut u = unwrap::unwrap(&up, self.size, (self.size / 256).max(4)); drop(up); let soft: Vec<f32> = self.parts.iter().map(|p| p.soft.to_radians().cos()).collect(); let flat: Vec<bool> = self.parts.iter().map(|p| matches!(p.src, Src::Own)).collect(); bake::shade_frames_flat(&mut u, &soft, &flat); let t1 = t0.elapsed().as_secs_f32();
        let bp: Vec<BakePart> = self.parts.iter().map(|p| BakePart { high: &p.src, reach: p.reach, ao_dist: p.ao_dist, ao_skip: p.ao_skip.iter().filter_map(|n| self.parts.iter().position(|q| q.name == *n)).map(|i| i as u32).collect() }).collect();
        let maps = bake::bake(&u, &bp, size, ss, &Quality { rays: self.rays }); let t2 = t0.elapsed().as_secs_f32() - t1;
        let r = maps.r; let m = &u.mesh; let seams: Vec<Seams> = self.parts.iter().map(|p| Seams::new(&p.seams, 0.02)).collect();
        // ---- paint every subsample; geometry is shared by all colourways
        let surf = |i: usize, way: usize| -> Option<(usize, Surf)> { let t = maps.tri[i]; if t == NONE { return None } let c = &u.charts[u.tri_chart[t as usize] as usize]; let k = c.part as usize; let uv = vec2((i % r) as f32 + 0.5, (i / r) as f32 + 0.5) / r as f32; let f = frame(m, t, bary(m, t, uv)); let n = maps.nrm[i]; let gn = f.n.normalize_or(Vec3::Y); let tu = (f.t - gn * gn.dot(f.t)).normalize_or(Vec3::X); let tv = gn.cross(tu); let l = maps.low.at(uv);
            let inv = c.inv; let len = inv.x_axis.length().max(1e-9); let fwd = inv.transpose() * (1.0 / len); let ax = |d: Vec2| { let w = tu * d.x + tv * d.y; (w - n * n.dot(w)).normalize_or(tu) }; let (x, y) = (ax(fwd * Vec2::X), ax(fwd * Vec2::Y));
            Some((k, Surf { p: maps.pos[i], n, gn, q: inv * (uv - c.off), x, y, ao: l[0], edge: l[1], form: l[2], thick: l[3], way, px: len / self.size as f32, seam: seams[k].at(maps.pos[i], n), vc: { let c = tri_of(m, t); let b = bary(m, t, uv); (0..3).map(|j| { let q = m.verts[c[j] as usize].col; vec3(q[0] as f32, q[1] as f32, q[2] as f32) * (b[j] / 255.0) }).sum() }, mat: m.verts[tri_of(m, t)[0] as usize].mat })) };
        let paint = |way: usize| -> Vec<[f32; 7]> { (0..r * r).into_par_iter().map(|i| surf(i, way).map_or([0.0; 7], |(k, s)| { let o = self.parts[k].look.run(&s); let c = o.col.powf(2.2); [c.x, c.y, c.z, o.rough, o.metal, o.ao * o.ao.max(0.35).sqrt().sqrt(), o.h] })).collect() };
        let base = paint(0);
        let tone: Vec<(String, Vec3, Vec3)> = { let s = (0..r * r).into_par_iter().step_by(5).filter_map(|i| surf(i, 0).map(|(k, s)| (k, Vec3::from_slice(&base[i][..3]), s.vc.powf(2.2)))).fold(|| vec![[Vec3::ZERO; 3]; self.parts.len()], |mut a, (k, c, v)| { a[k][0] += c; a[k][1] += v; a[k][2].x += 1.0; a }).reduce(|| vec![[Vec3::ZERO; 3]; self.parts.len()], |mut a, b| { for (x, y) in a.iter_mut().zip(&b) { for j in 0..3 { x[j] += y[j] } } a }); s.iter().zip(&self.parts).filter(|(v, _)| v[2].x > 0.0).map(|(v, p)| (p.name.clone(), v[0] / v[2].x, v[1] / v[2].x)).collect() };
        // height -> normal, in the part's own chart only
        let nm: Vec<Vec3> = (0..r * r).into_par_iter().map(|i| { let Some((_, s)) = surf(i, 0) else { return Vec3::ZERO }; let t = maps.tri[i]; let ch = u.tri_chart[t as usize]; let c = &u.charts[ch as usize]; let cell = c.inv.x_axis.length() / r as f32; let (x, y) = (i % r, i / r); let h = |dx: i32, dy: i32| -> Option<f32> { let (a, b) = (x as i32 + dx, y as i32 + dy); if a < 0 || b < 0 || a >= r as i32 || b >= r as i32 { return None } let j = b as usize * r + a as usize; let q = maps.tri[j]; (q != NONE && u.tri_chart[q as usize] == ch).then(|| base[j][6]) };
            let h0 = base[i][6]; let d = |p: Option<f32>, q: Option<f32>| match (p, q) { (Some(p), Some(q)) => (p - q) * 0.5, (Some(p), None) => p - h0, (None, Some(q)) => h0 - q, _ => 0.0 } / cell; let g = vec2(d(h(1, 0), h(-1, 0)), d(h(0, 1), h(0, -1))).clamp_length_max(1.6); let uv = vec2(x as f32 + 0.5, y as f32 + 0.5) / r as f32; let f = frame(m, t, bary(m, t, uv)); let gn = f.n.normalize_or(Vec3::Y); let tu = (f.t - gn * gn.dot(f.t)).normalize_or(Vec3::X); let tv = gn.cross(tu); let w = s.n; let (tu, tv) = (tu - w * w.dot(tu), tv - w * w.dot(tv)); let wn = (w - tu * g.x - tv * g.y).normalize_or(w);
            // express in the interpolated, un-normalised frame the shader uses
            let b = f.n.cross(f.t); let q = Mat3::from_cols(f.t, b, f.n).inverse() * wn; if q.is_finite() { vec3(q.x, q.y, q.z.max(0.04)).normalize_or(Vec3::Z) } else { Vec3::Z } }).collect();
        // ---- resolve to the final size
        let n = size; let res = |f: &(dyn Fn(usize) -> [f32; 4] + Sync)| -> Vec<[f32; 5]> { (0..n * n).into_par_iter().map(|i| { let (x, y) = (i % n * ss, i / n * ss); let mut s = [0.0; 5]; for b in 0..ss { for a in 0..ss { let j = (y + b) * r + x + a; if maps.tri[j] == NONE { continue } let v = f(j); for k in 0..4 { s[k] += v[k] } s[4] += 1.0 } } if s[4] > 0.0 { let w = s[4]; [s[0] / w, s[1] / w, s[2] / w, s[3] / w, 1.0] } else { [0.0; 5] } }).collect() };
        let thick = |j: usize| maps.low.at(vec2((j % r) as f32 + 0.5, (j / r) as f32 + 0.5) / r as f32)[3];
        let nl = levels(res(&|j| { let v = nm[j]; [v.x, v.y, v.z, base[j][3]] }), n); let ol = levels(res(&|j| [base[j][5], base[j][3], base[j][4], 0.0]), n);
        let mut set = HeroSet { name: self.name.clone(), size: self.size, mips: nl.len() as u32, ways: self.ways, lods: self.lods, detail: self.size as f32 / u.ppm / DETAIL_TILE, ..Default::default() };
        let (mut normal, mut orm) = (Image::new(self.size, self.size), Image::new(self.size, self.size)); let byte = |x: f32| (x * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        for (i, (nv, ov)) in nl.iter().zip(&ol).enumerate() { let s = (n >> i).max(1);
            let xy: Vec<[f32; 2]> = nv.iter().map(|v| { let q = vec3(v[0], v[1], v[2]).normalize_or(Vec3::Z); [q.x * 0.5 + 0.5, q.y * 0.5 + 0.5] }).collect(); set.normal.extend(bc5::encode(&xy, s));
            // detail lost to filtering becomes roughness, so distant cloth and worn metal do not turn glossy
            let px: Vec<[u8; 4]> = ov.iter().zip(nv).map(|(o, v)| { let l = vec3(v[0], v[1], v[2]).length().clamp(0.3, 1.0); let a = (o[1] * o[1]).powi(2) + (1.0 - l) * 0.9; [byte(o[0]), byte(a.min(1.0).sqrt().sqrt()), byte(o[2]), 255] }).collect(); let bn = s.div_ceil(4); let at = set.orm.len(); set.orm.resize(at + bn * bn * 16, 0); pal_textures::bc7::encode(&px, s, &[1.0, 1.2, 1.0, 0.1], &mut set.orm[at..]);
            if i == 0 { orm.px = px; normal.px = nv.iter().map(|v| { let q = vec3(v[0], v[1], v[2]).normalize_or(Vec3::Z); [byte(q.x * 0.5 + 0.5), byte(q.y * 0.5 + 0.5), byte(q.z * 0.5 + 0.5), 255] }).collect() } }
        let mut albedo = vec![]; for w in 0..self.ways as usize { let v = if w == 0 { None } else { Some(paint(w)) }; let v = v.as_ref().unwrap_or(&base); let al = levels(res(&|j| [v[j][0], v[j][1], v[j][2], thick(j)]), n);
            for (i, l) in al.iter().enumerate() { let s = (n >> i).max(1); let px: Vec<[u8; 4]> = l.par_iter().map(|c| [byte(srgb(c[0])), byte(srgb(c[1])), byte(srgb(c[2])), byte(c[3])]).collect(); let bn = s.div_ceil(4); let at = set.albedo.len(); set.albedo.resize(at + bn * bn * 16, 0); pal_textures::bc7::encode(&px, s, &[1.0, 1.4, 0.7, 0.15], &mut set.albedo[at..]); if i == 0 { let mut im = Image::new(self.size, self.size); im.px = px; albedo.push(im) } } }
        let mut layout = Image::new(self.size, self.size); layout.px = (0..n * n).into_par_iter().map(|i| { let t = maps.tri[(i / n * ss) * r + i % n * ss]; if t == NONE { return [24, 24, 28, 255] } let c = u.tri_chart[t as usize] as i32; let k = |s: u32| (90.0 + 160.0 * hash2(c, 5, s)) as u8; [k(1), k(2), k(3), 255] }).collect();
        let mut mesh = u.mesh; for v in &mut mesh.verts { v.col = [255; 4] }
        let pick = |keep: &dyn Fn(&str) -> bool| -> MeshData { let mut m = mesh.clone(); m.idx = mesh.idx.chunks_exact(3).zip(&u.tri_chart).filter(|(_, c)| keep(&self.parts[u.charts[**c as usize].part as usize].name)).flat_map(|(t, _)| t.iter().copied()).collect(); m.optimized() };
        let also: Vec<(String, MeshData)> = self.shares.iter().map(|(n, v, not)| (n.clone(), pick(&|p| v.iter().any(|x| x == p) != *not))).collect(); set.also = also.iter().map(|a| a.0.clone()).collect();
        let mesh = pick(&|_| true); let t3 = t0.elapsed().as_secs_f32() - t1 - t2; let mixed = mesh.idx.chunks(3).filter(|c| { let a = |k: usize| mesh.verts[c[k] as usize].mat; a(0) != a(1) || a(0) != a(2) }).count(); let mut off: Vec<(String, f32)> = maps.per_part.iter().zip(&self.parts).map(|(m, p)| (p.name.clone(), m.0 as f32 / m.1.max(1) as f32)).filter(|x| x.1 > 0.01).collect(); off.sort_by(|a, b| b.1.total_cmp(&a.1)); let cov = maps.tri.iter().filter(|t| **t != NONE).count().max(1);
        let stats = Stats { tris: mesh.tris(), charts: u.charts.len(), texel_mm: 1000.0 / u.ppm, fill: u.fill, stretch: u.stretch, missed: maps.missed as f32 / cov as f32, bytes: set.albedo.len() + set.normal.len() + set.orm.len(), secs: [t1, t2, t3, t0.elapsed().as_secs_f32()], off, mixed, flipped: self.parts.iter().map(|p| (p.name.clone(), flipped(&p.mesh))).filter(|x| x.1 > 0).collect(), tone };
        Baked { mesh, also, set, albedo, normal, orm, layout, stats }
    }
}
fn srgb(x: f32) -> f32 { x.max(0.0).powf(1.0 / 2.2) }
/// Mip chain with empty texels filled from coarser levels, so nothing bleeds in from outside the charts.
fn levels(top: Vec<[f32; 5]>, n: usize) -> Vec<Vec<[f32; 4]>> {
    let mut l = vec![top]; let mut s = n; while s > 1 { let h = s / 2; let p = &l[l.len() - 1]; let q: Vec<[f32; 5]> = (0..h * h).into_par_iter().map(|i| { let (x, y) = (i % h * 2, i / h * 2); let mut o = [0.0; 5]; for (a, b) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let v = p[(y + b) * s + x + a]; for k in 0..4 { o[k] += v[k] * v[4] } o[4] += v[4] } if o[4] > 0.0 { let w = o[4]; [o[0] / w, o[1] / w, o[2] / w, o[3] / w, (w * 0.25).min(1.0)] } else { o } }).collect(); l.push(q); s = h }
    for i in (0..l.len() - 1).rev() { let (a, b) = l.split_at_mut(i + 1); let (f, c) = (&mut a[i], &b[0]); let s = (n >> i).max(1); let h = (s / 2).max(1); f.par_iter_mut().enumerate().for_each(|(j, v)| if v[4] <= 0.0 { let q = c[(j / s / 2).min(h - 1) * h + (j % s / 2).min(h - 1)]; v[..4].copy_from_slice(&q[..4]) }) }
    l.into_iter().map(|v| v.into_iter().map(|x| [x[0], x[1], x[2], x[3]]).collect()).collect()
}
/// Metres of cloth one repeat of the tiling detail normal covers.
pub const DETAIL_TILE: f32 = 0.25;
/// CIE L*a*b* (D65) of a linear colour.
pub fn lab(c: Vec3) -> Vec3 { let f = |t: f32| if t > 0.008856 { t.max(0.0).cbrt() } else { 7.787 * t + 16.0 / 116.0 }; let (x, y, z) = (f(c.dot(vec3(0.4124, 0.3576, 0.1805)) / 0.9505), f(c.dot(vec3(0.2126, 0.7152, 0.0722))), f(c.dot(vec3(0.0193, 0.1192, 0.9505)) / 1.089)); vec3(116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)) }
impl std::fmt::Display for Stats { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { write!(f, "{} tris, {} charts, {:.2} mm/texel, fill {:.0}%, stretch {:.3}, missed {:.2}%, {:.1} MB; unwrap {:.1}s bake {:.1}s paint+encode {:.1}s total {:.1}s", self.tris, self.charts, self.texel_mm, self.fill * 100.0, self.stretch, self.missed * 100.0, self.bytes as f32 / 1e6, self.secs[0], self.secs[1], self.secs[2], self.secs[3])?; if self.mixed > 0 { write!(f, "; {} triangles mix materials", self.mixed)? } for (n, m) in self.off.iter().take(8) { write!(f, "\n    off the sculpt: {n} {:.1}%", m * 100.0)? } if !self.flipped.is_empty() { write!(f, "\n    FLIPPED triangles (holes):")?; for (n, k) in &self.flipped { write!(f, " {n} {k}")? } } for (n, p, m) in &self.tone { let (a, b) = (lab(*p), lab(*m)); let (ca, cb) = (a.y.hypot(a.z), b.y.hypot(b.z)); if (a.x - b.x).abs() > 6.0 || (ca - cb).abs() > 10.0 { write!(f, "\n    TONE {n}: paint L {:.0} C {ca:.0}, mesh L {:.0} C {cb:.0}", a.x, b.x)? } } Ok(()) } }
impl Baked {
    /// Pack ready for `shots/hero/`. LOD0 ends at `near`; `own` = coarser meshes made from [`Baked::mesh`] (same UVs, use this set); `far` = LODs that keep the shared materials.
    pub fn pack_lods(mut self, near: f32, own: Vec<(MeshData, f32)>, far: Vec<(MeshData, f32)>) -> HeroPack { let mut p = HeroPack::default(); self.set.lods = 1 + own.len() as u32; let mut l = vec![(self.mesh, near)]; l.extend(own); l.extend(far); p.reg.add_lods(&self.set.name, l, vec![]); for (n, m) in self.also { p.reg.add_lods(&n, vec![(m, near)], vec![]); } p.sets.push(self.set); p }
    pub fn pack(self, near: f32, far: Vec<(MeshData, f32)>) -> HeroPack { self.pack_lods(near, vec![], far) }
}
