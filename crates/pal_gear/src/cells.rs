//! Charge cells, the shield items: hexagonal plates that glow between two bakelite caps, held together by zinc bars. The small one fills a fist, the
//! large one is a twin pack with a handle behind it. Origin in the palm; the outer sizes belong to the healing animation (pal_character `use_hands`).
use crate::aid::{CORAL, CREAM, IRON, ZINC};
use crate::style::{RUBBER, VOID};
use crate::tk::*;
use crate::Built;
use pal_core::mesh::tube;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const BAKELITE: Pt = pt(Mat::Plastic, 0x5A3448, 0.24);
pub const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.40);
/// The light of a plate. Its painted colour rises from deep to pale, see bake/cells.rs.
pub const PLATE: Pt = pt(Mat::Emissive, 0x35D6E8, 0.0).glow(30);

/// Hexagonal disc standing on y = 0, corners rounded by `round`.
fn hex(r: f32, h: f32, bevel: f32, round: f32) -> MeshData { let p: Vec<(f32, f32, f32)> = ngon(0.0, 0.0, r, 6, 0.5).iter().map(|q| (q.x, q.y, round)).collect(); deck(&if round > 0.0 { rnd(&p, 2) } else { pts(&p.iter().map(|q| (q.0, q.1)).collect::<Vec<_>>()) }, &[], h, bevel).at(Vec3::Y * h * 0.5) }
/// `n` plates of radius `r`, `p` apart, on a dark core.
fn stack(a: &mut Asm, at: Vec3, r: f32, p: f32, n: u32) { a.add(hex(r * 0.78, p * n as f32, 0.0, 0.0).at(at).pt(VOID)); for i in 0..n { a.add(hex(r, p * 0.68, p * 0.13, 0.0).at(at + Vec3::Y * p * (i as f32 + 0.16)).pt(PLATE)); } }
/// Hexagon nut with a domed stud through it, on y = 0.
fn nut(r: f32) -> MeshData { hex(r, r * 0.80, r * 0.14, 0.0).pt(IRON).with(turn(&[(0.0, 0.0), (r * 0.55, 0.0), (r * 0.55, r * 1.20), (r * 0.40, r * 1.40), (0.0, r * 1.45)], 0.0, 10).pt(BRASS)) }
/// Ribbed ceramic insulator with a brass screw on top, on y = 0, `h` high.
fn insulator(r: f32, h: f32) -> MeshData { let y = |k: f32| h * k; turn(&[(0.0, 0.0), (r, 0.0), (r, y(0.16)), (r * 0.66, y(0.26)), (r * 0.90, y(0.36)), (r * 0.90, y(0.50)), (r * 0.60, y(0.60)), (r * 0.60, y(0.74)), (0.0, y(0.74))], r * 0.06, 16).pt(CREAM).with(turn(&[(0.0, y(0.70)), (r * 0.44, y(0.70)), (r * 0.44, y(0.90)), (r * 0.30, h), (0.0, h)], r * 0.05, 12).pt(BRASS)) }
/// Zinc guard bar in (across, up): feet at both ends, a waist between them; `w` half width of a foot.
fn bar(y0: f32, y1: f32, w: f32, t: f32) -> MeshData { let n = w * 0.52; let k = (y1 - y0) * 0.13; slab(&rnd(&[(-w, y0, 0.0020), (w, y0, 0.0020), (w, y0 + k * 0.7, 0.0030), (n, y0 + k * 1.5, 0.0040), (n, y1 - k * 1.5, 0.0040), (w, y1 - k * 0.7, 0.0030), (w, y1, 0.0020), (-w, y1, 0.0020), (-w, y1 - k * 0.7, 0.0030), (-n, y1 - k * 1.5, 0.0040), (-n, y0 + k * 1.5, 0.0040), (-w, y0 + k * 0.7, 0.0030)], 2), &[], t, t * 0.22) }
fn bolt(r: f32) -> MeshData { turn(&[(0.0, 0.0), (r, 0.0), (r * 0.86, r * 0.52), (r * 0.50, r * 0.66), (0.0, r * 0.66)], 0.0, 10) }

