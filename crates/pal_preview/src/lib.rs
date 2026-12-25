//! Offline CPU rasteriser so asset authors can LOOK at their work without the Metal renderer.
//! Uses vertex colour, a rough per-material tone, sun + shadow map, sky ambient and baked AO.
//!
//! **Start with** [`Shot`] (camera and size), [`render`], [`sheet`] (several pictures on one page).
//!
//! **Not here:** anything the game uses while it runs, and judgement of light or material: that needs the real renderer.
use pal_core::*;
use pal_core::material::*;
use rayon::prelude::*;

pub struct Shot { pub eye: Vec3, pub target: Vec3, pub fov_deg: f32, pub size: (u32, u32), pub ground: bool, pub transparent: bool }
impl Default for Shot { fn default() -> Self { Shot { eye: vec3(3.0, 2.0, 4.0), target: vec3(0., 1., 0.), fov_deg: 35.0, size: (900, 700), ground: true, transparent: false } } }

fn lin(c: u8) -> f32 { (c as f32 / 255.0).powf(2.2) }
fn mat_tone(m: Mat) -> Vec3 { use Mat::*; let h = |r: f32, g: f32, b: f32| vec3(r, g, b); match m { Grass => h(0.17, 0.36, 0.07), Meadow => h(0.38, 0.38, 0.1), Dirt => h(0.3, 0.18, 0.09), Sand => h(0.72, 0.58, 0.35), Rock => h(0.36, 0.34, 0.32), Snow => h(0.88, 0.92, 0.97), Gravel => h(0.4, 0.37, 0.33), Asphalt => h(0.11, 0.115, 0.13), Farmland => h(0.26, 0.15, 0.07), Brick => h(0.48, 0.17, 0.1), StoneBlock => h(0.45, 0.43, 0.4), Hay => h(0.74, 0.54, 0.18), BuildWood => h(0.56, 0.36, 0.17), BuildBrick => h(0.5, 0.24, 0.17), BuildMetal => h(0.42, 0.47, 0.52), _ => Vec3::ONE } }

struct Target { w: usize, h: usize, z: Vec<f32>, c: Vec<Vec3>, hit: Vec<bool> }

fn raster(m: &MeshData, vp: Mat4, t: &mut Target, y0: usize, y1: usize, mut f: impl FnMut(usize, [f32; 3], &[u32]) -> Option<Vec3>, depth_only: bool) {
    let sp: Vec<Vec4> = m.verts.iter().map(|v| vp * v.p().extend(1.0)).collect(); let (w, h) = (t.w as f32, t.h as f32);
    for tri in m.idx.chunks(3) { let c = [sp[tri[0] as usize], sp[tri[1] as usize], sp[tri[2] as usize]]; if c.iter().any(|c| c.w < 0.02) { continue }
        let s = c.map(|c| vec2((c.x / c.w * 0.5 + 0.5) * w, (0.5 - c.y / c.w * 0.5) * h)); let ar = (s[1] - s[0]).perp_dot(s[2] - s[0]); if ar.abs() < 1e-6 { continue }
        let (lo, hi) = (s[0].min(s[1]).min(s[2]), s[0].max(s[1]).max(s[2])); let (xa, xb) = (lo.x.max(0.0) as usize, (hi.x.min(w - 1.0)).max(0.0) as usize); let (ya, yb) = ((lo.y.max(0.0) as usize).max(y0), ((hi.y.min(h - 1.0)).max(0.0) as usize).min(y1.wrapping_sub(1)));
        for y in ya..=yb { if y >= y1 { break } for x in xa..=xb { let p = vec2(x as f32 + 0.5, y as f32 + 0.5); let b0 = (s[1] - p).perp_dot(s[2] - p) / ar; let b1 = (s[2] - p).perp_dot(s[0] - p) / ar; let b2 = 1.0 - b0 - b1; if b0 < 0.0 || b1 < 0.0 || b2 < 0.0 { continue }
            let iw = b0 / c[0].w + b1 / c[1].w + b2 / c[2].w; let i = (y - y0) * t.w + x; let depth = if depth_only { -(b0 * c[0].z + b1 * c[1].z + b2 * c[2].z) } else { iw }; if depth <= t.z[i] { continue }
            if depth_only { t.z[i] = depth; continue } let b = [b0 / c[0].w / iw, b1 / c[1].w / iw, b2 / c[2].w / iw]; if let Some(col) = f(i, b, tri) { t.z[i] = depth; t.c[i] = col; t.hit[i] = true } } } }
}

