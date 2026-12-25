//! STAKEMAUL: drives mooring posts into a beach. A turned hardwood drum, bound by three iron hoops that were driven on hot; its striking end has
//! split and mushroomed over the years. An iron plate with one forged cant hook closes the other end. The handle is ash, split by hand and
//! therefore never quite straight; it goes right through the drum and is wedged on top. A laced leather collar covers palm and left hand. Our own design.
use super::kit::*;
use pal_core::math::{fbm3, smoothstep};
use pal_core::*;

const OAK: u32 = 0x8A5B36; const IRON: u32 = 0x42444A; const ASH: u32 = 0xC29A66; const HIDE: u32 = 0x6B3428; const LACE: u32 = 0xD8C39A; const STEEL: u32 = 0x74797E;
const FACE: f32 = 0.302; const BACK: f32 = -0.052;

pub const PICK: Pick = Pick { mesh: "gear/pickaxe_stakemaul", title: "Stakemaul", line: "Has driven half the mooring posts of the Shoals into the sand.", parts, sockets: sockets(HEAD, FACE) };

/// Radius of the turned drum at `f` ahead of the handle: widest a third from the face, slim at the back.
fn turned(f: f32) -> f32 { 0.0530 + 0.0130 * smoothstep(BACK, 0.150, f) }
fn from_axis(p: V) -> (f32, f32) { (vec2(p.x, p.y - HEAD).length(), (p.y - HEAD).atan2(p.x)) }
/// How far the beaten fibres hang over the first hoop, uneven round the rim.
fn mushroom(a: f32, f: f32) -> f32 { (0.0076 + 0.0026 * (a * 3.0 + 0.7).sin() + 0.0014 * (a * 7.0 + 2.0).sin()) * smoothstep(0.268, 0.292, f) }
fn drum(p: V, hi: bool) -> f32 {
    let f = -p.z;
    let (r, a) = from_axis(p);
    // the face is worn hollow at the rim and proud in the middle
    let face = FACE - 4.0 * r * r + 0.0010 * (a * 5.0).sin();
    let mut d = si((r - turned(f) - mushroom(a, f)) * 0.95, (f - face).max(BACK - f), 0.0070);
    // turned grooves between the hoops
    for at in [0.075, 0.083, 0.205] { d = ss(d, vec2(r - turned(at), f - at).length() - 0.0026, 0.0015) }
    if hi {
        // splits run in from the face, along the fibres
        for (i, (turn, deep)) in [(0.35f32, 0.075f32), (1.55, 0.050), (2.60, 0.090), (3.70, 0.045), (4.55, 0.080), (5.60, 0.055)].into_iter().enumerate() {
            let (s, c) = turn.sin_cos();
            let q = vec2(p.x, p.y - HEAD);
            let (out, side) = (q.x * c + q.y * s, q.y * c - q.x * s);
            let wander = 0.0022 * fbm3(vec3(out * 60.0, f * 25.0, i as f32), 2, 3) - 0.0011;
            let open = 0.0034 * smoothstep(FACE - deep, FACE, f) * smoothstep(0.004, 0.030, out);
            d = ss(d, ((side - wander).abs() - open).max(0.004 - out).max(FACE - deep - f).max(0.040 - r).max((face - f).min(turned(f) - r) - 0.0045), 0.0006);
        }
        // end grain: rings and pressed fibres on the face, long fibres on the flanks
        let end = smoothstep(face - 0.006, face - 0.001, f);
        let year = vec2(p.x - 0.012, p.y - HEAD + 0.009).length() + 0.010 * (fbm3(p * 22.0, 3, 5) - 0.5);
        let wide = year * 900.0 + 3.0 * (year * 130.0).sin() + 1.6 * (year * 310.0 + 1.0).sin();
        d += end * (0.0005 * wide.sin() * (0.4 + 0.9 * fbm3(p * 45.0, 2, 9)) + 0.0010 * fbm3(p * 130.0, 2, 7));
        d = lerp(woody(d, vec3(p.x, p.z, p.y), 11), d, end);
        d = dents(d, p, &[(vec3(0.030, HEAD + 0.020, -0.299), 0.0095), (vec3(-0.026, HEAD - 0.030, -0.297), 0.0095), (vec3(0.060, HEAD + 0.024, -0.215), 0.0085), (vec3(0.050, HEAD - 0.036, -0.110), 0.0085), (vec3(-0.058, HEAD + 0.020, -0.100), 0.0080)]);
    }
    d
}
/// Hoops: (middle, half width). Each is a flat strip, lapped on the right and riveted.
const HOOPS: [(f32, f32); 3] = [(0.254, 0.0120), (0.142, 0.0105), (0.024, 0.0110)];
fn hoops(p: V, hi: bool) -> f32 {
    let f = -p.z;
    let (r, a) = from_axis(p);
    let mut d = 1.0f32;
    for (i, (at, half)) in HOOPS.into_iter().enumerate() {
        let lap = 0.0026 * smoothstep(0.30, 0.27, (a - 0.35 - 0.25 * i as f32).abs());
        let s = r - turned(at) - 0.0044 - lap;
        d = d.min(si(si(s, -s - 0.0105, 0.001), (f - at).abs() - half, 0.0018));
        for turn in [0.20, 0.48] {
            let (s, c) = (turn + 0.25 * i as f32).sin_cos();
            let out = vec3(c, s, 0.0);
            d = d.min(rivet(p, vec3(0.0, HEAD, -at) + out * (turned(at) + 0.0066), out, 0.0052));
        }
    }
    if hi { d = dents(forged(d, p, 47), p, &[(vec3(0.064, HEAD - 0.030, -0.258), 0.0075), (vec3(0.020, HEAD + 0.067, -0.250), 0.0080), (vec3(0.040, HEAD - 0.052, -0.142), 0.0070), (vec3(-0.060, HEAD + 0.030, -0.146), 0.0075)]) }
    d
}
/// Back plate, the cant hook, the collar below the drum.
fn hook(p: V, hi: bool) -> f32 {
    let q = vec3(p.x, p.y - HEAD, p.z);
    let mut d = cyl(q, vec3(0.0, 0.0, 0.0560), 2, 0.0500, 0.0060, 0.003);
    d = su(d, cyl(q, vec3(0.0, 0.0, 0.0640), 2, 0.0270, 0.0090, 0.004), 0.008);
    let points = [(vec3(0.0, 0.0, 0.060), 0.0200), (vec3(0.0, 0.010, 0.105), 0.0165), (vec3(0.0, 0.008, 0.160), 0.0150), (vec3(0.0, -0.020, 0.208), 0.0130), (vec3(0.0, -0.062, 0.226), 0.0100), (vec3(0.0, -0.096, 0.208), 0.0032)];
    // flattened sideways by the hammer: squeeze x before measuring
    let bent = curve_bar(vec3(q.x * 1.25, q.y, q.z), &points) * 0.80;
    d = su(d, si(bent, q.x.abs() - 0.0110, 0.003), 0.010);
    d = d.min(si(body(p) - 0.0075, (p.y - HEAD + 0.0680).abs() - 0.0110, 0.003));
    if hi { d = dents(forged(d, p, 51), p, &[(vec3(0.010, HEAD + 0.024, 0.150), 0.0070), (vec3(0.030, HEAD + 0.034, 0.063), 0.0085), (vec3(-0.036, HEAD - 0.026, 0.063), 0.0080)]) }
    d
}
/// The smooth hook costs one curve per process, not one per sample.
fn curve_bar(p: V, points: &[(V, f32)]) -> f32 {
    static KEPT: std::sync::OnceLock<Vec<(V, f32)>> = std::sync::OnceLock::new();
    bar(p, KEPT.get_or_init(|| curve(points, 8)), 0.0004)
}
/// Hand-split ash: seven uneven flats round an axis that wanders by 2 mm above the grip.
fn body(p: V) -> f32 {
    let free = smoothstep(0.070, 0.130, p.y) * smoothstep(HEAD - 0.075, 0.300, p.y);
    let q = vec3(p.x - 0.0024 * free * (p.y * 31.0).sin(), p.y, p.z - 0.0022 * free * (p.y * 23.0 + 1.0).sin());
    let z = q.z - sweep(p.y);
    let a = z.atan2(q.x);
    let flat = (a * 7.0 / TAU).fract().abs() * TAU / 7.0;
    oval(q, 0.0196, 0.0222) + 0.0013 * smoothstep(0.30, 0.0, (flat - 0.45).abs()) * (0.4 + free) - 0.0014 * smoothstep(0.31, 0.345, p.y)
}
fn handle(p: V, hi: bool) -> f32 {
    // knob at the foot, cut end above the drum
    let y = p.y;
    let knob = 0.0050 * smoothstep(FOOT + 0.022, FOOT + 0.002, y);
    let mut d = span(body(p) - knob, p, FOOT - 0.016, HEAD + 0.0800, 0.005);
    if hi {
        d = woody(d, p, 17) + 0.0009 * smoothstep(0.35, 0.50, fbm3(vec3(p.x * 120.0, p.y * 6.0, p.z * 120.0), 2, 19));
        d = dents(d, p, &[(vec3(0.018, 0.180, 0.006), 0.0080), (vec3(-0.017, 0.260, 0.008), 0.0075), (vec3(0.010, 0.120, -0.020), 0.0070)]);
    }
    d * 0.85
}
/// Leather collars at palm and left hand, open along the back where the lace pulls them shut.
const COLLARS: [(f32, f32); 2] = [(-0.056, 0.066), (-0.196, -0.104)];
fn collar(p: V, hi: bool) -> f32 {
    let z = p.z - sweep(p.y);
    let mut d = 1.0f32;
    for (a, b) in COLLARS {
        let edge = p.y.min(a + b - p.y) - a;
        let s = body(p) - 0.0030 - 0.0010 * smoothstep(0.0060, 0.0040, edge);
        d = d.min(span(s, p, a, b, 0.0015));
    }
    d = ss(d, (p.x.abs() - 0.0030).max(-z), 0.0010);
    if hi {
        d += 0.0005 * fbm3(p * 100.0, 2, 7);
        // eyelets
        if z > 0.0 { let row = ((p.y / 0.0150).fract() + 1.0).fract() - 0.5; d += 0.0014 * smoothstep(0.0026, 0.0014, vec2(p.x.abs() - 0.0085, row * 0.0150).length()) }
    }
    d * 0.85
}
/// Waxed lace, crossing the gap from eyelet to eyelet, with a knot at the lower end of each collar.
fn lace(p: V, hi: bool) -> f32 {
    let mut d = 1.0f32;
    let out = |x: f32, y: f32| vec3(x, y, sweep(y) + 0.0268 - 14.0 * x * x);
    for (a, b) in COLLARS {
        let first = ((a + 0.0050) / 0.0150).ceil() as i32;
        for i in first..first + 8 {
            let (y0, y1) = ((i as f32 + 0.5) * 0.0150 - 0.0150, (i as f32 + 0.5) * 0.0150);
            if y0 < a + 0.003 || y1 > b - 0.003 { continue }
            d = d.min(capsule(p, out(-0.0085, y0), out(0.0085, y1) + V::Z * 0.0012, 0.0016)).min(capsule(p, out(0.0085, y0), out(-0.0085, y1), 0.0016));
        }
        let knot = out(0.0, a + 0.0070);
        d = su(d, torus(p, knot + V::Z * 0.0010, V::Z, 0.0035, 0.0020), 0.001);
        d = d.min(bar(p, &[(knot, 0.0017), (knot + vec3(0.006, -0.008, 0.004), 0.0016), (knot + vec3(0.007, -0.022, 0.003), 0.0015)], 0.001));
        d = d.min(bar(p, &[(knot, 0.0017), (knot + vec3(-0.005, -0.007, 0.004), 0.0016), (knot + vec3(-0.009, -0.017, 0.002), 0.0015)], 0.001));
    }
    if hi { d += 0.0002 * ((p.x + p.y) * 3500.0).sin() }
    d
}
/// Wedges in the top of the handle and nails of the back plate.
fn fittings(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = rbox(q, vec3(0.0, 0.0800, 0.0), vec3(0.0165, 0.0065, 0.0030), 0.001);
    d = d.min(rbox(q, vec3(0.0, 0.0795, 0.0), vec3(0.0026, 0.0050, 0.0150), 0.001));
    for (x, y) in [(0.036, 0.0), (0.018, 0.0312), (0.018, -0.0312)] { d = d.min(rivet(q, vec3(x, y, 0.0615), V::Z, 0.0058)) }
    d = d.min(rivet(q, vec3(0.0255, -0.0680, 0.0), V::X, 0.0056));
    if hi { d += 0.0004 * facet(p, 0.0050, 31) }
    d
}

