//! The end of a match: surveyors' stakes, a ratcheting rank pole, and the four-knock motif (long, short, short, long).
use super::*;
/// a stake is knocked in where one fell: short, dry
pub fn place(r: &mut Rng) -> S { let f = r.range(236.0, 252.0); S::zero(0.34).mix(wood(r, f * 0.62, 0.14, 0.4), 0.55, 0.0).mix(wood(r, f, 0.22, 0.75), 1.0, 0.085).mix(thud(118.0, 0.022, 0.12), 0.7, 0.085).mix(click(r, 1700.0, 1.0), 0.4, 0.085).finish(0.08) }
/// a tag slides in along a rail
pub fn tag(r: &mut Rng) -> S { S::zero(0.24).mix(slide(r, 0.13, 1500.0, 2700.0), 0.6, 0.0).mix(clack(r, 1.6, 0.4), 0.45, 0.115).finish(0.06) }
/// one line lands and the pole climbs a few teeth with it; everything is over within the 0.18 s to the next line, apart from a quiet ring
pub fn line(r: &mut Rng) -> S { let mut s = S::zero(0.30).mix(wood(r, NOTE(D5), 0.10, 0.5), 1.0, 0.0).mix(click(r, 2300.0, 1.0), 0.35, 0.0).mix(bell(NOTE(D6), 0.030, 0.5), 0.22, 0.002); for k in 0..5 { let f = r.range(1.9, 2.2); s = s.mix(clack(r, f, 0.4), 0.13 + 0.01 * k as f32, 0.035 + 0.026 * k as f32) } s.finish(0.07) }
pub fn done(r: &mut Rng) -> S { S::zero(0.75).mix(wood(r, NOTE(D4), 0.25, 0.9), 1.0, 0.0).mix(thud(98.0, 0.034, 0.2), 0.6, 0.0).mix(clack(r, 0.9, 0.7), 0.35, 0.0).mix(bell(NOTE(D5), 0.10, 0.5), 0.30, 0.004).mix(bell(NOTE(A5), 0.09, 0.4), 0.18, 0.010).finish(0.25) }
/// the pole locks, the plate is stamped at 0.12 s, light runs up over half a second, and the motif answers. `step` > 0 = the next rank within the same count:
/// only the last short-long of the motif, each time one chord note higher
pub fn rank(r: &mut Rng, step: usize) -> S {
    let first = step == 0; let l = if first { 1.48 } else { 1.05 }; let hit = |r: &mut Rng| S::zero(0.5).mix(thud(76.0, 0.05, 0.3), 1.0, 0.0).mix(body(0.4, r, 430.0, &PLATE, 0.05).map(|t, x| x * (-t / 0.09).exp()), 0.5, 0.0).mix(clack(r, 0.7, 1.0), 0.8, 0.0);
    let knock = |r: &mut Rng, m: f32, t: f32| S::zero(1.0).mix(wood(r, NOTE(m - 12.0), 0.2, 0.9), 0.8, 0.0).mix(bell(NOTE(m), t, 0.8), 0.8, 0.0).mix(brass(NOTE(m - 12.0), t * 4.0), 0.5, 0.0);
    let shine = S::noise(0.55, r).vbp(1.4, |t| 1500.0 * (1.0 + 7.0 * (t / 0.5).min(1.0))).swell(0.42, 0.18, 0.06); let mut s = S::zero(l).mix(clack(r, 1.0, 1.0), 0.6, 0.0).mix(hit(r), if first { 1.0 } else { 0.7 }, if first { 0.12 } else { 0.05 }).mix(shine, if first { 0.16 } else { 0.10 }, if first { 0.14 } else { 0.06 });
    let notes: &[(f32, f32, f32)] = match step { 0 => &[(0.16, A5, 0.10), (0.46, A5, 0.05), (0.61, D6, 0.05), (0.76, FS6, 0.15)], 1 => &[(0.12, D6, 0.05), (0.27, A6, 0.12)], _ => &[(0.12, FS6, 0.05), (0.27, D7, 0.12)] };
    for &(t, m, d) in notes { let k = knock(r, m, d); s = s.mix(k, if d > 0.08 { 0.75 } else { 0.55 }, t) } if first { s = s.mix(bell(NOTE(D5), 0.14, 0.6), 0.4, 0.76) } s.finish(0.35)
}
/// the words of the win land: a big stake, an open fifth ringing under the music, dust of brightness
pub fn win_line(r: &mut Rng) -> S { let hum = brass(NOTE(D4 - 12.0), 1.3).mix(brass(NOTE(A4 - 12.0), 1.3), 0.7, 0.0).mix(brass(NOTE(D4), 1.2), 0.5, 0.0); let air = S::noise(1.0, r).vbp(1.0, |t| 5200.0 - 2600.0 * t).swell(0.06, 0.03, 0.26); S::zero(1.48).mix(thud(62.0, 0.09, 0.5), 1.0, 0.0).mix(wood(r, NOTE(D4 - 12.0), 0.35, 1.3), 0.9, 0.0).mix(hum, 0.55, 0.01).mix(bell(NOTE(D5), 0.20, 0.6), 0.4, 0.01).mix(bell(NOTE(A5), 0.18, 0.5), 0.3, 0.02).mix(air, 0.22, 0.0).finish(0.45) }
/// a named place: two notes on wood and glass, as if someone read the sign aloud
pub fn arrive(r: &mut Rng) -> S { S::zero(1.1).mix(wood(r, NOTE(A4), 0.2, 1.0), 0.7, 0.0).mix(bell(NOTE(A5), 0.12, 0.4), 0.45, 0.002).mix(wood(r, NOTE(D5), 0.2, 1.0), 0.7, 0.19).mix(bell(NOTE(D6), 0.18, 0.4), 0.45, 0.192).finish(0.35) }
