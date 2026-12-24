mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::{line::*, *};
use pal_sim::*;

/// A line from (0, 24, 0) down to (0, 0, -90) above the plain, and people at the given spots.
fn rig(v: &[Vec3]) -> (Sim, Sandbox) {
    let mut s = arena(v); s.phys.add_all(&[Shape::boxy(vec3(0.0, 11.75, 0.8), vec3(6.0, 23.5, 6.0))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Object(9000)); s.phys.add_all(&[Shape::boxy(vec3(0.0, 23.75, 0.8), vec3(6.0, 0.5, 6.0))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Object(9001));
    let sb = Sandbox::with_sites(&mut s, Sites { lines: vec![LineSpot { a: vec3(0.0, Y + 24.0, 0.0), b: vec3(0.0, Y, -90.0), on: [None; 2] }], ..Default::default() }, 1); (s, sb)
}
const TOP_END: Vec3 = vec3(0.6, 24.0, -1.6);
const LOW_END: Vec3 = vec3(0.6, 0.0, -87.4);
const FAR: Vec3 = vec3(300.0, 0.0, 300.0);
fn ev(e: &[GameEvent], f: impl Fn(&SandboxEvent) -> bool) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(x) if f(x))) }
/// Press use once, then what `f` says.
fn hop(sb: &mut Sandbox, s: &mut Sim, n: usize, mut f: impl FnMut(&Sim, usize, &mut InputFrame)) -> Vec<GameEvent> { play(sb, s, n, |s, _, t, i| { i[0].use_pressed = t == 2; i[0].use_held = t == 2; f(s, t, &mut i[0]) }) }

