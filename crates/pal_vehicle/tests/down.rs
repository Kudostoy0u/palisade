//! Knocked down in a vehicle: he leaves it, the seat is free, and it does nothing more to him than to anybody lying there.
mod common;
use common::*;
use pal_core::mode::{MatchMode, TeamPlan, TeamSize};
use pal_core::*;
use pal_sim::*;
use pal_vehicle::*;
use std::sync::Arc;

/// Two duos on a flat road, 0 at the wheel of a truck and 1 beside him.
fn truck() -> (Sim, Vehicles) {
    let r = reg();
    let plan = TeamPlan::new(TeamSize::Duo, 2, 4);
    let mode = MatchMode { team: TeamSize::Duo, build: true };
    let cfg = SimConfig { seed: 3, bots: 3, ground_start: true };
    let mut s = Sim::with_mode(Arc::new(world(&r, 32.0, |_, _| Y, true, &[])), &r, &cfg, &plan, mode);
    for (i, a) in s.actors.iter_mut().enumerate() {
        a.mv = pal_move::MoveState::spawn(vec3(4.0 + 20.0 * i as f32, Y, 0.0), 0.0, MoveMode::Ground);
        a.mv.grounded = true;
    }
    s.downs = true;
    s.storm.active = false;
    s.events.clear();
    let at = spot(&s, VehicleKind::Truck, 0.0, 0.0, 0.0);
    let mut v = Vehicles::new(&mut s, &[at]);
    assert!(v.board(&mut s, 0, 0, Some(0)) && v.board(&mut s, 0, 1, Some(1)));
    (s, v)
}

#[test]
fn whoever_goes_down_in_a_seat_is_set_beside_the_vehicle() {
    for (who, speed) in [(0, 0.0), (0, 20.0), (1, 20.0)] {
        let (mut s, mut v) = truck();
        let forward = v.cars[0].body.fwd();
        v.cars[0].body.vel = forward * speed;
        hold(&mut v, &mut s, 30, 0.0, 0.0, false);
        assert!(s.harm(who, Some(2), 1000.0, Vec3::ZERO, None, true));
        hold(&mut v, &mut s, 1, 0.0, 0.0, false);
        let a = &s.actors[who as usize];
        assert!(a.down.is_some() && a.mv.mode == MoveMode::Ground && a.seat.is_none(), "{who} at {speed}: {:?}", a.mv.mode);
        assert!(v.aboard(who).is_none() && v.aboard(1 - who).is_some(), "his seat is free, the other stays");
        hold(&mut v, &mut s, 120, 0.0, 0.0, false);
        let left = s.actors[who as usize].down.expect("still down").left;
        assert!(left > 95.0, "{who} at {speed}: neither the fall nor the vehicle hurt him, {left}");
        assert!(!v.board(&mut s, 0, who, Some(who as u8)), "and he cannot get in again");
    }
}
