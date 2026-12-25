//! Knocked down, crawling, being helped up, and kneeling to help (`DownPose`, teams only).
//!
//! `BODY` leads from the ground to the crouch, by way of one knee; `FALL` goes down without a stop. On the ground the
//! weight is on the hands. A hand stays where it was put in the world until it takes its next step, whatever the body
//! does meanwhile. The leg on the side of the reaching arm draws up, stays there and pushes; the other one trails. All of it lies on the plane of the ground under him and keeps inside the shapes
//! `pal_sim` hits (`lying_shapes`). The two who get up together find each other through `grips`: both work out the same
//! places on the arm of the one who is down.
use super::anim_math::*;
use pal_core::{math::*, *};
use std::f32::consts::{PI, TAU};

/// From this share of the help on, the two rise; `pal_sim` blends the hit shapes over the same span.
pub const RISE_AT: f32 = 0.75;
/// Seconds from the crouch to the ground when he is knocked down, or when the helper lets go.
const FALL_TIME: f32 = 0.55;
/// Where a resting hand lies: to the side and ahead (m).
const HOME: Vec2 = Vec2::new(0.25, 0.41);
/// Height of the wrist over the ground with the palm flat (m).
const PALM: f32 = 0.055;
/// A hand takes its next step when it is this far from its place: at rest, crawling (m).
const STRAY: [f32; 2] = [0.07, 0.21];
/// Seconds of one step of a hand, and how high it is lifted (m).
const STEP: (f32, f32) = (0.25, 0.075);
/// How far a foot is drawn up for the push (m).
const DRAW: f32 = 0.105;
/// Seconds the step reaches ahead of the resting place, at the speed he has.
const LEAD: f32 = 0.19;
/// How far a wrist may be from its shoulder (m).
const ARM: f32 = 0.51;
/// When the one on the ground turns, the hands change places on his arm no faster than this (m/s).
const REGRIP: f32 = 2.2;
/// While both rise they move apart until their places would be this far from each other (m), each at least, and at most,
/// so much. His own cylinder reaches 0.38 m: a wall behind him stays clear.
const ROOM: f32 = 0.92;
const BACK: (f32, f32) = (0.08, 0.18);
/// The chest of the one who is down, ahead of his place (m).
const CHEST: f32 = 0.25;

/// Hips ahead and high (m); forward lean of hips, chest and head (rad, 1.57 = lying on his front); right foot ahead,
/// high, tipped over; left foot ahead, high, tipped over.
type Row = [f32; 11];

/// The way up, from lying to the crouch.
const BODY: [(f32, Row); 5] = [
    (0.00, [-0.14, 0.165, 1.55, 0.98, 0.80, -1.07, 0.075, 2.75, -1.067, 0.075, 2.75]),
    (0.30, [-0.27, 0.400, 1.25, 1.02, 0.60, -0.76, 0.13, 1.60, -0.52, 0.16, 1.20]),
    (0.60, [-0.16, 0.500, 0.75, 0.66, 0.35, -0.50, 0.13, 1.05, 0.12, 0.09, 0.00]),
    (0.82, [-0.08, 0.580, 0.55, 0.55, 0.25, -0.34, 0.13, 0.75, 0.13, 0.09, 0.00]),
    (1.00, [-0.06, 0.640, 0.45, 0.50, 0.20, -0.22, 0.11, 0.25, 0.13, 0.09, 0.00]),
];
/// The fall, over its share of the time: the hips give way at once, head and chest tip ahead, the feet stay behind.
const FALL: [(f32, Row); 5] = [
    (0.00, [-0.06, 0.640, 0.45, 0.50, 0.20, -0.22, 0.11, 0.25, 0.13, 0.09, 0.00]),
    (0.20, [0.00, 0.520, 0.90, 1.00, 0.95, -0.30, 0.12, 0.70, -0.02, 0.10, 0.35]),
    (0.45, [-0.02, 0.360, 1.20, 1.15, 1.00, -0.55, 0.12, 1.60, -0.34, 0.12, 1.30]),
    (0.70, [-0.08, 0.250, 1.45, 1.15, 0.80, -0.84, 0.09, 2.40, -0.74, 0.10, 2.20]),
    (1.00, [-0.14, 0.165, 1.55, 0.98, 0.80, -1.07, 0.075, 2.75, -1.067, 0.075, 2.75]),
];
/// The one who helps: on his right knee (0), then the crouch as well (1).
const HELPER: [(f32, Row); 3] = [
    (0.00, [-0.06, 0.470, 0.72, 0.92, 0.85, -0.50, 0.13, 1.05, 0.20, 0.09, 0.00]),
    (0.50, [-0.09, 0.540, 0.62, 0.74, 0.55, -0.42, 0.13, 0.90, 0.19, 0.09, 0.00]),
    (1.00, [-0.08, 0.660, 0.36, 0.38, 0.25, -0.24, 0.11, 0.25, 0.15, 0.09, 0.00]),
];

