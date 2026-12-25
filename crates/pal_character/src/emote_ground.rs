//! Measuring the ground: strides, staff and level.
use super::*;

/// A walk with one constant speed, as the ground under it moves. Lengths in metres.
#[derive(Clone, Copy)]
pub(super) struct Walk {
    pub speed: f32,
    /// The left heel touches at this moment of the clip, seconds.
    pub begins: f32,
    /// One double stride: from one contact of the left heel to the next.
    pub cycle: f32,
    /// Share of the cycle a foot stands.
    pub duty: f32,
    /// Half the distance between the feet, and how much further ahead of the hips than behind them they work.
    pub width: f32,
    pub ahead: f32,
    pub lift: f32,
    /// Toes up when the heel touches, and heel up when the toes leave (radians).
    pub land: f32,
    pub push: f32,
}

impl Walk {
    /// Where in its cycle this foot is, 0..1; it touches the ground at 0. The right one is half a cycle later.
    pub fn phase(&self, k: Clock, side: usize) -> f32 {
        ((way(k.t) - way(self.begins)) * self.speed / self.cycle + if side == R { 0.5 } else { 0.0 }).rem_euclid(1.0)
    }

    /// The foot now. While it stands it goes back exactly as fast as he goes forward.
    pub fn sole(&self, k: Clock, side: usize) -> Sole {
        let p = self.phase(k, side);
        let (x, yaw) = (sgn(side) * self.width, -sgn(side) * 0.10);
        let stance = self.duty * self.cycle;
        let front = -FOOT_MIDDLE - self.ahead - stance * 0.5;
        if p < self.duty {
            let s = p / self.duty;
            let heel = curve(&[(0.0, -self.land), (0.16, 0.0), (0.58, 0.0), (1.0, self.push)], s);
            return Sole { ball: vec2(x, front + s * stance), yaw, heel, lift: 0.0, down: true };
        }
        let s = (p - self.duty) / (1.0 - self.duty);
        // leaves with the speed of the ground, passes close to the other foot, hangs before it comes down
        let gone = curve(&[(0.0, 0.0), (0.12, -0.03), (0.50, 0.50), (0.82, 1.03), (1.0, 1.0)], s);
        let heel = curve(&[(0.0, self.push), (0.18, self.push * 1.05), (0.55, 0.10), (0.80, -self.land * 1.25), (1.0, -self.land)], s);
        // the very first step leaves the ground from standing
        let lift = self.lift * smoothstep(0.0, 0.40, k.t) * curve(&[(0.0, 0.0), (0.30, 0.80), (0.62, 1.0), (0.82, 0.75), (1.0, 0.0)], s);
        Sole { ball: vec2(x + sgn(side) * 0.02 * (s * PI).sin(), front + stance * (1.0 - gone)), yaw, heel, lift, down: false }
    }
}

/// Seconds of full speed that are behind him after `t` seconds: he starts gently (`EmoteDef::speed_at`).
fn way(t: f32) -> f32 {
    let u = (t / EMOTE_START).clamp(0.0, 1.0);
    if t > EMOTE_START { t - EMOTE_START * 0.5 } else { EMOTE_START * (u * u * u - 0.5 * u * u * u * u) }
}

/// The ball of the foot of somebody at ease lies this far in front of his hips.
const FOOT_MIDDLE: f32 = 0.135;

const PACES: Walk =
    Walk { speed: 1.3, begins: 1.1, cycle: 1.56, duty: 0.60, width: 0.105, ahead: 0.06, lift: 0.12, land: 0.42, push: 0.80 };

// ------------------------------------------------------------------------------------------------ Pace It Out

