//! STORM LANTERN: the squat brass lamp of a pilot boat, hanging in a ring behind a half round cage of cream enamel. The flame is painted on opal glass and
//! never gives its bearer away. One wire of the cage broke once and was wound with copper; a flask of oil rides on the left.
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI};
pub const BACK: Back = Back { name: "lantern", title: "Storm Lantern", line: "Lit once. Nobody dares to blow it out.", whole: "gear/back_lantern", pieces: &["gear/back_lantern_cage", "gear/back_lantern_lamp"], build, pose };

pub const PLATE: Pt = pt(Mat::MetalPainted, 0x2F3B57, 0.22); pub const CAGE: Pt = pt(Mat::MetalPainted, 0xEBE2CC, 0.16); pub const COPPER: Pt = pt(Mat::MetalBare, 0xB87650, 0.26); pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.34); pub const STEEL: Pt = pt(Mat::GunMetal, 0x59616C, 0.20);
pub const OPAL: Pt = pt(Mat::Plastic, 0xF3DDAE, 0.0); pub const PAD: Pt = pt(Mat::Fabric, 0x3E4657, 0.08); pub const STRAP: Pt = pt(Mat::Leather, 0x6A4630, 0.18); pub const FLASK: Pt = pt(Mat::MetalPainted, 0xD9604A, 0.22); pub const CORK: Pt = pt(Mat::WoodRough, 0xB98F5E, 0.1);

/// The cage: half an ellipse in plan, flat side on the plate. Half width, depth, foot, shoulder and top.
const WIDE: f32 = 0.128; const DEEP: f32 = 0.134; const BASE: f32 = 0.032; const FOOT: f32 = -0.268; const SHOULDER: f32 = 0.004; const TOP: f32 = 0.088;
/// Point of the cage at angle `a` (-1 left .. 1 right), height `y`, `k` = share of the full size.
fn round(a: f32, y: f32, k: f32) -> Vec3 { let t = a * FRAC_PI_2; vec3(t.sin() * WIDE * k, y, BASE + t.cos().max(0.0) * DEEP * k) }
/// Size of the cage at height `y`: straight up to the shoulder, then a dome.
fn dome(y: f32) -> f32 { let t = saturate((y - SHOULDER) / (TOP - SHOULDER)); (1.0 - t * t * 0.80).max(0.0).sqrt() }
/// Wire `a` of the cage at height `y`: up the wall, then over the dome until it ends under the hood, whose axis stands further out than the plate.
fn wire(a: f32, y: f32) -> Vec3 { let p = round(a, y.min(SHOULDER), 1.008); let s = (1.0 - dome(y)) / (1.0 - dome(TOP)); let t = a * FRAC_PI_2; p.lerp(vec3(t.sin() * 0.052, 0.0, 0.070 + t.cos().max(0.0) * 0.034), s).with_y(y) }
/// Where the lamp hangs.
pub const HOOK: Vec3 = Vec3::new(0.0, 0.052, 0.088);

/// Axis of the oil flask.
pub const FLASK_AT: Vec3 = Vec3::new(-0.174, 0.0, 0.070);
/// Half a disk in plan, flat side to the back, `k` big, `t` thick, upper face at `y`.
fn half(k: f32, y: f32, t: f32) -> MeshData { let mut v = vec![vec2(WIDE * k, -BASE + 0.004), vec2(-WIDE * k, -BASE + 0.004)]; for i in 0..=14 { let p = round(lerp(-1.0, 1.0, i as f32 / 14.0), 0.0, k); v.push(vec2(p.x, -p.z)); } v.dedup_by(|a, b| a.distance(*b) < 1e-4); deck(&v, &[], t, 0.0025).at(Vec3::Y * (y - t * 0.5)) }

