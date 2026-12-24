//! VEH-04, 05, 08 and the second half of 03: what crashes, people, builds, fire, fuel and roofs do.
mod common;
use common::*;
use pal_build::{Placement, SlotKey};
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{tune::spec, *};
use VehicleKind::*;

/// Kind `k` at `speed` towards -Z with actor 0 at the wheel; things stand where they are told.
fn run_at(k: VehicleKind, speed: f32, y: f32, th: &[Thing], people: &[Vec3]) -> (Sim, Vehicles) {
    let r = reg(); let mut spots = vec![vec3(30.0, 0.0, 30.0)]; spots.extend_from_slice(people); if people.is_empty() { spots.push(vec3(80.0, 0.0, 80.0)) } let mut s = arena_in(&r, world(&r, 32.0, |_, _| y, true, th), &spots); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); assert!(v.board(&mut s, 0, 0, Some(0))); let b = &mut v.cars[0].body; b.vel = b.fwd() * speed; (s, v)
}
fn lost(s: &Sim, i: usize) -> f32 { 200.0 - s.actors[i].health - s.actors[i].shield }
fn full(s: &mut Sim) { for a in &mut s.actors { a.health = 100.0; a.shield = 100.0 } }
fn kills(ev: &[GameEvent], who: u32) -> usize { ev.iter().filter(|e| matches!(e, GameEvent::Eliminated { by: Some(b), .. } if *b == who)).count() }

