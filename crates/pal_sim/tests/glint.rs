//! The glint of a scope: who sees it, from where, and what hides it.
mod common;
use common::*;
use pal_core::mode::{MatchMode, TeamPlan, TeamSize};
use pal_core::phys::Owner;
use pal_core::*;
use pal_sim::*;
use std::sync::Arc;

/// Player 0 looks along -Z through a scope; player 1 stands `metres` away and `degrees` beside that direction.
fn aimed(metres: f32, degrees: f32) -> Sim {
    let turn = degrees.to_radians();
    let mut sim = arena(&[Vec3::ZERO, vec3(turn.sin() * metres, 0.0, -turn.cos() * metres)]);
    look_through(&mut sim);
    sim
}

fn look_through(sim: &mut Sim) {
    arm(sim, 0, ItemKind::Sniper);
    let shooter = &mut sim.actors[0];
    (shooter.ads, shooter.mv.yaw, shooter.mv.pitch) = (1.0, 0.0, 0.0);
}

/// What player 1 sees with his own eyes.
fn seen(sim: &Sim) -> f32 {
    sim.glint(0, 1, sim.actors[1].mv.eye())
}

/// Something solid across the line of sight, 30 m in front of the scope and `width` metres wide.
fn block(sim: &mut Sim, width: f32) {
    let shape = Shape::boxy(vec3(0.0, 5.0, 0.0), vec3(width, 10.0, 0.3));
    let foot = sim.actors[0].mv.pos + vec3(0.0, 0.0, -30.0);
    sim.phys.add(&shape, foot, Quat::IDENTITY, 1.0, Owner::Prop(9));
}

#[test]
fn only_whoever_is_aimed_at_sees_it() {
    for (degrees, wanted) in [(0.0, 1.0), (1.8, 1.0), (5.3, 0.0), (90.0, 0.0), (180.0, 0.0)] {
        let k = seen(&aimed(200.0, degrees));
        assert!((k - wanted).abs() < 1e-3, "{degrees} degrees: {k}");
    }
    let between = seen(&aimed(200.0, 3.5));
    assert!((0.2..0.8).contains(&between), "3.5 degrees: {between}");
}

#[test]
fn it_warns_from_afar_only() {
    for (metres, wanted) in [(20.0, 0.0), (59.0, 0.0), (81.0, 1.0), (200.0, 1.0), (400.0, 1.0)] {
        let k = seen(&aimed(metres, 0.0));
        assert!((k - wanted).abs() < 1e-3, "{metres} m: {k}");
    }
}

/// Whoever aims at 300 m holds the scope over the target by the drop of the round; that must not cost the warning.
#[test]
fn holding_over_does_not_hide_it() {
    let mut sim = aimed(300.0, 0.0);
    sim.actors[0].mv.pitch = (drop(ItemKind::Sniper, 300.0) / 300.0).atan();
    assert!(seen(&sim) > 0.999, "{}", seen(&sim));
}

#[test]
fn it_ends_with_the_scope() {
    let mut sim = aimed(200.0, 0.0);
    sim.actors[0].ads = 0.3;
    assert_eq!(seen(&sim), 0.0, "scope lowered");
    sim.actors[0].ads = 1.0;
    sim.actors[0].alive = false;
    assert_eq!(seen(&sim), 0.0, "dead");
    let mut sim = aimed(200.0, 0.0);
    arm(&mut sim, 0, ItemKind::AssaultRifle);
    assert_eq!(seen(&sim), 0.0, "a gun without a scope");
}

/// The camera of a player stands beside him: the angle counts for his body, so he is warned all the same.
#[test]
fn the_camera_may_stand_beside_the_body() {
    let sim = aimed(85.0, 0.0);
    let camera = sim.actors[1].mv.eye() + vec3(4.0, 1.0, 0.0);
    assert!(sim.glint(0, 1, camera) > 0.999);
}

#[test]
fn only_something_solid_hides_it() {
    let mut sim = aimed(200.0, 0.0);
    block(&mut sim, 5.0);
    assert_eq!(seen(&sim), 0.0, "a wall in between");
    let mut sim = aimed(200.0, 0.0);
    block(&mut sim, 0.12);
    assert!(seen(&sim) > 0.999, "a post alone does not hide it");
}

/// 0 and 1 are a team, 2 is a rival right beside 1.
#[test]
fn mates_do_not_see_it() {
    let reg = reg();
    let plan = TeamPlan::new(TeamSize::Duo, 2, 3);
    let cfg = SimConfig { seed: 3, bots: 2, ground_start: true };
    let mut sim = Sim::with_mode(Arc::new(world(&reg, false)), &reg, &cfg, &plan, MatchMode::default());
    for (actor, x, z) in [(0, 0.0, 0.0), (1, 0.0, -200.0), (2, 1.0, -200.0)] {
        sim.actors[actor].mv = pal_move::MoveState::spawn(vec3(x, Y, z), 0.0, MoveMode::Ground);
    }
    look_through(&mut sim);
    assert!(sim.mates(0, 1) && !sim.mates(0, 2));
    assert_eq!(seen(&sim), 0.0, "a mate");
    assert!(sim.glint(0, 2, sim.actors[2].mv.eye()) > 0.999, "a rival");
}

#[test]
fn unknown_people_are_no_crash() {
    let sim = aimed(200.0, 0.0);
    for (of, to) in [(0, 0), (0, 999), (999, 1)] {
        assert_eq!(sim.glint(of, to, Vec3::ZERO), 0.0);
    }
}
