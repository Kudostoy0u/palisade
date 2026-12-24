//! Lamps that go out when they are shot.
mod common;
use common::*;
use LivingEvent as L;

const POST: &str = "clutter/lamp_post"; const FLOOR: &str = "clutter/floor_lamp";
fn street(o: &[(&str, Vec3)]) -> Set { set(world(o.iter().map(|(m, p)| obj(m, *p, 0.7)).collect()), &[vec3(60.0, 0.0, 60.0)]) }
fn glass(name: &str) -> Vec3 { let a = reg().asset(reg().get(name).unwrap()); let v: Vec<Vec3> = a.lods[0].verts.iter().filter(|v| v.emis > 24).map(|v| v.p()).collect(); assert!(!v.is_empty(), "{name} shines"); let (a, b) = v.iter().fold((v[0], v[0]), |m, p| (m.0.min(*p), m.1.max(*p))); (a + b) * 0.5 }
fn shoot(t: &mut Set, from: Vec3, to: Vec3) { let n = t.s.events.len(); t.s.events.push(GameEvent::Tracer { actor: 0, item: ItemKind::Pistol, from, to }); t.l.lamps.step(&mut t.s, n); t.ev.append(&mut t.s.events) }
fn out(t: &Set) -> usize { t.count(|e| matches!(e, L::LampOut { .. })) }

#[test] fn a_shot_into_the_glass_puts_it_out_once() {
    for m in [POST, FLOOR] { let mut t = street(&[(m, Vec3::ZERO), (m, vec3(30.0, 0.0, 0.0))]); let o = t.s.world.objects[0].clone(); let c = o.pos + o.rot * glass(m); let far = vec3(12.0, 0.0, 9.0); assert_eq!(t.l.lamps.count(), 2);
        shoot(&mut t, c + far + Vec3::Y * 1.2, c - far + Vec3::Y * 1.2); assert_eq!(out(&t), 0, "{m}: over it"); let foot = o.pos + Vec3::Y * 0.3; shoot(&mut t, foot + far, foot); assert_eq!(out(&t), 0, "{m}: into the foot");
        for _ in 0..3 { shoot(&mut t, c + far, c) } assert_eq!((out(&t), t.l.lamps.count()), (1, 1), "{m}");
        let mut hidden = vec![]; t.l.drain_visible(|o, on| hidden.push((o, on))); assert_eq!(hidden, [(0, false)]); let w = t.s.world.clone(); let mut seen = vec![]; t.l.draw(&w, c, 60.0, 0.5, |d| seen.push(d)); assert_eq!(seen.len(), 1);
        let d = reg().asset(seen[0].mesh); let lit = reg().asset(o.mesh); assert!(d.name.starts_with("dark/") && d.lods.iter().all(|l| l.verts.iter().all(|v| v.emis == 0)) && d.lods.len() == lit.lods.len() && seen[0].pos == o.pos); assert!(t.l.look(&w, 0, 0.5).is_some() && t.l.look(&w, 1, 0.5).is_none()); }
}
#[test] fn a_blast_puts_out_what_it_reaches() { let mut t = street(&[(FLOOR, Vec3::ZERO), (FLOOR, vec3(3.0, 0.0, 0.0)), (FLOOR, vec3(20.0, 0.0, 0.0))]); let n = t.s.events.len(); t.s.events.push(GameEvent::Explosion { pos: vec3(1.5, Y + 1.0, 0.0), radius: 4.0 }); t.l.lamps.step(&mut t.s, n); t.ev.append(&mut t.s.events); assert_eq!((out(&t), t.l.lamps.count()), (2, 1)) }
#[test] fn which_meshes_go_dark() { let v: Vec<&str> = reg().meshes.iter().filter_map(|a| a.name.strip_prefix("dark/")).collect(); println!("{} dark versions: {v:?}", v.len()); assert!(v.contains(&POST) && v.contains(&FLOOR) && v.iter().all(|n| !n.contains("fire") && !n.contains("lighthouse"))) }
/// The same with a real rifle: the bullet ends on the lamp's collider, not in the middle of the glass.
#[test] fn a_real_shot_into_the_glass_puts_it_out() {
    for turn in 0..4 { let mut t = set(world(vec![obj(POST, Vec3::ZERO, 0.7)]), &[Quat::from_rotation_y(turn as f32 * 0.4) * vec3(0.0, 0.0, 5.0)]); let o = t.s.world.objects[0].clone(); let c = o.pos + o.rot * glass(POST); let a = &mut t.s.actors[0]; a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Epic, 1)); a.selected = 1; a.ammo = [300; 5]; if let Some(s) = &mut a.slots[0] { s.mag = 30 }
        let aim = |t: &Set, i: &mut InputFrame| { let a = &t.s.actors[0]; let mut m = a.mv.clone(); for _ in 0..12 { let v = (c - pal_move::aim(&m, a.ads, &t.s.phys, 0.1).0).normalize(); m.yaw = (-v.x).atan2(-v.z); m.pitch = v.y.asin() } i.yaw = m.yaw; i.pitch = m.pitch; i.ads = true };
        t.run(90, |t, _, i| aim(t, &mut i[0])); t.ev.clear(); t.run(20, |t, k, i| { aim(t, &mut i[0]); i[0].fire = k < 3; i[0].fire_pressed = k == 0 });
        for e in &t.ev { if let GameEvent::Tracer { from, to, .. } = e { println!("glass {c}, bullet from {from} to {to}: {:.2} m from its middle", to.distance(c)) } } assert!(t.ev.iter().any(|e| matches!(e, GameEvent::Tracer { .. })), "no shot"); assert_eq!(out(&t), 1) }
}
/// Crosshair on the edge of the glass, past the thin post behind it: the bullet heads for something far off, the lamp goes out all the same. Well beside it, on the side the bullet does not pass, it stays lit.
#[test] fn the_edge_of_the_glass_counts() {
    for (side, want) in [(0.13f32, 1), (-0.13, 1), (-0.6, 0)] { let mut t = set(world(vec![obj(POST, Vec3::ZERO, 0.7)]), &[vec3(0.0, 0.0, 5.0)]); let o = t.s.world.objects[0].clone(); let c = o.pos + o.rot * glass(POST) + Vec3::X * side; let a = &mut t.s.actors[0]; a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Epic, 1)); a.selected = 1; a.ammo = [300; 5]; if let Some(s) = &mut a.slots[0] { s.mag = 30 }
        let aim = |t: &Set, i: &mut InputFrame| { let a = &t.s.actors[0]; let mut m = a.mv.clone(); for _ in 0..12 { let v = (c - pal_move::aim(&m, a.ads, &t.s.phys, 0.1).0).normalize(); m.yaw = (-v.x).atan2(-v.z); m.pitch = v.y.asin() } i.yaw = m.yaw; i.pitch = m.pitch; i.ads = true };
        t.run(90, |t, _, i| aim(t, &mut i[0])); t.ev.clear(); t.run(20, |t, k, i| { aim(t, &mut i[0]); i[0].fire = k < 3; i[0].fire_pressed = k == 0 }); assert_eq!(out(&t), want, "{side} m beside the middle") }
}
