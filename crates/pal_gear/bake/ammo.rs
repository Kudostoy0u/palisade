//! Surfaces of the ammunition boxes (front at -z, bottom at y = 0), metres. One look for all five; each box adds its own words, so that a box can be read
//! from a few steps away.
use super::aid::lettering;
use super::finish::{self, cartridge, hull, pad, parkerised};
use super::grappler::{enamel, rope, steel_grey, strand};
use super::*;
use pal_gear::ammo as shape;

pub fn light(p: &PaintPart) -> Look<'static> {
    let l = look(p, 0.150); if is(p, shape::TEAL) { words(words(l, "LIGHT", vec2(-0.0250, 0.0230), 0.0200, -1.0, 0xE2D7BE), "LIGHT", vec2(0.0, 0.1080), 0.0300, 1.0, 0xE2D7BE) } else if p.col == 0xE9DDC3 { words(words(l, "LIGHT", vec2(0.0, 0.1060), 0.0240, -1.0, 0xB2452D), "PISTOL  SMG", vec2(0.0, 0.0860), 0.0100, -1.0, 0x3B4668) } else { l }
}
pub fn medium(p: &PaintPart) -> Look<'static> { let l = look(p, CRATE); if is(p, shape::PLY) { let l = words(words(l, "MEDIUM", vec2(0.0, 0.0470), 0.0200, -1.0, 0x2C2A28), "MEDIUM", vec2(0.0, 0.0470), 0.0200, 1.0, 0x2C2A28); words(words(l, "RIFLE", vec2(0.0, 0.0165), 0.0110, -1.0, 0xA8402A), "RIFLE", vec2(0.0, 0.0165), 0.0110, 1.0, 0xA8402A) } else { l } }
/// Bright cases and dark tips, so that the rounds do not read as logs from ten metres.
pub fn heavy(p: &PaintPart) -> Look<'static> { match p.col { 0xB08A4A => brass(0xD0A760), 0xA5603A => Look::new(0x3D3A37, 0.46, 0.5).mottle(0.20, 0.012, 8).light(0.5).chip(0x7C6A58, 0.40, 0.8, 0.50, 7).dirt(0x17120E, 0.6), _ => look(p, 0.080) } }
pub fn shells(p: &PaintPart) -> Look<'static> { if p.col == 0xB08A4A { return brass(0xDDB56C) } let l = look(p, 0.090); if p.col == 0xEE6345 { words(words(l, "SHELLS", vec2(0.0, 0.0110), 0.0130, -1.0, 0xE9DDC3), "SHELLS", vec2(0.0, 0.0360), 0.0230, 1.0, 0xE9DDC3) } else { l } }
pub fn rockets(p: &PaintPart) -> Look<'static> { let l = look(p, 0.170); if is(p, shape::SLATE) { words(words(l, "ROCKETS", vec2(0.0, 0.0380), 0.0230, -1.0, 0xE2D7BE), "ROCKETS", vec2(0.0, 0.0380), 0.0230, 1.0, 0xE2D7BE) } else if p.col == 0x5A5F3C { l.with(|s, o| { let k = cov((s.p.y - BAND).abs() - 0.0150, s.px * 0.7) * lerp(0.75, 1.0, smoothstep(0.12, 0.36, fb(s.p * 95.0, 3, 79))); o.col = o.col.lerp(hex(0xD9702E), k); o.metal *= 1.0 - k }) } else { l } }
/// Height of the orange band round the shoulder of each rocket: olive alone is lost in the grass.
const BAND: f32 = 0.2560;

