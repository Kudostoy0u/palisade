//! CPU reference rasteriser for UiDrawList: the same maths the Metal shader uses (see lib.rs). For tests and design previews.
use pal_core::{scene::*, *};
use rayon::prelude::*;

/// Texture set; `None` samples as transparent.
#[derive(Default)]
pub struct SoftTex<'a> { pub font: Option<(u32, u32, &'a [u8])>, pub icons: Option<&'a Image>, pub items: Option<&'a Image>, pub map: Option<&'a Image> }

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
        _ => { let im = match tex { UiTex::Icons => t.icons, UiTex::Items => t.items, UiTex::Map => t.map, _ => None }; let Some(im) = im else { return [0.; 4] }; let c = sample(im, uv[0], uv[1]); let m = if rect[2] > 0.0 { cover(boxd(vec2(rect[0], rect[1]), vec2(rect[2], rect[3]), ex[0], ex[3]), 1.0) } else { 1.0 }; [c[0] * col[0], c[1] * col[1], c[2] * col[2], c[3] * col[3] * m] }
    }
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
