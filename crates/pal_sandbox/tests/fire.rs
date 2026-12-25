mod common;
use common::*;
use glam::*;
use pal_core::*;
use pal_sandbox::*;
use pal_sim::*;
const FAR: Vec3 = vec3(300.0, 0.0, 300.0);
fn ev(e: &[GameEvent], f: impl Fn(&SandboxEvent) -> bool) -> usize { count(e, |e| matches!(e, GameEvent::Sandbox(x) if f(x))) }
fn rig(at: &[Vec3]) -> (Sim, Sandbox) { let mut s = arena(at); let sites = Sites { fires: vec![(vec3(0.0, Y, 0.0), 0.3)], ..Default::default() }; let sb = Sandbox::with_sites(&mut s, sites, 1); (s, sb) }
fn press(s: &Sim, t: usize, i: &mut InputFrame, from: usize) { look_at(s, 0, vec3(0.0, Y + 0.4, 0.0), i); i.use_pressed = t == from; i.use_held = t >= from && t < from + 60 }
#[test]
fn it_costs_wood_warms_everybody_near_and_burns_down() {
    let (mut s, mut sb) = rig(&[vec3(0.0, 0.0, 1.6), vec3(2.0, 0.0, 0.0), vec3(6.0, 0.0, 0.0), FAR]); for a in &mut s.actors { a.health = 30.0 } s.actors[0].res[0] = 50;
    let e = play(&mut sb, &mut s, 100, |s, _, t, i| press(s, t, &mut i[0], 5)); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::FireLit { actor: 0, .. })), 1); assert_eq!(s.actors[0].res[0], 30); assert!(sb.hud(&s, 0).warm && sb.hud(&s, 1).warm && !sb.hud(&s, 2).warm);
    let e = play(&mut sb, &mut s, 1600, |_, _, _, _| {}); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::FireDown { .. })), 1); for k in 0..2 { let h = s.actors[k].health; assert!((88.0..92.0).contains(&h), "{h}") } assert_eq!(s.actors[2].health, 30.0);
}
#[test]
fn not_without_wood_and_not_twice_in_a_row() {
    let (mut s, mut sb) = rig(&[vec3(0.0, 0.0, 1.6), FAR]); s.actors[0].res[0] = 19; let e = play(&mut sb, &mut s, 100, |s, _, t, i| press(s, t, &mut i[0], 5)); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::FireLit { .. })), 0); assert_eq!(s.actors[0].res[0], 19);
    s.actors[0].res[0] = 100; play(&mut sb, &mut s, 100, |s, _, t, i| press(s, t, &mut i[0], 5)); assert_eq!(s.actors[0].res[0], 80);
    // lit already: no offer; burnt down: only after a rest
    let e = play(&mut sb, &mut s, 1700, |s, _, t, i| press(s, t % 100, &mut i[0], 5)); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::FireLit { .. })), 0); assert_eq!(s.actors[0].res[0], 80);
    let e = play(&mut sb, &mut s, 3700, |s, _, t, i| press(s, t % 100, &mut i[0], 5)); assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::FireLit { .. })), 1);
}
/// A barrel burns from the first tick, the cold one never, and both are as solid as they look.
#[test]
fn barrels_burn_and_stand_firm() {
    let mut s = arena(&[vec3(0.0, 0.0, 3.0), FAR]); let spot = |x: f32, lit| barrel::BarrelSpot { pos: vec3(x, Y, 0.0), yaw: 2.0, lit }; let mut sb = Sandbox::with_sites(&mut s, Sites { barrels: vec![spot(0.0, true), spot(12.0, false)], ..Default::default() }, 1);
    let mut v = vec![]; sb.ambience(Vec3::Y * Y, 60.0, |a| v.push(a)); assert_eq!(v.len(), 1); assert!(v[0].kind == AmbienceKind::Campfire && v[0].pos.distance(vec3(0.0, Y + 0.86, 0.0)) < 0.01 && v[0].size < 0.35, "{:?}", v[0].pos);
    let mut n = [0; 2]; sb.draw(Vec3::Y * Y, 60.0, |k, _, _, _| if k == models::BARREL { n[0] += 1 } else if k == models::BARREL + 1 { n[1] += 1 }); assert_eq!(n, [1, 1]);
    for _ in 0..120 { let mut i = vec![InputFrame { mv: vec2(0.0, 1.0), ..Default::default() }, InputFrame::default()]; sb.before(&mut s, &mut i); s.step(&i); sb.after(&mut s) } let p = s.actors[0].mv.pos; assert!(vec2(p.x, p.z).length() > 0.5, "walked into the barrel: {p}");
}
#[test]
fn a_hurt_bot_lights_it_and_stays() {
    let (mut s, mut sb) = rig(&[FAR, vec3(8.0, 0.0, 6.0)]); s.actors[1].bot = true; s.actors[1].health = 40.0; s.actors[1].res[0] = 60; let mut help = bots::Assist::new(&s); let mut e = vec![];
    for _ in 0..1500 { let mut i = vec![InputFrame::default(); 2]; help.run(&mut sb, &s, &mut i, &|_| true); sb.before(&mut s, &mut i); s.step(&i); sb.after(&mut s); e.append(&mut s.events); }
    assert_eq!(ev(&e, |x| matches!(x, SandboxEvent::FireLit { actor: 1, .. })), 1); println!("{} {}", s.actors[1].health, help.warmed); assert!(s.actors[1].health > 60.0, "{}", s.actors[1].health);
}
