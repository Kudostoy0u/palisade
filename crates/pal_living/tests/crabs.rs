//! Crabs on the beaches of the real island.
mod common;
use common::*;
use pal_living::{animals::Beast, crabs::*};
use std::sync::{Arc, OnceLock};

fn island() -> Set { static W: OnceLock<Arc<WorldData>> = OnceLock::new(); let w = W.get_or_init(|| { let mut w = pal_world::generate(1, reg()); furnish(&mut w, reg(), 1); Arc::new(w) }).clone();
    let mut s = Sim::new(w, reg(), &SimConfig { seed: 3, bots: 1, ground_start: true }); for a in &mut s.actors { a.mv = pal_move::MoveState::spawn(vec3(0.0, 150.0, 0.0), 0.0, MoveMode::Ground); a.bot = false } s.storm.active = false; s.phase = Phase::Playing; let l = Living::new(&s, reg()); Set { s, l, ev: vec![] } }
fn seen(t: &Set, eye: Vec3, alpha: f32) -> Vec<Beast> { let mut v = vec![]; t.l.animals.crabs.draw(eye, 300.0, alpha, |b| v.push(b)); v }
/// Only the crabs, everybody else stands still.
fn step(t: &mut Set, n: usize) { for _ in 0..n { t.s.tick += 1; t.l.animals.crabs.step(&t.s); } }

#[test] fn they_live_on_sand_by_the_sea() {
    let t = island(); let c = &t.l.animals.crabs.casts; let crabs: usize = c.iter().map(|c| seen(&t, c.at, 0.0).iter().filter(|b| b.mesh == reg().id(NAMES[3])).count()).sum(); println!("{} casts, about {crabs} crabs, the first at {:?}", c.len(), c.iter().take(6).map(|c| c.at.round()).collect::<Vec<_>>()); assert!(c.len() >= 20);
    for (i, a) in c.iter().enumerate() { assert!(c[..i].iter().all(|b| a.at.distance(b.at) > 40.0)); for b in seen(&t, a.at, 0.0).iter().filter(|b| b.mesh == reg().id(NAMES[3])) { let h = t.s.phys.raycast(b.pos + Vec3::Y, Vec3::NEG_Y, 1.3, |_| false).expect("a hole in the air"); assert!(h.pos.distance(b.pos) < 0.02 && h.owner == Owner::Terrain) } }
    assert!(seen(&t, vec3(0.0, 150.0, 0.0), 0.0).is_empty(), "nothing far away");
}
#[test] fn they_run_home_from_a_visitor_and_look_out_again() {
    let mut t = island(); let at = t.l.animals.crabs.casts[0].at; step(&mut t, 600); assert_eq!(t.l.animals.crabs.casts[0].mood, Mood::Out); let shells = |t: &Set| seen(t, at, 0.0).iter().filter(|b| b.mesh == reg().id(NAMES[0])).count(); let n = shells(&t); assert!(n >= 3);
    t.s.actors[0].mv.pos = at + vec3(9.0, 0.0, 0.0); step(&mut t, 60); assert_eq!(shells(&t), n, "9 m is far enough"); t.s.actors[0].mv.pos = at + vec3(4.0, 0.0, 0.0); let mut gone = 0; for k in 0..240 { step(&mut t, 1); if shells(&t) == 0 { gone = k + 1; break } } println!("{n} crabs gone after {:.2} s", gone as f32 / 60.0); assert!((20..110).contains(&gone));
    step(&mut t, 60 * 40); assert_eq!(shells(&t), 0, "not while somebody stands there"); t.s.actors[0].mv.pos = vec3(0.0, 150.0, 0.0); let mut back = 0; for k in 0..60 * 30 { step(&mut t, 1); if shells(&t) == n { back = k + 1; break } } println!("back after {:.1} s", back as f32 / 60.0); assert!(back > 0);
    t.s.events.push(GameEvent::Explosion { pos: at + Vec3::X * 30.0, radius: 4.0 }); step(&mut t, 1); assert_eq!(t.l.animals.crabs.casts[0].mood, Mood::Home); t.s.events.clear();
}
/// No jumps in place, turn or legs, in quiet and in flight; feet on the ground.
#[test] fn they_move_smoothly() {
    let mut t = island(); let at = t.l.animals.crabs.casts[1].at; let (mut last, mut fast, mut slow, mut turn, mut off): (Vec<Beast>, f32, f32, f32, f32) = (vec![], 0.0, 0.0, 0.0, 0.0);
    for k in 0..60 * 60 { if k == 1500 { t.s.actors[0].mv.pos = at + vec3(3.0, 0.0, 0.0) } if k == 1700 { t.s.actors[0].mv.pos = vec3(0.0, 150.0, 0.0) } step(&mut t, 1); let now = seen(&t, at, 0.0); for b in &now { if let Some(a) = last.iter().find(|a| a.id == b.id) { fast = fast.max(a.pos.distance(b.pos) * 60.0); if b.mesh == reg().id(NAMES[0]) { slow = slow.max(if k < 1500 { a.pos.distance(b.pos) * 60.0 } else { 0.0 }); turn = turn.max(a.rot.angle_between(b.rot)) } }
        if b.mesh == reg().id(NAMES[0]) { let g = t.s.phys.ground(b.pos.x, b.pos.z); off = off.max(b.pos.y - g) } } last = now }
    println!("{slow:.2} m/s in quiet, {fast:.2} in flight with the legs, turned by {turn:.2} rad a tick at most, at most {:.0} mm over the sand", off * 1e3); assert!(slow < 1.9 && fast < 4.5 && turn < 0.35); assert!(off < 0.05);
}
#[test] fn the_same_twice_and_cheap() { let go = || { let mut t = island(); let mut h = 0u64; let c = std::time::Instant::now(); for k in 0..3000u32 { let w = &t.l.animals.crabs.casts; let p = w[(k / 90) as usize % w.len()].at; t.s.actors[0].mv.pos = p; step(&mut t, 1); t.l.animals.crabs.hash(&mut |x| h = h.rotate_left(5) ^ x) } (h, c.elapsed().as_secs_f32() / 3000.0 * 1e6) }; let (a, b) = (go(), go()); println!("{:.1} microseconds a step", a.1.min(b.1)); assert_eq!(a.0, b.0); assert!(a.1.min(b.1) < 60.0); }