/// Long measured strides, an open hand that strikes the beat of each, widest on the fourth. The number goes into the
/// palm, a look ahead, on again. Four double strides a round.
pub(super) fn pace_it_out(k: Clock) -> Pose {
    let feet = [PACES.sole(k, L), PACES.sole(k, R)];
    let turn = |k: Clock| (PACES.phase(k, L) * TAU).cos();
    // up over the standing leg, down where both feet are on the ground
    let rise = |k: Clock| -(PACES.phase(k, L) * 2.0 * TAU - 0.9).cos();
    let over = |k: Clock| (PACES.phase(k, L) * TAU - 0.35).sin();
    let count = k.c(&[(1.10, 1.0), (3.55, 1.0), (3.90, 0.0), (5.45, 0.0)]);
    let write = k.c(&[(3.80, 0.0), (4.10, 1.0), (4.85, 1.0), (5.10, 0.0)]);
    let proud = k.c(&[(4.90, 0.0), (5.20, 1.0), (5.50, 1.0), (5.85, 0.0)]);
    // the edge of the hand strikes, never a single finger: that can be read as an insult. For writing the fingers hold a pencil
    let fingers = k.c(&[(0.90, 0.40), (1.10, 0.14), (3.40, 0.14), (3.56, 0.0), (3.76, 0.0), (4.00, 0.62), (5.40, 0.70)]);
    let fourth = k.c(&[(2.95, 0.0), (3.20, 1.0), (3.62, 1.0), (3.90, 0.0)]);
    // drawn back before the heel touches (phase 0 of either foot), struck with it, and it springs back
    let struck = |k: Clock| curve(&[(0.0, -1.0), (0.10, -0.85), (0.38, 0.35), (0.62, 0.75), (0.84, 0.80), (1.0, -1.0)], (PACES.phase(k, L) * 2.0).fract());
    let beat = struck(k) * count * (1.0 + 0.5 * fourth);
    let scribble = vec3((k.t * 21.0).sin() * 0.022, 0.0, (k.t * 13.0).cos() * 0.014) * write;
    let nod = k.c(&[(5.15, 0.0), (5.27, 0.05), (5.42, -0.15), (5.62, 0.0)]);
    let gaze = k.v(&[(1.10, [-0.10, -0.26, 0.05]), (3.50, [-0.12, -0.24, 0.05]), (4.00, [0.12, -0.52, -0.05]), (4.80, [0.12, -0.50, -0.05]), (5.20, [0.0, 0.12, 0.0]), (5.55, [0.0, 0.08, 0.0])]);
    Pose {
        hips: vec3(-0.032 * over(k), -0.062 + 0.026 * rise(k), 0.0),
        hip: vec3(-0.24 * turn(k), 0.03, -0.075 * over(k)),
        chest: vec3(0.13 * turn(k.late(0.05)) + 0.06 * write, 0.035 + 0.05 * write - 0.07 * proud, 0.05 * over(k.late(0.06))),
        head: gaze + vec3(0.0, nod + 0.025 * rise(k.late(0.10)) + 0.045 * struck(k.late(0.05)) * count, 0.02 * over(k)),
        shrug: [Vec2::ZERO, vec2(0.05 * count, 0.05 * count)],
        hands: [
            Hand::new(PACE_LEFT),
            Hand {
                nudge: scribble + vec3(0.0, 0.050 * beat, 0.016 * beat),
                thumb: 0.5 * write,
                twist: vec3(0.30 * beat, 0.0, 0.0),
                curl: Some(fingers),
                ..Hand::new(PACE_RIGHT)
            },
        ],
        feet,
        breath: 0.4,
    }
}

const PACE_LEFT: &[(f32, Arm)] = &[
    // swings against the left leg until it has to be the paper
    (0.00, REST),
    (0.40, hang(0.45, 0.24, 0.40, 0.05, 0.35)),
    (1.10, hang(-0.52, 0.28, 0.25, 0.0, 0.35)),
    (1.70, hang(0.58, 0.27, 0.45, 0.0, 0.35)),
    (2.30, hang(-0.52, 0.28, 0.25, 0.0, 0.35)),
    (2.90, hang(0.58, 0.27, 0.45, 0.0, 0.35)),
    (3.50, hang(-0.40, 0.28, 0.30, 0.0, 0.30)),
    (4.05, at(On::Chest, [-0.060, -0.060, -0.330], [0.55, 0.12, -0.80], [0.05, 0.95, 0.30], [-0.85, -0.50, 0.15], 0.08)),
    (4.90, at(On::Chest, [-0.060, -0.055, -0.335], [0.55, 0.12, -0.80], [0.05, 0.95, 0.30], [-0.85, -0.50, 0.15], 0.08)),
    (5.35, hang(0.35, 0.27, 0.45, 0.0, 0.30)),
];
const PACE_RIGHT: &[(f32, Arm)] = &[
    (0.00, REST),
    (1.10, at(On::Shoulder, [0.130, -0.020, -0.345], [-0.05, 0.98, -0.18], [-0.96, 0.0, -0.28], [0.60, -0.80, 0.10], 0.9)),
    (3.65, at(On::Shoulder, [0.130, 0.010, -0.345], [-0.05, 0.98, -0.18], [-0.96, 0.0, -0.28], [0.60, -0.80, 0.10], 0.1)),
    (4.08, at(On::Chest, [0.075, 0.030, -0.370], [-0.62, -0.45, -0.60], [-0.45, -0.60, 0.55], [0.80, -0.55, 0.10], 0.8)),
    (4.88, at(On::Chest, [0.085, 0.028, -0.375], [-0.62, -0.45, -0.60], [-0.45, -0.60, 0.55], [0.80, -0.55, 0.10], 0.8)),
    (5.28, hang(-0.10, 0.24, 0.45, 0.10, 0.5)),
    (5.52, hang(0.30, 0.26, 0.90, 0.10, 0.8)),
];

