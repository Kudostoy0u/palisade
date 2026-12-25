//! Knocked down among bots: mates help, break off under fire, do not queue up to be shot, and nobody helps forever.
use pal_ai::{rescue::LONGEST_ATTEMPT, *};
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
    /// they keep their health and shield: whoever the scene must not lose
    undying: Vec<usize>,
}

impl Game {
    /// Everybody stands on the ground; actor 0 is a person who does nothing.
    fn new(seed: u64, plan: &TeamPlan) -> Game {
        let (reg, world) = island();
        let config = SimConfig { seed, bots: plan.actors() as u32 - 1, ground_start: true };
        let mode = MatchMode { team: plan.size, build: true };
        let mut sim = Sim::with_mode(world.clone(), reg, &config, plan, mode);
        sim.downs = true;
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
        ai.set_teams(plan);
        let inputs = vec![InputFrame::default(); sim.actors.len()];
        Game { sim, ai, inputs, undying: vec![] }
    }

    fn step(&mut self) {
        self.sim.storm.active = false;
        for &id in &self.undying {
            let a = &mut self.sim.actors[id];
            (a.health, a.shield) = (100.0, 100.0);
        }
        self.ai.think(&self.sim, &mut self.inputs);
        self.sim.step(&self.inputs);
        self.sim.events.clear();
    }

    fn run(&mut self, secs: f32) {
        for _ in 0..(secs * 60.0) as u32 {
            self.step();
        }
    }

    /// Put an actor `right` and `ahead` metres from actor `from`, on ground one can walk on.
    fn place(&mut self, id: usize, from: usize, right: f32, ahead: f32) {
        let at = self.sim.actors[from].mv.pos + vec3(right, 0.0, -ahead);
        let at = vec3(at.x, self.sim.phys.ground(at.x, at.z), at.z);
        let spot = self.ai.nav().nearest(&self.sim.phys, at, 12.0).unwrap_or(at);
        self.sim.actors[id].mv.pos = spot;
        self.sim.actors[id].mv.vel = Vec3::ZERO;
    }

    fn arm(&mut self, id: usize) {
        let actor = &mut self.sim.actors[id];
        actor.slots = [None; 5];
        actor.slots[0] = Some(Stack::new(ItemKind::AssaultRifle, Rarity::Rare, 1));
        actor.ammo = [90; 5];
    }

    fn hit(&mut self, id: usize, by: Option<usize>, amount: f32) {
        self.sim.harm(id as ActorId, by.map(|b| b as ActorId), amount, Vec3::ZERO, None, true);
    }

    fn knock_down(&mut self, id: usize) {
        self.hit(id, None, 1000.0);
        assert!(self.sim.actors[id].down.is_some(), "{id} is not down");
    }

    /// Everybody's opponents and the plans of the first team, for a failure's message.
    fn what_they_know(&self) -> String {
        let bots = (0..self.sim.actors.len()).filter_map(|i| self.ai.bot(i as ActorId));
        let known = |b: &bot::Bot| b.senses.contacts.iter().map(|k| (k.id, k.visible, k.pos.round())).collect::<Vec<_>>();
        let each: Vec<String> = bots.map(|b| format!("{} {:?} at {:.0} knows {:?}", b.id, b.act, self.sim.actors[b.id as usize].mv.pos, known(b))).collect();
        format!("{each:?} {:?} at {:.0}", self.ai.squads().of(0).map(|s| &s.rescues), self.sim.actors[0].mv.pos)
    }

    fn helpers(&self) -> Vec<usize> {
        (0..self.sim.actors.len()).filter(|i| self.sim.actors[*i].helps.is_some()).collect()
    }

    /// Runs until somebody helps, for `secs` at most.
    fn wait_for_helper(&mut self, secs: f32) -> usize {
        for _ in 0..(secs * 60.0) as u32 {
            self.step();
            if let Some(&h) = self.helpers().first() {
                return h;
            }
        }
        panic!("nobody helps within {secs} s");
    }
}

