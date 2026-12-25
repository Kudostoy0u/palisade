//! Work without tools: a stake that nobody sees, and a lead line into water that nobody sees.
use super::*;

/// When the fist lands on the stake: long, short, short, long.
const BLOWS: [f32; 4] = [1.16, 1.70, 2.06, 2.86];
/// How high the head of the stake stands before the first blow and after each one, metres.
const STAKE: [f32; 5] = [1.12, 1.060, 1.020, 0.985, 0.900];
/// Where it stands, metres in front of him.
const STAKE_AT: f32 = -0.43;

/// The head of the stake `t` seconds after the start: down with each blow, and it shakes only the first time.
pub(super) fn stake_top(t: f32) -> Vec3 {
    let mut high = STAKE[0];
    for (n, blow) in BLOWS.iter().enumerate() {
        high += (STAKE[n + 1] - STAKE[n]) * smoothstep(blow - 0.02, blow + 0.05, t);
    }
    vec3(0.0, high, STAKE_AT)
}

/// Closes the forefinger of the right hand from the curl of the others down to the palm, radians.
const SHUT: f32 = 0.42;

/// Sets a stake, drives it in with the fist in a rhythm of its own, shakes it with both hands. It holds.
pub(super) fn stake_it(k: Clock) -> Pose {
    // +1 the fist is up, -1 it has landed. The long ones come from the heels, the short ones only from the elbow.
    const BLOW: &[(f32, f32)] = &[
        (0.55, 0.0),
        (0.88, 1.0),
        (0.93, 0.95),
        (1.16, -1.0),
        (1.30, -0.55),
        (1.50, 0.42),
        (1.58, 0.40),
        (1.70, -0.62),
        (1.88, 0.40),
        (1.95, 0.38),
        (2.06, -0.66),
        (2.22, -0.10),
        (2.50, 1.20),
        (2.63, 1.18),
        (2.86, -1.35),
        (3.10, -0.45),
        (3.40, 0.0),
    ];
    let blow = |k: Clock| k.c(BLOW);
    let hit = blow(k);
    // pulls and pushes: he moves, the stake does not
    let shake = |k: Clock| k.c(&[(3.38, 0.0), (3.56, 1.0), (3.74, -1.0), (3.92, 0.9), (4.08, -0.6), (4.24, 0.0)]);
    let proud = |k: Clock| k.c(&[(4.22, 0.0), (4.52, 1.0), (4.85, 0.9), (5.20, 0.0)]);
    let nod = k.c(&[(4.42, 0.0), (4.54, 0.07), (4.72, -0.20), (4.94, 0.0)]);
    let bent = k.c(&[(0.0, 0.0), (0.24, 0.3), (0.56, 1.0), (3.20, 1.0), (3.45, 1.15), (4.10, 1.1), (4.50, 0.0)]);
    let fist = k.c(&[(0.20, 0.0), (0.50, 1.0), (4.18, 1.0), (4.50, 0.0)]);
    let holding = k.c(&[(0.20, 0.0), (0.50, 1.0), (2.12, 1.0), (2.45, 0.0), (3.05, 0.0), (3.36, 1.0), (4.18, 1.0), (4.50, 0.0)]);
    let hips = vec3(
        0.018 * hit + 0.03 * proud(k),
        -0.055 * bent + 0.022 * hit + 0.018 * hit.min(0.0),
        0.050 * bent + 0.020 * hit + 0.050 * shake(k),
    );
    let feet = [
        steps(k, FEET[L], &[step(0.17, 0.56, [-0.180, -0.285, 0.14], 0.045), step(4.34, 4.64, FEET[L], 0.05)]),
        steps(k, FEET[R], &[step(0.54, 0.84, [0.185, 0.015, -0.32], 0.04), step(4.66, 4.94, FEET[R], 0.04)]),
    ];
    let lean = 0.34 * bent - 0.17 * blow(k.late(0.03)) - 0.13 * shake(k.late(0.04)) - 0.07 * proud(k);
    let look = -0.42 * bent + 0.05 * blow(k.late(0.08)) + nod + 0.04 * proud(k);
    Pose {
        hips,
        hip: vec3(-0.10 * hit, 0.22 * bent - 0.06 * hit - 0.10 * shake(k), 0.7 * hips.x),
        chest: vec3(-0.20 * blow(k.late(0.02)), lean, 0.07 * hit),
        head: vec3(-0.04 * hit, look, 0.12 * proud(k.late(0.1))),
        shrug: [vec2(0.04 * bent, 0.05 * bent), vec2(0.10 * hit.max(0.0), 0.0)],
        hands: [
            Hand { nudge: vec3(0.0, 0.0, 0.006 * shake(k)), thumb: 0.9 * holding, ..Hand::new(STAKE_LEFT) },
            // the forefinger right down to the palm: with the thumb it must not make a ring
            Hand { thumb: 0.9 * fist, point: SHUT * fist, ..Hand::new(STAKE_RIGHT) },
        ],
        feet,
        breath: 1.0,
    }
}

