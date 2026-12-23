//! Private viewer for the cliff family: an assembled group in context, lit with the engine's own sun, sky, bounce and tone curve
//! (constants copied from pal_render common.metal / post.metal) and the real material textures, so colour and shade can be measured.
//!   cargo run --release -p pal_props --example nature_rock_group -- group            5 m, 30 m, 120 m, from the side, from above
//!   ... -- one <mesh>...                2x2 turnaround each       ... -- lods <out> <mesh>...    one row per mesh
//! PNGs: shots/pal_props/rock_*.png. Prints lit / shaded L* of rock and turf against the ground.
#[path = "../../pal_app/src/world_cache.rs"] #[allow(dead_code)] mod world_cache;
#[allow(dead_code)] mod paths { pub fn write_atomic(p: &std::path::Path, d: &[u8]) -> std::io::Result<()> { std::fs::write(p, d) } } // world_cache.rs expects it at the crate root
use pal_core::{glam::Vec3Swizzles, material::*, math::*, mesh::*, *};
use rayon::prelude::*;

struct Tex { l: Vec<Vec<[f32; 4]>>, n: Vec<Vec<[u8; 4]>>, s: usize }
fn dec(c: f32) -> f32 { if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
fn tex(m: Mat) -> Tex { let (a, n) = pal_textures::mip_chain(pal_textures::paint(m)); let s = a[0].len().isqrt(); Tex { l: a.into_iter().map(|l| l.into_iter().map(|p| { let f = |i: usize| p[i] as f32 / 255.0; [dec(f(0)), dec(f(1)), dec(f(2)), f(3)] }).collect()).collect(), n, s } }
impl Tex { fn at(&self, uv: Vec2, lod: usize, clamp: bool) -> ([f32; 4], [u8; 4]) { let k = lod.min(self.l.len() - 1); let s = (self.s >> k).max(1); let f = |v: f32| if clamp { (v.clamp(0.0, 0.9999) * s as f32) as usize } else { (v.rem_euclid(1.0) * s as f32) as usize % s }; let i = f(uv.y) * s + f(uv.x); (self.l[k][i], self.n[k][i]) } }

const SUN_COL: Vec3 = vec3(1.0 * 2.85, 0.90 * 2.85, 0.74 * 2.85);
const SKY: Vec3 = vec3(0.50 * 1.34, 0.62 * 1.34, 0.84 * 1.34);
const GND: Vec3 = vec3(0.40 * 1.15, 0.37 * 1.15, 0.28 * 1.15);
fn luma(c: Vec3) -> f32 { c.dot(vec3(0.2126, 0.7152, 0.0722)) }
/// common.metal `shade`, diffuse part, class 0 (solid) and 1 (foliage).
fn shade(alb: Vec3, n: Vec3, v: Vec3, sun: Vec3, sh: f32, ao: f32, fol: bool) -> Vec3 {
    let ndl = n.dot(sun);
    if fol { let w = saturate((ndl + 0.45) / 1.45); let back = saturate((-v).dot((sun + n * 0.35).normalize())).powi(3); let tr = alb * vec3(1.16, 1.12, 0.46) * (0.30 * saturate(-ndl * 0.6 + 0.45) + 0.75 * back) * sh * SUN_COL * 0.5;
        let mut amb = (GND * 1.15).lerp(SKY, n.y * 0.5 + 0.5) * lerp(0.62, 1.28, ao); amb += SKY * vec3(0.74, 0.95, 0.42) * 0.60 * (1.0 - 0.6 * saturate(n.y)); amb *= Vec3::ONE.lerp(vec3(1.22, 1.20, 1.62), 1.0 - sh); return alb * w * SUN_COL * sh * lerp(0.62, 1.0, ao) + tr * lerp(0.35, 1.0, ao) + alb * amb }
    let up = smoothstep(0.0, 1.0, n.y * 0.5 + 0.5); let mut amb = GND.lerp(SKY, up) + SUN_COL * 0.055 * saturate(n.dot(vec3(-sun.x, 0.25, -sun.z))); amb *= Vec3::ONE.lerp(vec3(1.18, 1.16, 1.52), 1.0 - sh); alb * saturate(ndl) * SUN_COL * sh + alb * amb * ao
}
fn post(c: Vec3) -> Vec3 { let c = c * 0.62; let cu = |x: f32| saturate((x * (2.43 * x + 0.055)) / (x * (2.36 * x + 0.60) + 0.125)); let p = c.max_element().max(1e-5); let a = vec3(cu(c.x), cu(c.y), cu(c.z)); let tp = cu(p); let b = (c / p * tp).lerp(Vec3::splat(tp), smoothstep(0.80, 1.0, tp) * 0.55); let t = b.lerp(a, 0.62); let t = Vec3::splat(luma(t)).lerp(t, 0.96).clamp(Vec3::ZERO, Vec3::ONE); t.lerp(t * t * (Vec3::splat(3.0) - 2.0 * t), 0.14) }
fn enc(c: f32) -> f32 { if c < 0.0031308 { c * 12.92 } else { 1.055 * c.powf(1.0 / 2.4) - 0.055 } }
fn lstar(c: Vec3) -> f32 { let y = luma(c); if y > 0.008856 { 116.0 * y.cbrt() - 16.0 } else { 903.3 * y } }
/// Terrain grass tone (common.metal `grass_tone`), noise replaced by our own.
fn grass_tone(p: Vec2) -> Vec3 { let n = |f: f32, s: u32| saturate(noise2(p * f, s) * 0.5 + 0.5); let (a, b, m) = (n(0.05, 71), n(0.014, 72), n(0.19, 73)); let dry = smoothstep(0.52, 0.72, b * 0.65 + m * 0.35); let cool = smoothstep(0.46, 0.26, b); vec3(0.56 + 0.22 * a, 0.70 + 0.16 * a, 0.40 + 0.18 * a) * (0.90 + 0.20 * m) * Vec3::ONE.lerp(vec3(1.30, 1.04, 0.90), dry * 0.55) * Vec3::ONE.lerp(vec3(0.78, 0.92, 1.10), cool * 0.8) }

struct Cam { eye: Vec3, at: Vec3, fov: f32, size: (usize, usize) }
struct Scene { all: MeshData, terrain_from: usize, tx: Vec<Option<Tex>>, open: bool }
#[allow(clippy::too_many_arguments)]
fn raster(m: &MeshData, sp: &[Vec4], w: usize, h: usize, y0: usize, y1: usize, persp: bool, tx: &[Option<Tex>], z: &mut [f32], mut f: impl FnMut(usize, [f32; 3], usize, Vec2, [f32; 4], [u8; 4])) {
    for (ti, tri) in m.idx.chunks(3).enumerate() { let c = [0, 1, 2].map(|k| sp[tri[k] as usize]); if c.iter().any(|c| c.w < 0.05) { continue }
        let s = c.map(|c| vec2((c.x / c.w * 0.5 + 0.5) * w as f32, (0.5 - c.y / c.w * 0.5) * h as f32)); let ar = (s[1] - s[0]).perp_dot(s[2] - s[0]); if ar.abs() < 1e-7 { continue }
        let v = [0, 1, 2].map(|k| &m.verts[tri[k] as usize]); let mat = Mat::from_u8(v[0].mat); let cut = mat.info().flags & M_CUTOUT != 0; if !cut && persp && ar > 0.0 { continue }
        let (lo, hi) = (s[0].min(s[1]).min(s[2]), s[0].max(s[1]).max(s[2])); if hi.x < 0.0 || hi.y < y0 as f32 || lo.x >= w as f32 || lo.y >= y1 as f32 { continue }
        let uv = v.map(|v| Vec2::from(v.uv)); let t = tx[mat as usize].as_ref(); let lod = t.map_or(0, |t| { let a = (uv[1] - uv[0]).perp_dot(uv[2] - uv[0]).abs() * (t.s * t.s) as f32; ((a / ar.abs()).max(1.0).log2() * 0.5 + 0.2) as usize });
        for y in (lo.y.max(y0 as f32) as usize)..=(hi.y.min(y1 as f32 - 1.0) as usize) { for x in (lo.x.max(0.0) as usize)..=(hi.x.min(w as f32 - 1.0) as usize) {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5); let b0 = (s[1] - p).perp_dot(s[2] - p) / ar; let b1 = (s[2] - p).perp_dot(s[0] - p) / ar; let b2 = 1.0 - b0 - b1; if b0 < 0.0 || b1 < 0.0 || b2 < 0.0 { continue }
            let iw = b0 / c[0].w + b1 / c[1].w + b2 / c[2].w; let d = if persp { iw } else { 1.0 - (b0 * c[0].z + b1 * c[1].z + b2 * c[2].z) }; let i = (y - y0) * w + x; if d <= z[i] { continue }
            let b = [b0 / c[0].w / iw, b1 / c[1].w / iw, b2 / c[2].w / iw]; let q = uv[0] * b[0] + uv[1] * b[1] + uv[2] * b[2]; let (a, n) = if persp || cut { t.map_or(([1.0; 4], [128, 128, 200, 255]), |t| t.at(q, lod, cut)) } else { ([1.0; 4], [0; 4]) }; if cut && a[3] < 0.5 { continue }
            z[i] = d; f(i, b, ti, q, a, n) } } }
}
impl Scene {
    fn new(ms: Vec<MeshData>, ground: MeshData) -> Self { let mut all = MeshData::new(); for m in &ms { all.append(m); } let terrain_from = all.idx.len() / 3; all.append(&ground); let mut tx: Vec<Option<Tex>> = MATS.iter().map(|_| None).collect(); for m in [Mat::Rock, Mat::Grass, Mat::Fern, Mat::Snow, Mat::Sand, Mat::Dirt] { tx[m as usize] = Some(tex(m)) } Scene { all, terrain_from, tx, open: std::env::var_os("ROCK_OPEN").is_some() } }
    /// Image plus statistics: L* of (rock lit, rock shaded, turf lit, ground lit).
    fn shoot(&self, c: &Cam, sun: Vec3) -> (Image, [f32; 4]) {
        let all = &self.all; let (lo, hi) = all.verts.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |a, v| (a.0.min(v.p()), a.1.max(v.p()))); let mid = c.at.clamp(lo, hi); let r = 26.0f32.min((hi - lo).length() * 0.6); const SN: usize = 4096;
        let lp = Mat4::orthographic_rh(-r, r, -r, r, 0.0, 160.0) * Mat4::look_at_rh(mid + sun * 80.0, mid, Vec3::Y); let sp: Vec<Vec4> = all.verts.iter().map(|x| lp * x.p().extend(1.0)).collect(); let bh = SN / 32; let sm: Vec<f32> = (0..32).into_par_iter().flat_map_iter(|b| { let mut z = vec![-9.0f32; SN * bh]; raster(all, &sp, SN, SN, b * bh, (b + 1) * bh, false, &self.tx, &mut z, |_, _, _, _, _, _| {}); z }).collect();
        let (w, h) = (c.size.0 * 2, c.size.1 * 2); let vp = Mat4::perspective_infinite_rh(c.fov.to_radians(), w as f32 / h as f32, 0.05) * Mat4::look_at_rh(c.eye, c.at, Vec3::Y); let sp: Vec<Vec4> = all.verts.iter().map(|x| vp * x.p().extend(1.0)).collect(); let band = h.div_ceil(48); let hz = vec3(0.50, 0.70, 0.86) * 1.2;
        type Px = (Vec3, u8);
        let bands: Vec<Vec<Px>> = (0..h.div_ceil(band)).into_par_iter().map(|b| { let (y0, y1) = (b * band, ((b + 1) * band).min(h)); let mut z = vec![0.0; w * (y1 - y0)]; let mut col: Vec<Px> = (0..w * (y1 - y0)).map(|i| (vec3(0.16, 0.36, 0.80).lerp(hz, ((y0 + i / w) as f32 / h as f32 * 1.6).min(1.0)), 0)).collect();
            raster(all, &sp, w, h, y0, y1, true, &self.tx, &mut z, |i, b, ti, uv, a, nt| { let t = &all.idx[ti * 3..ti * 3 + 3]; let q = [0, 1, 2].map(|k| &all.verts[t[k] as usize]); let l = |f: &dyn Fn(&Vertex) -> Vec3| f(q[0]) * b[0] + f(q[1]) * b[1] + f(q[2]) * b[2]; let p = l(&|v| v.p()); let mut n = l(&|v| v.n()).normalize_or(Vec3::Y); let m = Mat::from_u8(q[0].mat); let fol = m.info().flags & M_FOLIAGE != 0; let ground = ti >= self.terrain_from;
                let mut alb = vec3(a[0], a[1], a[2]) * l(&|v| Vec3::from([0, 1, 2].map(|k| dec(v.col[k] as f32 / 255.0)))); if ground && m == Mat::Grass { alb *= grass_tone(p.xz()) }
                let mut ao = l(&|v| Vec3::splat(if self.open { 1.0 } else { v.col[3] as f32 / 255.0 })).x * lerp(0.35, 1.0, nt[3] as f32 / 255.0); if fol { alb *= (alb.max_element().max(0.004).powf(-0.34) * 0.60).min(3.2); ao = 0.42 + 0.58 * ao } else { let (e1, e2) = (q[1].p() - q[0].p(), q[2].p() - q[0].p()); let (d1, d2) = (Vec2::from(q[1].uv) - Vec2::from(q[0].uv), Vec2::from(q[2].uv) - Vec2::from(q[0].uv)); let dt = d1.perp_dot(d2); if dt.abs() > 1e-9 { let tu = ((e1 * d2.y - e2 * d1.y) / dt).normalize_or_zero(); let tv = ((e2 * d1.x - e1 * d2.x) / dt).normalize_or_zero(); let tn = vec2(nt[0] as f32, nt[1] as f32) / 127.5 - 1.0; n = (n + tu * tn.x - tv * tn.y).normalize_or(n) } } let _ = uv;
                let g = l(&|v| v.n()).normalize_or(Vec3::Y); let u = lp.project_point3(p + if fol { sun * 0.10 } else { g * 0.05 + sun * 0.02 }); let (sx, sy) = (((u.x * 0.5 + 0.5) * SN as f32) as i32, ((0.5 - u.y * 0.5) * SN as f32) as i32); let mut sh = 0.0; for dy in -1..=1 { for dx in -1..=1 { let (x, y) = (sx + dx, sy + dy); if x < 0 || y < 0 || x >= SN as i32 || y >= SN as i32 || 1.0 - u.z >= sm[y as usize * SN + x as usize] - 0.0004 { sh += 1.0 / 9.0 } } }
                let v = (c.eye - p).normalize(); let o = shade(alb, n, v, sun, sh, ao, fol); let d = (c.eye - p).length(); let t = (-0.00094 * (d - 60.0).max(0.0)).exp(); let lit = sh > 0.9 && g.dot(sun) > 0.35; let dark = sh * saturate(g.dot(sun)) < 0.05;
                col[i] = (o * t + hz * (1.0 - t), if ground { if m == Mat::Grass && lit { 4 } else { 0 } } else if m == Mat::Rock { if lit { 1 } else if dark { 2 } else { 0 } } else if m == Mat::Grass && lit && g.y > 0.7 { 3 } else { 0 }) });
            col }).collect();
        let mut o = Image::new(c.size.0 as u32, c.size.1 as u32); let mut st = [(0.0f64, 0usize); 4]; for y in 0..c.size.1 { for x in 0..c.size.0 { let mut s = Vec3::ZERO; let mut cls = [0u8; 4]; for (k, (dx, dy)) in [(0, 0), (1, 0), (0, 1), (1, 1)].iter().enumerate() { let yy = y * 2 + dy; let q = bands[yy / band][(yy % band) * w + x * 2 + dx]; s += post(q.0); cls[k] = q.1 } let s = s * 0.25; if cls[0] > 0 && cls.iter().all(|c| *c == cls[0]) { let e = &mut st[cls[0] as usize - 1]; e.0 += lstar(s) as f64; e.1 += 1 } o.px[y * c.size.0 + x] = [(enc(s.x) * 255.0 + 0.5) as u8, (enc(s.y) * 255.0 + 0.5) as u8, (enc(s.z) * 255.0 + 0.5) as u8, 255] } }
        (o, st.map(|s| (s.0 / s.1.max(1) as f64) as f32))
    }
}
/// Height field: flat meadow in front, a bank rising behind the wall line, a plateau on top.
fn terrain(h: &dyn Fn(Vec2) -> f32, half: f32, n: u32) -> MeshData { let mut g = MeshData::new(); let at = |i: u32, j: u32| { let f = |k: u32| { let t = k as f32 / n as f32 * 2.0 - 1.0; t.signum() * t.abs().powf(2.2) * half }; vec2(f(i), f(j)) }; for j in 0..=n { for i in 0..=n { let p = at(i, j); let mut v = Vertex::new(vec3(p.x, h(p), p.y), Vec3::Y, p / 4.0); v.mat = Mat::Grass as u8; v.col = [255; 4]; g.verts.push(v) } } for j in 0..n { for i in 0..n { let a = j * (n + 1) + i; g.idx.extend([a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2]) } } let v = g.smooth_normals(80.0); v.map(|v| { v.mat = Mat::Grass as u8 }) }
fn grid(ims: &[Image], cols: u32, path: &str) { if ims.is_empty() { return } let (w, h) = (ims[0].w, ims[0].h); let mut o = Image::new(w * cols, h * (ims.len() as u32).div_ceil(cols)); for (i, m) in ims.iter().enumerate() { o.blit(m, i as u32 % cols * w, i as u32 / cols * h) } match o.save_png(path) { Ok(_) => println!("wrote {path}"), Err(e) => eprintln!("{path}: {e}") } }