#[test]
fn down_the_whole_line_and_set_down_gently() {
    let (mut s, mut sb) = rig(&[TOP_END, FAR]); let mut top = 0.0f32; let mut hang = vec![]; let mut n = 0;
    let e = play(&mut sb, &mut s, 900, |s, sb, t, i| { i[0].use_pressed = t == 2; if let Some(r) = sb.ride(0) { top = top.max(r.speed); n += 1; if n > 40 { hang.push((r.pos - s.actors[0].mv.pos).length()) } } });
    assert_eq!((ev(&e, |e| matches!(e, SandboxEvent::LineAttach { .. })), ev(&e, |e| matches!(e, SandboxEvent::LineRelease { .. })), ev(&e, |e| matches!(e, SandboxEvent::LineBlocked { .. }))), (1, 1, 0));
    assert!((13.0..=TOP).contains(&top), "{top}"); assert!((300..560).contains(&n), "{n} ticks"); assert!(hang.iter().all(|h| (h - HANG).abs() < 0.05), "always the same way under the cable"); let p = s.actors[0].mv.pos; assert!(p.z < -85.0 && (p.y - Y).abs() < 0.05, "{p}"); assert_eq!(s.actors[0].health, 100.0);
}
#[test]
fn up_again_slower_and_faster_when_pushed() {
    let time = |push: f32| { let (mut s, mut sb) = rig(&[LOW_END, FAR]); s.actors[0].mv.yaw = std::f32::consts::PI; let mut n = 0; play(&mut sb, &mut s, 1500, |_, sb, t, i| { i[0].use_pressed = t == 2; i[0].yaw = std::f32::consts::PI; i[0].mv.y = push; n += sb.ride(0).is_some() as u32 }); let y = s.actors[0].mv.pos.y - Y - 24.0; assert!((-0.05..0.45).contains(&y), "on the deck or on the foot of the post: {y}"); n };
    let (a, b) = (time(0.0), time(1.0)); assert!(b < a && a > 600, "{a} {b}");
}
#[test]
fn braking_stops_and_turns_round() {
    let (mut s, mut sb) = rig(&[TOP_END, FAR]); let mut zs = vec![]; play(&mut sb, &mut s, 420, |s, _, t, i| { i[0].use_pressed = t == 2; i[0].yaw = 0.0; i[0].mv.y = if t > 150 { -1.0 } else { 0.0 }; zs.push(s.actors[0].mv.pos.z) }); let far = zs.iter().copied().fold(0.0, f32::min); assert!(far < -20.0 && *zs.last().unwrap() > far + 5.0, "{far} {:?}", zs.last());
}
#[test]
fn the_sim_knows_who_hangs_and_which_way_he_travels() {
    // after every tick: hanging exactly while he rides, along the cable, at the speed of the ride
    let agree = |s: &Sim, sb: &Sandbox, t: usize| { let (l, r) = (s.actors[0].line, sb.ride(0)); assert_eq!(l.is_some(), r.is_some(), "tick {t}"); if let (Some((d, v)), Some(r)) = (l, r) { assert!((d.length() - 1.0).abs() < 1e-3 && (v - r.speed.abs()).abs() < 1e-3, "tick {t}: {d} {v} {}", r.speed) } l };
    for case in 0..4 {
        let (mut s, mut sb) = rig(&[TOP_END, FAR, FAR + 9.0]); if case == 2 { s.phys.add_all(&[Shape::boxy(vec3(0.0, 15.0, -45.0), vec3(5.0, 30.0, 0.3))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Object(9002)); }
        let (mut down, mut up) = (0, 0); play(&mut sb, &mut s, 700, |s, sb, t, i| { if let Some((d, _)) = agree(s, sb, t) { if d.z < -0.5 { down += 1 } else if d.z > 0.5 { up += 1 } } i[0].use_pressed = t == 2; i[0].jump_pressed = case == 1 && t == 100; i[0].yaw = 0.0; i[0].mv.y = if case == 3 && t > 150 { -1.0 } else { 0.0 } });
        assert!(down > 50, "case {case}: {down}"); assert_eq!(up > 0, case == 3, "only the one who brakes comes back: case {case}, {up}"); if case < 3 { assert!(s.actors[0].line.is_none(), "case {case}: still hanging") }
    }
    let (mut s, mut sb) = rig(&[TOP_END, FAR, FAR + 9.0]); hop(&mut sb, &mut s, 150, |_, _, _| {}); assert!(s.actors[0].line.is_some()); s.harm(0, Some(1), 500.0, Vec3::ZERO, None, false); play(&mut sb, &mut s, 5, |_, _, _, _| {}); assert!(s.actors[0].line.is_none(), "the dead do not hang");
}
#[test]
fn jumping_off_keeps_the_speed() {
    let (mut s, mut sb) = rig(&[TOP_END, FAR]); let mut before = 0.0; let e = hop(&mut sb, &mut s, 260, |s, t, i| { i.jump_pressed = t == 250; if t == 250 { before = s.actors[0].mv.vel.xz().length() } }); assert!(sb.ride(0).is_none() && before > 10.0); let v = s.actors[0].mv.vel; assert!(v.xz().length() > before - 1.5 && s.actors[0].mv.pos.z < -20.0, "{before} {v}"); assert_eq!(ev(&e, |e| matches!(e, SandboxEvent::LineRelease { vel, .. } if vel.y > 4.0)), 1);
}
#[test]
fn a_wall_across_the_line_stops_the_rider_without_harm() {
    let (mut s, mut sb) = rig(&[TOP_END, FAR]); s.phys.add_all(&[Shape::boxy(vec3(0.0, 15.0, -45.0), vec3(5.0, 30.0, 0.3))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Object(9002)); let e = hop(&mut sb, &mut s, 700, |_, _, _| {});
    assert_eq!(ev(&e, |e| matches!(e, SandboxEvent::LineBlocked { .. })), 1); let a = &s.actors[0]; assert!(a.mv.pos.z > -45.0, "not through the wall: {}", a.mv.pos); assert!(a.mv.grounded && a.health == 100.0 && a.shield == 100.0 || a.shield == 0.0 && a.health == 100.0, "{} {}", a.health, a.shield);
}
#[test]
fn shooting_down_a_post_drops_the_cable_and_the_rider_lands_safely() {
    let (mut s, mut sb) = rig(&[TOP_END, FAR]); let e = hop(&mut sb, &mut s, 200, |_, _, _| {}); assert!(sb.ride(0).is_some()); assert_eq!(ev(&e, |e| matches!(e, SandboxEvent::LineSnap { .. })), 0); let c = sb.lines.lines[0].b; let owner = s.phys.raycast(c + vec3(0.0, 1.5, 3.0), Vec3::NEG_Z, 5.0, |_| false).unwrap().owner;
    let mut i = idle(&s); sb.before(&mut s, &mut i); s.step(&i); s.harm_solid(owner, HP + 1.0, c); sb.after(&mut s); assert!(sb.ride(0).is_none() && sb.lines.lines[0].dead); let e = play(&mut sb, &mut s, 300, |_, _, _, i| i[0].use_pressed = true); assert!(s.actors[0].mv.grounded); assert_eq!(s.actors[0].health, 100.0); assert_eq!(ev(&e, |e| matches!(e, SandboxEvent::LineAttach { .. })), 0, "nothing left to ride");
}
#[test]
fn jumping_off_high_up_is_the_riders_own_risk() { let (mut s, mut sb) = rig(&[TOP_END, FAR]); s.actors[0].shield = 0.0; hop(&mut sb, &mut s, 400, |_, t, i| i.jump_pressed = t == 80); assert!(s.actors[0].health < 100.0); }
#[test]
fn death_on_the_line_lets_go() {
    let (mut s, mut sb) = rig(&[TOP_END, FAR, FAR + 9.0]); hop(&mut sb, &mut s, 150, |_, _, _| {}); assert!(sb.ride(0).is_some()); let mut i = idle(&s); sb.before(&mut s, &mut i); s.step(&i); s.harm(0, Some(1), 500.0, Vec3::ZERO, None, false); sb.after(&mut s); assert!(sb.ride(0).is_none()); let e = s.events.clone(); assert_eq!(ev(&e, |e| matches!(e, SandboxEvent::LineRelease { .. })), 1); play(&mut sb, &mut s, 60, |_, _, _, i| i[0].use_pressed = true); assert!(sb.ride(0).is_none());
}
#[test]
fn a_rider_can_shoot() {
    let (mut s, mut sb) = rig(&[TOP_END, vec3(8.0, 0.0, -50.0)]); arm(&mut s, 0, ItemKind::AssaultRifle); let e = play(&mut sb, &mut s, 260, |s, _, t, i| { i[0].use_pressed = t == 2; if t > 60 { aim_at(s, 0, 1, &mut i[0]); i[0].fire = true; i[0].fire_pressed = t == 61 } }); assert!(sb.ride(0).is_some()); assert!(count(&e, |e| matches!(e, GameEvent::Tracer { actor: 0, .. })) > 10); assert!(dealt(&e, 1) > 0.0);
}
#[test]
fn building_and_a_second_use_do_not_break_the_ride() {
    let (mut s, mut sb) = rig(&[TOP_END, FAR]); s.actors[0].res = [500; 3]; let e = hop(&mut sb, &mut s, 120, |_, t, i| { i.build_toggle = t % 7 == 0; i.build_piece = (t % 5 == 0).then_some(PieceKind::Wall); i.edit_pressed = t % 3 == 0 && t > 5; i.fire = t % 2 == 0 }); assert!(sb.ride(0).is_some()); assert_eq!(ev(&e, |e| matches!(e, SandboxEvent::LineBlocked { .. })), 0);
}
#[test]
fn bots_take_a_line_towards_the_circle() {
    let (mut s, mut sb) = rig(&[FAR, LOW_END + vec3(3.0, 0.0, -4.0)]); s.storm.active = true; s.storm.center = vec2(0.0, 0.0); s.storm.radius = 3000.0; s.storm.next_center = vec2(0.0, 60.0); s.storm.next_radius = 40.0; s.storm.timer = 500.0; let mut a = bots::Assist::new(&s); let e = play(&mut sb, &mut s, 1800, |s, sb, _, i| a.run(sb, s, i, &|_| true)); assert_eq!(a.rode, 1, "{:?}", s.actors[1].mv.pos); assert_eq!(ev(&e, |e| matches!(e, SandboxEvent::LineAttach { actor: 1, .. })), 1);
}
#[test]
fn fuzz_and_determinism() {
    let run = |seed: u64| { let mut g = math::Rng::new(seed); let v: Vec<Vec3> = (0..24).map(|i| if i % 2 == 0 { TOP_END + vec3(g.range(-1.5, 1.0), 0.0, g.range(0.0, 1.5)) } else { LOW_END + vec3(g.range(-1.5, 1.0), 0.0, g.range(-1.0, 1.0)) }).collect(); let (mut s, mut sb) = rig(&v); for a in &mut s.actors { a.slots[0] = Some(Stack::new(ItemKind::Smg, Rarity::Common, 1)); a.selected = 1; a.ammo = [400; 5]; a.res = [200; 3] }
        let mut h = 0u64; let mut rides = 0; for _ in 0..2400 { let mut i = idle(&s); for (k, f) in i.iter_mut().enumerate() { sb.claim(k as u32); f.yaw += g.range(-0.2, 0.2); f.pitch = g.range(-0.6, 0.5); f.mv = vec2(g.range(-1.0, 1.0), g.range(-0.6, 1.0)); f.fire = g.chance(0.15); f.use_pressed = g.chance(0.05); f.use_held = f.use_pressed; f.jump_pressed = g.chance(0.01); f.crouch_pressed = g.chance(0.004); if g.chance(0.01) { f.build_piece = Some(PieceKind::Wall) } }
            tick(&mut sb, &mut s, &mut i); rides += ev(&s.events, |e| matches!(e, SandboxEvent::LineAttach { .. })); s.events.clear(); h = h.rotate_left(5) ^ sb.hash(); for (k, a) in s.actors.iter().enumerate() { assert!(a.mv.pos.is_finite() && a.mv.vel.length() < 60.0); h ^= (a.mv.pos.x.to_bits() as u64) << (k % 32); assert!(a.alive || sb.ride(k as u32).is_none()) } } (h, rides) };
    for seed in [1, 2, 3] { let v = run(seed); assert_eq!(v, run(seed)); assert!(v.1 > 10, "{}", v.1) }
}
