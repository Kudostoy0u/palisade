//! Doors and searches never allocate once a match runs.
mod common;
use common::*;
use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell};
struct Count; thread_local! { static N: Cell<u64> = const { Cell::new(0) }; }
fn bump() { let _ = N.try_with(|n| n.set(n.get() + 1)); }
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { bump(); System.alloc(l) }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { System.dealloc(p, l) }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { bump(); System.realloc(p, l, n) }
}
#[global_allocator] static A: Count = Count;

#[test] fn doors_do_not_allocate() {
    let mut t = set(house(vec![]), &[vec3(0.0, 0.0, 1.2), vec3(0.0, 0.0, -1.2), vec3(0.2, 0.0, 6.0)]); let mut r = Rng::new(4); let (mut warm, mut n) = (0, 0); let mut opened = 0;
    for k in 0..6000 { let mut i = t.idle(); for a in 0..2 { if r.chance(0.1) { t.look(a, &mut i[a]); i[a].use_pressed = true } } i[2].mv = vec2(0.0, 1.0); i[2].sprint = true; i[2].yaw = if t.pos(2).z > 0.0 { 0.0 } else { std::f32::consts::PI }; if k % 200 == 0 { t.s.actors[2].mv.pos.z = 6.0 }
        let a = N.get(); t.l.assist(&t.s, &mut i, |a| a == 2); t.l.before(&mut t.s, &i); let b = N.get(); t.s.step(&i); let c = N.get(); t.l.after(&mut t.s); let d = N.get(); t.l.noises(|_, _, _| {}); if k < 1000 { warm += b - a + d - c } else { n += b - a + d - c }
        opened += t.s.events.iter().filter(|e| matches!(e, GameEvent::Living(LivingEvent::DoorOpen { .. }))).count(); t.s.events.clear() }
    println!("{opened} openings; {warm} allocations in the first 1000 ticks, {n} after"); assert!(opened > 50); assert_eq!(n, 0);
}
/// Forty things, a new one every 2 s. Only our own calls are counted; the lists of the sim get room first.
#[test] fn searching_does_not_allocate() {
    let o: Vec<WorldObject> = (0..40).map(|k| obj(["living/tool_bag", "living/cool_box", "clutter/fridge"][k % 3], vec3(k as f32 * 3.0 - 60.0, 0.0, 0.0), 0.0)).collect(); let mut t = set(world(o), &[vec3(-60.0, 0.0, -1.2)]); t.s.pickups.reserve(256); t.s.events.reserve(256); let mut n = 0; let mut done = 0;
    for k in 0..4800 { let to = t.l.stores.all[k / 120].pos; if k % 120 == 0 { t.s.actors[0].mv.pos = vec3(to.x, Y, to.z - 0.9) } let mut i = t.idle(); let d = to - t.s.actors[0].mv.eye(); i[0].yaw = (-d.x).atan2(-d.z); i[0].pitch = d.y.atan2(d.xz().length()); i[0].use_held = k % 120 > 20 && k % 120 < 100; i[0].use_pressed = k % 120 == 21;
        let a = N.get(); t.l.assist(&t.s, &mut i, |_| false); t.l.assist_search(&t.s, &mut i, |_| false); t.l.before(&mut t.s, &i); let b = N.get(); t.s.step(&i); let c = N.get(); t.l.after(&mut t.s); let d = N.get(); if k > 240 { n += b - a + d - c } done += t.s.events.iter().filter(|e| matches!(e, GameEvent::Living(LivingEvent::SearchDone { .. }))).count(); t.s.events.clear() }
    println!("{done} searches, {n} allocations"); assert!(done > 35, "{done}"); assert_eq!(n, 0);
}
/// Twenty trees, one after the other. The falls and the stumps have their room from the start.
#[test] fn falling_trees_do_not_allocate() {
    let o: Vec<WorldObject> = (0..20).map(|k| obj("nature/oak_a", vec3(k as f32 * 6.0 - 60.0, 0.0, -8.0), 0.0)).collect(); let mut t = set(world(o), &[Vec3::ZERO]); t.s.events.reserve(256); let mut n = 0; let mut down = 0;
    for k in 0..2400u32 { let i = t.idle(); t.l.before(&mut t.s, &i); t.s.step(&i); if k % 100 == 0 && k < 2000 { let object = k / 100; let pos = t.s.world.objects[object as usize].pos; t.s.events.push(GameEvent::ObjectDestroyed { object, pos, half: Vec3::ONE, surface: Surface::Wood }) } let a = N.get(); t.l.after(&mut t.s); n += N.get() - a; down += t.s.events.iter().filter(|e| matches!(e, GameEvent::Living(LivingEvent::TreeDown { .. }))).count(); t.s.events.clear() }
    println!("{down} trees down, {n} allocations"); assert_eq!(down, 20); assert_eq!(n, 0);
}
