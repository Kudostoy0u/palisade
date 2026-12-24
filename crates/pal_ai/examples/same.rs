//! One number per match in Solo: two versions of the bots that print the same numbers decide the same.
//! `cargo run --release -p pal_ai --example same -- [matches] [seconds]`
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::sync::Arc;

fn main() {
    let args: Vec<u64> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let (matches, seconds) = (args.first().copied().unwrap_or(20), args.get(1).copied().unwrap_or(600) as f32);
    let mut reg = MeshRegistry::new();
    pal_props::register(&mut reg);
    pal_build::register(&mut reg);
    pal_world::proxy::fill(&mut reg);
    let world = Arc::new(pal_world::generate(1, &reg));
    let numbers: Vec<u64> = (1..=matches).into_par_iter().map(|seed| {
        let config = SimConfig { seed, bots: 49, ground_start: false };
        let mut sim = Sim::new(world.clone(), &reg, &config);
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
        ai.set_crops(CropMap::new(&world, &reg));
        let mut inputs = vec![InputFrame::default(); sim.actors.len()];
        let mut number = 0xcbf2_9ce4_8422_2325u64;
        while sim.phase != Phase::Over && sim.time < seconds {
            ai.think(&sim, &mut inputs);
            sim.step(&inputs);
            sim.events.clear();
            if sim.tick % 60 == 0 {
                for a in &sim.actors {
                    for v in [a.mv.pos.x, a.mv.pos.y, a.mv.pos.z, a.mv.yaw, a.health, a.shield] {
                        number = (number ^ v.to_bits() as u64).wrapping_mul(0x100_0000_01b3);
                    }
                }
            }
        }
        number
    }).collect();
    numbers.iter().for_each(|n| println!("{n:016x}"));
}