pub fn small() -> Built { (small_asm().done(0.05, 0.035, false), vec![]) }
pub fn small_asm() -> Asm {
    let mut a = Asm::default(); stack(&mut a, vec3(0.0, -0.0350, 0.0), 0.0345, 0.0172, 4);
    // caps in two steps with a zinc washer towards the plates; the lower one stands on rubber, the upper one wears the coral ring
    for up in [false, true] { let f = |m: MeshData| if up { m } else { m.rx(PI) }; let y = if up { 0.0340 } else { 0.0350 };
        a.add(f(hex(0.0410, 0.0030, 0.0008, 0.0040).at(Vec3::Y * y)).pt(ZINC)); a.add(f(hex(0.0455, 0.0110, 0.0028, 0.0060).at(Vec3::Y * (y + 0.0026))).pt(BAKELITE)); a.add(f(hex(0.0385, 0.0060, 0.0022, 0.0060).at(Vec3::Y * (y + 0.0130))).pt(BAKELITE)); }
    a.add(hex(0.0466, 0.0040, 0.0010, 0.0062).at(vec3(0.0, 0.0395, 0.0)).pt(CORAL)); a.add(hex(0.0340, 0.0060, 0.0018, 0.0060).at(vec3(0.0, -0.0590, 0.0)).pt(RUBBER));
    // three bars on every other flat, each on two bolts
    for i in 0..3 { let t = i as f32 / 3.0 * TAU + FRAC_PI_2; a.add(bar(-0.0480, 0.0465, 0.0082, 0.0042).at(Vec3::Z * 0.0412).ry(t).pt(ZINC)); for y in [-0.0425f32, 0.0410] { a.add(bolt(0.0040).rx(FRAC_PI_2).at(vec3(0.0, y, 0.0431)).ry(t).pt(IRON)); } }
    // terminals of unequal kind, so nobody holds it the wrong way round, joined by a short lead
    a.add(insulator(0.0115, 0.0210).at(vec3(-0.0170, 0.0515, 0.0)).ry(0.35)); a.add(nut(0.0095).at(vec3(0.0170, 0.0520, 0.0)).ry(0.35));
    a.add(tube(&spline(&[vec3(-0.0170, 0.0700, 0.0), vec3(-0.0120, 0.0765, 0.0030), vec3(0.0, 0.0790, 0.0060), vec3(0.0120, 0.0750, 0.0050), vec3(0.0170, 0.0640, 0.0)], 3), &[0.0026], 8).ry(0.35).pt(RUBBER));
    a
}
pub fn small_lods() -> Vec<(MeshData, f32)> { let m = small().0; vec![(m.clone(), 9.0), (reduce(&m, 0.0070, 0.0006), 28.0), (reduce(&m, 0.0180, 0.0016), 60.0)] }

