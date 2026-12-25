//! Bots aim at the body as it is held right now: somebody who crouches or slides is a smaller target than one who
//! stands. `cargo test --release -p pal_ai --test aim_pose -- --nocapture` prints hit rates and the share of head hits.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use rayon::prelude::*;
use std::sync::Arc;

const PLAYER: usize = 0;
const BOT: usize = 1;
/// Bots per row, each with its own character, and how long each of them shoots (seconds).
const BOTS: u64 = 320;
/// Most rounds miss at this distance (metres), so that many times the bots shoot there: with 200 hits a row the share of
/// head hits moves by four points from luck alone.
const FAR: f32 = 60.0;
const MORE_BOTS: u64 = 3;
/// Hits a row needs before its share of head hits says anything.
const ENOUGH: u32 = 600;
const SECONDS: f32 = 12.0;
/// So many times the hit rate and the share of head hits of somebody upright are allowed. Wide on purpose: a row moves
/// by a tenth from luck. In December 2026 the slide stood at 1.7 times the head hits, because bots aimed at a fixed height.
const MORE_HITS: f32 = 1.25;
const MORE_HEADS: f32 = 1.4;
/// The player turns round when he is this far to one side (metres).
const HALF: f32 = 7.0;

/// How the player holds himself while the bot shoots at him.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pose {
    /// stands, or walks sideways, and aims back
    Stand,
    Walk,
    /// the same two, crouched
    Crouch,
    Sneak,
    /// sprints across, and slides on the way
    Run,
    Slide,
}

impl Pose {
    fn low(self) -> bool {
        matches!(self, Pose::Crouch | Pose::Sneak)
    }

    fn across(self) -> bool {
        matches!(self, Pose::Run | Pose::Slide)
    }