fn main() {
    let mut reg = MeshRegistry::new(); pal_props::nature::register(&mut reg); let args: Vec<String> = std::env::args().skip(1).collect(); let cmd = args.first().map_or("group", |s| s.as_str()); let dir = "shots/pal_props/rock_"; let rest: Vec<&str> = args.iter().skip(1).map(|s| s.as_str()).collect();
    let get = |n: &str| reg.asset(reg.get(&format!("nature/{n}")).unwrap_or_else(|| panic!("no mesh nature/{n}")));
    let framed = |m: &MeshData, like: &MeshData, yaw: f32, pitch: f32, size: (usize, usize)| { let (a, b) = like.bounds(); let c = vec3((a.x + b.x) * 0.5, (a.y.max(-0.1) + b.y) * 0.5, (a.z + b.z) * 0.5); let r = (b - a).length() * 0.5; let d = vec3(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()); let s = Scene::new(vec![m.clone()], terrain(&|_| 0.0, r * 6.0 + 4.0, 40)); s.shoot(&Cam { eye: c + d * r * 3.0, at: c, fov: 35.0, size }, vec3(-0.62, 0.58, -0.30).normalize()).0 };
    match cmd {
        // foot of each module from player height, 4 m away
        "foot" => { let ims: Vec<Image> = rest[1..].iter().map(|n| { let m = get(n).lods[0].clone(); let s = Scene::new(vec![m], terrain(&|_| 0.0, 40.0, 40)); s.shoot(&Cam { eye: vec3(1.5, 1.7, -7.5), at: vec3(-0.5, 1.6, 0.0), fov: 75.0, size: (800, 500) }, vec3(-0.62, 0.58, -0.30).normalize()).0 }).collect(); grid(&ims, 2, &format!("{dir}{}.png", rest[0])) }
        "turf" => for (n, a) in reg.meshes.iter().filter_map(|a| a.name.strip_prefix("nature/").map(|n| (n, a))).filter(|(n, _)| ["cliff", "arch", "sea_", "rock_l", "rock_s_", "rock_m_"].iter().any(|p| n.starts_with(p))) { let m = &a.lods[0]; let (mut up, mut g, mut all) = (0.0, 0.0, 0.0); for t in m.idx.chunks(3) { let v = [0, 1, 2].map(|k| &m.verts[t[k] as usize]); if v[0].p().y < 0.3 || v[0].mat == Mat::Fern as u8 { continue } let c = (v[1].p() - v[0].p()).cross(v[2].p() - v[0].p()); let a = c.length(); all += a; let gr = v[0].mat == Mat::Grass as u8; if c.y > 0.6 * a { up += a; if gr { g += a } } } let (lo, hi) = m.bounds(); println!("wrote turf {n:14} {:.0} % of up-facing, {:.0} % of all surface; size {:.2} x {:.2} x {:.2}", 100.0 * g / up, 100.0 * g / all, hi.x - lo.x, hi.y, hi.z - lo.z) },
        "one" => for n in &rest { let m = &get(n).lods[0]; let ims: Vec<Image> = [(0.6, 0.12), (-0.7, 0.06), (3.7, 0.30), (0.1, 0.02)].iter().map(|(y, p)| framed(m, m, *y, *p, (800, 640))).collect(); grid(&ims, 2, &format!("{dir}one_{n}.png")) },
        "sheet" => { let ims: Vec<Image> = rest[1..].iter().map(|n| { let m = &get(n).lods[0]; framed(m, m, 0.45, 0.14, (640, 480)) }).collect(); grid(&ims, 3, &format!("{dir}{}.png", rest[0])) }
        "lods" => { let mut ims = vec![]; for n in &rest[1..] { let a = get(n); for i in 0..4 { ims.push(framed(&a.lods[i.min(a.lods.len() - 1)], &a.lods[0], 0.5, 0.10, (440, 380))) } } grid(&ims, 4, &format!("{dir}{}.png", rest[0])) }
        "scene" => if let Err(e) = scene(&reg) { eprintln!("scene: {e}") },
        _ => group(&reg, dir),
    }
}
/// (mesh, x, z, yaw in degrees, scale, sink)
const GROUP: &[(&str, f32, f32, f32, f32, f32)] = &[("cliff_end_a", -23.5, 1.4, 178.0, 1.0, 0.3), ("cliff_wall_b", -16.0, 0.6, 6.0, 1.0, 0.2), ("cliff_wall_a", -7.6, 0.0, -4.0, 1.0, 0.2), ("cliff_tall_a", 0.6, 0.9, 3.0, 0.72, 1.0), ("cliff_wall_b", 8.6, 0.4, -7.0, 0.95, 0.1), ("cliff_wall_a", 16.4, 1.2, 5.0, 0.92, 0.0), ("cliff_end_a", 24.0, 1.8, -5.0, 0.95, 0.2), ("cliff_low_a", 12.2, -3.4, 12.0, 0.9, 0.2),
    ("rubble_a", -11.6, -3.1, 0.0, 1.0, 0.0), ("rubble_b", -2.6, -3.4, 8.0, 1.0, 0.0), ("rubble_a", 6.0, -3.0, 176.0, 0.9, 0.0), ("rubble_c", 18.8, -4.0, 40.0, 1.0, 0.0), ("rock_m_a", -6.4, -6.6, 30.0, 1.0, 0.1), ("rock_s_a", 3.4, -6.2, 100.0, 1.2, 0.05)];
