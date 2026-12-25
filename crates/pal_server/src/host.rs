//! One match with everything that changes its state, in the same order as the game client (`pal_app::connect`).
use crate::island::Island;
use pal_ai::{AiConfig, AiDirector};
use pal_core::*;
use pal_living::Living;
use pal_sandbox::{bots::Assist, Sandbox, Sites};
use pal_sim::{Sim, SimConfig};
use pal_vehicle::Vehicles;
pub struct Host { pub sim: Sim, pub ai: AiDirector, pub sandbox: Sandbox, pub living: Living, pub cars: Vehicles, assist: Assist, pub inputs: Vec<InputFrame>, /// the public number behind `Sites`
    pub sites: u64 }
impl Host {
    /// Actors 0..humans are people, the rest are bots.
    pub fn new(i: &Island, seed: u64, actors: u32, humans: u32, skill: f32, ground_start: bool) -> Host { Host::with_sites(i, seed, 1, actors, humans, skill, ground_start) }
    /// For tests: a cargo line whose upper end can be reached standing on something, where to stand there and which way it runs down.
    pub fn line_on_foot(&self) -> Option<(Vec3, Vec3)> {
        self.sandbox.lines.lines.iter().find_map(|l| {
            let (high, low) = if l.a.y > l.b.y { (l.a, l.b) } else { (l.b, l.a) };
            let at = high + (low - high).normalize_or_zero() * 1.5;
            self.sim.phys.raycast(at, -Vec3::Y, 3.5, |_| false).map(|_| (at, low - high))
        })
    }
    /// `sites` is told to every player: never derive one from the other.
    pub fn with_sites(i: &Island, seed: u64, public: u64, actors: u32, humans: u32, skill: f32, ground_start: bool) -> Host {
        let mut host = Host::with_teams(i, seed, public, &TeamPlan::solo(actors.max(2) as usize), MatchMode::default(), skill, ground_start); for a in &mut host.sim.actors { a.bot = a.id >= humans } host
    }
    /// A match in teams, everybody a bot until somebody takes the place. The party that starts it is team 0.
    pub fn with_teams(i: &Island, seed: u64, public: u64, plan: &TeamPlan, mode: MatchMode, skill: f32, ground_start: bool) -> Host {
        let bots = (plan.actors() as u32).saturating_sub(1); let mut sim = Sim::with_mode(i.world.clone(), &i.reg, &SimConfig { seed, bots, ground_start }, plan, mode);
        sim.blow_steps = true; for a in &mut sim.actors { a.bot = true }
        let sites = Sites::plan_for(&sim.world, &i.reg, &sim.phys, public, Some(seed)); let sandbox = Sandbox::with_sites(&mut sim, sites, seed); let living = Living::new(&sim, &i.reg); let spots = pal_vehicle::spawn::plan(seed, &sim, &i.reg); let cars = Vehicles::new(&mut sim, &spots); let assist = Assist::new(&sim);
        let mut ai = AiDirector::new(&sim, AiConfig { skill }, seed ^ 0xA1); ai.set_doors(&sim, living.door_ids()); ai.set_crops(pal_core::crops::CropMap::new(&sim.world, &i.reg)); ai.set_teams(plan); let n = sim.actors.len();
        Host { sim, ai, sandbox, living, cars, assist, inputs: vec![InputFrame::default(); n], sites: public }
    }
    pub fn think(&mut self) {
        let Host { sim, ai, sandbox, living, assist, inputs, .. } = self;
        ai.hide(&sandbox.hidden(sim)); ai.think(sim, inputs); assist.run(sandbox, sim, inputs, &|id| ai.is_calm(id)); let bot = |id: u32| sim.actors.get(id as usize).is_some_and(|a| a.bot); living.assist(sim, inputs, bot); living.assist_search(sim, inputs, |id| bot(id) && ai.is_calm(id));
    }
    pub fn step(&mut self) {
        let Host { sim, ai, sandbox, living, cars, inputs, .. } = self;
        // the same order as in pal_app `connect::Extra`; bots use what they have claimed, people whatever is near
        for (m, a) in cars.manual.iter_mut().zip(&sim.actors) { *m = !a.bot }
        cars.before(sim, inputs); sandbox.before(sim, inputs); living.before(sim, inputs); sim.step(inputs); sandbox.vehicles(&cars.snapshots); sandbox.after(sim);
        for o in &sandbox.fuel.out { cars.outside(sim, o.vehicle, o.fuel, o.damage, o.push, o.by); }
        cars.after(sim); for (lo, hi) in &cars.changed { ai.mark_dirty(*lo, *hi) } for r in &cars.raids { ai.raid(sim, r.0, r.1, r.2) } cars.changed.clear(); living.loose.vehicles(&cars.snapshots); living.after(sim);
        for (lo, hi) in &sandbox.changed { ai.mark_dirty(*lo, *hi) } sandbox.changed.clear(); living.noises(|who, p, r| ai.noise(who, p, r));
    }
}
