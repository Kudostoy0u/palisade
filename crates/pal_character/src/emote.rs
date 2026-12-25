//! Gestures: from a written movement to the whole body.
//!
//! One clip is one function `fn(Clock) -> Pose` in an `emote_*.rs` file. It says, for any moment, where hips, chest,
//! head, hands and feet are; nothing is remembered between frames, so a loop cannot drift. [`Performer`] turns
//! that into a [`Rig`]: it adds breath, lets the arms follow the chest a little late, keeps every planted foot
//! exactly where it stands and takes a small step where a foot has to be elsewhere. The table is [`clip`].
//!
//! Axes as everywhere: +X is his right, +Y up, **front is -Z**. Metres, radians, seconds.
use super::anim_gait::{Gait, ANKLE_BACK, ANKLE_UP};
use super::anim_math::*;
use pal_core::math::*;
use pal_core::{skeleton::J, *};
use std::f32::consts::{PI, TAU};

#[path = "emote_beat.rs"]
mod emote_beat;
#[path = "emote_camp.rs"]
mod emote_camp;
#[path = "emote_ground.rs"]
mod emote_ground;
#[path = "emote_signal.rs"]
mod emote_signal;
#[path = "emote_wires.rs"]
mod emote_wires;
#[path = "emote_weather.rs"]
mod emote_weather;
#[path = "emote_work.rs"]
mod emote_work;
#[path = "emote_rope.rs"]
mod emote_rope;

/// The written movement of a gesture. `second`: the other half of a pair.
fn clip(emote: Emote, second: bool) -> fn(Clock) -> Pose {
    match (emote, second) {
        (Emote::LevelBest, _) => emote_signal::level_best,
        (Emote::AllClear, _) => emote_signal::all_clear,
        (Emote::DustOff, _) => emote_camp::dust_off,
        (Emote::KettlesOn, _) => emote_camp::kettles_on,
        (Emote::PaceItOut, _) => emote_ground::pace_it_out,
        (Emote::HoldTheStaff, false) => emote_ground::staff_holds,
        (Emote::HoldTheStaff, true) => emote_ground::staff_sights,
        (Emote::StakeIt, _) => emote_work::stake_it,
        (Emote::SoundTheDeep, _) => emote_work::sound_the_deep,
        (Emote::TidesIn, _) => emote_weather::tides_in,
        (Emote::SquallWatch, _) => emote_weather::squall_watch,
        (Emote::Dowsing, _) => emote_wires::dowsing,
        (Emote::HaulLine, false) => emote_rope::haul_first,
        (Emote::HaulLine, true) => emote_rope::haul_second,
        (Emote::BilgePump, _) => emote_beat::bilge_pump,
        (Emote::BellBuoy, _) => emote_beat::bell_buoy,
        (Emote::Sandpiper, _) => emote_beat::sandpiper,
    }
}

/// The head of the stake in Stake It.
pub(super) fn stake_top(t: f32) -> Vec3 {
    emote_work::stake_top(t)
}
pub(super) use emote_work::{lead_at, line_at, MARK_SHOWN};
/// Foot of the pump in Bilge Pump, and the height of its handle.
pub(super) const PUMP: Vec3 = vec3(0.0, 0.0, emote_beat::PUMP_AT);
pub(super) fn pump_handle(t: f32, def: &EmoteDef) -> f32 {
    emote_beat::handle(def.phase(t), def.enter)
}

/// False while nobody has written the movement yet: then it is neither tested nor offered.
#[cfg(test)]
pub(super) fn written(emote: Emote) -> bool {
    (emote as usize) < EMOTES_READY
}

