//! Upper body: torso aim distribution, weapon-first two-hand posing for every `Hold`, and all action layers.
//! The weapon pose is solved first (relaxed / sprint / shouldered / sights) and both hands are IK'd onto it, so hands never leave the weapon unless an action says so.
use super::anim_gait::Stride;
use super::anim_math::*;
use super::anim_guns::*;
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Grip2 { /// palm up under a fore-end
    Cradle, /// around the strong hand
    Wrap, /// fist on a tool handle
    Handle, /// flat against the left edge of a board
    Edge }
/// Authored data for one way of holding an item. `[x, y, z, yaw, pitch, roll]` poses are relative to the chest joint, in the chest's yaw/lean frame.
#[derive(Clone, Copy)]
pub struct HoldDef {
    pub gun: bool, /// both hands on the item while relaxed / while sprinting
    pub two: bool, pub two_run: bool, /// chest yaw when shouldered (negative = right shoulder back)
    pub blade: f32, /// chest yaw while the item is only carried: at rest, and on top of the hips at a run
    pub turn: [f32; 2], /// in the sights: how far the head tilts onto the stock and how far the chin goes down
    pub cheek: [f32; 2], /// how much further up the grip the hand closes than on a pistol grip
    pub seat: f32, /// chest frame, while it is being loaded
    pub work: [f32; 6], /// grip relative to the right shoulder, aim frame
    pub aim: [f32; 3], /// eye -> grip: x offset, distance ahead
    pub ads: [f32; 2], pub sight: f32,
    pub relax: [f32; 6], pub sprint: [f32; 6], pub left: [f32; 3], pub grip2: Grip2, /// palm-to-axis distance (item half thickness)
    pub thick: f32, /// recoil peaks: back (m), pitch, yaw, roll (rad); spring frequency
    pub kick: [f32; 4], pub freq: f32,
}
const TOOL: HoldDef = HoldDef { gun: false, two: false, two_run: false, blade: -0.12, turn: [-0.042, 0.0], cheek: [0.16, 0.10], aim: [-0.055, -0.045, -0.315], ads: [0.0, -0.215], relax: [0.20, -0.10, -0.150, -0.20, 0.72, -0.12], sprint: [0.20, -0.07, -0.150, -0.25, 0.98, -0.14], work: [0.13, -0.045, -0.20, 0.30, 0.34, -0.38], left: [0.0, -0.15, 0.0], grip2: Grip2::Handle, thick: 0.022, kick: [0.0; 4], ..RIFLE };
const THROW: HoldDef = HoldDef { thick: 0.036, ..TOOL };
const USE: HoldDef = HoldDef { thick: 0.040, ..TOOL };
const PLAN: HoldDef = HoldDef { two: true, two_run: true, blade: -0.05, turn: [-0.0175, 0.0], cheek: [0.16, 0.10], relax: [0.11, -0.05, -0.31, 0.0, -0.45, 0.0], sprint: [0.11, -0.08, -0.26, 0.15, -0.35, 0.1], left: [-0.215, 0.0, 0.0], grip2: Grip2::Edge, thick: 0.012, ..TOOL };
pub fn def(h: Hold) -> &'static HoldDef { match h { Hold::Empty | Hold::Pickaxe => &TOOL, Hold::Rifle => &RIFLE, Hold::Shotgun => &SHOTGUN, Hold::Smg => &SMG, Hold::Pistol => &PISTOL, Hold::Sniper => &SNIPER, Hold::Throwable => &THROW, Hold::Consumable => &USE, Hold::BuildPlan => &PLAN, _ => &LAUNCHER } }

/// How the pick is carried: low beside the right thigh, head forward, maul down and away from him. One row each at rest (and walking), at a run, at a sprint and crouched:
/// the hand on the haft, from the right shoulder; turn of the tool (yaw, pitch, roll); how far the hand travels with the stride (right, up, forward); how far the tool tips with it; haft tipped forward in the palm; hand moved along the haft (negative = towards the head).
/// Found by search over whole strides with the real mesh: clear of face, neck, legs and coat, inside the wrist, and seen past the body from the player's camera.
type Carry = [f32; 12];
const CARRY: [Carry; 4] = [
    [0.17, -0.57, 0.07, -0.01, -1.38, -0.18, 0.01, 0.01, 0.09, 0.01, -0.10, -0.08],
    [0.18, -0.55, 0.01, 0.15, -1.20, -0.32, 0.01, 0.02, 0.16, 0.07, -0.30, -0.08],
    [0.22, -0.48, -0.09, -0.45, -1.20, 0.12, 0.00, 0.00, 0.21, 0.04, -0.25, 0.02],
    [0.27, -0.49, -0.16, -0.42, -0.72, -0.20, 0.01, 0.01, 0.07, 0.01, -0.25, -0.02],
];
/// How far he bends over when he crouches, radians on top of the ordinary lean: standing still, sneaking, behind a raised weapon; and the part of it the pelvis takes.
const HUNCH: [f32; 3] = [1.08, 1.08, 0.56];
const HUNCH_HIPS: f32 = 0.56;
/// Fraction of a `Swing` at which the pick connects. The simulation decides this (0.15 s of 0.50 s, pal_sim combat.rs); a test keeps the two equal.
pub const SWING_HIT_T: f32 = 0.30;
/// Fraction of a `Throw` at which the grenade leaves the hand (0.10 s of 0.45 s).
pub const THROW_RELEASE_T: f32 = 0.10 / 0.45;
/// How long the upper body holds when the pick connects, seconds: normal hit, weak point.
pub const HIT_STOP: [f32; 2] = [0.045, 0.065];

/// A blow with a known target. The maul face is laid on the point that was struck; how the haft lies is chosen so that the right hand can get there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Strike { /// the point, model space
    pub at: Vec3, /// roll of the haft about the blow, tilt of the head over it, blow coming in from the right: radians
    pub lie: Vec3, pub on: bool, pub fresh: bool, /// how far the point lies beyond the arms, metres: the back bends for it
    pub over: f32, /// time of the swing until which the maul stays on the point: on the run it springs back at once, or he would run into his own tool
    pub hold: f32, /// how far both hands slide down the haft for a point that is far away, metres; and how much of it at this moment of the swing
    pub slide: f32, pub slid: f32, up: f32, /// seconds since he picked this blow
    pub age: f32, /// the simulation moves him towards the point (`Animator::set_step`)
    pub led: bool }
/// When the tool is wound up and starts forward, for a blow at something: early enough that it can turn evenly all the way to the hit
pub const WOUND: f32 = 0.125;
/// Lean of the back in radians for every metre the point is out of reach
const LEAN: f32 = 1.6;
/// Maul face from the palm, in the frame of the tool as it is held (the maul looks along -Z).
const FACE: Vec3 = Vec3::new(0.0, 0.432, -0.298);
/// Right shoulder at the moment of the blow, from the point on the ground under the hips.
const BLOW_SH: Vec3 = Vec3::new(0.14, 1.32, -0.20);
/// His head at that moment; the blade trails behind the maul and must pass beside it.
const BLOW_HEAD: Vec3 = Vec3::new(0.0, 1.55, -0.26);
/// His head and legs as drawn last, and how far they already stand as they will at the hit (0..1)
pub type Around = (Vec3, [(Vec3, Vec3); 4], f32);
/// Farthest slide down the haft: the left hand is at its end then
const SLIDE: f32 = 0.09;
impl Strike {
    fn frame(at: Vec3, sh: Vec3, lie: Vec3) -> Quat { let u = at - sh; let b = vec3(u.x, u.y * 0.5 - 0.10 * u.length(), u.z).normalize_or(Vec3::NEG_Z); let s = ry(lie.z) * b; let up = (Vec3::Y - s * s.y).normalize_or(Vec3::Z);
        let q = Quat::from_mat3(&Mat3::from_cols(up.cross(-s), up, -s)); q * rz(lie.x) * rx(-lie.y) }
    /// Best lie for a target seen from the shoulder: hand at a strong distance in front of the body, haft as upright and square as that allows.
    /// Shoulder and head at the hit: he leans into a blow that is far away.
    fn body(foot: Vec3, over: f32) -> (Vec3, Vec3) { let (s, c) = (over * LEAN).sin_cos(); (BLOW_SH + foot + vec3(0.0, (c - 1.0) * 0.52, -0.52 * s), BLOW_HEAD + foot + vec3(0.0, (c - 1.0) * 0.72, -0.72 * s)) }
    fn choose(at: Vec3, foot: Vec3, over: f32, slide: f32, body: &Around, now: Option<Vec3>) -> (f32, Vec3) { let (sh, guess) = Self::body(foot, over); let head = guess.lerp(body.0, body.2 * 0.0); let wound = { let up = vec3(0.73, 0.43, 0.73).normalize(); let f = vec3(0.09, 0.55, -0.61); let f = (f - up * f.dot(up)).normalize(); Quat::from_mat3(&Mat3::from_cols(up.cross(-f), up, -f)) }; let mut best = (9e9f32, Vec3::ZERO);
        // all ways to hold it for a new blow; after that only those next to the present one
        let (na, nb, nc) = if now.is_some() { (3, 3, 3) } else { (6, 5, 5) }; for a in 0..na { for b in 0..nb { for c in 0..nc { let lie = match now { Some(n) => (n + vec3(a as f32 - 1.0, b as f32 - 1.0, c as f32 - 1.0) * vec3(0.14, 0.085, 0.13)).clamp(vec3(-0.42, 0.0, -1.04), vec3(1.68, 0.68, 0.0)), None => vec3(a as f32 * 0.42 - 0.42, b as f32 * 0.17, c as f32 * -0.26) }; let q = Self::frame(at, sh, lie); let w = at - q * FACE; let h = w - q * Vec3::Y * slide - sh; let tip = w + q * vec3(0.0, 0.330, 0.367); let mid = w + q * vec3(0.0, 0.40, 0.15); let near = tip.distance(head).min(mid.distance(head)); let r = h.length();
            let cost = (r - 0.44).abs() * 0.8 + (r - 0.485).max(0.0) * 30.0 + (0.27 - r).max(0.0) * 12.0 + (h.z + 0.14).max(0.0) * 8.0 + (-0.30 - h.x).max(0.0) * 4.0 + (-0.62 - h.y).max(0.0) * 3.0 + (q.angle_between(wound) - 1.75).max(0.0) * 2.5 + (0.42 - near).max(0.0) * 14.0 + ({ let f = w + q * vec3(0.0, -0.275, 0.0); (f.z - (sh.z - 0.22)).max(0.0) * saturate((foot.y + 1.02 - f.y) * 5.0) }) * 8.0 + { let mut c = 0.0; for (y, z) in [(-0.275f32, 0.0f32), (-0.06, 0.0), (0.22, 0.0), (0.42, 0.10)] { let x = w + q * vec3(0.0, y, z); for (a, b) in body.1 { let e = b - a; let d = x - a - e * ((x - a).dot(e) / e.length_squared().max(1e-6)).clamp(0.0, 1.0); c += (0.20 - d.length()).max(0.0) * 10.0 } } c } * body.2 + lie.x.abs() * 0.08 + lie.y * lie.y * 0.45 + lie.z * lie.z * 0.10; if cost < best.0 { best = (cost, lie) } } } }
        best }
    pub fn aim(&mut self, p: Option<Vec3>, foot: Vec3, dt: f32, body: &Around) { let Some(p) = p else { self.on = false; return };
        if !self.on { *self = Strike { at: p, on: true, fresh: true, lie: Vec3::ZERO, over: 0.0, hold: self.hold, slide: 0.0, slid: self.slid, up: self.up, age: 0.0, led: self.led } } else { let d = p - self.at; self.at += d.clamp_length_max(14.0 * dt) }
        self.over = ((self.at.distance(BLOW_SH + foot) - 0.84) * 1.15).clamp(0.0, 0.42); self.slide += (SLIDE * saturate((self.over - 0.12) / 0.16) - self.slide) * (1.0 - (-24.0 * dt).exp()); let (cost, mut want) = Self::choose(self.at, foot, self.over, self.slide, body, if self.fresh { None } else { Some(self.lie) });
        // running and stepping up to it the way he picked can become a bad one (hand at the shoulder): while the tool still goes back he may take the best of all
        if (self.led || self.hold < 0.35 && self.age < 0.06) && !self.fresh && self.age < WOUND && cost > 1.0 { let all = Self::choose(self.at, foot, self.over, self.slide, body, None); if all.0 < cost - 0.6 { want = all.1 } } self.age += dt;
        self.lie = if self.fresh { want } else { self.lie + (want - self.lie) * (1.0 - (-30.0 * dt).exp()) }; self.fresh = false }
    /// How much of the pose belongs to the target at time `t` of the swing.
    pub fn weight(&self, t: f32) -> f32 { let h = self.hold; { let u = saturate((t - WOUND) / (0.283 - WOUND)); (u * 0.65 + u * u * (3.0 - 2.0 * u) * 0.35) * (1.0 - smoothstep(h, h + 0.23, t)) } }
    /// How firmly the drawn arms are held to it: fully at the hit, whatever the smoothing before it left behind.
    pub fn pin(&self, t: f32) -> f32 { smoothstep(0.19, SWING_HIT_T - 0.03, t) * (1.0 - smoothstep(self.hold, self.hold + 0.15, t)) }
}
/// Where the left hand should be during hand-off actions.

