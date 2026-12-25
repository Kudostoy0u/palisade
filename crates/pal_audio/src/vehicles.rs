//! Vehicles: what lasts is read from `VehicleSnapshot` every frame, what happens once comes as `GameEvent::Vehicle`.
use super::*;

/// vehicles with their own voices at a time; further ones are silent
const NEAR: usize = 4;
/// loops one vehicle may own: engine low, engine high, character, wheels or hull, skid, horn, fire, vent
const PER: u8 = 8;
const L_VEH: u8 = 160;
/// exhaust pulses per second at idle and at the red line, in `VehicleKind` order
const REV: [(f32, f32); VehicleKind::ALL.len()] = [(23.0, 92.0), (34.0, 176.0), (32.0, 148.0), (24.0, 104.0)];
const REACH: f32 = 280.0;

#[derive(Clone, Copy)]
struct Motor { id: VehicleId, on: bool, since: f64, env: f32, rpm: f32, tick: f64, loose: bool }
#[derive(Default)]
pub(crate) struct Fleet { near: [Option<Motor>; NEAR], /// everything seen last frame: events do not say what kind of vehicle they are about
    known: Vec<(VehicleId, VehicleKind, u8, Vec3)>, pub(crate) ride: Option<VehicleId>, horn: Vec<(VehicleId, f64)>, crash: Vec<(VehicleId, f64)>, seen: f64, live: bool, /// health of the own vehicle in the last frame, and when a hit on it was last heard
    whole: Option<(VehicleId, f32)>, hit: f64 }
impl Fleet {
    fn kind(&self, id: VehicleId) -> VehicleKind { self.known.iter().find(|k| k.0 == id).map_or(VehicleKind::Truck, |k| k.1) }
    /// what a vehicle is and where it was in the last frame
    pub(crate) fn place(&self, id: VehicleId) -> Option<(VehicleKind, Vec3)> { self.known.iter().find(|k| k.0 == id && k.3.is_finite()).map(|k| (k.1, k.3)) }
    pub(crate) fn forget(&mut self) { *self = Fleet::default() }
}
/// pitch of the pulse train, share of the high layer, level and brightness of the engine
fn voice_of(kind: VehicleKind, rpm: f32, load: f32, plane: f32, wade: f32) -> (f32, f32, f32, f32) {
    let (a, b) = REV[kind as usize]; let hz = a + (b - a) * rpm; let hi = smooth(0.26, 0.62, rpm); let (pull, over) = (load.clamp(0.0, 1.0), (-load).clamp(0.0, 1.0));
    let idle = [750.0, 2450.0, 860.0, 2200.0][kind as usize]; let mut lp = (idle * (1.0 - 0.65 * rpm.clamp(0.0, 1.0)) + 8500.0 * pull.powf(0.7) + 3000.0 * rpm.max(0.0)) * (1.0 - 0.5 * over) * (1.0 - 0.6 * smooth(0.4, 1.2, wade)); if kind == VehicleKind::Skiff { lp *= 1.0 - 0.45 * smooth(0.05, 0.4, rpm) * (1.0 - plane) }
    (hz, hi, (0.58 + 0.42 * pull) * (1.0 - 0.30 * over), lp)
}
fn sane(v: &VehicleSnapshot) -> bool { v.pos.is_finite() && v.vel.is_finite() && v.rpm.is_finite() && v.load.is_finite() }

