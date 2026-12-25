//! Two bent wires that find water, or something that glitters like it.
use super::emote_ground::Walk;
use super::*;

/// Careful steps, heel first, hardly off the ground.
const CAREFUL: Walk =
    Walk { speed: 0.7, begins: 1.08, cycle: 1.05, duty: 0.64, width: 0.115, ahead: 0.05, lift: 0.068, land: 0.22, push: 0.30 };

/// Wires ahead, slow steps; they pull to the left, to the right, and cross. A nod at the ground: here. And on. Four double strides a round.
pub(super) fn dowsing(k: Clock) -> Pose {
    let turn = |k: Clock| (CAREFUL.phase(k, L) * TAU).cos();
    let rise = |k: Clock| -(CAREFUL.phase(k, L) * 2.0 * TAU - 0.9).cos();
    let over = |k: Clock| (CAREFUL.phase(k, L) * TAU - 0.35).sin();
    // the wires lead, he follows
    let pull = |k: Clock| k.c(&[(1.00, 0.0), (1.75, 0.8), (2.55, -0.9), (3.20, 0.35), (3.60, 0.0), (6.20, 0.0)]);
    let cross = |k: Clock| k.c(&[(1.00, 0.0), (3.35, 0.0), (3.95, 1.0), (5.20, 1.0), (5.75, 0.0)]);
    let trembles = (k.t * 33.0).sin() * k.c(&[(1.00, 0.0), (3.45, 0.0), (3.90, 1.0), (4.60, 0.5), (5.10, 0.0)]);
    // three nods at the place, with the whole trunk
    let here = |k: Clock| k.c(&[(4.18, 0.0), (4.32, 1.0), (4.48, 0.1), (4.62, 1.0), (4.78, 0.1), (4.92, 1.0), (5.16, 0.0)]);
    let glad = k.c(&[(5.10, 0.0), (5.45, 1.0), (5.90, 0.7), (6.50, 0.0)]);
    let start = smoothstep(0.0, 0.9, k.t);
    let wire = |side: f32| {
        let away = 0.050 * pull(k.late(0.02)) - side * 0.052 * cross(k);
        vec3(away, 0.010 * rise(k.late(0.06)) - 0.030 * here(k) + 0.004 * trembles, -0.012 * here(k)) * start
    };
    Pose {
        hips: vec3(-0.026 * over(k), -0.105 * start + 0.016 * rise(k) - 0.030 * here(k), 0.020 * start),
        hip: vec3(-0.12 * turn(k) + 0.10 * pull(k), 0.10 * start, -0.050 * over(k)),
        chest: vec3(0.05 * turn(k.late(0.05)) + 0.20 * pull(k.late(0.05)), 0.24 * start + 0.10 * here(k.late(0.02)) - 0.20 * glad, 0.03 * over(k.late(0.06))),
        head: vec3(0.24 * pull(k.late(0.12)), -0.34 * start - 0.12 * cross(k) - 0.10 * here(k.late(0.03)) + 0.50 * glad, 0.05 * pull(k.late(0.16))),
        shrug: [vec2(0.05 * cross(k), 0.06), vec2(0.05 * cross(k), 0.06)],
        hands: [
            Hand { nudge: wire(-1.0), twist: vec3(0.45 * cross(k), 0.06, 0.0), ..Hand::new(WIRE_LEFT) },
            Hand { nudge: wire(1.0), twist: vec3(0.45 * cross(k), 0.06, 0.0), ..Hand::new(WIRE_RIGHT) },
        ],
        feet: [CAREFUL.sole(k, L), CAREFUL.sole(k, R)],
        breath: 0.4,
    }
}

/// A fist with the short end of the wire in it, thumb side up.
const fn wire_in(s: f32) -> Arm {
    at(On::Chest, [s * 0.135, -0.105, -0.395], [s * 0.02, 0.08, -1.0], [-s, 0.0, 0.0], [s * 0.75, -0.80, 0.25], 0.85)
}
const WIRE_LEFT: &[(f32, Arm)] = &[(0.05, REST), (0.85, wire_in(-1.0)), (1.00, wire_in(-1.0))];
const WIRE_RIGHT: &[(f32, Arm)] = &[(0.00, REST), (0.78, wire_in(1.0)), (1.00, wire_in(1.0))];
