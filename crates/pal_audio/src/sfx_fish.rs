//! Fishing. The rod is a whippy cane with a small brass bell clipped to its tip, as on a pier: a nibble only taps the cane, a bite rings the bell.
use super::*; use super::water::{bubbles, patter, pour};
const CANE: [(f32, f32, f32); 4] = [(1.0, 1.0, 0.020), (2.76, 0.6, 0.012), (5.4, 0.3, 0.007), (8.9, 0.15, 0.004)];
/// pawl on the wheel: `n` teeth over `l` seconds, spacing bent by `pw` (above 1: slows down)
fn teeth(r: &mut Rng, l: f32, n: usize, pw: f32, f: f32) -> S { let mut s = S::zero(l + 0.05); for k in 0..n { let t = l * (k as f32 / n as f32).powf(pw); let (f, g) = (f * r.range(0.95, 1.06), r.range(0.65, 1.0)); s = s.mix(body(0.03, r, f, &[(1.0, 1.0, 0.0045), (1.71, 0.7, 0.003), (2.9, 0.4, 0.002)], 0.1), g, t) } s }
/// the rod bends, the line runs out behind the swish and slows down
pub fn cast(r: &mut Rng) -> S { let l = r.range(0.75, 0.9); S::zero(1.25).mix(S::noise(0.30, r).vbp(1.6, |t| 500.0 + 2900.0 * smooth(0.0, 0.17, t)).swell(0.15, 0.05, 0.05), 1.0, 0.0).mix(clack(r, 1.6, 0.7), 0.3, 0.15).mix(teeth(r, l, 46, 1.5, 2300.0), 0.42, 0.17).mix(S::noise(0.9, r).vbp(2.0, |t| 4200.0 - 2300.0 * t).swell(0.10, 0.05, 0.24), 0.35, 0.16).finish(0.2) }
pub fn plop(r: &mut Rng) -> S { let f = r.range(330.0, 430.0); S::zero(0.6).mix(sine(0.16, move |t| f * (1.0 + 4.2 * t)).dec(0.003, 0.035), 1.0, 0.02).mix(S::noise(0.03, r).bp(2400.0, 0.7).dec(0.0004, 0.006), 0.5, 0.0).mix(patter(r, 0.35, 7, 1.0), 0.35, 0.06).finish(0.15) }
pub fn tap(r: &mut Rng) -> S { S::zero(0.25).mix(thud(170.0, 0.014, 0.08), 1.0, 0.0).mix(click(r, 1300.0, 1.5), 0.35, 0.0).finish(0.06) }
pub fn wind_in(r: &mut Rng) -> S { S::zero(0.85).mix(teeth(r, 0.62, 30, 0.85, 1750.0), 1.0, 0.0).mix(clack(r, 1.3, 0.7), 0.7, 0.68).mix(cloth(r, 0.4, 1900.0), 0.2, 0.05).finish(0.1) }
/// one or two dry taps on the cane, no bell, no water
pub fn nibble(r: &mut Rng) -> S { let f = r.range(560.0, 660.0); let mut s = S::zero(0.32).mix(body(0.12, r, f, &CANE, 0.04), 1.0, 0.0); if r.chance(0.5) { s = s.mix(body(0.12, r, f * 0.96, &CANE, 0.04), 0.6, r.range(0.10, 0.14)) } s.finish(0.06) }
/// the float is pulled under, and the bell shakes hard: three strokes, most of it said in the first 50 ms
pub fn bite(r: &mut Rng) -> S { let ring = |t: f32| modal(0.5, &[(NOTE(A5), 0.7, t), (NOTE(A5) * 2.0, 1.0, t * 0.7), (NOTE(A5) * 3.02, 0.8, t * 0.5), (NOTE(A5) * 4.6, 0.5, t * 0.3)]); let mut s = S::zero(0.95).mix(sine(0.24, |t| 320.0 - 520.0 * t).dec(0.004, 0.06), 0.8, 0.0).mix(bubbles(r, 0.3, 6, 260.0, 700.0, 1.0), 0.3, 0.06); for (k, t) in [0.0, 0.085, 0.17, 0.33].into_iter().enumerate() { s = s.mix(ring(0.10), [1.0, 0.85, 1.0, 0.5][k], t).mix(click(r, 3000.0, 1.0), 0.6, t) } s.finish(0.2) }
/// the hook sits: the cane bends and creaks, the line snaps tight
pub fn hook(r: &mut Rng) -> S { S::zero(0.6).mix(thud(120.0, 0.028, 0.15), 1.0, 0.0).mix(S::noise(0.12, r).vbp(2.0, |t| 900.0 + 9000.0 * t).swell(0.04, 0.02, 0.03), 0.7, 0.0).mix(creak(r, 0.3, 230.0, 330.0), 0.5, 0.05).mix(teeth(r, 0.16, 7, 1.2, 1900.0), 0.5, 0.10).finish(0.12) }
/// the drag gives line for half a second
pub fn pull(r: &mut Rng) -> S { S::zero(0.68).mix(teeth(r, 0.5, 34, 0.92, 2650.0), 1.0, 0.0).mix(creak(r, 0.45, 260.0, 380.0), 0.45, 0.0).mix(pour(r, 0.5, 900.0, 0.08, 0.14), 0.4, 0.05).finish(0.12) }
pub fn snapped(r: &mut Rng) -> S { let f = r.range(1150.0, 1300.0); S::zero(0.8).mix(S::noise(0.02, r).hp(2000.0).dec(0.0001, 0.0025), 1.0, 0.0).mix(sine(0.3, move |t| f * (1.0 - 1.9 * t).max(0.2)).dec(0.0006, 0.05), 0.7, 0.0).mix(S::noise(0.3, r).vbp(1.5, |t| 3800.0 - 8000.0 * t).swell(0.06, 0.03, 0.06), 0.5, 0.02).mix(body(0.4, r, 300.0, &CANE, 0.04), 0.5, 0.03).finish(0.15) }
/// away: a tail flicks, and the line hangs
pub fn away(r: &mut Rng) -> S { S::zero(0.75).mix(S::noise(0.06, r).bp(1500.0, 0.7).dec(0.001, 0.014), 0.8, 0.0).mix(pour(r, 0.3, 1200.0, 0.04, 0.08), 0.6, 0.02).mix(sine(0.3, |t| 420.0 - 520.0 * t).dec(0.006, 0.07), 0.5, 0.05).mix(patter(r, 0.4, 6, 1.0), 0.35, 0.12).finish(0.2) }
/// it breaks the surface thrashing
pub fn leap(r: &mut Rng) -> S { let mut s = S::zero(1.3).mix(S::noise(0.2, r).bp(950.0, 0.6).dec(0.002, 0.045), 1.0, 0.0).mix(thud(115.0, 0.035, 0.2), 0.5, 0.0).mix(pour(r, 0.8, 1500.0, 0.10, 0.2), 0.8, 0.02).mix(patter(r, 1.0, 36, 0.9), 0.6, 0.12); for t in [0.10, 0.17, 0.25] { let w = S::noise(0.05, r).bp(1700.0, 0.8).dec(0.001, 0.010); s = s.mix(w, 0.6, t) } s.finish(0.3) }
/// wet and heavy in the hand, still flapping
pub fn catch(r: &mut Rng) -> S { let mut s = S::zero(0.75).mix(S::noise(0.08, r).bp(820.0, 0.7).dec(0.001, 0.016), 1.0, 0.0).mix(thud(150.0, 0.022, 0.12), 0.9, 0.0); for t in [0.16, 0.23, 0.33] { let w = S::noise(0.04, r).bp(1250.0, 0.8).dec(0.001, 0.008); s = s.mix(w, 0.5, t + r.range(-0.01, 0.01)) } s.mix(patter(r, 0.4, 8, 1.0), 0.25, 0.08).finish(0.15) }
pub fn rod_taken(r: &mut Rng) -> S { let f = r.range(420.0, 480.0); S::zero(0.6).mix(wood(r, 330.0, 0.18, 0.8), 0.8, 0.0).mix(body(0.3, r, f, &CANE, 0.04), 0.7, 0.07).mix(bell(NOTE(A5) * 2.0, 0.05, 0.6), 0.22, 0.10).mix(teeth(r, 0.12, 4, 1.0, 2000.0), 0.35, 0.16).finish(0.12) }
/// a bonus from a good fish: the healing pair with a third note on top
pub fn effect(r: &mut Rng) -> S { let mut s = S::zero(1.1).mix(fizzy(r), 0.25, 0.05); for (k, n) in [D5, A5, D6].into_iter().enumerate() { s = s.mix(bell(NOTE(n), 0.14, 0.5), [0.7, 0.8, 1.0][k], 0.085 * k as f32) } s.finish(0.3) }
fn fizzy(r: &mut Rng) -> S { patter(r, 0.6, 20, 1.0) }
/// line at its limit: a dry fibre creak, one per stroke
pub fn strain(r: &mut Rng) -> S { let f = r.range(900.0, 1050.0); S::zero(0.2).mix(creak(r, 0.13, f, f * 1.35), 1.0, 0.0).mix(click(r, 2600.0, 1.0), 0.5, 0.0).finish(0.05) }
/// the ratchet at rate 1: 24 teeth a second and a humming line. Played slower or faster with the strain
pub fn reel(r: &mut Rng) -> S { let l = 2.0; let mut ev = vec![]; for k in 0..48 { let f = 1900.0 * [1.0, 1.05, 0.97, 1.02][k % 4]; let g = [1.0, 0.7, 0.85, 0.75][k % 4] * r.range(0.9, 1.0); ev.push(((k as f32 + 0.5) / 24.0, body(0.035, r, f, &[(1.0, 1.0, 0.005), (1.71, 0.7, 0.0035), (2.9, 0.4, 0.002)], 0.08), g)) } let hum = S::zero(l).map(|t, _| { let a = t * cyc(420.0, l); (a.sin() + 0.4 * (2.0 * a).sin()) * (0.8 + 0.2 * (t * cyc(12.0, l)).sin()) }); let w = looped(S::noise(l + X, r).bp(1200.0, 0.8), X).norm(); wraps(r, l, ev).cut(l).mix(hum, 0.10, 0.0).mix(w, 0.10, 0.0) }
/// fish turning below the surface: slow bubbles, now and then a small splash
pub fn ripple(r: &mut Rng) -> S { let l = 6.0; let a = looped(S::pink(l + X, r).hp(250.0).lp(1300.0), X).norm(); let mut ev = vec![]; for _ in 0..46 { let f = r.range(380.0, 1300.0); ev.push((r.f() * l, sine(0.08, move |t| f * (1.0 + 5.0 * t)).dec(0.003, 0.016), r.f().powi(2) * 0.6 + 0.12)) } for k in 0..3 { let t = k as f32 * 2.0 + r.range(0.2, 1.6); let p = plop(r); ev.push((t, p, 0.8)); let p = patter(r, 0.3, 6, 1.0); ev.push(((t + 0.05) % l, p, 0.4)) } a.mix(wraps(r, l, ev).cut(l), 1.4, 0.0) }
/// the cane bends back and loads up; `CastOut` cuts it off
pub fn wind(r: &mut Rng) -> S { S::zero(0.95).mix(creak(r, 0.85, 60.0, 190.0), 0.8, 0.0).mix(S::noise(0.85, r).vbp(1.5, |t| 420.0 + 700.0 * t).swell(0.7, 0.3, 0.08), 0.5, 0.0).mix(teeth(r, 0.12, 3, 1.0, 1700.0), 0.5, 0.0).finish(0.12) }
/// held up for everyone to see: four plucked notes that run up
pub fn show(r: &mut Rng) -> S { let mut s = S::zero(1.3); for (k, n) in [D5, A4, D5, A5].into_iter().enumerate() { let t = [0.0, 0.11, 0.22, 0.36][k]; let f = NOTE(n); s = s.mix(wood(r, f, 0.22, 1.1), 0.55, t).mix(bell(f * 2.0, 0.16, 0.5), if k == 3 { 0.55 } else { 0.28 }, t + 0.002) } s.mix(brass(NOTE(D4), 0.7), 0.22, 0.36).finish(0.35) }
