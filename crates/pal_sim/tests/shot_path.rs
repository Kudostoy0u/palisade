//! `Sim::shot_path`: the sign "your own cover stops this shot" tells the truth and stays steady at an edge.
mod common;
use common::*;
use pal_build::{Placement, SlotKey};
use pal_core::{phys::HeightField, *};
use pal_sim::*;

/// Player 0 behind a metal wall with a door in it (x 0..5, z = 0), actor 1 beyond it, everything on flat ground at 4 m.
fn rig(ghost: Option<Vec3>) -> Sim {
    let r = reg(); let mut w = world(&r, false); w.terrain.hf = HeightField::flat(65, 32.0, 4.0);
    let mut s = Sim::new(std::sync::Arc::new(w), &r, &SimConfig { seed: 3, bots: 2, ground_start: true }); s.storm.active = false;
    let id = s.build.place(&Placement { key: SlotKey::wall(ivec3(0, 1, 0), 0), rot: 0, valid: true }, Resource::Metal, 0, &mut s.phys).unwrap(); assert!(s.build.apply_edit(id, 1 << 1 | 1 << 4, &mut s.phys));
    for (i, p) in [(0, vec3(2.5, 4.0, 1.5)), (1, vec3(2.5, 4.0, -13.0)), (2, ghost.unwrap_or(vec3(90.0, 4.0, 90.0)))] { s.actors[i].mv = pal_move::MoveState::spawn(p, 0.0, MoveMode::Ground); s.actors[i].mv.grounded = true }
    arm(&mut s, 0, ItemKind::AssaultRifle); s
}
fn stand(s: &mut Sim, x: f32, fire: bool) -> bool {
    s.actors[0].mv.pos = vec3(x, 4.0, 1.5); s.actors[0].mv.vel = Vec3::ZERO; let mut i = [InputFrame::default(); 3]; aim_at(s, 0, 1, &mut i[0]); i[0].fire = fire; i[0].fire_pressed = fire; s.step(&i); s.shot_path(0).unwrap().2
}
#[test] fn it_says_what_the_next_shot_does() {
    let (mut stopped, mut free) = (0, 0);
    for k in 0..=70 { let x = 0.2 + k as f32 * 0.05; let mut s = rig(None); for _ in 0..40 { stand(&mut s, x, false); } let (want, end, stop) = s.shot_path(0).unwrap(); if want.z > -12.0 { continue } // the crosshair itself is on the wall
        s.events.clear(); stand(&mut s, x, true); let hit = s.events.iter().any(|e| matches!(e, GameEvent::Damage { target: 1, .. })); let near = end.distance(s.actors[0].center()) < 3.0;
        if stop { stopped += 1; assert!(!hit && near, "x {x}: stopped at {end}, yet hit {hit}") } else { free += 1; assert!(hit, "x {x}: free, but no hit") } }
    println!("shot path: {free} free, {stopped} stopped by the own wall"); assert!(free > 3 && stopped > 3);
}
#[test] fn it_does_not_flicker_at_an_edge() {
    let mut s = rig(None); for _ in 0..40 { stand(&mut s, 2.5, false); }
    // walk along the wall in steps of 2 mm: the answer changes once on the way into the door and once on the way out
    let xs = || (0..=1700).map(|k| 0.2 + k as f32 * 0.002); let mut edge = vec![]; let mut was = stand(&mut s, 0.2, false);
    for x in xs() { let now = stand(&mut s, x, false); if s.shot_path(0).unwrap().0.z > -12.0 { was = now; continue } if now != was { edge.push((x, now)); was = now } }
    println!("shot path: changes at {edge:?}"); assert!((1..=2).contains(&edge.len()), "{edge:?}");
    // tremble by a centimetre round the place where it became free
    for (x, _) in edge { stand(&mut s, x - 0.3, false); stand(&mut s, x + 0.3, false); let mut n = 0; let mut was = stand(&mut s, x, false); for t in 0..120 { let now = stand(&mut s, x + if t % 2 == 0 { 0.01 } else { -0.01 }, false); n += (now != was) as u32; was = now } assert!(n <= 1, "{n} changes at x {x}") }
}
/// Somebody who runs through the line is not cover.
#[test] fn people_are_not_cover() { let mut s = rig(None); for _ in 0..40 { stand(&mut s, 2.5, false); } assert!(!s.shot_path(0).unwrap().2);
    let mut s = rig(Some(vec3(2.6, 4.0, -4.0))); for _ in 0..40 { stand(&mut s, 2.5, false); } assert!(!s.shot_path(0).unwrap().2) }
