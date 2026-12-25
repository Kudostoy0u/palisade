//! STRIKER. Tenor: polished brass gone brown in its grooves, plum leather, dark oiled wood. Carvel: bronze, wool-blue leather, bright larch.
use super::*;
pub fn recipe(p: &SculptPart) -> Option<Look<'static>> {
    Some(match p.name {
        "clapper" => struck(finish("brass", [0xC08F42, 0x9A7450]), 0.262, 0.300, 0xE3C684, 0.80),
        "rings" => finish("brass", [0xC08F42, 0x9A7450]),
        "grip" => finish("leather", [0x54304A, 0x3C5876]),
        "handle" => finish("timber", [0x5A2F22, 0xB4855A]),
        "fork" => finish("steel", p.col).with(|s, o| {
            // temper colours where the stem went hot into the yoke: blue, violet, straw; the ends are ground and polished
            let behind = -s.p.z;
            let t = behind + 0.060 * (fbm3(s.p * 24.0, 4, 5) - 0.5);
            let band = |a: f32, b: f32| smoothstep(a - 0.030, a, t) * smoothstep(b + 0.030, b, t);
            o.col = o.col.lerp(hex(0x3F5578), 0.55 * smoothstep(0.140, 0.095, t));
            o.col = o.col.lerp(hex(0x6A4C74), 0.38 * band(0.130, 0.136));
            o.col = o.col.lerp(hex(0xB98A48), 0.36 * band(0.160, 0.172));
            let ground = smoothstep(0.296, 0.304, behind + 0.003 * (fbm3(s.p * 90.0, 2, 9) - 0.5));
            over(o, 0.9 * ground, 0xD6DADA, 0.20, 1.0);
            // pitch mark on the flat of the upper tine: a ring round a dot, three ticks beside it; no letter
            if s.n.x.abs() > 0.8 && s.p.y > HEAD {
                let (u, v) = (behind - 0.252, s.p.y - HEAD - 0.0498);
                let stroke = |cu: f32, cv: f32, hu: f32, hv: f32| ((u - cu).abs() - hu).max((v - cv).abs() - hv);
                let r = vec2(u, v).length();
                let d = ((r - 0.0040).abs() - 0.0007).min(r - 0.0013).min(stroke(0.0090, 0.0, 0.0007, 0.0040)).min(stroke(0.0125, 0.0, 0.0007, 0.0030)).min(stroke(0.0160, 0.0, 0.0007, 0.0020));
                let k = smoothstep(0.0004, -0.0003, d);
                over(o, 0.8 * k, 0x26221F, 0.80, 0.2);
                o.h -= 0.0005 * k;
            }
        }),
        _ => return None,
    })
}
