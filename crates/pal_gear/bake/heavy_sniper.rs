//! Surfaces of the heavy .50 rifle with the eight-sided receiver (x right, y up, forward), metres; places are those of the model's own outlines.
use super::finish::{dots, dusty, of, parkerised, scraped, soot, worn};
use super::*;
/// Steel before any wear, in three steps, so the large plates keep apart: receiver lightest, lower housing and well a clear step darker, barrel deepest.
/// Little metal on the plates on purpose: a phosphate coat is dull, and with more of it the plates go black in the engine (L* 8 measured at 0.80, goal 30). Barrel and muzzle brake keep theirs, like the bare bolt and its handle, or the whole gun turns into one matt grey.
fn coat(l: Look<'static>) -> Look<'static> { l.with(|s, o| { let (f, y) = (-s.p.z, s.p.y); let barrel = f > 0.6400 && vec2(s.p.x, y - 0.0934).length() < 0.0160; let brake = f > 1.0050; let well = s.p.x.abs() < 0.0253 && f > 0.0905; let lower = if y > 0.0880 || f > 0.3000 || barrel { 0.0 } else if well { 1.0 } else { smoothstep(0.280, 0.060, f) };
    o.col = o.col.lerp(if brake { hex(0x5C6064) } else if barrel { hex(0x41454A) } else { hex(0x4C5054).lerp(hex(0x2D3033), lower) }, 0.85); o.metal = if barrel || brake { 0.62 } else { 0.18 }; if barrel || brake { o.rough -= 0.08 } }) }
/// Life on the large plates: corners a shade paler and broken up, a thin film in broad clouds, long shallow scuffs roughly along the gun.
fn plates(l: Look<'static>, pale: f32, seed: u32) -> Look<'static> { l.with(move |s, o| { let e = smoothstep(0.14, 0.50, s.edge) * smoothstep(0.30, 0.70, fb(s.p * 34.0, 3, seed)); o.col = tint(o.col, pale * e); o.rough -= 0.06 * e;
    let c = smoothstep(0.42, 0.82, fb(s.p * 11.0, 4, seed + 1)); o.col = o.col.lerp(hex(0x57534B), 0.16 * c * (1.0 - e)); o.rough += 0.07 * c; if s.gn.z.abs() > 0.8 { return }
    let (v, side) = if s.gn.y.abs() > 0.8 { (s.p.x, 2) } else { (s.p.y, (s.gn.x > 0.0) as u32) }; let cell = vec2(-s.p.z / 0.090, v / 0.014); let id = cell.floor(); let r = |n: u32| hash2(id.x as i32, id.y as i32, seed + 40 + side * 31 + n); if r(0) > 0.30 { return }
    let q = cell - id - 0.5; let u = q.x / (0.15 + 0.28 * r(1)); if u.abs() >= 1.0 { return } let d = (q.y - (r(2) - 0.5) * 0.4 - q.x * (r(3) - 0.4) * 0.5) * 0.014; let w = 0.00026f32.max(s.px * 0.6);
    let t = 0.50 * (-(d / w).powi(2)).exp() * (1.0 - u * u) * smoothstep(0.25, 0.60, fb(s.p * 150.0, 2, seed + 7)); o.col = o.col.lerp(hex(0x70757A), t); o.h -= 0.00005 * t }) }
/// Polymer rubbed dull and a little paler where it is set down, without an edge to the spot.
fn dulled(l: Look<'static>, spots: Vec<(Vec3, f32)>) -> Look<'static> { l.with(move |s, o| { let mut g = 0.0f32; for (c, r) in &spots { g = g.max((-(s.p.distance(*c) / r).powi(2)).exp()) } let t = g * smoothstep(0.15, 0.75, fb(s.p * 120.0, 4, 23)); o.col = tint(o.col, 0.26 * t); o.rough = lerp(o.rough, 0.86, t) }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let both = |a: (f32, f32, f32), b: (f32, f32, f32), r: f32| [(at(a.0, a.1, a.2), at(b.0, b.1, b.2), r), (at(-a.0, a.1, a.2), at(-b.0, b.1, b.2), r)];
    match p.col {
        // steel: the cocking handle polishes its knob and the lower edge of the port; the magazine scrapes the mouth of the well, the ground the butt frame and the feet
        0x42464B => { let mut rims = vec![(at(0.0290, 0.0886, 0.0300), at(0.0290, 0.0886, 0.2650), 0.0026), (at(0.0247, 0.0830, 0.0700), at(0.0247, 0.0830, 0.2400), 0.0024)];
            rims.extend(both((0.0250, 0.0070, 0.0960), (0.0250, 0.0400, 0.2680), 0.0030)); rims.extend(both((0.0150, -0.0170, -0.2960), (0.0150, -0.0040, -0.1850), 0.0032)); rims.extend(both((0.0260, 0.0340, 0.3640), (0.0260, 0.0560, 0.3640), 0.0024)); rims.extend(both((0.0287, 0.0740, 1.0270), (0.0287, 0.0740, 1.0880), 0.0020)); rims.extend(both((0.0287, 0.1130, 1.0270), (0.0287, 0.1130, 1.0880), 0.0020));
            let bare = vec![(at(0.0530, 0.0715, 0.2640), 0.009), (at(0.0480, 0.0850, 0.2600), 0.006), (at(-0.0495, 0.1000, 0.3700), 0.006)];
            dots(dusty(soot(scraped(worn(plates(coat(of(p, -0.02, 0.13).unwrap_or_else(|| other(p))), 0.26, 61), bare, 0.45), rims, 0.72), 1.000, 1.075, 0.62), 0x5E5546, vec![(vec3(-0.012, 0.1215, 0.040), vec3(0.012, 0.1325, 0.640)), (vec3(-0.030, 0.030, 0.400), vec3(0.030, 0.064, 0.640))], 0.42)
                .hands(vec![(at(0.0, 0.0650, 0.3150), 0.050), (at(0.0, 0.1200, -0.1500), 0.050), (at(0.0, 0.0180, 0.0600), 0.012)], 0.35), 1.0, vec![(0.0160, 0.0560, 0.0014, 0xB03A2A)]) }
        // magazine: a step lighter than the well, its corners rubbed by it, the floor plate by the ground
        0x42464E => { let mut rims = vec![]; for f in [(0.1060, 0.0150, -0.0680), (0.2518, 0.0330, -0.0470)] { rims.extend(both((0.0182, f.1, f.0), (0.0182, f.2, f.0), 0.0020)) } rims.extend(both((0.0184, -0.0745, 0.1080), (0.0184, -0.0520, 0.2500), 0.0018));
            scraped(plates(parkerised(-0.080, 0.060).with(|_, o| { o.col = o.col.lerp(hex(0x5A5E62), 0.85); o.metal = 0.18 }), 0.24, 83), rims, 0.70).hands(vec![(at(0.0185, -0.0400, 0.1790), 0.045), (at(-0.0185, -0.0400, 0.1790), 0.045)], 0.30) }
        // telescope: black anodised, finer than the steel; the rings below it belong to the mount
        0x42464D => dusty(scraped(parkerised(0.140, 0.205).with(|_, o| { o.col = o.col.lerp(hex(0x2B2D30), 0.85); o.metal = 0.25; o.rough = 0.60 }), vec![(at(0.0230, 0.1730, 0.0910), at(0.0230, 0.1730, 0.1070), 0.0014), (at(0.0230, 0.1730, 0.1790), at(0.0230, 0.1730, 0.1950), 0.0014)], 0.40), 0x5E5546, vec![(vec3(-0.030, 0.128, 0.090), vec3(0.030, 0.158, 0.200))], 0.30),
        0x303235 => dulled(of(p, -0.065, 0.040).unwrap_or_else(|| other(p)).hands(vec![(at(0.0, 0.0, 0.0), 0.040), (at(0.0, -0.030, -0.018), 0.030), (at(-0.0495, 0.1280, 0.3070), 0.045)], 0.55), vec![(at(0.0, -0.0610, -0.0330), 0.014), (at(-0.0600, 0.1376, 0.2560), 0.010), (at(-0.0600, 0.1376, 0.3580), 0.010)]),
        // the number is stamped and filled with paint; holes are black, the two lenses dark glass with a faint light from above
        0x8B8D8C => Look::new(p.col, 0.70, 0.0).mottle(0.20, 0.006, 3),
        0x0C0D0F => Look::new(p.col, 0.90, 0.0).with(|s, o| if s.p.y > 0.1460 { let t = smoothstep(-0.010, 0.026, s.p.y - 0.1730); o.col = hex(0x070B0E).lerp(hex(0x24323A), t); o.rough = 0.12 } else { o.metal = 1.0; o.ao *= 0.5 }),
        _ => of(p, -0.02, 0.13).unwrap_or_else(|| other(p)),
    }
}
