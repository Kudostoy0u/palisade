//! Grove look-dev for conifers, palms and dead trees: ten trees of one species as World plants them, with the real leaf cards and the renderer's
//! foliage lighting, fog and tone curve ported to the CPU (no Metal, runs on the build box; wind, GTAO, bloom and TAA are missing).
//!   PAL_LANE=conifer tools/remote.sh cargo run --release -p pal_props --example nature_conifer_group -- <cmd>
//!   grove [species]...   2 x 2 panel per species: 5 m, 30 m, 120 m (x2) and 400 m (x4) at the pixel size of the game
//!   ages [species]...    every age of a species side by side, LOD0, sunny side and shaded side
//!   lods <mesh>...       LOD0..3 at the same size
//!   far                  all species at 400 m in colour and as one-colour outlines, the readability test
//!   stats                triangles, build time, darkest tint, lowest openness, and how well each LOD holds outline and mean colour
//!   scene <folder>       snow pines for the real renderer: bakes a scene folder for pal_render's `view` example (cameras snow_*)
//! PNGs go to shots/pal_props/conifer_<cmd>_<species>.png
use pal_core::{material::*, math::*, mesh::*, *};
use rayon::prelude::*;
#[path = "../../pal_app/src/world_cache.rs"] #[allow(dead_code)] mod world_cache;
#[allow(dead_code)] mod paths { pub fn write_atomic(p: &std::path::Path, d: &[u8]) -> std::io::Result<()> { std::fs::write(p, d) } } // world_cache.rs expects it at the crate root

