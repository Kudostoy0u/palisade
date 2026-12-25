//! A vehicle as it is told to other computers (docs/ONLINE.md 14).
//!
//! The server runs `before` and `after` as in a match offline and reads `Vehicles::seen`. A client never does: it starts with
//! an empty list, sets every vehicle with `tell` to what is being shown in this tick, and calls `crew` once afterwards. Doors,
//! wheels, sway and the view from the seat follow from that here, so they need not be sent.
use crate::{drive::{Body, Tyre}, fly, seats::Rider, tune::spec, world::*};
use pal_core::{math::*, phys::Owner, *};
use pal_sim::*;

/// More vehicles than a match ever has; a higher number is damage, not a vehicle.
pub const MOST: usize = 256;
/// Farther than this between two ticks it has been put somewhere else, metres.
const PUT: f32 = 8.0;
/// Where one waits that nobody has told us about, or that is too far away to be told about.
const NOWHERE: Vec3 = vec3(0.0, -1000.0, 0.0);

/// One vehicle as others may know it. `there` = false: too far away, or never heard of.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seen {
    pub there: bool,
    pub kind: VehicleKind,
    pub paint: u8,
    /// Centre of mass; for a plane the model origin, like `fly::Air::pos`.
    pub pos: Vec3,
    pub rot: Quat,
    pub vel: Vec3,
    pub steer: f32,
    pub seats: [Option<ActorId>; MAX_SEATS],
    /// Shares of a whole one.
    pub health: f32,
    pub fuel: f32,
    pub stage: u8,
    /// Seconds to the blast.
    pub fuse: Option<f32>,
    pub engine: bool,
    pub gear: i8,
    pub rpm: f32,
    pub load: f32,
    /// Any brake, for the light; and the handbrake, which locks the rear wheels.
    pub brake: bool,
    pub hand: bool,
    pub horn: bool,
    pub airborne: bool,
    pub flooded: bool,
    /// Being turned over, and lying or hanging so that it has to be.
    pub turning: bool,
    pub helpless: bool,
    /// A boat ashore: she lies on her bilge.
    pub aground: bool,
    /// Station of the radio, 0 = off.
    pub radio: u8,
    /// Planes only.
    pub mode: fly::Mode,
    pub trick: fly::Trick,
    /// What the pilot's view needs in a loop and just after it: his heading, and ticks until the view is his own again.
    pub course: f32,
    pub keep: u8,
    pub throttle: f32,
    pub heat: f32,
    pub hot: bool,
    pub trigger: bool,
    pub gun_spin: f32,
    pub gun_heat: f32,
    pub gun_hot: bool,
}

impl Seen {
    /// Between two moments. What is not a number comes from the earlier one until the later one is reached.
    pub fn mix(a: &Seen, b: &Seen, k: f32) -> Seen {
        if !a.there || !b.there || a.pos.distance_squared(b.pos) > 400.0 {
            return if k >= 0.5 { *b } else { *a };
        }
        let whole = if k >= 1.0 { b } else { a };
        Seen {
            pos: a.pos.lerp(b.pos, k),
            rot: a.rot.slerp(b.rot, k),
            vel: a.vel.lerp(b.vel, k),
            steer: lerp(a.steer, b.steer, k),
            rpm: lerp(a.rpm, b.rpm, k),
            load: lerp(a.load, b.load, k),
            throttle: lerp(a.throttle, b.throttle, k),
            gun_spin: lerp(a.gun_spin, b.gun_spin, k),
            course: b.course,
            keep: b.keep,
            ..*whole
        }
    }
}

/// The keys that are left to somebody seated when `Sim::step` or `Sim::predict` sees them: the rest went to the vehicle.
pub fn seated_keys(k: &mut InputFrame, pilot: bool) {
    if pilot {
        k.fire = false;
        k.fire_pressed = false;
        k.sprint = false;
        k.ads = false;
    }
    k.mv = Vec2::ZERO;
    k.jump = false;
    k.jump_pressed = false;
    k.use_held = false;
    k.use_pressed = false;
    k.crouch_pressed = false;
}

