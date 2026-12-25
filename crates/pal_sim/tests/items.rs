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
/// The mark is there from the announcement on, outlasts the opening by 20 s, and goes; the others keep their order.
#[test]
fn a_crate_stays_on_the_map_for_a_while_after_it_was_opened() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -50.0)]);
    assert!(s.supply_marks().is_empty());
    let places = [vec2(0.0, -30.0), vec2(40.0, 10.0)];
    for place in places {
        s.spawn_supply(place);
    }
    run(&mut s, 1, |_, _, _| {});
    assert_eq!(s.supply_marks(), places, "marked while they still fall");
    s.supplies[0].opened = true;
    run(&mut s, (60.0 * (MARK_AFTER_OPEN - 1.0)) as usize, |_, _, _| {});
    assert_eq!(s.supply_marks(), places, "19 s after the opening nothing has changed");
    run(&mut s, 120, |_, _, _| {});
    assert_eq!(s.supply_marks(), places[1..]);
}

/// A client repeats what the server said, whatever it thinks of the crates itself.
#[test]
fn a_client_shows_the_marks_of_the_server() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -50.0)]);
    s.spawn_supply(vec2(0.0, -30.0));
    s.set_supply_marks(vec![vec2(500.0, 1.0), vec2(f32::NAN, 0.0)]);
    run(&mut s, 5, |_, _, _| {});
    assert_eq!(s.supply_marks(), [vec2(500.0, 1.0)]);
    s.set_supply_marks((0..30).map(|i| vec2(i as f32, 0.0)).collect());
    assert_eq!(s.supply_marks().len(), MOST_MARKS);
}

