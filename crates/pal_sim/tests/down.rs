//! Down and revive: every way to lose health ends on the ground while a mate stands, and in no other case.
mod common;
mod script;
use common::*;
use pal_core::mode::{MatchMode, TeamPlan, TeamSize};
use pal_core::*;
use pal_sim::*;
use script::Script;
use std::sync::Arc;
use GameEvent as E;

const SECOND: usize = 60;
/// Long enough for the protection after going down to end.
const SAFE_TICKS: usize = 26;

/// Teams of `size` on an empty plain, with the rule switched on: 0 and 1 are the first duo, 2 and 3 the second.
fn teams(size: TeamSize, spots: &[Vec3]) -> Sim {
    in_mode(MatchMode { team: size, build: true }, spots)
}

fn in_mode(mode: MatchMode, spots: &[Vec3]) -> Sim {
    let size = mode.team;
    let r = reg();
    let plan = TeamPlan::new(size, size.people(), spots.len() as u32);
    let cfg = SimConfig { seed: 3, bots: spots.len() as u32 - 1, ground_start: true };
    let mut s = Sim::with_mode(Arc::new(world(&r, false)), &r, &cfg, &plan, mode);
    for (a, p) in s.actors.iter_mut().zip(spots) {
        a.mv = pal_move::MoveState::spawn(*p + Vec3::Y * Y, 0.0, MoveMode::Ground);
        a.mv.grounded = true;
    }
    s.downs = true;
    s.storm.active = false;
    s.events.clear();
    s
}

/// Two duos: 0 and 1 a metre apart, 2 six metres in front of 0, 3 far away.
fn duos() -> Sim {
    teams(TeamSize::Duo, &[vec3(0.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, -6.0), vec3(90.0, 0.0, 0.0)])
}

fn hit(s: &mut Sim, id: ActorId, by: Option<ActorId>, amount: f32) -> bool {
    s.harm(id, by, amount, Vec3::ZERO, by.map(|_| ItemKind::AssaultRifle), true)
}

fn knock_down(s: &mut Sim, id: ActorId, by: Option<ActorId>) {
    assert!(hit(s, id, by, 1000.0));
    assert!(s.actors[id as usize].down.is_some(), "{id} is down");
}

fn is_down(s: &Sim, i: usize) -> bool {
    let a = &s.actors[i];
    assert!(a.down.is_none() || (a.alive && a.health == 0.0 && a.shield == 0.0), "{i}: down means alive, with nothing left");
    a.down.is_some()
}

fn left(s: &Sim, i: usize) -> f32 {
    s.actors[i].down.expect("down").left
}

fn downs(ev: &[E]) -> usize {
    count(ev, |e| matches!(e, E::Down { .. }))
}

fn outs(ev: &[E]) -> usize {
    count(ev, |e| matches!(e, E::Eliminated { .. }))
}

/// 1 holds Use on 0 for this many ticks.
fn help(s: &mut Sim, ticks: usize) -> Vec<E> {
    run(s, ticks, |_, _, i| i[1].use_held = true)
}

/// 2 shoots, strikes or throws until 1, who has one point of health left, is down. Gives back what happened.
fn attack(item: ItemKind, target: Vec3) -> (Sim, Vec<E>) {
    let mut s = duos();
    s.actors[0].mv.pos.x = 60.0; // so that a blast reaches nobody but its target
    s.actors[1].mv.pos = target;
    s.actors[1].health = 1.0;
    s.actors[2].mv.yaw = std::f32::consts::PI;
    if item == ItemKind::Pickaxe {
        s.actors[2].mv.pos.z = -1.4;
    } else {
        arm(&mut s, 2, item);
    }
    let mut ev = vec![];
    for t in 0..8 * SECOND {
        ev.append(&mut run(&mut s, 1, |s, _, i| {
            if item == ItemKind::Grenade {
                look_at(s, 2, vec3(0.0, Y, 0.0), &mut i[2]);
                i[2].fire = (30..60).contains(&t);
            } else {
                aim_at(s, 2, 1, &mut i[2]);
                i[2].fire = t % 30 < 15;
            }
        }));
        if downs(&ev) > 0 {
            break;
        }
    }
    (s, ev)
}

