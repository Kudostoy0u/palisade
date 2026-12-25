//! Upper body: torso aim distribution, weapon-first two-hand posing for every `Hold`, and all action layers.
//! The weapon pose is solved first (relaxed / sprint / shouldered / sights) and both hands are IK'd onto it, so hands never leave the weapon unless an action says so.
use super::anim_flinch::Flinch;
use super::anim_gait::Stride;
use super::anim_math::*;
use super::anim_guns::*;
use super::anim_pack::{Loose, Pack};
use super::anim_swing::{self, Swing};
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
    pub relax: [f32; 6], pub sprint: [f32; 6], pub dash: f32, pub left: [f32; 3], pub grip2: Grip2, /// `dash`: chest yaw at a sprint: the left shoulder comes forward, so that the muzzle can point out to the right where the player sees it. Last: palm-to-axis distance (item half thickness)
    pub thick: f32, /// recoil peaks: back (m), pitch, yaw, roll (rad); spring frequency
    pub kick: [f32; 4], pub freq: f32,
}
const TOOL: HoldDef = HoldDef { gun: false, two: false, two_run: false, blade: -0.12, turn: [-0.042, 0.0], cheek: [0.16, 0.10], aim: [-0.055, -0.045, -0.315], ads: [0.0, -0.215], relax: [0.20, -0.10, -0.150, -0.20, 0.72, -0.12], sprint: [0.20, -0.07, -0.150, -0.25, 0.98, -0.14], dash: 0.0, work: [0.13, -0.045, -0.20, 0.30, 0.34, -0.38], left: [0.0, -0.15, 0.0], grip2: Grip2::Handle, thick: 0.022, kick: [0.0; 4], ..RIFLE };
const THROW: HoldDef = HoldDef { thick: 0.036, relax: [0.29, -0.03, -0.170, -0.10, 0.50, -0.10], ..TOOL };
const USE: HoldDef = HoldDef { thick: 0.040, ..TOOL };
const PLAN: HoldDef = HoldDef { two: true, two_run: true, blade: -0.05, turn: [-0.0175, 0.0], cheek: [0.16, 0.10], relax: [0.11, -0.05, -0.31, 0.0, -0.45, 0.0], sprint: [0.11, -0.08, -0.26, 0.15, -0.35, 0.1], left: [-0.215, 0.0, 0.0], grip2: Grip2::Edge, thick: 0.012, ..TOOL };
/// How much a pistol goes along with the swinging arm at a sprint; the rest of the way it is carried beside the hip, where the player sees it.
const PISTOL_SWING: f32 = 0.06;
/// A small thing (food, bandage, cell, med kit) in the right hand is carried beside the hip, elbow a little off the ribs, forearm forward and outward, so that he sees it past himself from his own camera. `step`: how far the arm swings with the stride;
/// `low`: bent forward, at a sprint or crouched, less outward is enough. Swing, spread and bend of the arm and how far the forearm turns inward, radians.
fn beside(step: f32, low: f32) -> [f32; 4] { [step * 0.5 - 0.05, 0.25, 0.80 + step * 0.15, lerp(-0.40, -0.20, low)] }
/// The forearm turns inward by this much (radians), the back of the hand to the front: the thing in the fist lies across the view and its side shows what it is.
const ACROSS: f32 = 0.96;
fn across_view(h: HandT) -> HandT { HandT { q: (Quat::from_axis_angle((h.q * binds().h0[R]).normalize(), -ACROSS) * h.q).normalize(), ..h } }
/// Things with a handle on top: they hang.
fn hangs(k: ItemKind) -> bool { k == ItemKind::Medkit }
/// How a case lies in the hand `q` that carries it: the handle (its X) in the fist, the case below it by its own weight, its front to the rear, where the player sees it. `held` is the way a tool lies there, its haft (Y) in the fist.
fn hanging(q: Quat, held: Quat) -> Quat { let x = q * held * Vec3::Y; let y = (Vec3::Y - x * x.y).normalize_or(q * held * Vec3::X); (q.conjugate() * Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))).normalize() }
pub fn def(h: Hold) -> &'static HoldDef { match h { Hold::Empty | Hold::Pickaxe => &TOOL, Hold::Rifle => &RIFLE, Hold::Shotgun => &SHOTGUN, Hold::Smg => &SMG, Hold::Pistol => &PISTOL, Hold::Sniper => &SNIPER, Hold::Throwable => &THROW, Hold::Consumable => &USE, Hold::BuildPlan => &PLAN, Hold::Hip => &HIP, Hold::Launcher => &LAUNCHER } }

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

/// A blow with a known target. The blunt face of the maul is laid on the point that was struck; how the haft lies is chosen so that the right hand can get there.
#[derive(Clone, Copy, Debug, Default)]
pub struct Strike { /// the point, model space
    pub at: Vec3, /// +1 a blow from the right, -1 from the left
    pub side: f32, /// roll of the haft about the blow, tilt of the head over it, blow coming in from the right: radians
    pub lie: Vec3, pub on: bool, pub fresh: bool, /// how far the point lies beyond the arms, metres: the back bends for it
    pub over: f32, /// time of the swing until which the maul stays on the point: on the run it springs back at once, or he would run into his own tool
    pub hold: f32, /// how far both hands slide down the haft for a point that is far away, metres; and how much of it at this moment of the swing
    pub slide: f32, pub slid: f32, up: f32, /// seconds since he picked this blow
    pub age: f32, /// the simulation moves him towards the point (`Animator::set_step`)
    pub led: bool, /// 0 standing, 1 crouched; 0 still, 1 on the move
    pub low: f32, pub walk: f32 }
