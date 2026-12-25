//! The plane in the match: fly.rs and guns.rs say what it does, this file says what that means for the island, for others and for whoever sits in it.
use crate::{damage, fly::{num as f, *}, guns, world::*};
use pal_core::{math::*, phys::*, *};
use pal_sim::*;

/// It still answers, but weaker: smoking, burning, outside the safe ring.
const WORN: f32 = 0.85; const BURNING: f32 = 0.6; const SQUALL: f32 = 0.85;
/// Seconds an empty plane stands still before it sleeps.
const REST: f32 = 1.5;
/// Lift is gone this far below the Courier's way.
const CEILING: f32 = 180.0;

impl Vehicles {
    /// One tick of plane `i`.
    pub(crate) fn fly_run(&mut self, sim: &mut Sim, i: usize) {
        let mut c = std::mem::take(&mut self.cars[i]); let Some(mut a) = c.wing else { self.cars[i] = c; return }; let me = c.owner(); let was = a.mode;
        if c.wreck() { c.asleep=true; self.cars[i]=c; return }
        burn_fuel(sim, &mut c);
        // ---- what the world and its state do to it
        let q = a.pos; c.level = sim.water_level(q.x, q.z); let outside = sim.storm.active && vec2(q.x, q.z).distance(sim.storm.center) > sim.storm.radius;
        let power = if !c.engine || c.wreck() { 0.0 } else { (if c.fuse.is_some() { BURNING } else if c.stage >= 2 { WORN } else { 1.0 }) * if outside { SQUALL } else { 1.0 } };
        let ground = c.tyres[0].on.then(|| sim.surface_at(c.tyres[0].owner, c.tyres[0].p)).unwrap_or(Surface::Grass); let around = Around { level: c.level, ceiling: CEILING, power, gust: Vec3::ZERO, ground };
        let stick = if c.driver().is_none() { Stick::default() } else { c.stick };
        // ---- Resolve breakable obstacles during the swept flight step, before collision response.
        let mut near = std::mem::take(&mut self.near); let mut ev: Vec<Fly> = vec![]; let mut broken: Vec<(Owner, Vec3, f32, f32)> = vec![]; let ram = c.spec().ram; let v0 = a.vel;
        { let sim = &*sim; let mut gone = |h: &Hit| {
            if broken.iter().any(|b| b.0 == h.owner) { return true } if h.vn < 3.0 || sim.spares(c.driver(), h.owner) { return false } let hp = match h.owner {
                Owner::Piece(id) => sim.build.pieces.get(&id).map(|p| p.hp), Owner::Object(o) => match (sim.world.objects.get(o as usize).and_then(|w| w.harvest), sim.objects.get(o as usize)) { (Some(_), Some(s)) if s.alive => Some(s.hp), _ => None }, _ => None };
            let Some(hp) = hp else { return false }; let speed = h.vn.max(v0.length() * 0.72); if ram * speed * speed < hp { return false } broken.push((h.owner, h.p, speed, hp)); true };
          a.advance(&stick, &around, &sim.phys, Some(me), &mut near, &mut gone, &mut ev, c.paint == 255) }
        self.near = near;
        // ---- the body follows
        c.body.rot = a.rot; c.body.pos = a.at(c.spec().com); c.body.vel = a.vel; c.body.ang = a.turn - a.nose() * a.spin; c.acc = damp3(c.acc, ((a.vel - v0) / DT).clamp_length_max(40.0), 9.0, DT);
        let wheels = c.spec().wheels; let roll = a.speed; for (k, s) in SOLES.iter().enumerate() { let p = a.at(*s); let hit = if a.mode == Mode::Ground { sim.phys.raycast(p + Vec3::Y * 0.5, Vec3::NEG_Y, 0.9, |o| o == me) } else { None }; let t = &mut c.tyres[k];
            t.on = hit.is_some(); (t.p, t.n, t.owner) = hit.map_or((p, Vec3::Y, Owner::Terrain), |h| (h.pos, h.nrm, h.owner)); t.surface = hit.map_or(Surface::Grass, |h| sim.surface_at(h.owner, h.pos)); t.load = if t.on { 1.0 } else { 0.0 }; t.skid = if t.on && stick.pull && roll > 4.0 { 0.5 } else { 0.0 };
            t.spin = if t.on { roll / wheels.get(k).map_or(0.4, |w| w.r) } else { t.spin * 0.99 }; t.angle += t.spin * DT }
        c.wing = Some(a); c.steer = damp(c.steer, a.turn.y.clamp(-0.5, 0.5), 10.0, DT); c.cool -= DT; c.smash_cool -= DT; for r in &mut c.rammed { r.1 -= DT }
        let boost = stick.boost && !a.hot && a.throttle > 0.5; c.rpm = damp(c.rpm, if c.engine { 0.12 + 0.70 * a.throttle + if boost { 0.18 } else { 0.0 } } else { 0.0 }, 5.0, DT); c.load = if c.engine { a.throttle } else { 0.0 }; c.gear = i8::from(c.engine); c.screw += c.rpm * 62.0 * DT + if c.engine { 0.0 } else { a.speed * 0.25 * DT };
        c.wade = 0.0; c.air = if a.mode == Mode::Air { c.air + DT } else { 0.0 };
        // ---- what came of it
        for (o, p, v, hp) in broken { let blow = ram * v * v; let keep = (1.0 - 0.28 * hp / blow).max(0.0).sqrt(); let surface = sim.surface_at(o, p); sim.harm_solid(o, hp + 1.0, p); if let Some(w) = &mut c.wing { w.speed *= keep; w.vel *= keep; c.body.vel = w.vel; }
            sim.events.push(GameEvent::Vehicle(VehicleEvent::Smash { vehicle: c.id, pos: p, dir: a.nose(), speed: v, surface })); damage::hurt(sim, &mut c, damage::car(v * (1.0 - keep)) + 4.0, None) }
        for e in ev { match e {
            Fly::LiftOff => sim.events.push(GameEvent::Vehicle(VehicleEvent::LiftOff { vehicle: c.id, pos: a.pos, speed: a.speed })),
            Fly::Land { speed } | Fly::Hop { speed } => { sim.events.push(GameEvent::Vehicle(VehicleEvent::Land { vehicle: c.id, pos: a.pos, speed, air: 0.5, surface: ground })); if speed > f::SOFT { damage::hurt(sim, &mut c, (speed - f::SOFT).powi(2) * 4.0, None) } }
            Fly::Splash { speed } => { sim.events.push(GameEvent::Vehicle(VehicleEvent::Splash { vehicle: c.id, pos: a.pos, speed: speed.max(4.0) })); if speed > f::SOFT { self.crash(sim, &mut c, speed) } }
            Fly::Hit { p, n, speed, owner } => self.struck(sim, &mut c, p, n, speed, owner),
            Fly::Sunk => { for s in c.seats.into_iter().flatten() { self.leave(sim, &mut c, s as usize, true); } c.health = 0.0; c.fuse = None; c.stage = 4; stop(sim, &mut c); c.asleep = true; for k in c.cols.drain(..) { sim.phys.remove(k) } self.cars[i] = c; return }
            Fly::Stall => {} } }
        self.mow(sim, &mut c, &a); self.shoot(sim, &mut c, &a); self.burn(sim, &mut c);
        // After the blast, only cosmetic fragments are left. Preserve the slot for replication.
        if c.wreck() {
            for k in c.cols.drain(..) { sim.phys.remove(k) }
            c.asleep = true;
            c.body.vel = Vec3::ZERO;
            c.body.ang = Vec3::ZERO;
            c.rpm = 0.;
            a.speed = 0.;
            a.vel = Vec3::ZERO;
            c.wing = Some(a);
            self.cars[i] = c;
            return
        }
        let still = a.mode == Mode::Ground && a.speed == 0.0 && c.fuse.is_none() && !c.occupied(); c.rest = if still { c.rest + DT } else { 0.0 }; if c.rest > REST { c.asleep = true; c.body.vel = Vec3::ZERO; c.body.ang = Vec3::ZERO; c.acc = Vec3::ZERO; let r = vec3(5.2, 3.0, 5.2); if self.changed.len() < 64 { self.changed.push((a.pos - r, a.pos + r)) } }
        if was != a.mode && a.mode == Mode::Air { c.wake() }
        self.carry(sim, &mut c); self.cars[i] = c;
    }
    /// It ran into something that stands.
    fn struck(&mut self, sim: &mut Sim, c: &mut Car, p: Vec3, n: Vec3, v: f32, owner: Owner) {
        if v < 2.0 || c.cool > 0.0 { return } let other = vehicle_of(owner); let surface = if other.is_some() { Surface::Metal } else { sim.surface_at(owner, p) }; sim.events.push(GameEvent::Vehicle(VehicleEvent::Impact { vehicle: c.id, pos: p, nrm: n, speed: v, surface }));
        let by = c.driver(); if let Some(o) = other.and_then(|o| self.cars.get_mut(o as usize)) { damage::hurt(sim, o, damage::car(v * 0.7), by); o.wake() } else if matches!(owner, Owner::Piece(_) | Owner::Object(_)) && v > damage::SAFE && !sim.spares(by,owner) { sim.harm_solid(owner, c.spec().ram * v * v, p) }
        if owner == Owner::Terrain {
            self.crash(sim, c, v);
        } else {
            // A head-on strike into an unbreakable structure costs at most a quarter hull.
            damage::hurt(sim, c, (damage::car(v)*0.20).min(c.spec().health*0.25), None);
            c.cool = 0.65;
        }
        c.cool = c.cool.max(0.2);
    }
    /// People hit by body, wings or wheels: thrown aside, once per meeting.
    fn mow(&mut self, sim: &mut Sim, c: &mut Car, a: &Air) {
        let sp = a.vel.length(); if sp < 4.0 { return } let by = c.driver();
        for i in 0..sim.actors.len() { let o = &sim.actors[i]; if !o.alive || self.riders.get(i).is_some_and(|r| r.car.is_some()) || !matches!(o.mv.mode, MoveMode::Ground | MoveMode::Glide | MoveMode::Skydive) || o.mv.pos.distance_squared(a.pos) > 60.0 { continue }
            let feet = o.mv.pos; let Some(p) = [0.3, 0.95, 1.5].iter().map(|y| feet + Vec3::Y * *y).find(|p| BALLS.iter().any(|(b, r)| a.at(*b).distance_squared(*p) < (r + 0.33).powi(2))) else { continue }; let id = o.id; let v = (a.vel - o.mv.vel).length(); if v < 4.0 { continue }
            if let Some(x) = c.rammed.iter_mut().find(|x| x.0 == id && x.1 > 0.0) { x.1 = damage::MEETING; continue } if let Some(x) = c.rammed.iter_mut().min_by(|x, y| x.1.total_cmp(&y.1)) { *x = (id, damage::MEETING) }
            let dir = vec3(a.vel.x, 0.0, a.vel.z).normalize_or(a.nose()); let o = &mut sim.actors[i]; o.mv.vel = o.mv.vel.clamp_length_max(8.0); o.mv.knock(dir * v * 0.5 + Vec3::Y * 4.0);
            sim.events.push(GameEvent::Vehicle(VehicleEvent::Ram { vehicle: c.id, actor: id, by, pos: p, dir, speed: v })); let d = damage::hit(v); if d > 0.0 { sim.harm(id, by, d, p, None, false); } }
    }
    fn shoot(&mut self, sim: &mut Sim, c: &mut Car, a: &Air) {
        let pilot = c.driver().filter(|_| !c.wreck() && matches!(a.mode, Mode::Air | Mode::Ground)); let did = c.guns.tick(pilot.is_some() && !matches!(sim.phase, Phase::Lobby | Phase::Over)); if let Some(on) = did.wound { sim.events.push(GameEvent::Vehicle(VehicleEvent::GunSpin { vehicle: c.id, on, pos: a.at(vec3(0.0, 1.2, -1.8)) })) }
        if let Some(p) = pilot.filter(|_| a.mode == Mode::Air && (c.guns.spin > 0.0 || a.nose().y < -0.14)) { self.raids.push((p, a.pos, a.nose())) }
        let (Some(actor), Some(left)) = (pilot, did.shot) else { return }; let muzzle = a.at(guns::MUZZLES[usize::from(!left)]); let dir = guns::aim(a.at(vec3(0.0, 1.5, -2.0)), a.nose(), muzzle, c.guns.shots, c.id);
        let from = sim.prop_hits.len(); let to = sim.mounted_shot(actor, muzzle, dir, guns::num::RANGE, guns::num::DAMAGE);
        // the hits of this tick were read before the planes flew, and the next step clears the list: a vehicle takes this one at once
        for k in from..sim.prop_hits.len() { let h = sim.prop_hits[k]; if let Some(o) = vehicle_of(Owner::Prop(h.prop)).filter(|o| *o != c.id).and_then(|o| self.cars.get_mut(o as usize)) { damage::hurt(sim, o, h.dmg, h.by); o.wake() } }
        sim.events.push(GameEvent::Vehicle(VehicleEvent::Gun { vehicle: c.id, actor, left, muzzle, to }));
    }
    /// The flight of the plane somebody steers: for the camera, the view during a loop and the panel.
    pub fn pilot(&self, id: ActorId) -> Option<(&Car, &Air)> { let r = self.riders.get(id as usize)?; if r.seat != 0 { return None } let c = self.car(r.car?)?; Some((c, c.wing.as_ref()?)) }
}
