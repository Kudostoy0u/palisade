//! BUNDLED KITE: the small sister of the Snowkite, rolled round its four spars and carried across the back from low right to high left, in Cornice's ink and
//! orange. A wooden winder with its line hangs below, the tail with its bows is tucked in at the foot. The wind gauge at the top turns as he runs.
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, TAU};
pub const BACK: Back = Back { name: "boxkite", title: "Bundled Kite", line: "Twenty minutes to set up, one gust to lose.", whole: "gear/back_boxkite", pieces: &["gear/back_boxkite_bundle", "gear/back_boxkite_cups"], build, pose };

pub const INK: Pt = pt(Mat::Fabric, 0x263A6E, 0.0); pub const PALE: Pt = pt(Mat::Fabric, 0xEEE8DA, 0.0); pub const ORANGE: Pt = pt(Mat::Fabric, 0xEC6A2C, 0.0); pub const ASH: Pt = pt(Mat::WoodPainted, 0xC2935C, 0.22); pub const POST: Pt = pt(Mat::WoodPainted, 0xEDE6D8, 0.22);
pub const CORD: Pt = pt(Mat::Fabric, 0xD9C79C, 0.0); pub const LINE: Pt = pt(Mat::Fabric, 0xE9DFC0, 0.0); pub const BRASS: Pt = pt(Mat::MetalBare, 0xC9963F, 0.36); pub const STEEL: Pt = pt(Mat::GunMetal, 0x59616C, 0.20); pub const CUP: Pt = pt(Mat::MetalPainted, 0xF0EADC, 0.16); pub const PAD: Pt = pt(Mat::Fabric, 0x3E4657, 0.08); pub const STRAP: Pt = pt(Mat::Leather, 0x6A4630, 0.18);

/// Ends of the bundle, low right and high left.
pub const LOW: Vec3 = Vec3::new(0.212, -0.316, 0.080); pub const HIGH: Vec3 = Vec3::new(-0.206, 0.236, 0.082);
/// Axes of the bundle: along it, across it to the upper right, and out of the back.
pub fn axes() -> (Vec3, Vec3, Vec3) { let y = (HIGH - LOW).normalize(); let z = (Vec3::Z - y * y.z).normalize(); (y, y.cross(z), z) }
/// Point `t` 0 low .. 1 high along the bundle, `x` across, `z` out.
fn at(t: f32, x: f32, z: f32) -> Vec3 { let (_, across, out) = axes(); LOW.lerp(HIGH, t) + across * x + out * z }
/// Where the three straps draw the roll together.
pub const TIES: [f32; 3] = [0.20, 0.50, 0.79];
/// Borders of the coloured bands along the roll.
pub const BORDERS: [f32; 6] = [0.075, 0.215, 0.440, 0.600, 0.785, 0.915];
/// Radius of the roll at `t` and angle `a`: rolled cloth ends in a spiral edge, bulges between the straps and opens at both ends.
fn roll(t: f32, a: f32) -> f32 { let near = TIES.iter().map(|k| (t - k).abs()).fold(1.0, f32::min); let tight = (-(near / 0.045).powi(2)).exp(); let spiral = 0.0085 * ((a / TAU + 0.18 * t + 0.30).rem_euclid(1.0)); (0.0500 + spiral + 0.0028 * (a * 5.0 + t * 9.0).sin()) * (1.0 - 0.17 * tight) * (1.0 + 0.06 * (1.0 - smoothstep(0.0, 0.08, (t - 0.09).min(0.90 - t)))) }
/// The wind gauge's axle, straight up as he stands.
pub const HUB: Vec3 = Vec3::new(-0.268, 0.318, 0.088);

