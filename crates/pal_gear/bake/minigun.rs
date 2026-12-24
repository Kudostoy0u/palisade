//! Surfaces of the hand-carried minigun (x right, y up, forward), metres.
use super::finish::{of, scraped, soot, worn};
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let Some(l) = of(p, -0.02, 0.22) else { return other(p) };
    match p.col {
        // barrels: straw to blue behind the front clamp, powder at the mouths
        0x42464B => soot(l.with(|s, o| { let f = -s.p.z; if f > 0.62 && s.p.y < 0.16 { heat(o, f + 0.010 * (fb(s.p * 40.0, 2, 3) - 0.5), 0.655, 0.780, 0.26) } }), 0.790, 0.850, 0.60).hands(vec![(at(0.0, 0.06, 0.05), 0.02)], 0.8),
        // housing: rubbed where the flange, the case spout and the clamps stand out
        0x54585C => scraped(l, [-1.0f32, 1.0].iter().flat_map(|x| [(at(x * 0.0615, 0.085, 0.300), at(x * 0.0615, 0.116, 0.300), 0.0030), (at(x * 0.049, 0.088, 0.814), at(x * 0.049, 0.112, 0.814), 0.0024)]).chain([(at(-0.018, 0.1610, 0.300), at(0.018, 0.1610, 0.300), 0.0030), (at(0.0675, 0.088, 0.106), at(0.0675, 0.112, 0.106), 0.0034)]).collect(), 0.60),
        // ammunition box: scraped at its lower corners and lid, stencilled by us in the free field between the ribs
        0x5A5F3C => worn(l, vec![(at(0.052, -0.150, 0.088), 0.010), (at(0.052, -0.150, 0.262), 0.010), (at(-0.052, -0.150, 0.088), 0.010), (at(-0.052, -0.150, 0.262), 0.010), (at(-0.052, -0.016, 0.200), 0.007), (at(0.052, -0.016, 0.110), 0.007)], 0.55).text("7.62 LINKED", vec2(0.128, -0.100), 0.0100, 1.0, 0xB5A67E).text("LOT 22", vec2(0.153, -0.122), 0.0085, 1.0, 0xB5A67E).text("LOT 22", vec2(0.2165, -0.090), 0.0062, -1.0, 0xB5A67E),
        0x303235 => l.hands(vec![(at(0.0, 0.0, 0.0), 0.036)], 1.0), 0x282A2C => l.hands(vec![(at(0.0, 0.258, 0.358), 0.045)], 1.0),
        _ => l,
    }
}
