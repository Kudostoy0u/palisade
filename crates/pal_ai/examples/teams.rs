//! Matches in teams, in numbers. `cargo run --release -p pal_ai --example teams -- [matches] [first seed] [team size] [skill]`
//!
//! Actor 0 is a bot that the others treat as a person.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::{collections::BTreeMap, sync::Arc};

/// A match that is not over by then is cut off (seconds).
const LONGEST: f32 = 1320.0;

const ACTS: [&str; 10] = ["idle", "loot", "harvest", "rotate", "fight", "flee", "heal", "hunt", "hold", "roam"];

/// Sums over one match.
#[derive(Default)]
struct Tally {
    shots: u32,
    aimed_at_mate: u32,
    hits_on_mate: u32,
    hits: u32,
    /// samples (4 per second and mate) of the distance to the person while both walk
    near_person: [u32; 3],
    samples: u32,
    /// samples of two bots of a team, and those with less than 0.8 m between their feet
    pairs: u32,
    touching: u32,
    /// the same between bots and the lead of their team
    near_lead: u32,
    lead_samples: u32,
    drops: u32,
    /// eliminations, and those with a second team member hitting the same person before
    out: u32,
    shared: u32,
    person_place: u32,
    length: f32,
    /// why: one word per bad moment, counted at the end
    why: Vec<String>,
    think_ms: f64,
}

fn on_foot(a: &Actor) -> bool {
    a.alive && a.mv.mode == MoveMode::Ground
}

fn play(world: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, plan: &TeamPlan, skill: f32) -> Tally {
    let config = SimConfig { seed, bots: plan.actors() as u32 - 1, ground_start: false };
    let mut sim = Sim::with_mode(world.clone(), reg, &config, plan, MatchMode { team: plan.size, ..Default::default() });
    let mut ai = AiDirector::new(&sim, AiConfig { skill }, seed);
    ai.set_crops(CropMap::new(world, reg));
    ai.set_teams(plan);
    ai.stand_in(0);
    ai.drive_skill(&sim, 0, true, skill);
    let mut inputs = vec![InputFrame::default(); sim.actors.len()];
    let mut t = Tally::default();
    let (mut ticks, mut spent) = (0u32, 0.0);
    // per victim: who hit him, newest last
    let mut hit_by: Vec<Vec<ActorId>> = vec![vec![]; sim.actors.len()];
    while sim.phase != Phase::Over && sim.time < LONGEST {
        let clock = std::time::Instant::now();
        ai.think(&sim, &mut inputs);
        spent += clock.elapsed().as_secs_f64();
        ticks += 1;
        t.drops += inputs.iter().filter(|i| i.drop_pressed).count() as u32;
        sim.step(&inputs);
        for event in std::mem::take(&mut sim.events) {
            count(&mut t, &sim, &ai, plan, &mut hit_by, event);
        }
        if sim.tick % 15 == 0 {
            distances(&mut t, &sim, &ai, plan);
            let mut standing: Vec<u32> = sim.actors.iter().filter(|a| a.alive).filter_map(|a| plan.team(a.id)).collect();
            standing.dedup();
            if t.person_place == 0 && !standing.contains(&0) {
                t.person_place = standing.len() as u32 + 1;
            }
            if standing.len() <= 1 {
                break;
            }
        }
    }
    t.person_place = t.person_place.max(1);
    t.length = sim.time;
    t.think_ms = spent * 1000.0 / ticks.max(1) as f64;
    t
}

fn count(t: &mut Tally, sim: &Sim, ai: &AiDirector, plan: &TeamPlan, hit_by: &mut [Vec<ActorId>], event: GameEvent) {
    match event {
        GameEvent::Shot { actor, .. } => {
            t.shots += 1;
            let target = ai.bot(actor).and_then(|b| b.fight.target);
            t.aimed_at_mate += target.is_some_and(|v| plan.same(actor, v)) as u32;
        }
        GameEvent::Damage { target: victim, by: Some(by), .. } if victim != by => {
            t.hits += 1;
            if plan.same(victim, by) {
                t.hits_on_mate += 1;
                let (shooter, mate) = (&sim.actors[by as usize], &sim.actors[victim as usize]);
                let gap = match shooter.mv.pos.distance(mate.mv.pos) {
                    d if d < 3.0 => "under 3 m",
                    d if d < 10.0 => "3-10 m",
                    _ => "over 10 m",
                };
                t.why.push(format!("hit a mate with {:?} {gap}", shooter.held()));
            }
            hit_by[victim as usize].push(by);
        }
        GameEvent::Eliminated { actor, by: Some(by), .. } if by != actor => {
            t.out += 1;
            t.shared += hit_by[actor as usize].iter().any(|h| *h != by && plan.same(*h, by)) as u32;
        }
        _ => {}
    }
}

