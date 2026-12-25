//! Gestures with drive: on a beat, with the whole body, feet off the ground. Each has a tune of its own (`EmoteSound::PumpTuneA` ...),
//! so every time in this file is counted in beats from the start of the repeating part.
use super::*;

/// 1 at the first moment of a leap's flight and again 0 when it lands, highest in the middle. `from`, `till` in beats.
fn flight(u: f32, from: f32, till: f32) -> f32 {
    let s = saturate((u - from) / (till - from));
    4.0 * s * (1.0 - s)
}

/// A knock that dies away: something that swings `turns` times a beat after each whole beat.
fn ring(u: f32, turns: f32, dies: f32) -> f32 {
    let since = u.rem_euclid(1.0);
    (-dies * since).exp() * (since * turns * TAU).sin()
}

// ------------------------------------------------------------------------------------------------ Bilge Pump

/// Seconds a beat: 120 a minute.
const PUMP_BEAT: f32 = 0.5;
/// The pump stands so far in front of him, metres.
pub(super) const PUMP_AT: f32 = -0.44;
/// Middle of the handle's way, and how far it goes up and down from there, metres above the ground.
const HANDLE: f32 = 1.06;
const HANDLE_WAY: f32 = 0.155;
/// He lets go and leaps at this beat, lands a beat later.
const LEAP_AT: f32 = 14.0;

fn pump_beat(k: Clock) -> f32 {
    (k.t - k.enter) / PUMP_BEAT
}

/// Where the handle is after `t` seconds of the clip, metres above the ground. Down on the beat.
pub(super) fn handle(t: f32, enter: f32) -> f32 {
    let u = (t - enter) / PUMP_BEAT;
    let works = smoothstep(-1.2, -0.5, u) * (1.0 - smoothstep(13.3, 13.8, u) * (1.0 - smoothstep(15.3, 15.9, u)));
    HANDLE - HANDLE_WAY * (u * TAU).cos() * works
}

/// A knee comes up and the boot goes down on its beat.
fn stamp(u: f32, side: usize) -> Sole {
    const SWING: f32 = 0.86;
    let home = [[-0.170, -0.110, 0.16], [0.170, -0.090, -0.18]][side];
    let sole = Sole { ball: vec2(home[0], home[1]), yaw: home[2], heel: 0.0, lift: 0.0, down: true };
    // the leap has both feet in the air
    let high = flight(u, LEAP_AT, LEAP_AT + 1.0);
    if (LEAP_AT..LEAP_AT + 1.0).contains(&u) {
        let push = curve(&[(0.0, 0.0), (0.14, 0.55), (0.55, 0.30), (0.88, -0.05), (1.0, 0.0)], u - LEAP_AT);
        return Sole { ball: sole.ball + vec2(sgn(side) * 0.05 * high, -0.02 * high), lift: 0.25 * high, heel: push, down: false, ..sole };
    }
    // left on the even beats, right on the odd ones; beat 16 is beat 0 of the next round
    let next = 2.0 * ((u - side as f32) / 2.0).ceil() + side as f32;
    let s = (u - (next - SWING)) / SWING;
    let stamps = next < LEAP_AT || next > LEAP_AT + 1.5;
    if s <= 0.0 || s >= 1.0 || !stamps || u < -SWING {
        return sole;
    }
    let up = curve(&[(0.0, 0.0), (0.42, 0.92), (0.58, 1.0), (0.84, 0.52), (1.0, 0.0)], s);
    let heel = curve(&[(0.0, 0.0), (0.22, 0.50), (0.55, 0.30), (0.85, -0.08), (1.0, 0.0)], s);
    Sole { ball: sole.ball + vec2(0.02 * sgn(side) * up, -0.10 * up), lift: 0.25 * up, heel, down: false, ..sole }
}

