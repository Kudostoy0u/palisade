//! KEELWING: enamel over tarred planks, chipped at every lap; salt-worn oars; sailcloth with real seams.
use super::*;
use pal_gear::gliders::keelwing as m;
pub fn recipe() -> Recipe { Recipe { glider: &m::GLIDER, look, density, grain } }
fn is(p: &PaintPart, q: pal_gear::tk::Pt) -> bool { p.col == q.col && p.mat == q.mat }
fn density(p: &PaintPart) -> f32 { if p.mat == Mat::Leather { 1.9 } else if is(p, m::SAIL) || is(p, m::PALE) { 1.0 } else if p.mat == Mat::MetalPainted { 1.25 } else if is(p, m::RIB) { 0.8 } else if p.mat == Mat::Fabric { 1.4 } else { 1.2 } }
fn grain(p: &PaintPart) -> Vec3 { if p.mat == Mat::MetalPainted || is(p, m::KEEL) { Vec3::Z } else { Vec3::X } }
/// Enamel by brush along the plank: drift, a run or two, chips to the primer at edges and to grey wood where she has been dragged up beaches.
fn enamel(col: u32, seed: u32) -> Look<'static> {
    Look::new(col, 0.42, 0.0).mottle(0.20, 0.22, seed).with(|s, o| { let b = noise2(vec2(s.p.x * 210.0 + s.p.y * 170.0, s.p.z * 5.0), 4) - 0.5; o.h += 0.00016 * b; o.col = tint(o.col, 0.07 * b); o.rough += 0.10 * b })
        .streaks(0x5B4638, 0.22, seed + 2).light(0.8).chips(0xE8DCC2, 0.60, 0.0, 0.34, seed + 5).chips(0x8C7B68, 0.85, 0.0, 0.10, seed + 6)
        .with(|s, o| { // chalky bloom of salt that settled low on the flanks, rubbed keel
            let n = fbm3(s.p * 10.0, 4, 21); let low = smoothstep(1.56, 1.36, s.p.y); over(o, 0.30 * low * smoothstep(0.48, 0.70, n), 0xE6E2D6, 0.86, 0.0); let top = smoothstep(1.70, 1.80, s.p.y); let g = fbm3(vec3(s.p.x * 90.0, s.p.y * 90.0, s.p.z * 9.0), 3, 8); over(o, 0.55 * top * smoothstep(0.60, 0.68, g), 0x9A8468, 0.84, 0.0) })
        .dirt(0x2A211C, 0.85)
}
fn wood(col: u32, dark: u32, seed: u32) -> Look<'static> { Look::new(col, 0.66, 0.0).timber(dark, 0.8, seed).mottle(0.22, 0.10, seed + 1).light(0.8).chips(0xC9AE88, 0.80, 0.0, 0.30, seed + 2).dirt(0x2A1D14, 0.85) }
/// Distance to the nearest seam of the wing at `p` and metres along it; hem and oar side count as seams.
fn seam(p: Vec3) -> (f32, f32) {
    let q = vec3(p.x.abs(), p.y, p.z); let (x0, x1) = (m::sail(0.0, 0.0).x, m::sail(1.0, 0.0).x); let u = saturate((q.x - x0) / (x1 - x0)); let (z0, z1) = (m::sail(u, 0.0).z, m::sail(u, 1.0).z);
    let c = saturate((q.z - z0) / (z1 - z0).max(0.01)); let mut d = ((c - 0.90).abs() * (z1 - z0), q.x); for k in 0..=4 { let s = m::sail(k as f32 / 4.0, c); let e = (q.x - s.x).abs(); if e < d.0 { d = (e, q.z) } } d
}
fn cloth(col: u32, thread: u32, number: bool) -> Look<'static> {
    let l = sailcloth(col, thread, 0.75, seam, |p| { let u = (p.x.abs() - 0.51) / 0.98; let (z0, z1) = (m::sail(saturate(u), 0.0).z, m::sail(saturate(u), 1.0).z); smoothstep(0.895, 0.905, (p.z - z0) / (z1 - z0).max(0.01)) });
    // brass eyelets along the oar, a dark hole and a worn ring
    let l = l.with(|s, o| { let q = vec2(s.p.x.abs(), s.p.z); for i in 0..m::EYES { let e = m::sail(m::eye(i), 0.055); let d = q.distance(vec2(e.x, e.z)); if d > 0.03 { continue } over(o, cov(d - 0.0155, s.px * 0.7), 0xB98A38, 0.38, 0.9); over(o, cov(d - 0.0085, s.px * 0.7), 0x1C1A1A, 0.9, 0.0); o.h += 0.0008 * smoothstep(0.0155, 0.012, d) * smoothstep(0.0085, 0.011, d); let lip = (-((d - 0.018) / 0.003).powi(2)).exp(); o.col = tint(o.col, -0.4 * lip) } });
    // boat number on the pale cloth, right wing: read from behind and above
    l.with(move |s, o| { if !number || s.p.x < 0.0 || s.gn.y < 0.0 { return } let c = m::sail(0.625, 0.52); let q = vec2(s.p.x - c.x + 0.055, c.z - s.p.z + 0.10) / 0.20; if q.x < -0.4 || q.x > 1.4 || q.y < -0.3 || q.y > 1.3 { return } stencil_on(o, 0.92 * cov(stencil("7", q, 0.11) * 0.20, s.px * 0.7), 0x26345A, s.p) })
}
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        c if c == m::CORAL.col && p.mat == Mat::MetalPainted => enamel(0xE2603F, 3),
        c if c == m::INK.col && p.mat == Mat::MetalPainted => enamel(0x2F4272, 5),
        c if c == m::CREAM.col && p.mat == Mat::MetalPainted => enamel(0xEBDFC5, 9).with(|s, o| { // name plate of the boat on the transom
            if s.gn.z < 0.8 || s.p.z < m::Z1 - 0.02 { return } for (sign, x) in [("K", -0.265), ("7", 0.115)] { let q = vec2(s.p.x - x, s.p.y - 1.40) / 0.150; stencil_on(o, 0.94 * cov(stencil(sign, q, 0.11) * 0.150, s.px * 0.7), 0x26345A, s.p) } }),
        c if is(p, m::SAIL) || c == 0x2A3B66 => cloth(if is(p, m::SAIL) { 0x2F4378 } else { 0x2A3B66 }, 0xD9CFB6, false),
        _ if is(p, m::PALE) => cloth(0xEFE5CD, 0xB9A77F, true),
        _ if is(p, m::MEND) => Look::new(0xD59A40, 0.86, 0.0).weave(Weave::Twill, 0.008, 0.9).mottle(0.3, 0.05, 4).light(0.8).with(|s, o| { let e = saturate(1.0 - s.ao); o.col = tint(o.col, -0.3 * e) }).dirt(0x5A3E1C, 0.8),
        _ if is(p, m::TELL) || c_eq(p, 0xF0684A) => Look::new(0xEC6748, 0.84, 0.0).weave(Weave::Plain, 0.006, 0.7).mottle(0.25, 0.08, 3).light(0.8).fade(0.5).with(|s, o| { let fold = 0.5 + 0.5 * (s.p.z * 19.0 + s.p.x * 6.0).sin(); let e = saturate(1.0 - s.ao); o.col = tint(o.col, -0.20 * fold - 0.25 * e); }),
        _ if is(p, m::ROPE) => rope(0xD8C79C, 0x5F4C30), _ if is(p, m::TARRED) => rope(0x7D603D, 0x33261A),
        _ if p.mat == Mat::Fabric => webbing(0x2B3A60),
        _ if is(p, m::OAR) => handled(wood(0xC2935F, 0x7A5231, 4), vec![(Vec3::ZERO, 0.12)], 0x4A3220, 0.5), _ if is(p, m::KEEL) => wood(0x7A5236, 0x3E281A, 6).streaks(0x2E2018, 0.3, 4),
        _ if p.mat == Mat::WoodPainted => wood(p.col, 0x6E4627, 8), _ if p.mat == Mat::Leather => leather(0x74482F), _ if p.mat == Mat::MetalBare => brass(),
        _ => rusty(Look::new(0x4B525C, 0.52, 0.7).mottle(0.3, 0.03, 5).light(0.7).chips(0x9AA0A4, 0.40, 1.0, 0.36, 6).dirt(0x1C1815, 0.8), 0.7, 13),
    }
}
fn c_eq(p: &PaintPart, c: u32) -> bool { p.col == c }