#[test]
fn every_weapon_brings_down_and_not_out() {
    use ItemKind::*;
    for item in [AssaultRifle, PumpShotgun, Sniper, Launcher, Grenade, Pickaxe] {
        let mut target = vec3(0.0, Y, 0.0);
        if item == Grenade {
            // it rolls: first see where it goes off with nobody near, then stand beside that place
            let (_, ev) = attack(item, vec3(-60.0, Y, 0.0));
            let blast = ev.iter().find_map(|e| if let E::Explosion { pos, .. } = e { Some(*pos) } else { None });
            target = blast.expect("it went off").with_y(Y) + Vec3::X * 2.0;
        }
        let (s, ev) = attack(item, target);
        assert!(is_down(&s, 1), "{item:?}: health {}", s.actors[1].health);
        assert_eq!((downs(&ev), outs(&ev)), (1, 0), "{item:?}");
        let by = ev.iter().find_map(|e| if let E::Down { actor: 1, by, item, .. } = e { Some((*by, *item)) } else { None });
        assert_eq!(by, Some((Some(2), Some(item))), "who and with what");
    }
}

#[test]
fn a_fall_and_the_squall_bring_down() {
    let mut s = duos();
    s.actors[0].mv.pos.y += 60.0;
    s.actors[0].mv.fall_from = s.actors[0].mv.pos.y;
    s.actors[0].mv.grounded = false;
    let ev = run(&mut s, 6 * SECOND, |_, _, _| {});
    assert!(is_down(&s, 0) && downs(&ev) == 1 && outs(&ev) == 0, "a fall");

    let mut s = duos();
    s.actors[0].health = 0.5;
    s.storm.active = true;
    s.storm.radius = 5.0;
    s.storm.center = vec2(500.0, 500.0);
    let ev = run(&mut s, 3 * SECOND, |_, _, _| {});
    assert!(downs(&ev) >= 1 && outs(&ev) == 0, "the Squall");
}

#[test]
fn he_falls_without_further_damage() {
    let mut s = duos();
    s.actors[0].mv.pos.y += 60.0;
    s.actors[0].mv.fall_from = s.actors[0].mv.pos.y;
    s.actors[0].mv.grounded = false;
    knock_down(&mut s, 0, Some(2));
    run(&mut s, 5 * SECOND, |_, _, _| {});
    let bled = 100.0 - left(&s, 0);
    assert!(s.actors[0].mv.grounded && bled < 9.0, "landed, {bled} gone");
}

#[test]
fn nothing_hurts_him_for_a_moment_then_hits_count() {
    let mut s = duos();
    knock_down(&mut s, 0, Some(2));
    assert!(!hit(&mut s, 0, Some(2), 50.0));
    run(&mut s, 20, |_, _, _| {});
    assert!(!hit(&mut s, 0, Some(2), 50.0) && left(&s, 0) == 100.0, "still safe after a third of a second");
    run(&mut s, 6, |_, _, _| {});
    let before = left(&s, 0);
    assert!(hit(&mut s, 0, Some(2), 50.0));
    assert!((before - left(&s, 0) - 50.0).abs() < 1e-3);
    assert!(hit(&mut s, 0, Some(2), 60.0));
    assert!(!s.actors[0].alive && s.actors[0].down.is_none());
}

#[test]
fn strength_lasts_sixty_then_forty_then_twenty_seconds() {
    for (before, secs) in [(0, 60.0), (1, 40.0), (2, 20.0), (5, 20.0)] {
        let mut s = duos();
        s.actors[0].downs = before;
        knock_down(&mut s, 0, None);
        let mut ticks = 0;
        while s.actors[0].alive && ticks < 70 * SECOND {
            run(&mut s, 1, |_, _, _| {});
            ticks += 1;
        }
        let took = ticks as f32 * DT - DOWN_SAFE;
        println!("down: time {} lasts {took:.2} s", before + 1);
        assert!((took - secs).abs() < 0.1, "{took} for {secs}");
        assert_eq!(s.actors[2].kills, 0);
    }
}

