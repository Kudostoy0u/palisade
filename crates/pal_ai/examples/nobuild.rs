//! The mode without building against the same matches with it, in numbers.
//! `cargo run --release -p pal_ai --example nobuild -- [matches] [first seed] [words]`
//!
//! Words: `build` plays with building, `team=4` in squads (2 duos, 3 trios), `buffer=75` and `walls=2` try other rules (`NoBuildRules`), `each` prints
//! a line per match, `trace` one per very long spell on one spot. The seeds, the island and the bots are the same in every run, so two runs differ only in
//! what the words say. One row of the table is one line beginning with `==`.
use pal_ai::{bot::Act, cover, *};
use pal_core::{mode::*, phys::Owner, *};
use pal_sim::*;
use rayon::prelude::*;
use std::{collections::BTreeMap, sync::Arc};

/// A match that is not over by then is cut off and counted as not finished (seconds).
const LONGEST: f32 = 1320.0;
/// After so long without a hit the next one begins a new fight (seconds), as in `matches.rs`.
const NEW_FIGHT: f32 = 8.0;
/// Upper ends of the distance bands (metres).
const BANDS: [f32; 5] = [8.0, 20.0, 40.0, 70.0, f32::MAX];
/// Cover farther than this from somebody does not help him (metres).
const NEAR_COVER: f32 = 20.0;
/// Nobody should stand on one spot for longer (seconds), and what counts as one spot (metres).
const TOO_STILL: f32 = 6.0;
const ONE_SPOT: f32 = 1.5;
/// `trace` prints a spell when it gets longer than each of these (seconds).
const TRACED: [f32; 3] = [8.0, 15.0, 30.0];
/// Somebody hit this recently is under fire (seconds).
const UNDER_FIRE: f32 = 3.0;
/// Eyes of a shooter above his feet (metres).
const EYE: f32 = 1.6;

/// What one actor is going through.
#[derive(Clone, Default)]
struct Life {
    /// first and last hit of the present fight (sim time)
    fight: (f32, f32),
    /// where he has been since when without leaving the spot
    spot: Vec3,
    still: f32,
    /// changes of activity since then
    act: Option<Act>,
    changes: u32,
    /// the activities since then, each with its beginning (seconds on the spot), and how long the legs wanted to move
    story: Vec<(f32, &'static str)>,
    pushing: f32,
    /// where he was last behind cover, or where he came under fire
    run_from: Option<Vec3>,
    counted: bool,
}

#[derive(Default)]
struct Tally {
    seed: u64,
    length: f32,
    over: bool,
    fights: Vec<f32>,
    bands: [u32; 5],
    out: u32,
    squall: u32,
    falls: u32,
    /// deaths by somebody's hand, and those with no cover from him within `NEAR_COVER`
    shot: u32,
    bare: u32,
    /// alive when circle 1.. has closed, and the eliminations by circle (all, by the Squall)
    alive_at: Vec<usize>,
    by_circle: Vec<(u32, u32, f32)>,
    pieces: u32,
    materials: u32,
    things_broken: u32,
    walls_broken: u32,
    heals: u32,
    /// rounds and pellets fired by everybody, and how many of them hit somebody
    shots: (u32, u32),
    /// runs of more than `NEAR_COVER` in the open under fire although cover was nearer, by activity
    long_runs: BTreeMap<&'static str, u32>,
    under_fire: f32,
    /// spells longer than `TOO_STILL` by activity, and the longest
    still: BTreeMap<&'static str, u32>,
    causes: BTreeMap<String, u32>,
    longest_still: BTreeMap<&'static str, f32>,
    acts: [f32; 10],
    think: Vec<f32>,
}

/// Processor time of this thread (ms): a busy box cannot make it longer.
fn cpu_ms() -> f64 {
    #[repr(C)]
    struct Time {
        s: i64,
        n: i64,
    }
    extern "C" {
        fn clock_gettime(id: i32, t: *mut Time) -> i32;
    }
    let id = if cfg!(target_os = "macos") { 16 } else { 3 };
    let mut t = Time { s: 0, n: 0 };
    unsafe { clock_gettime(id, &mut t) };
    t.s as f64 * 1e3 + t.n as f64 / 1e6
}

/// Is there a place within `NEAR_COVER` of `at` that is hidden from `eye`? Looks every 2 m.
fn cover_near(sim: &Sim, ai: &AiDirector, eye: Vec3, at: Vec3) -> bool {
    let rings = (NEAR_COVER / 2.0) as usize;
    cover::hidden(sim, eye, at) || (1..=rings).any(|ring| {
        let around = 6 + ring * 3;
        (0..around).any(|k| {
            let p = at + math::yaw_dir(k as f32 / around as f32 * std::f32::consts::TAU) * ring as f32 * 2.0;
            let feet = ai.nav().nearest(&sim.phys, p, 0.9);
            feet.is_some_and(|feet| (feet.y - at.y).abs() < 4.0 && cover::hidden(sim, eye, feet))
        })
    })
}

/// Why somebody has not moved: he changes his mind, his legs push against something, or he just stands there.
fn cause(life: &Life, act: &str) -> String {
    let what = match () {
        _ if life.changes >= 4 => "changes its mind",
        _ if life.pushing > life.still * 0.5 => "pushes",
        _ => "stands",
    };
    let mut acts: Vec<&str> = if life.changes >= 4 { life.story.iter().map(|s| s.1).collect() } else { vec![act] };
    acts.sort_unstable();
    acts.dedup();
    format!("{}: {what}", acts.join("+"))
}

struct Match<'a> {
    sim: Sim,
    ai: AiDirector,
    inputs: Vec<InputFrame>,
    lives: Vec<Life>,
    t: Tally,
    walls: &'a [bool],
    trace: bool,
    meshes: &'a MeshRegistry,
}

