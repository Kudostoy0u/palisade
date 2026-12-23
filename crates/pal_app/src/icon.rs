//! Original app icon, drawn procedurally: the Palisade mark (four stakes 5:7:4:6 and a rail) before a coral morning sun over a teal sea.
use pal_core::*;
use std::path::Path;

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 { a + (b - a) * t.clamp(0.0, 1.0) }
fn hex(h: u32) -> Vec3 { vec3((h >> 16 & 255) as f32, (h >> 8 & 255) as f32, (h & 255) as f32) / 255.0 }
/// Rounded square with macOS proportions, one corner clipped (house signature).
fn plate(p: Vec2) -> f32 { let h = 0.402; let r = 0.09; let q = p.abs() - h + r; let d = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - r; d.max((p.x - p.y - (2.0 * h - 0.15)) * std::f32::consts::FRAC_1_SQRT_2) }
/// Signed distance to stake `i`, with its slanted top.
fn stake(p: Vec2, i: usize) -> f32 {
    let (hts, w) = ([5.0, 7.0, 4.0, 6.0], 0.062f32); let x = -0.2175 + i as f32 * 0.145; let base = 0.262; let top = base - hts[i] * 0.075; let q = p - vec2(x, 0.0);
    let side = q.x.abs() - w * 0.8; let cut = if i % 2 == 0 { (top + w * 0.8 + q.x) - q.y } else { (top + w * 0.8 - q.x) - q.y } * std::f32::consts::FRAC_1_SQRT_2; side.max(cut).max(q.y - base)
}
fn shade(p: Vec2) -> Vec4 {
    let aa = 1.0 / 1024.0; let cov = |d: f32| (0.5 - d / aa).clamp(0.0, 1.0); let a = plate(p); if a > 0.08 { return Vec4::ZERO }
    let horizon = 0.085; let mut c = if p.y < horizon { mix(hex(0x2F7FD6), hex(0xFFE2B8), ((p.y + 0.4) / (horizon + 0.4)).powf(1.35)) } else { mix(hex(0x2FB6B4), hex(0x0E5F86), (p.y - horizon) / 0.3) };
    let sun = (p - vec2(0.07, horizon - 0.075)).length(); if p.y < horizon { c = mix(c, hex(0xFFD9A0), (1.0 - sun / 0.36).max(0.0).powi(2)); c = mix(c, hex(0xFF6B4A), cov(sun - 0.155)) }
    else { let w = 0.13 - (p.y - horizon) * 0.25; let band = ((p.y - horizon) * 62.0).sin() > -0.15; if band && (p.x - 0.07).abs() < w { c = mix(c, hex(0xFFB48C), 0.75) } }
    let head = p.y - (0.205 + (p.x * 9.0).sin() * 0.012 - p.x * 0.05); c = mix(c, hex(0x6FA83A) * (1.0 - (p.y - 0.2).max(0.0) * 1.3), cov(-head));
    // Stakes with a lit left face, a shaded right face and a soft contact shadow.
    for i in 0..4 { let s = stake(p - vec2(0.018, 0.016), i); c = mix(c, hex(0x14283C), 0.35 * (0.5 - s / 0.02).clamp(0.0, 1.0)) }
    for i in 0..4 { let d = stake(p, i); let x = p.x - (-0.2175 + i as f32 * 0.145); let rim = smooth(-0.013, -0.004, d); let grain = (math::noise2(vec2(p.x * 95.0, p.y * 9.0 + i as f32 * 7.0), 3)) * 0.035; let body = mix(hex(0xFFF3DF), hex(0xE7D2B0), (x / 0.1 + 0.5) + grain * 6.0) * (1.0 - rim * 0.16); c = mix(c, body, cov(d)) }
    let rail = { let q = p - vec2(0.0, 0.115); (q.x.abs() - 0.302).max(q.y.abs() - 0.033) }; c = mix(c, hex(0x14283C), 0.30 * (0.5 - rail / 0.016).clamp(0.0, 1.0)); c = mix(c, mix(hex(0xFF835F), hex(0xE4502F), (p.y - 0.082) / 0.066), cov(rail));
    for i in 0..4 { let q = p - vec2(-0.2175 + i as f32 * 0.145, 0.115); c = mix(c, hex(0x1B2A41), cov(q.length() - 0.0105)) }
    // Foreground turf buries the feet of the stakes.
    let turf = p.y - (0.238 + (p.x * 7.0 + 1.0).sin() * 0.010 + (p.x * 61.0).sin().abs() * -0.010); c = mix(c, mix(hex(0x8FC24A), hex(0x5C9430), (p.y - 0.23) / 0.16), cov(-turf));
    let edge = smooth(-0.010, -0.001, a); c = (c + edge * 0.10 * (0.4 - p.y).max(0.0)).min(Vec3::ONE);
    let sh = smooth(0.034, -0.02, plate(p - vec2(0.0, 0.013))) * 0.34; let k = cov(a); let al = k + (1.0 - k) * sh; (if al > 0.0 { c * k / al } else { Vec3::ZERO }).extend(al)
}
/// Smoothstep that also accepts a > b (falling edge).
fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn render(size: u32) -> Image {
    use rayon::prelude::*; let ss = if size >= 512 { 2 } else { (1024 / size).min(8) }; let mut im = Image::new(size, size);
    im.px.par_chunks_mut(size as usize).enumerate().for_each(|(y, row)| for (x, o) in row.iter_mut().enumerate() { let mut s = Vec4::ZERO; for j in 0..ss { for i in 0..ss { let c = shade((vec2(x as f32 + (i as f32 + 0.5) / ss as f32, y as f32 + (j as f32 + 0.5) / ss as f32)) / size as f32 - 0.5); s += (c.truncate() * c.w).extend(c.w) } } let a = s.w; if a > 0.0 { let c = (s.truncate() / a).clamp(Vec3::ZERO, Vec3::ONE) * 255.0; *o = [c.x as u8, c.y as u8, c.z as u8, (a / (ss * ss) as f32 * 255.0) as u8] } }); im
}
/// Writes the PNG set `iconutil` expects.
pub fn write_iconset(dir: &Path) -> i32 {
    for (n, s) in [("16x16", 16), ("16x16@2x", 32), ("32x32", 32), ("32x32@2x", 64), ("128x128", 128), ("128x128@2x", 256), ("256x256", 256), ("256x256@2x", 512), ("512x512", 512), ("512x512@2x", 1024)] { if let Err(e) = render(s).save_png(dir.join(format!("icon_{n}.png"))) { crate::error!("icon", "{e}"); return 1 } } 0
}
