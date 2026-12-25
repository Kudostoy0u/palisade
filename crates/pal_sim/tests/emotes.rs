//! Gestures in a match: they begin, they end in the very tick of whatever ends them, and pairs find each other.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;

const FAR: Vec3 = Vec3::new(0.0, 0.0, 300.0);

fn performs(s: &Sim, i: usize) -> Option<Emote> {
    s.actors[i].gesture.now.map(|p| p.pose.emote)
}

/// Two people, the first one 60 ticks into this gesture.
fn performing(emote: Emote) -> Sim {
    let mut s = arena(&[Vec3::ZERO, FAR]);
    arm(&mut s, 0, ItemKind::AssaultRifle);
    s.phase = Phase::Playing;
    run(&mut s, 60, |_, _, _| {});
    run(&mut s, 60, |_, t, i| i[0].emote = (t == 0).then_some(emote));
    assert_eq!(performs(&s, 0), Some(emote));
    s
}

#[test]
fn it_begins_runs_and_is_over() {
    for emote in Emote::ALL {
        let mut s = arena(&[Vec3::ZERO, FAR]);
        run(&mut s, 60, |_, _, _| {});
        let ev = run(&mut s, 1, |_, _, i| i[0].emote = Some(emote));
        assert_eq!(performs(&s, 0).is_some(), emote.ready(), "{emote:?}");
        if !emote.ready() {
            assert!(!ev.iter().any(|e| matches!(e, GameEvent::EmoteStart { .. })));
            continue;
        }
        assert!(matches!(ev.iter().find(|e| matches!(e, GameEvent::EmoteStart { .. })), Some(GameEvent::EmoteStart { actor: 0, .. })));
        assert_eq!(s.anim_input(0).emote.map(|p| (p.emote, p.t)), Some((emote, 0.0)), "the first picture is second 0");
        let def = emote.def();
        let ticks = ((def.enter + def.seconds) * 60.0) as usize;
        let from = s.actors[0].mv.pos;
        let ev = run(&mut s, ticks + 2, |_, _, _| {});
        let ends = ev.iter().filter(|e| matches!(e, GameEvent::EmoteStop { actor: 0 })).count();
        assert_eq!((performs(&s, 0).is_some(), ends), (def.loops, !def.loops as usize), "{emote:?}");
        let way = s.actors[0].mv.pos.distance(from);
        let want = def.speed * (def.enter + def.seconds - EMOTE_START * 0.5);
        assert!((way - want).abs() < 0.15, "{emote:?} went {way:.2} m, its feet {want:.2} m");
        run(&mut s, 60, |_, _, _| {});
        if !def.loops {
            assert_eq!(s.actors[0].gesture, Gesture::default(), "nothing is left of it");
        }
    }
}

#[test]
fn every_key_ends_it_in_its_tick() {
    type Press = fn(&mut InputFrame);
    let keys: [(&str, Press); 14] = [
        ("forward", |i| i.mv.y = 1.0),
        ("aside", |i| i.mv.x = -1.0),
        ("jump", |i| i.jump = true),
        ("crouch", |i| i.crouch_pressed = true),
        ("fire", |i| i.fire = true),
        ("aim", |i| i.ads = true),
        ("reload", |i| i.reload_pressed = true),
        ("use", |i| i.use_held = true),
        ("slot", |i| i.select_slot = Some(0)),
        ("wheel", |i| i.slot_delta = 1),
        ("drop", |i| i.drop_pressed = true),
        ("build", |i| i.build_toggle = true),
        ("piece", |i| i.build_piece = Some(PieceKind::Wall)),
        ("edit", |i| i.edit_pressed = true),
    ];
    for emote in [Emote::LevelBest, Emote::KettlesOn, Emote::PaceItOut] {
        for (name, press) in keys {
            let mut s = performing(emote);
            let ev = run(&mut s, 1, |_, _, i| press(&mut i[0]));
            assert_eq!(performs(&s, 0), None, "{name} during {emote:?}");
            assert_eq!(count(&ev, |e| matches!(e, GameEvent::EmoteStop { actor: 0 })), 1, "{name}");
            assert_eq!(s.anim_input(0).emote, None);
            if name == "fire" {
                assert_eq!(count(&ev, |e| matches!(e, GameEvent::Shot { actor: 0, .. })), 1, "the shot is not lost");
            }
        }
    }
}

