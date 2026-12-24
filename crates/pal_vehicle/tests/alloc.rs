//! Driving allocates no memory per tick, neither the vehicles nor a bot at the wheel. A new route may.
mod common;
use common::*;
use pal_core::*;
use pal_vehicle::{bot::*, *};
use std::{alloc::{GlobalAlloc, Layout, System}, cell::Cell};

thread_local! { static N: Cell<usize> = const { Cell::new(0) } }
struct Count;
fn one() { let _ = N.try_with(|n| n.set(n.get() + 1)); }
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 { one(); unsafe { System.alloc(l) } }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) { unsafe { System.dealloc(p, l) } }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 { one(); unsafe { System.realloc(p, l, n) } }
}
#[global_allocator] static A: Count = Count;
fn count<T>(f: impl FnOnce() -> T) -> (T, usize) { let a = N.with(|n| n.get()); let r = f(); (r, N.with(|n| n.get()) - a) }

#[test] fn no_memory_per_tick() {
    for kind in [VehicleKind::Truck, VehicleKind::Buggy] {
        let trees: Vec<Thing> = (0..40).map(|i| ("tree", vec3(if i % 2 == 0 { 9.0 } else { -9.0 }, 0.0, -20.0 * i as f32), 0.0, 0.0)).collect(); let r = reg(); let mut s = arena_in(&r, common::world(&r, 32.0, |x, z| Y + (x * 0.05).sin() + (z * 0.04).sin() * 1.5, true, &trees), &[vec3(4.0, 0.0, 0.0), vec3(500.0, 0.0, 500.0)]);
        // the collision world of pal_core makes a list for each 8 m of ground at the first visit, about one every 8 ticks: that is done beforehand here
        let all: Vec<_> = (0..24).map(|i| s.phys.add(&Shape::boxy(Vec3::ZERO, vec3(80.0, 40.0, 1700.0)), vec3(0.0, Y, -400.0), Quat::IDENTITY, 1.0, phys::Owner::Prop(9000 + i))).collect(); for c in all { s.phys.remove(c) }
        let at = spot(&s, kind, 0.0, 0.0, 0.0); let far = spot(&s, VehicleKind::Buggy, 30.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at, far]); assert!(v.board(&mut s, 0, 0, Some(0))); let map = DriveMap::build(&s); let mut pl = Planner::new(); let mut d = Driver::new(0, 1.0); d.go(vec3(0.0, Y, -700.0), 9.0);
        let (mut car, mut bot, mut worst) = (0, 0, vec![]); for t in 0..1800 { let mut i = idle(&s); let busy = pl.busy(0); pl.work(&map, 1500); let (o, a) = count(|| d.tick(&s, &v.cars[0], &map, &mut pl)); if o.state != DriveState::Driving { println!("{kind:?} arrives after {t} ticks"); break } i[0] = o.input; let ((), b) = count(|| v.before(&mut s, &mut i)); s.step(&i); let ((), c) = count(|| v.after(&mut s)); s.events.clear();
            // two seconds to fill the buffers once
            if t >= 120 { car += b + c; if !busy { bot += a } if a + b + c > 0 { worst.push((t, a, b, c, busy)) } } }
        println!("{kind:?}: vehicles {car}, driver {bot} allocations; ticks with any (tick, driver, before, after, route under way): {:?}", &worst[..worst.len().min(12)]); assert_eq!((car, bot), (0, 0));
    }
}
