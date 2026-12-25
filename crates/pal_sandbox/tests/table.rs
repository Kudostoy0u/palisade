//! The Squall Table: only the one who stands there learns the circle after the next one, 15 s early, and it is the one that then comes.
mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::{table::*, *};
use pal_sim::*;

/// Actor 0 at the table, 1 out in the field, 2 a mate of nobody, also out there. The wall is moving and stops in `left` seconds.
fn rig(left: f32) -> (Sim, Sandbox) {
    let mut s = arena(&[Vec3::ZERO, vec3(60.0, 0.0, 0.0), vec3(0.0, 0.0, 70.0)]); let floor = s.actors[0].mv.pos;
    let sites = Sites { table: Some(TableSpot { floor, rot: Quat::IDENTITY, object: 0 }), ..Default::default() }; let mut sb = Sandbox::with_sites(&mut s, sites, 1); sb.tell();
    s.storm.active = true; s.storm.shrinking = true; s.storm.phase = 0; s.storm.timer = left; s.storm.next_center = vec2(100.0, -50.0); s.storm.from_center = Vec2::ZERO; s.storm.from_radius = 1500.0; s.storm.next_radius = STORM_PHASES[0].radius; (s, sb)
}
fn seen(e: &[GameEvent]) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(SandboxEvent::SquallSeen { .. }))) }

#[test]
fn it_shows_the_circle_that_comes_and_only_to_the_one_there() {
    let (mut s, mut sb) = rig(20.0); let e = play(&mut sb, &mut s, 240, |_, _, _, _| {}); assert_eq!((seen(&e), sb.hud(&s, 0).next_ring), (0, None), "too early"); assert_eq!(sb.table.lamp, 1.0, "the lamp is on already");
    let e = play(&mut sb, &mut s, 120, |_, _, _, _| {}); assert_eq!(seen(&e), 1); let r = sb.hud(&s, 0).next_ring.expect("sees it"); assert!(sb.hud(&s, 1).next_ring.is_none() && sb.hud(&s, 2).next_ring.is_none(), "nobody else");
    // he walks away and keeps it; the lamp goes out
    let away = s.actors[1].mv.pos + vec3(3.0, 0.0, 0.0); s.actors[0].mv.pos = away; play(&mut sb, &mut s, 180, |_, _, _, _| {}); assert_eq!(sb.hud(&s, 0).next_ring, Some(r)); assert_eq!(sb.table.lamp, 0.0);
    play(&mut sb, &mut s, 800, |_, _, _, _| {}); assert!(!s.storm.shrinking && s.storm.phase == 1); assert!(s.storm.next_center.distance(r.0) < 1e-3 && s.storm.next_radius == r.1, "{:?} came, {r:?} was shown", (s.storm.next_center, s.storm.next_radius)); assert_eq!(sb.hud(&s, 0).next_ring, None, "now everybody sees it");
}
#[test]
fn the_same_circles_come_whether_somebody_looks_or_not() {
    let run = |there: bool| { let (mut s, mut sb) = rig(16.0); if !there { s.actors[0].mv.pos.x += 30.0 } play(&mut sb, &mut s, 1000, |_, _, _, _| {}); (s.storm.next_center, sb.table.lamp) }; let (a, b) = (run(true), run(false)); assert_eq!(a.0, b.0); assert!(a.1 > 0.9 && b.1 == 0.0);
}
#[test]
fn the_needle_swings_over_the_place_and_settles() {
    let (mut s, mut sb) = rig(14.9); let tip = |sb: &Sandbox, s: &Sim| { let mut p = Vec3::ZERO; sb.draw(s.actors[0].mv.pos, 50.0, |k, at, q, _| if k == models::NEEDLE { let d = q * Vec3::NEG_Y; p = (at + d * (1.6 / -d.y)) - s.actors[0].mv.pos }); vec2(p.x, p.z) / 2.98 * 1950.0 };
    play(&mut sb, &mut s, 30, |_, _, _, _| {}); let to = sb.hud(&s, 0).next_ring.unwrap().0; let mut far = 0.0f32; for _ in 0..120 { play(&mut sb, &mut s, 1, |_, _, _, _| {}); far = far.max(tip(&sb, &s).distance(to)) } play(&mut sb, &mut s, 660, |_, _, _, _| {}); let d = tip(&sb, &s).distance(to); println!("swings {far:.0} m of world off, rests {d:.0} m off"); assert!(far > 30.0 && d < 12.0, "{far} {d}");
}
#[test]
fn online_only_he_is_told() {
    let (mut s, mut sb) = rig(14.9); play(&mut sb, &mut s, 30, |_, _, _, _| {}); let r = sb.hud(&s, 0).next_ring.unwrap(); let n = sb.told_len(); let mut to = vec![]; for k in 0..n { let (c, t) = sb.told(k); if c > 0 && t.num[0] >= 1.0 && sb.told_only(k).is_some() && t.bits == 0 && t.num[1..3] == [r.0.x, r.0.y] { to.push((sb.told_only(k), k, t)) } } assert_eq!(to.len(), 1); assert_eq!(to[0].0, Some(0));
    let (mut c, mut cb) = rig(14.4); cb.set_told(&mut c, to[0].1, &to[0].2, 0.0); let q = cb.hud(&c, 0).next_ring.expect("arrived"); assert!(q.0.distance(r.0) < 1.0 && q.1 == r.1);
    for bad in [f32::NAN, f32::INFINITY, -5.0, 1e30] { cb.set_told(&mut c, to[0].1, &Told { num: [bad; 6], bits: 255 }, 0.0); cb.hud(&c, 0); }
}
