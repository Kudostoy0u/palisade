//! A parked car that loses its footing while everybody waits for the Courier stands where it stood at departure.
mod common;
use common::*;
use pal_core::{phys::Owner, *};
use pal_sim::*;
use pal_vehicle::*;

fn cars(v: &Vehicles) -> String {
    v.cars.iter().map(|c| format!("{:?} {:?} {} {} {}", c.body, c.tyres, c.health, c.fuel, c.asleep)).collect()
}

fn colliders(s: &Sim) -> Vec<String> {
    let mut near = vec![];
    s.phys.gather(Vec3::splat(-1000.0), Vec3::splat(1000.0), &mut near);
    let mut v: Vec<String> = near.iter().map(|n| format!("{n:?}")).collect();
    v.sort();
    v
}

#[test]
fn a_car_that_fell_is_back() {
    let r = reg();
    let w = world(&r, 32.0, |_, _| Y, true, &[("block", vec3(0.0, 0.0, 0.0), 0.0, 100.0)]);
    let mut s = arena_in(&r, w, &[vec3(30.0, 0.0, 0.0), vec3(34.0, 0.0, 0.0)]);
    let kind = VehicleKind::ALL[0];
    let on_top = Spot { kind, pos: vec3(0.0, Y + 4.0, 0.0), yaw: std::f32::consts::FRAC_PI_2 };
    let beside = spot(&s, kind, 12.0, 0.0, 0.3);
    let mut v = Vehicles::new(&mut s, &[on_top, beside]);
    s.phase = Phase::Lobby;
    s.lobby_t = 5.0;
    let (first, solid) = (cars(&v), colliders(&s));
    play(&mut v, &mut s, 30, |_, _, _, _| {});
    let high = v.cars[0].body.pos.y;
    // the block breaks inside a tick, as it does when somebody strikes it
    let mut still = idle(&s);
    v.before(&mut s, &mut still);
    s.harm_solid(Owner::Object(0), 1e6, Vec3::ZERO);
    s.step(&still);
    v.after(&mut s);
    play(&mut v, &mut s, 120, |_, _, _, _| {});
    println!("fell from {high:.2} to {:.2}", v.cars[0].body.pos.y);
    assert!(v.cars[0].body.pos.y < high - 2.0);
    while s.phase == Phase::Lobby {
        play(&mut v, &mut s, 1, |s, v, _, _| if s.lobby_t > DT * 1.5 { assert!(cars(v) != first) });
    }
    assert!(v.cars[0].body.pos.y > Y + 3.0 && s.objects[0].alive);
    let now = colliders(&s);
    assert_eq!(now.len(), solid.len());
    play(&mut v, &mut s, 60, |_, _, _, _| {});
    assert!(v.cars[0].body.pos.y > Y + 3.0, "it stands on the block again");
}
