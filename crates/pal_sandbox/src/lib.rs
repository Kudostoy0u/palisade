//! World systems: things in the landscape that players use. Food, fuel stops, charge pools, cargo lines and fishing.
//!
//! **Start with** [`Sandbox`] ([`Sandbox::before`] and [`Sandbox::after`] around each tick), [`Gear`] (gadgets in somebody's hands), [`Busy`] (what a
//! body is busy with).
//!
//! **Not here:** doors, trees and small loose things (pal_living), vehicles (pal_vehicle), drawing and sound beyond the meshes in `models.rs`.
//!
//! One tick: `sandbox.before(&mut sim, &mut inputs); sim.step(&inputs); sandbox.after(&mut sim);`
//! Starting something follows pal_core's `interact.rs`: `offers` says what an actor could use, `used` acts on the completed `UseDone`.
//! `before` offers, runs what a body is busy with and blanks the buttons a busy body may not use, so everything a human or bot does here still comes
//! from an InputFrame. `after` moves the world on. All state changes happen in these two calls, with DT and the sandbox's own Rng: same seed and same
//! inputs give the same match. Nothing in them allocates once the buffers have grown.
//!
//! Create the Sandbox after `Sim::new` and BEFORE `AiDirector::new`: it adds colliders the navigation grid must see.
pub mod bots;
pub mod cairn;
pub mod catch;
pub mod fish;
pub mod stake;
pub mod roof;
pub mod forage;
pub mod grapple;
pub mod kinds;
mod traps;
pub mod launch;
pub mod fire;
pub mod table;
pub mod barrel;
pub mod heap;
mod bounce;
pub mod company;
pub mod fuel;
pub mod hook;
pub mod line;
pub mod models;
mod online;
pub use online::{Go, Told};
pub mod pool;
pub mod sites;
use fish::*;
use stake::*;
use roof::*;
use forage::*;
use grapple::*;
use launch::Springs;
pub use launch::SpringSpot;
use fuel::*;
use line::*;
use pool::*;
pub use models::register;
use pal_core::{math::*, sandbox::*, *};
use pal_sim::*;
pub use fuel::{CarOut, TankKind};
pub use line::{LineSpot, RideView};
pub use sites::{FoodSpot, Sites, TankSpot};

pub(crate) fn xz(p: Vec3) -> Vec2 { vec2(p.x, p.z) }

/// What an actor's body is doing for the sandbox.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Busy { #[default] Free, Eat { id: u32, food: Food, t: f32 }, Ride(Ride), Fish(Cast), Hook(Shot) }
/// Items whose rules live here; None = not in this game.
#[derive(Clone, Copy, Debug)]
pub struct Gear { pub grappler: Option<ItemKind>, pub pad: Option<ItemKind> }
impl Default for Gear { fn default() -> Self { Gear { grappler: Some(ItemKind::Grappler), pad: Some(ItemKind::LaunchPad) } } }
#[derive(Clone, Copy, Debug, Default)]
pub struct Body { pub busy: Busy, /// fire button of the last tick, for its edge
    fire: bool, /// see `Sandbox::claim`
    claimed: bool, /// seconds in which a landing does no harm, after a line let its rider down
    soft: f32, /// seconds in which the air still carries, and seconds until the grappler shoots again
    fling: f32, wait: f32, /// thrown just now; seconds left in which jump opens the glider
    shot: f32, loft: f32, /// tip of the rod: from the app this frame, and a good guess with the feet
    tip: Option<Vec3>, about: Option<Vec3>, feet: Vec3, /// 1 at a nibble, then falling
    tug: f32, /// seconds left of a Wireling, a Squall Char, a Glass Perch
    pub effect: [f32; 3], /// palm of the left hand, from the app this frame
    hand: Option<(Vec3, Quat)> }

