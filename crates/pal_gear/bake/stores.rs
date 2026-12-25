//! Surfaces of the building materials, the survey board and the frag charge (front at -z), metres.
use super::ammo::plank;
use super::finish::{pad, parkerised};
use super::grappler::{enamel, rope, steel_grey, strand};
use super::*;

pub fn wood(p: &PaintPart) -> Look<'static> { look(p, 0.180, Vec3::X) }
pub fn brick(p: &PaintPart) -> Look<'static> { look(p, 0.220, Vec3::X) }
pub fn metal(p: &PaintPart) -> Look<'static> { look(p, 0.180, Vec3::X) }
pub fn plan(p: &PaintPart) -> Look<'static> {
    match p.col {
        // two sheets: folded once each way, thumbed at the edges, a ring from a mug
        0xF1E6CE | 0xCDB98E => Look::new(p.col, 0.90, 0.0).mottle(0.10, 0.060, 3).with(|s, o| {
            let q = s.p.truncate() - vec2(-0.0610, 0.0760); let fold = [(q.x * 0.9998 + q.y * 0.012, 0.0), (q.y - q.x * 0.010, 0.012)].iter().map(|(d, c)| (d - c).abs()).fold(1.0, f32::min); let l = (-(fold / 0.0009).powi(2)).exp(); let soft = (-(fold / 0.0080).powi(2)).exp(); o.col *= 1.0 - 0.30 * l - 0.07 * soft; o.h -= 0.00020 * l;
            let edge = smoothstep(0.080, 0.100, q.x.abs()).max(smoothstep(0.108, 0.131, q.y.abs())) * fb(s.p * 40.0, 3, 5); o.col = o.col.lerp(hex(0xA58A5C), 0.45 * edge); let ring = ((q - vec2(0.044, -0.086)).length() - 0.0230).abs(); let k = cov(ring - 0.0011, 0.0009) * smoothstep(0.30, 0.55, fb(s.p * 60.0, 2, 6)); o.col = o.col.lerp(hex(0x9A6E3E), 0.35 * k)
        }).light(0.4),
        0x24304F => Look::new(0x24304F, 0.80, 0.0).mottle(0.30, 0.008, 4),
        0xAD6E3C => plank(0x9A6438, 0x53301A, |_| Vec3::Y).chip(0xC79A68, 0.8, 0.0, 0.50, 22).dirt(0x24170E, 0.9),
        _ => look(p, 0.260, Vec3::Y),
    }
}
pub fn frag(p: &PaintPart) -> Look<'static> {
    let l = look(p, 0.070, Vec3::Y); if p.col == 0xB98322 { l.text("FRAG", vec2(-0.0074, -0.0165), 0.0052, 1.0, 0x24211C).text("FRAG", vec2(0.0074, -0.0165), 0.0052, -1.0, 0x24211C) } else { l }
}
/// Every paint of the family; the thing reaches up to `top`, its boards run along `run`, bearers across.
fn look(p: &PaintPart, top: f32, run: Vec3) -> Look<'static> {
    match p.col {
        0x7A5636 => plank(0x6E4E2E, 0x382414, |_| Vec3::Z).fall(0x40301F, 0.0, top, 0.35).chip(0xA57F55, 0.8, 0.0, 0.52, 23).dirt(0x1E150E, 0.9),
        // cut ends: rings and saw marks, darker where water got in
        0xE2C08A => plank(0xCFAE78, 0x8A6638, move |_| run).mottle(0.25, 0.020, 6).dirt(0x3A2A1A, 0.95),
        // salvaged boards keep their own tone; darker lines in the same hue, a few nail holes with a rust halo
        c if p.mat == Mat::WoodPainted => { let [_, r, g, b] = c.to_be_bytes(); let d = |v: u8| (v as f32 * 0.52) as u32; plank(c, d(r) << 16 | d(g) << 8 | (d(b) as f32 * 0.9) as u32, move |_| run).with(|s, o| { let c = vec2(s.p.x / 0.110, s.p.z / 0.045); let id = c.floor(); if hash2(id.x as i32, id.y as i32, 91) > 0.16 { return } let e = ((c - id - 0.5) * vec2(0.110, 0.045)).length(); let k = cov(e - 0.0022, 0.0004); o.col = o.col.lerp(hex(0x5A3320), 0.55 * (-(e / 0.0070).powi(2)).exp()).lerp(hex(0x17120E), k); o.h -= 0.0006 * k }).fall(0x4E3A26, 0.0, top, 0.25).chip(0xD8BA90, 0.8, 0.0, 0.52, 24).dirt(0x2C2015, 0.9) }
        // fired clay: sanded faces, dark kiln flashes, pinholes, lime bloom; broken arrises show raw clay
        c if p.mat == Mat::Concrete && c != 0xD9CDB4 => Look::new(c, 0.90, 0.0).mottle(0.30, 0.030, 3).grain(0.0022, 1.4, 5).with(|s, o| {
            let flash = smoothstep(0.52, 0.80, fb(s.p * 17.0, 3, 11)); o.col = o.col.lerp(hex(0x5E3A30), 0.45 * flash); let bloom = smoothstep(0.62, 0.85, fb(s.p * 31.0, 4, 12)); o.col = o.col.lerp(hex(0xD8C6AE), 0.30 * bloom);
            let (d, _, id) = worley2(s.q / 0.0090, 33); let pit = if id > 0.72 { smoothstep(0.26, 0.14, d) } else { 0.0 }; o.col = o.col.lerp(hex(0x4A2A20), 0.6 * pit); o.h -= 0.0009 * pit; o.ao *= 1.0 - 0.4 * pit;
            let sand = fb(s.p * 620.0, 2, 13); o.col = tint(o.col, 0.22 * (sand - 0.5)); o.h += 0.00016 * (sand - 0.5)
        }).light(0.7).fall(0x6E4636, 0.0, top, 0.20).chip(0xDE9A78, 0.95, 0.0, 0.40, 26).dirt(0x3A2820, 0.8),
        0xD9CDB4 => Look::new(0xCFC2A8, 0.95, 0.0).mottle(0.30, 0.012, 3).grain(0.0016, 1.6, 5).light(0.6).dirt(0x5E503E, 0.8),
        0x2F6463 => plate(enamel(0x3A7F82, 0x234E52, 0.0, top)),
        0x4F5F6C => plate(enamel(0x53646F, 0x303C45, 0.0, top)),
        0xEE6345 => enamel(0xD9583C, 0x96381F, 0.0, top).chip(if p.mat == Mat::WoodPainted { 0xC79A68 } else { 0x53585B }, 0.55, 0.3, 0.44, 24).dirt(0x2E1710, 0.9),
        0xE9DDC3 => enamel(0xE2D7BE, 0xA8977A, 0.0, top).chip(0x53585B, 0.50, 0.7, 0.50, 21).dirt(0x3A2E20, 0.8),
        0xB98322 => enamel(0xCC9434, 0x8A6020, -0.060, 0.030).grain(0.0012, 1.2, 3).chip(0x4C5053, 0.50, 0.7, 0.44, 21).strike(0x4C5053, 0.50, 0.7, 0.36, 22).dirt(0x2A1C0E, 0.95),
        0x42464B => parkerised(0.0, top).chip(0x7E8285, 0.40, 1.0, 0.52, 25),
        0x7C8387 => steel_grey(0.0, top).with(|_, o| o.col *= 1.22).with(|s, o| rust(s, o, 0.5)),
        0xB08A4A => brass(),
        0xCDBB92 => rope(0xB9A67C, 0x4E3D26).with(|s, o| strand(s, o, s.q.y, 0.0, 0.0085)).dirt(0x2A2116, 0.8),
        0xFFB03A => Look::new(0xFFB03A, 0.25, 0.0),
        _ if p.mat == Mat::Rubber => pad(),
        _ => other(p),
    }
}
/// Painted ship's plate that has lain outside: chips that rust, runs below them.
fn plate(l: Look<'static>) -> Look<'static> { l.grain(0.0016, 0.8, 3).with(|s, o| rust(s, o, 1.0)).chip(0x53585B, 0.50, 0.7, 0.44, 21).strike(0x5B4032, 0.75, 0.1, 0.34, 22).dirt(0x241C14, 0.9) }
fn rust(s: &Surf, o: &mut Px, k: f32) { let n = fb(s.p * 26.0, 4, 61); let e = smoothstep(0.62, 0.78, n * 0.75 + 0.35 * saturate(s.edge) + 0.18 * (1.0 - s.ao)) * k; let c = fb(s.p * 190.0, 3, 62); o.col = o.col.lerp(hex(0x7A4526).lerp(hex(0x4A2A1A), c), 0.75 * e); o.rough = lerp(o.rough, 0.92, e); o.metal *= 1.0 - 0.8 * e; o.h += 0.00012 * e * (c - 0.3) }