fn bundle() -> Asm {
    let mut a = Asm::default(); harness(&mut a, 0.170, -0.230, 0.044, PAD, STRAP); let (along, across, out) = axes(); let turned = Quat::from_mat3(&Mat3::from_cols(across, along, across.cross(along)));
    // carrying board with two saddles the bundle lies in
    a.add(slab(&rnd(&[(-0.066, -0.236, 0.016), (0.066, -0.236, 0.016), (0.066, 0.050, 0.016), (-0.066, 0.050, 0.016)], 3), &[], 0.012, 0.003).at(Vec3::Z * 0.027).pt(ASH)); for t in [0.32f32, 0.66] { a.add(block(0.090, 0.030, 0.018, 0.003).rot(turned).at(at(t, 0.0, 0.0).with_z(0.034)).pt(ASH)); }
    // four spars, one longer than the others, brass ferrules
    for (k, (x, z)) in [(-0.0185f32, -0.0185f32), (0.0185, -0.0185), (0.0185, 0.0185), (-0.0185, 0.0185)].into_iter().enumerate() { let (t0, t1) = [(-0.005, 1.0), (0.020, 0.965), (-0.030, 0.985), (0.010, 1.055)][k]; let (p, q) = (at(t0, x, z), at(t1, x, z)); a.add(stick(p, q, 0.0092, 7).pt(if k == 3 { POST } else { ASH })); for (e, d) in [(p, along), (q, -along)] { a.add(stick(e - d * 0.003, e + d * 0.020, 0.0110, 7).pt(BRASS)); } }
    // the rolled cloth, band by band: ink, off-white, orange end panel, ink
    for (b, c) in BORDERS.windows(2).zip([ORANGE, INK, PALE, INK, ORANGE]) { let (t0, t1) = (b[0], b[1]); let n = ((t1 - t0) / 0.042).round() as usize; let rings: Vec<Vec<Vec3>> = (0..=n).map(|i| { let t = lerp(t0, t1, i as f32 / n as f32); (0..16).map(|k| { let g = k as f32 / 16.0 * TAU; let r = roll(t, g); at(t, g.cos() * r, g.sin() * r) }).collect() }).collect(); a.add(skin(&rings, 45.0).pt(c)); }
    // straps with buckles, cord round the middle; both begin and end behind the roll, where nobody sees the joint
    for (k, t) in TIES.into_iter().enumerate() { if k == 1 { for j in 0..3 { let t = t + 0.0135 * (j as f32 - 1.0); let p: Vec<Vec3> = (0..=14).map(|i| { let g = i as f32 / 14.0 * TAU - FRAC_PI_2; let r = roll(t, g) + 0.0030; at(t + 0.004 * (g + j as f32).sin(), g.cos() * r, g.sin() * r) }).collect(); a.add(tube(&p, &[0.0044], 5).pt(CORD)); } continue }
        let p: Vec<Vec3> = (0..=14).map(|i| { let g = i as f32 / 14.0 * TAU - FRAC_PI_2; let r = roll(t, g) + 0.0038; at(t, g.cos() * r, g.sin() * r) }).collect(); a.add(strap(&p, along, 0.024, 0.0045).pt(STRAP)); let r = roll(t, 1.15) + 0.0085; let off = (across * 1.15f32.cos() + out * 1.15f32.sin()).normalize(); a.add(buckle(0.025).rot(Quat::from_mat3(&Mat3::from_cols(along, off.cross(along), off))).at(at(t, 1.15f32.cos() * r, 1.15f32.sin() * r)).pt(BRASS)); }
    // the gauge's stand on the long spar: sleeve, bracket, graduated drum
    let e = at(1.03, -0.0185, 0.0185); a.add(tube(&[e, e + along * 0.020, HUB - Vec3::Y * 0.052, HUB - Vec3::Y * 0.030], &[0.0060, 0.0056, 0.0052, 0.0052], 8).pt(STEEL)); a.add(turn(&[(0.0, -0.036), (0.016, -0.036), (0.019, -0.030), (0.019, -0.012), (0.009, -0.006), (0.006, 0.0), (0.0, 0.0)], 0.0, 12).at(HUB).pt(BRASS));
    // winder: two rounded cheeks, two bars, the line in tight turns, its end led up to the bundle
    let w = vec3(-0.110, -0.232, 0.084); let tilt = Quat::from_rotation_z(-0.16); let place = |m: MeshData| m.rot(tilt).at(w); for s in [-1.0f32, 1.0] { a.add(place(slab(&rnd(&[(-0.011, -0.078, 0.010), (0.011, -0.078, 0.010), (0.013, 0.0, 0.02), (0.011, 0.078, 0.010), (-0.011, 0.078, 0.010), (-0.013, 0.0, 0.02)], 3), &[], 0.018, 0.003).at(Vec3::X * s * 0.070)).pt(ASH)); }
    for y in [-0.036f32, 0.036] { a.add(place(rod(0.0075, 0.176, 0.0, 8).right().at(vec3(-0.088, y, 0.0))).pt(POST)); }
    let coil: Vec<Vec<Vec3>> = (0..=16).map(|i| { let x = lerp(-0.054, 0.054, i as f32 / 16.0); let r = 0.052 - 0.10 * x.abs() * x.abs() * 10.0 * 0.6 - if i % 2 == 0 { 0.0042 } else { 0.0 }; ring(vec3(x, 0.0, 0.0), Vec3::Y * r, Vec3::Z * r * 0.44, 3.0, 12) }).collect(); a.add(place(skin(&coil, 30.0)).pt(LINE));
    a.add(tube(&spline(&[w + tilt * vec3(0.046, 0.040, 0.014), w + vec3(0.066, 0.084, 0.024), at(0.46, -0.052, 0.026), at(0.505, -0.034, 0.042)], 3), &[0.0028], 5).pt(LINE)); let loops: Vec<Vec3> = (0..=10).map(|i| { let g = -0.9 + i as f32 / 10.0 * TAU; w + tilt * vec3(0.0, 0.0585 * g.cos(), 0.0285 * g.sin()) }).collect(); a.add(strap(&loops, tilt * Vec3::X, 0.020, 0.0045).pt(STRAP)); a.add(strap(&[w + tilt * vec3(0.0, 0.044, -0.022), vec3(-0.082, -0.170, 0.040), vec3(-0.050, -0.158, 0.0355)], Vec3::Y, 0.020, 0.005).pt(STRAP));
    // tail: a cord with three bows, hung from the upper strap and tucked behind the winder
    let p = [at(0.79, -0.040, 0.020), at(0.80, -0.058, 0.024), vec3(-0.212, 0.055, 0.098), vec3(-0.222, -0.012, 0.102), vec3(-0.212, -0.080, 0.098), vec3(-0.196, -0.130, 0.090), w + tilt * vec3(-0.060, 0.050, -0.004)]; a.add(tube(&spline(&p, 3), &[0.0026], 4).pt(CORD));
    for (k, q) in [p[2], p[3], p[4]].into_iter().enumerate() { let r = Quat::from_rotation_z(0.5 - 0.7 * k as f32); for s in [-1.0f32, 1.0] { let g: Vec<Vec<Vec3>> = (0..=2).map(|i| (0..=2).map(|j| { let (u, v) = (i as f32 * 0.5, j as f32 - 1.0); q + r * vec3(s * (0.003 + 0.031 * u), v * (0.004 + 0.012 * u) + 0.004 * u, 0.004 + 0.005 * (u * 3.0 + v).sin()) }).collect()).collect(); a.add(crate::gliders::common::cloth(&g, 0.003, Vec3::Z).pt([ORANGE, PALE, ORANGE][k])); } a.add(ball(vec3(0.006, 0.0065, 0.006), 4, 8).at(q + Vec3::Z * 0.003).pt([ORANGE, PALE, ORANGE][k])); }
    a
}
/// Three pressed cups on arms, hollow sides all facing the same way round.
fn cups() -> Asm {
    let mut a = Asm::default(); let c = HUB + Vec3::Y * 0.006; a.add(turn(&[(0.0, -0.006), (0.0075, -0.006), (0.0075, 0.006), (0.0, 0.012)], 0.0008, 10).at(c).pt(BRASS));
    for i in 0..3 { let r = Quat::from_rotation_y(i as f32 / 3.0 * TAU + 0.35); a.add(tube(&[c, c + r * (Vec3::X * 0.046)], &[0.0026], 5).pt(STEEL)); a.add(turn(&[(0.0, 0.0), (0.0110, 0.003), (0.0175, 0.011), (0.0200, 0.022), (0.0180, 0.022), (0.0150, 0.012), (0.0, 0.0050)], 0.0, 10).rx(FRAC_PI_2).at(vec3(0.058, 0.0, -0.010)).rot(r).at(c).pt(if i == 0 { CUP.hue(0xE9662C) } else { CUP })); } a
}
fn build() -> Vec<Asm> { vec![bundle(), cups()] }
fn pose(i: usize, c: &Carry) -> Mat4 {
    // turns by speed and stands when he stands. The angle is time times a speed that comes in steps, or it would leap whenever the speed changes a little
    if i == 0 { return Mat4::IDENTITY } let gear = (c.speed * 4.0).round(); if gear <= 0.0 { return Mat4::IDENTITY } let t = (c.time * gear * 0.55).fract() * TAU;
    Mat4::from_translation(HUB) * Mat4::from_rotation_y(t) * Mat4::from_translation(-HUB)
}
