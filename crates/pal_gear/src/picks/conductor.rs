//! CONDUCTOR: made from the head of a storm-struck lightning rod. Four forged prongs close to one blunt, melted tip and strike; between them stands
//! the bare copper core, with air all round. Three ribbed ceramic insulators and a turned copper terminal trail. A cast hub clamps all of it onto a
//! handle of bone-white resin and glass; a braided earth strap still runs from the hub down the neck to its clamp. Our own design.
use super::kit::*;
use pal_core::math::{fbm3, smoothstep};
use pal_core::*;
use std::sync::LazyLock;

const PRONG: u32 = 0x4A4F57; const COPPER: u32 = 0xA8683C; const HUB: u32 = 0x363D49; const CREAM: u32 = 0xE3D8C0; const CORAL: u32 = 0xE0685A; const RESIN: u32 = 0xDDD2BA; const INK: u32 = 0x262C38; const STEEL: u32 = 0x828A90;
const TIP: f32 = 0.302;

pub const PICK: Pick = Pick { mesh: "gear/pickaxe_conductor", title: "Conductor", line: "The head of a lightning rod that has done its duty once.", parts, sockets: sockets(HEAD, TIP) };

/// One prong in its own plane: (distance from the blow's axis, ahead of the handle) with its radius. The other three are mirror images.
static PRONGS: LazyLock<Vec<(V, f32)>> = LazyLock::new(|| {
    let at = |out: f32, f: f32, r: f32| (vec3(out * FRAC_1_SQRT_2, out * FRAC_1_SQRT_2, f), r);
    curve(&[at(0.0265, 0.040, 0.0125), at(0.0360, 0.075, 0.0120), at(0.0560, 0.120, 0.0108), at(0.0610, 0.165, 0.0100), at(0.0480, 0.215, 0.0095), at(0.0240, 0.258, 0.0098), at(0.0105, 0.284, 0.0110)], 7)
});
fn prongs(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), (p.y - HEAD).abs(), -p.z);
    // round bar, hammered flat on its two flanks
    let mut d = bar(q, &PRONGS, 0.0004);
    d = si(d, (q.x - q.y).abs() * FRAC_1_SQRT_2 - 0.0085, 0.003);
    // the tip ran together in the flash: one lump, blunt in front, with frozen drops
    let c = vec3(p.x, p.y - HEAD, -p.z);
    let mut lump = si(ellipsoid(c, vec3(0.0, 0.0, 0.279), vec3(0.0265, 0.0245, 0.0290)), c.z - TIP, 0.005);
    for (at, r) in [(vec3(0.016, -0.014, 0.264), 0.0105), (vec3(-0.018, -0.010, 0.258), 0.0095), (vec3(0.004, 0.019, 0.262), 0.0100), (vec3(-0.004, -0.024, 0.250), 0.0070)] { lump = su(lump, sphere(c, at, r), 0.006) }
    d = su(d, lump, 0.007);
    // collar that holds the four roots
    d = su(d, cyl(p, vec3(0.0, HEAD, -0.052), 2, 0.0400, 0.0100, 0.003), 0.005);
    if hi {
        d = forged(d, p, 41);
        d = dents(d, p, &[(vec3(0.010, HEAD + 0.008, -0.304), 0.0090), (vec3(-0.011, HEAD - 0.006, -0.304), 0.0085), (vec3(0.050, HEAD + 0.040, -0.160), 0.0065), (vec3(0.034, HEAD - 0.028, -0.052), 0.0070)]);
    }
    d
}
/// Copper core in the cage: a rod with a ball, bent a little by the strike.
fn core(p: V, hi: bool) -> f32 {
    let c = vec3(p.x, p.y - HEAD, -p.z);
    let mut d = bar(c, &[(vec3(0.0, 0.0, 0.040), 0.0088), (vec3(0.001, 0.001, 0.110), 0.0082), (vec3(0.0045, -0.003, 0.176), 0.0076)], 0.004);
    d = su(d, sphere(c, vec3(0.0055, -0.0035, 0.186), 0.0165), 0.003);
    d = d.min(cyl(c, vec3(0.0, 0.0, 0.080), 2, 0.0140, 0.0055, 0.002));
    if hi { d += 0.0006 * fbm3(p * 90.0, 3, 5) }
    d
}
fn hub(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = rbox(q, V::ZERO, vec3(0.0300, 0.0400, 0.0380), 0.009);
    d = si(d, (q.y + q.z) * FRAC_1_SQRT_2 - 0.0470, 0.003);
    d = su(d, cyl(q, vec3(0.0, -0.0600, 0.0), 1, 0.0285, 0.0290, 0.004), 0.010);
    for y in [-0.0440, -0.0850] { d = su(d, cyl(q, vec3(0.0, y, 0.0), 1, 0.0315, 0.0040, 0.002), 0.002) }
    // clamping ears in front of the neck with a slot between them
    d = su(d, rbox(q, vec3(0.0, -0.0645, -0.0320), vec3(0.0125, 0.0165, 0.0120), 0.003), 0.004);
    d = ss(d, rbox(q, vec3(0.0, -0.0645, -0.0400), vec3(0.0017, 0.0300, 0.0200), 0.0005), 0.001);
    // three cooling ribs on the cheeks
    for y in [-0.014, 0.002, 0.018] { d = ss(d, rbox(q, vec3(0.0310, y, 0.0), vec3(0.0036, 0.0042, 0.0240), 0.002), 0.002) }
    if hi { d = dents(cast(d, p, 43), q, &[(vec3(0.028, 0.039, -0.018), 0.0080), (vec3(0.022, 0.030, 0.034), 0.0070), (vec3(0.031, -0.034, -0.030), 0.0070)]) }
    d
}
/// Glazed sheds, large to small, each with a drip edge; the middle one has lost a piece.
fn ceramic(p: V, hi: bool) -> f32 {
    let r = vec2(p.x, p.y - HEAD).length();
    let z = p.z;
    let mut d = cyl(p, vec3(0.0, HEAD, 0.0980), 2, 0.0190, 0.0590, 0.003);
    for (i, big) in [0.0520, 0.0460, 0.0400].into_iter().enumerate() {
        let at = 0.0600 + 0.0360 * i as f32;
        // a bell that opens towards the hub
        let skin = z - at - 0.0215 * (1.0 - (r / big).powi(2)).max(0.0).sqrt();
        let shed = si(si(skin, at - 0.0030 - z, 0.0025), r - big, 0.0030);
        d = su(d, shed * 0.75, 0.0030);
        d = su(d, vec2(r - big + 0.0032, z - at + 0.0005).length() - 0.0034, 0.002);
    }
    let bite = sphere(p, vec3(0.041, HEAD + 0.024, 0.0950), 0.0125) + 0.002 * fbm3(p * 120.0, 2, 9);
    d = ss(d, bite, 0.0008);
    if hi { d += 0.00009 * (r * 1500.0).sin() }
    d
}
/// Copper terminal behind the insulators: a cone with a bead, two turned grooves and a blunt, burnt end.
fn terminal(p: V, hi: bool) -> f32 {
    let c = vec3(p.x, p.y - HEAD, p.z);
    let r = vec2(c.x, c.y).length();
    let cone_to = |z0: f32, r0: f32, z1: f32, r1: f32| si((r - lerp(r0, r1, ((c.z - z0) / (z1 - z0)).clamp(0.0, 1.0))) * 0.93, (c.z - z1).max(z0 - c.z), 0.0025);
    let mut d = cone_to(0.176, 0.0190, 0.262, 0.0065);
    d = su(d, vec2(r - 0.0165, c.z - 0.190).length() - 0.0042, 0.002);
    for at in [0.204, 0.211] { d = ss(d, vec2(r - lerp(0.0190, 0.0065, (at - 0.176) / 0.086), c.z - at).length() - 0.0014, 0.0006) }
    if hi { d = dents(d, p, &[(vec3(0.010, HEAD + 0.007, 0.236), 0.0060), (vec3(-0.012, HEAD + 0.004, 0.214), 0.0060)]) }
    d
}
/// Painted ring above the grip.
fn ring(p: V, _: bool) -> f32 { span(oval(p, 0.0218, 0.0240), p, 0.0800, 0.0920, 0.003) }
fn body(p: V) -> f32 {
    let k = 0.0010 * (-((p.y - 0.240) / 0.080).powi(2)).exp();
    oval(p, 0.0178 - k, 0.0202 - k)
}
fn handle(p: V, hi: bool) -> f32 {
    let d = span(body(p), p, 0.0700, HEAD - 0.070, 0.004);
    if hi { d + 0.00015 * fbm3(p * 90.0, 2, 3) } else { d }
}
/// Dipped rubber grip: swelling under the palm, a stop above and a knob below, with a running groove for the fingers.
fn grip(p: V, hi: bool) -> f32 {
    let y = p.y;
    let swell = 0.0018 * (-((y - 0.002) / 0.026).powi(2)).exp() + 0.0015 * (-((y + 0.150) / 0.026).powi(2)).exp() + 0.0050 * smoothstep(0.058, 0.074, y) + 0.0055 * smoothstep(-0.196, -0.214, y);
    let mut d = span(oval(p, 0.0200, 0.0222) - swell, p, FOOT - 0.012, 0.0780, 0.005);
    let a = (p.z - sweep(y)).atan2(p.x) / TAU;
    let s = y / 0.0150 - a;
    let groove = (s - s.round()).abs() * 0.0150;
    let inside = smoothstep(-0.190, -0.178, y) * smoothstep(0.052, 0.040, y);
    d += 0.0020 * smoothstep(0.0036, 0.0012, groove) * inside;
    if hi { d += 0.0002 * fbm3(p * 170.0, 2, 7); d = dents(d, p, &[(vec3(0.020, FOOT - 0.008, sweep(FOOT) + 0.014), 0.0070)]) }
    d * 0.85
}
/// Flat braid from the hub to its clamp, standing off the handle in a slack bow on the right.
static EARTH: LazyLock<Vec<Vec2>> = LazyLock::new(|| curve2(&[(0.0350, HEAD - 0.020), (0.0400, HEAD - 0.052), (0.0370, 0.330), (0.0290, 0.270), (0.0300, 0.205), (0.0245, 0.150), (0.0215, 0.112)], 5));
fn braid(p: V, hi: bool) -> f32 {
    let (off, t) = along(vec2(p.x, p.y), &EARTH);
    let mut d = si(off.abs() - 0.0021, p.z.abs() - 0.0100, 0.0012);
    if hi {
        let len = t * 0.32;
        let weave = ((len + p.z) * 700.0).sin() * ((len - p.z) * 700.0).sin();
        d -= 0.0007 * weave;
    }
    d * 0.8
}
/// Bolts of the hub, the two ends of the earth strap, washers between the sheds and the terminal.
fn fittings(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = 1.0f32;
    for y in [-0.0560, -0.0730] { d = d.min(hex(q, vec3(0.0145, y, -0.0350), 0, 0.0056, 0.0036)) }
    d = d.min(cyl(p, vec3(0.0380, HEAD - 0.0200, 0.0), 0, 0.0100, 0.0018, 0.0006)).min(hex(p, vec3(0.0420, HEAD - 0.0200, 0.0), 0, 0.0078, 0.0040));
    d = d.min(hex(q, vec3(0.0, 0.0420, -0.0060), 1, 0.0090, 0.0040));
    d = d.min(cyl(p, vec3(0.0, HEAD, 0.0420), 2, 0.0310, 0.0060, 0.002)).min(cyl(p, vec3(0.0, HEAD, 0.1610), 2, 0.0250, 0.0050, 0.002));
    d = d.min(hex(p, vec3(0.0, HEAD, 0.1705), 2, 0.0185, 0.0050));
    // band clamp round neck and braid
    let around = su(body(p) - 0.0022, rbox(p, vec3(0.0200, 0.1200, 0.0), vec3(0.0045, 0.0300, 0.0120), 0.002), 0.003);
    d = d.min(si(around, (p.y - 0.1200).abs() - 0.0065, 0.0012));
    d = d.min(hex(p, vec3(0.0250, 0.1200, 0.0), 0, 0.0046, 0.0036));
    if hi { d += 0.0003 * facet(p, 0.0050, 31) }
    d
}

