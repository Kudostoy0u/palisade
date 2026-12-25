//! How well bots shoot at a running player, and what they do when they are hit from afar.
//! `cargo run --release -p pal_ai --example duel -- [range|far|match|trace] [count] [skill] [sigma track]`
//! range: hit rates at fixed distances. far: the ten seconds after a hit from 60 to 150 m. match: whole matches.
#[path = "../tests/scene/mod.rs"]
mod scene;
use pal_ai::build::boxed;
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use scene::*;
use std::collections::BTreeMap;

/// Distances of the owner's goal (metres) and the wanted share of rounds that hit.
const GOAL: [(f32, f32); 4] = [(10.0, 35.0), (30.0, 18.0), (60.0, 9.0), (100.0, 4.0)];

fn at(sorted: &[f32], share: f32) -> f32 {
    let last = sorted.len().saturating_sub(1) as f32;
    sorted.get((last * share).round() as usize).copied().unwrap_or(0.0)
}

fn percent(part: u32, all: u32) -> f32 {
    part as f32 * 100.0 / all.max(1) as f32
}

/// Every bot of `count / CAST` stages goes through `scene`.
fn casting<T: Send>(island: &Island, count: u64, skill: f32, scene: impl Fn(&mut Stage, u64, u32) -> T + Sync) -> Vec<T> {
    let play = |seed: u64| {
        let mut stage = Stage::new(island, seed, skill);
        (1..=CAST).map(|id| scene(&mut stage, seed, id)).collect::<Vec<T>>()
    };
    (1..=count.div_ceil(CAST as u64)).into_par_iter().flat_map_iter(play).collect()
}

fn range(island: &Island, count: u64, skill: f32) {
    let gaits = [Gait::Dodge, Gait::Straight, Gait::Strafe, Gait::Stand];
    let settings: Vec<(Gait, (f32, f32))> = gaits.into_iter().flat_map(|g| GOAL.map(|x| (g, x))).collect();
    let all = casting(island, count, skill, |stage, _, id| {
        settings.iter().map(|(gait, (distance, _))| range_trial(stage, id, *gait, *distance, 12.0)).collect::<Vec<_>>()
    });
    for (i, (gait, (distance, goal))) in settings.into_iter().enumerate() {
        let rates: Vec<Rate> = all.iter().filter_map(|r| r[i]).filter(|r| r.shots > 0).collect();
        let sum = |f: fn(&Rate) -> u32| rates.iter().map(f).sum::<u32>();
        let mut own: Vec<f32> = rates.iter().map(|r| percent(r.hits, r.shots)).collect();
        own.sort_by(f32::total_cmp);
        let mut kills: Vec<f32> = rates.iter().map(|r| r.kill.unwrap_or(99.0)).collect();
        kills.sort_by(f32::total_cmp);
        println!(
            "== {gait:?} {distance:3.0} m: {:4.1} % hit (goal {goal:.0}), first five rounds {:4.1} %; bots at 10/50/90 %/best: {:.0} {:.0} {:.0} {:.0} %; 200 damage after {:.1} s (quick tenth {:.1} s); {:.0} rounds a bot, {} bots",
            percent(sum(|r| r.hits), sum(|r| r.shots)),
            percent(sum(|r| r.first[1]), sum(|r| r.first[0])),
            at(&own, 0.1),
            at(&own, 0.5),
            at(&own, 0.9),
            at(&own, 1.0),
            at(&kills, 0.5),
            at(&kills, 0.1),
            sum(|r| r.shots) as f32 / rates.len().max(1) as f32,
            rates.len()
        );
    }
}

/// How many of the hits land on the head, for somebody who stands, crouches and creeps.
fn heads(island: &Island, count: u64, skill: f32) {
    let settings: Vec<(Gait, f32)> =
        [Gait::Stand, Gait::Crouch, Gait::Strafe, Gait::Creep].into_iter().flat_map(|g| [12.0, 25.0, 40.0].map(|d| (g, d))).collect();
    let all = casting(island, count, skill, |stage, _, id| {
        settings.iter().map(|(gait, distance)| range_trial(stage, id, *gait, *distance, 12.0)).collect::<Vec<_>>()
    });
    for (i, (gait, distance)) in settings.into_iter().enumerate() {
        let sum = |f: fn(&Rate) -> u32| all.iter().filter_map(|r| r[i]).map(|r| f(&r)).sum::<u32>();
        let (shots, hits, heads) = (sum(|r| r.shots), sum(|r| r.hits), sum(|r| r.heads));
        println!("== {gait:?} {distance:2.0} m: {:4.1} % of {shots} rounds hit, {:4.1} % of the hits on the head", percent(hits, shots), percent(heads, hits));
    }
}

