//! Surfaces of the line thrower and its hook (x right, y up, forward), metres; and the layers it shares with the launch pad and the push charge.
use super::finish::{black_polymer, pad, parkerised, scraped};
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let ax = at(0.0, -0.017, 0.133);
    match p.col {
        // frame: worn enamel over cast metal; chipped along its edges, scraped where the drum is lifted out and where it is set down
        0x2F6463 => scraped(enamel(0x2F6463, 0x1D4140, 0.030, 0.128).grain(0.0016, 1.1, 3).hands(vec![(at(0.028, 0.070, 0.020), 0.030), (at(-0.028, 0.070, 0.020), 0.030), (at(0.0, 0.120, 0.080), 0.040)], 0.8),
                vec![(at(0.028, 0.036, 0.074), at(0.028, 0.044, 0.180), 0.0035), (at(-0.028, 0.036, 0.074), at(-0.028, 0.044, 0.180), 0.0035), (at(0.026, 0.120, 0.120), at(0.026, 0.120, 0.160), 0.0030), (at(-0.026, 0.120, 0.012), at(-0.026, 0.120, 0.060), 0.0030)], 0.65)
            .chip(0x4C5053, 0.52, 0.7, 0.40, 21).strike(0x4C5053, 0.52, 0.7, 0.34, 22).text("LINE 60 M", vec2(-0.0120, 0.0790), 0.0085, 1.0, 0xCFC3A6).text("LINE 60 M", vec2(0.0400, 0.0790), 0.0085, -1.0, 0xCFC3A6).dirt(0x221C14, 0.9),
        // bottle: cream enamel, grey where its straps have worked
        0xE9DDC3 => enamel(0xDED2B8, 0x9C8A6B, 0.040, 0.118).with(|s, o| { let f = -s.p.z; let d = [-0.082f32, -0.167].iter().map(|c| ((f - c).abs() - 0.0070).max(0.0)).fold(f32::MAX, f32::min); let n = fb(s.p * 60.0, 3, 15); let t = (-(d / 0.0035).powi(2)).exp() * saturate(n * 1.7 - 0.25) * 0.75; o.col = o.col.lerp(hex(0x5B5040), t); o.rough += 0.15 * t }).chip(0x5A5E61, 0.50, 0.7, 0.42, 23).dirt(0x3A2E20, 0.8),
        // the coral band on the bottle
        0xEE6345 => enamel(0xD9583C, 0x96381F, -0.03, 0.09).chip(0x5A5E61, 0.50, 0.7, 0.36, 24).dirt(0x2E1710, 0.8),
        // discs of the drum: greasy round the axle only, so that they stay bright; chipped at the rim and at the holes. Then the folded hook:
        // its arms are so thin that every spot on them counts as an edge, hence the high limit for chips
        0xEE6346 => grease(enamel(0xE2603F, 0xB4482E, -0.07, 0.03).chip(0x5A5E61, 0.50, 0.7, 0.40, 26).dirt(0x2E1710, 0.7), vec![(ax + vec3(0.032, 0.0, 0.0), 0.0130), (ax - vec3(0.032, 0.0, 0.0), 0.0130)], 0.9),
        0xEE6347 => enamel(0xE2603F, 0xB4482E, 0.04, 0.11).chip(0x5A5E61, 0.50, 0.7, 0.56, 24).dirt(0x2E1710, 0.8),
        // cheeks, breech, cradle, fittings; the guide eye is polished by the running line, grease creeps out of the drum's bearing
        0x42464B => grease(parkerised(-0.03, 0.13).rub(vec![(at(0.0, 0.0370, 0.1850), 0.0095)], 0x767A7D, 0.34, 1.0, 0.42), vec![(ax + vec3(0.039, 0.0, 0.0), 0.017), (ax - vec3(0.039, 0.0, 0.0), 0.017)], 0.85),
        // drum and crank: turned steel, greasy at every joint, no soot
        0x5C6165 => grease(steel_grey(-0.07, 0.10), vec![(ax + vec3(0.045, 0.0, 0.0), 0.0150), (ax - vec3(0.040, 0.0, 0.0), 0.0150), (ax + vec3(0.050, -0.034, 0.0), 0.0130), (ax + vec3(0.050, -0.017, 0.002), 0.0085)], 1.0),
        0x303235 => grease(black_polymer(-0.07, 0.07), vec![(ax + vec3(0.050, -0.034, 0.0), 0.010)], 0.8),
        0xCDBB92 => rope(0xB9A67C, 0x4E3D26).with(move |s, o| wound(s, o, ax)).dirt(0x2A2116, 0.7),
        0x7C8387 => galvanised(vec![], 0.0),
        0xE6E1D3 => dial(),
        _ if p.mat == Mat::Rubber => pad(),
        _ => other(p),
    }
}
/// The thrown hook, origin at its eye. Its four points are at 45 degrees; there the zinc is scratched off along the barbs.
pub fn hook(p: &PaintPart) -> Look<'static> {
    let r = 0.0640 * std::f32::consts::FRAC_1_SQRT_2; let tips: Vec<Vec3> = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].iter().map(|(x, y)| vec3(x * r, y * r, -0.040)).collect();
    match p.col { 0x7C8387 => galvanised(tips, 0.024), 0xEE6347 => enamel(0xE2603F, 0xB4482E, -0.07, 0.05).chip(0x5A5E61, 0.50, 0.7, 0.56, 24).rub(vec![(vec3(0.0, 0.0, 0.0085), 0.0075)], 0x7E8285, 0.36, 1.0, 0.40).dirt(0x2E1710, 0.8), 0xE9DDC3 => enamel(0xDED2B8, 0x9C8A6B, -0.013, 0.006).chip(0x5A5E61, 0.50, 0.7, 0.36, 23).dirt(0x3A2E20, 0.8), 0x42464B => parkerised(-0.03, 0.03), _ => other(p) }
}

