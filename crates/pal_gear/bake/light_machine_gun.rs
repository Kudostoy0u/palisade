//! Surfaces of the belt-fed light machine gun (x right, y up, forward), metres.
use super::finish::{blunt, of, scraped, worn};
use super::*;
/// Powder residue round a place, breaking up in clouds; `full` = how solid it is in the middle.
fn smoked(l: Look<'static>, v: Vec<(Vec3, f32)>, k: f32, full: f32) -> Look<'static> { l.with(move |s, o| { let mut g = 0.0f32; for (c, r) in &v { g = g.max((-(s.p.distance(*c) / r).powi(2)).exp()) } let t = k * saturate(g * (full + 1.1 * fb(s.p * 45.0, 3, 6))); o.col = o.col.lerp(hex(0x111213), t); o.metal *= 1.0 - 0.7 * t; o.rough = lerp(o.rough, 0.82, t) }) }
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let Some(l) = of(p, -0.02, 0.16) else { return if p.col == 0x9A5E3C { Look::new(p.col, 0.40, 1.0).mottle(0.20, 0.008, 5).light(0.5).sheen(0.6).dirt(0x24140C, 0.6) } else { other(p) } };
    match p.col {
        // receiver: carried and set down on its lower edge, the cocking handle strokes its rail, the cover beats on the side below it
        0x42464B => { let strokes = [1.0f32, -1.0].iter().flat_map(|s| [(at(s * 0.0235, 0.0680, -0.0600), at(s * 0.0235, 0.0725, 0.0500), 0.0028), (at(s * 0.0235, 0.0735, 0.1500), at(s * 0.0235, 0.0740, 0.2200), 0.0024), (at(s * 0.0240, 0.1285, -0.0400), at(s * 0.0240, 0.1285, 0.0900), 0.0022)]).chain([(at(0.0260, 0.1185, -0.0400), at(0.0260, 0.1185, 0.1700), 0.0022), (at(0.0260, 0.1075, 0.0400), at(0.0260, 0.1075, 0.1700), 0.0020)]).collect();
            let spots = vec![(at(0.0370, 0.1110, 0.1882), 0.008), (at(0.0290, 0.1400, -0.0590), 0.006), (at(-0.0290, 0.1400, -0.0590), 0.006), (at(0.0150, 0.1815, 0.0040), 0.005), (at(-0.0150, 0.1815, 0.0040), 0.005), (at(0.0175, 0.0700, 0.6470), 0.007), (at(-0.0175, 0.0700, 0.6470), 0.007)];
            smoked(smoked(scraped(worn(l.with(|_, o| { o.col = o.col.lerp(hex(0x6C7176), 0.22); o.metal = o.metal.max(0.82) }), spots, 0.42), strokes, 0.44), vec![(at(0.0235, 0.0935, 0.1630), 0.026)], 0.85, 0.45),
                // gas block, foot of the front sight, muzzle: solid in the middle, gone after 3 to 4 cm
                vec![(at(0.0, 0.0900, 0.5050), 0.036), (at(0.0, 0.1300, 0.4950), 0.026), (at(0.0, 0.1226, 0.7000), 0.027)], 0.95, 0.90)
                // six slots in the flash hider, 21 mm long and 2.2 mm wide: dark grooves
                .with(|s, o| { let (x, y, f) = (s.p.x, s.p.y - 0.1226, -s.p.z); let r = x.hypot(y); if !(0.667..0.693).contains(&f) || !(0.0085..0.0110).contains(&r) { return }
                    let step = std::f32::consts::PI / 3.0; let a = x.atan2(y); let side = (a - (a / step).round() * step).abs() * r - 0.0011; let end = (f - 0.6800).abs() - 0.0105; let k = cov(side.max(end), s.px * 0.7);
                    o.col = o.col.lerp(hex(0x060607), k); o.rough = lerp(o.rough, 0.95, k); o.metal *= 1.0 - k; o.h -= 0.0009 * k; o.ao *= 1.0 - 0.6 * k }).text("L 1140", vec2(0.0160, 0.0850), 0.0050, 1.0, 0x8E9092) }
        0x54585C => smoked(l.with(|_, o| o.metal = o.metal.max(0.82)), vec![(at(0.0, 0.1350, 0.4190), 0.030)], 0.50, 0.45),
        // belt box: olive in large clouds, chipped at the lid and the catch, two dents, set down on its lower corners
        0x5A5F3C => { let dents = [(vec3(0.0320, -0.0300, -0.1330), 0.0100f32), (vec3(-0.0880, 0.0220, -0.1760), 0.0085)];
            l.rub(vec![(at(0.0320, 0.0520, 0.1660), 0.0065), (at(0.0320, 0.0520, 0.1450), 0.0060), (at(-0.0880, 0.0520, 0.1450), 0.0060), (at(0.0320, 0.0600, 0.2060), 0.0070), (at(-0.0880, 0.0600, 0.1070), 0.0070), (at(0.0310, -0.0550, 0.2030), 0.0100), (at(0.0310, -0.0550, 0.1090), 0.0080), (at(-0.0870, -0.0550, 0.2030), 0.0100)], 0x55544F, 0.58, 0.6, 0.55)
            .with(|s, o| { let big = fb(s.p * 9.0, 3, 61); let small = fb(s.p * 26.0, 4, 62); o.col = tint(o.col, 0.20 * (big - 0.5)); o.col = o.col.lerp(hex(0x6B6A4A), 0.28 * smoothstep(0.52, 0.85, small)); o.rough += 0.10 * (small - 0.5) })
            .with(move |s, o| for (c, r) in dents { let d = s.p.distance(c) / r; if d < 1.6 { o.h -= 0.0022 * (-(d * d) * 1.8).exp(); o.col = tint(o.col, 0.30 * ((c.y - s.p.y) / r).clamp(-1.0, 1.0) * (-(d * d) * 1.2).exp()); let rim = (-((d - 0.95) / 0.16).powi(2)).exp() * smoothstep(0.45, 0.70, fb(s.p * 150.0, 3, 63)); o.col = o.col.lerp(hex(0x6A6E71), 0.55 * rim); o.metal = lerp(o.metal, 0.6, 0.5 * rim) } }) }
        // mark on the belt box as if sprayed through a stencil: thin towards its ends, the green comes through; thinner, never gone
        0x282A2C => l.with(|s, o| { let f = -s.p.z;
            // links of the belt are steel, everything else in this paint but the mark is a gap that lies in the dark
            if s.p.x < -0.0040 && (0.1330..0.1630).contains(&f) && (0.0600..0.1415).contains(&s.p.y) { o.col = hex(0x3E4246) * (0.80 + 0.40 * fb(s.p * 70.0, 3, 91)); o.metal = 0.82; o.rough = 0.50; return }
            o.col = hex(0x17181A); o.rough = 0.85; if s.gn.x.abs() < 0.7 || !(0.1100..0.2020).contains(&f) || !(-0.0480..0.0420).contains(&s.p.y) || (s.p.x + 0.0280).abs() < 0.0570 { return } let n = fb(s.p * 85.0, 4, 71); let big = fb(s.p * 24.0, 2, 72); let gone = smoothstep(0.56, 0.72, 0.60 * n + 0.40 * big); o.col = hex(0x24262A).lerp(hex(0x585C3C), 0.12 + 0.70 * gone); o.rough = 0.66 }),
        // polymer: hands at grip, fore-end and carrying handle, corners of the stock blunted
        0x303235 => blunt(l.hands(vec![(at(0.0, 0.0, 0.0), 0.036), (at(0.0, 0.0420, 0.2900), 0.050), (at(0.0, 0.2300, 0.2700), 0.034), (at(0.0, 0.1100, -0.1900), 0.030)], 1.0), vec![(at(0.0200, -0.0040, -0.3240), 0.009), (at(-0.0200, -0.0040, -0.3240), 0.009), (at(0.0, 0.0360, 0.3620), 0.010)], 0x4E5154),
        // cases have lain in the box: a shade darker than new brass
        0xB08A4A => l.with(|s, o| { o.col = tint(o.col, -0.16 - 0.14 * smoothstep(0.45, 0.80, fb(s.p * 60.0, 3, 81))) }),
        _ => l,
    }
}
