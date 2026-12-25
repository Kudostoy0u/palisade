//! The flight model alone (docs/AVIATION.md, 2): numbers against the plan, forgiveness, collisions at speed, nonsense at the stick.
use pal_core::{math::*, phys::*, *};
use pal_vehicle::fly::{num::*, *};

struct Test { p: Air, w: PhysWorld, a: Around, near: Vec<Near>, ev: Vec<Fly>, soft: Vec<Owner> }
impl Test {
    fn new(p: Air, hf: HeightField) -> Test { Test { p, w: PhysWorld::new(hf), a: Around::default(), near: vec![], ev: vec![], soft: vec![] } }
    fn field(p: Air) -> Test { Test::new(p, HeightField::flat(257, 8.0, 0.0)) }
    fn step(&mut self, k: Stick) { let soft = self.soft.clone(); self.p.tick(&k, &self.a, &self.w, None, &mut self.near, &mut |h| soft.contains(&h.owner), &mut self.ev); assert!(self.p.sane(), "not a number") }
    fn run(&mut self, n: usize, k: Stick) { for _ in 0..n { self.step(k) } }
    fn hit(&self) -> f32 { self.ev.iter().map(|e| if let Fly::Hit { speed, .. } = e { *speed } else { 0.0 }).fold(0.0, f32::max) }
    fn has(&self, f: impl Fn(&Fly) -> bool) -> bool { self.ev.iter().any(f) }
}
fn go(yaw: f32, pitch: f32) -> Stick { Stick { yaw, pitch, gas: 1.0, pilot: true, ..Default::default() } }
fn near(what: &str, got: f32, want: f32, share: f32) { println!("{what:<40} {got:8.2}   plan {want:8.2}"); assert!((got / want - 1.0).abs() < share, "{what}: {got} instead of {want}") }

