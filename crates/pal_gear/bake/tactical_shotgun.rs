//! Surfaces of the semi-automatic shotgun (x right, y up, forward), metres. Three blacks that differ: smooth anodised receiver, dull phosphated steel, polymer.
use super::finish::{black_polymer, blunt, of, parkerised, scraped, soot, worn};
use super::*;
/// Height of the middle of the stock tube at `f` (same line as in the model).
fn tube(f: f32) -> f32 { 0.0610 + 0.28 * f }
/// Takes the hue out of a finish and lifts it from `old` to the grey `new`; the layers' light and dark stay. The sky adds its own blue, dust and hands their brown.
fn neutral(l: Look<'static>, old: u32, new: u32) -> Look<'static> { l.with(move |_, o| { let k = vec3(0.30, 0.59, 0.11); o.col = hex(new) * (o.col.dot(k) / hex(old).dot(k)) }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f);
    match p.col {
        0x42464B => soot(scraped(worn(neutral(parkerised(0.020, 0.100), 0x42464B, 0x464646), vec![
                // charging handle, bolt release, front sight wings, corners of the end cap clamp, sling plate
                (at(0.0355, 0.0822, 0.1950), 0.006), (at(0.0215, 0.0625, 0.1970), 0.005), (at(0.0085, 0.1185, 0.6500), 0.007), (at(-0.0085, 0.1185, 0.6500), 0.007), (at(0.0, 0.0405, 0.6570), 0.007), (at(0.0, 0.0300, 0.4640), 0.007)], 0.50),
                // rims of the loading port, thumbed by every shell, and the lower rim of the ejection port
                vec![(at(0.0125, 0.0462, 0.1310), at(0.0125, 0.0462, 0.2100), 0.0032), (at(-0.0125, 0.0462, 0.1310), at(-0.0125, 0.0462, 0.2100), 0.0032), (at(0.0200, 0.0785, 0.1500), at(0.0200, 0.0785, 0.2180), 0.0022)], 0.40), 0.640, 0.7000, 0.60)
            .hands(vec![(at(0.0, 0.0470, 0.1500), 0.035)], 0.6)
            .with(|s, o| { let (x, y, f) = (s.p.x, s.p.y, -s.p.z);
                // the aluminium receiver is anodised: smoother than the steel around it, and with little metal, or its flat sides mirror the ground and go black in the engine
                if (0.004..0.2338).contains(&f) && (0.0440..0.1150).contains(&y) && x.abs() < 0.0215 { o.rough = (o.rough - 0.09).max(0.30); o.metal = 0.18; o.col *= lerp(1.45, 1.0, smoothstep(0.34, 0.46, o.col.y)) }
                // the stock slides on its tube: long thin strokes on top and below, none under the stock itself
                if (-0.210..-0.045).contains(&f) && vec2(x, y - tube(f)).length() < 0.0112 { let a = (y - tube(f)).atan2(x); let n = fb(vec3(a * 22.0, f * 5.0, 2.0), 3, 71); let side = (a.sin().abs() - 0.35).max(0.0); bare(o, 0.75 * side + (n - 0.5) * 0.95, 0.52, 0x686C70, 0.44, 1.0, n) }
                // red ring of the safety button, seen on the left while it is off
                if x < -0.0087 && x > -0.0104 && vec2(f - 0.0370, y - 0.0410).length() < 0.0052 { o.col = hex(0x9A2A24); o.metal = 0.0; o.rough = 0.45 }
                // spent hulls strike the rear corner of the port: a few brassy streaks
                if x > 0.0140 && (0.110..0.1500).contains(&f) && (0.076..0.108).contains(&y) { let n = fb(vec3(f * 60.0, y * 420.0, 5.0), 3, 72); let k = smoothstep(0.112, 0.150, f) * (-((y - 0.0925) / 0.0070).powi(2)).exp() * smoothstep(0.52, 0.80, n); over(o, 0.34 * k, 0x857550, 0.45, 0.8) } })
            .text("CAL 12 - 76", vec2(0.1180, 0.0660), 0.0036, -1.0, 0x74787C),
        // black polymer: grip, fore-end and stock; palms polish it, the ground scuffs heel, cap and the lower edge of the fore-end
        0x303235 => neutral(blunt(black_polymer(-0.060, 0.085).hands(vec![(at(0.0, -0.0200, -0.0050), 0.040), (at(0.0, 0.0400, 0.3300), 0.055), (at(0.0, 0.0700, -0.1650), 0.030)], 1.2), vec![(at(0.0, -0.0660, 0.0100), 0.010), (at(0.0, 0.0375, 0.4270), 0.012), (at(0.0170, 0.0575, 0.6740), 0.008), (at(-0.0170, 0.0575, 0.6740), 0.008), (at(0.0, -0.0650, -0.2850), 0.012)], 0x505356)
            // the moulded field of the grip is stippled
            .with(|s, o| { let (y, f) = (s.p.y, -s.p.z); if !(-0.050..0.018).contains(&y) || !(-0.050..0.030).contains(&f) { return }
                let l = (o.col.x + o.col.y + o.col.z) / 3.0; if l > 0.205 { o.col *= lerp(1.0, 0.205 / l, 0.85) } o.rough = o.rough.max(0.62); if s.gn.x.abs() < 0.8 { return }
                let n = fb(s.p * 900.0, 2, 73); let k = smoothstep(-0.050, -0.042, y) * smoothstep(0.018, 0.010, y); o.h += 0.00016 * (n - 0.5) * k; o.rough += 0.05 * k }), 0x303235, 0x383838)
            // the fore-end alone is a step darker, so that it parts from the receiver beside it
            .with(|s, o| if (0.2200..0.4500).contains(&-s.p.z) { o.col *= 0x32 as f32 / 0x38 as f32 }),
        _ => of(p, 0.0, 0.10).unwrap_or_else(|| other(p)),
    }
}
/// A thin layer: `k` of `col` with its own shine.
fn over(o: &mut Px, k: f32, col: u32, rough: f32, metal: f32) { o.col = o.col.lerp(hex(col), k); o.rough = lerp(o.rough, rough, k); o.metal = lerp(o.metal, metal, k) }
