//! BELLCANOPY: heavy plum silk quilted at the seams and bleached on its shoulders, a copper-coloured lining, polished and stained brass, dark oak.
use super::*;
use pal_gear::gliders::bellcanopy as m;
pub fn recipe() -> Recipe { Recipe { glider: &m::GLIDER, look, density, grain } }
fn is(p: &PaintPart, q: pal_gear::tk::Pt) -> bool { p.col == q.col && p.mat == q.mat }
fn density(p: &PaintPart) -> f32 { if p.mat == Mat::Leather { 1.9 } else if is(p, m::PLUM) || is(p, m::GOLD) { 1.05 } else if is(p, m::LINING) { 0.55 } else if is(p, m::MEND) { 1.3 } else { 1.2 } }
fn grain(p: &PaintPart) -> Vec3 { if is(p, m::OAK) || p.mat == Mat::MetalBare { Vec3::X } else { Vec3::Y } }
/// Place on the bell: distance to the nearest seam, metres down the cloth, share across the gore.
fn place(p: Vec3) -> (f32, f32, f32) { let p = m::local(p); let q = vec2(p.x / m::HALF_X, p.z / m::HALF_Z); let w = ((q.x.atan2(q.y) - m::TWIST) / std::f32::consts::TAU * m::GORES as f32).rem_euclid(1.0); let r = vec2(p.x, p.z).length(); (w.min(1.0 - w) * r * std::f32::consts::TAU / m::GORES as f32, r - p.y, w) }
/// Quilted silk. `deep` = the tone in the folds.
fn silk(col: u32, deep: u32, thread: u32, inside: bool) -> Look<'static> {
    Look::new(col, 0.58, 0.0).mottle(0.16, 0.30, 3).mottle(0.10, 0.045, 6).weave(Weave::Twill, 0.0060, 0.55).with(move |s, o| {
        let (d, along, w) = place(s.p); let own = m::local(s.p);
        // folds radiate from the seams where the thread draws the cloth together, long ones run down the gore
        let near = (-(d / 0.085)).exp() * smoothstep(0.016, 0.034, d); let pucker = (along * 78.0 + 2.6 * fbm3(s.p * 8.0, 2, 5)).sin() * near; o.h += 0.0060 * pucker; o.col = tint(o.col, 0.24 * pucker);
        let long = fbm3(vec3(d * 20.0, along * 1.7, own.x.signum() * 3.0 + own.z.signum()), 3, 15) - 0.5; o.h += 0.0070 * long; o.col = tint(o.col, 0.30 * long);
        o.col = o.col.lerp(hex(deep), 0.50 * (-(d / 0.055)).exp());
        // quilting: two rows of heavy thread down every gore, sunk into a channel that draws small folds; one more row beside the tape
        let width = vec2(own.x, own.z).length() * std::f32::consts::TAU / m::GORES as f32; let q = (w - 1.0 / 3.0).abs().min((w - 2.0 / 3.0).abs()) * width; let sew = |d: f32| cov(d - 0.0034, s.px * 0.6) * smoothstep(0.66, 0.44, ((along / 0.034).fract() - 0.5).abs() * 1.24);
        if !inside { let ch = (-(q / 0.013).powi(2)).exp(); o.h -= 0.0040 * ch; o.col = tint(o.col, -0.34 * ch); o.ao *= 1.0 - 0.25 * ch; let k = smoothstep(0.004, 0.016, q) * (-(q / 0.045)).exp(); let f = (along * 105.0 + 3.0 * fbm3(s.p * 9.0, 2, 6)).sin() * k; o.h += 0.0045 * f; o.col = tint(o.col, 0.20 * f); }
        let st = sew((d - 0.034).abs()).max(if inside { 0.0 } else { sew(q) }); o.col = o.col.lerp(hex(thread), 0.90 * st); o.h += 0.0018 * st;
        if inside { return }
        // bleached where the sun stands on the shoulder, dusty where the lip has lain on the ground, water marks between
        let n = fbm3(s.p * 5.5, 4, 9); let sun = smoothstep(m::TOP - 0.30, m::TOP - 0.03, own.y) * smoothstep(0.25, 0.75, n + 0.2); o.col = tint(o.col, 0.20 * sun); o.rough += 0.14 * sun;
        let low = smoothstep(m::RIM + 0.22, m::RIM, own.y); let g = fbm3(s.p * 21.0, 4, 23); o.col = o.col.lerp(hex(0xB59C86), 0.22 * low * smoothstep(0.46, 0.70, g)); o.rough += 0.12 * low;
    }).light(0.8).dirt(0x1C121B, 0.75)
}
/// Cast and hammered brass: polished on the edges, brown in the hollows, a little green where water stands.
fn bell_brass() -> Look<'static> { Look::new(0xB8863A, 0.42, 0.95).mottle(0.22, 0.09, 8).light(0.8).with(|s, o| {
    // hammer marks, brown tone that stayed in the hollows, verdigris only where water stands
    let own = m::local(s.p); if vec2(own.x, own.z).length() > 0.45 && own.y < m::RIM + 0.20 && own.y > m::RIM - 0.20 { // the band: a groove along each edge and rivets that hold it to the cloth
        let (v, wide, c) = m::band(own); for e in [0.024, wide - 0.024] { let g = (-((v * wide - e) / 0.0042).powi(2)).exp(); o.h -= 0.0030 * g; o.col = tint(o.col, -0.50 * g); o.ao *= 1.0 - 0.35 * g; }
        let k = cov(c - 0.0150, s.px * 0.7); o.h += 0.0050 * k * (1.0 - (c / 0.0150).powi(2)).max(0.0).sqrt(); o.col = tint(o.col, 0.25 * k); let ring = (-((c - 0.0180) / 0.0035).powi(2)).exp(); o.col = tint(o.col, -0.45 * ring); o.rough += 0.1 * ring }
    let d = fbm3(s.p * 30.0, 2, 17) - 0.5; o.h += 0.0016 * d; o.col = tint(o.col, 0.12 * d); let low = 1.0 - s.ao;
    let n = fbm3(s.p * 13.0, 4, 12); over(o, 0.42 * smoothstep(0.46, 0.90, n + 0.55 * low), 0x6A4A22, 0.62, 0.8); let v = fbm3(s.p * 34.0, 4, 31); over(o, 0.60 * smoothstep(0.70, 0.92, v + 0.75 * low), 0x55705F, 0.84, 0.1);
    let e = saturate(s.edge); o.col = o.col.lerp(hex(0xD0A352), 0.45 * e); o.rough -= 0.12 * e }).dirt(0x2C1F10, 0.8) }
