//! Getting in, out and across, and where the bodies are.
use crate::{drive::Body, world::*};
use pal_core::{interact::*, math::*, phys::*, *};
use pal_move::{HEIGHT, RADIUS, SWIM_DEPTH};
use pal_sim::*;

/// Hips above the root of a seated character, in its own space.
pub const HIP: Vec3 = vec3(0.0, 0.44, 0.0);
/// Nobody gets into a vehicle that is faster than this, m/s.
const BOARD: f32 = 7.0;
/// Whoever jumps out keeps at most this much of its speed.
const CARRY: f32 = 7.0;
/// Whoever leaves a plane higher than this falls freely and opens the glider; below it he drops.
const JUMP: f32 = 14.0;
/// Uses of one vehicle: `id = vehicle * 8 + USE_*`.
pub const USE_BOARD: u32 = 0; pub const USE_TURN: u32 = 7; pub const USE_PUSH: u32 = 6;
/// One push at a beached boat lasts this long, seconds.
const PUSH: f32 = 2.5;
/// Whoever wants out gets out. With no place to stand he waits this long for one, seconds; then the vehicle starts to right itself; and at last he is set down where it is least tight.
const OUT: (f32, f32) = (0.5, 1.5);

#[derive(Clone, Copy, Debug, Default)]
pub struct Rider { pub car: Option<VehicleId>, pub seat: u8, /// 0..1 through climbing in
    pub enter: f32, pub can_fire: bool }

