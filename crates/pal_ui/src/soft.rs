//! CPU reference rasteriser for UiDrawList: the same maths the Metal shader uses (see lib.rs). For tests and design previews.
use pal_core::{scene::*, *};
use rayon::prelude::*;

/// Texture set; `None` samples as transparent.
#[derive(Default)]
pub struct SoftTex<'a> { pub font: Option<(u32, u32, &'a [u8])>, pub icons: Option<&'a Image>, pub items: Option<&'a Image>, pub map: Option<&'a Image> }

/// Pictures of what can be worn, for previews without a graphics chip: pass the sheet once (`shots/pal_icons/wares.png`), then `ware_atlas::cell` answers too.
pub fn set_wares(sheet: Image) { pal_core::ware_atlas::set_shown(pal_core::ware_atlas::drawn(&sheet.px)); let _ = WARES.set(sheet); }
static WARES: std::sync::OnceLock<Image> = std::sync::OnceLock::new();
fn sample(im: &Image, u: f32, v: f32) -> [f32; 4] {
    let (x, y) = (u * im.w as f32 - 0.5, v * im.h as f32 - 0.5); let (fx, fy) = (x - x.floor(), y - y.floor()); let g = |x: f32, y: f32| im.px[(y.clamp(0.0, im.h as f32 - 1.0) as u32 * im.w + x.clamp(0.0, im.w as f32 - 1.0) as u32) as usize];
    let (a, b, c, d) = (g(x.floor(), y.floor()), g(x.floor() + 1., y.floor()), g(x.floor(), y.floor() + 1.), g(x.floor() + 1., y.floor() + 1.)); std::array::from_fn(|i| { let l = |a: u8, b: u8, t: f32| a as f32 + (b as f32 - a as f32) * t; let (p, q) = (l(a[i], b[i], fx), l(c[i], d[i], fx)); (p + (q - p) * fy) / 255.0 })
}
fn sample_r(t: (u32, u32, &[u8]), u: f32, v: f32) -> f32 {
    let (w, h, px) = t; let (x, y) = (u * w as f32 - 0.5, v * h as f32 - 0.5); let (fx, fy) = (x - x.floor(), y - y.floor()); let g = |x: f32, y: f32| px[(y.clamp(0.0, h as f32 - 1.0) as u32 * w + x.clamp(0.0, w as f32 - 1.0) as u32) as usize] as f32;
    let (a, b, c, d) = (g(x.floor(), y.floor()), g(x.floor() + 1., y.floor()), g(x.floor(), y.floor() + 1.), g(x.floor() + 1., y.floor() + 1.)); let (p, q) = (a + (b - a) * fx, c + (d - c) * fx); (p + (q - p) * fy) / 255.0
}
fn boxd(p: Vec2, h: Vec2, r: f32, cut: f32) -> f32 { let q = p.abs() - h + r; let mut d = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r; if cut > 0.0 { d = d.max((p.x - p.y - (h.x + h.y - cut)) * 0.707_106_78) } d }
fn cover(d: f32, soft: f32) -> f32 { let t = (0.5 - d / soft.max(1.0)).clamp(0., 1.); if soft > 1.5 { t * t * (3. - 2. * t) } else { t } }
fn sstep(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a).max(1e-6)).clamp(0., 1.); t * t * (3. - 2. * t) }

