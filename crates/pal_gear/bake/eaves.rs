//! EAVES: riven slates with moss, a few younger ones, weathered timber that is pale only where it broke, and a sooty chimney pot.
use super::*;
use pal_gear::wear::eaves as m;
pub fn hero() -> Hero<'static> {
    let mut h = Hero::new("gear/glider_eaves", 2048); let mut names: Vec<Vec<String>> = vec![]; for (n, a) in m::pieces() { names.push(add(&mut h, n, a, look, density, grain)) }
    let moving: Vec<&str> = names[1..].iter().flat_map(|v| strs(v)).collect(); let (gutter, flap) = (strs(&names[1]), strs(&names[2]));
    h.without("gear/glider_eaves_body", &moving).only("gear/glider_eaves_gutter", &gutter).only("gear/glider_eaves_slate", &flap)
}
/// What hands and eyes are near gets more texels than the roof.
fn density(p: &PaintPart) -> f32 { match p.col { c if m::SLATE.contains(&c) => 1.0, 0x763E2D | 0x7E4633 | 0x67382A => 1.1, 0x60382A | 0x693E2F | 0x583126 => 1.1, 0x61584D => 0.5, 0x6F6356 | 0x685D51 => 0.8, _ if p.mat == Mat::Leather || p.col == 0x6F4E30 => 2.6, _ if p.mat == Mat::Fabric => 1.5, _ => 1.0 } }
fn grain(p: &PaintPart) -> Vec3 { match p.col { 0x685D51 | 0x7A6D5E => Vec3::Z, _ if p.mat == Mat::WoodPainted => Vec3::X, _ if p.mat == Mat::Leather => Vec3::X, _ => Vec3::Y } }
fn slate(col: u32) -> Look<'static> {
    let (mossy, stained, young) = (col == m::SLATE[6], col == m::SLATE[7], col == m::SLATE[5]);
    Look::new(col, 0.74, 0.0).mottle(0.26, 0.09, 3)
        // split by hand: shallow terraces that end in short broken lines
        .with(|s, o| { let n = fbm3(s.p * vec3(7.0, 13.0, 13.0), 4, 41) * 7.0; let f = n.fract(); let step = smoothstep(0.0, 0.10, f) * smoothstep(1.0, 0.90, f); o.h += 0.0011 * (n.floor() / 7.0) + 0.0004 * step; o.col = tint(o.col, 0.16 * (step - 0.8) + 0.05 * (hash(n.floor()) - 0.5)); o.rough += 0.06 * (hash(n.floor() + 9.0) - 0.5) }).grain(0.0042, 0.35, 5)
        .streaks(0x343A42, if young { 0.10 } else { 0.34 }, 5).light(0.75).chips(0x747D85, 0.78, 0.0, if young { 0.18 } else { 0.27 }, 9).dirt(0x262A2C, 0.75)
        .with(move |s, o| { let up = smoothstep(0.05, 0.45, s.gn.y); if up <= 0.0 || young { return } let n = fbm3(s.p * 11.0, 4, 23); let f = fbm3(s.p * 90.0, 3, 24);
            // rust that ran from a nail or an iron hook above
            if stained { let r = noise2(vec2(s.p.x * 11.0 + 0.6 * f, 3.0), 7); let w = fbm3(s.p * vec3(30.0, 6.0, 6.0), 3, 19); let k = smoothstep(0.62, 0.86, r + 0.35 * (w - 0.5)); over(o, up * 0.55 * k * (0.35 + 0.9 * n), 0x6B4735, 0.84, 0.0) }
            // moss sits in the laps and spreads down the mossy slates
            let th = if mossy { 0.60 } else { 0.76 }; let k = up * smoothstep(th, th + 0.09, n + 0.42 * (1.0 - s.ao) + 0.10 * (f - 0.5)); over(o, 0.92 * k, if f > 0.56 { 0x59643A } else if f > 0.42 { 0x454F2E } else { 0x353D26 }, 0.96, 0.0); o.h += 0.0016 * k * (0.4 + f);
            // lichen: a few pale coins
            let (a, _, id) = worley2(s.q / 0.055, 17); if id > 0.90 { let r = 0.22 + 0.22 * (id - 0.90) * 10.0; let c = up * (1.0 - k) * smoothstep(r, r - 0.07, a + 0.10 * (f - 0.5)); over(o, 0.62 * c, 0x969A86, 0.92, 0.0) } })
}
fn hash(x: f32) -> f32 { pal_core::math::hash2(x as i32, 7, 77) }
fn old_wood(col: u32, seed: u32) -> Look<'static> { Look::new(col, 0.84, 0.0).timber(0x3F372F, 0.85, seed).mottle(0.24, 0.12, 4).with(|s, o| { let n = fbm3(s.p * 9.0, 3, 15); over(o, 0.35 * smoothstep(0.5, 0.75, n), 0x8B8579, 0.88, 0.0) }).streaks(0x4B3529, 0.25, 6).light(0.8).chips(0x8F8475, 0.86, 0.0, 0.30, 7).dirt(0x241F1A, 0.85) }
fn terra(col: u32) -> Look<'static> { let top = m::ridge(0.95) + 0.36; Look::new(match col { 0x7E4633 => 0x97503A, 0x763E2D => 0x8A4531, _ => 0x7D3F2E }, 0.84, 0.0).mottle(0.34, 0.055, 5).grain(0.0045, 0.5, 3).streaks(0x5A3426, 0.35, 8).light(0.8).chips(0xB97A5A, 0.88, 0.0, 0.26, 6).dirt(0x33231C, 0.85)
    .with(|s, o| { let up = smoothstep(0.1, 0.5, s.gn.y); let n = fbm3(s.p * 13.0, 4, 27); let f = fbm3(s.p * 95.0, 3, 28); let k = up * smoothstep(0.66, 0.74, n + 0.40 * (1.0 - s.ao)); over(o, 0.85 * k, if f > 0.5 { 0x59643A } else { 0x3E4729 }, 0.96, 0.0); o.h += 0.0012 * k * f; let c = smoothstep(0.74, 0.80, fbm3(s.p * 21.0, 3, 29)) * up * (1.0 - k); over(o, 0.40 * c, 0xA9A596, 0.92, 0.0) })
    // only the pot stands this high: years of smoke at its mouth, thick inside
    .with(move |s, o| { let q = vec2(s.p.x - 0.99, s.p.z); if s.p.y < top || q.length() > 0.20 { return } let n = fbm3(s.p * 22.0, 4, 61) - 0.5; let inside = smoothstep(0.55, 0.25, s.ao); let t = smoothstep(0.03, 0.19, s.p.y - top + n * 0.16).max(inside); over(o, 0.92 * t, 0x1A1817, 0.95, 0.0) }) }
