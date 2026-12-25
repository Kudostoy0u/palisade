//! Single places far from the towns: the freighter aground, the great dish, the pump hall, the Low Road,
//! the Long Flue and the beekeeper's hill. Same rule as in `sfx_places.rs`: nothing here may resemble
//! a step, a shot or a door.
use super::*;
use std::f32::consts::{PI, TAU as TURN};

/// Seconds that overlap where a loop closes.
const SEAM: f32 = 0.7;

/// Noise between two frequencies that repeats without a seam.
fn air(r: &mut Rng, secs: f32, lo: f32, hi: f32) -> S {
    looped(S::noise(secs + SEAM, r).hp(lo).lp(hi), SEAM).norm()
}

/// 0..1, `turns` slow swells in a loop of `secs`.
fn swell(secs: f32, turns: f32, phase: f32) -> impl Fn(f32) -> f32 {
    move |t| 0.5 + 0.5 * (t * TURN * turns / secs + phase).sin()
}

/// A filter over a loop: two laps go through it and the second one is kept, so the seam stays closed.
fn around(lap: S, filter: impl Fn(S) -> S) -> S {
    let len = lap.0.len();
    let mut two = lap.0.clone();
    two.extend_from_slice(&lap.0);
    S(filter(S(two)).0.split_off(len))
}

/// One tone that fits the loop exactly.
fn tone(secs: f32, f: f32) -> impl Fn(f32) -> f32 {
    let turns = (f * secs).round();
    move |t| (t * TURN * turns / secs).sin()
}

/// The freighter rides on the sand: a sea lifts her, and eighty metres of plate give way slowly.
pub fn ship_groan(r: &mut Rng) -> S {
    let secs = 4.6;
    let (from, to) = (r.range(21.0, 27.0), r.range(30.0, 39.0));
    let (mut turn, mut next) = (0.0f32, 1.0f32);
    let slip = S::zero(secs).map(|t, _| {
        turn += (from + (to - from) * (PI * t / secs).sin()) / SR;
        if turn < next {
            return 0.0;
        }
        next = turn + r.range(0.75, 1.3);
        1.0
    });
    let mut plates = S::zero(secs + 1.2);
    for (f, q, gain) in [(83.0, 16.0, 1.0), (167.0, 20.0, 0.9), (291.0, 24.0, 0.7), (463.0, 20.0, 0.35), (702.0, 16.0, 0.18)] {
        plates = plates.mix(slip.clone().bp(f, q).norm(), gain, 0.0);
    }
    plates.map(|t, x| x * (PI * (t / secs).min(1.0)).sin().max(0.0).powf(0.7)).finish(0.6)
}

/// A drop in the hold: water on water, and the empty hull answers.
pub fn hold_drip(r: &mut Rng) -> S {
    let f = r.range(620.0, 1150.0);
    let drop = sine(0.12, move |t| f * (1.0 + 5.5 * t)).dec(0.002, 0.03);
    let rim = modal(1.0, &[(f * 1.9, 0.10, 0.22), (f * 2.63, 0.06, 0.15)]);
    let one = S::zero(2.6).mix(drop.clone(), 1.0, 0.0).mix(rim, 1.0, 0.004).mix(drop, 0.35, r.range(0.09, 0.16));
    one.taps(&[(0.13, 0.42), (0.27, 0.30), (0.46, 0.21), (0.71, 0.14), (1.03, 0.09)], 2300.0).finish(0.6)
}

/// A loose plate up on the deck: it lifts in the wind, scrapes and lies down again.
pub fn loose_plate(r: &mut Rng) -> S {
    let bend = r.range(0.85, 1.2);
    let lift = creak(r, 1.3, 70.0 * bend, 120.0 * bend).bp(900.0, 0.7).norm();
    let rest = body(1.3, r, 148.0 * bend, &PLATE, 0.05).lp(900.0).swell(0.05, 0.25, 0.3);
    S::zero(3.0).mix(lift, 0.8, 0.0).mix(rest, 0.55, 1.25).mix(creak(r, 0.6, 95.0, 60.0).lp(1500.0), 0.3, 1.5).finish(0.4)
}

/// The dish: a drum of steel that hums a fifth, and the wind in the bowl above it.
pub fn dish(r: &mut Rng) -> S {
    let secs = 6.0;
    let (low, fifth, high) = (tone(secs, 55.0), tone(secs, 82.5), tone(secs, 165.0));
    let (slow, slower) = (swell(secs, 2.0, 0.0), swell(secs, 1.0, 1.4));
    let hum = S::zero(secs).map(|t, _| low(t) + 0.7 * fifth(t) * slower(t) + 0.8 * high(t) * (0.4 + 0.6 * slow(t))).norm();
    let bowl = looped(S::noise(secs + SEAM, r).bp(410.0, 6.0), SEAM).norm().map(swelling(swell(secs, 2.0, 2.0)));
    hum.mix(bowl, 0.45, 0.0)
}

fn swelling(level: impl Fn(f32) -> f32) -> impl Fn(f32, f32) -> f32 {
    move |t, x| x * level(t).powi(2)
}

/// One stroke of a river pump: it draws, the piston turns over, and a barrel of water goes up the pipe.
pub fn pump_stroke(r: &mut Rng) -> S {
    let k = r.range(0.9, 1.1);
    let draw = S::noise(1.3, r).vbp(1.1, move |t| k * (190.0 + 260.0 * t)).swell(0.7, 0.3, 0.3);
    let turn = body(0.9, r, 71.0 * k, &PLATE, 0.04).lp(420.0).swell(0.09, 0.2, 0.25);
    let gush = S::noise(1.9, r).vbp(0.8, move |t| k * (780.0 - 260.0 * t)).swell(0.35, 0.3, 0.6);
    S::zero(3.8).mix(draw, 0.55, 0.0).mix(turn, 0.6, 1.15).mix(gush, 0.8, 1.35).finish(0.5)
}

