//! What places sound like: one bed each, three kinds of rooms, and things that stand somewhere and are heard from there.
//! Nothing here may resemble a step, a shot or a door: those tell the player that somebody is near.
use super::*;
/// noise between two frequencies that repeats without a seam
fn air(r: &mut Rng, l: f32, lo: f32, hi: f32) -> S { looped(S::noise(l + X, r).hp(lo).lp(hi), X).norm() }
fn low(r: &mut Rng, l: f32, lo: f32, hi: f32) -> S { looped(S::pink(l + X, r).hp(lo).lp4(hi), X).norm() }
/// slow swell between `a` and 1, `k` times a loop
fn sway(s: S, l: f32, k: f32, ph: f32, a: f32) -> S { s.map(move |t, x| x * (a + (1.0 - a) * (0.5 + 0.5 * (t * cyc(k, l) + ph).sin()))) }
/// a filter over a loop: two laps go through it and the second one is kept, so the seam stays closed
fn round(s: S, f: impl Fn(S) -> S) -> S { let n = s.0.len(); let mut two = s.0.clone(); two.extend_from_slice(&s.0); S(f(S(two)).0.split_off(n)) }
/// one tone that fits the loop exactly
fn tone(l: f32, f: f32) -> impl Fn(f32) -> f32 { let k = (f * l).round(); move |t| (t * cyc(k, l)).sin() }
const GONG: [(f32, f32, f32); 6] = [(1.0, 0.9, 0.42), (2.41, 0.8, 0.24), (3.9, 0.5, 0.14), (5.2, 0.35, 0.09), (6.8, 0.2, 0.05), (0.51, 0.35, 0.30)];
const BAR: [(f32, f32, f32); 5] = [(1.0, 1.0, 0.30), (2.76, 0.7, 0.18), (5.40, 0.45, 0.10), (8.93, 0.25, 0.05), (0.5, 0.2, 0.2)];

