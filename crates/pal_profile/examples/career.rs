//! Tuning on real matches: `cargo run --release -p pal_profile --features matches --example career -- [matches] [first seed]`.
//! Plays full 50-player matches with the shipped AI, keeps one Survey Log per actor, and reports what a match pays by skill. Then every actor "seat" that plays
//! at a given level becomes a pool of matches, and careers of 50 matches are replayed through the real log.
use pal_ai::*;
use pal_core::*;
use pal_profile::*;
use pal_sim::*;
use rayon::prelude::*;
use std::sync::Arc;

/// What one actor did, as the log saw it: enough to replay the match into another log.
#[derive(Clone)]
enum Step { Event(GameEvent), Found(Found), Tick(LocalTick) }
#[derive(Clone)]
struct Seat { skill: f32, place: u32, steps: Vec<Step>, shots: u32, hits: u32 }

fn play(w: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, skill: f32) -> Vec<Seat> {
    let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false }); let mut ai = AiDirector::new(&s, AiConfig { skill }, seed); ai.drive_skill(&s, 0, true, skill); let n = s.actors.len(); let mut inp = vec![InputFrame::default(); n];
    let mut seats: Vec<Seat> = (0..n).map(|i| Seat { skill: ai.bot(i as u32).map_or(skill, |b| b.t.skill), place: 0, steps: vec![], shots: 0, hits: 0 }).collect(); let mut target = vec![None; n];
    while s.phase != Phase::Over && s.time < 60.0 * 22.0 {
        for (t, a) in target.iter_mut().zip(&s.actors) { *t = a.interact } let was: Vec<bool> = s.chests.iter().map(|c| c.opened).collect(); let was_s: Vec<bool> = s.supplies.iter().map(|c| c.opened).collect();
        ai.think(&s, &mut inp); s.step(&inp);
        for e in std::mem::take(&mut s.events) {
            use GameEvent as E; let who = match e { E::Eliminated { actor, by, .. } => { if let Some(b) = by { seats[b as usize].steps.push(Step::Event(e)) } Some(actor) } E::Damage { by, target, .. } => { if let Some(b) = by { seats[b as usize].steps.push(Step::Event(e)) } Some(target) }
                E::TransportStart => { for x in &mut seats { x.steps.push(Step::Event(e)) } None } E::MatchWon { .. } => { for x in &mut seats { x.steps.push(Step::Event(e)) } None }
                E::HarvestHit { actor, .. } | E::PiecePlaced { actor, .. } | E::EditConfirm { actor, .. } | E::ConsumeEnd { actor, .. } | E::TransportJump { actor, .. } | E::Shot { actor, .. } | E::StormDamage { actor } => Some(actor), _ => None };
            if let Some(i) = who { seats[i as usize].steps.push(Step::Event(e)) }
        }
        for i in 0..n { let f = match target[i] { Some(Interact::Chest(c)) => (!was[c as usize] && s.chests[c as usize].opened).then(|| if s.chests[c as usize].ammo { Found::AmmoCase } else { Found::Locker }), Some(Interact::Supply(c)) => (!was_s[c as usize] && s.supplies[c as usize].opened).then_some(Found::SupplyCrate), _ => None };
            // two actors at one lid in one tick: the one that was finished holding it
            if let Some(f) = f { if s.actors[i].interact != target[i] { seats[i].steps.push(Step::Found(f)) } } }
        if s.tick % 6 == 0 { for (x, a) in seats.iter_mut().zip(&s.actors) { if a.alive { x.steps.push(Step::Tick(LocalTick { dt: 0.1, pos: a.mv.pos, mode: a.mv.mode, circle: s.storm.phase })) } } }
    }
    for (x, a) in seats.iter_mut().zip(&s.actors) { x.place = a.place.max(1); x.shots = a.shots; x.hits = a.hits } seats
}
fn replay(p: &mut Profile, s: &Seat, me: u32) -> Ledger {
    p.begin(MatchInfo { local: me, players: 50, outfit: 0, when: 0, ground_start: false }); for x in &s.steps { match x { Step::Event(e) => p.event(e), Step::Found(f) => p.opened(*f), Step::Tick(t) => p.tick(t) } }
    p.finish(&MatchEnd { place: s.place, shots: s.shots, hits: s.hits, by: "", with: "" }).unwrap_or_else(|| panic!("seat {me} never left the Courier"))
}
/// Runs of careers per row, and matches in each: enough for the dearest thing.
const CHIT_RUNS: u64 = 200;
const CHIT_MATCHES: usize = 80;

/// Chits: a small gesture, a larger one, a plain canvas, a rare one, and a great deal.
const PRICES: [u32; 5] = [90, 150, 200, 300, 2_500];

