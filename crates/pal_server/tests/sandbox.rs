//! Bo uses something of the sandbox, Ada watches: a cargo line, the grappler, a Launch Pad, a fuel stop. All three machines must agree.
mod two;
use glam::*;
use pal_core::{sandbox::SandboxEvent, *};
use pal_sandbox::launch::Spring;
use pal_sim::Stack;
use two::Two;

#[test]
fn a_cargo_line_carries_him_on_every_machine() {
    let mut two = Two::new(|r| r.host.line_on_foot().expect("a line to reach on foot").0 + Vec3::Y * 0.3);
    let down = two.room.host.line_on_foot().expect("the same line").1;
    let yaw = (-down.x).atan2(-down.z);
    two.run(20, |_, _| InputFrame { yaw, ..Default::default() });
    assert_eq!(two.bo.sim.actors[0].offer.expect("his screen offers the line").title, "Cargo line");
    let before = two.bo.client.stats.jumps;
    two.run(60, |_, t| InputFrame { yaw, use_pressed: t == 0, ..Default::default() });
    let ride = two.room.host.sandbox.ride(two.b as u32).expect("he rides");
    assert!(ride.speed > 2.0, "{} m/s", ride.speed);
    assert!(two.bo.sandbox.ride(0).is_some() && two.ada.sandbox.ride(two.bo_there()).is_some(), "both see it");
    let off = two.ada.sim.actors[two.bo_there() as usize].mv.pos.distance(two.at());
    assert!(off < 3.0, "Ada sees him {off} m from where he is");
    two.run(60, |_, t| InputFrame { yaw, jump_pressed: t == 5, jump: t == 5, ..Default::default() });
    assert!(two.bo.sandbox.ride(0).is_none() && two.ada.sandbox.ride(two.bo_there()).is_none(), "off again");
    assert!(two.corrections(before) <= 1);
    assert_eq!(two.count(|e| matches!(e, GameEvent::Sandbox(SandboxEvent::LineAttach { .. }))), [1, 1]);
    assert_eq!(two.count(|e| matches!(e, GameEvent::Sandbox(SandboxEvent::LineRelease { .. }))), [1, 1]);
    two.agree();
}

#[test]
fn the_grappler_pulls_him_on_every_machine() {
    let mut two = Two::new(|r| r.host.sim.chests.iter().find(|c| !c.ammo).map(|c| c.pos + vec3(0.0, 0.5, 2.0)).expect("a town"));
    two.room.host.sim.actors[two.b].slots[0] = Some(Stack { mag: 6, ..Stack::new(ItemKind::Grappler, Rarity::Rare, 1) });
    two.run(60, |_, t| InputFrame { select_slot: (t == 10).then_some(1), ..Default::default() });
    let from = two.at();
    // something far enough to be worth it
    let far = |&(yaw, pitch): &(f32, f32)| pal_sandbox::Sandbox::bite(&two.bo.sim, &two.bo.sim.actors[0], yaw, pitch).is_some_and(|(p, _)| p.distance(from) > 14.0 && p.y > from.y + 1.5);
    let (yaw, pitch) = (0..400).map(|k| ((k % 40) as f32 * 0.157 - 3.1, (k / 40) as f32 * 0.09)).find(far).expect("something to bite");
    let before = two.bo.client.stats.jumps;
    let mut hung = [false; 3];
    for t in 0..150 {
        two.run(1, |_, _| InputFrame { yaw, pitch, fire: t == 5, fire_pressed: t == 5, ..Default::default() });
        hung[0] |= two.room.host.sandbox.hooked(two.b as u32).is_some();
        hung[1] |= two.bo.sandbox.hooked(0).is_some();
        hung[2] |= two.ada.sandbox.hooked(two.bo_there()).is_some();
    }
    assert_eq!(hung, [true; 3], "the server, Bo and Ada");
    let went = two.at().distance(from);
    println!("pulled {went:.1} m");
    assert!(two.corrections(before) <= 1 && went > 6.0);
    assert_eq!(two.count(|e| matches!(e, GameEvent::Sandbox(SandboxEvent::HookShot { .. }))), [1, 1]);
    assert_eq!(two.count(|e| matches!(e, GameEvent::Sandbox(SandboxEvent::HookBite { .. }))), [1, 1]);
    two.agree();
}

#[test]
fn a_launch_pad_throws_him_on_every_machine() {
    let mut two = Two::new(|r| r.host.sandbox.springs.list.first().map(|d| d.pos).expect("a trampoline or a blowhole") + vec3(5.0, 0.6, 5.0));
    two.room.host.sim.actors[two.b].slots[0] = Some(Stack::new(ItemKind::LaunchPad, Rarity::Rare, 1));
    two.run(60, |_, t| InputFrame { select_slot: (t == 10).then_some(1), ..Default::default() });
    let fits = |yaw: &f32| two.bo.sandbox.pad_spot(&two.bo.sim, &two.bo.sim.actors[0], *yaw, -0.7).2;
    let yaw = (0..32).map(|k| k as f32 * 0.196 - 3.1).find(fits).expect("flat ground on some side");
    two.run(60, |_, t| InputFrame { yaw, pitch: -0.7, fire: t == 5, fire_pressed: t == 5, ..Default::default() });
    let pad = |sb: &pal_sandbox::Sandbox| sb.springs.list.iter().find(|d| !d.dead && d.kind == Spring::Pad).map(|d| d.pos);
    let at = pad(&two.room.host.sandbox).expect("it lies there");
    for sb in [&two.bo.sandbox, &two.ada.sandbox] { assert!(pad(sb).is_some_and(|p| p.distance(at) < 0.05), "on both screens") }
    let before = two.bo.client.stats.jumps;
    let mut top = 0.0f32;
    for _ in 0..150 {
        two.run(1, |two, _| {
            let to = at - two.bo.sim.actors[0].mv.pos;
            InputFrame { yaw: (-to.x).atan2(-to.z), mv: vec2(0.0, 1.0), ..Default::default() }
        });
        top = top.max(two.at().y - at.y);
    }
    println!("{top:.1} m up");
    assert!(two.corrections(before) <= 1 && top > 5.0);
    let thrown = two.count(|e| matches!(e, GameEvent::Sandbox(SandboxEvent::Launched { .. })));
    assert!(thrown[0] == thrown[1] && thrown[0] > 0, "{thrown:?}");
    two.agree();
}

/// Also: no machine knows of a buried cache before somebody stands near it.
#[test]
fn a_fuel_stop_goes_up_on_every_machine() {
    let mut two = Two::new(|r| r.host.sandbox.fuel.tanks[0].pos + vec3(30.0, 1.0, 0.0));
    let host = &mut two.room.host;
    let at = host.sandbox.fuel.tanks[0].mid();
    host.sandbox.fuel.damage(&mut host.sim, 0, None, 90.0, at, Vec3::X);
    two.run(600, |_, _| InputFrame::default());
    for sb in [&two.room.host.sandbox, &two.bo.sandbox, &two.ada.sandbox] { assert!(sb.fuel.tanks[0].dead, "gone everywhere") }
    assert_eq!(two.count(|e| matches!(e, GameEvent::Sandbox(SandboxEvent::FuelBlast { tank: 0, .. }))), [1, 1]);
    two.agree();
    let all = &two.room.host.sandbox.caches.list;
    let near = all.iter().filter(|c| c.pos.distance(two.at()) < 130.0).count();
    let known = two.bo.sandbox.caches.list.iter().filter(|c| c.pos != Vec3::ZERO).count();
    println!("caches known {known}, near {near}, in all {}", all.len());
    assert!(all.len() > near && known <= near);
}
