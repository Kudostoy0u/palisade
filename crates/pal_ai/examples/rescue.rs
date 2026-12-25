//! Down and revive among bots, in numbers.
//! `cargo run --release -p pal_ai --example rescue -- [matches] [first seed] [team size] [skill] [1 = knocked down, 0 = out at once] [1 = building, 0 = No Build]`
use pal_ai::{bot::Act, *};
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::sync::Arc;

/// A match that is not over by then is cut off (seconds).
const LONGEST: f32 = 1320.0;
/// Two helpers lost beside the same mate within this time count as a queue (seconds).
const QUEUE: f32 = 12.0;

/// Sums over one match.
#[derive(Default)]
struct Tally {
    length: f32,
    cut_off: u32,
    downs: u32,
    started: u32,
    stopped: u32,
    /// why: under fire, went down, somebody he knows of
    why: [u32; 3],
    /// out while on the ground: shot, by time or storm, together with the last of the team
    ends: [u32; 3],
    revived: u32,
    /// went down while helping, and those of them who followed another helper of the same mate
    lost: u32,
    queued: u32,
    /// from going down to standing again (seconds)
    until_up: Vec<f32>,
    /// longest single attempt, the way included (seconds)
    longest: f32,
    /// ticks somebody lay on the ground with 0, 1, 2 and more opponents busy with him
    at_him: [u32; 3],
    think_ms: f64,
    worst_ms: f64,
}

fn play(world: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, plan: &TeamPlan, skill: f32, downs: bool, build: bool) -> Tally {
    let config = SimConfig { seed, bots: plan.actors() as u32 - 1, ground_start: false };
    let mut sim = Sim::with_mode(world.clone(), reg, &config, plan, MatchMode { team: plan.size, build });
    sim.downs = downs;
    let mut ai = AiDirector::new(&sim, AiConfig { skill }, seed);
    ai.set_crops(CropMap::new(world, reg));
    ai.set_teams(plan);
    ai.stand_in(0);
    ai.drive_skill(&sim, 0, true, skill);
    let mut inputs = vec![InputFrame::default(); sim.actors.len()];
    let mut t = Tally::default();
    let (mut ticks, mut spent) = (0u32, 0.0);
    // per mate on the ground: when he went down, and when he last lost a helper
    let mut since = vec![0.0f32; sim.actors.len()];
    let mut last_loss = vec![-99.0f32; sim.actors.len()];
    while sim.phase != Phase::Over && sim.time < LONGEST {
        let clock = std::time::Instant::now();
        ai.think(&sim, &mut inputs);
        let ms = clock.elapsed().as_secs_f64() * 1000.0;
        (spent, t.worst_ms) = (spent + ms, t.worst_ms.max(ms));
        ticks += 1;
        let helping: Vec<Option<ActorId>> = sim.actors.iter().map(|a| a.helps.map(|h| h.mate)).collect();
        let lying: Vec<Option<f32>> = sim.actors.iter().map(|a| a.down.map(|d| d.left)).collect();
        sim.step(&inputs);
        for event in std::mem::take(&mut sim.events) {
            match event {
                GameEvent::Down { actor, .. } => {
                    t.downs += 1;
                    since[actor as usize] = sim.time;
                    if let Some(mate) = helping[actor as usize] {
                        t.lost += 1;
                        t.queued += (sim.time - last_loss[mate as usize] < QUEUE) as u32;
                        last_loss[mate as usize] = sim.time;
                    }
                }
                GameEvent::ReviveStarted { .. } => t.started += 1,
                GameEvent::ReviveStopped { actor } => {
                    t.stopped += 1;
                    let helper = helping.iter().position(|h| *h == Some(actor)).map(|h| &sim.actors[h]);
                    let why = match helper {
                        Some(h) if !h.stands() => 1,
                        Some(h) if sim.time - h.last_hit_time < 1.4 => 0,
                        _ => 2,
                    };
                    t.why[why] += 1;
                }
                GameEvent::Eliminated { actor, .. } if lying[actor as usize].is_some() => {
                    let left = lying[actor as usize].unwrap_or(0.0);
                    let hit = sim.time - sim.actors[actor as usize].last_hit_time < 0.05;
                    t.ends[if hit { 0 } else if left < 2.0 { 1 } else { 2 }] += 1;
                }
                GameEvent::Revived { actor, .. } => {
                    t.revived += 1;
                    t.until_up.push(sim.time - since[actor as usize]);
                }
                _ => {}
            }
        }
        for r in ai.squads().all().iter().flat_map(|s| &s.rescues).filter(|r| r.helper.is_some()) {
            t.longest = t.longest.max(sim.time - r.since);
        }
        for a in sim.actors.iter().filter(|a| a.alive && a.down.is_some()) {
            let at_him = (0..sim.actors.len()).filter(|i| ai.bot(*i as ActorId).is_some_and(|b| sim.actors[*i].stands() && b.act == Act::Fight(a.id))).count();
            t.at_him[at_him.min(2)] += 1;
        }
    }
    t.cut_off = (sim.phase != Phase::Over) as u32;
    t.length = sim.time;
    t.think_ms = spent / ticks.max(1) as f64;
    t
}