/// A river a hand deep over stones: many small tongues of water, none of them louder than the others.
pub fn rill(r: &mut Rng) -> S {
    let secs = 7.0;
    let mut tongues = vec![];
    for i in 0..70 {
        let f = r.range(420.0, 1500.0);
        let bubble = sine(r.range(0.05, 0.12), move |t| f * (1.0 + 2.2 * t)).swell(0.02, 0.02, 0.03);
        tongues.push((i as f32 * 0.1 + r.range(0.0, 0.08), bubble, r.range(0.3, 1.0)));
    }
    let run = air(r, secs, 380.0, 2100.0).map(swelling(swell(secs, 3.0, 0.7)));
    air(r, secs, 250.0, 1300.0).mix(run, 0.5, 0.0).mix(wraps(r, secs, tongues).norm(), 0.55, 0.0)
}

/// Draught in eighty metres of chimney: the pipe sounds its own note, very low, with the breath of the hill in it.
pub fn flue(r: &mut Rng) -> S {
    let secs = 7.0;
    let mut pipe = S::zero(secs);
    for (n, gain) in [(1.0, 0.8), (2.0, 1.0), (3.0, 0.6), (5.0, 0.25)] {
        let note = looped(S::noise(secs + SEAM, r).bp(61.0 * n, 26.0), SEAM).norm();
        pipe = pipe.mix(note.map(swelling(swell(secs, 1.0 + n % 3.0, n))), gain, 0.0);
    }
    pipe.norm().mix(air(r, secs, 220.0, 900.0).map(swelling(swell(secs, 2.0, 0.4))), 0.35, 0.0)
}

/// A hive in the sun: a hundred wings, and now and then one of them comes past.
pub fn bees(r: &mut Rng) -> S {
    let secs = 6.0;
    let mut hive = S::zero(secs);
    for _ in 0..9 {
        let wing = tone(secs, r.range(196.0, 262.0));
        let (turns, phase) = ((1 + r.below(4)) as f32, r.range(0.0, TURN));
        let level = swell(secs, turns, phase);
        hive = hive.mix(S::zero(secs).map(move |t, _| { let x = wing(t); (x + 0.6 * x * x * x) * level(t) }), 1.0, 0.0);
    }
    let mut visits = vec![];
    for at in [0.6, 2.9, 4.4] {
        let f = r.range(225.0, 255.0);
        let past = osc(1.1, W::Saw, 0.0, move |t| f * (1.06 - 0.10 * t + 0.015 * (TURN * 5.0 * t).sin())).bp(780.0, 1.3).swell(0.55, 0.16, 0.2);
        visits.push((at + r.range(0.0, 0.4), past, r.range(0.5, 1.0)));
    }
    around(hive, |s| s.bp(480.0, 0.6)).norm().mix(wraps(r, secs, visits).norm(), 0.5, 0.0)
}

/// The bell in the little tower: a hand's breadth high, struck twice.
pub fn tiny_bell(r: &mut Rng) -> S {
    let f = 1174.7;
    let ring = modal(1.6, &[(f, 1.0, 0.38), (f * 2.0, 0.4, 0.2), (f * 2.98, 0.35, 0.12), (f * 0.5, 0.2, 0.4)]);
    S::zero(2.6).mix(ring.clone(), 1.0, 0.0).mix(ring, 0.7, r.range(0.5, 0.62)).finish(0.5)
}

/// Planks burning in a steel drum: the breath of the fire hums in the tin, the crackle knocks on its wall.
pub fn drum_fire(r: &mut Rng) -> S {
    let secs = 5.0;
    let breath = looped(S::pink(secs + 0.5, r), 0.5);
    let hum = around(breath, |s| s.bp(128.0, 1.6).mix(S::zero(0.1), 0.0, 0.0)).norm();
    let mut pops = vec![];
    for _ in 0..26 {
        let f = r.range(310.0, 390.0);
        let knock = modal(0.3, &[(f, 1.0, 0.07), (f * 2.31, 0.5, 0.045), (f * 3.9, 0.25, 0.03)]);
        let spark = click(r, 1700.0, 0.5);
        pops.push((r.f() * secs, spark.mix(knock, r.range(0.2, 0.6), 0.0), r.f().powi(3) * 0.9 + 0.08));
    }
    hum.mix(around(wraps(r, secs, pops), |s| s.lp(2600.0)).norm(), 0.8, 0.0)
}

/// The next circle is read off the Squall Table: a pencil goes round once, then two glass notes, low and high.
pub fn squall_read(r: &mut Rng) -> S {
    let pencil = S::noise(0.42, r).bp(2900.0, 0.9).map(|t, x| x * (0.6 + 0.4 * (TURN * 9.0 * t).sin())).swell(0.5, 0.1, 0.15);
    let note = |f: f32| modal(1.1, &[(f, 1.0, 0.30), (f * 2.76, 0.22, 0.12), (f * 0.5, 0.25, 0.25)]);
    S::zero(1.7).mix(pencil.norm(), 0.22, 0.0).mix(note(493.9), 0.7, 0.40).mix(note(659.3), 0.9, 0.56).finish(0.4)
}
