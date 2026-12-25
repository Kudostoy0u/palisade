//! Several bots at the wheel at once: they share the roads, one planner and the same millisecond.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{bot::*, *};
use std::{sync::Arc, time::Instant};
use VehicleKind::*;

struct Run { end: Vec<(DriveState, f32)>, /// hits over 5 m/s, all cars together, and the hardest
    hits: usize, hardest: f32, hurt: f32, /// microseconds of processor time a tick for planner and drivers: mean, worst
    us: (f32, f32), /// the mean again by the clock on the wall, only to read
    wall: f32 }
/// Processor time this thread has used, microseconds. Unlike the clock on the wall it does not run on while others have the processor, so a busy machine cannot turn the limit red.
/// It sees nothing that is handed to other threads. Planner and drivers compute on this one alone today (alone on a machine both clocks agree); should that ever change, this measure has to change with it. QA yes, 24 Dec.
fn cpu_us() -> f64 {
    #[repr(C)] struct Time { s: i64, ns: i64 }
    unsafe extern "C" { fn clock_gettime(clock: i32, t: *mut Time) -> i32; }
    const THREAD: i32 = if cfg!(target_os = "macos") { 16 } else { 3 };
    let mut t = Time { s: 0, ns: 0 }; assert_eq!(unsafe { clock_gettime(THREAD, &mut t) }, 0, "no clock for this thread"); t.s as f64 * 1e6 + t.ns as f64 * 1e-3
}
/// Actor `i` drives car `i` to `goals[i]`; everybody at once until the last has arrived or given up.
fn run(s: &mut Sim, cars: &[Spot], goals: &[Vec3], nerve: impl Fn(usize) -> f32, secs: usize) -> Run {
    let map = DriveMap::build(s); let mut v = Vehicles::new(s, cars); let mut pl = Planner::new(); let mut d: Vec<Driver> = goals.iter().enumerate().map(|(i, g)| { assert!(v.board(s, i as u32, i as u32, Some(0)), "driver {i} does not get in"); let mut d = Driver::new(i as u32, nerve(i)); d.go(*g, 9.0); d }).collect();
    let full: f32 = v.cars.iter().map(|c| c.health).sum(); let mut o = Run { end: vec![(DriveState::Driving, 0.0); cars.len()], hits: 0, hardest: 0.0, hurt: 0.0, us: (0.0, 0.0), wall: 0.0 }; let mut ticks = 0;
    for t in 0..secs * 60 { if o.end.iter().all(|e| e.0 != DriveState::Driving) { break } ticks += 1; let mut i = idle(s); let (a, wall) = (cpu_us(), Instant::now()); pl.work(&map, 1500); for (k, d) in d.iter_mut().enumerate() { let q = d.tick(s, &v.cars[k], &map, &mut pl); i[k] = q.input; if o.end[k].0 == DriveState::Driving { o.end[k] = (q.state, t as f32 / 60.0) } } let us = (cpu_us() - a) as f32; o.us.0 += us; o.us.1 = o.us.1.max(us); o.wall += wall.elapsed().as_secs_f32() * 1e6;
        tick(&mut v, s, &mut i); for e in &s.events { if let GameEvent::Vehicle(VehicleEvent::Impact { speed, .. }) = e { if *speed > 5.0 { o.hits += 1; o.hardest = o.hardest.max(*speed) } } } s.events.clear(); for a in &mut s.actors { a.health = 100.0 } }
    o.us.0 /= ticks.max(1) as f32; o.wall /= ticks.max(1) as f32; o.hurt = full - v.cars.iter().map(|c| c.health).sum::<f32>(); o
}
fn show(what: &str, r: &Run) { println!("{what}: {:?}; {} hits over 5 m/s, hardest {:.1}, {:.0} damage; {:.0} us a tick, worst {:.0} (box)", r.end, r.hits, r.hardest, r.hurt, r.us.0, r.us.1) }
fn flat(people: usize) -> Sim { let r = reg(); let spots: Vec<Vec3> = (0..people.max(2)).map(|i| vec3(500.0 + i as f32 * 6.0, 0.0, 500.0)).collect(); arena_in(&r, common::world(&r, 32.0, |_, _| Y, true, &[]), &spots) }

