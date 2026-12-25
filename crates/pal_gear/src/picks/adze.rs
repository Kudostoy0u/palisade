//! ADZE: a boat builder's smoothing tool grown to the size of a weapon. A long curved blade, its edge ACROSS the handle, hollow inside with a spine
//! along its back, strikes; a tapering timber poll shod with brass trails. The handle is glued up from five layers of two woods, strapped with
//! riveted iron at the neck, and ends in a squared, hooked foot. Our own design.
use super::kit::*;
use pal_core::math::{fbm3, smoothstep};
use pal_core::*;
use std::sync::LazyLock;

const BLADE: u32 = 0x8A9296; const SOCKET: u32 = 0x3E434B; const WOOD: u32 = 0xA97845; const BRASS: u32 = 0xB98A42; const IRON: u32 = 0x565B62;
/// Where the middle of the edge strikes, relative to the head.
const TIP: (f32, f32) = (0.292, -0.074);

pub const PICK: Pick = Pick { mesh: "gear/pickaxe_adze", title: "Adze", line: "A shipwright's blade on a handle glued from five layers of wood.", parts, sockets: sockets(HEAD + TIP.1, TIP.0) };

/// Middle line of the blade in the plane of the swing: (ahead, above the head's middle), a little longer than the blade.
static BEND: LazyLock<Vec<Vec2>> = LazyLock::new(|| curve2(&[(0.018, 0.012), (0.070, 0.027), (0.130, 0.030), (0.190, 0.013), (0.243, -0.024), (0.285, -0.066), (0.305, -0.092)], 6));
fn blade(p: V, hi: bool) -> f32 {
    let q = vec2(-p.z, p.y - HEAD);
    let (off, t) = along(q, &BEND);
    let x = p.x.abs();
    let half = lerp(0.0110, 0.0030, smoothstep(0.05, 0.75, t));
    let spine = 0.0065 * (-(x / 0.0085).powi(2)).exp() * (1.0 - smoothstep(0.35, 0.72, t));
    // the flanks bend down: hollow inside, like a gouge
    let off = off + 2.1 * x * x * smoothstep(0.10, 0.45, t);
    // edge at right angles to the curve's end, bowed by 6 mm
    let dir = vec2(0.70, -0.714);
    let to_edge = dir.dot(q - vec2(TIP.0, TIP.1)) + 2.0 * x * x;
    let ground = 0.0010 + 0.24 * (-to_edge).max(0.0);
    let width = 0.0200 + 0.0370 * smoothstep(0.16, 0.86, t).powf(1.25);
    let mut d = si(si(off - half.min(ground) - spine, -off - half.min(ground), 0.0015), x - width, 0.0030);
    d = si(d, to_edge.max(0.030 + p.z), 0.0010);
    if hi {
        d += 0.0010 * (facet(p, 0.0150, 27) - 0.45) * (1.0 - smoothstep(0.60, 0.75, t));
        // lines of the grindstone and nicks near the edge
        d += 0.00008 * (x * 1700.0 + 6.0 * fbm3(p * 30.0, 2, 3)).sin() * smoothstep(0.66, 0.74, t);
        d = ss(d, -to_edge - 0.011 * (fbm3(vec3(p.x * 80.0, 0.0, 0.0), 2, 9) - 0.54).max(0.0), 0.0006);
        d = dents(d, p, &[(vec3(0.022, HEAD + 0.026, -0.150), 0.0085), (vec3(-0.026, HEAD + 0.010, -0.190), 0.0080), (vec3(0.030, HEAD - 0.026, -0.236), 0.0075)]);
    }
    d * 0.82
}
/// Cast socket: takes the blade in front, the timber behind and the handle from below.
fn socket(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y - HEAD, p.z);
    let mut d = rbox(q, vec3(0.0, 0.002, 0.0), vec3(0.0290, 0.0420, 0.0370), 0.007);
    // jaw round the root of the blade, clipped above
    d = su(d, si(rbox(q, vec3(0.0, 0.016, -0.0480), vec3(0.0275, 0.0235, 0.0260), 0.005), (q.y - q.z) * FRAC_1_SQRT_2 - 0.0640, 0.003), 0.008);
    d = su(d, rbox(q, vec3(0.0, 0.004, 0.0400), vec3(0.0335, 0.0335, 0.0120), 0.004), 0.006);
    d = su(d, rbox(q, vec3(0.0, -0.0480, 0.0), vec3(0.0250, 0.0140, 0.0290), 0.005), 0.006);
    if hi { d = dents(cast(d, p, 21), q, &[(vec3(0.029, 0.034, 0.010), 0.0075), (vec3(0.027, 0.036, -0.060), 0.0070), (vec3(0.033, -0.026, 0.045), 0.0065)]) }
    d
}
fn poll_half(z: f32) -> f32 { lerp(0.0285, 0.0225, ((z - 0.045) / 0.125).clamp(0.0, 1.0)) }
fn poll(p: V, hi: bool) -> f32 {
    let q = vec3(p.x, p.y - HEAD - 0.004, p.z);
    let r = poll_half(p.z) - 0.005;
    let c = vec2(q.x.abs() - r, q.y.abs() - r);
    let mut d = si(c.max(Vec2::ZERO).length() + c.x.max(c.y).min(0.0) - 0.005, (q.z - 0.176).max(0.040 - q.z), 0.003);
    if hi {
        // the fibres of this block run along the blow
        d = woody(d, vec3(p.y, p.z, p.x), 15);
        d = dents(d, vec3(p.x.abs(), p.y, p.z), &[(vec3(0.026, HEAD + 0.018, 0.085), 0.0080), (vec3(0.014, HEAD + 0.030, 0.110), 0.0085)]);
    }
    d * 0.95
}
/// Brass shoe on the poll, a thinner band by the socket, a cap under the foot.
fn brass(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), (p.y - HEAD - 0.004).abs(), p.z);
    let shell = |extra: f32, from: f32, to: f32| { let r = poll_half(p.z) + extra; si(si(q.x.max(q.y) - r, (q.x + q.y) * FRAC_1_SQRT_2 - r * 1.27, 0.002), (p.z - to).max(from - p.z), 0.0025) };
    let mut d = shell(0.0034, 0.128, 0.192);
    d = su(d, shell(0.0062, 0.128, 0.139), 0.002);
    d = d.min(shell(0.0030, 0.058, 0.072));
    for (x, y) in [(1.0, 0.0), (0.0, 1.0)] {
        let r = poll_half(0.154) + 0.0032;
        for side in [-0.010, 0.010] { d = d.min(rivet(q, vec3(x * r + (1.0 - x) * 0.0100, y * r, 0.152 + side), vec3(x, y, 0.0), 0.0042)) }
    }
    if hi { d += 0.0004 * fbm3(p * 60.0, 2, 13); d = dents(d, vec3(p.x, p.y - HEAD - 0.004, p.z), &[(vec3(0.012, 0.014, 0.193), 0.0085), (vec3(-0.014, -0.010, 0.193), 0.0080), (vec3(0.024, 0.021, 0.186), 0.0070), (vec3(0.004, -0.024, 0.178), 0.0065)]) }
    d
}
/// Section of the handle: a rounded rectangle, deeper along the blow.
fn body(p: V) -> f32 {
    let swell = 0.0014 * (-((p.y - 0.004) / 0.045).powi(2)).exp() + 0.0012 * (-((p.y + 0.150) / 0.040).powi(2)).exp();
    let q = vec2(p.x.abs() - 0.0162 - swell, (p.z - sweep(p.y)).abs() - 0.0222 - swell) + 0.0080;
    q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - 0.0080
}
/// Glue lines lie 9 mm apart along the blow.
fn glue(p: V) -> f32 { let s = (p.z - sweep(p.y)) / 0.0090 + 0.5; (s - s.round()).abs() * 0.0090 }
fn handle(p: V, hi: bool) -> f32 {
    let mut d = span(body(p), p, FOOT - 0.002, HEAD - 0.010, 0.004);
    // squared foot, hooked forward
    let foot = vec3(0.0, FOOT - 0.0060, sweep(FOOT) - 0.0100);
    d = su(d, si(rbox(p, foot, vec3(0.0190, 0.0230, 0.0440), 0.006), (foot.y - p.y + foot.z - p.z) * FRAC_1_SQRT_2 - 0.0370, 0.003), 0.016);
    if hi { d = dents(woody(d, p, 9) + 0.0006 * smoothstep(0.0009, 0.0002, glue(p)), p, &[(vec3(0.0165, 0.205, 0.006), 0.0070), (vec3(-0.0165, 0.120, -0.008), 0.0065), (foot + vec3(0.018, -0.012, -0.026), 0.0085), (foot + vec3(-0.012, -0.020, 0.030), 0.0080)]) }
    d * 0.95
}
/// Iron straps on both flanks of the neck with four rivets each, a band below them, and the wedge in the socket.
fn straps(p: V, hi: bool) -> f32 {
    let q = vec3(p.x.abs(), p.y, p.z);
    let taper = 0.0125 - 0.0045 * smoothstep(0.33, 0.235, p.y);
    let mut d = rbox(q, vec3(0.0175, 0.3000, 0.0), vec3(0.0024, 0.0780, taper), 0.0012);
    d = su(d, cyl(q, vec3(0.0175, 0.2340, 0.0), 0, 0.0120, 0.0024, 0.0010), 0.002);
    d = d.min(span(body(p) - 0.0030, p, 0.2050, 0.2160, 0.0015));
    for y in [0.236, 0.268, 0.300, 0.340] { d = d.min(rivet(q, vec3(0.0196, y, 0.0), V::X, 0.0050)) }
    d = d.min(rbox(p, vec3(0.0, HEAD + 0.0440, 0.0), vec3(0.0190, 0.0070, 0.0042), 0.001));
    for z in [-0.018, 0.018] { d = d.min(hex(vec3(q.x, p.y, p.z), vec3(0.0310, HEAD, z), 0, 0.0078, 0.0040)) }
    if hi { d += 0.0004 * facet(p, 0.0060, 31) }
    d
}

