//! World systems: things in the landscape that players use. Food, fuel stops, charge pools and cargo lines so far; fishing follows.
//!
//! One tick: `sandbox.before(&mut sim, &mut inputs); sim.step(&inputs); sandbox.after(&mut sim);`
//! Starting something follows pal_core's `interact.rs`: `offers` says what an actor could use, `used` acts on the completed `UseDone`.
//! `before` offers, runs what a body is busy with and blanks the buttons a busy body may not use, so everything a human or bot does here still comes
//! from an InputFrame. `after` moves the world on. All state changes happen in these two calls, with DT and the sandbox's own Rng: same seed and same
//! inputs give the same match. Nothing in them allocates once the buffers have grown.
//!
//! Create the Sandbox after `Sim::new` and BEFORE `AiDirector::new`: it adds colliders the navigation grid must see.
pub mod bots;
pub mod forage;
pub mod fuel;
pub mod hook;
pub mod line;
pub mod models;
pub mod pool;
pub mod sites;
use forage::*;
use fuel::*;
use line::*;
use pool::*;
pub use models::register;
use pal_core::{math::*, *};
use pal_sim::*;
pub use fuel::{CarOut, TankKind};
pub use line::{LineSpot, RideView};
pub use sites::{FoodSpot, Sites, TankSpot};

pub(crate) fn xz(p: Vec3) -> Vec2 { vec2(p.x, p.z) }

/// What an actor's body is doing for the sandbox.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Busy { #[default] Free, Eat { id: u32, food: Food, t: f32 }, Ride(Ride) }
#[derive(Clone, Copy, Debug, Default)]
pub struct Body { pub busy: Busy, /// fire button of the last tick, for its edge
    fire: bool, /// see `Sandbox::claim`
    claimed: bool, /// seconds in which a landing does no harm, after a line let its rider down
    soft: f32 }

pub struct Sandbox { pub food: Forage, pub fuel: Fuel, pub pools: Pools, pub lines: Lines, pub bodies: Vec<Body>, pub rng: Rng, buf: Vec<UseOffer>, /// events in the sim's list before this step
    seen: usize,
    /// boxes where colliders came or went; the app hands them to `AiDirector::mark_dirty` and clears the list
    pub changed: Vec<(Vec3, Vec3)> }
impl Sandbox {
    /// Finds places on the finished island and sets everything up.
    pub fn new(sim: &mut Sim, reg: &MeshRegistry, seed: u64) -> Sandbox { let s = Sites::plan(&sim.world, reg, &sim.phys, seed); Self::with_sites(sim, s, seed) }
    pub fn with_sites(sim: &mut Sim, sites: Sites, seed: u64) -> Sandbox {
        Sandbox { food: Forage::new(&sites.food), fuel: Fuel::new(sim, &sites.tanks), pools: Pools::new(sim, &sites.works), lines: Lines::new(sim, &sites.lines), bodies: vec![Body::default(); sim.actors.len()], rng: Rng::new(seed ^ 0x5341_4E44), buf: Vec::with_capacity(32), seen: 0, changed: Vec::with_capacity(64) }
    }
    /// Bots get offers only on ticks when this was called for them, so an apple next to a locker cannot swallow the press meant for the locker.
    pub fn claim(&mut self, id: ActorId) { if let Some(b) = self.bodies.get_mut(id as usize) { b.claimed = true } }