/// Water in the boat: down on the handle and stamp, up and the other knee. It is out! A leap, and it comes in again.
pub(super) fn bilge_pump(k: Clock) -> Pose {
    let u = pump_beat(k);
    let on = k.c(&[(0.10, 0.0), (0.80, 1.0), (1.00, 1.0)]);
    // +1 up with the handle, -1 down on the beat; each part a little later than the one below it
    let bob = |late: f32| -((pump_beat(k) - late) * TAU).cos() * on;
    // over the standing leg: -1 left, +1 right
    let over = |late: f32| -((pump_beat(k) - late) * PI).sin() * on;
    let works = 1.0 - smoothstep(13.2, 14.0, u) * (1.0 - smoothstep(15.2, 16.0, u));
    let high = flight(u, LEAP_AT, LEAP_AT + 1.0);
    let dip = k.c(&[(1.0, 0.0), (7.40, 0.0), (7.84, 1.0), (8.02, 0.0), (8.46, 0.0), (8.62, 1.0), (8.92, 0.0)]);
    let cheer = |k: Clock| k.c(&[(1.0, 0.0), (7.86, 0.0), (8.16, 1.0), (8.44, 1.0), (8.80, 0.0)]);
    // looks at the water, then over the other shoulder, then at somebody: do you see this?
    let look = |k: Clock| k.c(&[(1.0, 0.25), (2.6, 0.25), (3.1, -0.30), (4.6, -0.30), (5.0, 0.05), (7.6, 0.05), (9.0, 0.25)]);
    let sway = vec3(0.050 * over(0.0) * works, 0.0, 0.0);
    Pose {
        hips: sway + vec3(0.0, -0.055 * on + 0.040 * bob(0.06) * works - 0.130 * dip + 0.235 * high, 0.045 * on - 0.020 * bob(0.0) * works),
        hip: vec3(0.20 * over(0.10) * works, 0.14 * on + 0.20 * dip, 0.13 * over(0.06) * works),
        chest: vec3(
            -0.17 * over(0.16) * works + 0.30 * look(k.late(0.10)),
            0.24 * on - 0.10 * bob(0.10) * works + 0.20 * dip - 0.40 * cheer(k),
            -0.12 * over(0.18) * works,
        ),
        head: vec3(look(k), -0.16 * on + 0.10 * bob(0.24) * works - 0.10 * dip + 0.44 * cheer(k.late(0.04)), 0.15 * over(0.34) * works),
        shrug: [vec2(0.10 * bob(0.05).max(0.0) * works + 0.12 * cheer(k), 0.06 * on), vec2(0.10 * bob(0.05).max(0.0) * works + 0.12 * cheer(k), 0.06 * on)],
        hands: [
            Hand { nudge: vec3(0.0, handle(k.t, k.enter) - HANDLE, 0.0), thumb: 0.9 * on * works, ..Hand::new(PUMP_LEFT) },
            Hand { nudge: vec3(0.0, handle(k.t, k.enter) - HANDLE, 0.0), thumb: 0.9 * on * works, ..Hand::new(PUMP_RIGHT) },
        ],
        feet: [stamp(u, L), stamp(u, R)],
        breath: 0.3,
    }
}

/// Fist round the cross bar, palm down.
const fn on_handle(s: f32) -> Arm {
    at(On::Floor, [s * 0.150, HANDLE + 0.035, PUMP_AT + 0.085], [s * -0.10, -0.25, -1.0], [0.0, -1.0, 0.25], [s * 0.90, -0.35, 0.25], 0.88)
}
const fn cheers(s: f32) -> Arm {
    at(On::Shoulder, [s * 0.260, 0.430, -0.080], [s * 0.25, 1.0, -0.10], [s * -0.30, 0.0, -1.0], [s * 0.85, -0.10, 0.35], 0.03)
}
const PUMP_LEFT: &[(f32, Arm)] = &[
    (0.05, REST),
    (0.72, on_handle(-1.0)),
    (1.00, on_handle(-1.0)),
    (7.72, on_handle(-1.0)),
    (8.18, cheers(-1.0)),
    (8.42, cheers(-1.0)),
    (8.92, on_handle(-1.0)),
];
const PUMP_RIGHT: &[(f32, Arm)] = &[
    (0.00, REST),
    (0.64, on_handle(1.0)),
    (1.00, on_handle(1.0)),
    (7.68, on_handle(1.0)),
    (8.14, cheers(1.0)),
    (8.44, cheers(1.0)),
    (8.94, on_handle(1.0)),
];

