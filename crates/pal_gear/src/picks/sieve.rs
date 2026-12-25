//! SIEVE: a beachcomber's scoop, made at home for finding things and good for hitting them. A drilled steel basket with teeth on its lower lip
//! strikes; a two-pronged digging claw trails. It is held by a cast knuckle, a strap over the top and an honest hose clamp on a bamboo pole with
//! cloth tape for the hands and a bottle cap nailed under the foot. Our own design, for the beach set Oddment.
use super::kit::*;
use pal_core::math::{fbm3, smoothstep};
use pal_core::*;
use std::sync::LazyLock;

const TIN: u32 = 0xA3AAAB; const KNUCKLE: u32 = 0x4B4440; const CLAW: u32 = 0x5A5450; const CANE: u32 = 0xC49A55; const TAPE: u32 = 0xE0BE3C; const STEEL: u32 = 0x8B9296;
/// Longest tooth of the lower lip, and the lip's height relative to the head.
const REACH: f32 = 0.302; const LIP: f32 = -0.0665;

pub const PICK: Pick = Pick { mesh: "gear/pickaxe_sieve", title: "Sieve", line: "Finds coins on the beach. Finds everything else as well.", parts, sockets: sockets(HEAD + LIP, 0.299) };

/// Radius of the basket at `f` ahead of the handle.
fn wide(f: f32) -> f32 { lerp(0.0540, 0.0675, ((f - 0.090) / 0.200).clamp(0.0, 1.0)) }
fn basket(p: V, hi: bool) -> f32 {
    let f = -p.z;
    let q = vec2(p.x, p.y - HEAD);
    let (r, a) = (q.length(), q.y.atan2(q.x));
    let side = r - wide(f);
    // eleven teeth on the lower lip, none above; three are bent or worn short
    let turn = a * 16.0 / TAU + 4.0;
    let tooth = smoothstep(0.10, 0.62, 1.0 - 2.0 * (turn - turn.round()).abs());
    let worn = 1.0 - 0.30 * ((turn.round() as i32 * 7).rem_euclid(5) == 1) as i32 as f32;
    let front = 0.2680 + (REACH - 0.2680) * tooth * worn * smoothstep(0.20, -0.10, a.sin());
    let mut d = si(side.abs() - 0.0021, (f - front).max(0.0860 - f), 0.0012);
    // bottom, and two beads rolled in to stiffen the wall
    d = su(d, si(r - wide(0.090), (f - 0.0890).abs() - 0.0026, 0.002), 0.006);
    for at in [0.1020, 0.2560] { d = su(d, vec2(side, f - at).length() - 0.0040, 0.003) }
    // four staggered rows of drilled holes
    for i in 0..4 {
        let row = 0.1280 + 0.0330 * i as f32;
        let u = a * 12.0 / TAU + 0.5 * (i % 2) as f32;
        d = ss(d, vec2((u - u.round()) * TAU / 12.0 * wide(row), f - row).length() - 0.0086, 0.0012);
    }
    if hi {
        d += 0.0003 * fbm3(p * 60.0, 2, 3);
        d = dents(d, p, &[(vec3(0.052, HEAD + 0.030, -0.145), 0.0110), (vec3(-0.046, HEAD - 0.036, -0.176), 0.0120), (vec3(0.040, HEAD - 0.048, -0.240), 0.0100), (vec3(0.014, HEAD + 0.062, -0.205), 0.0110)]);
    }
    d * 0.9
}
/// Knuckle: sleeve on the pole, neck to the basket, strap over its top.
fn knuckle(p: V, hi: bool) -> f32 {
    let q = vec3(p.x, p.y - HEAD, p.z);
    let mut d = rbox(q, V::ZERO, vec3(0.0265, 0.0360, 0.0310), 0.009);
    d = su(d, cyl(q, vec3(0.0, -0.0560, 0.0), 1, 0.0262, 0.0300, 0.004), 0.010);
    d = su(d, cone(q, vec3(0.0, 0.0, -0.020), vec3(0.0, 0.0, -0.070), 0.0230, 0.0260), 0.008);
    d = su(d, cyl(q, vec3(0.0, 0.0, -0.0800), 2, 0.0400, 0.0050, 0.003), 0.008);
    let strap = |z: f32| if z > -0.080 { lerp(0.0600, 0.0400, smoothstep(-0.080, -0.015, z)) } else { wide(-z) + 0.0048 };
    d = su(d, si((q.y - strap(q.z)).abs() * 0.85 - 0.0026, (q.x.abs() - 0.0120).max(q.z + 0.006).max(-0.226 - q.z), 0.002), 0.004);
    if hi { d = dents(cast(d, p, 61), p, &[(vec3(0.026, HEAD + 0.026, 0.014), 0.0085), (vec3(0.024, HEAD - 0.030, -0.018), 0.0080), (vec3(0.004, HEAD + 0.040, -0.004), 0.0080)]) }
    d * 0.95
}
static PRONG: LazyLock<Vec<(V, f32)>> = LazyLock::new(|| curve(&[(vec3(0.0050, 0.002, 0.020), 0.0120), (vec3(0.0110, 0.010, 0.075), 0.0110), (vec3(0.0200, 0.006, 0.125), 0.0100), (vec3(0.0260, -0.018, 0.168), 0.0085), (vec3(0.0280, -0.058, 0.190), 0.0045)], 7));
fn claw(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = bar(q, &PRONG, 0.0004);
    d = su(d, cyl(q, vec3(0.0, 0.004, 0.0400), 2, 0.0200, 0.0110, 0.004), 0.006);
    if hi { d = dents(forged(d, p, 63), q, &[(vec3(0.020, 0.015, 0.110), 0.0070), (vec3(0.018, 0.010, 0.046), 0.0070)]) }
    d
}
/// Bamboo: a joint every nine centimetres with its ring and the hollow below it.
fn body(p: V) -> f32 {
    let u = (p.y + 0.0260) / 0.0900;
    let joint = (u - u.round()) * 0.0900;
    let ring = 0.0022 * (-(joint / 0.0030).powi(2)).exp() - 0.0009 * (-((joint + 0.0080) / 0.0050).powi(2)).exp();
    oval(p, 0.0180, 0.0195) - ring
}
fn cane(p: V, hi: bool) -> f32 {
    let mut d = span(body(p), p, FOOT - 0.0060, HEAD - 0.0400, 0.003);
    if hi {
        d += 0.0003 * fbm3(vec3(p.x * 260.0, p.y * 7.0, p.z * 260.0), 2, 5);
        d = dents(d, p, &[(vec3(0.017, 0.198, 0.006), 0.0080), (vec3(-0.017, 0.126, 0.005), 0.0085), (vec3(0.004, 0.262, -0.019), 0.0080)]);
    }
    d * 0.9
}
/// Cloth tape, lapped by half, its loose end lifting a little.
fn tape(p: V, hi: bool) -> f32 {
    let core = oval(p, 0.0186, 0.0201);
    let d = strapped(p, core, -0.0560, 0.0700, 0.0034, 0.0165, hi).min(strapped(p, core, -0.2000, -0.1000, 0.0034, 0.0165, hi));
    d.min(si(rbox(p, vec3(0.0205, 0.0660, 0.0060), vec3(0.0011, 0.0075, 0.0120), 0.0006), core - 0.0052, 0.001))
}
/// Rivets, hose clamp with its screw, bottle cap under the foot.
fn fittings(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = 1.0f32;
    for z in [-0.1120, -0.1520, -0.2100] { d = d.min(rivet(q, vec3(0.0, wide(-z) + 0.0070, z), V::Y, 0.0058)) }
    for a in [0.6f32, 2.1, 3.7, 5.2] { d = d.min(rivet(p, vec3(a.cos() * 0.0330, HEAD + a.sin() * 0.0330, -0.0745), V::Z, 0.0050)) }
    d = d.min(hex(q, vec3(0.0265, 0.0020, 0.0), 0, 0.0100, 0.0045));
    // clamp: slotted band, screw housing on the right, screw across it
    let round = vec2(p.x, p.z).length();
    d = d.min(si((round - 0.0274).abs() - 0.0014, (q.y + 0.0660).abs() - 0.0072, 0.001));
    d = d.min(rbox(p, vec3(0.0300, HEAD - 0.0660, 0.0), vec3(0.0050, 0.0088, 0.0100), 0.002));
    d = d.min(cyl(p, vec3(0.0325, HEAD - 0.0660, 0.0030), 2, 0.0050, 0.0170, 0.001)).min(hex(p, vec3(0.0325, HEAD - 0.0660, 0.0210), 2, 0.0066, 0.0030));
    // bottle cap: 21 crimps
    let low = level(p, FOOT - 0.0060);
    let out = vec2(p.x, p.z - sweep(p.y));
    let crimp = 0.0011 * (out.y.atan2(out.x) * 21.0).sin() * smoothstep(-0.0030, 0.0040, low);
    d = d.min(si((out.length() - 0.0215 - crimp - 0.12 * low.max(0.0)) * 0.9, (low - 0.0050).max(-0.0035 - low), 0.0015));
    if hi { d += 0.0002 * facet(p, 0.0050, 31) }
    d
}

