//! Do the things that stand about on the island stand in anybody's way? Fires, trampolines and blowholes against roads, doors, loot, parked cars and the runway, and whether a man gets away from
//! each of them on foot, from beside it and after a throw. `cargo run --release -p pal_sandbox --example stands [match seeds, 3] [world seed, 1]`; exit code 1 when something is wrong.
use glam::*;
use pal_core::{phys::*, *};
use pal_sandbox::{launch::Spring, *};
use pal_sim::*;
use std::sync::Arc;
fn xz(v: Vec3) -> Vec2 { vec2(v.x, v.z) }
struct Stand { name: String, pos: Vec3, /// from its middle to its edge
    edge: f32, throws: bool }
/// Metres a man gets from `from` in two seconds of walking along `yaw`.
fn walk(s: &mut Sim, sb: &mut Sandbox, from: Vec3, yaw: f32, jump: bool) -> f32 {
    let g = s.phys.raycast(from + Vec3::Y * 2.5, Vec3::NEG_Y, 6.0, |_| false).map_or(from.y, |h| h.pos.y); let p = vec3(from.x, g + 0.05, from.z); s.actors[0].mv = pal_move::MoveState::spawn(p, yaw, MoveMode::Ground); s.actors[0].health = 100.0; s.actors[0].alive = true;
    run(s, sb, 120, InputFrame { yaw, mv: vec2(0.0, 1.0), jump, ..Default::default() }); xz(s.actors[0].mv.pos - p).length()
}
fn run(s: &mut Sim, sb: &mut Sandbox, n: usize, i: InputFrame) { for k in 0..n { let mut all = vec![InputFrame { jump: i.jump && k % 30 == 0, ..i }; 1]; all.resize(s.actors.len(), InputFrame::default()); sb.before(s, &mut all); s.step(&all); sb.after(s); s.events.clear() } }
fn main() {
    let arg = |k, d| std::env::args().nth(k).and_then(|s| s.parse().ok()).unwrap_or(d); let (seeds, world): (u64, u64) = (arg(1, 3), arg(2, 1)); let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_build::register(&mut r); pal_world::register(&mut r); pal_sandbox::register(&mut r); pal_vehicle::models::register(&mut r); let w = Arc::new(pal_world::generate(world, &r)); let mut bad = 0;
    let doors: Vec<Vec3> = w.objects.iter().filter(|o| pal_vehicle::spawn::is_door(&r.asset(o.mesh).name)).map(|o| o.pos).collect();
    for seed in 1..=seeds { let mut s = Sim::new(w.clone(), &r, &SimConfig { seed, bots: 1, ground_start: true }); let without = pal_vehicle::spawn::plan(seed, &s, &r).len(); s.phase = Phase::Playing; s.storm.active = false; let sites = Sites::plan(&w, &r, &s.phys, seed);
        let mut all: Vec<Stand> = sites.fires.iter().map(|f| Stand { name: "Fire".into(), pos: f.0, edge: 1.3, throws: false }).collect(); all.extend(sites.springs.iter().filter(|c| c.kind != Spring::Flue).map(|c| Stand { name: format!("{:?}", c.kind), pos: c.pos, edge: if c.kind == Spring::Trampoline { 2.0 } else { 1.7 }, throws: true }));
        all.extend(sites.barrels.iter().map(|b| Stand { name: "Barrel".into(), pos: b.pos, edge: 1.35, throws: false })); println!("  barrels at {:?}", sites.barrels.iter().map(|b| (b.pos.x as i32, b.pos.z as i32, b.lit)).collect::<Vec<_>>());
        let count = |k: &str| all.iter().filter(|a| a.name == k).count(); println!("seed {seed}: {} fires, {} trampolines, {} blowholes, {} updraught, {} barrels", count("Fire"), count("Trampoline"), count("Blowhole"), sites.springs.iter().filter(|c| c.kind == Spring::Flue).count(), count("Barrel"));
        let mut sb = Sandbox::with_sites(&mut s, sites, seed); let cars = pal_vehicle::spawn::plan(seed, &s, &r); println!("  parked vehicles {} (without us {without}); records for other machines {}, and {} for each person", cars.len(), (0..sb.told_len()).filter(|&k| sb.told_person(k).is_none()).count(), (0..sb.told_len()).filter(|&k| sb.told_person(k) == Some(0)).count()); s.actors[1].mv = pal_move::MoveState::spawn(vec3(0.0, 400.0, 0.0), 0.0, MoveMode::Ground);
        let mut least = [f32::MAX; 3]; let mut caught = 0;
        for a in &all { let t = &w.terrain; let road = (0..17).map(|k| { let p = xz(a.pos) + if k == 0 { Vec2::ZERO } else { Vec2::from_angle(k as f32 * 0.785) * if k < 9 { 1.0 } else { 2.0 } }; let q = ((p - t.hf.origin) / t.hf.spacing).round(); t.splat_b[q.y as usize * t.hf.n + q.x as usize][2] }).max().unwrap_or(0);
            let near = |v: &mut dyn Iterator<Item = Vec3>| v.filter(|d| (d.y - a.pos.y).abs() < 3.5).map(|d| xz(d - a.pos).length()).fold(f32::MAX, f32::min); let (door, loot, car) = (near(&mut doors.iter().copied()), near(&mut w.loot.iter().map(|l| l.pos)), near(&mut cars.iter().map(|c| c.pos))); for (l, v) in least.iter_mut().zip([door, loot, car]) { *l = l.min(v) }
            let top = s.phys.raycast(a.pos + Vec3::Y * 3.0, Vec3::NEG_Y, 5.0, |o| matches!(o, Owner::Prop(_))).map_or(a.pos.y, |h| h.pos.y) - a.pos.y;
            let mut say = |why: String| { bad += 1; println!("  WRONG {} at {:.0} {:.0}: {why}", a.name, a.pos.x, a.pos.z) };
            if road > 90 { say(format!("on a road ({road})")) } if door < a.edge + 3.0 { say(format!("{door:.1} m from a door")) } if loot < a.edge { say(format!("on loot, {loot:.1} m")) } if car < a.edge + 2.0 { say(format!("{car:.1} m from a parked car")) } if top.abs() > 0.12 { say(format!("ground {top:.2} m off")) }
            let strip = (0..=24).map(|k| xz(a.pos).distance(vec2(-785.0 + k as f32 * 10.125, 363.0))).fold(f32::MAX, f32::min); if strip < 30.0 { say(format!("{strip:.0} m from the middle of the runway")) }
            // from eight places round its edge: how many of eight ways lead away
            for k in 0..8 { let d = Vec2::from_angle(k as f32 * 0.785) * (a.edge + 0.35); let p = a.pos + vec3(d.x, 0.0, d.y); let ways = (0..8).filter(|y| walk(&mut s, &mut sb, p, *y as f32 * 0.785, false) > 4.0).count(); if ways < 2 { caught += 1; say(format!("only {ways} ways off from its {k}th side")) } }
            // out of the middle, walking and jumping
            if (0..8).all(|y| walk(&mut s, &mut sb, a.pos, y as f32 * 0.785, true) < 3.0) { caught += 1; say("nobody gets off its middle".into()) }
            // thrown up, down again, and away
            if a.throws { for y in 0..8 { let yaw = y as f32 * 0.785; walk(&mut s, &mut sb, a.pos + Vec3::Y * 0.5, yaw, true); for _ in 0..40 { if s.actors[0].mv.grounded || s.water_level(s.actors[0].mv.pos.x, s.actors[0].mv.pos.z).is_some() { break } run(&mut s, &mut sb, 15, InputFrame { yaw, ..Default::default() }) }
                let p = s.actors[0].mv.pos; if s.water_level(p.x, p.z).is_some_and(|l| l > p.y) { continue } if (0..8).all(|z| walk(&mut s, &mut sb, p, z as f32 * 0.785, true) < 3.0) { caught += 1; say(format!("thrown to {p:.0} and caught there")) } } }
        }
        println!("  nearest door {:.1} m, loot {:.1} m, parked car {:.1} m; caught {caught}", least[0], least[1], least[2]);
    }
    // four minutes of a match: does a bot stand at one of them and not get on?
    { let mut s = Sim::new(w.clone(), &r, &SimConfig { seed: 1, bots: 49, ground_start: false }); let sites = Sites::plan(&w, &r, &s.phys, 1); let all: Vec<Vec3> = sites.fires.iter().map(|f| f.0).chain(sites.springs.iter().map(|c| c.pos)).chain(sites.barrels.iter().map(|b| b.pos)).collect(); let mut sb = Sandbox::with_sites(&mut s, sites, 1); let mut help = bots::Assist::new(&s);
        let mut ai = pal_ai::AiDirector::new(&s, pal_ai::AiConfig { skill: 0.5 }, 9); let mut i = vec![InputFrame::default(); s.actors.len()]; let mut held: Vec<(Vec3, u32)> = vec![(Vec3::ZERO, 0); s.actors.len()]; let (mut near, mut most) = (0u32, 0u32);
        for _ in 0..60 * 240 { ai.think(&s, &mut i); help.run(&mut sb, &s, &mut i, &|k| ai.is_calm(k)); sb.before(&mut s, &mut i); s.step(&i); sb.after(&mut s); s.events.clear();
            for (a, h) in s.actors.iter().zip(&mut held) { let p = a.mv.pos; if !a.alive || p.distance(h.0) > 2.0 { *h = (p, 0); continue } if all.iter().any(|q| q.distance(p) < 3.0) && !sb.fires.warms(p) { h.1 += 1; near += 1; if h.1 > most { most = h.1 } if h.1 == 60 * 25 { bad += 1; println!("  WRONG bot {} has stood 25 s at {p:.0}", a.id) } } } }
        println!("bots: {:.0} s in all within 3 m of one, longest on one spot {:.1} s", near as f32 / 60.0, most as f32 / 60.0) }
    println!("{bad} wrong"); if bad > 0 { std::process::exit(1) }
}
