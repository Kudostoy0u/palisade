//! Bots and the maize maze of the farm: they walk its lanes, and its stalks hide a person from them as from a player.
use pal_ai::*;
use pal_core::{glam::Vec3Swizzles, *};
use pal_sim::*;
use rayon::prelude::*;
use std::sync::{Arc, OnceLock};

/// Where the maze lies (x and z, metres).
const LOW: Vec2 = vec2(-436.0, 366.0);
const HIGH: Vec2 = vec2(-314.0, 486.0);
/// Height of its stalks where the island still grows ordinary maize there, metres.
const STALK_HEIGHT: f32 = 2.4;
/// Outside its western, southern and eastern mouth, and three of its clearings.
const MOUTH_WEST: Vec2 = vec2(-438.0, 417.0);
const MOUTH_SOUTH: Vec2 = vec2(-377.0, 464.0);
const MOUTH_EAST: Vec2 = vec2(-312.0, 447.0);
const CLEARING_WEST: Vec2 = vec2(-401.0, 405.0);
const CLEARING_MIDDLE: Vec2 = vec2(-350.0, 427.0);
const CLEARING_EAST: Vec2 = vec2(-331.0, 399.0);
/// The two ends of a straight lane.
const LANE: [Vec2; 2] = [vec2(-418.0, 405.0), vec2(-404.0, 405.0)];

struct Island {
    reg: MeshRegistry,
    world: Arc<WorldData>,
}

/// The generated island with a maze that stands taller than a person. Call it before anything runs in parallel.
fn island() -> &'static Island {
    static ISLAND: OnceLock<Island> = OnceLock::new();
    ISLAND.get_or_init(|| {
        let mut reg = MeshRegistry::new();
        pal_world::proxy::fill(&mut reg);
        let mut world = pal_world::generate(1, &reg);
        let named = |o: &WorldObject, name: &str| reg.asset(o.mesh).name.starts_with(name);
        if !world.objects.iter().any(|o| named(o, "nature/crop_maze")) {
            let inside = |o: &WorldObject| o.pos.xz().cmpgt(LOW).all() && o.pos.xz().cmplt(HIGH).all();
            for o in world.objects.iter_mut().filter(|o| inside(o) && named(o, "nature/crop_maize")) {
                o.scale = STALK_HEIGHT / reg.asset(o.mesh).max.y;
            }
        }
        Island { reg, world: Arc::new(world) }
    })
}

fn crops() -> CropMap {
    CropMap::new(&island().world, &island().reg)
}

fn tall(map: &CropMap, at: Vec2) -> bool {
    map.height(at) > AiDirector::TALL_CROP
}

fn match_with(seed: u64, bots: u32) -> Sim {
    let config = SimConfig { seed, bots: bots as _, ground_start: true };
    let mut sim = Sim::new(island().world.clone(), &island().reg, &config);
    sim.storm.active = false;
    sim
}

fn feet(sim: &Sim, at: Vec2) -> Vec3 {
    vec3(at.x, sim.phys.ground(at.x, at.y) + 0.02, at.y)
}

/// Yaw of somebody at `from` who faces `to`.
fn facing(from: Vec2, to: Vec2) -> f32 {
    math::dir_to_yaw_pitch(vec3(to.x - from.x, 0.0, to.y - from.y)).0
}

/// Places in the stalks with somebody in a lane 4 m away and three metres of stalks between: (hidden, looking).
fn behind_stalks(sim: &Sim, map: &CropMap) -> Vec<(Vec2, Vec2)> {
    let cells = ((HIGH - LOW) / 2.0).as_ivec2();
    let middle = |x: i32, z: i32| LOW + 1.0 + vec2(x as f32, z as f32) * 2.0;
    let mut found = vec![];
    for (x, z) in (0..cells.y).flat_map(|z| (0..cells.x).map(move |x| (x, z))) {
        let hidden = middle(x, z);
        for step in [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y] {
            let looking = hidden + step * 4.0;
            let screen = tall(map, hidden) && tall(map, hidden + step * 2.0) && !tall(map, looking);
            let eye = |p: Vec2| feet(sim, p) + Vec3::Y * 1.5;
            if screen && sim.phys.line_clear(eye(looking), eye(hidden), |_| false) {
                found.push((hidden, looking));
            }
        }
    }
    found
}

/// Does somebody at `from` see actor 0 standing still at `at` within `seconds`?
fn sees(sim: &mut Sim, map: Option<&CropMap>, from: Vec2, at: Vec2, seconds: f32) -> bool {
    let (mut senses, mut rng, mut rays) = (sense::Senses::new(), math::Rng::new(9), 0);
    let mut ever = false;
    for (id, place, other) in [(0, at, from), (1, from, at)] {
        let spot = feet(sim, place);
        sim.actors[id].mv = pal_move::MoveState::spawn(spot, facing(place, other), MoveMode::Ground);
        sim.actors[id].mv.grounded = true;
    }
    for _ in 0..(seconds * 10.0) as u32 {
        sim.time += 0.1;
        let me = sim.actors[1].clone();
        senses.look_in(sim, &me, &sense::Eyes { range: 160.0, notice: 1.0 }, map, &mut rng, &mut rays);
        ever |= senses.get(0).is_some_and(|k| k.visible);
    }
    ever
}

