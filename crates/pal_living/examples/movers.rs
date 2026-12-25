//! Every mover of the real island for one full round with nobody near: how far it gets, where it has to stop and for what, how much it tilts.
//! `cargo run --release -p pal_living --example movers`
use pal_core::{phys::*, *};
use pal_living::{movers::*, *};
use pal_sim::*;
use std::sync::Arc;
fn main() {
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); pal_living::models::register(&mut reg); pal_living::shards::register(&mut reg); pal_build::register(&mut reg); pal_world::proxy::fill(&mut reg);
    let mut w = pal_world::generate(1, &reg); furnish(&mut w, &reg, 1); let w = Arc::new(w); let mut s = Sim::new(w.clone(), &reg, &SimConfig { seed: 1, bots: 1, ground_start: true }); s.storm.active = false; let mut l = Living::new(&s, &reg); l.movers = Movers::new(&s, &reg, LIST);
    println!("{} movers of {} in the list", l.movers.all.len(), LIST.len()); let inp = vec![InputFrame::default(); s.actors.len()]; for a in &mut s.actors { a.mv.pos = vec3(900.0, 300.0, 900.0); a.health = 1e9 }
    for m in &l.movers.all { let o = &w.objects[m.object as usize]; println!("{}: placed at {:.2}, takes its place at {:.2} ({:.2} m away)", m.spec.mesh, o.pos, m.now.pos, o.pos.distance(m.now.pos)) }
    { let f = &l.animals.flocks; println!("gulls: {} flocks, {} on roofs; {:?}", f.len(), f.iter().filter(|f| f.at.y > 4.0).count(), f.iter().map(|f| f.at.round().as_ivec3().to_array()).collect::<Vec<_>>()) } let t0 = std::time::Instant::now(); let again = animals::Animals::new(&s, &reg); println!("gulls find their places in {:.0} ms, {}", t0.elapsed().as_secs_f32() * 1e3, again.flocks.len());
    let ids: Vec<u32> = l.movers.all.iter().map(|m| m.object).collect(); for o in &ids { l.movers.pull(&mut s, 0, *o) }
    let whole = l.movers.all.iter().map(|m| m.whole()).fold(0.0, f32::max); println!("way of the rounds: {whole:.0} m of {:.0} planned", l.movers.all.iter().map(|m| m.planned()).fold(0.0, f32::max)); l.harvest = harvest::Harvest::new(&s, &reg, &l.movers); println!("wheat: {:?} patches", l.harvest.count()); wheat(&w, &reg, &l);
    let mut far = vec![(0.0f32, 0.0f32, 0u32); l.movers.all.len()]; let mut held = vec![false; far.len()]; let mut worst = 0.0f64; let mut sum = 0.0;
    let ticks = if whole > 0.0 { 60 * 1600 } else { 60 * 230 }; for t in 0..ticks { for a in &mut s.actors { a.mv.pos = vec3(900.0, 300.0, 900.0); a.mv.vel = Vec3::ZERO } let c = std::time::Instant::now(); l.movers.step(&mut s); let c = c.elapsed().as_secs_f64() * 1e3; worst = worst.max(c); sum += c; if t == 1800 { for o in &ids { l.movers.pull(&mut s, 0, *o) } } l.harvest.step(&mut s, &l.movers); s.step(&inp); s.events.clear(); if t % 7200 == 0 { println!("  {} s: {:?} patches cut", t / 60, l.harvest.count()) }
        for (k, m) in l.movers.all.iter().enumerate() { if m.at != 0.0 && !m.moving && m.was != m.now { println!("  {} rests at {:.4} after {:.1} s", m.spec.mesh, m.at, t as f32 / 60.0) } far[k].0 += m.now.pos.distance(m.was.pos); far[k].1 = far[k].1.max((m.now.rot * Vec3::Y).angle_between(Vec3::Y)); if m.held { far[k].2 += 1 }
            if m.held && !held[k] { let f = m.now.rot * Vec3::NEG_Z; let r = m.now.rot * Vec3::X; print!("  after {:.0} m, {} s, stops at {:.1}: ", far[k].0, t / 60, m.now.pos); for y in [0.6f32, 1.5] { for x in [-3.4f32, 0.0, 3.4] { if let Some(h) = s.phys.raycast(m.now.pos + r * x + Vec3::Y * y + f * 4.6, f, 3.3, |o| o == Owner::Terrain || o == Owner::Object(m.object)) { let n = match h.owner { Owner::Object(i) => reg.asset(w.objects[i as usize].mesh).name.clone(), o => format!("{o:?}") }; print!("{n} at {:.1}; ", h.pos) } } } println!() } held[k] = m.held } }
    for (m, f) in l.movers.all.iter().zip(&far) { println!("{}: {:.0} m, stood {:.0} s, tilts up to {:.1} degrees", m.spec.mesh, f.0, f.2 as f32 / 60.0, f.1.to_degrees()) } println!("{:.4} ms a tick, worst {worst:.3} (build box)", sum / ticks as f64);
}
/// From above, 3 m a letter: the round in which each patch of wheat falls, # = it stays.
fn wheat(w: &WorldData, reg: &MeshRegistry, l: &Living) {
    let at: std::collections::BTreeMap<u32, f32> = l.harvest.plan().collect(); let (n, m) = (42usize, 30usize); let mut g = vec![vec![b'.'; n]; m];
    for (i, o) in w.objects.iter().enumerate() { let a = &reg.asset(o.mesh).name; if !a.starts_with("nature/crop_") || a.starts_with("nature/crop_stubble") { continue } let (x, z) = ((o.pos.x + 218.0) / 3.0, (o.pos.z - 369.0) / 3.0); if x < 0.0 || z < 0.0 || x as usize >= n || z as usize >= m { continue } g[z as usize][x as usize] = at.get(&(i as u32)).map_or(b'#', |s| b'a' + (s / 60.0) as u8) }
    for r in g { println!("    {}", String::from_utf8_lossy(&r)) }
}
