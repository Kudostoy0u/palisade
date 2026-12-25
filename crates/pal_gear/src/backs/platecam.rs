//! PLATE CAMERA: a surveyor's wooden field camera, bellows half out, lens looking backwards, the focusing cloth thrown over the top. Trig's colours: survey
//! steel, sand, one ink edge. Glass plates in a case on the right, the short tripod slung below. The lens cap dangles on its cord.
use super::*;
use crate::gliders::common::{cloth, grid};
use pal_core::mesh::tube;
use std::f32::consts::FRAC_PI_2;
pub const BACK: Back = Back { name: "platecam", title: "Plate Camera", line: "Please hold still. For about a minute.", whole: "gear/back_platecam", pieces: &["gear/back_platecam_camera", "gear/back_platecam_cap"], build, pose };

pub const WOOD: Pt = pt(Mat::WoodPainted, 0x9A5E38, 0.22); pub const INK: Pt = pt(Mat::WoodPainted, 0x2A3966, 0.22); pub const BELLOWS: Pt = pt(Mat::Leather, 0x5A6672, 0.20); pub const BRASS: Pt = pt(Mat::MetalBare, 0xB98D45, 0.24); pub const STEEL: Pt = pt(Mat::GunMetal, 0x67717C, 0.24);
pub const GLASS: Pt = pt(Mat::Plastic, 0x1B222C, 0.0); pub const CLOTH: Pt = pt(Mat::Fabric, 0x2B3140, 0.0); pub const SAND: Pt = pt(Mat::Fabric, 0xD5B47E, 0.0); pub const CASE: Pt = pt(Mat::Leather, 0xC29A62, 0.20); pub const PAD: Pt = pt(Mat::Fabric, 0x4A5763, 0.08); pub const STRAP: Pt = pt(Mat::Leather, 0x5A3B2A, 0.18);
pub const POLE: Pt = pt(Mat::WoodPainted, 0xE7DCC4, 0.18); pub const CORD: Pt = pt(Mat::Fabric, 0xD9C79C, 0.0); pub const CAP: Pt = pt(Mat::Leather, 0x3A2A22, 0.24);

/// Height of the lens; half size of the back frame; front standard along z.
pub const LENS: f32 = -0.072; const HALF: f32 = 0.122; const FRONT: f32 = 0.122;
/// Square ring with clipped corners round the lens axis.
fn square(r: f32, z: f32) -> Vec<Vec3> { let c = r * 0.86; [(r, -c), (r, c), (c, r), (-c, r), (-r, c), (-r, -c), (-c, -r), (c, -r)].iter().map(|q| vec3(q.0, LENS + q.1, z)).collect() }
/// Turned part on the lens axis, looking backwards.
fn on_axis(p: &[(f32, f32)], b: f32, n: u32) -> MeshData { turn(p, b, n).rx(FRAC_PI_2).at(Vec3::Y * LENS) }
/// Knob on the front standard that the cap hangs from.
pub const KNOB: Vec3 = Vec3::new(-0.090, -0.020, 0.140);
/// Middle of the plate case.
pub const CASE_AT: Vec3 = Vec3::new(0.168, -0.128, 0.076);

