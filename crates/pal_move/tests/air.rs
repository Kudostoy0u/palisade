//! Free fall and glider: speeds, how quickly they answer, that nothing jerks, that nobody gains height, and how far one gets from the Courier.
use pal_core::{math::*, phys::*, *};
use pal_move::*;
const DT: f32 = 1.0 / 60.0;
struct A { s: MoveState, i: InputFrame, w: PhysWorld, ev: Vec<MoveEvent> }
impl A {
    fn new(y: f32, mode: MoveMode) -> A { A { s: MoveState::spawn(vec3(0.0, y, 0.0), 0.0, mode), i: InputFrame::default(), w: PhysWorld::new(HeightField::flat(257, 16.0, 0.0)), ev: vec![] } }
    fn keys(mut self, x: f32, y: f32, pitch: f32) -> A { self.i.mv = vec2(x, y); self.i.pitch = pitch; self }
    fn tick(&mut self) { step(&mut self.s, &self.i, &self.w, &MoveMods::default(), DT, &mut self.ev); self.i.jump_pressed = false }
    fn run(&mut self, secs: f32) { for _ in 0..(secs * 60.0).round() as usize { self.tick() } }
    fn over(&self) -> f32 { vec2(self.s.vel.x, self.s.vel.z).length() }
}
#[test] fn steady_speeds() {
    for (name, mode, x, y, pitch, over, down) in [("hands off", MoveMode::Skydive, 0., 0., 0., 0., 28.), ("hands off, looking down", MoveMode::Skydive, 0., 0., -1.4, 0., 28.), ("track", MoveMode::Skydive, 0., 1., 0., 26., 22.), ("track, looking at the ground ahead", MoveMode::Skydive, 0., 1., -0.6, 26., 22.), ("dive", MoveMode::Skydive, 0., 1., -1.4, 14., 50.), ("brake", MoveMode::Skydive, 0., -1., 0., 8., 25.), ("side", MoveMode::Skydive, 1., 0., 0., 18., 27.),
        ("glide", MoveMode::Glide, 0., 1., -0.2, 20., 6.5), ("glide, hands off", MoveMode::Glide, 0., 0., 0., 0., 6.), ("glide, reverse", MoveMode::Glide, 0., -1., 0., 18., 6.5), ("nose down", MoveMode::Glide, 0., 1., -1.2, 24., 13.), ("glide sideways", MoveMode::Glide, 1., 0., 0., 18., 6.)] {
        let mut a = A::new(950.0, mode).keys(x, y, pitch); a.run(7.0); println!("AIR {name}: {:.1} over the ground, {:.1} down", a.over(), -a.s.vel.y);
        assert!((-a.s.vel.y - down).abs() < 0.8, "{name}: {:.2}", -a.s.vel.y); assert!((a.over() - over).abs() < 0.6, "{name}: {:.2}", a.over()) }
}
/// Every change of mind in free fall: three quarters of it done after 0.3 s, and the speed never changes by a step.
#[test] fn answers_at_once_without_a_jerk() {
    for (name, a0, b0) in [("drop to track", (0., 0.), (0., 1.)), ("track to brake", (0., 1.), (0., -1.)), ("left to right", (-1., 0.), (1., 0.)), ("track to hands off", (0., 1.), (0., 0.))] {
        let mut a = A::new(950.0, MoveMode::Skydive).keys(a0.0, a0.1, 0.0); a.run(4.0); let v0 = a.s.vel; let mut z = A::new(950.0, MoveMode::Skydive).keys(b0.0, b0.1, 0.0); z.run(5.0); let v1 = z.s.vel; a.i.mv = vec2(b0.0, b0.1);
        let part = |a: &A| { let (d, w) = ((a.s.vel - v0).with_y(0.0), (v1 - v0).with_y(0.0)); d.dot(w) / w.length_squared() }; a.run(0.1); let p1 = part(&a); a.run(0.1); let p2 = part(&a); a.run(0.1); let p3 = part(&a); println!("AIR {name}: {:.0} % after 0.1 s, {:.0} % after 0.2 s, {:.0} % after 0.3 s", p1 * 100., p2 * 100., p3 * 100.); assert!(p3 > 0.7, "{name} {p3}") }
    // random keys and views: speed never jumps
    let mut r = Rng::new(5); let mut a = A::new(950.0, MoveMode::Skydive); let (mut dv, mut n) = (0.0f32, 0); for k in 0..60 * 200 { if k % 24 == 0 { a.i.mv = vec2(r.range(-1., 1.), r.range(-1., 1.)); a.i.pitch = r.range(-1.5, 0.6) } if r.chance(0.02) { a.i.yaw += r.range(-0.5, 0.5) } if r.chance(0.003) { a.i.jump_pressed = true } if a.s.pos.y < 500.0 { a.s.pos = vec3(0.0, 950.0, 0.0) } let v = a.s.vel; a.tick(); dv = dv.max((a.s.vel - v).length()); n += 1 } println!("AIR random: largest change of speed in one tick {dv:.2} m/s over {n} ticks"); assert!(dv < 4.2);
}
#[test] fn opening() {
    for (name, y, pitch) in [("hands off", 0.0, 0.0), ("track", 1.0, 0.0), ("dive", 1.0, -1.4)] {
        let mut a = A::new(950.0, MoveMode::Skydive).keys(0.0, y, pitch); a.run(5.0); let v0 = -a.s.vel.y; a.i.jump_pressed = true; if pitch < -1.0 { a.i.pitch = -0.3 } let mut line = String::new(); let (mut low, mut high, mut up) = (f32::MAX, 0.0f32, f32::MIN);
        for k in 1..=90 { a.tick(); low = low.min(a.s.pos.y); up = up.max(a.s.vel.y); high = high.max(a.s.pos.y - low); if k % 6 == 0 { line += &format!(" {:.0}", a.s.vel.y) } }
        println!("AIR opening from {name} ({v0:.0} down): pulled up at {up:.1} m/s by {high:.2} m; every 0.1 s:{line}"); assert!(up > 0.8 && high < 2.5) }
}
#[test] fn turning() {
    let mut a = A::new(950.0, MoveMode::Glide).keys(0.0, 1.0, -0.2); a.run(6.0); a.i.yaw = 1.5708; let mut bank = 0.0f32; let mut slow = 99.0f32; let mut t90 = 0.0; for k in 1..200 { a.tick(); bank = bank.min(a.s.air.bank(a.over())); slow = slow.min(a.over()); let way = (-a.s.vel.x).atan2(-a.s.vel.z); if t90 == 0.0 && way > 1.4 { t90 = k as f32 * DT } }
    println!("AIR 90 degrees to the left: {t90:.2} s, bank {:.0} degrees, slowest {slow:.1} m/s, at the end {:.1}", bank.to_degrees(), a.over()); assert!((0.7..1.6).contains(&t90) && bank < -0.35 && slow > 11.0 && a.over() > 15.0);
    // from the nose back up: the speed carries
    let mut a = A::new(950.0, MoveMode::Glide).keys(0.0, 1.0, -1.2); a.run(6.0); a.i.pitch = 0.0; let mut least = 99.0f32; for _ in 0..240 { a.tick(); least = least.min(-a.s.vel.y) } println!("AIR nose up again: sink falls to {least:.1} m/s"); assert!(least < 4.0 && least > -1.5);
}
/// No rhythm of keys and views carries farther than flying straight on, and none climbs.
#[test] fn no_free_height() {
    // At 20 m/s a 400 m descent reaches the world edge. Measure in open air.
    let far = |f: &mut dyn FnMut(f32, &mut InputFrame)| { let mut a = A::new(900.0, MoveMode::Glide).keys(0.0, 1.0, -0.2); a.run(5.0); let (y, x) = (a.s.pos.y, a.s.pos); let mut t = 0.0; while y - a.s.pos.y < 250.0 && t < 200.0 { f(t, &mut a.i); a.tick(); t += DT } (a.s.pos - x).with_y(0.0).length() / (y - a.s.pos.y).max(1.0) };
    let still = far(&mut |_, _| {}); let mut best = (0.0f32, String::new()); let mut r = Rng::new(9);
    for _ in 0..240 { let (p, q, down, back, fold) = (r.range(0.4, 6.0), r.range(0.1, 0.9), r.range(-1.3, -0.3), r.range(-1.0, 1.0), r.chance(0.3)); let mut was = false; let g = far(&mut |t, i| { let on = (t / p).fract() < q; i.pitch = if on { down } else { 0.2 }; i.mv = vec2(0.0, if on { 1.0 } else { back }); if fold && on != was { i.jump_pressed = true } was = on }); if g > best.0 { best = (g, format!("period {p:.1} s, {q:.2} of it with the view {down:.2}, else forward {back:.2}, folding {fold}")) } }
    println!("AIR farthest per metre of height: straight {still:.2}, best rhythm of 240 {:.2} ({})", best.0, best.1); assert!(best.0 < still * 1.04);
}
#[test] fn rounding_out_and_reach() {
    for (name, y, pitch) in [("glide", 1.0, -0.2), ("brake", -1.0, -0.6), ("nose down", 1.0, -1.2)] { let mut a = A::new(60.0, MoveMode::Glide).keys(0.0, y, pitch); let mut v = a.s.vel; while a.s.mode == MoveMode::Glide { v = a.s.vel; a.tick() } println!("AIR touch down from {name}: {:.1} over the ground, {:.1} down", vec2(v.x, v.z).length(), -v.y); assert!(-v.y < 5.0) }
    // from the Courier, minimum 545 m over the land: how far to the side, and when on the ground
    for (name, y, pitch, open) in [("glider at once", 1.0, -0.2, true), ("tracking, glider by itself", 1.0, -0.2, false), ("dive, glider by itself", 1.0, -1.4, false), ("hands off", 0.0, 0.0, false)] { let mut a = A::new(545.0, MoveMode::Transport).keys(0.0, y, pitch); a.s.pos.z = 700.0; a.s.drop_from_transport(Vec3::X * 68.0); a.i.jump_pressed = open; let mut t = 0.0; while a.s.mode != MoveMode::Ground && t < 120.0 { a.tick(); t += DT; if a.s.mode == MoveMode::Glide && pitch < -1.0 { a.i.pitch = -0.2 } } println!("AIR from the Courier, {name}: {:.0} m to the side, {t:.0} s", 700.0 - a.s.pos.z); if open { assert!(700.0 - a.s.pos.z > 1600.0) } }
}
/// Caught in the air on something no foot can stand on: the glider folds and he gets away, he never hangs there.
#[test] fn never_hangs_in_the_glider() {
    let mut worst = 0.0f32; let mut r = Rng::new(3);
    for k in 0..400 { let mut w = PhysWorld::new(HeightField::flat(65, 4.0, 0.0)); let tilt = r.range(0.9, 1.35); let gap = r.range(0.1, 1.2);
        for sgn in [-1.0f32, 1.0] { w.add(&Shape::Box { c: Vec3::ZERO, h: vec3(0.15, 6.0, 6.0), rot: Quat::from_rotation_z(-sgn * (std::f32::consts::FRAC_PI_2 - tilt)) }, vec3(sgn * (gap + 2.5), 8.0, 0.0), Quat::IDENTITY, 1.0, Owner::Object(1)); }
        let mut a = A { s: MoveState::spawn(vec3(r.range(-0.6, 0.6), 40.0, r.range(-3.0, 3.0)), r.range(-3.0, 3.0), MoveMode::Glide), i: InputFrame::default(), w, ev: vec![] }; a.i.mv = vec2(0.0, -1.0); a.i.yaw = a.s.yaw; let mut t = 0.0f32; while a.s.mode == MoveMode::Glide && t < 30.0 { a.tick(); t += DT } worst = worst.max(t); assert!(t < 29.0, "case {k}: hangs at {:?}", a.s.pos) }
    println!("AIR between steep things: longest flight {worst:.1} s");
}

