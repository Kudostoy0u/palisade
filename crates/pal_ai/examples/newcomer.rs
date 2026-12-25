//! How long does a newcomer live, and when does the next fight come? `cargo run --release -p pal_ai --example newcomer -- [matches] [first seed] [skill of the newcomer] [skill of the opponents] [strength of `Tune::first`]`
//! One newcomer (actor 0, low skill) per match lands where it likes among 49 opponents of normal skill. A contact is a shot by it or damage to it from a person;
//! contacts less than 12 s apart are one fight. A death also says weapon, distance, how many people hit it in the last 3 s and how long it took from the first hit of the last fight. Times count from the moment it touches the ground. Lines with `==` are the result.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::sync::Arc;
#[derive(Default)]
struct Out { seed: u64, landed: f32, lived: f32, won: bool, by_person: bool, empty_hands: bool, /** longest time with nobody seen or heard and nothing picked up */ quiet: f32, /** longest time with nobody seen or heard and no shot within 150 m */ silence: f32, /** people who came into sight within 120 m */ met: u32, fights: Vec<(f32, f32)>, gun: Option<f32>, end: Option<End> }

/// How a life ended that a person took.
#[derive(Clone, Copy)]
struct End {
    weapon: Option<ItemKind>,
    /// from the one who shot last (metres)
    distance: f32,
    /// people who hit him in the last 3 s
    people: usize,
    /// from the first hit after 5 s without one to the end (seconds)
    took: f32,
    /// how many of the hits in that time were to the head, and how many there were
    heads: usize,
    hits: usize,
    /// did he shoot back in that time?
    answered: bool,
    /// health and shield before the first of them
    had: f32,
}

impl End {
    /// Snipers and shotguns up close may be quick.
    fn may_be_quick(&self) -> bool {
        self.weapon.is_some_and(|w| w == ItemKind::Sniper || w.is_shotgun() && self.distance < 6.0)
    }

    fn weapon_name(&self) -> String {
        self.weapon.map_or("unknown".into(), |w| format!("{w:?}"))
    }
}

/// One hit on the newcomer.
struct Blow {
    t: f32,
    by: ActorId,
    head: bool,
    /// his health and shield just before
    had: f32,
}

/// Looks back from the end over the hits that belong together.
fn the_end(s: &Sim, blows: &[Blow], shots: &[f32], killer: ActorId, weapon: Option<ItemKind>) -> End {
    let now = s.time;
    let mut first = blows.len();
    while first > 0 && blows.get(first).map_or(now, |b| b.t) - blows[first - 1].t < 5.0 {
        first -= 1;
    }
    let last = &blows[first..];
    let began = last.first().map_or(now, |b| b.t);
    let mut people: Vec<ActorId> = last.iter().filter(|b| now - b.t <= 3.0).map(|b| b.by).collect();
    people.sort_unstable();
    people.dedup();
    let distance = s.actors.get(killer as usize).map_or(f32::NAN, |k| k.mv.pos.distance(s.actors[0].mv.pos));
    let heads = last.iter().filter(|b| b.head).count();
    let had = last.first().map_or(0.0, |b| b.had);
    End { had, weapon, distance, people: people.len(), took: now - began, heads, hits: last.len(), answered: shots.iter().any(|t| *t >= began) }
}

