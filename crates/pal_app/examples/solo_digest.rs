//! Fingerprint of whole offline matches with everything the game connects (cars, doors, food, bots), without pictures. The same before and after a change
//! means that offline play did not change by a bit: `cargo run --release -p pal_app --example solo_digest -- SEED...`, once in each tree.
use pal_ai::{AiConfig, AiDirector};
use pal_app::connect::Extra;
use pal_core::*;
use pal_sim::{Sim, SimConfig};

fn main() {
    let mut reg = MeshRegistry::new(); pal_gear::register(&mut reg); pal_props::register(&mut reg); pal_build::register(&mut reg); pal_vehicle::models::register(&mut reg); pal_sandbox::register(&mut reg);
    pal_living::models::register(&mut reg); pal_living::shards::register(&mut reg); pal_world::register(&mut reg);
    let mut world = pal_world::generate(pal_world::ISLAND_SEED, &reg); pal_living::furnish(&mut world, &reg, pal_world::ISLAND_SEED); let world = std::sync::Arc::new(world);
    for seed in std::env::args().skip(1).filter_map(|s| s.parse::<u64>().ok()) {
        let mut sim = Sim::new(world.clone(), &reg, &SimConfig { seed, bots: 49, ground_start: false }); sim.blow_steps = true; for a in &mut sim.actors { a.bot = a.id != 0 }
        let mut extra = Extra::new(&mut sim, &reg, seed); let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed ^ 0xA1); extra.attach(&sim, Some(&mut ai)); ai.set_crops(pal_core::crops::CropMap::new(&sim.world, &reg));
        let mut inputs = vec![InputFrame::default(); sim.actors.len()]; let mut h = 0xcbf2_9ce4_8422_2325u64; let mut u = |v: u64| { h = (h ^ v).wrapping_mul(0x0000_0100_0000_01B3); h ^= h >> 31 };
        for t in 0..60 * 420u64 {
            ai.think(&sim, &mut inputs); extra.think(&sim, &mut inputs, Some(&ai)); extra.before(&mut sim, &mut inputs); sim.step(&inputs); extra.after(&mut sim, Some(&mut ai)); u(sim.events.len() as u64); sim.events.clear();
            if t % 30 != 0 { continue }
            for a in &sim.actors { for f in [a.mv.pos.x, a.mv.pos.y, a.mv.pos.z, a.health, a.shield, a.recoil.y, a.bloom, a.spin, a.step.x] { u(f.to_bits() as u64) } }
            let mut p: Vec<_> = sim.build.pieces.values().map(|p| (p.id, p.mask, p.hp.to_bits())).collect(); p.sort(); for p in p { u(p.0 as u64); u(p.1 as u64); u(p.2 as u64) } u(sim.pickups.len() as u64); u(sim.rng.clone().u32() as u64);
        }
        println!("seed {seed}: {h:016x} alive {} pieces {}", sim.alive(), sim.build.pieces.len());
    }
}
