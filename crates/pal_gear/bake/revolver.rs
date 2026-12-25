//! Surfaces of the magnum revolver (x right, y up, forward), metres. Fine patterns are painted as height: stop notches, side plate seam, serrated rib.
use super::finish::{of, soot};
use super::*;
/// Axis and radius of the cylinder, its rear and front face, as in guns/revolver.rs.
const CY: f32 = 0.0411; const CR: f32 = 0.0192; const C0: f32 = 0.0602; const C1: f32 = 0.0976;
/// Finish 1, blued, without its long parallel scratches: this gun has a few short fine ones in all directions.
fn blued(y0: f32, y1: f32) -> Look<'static> {
    Look::new(0x42464B, 0.36, 0.60).mottle(0.16, 0.040, 5).with(|s, o| { let n = fb(s.p * 220.0, 3, 9) - 0.5; o.rough += 0.08 * n; o.col = tint(o.col, 0.05 * n) }).with(|s, o| { let q = if s.gn.x.abs() > 0.5 { fy(s.p) } else { vec2(-s.p.z, s.p.x) }; let c = q / 0.026; let id = c.floor(); let r = |n: u32| hash2(id.x as i32, id.y as i32, 61 + n); if r(0) > 0.22 { return }
            let d = Vec2::from_angle(r(1) * std::f32::consts::PI); let v = (c - id - 0.5 - vec2(r(2) - 0.5, r(3) - 0.5) * 0.3) * 0.026; let half = 0.0025 + 0.0040 * r(4); let u = v.dot(d) / half; if u.abs() >= 1.0 { return }
            let w = 0.00009f32.max(s.px * 0.55); let t = 0.30 * (-((v.perp_dot(d) + 0.0004 * u * u) / w).powi(2)).exp() * (1.0 - u * u); o.col = o.col.lerp(hex(0x7E8285), t); o.rough = lerp(o.rough, 0.5, t); o.h -= 0.00004 * t })
        .fall(0x31353B, y0, y1, 0.45).light(0.55).sheen(0.55).dirt(0x17150F, 0.5)
}
pub fn look(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); // a small chamfered part may carry the colour of its chamfers: every steel here is the same blued steel
    let col = if p.mat == Mat::GunMetal { 0x42464B } else { p.col }; let Some(l) = of(&PaintPart { mat: p.mat, col, mesh: Default::default() }, -0.05, 0.05) else { return other(p) };
    match col {
        // blued frame, barrel and cylinder with a little less metal and a broad shine, or they go black with a white streak in the engine; handled at the hammer, the latch, the cylinder and the guard
        0x42464B => soot(blued(-0.030, 0.070).with(|_, o| { o.col = o.col.lerp(hex(0x484D54), 0.80); o.metal = 0.77; o.rough += 0.16 }), 0.236, 0.256, 0.45)
            .hands(vec![(at(0.0, 0.0620, 0.0220), 0.012), (at(0.0, -0.0200, 0.0690), 0.014), (at(-0.0190, CY, 0.0800), 0.016)], 0.7)
            .with(move |s, o| { let (x, y, f) = (s.p.x, s.p.y, -s.p.z); let round = vec2(x, y - CY); let r = round.length();
                // cylinder: notches for the stop behind the flutes, the thin line the stop has dragged round it, powder on the front face
                if (C0..C1).contains(&f) && (r - CR).abs() < 0.0004 && s.gn.truncate().dot(round / r) > 0.8 {
                    let a = (y - CY).atan2(-x) / std::f32::consts::FRAC_PI_3; let e = (a - a.round()) * std::f32::consts::FRAC_PI_3 * CR; let q = vec2(e.abs() - 0.0015, (f - 0.0660).abs() - 0.0021) + 0.0005; let d = q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - 0.0005;
                    let k = cov(d, s.px * 0.8); let n = fb(s.p * 170.0, 3, 25); let line = (-((f - 0.0660) / 0.0007).powi(2)).exp() * (1.0 - k) * (0.6 + 0.4 * n); o.col = o.col.lerp(hex(0x70757A), 0.22 * line); o.h -= 0.00055 * k; o.ao *= 1.0 - 0.45 * k; o.col = tint(o.col, -0.35 * k) }
                let near = smoothstep(C1 - 0.0040, C1, f) * smoothstep(0.1070, 0.0985, f); if near > 0.0 { let t = near * if x.abs() > 0.0079 && r > CR { 0.12 } else { 0.40 } * (0.5 + fb(s.p * 60.0, 3, 26)); o.col = o.col.lerp(hex(0x1B1B1C), saturate(t)); o.rough = lerp(o.rough, 0.75, saturate(t)) }
                // the front edge of the cylinder is bare where the holster rubs it
                if r > 0.0165 { let k = 1.0 - smoothstep(0.0005, 0.0010, vec2(r - CR, f - C1).length()); let t = 0.85 * k * smoothstep(0.30, 0.50, fb(s.p * 60.0, 3, 27)); o.col = o.col.lerp(hex(0x8C8F92), t); o.rough = lerp(o.rough, 0.40, t); o.metal = lerp(o.metal, 0.80, t) }
                // top of the rib and of the frame: fine grooves along the gun against glare
                if s.gn.y > 0.9 && y > 0.0680 && y < 0.0705 && x.abs() < 0.0029 && f < 0.2440 { let w = (x / 0.00097 - 0.5).rem_euclid(1.0); let k = 1.0 - (2.0 * w - 1.0).abs(); o.h -= 0.00022 * k; o.rough = lerp(o.rough, 0.62, 0.7); o.ao *= 1.0 - 0.25 * k }
                // fine seam between the frame and the crane, left side
                if s.gn.x < -0.9 && x < -0.0070 && x > -0.0084 && (0.0970..0.1172).contains(&f) && (0.0205..0.0495).contains(&y) { let d = (y - 0.0218).abs().min((y - 0.0482).abs()); let k = cov(d - 0.00016, s.px * 0.7); o.ao *= 1.0 - 0.7 * k; o.col = tint(o.col, -0.6 * k) }
                // side plate on the left: a hairline seam
                if s.gn.x < -0.9 && x > -0.0084 { let q = (vec2(f, y) - vec2(0.0404, 0.0312)).abs() - vec2(0.0117, 0.0126) + 0.0060; let d = (q.max(Vec2::ZERO).length() + q.x.max(q.y).min(0.0) - 0.0060).abs(); let k = cov(d - 0.00014, s.px * 0.7); o.h -= 0.00018 * k; o.ao *= 1.0 - 0.5 * k; o.col = tint(o.col, -0.45 * k) }
                // the wall of the bore falls into black behind the muzzle
                if vec2(x, y - 0.0543).length() < 0.0057 && f > 0.2300 { let k = smoothstep(0.2508, 0.2480, f); o.col = o.col.lerp(hex(0x08090A), k); o.rough = lerp(o.rough, 1.0, k); o.metal *= 1.0 - k; o.ao *= 1.0 - 0.97 * k; if k > 0.0 { return } }
                // bare spots only where fingers and the holster rub: spur, tip of the front sight, latch, rim of the muzzle
                if s.edge < 0.05 { return }
                let spur = if y > 0.0600 && f < 0.0290 { 0.95 } else { 0.0 }; let sight = if f > 0.2150 && y > 0.0715 { 0.70 } else { 0.0 }; let latch = if x < -0.0115 && (0.039..0.053).contains(&f) && (0.0440..0.0475).contains(&y) { 0.55 } else { 0.0 }; let mouth = if f > 0.2495 { 0.85 } else { 0.0 };
                let k = f32::max(spur, sight).max(latch).max(mouth); if k <= 0.0 { return }
                let n = fb(s.p * 150.0, 4, 23); let big = fb(s.p * 38.0, 2, 24); bare(o, k * s.edge * (0.45 + 0.95 * big) + (n - 0.5) * 0.30, 0.50, 0x70757A, 0.42, 1.0, n) })
            .text("R 2083", vec2(0.1012, 0.0330), 0.0024, 1.0, 0x6E7276),
        // oiled walnut (values of finish 7) with the figure running along the grip; darker and smoother where the palm lies
        0x70452B => Look::new(0x70452B, 0.45, 0.0).with(|s, o| { let (q, d) = (fy(s.p), vec2(0.304, 0.953)); let (u, v) = (q.perp_dot(d) + 0.55 * s.p.x.abs(), q.dot(d)); let warp = fb(vec3(u * 30.0, v * 6.0, 0.5), 3, 6) * 2.4;
                let r = (u * 170.0 + warp).rem_euclid(1.0); let line = smoothstep(0.50, 0.95, r) * smoothstep(1.0, 0.95, r); let pore = (fb(vec3(u * 1300.0, v * 45.0, 0.5), 1, 7) - 0.62).max(0.0); let t = saturate(line * 0.60 + pore * 1.0) * 0.85;
                o.col = o.col.lerp(hex(0x3A2014), t); o.h -= line * 0.00010 + pore * 0.00015; o.rough += t * 0.16; o.col = tint(o.col, (fb(vec3(u * 14.0, v * 3.0, 0.5), 2, 13) - 0.5) * 0.35) })
            .fall(0x4A2B1A, -0.060, 0.030, 0.45).light(0.65).dirt(0x1E120B, 0.8).hands(vec![(at(0.0, 0.0120, 0.0060), 0.020), (at(0.0, -0.0250, -0.0150), 0.022)], 0.55),
        // only the bore and the mouths of the chambers
        0x282A2C => Look::new(0x08090A, 1.0, 0.0).with(|_, o| o.ao = 0.03), // far deeper than it is modelled: no light from the sky
        _ => l,
    }
}