#[test]
fn a_slide_ends_on_the_ground() {
    let mut s = duos();
    s.actors[1].mv.pos.x = 30.0;
    s.actors[2].mv.pos.x = 60.0;
    run(&mut s, 2 * SECOND, |_, t, i| (i[0].mv, i[0].sprint, i[0].crouch_pressed) = (Vec2::Y, true, t == 100));
    assert!(s.actors[0].mv.slide > 0.0, "he slides");
    knock_down(&mut s, 0, Some(2));
    run(&mut s, SECOND, |_, _, i| (i[0].mv, i[0].sprint, i[0].crouch_pressed) = (Vec2::Y, true, true));
    let a = &s.actors[0];
    assert!(a.mv.slide == 0.0 && a.mv.vel.length() < 1.3, "{} m/s", a.mv.vel.length());
}

#[test]
fn he_crawls_and_can_do_nothing_else() {
    let mut s = duos();
    arm(&mut s, 0, ItemKind::AssaultRifle);
    s.actors[0].res = [100; 3];
    let bag = |s: &Sim| s.actors[0].slots.map(|q| q.map(|q| (q.item, q.count)));
    let slots = bag(&s);
    knock_down(&mut s, 0, None);
    let from = s.actors[0].mv.pos;
    let ev = run(&mut s, 10 * SECOND, |s, t, i| {
        i[0].mv = Vec2::Y;
        i[0].fire = true;
        i[0].jump = t % 20 < 10;
        i[0].sprint = true;
        i[0].drop_pressed = t % 60 == 0;
        i[0].build_piece = (t % 30 == 0).then_some(PieceKind::Wall);
        i[0].select_slot = Some(1);
        assert!(s.actors[0].mv.pos.y < Y + 0.1, "no jumping");
    });
    let speed = s.actors[0].mv.pos.distance(from) / 10.0;
    println!("down: crawls at {speed:.2} m/s");
    assert!((1.0..=1.25).contains(&speed), "{speed}");
    assert_eq!(count(&ev, |e| matches!(e, E::Shot { .. })), 0);
    assert!(s.build.pieces.is_empty());
    assert_eq!(bag(&s), slots, "everything stays with him");
}

#[test]
fn six_seconds_of_use_bring_him_back() {
    let mut s = duos();
    arm(&mut s, 0, ItemKind::Sniper);
    knock_down(&mut s, 0, Some(2));
    run(&mut s, SAFE_TICKS, |_, _, _| {});
    let before = left(&s, 0);
    let mut ev = help(&mut s, 5 * SECOND);
    assert!(is_down(&s, 0));
    assert_eq!(s.reviving(1), Some(0));
    let view = s.down_view(0).expect("down");
    assert!(view.reviver == Some(1) && (0.75..0.9).contains(&view.done), "{view:?}");
    assert!((left(&s, 0) - before).abs() < 0.1, "the points stand still");
    ev.append(&mut help(&mut s, SECOND + 10));
    let a = &s.actors[0];
    assert!(a.stands() && a.health == REVIVE_HEALTH && a.shield == 0.0);
    assert!(a.slots[0].is_some_and(|q| q.item == ItemKind::Sniper));
    assert_eq!(count(&ev, |e| matches!(e, E::ReviveStarted { actor: 0, by: 1 })), 1);
    assert_eq!(count(&ev, |e| matches!(e, E::Revived { actor: 0, by: 1, .. })), 1);
    assert_eq!(count(&ev, |e| matches!(e, E::ReviveStopped { .. })), 0);
    run(&mut s, SECOND, |_, _, _| {});
    assert!(!s.actors[0].mv.crouch && !s.actors[1].mv.crouch, "both stand up");
    knock_down(&mut s, 0, None);
    assert_eq!(s.actors[0].downs, 2);
}

