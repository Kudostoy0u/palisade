//! Playground swings and washing lines that move when they are shot, brushed or blown.
mod common;
use common::*;

const SEATS: &str = "clutter/swing_set"; const LINE: &str = "clutter/washing_line";
fn yard(m: &str) -> Set { set(world(vec![obj(m, Vec3::ZERO, 0.0)]), &[vec3(60.0, 0.0, 60.0)]) }
fn tick(t: &mut Set, e: Option<GameEvent>) { let n = t.s.events.len(); t.s.events.extend(e); t.l.swings.step(&t.s, n); t.s.events.clear() }
fn shot(z: f32, x: f32, y: f32) -> GameEvent { let p = vec3(x, Y + y, 0.0); GameEvent::Tracer { actor: 0, item: ItemKind::Pistol, from: p + Vec3::Z * z, to: p - Vec3::Z * z } }

#[test] fn the_pieces_make_up_the_whole() {
    for (m, n) in [(SEATS, 2usize), (LINE, 2)] { let a = reg().asset(reg().get(m).unwrap()); let p: Vec<_> = (0..=n).map(|k| reg().asset(reg().get(&format!("hung/{m}/{k}")).unwrap_or_else(|| panic!("{m} {k}")))).collect();
        for l in 0..a.lods.len() { let t: Vec<usize> = p.iter().map(|q| q.lods[l].tris()).collect(); println!("{m} lod {l}: {} = {t:?}", a.lods[l].tris()); assert_eq!(t.iter().sum::<usize>(), a.lods[l].tris()); assert!(t[1..].iter().all(|n| *n >= 4)) } }
}
#[test] fn a_shot_sets_only_the_seat_it_meets_going_and_it_calms_down() {
    let mut t = yard(SEATS); for _ in 0..60 { tick(&mut t, None) } assert!(!t.l.swings.all[0].moved);
    tick(&mut t, Some(shot(9.0, -0.72, 3.2))); assert!(!t.l.swings.all[0].moved, "over the bar"); tick(&mut t, Some(shot(9.0, -0.72, 0.5))); let s = &t.l.swings.all[0]; assert!(s.moved && s.parts[0].v > 0.8 && s.parts[1].v.abs() < 0.2, "{:?}", s.parts);
    let mut top = 0.0f32; for _ in 0..120 { tick(&mut t, None); top = top.max(t.l.swings.all[0].parts[0].a.abs()) } println!("swings {:.0} degrees", top.to_degrees()); assert!((0.3..1.16).contains(&top)); for _ in 0..60 * 60 { tick(&mut t, None) } assert!(t.l.swings.all[0].parts[0].a.abs() < 0.03);
    let mut hidden = vec![]; t.l.drain_visible(|o, on| hidden.push((o, on))); assert_eq!(hidden, [(0, false)]); let w = t.s.world.clone(); let mut n = 0; t.l.draw(&w, Vec3::Y * Y, 60.0, 0.5, |_| n += 1); assert_eq!(n, 3);
}
#[test] fn washing_flies_from_a_blast_and_from_somebody_running_through() {
    let mut t = yard(LINE); tick(&mut t, Some(GameEvent::Explosion { pos: vec3(0.0, Y + 1.0, 3.0), radius: 4.0 })); for _ in 0..12 { tick(&mut t, None) } let p = t.l.swings.all[0].parts; println!("blast: {p:?}"); assert!(p.iter().all(|h| h.a > 0.15), "away from the blast, towards -Z");
    let mut t = yard(LINE); for i in 0..30 { t.s.actors[0].mv.pos = vec3(0.8, Y, 1.6 - i as f32 * 0.1); t.s.actors[0].mv.vel = vec3(0.0, 0.0, -6.0); tick(&mut t, None) } let p = t.l.swings.all[0].parts; println!("runner: {p:?}"); assert!(t.l.swings.all[0].moved && p.iter().any(|h| h.a.abs() > 0.1));
}