/// Seconds the arms are behind the chest that carries them.
const ARMS_LATE: f32 = 0.07;
/// How much of its full length the straighter leg may use. 1 would lock the knee.
const LEG_USED: f32 = 0.982;
/// A planted foot that is further than this from where the clip wants it takes a step (metres), and how long that takes.
const FOOT_OFF: f32 = 0.03;
const FIX_SECONDS: f32 = 0.24;
/// Half-life of what is left of the pose before, when a gesture begins and when it ends (seconds).
pub(super) const BEGIN: f32 = 0.10;
pub(super) const END: f32 = 0.10;
/// So long after the end nothing of the gesture is left in the trunk.
const LEGS_SECONDS: f32 = 0.9;
/// A foot turns no faster than this then, radians per second.
const FOOT_TURNS: f32 = 10.0;
/// What moves a foot faster than this then (metres a second) is a leap: the foot goes there by itself, so much of the way a second.
const LEAP: f32 = 3.6;
/// Added for each metre per second of the body: a foot in the air overtakes it.
const LEAP_PACE: f32 = 2.2;
const LEAP_GOES: f32 = 10.0;

// ------------------------------------------------------------------------------------------------ time and curves

/// The moment a clip is asked about. Knows where the repeating part begins, so that curves close.
#[derive(Clone, Copy, Debug)]
pub(super) struct Clock {
    /// Seconds in the written movement: `0..enter + seconds`.
    pub t: f32,
    enter: f32,
    len: f32,
    loops: bool,
    /// At least once round already: what lies before the beginning of the loop is its end.
    round: bool,
}

impl Clock {
    fn new(def: &EmoteDef, t: f32) -> Clock {
        let round = def.loops && t >= def.enter + def.seconds;
        Clock { t: def.phase(t), enter: def.enter, len: def.seconds, loops: def.loops, round }
    }

    /// The same clip `by` seconds ago: for everything that follows something else.
    pub fn late(self, by: f32) -> Clock {
        let mut t = self.t - by;
        if self.round && t < self.enter {
            t += self.len;
        }
        Clock { t, ..self }
    }

    /// `n` whole waves in one round, -1..1. Starts at `at` of a wave (0..1).
    pub fn wave(self, n: i32, at: f32) -> f32 {
        ((self.t - self.enter) / self.len * n as f32 * TAU + at * TAU).sin()
    }

    /// Up to four neighbouring keys round now, their times unrolled across the seam of a loop.
    fn near<K: Copy>(self, keys: &[(f32, K)]) -> ([(f32, K); 4], usize) {
        let mut all = [keys[0]; 4];
        let (first, last) = (keys[0].0, keys[keys.len() - 1].0);
        // The first key of the repeating part is also its last: write it once.
        if !self.loops && self.t >= last {
            return ([keys[keys.len() - 1]; 4], 1);
        }
        if self.t < first && !self.round {
            return (all, 1);
        }
        // keys of the repeating part only; those of the beginning are never seen again
        let start = keys.iter().position(|k| k.0 >= self.enter - 1e-4).unwrap_or(0);
        let get = |n: i32| -> Option<(f32, K)> {
            if !self.loops {
                return usize::try_from(n).ok().and_then(|n| keys.get(n)).copied();
            }
            let (low, count) = (start as i32, (keys.len() - start) as i32);
            if n >= low + count {
                let over = n - low - count;
                return Some((keys[start + (over % count) as usize].0 + self.len * (over / count + 1) as f32, keys[start + (over % count) as usize].1));
            }
            if n < low && self.round {
                let back = (n - low).rem_euclid(count);
                return Some((keys[start + back as usize].0 - self.len, keys[start + back as usize].1));
            }
            usize::try_from(n).ok().map(|n| keys[n])
        };
        let mut now = if self.round { start as i32 - 1 } else { 0 };
        while get(now + 1).is_some_and(|k| k.0 <= self.t) {
            now += 1;
        }
        let mut count = 0;
        for n in now - 1..now + 3 {
            // two keys at the same moment (first and last of a loop) are one
            if let Some(k) = get(n) {
                if count == 0 || k.0 > all[count - 1].0 + 1e-4 {
                    all[count] = k;
                    count += 1;
                }
            }
        }
        (all, count)
    }

