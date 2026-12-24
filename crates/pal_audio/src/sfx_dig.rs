//! Buried survey caches: a pick in soft ground, the tin below it, the chart inside.
use super::*;
/// the point goes in, crumbs run back into the hole
pub fn dig(r: &mut Rng) -> S { let f = r.range(120.0, 150.0); S::zero(0.65).mix(thud(f, 0.026, 0.14), 1.0, 0.0).mix(S::noise(0.12, r).bp(780.0, 0.7).dec(0.002, 0.026), 1.0, 0.0).mix(bits(r, 0.4, 24, 900.0, 3200.0, 5.0), 0.45, 0.06).mix(S::noise(0.2, r).bp(1300.0, 0.8).swell(0.05, 0.03, 0.05), 0.35, 0.10).finish(0.15) }
/// hollow metal under a hand of earth
pub fn tin(r: &mut Rng) -> S { let f = r.range(385.0, 415.0); S::zero(0.8).mix(body(0.6, r, f, &PLATE, 0.05).map(|t, x| x * (-t / 0.11).exp()), 1.0, 0.0).mix(thud(170.0, 0.024, 0.12), 0.6, 0.0).mix(clack(r, 0.9, 1.0), 0.5, 0.0).mix(bits(r, 0.35, 14, 1000.0, 3200.0, 5.0), 0.25, 0.07).finish(0.2) }
/// pops out of the ground, rattles once, the lid springs
pub fn cache(r: &mut Rng) -> S { let a = body(0.4, r, 520.0, &PLATE, 0.05).map(|t, x| x * (-t / 0.06).exp()); S::zero(1.2).mix(S::noise(0.25, r).bp(620.0, 0.7).swell(0.05, 0.03, 0.06), 0.9, 0.0).mix(bits(r, 0.4, 18, 900.0, 3000.0, 5.0), 0.35, 0.04).mix(a, 0.7, 0.22).mix(clack(r, 1.3, 0.9), 0.9, 0.40).mix(creak(r, 0.22, 210.0, 330.0), 0.35, 0.42).mix(bell(NOTE(D5), 0.16, 0.6), 0.45, 0.55).mix(bell(NOTE(A5), 0.18, 0.6), 0.45, 0.65).finish(0.35) }
/// stiff paper opens in two pulls
pub fn chart(r: &mut Rng) -> S { let p = |r: &mut Rng, l: f32| bits(r, l, 40, 1500.0, 6000.0, 3.0).mix(S::noise(l, r).vbp(0.8, move |t| 1700.0 + 2200.0 * t / l).swell(l * 0.45, l * 0.22, l * 0.18), 0.9, 0.0); let (a, b) = (p(r, 0.28), p(r, 0.36)); S::zero(0.95).mix(a, 0.8, 0.0).mix(b, 1.0, 0.26).mix(thud(230.0, 0.010, 0.06), 0.3, 0.60).mix(bell(NOTE(A5), 0.12, 0.4), 0.16, 0.60).finish(0.2) }
