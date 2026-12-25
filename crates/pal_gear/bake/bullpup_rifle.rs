//! Surfaces of the olive bullpup rifle (x right, y up, forward), metres; places from the modeller's table.
use super::finish::{blunt, blued, moulded, of, parkerised, soot, worn};
use super::*;
/// Dark steel as the engine needs it: little metal, or the plates mirror the ground and go black (L* 14 measured at 0.60, goal 30). The rims stay bright, `worn` lies above it.
fn dull(l: Look<'static>) -> Look<'static> { l.with(|_, o| { o.col *= 1.12; o.metal *= 0.30 }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let l = |f0: f32, y0: f32, f1: f32, y1: f32| (vec2(f0, y0), vec2(f1, y1));
    match p.col {
        // stock: two shells joined along the middle, butt plate, dull corners where it is set down
        0x454B34 => super::finish::dots(super::finish::dots(blunt(moulded(p.col, 0.62, 0x32372A, -0.060, 0.090), vec![(at(0.0, 0.073, -0.333), 0.020), (at(0.0, -0.059, -0.296), 0.018), (at(0.019, 0.020, -0.080), 0.012), (at(-0.019, 0.020, -0.080), 0.012), (at(0.0, -0.050, 0.207), 0.014), (at(0.0, 0.010, -0.110), 0.016), (at(0.0, 0.0, -0.335), 0.024)], 0x6A7052)
            .rub([1.0f32, -1.0].iter().flat_map(|k| [(at(k * 0.0155, 0.017, -0.088), 0.007), (at(k * 0.0155, 0.014, -0.120), 0.006), (at(k * 0.0155, 0.011, -0.152), 0.007), (at(k * 0.0200, 0.050, -0.330), 0.012), (at(k * 0.0170, -0.030, -0.305), 0.012)]).collect(), 0x7C8262, 0.80, 0.0, 0.58)
            .hands(vec![(at(0.0, 0.0, 0.0), 0.034), (at(0.0, -0.045, 0.060), 0.020), (at(0.0, -0.020, 0.095), 0.016), (at(0.0, 0.092, -0.200), 0.045)], 1.4).seams(vec![l(-0.324, 0.090, -0.319, 0.052), l(-0.319, 0.052, -0.288, -0.059)], 0.0008).with(|s, o| { let g = (-(s.p.x / 0.0007).powi(2)).exp() * smoothstep(0.5, 0.9, s.gn.y.abs()); o.col = tint(o.col, -0.45 * g); o.h -= 0.0003 * g })
            .text("0862", vec2(0.092, 0.0725), 0.0050, 1.0, 0x9C9A86), 1.0, vec![(0.037, 0.055, 0.0016, 0xE4E2DC)]), -1.0, vec![(0.037, 0.055, 0.0016, 0xB03A2A)]),
        0x42464B => soot(worn(dull(parkerised(0.050, 0.180)), vec![(at(0.020, 0.071, 0.080), 0.006), (at(-0.020, 0.071, 0.060), 0.008), (at(-0.020, 0.071, 0.110), 0.008), (at(-0.020, 0.071, 0.160), 0.007), (at(0.0, 0.166, -0.030), 0.012)], 0.42), 0.405, 0.465, 0.55),
        0x303235 => of(p, 0.0, 0.10).unwrap_or_else(|| blued(0.0, 0.1)).hands(vec![(at(-0.033, 0.095, 0.180), 0.012)], 1.0),
        // smoky clear polymer: smooth, a little sky in it, light through the edges
        0x3A342D => Look::new(p.col, 0.34, 0.0).mottle(0.18, 0.03, 4).fall(0x2A251F, -0.12, 0.02, 0.4).light(0.6).with(|s, o| { let e = smoothstep(0.15, 0.6, s.edge); o.col = o.col.lerp(hex(0x6A5B45), 0.35 * e) }).scuffs(0x6B6051, 0.018, 0.35, 61).dirt(0x1A1712, 0.6),
        0x28231F => Look::new(p.col, 0.26, 0.0).with(|s, o| { let t = saturate(s.n.y * 0.5 + 0.5); o.col = o.col.lerp(hex(0x4A4438), 0.4 * t) }),
        // cartridges seen THROUGH the smoky wall, here and on the compact SMG with the magazine on top: the one exception to finish 9 (0xB08A4A),
        // darker and duller by what the smoke takes away
        0x7A5E30 => Look::new(0x6B5430, 0.42, 0.3).mottle(0.18, 0.004, 5).light(0.7),
        0x27425C => glass(),
        _ => of(p, 0.0, 0.10).unwrap_or_else(|| other(p)),
    }
}
