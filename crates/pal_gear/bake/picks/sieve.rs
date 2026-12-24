//! SIEVE, for Oddment only: a tin basket scoured by sand, lemon tape, honey bamboo with darker joints.
use super::*;
pub fn recipe(p: &SculptPart) -> Option<Look<'static>> {
    Some(match p.name {
        "basket" => rusty(finish("steel", p.col), 0.55, 47).with(|s, o| {
            let t = smoothstep(0.262, 0.290, s.p.z);
            o.col = o.col.lerp(hex(0xC9CDCB), 0.6 * t);
        }),
        "cane" => held(Look::new(p.col, 0.42, 0.0).mottle(0.30, 0.10, 4).light(0.95).wear(0xD9BE8A, 0.5, 0.0, 0.25, 3).dirt(0x3A2716, 0.85), 0x5E3F20, 0.4).with(|s, o| {
            let fibre = noise3(vec3(s.p.x * 700.0, s.p.y * 14.0, s.p.z * 700.0), 5) - 0.5;
            o.col = tint(o.col, 0.22 * fibre);
            let u = (s.p.y + 0.0260) / 0.0900;
            let joint = ((u - u.round()) * 0.0900).abs();
            o.col = o.col.lerp(hex(0x7A5228), 0.65 * smoothstep(0.0070, 0.0015, joint));
            o.col = o.col.lerp(hex(0x8E9A4E), 0.12 * smoothstep(0.5, 0.7, fbm3(s.p * vec3(20.0, 5.0, 20.0), 2, 7)));
        }),
        "tape" => finish("webbing", p.col).with(|s, o| over(o, 0.35 * smoothstep(0.45, 0.70, fbm3(s.p * 40.0, 3, 9)), 0x8C7430, 0.92, 0.0)),
        _ => return None,
    })
}
