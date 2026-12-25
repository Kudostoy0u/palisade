//! The sprint slide (`pal_move::slide`): how far it goes, what ends it, and that it never beats a sprint on the flat.
use pal_core::{math::*, phys::*, *};
use pal_move::*;
const DT: f32 = 1.0 / 60.0;

/// Ground that falls by `deg` towards -Z, which is where yaw 0 looks.
fn slope(deg: f32) -> PhysWorld {
    let (n, s, o) = (513, 2.0, -512.0); let t = deg.to_radians().tan();
    PhysWorld::new(HeightField { n, spacing: s, origin: vec2(o, o), h: (0..n * n).map(|k| 300.0 + (o + (k / n) as f32 * s) * t).collect() })
}
struct Run { s: MoveState, i: InputFrame, m: MoveMods, ev: Vec<MoveEvent> }
impl Run {
    /// Sprinting at full speed towards -Z.
    fn new(w: &PhysWorld, z: f32) -> Run {
        let mut r = Run { s: MoveState::spawn(vec3(0.0, w.ground(0.0, z) + 0.01, z), 0.0, MoveMode::Ground), i: InputFrame::default(), m: MoveMods::default(), ev: vec![] };
        r.i.mv = Vec2::Y; r.i.sprint = true; for _ in 0..40 { r.tick(w) } assert!(r.s.sprinting && r.speed() > 7.5, "{}", r.speed()); r.ev.clear(); r
    }
    fn tick(&mut self, w: &PhysWorld) { step(&mut self.s, &self.i, w, &self.m, DT, &mut self.ev); self.i.crouch_pressed = false; self.i.jump_pressed = false }
    fn press(&mut self, w: &PhysWorld) { self.i.crouch_pressed = true; self.tick(w) }
    fn speed(&self) -> f32 { vec2(self.s.vel.x, self.s.vel.z).length() }
    /// Slides until it ends: (seconds, metres over the ground, top speed).
    fn slide(&mut self, w: &PhysWorld) -> (f32, f32, f32) {
        let a = self.s.pos; let mut n = 0; let mut top = 0.0f32; self.press(w); assert!(self.s.slide > 0.0, "no slide");
        while self.s.slide > 0.0 { self.tick(w); top = top.max(self.speed()); n += 1; assert!(n < 1200, "endless") } (n as f32 * DT, (self.s.pos - a).with_y(0.0).length(), top)
    }
    fn starts(&self) -> usize { self.ev.iter().filter(|e| matches!(e, MoveEvent::SlideStart { .. })).count() }
}