/// Somebody who stands behind three metres of the maze is hidden; at arm's length and along a lane he is not.
#[test]
fn the_maze_hides_whoever_stands_in_it() {
    let map = crops();
    let mut sim = match_with(2, 1);
    let places = behind_stalks(&sim, &map);
    assert!(places.len() >= 20, "only {} places with a lane beside them: has the maze moved?", places.len());
    let (mut seen, mut near, mut bare) = (0, 0, 0);
    let some: Vec<_> = places.iter().step_by(places.len() / 20).copied().collect();
    for (hidden, looking) in &some {
        let arm = *hidden + (*looking - *hidden).normalize_or_zero() * 1.8;
        bare += sees(&mut sim, None, *looking, *hidden, 4.0) as usize;
        seen += sees(&mut sim, Some(&map), *looking, *hidden, 6.0) as usize;
        near += sees(&mut sim, Some(&map), arm, *hidden, 4.0) as usize;
    }
    let n = some.len();
    println!("standing in the maze, {n} places: seen without crops {bare}, behind 3 m {seen}, at 1.8 m {near}");
    assert!(bare * 10 >= n * 9, "he must be seen without the crops, or this proves nothing");
    assert!(seen == 0, "seen through three metres of stalks at {seen} of {n} places");
    assert!(near * 10 >= n * 9, "not found at arm's length at {} of {n} places", n - near);
    assert!(LANE.iter().all(|p| !tall(&map, *p)), "the lane has moved");
    assert!(sees(&mut sim, Some(&map), LANE[0], LANE[1], 6.0), "not seen along an open lane");
}

/// Walks a bot from place to place on his own legs: (metres in the open, metres in stalks, seconds).
fn trip(map: Option<&CropMap>, from: Vec2, to: Vec2) -> (f32, f32, f32) {
    const PATIENCE: f32 = 120.0;
    let planted = crops();
    let mut sim = match_with(3, 1);
    let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, 3);
    if map.is_some() {
        ai.set_crops(crops());
    }
    let mut inputs = vec![InputFrame::default(); 2];
    ai.think(&sim, &mut inputs); // hears of the crops
    ai.drive(&sim, 1, false);
    let start = feet(&sim, from);
    sim.actors[1].mv = pal_move::MoveState::spawn(start, facing(from, to), MoveMode::Ground);
    let goal = feet(&sim, to);
    let (mut travel, mut paths, mut rng) = (travel::Travel::new(1), nav::PathService::new(), math::Rng::new(1));
    let (mut open, mut stalks, mut time) = (0.0, 0.0, 0.0);
    while time < PATIENCE {
        paths.run(ai.nav(), &sim.phys, 600);
        let me = sim.actors[1].clone();
        let walk = travel.go(&sim, ai.nav(), &mut paths, &mut rng, &me, goal, 1.5);
        if walk.arrived {
            break;
        }
        let ahead = me.mv.pos + vec3(walk.dir.x, 0.0, walk.dir.y);
        let yaw = if walk.dir == Vec2::ZERO { me.mv.yaw } else { facing(me.mv.pos.xz(), ahead.xz()) };
        let mv = vec2(0.0, walk.dir.length().min(1.0));
        inputs[1] = InputFrame { mv, yaw, jump: walk.jump, jump_pressed: walk.jump, ..Default::default() };
        sim.actors[1].health = 100.0;
        sim.step(&inputs);
        sim.events.clear();
        let now = sim.actors[1].mv.pos.xz();
        let went = now.distance(me.mv.pos.xz());
        if tall(&planted, now) { stalks += went } else { open += went }
        time += DT;
    }
    (open, stalks, time)
}

/// The lanes lead everywhere, so nobody who only wants to get somewhere wades through the stalks.
#[test]
fn bots_take_the_lanes() {
    /// Of all metres walked, the share that may lead through stalks.
    const MOST: f32 = 0.15;
    let map = crops();
    let ways = [
        ("west mouth to east mouth", MOUTH_WEST, MOUTH_EAST),
        ("south mouth to east mouth", MOUTH_SOUTH, MOUTH_EAST),
        ("west mouth to the middle", MOUTH_WEST, CLEARING_MIDDLE),
        ("south mouth to the western clearing", MOUTH_SOUTH, CLEARING_WEST),
        ("clearing to clearing", CLEARING_WEST, CLEARING_EAST),
        ("eastern clearing to the south mouth", CLEARING_EAST, MOUTH_SOUTH),
    ];
    for (name, from, to) in ways {
        assert!(!tall(&map, from) && !tall(&map, to), "{name}: one end stands in stalks, the maze has moved");
    }
    let walked: Vec<_> = ways.par_iter().map(|w| (trip(None, w.1, w.2), trip(Some(&map), w.1, w.2))).collect();
    let (mut open, mut stalks) = (0.0, 0.0);
    for ((name, ..), (before, now)) in ways.iter().zip(&walked) {
        println!("{name}: {:.0} m in the open, {:.0} m in stalks, {:.0} s; without the rule {before:.0?}", now.0, now.1, now.2);
        assert!(now.2 < 119.0, "{name}: never arrived");
        (open, stalks) = (open + now.0, stalks + now.1);
    }
    let share = stalks / (open + stalks);
    println!("share of the way through stalks: {:.1} %", share * 100.0);
    assert!(share <= MOST, "{:.0} % of the way leads through stalks", share * 100.0);
}