/// A squad with a person, and a stranger far away who does nothing and cannot be eliminated.
fn squad_alone(seed: u64) -> Game {
    let plan = TeamPlan { team_of: vec![0, 0, 0, 0, 1], size: TeamSize::Squad };
    let mut game = Game::new(seed, &plan);
    game.undying = vec![4];
    game.ai.drive(&game.sim, 4, false);
    println!("seed {seed}: by chance he starts {:.0} m away", game.sim.actors[4].mv.pos.distance(game.sim.actors[0].mv.pos));
    game.place(4, 0, 0.0, 300.0);
    for id in 1..4 {
        game.place(id, 0, id as f32 * 3.0 - 6.0, -8.0);
        game.arm(id);
    }
    game
}

#[test]
fn the_person_is_helped_up() {
    for seed in [2, 3, 7] {
        let mut game = squad_alone(seed);
        game.run(0.5);
        game.knock_down(0);
        let (mut up, mut announced) = (None, false);
        for tick in 0..60 * 30 {
            game.step();
            assert!(game.helpers().len() <= 1, "two at once");
            // whoever kneels beside him was announced as coming
            let coming = game.ai.coming_to(0);
            announced |= coming.is_some();
            assert!(game.helpers().first().is_none_or(|h| coming == Some(*h as ActorId)), "{coming:?}");
            if game.sim.actors[0].stands() {
                up = Some(tick as f32 / 60.0);
                break;
            }
        }
        let up = up.unwrap_or_else(|| panic!("seed {seed}: still down after 30 s; {}", game.what_they_know()));
        println!("seed {seed}: up after {up:.1} s");
        // the bots see it with their next thought
        game.run(0.2);
        assert!(announced && game.ai.coming_to(0).is_none());
        assert_eq!(game.sim.actors[0].health, REVIVE_HEALTH);
        assert!((1..4).all(|i| game.sim.actors[i].stands()));
    }
}

#[test]
fn whoever_is_shot_at_breaks_off_and_nobody_takes_his_place_at_once() {
    let mut game = squad_alone(2);
    game.run(0.5);
    game.knock_down(0);
    let helper = game.wait_for_helper(20.0);
    game.run(1.0);
    game.hit(helper, Some(4), 10.0);
    game.run(0.6);
    assert!(game.sim.actors[helper].helps.is_none(), "he goes on under fire");
    assert_eq!(game.ai.coming_to(0), None, "he is still announced");
    for _ in 0..90 {
        game.step();
        assert!(game.helpers().is_empty(), "somebody took his place at once");
    }
}

#[test]
fn he_finishes_what_is_nearly_done_even_under_fire() {
    let mut game = squad_alone(2);
    game.run(0.5);
    game.knock_down(0);
    let helper = game.wait_for_helper(20.0);
    while game.sim.actors[helper].helps.is_some_and(|h| h.t < REVIVE_SECS - 0.7) {
        game.step();
    }
    assert!(game.sim.actors[helper].helps.is_some(), "he broke off: {}", game.what_they_know());
    game.hit(helper, Some(4), 10.0);
    game.run(1.0);
    assert!(game.sim.actors[0].stands(), "he gave up half a second before the end");
}

/// Every helper goes down the moment he kneels: the others must not follow him one by one.
#[test]
fn a_team_does_not_queue_up_to_be_shot() {
    let mut game = squad_alone(2);
    game.place(4, 0, 0.0, 60.0);
    game.run(0.5);
    game.knock_down(0);
    let mut lost = vec![];
    for tick in 0..60 * 45 {
        game.step();
        if game.sim.phase == Phase::Over {
            break;
        }
        for h in game.helpers() {
            game.hit(h, Some(4), 1000.0);
            lost.push(tick as f32 / 60.0);
        }
    }
    println!("helpers lost at {lost:?}");
    assert!(lost.len() <= 2, "{} helpers went one after the other", lost.len());
    assert!(lost.windows(2).all(|w| w[1] - w[0] > 9.0), "the second came too soon: {lost:?}");
    assert!(game.sim.actors[..4].iter().any(|a| a.stands()), "the whole team is gone");
}