#[test] fn distance_by_slope() {
    let mut last = 0.0; for (deg, metres, seconds) in [(0.0, 5.0..7.0, 0.8..1.1), (10.0, 10.0..24.0, 1.4..3.6), (25.0, 30.0..55.0, 3.0..5.0), (40.0, 40.0..70.0, 3.0..6.0)] {
        let w = slope(deg); let mut r = Run::new(&w, 200.0); let (t, d, top) = r.slide(&w); println!("{deg} degrees down: {d:.1} m in {t:.2} s, top {top:.1} m/s");
        assert!(metres.contains(&d) && seconds.contains(&t), "{deg}: {d} m {t} s"); assert!(top <= SLIDE_TOP + 0.01 && d > last); last = d }
}
#[test] fn uphill_there_is_none() { let w = slope(-15.0); let mut r = Run::new(&w, 0.0); r.press(&w); assert_eq!(r.s.slide, 0.0); r.tick(&w); assert!(!r.s.crouch && r.s.sprinting) }
#[test] fn sliding_again_and_again_is_no_faster_than_sprinting() {
    let w = slope(0.0); let far = |keys: &dyn Fn(usize, &mut Run)| { let mut r = Run::new(&w, 300.0); let a = r.s.pos; for n in 0..1200 { keys(n, &mut r); r.tick(&w) } (r.s.pos - a).length() };
    let sprint = far(&|_, _| {}); let slide = far(&|_, r| if r.s.slide <= 0.0 && r.s.slide_rest <= 0.0 && !r.s.crouch { r.i.crouch_pressed = true });
    let hop = far(&|_, r| { if r.s.slide > 0.02 && r.s.grounded { r.i.jump_pressed = true } else if r.s.slide <= 0.0 && !r.s.crouch { r.i.crouch_pressed = r.s.grounded && r.s.slide_rest <= 0.0 } }); let jump = far(&|_, r| r.i.jump_pressed = r.s.grounded);
    println!("20 s: sprint {sprint:.1} m, sliding {slide:.1} m, slide and jump {hop:.1} m, only jumping {jump:.1} m"); assert!(slide < sprint && hop <= sprint.max(jump) * 1.005);
}
#[test] fn keys_that_end_it() {
    let w = slope(20.0); // a second press: he stands up if he still sprints
    let mut r = Run::new(&w, 200.0); r.press(&w); for _ in 0..20 { r.tick(&w) } r.press(&w); assert!(r.s.slide == 0.0 && r.s.crouch); r.tick(&w); assert!(!r.s.crouch && r.s.sprinting);
    // without the sprint key he stays down
    let mut r = Run::new(&w, 200.0); r.press(&w); for _ in 0..20 { r.tick(&w) } r.i.sprint = false; r.press(&w); for _ in 0..10 { r.tick(&w) } assert!(r.s.crouch && r.s.slide == 0.0);
    // a jump leaves with a sprint's speed at most
    let mut r = Run::new(&w, 200.0); r.press(&w); for _ in 0..60 { r.tick(&w) } assert!(r.speed() > 9.0); r.i.jump_pressed = true; r.tick(&w); assert!(r.s.slide == 0.0 && !r.s.grounded && r.speed() <= SPRINT + 0.01 && r.s.height() == HEIGHT);
    assert_eq!(r.ev.iter().filter(|e| matches!(e, MoveEvent::SlideEnd)).count(), 1);
    // pulling back shortens it
    let mut a = Run::new(&w, 200.0); let far = a.slide(&w).1; let mut b = Run::new(&w, 200.0); b.press(&w); b.i.mv = -Vec2::Y; b.i.sprint = false; let p = b.s.pos; let mut n = 0; while b.s.slide > 0.0 { b.tick(&w); n += 1; assert!(n < 300) } let short = (b.s.pos - p).with_y(0.0).length(); println!("20 degrees: {far:.1} m, pulling back {short:.1} m"); assert!(short < far * 0.5);
}
#[test] fn it_can_be_steered() {
    let w = slope(20.0); let mut r = Run::new(&w, 200.0); r.press(&w); r.i.mv = vec2(1.0, 1.0).normalize(); for _ in 0..60 { r.tick(&w) }
    let turned = r.s.vel.x.atan2(-r.s.vel.z).to_degrees(); println!("turned {turned:.0} degrees in a second"); assert!(r.s.slide > 0.0 && (15.0..60.0).contains(&turned));
}
#[test] fn a_press_just_before_landing_counts() {
    let w = slope(0.0); let mut hit = vec![]; for early in [4usize, 8, 20] { let mut r = Run::new(&w, 200.0); r.i.jump_pressed = true; r.tick(&w); let mut n = 0; { let mut q = Run { s: r.s.clone(), i: r.i, m: r.m, ev: vec![] }; while !q.s.grounded { q.tick(&w); n += 1 } }
        for k in 0..n + 3 { r.i.crouch_pressed = k + early == n; r.tick(&w) } hit.push(r.starts()) } assert_eq!(hit, [1, 1, 0]);
}
#[test] fn under_a_low_beam_and_never_into_a_wall() {
    let add = |w: &mut PhysWorld, c: Vec3, size: Vec3, id: u32| { w.add(&Shape::boxy(Vec3::ZERO, size), c, Quat::IDENTITY, 1.0, Owner::Piece(id)); };
    // 1.4 m of room: a sprinter is stopped, a slide gets through and he stands up behind it
    let mut w = slope(0.0); let y = w.ground(0.0, 0.0); add(&mut w, vec3(0.0, y + 1.4 + 1.0, -2.0), vec3(6.0, 2.0, 0.6), 1);
    for slide in [false, true] { let mut r = Run::new(&w, 6.5); let mut deepest = 0.0f32; for n in 0..150 { if slide && n == 0 { r.i.crouch_pressed = true } r.tick(&w); deepest = deepest.max(inside(&w, &r.s)) } println!("beam, slide {slide}: z {:.1}, crouch {}, overlap {deepest:.3} m", r.s.pos.z, r.s.crouch); assert_eq!(r.s.pos.z < -3.0, slide); assert!(!r.s.crouch && deepest < 0.03) }
    // ends under a long low roof: he stays down
    let mut w = slope(0.0); add(&mut w, vec3(0.0, y + 1.4 + 0.5, -20.0), vec3(6.0, 1.0, 44.0), 1); let mut r = Run::new(&w, 8.5); r.slide(&w); for _ in 0..30 { r.tick(&w) } assert!(r.s.crouch && inside(&w, &r.s) < 0.03);
    // into walls at every angle, from every distance
    for k in 0..24 { let mut w = slope(10.0); let q = Quat::from_rotation_y(k as f32 * 0.13 - 1.5); let c = vec3(0.0, w.ground(0.0, 170.0), 170.0); w.add(&Shape::boxy(Vec3::ZERO, vec3(8.0, 6.0, 0.3)), c, q, 1.0, Owner::Piece(1)); let mut r = Run::new(&w, 185.0 + k as f32 * 0.2); r.press(&w); for _ in 0..240 { r.tick(&w); let d = inside(&w, &r.s); assert!(d < 0.03, "wall {k}: {d}") } }
}
/// Deepest overlap of the body with anything.
fn inside(w: &PhysWorld, s: &MoveState) -> f32 { let a = s.pos + Vec3::Y * (STEP_UP + RADIUS); let b = s.pos + Vec3::Y * (s.height() - RADIUS).max(STEP_UP + RADIUS); let mut c = vec![]; w.capsule_contacts(a, b, RADIUS, &mut c, |_| false); c.iter().map(|c| c.depth).fold(0.0, f32::max) }
#[test] fn ends_in_water_and_in_the_air() {
    // a ledge of 6 m after 4 m of flat ground
    let (n, s, o) = (257, 1.0, -128.0); let w = PhysWorld::new(HeightField { n, spacing: s, origin: vec2(o, o), h: (0..n * n).map(|k| if o + (k / n) as f32 * s > 40.0 { 20.0 } else { 14.0 }).collect() });
    let mut r = Run::new(&w, 60.0); while r.s.pos.z > 43.0 { r.tick(&w) } r.press(&w); let mut air = 0; let mut ended = 0; for _ in 0..90 { r.tick(&w); if !r.s.grounded { air += 1; if r.s.slide == 0.0 && ended == 0 { ended = air } } } println!("in the air for {air} ticks, slide over after {ended}"); assert!((10..=16).contains(&ended));
    let w = PhysWorld::new(HeightField { n, spacing: s, origin: vec2(o, o), h: (0..n * n).map(|k| if o + (k / n) as f32 * s > 40.0 { 0.3 } else { -3.0 }).collect() });
    let mut r = Run::new(&w, 60.0); while r.s.pos.z > 43.0 { r.tick(&w) } r.press(&w); for _ in 0..90 { r.tick(&w) } assert!(r.s.swimming && r.s.slide == 0.0 && !r.s.crouch);
}
#[test] fn the_same_twice_and_through_random_keys() {
    let w = slope(12.0); let go = |seed: u64| { let mut g = Rng::new(seed); let mut r = Run::new(&w, 200.0); let mut slides = 0; for _ in 0..3600 { if g.chance(0.03) { r.i.crouch_pressed = true } if g.chance(0.01) { r.i.jump_pressed = true } if g.chance(0.02) { r.i.sprint = !r.i.sprint } if g.chance(0.02) { r.i.mv = vec2(g.range(-1.0, 1.0), g.range(-0.3, 1.0)) } if g.chance(0.02) { r.i.yaw += g.range(-1.0, 1.0) }
            r.tick(&w); assert!(r.s.pos.is_finite()); assert!(r.s.slide <= 0.0 || (r.s.crouch && !r.s.sprinting)); slides = slides.max(r.starts()) } let ends = r.ev.iter().filter(|e| matches!(e, MoveEvent::SlideEnd)).count(); assert!(r.starts() - ends <= 1); (r.s.pos, slides) };
    let mut all = 0; for seed in 0..12 { let a = go(seed); assert_eq!(a, go(seed)); all += a.1 } println!("{all} slides in 12 minutes of random keys"); assert!(all > 20);
}

#[test]
fn slide_coasts_to_standing_without_a_second_sprint_press() {
    let w = slope(0.);
    let mut r = Run::new(&w, 60.);
    r.press(&w);
    assert!(r.s.slide > 0.);
    r.i.sprint = false;
    for _ in 0..90 { r.tick(&w); }
    assert!(r.s.slide == 0. && !r.s.crouch && !r.s.auto_crouch);
}
