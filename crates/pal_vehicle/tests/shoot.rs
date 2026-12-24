//! VEH-06: passengers shoot, the driver does not, nobody hits the vehicle he sits in or the people in it, and people outside can hit people inside.
mod common;
use common::*;
use pal_core::*;
use pal_sim::*;
use pal_vehicle::*;
use VehicleKind::*;

fn arm(s: &mut Sim, i: usize) { let a = &mut s.actors[i]; a.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Rare, 1)); a.selected = 1; a.ammo = [400; 5]; a.health = 100.0; a.shield = 100.0 }
/// Actor `i` shoots at actor `t` for `n` ticks, the driver (0) holds `y`. (events, rounds fired, vehicle health lost)
fn shoot(s: &mut Sim, v: &mut Vehicles, i: usize, t: usize, n: usize, y: f32) -> (Vec<GameEvent>, usize, f32) {
    let h = v.cars[0].health; let ev = play(v, s, n, |s, _, k, inp| { inp[0].mv.y = y; let a = &s.actors[i]; let (yaw, p) = aim_angles_in(&a.mv, a.ads, s.actors[t].center() + Vec3::Y * 0.15, &s.phys); inp[i].yaw = yaw - a.recoil.y; inp[i].pitch = p - a.recoil.x; inp[i].fire = k > 50; inp[i].fire_pressed = k > 50 && k % 10 == 0 }); let shots = ev.iter().filter(|e| matches!(e, GameEvent::Shot { actor, .. } if *actor as usize == i)).count(); (ev, shots, h - v.cars[0].health)
}
fn set(k: VehicleKind, seat: u8, target: Vec3) -> (Sim, Vehicles) { let mut s = arena(&[vec3(30.0, 0.0, 30.0), vec3(35.0, 0.0, 30.0), target]); let at = spot(&s, k, 0.0, 0.0, 0.0); let mut v = Vehicles::new(&mut s, &[at]); friends(&mut v); assert!(v.board(&mut s, 0, 0, Some(0)) && v.board(&mut s, 0, 1, Some(seat))); for i in 0..3 { arm(&mut s, i) } (s, v) }

#[test] fn passengers_shoot_and_spare_their_vehicle() {
    for k in VehicleKind::ALL { for seat in 1..k.seats() as u8 { for (name, t) in [("ahead", vec3(4.0, 0.0, -22.0)), ("right", vec3(22.0, 0.0, 2.0)), ("behind", vec3(5.0, 0.0, 22.0)), ("left", vec3(-22.0, 0.0, 2.0))] {
        let (mut s, mut v) = set(k, seat, t); let (ev, shots, car) = shoot(&mut s, &mut v, 1, 2, 130, 0.0); let hit = dealt(&ev, 2); let me = v.riders()[1].can_fire; println!("{k:?} seat {seat} {name:<6}: {shots:2} rounds, target -{hit:.0}, own vehicle -{car:.0}, may fire {me}"); assert_eq!(car, 0.0); assert_eq!(dealt(&ev, 1), 0.0, "shot himself"); assert_eq!(dealt(&ev, 0), 0.0, "{k:?} {seat} {name}: hit the driver of his own vehicle"); assert_eq!(shots > 0, me, "{k:?} {seat} {name}"); if me { assert!(hit > 0.0, "{k:?} {seat} {name}: {shots} rounds, no hit") } } } }
}
#[test] fn while_moving_too() { for k in [Truck, Buggy] { let (mut s, mut v) = set(k, 1, vec3(14.0, 0.0, -45.0)); let (ev, shots, car) = shoot(&mut s, &mut v, 1, 2, 170, 1.0); println!("{k:?} at {:.0} m/s: {shots} rounds, target -{:.0}", v.cars[0].speed(), dealt(&ev, 2)); assert!(shots > 5 && dealt(&ev, 2) > 0.0); assert_eq!(car, 0.0) } }
#[test] fn the_driver_does_not() { let (mut s, mut v) = set(Buggy, 1, vec3(0.0, 0.0, -20.0)); let (ev, shots, _) = shoot(&mut s, &mut v, 0, 2, 200, 0.0); assert_eq!(shots, 0); assert_eq!(dealt(&ev, 2), 0.0); assert!(vehicle(&ev, |e| matches!(e, VehicleEvent::Horn { on: true, .. })) >= 1) }
#[test] fn people_inside_can_be_hit() {
    for k in VehicleKind::ALL { for (name, t) in [("side", vec3(-18.0, 0.0, 0.0)), ("front", vec3(0.0, 0.0, -18.0)), ("behind", vec3(0.0, 0.0, 18.0))] { for who in 0..2 { let (mut s, mut v) = set(k, 1, t); let (ev, shots, car) = shoot(&mut s, &mut v, 2, who, 200, 0.0); println!("{k:?} from {name:<6} at seat {who}: {shots} rounds, person -{:.0}, vehicle -{car:.0}", dealt(&ev, who as u32)); assert!(dealt(&ev, 0) + dealt(&ev, 1) + car > 20.0) } } }
}
#[test] fn out_again_with_everything() { let (mut s, mut v) = set(Truck, 2, vec3(20.0, 0.0, 0.0)); play(&mut v, &mut s, 60, |_, _, _, _| {}); assert!(s.actors[1].seat.is_some_and(|p| p.pos == s.actors[1].mv.pos)); play(&mut v, &mut s, 1, |_, _, _, i| i[1].use_pressed = true); assert!(s.actors[1].seat.is_none()); play(&mut v, &mut s, 40, |_, _, _, _| {}); let (ev, shots, _) = shoot(&mut s, &mut v, 1, 2, 120, 0.0); assert!(shots > 0 && dealt(&ev, 2) > 0.0); }
