//! How much does a plane decide? Whole offline matches with everything the game connects, and pilots who hunt all the time (pal_vehicle::hunter):
//! `cargo run --release -p pal_app --example plane_matches -- FIRST_SEED MATCHES PILOTS [1 = trace]`. Without pilots (0) it is the comparison.
use pal_ai::{AiConfig, AiDirector};
use pal_app::connect::Extra;
use pal_core::{vehicle::VehicleEvent, *};
use pal_sim::{Phase, Sim, SimConfig};
use pal_vehicle::hunter::Hunter;
use std::sync::{atomic::{AtomicU64, Ordering}, Mutex};

#[derive(Default, Clone, Copy)]
struct Tally { out: u32, by_plane: u32, on_foot: u32, won: u32, flown: u32, aloft: f32, shots: u32, hits: u32, hurt: f32, runs: u32, lost_aboard: u32, jumped: u32, wrecks: u32, length: f32, best: u32 }
fn main() {
    let arg: Vec<u64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let (first, n, pilots) = (arg.first().copied().unwrap_or(1), arg.get(1).copied().unwrap_or(4), arg.get(2).copied().unwrap_or(1) as usize);
    let mut reg = MeshRegistry::new(); pal_gear::register(&mut reg); pal_props::register(&mut reg); pal_build::register(&mut reg); pal_vehicle::models::register(&mut reg); pal_sandbox::register(&mut reg);
    pal_living::models::register(&mut reg); pal_living::shards::register(&mut reg); pal_world::register(&mut reg);
    let mut world = pal_world::generate(pal_world::ISLAND_SEED, &reg); pal_living::furnish(&mut world, &reg, pal_world::ISLAND_SEED); let world = std::sync::Arc::new(world);
    let next = AtomicU64::new(0); let all = Mutex::new(vec![]); let threads = std::thread::available_parallelism().map_or(4, |t| t.get()).min(12);
    std::thread::scope(|s| for _ in 0..threads { s.spawn(|| loop { let k = next.fetch_add(1, Ordering::Relaxed); if k >= n { break } let t = one(&world, &reg, first + k, pilots, arg.len() > 3);
        println!("seed {:3}: {:4.0} s, out {:2}, by plane {:2} (most by one {}), pilots on foot {:2}, flown {}, aloft {:4.0} s, runs {:3}, shots {:4}, near {:3}, damage {:4.0}, died aboard {}, jumped {}, wrecks {}, won {}", first + k, t.length, t.out, t.by_plane, t.best, t.on_foot, t.flown, t.aloft, t.runs, t.shots, t.hits, t.hurt, t.lost_aboard, t.jumped, t.wrecks, t.won);
        if let Ok(mut a) = all.lock() { a.push(t) } }); });
    let a = all.into_inner().unwrap_or_default(); let sum = |f: fn(&Tally) -> u32| a.iter().map(f).sum::<u32>(); let (out, plane) = (sum(|t| t.out), sum(|t| t.by_plane));
    println!("ALL {} matches, {pilots} pilots each: {plane} of {out} eliminations from a plane = {:.1} %; most in one match by one pilot {}; matches won by a pilot {} ({:.0} % of matches, {:.1} % of pilots; by chance 2.0 %); flown {}, aloft {:.0} s each, died aboard {}, jumped {}, wrecks {}; damage by guns {:.0} a flight; length {:.0} s",
        a.len(), 100.0 * plane as f32 / out.max(1) as f32, a.iter().map(|t| t.best).max().unwrap_or(0), sum(|t| t.won), 100.0 * sum(|t| t.won) as f32 / a.len().max(1) as f32, 100.0 * sum(|t| t.won) as f32 / sum(|t| t.flown).max(1) as f32, sum(|t| t.flown), a.iter().map(|t| t.aloft).sum::<f32>() / sum(|t| t.flown).max(1) as f32, sum(|t| t.lost_aboard), sum(|t| t.jumped), sum(|t| t.wrecks), a.iter().map(|t| t.hurt).sum::<f32>() / sum(|t| t.flown).max(1) as f32, a.iter().map(|t| t.length).sum::<f32>() / a.len().max(1) as f32);
}
fn one(world: &std::sync::Arc<WorldData>, reg: &MeshRegistry, seed: u64, pilots: usize, trace: bool) -> Tally {
    let mut sim = Sim::new(world.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); sim.blow_steps = true; for a in &mut sim.actors { a.bot = true }
    let mut extra = Extra::new(&mut sim, reg, seed); let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed ^ 0xA1); extra.attach(&sim, Some(&mut ai)); ai.set_crops(pal_core::crops::CropMap::new(&sim.world, reg));
    let mut inputs = vec![InputFrame::default(); sim.actors.len()]; let mut t = Tally::default();
    // actors 1, 2, ...: each takes the nearest free plane as soon as he has stood on the ground for a while, and only once
    let mut who: Vec<(ActorId, Hunter, u32, bool, u32)> = (1..=pilots as u32).map(|i| (i, Hunter::default(), 0, false, 0)).collect();
    for tick in 0..60 * 1500u32 {
        ai.think(&sim, &mut inputs); extra.think(&sim, &mut inputs, Some(&ai));
        let mut aboard = vec![false; sim.actors.len()];
        if let Some(l) = &mut extra.vehicle {
            for (id, h, wait, had, _) in &mut who { let k = *id as usize;
                if l.v.pilot(*id).is_some() { let team = l.v.team.clone(); if let Some((c, a)) = l.v.pilot(*id) { inputs[k] = h.input(&sim, c, a, |o| team.get(o as usize) != team.get(k)); aboard[k] = true; t.aloft += if a.mode == pal_vehicle::fly::Mode::Air { 1.0 / 60.0 } else { 0.0 } } continue }
                let x = &sim.actors[k]; if *had || !x.alive || x.mv.mode != MoveMode::Ground || sim.phase != Phase::Playing { continue } *wait += 1; if *wait < 60 * 20 { continue }
                let p = x.mv.pos; let free = l.v.cars.iter().filter(|c| c.kind == VehicleKind::Plane && !c.wreck() && !c.occupied()).min_by(|a, b| a.body.pos.distance_squared(p).total_cmp(&b.body.pos.distance_squared(p))).map(|c| c.id);
                if let Some(c) = free { if l.v.board(&mut sim, c, *id, Some(0)) { *had = true; t.flown += 1 } } }
        }
        if trace && tick % 30 == 0 { if let Some(l) = &extra.vehicle { for w in &who { if let Some((c, a)) = l.v.pilot(w.0) { println!("  {seed} t {:4.0} {:?} {:?} at {:4.0} {:4.0} {:4.0} up {:3.0} speed {:2.0} plane {:.2} pilot {:3.0} heat {:.1}", tick as f32 / 60.0, a.mode, w.1.does, a.pos.x, a.pos.y, a.pos.z, a.pos.y - sim.phys.ground(a.pos.x, a.pos.z), a.speed, c.health / c.spec().health, sim.actors[w.0 as usize].health, c.guns.heat) } } } }
        extra.before(&mut sim, &mut inputs); sim.step(&inputs); let from: Vec<f32> = sim.actors.iter().map(|a| a.health + a.shield).collect(); extra.after(&mut sim, Some(&mut ai)); let fired = sim.events.iter().any(|e| matches!(e, GameEvent::Vehicle(VehicleEvent::Gun { .. })));
        if fired { t.hurt += sim.actors.iter().zip(&from).enumerate().filter(|(i, _)| !aboard[*i]).map(|(_, (a, f))| (f - a.health - a.shield).max(0.0)).sum::<f32>() }
        for e in &sim.events { match e {
            GameEvent::Eliminated { actor, by, .. } => { t.out += 1; if let Some(b) = by.filter(|b| b != actor) { if aboard.get(b as usize) == Some(&true) { t.by_plane += 1; if let Some(w) = who.iter_mut().find(|w| w.0 == b) { w.4 += 1 } } else if who.iter().any(|w| w.0 == b && w.3) { t.on_foot += 1 } } if aboard.get(*actor as usize) == Some(&true) { t.lost_aboard += 1 } }
            GameEvent::Vehicle(VehicleEvent::Gun { to, .. }) =>  { t.shots += 1; if sim.actors.iter().any(|x| (x.mv.pos + Vec3::Y * 0.9).distance(*to) < 1.3) { t.hits += 1 } } _ => {} } }
        if let Some(l) = &extra.vehicle { for w in &who { if aboard[w.0 as usize] && l.v.pilot(w.0).is_none() && sim.actors[w.0 as usize].alive { t.jumped += 1 } } }
        sim.events.clear(); t.length = tick as f32 / 60.0; if sim.alive() <= 1 || sim.phase == Phase::Over { break }
    }
    t.runs = who.iter().map(|w| w.1.runs).sum(); t.best = who.iter().map(|w| w.4).max().unwrap_or(0); t.won = u32::from(sim.alive() == 1 && who.iter().any(|w| w.3 && sim.actors[w.0 as usize].alive));
    t.wrecks = extra.vehicle.as_ref().map_or(0, |l| l.v.cars.iter().filter(|c| c.kind == VehicleKind::Plane && c.wreck()).count() as u32); t
}
