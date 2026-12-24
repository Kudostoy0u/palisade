//! Swimming takes both hands: what stops, what stays, and what comes back on the shore.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use GameEvent as E;

/// A plain with a deep pool at x > 20. Actor 0 starts on dry land at the origin.
fn pool() -> Sim {
    let r = reg(); let mut w = world(&r, false); let hf = &mut w.terrain.hf; let (n, sp, o) = (hf.n, hf.spacing, hf.origin);
    for z in 0..n { for x in 0..n { if o.x + x as f32 * sp > 20.0 { hf.h[z * n + x] = Y - 6.0 } } }
    w.water.push(WaterBody { center: vec2(520.0, 0.0), half: vec2(500.0, 500.0), level: Y - 0.5 });
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); s.storm.active = false;
    for (a, x) in s.actors.iter_mut().zip([0.0, -90.0]) { a.mv = pal_move::MoveState::spawn(vec3(x, Y, 0.0), 0.0, MoveMode::Ground); a.mv.grounded = true; }
    let a = &mut s.actors[0]; a.slots = [None; 5]; a.slots[0] = Some(Stack { mag: 10, ..Stack::new(ItemKind::AssaultRifle, Rarity::Common, 1) }); a.slots[1] = Some(Stack::new(ItemKind::Bandage, Rarity::Common, 5)); a.slots[2] = Some(Stack::new(ItemKind::Grenade, Rarity::Common, 3));
    a.ammo = [200; 5]; a.res = [500; 3]; a.health = 40.0; a.selected = 1; s
}
fn dive(s: &mut Sim) { s.actors[0].mv = pal_move::MoveState::spawn(vec3(60.0, Y - 1.6, 0.0), 0.0, MoveMode::Ground); run(s, 30, |_, _, _| {}); assert!(s.actors[0].mv.swimming, "the pool floats a body"); }
fn shore(s: &mut Sim) { s.actors[0].mv = pal_move::MoveState::spawn(vec3(0.0, Y, 0.0), 0.0, MoveMode::Ground); s.actors[0].mv.grounded = true; }
/// Put into the water in one tick, with everything the hands were doing still running.
fn splash(s: &mut Sim) { let m = pal_move::MoveState::spawn(vec3(60.0, Y - 1.6, 0.0), 0.0, MoveMode::Ground); s.actors[0].mv = m; s.actors[0].mv.swimming = true; }

