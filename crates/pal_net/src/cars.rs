//! Vehicles over the line: how one is packed, what happens to it, and the client's memory of where each one was.
//! What the numbers mean is said in `pal_vehicle::wire`, which also puts them into the client's copy.
use crate::fields::*;
use glam::*;
use pal_core::{VehicleEvent as V, *};
use pal_sim::Sim;
use pal_vehicle::{fly::{Mode, Trick}, wire::{Seen, MOST}, Vehicles};
use std::{collections::VecDeque, f32::consts::PI};

const MODES: [Mode; 4] = [Mode::Ground, Mode::Air, Mode::Float, Mode::Sunk];
const TRICKS: [Trick; 4] = [Trick::None, Trick::Loop, Trick::Roll(-1), Trick::Roll(1)];
/// Without news it goes on for this many ticks, then stops.
const COAST: f64 = 6.0;
/// After a longer silence than this it has been standing still, ticks: only what changes is sent, and far ones come every 20.
const SILENT: u32 = 24;

/// Finer than people: 3 mm, so that a slowly rolling car does not tremble.
fn place(c: &mut Cx, p: &mut Vec3) {
    c.q(&mut p.x, -1638.4, 1638.4, 20);
    c.q(&mut p.y, -100.0, 924.0, 18);
    c.q(&mut p.z, -1638.4, 1638.4, 20);
}

fn turn(c: &mut Cx, q: &mut Quat) {
    let mut v = Vec4::from(*q) * if q.w < 0.0 { -1.0 } else { 1.0 };
    for k in 0..4 { c.q(&mut v[k], -1.0, 1.0, 14) }
    if matches!(c, Cx::Get(..)) {
        let r = Quat::from_vec4(v);
        *q = if r.length_squared() > 0.1 { r.normalize() } else { Quat::IDENTITY };
    }
}

impl Fields for Seen {
    fn visit(&mut self, c: &mut Cx) {
        c.b(&mut self.there);
        place(c, &mut self.pos);
        turn(c, &mut self.rot);
        c.vel(&mut self.vel);
        c.q(&mut self.steer, -1.0, 1.0, 8);
        c.q(&mut self.rpm, 0.0, 1.27, 7);
        c.q(&mut self.load, -1.0, 1.0, 6);
        let mut gear = (self.gear + 8) as u8;
        c.u8(&mut gear, 4);
        self.gear = gear as i8 - 8;
        for b in [&mut self.engine, &mut self.brake, &mut self.hand, &mut self.horn, &mut self.airborne, &mut self.flooded, &mut self.turning, &mut self.helpless, &mut self.aground] { c.b(b) }
        c.e(&mut self.kind, &VehicleKind::ALL, 2);
        c.u8(&mut self.paint, 8);
        for s in &mut self.seats { c.someone(s) }
        c.q(&mut self.health, 0.0, 1.0, 8);
        c.q(&mut self.fuel, 0.0, 1.0, 7);
        c.u8(&mut self.stage, 3);
        let mut burns = self.fuse.is_some();
        c.b(&mut burns);
        let mut secs = self.fuse.unwrap_or(0.0);
        c.q(&mut secs, 0.0, 15.9375, 8);
        self.fuse = burns.then_some(secs);
        c.e(&mut self.mode, &MODES, 2);
        c.e(&mut self.trick, &TRICKS, 2);
        c.q(&mut self.course, -PI, PI, 10);
        c.u8(&mut self.keep, 5);
        c.u8(&mut self.radio, 2);
        c.q(&mut self.throttle, 0.0, 1.0, 6);
        c.q(&mut self.heat, 0.0, 1.0, 6);
        c.q(&mut self.gun_spin, 0.0, 1.0, 5);
        c.q(&mut self.gun_heat, 0.0, 1.0, 6);
        for b in [&mut self.hot, &mut self.trigger, &mut self.gun_hot] { c.b(b) }
    }
}