/// Left fist round the stake, a hand below its head.
const fn holds(y: f32) -> Arm {
    at(On::Floor, [-0.050, y - 0.17, STAKE_AT + 0.07], [0.25, 0.10, -1.0], [1.0, 0.0, 0.0], [-0.80, -0.60, 0.25], 0.80)
}
/// Bottom of the right fist on the head of the stake.
const fn lands(y: f32) -> Arm {
    at(On::Floor, [0.030, y + 0.045, STAKE_AT + 0.07], [-0.20, -0.12, -1.0], [-1.0, 0.0, 0.0], [0.80, -0.35, 0.45], 1.0)
}
const fn above(y: f32) -> Arm {
    at(On::Floor, [0.060, y + 0.190, STAKE_AT + 0.11], [-0.15, 0.35, -0.95], [-1.0, 0.0, 0.0], [0.80, -0.45, 0.40], 0.95)
}
/// Beside the ear, before a long one.
const RAISED: Arm = at(On::Shoulder, [0.120, 0.300, -0.130], [-0.10, 0.85, -0.45], [-1.0, 0.0, 0.10], [0.75, -0.10, 0.55], 1.0);
const GRIP_LEFT: Arm = at(On::Floor, [-0.050, STAKE[4] - 0.15, STAKE_AT + 0.07], [0.25, 0.10, -1.0], [1.0, 0.0, 0.0], [-0.80, -0.60, 0.25], 0.85);
const GRIP_RIGHT: Arm = at(On::Floor, [0.050, STAKE[4] - 0.06, STAKE_AT + 0.07], [-0.25, 0.10, -1.0], [-1.0, 0.0, 0.0], [0.80, -0.60, 0.25], 0.85);
const HIP_LEFT: Arm = at(On::Hips, [-0.255, 0.085, -0.045], [0.52, -0.42, -0.75], [0.86, 0.0, 0.50], [-0.95, 0.10, 0.45], 0.30);
const HIP_RIGHT: Arm = at(On::Hips, [0.255, 0.085, -0.045], [-0.52, -0.42, -0.75], [-0.86, 0.0, 0.50], [0.95, 0.10, 0.45], 0.30);
const STAKE_LEFT: &[(f32, Arm)] = &[
    (0.00, REST),
    (0.52, holds(STAKE[0])),
    (BLOWS[0] - 0.02, holds(STAKE[0])),
    (BLOWS[0] + 0.06, holds(STAKE[1])),
    (BLOWS[1], holds(STAKE[1])),
    (BLOWS[1] + 0.06, holds(STAKE[2])),
    (BLOWS[2], holds(STAKE[2])),
    (BLOWS[2] + 0.06, holds(STAKE[3])),
    // away from it before the big one, the flat hand says: careful
    (2.55, at(On::Shoulder, [-0.24, -0.16, -0.30], [-0.35, 0.45, -0.80], [0.10, -0.55, -0.80], [-0.80, -0.60, 0.10], 0.08)),
    (2.88, at(On::Shoulder, [-0.25, -0.20, -0.29], [-0.35, 0.35, -0.85], [0.10, -0.60, -0.75], [-0.80, -0.60, 0.10], 0.10)),
    (3.36, GRIP_LEFT),
    (4.18, GRIP_LEFT),
    (4.60, HIP_LEFT),
    (4.82, HIP_LEFT),
    (5.16, REST),
];
const STAKE_RIGHT: &[(f32, Arm)] = &[
    (0.00, REST),
    (0.46, above(STAKE[0])),
    (0.62, lands(STAKE[0])),
    (0.88, RAISED),
    (0.93, RAISED),
    (BLOWS[0], lands(STAKE[1])),
    (1.27, lands(STAKE[1])),
    (1.52, above(STAKE[1])),
    (BLOWS[1], lands(STAKE[2])),
    (1.90, above(STAKE[2])),
    (BLOWS[2], lands(STAKE[3])),
    (2.18, lands(STAKE[3])),
    (2.52, RAISED),
    (2.63, RAISED),
    (BLOWS[3], lands(STAKE[4])),
    (3.08, lands(STAKE[4])),
    (3.38, GRIP_RIGHT),
    (4.18, GRIP_RIGHT),
    (4.62, HIP_RIGHT),
    (4.86, HIP_RIGHT),
    (5.20, REST),
];

