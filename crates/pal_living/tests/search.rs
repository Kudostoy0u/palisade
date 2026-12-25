mod common;
use common::*;
use LivingEvent as L;
const FRONT: Vec3 = Vec3::new(0.0, 0.0, -1.3);
/// One thing at the origin. Actors look at it from the front.
fn thing(mesh: &str, spots: &[Vec3]) -> Set { let mut o = vec![obj(mesh, Vec3::ZERO, 0.0)]; if mesh == "living/till" { o[0].pos.y += 0.925; o.push(obj("clutter/counter", Vec3::ZERO, 0.0)) } let mut t = set(world(o), spots); for a in &mut t.s.actors { a.mv.yaw = if a.mv.pos.z < 0.0 { std::f32::consts::PI } else { 0.0 } } t }
fn hold(t: &mut Set, who: &[usize], n: usize) { for k in 0..n { let mut i = t.idle(); for &a in who { let d = t.l.stores.all[0].pos - t.s.actors[a].mv.eye(); i[a].yaw = (-d.x).atan2(-d.z); i[a].pitch = d.y.atan2(d.xz().length()); i[a].use_pressed = k == 0; i[a].use_held = true } t.tick(&i) } }
const ALL: [&str; 4] = ["clutter/fridge", "living/till", "living/tool_bag", "living/cool_box"];

