//! STRIKER: the clapper of a harbour bell on a gentleman's stick. A heavy turned brass clapper strikes, a two-tined tuning fork of spring steel
//! trails, both let into one iron yoke; the handle is dark turned wood held by five brass rings, with a brass ball at the foot. Our own design.
//! Everything is lathe work with crisp steps, so the marks of use stand out: the clapper is flattened and bruised where it meets the bell.
use super::kit::*;
use pal_core::math::{fbm3, smoothstep};
use pal_core::*;

const BRASS: u32 = 0xC08F42; const YOKE: u32 = 0x3C3F47; const FORK: u32 = 0x8C9599; const WOOD: u32 = 0x5A2F22; const STEEL: u32 = 0x767E83; const HIDE: u32 = 0x3B2530;
/// The clapper's axis lies a little above the middle of the yoke.
const AXIS: f32 = HEAD + 0.004;
/// Flat worn onto the clapper's nose.
const NOSE: f32 = 0.303;

pub const PICK: Pick = Pick { mesh: "gear/pickaxe_striker", title: "Striker", line: "The clapper of a harbour bell, tuned by the fork behind it.", parts, sockets: sockets(AXIS, NOSE) };

/// Lathe profile along the blow: (distance ahead of the handle, radius), straight between the points.
const CLAPPER: [(f32, f32); 13] = [(0.040, 0.0270), (0.062, 0.0290), (0.066, 0.0235), (0.110, 0.0185), (0.150, 0.0215), (0.186, 0.0400), (0.206, 0.0590), (0.216, 0.0680), (0.236, 0.0700), (0.246, 0.0640), (0.268, 0.0560), (0.290, 0.0400), (0.304, 0.0260)];
fn profile(f: f32) -> f32 {
    let w = CLAPPER.windows(2).find(|w| f <= w[1].0).unwrap_or(&CLAPPER[CLAPPER.len() - 2..]);
    lerp(w[0].1, w[1].1, ((f - w[0].0) / (w[1].0 - w[0].0)).clamp(0.0, 1.0))
}
fn clapper(p: V, hi: bool) -> f32 {
    let f = -p.z;
    let r = vec2(p.x, p.y - AXIS).length();
    // the average over 12 mm rounds the corners of the profile
    let smooth = (0..5).map(|i| profile(f + (i as f32 - 2.0) * 0.003)).sum::<f32>() / 5.0;
    let mut d = si((r - smooth) * 0.62, (0.044 - f).max(f - NOSE), 0.004);
    // three turned beads on the neck, one deep groove behind the rim
    for (at, big) in [(0.072, 0.0265), (0.082, 0.0245), (0.158, 0.0250)] { d = su(d, vec2(r - big + 0.0045, f - at).length() - 0.0045, 0.0015) }
    d = ss(d, vec2(r - 0.0700, f - 0.2105).length() - 0.0028, 0.0012);
    if hi {
        d += 0.0002 * fbm3(p * 40.0, 2, 3);
        d = dents(d, p, &[(vec3(0.030, AXIS + 0.012, -0.296), 0.0095), (vec3(-0.018, AXIS + 0.030, -0.296), 0.0085), (vec3(0.012, AXIS - 0.034, -0.292), 0.0090), (vec3(0.066, AXIS + 0.022, -0.230), 0.0080),
            (vec3(0.040, AXIS + 0.056, -0.226), 0.0070), (vec3(-0.062, AXIS + 0.034, -0.228), 0.0085), (vec3(0.052, AXIS - 0.044, -0.236), 0.0075), (vec3(-0.044, AXIS - 0.054, -0.226), 0.0070)]);
    }
    d
}
/// Forged yoke: a stout block with a waist, a collar below that takes the wood, a cap above, and cheeks that swallow the two arms.
fn yoke(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let side = 0.0345 - 0.10 * (q.z.abs() - 0.024).max(0.0);
    let mut d = si(si(q.x - side, q.y.abs() - 0.0410 + 0.18 * (q.z.abs() - 0.020).max(0.0), 0.007), q.z.abs() - 0.0500, 0.006);
    // the one clipped corner of everything made on the Shoals: upper edge, trailing side
    d = si(d, (q.y + q.z) * FRAC_1_SQRT_2 - 0.0480, 0.003);
    d = su(d, cyl(q, vec3(0.0, 0.004, -0.0500), 2, 0.0330, 0.0070, 0.003), 0.004);
    d = su(d, cyl(q, vec3(0.0, 0.002, 0.0480), 2, 0.0280, 0.0075, 0.003), 0.004);
    let round = vec2(p.x, q.z).length();
    d = su(d, si(round - lerp(0.0265, 0.0330, ((q.y + 0.105) / 0.07).clamp(0.0, 1.0)), (q.y + 0.0700).abs() - 0.0380, 0.004), 0.012);
    d = su(d, cyl(q, vec3(0.0, -0.1040, 0.0), 1, 0.0305, 0.0060, 0.0025), 0.003);
    // raised panel on both cheeks
    d = ss(d, si(rbox(q, vec3(side, 0.0, 0.0), vec3(0.0030, 0.0270, 0.0270), 0.003), -rbox(q, vec3(side, 0.0, 0.0), vec3(0.02, 0.0215, 0.0215), 0.004), 0.002), 0.001);
    if hi {
        d = forged(d, p, 9);
        d = dents(d, q, &[(vec3(0.032, 0.040, -0.030), 0.0080), (vec3(0.034, -0.038, 0.026), 0.0070), (vec3(0.030, 0.030, 0.045), 0.0065)]);
    }
    d * 0.9
}
/// Tuning fork: a stem out of the yoke, a round shoulder, two square tines that spread a little; their ends are ground to chisels.
fn fork(p: V, hi: bool) -> f32 {
    let (y, f) = (p.y - HEAD - 0.002, p.z);
    let arm = 0.0420 + 0.05 * (f - 0.130).max(0.0);
    let t = ((f - 0.130) / 0.200).clamp(0.0, 1.0);
    let (wide, thick) = (lerp(0.0165, 0.0135, t), lerp(0.0122, 0.0094, t));
    let mut tine = si(p.x.abs() - wide, (y.abs() - arm).abs() - thick, 0.003);
    tine = si(tine, 0.128 - f, 0.002);
    // chisel ends: ground away on the inside
    tine = si(tine, (f - 0.338) * 0.90 + (arm + thick - y.abs()) * 0.42, 0.0015);
    let shoulder = si(si((vec2(f - 0.130, y).length() - 0.0420).abs() - 0.0122, p.x.abs() - 0.0165, 0.003), f - 0.130, 0.002);
    let stem = si(cyl(p, vec3(0.0, HEAD + 0.002, 0.070), 2, 0.0150, 0.0280, 0.002), 0.044 - f, 0.001);
    let mut d = su(tine.min(shoulder), stem, 0.010);
    if hi {
        d += 0.0004 * (facet(p, 0.012, 23) - 0.45);
        d = dents(d, p, &[(vec3(0.012, HEAD + 0.062, 0.262), 0.0060), (vec3(0.014, HEAD - 0.040, 0.205), 0.0060), (vec3(-0.012, HEAD + 0.040, 0.300), 0.0055), (vec3(0.0, HEAD - 0.064, 0.318), 0.0055)]);
    }
    d * 0.9
}
/// Radii of the turned handle: a slight belly under the palm, slimmer between the rings.
fn body(p: V) -> f32 {
    let k = 1.0 + 0.07 * (-((p.y - 0.005) / 0.060).powi(2)).exp() + 0.05 * (-((p.y + 0.150) / 0.040).powi(2)).exp();
    oval(p, 0.0195 * k, 0.0220 * k)
}
fn handle(p: V, hi: bool) -> f32 {
    let d = span(body(p), p, FOOT - 0.004, HEAD - 0.060, 0.004);
    if hi { dents(woody(d, p, 3), p, &[(vec3(0.0200, 0.232, 0.004), 0.0070), (vec3(0.0060, 0.170, 0.0215), 0.0080), (vec3(-0.0190, 0.140, -0.006), 0.0070)]) } else { d }
}
/// Heights of the rings, their half length.
const RINGS: [(f32, f32); 5] = [(0.292, 0.0090), (0.196, 0.0060), (0.092, 0.0085), (-0.092, 0.0060), (-0.192, 0.0085)];
fn rings(p: V, hi: bool) -> f32 {
    let core = body(p);
    let mut d = 1.0f32;
    for (y, h) in RINGS {
        d = d.min(span(core - 0.0032, p, y - h, y + h, 0.0015));
        d = su(d, vec2(core - 0.0030, level(p, y) - h + 0.0020).length() - 0.0024, 0.001);
        d = su(d, vec2(core - 0.0030, level(p, y) + h - 0.0020).length() - 0.0024, 0.001);
    }
    // turned foot: a neck and a ball, flattened where it is set down
    let c = vec3(0.0, FOOT - 0.0230, sweep(FOOT - 0.0230));
    let foot = su(sphere(p, c, 0.0270), span(core - 0.0045, p, FOOT - 0.006, FOOT + 0.016, 0.003), 0.004);
    d = d.min(si(foot, c.y - 0.0230 - p.y, 0.002));
    if hi { d += 0.0003 * fbm3(p * 60.0, 2, 13); d = dents(d, p, &[(c + vec3(0.022, -0.010, 0.012), 0.0075), (c + vec3(-0.006, -0.016, 0.022), 0.0070), (c + vec3(0.017, 0.006, -0.020), 0.0060)]) }
    d * 0.9
}
/// Thin plum leather between the middle rings, sewn shut along the back.
fn grip(p: V, hi: bool) -> f32 {
    let core = body(p);
    let mut d = span(core - 0.0024, p, -0.0855, 0.0830, 0.0015);
    let seam = vec2(p.x, p.z - sweep(p.y) + 0.0245).length();
    if hi {
        d += 0.0004 * fbm3(p * 110.0, 2, 7) + 0.0011 * smoothstep(0.0020, 0.0004, seam);
        let stitch = ((p.y / 0.0068).fract() + 1.0).fract();
        d -= 0.0009 * smoothstep(0.0016, 0.0006, (p.x.abs() - 0.0042).abs()) * smoothstep(0.02, 0.0, seam - 0.004) * smoothstep(0.15, 0.30, stitch) * smoothstep(0.90, 0.75, stitch);
    }
    d
}
/// Pins and wedge that hold it together: two cross pins with peened heads, the wedge in the eye, set screw of the fork.
fn fittings(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = hex(q, vec3(0.0355, 0.0, 0.0), 0, 0.0115, 0.0045).min(cyl(q, vec3(0.0400, 0.0, 0.0), 0, 0.0058, 0.0050, 0.0015));
    d = d.min(rivet(q, vec3(0.0285, -0.0780, 0.0), Vec3::X, 0.0072));
    d = d.min(rivet(q, vec3(0.0, 0.0405, 0.0220), Vec3::Y, 0.0060));
    d = d.min(rbox(q, vec3(0.0, 0.0440, -0.006), vec3(0.0165, 0.0070, 0.0032 + 0.10 * (q.y - 0.038).max(0.0)), 0.001));
    if hi { d += 0.0003 * facet(p, 0.0050, 31) }
    d
}

