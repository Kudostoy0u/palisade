//! MATTOCK: a marsh cutter's tool forged in one piece. A broad flat blade flares to a cutting edge 16 cm high, with harder steel forge-welded along
//! it and a hole to hang it by; a short square poll trails. A slotted eye holds the flat steel tang with two through bolts and a wedge; the tang
//! runs down the whole handle, drilled for lightness above the grip and dressed with two wooden scales under six peened rivets. Our own design.
use super::kit::*;
use pal_core::math::{fbm3, smoothstep};
use pal_core::*;

const BLADE: u32 = 0x8E9391; const EDGE: u32 = 0xA9AFB0; const IRON: u32 = 0x45474C; const WOOD: u32 = 0x54301F; const STEEL: u32 = 0x7F868A;
const EDGE_AT: f32 = 0.302;

pub const PICK: Pick = Pick { mesh: "gear/pickaxe_mattock", title: "Mattock", line: "One broad blade, four bolts, no patience with walls.", parts, sockets: sockets(HEAD, EDGE_AT) };

/// Outline of the blade: (ahead of the handle, above the middle of the head). The lower corner is clipped.
static OUTLINE: std::sync::LazyLock<Vec<Vec2>> = std::sync::LazyLock::new(|| curve2(&[vec2(0.030, 0.031), vec2(0.075, 0.026), vec2(0.125, 0.032), vec2(0.180, 0.049), vec2(0.232, 0.071), vec2(0.276, 0.089), vec2(0.288, 0.086), vec2(0.297, 0.058), vec2(0.302, 0.022),
    vec2(0.302, -0.014), vec2(0.298, -0.046), vec2(0.285, -0.069), vec2(0.262, -0.079), vec2(0.220, -0.062), vec2(0.165, -0.043), vec2(0.110, -0.030), vec2(0.030, -0.031)].map(|p| (p.x, p.y)), 4));
