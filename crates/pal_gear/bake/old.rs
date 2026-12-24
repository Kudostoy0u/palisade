//! Paints of the guns that wait for their successor (parts.rs, `OLD`). Goes when the last one is replaced.
use super::super::*;
pub fn cork(y0: f32, y1: f32) -> Look<'static> { lit(Look::new(0x9E7048, 0.85, 0.0).granules(), 0x6B4426, y0, y1, 0.55) }
pub fn ar(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let l = |f0: f32, y0: f32, f1: f32, y1: f32| (vec2(f0, y0), vec2(f1, y1));
    if is(p, IVORY) {
        // seams every 6-8 cm, raked like the magazine; the top one is the lid of the receiver
        ivory(0.030, 0.128).seams(vec![l(0.093, 0.050, 0.100, 0.121), l(0.100, 0.121, 0.214, 0.112), l(0.010, 0.066, 0.014, 0.0800), l(0.014, 0.0800, 0.0955, 0.0800), l(-0.044, 0.060, -0.036, 0.135), l(-0.110, 0.055, -0.110, 0.115), l(-0.166, 0.030, -0.160, 0.112), l(-0.268, 0.000, -0.268, 0.130), l(-0.160, 0.105, -0.268, 0.1125)], 0.0011)
            .studs(vec![(0.1045, 0.0600, 0.0029), (0.2060, 0.0720, 0.0029), (0.2040, 0.1020, 0.0029), (-0.0300, 0.1040, 0.0029), (-0.1520, 0.0610, 0.0032), (-0.1520, 0.0990, 0.0032)])
            .text("0417", vec2(-0.027, 0.0810), 0.0086, 1.0, 0x3B4668).text("LOT 9", vec2(0.168, 0.1000), 0.0076, -1.0, 0x3B4668)
            .hands(vec![(at(0.02, 0.075, 0.02), 0.05), (at(-0.02, 0.075, 0.02), 0.05), (at(0.0, 0.11, -0.19), 0.06)], 0.8)
            // reasons for wear: cases strike behind the port, the thumb passes the dials, the butt gets set down, the sling saws at the wrist
            .rub(vec![(at(0.024, 0.108, 0.004), 0.017), (at(-0.026, 0.074, -0.022), 0.015), (at(0.02, 0.012, -0.262), 0.024), (at(-0.02, 0.012, -0.262), 0.024), (at(0.0, 0.125, -0.274), 0.022), (at(0.024, 0.060, 0.206), 0.018), (at(-0.024, 0.060, 0.206), 0.018), (at(0.0, 0.128, 0.190), 0.02)], 0x565D64, 0.42, 0.7, 0.72)
            .chip(0x565D64, 0.42, 0.7, 0.29, 12).dirt(0x3A2D22, 0.9)
    } else if is(p, IVORY_DK) { ivory(0.050, 0.110).with(|_, o| o.col *= vec3(0.86, 0.82, 0.74)).chip(0x565D64, 0.42, 0.7, 0.32, 13).dirt(0x3A2D22, 0.95) }
    else if is(p, INK) || is(p, INK_LT) || is(p, INK_DK) { ink(0.030, 0.105).seams(vec![l(0.086, 0.0405, 0.170, 0.0455), l(0.012, 0.044, 0.017, 0.075), l(0.012, 0.0575, -0.100, 0.0600)], 0.0010).hands(vec![(at(0.0, 0.045, 0.285), 0.07)], 0.9).rub(vec![(at(0.0, 0.050, 0.392), 0.022), (at(0.0, 0.176, 0.262), 0.014)], 0x5E6A86, 0.5, 0.0, 0.6).chip(0x4F5E84, 0.5, 0.0, 0.42, 5).dirt(0x57493A, 0.55) }
    else if is(p, BLUED) {
        blued(-0.14, 0.095).with(|s, o| { // heat colours at the muzzle, soot at its mouth
                let f = -s.p.z; let n = (fbm3(s.p * 40.0, 2, 3) - 0.5) * 0.012; let g = |c: f32, w: f32| (-((f + n - c) / w).powi(2)).exp(); if s.p.y > 0.06 { o.col = o.col.lerp(hex(0x8A6334), 0.55 * g(0.484, 0.008)).lerp(hex(0x5B3A66), 0.55 * g(0.495, 0.007)).lerp(hex(0x2E5B8C), 0.6 * g(0.506, 0.008)); let soot = smoothstep(0.508, 0.522, f); o.col = o.col.lerp(hex(0x17171A), 0.75 * soot); o.metal *= 1.0 - 0.7 * soot; o.rough = lerp(o.rough, 0.8, soot) } })
            .rub(vec![(at(0.0145, -0.118, 0.095), 0.026), (at(-0.0145, -0.118, 0.095), 0.026), (at(0.0145, -0.006, 0.166), 0.018), (at(-0.0145, -0.006, 0.166), 0.018), (at(0.0145, -0.010, 0.118), 0.016), (at(-0.0145, -0.010, 0.118), 0.016)], 0xA9B1B6, 0.30, 1.0, 0.62).chip(0xB4BCC1, 0.28, 1.0, 0.31, 8).dirt(0x1C1815, 0.7)
    } else if is(p, CORK) { cork(-0.07, 0.10).with(|s, o| { let q = fy(s.p); if q.x > -0.15 { return } let u = (q.x - q.y * 0.30) / 0.0085; let d = ((u - u.floor()) - 0.5).abs() * 0.0085; let g = (-(d / 0.0011).powi(2)).exp(); o.h -= 0.0009 * g; o.col = tint(o.col, -0.8 * g); o.ao *= 1.0 - 0.5 * g }).hands(vec![(at(0.018, 0.012, 0.0), 0.030), (at(-0.018, 0.012, 0.0), 0.030), (at(0.0, 0.0, 0.02), 0.03)], 1.1).chip(0xD0A878, 0.8, 0.0, 0.42, 4).dirt(0x2B1B10, 0.8) }
    else if is(p, RUBBER) || is(p, COAL) { rubber(-0.08, 0.11) }
    else { other(p) }
}
pub fn walnut(y0: f32, y1: f32) -> Look<'static> { lit(Look::new(0x7A4A2C, 0.58, 0.0).timber(0x3A2014, 0.85, 6), 0x3E2317, y0, y1, 0.45) }
pub fn slide(y0: f32, y1: f32) -> Look<'static> { lit(Look::new(0x89929A, 0.34, 0.95).mottle(0.3, 0.04, 5).brushed(1.0, 9).sheen(0.7), 0x434A53, y0, y1, 0.6) }
pub fn pistol(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let l = |f0: f32, y0: f32, f1: f32, y1: f32| (vec2(f0, y0), vec2(f1, y1));
    if is(p, STEEL) { slide(0.040, 0.068).seams(vec![l(0.066, 0.0468, 0.070, 0.0700)], 0.0005).studs(vec![(0.0965, 0.0525, 0.0022)]).text("0238", vec2(0.0905, 0.0510), 0.0044, -1.0, 0x23262B)
            .hands(vec![(at(0.018, 0.056, -0.028), 0.016), (at(-0.018, 0.056, -0.028), 0.016)], 0.9).rub(vec![(at(0.0, 0.046, 0.172), 0.012)], 0xCDD3D5, 0.24, 1.0, 0.5).chip(0xC2C9CD, 0.24, 1.0, 0.46, 8).dirt(0x1F1A17, 0.95) }
    else if is(p, IVORY) { ivory(-0.075, 0.046).seams(vec![l(0.038, 0.024, 0.041, 0.047), l(0.0835, 0.034, 0.0835, 0.047)], 0.0009).studs(vec![(0.0300, 0.0315, 0.0024), (0.0900, 0.0395, 0.0022)])
            .hands(vec![(at(0.0, 0.034, 0.02), 0.03)], 0.7).rub(vec![(at(0.0, -0.075, 0.005), 0.018), (at(0.019, 0.044, 0.100), 0.010), (at(-0.019, 0.044, 0.100), 0.010), (at(0.0, 0.028, -0.050), 0.012)], 0x565D64, 0.42, 0.7, 0.70).chip(0x565D64, 0.42, 0.7, 0.29, 12).dirt(0x3A2D22, 0.9) }
    else if is(p, IVORY_DK) { ivory(0.028, 0.056).with(|_, o| o.col *= vec3(0.86, 0.82, 0.74)).chip(0x565D64, 0.42, 0.7, 0.34, 13).dirt(0x3A2D22, 0.95) }
    else if is(p, WALNUT) { walnut(-0.055, 0.02).hands(vec![(at(0.022, 0.006, 0.0), 0.018), (at(-0.022, 0.006, 0.0), 0.018)], 1.2)
            // the thumb has polished one patch pale
            .with(|s, o| { let g = (-((fy(s.p) - vec2(0.004, 0.012)).length() / 0.010).powi(2)).exp() * saturate(fb(s.p * 60.0, 3, 4) * 1.4); o.col = o.col.lerp(hex(0xA9764A), 0.55 * g); o.rough -= 0.2 * g }).chip(0xA9764A, 0.6, 0.0, 0.33, 4).dirt(0x1E120B, 0.9) }
    else if is(p, INK) || is(p, INK_LT) || is(p, INK_DK) { ink(-0.045, 0.040).chip(0x4F5E84, 0.5, 0.0, 0.42, 5).dirt(0x57493A, 0.55) }
    else { other(p) }
}
pub fn hx(p: &PaintPart, c: &[u32]) -> bool { c.contains(&p.col) }
pub fn teal(top: u32, low: u32) -> Look<'static> { lit(Look::new(top, 0.45, 0.0).mottle(0.30, 0.05, 3).grain(0.0010, 0.6, 2), low, 0.030, 0.128, 0.85).strike(0xBDB69C, 0.62, 0.0, 0.36, 12).strike(0x6A7278, 0.36, 0.9, 0.52, 12).dirt(0x182320, 0.9) }
pub fn oiled(col: u32, low: u32, y0: f32, y1: f32) -> Look<'static> { lit(Look::new(col, 0.60, 0.0).timber(0x5A3219, 0.8, 5), low, y0, y1, 0.5).strike(0xD9AE7C, 0.75, 0.0, 0.34, 4).dirt(0x24150B, 0.9) }
pub fn brack(p: &PaintPart, tac: bool) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let l = |f0: f32, y0: f32, f1: f32, y1: f32| (vec2(f0, y0), vec2(f1, y1)); let end = if tac { 0.460 } else { 0.600 };
    if is(p, TEAL_ST) || is(p, TEAL_LO) { let t = if is(p, TEAL_ST) { teal(0x3A8785, 0x17474B) } else { teal(0x2C6E73, 0x12363D) };
        let t = if tac { t.seams(vec![l(-0.050, 0.058, -0.044, 0.140), l(0.046, 0.050, 0.050, 0.080)], 0.0010).studs(vec![(-0.0580, 0.1180, 0.0028), (-0.0610, 0.0700, 0.0028)]) } else { t.seams(vec![l(0.104, 0.080, 0.109, 0.134), l(-0.056, 0.084, -0.049, 0.134)], 0.0010).studs(vec![(0.0960, 0.1200, 0.0028)]) };
        // the pump grip slides here: long parallel scratches that thin out at both ends of its stroke, bare metal only in the middle
        let t = t.with(move |s, o| { let f = -s.p.z; if tac || f < 0.36 || f > 0.56 || s.p.y > 0.094 { return } let g = smoothstep(0.375, 0.420, f) * smoothstep(0.545, 0.495, f) * smoothstep(0.094, 0.080, s.p.y); let a = (s.p.y - 0.092).atan2(s.p.x.abs()); let st = fb(vec3(a * 26.0, f * 7.0, 3.0), 3, 41); bare(o, g * 0.62 + (st - 0.5) * 0.75, 0.52, 0x747E88, 0.36, 0.9, st); o.rough -= 0.08 * g });
        // paint fades unevenly along the barrel, the slide has rubbed it dull, powder darkens it towards the mouth
        t.with(move |s, o| { let f = -s.p.z; if f < 0.165 { return } let n = fb(vec3(s.p.x * 9.0, s.p.y * 9.0, s.p.z * 5.0), 3, 21); o.col = tint(o.col, 0.30 * (n - 0.5)); let soot = smoothstep(end - 0.115, end, f + 0.030 * (fb(s.p * 45.0, 3, 6) - 0.5)); o.col = o.col.lerp(hex(0x1D2122), 0.62 * soot); o.rough = lerp(o.rough, 0.75, soot) })
            .rub(if tac { vec![(at(0.0, 0.140, 0.040), 0.030), (at(0.030, 0.060, -0.150), 0.020), (at(-0.030, 0.060, -0.150), 0.020)] } else { vec![(at(0.0, 0.092, end), 0.020)] }, 0x747E88, 0.36, 0.9, 0.72) }
    else if hx(p, &[0xB27A4B]) { oiled(0xB27A4B, 0x6B3F22, -0.020, 0.110).hands(vec![(at(0.0, 0.020, 0.300), 0.06)], 1.0) }
    else if hx(p, &[0x7E5234]) { oiled(0x7E5234, 0x452816, -0.090, 0.040).hands(vec![(at(0.0, -0.020, 0.0), 0.03)], 1.1) }
    else if hx(p, &[0xCB9C6B]) { Look::new(0xC1905F, 0.78, 0.0).mottle(0.35, 0.012, 9).light(0.8).dirt(0x3A2413, 0.95) }
    else if p.mat == Mat::WoodPainted { let c = p.col; lit(Look::new(c, 0.62, 0.0).timber(0x4A2917, 0.7, 7), 0x5A3420, -0.02, 0.11, 0.4).strike(0xD9AE7C, 0.75, 0.0, 0.36, 4).dirt(0x24150B, 0.9) }
    else if hx(p, &[0xE6D6B2]) { Look::new(0xE0CFA8, 0.88, 0.0).mottle(0.3, 0.015, 3).light(0.5).dirt(0x6B543A, 0.6) }
    else if hx(p, &[0x59626B]) { lit(Look::new(0x59626B, 0.36, 0.85).mottle(0.35, 0.05, 5).brushed(0.8, 9), 0x2A3037, 0.060, 0.115, 0.5).chip(0xB4BCC1, 0.28, 1.0, 0.44, 8).dirt(0x1C1815, 0.85) }
    else if hx(p, &[0xBDB69C]) { Look::new(0xBDB69C, 0.6, 0.0).mottle(0.3, 0.02, 5).light(0.8).chip(0x6A7278, 0.36, 0.9, 0.40, 8).dirt(0x2A211B, 0.8) }
    else if is(p, RUBBER) || is(p, COAL) || is(p, CHAR) { rubber(-0.02, 0.11) }
    else { other(p) }
}
pub fn bakelite(col: u32, low: u32, y0: f32, y1: f32) -> Look<'static> { lit(Look::new(col, 0.40, 0.0).mottle(0.34, 0.035, 11).grain(0.0012, 0.35, 5), low, y0, y1, 0.6).strike(0xA58A8E, 0.70, 0.0, 0.38, 21).dirt(0x1E1418, 0.85) }
pub fn smg(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let l = |f0: f32, y0: f32, f1: f32, y1: f32| (vec2(f0, y0), vec2(f1, y1));
    let palm = vec![(at(0.0, 0.0, 0.0), 0.035), (at(0.0, 0.030, -0.030), 0.018), (at(0.0, 0.010, 0.030), 0.022)];
    if hx(p, &[0x5F3D50]) { bakelite(0x5F3D50, 0x3A2231, 0.055, 0.112).seams(vec![l(0.105, 0.060, 0.105, 0.112), l(-0.090, 0.058, 0.210, 0.058)], 0.0010).hands(vec![(at(0.0, 0.092, -0.140), 0.030), (at(0.030, 0.085, 0.010), 0.028)], 0.9).rub(vec![(at(0.0, 0.119, 0.110), 0.016), (at(0.030, 0.108, 0.190), 0.016), (at(-0.030, 0.108, -0.075), 0.016)], 0x8E7079, 0.62, 0.0, 0.55) }
    else if hx(p, &[0x4C2C3F]) { bakelite(0x4C2C3F, 0x2C1825, -0.090, 0.055).hands(palm, 1.1).hands(vec![(at(0.0, 0.0285, 0.178), 0.045)], 1.0).rub(vec![(at(0.0, 0.030, -0.205), 0.018), (at(0.0, 0.082, -0.205), 0.016)], 0x8E7079, 0.65, 0.0, 0.6) }
    else if hx(p, &[0xA9692F, 0x7C4A20]) { lit(Look::new(p.col, 0.40, 0.0).mottle(0.42, 0.030, 13).grain(0.0012, 0.35, 5), if p.col == 0xA9692F { 0x744119 } else { 0x55300F }, 0.080, 0.122, 0.5).hands(vec![(at(-0.061, 0.101, 0.056), 0.034)], 0.9).rub(vec![(at(-0.048, 0.100, 0.140), 0.013), (at(-0.048, 0.100, -0.034), 0.015)], 0xD9A768, 0.65, 0.0, 0.65).strike(0xD9A768, 0.68, 0.0, 0.36, 22).dirt(0x2B180A, 0.85) }
    else if hx(p, &[0x6C767E]) { steel().hands(vec![(at(0.031, 0.045, 0.178), 0.028), (at(-0.031, 0.045, 0.178), 0.028)], 0.9).with(|s, o| { let f = -s.p.z; if f < 0.15 { return } let f = f + 0.008 * (fb(s.p * 45.0, 2, 3) - 0.5); if s.p.y > 0.055 { if f < 0.219 { heat(o, f, 0.176, 0.216, 0.42) } else { heat(o, f, 0.222, 0.268, 0.50) } } let soot = smoothstep(0.268, 0.298, f); o.col = o.col.lerp(hex(0x19191B), 0.72 * soot); o.metal *= 1.0 - 0.7 * soot; o.rough = lerp(o.rough, 0.8, soot) }).seams(vec![l(0.213, 0.030, 0.213, 0.100)], 0.0009) }
    else if hx(p, &[0xE0A545]) { brass() } else if hx(p, &[0x9DAAB1, 0xA9B2B8]) { steel() }
    else if hx(p, &[0x5B646E, 0x3A424C]) { blued(-1.0, -0.9).rub(vec![(at(0.0, 0.121, 0.154), 0.010)], 0xB4BCC1, 0.28, 1.0, 0.7).with(|s, o| { let soot = smoothstep(0.272, 0.298, -s.p.z); o.col = o.col.lerp(hex(0x19191B), 0.6 * soot); o.rough = lerp(o.rough, 0.8, soot) }).chip(0xB4BCC1, 0.28, 1.0, 0.44, 8).dirt(0x1C1815, 0.7) }
    else if hx(p, &[0x3A3B48]) { lit(Look::new(0x3A3B48, 0.75, 0.0).mottle(0.3, 0.03, 4), 0x24252E, -0.08, 0.11, 0.5).hands(palm, 0.9).chip(0x5B5D6B, 0.7, 0.0, 0.46, 5).dirt(0x6A5A46, 0.4) }
    else if hx(p, &[0xEADFC6]) { Look::new(0xE6D9BC, 0.45, 0.0).mottle(0.2, 0.02, 4).light(0.7).hands(vec![(at(0.0, 0.015, 0.044), 0.010)], 0.9).dirt(0x3A2D22, 0.8) }
    else if hx(p, &[0xB7A488]) { Look::new(0xB7A488, 0.90, 0.0).mottle(0.3, 0.012, 4).with(|s, o| { let t = ((s.p.x + s.p.y - s.p.z) / 0.0065).rem_euclid(1.0); o.col = o.col.lerp(hex(0x5E3B50), 0.8 * smoothstep(0.62, 0.70, t) * smoothstep(1.0, 0.92, t)) }).light(0.7).dirt(0x3B2C1C, 0.6) }
    else if hx(p, &[0x2B3037]) { rubber(-0.02, 0.10) } else { other(p) }
}
pub fn amber(col: u32, low: u32) -> Look<'static> { lit(Look::new(col, 0.45, 0.0).mottle(0.32, 0.05, 3).grain(0.0010, 0.6, 2), low, 0.045, 0.190, 0.65).strike(0xC9BFA6, 0.62, 0.0, 0.34, 14).strike(0x6A7278, 0.36, 0.9, 0.48, 14).dirt(0x2A1C10, 0.95) }
pub fn strapped(k: Look<'static>) -> Look<'static> { k.with(|s, o| { let f = -s.p.z; let r = vec2(s.p.x, s.p.y - 0.120).length(); if r < 0.060 { return } let mut g = 0.0f32; for c in [0.108, 0.232, 0.356] { let d = (f - c).abs() - 0.010; g = g.max((-(d.max(0.0) / 0.008).powi(2)).exp()) } let n = fb(s.p * 38.0, 4, 19); let low = 0.65 + 0.35 * smoothstep(0.02, -0.06, s.p.y - 0.120); let t = g * low * saturate(n * 1.7 - 0.25); o.col = o.col.lerp(hex(0x4A3621), 0.75 * t); o.rough = lerp(o.rough, 0.9, t); let soot = smoothstep(0.392, 0.421, f + 0.018 * (n - 0.5)); o.col = o.col.lerp(hex(0x1C1917), 0.62 * soot); o.rough = lerp(o.rough, 0.85, soot) }) }
pub fn launcher(p: &PaintPart) -> Look<'static> {
    let at = |x: f32, y: f32, f: f32| vec3(x, y, -f); let l = |f0: f32, y0: f32, f1: f32, y1: f32| (vec2(f0, y0), vec2(f1, y1));
    if hx(p, &[0xD68A28]) { strapped(amber(0xD68A28, 0x8C5012)).text("417", vec2(0.265, 0.1105), 0.025, 1.0, 0x3A3340).seams(vec![l(0.074, 0.060, 0.074, 0.180)], 0.0011)
            .rub(vec![(at(0.0, 0.091, -0.086), 0.022), (at(0.0, 0.205, 0.415), 0.022), (at(0.060, 0.062, 0.410), 0.022), (at(-0.060, 0.062, 0.410), 0.022), (at(0.0, 0.034, 0.300), 0.026), (at(0.080, 0.159, 0.108), 0.014), (at(0.077, 0.157, 0.232), 0.014), (at(0.0, 0.094, -0.178), 0.022)], 0x747E88, 0.36, 0.9, 0.72) }
    else if hx(p, &[0xAE6C20]) { strapped(amber(0xAE6C20, 0x74430F)) }
    else if hx(p, &[0xE4722B]) { lit(Look::new(0xE4722B, 0.45, 0.0).mottle(0.2, 0.03, 3), 0xA84A17, 0.080, 0.150, 0.4).dirt(0x2A1C10, 0.4) }
    else if hx(p, &[0xEFE4CB]) { Look::new(0xEADDBF, 0.45, 0.0).mottle(0.2, 0.02, 4).light(0.7).chip(0x565D64, 0.42, 0.7, 0.42, 12).dirt(0x3A2D22, 0.8) }
    else if hx(p, &[0x4A4C5C]) { lit(Look::new(0x4A4C5C, 0.55, 0.0).mottle(0.35, 0.03, 6).grain(0.0016, 1.1, 4), 0x2A2B36, 0.000, 0.190, 0.6).hands(vec![(at(0.0, 0.0, 0.0), 0.035)], 1.0).rub(vec![(at(0.080, 0.159, 0.108), 0.014), (at(0.077, 0.157, 0.232), 0.014), (at(0.075, 0.156, 0.356), 0.014), (at(0.0, 0.030, 0.010), 0.014)], 0x8C949B, 0.38, 0.9, 0.62).strike(0x8C949B, 0.38, 0.9, 0.40, 15).dirt(0x5A4A38, 0.6) }
    else if hx(p, &[0x4A4E55]) { Look::new(0x565C64, 0.50, 0.9).mottle(0.3, 0.03, 5).with(|s, o| { let f = -s.p.z; let soot = smoothstep(0.310, 0.400, f + 0.05 * (fb(s.p * 28.0, 4, 6) - 0.5)); o.col = o.col.lerp(hex(0x131315), 0.4 + 0.55 * soot); o.metal *= 1.0 - 0.85 * soot; o.rough = lerp(0.6, 0.92, soot) }) }
    else if hx(p, &[0x3A3B48]) { Look::new(0x3A3B48, 0.6, 0.0) }
    else if hx(p, &[0x2B3037, 0x2E3038, 0x3C424B]) { rubber(-0.02, 0.24).hands(vec![(at(0.0, 0.002, 0.250), 0.045), (at(0.054, 0.241, 0.170), 0.035)], 0.8) }
    else if hx(p, &[0x77828C]) { steel().rub(vec![(at(0.0, 0.091, -0.086), 0.022)], 0xC2C9CD, 0.24, 1.0, 0.6) } else if hx(p, &[0xA9B2B8, 0x9DAAB1]) { steel() }
    else if hx(p, &[0x5B646E, 0x3A424C]) { blued(-1.0, -0.9).chip(0xB4BCC1, 0.28, 1.0, 0.42, 8).dirt(0x1C1815, 0.8) }
    else if hx(p, &[0xE0A545]) { brass() } else { other(p) }
}
