//! Surfaces of the drum-fed combat shotgun (x right, y up, forward), metres.
use super::finish::{blunt, of, scraped, soot, worn};
use super::*;
/// Inner distance to the edge of the four recessed panels, metres, negative outside: the front one, and the one on the side of the grip.
fn panel(f: f32, y: f32) -> f32 {
    let t = (f - 0.243) / 0.181; let front = (f - 0.243).min(0.424 - f).min(y - lerp(0.0880, 0.0980, t)).min(lerp(0.1340, 0.1320, t) - y);
    const PALM: [(f32, f32, f32); 4] = [(-0.004, 0.0030, 0.0300), (-0.026, -0.0118, 0.0180), (-0.050, -0.0165, 0.0065), (-0.064, -0.0190, 0.0060)];
    let mut palm = -1.0f32; for w in PALM.windows(2) { if y <= w[0].0 && y >= w[1].0 { let t = (w[0].0 - y) / (w[0].0 - w[1].0); palm = (f - lerp(w[0].1, w[1].1, t)).min(lerp(w[0].2, w[1].2, t) - f).min(-0.004 - y).min(y + 0.064) } } front.max(palm)
}
/// Fine diamond checkering, 2 mm: two crossing sets of grooves, worn smooth where the hand lies.
fn checkered(l: Look<'static>) -> Look<'static> { l.with(|s, o| { if s.gn.x.abs() < 0.7 { return } let (f, y) = (-s.p.z, s.p.y); let k = smoothstep(0.0018, 0.0026, panel(f, y)) * saturate((0.0020 / s.px - 1.8) / 1.6); if k <= 0.0 { return }
    let gr = |v: f32| { let q = (v / 0.0020).rem_euclid(1.0) - 0.5; smoothstep(0.30, 0.50, q.abs()) }; let (c, d) = (f * 0.87 + y * 0.5, f * 0.87 - y * 0.5); let g = gr(c).max(gr(d)); let smooth = 0.35 * smoothstep(0.45, 0.75, fb(s.p * 26.0, 3, 61)); let t = k * (1.0 - smooth);
    o.h -= 0.00028 * g * t; o.col = tint(o.col, (0.10 - 0.55 * g) * t); o.rough = lerp(o.rough, 0.80, 0.6 * t) }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let Some(l) = of(p, -0.05, 0.15) else { return other(p) };
    match p.col {
        0x42464B => soot(scraped(worn(l, vec![(at(0.0, 0.180, 0.243), 0.008), (at(0.0, 0.206, 0.476), 0.009), (at(0.0, 0.224, 0.008), 0.010), (at(0.0, 0.022, 0.0575), 0.007), (at(0.0, -0.107, 0.052), 0.010), (at(0.0, 0.0055, 0.105), 0.008), (at(-0.030, 0.067, 0.0475), 0.008)], 0.50),
            vec![(at(0.0, 0.180, 0.238), at(0.0, 0.158, 0.222), 0.0040)], 0.5), 0.600, 0.680, 0.55),
        // the plain shell lives from its use: checkering, palm polish, the well rubbed by the drum, scuffs along the belly; the drum case is duller
        0x303235 => blunt(scraped(checkered(l.hands(vec![(at(0.0, -0.030, 0.0), 0.042), (at(0.0, 0.040, -0.010), 0.030), (at(0.0, 0.074, 0.320), 0.070)], 1.3)), vec![(at(0.0250, 0.0935, 0.105), at(0.0250, 0.0935, 0.170), 0.0030)], 0.35),
            vec![(at(0.0, 0.060, 0.193), 0.014), (at(0.0, 0.060, 0.116), 0.010), (at(0.0, 0.074, 0.440), 0.020), (at(0.0, 0.012, -0.245), 0.014), (at(0.0, -0.116, 0.150), 0.018), (at(0.088, -0.029, 0.160), 0.014), (at(-0.088, -0.029, 0.160), 0.014)], 0x505356)
            .with(|s, o| { let f = -s.p.z; if s.p.y > 0.056 || f < 0.112 { return } o.rough = o.rough.max(0.75); o.col = tint(o.col, 0.05) }),
        0x54585C => scraped(l, vec![(at(-0.030, -0.112, 0.124), at(0.030, -0.112, 0.124), 0.0040), (at(0.0875, -0.045, 0.124), at(0.0875, -0.012, 0.124), 0.0032), (at(-0.0875, -0.045, 0.124), at(-0.0875, -0.012, 0.124), 0.0032)], 0.55),
        _ => l,
    }
}