/// species, (mesh, share), spacing in trunk-to-trunk metres, scale range, ground
type Species = (&'static str, &'static [(&'static str, u32)], f32, (f32, f32), Mat);
const SPECIES: &[Species] = &[
    ("spire", &[("pine_a", 5), ("pine_young", 3), ("pine_old", 2)], 5.0, (0.88, 1.12), Mat::Grass),
    ("fir", &[("pine_b", 6), ("pine_young", 3), ("pine_old", 1)], 5.0, (0.88, 1.12), Mat::Grass),
    ("upland", &[("pine_c", 5), ("pine_c_young", 3), ("pine_c_old", 2)], 6.0, (0.88, 1.12), Mat::Grass),
    ("snow", &[("pine_snow_a", 4), ("pine_snow_b", 3), ("pine_snow_young", 3)], 5.0, (0.88, 1.12), Mat::Snow),
    ("palm", &[("palm_a", 4), ("palm_b", 3), ("palm_young", 3)], 5.0, (0.88, 1.15), Mat::Sand),
    ("dead", &[("dead_tree", 5), ("dead_tree_b", 5)], 6.0, (0.85, 1.15), Mat::Grass),
];

/// Mip chain of a card, alpha rescaled so the tested coverage stays what it is at full size.
struct Card { mips: Vec<(usize, Vec<[f32; 4]>)> }
impl Card {
    fn new(m: Mat) -> Card {
        let b = pal_textures::paint(m); let n = (b.alb.len() as f32).sqrt() as usize; let cov = |v: &[[f32; 4]], k: f32| v.iter().filter(|p| p[3] * k >= 0.5).count() as f32 / v.len() as f32; let want = cov(&b.alb, 1.0); let mut mips = vec![(n, b.alb)];
        while mips.last().unwrap().0 > 4 { let (n, s) = mips.last().unwrap(); let h = n / 2; let mut o = vec![[0.0; 4]; h * h];
            for y in 0..h { for x in 0..h { let mut c = [0.0; 4]; let mut w = 0.0; for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let p = s[(y * 2 + dy) * n + x * 2 + dx]; let a = p[3] + 0.02; for k in 0..3 { c[k] += p[k] * a } c[3] += p[3] * 0.25; w += a } for k in &mut c[..3] { *k /= w } o[y * h + x] = c } } mips.push((h, o)); }
        for (_, v) in mips.iter_mut().skip(1) { let (mut a, mut b) = (0.2, 6.0); for _ in 0..14 { let m = (a + b) * 0.5; if cov(v, m) < want { a = m } else { b = m } } for p in v { p[3] *= (a + b) * 0.5 } }
        Card { mips }
    }
    fn at(&self, uv: Vec2, lod: f32) -> [f32; 4] { let (n, v) = &self.mips[(lod.max(0.0) as usize).min(self.mips.len() - 1)]; let q = uv.fract_gl() * *n as f32; v[(q.y as usize).min(n - 1) * n + (q.x as usize).min(n - 1)] }
}
struct Cards { leaves: Card, needles: Card }
impl Cards { fn get(&self, m: Mat) -> Option<&Card> { match m { Mat::Leaves => Some(&self.leaves), Mat::Needles => Some(&self.needles), _ => None } } }

fn lin(c: u8) -> f32 { let c = c as f32 / 255.0; if c < 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
fn tone(m: Mat, p: Vec3) -> Vec3 { let n = |f: f32, a: f32| 1.0 + a * fbm3(p * f, 3, 9); match m { Mat::Grass => vec3(0.165, 0.36, 0.055) * n(0.8, 0.35), Mat::Snow => vec3(0.80, 0.86, 0.93), Mat::Sand => vec3(0.70, 0.54, 0.30) * n(1.5, 0.12), Mat::Bark => Vec3::splat(0.70) * (1.0 + 0.5 * fbm3(p * vec3(9.0, 1.6, 9.0), 3, 4)), _ => Vec3::splat(0.9) } }
const AMB_SKY: Vec3 = vec3(0.67, 0.831, 1.126); const AMB_GND: Vec3 = vec3(0.46, 0.4255, 0.322); const SUN: Vec3 = vec3(2.85, 2.565, 2.109);
fn sun_dir() -> Vec3 { vec3(0.52, 0.58, 0.40).normalize() }
/// light.metal / common.metal `shade`, foliage and plain diffuse classes.
fn shade(fol: bool, mut alb: Vec3, mut ao: f32, n: Vec3, v: Vec3, sh: f32) -> Vec3 {
    let s = sun_dir(); let ndl = n.dot(s);
    if fol { let m = alb.max_element(); alb *= (m.max(0.004).powf(-0.34) * 0.60).min(3.2); ao = 0.42 + 0.58 * ao; let d = saturate((ndl + 0.45) / 1.45); let back = saturate((-v).dot((s + n * 0.35).normalize())).powi(3);
        let trans = alb * vec3(1.16, 1.12, 0.46) * (0.30 * saturate(-ndl * 0.6 + 0.45) + 0.75 * back) * sh * SUN; let mut amb = (AMB_GND * 1.15).lerp(AMB_SKY, n.y * 0.5 + 0.5) * lerp(0.62, 1.28, ao); amb += AMB_SKY * vec3(0.74, 0.95, 0.42) * 0.60 * (1.0 - 0.6 * saturate(n.y)); amb *= Vec3::ONE.lerp(vec3(1.22, 1.20, 1.62), 1.0 - sh);
        return alb * d * SUN * sh * lerp(0.62, 1.0, ao) + trans * lerp(0.35, 1.0, ao) + alb * amb }
    alb * (saturate(ndl) * SUN * sh + AMB_GND.lerp(AMB_SKY, n.y * 0.5 + 0.5) * ao)
}
fn aerial(c: Vec3, d: Vec3, dist: f32) -> Vec3 { let t = (-0.00094 * (dist - 60.0).max(0.0)).exp(); let f = vec3(0.40, 0.61, 0.82).lerp(vec3(0.52, 0.745, 0.89), (-d.y.abs() * 5.0).exp()) * 1.32 * 0.92; f * (1.0 - t) + c * t }
fn sky(d: Vec3) -> Vec3 { let y = d.y.max(0.0); let c = vec3(0.56, 0.77, 0.93).lerp(vec3(0.15, 0.43, 0.86), smoothstep(0.0, 0.26, y)); c.lerp(vec3(0.036, 0.205, 0.66), smoothstep(0.12, 0.95, y)) * 1.32 }
fn curve(x: Vec3) -> Vec3 { ((x * (2.43 * x + 0.055)) / (x * (2.36 * x + 0.60) + 0.125)).clamp(Vec3::ZERO, Vec3::ONE) }
fn film(c: Vec3) -> Vec3 { let c = c * 0.62; let p = c.max_element().max(1e-5); let tp = curve(Vec3::splat(p)).x; let b = (c / p * tp).lerp(Vec3::splat(tp), smoothstep(0.80, 1.0, tp) * 0.55); let t = b.lerp(curve(c), 0.62); let t = t.lerp(t * t * (3.0 - 2.0 * t), 0.14); t.powf(1.0 / 2.2) }

struct View { eye: Vec3, at: Vec3, /** radians per pixel */ ppr: f32, size: (usize, usize), ground: Option<Mat>, flat: bool }
fn raster(m: &MeshData, sp: &[Vec4], w: usize, h: usize, y0: usize, y1: usize, z: &mut [f32], cards: &Cards, persp: bool, mut f: impl FnMut(usize, [f32; 3], &[u32], Vec3)) {
    for tri in m.idx.chunks(3) { let c = [0, 1, 2].map(|k| sp[tri[k] as usize]); if c.iter().any(|c| c.w < 0.05) { continue }
        let s = c.map(|c| vec2((c.x / c.w * 0.5 + 0.5) * w as f32, (0.5 - c.y / c.w * 0.5) * h as f32)); let ar = (s[1] - s[0]).perp_dot(s[2] - s[0]); if ar.abs() < 1e-9 { continue }
        let card = cards.get(Mat::from_u8(m.verts[tri[0] as usize].mat)); if card.is_none() && persp && ar > 0.0 { continue }
        let (lo, hi) = (s[0].min(s[1]).min(s[2]), s[0].max(s[1]).max(s[2])); if hi.x < 0.0 || hi.y < y0 as f32 || lo.x >= w as f32 || lo.y >= y1 as f32 { continue }
        let uv = [0, 1, 2].map(|k| Vec2::from(m.verts[tri[k] as usize].uv)); let lod = card.map_or(0.0, |c| { let n = c.mips[0].0 as f32; 0.5 * ((uv[1] - uv[0]).perp_dot(uv[2] - uv[0]).abs() * n * n / ar.abs()).max(1e-6).log2() });
        for y in (lo.y.max(y0 as f32) as usize)..=(hi.y.min(y1 as f32 - 1.0) as usize) { for x in (lo.x.max(0.0) as usize)..=(hi.x.min(w as f32 - 1.0) as usize) {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5); let b0 = (s[1] - p).perp_dot(s[2] - p) / ar; let b1 = (s[2] - p).perp_dot(s[0] - p) / ar; let b2 = 1.0 - b0 - b1; if b0 < 0.0 || b1 < 0.0 || b2 < 0.0 { continue }
            let iw = b0 / c[0].w + b1 / c[1].w + b2 / c[2].w; let d = if persp { iw } else { 1.0 - (b0 * c[0].z + b1 * c[1].z + b2 * c[2].z) }; let i = (y - y0) * w + x; if d <= z[i] { continue }
            let b = [b0 / c[0].w / iw, b1 / c[1].w / iw, b2 / c[2].w / iw]; let mut t = Vec3::ONE; if let Some(c) = card { let a = c.at(uv[0] * b[0] + uv[1] * b[1] + uv[2] * b[2], lod); if a[3] < 0.5 { continue } t = vec3(a[0], a[1], a[2]) }
            z[i] = d; f(i, b, tri, t) } } }
}
struct Shot { img: Image, cov: Vec<f32>, lin: Vec<Vec3> }
fn render(m: &MeshData, v: &View, cards: &Cards) -> Shot {
    let mut all = m.clone(); let (lo, hi) = all.bounds(); let c = (lo + hi) * 0.5; let r = (hi - lo).length() * 0.55 + 0.5;
    if let Some(g) = v.ground { let mut o = MeshData::new(); let far = (v.eye - c).length().max(r) * 2.5; let n = 160u32; for j in 0..=n { for i in 0..=n { let q = |k: u32| { let t = k as f32 / n as f32 * 2.0 - 1.0; t * t.abs() * far }; o.verts.push(Vertex::new(vec3(c.x + q(i), 0.0, c.z + q(j)), Vec3::Y, Vec2::ZERO)) } } for j in 0..n { for i in 0..n { let a = j * (n + 1) + i; o.idx.extend([a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2]) } } all.append(&o.paint(g, [255; 3])); }
    let sun = sun_dir(); const SN: usize = 4096; let lp = Mat4::orthographic_rh(-r, r, -r, r, 0.0, r * 4.0) * Mat4::look_at_rh(c + sun * r * 2.0, c, Vec3::Y); let sp: Vec<Vec4> = m.verts.iter().map(|x| lp * x.p().extend(1.0)).collect(); let band = SN / 32;
    let sm: Vec<f32> = (0..32usize).into_par_iter().flat_map_iter(|b| { let mut z = vec![-9.0f32; SN * band]; raster(m, &sp, SN, SN, b * band, (b + 1) * band, &mut z, cards, false, |_, _, _, _| {}); z }).collect();
    let (w, h) = (v.size.0 * 2, v.size.1 * 2); let fov = 2.0 * (v.size.1 as f32 * 0.5 * v.ppr).atan(); let vm = Mat4::look_at_rh(v.eye, v.at, Vec3::Y); let vp = Mat4::perspective_infinite_rh(fov, w as f32 / h as f32, 0.05) * vm; let inv = vm.inverse(); let sp: Vec<Vec4> = all.verts.iter().map(|x| vp * x.p().extend(1.0)).collect(); let band = h.div_ceil(48); let own = m.verts.len() as u32;
    let bands: Vec<Vec<(Vec3, bool)>> = (0..h.div_ceil(band)).into_par_iter().map(|b| { let (y0, y1) = (b * band, ((b + 1) * band).min(h)); let mut z = vec![0.0; w * (y1 - y0).max(0)]; let k = v.ppr * 0.5;
        let mut col: Vec<(Vec3, bool)> = (0..z.len()).map(|i| { let d = inv.transform_vector3(vec3((i % w) as f32 + 0.5 - w as f32 * 0.5, h as f32 * 0.5 - (y0 + i / w) as f32 - 0.5, -1.0 / k)).normalize(); (sky(d), false) }).collect();
        raster(&all, &sp, w, h, y0, y1, &mut z, cards, true, |i, b, t, tx| { let q = [0, 1, 2].map(|k| &all.verts[t[k] as usize]); let l = |f: &dyn Fn(&Vertex) -> Vec3| f(q[0]) * b[0] + f(q[1]) * b[1] + f(q[2]) * b[2]; let p = l(&|v| v.p()); let n = l(&|v| v.n()).normalize_or(Vec3::Y); let mt = Mat::from_u8(q[0].mat); let fol = mt.info().flags & M_FOLIAGE != 0; let mine = t[0] < own; if v.flat { col[i] = (if mine { Vec3::splat(0.03) } else { sky(vec3(0.0, 0.05, 1.0)) }, mine); return }
            let alb = l(&|v| vec3(lin(v.col[0]), lin(v.col[1]), lin(v.col[2]))) * if cards.get(mt).is_some() { tx } else { tone(mt, p) }; let ao = l(&|v| Vec3::splat(v.col[3] as f32 / 255.0)).x; let u = lp.project_point3(p + if fol { sun * 0.10 } else { n * 0.03 + sun * 0.03 }); let (sx, sy) = (((u.x * 0.5 + 0.5) * SN as f32) as i32, ((0.5 - u.y * 0.5) * SN as f32) as i32); let mut lit = 0.0;
            for dy in -1..=1 { for dx in -1..=1 { let (x, y) = (sx + dx, sy + dy); if x < 0 || y < 0 || x >= SN as i32 || y >= SN as i32 || 1.0 - u.z >= sm[y as usize * SN + x as usize] - 0.0004 { lit += 1.0 / 9.0 } } }
            let e = v.eye - p; let d = e.length(); let c = shade(fol, alb, ao, n, e / d, lit); col[i] = (aerial(c, -e / d, d), mine) }); col }).collect();
    let mut img = Image::new(v.size.0 as u32, v.size.1 as u32); let mut cov = vec![0.0; v.size.0 * v.size.1]; let mut ln = vec![Vec3::ZERO; cov.len()];
    for y in 0..v.size.1 { for x in 0..v.size.0 { let i = y * v.size.0 + x; let mut c = Vec3::ZERO; for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let yy = y * 2 + dy; let q = bands[yy / band][(yy % band) * w + x * 2 + dx]; c += film(q.0) * 0.25; if q.1 { cov[i] += 0.25; ln[i] += film(q.0) * 0.25 } } let c = c * 255.0; img.px[i] = [c.x as u8, c.y as u8, c.z as u8, 255] } }
    Shot { img, cov, lin: ln }
}
fn up(m: &Image, k: u32) -> Image { let mut o = Image::new(m.w * k, m.h * k); for y in 0..o.h { for x in 0..o.w { o.px[(y * o.w + x) as usize] = m.px[(y / k * m.w + x / k) as usize] } } o }
fn grid(ims: &[Image], cols: u32, name: &str) { let (w, h) = (ims[0].w, ims[0].h); let mut o = Image::new(w * cols, h * (ims.len() as u32).div_ceil(cols)); for (i, m) in ims.iter().enumerate() { o.blit(m, i as u32 % cols * w, i as u32 / cols * h) } let p = format!("shots/pal_props/conifer_{name}.png"); o.save_png(&p).expect("write png"); println!("wrote {p}") }
/// CIE L*, a*, b* of a display colour.
fn lab(c: Vec3) -> Vec3 { let l = c.powf(2.2); let f = |t: f32| if t > 0.008856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 }; let (x, y, z) = (f((0.4124 * l.x + 0.3576 * l.y + 0.1805 * l.z) / 0.9505), f(0.2126 * l.x + 0.7152 * l.y + 0.0722 * l.z), f((0.0193 * l.x + 0.1192 * l.y + 0.9505 * l.z) / 1.089)); vec3(116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)) }