#[test] fn takes_off_from_road_grass_and_sand() {
    for (g, plan) in [(Surface::Concrete, 47.0), (Surface::Grass, 59.0), (Surface::Sand, 82.0)] { let mut t = Test::field(Air::parked(Vec3::ZERO, 0.0)); t.a.ground = g; let mut n = 0; while t.p.mode == Mode::Ground && n < 1200 { t.step(go(0.0, 0.15)); n += 1 }
        assert!(t.has(|e| *e == Fly::LiftOff)); near(&format!("run on {g:?}, m ({:.1} s)", n as f32 / 60.0), -t.p.pos.z, plan, 0.15); assert!(t.p.pos.x.abs() < 0.1, "pulls to one side"); t.run(300, go(0.0, 0.15)); assert!(t.p.mode == Mode::Air && t.p.pos.y > 15.0, "did not climb away: {:?}", t.p.pos); assert!(t.hit() == 0.0) }
}
#[test] fn speeds_climb_and_turns() {
    let mut t = Test::field(Air::flying(vec3(0.0, 60.0, 900.0), 0.0, 28.0)); let mut most = 0.0f32; for _ in 0..1500 { t.step(go(0.0, 0.0)); most = most.max(t.p.speed) } near("top speed, m/s", most, TOP, 0.05);
    let mut b = 0.0f32; for _ in 0..270 { t.step(Stick { boost: true, ..go(0.0, 0.0) }); b = b.max(t.p.speed) } println!("after 4.5 s of boost {b:.1} m/s"); assert!(b > 40.0 && b <= BOOST + 0.5);
    t.a.ceiling = 2000.0; t.p.pos = vec3(0.0, 900.0, 0.0); for _ in 0..600 { t.step(Stick { boost: true, ..go(0.0, -1.4) }); b = b.max(t.p.speed) } println!("dive {b:.1} m/s"); assert!(b > 46.0 && b <= MAX + 0.01);
    for (v, r) in [(28.0, 28.0), (38.0, 52.0)] { let mut t = Test::field(Air::flying(vec3(0.0, 60.0, 0.0), 0.0, v)); let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN); let mut turned = 0.0;
        for i in 0..900 { t.p.speed = v; let y = dir_to_yaw_pitch(t.p.nose()).0; t.step(go(y + 1.5, 0.0)); let d = wrap_angle(dir_to_yaw_pitch(t.p.nose()).0 - y); if i > 60 && turned < std::f32::consts::TAU { turned += d; lo = lo.min(t.p.pos); hi = hi.max(t.p.pos) } }
        near(&format!("radius of a turn at {v}, m, bank {:.0}", t.p.bank().to_degrees()), (hi.x - lo.x) * 0.5, r, 0.12); assert!((hi.y - lo.y) < 1.0 && t.p.bank() > 0.5, "leans the wrong way or loses height") }
    let mut t = Test::field(Air::flying(vec3(0.0, 30.0, 0.0), 0.0, 28.0)); t.a.ceiling = 900.0; t.run(120, go(0.0, 0.33)); let y = t.p.pos.y; t.run(300, go(0.0, 0.33)); println!("steady climb {:.1} m/s at {:.1} m/s", (t.p.pos.y - y) / 5.0, t.p.speed); assert!((t.p.pos.y - y) / 5.0 > 7.0 && t.p.speed > 20.0);
}
#[test] fn a_loop_closes_and_ends_upright() {
    for v in [30.0, 36.0, 44.0] { let mut t = Test::field(Air::flying(vec3(0.0, 80.0, 0.0), 0.0, v)); t.a.ceiling = 400.0; let (mut top, mut slow, mut over, mut n) = (0.0f32, 99.0f32, false, 0);
        while n < 600 { t.step(Stick { pull: true, ..go(0.0, 0.0) }); n += 1; top = top.max(t.p.pos.y); slow = slow.min(t.p.speed); if t.p.up().y < -0.9 { over = true } if over && t.p.up().y > 0.97 && t.p.nose().y > -0.1 { break } }
        println!("loop from {v}: {:.1} s, {:.0} m high, slowest {slow:.1}, back at {:+.1} m", n as f32 / 60.0, top - 80.0, t.p.pos.y - 80.0); assert!(over && n < 420, "no loop from {v}"); assert!(t.p.view().is_some());
        t.run(120, go(0.0, 0.0)); assert!(t.p.up().y > 0.95 && t.p.nose().z < -0.9, "{:?}", t.p.nose()); assert!(t.p.mode == Mode::Air) }
    // let go upside down: half a loop, turned round and upright again
    let mut t = Test::field(Air::flying(vec3(0.0, 80.0, 0.0), 0.0, 38.0)); t.a.ceiling = 400.0; let mut n = 0; while t.p.up().y > -0.9 && n < 400 { t.step(Stick { pull: true, ..go(0.0, 0.0) }); n += 1 } let (yaw, _) = t.p.view().unwrap(); t.run(25, go(yaw, 0.0)); let (yaw, _) = t.p.view().unwrap_or((yaw, 0.0)); t.run(90, go(yaw, 0.0));
    println!("half loop: up {:.2}, nose {:?}", t.p.up().y, t.p.nose()); assert!(t.p.up().y > 0.9 && t.p.nose().z > 0.8);
}
#[test] fn a_double_tap_rolls_once() {
    for s in [-1.0f32, 1.0] { let mut t = Test::field(Air::flying(vec3(0.0, 60.0, 0.0), 0.0, 34.0)); t.run(30, go(0.0, 0.0)); let y = t.p.pos.y; let mut under = false; let mut first = 0.0;
        for i in 0..110 { let tap = i < 4 || (8..12).contains(&i); t.step(Stick { side: if tap { s } else { 0.0 }, ..go(0.0, 0.0) }); if i == 22 { first = t.p.bank() } under |= t.p.up().y < -0.8 }
        println!("roll {s}: bank after 0.2 s {:.0}, at the end {:.0}, height {:+.2}, sideways {:+.1}", first.to_degrees(), t.p.bank().to_degrees(), t.p.pos.y - y, t.p.pos.x); assert!(under && t.p.up().y > 0.95 && (t.p.pos.y - y).abs() < 1.5); assert!(first * s < 0.0, "rolls the wrong way") }
}
#[test] fn a_stall_forgives() {
    let mut t = Test::field(Air::flying(vec3(0.0, 90.0, 0.0), 0.0, 24.0)); t.a.ceiling = 400.0; t.p.throttle = 0.35; let mut n = 0; while !t.has(|e| *e == Fly::Stall) && n < 1200 { t.step(Stick { gas: 0.0, ..go(0.0, 1.3) }); n += 1 } assert!(n < 1200, "never stalls"); let y = t.p.pos.y; let mut low = y; n = 0;
    for _ in 0..360 { t.step(go(0.0, 0.0)); low = low.min(t.p.pos.y); if t.p.speed < 18.0 { n += 1 } } println!("stall: {:.1} m of height, {:.1} s below 18 m/s, up {:.2}", y - low, n as f32 / 60.0, t.p.up().y); assert!(y - low < 25.0 && t.p.up().y > 0.95 && t.p.speed > 24.0);
}
#[test] fn hands_off_flies_on_and_an_empty_one_comes_down() {
    let mut t = Test::field(Air::flying(vec3(0.0, 50.0, 0.0), 0.0, 30.0)); t.run(600, Stick { gas: 0.0, ..go(0.0, 0.0) }); assert!((t.p.pos.y - 50.0).abs() < 1.0 && t.p.pos.x.abs() < 0.5, "{:?}", t.p.pos);
    let mut t = Test::field(Air::flying(vec3(0.0, 60.0, 0.0), 0.0, 38.0)); let mut n = 0; while t.p.mode == Mode::Air && n < 3600 { t.step(Stick::default()); n += 1 } println!("empty from 60 m: down after {:.0} s, {:.0} m on, {:?}", n as f32 / 60.0, t.p.pos.length(), t.ev); assert!(n < 3600); t.run(600, Stick::default()); assert!(t.p.mode == Mode::Ground && t.p.speed == 0.0);
}
#[test] fn lands_softly_hops_and_crashes() {
    // a glide path, throttle off, the player looks at the runway: soft, then rolls out
    let mut t = Test::field(Air::flying(vec3(0.0, 22.0, 0.0), 0.0, 26.0)); let mut n = 0; while t.p.mode == Mode::Air && n < 1200 { t.step(Stick { gas: -1.0, ..go(0.0, -0.16) }); n += 1 } let (z, v) = (t.p.pos.z, t.p.speed); println!("landing: {:?}, rolls at {v:.1}", t.ev); assert!(t.has(|e| matches!(e, Fly::Land { .. })) && t.hit() == 0.0);
    t.run(600, Stick { gas: -1.0, ..go(0.0, 0.0) }); println!("roll-out {:.0} m", z - t.p.pos.z); assert!(t.p.speed == 0.0 && z - t.p.pos.z < 60.0 && t.p.at(SOLES[0]).y.abs() < 0.05); let nose = dir_to_yaw_pitch(t.p.nose()).1; assert!((nose - SIT).abs() < 0.02, "sits at {nose}");
    for (sink, hop) in [(8.0, true), (14.0, false)] { let mut t = Test::field(Air::flying(vec3(0.0, 0.15, 0.0), 0.0, 20.0)); t.p.sink = sink; t.p.vel.y = -sink; for _ in 0..12 { t.step(go(0.0, 0.05)) } println!("{sink} m/s down: {:?}", t.ev); assert_eq!(t.has(|e| matches!(e, Fly::Hop { .. })), hop); assert_eq!(t.hit() > 9.0, !hop) }
    // nose first
    let mut t = Test::field(Air::flying(vec3(0.0, 60.0, 0.0), 0.0, 38.0)); let mut n = 0; while t.p.mode == Mode::Air && n < 400 { t.step(go(0.0, -1.2)); n += 1 } println!("dive into the ground: {:.0} m/s, {:?} {}", t.hit(), t.p.mode, t.p.pos); assert!(t.hit() > 25.0 && t.p.mode == Mode::Ground && t.p.pos.y > -0.3); t.run(400, Stick::default()); assert!(t.p.speed == 0.0 && t.p.up().y > 0.9);
}
#[test] fn water_carries_it_six_seconds() {
    for (v, y, pitch, soft) in [(18.0, 4.0, -0.12, true), (36.0, 30.0, -0.9, false)] { let mut t = Test::new(Air::flying(vec3(0.0, y, 0.0), 0.0, v), HeightField::flat(257, 8.0, -14.0)); t.a.level = Some(0.0); if soft { t.p.throttle = 0.0 } let mut n = 0; while t.p.mode == Mode::Air && n < 900 { t.step(Stick { gas: if soft { -1.0 } else { 1.0 }, ..go(0.0, pitch) }); n += 1 }
        let s = t.ev.iter().find_map(|e| if let Fly::Splash { speed } = e { Some(*speed) } else { None }).unwrap(); println!("splash {s:.1}"); assert_eq!(s < SOFT, soft); t.run(300, go(0.0, 0.0)); assert!(t.p.mode == Mode::Float && t.p.pos.y > -1.6); t.run(400, go(0.0, 0.0)); assert!(t.p.mode == Mode::Sunk) }
}
#[test] fn walls_at_every_speed_and_angle() {
    // a wall 0.2 m thin, 90 m wide: nothing gets through, whatever hits first
    let mut worst = 0.0f32; for v in [12.0, 25.0, 38.0, 52.0] { for yaw in [0.0f32, 0.4, 0.9, 1.3] { for bank in [0.0f32, 1.2, 3.1] { let from = vec3(0.0, 12.0, 0.0) - yaw_dir(yaw) * 30.0; let mut t = Test::field(Air::flying(from, yaw, v)); t.p.rot *= Quat::from_rotation_z(bank); t.w.add(&Shape::boxy(vec3(0.0, 14.0, 0.0), vec3(90.0, 28.0, 0.2)), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(1));
        for _ in 0..240 { t.step(go(yaw, 0.0)); if t.p.pos.x.abs() < 40.0 { let c = t.p.at(vec3(0.0, 1.5, 0.0)); worst = worst.max(-c.z); assert!(c.z > 0.0 || c.y > 27.0, "through the wall: v {v} yaw {yaw} bank {bank} {c}") } } if yaw == 0.0 { assert!(t.hit() > v * 0.6, "v {v}: hit {}", t.hit()) } } } } println!("deepest middle {worst:.2}");
    // a soft one lets it pass and costs nothing here
    let mut t = Test::field(Air::flying(vec3(0.0, 2.0, 30.0), 0.0, 38.0)); t.w.add(&Shape::boxy(vec3(0.0, 2.0, 0.0), vec3(5.0, 4.0, 0.2)), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Piece(7)); t.soft = vec![Owner::Piece(7)]; t.run(90, go(0.0, 0.05)); assert!(t.p.pos.z < -10.0 && t.hit() == 0.0 && t.p.speed > 34.0);
    // a post between the wings and a roof to stand on
    let mut t = Test::field(Air::flying(vec3(3.0, 2.0, 30.0), 0.0, 30.0)); t.w.add(&Shape::boxy(vec3(0.0, 5.0, 0.0), vec3(0.3, 10.0, 0.3)), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(2)); t.run(120, go(0.0, 0.05)); assert!(t.hit() > 10.0, "slips past a post");
    let mut t = Test::field(Air::flying(vec3(0.0, 11.0, 0.0), 0.0, 22.0)); t.p.throttle = 0.0; t.w.add(&Shape::boxy(vec3(0.0, 4.0, -40.0), vec3(30.0, 8.0, 160.0)), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(3)); let mut n = 0; while t.p.mode == Mode::Air && n < 300 { t.step(Stick { gas: -1.0, ..go(0.0, -0.1) }); n += 1 } t.run(300, Stick { gas: -1.0, ..go(0.0, 0.0) }); println!("on a roof: {:?} {:?}", t.p.pos, t.ev); assert!((t.p.at(SOLES[0]).y - 8.0).abs() < 0.1 && t.p.speed == 0.0);
}
#[test] fn nobody_leaves_the_map() {
    for i in 0..16 { let a = i as f32 * std::f32::consts::TAU / 16.0; let mut t = Test::field(Air::flying(vec3(0.0, 60.0, 0.0), a, 44.0)); let mut far = 0.0f32; for _ in 0..2400 { t.step(Stick { boost: true, ..go(a, 0.0) }); far = far.max(t.p.pos.x.abs().max(t.p.pos.z.abs())) } if i % 4 < 2 { println!("heading {:.0}: farthest {far:.0}", a.to_degrees()) } assert!(far < WORLD_HALF - 12.0, "{far}"); assert!(t.p.mode == Mode::Air) }
    let mut t = Test::field(Air::flying(vec3(0.0, 100.0, 0.0), 0.0, 38.0)); let mut top = 0.0f32; for i in 0..3000 { t.step(go(i as f32 * 0.01, 1.4)); top = top.max(t.p.pos.y) } println!("ceiling {:.0}: highest {top:.0}", t.a.ceiling); assert!(top < t.a.ceiling + 15.0);
}
/// Hills, houses, water and a stick that does anything: it never breaks, never goes under the ground, ends the same way twice, bit for bit.
fn wild(seed: u64) -> (Air, f32) {
    let mut r = Rng::new(seed); let mut hf = HeightField::flat(257, 8.0, 0.0); for j in 0..257 { for i in 0..257 { let (x, z) = (i as f32 * 0.21, j as f32 * 0.17); hf.h[j * 257 + i] = 14.0 * x.sin() * z.cos() + 6.0 * (x * 2.3).cos() } } let mut t = Test::new(Air::parked(Vec3::ZERO, 0.0), hf); t.p.pos.y = t.w.ground(0.0, 0.0); if r.chance(0.7) { t.p = Air::flying(vec3(0.0, 40.0, 0.0), r.range(-3.0, 3.0), r.range(5.0, 52.0)) }
    for n in 0..60u32 { let (x, z) = (r.range(-250.0, 250.0), r.range(-250.0, 250.0)); let h = r.range(3.0, 26.0); if x.abs().max(z.abs()) < 25.0 { continue } let y = t.w.ground(x, z); t.w.add(&Shape::boxy(vec3(0.0, h * 0.5 - 2.0, 0.0), vec3(r.range(0.2, 18.0), h, r.range(0.2, 18.0))), vec3(x, y, z), Quat::from_rotation_y(r.range(0.0, 6.0)), 1.0, Owner::Object(n)); }
    let mut k = Stick { pilot: true, gas: 1.0, ..Default::default() }; let mut deep = 0.0f32; let mut still = 0; let mut was = t.p.pos;
    for i in 0..1800 { if i % 120 == 0 { if t.p.mode == Mode::Air && t.p.pos.distance(was) < 1.0 { still += 1; assert!(still < 3, "hangs in the air, seed {seed}: {:?}", t.p) } else { still = 0 } was = t.p.pos } if i % 20 == 0 { k = Stick { yaw: k.yaw + r.range(-1.5, 1.5), pitch: r.range(-1.6, 1.6) * r.f(), gas: r.range(-0.6, 1.4), side: r.range(-1.3, 1.3).round(), pull: r.chance(0.2), boost: r.chance(0.3), look: r.chance(0.1), pilot: r.chance(0.95) } }
        let q = t.p.pos; t.a.level = (t.w.ground(q.x, q.z) < -9.0).then_some(-9.0); if i == 900 { t.a.gust = vec3(3.0, 0.0, -2.0); t.a.power = 0.85 } t.step(k); assert!((t.p.pos - q).length() < 2.6, "jumps {:.1} m, seed {seed}", (t.p.pos - q).length()); let c = t.p.at(vec3(0.0, 1.5, 0.0)); deep = deep.max(t.w.ground(c.x, c.z) - c.y); assert!(t.p.speed <= MAX + 0.01 && (t.p.rot.length() - 1.0).abs() < 1e-3);
        if t.p.mode == Mode::Sunk { break } } (t.p, deep)
}
#[test] fn a_thousand_wild_flights() { let mut deep = 0.0f32; for s in 0..1000 { let (_, d) = wild(s); assert!(d < 0.3, "seed {s}: {d:.2} m under the ground"); deep = deep.max(d) } println!("deepest {deep:.2}") }
#[test] fn the_same_twice() { for s in 0..40 { assert_eq!(wild(s).0, wild(s).0) } }
#[test] fn costs_little() { let t0 = std::time::Instant::now(); let mut n = 0; for s in 0..60 { wild(s); n += 1800 } println!("at most {:.1} microseconds a tick, the world of the test included", t0.elapsed().as_secs_f64() * 1e6 / n as f64) }
#[test] fn nothing_holds_it_in_the_air() {
    // a post with a wide crown, the ground far below: whatever it brushes, it flies on, falls or lies on something, but it never hangs longer than 2.5 s
    let mut r = Rng::new(5); let (mut hung, mut down, mut past) = (0, 0, 0);
    for i in 0..600 { let top = r.range(7.0, 22.0); let half = r.range(0.8, 3.5); let pilot = i % 2 == 0; let yaw = r.range(-0.12, 0.12); let v = r.range(14.0, 48.0);
        let mut t = Test::field(Air::flying(vec3(r.range(-5.0, 5.0), top + r.range(-3.5, 1.5), 45.0), yaw, v)); t.w.add(&Shape::boxy(vec3(0.0, top * 0.5, 0.0), vec3(0.5, top, 0.5)), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(1)); let q = Quat::from_euler(EulerRot::XYZ, r.range(-0.6, 0.6), r.range(0.0, 3.0), r.range(-0.6, 0.6)); t.w.add(&Shape::boxy(Vec3::ZERO, vec3(half * 2.0, 2.5, half * 2.0)), vec3(0.0, top - 1.2, 0.0), q, 1.0, Owner::Object(1));
        let mut still = 0; let mut at = t.p.pos; for _ in 0..1200 { t.step(if pilot { go(0.0, 0.0) } else { Stick::default() }); if t.p.pos.distance(at) < 0.004 { still += 1 } else { still = 0 } at = t.p.pos; let low = SOLES.iter().map(|s| t.p.at(*s).y).fold(f32::MAX, f32::min); let lies = t.p.mode == Mode::Ground && t.p.speed.abs() < 0.3 && (low < 0.4 || t.p.pos.distance(vec3(0.0, top, 0.0)) < half + 6.0); if still > 150 && !lies { hung += 1; if hung < 6 { println!("hangs, case {i}: {:?} {:?} speed {:.1}", t.p.mode, t.p.pos, t.p.speed) } break } if t.p.pos.z < -60.0 && t.p.mode == Mode::Air { past += 1; break } }
        if t.p.mode == Mode::Ground && t.p.pos.y < 1.0 { down += 1 } }
    println!("600 crowns: {past} flew on, {down} came down, {hung} hung"); assert_eq!(hung, 0);
}
/// On the ground all three wheels touch it, flat and on a slope, standing and rolling. The first engine picture showed them 16 cm above the runway.
#[test] fn wheels_stay_on_the_ground() {
    for slope in [0.0f32, 0.06, -0.06] { let mut hf = HeightField::flat(257, 8.0, 0.0); let n = hf.n; for j in 0..n { for i in 0..n { let z = hf.origin.y + j as f32 * hf.spacing; hf.h[j * n + i] = z * slope } }
        let mut t = Test::new(Air::parked(vec3(0.0, 0.0, 0.0), 0.0), hf); let mut worst = [0.0f32; 3]; let mut see = |t: &Test, tail: bool| for (k, s) in SOLES.iter().enumerate() { if k < 2 || tail { let p = t.p.at(*s); worst[k] = worst[k].max((p.y - p.z * slope).abs()) } };
        t.run(120, Stick { pilot: true, ..Default::default() }); see(&t, true); while t.p.speed < 8.0 { t.step(go(0.0, 0.0)); see(&t, true) } while t.p.mode == Mode::Ground && t.p.speed < 18.0 { t.step(go(0.0, 0.0)); see(&t, false) }
        println!("slope {slope}: wheels off the ground by at most {worst:.3?} m"); assert!(worst[0] < 0.05 && worst[1] < 0.05 && worst[2] < 0.09, "{worst:?}") }
}

#[test]
fn reverse_taxi_can_back_out_of_a_corner() {
    let mut t = Test::field(Air::parked(Vec3::ZERO, 0.0));
    t.run(90, Stick { gas: -1.0, ..go(0.0, 0.0) });
    assert!(t.p.pos.z > 1.0 && t.p.speed < 0.0 && t.p.speed >= -4.0);
    t.run(60, Stick { pull: true, ..go(0.0, 0.0) });
    assert!(t.p.speed.abs() < 0.1);
}