/// The lead is whirled from the first to the second moment, then it flies until the third and sinks.
const WHIRL: (f32, f32) = (0.45, 1.95);
const SPLASH: f32 = 2.42;
/// Turns of the lead before it is let go, and the length of line it turns on, metres.
const TURNS: f32 = 2.25;
const SHORT: f32 = 0.50;
/// Where it goes under, metres from his feet; and from a disc, over the edge of it.
const WATER: Vec3 = Vec3::new(0.62, -0.05, -1.40);
const BELOW: Vec3 = Vec3::new(1.00, -3.20, -3.00);
/// The line stops: that is the bottom.
const BOTTOM: f32 = 3.95;
/// The mark is up in the air between these moments.
const MARK: (f32, f32) = (4.30, 5.80);

/// How far the lead has been turned about the hand, radians; it starts hanging down and gets faster.
fn whirled(t: f32) -> f32 {
    let u = ((t - WHIRL.0) / (WHIRL.1 - WHIRL.0)).clamp(0.0, 1.0);
    TURNS * TAU * u * u * (1.5 - 0.5 * u)
}

/// Where the lead is, seen from the right `hand` that swings it: None as soon as it is under water. `high`: he stands on a disc.
pub(crate) fn lead_at(t: f32, hand: Vec3, high: bool) -> Option<Vec3> {
    let on_the_line = |t: f32| {
        let (s, c) = whirled(t).sin_cos();
        vec3(s, -c, -0.12) * SHORT
    };
    if t < WHIRL.1 {
        return Some(hand + on_the_line(t));
    }
    let u = (t - WHIRL.1) / (SPLASH - WHIRL.1);
    let from = hand + on_the_line(WHIRL.1);
    (u < 1.0).then(|| from.lerp(water(high), u) + Vec3::Y * 1.5 * u * (1.0 - u))
}

/// The line as the hands have it at second `t`: how much of the coil is left, and where it goes into the water (None: not yet).
pub(crate) fn line_at(t: f32, high: bool) -> (f32, Option<Vec3>) {
    let left = 1.0 - 0.75 * smoothstep(WHIRL.1, BOTTOM, t);
    (left, (t >= SPLASH).then_some(water(high)))
}

fn water(high: bool) -> Vec3 {
    if high { BELOW } else { WATER }
}

/// The mark is on the line below the right fist while it is held up: seconds from, till.
pub(crate) const MARK_SHOWN: (f32, f32) = MARK;