// ------------------------------------------------------------------------------------------------ Bell Buoy

/// One sway from foot to foot, seconds.
const SWAY: f32 = 1.2;
/// He leaves the standing foot at this share of a sway and lands on the other one at its end.
const LEAVES: f32 = 0.74;

/// The leg that is free swings out like the weight under a buoy.
fn swings(u: f32, side: usize, swell: f32) -> Sole {
    let home = [[-0.170, -0.130, 0.20], [0.170, -0.110, -0.22]][side];
    let sole = Sole { ball: vec2(home[0], home[1]), yaw: home[2], heel: 0.0, lift: 0.0, down: true };
    // lands on whole sways: left on the even ones
    let next = 2.0 * ((u - side as f32) / 2.0).ceil() + side as f32;
    let away = 2.0 - LEAVES;
    let s = (u - (next - away)) / away;
    // the first swing has only its second half: it grows out of standing
    let grown = smoothstep(-0.70, -0.30, u);
    if s <= 0.0 || s >= 1.0 || grown <= 0.0 {
        return sole;
    }
    let out = curve(&[(0.0, 0.0), (0.20, 0.10), (0.52, 1.0), (0.66, 0.85), (0.90, 0.10), (1.0, 0.0)], s);
    let lift = curve(&[(0.0, 0.0), (0.12, 0.10), (0.52, 0.19), (0.70, 0.17), (0.86, 0.08), (1.0, 0.0)], s);
    let heel = curve(&[(0.0, 0.0), (0.10, 0.55), (0.45, 0.35), (0.85, 0.30), (1.0, 0.0)], s);
    Sole { ball: sole.ball + vec2(sgn(side) * 0.25 * out * swell, 0.02 * out) * grown, lift: lift * (0.6 + 0.4 * swell) * grown, heel: heel * grown, down: false, ..sole }
}

/// He is the buoy: one stiff piece from hip to crown, tips far over on each swell, rings, and never goes under. The fifth sway nearly has him.
pub(super) fn bell_buoy(k: Clock) -> Pose {
    let u = (k.t - k.enter) / SWAY;
    let on = k.c(&[(0.0, 0.0), (0.90, 1.0), (1.20, 1.0)]);
    let swell = k.c(&[(1.20, 0.80), (4.80, 1.0), (6.40, 1.35), (7.20, 1.25), (8.40, 0.80)]);
    // -1 over the left foot
    let over = |late: f32| -((u - 0.36 - late) * PI).cos() * on;
    let hop = |u: f32| flight(u.rem_euclid(1.0), LEAVES, 1.0) * smoothstep(-0.4, 0.0, u);
    let land = |u: f32| curve(&[(0.0, 0.30), (0.12, 1.0), (0.36, 0.0), (0.60, 0.35), (LEAVES, 0.0), (1.0, 0.30)], u.rem_euclid(1.0)) * on;
    let bell = ring(u, 4.0, 5.5) * smoothstep(-0.05, 0.05, u);
    // the big one: arms go round to stay up
    let saves = k.c(&[(1.2, 0.0), (6.05, 0.0), (6.30, 1.0), (6.85, 1.0), (7.15, 0.0)]);
    let rows = |s: f32| vec3(0.0, 0.075 * (k.t * 15.0 + s).sin(), 0.075 * (k.t * 15.0 + s).cos()) * saves;
    let tip = 0.23 * swell;
    let stiff = |s: f32| Hand { nudge: vec3(0.0, 0.035 * s * over(0.16), 0.0) + rows(s), ..Hand::new(if s < 0.0 { BUOY_LEFT } else { BUOY_RIGHT }) };
    Pose {
        hips: vec3(0.170 * over(0.0), -0.045 * on - 0.055 * land(u) + 0.090 * hop(u), 0.0),
        hip: vec3(0.0, 0.0, tip * over(0.03)),
        chest: vec3(-0.10 * over(0.10), -0.03 * on + 0.05 * land(u - 0.03), tip * 1.15 * over(0.06)),
        head: vec3(0.10 * over(0.20), 0.04 * on - 0.05 * land(u - 0.06) + 0.12 * saves, tip * 0.75 * over(0.16) + 0.16 * bell),
        shrug: [vec2(0.10 * on, 0.0); 2],
        hands: [stiff(-1.0), stiff(1.0)],
        feet: [swings(u, L, swell), swings(u, R, swell)],
        breath: 0.4,
    }
}