fn camera() -> Asm {
    let mut a = Asm::default(); harness(&mut a, 0.180, -0.230, 0.044, PAD, STRAP); let b = |w: f32, h: f32, d: f32, x: f32, y: f32, z: f32| block(w, h, d, 0.0025).at(vec3(x, y, z));
    // back frame: dovetailed box, one ink edge, brass corners below, where no cloth hides them
    a.add(b(HALF * 2.0, HALF * 2.0, 0.034, 0.0, LENS, 0.040).pt(WOOD)); a.add(b(HALF * 2.0 + 0.006, HALF * 2.0 + 0.006, 0.007, 0.0, LENS, 0.0600).pt(INK));
    for (sx, sy) in [(-1.0f32, -1.0f32), (1.0, -1.0)] { a.add(slab(&pts(&[(0.0, 0.0), (-0.034, 0.0), (-0.034, -0.009), (-0.009, -0.034), (0.0, -0.034)].map(|q: (f32, f32)| (q.0 * sx, q.1 * sy))), &[], 0.003, 0.001).at(vec3(sx * (HALF + 0.002), LENS + sy * (HALF + 0.002), 0.0645)).pt(BRASS)); a.add(nail(vec3(sx * (HALF - 0.012), LENS + sy * (HALF - 0.012), 0.066), 0.0030).pt(STEEL)); }
    // bellows: six folds, tapering to the front standard
    let rings: Vec<Vec<Vec3>> = (0..=12).map(|i| { let t = i as f32 / 12.0; square(lerp(0.098, 0.060, t) - if i % 2 == 1 { 0.0095 } else { 0.0 }, lerp(0.060, FRONT - 0.002, t)) }).collect(); a.add(skin(&rings, 28.0).pt(BELLOWS));
    // front standard in its brass uprights, lens board with an ink edge, lens
    a.add(b(0.152, 0.146, 0.012, 0.0, LENS, FRONT + 0.003).pt(WOOD)); a.add(b(0.104, 0.104, 0.006, 0.0, LENS, FRONT + 0.011).pt(INK)); for s in [-1.0f32, 1.0] { a.add(b(0.010, 0.186, 0.014, s * 0.082, LENS - 0.018, FRONT + 0.002).pt(BRASS)); a.add(rod(0.0105, 0.010, 0.0010, 10).right().at(vec3(if s > 0.0 { 0.086 } else { -0.096 }, LENS - 0.040, FRONT + 0.002)).pt(BRASS)); }
    a.add(on_axis(&[(0.0, 0.132), (0.040, 0.132), (0.040, 0.138), (0.031, 0.141), (0.031, 0.150), (0.036, 0.152), (0.036, 0.158), (0.033, 0.160), (0.033, 0.171), (0.027, 0.171), (0.025, 0.156), (0.0, 0.156)], 0.0006, 20).pt(BRASS)); a.add(on_axis(&[(0.0, 0.1565), (0.0252, 0.1565), (0.018, 0.1615), (0.0, 0.1635)], 0.0, 16).pt(GLASS));
    for k in 0..3 { let t = k as f32 * 2.094 + 0.5; a.add(nail(vec3(t.cos() * 0.0365, LENS + t.sin() * 0.0365, 0.1375), 0.0022).pt(STEEL)); }
    // bed with two rails and the focusing pinion, struts to the back frame, a round level let into the bed's edge
    let y = LENS - HALF - 0.004; a.add(b(0.176, 0.014, 0.116, 0.0, y, 0.108).pt(WOOD)); for s in [-1.0f32, 1.0] { a.add(b(0.010, 0.006, 0.108, s * 0.062, y + 0.009, 0.108).pt(BRASS)); a.add(crate::gliders::common::beam(vec3(s * 0.093, y + 0.004, 0.150), vec3(s * 0.116, LENS - 0.030, 0.062), Vec3::X, 0.004, 0.010, 0.001).pt(BRASS)); }
    a.add(rod(0.0125, 0.014, 0.0010, 12).right().at(vec3(0.088, y, 0.132)).pt(BRASS)); a.add(rod(0.0040, 0.012, 0.0, 6).right().at(vec3(0.078, y, 0.132)).pt(STEEL)); a.add(rod(0.0090, 0.006, 0.0, 12).rx(FRAC_PI_2).at(vec3(-0.052, y, 0.1645)).pt(BRASS));
    // focusing cloth: lies over the frame and on the bellows, and hangs down on the left beside them; its folds fall along the way it hangs
    let on = [vec2(0.016, 0.1060), vec2(0.0290, 0.0900), vec2(0.0380, 0.0760), vec2(0.0615, 0.0675), vec2(0.0620, 0.0420), vec2(0.0520, 0.0215)]; let off = [vec2(-0.094, 0.0790), vec2(-0.050, 0.0800), vec2(-0.004, 0.0770), vec2(0.0600, 0.0715), vec2(0.0620, 0.0420), vec2(0.0520, 0.0215)];
    let way = |p: &[Vec2; 6], v: f32| { let t = v * 5.0; let i = (t as usize).min(4); p[i].lerp(p[i + 1], t - i as f32) }; let g = grid(12, 8, |u, v| { let x = lerp(-0.150, 0.120, u.powf(1.35)); let q = way(&on, v).lerp(way(&off, v), smoothstep(-0.090, -0.112, x)); let front = smoothstep(0.65, 0.0, v); let f = (x * 74.0 + 0.8 * (v * 4.0).sin()).sin(); vec3(x + 0.005 * (v * 6.0).sin() * front, q.x + 0.004 * f * front + 0.006 * front * (x * 23.0).cos(), q.y + 0.004 * f * front) });
    a.add(cloth(&g, 0.006, vec3(0.0, 0.6, 1.0)).pt(CLOTH));
    // plate case on the right: sand leather, flap, two plate holders looking out
    let c = CASE_AT; a.add(b(0.062, 0.168, 0.098, c.x, c.y, c.z).pt(CASE)); a.add(b(0.068, 0.052, 0.104, c.x, c.y + 0.062, c.z).pt(CASE)); a.add(strap(&[c + vec3(0.006, 0.090, 0.040), c + vec3(0.006, 0.086, 0.0545), c + vec3(0.006, 0.030, 0.0560), c + vec3(0.006, -0.006, 0.0530)], Vec3::X, 0.018, 0.004).pt(STRAP)); a.add(buckle(0.019).at(c + vec3(0.006, 0.022, 0.0590)).pt(BRASS));
    for (k, x) in [-0.013f32, 0.009].into_iter().enumerate() { a.add(b(0.010, 0.030, 0.082, c.x + x, c.y + 0.098, c.z - 0.002 - 0.003 * k as f32).pt(if k == 0 { INK } else { WOOD })); a.add(rod(0.0055, 0.004, 0.0, 8).at(c + vec3(x, 0.112, 0.014)).pt(BRASS)); } a.add(strap(&[vec3(0.112, -0.110, 0.046), vec3(0.128, -0.110, 0.040), vec3(0.142, -0.110, 0.046)], Vec3::Y, 0.026, 0.005).pt(STRAP));
    // tripod: three short legs, sand and white like a ranging pole, brass shoes, slung in two straps
    let y = -0.264; for (dy, dz, x0) in [(0.0f32, 0.062f32, -0.262f32), (0.0, 0.092, -0.250), (-0.0245, 0.077, -0.256)] { let p = |x: f32| vec3(x0 + x, y + dy, dz); a.add(stick(p(0.030), p(0.490), 0.0128, 9).pt(POLE)); a.add(turn(&[(0.0, 0.0), (0.004, 0.0), (0.0075, 0.018), (0.0145, 0.022), (0.0145, 0.046), (0.0, 0.046)], 0.0, 9).right().at(p(0.0)).pt(BRASS)); a.add(rod(0.0155, 0.030, 0.0014, 9).right().at(p(0.482)).pt(STEEL)); }
    for x in [-0.120f32, 0.105] { let s = 0.0055; a.add(strap(&[vec3(x, LENS - HALF + 0.004, 0.036), vec3(x, y + 0.040, 0.046), vec3(x, y + 0.022, 0.058), vec3(x, y + 0.0135 + s, 0.077), vec3(x, y + 0.0155, 0.096), vec3(x, y, 0.1055 + s), vec3(x, y - 0.018, 0.1005 + s), vec3(x, y - 0.0385 - s, 0.080), vec3(x, y - 0.018, 0.048), vec3(x, y + 0.020, 0.036), vec3(x, LENS - HALF + 0.004, 0.030)], Vec3::X, 0.020, 0.004).pt(STRAP)); }
    a
}
/// Leather cap on a cord, hanging from its knob beside the lens.
fn cap() -> Asm {
    let mut a = Asm::default(); let low = KNOB - Vec3::Y * 0.078; a.add(tube(&[KNOB + Vec3::Y * 0.004, KNOB - Vec3::Y * 0.020, KNOB - Vec3::Y * 0.050], &[0.0018], 5).pt(CORD)); a.add(crate::gliders::common::torus(0.006, 0.0018, 10, 5).rx(FRAC_PI_2).at(KNOB).pt(CORD));
    a.add(turn(&[(0.0, -0.009), (0.0265, -0.009), (0.0285, -0.006), (0.0290, 0.007), (0.0255, 0.007), (0.0250, -0.003), (0.0, -0.003)], 0.0, 18).rx(FRAC_PI_2).at(low).pt(CAP)); a.add(block(0.008, 0.012, 0.006, 0.0014).at(low + Vec3::Y * 0.0300).pt(BRASS)); a
}
fn build() -> Vec<Asm> { let mut c = camera(); c.add(rod(0.0036, 0.014, 0.0008, 8).rx(FRAC_PI_2).at(KNOB - Vec3::Z * 0.012).pt(BRASS)); vec![c, cap()] }
fn pose(i: usize, c: &Carry) -> Mat4 {
    if i == 0 { return Mat4::IDENTITY }
    // light and on a cord: it swings wide to its free side and only a little towards the lens and the bellows
    let v = c.hang(0.30, 0.42).to_scaled_axis(); let v = vec3(v.x.clamp(-0.13, 0.05), 0.0, v.z.clamp(-0.55, 0.22)); Mat4::from_translation(KNOB) * Mat4::from_quat(Quat::from_scaled_axis(v)) * Mat4::from_translation(-KNOB)
}
