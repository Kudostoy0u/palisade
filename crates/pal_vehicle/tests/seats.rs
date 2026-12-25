//! VEH-01: every seat once, and out again onto a free spot that can be reached, wherever the vehicle is.
mod common;
use common::*;
use pal_core::{interact::*, *};
use pal_sim::*;
use pal_vehicle::*;

fn press(v: &mut Vehicles, s: &mut Sim, i: usize) -> Vec<GameEvent> { play(v, s, 1, |_, _, _, k| k[i].use_pressed = true) }
/// Standing clear of everything, above the ground, and in sight of the seat apart from the vehicle itself.
fn stands_free(s: &Sim, v: &Vehicles, i: usize, seat: Vec3, what: &str) {
    let a = &s.actors[i]; let p = a.mv.pos; assert_eq!(a.mv.mode, MoveMode::Ground, "{what}"); assert!(p.y > s.phys.ground(p.x, p.z) - 0.05, "{what}: under the ground at {p}");
    let mut c = vec![]; s.phys.capsule_contacts(p + Vec3::Y * 0.43, p + Vec3::Y * 1.44, 0.36, &mut c, |_| false); assert!(c.iter().all(|c| c.depth < 0.03), "{what}: stuck in {:?} at {p}", c.iter().map(|c| (c.owner, c.depth)).collect::<Vec<_>>());
    let own = v.cars[0].owner(); let hi = |q: Vec3| q + Vec3::Y; assert!(s.phys.line_clear(seat, hi(p), |o| o == own) || s.phys.line_clear(hi(seat), hi(p), |o| o == own), "{what}: no way from {seat} to {p}"); assert!(p.distance(seat) < 8.5, "{what}: {} m away", p.distance(seat));
}
#[test] fn by_the_key_in_and_out() {
    for k in [VehicleKind::Truck, VehicleKind::Buggy] {
        let mut s = arena(&[vec3(-2.2, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); let look = |i: &mut InputFrame| { i.yaw = -std::f32::consts::FRAC_PI_2; i.pitch = -0.2 };
        play(&mut v, &mut s, 3, |_, _, _, i| look(&mut i[0])); assert_eq!(s.actors[0].offer.map(|o| o.verb), Some("Drive"), "{k:?}");
        let ev = play(&mut v, &mut s, 1, |_, _, _, i| { look(&mut i[0]); i[0].use_pressed = true; i[0].use_held = true }); assert_eq!(v.aboard(0), Some(0), "{k:?}"); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::Enter { seat: 0, .. })), 1); assert!(v.cars[0].engine);
        hold(&mut v, &mut s, 60, 0.0, 1.0, false); assert!(v.cars[0].speed() > 4.0); assert!(s.offers.iter().all(|o| o.0 != 0));
        let seat = s.actors[0].center(); let ev = press(&mut v, &mut s, 0); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::Exit { .. })), 1); assert_eq!(v.aboard(0), None); stands_free(&s, &v, 0, seat, "moving"); assert!(!v.cars[0].engine && !v.cars[0].occupied());
        play(&mut v, &mut s, 400, |_, _, _, _| {}); assert!(v.cars[0].asleep && s.actors[0].alive && s.actors[0].mv.grounded);
    }
}
#[test] fn each_seat_fills_once() {
    for k in VehicleKind::ALL { let n = k.seats(); let mut s = arena(&(0..6).map(|i| vec3(-4.0 + i as f32, 0.0, 5.0)).collect::<Vec<_>>()); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); v.manual = vec![true; 6]; friends(&mut v);
        for i in 0..6u32 { assert_eq!(v.board(&mut s, 0, i, None), (i as usize) < n, "{k:?} {i}") } for q in 0..n { assert_eq!(v.cars[0].seats[q], Some(v.cars[0].seats[q].unwrap())); for r in 0..q { assert_ne!(v.cars[0].seats[q], v.cars[0].seats[r]) } }
        let mut i = idle(&s); s.actors[5].mv.pos = vec3(-2.0, Y, 0.0); v.before(&mut s, &mut i); let o = s.offers.iter().find(|o| o.0 == 5).expect("an offer").1; assert!(!o.enabled && o.verb == "No free seat"); s.step(&i); v.after(&mut s);
        // two at once for the last place: one gets it
        let last = v.cars[0].seats[n - 1].unwrap() as usize; press(&mut v, &mut s, last); play(&mut v, &mut s, 20, |_, _, _, _| {}); let ev = press(&mut v, &mut s, last); if n > 1 { assert!(v.aboard(last as u32).is_none(), "{ev:?}") }
        for a in [4usize, 5] { s.actors[a].mv.pos = vec3(3.0, Y, 0.0) } s.used.clear(); let mut i = idle(&s); v.before(&mut s, &mut i); s.step(&i); for actor in [4, 5] { s.used.push(UseDone { actor, target: UseTarget { owner: UseOwner::Vehicle, id: 0 } }) } v.after(&mut s); assert_eq!([4, 5].iter().filter(|a| v.aboard(**a).is_some()).count(), 1, "{k:?}") }
}
#[test] fn changing_seats() {
    let (mut s, mut v) = driving(VehicleKind::Truck); hold(&mut v, &mut s, 60, 0.0, 1.0, false); for want in [1u8, 2, 3, 0] { let ev = play(&mut v, &mut s, 1, |_, _, _, i| i[0].crouch_pressed = true); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::SeatChange { seat, .. } if *seat == want)), 1); assert_eq!(v.cars[0].engine, want == 0); assert_eq!(v.cars[0].seats.iter().flatten().count(), 1) }
}
#[test] fn wreck_and_full_refuse() {
    let (mut s, mut v) = driving(VehicleKind::Buggy); friends(&mut v); v.cars[0].stage = 4; assert!(!v.board(&mut s, 0, 1, None)); v.cars[0].stage = 0; v.board(&mut s, 0, 1, None); assert!(!v.board(&mut s, 0, 1, None));
}
#[test] fn out_against_a_wall() {
    // walls close on the driver's side, on both sides, and on three sides
    let r = reg(); let turn = std::f32::consts::FRAC_PI_2;
    for k in VehicleKind::ALL { let w = tune::spec(k).size.x * 0.5 + 0.55; let l = tune::spec(k).size.z * 0.5 + 0.55;
        for (n, th) in [("driver's side", vec![("block", vec3(-w, 0.0, 0.0), turn, 0.0)]), ("both sides", vec![("block", vec3(-w, 0.0, 0.0), turn, 0.0), ("block", vec3(w, 0.0, 0.0), turn, 0.0)]), ("three sides", vec![("block", vec3(-w, 0.0, 0.0), turn, 0.0), ("block", vec3(w, 0.0, 0.0), turn, 0.0), ("block", vec3(0.0, 0.0, l), 0.0, 0.0)])] {
            for seat in 0..k.seats() { let mut s = arena_in(&r, world(&r, 32.0, |_, _| Y, true, &th), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); assert!(v.board(&mut s, 0, 0, Some(seat as u8))); hold(&mut v, &mut s, 40, 0.0, 0.0, false); let from = s.actors[0].center(); press(&mut v, &mut s, 0); assert_eq!(v.aboard(0), None, "{k:?} {n} seat {seat}"); stands_free(&s, &v, 0, from, &format!("{k:?} {n} seat {seat}")) } } }
}
#[test] fn out_on_slopes_and_upside_down() {
    let r = reg(); let mut far = 0.0f32;
    for k in VehicleKind::ALL { for slope in [0.0, 0.3, 0.6] { for dir in 0..4 { for roll in [0.0, 1.5, 3.1, -1.5] {
        let mut s = arena_in(&r, world(&r, 4.0, |x, _| Y + 700.0 + x * slope, true, &[]), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, dir as f32 * 1.57); let mut v = Vehicles::new(&mut s, &[at]); v.board(&mut s, 0, 0, Some((dir % k.seats()) as u8));
        if roll != 0.0 { let b = &mut v.cars[0].body; b.pos.y += 1.5; b.rot *= Quat::from_rotation_z(roll); v.cars[0].asleep = false } hold(&mut v, &mut s, 90, 0.0, 0.0, false); let what = format!("{k:?} slope {slope} dir {dir} roll {roll}"); let from = s.actors[0].center(); press(&mut v, &mut s, 0); assert_eq!(v.aboard(0), None, "{what}"); stands_free(&s, &v, 0, from, &what); far = far.max(s.actors[0].mv.pos.distance(from)) } } } }
    println!("farthest exit {far:.1} m");
}
#[test] fn out_in_water() {
    let r = reg(); for (k, deep) in [(VehicleKind::Skiff, 6.0), (VehicleKind::Truck, 1.6), (VehicleKind::Buggy, 6.0)] { let mut s = arena_in(&r, world(&r, 16.0, |_, _| -deep, true, &[]), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); v.board(&mut s, 0, 0, None); hold(&mut v, &mut s, 120, 0.0, 1.0, false); let from = s.actors[0].center(); press(&mut v, &mut s, 0); assert_eq!(v.aboard(0), None); stands_free(&s, &v, 0, from, &format!("{k:?}")); let p = s.actors[0].mv.pos; let b = &v.cars[0].body; let q = b.rot.inverse() * (p - b.origin()); assert!(q.x.abs() > 0.9 || q.z.abs() > 1.7, "{k:?}: put on the roof, {q}"); play(&mut v, &mut s, 120, |_, _, _, _| {}); assert!(s.actors[0].alive); println!("{k:?}: {} swimming {}", s.actors[0].mv.pos, s.actors[0].mv.swimming) }
}
#[test] fn eliminated_in_the_seat() {
    let (mut s, mut v) = driving(VehicleKind::Truck); hold(&mut v, &mut s, 100, 0.0, 1.0, false); s.harm(0, Some(1), 500.0, Vec3::ZERO, None, true); hold(&mut v, &mut s, 1, 0.0, 1.0, false); assert!(!s.actors[0].alive); assert!(!v.cars[0].occupied() && !v.cars[0].engine); hold(&mut v, &mut s, 60, 0.0, 1.0, false);
}
#[test] fn jumping_out_at_speed_does_not_run_you_over() {
    for k in [VehicleKind::Truck, VehicleKind::Buggy] { for seat in 0..2 { let (mut s, mut v) = driving(k); if seat == 1 { v.riders_reset(); s.actors[0].mv.mode = MoveMode::Ground; s.actors[0].seat = None; v.board(&mut s, 0, 0, Some(1)); } s.actors[0].health = 100.0; s.actors[0].shield = 0.0; for turn in [0.0, 1.0, -1.0] { v.cars[0].body.vel = v.cars[0].body.fwd() * 20.0; v.cars[0].body.ang.y = turn; let mut ev = hold(&mut v, &mut s, 20, 0.0, 1.0, false); ev.extend(press(&mut v, &mut s, 0)); ev.extend(play(&mut v, &mut s, 90, |_, _, _, _| {})); assert!(v.aboard(0).is_none()); assert_eq!(s.actors[0].health, 100.0, "{k:?} {turn}"); assert_eq!(vehicle(&ev, |e| matches!(e, VehicleEvent::Ram { .. })), 0); s.actors[0].mv.mode = MoveMode::Ground; assert!(v.board(&mut s, 0, 0, Some(seat))) } } }
}
#[test] fn out_in_mid_air() {
    for k in VehicleKind::ALL { for h in [6.0, 30.0] { let (mut s, mut v) = driving(k); v.cars[0].body.pos.y += h; v.cars[0].body.vel = vec3(0.0, 4.0, -15.0); if let Some(w) = &mut v.cars[0].wing { *w = fly::Air::flying(w.pos + Vec3::Y * h, 0.0, 30.0) } // a plane keeps its place in its flight, not in the body
        hold(&mut v, &mut s, 12, 0.0, 0.0, false); let from = s.actors[0].center(); press(&mut v, &mut s, 0); assert_eq!(v.aboard(0), None, "{k:?} {h}"); if k == VehicleKind::Plane && h > 14.0 { assert!(matches!(s.actors[0].mv.mode, MoveMode::Skydive | MoveMode::Glide), "high out of a plane the glider must work"); s.actors[0].mv.mode = MoveMode::Ground } // then the same free place as from any other
        stands_free(&s, &v, 0, from, &format!("{k:?} {h} m up")); assert!(s.actors[0].mv.pos.y > Y + h * 0.5, "{k:?}: from the air straight to the ground"); play(&mut v, &mut s, 300, |_, _, _, _| {}); println!("{k:?} from {h} m: {} left", s.actors[0].health + s.actors[0].shield) } }
}
#[test] fn opponents_never_share() {
    // both press the key in the same tick, whichever tick it is: the lower id gets in, the other one gets no prompt any more
    for k in VehicleKind::ALL { for wait in 6..12 { for swap in [false, true] {
        let mut p = [vec3(-2.2, 0.0, 0.0), vec3(2.2, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]; if swap { p.swap(0, 1) } let mut s = arena(&p); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); v.manual = vec![true; 3];
        let look = |s: &Sim, i: &mut [InputFrame]| for a in 0..2 { i[a].yaw = if s.actors[a].mv.pos.x < 0.0 { -1.57 } else { 1.57 }; i[a].pitch = -0.2 };
        play(&mut v, &mut s, wait, |s, _, _, i| look(s, i)); assert!((0..2).all(|a| v.may_board(a, 0) && s.actors[a as usize].offer.is_some_and(|o| o.enabled)), "{k:?} {wait} {swap} {:?} {:?} {:?}", [v.may_board(0, 0), v.may_board(1, 0)], s.offers, [s.actors[0].offer, s.actors[1].offer]);
        play(&mut v, &mut s, 1, |s, _, _, i| { look(s, i); for a in 0..2 { i[a].use_pressed = true } }); assert_eq!(s.used.len(), 2, "{k:?}: not the same tick"); assert_eq!((v.aboard(0), v.aboard(1)), (Some(0), None), "{k:?} {wait} {swap}");
        play(&mut v, &mut s, 30, |s, _, _, i| look(s, i)); assert!(s.actors[1].offer.is_none() && s.offers.iter().all(|o| o.0 != 1), "a prompt"); assert!(!v.may_board(1, 0));
        // pressing on, or being put there by code, does not help either; a friend may
        play(&mut v, &mut s, 30, |s, _, t, i| { look(s, i); i[1].use_pressed = t % 5 == 0 }); assert_eq!(v.aboard(1), None); for q in 0..k.seats() { assert!(!v.board(&mut s, 0, 1, Some(q as u8))) }
        v.team[1] = v.team[0]; if k.seats() > 1 { play(&mut v, &mut s, 6, |s, _, _, i| look(s, i)); assert!(s.actors[1].offer.is_some_and(|o| o.enabled && o.verb == "Ride along"), "{k:?}: no prompt for a friend") } assert_eq!(v.may_board(1, 0), k.seats() > 1); assert_eq!(v.board(&mut s, 0, 1, None), k.seats() > 1); assert!(!v.may_board(2, 0) && !v.board(&mut s, 0, 2, None));
        // empty again: open to everybody
        play(&mut v, &mut s, 20, |_, _, _, _| {}); for a in 0..2 { if v.aboard(a as u32).is_some() { press(&mut v, &mut s, a); } } assert!(!v.cars[0].occupied(), "{k:?}"); assert!(v.may_board(2, 0) && v.board(&mut s, 0, 2, None));
    } } }
}
#[test] fn a_bot_learns_that_it_is_refused() {
    // a bot walks up to a car it has claimed, and a rival takes it first: its offer turns to disabled at once (pal_ai gives such a thing up), and a completed use that is refused clears the claim
    let mut s = arena(&[vec3(-2.2, 0.0, 0.0), vec3(2.2, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, VehicleKind::Truck, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); let look = |i: &mut [InputFrame]| { i[1].yaw = 1.57; i[1].pitch = -0.2 };
    v.claim_seat(1, Some(0)); play(&mut v, &mut s, 8, |_, _, _, i| look(i)); assert!(s.actors[1].offer.is_some_and(|o| o.enabled) && v.may_board(1, 0));
    assert!(v.board(&mut s, 0, 0, Some(1))); assert!(!v.may_board(1, 0)); play(&mut v, &mut s, 1, |_, _, _, i| look(i)); assert!(s.actors[1].offer.is_some_and(|o| !o.enabled), "{:?}", s.actors[1].offer);
    let mut i = idle(&s); v.before(&mut s, &mut i); s.step(&i); s.used.push(UseDone { actor: 1, target: UseTarget { owner: UseOwner::Vehicle, id: 0 } }); v.after(&mut s); assert_eq!(v.aboard(1), None); play(&mut v, &mut s, 8, |_, _, _, i| look(i)); assert!(s.offers.iter().all(|o| o.0 != 1) && s.actors[1].offer.is_none());
}

/// Reload at the wheel goes through the stations and never reaches the gun; a passenger, a bot and a boat have no radio. Empty, burning, flooded or wrecked a car is silent, but keeps its station.
#[test] fn the_radio() {
    let on = |v: &Vehicles| v.radios().to_vec(); let rest = |v: &mut Vehicles, s: &mut Sim| { let mut i = idle(s); tick(v, s, &mut i) }; let out = |v: &mut Vehicles, s: &mut Sim, who: usize| { for t in 0..60 { let mut i = idle(s); i[who].use_pressed = t == 40; tick(v, s, &mut i) } assert!(v.aboard(who as u32).is_none()) }; let press = |v: &mut Vehicles, s: &mut Sim, who: usize| { let mut i = idle(s); i[who].reload_pressed = true; v.before(s, &mut i); let left = i[who].reload_pressed; s.step(&i); v.after(s); left };
    for k in [VehicleKind::Truck, VehicleKind::Buggy] {
        let (mut s, mut v) = driving(k); s.actors[1].bot = false; assert!(v.cars[0].radio == 0 && on(&v).is_empty()); let mut heard = vec![]; for _ in 0..4 { assert!(!press(&mut v, &mut s, 0), "the press reaches the gun"); heard.push(on(&v).first().map_or(0, |r| r.1)); } assert_eq!(heard, [1, 2, 3, 0]);
        press(&mut v, &mut s, 0); press(&mut v, &mut s, 0); friends(&mut v); assert!(v.board(&mut s, 0, 1, Some(1))); assert!(press(&mut v, &mut s, 1)); assert_eq!(on(&v), [(0, 2)]);
        let room = v.radios().as_ptr(); for _ in 0..30 { rest(&mut v, &mut s) } assert_eq!(room, v.radios().as_ptr(), "a new list every tick");
        out(&mut v, &mut s, 0); assert_eq!(on(&v), [(0, 2)], "goes on for the passenger"); out(&mut v, &mut s, 1); assert!(on(&v).is_empty()); assert_eq!(v.cars[0].radio, 2); assert!(v.board(&mut s, 0, 0, Some(0))); rest(&mut v, &mut s); assert_eq!(on(&v), [(0, 2)]);
        s.actors[0].bot = true; press(&mut v, &mut s, 0); assert_eq!(on(&v), [(0, 2)], "a bot changed it"); s.actors[0].bot = false;
        v.cars[0].flooded = true; v.cars[0].wade = 9.0; rest(&mut v, &mut s); assert!(!v.cars[0].flooded || on(&v).is_empty(), "flooded"); v.cars[0].flooded = false; rest(&mut v, &mut s); assert_eq!(on(&v), [(0, 2)]);
        v.cars[0].fuse = Some(3.0); rest(&mut v, &mut s); assert!(v.cars[0].fuse.is_some() && v.aboard(0).is_some() && on(&v).is_empty(), "burning"); for _ in 0..600 { rest(&mut v, &mut s); s.actors[0].health = 100.0; s.actors[0].alive = true } assert!(v.cars[0].wreck() && on(&v).is_empty(), "a wreck");
    }
    let (mut s, mut v) = driving(VehicleKind::Skiff); assert!(press(&mut v, &mut s, 0)); assert!(on(&v).is_empty());
}
/// Nose down in a gully of steep rock, nowhere flat enough to stand, the roof tilted: 1 of 1,920 drives on the island ended there and the driver could not get out, at [-339, 69, -415].
#[test] fn out_in_a_steep_gully() {
    let r = reg(); let mut far = 0.0f32; for k in [VehicleKind::Truck, VehicleKind::Buggy] { for fall in [0.6f32, 0.75, 0.9] { for side in [1.2f32, 1.6] { for yaw in [0.0f32, 0.4, 3.14] { for seat in 0..k.seats() {
        let mut s = arena_in(&r, world(&r, 1.0, |x, z| Y + 700.0 + x.abs() * side + z * fall, true, &[]), &[vec3(30.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)]); let at = spot(&s, k, 0.0, 0.0, yaw); let mut v = Vehicles::new(&mut s, &[at]); assert!(v.board(&mut s, 0, 0, Some(seat as u8))); hold(&mut v, &mut s, 20, 0.0, 0.0, true);
        let what = format!("{k:?} fall {fall} sides {side} yaw {yaw} seat {seat}"); let from = s.actors[0].center(); press(&mut v, &mut s, 0); assert_eq!(v.aboard(0), None, "{what}: no way out"); stands_free(&s, &v, 0, from, &what); far = far.max(s.actors[0].mv.pos.distance(from));
    } } } } } println!("out of a gully, farthest {far:.1} m");
}

#[test]
fn sprint_trades_fuel_for_speed() {
    for kind in [VehicleKind::Truck, VehicleKind::Buggy] {
        let run = |boost| {
            let (mut s, mut v) = driving(kind);
            let initial = v.cars[0].fuel;
            play(&mut v, &mut s, 180, |_, _, _, k| {
                k[0].mv.y = 1.0;
                k[0].sprint = boost;
            });
            let car = &v.cars[0];
            (car.speed(), initial - car.fuel)
        };
        let normal = run(false);
        let fast = run(true);
        println!("{kind:?}: {normal:?} -> {fast:?}");
        assert!(fast.0 > normal.0 * 1.05 && fast.1 > normal.1 * 2.0);
    }
}
