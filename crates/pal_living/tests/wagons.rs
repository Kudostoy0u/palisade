//! Gritstone's Balance: one wagon goes up while the other comes down, with whoever and whatever stands on them.
mod common;
use common::*;
use pal_living::movers::*;
use LivingEvent as L;

const RISE: f32 = 20.4 / 46.0;
fn deck(x: f32, d: f32) -> Vec3 { vec3(x, 0.4 + d * RISE + 1.63, -d) }
/// The place as the island has it: track, lower wagon with letter box and locker, upper wagon with a block of stone.
fn balance(spots: &[Vec3]) -> Set {
    let still = |m: &str, p: Vec3| WorldObject { harvest: None, ..obj(m, p, 0.0) }; let mut w = world(vec![still("quill/balance_track", vec3(0.0, 0.15, 0.0)), still("quill/balance_wagon", vec3(1.9, 0.4 + 2.6 * RISE, -2.6)), still("quill/balance_wagon", vec3(-1.9, 0.4 + 40.0 * RISE, -40.0)), still("quill/cut_block", deck(-1.9, 40.0)), obj("clutter/mailbox", deck(1.9, 2.6) + vec3(0.5, 0.0, -0.3), 0.0)]);
    w.loot.push(LootSpot { pos: deck(1.9, 2.6) + vec3(-0.6, Y, -1.2), yaw: 0.3, kind: LootKind::Chest }); let mut t = set(w, spots); t.l.movers = Movers::new(&t.s, reg(), LIST); t
}
fn on_deck(t: &Set, i: usize) -> bool { let r = t.s.phys.raycast(t.pos(i) + Vec3::Y * 0.4, Vec3::NEG_Y, 0.8, |_| false); r.is_some_and(|h| matches!(h.owner, Owner::Object(1..=3))) }
#[test] fn one_goes_up_while_the_other_comes_down() {
    let mut t = balance(&[vec3(30.0, 0.0, 0.0)]); assert_eq!(t.l.movers.all.len(), 2); let home = [t.l.movers.all[0].now.pos, t.l.movers.all[1].now.pos]; let (chest, mut gap, mut step) = (t.s.chests[0].pos, 0.0f32, 0.0f32); let mut ends = vec![];
    for k in 0..60 * 100 { let was = t.l.movers.all[0].now.pos; t.wait(1); let (a, b) = (t.l.movers.all[0].now.pos, t.l.movers.all[1].now.pos); step = step.max(a.distance(was)); gap = gap.max(((a - home[0]) + (b - home[1])).length()); assert!((t.s.chests[0].pos - chest - (a - home[0])).length() < 0.02, "the locker stays on"); if t.l.movers.all[0].at == t.l.movers.all[0].by_len() && ends.is_empty() { ends.push(k); assert!((a - home[1]).xz().length() < 3.9 && (a.y - home[1].y).abs() < 0.01, "they have changed places") }
        // mailbox and block are where they are drawn, and solid there
        if k % 500 == 0 { for (o, m) in [(4u32, 0usize), (3, 1)] { let at = t.s.world.objects[o as usize].pos + t.l.movers.all[m].now.pos - home[m]; let h = t.s.phys.raycast(at + Vec3::Y * 3.0, Vec3::NEG_Y, 3.5, |_| false).expect("nothing there"); assert_eq!(h.owner, Owner::Object(o)); let mut seen = 0; let w = t.s.world.clone(); t.l.movers.draw(at, 100.0, 1.0, |d| if d.object == o { seen += 1; assert!(d.pos.distance(at) < 0.02) }, |i| w.objects.get(i as usize).map(|o| o.mesh)); assert_eq!(seen, 1) } } }
    println!("up after {:.0} s, {step:.4} m a tick, the two differ by {gap:.4} m; {} starts, {} rests", ends[0] as f32 * DT, t.count(|e| matches!(e, L::MoverStart { .. })), t.count(|e| matches!(e, L::MoverRest { .. }))); assert!(gap < 0.01 && step < 1.7 * DT); assert!(t.count(|e| matches!(e, L::MoverRest { .. })) >= 4 && t.count(|e| matches!(e, L::MoverHold { .. })) == 0);
}
#[test] fn people_ride_both_ways() {
    let mut t = balance(&[deck(1.9, 2.6) + Vec3::Z * 0.8, deck(-1.9, 40.0) + Vec3::Y * 1.2]); t.wait(30); assert!(on_deck(&t, 0) && on_deck(&t, 1)); let from = [t.pos(0), t.pos(1)]; while t.count(|e| matches!(e, L::MoverRest { .. })) < 2 { t.wait(1); assert!(t.s.tick < 6000) } let went = [t.pos(0) - from[0], t.pos(1) - from[1]];
    println!("up {:.2}, down {:.2}", went[0], went[1]); assert!((went[0].y - 37.4 * RISE).abs() < 0.05 && (went[1].y + 37.4 * RISE).abs() < 0.05); assert!(on_deck(&t, 0) && on_deck(&t, 1)); for a in &t.s.actors { assert_eq!((a.health, a.alive), (100.0, true)) }
    // and off again on foot, to the side: the rail there is low and in front stand locker and letter box
    t.run(120, |_, _, i| { for i in i { i.yaw = -std::f32::consts::FRAC_PI_2; i.mv = vec2(0.0, 1.0) } }); assert!(!on_deck(&t, 0));
}
#[test] fn it_waits_for_whoever_is_in_the_way_and_for_what_they_build() {
    for (x, d) in [(1.9f32, 20.0f32), (-1.9, 20.0)] { let mut t = balance(&[vec3(x, 0.15 + d * RISE + 0.3, -d)]); t.wait(60 * 40); let m = &t.l.movers.all; assert!(m[0].held && m[1].held && m[0].at == m[1].at, "both wait"); assert!(t.count(|e| matches!(e, L::MoverHold { .. })) >= 4); let p = t.pos(0); assert!(p.distance(vec3(x, p.y, -d)) < 0.05, "nobody pushed them"); let at = m[0].at; t.s.actors[0].mv.pos = vec3(30.0, Y, 0.0); t.wait(300); assert!(t.l.movers.all[0].at > at + 1.0) }
}
#[test] fn a_broken_letter_box_is_gone_and_nothing_else() {
    let mut t = balance(&[vec3(30.0, 0.0, 0.0)]); t.wait(60 * 20); t.s.harm_solid(Owner::Object(4), 1e6, Vec3::ZERO); t.wait(60 * 30); let w = t.s.world.clone(); let mut seen = vec![]; t.l.movers.draw(Vec3::ZERO, 200.0, 1.0, |d| seen.push(d.object), |i| w.objects.get(i as usize).map(|o| o.mesh)); seen.sort(); assert_eq!(seen, [1, 2, 3]); assert!(t.s.objects[4].colliders.is_empty()); assert_eq!(t.count(|e| matches!(e, L::MoverHold { .. })), 0);
}
#[test] fn a_crowd_on_the_track_comes_to_no_harm() {
    // eight people without manners run about on and round the track for five minutes
    let run = |seed: u64, moves: bool| { let spots: Vec<Vec3> = (0..8).map(|k| { let d = 4.0 + k as f32 * 4.5; vec3(if k % 2 == 0 { 1.9 } else { -1.9 }, 0.5 + d * RISE + 1.9, -d) }).collect(); let mut t = balance(&spots); if !moves { t.l.movers = Movers::new(&t.s, reg(), &[]) } let mut r = Rng::new(seed); let mut inp = t.idle(); let mut c = vec![]; let (mut deep, mut long, mut now, mut jump) = (0.0f32, 0u32, vec![0u32; 8], 0.0f32); let rr = pal_move::RADIUS;
        for _ in 0..60 * 300 { for (n, i) in inp.iter_mut().enumerate() { let p = t.pos(n); if r.chance(0.02) { i.yaw = if r.chance(0.6) { if r.chance(0.5) { 0.0 } else { std::f32::consts::PI } } else { r.range(-3.1, 3.1) }; i.mv = vec2(0.0, if r.chance(0.6) { 1.0 } else { 0.0 }); i.sprint = r.chance(0.4) } i.jump = r.chance(0.01); i.jump_pressed = i.jump; if p.x.abs() > 9.0 || p.z > 6.0 || p.z < -50.0 { t.s.actors[n].mv = pal_move::MoveState::spawn(spots[n] + Vec3::Y * (Y + 1.0), 0.0, MoveMode::Ground) } }
            for a in &mut t.s.actors { a.health = 100.0 } let was: Vec<Vec3> = t.s.actors.iter().map(|a| a.mv.pos).collect(); t.tick(&inp);
            for (n, a) in t.s.actors.iter().enumerate() { assert!(a.mv.pos.is_finite() && a.alive); jump = jump.max((a.mv.pos - was[n]).length()); // limit: unchanged; time counts from step height as in pal_move, depth from the soles, QA yes
                let mut into = |from: f32| { t.s.phys.capsule_contacts(a.mv.pos + Vec3::Y * (from + rr), a.mv.pos + Vec3::Y * (a.mv.height() - rr), rr, &mut c, |o| !matches!(o, Owner::Object(1..=4))); c.iter().filter(|k| k.nrm.y < 0.7).map(|k| k.depth).fold(0.0, f32::max) };
                deep = deep.max(into(0.0)); if into(pal_move::STEP_UP) > 0.05 { now[n] += 1; long = long.max(now[n]) } else { now[n] = 0 } } }
        let m = t.l.movers.all.first().map_or(0, |_| t.count(|e| matches!(e, L::MoverRest { .. })) / 2); println!("seed {seed} moving {moves}: {m} trips, deepest {:.0} mm, longest over 50 mm {long} ticks, largest step {jump:.2} m", deep * 1e3); (long, deep) };
    for seed in 1..=3 { let p = run(seed, false); let m = run(seed, true); assert!(m.0 <= p.0.max(60), "stuck for {} ticks", m.0); assert!(m.1 < p.1.max(0.3)) }
}