/// Nobody shoots at somebody behind the stalks whom he has never seen.
#[test]
fn no_shot_through_the_stalks_before_the_first_sight() {
    const RUNS: u64 = 24;
    let map = crops();
    let places = behind_stalks(&match_with(2, 1), &map);
    assert!(places.len() >= 20, "has the maze moved? {} places", places.len());
    let run = |k: u64| -> (bool, bool) {
        let (hidden, looking) = places[k as usize * places.len() / RUNS as usize];
        let mut sim = match_with(40 + k, 1);
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, 40 + k);
        ai.set_crops(crops());
        ai.drive(&sim, 0, false);
        for (id, place, other) in [(0, hidden, looking), (1, looking, hidden)] {
            let spot = feet(&sim, place);
            sim.actors[id].mv = pal_move::MoveState::spawn(spot, facing(place, other), MoveMode::Ground);
        }
        let rifle = Stack { item: ItemKind::AssaultRifle, rarity: Rarity::Rare, count: 1, mag: 30 };
        sim.actors[1].slots[0] = Some(rifle);
        sim.actors[1].ammo = [200; 5];
        sim.actors[1].selected = 1;
        let mut inputs = vec![InputFrame::default(); 2];
        for _ in 0..60 * 20 {
            sim.storm.active = false;
            sim.actors[0].health = 100.0;
            ai.think(&sim, &mut inputs);
            inputs[0] = InputFrame::default();
            if ai.bot(1).and_then(|b| b.senses.get(0).copied()).is_some_and(|k| k.visible) {
                return (true, false);
            }
            if inputs[1].fire && sim.actors[1].selected > 0 {
                return (false, true);
            }
            sim.step(&inputs);
            sim.events.clear();
        }
        (false, false)
    };
    let ran: Vec<_> = (0..RUNS).into_par_iter().map(run).collect();
    let (found, blind) = (ran.iter().filter(|r| r.0).count(), ran.iter().filter(|r| r.1).count());
    println!("behind the stalks, {RUNS} runs of 20 s: found first {found}, shot at unseen {blind}");
    assert!(blind == 0, "{blind} of {RUNS} bots shot at somebody they had never seen");
}

/// Bots put into the lanes and into the thick of it all walk away from where they stood.
#[test]
fn nobody_gets_stuck_in_the_maze() {
    const BOTS: usize = 20;
    /// Somebody who wants to walk and stays within `SMALL` metres for `LONG` seconds is stuck.
    const SMALL: f32 = 1.5;
    const LONG: f32 = 15.0;
    let map = crops();
    let run = |seed: u64| -> Vec<Vec3> {
        let mut sim = match_with(seed, BOTS as u32);
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
        ai.set_crops(crops());
        ai.drive(&sim, 0, false);
        let mut rng = math::Rng::new(seed);
        for id in 1..=BOTS {
            let mut place = LANE[0];
            for _ in 0..200 {
                place = LOW + (HIGH - LOW) * vec2(rng.f(), rng.f());
                if tall(&map, place) == (id % 2 == 0) && ai.nav().walkable(&sim.phys, feet(&sim, place)) {
                    break;
                }
            }
            let spot = feet(&sim, place);
            sim.actors[id].mv = pal_move::MoveState::spawn(spot, rng.f() * std::f32::consts::TAU, MoveMode::Ground);
        }
        let mut inputs = vec![InputFrame::default(); BOTS + 1];
        let mut mark: Vec<(Vec3, f32)> = sim.actors.iter().map(|a| (a.mv.pos, 0.0)).collect();
        let mut stuck = vec![];
        for _ in 0..60 * 90 {
            sim.storm.active = false;
            for a in &mut sim.actors {
                a.health = 100.0;
            }
            ai.think(&sim, &mut inputs);
            inputs[0] = InputFrame::default();
            sim.step(&inputs);
            sim.events.clear();
            for id in 1..=BOTS {
                let at = sim.actors[id].mv.pos;
                let (since, tried) = &mut mark[id];
                if at.distance(*since) > SMALL || !tall(&map, at.xz()) {
                    (*since, *tried) = (at, 0.0);
                } else if ai.is_calm(id as ActorId) && inputs[id].mv.length() > 0.5 {
                    *tried += DT;
                    if *tried > LONG {
                        stuck.push(at);
                        *tried = f32::MIN;
                    }
                }
            }
        }
        stuck
    };
    let stuck: Vec<Vec3> = (1..=4u64).into_par_iter().flat_map_iter(run).collect();
    println!("stuck in the stalks, 4 matches of {BOTS} bots, 90 s: {stuck:.1?}");
    assert!(stuck.is_empty(), "{} bots stuck: {stuck:.1?}", stuck.len());
}
