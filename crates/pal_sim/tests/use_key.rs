//! The use key (pal_core::interact): the shared score must pick what the old formula picked.
mod common;
use common::*;
use pal_core::{phys::*, *};
use pal_sim::*;

const REACH: f32 = 2.6;
/// pal_sim's own search as it was before `UseView`, kept as the reference: (target, position, had line of sight).
fn old_target(s: &Sim, i: usize) -> Option<(Interact, bool)> {
    let a = &s.actors[i]; let c = a.center(); let eye = a.mv.eye(); let d = math::look_dir(a.mv.yaw, a.mv.pitch); let o = eye + math::yaw_right(a.mv.yaw) * pal_move::shoulder_offset(a.mv.crouch).0;
    let mut best: Option<(f32, Interact, Vec3)> = None;
    let mut try_ = |p: Vec3, reach: f32, it: Interact, bias: f32| {
        let v = p - c; let l2 = v.length_squared(); if l2 > reach * reach { return }
        let w = p - o; let off = (w - d * w.dot(d).max(0.0)).length(); let l = l2.sqrt();
        if off > 0.35 + w.length() * 0.45 && l > 1.35 { return }
        let s = off + l * 0.25 + bias; if best.is_none_or(|b| s < b.0) { best = Some((s, it, p)) }
    };
    for p in &s.pickups { if !p.stack.item.is_ammo_or_res() { try_(p.pos, REACH, Interact::Pickup(p.id), 0.0) } }
    for ch in s.chests.iter().filter(|c| !c.opened) { try_(ch.pos + Vec3::Y * 0.35, REACH, Interact::Chest(ch.id), -0.2) }
    for u in s.supplies.iter().filter(|u| u.landed && !u.opened) { try_(u.pos + Vec3::Y * 0.7, REACH + 0.6, Interact::Supply(u.id), -0.3) }
    let (_, it, p) = best?;
    Some((it, [0.25, 0.7, 0.05].into_iter().any(|h| s.phys.line_clear(eye, p + Vec3::Y * h, |o| matches!(o, Owner::Prop(_))))))
}
/// Lockers, ammo cases, a landed supply crate, loose items and walls packed around the origin.
fn clutter(seed: u64) -> Sim {
    let r = reg(); let mut w = world(&r, false); let mut g = math::Rng::new(seed);
    for k in 0..10 { let p = g.in_disc() * 6.0; w.loot.push(LootSpot { pos: vec3(p.x, Y, p.y), yaw: g.f() * 6.0, kind: [LootKind::Chest, LootKind::AmmoBox][k % 2] }) }
    for _ in 0..5 { let p = g.in_disc() * 6.0; w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(p.x, Y, p.y), rot: Quat::from_rotation_y(g.f() * 6.0), scale: 0.5, tint: [255; 4], harvest: None, surface: Surface::Rock, solid: true }) }
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed, bots: 1, ground_start: true }); s.storm.active = false; s.actors[1].mv = pal_move::MoveState::spawn(vec3(90., Y, 0.), 0.0, MoveMode::Ground);
    s.pickups.clear(); for k in 0..25 { let p = g.in_disc() * 6.0; s.pickups.push(Pickup { id: 5000 + k, stack: Stack::new([ItemKind::Smg, ItemKind::Bandage, ItemKind::Sniper][k as usize % 3], Rarity::Common, 1), pos: vec3(p.x, Y + g.range(0.0, 1.2), p.y), vel: Vec3::ZERO, resting: true }) }
    s.spawn_supply(vec2(2.0, 2.0)); s.supplies[0].landed = true; s.supplies[0].pos = vec3(2.0, Y, 2.0); s.events.clear(); s
}
#[test] fn picks_what_the_old_formula_picked() {
    let (mut same, mut none, mut rescued) = (0, 0, 0); let mut kinds = [0; 3];
    for seed in 0..60 {
        let mut s = clutter(seed); let mut g = math::Rng::new(seed ^ 0xab);
        for _ in 0..60 {
            let p = g.in_disc() * 6.0; s.actors[0].mv = pal_move::MoveState::spawn(vec3(p.x, Y, p.y), 0.0, MoveMode::Ground); s.actors[0].mv.grounded = true;
            let (yaw, pitch, crouch) = (g.f() * 6.28, g.range(-1.3, 0.6), g.chance(0.3)); run(&mut s, 1, |_, _, i| { i[0].yaw = yaw; i[0].pitch = pitch; i[0].crouch_pressed = crouch; });
            let new = s.actors[0].interact;
            match old_target(&s, 0) {
                Some((it, true)) => { assert_eq!(new, Some(it), "seed {seed}"); same += 1; kinds[match it { Interact::Pickup(_) => 0, Interact::Chest(_) => 1, _ => 2 }] += 1 }
                Some((it, false)) => { assert_ne!(new, Some(it), "seed {seed}: blocked"); if new.is_some() { rescued += 1 } else { none += 1 } }
                None => { assert_eq!(new, None, "seed {seed}"); none += 1 }
            }
        }
    }
    println!("same {same} {kinds:?}, none {none}, next best offered behind a blocked one {rescued}"); assert!(same > 500 && kinds.iter().all(|k| *k > 20) && none > 100, "{same} {kinds:?} {none}");
}

