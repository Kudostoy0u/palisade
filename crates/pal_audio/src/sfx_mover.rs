//! Big old machines that move by themselves.
use super::*;
/// One-cylinder-heavy diesel at 11 beats a second: each beat a dull knock and a puff, no two alike, over the hum of the belts
pub fn diesel(r: &mut Rng) -> S {
    let l = 4.0; let mut ev = vec![]; for k in 0..44 { let strong = if k % 4 == 0 { 1.0 } else { r.range(0.55, 0.8) }; let f = r.range(0.96, 1.04); ev.push((k as f32 / 11.0 + r.range(0.0, 0.004), S::zero(0.09).mix(thud(74.0 * f, 0.020, 0.09), 1.0, 0.0).mix(S::noise(0.08, r).bp(330.0 * f, 0.9).dec(0.0015, 0.016), 0.8, 0.001).mix(S::noise(0.03, r).bp(1450.0, 1.4).dec(0.0003, 0.004), 0.30, 0.0), strong)) }
    let hum = looped(S::pink(l + X, r).hp(70.0).lp(380.0), X).norm(); let belt = looped(S::noise(l + X, r).bp(1050.0, 1.2), X).norm().map(|t, x| x * (0.55 + 0.45 * (t * cyc(2.75, l)).sin().max(0.0))); wraps(r, l, ev).norm().mix(hum, 0.35, 0.0).mix(belt, 0.14, 0.0)
}
/// The reel turns once in two seconds: six bats comb the wheat, one of them creaks
pub fn reel(r: &mut Rng) -> S {
    let l = 4.0; let mut ev = vec![]; for k in 0..12 { let g = r.range(0.7, 1.0); let n = 10 + r.below(6); let s = rustle(r, 0.36, n); ev.push((k as f32 / 3.0 + r.range(0.0, 0.02), s, g)); if k % 6 == 2 { ev.push((k as f32 / 3.0 + 0.05, creak(r, 0.22, 310.0, 260.0), 0.35)) } }
    let chain = looped(S::noise(l + X, r).bp(2300.0, 1.0), X).norm().map(|t, x| x * (t * cyc(13.0, l)).sin().max(0.0).powi(3)); wraps(r, l, ev).norm().mix(chain, 0.16, 0.0)
}
/// lever over, dogs meet, the belts take the load
pub fn engage(r: &mut Rng) -> S { S::zero(1.35).mix(clack(r, 0.45, 1.4), 0.9, 0.0).mix(thud(70.0, 0.05, 0.3), 1.0, 0.02).mix(S::noise(0.6, r).vbp(1.2, |t| 420.0 + 900.0 * t).swell(0.22, 0.10, 0.16), 0.55, 0.10).mix(creak(r, 0.5, 190.0, 290.0), 0.25, 0.25).mix(clack(r, 0.38, 1.6), 0.7, 0.48).mix(thud(62.0, 0.06, 0.3), 0.7, 0.49).finish(0.3) }
/// A tired farm horn: two reeds that do not quite agree, short or long, once or twice
pub fn hoot(r: &mut Rng, k: usize) -> S {
    let f = r.range(0.985, 1.015); let v = |r: &mut Rng, secs: f32| { let mut s = S::zero(secs + 0.2); for (p, g) in [(196.0, 1.0), (197.6, 0.7), (246.9, 0.75), (392.0, 0.25)] { s.add(&osc(secs + 0.2, W::Saw, r.f(), move |t| p * f * (0.93 + 0.07 * smooth(0.0, 0.07, t) - 0.03 * smooth(secs - 0.05, secs + 0.15, t))), g * 0.33, 0.0) } s.lp4(1500.0).hold(0.03, secs - 0.08, 0.06).drive(1.7) };
    match k % 3 { 0 => { let a = v(r, 0.62); S::zero(1.0).mix(a, 1.0, 0.0) } 1 => { let (a, b) = (v(r, 0.24), v(r, 0.50)); S::zero(1.25).mix(a, 0.9, 0.0).mix(b, 1.0, 0.36) } _ => { let (a, b) = (v(r, 0.20), v(r, 0.22)); S::zero(0.95).mix(a, 1.0, 0.0).mix(b, 0.95, 0.31) } }.finish(0.12)
}
/// iron that stops carrying a load: a deep knock, then smaller and smaller ones
pub fn settle(r: &mut Rng) -> S { let mut s = S::zero(1.45).mix(thud(58.0, 0.08, 0.5), 1.0, 0.0).mix(body(0.7, r, 128.0, &PLATE, 0.05), 0.6, 0.0).mix(creak(r, 0.45, 230.0, 150.0), 0.35, 0.16); let (mut t, mut g) = (0.42, 0.42); for _ in 0..4 { let f = r.range(0.8, 1.3); s = s.mix(clack(r, 0.42 * f, 1.3), g, t); t += r.range(0.14, 0.26); g *= 0.62 } s.finish(0.4) }
/// the drum: tons of iron on dry bearings
pub fn drum(r: &mut Rng) -> S { let l = 4.0; let low = looped(S::noise(l + 0.8, r).lp4(120.0).hp(34.0), 0.8).norm(); let grind = looped(S::noise(l + X, r).bp(420.0, 1.6), X).norm().map(|t, x| x * (0.5 + 0.5 * (t * cyc(1.5, l)).sin()).powi(2)); let mut ev = vec![]; for k in 0..5 { let (a, b) = (r.range(140.0, 260.0), r.range(120.0, 220.0)); ev.push((k as f32 * 0.8 + r.range(0.0, 0.3), creak(r, 0.5, a, b), r.range(0.3, 0.8))) } low.mix(grind, 0.5, 0.0).mix(wraps(r, l, ev), 0.35, 0.0) }
/// iron wheels on a steep track: joints under two axles, a flange that sings a little in the bends of the load
pub fn wagon(r: &mut Rng) -> S {
    let l = 5.0; let roll = looped(S::noise(l + X, r).bp(310.0, 0.9), X).norm(); let sing = looped(S::noise(l + X, r).bp(1850.0, 14.0), X).norm().map(|t, x| x * (0.5 + 0.5 * (t * cyc(2.0, l) + 1.0).sin()).powi(4)); let mut ev = vec![];
    for i in 0..4 { let t = 0.05 + i as f32 * 1.25; for d in [0.0, 0.19] { ev.push((t + d, body(0.2, r, 390.0, &PLATE, 0.03).map(|t, x| x * (-t / 0.035).exp()).mix(thud(88.0, 0.03, 0.15), 0.8, 0.0), if d == 0.0 { 1.0 } else { 0.8 })) } }
    S::zero(l).mix(roll, 0.55, 0.0).mix(sing, 0.13, 0.0).mix(wraps(r, l, ev).norm(), 0.55, 0.0)
}
/// a wire rope over rollers: a hum with the lay of the strands in it, and every roller ticks as a splice comes by
pub fn rope(r: &mut Rng) -> S {
    let l = 5.0; // not 4.0: there l + X loses a sample to rounding, and the seam clicks
    let lay = looped(S::noise(l + X, r).bp(760.0, 3.0), X).norm().map(|t, x| x * (0.6 + 0.4 * (t * cyc(110.0, l)).sin())); let mut ev = vec![]; for i in 0..17 { let f = r.range(1100.0, 1500.0); ev.push(((i as f32 + r.range(0.2, 0.45)) / 17.0 * l, body(0.08, r, f, &PLATE, 0.05).map(|t, x| x * (-t / 0.012).exp()), r.range(0.4, 1.0))) }
    S::zero(l).mix(lay, 0.5, 0.0).mix(wraps(r, l, ev).norm(), 0.35, 0.0)
}
/// the brake lets go and the slack runs out of the rope: clank, a groan, the load hangs
pub fn wagon_start(r: &mut Rng) -> S { S::zero(1.4).mix(body(0.6, r, 230.0, &PLATE, 0.04), 0.7, 0.0).mix(thud(76.0, 0.06, 0.3), 0.9, 0.0).mix(clack(r, 0.8, 1.4), 0.4, 0.09).mix(creak(r, 0.7, 70.0, 130.0), 0.35, 0.35).mix(chips(r, 0.4, 12, 900.0, 2600.0), 0.22, 0.15).finish(0.3) }
/// against the stop: buffers, then everything loose on it
pub fn wagon_stop(r: &mut Rng) -> S { S::zero(1.4).mix(thud(64.0, 0.08, 0.4), 1.0, 0.0).mix(body(0.7, r, 188.0, &PLATE, 0.04), 0.7, 0.004).mix(body(0.4, r, 260.0, &PLATE, 0.05), 0.4, 0.17).mix(thud(80.0, 0.05, 0.25), 0.4, 0.17).mix(chips(r, 0.5, 14, 700.0, 2200.0), 0.22, 0.1).finish(0.3) }
/// a hand bell on a bracket, two short pulls
pub fn hand_bell(r: &mut Rng) -> S { let f = r.range(1480.0, 1530.0); let one = modal(1.2, &[(f, 1.0, 0.16), (f * 2.42, 0.6, 0.09), (f * 4.6, 0.3, 0.04), (f * 0.5, 0.2, 0.14)]).mix(click(r, 2500.0, 0.8), 0.2, 0.0); S::zero(1.45).mix(one.clone(), 0.9, 0.0).mix(one.clone(), 0.55, 0.13).mix(one, 0.75, 0.30).finish(0.3) }
/// Bronze, as wide as a man is tall. Partials of a real bell: hum an octave below, prime, minor third, fifth, octave, and a clapper that is gone at once.
/// Each partial is a pair a hair apart, so it breathes while it rings out.
pub fn tower_bell(r: &mut Rng) -> S {
    let f = 146.8; let l = 7.8; let mut tab = vec![]; for (k, g, t) in [(0.5f32, 0.55f32, 3.2f32), (1.0, 0.80, 2.2), (1.183, 0.70, 1.7), (1.506, 0.32, 1.1), (2.0, 1.0, 1.5), (2.514, 0.40, 0.8), (2.662, 0.32, 0.7), (3.011, 0.42, 0.6), (4.166, 0.34, 0.36), (5.433, 0.24, 0.22), (6.796, 0.18, 0.14), (8.215, 0.12, 0.09)] { let d = r.range(0.35, 0.9); tab.push((f * k, g * 0.6, t)); tab.push((f * k + d, g * 0.4, t)) }
    S::zero(l).mix(modal(l, &tab).norm(), 1.0, 0.0).mix(S::noise(0.12, r).bp(1900.0, 0.7).dec(0.0006, 0.018).norm(), 0.35, 0.0).mix(thud(92.0, 0.05, 0.3), 0.35, 0.0).finish(1.2)
}
/// the small one in the water tank: iron all round it answers
pub fn tank_bell(r: &mut Rng) -> S { let f = 293.7; let b = modal(4.6, &[(f * 0.5, 0.4, 1.3), (f, 0.8, 1.0), (f * 1.19, 0.6, 0.8), (f * 2.0, 1.0, 0.7), (f * 2.6, 0.4, 0.35), (f * 3.02, 0.35, 0.25), (f * 4.2, 0.25, 0.14)]).norm(); let tank = b.clone().bp(196.0, 6.0).norm(); S::zero(5.4).mix(b, 0.8, 0.0).mix(tank, 0.35, 0.03).mix(click(r, 1500.0, 1.5), 0.2, 0.0).taps(&[(0.047, 0.40), (0.093, 0.30), (0.151, 0.22), (0.232, 0.14)], 1400.0).finish(0.9) }