#[test]
fn letting_go_loses_the_progress_and_a_hit_does_not() {
    let mut s = duos();
    knock_down(&mut s, 0, Some(2));
    help(&mut s, 3 * SECOND);
    hit(&mut s, 1, Some(2), 20.0);
    hit(&mut s, 0, Some(2), 20.0);
    help(&mut s, SECOND);
    assert_eq!(s.reviving(1), Some(0), "a hit on either changes nothing");
    assert!((left(&s, 0) - 80.0).abs() < 1.0, "but it counts: {}", left(&s, 0));
    let ev = run(&mut s, 5, |_, _, _| {});
    assert_eq!(count(&ev, |e| matches!(e, E::ReviveStopped { actor: 0 })), 1);
    assert_eq!(s.down_view(0).expect("down").done, 0.0);
    help(&mut s, 5 * SECOND);
    assert!(is_down(&s, 0), "from the beginning again");
    help(&mut s, SECOND + 10);
    assert!(s.actors[0].stands());
}

#[test]
fn shooting_and_distance_end_it() {
    let mut s = duos();
    arm(&mut s, 1, ItemKind::AssaultRifle);
    knock_down(&mut s, 0, None);
    help(&mut s, SECOND);
    run(&mut s, 2, |_, _, i| (i[1].use_held, i[1].fire) = (true, true));
    assert_eq!(s.reviving(1), None, "shooting");
    run(&mut s, 5, |_, _, _| {});
    help(&mut s, SECOND);
    assert_eq!(s.reviving(1), Some(0));
    run(&mut s, 2 * SECOND, |_, _, i| (i[1].use_held, i[1].mv) = (true, Vec2::X));
    assert_eq!(s.reviving(1), None, "walking away");

    let mut s = duos();
    s.actors[1].mv.pos.x = 1.7;
    knock_down(&mut s, 0, None);
    help(&mut s, SECOND);
    assert_eq!(s.reviving(1), None, "too far to begin");
}

#[test]
fn the_helper_goes_to_his_place_and_his_view_stays() {
    let mut s = duos();
    s.actors[1].mv.pos = vec3(1.2, Y, 0.6);
    knock_down(&mut s, 0, None);
    let mut look = InputFrame::default();
    look_at(&s, 1, s.actors[0].center(), &mut look);
    run(&mut s, 2 * SECOND, |_, _, i| (i[1].yaw, i[1].pitch, i[1].use_held) = (look.yaw, look.pitch, true));
    assert_eq!(s.reviving(1), Some(0));
    let chest = s.actors[0].mv.pos + Vec3::NEG_Z * 0.25;
    let away = s.actors[1].mv.pos.distance(chest);
    println!("down: the helper kneels {away:.2} m from the chest");
    assert!((away - KNEEL).abs() < 0.12, "{away}");
    assert_eq!(s.actors[1].mv.yaw, look.yaw);
}

#[test]
fn help_is_offered_wherever_he_looks_but_not_before_what_he_looks_at() {
    use std::f32::consts::{PI, TAU};
    let mate = Interact::Other(UseTarget { owner: UseOwner::Sim, id: 0 });
    let offered = |s: &mut Sim, yaw: f32, pitch: f32| {
        // whoever has no finger on the key looks for something to use every fourth tick
        run(s, 5, |_, _, i| (i[1].yaw, i[1].pitch) = (yaw, pitch));
        s.actors[1].interact
    };
    // the mate lies 1.4 m to the north of him; yaw 0 faces him
    let mut s = duos();
    s.actors[1].mv.pos = vec3(0.0, Y, 1.4);
    knock_down(&mut s, 0, None);
    for step in 0..16 {
        for pitch in [-1.2, -0.4, 0.0, 0.5, 1.2] {
            assert_eq!(offered(&mut s, step as f32 / 16.0 * TAU, pitch), Some(mate), "direction {step}, pitch {pitch}");
        }
    }
    // a gun on the ground on the other side: turned to it he takes it, turned to the mate he helps
    let gun = Stack::new(ItemKind::AssaultRifle, Rarity::Common, 1);
    let id = s.spawn_pickup(gun, vec3(0.0, Y + 0.2, 2.5), Vec3::ZERO);
    run(&mut s, SECOND, |_, _, _| {});
    assert_eq!(offered(&mut s, PI, -0.8), Some(Interact::Pickup(id)), "turned away, the loot comes first");
    assert_eq!(offered(&mut s, 0.0, 0.0), Some(mate), "turned to him, the mate comes first");
}