fn cage() -> Asm {
    let mut a = Asm::default(); harness(&mut a, 0.180, -0.250, 0.040, PAD, STRAP);
    // plate with one clipped corner, pressed edge, rivets
    a.add(slab(&rnd(&[(-0.134, -0.284, 0.012), (0.134, -0.284, 0.012), (0.134, 0.036, 0.004), (0.080, 0.092, 0.004), (-0.134, 0.092, 0.012)], 3), &[], 0.009, 0.0025).at(Vec3::Z * 0.0275).pt(PLATE));
    for (x, y) in [(-0.122f32, -0.272f32), (0.122, -0.272), (0.122, 0.022), (-0.122, 0.080), (-0.122, -0.100), (0.122, -0.120)] { a.add(nail(vec3(x, y, 0.0325), 0.0046).pt(BRASS)); }
    // a dished tin reflector behind the lamp
    a.add(turn(&[(0.070, 0.0), (0.074, 0.0045), (0.066, 0.0050), (0.040, 0.0020), (0.0, 0.0010)], 0.0, 20).rx(FRAC_PI_2).at(vec3(0.0, -0.098, 0.0320)).pt(STEEL));
    // tray, hoops and wires
    a.add(half(1.06, FOOT + 0.004, 0.018).pt(PLATE)); a.add(half(1.02, FOOT + 0.010, 0.008).pt(CAGE));
    for (y, r) in [(-0.176f32, 0.0036f32), (-0.088, 0.0036), (SHOULDER, 0.0050)] { let p: Vec<Vec3> = (0..=12).map(|i| round(lerp(-1.0, 1.0, i as f32 / 12.0), y, 1.0)).collect(); a.add(tube(&p, &[r], 5).pt(CAGE)); }
    for i in 0..7 { let t = lerp(-0.94, 0.94, i as f32 / 6.0); let ys = [FOOT + 0.006, -0.130, SHOULDER, 0.030, 0.054, 0.074, 0.088]; let p: Vec<Vec3> = ys.iter().map(|y| wire(t, *y)).collect(); a.add(tube(&p, &[0.0037], 5).pt(CAGE)); }
    // the wire that broke: copper wound over the splice
    let q = round(0.94 / 3.0, -0.128, 1.008); a.add(crate::gliders::common::lashing(q, Vec3::Y, 0.0036, 4, 0.0024).pt(COPPER));
    // chimney of the cage: hood with a rolled rim, a second small roof above the gap, a carrying ring that lies to the left
    let hood = vec3(0.0, 0.0, 0.080); a.add(turn(&[(0.0, 0.070), (0.050, 0.070), (0.068, 0.082), (0.068, 0.088), (0.046, 0.100), (0.024, 0.106), (0.024, 0.118), (0.0, 0.118)], 0.0, 16).scaled(vec3(1.0, 1.0, 0.72)).at(hood).pt(PLATE)); a.add(turn(&[(0.0, 0.116), (0.034, 0.116), (0.040, 0.121), (0.030, 0.129), (0.010, 0.136), (0.0, 0.137)], 0.0, 14).at(hood).pt(CAGE));
    a.add(crate::gliders::common::torus(0.024, 0.0036, 14, 5).rx(FRAC_PI_2).rz(0.62).at(hood + vec3(-0.013, 0.153, 0.0)).pt(BRASS)); a.add(block(0.012, 0.014, 0.010, 0.002).at(hood + Vec3::Y * 0.138).pt(BRASS));
    // the ring the lamp swings in, on two stays from the plate
    a.add(crate::gliders::common::torus(0.053, 0.0042, 18, 5).at(vec3(0.0, -0.020, HOOK.z)).pt(BRASS)); for s in [-1.0f32, 1.0] { a.add(tube(&[vec3(s * 0.050, -0.020, 0.030), vec3(s * 0.054, -0.020, 0.060), vec3(s * 0.053, -0.020, HOOK.z)], &[0.0034], 6).pt(BRASS)); }
    a.add(tube(&[vec3(0.0, 0.076, HOOK.z), vec3(0.0, 0.062, HOOK.z + 0.006), vec3(0.0, 0.050, HOOK.z + 0.007), vec3(0.0, 0.045, HOOK.z), vec3(0.0, 0.050, HOOK.z - 0.007)], &[0.0028], 6).pt(STEEL));
    // oil flask in a leather sleeve, left
    let f = FLASK_AT; a.add(turn(&[(0.0, -0.268), (0.031, -0.268), (0.034, -0.262), (0.034, -0.152), (0.026, -0.136), (0.011, -0.128), (0.011, -0.112), (0.0, -0.112)], 0.0, 14).at(f).pt(FLASK)); a.add(turn(&[(0.0, -0.114), (0.009, -0.114), (0.0105, -0.094), (0.0, -0.094)], 0.001, 10).at(f).pt(CORK));
    a.add(turn(&[(0.030, -0.274), (0.0375, -0.270), (0.0375, -0.206), (0.0345, -0.204)], 0.0, 14).at(f).pt(STRAP)); a.add(turn(&[(0.0, -0.274), (0.030, -0.274)], 0.0, 14).at(f).pt(STRAP)); a.add(hoop(0.0335, 0.0372, 0.014, 0.0, 14).at(f + Vec3::Y * -0.164).pt(STRAP)); for y in [-0.232f32, -0.164] { a.add(strap(&[vec3(-0.142, y, 0.056), vec3(-0.128, y, 0.040), vec3(-0.108, y, 0.036)], Vec3::Y, 0.018, 0.005).pt(STRAP)); }
    a
}
/// The lamp: font, burner, opal globe, chimney cap, bail.
fn lamp() -> Asm {
    let mut a = Asm::default(); let at = |m: MeshData| m.at(vec3(HOOK.x, 0.0, HOOK.z));
    a.add(at(turn(&[(0.0, -0.246), (0.036, -0.246), (0.041, -0.240), (0.041, -0.216), (0.030, -0.198), (0.020, -0.194), (0.020, -0.182), (0.029, -0.178), (0.029, -0.170), (0.0, -0.170)], 0.0008, 16)).pt(BRASS));
    a.add(at(turn(&[(0.024, -0.171), (0.0335, -0.156), (0.0375, -0.134), (0.0365, -0.112), (0.0300, -0.090), (0.0235, -0.074)], 0.0, 16)).pt(OPAL));
    a.add(at(turn(&[(0.0, -0.077), (0.0265, -0.077), (0.0285, -0.072), (0.0285, -0.062), (0.0200, -0.054), (0.0200, -0.028), (0.0290, -0.022), (0.0220, -0.012), (0.0080, -0.004), (0.0, -0.003)], 0.0, 16)).pt(BRASS));
    // four guards over the globe, filler cap, wick wheel, bail with its loop on the hook
    for k in 0..4 { let t = (k as f32 + 0.5) * FRAC_PI_2; let p: Vec<Vec3> = [(-0.176f32, 0.030f32), (-0.150, 0.0385), (-0.126, 0.0415), (-0.098, 0.0375), (-0.072, 0.0290)].iter().map(|(y, r)| vec3(t.cos() * r, *y, HOOK.z + t.sin() * r)).collect(); a.add(tube(&p, &[0.0019], 4).pt(BRASS)); }
    a.add(rod(0.0085, 0.012, 0.0014, 10).at(vec3(0.027, -0.214, HOOK.z + 0.012)).pt(BRASS)); a.add(rod(0.0085, 0.004, 0.0012, 12).right().at(vec3(0.036, -0.186, HOOK.z)).pt(STEEL)); a.add(rod(0.0020, 0.020, 0.0, 6).right().at(vec3(0.018, -0.186, HOOK.z)).pt(STEEL));
    let bail: Vec<Vec3> = (0..=9).map(|i| { let t = PI * i as f32 / 9.0; vec3(-t.cos() * 0.0405, -0.066 + 0.114 * t.sin().max(0.0).powf(0.75), HOOK.z) }).collect(); a.add(tube(&bail, &[0.0024], 5).pt(STEEL)); for s in [-1.0f32, 1.0] { a.add(tube(&[vec3(s * 0.0405, -0.064, HOOK.z), vec3(s * 0.0420, -0.120, HOOK.z), vec3(s * 0.0415, -0.206, HOOK.z), vec3(s * 0.0370, -0.224, HOOK.z)], &[0.0024], 5).pt(STEEL)); }
    a
}
fn build() -> Vec<Asm> { vec![cage(), lamp()] }
fn pose(i: usize, c: &Carry) -> Mat4 {
    if i == 0 { return Mat4::IDENTITY }
    // hangs on its hook, sways with every step; the ring and the plate leave it more room sideways than towards the back
    let (axis, angle) = c.hang(0.20, 0.13).to_axis_angle(); let v = axis * angle; let v = vec3((v.x + 0.02).clamp(-0.085, 0.045) - 0.02 * (1.0 - smoothstep(0.0, 0.05, angle)), 0.0, v.z.clamp(-0.20, 0.20)); let v = if angle < 1e-5 { Vec3::ZERO } else { v };
    Mat4::from_translation(HOOK) * Mat4::from_quat(Quat::from_scaled_axis(v)) * Mat4::from_translation(-HOOK)
}