    fn many<const N: usize>(self, keys: &[(f32, [f32; N])]) -> [f32; N] {
        let (near, count) = self.near(keys);
        curve_n(&near[..count.max(1)], self.t)
    }

    /// A curve through these keys: flat at its extremes, flowing through everything between, closed in a loop.
    pub fn c(self, keys: &[(f32, f32)]) -> f32 {
        let (near, count) = self.near(keys);
        curve(&near[..count.max(1)], self.t)
    }

    /// The same for three values at once.
    pub fn v(self, keys: &[(f32, [f32; 3])]) -> Vec3 {
        Vec3::from(self.many(keys))
    }
}

// ------------------------------------------------------------------------------------------------ the pose

/// What a hand position is measured from.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum On {
    /// The shoulder of that arm, axes of the chest, a little late.
    Shoulder,
    /// The chest joint (1.26 m), axes of the chest. For touching the body.
    Chest,
    /// The hip joint (0.98 m), axes of the hips.
    Hips,
    /// The head joint (1.59 m, the crown is 23 cm above it), axes of the head.
    Head,
    /// The ground between his feet; does not move with him.
    Floor,
}

/// One position of an arm. `Hang` for arms that are free, `At` for a hand that has somewhere to be.
#[derive(Clone, Copy, Debug)]
pub(super) enum Arm {
    /// Radians: upper arm forward, upper arm out, elbow bend, forearm across the body. Curl of the fingers 0..1.
    Hang { swing: f32, out: f32, bend: f32, across: f32, curl: f32 },
    /// `p` wrist, `fingers` where the knuckles point, `palm` where the palm looks, `elbow` where the elbow points.
    At { on: On, p: Vec3, fingers: Vec3, palm: Vec3, elbow: Vec3, curl: f32 },
}

pub(super) const fn hang(swing: f32, out: f32, bend: f32, across: f32, curl: f32) -> Arm {
    Arm::Hang { swing, out, bend, across, curl }
}

pub(super) const fn at(on: On, p: [f32; 3], fingers: [f32; 3], palm: [f32; 3], elbow: [f32; 3], curl: f32) -> Arm {
    Arm::At {
        on,
        p: Vec3::from_array(p),
        fingers: Vec3::from_array(fingers),
        palm: Vec3::from_array(palm),
        elbow: Vec3::from_array(elbow),
        curl,
    }
}

/// Turns a thumb in the space of the hand: negative stands it up at the side of the hand, positive closes it over the fingers.
pub(super) fn thumb(side: usize, by: f32) -> Quat {
    let b = binds();
    if by < 0.0 {
        // from along the hand to its upper edge, about the normal of the palm
        return Quat::from_axis_angle(b.h0[side].cross(-Vec3::Z).normalize_or(Vec3::Y), -by);
    }
    // along the hand, out of the palm, and over to the little finger: so it lies on the closed forefinger, over the opening of the fist
    const ACROSS: Vec3 = vec3(0.85, 0.35, 0.30);
    let (along, palm) = (b.h0[side], b.p0[side]);
    let over = (along * ACROSS.x + palm * ACROSS.y + Vec3::Z * ACROSS.z).normalize();
    let lies = (along - Vec3::Z).normalize();
    Quat::IDENTITY.slerp(Quat::from_rotation_arc(lies, over), by.min(1.2))
}

/// The thumb closes with the fingers: beside a fist it would stand off like a sign. `written` is what the clip says, negative raises it on purpose.
fn closed_thumb(curl: f32, written: f32) -> f32 {
    let with_fingers = 0.9 * smoothstep(0.30, 0.90, curl);
    if written < 0.0 { lerp(with_fingers, written, (-written).min(1.0)) } else { with_fingers.max(written) }
}

/// An arm that has nothing to do.
pub(super) const REST: Arm = hang(0.03, 0.15, 0.30, 0.20, 0.32);

