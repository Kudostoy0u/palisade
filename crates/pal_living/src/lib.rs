//! The living world: things that stand on the island and answer. Doors, and small things to search.
//!
//! Setup: `models::register(&mut reg)` after `pal_props::register`; [`furnish`] once after `pal_world::generate` (cache its result with the world).
//! Per match: `Living::new(&sim, &reg)`, and right after `AiDirector::new`: `ai.set_doors(&sim, living.door_ids())`, so that the bots' map has doorways
//! where closed doors are.
//! One tick: `ai.think(&sim, &mut inputs)`, `living.assist(&sim, &mut inputs, |id| driven by a bot?)`, `living.assist_search(&sim, &mut inputs, |id| bot and ai.is_calm(id))`, `living.before(&mut sim, &inputs)`,
//! `sim.step(&inputs)`, `living.after(&mut sim)`, `living.noises(|who, pos, r| ai.noise(who, pos, r))`. Prompts and the use key run through `sim.offers`
//! and `sim.used`. State changes only in these calls, with DT and seeded luck: same inputs, same match. Nothing allocates.
//!
//! Drawing: `drain_visible` says which static copies to hide or show, `draw` gives what to draw in their place, interpolated.
pub mod animals;
pub mod bots;
pub mod doors;
pub mod furnish;
mod aim; pub mod lamps;
pub mod swings;
pub mod leaf;
pub mod loose;
pub mod models;
pub mod movers;
pub mod remains;
pub mod search;
pub mod shards;
pub mod stock;
pub mod trees;
pub use doors::{Door, DoorState, Doors};
pub use furnish::{furnish, is_door, Report};
pub use search::{Store, Stores};
use pal_core::*;
use pal_sim::*;

/// Something to draw instead of the static copy of a world object. Scale and tint are the object's own.
#[derive(Clone, Copy, Debug)]
pub struct Drawn { pub object: u32, pub mesh: MeshId, pub pos: Vec3, pub rot: Quat }

/// The one switch for falling trees in the whole game. false: a tree vanishes at the last blow and leaves no stump, as before.
pub const TREES_FALL: bool = true;
/// Gulls, crows, sparrows. pal_app draws them (`connect/living.rs`): nobody shall hear or fear birds that cannot be seen.
pub const ANIMALS: bool = true;
pub struct Living { pub doors: Doors, pub stores: Stores, pub trees: trees::Trees, /// Trees fall and leave a stump. Whoever draws keeps the last matrix per object AND mesh: a felled tree is several pieces of one object
    pub fell: bool, /// Animals move, make noise and are noticed by bots.
    pub alive: bool, pub remains: remains::Remains, pub movers: movers::Movers, pub animals: animals::Animals, pub loose: loose::Loose, pub lamps: lamps::Lamps, pub swings: swings::Swings, /// what each mesh is full of, and what has already been reported broken
    full: Vec<Option<BreakKind>>, broke: Vec<bool>, /// waiting for the Courier, as of the last tick
    waiting: bool, mark: usize, /// per actor: what a bot wants to use this tick, and the door it means to close behind itself
    claim: Vec<Option<u32>>, behind: Vec<Option<bots::Behind>>, hunt: Vec<bots::Hunt>, /// what could be heard in the last tick
    heard: Vec<(ActorId, Vec3, f32)> }
