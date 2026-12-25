//! Guns for strong bots only (`pal_ai::heavy`): on Normal they stay on the ground, on Expert they are taken and fired.
//! A gun that is still switched off (`ready: false`) is not tested; the test counts it from the day it is switched on.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;

const MINUTES: f32 = 3.0;

/// One heavy gun three metres from everybody: how many bags ever held one, and how many shots were fired with them.
fn taken_and_fired(skill: f32, kinds: &[ItemKind]) -> (usize, usize) {
    let mut reg = MeshRegistry::new();
    pal_world::proxy::fill(&mut reg);
    let world = std::sync::Arc::new(pal_world::generate(1, &reg));
    let mut sim = Sim::new(world, &reg, &SimConfig { seed: 21, bots: 49, ground_start: true });
    let mut ai = AiDirector::new(&sim, AiConfig { skill }, 21);
    ai.drive(&sim, 0, true);
    for i in 0..sim.actors.len() {
        let at = sim.actors[i].mv.pos + vec3(3.0, 0.5, 0.0);
        sim.spawn_pickup(Stack::new(kinds[i % kinds.len()], Rarity::Epic, 1), at, Vec3::ZERO);
    }
    let mut input = vec![InputFrame::default(); sim.actors.len()];
    let (mut held, mut fired) = (vec![false; sim.actors.len()], 0);
    while sim.phase != Phase::Over && sim.time < MINUTES * 60.0 {
        ai.think(&sim, &mut input);
        sim.step(&input);
        let shots = sim.events.iter().filter(|e| matches!(e, GameEvent::Shot { item, .. } if kinds.contains(item)));
        fired += shots.count();
        sim.events.clear();
        for (a, held) in sim.actors.iter().zip(&mut held) {
            *held |= a.slots.iter().flatten().any(|s| kinds.contains(&s.item));
        }
    }
    (held.iter().filter(|h| **h).count(), fired)
}

#[test]
fn heavy_guns_stay_on_the_ground_on_normal() {
    let kinds: Vec<ItemKind> = heavy::HEAVY.iter().copied().filter(|k| k.def().ready).collect();
    if kinds.is_empty() {
        println!("no heavy gun is switched on yet");
        return;
    }
    let (normal, expert) = (taken_and_fired(0.5, &kinds), taken_and_fired(1.0, &kinds));
    println!("{kinds:?}: taken and fired on Normal {normal:?}, on Expert {expert:?}");
    assert_eq!(normal, (0, 0), "on Normal");
    assert!(expert.0 > 5 && expert.1 > 5, "on Expert {expert:?}");
}
