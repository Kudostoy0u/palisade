//! Flight of the plane (docs/AVIATION.md, 2). The nose goes where the player looks; speed, bank and stall follow from simple rules, not from forces, so nothing can tumble.
//! In the air `Air` keeps nose, bank and speed as state; on the ground it rolls on three wheels; in both it meets the world with the balls of `BALLS`.
//! Like drive.rs: a list of near shapes once per tick, no time, no luck, no maps. Same inputs, same path. What a hit costs is decided by the caller (`Fly`).
use crate::tune::GRAVITY;
use pal_core::{math::*, phys::*, *};
use pal_sim::DT;

/// All numbers a balance pass may touch. m, s, degrees where the name says so.
pub mod num {
    /// leaves the ground at / by itself at; lift is full at STALL.1 and gone at STALL.0
    pub const LIFT_OFF: f32 = 19.0; pub const LIFT_SELF: f32 = 22.0; pub const STALL: (f32, f32) = (11.0, 15.0);
    /// level flight at full throttle and with boost; more than MAX is impossible even in a dive
    pub const TOP: f32 = 38.0; pub const BOOST: f32 = 44.0; pub const MAX: f32 = 52.0;
    /// push at standstill, the share of it lost at TOP, and the drag that belongs to them
    pub const PUSH: f32 = 6.0; pub const FADE: f32 = 0.507; pub const DRAG: f32 = 0.00205;
    /// a climb costs and a dive gives this share of the true energy
    pub const HILL: f32 = 0.4;
    /// most degrees per second the nose turns at a speed (rows: speed, rate); in between straight lines
    pub const TURN: [(f32, f32); 4] = [(20.0, 70.0), (28.0, 58.0), (38.0, 42.0), (52.0, 36.0)];
    /// loop, degrees per second; roll trick, ticks for the whole turn; second tap at the latest after this many ticks
    pub const LOOP: f32 = 75.0; pub const ROLL: u16 = 60; pub const TAP: u8 = 15; /// ticks without moving, high up, until it slides off
    pub const PINNED: u16 = 18;
    /// boost: seconds it lasts, seconds to cool
    pub const HOT: f32 = 5.0; pub const COOL: f32 = 8.0;
    /// down to here a landing costs nothing; down to here it hops; beyond it is a crash (m/s downwards)
    pub const SOFT: f32 = 6.0; pub const HOP: f32 = 10.0;
    /// flat water below this speed carries the plane for that many ticks
    pub const DITCH: f32 = 22.0; pub const FLOAT: u16 = 360;
    /// wheel brake; wind and forced turn before the edge of the map
    pub const BRAKE: f32 = 7.0; pub const EDGE_WIND: f32 = 930.0; pub const EDGE_TURN: f32 = 955.0;
}
use num::*;

/// Solid body, model space (origin on the ground between the wheels in flying attitude, nose -Z): body, wings, fins. Never thinner than what it may skip.
pub const BALLS: [(Vec3, f32); 33] = {
    const fn b(x: f32, y: f32, z: f32, r: f32) -> (Vec3, f32) { (Vec3::new(x, y, z), r) }
    [b(0.0, 1.52, -2.9, 0.5), b(0.0, 1.50, -2.1, 0.55), b(0.0, 1.50, -1.2, 0.55), b(0.0, 1.50, -0.3, 0.55), b(0.0, 1.50, 0.6, 0.55), b(0.0, 1.52, 1.5, 0.5), b(0.0, 1.6, 2.4, 0.42), b(0.0, 1.68, 3.3, 0.32), b(0.0, 2.05, 0.2, 0.42),
        b(-0.8, 2.72, -0.87, 0.4), b(0.8, 2.72, -0.87, 0.4), b(-1.6, 2.72, -0.87, 0.4), b(1.6, 2.72, -0.87, 0.4), b(-2.4, 2.72, -0.87, 0.4), b(2.4, 2.72, -0.87, 0.4), b(-3.2, 2.72, -0.87, 0.4), b(3.2, 2.72, -0.87, 0.4), b(-4.0, 2.72, -0.87, 0.4), b(4.0, 2.72, -0.87, 0.4), b(-4.45, 2.72, -0.87, 0.35), b(4.45, 2.72, -0.87, 0.35),
        b(-1.1, 1.18, -0.85, 0.32), b(1.1, 1.18, -0.85, 0.32), b(-1.9, 1.2, -0.85, 0.32), b(1.9, 1.2, -0.85, 0.32), b(-2.7, 1.24, -0.85, 0.32), b(2.7, 1.24, -0.85, 0.32), b(-3.38, 1.26, -0.85, 0.32), b(3.38, 1.26, -0.85, 0.32),
        b(-1.62, 1.95, 3.6, 0.35), b(1.62, 1.95, 3.6, 0.35), b(-1.14, 0.62, -1.3, 0.34), b(1.14, 0.62, -1.3, 0.34)] };