impl Vehicles {
    /// Keys of somebody seated.
    pub(crate) fn seated(&mut self, sim: &mut Sim, i: usize, k: &mut InputFrame, run: bool) {
        let r = self.riders[i]; let Some(id) = r.car else { return }; if !run { k.use_pressed = false; k.crouch_pressed = false; return }
        if std::mem::take(&mut k.use_pressed) && r.enter > 0.25 && self.out[i] == 0.0 { self.out[i] = DT }
        if self.out[i] > 0.0 { let t = self.out[i]; self.out[i] += DT; let gone = self.with(id, |v, c| { let gone = v.leave(sim, c, i, t > OUT.1); if !gone && t > OUT.0 && c.flipped() && !c.wreck() { v.turn_over(sim, c); } gone });
            if gone == Some(true) || self.riders[i].car.is_none() { self.out[i] = -1.0; *k = InputFrame { yaw: k.yaw, pitch: k.pitch, ..Default::default() }; return } }
        if std::mem::take(&mut k.crouch_pressed) { self.shift(sim, i) }
        let seat = self.riders[i].seat; let Some(c) = self.cars.get_mut(id as usize) else { return };
        let mv = if k.mv.is_finite() { k.mv.clamp_length_max(1.0) } else { Vec2::ZERO }; if k.jump { c.pedals.lift = true }
        // keys give -1, 0, 1, but diagonals come normalised: both at once still mean full throttle and full lock
        if seat == 0 && c.wing.is_some() { let m = mv.x.abs().max(mv.y.abs()); let full = if m > 0.0 { mv.length() / m } else { 1.0 }; c.stick = crate::fly::Stick::of(&InputFrame { mv: (mv * full).clamp(Vec2::NEG_ONE, Vec2::ONE), ..*k }); c.guns.want = k.fire; c.pedals.gas = c.stick.gas; c.wake(); k.fire = false; k.fire_pressed = false; k.sprint = false; k.ads = false }
        else if seat == 0 { let m = mv.x.abs().max(mv.y.abs()); let full = if m > 0.0 { mv.length() / m } else { 1.0 }; c.pedals.gas = (mv.y * full).clamp(-1.0, 1.0); c.pedals.steer = (-mv.x * full).clamp(-1.0, 1.0); c.pedals.hand = k.jump && !c.flipped() && !c.helpless(); c.pedals.horn = k.fire;
            c.pedals.boost = k.sprint && matches!(c.kind, VehicleKind::Truck | VehicleKind::Buggy | VehicleKind::Skiff)
                && c.engine && c.pedals.gas > 0.5 && !c.pedals.hand && c.speed() >= 0.0
                && !c.flipped() && (if c.kind == VehicleKind::Skiff { c.level.is_some_and(|y| c.body.pos.y < y+0.9) } else { c.tyres.iter().any(|wheel| wheel.on) }); if c.pedals.gas != 0.0 { c.wake() }
            if k.fire != c.honk { c.honk = k.fire; sim.events.push(GameEvent::Vehicle(VehicleEvent::Horn { vehicle: id, on: k.fire, pos: c.middle() })) } }
        // reload is the radio for a player at the wheel of a car
        if RADIO && seat == 0 && matches!(c.kind, VehicleKind::Truck | VehicleKind::Buggy) && sim.actors.get(i).is_some_and(|a| !a.bot) && std::mem::take(&mut k.reload_pressed) { c.radio = (c.radio + 1) % (STATIONS + 1) }
        k.mv = Vec2::ZERO; k.jump = false; k.jump_pressed = false; k.use_held = false;
    }
    /// Work on one vehicle while the list stays usable.
    fn with<T>(&mut self, id: VehicleId, f: impl FnOnce(&mut Self, &mut Car) -> T) -> Option<T> { let mut c = std::mem::take(self.cars.get_mut(id as usize)?); let t = f(self, &mut c); self.cars[id as usize] = c; Some(t) }
    /// Next free seat of the same vehicle.
    fn shift(&mut self, sim: &mut Sim, i: usize) {
        let Rider { car: Some(id), seat, .. } = self.riders[i] else { return }; let Some(c) = self.cars.get_mut(id as usize) else { return }; let n = c.kind.seats();
        let Some(to) = (1..n).map(|k| (seat as usize + k) % n).find(|s| c.seats[*s].is_none()) else { return };
        let a = i as u32; c.seats[seat as usize] = None; c.seats[to] = Some(a); if seat == 0 { quiet(sim, c) } if to == 0 { start(sim, c) } self.riders[i] = Rider { car: Some(id), seat: to as u8, enter: 1.0, can_fire: false }; sim.events.push(GameEvent::Vehicle(VehicleEvent::SeatChange { vehicle: id, actor: a, seat: to as u8 }));
    }
    /// What somebody on foot could do with the nearest vehicle.
    pub(crate) fn offer(&mut self, sim: &mut Sim, i: usize) {
        let a = &sim.actors[i]; if !a.stands() || a.mv.mode != MoveMode::Ground { return } let claim = self.claim[i]; if !self.manual[i] && claim.is_none() { return } let m = a.center();
        let mut best: Option<(f32, UseOffer)> = None;
        for c in &self.cars { if c.wreck() || c.turning.is_some() || c.fuse.is_some() || c.body.pos.distance_squared(m) > 30.0 || c.body.vel.length() > BOARD { continue }
            // an opponent sits in it: no prompt. A bot that has claimed a seat gets a disabled offer instead, by which pal_ai gives a thing up at once
            let rival = self.rival(i as u32, c); if rival && self.manual[i] { continue }
            let pos = nearest(c, m); let d = pos.distance(m); if best.as_ref().is_some_and(|b| b.0 <= d) { continue }
            // beached and empty: from the bow she is pushed off, from the stern boarded
            let bow = (c.body.rot.inverse() * (m - c.middle())).z < 0.0; let push = c.aground && !c.occupied() && bow && claim.is_none() && crate::world::to_water(sim, c.body.pos).is_some();
            let o = self.describe(i as u32, c, pos, push); if !self.manual[i] && claim != Some(o.target.id) { continue }
            best = Some((d, o)) }
        if let Some((_, o)) = best { sim.offers.push((i as u32, o)) }
    }
    /// What this one could do with this vehicle now, and the words for it. `push`: she is a beached boat and he stands at her bow.
    fn describe(&self, who: ActorId, c: &Car, pos: Vec3, push: bool) -> UseOffer {
        let (what, verb, hold, enabled) = if self.rival(who, c) { (USE_BOARD, "Rival aboard", 0.0, false) } else if c.flipped() { (USE_TURN, "Turn over", 1.0, true) } else if push { (USE_PUSH, "Push off", 0.4, c.shoved <= 0.3) } else if c.seats[0].is_none() { (USE_BOARD, if c.wing.is_some() && c.paint == 255 { "Pilot helicopter" } else if c.wing.is_some() { "Fly" } else { "Drive" }, 0.0, true) } else if c.seats[..c.kind.seats()].iter().any(|s| s.is_none()) { (USE_BOARD, "Ride along", 0.0, true) } else { (USE_BOARD, "No free seat", 0.0, false) };
        UseOffer { target: UseTarget { owner: UseOwner::Vehicle, id: c.id * 8 + what }, pos, reach: 2.2, bias: 0.1, hold, title: c.kind.name(), verb, rarity: None, enabled }
    }
    /// The prompt for a use the server has offered: `id` as in `UseTarget`, `from` = the middle of the player.
    pub fn prompt(&self, who: ActorId, id: u32, from: Vec3) -> Option<UseOffer> { let c = self.car(id / 8).filter(|c| !c.away)?; let o = self.describe(who, c, nearest(c, from), id % 8 == USE_PUSH); (o.target.id == id).then_some(o) }
    /// A completed use.
    pub(crate) fn used(&mut self, sim: &mut Sim, d: UseDone) {
        if d.target.owner != UseOwner::Vehicle || self.out.get(d.actor as usize).is_some_and(|t| *t < 0.0) { return } let (id, what) = (d.target.id / 8, d.target.id % 8); let i = d.actor as usize; let Some(a) = sim.actors.get(i) else { return }; if !a.alive || a.mv.mode != MoveMode::Ground || self.aboard(d.actor).is_some() { return }
        if let Some(x) = self.claim.get_mut(i) { *x = None }
        if what == USE_TURN { self.with(id, |v, c| if c.flipped() && !c.wreck() { v.turn_over(sim, c); }); } else if what == USE_PUSH { if let Some(c) = self.cars.get_mut(id as usize).filter(|c| c.aground && !c.occupied()) { c.wake(); c.shoved = PUSH } } else { self.board(sim, id, d.actor, None); }
    }
    /// Put somebody into a vehicle: into `seat`, or the driver's seat if it is free, or the nearest one. False if there is no place or an opponent sits in it.
    pub fn board(&mut self, sim: &mut Sim, id: VehicleId, actor: ActorId, seat: Option<u8>) -> bool {
        if self.car(id).is_none_or(|c| self.rival(actor, c)) { return false }
        let i = actor as usize; let (Some(c), Some(a)) = (self.cars.get_mut(id as usize), sim.actors.get(i)) else { return false }; if i >= self.riders.len() || self.riders[i].car.is_some() || !a.stands() || c.wreck() || c.flipped() || c.turning.is_some() || c.fuse.is_some() { return false }
        let p = c.body.rot.inverse() * (a.mv.pos - c.body.origin()); let s = c.spec(); let free = |k: &usize| *k < c.kind.seats() && c.seats[*k].is_none();
        let Some(to) = (match seat { Some(k) => Some(k as usize).filter(free), None => Some(0).filter(free).or_else(|| (1..c.kind.seats()).filter(free).min_by(|a, b| s.seats[*a].hip.distance(p).total_cmp(&s.seats[*b].hip.distance(p)))) }) else { return false };
        self.out[i] = 0.0; c.seats[to] = Some(actor); c.wake(); sim.events.push(GameEvent::Vehicle(VehicleEvent::Enter { vehicle: id, actor, seat: to as u8, pos: c.body.at(s.seats[to].hip) })); if to == 0 { start(sim, c) }
        self.riders[i] = Rider { car: Some(id), seat: to as u8, enter: 0.0, can_fire: false }; true
    }
    /// Who sits where.
    pub fn riders(&self) -> &[Rider] { &self.riders }
    /// Everybody out without looking for a place (tests that start over).
    #[doc(hidden)] pub fn riders_reset(&mut self) { for r in &mut self.riders { *r = Rider::default() } for c in &mut self.cars { c.seats = [None; MAX_SEATS] } }
    /// Somebody eliminated: the seat is free, the body is the sim's.
    pub(crate) fn vacate(&mut self, sim: &mut Sim, i: usize) { let r = std::mem::take(&mut self.riders[i]); if let Some(c) = r.car.and_then(|c| self.cars.get_mut(c as usize)) { c.seats[r.seat as usize] = None; if r.seat == 0 { quiet(sim, c) } } }
    /// Somebody eliminated leaves his body to the sim, somebody knocked down is set beside the vehicle.
    pub(crate) fn let_go(&mut self, sim: &mut Sim, i: usize) {
        let (Some(id), Some(a)) = (self.riders[i].car, sim.actors.get(i)) else { return };
        if !a.alive { self.vacate(sim, i) } else if a.down.is_some() { self.with(id, |v, c| v.leave(sim, c, i, true)); }
    }
    /// Is there a place for this occupant at this moment? For tests: 0 = he would have to wait, 1 = there is.
    #[doc(hidden)] pub fn way_out(&self, sim: &Sim, i: usize) -> bool { let Some(r) = self.riders.get(i) else { return true }; r.car.and_then(|c| self.car(c)).is_none_or(|c| exit_spot(sim, c, r.seat as usize, i).is_some()) }
    /// Out of the vehicle, onto a free spot that can be reached. Without one it is refused, unless `thrown`: then where it is least tight.
    pub(crate) fn leave(&mut self, sim: &mut Sim, c: &mut Car, i: usize, thrown: bool) -> bool {
        let r = self.riders[i]; let below = c.wing.filter(|w| w.mode == crate::fly::Mode::Air).map(|w| w.pos + yaw_dir(c.body.yaw()) * -0.4 - Vec3::Y * 2.6).filter(|p| p.y - sim.phys.ground(p.x, p.z).max(sim.actors[i].mv.water_level) > JUMP); // beneath a flying plane: beside it the tail would catch him
        let Some(p) = below.or_else(|| exit_spot(sim, c, r.seat as usize, i)).or_else(|| thrown.then(|| least_tight(sim, c, r.seat as usize))) else { return false };
        // nobody is run over by the vehicle he has just jumped out of
        if let Some(x) = c.rammed.iter_mut().min_by(|a, b| a.1.total_cmp(&b.1)) { *x = (i as u32, crate::damage::MEETING) }
        c.seats[r.seat as usize] = None; if let Some(d) = door(c.spec(), r.seat as usize) { c.shut[d] = 0.0 } if r.seat == 0 { quiet(sim, c) } self.riders[i] = Rider::default(); let a = &mut sim.actors[i]; let old = a.mv.clone(); a.seat = None;
        // out of a plane high up: a free fall that ends under the glider
        let high = below.is_some(); a.mv = pal_move::MoveState::spawn(p, old.yaw, if high { MoveMode::Skydive } else { MoveMode::Ground }); a.mv.pitch = old.pitch; a.mv.water_level = old.water_level; let v = c.body.vel; a.mv.vel = if high { v * 0.5 } else { vec3(v.x, 0.0, v.z).clamp_length_max(CARRY) }; if high { a.mv.grounded = false } sim.events.push(GameEvent::Vehicle(VehicleEvent::Exit { vehicle: c.id, actor: i as u32, pos: p })); true
    }
    /// Occupants go where their seats are.
    pub(crate) fn place(&mut self, sim: &mut Sim) {
        for i in 0..self.riders.len().min(sim.actors.len()) { let r = self.riders[i]; let Some(c) = r.car.and_then(|c| self.cars.get(c as usize)) else { continue }; let a = &sim.actors[i]; let Some(p) = pose(c, &r, a.mv.yaw, 1.0) else { continue };
            self.riders[i].can_fire = p.can_fire; let v = c.body.vel_at(p.pos); sim.actors[i].seat = Some(p); let m = &mut sim.actors[i].mv; m.mode = MoveMode::Vehicle; m.pos = p.pos; m.vel = v; m.grounded = true; m.crouch = true; m.sprinting = false; m.swimming = false; m.wade = 0.0; m.air_time = 0.0; m.fall_from = p.pos.y; m.step_offset = 0.0; m.carried = true }
    }
    /// Pose of a seated actor between the last two ticks, for drawing and the camera. `yaw` = view direction.
    pub fn seat_pose(&self, id: ActorId, yaw: f32, alpha: f32) -> Option<SeatPose> { let r = self.riders.get(id as usize)?; pose(self.car(r.car?)?, r, yaw, alpha) }
    /// Panel of the vehicle an actor sits in.
    pub fn hud(&self, id: ActorId) -> Option<VehicleHud> {
        let r = self.riders.get(id as usize)?; let c = self.car(r.car?)?; let mut seats = [SeatView { taken: false, me: false, role: SeatRole::Driver }; MAX_SEATS]; for (k, s) in c.spec().seats.iter().enumerate().take(MAX_SEATS) { seats[k] = SeatView { taken: c.seats[k].is_some(), me: c.seats[k] == Some(id), role: s.role } }
        Some(VehicleHud { disc: c.radio, boosting: c.boosting(), kind: c.kind, speed: c.body.vel.length() * 3.6, gear: c.gear, rpm: c.rpm, fuel: c.fuel, health: saturate(c.health / c.spec().health), stage: c.stage, fuse: c.fuse, seats, seat_count: c.kind.seats() as u8, can_fire: r.can_fire, flipped: c.helpless(), flooded: c.flooded })
    }
}
/// The driver is gone: engine and horn stop.
fn quiet(sim: &mut Sim, c: &mut Car) { stop(sim, c); c.pedals = Default::default(); if std::mem::take(&mut c.honk) { sim.events.push(GameEvent::Vehicle(VehicleEvent::Horn { vehicle: c.id, on: false, pos: c.middle() })) } }
fn pose(c: &Car, r: &Rider, yaw: f32, alpha: f32) -> Option<SeatPose> {
    let sp = c.spec(); let s = sp.seats.get(r.seat as usize)?; let (o, q) = c.between(alpha); let turn = Quat::from_rotation_y(s.yaw); let rot = q * turn; let local = |p: Vec3| turn.inverse() * (p - s.hip) + HIP;
    let view = wrap_angle(yaw - c.body.yaw() - s.yaw).abs(); let can_fire = s.arc > 0.0 && view <= s.arc + 0.02 && r.enter >= 0.5 && c.turning.is_none() && c.body.up().y > 0.2;
    Some(SeatPose { pos: o + q * s.hip - rot * HIP, rot, hip: HIP, role: s.role, vehicle: c.id, kind: c.kind, seat: r.seat, steer: (c.steer / sp.lock).clamp(-1.0, 1.0), hands: s.hands.map(local), feet: s.feet.map(local), sway: (rot.inverse() * -c.acc / 9.81).clamp_length_max(1.5), enter: r.enter, side: s.side, can_fire })
}
#[derive(Clone, Copy, PartialEq)]
enum Way { Dry, Wet, Air, Steep }
/// A place to stand within reach of a seat: beside it, across, behind, in front, then all around, then the roof; dry before wet. Where all of that is too steep to stand on, as in a gully: out all the same, he slides down.
fn exit_spot(sim: &Sim, c: &Car, seat: usize, me: usize) -> Option<Vec3> {
    let sp = c.spec(); let s = sp.seats.get(seat)?; let b: &Body = &c.body; let own = c.owner(); let q = Quat::from_rotation_y(b.yaw()); let mid = c.middle(); let hip = b.at(s.hip); let half = sp.size * 0.5; let room = RADIUS + 0.12; let across = if b.up().y.abs() > 0.5 { half.x } else { half.y.max(half.x) };
    let along = (s.hip.z - sp.mid.z).clamp(-half.z, half.z); let side = if s.side != 0.0 { s.side } else if s.hip.x != 0.0 { s.hip.x.signum() } else { 1.0 };
    // the seat is inside the vehicle: start from its middle line at a height that is in the open, or from the seat itself
    let from = [hip + Vec3::Y * 0.35, vec3(mid.x, mid.y.max(hip.y) + 0.5, mid.z), hip]; let mut cs = Vec::new();
    let mut try_at = |p: Vec3, how: Way| -> Option<Vec3> {
        if p.x.abs() > WORLD_HALF - 4.0 || p.z.abs() > WORLD_HALF - 4.0 { return None }
        let g = sim.phys.ground(p.x, p.z); let top = hip.y.max(mid.y) + 0.6; let hit = sim.phys.raycast(vec3(p.x, top.max(g + 0.05), p.z), Vec3::NEG_Y, 9.0, |_| false); if hit.is_some_and(|h| h.owner == own) { return None } let (y, n) = hit.map_or((g, sim.phys.hf.normal(p.x, p.z)), |h| if h.pos.y > g { (h.pos.y, h.nrm) } else { (g, h.nrm) });
        let level = sim.water_level(p.x, p.z).unwrap_or(-1e3); let swim = level - y > SWIM_DEPTH; if swim && how == Way::Dry { return None }
        // a swimmer floats at the surface, however deep it is; in mid-air one lets go beside the seat and falls
        let mut stand = if swim { level - SWIM_DEPTH } else { y + 0.03 + RADIUS * (1.0 / n.y.max(0.3) - 1.0) }; if how == Way::Air { stand = stand.max(mid.y - 0.9) } else if !swim && (n.y < 0.68 && how != Way::Steep || stand > mid.y + 1.9) || stand < mid.y - 4.0 { return None }
        let feet = vec3(p.x, stand, p.z);
        // being turned over: not where it is about to stand
        if let Some(t) = &c.turning { if crate::world::in_the_way(sp, t.1, t.3, t.4, feet) { return None } let q = (t.4.inverse() * (feet + Vec3::Y * 0.9 - t.3) - (sp.mid - sp.com)).abs(); if q.x < half.x.hypot(half.y) + room && q.z < half.z + room && q.y < half.y + 0.9 { return None } }
        sim.phys.capsule_contacts(feet + Vec3::Y * RADIUS, feet + Vec3::Y * (HEIGHT - RADIUS), RADIUS, &mut cs, |_| false); if cs.iter().any(|c| c.depth > 0.02) { return None }
        if sim.actors.iter().enumerate().any(|(k, a)| k != me && a.alive && a.mv.mode == MoveMode::Ground && (a.mv.pos - feet).length_squared() < 0.55) { return None }
        let skip = |o: Owner| o == own; let reach = from.iter().enumerate().any(|(k, f)| (k == 0 || sim.phys.line_clear(hip, *f, skip)) && sim.phys.line_clear(*f, feet + Vec3::Y * 1.0, skip)); reach.then_some(feet) };
    // just over a cliff edge counts as in the air, too
    let high = mid.y - sim.phys.ground(mid.x, mid.z) > 3.0; for how in [Way::Dry, Way::Wet, Way::Air, Way::Steep] { if how == Way::Air && c.air < 0.05 && !high { continue }
        // hemmed in on all sides: up onto the vehicle
        if how == Way::Steep { if let Some(p) = roof(sim, c, hip) { return Some(p) } }
        for (x, z) in [(side * (across + room), along), (side * (across + room + 0.5), along), (-side * (across + room), along), (-side * (across + room + 0.5), along), (0.0, half.z + room), (0.0, -half.z - room)] { if let Some(p) = try_at(mid + q * vec3(x, 0.0, z), how) { return Some(p) } }
        for k in 0..6 { let r = 1.6 + k as f32 * 0.9; for a in 0..16 { let w = b.yaw() + side * -std::f32::consts::FRAC_PI_2 + (a as f32 * 0.5).ceil() * if a % 2 == 0 { 1.0 } else { -1.0 } * std::f32::consts::TAU / 16.0; if let Some(p) = try_at(mid + yaw_dir(w) * r, how) { return Some(p) } } }
    }
    above(sim, c, hip)
}
/// Onto the vehicle, if it lies flat enough and there is room above.
fn roof(sim: &Sim, c: &Car, hip: Vec3) -> Option<Vec3> {
    let own = c.owner(); let mid = c.middle(); let half = c.spec().size * 0.5; let mut cs = Vec::new();
    let top = sim.phys.raycast(mid + Vec3::Y * (half.length() + 0.5), Vec3::NEG_Y, half.length() + 2.0, |o| o != own)?; let feet = top.pos + Vec3::Y * 0.05; if top.nrm.y < 0.68 { return None }
    sim.phys.capsule_contacts(feet + Vec3::Y * RADIUS, feet + Vec3::Y * (HEIGHT - RADIUS), RADIUS, &mut cs, |o| o == own); (cs.is_empty() && sim.phys.line_clear(hip, feet + Vec3::Y, |o| o == own)).then_some(feet)
}