pub struct Sandbox { traps: Vec<Option<traps::Trap>>, pub rifts: Vec<Vec3>, pub food: Forage, pub fuel: Fuel, pub pools: Pools, pub lines: Lines, pub fish: Fishing, pub caches: Caches, pub roofs: Roofs, pub gear: Gear, pub springs: Springs, pub fires: fire::Fires, pub barrels: barrel::Barrels, pub heaps: heap::Heaps, pub table: table::Table, pub bodies: Vec<Body>, pub rng: Rng, buf: Vec<UseOffer>, /// what other machines were last told, once `tell` was called; the food they know
    told: Vec<(u32, Told)>, told_food: u32, /// the player whose body runs ahead on this machine, see `foresee`
    pub ahead: Option<ActorId>, ghost: bool, /// events in the sim's list before this step
    seen: usize, time: f32,
    /// boxes where colliders came or went; the app hands them to `AiDirector::mark_dirty` and clears the list
    pub changed: Vec<(Vec3, Vec3)> }
impl Sandbox {
    /// Finds places on the finished island and sets everything up.
    pub fn new(sim: &mut Sim, reg: &MeshRegistry, seed: u64) -> Sandbox { let s = Sites::plan(&sim.world, reg, &sim.phys, seed); Self::with_sites(sim, s, seed) }
    pub fn with_sites(sim: &mut Sim, sites: Sites, seed: u64) -> Sandbox {
        Sandbox { traps: Vec::new(), rifts: sites.rifts, food: Forage::new(&sites.food), fuel: Fuel::new(sim, &sites.tanks, &sites.spare), pools: Pools::new(sim, &sites.works).with_ponds(&sites.ponds), lines: Lines::new(sim, &sites.lines), fish: Fishing::new(sim, &sites.ripples, &sites.racks), caches: Caches::new(sim, &sites.caches), roofs: Roofs::new(sim, if sites.falls { &sites.spare } else { &[] }), gear: Gear::default(), springs: Springs::new(sim, &sites.springs), fires: fire::Fires::new(sim, &sites.fires), barrels: barrel::Barrels::new(sim, &sites.barrels), heaps: heap::Heaps::new(&sites.heaps, sim.actors.len()), table: table::Table::new(sites.table, sim.actors.len()), bodies: vec![Body::default(); sim.actors.len()], rng: Rng::new(seed ^ 0x5341_4E44), buf: Vec::with_capacity(32), told: vec![], told_food: 0, ahead: None, ghost: false, seen: 0, time: 0.0, changed: Vec::with_capacity(64) }
    }
    /// Bots get offers only on ticks when this was called for them, so an apple next to a locker cannot swallow the press meant for the locker.
    pub fn claim(&mut self, id: ActorId) { if let Some(b) = self.bodies.get_mut(id as usize) { b.claimed = true } }

