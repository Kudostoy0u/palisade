mod common;
mod script;
use common::*;
use pal_core::*;
use pal_sim::*;
use script::Script;
use std::{sync::Arc, time::Instant};
use GameEvent as E;

fn play(seed: u64, bots: u32, ground: bool, max: usize, mut f: impl FnMut(&Sim, &[GameEvent])) -> (Sim, f32, f32) {
    let r = reg(); let w = Arc::new(world(&r, true)); let mut s = Sim::new(w, &r, &SimConfig { seed, bots, ground_start: ground }); let mut sc = Script::new(s.actors.len(), seed); let mut inp = vec![InputFrame::default(); s.actors.len()];
    let (mut tot, mut worst, mut n) = (0.0, 0.0f32, 0);
    while s.phase != Phase::Over && n < max { sc.think(&s, &mut inp); let t = Instant::now(); s.step(&inp); let ms = t.elapsed().as_secs_f32() * 1e3; tot += ms; worst = worst.max(ms); n += 1; f(&s, &s.events); s.events.clear(); }
    let avg = tot / n.max(1) as f32; (s, avg, worst)
}
fn hash(s: &Sim) -> u64 {
    let mut h = 0xcbf29ce484222325u64; let mut add = |x: u64| { h ^= x; h = h.wrapping_mul(0x100000001b3); };
    for a in &s.actors { for v in [a.mv.pos.x, a.mv.pos.y, a.mv.pos.z, a.health, a.shield, a.damage_dealt] { add(v.to_bits() as u64) } add(a.kills as u64 | (a.shots as u64) << 32); for q in a.slots.iter().flatten() { add(q.item as u64 | (q.count as u64) << 8 | (q.mag as u64) << 32) } }
    for p in &s.pickups { add(p.id as u64); add(p.pos.x.to_bits() as u64) } add(s.build.pieces.len() as u64); add(s.projectiles.len() as u64); h
}

