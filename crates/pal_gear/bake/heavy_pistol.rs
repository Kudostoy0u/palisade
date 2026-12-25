//! Surfaces of the oversized magnum pistol (x right, y up, forward), metres.
use super::finish::{black_polymer, blued, of, soot};
use super::*;
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let Some(l) = of(p, -0.05, 0.05) else { return other(p) };
    match p.col {
        // blued slide, barrel and frame with a little less metal and a broad shine, or they go black with a white streak in the engine. A holster and the hand touch only the edges of the muzzle block, the cocking ribs and the safety levers
        0x42464B => soot(blued(-0.060, 0.074).with(|_, o| { o.col = o.col.lerp(hex(0x4A4E53), 0.80); o.metal = 0.77; o.rough += 0.16 }), 0.182, 0.206, 0.50)
            .hands(vec![(at(0.0, 0.0310, -0.0600), 0.020), (at(0.0, 0.0100, 0.0300), 0.016)], 0.8)
            .with(|s, o| { let (y, f, x) = (s.p.y, -s.p.z, s.p.x.abs()); if s.edge < 0.05 { return }
                let ribs = if (-0.040..0.050).contains(&f) && (0.0425..0.0625).contains(&y) && x > 0.0165 { 0.48 } else { 0.0 }; let lever = if (-0.006..0.009).contains(&f) && (0.052..0.069).contains(&y) && x > 0.0190 { 1.0 } else { 0.0 };
                let mouth = smoothstep(0.1950, 0.2025, f) * smoothstep(0.10, 0.45, s.edge); if mouth > 0.0 { let t = mouth * (0.42 + 0.16 * fb(s.p * 60.0, 2, 24)); o.col = o.col.lerp(hex(0x70757A), t); o.rough = lerp(o.rough, 0.42, t); o.metal = lerp(o.metal, 1.0, t); return }
                let sight = if y > 0.0765 { 0.80 } else { 0.0 }; let k = f32::max(ribs, lever).max(sight); if k <= 0.0 { return }
                let n = fb(s.p * 150.0, 4, 23); let big = fb(s.p * 38.0, 2, 24); bare(o, k * s.edge * (0.45 + 0.95 * big) + (n - 0.5) * 0.30, 0.50, 0x70757A, 0.42, 1.0, n) })
            .text("H 4417", vec2(0.0900, 0.0458), 0.0036, 1.0, 0x6E7276),
        // grip shells: straight rows of diamonds as height, only whole ones; the palm wears their points lower and smoother
        0x303235 => { let (rim, u, w, pin) = guns::heavy_pistol::field(); let det = u.perp_dot(w);
            let inside = move |q: Vec2| (0..rim.len()).filter(|&i| { let (a, b) = (rim[i], rim[(i + 1) % rim.len()]); (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) }).count() % 2 == 1;
            black_polymer(-0.080, -0.050).hands(vec![(at(0.0, 0.0260, -0.0120), 0.014)], 0.6).with(move |s, o| { o.h *= 0.35; o.col = o.col.lerp(hex(0x4E5154), 0.48); if s.gn.x.abs() < 0.95 { return }
                let q = fy(s.p) - pin; let (a, b) = (q.perp_dot(w) / det, u.perp_dot(q) / det); let (m, n) = ((a + b) * 0.5, (a - b) * 0.5); let (m0, n0) = (m.round(), n.round()); let c = u * (m0 + n0) + w * (m0 - n0);
                if c.length() < 0.0066 || ![u, w, -u, -w].iter().all(|k| inside(pin + c + *k * 0.9)) { return }
                let d = (m - m0).abs().max((n - n0).abs()) * 2.0; let palm = (-(fy(s.p).distance(vec2(-0.0200, -0.0060)) / 0.020).powi(2)).exp(); let top = lerp(0.12, 0.42, palm);
                let h = saturate((0.90 - d) / (0.90 - top)); o.h += lerp(0.00042, 0.00028, palm) * h; o.col = tint(o.col, 0.10 * h - 0.22 * smoothstep(0.80, 0.98, d)); o.rough -= 0.10 * palm * h; o.ao *= 1.0 - 0.25 * smoothstep(0.70, 1.0, d) }) }
        // only gaps, the bore and the slot of the safety screw
        0x282A2C => l.with(|_, o| { o.col = hex(0x17181A); o.rough = 0.85 }),
        _ => l,
    }
}