// ---------- layers shared with launch_pad.rs and shockwave.rs ----------
/// Enamel on metal, in use for years: uneven, dulled in clouds by dust, brighter where hands polish it.
pub fn enamel(col: u32, low: u32, y0: f32, y1: f32) -> Look<'static> { Look::new(col, 0.46, 0.0).mottle(0.20, 0.050, 3).grain(0.0008, 0.5, 2).fall(low, y0, y1, 0.45).light(0.70).with(|s, o| { let c = smoothstep(0.45, 0.85, fb(s.p * 15.0, 4, 32)); o.col = o.col.lerp(hex(0x7E7462), 0.12 * c); o.rough += 0.12 * c }) }
/// Grey steel of fittings, turned or stamped.
pub fn steel_grey(y0: f32, y1: f32) -> Look<'static> { Look::new(0x565B5F, 0.44, 0.75).mottle(0.20, 0.030, 7).brushed(0.5, 5).fall(0x3B3F43, y0, y1, 0.42).light(0.55).sheen(0.45).chip(0x767A7D, 0.38, 1.0, 0.50, 25).dirt(0x1A150E, 0.7) }
/// Old grease: dark brown, wet, thickest at the spot, with a rim of caught dust.
pub fn grease(l: Look<'static>, v: Vec<(Vec3, f32)>, k: f32) -> Look<'static> { l.with(move |s, o| { let mut g = 0.0f32; for (c, r) in &v { g = g.max((-(s.p.distance(*c) / r).powi(2)).exp()) } if g < 0.04 { return } let n = fb(s.p * 70.0, 4, 41); let e = g * (0.70 + 0.35 * saturate(1.0 - s.ao)) + (n - 0.5) * 0.42; let t = smoothstep(0.30, 0.52, e) * k; let rim = smoothstep(0.14, 0.30, e) * (1.0 - smoothstep(0.30, 0.46, e)) * k;
    o.col = o.col.lerp(hex(0x4A3F2E), 0.45 * rim).lerp(hex(0x211A12), 0.80 * t); o.rough = lerp(lerp(o.rough, 0.85, 0.6 * rim), 0.20 + 0.14 * n, t); o.metal *= 1.0 - 0.75 * t; o.h += 0.00012 * t * (0.6 + 0.8 * n) }) }
/// Hot-dip zinc: large dull crystals, white bloom in the corners. Near `tips` it is scratched through, always along the barb.
pub fn galvanised(tips: Vec<Vec3>, reach: f32) -> Look<'static> { Look::new(0x6B7175, 0.52, 0.75).with(|s, o| { let (a, b, id) = worley2(s.q / 0.0052 + vec2(noise2(s.q * 300.0, 5), noise2(s.q * 300.0, 6)) * 0.25, 61); o.col *= 0.86 + 0.26 * id; o.rough += 0.12 * (id - 0.5); o.col *= 1.0 - 0.06 * smoothstep(0.10, 0.0, b - a) }).mottle(0.14, 0.020, 6).light(0.6).sheen(0.40).with(move |s, o| {
        let g = tips.iter().map(|c| (-(s.p.distance(*c) / reach.max(1e-6)).powi(2)).exp()).fold(0.0f32, f32::max); if g < 0.06 { return } let a = fb(vec3(s.q.x * 1500.0, s.q.y * 60.0, 0.5), 3, 63); let b = fb(vec3((s.q.x + 0.18 * s.q.y) * 900.0, s.q.y * 45.0, 3.5), 2, 64); let e = g * (0.62 + 0.45 * saturate(s.edge * 2.0));
        let t = smoothstep(0.58, 0.72, a.max(b) * 0.72 + e * 0.46); let deep = smoothstep(0.80, 0.92, b * 0.8 + e * 0.30); o.col = o.col.lerp(hex(0x7E8285), 0.85 * t).lerp(hex(0x34302B), 0.75 * deep); o.rough = lerp(o.rough, 0.34, t * (1.0 - deep)); o.metal = lerp(o.metal, 1.0, t); o.h -= 0.00006 * t + 0.00008 * deep })
    .dirt(0x3A3126, 0.75) }
