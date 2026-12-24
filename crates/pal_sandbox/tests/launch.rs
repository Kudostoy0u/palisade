//! The grenade stands in for the Launch Pad.
mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::{launch::*, *};
use pal_sim::*;
const FAR: Vec3 = vec3(300.0, 0.0, 300.0);
fn ev(e: &[GameEvent], f: impl Fn(&SandboxEvent) -> bool) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(x) if f(x))) }
fn rig(at: Vec3, k: Option<Spring>) -> (Sim, Sandbox) {
    let mut s = arena(&[at, FAR]); let sites = Sites { springs: k.map(|kind| SpringSpot { kind, pos: vec3(0.0, Y, 0.0), yaw: 0.4 }).into_iter().collect(), ..Default::default() }; let mut sb = Sandbox::with_sites(&mut s, sites, 1); (s, sb)
}
#[test]
fn a_trampoline_throws_again_and_again_without_harm() {
    let (mut s, mut sb) = rig(vec3(0.0, 0.0, 4.0), Some(Spring::Trampoline)); let mut top = 0.0f32; let e = play(&mut sb, &mut s, 700, |s, _, t, i| { let p = s.actors[0].mv.pos; top = top.max(p.y - Y); if t < 200 && p.z > 0.6 { i[0].mv = vec2(0.0, 1.0); i[0].jump_pressed = p.z < 2.6 && s.actors[0].mv.grounded } });
    let n = ev(&e, |x| matches!(x, SandboxEvent::Launched { pad: false, .. })); println!("{n} bounces, {top} m"); assert!(n >= 3); assert!((7.5..12.0).contains(&top), "{top}"); assert_eq!(s.actors[0].health, 100.0);
}
#[test]
fn a_pad_is_set_down_throws_and_the_glider_opens() {
    let (mut s, mut sb) = rig(vec3(0.0, 0.0, 0.0), None); arm(&mut s, 0, ItemKind::LaunchPad); s.actors[0].slots[0].as_mut().unwrap().count = 2; let mut top = 0.0f32;
    let e = play(&mut sb, &mut s, 420, |s, sb, t, i| { let a = &s.actors[0]; if t < 40 { i[0].pitch = -0.5; i[0].fire = t == 20; i[0].fire_pressed = t == 20 } else if a.mv.pos.y < Y + 1.0 && a.mv.mode == MoveMode::Ground && t < 200 { i[0].mv = vec2(0.0, 1.0) } top = top.max(a.mv.pos.y - Y); if a.mv.vel.y < 2.0 && sb.hud(s, 0).glide { i[0].jump_pressed = true } });
    assert_eq!((ev(&e, |x| matches!(x, SandboxEvent::PadPlaced { .. })), ev(&e, |x| matches!(x, SandboxEvent::Launched { pad: true, .. })), count(&e, |e| matches!(e, GameEvent::GliderOpen { .. })), count(&e, |e| matches!(e, GameEvent::GrenadeThrown { .. }))), (1, 1, 1, 0)); assert_eq!(s.actors[0].slots[0].unwrap().count, 1); println!("pad: {top} m"); assert!((20.0..34.0).contains(&top), "{top}"); assert_eq!(s.actors[0].health, 100.0);
}
#[test]
fn a_blowhole_gurgles_blows_and_rests() {
    let (mut s, mut sb) = rig(vec3(0.5, 0.0, 0.3), Some(Spring::Blowhole)); let e = play(&mut sb, &mut s, 1250, |_, _, _, _| {}); let g = ev(&e, |x| matches!(x, SandboxEvent::Blowhole { jet: false, .. })); let j = ev(&e, |x| matches!(x, SandboxEvent::Blowhole { jet: true, .. })); assert!(g >= 2 && j >= 2, "{g} {j}"); assert!(ev(&e, |x| matches!(x, SandboxEvent::Launched { .. })) >= 1); assert_eq!(s.actors[0].health, 100.0);
}
#[test]
fn a_pad_needs_room_and_goes_with_what_it_stands_on() {
    let (mut s, mut sb) = rig(vec3(0.0, 0.0, 0.0), None); arm(&mut s, 0, ItemKind::LaunchPad); let a = s.actors[0].clone(); assert!(sb.pad_spot(&s, &a, 0.0, -0.5).2);
    let roof = s.phys.add_all(&[Shape::boxy(vec3(0.0, 3.0, -2.0), vec3(6.0, 0.2, 6.0))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Piece(5)); assert!(!sb.pad_spot(&s, &a, 0.0, -0.5).2, "a roof is in the way"); for c in roof { s.phys.remove(c) }
    let floor = s.phys.add_all(&[Shape::boxy(vec3(0.0, 0.3, -2.0), vec3(5.0, 0.2, 5.0))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Piece(6)); play(&mut sb, &mut s, 30, |_, _, t, i| { i[0].pitch = -0.5; i[0].fire = t == 20; i[0].fire_pressed = t == 20 }); assert_eq!(sb.springs.list.iter().filter(|d| !d.dead).count(), 1); for c in floor { s.phys.remove(c) }
    let e = play(&mut sb, &mut s, 40, |_, _, _, _| {}); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::PadBroken { .. })), 1); assert!(sb.springs.list[0].dead);
}
#[test]
fn pads_can_be_shot_to_pieces() {
    let (mut s, mut sb) = rig(vec3(0.0, 0.0, 9.0), Some(Spring::Pad)); arm(&mut s, 0, ItemKind::AssaultRifle); s.actors[0].slots[0].as_mut().unwrap().mag = 30; let e = play(&mut sb, &mut s, 240, |s, _, t, i| { look_at(s, 0, vec3(0.0, Y + 0.1, 0.0), &mut i[0]); i[0].ads = true; i[0].fire = t > 20; i[0].fire_pressed = t % 12 == 0 }); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::PadBroken { .. })), 1);
}
#[test]
fn every_model_named_here_exists() {
    let mut r = MeshRegistry::new(); pal_sandbox::register(&mut r); for (k, n) in [(models::CORD, "sandbox/grapple_cord"), (models::TRAMPOLINE, "sandbox/trampoline"), (models::BLOWHOLE, "sandbox/blowhole")] { assert_eq!(models::NAMES[k], n) }
    for n in models::NAMES { assert!(!n.starts_with("sandbox/") || r.get(n).is_some(), "{n}") } assert_eq!(models::NAMES.contains(&"gear/launch_pad"), kinds::HELD);
}