/// `x` to the right, `up`, `ahead`: metres in his own frame.
fn at(x: f32, up: f32, ahead: f32) -> Vec3 {
    vec3(x, up, -ahead)
}

/// The yaw that looks along `d`.
fn facing(d: Vec3) -> f32 {
    if d.x * d.x + d.z * d.z < 1e-6 { 0.0 } else { (-d.x).atan2(-d.z) }
}

/// One hand on the ground.
#[derive(Clone, Copy, Debug, Default)]
struct Palm {
    /// where it lies, model space (x, z); while it steps, where it came from
    p: Vec2,
    /// 0..1 through its step; 1 = it lies still
    step: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Down {
    /// 0 lying .. 1 crouching
    up: f32,
    /// on his way down: his own path, and the gun is still in his right hand
    falls: bool,
    palms: [Palm; 2],
    /// how far each foot is drawn up (m)
    draw: [f32; 2],
    /// how much he is being helped, 0..1: he looks at the other and takes hold of him
    met: f32,
    /// the same for each of his hands: only the one on the helper's side takes hold
    hold: [f32; 2],
    /// the helper's hands as last drawn, from his shoulders
    grip: Option<[HandT; 2]>,
    /// ground under him: slope along x, height at his place, slope along z
    plane: Vec3,
    /// the other one: place and yaw in this figure's frame
    mate: Option<(Vec3, f32)>,
}

/// Hips, torso, head and feet from one row, on flat ground.
fn body(c: &Row) -> Rig {
    let mut rig = Rig { hp: at(0.0, c[1], c[0]), ..Rig::default() };
    rig.set_torso(rx(-c[2]), rx(-c[3]), rx(-c[4]));
    for (s, n) in [(R, 5), (L, 8)] {
        let k = sgn(s);
        let flat = saturate(c[n + 2] / 2.75);
        rig.foot[s] = FootT {
            p: at(k * lerp(0.13, 0.125, flat), c[n + 1], c[n]),
            // lying, one foot has fallen outwards
            q: ry(-k * lerp(0.14, if s == R { 0.45 } else { 0.05 }, flat)) * rx(-c[n + 2]),
            pole: vec3(k * lerp(0.15, 0.7, flat), lerp(0.1, -0.3, flat), -1.0 + flat),
            toe: 0.0,
        };
    }
    rig
}

/// The way each of the two makes room for the other, who is at `mate` in his frame.
fn room(mate: Vec3, up: f32) -> Vec3 {
    let way = vec3(mate.x, 0.0, mate.z);
    -way.normalize_or_zero() * ((ROOM - way.length()) * 0.5).clamp(BACK.0, BACK.1) * ease(up)
}

/// Where the helper, at `mate`, takes hold of the one who is down when that one is `up` the way: under the arm and at the
/// elbow, on his side. In the frame of the one who is down, flat ground.
fn grips(up: f32, mate: Vec3) -> [Vec3; 2] {
    let side = if mate.x < 0.0 { -1.0 } else { 1.0 };
    let rig = body(&curve_n(&BODY, up));
    let shoulder = rig.torso().sh[if side < 0.0 { L } else { R }] + room(mate, up);
    let under = shoulder + rig.cq * vec3(side * 0.04, -0.10, 0.0);
    let elbow = shoulder + vec3(side * 0.17, lerp(-0.07, -0.15, up), -0.05);
    [under, elbow]
}

impl Down {
    /// Begins: from the crouch, or already in place if nobody saw how it came about.
    pub fn enter(&mut self, pose: DownPose, seen: bool) {
        let up = if seen { 1.0 } else { Self::goal(pose) };
        *self = Down { up, falls: seen && matches!(pose, DownPose::Lying | DownPose::Crawling), mate: self.mate, ..Default::default() };
        for s in [L, R] {
            self.palms[s] = Palm { p: Self::ahead(s, Vec2::ZERO), step: 1.0 };
        }
    }

