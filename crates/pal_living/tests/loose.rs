mod common;
use common::*;
use pal_living::loose::*;
use LivingEvent as L;

const BALL: &str = "clutter/beach_ball"; const FOOT: &str = "clutter/football"; const CONE: &str = "clutter/traffic_cone"; const PAIL: &str = "clutter/bucket"; const CASTLE: &str = "clutter/sand_castle";
fn field(o: &[(&str, Vec3)], who: &[Vec3]) -> Set { let mut w = world(o.iter().map(|(m, p)| obj(m, *p, 0.3)).collect()); for q in &mut w.objects { q.solid = false } set(w, who) }
fn body(t: &Set, i: usize) -> &Body { &t.l.loose.all[i] }
fn shoot(t: &mut Set, from: Vec3, to: Vec3) { t.s.events.push(GameEvent::Tracer { actor: 0, item: ItemKind::Pistol, from: from + Vec3::Y * Y, to: to + Vec3::Y * Y }); let n = t.s.events.len() - 1; let mut h = vec![]; t.l.loose.step(&mut t.s, n, &mut h); t.ev.append(&mut t.s.events) }
/// The player runs along -Z.
fn run(t: &mut Set, n: usize, sprint: bool) { t.run(n, |_, _, i| { i[0].mv.y = 1.0; i[0].sprint = sprint }) }

