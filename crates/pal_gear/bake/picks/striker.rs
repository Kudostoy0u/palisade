//! STRIKER. Tenor: polished brass gone brown in its grooves, plum leather, dark oiled wood. Carvel: bronze, wool-blue leather, bright larch.
use super::*;
pub fn recipe(p: &SculptPart) -> Option<Look<'static>> {
    Some(match p.name {
        "clapper" => struck(finish("brass", [0xC08F42, 0x9A7450]), 0.262, 0.300, 0xE3C684, 0.80),
        "rings" => finish("brass", [0xC08F42, 0x9A7450]),
        "grip" => finish("leather", [0x54304A, 0x3C5876]),
        "handle" => finish("timber", [0x5A2F22, 0xB4855A]),
        "fork" => finish("steel", p.col).with(|s, o| {
            // blued by the forge at the shoulder, bright at the ground ends
            let behind = -s.p.z;
            let t = smoothstep(0.215, 0.150, behind + 0.03 * (fbm3(s.p * 30.0, 3, 5) - 0.5));
            o.col = o.col.lerp(hex(0x4A5468), 0.55 * t);
            o.col = o.col.lerp(hex(0xC9CECF), 0.8 * smoothstep(0.310, 0.330, behind));
        }),
        _ => return None,
    })
}