// ---------------------------------------------------------------- offers from feature crates
const DOOR: UseTarget = UseTarget { owner: UseOwner::Living, id: 7 };
const FUEL: UseTarget = UseTarget { owner: UseOwner::Sandbox, id: 3 };
fn door(z: f32) -> UseOffer { UseOffer { target: DOOR, pos: vec3(0.0, Y + 1.2, z), reach: USE_REACH, bias: 0.15, hold: 0.0, title: "Door", verb: "Open", rarity: None, enabled: true } }
fn fuel(hold: f32) -> UseOffer { UseOffer { target: FUEL, pos: vec3(0.0, Y + 1.0, -1.8), hold, title: "Pump", verb: "Fill", ..door(0.0) } }
fn plain() -> Sim { arena(&[Vec3::ZERO, vec3(90., 0., 0.)]) }
/// One tick with these offers and the key as given; returns what completed.
fn tick(s: &mut Sim, offers: &[UseOffer], held: bool) -> Vec<UseDone> { for o in offers { s.offer(0, *o) } let mut i = idle(s); i[0].use_held = held; s.step(&i); assert!(s.offers.is_empty(), "step empties the list"); s.used.clone() }
fn done(target: UseTarget) -> Vec<UseDone> { vec![UseDone { actor: 0, target }] }