impl Vehicles {
    /// Vehicle `i` for others.
    pub fn seen(&self, i: usize) -> Option<Seen> {
        let c = self.cars.get(i)?;
        let snap = self.snapshots.get(i);
        let mut s = Seen {
            there: true,
            kind: c.kind,
            paint: c.paint,
            pos: c.body.pos,
            rot: c.body.rot,
            vel: c.body.vel,
            steer: c.steer,
            seats: c.seats,
            health: saturate(c.health / c.spec().health),
            fuel: c.fuel,
            stage: c.stage,
            fuse: c.fuse,
            engine: c.engine,
            gear: c.gear,
            rpm: c.rpm,
            load: c.load,
            brake: snap.is_some_and(|s| s.brake),
            hand: c.pedals.hand,
            horn: c.honk,
            airborne: c.air > 0.05,
            flooded: c.flooded,
            turning: c.turning.is_some(),
            helpless: c.helpless(),
            aground: c.aground,
            radio: c.radio,
            ..Default::default()
        };
        if let Some(w) = &c.wing {
            s.pos = w.pos;
            s.rot = w.rot;
            s.vel = w.vel;
            (s.mode, s.trick, s.throttle, s.heat, s.hot) = (w.mode, w.trick, w.throttle, w.heat, w.hot);
            (s.course, s.keep) = (w.course_yaw(), w.keep.min(31) as u8);
            (s.trigger, s.gun_spin, s.gun_heat, s.gun_hot) = (c.guns.want, c.guns.spin, c.guns.heat, c.guns.hot);
        }
        Some(s)
    }

    /// Client, once a tick for every vehicle it has heard of: this is how vehicle `i` looks now.
    pub fn tell(&mut self, sim: &mut Sim, i: usize, s: &Seen) {
        if i >= MOST {
            return;
        }
        while self.cars.len() <= i {
            let id = self.cars.len() as u32;
            self.cars.push(Car { id, away: true, ..Default::default() });
        }
        let mut c = std::mem::take(&mut self.cars[i]);
        if s.there { self.show(sim, &mut c, s) } else if !c.away { hide(sim, &mut c) }
        self.cars[i] = c;
    }