// ---------------------------------------------------------------- beds
/// People talking a few streets away: melody and rhythm of speech, no vowel long or clear enough to be a word.
fn murmur(r: &mut Rng, l: f32, heads: usize) -> S {
    let mut ev = vec![];
    for _ in 0..heads { let f0 = r.range(95.0, 215.0); let mut t = r.f() * l; let end = t + l * 0.8;
        while t < end { let lift = r.range(0.9, 1.15); for k in 0..3 + r.below(6) { let d = r.range(0.09, 0.19); let f = f0 * lift * (1.10 - 0.03 * k as f32) * r.range(0.95, 1.06); let (a, b) = (r.range(330.0, 720.0), r.range(850.0, 1700.0)); let v = osc(d, W::Saw, r.f(), move |x| f * (1.0 - 0.08 * x / d)); let v = v.clone().bp(a, 4.0).mix(v.bp(b, 5.0), 0.5, 0.0).map(move |x, y| y * (std::f32::consts::PI * x / d).sin().max(0.0)); ev.push((t % l, v, r.range(0.4, 1.0))); t += d * r.range(0.85, 1.25) } t += r.range(0.4, 1.9) } }
    let s = round(wraps(r, l, ev), |s| s.lp4(1300.0).hp(160.0)); let n = s.0.len(); let mut o = s.clone(); for (d, g) in [(0.043f32, 0.7f32), (0.081, 0.6), (0.137, 0.5), (0.211, 0.35)] { let k = ns(d); for i in 0..n { o.0[(i + k) % n] += s.0[i] * g } } o.norm()
}
pub fn bed_town(r: &mut Rng) -> S {
    let l = 12.0; let (a, b, c) = (tone(l, 99.0), tone(l, 198.2), tone(l, 297.1)); let hum = S::zero(l).map(move |t, _| a(t) + 0.6 * b(t) + 0.25 * c(t)); let fan = sway(low(r, l, 120.0, 520.0), l, 1.0, 0.4, 0.7);
    S::zero(l).mix(fan, 0.60, 0.0).mix(hum.norm(), 0.10, 0.0).mix(murmur(r, l, 6), 0.62, 0.0)
}
/// swell that lifts and drops inside four hollow legs, and the platform humming along
pub fn bed_rig(r: &mut Rng) -> S {
    let l = 13.0; let wave = move |t: f32, k: f32, ph: f32| (0.5 + 0.5 * (t * cyc(k, l) + ph).sin()).powi(2); let deep = low(r, l, 45.0, 230.0).map(|t, x| x * (0.25 + 0.75 * wave(t, 2.0, 0.0))); let tube = looped(S::noise(l + X, r).bp(172.0, 7.0), X).norm().map(|t, x| x * (0.15 + 0.85 * wave(t, 3.0, 1.1)));
    let foam = air(r, l, 900.0, 4200.0).map(|t, x| x * wave(t, 2.0, -0.9)); let (a, b) = (tone(l, 73.4), tone(l, 146.9)); S::zero(l).mix(deep, 0.9, 0.0).mix(tube, 0.55, 0.0).mix(foam, 0.20, 0.0).mix(S::zero(l).map(move |t, _| (a(t) + 0.8 * b(t)) * (0.7 + 0.3 * wave(t, 1.0, 0.0))), 0.10, 0.0)
}
/// open grass: gusts that run past, and a lark so high up that nobody finds it
pub fn bed_field(r: &mut Rng) -> S {
    let l = 14.0; let g = air(r, l, 500.0, 2600.0).map(|t, x| x * (0.22 + 0.5 * (0.5 + 0.5 * (t * cyc(2.0, l)).sin()).powi(3) + 0.3 * (0.5 + 0.5 * (t * cyc(3.0, l) + 2.0).sin()).powi(2))); let mut ev = vec![]; let mut t = 1.0;
    while t < 9.5 { let l = r.range(0.035, 0.085); let f = r.range(3300.0, 5200.0); let (a, b) = (f * r.range(0.85, 1.2), r.range(-500.0, 700.0)); let k = 0.35 + 0.65 * (std::f32::consts::PI * (t - 1.0) / 8.5).sin(); let c = chirp(l, f, a, b); for _ in 0..1 + r.below(3) { ev.push((t, c.clone(), k)); t += l + r.range(0.012, 0.035) } }
    S::zero(l).mix(g, 0.8, 0.0).mix(low(r, l, 90.0, 380.0), 0.30, 0.0).mix(wraps(r, l, ev).norm(), 0.16, 0.0)
}
/// small water against a boat jetty, reeds
fn laps(r: &mut Rng, l: f32, n: usize, lo: f32, hi: f32) -> S { let mut ev = vec![]; for i in 0..n { let t = (i as f32 + r.range(0.0, 0.7)) / n as f32 * l; let f = r.range(lo, hi); let d = r.range(0.14, 0.34); ev.push((t, S::noise(d + 0.3, r).vbp(1.1, move |x| f * (1.0 + 1.6 * x / d)).swell(d * 0.5, d * 0.28, d * 0.42), r.range(0.3, 1.0))); if r.chance(0.7) { let k = r.range(330.0, 820.0); ev.push((t + d * 0.6, sine(0.10, move |x| k * (1.0 + 4.5 * x)).dec(0.004, 0.020), r.range(0.15, 0.5))) } } wraps(r, l, ev).norm() }
pub fn bed_lake(r: &mut Rng) -> S { let l = 11.0; let b = sway(air(r, l, 2600.0, 7800.0), l, 2.0, 1.0, 0.35); S::zero(l).mix(laps(r, l, 13, 380.0, 900.0), 0.85, 0.0).mix(b, 0.16, 0.0).mix(low(r, l, 100.0, 420.0), 0.25, 0.0) }
/// larches: long needles sigh, they do not rustle
pub fn bed_larch(r: &mut Rng) -> S { let l = 13.0; let a = looped(S::noise(l + X, r).bp(790.0, 2.2), X).norm(); let a = a.map(|t, x| x * (0.25 + 0.75 * (0.5 + 0.5 * (t * cyc(2.0, l) + 0.5).sin()).powi(2))); let b = sway(air(r, l, 3000.0, 6500.0), l, 3.0, 2.0, 0.3); S::zero(l).mix(a, 0.9, 0.0).mix(b, 0.07, 0.0).mix(sway(low(r, l, 70.0, 300.0), l, 1.0, 0.0, 0.5), 0.3, 0.0) }
/// a ship on the stocks: water under the slip, a tarpaulin that breathes, ropes against timber
pub fn bed_yard(r: &mut Rng) -> S { let l = 12.0; let mut ev = vec![]; for i in 0..5 { let t = i as f32 * 2.4 + r.range(0.0, 1.2); ev.push((t, cloth(r, r_secs(i), 1100.0), 0.8)); if i % 2 == 0 { let f = r.range(230.0, 340.0); ev.push((t + 0.7, wood(r, f, 0.2, 1.3), 0.35)) } } S::zero(l).mix(laps(r, l, 10, 260.0, 620.0), 0.7, 0.0).mix(wraps(r, l, ev).norm(), 0.40, 0.0).mix(low(r, l, 80.0, 360.0), 0.35, 0.0) }
fn r_secs(i: usize) -> f32 { [0.9, 0.6, 1.1, 0.7, 0.8][i % 5] }
/// harbour: a generator below deck somewhere, slack water between quay and hull, steel far off
pub fn bed_port(r: &mut Rng) -> S {
    let l = 12.0; let f: Vec<_> = [47.0, 94.0, 141.0, 188.0, 282.0].iter().map(|f| tone(l, *f)).collect(); let gen = S::zero(l).map(move |t, _| f[0](t) + 0.9 * f[1](t) + 0.7 * f[2](t) + 0.4 * f[3](t) + 0.25 * f[4](t)).norm(); let mut ev = vec![];
    for i in 0..3 { let k = r.range(410.0, 700.0); ev.push((i as f32 * 4.0 + r.range(0.0, 2.5), body(1.3, r, k, &BAR, 0.03).lp(1500.0), r.range(0.4, 1.0))) }
    S::zero(l).mix(gen, 0.30, 0.0).mix(laps(r, l, 9, 210.0, 520.0), 0.8, 0.0).mix(low(r, l, 60.0, 260.0), 0.5, 0.0).mix(wraps(r, l, ev).norm(), 0.10, 0.0)
}
/// height: thin wind with an edge to it, and grains of snow that run over the crust
pub fn bed_high(r: &mut Rng) -> S {
    let l = 14.0; let w = |r: &mut Rng, f: f32, q: f32, k: f32, p: f32| looped(S::noise(l + X, r).vbp(q, move |t| f * (1.0 + 0.16 * (t * cyc(k, l) + p).sin())), X).norm().map(move |t, x| x * (0.5 + 0.5 * (t * cyc(k, l) + p).sin()).powi(2)); let (a, b) = (w(r, 640.0, 9.0, 2.0, 0.0), w(r, 980.0, 11.0, 3.0, 1.9)); let g = air(r, l, 4200.0, 11_000.0).map(|t, x| x * (0.5 + 0.5 * (t * cyc(2.0, l) + 0.3).sin()).powi(3));
    S::zero(l).mix(a, 0.55, 0.0).mix(b, 0.32, 0.0).mix(g, 0.22, 0.0).mix(sway(low(r, l, 70.0, 420.0), l, 1.0, 1.0, 0.5), 0.7, 0.0)
}
/// a dam: the whole valley carries the fall of the water, and the turbines hum a fifth in the wall. No hiss: that belongs to the sluice itself
pub fn bed_dam(r: &mut Rng) -> S {
    let l = 10.0; let a = low(r, l, 40.0, 150.0); let tube = sway(looped(S::noise(l + X, r).bp(235.0, 5.0), X).norm(), l, 3.0, 0.0, 0.6); let t: Vec<_> = [75.0, 112.5, 150.0, 225.0, 300.0, 450.0].iter().map(|f| tone(l, *f)).collect();
    S::zero(l).mix(a, 0.8, 0.0).mix(tube, 0.42, 0.0).mix(S::zero(l).map(move |x, _| t[0](x) + 0.8 * t[1](x) + 0.9 * t[2](x) + 0.5 * t[3](x) + 0.45 * t[4](x) + 0.2 * t[5](x)).norm(), 0.34, 0.0)
}