#[test] fn no_button_works_the_hands_while_afloat() {
    for slot in 0..4u8 { let mut s = pool(); s.actors[0].selected = slot; dive(&mut s); let (res, hp) = (s.actors[0].res, s.actors[0].health);
        let ev = run(&mut s, 240, |_, t, i| { let on = t % 20 == 0; i[0].fire = t % 20 < 10; i[0].fire_pressed = on; i[0].ads = true; i[0].reload_pressed = on; i[0].edit_pressed = t % 40 == 5; if t % 60 == 30 { i[0].build_piece = Some(PieceKind::Wall) } i[0].build_toggle = t % 60 == 45; });
        let bad = count(&ev, |e| matches!(e, E::Shot { actor: 0, .. } | E::Swing { actor: 0, .. } | E::GrenadeThrown { actor: 0, .. } | E::ConsumeStart { actor: 0, .. } | E::ReloadStart { actor: 0, .. } | E::PiecePlaced { .. } | E::Swap { actor: 0, .. })); assert_eq!(bad, 0, "slot {slot}: {ev:?}");
        let a = &s.actors[0]; assert!(a.mv.swimming && a.build_piece.is_none() && a.edit.is_none() && a.placement.is_none()); assert_eq!((a.ads, a.action.kind, a.selected, a.res, a.health), (0.0, ActionKind::None, slot, res, hp));
        assert_eq!((a.slots[0].unwrap().mag, a.slots[1].unwrap().count, a.slots[2].unwrap().count), (10, 5, 3)); }
}
#[test] fn running_work_stops_and_nothing_is_used_up() {
    // reload
    let mut s = pool(); run(&mut s, 5, |_, t, i| i[0].reload_pressed = t == 0); assert_eq!(s.actors[0].action.kind, ActionKind::Reload); splash(&mut s); run(&mut s, 200, |_, _, _| {}); let a = &s.actors[0]; assert_eq!((a.action.kind, a.slots[0].unwrap().mag, a.ammo), (ActionKind::None, 10, [200; 5]));
    // heal
    let mut s = pool(); s.actors[0].selected = 2; run(&mut s, 5, |_, _, i| i[0].fire = true); assert_eq!(s.actors[0].action.kind, ActionKind::Consume); splash(&mut s); let ev = run(&mut s, 400, |_, _, i| i[0].fire = true);
    assert_eq!((count(&ev, |e| matches!(e, E::ConsumeCancelled { actor: 0, .. })), count(&ev, |e| matches!(e, E::ConsumeEnd { .. })), s.actors[0].slots[1].unwrap().count), (1, 0, 5));
    // a grenade not yet out of the hand stays
    let mut s = pool(); s.actors[0].selected = 3; run(&mut s, 2, |_, t, i| { i[0].fire = true; i[0].fire_pressed = t == 0 }); assert_eq!(s.actors[0].action.kind, ActionKind::Throw); splash(&mut s); run(&mut s, 60, |_, _, _| {}); assert!(s.projectiles.is_empty()); assert_eq!(s.actors[0].slots[2].unwrap().count, 3);
    // build and edit
    let mut s = pool(); run(&mut s, 3, |_, t, i| if t == 0 { i[0].build_piece = Some(PieceKind::Wall) }); assert!(s.actors[0].build_piece.is_some()); splash(&mut s); run(&mut s, 1, |_, _, _| {}); assert!(s.actors[0].build_piece.is_none() && s.actors[0].placement.is_none());
}
#[test] fn the_item_comes_back_on_the_shore() {
    let mut s = pool(); dive(&mut s); let ev = run(&mut s, 5, |_, t, i| if t == 0 { i[0].select_slot = Some(3) }); assert_eq!((s.actors[0].selected, count(&ev, |e| matches!(e, E::Swap { .. }))), (3, 0), "changing slots is silent"); run(&mut s, 5, |_, t, i| if t == 0 { i[0].select_slot = Some(1) });
    shore(&mut s); let ev = run(&mut s, 60, |_, t, i| { i[0].fire = t > 40; i[0].ads = true }); assert_eq!(count(&ev, |e| matches!(e, E::Swap { actor: 0, item: ItemKind::AssaultRifle, .. })), 1, "drawn once"); assert!(count(&ev, |e| matches!(e, E::Shot { actor: 0, .. })) > 0 && s.actors[0].ads == 1.0);
}
#[test] fn water_events_reach_the_game() {
    use pal_core::water::WaterEvent as W; let mut s = pool(); let ev = { s.actors[0].mv = pal_move::MoveState::spawn(vec3(60.0, Y + 1.0, 0.0), 0.0, MoveMode::Ground); run(&mut s, 300, |_, t, i| if t > 60 { i[0].mv = Vec2::Y }) }; let n = |f: fn(&W) -> bool| count(&ev, |e| if let E::Water(w) = e { f(w) } else { false });
    assert_eq!(n(|w| matches!(w, W::Enter { actor: 0, .. })), 1); assert!(n(|w| matches!(w, W::Stroke { actor: 0, .. })) >= 4, "{}", n(|w| matches!(w, W::Stroke { .. }))); assert_eq!(n(|w| matches!(w, W::Exit { .. })), 0);
    let at = ev.iter().position(|e| matches!(e, E::Water(W::Enter { .. }))).unwrap(); assert_eq!(count(&ev[at..], |e| matches!(e, E::Footstep { actor: 0, .. })), 0, "strokes replace steps"); s.actors[0].mv.pos = vec3(0.0, Y + 0.05, 0.0); let ev = run(&mut s, 30, |_, _, _| {}); assert_eq!(count(&ev, |e| matches!(e, E::Water(W::Exit { actor: 0, .. }))), 1);
}
/// A shockwave makes the next landing harmless. Whoever it throws into the water has had that landing: a fall later on hurts.
#[test] fn water_ends_the_mercy_of_a_shockwave() {
    for wet in [false, true] {
        let mut s = pool(); s.actors[0].health = 100.0; s.actors[0].slots[0] = Some(Stack::new(ItemKind::ShockwaveGrenade, Rarity::Epic, 1)); run(&mut s, 60, |_, _, _| {});
        let mut hit = false; for t in 0..360 { let mut i = idle(&s); i[0].pitch = -1.4; i[0].fire = t == 0; s.step(&i); if s.events.drain(..).any(|e| matches!(e, E::Shockwave { .. })) { hit = true; break } } assert!(hit, "thrown at the own feet");
        if wet { dive(&mut s) } let m = pal_move::MoveState::spawn(vec3(0.0, Y + 18.0, 0.0), 0.0, MoveMode::Ground); s.actors[0].mv = m; s.actors[0].mv.fall_from = Y + 18.0;
        run(&mut s, 180, |_, _, _| {}); assert!(s.actors[0].mv.grounded); assert_eq!(s.actors[0].health < 100.0, wet, "wet {wet}: {}", s.actors[0].health);
    }
}