    /// Is he in this pose now? Rounds at other moments do not count.
    fn held(self, player: &Actor) -> bool {
        match self {
            Pose::Slide => player.mv.slide > 0.0,
            Pose::Run => player.mv.sprinting && player.mv.slide <= 0.0,
            _ => player.mv.crouch == self.low(),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Count {
    rounds: u32,
    hits: u32,
    heads: u32,
}

impl Count {
    fn rate(self) -> f32 {
        self.hits as f32 / self.rounds.max(1) as f32
    }

    fn head_share(self) -> f32 {
        self.heads as f32 / self.hits.max(1) as f32
    }
}

fn field() -> (MeshRegistry, Arc<WorldData>) {
    let terrain = Terrain { hf: phys::HeightField::flat(65, 32.0, 0.0), splat_a: vec![], splat_b: vec![], tint: vec![] };
    let world = WorldData { terrain, objects: vec![], loot: vec![], pois: vec![], water: vec![], map: Image::new(1, 1), lobby: Vec3::ZERO };
    (MeshRegistry::new(), Arc::new(world))
}

/// A match of two on the field. Its walking map takes most of the time, so one bot shoots through all rows in it.
fn stage(ground: &(MeshRegistry, Arc<WorldData>), seed: u64) -> (Sim, AiDirector) {
    let config = SimConfig { seed, bots: 1, ground_start: true };
    let mut sim = Sim::new(ground.1.clone(), &ground.0, &config);
    sim.storm.active = false;
    let ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
    (sim, ai)
}

/// The bot shoots at the player from `distance` metres. Nobody dies, and the distance stays.
fn shoot((sim, ai): &mut (Sim, AiDirector), pose: Pose, distance: f32, seed: u64) -> Count {
    let places = [Vec3::ZERO, vec3(0.0, 0.0, -distance)];
    for (actor, at) in sim.actors.iter_mut().zip(places) {
        actor.mv = pal_move::MoveState::spawn(at, 0.0, MoveMode::Ground);
        actor.mv.grounded = true;
        actor.slots = [None; 5];
        actor.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Uncommon, 1));
        actor.selected = 1;
        (actor.action, actor.recoil, actor.last_hit_by, actor.last_hit_time) = (Default::default(), Vec2::ZERO, None, -99.0);
    }
    // off and on again: it has forgotten the row before
    ai.drive(sim, BOT as u32, false);
    ai.drive(sim, BOT as u32, true);
    let mut inputs = vec![InputFrame::default(); 2];
    let mut rng = math::Rng::new(seed ^ 0xa1);
    let (mut side, mut turn_at) = (1.0f32, sim.time);
    let mut count = Count::default();
    for _ in 0..(SECONDS / DT) as u32 {
        let now = sim.time;
        for actor in &mut sim.actors {
            (actor.health, actor.shield, actor.res, actor.ammo) = (100.0, 100.0, [0; 3], [200; 5]);
        }
        if now - sim.actors[BOT].last_hit_time > 3.0 {
            (sim.actors[BOT].last_hit_by, sim.actors[BOT].last_hit_time) = (Some(PLAYER as u32), now);
        }
        if sim.actors[BOT].mv.pos.distance(places[BOT]) > distance * 0.1 + 1.5 {
            sim.actors[BOT].mv.pos = places[BOT];
        }
        let along = sim.actors[PLAYER].mv.pos.x;
        if now > turn_at || along * side > HALF {
            side = if along.abs() > HALF { -along.signum() } else { -side };
            turn_at = now + rng.range(1.2, 2.2);
        }
        ai.think(sim, &mut inputs);
        inputs[PLAYER] = play(&sim.actors[PLAYER], sim.actors[BOT].mv.pos, pose, side);
        let held = pose.held(&sim.actors[PLAYER]);
        sim.step(&inputs);
        for event in sim.events.drain(..) {
            match event {
                GameEvent::Shot { actor, .. } if held && actor as usize == BOT => count.rounds += 1,
                GameEvent::Damage { by: Some(by), head, .. } if held && by as usize == BOT => {
                    count.hits += 1;
                    count.heads += head as u32;
                }
                _ => {}
            }
        }
    }
    count
}

/// The keys of the player, who goes to `side` (+1 or -1 along x).
fn play(player: &Actor, bot: Vec3, pose: Pose, side: f32) -> InputFrame {
    let ahead = if pose.across() { Vec3::X * side } else { bot - player.mv.pos };
    let (yaw, _) = math::dir_to_yaw_pitch(ahead);
    let mv = match pose {
        Pose::Stand | Pose::Crouch => Vec2::ZERO,
        Pose::Walk | Pose::Sneak => vec2(math::yaw_right(yaw).x.signum() * side, 0.0),
        _ => vec2(0.0, 1.0),
    };
    let sliding = player.mv.slide > 0.0;
    let crouch_pressed = match pose {
        Pose::Slide => !sliding && (player.mv.crouch || player.mv.sprinting && player.mv.vel.length() > 7.0),
        _ => player.mv.crouch != pose.low(),
    };
    let sprint = matches!(pose, Pose::Run | Pose::Slide);
    InputFrame { yaw, mv, sprint, crouch_pressed, ads: !pose.across(), ..Default::default() }
}

#[test]
fn who_crouches_is_not_hit_more_often_than_who_stands() {
    let ground = field();
    let poses = [Pose::Stand, Pose::Walk, Pose::Crouch, Pose::Sneak, Pose::Run, Pose::Slide];
    let distances = [10.0, 30.0, FAR];
    let one = |seed: u64| {
        let mut stage = stage(&ground, seed);
        distances.map(|distance| {
            let shoots = distance >= FAR || seed <= BOTS;
            poses.map(|pose| if shoots { shoot(&mut stage, pose, distance, seed) } else { Count::default() })
        })
    };
    let all: Vec<[[Count; 6]; 3]> = (1..=BOTS * MORE_BOTS).into_par_iter().map(one).collect();
    let row = |i: usize, k: usize| {
        let sum = |f: fn(&Count) -> u32| all.iter().map(|bot| f(&bot[i][k])).sum();
        let count = Count { rounds: sum(|c| c.rounds), hits: sum(|c| c.hits), heads: sum(|c| c.heads) };
        println!("{:>11} {:3.0} m: {:5.1} % of {:5} rounds hit, {:4.1} % of the hits on the head", format!("{:?}", poses[k]), distances[i], 100.0 * count.rate(), count.rounds, 100.0 * count.head_share());
        count
    };
    let table = [0, 1, 2].map(|i| (distances[i], std::array::from_fn::<Count, 6, _>(|k| row(i, k))));
    for (distance, [stand, walk, crouch, sneak, run, slide]) in table {
        for (name, low, upright) in [("still", crouch, stand), ("walking", sneak, walk), ("sliding", slide, run)] {
            let at = format!("{name}, {distance} m");
            assert!(low.hits.min(upright.hits) >= ENOUGH, "{at}: only {} and {} hits", low.hits, upright.hits);
            assert!(low.rate() <= upright.rate() * MORE_HITS, "{at}: hit rate low {:.3}, upright {:.3}", low.rate(), upright.rate());
            assert!(low.head_share() <= upright.head_share() * MORE_HEADS, "{at}: share of head hits low {:.2}, upright {:.2}", low.head_share(), upright.head_share());
        }
    }
}