fn parts() -> Vec<Def> {
    let (iron, bare) = (Mat::GunMetal, Mat::MetalBare);
    vec![
        part("prongs", "forged", (iron, PRONG), within(0.062, HEAD - 0.060, HEAD + 0.060, -0.308, -0.024), (0.0021, 3000, 0.0010), prongs).lengthwise(),
        part("core", "copper", (bare, COPPER), within(0.030, HEAD - 0.026, HEAD + 0.024, -0.208, -0.028), (0.0020, 500, 0.0010), core),
        part("hub", "cast", (iron, HUB), within(0.040, HEAD - 0.096, HEAD + 0.048, -0.052, 0.046), (0.0020, 1900, 0.0010), hub),
        part("ceramic", "ceramic", (Mat::Plaster, CREAM), within(0.058, HEAD - 0.058, HEAD + 0.058, 0.034, 0.164), (0.0019, 2900, 0.0009), ceramic),
        part("terminal", "copper", (bare, COPPER), within(0.028, HEAD - 0.026, HEAD + 0.026, 0.168, 0.268), (0.0016, 700, 0.0007), terminal).lengthwise(),
        part("ring", "enamel", (Mat::MetalPainted, CORAL), within(0.028, 0.074, 0.098, -0.030, 0.030), (0.0017, 300, 0.0009), ring),
        part("handle", "resin", (Mat::Plaster, RESIN), within(0.024, 0.064, HEAD - 0.064, -0.026, 0.026), (0.0024, 300, 0.0012), handle),
        part("grip", "rubber", (Mat::Rubber, INK), within(0.034, FOOT - 0.018, 0.084, -0.034, 0.066), (0.0019, 1700, 0.0009), grip),
        part("braid", "copper", (bare, COPPER), within(0.048, 0.106, HEAD - 0.012, -0.015, 0.015), (0.0016, 700, 0.0007), braid),
        part("fittings", "steel", (bare, STEEL), within(0.050, 0.106, HEAD + 0.052, -0.044, 0.182), (0.0015, 1400, 0.0008), fittings),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn conductor_fits_the_swing() { super::check(&super::PICK) }
}
