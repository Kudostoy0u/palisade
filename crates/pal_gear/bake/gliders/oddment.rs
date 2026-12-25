//! ODDMENT: sun-bleached deck chair canvas, varnish that has let go of the beech, boat paint on the feet, sand in every corner.
use super::*;
use pal_gear::gliders::oddment as m;
pub fn recipe() -> Recipe { Recipe { glider: &m::GLIDER, look, density, grain } }
fn is(p: &PaintPart, q: pal_gear::tk::Pt) -> bool { p.col == q.col && p.mat == q.mat }
fn density(p: &PaintPart) -> f32 { if p.mat == Mat::Leather { 1.9 } else if is(p, m::CORAL) || is(p, m::CREAM) { 0.95 } else { 1.25 } }
fn grain(p: &PaintPart) -> Vec3 { if is(p, m::POLE) { Vec3::Z } else { Vec3::X } }
/// Canvas in stripes: `pin` = colour of the thin line woven into the pale ones.
fn sheet(col: u32, bleached: u32, pin: Option<u32>) -> Look<'static> {
    Look::new(col, 0.86, 0.0).mottle(0.12, 0.28, 3).mottle(0.10, 0.05, 6).weave(Weave::Plain, 0.0062, 0.8).with(move |s, o| {
        let (u, v) = (m::along_at(s.p.x), m::across_at(s.p.z)); let end = (2.0 * u - 1.0).abs(); let flat = v > 0.0 && v < 1.0;
        // the sun got at the ends and the middle of the seat, light comes through from below
        let n = fbm3(s.p * 5.0, 4, 9); let sun = saturate(0.30 + 0.55 * smoothstep(0.55, 0.95, end) + 0.9 * (n - 0.5)) * saturate(s.gn.y * 1.6); o.col = o.col.lerp(hex(bleached), 0.62 * sun); let under = smoothstep(0.10, -0.50, s.gn.y); o.col = o.col.lerp((o.col * vec3(1.45, 1.28, 1.05) + 0.04).min(Vec3::splat(0.92)), 0.55 * under);
        if let Some(c) = pin { if flat { for k in [0.22f32, 0.50, 0.78] { let k = cov((v - k).abs() * 0.79 - 0.0060, s.px * 0.6); o.col = o.col.lerp(hex(c), 0.85 * k) } } }
        // tension folds from the tacks, creases across the seat where people have sat, a hem along both edges
        let pull = smoothstep(0.52, 0.96, end); let f = (v * 74.0 + 3.0 * fbm3(vec3(u * 3.0, v * 16.0, 1.0), 2, 4)).sin() * pull; o.h += 0.0070 * f; o.col = tint(o.col, 0.20 * f);
        let c = fbm3(vec3(s.p.x * 11.0, s.p.z * 1.6, 2.0), 3, 15) - 0.5; let sit = (1.0 - pull) * smoothstep(0.02, 0.10, u.min(1.0 - u)); o.h += 0.0130 * c * sit; o.col = tint(o.col, 0.42 * c * sit);
        if flat { let e = v.min(1.0 - v) * 0.79; let st = cov((e - 0.034).abs() - 0.0030, s.px * 0.6) * smoothstep(0.66, 0.44, ((s.p.x / 0.030).fract().abs() - 0.5).abs() * 1.24); o.col = o.col.lerp(hex(0xF3E9D2), 0.8 * st); o.h += 0.0012 * st; let lip = (-((e - 0.040) / 0.004).powi(2)).exp(); o.col = tint(o.col, -0.28 * lip) }
        // brass tacks along both rails, the cloth dented round them
        for e in [0.030f32, 0.970] { let q = vec2((u - e) * 3.51, ((s.p.z / 0.052).fract().abs() - 0.5) * 0.052); let c = q.length(); if c > 0.03 || !flat { continue } let dent = (-(c / 0.014).powi(2)).exp(); o.h -= 0.0030 * dent; o.col = tint(o.col, -0.30 * dent); over(o, cov(c - 0.0085, s.px * 0.7), 0xB98A38, 0.40, 0.9) }
        // sand and salt settle in the low middle, one old ring of a cup
        let low = smoothstep(0.55, 0.10, end) * saturate(s.gn.y); let g = fbm3(s.p * 60.0, 4, 23); o.col = o.col.lerp(hex(0xCDB083), 0.30 * low * smoothstep(0.44, 0.80, g)); let q = vec2(u - 0.70, (v - 0.36) * 0.25).length() * 3.5; let ring = (-((q - 0.052) / 0.0055).powi(2)).exp() * smoothstep(0.35, 0.60, fbm3(s.p * 14.0, 2, 8)); o.col = o.col.lerp(hex(0x7A4E36), 0.42 * ring * saturate(s.gn.y));
    }).light(0.8).dirt(0x3A2A24, 0.65)
}
/// Beech with the last of its varnish: honey where it holds, grey and rough where weather got in, dark at the bolts and the ends.
fn beech(col: u32, dark: u32, seed: u32) -> Look<'static> {
    Look::new(col, 0.46, 0.0).timber(dark, 0.45, seed).mottle(0.20, 0.10, seed + 1).light(0.8).with(move |s, o| { let n = fbm3(vec3(s.p.x * 5.0, s.p.y * 16.0, s.p.z * 16.0), 4, seed + 7); let bare = smoothstep(0.50, 0.60, n + 0.22 * s.edge.max(0.0) + 0.16 * (s.gn.y - 0.3)); over(o, 0.60 * bare, 0xAC9A80, 0.88, 0.0); let lip = (-((n - 0.50) / 0.02).powi(2)).exp(); o.col = tint(o.col, -0.22 * lip) })
        .chips(0xD5B88F, 0.80, 0.0, 0.26, seed + 2).dirt(0x2A1B12, 0.85)
}
fn boat_paint() -> Look<'static> { Look::new(0x2F6A93, 0.40, 0.0).mottle(0.18, 0.12, 5).light(0.8).chips(0xC9A172, 0.80, 0.0, 0.40, 6).chips(0xE8DCC2, 0.60, 0.0, 0.30, 9).with(|s, o| { let g = fbm3(s.p * 24.0, 4, 23); o.col = o.col.lerp(hex(0xCDB083), 0.35 * smoothstep(0.52, 0.72, g)); o.rough += 0.2 * smoothstep(0.52, 0.72, g) }).dirt(0x1B2430, 0.8) }
fn look(p: &PaintPart) -> Look<'static> {
    if is(p, m::CORAL) { return sheet(0xDB4C36, 0xE98F72, None) } if is(p, m::CREAM) { return sheet(0xEFE2C6, 0xF4ECD9, Some(0x3A6E98)) }
    if is(p, m::MEND) { return Look::new(0x3F78A8, 0.88, 0.0).weave(Weave::Twill, 0.0085, 0.9).mottle(0.3, 0.05, 4).light(0.8).with(|s, o| { let k = smoothstep(0.30, 0.42, ((s.p.z / 0.040).rem_euclid(1.0) - 0.5).abs()); o.col = o.col.lerp(hex(0xEADFC8), 0.75 * k); o.col = tint(o.col, -0.3 * saturate(1.0 - s.ao)) }).dirt(0x1E2A38, 0.8) }
    if is(p, m::LEMON) { return Look::new(0xEBBE38, 0.95, 0.0).weave(Weave::Plain, 0.0100, 1.3).mottle(0.22, 0.07, 4).light(0.8).with(|s, o| { let n = fbm3(s.p * 90.0, 3, 6) - 0.5; o.h += 0.0030 * n; o.col = tint(o.col, 0.22 * n) }).dirt(0x7A5A20, 0.7) }
    if is(p, m::TRIM) { return rope(0x6E423A, 0x2E1A18) } if is(p, m::ROPE) { return rope(0xD8C79C, 0x5F4C30) } if is(p, m::TARRED) { return rope(0x7D603D, 0x33261A) } if is(p, m::DIPPED) { return boat_paint() } if is(p, m::BEECH) { return beech(0xC48D55, 0x7E5230, 4) } if is(p, m::POLE) { return handled(beech(0xAA7340, 0x633D22, 8), vec![(Vec3::ZERO, 0.12)], 0x4A3220, 0.5) }
    match p.mat { Mat::Fabric => webbing(p.col), Mat::Leather => leather(0x74482F),
        Mat::MetalBare => brass().with(|s, o| { let q = vec2(s.p.x - m::DISC.x, s.p.y - m::DISC.y); if q.length() > 0.07 || s.p.z < m::DISC.z - 0.002 { return } let k = cov(stencil("47", (q + vec2(0.036, 0.034)) / 0.062, 0.13) * 0.062, s.px * 0.7); o.h -= 0.0012 * k; over(o, 0.92 * k, 0x26201A, 0.7, 0.2); let ring = (-((q.length() - 0.058) / 0.0022).powi(2)).exp(); o.col = tint(o.col, -0.5 * ring) }),
        _ => rusty(Look::new(0x4B525C, 0.52, 0.7).mottle(0.3, 0.03, 5).light(0.7).chips(0x7E8285, 0.42, 1.0, 0.36, 6).dirt(0x1C1815, 0.8), 0.7, 13) }
}