impl Audio {
    /// Engines, tyres, hulls, horns and fires. Call every frame with all vehicles; the four nearest get voices, the one the player sits in always.
    /// When the calls stop (pause, end of a match) everything fades out by itself.
    pub fn vehicles(&mut self, all: &[VehicleSnapshot]) { self.vehicles_with_rotors(all, |_| false) }
    pub fn vehicles_with_rotors(&mut self, all: &[VehicleSnapshot], rotor: impl Fn(VehicleId)->bool) {
        let c = self.clock; let dt = ((c - self.fleet.seen) as f32).clamp(0.0, 0.1); let mut f = std::mem::take(&mut self.fleet); f.seen = c; f.live = true;
        f.known.clear(); f.known.extend(all.iter().map(|v| (v.id, v.kind, v.stage, v.pos))); f.horn.retain(|h| h.1 > c); f.crash.retain(|x| c - x.1 < 1.0);
        self.own_hits(&mut f, all);
        // nearest vehicles that make a sound; one that already has voices keeps them unless another is clearly nearer
        let me = self.l.pos; let mut pick: [Option<(f32, usize)>; NEAR] = [None; NEAR];
        for (i, v) in all.iter().enumerate() {
            if !sane(v) { continue } let own = f.ride == Some(v.id); let had = f.near.iter().flatten().find(|m| m.id == v.id); let d = v.pos.distance(me); if d > REACH { continue }
            if !(v.engine || v.stage == 3 || v.horn || v.vel.length() > 0.7 || had.is_some_and(|m| m.env > 0.02) || f.horn.iter().any(|h| h.0 == v.id)) { continue }
            let mut x = (if own { -1.0 } else if had.is_some() { d - 6.0 } else { d }, i);
            for p in &mut pick { match p { Some(o) if o.0 <= x.0 => {} Some(o) => std::mem::swap(o, &mut x), None => { *p = Some(x); break } } }
        }
        for (k, s) in f.near.iter_mut().enumerate() { if s.is_some_and(|m| !pick.iter().flatten().any(|p| all[p.1].id == m.id)) { *s = None; self.hush_vehicle(k) } }
        for &(_, i) in pick.iter().flatten() {
            let v = &all[i]; let slot = match f.near.iter().position(|m| m.is_some_and(|m| m.id == v.id)) { Some(k) => k, None => match f.near.iter().position(|m| m.is_none()) { Some(k) => { f.near[k] = Some(Motor { id: v.id, on: v.engine, since: -9.0, env: 0.0, rpm: v.rpm, tick: 0.0, loose: true }); k } None => continue } };
            if let Some(m) = &mut f.near[slot] { let horn = v.horn || f.horn.iter().any(|h| h.0 == v.id); self.motor(slot, m, v, f.ride == Some(v.id), horn, dt, rotor(v.id)) }
        }
        self.fleet = f;
    }
    /// Bullets that go into the vehicle the player sits in: no event names them, but its health drops without a crash or a fire.
    fn own_hits(&mut self, f: &mut Fleet, all: &[VehicleSnapshot]) {
        let Some(v) = all.iter().find(|v| Some(v.id) == f.ride && sane(v) && v.health.is_finite()) else { f.whole = None; return };
        let lost = f.whole.filter(|w| w.0 == v.id).map_or(0.0, |w| w.1 - v.health);
        f.whole = Some((v.id, v.health));
        let bumped = f.crash.iter().any(|x| x.0 == v.id && f.seen - x.1 < 0.25);
        if lost < 0.003 || v.stage >= 3 || bumped || f.seen - f.hit < 0.07 { return }
        f.hit = f.seen;
        self.play(Sfx::BodyHit, Play { pos: Some(v.pos), gain: (0.7 + lost * 6.0).min(1.1), threat: 0.6, ..Play::default() });
    }
    fn vloop(&mut self, slot: usize, part: u8, id: Sfx, gain: f32, rate: f32, lp: f32, pos: Vec3, threat: f32) {
        let gain = if gain.is_finite() { gain.clamp(0.0, 1.5) } else { 0.0 }; self.send(Cmd::Loop(LoopSet { slot: L_VEH + slot as u8 * PER + part, id: id as u16, gain, rate: if rate.is_finite() { rate.clamp(0.2, 3.5) } else { 1.0 }, lp, pos: Some(pos), occ: 0.38 * self.indoors, wide: false, threat }))
    }
    fn hush_vehicle(&mut self, slot: usize) { for part in 0..PER { self.send(Cmd::Stop { tag: LOOP_TAG | (L_VEH as u32 + slot as u32 * PER as u32 + part as u32), secs: 0.12 }) } }
    fn motor(&mut self, slot: usize, m: &mut Motor, v: &VehicleSnapshot, own: bool, horn: bool, dt: f32, rotor: bool) {
        use VehicleKind::*; let c = self.clock; let d = v.pos.distance(self.l.pos); let sp = v.vel.length();
        if v.engine && !m.on { m.since = c } m.on = v.engine;
        // the starter is a one-shot; the running engine comes in underneath as it catches
        let want = if v.engine { smooth(if v.kind == Buggy { 0.25 } else { 0.5 }, if v.kind == Buggy { 0.7 } else { 1.15 }, (c - m.since) as f32) } else { 0.0 }; m.env += (want - m.env) * (dt * if want > m.env { 14.0 } else { 5.0 }).min(1.0);
        let r = if v.engine { v.rpm.clamp(0.0, 1.1) } else { -0.18 }; m.rpm += (r - m.rpm) * (dt * 16.0).min(1.0);
        // someone else's vehicle: pitch bends as it passes, and it counts as a danger that pushes the rest of the mix down
        let dop = if own { 1.0 } else { let u = (v.vel - self.l.vel).dot((self.l.pos - v.pos).normalize_or_zero()).clamp(-60.0, 60.0); 343.0 / (343.0 - u) }; let near = 1.0 - smooth(25.0, 130.0, d); let thr = if own { 0.0 } else { 0.8 * near }; let g = if own { 0.31 } else { 1.0 };
        let (hz, hi, lev, mut lp) = voice_of(v.kind, m.rpm, v.load, v.plane.clamp(0.0, 1.0), v.wade); if own { lp = (lp * 0.78).clamp(950.0, 3200.0) } // felt more than heard from the seat: the band where shots and steps live stays free
        let k = v.kind as usize; let a = hi * std::f32::consts::FRAC_PI_2; let e = m.env * lev * g * if own { 1.85 } else { 1.3 }; let tail = if v.exhaust.is_finite() && v.exhaust.distance(v.pos) < 6.0 { v.exhaust } else { v.pos };
        let [l0, h0] = sfx::VEHICLE_HZ[k]; self.vloop(slot, 0, [Sfx::TruckLow, Sfx::BuggyLow, Sfx::SkiffLow, Sfx::PlaneLow][k], e * a.cos() * if v.kind == Skiff { 1.0 - 0.5 * v.plane.clamp(0.0, 1.0) } else { 1.0 }, hz / l0 * dop, lp, tail, thr); self.vloop(slot, 1, [Sfx::TruckHigh, Sfx::BuggyHigh, Sfx::SkiffHigh, Sfx::PlaneHigh][k], e * a.sin(), hz / h0 * dop, lp, tail, thr);
        let (mut on, mut soft, mut skid) = (0.0f32, 0.0f32, 0.0f32); for w in &v.wheels { if w.grounded { on += 0.25; if !matches!(w.surface, Some(Surface::Concrete | Surface::Brick | Surface::Metal | Surface::Rock | Surface::Wood)) { soft += 0.25 } if w.skid.is_finite() { skid = skid.max(w.skid) } } }
        if on > 0.0 { if soft > on * 0.7 { m.loose = true } else if soft < on * 0.3 { m.loose = false } } let (gs, gl) = if own { (0.34, 0.12) } else { (1.0, 1.0) };
        match v.kind {
            Skiff => self.vloop(slot, 3, Sfx::HullWash, gs * smooth(0.5, 15.0, sp) * if v.airborne { 0.15 } else { 1.0 }, 0.78 + 0.45 * v.plane.clamp(0.0, 1.0), (2500.0 + 900.0 * sp) * gl, v.pos, 0.0),
            _ => {
                if v.kind == Truck { self.vloop(slot, 2, Sfx::BedRattle, gs * smooth(1.5, 15.0, sp) * if m.loose { 1.0 } else { 0.5 } * (0.35 + 0.65 * on), 0.86 + sp / 90.0, 20_000.0 * if own { 0.055 } else { 1.0 }, v.pos, 0.0) }
                else if v.kind == Plane { // wind in the wires: silent on the ground, loud in a dive
                    self.vloop(slot, 2, Sfx::LoopWind, gs * smooth(6.0, 38.0, sp) * 2.2, (0.45 + sp / 80.0) * dop, 5000.0, v.pos, 0.0) }
                else { self.vloop(slot, 2, Sfx::GearWhine, g * m.env * smooth(2.0, 11.0, sp) * (0.22 + 0.78 * (-v.load).clamp(0.0, 1.0)), (0.32 + sp / 20.0) * dop, 20_000.0, v.pos, 0.0) }
                self.vloop(slot, 3, if m.loose { Sfx::RollLoose } else { Sfx::RollHard }, gs * on * smooth(0.8, 19.0, sp), 0.72 + sp / 46.0, (1200.0 + 420.0 * sp) * gl, v.pos, 0.0);
                // a plane in the air has no tyres to hear: here the same voice shakes it as the wings lose their grip (`pal_vehicle` drops it at 11 to 15 m/s)
                if rotor {
                    self.vloop(slot,4,Sfx::Rotor15,m.env*g,(0.70+0.38*m.rpm)*dop,6500.,v.pos,0.)
                } else if v.kind == Plane && v.airborne { self.vloop(slot, 4, Sfx::PlaneBuffet, if v.engine || sp > 6.0 { 1.0 - smooth(13.0, 18.5, sp) } else { 0.0 }, 0.9 + sp / 90.0, 20_000.0, v.pos, 0.0) } else
                { self.vloop(slot, 4, if m.loose { Sfx::TyreScrub } else { Sfx::TyreSqueal }, gs * smooth(0.22, 0.85, skid) * smooth(1.5, 6.0, sp), 0.90 + 0.16 * skid.min(1.0), 20_000.0, v.pos, 0.0); }
            }
        }
        self.vloop(slot, 5, [Sfx::HornTruck, Sfx::HornBuggy, Sfx::HornSkiff, Sfx::HornBuggy][k], if horn { if own { 0.6 } else { 1.0 } } else { 0.0 }, dop, 20_000.0, v.pos, 0.0);
        let hot = if v.bonnet.is_finite() && v.bonnet.distance(v.pos) < 6.0 { v.bonnet } else { v.pos }; self.vloop(slot, 6, Sfx::VehicleFire, if v.stage == 3 { 1.0 } else { 0.0 }, 1.0, 20_000.0, hot, if d < 25.0 { 0.5 } else { 0.0 });
        // the last seconds: hiss climbs, hot metal ticks faster and faster
        let left = v.fuse.filter(|x| x.is_finite() && v.stage == 3); let u = left.map_or(0.0, |x| 1.0 - (x / 4.0).clamp(0.0, 1.0)); self.vloop(slot, 7, Sfx::VehicleVent, if left.is_some() { 0.30 + 0.70 * u } else { 0.0 }, 0.75 + 0.85 * u, 20_000.0, hot, 1.2);
        if left.is_some() && c >= m.tick { m.tick = c + (0.42 - 0.34 * u) as f64; self.play(Sfx::HotTick, Play { pos: Some(hot), gain: 0.6 + 0.4 * u, rate: 1.0 + 0.35 * u, threat: 1.5, ..Play::default() }) }
    }
    /// fades the vehicles when the app stops reporting them
    pub(crate) fn vehicles_lost(&mut self) { if self.fleet.live && self.clock - self.fleet.seen > 0.25 { self.fleet.live = false; for k in 0..NEAR { if self.fleet.near[k].take().is_some() { self.hush_vehicle(k) } } } }