#[test] fn asleep_until_somebody_comes() { let mut t = field(&[(BALL, vec3(0.0, 0.0, -9.0)), (CONE, vec3(3.0, 0.0, -9.0))], &[Vec3::ZERO]); t.wait(200); assert_eq!((t.l.loose.awake(), t.l.loose.all.iter().filter(|b| b.moved).count()), (0, 0)); let mut n = 0; t.l.loose.drain_visible(|_, _| n += 1); assert_eq!(n, 0) }
#[test] fn a_runner_kicks_it_and_it_rolls_out() {
    for (m, lo, hi) in [(BALL, 5.0, 30.0), (FOOT, 6.0, 60.0), (PAIL, 1.5, 14.0), (CONE, 1.0, 9.0)] {
        let mut t = field(&[(m, vec3(0.0, 0.0, -4.0))], &[Vec3::ZERO]); let from = body(&t, 0).pos; run(&mut t, 70, false); assert!(body(&t, 0).moved, "{m}"); t.wait(60 * 16); let b = body(&t, 0); let d = (b.pos - from).xz().length(); println!("{m}: {d:.1} m, {} strikes", t.count(|e| matches!(e, L::Bounced { .. })));
        assert!(b.state == State::Rest && t.l.loose.awake() == 0, "{m} {b:?}"); assert!(d > lo && d < hi, "{m} {d}"); assert!(b.pos.y > Y && b.pos.y < Y + 0.35, "{m} {}", b.pos.y); assert_eq!(t.count(|e| matches!(e, L::Knocked { actor: Some(0), .. })).min(1), 1);
    }
}
#[test] fn a_ball_over_the_line_is_a_goal() {
    let go = |turn: f32, x: f32| { let mut w = world(vec![obj(FOOT, vec3(x, 0.0, -4.0), 0.3), obj("clutter/oar_goal", vec3(0.0, 0.0, -9.0), turn)]); for q in &mut w.objects { q.solid = false } let mut t = set(w, &[vec3(x, 0.0, 0.0)]); t.run(60, |t, _, i| { i[0].mv.y = if t.pos(0).z > -4.6 { 1.0 } else { 0.0 } }); t.wait(300); (t.count(|e| matches!(e, L::Goal { actor: Some(0), .. })), t.l.loose.all[0].pos.z) };
    let (n, z) = go(std::f32::consts::PI, 0.0); assert_eq!(n, 1, "from the front, z {z}"); assert!(z < -9.0 && z > -11.5, "the net holds it: {z}");
    let (n, z) = go(0.0, 0.0); assert_eq!(n, 0, "from behind, z {z}"); let (n, z) = go(std::f32::consts::PI, 3.0); assert_eq!(n, 0, "past the post, z {z}");
}
#[test] fn a_cone_ends_on_its_side() { let mut t = field(&[(CONE, vec3(0.0, 0.0, -4.0))], &[Vec3::ZERO]); run(&mut t, 70, true); t.wait(900); let up = body(&t, 0).rot * Vec3::Y; assert!(up.y.abs() < 0.35, "{up}"); let mut n = 0; t.l.draw(&t.s.world.clone(), vec3(0.0, Y, 0.0), 100.0, 0.5, |d| { n += 1; assert!(d.pos.y > Y - 0.25 && d.pos.y < Y + 0.5) }); assert_eq!(n, 1) }
#[test] fn one_who_walks_slowly_leaves_a_cone_standing() { let mut t = field(&[(CONE, vec3(0.0, 0.0, -2.0))], &[Vec3::ZERO]); t.run(200, |_, _, i| { i[0].mv.y = 0.3 }); assert!(t.pos(0).z < -2.0, "went past"); assert!(!body(&t, 0).moved) }
#[test] fn shots_blasts_and_blows() {
    let mut t = field(&[(BALL, vec3(0.0, 0.0, -20.0)), (BALL, vec3(0.0, 0.0, -30.0)), (CASTLE, vec3(8.0, 0.0, -20.0))], &[Vec3::ZERO]); shoot(&mut t, vec3(0.0, 1.5, 0.0), vec3(0.0, 1.5, -40.0)); assert_eq!(t.count(|_| true), 0, "over their heads");
    shoot(&mut t, vec3(0.0, 0.21, 0.0), vec3(0.0, 0.21, -40.0)); assert!(body(&t, 0).moved && !body(&t, 1).moved, "the first one only"); assert!(body(&t, 0).vel.z < -4.0);
    t.s.events.push(GameEvent::Explosion { pos: vec3(4.0, Y, -20.0), radius: 5.0 }); let i = t.idle(); t.l.after(&mut t.s); t.ev.append(&mut t.s.events); let _ = i; assert_eq!(body(&t, 2).state, State::Heap); assert_eq!(t.count(|e| matches!(e, L::Crumbled { .. })), 1);
    shoot(&mut t, vec3(8.0, 0.2, 0.0), vec3(8.0, 0.2, -40.0)); assert_eq!(t.count(|e| matches!(e, L::Crumbled { .. })), 1, "a heap stays a heap");
}
#[test] fn a_vehicle_sweeps_a_row_of_cones() {
    let o: Vec<_> = (0..6).map(|k| (CONE, vec3(0.4 * (k % 2) as f32, 0.0, -10.0 - 3.0 * k as f32))).collect(); let mut t = field(&o, &[vec3(40.0, 0.0, 40.0)]); let v = vec3(0.0, 0.0, -14.0);
    for n in 0..150 { let z = -14.0 * n as f32 * DT; t.l.loose.vehicles(&[car(vec3(0.0, Y + 0.9, z), v)]); t.wait(1) } assert!(t.l.loose.all.iter().all(|b| b.moved)); t.l.loose.vehicles(&[]); t.wait(900); assert_eq!(t.l.loose.awake(), 0);
}
#[test] fn walls_hold_it() {
    let mut w = world((0..9).map(|k| obj("kit/suburb/wall", vec3(k as f32 * 5.0 - 20.0, 0.0, -8.0), 0.0)).collect()); let mut b = obj(FOOT, vec3(0.7, 0.0, -4.0), 0.0); b.solid = false; w.objects.push(b); let mut t = set(w, &[vec3(20.0, 0.0, 20.0)]); let mut g = Rng::new(5);
    for _ in 0..60 { let p = body(&t, 0).pos - Vec3::Y * Y; let a = g.range(-0.9, 0.9); let d = vec3(a.sin(), 0.0, -a.cos()); shoot(&mut t, p - d * 1.5, p + d * 3.0); t.wait(40); let q = body(&t, 0).pos; assert!(q.is_finite() && (q.z > -8.1 || q.x.abs() > 22.0), "through the wall at {q}"); if q.x.abs() > 18.0 { break } }
}
#[test] fn it_floats() { let mut w = world(vec![]); for z in 0..65 { for x in 0..65 { w.terrain.hf.h[z * 65 + x] = if z < 32 { -3.0 } else { 1.0 } } } let mut b = obj(BALL, vec3(0.0, 0.0, 20.0), 0.0); b.pos.y = 0.38; b.solid = false; w.objects.push(b); let mut t = set(w, &[vec3(200.0, 0.0, 200.0)]);
    for _ in 0..12 { let p = body(&t, 0).pos - Vec3::Y * Y; shoot(&mut t, p + Vec3::Z * 2.0, p - Vec3::Z * 2.0); t.wait(60) } t.wait(900); let p = body(&t, 0).pos; println!("rests at {p}"); assert!(p.z < 0.0 && p.y > -0.15 && p.y < 0.25 && t.l.loose.awake() == 0, "{p}") }