/// Signed area evaluated in a canonical vertex order so triangles sharing an edge agree exactly (no cracks).
fn edge(a: Vec2, b: Vec2, q: Vec2) -> f32 { let f = |a: Vec2, b: Vec2| ((a.x as f64 - q.x as f64) * (b.y as f64 - q.y as f64) - (a.y as f64 - q.y as f64) * (b.x as f64 - q.x as f64)) as f32; if (a.x, a.y) <= (b.x, b.y) { f(a, b) } else { -f(b, a) } }
/// Shade one fragment; returns straight-alpha sRGB.
pub fn shade(mode: u32, uv: [f32; 2], col: [f32; 4], rect: [f32; 4], ex: [f32; 4], tex: UiTex, t: &SoftTex) -> [f32; 4] {
    match mode {
        0 => { let mut d = boxd(vec2(rect[0], rect[1]), vec2(rect[2], rect[3]), ex[0], ex[3]); if ex[1] > 0.0 { d = (d + ex[1] * 0.5).abs() - ex[1] * 0.5 } [col[0], col[1], col[2], col[3] * cover(d, ex[2])] }
        1 => { let Some(f) = t.font else { return [0.; 4] }; let s = sample_r(f, uv[0], uv[1]); let rng = rect[2].max(1e-3); let fill = ((s - 0.5) * rng + 0.5).clamp(0., 1.) * col[3]; let o = if ex[3] > 0.0 { let e = rect[3].max(1. / rng); sstep(0.5 - rect[0] - e, 0.5 - rect[0] + 0.5 / rng, s) * ex[3] } else { 0.0 };
            let a = fill + (1. - fill) * o; let k = a.max(1e-4); [(col[0] * fill + ex[0] * (1. - fill) * o) / k, (col[1] * fill + ex[1] * (1. - fill) * o) / k, (col[2] * fill + ex[2] * (1. - fill) * o) / k, a] }
        3 => t.font.map_or([0.; 4], |f| kind3(uv, col, rect, ex, f)),
        4 => blow(col, rect, ex),
        5 => brush(col, rect, ex),
        _ => { let im = match tex { UiTex::Icons => t.icons, UiTex::Items => t.items, UiTex::Map => t.map, UiTex::Wares => WARES.get(), _ => None }; let Some(im) = im else { return [0.; 4] }; let c = sample(im, uv[0], uv[1]); let m = if rect[2] > 0.0 { cover(boxd(vec2(rect[0], rect[1]), vec2(rect[2], rect[3]), ex[0], ex[3]), 1.0) } else { 1.0 }; [c[0] * col[0], c[1] * col[1], c[2] * col[2], c[3] * col[3] * m] }
    }
}
fn hash(x: i32, y: i32) -> f32 { let n = (x as u32).wrapping_mul(374761393).wrapping_add((y as u32).wrapping_mul(668265263)); let n = (n ^ (n >> 13)).wrapping_mul(1274126177); ((n ^ (n >> 16)) & 0xffff) as f32 / 65535.0 }
fn noise(x: f32, y: f32) -> f32 { let (i, j) = (x.floor(), y.floor()); let s = |f: f32| f * f * (3. - 2. * f); let (u, v) = (s(x - i), s(y - j)); let (i, j) = (i as i32, j as i32); let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(hash(i, j), hash(i.wrapping_add(1), j), u), l(hash(i, j.wrapping_add(1)), hash(i.wrapping_add(1), j.wrapping_add(1)), u), v) }
fn facet(x: f32, y: f32) -> f32 { let (i, j) = (x.floor(), y.floor()); let (u, v) = (x - i, y - j); let (i, j) = (i as i32, j as i32); let l = |a: f32, b: f32, t: f32| a + (b - a) * t; l(l(hash(i, j), hash(i.wrapping_add(1), j), u), l(hash(i, j.wrapping_add(1)), hash(i.wrapping_add(1), j.wrapping_add(1)), u), v) }
fn mix3(a: Vec3, b: Vec3, t: f32) -> Vec3 { a + (b - a) * t }
/// `ui_type` of the shader.
fn kind3(uv: [f32; 2], c: [f32; 4], rect: [f32; 4], ex: [f32; 4], f: (u32, u32, &[u8])) -> [f32; 4] {
    let (px, py) = (rect[0], rect[1]); let at = |x: f32, y: f32| sample_r(f, uv[0] + x, uv[1] + y); let d = at(0., 0.) - 0.5; let lean = px + py * 0.22; let front = if rect[3] >= 1.5 { 1.0 } else { sstep(0.0, 0.07, rect[3] - noise(3., py * 5.) * 0.35 - noise(lean * 0.7, py * 34.) * 0.62) }; let rgb = vec3(c[0], c[1], c[2]);
    if ex[2] < -1.5 { return [c[0], c[1], c[2], c[3] * sstep(-0.48, 0.10, d) * front] } if ex[2] < 0.0 { return [c[0], c[1], c[2], c[3] * ((d + ex[0]) * rect[2] + 0.5).clamp(0., 1.) * front] }
    let (ox, oy) = (3.0 / f.0 as f32, 3.0 / f.1 as f32); let g = vec2(at(ox, 0.) - at(-ox, 0.), at(0., oy) - at(0., -oy)); let lit = (g / g.length().max(0.02)).dot(vec2(0.447, 0.894)); let rim = 1.0 - sstep(0.150, 0.185, d); let big = sstep(8.0, 26.0, rect[2]);
    let mut k = rgb * (1.0 + big * ((noise(lean * 58., py * 9. + lean * 4.) - 0.5) * 0.055 + (noise(px * 2.3, py * 2.3) - 0.5) * 0.09)); k = if lit > 0.0 { mix3(k, Vec3::ONE, rim * lit * 0.80) } else { mix3(k, rgb * vec3(0.56, 0.47, 0.50), -rim * lit * 0.85) };
    let (qx, qy) = (lean * 15., py * 11.); let n = facet(qx, qy) * 0.62 + facet(qx * 2.3 + qy, qy * 2.9 - qx) * 0.38; let th = 1.0 - ex[2] * (0.02 + 0.52 * (1.0 - sstep(0.0, 0.24, d))); let on = big * if ex[2] >= 0.01 { 1.0 } else { 0.0 }; let under = sstep(th - 0.045, th - 0.03, n) * on; let chip = sstep(th, th + 0.02, n) * on; k = mix3(k, k + (Vec3::ONE - k) * 0.55, under * (1.0 - chip));
    k = mix3(k, rgb * vec3(0.34, 0.30, 0.36), chip * 0.85); let s = (lean - ex[1]) / 0.17; k += (Vec3::ONE - k) * (-s * s).exp() * 0.65; let k = k.clamp(Vec3::ZERO, Vec3::ONE); [k.x, k.y, k.z, c[3] * (d * rect[2] + 0.5).clamp(0., 1.) * front]
}
fn over(d: (Vec3, f32), c: Vec3, a: f32) -> (Vec3, f32) { let a = a.clamp(0., 1.); let o = a + d.1 * (1. - a); ((c * a + d.0 * d.1 * (1. - a)) / o.max(1e-4), o) }
fn glass(p: Vec2) -> (f32, f32) {
    let i = p.floor(); let (mut a, mut b, mut id) = (9.0f32, 9.0f32, 0.0); for y in -1..=1 { for x in -1..=1 { let (kx, ky) = (i.x as i32 + x, i.y as i32 + y); let q = i + vec2(x as f32, y as f32) + 0.12 + 0.76 * vec2(hash(kx, ky), hash(kx + 57, ky + 113)) - p; let d = q.x.abs() * 0.55 + q.length(); if d < a { b = a; a = d; id = hash(kx + 211, ky + 37) } else { b = b.min(d) } } } (b - a, id)
}
/// `ui_brush` of the shader.
fn brush(col: [f32; 4], rect: [f32; 4], ex: [f32; 4]) -> [f32; 4] {
    let (x, y, z) = (rect[0], rect[1], rect[3]); let side = if y < 0.0 { 3.0 } else { 11.0 }; let k = x / ex[0]; let hair = noise(x * 0.16 + z, y * 9.) * 0.62 + noise(x * 0.45, y * 23. + z) * 0.38;
    let edge = 0.97 - 0.20 * noise(x * 0.55 + z, side) - 0.09 * noise(x * 2.6, side + z); let body = 1.0 - sstep(edge - 0.05, edge, y.abs()); let dry = (sstep(0.45, 1.0, k) * ex[1]).max((1.0 - sstep(0.0, 1.1, x)) * 0.75);
    let a = body * sstep(dry * 0.95 - 0.10, dry * 0.95 + 0.04, hair) * sstep(0.0, 0.30, rect[2] - hair * 1.6) * sstep(0.0, 0.25, x + (hair - 0.5)) * (1.0 - sstep(0.985, 1.0, k));
    let mut c = vec3(col[0], col[1], col[2]) * (0.84 + 0.34 * hair); c = mix3(c, Vec3::ONE, 0.22 * sstep(edge - 0.30, edge - 0.10, -y)); c *= 1.0 - 0.30 * sstep(edge - 0.34, edge, y); let c = c.clamp(Vec3::ZERO, Vec3::ONE); let o = ex[2] + (1.0 - ex[2]) * sstep(0.55, 0.8, hair); [c.x, c.y, c.z, col[3] * a * o]
}
/// `ui_blow` of the shader.
fn blow(col: [f32; 4], rect: [f32; 4], ex: [f32; 4]) -> [f32; 4] {
    let r = vec2(rect[0], rect[1]).length(); let ang = rect[0].atan2(rect[1]); let mut s = ang.abs() / ex[0]; let (st, age, z) = (rect[2], rect[3], ex[2]); if s > 1.0 { return [0.; 4] }
    let x = (r - 1.0) / ex[1]; let mut wide = 1.0 - s * s; let away = x.max(0.0); let gust = ex[3] > 2.5 && ex[3] < 3.5; if gust { let d = vec2(rect[0], rect[1]) / r.max(0.001); wide = sstep(0.42, 0.74, noise(d.x * 2.6 + z + age * 1.3, d.y * 2.6 + z - age * 0.9) * 0.7 + noise(d.y * 5.7 + z, d.x * 5.7 + z) * 0.3) * sstep(0.02, 0.35, std::f32::consts::PI - ang.abs()); s = (1.0 - wide).max(0.0).sqrt(); } let c = vec3(col[0], col[1], col[2]); let deep = c * vec3(0.46, 0.24, 0.34); let hot = mix3(c, vec3(1.0, 0.96, 0.86), 0.90); let grain = noise(ang * 26. + z, r * 21.);
    let mut o = over((Vec3::ZERO, 0.0), mix3(deep, c, wide * 0.7), 0.62 * st * wide * wide * if x < 0.0 { (-x * x * 16.).exp() } else { (-x * 0.85).exp() } * (1. - age) * (0.80 + 0.4 * grain));
    if ex[3] > 0.5 && ex[3] < 2.5 {
        let gone = ex[3] > 1.5; let g = glass(vec2(ang * if gone { 9.5 } else { 13.0 } + z, x * if gone { 1.55 } else { 2.1 } - age * if gone { 1.5 } else { 0.35 })); let gap = 0.05 + age * if gone { 0.45 } else { 0.22 }; let on = if 0.25 + g.1 * 0.85 >= away * if gone { 0.26 } else { 0.42 } + s * s * 0.55 + age * 0.62 { 1.0 } else { 0.0 } * sstep(gap, gap + 0.05, g.0) * sstep(-0.20, -0.06, x);
        o = over(o, c * vec3(0.06, 0.20, 0.34), 0.58 * wide * wide * st * sstep(-0.10, 0.10, x) * (-away * if gone { 0.9 } else { 1.1 }).exp() * (1.0 - age)); o = over(o, mix3(c * vec3(0.40, 0.66, 0.84), hot, 0.10 + 0.55 * g.1 * wide), on * (0.66 + 0.30 * g.1) * wide); o = over(o, hot, on * (1.0 - sstep(gap + 0.05, gap + 0.15, g.0)) * wide * (1.0 - age * 0.6));
    } else {
        let torn = sstep(0.22, 0.92, s + age * 0.35); let n = noise(ang * 7. + z, age * 1.6); let reach = (0.75 + 1.5 * n) * (0.35 + 0.65 * wide) * (0.70 + 0.40 * st); let far = away / reach.max(0.02);
        let strand = noise(x * 7.5 + z, ang * 3.2 + z) * 0.55 + noise(x * 19. + z * 2., ang * 6.5) * 0.45; let hold = sstep(torn * 0.82 - 0.10, torn * 0.82 + 0.10, strand + 0.02);
        let a = (-far * far * 1.7).exp() * sstep(-0.34, 0.06, x + (grain - 0.5) * 0.10) * hold * sstep(0.0, 0.34, wide) * (0.86 + 0.28 * (grain - 0.5)) * (1.0 - age * 0.55); let lit = mix3(c, hot, 0.55 * (1.0 - sstep(0.0, 0.45, far)) * wide * (1.0 - age));
        o = over(o, mix3(lit, deep, sstep(0.35, 1.5, far + 0.35 * s)), a * 0.95);
        let tip = sstep(0.66, 0.92, noise(ang * 34. + z * 3., 7.)); let fly = away - reach * (0.55 + 1.5 * age); o = over(o, mix3(c, hot, 0.35), tip * sstep(-0.55, -0.10, fly) * (1.0 - sstep(0.0, 0.16, fly)) * wide * wide * st * (1.0 - age) * 0.75);
    }
    let w = (0.05 + 0.24 * wide * wide * st) * (0.80 + 0.4 * noise(ang * 5. + z * 5., 3.)); let y = x - w * 0.45; let b = y.abs() / w; let e = (1.0 - sstep(0.15, 1.0, b)) * sstep(0.10, 0.62, wide) * if ex[3] > 3.5 { 0.12 } else if gust { 0.38 } else { 1.0 };
    o = over(o, mix3(c, hot, (1.25 - b * 1.5).clamp(0., 1.) * (wide * 1.35 - age * 1.7 - 0.12 + st * 0.2).clamp(0., 1.)), e * (1. - age * 0.9));
    [o.0.x, o.0.y, o.0.z, o.1 * col[3]]
}
/// Box-filtered smaller copies, as the renderer uploads them for the item sheet.
fn chain(im: &Image) -> Vec<Image> { let mut out: Vec<Image> = vec![]; for _ in 0..4 { let s = out.last().unwrap_or(im); if s.w < 64 || s.h < 64 { break } let (w, h) = (s.w / 2, s.h / 2); let mut d = Image::new(w, h); d.px.par_chunks_mut(w as usize).enumerate().for_each(|(y, row)| for (x, o) in row.iter_mut().enumerate() { let i = y * 2 * s.w as usize + x * 2; let p = [s.px[i], s.px[i + 1], s.px[i + s.w as usize], s.px[i + s.w as usize + 1]]; let a: u32 = p.iter().map(|c| c[3] as u32).sum(); *o = std::array::from_fn(|k| if k == 3 { (a / 4) as u8 } else if a > 0 { (p.iter().map(|c| c[k] as u32 * c[3] as u32).sum::<u32>() / a) as u8 } else { p[0][k] }) }); out.push(d) } out }
/// Composite a draw list over `img`.
pub fn composite(img: &mut Image, dl: &UiDrawList, t: &SoftTex) {
    let (w, h) = (img.w as usize, img.h as usize); let band = 32usize; let mips = t.items.filter(|i| i.w > 1024 && dl.cmds.iter().any(|c| c.tex == UiTex::Items)).map(|i| (i, chain(i)));
    img.px.par_chunks_mut(w * band).enumerate().for_each(|(bi, rows)| { let (y0, y1) = (bi * band, (bi * band + band).min(h)); let mut acc: Vec<[f32; 3]> = rows.iter().map(|p| [p[0] as f32 / 255., p[1] as f32 / 255., p[2] as f32 / 255.]).collect();
        for c in &dl.cmds { let sc = c.scissor.unwrap_or([0., 0., w as f32, h as f32]); let (sx0, sy0, sx1, sy1) = (sc[0].max(0.) as usize, (sc[1].max(0.) as usize).max(y0), ((sc[0] + sc[2]).max(0.) as usize).min(w), ((sc[1] + sc[3]).max(0.) as usize).min(y1)); if sx0 >= sx1 || sy0 >= sy1 { continue }
            for tr in dl.verts[c.first as usize..(c.first + c.count) as usize].chunks_exact(3) { let p: [Vec2; 3] = std::array::from_fn(|i| Vec2::from(tr[i].pos)); let (lo, hi) = (p[0].min(p[1]).min(p[2]), p[0].max(p[1]).max(p[2])); if hi.y < sy0 as f32 || lo.y > sy1 as f32 { continue } let ar = (p[1] - p[0]).perp_dot(p[2] - p[0]); if ar.abs() < 1e-6 { continue }
                let top = |a: Vec2, b: Vec2| { let d = (b - a) * ar.signum(); d.y < 0.0 || (d.y == 0.0 && d.x > 0.0) }; let tl = [top(p[1], p[2]), top(p[2], p[0]), top(p[0], p[1])];
                let lod = mips.as_ref().filter(|_| c.tex == UiTex::Items && tr[0].mode == 2).map(|(i, m)| { let q: [Vec2; 3] = std::array::from_fn(|k| vec2(tr[k].uv[0] * i.w as f32, tr[k].uv[1] * i.h as f32)); let l = (((q[1] - q[0]).perp_dot(q[2] - q[0]) / ar).abs().max(1e-6).log2() * 0.5).clamp(0.0, m.len() as f32); (l as usize, l.fract()) });
                for y in (lo.y.max(sy0 as f32) as usize)..(hi.y.ceil().min(sy1 as f32) as usize) { for x in (lo.x.max(sx0 as f32) as usize)..(hi.x.ceil().clamp(0., sx1 as f32) as usize) { let q = vec2(x as f32 + 0.5, y as f32 + 0.5); let b0 = edge(p[1], p[2], q) / ar; let b1 = edge(p[2], p[0], q) / ar; let b2 = edge(p[0], p[1], q) / ar; if [b0, b1, b2].iter().zip(&tl).any(|(b, t)| *b < 0.0 || (*b == 0.0 && !t)) { continue }
                    let l = |a: f32, b: f32, c: f32| a * b0 + b * b1 + c * b2; let v = tr; let col: [f32; 4] = std::array::from_fn(|i| l(v[0].color[i] as f32, v[1].color[i] as f32, v[2].color[i] as f32) / 255.0); let uv = std::array::from_fn(|i| l(v[0].uv[i], v[1].uv[i], v[2].uv[i])); let rect = std::array::from_fn(|i| l(v[0].rect[i], v[1].rect[i], v[2].rect[i]));
                    let o = match (lod, &mips) { (Some((l, f)), Some((i, m))) => { let one = |l: usize| shade(2, uv, col, rect, v[0].extra, c.tex, &SoftTex { items: Some(if l == 0 { i } else { &m[(l - 1).min(m.len() - 1)] }), ..Default::default() }); let (a, b) = (one(l), one(l + 1)); std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f) } _ => shade(v[0].mode, uv, col, rect, v[0].extra, c.tex, t) }; if o[3] <= 0.0 { continue } let d = &mut acc[(y - y0) * w + x]; for i in 0..3 { d[i] = o[i] * o[3] + d[i] * (1. - o[3]) } } } } }
        for (p, a) in rows.iter_mut().zip(&acc) { *p = [(a[0] * 255. + 0.5) as u8, (a[1] * 255. + 0.5) as u8, (a[2] * 255. + 0.5) as u8, 255] } });
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every pixel of an opaque quad is drawn exactly once, including those centred on its diagonal.
    #[test] fn quads_have_no_seam() {
        for (x0, y0, s) in [(4.0, 4.0, 40.0), (3.5, 7.25, 41.0), (5.3, 5.3, 32.7), (836.0 / 9.0, 11.1, 37.0), (788.0, 120.0, 1488.0)] {
            let v = |x: f32, y: f32| UiVertex { pos: [x, y], uv: [0.0; 2], color: [255, 255, 255, 128], mode: 0, rect: [0.0, 0.0, 1e6, 1e6], extra: [0.0, 0.0, 1.0, 0.0] };
            let (a, b, c, d) = (v(x0, y0), v(x0 + s, y0), v(x0 + s, y0 + s), v(x0, y0 + s)); let dl = UiDrawList { verts: vec![a, b, c, a, c, d], cmds: vec![UiCmd { first: 0, count: 6, tex: UiTex::None, scissor: None }] };
            let mut im = Image::new(2400, 1664); for p in im.px.iter_mut() { *p = [0, 0, 0, 255] } composite(&mut im, &dl, &SoftTex { font: None, icons: None, items: None, map: None });
            for y in (y0.ceil() as u32 + 1)..((y0 + s) as u32 - 1) { for x in (x0.ceil() as u32 + 1)..((x0 + s) as u32 - 1) { assert_eq!(im.px[(y * 2400 + x) as usize][0], 128, "at {x},{y} of {x0},{y0}+{s}") } }
        }
    }
}
