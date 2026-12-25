//! Weather and water: a tide that came in quietly, and a squall that does not.
use super::*;

/// A foot in the air over the place where it stood: `lift` up and `ahead` to the front (metres), `heel` as in [`Sole`].
fn lifted(home: [f32; 3], lift: f32, ahead: f32, heel: f32) -> Sole {
    let up = lift > 0.001;
    Sole { ball: vec2(home[0], home[1] - if up { ahead } else { 0.0 }), yaw: home[2], heel: if up { heel } else { 0.0 }, lift: lift.max(0.0), down: !up }
}

/// Looks down: wet. Shakes one foot, shakes the other, empties a boot, sets it down again. Still wet.
pub(super) fn tides_in(k: Clock) -> Pose {
    // which foot carries him: -1 the left one, 1 the right one
    let on = |k: Clock| k.c(&[(0.40, 0.0), (0.76, -1.0), (1.42, -1.0), (1.78, 1.0), (2.36, 1.0), (2.78, -1.08), (4.44, -1.05), (4.90, 0.0)]);
    let right = k.c(&[(0.72, 0.0), (1.00, 0.24), (1.36, 0.22), (1.62, 0.0), (2.76, 0.0), (3.14, 0.45), (4.30, 0.45), (4.68, 0.0)]);
    let left = k.c(&[(1.74, 0.0), (2.00, 0.24), (2.30, 0.22), (2.54, 0.0)]);
    let shake_right = k.c(&[(0.98, 0.0), (1.06, 1.0), (1.30, 1.0), (1.40, 0.0)]) * (k.t * 34.0).sin();
    let shake_left = k.c(&[(1.98, 0.0), (2.06, 1.0), (2.24, 1.0), (2.34, 0.0)]) * (k.t * 34.0).sin();
    // the boot is turned over, and knocked three times
    let tipped = k.c(&[(3.14, 0.0), (3.50, 1.0), (4.10, 1.0), (4.34, 0.0)]);
    let knock = k.c(&[(3.56, 0.0), (3.64, 1.0), (3.74, 0.0), (3.82, 1.0), (3.92, 0.0), (4.00, 1.0), (4.10, 0.0)]);
    let bow = |k: Clock| k.c(&[(2.80, 0.0), (3.20, 1.0), (4.20, 1.0), (4.62, 0.0)]);
    let start = k.c(&[(0.24, 0.0), (0.36, 1.0), (0.62, 0.3), (0.90, 0.0)]);
    let squelch = k.c(&[(4.66, 0.0), (4.80, 1.0), (5.00, 0.2), (5.12, 0.7), (5.34, 0.0)]);
    let no = k.c(&[(4.76, 0.0), (4.88, 1.0), (5.02, -1.0), (5.16, 0.7), (5.34, 0.0)]);
    let hips = vec3(0.105 * on(k), -0.016 * on(k).abs() + 0.018 * start - 0.022 * squelch - 0.035 * bow(k), 0.035 * bow(k));
    let look = k.c(&[(0.0, 0.0), (0.26, -0.50), (0.44, -0.62), (1.10, -0.50), (1.62, -0.40), (2.10, -0.52), (2.60, -0.35), (3.16, -0.42), (4.20, -0.46), (4.60, -0.30), (4.84, 0.02), (5.6, 0.0)]);
    let feet = [
        lifted(FEET[L], left, 0.10 + 0.05 * shake_left, 0.16 + 0.34 * shake_left),
        lifted(FEET[R], right, 0.10 + 0.26 * bow(k) + 0.05 * shake_right, 0.16 + 0.34 * shake_right + 0.62 * tipped - 0.22 * knock),
    ];
    Pose {
        hips,
        hip: vec3(0.06 * on(k), 0.10 * bow(k), 0.10 * on(k)),
        chest: vec3(-0.12 * bow(k), 0.04 + 0.40 * bow(k) - 0.08 * start, -0.13 * on(k.late(0.06))),
        head: vec3(-0.16 * bow(k) + 0.22 * no, look, -0.05 * on(k.late(0.10)) + 0.04 * squelch),
        shrug: [vec2(0.22 * start, 0.0), vec2(0.22 * start, 0.0)],
        hands: [
            Hand::new(TIDE_LEFT),
            Hand { nudge: vec3(0.0, 0.028 * knock, 0.0), ..Hand::new(TIDE_RIGHT) },
        ],
        feet,
        breath: 1.0,
    }
}

