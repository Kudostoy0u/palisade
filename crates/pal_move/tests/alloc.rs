//! `step`, the camera and `aim` must not allocate once their buffers have grown: 50 actors call them 60 times a second.
use pal_core::{math::Rng, phys::*, *};
use pal_move::*;
use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell};

struct Count; thread_local! { static N: Cell<u64> = const { Cell::new(0) }; }
fn bump() { let _ = N.try_with(|n| n.set(n.get() + 1)); }
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { bump(); System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { System.dealloc(p, l) }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { bump(); System.realloc(p, l, n) }
}
#[global_allocator] static A: Count = Count;
fn boxy(w: &mut PhysWorld, c: Vec3, s: Vec3, id: u32) { w.add(&Shape::boxy(Vec3::ZERO, s), c, Quat::IDENTITY, 1.0, Owner::Piece(id)); }

/// Running, jumping, crouching and pushing through a dense yard of walls, floors, steps and low ceilings, with some actors shut in a cell too tight to move in.
#[test] fn step_camera_and_aim_do_not_allocate() {
    let mut w = PhysWorld::new(HeightField::flat(129, 4.0, 0.0)); let mut id = 0;
    for x in -6..=6 { for z in -6..=6 { id += 1; let c = vec3(x as f32 * 5.0, 0.0, z as f32 * 5.0);
        match (x * 3 + z * 5i32).rem_euclid(5) { 0 => boxy(&mut w, c + Vec3::Y * 2.0, vec3(5.0, 4.0, 0.2), id), 1 => boxy(&mut w, c + Vec3::Y * 1.9, vec3(4.0, 0.2, 4.0), id), 2 => for k in 0..6 { boxy(&mut w, c + vec3(0.0, 0.125 * (k + 1) as f32, 0.3 * k as f32), vec3(2.0, 0.25 * (k + 1) as f32, 0.3), id) }, 3 => boxy(&mut w, c + Vec3::Y * 0.4, vec3(1.5, 0.8, 1.5), id), _ => {} } } }
    // a cell that holds somebody fast: the search for a way out runs again and again
    let cell = vec3(60.0, 0.0, 60.0); for (o, s) in [(vec3(0.5, 2.0, 0.0), vec3(0.3, 4.0, 1.6)), (vec3(-0.5, 2.0, 0.0), vec3(0.3, 4.0, 1.6)), (vec3(0.0, 2.0, 0.5), vec3(1.6, 4.0, 0.3)), (vec3(0.0, 2.0, -0.5), vec3(1.6, 4.0, 0.3)), (vec3(0.0, 1.95, 0.0), vec3(1.6, 0.2, 1.6))] { id += 1; boxy(&mut w, cell + o, s, id) }
    let mut r = Rng::new(11); let mut a: Vec<_> = (0..50).map(|k| (MoveState::spawn(if k < 4 { cell } else { vec3(r.range(-28.0, 28.0), 0.0, r.range(-28.0, 28.0)) }, 0.0, MoveMode::Ground), InputFrame::default(), CameraRig::default())).collect();
    let mut ev = Vec::with_capacity(64); let m = MoveMods::default(); let mut by = [0u64; 3];
    for t in 0..1800 { for (s, i, rig) in &mut a {
        if r.chance(0.03) { i.yaw = r.range(-3.1, 3.1); i.pitch = r.range(-0.8, 0.8); i.mv = vec2(r.range(-1.0, 1.0), r.range(-0.2, 1.0)); i.sprint = r.chance(0.5) } i.jump_pressed = r.chance(0.02); i.crouch_pressed = r.chance(0.01);
        ev.clear(); let n0 = N.get(); step(s, i, &w, &m, 1.0 / 60.0, &mut ev); let n1 = N.get();
        rig.update(&CamInput { pos: s.pos, yaw: s.yaw, pitch: s.pitch, mode: s.mode, crouch: s.crouch, sprint: s.sprinting, ads: 0.0, scoped: false, building: false, fov_deg: 80.0, kick: Vec2::ZERO, vel: s.vel }, &w, 1.0 / 60.0); let n2 = N.get();
        std::hint::black_box(aim(s, 0.0, &w, 300.0)); let n3 = N.get();
        // the first seconds may grow the buffers
        if t >= 300 { by[0] += n1 - n0; by[1] += n2 - n1; by[2] += n3 - n2 } } }
    println!("allocations over 1500 ticks x 50 actors: step {}, camera {}, aim {}", by[0], by[1], by[2]); assert_eq!(by, [0; 3]);
}
