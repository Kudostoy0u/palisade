//! CONDUCTOR. Fetch: slate and ink, cream glaze, coral ring. Dogwatch: matt charcoal, dark glaze, lamp yellow.
use super::*;
pub fn recipe(p: &SculptPart) -> Option<Look<'static>> {
    Some(match p.name {
        "prongs" => finish("forged", [0x4E5765, 0x43464B]).with(|s, o| {
            // the flash: temper colours towards the tip, the tip itself bare and frozen bright
            let t = s.p.z + 0.012 * (fbm3(s.p * 40.0, 3, 5) - 0.5);
            let heat = smoothstep(0.190, 0.225, t);
            over(o, 0.55 * heat * (1.0 - smoothstep(0.235, 0.255, t)), 0x54507E, 0.45, 0.8);
            over(o, 0.60 * smoothstep(0.228, 0.248, t) * (1.0 - smoothstep(0.255, 0.272, t)), 0xA9763F, 0.42, 0.9);
            over(o, 0.70 * smoothstep(0.262, 0.284, t), 0xA7A9A8, 0.40, 1.0);
        }),
        "hub" => finish("cast", [0x3A465A, 0x3B3E44]),
        "ceramic" => finish("ceramic", [0xE6DAC0, 0x565A62]),
        "ring" => finish("enamel", [0xE0685A, 0xE2AE3A]),
        "terminal" => finish("copper", [0xB87444, 0xB5803F]).with(|s, o| {
            // burnt brown at the point, where the current left it
            over(o, 0.65 * smoothstep(0.232, 0.258, -s.p.z + 0.012 * (fbm3(s.p * 60.0, 3, 5) - 0.5)), 0x4A342A, 0.55, 0.6);
        }),
        "handle" => finish("resin", [0xDDD2BA, 0x8E9296]),
        "grip" => finish("rubber", [0x283042, 0x2C2E33]),
        _ => return None,
    })
}
