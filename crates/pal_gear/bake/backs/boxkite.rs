//! BUNDLED KITE: the Snowkite's cloth, rolled: ink, off-white and orange with taped seams, creases drawn in by the straps, dust where it lay on the ground.
use super::*;
use pal_gear::backs::boxkite as m;
pub fn recipe() -> Recipe { Recipe { back: &m::BACK, look, density, grain } }
fn density(p: &PaintPart) -> f32 { if is(p, m::CUP) || is(p, m::LINE) { 1.2 } else if is(p, m::PAD) || p.mat == Mat::Leather { 0.8 } else { 1.0 } }
fn grain(p: &PaintPart) -> Vec3 { if is(p, m::LINE) { Vec3::X } else { m::axes().0 } }
/// Share of the bundle's length and distance from its axis.
fn along(p: Vec3) -> (f32, f32) { let q = p - m::LOW; let d = q.dot(m::axes().0); (d / m::LOW.distance(m::HIGH), (q - m::axes().0 * d).length()) }
/// Taped seams run round the bundle where two colours meet, and once more in the middle of the long panels.
fn seam(p: Vec3) -> (f32, f32) { let (t, _) = along(p); let l = m::LOW.distance(m::HIGH); let d = m::BORDERS.iter().map(|b| (t - b).abs() * l).fold(1.0, f32::min); let (_, x, z) = m::axes(); let q = p - m::LOW; (d * 1.6, q.dot(z).atan2(q.dot(x)) * 0.055 + 4.0) }
fn rolled(col: u32, thread: u32, dark: bool) -> Look<'static> {
    sailcloth(col, thread, 0.2, seam, |_| 0.0).light(1.0).with(move |s, o| {
        // creases run into the straps; the ground side is dusty
        let (t, r) = along(s.p); let near = m::TIES.iter().map(|k| (t - k).abs()).fold(1.0, f32::min); let (_, x, z) = m::axes(); let q = s.p - m::LOW; let a = q.dot(z).atan2(q.dot(x)); let c = fbm3(vec3(a * 5.0, t * 3.0, 2.0), 3, 81) - 0.5; let k = smoothstep(0.11, 0.02, near) * saturate(r * 20.0); let w = (a * 17.0 + 9.0 * c).sin(); o.h += 0.0016 * w * k; o.col = tint(o.col, 0.24 * w * k);
        // the ends show the turns of the roll
        if s.gn.dot(m::axes().0).abs() > 0.8 { let c = (r / 0.0068 + a / std::f32::consts::TAU).fract(); let l = smoothstep(0.30, 0.0, (c - 0.5).abs()); o.col = tint(o.col, -0.75 * l); o.h -= 0.0012 * l }
        let n = fbm3(s.p * 26.0, 4, 82); let low = smoothstep(0.35, 0.0, t); o.col = o.col.lerp(hex(0xC7B48E), low * 0.55 * smoothstep(0.42, 0.66, n)); let e = saturate(s.edge * 1.2 + s.form * 0.5); o.col = tint(o.col, if dark { 0.45 } else { 0.10 } * e * n * 2.0)
    }).dirt(if dark { 0x131A32 } else { 0x4A4238 }, 0.8)
}
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        _ if is(p, m::INK) => rolled(0x2B4078, 0xCFD3DC, true), _ if is(p, m::PALE) => rolled(0xEDE8DC, 0x9AA0AE, false), _ if is(p, m::ORANGE) => rolled(0xE8622A, 0xF6D9B8, false),
        _ if is(p, m::CORD) => rope(0xE6D9B4, 0x5F4C30), _ if is(p, m::LINE) => rope(0xEADFC0, 0x7A6340).mottle(0.3, 0.01, 6), _ if p.mat == Mat::Fabric => webbing(0x414A5C),
        _ if is(p, m::POST) => Look::new(0xEDE6D8, 0.44, 0.0).mottle(0.10, 0.10, 3).with(|s, o| { let (t, _) = along(s.p); let k = cov(((t / 0.13).fract() - 0.5).abs() * 0.13 * 0.69 - 0.0225, s.px * 0.8); if s.p.y > 0.0 { over(o, k, 0xDD5A24, 0.44, 0.0) } }).light(0.8).chips(0xA9865C, 0.78, 0.0, 0.34, 7).dirt(0x2A211C, 0.8),
        _ if p.mat == Mat::WoodPainted => Look::new(0xC2935C, 0.44, 0.0).timber(0x86592F, 0.75, 4).mottle(0.22, 0.08, 5).light(0.85).chips(0xD9C09A, 0.75, 0.0, 0.16, 6).dirt(0x2A1D14, 0.9),
        c if p.mat == Mat::MetalPainted => Look::new(if c == 0xE9662C { 0xE4602A } else { 0xF0EADC }, 0.32, 0.0).mottle(0.12, 0.03, 3).light(0.7).chips(0x5A3A26, 0.85, 0.2, 0.32, 6).dirt(0x3A2A20, 0.6),
        _ if p.mat == Mat::Leather => leather(0x74482F), _ if p.mat == Mat::MetalBare => brass(),
        _ => rusty(Look::new(0x6B737D, 0.42, 0.8).mottle(0.3, 0.03, 5).light(0.7).dirt(0x1C1815, 0.8), 0.5, 13),
    }
}