// ------------------------------------------------------------------------------------------------ Hold the Staff

/// How far the one with the staff has been waved to his right, metres.
fn staff_at(k: Clock) -> f32 {
    k.c(&[(1.70, 0.0), (2.10, 0.12), (2.52, 0.12), (2.92, 0.25), (3.30, 0.25), (3.62, 0.18), (5.95, 0.18), (6.70, 0.0)])
}

/// Holds an upright pole that is not there, peers round it, shuffles where he is waved, freezes at the stop.
pub(super) fn staff_holds(k: Clock) -> Pose {
    let x = staff_at(k);
    let planted = k.c(&[(0.42, 0.0), (0.62, 0.07), (0.76, -0.045), (1.00, 0.0)]);
    let peer = k.c(&[(0.95, 0.0), (1.35, 1.0), (1.70, 0.9), (2.10, 0.35), (2.60, 0.8), (3.20, 0.7), (3.80, 0.9), (4.02, 0.0), (6.9, 0.0)]);
    // stiff as the pole itself and beside it, so that the face is seen: only the eyes ask
    let stiff = k.c(&[(3.96, 0.0), (4.08, 1.0), (5.62, 1.0), (5.90, 0.0)]);
    let relief = |k: Clock| k.c(&[(5.70, 0.0), (6.00, 1.0), (6.35, 0.7), (6.90, 0.0)]);
    let nod = k.c(&[(5.95, 0.0), (6.08, 0.06), (6.25, -0.18), (6.45, 0.0)]);
    let hop = k.c(&[(1.66, 0.0), (1.76, -1.0), (2.02, 0.2), (2.14, 0.0), (2.48, 0.0), (2.58, -1.0), (2.84, 0.2), (2.96, 0.0), (3.28, 0.0), (3.38, -0.7), (3.60, 0.0)]);
    let moved = |side: usize, x: f32| [FEET[side][0] + sgn(side) * 0.03 + x, FEET[side][1], FEET[side][2]];
    let feet = [
        steps(k, FEET[L], &[step(0.20, 0.44, moved(L, 0.0), 0.04), step(1.90, 2.14, moved(L, 0.12), 0.05), step(2.72, 2.96, moved(L, 0.25), 0.06), step(3.26, 3.48, moved(L, 0.18), 0.04), step(5.95, 6.25, FEET[L], 0.05)]),
        steps(k, FEET[R], &[step(1.68, 1.92, moved(R, 0.12), 0.05), step(2.50, 2.74, moved(R, 0.25), 0.06), step(3.46, 3.66, moved(R, 0.18), 0.04), step(6.28, 6.60, FEET[R], 0.05)]),
    ];
    let hold = k.c(&[(0.30, 0.0), (0.60, 1.0), (6.05, 1.0), (6.50, 0.0)]);
    let carried = vec3(x * hold, planted + 0.012 * hop, 0.0);
    Pose {
        hips: vec3(x + 0.065 * peer + 0.095 * stiff, -0.012 + 0.6 * planted.min(0.0) + 0.030 * hop + 0.012 * stiff - 0.03 * relief(k), 0.02 - 0.02 * stiff),
        hip: vec3(0.0, 0.0, 0.14 * peer),
        chest: vec3(-0.16 * peer, 0.07 * peer - 0.07 * stiff + 0.06 * relief(k), 0.33 * peer + 0.10 * stiff),
        head: vec3(0.06 * stiff, 0.02 - 0.05 * stiff + nod, 0.46 * k.c(&[(1.02, 0.0), (1.42, 1.0), (2.10, 0.4), (2.68, 0.9), (3.20, 0.7), (3.85, 1.0), (4.04, 0.0)]) + 0.10 * relief(k)),
        shrug: [vec2(0.16 * stiff - 0.06 * relief(k), 0.0), vec2(0.18 * stiff - 0.06 * relief(k), 0.0)],
        hands: [
            Hand { nudge: carried, thumb: 0.95 * hold, ..Hand::new(STAFF_LEFT) },
            Hand { nudge: carried, thumb: 0.95 * hold, ..Hand::new(STAFF_RIGHT) },
        ],
        feet,
        breath: 1.0 - 0.9 * stiff,
    }
}