/// Render meshes (already placed; use `.at()/.rot()`) to an image with 2x supersampling.
pub fn render(meshes: &[MeshData], s: &Shot) -> Image {
    let mut all = MeshData::new(); for m in meshes { let mut m = m.clone(); m.skin.clear(); all.append(&m); }
    if s.ground { let c = ((s.target.x / 0.5).round() * 0.5, (s.target.z / 0.5).round() * 0.5); let k = ((s.eye - s.target).length() * 0.12).clamp(0.05, 4.0); let mut g = MeshData::new();
        for j in 0..=80u32 { for i in 0..=80u32 { g.verts.push(Vertex::new(vec3(c.0 + (i as f32 - 40.0) * k, -0.002, c.1 + (j as f32 - 40.0) * k), Vec3::Y, Vec2::ZERO)) } }
        for j in 0..80u32 { for i in 0..80u32 { let a = j * 81 + i; g.idx.extend([a, a + 81, a + 1, a + 1, a + 81, a + 82]) } } all.append(&g.paint(Mat::Flat, [150, 160, 140])); }
    let sun = vec3(0.45, 0.8, 0.4).normalize(); let (lo, hi) = meshes.iter().fold((Vec3::splat(1e9), Vec3::splat(-1e9)), |a, m| { let b = m.bounds(); (a.0.min(b.0), a.1.max(b.1)) }); let c = (lo + hi) * 0.5; let r = ((hi - lo).length() * 0.6).max(0.05);
    let lv = Mat4::look_at_rh(c + sun * r * 2.0, c, Vec3::Y); let lp = Mat4::orthographic_rh(-r, r, -r, r, 0.0, r * 4.0) * lv; const SN: usize = 1536; let mut sh = Target { w: SN, h: SN, z: vec![-9.0; SN * SN], c: vec![], hit: vec![] }; raster(&all, lp, &mut sh, 0, SN, |_, _, _| None, true);
    let (w, h) = (s.size.0 as usize * 2, s.size.1 as usize * 2); let vp = Mat4::perspective_infinite_rh(s.fov_deg.to_radians(), w as f32 / h as f32, 0.02) * Mat4::look_at_rh(s.eye, s.target, Vec3::Y);
    let band = h.div_ceil(rayon::current_num_threads() * 2); let bands: Vec<Target> = (0..h.div_ceil(band)).into_par_iter().map(|b| { let (y0, y1) = (b * band, ((b + 1) * band).min(h)); let n = w * (y1 - y0); let mut t = Target { w, h, z: vec![0.0; n], c: vec![Vec3::ZERO; n], hit: vec![false; n] };
        raster(&all, vp, &mut t, y0, y1, |_, b, tri| { let v = [&all.verts[tri[0] as usize], &all.verts[tri[1] as usize], &all.verts[tri[2] as usize]]; let l = |f: &dyn Fn(&Vertex) -> Vec3| f(v[0]) * b[0] + f(v[1]) * b[1] + f(v[2]) * b[2]; let p = l(&|v| v.p()); let mut n = l(&|v| v.n()).normalize_or(Vec3::Y); let m = Mat::from_u8(v[0].mat); let fl = m.info().flags; let uv = l(&|v| vec3(v.uv[0], v.uv[1], 0.0));
            if fl & M_CUTOUT != 0 { let q = vec2(uv.x - 0.5, uv.y - 0.5); let a = q.y.atan2(q.x); if q.length() > 0.42 + 0.07 * (a * 9.0).sin() { return None } } let toeye = (s.eye - p).normalize(); if n.dot(toeye) < 0.0 && fl & M_CUTOUT != 0 { n = -n }
            let ao = l(&|v| Vec3::splat(v.col[3] as f32 / 255.0)).x; let base = l(&|v| vec3(lin(v.col[0]), lin(v.col[1]), lin(v.col[2]))) * mat_tone(m); let q = lp.project_point3(p + n * r * 0.006); let (sx, sy) = (((q.x * 0.5 + 0.5) * SN as f32) as i32, ((0.5 - q.y * 0.5) * SN as f32) as i32); let mut lit = 0.0; for dy in -1..=1 { for dx in -1..=1 { let (x, y) = (sx + dx, sy + dy); if x < 0 || y < 0 || x >= SN as i32 || y >= SN as i32 || -q.z >= sh.z[y as usize * SN + x as usize] - 0.0015 { lit += 1.0 / 9.0 } } }
            let nl = n.dot(sun).max(0.0) * lit; let sky = vec3(0.42, 0.52, 0.68).lerp(vec3(0.3, 0.27, 0.22), 0.5 - n.y * 0.5) * ao; let hv = (sun + toeye).normalize(); let me = m.info().metallic; let gloss = match m { Mat::GunMetal | Mat::MetalBare | Mat::Plastic | Mat::Glass | Mat::MetalPainted => 0.5, _ => 0.06 }; let spec = n.dot(hv).max(0.0).powf(50.0) * gloss * lit + me * (toeye.reflect(n).y * -0.5 + 0.5) * 0.25; let em = v[0].emis as f32 / 255.0 * 8.0;
            Some(base * (nl * 2.4 * vec3(1.0, 0.95, 0.84) + sky + em) + Vec3::splat(spec)) }, false); t }).collect();
    let mut out = Image::new(s.size.0, s.size.1); let get = |x: usize, y: usize| { let b = &bands[y / band]; let i = (y % band) * w + x; (b.c[i], b.hit[i]) };
    for y in 0..s.size.1 as usize { for x in 0..s.size.0 as usize { let mut c = Vec3::ZERO; let mut a = 0.0; for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let (q, hit) = get(x * 2 + dx, y * 2 + dy); if hit { let q = q * 0.85; let q = (q * (q * 2.51 + 0.03) / (q * (q * 2.43 + 0.59) + 0.14)).clamp(Vec3::ZERO, Vec3::ONE).powf(1.0 / 2.2); c += q; a += 1.0 } else if !s.transparent { c += vec3(0.62, 0.78, 0.92).lerp(vec3(0.86, 0.91, 0.94), y as f32 / s.size.1 as f32); a += 1.0 } } let q = if a > 0.0 { c / a * 255.0 } else { Vec3::ZERO }; out.px[y * out.w as usize + x] = [q.x as u8, q.y as u8, q.z as u8, (a * 63.75) as u8] } }
    out
}
/// Four views (3/4 front, side, back 3/4, top-ish) auto-framed on the mesh, tiled 2x2. The go-to check for a single asset.
pub fn turnaround(m: &MeshData, path: &str) { let (a, b) = m.bounds(); let c = (a + b) * 0.5; let r = (b - a).length() * 0.5; let mut o = Image::new(1600, 1200);
    for (i, (yaw, pitch)) in [(0.6f32, 0.25f32), (1.57, 0.1), (3.7, 0.3), (0.3, 1.0)].iter().enumerate() { let d = vec3(-yaw.sin() * pitch.cos(), pitch.sin(), -yaw.cos() * pitch.cos()); let im = render(std::slice::from_ref(m), &Shot { eye: c + d * r * 3.6, target: c, fov_deg: 34.0, size: (800, 600), ground: a.y > -0.05, transparent: false }); o.blit(&im, (i as u32 % 2) * 800, (i as u32 / 2) * 600) } o.save_png(path).unwrap(); }
/// Contact sheet of many meshes, each auto-framed, `cols` per row.
pub fn sheet(ms: &[&MeshData], cols: u32, path: &str) { let s = 320; let rows = (ms.len() as u32).div_ceil(cols); let mut o = Image::new(cols * s, rows * s); let ims: Vec<Image> = ms.par_iter().map(|m| { let (a, b) = m.bounds(); let c = (a + b) * 0.5; let r = (b - a).length() * 0.5; render(std::slice::from_ref(*m), &Shot { eye: c + vec3(-0.6, 0.45, -0.8).normalize() * r * 3.6, target: c, fov_deg: 34.0, size: (s, s), ground: a.y > -0.05, transparent: false }) }).collect(); for (i, im) in ims.iter().enumerate() { o.blit(im, i as u32 % cols * s, i as u32 / cols * s) } o.save_png(path).unwrap(); }