/// Two cars on the same straight line towards each other.
#[test] fn head_on() {
    for (a, b) in [(Truck, Buggy), (Truck, Truck), (Buggy, Buggy)] { let mut s = flat(2); let cars = [spot(&s, a, 0.0, 0.0, 0.0), spot(&s, b, 0.0, -320.0, std::f32::consts::PI)]; let goals = [vec3(0.0, Y, -320.0), vec3(0.0, Y, 0.0)]; let r = run(&mut s, &cars, &goals, |_| 1.0, 90); show(&format!("{a:?} against {b:?}"), &r); assert!(r.end.iter().all(|e| e.0 == DriveState::Arrived) && r.hardest < 8.0) }
}
/// A bold driver behind a careful one, and past a car that somebody left on the road.
#[test] fn behind_and_past() {
    let mut s = flat(2); let cars = [spot(&s, Buggy, 0.0, 0.0, 0.0), spot(&s, Truck, 0.0, -14.0, 0.0)]; let g = vec3(0.0, Y, -500.0); let r = run(&mut s, &cars, &[g + Vec3::X * 12.0, g], |i| if i == 0 { 1.0 } else { 0.5 }, 90); show("bold behind careful", &r); assert!(r.end.iter().all(|e| e.0 == DriveState::Arrived) && r.hardest < 8.0);
    let mut s = flat(2); let cars = [spot(&s, Buggy, 0.0, 0.0, 0.0), spot(&s, Truck, 0.0, -120.0, 1.57)]; let r = run(&mut s, &cars, &[vec3(0.0, Y, -300.0)], |_| 1.0, 60); show("past a parked truck", &r); assert!(r.end[0].0 == DriveState::Arrived && r.hardest < 8.0);
}
/// Eight cars of a real match, each to where the next one stands, so that they meet. A quick check: plain boxes stand in for the props and what has none is left out, so most of the city is missing.
/// The same with the real meshes belongs to pal_qa (QA-054).
#[test] fn eight_on_the_island() {
    let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = Arc::new(pal_world::generate(1, &r)); let mut us = vec![]; let mut wall = vec![]; let mut home = vec![]; for seed in 1..=3 { let mut s = Sim::new(w.clone(), &r, &SimConfig { seed, bots: 8, ground_start: true }); s.storm.active = false; s.events.clear();
        let map = DriveMap::build(&s); let mut cars: Vec<Spot> = spawn::plan(seed, &s, &r).into_iter().filter(|c| !matches!(c.kind, Skiff | Plane) && map.part_at(c.pos) == map.mainland()).collect(); cars.sort_by(|a, b| a.pos.length_squared().total_cmp(&b.pos.length_squared())); cars.truncate(8); let goals: Vec<Vec3> = (0..8).map(|i| cars[(i + 1) % 8].pos).collect();
        let r = run(&mut s, &cars, &goals, |i| 0.7 + 0.04 * i as f32, 240); show(&format!("match {seed}"), &r); home.push(r.end.iter().filter(|e| e.0 == DriveState::Arrived).count()); us.push(r.us.0.round()); wall.push(r.wall.round()) }
    // all three matches first, then the verdict
    println!("NOTE: stand-in meshes, most of the city's houses are NOT in this run");
    println!("eight drivers and their routes, by match: {us:?} us of processor time a tick ({wall:?} by the clock), {home:?} arrive"); assert!(home.iter().all(|n| *n >= 7), "{home:?} of 8 arrive"); assert!(us.iter().all(|u| *u < 200.0), "{us:?} us a tick");
}