fn wood(col: u32, dark: u32, seed: u32) -> Look<'static> { Look::new(col, 0.64, 0.0).timber(dark, 0.9, seed).mottle(0.24, 0.10, seed + 1).light(0.8).chips(0xC4A27C, 0.80, 0.0, 0.28, seed + 2).dirt(0x21150F, 0.85) }
fn look(p: &PaintPart) -> Look<'static> {
    if is(p, m::PLUM) { return silk(0x5E213B, 0x300F1E, 0xCFA04E, false) } if is(p, m::GOLD) { return silk(0xC98A28, 0x84511A, 0x5C2039, false) } if is(p, m::LINING) { return silk(0xC48A68, 0x7D4C3C, 0x5A2A48, true) }
    if is(p, m::MEND) { return Look::new(0x4C5367, 0.88, 0.0).weave(Weave::Twill, 0.0085, 0.9).mottle(0.3, 0.05, 4).light(0.8).with(|s, o| { let e = saturate(1.0 - s.ao); o.col = tint(o.col, -0.3 * e) }).dirt(0x1E2230, 0.8) }
    if is(p, m::HEM) { return Look::new(0x262230, 0.86, 0.0).weave(Weave::Twill, 0.010, 1.0).mottle(0.35, 0.06, 4).light(0.8).with(|s, o| { let g = fbm3(s.p * 18.0, 4, 41); let low = saturate(-s.gn.y + 0.3); o.col = o.col.lerp(hex(0x7A6A60), 0.40 * low * smoothstep(0.44, 0.66, g)) }).dirt(0x15131A, 0.8) }
    if is(p, m::ROPE) { return rope(0xD8C79C, 0x5F4C30) } if is(p, m::TARRED) { return rope(0x7D603D, 0x33261A) }
    match p.mat { Mat::Fabric => webbing(p.col), Mat::Leather => leather(0x5E323A), Mat::MetalBare => bell_brass(), Mat::WoodPainted if is(p, m::OAK) => handled(wood(0x8A6040, 0x46291A, 4), vec![(Vec3::ZERO, 0.12)], 0x33211A, 0.5), Mat::WoodPainted => wood(0xB78858, 0x74492A, 8),
        _ => rusty(Look::new(0x4B525C, 0.52, 0.7).mottle(0.3, 0.03, 5).light(0.7).chips(0x7E8285, 0.42, 1.0, 0.36, 6).dirt(0x1C1815, 0.8), 0.7, 13) }
}