/// Soles of the wheels in model space: left, right, tail. The tail wheel sits higher: on the ground the nose points up by `SIT`.
pub const SOLES: [Vec3; 3] = [vec3(-1.14, 0.0, -1.3), vec3(1.14, 0.0, -1.3), vec3(0.0, 0.59, 3.45)];
/// Nose up while the tail wheel is down, radians.
pub const SIT: f32 = 0.1236;
const MIDDLE: Vec3 = vec3(0.0, 1.5, 0.0);
/// Longest way per sub-step: well below the smallest ball.
const STRIDE: f32 = 0.13;
const WING: f32 = 4.8;

/// What the pilot wants in this tick.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Stick { /// view angles: where the nose shall go
    pub yaw: f32, pub pitch: f32, /// throttle up and down, -1..1; on the ground minus is the brake
    pub gas: f32, /// + = right
    pub side: f32, /// held: loop; on the ground brake
    pub pull: bool, pub boost: bool, /// the player only looks round, the course is kept
    pub look: bool, /// somebody at the stick
    pub pilot: bool }
impl Stick {
    pub fn of(i: &InputFrame) -> Stick { Stick { yaw: i.yaw, pitch: i.pitch, gas: i.mv.y.clamp(-1.0, 1.0), side: i.mv.x.clamp(-1.0, 1.0), pull: i.jump, boost: i.sprint, look: i.ads, pilot: true } }
    fn sane(self) -> Stick { let f = |x: f32| if x.is_finite() { x } else { 0.0 }; Stick { yaw: f(self.yaw), pitch: f(self.pitch).clamp(-1.5, 1.5), gas: f(self.gas).clamp(-1.0, 1.0), side: f(self.side).clamp(-1.0, 1.0), ..self } }
}
/// What the world does to the plane in this tick.
#[derive(Clone, Copy, Debug)]
pub struct Around { /// surface of the water here
    pub level: Option<f32>, /// lift is gone at this height
    pub ceiling: f32, /// 0..1: fuel, damage, Squall
    pub power: f32, /// sideways wind, m/s
    pub gust: Vec3, /// what the wheels stand on, from the last tick
    pub ground: Surface }
impl Default for Around { fn default() -> Self { Around { level: None, ceiling: 180.0, power: 1.0, gust: Vec3::ZERO, ground: Surface::Concrete } } }

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Mode { #[default] Ground, Air, /// on water until the clock runs out, then below it
    Float, Sunk }
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Trick { #[default] None, Loop, /// -1 left, 1 right
    Roll(i8) }
/// What happened. The caller turns it into damage, sound and effects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fly { LiftOff, /// wheels down softly, `speed` downwards
    Land { speed: f32 }, /// too hard for the spring, it is in the air again
    Hop { speed: f32 }, /// anything solid; `speed` into the surface, the hardest of the tick
    Hit { p: Vec3, n: Vec3, speed: f32, owner: Owner }, Splash { speed: f32 }, Sunk, /// lift has just gone
    Stall }

/// The whole state: plain numbers, so it can be sent, stored and compared.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air { pub mode: Mode, /// model origin
    pub pos: Vec3, pub rot: Quat, /// along the nose
    pub speed: f32, /// everything together, m/s; what the next tick starts from after a hit
    pub vel: Vec3, /// falling because lift is missing, m/s downwards
    pub sink: f32, /// turning of the nose, world axis times rad/s, and about the nose
    pub turn: Vec3, pub spin: f32, pub throttle: f32, /// 0..1; at 1 the boost is locked until it is cool again
    pub heat: f32, pub hot: bool, pub trick: Trick, /// ticks since the trick began, since lift-off, of floating
    pub t: u16, pub since: u16, pub wet: u16, /// the last tap: side and age
    pub tap: (i8, u8), side: i8, /// after a loop the nose stays until the view has come round
    pub keep: u16, course: Vec3, stalled: bool, /// pinned high up on something: ticks without moving, ticks of sliding off, which way
    braking: bool, pinned: u16, slip: u16, away: Vec3 }

fn rate_at(v: f32) -> f32 { let v = v.clamp(TURN[0].0, TURN[3].0); let i = TURN.windows(2).position(|w| v <= w[1].0).unwrap_or(2); let (a, b) = (TURN[i], TURN[i + 1]); lerp(a.1, b.1, (v - a.0) / (b.0 - a.0)).to_radians() }
/// Push along the nose minus drag, m/s2, in level flight.
pub fn thrust(v: f32, throttle: f32, boost: bool, power: f32) -> f32 { let p = if boost { 1.6 } else { throttle.clamp(0.0, 1.0).powf(1.5) } * power; PUSH * p * (1.0 - FADE * v / TOP).max(0.0) - DRAG * v * v }
/// How much a surface holds back rolling wheels, m/s2.
fn rolling(s: Surface) -> f32 { use Surface::*; match s { Concrete | Brick | Metal | Rock | Wood => 0.3, Dirt => 0.7, Grass => 1.3, Sand | Water | Snow => 2.1, _ => 1.0 } }

