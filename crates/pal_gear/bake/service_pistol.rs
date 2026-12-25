//! Surfaces of the service pistol (x right, y up, forward), metres. Slide blued and a little glossy, frame matt, barrel grey, panels black polymer.
use super::finish::{black_polymer, blued, blunt, of, parkerised, soot, worn};
use super::*;
/// Takes the hue out of a finish and lifts it from `old` to the grey `new`; the layers' light and dark stay. The sky adds its own blue, dust and hands their brown.
fn neutral(l: Look<'static>, old: u32, new: u32) -> Look<'static> { l.with(move |_, o| { let k = vec3(0.30, 0.59, 0.11); o.col = hex(new) * (o.col.dot(k) / hex(old).dot(k)) }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let Some(l) = of(p, -0.05, 0.05) else { return other(p) };
    match (p.col, p.mat) {
        // slide and controls: bright steel at the muzzle ring, the ribs and the thumb pieces, where holster and hand rub
        (0x42464B, Mat::GunMetal) => soot(neutral(blued(-0.060, 0.070), 0x42464B, 0x474747)
            // little metal on the slide's large faces, or they mirror the dark ground and go black in the engine; hammer, levers and sights keep theirs
            .with(|s, o| { let (x, y, f) = (s.p.x.abs(), s.p.y, -s.p.z); let face = x < 0.0156 && (0.0390..0.0660).contains(&y) && f > -0.0200; o.metal = if face { 0.18 } else { 0.62 }; if face { o.col *= 1.30 } }), 0.140, 0.156, 0.15)
            .with(|s, o| { let (x, y, f) = (s.p.x.abs(), s.p.y, -s.p.z);
                // three white dots for the aiming eye
                if s.gn.z > 0.6 { let r = if f > 0.140 { vec2(x, y - 0.0672).length() } else if y > 0.0655 && f > -0.020 { vec2(x - 0.0060, y - 0.0672).length() } else { 1.0 }; if r < 0.0011 { o.col = hex(0xD8D6CC); o.metal = 0.0; o.rough = 0.55; return } }
                if s.edge < 0.05 { return }
                let ribs = if (-0.006..0.042).contains(&f) && (0.0415..0.0535).contains(&y) && x > 0.0140 { 0.30 } else { 0.0 }; let lever = if (-0.010..0.0).contains(&f) && (0.048..0.055).contains(&y) && x > 0.0170 { 0.95 } else { 0.0 };
                let mouth = 0.75 * smoothstep(0.1480, 0.1540, f); let catch = if y < 0.0400 && x > 0.0150 { 0.70 } else { 0.0 }; let sight = if y > 0.0660 { 0.70 } else { 0.0 }; let k = [ribs, lever, mouth, catch, sight].into_iter().fold(0.15, f32::max);
                let n = fb(s.p * 150.0, 4, 23); let big = fb(s.p * 38.0, 2, 24); bare(o, k * s.edge * (0.45 + 0.95 * big) + (n - 0.5) * 0.30, 0.50, 0x747474, 0.42, 1.0, n) }),
        // frame: smooth where the hand lies, grooves in the front and the back strap
        (0x42464B, _) => neutral(worn(parkerised(-0.060, 0.040).with(|_, o| { o.h *= 0.35; o.col = o.col.lerp(hex(0x404347), 0.35); o.metal = 0.18 }), vec![(at(0.0, 0.0290, -0.0550), 0.003), (at(0.0, -0.0010, 0.0700), 0.007), (at(0.0110, 0.0290, 0.1370), 0.005), (at(-0.0110, 0.0290, 0.1370), 0.005), (at(0.0, -0.0610, 0.0030), 0.005)], 0.30)
            .hands(vec![(at(0.0, 0.0150, -0.0340), 0.016), (at(0.0, -0.0250, 0.0060), 0.022)], 0.9)
            .with(|s, o| { let (x, y, f) = (s.p.x, s.p.y, -s.p.z); if (-0.052..-0.012).contains(&y) && x.abs() < 0.0096 && s.gn.z.abs() > 0.7 && (f > -0.002 || f < -0.034) { let u = (x / 0.0016).fract().abs(); let d = (u - 0.5).abs() * 2.0; let e = smoothstep(-0.052, -0.050, y) * smoothstep(-0.012, -0.014, y); let cut = smoothstep(0.45, 0.15, d) * e; o.h -= 0.00035 * cut; o.ao *= 1.0 - 0.35 * cut } })
            // no black line where the tang grows out of the grip, and the top of the dust cover is bare when the slide is back
            .with(|s, o| { let (y, f) = (s.p.y, -s.p.z); let seam = (-0.046..-0.024).contains(&f) && (0.002..0.0385).contains(&y); if seam || (f > 0.0880 && y > 0.0390) { let k = smoothstep(0.80, 0.35, s.ao); o.col = o.col.lerp(hex(0x3C3F43), k); o.ao = o.ao.max(0.80) } }), 0x42464B, 0x464646),
        // panels: rows of diamonds as height, only whole ones, a smooth border; no badge
        (0x303235, _) => { let (rim, u, w, pins) = guns::service_pistol::field(); let det = u.perp_dot(w);
            let inside = move |q: Vec2| (0..rim.len()).filter(|&i| { let (a, b) = (rim[i], rim[(i + 1) % rim.len()]); (a.y > q.y) != (b.y > q.y) && q.x < a.x + (q.y - a.y) / (b.y - a.y) * (b.x - a.x) }).count() % 2 == 1;
            neutral(blunt(black_polymer(-0.066, 0.040), vec![(at(0.0, -0.0670, 0.0040), 0.006), (at(0.0, -0.0660, -0.0390), 0.006)], 0x505356).with(move |s, o| { o.col = o.col.lerp(hex(0x2C2E31), 0.60); if s.gn.x.abs() < 0.95 || s.p.y < -0.0600 { return }
                let q = fy(s.p) - pins[0]; let (a, b) = (q.perp_dot(w) / det, u.perp_dot(q) / det); let (m, n) = ((a + b) * 0.5, (a - b) * 0.5); let (m0, n0) = (m.round(), n.round()); let c = u * (m0 + n0) + w * (m0 - n0);
                if pins.iter().any(|k| (pins[0] + c).distance(*k) < 0.0060) || ![u, w, -u, -w].iter().all(|k| inside(pins[0] + c + *k * 0.9)) { return }
                let d = (m - m0).abs().max((n - n0).abs()) * 2.0; let palm = (-(fy(s.p).distance(vec2(-0.0220, -0.0160)) / 0.020).powi(2)).exp(); let top = lerp(0.12, 0.40, palm);
                let h = saturate((0.90 - d) / (0.90 - top)); o.h += lerp(0.00036, 0.00025, palm) * h; o.col = tint(o.col, 0.10 * h - 0.22 * smoothstep(0.80, 0.98, d)); o.rough -= 0.10 * palm * h; o.ao *= 1.0 - 0.25 * smoothstep(0.70, 1.0, d) }), 0x303235, 0x383838) }
        (0x9A2A24, _) => l.with(|_, o| { o.col = hex(0x84211C); o.rough = 0.55 }),
        // the barrel is sooty at the mouth
        (0x54585C, _) => soot(l, 0.156, 0.1635, 0.55).with(|s, o| if s.p.z < -0.1300 && vec2(s.p.x, s.p.y - 0.0568).length() > 0.0066 { o.ao = o.ao.max(0.80) }), // no black band where the slide's ring lies at rest
        (0x282A2C, _) => l.with(|_, o| { o.col = hex(0x17181A); o.rough = 0.85 }),
        _ => l,
    }
}
