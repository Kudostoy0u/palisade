//! GAFF: the tool of the reed cutters and oyster beds. A heavy rake of six square tines, worn to different lengths, strikes; one big boat hook with
//! a ball for a point trails. The rake's crossbar hangs in a forged Y that is pinned through the shaft and lashed as well. The shaft is weathered
//! ash under tarred rope: close turns where the hands hold, open turns between them, a spliced loop at the foot. Our own design.
use super::kit::*;
use pal_core::math::{fbm3, smoothstep};
use pal_core::*;
use std::sync::LazyLock;

const IRON: u32 = 0x474C52; const TINE: u32 = 0x7C8488; const SHAFT: u32 = 0x9A8262; const TAR: u32 = 0x3A2F28; const LINE: u32 = 0x4F6B86; const BRASS: u32 = 0xB48A45;
/// Middle of the crossbar ahead of the handle, and its height relative to the head.
const BAR: f32 = 0.150; const MID: f32 = -0.012;
/// Tines from the lowest to the highest: how far each one still reaches.
const TINES: [f32; 6] = [0.268, 0.290, 0.302, 0.299, 0.281, 0.293];
fn tine_y(i: usize) -> f32 { MID + (i as f32 - 2.5) * 0.0370 }

pub const PICK: Pick = Pick { mesh: "gear/pickaxe_gaff", title: "Gaff", line: "Tarred rope, sharp tines, and a hook for whatever floats past.", parts, sockets: sockets(HEAD + MID - 0.0225, 0.300) };

