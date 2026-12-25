//! VEH-02 and the first half of VEH-03: numbers on a flat road against tune.rs, and driving that never comes apart.
mod common;
use common::*;
use pal_core::*;
use pal_vehicle::{drive, tune::spec, *};

const CARS: [VehicleKind; 2] = [VehicleKind::Truck, VehicleKind::Buggy];
/// Seconds and metres to 95 % of the top speed from `push`, `power` and the drag that belongs to them, by plain integration.
fn ideal(s: &tune::Spec) -> (f32, f32) { let (mut t, mut v, mut x) = (0.0f32, 0.0f32, 0.0f32); while v < s.top * 0.95 { let a = s.push.min(s.power / v.max(0.5)) - 0.35 * s.power / s.top.powi(3) * v * v; let a = a.min((s.top - v) * 4.0 + 0.35 * s.power / s.top.powi(3) * v * v); v += a * 1e-3; x += v * 1e-3; t += 1e-3; } (t, x) }
fn near(what: &str, got: f32, want: f32) { println!("{what:<34} {got:8.2}   tune {want:8.2}   {:+.1} %", (got / want - 1.0) * 100.0); assert!((got / want - 1.0).abs() < 0.05, "{what}: {got} instead of {want}"); }

#[test] fn numbers_of_the_road() {
    for k in CARS {
        let sp = spec(k); let (mut s, mut v) = driving(k); hold(&mut v, &mut s, 30, 0.0, 0.0, false); let x0 = v.cars[0].body.pos; let mut t = 0;
        while v.cars[0].speed() < sp.top * 0.95 && t < 3000 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); t += 1 } let (it, ix) = ideal(sp);
        near(&format!("{} 0 to 95 % of top, s", k.name()), t as f32 / 60.0, it); near("  distance for it, m", v.cars[0].body.pos.distance(x0), ix);
        hold(&mut v, &mut s, 600, 0.0, 1.0, false); near("  top speed, m/s", v.cars[0].speed(), sp.top);
        assert!(v.cars[0].body.pos.x.abs() < 0.2, "pulls to one side: {}", v.cars[0].body.pos);
        let (a, v0) = (v.cars[0].body.pos, v.cars[0].speed()); let mut t = 0; while v.cars[0].speed() > 0.3 && t < 1200 { hold(&mut v, &mut s, 1, 0.0, -1.0, false); t += 1 }
        near("  braking distance from top, m", v.cars[0].body.pos.distance(a), v0 * v0 / (2.0 * sp.brake)); assert!(v.cars[0].body.up().y > 0.999);
        hold(&mut v, &mut s, 400, 0.0, -1.0, false); near("  reverse, m/s", -v.cars[0].speed(), sp.back);
        // turning circle: full lock at a crawl
        let (mut s, mut v) = driving(k); let mut p = vec![]; for t in 0..1500 { let slow = v.cars[0].speed() < 2.5; hold(&mut v, &mut s, 1, 1.0, if slow { 0.4 } else { 0.0 }, false); if t > 300 { p.push(v.cars[0].body.at(vec3(0.0, 0.0, sp.wheels[2].hub.z))) } }
        let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p))); let r = drive::wheelbase(sp) / sp.lock.tan(); near("  turning circle of the rear axle, m", hi.x - lo.x, 2.0 * r);
    }
}
#[test] fn steering_goes_where_the_keys_say() {
    for k in CARS { for x in [1.0, -1.0] { let (mut s, mut v) = driving(k); hold(&mut v, &mut s, 90, 0.0, 1.0, false); hold(&mut v, &mut s, 60, x, 1.0, false); let p = v.cars[0].body.pos; assert!(p.x * x > 0.5 && p.z < -5.0, "{k:?} {x}: {p}") } }
}
#[test] fn a_slide_can_be_caught() {
    for k in CARS { let (mut s, mut v) = driving(k); hold(&mut v, &mut s, 240, 0.0, 1.0, false); let v0 = v.cars[0].speed(); let mut slip = 0.0f32;
        for _ in 0..50 { hold(&mut v, &mut s, 1, 1.0, 0.6, true); let b = &v.cars[0].body; slip = slip.max(b.fwd().angle_between(b.vel.normalize_or(b.fwd()))) }
        assert!(slip > 0.35, "{k:?}: the handbrake does nothing, {slip}"); let yaw = v.cars[0].body.yaw(); let mut n = 0; loop { hold(&mut v, &mut s, 1, 0.0, 1.0, false); n += 1; let b = &v.cars[0].body; if b.fwd().angle_between(b.vel.normalize_or(b.fwd())) < 0.08 && b.ang.y.abs() < 0.15 || n > 300 { break } }
        assert!(v.cars[0].speed() > v0 * 0.4, "{k:?}: a slide stops it"); println!("{k:?}: from {v0:.1} m/s, slip {:.0} deg, turned {:.0} deg, caught after {:.2} s at {:.1} m/s", slip.to_degrees(), yaw.to_degrees(), n as f32 / 60.0, v.cars[0].speed()); assert!(n < 120, "{k:?}: not caught"); assert!(v.cars[0].body.up().y > 0.9) }
}
#[test] fn full_lock_at_top_speed_does_not_flip() {
    for k in CARS { for hand in [false, true] { let (mut s, mut v) = driving(k); hold(&mut v, &mut s, 500, 0.0, 1.0, false); let mut low = 1.0f32; for t in 0..600 { let x = if (t / 45) % 2 == 0 { 1.0 } else { -1.0 }; hold(&mut v, &mut s, 1, x, 1.0, hand && t % 90 < 30); low = low.min(v.cars[0].body.up().y) } println!("{k:?} hand {hand}: least up.y {low:.3}, speed {:.1}", v.cars[0].speed()); assert!(low > 0.93, "{k:?} leans to {low}") } }
}
#[test] fn ten_minutes_of_anything() {
    for k in CARS { let r = reg(); let w = world(&r, 4.0, |x, z| Y + 5.0 * (x * 0.021).sin() * (z * 0.017).cos() + 0.35 * (x * 0.21).sin() * (z * 0.17).sin(), true, &[]); let mut s = arena_in(&r, w, &[vec3(6.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); v.board(&mut s, 0, 0, Some(0));
        let mut rng = math::Rng::new(5); let (mut x, mut y, mut h) = (0.0, 1.0, false); let (mut over, mut top, mut air) = (0, 0.0f32, 0.0f32);
        for t in 0..36000 { if t % 25 == 0 { x = [-1.0, 0.0, 0.0, 1.0][rng.below(4)]; y = if rng.chance(0.85) { 1.0 } else { -1.0 }; h = rng.chance(0.1); let p = v.cars[0].body.pos; if p.x.abs().max(p.z.abs()) > 850.0 { let (s1, c1) = (v.cars[0].body.fwd(), -p); x = if s1.cross(c1).y > 0.0 { -1.0 } else { 1.0 }; y = 1.0; h = false } } v.cars[0].fuel = 1.0; v.cars[0].health = 1e6; hold(&mut v, &mut s, 1, x, y, h); let c = &v.cars[0]; assert!(c.body.sane(), "tick {t}"); let o = c.middle(); assert!(o.y > s.phys.ground(o.x, o.z), "tick {t}: under the ground"); if c.body.up().y < 0.3 { over += 1 } top = top.max(c.body.vel.length()); air = air.max(c.air) }
        println!("{k:?}: 10 min, {over} ticks on its side, fastest {top:.1} m/s, longest jump {air:.2} s, at {}", v.cars[0].body.pos); assert_eq!(over, 0); assert!(top < drive::MAX_SPEED) }
}
/// Up a sharp kerb and off a sharp edge: no wheel jumps, nothing is thrown about.
#[test] fn kerbs_and_edges() {
    for k in CARS { for (name, up) in [("kerb 0.25 m", 0.25), ("kerb 0.5 m", 0.5), ("edge 1.5 m", -1.5), ("edge 4 m", -4.0)] { for speed in [5.0, 12.0, 20.0] {
        // the ground is sampled every half metre, so the step is as sharp as terrain can be here
        let r = reg(); let mut s = arena_in(&r, world(&r, 1.0, |_, z| if z < -40.0 { 20.0 + up } else { 20.0 }, true, &[]), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); v.board(&mut s, 0, 0, Some(0)); let (mut jump, mut least, mut air, mut rise) = (0.0f32, 1.0f32, 0.0f32, 0.0f32); let mut was = v.cars[0].tyres.map(|t| t.x);
        for _ in 0..900 { let go = if v.cars[0].speed() < speed { 1.0 } else { 0.0 }; hold(&mut v, &mut s, 1, 0.0, go, false); let c = &v.cars[0]; for i in 0..4 { let n = c.tyres[i].x; jump = jump.max((n - was[i]).abs()); was[i] = n } least = least.min(c.body.up().y); air = air.max(c.air); let o = c.body.origin(); rise = rise.max(o.y - 20.0 - up.max(0.0)); if c.body.pos.z < -90.0 { break } }
        let c = &v.cars[0]; println!("{k:?} {name:<11} at {speed:4.1}: wheel moves at most {:.0} cm per tick, least up {least:.2}, air {air:.2} s, body {rise:.2} m above the ground, health -{:.0}, rescues {}", jump * 100.0, spec(k).health - c.health, v.rescued); assert!(c.body.pos.z < -50.0, "{k:?} {name} {speed}: stuck at {}", c.body.pos); assert!(least > 0.6 && v.rescued == 0); } } }
}
/// Banks and cliffs met at every angle: a car climbs them, stops or slides back, but no spring throws it into the air.
/// The drive "Buggy bank 1 angle 0.76 at 9" once gained 46 in ten ticks and stood 7.0 m above the bank: the distance to the ground was found as if the ground were level, so a
/// car parallel to a 45 degree slope read contact at any height and its springs went on pushing in mid-air. `drive::down_to` finds the real distance.
#[test] fn steep_banks_do_not_throw() {
    let mut worst = (0.0f32, String::new()); let mut gain = (0.0f32, String::new());
    for k in CARS { for rise in [1.0f32, 1.6, 2.5, 5.0] { for step in 0..8 { for speed in [4.0, 9.0, 18.0] { let r = reg(); let a = step as f32 * 0.19; let mut s = arena_in(&r, world(&r, 1.0, |_, z| 20.0 + ((-z - 20.0) * rise).clamp(0.0, 14.0), true, &[]), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, a); let mut v = Vehicles::new(&mut s, &[at]); v.board(&mut s, 0, 0, Some(0)); { let b = &mut v.cars[0].body; b.vel = b.fwd() * speed; } let mut t = Thrown::default();
        for n in 0..600 { hold(&mut v, &mut s, 1, if n % 120 > 60 { 0.6 } else { 0.0 }, if n % 200 > 150 { -1.0 } else { 1.0 }, false); let b = v.cars[0].body; t.see(&v.cars[0], &s); let up = b.origin().y - 34.0; if up > worst.0 { worst = (up, format!("{k:?} bank {rise} angle {a:.2} at {speed}, tick {n}")) } } if t.most > gain.0 { gain = (t.most, format!("{k:?} bank {rise} angle {a:.2} at {speed}")) } } } } }
    println!("highest above the top of the bank: {:.1} m, {}; largest gain beyond the engine {:.0}, {}", worst.0, worst.1, gain.0, gain.1); // limit: 3.5 m, set by QA on 23 Dec. The worst honest case is "Buggy bank 1.6 angle 0.57 at 18", 2.66 m, a real jump over the crest; the old fault gave 7.0 m
    assert!(worst.0 < 3.5 && gain.0 < LIMIT, "{worst:?} {gain:?}");
}
/// The ground is measured rightly at every slope and tilt: a car that hangs parallel above a bank touches nothing, one that stands on it does with every wheel.
#[test] fn above_a_bank_is_not_on_it() {
    for deg in [0.0f32, 20.0, 35.0, 45.0, 55.0, 65.0] { let k = deg.to_radians().tan(); let r = reg(); let s = arena_in(&r, world(&r, 2.0, |_, z| 200.0 - z.clamp(-100.0, 100.0) * k, true, &[]), &[vec3(500.0, 0.0, 0.0), vec3(520.0, 0.0, 0.0)]); let n = s.phys.hf.normal(0.0, 0.0);
        for c in CARS { let sp = spec(c); for yaw in [0.0, 0.8, 1.57, 2.6] { for (gap, want) in [(0.0, 4), (1.0, 0), (2.0, 0), (4.0, 0)] { let q = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(yaw); let mut b = drive::Body::new(sp, vec3(0.0, s.phys.ground(0.0, 0.0), 0.0) + n * gap, q); let mut t: [drive::Tyre; 4] = Default::default(); let d = drive::Drive { engine: 0.0, gas: 0.0, steer: 0.0, hand: false, parked: false, level: None }; drive::roll(sp, &mut b, &mut t, &d, &s.phys.hf, &[], 1.0 / 180.0); let on = t.iter().filter(|t| t.on).count(); assert_eq!(on, want, "{c:?} on {deg} degrees, yaw {yaw}, {gap} m above it") } } } }
}
/// How steep a slope it climbs from a standstill, and what it does driving across one.
#[test] fn slopes() {
    for c in CARS { let mut up = vec![]; let mut across = vec![]; for deg in [15.0f32, 25.0, 30.0, 35.0, 40.0, 45.0, 50.0] { let k = deg.to_radians().tan(); let r = reg(); let mk = || arena_in(&r, world(&r, 2.0, |_, z| 400.0 - z.clamp(-300.0, 300.0) * k, true, &[]), &[vec3(500.0, 0.0, 0.0), vec3(520.0, 0.0, 0.0)]);
        for (yaw, out) in [(0.0, &mut up), (std::f32::consts::FRAC_PI_2, &mut across)] { let mut s = mk(); let at = spot(&s, c, 0.0, 0.0, yaw); let mut v = Vehicles::new(&mut s, &[at]); { let n = s.phys.hf.normal(0.0, 0.0); let b = &mut v.cars[0].body; *b = drive::Body::new(spec(c), at.pos + n * 0.05, Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(yaw)); } s.actors[0].mv.mode = MoveMode::Ground; if !v.board(&mut s, 0, 0, Some(0)) { out.push((deg, f32::NAN, 0.0, 0.0)); continue } let from = v.cars[0].body.pos; let mut least = 1.0f32; for _ in 0..300 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); least = least.min(v.cars[0].body.up().y) } let d = v.cars[0].body.pos - from; out.push((deg, if yaw == 0.0 { -d.z } else { -d.x }, d.z, least)) } }
        println!("{c:?} climbs in 5 s from a standstill (slope, metres along the map): {:?}", up.iter().map(|u| (u.0, u.1.round())).collect::<Vec<_>>()); println!("{c:?} across (slope, metres on, metres slid down, least up): {:?}", across.iter().map(|u| (u.0, u.1.round(), u.2.round(), (u.3 * 100.0).round() / 100.0)).collect::<Vec<_>>());
        assert!(up[0].1 > 20.0, "{c:?} does not climb 15 degrees"); /* the truck's push is less than the pull of 27 degrees, whatever holds its wheels */ assert!(across.iter().filter(|u| u.0 <= 35.0).all(|u| u.3 > 0.6), "{c:?} tips over on 35 degrees") }
}
/// The handbrake held on grass, 10 degrees downhill at 18 m/s, no gas: slower after 1.5 s, and it stands in the end.
#[test] fn a_long_pull_on_the_handbrake_stops_it_downhill() {
    for k in [VehicleKind::Truck, VehicleKind::Buggy] {
        let r = reg(); let w = world(&r, 32.0, |_, z| 300.0 + z * 10f32.to_radians().tan(), false, &[]); let mut s = arena_in(&r, w, &[vec3(4.0, 0.0, 800.0), vec3(80.0, 0.0, 800.0)]); let at = spot(&s, k, 0.0, 800.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); assert!(v.board(&mut s, 0, 0, Some(0)));
        while v.cars[0].speed() < 18.0 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); } let from = v.cars[0].speed(); let at = v.cars[0].body.pos; let mut log = vec![]; let mut stood = None;
        for t in 1..=900 { hold(&mut v, &mut s, 1, 0.0, 0.0, true); let c = &v.cars[0]; let sp = c.body.vel.length(); if t % 30 == 0 { log.push((sp * 10.0).round() / 10.0) } if t == 90 { assert!(sp < from - 1.0, "{k:?}: {from:.1} then {sp:.1} m/s") } if stood.is_none() && sp < 0.1 { stood = Some((t as f32 / 60.0, c.body.pos.distance(at))) } }
        println!("{k:?}: every half second {log:?}, stands after {stood:.1?} (s, m)"); assert!(stood.is_some(), "{k:?} never stands"); assert!(v.cars[0].body.vel.length() < 0.1, "{k:?} creeps away");
    }
}
/// The brake lamps do not flicker as she comes to a stop: lit until the pedal is let go or she really drives backwards; the handbrake lights them too.
#[test] fn brake_lamps_stay_lit() {
    let lit = |v: &Vehicles| v.snapshots[0].brake;
    for k in CARS { let mut s = arena(&[vec3(4.0, 0.0, 0.0), vec3(80.0, 0.0, 0.0)]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); assert!(v.board(&mut s, 0, 0, Some(0)));
        hold(&mut v, &mut s, 180, 0.0, 1.0, false); assert!(!lit(&v), "{k:?} under power"); hold(&mut v, &mut s, 2, 0.0, -1.0, false); assert!(lit(&v)); let mut off = None; for _ in 0..600 { hold(&mut v, &mut s, 1, 0.0, -1.0, false); if !lit(&v) { off = Some(v.cars[0].speed()); break } }
        assert!(off.is_some_and(|o| (-1.6..-0.9).contains(&o)), "{k:?}: off at {off:?} m/s"); hold(&mut v, &mut s, 60, 0.0, -1.0, false); assert!(!lit(&v), "{k:?} in reverse"); hold(&mut v, &mut s, 1, 0.0, 1.0, false); assert!(lit(&v), "{k:?} braked by the gas"); hold(&mut v, &mut s, 2, 0.0, 0.0, false); assert!(!lit(&v), "{k:?} let go"); hold(&mut v, &mut s, 2, 0.0, 0.0, true); assert!(lit(&v), "{k:?} handbrake") }
}