/// Laid rope: base colour only; `strand` draws the lay.
pub fn rope(col: u32, gap: u32) -> Look<'static> { let _ = gap; Look::new(col, 0.88, 0.0).mottle(0.26, 0.018, 4).light(0.75) }
/// Three-strand lay of a rope: `u` metres along it, `v` -1..1 across what one sees of it, `d` its thickness. Strands, single fibres, a few loose ones.
pub fn strand(s: &Surf, o: &mut Px, u: f32, v: f32, d: f32) {
    let ph = u / (d * 0.95) + v * 0.62; let id = ph.floor(); let q = ph - id - 0.5; let bump = 1.0 - (q * 2.0).powi(2); let edge = 1.0 - smoothstep(0.55, 1.0, v.abs()) * 0.55;
    // fibres run along the strand, which lies across the rope at a slant
    let along = v * d * 0.8 - u * 0.45; let fib = fb(vec3(q * 9.0 + id * 3.7, along * 260.0, id * 0.31), 3, 81); let fine = saturate(0.00055 / s.px); let loose = smoothstep(0.80, 0.86, fb(vec3(ph * 2.3, along * 900.0 + id * 7.0, v * 2.0), 2, 83));
    o.col = o.col.lerp(hex(0x4A3A24), 0.72 * (1.0 - bump).powi(2)); o.col = tint(o.col, ((fib - 0.5) * 0.95 * fine + 0.20 * (bump - 0.6)) * edge); o.col = o.col.lerp(hex(0xE4D7B4), 0.50 * loose * bump * fine); o.col *= 0.78 + 0.22 * edge;
    o.h += d * 0.09 * (bump - 0.5) + 0.00010 * (fib - 0.5) * fine; o.ao *= 1.0 - 0.35 * (1.0 - bump).powi(3) }
/// Line on the drum: eight turns side by side round the axle; the free end in front of it follows its own run.
fn wound(s: &Surf, o: &mut Px, ax: Vec3) { let e = vec2(s.p.y - ax.y, s.p.z - ax.z); if e.length() < 0.0418 && s.p.x.abs() < 0.0290 { let row = (s.p.x + 0.0288) / 0.0072; let v = (row - row.floor() - 0.5) * 2.0; strand(s, o, e.y.atan2(e.x) * 0.0405 + row.floor() * 0.0031, v, 0.0072); let gap = smoothstep(0.80, 1.0, v.abs()); o.col = o.col.lerp(hex(0x2C2115), 0.80 * gap) } else { strand(s, o, s.q.y, (s.n.x * 1.1).clamp(-1.0, 1.0), 0.0052) } }
/// Pressure gauge: ticks over 270 degrees, the last third in coral, dust under the glass.
fn dial() -> Look<'static> { Look::new(0xD8D0BC, 0.30, 0.0).with(|s, o| { let l = Quat::from_rotation_x(-(std::f32::consts::FRAC_PI_2 - 0.55)) * (s.p - vec3(-0.0265, 0.1300, -0.0020)); let q = vec2(l.x, l.z); let r = q.length(); let a = q.x.atan2(-q.y); let t = (a / 2.36 + 1.0) * 0.5; if !(0.0..=1.0).contains(&t) { return } let c = t * 10.0; let d = (c - c.round()).abs() / 10.0 * 4.72 * r; let long = c.round() as i32 % 5 == 0; let w = if long { 0.00045 } else { 0.00026 };
    let k = cov(d - w, s.px * 0.7) * cov((r - 0.0118).abs() - if long { 0.0019 } else { 0.0012 }, s.px * 0.7); if t > 0.70 { let z = cov((r - 0.0138).abs() - 0.0005, s.px * 0.7); o.col = o.col.lerp(hex(0xD9583C), z) } o.col = o.col.lerp(hex(0x25282B), k) }).light(0.4).dirt(0x4A3F30, 0.6) }
