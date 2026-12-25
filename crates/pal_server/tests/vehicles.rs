//! Bo drives, Ada rides along: all three machines must have the same car in the same place with the same people in it.
mod two;
use glam::*;
use pal_core::*;
use two::{Mac, Two};

/// The first truck that stands upright with room to drive ahead.
fn truck(room: &pal_server::room::Room) -> usize {
    let host = &room.host;
    let free = |c: &pal_vehicle::world::Car| {
        let from = c.body.pos + Vec3::Y * 0.6;
        host.sim.phys.raycast(from, c.body.rot * Vec3::NEG_Z, 40.0, |o| o == c.owner()).is_none()
    };
    let near = |c: &&pal_vehicle::world::Car| c.kind == VehicleKind::Truck && !c.flipped();
    let c = host.cars.cars.iter().filter(near).find(|c| free(c)).or(host.cars.cars.iter().find(near)).expect("a truck");
    c.id as usize
}
/// Beside a front door: -1 the driver's, 1 the other.
fn door(room: &pal_server::room::Room, car: usize, side: f32) -> Vec3 {
    let b = &room.host.cars.cars[car].body;
    b.pos + b.rot * vec3(2.4 * side, 0.3, -0.3)
}

/// Somebody else's car offers nothing while he sits in it.
#[test]
fn no_seat_beside_a_rival() {
    let mut two = Two::new(|r| door(r, truck(r), -1.0));
    let car = truck(&two.room);
    let there = door(&two.room, car, 1.0);
    two.room.host.sim.actors[two.a].mv = pal_move::MoveState::spawn(there, 0.0, MoveMode::Ground);
    let mid = two.room.host.cars.cars[car].body.pos;
    let look = |p: Vec3| { let d = mid - p; InputFrame { yaw: (-d.x).atan2(-d.z), ..Default::default() } };
    let (a, b) = (look(there), look(two.at()));
    two.both(40, |_, _| [a, b]);
    two.both(60, |_, t| [a, InputFrame { use_pressed: t == 0, ..b }]);
    assert_eq!(two.room.host.cars.cars[car].seats[0], Some(two.b as u32));
    // with no key down it stays where it is
    let stood = two.room.host.cars.cars[car].body.pos;
    two.both(180, |_, _| [a, b]);
    let crept = two.room.host.cars.cars[car].body.pos.distance(stood);
    assert!(crept < 0.05, "crept {crept:.2} m");
    assert!(two.ada.sim.actors[0].offer.is_none(), "{:?}", two.ada.sim.actors[0].offer.as_ref().map(|o| o.verb));
}