const P: Vec3 = Vec3::ZERO;
const S: Surface = Surface::Grass;
/// As in event.rs: the place in this list is the number on the wire. Append only.
pub(crate) static EVENTS: [GameEvent; 21] = {
    use GameEvent::Vehicle as E;
    [
        E(V::Enter { vehicle: 0, actor: 0, seat: 0, pos: P }), E(V::Exit { vehicle: 0, actor: 0, pos: P }), E(V::SeatChange { vehicle: 0, actor: 0, seat: 0 }),
        E(V::EngineStart { vehicle: 0, pos: P }), E(V::EngineStop { vehicle: 0, pos: P }), E(V::EngineStall { vehicle: 0, pos: P }),
        E(V::Shift { vehicle: 0, gear: 0, pos: P }), E(V::Horn { vehicle: 0, on: false, pos: P }),
        E(V::Impact { vehicle: 0, pos: P, nrm: P, speed: 0.0, surface: S }), E(V::Smash { vehicle: 0, pos: P, dir: P, speed: 0.0, surface: S }),
        E(V::Land { vehicle: 0, pos: P, speed: 0.0, air: 0.0, surface: S }), E(V::Splash { vehicle: 0, pos: P, speed: 0.0 }),
        E(V::Ram { vehicle: 0, actor: 0, by: None, pos: P, dir: P, speed: 0.0 }), E(V::Condition { vehicle: 0, stage: 0, pos: P }),
        E(V::FireWarning { vehicle: 0, secs: 0.0, pos: P }), E(V::WreckBlast { vehicle: 0, kind: VehicleKind::Truck, pos: P }),
        E(V::Recover { vehicle: 0, pos: P }), E(V::Refuelled { vehicle: 0, fuel: 0.0, pos: P }), E(V::LiftOff { vehicle: 0, pos: P, speed: 0.0 }),
        E(V::GunSpin { vehicle: 0, on: false, pos: P }), E(V::Gun { vehicle: 0, actor: 0, left: false, muzzle: P, to: P }),
    ]
};

pub(crate) fn event(e: &mut V, c: &mut Cx, surface: fn(&mut Cx, &mut Surface)) {
    let id = |c: &mut Cx, v: &mut u32| c.u(v, 8);
    let speed = |c: &mut Cx, v: &mut f32| c.q(v, 0.0, 80.0, 10);
    match e {
        V::Enter { vehicle, actor, seat, pos } => { id(c, vehicle); c.actor(actor); c.u8(seat, 2); c.pos(pos) }
        V::Exit { vehicle, actor, pos } => { id(c, vehicle); c.actor(actor); c.pos(pos) }
        V::SeatChange { vehicle, actor, seat } => { id(c, vehicle); c.actor(actor); c.u8(seat, 2) }
        V::EngineStart { vehicle, pos } | V::EngineStop { vehicle, pos } | V::EngineStall { vehicle, pos } | V::Recover { vehicle, pos } => { id(c, vehicle); c.pos(pos) }
        V::Shift { vehicle, gear, pos } => { id(c, vehicle); let mut g = (*gear + 8) as u8; c.u8(&mut g, 4); *gear = g as i8 - 8; c.pos(pos) }
        V::Horn { vehicle, on, pos } | V::GunSpin { vehicle, on, pos } => { id(c, vehicle); c.b(on); c.pos(pos) }
        V::Impact { vehicle, pos, nrm, speed: v, surface: s } => { id(c, vehicle); c.pos(pos); c.dir(nrm); speed(c, v); surface(c, s) }
        V::Smash { vehicle, pos, dir, speed: v, surface: s } => { id(c, vehicle); c.pos(pos); c.dir(dir); speed(c, v); surface(c, s) }
        V::Land { vehicle, pos, speed: v, air, surface: s } => { id(c, vehicle); c.pos(pos); speed(c, v); c.q(air, 0.0, 10.0, 7); surface(c, s) }
        V::Splash { vehicle, pos, speed: v } | V::LiftOff { vehicle, pos, speed: v } => { id(c, vehicle); c.pos(pos); speed(c, v) }
        V::Ram { vehicle, actor, by, pos, dir, speed: v } => { id(c, vehicle); c.actor(actor); c.someone(by); c.pos(pos); c.dir(dir); speed(c, v) }
        V::Condition { vehicle, stage, pos } => { id(c, vehicle); c.u8(stage, 3); c.pos(pos) }
        V::FireWarning { vehicle, secs, pos } => { id(c, vehicle); c.q(secs, 0.0, 15.9375, 8); c.pos(pos) }
        V::WreckBlast { vehicle, kind, pos } => { id(c, vehicle); c.e(kind, &VehicleKind::ALL, 2); c.pos(pos) }
        V::Refuelled { vehicle, fuel, pos } => { id(c, vehicle); c.q(fuel, 0.0, 1.0, 7); c.pos(pos) }
        V::Gun { vehicle, actor, left, muzzle, to } => { id(c, vehicle); c.actor(actor); c.b(left); c.pos(muzzle); c.pos(to) }
    }
}