/// What one kind of player gets for the shop, first matches included, and how long things take to earn.
fn chit_row(name: &str, pool: &[&(u32, Seat)], group: u64, fresh: &(dyn Fn(u64) -> Profile + Sync)) {
    let runs: Vec<Vec<(u32, bool)>> = (0..CHIT_RUNS)
        .into_par_iter()
        .map(|run| {
            let mut rng = math::Rng::new(run * 31 + group);
            let mut profile = fresh(run);
            let mut one = || {
                let (me, seat) = pool[rng.below(pool.len())];
                let ledger = replay(&mut profile, seat, *me);
                (ledger.chits, ledger.lines.iter().any(|line| line.kind == LineKind::Commission))
            };
            (0..CHIT_MATCHES).map(|_| one()).collect()
        })
        .collect();
    let mean = |values: &[u32]| values.iter().sum::<u32>() as f32 / values.len().max(1) as f32;
    let mut all: Vec<u32> = runs.iter().flatten().map(|m| m.0).collect();
    let with: Vec<u32> = runs.iter().flatten().filter(|m| m.1).map(|m| m.0).collect();
    let without: Vec<u32> = runs.iter().flatten().filter(|m| !m.1).map(|m| m.0).collect();
    all.sort_unstable();
    let at = |share: usize| all[(all.len() * share / 100).min(all.len() - 1)];
    let matches_to = |price: u32| {
        let mut needed: Vec<usize> = runs.iter().map(|run| reached(run, price)).collect();
        needed.sort_unstable();
        format!("{} / {}", needed[needed.len() / 2], needed[needed.len() * 9 / 10])
    };
    let share = with.len() as f32 / all.len() as f32 * 100.0;
    println!(
        "| {name} | {} | {:.0} | {} | {} to {} | {share:.0} % | {:.0} / {:.0} | {} |",
        all.len(), mean(&all), at(50), at(10), at(90), mean(&with), mean(&without),
        PRICES.map(matches_to).join(" | ")
    );
}