impl Air {
    /// Standing on its wheels; `pos` on the ground.
    pub fn parked(pos: Vec3, yaw: f32) -> Air { Air { mode: Mode::Ground, pos: pos - Vec3::Y * (look_rot(yaw, SIT) * vec3(0.0, 0.0, SOLES[0].z)).y, rot: look_rot(yaw, SIT), speed: 0.0, vel: Vec3::ZERO, sink: 0.0, turn: Vec3::ZERO, spin: 0.0, throttle: 0.0, heat: 0.0, hot: false, trick: Trick::None, t: 0, since: 0, wet: 0, tap: (0, 255), side: 0, keep: 0, course: yaw_dir(yaw), stalled: false, braking: false, pinned: 0, slip: 0, away: Vec3::ZERO } }
    /// Already flying, for cheats and tests.
    pub fn flying(pos: Vec3, yaw: f32, speed: f32) -> Air { Air { mode: Mode::Air, pos, rot: look_rot(yaw, 0.0), speed, vel: yaw_dir(yaw) * speed, throttle: 1.0, since: 999, ..Air::parked(pos, yaw) } }
    pub fn nose(&self) -> Vec3 { self.rot * Vec3::NEG_Z }
    pub fn up(&self) -> Vec3 { self.rot * Vec3::Y }
    pub fn at(&self, model: Vec3) -> Vec3 { self.pos + self.rot * model }
    /// Roll to the left, radians; 0 when the nose points straight up or down.
    pub fn bank(&self) -> f32 { let f = self.nose(); let l = Vec3::Y - f * f.y; if l.length_squared() < 0.01 { 0.0 } else { let l = l.normalize(); (-f.dot(l.cross(self.up()))).atan2(l.dot(self.up())) } }
    /// During a loop and for a moment after it the player's view follows the nose: the caller sets his angles to this.
    pub fn view(&self) -> Option<(f32, f32)> { (self.mode == Mode::Air && (self.trick == Trick::Loop || self.keep > 0)).then(|| { let f = self.nose(); let (y, p) = dir_to_yaw_pitch(f); if self.up().y < 0.0 || f.y.abs() > 0.97 { (dir_to_yaw_pitch(self.course).0, p) } else { (y, p) } }) }
    /// Heading the pilot is taken to have while the nose points up, down or backwards; for the network.
    pub fn course_yaw(&self) -> f32 { dir_to_yaw_pitch(self.course).0 }
    pub fn set_course(&mut self, yaw: f32) { self.course = yaw_dir(yaw) }
    pub fn sane(&self) -> bool { self.pos.is_finite() && self.rot.is_finite() && self.vel.is_finite() && self.speed.is_finite() && self.turn.is_finite() && self.spin.is_finite() }
    fn spun(&mut self, axis: Vec3, a: f32) { if a != 0.0 { self.rot = (Quat::from_axis_angle(axis, a) * self.rot).normalize() } }

    /// One tick. `gone(touch)` = that thing gives way (a light prop, a timber wall): it is ignored for the rest of the tick, also when the plane already moves away from it (look at `Hit::vn`); what happened is in `out`.
    pub fn tick(&mut self, stick: &Stick, a: &Around, phys: &PhysWorld, me: Option<Owner>, near: &mut Vec<Near>, gone: &mut dyn FnMut(&Hit) -> bool, out: &mut Vec<Fly>) {
        self.advance(stick,a,phys,me,near,gone,out,false)
    }
    pub(crate) fn advance(&mut self, stick: &Stick, a: &Around, phys: &PhysWorld, me: Option<Owner>, near: &mut Vec<Near>, gone: &mut dyn FnMut(&Hit) -> bool, out: &mut Vec<Fly>, rotor: bool) {
        if self.mode == Mode::Sunk { return } let k = stick.sane(); let from = *self;
        let reach = Vec3::splat(5.4 + self.vel.length() * DT); phys.gather(self.pos - reach, self.pos + reach + Vec3::Y, near); near.retain(|n| Some(n.owner) != me);
        self.engine(&k, a);
        let mut worst: Option<Hit> = None; let n = (((self.speed.max(self.vel.length()) + (self.spin.abs() + self.turn.length()) * WING) * DT / STRIDE).ceil() as usize).clamp(2, 12); let h = DT / n as f32;
        for _ in 0..n {
            if rotor && matches!(self.mode,Mode::Air|Mode::Ground) {
                let active = k.pilot && a.power>0.0;
                let yaw = self.course_yaw();
                let heading = if active && !k.look { yaw + wrap_angle(k.yaw-yaw).clamp(-1.9,1.9)*h } else { yaw };
                self.set_course(heading);
                self.throttle = if active { 0.84 } else { 0.0 };
                let side = k.side;
                let walk = (yaw_dir(heading)*k.gas + yaw_right(heading)*side).clamp_length_max(1.0);
                let climb: f32 = if !active { -6.0 } else if k.pull { 9.0 } else if k.pitch < -0.22 { -7.0 } else { 0.0 };
                let lift = climb.min((a.ceiling-self.pos.y)*2.0);
                let goal = if active { walk * (if k.boost && !self.hot { 35.0 } else { 24.0 }) * a.power } else { Vec3::ZERO };
                self.vel = damp3(self.vel, goal + Vec3::Y * lift, 3.8, h);
                self.rot = self.rot.slerp(look_rot(heading, -0.13*k.gas) * Quat::from_rotation_z(-0.17*side), 5.0*h);
                self.pos += self.vel*h;
                let floor = phys.raycast(self.pos+Vec3::Y*0.6,Vec3::NEG_Y,1.0,|owner| Some(owner)==me).map_or(phys.hf.height(self.pos.x,self.pos.z),|hit|hit.pos.y);
                if self.pos.y <= floor+0.04 && lift<=0.0 {
                    self.pos.y = floor+0.04; self.vel.y=0.0; self.mode=Mode::Ground;
                } else { self.mode=Mode::Air; }
                self.speed = self.vel.length();
            } else { match self.mode { Mode::Ground => self.roll(&k, a, &phys.hf, near, h, out), Mode::Air => { let low = self.pos.y - phys.hf.height(self.pos.x, self.pos.z).max(a.level.unwrap_or(f32::MIN)); self.fly(&k, a, low, h, out) }, Mode::Float => self.float(a, &phys.hf, h, out), Mode::Sunk => break } }
            self.meet(a.level, phys, near, gone, &mut worst, out);
        }
        if let Some(w) = worst { out.push(Fly::Hit { p: w.p, n: w.n, speed: w.vn, owner: w.owner }) }
        // the middle never changes sides of anything solid, whatever the wings did
        let (o, e) = (from.at(MIDDLE), self.at(MIDDLE)); let d = e - o; let l = d.length();
        if self.sane() && l > 1e-4 && near.iter().any(|q| !(q.lo.cmpgt(o.max(e) + 0.1).any() || q.hi.cmplt(o.min(e) - 0.1).any()) && ray_shape(&q.shape, o, d / l, l + 0.05).is_some()) { self.pos = from.pos; self.rot = from.rot; self.speed = 3.0; self.vel = from.vel * -0.1; self.turn = Vec3::ZERO; self.spin = 0.0; self.trick = Trick::None }
        if !rotor { self.pinned_off(from.pos, worst, &phys.hf); }
        if !self.sane() { *self = Air { speed: 0.0, vel: Vec3::ZERO, turn: Vec3::ZERO, spin: 0.0, sink: 0.0, ..from } }
        let e = WORLD_HALF - 8.0; for i in [0, 2] { if self.pos[i].abs() > e { self.pos[i] = self.pos[i].clamp(-e, e) } }
    }

