//! Surfaces of the shoulder-fired rocket launcher (x right, y up, forward), metres.
use super::finish::{of, soot, walnut, worn};
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let Some(l) = of(p, -0.03, 0.17) else { return other(p) };
    match p.col {
        // tube: the back blast blackens the funnel, the launch charge the mouth; rubbed where bands and sight ears stand out
        0x42464B => soot(soot(worn(l, vec![(at(0.0, 0.163, -0.1915), 0.008), (at(0.0, 0.148, -0.744), 0.010), (at(0.0637, 0.120, -0.744), 0.010), (at(-0.0637, 0.120, -0.744), 0.010), (at(0.0, 0.0565, -0.744), 0.012), (at(-0.044, 0.110, -0.030), 0.008), (at(0.0, 0.050, 0.068), 0.008)], 0.50), -0.600, -0.735, 0.70), 0.150, 0.206, 0.50),
        // sleeve and grips, brown rather than red: oiled by hands, dents pale, singed towards the funnel
        0x70452B => walnut(-0.03, 0.17, 0.42).with(|_, o| { let grey = o.col.dot(vec3(0.3, 0.59, 0.11)); o.col = o.col.lerp(Vec3::splat(grey) * vec3(1.12, 1.0, 0.84), 0.30) }).hands(vec![(at(0.0, 0.0, 0.0), 0.036), (at(0.0, 0.030, -0.1525), 0.040), (at(0.0, 0.158, -0.260), 0.050)], 1.2).with(|s, o| { let f = -s.p.z; let t = 0.40 * smoothstep(-0.46, -0.565, f + 0.03 * (fb(s.p * 30.0, 3, 71) - 0.5)); o.col = o.col.lerp(hex(0x1E1510), t); o.rough += 0.15 * t }),
        // warhead: painted sheet metal, lot marking by us, paint chipped at its widest ring
        0x5A5F3C => worn(l, vec![(at(0.0, 0.163, 0.395), 0.006), (at(0.042, 0.112, 0.402), 0.006), (at(-0.041, 0.128, 0.388), 0.005)], 0.40).text("L T 19", vec2(0.300, 0.1260), 0.0110, 1.0, 0xC9B98C).with(|s, o| round_o(s, o, 0.300, 1.0)).text("L T 19", vec2(0.356, 0.1260), 0.0110, -1.0, 0xC9B98C).with(|s, o| round_o(s, o, 0.356, -1.0)),
        _ => l,
    }
}
/// The O of "LOT 19": the stencil font draws it square, which reads as a D on the curved sheet metal. Same place, size and paint as the font's.
fn round_o(s: &Surf, o: &mut Px, f0: f32, side: f32) {
    if s.gn.x * side < 0.6 { return } let h = 0.0110; let q = fy(s.p); let u = vec2((q.x - f0) * side, q.y - 0.1260) / h - vec2(0.78 + 0.25, 0.5); let d = ((vec2(u.x, u.y - u.y.clamp(-0.22, 0.22)).length() - 0.29).abs() - 0.085) * h;
    let k = cov(d, s.px * 0.7); let n = fb(s.p * 120.0, 3, 77); o.h -= 0.00022 * k; o.col = o.col.lerp(hex(0xC9B98C), k * lerp(0.55, 1.0, smoothstep(0.10, 0.35, n))); o.ao *= 1.0 - 0.25 * k;
}
