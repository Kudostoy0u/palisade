//! One pane breaks, the roof follows.
mod common;
use common::*;
use pal_living::panes::*;
use std::sync::Arc;

fn regs() -> MeshRegistry { let mut r = fresh(); if r.get(PANE).is_none() { let a = r.asset(r.id("clutter/crate_wood")).clone(); r.add_lods(PANE, a.lods.iter().map(|m| (m.clone(), 200.0)).collect(), a.shapes.clone()); } r }
/// 24 panes in a slanting row, a gap of 5 m, and 4 more behind it.
fn roof() -> Set {
    let r = regs(); let d = vec3(0.8, 0.0, 0.6); let o: Vec<WorldObject> = (0..28).map(|i| WorldObject { mesh: r.id(PANE), ..obj("clutter/crate_wood", d * (i as f32 * 1.7 + if i >= 24 { 5.0 } else { 0.0 }) + Vec3::Y * 4.0, 0.0) }).collect();
    let mut s = Sim::new(Arc::new(world(o)), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); for (i, a) in s.actors.iter_mut().enumerate() { a.mv = pal_move::MoveState::spawn(d * (i as f32 * 8.0 + 4.0) + Vec3::Y * Y, 0.0, MoveMode::Ground); a.mv.grounded = true; a.bot = false } s.storm.active = false; s.events.clear(); let l = Living::new(&s, &r); Set { s, l, ev: vec![] }
}
fn standing(t: &Set) -> usize { t.s.objects.iter().filter(|o| o.alive).count() }
#[test] fn one_after_the_other_to_both_ends_and_no_farther() {
    let mut t = roof(); t.wait(30); assert_eq!(standing(&t), 28); let hp: Vec<f32> = t.s.actors.iter().map(|a| a.health).collect(); t.s.harm_solid(Owner::Object(10), 1e6, Vec3::ZERO); let mut most = 0; let mut ticks = 0; while standing(&t) > 4 && ticks < 600 { let was = standing(&t); t.wait(1); most = most.max(was - standing(&t)); ticks += 1 }
    println!("23 panes in {:.2} s, {most} at most in a tick", ticks as f32 * DT); assert_eq!(standing(&t), 4); let want = 13.0 / RATE / DT; assert!(most <= 2 && (ticks as f32 / want - 1.0).abs() < 0.15, "{ticks}, {want} expected"); t.wait(200); assert_eq!(standing(&t), 4, "the row behind the gap stays"); assert_eq!(hp, t.s.actors.iter().map(|a| a.health).collect::<Vec<_>>());
    let n = t.ev.iter().filter(|e| matches!(e, GameEvent::ObjectDestroyed { .. })).count(); assert_eq!(n, 24, "each pane is reported once");
}
#[test] fn a_pane_that_is_gone_already_does_not_stop_it() {
    let mut t = roof(); t.s.harm_solid(Owner::Object(23), 1e6, Vec3::ZERO); t.wait(1); t.s.harm_solid(Owner::Object(0), 1e6, Vec3::ZERO); t.wait(300); assert_eq!(standing(&t), 4);
}
/// The frame under some panes goes: they do not hang in the air for one moment, and the crack runs on from there.
#[test] fn panes_fall_with_their_frame() {
    let mut r = regs(); if r.get(FRAME).is_none() { let a = r.asset(r.id("clutter/crate_wood")).clone(); r.add_lods(FRAME, a.lods.iter().map(|m| (m.clone(), 200.0)).collect(), a.shapes.clone()); }
    let mut o: Vec<WorldObject> = (0..20).map(|i| WorldObject { mesh: r.id(PANE), ..obj("clutter/crate_wood", vec3(i as f32 * 1.1, 6.0, 0.0), 0.0) }).collect(); for i in 0..2 { o.push(WorldObject { mesh: r.id(FRAME), ..obj("clutter/crate_wood", vec3(4.95 + i as f32 * 11.0, 0.0, 0.0), 0.0) }) }
    let mut s = Sim::new(Arc::new(world(o)), &r, &SimConfig { seed: 3, bots: 1, ground_start: true }); for (i, a) in s.actors.iter_mut().enumerate() { a.mv = pal_move::MoveState::spawn(vec3(-9.0 - i as f32 * 2.0, Y, 9.0), 0.0, MoveMode::Ground); a.mv.grounded = true; a.bot = false } s.storm.active = false; let l = Living::new(&s, &r); let mut t = Set { s, l, ev: vec![] };
    let panes = |t: &Set, a: usize, b: usize| t.s.objects[a..b].iter().filter(|o| o.alive).count(); t.wait(20); assert_eq!(panes(&t, 0, 20), 20); t.s.harm_solid(Owner::Object(20), 1e6, Vec3::ZERO); t.wait(1);
    assert_eq!(panes(&t, 0, 10), 0, "nothing hangs over the lost frame"); assert_eq!(panes(&t, 10, 20), 10); t.wait(120); assert_eq!(panes(&t, 10, 20), 0); assert!(t.s.objects[21].alive, "the other frame stands");
}
/// A pane comes down as sheets that together are the pane.
#[test] fn a_pane_falls_in_large_sheets() {
    let o = obj(PANE, vec3(2.0, 5.0, 1.0), 0.6); let whole = reg().asset(o.mesh); let b = pal_living::shards::bits(reg(), &o); let area = |m: &MeshData| (0..m.tris()).map(|t| { let p = [0, 1, 2].map(|k| m.verts[m.idx[t * 3 + k] as usize].p()); let c = (p[1] - p[0]).cross(p[2] - p[0]) * 0.5; if c.normalize_or_zero().y > 0.7 { c.length() } else { 0.0 } }).sum::<f32>();
    let all: Vec<f32> = b.iter().map(|b| area(&reg().asset(b.mesh).lods[0])).collect(); println!("{} sheets, {:.2?} m2, of {:.2}", b.len(), all, 1.045 * 4.2); assert!((6..=10).contains(&b.len())); assert!((all.iter().sum::<f32>() / (1.045 * 4.2) - 1.0).abs() < 0.05); assert!(all.iter().all(|a| *a > 0.12), "a crumb");
    for b in &b { let q = o.rot.inverse() * (b.pos - o.pos); assert!(q.cmpge(whole.min - 0.02).all() && q.cmple(whole.max + 0.02).all() && b.half.max_element() < 0.85) }
}
