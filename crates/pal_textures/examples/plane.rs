//! cargo run -p pal_textures --release --example plane -- Name [Name ...]
//! Shows materials the way a player meets them: on a lit surface seen from eye height with the view centre 2, 10 and 60 m away. The plain repeat is
//! used (no de-tiling), so this is harsher than the engine. BuildWood/Brick/Metal are shown as 5 x 4 m walls. Writes shots/textures/plane_<Name>.png.
use pal_core::{material::*, vec2, vec3, Image, Vec2, Vec3};
use pal_textures::*;
use rayon::prelude::*;

struct Tex { al: Vec<Vec<[f32; 4]>>, nr: Vec<Vec<[f32; 4]>>, n: usize }
fn lin(c: u8) -> f32 { (c as f32 / 255.0).powf(2.2) }
fn bil(m: &[[f32; 4]], n: usize, uv: Vec2) -> [f32; 4] { let p = uv * n as f32 - 0.5; let f = p - p.floor(); let (x, y) = (p.x.floor() as i32, p.y.floor() as i32); let q = |i: i32, j: i32| m[(j.rem_euclid(n as i32) as usize) * n + i.rem_euclid(n as i32) as usize]; let (a, b, c, d) = (q(x, y), q(x + 1, y), q(x, y + 1), q(x + 1, y + 1)); std::array::from_fn(|k| (a[k] * (1.0 - f.x) + b[k] * f.x) * (1.0 - f.y) + (c[k] * (1.0 - f.x) + d[k] * f.x) * f.y) }
/// Trilinear with up to 8 anisotropic taps, like the engine's sampler.
fn samp(m: &[Vec<[f32; 4]>], n: usize, uv: Vec2, dx: Vec2, dy: Vec2) -> [f32; 4] {
    let (a, b) = (dx.length(), dy.length()); let (ma, mi, ax) = if a > b { (a, b, dx) } else { (b, a, dy) }; let taps = (ma / mi.max(1e-6)).ceil().clamp(1.0, 8.0); let l = ((ma / taps).max(mi) * n as f32).max(1.0).log2().min(m.len() as f32 - 1.001); let (i, f) = (l as usize, l.fract()); let mut o = [0.0; 4];
    for t in 0..taps as i32 { let p = uv + ax * ((t as f32 + 0.5) / taps - 0.5); let (c, d) = (bil(&m[i], n >> i, p), bil(&m[i + 1], n >> (i + 1), p)); for k in 0..4 { o[k] += (c[k] * (1.0 - f) + d[k] * f) / taps } } o
}
fn view(t: &Tex, tile: f32, wall: bool, dist: f32, w: usize, h: usize) -> Image {
    let eye = if wall { vec3(0.3 * dist, 1.7, dist * 0.95) } else { vec3(0.0, 1.7 + dist * 0.05, 0.0) }; let look = if wall { vec3(0.0, if dist < 5.0 { 2.1 } else { 2.6 }, 0.0) } else { vec3(0.0, 0.0, -(dist * dist - eye.y * eye.y).max(0.5).sqrt()) };
    let f = (look - eye).normalize(); let r = f.cross(Vec3::Y).normalize(); let u = r.cross(f); let fov = if dist > 30.0 { 0.32 } else { 0.62 }; let sun = vec3(-0.55, 0.62, 0.56).normalize(); let sky = vec3(0.36, 0.60, 0.86);
    let hit = |x: f32, y: f32| -> Option<(Vec2, Vec3, Vec3)> { let d = (f + r * ((x / w as f32 - 0.5) * 2.0 * fov) - u * ((y / h as f32 - 0.5) * 2.0 * fov * h as f32 / w as f32)).normalize(); let s = if wall { -eye.z / d.z } else { -eye.y / d.y }; if !(s > 0.0 && s < 900.0) { return None } let p = eye + d * s; Some((if wall { vec2(p.x + 2.5, 4.0 - p.y) / tile } else { vec2(p.x, p.z) / tile }, p, d)) };
    let mut o = Image::new(w as u32, h as u32);
    o.px.par_iter_mut().enumerate().for_each(|(i, px)| { let (x, y) = ((i % w) as f32 + 0.5, (i / w) as f32 + 0.5); let mut c = sky;
        if let (Some((uv, p, d)), Some((ux, ..)), Some((uy, ..))) = (hit(x, y), hit(x + 1.0, y), hit(x, y + 1.0)) { if wall && (p.y < 0.0 || p.y > 8.0) { c = if p.y < 0.0 { vec3(0.20, 0.30, 0.09) } else { sky } } else {
            // walls stack: every 4 m storey starts its tile again
            let st = |q: Vec2| if wall { vec2(q.x, (uv.y * tile / 4.0).floor() * -0.8 + q.y) } else { q }; let (uv, dx, dy) = (st(uv), ux - uv, uy - uv); let a = samp(&t.al, t.n, uv, dx, dy); let n = samp(&t.nr, t.n, uv, dx, dy); let (nx, ny) = (n[0] * 2.0 - 1.0, n[1] * 2.0 - 1.0); let nz = (1.0 - nx * nx - ny * ny).max(0.05).sqrt(); let nn = if wall { vec3(nx, -ny, nz) } else { vec3(nx, nz, ny) };
            let hv = (sun - d).normalize(); let r2 = (n[2] * n[2]).max(0.01).powi(2); let nh = nn.dot(hv).max(0.0); let sp = r2 / (3.14 * (nh * nh * (r2 - 1.0) + 1.0).powi(2)) * 0.03; let l = nn.dot(sun).max(0.0); let geo = if wall { sun.z } else { sun.y }; // exposure: a flat surface facing this way shows its own albedo
            c = (vec3(a[0], a[1], a[2]) * (vec3(1.0, 0.95, 0.86) * l * 0.76 / geo + vec3(0.22, 0.25, 0.30) * n[3]) + Vec3::splat(sp * l)).min(Vec3::ONE); let s = (p - eye).length(); c = c.lerp(vec3(0.52, 0.74, 0.88), ((s - 60.0) / 1400.0).clamp(0.0, 0.5)); } }
        *px = [(c.x.powf(1.0 / 2.2) * 255.0) as u8, (c.y.powf(1.0 / 2.2) * 255.0) as u8, (c.z.powf(1.0 / 2.2) * 255.0) as u8, 255]; });
    o
}
fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // --old <uniform 1K cache file>: draw the same views from an earlier build's cache, as before pictures in polish/r00_*
    let old = args.iter().position(|a| a == "--old").and_then(|i| { let p = args.get(i + 1)?.clone(); args.drain(i..i + 2); std::fs::read(p).ok() }); if std::fs::create_dir_all("shots/textures/polish").is_err() { eprintln!("cannot create shots/textures"); return }
    for m in MATS.iter().filter(|m| args.iter().any(|a| a == m.name)) {
        let mut k = 1 + is_hi(m.mat) as usize;
        let (a, n) = if let Some(o) = &old { k = 1; let lb = layer_bytes(); let base = |arr: usize| 24 + (arr * 49 + m.mat as usize) * lb; let get = |arr: usize| -> Option<Vec<Vec<[u8; 4]>>> { let mut at = base(arr); (0..9u32).map(|q| { let l = mip_bytes(q); let v = bc7::decode(o.get(at..at + l)?, 1024 >> q); at += l; Some(v) }).collect() }; match (get(0), get(1)) { (Some(a), Some(n)) => (a, n), _ => { eprintln!("{}: not in this cache file", m.name); continue } } } else { mip_chain(paint_at(m.mat, k)) };
        // repeat visibility: spread of the light level between 1/8-tile patches, in percent of the mean (the eye picks up a grid above roughly 4 %)
        let q = &a[(1024 * k / 8).trailing_zeros() as usize]; let l: Vec<f32> = q.iter().map(|p| lin(p[0]) * 0.21 + lin(p[1]) * 0.72 + lin(p[2]) * 0.07).collect(); let mean = l.iter().sum::<f32>() / l.len() as f32; println!("{:12} {} patch contrast {:.1} %", m.name, if old.is_some() { "before" } else { "after " }, (l.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / l.len() as f32).sqrt() / mean * 100.0); let t = Tex { al: a.iter().map(|l| l.iter().map(|p| [lin(p[0]), lin(p[1]), lin(p[2]), p[3] as f32 / 255.0]).collect()).collect(), nr: n.iter().map(|l| l.iter().map(|p| p.map(|c| c as f32 / 255.0)).collect()).collect(), n: 1024 * k };
        let wall = !matches!(m.mat, Mat::Grass | Mat::Meadow | Mat::Dirt | Mat::Sand | Mat::Rock | Mat::Snow | Mat::Gravel | Mat::Asphalt | Mat::Farmland | Mat::Stubble | Mat::Setts | Mat::SlateSlab | Mat::LeafLitter | Mat::WetMud | Mat::SaltCrust | Mat::Cinder | Mat::Ice | Mat::ShellPavement | Mat::WoodFloor | Mat::TileFloor | Mat::Carpet); let mut o = Image::new(1920, 640); for (i, d) in [2.0f32, 10.0, 60.0].into_iter().enumerate() { o.blit(&view(&t, m.tile_m, wall, d, 634, 640), i as u32 * 643, 0) }
        let f = if old.is_some() { format!("shots/textures/polish/r00_plane_{}.png", m.name) } else { format!("shots/textures/plane_{}.png", m.name) }; if let Err(e) = o.save_png(&f) { eprintln!("{f}: {e}") }
    }
}
