//! A second copy of the match that only gets states: its machines stand where the server's do, and nothing decides there.
mod common;
use common::*;
use pal_living::movers::*;
use LivingEvent as L;

static DRIVE: Spec = Spec { keep: None, mesh: "clutter/tractor", what: MoverKind::Harvester, way: Way::Ring { centre: Vec2::ZERO, radii: Vec2::new(20.0, 14.0), turn: 1.0 }, speed: 1.15, ahead: 6.0, start: Start::Always, parts: &[] };
static GATE: Spec = Spec { keep: None, mesh: "kit/suburb/wall", what: MoverKind::Drum, way: Way::Hinge { pivot: Vec3::new(-2.5, 0.0, 0.0), axis: Vec3::Y, stops: &[0.0, 1.5] }, speed: 0.2, ahead: 0.0, start: Start::Use { at: Vec3::new(-3.2, 1.2, 0.8), title: "Gate", verb: "Turn" }, parts: &[] };
fn copy(spots: &[Vec3]) -> Set { let mut w = world(vec![obj("clutter/tractor", vec3(20.0, 0.0, 0.0), 0.0), obj("kit/suburb/wall", vec3(-60.0, 0.0, 0.0), 0.0)]); for o in &mut w.objects { o.harvest = None } let mut t = set(w, spots); t.l.movers = Movers::new(&t.s, reg(), &[DRIVE, GATE]); t }

/// The place follows from state and tick, without the ticks between; starts and ends softly and arrives exactly.
#[test] fn place_is_a_rule() {
    let t = copy(&[Vec3::ZERO]); let g = &t.l.movers.all[1]; let s = MoverState { doing: Doing::Drives, at: 0.0, since: 100, stop: 1, gone: false }; assert_eq!(g.place(&s, 40).0, 0.0); assert_eq!(g.place(&s, 100).0, 0.0); let (mut last, mut end) = (0.0, 0);
    for k in 100..1200u64 { let (at, v) = g.place(&s, k); assert!(at >= last && at - last <= 0.2 * DT + 1e-5 && (0.0..=0.2001).contains(&v)); if at == 1.5 && end == 0 { end = k } last = at } assert_eq!(last, 1.5); assert!((400..700).contains(&(end - 100)), "{end}"); assert_eq!(g.place(&s, 1_000_000), (1.5, 0.0));
    // back again, and from the middle of the way
    let s = MoverState { at: 0.7, stop: 0, ..s }; assert!(g.place(&s, 200).0 < 0.7); assert_eq!(g.place(&s, 5000).0, 0.0); let d = &t.l.movers.all[0]; let s = MoverState { stop: 0, at: 5.0, ..s }; let x = d.place(&s, 100 + 3600).0; assert!((x - (5.0 + 1.15 * (60.0 - 0.625))).abs() < 0.01, "{x}");
}
#[test] fn a_copy_that_only_gets_states_is_in_the_same_place() {
    let spots = [vec3(0.0, 0.0, 60.0), vec3(8.0, 0.0, 60.0)]; let (mut a, mut b) = (copy(&spots), copy(&spots)); let (mut sent, mut told) = (0, vec![MoverState::default(); 2]); let mut far = 0.0f32;
    for k in 0..3000u32 {
        // somebody walks in front of it for a while, and somebody pulls the lever
        if k == 700 { let p = a.l.movers.all[0].now; a.s.actors[1].mv.pos = p.pos + p.rot * vec3(0.0, 0.0, -5.0) } if k == 1200 { a.s.actors[1].mv.pos = vec3(8.0, Y, 60.0) } if k == 300 || k == 1500 { let mut m = std::mem::replace(&mut a.l.movers, Movers::new(&a.s, reg(), &[])); let o = m.all[1].object; m.pull(&mut a.s, 0, o); a.l.movers = m }
        a.wait(1); b.s.tick = a.s.tick - 1;
        // the news is a fifth of a second old, and only what changed is sent
        if k % 12 == 0 { for m in 0..2 { let s = a.l.movers.all[m].state(); if s != told[m] { told[m] = s; sent += 1; b.l.movers.set_state(&mut b.s, m, s) } } }
        b.l.movers.go_on(&mut b.s); if k % 12 == 11 && (0..2).all(|m| a.l.movers.all[m].state() == told[m]) { for m in 0..2 { far = far.max(a.l.movers.all[m].now.pos.distance(b.l.movers.all[m].now.pos)); } }
    }
    println!("{sent} states in 50 s, {far:.4} m apart at most when the news is there"); assert!(sent >= 6 && sent < 20, "{sent}"); assert!(far < 1e-3, "{far}"); assert!(b.s.events.iter().all(|e| !matches!(e, GameEvent::Living(L::MoverStart { .. } | L::MoverHold { .. } | L::MoverRest { .. }))), "the copy tells nothing by itself");
    assert_eq!(a.count(|e| matches!(e, L::MoverHold { .. })) > 0, true); let p = b.l.movers.all[0].now.pos; assert!(b.s.phys.raycast(p + Vec3::Y * 6.0, Vec3::NEG_Y, 5.5, |_| false).is_some_and(|h| h.owner == Owner::Object(0)), "colliders came along");
}
/// Joining in the middle: whoever stands on it is put along, and the floor of a tick played again is the same as the first time.
#[test] fn riders_and_the_floor_of_a_past_tick() {
    let mut a = copy(&[vec3(0.0, 0.0, 60.0)]); a.wait(300); let n = a.l.movers.all[0].now; let at = |z: f32| a.s.phys.raycast(n.pos + n.rot * vec3(0.0, 6.0, z), Vec3::NEG_Y, 5.9, |_| false).map_or(Vec3::ZERO, |h| h.pos); let top = (0..40).map(|k| -1.9 + k as f32 * 0.08).find(|z| at(*z).y > Y + 0.5 && [-0.25, 0.25].iter().all(|d| (at(z + d).y - at(*z).y).abs() < 0.02)).map(at).expect("no flat place");
    a.s.actors[0].mv = pal_move::MoveState::spawn(top, 0.0, MoveMode::Ground); a.s.actors[0].mv.grounded = true; let i = a.idle(); a.l.before(&mut a.s, &i); let tick = a.s.tick; let mut seen = None; a.l.movers.rides(&a.s, |_, _, by, turn| seen = Some((by, turn))); let (by, turn) = seen.expect("nobody rides"); let (y, u) = a.l.movers.floor(&a.s, &a.s.actors[0], tick).expect("no floor"); assert!(by.distance(y) < 2e-3 && (turn - u).abs() < 2e-3, "{by} {y} {turn} {u}");
    let on = |t: &Set| { let n = t.l.movers.all[0].now; n.rot.inverse() * (t.pos(0) - n.pos) }; let from = on(&a); let s = a.l.movers.all[0].state(); a.l.movers.set_state(&mut a.s, 0, MoverState { at: s.at + 4.0, ..s }); let to = on(&a); println!("on it {from:.4} -> {to:.4}, state {s:?}, tick {}, it went {:.3} m", a.s.tick, a.l.movers.all[0].now.pos.distance(n.pos)); assert!(to.distance(from) < 1e-3, "he went along {from} {to}");
}
