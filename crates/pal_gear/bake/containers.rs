//! Surfaces of what one opens: salvage locker, bonded locker, ammo box, supply crate; front at -z, bottom at y = 0, metres. The shapes come from src/props.rs.
//! All of it has lain in salt air and been thrown off lorries: paint worn to steel on the folds, rust that ran down from there, grime where things meet.
use super::aid::lettering;
use super::finish::pad;
use super::grappler::{enamel, steel_grey};
use super::*;

/// Paint on sheet steel, worn. `y1` = top of the thing.
fn sheet(col: u32, low: u32, y1: f32) -> Look<'static> { worn(col, low, y1, 0.53) }
/// `keep`: how firmly the paint holds; narrow ribs are nearly all edge and need more, or they lose it all.
fn worn(col: u32, low: u32, y1: f32, keep: f32) -> Look<'static> {
    enamel(col, low, 0.0, y1).with(move |s, o| {
        // rust runs down in thin lines from seams and folds
        let start = smoothstep(0.52, 0.70, fb(vec3(s.p.x * 46.0, s.p.y * 1.6, s.p.z * 46.0), 3, 61)); let thin = smoothstep(0.50, 0.78, fb(vec3(s.p.x * 210.0, s.p.y * 5.0, s.p.z * 210.0), 3, 62)); let side = 1.0 - smoothstep(0.35, 0.75, s.gn.y.abs());
        let near = saturate((1.0 - s.ao) * 1.8) * 0.7 + 0.3; let r = start * thin * side * near; o.col = o.col.lerp(hex(0x7A4326), 0.55 * r); o.rough += 0.22 * r;
        // dried salt and mud above the ground, dust on what faces up
        let line = s.p.y - 0.050 - 0.030 * fb(vec3(s.p.x * 9.0, 0.0, s.p.z * 9.0), 3, 63); let mud = smoothstep(0.070, -0.010, line) * (0.35 + 0.65 * smoothstep(0.25, 0.75, fb(s.p * 150.0, 4, 64))); o.col = o.col.lerp(hex(0x7C6D55), 0.50 * mud); o.rough += 0.25 * mud;
        let up = smoothstep(0.6, 0.95, s.n.y) * smoothstep(0.30, 0.75, fb(s.p * 22.0, 4, 65)); o.col = o.col.lerp(hex(0xA2967C), 0.24 * up); o.rough += 0.14 * up
    }).grain(0.0016, 0.6, 3).chip(0x5A5E60, 0.46, 0.8, keep, 21).strike(0x5A5E60, 0.46, 0.8, keep - 0.09, 22).dirt(0x211A13, 0.95)
}
/// Cast corners, handled by crane hooks: rough skin, bright only on the outermost edges.
fn casting(col: u32, low: u32, y1: f32) -> Look<'static> { Look::new(col, 0.62, 0.0).mottle(0.22, 0.030, 4).grain(0.0028, 1.3, 9).fall(low, 0.0, y1, 0.35).light(0.7).chip(0x6A6E70, 0.44, 0.9, 0.42, 31).strike(0x6A6E70, 0.44, 0.9, 0.36, 32).dirt(0x2A2017, 0.95) }
fn glow(col: u32) -> Look<'static> { Look::new(col, 0.35, 0.0).with(|s, o| { let n = fb(s.p * 90.0, 3, 5); o.col = tint(o.col, 0.10 * (n - 0.5)) }) }
fn part(p: &PaintPart, y1: f32) -> Look<'static> {
    if p.mat == Mat::Emissive { return glow(p.col) }
    match p.col {
        0x2B8B90 => sheet(0x2C858A, 0x1B5A60, y1), 0x1D5D68 => worn(0x1F6069, 0x143F47, y1, 0.70), 0x2A3A66 => sheet(0x2B3B66, 0x1A2443, y1), 0x1C274A => worn(0x1E2A4E, 0x131A32, y1, 0.70),
        0xE4722B => sheet(0xDA6A28, 0x9A4418, y1), 0xDC6C2A => sheet(0xCC6126, 0x8E3E17, y1), 0xC95F22 => sheet(0xB95520, 0x7E3614, y1), 0xE0A22E => sheet(0xD49A2F, 0x93661C, y1), 0xC4871F => worn(0xB97F20, 0x7E5414, y1, 0.70),
        0xEE6345 => sheet(0xDC5B3F, 0x973A22, y1), 0xEADFC4 => sheet(0xE2D7BE, 0xA8977A, y1), 0x2B3A58 | 0x26345A => sheet(0x2C3A57, 0x1B2438, y1), 0x5A6C7C => sheet(0x576776, 0x343F49, y1),
        0xD8BC8C if p.mat == Mat::Fabric => Look::new(0xC7AC7C, 0.90, 0.0).weave(Weave::Twill, 0.0045, 1.0).mottle(0.25, 0.050, 4).light(0.7).with(|s, o| { let t = smoothstep(0.30, 0.85, fb(s.p * 26.0, 5, 9)); o.col = o.col.lerp(hex(0x7A6442), 0.30 * t); let fray = s.edge.max(0.0) * smoothstep(0.45, 0.75, fb(s.p * 240.0, 2, 10)); o.col = o.col.lerp(hex(0xE6D6B2), 0.6 * fray) }).dirt(0x2C2115, 0.9),
        0xD8BC8C => casting(0xC9AE80, 0x8C7550, y1), 0xF0684A => Look::new(0xD9593D, 0.74, 0.0).mottle(0.20, 0.020, 4).grain(0.0016, 1.2, 7).light(0.6).chip(0x8E3520, 0.85, 0.0, 0.55, 5).dirt(0x2E1A12, 0.8),
        0x3A424C => steel_grey(0.0, y1).with(|_, o| o.col *= 0.72), 0x5B646E => steel_grey(0.0, y1), 0xA9B2B8 => steel_grey(0.0, y1).with(|_, o| { o.col *= 1.55; o.metal = 0.95 }),
        0xD39A3C | 0xD9A64A => Look::new(0xC2954A, 0.38, 0.8).mottle(0.10, 0.060, 8).brushed(0.5, 6).light(0.5).sheen(0.6).with(|s, o| { let t = smoothstep(0.50, 0.78, fb(s.p * 34.0, 4, 12)) * (1.0 - saturate(s.edge * 1.5)); o.col = o.col.lerp(hex(0x7A5C30), 0.12 * t); o.rough += 0.10 * t }).chip(0xD8B064, 0.26, 1.0, 0.44, 13).dirt(0x2C1F10, 0.9),
        0xAEB4BC => Look::new(0x9BA0A5, 0.62, 0.7).mottle(0.22, 0.012, 8).grain(0.0012, 1.4, 4).light(0.6).chip(0xC3C7CA, 0.40, 1.0, 0.45, 14).dirt(0x2A2A2C, 0.9),
        0x15191E => Look::new(0x101317, 0.9, 0.0),
        // foam: open cells, pressed flat where things lie
        0x33404C | 0x465766 => Look::new(if p.col == 0x33404C { 0x323D47 } else { 0x43525F }, 0.95, 0.0).with(|s, o| { let (w, _, id) = worley2(s.q / 0.0040, 19); let k = saturate(0.0016 / s.px); o.col = tint(o.col, 0.30 * (w - 0.4) * k + 0.10 * (id - 0.5)); o.h += 0.0006 * w * k }).mottle(0.18, 0.040, 6).light(0.6).dirt(0x14181C, 0.9),
        _ if p.mat == Mat::Rubber => pad(),
        _ => sheet(p.col, 0x2A2A2C, y1),
    }
}
pub fn locker(p: &PaintPart) -> Look<'static> {
    let l = part(p, 0.67);
    if p.col == 0x2B8B90 { lettering(lettering(l, "SHOALS SALVAGE", vec2(0.0, 0.0960), 0.0260, -1.0, 0xE2D7BE), "RETURN TO STORE", vec2(0.0, 0.0960), 0.0220, 1.0, 0xE2D7BE) }
    else if p.col == 0x2A3A66 { lettering(lettering(l, "BONDED STORE", vec2(0.0, 0.0960), 0.0260, -1.0, 0xD9B262), "RETURN TO STORE", vec2(0.0, 0.0960), 0.0220, 1.0, 0xD9B262) } else { l }
}
/// Two yellow panels with three rounds each on the lid, between its ribs: from above and in the grass the plates on the sides are not seen.
pub fn rounds(p: &PaintPart) -> Look<'static> {
    let l = part(p, 0.335); if p.col == 0xEADFC4 || p.mat == Mat::Rubber { return l } let l = l.with(|_, o| o.col *= 1.16); if p.col != 0x2B3A58 { return l }
    l.with(|s, o| {
        if s.gn.y < 0.35 || s.p.y < 0.170 { return } let q = vec2(s.p.x.abs() - 0.0800, s.p.z.abs()); let worn = lerp(0.80, 1.0, smoothstep(0.12, 0.36, fb(s.p * 95.0, 3, 80)));
        let field = cov((q.x.abs() - 0.0580).max(q.y - 0.1340).max((q.x.abs() + q.y - 0.1740) * 0.7071), s.px * 0.7) * worn; o.col = o.col.lerp(hex(0xE0A22E), field);
        let u = q.x - (q.x / 0.0360).round().clamp(-1.0, 1.0) * 0.0360; let half = lerp(0.0115, 0.0050, smoothstep(0.0800, 0.1080, q.y)); let mark = cov((u.abs() - half).max(0.0300 - q.y).max(q.y - 0.1080), s.px * 0.7) * worn; o.col = o.col.lerp(hex(0x26324C), mark)
    })
}
pub fn supply(p: &PaintPart) -> Look<'static> { let l = part(p, 1.20); if p.col == 0xE4722B { lettering(lettering(l, "SUPPLY DROP", vec2(0.0, 1.0400), 0.0560, -1.0, 0xEDE3CC), "SUPPLY DROP", vec2(0.0, 1.0400), 0.0560, 1.0, 0xEDE3CC) } else { l } }