const OUT_LEFT: Arm = hang(0.10, 0.95, 0.45, 0.0, 0.08);
const OUT_RIGHT: Arm = hang(0.10, 0.95, 0.45, 0.0, 0.08);
const TIDE_LEFT: &[(f32, Arm)] = &[
    (0.10, REST),
    // both hands up out of the wet
    (0.40, hang(0.25, 0.42, 1.15, 0.0, 0.12)),
    (0.92, hang(0.00, 1.10, 0.35, 0.0, 0.08)),
    (1.40, OUT_LEFT),
    (1.95, hang(0.20, 0.70, 0.60, 0.0, 0.10)),
    (2.40, OUT_LEFT),
    (3.10, hang(-0.15, 1.20, 0.30, 0.0, 0.08)),
    (4.25, hang(-0.10, 1.12, 0.35, 0.0, 0.10)),
    (4.78, hang(0.10, 0.46, 0.70, 0.10, 0.20)),
    (5.40, REST),
];
const TIDE_RIGHT: &[(f32, Arm)] = &[
    (0.10, REST),
    (0.42, hang(0.25, 0.42, 1.15, 0.0, 0.12)),
    (0.95, hang(0.20, 0.70, 0.60, 0.0, 0.10)),
    (1.45, OUT_RIGHT),
    (1.98, hang(0.00, 1.10, 0.35, 0.0, 0.08)),
    (2.40, OUT_RIGHT),
    // by the shaft of the boot, from outside
    (3.22, at(On::Floor, [0.215, 0.735, -0.300], [-0.35, -0.55, -0.75], [-0.90, 0.0, 0.35], [0.80, 0.20, 0.55], 0.55)),
    (4.12, at(On::Floor, [0.215, 0.735, -0.300], [-0.35, -0.55, -0.75], [-0.90, 0.0, 0.35], [0.80, 0.20, 0.55], 0.55)),
    (4.70, hang(0.20, 0.50, 0.70, 0.10, 0.20)),
    (5.46, REST),
];

/// An open hand up into the wind; there it is. He turns to it, leans into the gust, looks far out from under a flat hand: over there!
pub(super) fn squall_watch(k: Clock) -> Pose {
    // the gust: comes at once, tugs, and lets go slowly
    let gust = |k: Clock| k.c(&[(1.40, 0.0), (3.15, 0.0), (3.50, 1.0), (4.05, 0.72), (4.50, 1.08), (5.05, 0.80), (5.40, 0.95), (5.95, 0.0)]);
    let shiver = (0.6 * (k.t * 19.0).sin() + 0.4 * (k.t * 31.0).sin()) * gust(k);
    let search = |k: Clock| k.c(&[(0.80, 0.0), (1.40, 0.45), (2.00, -0.55), (2.62, 0.10), (3.10, 0.0), (6.20, 0.0), (6.80, 0.30)]);
    let duck = k.c(&[(2.86, 0.0), (3.10, 1.0), (3.45, 0.0)]);
    // turned to where it comes from, the eyes go along the horizon
    let turned = |k: Clock| k.c(&[(2.90, 0.0), (3.40, 1.0), (5.35, 1.0), (5.90, 0.0)]);
    let along = |k: Clock| k.c(&[(3.40, 0.0), (3.85, 0.22), (4.25, -0.10), (5.30, -0.06), (5.70, 0.0)]);
    // the arm shoots out: there
    let shows = |k: Clock| k.c(&[(4.18, 0.0), (4.36, 1.0), (4.60, 0.6), (5.20, 0.7), (5.50, 0.0)]);
    let after = k.c(&[(5.80, 0.0), (6.12, 1.0), (6.50, 0.5), (6.95, 0.0)]);
    // the hand is up: thumb off the palm, fingers and wrist give a little in the wind (five times a round, so that the end meets the beginning)
    let feels = k.c(&[(0.60, 0.0), (1.00, 1.0), (2.90, 1.0), (3.20, 0.0), (6.20, 0.0), (6.70, 1.0)]);
    // the thumb is off the palm before the hand rises: with the forefinger it would close to a ring
    let off = k.c(&[(0.05, 0.0), (0.25, 1.0), (2.90, 1.0), (3.20, 0.0), (5.60, 0.0), (5.95, 1.0)]);
    let air = |behind: f32| ((k.t - k.enter) / k.len * 5.0 * TAU - behind).sin();
    let g = gust(k);
    let hips = vec3(0.030 * search(k), -0.085 * g - 0.030 * duck, -0.060 * g + 0.030 * duck);
    let feet = [
        steps(k, FEET[L], &[step(3.02, 3.34, [-0.170, -0.385, 0.10], 0.05), step(5.86, 6.18, FEET[L], 0.05)]),
        steps(k, FEET[R], &[step(3.36, 3.64, [0.170, 0.055, -0.40], 0.04), step(6.24, 6.52, FEET[R], 0.04)]),
    ];
    let look = k.c(&[(0.0, 0.0), (0.42, -0.10), (0.92, 0.26), (1.40, 0.20), (2.60, 0.10), (3.10, 0.05), (3.50, -0.10), (4.20, -0.02), (5.40, -0.04), (6.00, 0.12), (6.80, 0.18)]);
    Pose {
        hips,
        hip: vec3(0.35 * search(k) + 0.24 * turned(k), 0.20 * g, 0.7 * hips.x),
        chest: vec3(0.60 * search(k.late(0.06)) + 0.34 * turned(k.late(0.05)) - 0.16 * shows(k), 0.30 * gust(k.late(0.03)) - 0.10 * duck + 0.012 * shiver, 0.02 * shiver - 0.05 * after),
        head: vec3(0.85 * search(k.late(0.12)) + 0.10 * turned(k.late(0.10)) + along(k), look + 0.02 * shiver, 0.04 * g + 0.10 * after),
        shrug: [vec2(0.20 * g, 0.10 * g), vec2(0.14 * g, 0.08 * g)],
        hands: [
            Hand { nudge: vec3(0.004, 0.006, 0.0) * shiver, ..Hand::new(SQUALL_LEFT) },
            Hand { nudge: vec3(0.006, 0.010, 0.0) * shiver, thumb: -0.45 * off, point: feels * (0.05 - 0.07 * air(1.7)), curl: Some(k.c(OPENS) + feels * 0.09 * air(0.0)), twist: vec3(0.07 * air(2.6), 0.10 * air(0.9), 0.0) * feels, ..Hand::new(SQUALL_RIGHT) },
        ],
        feet,
        breath: 0.8,
    }
}