/// Line of the cutting edge and the line where the harder steel is welded on.
fn edge_line(y: f32) -> f32 { EDGE_AT - 2.0 * (y - 0.005) * (y - 0.005) }
fn weld_line(y: f32) -> f32 { edge_line(y) - 0.040 - 0.0020 * (y * 160.0).sin() }
fn plate(p: V, extra: f32) -> f32 {
    let (f, y) = (-p.z, p.y - HEAD);
    let half = lerp(0.0165, 0.0066, smoothstep(0.045, 0.205, f)) + extra;
    // ground on both sides to an edge that has seen stone
    let ground = 0.0011 + 0.27 * (edge_line(y) - f).max(0.0);
    si(outline(f, y), p.x.abs() - half.min(ground), 0.0022) * 0.92
}
fn outline(f: f32, y: f32) -> f32 { poly(vec2(f, y), &OUTLINE) }
fn blade(p: V, hi: bool) -> f32 {
    let (f, y) = (-p.z, p.y - HEAD);
    let mut d = si(plate(p, 0.0), f - weld_line(y) - 0.006, 0.001);
    // forged rib that carries the blow into the eye
    d = su(d, cone(vec3(p.x.abs(), y, f), vec3(0.0060, 0.0, 0.040), vec3(0.0010, 0.004, 0.225), 0.0170, 0.0050), 0.010);
    d = ss(d, cyl(p, vec3(0.0, HEAD + 0.040, -0.214), 0, 0.0105, 0.05, 0.001), 0.003);
    if hi {
        // planished smooth, unlike the eye: broad, very shallow blows
        d += 0.0005 * (facet(p, 0.0200, 11) - 0.45) + 0.0002 * fbm3(p * 70.0, 2, 11);
        d = dents(d, vec3(p.x.abs(), p.y, p.z), &[(vec3(0.010, HEAD + 0.060, -0.215), 0.0080), (vec3(0.0068, HEAD - 0.046, -0.205), 0.0085), (vec3(0.009, HEAD + 0.030, -0.120), 0.0075), (vec3(0.0060, HEAD - 0.060, -0.245), 0.0070)]);
    }
    d
}
fn steel(p: V, hi: bool) -> f32 {
    let (f, y) = (-p.z, p.y - HEAD);
    // lapped over the softer blade and hammered down: a low step one can feel
    let mut d = si(plate(p, 0.0012), weld_line(y) - f, 0.0015);
    if hi {
        d += 0.0005 * (facet(p, 0.011, 17) - 0.45);
        // nicks along the edge
        let nick = fbm3(vec3(0.0, p.y * 75.0, 0.0), 2, 5) - 0.52;
        d = ss(d, edge_line(y) - f - 0.010 * nick.max(0.0), 0.0006);
    }
    d
}
/// Slotted eye, its lower tongue and the square poll behind.
fn eye(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = rbox(q, V::ZERO, vec3(0.0265, 0.0440, 0.0400), 0.007);
    d = su(d, rbox(q, vec3(0.0, -0.0600, 0.0), vec3(0.0165, 0.0360, 0.0250), 0.006), 0.012);
    // neck, then the poll with chamfered corners; its face is mushroomed by use
    let poll = |half: f32| si((q.x).max(q.y.abs()) - half, (q.x + q.y.abs()) * FRAC_1_SQRT_2 - half * 1.18, 0.003);
    let square = lerp(0.0225, 0.0290, smoothstep(0.052, 0.082, p.z)) + 0.0030 * smoothstep(0.160, 0.181, p.z);
    d = su(d, si(poll(square), (p.z - 0.182).max(0.020 - p.z), 0.004) * 0.9, 0.008);
    // groove round the poll and the slot above that takes the wedge
    d = ss(d, (vec2(poll(square), p.z - 0.112).length() - 0.0030) * 0.9, 0.001);
    d = ss(d, rbox(q, vec3(0.0, 0.0500, 0.0), vec3(0.0095, 0.0120, 0.0270), 0.002), 0.002);
    if hi {
        d = forged(d, p, 13);
        d = dents(d, q, &[(vec3(0.022, 0.020, 0.180), 0.0090), (vec3(0.012, -0.024, 0.181), 0.0085), (vec3(0.026, 0.042, -0.020), 0.0075), (vec3(0.029, 0.010, 0.140), 0.0070)]);
    }
    d
}
/// The tang: a thick flat bar, drilled above the grip, thinner between the scales, with a lanyard hole below them.
fn tang(p: V, hi: bool) -> f32 {
    let z = p.z - sweep(p.y);
    let neck = smoothstep(0.084, 0.100, p.y);
    let half = vec2(lerp(0.0034, 0.0080, neck), lerp(0.0222, 0.0195, neck) - 0.0035 * smoothstep(0.10, 0.20, p.y) * (1.0 - smoothstep(0.26, 0.345, p.y)));
    let q = vec2(p.x.abs(), z.abs()) - half + 0.0025;
    let mut d = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - 0.0025;
    d = span(d, p, FOOT - 0.040, HEAD + 0.047, 0.004);
    for (y, r) in [(0.128, 0.0092), (0.166, 0.0085), (0.202, 0.0078), (0.238, 0.0078), (0.274, 0.0085)] { d = ss(d, vec2(p.y - y, z).length() - r, 0.0022) }
    d = ss(d, vec2(p.y - FOOT + 0.022, z).length() - 0.0072, 0.002);
    if hi { d += 0.0004 * (facet(p, 0.013, 19) - 0.45) }
    d * 0.9
}
fn scales(p: V, hi: bool) -> f32 {
    let z = p.z - sweep(p.y);
    // swells under the palm and at the end so that the hand cannot slip off
    let swell = 0.0016 * (-((p.y - 0.004) / 0.030).powi(2)).exp() + 0.0022 * smoothstep(-0.165, -0.205, p.y) + 0.0020 * smoothstep(0.052, 0.080, p.y);
    let q = vec2(p.x.abs() / (0.0172 + swell), z / (0.0238 + swell));
    let round = (q.length_squared() * q.length_squared() - 0.5 * q.x * q.x * q.y * q.y).max(0.0).powf(0.25);
    let mut d = si(span((round - 1.0) * 0.0165, p, FOOT + 0.002, 0.086, 0.004), 0.0031 - p.x.abs(), 0.0008);
    // three shallow finger grooves in front
    for y in [-0.030, -0.006, 0.018] { d = ss(d, vec2(z + 0.0350, p.y - y).length() - 0.0128, 0.003) }
    if hi { d = dents(woody(d, p, 5), vec3(p.x.abs(), p.y, p.z), &[(vec3(0.0165, -0.075, 0.010), 0.0065), (vec3(0.0165, 0.066, -0.010), 0.0060), (vec3(0.0150, -0.196, 0.026), 0.0070)]) }
    d * 0.85
}
/// Two through bolts, the wedge, six peened rivets with washers.
fn fittings(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = rbox(q, vec3(0.0, 0.0470, 0.0), vec3(0.0088 - 0.05 * (0.050 - q.y).max(0.0), 0.0110, 0.0235), 0.0015);
    for y in [0.0190, -0.0230] {
        let c = vec3(0.0265, y, 0.0);
        d = d.min(cyl(q, c, 0, 0.0128, 0.0022, 0.0008)).min(hex(q, c + V::X * 0.0050, 0, 0.0090, 0.0040)).min(rivet(q, c + V::X * 0.0088, V::X, 0.0052));
    }
    for y in [0.062, 0.041, -0.056, -0.093, -0.178, -0.203] {
        let c = vec3(if y < -0.17 { 0.0186 } else if y > 0.055 { 0.0180 } else { 0.0170 }, y, sweep(y));
        let q = vec3(p.x.abs(), p.y, p.z);
        d = d.min(cyl(q, c, 0, 0.0068, 0.0022, 0.0008)).min(rivet(q, c + V::X * 0.0018, V::X, 0.0046));
    }
    if hi { d += 0.0004 * facet(p, 0.0042, 31) }
    d
}

fn parts() -> Vec<Def> {
    let (iron, bare) = (Mat::GunMetal, Mat::MetalBare);
    vec![
        part("blade", "forged", (iron, BLADE), within(0.040, HEAD - 0.090, HEAD + 0.098, -0.282, -0.018), (0.0021, 2300, 0.0010), blade).lengthwise(),
        part("edge", "steel_edge", (bare, EDGE), within(0.014, HEAD - 0.090, HEAD + 0.098, -0.308, -0.226), (0.0015, 1500, 0.0008), steel),
        part("eye", "forged", (iron, IRON), within(0.042, HEAD - 0.104, HEAD + 0.052, -0.046, 0.190), (0.0021, 2500, 0.0010), eye),
        part("tang", "steel", (bare, STEEL), within(0.014, FOOT - 0.046, HEAD + 0.053, -0.030, 0.076), (0.0018, 2100, 0.0010), tang),
        part("scales", "timber", (Mat::WoodPainted, WOOD), within(0.028, FOOT - 0.004, 0.092, -0.034, 0.060), (0.0019, 1700, 0.0009), scales),
        part("fittings", "steel", (bare, STEEL), within(0.044, FOOT - 0.004, HEAD + 0.064, -0.030, 0.052), (0.0014, 2200, 0.0008), fittings),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn mattock_fits_the_swing() { super::check(&super::PICK) }
}
