//! Bots at the wheel (`pal_ai::wheel`) in whole matches: some of them drive, nobody stays in a car for ever, mates walk.
use pal_ai::wheel::WheelStats;
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use pal_vehicle::{bot::DriveMap, spawn, Vehicles};
use rayon::prelude::*;
use std::sync::{Arc, OnceLock};

/// So long is watched after everybody has landed (minutes of match time).
const MINUTES: f32 = 9.0;
/// A trip ends after 120 s; whoever still sits there after this long is caught in the car (seconds).
const TOO_LONG: f32 = 150.0;
/// So many may be out with a car at the same time.
const MOST: usize = 3;

type Island = (MeshRegistry, Arc<WorldData>);

/// Call it before anything runs in parallel.
fn island() -> &'static Island {
    static ISLAND: OnceLock<Island> = OnceLock::new();
    ISLAND.get_or_init(|| {
        let mut reg = MeshRegistry::new();
        pal_world::proxy::fill(&mut reg);
        let world = Arc::new(pal_world::generate(1, &reg));
        (reg, world)
    })
}

#[derive(Debug)]
struct Seen {
    stats: WheelStats,
    /// longest time one bot sat in a car without a break, seconds
    longest: f32,
    /// most cars with a bot at the same time
    together: usize,
    alive: usize,
    /// who won or how he stood at the end, to compare two runs
    digest: u64,
}

/// One match with cars, in the order in which pal_app and pal_server call the parts.
struct Match {
    sim: Sim,
    cars: Vehicles,
    ai: AiDirector,
    inputs: Vec<InputFrame>,
}

impl Match {
    fn new(seed: u64, roads: bool, team: TeamSize) -> Match {
        let (reg, world) = island();
        let mode = MatchMode { team, ..Default::default() };
        let plan = TeamPlan::new(team, team.people(), 50);
        let config = SimConfig { seed, bots: plan.actors() as u32 - 1, ground_start: false };
        let mut sim = Sim::with_mode(world.clone(), reg, &config, &plan, mode);
        let map = DriveMap::build(&sim);
        let spots = spawn::plan_on(seed, &sim, reg, &map);
        let mut cars = Vehicles::new(&mut sim, &spots);
        cars.manual.fill(false);
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
        ai.set_teams(&plan);
        if roads {
            ai.set_roads(map);
        }
        ai.drive(&sim, 0, true);
        let inputs = vec![InputFrame::default(); sim.actors.len()];
        Match { sim, cars, ai, inputs }
    }

    /// One tick. `person` = a player's body and his keys; true if nobody else wrote over them.
    fn step(&mut self, person: Option<(ActorId, InputFrame)>) -> bool {
        self.ai.think(&self.sim, &mut self.inputs);
        if let Some((id, keys)) = person {
            self.inputs[id as usize] = keys;
        }
        self.ai.drive_cars(&self.sim, &mut self.cars, &mut self.inputs);
        let own = person.is_none_or(|(id, keys)| {
            let now = &self.inputs[id as usize];
            (now.mv, now.use_pressed, now.yaw) == (keys.mv, keys.use_pressed, keys.yaw)
        });
        self.cars.before(&mut self.sim, &mut self.inputs);
        self.sim.step(&self.inputs);
        self.cars.after(&mut self.sim);
        for (lo, hi) in &self.cars.changed {
            self.ai.mark_dirty(*lo, *hi);
        }
        self.cars.changed.clear();
        self.sim.events.clear();
        own
    }

    fn alive(&self, id: ActorId) -> bool {
        self.sim.actors[id as usize].alive
    }

    /// Seconds until `id` is out of the vehicle, or dead; at most `most`.
    fn time_to_get_out(&mut self, id: ActorId, most: f32) -> f32 {
        let from = self.sim.time;
        while self.cars.aboard(id).is_some() && self.alive(id) && self.sim.time - from < most {
            self.step(None);
        }
        self.sim.time - from
    }
}

fn watch(seed: u64, roads: bool, team: TeamSize) -> Seen {
    let mut m = Match::new(seed, roads, team);
    let mut sitting = vec![0.0f32; m.sim.actors.len()];
    let (mut longest, mut together) = (0.0f32, 0);
    while m.sim.phase != Phase::Over && m.sim.time < MINUTES * 60.0 {
        m.step(None);
        let mut now = 0;
        for (i, time) in sitting.iter_mut().enumerate() {
            let id = i as ActorId;
            let aboard = m.alive(id) && m.cars.aboard(id).is_some();
            let busy = aboard || m.ai.has_car(id);
            assert!(!busy || !m.ai.is_calm(id), "bot {id} has a car and counts as free for others");
            *time = if aboard { *time + DT } else { 0.0 };
            longest = longest.max(*time);
            now += aboard as usize;
        }
        together = together.max(now);
    }
    let digest = m.sim.actors.iter().fold(m.sim.tick, |sum, a| {
        let place = a.mv.pos.to_array().map(|v| v.to_bits() as u64);
        place.iter().fold(sum, |sum, v| (sum ^ v).wrapping_mul(0x100_0000_01b3))
    });
    Seen { stats: m.ai.wheel_stats(), longest, together, alive: m.sim.alive(), digest }
}

