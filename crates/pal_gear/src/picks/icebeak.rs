//! ICEBEAK: a ridge rescuer's tool. A heavy square hammer block with a painted band strikes; a long toothed beak, bent down for hanging on ice,
//! trails. Both grow from a cast socket that is clamped by two bolts round a drilled steel tube; three ribbed rubber sleeves make the grip and a
//! sewn webbing loop hangs from the foot. Our own design.
use super::kit::*;
use pal_core::math::{fbm3, smoothstep};
use pal_core::*;
use std::sync::LazyLock;

const BLOCK: u32 = 0x4A5058; const BAND: u32 = 0xE06A2B; const BEAK: u32 = 0x8D979D; const SOCKET: u32 = 0x343B47; const TUBE: u32 = 0x9BA4A8; const RUBBER: u32 = 0x272C36; const WEB: u32 = 0xC9622F; const STEEL: u32 = 0x848C91;
const FACE: f32 = 0.302;

pub const PICK: Pick = Pick { mesh: "gear/pickaxe_icebeak", title: "Icebeak", line: "A heavy block in front, a cold beak behind, a strap for the wrist.", parts, sockets: sockets(HEAD - 0.002, FACE) };

/// Half height of the hammer block at `f` ahead: waist, shoulder, block, slight flare at the beaten face.
fn block_half(f: f32) -> f32 { lerp(0.0240, 0.0440, smoothstep(0.118, 0.172, f)) + 0.0022 * smoothstep(0.280, 0.302, f) }
fn section(p: V, f: f32, extra: f32) -> f32 {
    let (x, y) = (p.x.abs(), p.y - HEAD + 0.002);
    let (h, w) = (block_half(f) + extra, block_half(f) * 0.86 + extra);
    let d = si(si(x - w, y.abs() - h, 0.004), (x + y.abs()) * FRAC_1_SQRT_2 - (w + h) * 0.62, 0.003);
    // the clipped corner: upper right
    si(d, (p.x + y) * FRAC_1_SQRT_2 - (w + h) * 0.53, 0.003)
}
fn block(p: V, hi: bool) -> f32 {
    let f = -p.z;
    let mut d = si(section(p, f, 0.0) * 0.9, (f - FACE).max(0.030 - f), 0.005);
    // chamfer round the face, two chisel-cut grooves behind the band
    d = si(d, (f - FACE + section(p, f, 0.0) + 0.0070) * FRAC_1_SQRT_2, 0.002);
    for at in [0.178, 0.268] { d = ss(d, vec2(section(p, f, 0.0), f - at).length() - 0.0024, 0.001) }
    // waffle milled into the face, worn away in the middle
    if hi {
        let y = p.y - HEAD;
        let cut = ((p.x / 0.0095).fract().abs() - 0.5).abs().max(((y / 0.0095).fract().abs() - 0.5).abs());
        let worn = smoothstep(0.012, 0.034, vec2(p.x - 0.004, y + 0.003).length());
        d += 0.0017 * smoothstep(0.38, 0.46, cut) * worn * smoothstep(FACE - 0.0025, FACE - 0.0010, f);
        d = forged(d, p, 33);
        d = dents(d, p, &[(vec3(0.034, HEAD - 0.040, -0.294), 0.0095), (vec3(-0.036, HEAD + 0.038, -0.292), 0.0090), (vec3(-0.038, HEAD - 0.028, -0.270), 0.0080), (vec3(0.012, HEAD + 0.044, -0.200), 0.0080), (vec3(0.010, HEAD - 0.046, -0.298), 0.0085)]);
    }
    d
}
/// Sheet steel band round the block, its ends lapped and riveted on the left.
fn band(p: V, hi: bool) -> f32 {
    let f = -p.z;
    let s = section(p, f, 0.0);
    let mut d = si(si(s - 0.0030, -s - 0.0010, 0.0005) * 0.9, (f - 0.223).abs() - 0.0190, 0.0012);
    let lap = si(rbox(p, vec3(-0.0402, HEAD - 0.004, -0.223), vec3(0.0030, 0.0140, 0.0175), 0.0012), s - 0.0056, 0.001);
    d = d.min(lap);
    for y in [-0.012, 0.004] { d = d.min(rivet(p, vec3(-0.0428, HEAD + y, -0.223), -V::X, 0.0042)) }
    if hi { d = dents(d, p, &[(vec3(0.041, HEAD + 0.012, -0.232), 0.0070), (vec3(0.010, HEAD + 0.045, -0.214), 0.0075), (vec3(0.038, HEAD - 0.030, -0.212), 0.0060)]) }
    d
}
/// The beak seen from the side: middle line, then an outline with teeth along the lower edge. (behind the handle, above the head's middle)
static SPINE: LazyLock<Vec<Vec2>> = LazyLock::new(|| curve2(&[(0.020, 0.006), (0.090, 0.014), (0.160, 0.010), (0.225, -0.012), (0.280, -0.052), (0.318, -0.104)], 8));
static OUTLINE: LazyLock<Vec<Vec2>> = LazyLock::new(|| {
    let n = SPINE.len();
    let at = |i: usize| { let (a, b) = (SPINE[i.saturating_sub(1)], SPINE[(i + 1).min(n - 1)]); (SPINE[i], (b - a).normalize_or(Vec2::X).perp()) };
    let half = |t: f32| lerp(0.0235, 0.0024, t.powf(0.95));
    let mut o: Vec<Vec2> = (0..n).map(|i| { let (c, up) = at(i); c + up * half(i as f32 / (n - 1) as f32) }).collect();
    // teeth from the outer third inwards: steep towards the handle, so that they hold when one pulls
    for i in (0..n).rev() {
        let (c, up) = at(i);
        let t = i as f32 / (n - 1) as f32;
        let low = c - up * half(t);
        if t > 0.30 && t < 0.95 && i % 4 == 0 { o.push(low - up * 0.0030); o.push(low + up * (0.0085 * (1.0 - 0.60 * t)) - up.perp() * 0.0012) } else { o.push(low) }
    }
    o
});
fn beak(p: V, hi: bool) -> f32 {
    let q = vec2(p.z, p.y - HEAD);
    let outline = poly(q, &OUTLINE);
    let (off, t) = along(q, &SPINE);
    let x = p.x.abs();
    let half = lerp(0.0110, 0.0042, t);
    // ground from the upper third to the toothed edge; a fuller along the side makes it lighter
    let ground = 0.0014 + 0.42 * (-outline).max(0.0);
    let fuller = 0.0030 * smoothstep(0.0065, 0.0025, (off - 0.002).abs()) * smoothstep(0.10, 0.17, t) * smoothstep(0.72, 0.60, t);
    let mut d = si(outline, x - half.min(ground) + fuller, 0.0012);
    if hi {
        d += 0.0005 * (facet(p, 0.0120, 37) - 0.45);
        d = dents(d, vec3(x, p.y, p.z), &[(vec3(0.007, HEAD + 0.022, 0.130), 0.0070), (vec3(0.005, HEAD - 0.020, 0.235), 0.0060)]);
    }
    d * 0.88
}
fn socket(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = rbox(q, vec3(0.0, 0.0, 0.0), vec3(0.0275, 0.0430, 0.0370), 0.008);
    d = su(d, cyl(q, vec3(0.0, -0.0560, 0.0), 1, 0.0265, 0.0260, 0.004), 0.008);
    // flanges for hammer and beak, ears for the clamping bolts, slot between them
    d = su(d, rbox(q, vec3(0.0, -0.001, -0.0420), vec3(0.0290, 0.0320, 0.0100), 0.004), 0.004);
    d = su(d, rbox(q, vec3(0.0, 0.004, 0.0440), vec3(0.0165, 0.0290, 0.0160), 0.005), 0.006);
    d = su(d, rbox(q, vec3(0.0, -0.0560, 0.0310), vec3(0.0150, 0.0210, 0.0120), 0.004), 0.005);
    d = ss(d, rbox(q, vec3(0.0, -0.0620, 0.0360), vec3(0.0020, 0.0230, 0.0220), 0.0005), 0.001);
    // light pocket in the cheek
    d = ss(d, rbox(q, vec3(0.0300, 0.0100, 0.0), vec3(0.0050, 0.0190, 0.0190), 0.004), 0.003);
    if hi { d = dents(cast(d, p, 35), q, &[(vec3(0.026, 0.040, 0.022), 0.0075), (vec3(0.028, -0.024, -0.046), 0.0070), (vec3(0.012, 0.043, -0.016), 0.0080)]) }
    d
}
fn axis(p: V) -> V { vec3(p.x, p.y, p.z - sweep(p.y)) }
/// Steel tube with real holes through it, seen from the side.
fn tube(p: V, hi: bool) -> f32 {
    let q = axis(p);
    let r = vec2(q.x, q.z).length();
    let mut d = span((r - 0.0178).max(0.0136 - r), p, FOOT, HEAD - 0.070, 0.0012);
    for i in 0..6 { d = ss(d, vec2(q.z, p.y - 0.104 - 0.0375 * i as f32).length() - 0.0082, 0.0020) }
    if hi { d += 0.0002 * (p.y * 900.0).sin() * fbm3(p * 40.0, 2, 3); d = dents(d, q, &[(vec3(0.0176, 0.122, 0.004), 0.0055), (vec3(-0.0170, 0.236, -0.006), 0.0055)]) }
    d * 0.95
}
/// Three moulded sleeves with collars; the ribs between are cut deeper towards the front, where the fingers close.
const SLEEVES: [(f32, f32); 3] = [(-0.204, -0.102), (-0.096, -0.056), (-0.050, 0.070)];
fn grip(p: V, hi: bool) -> f32 {
    let q = axis(p);
    let core = oval(p, 0.0212, 0.0232);
    let mut d = 1.0f32;
    for (a, b) in SLEEVES {
        d = d.min(span(core, p, a, b, 0.003));
        for y in [a + 0.0035, b - 0.0035] { d = su(d, vec2(core + 0.0005, level(p, y)).length() - 0.0036, 0.0025) }
    }
    let ribs = 0.5 + 0.5 * (p.y / 0.0074 * TAU).cos();
    let inside = SLEEVES.iter().map(|(a, b)| smoothstep(0.007, 0.012, (p.y - a).min(b - p.y))).fold(0.0, f32::max);
    d += (0.0011 + 0.0007 * smoothstep(0.004, -0.016, q.z)) * smoothstep(0.45, 0.80, ribs) * inside;
    if hi { d += 0.0002 * fbm3(p * 160.0, 2, 7) }
    d * 0.8
}
/// Webbing loop, sewn double where it leaves the foot.
static LOOP: LazyLock<Vec<Vec2>> = LazyLock::new(|| {
    let z = sweep(FOOT);
    curve2(&[(z - 0.003, FOOT + 0.004), (z - 0.004, FOOT - 0.012), (z - 0.016, FOOT - 0.036), (z - 0.010, FOOT - 0.062), (z + 0.010, FOOT - 0.069), (z + 0.026, FOOT - 0.054), (z + 0.022, FOOT - 0.032), (z + 0.004, FOOT - 0.012), (z + 0.003, FOOT + 0.004)], 5)
});
fn webbing(p: V, hi: bool) -> f32 {
    let (off, t) = along(vec2(p.z, p.y), &LOOP);
    let twist = 0.0030 * (t * PI).sin();
    let mut d = si(off.abs() - 0.0017, (p.x - twist).abs() - 0.0095, 0.0010);
    if hi { d += 0.0003 * ((p.x * 2400.0).sin() * (t * 420.0).sin()) }
    d * 0.8
}
/// Clamping bolts, the pin through hammer and tube, the end cap.
fn fittings(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = 1.0f32;
    for y in [-0.0450, -0.0670] {
        let c = vec3(0.0150, y, 0.0345);
        d = d.min(cyl(q, c, 0, 0.0084, 0.0022, 0.0006)).min(hex(q, c + V::X * 0.0052, 0, 0.0066, 0.0040));
    }
    d = d.min(hex(q, vec3(0.0270, 0.0100, 0.0), 0, 0.0100, 0.0042)).min(cyl(q, vec3(0.0310, 0.0100, 0.0), 0, 0.0050, 0.0038, 0.001));
    for z in [-0.0420, 0.0460] { d = d.min(rivet(q, vec3(if z < 0.0 { 0.0288 } else { 0.0163 }, 0.004, z), V::X, 0.0062)) }
    let c = vec3(0.0, FOOT + 0.0030, sweep(FOOT));
    d = d.min(span(oval(p, 0.0214, 0.0226), p, FOOT - 0.0060, FOOT + 0.0140, 0.003));
    d = d.min(cyl(p, c + vec3(0.0, -0.0140, 0.0), 0, 0.0036, 0.0165, 0.001)).min(rbox(q, vec3(0.0140, FOOT - HEAD - 0.0120, c.z), vec3(0.0020, 0.0100, 0.0075), 0.0015));
    if hi { d += 0.0003 * facet(p, 0.0050, 31) }
    d
}

