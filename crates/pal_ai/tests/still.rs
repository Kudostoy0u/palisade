//! Bots do not stand around. In December 2026 each match had 117 spells of over six seconds on one spot with building and
//! 32 without; after the repair 6 and 10, in 50 solo matches of each. The longest with building fell from 126 to 36 s,
//! without building from 430 to 21 s, there together with the rock that filled a cleft in the gorge where bots were caught.
//! `cargo run --release -p pal_ai --example nobuild -- 16 build trace` says who stands where, and why.
use pal_ai::*;
use pal_build::{Placement, SlotKey};
use pal_core::{mode::*, *};
use pal_sim::*;
use rayon::prelude::*;
use std::sync::{Arc, OnceLock};

/// Nobody should stand on one spot for longer (seconds), and what counts as one spot (metres).
const TOO_STILL: f32 = 6.0;
const ONE_SPOT: f32 = 1.5;
/// So many such spells a match may have, as a mean over the matches here, and how long the longest may be (seconds).
/// Both are wide: they catch a cause that has come back, not a bad day.
const SPELLS: f32 = 25.0;
const LONGEST: f32 = 40.0;
/// Matches of each mode, and the end of the measurement (seconds).
const SEEDS: u64 = 3;
const UNTIL: f32 = 780.0;

fn island() -> &'static (Arc<WorldData>, MeshRegistry) {
    static ISLAND: OnceLock<(Arc<WorldData>, MeshRegistry)> = OnceLock::new();
    ISLAND.get_or_init(|| {
        let mut reg = MeshRegistry::new();
        pal_props::register(&mut reg);
        pal_build::register(&mut reg);
        pal_world::proxy::fill(&mut reg);
        (Arc::new(pal_world::generate(1, &reg)), reg)
    })
}

/// One match of fifty bots: the number of spells and the longest of them.
fn spells(world: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, build: bool) -> (u32, f32) {
    let plan = TeamPlan::solo(50);
    let config = SimConfig { seed, bots: 49, ground_start: false };
    let mode = MatchMode { team: TeamSize::Solo, build };
    let mut sim = Sim::with_mode(world.clone(), reg, &config, &plan, mode);
    let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
    ai.set_crops(CropMap::new(world, reg));
    ai.drive_skill(&sim, 0, true, 0.5);
    let mut inputs = vec![InputFrame::default(); sim.actors.len()];
    let mut stays = vec![(Vec3::ZERO, 0.0f32); sim.actors.len()];
    let (mut count, mut longest) = (0, 0.0f32);
    while sim.phase != Phase::Over && sim.time < UNTIL {
        ai.think(&sim, &mut inputs);
        sim.step(&inputs);
        sim.events.clear();
        for (a, (spot, seconds)) in sim.actors.iter().zip(&mut stays) {
            let walks = a.alive && a.mv.mode == MoveMode::Ground && sim.phase == Phase::Playing;
            let busy = matches!(a.action.kind, ActionKind::Consume | ActionKind::Open);
            if !walks || busy || a.mv.pos.distance(*spot) > ONE_SPOT {
                (*spot, *seconds) = (a.mv.pos, 0.0);
                continue;
            }
            count += (*seconds <= TOO_STILL && *seconds + DT > TOO_STILL) as u32;
            *seconds += DT;
            longest = longest.max(*seconds);
        }
    }
    (count, longest)
}

#[test]
fn bots_do_not_stand_around() {
    let (world, reg) = island();
    for build in [true, false] {
        let all: Vec<(u32, f32)> = (1..=SEEDS).into_par_iter().map(|seed| spells(world, reg, seed, build)).collect();
        let mean = all.iter().map(|m| m.0 as f32).sum::<f32>() / SEEDS as f32;
        let longest = all.iter().fold(0.0f32, |l, m| l.max(m.1));
        println!("building {build}: {mean:.1} spells over {TOO_STILL} s per match, the longest {longest:.0} s");
        assert!(mean < SPELLS, "building {build}: {mean:.1} spells per match, {all:?}");
        assert!(longest < LONGEST, "building {build}: the longest {longest:.0} s, {all:?}");
    }
}

/// 24 Dec 2026, seed 3: in the water at the weirs, with the bank on one side and a wall somebody built on the other, a bot
/// swam against the bank for 42 seconds and did not think of jumping.
const AT_THE_BANK: Vec3 = vec3(-43.4, -1.1, 109.4);
const WALL: SlotKey = SlotKey { kind: PieceKind::Wall, cell: ivec3(-9, 0, 22), edge: 0 };
/// Out is who is so far away (metres), and how long he may take (seconds).
const OUT: f32 = 6.0;
const PATIENCE: f32 = 12.0;

/// Seconds until a bot that nobody troubles has got away from the bank; `PATIENCE` if he is still there.
fn leaves(world: &Arc<WorldData>, reg: &MeshRegistry, seed: u64) -> f32 {
    let config = SimConfig { seed, bots: 1, ground_start: true };
    let mut sim = Sim::with_mode(world.clone(), reg, &config, &TeamPlan::solo(2), MatchMode::default());
    sim.storm.active = false;
    let wall = Placement { key: WALL, rot: 0, valid: true };
    assert!(sim.build.place(&wall, Resource::Metal, 0, &mut sim.phys).is_some(), "no wall there");
    sim.actors[1].mv = pal_move::MoveState::spawn(AT_THE_BANK, 0.0, MoveMode::Ground);
    let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
    ai.drive(&sim, 0, false);
    let mut inputs = vec![InputFrame::default(); 2];
    let start = sim.time;
    while sim.time - start < PATIENCE && sim.actors[1].mv.pos.distance(AT_THE_BANK) < OUT {
        ai.think(&sim, &mut inputs);
        sim.step(&inputs);
        sim.events.clear();
    }
    sim.time - start
}

#[test]
fn bots_climb_out_of_the_water_beside_a_wall() {
    let (world, reg) = island();
    let took: Vec<f32> = (1..=16u64).into_par_iter().map(|seed| leaves(world, reg, seed)).collect();
    let caught = took.iter().filter(|t| **t >= PATIENCE).count();
    println!("away from the bank after {took:.1?} s");
    assert!(caught <= 1, "{caught} of {} still at the bank after {PATIENCE} s", took.len());
}

/// 24 Dec 2026, seed 13: the place he was on his way to lay under water. He floated above it for 39 seconds, because he had arrived.
#[test]
fn nobody_arrives_while_he_floats() {
    const IN_THE_GORGE: Vec3 = vec3(-99.8, -1.1, -132.3);
    let (world, reg) = island();
    let config = SimConfig { seed: 1, bots: 1, ground_start: true };
    let mut sim = Sim::with_mode(world.clone(), reg, &config, &TeamPlan::solo(2), MatchMode::default());
    sim.actors[1].mv = pal_move::MoveState::spawn(IN_THE_GORGE, 0.0, MoveMode::Ground);
    (0..30).for_each(|_| sim.step(&[InputFrame::default(); 2]));
    let floating = &sim.actors[1];
    assert!(floating.mv.swimming, "the water is gone, take another place: {:?}", floating.mv.pos);
    let ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, 1);
    let (mut travel, mut paths, mut rng) = (travel::Travel::new(1), nav::PathService::new(), math::Rng::new(1));
    let walk = travel.go(&sim, ai.nav(), &mut paths, &mut rng, floating, floating.mv.pos, 1.0);
    assert!(!walk.arrived && walk.dir.length() > 0.5, "he stays in the water");
}
