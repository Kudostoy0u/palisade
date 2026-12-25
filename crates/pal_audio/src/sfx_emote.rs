//! The small noises of a gesture. Quiet, dry and close: somebody 10 m away moves, breathes, snaps two fingers.
use super::*;
/// air through a throat and mouth: `f` the two resonances of the mouth shape
fn air(r: &mut Rng, secs: f32, f: [f32; 2], open: f32) -> S { let n = S::pink(secs, r); n.clone().bp(f[0], 2.2).norm().mix(n.clone().bp(f[1], 3.0).norm(), 0.55, 0.0).mix(n.hp(2600.0).lp(7500.0).norm(), open, 0.0) }
pub fn sleeve(r: &mut Rng) -> S { let l = r.range(0.20, 0.27); S::zero(0.30).mix(cloth(r, l, 3600.0).norm(), 1.0, 0.0).mix(cloth(r, 0.12, 5200.0).norm(), 0.4, 0.05).finish(0.05) }
pub fn pat(r: &mut Rng) -> S { let f = r.range(150.0, 185.0); S::zero(0.20).mix(S::noise(0.08, r).bp(780.0, 0.8).dec(0.001, 0.013).norm(), 0.9, 0.0).mix(thud(f, 0.018, 0.15), 0.8, 0.0).mix(cloth(r, 0.13, 3000.0).norm(), 0.25, 0.01).finish(0.04) }
pub fn thump(r: &mut Rng) -> S { let f = r.range(98.0, 116.0); S::zero(0.26).mix(thud(f, 0.036, 0.22), 1.0, 0.0).mix(S::noise(0.06, r).bp(1150.0, 0.9).dec(0.0005, 0.008).norm(), 0.55, 0.0).mix(thud(f * 2.3, 0.016, 0.1), 0.5, 0.001).finish(0.05) }
pub fn breath(r: &mut Rng) -> S { let k = r.range(0.94, 1.06); air(r, 0.42, [980.0 * k, 2150.0 * k], 0.30).swell(0.27, 0.13, 0.05).finish(0.05) }
pub fn sigh(r: &mut Rng) -> S {
    // the mouth closes slowly while the air runs out; a trace of voice makes it content instead of tired
    let k = r.range(0.95, 1.05); let l = 0.95; let a = air(r, l, [760.0 * k, 1500.0 * k], 0.16).vlp(0.8, |t| 4200.0 - 3000.0 * (t / 0.95)).swell(0.14, 0.07, 0.36); let hum = sine(l, move |t| 172.0 * k * (1.0 - 0.22 * t)).lp(500.0).swell(0.16, 0.07, 0.22); a.norm().mix(hum.norm(), 0.10, 0.0).finish(0.12)
}
pub fn blow(r: &mut Rng) -> S { let k = r.range(0.95, 1.05); S::noise(0.62, r).vbp(0.9, move |t| (1500.0 + 900.0 * (t * 5.0).sin().abs()) * k).norm().mix(S::pink(0.62, r).lp(500.0).norm(), 0.35, 0.0).swell(0.20, 0.10, 0.17).finish(0.08) }
pub fn sip(r: &mut Rng) -> S {
    let l = 0.40; let draw = S::noise(l, r).vbp(2.5, |t| 2300.0 + 2600.0 * t).norm().map(|t, x| x * (0.6 + 0.4 * (TAU * 38.0 * t).sin())).swell(0.17, 0.10, 0.05); let f = r.range(420.0, 520.0);
    S::zero(0.62).mix(draw, 0.7, 0.0).mix(bits(r, 0.22, 7, 1400.0, 3400.0, 4.0), 0.25, 0.05).mix(sine(0.10, move |t| f * (1.0 - 2.6 * t)).dec(0.006, 0.020), 0.55, 0.47).finish(0.05)
}
pub fn cough(r: &mut Rng) -> S {
    let k = r.range(0.94, 1.08); let mut s = S::zero(0.62); for (at, g) in [(0.0, 1.0f32), (0.27, 0.62)] { let b = air(r, 0.24, [620.0 * k, 1350.0 * k], 0.35).hold(0.003, 0.03, 0.045).drive(1.8); let v = osc(0.2, W::Saw, 0.0, move |t| 148.0 * k * (1.0 - 1.1 * t)).bp(640.0 * k, 1.6).hold(0.004, 0.03, 0.035).norm(); s = s.mix(b.norm(), g, at).mix(v, 0.4 * g, at).mix(thud(130.0, 0.018, 0.12), 0.35 * g, at) } s.finish(0.06)
}
pub fn snap(r: &mut Rng) -> S { let f = r.range(1850.0, 2150.0); S::zero(0.14).mix(S::noise(0.05, r).bp(f, 2.4).dec(0.0003, 0.0060).norm(), 1.0, 0.012).mix(thud(330.0, 0.010, 0.05), 0.45, 0.012).mix(S::noise(0.012, r).bp(3200.0, 1.0).dec(0.002, 0.003).norm(), 0.18, 0.0).finish(0.03) }
pub fn stamp(r: &mut Rng) -> S { let f = r.range(84.0, 96.0); S::zero(0.32).mix(thud(f, 0.040, 0.2), 1.0, 0.0).mix(click(r, 1300.0, 1.2), 0.8, 0.0).mix(body(0.08, r, 640.0, &[(1.0, 1.0, 0.009), (2.2, 0.5, 0.006)], 0.05), 0.5, 0.0).mix(bits(r, 0.16, 9, 1600.0, 4200.0, 3.0), 0.16, 0.02).finish(0.06) }
pub fn rope(r: &mut Rng) -> S {
    // strand after strand over the palm: a rasp that starts and stops with the pull
    let l = 0.46; let w = r.range(62.0, 78.0); let rasp = S::noise(l, r).bp(1700.0, 0.7).norm().map(move |t, x| { let u = (t * w * (1.0 - 0.35 * t)).fract(); x * (0.25 + 0.75 * (-u * 5.0).exp()) }).swell(0.15, 0.09, 0.13); rasp.mix(S::noise(l, r).lp4(420.0).norm().swell(0.14, 0.08, 0.12), 0.35, 0.0).finish(0.07)
}
pub fn drip(r: &mut Rng) -> S { let mut s = S::zero(0.72); let mut t = 0.0; for k in 0..4 { let f = r.range(850.0, 1500.0); let g = 1.0 - 0.18 * k as f32; s = s.mix(sine(0.06, move |t| f * (1.0 + 7.0 * t)).dec(0.002, 0.012), 0.7 * g, t + 0.006).mix(S::noise(0.02, r).bp(3600.0, 1.0).dec(0.0004, 0.003).norm(), 0.35 * g, t); t += r.range(0.09, 0.20) } s.finish(0.04) }
// ---------------------------------------------------------------- three gestures with a tune of their own, in pieces: a gesture that is broken off leaves at most one
/// free reed: two tongues a hair apart, the bellows give a little push at the start
fn reed(m: f32, l: f32) -> S { let f = NOTE(m); osc(l, W::Saw, 0.1, move |_| f).mix(osc(l, W::Saw, 0.6, move |_| f * 1.0045), 0.9, 0.0).vlp(0.8, move |t| f * (3.0 + 3.5 * (-t / 0.05).exp())).hp(200.0).map(move |t, x| x * smooth(0.0, 0.014, t) * (1.0 - smooth(l - 0.05, l, t)) * (0.8 + 0.3 * (-t / 0.06).exp())).norm() }
fn string(m: f32, t: f32) -> S { let f = NOTE(m); modal(t * 5.0, &[(f, 1.0, t), (f * 2.0, 0.7, t * 0.62), (f * 3.003, 0.45, t * 0.42), (f * 4.01, 0.25, t * 0.28), (f * 5.02, 0.16, t * 0.2)]).map(|t, x| x * smooth(0.0, 0.0012, t)).norm() }
fn whistle(r: &mut Rng, m: f32, l: f32, trill: f32) -> S { let f = NOTE(m); let p = move |t: f32| f * (1.0 - 0.02 * (-t / 0.02).exp() + 0.004 * smooth(0.15, 0.4, t) * (TAU * 5.6 * t).sin()) * if trill > 0.0 && (t * 11.0).fract() > 0.5 { semis(trill) } else { 1.0 }; sine(l, p).mix(sine(l, move |t| 2.0 * p(t)), 0.10, 0.0).mix(S::noise(l, r).bp(f * 1.1, 3.0).norm(), 0.10, 0.0).map(move |t, x| x * smooth(0.0, 0.02, t) * (1.0 - smooth(l - 0.06, l, t))).norm() }
/// Bilge pump, 2 s: a boot on every beat, the handle between them, the squeezebox on top. The last piece jumps: up at 1.0 s, down at 1.5
pub fn pump_tune(r: &mut Rng, k: usize) -> S {
    let lead: [&[(f32, f32, f32)]; 4] = [&[(0.0, 74.0, 0.23), (0.25, 78.0, 0.23), (0.5, 81.0, 0.35), (0.875, 78.0, 0.12), (1.0, 79.0, 0.23), (1.25, 83.0, 0.23), (1.5, 81.0, 0.45)], &[(0.0, 76.0, 0.23), (0.25, 79.0, 0.23), (0.5, 83.0, 0.35), (0.875, 81.0, 0.12), (1.0, 78.0, 0.23), (1.25, 76.0, 0.23), (1.5, 74.0, 0.45)],
        &[(0.0, 78.0, 0.23), (0.25, 78.0, 0.12), (0.375, 79.0, 0.12), (0.5, 81.0, 0.23), (0.75, 86.0, 0.23), (1.0, 83.0, 0.35), (1.375, 81.0, 0.12), (1.5, 79.0, 0.23), (1.75, 76.0, 0.23)], &[(0.0, 73.0, 0.23), (0.25, 76.0, 0.23), (0.5, 79.0, 0.23), (0.75, 81.0, 0.23), (1.5, 86.0, 0.5)]];
    let low = [[62.0, 67.0], [64.0, 69.0], [62.0, 64.0], [57.0, 62.0]][k]; let mut s = S::zero(2.15); for &(t, m, d) in lead[k] { s = s.mix(reed(m, d), 0.62, t) }
    for b in 0..4 { let t = b as f32 * 0.5; if k == 3 && b == 2 { continue } let f = r.range(118.0, 134.0); s = s.mix(thud(f, 0.03, 0.2), 0.85, t).mix(wood(r, 330.0, 0.12, 0.8), 0.45, t).mix(reed(low[b as usize / 2], 0.16), 0.22, t); if !(k == 3 && b >= 2) { s = s.mix(clack(r, 1.1, 0.7), 0.32, t + 0.25).mix(creak(r, 0.13, 210.0, 280.0), 0.16, t + 0.25) } }
    if k == 3 { let up = S::noise(0.5, r).vbp(1.4, |t| 700.0 + 2400.0 * t).swell(0.32, 0.20, 0.07); s = s.mix(up.norm(), 0.28, 1.0).mix(reed(78.0, 0.5), 0.35, 1.5).mix(reed(74.0, 0.5), 0.35, 1.5).mix(wood(r, 247.0, 0.2, 1.2), 0.6, 1.5) } s.cut(2.15).finish(0.12)
}
/// Bell buoy, 2.4 s: two sways in 6/8, the bell where the foot lands
pub fn buoy_tune(r: &mut Rng, k: usize) -> S {
    let lead: [&[(f32, f32, f32)]; 3] = [&[(0.0, 74.0, 0.38), (0.4, 69.0, 0.18), (0.6, 71.0, 0.38), (1.0, 74.0, 0.18), (1.2, 78.0, 0.58), (1.8, 76.0, 0.5)], &[(0.0, 79.0, 0.38), (0.4, 78.0, 0.18), (0.6, 74.0, 0.38), (1.0, 71.0, 0.18), (1.2, 76.0, 0.58), (1.8, 73.0, 0.5)], &[(0.0, 74.0, 0.18), (0.2, 76.0, 0.18), (0.4, 78.0, 0.18), (0.6, 81.0, 0.38), (1.0, 76.0, 0.18), (1.2, 74.0, 1.1)]];
    let chord = [[(62.0, 66.0), (59.0, 66.0)], [(67.0, 71.0), (69.0, 73.0)], [(66.0, 69.0), (62.0, 69.0)]][k]; let mut s = S::zero(2.55); for &(t, m, d) in lead[k] { s = s.mix(reed(m, d).lp(2600.0), 0.50, t) }
    for (i, c) in chord.iter().enumerate() { let t = i as f32 * 1.2; let f = NOTE(D5) * if i == 0 { 1.0 } else { 0.749 }; s = s.mix(bell(f, 0.32, 0.8), 0.75, t).mix(thud(105.0, 0.03, 0.2), 0.4, t).mix(reed(c.0, 0.95).lp(1500.0), 0.22, t).mix(reed(c.1, 0.95).lp(1500.0), 0.22, t); for e in [0.4, 1.0] { s = s.mix(wood(r, 520.0, 0.08, 0.6), 0.22, t + e) } } s.cut(2.55).finish(0.15)
}
/// Sandpiper, 1.6 s: quick plucked feet (A, C), then two hops back and one leg up over running water (B, D)
pub fn piper_tune(r: &mut Rng, k: usize) -> S {
    let mut s = S::zero(1.75); let run: [[f32; 8]; 2] = [[86.0, 83.0, 81.0, 78.0, 81.0, 83.0, 86.0, 90.0], [88.0, 86.0, 83.0, 79.0, 83.0, 86.0, 88.0, 91.0]];
    if k % 2 == 0 { for (i, m) in run[k / 2].iter().enumerate() { let t = i as f32 * 0.2; s = s.mix(string(*m, 0.10), if i % 2 == 0 { 0.8 } else { 0.6 }, t).mix(bits(r, 0.05, 4, 2600.0, 6000.0, 2.0), 0.18, t); if i % 4 == 0 { s = s.mix(string([62.0, 69.0, 64.0, 67.0][k + i / 4], 0.16), 0.5, t) } } s = s.mix(whistle(r, [78.0, 79.0][k / 2] + 12.0, 0.36, 0.0), 0.16, 1.2) }
    else { let c = [[69.0, 74.0, 78.0], [69.0, 73.0, 79.0]][k / 2]; for (i, t) in [0.0f32, 0.4].into_iter().enumerate() { for (j, m) in c.iter().enumerate() { s = s.mix(string(*m + if i == 1 { [0.0, 0.0, 3.0][j] } else { 0.0 }, 0.13), 0.55, t + j as f32 * 0.008) } s = s.mix(thud(170.0, 0.018, 0.1), 0.35, t) }
        s = s.mix(whistle(r, [93.0, 86.0][k / 2], 0.78, if k == 1 { 2.0 } else { 0.0 }), 0.34, 0.8); let mut t = 0.84; while t < 1.55 { let f = r.range(500.0, 1100.0); s = s.mix(sine(0.09, move |x| f * (1.0 + 4.0 * x)).dec(0.004, 0.018), 0.20, t); t += r.range(0.045, 0.10) } s = s.mix(S::noise(0.8, r).vbp(1.0, |t| 1900.0 - 900.0 * t).swell(0.35, 0.2, 0.25).norm(), 0.10, 0.8); if k == 3 { s = s.mix(string(74.0, 0.3), 0.6, 0.8).mix(string(62.0, 0.35), 0.5, 0.8) } } s.cut(1.75).finish(0.12)
}
