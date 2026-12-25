//! Down and helped up. The two big cues belong together: down falls from A to D and stays there, back up climbs from the same D.
use super::*;
/// the word slams in and the light goes: a post struck, and the tone sinks
pub fn down(r: &mut Rng) -> S {
    let f = |t: f32| 220.0 - 73.2 * smooth(0.03, 0.45, t); let mut sink = S::zero(1.5); for d in [0.996f32, 1.0, 1.005] { sink.add(&osc(1.5, W::Saw, d * 5.1, move |t| f(t) * d), 0.33, 0.0) }
    let sink = sink.vlp(0.9, |t| 260.0 + 1500.0 * (-t / 0.22).exp()).hold(0.006, 0.30, 0.30); let dark = S::noise(1.2, r).vlp(0.7, |t| 220.0 + 3200.0 * (-t / 0.16).exp()).hold(0.002, 0.03, 0.22);
    S::zero(1.7).mix(thud(62.0, 0.11, 0.6), 1.0, 0.0).mix(wood(r, NOTE(D4 - 12.0), 0.35, 1.4), 0.9, 0.0).mix(dark, 0.45, 0.0).mix(sink, 0.62, 0.012).finish(0.5)
}
/// the word comes to rest against the fence
pub fn land(r: &mut Rng) -> S { let f = r.range(0.98, 1.02); S::zero(0.30).mix(wood(r, NOTE(D4) * f, 0.18, 0.6), 1.0, 0.0).mix(thud(128.0, 0.018, 0.1), 0.6, 0.0).mix(click(r, 1500.0, 0.9), 0.3, 0.0).mix(wood(r, NOTE(D4 - 5.0) * f, 0.12, 0.4), 0.28, 0.070).finish(0.07) }
/// a burnt stake: the charred foot cracks through, embers fly, half a second later it lies
pub fn stake(r: &mut Rng) -> S {
    let f = r.range(380.0, 440.0); let crack = snaps(r, 0.09, 6, f).mix(S::noise(0.05, r).bp(2100.0, 0.8).dec(0.0003, 0.007), 0.9, 0.0); let ember = S::noise(0.45, r).hp(3800.0).swell(0.07, 0.03, 0.15); let low = r.range(172.0, 196.0);
    S::zero(0.86).mix(crack.norm(), 1.0, 0.0).mix(ember.norm(), 0.07, 0.02).mix(bits(r, 0.4, 10, 2200.0, 5200.0, 2.0), 0.12, 0.05).mix(wood(r, low, 0.16, 0.6), 0.55, 0.55).mix(thud(96.0, 0.024, 0.14), 0.45, 0.55).mix(wood(r, low * 1.25, 0.10, 0.4), 0.18, 0.635).finish(0.10)
}
/// under the last stakes: two soft knocks from far below
pub fn low(_: &mut Rng) -> S { S::zero(0.55).mix(thud(66.0, 0.055, 0.3), 1.0, 0.0).mix(thud(134.0, 0.026, 0.15), 0.5, 0.0).mix(thud(60.0, 0.060, 0.3), 0.75, 0.17).mix(thud(124.0, 0.026, 0.15), 0.35, 0.17).finish(0.12) }
/// the ring is full: a latch, and light over it
pub fn ring_closes(r: &mut Rng) -> S { let shine = S::noise(0.34, r).vbp(1.3, |t| 2600.0 + 9000.0 * t).swell(0.09, 0.06, 0.09); S::zero(0.62).mix(clack(r, 1.25, 0.8), 0.8, 0.0).mix(bell(NOTE(D5), 0.075, 0.7), 0.8, 0.002).mix(bell(NOTE(A5), 0.075, 0.6), 0.6, 0.006).mix(shine.norm(), 0.20, 0.0).finish(0.2) }
pub fn ring_breaks(r: &mut Rng) -> S { S::zero(0.24).mix(slide(r, 0.14, 1900.0, 650.0), 0.7, 0.0).mix(wood(r, NOTE(D4 - 5.0), 0.10, 0.4), 0.6, 0.105).finish(0.06) }
/// six letters land in 0.4 s, each a step up the chord the fall left behind, and the last one stands
pub fn back_up(r: &mut Rng) -> S {
    let mut s = S::zero(1.45); for (i, m) in [D4, 66.0, A4, D5, FS5, A5].into_iter().enumerate() { let k = i as f32; s = s.mix(wood(r, NOTE(m), 0.14, 0.7), 0.62 + 0.05 * k, 0.078 * k).mix(bell(NOTE(m), 0.05 + 0.012 * k, 0.6), 0.34 + 0.05 * k, 0.078 * k) }
    let warm = brass(NOTE(D4 - 12.0), 0.95).mix(brass(NOTE(A4 - 12.0), 0.95), 0.7, 0.0).mix(brass(NOTE(D4), 0.9), 0.55, 0.0); s.mix(warm, 0.55, 0.39).mix(thud(73.4, 0.07, 0.35), 0.8, 0.39).mix(bell(NOTE(D6), 0.16, 0.5), 0.35, 0.392).finish(0.4)
}
/// whoever brought him down: one note, and no answer, because he is not out yet
pub fn hit_down(r: &mut Rng) -> S { S::zero(0.55).mix(thud(82.0, 0.055, 0.3), 1.0, 0.0).mix(wood(r, NOTE(D4), 0.2, 0.9), 0.9, 0.0).mix(brass(NOTE(A4), 0.30), 0.42, 0.0).mix(bell(NOTE(A4), 0.07, 0.8), 0.55, 0.0).finish(0.18) }
/// a mate goes down: two falling notes, not loud, not to be missed
pub fn mate_down(r: &mut Rng) -> S { S::zero(0.75).mix(wood(r, NOTE(A4), 0.18, 0.8), 0.9, 0.0).mix(bell(NOTE(A4), 0.08, 0.6), 0.5, 0.0).mix(wood(r, NOTE(D4), 0.22, 1.0), 1.0, 0.15).mix(bell(NOTE(D4), 0.12, 0.6), 0.5, 0.15).mix(thud(92.0, 0.04, 0.2), 0.5, 0.15).finish(0.25) }
/// in the world: knees, then hands; cloth around it
pub fn drops(r: &mut Rng) -> S { let f = r.range(82.0, 94.0); S::zero(0.62).mix(cloth(r, 0.34, 2600.0), 0.55, 0.0).mix(thud(f, 0.040, 0.24), 1.0, 0.05).mix(thud(f * 1.5, 0.022, 0.14), 0.7, 0.20).mix(S::noise(0.12, r).bp(620.0, 0.8).dec(0.001, 0.018), 0.6, 0.05).mix(bits(r, 0.2, 8, 1300.0, 3600.0, 3.0), 0.14, 0.06).finish(0.12) }
/// in the world: pulled to his feet, a slap on the shoulder, two notes up
pub fn stands(r: &mut Rng) -> S { S::zero(0.85).mix(cloth(r, 0.30, 3200.0), 0.6, 0.0).mix(thud(150.0, 0.018, 0.12), 0.6, 0.20).mix(S::noise(0.06, r).bp(900.0, 0.8).dec(0.0006, 0.012), 0.5, 0.20).mix(wood(r, NOTE(A4), 0.16, 0.8), 0.55, 0.22).mix(wood(r, NOTE(D5), 0.20, 1.0), 0.65, 0.35).mix(bell(NOTE(D5), 0.12, 0.5), 0.35, 0.352).finish(0.25) }
/// helping: hands and straps at work over a soft open fifth; it is played faster and higher as the ring fills
pub fn helping(r: &mut Rng) -> S {
    let l = 2.0; let w = move |k: f32| cyc((NOTE(k) * l).round(), l); let (a, b, c) = (w(D4), w(A4), w(D5)); let hum = S::zero(l).map(move |t, _| (0.6 + 0.4 * (t * cyc(1.0, l)).sin()) * ((t * a).sin() + 0.7 * (t * b).sin() + 0.3 * (t * c).sin()));
    let mut ev = vec![]; for i in 0..8 { let at = 0.25 * i as f32 + r.range(0.0, 0.05); if i % 2 == 0 { ev.push((at, cloth(r, 0.17, 3400.0).norm(), r.range(0.6, 0.9))) } else { let f = r.range(1500.0, 2300.0); ev.push((at, clack(r, f / 1000.0, 0.4).norm(), r.range(0.22, 0.36))) } } wraps(r, l, ev).mix(hum.norm(), 0.30, 0.0)
}
/// one pull of a crawling body: elbow, then cloth and boots over the ground
pub fn crawl(r: &mut Rng) -> S { let f = r.range(110.0, 135.0); S::zero(0.52).mix(thud(f, 0.018, 0.12), 0.7, 0.0).mix(S::noise(0.42, r).bp(r.range(900.0, 1250.0), 0.7).swell(0.19, 0.10, 0.12).norm(), 0.6, 0.03).mix(cloth(r, 0.36, 2800.0).norm(), 0.5, 0.05).mix(bits(r, 0.3, 9, 1500.0, 3800.0, 3.0), 0.14, 0.08).finish(0.10) }
