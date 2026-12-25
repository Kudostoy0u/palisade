//! FLO-04: nobody hangs in the city under a glider, and whoever comes down there gets away on foot. Real island, real controller.
#![cfg(feature = "world")]
use pal_core::{phys::*, *};
use pal_move::*;
use pal_qa::*;
const DT: f32 = 1.0 / 60.0;
/// Seconds without 0.3 m of height or 1 m of way that count as hanging.
const HANGS: f32 = 1.2;

fn island() -> PhysWorld {
    let (w, reg) = real_world(); let hf = HeightField { n: w.terrain.hf.n, spacing: w.terrain.hf.spacing, origin: w.terrain.hf.origin, h: w.terrain.hf.h.clone() }; let mut p = PhysWorld::new(hf);
    for (i, o) in w.objects.iter().enumerate().filter(|o| o.1.solid) { p.add_all(&reg.asset(o.mesh).shapes, o.pos, o.rot, o.scale, Owner::Object(i as u32)); } p
}
fn free(p: &PhysWorld, at: Vec3) -> bool { let mut b = vec![]; p.capsule_contacts(at + Vec3::Y * RADIUS, at + Vec3::Y * (HEIGHT - RADIUS), RADIUS, &mut b, |_| false); b.iter().all(|c| c.depth < 0.02) }
/// Glides on with one input until he is on foot. The longest time he stayed in one place in the air, and where he ended.
fn come_down(p: &PhysWorld, at: Vec3, vel: Vec3, i: &InputFrame) -> (f32, MoveState) {
    let mut s = standing(at, i.yaw); s.mode = MoveMode::Glide; s.grounded = false; s.vel = vel; let (mut i, mut ev, mut worst, mut still, mut last) = (*i, vec![], 0.0f32, 0.0f32, at);
    for _ in 0..60 * 40 { release_edges(&mut i); step(&mut s, &i, p, &MoveMods::default(), DT, &mut ev); if s.mode == MoveMode::Ground { break } let d = s.pos - last; if d.y.abs() > 0.3 || d.with_y(0.0).length() > 1.0 { last = s.pos; still = 0.0 } else { still += DT; worst = worst.max(still) } } (worst, s)
}
/// Can he get two metres away within 8 s, walking in any of 16 directions and jumping?
fn walks_away(p: &PhysWorld, s: &MoveState) -> bool {
    (0..16).any(|k| { let mut s = s.clone(); let mut ev = vec![]; let from = s.pos; let mut i = InputFrame { yaw: k as f32 * std::f32::consts::TAU / 16.0, mv: Vec2::Y, sprint: true, ..Default::default() };
        (0..60 * 8).any(|t| { release_edges(&mut i); i.jump_pressed = t % 40 == 20; step(&mut s, &i, p, &MoveMods::default(), DT, &mut ev); s.pos.distance(from) > 2.0 }) })
}
#[test] fn nobody_hangs_in_the_city() {
    let p = island(); let mut bad = String::new(); let (mut hangs, mut stays, mut n, mut longest) = (0, 0, 0, 0.0f32);
    let mut one = |name: &str, at: Vec3, vel: Vec3, i: InputFrame| { let (t, s) = come_down(&p, at, vel, &i); n += 1; longest = longest.max(t); let foot = s.mode == MoveMode::Ground && walks_away(&p, &s);
        if t > HANGS || s.mode != MoveMode::Ground { hangs += 1; bad += &format!("\n  hangs {t:.1} s: {name} {at:.2} yaw {:.2} -> {:.2}", i.yaw, s.pos) } else if !foot { stays += 1; bad += &format!("\n  cannot leave on foot: {name} {at:.2} yaw {:.2} -> {:.2} grounded {}", i.yaw, s.pos, s.grounded) } };
    // the places where bots hung in matches
    for at in [vec3(10.6, 29.3, 5.3), vec3(10.6, 29.3, 8.6), vec3(29.4, 29.3, 14.4), vec3(40.5, 17.9, -44.0)] { for k in 0..17 { let yaw = k as f32 * std::f32::consts::TAU / 16.0; one("seen in a match", at, Vec3::ZERO, InputFrame { yaw, mv: if k < 16 { Vec2::Y } else { Vec2::ZERO }, ..Default::default() }) } }
    // anywhere in the air within 3 m of a wall, a balcony or a wire, flying at it
    let mut r = math::Rng::new(204); let mut k = 0; while k < 200 { let at = vec3(r.range(0.0, 340.0), 0.0, r.range(-170.0, 170.0)); let at = at.with_y(p.ground(at.x, at.z) + r.range(4.0, 40.0)); let yaw = r.range(-3.14, 3.14); let d = math::yaw_dir(yaw); let d = vec3(d.x, 0.0, d.y);
        if !free(&p, at) || p.raycast(at + Vec3::Y, d, 3.0, |o| o == Owner::Terrain).is_none() { continue } k += 1; one("at a wall", at, d * 12.0 - Vec3::Y * 4.0, InputFrame { yaw, mv: *r.pick(&[Vec2::Y, Vec2::Y, Vec2::ZERO, vec2(0.7, 0.7), vec2(-1.0, 0.0), vec2(0.0, -1.0)]), pitch: r.range(-0.8, 0.3), ..Default::default() }) }
    println!("FLO-04 {n} glides in the city: {hangs} hang, {stays} cannot leave on foot, longest in one place in the air {longest:.2} s{bad}"); assert!(hangs == 0 && stays == 0);
}