/// Depth of the stacks in front of the handle.
const Z: f32 = -0.0620;
pub fn big() -> Built { (big_asm().done(0.12, 0.045, false), vec![]) }
pub fn big_asm() -> Asm {
    let mut a = Asm::default();
    // plan of the caps: a long hexagon round both stacks, grown by `g`
    let plan = |g: f32| rnd(&[(-0.0560 - g, 0.0160 - g, 0.0080), (0.0560 + g, 0.0160 - g, 0.0080), (0.0830 + g, 0.0620, 0.0090), (0.0560 + g, 0.1080 + g, 0.0080), (-0.0560 - g, 0.1080 + g, 0.0080), (-0.0830 - g, 0.0620, 0.0090)], 2); let disc = |g: f32, h: f32, b: f32, y: f32| deck(&plan(g), &[], h, b).at(Vec3::Y * y);
    for x in [-0.0360f32, 0.0360] { stack(&mut a, vec3(x, -0.0890, Z), 0.0320, 0.0218, 8); }
    a.add(disc(0.0, 0.0220, 0.0050, -0.1010).pt(BAKELITE)); a.add(disc(-0.0090, 0.0080, 0.0026, -0.1140).pt(BAKELITE)); a.add(disc(-0.0120, 0.0060, 0.0018, -0.1200).pt(RUBBER)); a.add(disc(-0.0060, 0.0040, 0.0010, -0.0885).pt(ZINC));
    a.add(disc(0.0, 0.0200, 0.0050, 0.0960).pt(BAKELITE)); a.add(disc(-0.0090, 0.0080, 0.0026, 0.1080).pt(BAKELITE)); a.add(disc(-0.0060, 0.0040, 0.0010, 0.0850).pt(ZINC)); a.add(disc(0.0012, 0.0050, 0.0012, 0.0960).pt(CORAL));
    // waist strap that keeps the stacks together
    a.add(deck(&plan(0.0006), &[plan(-0.0045)], 0.0150, 0.0014).at(Vec3::Y * -0.0020).pt(ZINC));
    for (x, z, t) in [(0.0820f32, Z, FRAC_PI_2), (-0.0820, Z, -FRAC_PI_2), (0.0, -0.1090, PI)] { let g = |m: MeshData| m.ry(t).at(vec3(x, 0.0, z)); a.add(g(bar(-0.1080, 0.1030, 0.0110, 0.0060)).pt(ZINC)); for y in [-0.1010f32, 0.0960] { a.add(g(bolt(0.0052).rx(FRAC_PI_2).at(vec3(0.0, y, 0.0030))).pt(IRON)); } }
    // handle through the palm, on two cast brackets
    a.add(grip(&[(vec3(0.0, -0.0780, 0.0), 0.0120, 0.0140), (vec3(0.0, -0.0450, 0.0), 0.0142, 0.0165), (vec3(0.0, 0.0, 0.0), 0.0154, 0.0180), (vec3(0.0, 0.0450, 0.0), 0.0142, 0.0165), (vec3(0.0, 0.0760, 0.0), 0.0120, 0.0140)], Vec3::Z, 2.6, 16).pt(RUBBER)); for i in 0..6 { a.add(block(0.0240, 0.0052, 0.0052, 0.0014).at(vec3(0.0, -0.0430 + 0.0172 * i as f32, 0.0168)).pt(RUBBER)); }
    for (y, s) in [(-0.0890f32, 1.0f32), (0.0860, -1.0)] { a.add(plate(&rnd(&[(-0.0180, y - 0.0100, 0.0080), (0.0300, y - 0.0100, 0.0), (0.0300, y + 0.0100, 0.0), (0.0120, y + 0.0100 * (1.0 + 0.6 * s.max(0.0)), 0.0040), (-0.0180, y + 0.0100, 0.0080)], 3), &[], 0.0300, 0.0036).pt(IRON)); a.add(rod(0.0048, 0.0340, 0.0010, 10).right().at(vec3(-0.0170, y, -0.0020)).pt(ZINC)); }
    // terminals with their looped lead
    for x in [-0.0400f32, 0.0400] { a.add(insulator(0.0160, 0.0300).at(vec3(x, 0.1115, Z))); }
    a.add(tube(&spline(&[vec3(-0.0400, 0.1370, Z), vec3(-0.0230, 0.1420, Z + 0.0140), vec3(0.0, 0.1340, Z + 0.0230), vec3(0.0230, 0.1420, Z + 0.0140), vec3(0.0400, 0.1370, Z)], 4), &[0.0046], 8).pt(CORAL));
    a
}
pub fn big_lods() -> Vec<(MeshData, f32)> { let m = big().0; vec![(m.clone(), 12.0), (reduce(&m, 0.0100, 0.0008), 35.0), (reduce(&m, 0.0260, 0.0022), 70.0)] }

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn cell_sizes() { for (n, m) in [("shield_small", small().0), ("shield_big", big().0)] { let (a, b) = m.bounds(); println!("{n} {} tris {a:?} {b:?}", m.tris()); assert!((2_000..=6_000).contains(&m.tris()), "{n} {}", m.tris()); } }
}
