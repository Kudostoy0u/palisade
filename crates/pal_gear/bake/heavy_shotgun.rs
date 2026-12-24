//! Surfaces of the heavy combat shotgun (x right, y up, forward), metres.
use super::finish::{of, scraped, soot, worn};
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let Some(l) = of(p, 0.02, 0.13) else { return other(p) };
    match p.col {
        // the pump polishes the magazine tube in long lines; powder at the mouth
        0x42464B => soot(scraped(worn(l, vec![(at(0.0, 0.112, 0.774), 0.010)], 0.50), vec![(at(0.0200, 0.0915, 0.110), at(0.0200, 0.0915, 0.192), 0.0022)], 0.60), 0.700, 0.785, 0.55)
            .with(|s, o| { let f = -s.p.z; if !(0.575..0.70).contains(&f) || s.p.y > 0.0945 { return } let a = (s.p.y - 0.079).atan2(s.p.x.abs()); let st = fb(vec3(a * 24.0, f * 6.0, 3.0), 3, 41); let g = smoothstep(0.580, 0.600, f) * smoothstep(0.690, 0.640, f); bare(o, g * 0.44 + (st - 0.5) * 0.70, 0.56, 0x666A6E, 0.46, 1.0, st) }).text("S 1140", vec2(0.150, 0.0820), 0.0052, -1.0, 0x1B1D1F),
        0x54585C => soot(worn(l, vec![(at(0.0225, 0.128, 0.235), 0.008), (at(-0.0225, 0.128, 0.235), 0.008), (at(0.0225, 0.128, 0.575), 0.008), (at(-0.0225, 0.128, 0.575), 0.008)], 0.50), 0.520, 0.640, 0.35),
        0x303235 => l.hands(vec![(at(0.0, 0.0, 0.0), 0.036), (at(0.0, 0.045, 0.430), 0.060)], 1.0),
        _ => l,
    }
}