/// Online there are no marks, for players and for the server's bots, until the server says that it sends them.
#[test]
fn an_online_match_has_marks_only_when_its_server_sends_them() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -50.0)]);
    s.spawn_supply(vec2(0.0, -30.0));
    assert!(s.supply_on_map() && s.supply_marks().len() == 1);
    s.net.steady = true;
    assert!(!s.supply_on_map() && s.supply_marks().is_empty());
    s.net.sends_marks = true;
    assert_eq!(s.supply_marks(), [vec2(0.0, -30.0)]);
    s.net.sends_marks = false;
    s.set_supply_marks(vec![]);
    assert!(s.supply_on_map() && s.supply_marks().is_empty());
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
/// Knocked out in the air: the body comes down on the flat, on a slope, on a roof, off a roof that goes away, and in water, and then lies still.
#[test] fn a_knocked_out_body_falls_to_the_ground() {
    let r = reg(); let scene = |kind: &str| { let mut w = world(&r, false); let hf = &mut w.terrain.hf; let (n, sp, o) = (hf.n, hf.spacing, hf.origin);
        if kind == "slope" { for z in 0..n { for x in 0..n { hf.h[z * n + x] = Y + (o.x + x as f32 * sp) * 0.5 } } } if kind == "water" { for z in 0..n { for x in 0..n { if o.x + x as f32 * sp > -60.0 { hf.h[z * n + x] = Y - 6.0 } } } w.water.push(WaterBody { center: Vec2::ZERO, half: vec2(60., 500.), level: Y - 0.5 }); }
        if kind == "roof" || kind == "gone" { w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(0., Y, 0.), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Brick, hp: 100.0, yield_: 1 }), surface: Surface::Brick, solid: true }); }
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 3, ground_start: true }); s.storm.active = false; for i in 1..4 { s.actors[i].mv.pos = vec3(-300. - 20. * i as f32, s.surface_y(-300. - 20. * i as f32, 0., 400.), 0.) } s };
    for (kind, from, want) in [("flat", Y + 1.4, Y), ("slope", Y + 1.4, Y), ("roof", Y + 5.2, Y + 4.0), ("gone", Y + 5.2, Y), ("water", Y + 2.0, f32::NAN)] {
        let mut s = scene(kind); s.actors[0].mv = pal_move::MoveState::spawn(vec3(0.3, from, 0.0), 0.0, MoveMode::Ground); s.actors[0].mv.grounded = false; s.actors[0].mv.vel = vec3(5., 4., 0.); let p = s.actors[0].mv.pos; s.harm(0, None, 999.0, p, None, true); assert_eq!(s.actors[0].mv.mode, MoveMode::Dead);
        run(&mut s, 90, |_, _, _| {}); if kind == "gone" { let y = s.actors[0].mv.pos.y; assert!((y - Y - 4.0).abs() < 0.1, "on the roof first: {y}"); s.harm_solid(pal_core::phys::Owner::Object(0), 9999.0, Vec3::ZERO); } run(&mut s, 180, |_, _, _| {});
        let a = s.actors[0].mv.pos; run(&mut s, 120, |_, _, _| {}); let b = s.actors[0].mv.pos; let ground = s.phys.ground(b.x, b.z); println!("body {kind}: {a} then {b}, ground {ground:.2}"); assert!(s.actors[0].mv.mode == MoveMode::Dead && !s.actors[0].alive);
        if kind == "water" { assert!(b.y < Y - 0.4 && b.y >= ground - 0.05, "{b}") } else { assert!(a.distance(b) < 0.05, "{kind} still moves: {a} {b}"); let want = if kind == "slope" { ground } else { want }; assert!((b.y - want).abs() < 0.12, "{kind}: {b}, wanted {want}"); } }
}
/// docs/FEEL.md, "newest wins": a click breaks off a reload while rounds are left; holding the trigger or an empty magazine does not.
#[test] fn a_click_breaks_off_a_reload() {
    let go = |mag: u32, press: bool| { let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -200.)]); arm(&mut s, 0, ItemKind::AssaultRifle); s.actors[0].slots[0].as_mut().unwrap().mag = mag as _; run(&mut s, 60, |_, _, _| {}); if mag > 0 { run(&mut s, 2, |_, t, i| i[0].reload_pressed = t == 0); } else { run(&mut s, 2, |_, _, _| {}); } assert_eq!(s.actors[0].action.kind, ActionKind::Reload); run(&mut s, 20, |_, _, _| {});
        let ev = run(&mut s, 2, |_, t, i| { i[0].fire = press; i[0].fire_pressed = press && t == 0; }); (count(&ev, |e| matches!(e, E::Shot { actor: 0, .. })), s.actors[0].action.kind) };
    assert_eq!(go(9, true).0, 1); assert_eq!(go(9, false), (0, ActionKind::Reload)); assert_eq!(go(0, true), (0, ActionKind::Reload));
}
/// The rack is heard when the hand pulls, 350 ms after the shot; a change of weapon before that means no rack.
#[test] fn the_pump_sounds_when_the_hand_pulls() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -200.)]); arm(&mut s, 0, ItemKind::PumpShotgun); run(&mut s, 90, |_, _, _| {}); let (mut shot, mut rack) = (None, vec![]);
    for t in 0..70 { let ev = run(&mut s, 1, |_, _, i| { i[0].fire = t == 0; i[0].fire_pressed = t == 0; }); if count(&ev, |e| matches!(e, E::Shot { .. })) > 0 { shot = Some(t) } if count(&ev, |e| matches!(e, E::PumpAction { .. })) > 0 { rack.push(t) } }
    assert_eq!(rack.len(), 1); let ms = (rack[0] - shot.unwrap()) as f32 / 0.06; println!("rack {ms:.0} ms after the shot"); assert!((320.0..=380.0).contains(&ms), "{ms}");
    let ev = run(&mut s, 60, |_, t, i| { i[0].fire = t == 0; i[0].fire_pressed = t == 0; if t == 12 { i[0].select_slot = Some(0) } }); assert_eq!((count(&ev, |e| matches!(e, E::Shot { .. })), count(&ev, |e| matches!(e, E::PumpAction { .. }))), (1, 0));
}
/// Letting go of the key ends the opening pose at once; a finished hold throws the loot out so that it lands piece by piece.
#[test] fn lockers_let_go_and_land_one_by_one() {
    for seed in 0..12u64 { let r = reg(); let mut w = world(&r, false); w.loot.push(LootSpot { pos: vec3(0., Y, -1.6), yaw: std::f32::consts::PI, kind: LootKind::Chest });
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.actors[0].mv = pal_move::MoveState::spawn(vec3(0., Y, 0.), 0.0, MoveMode::Ground); s.actors[1].mv.pos = vec3(200., Y, 0.);
        let look = |s: &Sim, i: &mut [InputFrame]| { let p = s.chests[0].pos + Vec3::Y * 0.4; look_at(s, 0, p, &mut i[0]) };
        run(&mut s, 12, |s, _, i| { look(s, i); i[0].use_held = true; }); assert_eq!(s.actors[0].action.kind, ActionKind::Open); run(&mut s, 1, |s, _, i| look(s, i)); assert_eq!(s.actors[0].action.kind, ActionKind::None);
        let mut guard = 0; while !s.chests[0].opened && guard < 200 { run(&mut s, 1, |s, _, i| { look(s, i); i[0].use_held = true; }); guard += 1; } assert!(s.chests[0].opened); s.actors[0].mv.pos = vec3(60., Y, 0.);
        let n = s.pickups.len(); let mut down = vec![0; n]; for t in 1..60 { for (k, p) in s.pickups.iter().enumerate().take(n) { if down[k] == 0 && p.pos.y < Y + 0.14 { down[k] = t } } run(&mut s, 1, |_, _, _| {}); }
        let mut d = down.clone(); d.sort(); if seed == 0 { println!("landing times, ms: {:?}", d.iter().map(|t| (*t as f32 / 0.06) as i32).collect::<Vec<_>>()); } assert!(n >= 2 && d[0] >= 15 && d[n - 1] <= 45, "{d:?}"); for p in d.windows(2) { assert!(p[1] - p[0] >= 2, "two at once: {d:?}") } }
}
/// The hand points for as long as the edit is open and drops right after it.
#[test] fn the_edit_pose_lasts_as_long_as_the_edit() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -200.)]); s.actors[0].res = [500; 3]; run(&mut s, 30, |_, t, i| { if t == 0 { i[0].build_piece = Some(PieceKind::Wall) } i[0].fire = t == 10; i[0].fire_pressed = t == 10; }); assert_eq!(s.build.pieces.len(), 1);
    run(&mut s, 60, |_, t, i| i[0].edit_pressed = t == 0); assert!(s.actors[0].edit.is_some()); assert_eq!(s.actors[0].action.kind, ActionKind::EditPiece); let a = s.actors[0].action; assert!((a.t / a.dur) < 0.6);
    run(&mut s, 12, |_, t, i| i[0].edit_pressed = t == 0); assert!(s.actors[0].edit.is_none()); assert_ne!(s.actors[0].action.kind, ActionKind::EditPiece);
}
/// The shell breaks around the body, wherever the last shot landed.
#[test] fn a_shield_breaks_around_the_body() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -20.)]); s.actors[1].shield = 10.0; let p = s.actors[1].mv.pos + Vec3::Y * 1.7; s.events.clear(); s.harm(1, Some(0), 20.0, p, None, false); let c = s.actors[1].center();
    assert!(s.events.iter().any(|e| matches!(e, E::ShieldBreak { actor: 1, pos } if pos.distance(c) < 0.01))); assert!(s.events.iter().any(|e| matches!(e, E::Damage { target: 1, pos, .. } if pos.distance(p) < 0.01)));
}
/// Everything three players carried, dropped in a corner between two walls: it lands quickly, inside the corner, and nothing lies in anything else.
#[test] fn drops_in_a_corner_spread_out() {
    let r = reg(); let need = |a: ItemKind, b: ItemKind| { let f = |k: ItemKind| match k { ItemKind::Sniper | ItemKind::Launcher => 0.4, k if k.is_gun() => 0.36, _ => 0.29 }; f(a) + f(b) }; let (mut worst, mut slow, mut most) = (0, 0, 0);
    for seed in 0..30u64 { let mut w = world(&r, false); let o = |pos: Vec3, yaw: f32| WorldObject { mesh: r.id("block"), pos, rot: Quat::from_rotation_y(yaw), scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Brick, solid: true };
        w.objects.push(o(vec3(0., Y, -3.), 0.0)); w.objects.push(o(vec3(3., Y, 0.), std::f32::consts::FRAC_PI_2)); let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed, bots: 5, ground_start: true }); s.storm.active = false; s.pickups.clear();
        for i in 0..6 { let a = &mut s.actors[i]; a.mv = pal_move::MoveState::spawn(if i < 3 { vec3(2.0 - 0.3 * i as f32, Y, -2.0) } else { vec3(200. + i as f32 * 9., Y, 0.) }, 0.0, MoveMode::Ground); a.slots = [ItemKind::AssaultRifle, ItemKind::PumpShotgun, ItemKind::Sniper, ItemKind::Medkit, ItemKind::Bandage].map(|k| Some(Stack::new(k, Rarity::Rare, 1))); a.ammo = [50; 5]; a.res = [90; 3]; }
        for i in 0..3 { let p = s.actors[i].mv.pos; s.harm(i as u32, None, 999.0, p, None, true); } let n = s.pickups.len(); assert!(n >= 30, "{n}"); let mut t = 0; while s.pickups.iter().any(|p| !p.resting) && t < 600 { let i = idle(&s); s.step(&i); t += 1; } slow = slow.max(t); most = most.max(n);
        let v = &s.pickups; assert_eq!(v.len(), n); for a in 0..n { let q = v[a].pos; assert!(!(q.x > 2.5 && q.z.abs() < 3.0) && !(q.z < -2.5 && q.x.abs() < 3.0) && (q.y - Y).abs() < 0.05, "outside the corner: {}", v[a].pos); for b in 0..a { worst += (v[a].pos.distance(v[b].pos) < need(v[a].stack.item, v[b].stack.item)) as i32 } } }
    println!("corner drops: {most} items, {worst} pairs overlap in 30 runs, all at rest after {:.1} s at most", slow as f32 / 60.0); assert!(slow < 300, "{slow}"); assert_eq!(worst, 0);
}
/// The gun in hand falls first, from hand height and with the speed of the body; every item touches the ground twice, and it can be taken in the air.
#[test] fn an_eliminated_player_drops_with_the_speed_of_the_body() {
    let go = |vx: f32| { let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -90.), vec3(90., 0., 0.)]); s.pickups.clear(); let a = &mut s.actors[1]; a.slots = [ItemKind::Bandage, ItemKind::Smg, ItemKind::Sniper, ItemKind::Medkit, ItemKind::Pistol].map(|k| Some(Stack::new(k, Rarity::Rare, 1))); a.selected = 3; a.ammo = [30, 0, 9, 0, 0]; a.res = [80, 0, 0]; a.mv.vel = vec3(vx, 0., 0.); let p = a.mv.pos;
        s.events.clear(); s.harm(1, Some(0), 999.0, p, None, true); let gun = s.pickups[0]; assert_eq!(gun.stack.item, ItemKind::Sniper); assert!((gun.pos.y - Y - 1.15).abs() < 0.05, "{}", gun.pos.y); let n = s.pickups.len(); assert_eq!(n, 8);
        let mut land: Vec<(u32, usize, f32, Vec3)> = vec![]; for t in 1..90 { for e in run(&mut s, 1, |_, _, _| {}) { if let E::ItemLanded { id, pos, nrm, speed, surface, .. } = e { assert!(nrm.y > 0.99 && speed > 0.5 && (pos.y - Y).abs() < 0.05 && surface != Surface::Metal); land.push((id, t, speed, pos)) } } }
        assert!(s.pickups.iter().all(|p| p.resting && s.rest_normal(p).unwrap().y > 0.99)); assert_eq!(land.len(), 2 * n, "two contacts each: {land:?}"); assert_eq!(land[0].0, gun.id, "the gun first"); for q in &s.pickups { let l: Vec<_> = land.iter().filter(|l| l.0 == q.id).collect(); assert!(l.len() == 2 && l[0].2 > l[1].2 && l[1].3.distance(q.pos) < 0.3) }
        let mid = s.pickups.iter().map(|q| q.pos.x).sum::<f32>() / n as f32 - p.x; (land[0].1, land.last().unwrap().1, mid) };
    let (first, last, mid) = go(0.0); let (_, _, run_mid) = go(6.0); println!("elimination loot: gun lands after {:.0} ms, the last one lies after {:.0} ms; centre moves {mid:.2} m standing, {run_mid:.2} m at 6 m/s", first as f32 / 0.06, last as f32 / 0.06); assert!(mid.abs() < 0.5 && run_mid > 1.2 && last < 80);
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -90.)]); s.pickups.clear(); s.spawn_pickup(Stack::new(ItemKind::Smg, Rarity::Rare, 1), vec3(0., Y + 2.2, -1.5), Vec3::ZERO); let ev = run(&mut s, 6, |s, t, i| { if let Some(p) = s.pickups.first() { look_at(s, 0, p.pos, &mut i[0]); i[0].use_pressed = t == 4; } }); assert_eq!((count(&ev, |e| matches!(e, E::Pickup { .. })), count(&ev, |e| matches!(e, E::ItemLanded { .. }))), (1, 0), "taken in the air");
}
/// On a slope, on a small roof and from high up, loot lies on something, and what is dropped on a roof does not end up inside the building.
#[test] fn loot_lands_on_slopes_roofs_and_from_the_air() {
    let r = reg(); for kind in ["slope", "roof", "air"] { for seed in 0..10 { let mut w = world(&r, false); let hf = &mut w.terrain.hf; let (n, sp, o) = (hf.n, hf.spacing, hf.origin); if kind == "slope" { for z in 0..n { for x in 0..n { hf.h[z * n + x] = Y + (o.x + x as f32 * sp) * 0.5 } } }
        if kind == "roof" { w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(0., Y, 0.), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Brick, solid: true }); }
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed, bots: 3, ground_start: true }); s.storm.active = false; s.pickups.clear(); for i in 0..4 { s.actors[i].mv.pos = vec3(-200. - 20. * i as f32, s.surface_y(-200. - 20. * i as f32, 0., 400.), 0.) }
        let a = &mut s.actors[1]; a.mv = pal_move::MoveState::spawn(vec3(0.2, match kind { "roof" => Y + 4.0, "air" => Y + 40.0, _ => Y + 0.1 }, 0.), 0.0, MoveMode::Ground); a.slots = [ItemKind::Smg, ItemKind::Sniper, ItemKind::Medkit, ItemKind::Bandage, ItemKind::Pistol].map(|k| Some(Stack::new(k, Rarity::Rare, 1))); a.ammo = [50; 5]; a.res = [90; 3]; a.mv.vel = Vec3::ZERO; let p = a.mv.pos; s.harm(1, None, 999.0, p, None, true); let n = s.pickups.len(); assert_eq!(n, 13);
        let mut t = 0; while s.pickups.iter().any(|p| !p.resting) && t < 400 { run(&mut s, 1, |_, _, _| {}); t += 1; } assert!(t < 200, "{kind}: {t} ticks"); let v = &s.pickups; let mut bad = 0;
        for a in 0..n { let q = v[a].pos; let on = s.surface_y(q.x, q.z, 400.); assert!((q.y - on).abs() < 0.1, "{kind}: {q} but the surface is at {on}"); assert!(s.rest_normal(&v[a]).unwrap().y > 0.6); for b in 0..a { bad += (v[a].pos.distance(v[b].pos) < 0.58) as i32 } } assert_eq!(bad, 0, "{kind} {seed}"); } }
}
/// A picture, a curtain and boards before a window go with their wall; the things beside it, the neighbour's wall and the grass stay.
#[test] fn what_hangs_on_a_wall_goes_with_it() {
    let mid = vec3(0.0, 2.0, 0.0); let mut r = reg(); let size = |x, y, z, at: Vec3| pal_core::mesh::bbox(vec3(x, y, z), 0.0, 1).at(at); r.add("kit/suburb/wall_window", size(5.0, 4.0, 0.3, mid), vec![Shape::boxy(mid, vec3(5.0, 4.0, 0.3))]);
    r.add("kit/suburb/win_boarded_wall_window", size(1.5, 1.2, 0.1, vec3(0., 1.8, -0.25)), vec![Shape::boxy(vec3(0., 1.8, -0.25), vec3(1.5, 1.2, 0.1))]); r.add("clutter/picture", size(0.6, 0.5, 0.04, Vec3::ZERO), vec![]); r.add("nature/tuft", size(0.3, 0.3, 0.3, Vec3::Y * 0.15), vec![]);
    for q in 0..4 { let yaw = q as f32 * std::f32::consts::FRAC_PI_2; let rot = Quat::from_rotation_y(yaw); let mut w = world(&r, false); let base = vec3(20., Y, 30.); let hp = Some(Harvest { res: Resource::Wood, hp: 200.0, yield_: 26 }); w.objects.clear();
        let mut o = |mesh: &str, at: Vec3, solid: bool, harvest| w.objects.push(WorldObject { mesh: r.id(mesh), pos: base + rot * at, rot, scale: 1.0, tint: [255; 4], harvest, surface: Surface::Wood, solid });
        o("kit/suburb/wall_window", Vec3::ZERO, true, hp); o("kit/suburb/win_boarded_wall_window", Vec3::ZERO, true, None); o("clutter/picture", vec3(1.8, 1.7, 0.2), false, None); // 0..=2
        o("clutter/picture", vec3(-1.8, 1.7, -0.45), false, None); // 3, a lamp outside
        o("clutter/picture", vec3(0.0, 1.7, 1.5), false, None); o("nature/tuft", vec3(1.0, 0.0, -0.3), false, None); o("clutter/picture", vec3(1.0, 1.0, 0.2), true, hp); o("kit/suburb/wall_window", vec3(5.0, 0., 0.), true, hp); o("clutter/picture", vec3(5.0, 1.7, 0.2), false, None); // 4..=8
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); let hole = base + rot * vec3(0., 1.8, -3.0); let dir = rot * Vec3::Z; assert!(s.phys.raycast(hole, dir, 6.0, |_| false).is_some());
        s.harm_solid(pal_core::phys::Owner::Object(0), 50.0, base); assert!(s.objects.iter().all(|o| o.alive)); s.events.clear(); s.harm_solid(pal_core::phys::Owner::Object(0), 500.0, base);
        let gone: Vec<usize> = (0..9).filter(|i| !s.objects[*i].alive).collect(); assert_eq!(gone, [0, 1, 2, 3], "turned {q}"); let ev: Vec<u32> = s.events.iter().filter_map(|e| if let E::ObjectDestroyed { object, .. } = e { Some(*object) } else { None }).collect(); assert_eq!(ev, [0, 1, 2, 3]); assert!(s.phys.raycast(hole, dir, 6.0, |_| false).is_none(), "boards still stop bullets"); }
}
/// Awnings, hoods and signs are solid and set at the origin of their panel: they go with it, on the right floor, and nothing solid stays in the air for bullets. A balcony stays.
#[test] fn awnings_and_hoods_go_with_their_wall() {
    let mid = vec3(0.0, 2.0, 0.0); let mut r = reg(); let mut add = |n: &str, at: Vec3, size: Vec3| r.add(n, pal_core::mesh::bbox(size, 0.0, 1).at(at), vec![Shape::boxy(at, size)]);
    add("kit/brick/wall", mid, vec3(5.0, 4.0, 0.3)); add("kit/brick/awning", vec3(0., 2.9, -0.9), vec3(4.6, 0.3, 1.6)); add("kit/cabin/awning_x", vec3(0., 2.7, -0.6), vec3(1.8, 0.2, 1.0)); add("kit/brick/hood", vec3(0., 2.8, -0.5), vec3(1.6, 0.2, 0.9)); add("kit/brick/sign_blank", Vec3::ZERO, vec3(3.0, 0.7, 0.12)); add("kit/brick/balcony", vec3(0., 0.1, -0.8), vec3(3.0, 0.2, 1.4));
    for q in 0..4 { for upper in [false, true] { let rot = Quat::from_rotation_y(q as f32 * std::f32::consts::FRAC_PI_2); let base = vec3(20., Y, 30.); let mut w = world(&r, false); let hp = Some(Harvest { res: Resource::Brick, hp: 200.0, yield_: 26 });
        for (m, at, hp) in [("wall", Vec3::ZERO, hp), ("wall", Vec3::Y * 4.0, hp), ("awning", Vec3::ZERO, None), ("sign_blank", vec3(0.4, 3.45, -0.2), None), ("hood", Vec3::Y * 4.0, None), ("balcony", Vec3::Y * 4.0, None)] { w.objects.push(WorldObject { mesh: r.id(&format!("kit/brick/{m}")), pos: base + rot * at, rot, scale: 1.0, tint: [255; 4], harvest: hp, surface: Surface::Brick, solid: true }) }
        w.objects.push(WorldObject { mesh: r.id("kit/cabin/awning_x"), pos: base, rot, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: true });
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.harm_solid(pal_core::phys::Owner::Object(upper as u32), 9999.0, base); let gone: Vec<usize> = (0..7).filter(|i| !s.objects[*i].alive).collect();
        assert_eq!(gone, if upper { vec![1, 4] } else { vec![0, 2, 3, 6] }, "turned {q}, upper floor {upper}"); if !upper { let o = base + rot * vec3(0.0, 2.9, -6.0); assert!(s.phys.raycast(o, rot * Vec3::Z, 9.0, |_| false).is_none(), "the awning still stops bullets") } } }
}
/// On the generated island: how much hangs on walls, and that nothing of it is left once every wall is down.
#[test] fn no_hangings_left_on_the_island() {
    let mut r = MeshRegistry::new(); pal_world::proxy::fill(&mut r); let w = std::sync::Arc::new(pal_world::generate(7, &r)); let t = std::time::Instant::now(); let mut s = Sim::new(w.clone(), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); let ms = t.elapsed().as_millis();
    let part = |i: usize| r.asset(w.objects[i].mesh).name.strip_prefix("kit/").and_then(|n| n.split('/').nth(1)).unwrap_or("").split('.').next().unwrap_or("").to_string(); let wall = |i: usize| { let p = part(i); (p.starts_with("wall") || p.starts_with("inner_")) && w.objects[i].harvest.is_some() };
    let walls: Vec<usize> = (0..w.objects.len()).filter(|i| wall(*i)).collect(); let dress: Vec<usize> = (0..w.objects.len()).filter(|i| part(*i).starts_with("win_")).collect(); let (mut fell, mut most, mut worst) = (0, 0, 0.0f32);
    for &i in &walls { s.events.clear(); let t = std::time::Instant::now(); s.harm_solid(pal_core::phys::Owner::Object(i as u32), 9999.0, w.objects[i].pos); worst = worst.max(t.elapsed().as_secs_f32() * 1000.0); let n = count(&s.events, |e| matches!(e, E::ObjectDestroyed { .. })).saturating_sub(1); fell += n; most = most.max(n); }
    println!("attached: {} walls of {} objects, {} window dressings, {fell} things fell with walls, {most} at most with one, {worst:.2} ms at most, match start {ms} ms", walls.len(), w.objects.len(), dress.len()); assert!(walls.len() > 100); assert_eq!(dress.iter().filter(|i| s.objects[**i].alive).count(), 0, "window dressing left hanging in the air");
}
/// Knocked out while running, the body stops within a step; in the air it flies on along its path; a wall stops it.
#[test] fn an_eliminated_body_keeps_its_speed() {
    let go = |up: f32, vel: Vec3, wall: bool| { let r = reg(); let mut w = world(&r, false); if wall { w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(2.0, Y, 0.), rot: Quat::from_rotation_y(std::f32::consts::FRAC_PI_2), scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Brick, solid: true }); }
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 3, ground_start: true }); s.storm.active = false; for i in 1..4 { s.actors[i].mv.pos = vec3(-300. - 20. * i as f32, Y, 0.) } let a = &mut s.actors[0]; a.mv = pal_move::MoveState::spawn(vec3(0., Y + up, 0.), 0.0, MoveMode::Ground); a.mv.grounded = up == 0.0; a.mv.vel = vel; let p = a.mv.pos; s.harm(0, None, 999.0, p, None, true);
        let (mut lies, mut jump, mut last) = (0, 0.0f32, p); for t in 1..240 { run(&mut s, 1, |_, _, _| {}); let q = s.actors[0].mv.pos; if q.distance(last) > 1e-3 { lies = t } jump = jump.max(q.distance(last)); last = q; assert_eq!(s.actors[0].mv.grounded, (q.y - Y).abs() < 0.03, "tick {t}: {q}"); } (last.x, lies as f32 / 60.0, jump) };
    let (run_x, run_t, _) = go(0.0, vec3(6., 0., 0.), false); let (air_x, air_t, step) = go(1.2, vec3(6., 3., 0.), false); let (wall_x, ..) = go(1.2, vec3(6., 3., 0.), true);
    println!("elimination loot: body at 6 m/s: on the ground {run_x:.2} m in {run_t:.2} s, from a jump {air_x:.2} m in {air_t:.2} s, against a wall {wall_x:.2} m"); assert!(run_x > 0.05 && run_x < 1.0 && run_t < 1.0); assert!(air_x > 1.5 && air_t < 1.5 && step < 0.4); assert!(wall_x < 1.5);
}
#[test] fn fish_heal_and_three_are_eaten_at_full_health() {
    use ItemKind::*; for (k, secs, hp, sh, stack) in [(FishSprat, 1.0, 10.0, 0.0, 6), (FishDab, 1.5, 20.0, 0.0, 4), (FishBream, 2.0, 40.0, 0.0, 3), (FishBrass, 1.5, 0.0, 25.0, 3), (FishWireling, 1.0, 5.0, 0.0, 3), (FishChar, 1.5, 15.0, 0.0, 3), (FishPerch, 1.5, 0.0, 15.0, 3)] {
        let eat = |health: f32, shield: f32| { let mut s = arena(&[Vec3::ZERO, vec3(90., 0., 0.)]); let a = &mut s.actors[0]; a.slots[0] = Some(Stack::new(k, Rarity::Common, 2)); a.selected = 1; a.health = health; a.shield = shield; let mut at = 0; let mut done = 0; let mut no = 0;
            for t in 0..180 { let ev = run(&mut s, 1, |_, _, i| i[0].fire = t == 0); if count(&ev, |e| matches!(e, E::ConsumeEnd { actor: 0, item, .. } if *item == k)) > 0 { done += 1; at = t } no += count(&ev, |e| matches!(e, E::BuildDenied { .. })) } let a = &s.actors[0]; (done, at as f32 / 60.0, a.health, a.shield, a.slots[0].unwrap().count, no) };
        let r = eat(30.0, 0.0); assert_eq!((r.0, r.2, r.3, r.4, r.5), (1, 30.0 + hp, sh, 1, 0), "{k:?}"); assert!((r.1 - secs).abs() < 0.05, "{k:?} took {}", r.1); assert_eq!((stack_max(k), hold_of(k)), (stack, Hold::Consumable));
        let r = eat(100.0, 100.0); let always = matches!(k, FishWireling | FishChar | FishPerch); assert_eq!((r.0, r.2, r.3, r.4, r.5), (always as i32, 100.0, 100.0, 2 - always as u32, !always as usize), "{k:?} when full"); }
}
#[test] fn the_rod_does_nothing_by_itself() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -1.5)]); s.actors[0].slots[0] = Some(Stack::new(ItemKind::TideRod, Rarity::Common, 1)); s.actors[0].selected = 1; s.actors[0].ammo = [100; 5];
    let ev = run(&mut s, 200, |_, t, i| { i[0].fire = t % 50 < 40; i[0].ads = true; i[0].reload_pressed = t % 30 == 0; }); let a = &s.actors[0];
    assert!(ev.iter().all(|e| !matches!(e, E::Shot { .. } | E::Swing { .. } | E::DryFire { .. } | E::BuildDenied { .. } | E::ReloadStart { .. } | E::GrenadeThrown { .. } | E::Damage { .. } | E::ConsumeStart { .. })), "{ev:?}"); assert_eq!((a.action.kind, a.ads, a.slots[0].unwrap().count, hold_of(ItemKind::TideRod)), (ActionKind::None, 0.0, 1, Hold::Pickaxe)); assert_eq!(s.actors[1].health, 100.0);
}
#[test] fn no_loot_table_hands_out_fishing_things() {
    let r = reg(); let mut w = world(&r, false); for k in 0..900 { w.loot.push(LootSpot { pos: vec3((k % 30) as f32 * 6.0, Y, (k / 30) as f32 * 6.0), yaw: 0.0, kind: [LootKind::Floor, LootKind::Chest, LootKind::AmmoBox][k % 3] }) }
    let w = std::sync::Arc::new(w); let mut n = 0; for seed in 0..20 { let mut s = Sim::new(w.clone(), &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; for x in 0..6 { s.spawn_supply(vec2(x as f32 * 6.0, -20.0)); }
        run(&mut s, 5, |_, _, _| {}); n += s.pickups.len(); assert!(s.pickups.iter().all(|p| p.stack.item != ItemKind::TideRod && !p.stack.item.is_fish())); } assert!(n > 5000, "{n}");
}
#[test] fn lockers_hold_a_rod_only_when_fishing_runs() {
    let r = reg(); let mut w = world(&r, false); for k in 0..1000 { w.loot.push(LootSpot { pos: vec3((k % 40) as f32 * 8.0, Y, (k / 40) as f32 * 8.0 - 1.6), yaw: std::f32::consts::PI, kind: LootKind::Chest }) } let w = std::sync::Arc::new(w);
    let mut total = 0; for (fishing, seed) in std::iter::once((false, 6)).chain((1..=10).map(|k| (true, k))) { let mut s = Sim::new(w.clone(), &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.fishing = fishing; s.actors[1].mv.pos = vec3(-300., Y, 0.); let (mut rods, mut guns) = (0, 0);
        for k in 0..1000 { let c = s.chests[k].pos; s.actors[0].mv = pal_move::MoveState::spawn(vec3(c.x, Y, c.z + 1.6), 0.0, MoveMode::Ground); s.pickups.clear(); s.actors[0].slots = [None; 5];
            run(&mut s, 42, |s, _, i| { look_at(s, 0, c + Vec3::Y * 0.4, &mut i[0]); i[0].use_held = !s.chests[k].opened; }); assert!(s.chests[k].opened, "locker {k}");
            let all: Vec<ItemKind> = s.pickups.iter().map(|p| p.stack.item).chain(s.actors[0].slots.iter().flatten().map(|x| x.item)).collect(); rods += all.contains(&ItemKind::TideRod) as u32; guns += all.iter().any(|k| k.is_gun()) as u32; }
        println!("fishing {fishing} seed {seed}: {rods} rods, {guns} guns in 1000 lockers"); total += rods; assert_eq!(guns, 1000, "a rod never replaces the weapon"); assert!(fishing || rods == 0, "{rods}"); }
    println!("fishing total {total} in 10000"); assert!((320..=480).contains(&total), "4 % of 10000 lockers, got {total}");
}
/// Full pockets, two guns on the ground: holding the key swaps once, and hammering it does not juggle them faster than hands can.
#[test] fn swapping_guns_has_a_short_pause() {
    for (name, press, most) in [("held", false, 1), ("hammered", true, 9)] { let mut s = arena(&[Vec3::ZERO]); { let a = &mut s.actors[0]; for k in 0..5 { a.slots[k] = Some(Stack::new(ItemKind::Pistol, Rarity::Common, 1)) } a.selected = 1; }
        s.spawn_pickup(Stack::new(ItemKind::AssaultRifle, Rarity::Common, 1), vec3(0.0, Y + 0.1, -1.0), Vec3::ZERO); run(&mut s, 60, |_, _, _| {});
        let ev = run(&mut s, 120, |s, t, i| { if let Some(p) = s.pickups.first() { look_at(s, 0, p.pos, &mut i[0]) } i[0].use_held = !press || t % 2 == 0; }); let n = count(&ev, |e| matches!(e, E::Pickup { .. }));
        println!("swap: key {name} for 2 s: {n} guns taken"); assert!(n >= 1 && n <= most, "{name}: {n}"); }
}