    /// Call right before `Sim::step`. May change `inputs`.
    pub fn before(&mut self, sim: &mut Sim, inputs: &mut [InputFrame]) {
        let n = sim.actors.len().min(self.bodies.len()).min(inputs.len());
        // rotating start, like the sim: nobody wins every race for the same apple
        for k in 0..n { let i = (sim.tick as usize + k) % n; self.act(sim, i, &mut inputs[i]); }
        self.seen = sim.events.len();
    }
    /// All vehicles as they are now, before `after`. Results are in `fuel.out` until the next call.
    pub fn vehicles(&mut self, v: &[VehicleSnapshot]) { self.fuel.cars.clear(); self.fuel.cars.extend_from_slice(v); self.fuel.out.clear() }
    /// Call right after `Sim::step`.
    pub fn after(&mut self, sim: &mut Sim) {
        for k in 0..sim.used.len() { let d = sim.used[k]; self.used(sim, d) }
        // whoever fell this tick lets go at once, so the food lies with the rest of their things
        for i in 0..self.bodies.len().min(sim.actors.len()) { if !sim.actors[i].alive && self.bodies[i].busy != Busy::Free { self.stop(sim, i) } }
        for i in 0..self.bodies.len().min(sim.actors.len()) { self.ride_check(sim, i) }
        if self.lines.listen(sim, &mut self.changed) { for i in 0..self.bodies.len().min(sim.actors.len()) { self.ride_check(sim, i) } }
        self.pools.listen(sim, &mut self.changed); self.pools.step(sim); self.fuel.listen(sim, self.seen); self.fuel.step(sim, &mut self.rng, &mut self.changed);
    }
    fn act(&mut self, sim: &mut Sim, i: usize, inp: &mut InputFrame) {
        let b = &mut self.bodies[i];
        let shoot = inp.fire_pressed || inp.fire && !b.fire;
        b.fire = inp.fire;
        let claimed = std::mem::take(&mut b.claimed);
        if b.soft > 0.0 { b.soft -= DT; let m = &mut sim.actors[i].mv; if m.grounded { b.soft = 0.0 } else { m.fall_from = m.pos.y } }
        let a = &sim.actors[i];
        if !a.alive || a.mv.mode != MoveMode::Ground || !matches!(sim.phase, Phase::Playing | Phase::Transport) { if b.busy != Busy::Free { self.stop(sim, i) } return }
        match b.busy {
            Busy::Eat { id, food, t } => {
                // anything the hands are needed for ends the meal; walking, jumping and being hit do not
                let hands = shoot || inp.reload_pressed || inp.select_slot.is_some_and(|s| s != a.selected) || inp.slot_delta != 0 || inp.drop_pressed || inp.build_toggle || inp.build_piece.is_some()
                    || inp.edit_pressed || a.action.kind != ActionKind::None;
                if hands { self.stop(sim, i); return }
                let t = t + DT; b.busy = Busy::Eat { id, food, t };
                inp.sprint = false; inp.ads = false; inp.fire = false; inp.use_held = false; inp.use_pressed = false;
                let r = rule(food); if t < r.secs - 1e-4 { return }
                b.busy = Busy::Free;
                let a = &mut sim.actors[i]; let v = if r.shield { &mut a.shield } else { &mut a.health }; let was = *v; *v = v.max((*v + r.amount).min(100.0));
                let e = SandboxEvent::EatEnd { actor: i as u32, food, amount: *v - was, shield: r.shield, pos: a.mv.pos }; sim.events.push(GameEvent::Sandbox(e));
            }
            Busy::Ride(r) => self.ride_step(sim, i, r, inp),
            Busy::Free => if !a.bot || claimed { let mut o = std::mem::take(&mut self.buf); o.clear(); self.offers(sim, i as u32, &mut o); for o in &o { sim.offer(i as u32, *o) } self.buf = o },
        }
    }
    /// Everything actor `i` could use here now, appended to `out`. Nothing while the body is busy with the sandbox.
    pub fn offers(&self, sim: &Sim, i: ActorId, out: &mut Vec<UseOffer>) {
        let (Some(b), Some(a)) = (self.bodies.get(i as usize), sim.actors.get(i as usize)) else { return };
        if b.busy != Busy::Free || !a.alive || a.mv.mode != MoveMode::Ground { return }
        self.food.offers(a, out); self.lines.offers(a, out);
    }
    /// A use completed. Ignores other owners, and things somebody else took first.
    pub fn used(&mut self, sim: &mut Sim, d: UseDone) {
        let (Some(b), Some(a)) = (self.bodies.get_mut(d.actor as usize), sim.actors.get(d.actor as usize)) else { return };
        if d.target.owner != UseOwner::Sandbox || b.busy != Busy::Free || !a.alive { return }
        if let Some(k) = d.target.id.checked_sub(USE) { let Some(r) = self.lines.attach(a, k) else { return }; b.busy = Busy::Ride(r); let pos = a.mv.pos; let a = &mut sim.actors[d.actor as usize]; a.build_piece = None; a.placement = None; a.edit = None; sim.events.push(GameEvent::Sandbox(SandboxEvent::LineAttach { actor: d.actor, line: k, pos })); return }
        let id = d.target.id; let Some(m) = self.food.items.get(id as usize) else { return }; let food = m.food; if m.gone || !useful(food, a) { return }
        b.busy = Busy::Eat { id, food, t: 0.0 }; let pos = a.mv.pos; self.food.take(id);
        sim.events.push(GameEvent::Sandbox(SandboxEvent::EatStart { actor: d.actor, food, pos }));
    }
    /// End whatever the body is doing without its result.
    fn stop(&mut self, sim: &mut Sim, i: usize) {
        if let Busy::Ride(_) = self.bodies[i].busy { self.let_go(sim, i, 0.0, true); return }
        match std::mem::take(&mut self.bodies[i].busy) {
            Busy::Free | Busy::Ride(_) => {}
            Busy::Eat { id, food, .. } => { let pos = sim.actors[i].mv.pos; self.food.put_down(id, pos, &sim.phys); sim.events.push(GameEvent::Sandbox(SandboxEvent::EatStop { actor: i as u32, food, pos })) }
        }
    }