fn parts() -> Vec<Def> {
    vec![
        part("blade", "steel", (Mat::MetalBare, BLADE), within(0.066, HEAD - 0.104, HEAD + 0.050, -0.306, -0.022), (0.0020, 3400, 0.0010), blade).lengthwise(),
        part("socket", "cast", (Mat::GunMetal, SOCKET), within(0.040, HEAD - 0.070, HEAD + 0.052, -0.082, 0.060), (0.0020, 1900, 0.0010), socket),
        part("poll", "timber", (Mat::WoodPainted, WOOD), within(0.036, HEAD - 0.034, HEAD + 0.042, 0.034, 0.182), (0.0022, 600, 0.0010), poll).lengthwise(),
        part("brass", "brass", (Mat::MetalBare, BRASS), within(0.040, HEAD - 0.036, HEAD + 0.044, 0.050, 0.200), (0.0016, 1900, 0.0008), brass),
        part("handle", "timber", (Mat::WoodPainted, WOOD), within(0.030, FOOT - 0.036, HEAD - 0.004, -0.036, 0.074), (0.0022, 1700, 0.0010), handle),
        part("straps", "forged", (Mat::GunMetal, IRON), within(0.042, 0.198, HEAD + 0.058, -0.034, 0.034), (0.0014, 1900, 0.0008), straps),
    ]
}

#[cfg(test)]
mod tests {
    #[test]
    fn adze_fits_the_swing() { super::check(&super::PICK) }
}