impl Match<'_> {
    fn act(&self, id: ActorId) -> &'static str {
        self.ai.bot(id).map_or("person", |b| Act::NAMES[b.act.index()])
    }

    fn take(&mut self, event: GameEvent) {
        match event {
            GameEvent::Damage { target, by: Some(by), .. } if by != target => {
                let (now, life) = (self.sim.time, &mut self.lives[target as usize]);
                if now - life.fight.1 > NEW_FIGHT || life.fight.1 == 0.0 {
                    life.fight.0 = now;
                }
                life.fight.1 = now;
            }
            GameEvent::Eliminated { actor, by, item, pos } => self.eliminated(actor, by, item, pos),
            GameEvent::PiecePlaced { .. } => self.t.pieces += 1,
            GameEvent::HarvestHit { amount, .. } => self.t.materials += amount as u32,
            GameEvent::ObjectDestroyed { object, .. } => {
                self.t.things_broken += 1;
                self.t.walls_broken += self.walls[object as usize] as u32;
            }
            GameEvent::ConsumeEnd { .. } => self.t.heals += 1,
            _ => {}
        }
    }

    fn eliminated(&mut self, victim: ActorId, by: Option<ActorId>, item: Option<ItemKind>, pos: Vec3) {
        self.t.out += 1;
        let circle = self.circle();
        self.t.by_circle[circle].0 += 1;
        if item.is_none() {
            let squall = self.sim.actors[victim as usize].in_storm;
            self.t.squall += squall as u32;
            self.t.falls += !squall as u32;
            self.t.by_circle[circle].1 += squall as u32;
            return;
        }
        let Some(by) = by.filter(|by| *by != victim) else { return };
        let from = self.sim.actors[by as usize].mv.pos;
        let d = from.distance(pos);
        self.t.shot += 1;
        self.t.bands[BANDS.iter().position(|b| d < *b).unwrap_or(4)] += 1;
        self.t.fights.push(self.sim.time - self.lives[victim as usize].fight.0);
        self.t.bare += !cover_near(&self.sim, &self.ai, from + Vec3::Y * EYE, pos) as u32;
    }

    /// 0 before the first circle is shown, then its number.
    fn circle(&mut self) -> usize {
        let circle = if self.sim.storm.active { self.sim.storm.phase as usize + 1 } else { 0 };
        while self.t.by_circle.len() <= circle {
            self.t.by_circle.push((0, 0, 0.0));
        }
        circle
    }

    /// One line about somebody who has not moved for too long.
    fn explain(&self, a: &Actor, life: &Life) {
        let Some(bot) = self.ai.bot(a.id) else { return };
        let now = self.sim.time;
        let target = match bot.act {
            Act::Fight(id) | Act::Flee(id) | Act::Hunt(id) => bot.senses.get(id),
            _ => None,
        };
        let who = target.map_or(String::new(), |k| format!("{:.0} m off, visible {}, seen {:.1} s ago", k.pos.distance(a.mv.pos), k.visible, now - k.seen));
        let cover = bot.cover_spot().map_or(-1.0, |p| p.distance(a.mv.pos));
        println!("STILL seed {} at {now:.0} s {:.0} bot {} {:?} {:?} {who}; {}, story {:?}; cover {cover:.1} m, buffer {:.0} hp {:.0}+{:.0}, hit {:.1} s ago, holds {:?}, crouch {}; {}", self.t.seed, a.mv.pos, a.id, bot.act, a.action.kind, cause(life, self.act(a.id)), life.story.iter().rev().take(12).rev().map(|(t, act)| format!("{t:.1} {act}")).collect::<Vec<_>>(), a.buffer, a.health, a.shield, now - a.last_hit_time, a.held(), a.mv.crouch, bot.travel.debug(now));
    }

    /// What is around somebody who is stuck: the ground as the bots see it, and what stands in each direction.
    fn surroundings(&self, a: &Actor) {
        println!("AROUND {}", self.ai.nav().dump(&self.sim.phys, a.mv.pos, 7));
        for k in 0..8 {
            let dir = Vec2::from_angle(k as f32 * std::f32::consts::FRAC_PI_4);
            let Some(hit) = self.sim.phys.raycast(a.mv.pos + Vec3::Y, vec3(dir.x, 0.0, dir.y), 8.0, |_| false) else { continue };
            let what = match hit.owner {
                Owner::Object(o) => format!("object {o} {} hp {:.0}", self.meshes.asset(self.sim.world.objects[o as usize].mesh).name, self.sim.objects[o as usize].hp),
                other => format!("{other:?}"),
            };
            println!("  towards {dir:.1}: {:.1} m {what}", hit.pos.distance(a.mv.pos + Vec3::Y));
        }
    }

    fn watch(&mut self, i: usize) {
        let now = self.sim.time;
        let a = &self.sim.actors[i];
        let (pos, walking) = (a.mv.pos, a.alive && a.mv.mode == MoveMode::Ground && self.sim.phase == Phase::Playing);
        let (healing, hit, by) = (matches!(a.action.kind, ActionKind::Consume | ActionKind::Open), a.last_hit_time, a.last_hit_by);
        let mut life = self.lives[i].clone();
        if !walking || healing || pos.distance(life.spot) > ONE_SPOT {
            (life.spot, life.still, life.changes, life.pushing) = (pos, 0.0, 0, 0.0);
            life.story.clear();
        } else {
            let act = self.ai.bot(i as ActorId).map(|b| b.act);
            if act != life.act || life.story.is_empty() {
                life.changes += (act != life.act) as u32;
                life.story.push((life.still, self.act(i as ActorId)));
            }
            life.act = act;
            life.pushing += if self.inputs[i].mv.length() > 0.3 { DT } else { 0.0 };
            let before = life.still;
            life.still += DT;
            let longest = self.t.longest_still.entry(self.act(i as ActorId)).or_default();
            *longest = longest.max(life.still);
            if before <= TOO_STILL && life.still > TOO_STILL {
                *self.t.still.entry(self.act(i as ActorId)).or_default() += 1;
                *self.t.causes.entry(cause(&life, self.act(i as ActorId))).or_default() += 1;
            }
            // `trace`: the long ones, once
            if self.trace && TRACED.iter().any(|t| before <= *t && life.still > *t) {
                self.explain(a, &life);
                if life.still > TRACED[2] {
                    self.surroundings(a);
                }
            }
        }
        if walking && now - hit < UNDER_FIRE {
            self.t.under_fire += DT;
            let eye = by.map_or(pos, |b| self.sim.actors[b as usize].mv.pos) + Vec3::Y * EYE;
            let from = *life.run_from.get_or_insert(pos);
            if self.sim.tick % 6 == 0 && cover::hidden(&self.sim, eye, pos) {
                (life.run_from, life.counted) = (Some(pos), false);
            }
            if pos.distance(from) > NEAR_COVER && !life.counted {
                life.counted = true;
                if cover_near(&self.sim, &self.ai, eye, from) {
                    *self.t.long_runs.entry(self.act(i as ActorId)).or_default() += 1;
                }
            }
        } else {
            (life.run_from, life.counted) = (None, false);
        }
        self.lives[i] = life;
    }
}

