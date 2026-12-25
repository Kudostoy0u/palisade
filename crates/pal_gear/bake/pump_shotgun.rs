//! Surfaces of the walnut-stocked pump shotgun (x right, y up, forward), metres.
use super::finish::{blued, of, soot, walnut, worn};
use super::*;
/// Dark steel as the engine needs it: little metal, or the plates mirror the ground and go black (L* 13 measured at 0.60, goal 30). The rims stay bright, `worn` lies above it.
fn dull(l: Look<'static>) -> Look<'static> { l.with(|_, o| { o.col *= 1.37; o.metal *= 0.30 }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f);
    match p.col {
        // blued steel, rubbed to grey along the receiver's belly where it is carried, long pump lines on the magazine tube, powder at the mouth
        0x42464B => soot(worn(dull(blued(-0.02, 0.055)), vec![(at(0.017, 0.002, 0.120), 0.008), (at(-0.017, 0.002, 0.120), 0.008), (at(0.0, 0.0506, 0.050), 0.006), (at(0.0, -0.0372, 0.065), 0.006), (at(0.0, 0.0195, 0.521), 0.007), (at(0.0, -0.0120, 0.521), 0.007)], 0.45), 0.640, 0.7215, 0.55).hands(vec![(at(0.0, 0.015, 0.170), 0.045)], 0.7)
            .with(|s, o| { let f = -s.p.z; if !(0.230..0.318).contains(&f) || s.p.y > 0.0185 { return } let a = (s.p.y - 0.0035).atan2(s.p.x.abs()); let st = fb(vec3(a * 24.0, f * 6.0, 3.0), 3, 43); let g = smoothstep(0.232, 0.250, f) * smoothstep(0.316, 0.290, f); bare(o, g * 0.42 + (st - 0.5) * 0.70, 0.56, 0x666A6E, 0.46, 1.0, st) }),
        // oiled walnut in the tone of the marksman rifle's stock (0x6D4930 is its middle): dark and smooth under the hands, bruised at toe and fore-end tips
        0x70452B => { let d = vec![(at(0.0, -0.105, -0.262), 0.012), (at(0.019, -0.020, 0.505), 0.008), (at(-0.019, -0.020, 0.505), 0.008), (at(0.0, 0.020, -0.255), 0.010)];
            walnut(-0.26, 0.04, 0.42).with(|_, o| { let c = o.col.lerp(hex(0x6D4930), 0.40); let grey = c.dot(vec3(0.3, 0.59, 0.11)); o.col = c.lerp(Vec3::splat(grey) * vec3(1.12, 1.0, 0.84), 0.18).min(Vec3::ONE) }).with(checkered).rub(d, 0x8E6444, 0.62, 0.0, 0.40).hands(vec![(at(0.0, 0.0, 0.0), 0.045), (at(0.0, -0.016, 0.410), 0.060), (at(0.0, 0.018, -0.150), 0.040)], 1.2) }
        _ => of(p, -0.03, 0.05).unwrap_or_else(|| other(p)),
    }
}
/// Two cut panels on the flanks of the fore-end: a thin border groove, inside it fine, even diamonds drawn out along the gun.
fn checkered(s: &Surf, o: &mut Px) {
    let (f, y) = (-s.p.z, s.p.y); if s.gn.x.abs() < 0.5 || !(0.33..0.49).contains(&f) { return } let (u, v) = (f - 0.4075, y - 0.0045); let soft = s.px * 0.7;
    let d = (u.abs() - 0.0680).max(v.abs() - 0.0125); let rim = cov(d.abs() - 0.0005, soft); let inside = cov(d + 0.0011, soft);
    let line = |a: f32| (((a / 0.0019).rem_euclid(1.0) - 0.5) * 2.0).abs(); let cut = smoothstep(0.50, 1.0, line(u * 0.42 + v * 0.91).max(line(u * 0.42 - v * 0.91))) * inside;
    o.h -= 0.00028 * cut + 0.00030 * rim; o.col = tint(tint(o.col, 0.10 * (inside - cut).max(0.0)), -(0.50 * cut + 0.55 * rim).min(0.6)); o.rough += 0.10 * cut;
}
