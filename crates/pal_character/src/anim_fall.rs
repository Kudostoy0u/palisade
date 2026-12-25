//! The way down after the last hit. On the ground: the hit throws the chest and a shoulder (0-0.1 s), a foot tries to catch the weight, the knees give way,
//! the body turns with the shot and is down at about 0.7 s, still at about 0.95 s. In the air: the body goes limp and tips over while the simulation drops it, and
//! the same lying pose follows from the landing on. The simulation moves the root; everything here is drawn relative to it and delays nothing.
//!
//! Whoever fired looks along the shot, so a body that only tips along it hardly moves in his picture. That is why every fall also drops the hips at once,
//! throws one shoulder and goes down at an angle to the shot.
use super::anim_lie::{place, Bed};
use super::anim_math::*;
use super::Base;
use pal_core::{math::*, skeleton::*};
use pal_core::*;
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Kind { /// shot from behind: down on the knees, then on the chest
    Forward, /// running: the legs stay behind, he dives and slides
    Tumble, /// shot from the front: a step back, sits through, lies on the back
    Back, /// shot from the side: a crossed step, down over the hip on the flank
    Side, /// no direction (Squall, a drop): folds up where he stands
    #[default] Crumple }
/// What the animator knows at the moment of the elimination. All vectors in model space.
pub struct Blow { pub from: Base, /// velocity of the last living frame
    pub vel: Vec3, pub seed: f32, /// direction the killing shot travelled
    pub hit: Option<Vec3>, /// its strength, 0..1
    pub power: f32, pub grounded: bool }

/// How this body falls: direction (model x, z), yaw to land flush, travel along the ground, and the ground plane it ends on.
#[derive(Clone, Debug, Default)]
pub struct Fall { pub kind: Kind, side: f32, power: f32, dir: Vec2, turn: f32, /// drawn travel: with the shot, and carried by his own speed (its end point and first velocity)
    shove: Vec2, glide: Vec2, speed: f32, swept: bool, /// what the root has travelled itself since then: counts towards the glide
    went: Vec2, h: f32, g: Vec2, n: Vec3, /// seconds in the air so far; None = on the ground
    air: Option<f32>, /// the pose he hit the ground with after a drop: tip, hip height, speed downwards, time of landing
    drop: Option<[f32; 4]>, start: f32, down: f32, /// 0..1, how far he lies already, and how he is bent to the ground under him
    laid: f32, bed: Bed }

/// One moment of a fall, whichever clock it came from.
#[derive(Clone, Copy, Debug, Default)]
struct Now { /// pelvis: fraction of a quarter turn along the fall, height over the ground
    tip: f32, high: f32, knee: f32, /// chest ahead of the pelvis along the fall; chest arched back; chest yaw against the pelvis towards the thrown shoulder
    lead: f32, arch: f32, twist: f32, /// 0..1 along `shove`
    go: f32, /// head: nod against the throw
    nod: f32, /// 0..1: arms thrown, one foot stepping, limbs trailing upwards in a drop, legs and arms at rest on the ground
    fling: f32, step: f32, trail: f32, legs: f32, arms: f32, /// legs whipping up when the body lands
    whip: f32, limp: f32 }
type C = &'static [(f32, f32)];
/// tip, hip height, knees, chest lead, chest arch, twist, go, nod; last: moment the body is down.
struct Keys { tip: C, high: C, knee: C, lead: C, arch: C, twist: C, go: C, nod: C, down: f32 }
const FORWARD: Keys = Keys { down: 0.72,
    tip: &[(0.0, 0.0), (0.12, 0.05), (0.40, 0.14), (0.54, 0.42), (0.72, 1.0), (0.79, 0.97), (0.90, 1.0)],
    high: &[(0.0, 0.95), (0.10, 0.88), (0.24, 0.70), (0.38, 0.50), (0.48, 0.47), (0.72, 0.145), (0.79, 0.170), (0.90, 0.135)],
    knee: &[(0.0, 0.0), (0.34, 1.0)], lead: &[(0.0, 0.0), (0.08, 0.34), (0.24, 0.04), (0.44, 0.34), (0.70, -0.10), (0.86, 0.0)],
    arch: &[(0.0, 0.0), (0.07, 0.18), (0.26, 0.0), (0.72, 0.12), (0.90, -0.03)], twist: &[(0.0, 0.0), (0.09, 0.50), (0.30, 0.22), (0.66, 0.0)],
    go: &[(0.0, 0.0), (0.40, 0.45), (0.72, 0.95), (0.90, 1.0)], nod: &[(0.0, 0.0), (0.07, 0.34), (0.26, -0.40), (0.60, 0.10), (0.80, 0.0)] };
const TUMBLE: Keys = Keys { down: 0.50,
    tip: &[(0.0, 0.0), (0.10, 0.10), (0.30, 0.50), (0.50, 1.04), (0.60, 0.96), (0.74, 1.0)],
    high: &[(0.0, 0.95), (0.12, 0.86), (0.30, 0.56), (0.50, 0.150), (0.59, 0.21), (0.74, 0.135)],
    knee: &[(0.0, 0.0), (0.16, 0.7), (0.36, 0.45)], lead: &[(0.0, 0.0), (0.09, 0.34), (0.30, 0.18), (0.50, -0.16), (0.74, 0.0)],
    arch: &[(0.0, 0.0), (0.30, -0.10), (0.50, 0.20), (0.74, -0.03)], twist: &[(0.0, 0.0), (0.12, 0.55), (0.40, 0.45), (0.74, 0.0)],
    go: &[(0.0, 0.0), (0.45, 0.8), (0.9, 1.0)], nod: &[(0.0, 0.0), (0.08, 0.25), (0.34, -0.45), (0.60, 0.0)] };
const BACK: Keys = Keys { down: 0.70,
    tip: &[(0.0, 0.0), (0.09, 0.10), (0.28, 0.17), (0.48, 0.42), (0.70, 1.0), (0.77, 0.965), (0.88, 1.0)],
    high: &[(0.0, 0.95), (0.09, 0.87), (0.24, 0.74), (0.46, 0.46), (0.68, 0.150), (0.75, 0.175), (0.88, 0.130)],
    knee: &[(0.0, 0.0), (0.44, 0.55)], lead: &[(0.0, 0.0), (0.08, 0.42), (0.24, 0.22), (0.46, -0.42), (0.70, 0.06), (0.84, 0.0)],
    arch: &[(0.0, 0.0)], twist: &[(0.0, 0.0), (0.09, 0.95), (0.28, 0.60), (0.68, 0.0)],
    go: &[(0.0, 0.0), (0.28, 0.55), (0.68, 0.97), (0.88, 1.0)], nod: &[(0.0, 0.0), (0.07, -0.42), (0.24, 0.30), (0.46, -0.50), (0.72, 0.18), (0.86, 0.0)] };
/// Shot in the chest at a run: the legs run out from under him.
const SWEPT: Keys = Keys { down: 0.56,
    tip: &[(0.0, 0.0), (0.09, 0.12), (0.28, 0.40), (0.56, 1.0), (0.63, 0.965), (0.76, 1.0)],
    high: &[(0.0, 0.95), (0.10, 0.90), (0.28, 0.68), (0.56, 0.150), (0.63, 0.190), (0.78, 0.130)],
    knee: &[(0.0, 0.0)], lead: &[(0.0, 0.0), (0.08, 0.42), (0.28, 0.12), (0.46, -0.16), (0.58, 0.06), (0.74, 0.0)],
    arch: &[(0.0, 0.0)], twist: &[(0.0, 0.0), (0.09, 0.85), (0.28, 0.45), (0.56, 0.0)],
    go: &[(0.0, 0.0), (0.56, 1.0)], nod: &[(0.0, 0.0), (0.07, -0.42), (0.24, 0.10), (0.44, -0.40), (0.60, 0.16), (0.74, 0.0)] };
const SIDE: Keys = Keys { down: 0.70,
    tip: &[(0.0, 0.0), (0.10, 0.10), (0.28, 0.18), (0.50, 0.46), (0.70, 1.0), (0.78, 0.96), (0.90, 1.0)],
    high: &[(0.0, 0.95), (0.10, 0.87), (0.26, 0.70), (0.48, 0.41), (0.70, 0.150), (0.78, 0.178), (0.90, 0.150)],
    knee: &[(0.0, 0.0), (0.12, 0.10), (0.40, 1.0)], lead: &[(0.0, 0.0), (0.08, 0.38), (0.26, 0.10), (0.48, -0.18), (0.70, 0.05), (0.84, 0.0)],
    arch: &[(0.0, 0.0), (0.30, -0.24), (0.90, -0.18)], twist: &[(0.0, 0.0), (0.09, 0.45), (0.34, 0.10), (0.60, 0.0)],
    go: &[(0.0, 0.0), (0.28, 0.5), (0.70, 0.95), (0.90, 1.0)], nod: &[(0.0, 0.0), (0.08, 0.12), (0.40, -0.30), (0.86, -0.30)] };
const CRUMPLE: Keys = Keys { down: 0.78,
    tip: &[(0.0, 0.0), (0.34, 0.05), (0.56, 0.34), (0.78, 1.0), (0.85, 0.965), (0.95, 1.0)],
    high: &[(0.0, 0.95), (0.16, 0.74), (0.30, 0.50), (0.36, 0.51), (0.46, 0.47), (0.78, 0.150), (0.85, 0.17), (0.95, 0.150)],
    knee: &[(0.0, 0.0), (0.28, 1.0)], lead: &[(0.0, 0.0)], arch: &[(0.0, 0.0), (0.30, -0.12), (0.52, -0.55), (0.82, -0.24)], twist: &[(0.0, 0.0)],
    go: &[(0.3, 0.0), (0.78, 1.0)], nod: &[(0.0, 0.0), (0.45, -0.30)] };
fn keys(k: Kind, swept: bool) -> &'static Keys { match k { Kind::Back if swept => &SWEPT, Kind::Forward => &FORWARD, Kind::Tumble => &TUMBLE, Kind::Back => &BACK, Kind::Side => &SIDE, Kind::Crumple => &CRUMPLE } }
/// Direction for the middle joint of a limb that keeps it `r` above the ground: swings out and up as far as it would sink. Straight up would be opposite to a kneeling knee, and flip it over the top.
fn clear(l: &Limb, root: Vec3, end: Vec3, pole: Vec3, out: Vec3, land: &dyn Fn(f32, f32) -> f32, r: f32) -> Vec3 {
    let mut pole = pole.normalize_or(Vec3::Y); for _ in 0..3 { let m = l.solve(root, end, pole).2; let low = land(m.x, m.z) + r - m.y; if low <= 0.0 { break } pole = pole.lerp(Vec3::Y * 0.8 + out, saturate(low * 5.0)) } pole
}
/// Falling speed of a drawn body that has reached the ground with its feet, m/s2.
const PULL: f32 = 22.0;
/// Hip height over the feet of a limp body in the air, and lying.
const AIR_HIPS: f32 = 0.94;
const LAID: f32 = 0.14;
/// Seconds a limp body takes to tip over in the air.
const TOPPLE: f32 = 0.62;

impl Fall {
    /// Decide how the body goes down: with the shot, plus its own speed, plus downhill.
    pub fn begin(b: Blow, ground: &dyn Fn(f32, f32) -> f32) -> Fall {
        let side = if b.seed > 0.5 { 1.0 } else { -1.0 }; let mom = vec2(b.vel.x, b.vel.z).clamp_length_max(8.0); let push = b.hit.map_or(Vec2::ZERO, |h| vec2(h.x, h.z).normalize_or_zero()); let mut f = Fall { side, power: b.power, ..Default::default() };
        let g = |p: Vec2| { let y = ground(p.x, p.y); if y.is_finite() { y.clamp(-0.6, 0.5) } else { 0.0 } }; let hill = if b.grounded { -vec2(g(vec2(0.5, 0.0)) - g(vec2(-0.5, 0.0)), g(vec2(0.0, 0.5)) - g(vec2(0.0, -0.5))).clamp_length_max(0.8) } else { Vec2::ZERO };
        // shot in the chest at a run: the chest stops, the legs run on
        let swept = push.dot(mom) < -2.2; let want = if swept { push } else { push + mom * 0.14 + hill * lerp(1.3, 0.4, smoothstep(2.0, 5.0, mom.length())) }; let fwd = vec2(0.0, -1.0);
        let (mut dir, kind) = if want.length() < 0.35 { (vec2(side, -0.25).normalize(), Kind::Crumple) } else { let d = want.normalize(); let a = d.angle_to(fwd).abs(); (d, if a < 1.05 { if mom.length() > 4.4 && mom.normalize().dot(d) > 0.4 { Kind::Tumble } else { Kind::Forward } } else if a > 2.0 { Kind::Back } else { Kind::Side }) };
        // at an angle to the shot, towards the shoulder that was hit; never so far that the back or the front no longer leads
        if push != Vec2::ZERO && matches!(kind, Kind::Back | Kind::Forward) { let by = side * if kind == Kind::Back { -0.42 } else { 0.42 }; let d = rot2(dir, by); let a = d.angle_to(fwd).abs(); if if kind == Kind::Back { a > 2.1 } else { a < 1.0 } { dir = d } }
        // yaw that brings the front, the back or a flank square onto the fall direction; +yaw turns left
        let yaw = (-dir.x).atan2(-dir.y); f.turn = match kind { Kind::Forward | Kind::Tumble => yaw, Kind::Back => wrap_angle(yaw - PI), _ => { f.side = if yaw > 0.0 { -1.0 } else { 1.0 }; wrap_angle(yaw + f.side * PI * 0.5) } };
        f.dir = dir; f.kind = kind; f.down = keys(kind, swept).down; f.swept = swept; f.speed = mom.length(); f.glide = mom * 0.20; f.shove = dir * (match kind { Kind::Back => 0.30, Kind::Forward => 0.24, Kind::Side => 0.24, Kind::Tumble => 0.10, Kind::Crumple => 0.08 } * lerp(0.7, 1.4, f.power));
        if !b.grounded { f.air = Some(0.0); f.shove = Vec2::ZERO; f.glide = Vec2::ZERO; f.start = match b.from { Base::Mode(MoveMode::Skydive) => 0.80, _ => 0.0 }; if f.start > 0.0 { f.kind = Kind::Tumble; f.dir = fwd; f.turn = 0.0 } if f.kind == Kind::Crumple { f.kind = Kind::Side } }
        f.rest(ground); f
    }
    /// The plane the body will lie on, and how far it may travel before a wall or a ledge. On a steep slope he stops while all of him still lies on ground the
    /// animator is told about (0.7 m up, 0.9 m down). Called once at the start and at every landing.
    fn rest(&mut self, ground: &dyn Fn(f32, f32) -> f32) {
        let g = |p: Vec2| { let y = ground(p.x, p.y); if y.is_finite() { y.clamp(-1.4, 1.2) } else { 0.0 } }; let grad = |r: f32, o: Vec2| vec2(g(o + vec2(r, 0.0)) - g(o - vec2(r, 0.0)), g(o + vec2(0.0, r)) - g(o - vec2(0.0, r))) / (2.0 * r);
        let c = g(Vec2::ZERO); let end = self.shove + self.glide; let far = end.length(); if far > 0.01 { let way = end / far; let slope = grad(0.4, Vec2::ZERO).dot(way); for k in 1..=12 { let d = (far + 0.7) * k as f32 / 12.0; let y = g(way * d) - c; let steep = !(-0.85..0.60).contains(&y); if steep || (y - slope.clamp(-0.8, 0.8) * d).abs() > 0.45 && y.abs() > 0.45 { let run = ((d - if steep { 0.75 } else { 0.95 }) / far).clamp(0.0, 1.0); self.shove *= run; self.glide *= run; break } } }
        let at = self.shove + self.glide; self.shove += place(ground, at, self.dir) - at; self.bed.wake();
        let at = self.shove + self.glide; let gr = grad(0.45, at).clamp_length_max(0.9); self.h = g(at) - gr.dot(at); self.g = gr; self.n = vec3(-gr.x, 1.0, -gr.y).normalize();
    }
    /// Bend the fallen body to the ground that is really under it. `v` and `t` as in `pose`.
    pub fn settle(&mut self, rig: &mut Rig, v: Vec3, t: f32, ground: &dyn Fn(f32, f32) -> f32, dt: f32) {
        if self.air.is_some() { return } let (h, g) = (self.h, self.g); let t = t - self.drop.map_or(0.0, |d| d[3]); self.bed.settle(rig, self.laid, t < 1.4, v, &|x, z| h + g.x * x + g.y * z, ground, dt);
    }
    /// He lies, and has asked for the ground under him for the last time.
    pub fn asleep(&self) -> bool { self.air.is_none() && self.laid >= 1.0 && self.bed.asleep() }
    /// Follow the root: does it still fall, has it landed.
    pub fn track(&mut self, grounded: bool, v: Vec3, started: bool, ground: &dyn Fn(f32, f32) -> f32, dt: f32) {
        if started && self.air.is_none() { self.went += vec2(v.x, v.z) * dt }
        match (self.air, grounded) {
            (Some(t), false) => { self.air = Some(t + dt); let at = self.drop.map_or(0.0, |d| d[3]); self.drop = Some([0.0, 0.0, (-v.y).clamp(0.0, 30.0), at]) }
            (Some(t), true) => { let tip = self.air_tip(t); let (vy, at) = self.drop.map_or((2.0, 0.0), |d| (d[2].max(2.0), d[3])); self.air = None; self.went = Vec2::ZERO; self.shove = self.dir * 0.12; self.rest(ground); self.drop = Some([tip, AIR_HIPS, vy, at]) }
            // the ground under a body went away: it stays as it lies and drops with the root
            _ => {}
        }
    }
    fn air_tip(&self, t: f32) -> f32 { lerp(self.start, 0.92, smoothstep(0.0, TOPPLE * (1.0 - 0.5 * self.start), t)) }
    fn now(&self, t: f32, vy: f32) -> Now {
        if let Some(a) = self.air { let tip = self.air_tip(a); let hit = window(a, 0.0, 0.09, 0.16, 0.45); return Now { tip, high: AIR_HIPS, knee: 0.0, lead: 0.30 * hit, arch: if matches!(self.kind, Kind::Back) { 0.22 } else { -0.12 } * smoothstep(0.1, 0.6, a), twist: 0.6 * hit, nod: 0.0, fling: hit, trail: smoothstep(0.08, 0.40, a) * smoothstep(-2.0, 5.0, -vy).max(0.45), limp: smoothstep(0.1, 0.5, a), ..Default::default() } }
        let front = matches!(self.kind, Kind::Forward | Kind::Tumble);
        if let Some([tip0, high0, v, at]) = self.drop { // the feet have landed, the rest still falls: down with the speed it had, one bounce
            let t = t - at; let d = high0 - LAID; let tc = (-v + (v * v + 2.0 * PULL * d).sqrt()) / PULL; let p = (v * t + 0.5 * PULL * t * t) / d; let hop = 0.030 + 0.0045 * v; let th = (8.0 * hop / PULL).sqrt(); let u = (t - tc) / th; let up = if u > 0.0 && u < 1.0 { 4.0 * hop * u * (1.0 - u) } else { 0.0 };
            let tip = if p < 1.0 { lerp(tip0, 1.0, p) } else { 1.0 }; let legs = saturate(smoothstep(0.35, 1.0, tip) * p.min(1.0) + smoothstep(tc, tc + 0.08, t)); return Now { tip, high: if p < 1.0 { high0 - d * p } else { LAID + up }, knee: 0.35 * window(t, 0.0, tc * 0.6, tc, tc + 0.2), arch: 0.10 * window(t, tc * 0.5, tc, tc + 0.05, tc + 0.3), go: smoothstep(0.0, tc + 0.3, t), trail: 1.0 - smoothstep(0.0, tc + 0.10, t), legs, arms: smoothstep(tc * 0.4, tc + 0.10, t), whip: window(t, tc * 0.7, tc + 0.06, tc + 0.10, tc + 0.32) * (0.08 + 0.008 * v), limp: 1.0, ..Default::default() } }
        let k = keys(self.kind, self.swept); let tip = curve(k.tip, t); let hit = lerp(0.75, 1.25, self.power); let d = self.down;
        Now { tip, high: curve(k.high, t), knee: curve(k.knee, t), lead: curve(k.lead, t) * lerp(hit, 1.0, smoothstep(0.1, 0.4, t)), arch: curve(k.arch, t), twist: curve(k.twist, t) * hit, go: curve(k.go, t), nod: curve(k.nod, t), fling: window(t, 0.0, 0.10, 0.20, 0.50), step: smoothstep(0.03, 0.22, t), trail: 0.0,
            legs: if matches!(self.kind, Kind::Side | Kind::Crumple) { smoothstep(0.18, 0.92, tip) } else { smoothstep(0.35, 1.0, tip) }, arms: if front { smoothstep(0.38, 0.95, tip) } else { smoothstep(d - if self.kind == Kind::Back { 0.26 } else { 0.16 }, d + 0.05, t) }, whip: match self.kind { Kind::Back => window(t, d - 0.18, d, d + 0.03, d + 0.20) * 0.13, Kind::Tumble => window(t, d - 0.18, d, d + 0.03, d + 0.22) * 0.24, _ => 0.0 }, limp: smoothstep(0.05, 0.55, t) }
    }
    /// `v` velocity of the root, `t` seconds since the elimination. Writes the whole rig.
    pub fn pose(&mut self, rig: &mut Rig, v: Vec3, t: f32) {
        use Kind::*; if self.air.is_some() { self.landed_at(t) } let m = self.now(t, v.y); self.laid = m.legs; let f = &*self; let k = f.side; let t = t - f.drop.map_or(0.0, |d| d[3]); let lie = m.legs; let limp = m.limp; let tip = m.tip;
        let land = |x: f32, z: f32| if f.air.is_some() { -9.0 } else { f.h + f.g.x * x + f.g.y * z };
        // his own speed runs out like a slide: fast at first; what the root still does itself is not drawn twice
        let far = f.glide.length(); let slid = if far > 0.02 && f.air.is_none() { let way = f.glide / far; let s = far * (1.0 - (-t * f.speed.max(1.0) / far * 0.9).exp()); way * (s - f.went.dot(way).clamp(0.0, s)) } else { Vec2::ZERO }; let s = slid + f.shove * m.go; rig.hp = vec3(s.x, if f.air.is_some() { 0.0 } else { land(s.x, s.y) } + m.high, s.y);
        let slope = if f.air.is_some() { Quat::IDENTITY } else { nlerp(Quat::IDENTITY, Quat::from_rotation_arc(Vec3::Y, f.n), smoothstep(0.1, 1.0, tip)) }; let turned = f.turn * smoothstep(0.0, 0.6, tip); let q = slope * tilt(f.dir * (tip * PI * 0.5)) * ry(turned); let flank = matches!(f.kind, Side | Crumple); let front = matches!(f.kind, Forward | Tumble);
        // knees folding under a still-upright body tip the pelvis back a little; the thrown shoulder pulls the pelvis round behind it
        let tw = m.twist * -k; let hq = q * rx(0.20 * m.knee * (1.0 - tip)) * ry(if flank { -k * 0.30 } else { k * 0.10 } * lie + tw * 0.35); let cq = tilt(f.dir * m.lead) * q * rx(m.arch) * ry(if flank { -k * 0.45 } else { -k * 0.10 } * lie + tw) * rz(k * 0.08 * lie);
        let loll = smoothstep(0.35, 1.0, tip); let head = if front { cq * ry(k * 1.02 * loll - tw * 0.5) * rx(m.nod + 0.06 * loll) } else if flank { cq * ry(-tw * 0.4) * rx(m.nod) * rz(-k * 0.20 * loll) } else { cq * ry(-tw * 0.5) * rx(m.nod) * ry(k * 0.65 * loll) * rx(0.10 * loll) }; rig.set_torso(hq, cq, head); let to = rig.torso();
        let yaw0 = ry(f.turn * 0.25); let catch = if matches!(f.kind, Back | Side) && !f.swept && f.drop.is_none() { m.step } else { 0.0 };
        for s in 0..2 { let g = sgn(s); let near = g == k; // `near`: the ground side of a side fall, the bent-leg side otherwise
            // --- legs: stay where they stood until the body has gone past them, then follow it down. One foot steps after the weight, and does not catch it
            let mut st = yaw0 * vec3(g * 0.13, 0.0, if s == L { -0.09 } else { 0.10 }) - vec3(f.went.x, 0.0, f.went.y); let behind = if f.swept { slid.length() * 1.25 } else { (slid.length() - 0.42).max(0.0) }; if far > 0.02 { let w = f.glide / far * behind; st += vec3(w.x, 0.0, w.y) }
            // cut down at a run, the foot that was swinging clears the ground before it lands
            let mut lift = if f.swept { 0.10 * window(t, -0.01, 0.03, 0.09, 0.24) } else { 0.0 }; if near { // on a side fall the foot slips out from under him again: left outside, the leg would have to swing round under the hips at the last moment
                let c = f.dir * if f.kind == Side { 0.26 * catch * (1.0 - smoothstep(0.20, 0.44, t)) - 0.22 * smoothstep(0.24, 0.52, t) } else if f.kind == Crumple { -0.26 * smoothstep(0.34, 0.60, t) } else { 0.34 * catch }; st += vec3(c.x, 0.0, c.y); lift += 0.09 * (catch * PI).sin() }
            let st = vec3(st.x, if f.air.is_some() { 0.0 } else { land(st.x, st.z) } + 0.09 + lift, st.z); let kn = vec3(st.x + rig.hp.x * 0.6, 0.0, 0.0) + yaw0 * vec3(0.0, 0.0, 0.34) + vec3(0.0, 0.0, rig.hp.z * 0.6); let kn = vec3(kn.x, if f.air.is_some() { 0.0 } else { land(kn.x, kn.z) } + 0.12, kn.z);
            let (o, foot, out) = match f.kind { Forward => if near { (vec3(g * 0.21, -0.66, -0.02), rx(-1.25) * ry(-g * 0.5), 0.9) } else { (vec3(g * 0.10, -0.83, -0.04), rx(-1.30) * ry(g * 0.35), 0.15) }, Tumble => if near { (vec3(g * 0.17, -0.78, -0.03), rx(-1.30) * ry(-g * 0.4), 0.5) } else { (vec3(g * 0.13, -0.70, 0.02), rx(-1.20) * ry(g * 0.3), 0.7) },
                Back => if near { (vec3(g * 0.17, -0.56, 0.035), rx(-1.40), 0.45) } else { (vec3(g * 0.14, -0.84, 0.045), rx(-0.62) * ry(-g * 0.65), 0.5) }, _ => if near { (vec3(g * 0.05, -0.66, 0.30), rx(-0.65), 0.1) } else { (vec3(g * 0.05, -0.60, 0.0), rx(-0.65), 0.1) } };
            // limp in the air: hanging from the hips, trailing behind the drop
            let hang = rig.hp + q * vec3(g * 0.13, if near { -0.70 } else { -0.80 }, if front { 0.16 } else { -0.16 }) + Vec3::Y * (0.24 * m.trail * tip); let free = if f.air.is_some() { 1.0 } else { m.trail };
            let lp = rig.hp + q * o + Vec3::Y * m.whip; let fold = m.knee * match f.kind { Back => 0.0, Tumble => 0.35, _ => 1.0 }; let mut p = st.lerp(kn, fold).lerp(hang, free).lerp(lp, lie); p.y = p.y.max(land(p.x, p.z) + 0.07 + 0.02 * lie);
            let up = nlerp(nlerp(ry(-g * 0.12), rx(-1.1), fold), q * rx(-0.75), free); let fq = nlerp(up, q * foot, lie); let mut pole = (yaw0 * vec3(g * 0.2, 0.0, -1.0)).lerp(q * vec3(g * 0.25, 0.0, -1.0), free).lerp(q * if front { vec3(g, 0.0, 0.12 - 0.3 * out) } else { vec3(g * out, 0.0, -1.0) }, lie);
            if f.air.is_none() { let toe = p + fq * (bp([J::ToeL, J::ToeR][s]) - bp([J::FootL, J::FootR][s])); p.y += (land(toe.x, toe.z) + 0.025 - toe.y).max(0.0); let hip = rig.hp + hq * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); if m.high < 0.80 { pole = clear(&binds().leg[s], hip, p, pole, if flank { vec3(-f.dir.x, 0.0, -f.dir.y) } else { yaw0 * vec3(g, 0.0, 0.0) }, &land, 0.07) } }
            rig.foot[s] = FootT { p, q: fq, pole, toe: 0.0 };
            // --- arms: thrown by the hit (they lag behind the chest, the one at the hit shoulder flies out), then reaching for the ground or trailing the body
            let hit = near || flank; let fling = m.fling * if hit { 1.0 } else { 0.65 }; let reach = if front && f.drop.is_none() { smoothstep(f.down - 0.36, f.down - 0.10, t) } else { 0.0 };
            let hang = arm_fk(s, to.sh[s], nlerp(cq, Quat::IDENTITY, 0.5 * (1.0 - tip)), lerp(0.1, match f.kind { Back => if near { -0.55 } else { 1.05 }, Tumble => 1.4, Forward => -0.95, _ => 0.25 }, fling).max(if reach > 0.0 { lerp(-0.95, 1.35, reach) } else { -9.0 }), 0.22 + if hit { 1.20 } else { 0.35 } * fling + if f.kind == Back { 0.75 * smoothstep(0.15, 0.60, tip) } else { 0.0 }, lerp(0.75, 0.45, limp), 0.25, 0.3);
            let air = { let up = if flank && !near { Vec3::Y * 0.16 + cq * vec3(g * 0.10, 0.14, -0.30) } else { Vec3::Y * if near { 0.38 } else { 0.20 } + cq * vec3(g * if near { 0.30 } else { 0.40 }, 0.05, if front { 0.10 } else { -0.10 }) }; HandT { p: to.sh[s] + up, q: hand_rot(s, up + cq * vec3(0.0, 0.2, 0.0), cq * -Vec3::Z), pole: cq * vec3(g * 0.6, -0.8, 0.2), curl: 0.25 } }; let hang = hang.mix(&air, m.trail);
            let (h, kx, n) = match f.kind { Forward | Tumble => if near { (vec3(g * 0.20, 0.27, -0.055), vec3(-g * 0.15, 1.0, 0.0), -Vec3::Z) } else { (vec3(g * 0.23, if f.kind == Tumble { 0.16 } else { -0.40 }, -0.055), vec3(g * 0.25, if f.kind == Tumble { 1.0 } else { -1.0 }, 0.0), if f.kind == Tumble { -Vec3::Z } else { Vec3::Z }) },
                Back => if near { (vec3(g * 0.40, 0.14, 0.060), vec3(g * 0.8, 0.6, 0.0), -Vec3::Z) } else { (vec3(-g * 0.09, -0.27, -0.165), vec3(-g * 0.9, -0.3, 0.05), Vec3::Z) }, _ => if near { (vec3(g * 0.10, 0.10, -0.42), vec3(-g * 0.1, 0.15, -1.0), vec3(-g, 0.0, 0.0)) } else { (vec3(-g * 0.05, -0.24, -0.34), vec3(-g * 0.1, 0.15, -1.0), vec3(-g, 0.0, 0.0)) } };
            let mut lp = to.sh[s] + cq * h; lp.y = lp.y.max(land(lp.x, lp.z) + 0.05); let laid = HandT { p: lp, q: hand_rot(s, cq * kx, cq * n), pole: if front { cq * vec3(g * 1.0, -0.25, 0.25) } else if f.kind == Back { cq * vec3(g * 0.9, -0.5, 0.35) } else { cq * vec3(g * 0.2, -0.8, 0.4) + Vec3::Y * 0.3 }, curl: 0.35 };
            let mut h = hang.mix(&laid, m.arms); h.p.y = h.p.y.max(land(h.p.x, h.p.z) + 0.045);
            // no fingertip and no elbow in the ground: the hand is lifted, the elbow swings up as far as it would sink
            if m.high < 0.62 { let tip = h.p + h.q * (binds().h0[s] * 0.17); h.p.y += (land(tip.x, tip.z) + 0.02 - tip.y).max(0.0); h.pole = clear(&binds().arm[s], to.sh[s], h.p, h.pole, Vec3::ZERO, &land, 0.06) } rig.hand[s] = h; }
    }
    /// In the air the ground clock starts over at every frame, so that it reads zero at the landing.
    fn landed_at(&mut self, t: f32) { if let Some(d) = &mut self.drop { d[3] = t } }
}
