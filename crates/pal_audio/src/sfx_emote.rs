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
