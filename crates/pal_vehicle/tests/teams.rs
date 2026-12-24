//! Vehicles and teams: mates share a seat, are not hurt by the bumper, and keep their walls.
mod common;
use common::*;
use pal_build::{Placement, SlotKey};
use pal_core::mode::{MatchMode, TeamPlan, TeamSize};
use pal_core::*;
use pal_sim::*;
use pal_vehicle::*;
use std::sync::Arc;

/// Two duos on a flat road and a truck with actor 0 at its wheel, 20 m/s fast.
fn truck(spots: [Vec3; 4]) -> (Sim, Vehicles) {
    let r = reg();
    let w = world(&r, 32.0, |_, _| Y, true, &[]);
    let plan = TeamPlan::new(TeamSize::Duo, 2, 4);
    let mode = MatchMode { team: TeamSize::Duo, build: true };
    let cfg = SimConfig { seed: 3, bots: 3, ground_start: true };
    let mut s = Sim::with_mode(Arc::new(w), &r, &cfg, &plan, mode);
    for (a, p) in s.actors.iter_mut().zip(spots) {
        a.mv = pal_move::MoveState::spawn(p + Vec3::Y * Y, 0.0, MoveMode::Ground);
        a.mv.grounded = true;
    }
    s.storm.active = false;
    s.events.clear();
    let at = spot(&s, VehicleKind::Truck, 0.0, 0.0, 0.0);
    let mut v = Vehicles::new(&mut s, &[at]);
    assert!(v.board(&mut s, 0, 0, Some(0)));
    let forward = v.cars[0].body.fwd();
    v.cars[0].body.vel = forward * 20.0;
    (s, v)
}

#[test]
fn the_team_of_the_match_decides_who_may_get_in() {
    let (s, v) = truck([vec3(4.0, 0.0, 0.0), vec3(60.0, 0.0, 0.0), vec3(80.0, 0.0, 0.0), vec3(90.0, 0.0, 0.0)]);
    assert_eq!(v.team, s.plan().team_of);
    assert!(v.may_board(1, 0) && !v.may_board(2, 0));
}

#[test]
fn a_mate_in_the_way_is_not_hurt() {
    for (in_the_way, mate) in [(1, true), (2, false)] {
        let mut spots = [vec3(4.0, 0.0, 0.0), vec3(60.0, 0.0, 0.0), vec3(80.0, 0.0, 0.0), vec3(90.0, 0.0, 0.0)];
        spots[in_the_way] = vec3(0.0, 0.0, -8.0);
        let (mut s, mut v) = truck(spots);
        let ev = hold(&mut v, &mut s, 120, 0.0, 1.0, false);
        let lost = dealt(&ev, in_the_way as u32);
        println!("truck at 20 m/s into a {}: {lost:.0}", if mate { "mate" } else { "rival" });
        assert!(vehicle(&ev, |e| matches!(e, VehicleEvent::Ram { .. })) > 0);
        assert_eq!(lost == 0.0, mate);
    }
}

#[test]
fn a_mates_wall_stops_the_truck() {
    for (owner, breaks) in [(0, true), (1, false), (2, true)] {
        let (mut s, mut v) = truck([vec3(4.0, 0.0, 0.0), vec3(60.0, 0.0, 0.0), vec3(80.0, 0.0, 0.0), vec3(90.0, 0.0, 0.0)]);
        v.cars[0].body.pos.x += 2.5;
        let key = SlotKey::wall(ivec3(0, 1, -2), 0);
        let placed = s.build.place(&Placement { key, rot: 0, valid: true }, Resource::Wood, owner, &mut s.phys);
        let id = placed.expect("a wall");
        if let Some(p) = s.build.pieces.get_mut(&id) {
            p.built = 1.0;
        }
        let hp = s.build.pieces[&id].hp;
        hold(&mut v, &mut s, 240, 0.0, 1.0, false);
        assert_eq!(!s.build.pieces.contains_key(&id), breaks, "wall of {owner}");
        if !breaks {
            assert_eq!(s.build.pieces[&id].hp, hp);
            assert!(v.cars[0].body.pos.z > -10.5, "went through");
        }
    }
}
