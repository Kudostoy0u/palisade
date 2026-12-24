//! ADZE. Trig: survey steel, honey and walnut layers, a ranging band in red and white. Strake: hull blue-black and white layers, red below.
use super::*;
pub fn recipe(p: &SculptPart) -> Option<Look<'static>> {
    Some(match p.name {
        "blade" => struck(finish("steel", [0x8A9296, 0x6E767D]), 0.262, 0.274, 0xCBD0D1, 0.75),
        "socket" => finish("cast", [0x434951, 0x2F3B4C]),
        "poll" => finish("timber_z", [0x9A6A3C, 0x7E3A32]),
        "handle" => {
            let layers = finish("timber", [0xB98A54, 0x34465A]).with(|s, o| {
                // every second of the five layers, 9 mm each along the blow
                let d = -s.p.z - bent(s.p.y);
                let k = ((d / 0.0090 + 0.5).floor() as i32).clamp(-2, 2);
                if k.rem_euclid(2) == 1 { let c = hex([0x6B4128, 0xD8CDB4][s.way.min(1)]); let g = o.col.dot(vec3(0.3, 0.59, 0.11)) * 0.9 + 0.55; o.col = o.col.lerp(c * g, 0.92) }
            });
            let red = painted(layers, |p| p.y, 0.1100, 0.1400, [0xB23A34, 0xB23A34]);
            painted(red, |p| p.y, 0.1400, 0.1700, [0xEDE5D2, 0xEDE5D2])
        }
        _ => return None,
    })
}
/// The handle's forward sweep, as in the kit.
fn bent(y: f32) -> f32 { pal_gear::picks::kit::sweep(y) }
