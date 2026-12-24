//! The launch pad folded, for carrying and as loot: the deck closed like a book around the air cushion with half of the target on each cover, the bottles on
//! top beside the handle, the ranging pole in two lengths on one edge. Colours and proportions of launch_pad.rs.
//! Held like the first-aid case: right palm on the handle, which runs along X; one cover looks to -Z. 0.51 x 0.47 x 0.15 m.
use crate::launch_pad::{only, plate_ring, sleeve};
use crate::style::*;
use crate::tk::*;
use crate::Built;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI};
const DECK: Pt = pt(Mat::MetalPainted, 0x2F6463, 0.45); const IRON: Pt = pt(Mat::GunMetal, 0x42464B, 0.30); const CANVAS: Pt = pt(Mat::Fabric, 0xDCCFB2, 0.24);
const CORAL_P: Pt = pt(Mat::MetalPainted, 0xEE6345, 0.34); const CREAM: Pt = pt(Mat::MetalPainted, 0xE9DDC3, 0.40);
/// Upper edge of the covers, their fold at the bottom, half their height and length, and how far their outer faces are from the middle.
const TOP: f32 = -0.128; const FOLD: f32 = -0.444; const H: f32 = (TOP - FOLD) * 0.5; const L: f32 = 0.240; const FACE: f32 = 0.066;