// ---------------------------------------------------------------- rooms
/// ventilation in a duct
pub fn room_duct(r: &mut Rng) -> S { let l = 8.0; let (a, b) = (tone(l, 118.0), tone(l, 236.2)); let mut ev = vec![]; for _ in 0..3 { let f = r.range(480.0, 760.0); ev.push((r.f() * l, body(0.25, r, f, &PLATE, 0.05).map(|t, x| x * (-t / 0.05).exp()), 0.5)) } S::zero(l).mix(low(r, l, 90.0, 640.0), 0.8, 0.0).mix(S::zero(l).map(move |t, _| a(t) + 0.5 * b(t)), 0.07, 0.0).mix(wraps(r, l, ev).norm(), 0.10, 0.0) }
/// wind round a wooden house: a low howl in the gable, a beam that gives a little
pub fn room_timber(r: &mut Rng) -> S { let l = 13.0; let h = looped(S::noise(l + X, r).vbp(8.0, move |t| 290.0 * (1.0 + 0.22 * (t * cyc(2.0, l)).sin())), X).norm().map(|t, x| x * (0.2 + 0.8 * (0.5 + 0.5 * (t * cyc(2.0, l)).sin()).powi(2))); let mut ev = vec![]; for i in 0..4 { ev.push((i as f32 * 3.2 + r.range(0.0, 2.0), creak(r, 0.5, 34.0, 52.0), r.range(0.3, 1.0))) } S::zero(l).mix(h, 0.6, 0.0).mix(low(r, l, 70.0, 300.0), 0.6, 0.0).mix(wraps(r, l, ev).norm(), 0.16, 0.0) }
/// a hall of sheet metal: size without walls, tin that ticks in the sun and is answered from the far end
pub fn room_hall(r: &mut Rng) -> S { let l = 14.0; let mut ev = vec![]; for i in 0..5 { let f = r.range(330.0, 900.0); let t = i as f32 * 2.7 + r.range(0.0, 2.0); let k = body(0.5, r, f, &PLATE, 0.05); let g = r.range(0.4, 1.0); for (d, a) in [(0.0, 1.0), (0.17, 0.45), (0.31, 0.32), (0.47, 0.18)] { ev.push((t + d, k.clone().lp(3800.0 / (1.0 + 6.0 * d)), g * a)) } } S::zero(l).mix(low(r, l, 45.0, 260.0), 0.8, 0.0).mix(looped(S::noise(l + X, r).bp(410.0, 3.0), X).norm(), 0.14, 0.0).mix(wraps(r, l, ev).norm(), 0.30, 0.0) }