#[test]
fn he_never_kneels_at_the_legs_and_stays_when_the_other_looks_around() {
    let mut nearest = f32::MAX;
    for step in 0..16 {
        let mut s = duos();
        s.actors[1].mv.pos = Quat::from_rotation_y(step as f32 / 16.0 * std::f32::consts::TAU) * vec3(0.0, 0.0, 1.3) + Vec3::Y * Y;
        knock_down(&mut s, 0, None);
        help(&mut s, 3 * SECOND);
        assert_eq!(s.reviving(1), Some(0), "from direction {step}");
        let place = s.actors[1].mv.pos;
        nearest = nearest.min(place.distance(s.actors[0].mv.pos));
        run(&mut s, 2 * SECOND, |_, t, i| (i[0].yaw, i[1].use_held) = (t as f32 * 0.05, true));
        assert_eq!(s.reviving(1), Some(0));
        assert!(s.actors[1].mv.pos.distance(place) < 0.05, "he stays where he kneels");
    }
    println!("down: from all sides the helper kneels at least {nearest:.2} m from the other's own place");
    assert!(nearest > 0.68, "{nearest}");
}

#[test]
fn hit_shapes_lie_and_rise_over_the_last_quarter() {
    let mut s = duos();
    knock_down(&mut s, 0, None);
    run(&mut s, SAFE_TICKS, |_, _, _| {});
    let head = |s: &Sim| hit_shapes(&s.actors[0]).head.y - Y;
    assert!((head(&s) - 0.45).abs() < 0.03);
    help(&mut s, 4 * SECOND);
    assert!((head(&s) - 0.45).abs() < 0.03, "still lying at two thirds");
    help(&mut s, SECOND + 45);
    let high = head(&s);
    assert!(high > 0.7, "rising: {high}");
    // from there to standing upright his head goes no faster than that of somebody who gets up from a crouch
    let fastest = |s: &mut Sim, who: usize, ticks: usize, f: &dyn Fn(&mut InputFrame)| {
        let mut most = 0.0f32;
        for _ in 0..ticks {
            let before = hit_shapes(&s.actors[who]).head;
            run(s, 1, |_, _, i| f(&mut i[1]));
            most = most.max(hit_shapes(&s.actors[who]).head.distance(before));
        }
        most
    };
    let rising = fastest(&mut s, 0, SECOND, &|i| i.use_held = true);
    assert!(s.actors[0].stands() && head(&s) > 1.4, "{}", head(&s));
    fastest(&mut s, 1, 1, &|i| i.crouch_pressed = true);
    fastest(&mut s, 1, SECOND, &|_| {});
    assert!(s.actors[1].mv.crouch);
    fastest(&mut s, 1, 1, &|i| i.crouch_pressed = true);
    let ordinary = fastest(&mut s, 1, SECOND, &|_| {});
    assert!(!s.actors[1].mv.crouch);
    println!("down: standing up his head moves {rising:.3} m in a tick at most, out of an ordinary crouch {ordinary:.3} m");
    assert!(rising < ordinary * 1.25, "{rising} {ordinary}");
}

#[test]
fn the_helper_goes_down_himself() {
    let mut s = teams(TeamSize::Trio, &[Vec3::ZERO, Vec3::X, vec3(40.0, 0.0, 0.0), vec3(90.0, 0.0, 0.0)]);
    knock_down(&mut s, 0, None);
    help(&mut s, SECOND);
    assert_eq!(s.reviving(1), Some(0));
    knock_down(&mut s, 1, Some(3));
    assert!(s.reviving(1).is_none() && is_down(&s, 0) && s.actors[0].down.is_some_and(|d| d.helped == 0.0));
    let ev = {
        hit(&mut s, 2, Some(3), 1000.0);
        std::mem::take(&mut s.events)
    };
    assert_eq!(outs(&ev), 3, "the last one standing falls: all three are out");
    assert!(s.actors[..3].iter().all(|a| !a.alive && a.down.is_none() && a.place == s.actors[0].place));
}

