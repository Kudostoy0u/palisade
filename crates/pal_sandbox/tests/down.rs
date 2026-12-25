//! Knocked down among the things of the island: off the line, no food, no warmth.
mod common;
use common::*;
use glam::*;
use pal_core::mode::{MatchMode, TeamPlan, TeamSize};
use pal_core::*;
use pal_sandbox::{line::*, *};
use pal_sim::*;
use std::sync::Arc;

const FAR: Vec3 = vec3(300.0, 0.0, 300.0);

/// Two duos, the rule switched on. 0 stands at `spot`, his mate and the others far away.
fn duos(spot: Vec3) -> Sim {
    let r = reg();
    let plan = TeamPlan::new(TeamSize::Duo, 2, 4);
    let mode = MatchMode { team: TeamSize::Duo, build: true };
    let cfg = SimConfig { seed: 3, bots: 3, ground_start: true };
    let mut s = Sim::with_mode(Arc::new(world(&r, false)), &r, &cfg, &plan, mode);
    for (a, p) in s.actors.iter_mut().zip([spot, FAR, FAR + 9.0, FAR + 18.0]) {
        a.mv = pal_move::MoveState::spawn(p + Vec3::Y * Y, 0.0, MoveMode::Ground);
        a.mv.grounded = true;
    }
    s.downs = true;
    s.storm.active = false;
    s.events.clear();
    s
}

fn knock_down(s: &mut Sim) {
    assert!(s.harm(0, Some(2), 1000.0, Vec3::ZERO, None, true) && s.actors[0].down.is_some());
}

#[test]
fn he_drops_off_the_line_without_harm() {
    let mut s = duos(vec3(0.6, 24.0, -1.6));
    let stand = [Shape::boxy(vec3(0.0, 11.75, 0.8), vec3(6.0, 24.5, 6.0))];
    s.phys.add_all(&stand, Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Object(9000));
    let line = LineSpot { a: vec3(0.0, Y + 24.0, 0.0), b: vec3(0.0, Y, -90.0), on: [None; 2] };
    let mut sb = Sandbox::with_sites(&mut s, Sites { lines: vec![line], ..Default::default() }, 1);
    play(&mut sb, &mut s, 150, |_, _, t, i| (i[0].use_pressed, i[0].use_held) = (t == 2, t == 2));
    assert!(sb.ride(0).is_some() && s.actors[0].mv.pos.y > Y + 5.0, "he rides, high up");
    knock_down(&mut s);
    play(&mut sb, &mut s, 240, |_, _, t, i| i[0].use_pressed = t % 20 == 0);
    let a = &s.actors[0];
    assert!(sb.ride(0).is_none() && a.line.is_none() && a.mv.grounded);
    let left = a.down.expect("still down").left;
    assert!(left > 92.0, "the drop took nothing: {left}");
}

#[test]
fn no_fire_warms_him_and_no_food_is_offered() {
    let mut s = duos(vec3(0.0, 0.0, 1.6));
    s.actors[0].res[0] = 100;
    let mut all = sites(&[(Food::Apple, vec3(0.5, 0.0, 1.0))]);
    all.fires = vec![(vec3(0.0, Y, 0.0), 0.3)];
    let mut sb = Sandbox::with_sites(&mut s, all, 1);
    play(&mut sb, &mut s, 100, |s, _, t, i| {
        look_at(s, 0, vec3(0.0, Y + 0.4, 0.0), &mut i[0]);
        (i[0].use_pressed, i[0].use_held) = (t == 5, (5..65).contains(&t));
    });
    knock_down(&mut s);
    play(&mut sb, &mut s, 300, |s, _, t, i| {
        look_at(s, 0, vec3(0.5, Y + 0.2, 1.0), &mut i[0]);
        (i[0].use_pressed, i[0].use_held) = (t % 90 == 0, t % 90 < 80);
        assert!(s.actors[0].interact.is_none(), "{:?}", s.actors[0].interact);
        assert_eq!(s.actors[0].health, 0.0);
    });
}