    /// Nothing holds a plane up but its wings and the ground: pinned in a crown or on a mast for `PINNED` ticks it slides off, away from what holds it; if that does not free it, to the next side.
    fn pinned_off(&mut self, was: Vec3, hit: Option<Hit>, hf: &HeightField) {
        self.slip = self.slip.saturating_sub(1); let high = self.pos.y - hf.height(self.pos.x, self.pos.z) > 3.0; let held = high && self.pos.distance_squared(was) < 4e-4 && (self.mode == Mode::Air || self.mode == Mode::Ground && (self.speed.abs() > 0.25 || self.throttle > 0.5)); self.pinned = if held { self.pinned + 1 } else { self.pinned.saturating_sub(2) }; if self.pinned < PINNED { return }
        let f = self.nose(); let back = vec3(-f.x, 0.0, -f.z).normalize_or(Vec3::Z); self.away = if self.slip > 0 { vec3(self.away.z, 0.0, -self.away.x) } else { hit.map_or(back, |h| vec3(h.n.x, 0.0, h.n.z).normalize_or(back)) };
        self.pinned = 0; self.leave(); self.speed = 3.0; self.throttle = 0.0; self.slip = 90;
    }
    /// Throttle, heat, clocks, taps: once per tick.
    fn engine(&mut self, k: &Stick, a: &Around) {
        self.since = self.since.saturating_add(1); self.tap.1 = self.tap.1.saturating_add(1); self.keep = self.keep.saturating_sub(1); if self.mode == Mode::Float { self.wet = self.wet.saturating_add(1) }
        // Holding the brake through landing must leave the plane parked.
        // Releasing it arms a new reverse request from a standstill.
        self.braking = k.pilot && k.gas < -0.1
            && (self.braking || self.mode != Mode::Ground || self.speed > 0.1);
        if k.pilot { self.throttle = saturate(self.throttle + k.gas * DT / if k.gas > 0.0 { 1.2 } else { 0.8 }) } else { self.throttle = (self.throttle - DT).max(0.0) }
        let burn = k.pilot && k.boost && !self.hot && a.power > 0.3 && self.throttle > 0.5; self.heat = saturate(self.heat + if burn { DT / HOT } else { -DT / COOL }); if self.heat >= 1.0 { self.hot = true } else if self.heat <= 0.0 { self.hot = false }
        // two taps to the same side: a roll
        let s = if !k.pilot || k.side.abs() < 0.5 { 0 } else { k.side.signum() as i8 };
        if s != 0 && s != self.side { if self.tap.0 == s && self.tap.1 <= TAP && self.mode == Mode::Air && self.trick == Trick::None && self.speed > STALL.1 { self.trick = Trick::Roll(s); self.t = 0; self.tap = (0, 255) } else { self.tap = (s, 0) } } self.side = s;
        self.t = self.t.saturating_add(1);
        if self.mode != Mode::Air { self.trick = Trick::None; self.keep = 0 } else {
            if k.pilot && k.pull && self.trick == Trick::None && self.speed > STALL.1 { self.trick = Trick::Loop; self.t = 0; let f = self.nose(); self.course = vec3(f.x, 0.0, f.z).normalize_or(self.course) }
            if self.trick == Trick::Loop && (!k.pilot || !k.pull || self.speed < STALL.0) { self.trick = Trick::None; self.keep = 30; let f = self.nose(); let flat = vec3(f.x, 0.0, f.z); if flat.length_squared() > 0.05 { self.course = flat.normalize() } }
            if matches!(self.trick, Trick::Roll(_)) && self.t > ROLL { self.trick = Trick::None } }
    }
    fn boosting(&self, k: &Stick, a: &Around) -> bool { k.pilot && k.boost && !self.hot && a.power > 0.3 && self.throttle > 0.5 }

