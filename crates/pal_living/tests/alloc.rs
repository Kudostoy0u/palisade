//! Doors never allocate once a match runs.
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