fn far(island: &Island, count: u64, skill: f32) {
    let trial = |stage: &mut Stage, seed: u64, id: u32| far_trial(stage, id, 50.0 + ((seed + id as u64) % 10 + 1) as f32 * 10.0, false);
    let answers: Vec<Answer> = casting(island, count, skill, trial).into_iter().flatten().collect();
    let n = answers.len() as u32;
    let mut kinds = BTreeMap::<&str, u32>::new();
    answers.iter().for_each(|a| *kinds.entry(a.kind()).or_default() += 1);
    println!("== after a hit from 60 to 150 m, {n} bots, ten seconds:");
    for (kind, k) in &kinds {
        println!("==   {:5.1} %  {kind}", percent(*k, n));
    }
    let mut decided: Vec<f32> = answers.iter().map(|a| a.decided().unwrap_or(99.0)).collect();
    decided.sort_by(f32::total_cmp);
    let share = |f: &dyn Fn(&Answer) -> bool| percent(answers.iter().filter(|a| f(a)).count() as u32, n);
    let mean = |f: &dyn Fn(&Answer) -> f32| answers.iter().map(f).sum::<f32>() / n.max(1) as f32;
    println!("== first shot or step after {:.1} s (median), {:.1} s (slow tenth); within 1.5 s: {:.0} %", at(&decided, 0.5), at(&decided, 0.9), share(&|a| a.decided().is_some_and(|t| t <= 1.5)));
    println!("== boxed up: {:.0} %; shot at all: {:.0} %", share(&|a| a.boxed.is_some()), share(&|a| a.shot.is_some()));
    println!(
        "== within a metre of one place for over 4 s in the first ten: {:.1} %; the same without a shot, heal, reload or build: {:.1} %",
        share(&|a| a.stay > 4.0),
        share(&|a| a.stay_idle > 4.0)
    );
    println!(
        "== of the ten seconds: healing {:.1}, in a box {:.1}, idle in a box {:.1}, frozen in the open {:.1}",
        mean(&|a| a.healing),
        mean(&|a| a.in_box),
        mean(&|a| a.idle_box),
        mean(&|a| a.frozen)
    );
}

/// Counts over one match.
#[derive(Default)]
struct Tally {
    /// rounds and hits by distance to the target: under 15, 15-45, 45-80, beyond (metres)
    rounds: [[u32; 2]; 4],
    over: u32,
    longest: f32,
    box_seconds: f32,
    length: f32,
    out: u32,
    by_gun: BTreeMap<String, u32>,
    kills: Vec<u32>,
    /// who sat idle in a box, and what he thought he was doing
    idlers: Vec<String>,
}

