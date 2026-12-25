//! The plane inside the match: get in, fly by keys, land, jump out, guns, crash, and the tables that used to count on three kinds.
mod common;
use common::*;
use pal_core::{math::*, *};
use pal_sim::*;
use pal_vehicle::{fly::*, guns, show::*, tune::spec, *};

fn aboard(people: &[Vec3], seat: Option<u8>) -> (Sim, Vehicles) { let mut s = arena(people); let at = spot(&s, VehicleKind::Plane, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); friends(&mut v); if let Some(k) = seat { assert!(v.board(&mut s, 0, 0, Some(k))) } (s, v) }
fn away() -> Vec<Vec3> { vec![vec3(4.0, 0.0, 0.0), vec3(80.0, 0.0, 80.0)] }
fn air(v: &Vehicles) -> Air { v.cars[0].wing.unwrap() }
/// Fly `show` with everybody else idle; returns all vehicle events.
fn fly(s: &mut Sim, v: &mut Vehicles, show: &mut Show, most: usize) -> Vec<GameEvent> { let mut ev = vec![]; let mut n = 0; while !show.done() && n < most { ev.extend(play(v, s, 1, |_, v, _, i| if let Some((_, a)) = v.pilot(0) { i[0] = show.input(a) })); n += 1 } println!("{:.1} s, leg {} of {}", n as f32 / 60.0, show.at, show.legs.len()); ev }

