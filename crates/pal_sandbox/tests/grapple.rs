//! The pistol stands in for the grappler: the rules only ask for the kind that `Gear` names.
mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::*;
use pal_sim::*;
const FAR: Vec3 = vec3(300.0, 0.0, 300.0);
fn ev(e: &[GameEvent], f: impl Fn(&SandboxEvent) -> bool) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(x) if f(x))) }
/// A wall 12 m high and 20 m wide whose face is `d` metres in front of actor 0, who has `n` charges.
fn rig(d: f32, n: u32) -> (Sim, Sandbox) {
    let mut s = arena(&[Vec3::ZERO, FAR]); if d > 0.0 { s.phys.add_all(&[Shape::boxy(vec3(0.0, 6.0, -d - 2.0), vec3(20.0, 12.0, 4.0))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Object(9000)); }
    let mut sb = Sandbox::with_sites(&mut s, Sites::default(), 1); arm(&mut s, 0, ItemKind::Grappler); s.actors[0].slots[0].as_mut().unwrap().mag = n; (s, sb)
}
fn shoot(sb: &mut Sandbox, s: &mut Sim, at: Vec3, n: usize, mut f: impl FnMut(&Sim, usize, &mut InputFrame)) -> Vec<GameEvent> { play(sb, s, n, |s, _, t, i| { if t < 6 { look_at(s, 0, at, &mut i[0]) } i[0].fire = t == 3; i[0].fire_pressed = t == 3; f(s, t, &mut i[0]) }) }
fn mag(s: &Sim) -> Option<u32> { s.actors[0].slots[0].map(|q| q.mag as u32) }

#[test]
fn it_pulls_up_onto_the_wall() {
    let (mut s, mut sb) = rig(30.0, 3); let mut top = 0.0f32; let e = shoot(&mut sb, &mut s, vec3(0.0, Y + 11.4, -30.0), 260, |s, _, _| top = top.max(s.actors[0].mv.vel.length()));
    assert_eq!((ev(&e, |x| matches!(x, SandboxEvent::HookShot { .. })), ev(&e, |x| matches!(x, SandboxEvent::HookBite { .. })), ev(&e, |x| matches!(x, SandboxEvent::HookOff { .. }))), (1, 1, 1)); assert_eq!(mag(&s), Some(2)); assert_eq!(count(&e, |e| matches!(e, GameEvent::Shot { .. })), 0, "no bullet");
    let p = s.actors[0].mv.pos; assert!(top > 22.0 && top < 34.0, "top speed {top}"); assert_eq!(s.actors[0].health, 100.0); println!("ends at {p}, top speed {top}"); assert!((p.y - Y - 12.0).abs() < 0.1, "stands on top of the wall: {p}");
}
#[test]
fn a_hook_low_in_a_high_wall_ends_there_without_harm() { let (mut s, mut sb) = rig(30.0, 3); let e = shoot(&mut sb, &mut s, vec3(0.0, Y + 6.0, -30.0), 260, |_, _, _| {}); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::HookOff { .. })), 1); let a = &s.actors[0]; assert!(a.mv.grounded && a.mv.pos.y < Y + 0.1 && a.health == 100.0) }
#[test]
fn a_miss_costs_nothing_and_the_next_shot_comes_soon() {
    let (mut s, mut sb) = rig(0.0, 3); let e = shoot(&mut sb, &mut s, vec3(0.0, Y + 60.0, -80.0), 80, |_, _, _| {}); assert_eq!((ev(&e, |x| matches!(x, SandboxEvent::HookMiss { .. })), mag(&s)), (1, Some(3))); assert_eq!(sb.bodies[0].busy, Busy::Free);
    let (mut s, mut sb) = rig(75.0, 3); shoot(&mut sb, &mut s, vec3(0.0, Y + 6.0, -75.0), 80, |_, _, _| {}); assert_eq!(mag(&s), Some(3), "out of reach"); let (mut s, mut sb) = rig(2.0, 3); shoot(&mut sb, &mut s, vec3(0.0, Y + 1.6, -2.0), 80, |_, _, _| {}); assert_eq!(mag(&s), Some(3), "too near");
}
#[test]
fn jumping_off_keeps_the_speed_even_with_forward_held() {
    let (mut s, mut sb) = rig(50.0, 3); let mut at = (0.0f32, 0.0f32); let e = shoot(&mut sb, &mut s, vec3(0.0, Y + 11.0, -50.0), 100, |s, t, i| { i.mv = vec2(0.0, 1.0); i.sprint = true; if t == 75 { i.jump_pressed = true; at.0 = s.actors[0].mv.vel.with_y(0.0).length() } if t == 97 { at.1 = s.actors[0].mv.vel.with_y(0.0).length() } });
    assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::HookOff { .. })), 1); assert!(at.0 > 20.0 && at.1 > at.0 * 0.85, "{at:?}");
}
#[test]
fn steering_swings_the_body_aside() {
    let end = |x: f32| { let (mut s, mut sb) = rig(50.0, 3); let mut far = 0.0f32; shoot(&mut sb, &mut s, vec3(0.0, Y + 11.0, -50.0), 90, |s, _, i| { i.mv = vec2(x, 0.0); if sb_busy(s) { far = s.actors[0].mv.pos.x } }); far };
    fn sb_busy(s: &Sim) -> bool { !s.actors[0].mv.grounded } let (l, m, r) = (end(-1.0), end(0.0), end(1.0)); println!("{l} {m} {r}"); assert!(l < m - 3.0 && r > m + 3.0);
}
#[test]
fn the_last_charge_takes_the_gun_along() { let (mut s, mut sb) = rig(30.0, 1); shoot(&mut sb, &mut s, vec3(0.0, Y + 8.0, -30.0), 200, |_, _, _| {}); assert_eq!(mag(&s), None); assert_eq!(s.actors[0].health, 100.0) }
#[test]
fn a_wall_built_across_the_line_cuts_it_and_dying_lets_go() {
    let (mut s, mut sb) = rig(50.0, 3); let e = play(&mut sb, &mut s, 70, |s, _, t, i| { if t < 6 { look_at(s, 0, vec3(0.0, Y + 11.0, -50.0), &mut i[0]) } i[0].fire_pressed = t == 3; i[0].fire = t == 3 }); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::HookBite { .. })), 1);
    let (mut a, mut ab) = rig(50.0, 3); let mut done = false; let e = play(&mut ab, &mut a, 45, |s, _, t, i| { if t < 6 { look_at(s, 0, vec3(0.0, Y + 11.0, -50.0), &mut i[0]) } i[0].fire_pressed = t == 3; i[0].fire = t == 3; let _ = &mut done; }); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::HookOff { .. })), 0);
    a.phys.add_all(&[Shape::boxy(vec3(0.0, 6.0, -44.0), vec3(8.0, 14.0, 0.2))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Piece(77)); let e = play(&mut ab, &mut a, 12, |_, _, _, _| {}); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::HookOff { .. })), 1, "cut");
    let (mut s, mut sb) = rig(50.0, 3); play(&mut sb, &mut s, 45, |s, _, t, i| { if t < 6 { look_at(s, 0, vec3(0.0, Y + 11.0, -50.0), &mut i[0]) } i[0].fire_pressed = t == 3; i[0].fire = t == 3 }); s.harm(0, None, 500.0, Vec3::ZERO, None, false); let e = play(&mut sb, &mut s, 5, |_, _, _, _| {}); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::HookOff { .. })), 1); assert_eq!(sb.bodies[0].busy, Busy::Free);
}
#[test]
fn another_item_in_hand_lets_go_at_once() { let (mut s, mut sb) = rig(50.0, 3); let e = shoot(&mut sb, &mut s, vec3(0.0, Y + 11.0, -50.0), 60, |_, t, i| if t == 45 { i.select_slot = Some(0) }); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::HookOff { .. })), 1); assert_eq!(s.actors[0].selected, 0) }
#[test]
fn wild_input_never_breaks_it() {
    let go = || { let (mut s, mut sb) = rig(25.0, 60000); let mut r = math::Rng::new(4); let mut h = vec![]; for _ in 0..40 { play(&mut sb, &mut s, 60, |_, _, _, i| { let q = &mut i[0]; if r.chance(0.1) { q.yaw += r.range(-2.0, 2.0) } q.pitch = r.range(-0.6, 1.2); q.mv = vec2(r.range(-1.0, 1.0), r.range(-1.0, 1.0)); q.fire = r.chance(0.4); q.fire_pressed = r.chance(0.1); q.jump_pressed = r.chance(0.05); q.crouch_pressed = r.chance(0.03); if r.chance(0.01) { q.select_slot = Some(r.below(2) as u8) } }); let m = &s.actors[0].mv; assert!(m.pos.is_finite() && m.vel.length() < 45.0, "{:?}", m.vel); assert!(m.pos.y > Y - 0.5); h.push(sb.hash()) } h }; assert_eq!(go(), go());
}
#[test]
fn a_bot_in_the_squall_pulls_itself_out() {
    let (mut s, mut sb) = rig(40.0, 3); s.actors.swap(0, 1); s.actors[0].id = 0; s.actors[1].id = 1; s.actors[1].slots[0].as_mut().unwrap().mag = 3; assert!(s.actors[0].bot || s.actors[1].bot); let k = 1; s.actors[k].bot = true; s.actors[0].bot = false; s.actors[k].in_storm = true; s.storm.next_center = vec2(0.0, -200.0); s.storm.next_radius = 20.0;
    let mut a = bots::Assist::new(&s); let mut far = 0.0f32; for _ in 0..400 { let mut i = idle(&s); s.actors[k].in_storm = true; a.run(&mut sb, &s, &mut i, &|_| true); sb.before(&mut s, &mut i); s.step(&i); sb.after(&mut s); s.events.clear(); far = far.max(-s.actors[k].mv.pos.z) } assert!(a.hooked >= 1, "used it"); assert!(far > 30.0, "{far}");
}