#[test]
fn a_hit_a_fall_and_the_end_stop_it() {
    let mut s = performing(Emote::DustOff);
    s.harm(0, Some(1), 5.0, Vec3::ZERO, None, false);
    run(&mut s, 1, |_, _, _| {});
    assert_eq!(performs(&s, 0), None, "a hit from outside the tick");

    let mut s = performing(Emote::DustOff);
    arm(&mut s, 1, ItemKind::AssaultRifle);
    s.actors[1].mv.pos = vec3(0.0, Y, 8.0);
    run(&mut s, 1, |_, _, _| {});
    assert!(performs(&s, 0).is_some());
    let mut hit = false;
    for _ in 0..60 {
        let ev = run(&mut s, 1, |s, _, i| {
            aim_at(s, 1, 0, &mut i[1]);
            i[1].fire = true;
        });
        hit = dealt(&ev, 0) > 0.0;
        assert_eq!(performs(&s, 0).is_none(), hit, "in the tick of the hit, not before and not after");
        if hit {
            break;
        }
    }
    assert!(hit);

    let mut s = performing(Emote::DustOff);
    s.actors[0].mv.pos.y += 3.0;
    s.actors[0].mv.grounded = false;
    run(&mut s, 1, |_, _, _| {});
    assert_eq!(performs(&s, 0), None, "no ground under him");

    let mut s = performing(Emote::DustOff);
    s.actors[0].mv.mode = MoveMode::Vehicle;
    run(&mut s, 1, |_, _, _| {});
    assert_eq!(performs(&s, 0), None, "in a car");

    let mut s = performing(Emote::DustOff);
    s.harm(0, Some(1), 999.0, Vec3::ZERO, None, true);
    run(&mut s, 1, |_, _, _| {});
    assert_eq!((performs(&s, 0), s.actors[0].alive), (None, false));
}

#[test]
fn a_push_without_a_fall_stops_it() {
    for emote in [Emote::DustOff, Emote::PaceItOut] {
        let mut s = performing(emote);
        run(&mut s, 60, |_, _, _| {});
        assert_eq!(performs(&s, 0), Some(emote), "ends without a push");
        s.actors[0].mv.knock(vec3(6.0, 0.0, 0.0));
        run(&mut s, 1, |_, _, _| {});
        assert_eq!(performs(&s, 0), None, "{} goes on while he slides", emote.def().id);
    }
}

#[test]
fn nobody_begins_with_busy_hands_or_feet() {
    let mut s = arena(&[Vec3::ZERO, FAR]);
    run(&mut s, 60, |_, _, _| {});
    run(&mut s, 5, |_, _, i| {
        i[0].mv.y = 1.0;
        i[0].emote = Some(Emote::LevelBest);
    });
    assert_eq!(performs(&s, 0), None, "walking");
    run(&mut s, 60, |_, _, _| {});
    s.actors[0].mv.pos.y += 2.0;
    s.actors[0].mv.grounded = false;
    run(&mut s, 2, |_, _, i| i[0].emote = Some(Emote::LevelBest));
    assert_eq!(performs(&s, 0), None, "in the air");
}

#[test]
fn the_view_is_free_while_the_body_stands() {
    let mut s = performing(Emote::LevelBest);
    let body = s.anim_input(0).yaw;
    run(&mut s, 60, |s, _, i| i[0].yaw = s.actors[0].mv.yaw + 0.04);
    assert!((s.actors[0].mv.yaw - body).abs() > 2.0, "the view went round");
    assert_eq!(s.anim_input(0).yaw, body, "the body did not");
    // afterwards it turns back, and never by a jump
    let mut before = body;
    for _ in 0..60 {
        run(&mut s, 1, |_, _, i| i[0].jump = true);
        let now = s.anim_input(0).yaw;
        assert!(math::wrap_angle(now - before).abs() < 0.62, "{before} {now}");
        before = now;
    }
    assert!(math::wrap_angle(before - s.actors[0].view().0).abs() < 1e-3);
}

