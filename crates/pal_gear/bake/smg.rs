//! Surfaces of the roller-locked submachine gun (x right, y up, forward), metres.
use super::finish::{dots, dusty, of, scraped, soot};
use super::*;
/// Photo units of the model file: (along, down) to (forward, height).
const U: f32 = 0.000_595; fn at(x: f32, along: f32, down: f32) -> Vec3 { vec3(x, (322.0 - down) * U, -(along - 545.0) * U) }
fn photo(p: Vec3) -> (f32, f32) { (-p.z / U + 545.0, 322.0 - p.y / U) }
/// Both checkered fields of the handguard: rows of small pyramids, worn flat where the hand lies.
fn checkered(l: Look<'static>) -> Look<'static> { l.with(|s, o| { let (f, d) = photo(s.p); if s.gn.x.abs() < 0.35 { return }
    let field = smoothstep(888.0, 890.0, f) * smoothstep(1080.0, 1078.0, f) * (smoothstep(129.0, 131.0, d) * smoothstep(149.0, 147.0, d) + smoothstep(171.0, 173.0, d) * smoothstep(186.0, 184.0, d)); if field <= 0.0 { return }
    let (u, v) = ((f + d * 1.2) / 5.2, (f - d * 1.2) / 5.2); let w = |t: f32| (t.fract().abs() - 0.5).abs() * 2.0; let k = w(u).min(w(v)); let flat = smoothstep(0.35, 0.75, fb(s.p * 34.0, 3, 12)); let h = smoothstep(0.05, lerp(0.75, 0.50, flat), k); o.h += 0.00042 * field * (h - 1.0); o.col = tint(o.col, field * (0.34 * h - 0.24)); o.rough = lerp(o.rough, 0.60, 0.5 * field * h * flat) }) }
/// The grip housing a step paler than the grip below its seam, so the lower half does not close up to one shape.
fn stepped(l: Look<'static>) -> Look<'static> { l.with(|s, o| { let (f, d) = photo(s.p); let grip = smoothstep(258.0, 268.0, d) * smoothstep(440.0, 470.0, f); let house = smoothstep(262.0, 256.0, d) * smoothstep(480.0, 490.0, f) * smoothstep(765.0, 755.0, f); o.col = tint(o.col, 0.10 * house - 0.08 * grip); o.rough = lerp(o.rough, 0.78, 0.6 * grip) }) }
/// Steel before any wear: magazine one small step lighter than the receiver, stock rails and end cap a step darker.
fn coat(l: Look<'static>) -> Look<'static> { l.with(|s, o| { let (f, d) = photo(s.p); let mag = d > 236.0 + (820.0 - f) * 0.38 && f > 752.0; if mag { o.col = o.col.lerp(hex(0x505459), 0.90) } else if f < 440.0 { o.col = o.col.lerp(hex(0x35383C), 0.70) } }) }
/// Thin dull lines along edges that something slides on; they fade in and out.
fn rubbed(l: Look<'static>, v: Vec<(Vec3, Vec3, f32)>) -> Look<'static> { l.with(move |s, o| { let mut g = 0.0f32; for (a, b, r) in &v { let e = *b - *a; let t = ((s.p - *a).dot(e) / e.length_squared().max(1e-9)).clamp(0.0, 1.0); g = g.max((-(s.p.distance(*a + e * t) / r).powi(2)).exp()) } if g < 0.05 { return }
    let t = 0.80 * smoothstep(0.22, 0.70, g) * smoothstep(0.26, 0.58, fb(s.p * 42.0, 3, 29)); o.col = o.col.lerp(hex(0x7E8285), t); o.rough = lerp(o.rough, 0.54, t); o.metal = lerp(o.metal, 0.8, t) }) }
fn both(f: impl Fn(f32) -> (Vec3, Vec3, f32)) -> Vec<(Vec3, Vec3, f32)> { vec![f(1.0), f(-1.0)] }
/// Black polymer in its own hue only: light, dust and hands all shift it a little, and the sum read as olive beside the blue-grey steel. Paint dots keep theirs.
/// The same last layer as on the tactical shotgun and the service pistol.
fn neutral(l: Look<'static>, own: u32) -> Look<'static> { l.with(move |_, o| { let (k, own) = (vec3(0.30, 0.59, 0.11), hex(own)); o.col = own * (o.col.dot(k) / own.dot(k)) }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let Some(l) = of(p, -0.06, 0.15) else { return other(p) };
    match p.col {
        0x303235 => dots(neutral(dusty(stepped(checkered(l.hands(vec![(at(0.0, 545.0, 320.0), 0.044), (at(0.0, 960.0, 180.0), 0.050), (at(0.0, 80.0, 220.0), 0.030)], 0.45))), 0x474849, vec![(vec3(-0.03, 0.070, 0.180), vec3(0.03, 0.125, 0.350)), (vec3(-0.03, 0.030, -0.06), vec3(0.03, 0.085, 0.130)), (vec3(-0.03, -0.01, -0.300), vec3(0.03, 0.125, -0.235))], 0.10), 0x303235),
            1.0, vec![(fy(at(0.0, 632.0, 212.0)).x, fy(at(0.0, 632.0, 212.0)).y, 0.0016, 0xB5352B), (fy(at(0.0, 634.0, 232.0)).x, fy(at(0.0, 634.0, 232.0)).y, 0.0016, 0xB5352B), (fy(at(0.0, 612.0, 250.0)).x, fy(at(0.0, 612.0, 250.0)).y, 0.0016, 0xD8D6CE)]),
        0x42464B => { let mut lines = Vec::new();
            for (a, b) in [((757.0, 270.0), (782.0, 360.0)), ((782.0, 360.0), (829.0, 467.0)), ((814.0, 262.0), (839.0, 352.0)), ((839.0, 352.0), (886.0, 464.0))] { lines.extend(both(|k| (at(k * 0.0098, a.0, a.1), at(k * 0.0098, b.0, b.1), 0.0013))) }
            lines.extend(both(|k| (at(k * 0.0225, 150.0, 154.0), at(k * 0.0225, 405.0, 154.0), 0.0012))); lines.extend(both(|k| (at(k * 0.0225, 180.0, 183.0), at(k * 0.0225, 400.0, 183.0), 0.0011)));
            lines.extend(both(|k| (at(k * 0.0091, 514.0, 78.0), at(k * 0.0091, 540.0, 65.0), 0.0016))); lines.push((at(-0.0100, 925.0, 109.0), at(-0.0100, 1040.0, 109.0), 0.0011)); lines.push((at(-0.0100, 925.0, 120.0), at(-0.0100, 1040.0, 120.0), 0.0011));
            soot(scraped(rubbed(coat(l).hands(vec![(at(-0.0225, 978.0, 106.0), 0.016), (at(0.0, 637.0, 296.0), 0.012), (at(0.0, 733.0, 284.0), 0.009), (at(-0.021, 590.0, 205.0), 0.010)], 1.0), lines),
                vec![(at(0.0155, 712.0, 142.0), at(0.0160, 768.0, 142.0), 0.0020), (at(0.0150, 773.0, 118.0), at(0.0160, 773.0, 138.0), 0.0018), (at(0.0, 1124.0, 51.5), at(0.0, 1134.0, 51.5), 0.0030)], 0.5), 0.335, 0.392, 0.60) }
        0x7C7F82 => l.with(|s, o| { let (f, d) = photo(s.p); if d > 170.0 && f > 780.0 { o.col = hex(0x8B8D8C); o.rough = 0.70; o.metal = 0.0 } }),
        // rubber: only the dark ends of the bore and of the drain hole
        0x282A2C => l.with(|_, o| { o.col = hex(0x0C0D0E); o.rough = 0.90; o.ao *= 0.5 }),
        _ => l,
    }
}