    // ---------------- what the app reads ----------------
    /// `yaw` = the way the body faces.
    pub fn pose(&self, id: ActorId, yaw: f32) -> BodyPose {
        if let Some(r) = self.ride(id) { return BodyPose::Ride { grip: Vec3::Y * GRIP, dir: Quat::from_rotation_y(-yaw) * r.dir, speed: r.speed } }
        match self.bodies.get(id as usize).map(|b| b.busy) { Some(Busy::Eat { food, t, .. }) => BodyPose::Eat { food, t: saturate(t / rule(food).secs) }, _ => BodyPose::None }
    }
    pub fn hud(&self, sim: &Sim, id: ActorId) -> SandboxHud {
        let mut h = SandboxHud::default(); 
        if let Some(a) = sim.actors.get(id as usize) { h.danger = self.fuel.warning(a.mv.pos) } h.charging = self.pools.charging(id);
        if let BodyPose::Eat { food, t } = self.pose(id, 0.0) { h.progress = Some((food.name(), t)) }
        h
    }
    /// Everything to draw within `range` metres of `eye`: (index into `models::NAMES`, position, rotation, scale).
    pub fn draw(&self, eye: Vec3, range: f32, mut f: impl FnMut(usize, Vec3, Quat, f32)) {
        self.food.near(eye, range, |_, s| { let m = if !s.gone { models::food_mesh(s.food) } else if s.food == Food::Saltberry && !s.moved { models::BARE } else { return }; f(m, s.pos, Quat::from_rotation_y(s.yaw), s.scale) });
        self.fuel.draw(eye, range, &mut f); self.pools.draw(eye, range, &mut f); self.lines.draw(eye, range, &mut f);
        for i in 0..self.bodies.len() { if let Some(r) = self.ride(i as u32) { if r.pos.distance_squared(eye) < range * range * 4.0 { f(models::TROLLEY, r.pos, pool::along(r.dir), 1.0) } } }
    }
    /// Everything that wants a lasting effect or sound within `range` metres.
    pub fn ambience(&self, eye: Vec3, range: f32, mut f: impl FnMut(Ambience)) { self.fuel.ambience(eye, range, &mut f); self.pools.ambience(eye, range, &mut f);
        for i in 0..self.bodies.len() { if let Some(r) = self.ride(i as u32) { if r.pos.distance_squared(eye) < range * range { f(Ambience { key: 0x6000_0000 + i as u32, kind: AmbienceKind::Trolley, pos: r.pos, dir: r.dir, size: 0.3, k: saturate(r.speed / TOP) }) } } }
    }
    /// Hash of all gameplay state, for determinism tests.
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64; let mut u = |x: u64| { h = (h ^ x).wrapping_mul(0x0000_0100_0000_01B3); h ^= h >> 31 };
        for b in &self.bodies { match b.busy { Busy::Free => u(0), Busy::Eat { id, t, .. } => { u(1 + id as u64); u(t.to_bits() as u64) } Busy::Ride(r) => { u(9 + ((r.line as u64) << 8)); u(r.s.to_bits() as u64 | (r.v.to_bits() as u64) << 32) } } }
        for s in &self.food.items { u(s.gone as u64); u(s.pos.x.to_bits() as u64); u(s.pos.z.to_bits() as u64) }
        self.fuel.hash(&mut u); self.pools.hash(&mut u); self.lines.hash(&mut u);
        u(self.rng.clone().u32() as u64); h
    }
}
/// Would eating this change anything?
pub fn useful(f: Food, a: &Actor) -> bool { (if rule(f).shield { a.shield } else { a.health }) < 99.99 }
