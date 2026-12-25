//! Bo is down and Ada helps him up: both screens show the same.
mod two;
use glam::*;
use pal_core::*;
use two::Two;

/// Two mates beside each other, and Ada's view of Bo.
fn mates() -> (Two, f32) {
    let mut two = Two::mates(|r| r.host.sim.actors[0].mv.pos);
    for sim in [&mut two.room.host.sim, &mut two.ada.sim, &mut two.bo.sim] { sim.downs = true }
    // the two rivals far away, or they shoot
    let far = two.room.host.cars.cars.iter().map(|c| c.body.pos).max_by(|a, b| a.distance(two.at()).total_cmp(&b.distance(two.at()))).unwrap();
    for k in (0..4).filter(|k| *k != two.a && *k != two.b) { two.room.host.sim.actors[k].mv = pal_move::MoveState::spawn(far + vec3(k as f32 * 3.0, 2.0, 4.0), 0.0, MoveMode::Ground) }
    let there = two.at() + vec3(1.2, 0.0, 0.0);
    two.room.host.sim.actors[two.a].mv = pal_move::MoveState::spawn(there, 0.0, MoveMode::Ground);
    two.run(60, |_, _| InputFrame::default());
    let yaw = towards_him(&two);
    (two, yaw)
}
/// Where Ada looks to see Bo.
fn towards_him(two: &Two) -> f32 {
    let d = two.at() - two.room.host.sim.actors[two.a].mv.pos;
    (-d.x).atan2(-d.z)
}
fn bring_down(two: &mut Two) {
    let rival = (0..4).find(|k| *k != two.a && *k != two.b).unwrap() as u32;
    let (who, at) = (two.b as u32, two.at());
    assert!(two.room.host.sim.harm(who, Some(rival), 500.0, at, Some(ItemKind::AssaultRifle), false));
}

#[test]
fn a_mate_helps_him_up() {
    let (mut two, yaw) = mates();
    let him = two.bo_there();
    bring_down(&mut two);
    let look = InputFrame { yaw, ..Default::default() };
    two.both(150, |_, _| [look, InputFrame::default()]);
    assert!(two.bo.sim.actors[0].alive && two.bo.sim.actors[0].down.is_some(), "Bo sees that he is down");
    assert!(two.ada.sim.actors[him as usize].down.is_some(), "Ada sees that he is down");
    assert_eq!(two.count(|e| matches!(e, GameEvent::Down { .. })), [1, 1]);
    assert_eq!(two.ada.sim.actors[0].offer.as_ref().map(|o| o.verb), Some("Help up"), "on Ada's screen");
    // two seconds, then she lets go
    let before = two.ada.client.stats.jumps;
    two.both(120, |_, t| [InputFrame { use_pressed: t == 0, use_held: true, ..look }, InputFrame::default()]);
    assert_eq!(two.room.host.sim.reviving(two.a as u32), Some(two.b as u32), "server");
    assert_eq!(two.ada.sim.reviving(0), Some(him), "Ada");
    let down = two.bo.sim.actors[0].down.unwrap();
    println!("after two seconds: helped {:.2} on Bo's screen, strength {:.0}", down.helped, down.left);
    assert!(down.helped > 0.1);
    two.both(60, |_, _| [look, InputFrame::default()]);
    assert!(two.room.host.sim.reviving(two.a as u32).is_none() && two.bo.sim.actors[0].down.unwrap().helped == 0.0, "she let go");
    // and once more, to the end; she has moved to his side meanwhile
    let look = InputFrame { yaw: towards_him(&two), ..Default::default() };
    two.both(20, |_, _| [look, InputFrame::default()]);
    two.both(30, |_, t| [InputFrame { use_pressed: t == 0, use_held: true, ..look }, InputFrame::default()]);
    let ada = &two.room.host.sim.actors[two.a];
    println!("again: helps {:?}, offer {:?}, {:.2} m from him, could {:?}", ada.helps.map(|h| h.t), ada.offer.as_ref().map(|o| o.verb), ada.mv.pos.distance(two.at()), ada.interact);
    two.both(470, |_, t| [InputFrame { use_pressed: false && t == 0, use_held: true, ..look }, InputFrame::default()]);
    let bodies = [&two.room.host.sim.actors[two.b], &two.ada.sim.actors[him as usize], &two.bo.sim.actors[0]];
    println!("up again with health {:?}, down {:?}", bodies.map(|a| a.health), bodies.map(|a| a.down.map(|d| (d.left, d.helped))));
    println!("Ada put right {} times: {:?}", two.ada.client.stats.jumps - before, two.ada.client.stats.log);
    assert!(bodies.iter().all(|a| a.alive && a.down.is_none()));
    assert!(bodies[0].health > 1.0 && bodies.iter().all(|a| (a.health - bodies[0].health).abs() < 1.0));
    assert_eq!(two.count(|e| matches!(e, GameEvent::Revived { .. })), [1, 1]);
}

#[test]
fn he_crawls_and_runs_out_of_strength() {
    let (mut two, _) = mates();
    bring_down(&mut two);
    let (before, from) = (two.bo.client.stats.jumps, two.at());
    two.run(240, |_, _| InputFrame { mv: Vec2::Y, yaw: 0.5, jump: true, ..Default::default() });
    let way = two.at().distance(from);
    println!("crawled {way:.1} m, his copy {:.2} m off", two.bo.sim.actors[0].mv.pos.distance(two.at()));
    let n = two.corrections(before);
    assert!(way > 0.5 && n <= 1);
    // nobody comes
    two.run(60 * 100, |_, _| InputFrame::default());
    assert!(!two.room.host.sim.actors[two.b].alive && !two.bo.sim.actors[0].alive);
    let him = two.bo_there();
    let out = |mac: &two::Mac, who: u32| mac.heard.iter().filter(|e| matches!(e, GameEvent::Eliminated { actor, .. } if *actor == who)).count();
    assert_eq!([out(&two.ada, him), out(&two.bo, 0)], [1, 1]);
    let bodies = [&two.room.host.sim.actors[two.b], &two.ada.sim.actors[him as usize], &two.bo.sim.actors[0]];
    assert!(bodies.iter().all(|a| !a.alive && a.down.is_none()), "out, no longer down, on every screen");
}
