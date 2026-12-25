//! Four bells within a minute open the strong-room.
mod common;
use common::*;
use pal_living::{bells::*, movers::*};
use LivingEvent as L;
use std::{f32::consts::PI, sync::Arc};

/// A registry in which a wall stands for the strong-room's door, should the city not have it yet.
fn regs() -> MeshRegistry { let mut r = fresh(); if r.get(DOOR).is_none() { let a = r.asset(r.id("kit/suburb/door_panel")).clone(); r.add_lods(DOOR, a.lods.iter().map(|m| (m.clone(), 200.0)).collect(), a.shapes.clone()); } r }
const HINGE: Vec3 = Vec3::new(-20.0, 0.0, 0.0);
/// Four bells in a row, a fifth far off, and the door.
fn tower(spots: &[Vec3]) -> Set {
    let r = regs(); let one = |m: &str, p: Vec3, yaw: f32| WorldObject { mesh: r.id(m), harvest: None, pos: p + Vec3::Y * Y, ..obj("clutter/crate_wood", p, yaw) }; let mut o: Vec<WorldObject> = (0..4).map(|i| one("city/bell", vec3(i as f32 * 4.0, 5.0, 0.0), 0.0)).collect(); o.push(one("city/bell", vec3(60.0, 5.0, 0.0), 0.0)); o.push(one(DOOR, HINGE, PI - 0.21));
    let w = Arc::new(world(o)); let mut s = Sim::new(w, &r, &SimConfig { seed: 3, bots: spots.len() as u32 - 1, ground_start: true }); for (a, p) in s.actors.iter_mut().zip(spots) { a.mv = pal_move::MoveState::spawn(*p + Vec3::Y * Y, 0.0, MoveMode::Ground); a.mv.grounded = true; a.bot = false } s.storm.active = false; s.events.clear(); let mut l = Living::new(&s, &r); l.movers = Movers::new(&s, &r, LIST); Set { s, l, ev: vec![] }
}
/// Something strikes bell `k`, as a bullet's end does.
fn strike(t: &mut Set, k: usize) { let i = t.idle(); t.l.before(&mut t.s, &i); t.s.step(&i); let p = t.s.world.objects[t.l.bells.all[k].object as usize].pos; t.s.events.push(GameEvent::Impact { pos: p + vec3(0.9, -2.0, 0.9), nrm: Vec3::X, surface: Surface::Metal }); t.l.after(&mut t.s); t.ev.append(&mut t.s.events) }
fn door(t: &Set) -> &Mover { t.l.movers.by_object(5).expect("no door") }
#[test] fn all_four_within_a_minute_open_the_door_once() {
    let mut t = tower(&[vec3(40.0, 0.0, 40.0)]); t.wait(5); let shut = door(&t).now.rot * Vec3::X; assert!(shut.dot(Quat::from_rotation_y(PI) * Vec3::X) > 0.9999, "shut in line with its wall"); assert_eq!(t.s.chests.len(), 0); let leaf = { let r = regs(); let a = r.asset(r.id(DOOR)); -(a.min.x + a.max.x) * 0.5 }; let col = t.s.phys.raycast(HINGE + vec3(leaf, Y + 1.0, 2.0), Vec3::NEG_Z, 4.0, |_| false).expect("the shut door is solid"); assert_eq!(col.owner, Owner::Object(5));
    for k in 0..3 { strike(&mut t, k); t.wait(60) } strike(&mut t, 2); strike(&mut t, 4); t.wait(120); assert_eq!(t.l.bells.rung(), 3); assert!(!door(&t).moving && !t.l.bells.opened, "one bell twice and one from elsewhere are not four"); let counts: Vec<u8> = t.ev.iter().filter_map(|e| if let GameEvent::Living(L::BellRung { count, .. }) = e { Some(*count) } else { None }).collect(); assert_eq!(counts, [1, 2, 3, 3, 0]);
    strike(&mut t, 3); assert!(t.l.bells.opened && door(&t).moving); t.wait(600); let open = door(&t).now.rot * Vec3::X; println!("door from {shut:.2} to {open:.2}, {} lockers", t.s.chests.len()); assert!(!door(&t).moving && shut.angle_between(open) > 1.85); assert_eq!(t.s.chests.len(), 3); for k in 0..4 { strike(&mut t, k); t.wait(30) } assert_eq!(t.s.chests.len(), 3, "once"); assert_eq!(t.count(|e| matches!(e, L::MoverStart { object: 5, .. })), 1);
}
#[test] fn too_slow_does_not_count() { let mut t = tower(&[vec3(40.0, 0.0, 40.0)]); for k in 0..4 { strike(&mut t, k); t.wait(60 * 21) } assert!(!t.l.bells.opened); for k in 0..4 { strike(&mut t, k); t.wait(60 * 14) } assert!(t.l.bells.opened); }
#[test] fn it_swings_and_hangs_still_again() {
    let mut t = tower(&[vec3(40.0, 0.0, 40.0)]); strike(&mut t, 1); let mut v = vec![]; t.l.bells.drain_visible(|o, s| v.push((o, s))); assert_eq!(v, [(1, false)]); let w = t.s.world.clone(); let (mut most, mut last, mut jump) = (0.0f32, 0.0f32, 0.0f32); for _ in 0..60 * 8 { t.wait(1); t.l.bells.draw(&w, Vec3::Y * Y, 100.0, 1.0, |d| { let x = d.rot * Vec3::X; let a = x.y.atan2(x.x); most = most.max(a.abs()); jump = jump.max((a - last).abs()); last = a }) } println!("swings {:.1} degrees", most.to_degrees()); assert!((0.05..0.4).contains(&most) && jump < 0.03);
    t.wait(120); v.clear(); t.l.bells.drain_visible(|o, s| v.push((o, s))); assert_eq!(v, [(1, true)]); let mut n = 0; t.l.bells.draw(&w, Vec3::Y * Y, 100.0, 1.0, |_| n += 1); assert_eq!(n, 0);
}
#[test] fn a_real_shot_and_a_real_blow_ring_it() {
    // from below with a rifle; and with the pickaxe at a bell that hangs low
    let mut t = tower(&[vec3(0.0, 0.0, 12.0)]); let a = &mut t.s.actors[0]; a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Common, 1)); a.selected = 1; t.wait(40); let d = vec3(0.0, Y + 3.2, 0.0) - t.s.actors[0].mv.eye(); let (yaw, pitch) = ((-d.x).atan2(-d.z), d.y.atan2(vec2(d.x, d.z).length())); t.run(60, |_, k, i| { i[0].yaw = yaw; i[0].pitch = pitch; i[0].fire = k > 10; i[0].fire_pressed = k == 11 }); println!("rung by shots: {:?}", t.l.bells.all.iter().map(|b| b.since < 5.0).collect::<Vec<_>>()); assert!(t.count(|e| matches!(e, L::BellRung { actor: Some(0), .. })) >= 1);
    let mut t = tower(&[vec3(60.0, 1.6, 2.2)]); t.s.actors[0].selected = 0; let mut n = 0; for _ in 0..120 { let mut i = t.idle(); t.s.actors[0].mv.pos = vec3(60.0, Y + 1.4, 1.9); i[0].yaw = 0.0; i[0].pitch = 0.1; i[0].fire = true; i[0].fire_pressed = n == 0; n += 1; t.tick(&i) } println!("rung by blows: {}", t.count(|e| matches!(e, L::BellRung { .. }))); assert!(t.count(|e| matches!(e, L::BellRung { .. })) >= 1);
}
/// The script's way to ring them, for films.
#[test] fn a_script_can_ring_them() { let mut t = tower(&[vec3(40.0, 0.0, 40.0)]); t.l.bells.ask = 3; t.wait(30); assert_eq!(t.l.bells.rung(), 3); assert!(!t.l.bells.opened); t.l.bells.ask = 1; t.wait(2); assert!(t.l.bells.opened && door(&t).moving) }
/// Online: a copy that hears of a blow a fifth of a second late swings as the server's bell does, and has the same lockers with the same numbers behind the same door.
#[test] fn a_copy_swings_like_the_first_and_has_the_same_lockers() {
    let spot = [vec3(40.0, 0.0, 40.0)]; let (mut a, mut b) = (tower(&spot), tower(&spot)); let w = a.s.world.clone(); let look = |t: &Set| { let mut v = vec![]; t.l.bells.draw(&w, Vec3::Y * Y, 100.0, 1.0, |d| { let x = d.rot * Vec3::X; v.push((d.object, x.y.atan2(x.x))) }); v };
    let mut told = vec![BellState::default(); a.l.bells.all.len()]; let (mut off, mut most, mut sent) = (0.0f32, 0.0f32, 0);
    for k in 0..900 {
        if k % 90 == 5 && k < 360 { strike(&mut a, k / 90) } else { a.wait(1) } b.s.tick = a.s.tick; b.l.bells.swing();
        if k % 12 == 0 { for i in 0..told.len() { let s = a.l.bells.all[i].state; if s != told[i] { told[i] = s; sent += 1; b.l.bells.set_state(i, s, b.s.tick) } } if a.l.bells.opened { b.l.bells.set_opened(&mut b.s) } let s = a.l.movers.by_object(5).expect("no door").state(); let i = b.l.movers.all.iter().position(|m| m.object == 5).expect("no door"); b.l.movers.set_state(&mut b.s, i, s) } b.l.movers.go_on(&mut b.s);
        if a.l.bells.all.iter().zip(&told).all(|(x, s)| x.state == *s) { let (x, y) = (look(&a), look(&b)); assert_eq!(x.len(), y.len(), "tick {k}"); for (x, y) in x.iter().zip(&y) { assert_eq!(x.0, y.0); off = off.max((x.1 - y.1).abs()); most = most.max(x.1.abs()) } }
    }
    println!("{sent} messages, {:.2} degrees at most, {off:.6} rad apart", most.to_degrees()); assert_eq!(sent, 4); assert!(most > 0.05 && off < 1e-5); assert!(b.s.events.is_empty(), "the copy tells nothing by itself");
    let c = |t: &Set| t.s.chests.iter().map(|c| (c.id, c.pos, c.yaw, c.ammo)).collect::<Vec<_>>(); assert_eq!(c(&a).len(), 3); assert_eq!(c(&a), c(&b)); assert!(door(&a).now.pos.distance(door(&b).now.pos) < 1e-4 && door(&a).now.rot.angle_between(door(&b).now.rot) < 1e-3);
}
/// The tower and the strong-room as they stand on the island: the four bells count together, the fifth in the town does not, the door swings clear, and whoever stands before it can walk in to all three lockers.
#[test] fn the_tower_on_the_island_opens_the_strong_room() {
    let r = regs(); let mut w = pal_world::generate(1, &r); furnish(&mut w, &r, 1); let id = r.get(DOOR).expect("no door"); let Some(d) = w.objects.iter().position(|o| o.mesh == id) else { panic!("no strong-room on the island") };
    let hinge = w.objects[d].pos; let mut s = Sim::new(Arc::new(w), &r, &SimConfig { seed: 1, bots: 0, ground_start: true }); s.storm.active = false; s.actors[0].bot = false; let mut l = Living::new(&s, &r); l.run(&s, &r); let mut t = Set { s, l, ev: vec![] };
    assert_eq!((t.l.bells.all.len(), t.l.bells.all.iter().filter(|b| b.tower).count()), (6, 4), "the tower's four, the one in the town, the cast one in the bell foundry"); t.wait(30); let lone = t.l.bells.all.iter().position(|b| !b.tower).unwrap(); let four: Vec<usize> = (0..6).filter(|k| t.l.bells.all[*k].tower).collect();
    let before = t.s.chests.len(); strike(&mut t, lone); for k in &four[..3] { t.wait(30); strike(&mut t, *k) } t.wait(60); assert!(!t.l.bells.opened, "three of the tower and the one in the town are not four"); strike(&mut t, four[3]); t.wait(1); assert!(t.l.bells.opened); assert_eq!(t.s.chests.len(), before + 3);
    let shut = t.l.movers.by_object(d as u32).unwrap().now.rot; t.wait(420); let m = t.l.movers.by_object(d as u32).unwrap(); assert!(!m.moving && !m.gone); let wide = shut.angle_between(m.now.rot); println!("the door turned by {:.0} degrees", wide.to_degrees()); assert!(wide > 1.2);
    for k in before..before + 3 { let c = t.s.chests[k].pos; let mut best = f32::MAX; for i in 0..72 { let a = i as f32 * 0.0873; for far in [5.0f32, 6.5, 8.0] { let from = hinge + vec3(a.sin() * far, 1.0, a.cos() * far); let g = t.s.phys.raycast(from + Vec3::Y * 1.5, Vec3::NEG_Y, 6.0, |_| false).map_or(from.y, |h| h.pos.y); let mut p = pal_move::MoveState::spawn(vec3(from.x, g, from.z), 0.0, MoveMode::Ground); p.grounded = true; t.s.actors[0].mv = p;
        for _ in 0..240 { let to = c - t.s.actors[0].mv.pos; let mut i = t.idle(); i[0].yaw = (-to.x).atan2(-to.z); i[0].mv = vec2(0.0, 1.0); t.s.step(&i); t.s.events.clear(); let q = t.s.actors[0].mv.pos; let e = q + Vec3::Y * 1.5; let v = c + Vec3::Y * 0.5 - e; if q.distance(c) < 2.0 && t.s.phys.raycast(e, v.normalize(), v.length() - 0.7, |_| false).is_none() { best = best.min(q.distance(c)); break } }
        if best < 2.0 { break } } if best < 2.0 { break } } println!("locker {k} at {c:.1}, walked up to {best:.2} m"); assert!(best < 2.0, "nobody can walk to the locker at {c}") }
}