    pub fn set_mate(&mut self, mate: Option<(Vec3, f32)>) {
        self.mate = mate.filter(|m| m.0.is_finite() && m.1.is_finite() && m.0.length_squared() < 9.0);
    }

    /// How far up the pose wants him.
    fn goal(pose: DownPose) -> f32 {
        match pose {
            DownPose::Lying | DownPose::Crawling => 0.0,
            DownPose::Revived { t } | DownPose::Reviving { t } if t.is_finite() => saturate((t - RISE_AT) / (1.0 - RISE_AT)),
            _ => 0.0,
        }
    }

    /// `v` his speed over the ground (x right, y back) and `dyaw` his turn since the last frame.
    #[allow(clippy::too_many_arguments)]
    pub fn pose(&mut self, rig: &mut Rig, pose: DownPose, v: Vec2, dyaw: f32, time: f32, dt: f32, fresh: bool, ground: &dyn Fn(f32, f32) -> f32) {
        self.feel(ground, if fresh { 1.0 } else { 1.0 - (-12.0 * dt).exp() });
        self.falls &= self.up > 0.0 && matches!(pose, DownPose::Lying | DownPose::Crawling);
        self.up += (Self::goal(pose) - self.up).clamp(-dt / FALL_TIME, dt / FALL_TIME);
        let lean = match pose {
            DownPose::Reviving { .. } => {
                self.help(rig, if let DownPose::Reviving { t } = pose { t } else { 0.0 }, time, dt);
                0.0
            }
            _ => {
                self.lie(rig, matches!(pose, DownPose::Revived { .. }), v, dyaw, time, dt);
                1.0 - ease(self.up)
            }
        };
        self.settle(rig, lean, ground);
    }

    /// The plane of the ground from five points around him; `k` = how much of the change is taken over.
    fn feel(&mut self, ground: &dyn Fn(f32, f32) -> f32, k: f32) {
        let g = |x: f32, z: f32| {
            let y = ground(x, z);
            if y.is_finite() { y.clamp(-0.9, 0.9) } else { 0.0 }
        };
        let (dx, dz) = ((g(0.3, 0.0) - g(-0.3, 0.0)) / 0.6, (g(0.0, 0.7) - g(0.0, -0.7)) / 1.4);
        self.plane = self.plane.lerp(vec3(dx.clamp(-1.0, 1.0), g(0.0, 0.0), dz.clamp(-1.0, 1.0)), k);
    }