/// Touching down with forward held he runs on; with the keys released he runs out over a step or two, less when he comes in slower.
#[test] fn touch_down_runs_on() {
    for (name, y, go) in [("forward held", 1.0, 1.0), ("keys released", 1.0, 0.0)] {
        let mut a = A::new(30.0, MoveMode::Glide).keys(0.0, y, -0.2); a.run(1.0); while a.s.mode == MoveMode::Glide { if a.s.pos.y < 1.0 { a.i.mv.y = go } a.tick() }
        let at = a.s.pos; let (mut least, mut n) = (99.0f32, 0); for k in 0..60 { a.tick(); least = least.min(a.over()); if a.over() > 0.1 { n = k + 1 } } let d = (a.s.pos - at).with_y(0.0).length();
        println!("AIR touch down, {name}: {d:.1} m in the next second, never slower than {least:.1} m/s, moving for {:.2} s", n as f32 * DT);
        if go > 0.0 { assert!(least > 4.5) } else { assert!((0.1..1.2).contains(&d) && least < 0.01 && (5..30).contains(&n)) } }
    // hands off, and on the brake; then a key in the middle of it: the old stop, or his run, at once
    let land = |y: f32| { let mut a = A::new(40.0, MoveMode::Glide).keys(0.0, y, -0.1); while a.s.mode == MoveMode::Glide { a.tick() } a.i.mv = Vec2::ZERO; a };
    let mut last = 9.0f32; for (name, y, lo, hi) in [("reverse", -1.0, 0.05, 1.3), ("hands off", 0.0, 0.0, 0.01)] { let mut a = land(y); let (v, at) = (a.over(), a.s.pos); let mut n = 0; for k in 0..60 { a.tick(); if a.over() > 0.1 { n = k + 1 } } let d = (a.s.pos - at).with_y(0.0).length(); println!("AIR run-out, {name}: from {v:.1} m/s {d:.2} m in {:.2} s", n as f32 * DT); assert!((lo..=hi).contains(&d) && d < last, "{name} {d}"); last = d }
    for key in 0..5 { let mut a = land(0.0); a.run(0.05); let at = a.s.pos; match key { 0 => a.i.fire = true, 1 => a.i.ads = true, 2 => a.i.select_slot = Some(1), 3 => a.i.build_toggle = true, _ => a.i.jump_pressed = true } a.run(0.4); let d = (a.s.pos - at).with_y(0.0).length(); if key < 4 { assert!(d < 0.3, "key {key}: {d}") } else { assert!(a.s.pos.y > at.y + 0.5, "no jump") } }
}
/// On a roof: the run-out never carries him over the edge, wherever on it he comes down and whichever way he flies.
#[test] fn run_out_stops_at_the_edge() {
    let mut r = Rng::new(9); let (mut on, mut off) = (0, 0);
    for k in 0..600 { let mut w = PhysWorld::new(HeightField::flat(65, 4.0, 0.0)); w.add(&Shape::Box { c: Vec3::ZERO, h: vec3(5.0, 3.0, 5.0), rot: Quat::IDENTITY }, vec3(0.0, 3.0, 0.0), Quat::IDENTITY, 1.0, Owner::Object(1)); let yaw = r.range(-3.1, 3.1);
        let mut a = A { s: MoveState::spawn(vec3(r.range(-4.5, 4.5), 8.5, r.range(-4.5, 4.5)) - yaw_dir(yaw) * 3.0, yaw, MoveMode::Glide), i: InputFrame::default(), w, ev: vec![] }; a.i.yaw = yaw; a.i.mv = vec2(0.0, r.range(-0.2, 0.6)); while a.s.mode == MoveMode::Glide { a.tick() } if a.s.pos.y < 5.9 { continue } a.i.mv = Vec2::ZERO;
        // the old stop from here, for comparison
        let mut b = a.s.clone(); b.air.out = 0.0; let mut eb = vec![]; for _ in 0..90 { step(&mut b, &a.i, &a.w, &MoveMods::default(), DT, &mut eb) } a.run(1.5);
        on += 1; if a.s.pos.y < 5.9 { off += 1; assert!(b.pos.y < 5.9, "case {k}: carried over the edge") } }
    println!("AIR run-out on a roof: {on} landings, {off} over the edge, all of them with the old stop as well"); assert!(on > 60)
}
/// Folding and opening as fast as possible, or in any other rhythm, never ends higher than gliding with the same keys, nor than gliding hands off.
#[test] fn folding_never_climbs() {
    let end = |y: f32, wait: f32, open: f32| { let mut a = A::new(950.0, MoveMode::Glide).keys(0.0, y, -0.1); let mut t = 0.0f32; let mut was = a.s.mode; for _ in 0..600 { t += DT; if a.s.mode != was { was = a.s.mode; t = 0.0 } if t >= if was == MoveMode::Glide { open } else { wait } { a.i.jump_pressed = true } a.tick() } a.s.pos.y };
    let still = end(0.0, 99.0, 99.0); let mut best = (f32::MIN, 0.0, 0.0, 0.0);
    for y in [-1.0, 0.0, 1.0] { let own = end(y, 99.0, 99.0).max(still); for w in 0..16 { for o in 0..10 { let (w, o) = (w as f32 * 0.1, o as f32 * 0.2); let h = end(y, w, o) - own; if h > best.0 { best = (h, y, w, o) } } } }
    println!("AIR folding: best rhythm ends {:.1} m above plain gliding after 10 s (forward {}, falls {:.1} s, open {:.1} s); as fast as possible, hands off: {:.1} m", best.0, best.1, best.2, best.3, end(0.0, 0.0, 0.0) - still); assert!(best.0 <= 0.0);
}
/// The numbers of the film: speed in every way of flying, and the time from the key to half of the change.
#[test] fn half_times() {
    use MoveMode::{Glide, Skydive};
    for (name, mode, from, to) in [("fall: forward", Skydive, (0., 0., 0.), (0., 1., 0.)), ("fall: hands off", Skydive, (0., 1., 0.), (0., 0., 0.)), ("fall: left", Skydive, (0., 1., 0.), (-1., 0., 0.)), ("fall: right", Skydive, (0., 1., 0.), (1., 0., 0.)), ("fall: brake", Skydive, (0., 1., 0.), (0., -1., 0.)), ("fall: dive", Skydive, (0., 1., 0.), (0., 1., -1.4)),
        ("glide: forward", Glide, (0., 0., 0.), (0., 1., -0.2)), ("glide: hands off", Glide, (0., 1., -0.2), (0., 0., -0.2)), ("glide: left", Glide, (0., 1., -0.2), (-1., 1., -0.2)), ("glide: right", Glide, (0., 1., -0.2), (1., 1., -0.2)), ("glide: nose down", Glide, (0., 1., -0.2), (0., 1., -1.2)), ("glide: brake", Glide, (0., 1., -0.2), (0., -1., -0.2))] {
        let mut a = A::new(950.0, mode).keys(from.0, from.1, from.2); a.run(6.0); let v0 = a.s.vel; let len = |(x, y): (f32, f32)| { let l = (x * x + y * y).sqrt().max(1.0); (x / l, y / l) }; let (x, y) = len((to.0, to.1));
        let mut z = A::new(950.0, mode).keys(x, y, to.2); z.run(6.0); let v1 = z.s.vel; a.i.mv = vec2(x, y); a.i.pitch = to.2; let w = v1 - v0; let mut t = 0.0; while (a.s.vel - v0).dot(w) < 0.5 * w.length_squared() && t < 5.0 { a.tick(); t += DT }
        println!("AIR table {name}: {:.1} over the ground ({:.1} forward, {:.1} sideways), {:.1} down, half of the change after {t:.2} s", vec2(v1.x, v1.z).length(), -v1.z, v1.x, -v1.y); }
}

