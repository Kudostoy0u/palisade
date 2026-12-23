//! Look-dev viewer for the nature set. Unlike pal_preview it rasterises foliage with leaf / needle / frond shaped alpha,
//! does not flip bent normals, and lights foliage with wrap + transmission, so canopies read close to the GPU result.
//!   cargo run -p pal_props --example nature -- stats                     tri counts, LODs, collider fit
//!   ... -- sheet <out_name> <cols> <mesh>...     contact sheet, LOD0
//!   ... -- one <mesh>...                         2x2 turnaround each
//!   ... -- lods <out_name> <mesh>...             one row per mesh, LOD0..3 at the same size
//!   ... -- far <out_name> <mesh>...              each LOD shown at its real switch distance scale
//!   ... -- forest                                in-game style landscape view
//! PNGs go to shots/pal_props/nature_<out_name>.png
use pal_core::{material::*, math::*, mesh::*, *};
use rayon::prelude::*;

const TN: usize = 192;
pub struct Tex { a: Vec<f32>, s: Vec<f32> }
fn seg(p: Vec2, a: Vec2, b: Vec2) -> (f32, f32) { let ab = b - a; let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0); ((p - a - ab * t).length(), t) }
fn paint_tex(f: impl Fn(Vec2) -> Option<f32> + Sync) -> Tex {
    let px: Vec<Option<f32>> = (0..TN * TN).into_par_iter().map(|i| f(vec2((i % TN) as f32 + 0.5, (i / TN) as f32 + 0.5) / TN as f32)).collect();
    Tex { a: px.iter().map(|p| p.is_some() as u8 as f32).collect(), s: px.iter().map(|p| p.unwrap_or(1.0)).collect() }
}
fn textures() -> [Tex; 4] {
    let mut r = Rng::new(5);
    let leaves: Vec<(Vec2, Vec2, f32, f32)> = (0..46).map(|i| { let k = 1.0 - i as f32 / 46.0; let a = i as f32 * 2.399 + r.range(-0.3, 0.3); let c = vec2(a.cos(), a.sin()) * 0.33 * k.sqrt(); let b = a + r.range(-0.7, 0.7); let d = vec2(b.cos(), b.sin()); (vec2(0.5, 0.5) + c - d * 0.05, d * r.range(0.12, 0.17), r.range(0.045, 0.06), r.range(0.72, 1.08)) }).collect();
    let l = paint_tex(|p| { let mut o = None; for (c, d, w, s) in &leaves { let (dist, t) = seg(p, *c, *c + *d); let ww = w * (1.0 - (t * 2.0 - 0.8).powi(2) * 0.75).max(0.0); if dist < ww { o = Some(s * (0.82 + 0.25 * (dist / w)) * (0.85 + 0.2 * t)) } } o });
    let n = paint_tex(|p| { let v = 1.0 - p.y; if (p.x - 0.5).abs() < 0.012 * (1.1 - v) { return Some(0.55) } let mut o: Option<f32> = None;
        for i in 0..15 { let v0 = 0.02 + i as f32 * 0.062; let len = 0.5 * (1.0 - v0 * 0.86) * (0.55 + 0.45 * (v0 * 7.0).min(1.0)); for s in [-1.0f32, 1.0] { let a = vec2(0.5, 1.0 - v0); let b = a + vec2(s * 0.8, -0.5) * len; let (d, t) = seg(p, a, b); let w = 0.03 * (1.0 - t * 0.75) * (0.7 + 0.3 * ((t * 42.0).sin())); if d < w { o = Some(0.75 + 0.35 * t - d / w * 0.1) } } }
        let (d, _) = seg(p, vec2(0.5, 0.12), vec2(0.5, 0.0)); if d < 0.018 { o = Some(1.0) } o });
    let f = paint_tex(|p| { let mut o = None; for i in 0..11 { let k = i as f32 / 10.0 * 2.0 - 1.0; let h = 0.95 - k.abs() * 0.35 - (i % 3) as f32 * 0.06; let mut a = vec2(0.5 + k * 0.05, 1.0); for j in 1..=6 { let t = j as f32 / 6.0; let b = vec2(0.5 + k * (0.05 + 0.42 * t.powf(1.5)), 1.0 - h * (t - 0.18 * t * t * k.abs())); let (d, u) = seg(p, a, b); let q = (j as f32 - 1.0 + u) / 6.0; if d < 0.026 * (1.0 - q * 0.85) { o = Some(0.6 + 0.45 * q + (i % 2) as f32 * 0.08) } a = b; } } o });
    let fl = paint_tex(|p| { let mut o = None; for i in 0..9 { let k = i as f32 / 8.0 * 2.0 - 1.0; let top = vec2(0.5 + k * 0.38, 0.14 + 0.3 * ((i * 37 % 10) as f32 / 10.0)); let (d, _) = seg(p, vec2(0.5 + k * 0.1, 1.0), top); if d < 0.006 { o = Some(-1.0) } let q = p - top; let a = q.y.atan2(q.x); let r = q.length(); if r < 0.05 + 0.018 * (a * 5.0).cos() { o = Some(if r < 0.016 { 0.7 } else { 1.0 }) } } o });
    [l, n, f, fl]
}
fn tex_of(m: Mat) -> Option<usize> { match m { Mat::Leaves => Some(0), Mat::Needles => Some(1), Mat::Fern => Some(2), Mat::Flower => Some(3), _ => None } }
fn lin(c: u8) -> f32 { (c as f32 / 255.0).powf(2.2) }
fn tone(m: Mat, p: Vec3) -> Vec3 { use Mat::*; let n = |f: f32, a: f32| 1.0 + a * fbm3(p * f, 3, 9); match m {
    Grass => vec3(0.20, 0.39, 0.065) * n(3.0, 0.35), Rock => vec3(0.30, 0.275, 0.30) * n(2.5, 0.3), Snow => vec3(0.86, 0.91, 0.97), Sand => vec3(0.74, 0.58, 0.34) * n(3.0, 0.1), Dirt => vec3(0.3, 0.18, 0.09),
    Bark => Vec3::splat(0.8) * (1.0 + 0.45 * fbm3(p * vec3(9.0, 1.6, 9.0), 3, 4)), WoodRough | WoodPlanks => Vec3::splat(0.82), Leaves | Needles | Fern | Flower => Vec3::splat(0.86), _ => Vec3::splat(0.95) } }