fn whole(island: &Island, seed: u64, skill: f32) -> Tally {
    let mut sim = Sim::new(island.world.clone(), &island.reg, &SimConfig { seed, bots: 49, ground_start: false });
    let mut ai = AiDirector::new(&sim, AiConfig { skill }, seed);
    ai.set_crops(CropMap::new(&island.world, &island.reg));
    ai.drive_skill(&sim, 0, true, skill);
    let n = sim.actors.len();
    let mut inputs = vec![InputFrame::default(); n];
    let mut boxes = vec![BoxWatch::default(); n];
    let mut t = Tally::default();
    let mut story = vec![std::collections::VecDeque::<String>::new(); n];
    while sim.phase != Phase::Over && sim.time < 1320.0 {
        ai.think(&sim, &mut inputs);
        sim.step(&inputs);
        let mut acted = vec![false; n];
        let mut hit = vec![false; n];
        let mut fired: Vec<(usize, ItemKind)> = vec![];
        for event in sim.events.drain(..) {
            match event {
                GameEvent::Shot { actor, item, .. } => {
                    acted[actor as usize] = true;
                    fired.push((actor as usize, item));
                }
                GameEvent::PiecePlaced { actor, .. }
                | GameEvent::EditConfirm { actor, .. }
                | GameEvent::Swing { actor, .. } => acted[actor as usize] = true,
                GameEvent::Damage { by: Some(by), .. } => hit[by as usize] = true,
                GameEvent::Eliminated { by, item, .. } => {
                    t.out += 1;
                    if let (Some(_), Some(item)) = (by, item) {
                        *t.by_gun.entry(item.def().name.to_string()).or_default() += 1;
                    }
                }
                _ => {}
            }
        }
        for (who, item) in fired.into_iter().filter(|f| !matches!(f.1, ItemKind::Launcher | ItemKind::Sniper)) {
            let Some(target) = ai.bot(who as u32).and_then(|b| b.fight.target) else { continue };
            let d = sim.actors[who].mv.pos.distance(sim.actors[target as usize].mv.pos);
            let bin = [15.0, 45.0, 80.0].iter().filter(|e| d > **e).count();
            if !item.is_shotgun() {
                t.rounds[bin][0] += 1;
                t.rounds[bin][1] += u32::from(hit[who]);
            }
        }
        if sim.tick.is_multiple_of(30) {
            for actor in sim.actors.iter().filter(|a| a.alive) {
                let Some(bot) = ai.bot(actor.id) else { continue };
                let line = &mut story[actor.id as usize];
                if line.len() > 20 {
                    line.pop_front();
                }
                let near: Vec<String> = bot.senses.contacts.iter().filter(|k| sim.time - k.known < 8.0).map(|k| format!("{}{} {:.0}m", k.id, if k.visible { "v" } else { "" }, k.pos.distance(actor.mv.pos))).collect();
                line.push_back(format!("{:.1} {:?} {:.1}s hp {:.0}+{:.0} v{:.1} box {} crouch {} edit {} build {} sel {} mats {:?} {:?} {near:?} {}", sim.time, bot.act, bot.act_seconds(), actor.health, actor.shield, actor.mv.vel.length(), boxed(&sim, actor), actor.mv.crouch, actor.edit.is_some(), bot.build.busy(), actor.selected, actor.res, actor.action.kind, bot.travel.debug(sim.time)));
            }
        }
        for (watch, actor) in boxes.iter_mut().zip(&sim.actors) {
            let before = watch.over;
            watch.see(&sim, actor, acted[actor.id as usize]);
            if let Some(bot) = ai.bot(actor.id).filter(|_| watch.over > before) {
                t.idlers.push(format!(
                    "seed {seed} {:.0} s bot {} {:?} for {:.1} s building {} healing {:?} | {}",
                    sim.time,
                    actor.id,
                    bot.act,
                    bot.act_seconds(),
                    bot.build.busy(),
                    actor.action.kind,
                    bot.travel.debug(sim.time)
                ));
                t.idlers.extend(story[actor.id as usize].iter().map(|l| format!("      {l}")));
            }
            t.box_seconds += if actor.alive && sim.tick.is_multiple_of(6) && boxed(&sim, actor) { DT * 6.0 } else { 0.0 };
        }
    }
    t.over = boxes.iter().map(|b| b.over).sum();
    t.longest = boxes.iter().map(|b| b.longest).fold(0.0, f32::max);
    t.length = sim.time;
    t.kills = sim.actors.iter().map(|a| a.kills).collect();
    t.kills.sort_unstable_by(|a, b| b.cmp(a));
    t
}

fn matches(island: &Island, count: u64, skill: f32) {
    let all: Vec<Tally> = (1..=count).into_par_iter().map(|seed| whole(island, seed, skill)).collect();
    let n = all.len().max(1) as f32;
    let mut length: Vec<f32> = all.iter().map(|t| t.length).collect();
    length.sort_by(f32::total_cmp);
    println!("== {count} matches: length {:.0} s (10 %: {:.0}, 90 %: {:.0})", at(&length, 0.5), at(&length, 0.1), at(&length, 0.9));
    for (i, name) in ["under 15 m", "15 to 45 m", "45 to 80 m", "beyond 80 m"].iter().enumerate() {
        let (rounds, hits) = (all.iter().map(|t| t.rounds[i][0]).sum(), all.iter().map(|t| t.rounds[i][1]).sum());
        println!("==   {name:12} {:5.1} % of {:.0} rounds a match hit", percent(hits, rounds), rounds as f32 / n);
    }
    let over: u32 = all.iter().map(|t| t.over).sum();
    let longest = all.iter().map(|t| t.longest).fold(0.0, f32::max);
    println!("== idle in a box over {IDLE_LIMIT:.0} s: {:.1} times a match, longest {longest:.0} s; {:.0} bot seconds in boxes a match", over as f32 / n, all.iter().map(|t| t.box_seconds).sum::<f32>() / n);
    all.iter().flat_map(|t| &t.idlers).take(140).for_each(|l| println!("   {l}"));
    let best = |k: usize| all.iter().filter_map(|t| t.kills.get(k)).sum::<u32>() as f32 / n;
    println!("== eliminations of the best three: {:.1} {:.1} {:.1}", best(0), best(1), best(2));
    let mut guns = BTreeMap::<&str, u32>::new();
    all.iter().flat_map(|t| &t.by_gun).for_each(|(g, k)| *guns.entry(g.as_str()).or_default() += k);
    let total: u32 = guns.values().sum();
    let mut guns: Vec<_> = guns.into_iter().collect();
    guns.sort_by_key(|g| std::cmp::Reverse(g.1));
    let line: Vec<String> = guns.iter().map(|(g, k)| format!("{g} {:.0} %", percent(*k, total))).collect();
    println!("== eliminations by: {}", line.join(", "));
}

