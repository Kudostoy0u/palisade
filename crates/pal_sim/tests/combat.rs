mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use GameEvent as E;

fn duel(k: ItemKind, dist: f32) -> Sim { let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -dist)]); arm(&mut s, 0, k); s }

#[test] fn click_fires_the_same_tick_and_hits_the_chest() {
    let mut s = duel(ItemKind::AssaultRifle, 25.0);
    let ev = run(&mut s, 1, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].fire = true; i[0].fire_pressed = true; });
    assert_eq!(count(&ev, |e| matches!(e, E::Shot { .. })), 1);
    assert!((dealt(&ev, 1) - 30.0).abs() < 1e-3, "{ev:?}");
    assert_eq!((s.actors[0].shots, s.actors[0].hits, s.actors[0].slots[0].unwrap().mag), (1, 1, 39)); // limit: 39 left, was 29: magazine 40, QA yes
    assert!(s.actors[1].health < 70.1 && s.actors[1].last_hit_by == Some(0));
}
#[test] fn headshots_multiply_and_shield_absorbs_first() {
    let mut s = duel(ItemKind::AssaultRifle, 20.0); s.actors[1].shield = 20.0;
    let ev = run(&mut s, 1, |s, _, i| { look_at(s, 0, hit_shapes(&s.actors[1]).head, &mut i[0]); i[0].fire = true; });
    assert!((dealt(&ev, 1) - 48.0).abs() < 1e-3);
    assert_eq!(count(&ev, |e| matches!(e, E::ShieldBreak { actor: 1, .. })), 1);
    assert!(ev.iter().any(|e| matches!(e, E::Damage { shield: true, head: true, amount, .. } if (*amount - 20.0).abs() < 1e-3)));
    assert!((s.actors[1].health - 72.0).abs() < 1e-3 && s.actors[1].shield == 0.0);
}
#[test] fn crouching_moves_the_head() {
    let mut s = duel(ItemKind::AssaultRifle, 15.0); let up = hit_shapes(&s.actors[1]).head;
    run(&mut s, 20, |_, t, i| i[1].crouch_pressed = t == 0);
    // limit: 0.3 m, was 0.4: the drawn head drops 1.68 to 1.33 m = 0.35 m (measured, ANI-101), and the head that can be hit is where it is drawn, QA yes
    assert!(s.actors[1].mv.crouch && hit_shapes(&s.actors[1]).head.y < up.y - 0.3);
    let ev = run(&mut s, 1, |s, _, i| { look_at(s, 0, up + Vec3::Y * 0.02, &mut i[0]); i[0].fire = true; }); assert_eq!(dealt(&ev, 1), 0.0);
}
#[test] fn fire_rate_and_magazine_are_exact() {
    // limit: magazines 40, were 30, QA yes
    for (k, rate, mag) in [(ItemKind::AssaultRifle, 5.5, 40), (ItemKind::Smg, 11.0, 40)] {
        let mut s = duel(k, 300.0);
        let ev = run(&mut s, 121, |_, _, i| i[0].fire = true);
        let n = count(&ev, |e| matches!(e, E::Shot { .. })) as f32; assert!((n - (rate * 2.0 + 1.0)).abs() <= 1.0, "{k:?} {n}");
        // runs dry, reloads by itself, continues
        let ev = run(&mut s, 60 * 9, |_, _, i| i[0].fire = true);
        assert!(count(&ev, |e| matches!(e, E::ReloadStart { .. })) >= 1 && count(&ev, |e| matches!(e, E::ReloadEnd { .. })) >= 1);
        let total = 200 + mag; let a = &s.actors[0]; assert_eq!(a.ammo[gun(k, Rarity::Common).unwrap().ammo] + a.slots[0].unwrap().mag + a.shots, total);
    }
}
#[test] fn semi_auto_needs_presses_and_buffers_them() {
    let mut s = duel(ItemKind::Pistol, 300.0);
    let ev = run(&mut s, 60, |_, _, i| i[0].fire = true); assert_eq!(count(&ev, |e| matches!(e, E::Shot { .. })), 1);
    let mut s = duel(ItemKind::Pistol, 300.0); // second click lands 4 ticks before the gun is ready
    let ev = run(&mut s, 30, |_, t, i| i[0].fire = t == 0 || t == 6); assert_eq!(count(&ev, |e| matches!(e, E::Shot { .. })), 2);
}
#[test] fn bloom_recoil_and_first_shot() {
    let mut s = duel(ItemKind::AssaultRifle, 300.0); run(&mut s, 2, |_, _, _| {}); assert_eq!(s.actors[0].spread, 0.0);
    run(&mut s, 90, |_, _, i| i[0].fire = true); let a = &s.actors[0];
    assert!(a.bloom > 0.012 && a.spread > 0.02 && a.recoil.x > 0.004, "{} {} {}", a.bloom, a.spread, a.recoil);
    run(&mut s, 60, |_, _, _| {}); let a = &s.actors[0]; assert!(a.bloom == 0.0 && a.recoil.length() < 1e-3 && a.spread == 0.0);
}
#[test] fn pump_is_one_big_number_then_cycles() {
    let mut s = duel(ItemKind::PumpShotgun, 4.0); s.actors[1].shield = 100.0;
    let ev = run(&mut s, 80, |s, t, i| { aim_at(s, 0, 1, &mut i[0]); i[0].fire = t == 0; });
    assert_eq!(count(&ev, |e| matches!(e, E::Tracer { .. })), 10);
    assert_eq!(count(&ev, |e| matches!(e, E::Damage { .. })), 1);
    assert!(dealt(&ev, 1) > 80.0, "{}", dealt(&ev, 1)); assert_eq!(count(&ev, |e| matches!(e, E::PumpAction { .. })), 1);
    let mut far = duel(ItemKind::PumpShotgun, 25.0); let ev = run(&mut far, 1, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].fire = true; }); assert!(dealt(&ev, 1) < 20.0);
}
#[test] fn shell_reload_is_interrupted_by_fire() {
    let mut s = duel(ItemKind::PumpShotgun, 200.0); s.actors[0].slots[0].as_mut().unwrap().mag = 1;
    let ev = run(&mut s, 90, |_, t, i| i[0].reload_pressed = t == 0); assert_eq!(count(&ev, |e| matches!(e, E::ReloadShell { .. })), 2); assert!(s.actors[0].reloading());
    let ev = run(&mut s, 1, |_, _, i| i[0].fire = true); assert_eq!(count(&ev, |e| matches!(e, E::Shot { .. })), 1); assert_eq!(s.actors[0].slots[0].unwrap().mag, 2);
}
#[test] fn dry_fire_and_equip_delay() {
    let mut s = duel(ItemKind::Pistol, 100.0); s.actors[0].ammo = [0; 5]; s.actors[0].slots[0].as_mut().unwrap().mag = 0;
    let ev = run(&mut s, 5, |_, t, i| i[0].fire = t == 0); assert_eq!(count(&ev, |e| matches!(e, E::DryFire { .. })), 1);
    let mut s = duel(ItemKind::AssaultRifle, 100.0); s.actors[0].slots[1] = Some(Stack::new(ItemKind::PumpShotgun, Rarity::Rare, 1));
    // select and click on the same tick: the shot goes off as soon as the gun is up
    let mut at = None; for t in 0..60 { let ev = run(&mut s, 1, |_, _, i| if t == 0 { i[0].select_slot = Some(2); i[0].fire = true; }); if count(&ev, |e| matches!(e, E::Shot { item: ItemKind::PumpShotgun, .. })) > 0 { at = Some(t); break } }
    let eq = (gun(ItemKind::PumpShotgun, Rarity::Rare).unwrap().equip * 60.0) as i32; assert!((at.unwrap() - eq).abs() <= 2, "{at:?} vs {eq}");
}
#[test] fn sniper_travels_and_drops() {
    let mut s = duel(ItemKind::Sniper, 120.0); let mut hit = None;
    for t in 0..60 { let ev = run(&mut s, 1, |s, _, i| { let c = s.actors[1].center(); look_at(s, 0, c + Vec3::Y * drop(ItemKind::Sniper, 120.0), &mut i[0]); i[0].ads = true; i[0].fire = t == 12; }); if dealt(&ev, 1) > 0.0 { hit = Some(t); break } }
    // limit: 16 to 19 ticks for 120 m, was 24 to 33: 400 m/s instead of 260 (120 m / 400 m/s x 60 = 18 ticks), QA yes
    let t = hit.expect("missed") - 12; assert!((16..20).contains(&t), "flight ticks {t}"); assert!(!s.actors[1].alive && s.winner == Some(0) && s.phase == Phase::Over && s.actors[0].hits == 1);
}
#[test] fn rocket_splash_self_damage_and_cover() {
    let r = reg(); let mut w = world(&r, false);
    w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(0., Y, -20.0), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Rock, solid: true });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 2, ground_start: true }); s.storm.active = false;
    for (i, z) in [(0, 0.0), (1, -18.0), (2, -22.0)] { s.actors[i].mv = pal_move::MoveState::spawn(vec3(0., Y, z), 0.0, MoveMode::Ground); } arm(&mut s, 0, ItemKind::Launcher);
    let ev = run(&mut s, 60, |s, t, i| { look_at(s, 0, vec3(1.5, Y + 1.0, -19.5), &mut i[0]); i[0].fire = t == 0; });
    assert_eq!(count(&ev, |e| matches!(e, E::Explosion { .. })), 1); assert!(dealt(&ev, 1) > 50.0); assert_eq!(dealt(&ev, 2), 0.0, "block is cover");
    let mut s = duel(ItemKind::Launcher, 60.0); let ev = run(&mut s, 20, |_, t, i| { i[0].pitch = -1.2; i[0].fire = t == 0; }); assert!(dealt(&ev, 0) > 15.0 && s.actors[0].alive && s.actors[0].damage_dealt == 0.0);
}
#[test] fn grenade_bounces_then_explodes() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -60.)]); arm(&mut s, 0, ItemKind::Grenade);
    let ev = run(&mut s, 200, |_, t, i| { i[0].pitch = 0.1; i[0].fire = t == 0; });
    assert!(count(&ev, |e| matches!(e, E::GrenadeBounce { .. })) >= 1); let p = ev.iter().find_map(|e| if let E::Explosion { pos, .. } = e { Some(*pos) } else { None }).unwrap();
    assert!(p.z < -10.0 && (p.y - Y).abs() < 1.0, "{p}"); assert_eq!(s.actors[0].slots[0].unwrap().count, 2); assert!(s.projectiles.is_empty());
}
#[test] fn harvest_crits_yield_and_destruction() {
    let r = reg(); let mut w = world(&r, false);
    w.objects.push(WorldObject { mesh: r.id("tree"), pos: vec3(0., Y, -1.6), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp: 300.0, yield_: 37 }), surface: Surface::Wood, solid: true });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false;
    s.actors[0].mv = pal_move::MoveState::spawn(vec3(0., Y, 0.), 0.0, MoveMode::Ground); s.actors[1].mv.pos = vec3(100., Y, 100.);
    // always aim at the marker once there is one
    let ev = run(&mut s, 200, |s, _, i| { let p = s.actors[0].weak_point.map_or(vec3(0., Y + 1.3, -1.6), |w| w.1); look_at(s, 0, p, &mut i[0]); i[0].fire = true; });
    let hits: Vec<_> = ev.iter().filter_map(|e| if let E::HarvestHit { amount, crit, .. } = e { Some((*amount, *crit)) } else { None }).collect();
    assert_eq!(hits.len(), 3, "50 + 150 + 100: {hits:?}"); assert!(!hits[0].1 && hits[1].1 && hits[2].1); assert!(hits.iter().all(|h| h.0 >= 6));
    assert_eq!(s.actors[0].res[0], 37); assert_eq!(count(&ev, |e| matches!(e, E::ObjectDestroyed { .. })), 1); assert!(!s.objects[0].alive && s.objects[0].colliders.is_empty());
    assert!(s.phys.line_clear(vec3(0., Y + 1., 0.), vec3(0., Y + 1., -5.), |_| false));
}
#[test] fn pickaxe_hits_players() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -1.5)]); let ev = run(&mut s, 25, |_, _, i| i[0].fire = true);
    assert_eq!(dealt(&ev, 1), 20.0); assert_eq!(count(&ev, |e| matches!(e, E::Swing { actor: 0, .. })), 1);
}
#[test] fn healing_rules_and_interruption() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -60.)]); arm(&mut s, 0, ItemKind::Bandage); s.actors[0].health = 66.0;
    run(&mut s, 185, |_, t, i| i[0].fire = t == 0); assert_eq!(s.actors[0].health, 75.0); assert_eq!(s.actors[0].slots[0].unwrap().count, 2);
    let ev = run(&mut s, 5, |_, t, i| i[0].fire = t == 0); assert_eq!(count(&ev, |e| matches!(e, E::ConsumeStart { .. })), 0); assert_eq!(count(&ev, |e| matches!(e, E::BuildDenied { .. })), 1);
    s.actors[0].health = 10.0; run(&mut s, 60, |_, t, i| { i[0].fire = t == 0; if t == 40 { i[0].select_slot = Some(0) } }); run(&mut s, 200, |_, _, _| {});
    assert_eq!((s.actors[0].health, s.actors[0].slots[0].unwrap().count), (10.0, 2));
    arm(&mut s, 0, ItemKind::ShieldSmall); run(&mut s, 60 * 7, |_, _, i| i[0].fire = true); assert_eq!((s.actors[0].shield, s.actors[0].slots[0].unwrap().count), (50.0, 1));
    arm(&mut s, 0, ItemKind::ShieldBig); run(&mut s, 60 * 5, |_, t, i| i[0].fire = t == 0); assert_eq!(s.actors[0].shield, 100.0);
    arm(&mut s, 0, ItemKind::Medkit); run(&mut s, 60 * 9, |_, t, i| i[0].fire = t == 0); assert_eq!(s.actors[0].health, 100.0);
}
#[test] fn falls_hurt_and_credit_the_last_attacker() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -20.), vec3(50., 0., 0.)]); arm(&mut s, 0, ItemKind::AssaultRifle);
    s.actors[1].shield = 100.0; s.actors[1].mv = pal_move::MoveState::spawn(vec3(0., Y + 8.0, -20.), 0.0, MoveMode::Ground);
    run(&mut s, 90, |_, _, _| {}); assert_eq!(s.actors[1].health, 100.0);
    run(&mut s, 1, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].fire = true; }); assert_eq!(s.actors[1].shield, 70.0);
    s.actors[1].mv = pal_move::MoveState::spawn(vec3(0., Y + 45.0, -20.), 0.0, MoveMode::Ground);
    let ev = run(&mut s, 180, |_, _, _| {}); assert!(ev.iter().any(|e| matches!(e, E::Eliminated { actor: 1, by: Some(0), item: None, .. })), "{:?}", s.actors[1].health);
    assert_eq!((s.actors[0].kills, s.actors[1].place), (1, 3)); assert_eq!(s.phase, Phase::Playing);
}
#[test] fn cover_near_the_shooter_blocks_the_shot() {
    // crosshair sees over the edge, the barrel does not: the block takes the bullet, never the target
    let r = reg(); let mut w = world(&r, false);
    w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(-2.6, Y, -1.5), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Rock, solid: true });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false;
    for (i, z) in [(0, 0.0), (1, -20.0)] { s.actors[i].mv = pal_move::MoveState::spawn(vec3(0., Y, z), 0.0, MoveMode::Ground); } arm(&mut s, 0, ItemKind::AssaultRifle);
    let ev = run(&mut s, 1, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].fire = true; }); assert_eq!(dealt(&ev, 1), 0.0); assert!(ev.iter().any(|e| matches!(e, E::Impact { surface: Surface::Rock, .. })));
}
#[test] fn reload_tap_during_spray_is_honoured() {
    let mut s = duel(ItemKind::AssaultRifle, 300.0); let ev = run(&mut s, 40, |_, t, i| { i[0].fire = true; i[0].reload_pressed = t == 14; });
    assert_eq!(count(&ev, |e| matches!(e, E::ReloadStart { .. })), 1); assert!(s.actors[0].reloading());
}
/// Contract with pal_fx (docs/HANDOFFS.md): these events carry the FEET position of the actor on the tick they are emitted.
#[test] fn body_events_carry_the_feet_position() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -40.), vec3(90., 0., 0.)]); arm(&mut s, 0, ItemKind::Bandage); s.actors[0].health = 40.0; arm(&mut s, 1, ItemKind::AssaultRifle);
    let mut seen = std::collections::BTreeMap::<&str, u32>::new();
    for t in 0..700 {
        // heal on the move, then run and jump about, then get shot
        let ev = run(&mut s, 1, |s, _, i| { i[0].mv = Vec2::X; i[0].fire = t == 5; i[0].jump = t > 200 && t % 60 == 0; if t > 400 && s.actors[0].alive { aim_at(s, 1, 0, &mut i[1]); i[1].fire = true; } });
        for e in &ev {
            let (n, a, p) = match *e { E::ConsumeStart { actor, pos, .. } => ("ConsumeStart", actor, pos), E::ConsumeEnd { actor, pos, .. } => ("ConsumeEnd", actor, pos), E::Eliminated { actor, pos, .. } => ("Eliminated", actor, pos),
                E::Land { actor, pos, .. } => ("Land", actor, pos), E::Jump { actor, pos } => ("Jump", actor, pos), E::Footstep { actor, pos, .. } => ("Footstep", actor, pos), _ => continue };
            assert_eq!(p, s.actors[a as usize].mv.pos, "{n} is not at the feet"); *seen.entry(n).or_default() += 1;
        }
    }
    assert_eq!(seen.keys().copied().collect::<Vec<_>>(), ["ConsumeEnd", "ConsumeStart", "Eliminated", "Footstep", "Jump", "Land"], "{seen:?}");
}
/// QA-008: the camera's shoulder slides in beside walls; whoever aims must follow it. Miss = distance of the target from the real crosshair ray.
#[test] fn aiming_follows_a_squeezed_shoulder() {
    let miss = |mv: &pal_move::MoveState, ads: f32, t: Vec3, phys: &pal_core::phys::PhysWorld, a: (f32, f32)| { let mut m = mv.clone(); (m.yaw, m.pitch) = a; let (o, d, _) = pal_move::aim(&m, ads, phys, 0.1); let v = t - o; (v - d * v.dot(d)).length() };
    // a wall along the right side
    let r = reg(); let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(1.0, Y, 0.0), rot: Quat::from_rotation_y(1.5708), scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Rock, solid: true });
    let s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); let (mut old, mut new) = (0.0f32, 0.0f32);
    for crouch in [false, true] { for ads in [0.0, 1.0] { for d in [2.0, 5.0, 10.0, 30.0, 100.0] { let mut mv = pal_move::MoveState::spawn(vec3(0., Y, 0.), 0.0, MoveMode::Ground); mv.crouch = crouch; let t = vec3(-0.2, Y + 1.2, -d); old = old.max(miss(&mv, ads, t, &s.phys, aim_angles(&mv, ads, t))); new = new.max(miss(&mv, ads, t, &s.phys, aim_angles_in(&mv, ads, t, &s.phys))); } } }
    println!("wall at the shoulder: worst miss {:.1} cm before, {:.2} cm now", old * 100.0, new * 100.0); assert!(old > 0.4 && new < 0.01, "{old} {new}");
    // packed with obstacles at every angle
    let mut w = world(&r, false); let mut g = math::Rng::new(5); for _ in 0..500 { let p = g.in_disc() * 30.0; w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(p.x, Y, p.y), rot: Quat::from_rotation_y(g.f() * 6.0), scale: 0.5, tint: [255; 4], harvest: None, surface: Surface::Rock, solid: true }) }
    let s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); let (mut n, mut bad_old, mut bad, mut buf, mut us) = (0, 0, 0, vec![], 0.0f64);
    while n < 5000 {
        let p = g.in_disc() * 28.0; let mut mv = pal_move::MoveState::spawn(vec3(p.x, Y, p.y), 0.0, MoveMode::Ground); s.phys.capsule_contacts(mv.pos + Vec3::Y * 0.4, mv.pos + Vec3::Y * 1.4, 0.35, &mut buf, |_| false); if !buf.is_empty() { continue }
        n += 1; mv.crouch = g.chance(0.3); let ads = g.f(); let q = g.in_disc() * 60.0; let t = vec3(p.x + q.x, Y + g.range(0.3, 6.0), p.y + q.y); if q.length() < 2.0 { continue }
        let c = std::time::Instant::now(); let a = aim_angles_in(&mv, ads, t, &s.phys); us += c.elapsed().as_secs_f64() * 1e6; bad += (miss(&mv, ads, t, &s.phys, a) > 0.05) as u32; bad_old += (miss(&mv, ads, t, &s.phys, aim_angles(&mv, ads, t)) > 0.05) as u32;
    }
    println!("clutter: misses over 5 cm {bad_old} before, {bad} now, of {n}; {:.1} us per call", us / n as f64); assert!(bad_old > 500 && bad * 100 < n, "{bad_old} {bad}");
    // nothing in the way: the same answer as before
    let s = arena(&[Vec3::ZERO, vec3(90., 0., 0.)]); let mv = &s.actors[0].mv; for t in [vec3(3., Y + 1., -9.), vec3(-40., Y + 12., 30.)] { let (a, b) = (aim_angles(mv, 0.0, t), aim_angles_in(mv, 0.0, t, &s.phys)); assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3) }
}
/// Aiming is rewarded: chasing the marker takes at most 60 % of the swings on anything from 160 HP up, and standing still hardly ever crits by luck.
#[test] fn the_weak_point_is_worth_chasing() {
    let r = reg(); let fell = |mesh: &str, hp: f32, seed: u64, chase: bool| { let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id(mesh), pos: vec3(0., Y, -1.6), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp, yield_: 40 }), surface: Surface::Wood, solid: true });
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.actors[0].mv = pal_move::MoveState::spawn(vec3(0., Y, 0.), 0.0, MoveMode::Ground); s.actors[1].mv.pos = vec3(100., Y, 100.);
        let ev = run(&mut s, 600, |s, _, i| { let p = s.actors[0].weak_point.filter(|_| chase).map_or(vec3(0., Y + 1.3, -1.6), |w| w.1); look_at(s, 0, p, &mut i[0]); i[0].fire = s.objects[0].alive; }); assert!(!s.objects[0].alive); assert_eq!(s.actors[0].res[0], 40, "the yield does not change");
        (count(&ev, |e| matches!(e, E::HarvestHit { .. })), count(&ev, |e| matches!(e, E::HarvestHit { crit: true, .. }))) };
    for mesh in ["tree", "block"] { let (mut lucky, mut hits) = (0, 0); for hp in [100.0, 160.0, 200.0, 260.0, 400.0] { let (mut a, mut b) = (0, 0); for seed in 0..12 { let c = fell(mesh, hp, seed, true); let d = fell(mesh, hp, seed, false); a += c.0; b += d.0; lucky += d.1; hits += d.0; }
        println!("{mesh} {hp} HP: {:.2} swings chasing, {:.2} standing still", a as f32 / 12.0, b as f32 / 12.0); assert!(hp < 160.0 || a as f32 <= b as f32 * 0.6, "{mesh} {hp}: {a} against {b}"); }
        println!("{mesh}: lucky crits {lucky} of {hits}"); assert!(lucky * 20 <= hits, "{mesh}: {lucky} of {hits}"); }
}
/// The mark is a flat X about 0.46 m wide: it has to fit on the bark, also when the trunk is thin.
#[test] fn the_weak_point_mark_fits_on_the_trunk() {
    for (rad, least) in [(0.4f32, 0.95), (0.28, 0.9), (0.12, 0.0)] {
        let mut r = reg(); r.add("trunk", pal_core::mesh::bbox(vec3(rad * 2.0, 6.0, rad * 2.0), 0.0, 1).at(Vec3::Y * 3.0), vec![Shape::Cyl { c: Vec3::ZERO, r: rad, h: 6.0 }]);
        let (mut n, mut fit, mut far, mut near) = (0, 0, 0.0f32, 0);
        for seed in 0..40 { let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("trunk"), pos: vec3(0., Y, 0.), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp: 4000.0, yield_: 40 }), surface: Surface::Wood, solid: true });
            let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.actors[1].mv.pos = vec3(200., Y, 0.); let an = seed as f32 * 0.7; let d = 1.3 + rad + 0.3 * (seed % 3) as f32;
            s.actors[0].mv = pal_move::MoveState::spawn(vec3(an.sin() * d, Y, an.cos() * d), an, MoveMode::Ground); s.actors[0].selected = 0; let mut last = None;
            for _ in 0..400 { let mut i = idle(&s); let p = s.actors[0].weak_point.map_or(vec3(0., Y + 1.3, 0.), |w| w.1); look_at(&s, 0, p, &mut i[0]); i[0].fire = true; s.step(&i);
                let Some((_, p)) = s.actors[0].weak_point else { continue }; if last == Some(p) { continue } last = Some(p); n += 1;
                let eye = pal_move::ideal_camera(&s.actors[0].mv, 0.0, 80.0, &s.phys).pos; let side = (p - eye).cross(Vec3::Y).normalize(); let ray = |q: Vec3| s.phys.raycast(eye, (q - eye).normalize(), 12.0, |_| false).filter(|h| matches!(h.owner, pal_core::phys::Owner::Object(0))).map(|h| h.t);
                let mid = ray(p - (p - eye).normalize() * 1e-3); let ok = [-0.2, 0.2].into_iter().all(|m| match (ray(p + side * m), mid) { (Some(a), Some(b)) => (a - b).abs() < 0.3, _ => false }); fit += ok as i32;
                let off = (vec3(0., p.y, 0.) - p).dot(side).abs(); far = far.max(off); near += (off < 0.06) as i32; } }
        println!("weak mark, trunk {rad}: {fit} of {n} fit, {near} within 6 cm of the middle, farthest {far:.2} m"); assert!(n > 200, "{n}"); assert!(fit as f32 >= least * n as f32, "trunk {rad}: {fit} of {n}"); if rad < 0.2 { assert!(near as f32 >= 0.9 * n as f32, "{near} of {n}"); }
    }
}
/// Felled by the player, by somebody else or by a blast: the mark is gone in the same tick, for everybody.
#[test] fn a_felled_tree_has_no_weak_point() {
    let r = reg(); let tree = |hp| { let mut w = world(&r, false); for x in [0.0, 40.0] { w.objects.push(WorldObject { mesh: r.id("tree"), pos: vec3(x, Y, 0.), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp, yield_: 40 }), surface: Surface::Wood, solid: true }) }
        let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 4, bots: 2, ground_start: true }); s.storm.active = false; s.actors[1].mv.pos = vec3(200., Y, 0.); s.actors[2].mv.pos = vec3(-200., Y, 0.); s.actors[0].mv = pal_move::MoveState::spawn(vec3(0., Y, 1.6), 0.0, MoveMode::Ground); s.actors[0].selected = 0; s };
    let chop = |s: &mut Sim, n: usize| run(s, n, |s, _, i| { look_at(s, 0, vec3(0., Y + 1.3, 0.), &mut i[0]); i[0].fire = s.objects[0].alive; });
    let mut s = tree(150.0); let mut seen = false; for _ in 0..200 { chop(&mut s, 1); seen |= s.actors[0].weak_point.is_some(); assert!(s.objects[0].alive || s.actors[0].weak_point.is_none()); } assert!(seen && !s.objects[0].alive);
    let mut s = tree(5000.0); chop(&mut s, 30); assert_eq!(s.actors[0].weak_point.map(|w| w.0), Some(0)); s.actors[1].weak_point = s.actors[0].weak_point; let far = (1, vec3(40., Y + 1., 0.)); s.actors[2].weak_point = Some(far);
    s.harm_solid(pal_core::phys::Owner::Object(0), 9999.0, vec3(0., Y + 1., 0.)); assert!(!s.objects[0].alive); assert!(s.actors[0].weak_point.is_none() && s.actors[1].weak_point.is_none()); assert_eq!(s.actors[2].weak_point, Some(far), "a mark on another tree stays");
}
fn lumber(r: &MeshRegistry, mesh: &str, from: Vec3) -> Sim {
    let mut w = world(r, false); w.objects.push(WorldObject { mesh: r.id(mesh), pos: vec3(0., Y, 0.), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp: 9000.0, yield_: 40 }), surface: Surface::Wood, solid: true });
    let mut s = Sim::new(std::sync::Arc::new(w), r, &SimConfig { seed: 4, bots: 1, ground_start: true }); s.storm.active = false; s.actors[1].mv.pos = vec3(200., Y, 0.); s.actors[0].mv = pal_move::MoveState::spawn(from, 0.0, MoveMode::Ground); s.actors[0].selected = 0; s
}
/// The pose aims at `strike` while it swings, so it has to be there from the first tick and be the place that is hit.
#[test] fn a_swing_knows_where_it_lands() {
    let r = reg(); let mut s = lumber(&r, "tree", vec3(0., Y, 1.6)); let mut said: Option<(Vec3, Vec3)> = None; let (mut hits, mut ticks) = (0, 0);
    for _ in 0..200 { let mut i = idle(&s); look_at(&s, 0, vec3(0., Y + 1.3, 0.), &mut i[0]); i[0].fire = true; s.events.clear(); s.step(&i); let a = &s.actors[0]; let now = a.strike; if a.action.kind == ActionKind::Swing { assert!(now.is_some()); ticks += 1; } else { assert!(now.is_none()) }
        for e in &s.events { if let E::HarvestHit { pos, nrm, .. } = e { hits += 1; assert_eq!(now, Some((*pos, *nrm))); assert!(said.unwrap().0.distance(*pos) < 0.02, "it moved at the last moment"); } } said = now; }
    assert!(hits >= 6 && ticks > 180, "{hits} {ticks}");
    // the tree is gone, or the player has turned away, before the pickaxe lands: nothing is hit
    for gone in [true, false] { let mut s = lumber(&r, "tree", vec3(0., Y, 1.6)); s.events.clear(); for t in 0..25 { let mut i = idle(&s); look_at(&s, 0, vec3(0., Y + 1.3, 0.), &mut i[0]); if !gone && t > 3 { i[0].yaw += 2.0 } i[0].fire = t == 0; if gone && t == 4 { s.harm_solid(pal_core::phys::Owner::Object(0), 1e6, Vec3::ZERO) } s.step(&i); if t == 6 { assert!(s.actors[0].strike.is_none()) } }
        assert_eq!(count(&s.events, |e| matches!(e, E::HarvestHit { .. })), 0); assert!(s.actors[0].res[0] == 0); }
}
#[test] fn reach_ends_where_the_pose_ends() {
    let mut r = reg(); for (n, rad) in [("oak", 1.0f32), ("birch", 0.25)] { r.add(n, pal_core::mesh::bbox(vec3(rad * 2.0, 6.0, rad * 2.0), 0.0, 1).at(Vec3::Y * 3.0), vec![Shape::Cyl { c: Vec3::ZERO, r: rad, h: 6.0 }]); }
    let mut bad = vec![];
    for (mesh, face) in [("block", 0.5f32), ("tree", 0.4), ("oak", 1.0), ("birch", 0.25)] { for gap in [0.4f32, 0.6, 0.9, 1.2, 1.5, 1.8, 2.2] { let mut row = String::new();
        for deg in [-60i32, -45, -30, -15, 0, 15, 30, 45, 60] { let mut s = lumber(&r, mesh, vec3(0., Y, face + gap)); let (pitch, yaw) = ((deg as f32).to_radians(), look_yaw(&s)); let mut far = 0.0f32; s.events.clear();
            for _ in 0..14 { let mut i = idle(&s); i[0].yaw = yaw; i[0].pitch = pitch; i[0].fire = true; s.step(&i); if let Some((p, _)) = s.actors[0].strike { let a = &s.actors[0]; far = p.distance(a.mv.pos + Vec3::Y * 1.45 + math::yaw_right(a.mv.yaw) * 0.2); } }
            let hit = count(&s.events, |e| matches!(e, E::HarvestHit { .. })) > 0; row += &if hit { format!("{far:5.2}") } else { "    -".into() }; assert!(far <= PICK_REACH + 1e-3); if gap <= 0.6 && deg.abs() <= 45 && !hit { bad.push((mesh, gap, deg)) } }
        println!("reach {mesh:5} gap {gap:.1}: {row}"); } }
    assert!(bad.is_empty(), "standing right against it and missing: {bad:?}");
}
/// Facing the middle of the object at chest height over the shoulder.
fn look_yaw(s: &Sim) -> f32 { let mut i = InputFrame::default(); look_at(s, 0, vec3(0., Y + 1.3, 0.), &mut i); i.yaw }
#[test] fn players_are_hit_from_as_far_as_before() {
    let hit = |d: f32| { let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -d)]); s.actors[0].selected = 0; let hp = s.actors[1].health; run(&mut s, 14, |s, _, i| { let c = s.actors[1].center(); look_at(s, 0, c, &mut i[0]); i[0].fire = true; }); s.actors[1].health < hp };
    assert!(hit(1.0) && hit(1.8) && hit(2.5)); assert!(!hit(3.2));
}
/// Running past a trunk with the view on it, and a click at some moment: for how long does the click hit?
#[test] fn running_past_a_tree_and_swinging() {
    let r = reg(); let mut row = String::new();
    for gap in [0.5f32, 0.8, 1.1, 1.4, 1.7] { let (mut hits, mut speed) = (0, 0.0f32);
        for start in 0..60 { let mut s = lumber(&r, "tree", vec3(0.4 + gap, Y, 5.0)); s.events.clear(); // runs along -Z, one tick later each time
            for t in 0..start + 14 { let mut i = idle(&s); look_at(&s, 0, vec3(0., Y + 1.3, 0.), &mut i[0]); let y = i[0].yaw; i[0].mv = vec2(y.sin(), y.cos()); i[0].sprint = t < start; i[0].fire = t >= start; s.step(&i); }
            speed = speed.max(vec2(s.actors[0].mv.vel.x, s.actors[0].mv.vel.z).length()); hits += (count(&s.events, |e| matches!(e, E::HarvestHit { .. })) > 0) as i32; }
        row += &format!("  {gap:.1} m: {:.2} s", hits as f32 / 60.0); if gap <= 0.8 { assert!(hits >= 12, "{gap}: {hits} ticks") } let _ = speed; }
    println!("passing a trunk, reach {PICK_REACH}, distance to its surface and time in which a click hits:{row}");
}
/// Seen from above, the mark lies within 25 degrees of the direction from the trunk to the camera, from every side.
#[test] fn the_mark_faces_the_camera() {
    for rad in [0.28f32, 0.4, 0.8] { let mut r = reg(); r.add("trunk", pal_core::mesh::bbox(vec3(rad * 2.0, 6.0, rad * 2.0), 0.0, 1).at(Vec3::Y * 3.0), vec![Shape::Cyl { c: Vec3::ZERO, r: rad, h: 6.0 }]); let (mut n, mut ok, mut most, mut spread, mut bad) = (0, 0, 0.0f32, vec![], 0);
        for seed in 0..40 { let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("trunk"), pos: vec3(0., Y, 0.), rot: Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: Some(Harvest { res: Resource::Wood, hp: 4000.0, yield_: 40 }), surface: Surface::Wood, solid: true });
            let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.actors[1].mv.pos = vec3(200., Y, 0.); let an = seed as f32 * 0.7; let d = 0.9 + rad + 0.3 * (seed % 3) as f32;
            s.actors[0].mv = pal_move::MoveState::spawn(vec3(an.sin() * d, Y, an.cos() * d), an, MoveMode::Ground); s.actors[0].selected = 0; let mut last = None;
            for _ in 0..400 { let mut i = idle(&s); let p = s.actors[0].weak_point.map_or(vec3(0., Y + 1.3, 0.), |w| w.1); look_at(&s, 0, p, &mut i[0]); i[0].fire = true; s.step(&i);
                let Some((_, p)) = s.actors[0].weak_point else { continue }; if last == Some(p) { continue } if let Some(l) = last { spread.push(p.distance(l)) } last = Some(p); n += 1;
                let cam = pal_move::ideal_camera(&s.actors[0].mv, 0.0, 80.0, &s.phys).pos; let deg = vec2(p.x, p.z).angle_to(vec2(cam.x, cam.z)).abs().to_degrees(); most = most.max(deg); ok += (deg <= 26.0) as i32; if deg > 40.0 && bad < 6 { bad += 1; let m = &s.actors[0].mv; let at = vec2(p.x, p.z); println!("markdbg {rad} seed {seed}: {deg:.0} deg, eye {:.0} deg, height {:.2}, radius {:.2}, player at {:.2}, camera at {:.2} height {:.2}, pitch {:.2}", at.angle_to(vec2(m.pos.x, m.pos.z)).to_degrees(), p.y - Y, at.length(), vec2(m.pos.x, m.pos.z).length(), vec2(cam.x, cam.z).length(), cam.y - Y, m.pitch); } } }
        println!("weak mark, trunk {rad}: {ok} of {n} face the camera, {most:.0} degrees at most, moves {:.2} m on average", spread.iter().sum::<f32>() / spread.len().max(1) as f32); assert!(n > 200 && ok as f32 >= n as f32 * 0.97, "trunk {rad}: {ok} of {n}"); }
}
/// A fight as a player sees it, tick by tick (docs/FEEL.md, Combat): the click, hits, the shield, the elimination and the loot.
#[test] fn a_fight_tick_by_tick() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -15.), vec3(200., 0., 0.)]); s.pickups.clear(); arm(&mut s, 0, ItemKind::AssaultRifle); arm(&mut s, 1, ItemKind::Smg); s.actors[1].shield = 50.0; s.actors[1].ammo = [40, 0, 0, 0, 0]; s.actors[1].res = [60, 0, 0]; run(&mut s, 60, |s, _, i| aim_at(s, 0, 1, &mut i[0])); s.events.clear();
    let mut log: Vec<(usize, &str)> = vec![]; let mut dead = None;
    for t in 0..240 { let firing = dead.is_none(); let ev = run(&mut s, 1, |s, _, i| { aim_at(s, 0, 1, &mut i[0]); i[0].fire = firing; i[0].fire_pressed = firing && t == 0; });
        for e in &ev { match e { E::Shot { actor: 0, .. } => log.push((t, "shot")), E::Damage { target: 1, shield: true, .. } => log.push((t, "damage to the shield")), E::ShieldBreak { actor: 1, .. } => log.push((t, "shield breaks")), E::Damage { target: 1, .. } => log.push((t, "damage to health")), E::Eliminated { actor: 1, .. } => { dead = Some(t); log.push((t, "eliminated")) } E::Dropped { .. } => log.push((t, "loot leaves the hands")), E::ItemLanded { .. } => log.push((t, "loot touches the ground")), _ => {} } }
        if dead.is_some() && s.pickups.iter().all(|p| p.resting) { log.push((t, "all loot lies")); break } }
    let at = |n: &str| log.iter().find(|l| l.1 == n).unwrap_or_else(|| panic!("no {n}: {log:?}")).0; let mut line = String::new(); let mut last = None; for (t, n) in &log { if last != Some(*t) { line += &format!("\nfightline tick {t:>3} {:>5.0} ms:", *t as f32 / 0.06); last = Some(*t) } else { line += "," } line += &format!(" {n}"); } println!("{line}");
    assert_eq!(at("shot"), 0, "the click and the shot share a tick"); assert_eq!(at("damage to the shield"), 0); assert!(log.windows(2).any(|w| w[0].1 == "damage to the shield" && w[1] == (w[0].0, "shield breaks")), "in the same tick, after the damage");
    let d = dead.unwrap(); let k = log.iter().position(|l| l.1 == "eliminated").unwrap(); assert_eq!(log[k - 1], (d, "damage to health")); assert_eq!(log[k + 1], (d, "loot leaves the hands")); assert!(at("loot touches the ground") - d <= 30 && at("all loot lies") - d <= 60, "{log:?}");
}
/// One stroke of the pump, and one hull, for each shot of a gun that is worked by hand; the ones that load themselves have none.
#[test] fn guns_worked_by_hand_pump_once_per_shot() {
    for (k, n) in [(ItemKind::PumpShotgun, 1), (ItemKind::HeavyShotgun, 1), (ItemKind::Sniper, 1), (ItemKind::HeavySniper, 1), (ItemKind::CombatShotgun, 1), (ItemKind::TacShotgun, 1), (ItemKind::SawnOff, 1)] { let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -300.0)]); arm(&mut s, 0, k); run(&mut s, 60, |_, _, _| {});
        let ev = run(&mut s, 100, |_, t, i| { i[0].fire = true; i[0].fire_pressed = t == 0; }); assert_eq!(count(&ev, |e| matches!(e, E::Shot { actor: 0, .. })), 1, "{k:?}"); assert_eq!(count(&ev, |e| matches!(e, E::PumpAction { actor: 0, .. })), n, "{k:?}"); }
}

#[test]
fn point_blank_window_sill_can_be_harvested() {
    let mut r = reg();
    let shape = vec3(3.,0.84,0.18);
    r.add("sill", pal_core::mesh::bbox(shape,0.,1).at(Vec3::Y*0.42),
        vec![Shape::boxy(Vec3::Y*0.42,shape)]);
    let mut w = world(&r,false);
    w.objects.push(WorldObject {mesh:r.id("sill"),pos:vec3(0.,Y,-0.6),rot:Quat::IDENTITY,scale:1.,tint:[255;4],
        harvest:Some(Harvest{res:Resource::Wood,hp:100.,yield_:10}),surface:Surface::Wood,solid:true});
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed:1,bots:1,ground_start:true });
    s.storm.active=false;
    s.actors[0].mv=pal_move::MoveState::spawn(vec3(0.,Y,0.),0.,MoveMode::Ground);
    s.actors[1].mv.pos=vec3(100.,Y,100.);
    let events = run(&mut s,180,|_,_,input| { input[0].fire=true; input[0].pitch=0.; });
    assert!(events.iter().any(|e| matches!(e,E::HarvestHit{..})));
    assert!(!s.objects.last().unwrap().alive);
}