    /// Where the nose shall go, after the player, the rules and the edge of the map.
    fn want(&self, k: &Stick, a: &Around, low: f32) -> Vec3 {
        let f = self.nose(); let (fy, fp) = dir_to_yaw_pitch(f); let free = k.pilot && !k.look && self.keep == 0;
        let (mut yaw, mut pitch) = if free { (k.yaw - k.side * 0.7, k.pitch) } else if k.pilot { (dir_to_yaw_pitch(self.course).0 - k.side * 0.7, if self.keep > 0 { 0.0 } else { fp }) } else { (fy, -0.16) };
        // the first second after lift-off it climbs out by itself; without push it keeps the nose low enough to go on gliding
        if self.since < 60 && self.throttle > 0.5 { pitch = pitch.max(0.12) }
        if self.helped(k, low) && low < 2.5 { pitch = pitch.max(0.03) }
        let dead = self.throttle * a.power < 0.1; if dead { pitch = pitch.min(lerp(-0.42, 1.5, smoothstep(17.0, 26.0, self.speed))) }
        let room = a.ceiling - self.pos.y; pitch = pitch.min(lerp(-0.08, 1.5, saturate(room / 20.0)));
        // from here on the wind decides: back over the island
        for i in [0, 2] { let q = self.pos[i]; if q.abs() > EDGE_TURN && f[i] * q > -0.25 * q.abs() { let c = vec3(-self.pos.x, 0.0, -self.pos.z).normalize_or(Vec3::X); yaw = dir_to_yaw_pitch(c).0; pitch = pitch.clamp(-0.1, 0.2) } }
        look_dir(yaw, pitch.clamp(-1.5, 1.5))
    }
    /// Close to flat ground with little throttle a pilot is helped to land.
    fn helped(&self, k: &Stick, low: f32) -> bool { k.pilot && self.trick == Trick::None && self.throttle < 0.4 && self.since > 60 && low < 6.0 }
    fn fly(&mut self, k: &Stick, a: &Around, low: f32, h: f32, out: &mut Vec<Fly>) {
        let f = self.nose(); let v = self.speed; let lift = smoothstep(STALL.0, STALL.1, v) * saturate((a.ceiling - self.pos.y) / 10.0 + 1.0);
        if lift < 0.35 && !self.stalled { self.stalled = true; out.push(Fly::Stall) } else if lift > 0.95 { self.stalled = false }
        // ---- the nose
        let forced = self.pos.x.abs().max(self.pos.z.abs()) > EDGE_TURN; let most = if forced { 60f32.to_radians().max(rate_at(v)) } else { rate_at(v) * (1.0 + 0.15 * k.side.abs()) } * lerp(0.5, 1.0, lift); let right = self.rot * Vec3::X;
        let mut to = if self.trick == Trick::Loop && !forced { right * LOOP.to_radians() * smoothstep(STALL.0, 18.0, v) }
            else { let w = self.want(k, a, low); let (fy, fp) = dir_to_yaw_pitch(f); let (wy, wp) = dir_to_yaw_pitch(w);
                // side and height each for itself, so that looking back means a turn and not half a loop; straight up and down the shortest way
                let e = if f.y.abs() < 0.94 && w.y.abs() < 0.94 { Vec3::Y * wrap_angle(wy - fy) + yaw_right(fy) * (wp - fp) } else { f.cross(w).normalize_or(right) * f.angle_between(w) }; (e * 3.0).clamp_length_max(most) };
        if self.stalled && f.y > -0.57 { let r = yaw_right(dir_to_yaw_pitch(f).0); to = to - r * to.dot(r).max(0.0) - r * (35f32.to_radians() * (1.0 - lift)) }
        self.turn = damp3(self.turn, to, 10.0, h); let w = self.turn; if w.length_squared() > 1e-10 { self.spun(w.normalize(), w.length() * h) }
        // ---- the bank: as steep as the turn needs, upright otherwise; a roll goes once round
        let f = self.nose(); let level = Vec3::Y - f * f.y;
        let to = match self.trick { Trick::Roll(s) => { let u = self.t as f32 / ROLL as f32; let ease = 6.0 * u * (1.0 - u); s as f32 * -ease.max(0.25) * std::f32::consts::TAU * 60.0 / ROLL as f32 }
            Trick::Loop => 0.0, Trick::None if level.length_squared() < 0.06 => 0.0,
            Trick::None => { let lean = (self.turn.y * v / GRAVITY).atan().clamp(-1.13, 1.13) - k.side * 0.2 * f32::from(k.pilot); let now = self.bank(); (wrap_angle(lean - now) * 5.0).clamp(-3.2, 3.2) } };
        // positive spin = to the left, about the tail's direction
        self.spin = damp(self.spin, to, 12.0, h); self.spun(f, -self.spin * h);
        // ---- speed
        let hard = (self.turn.length() / rate_at(v)).min(1.5); let mut acc = thrust(v, self.throttle, self.boosting(k, a), a.power) - f.y * GRAVITY * HILL - 1.1 * hard * hard;
        if v > BOOST + 2.0 { acc -= (v - BOOST - 2.0) * 0.9 } self.speed = (v + acc * h).clamp(3.0, MAX);
        self.sink = (self.sink + GRAVITY * (1.0 - lift) * h - self.sink * (3.0 * lift * h).min(1.0)).clamp(0.0, 30.0);
        let mut vel = self.nose() * self.speed - Vec3::Y * self.sink + a.gust; if let Trick::Roll(s) = self.trick { vel += yaw_right(dir_to_yaw_pitch(f).0) * (2.0 * s as f32) } if self.slip > 0 { self.throttle = 0.0; self.speed = self.speed.min(6.0); vel = self.away * 4.0 - Vec3::Y * 6.0 }
        for i in [0, 2] { let q = self.pos[i]; if vel[i] * q > 0.0 { vel[i] *= 1.0 - 0.45 * smoothstep(EDGE_WIND, WORLD_HALF - 14.0, q.abs()) } }
        if self.helped(k, low) && self.speed > STALL.0 { vel.y = vel.y.max(-1.4 - low.max(0.0)) } self.vel = damp3(self.vel, vel, 25.0, h); self.pos += self.vel * h;
    }

