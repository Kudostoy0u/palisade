//! All vehicles of one match.
//!
//! One tick: `vehicles.before(&mut sim, &mut inputs); sim.step(&inputs); vehicles.after(&mut sim);`
//! `before` reads the keys of everybody seated (leave, change seat, drive) and offers seats to the others (pal_core `interact.rs`). `after` seats
//! those whose use completed, moves every vehicle one tick, settles damage and puts the occupants in their places. All state changes happen in these
//! two calls and in [`Vehicles::outside`]; no clock, no luck: same inputs, same match.
//!
//! # A seated actor: settled between pal_sim (Combat) and pal_vehicle, 23 Dec
//! 1. `mv.mode == MoveMode::Vehicle`. pal_vehicle alone writes `mv.pos`, `vel`, `grounded`; pal_sim stores the view angles and moves nothing.
//! 2. pal_sim lets a passenger use guns, reload, change slots, drop and heal, but not build, edit, swing or throw. The driver only changes slots.
//! 3. The pose of the seat (`Actor::seat`, written in `before` and `after`) is the one source for hit shapes, own-vehicle rule and firing arc; `mv.pos == SeatPose::pos`.
//! 4. Shots at the vehicle arrive as `Sim::prop_hits`; crash, fall and blast reach the occupants through `Sim::harm`, shield first.
//! 5. No pickups and no offers while seated. Use = get out, crouch = next free seat, jump = handbrake (on its side: hold to turn it over),
//!    fire at the wheel = horn.
//! 6. Opponents never share a vehicle (`Vehicles::team`), because shots skip everybody in the shooter's own one. Of two in the same tick the lower id gets in.
//! 7. Whoever is eliminated in a seat leaves it in the same tick.
use crate::{damage, drive::*, models, seats::Rider, tune::{spec, Spec}};
use pal_core::{interact::*, math::*, phys::*, *};
use pal_sim::*;