#[test] fn a_crash_hurts_more_the_faster_it_is_and_once() {
    for k in [Truck, Buggy] { let mut last = (-1.0, -1.0); for speed in [2.0, 4.5, 9.0, 14.0, 19.0, 26.0] {
        let (mut s, mut v) = run_at(k, speed, Y, &[("block", vec3(0.0, 0.0, -8.0), 0.0, 0.0)], &[]); full(&mut s); let ev = hold(&mut v, &mut s, 240, 0.0, 0.0, false); let (car, man) = (spec(k).health - v.cars[0].health, lost(&s, 0)); let hits = ev.iter().filter(|e| matches!(e, GameEvent::Damage { target: 0, .. })).count();
        println!("{k:?} into a wall at {speed:4.1} m/s: vehicle -{car:.0}, driver -{man:.0} in {hits} hits, {} impacts, z {:.2}", vehicle(&ev, |e| matches!(e, VehicleEvent::Impact { .. })), v.cars[0].body.pos.z);
        if speed < 5.0 { assert_eq!((car, man), (0.0, 0.0)) } assert!(car >= last.0 && man >= last.1); assert!(hits <= 1, "{hits} hits"); assert!(v.cars[0].body.pos.z > -8.0); last = (car, man) } assert!(last.0 > 100.0 && last.1 > 25.0) }
}
#[test] fn a_long_fall_hurts_once() {
    for k in [Truck, Buggy] { let mut last = -1.0; for h in [1.0, 4.0, 12.0, 25.0, 40.0] { let (mut s, mut v) = run_at(k, 0.0, Y, &[], &[]); full(&mut s); v.cars[0].body.pos.y += h; let ev = hold(&mut v, &mut s, 300, 0.0, 0.0, false); let man = lost(&s, 0); let n = ev.iter().filter(|e| matches!(e, GameEvent::Damage { target: 0, .. })).count(); println!("{k:?} from {h:4.1} m: vehicle -{:.0}, driver -{man:.0}, up {:.2}", spec(k).health - v.cars[0].health, v.cars[0].body.up().y); assert!(man >= last && n <= 1, "{n}"); if h <= 4.0 { assert_eq!(man, 0.0) } assert!(v.cars[0].body.up().y > 0.99); last = man } assert!(last > 10.0) }
}
#[test] fn running_people_over() {
    for k in [Truck, Buggy] { let mut last = -1.0; for speed in [2.2, 4.0, 9.0, 15.0, 24.0] { let (mut s, mut v) = run_at(k, speed, Y, &[], &[vec3(0.0, 0.0, -6.0)]); full(&mut s); let ev = play(&mut v, &mut s, 150, |_, v, _, i| i[0].mv.y = if v.cars[0].speed() < speed { 0.6 } else { 0.0 });
        let d = lost(&s, 1); let n = vehicle(&ev, |e| matches!(e, VehicleEvent::Ram { by: Some(0), actor: 1, .. })); println!("{k:?} hits somebody at {speed:4.1} m/s: -{d:.0}, {n} meetings, thrown {:.1} m", s.actors[1].mv.pos.distance(vec3(0.0, Y, -6.0))); if speed < 5.0 { assert_eq!(d, 0.0) } assert!(n <= 1 || speed < 5.0 && n < 4); assert!(d >= last); last = d } assert!(last > 50.0) }
    let (mut s, mut v) = run_at(Truck, 21.0, Y, &[], &[vec3(0.0, 0.0, -6.0), vec3(70.0, 0.0, 70.0)]); s.actors[1].health = 20.0; s.actors[1].shield = 0.0; let ev = hold(&mut v, &mut s, 60, 0.0, 1.0, false); assert!(!s.actors[1].alive); assert_eq!(kills(&ev, 0), 1, "{ev:?}");
}
#[test] fn light_things_give_way_and_trees_stand() {
    let (mut s, mut v) = run_at(Buggy, 20.0, Y, &[("fence", vec3(0.0, 0.0, -8.0), 0.0, 90.0), ("tree", vec3(0.0, 0.0, -30.0), 0.0, 280.0)], &[]); let ev = hold(&mut v, &mut s, 40, 0.0, 1.0, false); assert!(!s.objects[0].alive); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::Smash { .. })), 1); assert!(v.cars[0].speed() > 12.0, "{}", v.cars[0].speed()); hold(&mut v, &mut s, 200, 0.0, 1.0, false); assert!(s.objects[1].alive); assert!(v.cars[0].body.pos.z > -30.0 || v.cars[0].body.pos.x.abs() > 0.4);
}
#[test] fn builds_break_by_speed_and_material() {
    for k in [Truck, Buggy] { for res in [Resource::Wood, Resource::Brick, Resource::Metal] { let hp = pal_build::build_stats(res).0; let mut line = String::new();
        for speed in [4.0, 8.0, 12.0, 14.0, 17.0, 20.0, 23.0, 28.0] { let (mut s, mut v) = run_at(k, speed, 4.0, &[], &[]); v.cars[0].body.pos.x += 2.5; let id = s.build.place(&Placement { key: SlotKey::wall(ivec3(0, 1, -2), 0), rot: 0, valid: true }, res, 0, &mut s.phys).expect("a wall"); if let Some(p) = s.build.pieces.get_mut(&id) { p.hp = hp; p.built = 1.0 }
            // hold the speed up to the wall
            let mut ev = vec![]; let mut free = true; for _ in 0..200 { free &= v.cars[0].body.pos.z > -6.0; if free { let b = &mut v.cars[0].body; b.vel = b.fwd() * speed } ev.extend(hold(&mut v, &mut s, 1, 0.0, 0.0, false)) } let left = s.build.pieces.get(&id).map(|p| p.hp); line += &format!(" {speed}:{}", left.map_or("gone".into(), |h| format!("{h:.0}")));
            let want = spec(k).ram * speed * speed >= hp; assert_eq!(left.is_none(), want, "{k:?} {res:?} {speed}: {left:?}"); if left.is_none() { assert!(v.cars[0].body.pos.z < -10.0); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::Smash { .. })), 1) } else { assert!(v.cars[0].body.pos.z > -10.0, "went through"); if speed < 5.0 { assert_eq!(left, Some(hp)) } } }
        println!("{k:?} into {res:?} ({hp}):{line}") } }
}
#[test] fn what_stood_on_it_comes_down() {
    let (mut s, mut v) = run_at(Truck, 20.0, 4.0, &[], &[]); v.cars[0].body.pos.x += 2.5; let mut put = |key| s.build.place(&Placement { key, rot: 0, valid: true }, Resource::Wood, 0, &mut s.phys).expect("placed"); let w = put(SlotKey::wall(ivec3(0, 1, -2), 0)); let f = put(SlotKey::flat(PieceKind::Floor, ivec3(0, 2, -2))); hold(&mut v, &mut s, 240, 0.0, 1.0, false); assert!(!s.build.pieces.contains_key(&w)); assert!(!s.build.pieces.contains_key(&f), "the floor hangs in the air");
}
#[test] fn fire_and_one_blast_with_credit() {
    let (mut s, mut v) = run_at(Truck, 0.0, Y, &[], &[vec3(25.0, 0.0, 0.0), vec3(3.4, 0.0, 0.0), vec3(60.0, 0.0, 0.0)]); full(&mut s); s.actors[2].health = 15.0; s.actors[2].shield = 0.0; friends(&mut v); assert!(v.board(&mut s, 0, 3, Some(1)));
    let mut ev = vec![]; for _ in 0..12 { v.outside(&mut s, 0, 0.0, 100.0, Vec3::ZERO, Some(1)); ev.extend(hold(&mut v, &mut s, 1, 0.0, 0.0, false)) } assert_eq!(v.cars[0].stage, 3); let fuse = v.cars[0].fuse.expect("burns"); ev.extend(hold(&mut v, &mut s, 400, 0.0, 0.0, false));
    let n = |f: &dyn Fn(&VehicleEvent) -> bool| vehicle(&ev, f); assert_eq!(n(&|e| matches!(e, VehicleEvent::FireWarning { .. })), 1); assert_eq!(n(&|e| matches!(e, VehicleEvent::WreckBlast { .. })), 1); assert_eq!(ev.iter().filter(|e| matches!(e, GameEvent::Explosion { .. })).count(), 1); assert_eq!([1, 2, 3, 4].map(|k| n(&|e| matches!(e, VehicleEvent::Condition { stage, .. } if *stage == k))), [1; 4]);
    assert!(!s.actors[2].alive, "beside it: {}", s.actors[2].health); assert_eq!(kills(&ev, 1), 1); assert!(s.actors[0].alive && s.actors[3].alive); assert!(lost(&s, 0) > 80.0 && lost(&s, 3) > 80.0); assert!(!v.cars[0].occupied() && v.cars[0].wreck() && !v.board(&mut s, 0, 0, None)); println!("fuse {fuse:.1} s, driver -{:.0}, passenger -{:.0}", lost(&s, 0), lost(&s, 3)); let h = lost(&s, 0); v.outside(&mut s, 0, 0.0, 5000.0, Vec3::ZERO, Some(1)); hold(&mut v, &mut s, 600, 0.0, 0.0, false); assert_eq!(h, lost(&s, 0)); assert!(v.cars[0].asleep, "the wreck comes to rest");
}
#[test] fn bullets_hurt_the_vehicle() {
    let (mut s, mut v) = run_at(Truck, 0.0, Y, &[], &[vec3(0.0, 0.0, 14.0)]); let a = &mut s.actors[1]; a.slots[0] = Some(Stack::new(ItemKind::ALL[1], Rarity::Rare, 1)); a.selected = 1; a.ammo = [200; 5]; println!("with {:?}", ItemKind::ALL[1]);
    play(&mut v, &mut s, 200, |s, v, t, i| { let a = &s.actors[1]; let (y, p) = aim_angles(&a.mv, a.ads, v.cars[0].body.at(vec3(0.0, 0.8, 2.5))); i[1].yaw = y - a.recoil.y; i[1].pitch = p - a.recoil.x; i[1].fire = t > 60; i[1].fire_pressed = t % 12 == 0 && t > 60 }); assert!(v.cars[0].health < spec(Truck).health - 30.0, "{}", v.cars[0].health); assert_eq!(v.cars[0].by.map(|b| b.0), Some(1));
}
#[test] fn fuel() {
    let (mut s, mut v) = driving(Buggy); v.cars[0].fuel = 0.5; hold(&mut v, &mut s, 600, 0.0, 0.0, false); assert_eq!(v.cars[0].fuel, 0.5, "standing costs nothing"); hold(&mut v, &mut s, 600, 0.0, 1.0, false); let used = 0.5 - v.cars[0].fuel; assert!((used - 10.0 / spec(Buggy).tank).abs() < 1e-3, "{used}");
    v.cars[0].fuel = 0.004; let ev = hold(&mut v, &mut s, 1500, 0.0, 1.0, false); assert_eq!(v.cars[0].fuel, 0.0); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::EngineStall { .. })), 1); assert!(v.cars[0].speed() < 1.0, "rolls out: {}", v.cars[0].speed());
    let mut took = 0.0; for _ in 0..100 { took += v.outside(&mut s, 0, 0.013, 0.0, Vec3::ZERO, None); } assert!((took - 1.0).abs() < 1e-4 && v.cars[0].fuel == 1.0, "{took}"); assert_eq!(vehicle(&s.events, |e| matches!(e, VehicleEvent::Refuelled { .. })), 1); hold(&mut v, &mut s, 120, 0.0, 1.0, false); assert!(v.cars[0].speed() > 5.0);
}
#[test] fn on_its_roof_and_up_again() {
    for k in VehicleKind::ALL { for roll in [1.6, 3.1] { let (mut s, mut v) = run_at(k, 0.0, Y, &[], &[]); let b = &mut v.cars[0].body; b.pos.y += 1.4; b.rot = Quat::from_rotation_z(roll); hold(&mut v, &mut s, 118, 0.0, 0.0, false); let was = v.cars[0].body.up().y; if !v.cars[0].flipped() { println!("{k:?} {roll}: rolled back by itself, up {was:.2}"); continue } assert!(v.hud(0).is_some_and(|h| h.flipped)); let ev = hold(&mut v, &mut s, 150, 0.0, 0.0, true); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::Recover { .. })), 1, "{k:?} {roll}: up {was}, then {:?}", v.cars[0].body); assert!(v.cars[0].body.up().y > 0.95, "{k:?}: {was} -> {}", v.cars[0].body.up().y) } }
    // from outside, by holding the use key
    let (mut s, mut v) = run_at(Buggy, 0.0, Y, &[], &[vec3(-2.4, 0.0, 0.0)]); v.manual[1] = true; let b = &mut v.cars[0].body; b.pos.y += 1.4; b.rot = Quat::from_rotation_z(3.1); play(&mut v, &mut s, 200, |_, _, t, i| i[0].use_pressed = t == 60); let look = -std::f32::consts::FRAC_PI_2; play(&mut v, &mut s, 200, |_, _, t, i| { i[1].yaw = look; i[1].pitch = -0.5; i[1].use_held = t > 5; i[1].use_pressed = t == 6 }); assert!(v.cars[0].body.up().y > 0.95, "{:?}", s.actors[1].offer);
}
#[test] fn still_on_slopes() {
    let r = reg(); for k in [Truck, Buggy] { for slope in [0.1, 0.3, 0.5] { for yaw in [0.0, 0.8, 1.57] { let mut s = arena_in(&r, world(&r, 4.0, |x, _| 700.0 + x * slope, true, &[]), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, yaw); let mut v = Vehicles::new(&mut s, &[at]); let p = v.cars[0].body.pos; for c in &mut v.cars { c.asleep = false; c.rest = -1e9 } hold(&mut v, &mut s, 1800, 0.0, 0.0, false); let d = v.cars[0].body.pos.distance(p); assert!(d < 0.05, "{k:?} slope {slope} yaw {yaw}: crept {d} m in 30 s") } } }
}
#[test] fn two_vehicles_meet() {
    let mut s = arena(&[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let sp = [spot(&s, Truck, 0.0, 0.0, 0.0), spot(&s, Buggy, 0.3, -12.0, 1.57)]; let mut v = Vehicles::new(&mut s, &sp); v.board(&mut s, 0, 0, Some(0)); v.cars[0].body.vel = vec3(0.0, 0.0, -18.0); let p0 = 18.0 * 2300.0; let mut most = 0.0f32; for _ in 0..120 { hold(&mut v, &mut s, 1, 0.0, 0.0, false); most = most.max(-(v.cars[0].body.vel.z * 2300.0 + v.cars[1].body.vel.z * 820.0)) } println!("momentum {p0} at first, at most {most:.0}, buggy pushed to {}, health {:.0}", v.cars[1].body.pos, v.cars[1].health); assert!(v.cars[1].body.pos.z < -14.0); assert!(most < p0 * 1.02); assert!(v.cars[1].health < spec(Buggy).health); assert_eq!(v.cars[1].by.map(|b| b.0), Some(0));
}
#[test] fn people_in_a_rammed_vehicle_pay_once() {
    let mut last = [0.0; 2]; for speed in [4.0, 12.0, 15.0, 17.0, 19.0, 20.0, 21.0] { let mut s = arena(&[vec3(30.0, 0.0, 0.0), vec3(33.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let sp = [spot(&s, Truck, 0.0, 0.0, 0.0), spot(&s, Buggy, 0.0, -9.0, 1.57)]; let mut v = Vehicles::new(&mut s, &sp); v.board(&mut s, 0, 0, Some(0)); v.board(&mut s, 1, 1, Some(0)); full(&mut s); v.cars[0].body.vel = vec3(0.0, 0.0, -speed); let ev = hold(&mut v, &mut s, 150, 0.0, 0.0, false);
        let d = [lost(&s, 0), lost(&s, 1)]; let n = [0, 1].map(|i| ev.iter().filter(|e| matches!(e, GameEvent::Damage { target, .. } if *target == i)).count()); println!("truck into buggy at {speed}: truck driver -{:.0}, buggy driver -{:.0}, {n:?} hits", d[0], d[1]); assert!(n[0] <= 1 && n[1] <= 1); assert!(d[1] >= last[1] - 1.5 && d[1] >= d[0]); assert!(speed < 12.0 || d[1] > 0.0); if d[1] > 0.0 { assert!(ev.iter().any(|e| matches!(e, GameEvent::Damage { target: 1, by: Some(0), .. })), "no credit"); assert!(!ev.iter().any(|e| matches!(e, GameEvent::Damage { target: 0, by: Some(_), .. }))) } if speed < 5.0 { assert_eq!(d, [0.0; 2]) } last = d } assert!(last[1] > 10.0);
}
#[test] fn the_squall_reaches_into_vehicles() {
    // one on foot, one driving, both far outside
    let (mut s, mut v) = run_at(Truck, 0.0, Y, &[], &[vec3(12.0, 0.0, 0.0)]); full(&mut s); s.storm.active = true; s.storm.center = vec2(600.0, 0.0); s.storm.radius = 50.0; s.storm.next_center = s.storm.center; s.storm.next_radius = 50.0; hold(&mut v, &mut s, 600, 0.0, 0.3, false); let (a, b) = (lost(&s, 0), lost(&s, 1)); println!("10 s in the squall: driver -{a:.1}, on foot -{b:.1}, lights {}", v.snapshots[0].lights); assert!(b > 0.0 && (a - b).abs() < 1e-3); assert!(v.snapshots[0].lights);
}
#[test] fn doors_swing_once() {
    let (mut s, mut v) = run_at(Truck, 0.0, Y, &[], &[]); let mut most = [0.0f32; 3]; let mut see = |v: &mut Vehicles, s: &mut Sim, n: usize, out: bool| { most = [0.0; 3]; for t in 0..n { play(v, s, 1, |_, _, _, i| i[0].use_pressed = out && t == 0); let p = v.look(0, 1.0).expect("a look").pose; for (m, x) in most.iter_mut().zip([p.doors[0], p.doors[1], p.tail]) { *m = m.max(x) } } let p = v.look(0, 1.0).expect("a look").pose; assert_eq!([p.doors[0], p.doors[1], p.tail], [0.0; 3], "left open"); most };
    let a = see(&mut v, &mut s, 50, false); assert!(a[0] > 0.9 && a[1] == 0.0 && a[2] == 0.0, "{a:?}"); let a = see(&mut v, &mut s, 50, true); assert!(a[0] > 0.9 && a[1] == 0.0, "{a:?}"); assert!(v.board(&mut s, 0, 0, Some(3))); let a = see(&mut v, &mut s, 50, false); assert!(a[2] > 0.9 && a[0] == 0.0, "{a:?}");
}