    /// On wheels. The nose follows the view, slower the faster it rolls.
    fn roll(&mut self, k: &Stick, a: &Around, hf: &HeightField, near: &[Near], h: f32, out: &mut Vec<Fly>) {
        let (yaw, _) = dir_to_yaw_pitch(self.nose()); let v = self.speed; let see = if k.pilot && !k.look { (wrap_angle(k.yaw - yaw) * 2.0).clamp(-1.0, 1.0) } else { 0.0 };
        // Reverse taxi after the throttle has closed. Wheel steering reverses with travel.
        let reverse = k.pilot && !self.braking && !k.pull && k.gas < -0.1 && self.throttle < 0.02 && v <= 0.1 && a.power > 0.0;
        let steer = (see - k.side).clamp(-1.0, 1.0) * v.signum() * smoothstep(0.0, 3.0, v.abs()) * lerp(1.2, 0.35, saturate(v / LIFT_OFF)); self.turn = Vec3::Y * damp(self.turn.y, steer, 8.0, h); let yaw = yaw + self.turn.y * h;
        // ---- three soles on whatever is under them
        let d = yaw_dir(yaw); let side = yaw_right(yaw); let foot = |s: Vec3| self.pos + side * s.x - d * s.z; let f = SOLES.map(|s| under(foot(s), self.pos.y, 4.5, hf, near));
        let (l, r) = match (f[0], f[1]) { (None, None) => return self.leave(), (a, b) => { let m = a.or(b).unwrap_or(self.pos.y); (a.unwrap_or(m), b.unwrap_or(m)) } }; let mid = (l + r) * 0.5; let crashed = self.since < 40; let toe = (self.rot * vec3(0.0, 0.0, SOLES[0].z)).y; // nose up it turns over its wheels, not over the point between them: they stay down
        if self.pos.y + toe - mid > if crashed { 4.0 } else { 0.45 } { return self.leave() }
        let tail = f[2].unwrap_or(mid).max(mid - 1.5); let slope = ((mid - tail) / (SOLES[2].z - SOLES[0].z)).clamp(-0.8, 0.8).atan(); let lift = smoothstep(9.0, 15.0, v); let climb = slope + SIT * (1.0 - lift); let lean = ((r - l) / (SOLES[1].x - SOLES[0].x)).clamp(-0.8, 0.8).atan();
        let want = look_rot(yaw, climb) * Quat::from_rotation_z(lean); self.rot = look_rot(yaw, dir_to_yaw_pitch(self.nose()).1) * Quat::from_rotation_z(self.bank().clamp(-1.4, 1.4)); if self.rot.dot(want) < 0.0 { self.rot = -self.rot } self.rot = self.rot.lerp(want, 1.0 - (-9.0 * h).exp()).normalize(); self.spin = 0.0;
        // ---- speed
        let brake = if reverse { 0.0 } else if !k.pilot || k.pull || k.gas < 0.0 { BRAKE } else if self.throttle < 0.02 { 1.6 } else { 0.0 } + rolling(a.ground); let push = if reverse { -6.0 * a.power } else if self.throttle > 0.01 { thrust(v, self.throttle, self.boosting(k, a), a.power) } else { -DRAG * v * v.abs() } - slope.sin() * GRAVITY * 0.5;
        self.speed = v + push * h; let b = brake * h; self.speed = if self.speed.abs() <= b { 0.0 } else { self.speed - self.speed.signum() * b }.clamp(-4.0, BOOST);
        let go = (d * slope.cos() + Vec3::Y * slope.sin()) * self.speed; self.vel = go; self.pos += vec3(go.x, 0.0, go.z) * h; let low = mid - (self.rot * vec3(0.0, 0.0, SOLES[0].z)).y; let y = lerp(self.pos.y + go.y * h, low, 1.0 - (if crashed { -7.0 } else { -16.0 } * h).exp()); self.pos.y = if y < low - 0.12 { low - 0.12 } else { y }; self.sink = 0.0;
        if a.level.is_some_and(|l| l - mid > 0.9) { self.mode = Mode::Float; self.wet = 0; out.push(Fly::Splash { speed: self.speed.abs() * 0.3 }); return }
        if k.pilot && (self.speed >= LIFT_OFF && k.pitch > 0.03 || self.speed >= LIFT_SELF && self.throttle > 0.5) { self.leave(); self.since = 0; out.push(Fly::LiftOff) }
    }
    fn leave(&mut self) { self.mode = Mode::Air; self.since = 900; self.speed = self.speed.max(3.0); self.turn = Vec3::ZERO; self.trick = Trick::None; self.course = yaw_dir(dir_to_yaw_pitch(self.nose()).0); self.stalled = self.speed < STALL.0 }

