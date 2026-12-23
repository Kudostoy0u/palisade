//! Contract with Audio, VFX and Animation: interrupted heals, the grenade release and the contact times.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use GameEvent as E;

/// Actor 0 is 20 ticks into a bandage, on the move, with a rifle in slot 2.
fn healing() -> Sim {
    let mut s = arena(&[vec3(2.5, 0., 2.5), vec3(2.5, 0., -40.), vec3(300., 0., 0.)]); arm(&mut s, 0, ItemKind::Bandage); arm(&mut s, 1, ItemKind::AssaultRifle);
    s.actors[0].slots[1] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Common, 1)); s.actors[0].res = [100; 3]; s.actors[0].health = 40.0;
    let ev = run(&mut s, 20, |_, t, i| { i[0].mv = Vec2::X; i[0].fire = t == 0; }); assert_eq!((starts(&ev), ends(&ev), cancels(&ev)), (1, 0, 0)); assert_eq!(s.actors[0].action.kind, ActionKind::Consume); s
}
fn starts(ev: &[GameEvent]) -> usize { count(ev, |e| matches!(e, E::ConsumeStart { .. })) }
fn ends(ev: &[GameEvent]) -> usize { count(ev, |e| matches!(e, E::ConsumeEnd { .. })) }
fn cancels(ev: &[GameEvent]) -> usize { count(ev, |e| matches!(e, E::ConsumeCancelled { .. })) }

