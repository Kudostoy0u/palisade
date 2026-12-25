//! Signals: gestures of somebody who measures land and has to be understood across a valley.
use super::*;

/// He is the level himself: the tool lies in both fists over his head, and the whole body tips with it, far to one side, far to the other,
/// a little back, until it is straight. Then he shows it: one arm high, the other fist on the hip.
pub(super) fn level_best(k: Clock) -> Pose {
    let tilt = |k: Clock| {
        k.c(&[
            (0.70, 0.0),
            // a little the other way first
            (0.98, -0.12),
            (1.48, 0.50),
            (1.78, 0.50),
            (2.36, -0.48),
            (2.64, -0.48),
            (3.02, 0.20),
            (3.18, 0.20),
            (3.46, 0.0),
            (5.60, 0.0),
        ])
    };
    // the hips lead and push the other way, chest and level follow, the head comes last
    let (hip_over, over, head_over) = (tilt(k.late(-0.09)), tilt(k), tilt(k.late(0.13)));
    let rest = k.v(&[
        (0.00, [0.0, 0.0, 0.0]),
        (0.36, [0.0, -0.110, 0.020]),
        (0.78, [0.0, -0.015, -0.005]),
        (1.48, [0.0, -0.070, 0.0]),
        (1.92, [0.0, -0.030, 0.0]),
        (2.36, [0.0, -0.070, 0.0]),
        (3.40, [0.0, -0.030, 0.0]),
        // gathers for the last pose
        (3.78, [-0.035, -0.150, 0.020]),
        (4.12, [0.075, -0.010, -0.015]),
        (4.90, [0.070, -0.016, -0.012]),
        (5.60, [0.0, 0.0, 0.0]),
    ]);
    let hips = rest - Vec3::X * 0.20 * hip_over;
    let shown = |k: Clock| k.c(&[(3.80, 0.0), (4.14, 1.0), (4.92, 1.0), (5.44, 0.0)]);
    let lean = k.c(&[(0.0, 0.0), (0.36, 0.20), (0.78, -0.07), (3.46, -0.05), (3.78, 0.20), (4.12, -0.12), (4.90, -0.10), (5.60, 0.0)]);
    // up at the bubble all the time, and at the end over to whoever is watching, with a short nod
    let look = k.c(&[(0.20, 0.0), (0.36, -0.16), (0.82, 0.26), (3.50, 0.26), (3.78, -0.10), (4.16, 0.14), (4.44, 0.14), (4.56, -0.08), (4.72, 0.12), (5.40, 0.0)]);
    const GATHERED: Arm = at(On::Shoulder, [0.010, -0.205, -0.265], [0.0, 0.62, -0.78], [0.0, -0.78, -0.62], [0.85, -0.60, 0.20], 0.98);
    const PASSING: Arm = at(On::Shoulder, [0.015, 0.200, -0.425], [0.0, 0.86, -0.51], [0.0, -0.51, -0.86], [0.85, -0.55, 0.10], 0.98);
    const HIGH: Arm = at(On::Shoulder, [0.015, 0.590, -0.110], [0.0, 1.0, -0.06], [0.0, -0.06, -1.0], [0.85, -0.30, 0.35], 0.98);
    const SHOWN: Arm = at(On::Shoulder, [0.100, 0.625, -0.090], [-0.10, 1.0, -0.05], [0.0, 0.0, -1.0], [0.75, -0.35, 0.40], 0.98);
    const LEFT_GATHERED: Arm = at(On::Shoulder, [-0.010, -0.205, -0.265], [0.0, 0.62, -0.78], [0.0, -0.78, -0.62], [-0.85, -0.60, 0.20], 0.98);
    const LEFT_PASSING: Arm = at(On::Shoulder, [-0.015, 0.200, -0.425], [0.0, 0.86, -0.51], [0.0, -0.51, -0.86], [-0.85, -0.55, 0.10], 0.98);
    const LEFT_HIGH: Arm = at(On::Shoulder, [-0.015, 0.590, -0.110], [0.0, 1.0, -0.06], [0.0, -0.06, -1.0], [-0.85, -0.30, 0.35], 0.98);
    // higher than usual: his side leans away from it, and the elbow has to stand out
    const LEFT_ON_HIP: Arm = at(On::Hips, [-0.250, 0.165, -0.050], [0.52, -0.40, -0.76], [0.86, 0.0, 0.50], [-0.95, 0.10, 0.45], 0.30);
    const RIGHT: &[(f32, Arm)] = &[
        (0.00, REST),
        (0.32, GATHERED),
        (0.42, GATHERED),
        (0.62, PASSING),
        (0.84, HIGH),
        (3.62, HIGH),
        (3.84, at(On::Shoulder, [0.060, 0.470, -0.230], [0.05, 1.0, -0.20], [0.0, -0.20, -1.0], [0.85, -0.30, 0.35], 0.98)),
        (4.14, SHOWN),
        (4.92, SHOWN),
        // down in front of him, beside his face and not across it
        (5.06, at(On::Shoulder, [0.330, 0.180, -0.350], [0.30, 0.80, -0.52], [-0.15, -0.55, -0.82], [0.85, -0.50, 0.15], 0.98)),
        (5.28, at(On::Shoulder, [0.130, -0.200, -0.340], [0.05, 0.20, -0.98], [-0.55, -0.82, -0.10], [0.80, -0.70, 0.20], 0.90)),
        (5.60, REST),
    ];
    const LEFT: &[(f32, Arm)] = &[
        (0.00, REST),
        (0.32, LEFT_GATHERED),
        (0.42, LEFT_GATHERED),
        (0.62, LEFT_PASSING),
        (0.84, LEFT_HIGH),
        (3.50, LEFT_HIGH),
        // lets go and comes down beside him in a wide bow
        (3.78, at(On::Shoulder, [-0.480, 0.240, -0.200], [-0.85, 0.50, -0.20], [-0.10, -0.30, -1.0], [-0.30, -0.85, 0.40], 0.20)),
        (3.98, at(On::Shoulder, [-0.440, -0.230, -0.180], [-0.60, -0.75, -0.25], [0.60, -0.40, -0.60], [-0.75, -0.20, 0.60], 0.25)),
        (4.20, LEFT_ON_HIP),
        (4.90, LEFT_ON_HIP),
        (5.50, REST),
    ];
    const WIDE_L: [f32; 3] = [-0.285, FEET[L][1], 0.26];
    const WIDE_R: [f32; 3] = [0.285, FEET[R][1], -0.26];
    const OUT_L: [f32; 3] = [-0.330, FEET[L][1] - 0.05, 0.42];
    let mut feet = [
        steps(k, FEET[L], &[step(0.60, 0.86, WIDE_L, 0.05), step(3.84, 4.10, OUT_L, 0.05), step(4.98, 5.30, FEET[L], 0.05)]),
        steps(k, FEET[R], &[step(0.42, 0.68, WIDE_R, 0.05), step(5.26, 5.54, FEET[R], 0.04)]),
    ];
    // the foot he tips away from comes up on its ball
    feet[L].heel += 0.95 * tilt(k.late(-0.04)).max(0.0) + 0.16 * shown(k);
    feet[R].heel += 0.95 * (-tilt(k.late(-0.04))).max(0.0);
    let show = shown(k.late(0.06));
    let up = k.c(&[(0.55, 0.0), (0.88, 0.30), (3.55, 0.30), (3.85, 0.05), (4.16, 0.34), (4.92, 0.34), (5.35, 0.0)]);
    let left_up = k.c(&[(0.55, 0.0), (0.88, 0.30), (3.50, 0.30), (3.80, 0.0)]);
    Pose {
        hips,
        hip: vec3(0.10 * show, 0.40 * lean.max(0.0), 0.42 * hip_over - 0.14 * show),
        chest: vec3(0.14 * show, lean, over + 0.10 * show),
        head: vec3(0.10 * show, look - 0.4 * lean.max(0.0), 0.72 * head_over - 0.10 * show),
        shrug: [vec2(left_up, 0.0), vec2(up, 0.0)],
        hands: [Hand::new(LEFT), Hand::new(RIGHT)],
        feet,
        ..Pose::default()
    }
}