#[test] fn every_table_knows_four_kinds() {
    assert_eq!(VehicleKind::ALL.len(), 4); for (i, k) in VehicleKind::ALL.into_iter().enumerate() { assert_eq!(k as usize, i); assert_eq!(spec(k).kind, k); assert_eq!(spec(k).seats.len(), k.seats()); assert_eq!(models::rig(k).kind, k); assert!(!k.name().is_empty()); if k == VehicleKind::Plane { assert_eq!(spec(k).wheels.len(), 3) } }
}
#[test] fn it_stands_still_and_sleeps() { let (mut s, mut v) = aboard(&away(), None); let p = v.cars[0].body.pos; play(&mut v, &mut s, 300, |_, _, _, _| {}); assert!(v.cars[0].asleep && v.cars[0].body.pos.distance(p) < 0.05); assert_eq!(v.cars[0].health, spec(VehicleKind::Plane).health); }
#[test] fn the_first_film_flies() {
    let (mut s, mut v) = aboard(&away(), Some(0)); let mut show = Show::first(vec3(0.0, s.phys.ground(0.0, 0.0), 0.0), 0.0); let ev = fly(&mut s, &mut v, &mut show, 9000); let a = air(&v); println!("ends at {} speed {:.1} health {:.0}", a.pos, a.speed, v.cars[0].health);
    for e in &ev { if let GameEvent::Vehicle(e) = e { if !matches!(e, VehicleEvent::Shift { .. }) { println!("{e:?}") } } } assert!(show.done() && a.mode == Mode::Ground, "leg {}", show.at); assert!(v.cars[0].health > 500.0 && s.actors[0].alive); assert!(a.pos.x.abs() < 6.0, "beside the strip");
}
#[test] fn out_high_up_is_a_free_fall_and_low_down_a_drop() {
    let (mut s, mut v) = aboard(&away(), Some(0)); v.cars[0].wing = Some(Air::flying(vec3(0.0, s.phys.ground(0.0, 0.0) + 90.0, 0.0), 0.0, 34.0)); play(&mut v, &mut s, 30, |_, _, _, _| {}); play(&mut v, &mut s, 1, |_, _, _, i| i[0].use_pressed = true);
    assert!(v.aboard(0).is_none()); assert_eq!(s.actors[0].mv.mode, MoveMode::Skydive); play(&mut v, &mut s, 1500, |_, _, _, _| {}); let g = s.phys.ground(s.actors[0].mv.pos.x, s.actors[0].mv.pos.z); println!("jumper at {} ({:.1} over ground), {:?}; plane {:?} at {}", s.actors[0].mv.pos, s.actors[0].mv.pos.y - g, s.actors[0].mv.mode, air(&v).mode, air(&v).pos); println!("glider seen, health {:.0}", s.actors[0].health); assert!(s.actors[0].alive && s.actors[0].mv.pos.y - g < 3.0); assert!(air(&v).mode == Mode::Ground, "the empty plane comes down");
}
#[test] fn guns_hit_what_the_nose_points_at_and_need_a_pause() {
    for (d, least) in [(60.0f32, 1u32), (110.0, 1)] { let (mut s, mut v) = aboard(&[vec3(4.0, 0.0, 0.0), vec3(0.0, 0.0, -d)], Some(0)); v.team = vec![0, 1]; let g = s.phys.ground(0.0, 0.0); let full = s.actors[1].health + s.actors[1].shield; let from = vec3(0.0, g + 14.0, 60.0);
        let mut n = 0; let mut left = 0; let mut first = None; for t in 0..150 { let mut w = Air::flying(from, 0.0, 30.0); w.rot = look_rot(0.0, ((g - 0.5 - from.y) / (from.z + d)).atan()); v.cars[0].wing = Some(w); for e in play(&mut v, &mut s, 1, |_, _, _, i| i[0].fire = true) { if let GameEvent::Vehicle(VehicleEvent::Gun { left: l, .. }) = e { n += 1; left += l as u32; first.get_or_insert(t); } } }
        let lost = full - s.actors[1].health - s.actors[1].shield; println!("{d} m: {n} shots in 2.5 s, first after {first:?} ticks, {lost:.0} damage"); assert!(n >= 18 && (left as i32 - (n - left) as i32).abs() <= 1 && first.unwrap() >= 22); assert!(lost >= least as f32); }
    let mut g = guns::Guns::default(); g.want = true; let mut fired = vec![]; for t in 0..1200 { if g.tick(true).shot.is_some() { fired.push(t) } } let pause = fired.windows(2).map(|w| w[1] - w[0]).max().unwrap(); println!("{} shots in 20 s, longest pause {:.1} s", fired.len(), pause as f32 / 60.0); assert!(pause > 120 && fired.len() < 130);
}
#[test] fn a_dive_into_the_ground_ends_it() { let (mut s, mut v) = aboard(&away(), Some(0)); let g = s.phys.ground(0.0, 0.0); v.cars[0].wing = Some(Air::flying(vec3(0.0, g + 70.0, 0.0), 0.0, 38.0)); play(&mut v, &mut s, 240, |_, _, _, i| { i[0].pitch = -1.3; i[0].mv.y = 1.0 }); println!("health {:.0} stage {}, pilot {:.0}", v.cars[0].health, v.cars[0].stage, s.actors[0].health); assert!(v.cars[0].stage >= 3 && s.actors[0].health == 100.0); play(&mut v, &mut s, 400, |_, _, _, _| {}); assert!(v.cars[0].wreck()); }
#[test] fn the_same_match_twice() { let go = || { let (mut s, mut v) = aboard(&away(), Some(0)); let mut show = Show::first(vec3(0.0, s.phys.ground(0.0, 0.0), 0.0), 0.0); fly(&mut s, &mut v, &mut show, 1500); (v.hash(), s.actors[0].mv.pos) }; assert_eq!(go(), go()); }
#[test] fn guns_hurt_vehicles_and_other_planes() {
    for k in VehicleKind::ALL { let mut s = arena(&away()); let g = s.phys.ground(0.0, 0.0); let me = spot(&s, VehicleKind::Plane, 0.0, 40.0, 0.0); let it = spot(&s, k, 0.0, -60.0, 0.0); let mut v = Vehicles::new(&mut s, &[me, it]); friends(&mut v); assert!(v.board(&mut s, 0, 0, Some(0))); let full = v.cars[1].health; let from = vec3(0.0, g + 12.0, 40.0); let aim = v.cars[1].middle();
        let mut shots = 0; for _ in 0..90 { let mut w = Air::flying(from, 0.0, 30.0); w.rot = look_rot(0.0, ((aim.y - from.y - 1.5) / 100.0).atan()); v.cars[0].wing = Some(w); for e in play(&mut v, &mut s, 1, |_, _, _, i| i[0].fire = true) { if matches!(e, GameEvent::Vehicle(VehicleEvent::Gun { .. })) { shots += 1 } } }
        let lost = full - v.cars[1].health; println!("{k:?} at 100 m: {shots} shots, {lost:.0} of {full:.0}"); assert!(lost >= shots as f32 * 26.0 * 0.4, "{k:?}: {lost}"); assert_eq!(v.cars[0].health, spec(VehicleKind::Plane).health, "shoots itself") }
}
/// The hunting pilot rolls, climbs, finds the one opponent in the open, hits him and not his mate, and lets go of the plane when the tank is empty.
#[test] fn a_hunter_takes_off_and_hits_only_opponents() {
    let go = || { let (mut s, mut v) = aboard(&[vec3(4.0, 0.0, 0.0), vec3(40.0, 0.0, -240.0), vec3(-60.0, 0.0, -200.0)], Some(0)); v.team = vec![0, 1, 0]; for a in &mut s.actors { a.health = 100.0; a.shield = 100.0 } let mut h = hunter::Hunter::default(); let mut ev = vec![]; let mut n = 0;
        while v.aboard(0).is_some() && n < 60 * 160 { if n == 60 * 100 { v.cars[0].fuel = 0.0 } ev.extend(play(&mut v, &mut s, 1, |s, v, _, i| if let Some((c, a)) = v.pilot(0) { i[0] = h.input(s, c, a, |o| o == 1) })); n += 1 }
        println!("{:.0} s, {} runs, {:.0} damage to the opponent, {:.0} to the mate, plane {:.0}, pilot {:.0}", n as f32 / 60.0, h.runs, dealt(&ev, 1), dealt(&ev, 2), v.cars[0].health, s.actors[0].health); (n, h.runs, dealt(&ev, 1), dealt(&ev, 2), v.cars[0].health, v.aboard(0).is_some(), v.hash()) };
    let a = go(); assert!(a.1 >= 2 && a.2 > 60.0, "never got near him"); assert_eq!(a.3, 0.0, "shot his mate"); assert!(a.4 > 0.5 * spec(VehicleKind::Plane).health, "flew into something"); assert!(!a.5, "still aboard a minute after the tank was empty"); assert_eq!(a, go(), "luck or time in it");
}
/// In a match in teams a mate gets in beside the driver and an opponent does not, without anybody telling the vehicles who belongs together.
#[test] fn mates_of_the_match_share_a_vehicle() {
    let r = reg(); let w = std::sync::Arc::new(world(&r, 32.0, |_, _| 5.0, true, &[])); let cfg = SimConfig { seed: 3, bots: 3, ground_start: true }; let mode = MatchMode { team: TeamSize::Duo, ..Default::default() };
    let mut s = Sim::with_mode(w, &r, &cfg, &TeamPlan::new(TeamSize::Duo, 2, 4), mode); s.storm.active = false; let at = spot(&s, VehicleKind::Truck, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]);
    play(&mut v, &mut s, 2, |_, _, _, _| {}); assert!(v.board(&mut s, 0, 0, Some(0))); assert!(!v.may_board(2, 0), "an opponent may get in"); assert!(v.may_board(1, 0), "a mate is locked out");
}