/// 2560 x 1664 at 55 degrees vertical.
const PPR: f32 = 0.000_625_7;
/// Ten trees: ages dealt by share, dart-thrown with the species spacing, yaw within the fan World uses.
fn grove(reg: &MeshRegistry, s: &Species, eye: Vec3, seed: u64) -> MeshData {
    let mut r = Rng::new(seed); let mut o = MeshData::new(); let sum: u32 = s.1.iter().map(|m| m.1).sum(); let mut deal: Vec<&str> = vec![]; for (n, k) in s.1 { for _ in 0..(k * 10 / sum) { deal.push(n) } } for i in (1..deal.len()).rev() { deal.swap(i, r.below(i + 1)) }
    let mut at: Vec<(Vec2, bool)> = vec![]; let mut rad = s.2 * 1.3; for n in deal { let y = n.contains("young"); let p = loop { let p = r.in_disc() * vec2(1.35, 0.9) * rad; let gap = |o: bool| s.2 * if y || o { 0.62 } else { 1.0 }; if at.iter().all(|q| q.0.distance(p) > gap(q.1)) { break p } rad *= 1.01 }; at.push((p, y));
        let a = reg.asset(reg.id(&format!("nature/{n}"))); let p = vec3(p.x, 0.0, p.y); let d = p.distance(eye); let l = a.lod_dist.iter().position(|q| d < *q).unwrap_or(a.lods.len() - 1); let k = r.range(s.3 .0, s.3 .1); let palm = n.contains("palm"); let yaw = if palm && r.chance(0.33) || n.contains("dead") { r.f() * 6.283 } else { r.range(-0.9, 0.9) }; o.append(&a.lods[l].clone().scaled(Vec3::splat(k)).ry(yaw).at(p)); }
    o
}
fn grove_view(reg: &MeshRegistry, s: &Species, dist: f32, seed: u64, zoom: f32, size: (usize, usize), flat: bool, cards: &Cards) -> Image {
    let dir = vec3(-0.42, 0.0, 0.91).normalize(); let front = grove(reg, s, dir * 1e4, seed).verts.iter().filter(|v| v.p().y < 0.3 && v.mat == Mat::Bark as u8).map(|v| v.p().dot(dir)).fold(-99.0, f32::max); let eye = dir * (dist + if dist < 50.0 { front.max(3.0) } else { 0.0 }) + Vec3::Y * if dist > 50.0 { 2.0 + dist * 0.04 } else { 1.75 };
    let m = grove(reg, s, eye, seed); let aim = if dist < 10.0 { 3.3 } else { 5.2 }; render(&m, &View { eye, at: vec3(0.0, aim, 0.0), ppr: PPR * zoom, size, ground: Some(s.4), flat }, cards).img
}
fn solo(m: &MeshData, like: &MeshData, back: bool, g: Mat, size: (usize, usize), h: f32, flat: bool, cards: &Cards) -> Shot { let (a, b) = like.bounds(); let c = vec3((a.x + b.x) * 0.5, h * 0.5, (a.z + b.z) * 0.5); let d = vec3(-0.42, 0.08, 0.91).normalize() * if back { vec3(-1.0, 1.0, -1.0) } else { Vec3::ONE }; let dist = 40.0; render(m, &View { eye: c + d * dist, at: c, ppr: h * 1.12 / size.1 as f32 / dist, size, ground: Some(g), flat }, cards) }