pub fn build() -> Built { (asm().done(0.30, 0.06, false), vec![]) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`). Built with the covers facing +-X and the pole in front, then turned.
pub fn asm() -> Asm {
    let mut a = Asm::default();
    for side in [1.0f32, -1.0] { cover(&mut a, side); bottle(&mut a, side); }
    middle(&mut a); handle(&mut a); pole(&mut a);
    Asm(a.0.ry(FRAC_PI_2))
}

/// Stands a plan-view drawing up at `out` from the middle: its x runs down the pack (0 = half height), its forward stays forward, its top looks outwards.
fn onto(side: f32, out: f32, m: MeshData) -> MeshData { m.rz(-FRAC_PI_2).at(vec3(out, (TOP + FOLD) * 0.5, 0.0)).scaled(vec3(side, 1.0, 1.0)) }
/// Outline of a cover, smaller by `d`, with the clipped corner of the open deck.
fn outline(d: f32) -> Vec<Vec2> { let (h, l, c) = (H - d, L - d, 0.070); rnd(&[(-h, -l, 0.016), (h, -l, 0.006), (h, l, 0.006), (-h + c, l, 0.0), (-h, l - c, 0.0)], 3) }
/// Piece of a ring round the middle of the target, which lies on the fold.
fn sector(r0: f32, r1: f32, mid: f32, half: f32, n: u32) -> Vec<Vec2> {
    let p = |r: f32, i: u32| { let t = mid - half + 2.0 * half * i as f32 / n as f32; vec2(H + t.cos() * r, t.sin() * r) };
    let mut o: Vec<Vec2> = (0..=n).map(|i| p(r1, i)).collect(); if r0 > 0.0 { o.extend((0..=n).rev().map(|i| p(r0, i))) } o
}
fn cover(a: &mut Asm, side: f32) {
    let mut on = |out: f32, m: MeshData, p: Pt| { a.add(onto(side, out, m).pt(p)); };
    let top = |m: MeshData| only(m, |y| y > -0.99); let bar = |x: f32, z: f32, w: f32, l: f32| top(deck(&rnd(&[(x - w * 0.5, -z - l * 0.5, 0.0), (x + w * 0.5, -z - l * 0.5, 0.0), (x + w * 0.5, -z + l * 0.5, 0.0), (x - w * 0.5, -z + l * 0.5, 0.0)], 1), &[], 0.006, 0.0));
    on(FACE - 0.008, top(deck(&outline(0.0), &[], 0.016, 0.004)), DECK); on(FACE - 0.008, only(deck(&outline(0.0), &[outline(0.024)], 0.016, 0.004), |y| y < -0.99), DECK);
    on(FACE, top(deck(&sector(0.0, 0.138, PI, FRAC_PI_2, 20), &[], 0.006, 0.0)), INK);
    for q in [0.75, 1.25] { on(FACE + 0.003, top(deck(&sector(0.090, 0.124, PI * q, FRAC_PI_2 * 0.5 - 0.13, 7), &[], 0.006, 0.0)), CREAM); }
    on(FACE + 0.003, top(deck(&sector(0.0, 0.053, PI, FRAC_PI_2, 12), &[], 0.006, 0.0)), CREAM); on(FACE + 0.006, top(deck(&sector(0.0, 0.020, PI, FRAC_PI_2, 7), &[], 0.006, 0.0)), CORAL_P);
    on(FACE + 0.002, bar(H - 0.172, 0.0, 0.050, 0.016), CREAM);
    // non-slip ribs in the square corner, rivets
    for i in 0..4 { let l = 0.068 - 0.012 * i as f32; on(FACE + 0.001, bar(0.024 + 0.015 * i as f32 - H, L - 0.022 - l * 0.5, 0.006, l), IRON); }
    for (x, z) in [(0.014 - H, -0.150), (0.098 - H, 0.018 - L), (H - 0.014, 0.014 - L), (H - 0.014, L - 0.014)] { on(FACE, turn(&[(0.0, 0.0), (0.0075, 0.0), (0.0065, 0.003), (0.0, 0.004)], 0.0, 6).at(vec3(x, 0.0, z)), IRON); }
}
/// Air cushion pressed flat between the covers, hinge along the fold, two webbing straps with buckles.
fn middle(a: &mut Asm) {
    a.add(onto(1.0, 0.0, only(deck(&outline(0.018), &[], 0.098, 0.0), |y| y.abs() < 0.99)).pt(RUBBER)); for x in [-0.033, 0.0, 0.033] { a.add(onto(1.0, x, plate_ring(&outline(0.007), outline(0.024), 0.029, 0.010, true, true)).pt(CANVAS)); }
    a.add(block(0.112, 0.008, 0.440, 0.002).at(vec3(0.0, FOLD - 0.004, 0.0)).pt(IRON)); for x in [-0.056, 0.056] { a.add(rod(0.0085, 0.440, 0.001, 10).fwd().at(vec3(x, FOLD - 0.004, 0.220)).pt(IRON)); }
    let frame = |x: f32, y0: f32, y1: f32, r: f32| rnd(&[(-x, y0, r), (x, y0, r), (x, y1, r), (-x, y1, r)], 3);
    for z in [-0.156, 0.156] {
        a.add(slab(&frame(0.0725, FOLD - 0.017, TOP + 0.006, 0.009), &[frame(0.0690, FOLD - 0.0135, TOP + 0.0025, 0.006)], 0.022, 0.0).at(vec3(0.0, 0.0, z)).pt(CANVAS));
        for x in [-0.0735, 0.0735] { a.add(block(0.007, 0.030, 0.030, 0.002).at(vec3(x, TOP - 0.072, z)).pt(IRON)); a.add(block(0.004, 0.012, 0.018, 0.001).at(vec3(x * 1.055, TOP - 0.072, z)).pt(CORAL_P)); }
    }
}
/// Compressed-air bottle on top, its 3:1:1 band, two clamps and the valve in front.
fn bottle(a: &mut Asm, side: f32) {
    let len = 0.330; let b = |m: MeshData| m.fwd().at(vec3(side * 0.042, -0.094, 0.170)); let band = |y: f32, h: f32, r: f32| sleeve(0.0285, r, h, 14).at(Vec3::Y * y);
    a.add(b(turn(&[(0.0, 0.0), (0.014, 0.002), (0.025, 0.009), (0.030, 0.024), (0.030, len - 0.034), (0.026, len - 0.018), (0.014, len - 0.008), (0.012, len), (0.0, len)], 0.0, 14)).pt(CREAM));
    for (y, h, p, r) in [(0.120, 0.054, CORAL_P, 0.0310), (0.156, 0.018, CREAM, 0.0307), (0.174, 0.018, INK, 0.0311)] { a.add(b(band(y, h - 0.0008, r)).pt(p)); }
    for y in [0.062, 0.262] { a.add(b(band(y, 0.016, 0.0330)).pt(IRON)); a.add(block(0.040, 0.020, 0.022, 0.002).at(vec3(side * 0.042, -0.122, 0.170 - y)).pt(IRON)); }
    a.add(b(rod(0.013, 0.014, 0.0, 10).at(Vec3::Y * (len - 0.002))).pt(IRON)); a.add(turn(&[(0.0, 0.0), (0.012, 0.0), (0.013, 0.004), (0.012, 0.008), (0.0, 0.008)], 0.0, 8).at(vec3(side * 0.042, -0.082, -0.166)).pt(CORAL_P));
    a.add(cable(&[vec3(side * 0.042, -0.094, -0.172), vec3(side * 0.040, -0.104, -0.196), vec3(side * 0.034, -0.140, -0.206), vec3(side * 0.026, -0.180, -0.196)], 0.006, 5).pt(RUBBER));
}
fn handle(a: &mut Asm) {
    a.add(block(0.030, 0.008, 0.180, 0.002).at(vec3(0.0, TOP + 0.003, 0.0)).pt(IRON)); for z in [-0.066, 0.066] { a.add(block(0.017, 0.142, 0.024, 0.004).at(vec3(0.0, -0.058, z)).pt(IRON)); }
    a.add(turn(&[(0.0, -0.056), (0.0135, -0.056), (0.0155, -0.040), (0.0165, 0.0), (0.0155, 0.040), (0.0135, 0.056), (0.0, 0.056)], 0.0, 12).fwd().pt(RUBBER)); for z in [-0.0535, 0.0535] { a.add(sleeve(0.0100, 0.0175, 0.007, 12).fwd().at(vec3(0.0, 0.0, z)).pt(CORAL_P)); }
}
/// Ranging pole taken apart: two lengths in clips on the front edge, below the clipped corner.
fn pole(a: &mut Asm) {
    for x in [-0.019, 0.019] { let mut y = FOLD + 0.022; for (h, p, r) in [(0.102, CORAL_P, 0.0100), (0.034, CREAM, 0.0097), (0.034, INK, 0.0103)] { a.add(rod(r, h - 0.0006, 0.0, 8).at(vec3(x, y, -L - 0.012)).pt(p)); y += h; } a.add(turn(&[(0.0, 0.0), (0.0125, 0.0), (0.0125, 0.010), (0.0, 0.015)], 0.0, 8).at(vec3(x, y, -L - 0.012)).pt(IRON)); }
    for y in [FOLD + 0.050, FOLD + 0.146] { a.add(block(0.068, 0.013, 0.030, 0.003).at(vec3(0.0, y, -L - 0.008)).pt(IRON)); }
}
#[cfg(test)]
mod tests { use super::*; #[test] fn launch_pad_folded_size() { let (m, _) = build(); let (a, b) = m.bounds(); println!("launch_pad_folded {} tris {a:?} {b:?}", m.tris()); assert!((2_000..=6_000).contains(&m.tris()), "{} triangles", m.tris()); assert!((b - a).x < 0.53 && (b - a).y < 0.50 && (b - a).z < 0.16); } }
