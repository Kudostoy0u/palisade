//! The living world: things that stand on the island and answer. Doors, furniture to search, trees that fall, animals, swings and balls that move, things that break.
//!
//! **Start with** [`Living`] ([`Living::before`] and [`Living::after`] around each tick), [`Doors`], [`Trees`](trees::Trees).
//!
//! **Not here:** food, fuel, fishing, cargo lines (pal_sandbox), vehicles (pal_vehicle), where a thing stands (pal_world).
//!
//! Setup: `models::register(&mut reg)` after `pal_props::register`; [`furnish`] once after `pal_world::generate` (cache its result with the world).
//! Per match: `Living::new(&sim, &reg)`, and right after `AiDirector::new`: `ai.set_doors(&sim, living.door_ids())`, so that the bots' map has doorways
//! where closed doors are.
//! One tick: `ai.think(&sim, &mut inputs)`, `living.assist(&sim, &mut inputs, |id| driven by a bot?)`, `living.assist_search(&sim, &mut inputs, |id| bot and ai.is_calm(id))`, `living.before(&mut sim, &inputs)`,
//! `sim.step(&inputs)`, `living.after(&mut sim)`, `living.noises(|who, pos, r| ai.noise(who, pos, r))`. Prompts and the use key run through `sim.offers`
//! and `sim.used`. State changes only in these calls, with DT and seeded luck: same inputs, same match. Nothing allocates.
//!
//! Drawing: `drain_visible` says which static copies to hide or show, `draw` gives what to draw in their place, interpolated.
/// `clutter/car_sedan.c` is `clutter/car_sedan` with another number plate (pal_world out.rs, `DRESSES`): same wreck, same splinters, same things beside it.
pub(crate) fn undressed(name: &str) -> &str { match name.rsplit_once('.') { Some((base, letter)) if letter.len() == 1 && name.starts_with("clutter/") => base, _ => name } }
pub mod animals;
pub mod bots;
pub mod crabs;
pub mod fish;
pub mod doors;
pub mod furnish;
pub mod harvest;
pub mod bells;
pub mod clocks;
pub mod hung;
mod aim; pub mod dig; pub mod lamps; pub mod loads;
pub mod swings;
pub mod leaf;
pub mod loose;
pub mod models;
pub mod movers;
pub mod panes;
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
pub struct Drawn { pub object: u32, pub mesh: MeshId, pub pos: Vec3, pub rot: Quat, /// pressed flat towards the height `[0]` in the world by the factor `[1]`: 1 = not at all
    pub flat: [f32; 2] }
impl Drawn {
    pub fn new(object: u32, mesh: MeshId, pos: Vec3, rot: Quat) -> Drawn { Drawn { object, mesh, pos, rot, flat: [0.0, 1.0] } }
    /// Where to draw it; `scale` is that of the object.
    pub fn matrix(&self, scale: f32) -> Mat4 { let x = Mat4::from_scale_rotation_translation(Vec3::splat(scale), self.rot, self.pos); let [y, k] = self.flat; if k == 1.0 { x } else { Mat4::from_translation(Vec3::Y * y) * Mat4::from_scale(vec3(1.0, k, 1.0)) * Mat4::from_translation(Vec3::NEG_Y * y) * x } }
}

/// The one switch for falling trees in the whole game. false: a tree vanishes at the last blow and leaves no stump, as before.
pub const TREES_FALL: bool = true;
/// Gulls, crows, sparrows. pal_app draws them (`connect/living.rs`): nobody shall hear or fear birds that cannot be seen.
pub const ANIMALS: bool = true;
pub struct Living { pub doors: Doors, pub stores: Stores, pub trees: trees::Trees, /// Trees fall and leave a stump. Whoever draws keeps the last matrix per object AND mesh: a felled tree is several pieces of one object
    pub fell: bool, /// Animals move, make noise and are noticed by bots.
    pub alive: bool, pub remains: remains::Remains, pub movers: movers::Movers, /// what the harvester has cut
    pub harvest: harvest::Harvest, pub animals: animals::Animals, pub loose: loose::Loose, pub lamps: lamps::Lamps, pub loads: loads::Loads, /// what lies buried beside a spade
    pub digs: dig::Digs, pub swings: swings::Swings, /// what goes with its wall
    pub hung: hung::Hung, pub bells: bells::Bells, pub clocks: clocks::Clocks, pub panes: panes::Panes, /// what each mesh is full of, and what has already been reported broken
    full: Vec<Option<BreakKind>>, broke: Vec<bool>, /// waiting for the Courier, as of the last tick
    waiting: bool, mark: usize, /// per actor: what a bot wants to use this tick, and the door it means to close behind itself
    claim: Vec<Option<u32>>, behind: Vec<Option<bots::Behind>>, hunt: Vec<bots::Hunt>, /// what could be heard in the last tick
    heard: Vec<(ActorId, Vec3, f32)>, /// client: objects that stand again and have to be shown
    back: Vec<u32> }
