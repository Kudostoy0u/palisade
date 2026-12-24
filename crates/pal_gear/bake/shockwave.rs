//! Surfaces of the push charge (long axis y, tear ring at -z), metres.
use super::finish::{pad, parkerised};
use super::grappler::enamel;
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    match p.col {
        // both bells the same from either end: they darken towards the waist, not towards the ground
        0xE9DDC3 => enamel(0xDED2B8, 0x9C8A6B, -1.0, -0.9).with(|s, o| { let t = 1.0 - smoothstep(0.026, 0.052, s.p.y.abs()); o.col = o.col.lerp(hex(0xA59373), 0.50 * t); o.rough += 0.08 * t }).chip(0x5A5E61, 0.50, 0.7, 0.40, 23).strike(0x5A5E61, 0.50, 0.7, 0.36, 26).text("AIR", vec2(-0.0085, 0.0400), 0.0080, 1.0, 0x3B4668).text("AIR", vec2(0.0085, 0.0400), 0.0080, -1.0, 0x3B4668).dirt(0x3A2E20, 0.9),
        // lip, spokes, collars and ring: bare metal that has been dropped, scratched all round
        0x7C8387 => Look::new(0x6A6F73, 0.42, 0.90).mottle(0.10, 0.014, 6).brushed(0.7, 4).light(0.55).sheen(0.50).with(|s, o| { let a = s.p.z.atan2(s.p.x); let n = fb(vec3(a * 5.0, s.p.y * 900.0, 1.0), 3, 12); let t = smoothstep(0.62, 0.74, n) * smoothstep(0.036, 0.042, vec2(s.p.x, s.p.z).length()); o.col = o.col.lerp(hex(0x7E8285), 0.8 * t); o.rough -= 0.06 * t; let dent = smoothstep(0.76, 0.86, fb(s.p * 210.0, 2, 14)) * saturate(s.edge * 2.0); o.col = o.col.lerp(hex(0x4A4D50), 0.35 * dent); o.h -= 0.00012 * dent }).dirt(0x241C13, 0.85),
        0xEE6345 => enamel(0xD9583C, 0x96381F, -1.0, -0.9).text("PULL", vec2(-0.0095, -0.0030), 0.0060, 1.0, 0xE9DDC3).text("PULL", vec2(0.0095, -0.0030), 0.0060, -1.0, 0xE9DDC3).chip(0xC9B998, 0.55, 0.0, 0.64, 24).hands(vec![(vec3(0.0, 0.0, -0.040), 0.014)], 1.0).dirt(0x2E1710, 0.9),
        0x42464B => parkerised(-1.0, -0.9),
        _ if p.mat == Mat::Rubber => pad().hands(vec![(vec3(0.0, 0.0, 0.029), 0.022)], 0.8),
        _ => other(p),
    }
}
