//! Doors. A latch is what gives a person away, so it is the clearest part of each; the leaf adds its weight, wood or sheet metal.
use super::*;
fn leaf(r: &mut Rng, metal: bool, f: f32, l: f32) -> S { if metal { body(l, r, f * 1.3, &PLATE, 0.06).map(|t, x| x * (-t / 0.10).exp()) } else { wood(r, f, l, 1.4) } }
/// tongue leaves the plate, handle springs back
fn latch(r: &mut Rng, metal: bool) -> S { let k = if metal { 0.82 } else { 1.0 } * r.range(0.96, 1.04); S::zero(0.22).mix(clack(r, 1.25 * k, 0.9), 1.0, 0.0).mix(click(r, 2900.0 * k, 1.2), 0.45, 0.004).mix(clack(r, 0.95 * k, 0.8), 0.55, 0.062) }
pub fn open(r: &mut Rng, metal: bool) -> S { let (a, b) = (r.range(250.0, 340.0), r.range(360.0, 470.0)); S::zero(0.85).mix(latch(r, metal), 1.0, 0.0).mix(leaf(r, metal, 165.0, 0.2), 0.35, 0.05).mix(creak(r, 0.42, a, b), if metal { 0.28 } else { 0.22 }, 0.13).mix(S::noise(0.5, r).bp(480.0, 0.6).swell(0.18, 0.09, 0.14), 0.14, 0.06).finish(0.2) }
/// shoulder first: the plate tears free and the leaf flies
pub fn burst(r: &mut Rng, metal: bool) -> S { S::zero(0.70).mix(S::noise(0.08, r).lp4(3800.0).dec(0.0004, 0.010).drive(2.0), 1.0, 0.0).mix(thud(92.0, 0.042, 0.25), 1.0, 0.0).mix(leaf(r, metal, 138.0, 0.3), 0.9, 0.002).mix(snaps(r, 0.07, 4, 420.0), 0.45, 0.003).mix(latch(r, metal), 0.4, 0.008).mix(S::noise(0.35, r).bp(620.0, 0.6).swell(0.10, 0.05, 0.10), 0.35, 0.04).drive(1.4).finish(0.2) }
pub fn close(r: &mut Rng, metal: bool) -> S { let (a, b) = (r.range(380.0, 460.0), r.range(250.0, 320.0)); S::zero(0.55).mix(creak(r, 0.32, a, b), if metal { 0.55 } else { 0.45 }, 0.02).mix(S::noise(0.45, r).bp(430.0, 0.6).swell(0.20, 0.10, 0.10), 0.5, 0.0).mix(clack(r, 1.1, 0.6), 0.25, 0.0).finish(0.15) }
/// the leaf meets the frame, then the tongue drops: tock, click
pub fn shut(r: &mut Rng, metal: bool) -> S { S::zero(0.55).mix(thud(108.0, 0.034, 0.2), 0.9, 0.0).mix(leaf(r, metal, 172.0, 0.25), 0.85, 0.001).mix(latch(r, metal), 1.0, 0.026).mix(bits(r, 0.2, 5, 1500.0, 3200.0, 3.0), 0.10, 0.06).finish(0.18) }
pub fn stop(r: &mut Rng, metal: bool) -> S { S::zero(0.45).mix(thud(124.0, 0.028, 0.16), 0.9, 0.0).mix(leaf(r, metal, 190.0, 0.22), 0.7, 0.002).mix(clack(r, 0.8, 0.7), 0.22, 0.014).finish(0.15) }
pub fn knock(r: &mut Rng, metal: bool) -> S { S::zero(0.42).mix(thud(136.0, 0.026, 0.15), 1.0, 0.0).mix(leaf(r, metal, 205.0, 0.2), 0.8, 0.0).mix(cloth(r, 0.12, 2200.0), 0.3, 0.0).mix(clack(r, 1.2, 0.6), 0.22, 0.030).finish(0.14) }
pub fn rattle(r: &mut Rng, metal: bool) -> S { let mut s = S::zero(0.62); let mut t = 0.0; for k in 0..4 { let (f, g) = (r.range(1.05, 1.35), r.range(0.6, 1.0)); s = s.mix(clack(r, f, 0.7), g, t).mix(leaf(r, metal, 230.0, 0.12), 0.35 * g, t + 0.004); t += r.range(0.075, 0.115) + if k == 1 { 0.05 } else { 0.0 } } s.finish(0.12) }
