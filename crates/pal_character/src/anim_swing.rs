//! The two-way swing of the pickaxe: one U-shaped arc from high right through the front to high left, the next one back the same way. The blunt face of the maul leads
//! both ways: once it is past the middle the wrists roll the haft over, half a turn by the end of the blow, and there the tool goes through a small loop into the next one.
//! It never stands still. Everything hangs on the time of the swing: the place on the arc (+1 high right, 0 in front, -1 high left), the roll, and the loop. Hips run
//! ahead of the hands, the chest a little less.
use super::anim_math::*;
use pal_core::{math::*, *};
use std::f32::consts::PI;

/// Place on the arc over the time of a swing (`along`): how far it goes, and how much of its speed lies in the middle (two ways). Found by a search over all numbers here for: hammer
/// never slower than a third of its top speed, blunt face within 30 degrees of its way, looking straight ahead at both ends with the haft upright beside the shoulder, clear of the head, arms long enough.
const FAR: f32 = 1.14;
const PUSH: f32 = 0.88;
const SNAP: f32 = 0.08;
/// The loop at the end: when (fraction of the swing), how wide (rad), half its length (fraction).
const END: f32 = 0.80;
const WIDE: f32 = 0.508;
const HALF: f32 = 0.17;
/// The roll of the haft, half a turn: starts past the middle and is done a frame before the end of the arc.
const ROLL_FROM: f32 = 0.28;
/// How far the tool runs on after the last blow of a row, fraction of a swing.
const RUN_ON: f32 = 0.06;
/// How far he bows into the blow, and leans back before it. The shapes shots can hit follow the same two curves (`StrikeStep::lean`, `carried`).
const BOW: &[(f32, f32)] = &[(0.10, 0.0), (0.20, 0.45), (0.25, 0.80), (super::SWING_HIT_T, 0.96), (0.37, 1.0), (0.45, 0.95), (0.55, 0.75), (0.67, 0.42), (0.80, 0.09), (0.92, 0.0)];
const DRAW: &[(f32, f32)] = &[(0.0, 0.3), (0.14, 1.0), (0.24, 0.4), (super::SWING_HIT_T, 0.0), (0.80, 0.0), (1.0, 0.3)];
/// When the head would go sideways with the follow-through (`counter`).
const LATE: &[(f32, f32)] = &[(0.24, 0.0), (0.40, 1.0), (0.56, 1.0), (0.68, 0.95), (0.80, 0.45), (0.94, 0.0)];
/// Fractions of the swing by which hips and chest are ahead of the hands.
const AHEAD: (f32, f32) = (0.10, 0.06);
/// Of a first blow: until then the hands come up from the carry.
const RAISE: f32 = 0.26;
const RAISE_QUICK: f32 = 0.11;
/// Seconds he waits with the tool up for the next blow, and seconds of the calm way back to the carry.
const WAIT: f32 = 0.25;
const HOME: f32 = 0.62;
/// Height of the hammer at both ends of the free arc, and how far above the struck point the ends must lie at least (m).
const ENDS: f32 = 1.68;
const RISE: f32 = 0.42;
/// Palm to the point that strikes, in the frame of the tool as it is held (the maul looks along -Z).
pub const MAUL: Vec3 = Vec3::new(0.0, 0.432, -0.298);
pub const SPIKE: Vec3 = Vec3::new(0.0, 0.330, 0.367);

/// How fast the haft may turn in the fists, rad/s.
const SPIN: f32 = 15.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Swing { /// +1 from the right, -1 from the left
    pub side: f32, /// 0 at the carry, 1 in the swing or waiting for the next one
    pub on: f32, /// the first one of a row starts at the carry
    first: bool, /// there is something to hit: the hands are up sooner
    pub quick: bool, wait: f32, t: f32, /// how far the haft has turned in the right fist
    pub roll: f32, dt: f32, /// how far the tool ran on after the last blow (fraction of a swing)
    late: f32, /// how much higher the ends of the arc lie (m), so that a blow at a trunk is a U too with its lowest point where he strikes
    lift: f32 }

fn along(t: f32) -> f32 { let w = t - super::SWING_HIT_T; let w = w + SNAP * (2.0 * PI * w).sin() / (2.0 * PI); -FAR * (PUSH * (PI * w).sin()).tanh() / PUSH.tanh() }
fn haft(u: f32, lift: f32) -> Vec3 { vec3(u * (0.95 - 0.333 * u * u), -0.20 + (0.79 + 0.75 * lift) * u * u, -0.95 + 0.70 * u * u).normalize_or(Vec3::NEG_Z) }
fn palm(u: f32, lift: f32) -> Vec3 { vec3(0.045 + 0.36 * u, -0.13 + (0.18 + 0.7 * lift) * u * u, -0.446 + 0.25 * u * u) }
/// The tool at a place on the arc: palm from the chest, haft (towards the head), and the way the head goes in a blow from the right.
fn arc(u: f32, lift: f32) -> (Vec3, Vec3, Vec3) { let a = haft(u, lift); let at = |u: f32| palm(u, lift) + haft(u, lift) * 0.40; let way = at(u - 0.01) - at(u + 0.01); (palm(u, lift), a, (way - a * way.dot(a)).normalize_or(Vec3::NEG_X)) }
/// Frame of the tool from its haft and the look of the maul.
fn frame(a: Vec3, f: Vec3) -> Quat { Quat::from_mat3(&Mat3::from_cols(a.cross(-f), a, -f)) }
/// How the tool stands at the start of a blow.
pub fn wound(side: f32) -> Quat { let (_, a, f) = arc(side, 0.0); frame(a, f) * ry(if side < 0.0 { PI } else { 0.0 }) }