fn main() {
    let args: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let arg = |i: usize, or: f32| args.get(i).copied().unwrap_or(or);
    let (matches, first, skill, downs) = (arg(0, 8.0) as u64, arg(1, 1.0) as u64, arg(3, 0.5), arg(4, 1.0) > 0.0);
    let build = arg(5, 1.0) > 0.0;
    let size = TeamSize::for_people(arg(2, 4.0) as usize);
    let plan = TeamPlan::new(size, size.people(), size.most_players());
    let mut reg = MeshRegistry::new();
    pal_props::register(&mut reg);
    pal_build::register(&mut reg);
    pal_world::proxy::fill(&mut reg);
    let world = Arc::new(pal_world::generate(1, &reg));
    let all: Vec<Tally> = (first..first + matches).into_par_iter().map(|s| play(&world, &reg, s, &plan, skill, downs, build)).collect();
    let sum = |f: &dyn Fn(&Tally) -> u32| all.iter().map(f).sum::<u32>();
    let share = |a: u32, b: u32| 100.0 * a as f32 / b.max(1) as f32;
    let mut lengths: Vec<f32> = all.iter().map(|t| t.length).collect();
    lengths.sort_by(f32::total_cmp);
    let mean = lengths.iter().sum::<f32>() / matches.max(1) as f32;
    println!("== {} x {matches}, skill {skill}, knocked down {downs}, building {build}: length {mean:.0} s, longest {:.0}, cut off {}", size.name(), lengths.last().copied().unwrap_or(0.0), sum(&|t| t.cut_off));
    let (down, up) = (sum(&|t| t.downs), sum(&|t| t.revived));
    println!("== down {down}, helped up {up} ({:.0} %); help begun {}, broken off {}", share(up, down), sum(&|t| t.started), sum(&|t| t.stopped));
    println!("== broken off: under fire {}, went down {}, somebody near {}", sum(&|t| t.why[0]), sum(&|t| t.why[1]), sum(&|t| t.why[2]));
    println!("== out while on the ground: shot {}, time or storm {}, with the last of the team {}", sum(&|t| t.ends[0]), sum(&|t| t.ends[1]), sum(&|t| t.ends[2]));
    println!("== helpers who went down over it {} ({:.0} % of the helps), of these within {QUEUE} s after another {}", sum(&|t| t.lost), share(sum(&|t| t.lost), sum(&|t| t.started)), sum(&|t| t.queued));
    let mut wait: Vec<f32> = all.iter().flat_map(|t| t.until_up.iter().copied()).collect();
    wait.sort_by(f32::total_cmp);
    let at = |q: f32| wait.get(((wait.len() as f32 * q) as usize).min(wait.len().saturating_sub(1))).copied().unwrap_or(0.0);
    println!("== on the ground until up: half within {:.1} s, nine of ten within {:.1} s; longest attempt {:.1} s", at(0.5), at(0.9), all.iter().map(|t| t.longest).fold(0.0, f32::max));
    let lying: Vec<u32> = (0..3).map(|k| sum(&|t| t.at_him[k])).collect();
    let total = lying.iter().sum();
    println!("== while somebody lies there: {:.1} % nobody busy with him, {:.1} % one, {:.1} % two or more", share(lying[0], total), share(lying[1], total), share(lying[2], total));
    let think = all.iter().map(|t| t.think_ms).sum::<f64>() / matches.max(1) as f64;
    println!("== think {think:.3} ms a tick on average, worst {:.1} (box, all matches at once)", all.iter().map(|t| t.worst_ms).fold(0.0, f64::max));
}