/// When the tool is wound up and starts forward, for a blow at something: early enough that it can turn evenly all the way to the hit
pub const WOUND: f32 = 0.125;
/// How long the tool takes from a struck point back to its free arc, and how far ahead of now on that arc it aims at first (fractions of a swing): so it rises from the point
/// to the side instead of dropping to the low part of the arc.
pub const BACK: f32 = 0.30;
const UP_FROM: f32 = 0.24;
/// Lean of the back in radians for every metre the point is out of reach
const LEAN: f32 = 1.6;
/// Right shoulder at the moment of the blow, from the point on the ground under the hips.
const BLOW_SH: Vec3 = Vec3::new(0.14, 1.32, -0.20);
/// The same for a blow from the left: he opens towards it, so that shoulder is not as far ahead.
const BLOW_SH_LEFT: Vec3 = Vec3::new(0.21, 1.30, -0.27);
/// Left shoulder from the right one at the hit of a blow from the left.
const LEFT_FROM_RIGHT: Vec3 = Vec3::new(-0.36, -0.03, 0.02);
/// His head at that moment; the blade trails behind the maul and must pass beside it.
const BLOW_HEAD: Vec3 = Vec3::new(0.0, 1.55, -0.26);
/// The same three points of a man who strikes out of the crouch and stays bent over; on the move he crouches higher.
const LOW_SH: Vec3 = Vec3::new(0.21, 0.72, -0.40);
const LOW_SH_LEFT: Vec3 = Vec3::new(0.15, 0.79, -0.37);
const LOW_HEAD: Vec3 = Vec3::new(0.0, 0.93, -0.47);
const LOW_WALK: Vec3 = Vec3::new(0.0, 0.17, -0.01);
/// His head and legs as drawn last, and how far they already stand as they will at the hit (0..1)
pub type Around = (Vec3, [(Vec3, Vec3); 4], f32);
/// Farthest slide down the haft: the left hand is at its end then
const SLIDE: f32 = 0.09;
impl Strike {
    /// How the tool lies in a blow at `at` from the shoulder `sh`, first turned about the upright by `z`; the roll and the tilt of the haft come on top (`frame`).
    fn towards(at: Vec3, sh: Vec3, z: f32) -> Quat { let u = at - sh; let b = vec3(u.x, u.y * 0.5 - 0.10 * u.length(), u.z).normalize_or(Vec3::NEG_Z); let s = ry(z) * b; let up = (Vec3::Y - s * s.y).normalize_or(Vec3::Z); Quat::from_mat3(&Mat3::from_cols(up.cross(-s), up, -s)) }
    fn frame(at: Vec3, sh: Vec3, lie: Vec3, side: f32) -> Quat { Self::towards(at, sh, lie.z * side) * rz(lie.x * side) * rx(-lie.y) }
    /// Best lie for a target seen from the shoulder: hand at a strong distance in front of the body, haft as upright and square as that allows.
    /// Shoulder and head at the hit: he leans into a blow that is far away.
    pub fn shoulder(&self) -> Vec3 { let (up, low) = if self.side < 0.0 { (BLOW_SH_LEFT, LOW_SH_LEFT) } else { (BLOW_SH, LOW_SH) }; up.lerp(low + LOW_WALK * self.walk, self.low) }
    /// A height that is `up` for a standing man and hangs on the shoulder (`below`) of a crouched one.
    pub fn level(&self, up: f32, below: f32) -> f32 { lerp(up, self.shoulder().y + below, self.low) }
    fn head(&self) -> Vec3 { BLOW_HEAD.lerp(LOW_HEAD + LOW_WALK * self.walk, self.low) }
    fn body(&self, foot: Vec3) -> (Vec3, Vec3) { let over = self.over; let (s, c) = (over * LEAN).sin_cos(); (self.shoulder() + foot + vec3(0.0, (c - 1.0) * 0.52, -0.52 * s), self.head() + foot + vec3(0.0, (c - 1.0) * 0.72, -0.72 * s)) }
    fn choose(&self, foot: Vec3, body: &Around, now: Option<Vec3>) -> (f32, Vec3) { let (at, side, slide) = (self.at, self.side, self.slide); let (sh, guess) = self.body(foot); let knee = foot.y + self.level(1.02, -0.30); let far = side < 0.0 && at.x - foot.x > 0.38; let head = guess.lerp(body.0, body.2 * 0.0); let wound = anim_swing::wound(side); let (face, behind) = (anim_swing::MAUL, anim_swing::SPIKE); let mut best = (9e9f32, Vec3::ZERO); let left = sh + LEFT_FROM_RIGHT;
        // all ways to hold it for a new blow; after that only those next to the present one. They form a grid, so the turns are made once for every line of it
        let (na, nb, nc) = if now.is_some() { (3, 3, 3) } else { (6, 5, if far { 6 } else { 5 }) }; let most = if far { 0.26 } else { 0.0 };
        let grid = |k: usize| { let k = k as f32; match now { Some(n) => (n + Vec3::splat(k - 1.0) * vec3(0.14, 0.085, 0.13)).clamp(vec3(-0.42, 0.0, -1.04), vec3(1.68, 0.68, most)), None => vec3(k * 0.42 - 0.42, k * 0.17, most - k * 0.26) } }; let grid: [Vec3; 6] = std::array::from_fn(grid);
        let (rolls, tilts) = (grid.map(|l| rz(l.x * side)), grid.map(|l| rx(-l.y))); let mut turns = [Quat::IDENTITY; 36]; for c in 0..nc { let q = Self::towards(at, sh, grid[c].z * side); for a in 0..na { turns[a * 6 + c] = q * rolls[a] } }
        let lie = |n: usize| vec3(grid[n / 36].x, grid[n / 6 % 6].y, grid[n % 6].z); let held = |n: usize| turns[n / 36 * 6 + n % 6] * tilts[n / 6 % 6]; let hand = |q: Quat| { let w = at - q * face; (w, w - q * Vec3::Y * slide - sh) };
        // what a way costs by the place of the hand and by itself. The cheapest of these is judged first: most others are lost against it before anything else is asked of them
        let arm = |h: Vec3| { let r = h.length(); (r - 0.44).abs() * 0.8 + (r - 0.485).max(0.0) * 30.0 + (0.27 - r).max(0.0) * 12.0 + (h.z + 0.14).max(0.0) * 8.0 + (-0.30 - h.x).max(0.0) * 4.0 + (-0.62 - h.y).max(0.0) * 3.0 }; let own = |l: Vec3| [l.x.abs() * 0.08, l.y * l.y * 0.45, l.z * l.z * 0.10];
        let mut known = [f32::MAX; 216]; let mut first = 0; for a in 0..na { for b in 0..nb { for c in 0..nc { let n = a * 36 + b * 6 + c; known[n] = arm(hand(held(n)).1) + own(lie(n)).iter().sum::<f32>(); if known[n] < known[first] { first = n } } } }
        let legs = body.1.map(|(a, b)| { let e = b - a; (a, e, e.length_squared().max(1e-6)) }); let mut won = usize::MAX;
        for n in std::iter::once(first).chain(0..na * 36) { let sum = known[n]; if sum == f32::MAX || dearer(sum, best.0) { continue } let q = held(n); let (w, h) = hand(q);
            let tip = w + q * behind; let mid = w + q * vec3(0.0, 0.40, behind.z * 0.41); let near = (0.42 - tip.distance(head).min(mid.distance(head))).max(0.0) * 14.0; let turn = (q.angle_between(wound) - 1.75).max(0.0) * 2.5; if dearer(sum + near + turn, best.0) { continue }
            let end = { let f = w + q * vec3(0.0, -0.275, 0.0); (f.z - (sh.z - 0.22)).max(0.0) * saturate((knee - f.y) * 5.0) } * 8.0; let other = if side < 0.0 { let y = q * Vec3::Y; let s = (left - w).dot(y).clamp(-0.22, 0.10); ((w + y * s).distance(left) - 0.53).max(0.0) * 14.0 } else { 0.0 }; if dearer(sum + near + turn + end + other, best.0) { continue }
            let mut shins = 0.0; if body.2 > 0.0 { for (y, z) in [(-0.275f32, 0.0f32), (-0.06, 0.0), (0.22, 0.0), (0.42, 0.10)] { let x = w + q * vec3(0.0, y, z); for (a, e, l) in legs { let d = x - a - e * ((x - a).dot(e) / l).clamp(0.0, 1.0); if d.length_squared() < 0.0401 { shins += (0.20 - d.length()).max(0.0) * 10.0 } } } }
            let l = lie(n); let [x, y, z] = own(l); let cost = arm(h) + turn + near + end + shins * body.2 + other + x + y + z; if cost < best.0 || cost == best.0 && n < won { best = (cost, l); won = n } }
        best }
    pub fn aim(&mut self, p: Option<Vec3>, foot: Vec3, dt: f32, body: &Around) { let Some(p) = p else { self.on = false; return };
        if !self.on { *self = Strike { at: p, side: self.side, on: true, fresh: true, lie: Vec3::ZERO, over: 0.0, hold: self.hold, slide: 0.0, slid: self.slid, up: self.up, age: 0.0, led: self.led, low: self.low, walk: self.walk } } else { let d = p - self.at; self.at += d.clamp_length_max(14.0 * dt) }
        self.over = ((self.at.distance(self.shoulder() + foot) - 0.84) * 1.15).clamp(0.0, 0.42); self.slide += (SLIDE * saturate((self.over - 0.12) / 0.16) - self.slide) * (1.0 - (-24.0 * dt).exp()); let (cost, mut want) = self.choose(foot, body, if self.fresh { None } else { Some(self.lie) });
        // running and stepping up to it the way he picked can become a bad one (hand at the shoulder): while the tool still goes back he may take the best of all
        if (self.led || self.hold < 0.35 && self.age < 0.06) && !self.fresh && self.age < WOUND && cost > 1.0 { let all = self.choose(foot, body, None); if all.0 < cost - 0.6 { want = all.1 } } self.age += dt;
        self.lie = if self.fresh { want } else { self.lie + (want - self.lie) * (1.0 - (-30.0 * dt).exp()) }; self.fresh = false }
    /// When the tool starts for the target: from the left the way of the right hand across the chest is longer.
    pub fn from(&self) -> f32 { if self.side < 0.0 { WOUND - 0.035 } else { WOUND } }
    /// How much of the pose belongs to the target at time `t` of the swing.
    pub fn weight(&self, t: f32) -> f32 { let h = self.hold; { let u = saturate((t - self.from()) / (0.283 - self.from())); (u * 0.65 + u * u * (3.0 - 2.0 * u) * 0.35) * (1.0 - smoothstep(h, h + 0.23, t)) } }
    /// On the way back from the point: how far the hands go down (m) and how far the head of the tool tips forward and down (rad). More in the sneak, where his head is low;
    /// nothing for a point above his shoulders, there the tool passes over the head.
    pub fn drop(&self, t: f32) -> (f32, f32) { let h = self.hold; let k = window(t, h, h + 0.08, h + 0.14, h + lerp(0.36, 0.42, self.low)) * (1.0 - smoothstep(1.4, 1.65, self.at.y + 0.35 * self.low)); (lerp(0.25, 0.30, self.low) * k, lerp(0.8, 1.4, self.low) * k) }
    /// How firmly the drawn arms are held to it: fully at the hit, whatever the smoothing before it left behind.
    pub fn pin(&self, t: f32) -> f32 { smoothstep(0.19, SWING_HIT_T - 0.03, t) * (1.0 - smoothstep(self.hold, self.hold + 0.15, t)) }
}
/// Where the left hand should be during hand-off actions.

