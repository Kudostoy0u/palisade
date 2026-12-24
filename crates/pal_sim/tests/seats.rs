//! Sitting in a vehicle: what the sim allows, and what it leaves to pal_vehicle.
mod common;
use common::*;
use pal_core::{phys::Owner, vehicle::*, *};
use pal_sim::*;
use GameEvent as E;

const V: VehicleId = 3;
fn pose(pos: Vec3, role: SeatRole, can_fire: bool, rot: Quat) -> SeatPose { SeatPose { pos, rot, hip: vec3(0., 0.5, 0.), role, vehicle: V, feet: [vec3(-0.1, 0., -0.5), vec3(0.1, 0., -0.5)], can_fire, enter: 1.0, ..Default::default() } }
/// What pal_vehicle does before each step.
fn sit(s: &mut Sim, p: SeatPose, vel: Vec3) { let a = &mut s.actors[0]; a.mv.pos = p.pos; a.mv.vel = vel; a.mv.mode = MoveMode::Vehicle; a.mv.grounded = true; a.mv.crouch = true; a.seat = Some(p); }
/// Actor 0 on a seat, a panel of its own vehicle 1 m in front of it, actor 1 at 12 m.
fn cab() -> (Sim, Vec3) { let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -12.)]); let p = vec3(0., Y + 0.5, 0.); s.phys.add(&Shape::boxy(vec3(0., 1., -1.), vec3(3., 3., 0.2)), p, Quat::IDENTITY, 1.0, Owner::Prop(VEHICLE_PROP + V)); (s, p) }
fn ride(s: &mut Sim, p: SeatPose, vel: Vec3, n: usize, mut f: impl FnMut(&Sim, usize, &mut InputFrame)) { for t in 0..n { sit(s, p, vel); let mut i = idle(s); f(s, t, &mut i[0]); s.step(&i); } }

