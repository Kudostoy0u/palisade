//! Playing in a team: mates leave each other alone, stay with the person, hand over what he needs, share what they see.
use pal_ai::*;
use pal_core::*;
use pal_sim::*;
use std::sync::{Arc, OnceLock};

type Island = (MeshRegistry, Arc<WorldData>);

fn island() -> &'static Island {
    static ISLAND: OnceLock<Island> = OnceLock::new();
    ISLAND.get_or_init(|| {
        let mut reg = MeshRegistry::new();
        pal_world::proxy::fill(&mut reg);
        let world = pal_world::generate(1, &reg);
        (reg, Arc::new(world))
    })
}

struct Game {
    sim: Sim,
    ai: AiDirector,
    inputs: Vec<InputFrame>,
    /// cannot be eliminated: with the only opponent gone the match is over and everybody stands still
    undying: Option<usize>,
}

impl Game {
    /// Everybody stands on the ground; actor 0 is a person.
    fn new(seed: u64, plan: &TeamPlan) -> Game {
        let (reg, world) = island();
        let config = SimConfig { seed, bots: plan.actors() as u32 - 1, ground_start: true };
        let mode = MatchMode { team: plan.size, build: true };
        let sim = Sim::with_mode(world.clone(), reg, &config, plan, mode);
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
        ai.set_teams(plan);
        let inputs = vec![InputFrame::default(); sim.actors.len()];
        Game { sim, ai, inputs, undying: None }
    }

    /// One tick; the person does what `person` says.
    fn step(&mut self, person: InputFrame) {
        self.sim.storm.active = false;
        if let Some(id) = self.undying {
            let stranger = &mut self.sim.actors[id];
            (stranger.health, stranger.shield) = (100.0, 100.0);
        }
        self.ai.think(&self.sim, &mut self.inputs);
        if self.ai.bot(0).is_none() {
            self.inputs[0] = person;
        }
        self.sim.step(&self.inputs);
        self.sim.events.clear();
        assert!(self.undying.is_none() || self.sim.phase != Phase::Over, "decided at {:.1} s", self.sim.time);
    }

    /// Put an actor next to the person, `right` and `ahead` metres away on walkable ground.
    fn beside(&mut self, id: usize, right: f32, ahead: f32) {
        let at = self.sim.actors[0].mv.pos + vec3(right, 0.0, -ahead);
        let at = vec3(at.x, self.sim.phys.ground(at.x, at.z), at.z);
        let spot = self.ai.nav().nearest(&self.sim.phys, at, 12.0).unwrap_or(at);
        self.sim.actors[id].mv.pos = spot;
        self.sim.actors[id].mv.vel = Vec3::ZERO;
    }

    fn arm(&mut self, id: usize) {
        let actor = &mut self.sim.actors[id];
        actor.slots = [None; 5];
        actor.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Rare, 1));
        actor.slots[1] = Some(Stack::new(ItemKind::Smg, Rarity::Common, 1));
        actor.ammo = [90; 5];
    }

    fn state(&self) -> Vec<[u32; 4]> {
        let bits = |a: &Actor| [a.mv.pos.x, a.mv.pos.z, a.health, a.mv.yaw].map(f32::to_bits);
        self.sim.actors.iter().map(bits).collect()
    }
}

/// A squad and one stranger who stands far away.
fn squad_alone(seed: u64) -> Game {
    let plan = TeamPlan { team_of: vec![0, 0, 0, 0, 1], size: TeamSize::Squad };
    let mut game = Game::new(seed, &plan);
    game.undying = Some(4);
    for id in 1..4 {
        game.beside(id, id as f32 * 3.0 - 6.0, -3.0);
        game.arm(id);
    }
    game.arm(0);
    game
}

#[test]
fn everybody_alone_plays_as_without_teams() {
    let run = |tell: bool| {
        let (reg, world) = island();
        let config = SimConfig { seed: 9, bots: 24, ground_start: false };
        let mut sim = Sim::new(world.clone(), reg, &config);
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, 9);
        if tell {
            ai.set_teams(&TeamPlan::solo(25));
        }
        let mut inputs = vec![InputFrame::default(); sim.actors.len()];
        while sim.time < 180.0 {
            ai.think(&sim, &mut inputs);
            sim.step(&inputs);
            sim.events.clear();
        }
        Game { sim, ai, inputs, undying: None }.state()
    };
    assert_eq!(run(false), run(true));
}

#[test]
fn a_match_in_teams_repeats_exactly() {
    let run = || {
        let plan = TeamPlan::new(TeamSize::Squad, 4, 24);
        let mut game = Game::new(4, &plan);
        game.ai.stand_in(0);
        while game.sim.time < 90.0 {
            game.step(InputFrame::default());
        }
        game.state()
    };
    assert_eq!(run(), run());
}

#[test]
fn mates_leave_each_other_alone() {
    let mut game = squad_alone(2);
    for _ in 0..60 * 20 {
        game.step(InputFrame::default());
        for id in 1..4 {
            let bot = game.ai.bot(id).expect("a bot");
            let friends = bot.senses.contacts.iter().filter(|k| k.id < 4).count();
            assert_eq!(friends, 0, "bot {id} takes a mate for an opponent");
        }
    }
}

#[test]
fn mates_come_along() {
    for seed in [2, 3, 7] {
        let mut game = squad_alone(seed);
        for _ in 0..60 {
            game.step(InputFrame::default());
        }
        // the person is suddenly 70 m away, where one can walk to
        let from = game.sim.actors[0].mv.pos;
        let spots = (0..24).map(|k| from + math::yaw_dir(k as f32 * 0.26) * 70.0);
        let ground = |p: Vec3| vec3(p.x, game.sim.phys.ground(p.x, p.z), p.z);
        let far = spots.map(ground).filter(|p| p.y > 1.0).find_map(|p| game.ai.nav().nearest(&game.sim.phys, p, 3.0));
        game.sim.actors[0].mv.pos = far.expect("a place to stand");
        for _ in 0..60 * 28 {
            game.step(InputFrame::default());
        }
        let person = game.sim.actors[0].mv.pos;
        let near = (1..4).filter(|i| game.sim.actors[*i].mv.pos.distance(person) < 25.0).count();
        assert!(near >= 2, "seed {seed}: only {near} of 3 mates came along");
    }
}

#[test]
fn an_unarmed_person_gets_a_gun() {
    let mut game = squad_alone(2);
    game.sim.actors[0].slots = [None; 5];
    let handed = (0..60 * 15).any(|_| {
        game.step(InputFrame::default());
        let person = game.sim.actors[0].mv.pos;
        game.sim.pickups.iter().any(|p| p.stack.item.is_gun() && p.pos.distance(person) < 5.0)
    });
    assert!(handed, "nobody gave him a gun");
}

#[test]
fn mates_hear_who_shoots_at_the_person() {
    let mut game = squad_alone(2);
    game.beside(4, 0.0, 45.0);
    // looking away: they have to be told
    for id in 1..4 {
        game.sim.actors[id].mv.yaw = std::f32::consts::PI;
    }
    let mut knows = 0;
    for _ in 0..60 * 4 {
        let now = game.sim.time;
        let person = &mut game.sim.actors[0];
        (person.last_hit_by, person.last_hit_time) = (Some(4), now);
        game.step(InputFrame::default());
        knows = (1..4).filter(|i| game.ai.bot(*i).is_some_and(|b| b.senses.get(4).is_some())).count();
    }
    assert_eq!(knows, 3, "only {knows} of 3 mates know who shoots");
}