#[test] fn full_match_from_lobby_to_winner() {
    let mut places = vec![]; let mut kills = 0; let (mut flight, mut jumps, mut won) = (false, 0, 0); let mut kinds = std::collections::BTreeMap::<String, u32>::new();
    let (s, avg, worst) = play(11, 49, false, 60 * 60 * 20, |s, ev| for e in ev {
        *kinds.entry(format!("{e:?}").split([' ', '{']).next().unwrap().to_string()).or_default() += 1;
        match e { E::TransportStart => flight = true, E::TransportJump { .. } => jumps += 1, E::MatchWon { .. } => won += 1, E::Eliminated { actor, by, .. } => { places.push(s.actors[*actor as usize].place); kills += by.is_some() as u32 } _ => {} }
        for a in &s.actors { assert!(a.mv.pos.is_finite() && a.health >= 0.0 && a.health <= 100.0 && a.shield <= 100.0 && a.res.iter().chain(&a.ammo).all(|r| *r <= BULK_CAP)); }
    });
    println!("match over after {:.1} min, storm phase {}, {} kills, step avg {avg:.3} ms worst {worst:.2} ms\n{kinds:?}", s.time / 60.0, s.storm.phase, kills);
    assert!(flight && won == 1 && s.phase == Phase::Over, "phase {:?} alive {}", s.phase, s.alive()); assert_eq!(jumps, 50); assert_eq!(s.alive(), 1);
    let w = s.winner.unwrap() as usize; assert!(s.actors[w].alive && s.actors[w].place == 1); places.sort(); assert_eq!(places, (2..=50).collect::<Vec<_>>());
    assert_eq!(s.actors.iter().map(|a| a.kills).sum::<u32>(), kills);
}
#[test] fn deterministic() { let run = || { let mut hs = vec![]; let (s, ..) = play(5, 30, true, 60 * 60, |s, _| if s.tick % 300 == 0 { hs.push(hash(s)) }); hs.push(hash(&s)); hs }; let (a, b) = (run(), run()); assert_eq!(a, b); let (c, ..) = play(6, 30, true, 600, |_, _| {}); assert_ne!(hash(&c), a[1]); }
#[test] fn flight_leaves_everyone_on_the_ground() {
    let r = reg(); let w = Arc::new(world(&r, true)); let mut s = Sim::new(w, &r, &SimConfig { seed: 2, bots: 9, ground_start: false }); assert_eq!(s.phase, Phase::Lobby);
    let ev = run(&mut s, (LOBBY_SECS * 60.0) as usize + 60 * 6, |s, t, i| { i[0].jump_pressed = s.phase == Phase::Transport && s.transport.t > 5.0 && t % 2 == 0 && s.actors[0].mv.mode == MoveMode::Transport; }); assert_eq!(s.phase, Phase::Transport); assert_eq!(s.actors[0].mv.mode, MoveMode::Skydive); assert_eq!(s.actors[1].mv.mode, MoveMode::Transport); assert_eq!(count(&ev, |e| matches!(e, E::TransportJump { actor: 0, .. })), 1);
    let ev = run(&mut s, 60 * 75, |_, _, _| {}); assert!(s.actors.iter().all(|a| a.mv.mode == MoveMode::Ground && a.mv.grounded && a.health > 0.0), "{:?}", s.actors.iter().map(|a| a.mv.mode).collect::<Vec<_>>()); assert_eq!(count(&ev, |e| matches!(e, E::GliderOpen { .. })), 10); assert_eq!(s.phase, Phase::Playing); assert!(s.storm.active);
    assert_eq!(count(&ev, |e| matches!(e, E::Damage { .. })), 0);
}
#[test] fn storm_runs_all_phases_nested_and_leaves_a_winner() {
    let r = reg(); let w = Arc::new(world(&r, false)); let mut s = Sim::new(w, &r, &SimConfig { seed: 8, bots: 3, ground_start: true }); let mut last = s.storm; let mut n = 0; let mut supplies = 0; let mut warn = 0;
    while s.phase != Phase::Over && n < 60 * 60 * 18 { let i = idle(&s); s.step(&i); n += 1; let t = s.storm; if t.phase == last.phase && !last.shrinking { assert!(t.next_center.distance(last.center) + t.next_radius <= last.radius + 0.5 || t.phase == 0) } if t.phase != last.phase { assert_eq!(t.phase, last.phase + 1) } last = t; for e in s.events.drain(..) { match e { E::SupplySpawned { .. } => supplies += 1, E::StormWarning { .. } => warn += 1, _ => {} } } for a in s.actors.iter_mut() { if n < 60 * 890 { a.health = a.health.max(50.0).min(100.0) } } }
    assert!(s.winner.is_some(), "phase {} t {}", s.storm.phase, s.time); assert!(supplies >= 6 && warn >= 13, "{supplies} {warn}"); assert_eq!(STORM_PHASES.iter().map(|p| p.wait + p.shrink).sum::<f32>(), 945.0);
}
#[test] fn storm_bypasses_shield() { let mut s = arena(&[Vec3::ZERO, vec3(9., 0., 0.)]); s.storm.active = true; s.storm.center = vec2(500., 0.); s.storm.radius = 50.0; s.actors[0].shield = 50.0; let ev = run(&mut s, 121, |_, _, _| {}); assert_eq!((s.actors[0].health, s.actors[0].shield), (98.0, 50.0)); assert!(s.actors[0].in_storm); assert_eq!(count(&ev, |e| matches!(e, E::StormDamage { actor: 0 })), 2); }
#[test] fn hostile_input_is_harmless() { let mut s = arena(&[Vec3::ZERO, vec3(9., 0., 0.)]); run(&mut s, 5, |_, _, i| { i[0].yaw = f32::NAN; i[0].pitch = f32::INFINITY; i[0].mv = vec2(f32::NAN, 9.0); i[0].select_slot = Some(77); i[0].slot_delta = -128; i[0].fire = true; }); assert!(s.actors[0].mv.pos.is_finite() && s.actors[0].mv.yaw.is_finite()); s.step(&[]); }
#[test] fn perf_fifty_in_active_fights() {
    // Everybody on open ground within 45 m of each other, automatic weapons, building allowed, healed every tick: far denser than any real fight.
    let r = reg(); let w = Arc::new(world(&r, false)); let mut s = Sim::new(w, &r, &SimConfig { seed: 21, bots: 49, ground_start: true }); s.storm.active = false; let mut sc = Script::new(50, 4); let mut inp = vec![InputFrame::default(); 50];
    let k = [ItemKind::AssaultRifle, ItemKind::Smg, ItemKind::PumpShotgun, ItemKind::TacShotgun, ItemKind::Pistol];
    for res in [0, 100] {
    for i in 0..50 { arm(&mut s, i, k[i % 5]); s.actors[i].res = [res; 3]; let p = Vec2::from_angle(i as f32 * 2.4) * (i as f32 / 50.0).sqrt() * 45.0; s.actors[i].mv = pal_move::MoveState::spawn(vec3(p.x, Y, p.y), 0.0, MoveMode::Ground); }
    let mut v = vec![]; let (mut shots, mut rays) = (0, 0);
    for _ in 0..1800 { sc.think(&s, &mut inp); for a in &mut s.actors { a.health = 100.0; a.shield = 100.0; a.ammo = [200; 5]; } let t = Instant::now(); s.step(&inp); v.push(t.elapsed().as_secs_f32() * 1e3); for e in s.events.drain(..) { match e { E::Shot { .. } => shots += 1, E::Tracer { .. } => rays += 1, _ => {} } } }
    let avg = v.iter().sum::<f32>() / v.len() as f32; v.sort_by(f32::total_cmp); println!("perf ({res} of each material): avg {avg:.3} ms, p50 {:.3}, p99 {:.3}, max {:.3}; {shots} shots {rays} pellets, {} pieces, {} alive", v[900], v[1782], v[1799], s.build.pieces.len(), s.alive());
    assert_eq!(s.alive(), 50); assert!(res > 0 || shots > 3000, "not much of a fight: {shots}"); assert!(avg < 1.5, "budget: {avg}");
    }
}
#[test] fn perf_a_hundred_in_active_fights() {
    // Everybody on open ground within 45 m of each other, automatic weapons, building allowed, healed every tick: far denser than any real fight.
    let r = reg(); let w = Arc::new(world(&r, false)); let mut s = Sim::new(w, &r, &SimConfig { seed: 21, bots: 99, ground_start: true }); s.storm.active = false; let mut sc = Script::new(100, 4); let mut inp = vec![InputFrame::default(); 100];
    let k = [ItemKind::AssaultRifle, ItemKind::Smg, ItemKind::PumpShotgun, ItemKind::TacShotgun, ItemKind::Pistol];
    for res in [0, 100] {
    for i in 0..100 { arm(&mut s, i, k[i % 5]); s.actors[i].res = [res; 3]; let p = Vec2::from_angle(i as f32 * 2.4) * (i as f32 / 100.0).sqrt() * 45.0; s.actors[i].mv = pal_move::MoveState::spawn(vec3(p.x, Y, p.y), 0.0, MoveMode::Ground); }
    let mut v = vec![]; let (mut shots, mut rays) = (0, 0);
    for _ in 0..1800 { sc.think(&s, &mut inp); for a in &mut s.actors { a.health = 1e4; /* two pump hits in one tick are 200: nobody may go down here, this measures time */ a.shield = 100.0; a.ammo = [200; 5]; } let t = Instant::now(); s.step(&inp); v.push(t.elapsed().as_secs_f32() * 1e3); for e in s.events.drain(..) { match e { E::Shot { .. } => shots += 1, E::Tracer { .. } => rays += 1, _ => {} } } }
    let avg = v.iter().sum::<f32>() / v.len() as f32; v.sort_by(f32::total_cmp); println!("perf ({res} of each material): avg {avg:.3} ms, p50 {:.3}, p99 {:.3}, max {:.3}; {shots} shots {rays} pellets, {} pieces, {} alive", v[900], v[1782], v[1799], s.build.pieces.len(), s.alive());
    assert_eq!(s.alive(), 100); assert!(res > 0 || shots > 3000, "not much of a fight: {shots}"); assert!(avg < 2.0, "budget: {avg}");
    }
}

#[test]
fn each_passenger_can_thank_the_driver_once() {
    let r = reg();
    let mut s = Sim::new(Arc::new(world(&r, false)), &r, &SimConfig { seed: 7, bots: 1, ground_start: false });
    let events = run(&mut s, (LOBBY_SECS * 60.0) as usize + 60, |s, t, input| {
        if s.phase == Phase::Transport {
            input[0].use_pressed = t % 2 == 0;
            input[1].use_pressed = t % 2 == 1;
        }
    });
    for id in [0, 1] {
        assert_eq!(events.iter().filter(|e| matches!(e, E::DriverThanks { actor } if *actor == id)).count(), 1);
    }
}