// ---------------------------------------------------------------- things that run
pub fn vent(r: &mut Rng) -> S { let l = 5.0; let (a, b, c) = (tone(l, 146.0), tone(l, 292.4), tone(l, 11.0)); S::zero(l).mix(air(r, l, 260.0, 2300.0), 0.7, 0.0).mix(S::zero(l).map(move |t, _| (a(t) + 0.5 * b(t)) * (0.85 + 0.15 * c(t))), 0.22, 0.0) }
/// cloth in wind: `hz` strokes a second, `f` how thin the cloth is
fn flap(r: &mut Rng, l: f32, hz: f32, f: f32, soft: f32) -> S { let n = (l * hz) as usize; let mut ev = vec![]; for i in 0..n { let t = (i as f32 + r.range(-0.3, 0.3)) / n as f32 * l + 0.05; let gust = 0.35 + 0.65 * (0.5 + 0.5 * (t * cyc(2.0, l)).sin()); let c = f * r.range(0.8, 1.25); ev.push((t, S::noise(0.16, r).bp(c, 0.8).dec(soft, 0.020 + soft), gust * r.range(0.3, 1.0))) } wraps(r, l, ev).norm() }
pub fn flag(r: &mut Rng) -> S { let l = 7.0; S::zero(l).mix(flap(r, l, 5.5, 1250.0, 0.004), 0.9, 0.0).mix(air(r, l, 900.0, 3800.0), 0.08, 0.0) }
/// a sleeve of heavy cloth, two men long: it fills, sags and cracks, and its ring turns on the pole
pub fn sock(r: &mut Rng) -> S { let l = 9.0; let mut ev = vec![]; for i in 0..3 { let f = r.range(620.0, 760.0); ev.push((i as f32 * 3.0 + r.range(0.0, 1.5), sine(0.42, move |t| f * (1.0 + 0.10 * (TAU * 3.1 * t).sin())).map(|t, x| x * (std::f32::consts::PI * t / 0.42).sin().max(0.0) * (0.6 + 0.4 * (TAU * 38.0 * t).sin())), 1.0)) } S::zero(l).mix(flap(r, l, 2.6, 420.0, 0.016), 0.9, 0.0).mix(sway(air(r, l, 300.0, 1500.0), l, 2.0, 0.0, 0.2), 0.35, 0.0).mix(wraps(r, l, ev).norm(), 0.14, 0.0) }
/// a line that beats against a hollow mast, never quite evenly
pub fn halyard(r: &mut Rng) -> S { let l = 8.0; let mut ev = vec![]; let f = 1180.0; let mut t = 0.1; while t < l - 0.1 { let gust = 0.5 + 0.5 * (t * cyc(2.0, l)).sin(); let k = body(1.1, r, f, &BAR, 0.004); ev.push((t, k, 0.25 + 0.75 * gust * r.range(0.6, 1.0))); if r.chance(0.35) { let k = body(0.8, r, f, &BAR, 0.004); ev.push((t + 0.09, k, 0.3)) } t += r.range(0.34, 0.62) * (1.6 - 0.7 * gust) } wraps(r, l, ev).norm() }
/// turning gear of a dish: motor, and one dry bearing a turn
pub fn radar(r: &mut Rng) -> S { let l = 6.0; let (a, b, c) = (tone(l, 196.0), tone(l, 393.0), tone(l, 788.0)); let sq = sine(0.5, |t| 1450.0 + 260.0 * (TAU * 1.0 * t).sin()).map(|t, x| x * (std::f32::consts::PI * t / 0.5).sin().max(0.0) * (0.5 + 0.5 * (TAU * 31.0 * t).sin())); let e = wraps(r, l, vec![(0.6, sq.clone(), 1.0), (3.6, sq, 0.6)]); S::zero(l).mix(S::zero(l).map(move |t, _| a(t) + 0.5 * b(t) + 0.2 * c(t)), 0.35, 0.0).mix(air(r, l, 300.0, 1800.0), 0.25, 0.0).mix(e.norm(), 0.20, 0.0) }
/// a wind pump: vanes tick past, the rod clacks at the end of every stroke
pub fn windpump(r: &mut Rng) -> S { let l = 6.4; let mut ev = vec![]; for i in 0..16 { let f = r.range(900.0, 1100.0); ev.push((i as f32 * 0.4, S::noise(0.2, r).bp(f, 1.2).swell(0.08, 0.04, 0.05), 0.35)) } for i in 0..4 { let t = i as f32 * 1.6; ev.push((t + 0.15, creak(r, 0.55, 150.0, 210.0), 0.45)); ev.push((t + 0.8, body(0.3, r, 310.0, &PLATE, 0.03).map(|t, x| x * (-t / 0.05).exp()), 0.8)); ev.push((t + 1.0, creak(r, 0.4, 210.0, 160.0), 0.3)) } wraps(r, l, ev).norm() }
/// swell against a hollow steel leg: it slaps, climbs, and runs off again
pub fn legs(r: &mut Rng) -> S { let l = 9.0; let mut ev = vec![]; for i in 0..3 { let t = i as f32 * 3.0 + r.range(0.0, 0.8); let g = r.range(0.6, 1.0); ev.push((t, S::noise(1.4, r).vbp(0.8, |x| 330.0 + 500.0 * (-x / 0.2).exp()).swell(0.22, 0.10, 0.42), g)); ev.push((t + 0.18, S::noise(1.0, r).bp(150.0, 9.0).dec(0.02, 0.24), g * 0.8)); let c = laps(r, 1.6, 7, 700.0, 1800.0); ev.push((t + 0.7, c, g * 0.32)) } wraps(r, l, ev).norm() }
pub fn pump(r: &mut Rng) -> S { let l = 4.0; let mut ev = vec![]; for i in 0..6 { let t = i as f32 * l / 6.0; ev.push((t, thud(105.0, 0.05, 0.3), 0.8)); ev.push((t + 0.30, S::noise(0.3, r).bp(1500.0, 0.9).swell(0.10, 0.06, 0.08), 0.35)) } let a = tone(l, 98.0); wraps(r, l, ev).norm().mix(S::zero(l).map(move |t, _| a(t)), 0.15, 0.0) }
/// mantel clock: tick, tock
pub fn clock(r: &mut Rng) -> S { let mut ev = vec![]; for i in 0..4 { let f = if i % 2 == 0 { 2350.0 } else { 1900.0 }; ev.push((i as f32 * 0.5 + 0.02, wood(r, f, 0.07, 0.9).mix(body(0.12, r, f * 1.9, &BAR, 0.01).map(|t, x| x * (-t / 0.02).exp()), 0.4, 0.0), 1.0)) } wraps(r, 2.0, ev).norm() }
/// saw frame at idle: the belt goes round, the blade sings when the joint passes
pub fn saw(r: &mut Rng) -> S { let l = 6.0; let (a, b, c) = (tone(l, 62.0), tone(l, 124.0), tone(l, 1310.0)); let d = tone(l, 1964.0); let mut ev = vec![]; for i in 0..8 { let t = i as f32 * 0.75; ev.push((t, cloth(r, 0.12, 1500.0), 0.8)); ev.push((t + 0.02, thud(160.0, 0.02, 0.1), 0.6)) } let hum = S::zero(l).map(move |t, _| (a(t) + 0.8 * b(t)) * 0.5 + (0.5 * c(t) + 0.25 * d(t)) * (0.25 + 0.75 * (0.5 + 0.5 * (t * cyc(8.0, l)).sin()).powi(4)) * 0.35); S::zero(l).mix(hum, 0.6, 0.0).mix(wraps(r, l, ev).norm(), 0.45, 0.0).mix(air(r, l, 400.0, 2600.0), 0.22, 0.0) }
/// blower that carries sawdust away, chips rattling in the pipe
pub fn dust(r: &mut Rng) -> S { let l = 6.0; let mut ev = vec![]; for _ in 0..46 { let f = r.range(1500.0, 4200.0); ev.push((r.f() * l, wood(r, f, 0.03, 0.3), r.f().powi(2))) } S::zero(l).mix(looped(S::noise(l + X, r).bp(520.0, 1.6), X).norm(), 0.8, 0.0).mix(air(r, l, 900.0, 3200.0), 0.25, 0.0).mix(wraps(r, l, ev).norm(), 0.22, 0.0) }
/// a cable as thick as an arm: it hums, and every so often a strand sings through it
pub fn cable(r: &mut Rng) -> S { let l = 10.0; let mut o = S::zero(l); for (f, g, k, p) in [(87.0, 1.0, 1.0, 0.0f32), (174.6, 0.8, 2.0, 1.0), (262.1, 0.5, 3.0, 2.0), (437.0, 0.35, 2.0, 3.5)] { let t0 = tone(l, f); o = o.mix(S::zero(l).map(move |t, _| t0(t) * (0.35 + 0.65 * (0.5 + 0.5 * (t * cyc(k, l) + p).sin()))), g * 0.4, 0.0) } let mut ev = vec![]; for i in 0..2 { let f = r.range(700.0, 900.0); ev.push((i as f32 * 5.0 + r.range(0.5, 3.0), sine(1.2, move |t| f * (1.0 + 0.9 * (-t / 0.25).exp())).dec(0.004, 0.30), 0.6)) } o.mix(wraps(r, l, ev).norm(), 0.16, 0.0).mix(looped(S::noise(l + X, r).bp(500.0, 5.0), X).norm(), 0.25, 0.0) }
/// water over a sluice, near
pub fn spill(r: &mut Rng) -> S { let l = 7.0; S::zero(l).mix(air(r, l, 140.0, 900.0), 0.85, 0.0).mix(sway(air(r, l, 1100.0, 6500.0), l, 5.0, 0.0, 0.8), 0.50, 0.0).mix(low(r, l, 40.0, 150.0), 0.7, 0.0) }
/// a moored boat: laps along the planks, and a dull knock when it touches
pub fn moored(r: &mut Rng) -> S { let l = 8.0; let mut ev = vec![]; for i in 0..3 { let t = i as f32 * 2.6 + r.range(0.2, 1.4); let f = r.range(150.0, 190.0); ev.push((t, wood(r, f, 0.3, 1.8), r.range(0.5, 1.0))) } ev.push((r.f() * l, creak(r, 0.7, 60.0, 90.0), 0.5)); S::zero(l).mix(laps(r, l, 14, 480.0, 1200.0), 0.7, 0.0).mix(wraps(r, l, ev).norm(), 0.38, 0.0) }
/// the great mill: four sails go by, wooden cogs behind them
pub fn mill(r: &mut Rng) -> S { let l = 8.0; let mut ev = vec![]; for i in 0..4 { ev.push((i as f32 * 2.0 + 0.4, S::noise(1.6, r).vbp(0.9, |t| 300.0 + 330.0 * (-((t - 0.6) / 0.35).powi(2)).exp()).swell(0.6, 0.30, 0.34), 1.0)) } let mut w = vec![]; for i in 0..32 { let f = r.range(330.0, 420.0); w.push((i as f32 * 0.25, wood(r, f, 0.1, 0.8), r.range(0.4, 0.8))) } w.push((3.1, creak(r, 1.1, 40.0, 62.0), 1.0)); S::zero(l).mix(wraps(r, l, ev).norm(), 0.9, 0.0).mix(wraps(r, l, w).norm(), 0.26, 0.0) }
pub fn fridge(r: &mut Rng) -> S { let l = 5.0; let (a, b, c) = (tone(l, 100.0), tone(l, 200.0), tone(l, 402.0)); S::zero(l).map(move |t, _| a(t) + 0.8 * b(t) + 0.3 * c(t)).norm().mix(low(r, l, 150.0, 700.0), 0.35, 0.0) }

