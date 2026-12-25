mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::{heap::Heap, *};
use pal_sim::*;
const FAR: Vec3 = vec3(300.0, 0.0, 300.0);
fn rig(at: Vec3, heap: bool) -> (Sim, Sandbox) { let mut s = arena(&[at, FAR]); for a in &mut s.actors { a.health = 100.0; a.shield = 0.0 } let sites = Sites { heaps: if heap { vec![Heap { pos: vec3(0.0, Y, 0.0), rot: Quat::IDENTITY }] } else { vec![] }, ..Default::default() }; let sb = Sandbox::with_sites(&mut s, sites, 1); (s, sb) }
fn drop_at(s: &mut Sim, p: Vec3, v: Vec3) { let m = &mut s.actors[0].mv; m.pos = p + Vec3::Y * Y; m.vel = v; m.grounded = false; m.fall_from = m.pos.y }
fn puffs(e: &[GameEvent]) -> usize { count(e, |e| matches!(e, GameEvent::Impact { surface: Surface::Foliage, .. })) }
/// From 13 m and from 40 m, into the thick of it, to its sides and where it is thinnest: no scratch, while the same fall beside it hurts.
#[test]
fn a_fall_into_leaves_does_not_hurt() {
    if !heap::ON { return } let h = Heap { pos: Vec3::ZERO, rot: Quat::IDENTITY }; let mut thin = 9.0f32;
    for up in [13.0f32, 24.0, 40.0] { for x in [-5.6f32, -4.0, 0.0, 3.0, 5.5] { for z in [-9.4f32, -7.0, -3.0, 0.0, 1.0] { let d = h.height(vec3(x, 0.0, z)); if d < 0.3 { continue } thin = thin.min(d);
        let (mut s, mut sb) = rig(Vec3::ZERO, true); drop_at(&mut s, vec3(x, up, z), Vec3::ZERO); let e = play(&mut sb, &mut s, 400, |_, _, _, _| {}); assert!(s.actors[0].mv.grounded); assert_eq!(s.actors[0].health, 100.0, "from {up} m at {x} {z}, {d:.2} m of leaves"); assert!((7..30).contains(&puffs(&e)), "{}", puffs(&e)) } } }
    assert!(thin < 1.6, "no thin place was tried: {thin}");
    let (mut s, mut sb) = rig(Vec3::ZERO, true); drop_at(&mut s, vec3(9.0, 13.0, 0.0), Vec3::ZERO); play(&mut sb, &mut s, 400, |_, _, _, _| {}); assert!(s.actors[0].health < 100.0, "beside the heap");
    let (mut s, mut sb) = rig(Vec3::ZERO, false); drop_at(&mut s, vec3(0.0, 13.0, 0.0), Vec3::ZERO); play(&mut sb, &mut s, 400, |_, _, _, _| {}); assert!(s.actors[0].health < 100.0, "no heap");
}
/// Every place where leaves are at least 0.3 m thick, at the speed people come from the inn's roof.
#[test]
fn no_gap_at_full_speed() {
    if !heap::ON { return } let h = Heap { pos: Vec3::ZERO, rot: Quat::IDENTITY }; let mut n = 0;
    for x in -13..=13 { for z in -21..=4 { for k in 0..3 { let end = vec3(x as f32 * 0.45, 0.0, z as f32 * 0.5); if h.height(end) < 0.3 { continue } let v = vec3(0.0, -24.0, -7.0); let (mut s, mut sb) = rig(Vec3::ZERO, true); let from = end - v * (0.25 + k as f32 * DT / 3.0); drop_at(&mut s, from, v); s.actors[0].mv.fall_from = Y + 30.0;
        play(&mut sb, &mut s, 60, |_, _, _, _| {}); if h.height(s.actors[0].mv.pos - Vec3::Y * Y) < 0.3 { continue } n += 1; assert_eq!(s.actors[0].health, 100.0, "at {end}") } } } assert!(n > 300, "{n}");
}
/// Crouched in the middle he is hidden, standing or at the edge he is not; walking through it is heard, sitting still is not.
#[test]
fn it_hides_whoever_crouches_and_rustles() {
    if !heap::ON { return } let (mut s, mut sb) = rig(vec3(0.0, 0.0, -1.0), true); play(&mut sb, &mut s, 60, |_, _, _, _| {}); assert!(!sb.hides(&s, 0)); play(&mut sb, &mut s, 60, |_, _, t, i| i[0].crouch_pressed = t == 3); 
    assert!(sb.hides(&s, 0) && !sb.hides(&s, 1) && !sb.hides(&s, 99)); assert!(sb.hidden(&s).iter().enumerate().all(|(i, h)| *h == (i == 0))); assert_eq!(puffs(&play(&mut sb, &mut s, 120, |_, _, _, _| {})), 0);
    let e = play(&mut sb, &mut s, 90, |_, _, _, i| i[0].mv = vec2(0.0, 1.0)); assert!((2..8).contains(&puffs(&e)), "{}", puffs(&e)); play(&mut sb, &mut s, 300, |_, _, _, i| i[0].mv = vec2(0.0, 1.0)); assert!(!sb.hides(&s, 0));
}