/// Words are stencilled on both sides: a box lies with either one towards the player.
fn words(l: Look<'static>, t: &'static str, at: Vec2, h: f32, face: f32, col: u32) -> Look<'static> { lettering(l, t, at, h, face, col) }
/// Metal with a skin of tarnish: fully bare it mirrors the grass and turns green or brown.
fn soft_metal(l: Look<'static>) -> Look<'static> { l.with(|_, o| o.metal *= 0.6) }
fn brass(col: u32) -> Look<'static> { soft_metal(cartridge(col)) }
/// Height of the wooden crate.
const CRATE: f32 = 0.110;
/// Every paint of the family; the boxes reach from the ground to `top`.
fn look(p: &PaintPart, top: f32) -> Look<'static> {
    match p.col {
        0x2F6463 => boxed(enamel(0x34706E, 0x1F4543, 0.0, top)),
        0x4F5F6C => boxed(enamel(0x53646F, 0x303C45, 0.0, top)),
        0xEE6345 => boxed(enamel(0xD9583C, 0x96381F, 0.0, top)),
        0xE9DDC3 => enamel(0xE2D7BE, 0xA8977A, 0.0, top).dirt(0x3A2E20, 0.8),
        // boards: planed once, stained by weather. Their run follows from where they are nailed
        0xB98F5C => plank(0xAD8455, 0x6A4828, |p| if p.x.abs() > 0.0775 && p.y > 0.0230 && p.x.abs() < 0.0880 { Vec3::Z } else { Vec3::X }).fall(0x6B4E33, 0.0, top, 0.40).chip(0xD2B084, 0.8, 0.0, 0.52, 22).dirt(0x2C2015, 0.9),
        0x7A5636 => plank(0x73512F, 0x3B2716, move |p| if top == CRATE && p.x.abs() < 0.0850 { Vec3::Y } else { Vec3::Z }).fall(0x443020, 0.0, top, 0.40).chip(0xA57F55, 0.8, 0.0, 0.52, 23).dirt(0x1E150E, 0.9),
        0xB08A4A => brass(0xC69D58).with(|s, o| { let t = smoothstep(0.62, 0.80, fb(s.p * 75.0, 3, 12)); o.col = o.col.lerp(hex(0x8A6838), 0.30 * t); o.rough += 0.12 * t }),
        0xA5603A => soft_metal(Look::new(0xBC6F45, 0.38, 1.0).mottle(0.20, 0.010, 8).light(0.5).sheen(0.6).dirt(0x2C160E, 0.6)),
        0x9A2A24 => hull().with(|_, o| o.col *= 1.12),
        0x42464B => parkerised(0.0, top).chip(0x7E8285, 0.40, 1.0, 0.54, 25),
        0x7C8387 => steel_grey(0.0, top).with(|_, o| o.col *= 1.22),
        0xCDBB92 => rope(0xB9A67C, 0x4E3D26).with(|s, o| strand(s, o, s.q.y, (s.n.y * 1.1).clamp(-1.0, 1.0), 0.0090)).dirt(0x2A2116, 0.8),
        0xC9932F => Look::new(0xB98426, 0.86, 0.0).weave(Weave::Twill, 0.0022, 1.0).mottle(0.25, 0.030, 4).light(0.7).with(|s, o| { let t = smoothstep(0.50, 0.80, fb(s.p * 38.0, 3, 9)); o.col = o.col.lerp(hex(0x5E4A2C), 0.35 * t) }).dirt(0x2C2115, 0.9),
        _ if p.mat == Mat::Rubber => pad(),
        _ => finish::of(p, 0.0, top).unwrap_or_else(|| other(p)),
    }
}
/// Sawn wood in space, not on the unwrapped surface: growth rings round a heart far outside the board, so the sides show long lines and the ends show arcs.
/// `run` says for a point which way its board lies.
pub fn plank(col: u32, dark: u32, run: impl Fn(Vec3) -> Vec3 + Sync + Send + 'static) -> Look<'static> {
    Look::new(col, 0.74, 0.0).mottle(0.26, 0.045, 3).with(move |s, o| {
        let d = run(s.p); let a = s.p.dot(d); let u = s.p - d * a; let w = vec3(a * 5.0, 0.0, 0.0) + u * 16.0; let heart = u + vec3(0.071, 0.113, 0.054) + Vec3::splat(0.020 * (fb(w, 3, 41) - 0.5)); let r = heart.length() * 210.0; let f = r - r.floor();
        let late = smoothstep(0.45, 0.92, f) * (1.0 - smoothstep(0.94, 1.0, f)); let year = hash2(r.floor() as i32, 7, 5); o.col = o.col.lerp(hex(dark), late * (0.22 + 0.38 * year)); o.h -= 0.00010 * late;
        let fibre = fb(vec3(a * 22.0, 0.0, 0.0) + u * 900.0, 3, 43); o.col = tint(o.col, 0.20 * (fibre - 0.5)); o.rough += 0.10 * (fibre - 0.5);
        let check = smoothstep(0.80, 0.88, fb(vec3(a * 9.0, 0.0, 0.0) + u * 230.0, 3, 47)); o.col = o.col.lerp(hex(dark) * 0.5, 0.65 * check); o.h -= 0.00025 * check;
        if s.gn.dot(d).abs() > 0.7 { o.col *= 0.80; o.rough += 0.10 }
    }).light(0.7)
}
/// Enamelled tin that gets thrown off lorries: chipped to dark steel on its folds, scuffed low down, with dust on what faces up.
fn boxed(l: Look<'static>) -> Look<'static> {
    l.grain(0.0014, 0.7, 3).with(|s, o| { let low = smoothstep(0.035, 0.0, s.p.y) * smoothstep(0.40, 0.70, fb(vec3(s.p.x * 40.0, s.p.y * 180.0, s.p.z * 40.0), 3, 71)); o.col = o.col.lerp(hex(0x6A5D4A), 0.50 * low); o.rough += 0.15 * low; let up = smoothstep(0.6, 0.95, s.n.y) * fb(s.p * 40.0, 3, 72); o.col = o.col.lerp(hex(0x9A8B70), 0.22 * up); o.rough += 0.10 * up })
        .chip(0x53585B, 0.50, 0.7, 0.44, 21).strike(0x53585B, 0.50, 0.7, 0.35, 22).dirt(0x241C14, 0.95)
}
