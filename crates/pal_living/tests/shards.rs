mod common;
use common::*;
use pal_living::shards::{bits, kind, LIST};
use LivingEvent as L;

#[test] fn everything_on_the_list_has_sound_parts_where_it_stood() {
    for (n, _) in LIST { let id = reg().get(n).unwrap_or_else(|| panic!("{n} is no mesh")); let a = reg().asset(id); let mut o = obj(n, vec3(3.0, 0.0, -2.0), 0.7); o.scale = 1.2; let b = bits(reg(), &o); assert!((6..=20).contains(&b.len()), "{n}: {} parts", b.len());
        let (mut lo, mut hi, mut tris) = (Vec3::splat(9.0), Vec3::splat(-9.0), 0); for b in &b { let m = &reg().asset(b.mesh).lods[0]; tris += m.tris(); assert!(b.half.min_element() >= 0.0 && b.half.is_finite() && (0.3..=5.0).contains(&b.mass)); let (x, y) = m.bounds(); assert!((x + y).length() < 1e-3, "{n}: the origin is the middle");
            for v in &m.verts { assert!(v.p().is_finite() && v.uv.iter().all(|u| u.is_finite())); let p = o.rot.inverse() * (b.pos + b.rot * (v.p() * o.scale) - o.pos) / o.scale; assert!(p.cmpge(a.min - 0.02).all() && p.cmple(a.max + 0.02).all(), "{n}: a part sticks out at {p}, {} .. {}", a.min, a.max); lo = lo.min(p); hi = hi.max(p) } }
        let full = (hi - lo) / (a.max - a.min); assert!(full.min_element() > 0.85, "{n}: the parts fill only {full}"); assert!(tris < 6000, "{n}: {tris}") }
}
#[test] fn others_have_none() { for n in ["kit/suburb/wall", "clutter/car_pickup"] { assert!(bits(reg(), &obj(n, Vec3::ZERO, 0.0)).is_empty() && kind(n).is_none()) } let mut o = obj("clutter/chair", Vec3::ZERO, 0.0); o.mesh = MeshId(9_999_999); assert!(bits(reg(), &o).is_empty()) }
#[test] fn a_break_is_reported_once_with_its_kind() {
    // by a grenade, through the sim
    let mut t = set(world(vec![obj("clutter/table", vec3(0.0, 0.0, -2.4), 0.0), obj("clutter/sofa", vec3(0.4, 0.0, -3.8), 0.0), obj("nature/rock_s_a", vec3(-2.0, 0.0, -4.0), 0.0)]), &[Vec3::ZERO]);
    let a = &mut t.s.actors[0]; a.slots[0] = Some(Stack::new(ItemKind::Grenade, Rarity::Common, 6)); a.selected = 1; t.wait(30); t.s.actors[0].health = 1e6; t.run(900, |_, k, i| { i[0].pitch = -0.5; i[0].fire = k % 60 < 20; i[0].fire_pressed = k % 60 == 0 });
    for (o, k) in [(0, BreakKind::Crockery), (1, BreakKind::Cushion)] { assert!(!t.s.objects[o as usize].alive, "the grenades missed {o}"); assert_eq!(t.count(|e| matches!(e, L::Broke { object, what, .. } if *object == o && *what == k)), 1) }
    // by another crate, before our turn
    let mut t = set(world(vec![obj("clutter/chair", Vec3::ZERO, 0.0)]), &[vec3(5.0, 0.0, 5.0)]); t.s.events.push(GameEvent::ObjectDestroyed { object: 0, pos: Vec3::Y * Y, half: Vec3::ONE, surface: Surface::Wood }); t.wait(3); assert_eq!(t.count(|e| matches!(e, L::Broke { what: BreakKind::Timber, .. })), 1);
}

#[test] fn every_door_falls_into_boards_from_where_it_hung() {
    let mut n = 0; let mut tris = 0; for m in &reg().meshes { if !pal_living::is_door(&m.name) { continue } n += 1; let b = bits(reg(), &obj(&m.name, Vec3::ZERO, 0.0)); assert!((5..=20).contains(&b.len()), "{}: {} parts", m.name, b.len()); tris += b.iter().map(|b| reg().asset(b.mesh).lods[0].tris()).sum::<usize>() } println!("{n} kinds of door, {tris} triangles"); assert!(n >= 6);
    // an open door breaks where it is, not in its frame
    let mut t = set(house(vec![]), &[vec3(0.0, 0.0, 6.0)]); let k = t.l.doors.all[0].object; let far = |t: &Set| { let b = t.l.bits(&t.s.world, reg(), k); let h = t.l.doors.all[0].hinge; let c = b.iter().map(|b| b.pos).sum::<Vec3>() / b.len() as f32; (c - h.middle(t.l.doors.all[0].angle)).length() }; assert!(far(&t) < 0.45, "{}", far(&t)); let a = t.l.doors.all[0].angle; t.l.doors.open(&mut t.s, 0, 1.0, None, false, 0.5); t.wait(90); assert!((t.l.doors.all[0].angle - a).abs() > 0.8); assert!(far(&t) < 0.45, "open {}", far(&t));
}
