//! The owner's words of 23 December: bots hit too well, and they sit in a box when shot at from a distance.
//! The limits are wider than the goals; `examples/duel.rs` prints the numbers themselves.
mod scene;
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use scene::*;
use std::sync::OnceLock;

/// Bots per distance, and bots hit from afar. With 60 the shares below move by several points from luck alone.
const BOTS: u64 = 200;

fn island() -> &'static Island {
    static ISLAND: OnceLock<Island> = OnceLock::new();
    ISLAND.get_or_init(|| Island::new(false))
}

/// One scene for each of the bots, on stages that share their walking map.
fn all_bots<T: Send>(scene: impl Fn(&mut Stage, u32) -> Option<T> + Sync) -> Vec<T> {
    // built before the parallel part: a worker that builds it waits for the others, and they wait for the island
    let island = island();
    let play = |seed: u64| {
        let mut stage = Stage::new(island, seed, 0.5);
        (1..=CAST).filter_map(|id| scene(&mut stage, id)).collect::<Vec<T>>()
    };
    (1..=BOTS / CAST as u64).into_par_iter().flat_map_iter(play).collect()
}

#[test]
fn hit_rates_on_a_running_player() {
    // upper limits: the rates of the build the owner found too good
    for (distance, low, high) in [(10.0, 0.10, 0.196), (30.0, 0.06, 0.155), (60.0, 0.025, 0.103), (100.0, 0.008, 0.057)] {
        let rates: Vec<Rate> = all_bots(|stage, id| range_trial(stage, id, Gait::Dodge, distance, 10.0));
        let share = |part: fn(&Rate) -> u32, all: fn(&Rate) -> u32| {
            rates.iter().map(part).sum::<u32>() as f32 / rates.iter().map(all).sum::<u32>().max(1) as f32
        };
        let (rate, first) = (share(|r| r.hits, |r| r.shots), share(|r| r.first[1], |r| r.first[0]));
        println!("{distance} m: {rate:.3}, first five rounds {first:.3}");
        assert!((low..high).contains(&rate), "{distance} m: {rate:.3} of the rounds hit");
        // farther out so few of them hit at all that the comparison would be a matter of luck
        let telling = distance < 80.0;
        assert!(!telling || first < rate * 0.9, "{distance} m: the first rounds hit as often as the others ({first:.3}, {rate:.3})");
    }
}

#[test]
fn a_hit_from_afar_gets_an_answer() {
    let answers: Vec<Answer> = all_bots(|stage, id| far_trial(stage, id, 50.0 + id as f32 * 10.0, false));
    let n = answers.len() as f32;
    assert!(n > BOTS as f32 * 0.7, "only {n} bots were hit");
    let share = |f: &dyn Fn(&Answer) -> bool| answers.iter().filter(|a| f(a)).count() as f32 / n;
    let decided = share(&|a| a.decided().is_some_and(|t| t <= 2.0));
    let only_box = share(&|a| matches!(a.kind(), "only the box" | "nothing"));
    let idle = answers.iter().map(|a| a.idle_box).fold(0.0, f32::max);
    println!("decided within 2 s {decided:.2}, only a box or nothing {only_box:.2}, longest idle in a box {idle:.1} s");
    assert!(decided > 0.8, "{decided:.2} decided within two seconds");
    assert!(only_box < 0.08, "{only_box:.2} did nothing but sit in a box");
}

/// Whole matches: in a box, not healing, no shot, no step, no build for more than six seconds never happens.
#[test]
fn nobody_idles_in_a_box() {
    // built before the parallel part: a worker that builds it waits for the others, and they wait for the island
    let island = island();
    let play = |seed| {
        let mut sim = Sim::new(island.world.clone(), &island.reg, &SimConfig { seed, bots: 49, ground_start: false });
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
        ai.drive(&sim, 0, true);
        let mut inputs = vec![InputFrame::default(); sim.actors.len()];
        let mut boxes = vec![BoxWatch::default(); sim.actors.len()];
        while sim.phase != Phase::Over && sim.time < 900.0 {
            ai.think(&sim, &mut inputs);
            sim.step(&inputs);
            let mut acted = vec![false; sim.actors.len()];
            for event in sim.events.drain(..) {
                if let GameEvent::Shot { actor, .. }
                | GameEvent::PiecePlaced { actor, .. }
                | GameEvent::Swing { actor, .. }
                | GameEvent::EditConfirm { actor, .. } = event
                {
                    acted[actor as usize] = true;
                }
            }
            for (watch, actor) in boxes.iter_mut().zip(&sim.actors) {
                watch.see(&sim, actor, acted[actor.id as usize]);
            }
        }
        (boxes.iter().map(|b| b.over).sum::<u32>(), boxes.iter().map(|b| b.longest).fold(0.0, f32::max))
    };
    let all: Vec<(u32, f32)> = [21, 22, 23].into_par_iter().map(play).collect();
    println!("idle in a box over {IDLE_LIMIT} s and the longest, per match: {all:?}");
    assert!(all.iter().all(|m| m.0 == 0), "{all:?}");
}

#[test]
fn unprovoked_bots_engage_a_player_and_each_other() {
    for bots_only in [false,true] {
        let mut stage = Stage::new(island(), 7, 0.5);
        let [player, first, second] = unprovoked(&mut stage, bots_only);
        println!("bots only {bots_only}, first shots in seconds {first:?}, {second:?}");
        assert_eq!(player,None);
        assert!(first.is_some());
        assert_eq!(second.is_some(), bots_only);
    }
}