impl Living {
    /// After `Sim::new`. The world must have been through [`furnish`].
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Living { Living { doors: Doors::new(sim, reg), stores: Stores::new(sim, reg), trees: trees::Trees::new(sim, reg), fell: TREES_FALL, alive: ANIMALS, remains: remains::Remains::new(sim, reg), movers: movers::Movers::new(sim, reg, movers::RUNNING), animals: animals::Animals::new(sim, reg), loose: loose::Loose::new(sim, reg), lamps: lamps::Lamps::new(sim, reg), swings: swings::Swings::new(sim, reg), full: shards::table(reg), broke: vec![false; sim.world.objects.len()], waiting: false, mark: 0, hunt: vec![bots::Hunt::default(); sim.actors.len()], claim: vec![None; sim.actors.len()], behind: vec![None; sim.actors.len()], heard: Vec::with_capacity(64) } }
    /// Doors by object id, ascending: passable for navigation, open or not.
    pub fn door_ids(&self) -> &[u32] { self.doors.ids() }
    /// What the use key could do for this actor right now.
    pub fn offers(&self, a: &Actor, mut f: impl FnMut(UseOffer)) { self.doors.offers(a, &mut f); self.stores.offers(a, &mut f); self.movers.offers(a, f) }
    pub fn before(&mut self, sim: &mut Sim, inputs: &[InputFrame]) {
        self.waiting = sim.phase == Phase::Lobby; self.mark = sim.events.len(); if sim.phase == Phase::Over { return }
        self.movers.step(sim); self.doors.meet(sim, inputs);
        for i in 0..sim.actors.len() { let a = &sim.actors[i]; let id = a.id;
            match self.claim.get_mut(i).and_then(|c| c.take()) {
                // a bot knows what it wants: nothing else may answer its press
                Some(object) => if let Some(o) = self.doors.by_object(object).and_then(|d| d.offer(a.center())).or_else(|| self.stores.by_object(object).and_then(|s| s.offer())) { sim.offers.push((id, UseOffer { bias: -10.0, ..o })) },
                None => if !a.bot { let offers = &mut sim.offers; self.doors.offers(a, |o| offers.push((id, o))); self.stores.offers(a, |o| offers.push((id, o))); self.movers.offers(a, |o| offers.push((id, o))) } } }
    }
    fn used(&mut self, sim: &mut Sim, u: UseDone) { if u.target.owner != UseOwner::Living { return } if self.doors.by_object(u.target.id).is_some() { self.doors.toggle(sim, u.actor, u.target.id) } else if self.movers.by_object(u.target.id).is_some() { self.movers.pull(sim, u.actor, u.target.id) } else { self.stores.search(sim, u.actor, u.target.id) } }
    /// The Courier leaves: what broke, fell, moved or opened while everybody waited is as it was. The sim has put the objects back in the same tick.
    fn restore(&mut self, w: &WorldData) {
        self.waiting = false; self.broke.fill(false); self.heard.clear(); self.remains.all.clear();
        self.doors.restore(); self.stores.restore(); self.trees.restore(); self.movers.restore(); self.animals.restore();
        self.loose.restore(w); self.lamps.restore(); self.swings.restore();
    }
    pub fn after(&mut self, sim: &mut Sim) { if self.waiting && sim.phase != Phase::Lobby { self.restore(&sim.world) } let from = if self.mark <= sim.events.len() { self.mark } else { 0 }; for k in 0..sim.used.len() { if let Some(&u) = sim.used.get(k) { self.used(sim, u) } }
        self.doors.step(sim); self.stores.step(sim);
        let mut k = 0; while k < sim.events.len() { if let GameEvent::ObjectDestroyed { object, pos, half, .. } = sim.events[k] { if let Some(b) = self.broke.get_mut(object as usize).filter(|b| !**b) { *b = true; self.remains.add(sim, object);
            if let Some(what) = sim.world.objects.get(object as usize).and_then(|o| *self.full.get(o.mesh.0 as usize)?) { sim.events.push(GameEvent::Living(LivingEvent::Broke { object, what, pos, half })) } } } k += 1 }
        self.heard.clear(); for e in sim.events.get(from..).unwrap_or(&[]) { if let GameEvent::Living(e) = e { if self.heard.len() < 64 { match *e {
            LivingEvent::DoorOpen { actor: Some(a), pos, burst, loud, .. } => self.heard.push((a, pos, if burst { 28.0 } else { 14.0 * (loud / 0.65).min(1.0) })),
            LivingEvent::DoorClose { actor: Some(a), pos, loud, .. } => self.heard.push((a, pos, 14.0 * (loud / 0.65).min(1.0))),
            LivingEvent::DoorKnock { actor, pos, .. } | LivingEvent::DoorRattle { actor, pos, .. } => self.heard.push((actor, pos, 10.0)),
            LivingEvent::SearchStart { actor, pos, .. } => self.heard.push((actor, pos, 8.0)), _ => {} } } } }
        if self.alive { self.animals.step(sim, from, &mut self.heard) }
        self.loose.step(sim, from, &mut self.heard); self.lamps.step(sim, from); self.swings.step(sim, from);
        if self.fell { self.trees.step(sim, &mut self.heard) }
        self.mark = sim.events.len(); }
    /// What bots could hear in the last tick: (who made it, where, how far it carries in metres).
    pub fn noises(&self, mut f: impl FnMut(ActorId, Vec3, f32)) { for &(a, p, r) in &self.heard { f(a, p, r) } }
    /// What an object of the world falls into, from where it is at that moment: a door from the angle it hung at. Else like [`shards::bits`]. Empty: use the plain effect.
    pub fn bits(&self, w: &WorldData, reg: &MeshRegistry, object: u32) -> Vec<shards::Bit> { let Some(o) = w.objects.get(object as usize) else { return vec![] }; match self.doors.by_object(object).filter(|d| d.object == object) { Some(d) => { let mut o = o.clone(); o.pos = d.hinge.pos; o.rot = d.hinge.rot(d.angle); shards::bits(reg, &o) } None => shards::bits(reg, o) } }
    /// (object, show its static copy?) since the last call.
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { self.doors.drain_visible(&mut f); self.stores.drain_visible(&mut f); self.loose.drain_visible(&mut f); self.lamps.drain_visible(&mut f); self.swings.drain_visible(&mut f); self.movers.drain_visible(f) }
    /// Everything of ours within `range` of the eye that is drawn apart from the static world. `alpha` 0..1 between the last two ticks.
    pub fn draw(&self, w: &WorldData, eye: Vec3, range: f32, alpha: f32, mut f: impl FnMut(Drawn)) { self.doors.draw(eye, range, alpha, |object, pos, rot| if let Some(o) = w.objects.get(object as usize) { f(Drawn { object, mesh: o.mesh, pos, rot }) }); self.stores.draw(w, eye, range, &mut f); self.trees.draw(w, eye, range, alpha, &mut f); self.remains.draw(eye, range, &mut f); self.loose.draw(w, eye, range, alpha, &mut f); self.lamps.draw(w, eye, range, |o| !self.broke.get(o as usize).copied().unwrap_or(false), &mut f); self.swings.draw(w, eye, range, alpha, |o| !self.broke.get(o as usize).copied().unwrap_or(false), &mut f); self.movers.draw(eye, range, alpha, f, |o| w.objects.get(o as usize).map(|o| o.mesh)) }
    /// How one object looks now, if not like its static copy (for effects that shake it).
    pub fn look(&self, w: &WorldData, object: u32, alpha: f32) -> Option<Drawn> { self.doors.pose(object, alpha).and_then(|(pos, rot)| Some(Drawn { object, mesh: w.objects.get(object as usize)?.mesh, pos, rot })).or_else(|| self.stores.look(w, object)).or_else(|| self.loose.look(w, object, alpha)).or_else(|| self.lamps.look(w, object)) }
    /// Hash of all gameplay state, for determinism tests.
    pub fn hash(&self) -> u64 { let mut h = 0xcbf2_9ce4_8422_2325u64; let mut u = |x: u64| { h = (h ^ x).wrapping_mul(0x0000_0100_0000_01B3); h ^= h >> 31 }; self.doors.hash(&mut u); self.stores.hash(&mut u); self.trees.hash(&mut u); self.remains.hash(&mut u); self.movers.hash(&mut u); self.animals.hash(&mut u); self.loose.hash(&mut u); self.lamps.hash(&mut u); self.swings.hash(&mut u); h }
}
