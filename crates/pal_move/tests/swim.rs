//! Swimming as numbers: every test prints what it measured.
use pal_core::{math::*, phys::*, *};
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

const DT: f32 = 1.0 / 60.0;
/// Sea level 0 over a bottom given by `f`, 1 m grid, 128 m across.
fn sea(f: impl Fn(f32, f32) -> f32) -> PhysWorld { let mut h = HeightField::flat(129, 1.0, 0.0); for j in 0..129 { for i in 0..129 { let p = h.origin + vec2(i as f32, j as f32); h.h[j * 129 + i] = f(p.x, p.y) } } PhysWorld::new(h) }
fn boxy(w: &mut PhysWorld, c: Vec3, s: Vec3, id: u32) { w.add(&Shape::boxy(Vec3::ZERO, s), c, Quat::IDENTITY, 1.0, Owner::Object(id)); }
/// The game's dock: deck top 1.3 m above the water, 0.26 m thick, on four piles. Its near edge is at z = `edge`, it reaches towards -Z.
fn dock(w: &mut PhysWorld, edge: f32) { boxy(w, vec3(0.0, 1.17, edge - 2.5), vec3(5.0, 0.26, 5.0), 1); for (k, x) in [-2.3f32, 2.3].into_iter().enumerate() { for z in [1.25f32, 3.75] { boxy(w, vec3(x, -0.9, edge - z), vec3(0.3, 4.0, 0.3), 2 + k as u32) } } }
fn wet_rig() -> CameraRig { let mut r = CameraRig::default(); r.water = Some(0.0); r }
struct T { s: MoveState, i: InputFrame, ev: Vec<MoveEvent>, steps: usize, log: Vec<(usize, WaterEvent, f32)>, n: usize }
impl T {
    fn new(p: Vec3) -> T { T { s: MoveState::spawn(p, 0.0, MoveMode::Ground), i: InputFrame::default(), ev: vec![], steps: 0, log: vec![], n: 0 } }
    fn tick(&mut self, w: &PhysWorld) { self.ev.clear(); step(&mut self.s, &self.i, w, &MoveMods::default(), DT, &mut self.ev); self.i.jump_pressed = false; self.n += 1; assert!(self.s.pos.is_finite() && self.s.vel.is_finite());
        if self.s.swimming { self.steps += self.ev.iter().filter(|e| matches!(e, MoveEvent::Footstep { .. })).count() } for e in self.s.water_events(7).into_iter().flatten() { self.log.push((self.n, e, self.s.swim.phase)) } }
    fn run(&mut self, w: &PhysWorld, n: usize) { for _ in 0..n { self.tick(w) } }
    fn hs(&self) -> f32 { vec2(self.s.vel.x, self.s.vel.z).length() }
    fn swim(sprint: bool, w: &PhysWorld, z: f32) -> T { let mut t = T::new(vec3(0.0, -SWIM_DEPTH, z)); t.run(w, 10); assert!(t.s.swimming); t.i.mv = Vec2::Y; t.i.sprint = sprint; t }
}
fn inside(w: &PhysWorld, p: Vec3) -> f32 { let mut c = vec![]; w.capsule_contacts(p + Vec3::Y * (STEP_UP + RADIUS), p + Vec3::Y * (HEIGHT - RADIUS), RADIUS, &mut c, |_| false); c.iter().map(|c| c.depth).fold(0.0, f32::max) }