pub struct View { eye: Vec3, at: Vec3, fov: f32, size: (usize, usize), ground: Option<(Mat, [u8; 3])>, haze: f32 }
fn raster(m: &MeshData, sp: &[Vec4], w: usize, h: usize, y0: usize, y1: usize, z: &mut [f32], tx: &[Tex; 4], persp: bool, mut f: impl FnMut(usize, [f32; 3], &[u32], f32)) {
    for tri in m.idx.chunks(3) { let c = [0, 1, 2].map(|k| sp[tri[k] as usize]); if c.iter().any(|c| c.w < 0.05) { continue }
        let s = c.map(|c| vec2((c.x / c.w * 0.5 + 0.5) * w as f32, (0.5 - c.y / c.w * 0.5) * h as f32)); let ar = (s[1] - s[0]).perp_dot(s[2] - s[0]); if ar.abs() < 1e-7 { continue }
        let v0 = &m.verts[tri[0] as usize]; let t = tex_of(Mat::from_u8(v0.mat)); if t.is_none() && persp && ar > 0.0 { continue }
        let (lo, hi) = (s[0].min(s[1]).min(s[2]), s[0].max(s[1]).max(s[2])); if hi.x < 0.0 || hi.y < y0 as f32 || lo.x >= w as f32 || lo.y >= y1 as f32 { continue }
        for y in (lo.y.max(y0 as f32) as usize)..=(hi.y.min(y1 as f32 - 1.0) as usize) { for x in (lo.x.max(0.0) as usize)..=(hi.x.min(w as f32 - 1.0) as usize) {
            let p = vec2(x as f32 + 0.5, y as f32 + 0.5); let b0 = (s[1] - p).perp_dot(s[2] - p) / ar; let b1 = (s[2] - p).perp_dot(s[0] - p) / ar; let b2 = 1.0 - b0 - b1; if b0 < 0.0 || b1 < 0.0 || b2 < 0.0 { continue }
            let iw = b0 / c[0].w + b1 / c[1].w + b2 / c[2].w; let d = if persp { iw } else { 1.0 - (b0 * c[0].z + b1 * c[1].z + b2 * c[2].z) }; let i = (y - y0) * w + x; if d <= z[i] { continue }
            let b = [b0 / c[0].w / iw, b1 / c[1].w / iw, b2 / c[2].w / iw]; let mut sh = 1.0;
            if let Some(t) = t { let uv = [0, 1, 2].map(|k| Vec2::from(m.verts[tri[k] as usize].uv)); let uv = uv[0] * b[0] + uv[1] * b[1] + uv[2] * b[2]; let q = ((uv.clamp(Vec2::ZERO, Vec2::splat(0.999))) * TN as f32).as_uvec2(); let j = q.y as usize * TN + q.x as usize; if tx[t].a[j] < 0.5 { continue } sh = tx[t].s[j] }
            z[i] = d; f(i, b, tri, sh) } } }
}
pub fn render(ms: &[MeshData], v: &View, tx: &[Tex; 4]) -> Image {
    let mut all = MeshData::new(); for m in ms { all.append(m); } let (lo, hi) = all.bounds();
    if let Some((mat, c)) = v.ground { let r = ((hi - lo).length() * 1.5).max(4.0); let (n, o) = (60u32, (lo + hi) * 0.5); let mut g = MeshData::new(); for j in 0..=n { for i in 0..=n { g.verts.push(Vertex::new(vec3(o.x + (i as f32 / n as f32 * 2.0 - 1.0) * r, 0.0, o.z + (j as f32 / n as f32 * 2.0 - 1.0) * r), Vec3::Y, Vec2::ZERO)) } } for j in 0..n { for i in 0..n { let a = j * (n + 1) + i; g.idx.extend([a, a + n + 1, a + 1, a + 1, a + n + 1, a + n + 2]) } } all.append(&g.paint(mat, c)); }
    let sun = vec3(-0.5, 0.75, -0.42).normalize(); let c = (lo + hi) * 0.5; let r = (hi - lo).length() * 0.55 + 0.1; const SN: usize = 2048;
    let lp = Mat4::orthographic_rh(-r, r, -r, r, 0.0, r * 4.0) * Mat4::look_at_rh(c + sun * r * 2.0, c, Vec3::Y); let sp: Vec<Vec4> = all.verts.iter().map(|x| lp * x.p().extend(1.0)).collect(); let mut sm = vec![-9.0f32; SN * SN]; raster(&all, &sp, SN, SN, 0, SN, &mut sm, tx, false, |_, _, _, _| {});
    let (w, h) = (v.size.0 * 2, v.size.1 * 2); let vp = Mat4::perspective_infinite_rh(v.fov.to_radians(), w as f32 / h as f32, 0.05) * Mat4::look_at_rh(v.eye, v.at, Vec3::Y); let sp: Vec<Vec4> = all.verts.iter().map(|x| vp * x.p().extend(1.0)).collect(); let band = h.div_ceil(24);
    let sky = |y: usize| vec3(0.10, 0.27, 0.74).lerp(vec3(0.52, 0.74, 0.90), (y as f32 / h as f32 * 1.5).min(1.0));
    let bands: Vec<Vec<Vec3>> = (0..h.div_ceil(band)).into_par_iter().map(|b| { let (y0, y1) = (b * band, ((b + 1) * band).min(h)); let mut z = vec![0.0; w * (y1 - y0)]; let mut col: Vec<Vec3> = (0..w * (y1 - y0)).map(|i| sky(y0 + i / w)).collect();
        raster(&all, &sp, w, h, y0, y1, &mut z, tx, true, |i, b, t, sh| { let q = [0, 1, 2].map(|k| &all.verts[t[k] as usize]); let l = |f: &dyn Fn(&Vertex) -> Vec3| f(q[0]) * b[0] + f(q[1]) * b[1] + f(q[2]) * b[2]; let p = l(&|v| v.p()); let n = l(&|v| v.n()).normalize_or(Vec3::Y); let m = Mat::from_u8(q[0].mat); let fol = m.info().flags & M_FOLIAGE != 0;
            let mut base = l(&|v| vec3(lin(v.col[0]), lin(v.col[1]), lin(v.col[2]))) * tone(m, p) * sh.abs(); if sh < 0.0 { base = vec3(0.08, 0.2, 0.03) } let ao = l(&|v| Vec3::splat(v.col[3] as f32 / 255.0)).x; let u = lp.project_point3(p + if fol { sun * 0.12 } else { n * r * 0.004 }); let (sx, sy) = (((u.x * 0.5 + 0.5) * SN as f32) as i32, ((0.5 - u.y * 0.5) * SN as f32) as i32); let mut lit = 0.0;
            for dy in -1..=1 { for dx in -1..=1 { let (x, y) = (sx + dx, sy + dy); if x < 0 || y < 0 || x >= SN as i32 || y >= SN as i32 || 1.0 - u.z >= sm[y as usize * SN + x as usize] - 0.0012 { lit += 1.0 / 9.0 } } }
            let nl = if fol { ((n.dot(sun) + 0.35) / 1.35).max(0.0) } else { n.dot(sun).max(0.0) }; let eye = (v.eye - p).normalize(); let tr = if fol { (-eye.dot(sun)).max(0.0).powi(3) * 0.8 * lit } else { 0.0 };
            let amb = vec3(0.40, 0.52, 0.74).lerp(vec3(0.26, 0.27, 0.17), 0.5 - n.y * 0.5) * ao * 0.95; let c = base * (vec3(1.0, 0.92, 0.76) * (nl * lit * 2.7 + tr) + amb); let d = (v.eye - p).length(); col[i] = c.lerp(vec3(0.52, 0.72, 0.88), 1.0 - (-d * v.haze).exp()); });
        col }).collect();
    let mut o = Image::new(v.size.0 as u32, v.size.1 as u32); for y in 0..v.size.1 { for x in 0..v.size.0 { let mut c = Vec3::ZERO; for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let yy = y * 2 + dy; let k = bands[yy / band][(yy % band) * w + x * 2 + dx] * 0.8; c += (k * (k * 2.51 + 0.03) / (k * (k * 2.43 + 0.59) + 0.14)).clamp(Vec3::ZERO, Vec3::ONE).powf(1.0 / 2.2) } let c = c * 63.75; o.px[y * v.size.0 + x] = [c.x as u8, c.y as u8, c.z as u8, 255] } } o
}
fn ground_for(n: &str) -> (Mat, [u8; 3]) { if n.contains("snow") { (Mat::Snow, [235, 240, 248]) } else if n.contains("palm") || n.contains("stack") { (Mat::Sand, [255; 3]) } else { (Mat::Grass, [255; 3]) } }
/// `like` supplies the framing bounds so LODs are comparable; `zoom` > 1 moves the camera away.
fn frame(m: &MeshData, like: &MeshData, name: &str, yaw: f32, pitch: f32, s: (usize, usize), dist: Option<f32>, tx: &[Tex; 4]) -> Image { let (a, b) = like.bounds(); let c = vec3((a.x + b.x) * 0.5, (a.y.max(-0.2) + b.y) * 0.5, (a.z + b.z) * 0.5); let r = (b - a).length() * 0.5; let d = vec3(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()); render(std::slice::from_ref(m), &View { eye: c + d * dist.unwrap_or(r * 3.1), at: c, fov: 35.0, size: s, ground: Some(ground_for(name)), haze: 0.0 }, tx) }
fn grid(ims: &[Image], cols: u32, path: &str) { if ims.is_empty() { return } let (w, h) = (ims[0].w, ims[0].h); let mut o = Image::new(w * cols, h * (ims.len() as u32).div_ceil(cols)); for (i, m) in ims.iter().enumerate() { o.blit(m, i as u32 % cols * w, i as u32 / cols * h) } o.save_png(path).unwrap(); println!("wrote {path}") }

