//! Traces and timings for tuning movement feel. `cargo run -p pal_move --example feel [run|ramp|jump|bench]`
use pal_core::{phys::*, *};
use pal_move::*;
use std::time::Instant;
const DT: f32 = 1.0 / 60.0;

/// Ramp, floor, ramp, wall, crates: a small built-up scene with ~2000 scattered colliders around it.
fn scene() -> PhysWorld {
    let n = 513; let sp = 4.0; let o = -1024.0; let mut w = PhysWorld::new(HeightField { n, spacing: sp, origin: vec2(o, o), h: (0..n * n).map(|k| { let p = vec2(o + (k % n) as f32 * sp, o + (k / n) as f32 * sp); let e = math::smoothstep(30.0, 60.0, p.length()); (math::fbm2(p * 0.01, 4, 3) * 25.0 + 6.0) * e }).collect() });
    let a = 0.8f32.atan(); let q = Quat::from_rotation_x(a); let ramp = Shape::Box { c: vec3(0., 2., -2.5) - q * Vec3::Y * 0.1, h: vec3(2.5, 0.1, 41f32.sqrt() * 0.5), rot: q }; let floor = Shape::boxy(vec3(0., -0.1, -2.5), vec3(5., 0.2, 5.));
    for (k, (s, p)) in [(ramp, vec3(0., 0., 0.)), (floor, vec3(0., 4., -5.)), (ramp, vec3(0., 4., -10.)), (ramp, vec3(0., 8., -15.)), (floor, vec3(0., 12., -20.)), (Shape::boxy(vec3(-2.5, 2., -2.5), vec3(0.2, 4., 5.)), vec3(0., 0., 0.)), (Shape::boxy(vec3(0., 0.2, 6.), vec3(2., 0.4, 1.)), Vec3::ZERO)].into_iter().enumerate() { w.add(&s, p, Quat::IDENTITY, 1.0, Owner::Piece(k as u32)); }
    let mut r = math::Rng::new(1); for k in 0..2000 { let p = vec3(r.range(-200., 200.), 0., r.range(-200., 200.)); if p.length() < 28.0 { continue } let p = p + Vec3::Y * w.ground(p.x, p.z); let rot = Quat::from_rotation_y(r.range(0., 6.)); let o = Owner::Object(k);
        match k % 4 { 0 => w.add(&Shape::Cyl { c: Vec3::ZERO, r: 0.35, h: 6. }, p, rot, 1.0, o), 1 => w.add(&Shape::boxy(vec3(0., 2., 0.), vec3(5., 4., 0.25)), p, rot, 1.0, o), 2 => w.add(&Shape::Sphere { c: Vec3::ZERO, r: 1.2 }, p, rot, 1.0, o), _ => w.add(&ramp, p, rot, 1.0, o) }; }
    w
}
fn trace(name: &str, w: &PhysWorld, p: Vec3, ticks: usize, f: impl Fn(usize, &mut InputFrame)) {
    println!("\n== {name}\n tick     x      y      z |  speed     vy | vis_y  offs |  cam_y  cam_d g events"); let mut s = MoveState::spawn(p, 0., MoveMode::Ground); let mut ev = vec![]; let mut i = InputFrame::default(); for _ in 0..5 { step(&mut s, &i, w, &MoveMods::default(), DT, &mut ev) } ev.clear(); let mut rig = CameraRig::default();
    for t in 0..ticks { i.jump_pressed = false; i.crouch_pressed = false; f(t, &mut i); step(&mut s, &i, w, &MoveMods::default(), DT, &mut ev);
        let c = rig.update(&CamInput { pos: s.pos, yaw: s.yaw, pitch: s.pitch, mode: s.mode, crouch: s.crouch, sprint: s.sprinting, ads: 0., scoped: false, building: false, fov_deg: 80., kick: Vec2::ZERO, vel: s.vel }, w, DT);
        println!("{t:5} {:6.2} {:6.3} {:6.2} | {:6.2} {:6.2} | {:5.3} {:5.3} | {:6.3} {:6.3} {} {:?}", s.pos.x, s.pos.y, s.pos.z, vec2(s.vel.x, s.vel.z).length(), s.vel.y, s.visual_pos().y, s.step_offset, c.pos.y, (c.pos - s.pos).length(), s.grounded as u8, ev); ev.clear() }
}
fn bench(w: &PhysWorld) {
    let mut r = math::Rng::new(8); let mut acts: Vec<(MoveState, InputFrame)> = (0..50).map(|k| { let p = if k == 0 { vec3(0.3, 0., 3.) } else { vec3(r.range(-150., 150.), 0., r.range(-150., 150.)) }; (MoveState::spawn(p + Vec3::Y * (w.ground(p.x, p.z) + 1.0), r.range(-3., 3.), MoveMode::Ground), InputFrame { mv: Vec2::Y, sprint: k % 2 == 0, ..Default::default() }) }).collect();
    let m = MoveMods::default(); let mut ev = vec![]; let mut ns: Vec<u32> = Vec::with_capacity(200_000); let mut cam_ns: Vec<u32> = vec![]; let mut aim_ns: Vec<u32> = vec![]; let mut rig = CameraRig::default();
    for t in 0..4000 { for (k, (s, i)) in acts.iter_mut().enumerate() { if r.chance(0.01) { i.yaw = if s.pos.length() > 170. { math::dir_to_yaw_pitch(-s.pos).0 } else { r.range(-3., 3.) } } i.jump_pressed = r.chance(0.02); let t0 = Instant::now(); step(s, i, w, &m, DT, &mut ev); ns.push(t0.elapsed().as_nanos() as u32); if k == 1 && t % 2 == 0 {
        let ci = CamInput { pos: s.pos, yaw: s.yaw, pitch: s.pitch, mode: s.mode, crouch: s.crouch, sprint: s.sprinting, ads: 0., scoped: false, building: false, fov_deg: 80., kick: Vec2::ZERO, vel: s.vel }; let t0 = Instant::now(); std::hint::black_box(rig.update(&ci, w, DT)); cam_ns.push(t0.elapsed().as_nanos() as u32); let t0 = Instant::now(); std::hint::black_box(aim(s, 0., w, 300.)); aim_ns.push(t0.elapsed().as_nanos() as u32) } } ev.clear() }
    for (n, v) in [("step", &mut ns), ("camera update", &mut cam_ns), ("aim (300 m ray)", &mut aim_ns)] { v.sort_unstable(); let q = |f: f32| v[((v.len() - 1) as f32 * f) as usize] as f32 / 1000.0; println!("{n:16} mean {:.2} us  median {:.2}  p99 {:.2}  max {:.1}  ({} samples)", v.iter().map(|x| *x as f64).sum::<f64>() / v.len() as f64 / 1000.0, q(0.5), q(0.99), q(1.0), v.len()) }
}
fn main() {
    let w = scene(); let a = std::env::args().nth(1).unwrap_or_else(|| "all".into()); let on = |k: &str| a == k || a == "all";
    if on("run") { trace("start, reverse strafe, stop", &w, vec3(12., 0., 12.), 50, |t, i| i.mv = if t < 14 { Vec2::Y } else if t < 26 { Vec2::X } else if t < 40 { -Vec2::X } else { Vec2::ZERO }) }
    if on("jump") { trace("curb then jump, late air strafe", &w, vec3(0., 0., 8.), 75, |t, i| { i.mv = if t < 40 { Vec2::Y } else { Vec2::X }; i.jump_pressed = t == 22 }) }
    if on("ramp") { trace("sprint: ground, ramp, floor, ramp, ramp, floor, off the end", &w, vec3(1.0, 0., 3.), 260, |_, i| { i.mv = Vec2::Y; i.sprint = true }) }
    if on("bench") { bench(&w) }
}