fn play<'a>(world: &Arc<WorldData>, reg: &'a MeshRegistry, walls: &'a [bool], seed: u64, setup: &Setup) -> Tally {
    let size = setup.team;
    let plan = if size == TeamSize::Solo { TeamPlan::solo(50) } else { TeamPlan::new(size, size.people(), size.most_players()) };
    let config = SimConfig { seed, bots: plan.actors() as u32 - 1, ground_start: false };
    let mode = MatchMode { team: size, build: setup.build };
    let mut sim = Sim::with_mode(world.clone(), reg, &config, &plan, mode);
    sim.set_no_build_rules(setup.rules);
    let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
    ai.set_crops(CropMap::new(world, reg));
    if size != TeamSize::Solo {
        ai.set_teams(&plan);
    }
    ai.drive_skill(&sim, 0, true, 0.5);
    let n = sim.actors.len();
    let inputs = vec![InputFrame::default(); n];
    let mut m = Match { sim, ai, inputs, lives: vec![Life::default(); n], t: Tally { seed, ..Default::default() }, walls, trace: setup.trace, meshes: reg };
    while m.sim.phase != Phase::Over && m.sim.time < LONGEST {
        let start = cpu_ms();
        m.ai.think(&m.sim, &mut m.inputs);
        m.t.think.push((cpu_ms() - start) as f32);
        m.sim.step(&m.inputs);
        for event in std::mem::take(&mut m.sim.events) {
            m.take(event);
        }
        (0..n).for_each(|i| m.watch(i));
        let circle = m.circle();
        m.t.by_circle[circle].2 += DT;
        while (m.sim.storm.phase as usize) > m.t.alive_at.len() {
            m.t.alive_at.push(m.sim.alive());
        }
    }
    m.t.over = m.sim.phase == Phase::Over;
    m.t.length = m.sim.time;
    m.t.shots = m.sim.actors.iter().fold((0, 0), |(shots, hits), a| (shots + a.shots, hits + a.hits));
    m.t.acts = m.ai.stats.act;
    m.t
}

