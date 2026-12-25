//! Shoals in the shallows of the real island.
mod common;
use common::*;
use pal_living::{animals::Beast, fish::*};
use std::sync::{Arc, OnceLock};

fn island() -> Set { static W: OnceLock<Arc<WorldData>> = OnceLock::new(); let w = W.get_or_init(|| { let mut w = pal_world::generate(1, reg()); furnish(&mut w, reg(), 1); Arc::new(w) }).clone();
    let mut s = Sim::new(w, reg(), &SimConfig { seed: 3, bots: 1, ground_start: true }); for a in &mut s.actors { a.mv = pal_move::MoveState::spawn(vec3(0.0, 150.0, 0.0), 0.0, MoveMode::Ground); a.bot = false } s.storm.active = false; s.phase = Phase::Playing; let l = Living::new(&s, reg()); Set { s, l, ev: vec![] } }
fn seen(t: &Set, eye: Vec3, alpha: f32) -> Vec<Beast> { let mut v = vec![]; t.l.animals.fish.draw(eye, 300.0, alpha, |b| v.push(b)); v }
fn bodies(t: &Set, eye: Vec3) -> Vec<Beast> { let (a, b) = (reg().id(NAMES[0]), reg().id(NAMES[2])); seen(t, eye, 0.0).into_iter().filter(|x| x.mesh == a || x.mesh == b).collect() }
fn step(t: &mut Set, n: usize) { for _ in 0..n { t.s.tick += 1; t.l.animals.fish.step(&t.s); } }

/// In every shoal every fish is always under water, over the ground and inside nothing, on its round and when all burst apart.
#[test] fn they_stay_in_the_water() {
    let mut t = island(); let s = t.l.animals.fish.shoals.clone(); println!("{} shoals, {} fish, the first at {:?}", s.len(), s.iter().map(|s| s.n).sum::<usize>(), s.iter().take(6).map(|s| (s.at.round(), s.out)).collect::<Vec<_>>()); assert!(s.len() >= 15); let hf = t.s.world.clone(); let (mut top, mut low) = (f32::MIN, f32::MAX);
    for round in 0..50 { if round % 10 == 5 { for s in &s { t.s.events.push(GameEvent::Explosion { pos: s.at, radius: 3.0 }) } } step(&mut t, 1); t.s.events.clear(); step(&mut t, 70); for a in &s { for b in bodies(&t, a.at) { let g = hf.terrain.hf.height(b.pos.x, b.pos.z); top = top.max(b.pos.y); low = low.min(b.pos.y - g) } } }
    println!("highest {top:.2} m, closest to the ground {low:.2} m"); assert!(top < -0.12 && low > 0.06); assert!(seen(&t, vec3(0.0, 150.0, 0.0), 0.0).is_empty(), "nothing far away");
}
#[test] fn they_burst_apart_and_gather_again() {
    let mut t = island(); let at = t.l.animals.fish.shoals[0].at; let wide = |t: &Set| { let b = bodies(t, at); let ids = b.iter().min_by(|x, y| x.pos.distance(at).total_cmp(&y.pos.distance(at))).map(|b| b.id).unwrap(); let _ = ids; let near: Vec<Vec3> = b.iter().filter(|b| b.pos.distance(at) < 14.0).map(|b| b.pos).collect(); let m = near.iter().sum::<Vec3>() / near.len() as f32; near.iter().map(|p| p.distance(m)).fold(0.0, f32::max) };
    step(&mut t, 300); let quiet = wide(&t); t.s.actors[0].mv.pos = vec3(at.x, -1.0, at.z); let mut k = 0; while t.l.animals.fish.shoals[0].fled.is_none() && k < 60 * 40 { step(&mut t, 1); k += 1 } assert!(k < 60 * 40, "somebody stands in the middle of their round"); step(&mut t, 80); let apart = wide(&t); t.s.actors[0].mv.pos = vec3(0.0, 150.0, 0.0); step(&mut t, 60 * 19); let again = wide(&t); println!("{quiet:.2} m from the middle, {apart:.2} when frightened, {again:.2} afterwards"); assert!(quiet < 1.6 && apart > quiet + 0.8 && again < 1.6); assert!(t.l.animals.fish.shoals[0].fled.is_none());
    // a bullet in the water, somebody dry on the pier above
    t.s.actors[0].mv.pos = at + Vec3::Y * 4.0; step(&mut t, 600); assert!(t.l.animals.fish.shoals[0].fled.is_none()); let mid = bodies(&t, at)[0].pos; t.s.events.push(GameEvent::Impact { pos: vec3(mid.x, 0.0, mid.z), nrm: Vec3::Y, surface: Surface::Water }); step(&mut t, 1); assert!(t.l.animals.fish.shoals.iter().any(|s| s.fled.is_some()));
}
/// No jumps in place or turn, not even when they are frightened again while they gather.
#[test] fn they_move_smoothly() {
    let mut t = island(); let at = t.l.animals.fish.shoals[1].at; let (mut last, mut fast, mut slow, mut turn): (Vec<Beast>, f32, f32, f32) = (vec![], 0.0, 0.0, 0.0);
    for k in 0..60 * 60 { if k == 1500 || k == 2350 { t.s.events.push(GameEvent::Explosion { pos: at, radius: 3.0 }) } step(&mut t, 1); t.s.events.clear(); let now = bodies(&t, at); for b in &now { if let Some(a) = last.iter().find(|a| a.id == b.id) { let v = a.pos.distance(b.pos) * 60.0; fast = fast.max(v); if k < 1500 { slow = slow.max(v) } turn = turn.max(a.rot.angle_between(b.rot)) } } last = now }
    println!("{slow:.2} m/s in quiet, {fast:.2} at most, turned by {turn:.2} rad a tick at most"); assert!(slow < 1.2 && fast < 14.0 && turn < 1.2);
}
#[test] fn the_same_twice_and_cheap() { let go = || { let mut t = island(); let mut h = 0u64; let c = std::time::Instant::now(); for k in 0..3000u32 { let w = &t.l.animals.fish.shoals; let p = w[(k / 90) as usize % w.len()].at; t.s.actors[0].mv.pos = p; step(&mut t, 1); t.l.animals.fish.hash(&mut |x| h = h.rotate_left(5) ^ x) } (h, c.elapsed().as_secs_f32() / 3000.0 * 1e6) }; let (a, b) = (go(), go()); println!("{:.1} microseconds a step", a.1.min(b.1)); assert_eq!(a.0, b.0); assert!(a.1.min(b.1) < 60.0); }