/// The deaths by a person: a line for each weapon, then by the number of people.
fn table(ends: &[End]) {
    let line = |name: &str, e: &[&End]| {
        let part = |f: &dyn Fn(&End) -> bool| e.iter().filter(|e| f(e)).count();
        let of = |f: &dyn Fn(&End) -> f32| mid(e.iter().map(|e| f(e)).collect());
        println!(
            "== {name:<26}{:>4} | under 1 s {:>3}, 2 s {:>3} | from first hit {:>5.2} s, {:>4.0} m, hits {:>2.0}, to the head {:>3.0} % | two or more people {:>3} | under 6 m {:>3} | shot back {:>3}",
            e.len(), part(&|e| e.took < 1.0), part(&|e| e.took < 2.0), of(&|e| e.took), of(&|e| e.distance), of(&|e| e.hits as f32),
            100.0 * e.iter().map(|e| e.heads).sum::<usize>() as f32 / e.iter().map(|e| e.hits).sum::<usize>().max(1) as f32,
            part(&|e| e.people > 1), part(&|e| e.distance < 6.0), part(&|e| e.answered)
        );
    };
    let slow = |t: f32| 100.0 * ends.iter().filter(|e| e.took < t && !e.may_be_quick()).count() as f32 / ends.len().max(1) as f32;
    let plain = |t: f32| 100.0 * ends.iter().filter(|e| e.took < t).count() as f32 / ends.len().max(1) as f32;
    println!("== GOAL without snipers and shotguns under 6 m: under 1 s {:.1} % (8), under 2 s {:.1} % (25); plain {:.1} and {:.1} %", slow(1.0), slow(2.0), plain(1.0), plain(2.0));
    for (name, t) in [("1 s", 1.0), ("2 s", 2.0)] {
        let quick: Vec<&End> = ends.iter().filter(|e| e.took < t && !e.may_be_quick()).collect();
        let hale = quick.iter().filter(|e| e.had >= 100.0).count();
        println!("== of the {} under {name} in that goal {hale} had 100 or more health and shield at the first hit ({:.1} % of all), {} less than 50, median {:.0}", quick.len(), 100.0 * hale as f32 / ends.len().max(1) as f32, quick.iter().filter(|e| e.had < 50.0).count(), mid(quick.iter().map(|e| e.had).collect()));
    }
    let mut names: Vec<String> = ends.iter().map(|e| e.weapon_name()).collect();
    names.sort();
    names.dedup();
    names.sort_by_key(|n| std::cmp::Reverse(ends.iter().filter(|e| e.weapon_name() == *n).count()));
    println!("== deaths by a person (medians per line)");
    line("all", &ends.iter().collect::<Vec<_>>());
    for n in &names {
        line(n, &ends.iter().filter(|e| e.weapon_name() == *n).collect::<Vec<_>>());
    }
    line("all, under 1 s", &ends.iter().filter(|e| e.took < 1.0).collect::<Vec<_>>());
    line("all, 1 to 2 s", &ends.iter().filter(|e| (1.0..2.0).contains(&e.took)).collect::<Vec<_>>());
    for n in 1..=3 {
        line(&format!("hit by {n}{}", if n == 3 { " or more" } else { "" }), &ends.iter().filter(|e| e.people.max(1) == n || n == 3 && e.people > 3).collect::<Vec<_>>());
    }
}
/// Counts what somebody carries: more than before means that he has picked something up.
trait Wares {
    fn wares(&self) -> u32;
}

impl Wares for Actor {
    fn wares(&self) -> u32 {
        self.ammo.iter().sum::<u32>() + self.slots.iter().flatten().map(|s| 1000 + s.count as u32).sum::<u32>()
    }
}

/// Share (0 to 1) of those who have had their second fight `at` seconds after landing. Whoever dies before counts as no
/// longer observed, so that the figure does not change because people live longer.
fn second_by(r: &[Out], at: f32) -> f32 {
    let mut ends: Vec<(f32, bool)> = r.iter().map(|o| o.fights.get(1).map_or((o.lived, false), |f| (f.0, true))).collect();
    ends.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut without = 1.0;
    for (i, (_, second)) in ends.iter().enumerate().take_while(|(_, e)| e.0 <= at) {
        if *second {
            without *= 1.0 - 1.0 / (ends.len() - i) as f32;
        }
    }
    1.0 - without
}

/// Who comes into sight again after so many seconds counts once more.
const ANEW: f32 = 10.0;