/// Arms out like the cage round the bell, hands flat.
const fn cage(s: f32) -> Arm {
    at(On::Shoulder, [s * 0.460, -0.150, -0.090], [s * 1.0, 0.18, -0.10], [0.0, -1.0, 0.0], [s * 0.10, -0.80, 0.60], 0.03)
}
const BUOY_LEFT: &[(f32, Arm)] = &[(0.05, REST), (0.85, cage(-1.0)), (1.20, cage(-1.0))];
const BUOY_RIGHT: &[(f32, Arm)] = &[(0.00, REST), (0.80, cage(1.0)), (1.20, cage(1.0))];

// ------------------------------------------------------------------------------------------------ Sandpiper

/// 150 beats a minute.
const PIPER_BEAT: f32 = 0.4;

/// One foot of the run after the water and of the two hops back from it. Times in beats from the start of a half round.
fn runs(u: f32, side: usize) -> Sole {
    const SWING: f32 = 0.44;
    let home = [[-0.105, 0.040, 0.06], [0.105, 0.050, -0.06]][side];
    // four quick steps of this foot, one a beat; each gains a little ground, the hops give it back
    let first = if side == L { 0.5 } else { 1.0 };
    let land = |n: usize| first + n as f32;
    let place = |n: usize| [home[0], home[1] - 0.085 * n as f32, home[2]];
    let step = |from: f32, till: f32, to: [f32; 3], lift: f32| step(from, till, to, lift);
    let moves = [
        step(land(0) - SWING, land(0), place(1), 0.145),
        step(land(1) - SWING, land(1), place(2), 0.145),
        step(land(2) - SWING, land(2), place(3), 0.145),
        step(land(3) - SWING, land(3) - 0.02, place(4), 0.130),
        step(4.10, 4.60, place(2), 0.205),
        step(5.10, 5.60, home, 0.220),
    ];
    // the curves of `steps` only look at the time, so beats serve as well as seconds
    let clock = Clock { t: u, enter: 0.0, len: 8.0, loops: false, round: false };
    let sole = steps(clock, home, &moves);
    // always on the toes
    Sole { heel: if sole.down { 0.30 } else { sole.heel.max(0.0) + 0.30 }, ..sole }
}