    fn float(&mut self, a: &Around, hf: &HeightField, h: f32, out: &mut Vec<Fly>) {
        let floor = hf.height(self.pos.x, self.pos.z); let Some(level) = a.level.filter(|l| l - floor > 0.6) else { self.mode = Mode::Ground; return }; let (yaw, _) = dir_to_yaw_pitch(self.nose());
        self.speed = damp(self.speed, 0.0, 1.6, h); self.turn = Vec3::ZERO; self.spin = 0.0; let want = look_rot(yaw, -0.06); if self.rot.dot(want) < 0.0 { self.rot = -self.rot } self.rot = self.rot.lerp(want, 1.0 - (-3.0 * h).exp()).normalize();
        let gone = self.wet >= FLOAT; let deep = if gone { 0.95 + (self.wet - FLOAT) as f32 * DT * 0.9 } else { 0.95 };
        let y = damp(self.pos.y, level - deep, 4.0, h); self.vel = yaw_dir(yaw) * self.speed + Vec3::Y * ((y - self.pos.y) / h); self.pos += vec3(self.vel.x, 0.0, self.vel.z) * h; self.pos.y = y; if deep > 3.4 || y < floor + 0.02 && gone { self.mode = Mode::Sunk; self.speed = 0.0; self.vel = Vec3::ZERO; out.push(Fly::Sunk) }
    }