    /// Call right before `Sim::step`. May change `inputs`.
    pub fn before(&mut self, sim: &mut Sim, inputs: &mut [InputFrame]) {
        let n = sim.actors.len().min(self.bodies.len()).min(inputs.len());
        // rotating start, like the sim: nobody wins every race for the same apple
        for k in 0..n { let i = (sim.tick as usize + k) % n; self.act(sim, i, &mut inputs[i]); self.leaves(sim, i); self.hang(sim, i) }
        self.seen = sim.events.len();
    }
    /// All vehicles as they are now, before `after`. Results are in `fuel.out` until the next call.
    pub fn vehicles(&mut self, v: &[VehicleSnapshot]) { self.fuel.cars.clear(); self.fuel.cars.extend_from_slice(v); self.fuel.out.clear() }
    /// Call right after `Sim::step`.
    pub fn after(&mut self, sim: &mut Sim) {
        for k in 0..sim.used.len() { let d = sim.used[k]; self.used(sim, d) }
        // whoever fell this tick lets go at once, so the food lies with the rest of their things
        for i in 0..self.bodies.len().min(sim.actors.len()) { if !sim.actors[i].stands() && self.bodies[i].busy != Busy::Free { self.stop(sim, i) } }
        for i in 0..self.bodies.len().min(sim.actors.len()) { self.ride_check(sim, i) }
        if self.lines.listen(sim, &mut self.changed) { for i in 0..self.bodies.len().min(sim.actors.len()) { self.ride_check(sim, i) } }
        for i in 0..self.bodies.len().min(sim.actors.len()) { self.hang(sim, i) }
        self.tick_traps(sim);
        self.fish.step(); self.fish_effects(sim); self.caches.listen(sim, &mut self.rng); self.springs.listen(sim, &mut self.changed); self.fires.step(sim); self.table.step(sim); self.time = sim.time;
        for (b, a) in self.bodies.iter_mut().zip(&sim.actors) { b.tip = None; b.hand = None; b.about = Some(rod_tip(&a.mv, a.mv.yaw)); b.feet = a.mv.pos; b.tug *= 0.88 }
        self.aside(sim);
        self.pools.listen(sim, &mut self.changed); self.pools.step(sim); self.fuel.listen(sim, self.seen); self.fuel.step(sim, &mut self.rng, &mut self.changed); self.roofs.step(sim, self.seen, &mut self.fuel, &mut self.changed); if !self.told.is_empty() { self.retell(sim) }
    }
    /// The sim has chosen at the fruit itself and chooses anew next tick: only the drawn mark moves aside.
    fn aside(&self, sim: &mut Sim) { for a in sim.actors.iter_mut().filter(|a| !a.bot) { let yaw = a.mv.yaw; if let Some(o) = &mut a.offer { if o.target.owner == UseOwner::Sandbox && o.target.id < line::USE { if let Some(p) = self.food.mark(o.target.id, yaw) { o.pos = p } } } } }
    fn act(&mut self, sim: &mut Sim, i: usize, inp: &mut InputFrame) {
        let b = &mut self.bodies[i];
        let shoot = inp.fire_pressed || inp.fire && !b.fire;
        b.fire = inp.fire;
        let claimed = std::mem::take(&mut b.claimed);
        if b.soft > 0.0 { b.soft -= DT; let m = &mut sim.actors[i].mv; if m.grounded { b.soft = 0.0 } else { m.fall_from = m.pos.y } }
        b.wait = (b.wait - DT).max(0.0); if sim.actors[i].stands() && sim.actors[i].mv.mode == MoveMode::Ground { self.spring(sim, i, inp) } let b = &mut self.bodies[i]; if b.fling > 0.0 && b.busy == Busy::Free { self.fling(sim, i, inp) }
        let b = &mut self.bodies[i]; let a = &sim.actors[i];
        if !a.stands() || a.mv.mode != MoveMode::Ground || !matches!(sim.phase, Phase::Playing | Phase::Transport) { if b.busy != Busy::Free && (!self.ghost || matches!(b.busy, Busy::Ride(_) | Busy::Hook(_))) { self.stop(sim, i) } return }
        match b.busy {
            Busy::Eat { id, food, t } => {
                // anything the hands are needed for ends the meal; walking, jumping and being hit do not
                let hands = shoot || inp.reload_pressed || inp.select_slot.is_some_and(|s| s != a.selected) || inp.slot_delta != 0 || inp.drop_pressed || inp.build_toggle || inp.build_piece.is_some()
                    || inp.edit_pressed || a.action.kind != ActionKind::None;
                if hands { if !self.ghost { self.stop(sim, i) } return }
                let t = if self.ghost { t } else { t + DT }; b.busy = Busy::Eat { id, food, t };
                inp.sprint = false; inp.ads = false; inp.fire = false; inp.use_held = false; inp.use_pressed = false;
                let r = rule(food); if t < r.secs - 1e-4 || self.ghost { return }
                b.busy = Busy::Free;
                let a = &mut sim.actors[i]; let v = if r.shield { &mut a.shield } else { &mut a.health }; let was = *v; *v = v.max((*v + r.amount).min(100.0));
                let e = SandboxEvent::EatEnd { actor: i as u32, food, amount: *v - was, shield: r.shield, pos: a.mv.pos }; sim.events.push(GameEvent::Sandbox(e));
            }
            Busy::Ride(r) => self.ride_step(sim, i, r, inp),
            Busy::Fish(c) => if self.ghost { Self::fish_hands(&sim.actors[i], &c, inp) } else { self.fish_step(sim, i, c, inp, shoot) },
            Busy::Hook(s) => self.hook_step(sim, i, s, inp, shoot),
            Busy::Free if self.gear.grappler.is_some() && a.held() == self.gear.grappler && (inp.fire || shoot) => { let go = shoot && b.wait <= 0.0; inp.fire = false; inp.fire_pressed = false; inp.reload_pressed = false; if go && self.can_hook(&sim.actors[i]) { self.hook_shoot(sim, i, inp) } }
            Busy::Free if a.held() == Some(ItemKind::SpikeTrap) && a.build_piece.is_none() && a.edit.is_none() && (inp.fire || shoot) => {
                inp.fire = false; inp.fire_pressed = false;
                if shoot && b.wait <= 0.0 && a.action.kind == ActionKind::None && !self.ghost { self.place_trap(sim, i, inp) }
            }
            Busy::Free if self.gear.pad.is_some() && a.held() == self.gear.pad && (inp.fire || shoot) => { let go = shoot && b.wait <= 0.0 && a.action.kind == ActionKind::None && a.build_piece.is_none() && a.edit.is_none(); inp.fire = false; inp.fire_pressed = false; if go && !self.ghost { self.pad_place(sim, i, inp) } }
            Busy::Free if shoot && Self::can_cast(a) => { if !self.ghost { self.wind_up(sim, i) } inp.fire = false; inp.fire_pressed = false }
            Busy::Free => if !a.bot || claimed { let mut o = std::mem::take(&mut self.buf); o.clear(); self.offers(sim, i as u32, &mut o); for o in &o { sim.offer(i as u32, *o) } self.buf = o },
        }
    }
    /// Everything actor `i` could use here now, appended to `out`. Nothing while the body is busy with the sandbox.
    pub fn offers(&self, sim: &Sim, i: ActorId, out: &mut Vec<UseOffer>) {
        let (Some(b), Some(a)) = (self.bodies.get(i as usize), sim.actors.get(i as usize)) else { return };
        if b.busy != Busy::Free || !a.stands() || a.mv.mode != MoveMode::Ground { return }
        self.food.offers(a, out); self.lines.offers(a, out); self.fish.offers(a, out); self.fires.offers(a, out);
    }
    /// A use completed. Ignores other owners, and things somebody else took first.
    pub fn used(&mut self, sim: &mut Sim, d: UseDone) {
        let (Some(b), Some(a)) = (self.bodies.get_mut(d.actor as usize), sim.actors.get(d.actor as usize)) else { return };
        if d.target.owner != UseOwner::Sandbox || b.busy != Busy::Free || !a.stands() { return }
        if let Some(k) = d.target.id.checked_sub(fire::USE) { self.fires.light(sim, k as usize, d.actor); return }
        if let Some(k) = d.target.id.checked_sub(RACK) { self.take_rod(sim, d, k as usize); return }
        if let Some(k) = d.target.id.checked_sub(USE) { self.grab(sim, d.actor as usize, k); return }
        let id = d.target.id; let Some(m) = self.food.items.get(id as usize) else { return }; let food = m.food; if m.gone || !useful(food, a) { return }
        b.busy = Busy::Eat { id, food, t: 0.0 }; let pos = a.mv.pos; self.food.take(id);
        sim.events.push(GameEvent::Sandbox(SandboxEvent::EatStart { actor: d.actor, food, pos }));
    }
    /// Onto line `k`.
    fn grab(&mut self, sim: &mut Sim, i: usize, k: u32) {
        let a = &mut sim.actors[i]; let Some(r) = self.lines.attach(a, k) else { return }; self.bodies[i].busy = Busy::Ride(r); let pos = a.mv.pos; a.build_piece = None; a.placement = None; a.edit = None; sim.events.push(GameEvent::Sandbox(SandboxEvent::LineAttach { actor: i as u32, line: k, pos }))
    }
    /// End whatever the body is doing without its result.
    fn stop(&mut self, sim: &mut Sim, i: usize) {
        if let Busy::Ride(_) = self.bodies[i].busy { self.let_go(sim, i, 0.0); return } if let Busy::Hook(s) = self.bodies[i].busy { self.hook_off(sim, i, s, 0.0); return }
        match std::mem::take(&mut self.bodies[i].busy) {
            Busy::Free | Busy::Ride(_) | Busy::Hook(_) => {}
            Busy::Fish(c) => self.fish_end(sim, i, c),
            Busy::Eat { id, food, .. } => { let pos = sim.actors[i].mv.pos; self.food.put_down(id, pos, &sim.phys); sim.events.push(GameEvent::Sandbox(SandboxEvent::EatStop { actor: i as u32, food, pos })) }
        }
    }