/// The way of one arm through the clip.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hand {
    pub keys: &'static [(f32, Arm)],
    /// Seconds behind the clock.
    pub late: f32,
    /// Moves the hand on top of the keys, axes of the chest: shakes, beats, small circles.
    pub nudge: Vec3,
    /// Turns the hand on top of the keys, about its own axes: x bends the wrist, y waves it, z rolls the forearm.
    pub twist: Vec3,
    /// Radians: negative stands the thumb up out of the fist, positive closes it over the fingers.
    pub thumb: f32,
    /// Pointing finger on top of the curl, radians; negative stretches it out. It exists only on the right.
    pub point: f32,
    /// Curl of the fingers instead of the one in the keys: for fingers that work on their own.
    pub curl: Option<f32>,
}

impl Hand {
    pub const fn new(keys: &'static [(f32, Arm)]) -> Hand {
        Hand { keys, late: 0.0, nudge: Vec3::ZERO, twist: Vec3::ZERO, thumb: 0.0, point: 0.0, curl: None }
    }
}

/// One foot: middle of the ball on the ground (x, z), turned out, and what it does there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sole {
    pub ball: Vec2,
    pub yaw: f32,
    /// Radians the heel is up; negative = toes up, standing on the heel.
    pub heel: f32,
    /// Metres the whole foot is off the ground.
    pub lift: f32,
    /// Carries weight: stays exactly where it is.
    pub down: bool,
}

/// Where the feet of somebody at ease stand, left and right: x, z, yaw.
pub(super) const FEET: [[f32; 3]; 2] = [[-0.125, -0.155, 0.12], [0.130, -0.115, -0.20]];

/// The whole body at one moment.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pose {
    /// From standing at ease: right, up (negative bends the knees), back.
    pub hips: Vec3,
    /// Yaw (+ left), lean forward, tilt to the right.
    pub hip: Vec3,
    /// The same for the chest, measured from the world and not from the hips.
    pub chest: Vec3,
    /// Yaw (+ left), up, tilt to the right; measured from the world, so a steady look stays steady.
    pub head: Vec3,
    /// Each shoulder: up, forward (radians).
    pub shrug: [Vec2; 2],
    pub hands: [Hand; 2],
    pub feet: [Sole; 2],
    /// How deep he breathes, 1 = standing at ease.
    pub breath: f32,
}

impl Default for Pose {
    fn default() -> Pose {
        const HANGING: &[(f32, Arm)] = &[(0.0, REST)];
        Pose {
            hips: Vec3::ZERO,
            hip: Vec3::ZERO,
            chest: Vec3::ZERO,
            head: Vec3::ZERO,
            shrug: [Vec2::ZERO; 2],
            hands: [Hand::new(HANGING); 2],
            feet: [stand(L), stand(R)],
            breath: 1.0,
        }
    }
}

// ------------------------------------------------------------------------------------------------ feet

/// The foot of somebody at ease.
pub(super) fn stand(side: usize) -> Sole {
    let [x, z, yaw] = FEET[side];
    Sole { ball: vec2(x, z), yaw, heel: 0.0, lift: 0.0, down: true }
}

/// One step: from when to when, where to (x, z, yaw), how high (metres).
#[derive(Clone, Copy, Debug)]
pub(super) struct Step {
    pub from: f32,
    pub till: f32,
    pub to: [f32; 3],
    pub lift: f32,
}

pub(super) const fn step(from: f32, till: f32, to: [f32; 3], lift: f32) -> Step {
    Step { from, till, to, lift }
}

