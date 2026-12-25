//! Surfaces of the hand-carried minigun (x right, y up, forward), metres.
use super::finish::{of, scraped, soot, worn};
use super::*;
/// Thin bare lines along the rims, broken up, never patches: `place` (x, height, forward) says where, 0..1.
fn rims(l: Look<'static>, place: fn(Vec3) -> f32, seed: u32) -> Look<'static> { l.with(move |s, o| { let q = vec3(s.p.x, s.p.y, -s.p.z); let k = place(q).max(clamp_rim(q)); if k <= 0.01 { return }
    let e = if clamp_rim(q) > 0.0 { 1.0 } else { smoothstep(0.16, 0.34, s.edge) }; let t = k * e * smoothstep(0.30, 0.50, fb(s.p * 36.0, 3, seed)); o.col = o.col.lerp(hex(0x94979A), 0.90 * t); o.rough = lerp(o.rough, 0.42, t); o.metal = lerp(o.metal, 0.55, t) }) }
/// The two edges of each barrel clamp, 1.3 mm wide.
fn clamp_rim(q: Vec3) -> f32 { let r = vec2(q.x, q.y - 0.100).length(); if !(0.0465..0.0505).contains(&r) { return 0.0 } [(0.8106, 0.0110), (0.5736, 0.0180), (0.3320, 0.0070)].iter().map(|(f, h)| 1.0 - smoothstep(0.0009, 0.0017, ((q.z - f).abs() - h + 0.0006).abs())).fold(0.0, f32::max) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let Some(l) = of(p, -0.02, 0.22) else { return other(p) };
    match p.col {
        // barrels: straw to blue behind the front clamp, powder at the mouths
        0x42464B => rims(soot(l.with(|s, o| { let f = -s.p.z; if f > 0.62 && s.p.y < 0.16 { heat(o, f + 0.010 * (fb(s.p * 40.0, 2, 3) - 0.5), 0.655, 0.780, 0.26) } }), 0.790, 0.850, 0.60), |q| ((q.y > 0.140 && (0.255..0.470).contains(&q.z)) || q.z > 0.8440) as u32 as f32, 71).hands(vec![(at(0.0, 0.06, 0.05), 0.02)], 0.8),
        // housing: rubbed where the flange, the case spout and the clamps stand out
        0x54585C => scraped(rims(l, |q| ((0.040..0.312).contains(&q.z) && q.y > 0.040) as u32 as f32, 73), [-1.0f32, 1.0].iter().flat_map(|x| [(at(x * 0.0615, 0.085, 0.300), at(x * 0.0615, 0.116, 0.300), 0.0030), (at(x * 0.049, 0.088, 0.814), at(x * 0.049, 0.112, 0.814), 0.0024)]).chain([(at(-0.018, 0.1610, 0.300), at(0.018, 0.1610, 0.300), 0.0030), (at(0.0675, 0.088, 0.106), at(0.0675, 0.112, 0.106), 0.0034)]).collect(), 0.60),
        // ammunition box: scraped at its lower corners and lid, stencilled by us in the free field between the ribs
        0x5A5F3C => worn(rims(l, |q| smoothstep(0.036, 0.046, q.x.abs()) * smoothstep(0.044, 0.060, (q.y + 0.078).abs()) * smoothstep(0.056, 0.074, (q.z - 0.175).abs()), 77), vec![(at(0.052, -0.150, 0.088), 0.010), (at(0.052, -0.150, 0.262), 0.010), (at(-0.052, -0.150, 0.088), 0.010), (at(-0.052, -0.150, 0.262), 0.010), (at(-0.052, -0.016, 0.200), 0.007), (at(0.052, -0.016, 0.110), 0.007)], 0.55).text("7.62 LINKED", vec2(0.128, -0.100), 0.0100, 1.0, 0xB5A67E).text("LOT 22", vec2(0.153, -0.122), 0.0085, 1.0, 0xB5A67E).text("LOT 22", vec2(0.2165, -0.090), 0.0062, -1.0, 0xB5A67E),
        0x303235 => l.hands(vec![(at(0.0, 0.0, 0.0), 0.036)], 1.0), 0x282A2C => l.hands(vec![(at(0.0, 0.258, 0.358), 0.045)], 1.0),
        _ => l,
    }
}
