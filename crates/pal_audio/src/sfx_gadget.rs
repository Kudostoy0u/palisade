//! Things that move people: the grappler, the launch pad, trampolines, blowholes. And the driftwood fire that mends them.
use super::{water::patter, *};
/// a gas charge throws the claw; the drum runs free behind it
pub fn shot(r: &mut Rng) -> S {
    let l = 0.85; let f = r.range(150.0, 168.0); let line = S::noise(l, r).vbp(2.2, |t| 1500.0 + 1500.0 * (-t / 0.25).exp()).map(|t, x| x * (0.55 + 0.45 * (TAU * (70.0 - 30.0 * t) * t).sin())).swell(0.10, 0.05, 0.30);
    S::zero(l).mix(S::noise(0.12, r).vlp(0.9, |t| 900.0 + 7000.0 * (-t / 0.012).exp()).dec(0.0003, 0.022).drive(2.0), 1.0, 0.0).mix(thud(f, 0.030, 0.2), 0.9, 0.0).mix(S::noise(0.3, r).bp(3800.0, 0.8).dec(0.004, 0.055), 0.35, 0.012).mix(clack(r, 1.1, 0.8), 0.35, 0.002).mix(line.norm(), 0.30, 0.02).finish(0.12)
}
/// three steel claws close on something solid
pub fn bite(r: &mut Rng) -> S { let mut s = S::zero(0.55).mix(thud(128.0, 0.028, 0.2), 0.8, 0.0); for k in 0..3 { let t = 0.011 * k as f32 + r.range(0.0, 0.004); let c = clack(r, 0.95 + 0.16 * k as f32, 1.5); s = s.mix(c, 0.9 - 0.2 * k as f32, t) } s.mix(modal(0.4, &[(1310.0, 1.0, 0.060), (2170.0, 0.6, 0.040), (3420.0, 0.3, 0.022)]), 0.22, 0.004).mix(creak(r, 0.16, 520.0, 760.0), 0.20, 0.07).finish(0.1) }
/// nothing there: the line whips back and the claw knocks into its seat
pub fn miss(r: &mut Rng) -> S { S::zero(0.62).mix(S::noise(0.45, r).vbp(1.8, |t| 700.0 + 3600.0 * smooth(0.0, 0.34, t)).swell(0.30, 0.16, 0.05).norm(), 0.75, 0.0).mix(clack(r, 0.8, 1.1), 0.9, 0.38).mix(thud(170.0, 0.020, 0.12), 0.5, 0.381).finish(0.1) }
/// the pawl jumps out and the line goes slack
pub fn off(r: &mut Rng) -> S { S::zero(0.42).mix(clack(r, 1.3, 0.9), 1.0, 0.0).mix(S::noise(0.28, r).vbp(2.4, |t| 2600.0 - 3600.0 * t).dec(0.004, 0.055).norm(), 0.42, 0.012).mix(clack(r, 0.9, 0.7), 0.45, 0.075).finish(0.08) }
/// a strong little motor on a steel drum: gears, a pawl, the line biting into its own turns
pub fn winch(r: &mut Rng) -> S {
    let l = 2.0; let hum = S::zero(l).map(|t, _| { let a = t * cyc(118.0, l); (a.sin() + 0.7 * (2.0 * a).sin() + 0.45 * (3.0 * a + 0.4).sin() + 0.3 * (7.0 * a).sin()) * (0.82 + 0.18 * (t * cyc(19.0, l)).sin()) }).drive(1.6).norm();
    let whine = S::zero(l).map(|t, _| (t * cyc(944.0, l) + 0.5 * (t * cyc(19.0, l)).sin()).sin() * (0.8 + 0.2 * (t * cyc(6.0, l)).sin())); let rub = looped(S::noise(l + X, r).bp(1700.0, 0.9), X).norm();
    let mut ev = vec![]; for k in 0..38 { let c = clack(r, 1.25, 0.5); ev.push((k as f32 / 19.0 + 0.004, c, if k % 2 == 0 { 0.8 } else { 0.55 })) } hum.map(|_, x| x * 0.42).mix(whine, 0.20, 0.0).mix(rub, 0.42, 0.0).mix(wraps(r, l, ev).norm(), 0.75, 0.0)
}
/// flat steel dish on the ground, three feet snap out, the charge settles
pub fn pad_set(r: &mut Rng) -> S { let mut s = S::zero(0.9).mix(thud(104.0, 0.040, 0.3), 1.0, 0.0).mix(body(0.5, r, 240.0, &PLATE, 0.05), 0.35, 0.0); for k in 0..3 { let c = clack(r, 0.85 + 0.06 * k as f32, 0.9); s = s.mix(c, 0.6, 0.12 + 0.07 * k as f32) } s.mix(S::noise(0.4, r).vbp(1.4, |t| 500.0 + 1700.0 * t).swell(0.24, 0.14, 0.05).norm(), 0.22, 0.32).mix(clack(r, 1.2, 0.7), 0.4, 0.60).finish(0.15) }
/// compressed air under a steel lid, all at once
pub fn pad_throw(r: &mut Rng) -> S {
    let l = 1.05; let f = r.range(58.0, 64.0); let rush = S::noise(l, r).vbp(0.8, |t| 480.0 + 1500.0 * smooth(0.0, 0.45, t)).swell(0.07, 0.03, 0.30);
    S::zero(l).mix(sine(0.5, move |t| f * (1.0 + 1.9 * (-t / 0.022).exp())).hold(0.001, 0.02, 0.085).drive(1.8), 1.0, 0.0).mix(S::noise(0.3, r).vlp(0.8, |t| 380.0 + 4600.0 * (-t / 0.020).exp()).dec(0.0005, 0.050).drive(2.2), 0.8, 0.0).mix(body(0.6, r, 205.0, &PLATE, 0.05), 0.30, 0.003).mix(rush.norm(), 0.42, 0.01).finish(0.3)
}
pub fn pad_break(r: &mut Rng) -> S { S::zero(1.1).mix(clack(r, 0.45, 2.0), 0.9, 0.0).mix(body(0.8, r, 230.0, &PLATE, 0.12), 0.8, 0.0).mix(thud(90.0, 0.04, 0.25), 0.7, 0.0).mix(S::noise(0.8, r).vbp(0.9, |t| 3600.0 - 2500.0 * t).dec(0.002, 0.13).norm(), 0.45, 0.01).mix(chips(r, 0.8, 16, 900.0, 3400.0), 0.35, 0.06).finish(0.25) }
/// canvas takes the weight, forty springs give it back
pub fn bounce(r: &mut Rng) -> S {
    let l = 1.0; let f = r.range(74.0, 84.0); let mut s = S::zero(l).mix(sine(0.5, move |t| f * (1.0 - 0.30 * (-t / 0.05).exp() + 0.9 * smooth(0.05, 0.22, t))).hold(0.006, 0.05, 0.10), 1.0, 0.0).mix(cloth(r, 0.22, 1700.0).norm(), 0.40, 0.0);
    for _ in 0..9 { let (k, t) = (r.range(330.0, 720.0), r.range(0.03, 0.13)); let w = r.range(13.0, 19.0); s = s.mix(osc(0.6, W::Tri, 0.0, move |x| k * (1.0 + 0.035 * (TAU * w * x).sin() * (-x / 0.18).exp())).dec(0.002, 0.095), 0.075, t) } s.mix(creak(r, 0.2, 420.0, 610.0), 0.16, 0.10).finish(0.25)
}
/// The sea comes up a stone throat: deep bubbles, closer and closer together. Step back or stand on it
pub fn gurgle(r: &mut Rng) -> S {
    let l = 1.45; let mut s = S::zero(l).mix(S::noise(l, r).vlp(1.1, |t| 130.0 + 330.0 * t * t).swell(1.3, 0.75, 0.10).norm(), 0.55, 0.0); let mut t = 0.0; while t < l - 0.12 { let u = t / l; let f = r.range(105.0, 210.0) * (1.0 + 0.9 * u); let d = 0.045 - 0.015 * u; s = s.mix(sine(0.2, move |x| f * (1.0 + 3.2 * x)).dec(0.006, d), (0.45 + 0.55 * u) * r.range(0.7, 1.0), t); t += (0.15 - 0.10 * u) * r.range(0.7, 1.3) }
    s.mix(patter(r, 0.7, 12, 1.0), 0.18, 0.7).finish(0.06)
}
/// and out it goes: a column of water, twenty metres up, then rain on the rock
pub fn jet(r: &mut Rng) -> S {
    let l = 1.48; let roar = S::noise(l, r).vbp(0.55, |t| 900.0 + 700.0 * (-t / 0.10).exp()).map(|t, x| x * smooth(0.0, 0.035, t) * (1.0 - 0.75 * smooth(0.85, 1.35, t))); let deep = S::noise(l, r).lp4(170.0).hp(36.0).map(|t, x| x * smooth(0.0, 0.03, t) * (1.0 - smooth(0.7, 1.25, t)));
    S::zero(l).mix(thud(52.0, 0.09, 0.4), 0.9, 0.0).mix(roar.norm(), 1.0, 0.0).mix(deep.norm(), 0.75, 0.0).mix(S::noise(l, r).hp(3600.0).swell(0.45, 0.25, 0.55).norm(), 0.20, 0.0).mix(patter(r, 0.6, 30, 1.0), 0.35, 0.85).drive(1.3).finish(0.12)
}
/// two strokes of a flint, then dry wood catches
pub fn light(r: &mut Rng) -> S { let mut s = S::zero(1.35); for t in [0.0f32, 0.19] { let k = S::noise(0.07, r).vbp(1.6, |x| 3200.0 + 26_000.0 * x).hold(0.002, 0.02, 0.012).norm(); s = s.mix(k, 0.65, t).mix(clack(r, 1.7, 0.4), 0.35, t) } s.mix(S::noise(0.9, r).vlp(0.7, |t| 260.0 + 900.0 * smooth(0.0, 0.3, t)).swell(0.30, 0.13, 0.32).norm(), 0.75, 0.30).mix(snaps(r, 0.8, 12, 1100.0), 0.5, 0.45).finish(0.3) }
/// A small friendly fire: low breath, dry crackle, no roar
pub fn campfire(r: &mut Rng) -> S {
    let l = 6.0; let breath = looped(S::pink(l + X, r).lp(420.0).hp(70.0), X).norm().map(|t, x| x * (0.75 + 0.25 * (t * cyc(0.5, l)).sin())); let hiss = looped(S::noise(l + X, r).bp(4200.0, 0.6), X).norm();
    let mut ev = vec![]; for _ in 0..64 { let f = r.range(900.0, 2600.0); let g = r.f().powi(3) * 0.9 + 0.08; let w = wood(r, f, 0.05, 0.4).mix(click(r, 2600.0, 0.6), 0.5, 0.0); ev.push((r.f() * l, w, g)) } breath.mix(hiss, 0.07, 0.0).mix(wraps(r, l, ev).norm(), 0.85, 0.0)
}