/// A foot that stands at `home` and takes these steps, in order.
pub(super) fn steps(k: Clock, home: [f32; 3], moves: &[Step]) -> Sole {
    let mut here = home;
    for m in moves {
        if k.t >= m.till {
            here = m.to;
            continue;
        }
        if k.t > m.from {
            let u = (k.t - m.from) / (m.till - m.from);
            let way = ease(u);
            // rolls off the ball, comes down heel first
            let heel = curve(&[(0.0, 0.0), (0.27, 0.40), (0.62, 0.05), (0.85, -0.10), (1.0, 0.0)], u);
            return Sole {
                ball: vec2(lerp(here[0], m.to[0], way), lerp(here[1], m.to[1], way)),
                yaw: lerp(here[2], m.to[2], way),
                // a quick step has no time to roll
                heel: heel * saturate(m.lift * 14.0) * saturate((m.till - m.from) / 0.42),
                lift: m.lift * curve(&[(0.0, 0.0), (0.42, 1.0), (1.0, 0.0)], u),
                down: false,
            };
        }
        break;
    }
    Sole { ball: vec2(here[0], here[1]), yaw: here[2], heel: 0.0, lift: 0.0, down: true }
}

// ------------------------------------------------------------------------------------------------ from pose to rig

/// Yaw, lean forward, tilt right.
fn turned(v: Vec3) -> Quat {
    ry(v.x) * rz(-v.z) * rx(-v.y)
}

struct Frames {
    rig: Rig,
    /// Shoulders and chest axes the free arms hang from.
    shoulder: [Vec3; 2],
    late: Quat,
}

/// Hips, chest and head of a pose; the hips no higher than the legs reach.
fn torso(pose: &Pose, breath: f32, ankles: &[Vec3; 2]) -> Rig {
    let mut rig = Rig { hp: bp(J::Hips) + vec3(0.0, -0.008, -0.012) + pose.hips, ..Rig::default() };
    let chest = pose.chest - vec3(0.0, 0.012 * breath * pose.breath, 0.0);
    let head = ry(pose.head.x) * rz(-pose.head.z) * rx(pose.head.y - 0.008 * breath * pose.breath);
    rig.set_torso(turned(pose.hip), turned(chest), head);
    let b = binds();
    for (side, ankle) in ankles.iter().enumerate() {
        let hip = rig.hq * (bp([J::ThighL, J::ThighR][side]) - bp(J::Hips));
        let flat = vec2(rig.hp.x + hip.x - ankle.x, rig.hp.z + hip.z - ankle.z).length();
        let reach = b.leg[side].reach() * LEG_USED;
        let top = ankle.y + (reach * reach - flat * flat).max(0.04).sqrt() - hip.y;
        // rounded, so that the hips do not run into a ceiling
        let over = rig.hp.y - top;
        rig.hp.y -= (over + (over * over + 0.0001).sqrt()) * 0.5;
    }
    rig
}

/// One key as twelve numbers relative to the shoulder: direction, length, rotation, elbow, curl.
fn numbers(side: usize, arm: Arm, f: &Frames, near: Quat) -> [f32; 12] {
    let hand = match arm {
        Arm::Hang { swing, out, bend, across, curl } => arm_fk(side, f.shoulder[side], f.late, swing, out, bend, across, curl),
        Arm::At { on, p, fingers, palm, elbow, curl } => {
            let to = f.rig.torso();
            let (o, q) = match on {
                On::Shoulder => (f.shoulder[side], f.late),
                On::Chest => (to.chest, f.rig.cq),
                On::Hips => (f.rig.hp, f.rig.hq),
                On::Head => {
                    let neck = to.chest + f.rig.cq * (bp(J::Neck) - bp(J::Chest));
                    (neck + f.rig.nq * (bp(J::Head) - bp(J::Neck)), f.rig.hdq)
                }
                On::Floor => (Vec3::ZERO, Quat::IDENTITY),
            };
            HandT { p: o + q * p, q: q * hand_rot(side, fingers, palm), pole: q * elbow, curl }
        }
    };
    let arm = hand.p - f.shoulder[side];
    let len = arm.length().max(1e-3);
    let d = arm / len;
    let q = if hand.q.dot(near) < 0.0 { -hand.q } else { hand.q };
    let pole = hand.pole.normalize_or(Vec3::Z);
    [d.x, d.y, d.z, len, q.x, q.y, q.z, q.w, pole.x, pole.y, pole.z, hand.curl]
}