/// After the wave with quick short steps, and back from the next one in two hops. One leg up, head on one side: is it gone?
pub(super) fn sandpiper(k: Clock) -> Pose {
    let u = (k.t - k.enter) / PIPER_BEAT;
    let on = k.c(&[(0.05, 0.0), (0.70, 1.0), (0.80, 1.0)]);
    let (half, u) = (if u >= 8.0 { 1 } else { 0 }, if u < 0.0 { 0.0 } else { u.rem_euclid(8.0) });
    // this leg is up at the end of the half round
    let free = if half == 0 { R } else { L };
    let s = sgn(free);
    let run = smoothstep(0.0, 0.4, u) * (1.0 - smoothstep(3.8, 4.2, u));
    let lift = |u: f32| curve(&[(5.75, 0.0), (6.20, 1.0), (7.45, 1.0), (7.92, 0.0)], u);
    let up = lift(u);
    let hops = flight(u, 4.10, 4.60) + flight(u, 5.10, 5.60);
    let caught = curve(&[(3.8, 0.0), (4.05, 0.6), (4.35, -0.5), (4.70, 0.7), (5.05, 0.5), (5.35, -0.4), (5.68, 0.9), (6.10, 0.0)], u);
    let gained = curve(&[(0.0, 0.0), (4.0, 1.0), (4.15, 1.0), (4.60, 0.5), (5.15, 0.5), (5.60, 0.0), (8.0, 0.0)], u);
    let peck = (u * TAU).cos() * run;
    let patter = (u * 2.0 * TAU).cos() * run;
    // quick like a bird: the look goes over, stops, goes over to the other side, stops
    let curious = curve(&[(5.95, 0.0), (6.40, 1.0), (6.70, 1.0), (7.25, -0.8), (7.50, -0.8), (7.98, 0.0)], u) * -s;
    let flap = (u * 2.0 * TAU).sin() * (hops * 0.8 + 0.35 * run);
    let mut feet = [runs(u, L), runs(u, R)];
    if up > 0.0 {
        let f = &mut feet[free];
        // shakes the drops off before it comes down
        let shakes = (u * 5.0 * TAU).sin() * curve(&[(7.0, 0.0), (7.12, 1.0), (7.40, 1.0), (7.55, 0.0)], u);
        (f.lift, f.down) = (0.36 * up, false);
        f.ball += vec2(-s * 0.035 * up + 0.012 * shakes, -0.13 * up);
        f.heel = lerp(0.30, 0.75, up) + 0.22 * shakes;
    }
    let ready = |f: Sole| Sole { heel: f.heel * on, ..f };
    let spread = |s: f32| Hand {
        nudge: vec3(s * 0.05 * flap.abs(), 0.075 * flap, 0.0),
        ..Hand::new(if s < 0.0 { WING_LEFT } else { WING_RIGHT })
    };
    Pose {
        hips: vec3(
            -s * 0.085 * up,
            (-0.105 + 0.012 * patter - 0.040 * caught.max(0.0) + 0.115 * hops + 0.055 * up) * on,
            (0.075 - 0.320 * gained + 0.020 * up) * on,
        ),
        hip: vec3(0.10 * (u * PI * 2.0).sin() * run, (0.30 - 0.16 * up) * on, s * -0.09 * up),
        chest: vec3(-0.10 * (u * PI * 2.0).sin() * run, (0.46 - 0.26 * caught.max(0.0) - 0.20 * up) * on, s * 0.12 * lift(u - 0.10)),
        head: vec3(
            0.36 * curious,
            (-0.30 + 0.17 * peck) * on + 0.24 * caught.max(0.0) - 0.26 * up,
            0.34 * curious,
        ),
        shrug: [vec2(0.07 * on + 0.14 * caught.max(0.0), -0.10 * on); 2],
        hands: [spread(-1.0), spread(1.0)],
        feet: feet.map(ready),
        breath: 0.3,
    }
}

/// Elbows back, hands at the ribs: small wings.
const fn folded(s: f32) -> Arm {
    at(On::Shoulder, [s * 0.150, -0.260, 0.060], [s * 0.55, -0.45, 0.70], [s * -0.60, -0.80, 0.0], [s * 0.55, 0.15, 0.90], 0.06)
}
/// Out, to stay on one leg.
const fn spread(s: f32) -> Arm {
    at(On::Shoulder, [s * 0.420, -0.140, 0.050], [s * 1.0, 0.25, 0.20], [0.0, -1.0, 0.15], [s * 0.20, -0.45, 0.85], 0.04)
}
const WING_LEFT: &[(f32, Arm)] = &[
    (0.05, REST),
    (0.74, folded(-1.0)),
    (0.80, folded(-1.0)),
    (2.40, folded(-1.0)),
    (2.74, spread(-1.0)),
    (3.60, spread(-1.0)),
    (4.00, folded(-1.0)),
    (5.60, folded(-1.0)),
    (5.94, spread(-1.0)),
    (6.80, spread(-1.0)),
];
const WING_RIGHT: &[(f32, Arm)] = &[
    (0.00, REST),
    (0.70, folded(1.0)),
    (0.80, folded(1.0)),
    (2.40, folded(1.0)),
    (2.70, spread(1.0)),
    (3.60, spread(1.0)),
    (4.00, folded(1.0)),
    (5.60, folded(1.0)),
    (5.90, spread(1.0)),
    (6.80, spread(1.0)),
];