/// Fists round an upright pole 36 cm in front of him, one above the other.
const fn on_staff(side: f32, y: f32) -> Arm {
    at(On::Floor, [side * 0.048, y, -0.285], [side * -0.10, 0.12, -1.0], [-side, 0.0, 0.0], [side * 0.80, -0.65, 0.20], 0.82)
}
const STAFF_LEFT: &[(f32, Arm)] = &[
    (0.05, REST),
    (0.55, on_staff(-1.0, 1.06)),
    (5.95, on_staff(-1.0, 1.06)),
    (6.60, REST),
];
const STAFF_RIGHT: &[(f32, Arm)] = &[
    (0.00, REST),
    (0.46, on_staff(1.0, 1.36)),
    (6.10, on_staff(1.0, 1.36)),
    (6.80, REST),
];

/// Bends to a level that is not there, waves the staff to the left, once more, once more, stop! A last look, and a thumb.
pub(super) fn staff_sights(k: Clock) -> Pose {
    let bend = |k: Clock| k.c(&[(0.10, 0.0), (0.30, -0.08), (0.95, 1.0), (3.52, 0.92), (3.62, 1.0), (3.88, -0.18), (4.35, -0.10), (4.95, 1.05), (5.30, 1.05), (5.62, -0.06), (6.10, 0.0)]);
    let low = bend(k);
    // each wave is asked for by the shoulder, and each is less patient than the one before
    let ask = |k: Clock| k.c(&[(1.25, 0.0), (1.55, 1.0), (1.85, 0.1), (2.10, 0.0), (2.40, 1.3), (2.66, 0.2), (2.86, 1.2), (3.05, 0.4), (3.20, 1.1), (3.50, 0.0)]);
    let halt = |k: Clock| k.c(&[(3.62, 0.0), (3.86, 1.0), (4.35, 1.0), (4.65, 0.0)]);
    let good = |k: Clock| k.c(&[(5.40, 0.0), (5.72, 1.0), (6.25, 1.0), (6.65, 0.0)]);
    let hips = k.v(&[
        (0.00, [0.0, 0.0, 0.0]),
        (0.26, [0.0, -0.035, -0.01]),
        (0.95, [0.025, -0.090, 0.150]),
        (1.55, [-0.015, -0.085, 0.150]),
        (2.10, [0.025, -0.090, 0.150]),
        (2.45, [-0.025, -0.080, 0.150]),
        (3.10, [-0.010, -0.090, 0.150]),
        (3.62, [0.010, -0.120, 0.140]),
        (3.88, [0.0, 0.010, -0.010]),
        (4.35, [0.0, 0.0, 0.0]),
        (4.95, [0.030, -0.100, 0.155]),
        (5.30, [0.030, -0.100, 0.155]),
        (5.70, [-0.045, -0.015, 0.020]),
        (6.30, [-0.045, -0.015, 0.010]),
        (7.00, [0.0, 0.0, 0.0]),
    ]);
    let feet = [
        steps(k, FEET[L], &[step(0.20, 0.68, [-0.185, -0.26, 0.10], 0.045), step(6.35, 6.65, FEET[L], 0.05)]),
        steps(k, FEET[R], &[step(0.66, 1.02, [0.165, -0.02, -0.28], 0.05), step(6.66, 6.92, FEET[R], 0.04)]),
    ];
    let nod = k.c(&[(5.74, 0.0), (5.86, 0.06), (6.02, -0.16), (6.24, 0.0)]);
    Pose {
        hips,
        hip: vec3(0.10 * ask(k), 0.42 * low.max(0.0), 0.8 * hips.x),
        chest: vec3(0.16 * ask(k) - 0.10 * good(k), 0.66 * low - 0.05 * halt(k), -0.06 * ask(k.late(0.04)) - 0.6 * hips.x),
        head: vec3(0.04 * ask(k.late(0.1)), 0.02 - 0.06 * low.max(0.0) + nod + 0.03 * halt(k), 0.10 * bend(k.late(0.12)).max(0.0) + 0.10 * good(k.late(0.08))),
        shrug: [vec2(0.12 * ask(k) + 0.18 * halt(k), 0.0), vec2(0.18 * halt(k) + 0.05 * good(k), 0.08 * good(k))],
        hands: [
            Hand::new(SIGHT_LEFT),
            Hand { thumb: -1.05 * good(k.late(0.02)), ..Hand::new(SIGHT_RIGHT) },
        ],
        feet,
        breath: 1.0,
    }
}