/// The hand now: it swings about its shoulder from key to key, so between two raised places it passes through the air and not through him.
fn hand(side: usize, k: Clock, hand: &Hand, f: &Frames) -> HandT {
    let k = k.late(hand.late);
    let (near, count) = k.near(hand.keys);
    let mut num = [(0.0f32, [0.0f32; 12]); 4];
    let mut last = Quat::IDENTITY;
    for (n, (t, arm)) in near[..count.max(1)].iter().enumerate() {
        let x = numbers(side, *arm, f, if n == 0 { Quat::IDENTITY } else { last });
        last = Quat::from_xyzw(x[4], x[5], x[6], x[7]);
        num[n] = (*t, x);
    }
    let x = curve_n(&num[..count.max(1)], k.t);
    let d = vec3(x[0], x[1], x[2]).normalize_or(Vec3::NEG_Y);
    let q = Quat::from_xyzw(x[4], x[5], x[6], x[7]).normalize();
    let b = binds();
    let (along, palm) = (b.h0[side], b.p0[side]);
    let twist = Quat::from_axis_angle(along.cross(palm).normalize(), hand.twist.x)
        * Quat::from_axis_angle(palm, hand.twist.y)
        * Quat::from_axis_angle(along, hand.twist.z);
    HandT {
        p: f.shoulder[side] + d * x[3] + f.late * hand.nudge,
        q: (q * twist).normalize(),
        pole: vec3(x[8], x[9], x[10]).normalize_or(Vec3::Z),
        curl: hand.curl.unwrap_or(x[11]).clamp(0.0, 1.0),
    }
}

/// The ankle no further from the hip than a leg is long. It gives way before that, so that a knee never snaps straight.
pub(super) fn within(hip: Vec3, ankle: Vec3, reach: f32) -> Vec3 {
    const SOFT: f32 = 0.025;
    let way = ankle - hip;
    let len = way.length();
    let over = len - (reach - 0.001 - SOFT);
    if over <= 0.0 {
        return ankle;
    }
    hip + way * ((reach - 0.001 - SOFT * (-over / SOFT).exp()) / len)
}

/// A foot as it stands in the world while the clip runs.
#[derive(Clone, Copy, Debug, Default)]
struct Planted {
    ball: Vec2,
    yaw: f32,
    down: bool,
    /// While swinging: how far it still is from the written path.
    off: Vec2,
    off_yaw: f32,
    /// A step of its own to where the clip wants it: progress 0..1 and where it began.
    fix: Option<(f32, Vec2, f32)>,
}

/// What an [`Animator`] keeps while somebody performs.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Performer {
    now: Option<(Emote, bool)>,
    t: f32,
    /// The one before: its last moment, and the seconds since.
    pub(super) was: Option<(Emote, bool, f32, f32)>,
    /// Where the mate of a pair stands, in the body's own axes.
    pub(super) mate: Option<Vec3>,
    /// How thick the floor under him is when it is something thin like a disc, metres. None: the ground.
    pub(super) floor: Option<f32>,
    feet: [Planted; 2],
    /// Seconds since the last gesture ended, while the legs still have to be watched, and where the knees pointed.
    left: Option<f32>,
    pole: [Vec3; 2],
    /// How the feet were turned, in the axes of the body.
    sole: [Quat; 2],
    /// Where the ankles were wanted one frame ago, and what is left of a leap between two frames.
    ankle: [Vec3; 2],
    gap: [Vec3; 2],
}

/// How the body moves over the ground: velocity (x, z) in his own axes, how far he turned this frame, seconds.
#[derive(Clone, Copy, Debug)]
pub(super) struct Travel {
    pub v: Vec2,
    pub dyaw: f32,
    pub dt: f32,
    /// Nobody sees him closely.
    pub far: bool,
}

