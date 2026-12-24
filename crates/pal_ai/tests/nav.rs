//! Navigation tests on synthetic worlds. Includes nav.rs directly so it only needs pal_core (independent of the rest of pal_ai).
#[path = "../src/nav.rs"]
#[allow(dead_code)]
mod nav;
#[path = "../src/nearby.rs"]
mod nearby;
use nav::*;
use pal_core::{math::*, phys::*, *};
use std::time::Instant;

/// CPU time of this thread in ms: honest numbers while other builds hog the machine.
#[cfg(target_os = "macos")]
fn cpu_ms() -> f64 { clock(16) }
/// CPU time of all threads
#[cfg(target_os = "macos")]
fn all_cpu_ms() -> f64 { clock(12) }
fn clock(id: i32) -> f64 { #[repr(C)] struct Ts { s: i64, n: i64 } extern "C" { fn clock_gettime(id: i32, t: *mut Ts) -> i32; } let mut t = Ts { s: 0, n: 0 }; unsafe { clock_gettime(id, &mut t); } t.s as f64 * 1e3 + t.n as f64 / 1e6 }
#[cfg(not(target_os = "macos"))]
fn cpu_ms() -> f64 { clock(3) }
#[cfg(not(target_os = "macos"))]
fn all_cpu_ms() -> f64 { clock(2) }

fn world(n: usize, spacing: f32, f: impl Fn(f32, f32) -> f32) -> PhysWorld { let mut hf = HeightField::flat(n, spacing, 0.0); for j in 0..n { for i in 0..n { hf.h[j * n + i] = f(hf.origin.x + i as f32 * spacing, hf.origin.y + j as f32 * spacing) } } PhysWorld::new(hf) }
fn flat_world() -> PhysWorld { world(513, 4.0, |_, _| 5.0) }
fn put(w: &mut PhysWorld, s: &[Shape], p: Vec3, yaw: f32) -> Vec<ColliderId> { w.add_all(s, p, Quat::from_rotation_y(yaw), 1.0, Owner::Object(0)) }

/// Two-storey 10 x 10 m house: door 1.3 m wide in the -Z wall at x = 0, stairs along the -X side (foot at z = 2.5, top at z = -2.5), upper floor at y = 4.
fn house() -> Vec<Shape> {
    let b = |x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32| Shape::boxy(vec3(x0 + x1, y0 + y1, z0 + z1) * 0.5, vec3(x1 - x0, y1 - y0, z1 - z0)); let a = (4.0f32 / 5.0).atan();
    vec![b(-5., 5., -1.5, 0.1, -5., 5.), b(-5., -0.65, 0., 4., -5.12, -4.87), b(0.65, 5., 0., 4., -5.12, -4.87), b(-0.65, 0.65, 2.5, 4., -5.12, -4.87), b(-5., 5., 0., 4., 4.87, 5.12), b(-5.12, -4.87, 0., 4., -5., 5.), b(4.87, 5.12, 0., 4., -5., 5.),
        // upper floor around a 2.4 x 4.6 m stairwell, walls all round, roof
        b(-5., -4.2, 3.75, 4., -5., 5.), b(-1.8, 5., 3.75, 4., -5., 5.), b(-4.2, -1.8, 3.75, 4., -5., -2.3), b(-4.2, -1.8, 3.75, 4., 2.3, 5.),
        b(-5., 5., 4., 8., -5.12, -4.87), b(-5., 5., 4., 8., 4.87, 5.12), b(-5.12, -4.87, 4., 8., -5., 5.), b(4.87, 5.12, 4., 8., -5., 5.), b(-5., 5., 8., 8.25, -5., 5.),
        Shape::Box { c: vec3(-3.0, 2.05, 0.0) - vec3(0.0, a.cos(), a.sin()) * 0.1, h: vec3(1.0, 0.1, 3.2), rot: Quat::from_rotation_x(a) }]
}

fn solve(nav: &NavGrid, w: &PhysWorld, a: Vec3, b: Vec3) -> (PathKind, PathResult) { let mut s = PathService::new(); s.request(7, a, b); for _ in 0..2000 { s.run(nav, w, 600); if !s.pending(7) { return s.take(7).expect("result") } } panic!("no answer") }
/// Independent check: walk the points with exact capsules; returns (length, jumps, drops).
fn walk(w: &PhysWorld, from: Vec3, pts: &[NavPt]) -> (f32, usize, usize) {
    let (mut p, mut len, mut hops, mut drops) = (from, 0.0, 0, 0);
    for n in pts { let d = vec2(n.p.x - p.x, n.p.z - p.z).length(); len += d; if n.hop { hops += 1; assert!(d < 3.2 && n.p.y - p.y < 1.25, "jump too long: {p} -> {}", n.p); p = n.p; continue }
        let k = (d / 0.1).ceil().max(1.0) as i32; let a = p; let mut y = p.y;
        for i in 1..=k { let q = a.lerp(n.p, i as f32 / k as f32); // feet are 0.38 wide: slits do not count
            let h = [(0., 0.), (0.2, 0.), (-0.2, 0.), (0., 0.2), (0., -0.2)].map(|(x, z)| w.raycast(vec3(q.x + x, y + 0.65, q.z + z), -Vec3::Y, 50.0, |_| false).expect("floor").pos.y).into_iter().fold(-99., f32::max); if h < y - 0.65 { drops += 1; assert!(y - h < 4.5) } y = h;
            // (dropping off a ledge may brush a door post: the body slides past)
            let mut c = vec![]; w.capsule_contacts(vec3(q.x, y + 0.8, q.z), vec3(q.x, y + 1.45, q.z), 0.25, &mut c, |_| false); assert!(c.iter().all(|c| c.depth < if n.p.y < p.y - 0.4 { 0.12 } else { 0.03 }), "path runs into something at {q} (floor {y}): {c:?}, leg {a} -> {}", n.p); }
        if y > n.p.y + 1.0 { drops += 1; y = w.raycast(vec3(n.p.x, y + 0.1, n.p.z), -Vec3::Y, 5.0, |_| false).expect("floor").pos.y } // steps off an edge at the very end
        assert!((y - n.p.y).abs() < 0.5, "ends on the wrong floor: {y} vs {n:?}, leg from {a}, {pts:?}"); p = vec3(n.p.x, y, n.p.z); }
    (len, hops, drops)
}
fn end(r: &PathResult) -> Vec3 { r.pts.last().expect("points").p }

#[test] fn open_field() {
    let w = flat_world(); let nav = NavGrid::build(&w, &[]); let (a, b) = (vec3(3.2, 5., 4.7), vec3(33., 5., -20.)); let (k, r) = solve(&nav, &w, a, b);
    assert!(k == PathKind::Fine && r.complete && r.pts.len() == 1 && end(&r).distance(b) < 0.1, "{r:?}"); assert!(nav.line_walk(&w, a, b) && nav.walkable(&w, a) && !nav.walkable(&w, a + Vec3::Y * 3.0));
    let (k, r) = solve(&nav, &w, a, vec3(700., 5., 610.)); assert!(k == PathKind::Coarse && r.complete); let (l, ..) = walk(&w, a, &r.pts); assert!(l < 935.0, "coarse path should be nearly straight: {l}"); assert!(r.pts.windows(2).all(|p| p[0].p.distance(p[1].p) < 26.0));
}
#[test] fn around_wall() {
    let mut w = flat_world(); put(&mut w, &[Shape::boxy(vec3(0., 2., 0.), vec3(30., 4., 0.25))], vec3(0., 5., 0.), 0.3); let nav = NavGrid::build(&w, &[]); let (a, b) = (vec3(0., 5., 6.), vec3(0., 5., -6.));
    assert!(!nav.line_walk(&w, a, b)); let (_, r) = solve(&nav, &w, a, b); assert!(r.complete); let (l, h, _) = walk(&w, a, &r.pts); assert!(h == 0 && l > 25.0 && l < 36.0, "{l} {r:?}"); assert!(r.pts.len() < 8);
}
#[test] fn doorway_any_rotation() {
    for deg in [0.0f32, 15., 30., 45., 77., 90.] { for off in [vec2(0., 0.), vec2(0.13, 0.21), vec2(0.31, 0.4)] { let mut w = flat_world(); let (yaw, o) = (deg.to_radians(), vec3(40. + off.x, 5., -30. + off.y)); put(&mut w, &house(), o, yaw); let nav = NavGrid::build(&w, &[]); let q = Quat::from_rotation_y(yaw);
        let (a, b) = (o + q * vec3(3., 0., 12.), o + q * vec3(2., 0.1, 1.)); let (_, r) = solve(&nav, &w, a, b); assert!(r.complete && end(&r).distance(b) < 0.4, "{deg} {r:?}"); let (l, h, d) = walk(&w, a, &r.pts); assert!(l > 20. && l < 34. && h == 0 && d == 0, "{deg}: {l} {h} {d}");
        // and out again
        let (_, r) = solve(&nav, &w, b, a); assert!(r.complete); walk(&w, b, &r.pts); } }
}
#[test] fn upstairs_and_floors() {
    for deg in [0.0f32, 30., 45., 90.] { let mut w = flat_world(); let (yaw, o) = (deg.to_radians(), vec3(-40.2, 5., 60.1)); put(&mut w, &house(), o, yaw); let nav = NavGrid::build(&w, &[]); let q = Quat::from_rotation_y(yaw);
        let (a, b) = (o + q * vec3(0., 0., -12.), o + q * vec3(3., 4., 2.)); let (_, r) = solve(&nav, &w, a, b); assert!(r.complete && (end(&r).y - 9.0).abs() < 0.1, "{deg} {r:?}"); let (l, h, d) = walk(&w, a, &r.pts); assert!(l > 24. && h == 0 && d == 0, "{deg}: {l} {h} {d}");
        // straight below the goal: must take the stairs, never the floor
        let c = o + q * vec3(3., 0.1, 2.); let (_, r) = solve(&nav, &w, c, b); assert!(r.complete); let (l, _, d) = walk(&w, c, &r.pts); assert!(l > 12. && d == 0);
        // from upstairs to outside: may jump down the stairwell, but not through floor or walls (walk() checks)
        let (_, r) = solve(&nav, &w, b, a); assert!(r.complete); walk(&w, b, &r.pts);
        assert!(!nav.line_walk(&w, c, b) && !nav.line_walk(&w, b, c)); assert!((nav.nearest(&w, b, 2.).unwrap().y - 9.).abs() < 0.1 && (nav.nearest(&w, c, 2.).unwrap().y - 5.1).abs() < 0.1); }
}
#[test] fn fence_hop() {
    let mut w = flat_world(); put(&mut w, &[Shape::boxy(vec3(0., 0.5, 0.), vec3(200., 1.0, 0.12))], vec3(0., 5., 0.1), 0.4); let nav = NavGrid::build(&w, &[]); let (a, b) = (vec3(0., 5., 8.), vec3(1., 5., -8.));
    assert!(!nav.line_walk(&w, a, b)); let (_, r) = solve(&nav, &w, a, b); assert!(r.complete); let (l, h, _) = walk(&w, a, &r.pts); assert!(h == 1 && l < 19., "{l} {h} {r:?}");
    // 1.6 m: too high
    let mut w = flat_world(); put(&mut w, &[Shape::boxy(vec3(0., 0.8, 0.), vec3(30., 1.6, 0.12))], vec3(0., 5., 0.1), 0.0); let nav = NavGrid::build(&w, &[]); let (_, r) = solve(&nav, &w, a, b); assert!(r.complete && r.pts.iter().all(|p| !p.hop)); walk(&w, a, &r.pts);
    // 1 m platform: jump onto it
    let mut w = flat_world(); put(&mut w, &[Shape::boxy(vec3(0., 0.5, 0.), vec3(6., 1.0, 6.))], vec3(0., 5., 0.), 0.2); let nav = NavGrid::build(&w, &[]); let (_, r) = solve(&nav, &w, a, vec3(0., 6., 0.)); assert!(r.complete && end(&r).y > 5.9, "{r:?}"); assert_eq!(walk(&w, a, &r.pts).1, 1);
}
#[test] fn water() {
    // a lake with the rectangle x -10..10, z -40..40 and a sea trench
    let w = world(1025, 2.0, |x, z| if x.abs() < 10. && z.abs() < 40. { 2.0 } else if x > 60. && x < 80. && z < 500. { -3.0 } else { 6.0 }); let lakes = [WaterBody { center: Vec2::ZERO, half: vec2(12., 42.), level: 5.5 }]; let nav = NavGrid::build(&w, &lakes);
    assert!(nav.deep_water(&w, 0., 0.) && !nav.deep_water(&w, 30., 0.) && nav.deep_water(&w, 70., 0.) && !nav.walkable(&w, vec3(0., 2., 0.)));
    let (a, b) = (vec3(-14., 6., 28.), vec3(14., 6., 28.)); let (_, r) = solve(&nav, &w, a, b); assert!(r.complete); let (l, ..) = walk(&w, a, &r.pts); assert!(l > 30., "{l}"); let mut p = a; for n in &r.pts { for i in 0..50 { let q = p.lerp(n.p, i as f32 / 50.); assert!(!nav.deep_water(&w, q.x, q.z), "wades through {q}") } p = n.p }
    // start in the middle of the lake: still an answer that leads ashore
    let (_, r) = solve(&nav, &w, vec3(0., 3., 0.), vec3(20., 6., 0.)); assert!(!r.pts.is_empty() && nav.walkable(&w, r.pts[0].p), "{r:?}");
    // across the trench: only possible far south
    let (k, r) = solve(&nav, &w, vec3(50., 6., 200.), vec3(90., 6., 200.)); assert!(k == PathKind::Coarse && r.complete, "{k:?} {}", r.complete); assert!(r.pts.iter().any(|p| p.p.z > 498.));
}
#[test] fn dirty_updates() {
    let mut w = flat_world(); let mut nav = NavGrid::build(&w, &[]); let (a, b) = (vec3(2., 5., 6.), vec3(2., 5., -6.)); assert!(nav.line_walk(&w, a, b)); let s = Shape::boxy(vec3(0., 2., 0.), vec3(20., 4., 0.25)); let p = vec3(0., 5., 0.);
    let id = w.add(&s, p, Quat::IDENTITY, 1.0, Owner::Piece(1)); let (lo, hi) = (vec3(-10., 5., -0.2), vec3(10., 9., 0.2)); nav.mark_dirty(lo, hi); nav.mark_dirty(lo, hi); let mut n = 0; loop { let k = nav.update(&w, 8); if k == 0 { break } n += k } assert!((11..60).contains(&n), "{n}");
    assert!(!nav.line_walk(&w, a, b)); let (_, r) = solve(&nav, &w, a, b); assert!(r.complete && walk(&w, a, &r.pts).0 > 20.); w.remove(id); nav.mark_dirty(lo, hi); assert!(nav.update(&w, 1000) == n && nav.dirty() == 0 && nav.stats().0 == 0); assert!(nav.line_walk(&w, a, b)); assert_eq!(solve(&nav, &w, a, b).1.pts.len(), 1);
}
#[test] fn cliff_and_pass() {
    // a 25 m ridge along x = 0, vertical-ish, with a gentle pass around z = 300
    let w = world(1025, 2.0, |x, z| { let h = 8.0 + 3.0 * (x * 0.03).sin() * (z * 0.025).cos(); let pass = smoothstep(40., 15., (z - 300.).abs()); h + 25.0 * smoothstep(9., 3., x.abs()) * (1.0 - pass) }); let nav = NavGrid::build(&w, &[]);
    let (a, b) = (vec3(-120., w.ground(-120., -100.), -100.), vec3(150., w.ground(150., -60.), -60.)); let (k, r) = solve(&nav, &w, a, b); assert!(k == PathKind::Coarse && r.complete); assert!(r.pts.iter().any(|p| p.p.x.abs() < 14. && (p.p.z - 300.).abs() < 40.), "{r:?}");
    // follow it the way a bot does: fine paths to points ahead
    let mut p = a; let mut i = 0; let mut n = 0; while i + 1 < r.pts.len() || p.distance(b) > 1. { let mut j = i; while j + 1 < r.pts.len() && r.pts[j].p.distance(p) < 30. { j += 1 } let (_, f) = solve(&nav, &w, p, r.pts[j].p); assert!(f.complete, "{p} -> {}", r.pts[j].p); walk(&w, p, &f.pts); p = end(&f); i = j; n += 1; assert!(n < 100) }
    // short hop across the ridge escalates to the coarse level by itself
    let q = |x: f32, z: f32| vec3(x, w.ground(x, z), z); let (k, r) = solve(&nav, &w, q(-18., 150.), q(18., 150.)); assert!(k == PathKind::Coarse && r.complete);
}
#[test] fn silly_input() {
    let mut w = flat_world(); put(&mut w, &[Shape::boxy(vec3(0., 2., 0.), vec3(6., 4., 6.)), Shape::Sphere { c: vec3(12., 0.5, 0.), r: 1.2 }], vec3(0., 5., 0.), 0.1); let nav = NavGrid::build(&w, &[]);
    for (a, b) in [(vec3(0., 5., 0.), vec3(10., 5., 10.)), (vec3(10., 5., 10.), vec3(0., 5., 0.)), (vec3(5000., 5., 0.), vec3(1020., 5., 3.)), (vec3(1e30, -1e30, 1e9), vec3(-1e30, 0., 0.)), (vec3(f32::INFINITY, 0., 0.), Vec3::ZERO), (vec3(12., 5., 0.), vec3(12., 5., 0.)), (vec3(3., 300., 9.), vec3(-9., 5., 9.)), (vec3(-1024., 5., -1024.), vec3(-1023.9, 5., -1000.))] {
        let (_, r) = solve(&nav, &w, a, b); assert!(!r.pts.is_empty() && r.pts.iter().all(|p| p.p.is_finite()), "{a} {b}"); nav.line_walk(&w, a, b); nav.walkable(&w, a); nav.nearest(&w, a, 1e9); nav.deep_water(&w, a.x, a.z); }
    let mut n = nav; n.mark_dirty(vec3(1e9, 0., 1e9), vec3(-1023., 0., 1010.)); n.update(&w, 100_000); let mut s = PathService::new(); s.cancel(3); assert!(s.take(3).is_none() && !s.pending(3)); s.penalise(Vec3::splat(1e9)); s.request(1, Vec3::ZERO, Vec3::X); s.cancel(1); s.run(&n, &w, 600); assert!(s.take(1).is_none());
}
#[test] fn off_a_ledge() {
    // a doorway whose sill is 1.4 m above the ground outside: way out only, at any grid offset
    for i in 0..8 { let mut w = flat_world(); let (o, q) = (vec3(3. + i as f32 * 0.07, 6.3, 2. + i as f32 * 0.11), Quat::from_rotation_y(i as f32 * 0.2)); put(&mut w, &house(), o, i as f32 * 0.2); let nav = NavGrid::build(&w, &[]); let (a, b) = (o + q * vec3(1., 0.1, 1.), o + q * vec3(2., -1.3, -12.));
        let (_, r) = solve(&nav, &w, a, b); assert!(r.complete, "{i} {r:?}"); assert_eq!(walk(&w, a, &r.pts).2, 1); let (_, r) = solve(&nav, &w, b, a); assert!(!r.complete && end(&r).y < 5.6); walk(&w, b, &r.pts); }
}
#[test] fn player_fort() {
    // ramp (5 x 5 x 4) up to a floor piece, a second ramp to the next floor, walls around: built and torn down through dirty updates
    let mut w = flat_world(); let mut nav = NavGrid::build(&w, &[]); let a = (4.0f32 / 5.0).atan(); let o = vec3(22.5, 5., 12.5); let ramp = |c: Vec3, yaw: f32| (Shape::Box { c: vec3(0., 2., 0.) - vec3(0., a.cos(), a.sin()) * 0.1, h: vec3(2.5, 0.1, 3.2), rot: Quat::from_rotation_x(a) }, o + c, yaw);
    let b = |s: Vec3, c: Vec3| (Shape::boxy(Vec3::ZERO, s), o + c, 0.0); let pieces = [ramp(vec3(0., 0., 0.), 0.), b(vec3(5., 0.2, 5.), vec3(0., 3.9, -5.)), b(vec3(5., 0.2, 5.), vec3(5., 3.9, -5.)), ramp(vec3(5., 4., 0.), std::f32::consts::PI), b(vec3(5., 0.2, 5.), vec3(5., 7.9, 5.)), b(vec3(5., 4., 0.2), vec3(5., 6., -7.4)), b(vec3(5., 4., 0.2), vec3(0., 2., -7.4))];
    let ids: Vec<_> = pieces.iter().enumerate().map(|(i, (s, p, y))| { nav.mark_dirty(*p - vec3(3.6, 3., 3.6), *p + vec3(3.6, 5., 3.6)); w.add(s, *p, Quat::from_rotation_y(*y), 1.0, Owner::Piece(i as u32)) }).collect(); while nav.update(&w, 8) > 0 {}
    let (from, to) = (o + vec3(-6., 0., 9.), o + vec3(5., 8., 5.)); let (_, r) = solve(&nav, &w, from, to); assert!(r.complete, "{r:?}"); assert_eq!(walk(&w, from, &r.pts).1, 0);
    w.remove(ids[3]); nav.mark_dirty(o + vec3(1., 3., -4.), o + vec3(9., 9., 4.)); nav.update(&w, 999); let (_, r) = solve(&nav, &w, from, to); assert!(!r.complete); walk(&w, from, &r.pts);
}
#[test] fn unreachable_tower() {
    // a floor on stilts 8 m up: quick best effort to somewhere below, without flooding the window
    let mut w = flat_world(); put(&mut w, &[Shape::boxy(vec3(0., 7.9, 0.), vec3(5., 0.2, 5.)), Shape::boxy(vec3(2.4, 4., 2.4), vec3(0.2, 8., 0.2)), Shape::boxy(vec3(-2.4, 4., -2.4), vec3(0.2, 8., 0.2))], vec3(20., 5., 0.), 0.); let nav = NavGrid::build(&w, &[]); let (a, b) = (vec3(-5., 5., 3.), vec3(20., 13., 0.));
    let mut s = PathService::new(); s.request(1, a, b); let mut t = 0; while s.pending(1) { s.run(&nav, &w, 600); t += 1 } let (k, r) = s.take(1).unwrap(); assert!(k == PathKind::Fine && !r.complete && t <= 5, "{t} ticks"); let e = end(&r); assert!(vec2(e.x - 20., e.z).length() < 4. && e.y < 5.5, "{e}"); walk(&w, a, &r.pts);
    let (_, r) = solve(&nav, &w, b, a); assert!(r.pts.iter().all(|p| p.p.y > 12.), "8 m is too far to drop"); // stays up there
}
#[test] fn penalty_and_determinism() {
    let mut w = flat_world(); let mut r = Rng::new(5); for _ in 0..1500 { let p = vec3(r.range(-60., 60.), 5., r.range(-60., 60.)); put(&mut w, &[Shape::Cyl { c: Vec3::ZERO, r: 0.4, h: 6.0 }], p, 0.0); } let nav = NavGrid::build(&w, &[]); let run = || { let mut s = PathService::new(); let mut r = Rng::new(9); let mut o = vec![];
        for t in 0..600u32 { let who = t % 49; if !s.pending(who) { if let Some(x) = s.take(who) { for p in &x.1.pts { o.push(p.p.to_array().map(f32::to_bits)) } } let mut q = || vec3(r.range(-55., 55.), 5., r.range(-55., 55.)); s.request(who, q(), q()) } s.run(&nav, &w, 600) } o }; let a = run(); assert!(a.len() > 100 && a == run());
    let w = flat_world(); let nav = NavGrid::build(&w, &[]); let mut s = PathService::new(); s.penalise(vec3(0., 5., 0.)); s.request(1, vec3(-10., 5., 0.), vec3(10., 5., 0.)); for _ in 0..50 { s.run(&nav, &w, 600) } let p = s.take(1).unwrap().1; let mut a = vec3(-10., 5., 0.); let mut m = 9f32; for n in &p.pts { for i in 0..=100 { m = m.min(a.lerp(n.p, i as f32 / 100.).distance(vec3(0., 5., 0.))) } a = n.p } assert!(m > 0.8, "path keeps away from the stuck place: {m}");
}