#[test] fn a_press_completes_once_and_shows_the_prompt() {
    let mut s = plain(); assert!(tick(&mut s, &[door(-1.8)], false).is_empty()); let a = &s.actors[0]; assert_eq!((a.interact, a.offer.unwrap().title, a.offer.unwrap().verb, a.interact_t), (Some(Interact::Other(DOOR)), "Door", "Open", 0.0));
    assert_eq!(tick(&mut s, &[door(-1.8)], true), done(DOOR)); for _ in 0..90 { assert!(tick(&mut s, &[door(-1.8)], true).is_empty(), "one press, one use") }
    tick(&mut s, &[door(-1.8)], false); assert_eq!(tick(&mut s, &[door(-1.8)], true), done(DOOR), "a new press works again");
    tick(&mut s, &[], false); assert_eq!((s.actors[0].interact, s.actors[0].offer), (None, None), "the prompt goes with the offer");
}
#[test] fn holds_run_reset_and_need_a_release() {
    let mut s = plain(); let mut n = 0; while tick(&mut s, &[fuel(1.0)], true).is_empty() { n += 1; assert!(n < 70); assert!((s.actors[0].interact_t - n as f32 / 60.0).abs() < 1e-3) } assert!((58..=61).contains(&(n + 1)), "{n}");
    assert_eq!(s.actors[0].action.kind, ActionKind::None); for _ in 0..200 { assert!(tick(&mut s, &[fuel(1.0)], true).is_empty(), "held on: nothing more") } assert_eq!(s.actors[0].interact_t, 0.0);
    // let go, offer missing for a tick, other target, switched off: each starts again from zero
    let half = |s: &mut Sim| { tick(s, &[fuel(1.0)], false); for _ in 0..30 { assert!(tick(s, &[fuel(1.0)], true).is_empty()) } assert!(s.actors[0].interact_t > 0.45); assert_eq!(s.actors[0].action.kind, ActionKind::Open) };
    let near = UseOffer { bias: -1.0, hold: 2.0, ..door(-1.5) };
    for (name, o, held) in [("let go", vec![fuel(1.0)], false), ("offer gone", vec![], true), ("better target", vec![fuel(1.0), near], true), ("disabled", vec![UseOffer { enabled: false, ..fuel(1.0) }], true)] {
        half(&mut s); tick(&mut s, &o, held); assert!(s.actors[0].interact_t < 0.05, "{name}: {}", s.actors[0].interact_t); if name != "better target" { assert_eq!(s.actors[0].action.kind, ActionKind::None, "{name}: hands stop") }
        for _ in 0..40 { assert!(tick(&mut s, &[fuel(1.0)], true).is_empty(), "{name}: progress was kept") } tick(&mut s, &[], false);
    }
    for bad in [f32::NAN, -1.0, f32::INFINITY] { tick(&mut s, &[], false); assert_eq!(tick(&mut s, &[fuel(bad)], true), done(FUEL), "a nonsense hold is a press") }
}
#[test] fn disabled_offers_refuse_with_one_sound() {
    let mut s = plain(); let o = UseOffer { enabled: false, verb: "Health is full", ..door(-1.8) }; s.events.clear();
    for _ in 0..60 { assert!(tick(&mut s, &[o], true).is_empty()) } assert_eq!(count(&s.events, |e| matches!(e, GameEvent::BuildDenied { actor: 0 })), 1); assert_eq!(s.actors[0].offer.unwrap().verb, "Health is full");
}
#[test] fn offers_compete_with_loot_and_walls() {
    // same place: loot beats the door; loot behind a wall does not
    let gun = |s: &mut Sim, z: f32| { s.pickups.clear(); s.pickups.push(Pickup { id: 900, stack: Stack::new(ItemKind::Smg, Rarity::Common, 1), pos: vec3(0.0, Y + 1.2, z), vel: Vec3::ZERO, resting: true }) };
    let mut s = plain(); gun(&mut s, -1.8); tick(&mut s, &[door(-1.8)], false); assert_eq!(s.actors[0].interact, Some(Interact::Pickup(900))); assert!(s.actors[0].offer.is_none());
    let r = reg(); let mut w = world(&r, false); w.objects.push(WorldObject { mesh: r.id("block"), pos: vec3(0.0, Y, -1.6), rot: Quat::IDENTITY, scale: 0.6, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: true });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; s.actors[0].mv = pal_move::MoveState::spawn(vec3(0., Y, 0.), 0.0, MoveMode::Ground); s.actors[1].mv = pal_move::MoveState::spawn(vec3(90., Y, 0.), 0.0, MoveMode::Ground);
    gun(&mut s, -2.1); let near = UseOffer { bias: 1.5, ..door(-1.15) }; tick(&mut s, &[near], false); assert_eq!(s.actors[0].interact, Some(Interact::Other(DOOR)), "a gun behind the door does not hide it");
    // offers are personal, and junk is ignored
    let mut s = plain(); s.offer(1, door(-1.8)); s.offer(77, door(-1.8)); let i = idle(&s); s.step(&i); assert_eq!(s.actors[0].interact, None);
    for bad in [UseOffer { pos: Vec3::splat(f32::NAN), ..door(0.0) }, UseOffer { bias: f32::NAN, ..door(-1.8) }, UseOffer { reach: f32::NAN, ..door(-1.8) }, door(-9.0), door(2.0)] { assert!(tick(&mut s, &[bad], true).is_empty()); assert_eq!(s.actors[0].interact, None); tick(&mut s, &[], false); }
}
#[test] fn bots_use_offers_and_withdrawn_ones_vanish_at_once() {
    let mut s = plain(); let o = UseOffer { pos: vec3(90.0, Y + 1.2, -1.8), ..door(0.0) }; let mut n = 0;
    for t in 0..12 { s.offer(1, o); let mut i = idle(&s); i[1].use_held = t == 6; s.step(&i); n += s.used.iter().filter(|u| u.actor == 1 && u.target == DOOR).count(); if t > 4 { assert_eq!(s.actors[1].interact, Some(Interact::Other(DOOR)), "steady between the bot's searches") } } assert_eq!(n, 1);
    let i = idle(&s); s.step(&i); assert_eq!((s.actors[1].interact, s.actors[1].offer), (None, None), "gone the same tick, also between searches");
}
#[test] fn fifty_actors_with_offers_stay_cheap() {
    let spots: Vec<_> = (0..50).map(|i| vec3(i as f32 * 4.0, 0., 0.)).collect(); let mut s = arena(&spots); let (c0, c1) = (s.offers.capacity(), s.used.capacity()); let mut worst = 0.0f32;
    for t in 0..600 { for a in 0..50u32 { for k in 0..5 { s.offer(a, UseOffer { target: UseTarget { owner: UseOwner::Living, id: a * 5 + k }, pos: vec3(a as f32 * 4.0 + k as f32 * 0.3 - 0.6, Y + 1.2, -1.8), ..door(0.0) }) } }
        let mut i = idle(&s); for i in &mut i { i.use_held = t % 3 == 0 } let c = std::time::Instant::now(); s.step(&i); worst = worst.max(c.elapsed().as_secs_f32() * 1e3); if t % 3 == 0 && t > 8 { assert_eq!(s.used.len(), 50) } s.events.clear(); }
    println!("50 actors x 5 offers: worst step {worst:.3} ms"); assert_eq!((s.offers.capacity(), s.used.capacity()), (c0, c1), "the lists never grew");
}
#[test] fn progress_is_a_share_of_the_hold_not_seconds() {
    for hold in [0.5f32, 2.0, 4.0] { let mut s = plain(); for _ in 0..(hold * 30.0) as usize { assert!(tick(&mut s, &[fuel(hold)], true).is_empty()) } assert!((s.actors[0].interact_t - 0.5).abs() < 0.02, "hold {hold}: {}", s.actors[0].interact_t);
        let mut n = 0; while tick(&mut s, &[fuel(hold)], true).is_empty() { n += 1; assert!(n < 300) } assert!((n as f32 + 1.0 - hold * 30.0).abs() <= 2.0, "hold {hold}: {n}"); }
}