impl Performer {
    /// What is performed now: which gesture, which half, its second.
    pub fn now(&self) -> Option<(Emote, bool, f32)> {
        self.now.map(|(emote, second)| (emote, second, self.t))
    }

    pub fn on(&self) -> bool {
        self.now.is_some()
    }

    /// Tells what is performed now. True if that changed and the body has to flow into something else.
    pub fn follow(&mut self, pose: Option<EmotePose>, gait: &Gait, dt: f32) -> bool {
        match (&mut self.was, self.now, pose) {
            (was, Some((emote, second)), None) => *was = Some((emote, second, self.t, 0.0)),
            (Some(was), None, None) => was.3 += dt,
            _ => {}
        }
        let next = pose.map(|p| (p.emote, p.second));
        let again = pose.is_some_and(|p| p.t + 0.05 < self.t);
        self.t = pose.map_or(0.0, |p| if p.t.is_finite() { p.t } else { 0.0 });
        if next == self.now && !again {
            return false;
        }
        if self.now.is_none() {
            self.feet = [L, R].map(|side| {
                let foot = &gait.feet[side];
                Planted { ball: foot.ball, yaw: foot.yaw, down: true, ..Planted::default() }
            });
        }
        self.left = if next.is_none() { Some(0.0) } else { None };
        self.now = next;
        true
    }

    /// For a moment after a gesture the trunk still flows out of it. The legs do not flow: they go from the hips as drawn to
    /// the feet as they stand. Only the knees turn gently to where they belong.
    pub fn legs(&mut self, rig: &Rig, speed: f32, dt: f32) -> Option<[FootT; 2]> {
        let since = self.left? + dt;
        self.left = (since < LEGS_SECONDS).then_some(since);
        let turn = 1.0 - (-10.0 * dt).exp();
        Some([L, R].map(|side| {
            let foot = rig.foot[side];
            self.pole[side] = self.pole[side].lerp(foot.pole, turn).normalize_or(foot.pole);
            // a foot that is put down in haste still comes down like a foot, turning about its ball
            let ankle = vec3(0.0, ANKLE_UP, ANKLE_BACK);
            let away = 2.0 * self.sole[side].dot(foot.q).abs().min(1.0).acos();
            let q = nlerp(self.sole[side], foot.q, (FOOT_TURNS * dt / away.max(1e-4)).min(1.0));
            self.sole[side] = q;
            // somebody who stops may change his mind about a foot in the air: the leap becomes a quick way
            let leap = self.ankle[side] - foot.p;
            self.ankle[side] = foot.p;
            // a foot in a quick step is no leap: it may go a good deal faster than the body
            let usual = (LEAP + LEAP_PACE * speed) * dt;
            let leaps = smoothstep(usual, usual * 1.5, leap.length());
            self.gap[side] = self.gap[side] * (-LEAP_GOES * dt).exp() + leap * leaps;
            FootT { p: foot.p + self.gap[side] + q * ankle - foot.q * ankle, q, pole: self.pole[side], ..foot }
        }))
    }

    /// The body turned by this much: what is kept in its axes turns the other way.
    pub fn turned(&mut self, dyaw: f32) {
        if self.left.is_some() && dyaw != 0.0 {
            self.sole = self.sole.map(|q| ry(-dyaw) * q);
            self.pole = self.pole.map(|v| ry(-dyaw) * v);
            self.ankle = self.ankle.map(|v| ry(-dyaw) * v);
            self.gap = self.gap.map(|v| ry(-dyaw) * v);
        }
    }

