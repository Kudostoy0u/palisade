//! The spawn rule on the generated island: enough vehicles, every one of them drivable away, and pictures of where they stand.
mod common;
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{spawn::*, *};
use std::sync::Arc;

/// The island is one fixed map (world seed 1); where vehicles stand varies with the match.
const MATCHES: [u64; 4] = [1, 7, 11, 23];
fn island() -> (MeshRegistry, Arc<WorldData>) { let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = pal_world::generate(1, &r); (r, Arc::new(w)) }
fn start(r: &MeshRegistry, w: &Arc<WorldData>) -> Sim { let mut s = Sim::new(w.clone(), r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false; s.events.clear(); s }
fn mark(im: &mut Image, c: Vec2, r: i32, col: [u8; 4]) { for y in -r..=r { for x in -r..=r { let (px, py) = (c.x as i32 + x, c.y as i32 + y); if px >= 0 && py >= 0 && px < im.w as i32 && py < im.h as i32 && x * x + y * y <= r * r { let k = (py as u32 * im.w + px as u32) as usize; im.px[k] = col } } } }
#[test] fn places_for_a_match() {
    let (r, w) = island(); for seed in MATCHES {
        let s = start(&r, &w); let t = std::time::Instant::now(); let a = plan(seed, &s, &r); let ms = t.elapsed().as_secs_f32() * 1000.0; let b = plan(seed, &s, &r);
        let n = VehicleKind::ALL.map(|k| a.iter().filter(|x| x.kind == k).count()); println!("match {seed}: {n:?} trucks, buggies, skiffs, planes in {ms:.0} ms; doors {}, docks {}", Ground::new(&s, &r).doors.len(), Ground::new(&s, &r).docks.len());
        for x in &a { let p = w.pois.iter().min_by(|p, q| p.pos.distance(vec2(x.pos.x, x.pos.z)).total_cmp(&q.pos.distance(vec2(x.pos.x, x.pos.z)))).unwrap(); println!("  {:<10} {:7.1} {:6.1} {:7.1}  {:4.0} deg  {} ({:.0} m)", x.kind.name(), x.pos.x, x.pos.y, x.pos.z, x.yaw.to_degrees(), p.name, p.pos.distance(vec2(x.pos.x, x.pos.z))) }
        let mut m = w.map.clone(); let k = m.w as f32 / (2.0 * WORLD_HALF); for x in &a { let c = (vec2(x.pos.x, x.pos.z) + WORLD_HALF) * k; mark(&mut m, c, 9, [20, 24, 40, 255]); mark(&mut m, c, 6, [[250, 90, 40, 255], [255, 220, 40, 255], [90, 230, 255, 255], [255, 80, 220, 255]][x.kind as usize]) } let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../shots/pal_vehicle"); std::fs::create_dir_all(dir).ok(); m.save_png(format!("{dir}/spawn_map_{seed}.png")).ok();
        // close looks: ground and things from above, the vehicle as a dark outline, its nose light
        let (cw, cols) = (300u32, 6u32); let mut sheet = Image::new(cols * cw, (a.len() as u32).div_ceil(cols).max(1) * cw); for (i, x) in a.iter().enumerate() { let mut im = pal_world::debug::debug_top_down(&w, &r, vec2(x.pos.x, x.pos.z), 16.0, 3.0, cw); let sp = tune::spec(x.kind); let (f, q) = (math::yaw_dir(x.yaw), math::yaw_right(x.yaw)); let e = cw as f32 / 32.0; for j in 0..60 { for i in 0..30 { let (u, v) = (i as f32 / 29.0 * 2.0 - 1.0, j as f32 / 59.0 * 2.0 - 1.0); let d = q * (u * sp.size.x * 0.5) + f * (v * sp.size.z * 0.5); mark(&mut im, vec2(cw as f32 * 0.5 + d.x * e, cw as f32 * 0.5 + d.z * e), 0, if v > 0.6 { [255, 240, 120, 255] } else { [200, 40, 60, 255] }) } } sheet.blit(&im, i as u32 % cols * cw, i as u32 / cols * cw) } sheet.save_png(format!("{dir}/spawn_close_{seed}.png")).ok();
        assert_eq!(a.len(), b.len()); assert!(a.iter().zip(&b).all(|(a, b)| a.pos == b.pos && a.yaw == b.yaw), "not the same twice"); assert!(n[0] >= 8 && n[1] >= 6 && n[2] >= 4 && n[3] >= 2, "too few: {n:?}"); assert!(ms < 1500.0, "{ms} ms");
        // no buggy on an islet: from its place more than 6 ha of dry land can be reached on foot (from the 8 m squares around it too: on a beach the middle of its own may be wet)
        for x in a.iter().filter(|x| matches!(x.kind,VehicleKind::Truck|VehicleKind::Buggy)) { let key = |p: Vec2| ((p.x / 8.0).round() as i32, (p.y / 8.0).round() as i32); let mut seen = std::collections::HashSet::new(); let k = key(vec2(x.pos.x, x.pos.z)); let mut q: Vec<_> = (0..9).map(|i| (k.0 + i % 3 - 1, k.1 + i / 3 - 1)).collect(); while let Some(c) = q.pop() { if seen.len() > 940 { break } if s.water_level(c.0 as f32 * 8.0, c.1 as f32 * 8.0).is_some() || !seen.insert(c) { continue } for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] { q.push((c.0 + d.0, c.1 + d.1)) } } assert!(seen.len() > 930, "{:?} at {} stands on {} m2 of land", x.kind, x.pos, seen.len() * 64) }
        // everyone gets in, and away
        let mut s = start(&r, &w); let v = Vehicles::new(&mut s, &a); let mut bad = vec![];
        for (i, x) in a.iter().enumerate() { let moved = v.cars[i].body.origin().distance(x.pos); let up = v.cars[i].body.up().y; if moved > 0.8 || up < 0.93 { bad.push(format!("{i} {:?} at {} does not rest: moved {moved:.2}, up {up:.2}", x.kind, x.pos)) } }
        for (i, x) in a.iter().enumerate().filter(|x| x.1.kind != VehicleKind::Plane) { let mut far = 0.0f32; for gas in [1.0, -1.0] { let mut s = start(&r, &w); let mut v = Vehicles::new(&mut s, &[*x]); if !v.board(&mut s, 0, 0, Some(0)) { bad.push(format!("{i} {:?}: cannot get in", x.kind)); continue } common::hold(&mut v, &mut s, 150, 0.0, gas, false); far = far.max(v.cars[0].body.pos.distance(x.pos)) } if far < 8.0 { bad.push(format!("{i} {:?} at {}: gets only {far:.1} m away in 2.5 s", x.kind, x.pos)) } }
        for b in &bad { println!("  FAULT {b}") } assert!(bad.is_empty());
    }
}