    // ---------------- what the app reads ----------------
    /// `yaw` = the way the body faces.
    pub fn pose(&self, id: ActorId, yaw: f32) -> BodyPose {
        if let Some(r) = self.ride(id) { return BodyPose::Ride { grip: Vec3::Y * GRIP, dir: Quat::from_rotation_y(-yaw) * r.dir, speed: r.speed } }
        if let (Some(s), Some(b)) = (self.hooked(id), self.bodies.get(id as usize)) { return BodyPose::Hook { to: Quat::from_rotation_y(-yaw) * (s.at - b.feet), pull: matches!(s.stage, Hook::Bite(_) | Hook::Over(_)) } }
        if let (Some(c), Some(b)) = (self.cast(id), self.bodies.get(id as usize)) { return BodyPose::Fish { stage: c.stage, t: c.t, k: match c.stage { FishStage::Charge => c.power, FishStage::Reel => saturate(c.strain), _ => 0.0 }, lure: Quat::from_rotation_y(-yaw) * (c.pos - b.feet) } }
        match self.bodies.get(id as usize).map(|b| b.busy) { Some(Busy::Eat { food, t, .. }) => BodyPose::Eat { food, t: saturate(t / rule(food).secs) }, _ => BodyPose::None }
    }
    pub fn hud(&self, sim: &Sim, id: ActorId) -> SandboxHud {
        let mut h = SandboxHud::default(); 
        if let Some(a) = sim.actors.get(id as usize) { h.danger = self.fuel.warning(a.mv.pos) } h.charging = self.pools.charging(id); h.fish = self.fish_hud(id); h.effects = self.effect_hud(id); h.chart = self.caches.chart(id); h.next_ring = self.table.knows(sim, id); h.hook = self.hook_hud(sim, id); h.glide = self.may_glide(sim, id); h.warm = sim.actors.get(id as usize).is_some_and(|a| a.alive && a.health < 100.0 && self.fires.warms(a.mv.pos)); h.lockers = self.lockers(sim, id); if let Some(k) = self.caches.progress(id) { h.progress = Some(("Dig", k)) }
        if let BodyPose::Eat { food, t } = self.pose(id, 0.0) { h.progress = Some((food.name(), t)) }
        h
    }
    /// Everything to draw within `range` metres of `eye`: (index into `models::NAMES`, position, rotation, scale).
    pub fn draw(&self, eye: Vec3, range: f32, mut f: impl FnMut(usize, Vec3, Quat, f32)) {
        self.food.near(eye, range, |_, s| { let m = if !s.gone { models::food_mesh(s.food) } else if s.food == Food::Saltberry && !s.moved { models::BARE } else { return }; f(m, s.pos, Quat::from_rotation_y(s.yaw), s.scale * forage::show(s.food)) });
        self.draw_traps(eye, range, &mut f);
        self.fuel.draw(eye, range, &mut f); self.roofs.draw(eye, range, &mut f); self.pools.draw(eye, range, &mut f); self.lines.draw(eye, range, &mut f); self.fish_draw(eye, range, &mut f); self.hook_draw(eye, range, &mut f); self.springs.draw(eye, range, &mut f); self.fires.draw(eye, range, &mut f); self.table.draw(eye, range, &mut f); self.barrels.draw(eye, range, &mut f); self.caches.draw(eye, range, self.time, &mut f);
        for i in 0..self.bodies.len() { if let Some(r) = self.ride(i as u32) { if r.pos.distance_squared(eye) < range * range * 4.0 { f(models::TROLLEY, r.pos, pool::along(r.dir), 1.0) } } }
    }
    /// Everything that wants a lasting effect or sound within `range` metres.
    pub fn ambience(&self, eye: Vec3, range: f32, mut f: impl FnMut(Ambience)) { self.fuel.ambience(eye, range, &mut f); self.pools.ambience(eye, range, &mut f); self.fish_ambience(eye, range, &mut f); self.hook_ambience(eye, range, &mut f); self.fires.ambience(eye, range, &mut f); self.table.ambience(eye, range, &mut f); self.springs.ambience(self.time, eye, range, &mut f); self.barrels.ambience(eye, range, &mut f);
        for i in 0..self.bodies.len() { if let Some(r) = self.ride(i as u32) { if r.pos.distance_squared(eye) < range * range { f(Ambience { key: 0x6000_0000 + i as u32, kind: AmbienceKind::Trolley, pos: r.pos, dir: r.dir, size: 0.3, k: saturate(r.speed / TOP) }) } } }
    }
    /// Hash of all gameplay state, for determinism tests.
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64; let mut u = |x: u64| { h = (h ^ x).wrapping_mul(0x0000_0100_0000_01B3); h ^= h >> 31 };
        for b in &self.bodies { match b.busy { Busy::Free => u(0), Busy::Eat { id, t, .. } => { u(1 + id as u64); u(t.to_bits() as u64) } Busy::Ride(r) => { u(9 + ((r.line as u64) << 8)); u(r.s.to_bits() as u64 | (r.v.to_bits() as u64) << 32) } Busy::Hook(_) => u(11), Busy::Fish(c) => { u(10 + ((c.stage as u64) << 8)); u(c.t.to_bits() as u64 | (c.strain.to_bits() as u64) << 32); u(c.pos.x.to_bits() as u64 | (c.pos.z.to_bits() as u64) << 32) } } }
        for b in &self.bodies { if let Busy::Hook(s) = b.busy { u(s.t.to_bits() as u64); u(s.at.x.to_bits() as u64 | (s.v.y.to_bits() as u64) << 32) } u(b.fling.to_bits() as u64 | (b.loft.to_bits() as u64) << 32) }
        for s in &self.food.items { u(s.gone as u64); u(s.pos.x.to_bits() as u64); u(s.pos.z.to_bits() as u64) }
        self.fuel.hash(&mut u); self.roofs.hash(&mut u); self.pools.hash(&mut u); self.lines.hash(&mut u); self.fish.hash(&mut u); self.caches.hash(&mut u); self.springs.hash(&mut u); self.fires.hash(&mut u); self.table.hash(&mut u); self.heaps.hash(&mut u);
        u(self.rng.clone().u32() as u64); h
    }
}
/// Would eating this change anything?
pub fn useful(f: Food, a: &Actor) -> bool { (if rule(f).shield { a.shield } else { a.health }) < 99.99 }
