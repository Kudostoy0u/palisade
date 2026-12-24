//! WATER GAUGE: enamelled frame and water staff, copper with verdigris in its creases, a red tap worn by fingers. The glass keeps the engine's glass.
use super::*;
use pal_gear::wear::gauge as m;
pub fn hero() -> Hero<'static> {
    let mut h = Hero::new("gear/backpack_gauge", 1024); add(&mut h, "g", m::body(), look, |p| match p.col { 0xCDC6B4 => 1.5, 0x2B3A55 => 1.4, 0x4A3B55 => 0.8, _ => 1.0 }, |_| Vec3::Y);
    h.part(Part::new("pane", m::pane(), Src::Own).look(Look::new(0xBFE3E0, 0.05, 0.0)).density(0.12))
}
fn copper(col: u32) -> Look<'static> { Look::new(col, 0.36, 1.0).mottle(0.38, 0.022, 8).brushed(0.35, 3).light(0.7)
    .with(|s, o| { let n = fbm3(s.p * 60.0, 3, 5); over(o, 0.45 * smoothstep(0.50, 0.68, n), 0x6A3F2C, 0.55, 0.8) }).chips(0xD49A74, 0.26, 1.0, 0.42, 6)
    .with(|s, o| { let n = fbm3(s.p * 85.0, 4, 7); let t = smoothstep(0.62, 0.78, n * 0.75 + 0.75 * (1.0 - s.ao) + 0.25 * (-s.edge).max(0.0)); over(o, 0.70 * t, if n > 0.5 { 0x5E9484 } else { 0x3F6E64 }, 0.88, 0.0) }) }
fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        0x3F454D => Look::new(0x4A5564, 0.46, 0.0).mottle(0.18, 0.05, 4).grain(0.0010, 0.35, 2).fall(0x37414E, -0.33, 0.05, 0.40).light(0.85).chips(0x8D9396, 0.38, 0.9, 0.30, 11).dirt(0x1C1C1D, 0.85),
        // fired enamel: glossy, crazed, blown off at the screws and edges down to black iron with a rusty ring
        0xCDC6B4 => Look::new(0xEEE7D4, 0.24, 0.0).mottle(0.08, 0.04, 3).light(0.55).with(|s, o| { let (a, b, _) = worley2(s.q / 0.0085, 6); let c = smoothstep(0.05, 0.0, b - a); o.col = o.col.lerp(hex(0x9A8F78), 0.28 * c); let screw = [vec2(0.031, m::LOW - 0.009), vec2(0.057, m::LOW - 0.009), vec2(0.031, m::HIGH + 0.009), vec2(0.057, m::HIGH + 0.009)].iter().map(|q| q.distance(s.p.truncate())).fold(1.0, f32::min); let n = fbm3(s.p * 210.0, 4, 12); let e = (0.0085 - screw) / 0.0085 + 0.8 * (n - 0.5) + 0.55 * s.edge.max(0.0); over(o, 0.8 * smoothstep(0.24, 0.32, e), 0x8A5130, 0.85, 0.0); let k = smoothstep(0.36, 0.40, e); over(o, k, 0x2A2726, 0.62, 0.3); o.h -= 0.0002 * k }).dirt(0x7B6848, 0.35),
        0x2B3A55 => Look::new(0x26344E, 0.28, 0.0).light(0.4),
        0x946C57 => copper(0xAD6E4E), 0x785A4D => copper(0x84543F),
        0xA55743 => Look::new(0xBE4F35, 0.42, 0.0).mottle(0.18, 0.02, 4).light(0.85).chips(0x9BA0A2, 0.36, 0.95, 0.09, 12).dirt(0x35160F, 0.85),
        0x4A3B55 => Look::new(0x4B3E54, 0.90, 0.0).weave(Weave::Plain, 0.0022, 0.9).mottle(0.2, 0.03, 3).light(0.9).fade(0.6).dirt(0x211A26, 0.8),
        0x483226 => Look::new(0x503A2F, 0.66, 0.0).mottle(0.35, 0.03, 7).hide(0.0045, 0.5).light(0.9).chips(0x84604A, 0.66, 0.0, 0.22, 4).dirt(0x20140D, 0.85),
        _ => Look::new(p.col, 0.6, 0.0).light(0.8).dirt(0x2A211B, 0.6),
    }
}