/// Where it is heard or seen, and from how far.
pub(crate) fn reach(e: &V) -> Option<(Vec3, f32)> {
    Some(match e {
        V::SeatChange { .. } => return None,
        V::Enter { pos, .. } | V::Exit { pos, .. } | V::Shift { pos, .. } | V::Refuelled { pos, .. } | V::Splash { pos, .. } | V::Recover { pos, .. } => (*pos, 90.0),
        V::EngineStart { pos, .. } | V::EngineStop { pos, .. } | V::EngineStall { pos, .. } | V::Land { pos, .. } => (*pos, 120.0),
        V::Horn { pos, .. } | V::Impact { pos, .. } | V::Smash { pos, .. } | V::Ram { pos, .. } | V::Condition { pos, .. } | V::FireWarning { pos, .. } | V::LiftOff { pos, .. } => (*pos, 200.0),
        V::GunSpin { pos, .. } => (*pos, 250.0),
        V::Gun { to, .. } => (*to, 350.0),
        V::WreckBlast { pos, .. } => (*pos, 500.0),
    })
}

/// What the client has been told of every vehicle.
#[derive(Default)]
pub(crate) struct Tracks(Vec<VecDeque<(u32, Seen)>>);

impl Tracks {
    pub fn news(&mut self, id: u32, tick: u32, s: Seen) {
        if id as usize >= MOST { return }
        if self.0.len() <= id as usize { self.0.resize_with(id as usize + 1, VecDeque::new) }
        let t = &mut self.0[id as usize];
        if let Some((_, was)) = t.back().copied().filter(|b| tick.saturating_sub(b.0) > SILENT) {
            // it stood until just now: it does not creep there over the whole silence
            t.push_back((tick - 2, was));
        }
        t.push_back((tick, s));
        if t.len() > 24 { t.pop_front(); }
    }

    /// Every vehicle and its crew into the copy, as of `view`.
    pub fn show(&mut self, sim: &mut Sim, cars: &mut Vehicles, view: f64) {
        for (i, t) in self.0.iter_mut().enumerate() {
            while t.len() > 1 && t[1].0 as f64 <= view { t.pop_front(); }
            let Some(&(from, a)) = t.front() else { continue };
            let now = match t.get(1) {
                Some(&(to, b)) if view >= from as f64 => Seen::mix(&a, &b, ((view - from as f64) / (to - from).max(1) as f64) as f32),
                Some(_) => a,
                None => {
                    let over = (view - from as f64).clamp(0.0, COAST) as f32;
                    Seen { pos: a.pos + a.vel * over * pal_sim::DT, ..a }
                }
            };
            cars.tell(sim, i, &now);
        }
        cars.crew(sim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vehicle_survives_the_line() {
        let s = Seen {
            there: true, kind: VehicleKind::Plane, paint: 77, pos: vec3(-812.3, 63.25, 401.7), rot: Quat::from_euler(EulerRot::YXZ, 2.6, 0.4, -1.1), vel: vec3(31.0, -4.0, 12.0),
            seats: [Some(4), None, Some(0), None], gear: -1, fuse: Some(3.5), trick: Trick::Roll(-1), mode: Mode::Air, throttle: 0.5, ..Default::default()
        };
        // told to player 4: he is 0 at home, and whoever is 0 on the server is 4 there
        let r = Seen::unpack_for(&s.pack(), 4);
        assert_eq!((r.there, r.kind, r.paint, r.gear, r.trick, r.mode), (true, VehicleKind::Plane, 77, -1, Trick::Roll(-1), Mode::Air));
        assert_eq!(r.seats, [Some(0), None, Some(4), None]);
        assert!(r.pos.distance(s.pos) < 0.005 && r.rot.dot(s.rot).abs() > 0.99999 && r.vel.distance(s.vel) < 0.1);
        assert!(r.fuse.is_some_and(|f| (f - 3.5).abs() < 0.05));
    }
}