    #[allow(clippy::too_many_arguments)]
    fn lie(&mut self, rig: &mut Rig, helped: bool, v: Vec2, dyaw: f32, time: f32, dt: f32) {
        let low = 1.0 - smoothstep(0.0, 0.30, self.up);
        self.met = damp(self.met, helped as u8 as f32, 5.0, dt);
        let near = self.mate.map(|m| if m.0.x < 0.0 { L } else { R });
        for s in [L, R] {
            self.hold[s] = damp(self.hold[s], if near == Some(s) { self.met } else { 0.0 }, 9.0, dt);
        }
        self.crawl(v, dyaw, dt);
        *rig = body(&if self.falls { curve_n(&FALL, 1.0 - self.up) } else { curve_n(&BODY, self.up) });

        // --- the pull goes through the back: the shoulder of the hand that is ahead goes with it, the hips against it
        let shown = [self.palm(L, v), self.palm(R, v)];
        let left = ((shown[R].z - shown[L].z) / 0.45).clamp(-1.0, 1.0) * low;
        let breath = (time * TAU * 0.42).sin();
        let tired = (time * 0.9).sin() * 0.6 + (time * 2.3 + 1.0).sin() * 0.4;
        let going = saturate(v.length() / 0.5);
        rig.hp += vec3(0.012 * left, 0.006 * breath * low, 0.0);
        // the shoulder sinks over the hand that carries him, the hips roll the other way
        let hips = ry(0.08 * left) * rig.hq * ry(0.10 * left);
        let chest = ry(-0.16 * left) * rx(0.022 * breath * low) * rig.cq * ry(-0.26 * left);
        // at rest he lets the head hang; crawling, and when somebody is there, he looks up
        let lift = lerp(-0.10 + 0.07 * tired, 0.12, going.max(0.7 * self.met)) * low;
        let side = self.mate.map_or(0.0, |m| facing(m.0).clamp(-0.5, 0.5)) * self.met * (1.0 - self.up);
        rig.set_torso(hips, chest, ry(side - 0.05 * left) * rx(lift) * rig.hdq);

        // --- the legs push by turns; the knee goes out along the ground, the hips roll with it
        for s in [L, R] {
            let (k, foot) = (sgn(s), &mut rig.foot[s]);
            let up = saturate(self.draw[s] / DRAW) * low;
            foot.p += vec3(0.010 * left - 0.085 * k * up, 0.020 * up, -self.draw[s] * low);
            // the knee a little off the ground and close to the hips: it stays within 10 cm of the shape that is hit
            foot.pole.y += 0.40 * up;
            // on the toes, turned out
            foot.q = ry(-k * 0.35 * up) * foot.q * rx(0.45 * up);
            rig.hq = rz(k * 0.08 * up) * rig.hq;
        }
        if let Some((mate, _)) = self.mate {
            let room = room(mate, self.up) * self.met;
            rig.hp += room;
            for foot in &mut rig.foot {
                foot.p += room;
            }
        }
        self.arms(rig, shown, low);
    }

    /// Both hands: on the ground, on the way up free of it, and the one on the helper's side at his sleeve.
    fn arms(&self, rig: &mut Rig, shown: [Vec3; 2], low: f32) {
        // falling, the left hand catches him; the right one keeps the gun until it is needed as well
        let down = 1.0 - self.up;
        let lift = if self.falls { [1.0 - smoothstep(0.12, 0.38, down), 1.0 - smoothstep(0.50, 0.78, down)] } else { [smoothstep(0.32, 0.62, self.up); 2] };
        let to = rig.torso();
        for s in [L, R] {
            let k = sgn(s);
            let palm = HandT { p: shown[s], q: hand_rot(s, vec3(-k * 0.22, -0.05, -1.0), -Vec3::Y), pole: vec3(k * 0.95, 0.25, 0.45), curl: 0.06 };
            // off the ground: on its way to the thigh
            let free = HandT {
                p: at(k * 0.24, lerp(0.50, 0.62, self.up), lerp(0.30, 0.24, self.up)),
                q: hand_rot(s, vec3(0.0, -0.9, -0.5), vec3(-k, -0.3, 0.2)),
                pole: vec3(k * 0.5, -0.2, 1.0),
                curl: 0.35,
            };
            let gun = HandT { p: rig.hp + at(0.24, 0.10, 0.24), q: hand_rot(R, vec3(-0.13, -0.17, -0.97), vec3(-1.0, 0.0, 0.1)), pole: vec3(0.45, -0.55, 0.7), curl: 0.8 };
            let mut hand = palm.mix(if self.falls && s == R { &gun } else { &free }, lift[s]);
            if let (Some((place, _)), true) = (self.mate, self.hold[s] > 0.002) {
                let sleeve = place + Vec3::Y * lerp(0.62, 0.85, self.up) - to.sh[s];
                let reach = sleeve.clamp_length_max(0.40);
                let hold = HandT { p: to.sh[s] + reach, q: hand_rot(s, reach, vec3(0.0, -1.0, 0.1)), pole: vec3(k * 0.4, -1.0, 0.4), curl: 0.8 };
                hand = hand.mix(&hold, ease(self.hold[s]));
            }
            rig.hand[s] = hand;
            rig.shrug[s] = vec2(0.22 * low, 0.0);
        }
    }