#[test]
fn two_who_belong_together_do_it_together() {
    let duo = TeamPlan::new(TeamSize::Duo, 2, 4);
    let r = reg();
    let w = std::sync::Arc::new(world(&r, false));
    let cfg = SimConfig { seed: 3, bots: 3, ground_start: true };
    let build = || {
        let mut s = Sim::with_mode(w.clone(), &r, &cfg, &duo, MatchMode::default());
        for (n, a) in s.actors.iter_mut().enumerate() {
            a.mv = pal_move::MoveState::spawn(vec3(0.0, Y, n as f32 * -2.0), 0.0, MoveMode::Ground);
            a.mv.grounded = true;
        }
        s.storm.active = false;
        s.phase = Phase::Playing;
        run(&mut s, 30, |_, _, _| {});
        s
    };
    let staff = Some(Emote::HoldTheStaff);
    let mut s = build();
    let mate = (1..4).find(|n| s.mates(0, *n)).expect("a mate") as usize;
    let other = (1..4).find(|n| !s.mates(0, *n as u32)).expect("somebody else") as usize;
    s.actors[mate].mv.pos = vec3(0.0, Y, -2.4);
    s.actors[other].mv.pos = vec3(2.0, Y, 0.0);
    run(&mut s, 60, |_, t, i| {
        i[0].emote = staff.filter(|_| t == 0);
        i[other].emote = staff.filter(|_| t == 5);
        i[mate].emote = staff.filter(|_| t == 30);
    });
    let of = |s: &Sim, n: usize| s.actors[n].gesture.now.expect("performs");
    assert_eq!(of(&s, other).mate, None, "no pair with somebody of another team");
    let (a, b) = (of(&s, 0), of(&s, mate));
    assert_eq!((a.mate, b.mate), (Some(mate as u32), Some(0)));
    assert_eq!((a.pose.second, b.pose.second, a.pose.t == b.pose.t), (false, true, true), "both begin anew, together");
    assert!(math::yaw_dir(a.yaw).dot(vec3(0.0, 0.0, -1.0)) > 0.99 && math::yaw_dir(b.yaw).dot(vec3(0.0, 0.0, 1.0)) > 0.99, "face to face");
    let ev = run(&mut s, 1, |_, _, i| i[mate].jump = true);
    assert_eq!((performs(&s, 0), performs(&s, mate)), (None, None), "one leaves, both stop in one tick");
    assert_eq!(count(&ev, |e| matches!(e, GameEvent::EmoteStop { .. })), 2);

    // in one tick: the lower id begins, whoever comes first in the list
    let mut s = build();
    s.actors[mate].mv.pos = vec3(0.0, Y, -2.4);
    run(&mut s, 2, |_, t, i| (i[0].emote, i[mate].emote) = (staff.filter(|_| t == 0), staff.filter(|_| t == 0)));
    assert_eq!((of(&s, 0).pose.second, of(&s, mate).pose.second), (false, true));
}

/// Whoever never asks for a gesture plays exactly the match he played before there were any.
#[test]
fn without_a_gesture_nothing_changes() {
    let mut s = performing(Emote::KettlesOn);
    run(&mut s, 1, |_, _, i| i[0].jump = true);
    run(&mut s, 120, |_, _, _| {});
    assert_eq!(s.actors[0].gesture, Gesture::default());
    let (a, b) = (&s.actors[0], &s.actors[1]);
    let (x, y) = (hit_shapes(a), hit_shapes(b));
    assert!((x.head - a.mv.pos).distance(y.head - b.mv.pos) < 0.02);
}

/// A mate who begins the same repeating gesture falls into step; a stranger and somebody far away begin at the beginning.
#[test]
fn mates_fall_into_step() {
    let duo = TeamPlan::new(TeamSize::Duo, 2, 4);
    let r = reg();
    let w = std::sync::Arc::new(world(&r, false));
    let cfg = SimConfig { seed: 3, bots: 3, ground_start: true };
    let tune = Emote::BilgePump;
    assert!(tune.def().loops);
    let begun = |who: fn(&Sim) -> usize, at: Vec3| {
        let mut s = Sim::with_mode(w.clone(), &r, &cfg, &duo, MatchMode::default());
        let n = who(&s);
        for (k, a) in s.actors.iter_mut().enumerate() {
            let pos = if k == 0 { vec3(0.0, Y, 0.0) } else if k == n { at } else { vec3(40.0 + k as f32 * 3.0, Y, 0.0) };
            a.mv = pal_move::MoveState::spawn(pos, 0.0, MoveMode::Ground);
            a.mv.grounded = true;
        }
        s.storm.active = false;
        s.phase = Phase::Playing;
        run(&mut s, 30, |_, _, _| {});
        run(&mut s, 200, |_, t, i| i[0].emote = (t == 0).then_some(tune));
        let near = s.gesture_near(n as ActorId);
        run(&mut s, 1, |_, _, i| i[n].emote = Some(tune));
        let t = |k: usize| s.actors[k].gesture.now.expect("performs").pose.t;
        (near, tune.def().phase(t(0)), t(n))
    };
    let mate = |s: &Sim| (1..4).find(|n| s.mates(0, *n)).expect("a mate") as usize;
    let other = |s: &Sim| (1..4).find(|n| !s.mates(0, *n)).expect("somebody else") as usize;
    let (near, his, mine) = begun(mate, vec3(2.0, Y, 0.0));
    assert_eq!(near, Some(tune));
    assert!((his - mine).abs() < 0.05, "in step: {his} {mine}");
    for (who, at) in [(mate as fn(&Sim) -> usize, vec3(12.0, Y, 0.0)), (other, vec3(2.0, Y, 0.0))] {
        let (near, _, mine) = begun(who, at);
        assert_eq!(near, None);
        assert!(mine < 0.05, "begins at the beginning: {mine}");
    }
}
