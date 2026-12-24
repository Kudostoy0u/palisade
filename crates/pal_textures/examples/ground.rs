//! cargo run -p pal_textures --release --example ground -- out.png scene [scene ...]
//! Ground as the player meets it: glider height, normal camera, at the feet. Sampled like the engine's terrain shader (two rotated copies, tile sizes of the
//! splat layers). Scenes: a material name (terrain, grass to its right), `road` (tar, broken end, gravel, ruts, grass), `Name:RRGGBB` for a tinted layer.
use pal_core::{material::*, math::smoothstep, vec2, vec3, Image, Vec2, Vec3};
use pal_textures::{canvas::{hf, hs}, *};
use rayon::prelude::*;
use std::collections::HashMap;

struct Tex { al: Vec<Vec<[f32; 4]>>, nr: Vec<Vec<[f32; 4]>>, n: usize }
fn lin(c: u8) -> f32 { let c = c as f32 / 255.0; if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) } }
fn enc(v: f32) -> u8 { let v = v.clamp(0.0, 1.0); ((if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }) * 255.0 + 0.5) as u8 }
fn bil(m: &[[f32; 4]], n: usize, uv: Vec2) -> [f32; 4] { let p = uv * n as f32 - 0.5; let f = p - p.floor(); let (x, y) = (p.x.floor() as i32, p.y.floor() as i32); let q = |i: i32, j: i32| m[(j.rem_euclid(n as i32) as usize) * n + i.rem_euclid(n as i32) as usize]; let (a, b, c, d) = (q(x, y), q(x + 1, y), q(x, y + 1), q(x + 1, y + 1)); std::array::from_fn(|k| (a[k] * (1.0 - f.x) + b[k] * f.x) * (1.0 - f.y) + (c[k] * (1.0 - f.x) + d[k] * f.x) * f.y) }
fn samp(m: &[Vec<[f32; 4]>], n: usize, uv: Vec2, dx: Vec2, dy: Vec2) -> [f32; 4] {
    let (a, b) = (dx.length(), dy.length()); let (ma, mi, ax) = if a > b { (a, b, dx) } else { (b, a, dy) }; let taps = (ma / mi.max(1e-6)).ceil().clamp(1.0, 8.0); let l = ((ma / taps).max(mi) * n as f32).max(1.0).log2().min(m.len() as f32 - 1.001); let (i, f) = (l as usize, l.fract()); let mut o = [0.0; 4];
    for t in 0..taps as i32 { let p = uv + ax * ((t as f32 + 0.5) / taps - 0.5); let (c, d) = (bil(&m[i], n >> i, p), bil(&m[i + 1], n >> (i + 1), p)); for k in 0..4 { o[k] += (c[k] * (1.0 - f) + d[k] * f) / taps } } o
}
/// Smooth value noise 0..1 for the large-scale break-up the engine takes from its noise texture.
fn vn(p: Vec2) -> f32 { let i = p.floor(); let f = p - i; let f = f * f * (Vec2::splat(3.0) - 2.0 * f); let h = |x: f32, y: f32| hf(x as i32, y as i32, 77); let (a, b, c, d) = (h(i.x, i.y), h(i.x + 1.0, i.y), h(i.x, i.y + 1.0), h(i.x + 1.0, i.y + 1.0)); (a + (b - a) * f.x) * (1.0 - f.y) + (c + (d - c) * f.x) * f.y }
#[derive(Clone, Copy)] struct Lay { a: [f32; 4], n: [f32; 4] }
/// A place on the ground with its pixel footprint and distance from the eye.
#[derive(Clone, Copy)] struct At { p: Vec2, dx: Vec2, dy: Vec2, dist: f32 }
struct Lib { t: HashMap<u8, Tex> }
impl Lib {
    fn need(&mut self, m: Mat) { if self.t.contains_key(&(m as u8)) { return } let low = std::env::var("PAL_LOW").is_ok_and(|v| v.split(',').any(|n| n == m.info().name)); let k = 1 + (is_hi(m) && !low) as usize; let (a, n) = mip_chain(paint_at(m, k)); self.t.insert(m as u8, Tex { al: a.iter().map(|l| l.iter().map(|p| [lin(p[0]), lin(p[1]), lin(p[2]), p[3] as f32 / 255.0]).collect()).collect(), nr: n.iter().map(|l| l.iter().map(|p| p.map(|c| c as f32 / 255.0)).collect()).collect(), n: 1024 * k }); }
    fn at(&self, m: Mat, uv: Vec2, dx: Vec2, dy: Vec2) -> Lay { let t = &self.t[&(m as u8)]; let n = samp(&t.nr, t.n, uv, dx, dy); Lay { a: samp(&t.al, t.n, uv, dx, dy), n: [n[0] * 2.0 - 1.0, n[1] * 2.0 - 1.0, n[2], n[3]] } }
    /// terrain.metal `lay2`: the plain repeat near the camera, a rotated copy at 0.29 scale far away and in patches.
    fn ground(&self, m: Mat, q: At) -> Lay { let s = 1.0 / m.info().tile_m; let shapes = matches!(m, Mat::Stubble | Mat::LeafLitter | Mat::SaltCrust | Mat::Setts | Mat::SlateSlab | Mat::Ice | Mat::ShellPavement); // leaves and stones must not appear twice at two sizes: no enlarged copy near the eye
        let t = (if shapes { 0.0 } else { smoothstep(0.42, 0.62, vn(q.p * 0.024) * 0.6 + vn(q.p * 0.18) * 0.4) * 0.55 }).max(smoothstep(28.0, 130.0, q.dist));
        let r = |v: Vec2| vec2(0.81 * v.x - 0.586 * v.y, 0.586 * v.x + 0.81 * v.y) * 0.29 * s; let a = self.at(m, q.p * s, q.dx * s, q.dy * s); let b = self.at(m, r(q.p), r(q.dx), r(q.dy)); let bn = [b.n[0] * 0.81 + b.n[1] * 0.586, -b.n[0] * 0.586 + b.n[1] * 0.81, b.n[2], b.n[3]]; Lay { a: std::array::from_fn(|k| a.a[k] * (1.0 - t) + b.a[k] * t), n: std::array::from_fn(|k| a.n[k] * (1.0 - t) + bn[k] * t) } }
    /// Lay a strip variant (`v0`, `h` metres deep) over the ground; `l` = metres along and across. `turn`: the strip runs along z.
    fn over(&self, m: Mat, base: Lay, l: Vec2, (v0, h): (f32, f32), q: At, turn: bool) -> Lay { if l.y < 0.0 || l.y >= h { return base } let f = |v: Vec2| if turn { vec2(v.y, v.x) } else { v } / 4.0; let mut s = self.at(m, vec2(l.x / 4.0, v0 + (l.y / h * (h - 0.03) + 0.015) / 4.0), f(q.dx), f(q.dy)); if s.a[3] < 0.5 { return base } if turn { s.n.swap(0, 1) } s }
}
/// Engine blending: weights sharpened by height.
fn blend(v: &[(f32, Lay)]) -> Lay { let w: Vec<f32> = v.iter().map(|(w, l)| w * (l.a[3] * 5.0).exp()).collect(); let t: f32 = w.iter().sum::<f32>().max(1e-6); let mut o = Lay { a: [0.0; 4], n: [0.0; 4] }; for ((_, l), w) in v.iter().zip(&w) { for i in 0..4 { o.a[i] += l.a[i] * w / t; o.n[i] += l.n[i] * w / t } } o }
/// Tar up to z = -14, its broken end, gravel that narrows, ruts from z = -7 on, all through grass.
fn road(lib: &Lib, q: At) -> Lay {
    let g = |m: Mat| lib.ground(m, q); let half = 3.5; let (p, z) = (q.p, q.p.y); let x = p.x - (z * 0.035).sin() * 2.2; let wob = (vn(p * 0.7) - 0.5) * 1.6 + (vn(p * 2.3) - 0.5) * 0.7; let e0 = -16.5 + (x * 0.7 + 0.6).sin() * 2.6 + (x * 2.3).sin() * 0.35; // the end strip is bent along this line, the tar under it too
    let pick = |s: i32, n: u32| (hs((z / 4.0).floor() as i32, s, 5) % n) as f32;
    let gw = if z < -14.0 { half + 0.35 } else { 3.4 - (z + 14.0) * 0.13 }; let gv = smoothstep(0.9, -0.9, x.abs() - gw + wob) * smoothstep(3.0, -4.0, z + wob * 2.0); let dirt = smoothstep(0.8, -0.8, x.abs() - 2.0 + wob) * smoothstep(-6.0, 0.0, z) * smoothstep(12.0, 3.0, z + wob * 2.0) * 0.7; let dirt = dirt.max(smoothstep(0.6, -0.6, x.abs() - 1.5 + wob) * smoothstep(0.0, 6.0, z) * smoothstep(0.50, 0.66, vn(p * 0.16) * 0.7 + vn(p * 0.6) * 0.3) * 0.6);
    let mut v = vec![((1.0 - gv - dirt).max(0.0), g(Mat::Grass))]; if gv > 0.02 { v.push((gv, g(Mat::Gravel))) } if dirt > 0.02 { v.push((dirt, g(Mat::Dirt))) } let mut o = blend(&v);
    if z > -8.0 { for (i, c) in [-0.8f32, 0.8].into_iter().enumerate() { let first = z < -4.0; let v = if first { 0.75 } else { pick(40 + i as i32, 3) * 0.25 }; o = lib.over(Mat::RutTrack, o, vec2(if first { -z } else { z }, x - c + 0.5), (v, 1.0), q, true) } }
    if z < e0 { if x.abs() < half { o = g(Mat::Asphalt); for s in [-0.8f32, 0.8] { o = lib.over(Mat::RoadWear, o, vec2(z, x - s + 0.5), (0.0, 1.0), q, true) } if z < -36.0 && z > -60.0 { o = lib.over(Mat::RoadWear, o, vec2(z, x + 2.6), (0.25, 1.0), q, true) } let w = vec2(x + 3.1, z + 27.0); if w.x > 0.0 && w.x < 2.4 { o = lib.over(Mat::RoadWear, o, w, (0.5, 2.0), q, false) } for (px, pz, m) in [(1.9f32, 20.0f32, 1.0f32), (4.6, 25.5, -1.0), (0.9, 33.0, 1.0)] { let w = vec2((x + px) * m + if m < 0.0 { 3.4 } else { 0.0 }, z + pz); if w.x > 2.4 && w.x < 4.0 { o = lib.over(Mat::RoadWear, o, w, (0.76, 0.96), q, false) } } } for s in [-1.0f32, 1.0] { o = lib.over(Mat::EdgeAsphalt, o, vec2(z, x * s - half + 0.04), (pick(50 + s as i32, 2) * 0.1875, 0.75), q, true) } }
    else if x.abs() < half + 0.25 { o = lib.over(Mat::EdgeAsphalt, o, vec2(4.0 - x.abs() + if x.abs() > 3.99 { -0.01 } else { 0.0 }, z - e0), (0.375, 2.5), q, false) }
    o
}
fn field(lib: &Lib, m: Mat, tint: Vec3, q: At) -> Lay { let mut t = lib.ground(m, q); for (c, k) in t.a.iter_mut().zip(tint.to_array()) { *c *= k } let e = smoothstep(-1.2, 1.2, q.p.x - 14.0 + (vn(q.p * 0.35) - 0.5) * 9.0 + (vn(q.p * 1.7) - 0.5) * 2.0); if e > 0.01 { blend(&[(1.0 - e, t), (e, lib.ground(Mat::Grass, q))]) } else { t } }
fn cams(s: &str) -> Vec<(Vec3, Vec3, f32)> { if s == "road" { vec![(vec3(9.0, 34.0, 26.0), vec3(0.0, 0.0, -6.0), 0.80), (vec3(3.0, 9.0, 12.0), vec3(0.0, 0.0, -12.0), 0.62), (vec3(1.6, 3.4, -7.5), vec3(-0.6, 0.0, -18.0), 0.62), (vec3(0.8, 1.7, 1.5), vec3(0.6, 0.0, 4.2), 0.55)] } else { vec![(vec3(0.0, 60.0, 50.0), vec3(0.0, 0.0, -30.0), 0.70), (vec3(4.0, 3.2, 6.0), vec3(6.0, 0.9, -6.0), 0.70), (vec3(0.0, 1.7, 0.0), vec3(0.0, 0.0, -1.5), 0.45)] } }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); if a.len() < 2 { eprintln!("ground out.png scene..."); return } let mut lib = Lib { t: HashMap::new() }; let (w, h) = std::env::var("PAL_W").ok().and_then(|v| v.parse::<usize>().ok()).map_or((900, 620), |w| (w, w * 13 / 20)); // PAL_W=1715: the game's inner resolution. PAL_LOW=Dirt,Snow: those at 1K
    let rows = a.len() - 1; let cols = a[1..].iter().map(|s| cams(s).len()).max().unwrap_or(1); let two = rows == 1 && cols == 4; let (gx, gy) = if two { (2, 2) } else { (cols, rows) }; let mut out = Image::new((gx * (w + 6)) as u32, (gy * (h + 6)) as u32);
    for (ri, sc) in a[1..].iter().enumerate() {
        let (name, tint) = sc.split_once(':').unwrap_or((sc, "FFFFFF")); let t = u32::from_str_radix(tint, 16).unwrap_or(0xFFFFFF); let tint = vec3(lin((t >> 16) as u8), lin((t >> 8) as u8), lin(t as u8)); let m = MATS.iter().find(|m| m.name == name).map(|m| m.mat);
        if name == "road" { for m in [Mat::Grass, Mat::Gravel, Mat::Dirt, Mat::Asphalt, Mat::RutTrack, Mat::EdgeAsphalt, Mat::RoadWear] { lib.need(m) } } else if let Some(m) = m { lib.need(m); lib.need(Mat::Grass) } else { eprintln!("unknown {name}"); continue } let lib = &lib;
        for (ci, (eye, look, fov)) in cams(sc).into_iter().enumerate() {
            let f = (look - eye).normalize(); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let sun = vec3(-0.55, 0.62, 0.36).normalize(); let sky = vec3(0.36, 0.60, 0.86); let mut o = Image::new(w as u32, h as u32);
            let hit = |x: f32, y: f32| -> Option<Vec3> { let d = (f + r * ((x / w as f32 - 0.5) * 2.0 * fov) - u * ((y / h as f32 - 0.5) * 2.0 * fov * h as f32 / w as f32)).normalize(); let s = -eye.y / d.y; (s > 0.0 && s < 1500.0).then(|| eye + d * s) };
            o.px.par_iter_mut().enumerate().for_each(|(i, px)| { let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5); let mut c = sky;
                if let (Some(p), Some(p1), Some(p2)) = (hit(x, y), hit(x + 1.0, y), hit(x, y + 1.0)) { let d2 = |v: Vec3| vec2(v.x, v.z); let q = At { p: d2(p), dx: d2(p1 - p), dy: d2(p2 - p), dist: (p - eye).length() }; let l = match m { Some(m) => field(lib, m, tint, q), None => road(lib, q) };
                    let nz = (1.0 - l.n[0] * l.n[0] - l.n[1] * l.n[1]).max(0.05).sqrt(); let nn = vec3(l.n[0], nz, l.n[1]); let v = (eye - p).normalize(); let hv = (sun + v).normalize(); let r2 = (l.n[2] * l.n[2]).max(0.02).powi(2); let nh = nn.dot(hv).max(0.0); let sp = r2 / (3.14 * (nh * nh * (r2 - 1.0) + 1.0).powi(2)) * 0.03; let fr = 0.04 + 0.96 * (1.0 - nn.dot(v).max(0.0)).powi(5); let nl = nn.dot(sun).max(0.0);
                    c = vec3(l.a[0], l.a[1], l.a[2]) * (vec3(1.0, 0.95, 0.86) * nl * 0.76 / sun.y + vec3(0.22, 0.25, 0.30) * l.n[3]) + Vec3::splat(sp * nl) + sky * fr * (1.0 - l.n[2]).powi(2); c = c.lerp(vec3(0.52, 0.74, 0.88), ((q.dist - 60.0) / 1400.0).clamp(0.0, 0.5)) }
                *px = [enc(c.x), enc(c.y), enc(c.z), 255]; });
            let (cx, cy) = if two { (ci % 2, ci / 2) } else { (ci, ri) }; out.blit(&o, (cx * (w + 6)) as u32, (cy * (h + 6)) as u32);
        }
    }
    if let Err(e) = out.save_png(&a[0]) { eprintln!("{e}") }
}