#[test] fn every_interruption_sends_one_cancel_that_tick() {
    let check = |name: &str, mut s: Sim, f: &dyn Fn(&mut InputFrame)| {
        let ev = run(&mut s, 1, |_, _, i| { i[0].mv = Vec2::X; f(&mut i[0]) }); let feet = s.actors[0].mv.pos;
        let got: Vec<_> = ev.iter().filter_map(|e| if let E::ConsumeCancelled { actor, item, pos } = *e { Some((actor, item, pos)) } else { None }).collect();
        assert_eq!(got, [(0, ItemKind::Bandage, feet)], "{name}: {ev:?}");
        let later = run(&mut s, 300, |_, _, _| {}); assert_eq!((ends(&later), cancels(&later)), (0, 0), "{name}, afterwards");
        assert!(s.actors[0].health <= 40.0, "{name} healed anyway"); s
    };
    for (name, f) in [("slot key", &(|i: &mut InputFrame| i.select_slot = Some(2)) as &dyn Fn(&mut InputFrame)), ("pickaxe key", &|i| i.select_slot = Some(0)), ("scroll", &|i| i.slot_delta = 1), ("build key", &|i| i.build_piece = Some(PieceKind::Wall)), ("build toggle", &|i| i.build_toggle = true)] {
        let s = check(name, healing(), f); assert_eq!(s.actors[0].slots[0].unwrap().count, 3, "{name} used one up");
    }
    check("drop", healing(), &|i| i.drop_pressed = true);
    // calls from outside a step are reported by the next one
    let mut s = healing(); s.drop_slot(0, 1); check("drop_slot", s, &|_| {});
    let mut s = healing(); for k in 2..5 { s.actors[0].slots[k] = Some(Stack::new(ItemKind::Smg, Rarity::Common, 1)); } assert_eq!(s.give(0, Stack::new(ItemKind::Sniper, Rarity::Rare, 1)).unwrap().item, ItemKind::Bandage); check("swapped out", s, &|_| {});
}
#[test] fn edits_elimination_and_the_end_cancel_too() {
    let mut s = arena(&[vec3(2.5, 0., 2.5), vec3(300., 0., 0.)]); arm(&mut s, 0, ItemKind::Bandage); s.actors[0].res = [100; 3]; s.actors[0].health = 40.0;
    run(&mut s, 40, |_, t, i| { if t == 0 { i[0].build_piece = Some(PieceKind::Wall); i[0].fire = true } if t == 2 { i[0].select_slot = Some(1) } }); let id = *s.build.pieces.keys().next().unwrap();
    let q = s.build.edit_cells(id)[4]; let mid = (q[0] + q[1] + q[2] + q[3]) * 0.25;
    let ev = run(&mut s, 30, |s, t, i| { look_at(s, 0, mid, &mut i[0]); i[0].fire = t == 0; i[0].edit_pressed = t == 20; });
    assert_eq!((starts(&ev), count(&ev, |e| matches!(e, E::EditStart { .. })), cancels(&ev), ends(&ev)), (1, 1, 1, 0), "{ev:?}");

    let mut s = healing(); let ev = run(&mut s, 100, |s, _, i| { if s.actors[0].alive { aim_at(s, 1, 0, &mut i[1]); i[1].fire = true } });
    assert!(!s.actors[0].alive); assert_eq!((cancels(&ev), ends(&ev)), (1, 0)); assert!(ev.iter().any(|e| matches!(e, E::ConsumeCancelled { actor: 0, pos, .. } if *pos == s.actors[0].mv.pos)));

    // the winner is healing when the last opponent falls
    let mut s = healing(); for (k, y) in [(1, 60.0), (2, 60.0)] { let p = s.actors[k].mv.pos; s.actors[k].mv = pal_move::MoveState::spawn(p + Vec3::Y * y, 0.0, MoveMode::Ground); s.actors[k].health = 5.0; }
    let ev = run(&mut s, 160, |_, _, _| {}); assert_eq!((s.phase, s.winner), (Phase::Over, Some(0))); assert_eq!((cancels(&ev), ends(&ev)), (1, 0), "{ev:?}");
}
#[test] fn completed_and_rearranged_heals_are_not_cancelled() {
    let mut s = healing(); let ev = run(&mut s, 300, |_, _, _| {}); assert_eq!((ends(&ev), cancels(&ev)), (1, 0));
    let mut s = healing(); s.swap_slots(0, 1, 2); assert_eq!(s.actors[0].selected, 2); let ev = run(&mut s, 300, |_, _, _| {}); assert_eq!((ends(&ev), cancels(&ev)), (1, 0), "moving the stack in the inventory keeps the heal going");
    let mut s = healing(); let ev = run(&mut s, 60 * 12, |_, _, i| i[0].fire = true); assert_eq!(cancels(&ev), 0, "held trigger chains heals"); assert_eq!(ends(&ev), starts(&ev) + 1);
}
/// Eight actors mash every button for five minutes: each start has exactly one ending, and nothing ends that did not start.
#[test] fn every_start_has_exactly_one_ending() {
    let spots: Vec<_> = (0..8).map(|i| vec3(i as f32 * 7.0, 0., 0.)).collect(); let mut s = arena(&spots); let mut r = math::Rng::new(77); let mut open = [None; 8]; let mut n = [0u32; 3];
    for _ in 0..60 * 300 {
        for a in s.actors.iter_mut() { a.health = a.health.min(40.0); a.res = [50; 3]; if a.slots[0].is_none() { a.slots[0] = Some(Stack::new([ItemKind::Bandage, ItemKind::ShieldSmall, ItemKind::Medkit][r.below(3)], Rarity::Common, 1)); } a.shield = 0.0; }
        let ev = run(&mut s, 1, |_, _, i| for i in i.iter_mut() {
            i.fire = r.chance(0.5); i.mv = r.in_disc(); i.jump = r.chance(0.02); i.edit_pressed = r.chance(0.004); i.build_toggle = r.chance(0.004); i.drop_pressed = r.chance(0.001); i.use_held = r.chance(0.3);
            if r.chance(0.02) { i.select_slot = Some(if r.chance(0.8) { 1 } else { r.below(6) as u8 }) } if r.chance(0.002) { i.build_piece = Some(PieceKind::Ramp) }
        });
        for e in &ev { match *e {
            E::ConsumeStart { actor, item, .. } => { assert_eq!(open[actor as usize].replace(item), None, "started twice"); n[0] += 1 }
            E::ConsumeEnd { actor, item, .. } => { assert_eq!(open[actor as usize].take(), Some(item)); n[1] += 1 }
            E::ConsumeCancelled { actor, item, .. } => { assert_eq!(open[actor as usize].take(), Some(item)); n[2] += 1 }
            _ => {}
        } }
        for (a, o) in s.actors.iter().zip(&open) { assert_eq!(a.action.kind == ActionKind::Consume, o.is_some(), "the ledger matches what the hands do"); }
    }
    println!("starts {} ends {} cancels {}", n[0], n[1], n[2]); assert!(n[1] > 20 && n[2] > 20, "{n:?}");
}
#[test] fn grenade_release_is_announced_once_at_the_release_time() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -60.)]); arm(&mut s, 0, ItemKind::Grenade); let mut seen = 0; let mut bounces = 0;
    for t in 0..200 {
        let ev = run(&mut s, 1, |_, _, i| { i[0].pitch = 0.1; i[0].mv = Vec2::Y; i[0].fire = t == 0; });
        let trail = ev.iter().position(|e| matches!(e, E::ProjectileTrail { .. })); let thrown = ev.iter().position(|e| matches!(e, E::GrenadeThrown { .. }));
        if let (Some(b), Some(t)) = (ev.iter().position(|e| matches!(e, E::GrenadeBounce { .. })), trail) { assert!(b < t, "VFX relies on the bounce coming before that tick's trail"); bounces += 1 }
        if seen == 0 { assert_eq!(trail.is_some(), thrown.is_some(), "no trail before the release") }
        let Some(k) = thrown else { continue }; seen += 1; let E::GrenadeThrown { actor, pos, vel } = ev[k] else { unreachable!() };
        let a = &s.actors[0]; assert_eq!((actor, a.action.kind), (0, ActionKind::Throw)); assert!(a.action.t >= THROW_RELEASE - 1e-4 && a.action.t < THROW_RELEASE + DT, "{}", a.action.t); assert_eq!(a.action.dur, THROW);
        assert!(k < trail.unwrap(), "before its first trail"); let up = pos.y - a.mv.pos.y; assert!(up > 1.0 && up < 2.0, "at the shoulder: {up}"); assert!(vel.length() > 20.0 && vel.z < 0.0, "{vel}");
        assert_eq!(a.slots[0].unwrap().count, 2);
    }
    assert_eq!(seen, 1); assert!(bounces > 0);
    // put away before the release: nothing leaves the hand
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -60.)]); arm(&mut s, 0, ItemKind::Grenade); let ev = run(&mut s, 60, |_, t, i| { i[0].fire = t == 0; if t == 3 { i[0].select_slot = Some(0) } });
    assert_eq!(count(&ev, |e| matches!(e, E::GrenadeThrown { .. } | E::ProjectileTrail { .. })), 0); assert_eq!(s.actors[0].slots[0].unwrap().count, 3);
    // rockets are not grenades
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -60.)]); arm(&mut s, 0, ItemKind::Launcher); let ev = run(&mut s, 60, |_, t, i| i[0].fire = t == 0); assert_eq!(count(&ev, |e| matches!(e, E::GrenadeThrown { .. })), 0);
}
#[test] fn pickaxe_hits_at_the_published_time() {
    let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -1.5)]);
    for _ in 0..40 {
        let ev = run(&mut s, 1, |_, _, i| i[0].fire = true); if dealt(&ev, 1) == 0.0 { continue }
        let a = s.actors[0].action; assert_eq!((a.kind, a.dur), (ActionKind::Swing, SWING)); assert!(a.t >= SWING_HIT - 1e-4 && a.t < SWING_HIT + DT, "{}", a.t); return
    }
    panic!("no hit");
}