/// In the open just above a vehicle that stands or lies askew: he slides off it.
fn above(sim: &Sim, c: &Car, hip: Vec3) -> Option<Vec3> {
    let own = c.owner(); let mid = c.middle(); let half = c.spec().size * 0.5; let top = [Vec3::X * half.x, Vec3::Y * half.y, Vec3::Z * half.z].iter().map(|a| (c.body.rot * *a).y.abs()).sum::<f32>(); let mut cs = Vec::new();
    for k in 0..12 { let y = mid.y + top - 0.6 + k as f32 * 0.2; for (x, z) in [(0.0, 0.0), (0.6, 0.0), (-0.6, 0.0), (0.0, 0.6), (0.0, -0.6)] { let feet = vec3(mid.x + x, y, mid.z + z); if feet.y < sim.phys.ground(feet.x, feet.z) { continue }
        sim.phys.capsule_contacts(feet + Vec3::Y * RADIUS, feet + Vec3::Y * (HEIGHT - RADIUS), RADIUS, &mut cs, |_| false); if cs.iter().all(|c| c.depth <= 0.02) && sim.phys.line_clear(hip, feet + Vec3::Y * 1.5, |o| o == own) { return Some(feet) } } } None
}
/// No room for a whole person anywhere near: the place in sight of the seat where he sticks in things least. The movement code pushes him clear of the rest.
fn least_tight(sim: &Sim, c: &Car, seat: usize) -> Vec3 {
    let own = c.owner(); let mid = c.middle(); let half = c.spec().size * 0.5; let hip = c.spec().seats.get(seat).map_or(mid, |s| c.body.at(s.hip)); let mut best = (f32::MAX, mid + Vec3::Y * (half.y + 0.3)); let mut cs = Vec::new();
    for r in 0..9 { for a in 0..if r == 0 { 1 } else { 16 } { for up in 0..7 { let p = mid + yaw_dir(c.body.yaw() + a as f32 * std::f32::consts::TAU / 16.0) * (r as f32 * 0.5); let feet = vec3(p.x, (mid.y - 1.2 + up as f32 * 0.4).max(sim.phys.ground(p.x, p.z) + 0.03), p.z); if !sim.phys.line_clear(hip, feet + Vec3::Y, |o| o == own) { continue }
        sim.phys.capsule_contacts(feet + Vec3::Y * RADIUS, feet + Vec3::Y * (HEIGHT - RADIUS), RADIUS, &mut cs, |_| false); let bad = cs.iter().map(|c| if c.owner == own { c.depth * 0.5 } else { c.depth }).fold(0.0, f32::max) + r as f32 * 0.01; if bad < best.0 { best = (bad, feet) } } } } best.1
}
/// The point of its box that is nearest to `m`.
fn nearest(c: &Car, m: Vec3) -> Vec3 { let half = c.spec().size * 0.5; let q = c.body.rot.inverse() * (m - c.middle()); c.middle() + c.body.rot * q.clamp(-half, half) }