fn parts() -> Vec<Def> {
    let iron = Mat::GunMetal;
    vec![
        part("drum", "timber", (Mat::WoodPainted, OAK), within(0.082, HEAD - 0.082, HEAD + 0.082, -0.308, 0.058), (0.0026, 3500, 0.0012), drum).lengthwise(),
        part("hoops", "forged", (iron, IRON), within(0.084, HEAD - 0.084, HEAD + 0.084, -0.272, -0.006), (0.0022, 2700, 0.0011), hoops),
        part("hook", "forged", (iron, IRON), within(0.056, HEAD - 0.106, HEAD + 0.056, -0.036, 0.242), (0.0022, 1900, 0.0011), hook),
        part("handle", "timber", (Mat::WoodPainted, ASH), within(0.036, FOOT - 0.022, HEAD + 0.086, -0.036, 0.074), (0.0025, 1500, 0.0011), handle),
        part("collar", "leather", (Mat::Leather, HIDE), within(0.032, -0.201, 0.071, -0.034, 0.054), (0.0019, 1300, 0.0009), collar),
        part("lace", "cord", (Mat::Fabric, LACE), within(0.016, -0.222, 0.071, 0.014, 0.066), (0.0010, 2100, 0.0006), lace),
        part("fittings", "steel", (Mat::MetalBare, STEEL), within(0.046, HEAD - 0.078, HEAD + 0.092, -0.022, 0.072), (0.0014, 700, 0.0008), fittings),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn stakemaul_fits_the_swing() { super::check(&super::PICK) }
}