    /// Everything solid. Walls push it aside and take the speed into them; ground under good wheels is a landing.
    fn meet(&mut self, level: Option<f32>, phys: &PhysWorld, near: &mut Vec<Near>, gone: &mut dyn FnMut(&Hit) -> bool, worst: &mut Option<Hit>, out: &mut Vec<Fly>) {
        if self.mode == Mode::Sunk { return } let hf = &phys.hf;
        if self.mode == Mode::Air && self.since > 20 { if let Some(l) = level.filter(|l| self.pos.y < *l && hf.height(self.pos.x, self.pos.z) < l - 0.6) {
            let down = (-self.vel.y).max(0.0); let good = self.speed < DITCH && down < SOFT && self.up().y > 0.8; self.pos.y = l; let speed = if good { down } else { down.max(self.speed * 0.6) }; self.touch_down(if good { 0.8 } else { 0.2 }); self.mode = Mode::Float; self.wet = 0; out.push(Fly::Splash { speed }); return } }
        if self.mode == Mode::Air && self.since > 20 { let d = SOLES.map(|s| { let p = self.at(s); under(p, p.y.max(self.pos.y), 2.5, hf, near).map_or(-1.0, |g| g - p.y) }); let deep = d[0].max(d[1]).max(d[2] - 0.05);
            if deep > 0.0 { let i = if d[1] > d[0] { 1 } else { 0 }; let p = self.at(SOLES[i]); let n = floor_normal(p, hf, near); let down = -self.vel.dot(n); let good = self.up().dot(n) > 0.80 && self.nose().dot(n) > -0.26 && n.y > 0.8; let v = self.vel;
                if good && down < SOFT { self.touch_down(1.0); out.push(Fly::Land { speed: down.max(0.0) }); return }
                if good && down < HOP { self.pos.y += deep; self.sink = 0.0; self.vel = v - n * (v.dot(n) * 1.35); self.since = 0; let yaw = dir_to_yaw_pitch(self.nose()).0; self.rot = look_rot(yaw, 0.10); out.push(Fly::Hop { speed: down }); return }
                // the nose, a wing or too much speed first: a crash, and what is left of the speed slides on
                let owner = Owner::Terrain; let hit = Hit { p, n, vn: down.max(if good { 0.0 } else { self.speed * 0.5 }), owner }; if worst.is_none_or(|w| hit.vn > w.vn) { *worst = Some(hit) } self.touch_down(0.45); return } }
        let mut push = Vec3::ZERO;
        let floor = SOLES.iter().take(2).any(|s| { let p = self.at(*s); under(p, p.y.max(self.pos.y), 4.0, hf, near).is_some() });
        for (c, r) in BALLS { let c = self.at(c) + push;
            let n = hf.normal(c.x, c.z); let deep = r - (c.y - hf.height(c.x, c.z)) * n.y; if deep > 0.0 && !(self.mode != Mode::Air && n.y > 0.6) { self.strike(Hit { p: c - n * r, n, vn: 0.0, owner: Owner::Terrain }, deep, true, &mut push, worst); if self.mode == Mode::Ground { break } }
            let mut i = 0; while i < near.len() { let q = near[i]; i += 1; if q.lo.cmpgt(c + r).any() || q.hi.cmplt(c - r).any() { continue }
                let Some((n, deep)) = capsule_shape(&q.shape, c, c, r) else { continue }; if self.mode == Mode::Ground && n.y > 0.6 { continue }
                let hit = Hit { p: c - n * r, n, vn: -self.vel.dot(n), owner: q.owner }; if gone(&hit) { near.retain(|o| o.owner != q.owner); i = 0; continue } self.strike(hit, deep, floor, &mut push, worst) } }
        self.pos += push.clamp_length_max(0.6);
    }
    /// `floor`: there is something under the wheels to come to rest on. A tree crown brushed high up is none: it takes speed, and the plane goes on or falls.
    fn strike(&mut self, mut hit: Hit, deep: f32, floor: bool, push: &mut Vec3, worst: &mut Option<Hit>) {
        let n = hit.n; hit.vn = -self.vel.dot(n); let left = deep - push.dot(n); if left > 0.0 { *push += n * left } if hit.vn <= 0.0 { return } if worst.is_none_or(|w| hit.vn > w.vn) { *worst = Some(hit) }
        // the part of the speed into the surface is gone, the rest goes on; the nose turns towards it
        let v = self.vel + n * (hit.vn * 1.1); self.vel = v; let s = v.length(); if self.mode == Mode::Ground { self.speed = v.dot(self.nose()).clamp(-4.0, BOOST); return }
        self.sink = (self.sink + n.y.min(0.0) * -hit.vn * 0.2).clamp(0.0, 30.0); if n.y > 0.3 { self.sink = 0.0 }
        if s > 6.0 { let f = self.nose(); let ax = f.cross(v / s); let a = f.angle_between(v / s); if ax.length_squared() > 1e-8 { self.spun(ax.normalize(), a.min(0.04)) } } self.speed = (s * 0.94).clamp(3.0, MAX); self.trick = Trick::None;
        if n.y > 0.55 && hit.vn > 4.0 && floor { self.touch_down(0.45) }
    }
    fn touch_down(&mut self, keep: f32) { let f = self.nose(); let flat = vec3(f.x, 0.0, f.z).normalize_or(self.course); self.mode = Mode::Ground; self.speed = self.vel.dot(flat).max(0.0) * keep; self.sink = 0.0; self.turn = Vec3::ZERO; self.spin = 0.0; self.trick = Trick::None; self.keep = 0; self.stalled = false; if keep < 1.0 { self.throttle = 0.0; self.since = 0 } }
}

/// One touch; `vn` = speed into the surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit { pub p: Vec3, pub n: Vec3, pub vn: f32, pub owner: Owner }
/// Highest thing to stand on under `p`, not more than a kerb above `y` and not deeper than `far` below it.
fn under(p: Vec3, y: f32, far: f32, hf: &HeightField, near: &[Near]) -> Option<f32> {
    let g = hf.height(p.x, p.z); let mut best = (g > y - far).then_some(g); let o = vec3(p.x, y + 0.35, p.z);
    for q in near { if p.x < q.lo.x || p.x > q.hi.x || p.z < q.lo.z || p.z > q.hi.z || q.lo.y > o.y || q.hi.y < y - far { continue } if let Some((t, n)) = ray_shape(&q.shape, o, Vec3::NEG_Y, far + 0.35) { if n.y > 0.6 && t > 0.0 { best = Some(best.map_or(o.y - t, |b| b.max(o.y - t))) } } } best
}
fn floor_normal(p: Vec3, hf: &HeightField, near: &[Near]) -> Vec3 {
    let o = p + Vec3::Y * 0.6; let g = hf.height(p.x, p.z); let mut best = (g, hf.normal(p.x, p.z));
    for q in near { if p.x < q.lo.x || p.x > q.hi.x || p.z < q.lo.z || p.z > q.hi.z { continue } if let Some((t, n)) = ray_shape(&q.shape, o, Vec3::NEG_Y, 3.0) { if n.y > 0.6 && o.y - t > best.0 { best = (o.y - t, n) } } } best.1
}