fn play(w: &Arc<WorldData>, reg: &MeshRegistry, seed: u64, novice: f32, others: f32, first: f32) -> Out {
    let mut s = Sim::new(w.clone(), reg, &SimConfig { seed, bots: 49, ground_start: false });
    let mut ai = AiDirector::new(&s, AiConfig { skill: others }, seed); ai.set_crops(CropMap::new(w, reg)); ai.drive_skill(&s, 0, true, novice); ai.tune.first = first; if std::env::var_os("FIGHTS").is_some() { ai.fights_everybody(0) }
    let mut inp = vec![InputFrame::default(); s.actors.len()]; let mut o = Out { seed, landed: -1.0, ..Default::default() }; let mut air = false;
    let (mut busy, mut wares) = (0.0f32, 0u32);
    let (mut company, mut in_sight) = (0.0f32, vec![-99.0f32; s.actors.len()]);
    let (mut blows, mut shots): (Vec<Blow>, Vec<f32>) = (vec![], vec![]);
    while s.phase != Phase::Over && s.time < 60.0 * 22.0 {
        ai.think(&s, &mut inp); let had = s.actors[0].health + s.actors[0].shield; s.step(&inp);
        let flying = matches!(s.actors[0].mv.mode, MoveMode::Skydive | MoveMode::Glide); air |= flying;
        if air && o.landed < 0.0 && !flying { o.landed = s.time }
        let down = o.landed >= 0.0; let t = if down { s.time - o.landed } else { 0.0 }; if down && o.gun.is_none() && loot::armed(&s.actors[0]) { o.gun = Some(t) }
        let had_wares = std::mem::replace(&mut wares, s.actors[0].wares());
        let noticed = ai.bot(0).is_some_and(|b| b.senses.contacts.iter().any(|k| k.visible || s.time - k.known < 0.1));
        if !down || noticed || wares > had_wares || !s.actors[0].alive { busy = s.time }
        o.quiet = o.quiet.max(s.time - busy);
        let here = s.actors[0].mv.pos;
        let near_shot = |e: &GameEvent| matches!(e, GameEvent::Shot { actor, muzzle, .. } if *actor != 0 && muzzle.distance(here) < 150.0);
        if !down || noticed || !s.actors[0].alive || s.events.iter().any(near_shot) { company = s.time }
        o.silence = o.silence.max(s.time - company);
        for k in ai.bot(0).iter().flat_map(|b| &b.senses.contacts).filter(|k| down && k.visible && k.pos.distance(here) < 120.0) {
            if let Some(last) = in_sight.get_mut(k.id as usize) {
                o.met += u32::from(s.time - *last > ANEW);
                *last = s.time;
            }
        }
        for e in std::mem::take(&mut s.events) {
            let contact = match &e { GameEvent::Shot { actor: 0, .. } => true, GameEvent::Damage { target: 0, by: Some(b), .. } => *b != 0, _ => false };
            if contact && down { match o.fights.last_mut() { Some(f) if t - f.1 < 12.0 => f.1 = t, _ => o.fights.push((t, t)) } }
            match &e {
                GameEvent::Shot { actor: 0, .. } => shots.push(s.time),
                GameEvent::Damage { target: 0, by: Some(b), head, .. } if *b != 0 => blows.push(Blow { t: s.time, by: *b, head: *head, had }),
                GameEvent::Eliminated { actor: 0, by: Some(b), item, .. } if *b != 0 => o.end = Some(the_end(&s, &blows, &shots, *b, *item)),
                _ => {}
            }
            if let GameEvent::Eliminated { actor: 0, by, .. } = e { o.lived = t; o.by_person = by.is_some(); o.empty_hands = o.gun.is_none(); return o }
        }
    }
    o.lived = s.time - o.landed.max(0.0); o.won = s.actors[0].alive; o
}
fn mid(mut v: Vec<f32>) -> f32 { v.sort_by(f32::total_cmp); if v.is_empty() { f32::NAN } else { v[v.len() / 2] } }
/// Longest stretch without a fight, from the landing to the end of its life.
fn gap(o: &Out) -> f32 { let (mut last, mut g) = (0.0, 0.0f32); for f in &o.fights { g = g.max(f.0 - last); last = f.1 } g.max(o.lived - last) }
fn main() {
    let a: Vec<f32> = std::env::args().skip(1).filter_map(|s| s.parse().ok()).collect(); let (n, first, skill) = (a.first().copied().unwrap_or(60.0) as u64, a.get(1).copied().unwrap_or(1.0) as u64, a.get(2).copied().unwrap_or(0.15)); let others = a.get(3).copied().unwrap_or(0.5); let hold = a.get(4).copied().unwrap_or(1.0);
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); pal_build::register(&mut reg); pal_world::proxy::fill(&mut reg); let w = Arc::new(pal_world::generate(1, &reg));
    let r: Vec<Out> = (first..first + n).into_par_iter().map(|s| play(&w, &reg, s, skill, others, hold)).collect();
    for o in &r { println!("seed {:3} landed {:5.1} lived {:6.1} {} gun {} longest gap {:5.1} silence {:5.1} met {:3} quiet {:5.1} fights {}", o.seed, o.landed, o.lived, if o.won { "WON" } else if o.by_person { "by a person" } else { "by Squall or fall" }, o.gun.map_or("never".into(), |g| format!("{g:.0}")), gap(o), o.silence, o.met, o.quiet, o.fights.iter().map(|f| format!("{:.0}-{:.0}", f.0, f.1)).collect::<Vec<_>>().join(" ")); if let Some(e) = &o.end { println!("   end: {} from {:.0} m, {} people in the last 3 s, {:.2} s from the first hit, {} hits, {} to the head, shot back {}", e.weapon_name(), e.distance, e.people, e.took, e.hits, e.heads, e.answered) } }
    let share = |f: &dyn Fn(&Out) -> bool| r.iter().filter(|o| f(o)).count(); let dead = |t: f32| share(&|o| !o.won && o.lived <= t); let second: Vec<f32> = r.iter().filter_map(|o| o.fights.get(1).map(|f| f.0)).collect();
    println!("== {n} landings from seed {first}, newcomer skill {skill}, opponents {others}, first moments {hold}");
    println!("== lives: median {:.0} s; dead within 5 s {}, 15 s {}, 60 s {}, 4 min {}; before the first gun {}; not by a person {}; won {}", mid(r.iter().map(|o| o.lived).collect()), dead(5.0), dead(15.0), dead(60.0), dead(240.0), share(&|o| o.empty_hands), share(&|o| !o.won && !o.by_person), share(&|o| o.won));
    println!("== second fight: seen by {} of {n}, median start {:.0} s after landing; first fight median {:.0} s", second.len(), mid(second.clone()), mid(r.iter().filter_map(|o| o.fights.first().map(|f| f.0)).collect()));
    println!("== second fight within 150 s {:.1} %, within 200 s {:.1} % (goal 45, later 50; a death counts as no longer observed)", 100.0 * second_by(&r, 150.0), 100.0 * second_by(&r, 200.0));
    println!("== longest quiet stretch of a life (nobody seen or heard, nothing picked up): median {:.0} s", mid(r.iter().map(|o| o.quiet).collect()));
    let mut silence: Vec<f32> = r.iter().map(|o| o.silence).collect();
    silence.sort_by(f32::total_cmp);
    let p90 = silence.get(silence.len() * 9 / 10).copied().unwrap_or(0.0);
    println!("== longest silence of a life (nobody seen or heard, no shot within 150 m): median {:.0} s, p90 {p90:.0} s (over 150 s: too far apart, row S16)", mid(silence));
    let minutes: f32 = r.iter().map(|o| o.lived).sum::<f32>() / 60.0;
    println!("== comes into sight within 120 m: {:.2} people a minute (again after 10 s out of sight counts anew)", r.iter().map(|o| o.met).sum::<u32>() as f32 / minutes);
    println!("== NOTE: the newcomer is a weak bot, our stand-in for a person; {}", if std::env::var_os("FIGHTS").is_some() { "this one fights whoever he sees within 60 m" } else { "this one keeps out of most fights" });
    for at in [150.0f32, 200.0] {
        let alive = r.iter().filter(|o| o.lived >= at).count();
        let had = r.iter().filter(|o| o.lived >= at && o.fights.get(1).is_some_and(|f| f.0 <= at)).count();
        println!("== alive {at:.0} s after landing: {alive} of {n}, of them had their second fight by then: {had} ({:.0} %)", 100.0 * had as f32 / alive.max(1) as f32);
    }
    let long: Vec<&Out> = r.iter().filter(|o| o.lived >= 240.0).collect(); println!("== longest stretch without a fight, {} who lived 4 min or more: median {:.0} s, over 2 min {}, worst {:.0} s", long.len(), mid(long.iter().map(|o| gap(o)).collect()), long.iter().filter(|o| gap(o) > 120.0).count(), long.iter().map(|o| gap(o)).fold(0.0, f32::max));
    table(&r.iter().filter_map(|o| o.end).collect::<Vec<_>>());
}