/// The two arms mirror each other about this height; the curve of the upper one, measured from there.
const ARM_MID: f32 = MID;
static ARM: LazyLock<Vec<(V, f32)>> = LazyLock::new(|| curve(&[(vec3(0.0, 0.016, 0.000), 0.0180), (vec3(0.0, 0.030, -0.040), 0.0155), (vec3(0.0, 0.049, -0.078), 0.0138), (vec3(0.0, 0.0555, -0.115), 0.0132), (vec3(0.0, 0.0555, -BAR), 0.0135)], 6));
/// Y-socket: a cone round the shaft, two arms to the crossbar, the crossbar itself and the root of the hook.
fn fork(p: V, hi: bool) -> f32 {
    let q = vec3(p.x, p.y - HEAD, p.z);
    let r = vec2(q.x, q.z).length();
    let mut d = si(r - lerp(0.0245, 0.0290, ((q.y + 0.105) / 0.090).clamp(0.0, 1.0)), (q.y + 0.0350).abs() - 0.0720, 0.005);
    for y in [-0.1010, 0.0310] { d = su(d, cyl(q, vec3(0.0, y, 0.0), 1, 0.0300, 0.0050, 0.002), 0.003) }
    let arms = bar(vec3(q.x, (q.y - ARM_MID).abs(), q.z), &ARM, 0.0004);
    d = su(d, si(arms, q.x.abs() - 0.0110, 0.003), 0.012);
    let beam = rbox(q, vec3(0.0, MID, -BAR), vec3(0.0135, 0.1080, 0.0130), 0.004);
    d = su(d, beam, 0.007);
    // boss that carries the hook
    d = su(d, cyl(q, vec3(0.0, -0.004, 0.0340), 2, 0.0200, 0.0160, 0.004), 0.008);
    if hi { d = dents(forged(d, p, 53), p, &[(vec3(0.012, HEAD + 0.080, -0.162), 0.0075), (vec3(0.010, HEAD - 0.112, -0.150), 0.0085), (vec3(0.012, HEAD + 0.040, -0.080), 0.0070), (vec3(-0.012, HEAD - 0.060, -0.085), 0.0075), (vec3(0.027, HEAD - 0.030, 0.008), 0.0075)]) }
    d
}
/// Six tines: square bar set on edge, drawn out and bent down a little; their roots are peened over behind the crossbar.
fn tines(p: V, hi: bool) -> f32 {
    let f = -p.z;
    let mut d = 1.0f32;
    for (i, reach) in TINES.into_iter().enumerate() {
        let t = ((f - BAR) / (reach - BAR)).clamp(0.0, 1.0);
        let lean = 0.0020 * ((i * 5 % 7) as f32 - 3.0) * t * t;
        let y = p.y - HEAD - tine_y(i) + 0.0130 * t * t;
        let half = lerp(0.0100, 0.0044, t.powf(1.3));
        // diamond section with broken edges
        let u = vec2(p.x - lean, y).abs();
        let s = si((u.x + u.y) * FRAC_1_SQRT_2 - half, u.max_element() - half * 1.18, 0.0010);
        d = d.min(si(s * 0.95, (f - reach).max(BAR - 0.012 - f), 0.003));
        d = d.min(cyl(p, vec3(0.0, HEAD + tine_y(i), -BAR - 0.0145), 2, 0.0128, 0.0035, 0.0015));
        d = d.min(rivet(p, vec3(0.0, HEAD + tine_y(i), -BAR + 0.0128), V::Z, 0.0085));
    }
    if hi {
        d += 0.0007 * (facet(p, 0.0110, 57) - 0.45);
        d += 0.0005 * fbm3(p * 110.0, 3, 3) * smoothstep(0.230, 0.290, f);
    }
    d
}
static HOOK: LazyLock<Vec<(V, f32)>> = LazyLock::new(|| {
    let at = |z: f32, y: f32, r: f32| (vec3(0.0, y, z), r);
    curve(&[at(0.030, -0.004, 0.0140), at(0.095, 0.010, 0.0125), at(0.165, 0.040, 0.0118), at(0.235, 0.036, 0.0112), at(0.276, -0.012, 0.0106), at(0.262, -0.070, 0.0098), at(0.212, -0.094, 0.0088), at(0.172, -0.078, 0.0080)], 8)
});
fn hook(p: V, hi: bool) -> f32 {
    let q = vec3(p.x, p.y - HEAD, p.z);
    // hammered flat on both sides, so that it reads as a bar and not as a pipe
    let mut d = si(bar(q, &HOOK, 0.0004), q.x.abs() - 0.0082, 0.003);
    d = su(d, sphere(q, vec3(0.0, -0.0775, 0.1700), 0.0150), 0.004);
    if hi { d = dents(forged(d, p, 59), p, &[(vec3(0.008, HEAD + 0.052, 0.180), 0.0070), (vec3(0.007, HEAD - 0.010, 0.286), 0.0065), (vec3(0.010, HEAD - 0.086, 0.170), 0.0065)]) }
    d
}
fn body(p: V) -> f32 { oval(p, 0.0166, 0.0186) }
fn shaft(p: V, hi: bool) -> f32 {
    let knob = 0.0050 * smoothstep(FOOT + 0.022, FOOT + 0.004, p.y);
    let mut d = span(body(p) - knob, p, FOOT - 0.012, HEAD + 0.0560, 0.004);
    d = ss(d, cyl(p, vec3(0.0, FOOT + 0.0010, sweep(FOOT)), 0, 0.0062, 0.05, 0.001), 0.003);
    if hi { d = woody(d, p, 23) + 0.0008 * smoothstep(0.32, 0.50, fbm3(vec3(p.x * 130.0, p.y * 7.0, p.z * 130.0), 2, 29)) }
    d * 0.95
}
/// Rope: palm, left hand, and the open turns up the neck.
fn rope(p: V, hi: bool) -> f32 {
    let core = body(p);
    let close = wound(p, core, -0.060, 0.074, 0.0029, 0.0056, hi).min(wound(p, core, -0.198, -0.100, 0.0029, 0.0056, hi));
    let open = wound(p, core, 0.074, 0.306, 0.0036, 0.0270, hi).min(wound(p, core, -0.100, -0.060, 0.0036, 0.0200, hi));
    // whipped ends stand a little proud
    let mut d = close.min(open);
    for y in [0.0760, -0.2010] { d = d.min(wound(p, core - 0.0012, y - 0.0090, y + 0.0060, 0.0030, 0.0058, hi)) }
    d
}
/// Loop at the foot, rove through the shaft and spliced back into itself.
static LOOP: LazyLock<Vec<(V, f32)>> = LazyLock::new(|| {
    let z = sweep(FOOT);
    curve(&[(vec3(0.0220, FOOT + 0.001, z), 0.0040), (vec3(0.0250, FOOT - 0.012, z + 0.002), 0.0040), (vec3(0.0200, FOOT - 0.040, z + 0.005), 0.0046), (vec3(0.0080, FOOT - 0.062, z + 0.008), 0.0052), (vec3(-0.0080, FOOT - 0.063, z + 0.008), 0.0052),
        (vec3(-0.0200, FOOT - 0.042, z + 0.005), 0.0046), (vec3(-0.0250, FOOT - 0.012, z + 0.002), 0.0040), (vec3(-0.0220, FOOT + 0.001, z), 0.0040)], 4)
});
/// Dyed line: the loop with its stopper knots, and the lashings that bind arms and crossbar.
fn lashing(p: V, hi: bool) -> f32 {
    let mut d = bar(p, &LOOP, 0.0004);
    for x in [-0.0215, 0.0215] { d = su(d, sphere(p, vec3(x, FOOT + 0.0010, sweep(FOOT)), 0.0078), 0.003) }
    if hi { d += 0.0006 * ((p.x + p.y * 1.3 + p.z) * 1500.0).sin().abs() }
    let q = vec3(p.x, p.y - HEAD, p.z);
    for side in [-1.0f32, 1.0] {
        let y = q.y - MID - side * 0.0555;
        // seven turns round the crossbar, crossed by three round the arm
        let c = vec2(q.x.abs() - 0.0105, (q.z + BAR).abs() - 0.0100);
        let skin = c.max(Vec2::ZERO).length() + c.x.max(c.y).min(0.0) - 0.0062;
        for band in [-0.0115f32, 0.0115] {
            let row = ((y - band) / 0.0052).round().clamp(-1.0, 1.0) * 0.0052 + band;
            d = d.min(vec2(skin, y - row).length() - 0.0027);
        }
        for i in 0..3 { let z = -BAR + 0.0215 + 0.0050 * i as f32; let slope = -side * 0.12 * (q.z + BAR); let c = vec2(q.x.abs() - 0.0085, (y - slope).abs() - 0.0100); d = d.min(vec2(c.max(Vec2::ZERO).length() + c.x.max(c.y).min(0.0) - 0.0052, q.z - z).length() - 0.0026) }
    }
    // whipping below the socket
    d = d.min(wound(p, body(p) - 0.0010, HEAD - 0.1280, HEAD - 0.1060, 0.0027, 0.0052, hi));
    if hi { d += 0.0003 * ((p.x - p.y + p.z) * 2600.0).sin() }
    d * 0.9
}
/// Two brass pins through socket and shaft, a brass cap on the shaft's end.
fn brass(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = 1.0f32;
    for y in [-0.0760, 0.0100] { d = d.min(cyl(q, vec3(0.0268, y, 0.0), 0, 0.0100, 0.0032, 0.001)).min(rivet(q, vec3(0.0296, y, 0.0), V::X, 0.0072)) }
    d = d.min(span(body(p) - 0.0034, p, HEAD + 0.0400, HEAD + 0.0610, 0.004));
    if hi { d = dents(d, p, &[(vec3(0.008, HEAD + 0.061, 0.006), 0.0080), (vec3(0.016, HEAD + 0.056, -0.010), 0.0065)]) }
    d
}