fn parts() -> Vec<Def> {
    vec![
        part("clapper", "brass", (Mat::MetalBare, BRASS), within(0.080, HEAD - 0.076, HEAD + 0.084, -0.312, -0.036), (0.0022, 3200, 0.0010), clapper).lengthwise(),
        part("yoke", "forged", (Mat::GunMetal, YOKE), within(0.045, HEAD - 0.118, HEAD + 0.050, -0.064, 0.062), (0.0020, 1900, 0.0010), yoke),
        part("fork", "steel", (Mat::MetalBare, FORK), within(0.024, HEAD - 0.080, HEAD + 0.084, 0.036, 0.346), (0.0018, 1700, 0.0009), fork).lengthwise(),
        part("handle", "timber", (Mat::WoodPainted, WOOD), within(0.030, FOOT - 0.010, HEAD - 0.052, -0.034, 0.066), (0.0024, 800, 0.0012), handle),
        part("rings", "brass", (Mat::MetalBare, BRASS), within(0.036, FOOT - 0.056, 0.310, -0.036, 0.068), (0.0017, 2700, 0.0008), rings),
        part("grip", "leather", (Mat::Leather, HIDE), within(0.030, -0.092, 0.090, -0.034, 0.036), (0.0020, 800, 0.0008), grip),
        part("fittings", "steel", (Mat::MetalBare, STEEL), within(0.052, HEAD - 0.094, HEAD + 0.058, -0.020, 0.034), (0.0014, 800, 0.0007), fittings),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn striker_fits_the_swing() { super::check(&super::PICK) }
}