/// What one match is like for the person, played here by a bot of middling skill.
#[derive(Default, Clone)]
struct Life {
    /// seconds from touching the ground to his end; None = he lived longer than the trial or won
    died: Option<f32>,
    /// seconds from the landing to the first damage by somebody he had not touched
    hit: Option<f32>,
    /// bots that touched the ground within 25 m of him, from 15 s before to 15 s after he did
    beside: u32,
    /// waits between two signs of somebody and between two fights, from minute 2 to minute 9 (seconds)
    signs: Vec<f32>,
    fights: Vec<f32>,
    /// walls and other pieces standing at minute 7, and the length of the match
    pieces: Option<u32>,
    length: f32,
    alive_at: [u32; 3],
}

/// Shots are heard this far, steps of somebody running so far, and opponents are recognised at this distance (metres).
const SHOT_HEARD: f32 = 220.0;
const STEPS_HEARD: f32 = 28.0;
const RECOGNISED: f32 = 130.0;

fn walk_through(island: &Island, seed: u64, skill: f32, until: f32) -> Life {
    let mut sim = Sim::new(island.world.clone(), &island.reg, &SimConfig { seed, bots: 49, ground_start: false });
    let mut ai = AiDirector::new(&sim, AiConfig { skill }, seed);
    ai.set_crops(CropMap::new(&island.world, &island.reg));
    ai.drive_skill(&sim, 0, true, skill);
    let n = sim.actors.len();
    let mut inputs = vec![InputFrame::default(); n];
    let mut life = Life::default();
    let mut touched = vec![None::<(f32, Vec3)>; n];
    let (mut sign, mut fight) = (None::<f32>, None::<f32>);
    let mut started = vec![false; n];
    while sim.phase != Phase::Over && sim.time < 1320.0 {
        ai.think(&sim, &mut inputs);
        sim.step(&inputs);
        let now = sim.time;
        for (i, a) in sim.actors.iter().enumerate() {
            let air = matches!(a.mv.mode, MoveMode::Transport | MoveMode::Skydive | MoveMode::Glide);
            if touched[i].is_none() && !air && now > 20.0 && sim.phase != Phase::Lobby {
                touched[i] = Some((now, a.mv.pos));
            }
        }
        let me = sim.actors[0].clone();
        let mut heard = false;
        let mut fought = false;
        for event in sim.events.drain(..) {
            match event {
                GameEvent::Shot { actor, .. } if actor != 0 => {
                    heard |= sim.actors[actor as usize].mv.pos.distance(me.mv.pos) < SHOT_HEARD;
                }
                GameEvent::Damage { target: 0, by: Some(by), .. } if by != 0 => {
                    fought = true;
                    if let (None, Some((t, _)), false) = (life.hit, touched[0], started[by as usize]) {
                        life.hit = Some(now - t);
                    }
                }
                GameEvent::Damage { target, by: Some(0), .. } if target != 0 => {
                    fought = true;
                    started[target as usize] = true;
                }
                _ => {}
            }
        }
        let Some((down, _)) = touched[0] else { continue };
        for (k, minute) in [1.0, 3.0, 5.0].into_iter().enumerate() {
            if life.alive_at[k] == 0 && now > down + minute * 60.0 {
                life.alive_at[k] = sim.alive() as u32;
            }
        }
        if life.pieces.is_none() && now > 420.0 {
            life.pieces = Some(sim.build.pieces.len() as u32);
        }
        if !me.alive && life.died.is_none() {
            life.died = Some(now - down);
        }
        if me.alive && (120.0..540.0).contains(&(now - down)) {
            if sim.tick.is_multiple_of(10) {
                heard |= sim.actors.iter().skip(1).filter(|o| o.alive).any(|o| {
                    let d = o.mv.pos.distance(me.mv.pos);
                    let steps = d < STEPS_HEARD && o.mv.vel.length() > 3.0;
                    steps || d < RECOGNISED && sim.phys.line_clear(me.mv.eye(), o.mv.eye(), |_| false)
                });
            }
            for (yes, last, waits) in [(heard, &mut sign, &mut life.signs), (fought, &mut fight, &mut life.fights)] {
                let since = *last.get_or_insert(now);
                if yes {
                    if now - since > 1.0 {
                        waits.push(now - since);
                    }
                    *last = Some(now);
                }
            }
        } else if let Some(since) = sign.take() {
            // the wait that the end cuts off counts for as long as it lasted
            life.signs.push(now - since);
            if let Some(since) = fight.take() {
                life.fights.push(now - since);
            }
        }
        if now - down > until || !me.alive && until < 600.0 {
            break;
        }
    }
    if let Some((t, at)) = touched[0] {
        let near = |p: &(f32, Vec3)| (p.0 - t).abs() < 15.0 && p.1.distance(at) < 25.0;
        life.beside = touched.iter().skip(1).flatten().filter(|p| near(p)).count() as u32;
    }
    life.length = sim.time;
    life
}

