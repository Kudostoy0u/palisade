//! People in water. Built from three things: a slap when the surface breaks, spray above it, and bubbles that rise in pitch as they shrink below it.
use super::*;

/// air dragged under: each bubble chirps upwards; `lo..hi` Hz, larger = deeper
pub(super) fn bubbles(r: &mut Rng, l: f32, n: usize, lo: f32, hi: f32, late: f32) -> S { grains(l, r, n, late, move |r, _| { let f = r.range(lo, hi); let t = r.range(0.010, 0.030) * (700.0 / f).sqrt(); sine(t * 6.0, move |x| f * (1.0 + 0.8 * x / (t * 4.0))).dec(0.003, t) }) }
/// drops falling back on the surface
pub(super) fn patter(r: &mut Rng, l: f32, n: usize, late: f32) -> S { grains(l, r, n, late, |r, _| { let f = r.range(1300.0, 3800.0); let g = r.f().powi(2) + 0.15; S::zero(0.05).mix(sine(0.045, move |t| f * (1.0 + 5.0 * t)).dec(0.0006, 0.007), 0.8, 0.0).mix(S::noise(0.012, r).hp(2800.0).dec(0.0002, 0.0018), 0.5, 0.0).g(g) }) }
/// water running past or off something: band noise with a slow gurgle in it
pub(super) fn pour(r: &mut Rng, l: f32, f: f32, up: f32, down: f32) -> S { let p = r.f() * TAU; S::noise(l, r).vbp(0.7, move |t| f * (1.0 + 0.28 * (TAU * 6.3 * t + p).sin() + 0.18 * (TAU * 13.7 * t).sin())).swell(up * 1.4, up, down) }