#[test]
fn two_ride_in_one_truck() {
    let mut two = Two::mates(|r| door(r, truck(r), -1.0));
    let car = truck(&two.room);
    let there = door(&two.room, car, 1.0);
    two.room.host.sim.actors[two.a].mv = pal_move::MoveState::spawn(there, 0.0, MoveMode::Ground);
    // each looks at the car
    let mid = two.room.host.cars.cars[car].body.pos;
    let look = |p: Vec3| { let d = mid - p; (-d.x).atan2(-d.z) };
    let (ya, yb) = (look(there), look(two.at()));
    let still = |yaw: f32| InputFrame { yaw, ..Default::default() };
    two.both(40, |_, _| [still(ya), still(yb)]);
    for (name, mac) in [("Ada", &two.ada), ("Bo", &two.bo)] {
        assert_eq!(mac.sim.actors[0].offer.as_ref().map(|o| (o.title, o.verb)), Some((VehicleKind::Truck.name(), "Drive")), "{name}'s screen");
    }
    two.both(40, |_, t| [still(ya), InputFrame { use_pressed: t == 0, ..still(yb) }]);
    assert_eq!(two.ada.sim.actors[0].offer.as_ref().map(|o| o.verb), Some("Ride along"), "the driver's seat is taken");
    two.both(40, |_, t| [InputFrame { use_pressed: t == 0, ..still(ya) }, still(yb)]);
    let seats = two.room.host.cars.cars[car].seats;
    assert_eq!((seats[0], seats[1]), (Some(two.b as u32), Some(two.a as u32)), "server");

    // Four seconds of gas, a bend at the end. Both see the same car, no farther from the server's than it drives in the time between.
    let from = two.room.host.cars.cars[car].body.pos;
    let mut far = 0.0f32;
    for t in 0..240 {
        let steer = if t > 150 { 0.4 } else { 0.0 };
        two.both(1, |_, _| [still(ya), InputFrame { mv: vec2(steer, 1.0), ..still(yb) }]);
        if t < 30 { continue }
        let c = &two.room.host.cars.cars[car];
        for mac in [&two.ada, &two.bo] { far = far.max(mac.cars.cars[car].body.pos.distance(c.body.pos) - c.speed().abs() * 0.15) }
    }
    let c = &two.room.host.cars.cars[car];
    println!("drove {:.1} m, now {:.1} m/s; a copy was at most {far:.2} m farther behind than 0.15 s", c.body.pos.distance(from), c.speed());
    assert!(c.body.pos.distance(from) > 10.0 && far < 0.5);
    let seat = |mac: &Mac, id: usize| mac.sim.actors[pal_net::fields::swap(id as u32, two.room.seats[mac.seat].me) as usize].mv.pos;
    for (name, mac) in [("Ada", &two.ada), ("Bo", &two.bo)] {
        let k = &mac.cars.cars[car];
        assert_eq!(k.seats.iter().flatten().count(), 2, "{name}");
        for id in [two.a, two.b] { assert!(seat(mac, id).distance(k.body.pos) < 3.0, "{name} sees somebody beside the car") }
        assert_eq!(mac.sim.actors[0].mv.mode, MoveMode::Vehicle, "{name} sits");
    }

    // stop, both get out
    two.both(240, |_, _| [still(ya), InputFrame { jump: true, ..still(yb) }]);
    two.both(60, |_, t| [InputFrame { use_pressed: t == 0, ..still(ya) }, InputFrame { use_pressed: t == 0, ..still(yb) }]);
    assert!(two.room.host.cars.cars[car].seats.iter().all(|s| s.is_none()), "empty");
    for (name, mac) in [("Ada", &two.ada), ("Bo", &two.bo)] {
        assert!(mac.cars.cars[car].seats.iter().all(|s| s.is_none()), "{name}");
        assert_eq!(mac.sim.actors[0].mv.mode, MoveMode::Ground, "{name} stands");
        let off = mac.cars.cars[car].body.pos.distance(two.room.host.cars.cars[car].body.pos);
        assert!(off < 0.05, "{name} has it {off} m away");
    }
    assert_eq!(two.count(|e| matches!(e, GameEvent::Vehicle(VehicleEvent::Enter { .. }))), [2, 2]);
    assert_eq!(two.count(|e| matches!(e, GameEvent::Vehicle(VehicleEvent::Exit { .. }))), [2, 2]);
}

/// In a loop the pilot's view follows the nose. On his own machine too it must know his heading while he is upside down.
#[test]
fn a_pilot_sees_his_heading_through_a_loop() {
    let plane = |r: &pal_server::room::Room| r.host.cars.cars.iter().position(|c| c.kind == VehicleKind::Plane && c.wing.is_some()).expect("a plane");
    let mut two = Two::new(|r| r.host.cars.cars[plane(r)].body.pos + vec3(0.0, 1.0, 4.0));
    let k = plane(&two.room);
    // he sits in it, high up, and flies west
    let west = std::f32::consts::FRAC_PI_2;
    let who = two.b;
    let host = &mut two.room.host;
    assert!(host.cars.board(&mut host.sim, k as u32, who as u32, Some(0)));
    host.cars.cars[k].wing = Some(pal_vehicle::fly::Air::flying(vec3(0.0, 260.0, 0.0), west, 45.0));
    let keys = |loops: bool| InputFrame { yaw: west, mv: Vec2::Y, jump: loops, sprint: true, ..Default::default() };
    let (mut seen, mut worst, mut over) = (0, 0.0f32, 0);
    // what the server says of the last third of a second: his own machine is a little behind
    let mut there = std::collections::VecDeque::new();
    for t in 0..600 {
        two.run(1, |_, _| keys((60..400).contains(&t)));
        if let Some((yaw, _)) = two.room.host.cars.cars[k].wing.and_then(|w| w.view()) { there.push_back(yaw) }
        if there.len() > 20 { there.pop_front(); }
        let Some(w) = two.bo.cars.cars.get(k).and_then(|c| c.wing) else { continue };
        if w.up().y < 0.0 { over += 1 }
        if let Some((yaw, _)) = w.view() {
            seen += 1;
            worst = worst.max(there.iter().map(|y| math::wrap_angle(yaw - y).abs()).fold(9.0, f32::min));
        }
    }
    println!("{seen} ticks with the view on the nose, {over} of them upside down, at most {worst:.2} rad off");
    assert_eq!(two.bo.sim.actors[0].mv.mode, MoveMode::Vehicle);
    assert!(seen > 60 && over > 20 && worst < 0.2);
}
