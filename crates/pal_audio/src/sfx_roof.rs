//! The roof of a fuel stop: steel that bends until it cannot, and ten tons on a forecourt.
use super::*;
/// long bending of box girders, a bolt giving up now and then
pub fn groan(r: &mut Rng) -> S {
    let l = 1.48; let (a, b) = (r.range(84.0, 104.0), r.range(48.0, 60.0)); let mut s = S::zero(l).mix(creak(r, 1.35, a, b), 1.0, 0.0).mix(creak(r, 1.0, a * 2.6, b * 3.1), 0.45, 0.22).mix(S::noise(l, r).bp(260.0, 2.2).swell(0.7, 0.35, 0.4), 0.5, 0.0);
    for _ in 0..3 { let (f, t) = (r.range(900.0, 1500.0), r.range(0.05, 1.2)); s = s.mix(clack(r, f / 1000.0, 1.6), 0.55, t) } s.drive(1.5).cut(l).finish(0.25)
}
/// a sheet tears off its frame
pub fn tear(r: &mut Rng) -> S { let l = 0.95; let rip = S::noise(l, r).vbp(0.8, |t| 2600.0 - 1700.0 * smooth(0.0, 0.8, t)); let teeth = S::noise(l, r).lp4(55.0).norm(); let rip = rip.map(|t, x| x * teeth.0[((t * SR) as usize).min(teeth.0.len().saturating_sub(1))].abs().sqrt()).hold(0.01, 0.35, 0.18).drive(2.4); S::zero(l).mix(rip, 1.0, 0.0).mix(body(0.8, r, 210.0, &PLATE, 0.08), 0.5, 0.02).finish(0.25) }
/// one edge first, then the whole slab, then sheets and gravel come to rest
pub fn slab(r: &mut Rng) -> S {
    let l = 1.48; let f = r.range(36.0, 41.0); let b = r.range(0.12, 0.16); let main = S::noise(0.6, r).vlp(0.8, |t| 220.0 + 3200.0 * (-t / 0.035).exp()).dec(0.0008, 0.095).drive(3.0);
    S::zero(l).mix(thud(f * 1.7, 0.05, 0.25), 0.6, 0.0).mix(clack(r, 0.35, 2.2), 0.6, 0.0).mix(thud(f, 0.17, 0.8), 1.1, b).mix(main, 1.1, b).mix(body(1.1, r, 118.0, &PLATE, 0.07), 0.55, b + 0.004).mix(body(0.9, r, 262.0, &PLATE, 0.07), 0.35, b + 0.05).mix(chips(r, 0.9, 30, 700.0, 3200.0), 0.22, b + 0.10).mix(S::noise(1.0, r).lp(520.0).hp(45.0).dec(0.01, 0.24), 0.45, b).drive(1.6).cut(l).finish(0.5)
}
