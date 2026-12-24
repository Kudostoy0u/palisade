//! Launch pad, our own design: a deck on an air cushion between two compressed-air bottles, all on a steel base with one clipped corner. On the deck a
//! surveyor's target (broken cream ring, disc, four ticks) that can be read from the air. Origin bottom centre, 1.6 x 1.6 m, deck 0.2 m high, pole 1.2 m.
use crate::style::*;
use crate::tk::*;
use crate::Built;
use pal_core::*;
use std::f32::consts::FRAC_PI_2;
const DECK: Pt = pt(Mat::MetalPainted, 0x2F6463, 0.45); const IRON: Pt = pt(Mat::GunMetal, 0x42464B, 0.30); const CANVAS: Pt = pt(Mat::Fabric, 0xDCCFB2, 0.24);
const CORAL_P: Pt = pt(Mat::MetalPainted, 0xEE6345, 0.34); const CREAM: Pt = pt(Mat::MetalPainted, 0xE9DDC3, 0.40);
fn at(m: MeshData, x: f32, y: f32, z: f32) -> MeshData { m.at(vec3(x, y, z)) }
/// Band around a tube: no inner face, centred on y = 0.
pub(crate) fn sleeve(ri: f32, ro: f32, h: f32, n: u32) -> MeshData { turn(&[(ri, -h * 0.5), (ro, -h * 0.5), (ro, h * 0.5), (ri, h * 0.5)], 0.0, n) }
/// Own chain: target, bottles and pole keep their form at every step.
pub fn lods() -> Vec<(MeshData, f32)> { let m = build().0; vec![(m.clone(), 16.0), (reduce(&m, 0.050, 0.0016), 45.0), (reduce(&make(0.011).0, 0.120, 0.0035), 180.0)] }
/// Rectangle with rounded corners and one clipped one (+x, -z).
fn plan(w: f32, d: f32, r: f32, cut: f32) -> Vec<Vec2> { let (a, b) = (w * 0.5, d * 0.5); rnd(&[(-a, -b, r), (a, -b, r), (a, b - cut, 0.0), (a - cut, b, 0.0), (-a, b, r)], 4) }
fn sector(r0: f32, r1: f32, mid: f32, half: f32, n: u32) -> Vec<Vec2> { let p = |r: f32, t: f32| vec2(t.cos() * r, t.sin() * r); let mut o: Vec<Vec2> = (0..=n).map(|i| p(r1, mid - half + 2.0 * half * i as f32 / n as f32)).collect(); o.extend((0..=n).rev().map(|i| p(r0, mid - half + 2.0 * half * i as f32 / n as f32))); o }
pub fn build() -> Built { make(0.0) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm { all(0.0) }
/// Only the faces whose upward normal passes `f`: what lies under other parts would cost most of the texture.
pub(crate) fn only(mut m: MeshData, f: impl Fn(f32) -> bool) -> MeshData { let v = |i: u32| m.verts[i as usize].p(); let idx = m.idx.chunks(3).filter(|t| f((v(t[1]) - v(t[0])).cross(v(t[2]) - v(t[0])).normalize_or_zero().y)).flatten().copied().collect(); m.idx = idx; m.compact() }
fn no_floor(m: MeshData) -> MeshData { only(m, |y| y > -0.99) }
/// Plate `o` with rim and, where `top` or `low` asks for it, a face that is open in the middle (`hole`), where something covers it.
pub(crate) fn plate_ring(o: &[Vec2], hole: Vec<Vec2>, thick: f32, bevel: f32, top: bool, low: bool) -> MeshData { let mut m = only(deck(o, &[], thick, bevel), |y| y.abs() < 0.99); m.append(&only(deck(o, &[hole], thick, bevel), |y| (top && y > 0.99) || (low && y < -0.99))); m }
/// `proud`: extra height of the bottles' bands, for the farthest level only: more than its error, or the bottle breaks through.
fn make(proud: f32) -> Built { (all(proud).done(9.0, 0.20, true), vec![Shape::boxy(vec3(0.0, 0.083, 0.0), vec3(1.56, 0.166, 1.56))]) }
fn all(proud: f32) -> Asm {
    let mut a = Asm::default(); let core = || plan(1.06, 1.36, 0.08, 0.30);
    a.add(at(plate_ring(&plan(1.36, 1.60, 0.06, 0.24), core(), 0.028, 0.008, true, false), 0.0, 0.014, 0.0).pt(IRON));
    // air cushion: three canvas folds with a dark band in each valley, seen under the edge of the deck
    a.add(at(only(deck(&plan(1.09, 1.39, 0.08, 0.30), &[], 0.108, 0.0), |y| y.abs() < 0.99), 0.0, 0.082, 0.0).pt(RUBBER)); for i in 0..3 { a.add(at(plate_ring(&plan(1.15, 1.45, 0.10, 0.31), core(), 0.030, 0.0100, true, true), 0.0, 0.046 + 0.036 * i as f32, 0.0).pt(CANVAS)); }
    // deck with its dark field, target and edge treads
    let o = plan(1.20, 1.50, 0.05, 0.34); a.add(at(plate_ring(&o, ngon(0.0, 0.0, 0.486, 20, 0.0), 0.030, 0.008, true, false), 0.0, 0.151, 0.0).pt(DECK)); a.add(at(only(deck(&o, &[core()], 0.030, 0.008), |y| y < -0.99), 0.0, 0.151, 0.0).pt(DECK)); a.add(at(no_floor(rod(0.500, 0.010, 0.0, 40)), 0.0, 0.163, 0.0).pt(INK));
    for i in 0..4 { let t = (i as f32 + 0.5) * FRAC_PI_2; a.add(at(no_floor(deck(&sector(0.330, 0.450, t, FRAC_PI_2 * 0.5 - 0.16, 8), &[], 0.012, 0.0)), 0.0, 0.177, 0.0).pt(CREAM)); }
    a.add(at(no_floor(turn(&[(0.0, 0.0), (0.190, 0.0), (0.190, 0.008), (0.180, 0.012), (0.0, 0.012)], 0.0, 30)), 0.0, 0.171, 0.0).pt(CREAM)); a.add(at(no_floor(turn(&[(0.0, 0.0), (0.070, 0.0), (0.066, 0.010), (0.0, 0.013)], 0.0, 18)), 0.0, 0.182, 0.0).pt(CORAL_P));
    for i in 0..4 { let t = i as f32 * FRAC_PI_2; let l = if i % 2 == 0 { 0.190 } else { 0.130 }; let c = if i % 2 == 0 { 0.620 } else { 0.505 }; let m = if i % 2 == 0 { block(0.060, 0.012, l, 0.0) } else { block(0.060, 0.012, l * 0.9, 0.0) }; a.add(no_floor(m).at(vec3(0.0, 0.170, c)).ry(t).pt(CREAM)); }
    // non-slip ribs in the four corners of the deck
    for (sx, sz) in [(1.0f32, 1.0f32), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)] { for i in 0..4 { let clipped = sx > 0.0 && sz < 0.0; if clipped { continue } let l = 0.20 - 0.035 * i as f32; let x = sx * (0.54 - 0.5 * l - if clipped { 0.07 } else { 0.0 }); let z = sz * (0.700 - 0.045 * i as f32 - if clipped { 0.055 } else { 0.0 }); a.add(at(no_floor(block(l - if clipped { 0.03 } else { 0.0 }, 0.010, 0.018, 0.0)), x, 0.170, z).pt(IRON)); } }
    for (x, z) in [(-0.56, -0.71), (-0.56, 0.71), (0.56, 0.71), (0.0, 0.725), (0.0, -0.725), (0.56, 0.0), (-0.56, 0.0)] { a.add(at(turn(&[(0.0, 0.0), (0.018, 0.0), (0.016, 0.007), (0.0, 0.009)], 0.0, 7), x, 0.165, z).pt(IRON)); }
    // two air bottles in cradles, 3:1:1 ranging band, valve and hose
    for s in [1.0f32, -1.0] {
        let len = if s > 0.0 { 0.96 } else { 1.12 }; let z0 = if s > 0.0 { 0.66 } else { 0.64 }; let b = |m: MeshData| m.rx(-FRAC_PI_2).at(vec3(s * 0.708, 0.112, z0));
        a.add(b(turn(&[(0.0, 0.0), (0.030, 0.004), (0.054, 0.018), (0.068, 0.046), (0.070, 0.070), (0.070, len - 0.080), (0.064, len - 0.046), (0.044, len - 0.022), (0.026, len - 0.014), (0.024, len), (0.0, len)], 0.0, 20)).pt(CREAM));
        // each band has its own radius, or the detail chain would weld them and smear the colours
        for (y, h, p, r) in [(0.36, 0.150, CORAL_P, 0.0718), (0.46, 0.049, CREAM, 0.0714), (0.51, 0.050, INK, 0.0720)] { a.add(b(sleeve(0.0690, r + proud, h, 20).at(Vec3::Y * y)).pt(p)); }
        for y in [0.16, len - 0.18] { a.add(b(sleeve(0.0690, 0.0752 + proud, 0.036, 20).at(Vec3::Y * y)).pt(IRON)); a.add(at(block(0.200, 0.048, 0.070, 0.006), s * 0.680, 0.030, z0 - y).pt(IRON)); }
        let v = z0 - len; a.add(b(rod(0.030, 0.034, 0.0, 10).at(Vec3::Y * (len - 0.004))).pt(IRON)); a.add(at(turn(&[(0.0, 0.0), (0.030, 0.0), (0.032, 0.007), (0.030, 0.014), (0.0, 0.014)], 0.0, 8), s * 0.708, 0.140, v - 0.012).pt(CORAL_P));
        a.add(cable(&[vec3(s * 0.700, 0.112, v - 0.024), vec3(s * 0.690, 0.105, v - 0.070), vec3(s * 0.620, 0.090, v - 0.085), vec3(s * 0.560, 0.080, v - 0.030), vec3(s * 0.500, 0.080, v + 0.020)], 0.014, 6).pt(RUBBER));
    }
    // rivets on the base, rope handles front and back
    for i in 0..5 { for s in [1.0, -1.0] { let x = -0.60 + 0.30 * i as f32; if !(s < 0.0 && i == 4) { a.add(at(turn(&[(0.0, 0.0), (0.016, 0.0), (0.013, 0.007), (0.0, 0.009)], 0.0, 6), x, 0.0275, s * 0.772).pt(IRON)); } } }
    for s in [1.0, -1.0] { for x in [-0.12, 0.12] { a.add(at(block(0.040, 0.026, 0.026, 0.0), x, 0.041, s * 0.768).pt(IRON)); } a.add(cable(&[vec3(-0.12, 0.046, s * 0.770), vec3(-0.06, 0.060, s * 0.782), vec3(0.06, 0.060, s * 0.782), vec3(0.12, 0.046, s * 0.770)], 0.011, 6).pt(pt(Mat::Knit, 0xE8D3A4, 0.2))); }
    // springy ranging pole on the clipped corner, 3:1:1 bands, no collider: it marks the pad for people on foot
    let (px, pz) = (0.500, -0.620); a.add(at(turn(&[(0.0, 0.0), (0.040, 0.0), (0.036, 0.012), (0.018, 0.018), (0.0, 0.018)], 0.0, 12), px, 0.026, pz).pt(IRON)); for i in 0..5 { a.add(sleeve(0.0100, 0.0200, 0.0080, 9).rx(0.16).at(vec3(px, 0.052 + 0.0125 * i as f32, pz)).pt(IRON)); } a.add(at(rod(0.0090, 0.150, 0.0, 8), px, 0.030, pz).pt(IRON));
    // a hair between the bands: end caps that share their centre point count as one piece and get one colour (`guns::paint_parts`)
    let mut y = 0.115; for _ in 0..2 { for (h, p, r) in [(0.324, CORAL_P, 0.0120), (0.108, CREAM, 0.0116), (0.108, INK, 0.0124)] { a.add(at(rod(r, h - 0.0006, 0.0, 8), px, y, pz).pt(p)); y += h; } } a.add(at(turn(&[(0.0, 0.0), (0.016, 0.0), (0.016, 0.020), (0.0, 0.028)], 0.0, 10), px, y, pz).pt(IRON));
    a
}
#[cfg(test)]
mod tests { use super::*; #[test] fn launch_pad_size() { let (m, s) = build(); let (a, b) = m.bounds(); println!("launch_pad {} tris {a:?} {b:?}", m.tris()); assert!((3_000..=6_000).contains(&m.tris())); assert!(a.y.abs() < 0.002 && b.y < 1.25 && (b - a).x < 1.61 && (b - a).z < 1.61); assert_eq!(s.len(), 1); } }