#[test] fn a_short_hold_gives_one_modest_thing_once() {
    for m in ALL { let mut t = thing(m, &[FRONT]); let n = t.s.pickups.len(); hold(&mut t, &[0], 0); t.run(1, |t, _, i| { let d = t.l.stores.all[0].pos - t.s.actors[0].mv.eye(); i[0].pitch = d.y.atan2(d.xz().length()) }); assert_eq!(t.s.actors[0].offer.map(|o| o.verb), Some("Search"), "{m}"); hold(&mut t, &[0], 30); assert_eq!(t.s.pickups.len(), n, "{m} gave too early"); assert!(t.s.actors[0].interact_t > 0.4, "{m}: the ring shows progress"); hold(&mut t, &[0], 1); t.wait(2); assert_eq!(t.s.actors[0].interact_t, 0.0, "letting go starts again");
        hold(&mut t, &[0], 60); assert_eq!(t.count(|e| matches!(e, L::SearchDone { .. })), 1, "{m}"); assert_eq!(t.count(|e| matches!(e, L::SearchStart { .. })), 2); assert!(t.l.stores.all[0].done); let got = t.s.pickups.len() - n + t.ev.iter().filter(|e| matches!(e, GameEvent::Pickup { .. })).count(); assert_eq!(got, 1, "{m}");
        t.wait(5); assert!(t.s.actors[0].offer.is_none(), "nothing left to search"); hold(&mut t, &[0], 80); assert_eq!(t.count(|e| matches!(e, L::SearchDone { .. })), 1); }
}
#[test] fn two_searchers_one_find() { for m in ALL { let mut t = thing(m, &[FRONT + Vec3::X * 0.3, FRONT - Vec3::X * 0.3]); hold(&mut t, &[0, 1], 70); assert_eq!(t.count(|e| matches!(e, L::SearchDone { .. })), 1, "{m}") } }
#[test] fn smashing_one_spills_it_and_a_searched_one_is_empty() {
    for first in [false, true] { let mut t = thing("living/tool_bag", &[vec3(0.0, 0.0, 1.2)]); if first { hold(&mut t, &[0], 60) } let had = t.s.pickups.len() + t.ev.iter().filter(|e| matches!(e, GameEvent::Pickup { .. })).count(); let o = t.l.stores.all[0].object;
        t.l.before(&mut t.s, &[InputFrame::default()]); let cs = std::mem::take(&mut t.s.objects[o as usize].colliders); for c in cs { t.s.phys.remove(c) } t.s.objects[o as usize].alive = false; t.s.events.push(GameEvent::ObjectDestroyed { object: o, pos: Vec3::Y * Y, half: Vec3::ONE, surface: Surface::Fabric }); t.l.after(&mut t.s); t.ev.append(&mut t.s.events); t.wait(3);
        let has = t.s.pickups.len() + t.ev.iter().filter(|e| matches!(e, GameEvent::Pickup { .. })).count(); assert_eq!(has - had, !first as usize); assert!(t.l.stores.all[0].gone && t.s.actors[0].offer.is_none()) }
}
#[test] fn a_till_falls_with_its_counter() { let mut t = thing("living/till", &[FRONT]); let (till, on) = (t.l.stores.all[0].object, t.l.stores.all[0].on.unwrap()); t.s.objects[on as usize].alive = false; t.s.events.push(GameEvent::ObjectDestroyed { object: on, pos: Vec3::Y * Y, half: Vec3::ONE, surface: Surface::Wood }); t.wait(1); t.wait(2); assert!(!t.s.objects[till as usize].alive && t.s.objects[till as usize].colliders.is_empty()); assert_eq!(t.ev.iter().filter(|e| matches!(e, GameEvent::ObjectDestroyed { object, .. } if *object == till)).count(), 1); }
#[test] fn a_searched_one_looks_searched() { let mut t = thing("clutter/fridge", &[FRONT]); let o = t.l.stores.all[0].object; let w = t.s.world.clone(); let mut n = 0; t.l.draw(&w, Vec3::Y * Y, 50.0, 1.0, |_| n += 1); assert_eq!(n, 0); hold(&mut t, &[0], 60); let mut v = vec![]; t.l.drain_visible(|a, b| v.push((a, b))); assert_eq!(v, [(o, false)]); t.l.draw(&w, Vec3::Y * Y, 50.0, 1.0, |d| { n += 1; assert_eq!((d.object, d.mesh), (o, reg().id("living/fridge_open"))) }); assert_eq!(n, 1); }
#[test] fn finds_are_modest() { let mut r = Rng::new(3); for what in [StoreKind::Fridge, StoreKind::Till, StoreKind::ToolBag, StoreKind::CoolBox] { let mut seen = std::collections::BTreeMap::new(); for _ in 0..4000 { let s = pal_living::search::find(what, &mut r); assert!(!s.item.is_gun() && s.count >= 1 && s.count <= 20 && s.rarity <= Rarity::Uncommon, "{s:?}"); *seen.entry(format!("{:?} x{}", s.item, s.count)).or_insert(0) += 1 } println!("{what:?}: {seen:?}"); assert!(seen.len() >= 2) } }
#[test] fn a_calm_bot_searches_and_walks_on() {
    let mut n = 0; for x in 0..32 { let mut o: Vec<WorldObject> = (0..x).map(|k| obj("clutter/chair", vec3(40.0 + k as f32 * 2.0, 0.0, 40.0), 0.0)).collect(); o.push(obj("living/cool_box", Vec3::ZERO, 0.0)); let mut t = set(world(o), &[vec3(30.0, 0.0, 30.0), vec3(0.9, 0.0, 3.0 + x as f32 * 0.11)]); let calm = x % 4 != 3; for _ in 0..200 { let mut i = t.idle(); i[1].yaw = 0.0; i[1].pitch = 0.0; i[1].mv = vec2(0.0, 0.8); t.l.assist(&t.s, &mut i, |a| a == 1); t.l.assist_search(&t.s, &mut i, |a| a == 1 && calm); t.tick(&i) } let d = t.count(|e| matches!(e, L::SearchDone { actor: 1, .. })); if calm { n += d } else { assert_eq!(d, 0) } assert!(t.pos(1).z < -3.0, "stands at {}", t.pos(1)) } println!("{n} of 24 searched"); assert!((5..=19).contains(&n));
}
#[test] fn the_same_island_gets_the_same_things() {
    let make = || { let mut o = vec![]; for k in 0..12 { o.push(obj(["clutter/tractor", "clutter/picnic_table", "clutter/windpump", "clutter/tent"][k % 4], vec3(k as f32 * 14.0 - 80.0, 0.0, 0.0), k as f32)) } o.push(obj("clutter/counter", vec3(0.0, 0.0, 30.0), 0.0)); o.push(obj("clutter/shelf_store", vec3(0.0, 0.0, 34.0), 0.0)); let mut w = world(o); let a = furnish(&mut w, reg(), 1).stock; let n = w.objects.len(); let b = furnish(&mut w, reg(), 1).stock; assert_eq!((a.bags, a.boxes, a.tills, n), (b.bags, b.boxes, b.tills, w.objects.len())); (format!("{a:?}"), w.objects.iter().map(|o| o.pos).collect::<Vec<_>>()) };
    let a = make(); println!("{}", a.0); assert_eq!(a, make()); assert!(a.0.contains("tills: 1") && a.1.len() > 17, "{}", a.0);
}
/// A room full of things to search, and a crowd that searches, sprints, swings pickaxes and throws grenades.
fn crowd(seed: u64, ticks: usize, mut check: impl FnMut(&Set)) -> (Set, u64) {
    let mut o = vec![]; for k in 0..16 { let p = vec3((k % 4) as f32 * 3.0 - 4.5, 0.0, (k / 4) as f32 * 3.0 - 4.5); let m = ALL[k % 4]; if m == "living/till" { o.push(obj("clutter/counter", p, 0.0)); o.push(obj(m, p + Vec3::Y * 0.925, 0.0)) } else { o.push(obj(m, p, k as f32)) } }
    let mut r = Rng::new(seed); let spots: Vec<Vec3> = (0..10).map(|k| vec3(k as f32 * 1.2 - 5.4, 0.0, 7.0)).collect(); let mut t = set(world(o), &spots); let mut inp = t.idle(); let mut h = 0u64;
    for a in t.s.actors.iter_mut().take(2) { a.slots[0] = Some(Stack::new(ItemKind::Grenade, Rarity::Common, 6)) } let mut to = vec![0usize; spots.len()];
    for k in 0..ticks { for (n, i) in inp.iter_mut().enumerate() { if r.chance(0.01) { to[n] = r.below(t.l.stores.all.len()) } let a = &t.s.actors[n]; let d = t.l.stores.all[to[n]].pos - a.mv.eye(); i.yaw = (-d.x).atan2(-d.z); i.pitch = d.y.atan2(d.xz().length()); let near = d.xz().length() < 1.3; i.mv = vec2(0.0, if near { 0.0 } else { 1.0 }); i.sprint = r.chance(0.3); i.jump = r.chance(0.01); i.jump_pressed = i.jump;
            let was = i.use_held; i.use_held = near && n >= 4 && if was { !r.chance(0.01) } else { r.chance(0.1) }; i.use_pressed = i.use_held && !was; let f = n < 4 && r.chance(0.5); i.fire_pressed = f && !i.fire; i.fire = f }
        if k == 600 { for a in t.s.actors.iter_mut().take(2) { a.selected = 1 } } for a in &mut t.s.actors { a.health = 1e5; if a.mv.pos.xz().length() > 14.0 { a.mv.pos = vec3(0.0, Y, 7.0) } }
        t.tick(&inp); check(&t); h = h.rotate_left(5) ^ t.l.hash(); for a in &t.s.actors { h = h.wrapping_mul(31).wrapping_add(a.mv.pos.x.to_bits() as u64 ^ (a.mv.pos.z.to_bits() as u64) << 32) } }
    (t, h)
}
#[test] fn fuzz() {
    let (mut found, mut broke, mut bang, mut both) = (0, 0, 0, 0); for seed in 1..=6 { let mut was: Vec<(bool, bool)> = vec![(false, false); 16];
        let (t, _) = crowd(seed, 3600, |t| for (s, w) in t.l.stores.all.iter().zip(&mut was) { assert!((s.done || !w.0) && (s.gone || !w.1), "a state went back"); *w = (s.done, s.gone); assert_eq!(s.gone, !t.s.objects[s.object as usize].alive); assert_eq!(s.gone, t.s.objects[s.object as usize].colliders.is_empty()) });
        for s in &t.l.stores.all { let n = t.count(|e| matches!(e, L::SearchDone { object, .. } if *object == s.object)); assert_eq!(n, s.done as usize); let n = t.ev.iter().filter(|e| matches!(e, GameEvent::ObjectDestroyed { object, .. } if *object == s.object)).count(); assert_eq!(n, s.gone as usize); found += s.done as u32; broke += s.gone as u32; both += (s.done && s.gone) as u32 } bang += t.ev.iter().filter(|e| matches!(e, GameEvent::Explosion { .. })).count() }
    println!("{found} searched, {broke} broken, {both} both, {bang} explosions"); assert!(found > 20 && broke > 10 && bang > 5);
}
#[test] fn the_same_inputs_give_the_same_match() { for s in [7, 8] { assert_eq!(crowd(s, 1800, |_| {}).1, crowd(s, 1800, |_| {}).1) } assert_ne!(crowd(7, 900, |_| {}).1, crowd(8, 900, |_| {}).1); }
#[test] fn a_dead_searcher_gets_nothing() { let mut t = thing("clutter/fridge", &[FRONT, vec3(20.0, 0.0, 20.0), vec3(24.0, 0.0, 20.0)]); hold(&mut t, &[0], 40); t.s.actors[0].alive = false; hold(&mut t, &[0], 60); assert_eq!(t.count(|e| matches!(e, L::SearchDone { .. })), 0); }

#[test] fn the_bag_in_the_boat_can_be_searched() {
    let mut boat = obj("clutter/boat_small", Vec3::ZERO, 0.3); boat.solid = true; let mut bag = obj("living/tool_bag", Vec3::Y * 0.32, 0.9); bag.solid = true;
    for spot in [vec3(1.5, 0.0, 0.2), vec3(-1.5, 0.0, -0.2)] { let mut t = set(world(vec![bag, boat]), &[spot]); hold(&mut t, &[0], 80); assert_eq!(t.count(|e| matches!(e, L::SearchDone { .. })), 1, "from {spot}, reached {}", t.s.actors[0].mv.pos) }
}
