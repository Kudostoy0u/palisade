//! CPU look at a baked asset: textures, normal map, sun with soft shadow, sky, GGX. Close to the engine, not equal to it; the engine decides.
use crate::Baked;
use glam::*;
use pal_core::hero;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::Image;
use rayon::prelude::*;

pub struct View { pub eye: Vec3, pub at: Vec3, pub fov: f32, pub w: u32, pub h: u32, /// sun direction (towards the sun), zero = open shade
    pub sun: Vec3, pub way: usize, /// 0 lit, 1 normal, 2 plain clay (forms only), 3 painted colour times baked occlusion, unlit
    pub mode: u32 }
impl View { pub fn new(eye: Vec3, at: Vec3, fov: f32, w: u32, h: u32) -> Self { View { eye, at, fov, w, h, sun: vec3(0.45, 0.72, -0.53), way: 0, mode: 0 } } }
fn tex(im: &Image, u: Vec2) -> Vec4 { let q = u * vec2(im.w as f32, im.h as f32) - 0.5; let b = q.floor(); let f = q - b; let g = |x: i32, y: i32| { let p = im.px[(y.clamp(0, im.h as i32 - 1) as usize) * im.w as usize + x.clamp(0, im.w as i32 - 1) as usize]; vec4(p[0] as f32, p[1] as f32, p[2] as f32, p[3] as f32) / 255.0 }; let (x, y) = (b.x as i32, b.y as i32); g(x, y).lerp(g(x + 1, y), f.x).lerp(g(x, y + 1).lerp(g(x + 1, y + 1), f.x), f.y) }
/// Box-filtered lookup over roughly one pixel footprint.
fn tex_a(im: &Image, u: Vec2, r: f32) -> Vec4 { let n = ((r * im.w as f32).ceil() as i32).clamp(1, 6); let mut s = Vec4::ZERO; for j in 0..n { for i in 0..n { s += tex(im, u + (vec2(i as f32 + 0.5, j as f32 + 0.5) / n as f32 - 0.5) * r) } } s / (n * n) as f32 }
pub fn render(b: &Baked, v: &View) -> Image {
    let m = &b.mesh; let bvh = TriBvh::new(m); let f = (v.at - v.eye).normalize_or(Vec3::NEG_Z); let rt = f.cross(Vec3::Y).normalize_or(Vec3::X); let up = rt.cross(f); let k = (v.fov.to_radians() * 0.5).tan(); let far = v.eye.distance(v.at) * 4.0 + 5.0; let (lo, _) = m.bounds(); let sun = v.sun.normalize_or_zero(); let ss = 2u32;
    let sky = |d: Vec3| vec3(0.30, 0.42, 0.62).lerp(vec3(0.62, 0.70, 0.80), saturate(1.0 - d.y)) * lerp(0.55, 1.0, smoothstep(-0.35, 0.35, d.y));
    let shade = |o: Vec3, d: Vec3, rng: f32| -> Vec3 {
        let Some((t, tr)) = bvh.hit_tri(o, d, far) else { if d.y < -1e-3 { let t = (lo.y - o.y) / d.y; if t > 0.0 && t < far { let p = o + d * t; let s = if sun != Vec3::ZERO && bvh.hit(p + Vec3::Y * 1e-3, sun, 5.0).is_none() { 1.0 } else { 0.0 }; return vec3(0.26, 0.27, 0.24) * (0.5 + 1.2 * s) } } return vec3(0.42, 0.50, 0.58) };
        let c = crate::bake::tri_of(m, tr).map(|i| m.verts[i as usize]); let p = o + d * t; let (a, e1, e2) = (c[0].p(), c[1].p() - c[0].p(), c[2].p() - c[0].p()); let g = e1.cross(e2); let l = g.length_squared().max(1e-20); let y = (p - a).cross(e2).dot(g) / l; let z = e1.cross(p - a).dot(g) / l; let w = [1.0 - y - z, y, z]; let mut uv = Vec2::ZERO; let (mut n, mut tn) = (Vec3::ZERO, Vec3::ZERO); for i in 0..3 { uv += Vec2::from(c[i].uv) * w[i]; let (a, b) = hero::decode(c[i].nrm); n += a * w[i]; tn += b * w[i] }
        let ua = (Vec2::from(c[1].uv) - Vec2::from(c[0].uv)).perp_dot(Vec2::from(c[2].uv) - Vec2::from(c[0].uv)).abs(); let r = (ua / l.sqrt()).sqrt() * t * k * 2.0 / (v.h * ss) as f32;
        let q = tex_a(&b.normal, uv, r); let q = vec3(q.x * 2.0 - 1.0, q.y * 2.0 - 1.0, q.z * 2.0 - 1.0); let q = vec3(q.x, q.y, (1.0 - q.x * q.x - q.y * q.y).max(0.0).sqrt()); let bt = n.cross(tn); let nn = (tn * q.x + bt * q.y + n * q.z).normalize_or(n); if v.mode == 1 { return (nn * 0.5 + 0.5).powf(2.2) }
        let al = tex_a(&b.albedo[v.way.min(b.albedo.len() - 1)], uv, r); let or = tex_a(&b.orm, uv, r); if v.mode == 3 { return (al.truncate() * or.x).powf(2.2) } let (al, rough, metal) = if v.mode == 2 { (Vec3::splat(0.55), 0.8, 0.0) } else { (al.truncate().powf(2.2), or.y, or.z) };
        let e = -d; let nv = nn.dot(e).max(0.02); let f0 = Vec3::splat(0.04).lerp(al, metal); let dif = al * (1.0 - metal); let mut o = dif * sky(nn) * or.x * 0.95 + dif * vec3(0.20, 0.17, 0.12) * saturate(-nn.y * 0.5 + 0.5) * or.x; let rf = d - nn * 2.0 * d.dot(nn); let fr = f0 + (Vec3::splat(1.0 - rough).max(f0) - f0) * (1.0 - nv).powi(5); let env = sky(rf).lerp(sky(nn), rough); o += env * fr * or.x * (1.0 - rough * 0.55) * 1.2;
        if sun != Vec3::ZERO { let nl = nn.dot(sun); if nl > 0.0 && n.dot(sun) > -0.1 { let (a, b) = hero::basis(sun); let j = Vec2::from_angle(rng * 6.283) * 0.012; let s = (sun + a * j.x + b * j.y).normalize(); let lit = if bvh.hit(p + n.normalize_or(nn) * 0.0015 + sun * 0.001, s, 4.0).is_some() { 0.0 } else { 1.0 }; if lit > 0.0 { let h = (e + sun).normalize_or(nn); let a2 = (rough * rough).powi(2).max(1e-4); let nh = nn.dot(h).max(0.0); let dd = a2 / (std::f32::consts::PI * (nh * nh * (a2 - 1.0) + 1.0).powi(2)); let kk = (rough + 1.0).powi(2) / 8.0; let gg = 1.0 / ((nl * (1.0 - kk) + kk) * (nv * (1.0 - kk) + kk) * 4.0); let fh = f0 + (Vec3::ONE - f0) * (1.0 - e.dot(h).max(0.0)).powi(5); o += (dif / std::f32::consts::PI * (Vec3::ONE - fh) + fh * dd * gg) * nl * vec3(1.0, 0.92, 0.78) * 4.2 * or.x.sqrt() } } }
        o };
    let mut im = Image::new(v.w, v.h); let asp = v.w as f32 / v.h as f32;
    im.px.par_iter_mut().enumerate().for_each(|(i, px)| { let (x, y) = (i as u32 % v.w, i as u32 / v.w); let mut s = Vec3::ZERO; for j in 0..ss { for a in 0..ss { let q = vec2((x as f32 + (a as f32 + 0.5) / ss as f32) / v.w as f32 * 2.0 - 1.0, 1.0 - (y as f32 + (j as f32 + 0.5) / ss as f32) / v.h as f32 * 2.0); s += shade(v.eye, (f + rt * q.x * k * asp + up * q.y * k).normalize(), hash2(i as i32, (j * 2 + a) as i32, 1)) } } let c = s / (ss * ss) as f32; let c = c * (c * 0.35 + 1.0) / (c * 0.55 + 1.0); let c = c.max(Vec3::ZERO).powf(1.0 / 2.2) * 255.0; *px = [c.x.min(255.0) as u8, c.y.min(255.0) as u8, c.z.min(255.0) as u8, 255] });
    im
}
/// Side-by-side sheet.
pub fn row(ims: &[Image]) -> Image { let w = ims.iter().map(|i| i.w).sum(); let h = ims.iter().map(|i| i.h).max().unwrap_or(1); let mut o = Image::new(w, h); let mut x = 0; for i in ims { o.blit(i, x, 0); x += i.w } o }
/// Half-size copy for texture sheets.
pub fn half(i: &Image) -> Image { let mut o = Image::new(i.w / 2, i.h / 2); for y in 0..o.h { for x in 0..o.w { let g = |a: u32, b: u32| i.px[((y * 2 + b) * i.w + x * 2 + a) as usize]; let p = [g(0, 0), g(1, 0), g(0, 1), g(1, 1)]; o.px[(y * o.w + x) as usize] = std::array::from_fn(|k| (p.iter().map(|q| q[k] as u32).sum::<u32>() / 4) as u8) } } o }