const LEFT_WAITS: Arm = at(On::Shoulder, [-0.10, -0.20, -0.26], [-0.10, 0.50, -0.85], [0.80, -0.30, -0.40], [-0.70, -0.70, 0.30], 0.20);
const LEFT_SWEEPS: Arm = at(On::Shoulder, [-0.52, 0.06, -0.16], [-0.95, 0.20, 0.10], [-0.25, 0.10, -1.0], [-0.20, -0.95, 0.30], 0.06);
const SIGHT_LEFT: &[(f32, Arm)] = &[
    (0.05, REST),
    (0.85, LEFT_WAITS),
    (1.22, LEFT_WAITS),
    (1.58, LEFT_SWEEPS),
    (1.72, LEFT_SWEEPS),
    (2.06, LEFT_WAITS),
    (2.40, LEFT_SWEEPS),
    (2.60, LEFT_WAITS),
    (2.84, LEFT_SWEEPS),
    (3.02, LEFT_WAITS),
    (3.20, LEFT_SWEEPS),
    (3.46, LEFT_WAITS),
    (3.62, LEFT_WAITS),
    (3.88, at(On::Shoulder, [-0.13, 0.10, -0.50], [-0.10, 0.98, -0.05], [0.0, 0.0, -1.0], [-0.70, -0.70, 0.10], 0.0)),
    (4.32, at(On::Shoulder, [-0.13, 0.09, -0.49], [-0.10, 0.98, -0.05], [0.0, 0.0, -1.0], [-0.70, -0.70, 0.10], 0.0)),
    (4.90, LEFT_WAITS),
    (5.32, LEFT_WAITS),
    (5.75, hang(0.05, 0.24, 0.40, 0.10, 0.30)),
    (6.60, REST),
];
/// Two fingers on the screw of the level (`emote_make::level`).
const ON_LEVEL: Arm = at(On::Floor, [0.150, 1.430, -0.280], [-0.40, 0.25, -0.88], [-0.85, -0.10, 0.35], [0.85, -0.50, 0.20], 0.50);
const SIGHT_RIGHT: &[(f32, Arm)] = &[
    (0.00, REST),
    (0.80, ON_LEVEL),
    (3.60, ON_LEVEL),
    (3.90, at(On::Shoulder, [0.14, 0.13, -0.49], [0.10, 0.98, -0.05], [0.0, 0.0, -1.0], [0.70, -0.70, 0.10], 0.0)),
    (4.35, at(On::Shoulder, [0.14, 0.12, -0.48], [0.10, 0.98, -0.05], [0.0, 0.0, -1.0], [0.70, -0.70, 0.10], 0.0)),
    (4.88, ON_LEVEL),
    (5.28, ON_LEVEL),
    (5.54, at(On::Shoulder, [-0.02, -0.16, -0.26], [-0.25, 0.40, -0.85], [-1.0, 0.0, 0.10], [0.65, -0.75, 0.20], 0.85)),
    (5.76, at(On::Shoulder, [0.00, 0.09, -0.515], [-0.08, -0.20, -1.0], [-1.0, 0.0, 0.0], [0.65, -0.75, 0.0], 1.0)),
    (6.25, at(On::Shoulder, [0.00, 0.08, -0.505], [-0.08, -0.20, -1.0], [-1.0, 0.0, 0.0], [0.65, -0.75, 0.0], 1.0)),
    (6.85, REST),
];