    /// The gun is in his right hand, not on his back.
    pub fn armed(&self) -> bool {
        self.falls && self.up > 0.45
    }

    /// Moves the hands on: they stay in the world, one steps at a time.
    fn crawl(&mut self, v: Vec2, dyaw: f32, dt: f32) {
        for s in [L, R] {
            let palm = &mut self.palms[s];
            palm.p = rot2(palm.p, -dyaw) - v * dt;
            if palm.step < 1.0 {
                palm.step = (palm.step + dt / STEP.0).min(1.0);
                if palm.step >= 1.0 {
                    palm.p = Self::ahead(s, v);
                }
            }
        }
        // a foot comes along with the hand of its side; then it stays where it is and he pushes himself past it
        let going = saturate(-v.y / 0.6);
        for s in [L, R] {
            let palm = self.palms[s];
            let goal = if palm.step < 1.0 { DRAW * ease(palm.step) } else { DRAW - (palm.p.y - Self::ahead(s, v).y).max(0.0) };
            self.draw[s] = damp(self.draw[s], goal.max(0.0) * going, 38.0, dt);
        }
        if self.palms.iter().any(|p| p.step < 1.0) {
            return;
        }
        // a hand that is still ahead of its place has time
        let off = [L, R].map(|s| {
            let d = self.palms[s].p - Self::ahead(s, Vec2::ZERO);
            d.length() - if d.dot(v) > 0.0 { 0.10 } else { 0.0 }
        });
        let s = if off[L] > off[R] { L } else { R };
        if off[s] > lerp(STRAY[0], STRAY[1], saturate(v.length() / 0.5)) {
            self.palms[s].step = 0.0;
        }
    }

    /// Where the next step of a hand ends at the speed `v`; its resting place for zero.
    fn ahead(s: usize, v: Vec2) -> Vec2 {
        vec2(sgn(s) * HOME.x, -HOME.y) + (v * LEAD).clamp_length_max(0.23)
    }

    /// The hand as it is drawn, height over flat ground.
    fn palm(&self, s: usize, v: Vec2) -> Vec3 {
        let palm = self.palms[s];
        if palm.step >= 1.0 {
            return vec3(palm.p.x, PALM, palm.p.y);
        }
        let p = palm.p.lerp(Self::ahead(s, v), ease(palm.step));
        vec3(p.x, PALM + STEP.1 * (palm.step * PI).sin(), p.y)
    }