#[test]
fn the_last_team_wins_with_everybody_in_it() {
    let mut s = duos();
    knock_down(&mut s, 0, Some(2));
    hit(&mut s, 2, Some(1), 1000.0);
    hit(&mut s, 3, Some(1), 1000.0);
    assert_eq!(s.phase, Phase::Over);
    assert!(s.actors[0].alive && s.actors[0].place == 1 && s.actors[1].place == 1);
    run(&mut s, 70 * SECOND, |_, _, _| {});
    assert!(s.actors[0].alive, "nobody bleeds out after the end");
}

/// Else he would lie in the winners' picture. Whoever is out stays out, and the losers get nothing of it.
#[test]
fn winners_on_the_ground_get_up_at_the_end() {
    let spots: Vec<Vec3> = (0..6).map(|k| vec3(k as f32 * 30.0, 0.0, 0.0)).collect();
    let mut s = teams(TeamSize::Trio, &spots);
    knock_down(&mut s, 0, Some(3));
    knock_down(&mut s, 1, Some(3));
    run(&mut s, SAFE_TICKS, |_, _, _| {});
    hit(&mut s, 1, Some(3), 200.0);
    assert!(is_down(&s, 0) && !s.actors[1].alive && s.phase == Phase::Playing);
    for id in 3..6 {
        hit(&mut s, id, Some(2), 1000.0);
    }
    assert_eq!((s.phase, s.winner.is_some()), (Phase::Over, true));
    assert!(s.actors[0].stands() && s.actors[0].health == REVIVE_HEALTH && s.down_view(0).is_none());
    assert!(!s.actors[1].alive && s.actors[3..].iter().all(|a| !a.alive && a.down.is_none()));
    run(&mut s, 2 * SECOND, |_, _, _| {});
    assert!(s.actors[0].stands() && !s.actors[0].mv.auto_crouch, "on his feet, not on his knees");

    // won in the middle of helping: the helper gets up as well
    let mut s = duos();
    knock_down(&mut s, 0, Some(2));
    help(&mut s, SECOND);
    assert_eq!(s.reviving(1), Some(0));
    for id in 2..4 {
        hit(&mut s, id, Some(1), 1000.0);
    }
    assert!(s.phase == Phase::Over && s.reviving(1).is_none() && s.actors[..2].iter().all(|a| a.stands()));
    run(&mut s, 2 * SECOND, |_, _, _| {});
    assert!(s.actors[..2].iter().all(|a| !a.mv.auto_crouch));
}

#[test]
fn the_elimination_belongs_to_whoever_brought_him_down() {
    let mut s = teams(TeamSize::Duo, &[Vec3::ZERO, Vec3::X, vec3(0.0, 0.0, -6.0), vec3(90.0, 0.0, 0.0), vec3(95.0, 0.0, 0.0), vec3(99.0, 0.0, 0.0)]);
    knock_down(&mut s, 0, Some(2));
    assert_eq!(s.actors[2].kills, 0, "not yet");
    run(&mut s, SAFE_TICKS, |_, _, _| {});
    hit(&mut s, 0, Some(4), 200.0);
    assert_eq!((s.actors[2].kills, s.actors[4].kills), (1, 0));

    let mut s = duos();
    knock_down(&mut s, 0, None);
    run(&mut s, SAFE_TICKS, |_, _, _| {});
    hit(&mut s, 0, Some(2), 200.0);
    assert_eq!(s.actors[2].kills, 1, "after a fall it is the one who finishes");
}

