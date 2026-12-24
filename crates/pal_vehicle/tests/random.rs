//! VEH-03: thousands of random drives at top speed over hills, among trees, walls, fences, builds and water; nothing ends where it cannot be.
//! And the price of it all per tick.
mod common;
use common::*;
use pal_build::{Placement, SlotKey};
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{drive, tune::spec, *};
use std::time::Instant;

fn hills(x: f32, z: f32) -> f32 { 6.0 + 9.0 * (x * 0.031).sin() * (z * 0.027).cos() + 1.2 * (x * 0.13).sin() * (z * 0.11).sin() + if (x * 0.011).sin() * (z * 0.013).sin() > 0.75 { 14.0 } else { 0.0 } }
fn course(seed: u64) -> Sim {
    let r = reg(); let mut g = math::Rng::new(seed); let mut th: Vec<Thing> = vec![]; for i in 0..1400 { let p = g.in_disc() * 330.0; th.push((["tree", "block", "block", "fence"][i % 4], vec3(p.x, -0.3, p.y), g.range(0.0, 6.28), [280.0, 0.0, 0.0, 90.0][i % 4])) }
    let mut s = arena_in(&r, world(&r, 2.0, hills, true, &th), &[vec3(900.0, 0.0, 900.0), vec3(910.0, 0.0, 900.0)]);
    for i in 0..500 { let c = ivec3(g.below(120) as i32 - 60, 0, g.below(120) as i32 - 60); let h = s.phys.ground(c.x as f32 * 5.0 + 2.5, c.z as f32 * 5.0 + 2.5); let c = ivec3(c.x, (h / 4.0).floor() as i32, c.z); let key = match i % 4 { 0 | 1 => SlotKey::wall(c, (i / 4 % 4) as u8), 2 => SlotKey::flat(PieceKind::Ramp, c), _ => SlotKey::flat(PieceKind::Floor, c + IVec3::Y) }; s.build.place(&Placement { key, rot: (i / 4 % 4) as u8, valid: true }, [Resource::Wood, Resource::Brick, Resource::Metal][i % 3], 0, &mut s.phys); }
    s
}
/// What is wrong with where a vehicle is, given where it was one tick ago.
fn fault(s: &Sim, c: &Car, was: Vec3, near: &mut Vec<phys::Near>) -> Option<String> {
    let b = &c.body; let me = c.owner(); if !b.sane() { return Some("not a number".into()) } if b.vel.length() > drive::MAX_SPEED + 0.01 { return Some("too fast".into()) } let g = s.phys.ground(b.pos.x, b.pos.z); if b.pos.y < g { return Some(format!("{} m under the ground", g - b.pos.y)) }
    s.phys.gather(b.pos - 4.0, b.pos + 4.0, near); near.retain(|q| q.owner != me); if drive::buried(c.spec(), b, near) { return Some("inside something".into()) }
    // the middle never jumps across something that still stands
    let d = b.pos.distance(was); if d > 1e-3 { if let Some(q) = s.phys.raycast(was, (b.pos - was) / d, d, |o| o == me) { if q.owner != phys::Owner::Terrain { return Some(format!("went through {:?}", q.owner)) } } } None
}
#[test] fn the_detectors_detect() {
    let r = reg(); let mut s = arena_in(&r, world(&r, 32.0, |_, _| Y, true, &[("block", vec3(0.0, 0.0, -20.0), 0.0, 0.0)]), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, VehicleKind::Buggy, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); let mut near = vec![]; let good = v.cars[0].body; let mut say = |p: Vec3, was: Vec3, f: &dyn Fn(&mut drive::Body)| { v.cars[0].body = good; v.cars[0].body.pos += p; f(&mut v.cars[0].body); fault(&s, &v.cars[0], good.pos + was, &mut near) };
    assert_eq!(say(Vec3::ZERO, Vec3::ZERO, &|_| ()), None); assert!(say(vec3(0.0, 0.0, -20.0), vec3(0.0, 0.0, -20.0), &|_| ()).is_some_and(|f| f.contains("inside"))); assert!(say(vec3(0.0, 0.0, -25.0), vec3(0.0, 0.0, -15.0), &|_| ()).is_some_and(|f| f.contains("through"))); assert!(say(vec3(0.0, -2.0, 0.0), Vec3::ZERO, &|_| ()).is_some_and(|f| f.contains("under"))); assert!(say(Vec3::ZERO, Vec3::ZERO, &|b| b.vel.x = f32::NAN).is_some_and(|f| f.contains("number")));
}
/// (drives, ticks, faults, fastest, ticks on the side, impacts / smashed / landings / rescues)
fn drives(seed: u64, n: usize, ticks: usize) -> (usize, usize, Vec<String>, [f32; 3], [usize; 3], [usize; 4]) {
    let mut s = course(seed); let sp = [spot(&s, VehicleKind::Truck, 0.0, 0.0, 0.0), spot(&s, VehicleKind::Buggy, 10.0, 0.0, 0.0), spot(&s, VehicleKind::Skiff, 20.0, 0.0, 0.0)]; let mut v = Vehicles::new(&mut s, &sp); let mut g = math::Rng::new(seed ^ 0xD21); let mut bad = vec![]; let mut near = vec![]; let (mut done, mut total) = (0, 0); let mut most = [0.0f32; 3]; let mut count = [0usize; 3]; let mut met = [0usize; 4];
    for run in 0..n {
        let k = [0, 1, 0, 1, 2][run % 5]; for c in &mut v.cars { c.seats = [None; 4]; c.asleep = true } let kind = v.cars[k].kind; let sp = spec(kind);
        // a free place to start from
        let mut ok = false; for _ in 0..40 { let p = g.in_disc() * 300.0; let y = s.phys.ground(p.x, p.y).max(0.0); let mut b = drive::Body::new(sp, vec3(p.x, y + 0.4, p.y), Quat::from_rotation_y(g.range(0.0, 6.28))); b.vel = b.fwd() * sp.top; s.phys.gather(b.pos - 4.0, b.pos + 4.0, &mut near); let me = v.cars[k].owner(); near.retain(|q| q.owner != me); let mut t = vec![]; drive::touches(sp, &b, &s.phys.hf, &near, &mut t); if t.is_empty() { let c = &mut v.cars[k]; c.body = b; c.health = 1e9; c.fuel = 1.0; c.stage = 0; c.fuse = None; c.turning = None; c.flooded = false; c.tyres = Default::default(); c.asleep = false; ok = true; break } } if !ok { continue }
        // back into the seat without walking there
        v.riders_reset(); s.actors[0].mv.mode = MoveMode::Ground; s.actors[0].health = 100.0; s.actors[0].shield = 100.0; if !v.board(&mut s, k as u32, 0, Some(0)) { bad.push(format!("{seed}/{run} no seat")); continue }
        let (mut x, mut y, mut h) = (0.0, 1.0, false); let mut was = v.cars[k].body.pos; done += 1; let mut thrown = Thrown::default(); let mut fly = Flight::default(); let mut lie = Lying::default();
        for t in 0..ticks {
            if t % 20 == 0 { x = [-1.0, 0.0, 0.0, 1.0][g.below(4)]; y = if g.chance(0.9) { 1.0 } else { -1.0 }; h = g.chance(0.1) } s.actors[0].health = 100.0; s.actors[0].shield = 100.0; let ev = hold(&mut v, &mut s, 1, x, y, h); total += 1; met[0] += vehicle(&ev, |e| matches!(e, VehicleEvent::Impact { .. })); met[1] += vehicle(&ev, |e| matches!(e, VehicleEvent::Smash { .. })); met[2] += vehicle(&ev, |e| matches!(e, VehicleEvent::Land { .. })); let b = v.cars[k].body; { let p = v.cars[k].body.pos; lie.see(&v.cars[k], s.water_level(p.x, p.z)) } if lie.most > LONGEST { bad.push(format!("{seed}/{run} {kind:?} tick {t} at {}: lies longer than {LONGEST} s", b.pos)); break } if v.aboard(0).is_none() { bad.push(format!("{seed}/{run} {kind:?} tick {t} at {}: put out", b.pos)); break } if let Some(f) = fault(&s, &v.cars[k], was, &mut near).or_else(|| thrown.see(&v.cars[k], &s)).or_else(|| fly.see(&v.cars[k], &s)) { bad.push(format!("{seed}/{run} {kind:?} tick {t} at {}, {:.1} m/s: {f}", b.pos, b.vel.length())); break } most[k] = most[k].max(b.vel.length()); was = b.pos; if b.up().y < 0.2 { count[k] += 1 }
        }
    }
    met[3] = v.rescued as usize; (done, total, bad, most, count, met)
}
#[test] fn eight_thousand_drives() {
    let t0 = Instant::now(); let r: Vec<_> = std::thread::scope(|q| { let h: Vec<_> = (0..16u64).map(|i| q.spawn(move || drives(i + 1, 510, 240))).collect(); h.into_iter().map(|h| h.join().expect("thread")).collect() }); let n: usize = r.iter().map(|r| r.0).sum(); let t: usize = r.iter().map(|r| r.1).sum(); let bad: Vec<_> = r.iter().flat_map(|r| r.2.iter()).collect(); let most = r.iter().fold([0.0f32; 3], |a, r| [0, 1, 2].map(|i| a[i].max(r.3[i]))); let over = r.iter().fold([0usize; 3], |a, r| [0, 1, 2].map(|i| a[i] + r.4[i]));
    let met = r.iter().fold([0usize; 4], |a, r| [0, 1, 2, 3].map(|i| a[i] + r.5[i])); println!("{} impacts, {} things smashed, {} landings, {} rescues", met[0], met[1], met[2], met[3]);
    println!("{n} drives, {t} ticks, {} faults, fastest {most:.1?} m/s, ticks on side or roof {over:?}, {:.1} s", bad.len(), t0.elapsed().as_secs_f32()); for b in bad.iter().take(20) { println!("  {b}") } assert!(n >= 8000); assert!(bad.is_empty());
}
#[test] fn same_keys_same_path() {
    let go = || { let mut s = course(4); let sp = [spot(&s, VehicleKind::Truck, 0.0, 0.0, 0.0), spot(&s, VehicleKind::Buggy, 10.0, 0.0, 0.0)]; let mut v = Vehicles::new(&mut s, &sp); v.board(&mut s, 0, 0, Some(0)); v.board(&mut s, 1, 1, Some(0)); let mut g = math::Rng::new(9); let mut h = vec![]; for t in 0..3000 { play(&mut v, &mut s, 1, |_, _, _, i| for k in i { k.mv = vec2(g.range(-1.0, 1.0), 1.0) }); if t % 100 == 0 { h.push(v.hash()) } } h }; assert_eq!(go(), go());
}