/// Right-hand grip pose keys: grip position (chest space), handle axis (thumb side), strike axis (knuckle side).
type K9 = [(f32, [f32; 9])];
const SWING_A: &K9 = &[
    (0.00, [0.20, -0.16, -0.30, 0.10, 0.90, -0.42, -0.15, -0.40, -0.90]),
    (0.055, [0.26, 0.11, -0.16, 0.26, 0.87, 0.24, -0.16, 0.28, -0.95]),
    (0.135, [0.37, 0.21, 0.03, 0.73, 0.43, 0.73, 0.09, 0.55, -0.61]),
    (0.19, [0.24, 0.30, -0.02, 0.36, 0.50, 0.82, 0.12, 0.84, -0.52]),
    (0.255, [0.12, 0.22, -0.36, 0.08, 0.84, -0.52, -0.22, -0.44, -0.84]),
    (SWING_HIT_T, [0.01, 0.00, -0.45, -0.20, 0.42, -0.88, -0.38, -0.82, -0.32]),
    (0.38, [-0.10, 0.00, -0.44, -0.36, 0.49, -0.46, -0.35, -1.05, 0.08]),
    (0.56, [-0.26, -0.14, -0.38, -0.55, 0.12, -0.83, -0.30, -0.95, 0.06]),
    (0.76, [0.16, -0.24, -0.36, 0.22, 0.66, -0.68, 0.02, -0.68, -0.70]),
    (1.00, [0.20, -0.16, -0.30, 0.10, 0.90, -0.42, -0.15, -0.40, -0.90]),
];
/// Whole-body part of an action: chest yaw, chest forward lean, hip yaw, hip drop, weight forward (m), weight right (m), rear heel lift (rad).
/// The order is hips, then chest, then hands: every row's hip and chest keys come before the matching hand key.
type K7 = [(f32, [f32; 7])];
const SWING_BODY: &K7 = &[
    (0.0, [0.0; 7]),
    (0.115, [-0.68, -0.13, -0.30, 0.010, -0.055, 0.050, 0.0]),
    (0.18, [-0.50, -0.05, -0.10, 0.035, -0.010, 0.035, 0.05]),
    (0.245, [0.02, 0.16, 0.16, 0.085, 0.055, -0.005, 0.25]),
    (SWING_HIT_T, [0.32, 0.31, 0.24, 0.125, 0.090, -0.025, 0.42]),
    (0.38, [0.38, 0.37, 0.25, 0.135, 0.100, -0.035, 0.45]),
    (0.57, [0.46, 0.27, 0.20, 0.095, 0.065, -0.040, 0.30]),
    (0.78, [0.17, 0.08, 0.06, 0.030, 0.020, -0.010, 0.05]),
    (1.0, [0.0; 7]),
];
/// Throw: palm position (chest space), knuckle direction, palm normal.
const THROW_K: &K9 = &[
    (0.00, [0.17, -0.10, -0.30, -0.15, 0.45, -0.90, -1.0, 0.1, 0.0]),
    (0.09, [0.35, 0.18, 0.12, 0.15, 0.95, 0.25, -0.2, 0.15, -1.0]),
    (0.13, [0.34, 0.26, 0.10, 0.15, 0.95, 0.20, -0.2, 0.15, -1.0]),
    (THROW_RELEASE_T, [0.17, 0.40, -0.43, 0.0, 0.70, -0.70, -0.1, -0.6, -0.8]),
    (0.40, [-0.06, -0.06, -0.46, -0.25, -0.65, -0.70, -0.3, -0.7, 0.6]),
    (0.60, [-0.12, -0.20, -0.35, -0.30, -0.60, -0.70, -0.5, -0.6, 0.5]),
    (1.00, [0.17, -0.10, -0.30, -0.15, 0.45, -0.90, -1.0, 0.1, 0.0]),
];
const THROW_BODY: &K7 = &[
    (0.0, [0.0; 7]),
    (0.10, [-0.72, -0.16, -0.32, 0.020, -0.060, 0.050, 0.0]),
    (0.15, [-0.44, -0.04, -0.06, 0.040, 0.0, 0.025, 0.10]),
    (THROW_RELEASE_T, [0.20, 0.19, 0.16, 0.055, 0.080, -0.020, 0.40]),
    (0.42, [0.48, 0.31, 0.22, 0.065, 0.100, -0.040, 0.50]),
    (0.66, [0.26, 0.15, 0.10, 0.030, 0.040, -0.015, 0.20]),
    (1.0, [0.0; 7]),
];

#[derive(Clone, Debug, Default)]
pub struct Upper { /// what this swing will hit, if anything
    pub strike: Strike,
    /// 0 low-ready .. 1 shouldered
    pub aimed: f32, pub since_fire: f32, pub act_time: f32, pub two: f32, back: Spring, pitch: Spring, yaw: Spring, roll: Spring, /// persistent "working on the weapon" weight, survives shell-by-shell restarts
    work: f32, look: f32, flip: bool,
    /// outputs for the lower body: extra hip yaw and drop requested by the action, weight transfer (right, forward), rear heel lift, 0..1 stance widening
    pub hip_yaw: f32, pub drop: f32, pub shift: Vec2, pub heel: f32, pub brace: f32,
    /// which item is in hand (tells the consumables and the two shotguns apart)
    /// how far he is in the full lean of the sprint; a blow takes him out of it at once
    pub drive: f32, pub item: Option<ItemKind>, /// its grip points and moving parts, when the app knows them
    pub gun: Option<GunRig>, /// trigger the finger was fitted to, and the bends that reach it
    finger: Option<(Vec3, [f32; 3])>, kept: f32, /// seconds left in which the arms move softly: he has just let go of a line
    pub loose: f32, ads_was: f32, sinks: bool, fast: f32, /// the gun is being thrown up for a shot
    pub up: bool,
    /// action progress as posed: runs behind the simulation's clock during a hit-stop, then catches up
    pub t: f32, last_t: f32, stop: f32, late: f32, jar: Spring,
    /// flinch: chest tip (right, forward) and twist
    fl: [Spring; 3],
    /// idle life: seconds at rest, blend weight, current fidget (progress < 0 = none), when the next one starts, how many so far, where the eyes rest
    rest: f32, pub idle: f32, fid: f32, next: f32, count: i32, kind: u8, gaze: Vec2, pub seed: f32,
    /// at ease after the match: asked for this frame, and how far he has relaxed
    pub eased: bool, pub ease: f32,
}
/// Seconds one idle fidget takes.
const FIDGET: f32 = 2.4;
pub struct Ctx<'a> { pub i: &'a AnimInput, pub st: &'a Stride, pub time: f32, pub hip_yaw: f32, /// horizontal lean vector (model x, z), radians
    pub lean: Vec2, pub hip_roll: f32, pub left: Option<Vec3>, pub sight: Option<f32>, pub air: f32, pub vy: f32, /// landing compression 0..1
    pub squash: f32, /// airborne: +1 when the left leg leads, and how much forward travel the jump has
    pub lead: f32, pub go: f32 }