#[test]
fn off_and_solo_know_nobody_down() {
    let mut s = duos();
    s.downs = false;
    hit(&mut s, 0, Some(2), 1000.0);
    assert!(!s.actors[0].alive && s.actors[1].alive);
    let mut s = arena(&[Vec3::ZERO, Vec3::X, vec3(20.0, 0.0, 0.0)]);
    s.downs = true;
    hit(&mut s, 0, Some(2), 1000.0);
    assert!(!s.actors[0].alive && s.actors[0].downs == 0);
}

#[test]
fn without_building_he_has_no_buffer_while_down() {
    let spots = [vec3(0.0, 0.0, 0.0), vec3(1.0, 0.0, 0.0), vec3(0.0, 0.0, -6.0), vec3(90.0, 0.0, 0.0)];
    let mut s = in_mode(MatchMode { team: TeamSize::Duo, build: false }, &spots);
    assert_eq!(s.actors[0].buffer, BUFFER);
    knock_down(&mut s, 0, Some(2));
    run(&mut s, 15 * SECOND, |_, _, _| {});
    assert!(is_down(&s, 0) && s.actors[0].buffer == 0.0, "{}", s.actors[0].buffer);
    let before = left(&s, 0);
    hit(&mut s, 0, Some(2), 10.0);
    assert!((before - left(&s, 0) - 10.0).abs() < 1e-3, "the hit counts in full");
    help(&mut s, 7 * SECOND);
    assert!(s.actors[0].stands());
    run(&mut s, 15 * SECOND, |_, _, _| {});
    assert_eq!(s.actors[0].buffer, BUFFER, "on his feet it comes back");
}

/// What must hold after every single tick.
fn check(s: &Sim, seed: u64) {
    for (i, a) in s.actors.iter().enumerate() {
        if a.down.is_none() {
            continue;
        }
        assert!(a.alive && a.health == 0.0, "seed {seed} tick {}: {i} is down with health", s.tick);
        let mate = s.actors.iter().any(|b| b.stands() && s.mates(a.id, b.id));
        assert!(mate, "seed {seed} tick {}: {i} is down and nobody of his team stands", s.tick);
    }
    let helped = s.actors.iter().filter_map(|a| a.helps.map(|h| (a, h)));
    for (a, h) in helped {
        assert!(a.stands() && s.actors[h.mate as usize].down.is_some(), "seed {seed}: {} helps nobody", a.id);
    }
}

/// One whole match of scripted players with extra blows out of nowhere. Gives back downs, revivals and outs.
fn fuzz(seed: u64) -> [usize; 3] {
    let size = [TeamSize::Duo, TeamSize::Trio, TeamSize::Squad][seed as usize % 3];
    let mut r = math::Rng::new(seed + 700);
    let spots: Vec<Vec3> = (0..24).map(|_| r.in_disc() * 60.0).map(|p| vec3(p.x, 0.0, p.y)).collect();
    let mut s = teams(size, &spots);
    for i in 0..s.actors.len() {
        arm(&mut s, i, *r.pick(&[ItemKind::AssaultRifle, ItemKind::PumpShotgun, ItemKind::Smg]));
    }
    let mut script = Script::new(s.actors.len(), seed);
    let mut inputs = idle(&s);
    let mut sum = [0; 3];
    for _ in 0..12 * 60 * SECOND {
        script.think(&s, &mut inputs);
        for (i, inp) in inputs.iter_mut().enumerate() {
            let a = &s.actors[i];
            // even numbers look after their mates: they go there, look at him and hold the key, and sometimes let go
            let fallen = s.actors.iter().position(|m| m.down.is_some() && s.mates(a.id, m.id) && m.mv.pos.distance(a.mv.pos) < 40.0);
            let Some(m) = fallen.filter(|_| i % 2 == 0 && a.stands()) else { continue };
            let close = a.mv.pos.distance(s.actors[m].mv.pos) < 1.2;
            *inp = InputFrame { use_held: close && !r.chance(0.002), sprint: !close, mv: if close { Vec2::ZERO } else { Vec2::Y }, ..Default::default() };
            look_at(&s, i, s.actors[m].center(), inp);
        }
        if r.chance(0.01) {
            let (i, by) = (r.below(24) as ActorId, r.below(24) as ActorId);
            let d = r.range(10.0, 150.0);
            s.harm(i, r.chance(0.5).then_some(by), d, Vec3::ZERO, None, r.chance(0.5));
        }
        s.step(&inputs);
        for e in std::mem::take(&mut s.events) {
            match e {
                E::Down { .. } => sum[0] += 1,
                E::Revived { .. } => sum[1] += 1,
                E::Eliminated { .. } => sum[2] += 1,
                _ => {}
            }
        }
        check(&s, seed);
        if s.phase == Phase::Over {
            let teams: Vec<_> = s.actors.iter().filter(|a| a.alive).map(|a| a.place).collect();
            assert!(teams.iter().all(|p| *p == 1), "seed {seed}: places of the living {teams:?}");
            return sum;
        }
    }
    panic!("seed {seed}: no end, {} alive", s.alive());
}