fn parts() -> Vec<Def> {
    let z = sweep(FOOT);
    vec![
        part("fork", "forged", (Mat::GunMetal, IRON), within(0.036, HEAD - 0.128, HEAD + 0.104, -0.172, 0.056), (0.0022, 2300, 0.0011), fork),
        part("tines", "steel_edge", (Mat::MetalBare, TINE), within(0.018, HEAD - 0.128, HEAD + 0.102, -0.308, -0.124), (0.0017, 2500, 0.0009), tines),
        part("hook", "forged", (Mat::GunMetal, IRON), within(0.021, HEAD - 0.110, HEAD + 0.060, 0.024, 0.294), (0.0020, 1300, 0.0010), hook),
        part("shaft", "timber", (Mat::WoodPainted, SHAFT), within(0.028, FOOT - 0.017, HEAD + 0.061, -0.026, 0.058), (0.0024, 700, 0.0011), shaft),
        part("rope", "tarred", (Mat::Fabric, TAR), within(0.027, -0.216, 0.330, -0.029, 0.050), (0.0014, 4500, 0.0007), rope),
        part("lashing", "cord", (Mat::Fabric, LINE), within(0.035, FOOT - 0.074, HEAD + 0.074, -0.180, z + 0.020), (0.0014, 2700, 0.0008), lashing),
        part("brass", "brass", (Mat::MetalBare, BRASS), within(0.040, HEAD - 0.090, HEAD + 0.066, -0.026, 0.026), (0.0015, 600, 0.0008), brass),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn gaff_fits_the_swing() { super::check(&super::PICK) }
}