#[test] fn doors_in_every_finish() {
    for n in ["kit/kilnhouse/shell_door", "kit/kilnhouse/shell_wide.b", "kit/kilnhouse/door_glazed.b", "kit/shophouse/water_door.d", "kit/brick/wall_door", "kit/brick/wall_door.b", "kit/brick/wall_door.c", "kit/brick/wall_door.d", "kit/brick/wall_door.gb", "kit/barn/wall_wide.c", "kit/shophouse/water_door"] { assert!(pal_vehicle::spawn::is_door(n), "{n}") }
    for n in ["kit/brick/wall_window2.b", "kit/brick/floor", "clutter/dock"] { assert!(!pal_vehicle::spawn::is_door(n), "{n}") }
}

/// Every skiff lies beside something one can step off, at most 3.3 m from its middle and 2 m up.
#[test] fn skiffs_lie_at_a_dock() {
    let (r, w) = island(); let s = start(&r, &w); let g = Ground::new(&s, &r); for seed in MATCHES { let mut bad = vec![];
        for q in plan(seed, &s, &r).iter().filter(|q| q.kind == VehicleKind::Skiff) { let near = g.docks.iter().map(|d| d.0).min_by(|a, b| a.distance(q.pos).total_cmp(&b.distance(q.pos))).unwrap_or(Vec3::ZERO);
            // footings are looked for with the rule's own function; whether one gets in from there is tried out
            let Some(f) = g.footing(&s, q) else { bad.push(format!("{:.1}: nowhere to stand", q.pos)); continue }; println!("match {seed}: skiff {:.1}, nearest dock mesh {:.1} m, footing {:.1} m away and {:.1} m up", q.pos, near.distance(q.pos), vec2(f.x - q.pos.x, f.z - q.pos.z).length(), f.y - q.pos.y);
            let mut t = start(&r, &w); let mut v = Vehicles::new(&mut t, &[*q]); t.actors[0].mv = pal_move::MoveState::spawn(f + Vec3::Y * 0.02, 0.0, MoveMode::Ground); t.actors[0].mv.grounded = true; common::hold(&mut v, &mut t, 40, 0.0, 0.0, false); let p = t.actors[0].mv.pos;
            if p.distance(f) > 0.4 { bad.push(format!("{:.1}: slides off its footing {f:.1} to {p:.1}", q.pos)) }
            // the player looks at the boat and presses the key
            let look = q.pos - p; let yaw = math::dir_to_yaw_pitch(vec3(look.x, 0.0, look.z).normalize_or_zero()).0; common::play(&mut v, &mut t, 30, |_, _, n, i| { i[0].yaw = yaw; i[0].pitch = -0.5; i[0].use_pressed = n == 10; i[0].use_held = n == 10 }); if v.aboard(0) != Some(0) { bad.push(format!("{:.1}: cannot step in from {f:.1}", q.pos)) } }
        assert!(bad.is_empty(), "match {seed}: {bad:?}") }
}
/// Whoever comes to the port, to the rig or to a beach finds a boat there.
#[test] fn harbours_and_beaches_have_a_skiff() {
    let (r, w) = island(); let s = start(&r, &w); let g = Ground::new(&s, &r); for (c, d) in HARBOURS { let n: Vec<_> = g.docks.iter().filter(|q| c.distance(vec2(q.0.x, q.0.z)) < d).map(|q| q.0.round()).collect(); println!("harbour {c}: {} dock pieces {n:?}", n.len()) }
    let mut bad = vec![]; for seed in MATCHES { let a: Vec<Vec2> = plan(seed, &s, &r).iter().filter(|x| x.kind == VehicleKind::Skiff).map(|x| vec2(x.pos.x, x.pos.z)).collect(); let near = |c: Vec2, d: f32| a.iter().filter(|q| q.distance(c) < d).count();
        let h = HARBOURS.map(|(c, d)| near(c, d + 5.0)); let b = SANDS.map(|c| near(c, 35.0)); println!("match {seed}: {} skiffs, harbours {h:?}, beaches {b:?}", a.len()); if h.contains(&0) { bad.push(format!("match {seed}: a harbour without a skiff {h:?}")) } if b.iter().filter(|n| **n > 0).count() < 3 { bad.push(format!("match {seed}: beaches {b:?}")) } }
    assert!(bad.is_empty(), "{bad:?}");
}
/// Every plane gets into the air from where it stands, by itself and unhurt, along the runway to one side or the other.
#[test] fn planes_take_off_from_their_places() {
    let (r, w) = island(); let mut n = 0; for seed in [1u64, 7, 11, 23, 5, 6, 8, 9] { let s = start(&r, &w); let a: Vec<Spot> = plan(seed, &s, &r).into_iter().filter(|x| x.kind == VehicleKind::Plane).collect(); println!("match {seed}: {} planes", a.len()); assert!(a.len() >= 8);
        let mut sim = start(&r,&w);
        let fleet = Vehicles::new(&mut sim,&a);
        assert_eq!(fleet.cars.iter().filter(|c| c.paint==255).count(),3);
        let fixed = a.len()-3;
        for (idx,x) in a.into_iter().enumerate() { let rotor=idx>=fixed; n += 1; let mut best = f32::MAX; let mut told = String::new(); for yaw in if idx < PLANES { vec![std::f32::consts::FRAC_PI_2, -std::f32::consts::FRAC_PI_2] } else { vec![x.yaw] } { let mut s = start(&r, &w); let mut v = Vehicles::new(&mut s, &[x]); v.cars[0].paint = fleet.cars[idx].paint; assert!(v.board(&mut s, 0, 0, Some(0)), "cannot get in at {}", x.pos); let mut inp = vec![InputFrame::default(); s.actors.len()]; let mut t = 0; let mut worn = 0.0;
                while t < 900 { inp[0] = InputFrame { mv: vec2(0.0, if rotor {0.0} else {1.0}), jump:rotor, yaw, pitch: 0.12, ..Default::default() }; v.before(&mut s, &mut inp); s.step(&inp); v.after(&mut s); s.events.clear(); t += 1; worn = tune::spec(x.kind).health - v.cars[0].health; if v.cars[0].body.pos.y - x.pos.y > 12.0 && v.cars[0].wing.is_some_and(|w| w.mode == fly::Mode::Air) { break } }
                told += &format!(" {:.0} deg: {:.1} s, {worn:.0} hurt;", yaw.to_degrees(), t as f32 / 60.0); if t < 900 && worn < 1.0 { best = best.min(t as f32) } }
            println!("  {:.0}:{told}", x.pos); assert!(best < 900.0, "{} cannot take off", x.pos) } } println!("{n} planes flew off");
}