#[test] fn the_vehicle_moves_the_body_and_nothing_else_does() {
    let (mut s, p) = cab(); let q = pose(p, SeatRole::Cab, true, Quat::IDENTITY); let v = vec3(3., 1., -20.); s.events.clear();
    ride(&mut s, q, v, 60, |_, t, i| { i.mv = Vec2::Y; i.jump = t % 9 == 0; i.yaw = 0.7; i.pitch = 0.2; }); let a = &s.actors[0];
    assert_eq!((a.mv.pos, a.mv.vel, a.mv.mode), (p, v, MoveMode::Vehicle)); assert_eq!((a.mv.yaw, a.mv.pitch, a.mv.crouch), (0.7, 0.2, true)); assert!(!s.events.iter().any(|e| matches!(e, E::Footstep { actor: 0, .. } | E::Jump { actor: 0, .. } | E::Land { actor: 0, .. })));
    s.actors[0].mv.mode = MoveMode::Ground; let i = idle(&s); s.step(&i); assert!(s.actors[0].seat.is_none(), "a forgotten seat is cleared on foot");
}
#[test] fn a_passenger_shoots_out_of_its_own_vehicle_only() {
    let shots = |role, can, mine: bool| { let (mut s, p) = cab(); arm(&mut s, 0, ItemKind::AssaultRifle); let mut q = pose(p, role, can, Quat::IDENTITY); if !mine { q.vehicle = V + 1 } let hp = s.actors[1].health + s.actors[1].shield; let mut own = 0; s.events.clear();
        for _ in 0..90 { sit(&mut s, q, Vec3::ZERO); let mut i = idle(&s); let c = s.actors[1].center(); look_at(&s, 0, c, &mut i[0]); i[0].fire = true; s.step(&i); own += s.prop_hits.len(); }
        (count(&s.events, |e| matches!(e, E::Shot { actor: 0, .. })), hp - s.actors[1].health - s.actors[1].shield, own) };
    let (n, dmg, own) = shots(SeatRole::Cab, true, true); assert!(n >= 3 && dmg > 20.0 && own == 0, "{n} {dmg} {own}");
    let (n, dmg, own) = shots(SeatRole::Cab, true, false); assert!(n >= 3 && dmg == 0.0 && own >= 3, "somebody else's vehicle stops bullets: {n} {dmg} {own}");
    assert_eq!(shots(SeatRole::Cab, false, true).0, 0, "outside the arc"); assert_eq!(shots(SeatRole::Driver, true, true).0, 0, "driver");
}
#[test] fn reload_and_heal_as_passenger_not_as_driver() {
    let q = |p, r| pose(p, r, false, Quat::IDENTITY);
    let (mut s, p) = cab(); arm(&mut s, 0, ItemKind::AssaultRifle); s.actors[0].slots[0].as_mut().unwrap().mag = 1; ride(&mut s, q(p, SeatRole::Open), Vec3::ZERO, 240, |_, t, i| i.reload_pressed = t == 40); assert!(s.actors[0].slots[0].unwrap().mag > 1, "reloads outside the arc");
    for (role, end, stop) in [(SeatRole::Open, 1, 0), (SeatRole::Driver, 0, 1)] { let (mut s, p) = cab(); arm(&mut s, 0, ItemKind::Bandage); s.actors[0].health = 40.0; s.events.clear();
        ride(&mut s, q(p, SeatRole::Open), Vec3::ZERO, 30, |_, _, i| i.fire = true); assert_eq!(count(&s.events, |e| matches!(e, E::ConsumeStart { actor: 0, .. })), 1); ride(&mut s, q(p, role), Vec3::ZERO, 400, |_, _, _| {});
        assert_eq!((count(&s.events, |e| matches!(e, E::ConsumeEnd { actor: 0, .. })), count(&s.events, |e| matches!(e, E::ConsumeCancelled { actor: 0, .. }))), (end, stop), "{role:?}"); }
}
#[test] fn no_building_pickaxe_throwing_or_using_on_a_seat() {
    for role in [SeatRole::Driver, SeatRole::Cab] { for item in [ItemKind::Grenade, ItemKind::Pickaxe] {
        let (mut s, p) = cab(); s.actors[0].res = [100; 3]; if item == ItemKind::Grenade { arm(&mut s, 0, item) } else { s.actors[0].selected = 0 } let n = s.actors[0].slots[0].map(|x| x.count);
        ride(&mut s, pose(p, role, true, Quat::IDENTITY), Vec3::ZERO, 90, |_, t, i| { i.fire = t > 45; i.build_piece = (t == 5).then_some(PieceKind::Wall); i.edit_pressed = t == 20; i.use_held = true; }); let a = &s.actors[0];
        assert!(a.build_piece.is_none() && a.edit.is_none() && a.placement.is_none() && a.interact.is_none()); assert!(s.build.pieces.is_empty() && s.projectiles.is_empty()); assert_eq!(a.slots[0].map(|x| x.count), n); assert!(!matches!(a.action.kind, ActionKind::Swing | ActionKind::Throw), "{role:?} {item:?}"); } }
}
#[test] fn hit_shapes_tilt_with_the_vehicle() {
    let (mut s, p) = cab(); let level = { sit(&mut s, pose(p, SeatRole::Cab, true, Quat::IDENTITY), Vec3::ZERO); hit_shapes(&s.actors[0]) }; assert!((level.head - (p + vec3(0., 1.2, -0.05))).length() < 1e-3);
    let r = Quat::from_rotation_z(0.6); sit(&mut s, pose(p, SeatRole::Cab, true, r), Vec3::ZERO); let t = hit_shapes(&s.actors[0]); assert!((t.head - (p + r * (level.head - p))).length() < 1e-3); assert!((s.actors[0].center() - (p + r * vec3(0., 0.72, 0.))).length() < 1e-3);
}
#[test] fn speed_and_elimination() {
    let spread = |v: Vec3| { let (mut s, p) = cab(); arm(&mut s, 0, ItemKind::AssaultRifle); ride(&mut s, pose(p, SeatRole::Cab, true, Quat::IDENTITY), v, 40, |_, _, _| {}); s.actors[0].spread };
    let (still, fast) = (spread(Vec3::ZERO), spread(vec3(0., 0., -20.))); let full = gun(ItemKind::AssaultRifle, Rarity::Common).unwrap().spread(0.0, 0.0, 20.0, false, false); assert!(fast > still && fast < full, "{still} {fast} {full}"); assert_eq!(still, gun(ItemKind::AssaultRifle, Rarity::Common).unwrap().spread(0.0, 0.0, 0.0, false, false), "no crouch bonus on a seat");
    let (mut s, p) = cab(); let v = vec3(0., 0., -20.); sit(&mut s, pose(p, SeatRole::Open, true, Quat::IDENTITY), v); s.actors[0].slots[0] = Some(Stack::new(ItemKind::Pistol, Rarity::Common, 1)); assert!(s.harm(0, None, 30.0, p, None, true)); assert_eq!((s.actors[0].mv.vel, s.actors[0].mv.mode), (v, MoveMode::Vehicle));
    assert!(s.harm(0, None, 500.0, p, None, true)); let a = &s.actors[0]; assert!(!a.alive && a.seat.is_none() && a.mv.mode == MoveMode::Dead); assert!(s.pickups.iter().any(|q| q.stack.item == ItemKind::Pistol && q.pos.distance(p) < 3.0), "its things drop where it sat");
}
/// Across the cab: the driver beside a passenger is not in the way of the shot; somebody in another vehicle is.
#[test] fn shots_skip_people_in_the_same_vehicle() {
    let go = |other: VehicleId| { let mut s = arena(&[Vec3::ZERO, vec3(0., 0., -12.), vec3(0., 0., -1.2)]); arm(&mut s, 0, ItemKind::AssaultRifle); let p = vec3(0., Y + 0.5, 0.); let q = pose(p, SeatRole::Cab, true, Quat::IDENTITY); s.events.clear();
        for _ in 0..60 { sit(&mut s, q, Vec3::ZERO); let mut d = pose(p + vec3(0., 0., -1.2), SeatRole::Driver, false, Quat::IDENTITY); d.vehicle = other; let a = &mut s.actors[2]; a.mv.pos = d.pos; a.mv.vel = Vec3::ZERO; a.mv.mode = MoveMode::Vehicle; a.seat = Some(d); let mut i = idle(&s); let c = s.actors[1].center(); look_at(&s, 0, c, &mut i[0]); i[0].fire = true; s.step(&i); }
        (dealt(&s.events, 1), dealt(&s.events, 2)) };
    let (target, mate) = go(V); assert!(target > 20.0 && mate == 0.0, "{target} {mate}"); let (target, other) = go(V + 1); assert!(other > 20.0 && target < other, "{target} {other}");
}
/// Two rounds of a burst are still to come when the seat takes the gun out of the hands: they stay in the magazine.
#[test] fn a_burst_ends_at_the_door() {
    for can_fire in [false, true] {
        let (mut s, p) = cab(); arm(&mut s, 0, ItemKind::BullpupRifle); run(&mut s, 60, |_, _, _| {}); s.actors[0].slots[0].as_mut().unwrap().mag = 30;
        let first = run(&mut s, 2, |_, t, i| i[0].fire = t == 0); assert_eq!(count(&first, |e| matches!(e, E::Shot { actor: 0, .. })), 1);
        let (q, m) = (pose(p, SeatRole::Cab, can_fire, Quat::IDENTITY), s.actors[0].slots[0].unwrap().mag); ride(&mut s, q, Vec3::ZERO, 60, |_, _, _| {}); let left = m - s.actors[0].slots[0].unwrap().mag;
        assert_eq!(left, if can_fire { 2 } else { 0 }, "can_fire {can_fire}");
    }
}