    fn show(&mut self, sim: &mut Sim, c: &mut Car, s: &Seen) {
        let was = (c.body.origin(), c.body.rot);
        let new = std::mem::take(&mut c.away) || c.kind != s.kind;
        if new {
            for k in c.cols.drain(..) { sim.phys.remove(k) }
            let id = c.id;
            *c = Car { id, kind: s.kind, body: Body::new(spec(s.kind), s.pos, s.rot), shut: [1.0; 3], ..Default::default() };
            c.wing = (s.kind == VehicleKind::Plane).then(|| fly::Air::parked(s.pos, 0.0));
        }
        let before = c.body.vel;
        c.body.rot = s.rot;
        c.body.vel = s.vel;
        c.body.pos = if c.wing.is_some() { s.pos + s.rot * c.spec().com } else { s.pos };
        let at = (c.body.origin(), c.body.rot);
        let put = new || at.0.distance_squared(was.0) > PUT * PUT;
        c.prev = if put { at } else { was };
        c.prev_steer = if put { s.steer } else { c.steer };
        c.acc = if put { Vec3::ZERO } else { damp3(c.acc, ((s.vel - before) / DT).clamp_length_max(40.0), 9.0, DT) };
        for k in 0..MAX_SEATS {
            if let (Some(_), None, Some(d)) = (c.seats[k], s.seats[k], door(c.spec(), k)) { c.shut[d] = 0.0 }
        }
        for t in &mut c.shut { *t = (*t + DT / 0.5).min(1.0) }
        (c.paint, c.steer, c.seats) = (s.paint, s.steer, s.seats);
        (c.health, c.fuel, c.stage, c.fuse) = (s.health * c.spec().health, s.fuel, s.stage, s.fuse);
        (c.engine, c.gear, c.rpm, c.load) = (s.engine, s.gear, s.rpm, s.load);
        c.braking = if s.brake { 1.0 } else { 0.0 };
        (c.pedals.hand, c.pedals.horn, c.honk, c.flooded) = (s.hand, s.horn, s.horn, s.flooded);
        c.air = if s.airborne { c.air + DT } else { 0.0 };
        c.turning = s.turning.then_some((0.5, c.body.pos, c.body.rot, c.body.pos, c.body.rot));
        (c.lie, c.lean) = if s.helpless { (RIGHT_HINT, RIGHT_HINT) } else { (0.0, 0.0) };
        (c.aground, c.radio) = (s.aground, s.radio);
        c.asleep = !s.engine && s.vel.length_squared() < 0.01;
        if let Some(w) = &mut c.wing {
            (w.pos, w.rot, w.vel, w.speed) = (s.pos, s.rot, s.vel, s.vel.dot(s.rot * Vec3::NEG_Z).max(0.0));
            (w.mode, w.trick, w.throttle, w.heat, w.hot) = (s.mode, s.trick, s.throttle, s.heat, s.hot);
            w.set_course(s.course);
            w.keep = s.keep as u16;
            (c.guns.want, c.guns.spin, c.guns.heat, c.guns.hot) = (s.trigger, s.gun_spin, s.gun_heat, s.gun_hot);
        }
        let still = !put && at.0.distance_squared(was.0) < 1e-8 && at.1.dot(was.1).abs() > 0.999_999;
        self.water_of(sim, c);
        if c.engine || !still { wheels(sim, c) }
        let sunk = c.wing.is_some_and(|w| w.mode == fly::Mode::Sunk || c.wreck());
        if sunk || !still || c.cols.is_empty() {
            for k in c.cols.drain(..) { sim.phys.remove(k) }
            if !sunk { c.cols = sim.phys.add_all(self.shapes_of(c.kind), at.0, at.1, 1.0, c.owner()) }
        }
    }

    /// What follows from where it is: depth, planing, and how far the screw has turned.
    fn water_of(&self, sim: &Sim, c: &mut Car) {
        c.level = sim.water_level(c.body.pos.x, c.body.pos.z);
        let origin = c.body.origin().y;
        let depth = c.level.map_or(0.0, |l| (l - origin).clamp(0.0, 9.0));
        if let Some(w) = &c.wing {
            c.screw += c.rpm * 62.0 * DT + if c.engine { 0.0 } else { w.speed * 0.25 * DT };
        } else if c.spec().wheels.is_empty() {
            c.plane = if depth > 0.0 { smoothstep(5.0, 13.0, c.speed()) } else { 0.0 };
            if c.engine { c.screw += (c.rpm * 40.0 + c.load * 20.0) * DT }
        } else {
            c.wade = depth;
        }
    }

    /// Client, after the last `tell` of a tick: whoever the match says is seated goes where his seat is.
    pub fn crew(&mut self, sim: &mut Sim) {
        let seated = |a: &Actor| a.alive && a.mv.mode == MoveMode::Vehicle;
        let old = std::mem::take(&mut self.riders);
        self.riders = vec![Rider::default(); old.len()];
        for c in self.cars.iter().filter(|c| !c.away) {
            for (seat, who) in c.seats.iter().enumerate() {
                let Some(i) = who.map(|w| w as usize).filter(|i| *i < old.len()) else { continue };
                if !sim.actors.get(i).is_some_and(seated) { continue }
                let was = old[i];
                let enter = if was.car == Some(c.id) && was.seat as usize == seat { (was.enter + DT / 0.6).min(1.0) } else if was.car == Some(c.id) { 1.0 } else { 0.0 };
                self.riders[i] = Rider { car: Some(c.id), seat: seat as u8, enter, can_fire: was.can_fire };
            }
        }
        for (a, r) in sim.actors.iter_mut().zip(&self.riders) {
            if r.car.is_none() { a.seat = None }
        }
        self.place(sim);
        for c in self.cars.iter_mut().filter(|c| !c.away) { c.ride(sim, self.waves) }
        self.snap(sim);
    }
}

