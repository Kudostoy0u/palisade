//! The lobby: a calm room, so everything here is small, warm and in the key of its music (D), and only Play and a purchase are allowed to be proud of themselves.
use super::*;
/// light that comes up in the rim of a disc: two soft voices, no attack
fn glow(m: f32, l: f32, up: bool) -> S { let f = NOTE(m); sine(l, move |t| f * (1.0 + 0.003 * (TAU * 4.6 * t).sin())).mix(sine(l, move |t| f * 1.498 * (1.0 + 0.002 * (TAU * 5.3 * t).sin())), 0.55, 0.0).mix(sine(l, move |t| 2.0 * f * (1.0 + 0.001 * t)), 0.25, 0.0).map(move |t, x| { let u = t / l; x * if up { smooth(0.0, 0.55, u) * (1.0 - smooth(0.6, 1.0, u)) } else { smooth(0.0, 0.03, u) * (1.0 - smooth(0.05, 1.0, u)) } }).norm() }
/// a heavy disc of brushed steel turns home into its notch
fn notch(r: &mut Rng, f: f32) -> S { S::zero(0.5).mix(thud(f, 0.045, 0.3), 1.0, 0.0).mix(body(0.45, r, f * 5.2, &PLATE, 0.03), 0.30, 0.0).mix(click(r, 1800.0, 1.6), 0.35, 0.0).norm() }
/// a page of heavy card slides over and is caught by a wooden stop
pub fn page(r: &mut Rng) -> S { let d = r.range(0.14, 0.17); S::zero(0.42).mix(slide(r, d, 900.0, 2600.0).norm(), 0.55, 0.0).mix(cloth(r, d, 2600.0).norm(), 0.35, 0.0).mix(wood(r, 392.0, 0.16, 0.9), 0.7, d).mix(bell(NOTE(A5), 0.05, 0.3), 0.22, d + 0.004).finish(0.06) }
/// somebody comes up onto a disc, 0.8 s: it rises, locks, and the light answers. One variant for each place, each a step higher
pub fn join(r: &mut Rng, v: usize) -> S {
    let m = [D5, FS5, A5][v % 3]; let up = looped(S::noise(0.9, r).bp(240.0, 1.4), 0.1).norm().map(|t, x| x * smooth(0.0, 0.25, t) * (1.0 - smooth(0.55, 0.68, t)));
    S::zero(1.45).mix(up, 0.30, 0.0).mix(sine(0.68, |t| 98.0 * (1.0 + 0.5 * smooth(0.0, 0.62, t))).hold(0.08, 0.52, 0.03).norm(), 0.30, 0.0).mix(glow(m - 12.0, 1.0, true), 0.40, 0.12).mix(notch(r, 92.0), 0.75, 0.62).mix(bell(NOTE(m), 0.17, 0.5), 0.42, 0.64).mix(bell(NOTE(m + 12.0), 0.11, 0.4), 0.18, 0.74).finish(0.35)
}
/// and goes: the light runs out, the disc sinks and is plain metal again
pub fn leave(r: &mut Rng) -> S { S::zero(0.95).mix(glow(A4, 0.7, false), 0.45, 0.0).mix(bell(NOTE(D5), 0.10, 0.4), 0.30, 0.0).mix(sine(0.5, |t| 140.0 * (1.0 - 0.6 * t)).hold(0.03, 0.34, 0.05).norm(), 0.25, 0.10).mix(notch(r, 78.0), 0.5, 0.50).finish(0.2) }
/// the plus on an empty disc: a knuckle on the plate, and a question
pub fn invite(r: &mut Rng) -> S { S::zero(0.55).mix(body(0.3, r, 470.0, &PLATE, 0.03), 0.40, 0.0).mix(thud(150.0, 0.02, 0.1), 0.4, 0.0).mix(bell(NOTE(A5), 0.08, 0.4), 0.45, 0.03).mix(bell(NOTE(D6 - 1.0), 0.10, 0.4), 0.40, 0.14).finish(0.15) }
/// ready: a stake goes in, two notes up. Taken back: the same two notes the other way, without the stake
pub fn ready(r: &mut Rng) -> S { S::zero(0.75).mix(wood(r, 262.0, 0.2, 1.2), 0.8, 0.0).mix(thud(105.0, 0.03, 0.2), 0.6, 0.0).mix(bell(NOTE(A4), 0.13, 0.5), 0.45, 0.02).mix(bell(NOTE(D5), 0.18, 0.6), 0.60, 0.13).mix(glow(D4, 0.6, false), 0.25, 0.10).finish(0.2) }
pub fn unready(r: &mut Rng) -> S { S::zero(0.45).mix(cloth(r, 0.12, 2400.0).norm(), 0.25, 0.0).mix(bell(NOTE(D5), 0.09, 0.4), 0.40, 0.01).mix(bell(NOTE(A4), 0.12, 0.4), 0.45, 0.12).finish(0.12) }
/// Play: the ring of light runs once round you, everything below the floor starts to turn, and the chord of the theme opens
pub fn play(r: &mut Rng) -> S {
    let run = S::noise(0.5, r).vbp(1.2, |t| 420.0 + 4200.0 * (t / 0.5).powi(2)).swell(0.30, 0.15, 0.07).norm(); let mut s = S::zero(1.49).mix(thud(74.0, 0.09, 0.5), 0.9, 0.0).mix(wood(r, 220.0, 0.2, 1.4), 0.5, 0.0).mix(run, 0.22, 0.0).mix(thud(58.0, 0.12, 0.6), 0.8, 0.31);
    for (k, m) in [D4, A4, D5, FS5, A5].iter().enumerate() { s = s.mix(bell(NOTE(*m), 0.34 - 0.04 * k as f32, 0.6), 0.42 - 0.03 * k as f32, 0.31 + 0.028 * k as f32) } s.mix(brass(NOTE(D4), 0.9), 0.22, 0.31).mix(brass(NOTE(A4), 0.9), 0.16, 0.31).finish(0.4)
}
/// chits counted into a tin, the lid, and the thing is yours
pub fn bought(r: &mut Rng) -> S {
    let mut s = S::zero(1.40); for k in 0..6 { let t = 0.045 * k as f32 + r.range(0.0, 0.012); let f = r.range(2300.0, 3100.0) * (1.0 + 0.04 * k as f32); s = s.mix(body(0.16, r, f, &[(1.0, 1.0, 0.030), (2.71, 0.6, 0.016), (5.1, 0.3, 0.008)], 0.04), 0.30, t).mix(thud(420.0, 0.008, 0.05), 0.14, t) }
    s = s.mix(body(0.25, r, 610.0, &PLATE, 0.03).map(|t, x| x * (-t / 0.05).exp()), 0.45, 0.33).mix(thud(140.0, 0.03, 0.2), 0.6, 0.33); for (k, m) in [D5, FS5, A5, D6].iter().enumerate() { s = s.mix(bell(NOTE(*m), 0.24, 0.6), 0.42, 0.40 + 0.055 * k as f32) } s.mix(glow(D4, 0.9, false), 0.22, 0.45).finish(0.4)
}
/// a reward taken: a stamp, and three notes that hurry
pub fn claim(r: &mut Rng) -> S { let mut s = S::zero(1.0).mix(thud(125.0, 0.03, 0.2), 0.8, 0.0).mix(S::noise(0.06, r).bp(900.0, 0.8).dec(0.001, 0.012).norm(), 0.5, 0.0); for (k, m) in [A4, D5, FS5].iter().enumerate() { s = s.mix(bell(NOTE(*m), 0.17, 0.6), 0.45, 0.10 + 0.07 * k as f32) } s.mix(chips(r, 0.3, 9, 2400.0, 5200.0), 0.16, 0.12).finish(0.3) }
/// put on: sleeve, strap, buckle
pub fn wear(r: &mut Rng) -> S { let d = r.range(0.13, 0.17); S::zero(0.40).mix(cloth(r, d + 0.06, 3200.0).norm(), 0.65, 0.0).mix(clack(r, 1.9, 0.6), 0.42, d).mix(bell(NOTE(D6), 0.03, 0.3), 0.10, d).finish(0.06) }