/// Three wide signals to somebody far away: up from the hip, over the head, down again. The third comes from the whole body, on the toes.
pub(super) fn all_clear(k: Clock) -> Pose {
    let hips = k.v(&[
        (0.00, [0.0, 0.0, 0.0]),
        (0.30, [0.030, -0.060, 0.010]),
        (0.75, [-0.035, -0.005, 0.0]),
        (1.15, [0.035, -0.050, 0.010]),
        (1.60, [-0.040, -0.005, 0.0]),
        // the long wind-up of the last one
        (2.35, [0.030, -0.200, 0.120]),
        (2.52, [0.030, -0.205, 0.120]),
        (2.92, [0.0, 0.075, -0.015]),
        (3.12, [0.0, 0.070, -0.015]),
        (3.34, [0.0, -0.075, 0.010]),
        (3.80, [0.040, -0.010, 0.0]),
        (4.20, [0.045, -0.015, 0.0]),
        (4.80, [0.0, 0.0, 0.0]),
    ]);
    let toes = k.c(&[(2.62, 0.0), (2.90, 0.52), (3.10, 0.50), (3.24, 0.0)]);
    let lean = k.c(&[(0.0, 0.0), (0.30, 0.10), (0.75, -0.05), (1.15, 0.07), (1.60, -0.05), (2.42, 0.62), (2.92, -0.17), (3.12, -0.16), (3.36, 0.14), (3.85, 0.0)]);
    let side = |k: Clock| k.c(&[(0.0, 0.0), (0.30, 0.06), (0.78, -0.12), (1.15, 0.05), (1.62, -0.12), (2.42, 0.06), (2.92, 0.0), (4.8, 0.0)]);
    let look = k.c(&[(0.0, 0.0), (0.25, 0.10), (2.05, 0.10), (2.42, -0.22), (2.88, 0.24), (3.15, 0.20), (3.40, -0.03), (3.70, 0.08), (4.50, 0.0)]);
    // after the last signal he listens: flag shouldered, head a little to the side, an answering nod
    let answer = k.c(&[(3.45, 0.0), (3.80, 0.22), (4.00, 0.22), (4.40, 0.0)]);
    let nod = k.c(&[(3.86, 0.0), (4.00, 0.07), (4.16, -0.26), (4.40, 0.0)]);
    const UP: Arm = at(On::Shoulder, [0.155, 0.62, -0.07], [0.22, 1.0, -0.05], [0.0, 0.0, -1.0], [0.75, -0.35, 0.40], 0.92);
    const OUT: Arm = at(On::Shoulder, [0.57, 0.09, -0.11], [1.0, 0.18, -0.10], [0.05, -0.30, -1.0], [0.10, -0.90, 0.40], 0.92);
    const LOW: Arm = hang(0.12, 0.42, 0.42, 0.10, 0.92);
    const DEEP: Arm = at(On::Shoulder, [0.235, -0.36, -0.30], [0.42, -0.86, -0.30], [-0.70, -0.20, 0.70], [0.70, 0.10, 0.75], 0.92);
    const SHOULDERED: Arm = at(On::Shoulder, [0.075, -0.130, -0.215], [0.18, 0.82, 0.52], [-0.95, 0.10, 0.20], [0.70, -0.85, 0.20], 0.92);
    const LEFT_ON_HIP: Arm = at(On::Hips, [-0.255, 0.085, -0.045], [0.52, -0.42, -0.75], [0.86, 0.0, 0.50], [-0.95, 0.10, 0.45], 0.30);
    const RIGHT: &[(f32, Arm)] = &[
        (0.00, REST),
        (0.24, LOW),
        (0.48, OUT),
        (0.72, UP),
        (0.86, UP),
        (1.08, OUT),
        (1.24, LOW),
        (1.42, OUT),
        (1.62, UP),
        (1.78, UP),
        (2.02, OUT),
        (2.40, DEEP),
        (2.54, DEEP),
        (2.74, OUT),
        (2.92, UP),
        (3.14, UP),
        (3.34, OUT),
        // on the shoulder with it while he listens
        (3.74, SHOULDERED),
        (4.16, SHOULDERED),
        // the hand comes down forwards, or the wrist would turn over
        (4.42, at(On::Shoulder, [0.120, -0.300, -0.300], [0.05, 0.12, -1.0], [-1.0, 0.0, 0.0], [0.70, -0.85, 0.30], 0.80)),
        (4.80, REST),
    ];
    const LEFT_UP: Arm = at(On::Shoulder, [-0.155, 0.62, -0.07], [-0.22, 1.0, -0.05], [0.0, 0.0, -1.0], [-0.75, -0.35, 0.40], 0.04);
    const LEFT_OUT: Arm = at(On::Shoulder, [-0.57, 0.09, -0.11], [-1.0, 0.18, -0.10], [-0.05, -0.30, -1.0], [-0.10, -0.90, 0.40], 0.06);
    const LEFT_DEEP: Arm = at(On::Shoulder, [-0.10, -0.36, -0.32], [0.35, -0.85, -0.35], [0.70, 0.0, 0.70], [-0.70, 0.10, 0.75], 0.30);
    const LEFT: &[(f32, Arm)] = &[
        (0.00, REST),
        // held against the leg while the other one signals
        (0.50, hang(-0.08, 0.20, 0.22, 0.05, 0.50)),
        (2.02, hang(-0.08, 0.20, 0.22, 0.05, 0.50)),
        (2.42, LEFT_DEEP),
        (2.57, LEFT_DEEP),
        (2.77, LEFT_OUT),
        (2.95, LEFT_UP),
        (3.14, LEFT_UP),
        (3.36, LEFT_OUT),
        (3.60, hang(0.05, 0.36, 0.60, 0.10, 0.28)),
        (3.86, LEFT_ON_HIP),
        (4.24, LEFT_ON_HIP),
        (4.70, REST),
    ];
    let reach = k.c(&[(0.45, 0.0), (0.74, 0.22), (0.9, 0.22), (1.2, 0.0), (1.4, 0.0), (1.64, 0.24), (1.8, 0.24), (2.3, 0.0), (2.7, 0.0), (2.92, 0.36), (3.14, 0.36), (3.5, 0.0)]);
    let both = k.c(&[(2.7, 0.0), (2.92, 0.36), (3.14, 0.36), (3.5, 0.0)]);
    let mut feet = [
        steps(k, FEET[L], &[step(1.95, 2.25, [-0.235, -0.15, 0.20], 0.06), step(4.10, 4.40, FEET[L], 0.05)]),
        steps(k, FEET[R], &[step(0.05, 0.37, [0.205, -0.12, -0.22], 0.05), step(4.40, 4.70, FEET[R], 0.05)]),
    ];
    for foot in &mut feet {
        foot.heel += toes;
    }
    Pose {
        hips,
        hip: vec3(0.0, 0.45 * lean.max(0.0), 0.9 * hips.x - 0.35 * side(k)),
        chest: vec3(-0.6 * side(k), lean, side(k.late(0.05)) + 0.05 * answer),
        head: vec3(0.0, look + nod - 0.3 * lean.max(0.0), 0.5 * side(k.late(0.12)) + 1.1 * answer),
        shrug: [vec2(both, 0.0), vec2(reach, 0.0)],
        hands: [Hand::new(LEFT), Hand::new(RIGHT)],
        feet,
        breath: 1.0,
        ..Pose::default()
    }
}