/// Out of the world until something is heard of it again.
fn hide(sim: &mut Sim, c: &mut Car) {
    for k in c.cols.drain(..) { sim.phys.remove(k) }
    // a wreck stays one, or it would smoke afresh whenever somebody comes back to it
    let (id, kind, stage) = (c.id, c.kind, if c.wreck() { c.stage } else { 0 });
    let body = Body::new(spec(kind), NOWHERE, Quat::IDENTITY);
    *c = Car { id, kind, body, stage, away: true, prev: (body.origin(), body.rot), ..Default::default() };
}

/// The wheels stand on whatever is under them here.
fn wheels(sim: &Sim, c: &mut Car) {
    let (me, s, up) = (c.owner(), c.spec(), c.body.up());
    let ahead = c.speed();
    let aside = c.body.vel.dot(c.body.rot * Vec3::X).abs();
    let hit = |from: Vec3, far: f32| sim.phys.raycast(from, -up, far, |o| o == me);
    let on = |t: &mut Tyre, h: &phys::RayHit| {
        (t.on, t.p, t.n, t.owner, t.load) = (true, h.pos, h.nrm, h.owner, 1.0);
        t.surface = sim.surface_at(h.owner, h.pos);
        t.skid = saturate((aside - 1.2) / 4.0);
    };
    if let Some(w) = c.wing {
        for (t, sole) in c.tyres.iter_mut().zip(&fly::SOLES) {
            let p = w.at(*sole);
            match hit(p + up * 0.5, 0.9).filter(|_| w.mode == fly::Mode::Ground) {
                Some(h) => { on(t, &h); t.spin = ahead / 0.4 }
                None => { (t.on, t.p, t.n, t.owner, t.load, t.skid) = (false, p, Vec3::Y, Owner::Terrain, 0.0, 0.0); t.spin *= 0.99 }
            }
            t.angle += t.spin * DT;
        }
        return;
    }
    const OVER: f32 = 0.5;
    for (t, w) in c.tyres.iter_mut().zip(s.wheels) {
        let hub = c.body.at(w.hub);
        match hit(hub + up * OVER, OVER + s.droop + w.r) {
            Some(h) => { on(t, &h); t.x = (OVER + w.r + s.droop - h.t).clamp(0.0, s.bump + s.droop) }
            None => {
                t.x = (t.x - 2.5 * DT).max(0.0);
                (t.on, t.p, t.n, t.load, t.skid) = (false, hub + up * (t.x - s.droop - w.r), Vec3::Y, 0.0, 0.0);
            }
        }
        t.spin = if c.pedals.hand && !w.steer { 0.0 } else { ahead / w.r };
        t.angle += t.spin * DT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn halfway_is_halfway_and_a_leap_is_no_way() {
        let a = Seen { there: true, pos: vec3(0.0, 5.0, 0.0), rot: Quat::IDENTITY, ..Default::default() };
        let b = Seen { pos: vec3(2.0, 5.0, 0.0), stage: 2, ..a };
        let m = Seen::mix(&a, &b, 0.5);
        assert_eq!((m.pos.x, m.stage), (1.0, 0));
        let far = Seen { pos: vec3(300.0, 5.0, 0.0), ..a };
        assert_eq!(Seen::mix(&a, &far, 0.4).pos, a.pos);
        assert!(!Seen::mix(&a, &Seen::default(), 0.9).there);
    }
}
