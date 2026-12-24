//! Which ticks cost the bots too much, and which stage of them? The same match is played several times and each
//! tick counts with its smallest time, so that other programs on the machine do not look like spikes.
//! `cargo run --release -p pal_ai --example spikes -- [seconds] [seed] [rounds]`
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use std::{sync::Arc, time::Instant};

/// A tick above this is listed (milliseconds).
const LIMIT: f32 = 0.7;

fn now() -> f64 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

#[derive(Clone)]
struct Tick {
    total: f32,
    stage: [f32; 4],
    note: String,
}

fn play(world: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, seconds: f32) -> Vec<Tick> {
    let mut sim = Sim::new(world.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false });
    let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed ^ 0xA1);
    ai.set_crops(CropMap::new(world, reg));
    ai.clock = Some(now);
    println!("== map at the start {:016x}", ai.nav().digest());
    if let Ok(path) = std::env::var("DUMP") {
        let lines: Vec<String> = (0..ai.nav().squares()).map(|i| ai.nav().describe(i)).collect();
        if let Err(e) = std::fs::write(&path, lines.join("\n")) {
            eprintln!("{path}: {e}");
        }
    }
    let mut inputs = vec![InputFrame::default(); sim.actors.len()];
    let mut ticks = vec![];
    while sim.phase != Phase::Over && sim.time < seconds {
        let (start, before) = (now(), (ai.stats.thinks, ai.stats.rays, ai.stats.blocks));
        ai.think(&sim, &mut inputs);
        let total = (now() - start) as f32;
        let (cost, who, thinking, rays) = ai.heavy;
        let act = ai.bot(who).map(|b| b.act);
        let note = format!(
            "{:6.2} s, thinks {}, rays {}, blocks {}, waiting {}, costliest bot {who} {cost:.2} ms thinking {thinking} rays {rays} {act:?}; pickups {} pieces {} projectiles {}",
            sim.time,
            ai.stats.thinks - before.0,
            ai.stats.rays - before.1,
            ai.stats.blocks - before.2,
            ai.nav().dirty(),
            sim.pickups.len(),
            sim.build.pieces.len(),
            sim.projectiles.len()
        );
        ticks.push(Tick { total, stage: ai.prof, note });
        inputs[0] = InputFrame { jump: sim.time > 20.0, jump_pressed: sim.time > 20.0, ..Default::default() };
        sim.step(&inputs);
        sim.events.clear();
    }
    println!("== map after {:.0} s {:016x}, {} squares waiting", sim.time, ai.nav().digest(), ai.nav().dirty());
    ticks
}

fn main() {
    let args: Vec<u64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let arg = |i: usize, or: u64| args.get(i).copied().unwrap_or(or);
    let (seconds, seed, rounds) = (arg(0, 180) as f32, arg(1, 7985943738901664407), arg(2, 3));
    let mut reg = MeshRegistry::new();
    pal_props::register(&mut reg);
    pal_build::register(&mut reg);
    pal_world::proxy::fill(&mut reg);
    let world = Arc::new(pal_world::generate(1, &reg));
    let mut best = play(&world, &reg, seed, seconds);
    for _ in 1..rounds {
        for (b, t) in best.iter_mut().zip(play(&world, &reg, seed, seconds)) {
            if t.total < b.total {
                *b = t;
            }
        }
    }
    let mut costs: Vec<f32> = best.iter().map(|t| t.total).collect();
    costs.sort_by(f32::total_cmp);
    let share = |p: f32| costs[((costs.len() - 1) as f32 * p) as usize];
    println!("== {} ticks: p50 {:.2} p95 {:.2} p99 {:.2} p99.9 {:.2} worst {:.2} ms", costs.len(), share(0.5), share(0.95), share(0.99), share(0.999), share(1.0));
    println!("== over {LIMIT} ms: {}", costs.iter().filter(|c| **c > LIMIT).count());
    let mut list: Vec<&Tick> = best.iter().filter(|t| t.total > LIMIT).collect();
    list.sort_by(|a, b| b.total.total_cmp(&a.total));
    for t in list.iter().take(40) {
        println!("{:5.2} ms [world {:.2} hearing {:.2} bots {:.2} paths {:.2}] {}", t.total, t.stage[0], t.stage[1], t.stage[2], t.stage[3], t.note);
    }
}