// ---------------------------------------------------------------- things that happen now and then
/// foot gong of a tram: two dry strokes, sometimes three
pub fn tram_bell(r: &mut Rng) -> S { let f = NOTE(A5); let n = 2 + r.chance(0.3) as usize; let mut s = S::zero(2.6); for i in 0..n { let g = body(1.7, r, f, &GONG, 0.003); s = s.mix(g, if i == 0 { 1.0 } else { 0.85 }, i as f32 * 0.27).mix(click(r, 1800.0, 1.0), 0.3, i as f32 * 0.27) } s.finish(0.6) }
/// pigeon: a rolling coo that sinks, twice
pub fn pigeon(r: &mut Rng) -> S { let f = r.range(330.0, 390.0); let roll = r.range(19.0, 24.0); let mut s = S::zero(2.0); for (at, l, k) in [(0.0f32, 0.34f32, 0.92f32), (0.42, 0.62, 1.08), (1.16, 0.40, 0.90)] { let g = move |m: f32| sine(l, move |t| m * f * k * (1.0 + 0.10 * (std::f32::consts::PI * t / l).sin())); let c = g(1.0).mix(g(2.0), 0.55, 0.0).mix(g(3.0), 0.16, 0.0).map(move |t, x| x * (std::f32::consts::PI * t / l).sin().max(0.0).powf(0.7) * (0.62 + 0.38 * (TAU * roll * t).sin())); s = s.mix(c, 0.9, at) } s.finish(0.1) }
/// one leaves: wing tips clap, then whistle away
pub fn pigeon_off(r: &mut Rng) -> S { let mut s = S::zero(1.7); let mut t = 0.0; for i in 0..11 { let f = r.range(1100.0, 1600.0); let k = 1.0 - 0.075 * i as f32; s = s.mix(S::noise(0.05, r).bp(f, 1.0).dec(0.001, 0.012), k, t).mix(S::noise(0.12, r).bp(2700.0, 3.0).swell(0.05, 0.03, 0.03), 0.3 * k, t + 0.02); t += 0.085 + 0.005 * i as f32 } s.finish(0.2) }
/// tons of steel lean a little: a low bowed tone that climbs, sticks and lets go
pub fn steel(r: &mut Rng) -> S { let l = 3.4; let f0 = r.range(38.0, 52.0); let f1 = f0 * r.range(1.15, 1.45); let mut p = 0.0f32; let mut next = 1.0f32; let src = S::zero(l).map(|t, _| { let u = t / l; p += (f0 + (f1 - f0) * (std::f32::consts::PI * u).sin()) / SR; if p >= next { next = p + r.range(0.8, 1.2); 1.0 } else { 0.0 } }); let mut o = S::zero(l + 0.8); for (f, q, g) in [(118.0, 14.0, 1.0), (243.0, 18.0, 0.9), (412.0, 22.0, 0.7), (655.0, 20.0, 0.45), (1130.0, 16.0, 0.22)] { o.add(&src.clone().bp(f, q).norm(), g, 0.0) } o.map(move |t, x| x * smooth(0.0, 0.9, t) * (1.0 - smooth(l * 0.6, l + 0.6, t))).mix(thud(70.0, 0.10, 0.6), 0.25, 2.4).finish(0.5) }
/// a hanging chain: links slip over each other, one after another
pub fn chains(r: &mut Rng) -> S { let mut s = S::zero(1.7); let n = 9 + r.below(8); for i in 0..n { let u = i as f32 / n as f32; let f = r.range(1250.0, 2300.0); s = s.mix(body(0.22, r, f, &[(1.0, 1.0, 0.030), (1.53, 0.8, 0.024), (2.62, 0.6, 0.015), (4.1, 0.3, 0.008)], 0.06), r.range(0.3, 1.0) * (std::f32::consts::PI * (u * 0.9 + 0.08)).sin(), u * 1.25 + r.range(0.0, 0.05)) } s.finish(0.2) }
/// the big wheel shifts in its bearing
pub fn wheel(r: &mut Rng) -> S { let k = r.range(0.85, 1.15); S::zero(3.2).mix(creak(r, 1.9, 24.0 * k, 38.0 * k), 0.9, 0.0).mix(body(1.4, r, 190.0, &PLATE, 0.04), 0.45, 1.75).mix(chains(r), 0.10, 1.8).finish(0.5) }
/// a wave comes in: it rises, breaks, runs up the sand and draws back. `size` 0 lagoon, 1 open sea
pub fn breaker(r: &mut Rng, size: f32) -> S { let l = 3.4 + 2.4 * size; let at = 1.0 + 0.7 * size; let roar = S::noise(l, r).vlp(0.6, move |t| 260.0 + (1500.0 + 1300.0 * size) * (-((t - at) / (0.35 + 0.2 * size)).powi(2)).exp()).swell(at, 0.42, 0.55 + 0.35 * size); let run = S::noise(l, r).vbp(0.6, move |t| 4300.0 - 700.0 * t).swell(at + 0.55, 0.30, 0.9 + 0.3 * size); let back = S::noise(l, r).vbp(1.1, |_| 1500.0).swell(at + 1.7, 0.45, 0.5); S::zero(l).mix(roar.norm(), 1.0, 0.0).mix(run.norm(), 0.30, 0.0).mix(back.norm(), 0.13 + 0.08 * size, 0.0).mix(S::noise(l, r).lp4(120.0).swell(at, 0.12, 0.35).norm(), 0.75 * size, 0.0).finish(0.6) }
/// a diver on the lake: long, lonely, bends up a sixth and falls back; another answers from across the water
pub fn loon(r: &mut Rng) -> S { let f = r.range(610.0, 680.0); let mut s = S::zero(3.6); for (at, k, g) in [(0.0f32, 1.0f32, 1.0f32), (1.75, 0.94, 0.28)] { let c = |m: f32| sine(1.45, move |t| m * f * k * (1.0 + 0.62 * smooth(0.28, 0.46, t) - 0.40 * smooth(0.85, 1.25, t))); let v = c(1.0).mix(c(2.0), 0.16, 0.0).map(|t, x| x * smooth(0.0, 0.12, t) * (1.0 - smooth(1.05, 1.45, t))); s = s.mix(v, g, at) } s.taps(&[(0.23, 0.16), (0.41, 0.10), (0.66, 0.06)], 1800.0).finish(0.5) }
pub fn rope(r: &mut Rng) -> S { let k = r.range(0.9, 1.2); S::zero(1.1).mix(creak(r, 0.9, 85.0 * k, 130.0 * k), 0.8, 0.0).mix(slide(r, 0.3, 700.0, 1100.0), 0.10, 0.5).finish(0.15) }
/// a trunk leans on its neighbour
pub fn trunk(r: &mut Rng) -> S { let k = r.range(0.8, 1.1); let mut s = S::zero(2.6).mix(creak(r, 1.5, 42.0 * k, 70.0 * k), 1.0, 0.0).mix(creak(r, 0.9, 66.0 * k, 44.0 * k), 0.7, 1.4); s = s.mix(wood(r, 240.0 * k, 0.3, 2.0), 0.35, 1.45); s.taps(&[(0.13, 0.2), (0.27, 0.12)], 1600.0).finish(0.3) }
/// woodpecker: a roll that speeds up and dies away
pub fn pecker(r: &mut Rng) -> S { let f = r.range(900.0, 1250.0); let mut s = S::zero(1.4); let mut t = 0.0; for i in 0..15 { let k = (1.0 - i as f32 / 17.0).powf(0.7); s = s.mix(wood(r, f, 0.10, 1.5), k, t); t += 0.056 - 0.0012 * i as f32 } s.taps(&[(0.19, 0.28), (0.36, 0.16)], 1900.0).finish(0.3) }
/// a hull on the stocks works: planks shift against the ribs
pub fn hull(r: &mut Rng) -> S { let k = r.range(0.85, 1.15); S::zero(2.4).mix(creak(r, 1.2, 30.0 * k, 48.0 * k), 0.9, 0.0).mix(wood(r, 128.0 * k, 0.6, 3.2), 0.8, 1.15).mix(wood(r, 171.0 * k, 0.5, 2.4), 0.4, 1.42).finish(0.3) }
/// an empty container warms up: the side bulges with a boom
pub fn boxboom(r: &mut Rng) -> S { let f = r.range(66.0, 84.0); S::zero(1.9).mix(sine(1.4, move |t| f * (1.0 + 0.5 * (-t / 0.03).exp())).dec(0.002, 0.22), 0.9, 0.0).mix(body(1.4, r, f * 3.1, &PLATE, 0.04), 0.7, 0.0).mix(S::noise(0.5, r).bp(380.0, 1.2).dec(0.001, 0.05), 0.4, 0.0).taps(&[(0.21, 0.22), (0.39, 0.12)], 900.0).finish(0.4) }
/// a buoy rolls and its clappers strike, not in time
pub fn buoy(r: &mut Rng) -> S { let f = 523.0; let mut s = S::zero(4.4); let mut t = 0.0; for i in 0..3 + r.below(2) { let g = body(2.2, r, f, &BAR, 0.004); s = s.mix(g, [0.7, 1.0, 0.55, 0.4][i.min(3)], t); t += r.range(0.45, 0.95) } s.lp(4200.0).finish(0.9) }
/// ice on the tarn sings: a crack runs across it and its high tones arrive first
pub fn ice(r: &mut Rng) -> S { let mut s = S::zero(2.4); let n = 1 + r.below(3); for i in 0..n { let (a, b) = (r.range(2600.0, 4200.0), r.range(180.0, 300.0)); let g = r.range(0.5, 1.0); let at = i as f32 * r.range(0.22, 0.42); s = s.mix(sine(0.9, move |t| b + (a - b) * (-t / 0.045).exp()).dec(0.0008, 0.12), g, at).mix(sine(0.5, move |t| 1.52 * (b + (a - b) * (-t / 0.040).exp())).dec(0.0008, 0.06), g * 0.35, at) } s.taps(&[(0.11, 0.42), (0.23, 0.30), (0.40, 0.18), (0.62, 0.10)], 1500.0).finish(0.5) }
/// the bell of the drowned village: the stream moves it
pub fn drowned(r: &mut Rng) -> S { let f = NOTE(D4); let mut s = S::zero(5.5); for (t, g) in [(0.0, 1.0), (r.range(1.7, 2.2), 0.55)] { s = s.mix(modal(4.0, &[(f, 1.0, 0.95), (f * 0.5, 0.6, 1.2), (f * 1.19, 0.5, 0.7), (f * 2.01, 0.55, 0.45), (f * 2.74, 0.3, 0.25)]), g, t) } s.lp(900.0).map(|t, x| x * (1.0 + 0.12 * (TAU * 0.9 * t).sin())).finish(1.2) }
/// paper lamps in wooden frames touch
pub fn lamp(r: &mut Rng) -> S { let mut s = S::zero(1.0); for i in 0..2 + r.below(3) { let f = [587.3, 659.3, 740.0, 880.0][r.below(4)]; s = s.mix(wood(r, f, 0.2, 1.6), r.range(0.4, 1.0), i as f32 * r.range(0.10, 0.22)) } s.finish(0.2) }
pub fn hen(r: &mut Rng) -> S { let mut s = S::zero(1.7); let f = r.range(430.0, 560.0); let mut t = 0.0; let n = 3 + r.below(4); for i in 0..n { let last = i + 1 == n && r.chance(0.5); let l = if last { 0.34 } else { r.range(0.07, 0.12) }; let k = f * r.range(0.92, 1.1) * if last { 1.45 } else { 1.0 }; s = s.mix(osc(l, W::Saw, 0.0, move |x| k * (1.0 + 0.35 * (std::f32::consts::PI * x / l).sin())).bp(1250.0, 1.6).map(move |x, v| v * (std::f32::consts::PI * x / l).sin().max(0.0).sqrt()), if last { 1.0 } else { 0.6 }, t); t += l + r.range(0.09, 0.24) } s.finish(0.1) }
pub fn duck(r: &mut Rng) -> S { let mut s = S::zero(1.3); let f = r.range(185.0, 225.0); let mut t = 0.0; for i in 0..2 + r.below(4) { let l = 0.17 - 0.015 * i as f32; let g = 1.0 - 0.15 * i as f32; let v = osc(l, W::Saw, 0.0, move |x| f * (1.12 - 0.3 * x / l)); s = s.mix(v.clone().bp(1050.0, 2.2).mix(v.bp(2300.0, 3.0), 0.6, 0.0).map(move |x, y| y * (std::f32::consts::PI * x / l).sin().max(0.0).powf(0.6)), g, t); t += l + 0.06 } s.finish(0.08) }