impl Upper {
    pub fn new() -> Upper { Upper { since_fire: 99.0, act_time: 99.0, fid: -1.0, next: 4.0, ..Default::default() } }
    /// A new action started.
    pub fn begin(&mut self, a: ActionKind, h: Hold, seq: u32) {
        self.act_time = 0.0; self.flip = seq % 2 == 1; self.last_t = 0.0; self.stop = 0.0; self.late = 0.0;
        if a == ActionKind::Fire { self.since_fire = 0.0; let d = def(h); let w = d.freq * TAU * 1.8; let j = hash2(seq as i32, 7, 3) * 2.0 - 1.0; let mut k = d.kick; if self.item == Some(ItemKind::TacShotgun) { k[0] *= 0.58; k[1] *= 0.5 }
            // aim is already shouldered by the time the round leaves; the kick is additive on top
            self.back.v += k[0] * w; self.pitch.v += k[1] * w; self.yaw.v += k[2] * w * j; self.roll.v += k[3] * w * (0.6 * j - 0.5); }
    }
    /// The pick connected: hold the upper body, rattle it, catch up before the action ends.
    pub fn contact(&mut self, crit: bool) { self.stop = HIT_STOP[crit as usize]; self.jar.v -= if crit { 9.0 } else { 6.5 }; }
    /// Knocked by something travelling along `d` (model space, any length); `k` 0..1.
    pub fn flinch(&mut self, d: Vec3, k: f32) { let d = d.normalize_or_zero(); let k = saturate(k) * 13.0; self.fl[0].v += d.x * k; self.fl[1].v += -d.z * k; self.fl[2].v += -d.x * k * 0.9 + if d.x.abs() < 0.3 { k * 0.35 } else { 0.0 }; for f in &mut self.fl { f.v = f.v.clamp(-15.0, 15.0) } }
    /// No fidgets and wandering eyes of its own: the menu brings its own.
    pub fn hush(&mut self) { self.rest = 0.0; }
    #[cfg(test)] pub fn count(&self) -> i32 { self.count }
    /// Idle life. Everything is a function of the seed and a counter, so replays match.
    fn idle(&mut self, i: &AnimInput, dt: f32) {
        let calm = i.mode == MoveMode::Ground && i.grounded && i.action == ActionKind::None && i.ads < 0.02 && self.aimed < 0.05 && vec2(i.vel_local.x, i.vel_local.z).length() < 0.25 && i.yaw_rate.abs() < 0.3 && !i.crouch;
        self.rest = if calm { self.rest + dt } else { 0.0 }; self.idle = damp(self.idle, if calm { smoothstep(0.2, 0.9, self.rest) } else { 0.0 }, if calm { 6.0 } else { 14.0 }, dt); let s = (self.seed * 1e4) as i32;
        if self.fid >= 0.0 { self.fid += dt / FIDGET; if self.fid >= 1.0 || (!calm && self.idle < 0.02) { self.fid = -1.0; self.next = self.rest + 5.0 + 6.0 * hash2(self.count, s, 5) } }
        else if !calm { self.next = 3.2 + 3.0 * hash2(self.count, s, 6) } else if self.rest > self.next { self.fid = 0.0; self.count += 1; self.kind = (hash2(self.count, s, 7) * 3.0) as u8; }
        let rest = (calm || i.action == ActionKind::Celebrate) && self.eased; self.eased = false; self.ease = damp(self.ease, rest as u8 as f32, if rest { 2.4 } else { 10.0 }, dt);
        // the eyes settle on one spot, then jump to the next; about half the time straight ahead
        let n = (self.rest / 1.9 + self.seed * 3.0) as i32; let g = if calm && hash2(n, s, 8) > 0.45 { vec2((hash2(n, s, 9) * 2.0 - 1.0) * 0.62, (hash2(n, s, 10) - 0.55) * 0.22) } else { Vec2::ZERO }; self.gaze += (g - self.gaze) * (1.0 - (-7.0 * dt).exp());
    }
    /// Trigger finger, angles of its two joints: straight along the housing while the gun is carried, on the trigger while aiming, a pull with every shot.
    /// How firmly the support hand is kept on the gun as it is drawn, 0..1.
    pub fn keep(&mut self, i: &AnimInput, stands: bool, dt: f32) -> f32 { let d = def(i.hold); let on = stands && d.gun && d.two && self.two > 0.98 && self.ease < 0.01 && matches!(i.action, ActionKind::None | ActionKind::Fire); self.kept = if self.up { 1.0 } else if on { (self.kept + 6.0 * dt).min(1.0) } else { 0.0 }; smoothstep(0.0, 1.0, self.kept) }
    pub fn trigger(&mut self, wt: Vec3, wq: Quat) -> Option<[f32; 3]> { let at = self.gun.as_ref()?.find(Role::Trigger).map_or(TRIGGER_USUAL, |t| t.1.pivot); if self.finger.is_none_or(|f| f.0 != at) { self.finger = Some((at, finger_on(wt + wq * (at + TRIGGER_FACE)))) } let f = self.finger?.1; let k = smoothstep(0.3, 0.9, self.aimed * (1.0 - self.work)); let pull = (1.0 - smoothstep(0.03, 0.10, self.since_fire)) * k; Some([f[0] * k + 0.04 * pull, lerp(0.15, f[1], k) + 0.22 * pull, f[2]]) }
    pub fn tick(&mut self, i: &AnimInput, sprint: f32, dt: f32) {
        self.strike.up = (self.strike.up - 1.6 * dt).max(0.0); let blow = i.action == ActionKind::Swing; self.drive = damp(self.drive, if blow { 0.0 } else { sprint }, if blow { 60.0 } else { 12.0 }, dt);
        let step = (i.action_t - self.last_t).max(0.0); self.last_t = i.action_t;
        if i.action == ActionKind::Swing { if self.stop > 0.0 { self.late += step.min((i.action_t - SWING_HIT_T).max(0.0)) * (self.stop / dt).min(1.0); self.stop -= dt } else { self.late *= (-11.0 * dt).exp() } } else { self.stop = 0.0; self.late = 0.0 }
        self.t = (i.action_t - self.late).max(0.0); self.brace = damp(self.brace, matches!(i.action, ActionKind::Swing | ActionKind::Throw) as u8 as f32, if matches!(i.action, ActionKind::Swing | ActionKind::Throw) { 16.0 } else { 2.2 }, dt); self.idle(i, dt);
        let d = def(i.hold); self.since_fire += dt; self.act_time += dt;
        self.up = d.gun && self.since_fire < 0.12; let want = d.gun && i.mode == MoveMode::Ground && (i.ads > 0.05 || self.since_fire < if sprint > 0.5 { 0.35 } else { 1.8 } || i.action == ActionKind::Fire || matches!(i.action, ActionKind::PumpCycle | ActionKind::BoltCycle));
        // leaving the sights the gun sinks with them, not only when they are gone
        self.loose = if self.up { 0.0 } else { (self.loose - dt).max(0.0) }; self.sinks = self.since_fire > 1.8 && (i.ads < self.ads_was || self.sinks && i.ads == self.ads_was); self.ads_was = i.ads;
        // a shot brings the gun up in three pictures, the whole arm on one straight way; faster than that the joints cannot follow and the barrel swings aside
        self.aimed = if want && self.up { (self.aimed + dt * if self.fast < 0.5 { 20.0 } else if matches!(i.hold, Hold::Shotgun | Hold::Sniper) { 26.0 } else { 17.5 }).min(1.0) } else { damp(self.aimed, if want && self.sinks { i.ads } else { want as u8 as f32 }, if want { 34.0 } else { lerp(5.5, 20.0, if i.crouch { 1.0 } else { 0.0 }) }, dt) };
        let work = matches!(i.action, ActionKind::Reload | ActionKind::ReloadShell); let edge = if i.action == ActionKind::Reload { smoothstep(0.0, 0.10, i.action_t) * (1.0 - smoothstep(0.90, 1.0, i.action_t)) } else { 1.0 };
        self.work = damp(self.work, if work { edge } else { 0.0 }, if work { 16.0 } else if i.action == ActionKind::Fire { 60.0 } else { 11.0 }, dt);
        let busy = matches!(i.action, ActionKind::Swing | ActionKind::Consume | ActionKind::Open); let off = matches!(i.action, ActionKind::Throw) || (i.action == ActionKind::Swap && i.action_t < 0.5);
        let two = if off { false } else if busy { true } else if self.aimed > 0.35 { true } else if sprint > 0.4 { d.two_run } else { d.two }; self.two = damp(self.two, two as u8 as f32, if busy { 40.0 } else { 14.0 }, dt);
        // a big step (hitch) must not explode the springs: substep once if needed
        let n = (dt * d.freq * 4.0).ceil().clamp(1.0, 4.0); for _ in 0..n as u32 { let h = dt / n; self.back.update(0.0, d.freq, 0.62, h); self.pitch.update(0.0, d.freq * 0.85, 0.55, h); self.yaw.update(0.0, d.freq * 0.8, 0.5, h); self.roll.update(0.0, d.freq, 0.45, h); self.jar.update(0.0, 10.0, 0.20, h); for f in &mut self.fl { f.update(0.0, 4.4, 0.60, h); } }
        for s in [&mut self.back, &mut self.pitch, &mut self.yaw, &mut self.roll] { s.x = s.x.clamp(-0.5, 0.5); }
        self.look = damp(self.look, (i.yaw_rate * 0.10).clamp(-0.45, 0.45), 8.0, dt);
        // lower-body requests
        let mut b = [0.0f32; 7]; let t = self.t; let grounded = i.grounded as u8 as f32;
        match i.action { ActionKind::Swing => b = curve_n(SWING_BODY, t), ActionKind::Throw => b = curve_n(THROW_BODY, t), ActionKind::Open => b[3] = 0.26 * window(t, 0.0, 0.35, 0.7, 1.0),
            ActionKind::Consume => { let w = self.use_window(t); match self.item { Some(ItemKind::Medkit) => { b[3] = 0.115 * w; b[2] = -0.10 * w } Some(ItemKind::Bandage) => b[3] = 0.035 * w, _ => { let c = curve(CELL_PRESS, t); b[3] = (0.02 + 0.05 * c) * w; b[4] = 0.02 * c * w } } } _ => {} }
        self.hip_yaw = b[2] * grounded; self.drop = b[3] * grounded; self.shift = vec2(b[5], b[4]) * grounded; self.heel = b[6] * grounded;
    }
    /// Hands come up in a quarter second and leave in a quarter second, however long the item takes.
    fn use_window(&self, t: f32) -> f32 { let left = if t > 0.02 { self.act_time * (1.0 / t - 1.0) } else { 9.0 }; smoothstep(0.0, 0.26, self.act_time) * smoothstep(0.0, 0.24, left) }
    /// Torso, head, arms and weapon. `rig.hp` must already be final.
    pub fn pose(&mut self, rig: &mut Rig, c: &Ctx) {
        let (i, st, d) = (c.i, c.st, def(c.i.hold)); let t = self.t; let aimed = self.aimed * (1.0 - self.work); let ads = saturate(i.ads) * aimed; let pitch = i.aim_pitch.clamp(-1.5, 1.5);
        let steady = 1.0 - 0.75 * ads - 0.35 * aimed * (1.0 - ads); let br = (c.time * TAU * lerp(0.26, 0.55, st.mv)).sin(); let breath = br * lerp(1.0, 0.45, ads) * (1.0 + 0.7 * self.ease); let idle = self.idle; let fid = if self.fid >= 0.0 { self.fid } else { 0.0 }; let fw = window(fid, 0.0, 0.22, 0.74, 1.0) * idle * (self.fid >= 0.0) as u8 as f32 * (1.0 - self.ease);
        // --- torso
        let mut chest_yaw = lerp(lerp(d.turn[0], c.hip_yaw * 0.42 + d.turn[1], st.mv), d.blade, aimed.max(self.work * 0.5)); chest_yaw = lerp(chest_yaw, c.hip_yaw * 0.75, st.sprint * (1.0 - aimed));
        // how much further than an unarmed man he turns his shoulders for this gun: the trunk still bends the way he faces, and both hands on a lid need him square to it
        let mut spare = if d.gun { lerp(lerp((d.turn[0] + 0.19).min(0.0), d.turn[1], st.mv), (d.blade + 0.55).min(0.0), aimed.max(self.work * 0.5)) * (1.0 - st.sprint * (1.0 - aimed)) } else { 0.0 };
        if i.action == ActionKind::Open { let w = window(t, 0.0, 0.25, 0.75, 1.0); chest_yaw -= spare * w; spare *= 1.0 - w }
        let counter = -st.pel_yaw * lerp(lerp(1.25, 1.50, st.sprint), 0.95, self.drive) * lerp(if d.two { 0.75 } else { 1.0 }, 0.25, aimed); let mut lean_fwd = lerp(0.02, 0.10, aimed) + 0.03 * (1.0 + aimed) + c.squash * 0.35; let mut twist = 0.0;
        let mut head_pitch = 0.0; let mut head_yaw = 0.0; let mut shrug = [0.0f32; 2]; let head_roll = -d.cheek[0] * ads * (1.0 - if d.blade < -0.5 { 0.7 } else if i.hold == Hold::Launcher { 0.3 } else { 0.0 } * saturate(self.look.abs() / 0.3)) - 0.07 * aimed; // whipping round, the cheek comes off the stock
        match i.action {
            ActionKind::Swing => { let b = curve_n(SWING_BODY, t); twist = b[0] * if self.flip { 0.88 } else { 1.0 }; lean_fwd += b[1] - self.jar.x * 0.16; if self.strike.on { let a = self.strike.at; let w = smoothstep(0.10, 0.28, t) * (1.0 - smoothstep(0.40, 0.85, t)); lean_fwd += w * (self.strike.over * LEAN + -0.06  + 0.40 * saturate((1.05 - a.y) / 0.8) - 0.20 * saturate((a.y - 1.6) / 0.6) * saturate((1.0 - vec2(a.x, a.z).length()) / 0.3)) } head_pitch -= 0.30 * window(t, 0.10, 0.28, 0.45, 0.85); shrug[R] = 0.18 * window(t, 0.0, 0.12, 0.20, 0.32) }
            ActionKind::Throw => { let b = curve_n(THROW_BODY, t); twist = b[0]; lean_fwd += b[1] }
            ActionKind::Open => { let w = window(t, 0.0, 0.35, 0.65, 1.0); lean_fwd += 0.50 * w; head_pitch -= 0.35 * w }
            ActionKind::Consume => { let w = self.use_window(t); let look = w * (1.0 - pitch.abs()).max(0.0); match self.item {
                Some(ItemKind::Bandage) => { let a = self.act_time * TAU * 1.3; lean_fwd += 0.10 * w; head_pitch -= 0.40 * look; head_yaw += 0.20 * look; twist = (0.10 + 0.03 * a.cos()) * w }
                Some(ItemKind::Medkit) => { let m = med(self.act_time, t); lean_fwd += (0.20 - 0.08 * m.dab) * w; head_pitch -= lerp(0.52, 0.26, m.dab) * look; head_yaw += lerp(0.0, if m.low { 0.22 } else { -0.32 }, m.dab) * look; twist = lerp(0.05, -0.10, m.dab) * w }
                _ => { let c = curve(CELL_PRESS, t); let hum = c * (self.act_time * 71.0).sin() * 0.010; let pop = window(t, 0.80, 0.86, 0.90, 1.0); lean_fwd += (0.05 + 0.13 * c + hum - 0.24 * pop) * w; head_pitch -= (0.34 - 0.42 * pop) * look; shrug = [0.16 * c * w - 0.05 * pop; 2] } } }
            ActionKind::PlacePiece | ActionKind::EditPiece => { twist = 0.12 * window(t, 0.0, 0.3, 0.5, 1.0) }
            _ => {}
        }
        if self.work > 0.01 { head_pitch -= 0.20 * self.work; lean_fwd += 0.04 * self.work }
        chest_yaw = (chest_yaw + twist).clamp(c.hip_yaw - 1.15, c.hip_yaw + 1.15);
        let kick_p = self.pitch.x * 0.30 + self.back.x * 0.6; let kick_y = -self.back.x * 0.9;
        let ap = pitch * lerp(0.26, 0.42, aimed); let lean = tilt(c.lean + vec2(self.fl[0].x, -self.fl[1].x) * lerp(1.0, 0.55, aimed)); if self.idle > 0.01 { let (y, p) = (self.gaze.x * idle, self.gaze.y * idle); head_yaw += y; head_pitch += p; chest_yaw += y * 0.16; } let f = &self.fl; chest_yaw += f[2].x * lerp(0.6, 0.3, aimed); if fw > 0.001 { let h = self.fidget_body(i.hold, fid, fw); head_pitch += h[0]; head_yaw += h[1]; chest_yaw += h[2]; lean_fwd += h[3]; shrug = [shrug[L] + h[4], shrug[R] + h[5]]; } let face = ry(chest_yaw + counter + kick_y);
        // crouched he is bent over with a round back, and comes up out of it for a blow or a throw; what an action adds to the lean counts less, he is down already
        let hunch = st.crouch * lerp(lerp(HUNCH[0], HUNCH[1], st.mv), HUNCH[2], self.aimed) * (1.0 - 0.55 * if matches!(i.action, ActionKind::Swing | ActionKind::Throw) { smoothstep(0.0, 0.22, t) * (1.0 - smoothstep(0.60, 1.0, t)) } else { 0.0 }); let hunch = (hunch - (-c.lean.y - 0.06).max(0.0)).max(0.0); /* out of a sprint he is leaning already */ let own = lean_fwd * (1.0 - 0.55 * hunch.min(1.0)); let ap = if pitch < 0.0 { ap * (1.0 - 0.55 * hunch.min(1.0)) } else { ap };
        let cq = lean * rx(ap + kick_p) * rx(-hunch) * face * ry(-spare) * rx(-own + lerp(0.010, 0.020, idle) * breath) * ry(spare) * rz(-c.hip_roll * 0.6 + st.sway * 0.4);
        let hq = tilt(c.lean * lerp(lerp(0.45, 0.68, st.sprint), 0.48, self.drive)) * rx(-hunch * HUNCH_HIPS) * ry(c.hip_yaw + st.pel_yaw) * rx(-0.05 - own * 0.30 - c.squash * 0.25 + ap * 0.10) * rz(c.hip_roll);
        let look_y = (self.look * (1.0 - aimed) + head_yaw).clamp(-0.75, 0.75); let head_roll = head_roll - self.fl[0].x * 0.5; let head_pitch = head_pitch - self.fl[1].x * 0.7; let hd = ry(look_y + kick_y * 0.3) * rx((pitch * 0.86 - 0.05 * hunch + head_pitch + kick_p * 0.5 - d.cheek[1] * ads).clamp(-1.25, 1.2)) * rz(head_roll) * rx(0.012 * breath);
        rig.set_torso(hq, cq, tilt(c.lean * lerp(0.15, 0.16, self.drive)) * hd); let to = rig.torso(); let air = c.air;
        rig.shrug = [vec2(0.02 + lerp(0.012, 0.026, idle) * breath + 0.10 * ads + air * 0.10 + shrug[L], 0.06 * aimed), vec2(0.02 + lerp(0.012, 0.026, idle) * breath + 0.13 * ads + air * 0.10 + shrug[R], 0.0)];
        // --- free arms: swing opposite to the legs, elbows close up on the forward stroke
        let sw = st.arm; let run = st.fold; let amp = lerp(lerp(0.24, 0.52, run), 1.30 + 0.28 * self.drive, st.sprint) * st.mv; let frame = nlerp(cq, lean * ry(lerp(chest_yaw, c.hip_yaw, 0.3)), 0.45);
        let tool = i.hold == Hold::Pickaxe; let free = |s: usize| { let k = if s == R { sw } else { -sw }; let carry = if s == R && i.hold != Hold::Empty { 1.0 } else { 0.0 }; let fore = k.max(0.0) * self.drive; let a = amp * (1.0 - lerp(0.42, 0.22, self.drive) * carry) * (1.0 - 0.34 * fore);
            let idle_flex = lerp(0.30 + 0.02 * breath, match i.hold { Hold::Pickaxe => 1.05, Hold::Empty => 0.3, _ => 1.45 }, carry); let flex = lerp(idle_flex, lerp(1.35, 1.58, st.sprint), run) + k * a * lerp(0.42, 0.24, st.sprint) - 0.40 * fore;
            let bias = lerp(lerp(0.03, 0.16, carry), lerp(-0.02, lerp(0.20, -0.02, carry), st.sprint), run); let low = st.crouch * (1.0 - carry); let (mut swing, mut abd, mut flex, mut inw) = (k * a * (1.0 - 0.35 * low) + bias + 0.42 * low, lerp(0.15, 0.25, run) + st.crouch * 0.12, flex + 0.75 * low, lerp(0.12, 0.38, run) + 0.10 * low);
            // airborne: opposite arm drives through on a running jump, both arms swing up on a standing one, then spread for balance on the way down
            if air > 0.0 { let up = smoothstep(-4.0, 4.0, c.vy); let drive = if s == R { c.lead } else { -c.lead }; let damp_ = 1.0 - 0.5 * carry; swing = lerp(swing, lerp(0.10 + 0.25 * drive * c.go, lerp(0.95, 0.15 + 0.85 * drive, c.go), up) * damp_, air); abd = lerp(abd, lerp(0.85, 0.32, up) * damp_ + 0.1, air); flex = lerp(flex, lerp(0.75, 1.15, up) + 0.3 * carry, air); inw = lerp(inw, 0.1, air); }
            arm_fk(s, to.sh[s], frame, swing, abd, flex.clamp(0.08, 2.2), inw, if carry > 0.0 { 1.0 } else { lerp(0.30, 0.72, run) }) };
        // --- weapon pose
        let rel = lean * ry(chest_yaw + counter * 0.8) * rx(-own * 0.6 - hunch * 0.30) * rx(pitch * 0.42); let from6 = |p: &[f32; 6]| (to.chest + rel * vec3(p[0], p[1], p[2]), rel * ry(-chest_yaw * 0.6) * ypr(p[3], p[4], p[5]));
        let bobv = vec3((TAU * st.ph).sin() * 0.012, -(2.0 * TAU * st.ph).cos() * 0.009, 0.0) * run * steady + vec3(0.0, 0.0035 * breath, 0.0) * steady;
        let (mut wp, mut wq) = from6(&d.relax); wp += ry(chest_yaw) * match i.hold { Hold::Launcher => vec3(0.0, -0.03, 0.02), Hold::Sniper => vec3(0.05, -0.16, -0.04), Hold::Shotgun => vec3(0.08, -0.12, 0.0), _ if d.two => vec3(0.09, -0.07, -0.05), _ => vec3(0.0, -0.05, -0.05) } * hunch; if i.hold == Hold::Shotgun { wq = wq * rx(-0.30 * hunch) } /* its long barrel would point at the crosshair */ if !self.up { self.fast = st.sprint } let fast = self.fast; // a shot out of a sprint starts from where the gun is, not on its way down to the walking hold
        if fast > 0.001 && (d.two_run || d.gun) { let (p, q) = from6(&d.sprint); let sway = (TAU * st.ph).cos() * st.mv; let q = q * ypr(sway * (0.10 + 0.10 * self.drive), sway * (0.05 + 0.04 * self.drive), sway * (0.08 + 0.05 * self.drive)); let p = p + rel * vec3(sway * (0.045 + 0.030 * self.drive), (2.0 * TAU * st.ph).cos() * -(0.012 + 0.010 * self.drive), sway * (0.02 + 0.025 * self.drive)); wp = wp.lerp(p, fast); wq = nlerp(wq, q, fast); }
        // at ease: the gun hangs from one hand beside the leg, muzzle to the ground; a launcher stays on the shoulder
        let low = if d.gun && i.hold != Hold::Launcher { ease(self.ease) } else { 0.0 };
        if low > 0.0 { let (p, y) = match i.hold { Hold::Sniper => (-0.72, 0.03), Hold::Pistol => (-1.05, -0.02), Hold::Smg => (-1.0, 0.0), _ => (-0.88, 0.0) }; wp = wp.lerp(to.sh[R] + frame * vec3(0.115, -0.50 + y + 0.003 * breath, -0.13), low); wq = nlerp(wq, frame * ypr(-0.10, p, 0.10), low); }
        let aim_q = rx(pitch);
        if aimed > 0.001 {
            let hip = to.sh[R] + aim_q * vec3(d.aim[0], d.aim[1], d.aim[2] + 0.05 * st.crouch * saturate(pitch / 0.5)); /* bent low and shooting upward the left arm is short: the gun comes closer */ let eye = to.eye + aim_q * vec3(d.ads[0], -c.sight.unwrap_or(d.sight), d.ads[1]); let p = hip.lerp(eye, ads); let a = if self.up { aimed } else { ease(aimed) }; wp = wp.lerp(p, a); wq = nlerp(wq, aim_q, a);
        }
        wp += aim_q * bobv;
        // recoil: straight back along the barrel, muzzle climbs about the shoulder
        let rq = ypr(self.yaw.x, self.pitch.x, self.roll.x); wp += wq * vec3(0.0, self.pitch.x * 0.045, self.back.x); wq = wq * rq;
        let frame_c = |v: Vec3| to.chest + rel * v;
        if self.work > 0.001 {
            let w = ease(self.work); let bump = if i.action == ActionKind::Reload { window(t, 0.72, 0.765, 0.775, 0.84) * 0.030 + window(t, 0.88, 0.915, 0.92, 0.97) * 0.012 } else { window(t, 0.02, 0.12, 0.13, 0.25) * 0.012 }; let jolt = if i.action == ActionKind::Reload { window(t, 0.24, 0.32, 0.34, 0.44) * 0.10 } else { 0.0 };
            let (o, r) = match i.hold { Hold::Pistol => (vec3(0.07, 0.03, -0.33), ypr(0.15, 0.42 - jolt, -0.30)), _ if i.action == ActionKind::ReloadShell => (vec3(0.13, -0.035, -0.20), ypr(0.42, 0.18, 0.55)), _ => (vec3(d.work[0], d.work[1], d.work[2]), ypr(d.work[3], d.work[4] - jolt, d.work[5])) };
            wp = wp.lerp(frame_c(o) + Vec3::Y * bump, w); wq = nlerp(wq, rel * ry(-chest_yaw * 0.6) * r, w);
        }
        match i.action {
            ActionKind::PumpCycle if d.gun => { let w = window(t, 0.08, 0.35, 0.45, 0.85); wq = wq * ypr(0.02 * w, 0.10 * w, -0.16 * w); wp += wq * vec3(0.0, -0.012 * w, 0.02 * w) }
            ActionKind::BoltCycle if d.gun => { let w = window(t, 0.05, 0.25, 0.7, 0.95); wq = wq * ypr(0.03 * w, 0.05 * w, 0.20 * w); wp += wq * vec3(0.0, -0.02 * w, -0.015 * w) }
            ActionKind::PlacePiece => { let w = window(t, 0.0, 0.25, 0.4, 1.0); wq = wq * ypr(-0.10 * w, 0.22 * w, 0.0); wp += rel * vec3(0.0, 0.02, 0.03) * w }
            ActionKind::Swap => { let w = 1.0 - smoothstep(0.12, 0.85, t); let (p, q) = (frame_c(vec3(0.25, -0.36, -0.02)), rel * ypr(0.1, -1.05, 0.1)); wp = wp.lerp(p, w); wq = nlerp(wq, q, w) }
            _ => {}
        }
        if fw > 0.001 && d.gun { let (o, r) = self.fidget_gun(i.hold, fid); wp += rel * (o * fw); wq = nlerp(wq, wq * r, fw); }
        // --- strong hand
        let b = binds(); let href = if d.gun { hand_rot(R, vec3(-0.13, -0.17, -0.97), vec3(-1.0, 0.0, 0.10)) } else { hand_rot(R, vec3(-0.08, -0.05, -1.0), vec3(-1.0, 0.0, 0.05)) };
        let low = self.gun.as_ref().and_then(|g| g.find(Role::Trigger)).map_or(0.0, |t| smoothstep(0.035, 0.0, t.1.pivot.y)); let href = Quat::from_rotation_x(-0.52 * low) * href; rig.wq = href.conjugate(); rig.wt = b.h0[R] * 0.078 + b.p0[R] * d.thick - rig.wq * Vec3::Y * grip_rise(d, self.gun.as_ref()); { let k = if i.action == ActionKind::Swing && self.strike.on { self.strike.slide * smoothstep(0.02, 0.16, t) * (1.0 - smoothstep(0.42, 0.80, t)) } else { 0.0 }; self.strike.slid += (k - self.strike.slid).clamp(-0.012, 0.018); rig.wt += rig.wq * Vec3::Y * self.strike.slid } let wt = rig.wt;
        let mut held = None;
        if tool { // carried on its own path beside the stride, not hung from the pumping forearm: a forearm that folds up brings the blade to his mouth
            let g = if i.action == ActionKind::Swing { smoothstep(0.0, 0.05, t) * (1.0 - smoothstep(0.78, 1.0, t)) } else { 0.0 };
            let mut k = [0.0; 12]; for (n, v) in k.iter_mut().enumerate() { *v = lerp(lerp(lerp(CARRY[0][n], CARRY[1][n], st.fold), CARRY[2][n], st.sprint), CARRY[3][n], saturate(st.crouch)) }
            rig.wq = rig.wq * rx(k[10] * (1.0 - g)); rig.wt += rig.wq * vec3(0.0, k[11] * (1.0 - g), 0.0); let go = sw * st.mv; let p = vec3(k[0] + k[6] * go, k[1] + k[7] * go.abs() + 0.004 * breath, k[2] - k[8] * go) + vec3(0.05, 0.10 * smoothstep(-4.0, 4.0, c.vy) + 0.03, -0.03) * air;
            let turn = if self.kind == 0 { fw * 0.20 * curve(&[(0.0, 0.0), (0.34, 1.0), (0.50, 1.0), (0.74, -0.5), (1.0, 0.0)], fid) } else { 0.0 }; let up = if self.kind == 0 { fw } else { fw * 0.6 };
            let level = (c.lean.length() - 0.50).max(0.0) * self.drive; held = Some((to.sh[R] + frame * (p + vec3(0.02, 0.05, -0.02) * up + vec3(0.0, 0.08, 0.0) * level), frame * ypr(k[3], k[4] + k[9] * go + level, k[5]) * ry(turn)));
        }
        let tuck = if d.gun { lerp(0.8, 1.0, smoothstep(0.25, 0.80, pitch)) * aimed } else { 0.0 }; // the elbow stays under the gun, so that he does not hide it from his own camera
        let on = |wp: Vec3, wq: Quat| { let q = (wq * href).normalize(); HandT { p: wp - q * wt, q, pole: rel * vec3(lerp(0.62, 0.10, tuck), -0.75, 0.30), curl: 1.0 } };
        let one_hand = !d.gun && !d.two || (d.gun && !d.two_run); // carried in the swinging arm when nothing else is going on
        let mut rh = if one_hand { let w = if d.gun { st.sprint * (1.0 - aimed) * (1.0 - self.work) } else { 1.0 }; on(wp, wq).mix(&free(R), w) } else { on(wp, wq) };
        if let Some((p, q)) = held { let q = (q * rig.wq.conjugate()).normalize(); rh = HandT { p: p - q * rig.wt, q, pole: frame * vec3(0.55, -0.35, 0.75), curl: 1.0 } }
        let swap_w = if i.action == ActionKind::Swap && one_hand { 1.0 - smoothstep(0.12, 0.85, t) } else { 0.0 }; if swap_w > 0.0 { rh = rh.mix(&on(wp, wq), swap_w) }
        let mut lh = free(L); let mut lw = self.two * if d.gun { 1.0 - ease(self.ease) } else { 1.0 }; let mut grip2 = d.grip2; let af = ry(chest_yaw * 0.25) * rx(pitch * 0.62);
        let key_hand = |k: &[f32; 9]| { let (p, h, n) = (vec3(k[0], k[1], k[2]), vec3(k[3], k[4], k[5]), vec3(k[6], k[7], k[8])); let q = hand_rot(R, af * h, af * n); HandT { p: to.chest + af * p - q * wt, q, pole: af * vec3(0.75, -0.55, 0.45), curl: 1.0 } };
        match i.action {
            ActionKind::Swing => { let carry = rh; let t0 = t; let t = if self.strike.on && t < SWING_HIT_T { t.min(WOUND) } else { t }; let mut k = curve_n(SWING_A, t); if self.flip { k[0] -= 0.02; k[3] *= 0.8; k[1] += 0.015 } let (p, ax, st_) = (vec3(k[0], k[1], k[2]), vec3(k[3], k[4], k[5]).normalize(), vec3(k[6], k[7], k[8])); let q = ry(chest_yaw) * rx(self.jar.x) * ry(-chest_yaw) * hand_rot(R, af * st_, af * ax.cross(st_)); let h = HandT { p: to.chest + af * p - q * wt, q, pole: af * vec3(0.85, -0.45, 0.35), curl: 1.0 }; rh = rh.mix(&h, smoothstep(0.0, 0.10, t) * (1.0 - smoothstep(0.80, 1.0, t))); let t = t0;
                let ready = { let (ax, st_) = (vec3(0.26, 0.74, -0.62).normalize(), vec3(0.05, -0.62, -0.78)); let up = ax; let f = (st_ - up * st_.dot(up)).normalize(); let tq = af * Quat::from_mat3(&Mat3::from_cols(up.cross(-f), up, -f)); let q = (tq * rig.wq.conjugate()).normalize(); HandT { p: to.sh[R] + af * vec3(0.20, -0.24, -0.34) - q * rig.wt, q, pole: af * vec3(0.80, -0.55, 0.35), curl: 1.0 } };
                    if self.strike.on { if t > 0.36 { rh = ready.mix(&carry, smoothstep(0.58, 1.0, t)) } } else if t > 0.48 { rh = rh.mix(&ready, smoothstep(0.48, 0.70, t)).mix(&carry, smoothstep(0.70, 1.0, t)) }
                if self.strike.on { let w = self.strike.weight(t); rig.pin = self.strike.pin(t);
                    if w > 0.0 { let wide = window(t, 0.13, 0.20, 0.225, SWING_HIT_T); let sh = to.sh[R]; rh.p += af * vec3(0.16, 0.05, -0.09) * wide; let tq = Strike::frame(self.strike.at, sh, self.strike.lie); let h = self.strike.hold; let from = (h - 0.055).max(SWING_HIT_T + 0.004); let back = 0.13 * window(t, from, from + 0.055, from + 0.085, h + 0.25); rig.hit = self.strike.at; rig.face = FACE - Vec3::Z * back; rig.tool = tq;
                        // the handle is round: it turns in the fist until the wrist is straight
                        let palm = self.strike.at - tq * rig.face; let elbow = sh + af * vec3(0.17, -0.25, 0.05); let ax = tq * Vec3::Y; let flat = |v: Vec3| (v - ax * v.dot(ax)).normalize_or(Vec3::NEG_Z); let (now, want) = (flat(tq * rig.wq.conjugate() * binds().h0[R]), flat(palm - elbow));
                        let roll = now.cross(want).dot(ax).atan2(now.dot(want)).clamp(-1.35, 1.35); let q = (tq * ry(roll) * rig.wq.conjugate()).normalize(); let held = rig.wq; rig.wq = (held * ry(-roll * w)).normalize();
                        rh = rh.mix(&HandT { p: self.strike.at - tq * (FACE - Vec3::Z * back) - q * rig.wt, q, pole: af * vec3(0.80, -0.55, 0.35), curl: 1.0 }, w) } } }
            ActionKind::Throw => { let h = key_hand(&curve_n(THROW_K, t)); rh = rh.mix(&h, smoothstep(0.0, 0.05, t) * (1.0 - smoothstep(0.72, 1.0, t))); if t > THROW_RELEASE_T { rh.curl = lerp(rh.curl, 0.12, window(t, THROW_RELEASE_T, 0.27, 0.70, 1.0)) }
                // the free arm points at the target, then pulls in to drive the shoulders round
                let w = window(t, 0.0, 0.10, 0.50, 1.0); let u = ease((t - 0.13) * 6.0); let q = hand_rot(L, af * vec3(0.15, 0.25, -1.0).lerp(vec3(0.3, -0.5, -0.6), u), af * vec3(0.3, -0.9, -0.1)); lh = lh.mix(&HandT { p: to.chest + af * vec3(-0.17, 0.20, -0.52).lerp(vec3(-0.24, -0.16, -0.12), u), q, pole: af * vec3(-0.8, -0.6, 0.3), curl: 0.2 }, w); lw = 0.0 }
            ActionKind::Consume => { let w = self.use_window(t); let (r, l) = self.use_hands(t, to.chest, rel, &on); rh = rh.mix(&r, w); lh = lh.mix(&l, w); lw = 0.0 }
            ActionKind::Open => { let w = window(t, 0.0, 0.28, 0.72, 1.0); let up = smoothstep(0.38, 0.68, t); let f = ry(chest_yaw); let hand = |s: usize| { let k = sgn(s); let q = hand_rot(s, f * vec3(-k * 0.15, lerp(-0.5, 0.35, up), -0.9), f * vec3(-k * 0.35, 0.8, -0.3 * up)); HandT { p: to.chest + f * vec3(k * 0.20, lerp(-0.42, 0.02, up), lerp(-0.34, -0.40, up)), q, pole: f * vec3(k * 0.7, -0.5, 0.6), curl: 0.55 } };
                lh = lh.mix(&hand(L), w); lw *= 1.0 - w; if i.hold == Hold::Empty || !d.gun { rh = rh.mix(&hand(R), w) } }
            _ => {}
        }
        // --- the weapon as actually held (follows the strong hand, whatever drove it)
        let (hq_w, hp_w) = (rh.q * rig.wq, rh.p + rh.q * rig.wt);
        // bolt: the strong hand leaves the grip, works the bolt and comes back; the weapon stays in the shoulder
        if i.action == ActionKind::BoltCycle && d.gun {
            let w = window(t, 0.02, 0.20, 0.74, 0.96); let o = curve_n(&[(0.0, [0.045, 0.085, -0.03]), (0.20, [0.055, 0.085, -0.03]), (0.32, [0.050, 0.125, -0.025]), (0.46, [0.050, 0.125, 0.065]), (0.62, [0.050, 0.125, -0.025]), (0.74, [0.055, 0.085, -0.03])], t); let q = hand_rot(R, hq_w * vec3(-0.35, 0.25, -0.85), hq_w * vec3(-0.75, -0.45, 0.2));
            rig.wfree = Some((hp_w, hq_w, w)); rh = rh.mix(&HandT { p: hp_w + hq_w * vec3(o[0], o[1], o[2]) - q * (b.h0[R] * 0.085 + b.p0[R] * 0.018), q, pole: rel * vec3(0.85, -0.6, 0.35), curl: 0.6 }, w);
        }
        // --- support hand
        let lsh = to.sh[L] + cq * vec3(0.0, 0.0, -0.03); let sock = c.left.unwrap_or(vec3(d.left[0], d.left[1], d.left[2])); let sock = within_reach(i.hold, sock); let sock = sock - Vec3::Y * if i.hold == Hold::Pickaxe { self.strike.slid } else { 0.0 }; if i.action == ActionKind::Swing { grip2 = Grip2::Handle }
        // a two-handed blow: how far up the haft this hand must be to reach it; it goes there at once and glides back
        let up = { let mut need = 0.0f32; if grip2 == Grip2::Handle && i.action == ActionKind::Swing { let q = hand_rot(L, hq_w * vec3(0.12, -0.05, -1.0), hq_w * vec3(1.0, 0.0, 0.10)); let ax = hq_w * Vec3::Y; let max = b.arm[L].reach() * 0.94; let r = hp_w + hq_w * sock - q * (b.h0[L] * 0.072 + b.p0[L] * d.thick) - lsh; let hb = r.dot(ax); let disc = hb * hb - (r.length_squared() - max * max); if r.length() > max { need = (-hb - disc.max(0.0).sqrt()).clamp(0.0, 0.33) } } self.strike.up = need.max(self.strike.up); self.strike.up };
        let place = |at: At| -> HandT { let at = self.gun.as_ref().filter(|_| d.gun).map_or(at, |g| g.support(at)); match at {
            At::Fore(x, y, z) => { let (h, n) = match grip2 { Grip2::Cradle => (vec3(0.50, 0.24, -0.83), vec3(0.30, 0.93, 0.22)), Grip2::Wrap => (vec3(0.34, -0.12, -0.93), vec3(0.92, 0.05, 0.30)), Grip2::Handle => (vec3(0.12, -0.05, -1.0), vec3(1.0, 0.0, 0.10)), Grip2::Edge => (vec3(0.35, 0.05, -0.93), vec3(0.93, 0.0, 0.35)) };
                let round = self.gun.as_ref().is_some_and(|g| g.fore == Fore::Round); let q = hand_rot(L, hq_w * h, hq_w * n); let off = q * (b.h0[L] * 0.072 + b.p0[L] * if grip2 == Grip2::Handle { d.thick } else if round { 0.038 } else { 0.020 }); let mut p = hp_w + hq_w * (sock + vec3(x, y, z)) - off;
                // a two-handed blow: slide along the haft to the nearest place this arm can reach, never let go
                if grip2 == Grip2::Handle && i.action == ActionKind::Swing { p += hq_w * Vec3::Y * up }
                // if the fore-end is out of reach, choke up on it rather than letting go
                let max = b.arm[L].reach() * 0.98; if (p - lsh).length() > max && grip2 == Grip2::Cradle { let ax = hq_w * Vec3::Z; let r = p - lsh; let hb = r.dot(ax); let disc = hb * hb - (r.length_squared() - max * max); let s = if disc > 0.0 { (-hb - disc.sqrt()).max(0.0) } else { (-hb).max(0.0) }; p += ax * s.min(-(sock.z + z) - 0.10).max(0.0); }
                HandT { p, q, pole: rel * match grip2 { Grip2::Cradle => vec3(-0.50, -0.85, 0.10), _ => vec3(-0.70, -0.75, 0.15) }, curl: match grip2 { Grip2::Cradle => if round { 0.46 } else { 0.62 }, Grip2::Wrap => 0.85, Grip2::Handle => 1.0, Grip2::Edge => 0.7 } } }
            At::W(x, y, z) => { let v = vec3(x, y, z); let q = hand_rot(L, hq_w * vec3(0.45, 0.35, -0.82), hq_w * vec3(0.85, 0.30, 0.35)); HandT { p: hp_w + hq_w * v - q * (b.h0[L] * 0.075 + b.p0[L] * 0.028), q, pole: rel * vec3(-0.75, -0.75, 0.15), curl: 0.75 } }
            At::P(_, _, _, _, curl) => { let (p, q) = grip_frame(at); HandT { p: hp_w + hq_w * p, q: (hq_w * q).normalize(), pole: rel * vec3(-0.75, -0.75, 0.15), curl } }
            At::C(x, y, z) => { let q = hand_rot(L, rel * vec3(0.25, -0.65, -0.55), rel * vec3(0.9, -0.1, 0.35)); HandT { p: frame_c(vec3(x, y, z)), q, pole: rel * vec3(-0.75, -0.2, 0.9), curl: 0.6 } }
        } };
        if lw > 0.001 {
            let path = |k: &[(f32, At)]| { let mut n = 0; while n + 2 < k.len() && t > k[n + 1].0 { n += 1 } let u = ease((t - k[n].0) / (k[n + 1].0 - k[n].0).max(1e-3)); place(k[n].1).mix(&place(k[n + 1].1), u) };
            let tg = match i.action {
                ActionKind::Reload if d.gun => match self.gun.as_ref().and_then(|g| mag_reload(g).map(|k| path(&k)).or_else(|| rocket_reload(g).map(|k| path(&k)))) { Some(h) => h, None => path(match i.hold { Hold::Pistol => MAG_PISTOL, Hold::Launcher => TUBE_LAUNCHER, _ => MAG_RIFLE }) }, ActionKind::ReloadShell if d.gun => match self.gun.as_ref().and_then(shell_reload) { Some(k) => path(&k), None => path(SHELL) },
                ActionKind::PumpCycle if d.gun => place(At::Fore(0.0, 0.0, self.gun.as_ref().and_then(|g| g.find(Role::Pump)).map_or(0.105, |(_, p)| p.travel) * pump_at(t))),
                ActionKind::PlacePiece => { let w = window(t, 0.0, 0.25, 0.35, 0.95); let q = hand_rot(L, af * vec3(0.2, 0.55, -0.8), af * vec3(0.15, -0.55, -0.8)); place(At::Fore(0.0, 0.0, 0.0)).mix(&HandT { p: to.chest + af * vec3(-0.14, 0.10, -0.46), q, pole: af * vec3(-0.8, -0.6, 0.2), curl: 0.15 }, w) }
                ActionKind::EditPiece => { let a = self.act_time * TAU * 0.8; let w = window(self.act_time, 0.0, 0.12, 1e6, 2e6) * (1.0 - smoothstep(0.92, 1.0, t)); let q = hand_rot(L, af * vec3(0.25, 0.45, -0.85), af * vec3(0.1, -0.8, -0.55)); place(At::Fore(0.0, 0.0, 0.0)).mix(&HandT { p: to.chest + af * vec3(-0.10 + 0.11 * a.sin(), 0.10 + 0.05 * (a * 2.0).cos(), -0.42), q, pole: af * vec3(-0.8, -0.6, 0.2), curl: 0.45 }, w) }
                _ => place(At::Fore(0.0, 0.0, 0.0)),
            };
            lh = lh.mix(&tg, lw);
        }
        if fw > 0.001 && !d.gun { let (r, l) = self.fidget_hands(i.hold, fid, to.chest, rel, &on, [&lh, &rh]); rh = rh.mix(&r, fw); lh = lh.mix(&l, fw); }
        rig.hand = [lh, rh];
    }
    /// The three ways to use something up. Returns (right, left); `on` puts the right hand on an item posed at (p, q).
    fn use_hands(&self, t: f32, chest: Vec3, rel: Quat, on: &dyn Fn(Vec3, Quat) -> HandT) -> (HandT, HandT) {
        let b = binds(); let at = |x: f32, y: f32, z: f32| chest + rel * vec3(x, y, z); let palm = |p: Vec3, h: Vec3, n: Vec3, pole: Vec3, curl: f32| { let q = hand_rot(L, rel * h, rel * n); HandT { p: p - q * (b.h0[L] * 0.075 + b.p0[L] * 0.022), q, pole: rel * pole, curl } };
        match self.item {
            // bandage: the left forearm lies across the chest, the roll goes round and round it from wrist to elbow, then one hard tug
            Some(ItemKind::Bandage) => {
                let u = saturate((t - 0.08) / 0.72); let tug = window(t, 0.82, 0.88, 0.91, 0.98); let a = self.act_time * TAU * 1.3; let r = 0.092 * (1.0 - tug); let wrist = at(0.085, -0.055 + 0.015 * tug, -0.335); let q = hand_rot(L, rel * vec3(0.92, 0.22, -0.18), rel * vec3(0.12, -0.55, 0.85));
                let arm = rel * vec3(-0.93, -0.22, 0.24).normalize(); let c = wrist + arm * (0.045 + 0.135 * u); let p = c + rel * vec3(0.02, a.sin() * r, -a.cos() * r - 0.012) + rel * vec3(0.17, 0.12, -0.05) * tug;
                (HandT { pole: rel * vec3(0.95, -0.35, 0.25), ..on(p, rel * ypr(0.55 + 0.12 * a.sin(), 0.30 * a.cos(), 0.25 * a.sin())) }, HandT { p: wrist, q, pole: rel * vec3(-0.85, -0.55, 0.05), curl: lerp(0.75, 1.0, tug) })
            }
            // medkit: the case lies open on the right forearm; dip in, treat the shoulder, dip in, treat the ribs, shut the lid
            Some(ItemKind::Medkit) => {
                let m = med(self.act_time, t); let shut = window(t, 0.925, 0.955, 0.965, 0.99); let q = rel * ypr(0.12, 1.12 - 0.05 * m.dig, 0.10); let p = at(0.10, -0.205 - 0.012 * shut, -0.215); let case = p + q * vec3(-0.03 + 0.035 * m.dig, -0.135 + 0.02 * m.dig, -0.085 + 0.022 * m.dig.abs());
                let dip = palm(case, vec3(0.55, -0.45, -0.70), vec3(0.30, -0.92, 0.25), vec3(-0.9, -0.35, 0.25), 0.62); let rub = (self.act_time * TAU * 2.1).sin() * 0.016;
                let on_body = if m.low { palm(at(-0.055 + rub, -0.175, -0.165), vec3(0.93, -0.30, 0.15), vec3(0.15, 0.10, 0.97), vec3(-0.90, -0.30, 0.25), 0.30) } else { palm(at(0.165, 0.085 + rub, -0.120), vec3(0.88, 0.40, 0.18), vec3(0.10, -0.15, 0.98), vec3(-0.75, -0.65, -0.25), 0.30) };
                let mut l = dip.mix(&on_body, m.dab); l.p += rel * vec3(0.0, 0.0, -0.075) * (4.0 * m.dab * (1.0 - m.dab)); let lid = palm(p + q * vec3(0.0, -0.14, -0.075 - 0.10 * (1.0 - shut)), vec3(0.45, -0.1, -0.88), vec3(0.1, -1.0, 0.1), vec3(-0.9, -0.35, 0.25), 0.15);
                (HandT { pole: rel * vec3(0.8, -0.65, 0.35), ..on(p, q) }, l.mix(&lid, smoothstep(0.88, 0.92, t)))
            }
            // charge cell: twist the cap, turn it over, press the terminals to the chest until it dumps, arms thrown wide by the surge
            _ => {
                let big = self.item == Some(ItemKind::ShieldBig); let c = curve(CELL_PRESS, t); let tw = window(t, 0.04, 0.10, 0.24, 0.30); let a = (self.act_time * TAU * if big { 1.3 } else { 1.9 }).sin() * tw; let pop = window(t, 0.80, 0.86, 0.90, 1.0); let hum = vec3((self.act_time * 83.0).sin(), (self.act_time * 67.0).cos(), 0.0) * 0.0035 * c * smoothstep(0.35, 0.8, t);
                let (hy, hz) = if big { (-0.075, -0.33) } else { (0.0, -0.30) }; let (py, pz) = if big { (-0.02, -0.275) } else { (0.025, -0.215) }; let o = vec3(lerp(0.055, 0.025, c), lerp(hy, py, c), lerp(hz, pz, c)) + hum + vec3(0.16, -0.06, -0.10) * pop;
                let q = rel * ypr(lerp(0.20, 0.45, c) + 0.10 * a, lerp(0.12, 1.02, c), lerp(0.12, 0.30, c) - 0.55 * pop); let p = chest + rel * o; let top = if big { 0.105 } else { 0.062 }; let cap = palm(p + q * vec3(-0.01, top + 0.012, if big { -0.05 } else { 0.0 }), rel.conjugate() * (q * vec3(0.55 + 0.35 * a, -0.25, -0.80)), rel.conjugate() * (q * vec3(0.15, -0.97, 0.05)), vec3(-0.95, -0.15, 0.15), 0.66);
                let push = palm(p + q * vec3(-0.01, if big { -0.128 } else { -0.070 }, if big { -0.06 } else { 0.0 }), vec3(0.72, 0.62, -0.20), vec3(0.15, 0.10, 0.98), vec3(-0.85, -0.60, -0.10), 0.22); let wide = HandT { p: at(-0.36, -0.10, -0.24), q: hand_rot(L, rel * vec3(-0.55, 0.25, -0.80), rel * vec3(0.35, 0.80, 0.0)), pole: rel * vec3(-0.6, -0.8, 0.3), curl: 0.10 };
                (HandT { pole: rel * vec3(0.85, -0.60, 0.15), ..on(p, q) }, cap.mix(&push, c.min(1.0)).mix(&wide, pop))
            }
        }
    }
    /// Idle fidgets, torso part: head pitch, head yaw, chest yaw, lean, shrugs. Kind 0 looks the item over, 1 shifts it, 2 is a shoulder roll.
    fn fidget_body(&self, h: Hold, u: f32, w: f32) -> [f32; 6] {
        let roll = (u * TAU).sin(); match self.kind { 0 if h == Hold::Empty => [-0.30 * w, 0.0, 0.0, 0.03 * w, 0.0, 0.0], 0 => [-0.30 * w, if def(h).gun { -0.12 } else { -0.22 } * w, 0.10 * w, 0.02 * w, 0.0, 0.0], 1 => { let k = window(u, 0.18, 0.34, 0.40, 0.62); [0.03 * k * w, 0.0, 0.0, -0.05 * k * w, 0.05 * k * w, 0.20 * k * w] } _ => [0.04 * roll * w, 0.20 * roll * w, 0.05 * roll * w, -0.05 * w, 0.30 * w * window(u, 0.05, 0.3, 0.4, 0.7), 0.30 * w * window(u, 0.3, 0.55, 0.65, 0.95)] }
    }
    /// Weapon part for guns: (offset in the chest frame, rotation in weapon space).
    fn fidget_gun(&self, h: Hold, u: f32) -> (Vec3, Quat) {
        let turn = curve(&[(0.0, 0.0), (0.30, 1.0), (0.46, 1.0), (0.66, -0.55), (0.80, -0.55), (1.0, 0.0)], u); let hop = curve(&[(0.0, 0.0), (0.20, -0.35), (0.34, 1.0), (0.46, -0.30), (0.62, 0.08), (1.0, 0.0)], u);
        match (self.kind, h) { // looking a long gun over: one side, then the other; a pistol comes up with the muzzle high
            (0, Hold::Pistol) => (vec3(0.02, 0.07, 0.02), ypr(0.25, 0.75, 0.35 * turn)), (0, Hold::Sniper) => (vec3(0.0, 0.05, 0.02), ypr(-0.10, 0.62, 0.18 * turn)), (0, Hold::Launcher) => (vec3(0.0, 0.03, 0.0), ypr(0.20, 0.10, 0.22 * turn)), (0, _) => (vec3(0.0, 0.06, -0.02), ypr(0.12, 0.10, 0.50 * turn)),
            // resettling the weight in the hands
            (1, Hold::Launcher | Hold::Sniper | Hold::Shotgun) => (vec3(0.0, 0.042, 0.01) * hop, ypr(0.0, 0.10 * hop, 0.0)), (1, _) => (vec3(0.0, 0.026, 0.012) * hop, ypr(0.05 * hop, 0.08 * hop, 0.0)), _ => (vec3(0.0, -0.02, 0.0), ypr(0.0, -0.08, 0.0)) }
    }
    /// The same for one-handed things and empty hands. Returns full (right, left) targets.
    fn fidget_hands(&self, h: Hold, u: f32, chest: Vec3, rel: Quat, on: &dyn Fn(Vec3, Quat) -> HandT, now: [&HandT; 2]) -> (HandT, HandT) {
        let at = |x: f32, y: f32, z: f32| chest + rel * vec3(x, y, z); let turn = curve(&[(0.0, 0.0), (0.34, 1.0), (0.50, 1.0), (0.74, -0.5), (1.0, 0.0)], u); let (r, l) = (*now[1], *now[0]); let pole = rel * vec3(0.8, -0.7, 0.3); let hop = curve(&[(0.18, 0.0), (0.32, 1.0), (0.42, 0.0), (0.54, 0.7), (0.62, 0.0)], u);
        match (self.kind, h) {
            (2, _) => (r, l),
            (_, Hold::Pickaxe) => (r, l), // the carry turns the tool over itself
            (_, Hold::Throwable) => (HandT { pole, ..on(at(0.17, -0.18 + 0.055 * hop, -0.29), rel * ypr(0.2 + 0.4 * turn, 0.25, -0.45)) }, l), (_, Hold::Consumable) => (HandT { pole, ..on(at(0.13, -0.13, -0.31), rel * ypr(0.25 + 0.55 * turn, 0.28, 0.12 * turn)) }, l),
            (_, Hold::BuildPlan) => (HandT { p: r.p + rel * vec3(0.0, 0.035, 0.03), ..r }, HandT { p: l.p + rel * vec3(0.0, 0.035, 0.03), ..l }),
            // empty hands: work a stiff wrist, or press the knuckles
            _ => { let s = (u * TAU * 2.0).sin(); let fist = hand_rot(R, rel * vec3(-0.80, 0.20, -0.45), rel * vec3(-0.20, -0.90, 0.10 + 0.3 * s)); let wrap = hand_rot(L, rel * vec3(0.72, 0.15, -0.62), rel * vec3(0.55, 0.10, 0.80)); (HandT { p: at(0.105, -0.10 + 0.008 * s, -0.27), q: fist, pole: rel * vec3(0.9, -0.5, 0.1), curl: 0.9 }, HandT { p: at(-0.055, -0.10 + 0.008 * s, -0.325), q: wrap, pole: rel * vec3(-0.9, -0.5, 0.1), curl: 0.55 }) }
        }
    }
}
/// Charge cell: 0 = held in front, 1 = pressed to the chest.
const CELL_PRESS: &[(f32, f32)] = &[(0.28, 0.0), (0.42, 0.92), (0.50, 0.97), (0.80, 1.05), (0.85, 0.0)];
/// Where a medkit is in its dip-and-treat cycle: `dab` 0 hand in the case .. 1 on the body, `dig` rummaging, `low` ribs instead of shoulder.
struct Med { dab: f32, dig: f32, low: bool }
fn med(act: f32, t: f32) -> Med { let c = (act - 0.35).max(0.0) / 2.3; let n = c as i32; let u = c.fract(); let dab = window(u, 0.34, 0.50, 0.84, 0.99) * (1.0 - smoothstep(0.86, 0.90, t)); Med { dab, dig: (act * TAU * 1.7).sin() * (1.0 - dab), low: n % 2 == 1 } }