type K9 = [(f32, [f32; 9])];
/// Whole-body part of an action: chest yaw, chest forward lean, hip yaw, hip drop, weight forward (m), weight right (m), rear heel lift (rad).
type K7 = [(f32, [f32; 7])];
/// Where in the throw the arm waits while he aims: drawn back, not moving forward yet.
const DRAWN: f32 = 0.10;
/// The hand meanwhile, as in `THROW_K`: cocked back, palm to his head, so that what he throws stands upright and is seen over the glove.
const DRAWN_K: [f32; 9] = [0.35, 0.20, 0.10, 0.05, 0.30, 0.95, -1.0, 0.0, 0.0];
/// How far the chest is turned meanwhile, rad.
const DRAWN_TURN: f32 = -0.50;
/// Throw, 0.45 s: palm position (chest space), knuckle direction, palm normal.
const THROW_K: &K9 = &[
    (0.00, [0.17, -0.10, -0.30, -0.15, 0.45, -0.90, -1.0, 0.1, 0.0]),
    (0.09, [0.35, 0.18, 0.12, 0.15, 0.95, 0.25, -0.2, 0.15, -1.0]),
    (0.13, [0.34, 0.26, 0.10, 0.15, 0.95, 0.20, -0.2, 0.15, -1.0]),
    (THROW_RELEASE_T, [0.17, 0.40, -0.43, 0.0, 0.70, -0.70, -0.1, -0.6, -0.8]),
    // the empty hand swings on through, down past the left hip, and along the belt back to the pouch at the right one: there the next one is
    (0.30, [0.06, 0.18, -0.50, -0.15, -0.20, -0.95, -0.2, -0.95, 0.2]),
    (0.42, [-0.07, -0.14, -0.42, -0.30, -0.75, -0.55, -0.4, -0.5, 0.6]),
    (0.55, [-0.09, -0.36, -0.29, -0.25, -0.95, -0.05, -0.7, -0.2, 0.65]),
    (0.70, [0.08, -0.45, -0.21, 0.0, -1.0, 0.0, -0.9, 0.0, 0.3]),
    (0.84, [0.25, -0.40, -0.03, 0.0, -1.0, 0.1, -1.0, 0.0, 0.1]),
    (1.00, [0.21, -0.28, -0.12, -0.05, -0.6, -0.75, -1.0, 0.1, 0.0]),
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
    work: f32, look: f32, /// the two-way swing of the pickaxe
    pub swing: Swing,
    /// outputs for the lower body: extra hip yaw and drop requested by the action, weight transfer (right, forward), rear heel lift, 0..1 stance widening
    /// how far the arm is drawn back for a throw that he aims, 0..1
    drawn: f32, /// how steeply the ground rises under the barrel (rad), as it is and smoothed
    pub ground: f32, rise: f32, pub hip_yaw: f32, pub drop: f32, pub shift: Vec2, pub heel: f32, pub brace: f32,
    /// which item is in hand (tells the consumables and the two shotguns apart)
    /// how far he is in the full lean of the sprint; a blow takes him out of it at once
    pub drive: f32, pub item: Option<ItemKind>, /// its grip points and moving parts, when the app knows them
    pub gun: Option<GunRig>, /// trigger the finger was fitted to, and the bends that reach it
    finger: Option<(Vec3, [f32; 3])>, kept: f32, /// seconds left in which the arms move softly: he has just let go of a line
    pub loose: f32, /// what he wears on his back, and how far his free arms keep out of its way
    pub pack: Pack, ads_was: f32, /// how far the left hand lies on the fore-end of a gun
    pub hug: f32, sinks: bool, fast: f32, /// the gun is being thrown up for a shot
    pub up: bool,
    /// action progress as posed: runs behind the simulation's clock during a hit-stop, then catches up
    pub t: f32, last_t: f32, stop: f32, late: f32, jar: Spring,
    /// knocked by a hit (`anim_flinch`)
    knock: Flinch,
    /// idle life: seconds at rest, blend weight, current fidget (progress < 0 = none), when the next one starts, how many so far, where the eyes rest
    rest: f32, pub idle: f32, fid: f32, next: f32, count: i32, kind: u8, gaze: Vec2, pub seed: f32,
    /// at ease after the match: asked for this frame, and how far he has relaxed
    pub eased: bool, pub ease: f32,
    /// he stands in the lobby: the free hand hangs where the gestures there expect it
    pub lobby: bool,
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
        self.act_time = 0.0; if a == ActionKind::Swing { self.swing.begin(); self.strike.on = false; self.strike.side = self.swing.side; } self.last_t = 0.0; self.stop = 0.0; self.late = 0.0;
        if a == ActionKind::Fire { self.since_fire = 0.0; let d = def(h); let w = d.freq * TAU * 1.8; let j = hash2(seq as i32, 7, 3) * 2.0 - 1.0; let mut k = d.kick; if self.item == Some(ItemKind::TacShotgun) { k[0] *= 0.58; k[1] *= 0.5 }
            // aim is already shouldered by the time the round leaves; the kick is additive on top
            self.back.v += k[0] * w; self.pitch.v += k[1] * w; self.yaw.v += k[2] * w * j; self.roll.v += k[3] * w * (0.6 * j - 0.5); }
    }
    /// The pick connected: hold the upper body, rattle it, catch up before the action ends.
    pub fn contact(&mut self, crit: bool) { self.stop = HIT_STOP[crit as usize]; self.jar.v -= if crit { 9.0 } else { 6.5 }; }
    /// Knocked by something travelling along `d` (model space, any length); `k` 0..1.
    pub fn flinch(&mut self, d: Vec3, k: f32) { self.knock.hit(d, k) }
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
    pub fn tick(&mut self, i: &AnimInput, sprint: f32, dt: f32) { self.pack.tick(dt);
        self.strike.up = (self.strike.up - 1.6 * dt).max(0.0); let blow = i.action == ActionKind::Swing; self.drive = damp(self.drive, if blow { 0.0 } else { sprint }, if blow { 60.0 } else { 12.0 }, dt);
        let busy = i.mode != MoveMode::Ground || i.hold == Hold::BuildPlan || matches!(i.action, ActionKind::Swing | ActionKind::PlacePiece | ActionKind::EditPiece); self.knock.tick(busy, dt);
        let step = (i.action_t - self.last_t).max(0.0); self.last_t = i.action_t;
        if i.action == ActionKind::Swing { if self.stop > 0.0 { self.late += step.min((i.action_t - SWING_HIT_T).max(0.0)) * (self.stop / dt).min(1.0); self.stop -= dt } else { self.late *= (-11.0 * dt).exp() } } else { self.stop = 0.0; self.late = 0.0 }
        self.t = (i.action_t - self.late).max(0.0); let swings = i.action == ActionKind::Swing; self.swing.quick = self.strike.on; if self.strike.on { self.swing.over(self.strike.at.y, dt) } self.swing.tick(swings.then_some(self.t), i.hold == Hold::Pickaxe && i.action == ActionKind::None && i.mode == MoveMode::Ground, dt); let up = self.swing.on >= 1.0; self.rise = damp(self.rise, self.ground.max(0.0).min(0.6), 7.0, dt); let throws = i.action == ActionKind::Throw; let draws = i.hold == Hold::Throwable && self.item != Some(ItemKind::LaunchPad) /* that one is put down */ && i.ads > 0.30 && i.mode == MoveMode::Ground && i.action == ActionKind::None;
        // an aimed throw goes on from the drawn arm instead of drawing it once more
        if throws { if self.t >= THROW_RELEASE_T { self.drawn = 0.0 } } else { self.drawn = damp(self.drawn, draws as u8 as f32, 13.0, dt) }
        let set = up || draws || matches!(i.action, ActionKind::Swing | ActionKind::Throw); self.brace = damp(self.brace, set as u8 as f32, if set { 16.0 } else { 2.2 }, dt); self.idle(i, dt);
        let d = def(i.hold); self.since_fire += dt; self.act_time += dt;
        self.up = d.gun && self.since_fire < 0.12; let want = d.gun && i.mode == MoveMode::Ground && (i.ads > 0.05 || self.since_fire < if sprint > 0.5 { 0.35 } else { 1.8 } || i.action == ActionKind::Fire || matches!(i.action, ActionKind::PumpCycle | ActionKind::BoltCycle));
        // leaving the sights the gun sinks with them, not only when they are gone
        self.loose = if self.up { 0.0 } else { (self.loose - dt).max(0.0) }; self.sinks = self.since_fire > 1.8 && (i.ads < self.ads_was || self.sinks && i.ads == self.ads_was); self.ads_was = i.ads;
        // a shot brings the gun up in three pictures, the whole arm on one straight way; faster than that the joints cannot follow and the barrel swings aside
        self.aimed = if want && self.up { (self.aimed + dt * if self.fast < 0.5 { 20.0 } else if matches!(i.hold, Hold::Shotgun | Hold::Sniper) { 26.0 } else { 17.5 }).min(1.0) } else { damp(self.aimed, if want && self.sinks { i.ads } else { want as u8 as f32 }, if want { 34.0 } else { lerp(5.5, 20.0, if i.crouch { 1.0 } else { 0.0 }) }, dt) };
        let work = matches!(i.action, ActionKind::Reload | ActionKind::ReloadShell); let edge = if i.action == ActionKind::Reload { smoothstep(0.0, 0.10, i.action_t) * (1.0 - smoothstep(0.90, 1.0, i.action_t)) } else { 1.0 };
        self.work = damp(self.work, if work { edge } else { 0.0 }, if work { 16.0 } else if i.action == ActionKind::Fire { 60.0 } else { 11.0 }, dt);
        let busy = self.swing.on > 0.35 || matches!(i.action, ActionKind::Swing | ActionKind::Consume | ActionKind::Open); let off = matches!(i.action, ActionKind::Throw) || (i.action == ActionKind::Swap && i.action_t < 0.5);
        let two = if off { false } else if busy { true } else if self.aimed > 0.35 { true } else if sprint > 0.4 { d.two_run } else { d.two }; self.two = damp(self.two, two as u8 as f32, if busy { 40.0 } else { 14.0 }, dt);
        // a big step (hitch) must not explode the springs: substep once if needed
        let n = (dt * d.freq * 4.0).ceil().clamp(1.0, 4.0); for _ in 0..n as u32 { let h = dt / n; self.back.update(0.0, d.freq, 0.62, h); self.pitch.update(0.0, d.freq * 0.85, 0.55, h); self.yaw.update(0.0, d.freq * 0.8, 0.5, h); self.roll.update(0.0, d.freq, 0.45, h); self.jar.update(0.0, 10.0, 0.20, h);  }
        for s in [&mut self.back, &mut self.pitch, &mut self.yaw, &mut self.roll] { s.x = s.x.clamp(-0.5, 0.5); }
        self.look = damp(self.look, (i.yaw_rate * 0.10).clamp(-0.45, 0.45), 8.0, dt);
        // lower-body requests
        let mut b = [0.0f32; 7]; let t = self.t; let grounded = i.grounded as u8 as f32;
        match i.action { ActionKind::Swing | ActionKind::None => b = self.swing.body(), ActionKind::Throw => b = curve_n(THROW_BODY, t), ActionKind::Open => b[3] = 0.26 * window(t, 0.0, 0.35, 0.7, 1.0),
            ActionKind::Consume => { let w = self.use_window(t); match self.item { Some(ItemKind::Medkit) => { b[3] = 0.115 * w; b[2] = -0.10 * w } Some(ItemKind::Bandage) => b[3] = 0.035 * w, _ => { let c = curve(CELL_PRESS, t); b[3] = (0.02 + 0.05 * c) * w; b[4] = 0.02 * c * w } } } _ => {} }
        self.hip_yaw = b[2] * grounded; self.drop = b[3] * grounded; self.shift = vec2(b[5], b[4]) * grounded; self.heel = b[6] * grounded;
    }
    /// Hands come up in a quarter second and leave in a quarter second, however long the item takes.
    /// A case needs room beside the leg, and above the ground when he is low: how much further the arm is spread and bent for it, radians.
    fn case_off(&self, low: f32) -> (f32, f32) { match self.item { Some(ItemKind::Medkit) => (0.25, 0.10 * low), _ => (0.0, 0.0) } }
    fn use_window(&self, t: f32) -> f32 { let left = if t > 0.02 { self.act_time * (1.0 / t - 1.0) } else { 9.0 }; smoothstep(0.0, 0.26, self.act_time) * smoothstep(0.0, 0.24, left) }
    /// Torso, head, arms and weapon. `rig.hp` must already be final.
    pub fn pose(&mut self, rig: &mut Rig, c: &Ctx) {
        let (i, st, d) = (c.i, c.st, def(c.i.hold)); let t = self.t; let aimed = self.aimed * (1.0 - self.work); let ads = saturate(i.ads) * aimed; let drinking = i.action == ActionKind::Consume && matches!(self.item, Some(ItemKind::ShieldSmall | ItemKind::ShieldBig));
        let pitch = i.aim_pitch.clamp(-1.5, 1.5) * if drinking { 1.0 - self.use_window(t) } else { 1.0 };
        let steady = 1.0 - 0.75 * ads - 0.35 * aimed * (1.0 - ads); let br = (c.time * TAU * lerp(0.26, 0.55, st.mv)).sin(); let breath = br * lerp(1.0, 0.45, ads) * (1.0 + 0.7 * self.ease); let idle = self.idle; let fid = if self.fid >= 0.0 { self.fid } else { 0.0 }; let fw = window(fid, 0.0, 0.22, 0.74, 1.0) * idle * (self.fid >= 0.0) as u8 as f32 * (1.0 - self.ease);
        // --- torso
        let walk = lerp(d.turn[1], d.turn[1].max(-0.50), st.crouch); /* crouched, a wider turn takes the head out of its hit shape */ let mut chest_yaw = lerp(lerp(d.turn[0], c.hip_yaw * 0.42 + walk, st.mv), d.blade + /* the shoulder comes forward to the butt */ if i.hold == Hold::Shotgun && self.gun.as_ref().is_some_and(|g| g.fore.fit().butt > 0.10) { 0.25 * i.ads } else { 0.0 }, aimed.max(self.work * 0.5)); let dash = if d.dash < 0.0 { st.sprint * (1.0 - aimed) * (1.0 - self.swing.weight()) } else { 0.0 }; chest_yaw = lerp(chest_yaw, c.hip_yaw * 0.75, st.sprint * (1.0 - aimed)) + d.dash * dash;
        let carry = d.gun && !matches!(i.hold, Hold::Hip | Hold::Launcher);
        let carry_weight = 1.0 - self.ease;
        let torso_weight = 1.0 - st.crouch.max(self.ease);
        if carry {
            chest_yaw = lerp(lerp(0.15, 0.06, st.sprint) + c.hip_yaw * 0.18 * st.mv, chest_yaw, aimed.max(self.work).max(1.0 - torso_weight));
        }
        // how much further than an unarmed man he turns his shoulders for this gun: the trunk still bends the way he faces, and both hands on a lid need him square to it
        let mut spare = if d.gun { lerp(lerp((d.turn[0] + 0.19).min(0.0), walk, st.mv), (d.blade + 0.55).min(0.0), aimed.max(self.work * 0.5)) * (1.0 - st.sprint * (1.0 - aimed)) } else { 0.0 };
        if carry { spare *= aimed.max(self.work).max(1.0 - torso_weight); }
        if i.action == ActionKind::Open { let w = window(t, 0.0, 0.25, 0.75, 1.0); chest_yaw -= spare * w; spare *= 1.0 - w }
        let counter = -st.pel_yaw * lerp(lerp(1.25, 1.50, st.sprint), 0.95, self.drive) * lerp(if d.two { 0.75 } else { 1.0 }, 0.25, aimed); let mut lean_fwd = lerp(0.02, 0.10, aimed) + 0.03 * (1.0 + aimed) + c.squash * 0.35; let mut twist = 0.0; let mut bow = Vec2::ZERO; // a bend of the back that belongs to the ground, not to the chest
        let mut head_pitch = 0.0; let mut head_yaw = 0.0; let mut shrug = [0.0f32; 2]; let head_roll = -d.cheek[0] * ads * (1.0 - if d.blade < -0.5 { 0.7 } else if i.hold == Hold::Launcher { 0.3 } else { 0.0 } * saturate(self.look.abs() / 0.3)) - 0.07 * aimed; // whipping round, the cheek comes off the stock
        if self.swing.on > 0.0 { let b = self.swing.body(); twist = b[0]; let mut into = b[1] * lerp(1.0, 1.1, saturate(st.crouch));
            if i.action == ActionKind::Swing { into -= self.jar.x * 0.16; if self.strike.on { let a = self.strike.at; let w = smoothstep(0.10, 0.28, t) * (1.0 - smoothstep(0.40, 0.85, t)); into += w * (self.strike.over * LEAN - 0.06 + 0.40 * saturate((self.strike.level(1.05, -0.27) - a.y) / 0.8) - 0.20 * saturate((a.y - 1.6) / 0.6) * saturate((1.0 - vec2(a.x, a.z).length()) / 0.3)) } head_pitch -= 0.30 * window(t, 0.10, 0.28, 0.45, 0.85); shrug[if self.swing.side < 0.0 { L } else { R }] = 0.18 * window(t, 0.0, 0.12, 0.20, 0.32) }
            // the hips go from foot to foot under a head that stays on the target
            bow.x = self.swing.counter(st.mv) * lerp(1.0, 1.1, saturate(st.crouch)) - self.swing.sway() * (1.0 - 0.65 * st.mv) / 0.62 + (chest_yaw + twist).sin() * lean_fwd * self.swing.weight(); let on = self.swing.weight() * saturate(i.vel_local.x.abs() / 3.0) * into; let turned = chest_yaw + twist; bow.y -= (1.0 - turned.cos()) * on; lean_fwd += into }
        match i.action {
            ActionKind::None if self.drawn > 0.0 => twist += DRAWN_TURN * self.drawn, // hips and head stay where they are hit
            ActionKind::Throw => { let b = curve_n(THROW_BODY, t); twist = if t < DRAWN { b[0].min(DRAWN_TURN * self.drawn) } else { b[0] }; lean_fwd += b[1] }
            ActionKind::Open => { let w = window(t, 0.0, 0.35, 0.65, 1.0); lean_fwd += 0.50 * w; head_pitch -= 0.35 * w }
            ActionKind::Consume => { let w = self.use_window(t); let look = w * (1.0 - pitch.abs()).max(0.0); match self.item {
                Some(ItemKind::Bandage) => { let a = self.act_time * TAU * 1.3; lean_fwd += 0.10 * w; head_pitch -= 0.40 * look; head_yaw += 0.20 * look; twist = (0.10 + 0.03 * a.cos()) * w }
                Some(ItemKind::Medkit) => { let m = med(self.act_time, t); lean_fwd += (0.20 - 0.08 * m.dab) * w; head_pitch -= lerp(0.52, 0.26, m.dab) * look; head_yaw += lerp(0.0, if m.low { 0.22 } else { -0.32 }, m.dab) * look; twist = lerp(0.05, -0.10, m.dab) * w }
                Some(ItemKind::ShieldSmall | ItemKind::ShieldBig) => {
                    let sip = window(t, 0.14, 0.35, 0.79, 0.94);
                    lean_fwd += (0.12 - 0.055 * sip) * w;
                    head_pitch += w * lerp(-0.22, 0.23 + 0.025 * (self.act_time * 10.0).sin(), sip);
                    shrug = [0.14 * sip * w; 2];
                }
                _ => { let c = curve(CELL_PRESS, t); let hum = c * (self.act_time * 71.0).sin() * 0.010; let pop = window(t, 0.80, 0.86, 0.90, 1.0); lean_fwd += (0.05 + 0.13 * c + hum - 0.24 * pop) * w; head_pitch -= (0.34 - 0.42 * pop) * look; shrug = [0.16 * c * w - 0.05 * pop; 2] } } }
            ActionKind::PlacePiece | ActionKind::EditPiece => { twist = 0.12 * window(t, 0.0, 0.3, 0.5, 1.0) }
            _ => {}
        }
        if self.work > 0.01 { head_pitch -= 0.20 * self.work; lean_fwd += 0.04 * self.work }
        chest_yaw = (chest_yaw + twist).clamp(c.hip_yaw - 1.15, c.hip_yaw + 1.15);
        let kick_p = self.pitch.x * 0.30 + self.back.x * 0.6; let kick_y = -self.back.x * 0.9;
        let ap = pitch * lerp(0.26, 0.42, aimed); let lean = tilt(c.lean + bow); if self.idle > 0.01 { let (y, p) = (self.gaze.x * idle, self.gaze.y * idle); head_yaw += y; head_pitch += p; chest_yaw += y * 0.16; } if fw > 0.001 { let h = self.fidget_body(i.hold, fid, fw); head_pitch += h[0]; head_yaw += h[1]; chest_yaw += h[2]; lean_fwd += h[3]; shrug = [shrug[L] + h[4], shrug[R] + h[5]]; } let face = ry(chest_yaw + counter + kick_y);
        // crouched he is bent over with a round back, and comes up out of it for a blow or a throw; what an action adds to the lean counts less, he is down already
        let hunch = st.crouch * lerp(lerp(HUNCH[0], HUNCH[1], st.mv), HUNCH[2], self.aimed) * (1.0 - 0.55 * if i.action == ActionKind::Throw { smoothstep(0.0, 0.22, t) * (1.0 - smoothstep(0.60, 1.0, t)) } else { 0.0 }); let hunch = (hunch - (-c.lean.y - 0.06).max(0.0)).max(0.0); /* out of a sprint he is leaning already */ let own = lean_fwd * (1.0 - 0.55 * hunch.min(1.0)); let ap = if pitch < 0.0 { ap * (1.0 - (0.55 + 0.40 * self.swing.weight()) * hunch.min(1.0)) } else { ap };
        let cq = lean * rx(ap + kick_p) * rx(-hunch) * face * ry(-spare) * rx(-own + lerp(0.010, 0.020, idle) * breath) * ry(spare) * rz(-c.hip_roll * 0.6 + st.sway * 0.4);
        let hq = tilt(c.lean * lerp(lerp(0.45, 0.68, st.sprint), 0.48, self.drive) + bow * 0.30) * rx(-hunch * HUNCH_HIPS) * ry(c.hip_yaw + st.pel_yaw) * rx(-0.05 - own * 0.30 - c.squash * 0.25 + ap * 0.10) * rz(c.hip_roll);
        let look_y = (self.look * (1.0 - aimed) + head_yaw).clamp(-0.75, 0.75); let hd = ry(look_y + kick_y * 0.3) * rx((pitch * 0.86 - 0.05 * hunch + head_pitch + kick_p * 0.5 - d.cheek[1] * ads).clamp(-1.25, 1.2)) * rz(head_roll) * rx(0.012 * breath);
        rig.set_torso(hq, cq, tilt(c.lean * lerp(0.15, 0.16, self.drive)) * hd);
        self.knock.apply(rig, aimed, (st.mv * 0.5).max(st.crouch)); let [kl, kr] = self.knock.shrug(); shrug = [shrug[L] + kl, shrug[R] + kr];
        let to = rig.torso(); let air = c.air;
        rig.shrug = [vec2(0.02 + lerp(0.012, 0.026, idle) * breath + 0.10 * ads + air * 0.10 + shrug[L], 0.06 * aimed + if d.gun && d.two { 0.40 * st.crouch.max(dash) } else { 0.0 }), vec2(0.02 + lerp(0.012, 0.026, idle) * breath + 0.13 * ads + air * 0.10 + shrug[R], 0.0)];
        // --- free arms: swing opposite to the legs, elbows close up on the forward stroke
        let sw = st.arm; let run = st.fold; let amp = lerp(lerp(0.24, 0.52, run), 1.30 + 0.28 * self.drive, st.sprint) * st.mv; let frame = nlerp(cq, lean * ry(lerp(chest_yaw, c.hip_yaw, 0.3)), 0.45);
        let tool = i.hold == Hold::Pickaxe; let room = self.case_off(st.crouch); let free = |s: usize| { let k = if s == R { sw } else { -sw }; let carry = if s == R && i.hold != Hold::Empty { 1.0 } else { 0.0 }; let (fore, aft) = (k.max(0.0) * self.drive, (-k).max(0.0) * self.drive * (1.0 - carry)); let a = amp * (1.0 - lerp(0.26, 0.08, self.drive) * carry) * (1.0 - 0.34 * fore - 0.09 * aft); // the back leans: the same swing would carry the hand above the shoulder
            let idle_flex = lerp(0.30 + 0.02 * breath, match i.hold { Hold::Pickaxe => 1.05, Hold::Empty => 0.3, _ => 1.45 }, carry); let flex = lerp(idle_flex, lerp(1.35, 1.58, st.sprint), run) + k * a * lerp(0.42, 0.24, st.sprint) - 0.40 * fore + 0.12 * aft;
            let bias = lerp(lerp(0.03, 0.16, carry), lerp(-0.02, lerp(0.20, -0.02, carry), st.sprint), run); let low = st.crouch * (1.0 - carry); let (mut swing, mut abd, mut flex, mut inw) = (k * a * (1.0 - 0.35 * low) + bias + 0.42 * low, lerp(0.15, 0.25, run) + st.crouch * 0.12, flex + 0.75 * low, lerp(0.12, 0.38, run) + 0.10 * low);
            if tool && s == L && !self.lobby { abd += 0.06 * (1.0 - run) * (1.0 - st.crouch) } // with the pickaxe in the right the idle left hand hangs beside the coat, not in it
            let small = s == R && i.hold == Hold::Consumable; if small { [swing, abd, flex, inw] = beside(k * a, st.sprint.max(st.crouch.min(1.0))); let (out, up) = room; abd += out; flex += up }
            // airborne: opposite arm drives through on a running jump, both arms swing up on a standing one, then spread for balance on the way down
            if air > 0.0 { let up = smoothstep(-4.0, 4.0, c.vy); let drive = if s == R { c.lead } else { -c.lead }; let damp_ = 1.0 - 0.5 * carry; swing = lerp(swing, lerp(0.10 + 0.25 * drive * c.go, lerp(0.95, 0.15 + 0.85 * drive, c.go), up) * damp_, air); abd = lerp(abd, lerp(0.85, 0.32, up) * damp_ + 0.1, air); flex = lerp(flex, lerp(0.75, 1.15, up) + 0.3 * carry, air); inw = lerp(inw, 0.1, air); }
            Loose { sh: to.sh[s], frame, swing, abd, flex: flex.clamp(0.08, 2.2), inward: inw, curl: if carry > 0.0 { 1.0 } else { lerp(lerp(0.30, 0.72, run), 0.96, st.sprint) } } };
        // --- weapon pose
        let rel = lean * ry(chest_yaw + counter * 0.8) * rx(-own * 0.6 - hunch * 0.30) * rx(pitch * 0.42); let from6 = |p: &[f32; 6]| (to.chest + rel * vec3(p[0], p[1], p[2]), rel * ry(-chest_yaw * 0.6) * ypr(p[3], p[4], p[5]));
        let bobv = vec3((TAU * st.ph).sin() * 0.012, -(2.0 * TAU * st.ph).cos() * 0.009, 0.0) * run * steady + vec3(0.0, 0.0035 * breath, 0.0) * steady;
        let (mut wp, mut wq) = from6(&d.relax); if d.two_run && !matches!(i.hold, Hold::Launcher | Hold::Hip) { wp -= rel * Vec3::Z * self.gun.as_ref().map_or(0.0, |g| g.carried_off()) } if d.gun && d.two { wp += rel * if i.hold == Hold::Hip { vec3(0.035, 0.035, 0.030) } else { Vec3::Z * 0.030 } * st.mv } /* on the move the chest is turned less and the left arm would be stretched: the gun comes back a little */ wp += ry(chest_yaw) * match i.hold { Hold::Launcher => vec3(0.0, -0.03, 0.02), Hold::Hip => vec3(0.02, 0.10, 0.0), Hold::Sniper => vec3(0.05, -0.16, -0.04), Hold::Shotgun => vec3(0.10, -0.07, -0.05), _ if d.two => vec3(0.09, -0.07, -0.05), _ => vec3(0.0, -0.05, -0.05) } * hunch; if d.gun && d.two && i.hold != Hold::Launcher { wq = wq * rx(if i.hold == Hold::Shotgun { 0.05 + 0.20 * st.mv } else { 0.18 } * hunch + self.rise * hunch.min(1.0) * if i.hold == Hold::Sniper { 1.4 } else { 1.0 }) /* a long barrel reaches further up the slope */ } /* bent over he would point at his feet: the muzzle comes up again to about 30 degrees below level, a shotgun a little less, or its long barrel comes near the crosshair */ if !self.up { self.fast = st.sprint } let fast = self.fast; // a shot out of a sprint starts from where the gun is, not on its way down to the walking hold
        if fast > 0.001 && (d.two_run || d.gun) { let (p, q) = from6(&d.sprint); let sway = (TAU * st.ph).cos() * st.mv * if d.two_run { 1.0 } else { 0.35 }; /* a pistol in one hand is kept still beside the hip */ let q = q * ypr(sway * (0.10 + 0.10 * self.drive), sway * (0.05 + 0.04 * self.drive), sway * (0.08 + 0.05 * self.drive)); let p = p + rel * vec3(sway * (0.045 + 0.030 * self.drive), (2.0 * TAU * st.ph).cos() * -(0.012 + 0.010 * self.drive), sway * (0.02 + 0.025 * self.drive)); wp = wp.lerp(p, fast); wq = nlerp(wq, q, fast); }
        // Carry across the torso, keeping the stock clear of the right shoulder.
        // The aim and reload layers below retain their sight and hand targets.
        if carry {
            let sway = st.arm * st.mv;
            let stock = self.gun.as_ref().map_or(0.0, |g| g.fore.fit().butt);
            let space = (stock - 0.16).clamp(0.0, 0.10);
            let offset = vec3(0.085 + 0.026 * sway, -0.08 + 0.05 * st.sprint + 0.028 * sway, -0.260 - space - 0.025 * sway);
            wp = wp.lerp(to.chest + ry(c.hip_yaw * st.mv * 0.18 + counter * 0.35) * offset + bobv, carry_weight);
            let yaw = if i.hold == Hold::Pistol { 0.45 } else { 1.12 };
            wq = nlerp(wq, ypr(yaw - 0.12 * st.sprint + 0.09 * sway, -0.16 + 0.07 * sway + pitch * 0.08 + self.rise * st.crouch, -0.11), carry_weight);
        }
        // at ease: the gun hangs from one hand beside the leg, muzzle to the ground; a launcher stays on the shoulder
        let low = if d.gun && !matches!(i.hold, Hold::Launcher | Hold::Hip) { ease(self.ease) } else { 0.0 };
        if low > 0.0 { let (p, y) = match i.hold { Hold::Sniper => (-0.72, 0.03), Hold::Pistol => (-1.05, -0.02), Hold::Smg => (-1.0, 0.0), _ => (-0.88, 0.0) }; wp = wp.lerp(to.sh[R] + frame * vec3(0.115, -0.50 + y + 0.003 * breath, -0.13), low); wq = nlerp(wq, frame * ypr(-0.10, p, 0.10), low); }
        let aim_q = rx(pitch);
        let stock = self.gun.as_ref().filter(|_| d.gun).map_or(0.0, |g| g.fore.fit().butt);
        if aimed > 0.001 {
            let hip = to.sh[R] + aim_q * vec3(d.aim[0], d.aim[1], d.aim[2] - (stock - 0.08).max(0.0) + 0.05 * st.crouch * saturate(pitch / 0.5)); /* bent low and shooting upward the left arm is short: the gun comes closer */ let eye = to.eye + aim_q * vec3(d.ads[0], -c.sight.unwrap_or(d.sight), d.ads[1] - stock * (1.0 - 0.6 * saturate(pitch / 0.6))); let p = if i.hold == Hold::Hip { hip } else { hip.lerp(eye, ads) }; let a = if self.up { aimed } else { ease(aimed) }; wp = wp.lerp(p, a); wq = nlerp(wq, aim_q, a);
        }
        wp += aim_q * bobv;
        // recoil: straight back along the barrel, muzzle climbs about the shoulder
        let rq = ypr(self.yaw.x, self.pitch.x, self.roll.x); wp += wq * vec3(0.0, self.pitch.x * 0.045, self.back.x); wq = wq * rq;
        let frame_c = |v: Vec3| to.chest + rel * v;
        if self.work > 0.001 {
            let w = ease(self.work); let bump = if i.action == ActionKind::Reload { window(t, 0.72, 0.765, 0.775, 0.84) * 0.030 + window(t, 0.88, 0.915, 0.92, 0.97) * 0.012 } else { window(t, 0.02, 0.12, 0.13, 0.25) * 0.012 }; let jolt = if i.action == ActionKind::Reload { window(t, 0.24, 0.32, 0.34, 0.44) * 0.10 } else { 0.0 };
            let (o, r) = match i.hold { Hold::Pistol if i.action == ActionKind::Reload && self.gun.as_ref().is_some_and(|g| g.find(Role::Crane).is_some()) => { let hit = window(t, 0.268, 0.292, 0.30, 0.37); (vec3(0.345, 0.140 - 0.025 * hit, -0.360 + 0.012 * hit), ypr(-0.250, lerp(0.80, -0.30, window(t, 0.36, 0.52, 0.86, 0.95)) + 0.10 * hit, -0.35)) }, Hold::Pistol => (vec3(0.400, 0.200, -0.330), ypr(-0.250, 0.600 - jolt, -0.800)), _ => (vec3(d.work[0], d.work[1], d.work[2]), ypr(d.work[3], d.work[4] - jolt - if i.hold == Hold::Sniper && i.action == ActionKind::Reload { 0.22 * window(t, 0.30, 0.46, 0.70, 0.84) } else { 0.0 }, d.work[5])) };
            let off = if i.action == ActionKind::Reload && d.two_run { self.gun.as_ref().map_or(0.0, |g| held_off(g, t)) } else { 0.0 }; wp = wp.lerp(frame_c(o - Vec3::Z * off) + Vec3::Y * bump, w); wq = nlerp(wq, rel * ry(-chest_yaw * 0.6) * r, w);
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
            let g = self.swing.weight();
            let mut k = [0.0; 12]; for (n, v) in k.iter_mut().enumerate() { *v = lerp(lerp(lerp(CARRY[0][n], CARRY[1][n], st.fold), CARRY[2][n], st.sprint), CARRY[3][n], saturate(st.crouch)) }
            rig.wq = rig.wq * rx(k[10] * (1.0 - g)); rig.wt += rig.wq * vec3(0.0, k[11] * (1.0 - g), 0.0); let go = sw * st.mv; let p = vec3(k[0] + k[6] * go, k[1] + k[7] * go.abs() + 0.004 * breath, k[2] - k[8] * go) + vec3(0.05, 0.10 * smoothstep(-4.0, 4.0, c.vy) + 0.03, -0.03) * air;
            let turn = if self.kind == 0 { fw * 0.20 * curve(&[(0.0, 0.0), (0.34, 1.0), (0.50, 1.0), (0.74, -0.5), (1.0, 0.0)], fid) } else { 0.0 }; let up = if self.kind == 0 { fw } else { fw * 0.6 };
            let level = (c.lean.length() - 0.50).max(0.0) * self.drive; held = Some((to.sh[R] + frame * (p + vec3(0.02, 0.05, -0.02) * up + vec3(0.0, 0.08, 0.0) * level), frame * ypr(k[3], k[4] + k[9] * go + level, k[5]) * ry(turn)));
        }
        let tuck = if d.gun { lerp(0.8, 1.0, smoothstep(0.25, 0.80, pitch)) * aimed } else { 0.0 }; // the elbow stays under the gun, so that he does not hide it from his own camera
        let on = |wp: Vec3, wq: Quat| { let q = (wq * href).normalize(); HandT { p: wp - q * wt, q, pole: rel * (vec3(lerp(0.62, 0.10, tuck), -0.75, 0.30) + /* bent over, the arm hangs nearly along this line and the elbow would tip from side to side */ if !d.gun || !d.two { Vec3::ZERO } else if i.hold == Hold::Launcher { vec3(0.30, 0.50, 0.0) } else { Vec3::Z * 0.40 } * hunch).lerp(vec3(0.10, -1.0, -0.10), if stock > 0.0 && i.hold != Hold::Smg { aimed } else { 0.0 }).lerp(vec3(0.70, -0.70, 0.10), if i.hold == Hold::Pistol { ease(self.work) } else { 0.0 }), curl: 1.0 } };
        let one_hand = !d.gun && !d.two || (d.gun && !d.two_run); // carried in the swinging arm when nothing else is going on
        let mut rh = if one_hand { let w = if d.gun { PISTOL_SWING * st.sprint * (1.0 - aimed) * (1.0 - self.work) } else { 1.0 }; let arm = self.pack.hand(R, free(R), (to.chest, cq), run); on(wp, wq).mix(&if i.hold == Hold::Consumable { across_view(arm) } else { arm }, w) } else { on(wp, wq) };
        if let Some((p, q)) = held { let q = (q * rig.wq.conjugate()).normalize(); rh = HandT { p: p - q * rig.wt, q, pole: frame * vec3(0.55, -0.35, 0.75), curl: 1.0 } }
        if self.item.is_some_and(hangs) && i.hold == Hold::Consumable { rig.wq = nlerp(rig.wq, hanging(rh.q, rig.wq), 1.0 - ease(self.work)) }
        let swap_w = if i.action == ActionKind::Swap && one_hand { 1.0 - smoothstep(0.12, 0.85, t) } else { 0.0 }; if swap_w > 0.0 { rh = rh.mix(&on(wp, wq), swap_w) }
        let mut lh = self.pack.hand(L, free(L), (to.chest, cq), run); let mut lw = self.two * if d.gun { 1.0 - ease(self.ease) } else { 1.0 }; let mut grip2 = d.grip2; let af = ry(chest_yaw * 0.25) * rx(pitch * 0.62);
        let key_hand = |k: &[f32; 9]| { let (p, h, n) = (vec3(k[0], k[1], k[2]), vec3(k[3], k[4], k[5]), vec3(k[6], k[7], k[8])); let q = hand_rot(R, af * h, af * n); HandT { p: to.chest + af * p - q * wt, q, pole: af * vec3(0.75, -0.55, 0.45), curl: 1.0 } };
        let mut turned = 0.0; let two_way = self.swing.weight();
        // the arm that reaches across the chest lifts its elbow and brings it forward, so that the forearm passes in front of the trunk
        let over = self.swing.place(0.0) * two_way;
        // at a target only between the blows (each arm at its own time), so that the hit itself keeps the arm it needs; not in the sneak, where the arc is low enough
        let lift = |k: f32, a: f32, b: f32| if self.strike.on { k * smoothstep(a, b, t).max(1.0 - smoothstep(0.05, 0.20, t)) } else { 1.0 - self.strike.low };
        let across = [saturate(over * 1.5) * lift(0.55, 0.45, 0.65), saturate(-over * 1.5) * lift(0.50, 0.62, 0.87)];
        if two_way > 0.0 {
            // the tool on its arc. The haft is round: it turns in the fist until the wrist is straight, so forehand and backhand need no other grip
            let hung = ry(chest_yaw) * rx(self.jar.x) * ry(-chest_yaw) * af; let (p, tool) = self.swing.tool(0.0); let tq = hung * tool; let palm = to.chest + af * p; let ax = tq * Vec3::Y; let held = rig.wq;
            let elbow = to.sh[R] + af * vec3(0.06, -0.26, -0.10).lerp(vec3(0.17, -0.25, 0.05), self.swing.place(0.0) * 0.5 + 0.5); let flat = |v: Vec3| (v - ax * v.dot(ax)).normalize_or(Vec3::NEG_Z); let (now, want) = (flat(tq * held.conjugate() * b.h0[R]), flat(palm - elbow));
            let roll = self.swing.settle(now.cross(want).dot(ax).atan2(now.dot(want))); let q = (tq * ry(roll) * held.conjugate()).normalize(); turned = roll * two_way; rig.wq = (held * ry(-turned)).normalize();
            rh = rh.mix(&HandT { p: palm - q * rig.wt, q, pole: af * vec3(0.80, -0.50, 0.35).lerp(vec3(0.75, -0.10, -0.45), across[R]), curl: 1.0 }, two_way);
            if self.strike.on { let w = self.strike.weight(t); rig.pin = self.strike.pin(t); { let h = self.strike.hold; let (p, tool) = self.swing.tool(UP_FROM * (1.0 - smoothstep(h, h + BACK, t))); rig.free = hung * tool; rig.up = to.chest + af * p; }
                if w > 0.0 { let side = self.strike.side; let tip = anim_swing::MAUL; let sh = to.sh[R]; let tq = Strike::frame(self.strike.at, sh, self.strike.lie, side); let h = self.strike.hold; let from = (h - 0.055).max(SWING_HIT_T + 0.004); let back = 0.13 * window(t, from, from + 0.055, from + 0.085, h + 0.25);
                    rig.hit = self.strike.at; rig.face = tip - Vec3::Z * back; rig.tool = tq; rh.p += af * vec3(0.16 * side, 0.05, -0.09) * window(t, 0.13, 0.20, 0.225, SWING_HIT_T);
                    let palm = self.strike.at - tq * rig.face; let elbow = sh + af * vec3(0.17, -0.25, 0.05); let ax = tq * Vec3::Y; let flat = |v: Vec3| (v - ax * v.dot(ax)).normalize_or(Vec3::NEG_Z); let (now, want) = (flat(tq * rig.wq.conjugate() * b.h0[R]), flat(palm - elbow));
                    let roll = now.cross(want).dot(ax).atan2(now.dot(want)).clamp(-1.35, 1.35); let q = (tq * ry(roll) * rig.wq.conjugate()).normalize(); rig.wq = (rig.wq * ry(-roll * w)).normalize(); turned += roll * w;
                    rh = rh.mix(&HandT { p: palm - q * rig.wt, q, pole: af * vec3(0.80, -0.55, 0.35), curl: 1.0 }, w) } }
        }
        if i.action == ActionKind::None || i.action == ActionKind::Throw && self.drawn > 0.0 { if self.drawn > 0.0 { rh = rh.mix(&key_hand(&DRAWN_K), self.drawn); lw *= 1.0 - self.drawn;
            let q = hand_rot(L, af * vec3(0.15, 0.25, -1.0), af * vec3(0.3, -0.9, -0.1)); lh = lh.mix(&HandT { p: to.chest + af * vec3(-0.17, 0.12, -0.50), q, pole: af * vec3(-0.8, -0.6, 0.3), curl: 0.2 }, self.drawn) } }
        match i.action {
            ActionKind::Throw => { let h = key_hand(&curve_n(THROW_K, if t < THROW_RELEASE_T { t.max(DRAWN * self.drawn) } else { t })); rh = rh.mix(&h, smoothstep(0.0, 0.05 + 0.09 * self.drawn, t) * (1.0 - smoothstep(0.84, 1.0, t))); if t > THROW_RELEASE_T { rh.curl = lerp(rh.curl, 0.12, window(t, THROW_RELEASE_T, 0.27, 0.66, 0.84)) }
                // the free arm points at the target, then pulls in to drive the shoulders round
                let w = window(t, 0.0, 0.10, 0.50, 1.0); let u = ease((t - 0.13) * 6.0); let q = hand_rot(L, af * vec3(0.15, 0.25, -1.0).lerp(vec3(0.3, -0.5, -0.6), u), af * vec3(0.3, -0.9, -0.1)); lh = lh.mix(&HandT { p: to.chest + af * vec3(-0.17, 0.20, -0.52).lerp(vec3(-0.24, -0.16, -0.12), u), q, pole: af * vec3(-0.8, -0.6, 0.3), curl: 0.2 }, w); lw = 0.0 }
            ActionKind::Consume => { let w = self.use_window(t); let (r, l) = self.use_hands(t, to.chest, rel, to.eye + rig.hdq * vec3(-0.03, -0.065, -0.016), rig.hdq, &on); rh = rh.mix(&r, w); lh = lh.mix(&l, w); lw = 0.0 }
            ActionKind::Open => { let w = window(t, 0.0, 0.28, 0.72, 1.0); let up = smoothstep(0.38, 0.68, t); let f = ry(chest_yaw); let hand = |s: usize| { let k = sgn(s); let q = hand_rot(s, f * vec3(-k * 0.15, lerp(-0.5, 0.35, up), -0.9), f * vec3(-k * 0.35, 0.8, -0.3 * up)); HandT { p: to.chest + f * vec3(k * 0.20, lerp(-0.42, 0.02, up), lerp(-0.34, -0.40, up)), q, pole: f * vec3(k * 0.7, -0.5, 0.6), curl: 0.55 } };
                lh = lh.mix(&hand(L), w); lw *= 1.0 - w; if i.hold == Hold::Empty || !d.gun { rh = rh.mix(&hand(R), w) } }
            _ => {}
        }
        // both fists turn about the haft together
        let fist = rh.q * rig.wq * ry(turned);
        // --- the weapon as actually held (follows the strong hand, whatever drove it)
        let (hq_w, hp_w) = (rh.q * rig.wq, rh.p + rh.q * rig.wt);
        // bolt: the strong hand leaves the grip, works the bolt and comes back; the weapon stays in the shoulder
        if i.action == ActionKind::BoltCycle && d.gun {
            let w = window(t, 0.02, 0.20, 0.74, 0.96); let o = self.gun.as_ref().and_then(|g| bolt_hand(g, t)).map(|v| [v.x, v.y, v.z]).unwrap_or(curve_n(&[(0.0, [0.045, 0.085, -0.03]), (0.20, [0.055, 0.085, -0.03]), (0.32, [0.050, 0.125, -0.025]), (0.46, [0.050, 0.125, 0.065]), (0.62, [0.050, 0.125, -0.025]), (0.74, [0.055, 0.085, -0.03])], t)); let q = hand_rot(R, hq_w * vec3(-0.35, 0.25, -0.85), hq_w * vec3(-0.75, -0.45, 0.2));
            rig.wfree = Some((hp_w, hq_w, w)); rh = rh.mix(&HandT { p: hp_w + hq_w * vec3(o[0], o[1], o[2]) - q * (b.h0[R] * 0.085 + b.p0[R] * 0.018), q, pole: rel * vec3(0.85, -0.6, 0.35), curl: 0.6 }, w);
        }
        // a handle on the right: the same hand racks it at the end of a reload
        if let (ActionKind::Reload, Some((v, w))) = (i.action, self.gun.as_ref().filter(|_| d.gun).and_then(|g| rack_hand(g, t))) { let q = hand_rot(R, hq_w * vec3(-0.35, 0.25, -0.85), hq_w * vec3(-0.75, -0.45, 0.2)); rig.wfree = Some((hp_w, hq_w, w)); rh = rh.mix(&HandT { p: hp_w + hq_w * v - q * (b.h0[R] * 0.085 + b.p0[R] * 0.018), q, pole: rel * vec3(0.85, -0.6, 0.35), curl: 0.7 }, w) }
        // --- support hand
        let lsh = to.sh[L] + cq * vec3(0.0, 0.0, -0.03); let sock = c.left.unwrap_or(vec3(d.left[0], d.left[1], d.left[2])); let sock = within_reach(i.hold, sock); let sock = sock - Vec3::Y * if i.hold == Hold::Pickaxe { self.strike.slid } else { 0.0 }; let blow = self.swing.on > 0.0 || i.action == ActionKind::Swing; if blow { grip2 = Grip2::Handle }
        // a two-handed blow: how far up the haft this hand must be to reach it; it goes there at once and glides back
        let up = { let mut need = 0.0f32; if grip2 == Grip2::Handle && blow { let q = hand_rot(L, fist * vec3(0.12, -0.05, -1.0), fist * vec3(1.0, 0.0, 0.10)); let ax = hq_w * Vec3::Y; let max = b.arm[L].reach() * 0.94; let r = hp_w + hq_w * sock - q * (b.h0[L] * 0.072 + b.p0[L] * d.thick) - lsh; let hb = r.dot(ax); let disc = hb * hb - (r.length_squared() - max * max); if r.length() > max { need = (-hb - disc.max(0.0).sqrt()).clamp(0.0, 0.33) } } self.strike.up = need.max(self.strike.up); self.strike.up };
        let place = |at: At| -> HandT { let at = self.gun.as_ref().filter(|_| d.gun).map_or(at, |g| g.support(at)); match at {
            At::Fore(x, y, z) => { let (h, n) = match grip2 { Grip2::Cradle => (vec3(0.50, 0.24, -0.83), vec3(0.30, 0.93, 0.22)), Grip2::Wrap => (vec3(0.34, -0.12, -0.93), vec3(0.92, 0.05, 0.30)), Grip2::Handle => (vec3(0.12, -0.05, -1.0), vec3(1.0, 0.0, 0.10)), Grip2::Edge => (vec3(0.35, 0.05, -0.93), vec3(0.93, 0.0, 0.35)) };
                let fit = self.gun.as_ref().filter(|_| d.gun && grip2 == Grip2::Cradle).map(|g| g.fore.fit()); let (h, n) = fit.map_or((h, n), |f| f.hand()); let held = if grip2 == Grip2::Handle { fist } else { hq_w }; let q = hand_rot(L, held * h, held * n); let off = q * (b.h0[L] * 0.072 + b.p0[L] * if grip2 == Grip2::Handle { d.thick } else { fit.map_or(0.020, |f| f.palm) }); let mut p = hp_w + hq_w * (sock + vec3(x, y, z - fit.map_or(0.0, |f| f.ahead))) - off;
                // a two-handed blow: slide along the haft to the nearest place this arm can reach, never let go
                if grip2 == Grip2::Handle && blow { p += hq_w * Vec3::Y * up }
                // if the fore-end is out of reach, choke up on it rather than letting go
                let max = b.arm[L].reach() * 0.98 + if d.gun { 0.06 * st.crouch.max(dash) } else { 0.0 }; /* crouched and at a sprint the left shoulder comes forward with the hand */ if (p - lsh).length() > max && grip2 == Grip2::Cradle { let ax = hq_w * Vec3::Z; let r = p - lsh; let hb = r.dot(ax); let disc = hb * hb - (r.length_squared() - max * max); let s = if disc > 0.0 { (-hb - disc.sqrt()).max(0.0) } else { (-hb).max(0.0) }; p += ax * s.min(-(sock.z + z) - 0.10).max(0.0); }
                HandT { p, q, pole: rel * match grip2 { Grip2::Cradle => vec3(-0.50, -0.85, 0.10), _ => vec3(-0.70, -0.75, 0.15).lerp(vec3(-0.75, -0.30, -0.45), across[L]) }, curl: match grip2 { Grip2::Cradle => fit.map_or(0.62, |f| f.curl()), Grip2::Wrap => 0.85, Grip2::Handle => 1.0, Grip2::Edge => 0.7 } } }
            At::W(x, y, z) => { let v = vec3(x, y, z); let q = hand_rot(L, hq_w * vec3(0.45, 0.35, -0.82), hq_w * vec3(0.85, 0.30, 0.35)); HandT { p: hp_w + hq_w * v - q * (b.h0[L] * 0.075 + b.p0[L] * 0.028), q, pole: rel * vec3(-0.75, -0.75, 0.15), curl: 0.75 } }
            At::P(_, _, _, _, curl) => { let (p, q) = grip_frame(at); HandT { p: hp_w + hq_w * p, q: (hq_w * q).normalize(), pole: rel * vec3(-0.75, -0.75, 0.15), curl } }
            At::C(x, y, z) => { let q = hand_rot(L, rel * vec3(0.25, -0.65, -0.55), rel * vec3(0.9, -0.1, 0.35)); HandT { p: frame_c(vec3(x, y, z)), q, pole: rel * vec3(-0.75, -0.2, 0.9), curl: 0.6 } }
        } };
        if lw > 0.001 {
            let (hug, aside) = (std::cell::Cell::new(1.0f32), std::cell::Cell::new(0.0f32)); let path = |k: &[(f32, At)]| { let mut n = 0; while n + 2 < k.len() && t > k[n + 1].0 { n += 1 } let u = ease((t - k[n].0) / (k[n + 1].0 - k[n].0).max(1e-3)); let on = |a: At| matches!(a, At::Fore(..)) as u8 as f32; hug.set(lerp(on(k[n].1), on(k[n + 1].1), u)); let own = |a: At| matches!(a, At::C(..)) as u8 as f32; aside.set(lerp(own(k[n].1), own(k[n + 1].1), u)); place(k[n].1).mix(&place(k[n + 1].1), u) };
            let tg = match i.action {
                ActionKind::Reload if d.gun => match self.gun.as_ref().and_then(|g| mag_reload(g).map(|k| path(&k)).or_else(|| rocket_reload(g).map(|k| path(&k)))) { Some(h) => h, None => path(match i.hold { Hold::Pistol => MAG_PISTOL, Hold::Launcher => TUBE_LAUNCHER, _ => MAG_RIFLE }) }, ActionKind::ReloadShell if d.gun => match self.gun.as_ref().and_then(shell_reload) { Some(k) => path(&k), None => path(SHELL) },
                ActionKind::PumpCycle if d.gun => place(At::Fore(0.0, 0.0, self.gun.as_ref().and_then(|g| g.find(Role::Pump)).map_or(0.105, |(_, p)| p.travel) * pump_at(t))),
                ActionKind::PlacePiece => { let w = window(t, 0.0, 0.25, 0.35, 0.95); let q = hand_rot(L, af * vec3(0.2, 0.55, -0.8), af * vec3(0.15, -0.55, -0.8)); place(At::Fore(0.0, 0.0, 0.0)).mix(&HandT { p: to.chest + af * vec3(-0.14, 0.10, -0.46), q, pole: af * vec3(-0.8, -0.6, 0.2), curl: 0.15 }, w) }
                ActionKind::EditPiece => { let a = self.act_time * TAU * 0.8; let w = window(self.act_time, 0.0, 0.12, 1e6, 2e6) * (1.0 - smoothstep(0.92, 1.0, t)); let q = hand_rot(L, af * vec3(0.25, 0.45, -0.85), af * vec3(0.1, -0.8, -0.55)); place(At::Fore(0.0, 0.0, 0.0)).mix(&HandT { p: to.chest + af * vec3(-0.10 + 0.11 * a.sin(), 0.10 + 0.05 * (a * 2.0).cos(), -0.42), q, pole: af * vec3(-0.8, -0.6, 0.2), curl: 0.45 }, w) }
                _ => place(At::Fore(0.0, 0.0, 0.0)),
            };
            if matches!(i.action, ActionKind::PlacePiece | ActionKind::EditPiece) { hug.set(0.0) } self.hug = lw * hug.get(); let mut tg = tg;
            if d.gun { // to and from the belt the hand goes round his front, not through it; and where it works close before the chest, the elbow is out in front as well
                let h = rel.conjugate() * (tg.p - to.chest); let front = -0.20 * (1.0 - (h.x / 0.22).powi(2)).max(0.0); let h2 = h.with_z(lerp(h.z, h.z.min(front), smoothstep(0.0, 0.4, aside.get()))); tg.p += rel * (h2 - h);
                tg.pole = tg.pole.normalize_or(Vec3::NEG_Y).lerp(rel * vec3(-0.62, -0.75, 0.10), aside.get() * smoothstep(-0.08, -0.22, h2.z)).lerp(rel * vec3(-0.35, -0.25, -0.90), smoothstep(lerp(-0.26, -0.31, self.work), lerp(-0.14, -0.16, self.work), h2.z) * smoothstep(-0.02, 0.12, h2.x));
                if i.action == ActionKind::ReloadShell { tg.pole = tg.pole.lerp(rel * vec3(-0.90, -0.30, -0.40), self.fast * (4.0 * self.work * (1.0 - self.work)).min(1.0)) } /* out of a sprint the gun comes up from his side: the elbow goes round outside, not through his ribs */ }
            lh = lh.mix(&tg, lw);
        }
        if fw > 0.001 && !d.gun { let (r, l) = self.fidget_hands(i.hold, fid, to.chest, rel, &on, [&lh, &rh]); rh = rh.mix(&r, fw); lh = lh.mix(&l, fw); }
        rig.hand = [lh, rh];
    }
    /// The three ways to use something up. Returns (right, left); `on` puts the right hand on an item posed at (p, q).
    fn use_hands(&self, t: f32, chest: Vec3, rel: Quat, mouth: Vec3, head: Quat, on: &dyn Fn(Vec3, Quat) -> HandT) -> (HandT, HandT) {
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
                let q = rel * ypr(lerp(0.20, 0.45, c) + 0.10 * a, lerp(0.12, 1.02, c), lerp(0.12, 0.30, c) - 0.55 * pop); let p = chest + rel * o; let top = if big { 0.105 } else { 0.062 };
                // Rotate about the mouthpiece rather than orbiting it around the wrist.
                let sip = if matches!(self.item, Some(ItemKind::ShieldSmall | ItemKind::ShieldBig)) { window(t, 0.14, 0.35, 0.79, 0.94) } else { 0.0 };
                let drink = head * rx(1.50 + 0.25 * smoothstep(0.34, 0.80, t));
                let q = nlerp(q, drink, sip);
                let p = p.lerp(mouth - drink * vec3(0.0, if big { 0.126 } else { 0.074 }, if big { -0.062 } else { 0.0 }), sip);
                let cap = palm(p + q * vec3(-0.01, top + 0.012, if big { -0.05 } else { 0.0 }), rel.conjugate() * (q * vec3(0.55 + 0.35 * a, -0.25, -0.80)), rel.conjugate() * (q * vec3(0.15, -0.97, 0.05)), vec3(-0.95, -0.15, 0.15), 0.66);
                let push = palm(p + q * vec3(-0.01, if big { -0.128 } else { -0.070 }, if big { -0.06 } else { 0.0 }), vec3(0.72, 0.62, -0.20), vec3(0.15, 0.10, 0.98), vec3(-0.85, -0.60, -0.10), 0.22); let wide = HandT { p: at(-0.36, -0.10, -0.24), q: hand_rot(L, rel * vec3(-0.55, 0.25, -0.80), rel * vec3(0.35, 0.80, 0.0)), pole: rel * vec3(-0.6, -0.8, 0.3), curl: 0.10 };
                (HandT { pole: rel * vec3(0.85, -0.60, 0.15), ..on(p, q) }, cap.mix(&push, c.min(1.0).max(sip)).mix(&wide, pop))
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