/// Snow field with a grove of ten, one portrait of each age (sunny, shaded, windward, lee side) and every LOD side by side.
fn scene(d: &std::path::Path, mut reg: MeshRegistry) -> std::io::Result<()> {
    std::fs::create_dir_all(d)?; const G: f32 = 60.0; let n = 513; let names = ["pine_snow_a", "pine_snow_b", "pine_snow_young"];
    let hf = phys::HeightField { n, spacing: 2.0, origin: vec2(-512.0, -512.0), h: (0..n * n).map(|k| G + 0.5 * (fbm2(vec2((k % n) as f32, (k / n) as f32) * 0.05, 3, 5) - 0.5)).collect() };
    for s in names { let l = reg.asset(reg.id(&format!("nature/{s}"))).lods.clone(); for (i, m) in l.into_iter().enumerate() { reg.add_lods(&format!("nature/dbg_{s}_{i}"), vec![(m, 2000.0)], vec![]); } }
    let mut objects = vec![]; let mut put = |n: &str, x: f32, z: f32, yaw: f32, s: f32| objects.push(WorldObject { mesh: reg.id(&format!("nature/{n}")), pos: vec3(x, G - 0.1, z), rot: Quat::from_rotation_y(yaw), scale: s, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: true });
    let mut r = Rng::new(23); for i in 0..10 { let a = i as f32 * 2.399963 + 0.7; let q = (i as f32 + 0.6).sqrt() * 3.6; put(names[[0, 1, 2, 0, 1, 0, 2, 1, 0, 2][i]], a.cos() * q * 1.35, a.sin() * q, r.range(-0.6, 0.6), r.range(0.9, 1.12)) }
    let mut cams = String::new(); let mut cam = |n: &str, e: [f32; 3], t: [f32; 3], f: f32| cams.push_str(&format!("snow_{n} {} {} {} {} {} {} {f}\n", e[0], G + e[1], e[2], t[0], G + t[1], t[2]));
    cam("030", [-9.0, 2.2, -36.0], [0.0, 4.4, 0.0], 40.0); cam("120", [20.0, 4.0, -128.0], [0.0, 5.0, 0.0], 14.0); cam("400", [0.0, 14.0, -400.0], [0.0, 5.0, 0.0], 8.0);
    for (j, (s, h)) in names.iter().zip([10.4f32, 7.2, 3.5]).enumerate() { let x = (j as f32 - 1.0) * 60.0; put(s, x, 150.0, 0.0, 1.0); let k = ["a", "b", "young"][j]; let y = (h * 0.42).min(3.4);
        for (v, dx, dz) in [("005n", 0.25f32, -0.97f32), ("005s", -0.2, 0.98), ("005w", -1.0, 0.0), ("005e", 1.0, 0.0)] { let q = 5.0 + if j < 2 { 2.2 } else { 0.0 }; cam(&format!("{k}_{v}"), [x + dx * q, 1.7, 150.0 + dz * q], [x + 0.2, y, 150.0], 58.0) }
        for i in 0..4 { put(&format!("dbg_{s}_{i}"), x + (1.5 - i as f32) * 9.0, 260.0, 0.0, 1.0) } cam(&format!("lods_{k}"), [x, 3.0, 215.0], [x, h * 0.5, 260.0], 26.0) }
    let c = n * n; let w = WorldData { terrain: Terrain { splat_a: vec![[0; 4]; c], splat_b: vec![[0, 255, 0, 0]; c], tint: vec![[128, 128, 128, 0]; c], hf }, objects, loot: vec![], pois: vec![], water: vec![], map: Image::new(8, 8), lobby: Vec3::ZERO };
    let hash = std::fs::read("crates/pal_props/src/nature_conifer.rs")?.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3)); let info = format!("{:08x} nature_conifer.rs, {} meshes, {} objects\n", hash as u32, reg.meshes.len(), w.objects.len());
    reg.save(&d.join("meshes.bin"))?; world_cache::save(&w, &reg, &d.join("world.bin"))?; std::fs::write(d.join("cams.txt"), cams)?; std::fs::write(d.join("info.txt"), &info)?;
    let m = pal_textures::flatten(&pal_textures::generate_set()); let mut o: Vec<u8> = [m.size, m.layers, m.mips].iter().flat_map(|v| v.to_le_bytes()).collect(); o.extend((m.albedo.len() as u64).to_le_bytes()); o.extend(&m.albedo); o.extend(&m.nrm); std::fs::write(d.join("mats.bin"), o)?; print!("scene {info}"); Ok(())
}
fn main() {
    let t = std::time::Instant::now(); let mut reg = MeshRegistry::new(); pal_props::nature::register(&mut reg); println!("nature register {:.2} s", t.elapsed().as_secs_f32()); let cards = Cards { leaves: Card::new(Mat::Leaves), needles: Card::new(Mat::Needles) };
    let args: Vec<String> = std::env::args().skip(1).collect(); let cmd = args.first().map_or("stats", |s| s.as_str()); let pick: Vec<&Species> = SPECIES.iter().filter(|s| args.len() < 2 || args[1..].iter().any(|a| a == s.0)).collect(); let get = |n: &str| reg.asset(reg.id(&format!("nature/{n}")));
    if cmd == "scene" { let d = args.get(1).map_or("shots/pal_props/conifer_scene", |s| s.as_str()); if let Err(e) = scene(std::path::Path::new(d), reg) { eprintln!("scene: {e}"); std::process::exit(1) } return }
    match cmd {
        "grove" => for s in pick { let sz = (1000usize, 660usize); let near = |d: f32, z: f32| grove_view(&reg, s, d, 11, z, sz, false, &cards); let far = |d: f32, k: u32| up(&grove_view(&reg, s, d, 11, 1.0, (sz.0 / k as usize, sz.1 / k as usize), false, &cards), k); grid(&[near(5.0, 2.4), near(30.0, 1.25), far(120.0, 2), far(400.0, 5)], 2, &format!("grove_{}", s.0)) },
        "ages" => for s in pick { let h = s.1.iter().map(|n| get(n.0).max.y).fold(0.0, f32::max) + 0.5; let mut ims = vec![]; for back in [false, true] { for n in s.1 { let m = &get(n.0).lods[0]; ims.push(solo(m, m, back, s.4, (560, 640), h, false, &cards).img) } } grid(&ims, s.1.len() as u32, &format!("ages_{}", s.0)) },
        "lods" => { let mut ims = vec![]; for n in &args[1..] { let a = get(n); for m in &a.lods { ims.push(solo(m, &a.lods[0], false, if n.contains("snow") { Mat::Snow } else { Mat::Grass }, (420, 460), a.max.y + 0.4, false, &cards).img) } } grid(&ims, 4, "lods") }
        "far" => { let mut ims = vec![]; for flat in [false, true] { for s in SPECIES { ims.push(up(&grove_view(&reg, s, 400.0, 11, 1.0, (120, 84), flat, &cards), 5)) } } let (a, b) = ims.split_at(6); grid(&[&a[..3], &b[..3], &a[3..], &b[3..]].concat(), 3, "far") }
        _ => { println!("{:<16} {:>22} {:>6} {:>5} {:>6} | outline overlap and mean colour error against LOD0 at the size each LOD is used", "mesh", "tris", "h", "minA", "minL"); let mut seen = vec![];
            for (n, g) in SPECIES.iter().flat_map(|s| s.1.iter().map(|n| (n.0, s.4))) { if seen.contains(&n) { continue } seen.push(n); let a = get(n); let v = || a.lods.iter().flat_map(|l| l.verts.iter()); let min_a = v().map(|v| v.col[3]).min().unwrap_or(0); let min_l = v().filter(|v| Mat::from_u8(v.mat).info().flags & M_FOLIAGE != 0).map(|v| lab(vec3(v.col[0] as f32, v.col[1] as f32, v.col[2] as f32) / 255.0).x).fold(100.0, f32::min);
                let mut o = format!("{:<16} {:>22} {:>6.1} {:>5.2} {:>6.0} |", n, a.lods.iter().map(|l| l.tris().to_string()).collect::<Vec<_>>().join("/"), a.max.y, min_a as f32 / 255.0, min_l);
                for i in 1..4 { let px = ((a.max.y * 1.12) / (a.lod_dist[i - 1] * PPR)).max(20.0) as usize; let h = a.max.y + 0.4; let (mut ov, mut e, mut dl) = (0.0, 0.0, 0.0); for back in [false, true] { let s = |k: usize| solo(&a.lods[k], &a.lods[0], back, g, (px, px), h, false, &cards); let (p, q) = (s(0), s(i)); let (mut mn, mut mx) = (0.0, 0.0); for (a, b) in p.cov.iter().zip(&q.cov) { mn += a.min(*b); mx += a.max(*b) } ov += mn / mx * 0.5; let mean = |s: &Shot| lab(s.lin.iter().copied().sum::<Vec3>() / s.cov.iter().sum::<f32>()); let d = mean(&q) - mean(&p); e += d.length() * 0.5; dl += d.x * 0.5 } o += &format!("  L{i} {:.2} dE {:.1} (dL {:+.1})", ov, e, dl) }
                let g2 = |back: bool| { let s = solo(&a.lods[0], &a.lods[0], back, g, (400, 400), a.max.y + 0.4, false, &cards); let m = s.lin.iter().copied().sum::<Vec3>() / s.cov.iter().sum::<f32>() * 255.0; let mut l: Vec<f32> = s.lin.iter().zip(&s.cov).filter(|x| *x.1 > 0.9).map(|x| lab(*x.0).x).collect(); l.sort_by(|a, b| a.total_cmp(b)); format!("#{:02X}{:02X}{:02X} medL {:.0} <12: {:.1}%", m.x as u8, m.y as u8, m.z as u8, l[l.len() / 2], l.iter().filter(|x| **x < 12.0).count() as f32 * 100.0 / l.len() as f32) };
                println!("{o}\n{:<16} sunny {}   shaded {}", n, g2(false), g2(true)) } }
    }
}
