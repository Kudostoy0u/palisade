//! Surfaces of the compact personal-defence weapon (x right, y up, forward), metres. The clear magazine has the paints of the bullpup rifle's.
use super::finish::{black_polymer, blunt, of, soot, worn};
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f);
    match p.col {
        // one smooth body, two halves meeting in the middle: polished inside both finger holes, dull where it is set down
        0x303235 => blunt(black_polymer(-0.050, 0.110), vec![(at(0.0, 0.080, -0.284), 0.018), (at(0.0, -0.036, -0.284), 0.018), (at(0.0, -0.052, -0.098), 0.016), (at(0.0, -0.036, 0.070), 0.014), (at(0.0, 0.122, 0.150), 0.010)], 0x505356)
            .hands(vec![(at(0.0, 0.0, 0.0), 0.036), (at(0.0, -0.030, 0.075), 0.030), (at(0.0, 0.025, -0.060), 0.026), (at(0.0, 0.082, -0.210), 0.045)], 1.5)
            .with(|s, o| { let g = (-(s.p.x / 0.0006).powi(2)).exp() * smoothstep(0.5, 0.9, s.gn.y.abs()); o.col = tint(o.col, -0.45 * g); o.h -= 0.00025 * g }).text("5 7031", vec2(-0.270, -0.0180), 0.0046, 1.0, 0x7E8082),
        0x42464B => soot(worn(of(p, 0.02, 0.14).unwrap_or_else(|| other(p)), vec![(at(0.028, 0.040, 0.116), 0.008), (at(-0.028, 0.040, 0.116), 0.008), (at(0.0, 0.140, 0.050), 0.009), (at(0.0, 0.140, 0.136), 0.009), (at(0.0, 0.053, 0.208), 0.006)], 0.45), 0.165, 0.2095, 0.60),
        0x3A342D | 0x28231F | 0x7A5E30 | 0x27425C => super::bullpup_rifle::look(p),
        _ => of(p, 0.0, 0.10).unwrap_or_else(|| other(p)),
    }
}