fn main() {
    let t = std::time::Instant::now(); let mut reg = MeshRegistry::new(); pal_props::nature::register(&mut reg); println!("register: {:.2} s, {} meshes", t.elapsed().as_secs_f32(), reg.meshes.len());
    let args: Vec<String> = std::env::args().skip(1).collect(); let cmd = args.first().map_or("stats", |s| s.as_str()); let tx = textures(); let dir = "shots/pal_props/nature_"; let rest: Vec<&str> = args.iter().skip(1).map(|s| s.as_str()).collect();
    let get = |n: &str| reg.asset(reg.id(&format!("nature/{n}")));
    match cmd {
        "sheet" => { let cols: u32 = rest[1].parse().unwrap(); let ims: Vec<Image> = rest[2..].iter().map(|n| { let m = &get(n).lods[0]; frame(m, m, n, 0.55, 0.16, (480, 480), None, &tx) }).collect(); grid(&ims, cols, &format!("{dir}{}.png", rest[0])) }
        "one" => for n in &rest { let m = &get(n).lods[0]; let ims: Vec<Image> = [(0.6, 0.12), (2.2, 0.05), (3.9, 0.35), (0.3, -0.12)].iter().map(|(y, p)| frame(m, m, n, *y, *p, (760, 640), None, &tx)).collect(); grid(&ims, 2, &format!("{dir}one_{n}.png")) },
        "lods" | "far" => { let mut ims = vec![]; for n in &rest[1..] { let a = get(n); for i in 0..4 { let k = i.min(a.lods.len() - 1); let d = (cmd == "far" && k > 0).then(|| a.lod_dist[k - 1]); ims.push(frame(&a.lods[k], &a.lods[0], n, 0.55, 0.1, (400, 400), d, &tx)) } } grid(&ims, 4, &format!("{dir}{}.png", rest[0])) }
        "forest" => { let mut r = Rng::new(3); let mut ms = vec![]; let names = ["oak_a", "oak_b", "oak_c", "birch_a", "birch_b", "maple_b", "pine_a", "pine_b", "pine_c", "bush_a", "bush_b", "rock_m_a", "rock_l_a", "fern_a", "flowers_a", "log_a", "bush_c", "maple_a", "stump_a", "rock_s_a", "grass_tuft_a", "flowers_b", "rock_m_b"]; let eye = vec3(0.0, 2.6, 0.0);
            for i in 0..420 { let z = -7.0 - 150.0 * (i as f32 / 420.0).powf(1.3); let x = r.range(-1.0, 1.0) * (6.0 - z * 0.55); let n = if i < 70 { names[9 + r.below(14)] } else { names[r.below(12)] }; if x.abs() < 3.5 && z > -40.0 && !n.contains("flower") && !n.contains("tuft") { continue } let a = get(n); let p = vec3(x, 0.0, z); let d = p.distance(eye); if let Some(l) = a.lod_dist.iter().position(|q| d < *q) { ms.push(a.lods[l].clone().scaled(Vec3::splat(r.range(0.85, 1.15))).ry(r.f() * 6.28).at(p)) } }
            ms.push(get("cliff_b").lods[1].clone().at(vec3(-26.0, 0.0, -62.0))); println!("forest tris {}", ms.iter().map(|m| m.tris()).sum::<usize>());
            render(&ms, &View { eye, at: vec3(0.0, 3.6, -20.0), fov: 55.0, size: (1500, 850), ground: Some((Mat::Grass, [255; 3])), haze: 0.0035 }, &tx).save_png(format!("{dir}forest.png")).unwrap() }
        _ => stats(&reg),
    }
}
fn stats(reg: &MeshRegistry) {
    println!("{:<14} {:>28} {:>24}  shapes  bounds", "mesh", "tris per lod", "lod dist"); let mut fit = vec![];
    for a in &reg.meshes { let s = |v: Vec<String>| v.join("/"); println!("{:<14} {:>28} {:>24}  {:>2}  {:.1} x {:.1} x {:.1}", a.name.trim_start_matches("nature/"), s(a.lods.iter().map(|l| l.tris().to_string()).collect()), s(a.lod_dist.iter().map(|d| format!("{d:.0}")).collect()), a.shapes.len(), a.max.x - a.min.x, a.max.y, a.max.z - a.min.z);
        if ["rock", "cliff", "arch", "stack", "log", "stump"].iter().any(|k| a.name.contains(k)) { fit.push(a) } }
    println!("collider fit, |render hit - collider hit| in metres over random down + inward rays");
    for a in fit { let bvh = TriBvh::new(&a.lods[0]); let mut r = Rng::new(1); let (lo, hi) = (a.min.max(vec3(-1e9, 0.0, -1e9)), a.max); let (mut e, mut down, mut miss, mut n) = (vec![], vec![], 0, 0);
        for i in 0..3000 { let t = vec3(r.range(lo.x, hi.x), r.range(lo.y, hi.y), r.range(lo.z, hi.z)); let d = if i % 2 == 0 { -Vec3::Y } else { let a = r.f() * 6.283; vec3(a.cos(), -0.1, a.sin()).normalize() }; let o = t - d * 40.0; let h = bvh.hit(o, d, 80.0).filter(|h| (o + d * *h).y > 0.05); let c = a.shapes.iter().filter_map(|s| phys::ray_shape(s, o, d, 80.0)).map(|x| x.0).min_by(|a, b| a.total_cmp(b)).filter(|h| (o + d * *h).y > 0.05); match (h, c) { (Some(h), Some(c)) => { n += 1; e.push((h - c).abs()); if i % 2 == 0 { down.push((h - c).abs()) } } (None, None) => {} _ => { n += 1; miss += 1 } } }
        e.sort_by(|a, b| a.total_cmp(b)); let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len().max(1) as f32; println!("  {:<22} mean {:.3} p90 {:.3} down-mean {:.3} miss {:.1}%", a.name, mean(&e), e.get(e.len() * 9 / 10).copied().unwrap_or(0.0), mean(&down), miss as f32 * 100.0 / n.max(1) as f32) }
}