#[test] fn the_same_twice() { let go = || { let mut g = Rng::new(9); let kinds = [BALL, FOOT, CONE, PAIL, CASTLE]; let o: Vec<_> = (0..80).map(|k| (kinds[k % 5], vec3(g.range(-12.0, 12.0), 0.0, g.range(-30.0, -2.0)))).collect(); let mut t = field(&o, &[Vec3::ZERO, vec3(3.0, 0.0, 0.0)]); t.run(500, |_, n, i| { for (k, q) in i.iter_mut().enumerate() { q.mv.y = 1.0; q.sprint = true; q.yaw = ((n / 45 + k) as f32 * 1.3).sin() * 2.0 } }); (t.l.hash(), t.l.loose.awake()) }; let a = go(); assert_eq!(a, go()); println!("{a:?}") }
#[test] fn cheap() {
    let mut g = Rng::new(2); let o: Vec<_> = (0..500).map(|k| (if k % 2 == 0 { BALL } else { CONE }, vec3(g.range(-400.0, 400.0), 0.0, g.range(-400.0, 400.0)))).collect(); let who: Vec<Vec3> = (0..60).map(|_| vec3(g.range(-400.0, 400.0), 0.0, g.range(-400.0, 400.0))).collect(); let mut t = field(&o, &who); for a in &mut t.s.actors { a.mv.vel = vec3(0.1, 0.0, 5.0) } let mut h = vec![];
    let mut time = |t: &mut Set, n: u32| { let s = std::time::Instant::now(); for _ in 0..n { let k = t.s.events.len(); t.l.loose.step(&mut t.s, k, &mut h); h.clear() } s.elapsed().as_secs_f64() * 1e3 / n as f64 }; let _ = time(&mut t, 200); let rest = time(&mut t, 400);
    for k in 0..60 { let p = t.l.loose.all[k].pos; t.s.events.push(GameEvent::Explosion { pos: p - Vec3::Y * 0.3, radius: 2.0 }) } let mut h2 = vec![]; t.l.loose.step(&mut t.s, 0, &mut h2); let n = t.l.loose.awake(); assert!(n <= MOST && n > 40); let busy = time(&mut t, 30); println!("asleep {rest:.4} ms, {n} awake {busy:.4} ms"); assert!(rest < 0.05 && busy < 0.4);
}
fn car(pos: Vec3, vel: Vec3) -> VehicleSnapshot { VehicleSnapshot { id: 0, kind: VehicleKind::ALL[0], pos, rot: Quat::IDENTITY, vel, occupied: true, driver: None, engine: true, rpm: 0.5, load: 0.5, gear: 2, wheels: Default::default(), airborne: false, brake: false, horn: false, lights: false, wade: 0.0, plane: 0.0, health: 1.0, fuel: 1.0, stage: 0, fuse: None, exhaust: Vec3::ZERO, bonnet: Vec3::ZERO } }

#[test] fn bottles_hop_off_a_table_when_shot_and_when_it_breaks() {
    let mut w = world(vec![obj("clutter/bottle", vec3(0.0, 0.0, -8.0), 0.3), obj("clutter/tin", vec3(0.5, 0.0, -8.0), 0.3), obj("clutter/picnic_table", vec3(0.2, 0.0, -8.0), 0.0)]); for o in &mut w.objects[..2] { o.solid = false; o.pos.y = Y + 0.7785 } w.objects[2].solid = true; let mut t = set(w, &[vec3(20.0, 0.0, 20.0)]);
    t.wait(30); assert!(t.l.loose.all.iter().all(|b| !b.moved)); let p = body(&t, 0).pos - Vec3::Y * Y; shoot(&mut t, p + Vec3::Z * 6.0, p - Vec3::Z * 6.0); assert!(body(&t, 0).moved && !body(&t, 1).moved); t.wait(700); let b = body(&t, 0); println!("bottle at {}", b.pos); assert!(b.state == State::Rest && b.pos.y < Y + 0.2 && (b.rot * Vec3::Y).y.abs() < 0.3);
    let o = t.s.world.objects[2].clone(); t.s.objects[2].alive = false; for c in std::mem::take(&mut t.s.objects[2].colliders) { t.s.phys.remove(c) } let n = t.s.events.len(); t.s.events.push(GameEvent::ObjectDestroyed { object: 2, pos: o.pos + Vec3::Y * 0.4, half: vec3(1.0, 0.45, 0.9), surface: Surface::Wood }); let mut h = vec![]; t.l.loose.step(&mut t.s, n, &mut h); assert!(body(&t, 1).moved); t.wait(700); assert!(body(&t, 1).pos.y < Y + 0.2);
}
