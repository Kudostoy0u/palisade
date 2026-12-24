//! What rooms are full of: small containers being searched, and the second layer when furniture comes apart (the crack itself is `ObjectDestroyed`).
use super::*;
const GLASSY: [(f32, f32, f32); 4] = [(1.0, 1.0, 0.045), (2.32, 0.6, 0.028), (4.25, 0.35, 0.016), (6.63, 0.2, 0.009)];
/// `n` things touched one after another over 0.85 s, busier in the middle; any of them may be the last
fn rummage(r: &mut Rng, n: usize, f: impl Fn(&mut Rng) -> S) -> S { let mut s = S::zero(1.0).mix(cloth(r, 0.4, 2000.0), 0.22, 0.02).mix(cloth(r, 0.35, 2300.0), 0.2, 0.5); for k in 0..n { let t = (k as f32 + r.range(0.1, 0.8)) / n as f32 * 0.82; let g = r.range(0.45, 1.0); let x = f(r); s = s.mix(x, g, t) } s.finish(0.1) }
/// 0 fridge (bottles), 1 till (coins), 2 tool bag, 3 cool box (ice)
pub fn search(r: &mut Rng, what: usize) -> S {
    match what {
        0 => rummage(r, 7, |r| { let f = r.range(1250.0, 2500.0); body(0.2, r, f, &GLASSY, 0.04).mix(click(r, 3200.0, 1.0), 0.3, 0.0) }),
        1 => rummage(r, 13, |r| { let f = r.range(3300.0, 6200.0); body(0.08, r, f, &[(1.0, 1.0, 0.014), (1.47, 0.8, 0.010), (2.09, 0.5, 0.007)], 0.05) }),
        2 => rummage(r, 8, |r| { if r.chance(0.7) { let k = r.range(0.8, 1.6); clack(r, k, 1.3) } else { let f = r.range(700.0, 1100.0); body(0.2, r, f, &PLATE, 0.05).map(|t, x| x * (-t / 0.04).exp()) } }),
        _ => rummage(r, 9, |r| bits(r, 0.10, 7, 1700.0, 5200.0, 4.0).mix(thud(210.0, 0.010, 0.06), 0.35, 0.0)) }
}
/// fridge seal and shelf rattle; drawer with its bell; buckle and flap; lid off and ice settling
pub fn opened(r: &mut Rng, what: usize) -> S {
    match what {
        0 => { let b = search(r, 0).cut(0.4); S::zero(0.75).mix(S::noise(0.12, r).bp(700.0, 0.8).dec(0.004, 0.022), 1.0, 0.0).mix(thud(120.0, 0.022, 0.1), 0.7, 0.0).mix(S::noise(0.4, r).bp(420.0, 0.7).swell(0.12, 0.05, 0.10), 0.5, 0.03).mix(b, 0.35, 0.12).finish(0.2) }
        1 => { let f = r.range(2050.0, 2150.0); S::zero(1.1).mix(clack(r, 1.1, 0.9), 0.9, 0.0).mix(bell(f, 0.16, 0.5), 0.45, 0.012).mix(slide(r, 0.18, 900.0, 1900.0), 0.5, 0.03).mix(thud(150.0, 0.020, 0.1), 0.7, 0.21).mix(chips(r, 0.25, 9, 3200.0, 6000.0), 0.3, 0.21).finish(0.3) }
        2 => S::zero(0.6).mix(clack(r, 1.7, 0.6), 0.9, 0.0).mix(clack(r, 1.45, 0.6), 0.7, 0.09).mix(cloth(r, 0.35, 2600.0), 0.8, 0.10).mix(clack(r, 0.9, 1.2), 0.3, 0.30).finish(0.15),
        _ => S::zero(0.75).mix(thud(230.0, 0.016, 0.1), 0.8, 0.0).mix(S::noise(0.2, r).bp(1100.0, 0.7).dec(0.004, 0.03), 0.8, 0.0).mix(bits(r, 0.5, 20, 1500.0, 5000.0, 5.0), 0.6, 0.08).finish(0.2) }
}
/// parts landing: first a clump, then stragglers, still after about 0.9 s
fn falling(r: &mut Rng, n: usize, l: f32, f: impl Fn(&mut Rng) -> S) -> S { let mut s = S::zero(l + 0.35); for k in 0..n { let u = (k as f32 + r.f()) / n as f32; let t = 0.05 + l * u.powf(1.5); let g = r.range(0.5, 1.0) * (1.0 - 0.55 * u); let x = f(r); s = s.mix(x, g, t) } s.finish(0.15) }
pub fn broke(r: &mut Rng, what: usize) -> S {
    match what {
        0 => falling(r, 9, 0.75, |r| { let f = r.range(210.0, 520.0); wood(r, f, 0.16, 0.7) }).mix(snaps(r, 0.25, 6, 430.0), 0.6, 0.0),
        1 => { let g = glass(r, 0.4, 10); falling(r, 13, 0.75, |r| { let f = r.range(1500.0, 3900.0); body(0.10, r, f, &[(1.0, 1.0, 0.016), (1.83, 0.8, 0.010), (3.1, 0.5, 0.006)], 0.08).mix(S::noise(0.01, r).hp(2500.0).dec(0.0002, 0.0015), 0.4, 0.0) }).mix(g, 0.3, 0.0) }
        2 => { let a = rustle(r, 0.6, 12); let c = rustle(r, 0.45, 8); falling(r, 7, 0.55, |r| { let f = r.range(95.0, 170.0); thud(f, 0.024, 0.12).mix(S::noise(0.06, r).bp(900.0, 0.7).dec(0.001, 0.010), 0.7, 0.0) }).mix(a, 0.35, 0.08).mix(c, 0.25, 0.45) }
        3 => falling(r, 11, 0.85, |r| { if r.chance(0.55) { let f = r.range(620.0, 1500.0); body(0.16, r, f, &PLATE, 0.06).map(|t, x| x * (-t / 0.035).exp()) } else { let f = r.range(150.0, 300.0); thud(f, 0.014, 0.08).mix(S::noise(0.04, r).bp(1300.0, 0.7).dec(0.0008, 0.007), 0.6, 0.0) } }),
        4 => { let t = cloth(r, 0.3, 3200.0); let b = bits(r, 0.5, 16, 900.0, 2600.0, 6.0); S::zero(0.95).mix(thud(105.0, 0.045, 0.2), 0.9, 0.0).mix(t, 1.0, 0.01).mix(modal(0.4, &[(310.0, 1.0, 0.07), (467.0, 0.6, 0.05), (742.0, 0.4, 0.03)]).map(|t, x| x * (1.0 + 0.5 * (TAU * 21.0 * t).sin())), 0.35, 0.04).mix(b, 0.15, 0.15).finish(0.25) }
        5 => { let g = glass(r, 0.6, 18); let z = grains(0.7, r, 12, 1.6, |r, _| S::noise(0.02, r).hp(3000.0).dec(0.0002, 0.003).g(r.f() + 0.2)); S::zero(1.0).mix(thud(150.0, 0.030, 0.15), 0.9, 0.0).mix(S::noise(0.06, r).hp(1500.0).dec(0.0002, 0.008), 0.9, 0.0).mix(g, 0.6, 0.01).mix(z, 0.55, 0.08).finish(0.25) }
        6 => { let c = body(0.4, r, 480.0, &PLATE, 0.05).map(|t, x| x * (-t / 0.07).exp()); S::zero(1.48).mix(c, 0.9, 0.0).mix(chips(r, 0.4, 9, 1500.0, 3600.0), 0.4, 0.03).mix(S::noise(1.4, r).vbp(0.6, |t| 1900.0 - 700.0 * t).hold(0.05, 0.35, 0.35), 0.7, 0.04).mix(grains(1.2, r, 26, 1.1, |r, _| { let f = r.range(500.0, 1500.0); sine(0.05, move |t| f * (1.0 + 6.0 * t)).dec(0.001, 0.009) }), 0.3, 0.1).finish(0.45) }
        7 => { let a = body(0.6, r, 260.0, &PLATE, 0.05).map(|t, x| x * (-t / 0.10).exp()); let z = grains(0.8, r, 14, 1.5, |r, _| S::noise(0.02, r).hp(2600.0).dec(0.0002, 0.003).g(r.f() + 0.2)); S::zero(1.3).mix(a, 1.0, 0.0).mix(thud(88.0, 0.04, 0.2), 0.8, 0.0).mix(S::noise(1.1, r).hp(2800.0).swell(0.06, 0.03, 0.28), 0.4, 0.04).mix(z, 0.5, 0.06).finish(0.35) }
        8 => { let g = glass(r, 0.3, 8); let c = body(0.25, r, 830.0, &PLATE, 0.05).map(|t, x| x * (-t / 0.05).exp()); S::zero(0.6).mix(S::noise(0.03, r).hp(1800.0).dec(0.0001, 0.004), 1.0, 0.0).mix(g, 0.7, 0.004).mix(c, 0.35, 0.22).finish(0.2) }
        9 => falling(r, 6, 0.6, |r| { let f = r.range(330.0, 640.0); body(0.3, r, f, &PLATE, 0.05).map(|t, x| x * (-t / 0.07).exp()) }),
        _ => { let a = rustle(r, 0.7, 14); S::zero(0.95).mix(S::noise(0.3, r).bp(800.0, 0.6).dec(0.006, 0.05), 1.0, 0.0).mix(a, 0.8, 0.02).mix(thud(90.0, 0.03, 0.15), 0.4, 0.0).finish(0.25) }
    }
}