/// Ground of the group: meadow, a bank behind the wall line, plateau.
fn hill(p: Vec2) -> f32 { let t = p.y - crest(p.x); let top = 8.0 + 0.7 * noise2(vec2(p.x * 0.06, 9.0), 6) - 7.4 * smoothstep(20.0, 36.0, p.x.abs()); top * smoothstep(-0.4, 2.2, t) + 0.35 * noise2(p * 0.05, 7) * smoothstep(6.0, 14.0, p.y.abs()) + 0.02 * t.max(0.0) }
fn crest(x: f32) -> f32 { 0.9 + 1.0 * noise2(vec2(x * 0.09, 3.0), 5) }
const VIEWS: &[(&str, Vec3, Vec3, f32)] = &[("near", vec3(-6.0, 1.7, -7.6), vec3(-2.0, 3.6, 0.0), 65.0), ("mid", vec3(-14.0, 3.2, -30.0), vec3(1.0, 4.2, 0.0), 52.0), ("far", vec3(-40.0, 14.0, -116.0), vec3(0.0, 4.0, 0.0), 26.0), ("shade", vec3(26.0, 2.4, -15.0), vec3(4.0, 4.0, 0.5), 60.0), ("top", vec3(-11.0, 11.4, 6.0), vec3(1.0, 6.4, -1.5), 65.0)];
/// (mesh, position, yaw in degrees, scale) of everything in the group.
fn places() -> Vec<(&'static str, Vec3, f32, f32)> {
    let h = hill; let mut o: Vec<(&str, Vec3, f32, f32)> = GROUP.iter().map(|(n, x, z, yaw, s, sink)| (*n, vec3(*x, h(vec2(*x, *z - 4.0)).min(0.4) - sink, *z), *yaw, *s)).collect();
    let mut r = Rng::new(9); let mut x = -20.0; while x < 21.0 { let long = r.chance(0.6); let z = crest(x) + 1.9; o.push((if long { "grass_lip_a" } else { "grass_lip_b" }, vec3(x, h(vec2(x, z)) + 0.02, z), r.range(-8.0, 8.0), 1.0)); x += if long { 3.4 } else { 2.1 } }
    let mut x = -21.0; while x < 22.0 { let z = -2.3 - r.range(0.0, 1.0); o.push(("grass_lip_b", vec3(x, h(vec2(x, z)) + 0.02, z), r.range(-14.0, 14.0), r.range(0.8, 1.1))); x += r.range(2.4, 4.6) }
    for _ in 0..1500 { let p = vec2(r.range(-26.0, 26.0), if r.chance(0.7) { r.range(-15.0, -2.5) } else { r.range(4.0, 9.0) }); o.push(("grass_tuft_a", vec3(p.x, h(p), p.y), r.range(0.0, 360.0), r.range(0.5, 0.9))) } o
}
fn group(reg: &MeshRegistry, dir: &str) {
    let all = places(); let build = |eye: Vec3| { let mut ms = vec![]; let mut tris = 0; for (n, p, yaw, s) in &all { let Some(i) = reg.get(&format!("nature/{n}")) else { continue }; let a = reg.asset(i); if let Some(l) = a.lod_dist.iter().position(|d| eye.distance(*p) < *d) { let m = a.lods[l].clone().scaled(Vec3::splat(*s)).ry(yaw.to_radians()).at(*p); tris += m.tris(); ms.push(m) } } (ms, tris) };
    let sun = vec3(-0.62, 0.58, -0.30).normalize();
    for (n, eye, at, fov) in VIEWS { let (ms, tris) = build(*eye); let s = Scene::new(ms, terrain(&hill, 170.0, 260)); let sun = if *n == "shade" { vec3(-0.62, sun.y, 0.30).normalize() } else { sun }; let (im, l) = s.shoot(&Cam { eye: *eye, at: *at, fov: *fov, size: (1600, 900) }, sun); let path = format!("{dir}group_{n}.png"); if let Err(e) = im.save_png(&path) { eprintln!("{path}: {e}") }
        println!("{path}: {tris} tris, L* rock lit {:.1} shaded {:.1} ratio {:.2}, turf {:.1} ground {:.1}", l[0], l[1], l[1] / l[0].max(1.0), l[2], l[3]) }
}
/// The same group for the real renderer, twice: one wall in the shade, one turned to the sun 200 m away. Materials come from the nature_engine baker. Then on the Mac:
/// `ln -f shots/pal_props/nature_scene/mats.bin shots/pal_props/rock_scene/`
/// `tools/mac.sh run -p pal_render --example view -- shots/pal_props/rock_scene shots/pal_props/rock_engine 1600x1000 0.67`
fn scene(reg: &MeshRegistry) -> std::io::Result<()> {
    const G: f32 = 9.0; let d = std::path::Path::new("shots/pal_props/rock_scene"); std::fs::create_dir_all(d)?; let flip = |p: Vec3| vec3(-p.x, p.y, -200.0 - p.z);
    let n = 1025; let at = |k: usize| vec2((k % n) as f32, (k / n) as f32) * 2.0 - 1024.0; let h = (0..n * n).map(|k| { let p = at(k); G + if p.y > -100.0 { hill(p) } else { hill(vec2(-p.x, -200.0 - p.y)) } * smoothstep(180.0, 90.0, p.x.abs()) * smoothstep(100.0, 60.0, (p.y + 100.0).abs() - 100.0) }).collect(); let hf = phys::HeightField { n, spacing: 2.0, origin: vec2(-1024.0, -1024.0), h };
    let tint = |k: usize| { let t = (128.0 * (1.0 + fbm2(at(k) * 0.02, 3, 77) * 0.2)) as u8; [t, t, t, 190] }; let q = |yaw: f32| Quat::from_rotation_y(yaw.to_radians());
    let objects = places().into_iter().filter_map(|(m, p, yaw, s)| reg.get(&format!("nature/{m}")).map(|i| (i, p, yaw, s))).flat_map(|(mesh, p, yaw, scale)| [(p, yaw), (flip(p), yaw + 180.0)].map(|(p, y)| WorldObject { mesh, pos: p + Vec3::Y * G, rot: q(y), scale, tint: [255; 4], harvest: None, surface: Surface::Rock, solid: true })).collect();
    let mut cams = String::new(); for (n, e, t, fov) in VIEWS { for (k, e, t) in [("dark", *e, *t), ("sun", flip(*e), flip(*t))] { cams += &format!("{n}_{k} {} {} {} {} {} {} {fov}\n", e.x, e.y + G, e.z, t.x, t.y + G, t.z) } }
    let w = WorldData { terrain: Terrain { splat_a: vec![[225, 30, 0, 0]; n * n], splat_b: vec![[0; 4]; n * n], tint: (0..n * n).map(tint).collect(), hf }, objects, loot: vec![], pois: vec![], water: vec![], map: Image::new(8, 8), lobby: Vec3::ZERO };
    let hash = std::fs::read("crates/pal_props/src/nature_rock.rs")?.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3)); reg.save(&d.join("meshes.bin"))?; world_cache::save(&w, reg, &d.join("world.bin"))?; std::fs::write(d.join("cams.txt"), cams)?; std::fs::write(d.join("info.txt"), format!("{:08x} rock sources\n", hash as u32))?;
    println!("wrote {}", d.display()); Ok(())
}