#[test] fn timing() {
    let mut w = world(1025, 2.0, |x, z| { let p = vec2(x, z); 26.0 * smoothstep(1000., 780., p.length()) - 6.0 + 16.0 * fbm2(p / 170.0, 4, 3) + 1.2 * fbm2(p / 14.0, 2, 8) }); let mut r = Rng::new(1); let mut homes = vec![];
    while homes.len() < 300 { let p = r.in_disc() * 850.; let y = w.ground(p.x, p.y); if y < 1.5 { continue } let o = vec3(p.x, y + 0.2, p.y); put(&mut w, &house(), o, r.range(0., 6.28)); homes.push(o) }
    let mut n = 0; while n < 15000 { let p = r.in_disc() * 950.; let y = w.ground(p.x, p.y); if y < 0.5 || homes.iter().any(|h| h.distance(vec3(p.x, y, p.y)) < 9.) { continue } put(&mut w, &[Shape::Cyl { c: -Vec3::Y, r: r.range(0.25, 0.5), h: 8.0 }], vec3(p.x, y, p.y), 0.); n += 1 }
    let (t, c) = (Instant::now(), all_cpu_ms()); let mut nav = NavGrid::build(&w, &[]); let c = all_cpu_ms() - c; let ms = t.elapsed().as_secs_f32() * 1e3; let (d, b) = nav.stats(); println!("build {ms:.0} ms wall ({c:.0} ms CPU over all threads, tests running), {d} dense blocks, {:.1} MB", b as f32 / 1e6);
    // 49 bots ask again the moment they have an answer; 3 in 4 are near goals, some of those inside houses
    let mut s = PathService::new(); let mut asked = [(0u32, false); 49]; let (mut worst, mut sum, ticks) = (0f64, 0f64, 6000u32); let mut lat = [vec![], vec![]]; let (mut ok, mut fail, mut pts) = (0, 0, 0); let mut times = vec![];
    for t in 0..ticks { for who in 0..49u32 { if s.pending(who) { continue } if let Some((k, x)) = s.take(who) { if x.complete { ok += 1 } else { fail += 1 } pts += x.pts.len(); lat[(k == PathKind::Coarse) as usize].push(t - asked[who as usize].0) }
            let g = |v: Vec2, w: &PhysWorld| vec3(v.x, w.ground(v.x, v.y), v.y); let home = *r.pick(&homes); let a = if r.chance(0.3) { home + vec3(1., 0.1, 1.) } else { g(r.in_disc() * 800., &w) }; let b = if r.chance(0.25) { g(r.in_disc() * 800., &w) } else if r.chance(0.3) { home + vec3(2., if r.chance(0.5) { 4. } else { 0.1 }, 2.) } else { g(vec2(a.x, a.z) + r.in_disc() * 40., &w) }; s.request(who, a, b); asked[who as usize] = (t, true) }
        let i = cpu_ms(); s.run(&nav, &w, 600); let e = cpu_ms() - i; worst = worst.max(e); sum += e; times.push(e) }
    times.sort_by(f64::total_cmp); println!("run(600): avg {:.3} ms, p99 {:.3}, worst {:.3} ms; {ok} complete, {fail} partial, {:.1} pts each", sum / ticks as f64, times[times.len() * 99 / 100], worst, pts as f32 / (ok + fail) as f32);
    for (n, l) in ["fine", "coarse"].iter().zip(&mut lat) { l.sort(); println!("{n}: {} paths, latency ticks avg {:.1} p95 {} max {}", l.len(), l.iter().sum::<u32>() as f32 / l.len() as f32, l[l.len() * 95 / 100], l[l.len() - 1]) }
    let mut k = 0; for h in homes.iter().take(60) { nav.mark_dirty(*h - vec3(5., 0., 5.), *h + vec3(5., 8., 5.)) } let i = cpu_ms(); loop { let c = nav.update(&w, 16); if c == 0 { break } k += c } println!("update: {k} house blocks, {:.1} us each", (cpu_ms() - i) * 1e3 / k as f64);
    let (mut c, i) = (0, cpu_ms()); for _ in 0..20000 { let a = r.in_disc() * 800.; let b = a + r.in_disc() * 30.; if nav.line_walk(&w, vec3(a.x, w.ground(a.x, a.y), a.y), vec3(b.x, w.ground(b.x, b.y), b.y)) { c += 1 } } println!("line_walk: {:.2} us each ({c} of 20000 clear)", (cpu_ms() - i) * 1e3 / 20000.);
}