impl Living {
    /// After `Sim::new`. The world must have been through [`furnish`].
    /// The machines of the world start to drive: the harvester mows, people ride. Only where the whole match runs in one place. A server must not call this before
    /// the network carries where they are: its players would see them parked and run into them somewhere else.
    pub fn run(&mut self, sim: &Sim, reg: &MeshRegistry) { self.movers = movers::Movers::new(sim, reg, movers::RUNNING); self.harvest = harvest::Harvest::new(sim, reg, &self.movers) }
    pub fn new(sim: &Sim, reg: &MeshRegistry) -> Living { Living { harvest: Default::default(), movers: movers::Movers::new(sim, reg, &[]), doors: Doors::new(sim, reg), stores: Stores::new(sim, reg), trees: trees::Trees::new(sim, reg), fell: TREES_FALL, alive: ANIMALS, remains: remains::Remains::new(sim, reg), animals: animals::Animals::new(sim, reg), loose: loose::Loose::new(sim, reg), lamps: lamps::Lamps::new(sim, reg), loads: loads::Loads::new(sim, reg), digs: dig::Digs::new(sim, reg), swings: swings::Swings::new(sim, reg), hung: hung::Hung::new(&sim.world, reg), bells: bells::Bells::new(sim, reg), clocks: clocks::Clocks::new(sim, reg), panes: panes::Panes::new(sim, reg), full: shards::table(reg), broke: vec![false; sim.world.objects.len()], waiting: false, mark: 0, hunt: vec![bots::Hunt::default(); sim.actors.len()], claim: vec![None; sim.actors.len()], behind: vec![None; sim.actors.len()], heard: Vec::with_capacity(64), back: vec![] } }
    /// Doors by object id, ascending: passable for navigation, open or not.
    pub fn door_ids(&self) -> &[u32] { self.doors.ids() }
    /// Fridges, tills, bags and boxes that are still worth a look (`Stores::spots`), and how many that are.
    pub fn spots(&self, f: impl FnMut(UseOffer)) { self.stores.spots(f) }
    pub fn spots_left(&self) -> usize { self.stores.left() }
    /// What the use key could do for this actor right now.
    pub fn offers(&self, a: &Actor, mut f: impl FnMut(UseOffer)) { self.doors.offers(a, &mut f); self.stores.offers(a, &mut f); self.movers.offers(a, f) }
    pub fn before(&mut self, sim: &mut Sim, inputs: &[InputFrame]) {
        self.waiting = sim.phase == Phase::Lobby; self.mark = sim.events.len(); if sim.phase == Phase::Over { return }
        self.movers.step(sim); self.movers.take_along(sim); self.doors.meet(sim, inputs);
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
        self.loose.restore(w); self.lamps.restore(); self.loads.restore(); self.digs.restore(); self.swings.restore(); self.hung.restore(); self.bells.restore(); self.clocks.restore(); self.panes.restore();
    }
    /// Furniture that came apart in this tick says what was in it.
    fn contents(&mut self, sim: &mut Sim) {
        let mut k = 0; while k < sim.events.len() { if let GameEvent::ObjectDestroyed { object, pos, half, .. } = sim.events[k] { if let Some(b) = self.broke.get_mut(object as usize).filter(|b| !**b) { *b = true; self.remains.add(sim, object); self.hung.fell(object, &mut self.broke);
            if let Some(what) = sim.world.objects.get(object as usize).and_then(|o| *self.full.get(o.mesh.0 as usize)?) { sim.events.push(GameEvent::Living(LivingEvent::Broke { object, what, pos, half })) } } } k += 1 }
    }
    pub fn after(&mut self, sim: &mut Sim) { if self.waiting && sim.phase != Phase::Lobby { self.restore(&sim.world) } let from = if self.mark <= sim.events.len() { self.mark } else { 0 }; for k in 0..sim.used.len() { if let Some(&u) = sim.used.get(k) { self.used(sim, u) } }
        self.doors.step(sim); self.stores.step(sim); self.harvest.step(sim, &self.movers); self.panes.step(sim);
        self.contents(sim);
        self.heard.clear(); for e in sim.events.get(from..).unwrap_or(&[]) { if let GameEvent::Living(e) = e { if self.heard.len() < 64 { match *e {
            LivingEvent::DoorOpen { actor: Some(a), pos, burst, loud, .. } => self.heard.push((a, pos, if burst { 28.0 } else { 14.0 * (loud / 0.65).min(1.0) })),
            LivingEvent::DoorClose { actor: Some(a), pos, loud, .. } => self.heard.push((a, pos, 14.0 * (loud / 0.65).min(1.0))),
            LivingEvent::DoorKnock { actor, pos, .. } | LivingEvent::DoorRattle { actor, pos, .. } => self.heard.push((actor, pos, 10.0)),
            LivingEvent::SearchStart { actor, pos, .. } => self.heard.push((actor, pos, 8.0)), _ => {} } } } }
        if self.alive { self.animals.step(sim, from, &mut self.heard) }
        self.loose.step(sim, from, &mut self.heard); self.lamps.step(sim, from); self.loads.step(sim, from, true, &mut self.heard); self.digs.step(sim, from, &mut self.heard); self.swings.step(sim, from); self.bells.step(sim, from, &mut self.movers, &mut self.heard); self.clocks.step(sim);
        if self.fell { self.trees.step(sim, &mut self.heard) }
        self.mark = sim.events.len(); }
    /// What bots could hear in the last tick: (who made it, where, how far it carries in metres).
    pub fn noises(&self, mut f: impl FnMut(ActorId, Vec3, f32)) { for &(a, p, r) in &self.heard { f(a, p, r) } }
    /// What an object of the world falls into, from where it is at that moment: a door from the angle it hung at. Else like [`shards::bits`]. Empty: use the plain effect.
    pub fn bits(&self, w: &WorldData, reg: &MeshRegistry, object: u32) -> Vec<shards::Bit> { let Some(o) = w.objects.get(object as usize) else { return vec![] }; match self.doors.by_object(object).filter(|d| d.object == object) { Some(d) => { let mut o = o.clone(); o.pos = d.hinge.pos; o.rot = d.hinge.rot(d.angle); shards::bits(reg, &o) } None => shards::bits(reg, o) } }
    /// Client: before predicting a tick of this actor. Doors it runs into open at once; their object ids are added to `moved`.
    pub fn foresee(&mut self, sim: &mut Sim, id: ActorId, input: &InputFrame, moved: &mut Vec<u32>) { self.doors.foresee(sim, id, input, moved) }
    /// Client: a door, a store, a broken object as the server has them. Angles in radians from shut.
    pub fn set_door(&mut self, sim: &mut Sim, object: u32, goal: f32, angle: f32, burst: bool) { self.doors.set(sim, object, goal, angle, burst) }
    pub fn set_store(&mut self, object: u32, done: bool, gone: bool) { self.stores.set(object, done, gone) }
    pub fn object_gone(&mut self, object: u32) { self.doors.gone(object); if let Some(done) = self.stores.by_object(object).map(|s| s.done) { self.stores.set(object, done, true) } }
    /// Client: the Courier leaves. Trees that were falling, stumps and remains of the wait are gone; the objects follow one by one with `object_back`.
    pub fn depart(&mut self) { self.trees.restore(); self.remains.all.clear(); self.broke.fill(false) }
    /// Client: an object broken during the wait stands again; the sim has it already.
    pub fn object_back(&mut self, object: u32) { self.doors.back(object); self.stores.back(object); self.back.push(object) }
    /// Client: what using this object would do now, for the prompt. The server only says which object it is.
    pub fn offer(&self, object: u32, from: Vec3) -> Option<UseOffer> { self.doors.by_object(object).and_then(|d| d.offer(from)).or_else(|| self.stores.by_object(object).and_then(|s| s.offer())) }
    /// Client: one tick of what is already moving, once the events of this tick are in the sim. Trees fall here from the server's `ObjectDestroyed`.
    pub fn coast(&mut self, sim: &mut Sim) { self.movers.go_on(sim); self.harvest.step(sim, &self.movers); self.bells.swing(); self.clocks.step(sim); self.doors.coast(sim); self.contents(sim); self.heard.clear(); self.loads.step(sim, 0, false, &mut self.heard); if self.fell { self.trees.step(sim, &mut self.heard) } }
    /// (object, show its static copy?) since the last call.
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { for o in self.back.drain(..) { f(o, true) } self.doors.drain_visible(&mut f); self.stores.drain_visible(&mut f); self.loose.drain_visible(&mut f); self.lamps.drain_visible(&mut f); self.swings.drain_visible(&mut f); self.hung.drain_visible(&mut f); self.bells.drain_visible(&mut f); self.harvest.drain_visible(&mut f); self.movers.drain_visible(f) }
    /// Everything of ours within `range` of the eye that is drawn apart from the static world. `alpha` 0..1 between the last two ticks.
    pub fn draw(&self, w: &WorldData, eye: Vec3, range: f32, alpha: f32, mut f: impl FnMut(Drawn)) { self.doors.draw(eye, range, alpha, |object, pos, rot| if let Some(o) = w.objects.get(object as usize) { f(Drawn::new(object, o.mesh, pos, rot)) }); self.stores.draw(w, eye, range, &mut f); self.trees.draw(w, eye, range, alpha, &mut f); self.remains.draw(eye, range, &mut f); self.loose.draw(w, eye, range, alpha, &mut f); self.loads.draw(eye, range, alpha, &mut f); self.lamps.draw(w, eye, range, |o| !self.broke.get(o as usize).copied().unwrap_or(false), &mut f); self.swings.draw(w, eye, range, alpha, |o| !self.broke.get(o as usize).copied().unwrap_or(false), &mut f); self.harvest.draw(w, eye, range, &mut f); self.bells.draw(w, eye, range, alpha, &mut f); self.clocks.draw(w, eye, alpha, |o| !self.broke.get(o as usize).copied().unwrap_or(false), &mut f); self.movers.draw(eye, range, alpha, f, |o| w.objects.get(o as usize).map(|o| o.mesh)) }
    /// How one object looks now, if not like its static copy (for effects that shake it).
    pub fn look(&self, w: &WorldData, object: u32, alpha: f32) -> Option<Drawn> { self.doors.pose(object, alpha).and_then(|(pos, rot)| Some(Drawn::new(object, w.objects.get(object as usize)?.mesh, pos, rot))).or_else(|| self.stores.look(w, object)).or_else(|| self.loose.look(w, object, alpha)).or_else(|| self.lamps.look(w, object)) }
    /// Hash of all gameplay state, for determinism tests.
    pub fn hash(&self) -> u64 { let mut h = 0xcbf2_9ce4_8422_2325u64; let mut u = |x: u64| { h = (h ^ x).wrapping_mul(0x0000_0100_0000_01B3); h ^= h >> 31 }; self.doors.hash(&mut u); self.stores.hash(&mut u); self.trees.hash(&mut u); self.remains.hash(&mut u); self.movers.hash(&mut u); self.harvest.hash(&mut u); self.bells.hash(&mut u); self.panes.hash(&mut u); self.animals.hash(&mut u); self.loose.hash(&mut u); self.lamps.hash(&mut u); self.loads.hash(&mut u); self.digs.hash(&mut u); self.swings.hash(&mut u); h }
}