fn parts() -> Vec<Def> {
    let (iron, bare) = (Mat::GunMetal, Mat::MetalBare);
    let z = sweep(FOOT);
    vec![
        part("block", "forged", (iron, BLOCK), within(0.052, HEAD - 0.056, HEAD + 0.052, -0.308, -0.024), (0.0021, 2300, 0.0009), block).lengthwise(),
        part("band", "enamel", (Mat::MetalPainted, BAND), within(0.054, HEAD - 0.056, HEAD + 0.052, -0.248, -0.198), (0.0015, 1100, 0.0008), band),
        part("beak", "steel", (bare, BEAK), within(0.016, HEAD - 0.114, HEAD + 0.042, 0.014, 0.328), (0.0014, 2300, 0.0007), beak).lengthwise(),
        part("socket", "cast", (iron, SOCKET), within(0.036, HEAD - 0.092, HEAD + 0.050, -0.058, 0.066), (0.0019, 2000, 0.0009), socket),
        part("tube", "steel", (bare, TUBE), within(0.022, FOOT - 0.006, HEAD - 0.064, -0.022, 0.050), (0.0014, 2200, 0.0008), tube),
        part("grip", "rubber", (Mat::Rubber, RUBBER), within(0.030, -0.210, 0.076, -0.030, 0.056), (0.0016, 2750, 0.0008), grip),
        part("webbing", "webbing", (Mat::Fabric, WEB), within(0.018, FOOT - 0.077, FOOT + 0.008, z - 0.024, z + 0.034), (0.0013, 700, 0.0006), webbing),
        part("fittings", "steel", (bare, STEEL), within(0.040, FOOT - 0.028, HEAD + 0.028, -0.052, 0.056), (0.0014, 1500, 0.0008), fittings),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn icebeak_fits_the_swing() { super::check(&super::PICK) }
}