/// Whirls the lead at arm's length, throws it far out, pays out the line hand over hand. A jerk: the bottom! Up goes the mark for all to see.
pub(super) fn sound_the_deep(k: Clock) -> Pose {
    let whirl = |k: Clock| k.c(&[(0.20, 0.0), (0.60, 0.6), (1.40, 1.0), (1.92, 1.0), (2.10, 0.0)]);
    let (round_x, round_y) = whirled(k.late(-0.04).t).sin_cos();
    // back before it, then through with the whole side
    let throw = |k: Clock| k.c(&[(1.55, 0.0), (1.88, -1.0), (2.16, 1.0), (2.45, 0.7), (2.75, 0.0)]);
    // +1 the right hand is down, -1 the left one
    let haul = |k: Clock| k.c(&[(2.50, 0.0), (2.76, 1.0), (3.02, -1.0), (3.28, 1.0), (3.54, -1.0), (3.80, 1.0), (BOTTOM, 0.6), (4.20, 0.0)]);
    let peer = k.c(&[(2.10, 0.0), (2.50, 1.0), (4.02, 1.0), (4.34, 0.0)]);
    let jerk = |k: Clock| k.c(&[(BOTTOM - 0.05, 0.0), (BOTTOM + 0.04, 1.0), (BOTTOM + 0.18, -0.3), (BOTTOM + 0.32, 0.0)]);
    let tall = |k: Clock| k.c(&[(4.28, 0.0), (4.58, 1.0), (5.45, 0.9), (5.85, 0.0)]);
    let shake = (k.t * 15.0).sin() * k.c(&[(4.66, 0.0), (4.80, 1.0), (5.20, 1.0), (5.40, 0.0)]);
    let hips = vec3(
        0.040 * whirl(k) * round_x - 0.045 * throw(k) + 0.030 * haul(k),
        -0.050 * whirl(k) - 0.040 * throw(k).abs() - 0.070 * peer - 0.055 * jerk(k) + 0.045 * tall(k),
        0.045 * whirl(k) - 0.070 * throw(k) + 0.040 * peer - 0.035 * jerk(k) - 0.020 * tall(k),
    );
    let mut feet = [
        steps(k, FEET[L], &[step(1.72, 2.06, [-0.175, -0.380, 0.10], 0.06), step(4.42, 4.74, FEET[L], 0.05)]),
        steps(k, FEET[R], &[step(0.12, 0.42, [0.215, -0.020, -0.32], 0.05), step(4.78, 5.06, FEET[R], 0.04)]),
    ];
    let toes = k.c(&[(5.06, 0.0), (5.24, 0.34), (5.42, 0.34), (5.60, 0.0)]);
    for foot in &mut feet {
        foot.heel += toes;
    }
    let look = k.v(&[
        (0.00, [0.0, 0.0, 0.0]),
        (0.45, [-0.42, 0.02, 0.0]),
        (1.70, [-0.36, 0.08, 0.0]),
        // after the lead, down to where it went
        (2.06, [0.0, 0.16, 0.0]),
        (2.46, [-0.22, -0.34, 0.0]),
        (3.90, [-0.20, -0.44, 0.0]),
        (4.12, [0.0, -0.16, 0.0]),
        // up to the mark, and round to everybody
        (4.60, [-0.26, 0.34, -0.06]),
        (4.90, [-0.22, 0.28, -0.06]),
        (5.20, [0.12, 0.06, 0.08]),
        (5.60, [0.06, 0.04, 0.05]),
        (6.20, [0.0, 0.0, 0.0]),
    ]);
    let holds = k.c(&[(0.20, 0.0), (0.45, 1.0), (1.70, 1.0), (1.93, 0.0), (2.40, 0.0), (2.76, 1.0), (5.50, 1.0), (6.00, 0.0)]);
    Pose {
        hips,
        hip: vec3(-0.26 * throw(k.late(-0.05)).min(0.0).abs() + 0.24 * throw(k).max(0.0) - 0.12 * haul(k), 0.26 * peer, 0.7 * hips.x),
        chest: vec3(
            -0.30 * whirl(k) + 0.46 * throw(k.late(0.03)) - 0.20 * haul(k.late(0.04)),
            0.24 * peer - 0.10 * whirl(k) + 0.14 * throw(k.late(0.03)) + 0.12 * jerk(k.late(0.03)) - 0.10 * tall(k),
            0.05 * whirl(k) * round_y + 0.09 * haul(k.late(0.05)) - 0.06 * tall(k),
        ),
        head: look + vec3(0.0, -0.06 * jerk(k.late(0.06)), 0.03 * haul(k.late(0.10))),
        shrug: [vec2(0.06 * haul(k).max(0.0), 0.0), vec2(0.06 * (-haul(k)).max(0.0) + 0.14 * tall(k), 0.0)],
        hands: [
            Hand { nudge: vec3(0.0, -0.060 * jerk(k), 0.0), ..Hand::new(LINE_LEFT) },
            Hand {
                nudge: vec3(round_x, -round_y, 0.0) * 0.045 * whirl(k) + vec3(0.030 * shake, -0.060 * jerk(k.late(0.02)), 0.0),
                // over the rope whenever it is in the fist: it must not stand up alone
                thumb: 0.9 * holds,
                point: SHUT * holds,
                ..Hand::new(LINE_RIGHT)
            },
        ],
        feet,
        breath: 0.7,
    }
}