#[test] fn speeds_cycles_and_surges() {
    for (name, bottom) in [("near the shore", -1.6), ("deep", -8.0)] { let w = sea(|_, _| bottom); let mut mean = [0.0; 2];
        for (k, sprint) in [false, true].into_iter().enumerate() {
            let mut t = T::swim(sprint, &w, 50.0); t.run(&w, 180); t.log.clear(); let (z0, n) = (t.s.pos.z, 600); let (mut lo, mut hi) = (99f32, 0f32); for _ in 0..n { t.tick(&w); lo = lo.min(t.hs()); hi = hi.max(t.hs()) }
            let v = (z0 - t.s.pos.z) / (n as f32 * DT); mean[k] = v; let left: Vec<_> = t.log.iter().filter(|l| matches!(l.1, WaterEvent::Stroke { left: true, .. })).map(|l| l.0).collect(); let cycle = (left[left.len() - 1] - left[0]) as f32 * DT / (left.len() - 1) as f32;
            println!("{name}, {}: {v:.2} m/s, surging {lo:.2}..{hi:.2} (+-{:.0} %), cycle {cycle:.2} s, effort {:.2}", if sprint { "fast" } else { "normal" }, (hi - lo) / v * 50.0, t.s.swim.effort);
            assert!((cycle - SWIM_CYCLE[1 + k]).abs() < 0.02 && (0.05..0.25).contains(&((hi - lo) / v * 0.5))); assert!((t.s.pos.y + SWIM_DEPTH).abs() < 1e-4 && t.s.sprinting == sprint && t.steps == 0);
        } assert!(mean[1] > mean[0] * 1.3) }
    let w = sea(|_, _| -8.0); let mut t = T::swim(false, &w, 0.0); t.i.mv = Vec2::ZERO; t.run(&w, 60); let p = t.s.swim.phase; let mut turned = 0.0; let mut last = p; for _ in 0..600 { t.tick(&w); turned += (t.s.swim.phase - last).rem_euclid(1.0); last = t.s.swim.phase }
    println!("treading: cycle {:.2} s, effort {}, strokes sent {}", 10.0 / turned, t.s.swim.effort, t.log.iter().filter(|l| matches!(l.1, WaterEvent::Stroke { .. })).count()); assert!((10.0 / turned - SWIM_CYCLE[0]).abs() < 0.02 && t.s.swim.effort == 0.0);
}
#[test] fn starts_stops_and_turns_have_weight_but_no_delay() {
    let w = sea(|_, _| -8.0); let mut t = T::swim(false, &w, 0.0); t.tick(&w); let first = t.hs(); assert!(first > 0.03, "moves on the first tick: {first}"); t.run(&w, 299); let top = { let mut s = 0.0; for _ in 0..66 { t.tick(&w); s += t.hs() } s / 66.0 };
    let mut u = T::swim(false, &w, 0.0); let mut up = 0; while u.hs() < top * 0.8 { u.tick(&w); up += 1 } t.i.mv = Vec2::ZERO; let z = t.s.pos.z; let mut half = 0; while t.hs() > top * 0.5 { t.tick(&w); half += 1 } t.run(&w, 600); let glide = z - t.s.pos.z;
    let mut q = T::swim(false, &w, 0.0); q.run(&w, 240); q.i.yaw = std::f32::consts::FRAC_PI_2; let mut turn = 0; while q.s.vel.x > -top * 0.8 { q.tick(&w); turn += 1; assert!(turn < 120) }
    println!("first tick {first:.3} m/s; 80 % of {top:.2} m/s after {:.2} s; let go: half speed after {:.2} s, glides {glide:.2} m; 90 degree turn {:.2} s", up as f32 * DT, half as f32 * DT, turn as f32 * DT);
    assert!((0.15..0.6).contains(&(up as f32 * DT)) && (0.3..0.6).contains(&(half as f32 * DT)) && (0.8..2.2).contains(&glide) && turn as f32 * DT < 0.7);
}
#[test] fn strokes_alternate_on_the_phase() {
    let w = sea(|_, _| -8.0); let mut t = T::swim(true, &w, 40.0); t.run(&w, 900); let s: Vec<_> = t.log.iter().filter_map(|l| if let WaterEvent::Stroke { left, effort, pos, .. } = l.1 { Some((left, effort, pos, l.2)) } else { None }).collect(); assert!(s.len() > 30);
    for p in s.windows(2) { assert_ne!(p[0].0, p[1].0) } for (left, effort, pos, phase) in &s { let past = if *left { *phase } else { phase - 0.5 }; assert!((0.0..0.03).contains(&past) && *effort > 0.1 && pos.y == 0.0) } println!("{} strokes, strictly left/right, each on the tick after phase 0.0 / 0.5", s.len());
}
#[test] fn a_bumpy_shallow_bottom_does_not_flicker() {
    // the bottom swings 5 cm around the depth at which the feet touch
    let w = sea(|x, z| if z > 45.0 { -3.0 } else { -SWIM_DEPTH + 0.05 * (x * 1.7).sin() + 0.05 * (z * 1.3).sin() }); let mut t = T::swim(false, &w, 50.0); t.run(&w, 1500);
    let flips = t.log.iter().filter(|l| !matches!(l.1, WaterEvent::Stroke { .. })).count(); println!("{:.0} m over the bumps: {flips} changes between swimming and walking (first arrival included)", 50.0 - t.s.pos.z); assert!(flips <= 1 && t.s.pos.z < 0.0);
}
/// Swim at the dock and press jump when the edge is `gap` ahead of the body's axis. Returns whether one stands on the deck afterwards, seconds from the press.
fn board(gap: f32, sprint: bool, turn: f32) -> (bool, f32) {
    let mut w = sea(|_, _| -4.0); dock(&mut w, 0.0); let mut t = T::swim(sprint, &w, 8.0); while t.s.pos.z > gap { t.tick(&w) } let mut n = 0; t.i.jump_pressed = true; t.i.yaw = turn;
    let mut on = false; for _ in 0..90 { let (y, d0) = (t.s.pos.y, inside(&w, t.s.pos)); t.tick(&w); n += 1; assert!(t.s.pos.y - y < 0.25, "rises like a jump, not a teleport"); assert!(inside(&w, t.s.pos) < d0.max(0.05), "in the wood at gap {gap}"); if t.s.grounded && (t.s.pos.y - 1.3).abs() < 0.02 { on = true; break } if t.s.swimming && n > 20 { break } } (on, n as f32 * DT)
}
#[test] fn climbs_onto_a_dock() {
    for sprint in [false, true] { for turn in [0.0f32, 0.6] { let mut out = String::new(); let mut bad = vec![]; for gap in [0.9, 0.8, 0.7, 0.6, 0.5, 0.45, 0.39, 0.3, 0.2, 0.1, 0.05] { let (on, s) = board(gap, sprint, turn); out += &format!(" {gap}: {}", if on { format!("{s:.2} s") } else { "WET".into() }); if !on { bad.push(gap) } }
        println!("dock 1.3 m, sprint {sprint}, {:.0} deg off, distance at the jump -> on deck after:{out}", turn.to_degrees()); assert!(bad.is_empty(), "{bad:?}") } }
}
#[test] fn never_through_a_dock_from_below() {
    let mut w = sea(|_, _| -4.0); dock(&mut w, 0.0); let mut top = f32::MIN; for k in 0..60 { let mut t = T::new(vec3(-1.8 + 0.06 * k as f32, -SWIM_DEPTH, -0.5 - 0.06 * k as f32)); t.i.yaw = k as f32; t.i.mv = Vec2::Y * (k % 2) as f32 * 0.2; t.run(&w, 5); for j in 0..60 { t.i.jump_pressed = j % 9 == 0; t.tick(&w); if t.s.pos.z < -0.1 && t.s.pos.x.abs() < 2.4 && t.s.pos.z > -4.9 { top = top.max(t.s.pos.y + HEIGHT) } } }
    println!("highest head under the deck: {top:.2} m, underside at 1.04 m"); assert!(top < 1.04 + 0.06);
    // a deck with a roof too low to stand under is no way out
    let mut w = sea(|_, _| -4.0); dock(&mut w, 0.0); boxy(&mut w, vec3(0.0, 2.3, -2.5), vec3(5.0, 0.2, 5.0), 9); let mut t = T::swim(false, &w, 3.0); while t.s.pos.z > 0.6 { t.tick(&w) } t.i.jump_pressed = true; let mut hi = f32::MIN; for _ in 0..60 { t.tick(&w); hi = hi.max(t.s.pos.y) } println!("under a low roof: feet reach {hi:.2} m, an ordinary hop"); assert!(hi < 0.4);
}
#[test] fn walks_and_jumps_out_onto_a_bank() {
    for (name, slope, jump) in [("gentle bank", 0.25f32, false), ("steep bank", 0.7, false), ("steep bank with a jump", 0.7, true)] {
        let w = sea(|_, z| ((-z) * slope).clamp(-4.0, 4.0)); let mut t = T::swim(false, &w, 5.0); let mut n = 0; let mut slow = 99f32; let mut asked = false; while t.s.pos.y < 0.3 { if jump && !asked && t.s.swim.under < 1.0 { t.i.jump_pressed = true; asked = true } t.tick(&w); n += 1; if n > 20 { slow = slow.min(t.hs()) } assert!(n < 900, "{name}: stuck at {}", t.s.pos) }
        t.run(&w, 20); println!("{name}: dry after {:.2} s, never slower than {slow:.2} m/s", n as f32 * DT); assert!(!t.s.swimming && !t.s.swim.afloat && slow > 0.8 && t.log.iter().filter(|l| matches!(l.1, WaterEvent::Exit { .. })).count() >= 1);
    }
}
#[test] fn dolphin_leaps_are_faster_but_cannot_stack() {
    for bottom in [-1.6, -8.0] { for sprint in [false, true] { let w = sea(|_, _| bottom); let go = |every: usize| { let mut t = T::swim(sprint, &w, 55.0); t.run(&w, 240); let z = t.s.pos.z; t.log.clear(); let mut air = 0; for k in 0..720 { t.i.jump_pressed = every > 0 && k % every == 0; t.tick(&w); air += !t.s.grounded as u32 } if every == 1 { println!("  jumping whenever possible: {} jumps, {:.0} % of the time in the air", t.log.iter().filter(|l| matches!(l.1, WaterEvent::Exit { .. })).count(), air as f32 / 7.2); assert!(air > 300) } (z - t.s.pos.z) / 12.0 };
        let swim = go(0); let hop = [1usize, 25, 45, 60].map(go); println!("bottom {bottom} m, sprint {sprint}: swimming {swim:.2} m/s, hopping {:.2?}", hop); for h in hop { assert!(h > swim && h <= 9.5) } } }
}
#[test] fn events_and_state_around_a_fall() {
    let w = sea(|_, _| -6.0); let mut t = T::new(vec3(0.0, 5.0, 0.0)); while !t.s.swimming { t.tick(&w) } let Some((_, WaterEvent::Enter { actor, pos, speed }, _)) = t.log.first().copied() else { panic!("no entry: {:?}", t.log) };
    println!("fell 6.1 m to the floating depth: enters at {speed:.1} m/s; under {:.2} m, depth {:.2} m", t.s.swim.under, t.s.swim.depth); assert!(actor == 7 && pos.y == 0.0 && (15.5..17.5).contains(&speed) && t.log.len() == 1 && (t.s.swim.under - 4.9).abs() < 0.01 && (t.s.swim.depth - SWIM_DEPTH).abs() < 1e-3);
    t.run(&w, 10); t.i.jump_pressed = true; t.tick(&w); assert!(matches!(t.log.last(), Some((_, WaterEvent::Exit { jumped: true, .. }, _)))); t.run(&w, 90); assert!(matches!(t.log.last(), Some((_, WaterEvent::Enter { .. }, _))) && t.log.len() == 3, "{:?}", t.log);
    let dry = sea(|_, _| 2.0); let mut t = T::new(vec3(0.0, 2.0, 0.0)); t.i.mv = Vec2::Y; t.run(&dry, 60); assert!(t.log.is_empty() && t.s.swim == SwimState { phase: 0.0, effort: 0.0, depth: 0.0, under: 0.0, level: 0.0, afloat: false });
}
#[test] fn camera_stays_above_the_surface() {
    let w = sea(|_, _| -8.0); let t = T::swim(false, &w, 0.0); let s = t.s; let view = |rig: &mut CameraRig, pitch: f32| rig.update(&CamInput { pos: s.pos, yaw: 0.0, pitch, mode: s.mode, crouch: false, sprint: false, ads: 0.0, scoped: false, building: false, fov_deg: 80.0, kick: Vec2::ZERO, vel: Vec3::ZERO }, &w, DT);
    let (mut rig, mut dry) = (wet_rig(), CameraRig::default()); let (mut low, mut off, mut step) = (9f32, 0f32, 0f32); let mut last = None; let mut at = vec![];
    for k in -1440..=1440 { let p = -(k as f32 / 1440.0) * 1.5; let c = view(&mut rig, p); let d = view(&mut dry, p); low = low.min(c.pos.y); let l = c.rot * Vec3::NEG_Z; let o = d.pos - c.pos; off = off.max((o - l * o.dot(l)).length()); if let Some(q) = last { step = step.max(c.pos.distance(q)) } last = Some(c.pos); if k % 240 == 0 { at.push((-(p.to_degrees()) as i32, (c.pos.y * 100.0).round() / 100.0)) } }
    println!("pitch sweep: lowest camera {low:.3} m above the water, {:.4} m off the dry view line, largest step {step:.3} m per frame", off); let mut out = String::new(); for p in [-40.0f32, -10.0, 0.0, 5.0, 10.0, 20.0, 40.0] { let mut r = wet_rig(); let mut c = view(&mut r, p.to_radians()); for _ in 0..60 { c = view(&mut r, p.to_radians()) } let sh = s.pos + vec3(shoulder_offset(false).0, shoulder_offset(false).1, 0.0); out += &format!(" {p}deg {:.2} m;", c.pos.distance(sh)) } println!("boom length by pitch (up is +):{out}"); assert!(low >= 0.299 && off < 0.002);
    // a landing dip and full shake must not duck it under either
    let mut r = wet_rig(); let mut low = 9f32; for k in 0..240 { if k % 60 == 5 { r.land(20.0); r.add_trauma(1.0) } low = low.min(view(&mut r, 0.35).pos.y) } println!("with the biggest dip and shake: {low:.3} m"); assert!(low > 0.08);
}
#[test] fn swimming_does_not_allocate() {
    let mut w = sea(|x, z| -1.2 + (x * 0.4).sin() + (z * 0.3).cos()); dock(&mut w, 0.0); let mut r = Rng::new(5); let mut a: Vec<_> = (0..30).map(|_| (MoveState::spawn(vec3(r.range(-12.0, 12.0), 0.0, r.range(-12.0, 12.0)), 0.0, MoveMode::Ground), InputFrame::default(), wet_rig())).collect(); let mut ev = Vec::with_capacity(64); let (mut n, mut wet) = (0, 0);
    for t in 0..1500 { for (s, i, rig) in &mut a { if r.chance(0.03) { i.yaw = r.range(-3.1, 3.1); i.mv = vec2(r.range(-1.0, 1.0), r.range(-0.2, 1.0)); i.sprint = r.chance(0.5) } i.jump_pressed = r.chance(0.05); ev.clear(); let n0 = N.get(); step(s, i, &w, &MoveMods::default(), DT, &mut ev); std::hint::black_box(s.water_events(1)); rig.update(&CamInput { pos: s.pos, yaw: s.yaw, pitch: 0.2, mode: s.mode, crouch: false, sprint: false, ads: 0.0, scoped: false, building: false, fov_deg: 80.0, kick: Vec2::ZERO, vel: s.vel }, &w, DT); if t >= 300 { n += N.get() - n0; wet += s.swimming as u32 } } }
    println!("{n} allocations in 1200 ticks x 30 actors, {:.0} % of the time afloat", wet as f32 / 360.0); assert!(n == 0 && wet > 3000);
}
#[test] fn the_same_input_gives_the_same_swim() {
    let run = || { let mut w = sea(|x, z| -1.3 + (x * 0.4).sin() + (z * 0.3).cos()); dock(&mut w, 0.0); let mut r = Rng::new(9); let mut t = T::new(vec3(0.0, 1.0, 6.0)); for _ in 0..3000 { if r.chance(0.04) { t.i.yaw = r.range(-3.1, 3.1); t.i.mv = vec2(r.range(-1.0, 1.0), r.range(-0.2, 1.0)); t.i.sprint = r.chance(0.5) } t.i.jump_pressed = r.chance(0.04); t.tick(&w) } (t.s.pos.to_array().map(f32::to_bits), t.s.swim.phase.to_bits(), t.log.len()) }; assert_eq!(run(), run());
}