/// A closed door leaf seals the house for the grid unless it is known as a door; that also survives re-rasterising next to it.
#[test] fn closed_doors_are_passable_when_known() {
    let mut w = flat_world(); put(&mut w, &house(), vec3(0.0, 5.0, 0.0), 0.0);
    w.add_all(&[Shape::boxy(vec3(0.0, 1.25, -5.0), vec3(1.3, 2.5, 0.1))], vec3(0.0, 5.0, 0.0), Quat::IDENTITY, 1.0, Owner::Object(1)); // the leaf
    let (a, b) = (vec3(0.0, 5.0, -12.0), vec3(2.5, 5.1, 2.0));
    let shut = NavGrid::build(&w, &[]); assert!(!solve(&shut, &w, a, b).1.complete, "an unknown leaf must be a wall, or this test proves nothing");
    let mut nav = NavGrid::build_with_doors(&w, &[], vec![false, true]); let r = solve(&nav, &w, a, b).1; assert!(r.complete, "{r:?}"); assert!(r.pts.iter().any(|p| p.p.x.abs() < 1.2 && (p.p.z + 5.0).abs() < 2.5), "through the door, not around: {:?}", r.pts);
    nav.mark_dirty(vec3(-2.0, 4.0, -7.0), vec3(2.0, 9.0, -3.0)); while nav.dirty() > 0 { nav.update(&w, 64); } assert!(solve(&nav, &w, a, b).1.complete, "sealed again after a re-raster");
}

