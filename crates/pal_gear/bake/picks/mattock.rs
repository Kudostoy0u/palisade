//! MATTOCK. Samphire: steel bleached by salt with a cream band across the blade. Clinker: a fire iron, sooty, a yellow band, its edge still showing heat colours.
use super::*;
pub fn recipe(p: &SculptPart) -> Option<Look<'static>> {
    Some(match p.name {
        "blade" => painted(finish("steel", [0x858B8C, 0x4A4441]), behind_edge, 0.0525, 0.0675, [0xE9DFC4, 0xD9A02E]).with(|s, o| {
            // salt bloom low on the steel; soot instead on the fire iron
            let n = smoothstep(0.58, 0.85, fbm3(s.p * 36.0, 4, 71) + 0.60 * (1.0 - s.ao));
            if s.way == 0 { over(o, 0.30 * n, 0xCFCCC0, 0.80, 0.1) } else { over(o, 0.55 * n, 0x2B2524, 0.90, 0.0) }
        }),
        "edge" => finish("steel_edge", [0xB4BABA, 0x8E8A86]).with(|s, o| if s.way == 1 {
            // straw, then violet blue, as the steel ran away from the fire
            let t = behind_edge(s.p) + 0.004 * (fbm3(s.p * 60.0, 3, 5) - 0.5);
            o.col = o.col.lerp(hex(0xB48A4E), 0.55 * smoothstep(0.012, 0.024, t));
            o.col = o.col.lerp(hex(0x5A5478), 0.55 * smoothstep(0.024, 0.036, t));
        }),
        "scales" => finish("timber", [0x5C3323, 0x3A2A24]),
        _ => return None,
    })
}
/// Distance from the cutting edge backwards.
fn behind_edge(p: Vec3) -> f32 { let y = p.y - HEAD - 0.005; 0.302 - 2.0 * y * y - p.z }