fn distances(t: &mut Tally, sim: &Sim, ai: &AiDirector, plan: &TeamPlan) {
    for squad in ai.squads().all() {
        let feet: Vec<Vec3> = squad.members.iter().map(|m| &sim.actors[*m as usize]).filter(|m| on_foot(m)).map(|m| m.mv.pos).collect();
        for (i, one) in feet.iter().enumerate() {
            t.pairs += (feet.len() - i - 1) as u32;
            t.touching += feet[i + 1..].iter().filter(|other| other.distance(*one) < 0.8).count() as u32;
        }
        let lead = &sim.actors[squad.lead as usize];
        let mates = squad.members.iter().filter(|m| **m != squad.lead).map(|m| &sim.actors[*m as usize]);
        for mate in mates.filter(|m| on_foot(lead) && on_foot(m)) {
            let d = mate.mv.pos.distance(lead.mv.pos);
            if plan.team(lead.id) == Some(0) && lead.id == 0 {
                t.samples += 1;
                for (n, limit) in t.near_person.iter_mut().zip([25.0, 40.0, 80.0]) {
                    *n += (d < limit) as u32;
                }
                if d > 40.0 {
                    let act = ai.bot(mate.id).map_or(9, |b| b.act.index());
                    let lead_act = ai.bot(0).map_or(9, |b| b.act.index());
                    t.why.push(format!("far: mate {}, person {}", ACTS[act], ACTS[lead_act]));
                    if sim.tick % 120 == 0 && std::env::var_os("TRACE").is_some() {
                        let (p, v) = (mate.mv.pos, lead.mv.vel.length());
                        let way = ai.bot(mate.id).map_or(String::new(), |b| b.travel.debug(sim.time));
                        println!("{:.0} s mate {} {} {d:.0} m off at {p:.0}, {:.1} m/s; person {} {:.0} {v:.1} m/s; {way}", sim.time, mate.id, ACTS[act], mate.mv.vel.length(), ACTS[lead_act], lead.mv.pos);
                    }
                }
            } else {
                t.lead_samples += 1;
                t.near_lead += (d < 40.0) as u32;
            }
        }
    }
}

fn main() {
    let args: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect();
    let arg = |i: usize, or: f32| args.get(i).copied().unwrap_or(or);
    let (matches, first, skill) = (arg(0, 8.0) as u64, arg(1, 1.0) as u64, arg(3, 0.5));
    let size = TeamSize::for_people(arg(2, 4.0) as usize);
    let plan = TeamPlan::new(size, size.people(), size.most_players());
    let mut reg = MeshRegistry::new();
    pal_props::register(&mut reg);
    pal_build::register(&mut reg);
    pal_world::proxy::fill(&mut reg);
    let world = Arc::new(pal_world::generate(1, &reg));
    let all: Vec<Tally> = (first..first + matches).into_par_iter().map(|s| play(&world, &reg, s, &plan, skill)).collect();
    let sum = |f: &dyn Fn(&Tally) -> u32| all.iter().map(f).sum::<u32>() as f32;
    let share = |a: f32, b: f32| 100.0 * a / b.max(1.0);
    let mean = |f: &dyn Fn(&Tally) -> f64| all.iter().map(f).sum::<f64>() / matches.max(1) as f64;
    let samples = sum(&|t| t.samples);
    let near: Vec<String> = (0..3).map(|i| format!("{:.1}", share(sum(&|t| t.near_person[i]), samples))).collect();
    println!("== {} x {matches}, skill {skill}: length {:.0} s", size.name(), mean(&|t| t.length as f64));
    println!("== shots {}, aimed at a mate {}", sum(&|t| t.shots), sum(&|t| t.aimed_at_mate));
    println!("== hits {}, on a mate {}", sum(&|t| t.hits), sum(&|t| t.hits_on_mate));
    println!("== mates of the person within 25 / 40 / 80 m: {} % of {samples} samples", near.join(" / "));
    println!("== other bots within 40 m of their lead: {:.1} %", share(sum(&|t| t.near_lead), sum(&|t| t.lead_samples)));
    println!("== two of a team inside one another (under 0.8 m): {:.2} % of the time", share(sum(&|t| t.touching), sum(&|t| t.pairs)));
    println!("== eliminations {}, by two or more of a team {:.1} %", sum(&|t| t.out), share(sum(&|t| t.shared), sum(&|t| t.out)));
    println!("== items handed over {:.1} per match", mean(&|t| t.drops as f64));
    let places: Vec<u32> = all.iter().map(|t| t.person_place).collect();
    println!("== place of the person's team {places:?}; think {:.3} ms (box)", mean(&|t| t.think_ms));
    let mut why: BTreeMap<&str, u32> = BTreeMap::new();
    for word in all.iter().flat_map(|t| &t.why) {
        *why.entry(word).or_default() += 1;
    }
    let mut why: Vec<_> = why.into_iter().collect();
    why.sort_by_key(|w| std::cmp::Reverse(w.1));
    why.iter().take(24).for_each(|(word, n)| println!("   {n:5} {word}"));
}
