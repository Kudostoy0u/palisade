//! Two on one rope. They stand 1.8 m apart and look at each other; nobody else sees the rope.
use super::*;

/// The rope is pulled in turns, and what one gains the other loses: +1 the first one has it.
fn tug(k: Clock) -> f32 {
    k.c(&[(0.80, 0.0), (1.30, 1.0), (1.50, 0.85), (2.05, -1.0), (2.25, -0.85), (2.75, 1.1), (2.95, 0.95), (3.40, -1.0), (3.60, -0.80), (3.95, 0.0), (4.45, 0.0)])
}

/// Both hang in the rope with their whole weight, front leg braced; what one gains the other gives, about 30 cm. Then both heave at once, the
/// rope gives, and down they go.
pub(super) fn haul(k: Clock, side: f32) -> Pose {
    let mine = |k: Clock| side * tug(k);
    let all = |k: Clock| k.c(&[(3.90, 0.0), (4.35, 1.0), (4.55, 1.05), (4.66, 0.0)]);
    // backwards, a step too late, and down on both hands
    let falls = |k: Clock| k.c(&[(4.58, 0.0), (5.08, 1.0), (5.18, 0.95), (5.30, 1.0), (6.35, 1.0), (7.25, 0.0)]);
    let laugh = |k: Clock| k.c(&[(5.40, 0.0), (5.55, 1.0), (6.15, 1.0), (6.35, 0.0)]) * (k.t * 15.0).sin();
    // leans back only when the front foot stands and the rope is in both fists
    let grip = k.c(&[(0.10, 0.0), (0.45, 0.30), (0.90, 1.0), (4.50, 1.0), (4.78, 0.0)]);
    // hips first, then the chest, the arms last
    let (hip_pull, pull, arm_pull) = (mine(k.late(-0.05)), mine(k), mine(k.late(0.04)));
    let sits = falls(k);
    let hips = vec3(
        0.0,
        -0.185 * grip - 0.030 * hip_pull - 0.040 * all(k) - 0.755 * sits + 0.006 * laugh(k),
        0.135 * grip + 0.110 * hip_pull + 0.035 * all(k) + 0.340 * sits,
    );
    let feet = [
        steps(k, FEET[L], &[step(0.15, 0.50, [-0.190, -0.500, 0.16], 0.05), step(4.62, 4.90, [-0.190, -0.330, 0.22], 0.06), step(6.98, 7.26, FEET[L], 0.04)]),
        steps(k, FEET[R], &[step(0.48, 0.80, [0.170, 0.050, -0.45], 0.04), step(4.78, 5.06, [0.200, -0.290, -0.28], 0.08), step(7.30, 7.58, FEET[R], 0.04)]),
    ];
    let lean = -0.42 * grip - 0.120 * pull - 0.06 * all(k) - 0.26 * sits + 0.05 * laugh(k.late(0.05));
    Pose {
        hips,
        hip: vec3(-0.20 * grip * (1.0 - sits), -0.24 * grip - 0.05 * pull - 0.14 * sits, 0.0),
        chest: vec3(-0.22 * grip * (1.0 - sits) - 0.10 * pull * grip, lean, 0.0),
        head: vec3(0.05 * pull, 0.02 * grip + 0.05 * pull + 0.12 * all(k) + 0.10 * sits + 0.04 * laugh(k), 0.06 * laugh(k.late(0.1))),
        shrug: [vec2(0.04 * grip + 0.06 * all(k) + 0.05 * laugh(k), 0.05 * grip), vec2(0.04 * grip + 0.06 * all(k) + 0.05 * laugh(k), 0.05 * grip)],
        hands: [
            Hand { nudge: vec3(0.0, 0.0, 0.080 * arm_pull) * grip, ..Hand::new(ROPE_LEFT) },
            Hand { nudge: vec3(0.0, 0.0, 0.080 * arm_pull) * grip, ..Hand::new(ROPE_RIGHT) },
        ],
        feet,
        breath: 1.0,
    }
}

pub(super) fn haul_first(k: Clock) -> Pose {
    haul(k, 1.0)
}

pub(super) fn haul_second(k: Clock) -> Pose {
    haul(k, -1.0)
}

/// A fist round the rope before the belly, `far` metres in front of the chest, `y` over it. The hand stands across the rope, thumb towards the
/// other man: along it the rope would come out between the knuckles. The chest lies back, so in its axes the rope falls away from him.
const fn on_rope(s: f32, y: f32, far: f32) -> Arm {
    at(On::Chest, [s * 0.030 + 0.030, y + 0.052, -far - 0.046], [s * -0.15, -0.93, -0.34], [-s, 0.10, 0.0], [s * 0.90, 0.05, 0.40], 0.95)
}
/// Hands behind him on the ground.
const fn behind(s: f32) -> Arm {
    at(On::Floor, [s * 0.310, 0.130, 0.640], [s * 0.45, -0.35, 0.80], [0.0, -1.0, -0.30], [s * 0.70, 0.30, 0.60], 0.05)
}
/// The left fist is the near one, the right one holds a forearm further on.
const NEAR_FIST: Arm = on_rope(-1.0, -0.210, 0.250);
const FAR_FIST: Arm = on_rope(1.0, -0.265, 0.390);
const ROPE_LEFT: &[(f32, Arm)] = &[
    (0.05, REST),
    (0.62, on_rope(-1.0, -0.120, 0.330)),
    (0.95, NEAR_FIST),
    (4.55, NEAR_FIST),
    (4.74, hang(1.05, 0.80, 0.50, 0.0, 0.05)),
    (5.08, behind(-1.0)),
    (6.35, behind(-1.0)),
    (7.00, hang(0.45, 0.35, 0.60, 0.10, 0.20)),
    (7.62, REST),
];
const ROPE_RIGHT: &[(f32, Arm)] = &[
    (0.00, REST),
    (0.56, on_rope(1.0, -0.120, 0.400)),
    (0.95, FAR_FIST),
    (4.55, FAR_FIST),
    (4.76, hang(1.10, 0.85, 0.50, 0.0, 0.05)),
    // wide past the thigh that comes up
    (4.92, at(On::Shoulder, [0.40, -0.26, -0.02], [0.60, -0.70, 0.10], [0.0, -0.40, -0.90], [0.60, 0.20, 0.75], 0.05)),
    (5.12, behind(1.0)),
    (6.40, behind(1.0)),
    (7.05, hang(0.45, 0.35, 0.60, 0.10, 0.20)),
    (7.68, REST),
];
