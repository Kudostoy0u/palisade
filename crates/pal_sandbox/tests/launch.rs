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
    // a wall in the way: the picture of the pad stays on his side of it, and it may not stand there
    let wall = s.phys.add_all(&[Shape::boxy(vec3(0.0, 1.5, -1.2), vec3(6.0, 3.0, 0.1))], Vec3::Y * Y, Quat::IDENTITY, 1.0, phys::Owner::Piece(6)); for look in [-0.05, -0.3, -0.5, -0.9] { let (p, _, ok) = sb.pad_spot(&s, &a, 0.0, look); assert!(!ok && p.z > -1.2, "look {look}: {p} {ok}") } for c in wall { s.phys.remove(c) } assert!(sb.pad_spot(&s, &a, 0.0, -0.5).2);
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
#[test]
fn bots_glide_out_of_the_squall_and_towards_the_circle() {
    // in the Squall, hurt in a fight, and calm with a long way to go; the third argument is what the brain says about it
    for (case, storm, hurt) in [("squall", true, false), ("fight", false, true), ("way", false, false)] {
        let (mut s, mut sb) = rig(FAR, None); let k = 1; s.actors[k].mv.pos = vec3(0.0, Y, 0.0); arm(&mut s, k, ItemKind::LaunchPad); s.actors[k].slots[0].as_mut().unwrap().count = 2; s.actors[k].bot = true; s.actors[0].bot = false; s.actors[0].mv.pos = vec3(300.0, Y, 300.0);
        s.storm.active = !hurt; s.storm.next_center = vec2(0.0, -200.0); s.storm.next_radius = 20.0; let from = s.actors[k].mv.pos; let mut a = bots::Assist::new(&s); let (mut top, mut set, mut thrown, mut far) = (0.0f32, 0, 0, 0.0f32);
        for t in 0..900 { let mut i = idle(&s); s.actors[k].in_storm = storm && a.padded == 0; if hurt && t < 90 { s.actors[k].health = 40.0; s.actors[k].shield = 0.0; s.actors[k].last_damage_time = s.time } a.run(&mut sb, &s, &mut i, &|_| true); sb.before(&mut s, &mut i); s.step(&i); sb.after(&mut s);
            for e in &s.events { match e { GameEvent::Sandbox(SandboxEvent::PadPlaced { .. }) => set += 1, GameEvent::Sandbox(SandboxEvent::Launched { .. }) => thrown += 1, _ => {} } } s.events.clear(); let p = s.actors[k].mv.pos; top = top.max(p.y - Y); if a.padded == 0 { far = (p - from).xz().length() } if a.padded > 0 { break } }
        println!("{case}: {far} m, {top} m high"); assert_eq!((a.padded, set, thrown), (1, 1, 1), "{case}: {far} {top}"); assert!(far > 35.0 && top > 18.0, "{case}: {far} {top}"); assert!(s.actors[k].alive); if !hurt { assert!(s.actors[k].mv.pos.z < -35.0, "{case}: towards the circle, {}", s.actors[k].mv.pos) }
    }
}