/// Matches until a career has earned `price` chits; one more than it has if it never does.
fn reached(run: &[(u32, bool)], price: u32) -> usize {
    let mut sum = 0;
    run.iter().position(|m| { sum += m.0; sum >= price }).map_or(run.len() + 1, |index| index + 1)
}

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let num = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d); let (n, first) = (num(0, 12), num(1, 1)); let t = std::time::Instant::now();
    let mut reg = MeshRegistry::new(); pal_build::register(&mut reg); pal_world::proxy::fill(&mut reg); let w = Arc::new(pal_world::generate(1, &reg)); println!("island {} places, {:.0} s", w.pois.iter().filter(|p| p.named).count(), t.elapsed().as_secs_f32());
    // three lobbies' worth of skill, so there are weak, middling and strong seats
    let all: Vec<(u32, Seat)> = (0..n).into_par_iter().flat_map_iter(|k| play(&w, &reg, first + k, [0.25, 0.5, 0.75][k as usize % 3]).into_iter().enumerate().map(|(i, s)| (i as u32, s)).collect::<Vec<_>>()).collect(); println!("{n} matches, {} seats, {:.0} s", all.len(), t.elapsed().as_secs_f32());
    let fresh = |seed| { let mut p = Profile::new(seed); p.set_places(&w.pois); p };
    // ---- every seat as somebody's first match
    let firsts: Vec<(Ledger, u32)> = all.par_iter().enumerate().map(|(k, (i, s))| (replay(&mut fresh(k as u64), s, *i), s.place)).collect();
    let (lines, one) = (firsts.iter().map(|l| l.0.lines.len()).min().unwrap_or(0), firsts.iter().filter(|l| !l.0.unlocked.is_empty()).count()); let mut m: Vec<u32> = firsts.iter().map(|l| l.0.earned).collect(); m.sort_unstable();
    println!("\nFirst match, {} of them: fewest lines {lines}, with an unlock {one}, marks min {} median {} p90 {} max {}", m.len(), m[0], m[m.len() / 2], m[m.len() * 9 / 10], m[m.len() - 1]);
    // ---- what a later match pays, by result
    println!("\n| finish | matches | marks | knockouts | places | lockers | crates | circles | pieces | materials | minutes | km |\n|---|---|---|---|---|---|---|---|---|---|---|---|");
    let probe: Vec<(u32, Ledger, Vec<u64>, Tally)> = all.par_iter().map(|(i, s)| { let mut p = fresh(1); replay(&mut p, s, *i); let l = replay(&mut p, s, *i); use Metric::*; let all = Metric::ALL.map(|m| p.total(m) as u32 / 2); let k = [Elims, Places, Lockers, Crates, Circles, Pieces, Timber, Brick, Metal, Minutes, Metres].map(|m| p.total(m) / 2); (s.place, l, k.to_vec(), all) }).collect();
    for (name, lo, hi) in [("win", 1, 1), ("2-10", 2, 10), ("11-25", 11, 25), ("26-50", 26, 50), ("all", 1, 50)] { let v: Vec<_> = probe.iter().filter(|p| p.0 >= lo && p.0 <= hi).collect(); let c = v.len().max(1) as f32; let g = |k: usize| v.iter().map(|p| p.2[k]).sum::<u64>() as f32 / c;
        let marks = v.iter().map(|p| p.1.lines.iter().filter(|l| l.kind != LineKind::Commission).map(|l| l.marks).sum::<u32>()).sum::<u32>() as f32 / c; println!("| {name} | {} | {marks:.0} | {:.2} | {:.2} | {:.2} | {:.2} | {:.1} | {:.0} | {:.0} | {:.1} | {:.2} |", v.len(), g(0), g(1), g(2), g(3), g(4), g(5), g(6) + g(7) + g(8), g(9), g(10) / 1000.0) }
    // ---- careers: a player of one level draws matches from the seats nearest that level
    let mut by_skill: Vec<&(u32, Seat)> = all.iter().collect(); by_skill.sort_by(|a, b| a.1.skill.total_cmp(&b.1.skill)); let third = by_skill.len() / 3;
    // ---- how long each commission takes somebody who does not even try, among the players it is offered to
    println!("\n| commission | average per match, beginner / regular / strong | median matches, same | p90 |\n|---|---|---|---|");
    let mut order: Vec<usize> = (0..all.len()).collect(); order.sort_by(|a, b| all[*a].1.skill.total_cmp(&all[*b].1.skill));
    for c in &POOL { let (mut avg, mut med, mut p90) = (vec![], vec![], vec![]); for g in 0..3 { let ix = &order[g * third..(g + 1) * third]; let m = |k: Metric, i: usize| if k == Metric::NamedPlace { 0 } else { probe[i].3[k as usize] }; let mean = |k| ix.iter().map(|i| m(k, *i)).sum::<u32>() as f32 / third as f32; avg.push(format!("{:.1}", mean(c.metric)));
        if c.gate.is_some_and(|(k, a)| mean(k) < a) { med.push("not offered".into()); p90.push("".into()); continue }
        let mut rng = math::Rng::new(g as u64); let mut v: Vec<u32> = (0..2000).map(|_| { let mut have = 0; for k in 1..60 { let x = m(c.metric, *rng.pick(ix)); have = if c.single { x } else { have + x }; if have >= c.target { return k } } 60 }).collect(); v.sort_unstable(); med.push(v[1000].to_string()); p90.push(v[1800].to_string()) }
        println!("| {} | {} | {} | {} |", c.title, avg.join(" / "), med.join(" / "), p90.join(" / ")) }
    println!("\n| player | marks/match | rank after 1 | 3 | 5 | 10 | 20 | 30 | 50 | matches per rank, 1-10 | 11-50 | commissions/match | longest open |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|"); let mut diary = vec![];
    for (g, name) in ["beginner", "regular", "strong"].iter().enumerate() {
        let pool = &by_skill[g * third..(g + 1) * third]; let runs: Vec<(Vec<u32>, u64, usize, u32, Vec<String>)> = (0..200u64).into_par_iter().map(|r| {
            let mut rng = math::Rng::new(r * 31 + g as u64); let mut p = fresh(r); let (mut ranks, mut done, mut open, mut worst, mut log) = (vec![], 0, [0u32; 3], 0, vec![]);
            for k in 0..50 { let (i, s) = pool[rng.below(pool.len())]; let l = replay(&mut p, s, *i); ranks.push(l.after.rank); for (o, c) in open.iter_mut().zip(&l.commissions) { *o += 1; if c.done { worst = worst.max(*o); done += 1; *o = 0 } } worst = worst.max(open.into_iter().max().unwrap_or(0));
                if r == 0 { log.push(format!("| {} | {} | {} | {} | {} {} | {} | {} |", k + 1, Ordinal(l.result.place), l.result.elims, l.earned, l.after.rank, l.after.title, l.unlocked.iter().map(|u| u.name).collect::<Vec<_>>().join(", "), l.commissions.iter().filter(|c| c.done).map(|c| c.title.to_string()).collect::<Vec<_>>().join("; "))) } }
            (ranks, p.marks(), done, worst, log) }).collect(); let c = runs.len() as f32; let at = |k: usize| runs.iter().map(|r| r.0[k - 1]).sum::<u32>() as f32 / c; let mut w: Vec<u32> = runs.iter().map(|r| r.3).collect(); w.sort_unstable();
        println!("| {name} | {:.0} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} | {:.2} | median {} |", runs.iter().map(|r| r.1).sum::<u64>() as f32 / c / 50.0, at(1), at(3), at(5), at(10), at(20), at(30), at(50), 9.0 / (at(10) - at(1)), 40.0 / (at(50) - at(10)), runs.iter().map(|r| r.2).sum::<usize>() as f32 / c / 50.0, w[w.len() / 2]);
        if g == 1 { diary = runs[0].4.clone() } }
    println!("\nOne regular player, 50 matches:\n| match | finish | knockouts | marks | rank | unlocked | commissions done |\n|---|---|---|---|---|---|---|"); for d in diary { println!("{d}") }
    println!("\n| player | matches | chits per match, mean | median | p10 to p90 | with a task done | mean with / without | matches to 90 | 150 | 200 | 300 | 2500, median and p90 |\n|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (g, name) in ["beginner", "regular", "strong"].iter().enumerate() { chit_row(name, &by_skill[g * third..(g + 1) * third], g as u64, &fresh) }
    chit_row("all", &by_skill, 3, &fresh);
    println!("\n{:.0} s in total", t.elapsed().as_secs_f32());
}