/// The open hand in the wind beside his head, palm forward. The elbow stays well bent: a stretched arm with a flat hand is a salute.
const HAND_UP: Arm = at(On::Shoulder, [0.150, 0.330, -0.250], [0.10, 1.0, -0.06], [-0.18, 0.0, -1.0], [0.80, -0.62, 0.05], 0.12);
/// Flat hand over the eyes, the edge at the brow: the face stays free.
const LOOKOUT: Arm = at(On::Head, [0.165, 0.128, -0.120], [-0.88, 0.16, -0.44], [-0.16, -0.97, -0.10], [0.95, -0.30, 0.05], 0.02);
/// The arm out to where it comes from, thumb side up: palm down it would be a salute.
const THERE: Arm = at(On::Shoulder, [-0.200, 0.030, -0.440], [-0.38, 0.10, -0.92], [0.90, 0.10, -0.36], [-0.60, -0.80, 0.0], 0.10);
/// How far the fingers of the right hand are closed: open before the hand rises.
const OPENS: &[(f32, f32)] = &[(0.00, 0.32), (0.22, 0.10), (0.95, 0.12), (2.96, 0.12), (3.42, 0.02), (5.40, 0.02), (6.10, 0.16), (6.70, 0.12)];
const SQUALL_LEFT: &[(f32, Arm)] = &[
    (0.00, REST),
    (1.40, hang(-0.05, 0.24, 0.35, 0.10, 0.35)),
    (2.90, hang(-0.05, 0.24, 0.35, 0.10, 0.35)),
    // out for balance when the gust comes
    (3.40, hang(-0.35, 0.62, 0.45, 0.0, 0.20)),
    (4.12, hang(-0.30, 0.55, 0.55, 0.0, 0.25)),
    (4.40, THERE),
    (5.20, THERE),
    (5.75, hang(0.15, 0.40, 0.50, 0.05, 0.25)),
    (6.30, hang(0.05, 0.26, 0.45, 0.10, 0.30)),
    (7.00, hang(-0.05, 0.24, 0.35, 0.10, 0.35)),
];
const SQUALL_RIGHT: &[(f32, Arm)] = &[
    (0.00, REST),
    // up past the chest, still loose
    (0.45, at(On::Shoulder, [0.130, -0.060, -0.330], [-0.05, 0.90, -0.42], [-0.45, -0.30, -0.85], [0.75, -0.65, 0.05], 0.42)),
    (1.00, HAND_UP),
    (1.40, HAND_UP),
    (2.96, HAND_UP),
    (3.42, LOOKOUT),
    (5.40, LOOKOUT),
    (6.10, hang(0.30, 0.30, 1.10, 0.20, 0.50)),
    (6.70, HAND_UP),
];