    fn vat(&mut self, id: Sfx, v: VehicleId, pos: Vec3, gain: f32, rate: f32, occ: f32) { let own = self.fleet.ride == Some(v); self.play(id, Play { pos: Some(pos), gain: gain * if own { 0.75 } else { 1.0 }, rate, occ, threat: if own { -1.0 } else { 0.0 }, ..Play::default() }) }
    /// several balls of one body hit the same wall within a few frames: one crash
    fn crash(&mut self, v: VehicleId, gap: f64) -> bool { let c = self.clock; match self.fleet.crash.iter_mut().find(|x| x.0 == v) { Some(x) if c - x.1 < gap => false, Some(x) => { x.1 = c; true } None => { if self.fleet.crash.len() < 64 { self.fleet.crash.push((v, c)) } true } } }
    pub(crate) fn vehicle_event(&mut self, e: VehicleEvent, local: ActorId, occ: f32) {
        use {VehicleEvent::*, VehicleKind::*}; let kind = |s: &Self, v: VehicleId| s.fleet.kind(v);
        match e {
            Enter { vehicle, actor, pos, .. } => { if actor == local { self.fleet.ride = Some(vehicle) } let id = if kind(self, vehicle) == Truck { Sfx::VehicleDoor } else { Sfx::VehicleHop }; self.vat(id, vehicle, pos, 1.0, 1.0, occ) }
            Exit { vehicle, actor, pos } => { let id = if kind(self, vehicle) == Truck { Sfx::VehicleDoor } else { Sfx::VehicleHop }; self.vat(id, vehicle, pos, 0.9, 1.06, occ); if actor == local { self.fleet.ride = None } }
            SeatChange { vehicle, actor, .. } => if actor == local { self.fleet.ride = Some(vehicle); self.ui(Sfx::SwapSoft, 1.0) },
            EngineStart { vehicle, pos } => { let id = [Sfx::StartTruck, Sfx::StartBuggy, Sfx::StartSkiff, Sfx::StartPlane][kind(self, vehicle) as usize]; self.vat(id, vehicle, pos, 1.0, 1.0, occ) }
            EngineStop { vehicle, pos } => { let r = [0.9, 1.3, 1.1, 0.8][kind(self, vehicle) as usize]; self.vat(Sfx::EngineStop, vehicle, pos, 1.0, r, occ) }
            EngineStall { vehicle, pos } => { let r = [0.92, 1.25, 1.05, 0.85][kind(self, vehicle) as usize]; self.vat(Sfx::EngineStall, vehicle, pos, 1.0, r, occ) }
            Shift { vehicle, pos, .. } => { let (id, r) = match kind(self, vehicle) { Truck => (Sfx::ShiftTruck, 1.0), Buggy => (Sfx::ShiftBuggy, 1.0), Skiff | Plane => (Sfx::ShiftTruck, 1.25) }; self.vat(id, vehicle, pos, 1.0, r, occ) }
            // a tap on the horn is never shorter than a real one
            Horn { vehicle, on, .. } => if on { let t = self.clock + 0.16; self.fleet.horn.retain(|h| h.0 != vehicle); if self.fleet.horn.len() < 64 { self.fleet.horn.push((vehicle, t)) } },
            Impact { vehicle, pos, speed, surface, .. } => if speed > 1.5 && self.crash(vehicle, if speed > 9.0 { 0.10 } else { 0.18 }) {
                if speed > 7.5 { self.vat(Sfx::CrashHeavy, vehicle, pos, (0.55 + speed / 34.0).min(1.2), 1.08 - 0.008 * speed.min(20.0), occ); if self.fleet.ride == Some(vehicle) && speed > 11.0 { self.send(Cmd::Dip { depth: 0.4, secs: 0.25 }) } } else { self.vat(Sfx::CrashLight, vehicle, pos, (0.25 + speed / 9.0).min(1.0), 1.0, occ) }
                self.vat(impact(surface), vehicle, pos, 0.8, 0.85, occ) },
            Smash { vehicle, pos, speed, .. } => if self.crash(vehicle, 0.12) { self.vat(Sfx::CrashLight, vehicle, pos, (0.5 + speed / 25.0).min(1.1), 0.94, occ) },
            Land { vehicle, pos, speed, air, surface } => { let g = (0.25 + speed / 12.0 + air * 0.25).clamp(0.0, 1.1); if speed + air * 4.0 > 1.6 { if kind(self, vehicle) == Skiff { self.vat(Sfx::HullSlap, vehicle, pos, g, 1.05 - 0.1 * g, occ) } else { let r = if kind(self, vehicle) == Buggy { 1.18 } else { 0.95 }; self.vat(Sfx::WheelsDown, vehicle, pos, g, r, occ); if self.fleet.ride == Some(vehicle) && g > 0.45 { self.vat(Sfx::SpringsDown, vehicle, pos, g * 1.3, r, occ) } if surface == Surface::Water { self.vat(Sfx::Plunge, vehicle, pos, g * 0.6, 1.2, occ) } } } }
            Splash { vehicle, pos, speed } => self.vat(Sfx::Plunge, vehicle, pos, (0.35 + speed / 14.0).clamp(0.0, 1.1), 1.0, occ),
            Ram { vehicle, pos, speed, .. } => self.vat(Sfx::RamBody, vehicle, pos, (0.5 + speed / 20.0).min(1.15), 1.0, occ),
            Condition { vehicle, stage, pos } => { let worse = self.fleet.known.iter().find(|k| k.0 == vehicle).is_none_or(|k| stage >= k.2); if worse { match stage { 1 => self.vat(Sfx::CrashLight, vehicle, pos, 0.5, 0.8, occ), 2 => self.vat(Sfx::VehicleSteam, vehicle, pos, 1.0, 1.0, occ), 3 => self.vat(Sfx::VehicleIgnite, vehicle, pos, 1.0, 1.0, occ), _ => {} } } }
            FireWarning { pos, .. } => self.play(Sfx::VehicleAlarm, Play { pos: Some(pos), occ: occ * 0.5, threat: 1.5, ..Play::default() }),
            // the blast itself is GameEvent::Explosion; this is what falls out of the sky afterwards
            WreckBlast { vehicle, pos, kind } => { if self.fleet.ride == Some(vehicle) { self.fleet.ride = None } let r = [0.92, 1.15, 1.05, 1.0][kind as usize]; let delay = travel(pos.distance(self.l.pos)) + 15_000; self.play(Sfx::WreckFall, Play { pos: Some(pos), delay, rate: r, occ, ..Play::default() }) }
            Recover { vehicle, pos } => self.vat(Sfx::VehicleRighted, vehicle, pos, 1.0, if kind(self, vehicle) == Buggy { 1.15 } else { 0.96 }, occ),
            LiftOff { vehicle, pos, .. } => self.vat(Sfx::WheelsDown, vehicle, pos, 0.35, 1.3, occ),
            GunSpin { vehicle, on, pos } => self.vat(if on { Sfx::SpinOn } else { Sfx::SpinOff }, vehicle, pos, 0.8, 1.15, occ),
            // one gun left, one right: from behind the plane they are only 2.7 m apart, so for the crew each is moved out to its own side
            Gun { vehicle, left, muzzle, to, .. } => { if !muzzle.is_finite() || !to.is_finite() { return } let side = (to - muzzle).cross(Vec3::Y).normalize_or_zero() * if left { -7.0 } else { 7.0 }; let own = self.fleet.ride == Some(vehicle); let pos = if own { muzzle + side } else { muzzle }; let far = muzzle.distance(self.l.pos) > 90.0; self.vat(if far { Sfx::FarRotary } else { Sfx::ShotRotary }, vehicle, pos, if own { 0.7 } else { 1.0 }, if left { 0.90 } else { 0.95 }, occ) }
            Refuelled { vehicle, pos, .. } => self.vat(Sfx::Refuel, vehicle, pos, 1.0, 1.0, occ),
        }
    }
}
/// How clearly the player hears a vehicle's engine, on the same scale as [`audible`]. For the vehicle the player sits in use 0.
pub fn vehicle_audible(v: &VehicleSnapshot, listener: Vec3) -> f32 {
    if !sane(v) || !listener.is_finite() || !v.engine { return 0.0 } let d = v.pos.distance(listener); let (_, hi, lev, lp) = voice_of(v.kind, v.rpm.clamp(0.0, 1.0), v.load, v.plane.clamp(0.0, 1.0), v.wade);
    let k = v.kind as usize; let f = if hi > 0.5 { [Sfx::TruckHigh, Sfx::BuggyHigh, Sfx::SkiffHigh, Sfx::PlaneHigh][k] } else { [Sfx::TruckLow, Sfx::BuggyLow, Sfx::SkiffLow, Sfx::PlaneLow][k] }; let (def, fc) = (f.def(), lp / (1.0 + (d / 85.0).powf(1.15)));
    ((def.loud + dsp::to_db(attenuation(d, def.near, def.far) * lev) - 1.5 - if v.kind == VehicleKind::Plane { 1.5 } else { 0.0 } /* the clatter of open stubs dies in the air first */  - 1.6 * (2500.0 / fc.max(200.0)).log2().max(0.0) - BED) / 30.0).clamp(0.0, 1.0)
}