    /// On one knee beside the other, both hands at his arm; later both rise. He faces the other wherever he looks himself.
    fn help(&mut self, rig: &mut Rig, t: f32, time: f32, dt: f32) {
        *rig = body(&curve_n(&HELPER, self.up));
        let breath = (time * TAU * 0.3).sin() * 0.010;
        // about every second he pulls, with a nod; at the end both hands let go
        let pull = (time * TAU * 0.95 + (time * 0.7).sin() * 0.6).sin().max(0.0).powi(3) * (1.0 - self.up);
        let gone = if t.is_finite() { smoothstep(0.92, 0.985, t) } else { 0.0 };
        let (place, yaw) = self.mate.unwrap_or((at(-CHEST, 0.0, 0.75), -PI * 0.5));
        let chest = place + ry(yaw) * at(0.0, 0.0, CHEST);
        let turn = facing(chest);
        // from here on in the frame that looks at the other's chest
        let (place, yaw) = (ry(-turn) * place, yaw - turn);
        // standing up he gives the other room
        let back = room(place, self.up);
        rig.hp += back;
        for foot in &mut rig.foot {
            foot.p += back;
        }
        let hold = grips(self.up, ry(-yaw) * -place).map(|p| place + ry(yaw) * p);
        rig.set_torso(rig.hq, rx(breath + 0.07 * pull) * rig.cq, rx(-0.10 * pull) * rig.hdq);
        // an arm that is too short: he leans over to him
        let to = rig.torso();
        let short = [L, R].map(|s| hold.map(|p| p.distance(to.sh[s])).into_iter().fold(f32::MAX, f32::min) - 0.07 - ARM).into_iter().fold(0.0, f32::max);
        rig.hp += vec3(0.0, -0.5, -1.0) * short.min(0.17) * (1.0 - ease(self.up));
        let to = rig.torso();
        // arms never cross: the grip further right belongs to the right hand
        let under = if hold[0].x > hold[1].x { R } else { L };
        let was = self.grip;
        let mut now = [L, R].map(|s| rig.hand[s]);
        for s in [L, R] {
            let k = sgn(s);
            let (p, other) = if s == under { (hold[0], hold[1]) } else { (hold[1], hold[0]) };
            // out of reach: he takes the arm closer to the other hand
            let far = p.distance(to.sh[s]) - ARM - 0.07;
            let p = p.lerp(other, 0.6 * saturate(far / 0.12));
            let way = p - to.sh[s];
            let dir = way.normalize_or(-Vec3::Z);
            let grip = HandT {
                p: to.sh[s] + dir * (way.length() - 0.07 - 0.03 * pull).clamp(0.20, ARM),
                q: hand_rot(s, dir, if s == under { vec3(-k * 0.2, 1.0, 0.0) } else { vec3(-k, -0.2, 0.0) }),
                pole: vec3(k * 0.6, -0.8, 0.4),
                curl: 0.55,
            };
            let free = HandT { p: rig.hp + at(k * 0.26, 0.06, 0.20), q: hand_rot(s, vec3(0.0, -0.9, -0.5), vec3(-k, -0.3, 0.2)), pole: vec3(k * 0.5, -0.2, 1.0), curl: 0.35 };
            let mut hand = grip.mix(&free, gone);
            hand.p -= to.sh[s];
            // he turned under these hands, or they changed places: they go there, they do not jump
            if let Some(was) = was.map(|w| w[s]) {
                let way = hand.p - was.p;
                let most = REGRIP * dt;
                if way.length() > most {
                    let part = most / way.length();
                    hand = was.mix(&hand, part.max(0.06));
                }
            }
            now[s] = hand;
            hand.p += to.sh[s];
            rig.hand[s] = hand;
        }
        self.grip = Some(now);
        turned(rig, ry(turn));
    }

    /// From flat ground to the ground under him: lying (`lean` 1) along the slope, on his feet (0) upright.
    fn settle(&self, rig: &mut Rig, lean: f32, ground: &dyn Fn(f32, f32) -> f32) {
        let Vec3 { x: dx, y: h, z: dz } = self.plane;
        let tip = nlerp(Quat::IDENTITY, Quat::from_rotation_arc(Vec3::Y, vec3(-dx, 1.0, -dz).normalize()), lean);
        // hands and feet that touch the ground touch the real one, the rest keeps to the plane
        let lift = |p: Vec3| {
            let q = tip * p;
            let y = ground(q.x, q.z);
            let plane = h + dx * q.x + dz * q.z;
            let real = if y.is_finite() { y.clamp(plane - 0.25, plane + 0.25) } else { plane };
            let near = 1.0 - smoothstep(0.18, 0.45, p.y);
            let bare = h + (tip * vec3(p.x, 0.0, p.z)).y;
            q + Vec3::Y * (h + (real - bare) * near)
        };
        turned(rig, tip);
        rig.hp.y += h;
        let back = tip.conjugate();
        for s in [L, R] {
            rig.hand[s].p = lift(back * rig.hand[s].p);
            rig.foot[s].p = lift(back * rig.foot[s].p);
        }
    }
}

/// The whole figure turned about his place.
fn turned(rig: &mut Rig, q: Quat) {
    rig.hp = q * rig.hp;
    rig.set_torso(q * rig.hq, q * rig.cq, q * rig.hdq);
    for s in [L, R] {
        let (hand, foot) = (&mut rig.hand[s], &mut rig.foot[s]);
        (hand.p, hand.q, hand.pole) = (q * hand.p, q * hand.q, q * hand.pole);
        (foot.p, foot.q, foot.pole) = (q * foot.p, q * foot.q, q * foot.pole);
    }
}
