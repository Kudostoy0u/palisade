//! Loads on ropes: a shot that meets the rope lets them fall.
mod common;
use common::*;
use LivingEvent as L;

const LOAD: &str = "crane/load";
/// A load over open ground, 40 m of rope, and people: 0 shoots, 1 stands beneath, 2 stands five metres beside.
fn yard() -> Set { set(world(vec![obj(LOAD, Vec3::ZERO, 0.0)]), &[vec3(0.0, 0.0, 40.0), vec3(0.6, 0.0, 0.2), vec3(5.6, 0.0, 0.0)]) }
fn rope(t: &Set, y: f32) -> Vec3 { t.s.world.objects[0].pos + Vec3::Y * y }
/// As from somebody far off: the tracer is not joined to a crosshair.
fn shoot(t: &mut Set, at: Vec3) { let n = t.s.events.len(); let d = vec3(0.0, 0.0, 9.0); t.s.events.push(GameEvent::Tracer { actor: 0, item: ItemKind::Sniper, from: at + d, to: at - d }); let mut heard = Vec::with_capacity(8); t.l.loads.step(&mut t.s, n, true, &mut heard); t.ev.append(&mut t.s.events) }
fn fell(t: &Set) -> usize { t.count(|e| matches!(e, L::TreeDown { .. })) }

#[test] fn a_shot_through_the_rope_drops_it_once_and_only_on_who_stands_below() {
    let mut t = yard(); assert_eq!(t.l.loads.count(), 1); let r = rope(&t, 30.0); shoot(&mut t, r + Vec3::X * 0.5); assert!(!t.l.loads.falling(), "half a metre beside it"); let q = rope(&t, 14.0); shoot(&mut t, q + Vec3::Y * 0.4); assert!(!t.l.loads.falling(), "into the beams");
    shoot(&mut t, r); assert!(t.l.loads.falling() && !t.s.objects[0].alive); let mut n = 0; while t.l.loads.falling() && n < 200 { t.wait(1); n += 1 }
    println!("down after {n} ticks; health {:?}", t.s.actors.iter().map(|a| a.health).collect::<Vec<_>>()); assert!((50..90).contains(&n), "{n} ticks for 13 m"); assert_eq!(fell(&t), 1); assert!(!t.s.actors[1].alive && t.s.actors[2].alive && t.s.actors[2].health > 99.0);
    let crack = t.ev.iter().position(|e| matches!(e, GameEvent::Living(L::TreeCrack { .. }))).unwrap(); let gone = t.ev.iter().position(|e| matches!(e, GameEvent::ObjectDestroyed { object: 0, .. })).unwrap(); assert!(crack < gone);
    t.wait(60); shoot(&mut t, r); t.wait(60); assert_eq!(fell(&t), 1);
    let w = t.s.world.clone(); let mut seen: Vec<pal_living::Drawn> = vec![]; t.l.loads.draw(vec3(0.0, 2.0, 20.0), 60.0, 1.0, |d| seen.push(d)); assert_eq!(seen.len(), 8); let ground = w.objects[0].pos.y; assert!(seen.iter().all(|d| (d.pos.y - ground - 0.21).abs() < 0.3), "{:?}", seen.iter().map(|d| d.pos).collect::<Vec<_>>());
}
#[test] fn a_blast_at_the_rope_cuts_it_and_one_far_away_does_not() {
    for (d, cut) in [(1.5f32, true), (9.0, false)] { let mut t = yard(); let p = rope(&t, 28.0) + Vec3::X * d; let n = t.s.events.len(); t.s.events.push(GameEvent::Explosion { pos: p, radius: 4.0 }); let mut h = vec![]; t.l.loads.step(&mut t.s, n, true, &mut h); assert_eq!(t.l.loads.falling(), cut, "{d} m") }
}
/// A client is told that the object is gone and lets the same fall run, without harming anybody.
#[test] fn a_client_sees_the_same_fall_and_harms_nobody() {
    let mut t = yard(); let mut h = vec![]; let pos = t.s.world.objects[0].pos; t.s.events.push(GameEvent::ObjectDestroyed { object: 0, pos, half: Vec3::ONE, surface: Surface::Concrete }); t.l.loads.step(&mut t.s, 0, false, &mut h); assert!(t.l.loads.falling()); t.s.events.clear();
    let mut n = 0; while t.l.loads.falling() && n < 200 { t.l.loads.step(&mut t.s, 0, false, &mut h); n += 1 } assert!((50..90).contains(&n), "{n}"); assert!(t.s.actors.iter().all(|a| a.alive && a.health > 99.0));
}