/// The first four minutes of many matches, or whole ones.
fn lives(island: &Island, count: u64, skill: f32, until: f32) {
    let all: Vec<Life> = (1..=count).into_par_iter().map(|seed| walk_through(island, seed, skill, until)).collect();
    let n = all.len() as u32;
    let dead = |t: f32| all.iter().filter(|l| l.died.is_some_and(|d| d < t)).count() as u32;
    println!("== {n} landings: dead within 5 s {}, 15 s {}, 60 s {} ({:.0} %), 4 min {} ({:.0} %)", dead(5.0), dead(15.0), dead(60.0), percent(dead(60.0), n), dead(240.0), percent(dead(240.0), n));
    let early = |t: f32| all.iter().filter(|l| l.hit.is_some_and(|d| d < t)).count() as u32;
    println!("== hit first by somebody within 8 s of the landing: {}, within 15 s: {}", early(8.0), early(15.0));
    let beside = |k: u32| all.iter().filter(|l| l.beside == k).count();
    println!("== bots that landed within 25 m of him: none {}, one {}, more {}", beside(0), beside(1), all.len() - beside(0) - beside(1));
    let mean = |f: &dyn Fn(&Life) -> f32| all.iter().map(f).sum::<f32>() / n.max(1) as f32;
    println!("== alive 1, 3 and 5 minutes after his landing: {:.1} {:.1} {:.1}", mean(&|l| l.alive_at[0] as f32), mean(&|l| l.alive_at[1] as f32), mean(&|l| l.alive_at[2] as f32));
    if until < 600.0 {
        return;
    }
    println!("== match length {:.0} s; pieces standing at minute 7: {:.0}", mean(&|l| l.length), mean(&|l| l.pieces.unwrap_or(0) as f32));
    for (name, list) in [("sign of somebody", all.iter().map(|l| l.signs.clone()).collect::<Vec<_>>()), ("fight", all.iter().map(|l| l.fights.clone()).collect())] {
        let mut longest: Vec<f32> = list.iter().filter_map(|w| w.iter().copied().reduce(f32::max)).collect();
        longest.sort_by(f32::total_cmp);
        println!("== minute 2 to 9, longest wait for a {name} per match: half {:.0} s, nine of ten {:.0} s, worst {:.0} s ({} matches)", at(&longest, 0.5), at(&longest, 0.9), at(&longest, 1.0), longest.len());
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let what = args.first().map_or("range", String::as_str);
    let count = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(60);
    let skill = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0.5);
    let mut island = Island::new(true);
    let number = |i: usize| args.get(i).and_then(|s| s.parse().ok());
    island.hand = number(3).zip(number(4));
    match what {
        "range" => range(&island, count, skill),
        "far" => far(&island, count, skill),
        "heads" => heads(&island, count, skill),
        "landing" => lives(&island, count, skill, 245.0),
        "life" => lives(&island, count, skill, 2000.0),
        "match" => matches(&island, count, skill),
        _ => {
            for seed in 1..=count {
                let mut stage = Stage::new(&island, seed, skill);
                println!("-- {seed}");
                if let Some(answer) = far_trial(&mut stage, 1, 60.0 + (seed % 10) as f32 * 10.0, true) {
                    println!("-- {seed}: {} {answer:?}", answer.kind());
                }
            }
        }
    }
}