struct Setup {
    team: TeamSize,
    build: bool,
    rules: NoBuildRules,
    trace: bool,
}

fn setup(words: &[String]) -> Setup {
    let value = |key: &str| words.iter().find_map(|w| w.strip_prefix(key)?.parse::<f32>().ok());
    let normal = NoBuildRules::default();
    let rules = NoBuildRules { buffer: value("buffer=").unwrap_or(normal.buffer), walls: value("walls=").unwrap_or(normal.walls) };
    let team = TeamSize::for_people(value("team=").unwrap_or(1.0) as usize);
    Setup { team, build: words.iter().any(|w| w == "build"), rules, trace: words.iter().any(|w| w == "trace") }
}

fn quantile(sorted: &[f32], q: f32) -> f32 {
    sorted.get(((sorted.len().max(1) - 1) as f32 * q) as usize).copied().unwrap_or(0.0)
}

fn sorted(mut v: Vec<f32>) -> Vec<f32> {
    v.sort_by(f32::total_cmp);
    v
}

fn report(all: &[Tally]) {
    let n = all.len().max(1) as f32;
    let sum = |f: &dyn Fn(&Tally) -> f32| all.iter().map(f).sum::<f32>();
    let length = sorted(all.iter().map(|t| t.length / 60.0).collect());
    println!("== length {:.1} min mean, median {:.1}, {:.1} to {:.1}; not finished {}", sum(&|t| t.length) / n / 60.0, quantile(&length, 0.5), quantile(&length, 0.0), quantile(&length, 1.0), all.iter().filter(|t| !t.over).count());
    let fights = sorted(all.iter().flat_map(|t| t.fights.clone()).collect());
    println!("== fight, first hit to elimination: median {:.2} s, p25 {:.2}, p75 {:.2}, mean {:.2} ({} of them)", quantile(&fights, 0.5), quantile(&fights, 0.25), quantile(&fights, 0.75), fights.iter().sum::<f32>() / fights.len().max(1) as f32, fights.len());
    let (shots, hits) = (sum(&|t| t.shots.0 as f32), sum(&|t| t.shots.1 as f32));
    println!("== shots per match {:.0}, of these hit {:.1} %", shots / n, 100.0 * hits / shots.max(1.0));
    let shot = sum(&|t| t.shot as f32).max(1.0);
    let band = |i: usize| 100.0 * sum(&|t| t.bands[i] as f32) / shot;
    println!("== eliminations by distance: under 8 m {:.0} %, 20 m {:.0} %, 40 m {:.0} %, 70 m {:.0} %, more {:.0} %", band(0), band(1), band(2), band(3), band(4));
    println!("== no cover within {NEAR_COVER} m of the victim: {:.1} % of {shot}", 100.0 * sum(&|t| t.bare as f32) / shot);
    println!("== out per match: by somebody {:.1}, Squall {:.1}, falls {:.1}", shot / n, sum(&|t| t.squall as f32) / n, sum(&|t| t.falls as f32) / n);
    let circles = all.iter().map(|t| t.by_circle.len()).max().unwrap_or(0);
    for c in 0..circles {
        let row = |f: &dyn Fn(&(u32, u32, f32)) -> f32| all.iter().filter_map(|t| t.by_circle.get(c)).map(f).sum::<f32>() / n;
        let alive = all.iter().filter_map(|t| t.alive_at.get(c)).sum::<usize>() as f32;
        let reached = all.iter().filter(|t| t.alive_at.len() > c).count().max(1) as f32;
        println!("==   circle {c}: {:.0} s, out {:.1}, of these Squall {:.2}; alive when circle {} has closed {:.1} (reached in {} matches)", row(&|r| r.2), row(&|r| r.0 as f32), row(&|r| r.1 as f32), c + 1, alive / reached, all.iter().filter(|t| t.alive_at.len() > c).count());
    }
    println!("== pieces built {}, materials {}; per match things broken {:.0}, of these walls and stone {:.0}, heals {:.0}", sum(&|t| t.pieces as f32), sum(&|t| t.materials as f32), sum(&|t| t.things_broken as f32) / n, sum(&|t| t.walls_broken as f32) / n, sum(&|t| t.heals as f32) / n);
    let by_act = |f: &dyn Fn(&Tally) -> &BTreeMap<&'static str, u32>| {
        let mut sum: BTreeMap<&str, u32> = BTreeMap::new();
        all.iter().flat_map(f).for_each(|(act, k)| *sum.entry(act).or_default() += k);
        (sum.values().sum::<u32>() as f32 / n, sum)
    };
    let (runs, by) = by_act(&|t| &t.long_runs);
    println!("== runs of over {NEAR_COVER} m in the open under fire with cover nearer: {runs:.1} per match {by:?}; {:.0} s under fire per match", sum(&|t| t.under_fire) / n);
    let (still, by) = by_act(&|t| &t.still);
    println!("== over {TOO_STILL} s on one spot, healing and opening not counted: {still:.1} per match, by activity {by:?}");
    let mut longest: BTreeMap<&str, f32> = BTreeMap::new();
    for (act, s) in all.iter().flat_map(|t| &t.longest_still) {
        let most = longest.entry(act).or_default();
        *most = most.max(s.round());
    }
    let mut causes: BTreeMap<&str, u32> = BTreeMap::new();
    all.iter().flat_map(|t| &t.causes).for_each(|(what, k)| *causes.entry(what).or_default() += k);
    let mut causes: Vec<(u32, &str)> = causes.into_iter().map(|(what, k)| (k, what)).collect();
    causes.sort_by(|a, b| b.cmp(a));
    causes.iter().take(24).for_each(|(k, what)| println!("==   {:.1} {what}", *k as f32 / n));
    println!("==   the longest of them in seconds {longest:?}");
    let acts: f32 = all.iter().flat_map(|t| t.acts).sum();
    println!("== time: {}", Act::NAMES.iter().enumerate().map(|(i, name)| format!("{name} {:.1} %", 100.0 * all.iter().map(|t| t.acts[i]).sum::<f32>() / acts)).collect::<Vec<_>>().join(", "));
    let think = sorted(all.iter().flat_map(|t| t.think.iter().copied()).collect());
    println!("== think, all bots, per tick: mean {:.3} ms, p99 {:.2}, max {:.1} (processor time on the box)", think.iter().sum::<f32>() / think.len().max(1) as f32, quantile(&think, 0.99), quantile(&think, 1.0));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |i: usize, or: u64| args.get(i).and_then(|a| a.parse().ok()).unwrap_or(or);
    let (matches, first) = (number(0, 8), number(1, 1));
    let setup = setup(&args);
    let mut reg = MeshRegistry::new();
    pal_props::register(&mut reg);
    pal_build::register(&mut reg);
    pal_world::proxy::fill(&mut reg);
    let world = Arc::new(pal_world::generate(1, &reg));
    // which objects are walls is a question to the rules: they are the ones that get stronger
    let probe = Sim::with_mode(world.clone(), &reg, &SimConfig { seed: 1, bots: 1, ground_start: true }, &TeamPlan::solo(2), MatchMode { team: TeamSize::Solo, build: false });
    let walls: Vec<bool> = (0..world.objects.len() as u32).map(|i| probe.wall_strength(i) > 1.0 && world.objects[i as usize].harvest.is_some()).collect();
    println!("== {} matches, {}, from seed {first}, {}; {} of {} objects are walls or stone", matches, setup.team.name(), if setup.build { "with building".into() } else { format!("no build, buffer {}, walls x{}", setup.rules.buffer, setup.rules.walls) }, walls.iter().filter(|w| **w).count(), walls.len());
    let all: Vec<Tally> = (first..first + matches).into_par_iter().map(|seed| play(&world, &reg, &walls, seed, &setup)).collect();
    if args.iter().any(|a| a == "each") {
        for t in &all {
            println!("seed {:2}: {:4.1} min{}, shot {}, Squall {}, falls {}, bare {}, still {:?}", t.seed, t.length / 60.0, if t.over { "" } else { " NOT OVER" }, t.shot, t.squall, t.falls, t.bare, t.still);
        }
    }
    report(&all);
}