/// Resting this long puts a vehicle to sleep; asleep it costs nothing.
const REST: f32 = 0.8;
const EDGE: f32 = WORLD_HALF - 8.0;
/// Water carries part of a car that is in too deep: it sinks slowly. m/s2
const LIFT: f32 = 6.0;
/// Walking speed of a beached boat being shoved off, m/s
const SHOVE: f32 = 1.3;
/// A vehicle on its side or roof is put back on its wheels, seconds: with the key held this long,
pub const RIGHT_KEY: f32 = 0.7;
/// by itself with somebody inside after lying nearly still (under `RIGHT_SLOW` m/s) this long,
pub const RIGHT_STILL: f32 = 2.0;
/// after lying this long altogether at any speed, time in the air not counted,
pub const RIGHT_ANY: f32 = 3.5;
/// or after hanging this long with fewer than two wheels on anything, or leaning more than 40 degrees on two.
pub const RIGHT_LEAN: f32 = 2.0;
pub const RIGHT_SLOW: f32 = 4.0;
/// How long the turn takes, and from when the panel shows the key.
pub const RIGHT_TIME: f32 = 0.8;
pub const RIGHT_HINT: f32 = 0.5;
/// Positions tried in one tick, and ticks a search may take.
const LOOKS: u32 = 100;
const SEEK: u8 = 40;
/// The search for a place: on level ground without any overlap or not, heading beside the old one.
const STAGES: [(bool, f32); 9] = [(true, 0.0), (false, 0.2), (false, -0.2), (false, 0.4), (false, -0.4), (false, 0.8), (false, -0.8), (false, 1.57), (false, 0.0)];
const RINGS: [f32; 11] = [0.5, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 10.0, 12.0];
/// How it moves while it turns: the long way round or not, height of the arc, and what comes first: both together, out of a gap and then round, or up and round and then aside.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Swing { v: Vec3, far: bool, arc: f32, first: First, time: f32 }
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum First { #[default] Both, Slide, Turn }
const WAYS: [(bool, f32, First); 16] = [(false, 0.7, First::Both), (true, 0.7, First::Both), (false, 1.5, First::Both), (true, 1.5, First::Both), (false, 0.3, First::Both), (true, 0.3, First::Both), (false, 2.5, First::Both), (true, 2.5, First::Both), (false, 0.0, First::Both), (true, 0.0, First::Both),
    (false, 0.3, First::Slide), (true, 0.3, First::Slide), (false, 0.7, First::Slide), (false, 1.5, First::Turn), (true, 1.5, First::Turn), (false, 2.5, First::Turn)];
#[derive(Clone, Copy, Debug)]
pub(crate) struct Seek { stage: u8, k: u8, way: u8, ticks: u8 }
/// Steepest tilt it is set down with (rise over run); a parked car holds on that.
const RIGHT_TILT: f32 = 0.5;

/// A place for a vehicle at the start of the match. `pos` on the ground or on the water.
#[derive(Clone, Copy, Debug)]
pub struct Spot { pub kind: VehicleKind, pub pos: Vec3, pub yaw: f32 }

#[derive(Clone, Debug, Default)]
pub struct Car {
    pub id: VehicleId, pub kind: VehicleKind, pub body: Body, pub tyres: [Tyre; 4], pub pedals: Pedals, /// angle of the front wheels or the motor, + = left
    pub steer: f32, pub seats: [Option<ActorId>; MAX_SEATS], pub health: f32, /// share of a full tank
    pub fuel: f32, pub stage: u8, pub fuse: Option<f32>, /// who hurt it last, and when
    pub by: Option<(ActorId, f32)>, pub engine: bool, pub gear: i8, pub rpm: f32, pub load: f32, /// water has reached the engine
    pub flooded: bool, pub wade: f32, pub plane: f32, pub asleep: bool, /// seconds in the air
    pub air: f32, /// being turned over: progress 0..1, from which pose to which
    pub turning: Option<(f32, Vec3, Quat, Vec3, Quat)>, /// smoothed acceleration for the bodies, m/s2
    pub acc: Vec3, pub paint: u8,
    pub(crate) prev: (Vec3, Quat), pub(crate) prev_steer: f32, pub rest: f32, pub(crate) wet: f32, pub(crate) fall: f32, pub(crate) cool: f32, pub(crate) smash_cool: f32, pub(crate) dented: Option<Owner>, pub(crate) lift: f32, pub(crate) screw: f32, pub(crate) honk: bool, pub(crate) cols: Vec<ColliderId>, /// lately run over, and for how long that counts
    pub(crate) rammed: [(ActorId, f32); 6], pub(crate) level: Option<f32>, pub(crate) aground: bool, /// left door, right door, tailgate: progress of the last climb out, 1 = done
    pub(crate) shut: [f32; 3], /// seconds: on its side or roof altogether, the same nearly still, hanging on something, and back on its wheels
    pub(crate) lie: f32, pub(crate) still: f32, pub(crate) lean: f32, pub(crate) stood: f32, /// touches something now
    pub contact: bool, pub(crate) swing: Swing, /// turns since it last stood on its wheels for a second: each looks farther away
    pub(crate) tries: u8, /// a search for a place under way
    pub(crate) seek: Option<Seek> }
impl Car {
    pub fn spec(&self) -> &'static Spec { spec(self.kind) }
    pub fn driver(&self) -> Option<ActorId> { self.seats[0] }
    pub fn occupied(&self) -> bool { self.seats.iter().any(|s| s.is_some()) }
    pub fn wreck(&self) -> bool { self.stage >= 4 }
    pub fn flipped(&self) -> bool { self.body.up().y < 0.45 && self.turning.is_none() }
    /// On its side or roof, or hanging on something with its wheels in the air, long enough that it is no jump: the key turns it back.
    pub fn helpless(&self) -> bool { self.turning.is_none() && (self.flipped() && self.lie >= RIGHT_HINT || self.lean >= RIGHT_HINT) }
    /// forward, m/s
    pub fn speed(&self) -> f32 { self.body.vel.dot(self.body.fwd()) }
    pub fn owner(&self) -> Owner { Owner::Prop(VEHICLE_PROP + self.id) }
    pub fn middle(&self) -> Vec3 { self.body.at(self.spec().mid) }
    pub(crate) fn wake(&mut self) { self.asleep = false; self.rest = 0.0 }
}

/// How to draw one vehicle: model origin, attitude and the pose for `models::rig(kind).parts`.
#[derive(Clone, Copy, Debug)]
pub struct Look { pub id: VehicleId, pub kind: VehicleKind, pub pos: Vec3, pub rot: Quat, pub pose: models::Pose, /// any number; take it modulo the number of paints
    pub paint: u8 }

pub struct Vehicles { pub cars: Vec<Car>, /// per actor
    pub(crate) riders: Vec<Rider>, /// as of the end of the last `after`: for effects, sound, camera and pal_sandbox
    pub snapshots: Vec<VehicleSnapshot>, /// boxes in which something solid came to rest or left; the app hands them to `AiDirector::mark_dirty` and clears the list
    pub changed: Vec<(Vec3, Vec3)>, /// per actor: true = gets an offer whenever near a vehicle. Bots (false) only for the use they claimed
    pub manual: Vec<bool>, /// per actor: whoever has another number is an opponent and does not get into the same vehicle. At first everybody is alone
    pub team: Vec<u32>, pub(crate) claim: Vec<Option<u32>>, /// how often a vehicle had to be put back because it had got inside something (tests watch it)
    pub rescued: u32, /// how often no place was found to put a lying vehicle back on its wheels
    pub stranded: u32, seen: usize, shapes: [Vec<Shape>; 3], near: Vec<Near>, touch: Vec<Touch>, kick: Vec<(Owner, Vec3, Vec3)>, uses: Vec<UseDone> }

impl Vehicles {
    /// After `Sim::new` and before `AiDirector::new`: parked vehicles are obstacles the bots' map must know.
    pub fn new(sim: &mut Sim, spots: &[Spot]) -> Vehicles {
        let shapes = VehicleKind::ALL.map(|k| spec(k).boxes.iter().map(|&(c, s)| Shape::boxy(c, s)).collect());
        let n = sim.actors.len(); let mut v = Vehicles { cars: Vec::with_capacity(spots.len()), riders: vec![Rider::default(); n], snapshots: Vec::with_capacity(spots.len()), changed: Vec::with_capacity(64), manual: (0..n).map(|i| i == 0).collect(), team: (0..n as u32).collect(), claim: vec![None; n], rescued: 0, stranded: 0, seen: 0, shapes, near: Vec::with_capacity(512), touch: Vec::with_capacity(96), kick: Vec::with_capacity(64), uses: Vec::with_capacity(16) };
        for s in spots { v.add(sim, *s); }
        // let them sink into their springs, unseen and unheard
        let from = sim.events.len(); for _ in 0..150 { for i in 0..v.cars.len() { v.run(sim, i) } } sim.events.truncate(from);
        for c in &mut v.cars { c.health = c.spec().health; c.stage = 0; c.fuse = None; c.by = None; c.prev = (c.body.origin(), c.body.rot) } v.snap(sim); v.changed.clear(); v
    }
    /// One more vehicle, also during a match.
    pub fn add(&mut self, sim: &mut Sim, s: Spot) -> VehicleId {
        let id = self.cars.len() as u32; let sp = spec(s.kind); let boat = s.kind == VehicleKind::Skiff; let level = sim.water_level(s.pos.x, s.pos.z);
        let n = if boat && level.is_some() { Vec3::Y } else { sim.phys.hf.normal(s.pos.x, s.pos.z) }; let rot = Quat::from_rotation_arc(Vec3::Y, n) * Quat::from_rotation_y(s.yaw);
        let y = match level { Some(l) if boat => l - DRAUGHT, _ => s.pos.y + 0.05 }; let body = Body::new(sp, vec3(s.pos.x, y, s.pos.z), rot);
        let mut c = Car { id, kind: s.kind, body, health: sp.health, fuel: 0.6 + 0.4 * hash2(id as i32, 5, 77), paint: (hash2(id as i32, 3, 91) * 240.0) as u8, prev: (body.origin(), rot), shut: [1.0; 3], ..Default::default() };
        c.cols = sim.phys.add_all(&self.shapes[s.kind as usize], body.origin(), rot, 1.0, c.owner()); self.cars.push(c); id
    }
    /// Take every vehicle and its colliders out of the world; whoever sits in one stays where he is.
    #[doc(hidden)] pub fn remove_all(&mut self, sim: &mut Sim) { for c in &mut self.cars { for k in c.cols.drain(..) { sim.phys.remove(k) } } self.riders_reset(); self.cars.clear(); self.snapshots.clear() }
    pub fn car(&self, id: VehicleId) -> Option<&Car> { self.cars.get(id as usize) }
    /// The use a bot wants, or None when it gives up: bots get no other offers. A completed use clears it.
    pub fn claim_seat(&mut self, bot: ActorId, car: Option<VehicleId>) { if let Some(c) = self.claim.get_mut(bot as usize) { *c = car.map(|c| c * 8 + crate::seats::USE_BOARD) } }
    /// Is there a seat for this actor: one is free, and no opponent sits in the vehicle? Bots ask before they set out and on the way.
    pub fn may_board(&self, id: ActorId, car: VehicleId) -> bool { self.car(car).is_some_and(|c| !c.wreck() && c.fuse.is_none() && !self.rival(id, c) && c.seats[..c.kind.seats()].iter().any(|s| s.is_none())) }
    /// Shots pass through everybody in one's own vehicle, so opponents must never share one.
    pub(crate) fn rival(&self, id: ActorId, c: &Car) -> bool { let team = |a: ActorId| self.team.get(a as usize).copied().unwrap_or(a); c.seats.iter().flatten().any(|o| team(*o) != team(id)) }
    /// The vehicle an actor sits in.
    pub fn aboard(&self, id: ActorId) -> Option<VehicleId> { self.riders.get(id as usize)?.car }

    /// Call right before `Sim::step`. Takes the driving keys out of the inputs of seated actors.
    pub fn before(&mut self, sim: &mut Sim, inputs: &mut [InputFrame]) {
        for c in &mut self.cars { c.pedals = Pedals::default() }
        let n = sim.actors.len().min(self.riders.len()).min(inputs.len()); let run = sim.phase != Phase::Over;
        // rotating start, like the sim
        for k in 0..n { let i = (sim.tick as usize + k) % n; if self.riders[i].car.is_some() { self.seated(sim, i, &mut inputs[i], run) } else if run { self.offer(sim, i) } }
        self.place(sim); self.seen = sim.events.len();
    }
    /// Call right after `Sim::step`.
    pub fn after(&mut self, sim: &mut Sim) {
        for i in 0..self.riders.len().min(sim.actors.len()) { if self.riders[i].car.is_some() && !sim.actors[i].alive { self.vacate(sim, i) } }
        // the sim starts with somebody else every tick; who gets the seat must not depend on that: the lower id first
        let mut used = std::mem::take(&mut self.uses); used.clear(); used.extend(sim.used.iter().filter(|d| d.target.owner == UseOwner::Vehicle)); used.sort_by_key(|d| d.actor); for d in &used { self.used(sim, *d) } self.uses = used;
        self.listen(sim);
        for c in &mut self.cars { c.prev = (c.body.origin(), c.body.rot); c.prev_steer = c.steer }
        for i in 0..self.cars.len() { self.run(sim, i) }
        for r in &mut self.riders { r.enter = (r.enter + DT / 0.6).min(1.0) } for c in &mut self.cars { for t in &mut c.shut { *t = (*t + DT / 0.5).min(1.0) } }
        // the crash or blast of this tick may have ended somebody
        for i in 0..self.riders.len().min(sim.actors.len()) { if self.riders[i].car.is_some() && !sim.actors[i].alive { self.vacate(sim, i) } }
        self.place(sim); self.snap(sim); self.seen = sim.events.len();
    }
    /// What others want done to a vehicle (fuel stops, gusts): `fuel` as a share of a full tank, `damage` as a weapon does it, `push` in m/s.
    /// Returns the share of fuel that was taken.
    pub fn outside(&mut self, sim: &mut Sim, id: VehicleId, fuel: f32, damage: f32, push: Vec3, by: Option<ActorId>) -> f32 {
        let Some(c) = self.cars.get_mut(id as usize) else { return 0.0 }; let mut took = 0.0;
        if fuel > 0.0 && !c.wreck() { let was = c.fuel; c.fuel = (c.fuel + fuel).min(1.0); took = c.fuel - was; if was < 1.0 && c.fuel >= 1.0 { let e = VehicleEvent::Refuelled { vehicle: id, fuel: 1.0, pos: c.body.at(c.spec().fuel_cap) }; sim.events.push(GameEvent::Vehicle(e)) } if c.driver().is_some() { start(sim, c) } }
        if push.is_finite() && push != Vec3::ZERO { c.body.vel += push; c.wake() } if damage > 0.0 { damage::hurt(sim, c, damage, by) } took
    }
    /// Shots at vehicles, and ground that went away under them.
    fn listen(&mut self, sim: &mut Sim) {
        for k in 0..sim.prop_hits.len() { let h = sim.prop_hits[k]; let Some(c) = vehicle_of(Owner::Prop(h.prop)).and_then(|v| self.cars.get_mut(v as usize)) else { continue };
            // a blast reports its middle: what arrives falls off on the way
            let d = (h.pos.distance(c.middle()) - c.spec().size.z * 0.5).max(0.0); let k = remap(d, 0.5, 5.0, 1.0, 0.25); damage::hurt(sim, c, h.dmg * k, h.by) }
        let from = self.seen.min(sim.events.len());
        for e in &sim.events[from..] { let (p, r) = match e { GameEvent::PieceDestroyed { pos, half, .. } | GameEvent::ObjectDestroyed { pos, half, .. } => (*pos, half.length() + 4.0), GameEvent::PiecePlaced { pos, .. } => (*pos, 7.0), GameEvent::Explosion { pos, radius } => (*pos, radius + 4.0), _ => continue };
            for c in &mut self.cars { if c.asleep && c.body.pos.distance_squared(p) < r * r { c.wake() } } }
    }
    /// One tick of vehicle `i`.
    pub(crate) fn run(&mut self, sim: &mut Sim, i: usize) {
        if self.cars[i].asleep { return }
        let mut c = std::mem::take(&mut self.cars[i]); if c.turning.is_some() { turn(&mut c); self.make_room(sim, &c); self.carry(sim, &mut c); self.cars[i] = c; return }
        let s = c.spec(); let start = c.body; let v0 = c.body.vel; let boat = s.wheels.is_empty(); c.level = sim.water_level(start.pos.x, start.pos.z);
        burn_fuel(sim, &mut c); let gas = c.pedals.gas; let v = c.speed(); let lock = lock_at(s, v);
        // in a slide the front wheels look where the car is going, so letting go of the keys catches it
        let slide = if !c.pedals.hand && !boat && v > 6.0 { let l = start.rot.inverse() * start.vel; (-l.x).atan2(-l.z) * 0.6 } else { 0.0 };
        let to = (c.pedals.steer * lock + slide.clamp(-0.4, 0.4)).clamp(-s.lock, s.lock); let rate = s.steer_rate * s.lock * DT * if to.abs() < c.steer.abs() || to * c.steer < 0.0 { 1.6 } else { 1.0 }; c.steer += (to - c.steer).clamp(-rate, rate);
        for t in &mut c.tyres { if t.on { t.surface = sim.surface_at(t.owner, t.p); if t.surface == Surface::Water && t.owner == Owner::Terrain && c.wade < 0.15 { t.surface = Surface::Sand } } }
        let (lo, hi) = (start.pos.min(start.pos + start.vel * DT) - 4.2, start.pos.max(start.pos + start.vel * DT) + 4.2); let me = c.owner(); let mut near = std::mem::take(&mut self.near); let mut touch = std::mem::take(&mut self.touch); sim.phys.gather(lo, hi, &mut near); near.retain(|n| n.owner != me);
        let was_deep = buried(s, &start, &near); let n = steps(s, &start, DT); let h = DT / n as f32;
        let deep = if boat { 0.0 } else { smoothstep(s.wade.0, s.wade.1, c.wade) }; let d = Drive { engine: if c.engine { 1.0 - deep } else { 0.0 }, gas: if c.engine || gas * v < 0.0 { gas } else { 0.0 }, steer: c.steer, hand: c.pedals.hand, parked: c.driver().is_none(), level: c.level };
        c.contact = false; let air = c.air > 0.0; let mut worst: Option<Touch> = None; let mut wet = 0.0; let mut worst_ground = false; c.fall = if air { c.fall.max(-c.body.vel.y) } else { 0.0 };
        // aground with the screw in the air: reverse has the crew shove it back, only towards the water
        let shove = if boat && gas < 0.0 && v.abs() < 2.0 && c.aground { to_water(sim, start.pos) } else { None };
        let hard = |t: &Touch| t.vn - 8.0 * t.n.y.max(0.0);
        for _ in 0..n {
            fall(&mut c.body, h);
            if boat { wet = float(s, &mut c.body, &d, &sim.phys.hf, h).0 } else { roll(s, &mut c.body, &mut c.tyres, &d, &sim.phys.hf, &near, h); if c.wade > 0.05 { let k = c.wade.min(1.4); c.body.vel -= c.body.vel * (0.9 * k * h); if deep > 0.5 { c.body.vel.y += LIFT * h } } }
            touches(s, &c.body, &sim.phys.hf, &near, &mut touch); if touch.is_empty() { advance(&mut c.body, h); continue } c.contact = true;
            // other vehicles move too: the closing speed is the difference
            for t in &mut touch { if let Some(o) = vehicle_of(t.owner).and_then(|v| self.cars.get(v as usize)) { t.vn += o.body.vel_at(t.p).dot(t.n) } }
            if self.smash(sim, &mut c, &touch) { sim.phys.gather(lo, hi, &mut near); near.retain(|n| n.owner != me); touches(s, &c.body, &sim.phys.hf, &near, &mut touch) }
            for t in &touch { if t.vn > 1.5 && worst.as_ref().is_none_or(|w| hard(t) > hard(w)) { worst = Some(*t) } }
            let mut kick = std::mem::take(&mut self.kick); kick.clear(); { let cars = &self.cars; let other = |o: Owner, p: Vec3, n: Vec3| vehicle_of(o).and_then(|v| cars.get(v as usize)).map_or((Vec3::ZERO, 0.0), |o| (o.body.vel_at(p), o.body.give(p, n)));
                let rub = if shove.is_some() { 0.05 } else if boat && wet < 0.5 { 0.75 } else if c.body.up().y < 0.4 { 0.6 } else { 0.22 }; solve(&mut c.body, &mut touch, rub, &other, &mut kick) }
            for (o, p, j) in &kick { if let Some(o) = vehicle_of(*o).and_then(|v| self.cars.get_mut(v as usize)) { if o.turning.is_none() { o.body.push(*p, *j); o.wake() } } } self.kick = kick;
            worst_ground |= touch.iter().any(|t| t.owner == Owner::Terrain);
            // a boat running ashore stays low
            if boat && touch.iter().any(|t| t.owner == Owner::Terrain) { c.body.vel.y = c.body.vel.y.min(1.6); let a = c.body.ang; c.body.ang -= vec3(a.x, 0.0, a.z) * (25.0 * h).min(1.0); if let Some(d) = shove { let v = c.body.vel; c.body.vel += (d * SHOVE - vec3(v.x, 0.0, v.z)) * (5.0 * h) } }
            advance(&mut c.body, h);
        }
        // ---- it must not get anywhere it cannot be
        let up = sunk(s, &c.body, &sim.phys.hf); if up > 0.0 { c.body.pos.y += up; c.body.vel.y = c.body.vel.y.max(0.0) }
        if !c.body.sane() || !was_deep && buried(s, &c.body, &near) { let v = if c.body.sane() { start.vel * -0.15 } else { Vec3::ZERO }; c.body = start; c.body.vel = v; c.body.ang = Vec3::ZERO; self.rescued += 1 }
        for a in [0, 2] { if c.body.pos[a].abs() > EDGE { c.body.pos[a] = c.body.pos[a].clamp(-EDGE, EDGE); if c.body.vel[a] * c.body.pos[a] > 0.0 { c.body.vel[a] = 0.0 } } }
        self.near = near; self.touch = touch;
        // ---- what came of it
        c.aground = boat && wet < 0.5 && worst_ground;
        if boat { c.plane = smoothstep(5.0, 13.0, c.speed()) * wet; if c.engine { c.screw += (c.rpm * 40.0 + c.load * 20.0) * DT } } else { water(sim, &mut c) }
        c.cool -= DT; c.smash_cool -= DT; for r in &mut c.rammed { r.1 -= DT }
        let grounded = if boat { wet > 0.0 || worst.is_some() } else { c.tyres.iter().any(|t| t.on) || worst.is_some() };
        if grounded { if c.air > 0.25 { let t = c.tyres.iter().find(|t| t.on).copied().unwrap_or_default(); let speed = c.fall.max(0.0); let pos = if boat { c.body.origin() } else { t.p };
                sim.events.push(GameEvent::Vehicle(if boat { VehicleEvent::Splash { vehicle: c.id, pos, speed } } else { VehicleEvent::Land { vehicle: c.id, pos, speed, air: c.air, surface: t.surface } })); if !boat { self.crash(sim, &mut c, speed - 9.0) } } c.air = 0.0 } else { c.air += DT }
        if let Some(w) = worst { if w.vn > 2.0 && w.n.y < 0.75 && c.cool <= 0.0 { let surface = if vehicle_of(w.owner).is_some() { Surface::Metal } else { sim.surface_at(w.owner, w.p) }; sim.events.push(GameEvent::Vehicle(VehicleEvent::Impact { vehicle: c.id, pos: w.p, nrm: w.n, speed: w.vn, surface }));
                if vehicle_of(w.owner).is_some() { self.collide(sim, &mut c, &w, v0) } else { self.crash(sim, &mut c, w.vn) } c.cool = c.cool.max(0.12) }
            else if w.n.y >= 0.75 && c.body.up().y < 0.5 && c.cool <= 0.0 && w.vn > 9.0 { self.crash(sim, &mut c, w.vn - 8.0); c.cool = c.cool.max(0.3) } }
        self.ram(sim, &mut c);
        let a = (c.body.vel - v0) / DT; c.acc = damp3(c.acc, a.clamp_length_max(40.0), 9.0, DT); let (g, r) = gearbox(c.kind, c.gear, c.speed(), gas); if g != c.gear { if c.engine && g != 0 { sim.events.push(GameEvent::Vehicle(VehicleEvent::Shift { vehicle: c.id, gear: g, pos: c.middle() })) } c.gear = g }
        c.rpm = damp(c.rpm, if c.engine { r } else { 0.0 }, 12.0, DT); c.load = if !c.engine { 0.0 } else if gas != 0.0 { if gas * v < -0.4 { -1.0 } else { gas.abs() } } else { -0.35 * saturate(v.abs() / 8.0) };
        self.burn(sim, &mut c);
        // on its side or roof: hold jump to turn it over
        self.lying(sim, &mut c, boat);
        let still = c.body.vel.length_squared() < 0.006 && c.body.ang.length_squared() < 0.006; c.rest = if still && c.fuse.is_none() && gas == 0.0 { c.rest + DT } else { 0.0 };
        if c.rest > REST && !c.occupied() && !c.engine { c.asleep = true; c.body.vel = Vec3::ZERO; c.body.ang = Vec3::ZERO; c.acc = Vec3::ZERO; let r = vec3(3.2, 2.5, 3.2); if self.changed.len() < 64 { self.changed.push((c.body.pos - r, c.body.pos + r)) } }
        self.carry(sim, &mut c); self.cars[i] = c;
    }
    /// Colliders follow the body.
    fn carry(&mut self, sim: &mut Sim, c: &mut Car) {
        let p = c.body.origin(); if p.distance_squared(c.prev.0) < 1e-10 && c.body.rot.dot(c.prev.1).abs() > 0.999_999_9 { return }
        let o = c.owner(); for k in c.cols.drain(..) { sim.phys.remove(k) } for s in &self.shapes[c.kind as usize] { c.cols.push(sim.phys.add(s, p, c.body.rot, 1.0, o)) }
    }
    /// The clocks of a vehicle on its side, on its roof or hung up, and what happens when they run out. Empty ones stay as they are.
    fn lying(&mut self, sim: &mut Sim, c: &mut Car, boat: bool) {
        let on = c.tyres.iter().filter(|t| t.on).count(); let touch = c.contact || on > 0; let v = c.body.vel.length(); let over = c.flipped(); let hung = !boat && !over && (on < 2 || on == 2 && c.body.up().y < 0.77) && v < 1.0 && touch; let inside = c.occupied() && !c.wreck();
        c.lean = if hung && inside { c.lean + DT } else { 0.0 };
        if over { c.stood = 0.0; if touch { c.lie += DT; c.still = if v < RIGHT_SLOW { c.still + DT } else { 0.0 } } }
        else { c.still = 0.0; if hung { c.stood = 0.0 } else if on > 1 || boat { c.stood += DT; if c.stood > 1.0 { c.lie = 0.0; c.tries = 0 } } }
        c.lift = if (over || c.lean >= RIGHT_HINT) && c.pedals.lift && v < RIGHT_SLOW { c.lift + DT } else { 0.0 };
        if c.seek.is_some() && !over && !hung { c.seek = None } let found = if c.seek.is_some() { self.seek(sim, c) } else if c.lift > RIGHT_KEY || inside && (over && (c.still >= RIGHT_STILL || c.lie >= RIGHT_ANY && touch) || c.lean >= RIGHT_LEAN) { self.turn_over(sim, c) } else { return };
        // nowhere: whoever is inside gets out and stands beside it
        if !found { self.stranded += 1; c.lie = RIGHT_ANY - 1.0; c.still = RIGHT_STILL - 1.0; c.lean = 0.0; for a in c.seats.into_iter().flatten() { self.leave(sim, c, a as usize, true); } }
    }
    /// Back on its wheels, tilted like the ground. Looks for a place at once and goes on in the next ticks if that takes longer. False: there is none.
    pub(crate) fn turn_over(&mut self, sim: &mut Sim, c: &mut Car) -> bool { if c.turning.is_some() || c.seek.is_some() { return true } c.lift = 0.0; c.wake(); c.seek = Some(Seek { stage: 0, k: Self::ring(c, 0), way: 0, ticks: 0 }); self.seek(sim, c) }
    /// Where the search begins: here, or farther off when it hangs on something or has just been turned and lies again. The later stages stay close by.
    fn ring(c: &Car, stage: u8) -> u8 { match (c.tries as usize + 2 * (c.lean > 0.0) as usize).min(if stage == 0 { 6 } else { 2 }) { 0 => 0, n => (n * 8 - 7) as u8 } }
    /// One tick of the search, always in the same order: nose the same way, here or up to 12 m away, by the short way round or the long one, low or lifted
    /// first; then rougher ground and other headings, close by first. The first place that is free, and the way there with it, is taken.
    fn seek(&mut self, sim: &mut Sim, c: &mut Car) -> bool {
        let Some(mut at) = c.seek else { return true }; at.ticks += 1; let mut looks = 0;
        while looks < LOOKS { let Some(&(clean, off)) = STAGES.get(at.stage as usize) else { c.seek = None; return false }; if at.k > if off == 0.0 { 88 } else { 16 } { at.stage += 1; at.k = Self::ring(c, at.stage); at.way = 0; continue }
            let Some((b, v)) = self.upright_at(sim, c, at.k as usize, clean, off, &mut looks) else { at.k += 1; at.way = 0; continue };
            let turning = (0.0, c.body.pos, c.body.rot, b.pos, b.rot); let me = c.owner(); let s = c.spec(); sim.phys.gather(c.body.pos.min(b.pos) - 5.0, c.body.pos.max(b.pos) + 5.0, &mut self.near); self.near.retain(|n| n.owner != me); looks += 4;
            // farther takes a little longer
            let time = (b.pos.distance(c.body.pos) * 0.16).clamp(RIGHT_TIME, 1.1);
            while let Some(&(far, arc, first)) = WAYS.get(at.way as usize) { if looks >= LOOKS { break } at.way += 1; let swing = Swing { v, far, arc, first, time };
                // every tick of the turn, the likely collisions first
                if [24, 12, 36, 6, 18, 30, 42].into_iter().chain((1..48).filter(|t| t % 6 != 0)).all(|t| { looks += 1; let mut b = b; (b.pos, b.rot) = arc_at(&turning, &swing, t as f32 / 48.0); !buried(s, &b, &self.near) && sunk(s, &b, &sim.phys.hf) <= 0.0 }) {
                    c.seek = None; c.turning = Some(turning); c.swing = swing; c.lean = 0.0; c.still = 0.0; c.tries = c.tries.saturating_add(1); c.wake(); sim.events.push(GameEvent::Vehicle(VehicleEvent::Recover { vehicle: c.id, pos: c.body.pos })); return true } }
            if at.way as usize >= WAYS.len() { at.k += 1; at.way = 0 } }
        if at.ticks >= SEEK { c.seek = None; return false } c.seek = Some(at); true
    }
    /// The vehicle upright at place `k`, and the way it still moves on during the turn, if it is free there.
    fn upright_at(&mut self, sim: &Sim, c: &Car, k: usize, clean: bool, off: f32, looks: &mut u32) -> Option<(Body, Vec3)> {
        let s = c.spec(); let me = c.owner(); let boat = s.wheels.is_empty(); let mid = c.body.pos; let yaw = c.body.yaw(); let v = vec3(c.body.vel.x, 0.0, c.body.vel.z); let v = if clean && v.length() > 1.0 { v.clamp_length_max(14.0) } else { Vec3::ZERO }; *looks += 2;
        let away = if k == 0 { if boat { to_water(sim, mid).map_or(Vec3::ZERO, |d| d * 2.2) } else { v * (RIGHT_TIME * 0.4) } } else { let k = k - 1; yaw_dir(yaw + std::f32::consts::FRAC_PI_2 + (k % 8) as f32 * std::f32::consts::FRAC_PI_4) * *RINGS.get(k / 8)? }; let at = mid + away; if at.x.abs().max(at.z.abs()) > EDGE || k > 0 && !sim.phys.line_clear(mid, at + Vec3::Y * 0.3, |o| o == me) { return None }
        // the ground under the four corners
        *looks += 4; let q = Quat::from_rotation_y(yaw + off); let half = vec2(s.size.x * 0.4, s.size.z * 0.36); let h = [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(|(x, z)| { let p = at + q * vec3(half.x * x, 0.0, half.y * z); let g = sim.phys.ground(p.x, p.z); sim.phys.raycast(vec3(p.x, (mid.y + 1.2).max(g + 0.1), p.z), Vec3::NEG_Y, 6.0, |o| o == me).map_or(g, |h| h.pos.y).max(g) });
        let here = sim.phys.ground(mid.x, mid.z).max(mid.y - 2.5); let (lo, hi) = h.iter().fold((f32::MAX, f32::MIN), |a, h| (a.0.min(*h), a.1.max(*h))); let mut y = h.iter().sum::<f32>() * 0.25; if clean && k > 0 && ((y - here).abs() > 2.0 || hi - lo > 1.8) { return None }
        let deep = sim.water_level(at.x, at.z); if boat { if let Some(l) = deep { y = y.max(l - DRAUGHT) } } else if clean && k > 0 && deep.is_some_and(|l| l - y > s.wade.0) { return None }
        let slope = vec2((h[1] + h[3] - h[0] - h[2]) / (4.0 * half.x), (h[2] + h[3] - h[0] - h[1]) / (4.0 * half.y)); let slope = if boat { Vec2::ZERO } else { slope.clamp_length_max(RIGHT_TILT) }; let n = (q * vec3(-slope.x, 1.0, -slope.y)).normalize(); let rot = Quat::from_rotation_arc(Vec3::Y, n) * q; let mut b = c.body; b.rot = rot; b.vel = Vec3::ZERO; b.ang = Vec3::ZERO; let foot = vec3(at.x, y, at.z) + rot * s.com;
        *looks += 2; sim.phys.gather(foot - 4.0, foot + n * 2.4 + 4.0, &mut self.near); self.near.retain(|n| n.owner != me);
        // in a tight place a hand's breadth of overlap is all right, the vehicle is pushed out of that
        [0.08, 0.25, 0.5, 0.9, 1.5, 2.4].into_iter().take(if clean { 3 } else { 6 }).find_map(|up| { *looks += 1; b.pos = foot + n * up; touches(s, &b, &sim.phys.hf, &self.near, &mut self.touch); (self.touch.is_empty() || !clean && self.touch.iter().all(|t| t.depth <= 0.08)).then_some((b, v)) })
    }
    /// People where a turning vehicle is or will stand step aside. It hurts nobody.
    fn make_room(&self, sim: &mut Sim, c: &Car) {
        let s = c.spec(); let half = s.size * 0.5 + vec3(0.75, 0.2, 0.6); let end = c.turning.map_or((c.body.pos, c.body.rot), |t| (t.3, t.4));
        for (i, a) in sim.actors.iter_mut().enumerate() { if !a.alive || a.mv.mode != MoveMode::Ground || self.riders.get(i).is_some_and(|r| r.car.is_some()) || a.mv.pos.distance_squared(end.0) > 64.0 { continue }
            for (p, q) in [end, (c.body.pos, c.body.rot)] { let m = p + q * (s.mid - s.com); if ![0.2, 0.9, 1.6].iter().any(|y| (q.inverse() * (a.mv.pos + Vec3::Y * *y - m)).abs().cmple(half).all()) { continue }
                // out over the nearer long side, straight away from the vehicle
                let x = q * Vec3::X; let x = vec3(x.x, 0.0, x.z).normalize_or(Vec3::X); let d = a.mv.pos - m; let out = x * if d.dot(x) < 0.0 { -1.0 } else { 1.0 }; let v = a.mv.vel; let k = v.dot(out); if k < 3.6 { let h = vec3(v.x, 0.0, v.z); let to = (h + out * (3.6 - k)).clamp_length_max(h.length().max(3.6)); a.mv.vel = to + Vec3::Y * v.y } break } }
    }
    fn snap(&mut self, sim: &Sim) {
        self.snapshots.clear();
        for c in &self.cars { let s = c.spec(); let b = &c.body; let mut w = [WheelSnapshot::default(); 4];
            if s.wheels.is_empty() { let l = c.level.unwrap_or(-1e3); for (i, q) in [vec3(-0.45, 0.06, -1.75), vec3(0.45, 0.06, -1.75), vec3(0.0, 0.0, 2.3), SCREW].iter().enumerate() { let p = b.at(*q); let on = p.y < l; w[i] = WheelSnapshot { contact: if on { vec3(p.x, l, p.z) } else { p }, nrm: Vec3::Y, grounded: on, surface: on.then_some(Surface::Water), skid: 0.0, load: 1.0 } } }
            else { for (w, t) in w.iter_mut().zip(&c.tyres) { *w = WheelSnapshot { contact: t.p, nrm: t.n, grounded: t.on, surface: t.on.then_some(t.surface), skid: if c.asleep { 0.0 } else { t.skid }, load: if t.on { t.load } else { 0.0 } } } }
            self.snapshots.push(VehicleSnapshot { id: c.id, kind: c.kind, pos: c.middle(), rot: b.rot, vel: b.vel, occupied: c.occupied(), driver: c.driver(), engine: c.engine, rpm: c.rpm, load: c.load, gear: c.gear, wheels: w, airborne: c.air > 0.05, brake: c.driver().is_some() && (c.pedals.hand || c.pedals.gas * c.speed() < -0.4), horn: c.pedals.horn,
                lights: c.driver().is_some() && sim.storm.active && vec2(b.pos.x, b.pos.z).distance(sim.storm.center) > sim.storm.radius, wade: c.wade, plane: c.plane, health: saturate(c.health / s.health), fuel: c.fuel, stage: c.stage, fuse: c.fuse, exhaust: b.at(s.exhaust), bonnet: b.at(s.bonnet) }) }
    }
    /// Vehicle `i` between the last two ticks, `alpha` 0..1.
    pub fn look(&self, i: usize, alpha: f32) -> Option<Look> {
        let c = self.cars.get(i)?; let (pos, rot) = c.between(alpha); let s = c.spec(); let lift = |k: usize| if s.wheels.is_empty() { 0.0 } else { c.tyres[k].x.min(s.bump + s.droop) - s.droop }; let snap = self.snapshots.get(i); let tau = std::f32::consts::TAU;
        let mut open = c.shut.map(swing); for a in c.seats.iter().flatten() { if let Some(r) = self.riders.get(*a as usize) { if let Some(d) = door(s, r.seat as usize) { open[d] = open[d].max(swing(r.enter)) } } }
        // wheels are drawn a part of a tick behind, like the body
        let spin = |k: usize| (c.tyres[k].angle - c.tyres[k].spin * DT * (1.0 - alpha)) % tau;
        Some(Look { id: c.id, kind: c.kind, pos, rot, paint: c.paint, pose: models::Pose { steer: lerp(c.prev_steer, c.steer, alpha), lift: [lift(0), lift(1), lift(2), lift(3)], spin: [spin(0), spin(1), spin(2), spin(3)], doors: [open[0], open[1]], tail: open[2], screw: c.screw % tau, stage: c.stage, lights: snap.is_some_and(|s| s.lights), brake: snap.is_some_and(|s| s.brake) } })
    }
    /// Hash of all gameplay state, for determinism tests.
    pub fn hash(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64; let mut u = |x: u64| { h = (h ^ x).wrapping_mul(0x0000_0100_0000_01B3); h ^= h >> 31 };
        for c in &self.cars { let b = &c.body; for v in [b.pos, b.vel, b.ang, b.rot.xyz()] { for a in v.to_array() { u(a.to_bits() as u64) } } u(c.health.to_bits() as u64 | (c.fuel.to_bits() as u64) << 32); u(c.stage as u64 | (c.asleep as u64) << 8); for s in c.seats { u(s.map_or(0, |a| a as u64 + 1)) } } h
    }
}
impl Car { /// model origin and attitude between the last two ticks
    pub fn between(&self, alpha: f32) -> (Vec3, Quat) { (self.prev.0.lerp(self.body.origin(), alpha), self.prev.1.slerp(self.body.rot, alpha)) } }

/// Which opening a seat is climbed through: left door, right door, tailgate.
pub(crate) fn door(s: &Spec, seat: usize) -> Option<usize> { s.seats.get(seat).map(|q| if q.side < 0.0 { 0 } else if q.side > 0.0 { 1 } else { 2 }) }
/// A door over the time of one climb: open by a third, shut at the end.
fn swing(t: f32) -> f32 { smoothstep(0.0, 0.35, t) * (1.0 - smoothstep(0.55, 1.0, t)) }
/// Where a turning vehicle is at `t` 0..1. It starts slowly and heavily, keeps the way it had, and comes round by the short way or the long one.
fn arc_at(turning: &(f32, Vec3, Quat, Vec3, Quat), w: &Swing, t: f32) -> (Vec3, Quat) {
    let &(_, p0, q0, p1, q1) = turning; let t = t.clamp(0.0, 1.0); let slow = |t: f32| smoothstep(0.0, 1.0, t.clamp(0.0, 1.0).powf(1.35)); let k = slow(t); let (go, round) = match w.first { First::Both => (k, k), First::Slide => (slow(t / 0.55), slow((t - 0.4) / 0.6)), First::Turn => (slow((t - 0.45) / 0.55), slow(t / 0.6)) };
    let d = (q1.inverse() * q0).normalize(); let (a, r) = if d.w < 0.0 { -d } else { d }.to_axis_angle(); let r = if w.far { r - std::f32::consts::TAU } else { r };
    (p0.lerp(p1, go) + w.v * (w.time * t * (1.0 - t) * (1.0 - t)) + Vec3::Y * ((k * std::f32::consts::PI).sin() * w.arc), (q1 * Quat::from_axis_angle(a, r * (1.0 - round))).normalize())
}
/// One tick of turning over. At the end it drops the last hand's breadth onto its springs.
fn turn(c: &mut Car) {
    let Some(mut w) = c.turning else { return }; w.0 += DT / c.swing.time.max(RIGHT_TIME); (c.body.pos, c.body.rot) = arc_at(&w, &c.swing, w.0); c.body.vel = Vec3::ZERO; c.body.ang = Vec3::ZERO; c.rest = 0.0; c.air = 0.0; c.fall = 0.0;
    c.turning = (w.0 < 1.0).then_some(w) }
/// Direction of the nearest water deep enough to float in, within 30 m.
fn to_water(sim: &Sim, p: Vec3) -> Option<Vec3> { for r in [3.0, 6.0, 10.0, 15.0, 22.0, 30.0] { for k in 0..16 { let d = yaw_dir(k as f32 * std::f32::consts::TAU / 16.0); let q = p + d * r; if sim.water_level(q.x, q.z).is_some_and(|l| l - sim.phys.ground(q.x, q.z) > 0.35) { return Some(d) } } } None }
/// The engine runs while somebody is at the wheel, if it can.
pub(crate) fn start(sim: &mut Sim, c: &mut Car) { if !c.engine && !c.flooded && c.fuel > 0.0 && !c.wreck() { c.engine = true; c.wake(); sim.events.push(GameEvent::Vehicle(VehicleEvent::EngineStart { vehicle: c.id, pos: c.middle() })) } }
pub(crate) fn stop(sim: &mut Sim, c: &mut Car) { if c.engine { c.engine = false; sim.events.push(GameEvent::Vehicle(VehicleEvent::EngineStop { vehicle: c.id, pos: c.middle() })) } }
fn stall(sim: &mut Sim, c: &mut Car) { if c.engine { c.engine = false; sim.events.push(GameEvent::Vehicle(VehicleEvent::EngineStall { vehicle: c.id, pos: c.body.at(c.spec().bonnet) })) } }
fn burn_fuel(sim: &mut Sim, c: &mut Car) { if !c.engine { return } if c.pedals.gas != 0.0 { c.fuel = (c.fuel - c.pedals.gas.abs() * DT / c.spec().tank).max(0.0) } if c.fuel <= 0.0 { stall(sim, c) } }
/// Depth over the ground, the splash of driving in, and the engine that drowns.
fn water(sim: &mut Sim, c: &mut Car) {
    let was = c.wade; let o = c.body.origin(); c.wade = c.level.map_or(0.0, |l| (l - o.y).clamp(0.0, 9.0)); let s = c.spec(); let sp = c.body.vel.length();
    if was < 0.1 && c.wade >= 0.1 && sp > 4.0 { sim.events.push(GameEvent::Vehicle(VehicleEvent::Splash { vehicle: c.id, pos: vec3(o.x, c.level.unwrap_or(o.y), o.z), speed: sp })) }
    if c.wade > s.wade.1 { c.wet += DT; if c.wet > 0.4 && !c.flooded { c.flooded = true; stall(sim, c) } } else if c.wade < s.wade.0 { c.wet = 0.0; if c.flooded { c.flooded = false; if c.driver().is_some() { start(sim, c) } } }
}
