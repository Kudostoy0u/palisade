mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use GameEvent as E;

#[test] fn slots_fill_stack_swap_and_drop() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -50.)]);
    let g = |k| Stack::new(k, Rarity::Common, stack_max(k).min(4));
    assert!(s.give(0, g(ItemKind::Bandage)).is_none() && s.give(0, g(ItemKind::Bandage)).is_none()); assert_eq!(s.actors[0].slots[0].unwrap().count, 8);
    for k in [ItemKind::AssaultRifle, ItemKind::Smg, ItemKind::Pistol, ItemKind::PumpShotgun] { assert!(s.give(0, g(k)).is_none()) }
    run(&mut s, 1, |_, _, i| i[0].select_slot = Some(3)); assert_eq!(s.actors[0].held(), Some(ItemKind::Smg));
    let out = s.give(0, g(ItemKind::Sniper)).unwrap(); assert_eq!(out.item, ItemKind::Smg); assert_eq!(s.actors[0].held(), Some(ItemKind::Sniper));
    s.swap_slots(0, 3, 1); assert_eq!((s.actors[0].selected, s.actors[0].held()), (1, Some(ItemKind::Sniper)));
    let ev = run(&mut s, 1, |_, _, i| i[0].drop_pressed = true); assert!(s.actors[0].slots[0].is_none() && s.pickups.len() == 1 && s.actors[0].selected != 1 && count(&ev, |e| matches!(e, E::Dropped { .. })) == 1);
    // scrolling skips the hole
    run(&mut s, 1, |_, _, i| i[0].select_slot = Some(0)); run(&mut s, 1, |_, _, i| i[0].slot_delta = 1); assert_eq!(s.actors[0].selected, 2); run(&mut s, 1, |_, _, i| i[0].slot_delta = -2); assert_eq!(s.actors[0].selected, 5);
}
#[test] fn bulk_is_capped_and_auto_collected() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -50.)]); s.actors[0].res[0] = 480;
    s.spawn_pickup(Stack::new(ItemKind::Wood, Rarity::Common, 50), vec3(0.6, Y + 0.5, 0.), Vec3::ZERO); s.spawn_pickup(Stack::new(ItemKind::AmmoShells, Rarity::Common, 8), vec3(-0.6, Y + 0.5, 0.), Vec3::ZERO);
    let ev = run(&mut s, 60, |_, _, _| {});
    assert_eq!((s.actors[0].res[0], s.actors[0].ammo[3]), (500, 8)); assert_eq!(s.pickups.len(), 1); assert_eq!(s.pickups[0].stack.count, 30); assert_eq!(count(&ev, |e| matches!(e, E::Pickup { .. })), 2);
}
#[test] fn pickup_by_key_is_instant_and_pops_come_to_rest() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -50.)]);
    s.spawn_pickup(Stack::new(ItemKind::AssaultRifle, Rarity::Epic, 1), vec3(0.3, Y + 1.0, -1.3), vec3(0., 3., 0.)); run(&mut s, 120, |_, _, _| {}); assert!(s.pickups[0].resting && (s.pickups[0].pos.y - Y).abs() < 0.05);
    run(&mut s, 1, |s, _, i| look_at(s, 0, s.pickups[0].pos, &mut i[0])); assert!(matches!(s.actors[0].interact, Some(Interact::Pickup(_))));
    run(&mut s, 1, |_, _, i| i[0].use_pressed = true); assert!(s.pickups.is_empty() && s.actors[0].slots[0].unwrap().rarity == Rarity::Epic);
}
#[test] fn chest_needs_a_full_hold() {
    let r = reg(); let mut w = world(&r, false); w.loot.push(LootSpot { pos: vec3(0., Y, -1.6), yaw: std::f32::consts::PI, kind: LootKind::Chest });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false;
    s.actors[0].mv = pal_move::MoveState::spawn(vec3(0., Y, 0.), 0.0, MoveMode::Ground); s.actors[1].mv.pos = vec3(200., Y, 0.);
    let look = |s: &Sim, i: &mut [InputFrame]| { let p = s.chests[0].pos + Vec3::Y * 0.4; look_at(s, 0, p, &mut i[0]) };
    run(&mut s, 20, |s, _, i| { look(s, i); i[0].use_held = true; }); assert!(!s.chests[0].opened && s.actors[0].interact_t > 0.4);
    run(&mut s, 1, |s, _, i| look(s, i)); assert_eq!(s.actors[0].interact_t, 0.0);
    let ev = run(&mut s, 38, |s, _, i| { look(s, i); i[0].use_held = true; }); assert!(s.chests[0].opened); assert_eq!(count(&ev, |e| matches!(e, E::ChestOpened { .. })), 1); assert!(s.pickups.len() + s.actors[0].ammo.iter().filter(|a| **a > 0).count() >= 3);
    run(&mut s, 120, |_, _, _| {}); assert!(s.pickups.iter().all(|p| p.resting && (p.pos.y - Y).abs() < 0.8));
}
#[test] fn supply_drop_lands_and_opens() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -50.)]); s.spawn_supply(vec2(0., -2.4));
    let ev = run(&mut s, 60 * 22, |_, _, _| {}); assert!(s.supplies[0].landed && (s.supplies[0].pos.y - Y).abs() < 0.1); assert_eq!(count(&ev, |e| matches!(e, E::SupplyLanded { .. })), 1);
    run(&mut s, 80, |s, _, i| { let p = s.supplies[0].pos + Vec3::Y * 0.7; look_at(s, 0, p, &mut i[0]); i[0].use_held = true; }); assert!(s.supplies[0].opened && s.pickups.iter().filter(|p| p.stack.rarity >= Rarity::Rare && p.stack.item.is_gun()).count() == 2);
}
#[test] fn shot_parachute_falls_fast() { let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -50.)]); s.spawn_supply(vec2(0., -30.)); s.supplies[0].hp = 0.0; run(&mut s, 60 * 5, |_, _, _| {}); assert!(s.supplies[0].landed); }
#[test] fn elimination_drops_everything() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -20.), vec3(40., 0., 0.)]); arm(&mut s, 0, ItemKind::Sniper); arm(&mut s, 1, ItemKind::Smg); s.actors[1].ammo = [7, 0, 0, 0, 0]; s.actors[1].res = [30, 0, 5]; s.actors[1].health = 50.0;
    let ev = run(&mut s, 30, |s, t, i| { aim_at(s, 0, 1, &mut i[0]); i[0].ads = true; i[0].fire = t == 10; });
    assert!(!s.actors[1].alive && s.actors[1].mv.mode == MoveMode::Dead && s.actors[1].place == 3 && s.actors[0].kills == 1); let mut k: Vec<_> = s.pickups.iter().map(|p| (p.stack.item as u8, p.stack.count)).collect(); k.sort();
    assert_eq!(k, vec![(ItemKind::Smg as u8, 1), (ItemKind::AmmoLight as u8, 7), (ItemKind::Wood as u8, 30), (ItemKind::Metal as u8, 5)]);
    assert!(ev.iter().any(|e| matches!(e, E::Eliminated { actor: 1, by: Some(0), item: Some(ItemKind::Sniper), .. })));
}
#[test] fn topping_up_never_throws_out_a_gun() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -50.)]); for k in [ItemKind::AssaultRifle, ItemKind::Smg, ItemKind::Pistol, ItemKind::Sniper] { s.give(0, Stack::new(k, Rarity::Common, 1)); } s.give(0, Stack::new(ItemKind::Bandage, Rarity::Common, 13)); run(&mut s, 1, |_, _, i| i[0].select_slot = Some(1));
    let left = s.give(0, Stack::new(ItemKind::Bandage, Rarity::Common, 5)).unwrap(); assert_eq!((left.item, left.count, s.actors[0].slots[4].unwrap().count), (ItemKind::Bandage, 3, 15)); assert_eq!(s.actors[0].held(), Some(ItemKind::AssaultRifle));
}
#[test] fn chests_and_loot_fall_when_their_support_breaks() {
    let r = reg(); let mut w = world(&r, false); w.loot.push(LootSpot { pos: vec3(0., Y + 4.0, -8.0), yaw: 0.0, kind: LootKind::Chest });
    w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(0., Y, -8.0), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Brick, hp: 60.0, yield_: 10 }), surface: Surface::Brick, solid: true });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; for (i, x) in [(0, 0.0), (1, 200.0)] { s.actors[i].mv = pal_move::MoveState::spawn(vec3(x, Y, 0.), 0.0, MoveMode::Ground); }
    s.spawn_pickup(Stack::new(ItemKind::Smg, Rarity::Rare, 1), vec3(2.0, Y + 4.5, -8.0), Vec3::ZERO); run(&mut s, 60, |_, _, _| {}); assert!(s.pickups[0].resting && s.pickups[0].pos.y > Y + 3.9); arm(&mut s, 0, ItemKind::AssaultRifle);
    let ev = run(&mut s, 120, |s, t, i| { look_at(s, 0, vec3(0., Y + 1.5, -8.0), &mut i[0]); i[0].fire = t < 40; });
    assert_eq!(count(&ev, |e| matches!(e, E::ObjectDestroyed { .. })), 1); assert!((s.chests[0].pos.y - Y).abs() < 0.05 && (s.pickups[0].pos.y - Y).abs() < 0.05 && s.pickups[0].resting); assert_eq!(s.actors[0].res[1], 0, "bullets do not harvest");
}
#[test] fn animation_inputs() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -50.)]); arm(&mut s, 0, ItemKind::PumpShotgun); run(&mut s, 30, |_, _, i| { i[0].yaw = 1.0; i[0].mv = Vec2::Y; });
    let a = s.anim_input(0); assert!(a.vel_local.z > 5.0 && a.vel_local.x.abs() < 0.1 && a.grounded && a.hold == Hold::Shotgun); let q = a.action_seq;
    run(&mut s, 1, |_, _, i| i[0].fire = true); let b = s.anim_input(0); assert!(b.action == ActionKind::Fire && b.action_seq == q + 1 && b.aim_pitch > 0.02);
    run(&mut s, 14, |_, _, _| {}); assert_eq!(s.anim_input(0).action, ActionKind::PumpCycle);
    let mut hit = 0; run(&mut s, 70, |s, t, i| { i[0].jump = t == 0; hit += (s.anim_input(0).land_impact > 3.0) as u32; }); assert_eq!(hit, 1); run(&mut s, 1, |_, _, i| i[0].build_toggle = true); assert_eq!(s.anim_input(0).hold, Hold::BuildPlan); assert_eq!(s.anim_input(99).action_seq, 0);
}
/// Progression pays by this event: it must name the right actor and container, once, right behind the ChestOpened of the same one.
#[test] fn opened_says_who_what_and_how_good() {
    let r = reg(); let mut w = world(&r, false); for (x, kind) in [(0.0, LootKind::Chest), (30.0, LootKind::AmmoBox), (60.0, LootKind::Chest)] { w.loot.push(LootSpot { pos: vec3(x, Y, -1.6), yaw: std::f32::consts::PI, kind }) }
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 4, bots: 3, ground_start: true }); s.storm.active = false; for i in 0..4 { s.actors[i].mv = pal_move::MoveState::spawn(vec3(i as f32 * 30.0, Y, 0.), 0.0, MoveMode::Ground); }
    s.spawn_supply(vec2(90.0, -2.4)); run(&mut s, 60 * 22, |_, _, _| {}); let mut got = vec![];
    for i in 0..4usize {
        s.pickups.clear(); let ev = run(&mut s, 90, |s, _, f| { let p = if i == 3 { s.supplies[0].pos + Vec3::Y * 0.7 } else { vec3(i as f32 * 30.0, Y + 0.4, -1.6) }; look_at(s, i, p, &mut f[i]); f[i].use_held = true; });
        let k = ev.iter().position(|e| matches!(e, E::Opened { .. })).unwrap_or_else(|| panic!("actor {i} opened nothing")); let (E::ChestOpened { pos: a }, E::Opened { actor, what, best, pos }) = (ev[k - 1], ev[k]) else { panic!("{:?}", &ev[k - 1..=k]) };
        assert_eq!((a, count(&ev, |e| matches!(e, E::Opened { .. })), count(&ev, |e| matches!(e, E::ChestOpened { .. }))), (pos, 1, 1)); got.push((actor, what));
        let seen = s.pickups.iter().map(|p| p.stack.rarity).max().unwrap_or(Rarity::Common); if what == Container::AmmoCase { assert_eq!(best, Rarity::Common) } else { assert_eq!(best, seen, "{what:?}") } if what == Container::SupplyCrate { assert!(best >= Rarity::Rare) }
    }
    assert_eq!(got, [(0, Container::Locker), (1, Container::AmmoCase), (2, Container::Locker), (3, Container::SupplyCrate)]);
}
