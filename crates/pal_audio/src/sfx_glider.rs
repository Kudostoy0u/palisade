//! What the nine gliders are made of. Each opening is the snap all share, one of three bodies (cloth, ribs, metal) and one detail of its own.
//! Time 0 here is 0.05 s after the pull (`GliderOpen`); the shape unfolds until 0.36, cracks a little past open and rests at 0.56.
use super::*;

const TIMBER: [(f32, f32, f32); 5] = [(1.0, 1.0, 0.036), (2.31, 0.75, 0.024), (3.87, 0.5, 0.015), (5.63, 0.34, 0.010), (8.2, 0.2, 0.006)];

/// Ribs spring into their notches along the wing, a taut skin booms once behind them.
pub fn ribs(r: &mut Rng) -> S {
    let boom = S::noise(0.5, r).vlp(0.8, |t| 260.0 + 900.0 * (-t / 0.07).exp()).hold(0.05, 0.05, 0.08).drive(1.8).hp(90.0);
    let mut s = S::zero(1.0).mix(boom, 0.9, 0.0).mix(sine(0.5, |t| 64.0 + 30.0 * (-t / 0.07).exp()).hold(0.04, 0.05, 0.10).drive(2.0), 0.35, 0.0);
    for i in 0..7 { let u = i as f32 / 6.0; let k = 1.25 - 0.35 * u + r.range(-0.04, 0.04); s = s.mix(clack(r, k, 1.0), 0.42 - 0.16 * u, 0.02 + 0.30 * u * u.sqrt()) }
    s.mix(body(0.4, r, 240.0, &TIMBER, 0.05), 0.60, 0.36).mix(creak(r, 0.22, 150.0, 210.0), 0.22, 0.37).finish(0.3)
}
/// A frame of tubes unfolds: hinges, two locks, the whole of it hums shortly.
pub fn metal(r: &mut Rng) -> S {
    let gust = S::noise(0.5, r).vlp(0.8, |t| 280.0 + 1100.0 * (-t / 0.07).exp()).hold(0.05, 0.05, 0.09).drive(1.6).hp(90.0);
    let mut s = S::zero(1.05).mix(gust, 0.8, 0.0).mix(sine(0.5, |t| 70.0 + 26.0 * (-t / 0.07).exp()).hold(0.04, 0.05, 0.10).drive(2.0), 0.30, 0.0);
    for (t, f, g) in [(0.03, 520.0, 0.35), (0.12, 440.0, 0.30), (0.24, 610.0, 0.38), (0.36, 390.0, 0.60)] { s = s.mix(body(0.35, r, f, &PLATE, 0.05).map(|t, x| x * (-t / 0.09).exp()), g, t) }
    s.mix(creak(r, 0.25, 420.0, 640.0), 0.14, 0.08).finish(0.3)
}
/// 4: the bell of the canopy rings once, softly
pub fn bell_once(r: &mut Rng) -> S { let f = r.range(655.0, 665.0); S::zero(1.45).mix(bell(f, 0.36, 0.55).lp(3600.0), 1.0, 0.36).finish(0.6) }
/// 2: loose rags beat in the wind until they are taut
pub fn tatters(r: &mut Rng) -> S { let mut s = S::zero(0.95); let mut t = 0.0; let mut gap = 0.034; while t < 0.40 { let c = cloth(r, 0.07, 1900.0); s = s.mix(c, 0.8 * (1.0 - 0.9 * t), t); t += gap * r.range(0.75, 1.3); gap *= 1.12 } s.finish(0.2) }
/// 8: a stiff skin with frost on it: a dry crackle runs from the middle outwards
pub fn frost(r: &mut Rng) -> S { S::zero(0.9).mix(chips(r, 0.40, 40, 4200.0, 9000.0), 0.7, 0.02).mix(S::noise(0.5, r).bp(6000.0, 0.8).swell(0.08, 0.05, 0.12), 0.22, 0.0).finish(0.2) }
/// 3: clay tiles settle one over the other
pub fn tiles(r: &mut Rng) -> S { let mut s = S::zero(1.1); for i in 0..11 { let u = i as f32 / 10.0; let f = r.range(820.0, 1350.0); s = s.mix(body(0.12, r, f, &[(1.0, 1.0, 0.020), (1.83, 0.6, 0.012), (3.1, 0.35, 0.006)], 0.06), (0.9 - 0.5 * u) * r.range(0.7, 1.0), 0.02 + 0.50 * u.powf(0.8) + r.range(0.0, 0.02)) } s.finish(0.2) }
/// 7: a deck chair falls into its notch: clack, clack, and the canvas goes tight
pub fn chair(r: &mut Rng) -> S { S::zero(0.95).mix(wooden(r, 300.0), 0.8, 0.05).mix(wooden(r, 380.0), 0.7, 0.21).mix(wooden(r, 255.0), 1.0, 0.36).mix(cloth(r, 0.10, 2400.0), 0.5, 0.38).finish(0.2) }
/// 9: a fan opens rib by rib, faster and faster, each a little higher
pub fn fan(r: &mut Rng) -> S { let mut s = S::zero(0.95); for i in 0..15 { let u = i as f32 / 14.0; let t = 0.01 + 0.35 * u.powf(0.72); s = s.mix(wooden(r, 420.0 * 2f32.powf(0.8 * u)), 0.55 + 0.35 * u, t).mix(cloth(r, 0.035, 5200.0), 0.22, t + 0.006) } s.finish(0.2) }
/// 5: two wheels catch the wind and spin up, one a little behind the other
pub fn wheels(r: &mut Rng) -> S {
    let l = 1.45; let mut s = S::zero(l);
    for (from, top, g) in [(0.0f32, 27.0f32, 1.0f32), (0.09, 24.0, 0.8)] { let mut turn = 0.0; let n = ns(l - from); let air = S::noise(l - from, r).bp(1300.0, 1.2); let mut o = Vec::with_capacity(n);
        for (i, x) in air.0.iter().enumerate() { let t = i as f32 / 48_000.0; turn += top * smooth(0.0, 0.45, t) / 48_000.0; let blade = 0.5 + 0.5 * (TAU * turn).sin(); o.push(x * blade * blade * smooth(0.0, 0.3, t) * (1.0 - smooth(0.60, 1.25, t))) } s = s.mix(S(o).norm(), 0.7 * g, from) }
    s.mix(sine(l, |t| 190.0 + 330.0 * smooth(0.0, 0.45, t)).swell(0.40, 0.2, 0.25), 0.05, 0.0).finish(0.3)
}
/// 6: small panes knock in their lead
pub fn panes(r: &mut Rng) -> S { let mut s = S::zero(1.0); for i in 0..9 { let f = r.range(1900.0, 3300.0); s = s.mix(body(0.25, r, f, &[(1.0, 1.0, 0.050), (2.32, 0.5, 0.022), (4.1, 0.25, 0.010)], 0.05), r.range(0.4, 1.0) * (1.0 - 0.05 * i as f32), 0.03 + 0.055 * i as f32 + r.range(0.0, 0.02)) } s.finish(0.3) }
fn wooden(r: &mut Rng, f: f32) -> S { body(0.14, r, f, &TIMBER, 0.05).mix(click(r, 2200.0, 0.8), 0.25, 0.0) }
