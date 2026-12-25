//! Surfaces of the two charge cells (long axis y, front of the large one at -z), metres.
use super::finish::{pad, parkerised};
use super::grappler::{enamel, steel_grey};
use super::*;
pub fn small(p: &PaintPart) -> Look<'static> { look(p, -0.0350, 0.0172, 4.0, 0.060) }
pub fn big(p: &PaintPart) -> Look<'static> { look(p, -0.0890, 0.0218, 8.0, 0.125) }
/// Plates start at `y0`, stand `pitch` apart, `n` of them; the whole reaches from -`half` to `half`.
fn look(p: &PaintPart, y0: f32, pitch: f32, n: f32, half: f32) -> Look<'static> {
    match p.col {
        // glowing plates: pale and hot at the bottom, deep towards the top, so the charge is seen to rise; brighter rims, fine current lines
        0x35D6E8 => Look::new(0x35D6E8, 0.28, 0.0).with(move |s, o| {
            let i = ((s.p.y - y0) / pitch).floor().clamp(0.0, n - 1.0); let k = i / (n - 1.0); let f = ((s.p.y - y0) / pitch - i - 0.5).abs(); o.col = hex(0x9DF4FB).lerp(hex(0x1192C6), k);
            let line = smoothstep(0.55, 0.80, fb(vec3(s.p.x * 150.0, s.p.y * 1100.0, s.p.z * 150.0), 3, 5)); o.col = o.col.lerp(hex(0x0A6E9C), 0.35 * line); let rim = smoothstep(0.24, 0.33, f); o.col = o.col.lerp(hex(0xD6FCFF), 0.45 * rim); o.rough += 0.2 * line
        }),
        // moulded bakelite with its marbling, dull at the corners, polished by hands on top
        0x5A3448 => Look::new(0x5A3448, 0.42, 0.0).mottle(0.18, 0.030, 3).with(|s, o| { let v = fb(s.p * vec3(40.0, 90.0, 40.0) + 3.0 * fb(s.p * 22.0, 2, 12), 4, 13); o.col = o.col.lerp(hex(0x87566A), 0.45 * smoothstep(0.55, 0.85, v)).lerp(hex(0x2F1824), 0.40 * smoothstep(0.45, 0.15, v)) }).fall(0x3A2030, -half, half, 0.35).light(0.6).chip(0x9A7082, 0.7, 0.0, 0.46, 14).dirt(0x1E1318, 0.7),
        0x7C8387 => steel_grey(-half, half).with(|_, o| o.col *= 1.30).chip(0x8A8F92, 0.36, 1.0, 0.52, 15),
        0x42464B => parkerised(-half, half),
        0xB08A4A => brass(),
        0xEE6345 => enamel(0xD9583C, 0x96381F, -half, half).chip(0x3A2030, 0.60, 0.0, 0.95, 16).dirt(0x2E1710, 0.6),
        // insulators: glazed, fine cracks, dust between the ribs
        0xE9DDC3 => Look::new(0xE6DCC6, 0.20, 0.0).mottle(0.10, 0.012, 4).with(|s, o| { let (a, b, _) = worley2(s.q / 0.0042 + vec2(noise2(s.q * 500.0, 5), noise2(s.q * 500.0, 6)) * 0.4, 61); let c = smoothstep(0.045, 0.0, b - a) * 0.55; o.col = o.col.lerp(hex(0x8A7757), c); o.rough += 0.2 * c }).light(0.6).dirt(0x5A4A34, 0.9),
        _ if p.mat == Mat::Rubber => pad(),
        _ => other(p),
    }
}