#[test]
fn two_hundred_matches_leave_no_team_between_in_and_out() {
    let next = std::sync::atomic::AtomicU64::new(0);
    let total = std::sync::Mutex::new([0usize; 3]);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| loop {
                let seed = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if seed >= 200 {
                    return;
                }
                let sum = fuzz(seed);
                let mut t = total.lock().expect("no other match failed");
                for (a, b) in t.iter_mut().zip(sum) {
                    *a += b;
                }
            });
        }
    });
    let [down, up, out] = *total.lock().expect("no match failed");
    println!("down: 200 matches, {down} times down, {up} helped up, {out} out");
    assert!(down > 1000 && up > 50, "the rule was really used");
}

/// Everything that decides a match, once a second. Floats print exactly, so equal text is equal bits.
fn solo(seed: u64, downs: bool) -> Vec<String> {
    let mut r = math::Rng::new(seed + 40);
    let spots: Vec<Vec3> = (0..20).map(|_| r.in_disc() * 250.0).map(|p| vec3(p.x, 0.0, p.y)).collect();
    let mut s = arena(&spots);
    s.downs = downs;
    for i in 0..s.actors.len() {
        arm(&mut s, i, ItemKind::AssaultRifle);
    }
    let mut script = Script::new(s.actors.len(), seed);
    let mut inputs = idle(&s);
    let mut seen = vec![];
    for t in 0..180 * SECOND {
        script.think(&s, &mut inputs);
        s.step(&inputs);
        let events = std::mem::take(&mut s.events);
        if t % SECOND == 0 || s.phase == Phase::Over {
            let all: Vec<_> = s.actors.iter().map(|a| (a.mv.pos, a.mv.vel, a.mv.yaw, a.health, a.shield, a.alive, a.place, a.kills, a.ammo)).collect();
            seen.push(format!("{all:?} {events:?}"));
        }
        if s.phase == Phase::Over {
            break;
        }
    }
    seen
}

#[test]
fn solo_does_not_notice_the_switch() {
    let mut seconds = 0;
    for seed in 0..20 {
        let (off, on) = (solo(seed, false), solo(seed, true));
        seconds += off.len();
        assert!(off == on, "seed {seed} differs");
    }
    println!("down: 20 solo matches of {} s on average, the same with the switch on", seconds / 20);
    assert!(seconds > 20 * 30, "matches long enough to notice something: {seconds} s");
}

/// The word and the list decide mode by mode, and alone nobody goes down whatever they say.
#[test]
fn every_mode_follows_the_switch() {
    let r = reg();
    for team in [TeamSize::Solo, TeamSize::Duo, TeamSize::Trio, TeamSize::Squad] {
        for build in [true, false] {
            let mode = MatchMode { team, build };
            let plan = TeamPlan::new(team, team.people(), 8);
            let cfg = SimConfig { seed: 3, bots: 7, ground_start: true };
            let s = Sim::with_mode(Arc::new(world(&r, false)), &r, &cfg, &plan, mode);
            let listed = DOWNS_ON.contains(&(team, build));
            assert_eq!(s.downs, DOWNS && listed && team != TeamSize::Solo, "{mode:?}");
        }
    }
}