/// Angle in degrees between the final shading normals on both sides of chart borders inside one part: (median, 95th percentile, worst, where the worst is).
/// Anything above a few degrees shows as a hard-edged patch of light in the game.
pub fn seam_jump(b: &Baked) -> (f32, f32, f32, Vec3) {
    let m = &b.mesh; let k = |v: &Vertex| (v.pos.map(|x| (x * 20000.0).round() as i32), v.mat); let mut e: std::collections::HashMap<_, Vec<(u32, u32)>> = Default::default();
    for t in m.idx.chunks_exact(3) { for i in 0..3 { let (a, c) = (t[i], t[(i + 1) % 3]); let (ka, kc) = (k(&m.verts[a as usize]), k(&m.verts[c as usize])); if ka < kc { e.entry((ka, kc)).or_default().push((a, c)) } else { e.entry((kc, ka)).or_default().push((c, a)) } } }
    let look = |(a, c): (u32, u32)| { let (a, c) = (&m.verts[a as usize], &m.verts[c as usize]); let ((n0, t0), (n1, t1)) = (hero::decode(a.nrm), hero::decode(c.nrm)); let (n, t) = ((n0 + n1) * 0.5, (t0 + t1) * 0.5); let q = tex(&b.normal, (Vec2::from(a.uv) + Vec2::from(c.uv)) * 0.5); let (x, y) = (q.x * 2.0 - 1.0, q.y * 2.0 - 1.0); let z = (1.0 - x * x - y * y).max(0.0).sqrt(); ((t * x + n.cross(t) * y + n * z).normalize_or(n), n.normalize_or(Vec3::Y)) };
    let mut o: Vec<(f32, Vec3)> = e.values().filter(|v| v.len() == 2 && (v[0].0 != v[1].0 || v[0].1 != v[1].1)).filter_map(|v| { let ((a, ga), (c, gc)) = (look(v[0]), look(v[1])); (ga.dot(gc) > 0.98).then(|| (a.dot(c).clamp(-1.0, 1.0).acos().to_degrees(), m.verts[v[0].0 as usize].p())) }).collect();
    if o.is_empty() { return (0.0, 0.0, 0.0, Vec3::ZERO) } o.sort_by(|a, b| a.0.total_cmp(&b.0)); let l = o[o.len() - 1]; (o[o.len() / 2].0, o[(o.len() - 1) * 19 / 20].0, l.0, l.1)
}