impl Swing {
    /// A new blow: from the other side while the tool is still up, from the right otherwise.
    pub fn begin(&mut self) { let up = self.ready(); self.side = if up { -self.side } else { 1.0 }; self.first = !up; if self.first && self.on <= 0.0 { self.roll = 0.0 } self.t = 0.0; self.wait = 0.0; self.on = 1.0 }
    /// What he strikes, `y` above his feet: both ends rise until they are `RISE` above it.
    /// High up they rise less: there the right forearm would go through his face.
    pub fn over(&mut self, y: f32, dt: f32) { let want = (y + RISE - ENDS).clamp(0.0, 0.36) * (1.0 - smoothstep(1.55, 1.8, y)); self.lift += (want - self.lift) * (1.0 - (-9.0 * dt).exp()) }
    /// Would a blow now go straight on from where the tool is?
    pub fn ready(&self) -> bool { self.on >= 1.0 && self.wait <= WAIT }
    /// `t` = 0..1 through the swing, `None` when he is not striking; `free` = his hands have nothing else to do.
    pub fn tick(&mut self, t: Option<f32>, free: bool, dt: f32) { self.dt = dt;
        if let Some(t) = t { self.t = t; self.wait = 0.0; if self.side == 0.0 { self.begin() } return }
        if !free { *self = Swing::default(); return } if self.on <= 0.0 { return }
        self.wait += dt; self.t = 1.0; self.late = RUN_ON * (1.0 - (-2.0 * self.wait / RUN_ON).exp()); if self.wait > WAIT { self.on = (self.on - dt / HOME).max(0.0) } if self.on <= 0.0 { *self = Swing::default() }
    }
    /// The haft goes on turning in the fist from where it was, never the long way round and never in a jump.
    pub fn settle(&mut self, roll: f32) -> f32 { let d = wrap_angle(roll - self.roll); self.roll += d.clamp(-SPIN * self.dt, SPIN * self.dt); self.roll }
    /// How much of hands and body belongs to the swing.
    pub fn weight(&self) -> f32 { if self.on <= 0.0 { 0.0 } else if self.on < 1.0 { ease(self.on) } else if self.first { smoothstep(0.0, if self.quick { RAISE_QUICK } else { RAISE }, self.t) } else { 1.0 } }
    /// Time on the arc: after the last blow the tool runs on a little instead of stopping dead, and a next blow takes that up.
    fn time(&self) -> f32 { self.t + self.late * if self.t >= 1.0 { 1.0 } else { 1.0 - smoothstep(0.0, 0.25, self.t) } }
    /// How far the haft may turn in the fist in one frame (rad). A first blow comes up from the carry in a tenth of a second: more then.
    pub fn slip(&self) -> f32 { if self.first && self.t < super::SWING_HIT_T { PI } else { 0.38 } }
    /// Is this the way up from the carry into a first blow?
    pub fn rising(&self) -> bool { self.first && self.t < super::SWING_HIT_T }
    /// A first blow, up to `t`?
    pub fn first(&self, t: f32) -> bool { self.first && self.t < t }
    /// Place on the arc, `ahead` of the hands. A first blow does not go up all the way; on the way home he lets the tool run a part of the way back down.
    pub fn place(&self, ahead: f32) -> f32 { let t = self.time() + ahead; let s = along(t) * if self.rising() { lerp(0.55, 1.0, smoothstep(0.0, 0.20, t)) } else { 1.0 }; self.side * lerp(s, 0.45, ease((1.0 - self.on) * 1.25)) }
    /// The tool, `ahead` of now: palm from the chest, and its frame.
    pub fn tool(&self, ahead: f32) -> (Vec3, Quat) {
        let t = self.time() + ahead; let (p, a, f) = arc(self.place(ahead), self.lift); let calm = self.on * self.on; let bump = |t: f32| t / HALF * (0.5 * (1.0 - t * t / (HALF * HALF))).exp();
        let tip = if self.rising() { 0.0 } else { WIDE * (bump(t - END) + bump(t - END + 1.0)) * calm };
        let roll = smoothstep(ROLL_FROM, END - 0.05, t) * PI; (p, frame(a, f) * rz(tip) * ry(if self.side < 0.0 { PI - roll } else { roll }))
    }
    /// How far the hips are over to one side only because of where the tool is (m): the trunk leans back by it, so that the head stays.
    pub fn sway(&self) -> f32 { 0.040 * self.place(AHEAD.0) * self.weight() * self.on * self.on }
    /// In the follow-through the trunk would fall over to the side the tool goes to: what he leans back by (rad), more on the move, because the hips sway less.
    pub fn counter(&self, moving: f32) -> f32 { self.side * curve(LATE, self.t) * lerp(0.045, 0.065, moving) * self.weight() * self.on * self.on }
    /// Chest yaw, chest forward lean, hip yaw, hip drop, weight forward (m), weight right (m), heel lift (rad; + right heel, - left).
    pub fn body(&self) -> [f32; 7] {
        let w = self.weight(); if w <= 0.0 { return [0.0; 7] } let (h, c) = (self.place(AHEAD.0), self.place(AHEAD.1)); let (low, draw) = (curve(BOW, self.t), curve(DRAW, self.t)); let calm = self.on * self.on;
        [-0.72 * c + 0.12 * low, 0.31 * low - 0.13 * draw, -0.42 * h, 0.012 + 0.115 * low, 0.09 * low - 0.045 * draw, 0.040 * h + 0.055 * low * self.side, -0.38 * (h.abs() - 0.25).max(0.0) * h.signum()].map(|x| x * w * calm)
    }
}