    /// The feet: planted ones stay, others follow the clip.
    fn walk(&mut self, side: usize, want: &Sole, go: Travel) -> (Sole, bool) {
        let other = &self.feet[1 - side];
        let steady = other.down && other.fix.is_none();
        let f = &mut self.feet[side];
        let mut shown = *want;
        let mut landed = false;
        f.ball = rot2(f.ball, -go.dyaw);
        f.yaw -= go.dyaw;
        if f.down {
            f.ball -= go.v * go.dt;
        }
        if !want.down {
            if f.down {
                (f.off, f.off_yaw) = (f.ball - want.ball, wrap_angle(f.yaw - want.yaw));
                f.fix = None;
            }
            let fade = (-12.0 * go.dt).exp();
            (f.off, f.off_yaw) = (f.off * fade, f.off_yaw * fade);
            (f.ball, f.yaw, f.down) = (want.ball + f.off, want.yaw + f.off_yaw, false);
        } else {
            landed = !f.down;
            f.down = true;
            let away = f.ball.distance(want.ball) + 0.12 * wrap_angle(f.yaw - want.yaw).abs();
            if f.fix.is_none() && away > FOOT_OFF && steady && want.heel.abs() < 0.2 {
                f.fix = Some((0.0, f.ball, f.yaw));
            }
            if let Some((s, from, yaw)) = f.fix {
                let s = (s + go.dt / FIX_SECONDS).min(1.0);
                let from = rot2(from, -go.dyaw) - go.v * go.dt;
                f.ball = from.lerp(want.ball, ease(s));
                f.yaw = yaw - go.dyaw + wrap_angle(want.yaw - yaw + go.dyaw) * ease(s);
                shown.lift += 0.045 * (s * PI).sin() * saturate(from.distance(want.ball) * 8.0 + 0.3);
                shown.heel += 0.30 * (s * PI).sin();
                f.fix = (s < 1.0).then_some((s, from, yaw - go.dyaw));
                landed = s >= 1.0;
            }
        }
        (shown.ball, shown.yaw) = (f.ball, f.yaw);
        shown.down = f.down && f.fix.is_none();
        (shown, landed)
    }

    /// The body of this frame. `time` is the clock everybody breathes by.
    pub fn pose(&mut self, gait: &mut Gait, go: Travel, time: f32, ground: Option<&dyn Fn(f32, f32) -> f32>) -> Rig {
        let Some((emote, second)) = self.now else { return Rig::default() };
        let (def, play) = (emote.def(), clip(emote, second));
        let k = Clock::new(def, self.t);
        let pose = play(k);
        for side in [L, R] {
            let (sole, landed) = self.walk(side, &pose.feet[side], go);
            gait.place(side, sole.ball, sole.yaw, sole.lift, sole.heel, sole.down, landed);
        }
        gait.ground(ground, go.dt);
        let feet = [L, R].map(|side| gait.foot(side, 0.0));
        let breath = (time * TAU * 0.26).sin();
        let ankles = feet.map(|f| f.p);
        let rig = torso(&pose, breath, &ankles);
        // the arms come a little behind the chest; far away nobody sees it, and it costs the whole pose once more
        let late = turned(if go.far { pose.chest } else { play(k.late(ARMS_LATE)).chest });
        let mut f = Frames { rig, shoulder: rig.torso().sh, late };
        let hands = [L, R].map(|side| hand(side, k, &pose.hands[side], &f));
        f.rig.hand = hands;
        f.rig.foot = feet;
        for side in [L, R] {
            f.rig.shrug[side] = pose.shrug[side] + vec2(0.018 * breath * pose.breath, 0.0);
            f.rig.digits[side] = vec2(closed_thumb(hands[side].curl, pose.hands[side].thumb), pose.hands[side].point);
        }
        // knees look where the feet look
        for side in [L, R] {
            let yaw = lerp(pose.hip.x, gait.feet[side].yaw, 0.65) - sgn(side) * 0.06;
            f.rig.foot[side].pole = ry(yaw) * Vec3::NEG_Z;
            (self.pole[side], self.sole[side]) = (f.rig.foot[side].pole, f.rig.foot[side].q);
            (self.ankle[side], self.gap[side]) = (f.rig.foot[side].p, Vec3::ZERO);
        }
        f.rig
    }
}