fn parts() -> Vec<Def> {
    let (iron, bare) = (Mat::GunMetal, Mat::MetalBare);
    vec![
        part("basket", "steel", (bare, TIN), within(0.078, HEAD - 0.078, HEAD + 0.078, -0.308, -0.080), (0.0017, 6600, 0.0010), basket).lengthwise(),
        part("knuckle", "cast", (iron, KNUCKLE), within(0.046, HEAD - 0.092, HEAD + 0.076, -0.232, 0.038), (0.0020, 1700, 0.0010), knuckle),
        part("claw", "forged", (iron, CLAW), within(0.042, HEAD - 0.070, HEAD + 0.030, 0.024, 0.202), (0.0019, 1300, 0.0010), claw).lengthwise(),
        part("cane", "cane", (Mat::WoodPainted, CANE), within(0.026, FOOT - 0.014, HEAD - 0.034, -0.026, 0.054), (0.0020, 1500, 0.0010), cane),
        part("tape", "tape", (Mat::Fabric, TAPE), within(0.028, -0.206, 0.078, -0.028, 0.046), (0.0017, 1700, 0.0008), tape),
        part("fittings", "steel", (bare, STEEL), within(0.044, FOOT - 0.018, HEAD + 0.082, -0.220, sweep(FOOT) + 0.030), (0.0014, 1900, 0.0008), fittings),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn sieve_fits_the_swing() { super::check(&super::PICK) }
}