/// wading in until the feet let go
pub fn slip_in(r: &mut Rng) -> S { S::zero(0.95).mix(pour(r, 0.9, 900.0, 0.12, 0.26), 0.9, 0.0).mix(S::noise(0.16, r).lp4(900.0).dec(0.004, 0.035), 0.6, 0.05).mix(bubbles(r, 0.6, 11, 240.0, 900.0, 1.2), 0.5, 0.10).mix(patter(r, 0.6, 9, 1.0), 0.18, 0.2).finish(0.35) }
/// a body going in from a height: slap, column, the hole closing (the deep "gloop"), rain
pub fn plunge(r: &mut Rng) -> S {
    let f = r.range(0.93, 1.07); let slap = S::noise(0.18, r).lp4(2600.0).dec(0.0007, 0.020).drive(1.8); let crown = S::noise(1.0, r).vbp(0.6, |t| 3800.0 - 1700.0 * smooth(0.0, 0.7, t)).swell(0.10, 0.05, 0.27);
    let gloop = sine(0.4, move |t| 88.0 * f * (1.0 + 1.6 * smooth(0.0, 0.16, t))).dec(0.012, 0.075).drive(1.5); let deep = S::noise(1.2, r).lp4(320.0).hold(0.03, 0.12, 0.26);
    S::zero(1.48).mix(slap, 1.0, 0.0).mix(thud(64.0 * f, 0.070, 0.4), 0.9, 0.0).mix(crown, 0.8, 0.008).mix(gloop, 0.75, 0.13).mix(deep, 0.5, 0.05).mix(bubbles(r, 0.9, 26, 180.0, 950.0, 1.6), 0.6, 0.20).mix(patter(r, 0.9, 26, 1.0), 0.30, 0.42).finish(0.4)
}
/// normal stroke: the hands part the water, no splash
pub fn stroke(r: &mut Rng) -> S { S::zero(0.62).mix(S::noise(0.06, r).bp(1250.0, 0.7).dec(0.002, 0.011), 0.45, 0.0).mix(pour(r, 0.58, 720.0, 0.11, 0.17), 1.0, 0.02).mix(bubbles(r, 0.42, 7, 320.0, 980.0, 1.3), 0.42, 0.10).finish(0.2) }
/// fast stroke: the hand spears in, the arm pulls hard and throws water
pub fn crawl(r: &mut Rng) -> S { S::zero(0.70).mix(S::noise(0.09, r).lp4(3000.0).hp(260.0).dec(0.0008, 0.013), 1.0, 0.0).mix(thud(128.0, 0.024, 0.14), 0.5, 0.0).mix(pour(r, 0.5, 1050.0, 0.09, 0.14), 0.85, 0.05).mix(S::noise(0.4, r).hp(2300.0).lp(8000.0).swell(0.05, 0.02, 0.09), 0.42, 0.0).mix(bubbles(r, 0.45, 12, 280.0, 1100.0, 1.2), 0.5, 0.09).mix(patter(r, 0.4, 8, 0.9), 0.16, 0.2).finish(0.22) }
/// the hand leaves the water at the end of the pull
pub fn hand_out(r: &mut Rng) -> S { S::zero(0.55).mix(pour(r, 0.34, 1700.0, 0.05, 0.09), 0.8, 0.0).mix(patter(r, 0.46, 13, 0.8), 0.6, 0.06).finish(0.15) }
/// keeping afloat: slow swirls around the arms
pub fn tread(r: &mut Rng) -> S { let f = r.range(430.0, 620.0); S::zero(0.95).mix(pour(r, 0.9, f, 0.24, 0.25), 1.0, 0.0).mix(bubbles(r, 0.7, 5, 260.0, 720.0, 1.0), 0.35, 0.15).finish(0.3) }
/// steps by depth: 0 ankle, 1 knee, 2 waist
pub fn wade(r: &mut Rng, deep: usize) -> S {
    match deep {
        0 => S::zero(0.34).mix(S::noise(0.08, r).bp(2100.0, 0.6).dec(0.0008, 0.012), 1.0, 0.0).mix(thud(140.0, 0.016, 0.08), 0.35, 0.0).mix(patter(r, 0.26, 12, 0.8), 0.6, 0.02).finish(0.1),
        1 => S::zero(0.52).mix(S::noise(0.12, r).bp(1000.0, 0.6).dec(0.0015, 0.024), 1.0, 0.0).mix(thud(104.0, 0.026, 0.14), 0.45, 0.0).mix(pour(r, 0.42, 1300.0, 0.08, 0.13), 0.6, 0.05).mix(bubbles(r, 0.3, 6, 350.0, 1000.0, 1.1), 0.4, 0.05).mix(patter(r, 0.35, 8, 0.8), 0.25, 0.12).finish(0.16),
        _ => S::zero(0.80).mix(pour(r, 0.75, 640.0, 0.16, 0.22), 1.0, 0.0).mix(S::noise(0.2, r).lp4(520.0).dec(0.008, 0.055), 0.6, 0.02).mix(bubbles(r, 0.5, 8, 220.0, 720.0, 1.2), 0.45, 0.10).finish(0.25) }
}
/// climbing out: a sheet of water comes off the clothes
pub fn climb_out(r: &mut Rng) -> S { S::zero(1.4).mix(pour(r, 0.6, 1100.0, 0.12, 0.2), 0.8, 0.0).mix(S::noise(1.2, r).vbp(0.6, |t| 3300.0 - 1100.0 * t).swell(0.24, 0.12, 0.34), 0.75, 0.05).mix(patter(r, 1.2, 44, 0.9), 0.55, 0.12).mix(cloth(r, 0.4, 1500.0), 0.35, 0.10).finish(0.4) }
/// one or two drops from wet clothes
pub fn drip(r: &mut Rng) -> S { let f = r.range(1050.0, 1900.0); let mut s = S::zero(0.22).mix(sine(0.08, move |t| f * (1.0 + 3.4 * t)).dec(0.0008, 0.012), 1.0, 0.0).mix(S::noise(0.01, r).hp(3000.0).dec(0.0002, 0.0015), 0.35, 0.0); if r.chance(0.4) { let (at, k) = (r.range(0.05, 0.12), r.range(1.1, 1.5)); s = s.mix(sine(0.07, move |t| f * k * (1.0 + 3.0 * t)).dec(0.0008, 0.010), 0.55, at) } s.finish(0.05) }
/// the head comes up again
pub fn surface(r: &mut Rng) -> S { S::zero(0.8).mix(pour(r, 0.5, 1900.0, 0.06, 0.15), 1.0, 0.0).mix(bubbles(r, 0.3, 8, 400.0, 1200.0, 0.7), 0.35, 0.0).mix(patter(r, 0.7, 18, 0.9), 0.5, 0.08).finish(0.25) }
/// water passing the body while swimming
pub fn along(r: &mut Rng) -> S { let l = 4.0; let a = looped(S::pink(l + X, r).hp(140.0).lp(1500.0), X).norm(); let mut ev = vec![]; for _ in 0..34 { let f = r.range(300.0, 1000.0); ev.push((r.f() * l, sine(0.09, move |t| f * (1.0 + 8.0 * t)).dec(0.004, 0.018), r.range(0.15, 0.6))) } a.map(|t, x| x * (0.7 + 0.18 * (t * cyc(5.0, l)).sin() + 0.12 * (t * cyc(11.0, l) + 1.0).sin())).mix(wraps(r, l, ev).cut(l), 0.40, 0.0) }
/// ears under water: pressure, and one's own bubbles
pub fn below(r: &mut Rng) -> S { let l = 5.0; let a = looped(S::pink(l + X, r).hp(38.0).lp4(210.0), X).norm(); let mut ev = vec![]; for _ in 0..30 { let f = r.range(140.0, 520.0); ev.push((r.f() * l, sine(0.12, move |t| f * (1.0 + 6.0 * t)).dec(0.008, 0.026), r.f().powi(2) * 0.8 + 0.08)) } a.map(|t, x| x * (0.8 + 0.2 * (t * cyc(2.0, l)).sin())).mix(wraps(r, l, ev).cut(l), 0.45, 0.0) }
