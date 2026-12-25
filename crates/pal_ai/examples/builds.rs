//! Do bots build where it matters? `cargo run --release -p pal_ai --example builds -- [matches] [first seed] [skill]`
//!
//! Three counts over whole matches among bots:
//! - pieces built in a match;
//! - fights: hits between the same two, less than `PAUSE` apart, for more than `LONG` seconds, begun 8 to 60 m apart.
//!   In how many did at least one of the two build something?
//! - hits from beyond 60 m: how many pieces does the one who was hit build in the next `AFTER` seconds, and does he
//!   move away? A fight without a hit is not seen here.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Hits between two people further apart in time than this are two fights (seconds).
const PAUSE: f32 = 5.0;
/// Shorter fights do not count (seconds).
const LONG: f32 = 5.0;
/// Distance at the first hit of a fight (metres).
const REACH: [f32; 2] = [8.0, 60.0];
/// How long somebody hit from afar is watched (seconds), and how far he has to get to count as gone (metres).
const AFTER: f32 = 6.0;
const GONE: f32 = 4.0;

/// Hits between the same two people.
struct Duel {
    pair: (ActorId, ActorId),
    began: f32,
    last: f32,
    distance: f32,
    built: bool,
}

/// Somebody hit from afar.
struct Sting {
    who: ActorId,
    at: f32,
    from: Vec3,
    pieces: u32,
    furthest: f32,
}

#[derive(Default)]
struct Tally {
    pieces: u32,
    seconds: f32,
    duels: Vec<Duel>,
    stings: Vec<Sting>,
}

fn play(world: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, skill: f32) -> Tally {
    let mut sim = Sim::new(world.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false });
    let mut ai = AiDirector::new(&sim, AiConfig { skill }, seed);
    ai.set_crops(CropMap::new(world, reg));
    ai.drive(&sim, 0, true);
    let mut inputs = vec![InputFrame::default(); sim.actors.len()];
    let mut tally = Tally::default();
    let mut open: BTreeMap<(ActorId, ActorId), Duel> = BTreeMap::new();
    let mut watched: Vec<Sting> = vec![];
    while sim.phase != Phase::Over && sim.time < 60.0 * 22.0 {
        ai.think(&sim, &mut inputs);
        sim.step(&inputs);
        let now = sim.time;
        for event in std::mem::take(&mut sim.events) {
            match event {
                GameEvent::PiecePlaced { actor, .. } => {
                    tally.pieces += 1;
                    open.values_mut().filter(|d| d.pair.0 == actor || d.pair.1 == actor).for_each(|d| d.built = true);
                    watched.iter_mut().filter(|s| s.who == actor).for_each(|s| s.pieces += 1);
                }
                GameEvent::Damage { target, by: Some(by), .. } if by != target => {
                    let (Some(a), Some(b)) = (sim.actors.get(target as usize), sim.actors.get(by as usize)) else {
                        continue;
                    };
                    let distance = a.mv.pos.distance(b.mv.pos);
                    let pair = (target.min(by), target.max(by));
                    let duel = Duel { pair, began: now, last: now, distance, built: false };
                    let entry = open.entry(pair).or_insert(duel);
                    if now - entry.last > PAUSE {
                        let fresh = Duel { pair, began: now, last: now, distance, built: false };
                        tally.duels.push(std::mem::replace(entry, fresh));
                    }
                    entry.last = now;
                    if distance > REACH[1] && a.mv.grounded && watched.iter().all(|s| s.who != target) {
                        watched.push(Sting { who: target, at: now, from: a.mv.pos, pieces: 0, furthest: 0.0 });
                    }
                }
                _ => {}
            }
        }
        for sting in &mut watched {
            if let Some(a) = sim.actors.get(sting.who as usize) {
                sting.furthest = sting.furthest.max(a.mv.pos.distance(sting.from));
            }
        }
        let alive = |id: ActorId| sim.actors.get(id as usize).is_some_and(|a| a.alive);
        // whoever dies in that time answers nothing
        watched.retain(|s| alive(s.who));
        while let Some(i) = watched.iter().position(|s| now - s.at > AFTER) {
            tally.stings.push(watched.swap_remove(i));
        }
    }
    tally.duels.extend(open.into_values());
    tally.seconds = sim.time;
    tally
}

fn percent(part: usize, all: usize) -> f32 {
    100.0 * part as f32 / all.max(1) as f32
}

fn main() {
    let args: Vec<f32> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let arg = |i: usize, usual: f32| args.get(i).copied().unwrap_or(usual);
    let (matches, first, skill) = (arg(0, 24.0) as u64, arg(1, 1.0) as u64, arg(2, 0.5));
    let mut reg = MeshRegistry::new();
    pal_props::register(&mut reg);
    pal_build::register(&mut reg);
    pal_world::proxy::fill(&mut reg);
    let world = Arc::new(pal_world::generate(1, &reg));
    let all: Vec<Tally> = (first..first + matches).into_par_iter().map(|s| play(&world, &reg, s, skill)).collect();
    let pieces = all.iter().map(|t| t.pieces).sum::<u32>() as f32 / all.len().max(1) as f32;
    let seconds = all.iter().map(|t| t.seconds).sum::<f32>() / all.len().max(1) as f32;
    println!("== {matches} matches from seed {first}, skill {skill}: {pieces:.0} pieces a match (600 to 900), {seconds:.0} s");
    let duels: Vec<&Duel> = all
        .iter()
        .flat_map(|t| &t.duels)
        .filter(|d| d.last - d.began > LONG && (REACH[0]..REACH[1]).contains(&d.distance))
        .collect();
    let built = duels.iter().filter(|d| d.built).count();
    println!("== fights over {LONG} s, 8 to 60 m: {}, somebody built in {:.1} % (70)", duels.len(), percent(built, duels.len()));
    let stings: Vec<&Sting> = all.iter().flat_map(|t| &t.stings).collect();
    let count = |f: &dyn Fn(&Sting) -> bool| percent(stings.iter().filter(|s| f(s)).count(), stings.len());
    println!(
        "== hit from beyond 60 m and alive {AFTER} s later: {}; no piece {:.1} %, one {:.1} %, more {:.1} %; at least {GONE} m away {:.1} %; one piece at most and away {:.1} %; built and stayed {:.1} %",
        stings.len(),
        count(&|s| s.pieces == 0),
        count(&|s| s.pieces == 1),
        count(&|s| s.pieces > 1),
        count(&|s| s.furthest >= GONE),
        count(&|s| s.pieces <= 1 && s.furthest >= GONE),
        count(&|s| s.pieces > 0 && s.furthest < GONE)
    );
}
