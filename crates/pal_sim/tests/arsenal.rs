//! What makes the gun types different: bursts, barrels that must turn first, the belt, the shockwave. And the time each gun needs, for balance.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
fn shots(ev: &[GameEvent], who: u32) -> usize { count(ev, |e| matches!(e, GameEvent::Shot { actor, .. } if *actor == who)) }

#[test] fn one_pull_is_one_burst_of_three() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, 300.0)]); arm(&mut s, 0, ItemKind::BullpupRifle); run(&mut s, 60, |_, _, _| {});
    let ev = run(&mut s, 40, |_, t, i| { i[0].fire = t == 0 }); assert_eq!(shots(&ev, 0), 3, "a tap");
    s.actors[0].slots[0].as_mut().unwrap().mag = 2; let ev = run(&mut s, 25, |_, t, i| { i[0].fire = t == 0 }); assert_eq!(shots(&ev, 0), 2, "the magazine ends the burst");
    let g = gun(ItemKind::BullpupRifle, Rarity::Common).unwrap(); run(&mut s, 200, |_, _, _| {}); s.actors[0].slots[0].as_mut().unwrap().mag = 30;
    let ev = run(&mut s, 240, |_, _, i| i[0].fire = true); let n = shots(&ev, 0) as f32; assert!((n - g.rate * 4.0).abs() <= 3.0, "held: {n} in 4 s, table says {}", g.rate * 4.0);
    // a burst cut by a swap does not go on when the gun comes back
    run(&mut s, 200, |_, _, _| {}); s.actors[0].slots[0].as_mut().unwrap().mag = 30; let ev = run(&mut s, 120, |_, t, i| { i[0].fire = t == 0; if t == 2 { i[0].select_slot = Some(0) } if t == 30 { i[0].select_slot = Some(1) } }); assert!(shots(&ev, 0) <= 1, "{}", shots(&ev, 0));
}
#[test] fn the_minigun_turns_first_and_never_reloads() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, 300.0)]); arm(&mut s, 0, ItemKind::Minigun); run(&mut s, 60, |_, _, _| {}); let total = s.actors[0].ammo[0] + s.actors[0].slots[0].unwrap().mag;
    let mut first = None; let ev = run(&mut s, 300, |s, t, i| { i[0].fire = true; if first.is_none() && s.actors[0].shots > 0 { first = Some(t) } }); let first = first.unwrap() as f32 / 60.0;
    assert!((0.85..1.0).contains(&first), "first round after {first} s"); assert_eq!(count(&ev, |e| matches!(e, GameEvent::ReloadStart { .. })), 0); let n = shots(&ev, 0); assert!((60..=70).contains(&n), "{n} rounds in 5 s");
    assert_eq!(s.actors[0].ammo[0] + s.actors[0].slots[0].unwrap().mag, total - n as u32, "no round lost"); assert!(s.actors[0].slots[0].unwrap().mag >= 99, "the belt stays full while the bag has rounds");
    let spins = |ev: &[GameEvent]| ev.iter().filter_map(|e| if let GameEvent::Spin { up, .. } = e { Some(*up) } else { None }).collect::<Vec<_>>(); assert_eq!(spins(&ev), [true]);
    let ev = run(&mut s, 90, |_, _, _| {}); assert_eq!(spins(&ev), [false]); assert_eq!(s.actors[0].spin, 0.0);
    // aiming keeps them turning without firing; then every way to stop says so once
    let ev = run(&mut s, 70, |_, _, i| i[0].ads = true); assert_eq!((spins(&ev), shots(&ev, 0), s.actors[0].spin), (vec![true], 0, 1.0));
    let ev = run(&mut s, 30, |_, t, i| { i[0].ads = true; if t == 0 { i[0].select_slot = Some(0) } }); assert_eq!(spins(&ev), [false], "swap"); assert_eq!(s.actors[0].spin, 0.0);
    s.actors[0].ammo[0] = 0; s.actors[0].slots[0].as_mut().unwrap().mag = 3; let ev = run(&mut s, 200, |_, t, i| { if t == 0 { i[0].select_slot = Some(1) } i[0].fire = t > 40 }); assert_eq!(shots(&ev, 0), 3, "the last three rounds");
}
#[test] fn the_shockwave_throws_and_hurts_nobody() {
    let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -2.5), vec3(0.0, 0.0, 40.0)]); arm(&mut s, 0, ItemKind::ShockwaveGrenade); run(&mut s, 60, |_, _, _| {}); let (a, b) = (s.actors[0].mv.pos, s.actors[1].mv.pos);
    let mut pinned = Vec::new();
    let mut top = [0.0f32; 2]; let ev = run(&mut s, 360, |s, t, i| {
        if let Some(p) = s.projectiles.first().filter(|p| p.vel == Vec3::ZERO) { pinned.push(p.pos) }
        i[0].pitch = -1.4; i[0].fire = t == 0; for k in 0..2 { top[k] = top[k].max(s.actors[k].mv.pos.y - Y) } });
    assert_eq!(count(&ev, |e| matches!(e, GameEvent::Shockwave { .. })), 1); assert_eq!(count(&ev, |e| matches!(e, GameEvent::Damage { .. } | GameEvent::Explosion { .. })), 0);
    let far = [a.distance(s.actors[0].mv.pos), b.distance(s.actors[1].mv.pos)]; println!("shockwave at the feet: thrower {:.1} m up, {:.1} m away; the other 2.5 m ahead {:.1} m up, {:.1} m away", top[0], far[0], top[1], far[1]);
    assert!(pinned.len() >= 10 && pinned.iter().all(|pos| *pos == pinned[0]));
    assert!(top[0] > 20.0 && far[1] > 20.0); for k in 0..2 { assert_eq!(s.actors[k].health, 100.0); assert!(s.actors[k].mv.grounded) }
    // the mercy is spent: a long fall afterwards hurts as always
    s.actors[1].mv.pos.y = Y + 18.0; s.actors[1].mv.fall_from = Y + 18.0; s.actors[1].mv.grounded = false; run(&mut s, 180, |_, _, _| {}); assert!(s.actors[1].health < 100.0);
}
/// Not a test of right or wrong but the numbers for balance: seconds from the trigger to 200 points (full health and shield) with a perfect hand, body hits only.
#[test] fn time_to_eliminate() {
    println!("| gun | rarity | 6 m | 25 m | 70 m |\n|---|---|---|---|---|");
    for d in ITEMS.iter().filter(|d| d.class == ItemClass::Gun) { for r in [d.rarity.0, d.rarity.1] {
        let t: Vec<String> = [6.0, 25.0, 70.0].iter().map(|&m| { let mut all = vec![]; for seed in 0..5 {
            let mut s = arena(&[Vec3::ZERO, vec3(0.0, 0.0, -m)]); arm_r(&mut s, 0, d.kind, r); let g = gun(d.kind, r).unwrap(); s.actors[0].slots[0].as_mut().unwrap().mag = g.mag; run(&mut s, 60 + seed * 7, |_, _, _| {}); s.actors[1].health = 100.0; s.actors[1].shield = 100.0;
            let mut done = None; run(&mut s, 60 * 12, |s, t, i| { if !s.actors[1].alive { done.get_or_insert(t); return } let drop = g.projectile.map_or(0.0, |(v, gr)| 0.5 * gr * (m / v).powi(2)); let p = s.actors[1].center() + Vec3::Y * drop; look_at(s, 0, p, &mut i[0]); i[0].ads = true; i[0].fire = if g.auto { true } else { t % 2 == 0 } });
            all.push(done.map_or(99.0, |t| t as f32 / 60.0)) } all.sort_by(f32::total_cmp); if all[2] > 90.0 { "over 12".into() } else { format!("{:.2}", all[2]) } }).collect();
        println!("| {:?} | {r:?} | {} |", d.kind, t.join(" | ")) } }
}
/// Every gun in the table can be fired, finished or not; `ready` ones are checked for their other parts by the crates that make them.
#[test] fn the_table_knows_the_magazines() { for d in ITEMS.iter().filter(|d| d.class == ItemClass::Gun) { let g = gun(d.kind, d.rarity.0).unwrap(); assert_eq!((d.mag, d.belt), (g.mag as u32, g.belt), "{:?}", d.kind) } }
#[test] fn every_gun_has_numbers() { for d in ITEMS.iter() { assert_eq!(gun(d.kind, d.rarity.0).is_some(), d.class == ItemClass::Gun, "{:?}", d.kind); if d.class == ItemClass::Throwable { assert!(blast(d.kind, d.rarity.0).is_some(), "{:?}", d.kind) } } }
/// Floor, lockers, ammunition cases, supply crates and what an eliminated player leaves: only finished items (`ready` in pal_core::items).
#[test] fn nothing_unfinished_is_ever_found() {
    let r = reg(); let mut w = world(&r, false); for k in 0..900 { w.loot.push(LootSpot { pos: vec3((k % 30) as f32 * 8.0, Y, (k / 30) as f32 * 8.0 - 1.6), yaw: std::f32::consts::PI, kind: [LootKind::Floor, LootKind::Chest, LootKind::AmmoBox][k % 3] }) }
    let w = std::sync::Arc::new(w); let (mut floor, mut open, mut drop) = (0, 0, 0); let ok = |s: &Sim, what: &str| { for p in &s.pickups { assert!(p.stack.item.def().ready, "{:?} {what}", p.stack.item) } s.pickups.len() };
    for seed in 0..4 { let mut s = Sim::new(w.clone(), &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.actors[1].mv.pos = vec3(-300., Y, 0.); for x in 0..6 { s.spawn_supply(vec2(x as f32 * 8.0, -30.0)); } run(&mut s, 5, |_, _, _| {}); floor += ok(&s, "on the floor");
        for k in 0..s.chests.len() { let c = s.chests[k].pos; s.actors[0].mv = pal_move::MoveState::spawn(vec3(c.x, Y, c.z + 1.6), 0.0, MoveMode::Ground); s.pickups.clear(); s.actors[0].slots = [None; 5]; run(&mut s, (CHEST_HOLD / DT).ceil() as usize + 2, |s, _, i| { look_at(s, 0, c + Vec3::Y * 0.4, &mut i[0]); i[0].use_held = !s.chests[k].opened; }); open += ok(&s, "out of a locker"); for q in s.actors[0].slots.iter().flatten() { assert!(q.item.def().ready, "{:?} taken", q.item); } }
        s.pickups.clear(); let p = s.actors[0].mv.pos; s.harm(0, None, 999.0, p, None, true); drop += ok(&s, "left behind"); }
    println!("unfinished items: none in {floor} on the floor, {open} out of lockers and cases, {drop} left behind"); assert!(floor > 900 && open > 2000, "{floor} {open}");
}