#[test]
fn some_bots_drive_and_all_get_out_again() {
    island();
    let seen: Vec<Seen> = (1..=4u64).into_par_iter().map(|seed| watch(seed, true, TeamSize::Solo)).collect();
    for s in &seen {
        println!("bots at the wheel: {s:?}");
        assert!(s.longest < TOO_LONG, "a bot sat in a car for {:.0} s", s.longest);
        assert!(s.together <= MOST, "{} bots in cars at the same time", s.together);
        let ended = s.stats.arrived + s.stats.danger + s.stats.gave_up;
        assert!(ended <= s.stats.drove && s.stats.drove <= s.stats.set_out, "{:?}", s.stats);
    }
    let sum = |f: fn(&WheelStats) -> u32| seen.iter().map(|s| f(&s.stats)).sum::<u32>();
    let stuck = sum(|s| s.stuck);
    let (drove, arrived, gave_up) = (sum(|s| s.drove), sum(|s| s.arrived), sum(|s| s.gave_up));
    println!("four matches: {drove} drove, {arrived} arrived, {gave_up} gave up, {stuck} of those stuck");
    assert!(drove >= 4, "hardly anybody drives: {drove} trips in four matches");
    assert!(gave_up * 3 <= drove, "{gave_up} of {drove} trips ended nowhere");
}

#[test]
fn without_roads_nobody_drives() {
    let seen = watch(1, false, TeamSize::Solo);
    assert_eq!((seen.stats, seen.together), (WheelStats::default(), 0));
}

#[test]
fn mates_stay_on_foot() {
    let seen = watch(1, true, TeamSize::Squad);
    assert_eq!((seen.stats, seen.together), (WheelStats::default(), 0));
}

#[test]
fn the_same_seed_drives_the_same_way() {
    island();
    let runs: Vec<Seen> = [2u64, 2].into_par_iter().map(|seed| watch(seed, true, TeamSize::Solo)).collect();
    assert_eq!((runs[0].digest, runs[0].stats), (runs[1].digest, runs[1].stats));
}

/// A bot drives, a player takes the place: only his keys count. He leaves the match: the bot gets out.
#[test]
fn a_player_takes_the_place_of_a_driver_and_leaves() {
    let mut tried = 0;
    for seed in 1..=4 {
        let mut m = Match::new(seed, true, TeamSize::Solo);
        let mut driver = None;
        while driver.is_none() && m.sim.time < MINUTES * 60.0 {
            m.step(None);
            driver = (0..m.sim.actors.len() as ActorId).find(|id| m.alive(*id) && m.cars.aboard(*id).is_some());
        }
        let Some(driver) = driver else { continue };
        m.ai.drive(&m.sim, driver, false);
        let keys = InputFrame { yaw: 0.5, ..Default::default() };
        for _ in 0..120 {
            assert!(m.step(Some((driver, keys))), "somebody else wrote over the keys of the player");
        }
        assert!(!m.ai.has_car(driver));
        if !m.alive(driver) || m.cars.aboard(driver).is_none() {
            continue;
        }
        tried += 1;
        m.ai.drive(&m.sim, driver, true);
        let time = m.time_to_get_out(driver, 30.0);
        println!("seed {seed}: out {time:.1} s after the player left");
        assert!(time < 20.0, "he still sits there after {time:.0} s");
    }
    assert!(tried > 0, "no driver lived long enough to try it");
}

/// On the server bots have no roads, but a player can leave at the wheel or on another seat all the same.
#[test]
fn without_roads_whoever_is_left_in_a_car_gets_out() {
    for seat in [0u8, 1] {
        let mut m = Match::new(3, false, TeamSize::Solo);
        while m.sim.time < 90.0 {
            m.step(None);
        }
        let stands = |id: &ActorId| m.alive(*id) && m.sim.actors[*id as usize].mv.grounded;
        let who = (0..m.sim.actors.len() as ActorId).find(stands).expect("nobody stands anywhere");
        let trucks = m.cars.cars.iter().filter(|c| c.kind == VehicleKind::Truck);
        let trucks: Vec<VehicleId> = trucks.map(|c| c.id).collect();
        let sits = trucks.iter().any(|c| m.cars.board(&mut m.sim, *c, who, Some(seat)));
        assert!(sits, "no truck to sit in");
        let time = m.time_to_get_out(who, 30.0);
        println!("seat {seat}: out after {time:.1} s");
        assert!(time < 10.0, "seat {seat}: he still sits there after {time:.0} s");
    }
}