/// Nobody hangs in the air at an edge because he keeps pushing against it: two boxes side by side, turned, tilted and set off against each other in every way.
#[test] fn pushing_at_an_edge_never_hangs() {
    let mut r = Rng::new(11); let (mut n, mut worst) = (0, 0.0f32); let mut bad = String::new();
    for k in 0..3000 { let mut w = PhysWorld::new(HeightField::flat(65, 4.0, 0.0)); for side in [-1.0f32, 1.0] { let h = r.range(0.9, 3.0); w.add(&Shape::Box { c: Vec3::ZERO, h: vec3(1.5, h, 1.5), rot: Quat::from_rotation_x(r.range(-0.12, 0.12)) * Quat::from_rotation_z(r.range(-0.12, 0.12)) }, vec3(side * 1.5 + r.range(-0.1, 0.1), 0.0, r.range(-0.3, 0.3)), Quat::IDENTITY, 1.0, Owner::Object(1)); }
        let a = r.range(0.0, 6.28); let at = vec3(a.cos() * 2.4, r.range(0.4, 3.4), a.sin() * 2.4 - 0.0); let mut s = MoveState::spawn(at, 0.0, MoveMode::Ground); let to = -at.with_y(0.0) + vec3(r.range(-1.5, 1.5), 0.0, r.range(-0.8, 0.8)); let i = InputFrame { yaw: (-to.x).atan2(-to.z), mv: Vec2::Y, sprint: r.chance(0.5), ..Default::default() };
        let mut ev = vec![]; let (mut still, mut last) = (0.0f32, s.pos); for _ in 0..240 { step(&mut s, &i, &w, &MoveMods::default(), DT, &mut ev); if s.pos.distance(last) > 0.1 || s.grounded { last = s.pos; still = 0.0 } else { still += DT } if still > worst { worst = still } if still > 2.2 { n += 1; if n < 6 { bad += &format!("\n  case {k}: {:.2}", s.pos) } break } } }
    println!("AIR edges: {n} of 3000 pushes hang, longest {worst:.2} s in one place in the air{bad}"); assert!(n == 0);
}