fn bx(x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32) -> Shape { Shape::boxy(vec3(x0 + x1, y0 + y1, z0 + z1) * 0.5, vec3(x1 - x0, y1 - y0, z1 - z0)) }
/// Flights along Z, one storey each, alternating direction and bay (x 0..2 up, 2..4 back), so there is headroom.
fn stairs(floors: usize, storey: f32, y0: f32) -> Vec<Shape> {
    let mut v = vec![]; let run = 6.0f32; let a = (storey / run).atan(); for f in 0..floors { let up = f % 2 == 0; let y = y0 + f as f32 * storey; let r = Quat::from_rotation_x(if up { -a } else { a });
        v.push(Shape::Box { c: vec3(if up { 1.0 } else { 3.0 }, y + storey * 0.5, 0.0) - r * Vec3::Y * 0.1, h: vec3(0.95, 0.1, (run * run + storey * storey).sqrt() * 0.5), rot: r }) } v
}
fn floor(y: f32) -> Vec<Shape> { vec![bx(-9., 0., y - 0.2, y, -8., 8.), bx(0., 4.1, y - 0.2, y, 3., 8.), bx(0., 4.1, y - 0.2, y, -8., -3.), bx(4.1, 9., y - 0.2, y, -8., 8.)] }
/// Seven decks of 2.8 m over a hull floor, a roof, and tables with shelves in one column on every deck: more surfaces than the grid keeps.
#[test] fn seven_decks_with_furniture() {
    let mut w = flat_world(); let mut v = vec![]; for d in 0..8 { let y = 0.4 + d as f32 * 2.8; if d == 0 { v.push(bx(-9., 9., 0.0, y, -8., 8.)) } else { v.extend(floor(y)) } if d < 7 { for (x, z) in [(-6., -4.), (-6., 2.), (6., 4.)] { v.push(bx(x, x + 1.6, y + 0.7, y + 0.8, z, z + 1.6)); v.push(bx(x, x + 1.6, y + 1.2, y + 1.3, z, z + 1.6)) } } }
    v.extend(stairs(7, 2.8, 0.4)); put(&mut w, &v, vec3(0., 5., 0.), 0.0); let nav = NavGrid::build(&w, &[]); let mut lost = vec![]; let mut cut = vec![];
    for d in 0..8 { for (x, z) in [(-7.5, -6.), (-5.0, 6.5), (7.5, 0.0)] { let p = vec3(x, 5.4 + d as f32 * 2.8, z); if !nav.walkable(&w, p) { lost.push(p) } } let (_, r) = solve(&nav, &w, vec3(-7.5, 5.4, 6.), vec3(-7.5, 5.4 + d as f32 * 2.8, 5.)); if !r.complete { cut.push(d) } }
    println!("ship: spots missing {lost:?}, decks without a path {cut:?}"); assert!(lost.is_empty() && cut.is_empty());
}
/// A tower with its roof 44 m up and a floor every 4 m: 11 floors and the street are more levels than the grid keeps. Prints where it ends.
#[test] fn roof_at_44_metres() {
    let mut w = flat_world(); let mut v = vec![]; for d in 1..12 { v.extend(floor(d as f32 * 4.0)) } v.extend(stairs(11, 4.0, 0.0)); put(&mut w, &v, vec3(0., 5., 0.), 0.0);
    // the same block again across the street, so that a wrong tower can be climbed too
    put(&mut w, &v, vec3(30., 5., 0.), 0.0); let nav = NavGrid::build(&w, &[]); let top = |d: usize, x: f32| vec3(x - 6., 5. + d as f32 * 4.0, 0.);
    let lost: Vec<usize> = (1..12).filter(|d| !nav.walkable(&w, top(*d, 0.0))).collect(); let mut up = vec![]; let mut down = vec![];
    for d in 1..12 { let t = Instant::now(); if solve(&nav, &w, vec3(-20., 5., 10.), top(d, 0.0)).1.complete { up.push(d) } if d == 11 { println!("tower: the longest climb took {:.1} ms in all", t.elapsed().as_secs_f64() * 1e3) } if solve(&nav, &w, top(d, 0.0), vec3(-20., 5., 10.)).1.complete { down.push(d) } }
    let over = solve(&nav, &w, vec3(-20., 5., 10.), top(11, 30.0)).1.complete; println!("tower: floors missing from the grid {lost:?}, reached from the street {up:?}, street reached from {down:?}, roof of the second tower {over}"); assert!(lost.is_empty() && up.len() == 11 && down.len() == 11 && over);
}
/// The river: 1.6 m deep between steep banks, with a winding path 3 m wide and 0.24 m under the surface.
#[test] fn path_under_water() {
    let mid = |z: f32| 6. * (z / 25.).sin(); let w = world(1025, 0.5, |x, z| if x.abs() > 16. || z.abs() > 118. { 6.0 } else if (x - mid(z)).abs() < 1.5 { 4.76 } else { 3.4 }); let nav = NavGrid::build(&w, &[WaterBody { center: Vec2::ZERO, half: vec2(18., 122.), level: 5.0 }]); assert!(nav.deep_water(&w, 12., 0.) && !nav.deep_water(&w, 0., 0.));
    let (a, b) = (vec3(mid(-100.), 4.76, -100.), vec3(mid(100.), 4.76, 100.)); let (_, r) = solve(&nav, &w, a, b); println!("ford: complete {}, {} points", r.complete, r.pts.len()); assert!(r.complete);
}
/// Bunker in a cutting: one door is a trap, two doors are not, open ground is not.
#[test] fn ways_out_of_a_bunker() {
    let cut = |x: f32, z: f32| if x.abs() < 7. && z.abs() < 5. { 2.0 } else if z.abs() < 1.5 && x.abs() < 14. { 2.0 + (x.abs() - 7.) * 0.43 } else { 5.0 }; let mut w = world(1025, 0.5, cut);
    let shell = |two: bool| { let mut v = vec![bx(-7., 7., 4.8, 5.0, -5., 5.), bx(-7., 7., 2., 5., -5.2, -4.8), bx(-7., 7., 2., 5., 4.8, 5.2), bx(6.8, 7.2, 2., 5., -5., -0.7), bx(6.8, 7.2, 2., 5., 0.7, 5.), bx(-7.2, -6.8, 2., 5., -5., -0.7), bx(-7.2, -6.8, 2., 5., 0.7, 5.)]; if !two { v.push(bx(-7.2, -6.8, 2., 5., -0.8, 0.8)) } v };
    let ids = w.add_all(&shell(false), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(0)); let p = vec3(3., 2., 3.); let nav = NavGrid::build(&w, &[]); assert!(nav.sunken(&w, p) && !nav.sunken(&w, vec3(40., 5., 0.))); assert_eq!(nav.ways_out(&w, p), 1);
    for i in ids { w.remove(i) } w.add_all(&shell(true), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Object(0)); let nav = NavGrid::build(&w, &[]); let t = Instant::now(); assert_eq!(nav.ways_out(&w, p), 2); println!("ways_out: {:.1} ms", t.elapsed().as_secs_f64() * 1e3); assert_eq!(nav.ways_out(&w, vec3(40., 5., 0.)), 2);
}

/// A 2 m face with a ledge half way up under an overhang, and a real way up 30 m along: one jump cannot be stacked on another.
#[test] fn no_double_jump_up_a_face() {
    let mut w = flat_world(); let v = vec![bx(-40., 30., 0., 1.1, -8., 0.), bx(-40., 30., 1.1, 2.0, -0.45, 0.), Shape::Box { c: vec3(33., 0.5, -4.), h: vec3(3.3, 0.1, 4.), rot: Quat::from_rotation_z(-0.35) }]; put(&mut w, &v, vec3(0., 5., 0.), 0.0); let nav = NavGrid::build(&w, &[]);
    let (_, r) = solve(&nav, &w, vec3(-5., 5., 3.), vec3(-5., 7., -0.25)); let mut last = 5.0; for p in &r.pts { assert!(p.p.y - last <= 1.2, "rises {:.1} m in one go: {:?}", p.p.y - last, r.pts); last = p.p.y }
}