#[test]
fn a_bot_on_the_ground_crawls_towards_his_mates() {
    let mut game = squad_alone(2);
    // the others are far off and stay there
    game.ai.drive(&game.sim, 1, false);
    game.ai.drive(&game.sim, 2, false);
    for id in 1..3 {
        game.inputs[id] = InputFrame::default();
    }
    game.place(3, 0, 0.0, 25.0);
    game.run(0.5);
    game.knock_down(3);
    let away = |g: &Game| g.sim.actors[3].mv.pos.distance(g.sim.actors[0].mv.pos);
    let before = away(&game);
    game.run(8.0);
    let after = away(&game);
    println!("{before:.1} m, after 8 s {after:.1} m");
    assert!(game.sim.actors[3].down.is_some() && after < before - 4.0);
}

/// Four opponents beside somebody on the ground whose mate is far away: one of them deals with him, the others do not.
#[test]
fn opponents_do_not_all_run_at_him() {
    let plan = TeamPlan { team_of: vec![0, 0, 1, 1, 1, 1], size: TeamSize::Squad };
    for seed in [2, 5, 9] {
        let mut game = Game::new(seed, &plan);
        game.ai.drive(&game.sim, 1, false);
        game.place(1, 0, 0.0, -140.0);
        for id in 2..6 {
            game.place(id, 0, id as f32 * 4.0 - 14.0, 18.0);
            game.sim.actors[id].mv.yaw = std::f32::consts::PI;
            game.arm(id);
        }
        game.knock_down(0);
        // one may hand him over to the next: both at once for a moment, never longer
        let (mut most, mut two) = (0, 0);
        for _ in 0..60 * 12 {
            game.step();
            if !game.sim.actors[0].alive || game.sim.phase == Phase::Over {
                break;
            }
            let at_him = |i: &usize| game.ai.bot(*i as ActorId).is_some_and(|b| b.act == bot::Act::Fight(0));
            let busy = (2..6).filter(at_him).count();
            most = most.max(busy);
            two += (busy > 1) as u32;
        }
        println!("seed {seed}: at most {most} at him, two for {two} ticks, he is {}", if game.sim.actors[0].alive { "still down" } else { "out" });
        assert!(most <= 2 && two <= 30, "seed {seed}: {most} of 4 deal with somebody on the ground, for {two} ticks");
    }
}

/// Whole matches: they end, nobody helps longer than one help takes, no attempt goes on for ever.
#[test]
fn matches_with_helpers_end() {
    let (reg, world) = island();
    for seed in [1, 2] {
        let plan = TeamPlan::new(TeamSize::Squad, 4, 48);
        let config = SimConfig { seed, bots: plan.actors() as u32 - 1, ground_start: false };
        let mut sim = Sim::with_mode(world.clone(), reg, &config, &plan, MatchMode { team: plan.size, build: true });
        sim.downs = true;
        let mut ai = AiDirector::new(&sim, AiConfig { skill: 0.5 }, seed);
        ai.set_teams(&plan);
        ai.stand_in(0);
        ai.drive(&sim, 0, true);
        let mut inputs = vec![InputFrame::default(); sim.actors.len()];
        let (mut downs, mut helped) = (0, 0);
        while sim.phase != Phase::Over {
            assert!(sim.time < 1320.0, "seed {seed}: not over after {:.0} s", sim.time);
            ai.think(&sim, &mut inputs);
            sim.step(&inputs);
            for event in std::mem::take(&mut sim.events) {
                downs += matches!(event, GameEvent::Down { .. }) as u32;
                helped += matches!(event, GameEvent::Revived { .. }) as u32;
            }
            assert!(sim.actors.iter().filter_map(|a| a.helps).all(|h| h.t <= REVIVE_SECS + 0.1));
            for r in ai.squads().all().iter().flat_map(|s| &s.rescues) {
                let busy = r.helper.is_some() && sim.time - r.since > LONGEST_ATTEMPT + REVIVE_SECS;
                assert!(!busy, "seed {seed}: {r:?} at {:.0} s", sim.time);
            }
        }
        println!("seed {seed}: {:.0} s, {downs} down, {helped} helped up", sim.time);
        assert!(downs > 0);
    }
}