#[test]
fn holding_exit_on_runway_does_not_board_again() {
    let (mut s, mut v) = aboard(&away(), Some(0));
    play(&mut v, &mut s, 30, |_, _, _, _| {});
    let mut first = true;
    play(&mut v, &mut s, 90, |_, _, _, input| {
        input[0].use_pressed = first;
        input[0].use_held = true;
        first = false;
    });
    assert!(v.aboard(0).is_none() && s.actors[0].seat.is_none());
}

#[test]
fn plane_cuts_through_rock_but_survives_solid_wall() {
    for hp in [550.0, 0.0] {
        let r=reg();
        let mut w=world(&r,32.,|_,_|Y,true,&[("block",vec3(0.,18.,-14.),0.,hp)]);
        w.objects[0].surface=Surface::Rock;
        let mut s=arena_in(&r,w,&away());
        let at=spot(&s,VehicleKind::Plane,0.,0.,0.);
        let mut v=Vehicles::new(&mut s,&[at]);
        assert!(v.board(&mut s,0,0,Some(0)));
        v.cars[0].wing=Some(Air::flying(vec3(0.,Y+18.,0.),0.,35.));
        let events=play(&mut v,&mut s,40,|_,_,_,i|i[0].mv.y=1.);
        assert!(v.cars[0].health >= 0.65 * spec(VehicleKind::Plane).health);
        if hp>0. {
            assert!(!s.objects[0].alive && air(&v).pos.z < -16. && air(&v).speed > 24.);
            assert!(events.iter().any(|e|matches!(e,GameEvent::Vehicle(VehicleEvent::Smash{..}))));
        } else {
            assert!(air(&v).pos.z > -14. && v.cars[0].health < spec(VehicleKind::Plane).health);
        }
    }
}

#[test]
fn helicopter_blast_clears_colliders_and_seats() {
    let (mut s,mut v)=aboard(&away(),Some(0));
    v.cars[0].paint=255;
    v.cars[0].wing=Some(Air::flying(vec3(0.,Y+40.,0.),0.,25.));
    v.cars[0].stage=3;
    v.cars[0].fuse=Some(0.15);
    play(&mut v,&mut s,45,|_,_,_,_|{});
    assert!(v.cars[0].wreck() && v.aboard(0).is_none());
    let p=v.cars[0].body.pos;
    assert!(!s.phys.overlap_owners(p-6.,p+6.).into_iter().any(|o| o==v.cars[0].owner()));
}
