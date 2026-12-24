//! VEH-07: the skiff floats, drives, runs ashore gently and never becomes a car. Sea level is 0.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{drive, tune::spec, *};
use VehicleKind::*;

fn sea(h: impl Fn(f32, f32) -> f32, th: &[Thing]) -> (Sim, Vehicles) { let r = reg(); let mut s = arena_in(&r, world(&r, 4.0, h, true, th), &[vec3(300.0, 0.0, 0.0), vec3(320.0, 0.0, 80.0)]); let at = spot(&s, Skiff, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); assert!(v.board(&mut s, 0, 0, Some(0))); (s, v) }

#[test] fn floats_level_and_still() {
    let (mut s, mut v) = sea(|_, _| -8.0, &[]); let p = v.cars[0].body.pos; hold(&mut v, &mut s, 1200, 0.0, 0.0, false); let c = &v.cars[0]; let o = c.body.origin(); println!("keel {:.3} m under the surface, up {:.4}, drift {:.3} m", -o.y, c.body.up().y, p.distance(c.body.pos)); assert!((-o.y - drive::DRAUGHT).abs() < 0.08 && c.body.up().y > 0.995 && p.distance(c.body.pos) < 0.1);
    // one crew each side of the boat makes no difference to the numbers, but a push does and settles again
    v.outside(&mut s, 0, 0.0, 0.0, vec3(2.0, 3.0, 0.0), None); hold(&mut v, &mut s, 600, 0.0, 0.0, false); assert!(v.cars[0].body.up().y > 0.995 && v.cars[0].body.vel.length() < 0.1);
}
#[test] fn numbers_on_water() {
    let sp = spec(Skiff); let (mut s, mut v) = sea(|_, _| -8.0, &[]); let mut t = 0; while v.cars[0].speed() < sp.top * 0.95 && t < 3000 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); t += 1 } hold(&mut v, &mut s, 600, 0.0, 1.0, false); let top = v.cars[0].speed(); let c = &v.cars[0]; println!("0 to 95 % {:.2} s, top {top:.2} of {}, plane {:.2}, origin {:.2}, nose {:.3}, x {:.2}", t as f32 / 60.0, sp.top, c.plane, c.body.origin().y, c.body.fwd().y, c.body.pos.x); assert!((top / sp.top - 1.0).abs() < 0.05); assert!(c.body.pos.x.abs() < 1.0);
    let a = v.cars[0].body.pos; let mut n = 0; while v.cars[0].speed() > 0.5 && n < 1200 { hold(&mut v, &mut s, 1, 0.0, -1.0, false); n += 1 } println!("stops in {:.1} m, {:.1} s", a.distance(v.cars[0].body.pos), n as f32 / 60.0); hold(&mut v, &mut s, 400, 0.0, -1.0, false); println!("reverse {:.2} of {}", -v.cars[0].speed(), sp.back); assert!((-v.cars[0].speed() / sp.back - 1.0).abs() < 0.05);
    let (mut s, mut v) = sea(|_, _| -8.0, &[]); hold(&mut v, &mut s, 400, 0.0, 1.0, false); let mut p = vec![]; let mut low = 1.0f32; for t in 0..1500 { hold(&mut v, &mut s, 1, 1.0, 1.0, false); if t > 200 { p.push(v.cars[0].body.pos) } low = low.min(v.cars[0].body.up().y) } let (lo, hi) = p.iter().fold((Vec3::MAX, Vec3::MIN), |b, p| (b.0.min(*p), b.1.max(*p))); println!("full circle {:.1} m at {:.1} m/s, least up {low:.3}", hi.x - lo.x, v.cars[0].body.vel.length()); assert!(low > 0.9 && hi.x - lo.x < 45.0); assert!(v.cars[0].body.pos.x > 0.0, "turned the wrong way");
}
#[test] fn runs_ashore_and_stays_there() {
    // beaches from flat to steep, and a cliff
    for (name, rise) in [("flat beach", 0.05), ("beach", 0.15), ("steep", 0.4), ("cliff", 3.0)] { let shore = -90.0; let h = move |_: f32, z: f32| ((shore - z) * rise).clamp(-6.0, 60.0); let (mut s, mut v) = sea(h, &[]); let mut high = 0.0f32; let mut up = 1.0f32; let mut far = 0.0f32;
        for _ in 0..1500 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); let c = &v.cars[0]; let o = c.body.origin(); high = high.max(o.y - s.phys.ground(o.x, o.z).max(0.0)); up = up.min(c.body.up().y); far = far.max(shore - c.body.pos.z) } let at = v.cars[0].body.pos;
        println!("{name:<10}: {far:5.1} m past the water line, at most {high:.2} m in the air, least up {up:.2}, then {:.2} m/s, health {:.0}", v.cars[0].body.vel.length(), v.cars[0].health); assert!(high < 0.8, "{name}: launched {high}"); assert!(far < 14.0, "{name}: drove {far} m inland"); assert!(v.cars[0].body.vel.length() < 0.3);
        for _ in 0..600 { hold(&mut v, &mut s, 1, 1.0, 1.0, false); } assert!(shore - v.cars[0].body.pos.z < far + 0.5, "{name}: creeps inland"); if rise < 1.0 { assert!(v.cars[0].body.pos.distance(at) < 3.0, "{name}: creeps over land") } hold(&mut v, &mut s, 1500, 0.0, -1.0, false); let back = v.cars[0].body.pos.z - at.z; println!("            25 s of reverse: {back:.1} m back"); assert!(back > 20.0 || rise > 1.0, "{name}: cannot get off again") }
}
#[test] fn over_a_sandbank_and_into_a_rock() {
    let (mut s, mut v) = sea(|_, z| if (z + 60.0).abs() < 5.0 { -0.1 } else { -5.0 }, &[("block", vec3(0.0, 3.0, -120.0), 0.0, 0.0)]); let mut high = 0.0f32; for _ in 0..900 { hold(&mut v, &mut s, 1, 0.0, 1.0, false); let c = &v.cars[0]; high = high.max(c.body.origin().y); assert!(c.body.pos.z > -120.0) } println!("bank: {high:.2} m up, ends at {} with {:.0} health", v.cars[0].body.pos, v.cars[0].health); assert!(high < 1.2);
}
#[test] fn cars_drown() {
    for k in [Truck, Buggy] { let r = reg(); let mut s = arena_in(&r, world(&r, 4.0, |_, z| (2.0 + z * 0.12).max(-6.0), true, &[]), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); v.board(&mut s, 0, 0, Some(0)); let ev = hold(&mut v, &mut s, 900, 0.0, 1.0, false); let c = &v.cars[0]; println!("{k:?}: stalls {:.2} m deep at {}", c.wade, c.body.pos); assert!(c.flooded && !c.engine && v.hud(0).is_some_and(|h| h.flooded)); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::EngineStall { .. })), 1); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::Splash { .. })), 1); assert!(c.wade < 6.5) }
}