/// The coil, held at the belt.
const COIL: Arm = at(On::Chest, [-0.150, -0.130, -0.300], [0.60, 0.10, -0.80], [0.75, 0.35, 0.50], [-0.90, -0.35, 0.20], 0.70);
/// Hand over hand: taken hold of near the chest, let down to the belt. `side` -1 left, +1 right.
const fn takes(side: f32) -> Arm {
    at(On::Chest, [side * 0.085, 0.080, -0.390], [side * -0.30, 0.20, -0.93], [-side, 0.10, 0.0], [side * 0.90, -0.40, 0.15], 0.72)
}
const fn gives(side: f32) -> Arm {
    at(On::Chest, [side * 0.080, -0.270, -0.440], [side * -0.28, -0.35, -0.90], [-side, 0.10, 0.0], [side * 0.90, -0.40, 0.15], 0.85)
}
const SWINGS: Arm = at(On::Shoulder, [0.400, 0.080, -0.200], [0.72, 0.45, -0.50], [-0.10, -0.75, -0.62], [0.35, -1.0, 0.15], 0.92);
const LINE_LEFT: &[(f32, Arm)] = &[
    (0.05, REST),
    (0.45, COIL),
    (2.02, COIL),
    (2.20, at(On::Shoulder, [-0.150, -0.160, -0.420], [0.05, 0.20, -0.98], [0.60, -0.75, 0.0], [-0.80, -0.55, 0.15], 0.30)),
    (2.76, takes(-1.0)),
    (3.02, gives(-1.0)),
    (3.28, takes(-1.0)),
    (3.54, gives(-1.0)),
    (3.80, takes(-1.0)),
    (4.16, takes(-1.0)),
    (4.62, HIP_LEFT),
    (5.55, HIP_LEFT),
    (6.05, REST),
];
const LINE_RIGHT: &[(f32, Arm)] = &[
    (0.00, REST),
    (0.45, SWINGS),
    (1.70, SWINGS),
    (1.93, at(On::Shoulder, [0.380, 0.140, -0.060], [0.60, 0.72, -0.20], [-0.10, -0.40, -0.90], [0.50, -1.0, 0.25], 0.85)),
    (2.12, at(On::Shoulder, [0.040, 0.120, -0.510], [0.0, 0.25, -0.97], [-0.30, -0.92, -0.20], [0.70, -0.75, 0.10], 0.05)),
    (2.34, at(On::Shoulder, [0.040, 0.060, -0.510], [0.0, 0.10, -0.99], [-0.30, -0.95, 0.0], [0.70, -0.75, 0.10], 0.10)),
    (2.76, gives(1.0)),
    (3.02, takes(1.0)),
    (3.28, gives(1.0)),
    (3.54, takes(1.0)),
    (3.80, gives(1.0)),
    (4.14, gives(1.0)),
    (4.56, at(On::Shoulder, [0.285, 0.440, -0.180], [0.30, 0.94, -0.15], [-0.90, 0.0, -0.40], [0.80, -0.50, 0.0], 0.95)),
    (5.50, at(On::Shoulder, [0.285, 0.430, -0.190], [0.30, 0.94, -0.15], [-0.90, 0.0, -0.40], [0.80, -0.50, 0.0], 0.95)),
    (6.10, REST),
];