/// Colour of the clean material under the wear; the model carries the mean of the painted surface, for the far view.
fn fresh(c: u32) -> u32 { match c { 0x60382A => 0x8A4C38, 0x693E2F => 0x96543D, 0x583126 => 0x7E4434, 0x676055 => 0x9C9284, 0x5C564E => 0x8D8477, 0x61666E => 0x7B828C, 0x555A61 => 0x6B727C, c => c } }
fn look(p: &PaintPart) -> Look<'static> {
    let cap = m::ridge(0.95); match p.col {
        c if m::SLATE.contains(&c) => slate(c),
        0x763E2D | 0x7E4633 | 0x67382A => terra(p.col),
        0x60382A | 0x693E2F | 0x583126 => smoke(Look::new(fresh(p.col), 0.86, 0.0).mottle(0.36, 0.035, 5).grain(0.0045, 0.8, 3).light(0.8).chips(0xB97E62, 0.9, 0.0, 0.32, 6).with(|s, o| { let n = fbm3(s.p * 19.0, 3, 33); over(o, 0.34 * smoothstep(0.58, 0.72, n), 0xBFB6A8, 0.92, 0.0) }).dirt(0x2A1E19, 0.8), cap + 0.12, cap + 0.44, 0.55),
        0x61584D => smoke(Look::new(0xA59A88, 0.94, 0.0).mottle(0.3, 0.03, 5).grain(0.0045, 1.0, 3).light(0.7).dirt(0x3A322A, 0.9), cap + 0.12, cap + 0.44, 0.5),
        0x676055 | 0x5C564E => smoke(Look::new(fresh(p.col), 0.88, 0.0).mottle(0.3, 0.05, 5).grain(0.005, 0.8, 4).light(0.8).chips(0xB9B1A2, 0.9, 0.0, 0.34, 6).dirt(0x2C2722, 0.85), cap + 0.28, cap + 0.44, 0.60),
        // lead and zinc: dull, blotched with white oxide, dark runs below the laps
        0x61666E | 0x555A61 => Look::new(fresh(p.col), 0.58, 0.45).mottle(0.30, 0.06, 5).hammered(0.045, 0.0005, 3).with(|s, o| { let n = fbm3(s.p * 15.0, 4, 37); over(o, 0.55 * smoothstep(0.54, 0.70, n), 0xA7ACAE, 0.80, 0.05) }).streaks(0x3E434A, 0.40, 5).light(0.7).chips(0xB4B9BD, 0.40, 0.8, 0.30, 6).dirt(0x24272A, 0.85),
        0xC79A66 => Look::new(0xC29A6A, 0.80, 0.0).timber(0x8E6237, 0.7, 8).light(0.8),
        0x6F4E30 => handled(Look::new(0x8C6442, 0.52, 0.0).timber(0x4A301D, 0.8, 6).mottle(0.2, 0.05, 4).light(0.85).chips(0xBA8F62, 0.6, 0.0, 0.42, 5).dirt(0x2A1D14, 0.8), vec![(vec3(0.0, 0.0, 0.0), 0.10)], 0x3F2A1C, 0.5),
        c if p.mat == Mat::WoodPainted => old_wood(c, (c & 7) + 3),
        0x434653 => Look::new(0x2E3648, 0.90, 0.0).weave(Weave::Webbing, 0.010, 0.9).mottle(0.2, 0.05, 3).light(0.8).fade(0.5).dirt(0x1B2130, 0.7),
        c if p.mat == Mat::Fabric => Look::new(if c == 0xCDBD96 { 0xC9B88F } else { 0xB5A177 }, 0.92, 0.0).weave(Weave::Twill, 0.0060, 1.0).mottle(0.3, 0.05, 4).light(0.8).dirt(0x57462F, 0.9),
        _ if p.mat == Mat::Leather => Look::new(0x64432F, 0.60, 0.0).mottle(0.35, 0.03, 7).hide(0.0070, 0.6).light(0.85).chips(0x9A6D4A, 0.62, 0.0, 0.36, 4).dirt(0x20140D, 0.85),
        _ => rusty(Look::new(0x43474D, 0.58, 0.60).mottle(0.3, 0.03, 5).light(0.7).chips(0x8E9395, 0.42, 1.0, 0.40, 6).dirt(0x1C1815, 0.8), 0.8, 13),
    }
}
