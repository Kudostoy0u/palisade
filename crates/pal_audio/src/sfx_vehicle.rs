//! Vehicle recipes. Engines are trains of exhaust pulses pushed through a few pipe resonances: nothing is recorded, nothing imitates a make.
//! Every engine has two layers, one tuned for low and one for high speed, so pitch-shifting never strays far from where a layer was made.
use super::*;

/// Filter a loop as if it had always been running, so the seam stays closed.
fn ringed(s: S, f: impl Fn(S) -> S) -> S { let n = s.0.len(); let mut v = s.0.clone(); v.extend_from_slice(&s.0); let mut o = f(S(v)).0; o.drain(..n); o.truncate(n); S(o) }
/// `hz` = exhaust pulses per second at playback rate 1
struct Pipe { hz: f32, /// one engine cycle: when each cylinder fires (in pulses) and how strongly
    beats: &'static [(f32, f32)], /// pulse length s, share of escaping gas (noise)
    len: f32, gas: f32, /// resonances: Hz, Q, dB
    tone: &'static [(f32, f32, f32)], lp: f32, drive: f32, /// how uneven it runs
    loose: f32, /// valve gear: level, Hz
    tick: (f32, f32) }
/// pulses per second of the low and the high layer of each engine, in `VehicleKind` order
pub const HZ: [[f32; 2]; pal_core::VehicleKind::ALL.len()] = [[36.0, 74.0], [56.0, 128.0], [54.0, 112.0], [40.0, 88.0]];
const TRUCK_LOW: Pipe = Pipe { hz: 36.0, beats: &[(0.0, 1.0), (1.0, 0.78), (2.0, 0.93), (3.0, 0.70)], len: 0.0080, gas: 0.30, tone: &[(92.0, 2.2, 9.0), (215.0, 2.0, 7.0), (470.0, 1.6, 5.0)], lp: 1500.0, drive: 1.6, loose: 0.10, tick: (0.07, 2100.0) };
const TRUCK_HIGH: Pipe = Pipe { hz: 74.0, beats: &[(0.0, 1.0), (1.0, 0.84), (2.0, 0.95), (3.0, 0.78)], len: 0.0042, gas: 0.42, tone: &[(148.0, 2.0, 8.0), (330.0, 1.8, 8.0), (820.0, 1.4, 5.0)], lp: 3000.0, drive: 2.2, loose: 0.07, tick: (0.05, 2600.0) };
const BUGGY_LOW: Pipe = Pipe { hz: 56.0, beats: &[(0.0, 1.0), (0.80, 0.74)], len: 0.0030, gas: 0.22, tone: &[(205.0, 2.4, 8.0), (560.0, 2.2, 8.0), (1450.0, 1.4, 9.0), (2900.0, 1.4, 9.0)], lp: 5600.0, drive: 1.9, loose: 0.12, tick: (0.10, 3300.0) };
const BUGGY_HIGH: Pipe = Pipe { hz: 128.0, beats: &[(0.0, 1.0), (0.88, 0.80)], len: 0.0018, gas: 0.30, tone: &[(384.0, 2.0, 7.0), (980.0, 2.0, 9.0), (2300.0, 1.6, 6.0)], lp: 7000.0, drive: 2.4, loose: 0.06, tick: (0.05, 3900.0) };
const SKIFF_LOW: Pipe = Pipe { hz: 54.0, beats: &[(0.0, 1.0), (1.0, 0.88)], len: 0.0060, gas: 0.55, tone: &[(62.0, 1.0, -9.0), (240.0, 2.0, 9.0), (520.0, 1.8, 9.0)], lp: 950.0, drive: 1.5, loose: 0.20, tick: (0.02, 1800.0) };
const SKIFF_HIGH: Pipe = Pipe { hz: 112.0, beats: &[(0.0, 1.0), (1.0, 0.94)], len: 0.0026, gas: 0.26, tone: &[(110.0, 0.8, -10.0), (240.0, 1.4, -5.0), (670.0, 2.6, 12.0), (1340.0, 1.8, 8.0)], lp: 4200.0, drive: 2.1, loose: 0.05, tick: (0.03, 2800.0) };

fn pipe(r: &mut Rng, p: &Pipe) -> S {
    let per = p.beats.len() as f32; let cycles = (p.hz * 3.2 / per).round(); let l = cycles * per / p.hz; let n = ns(l); let mut o = vec![0.0f32; n];
    let tail = ns(p.len * 7.0).min(n); let tl = ns(0.004);
    for c in 0..cycles as usize { let wander = 1.0 + p.loose * 0.5 * (TAU * c as f32 / cycles * 3.0).sin();
        for (k, &(at, g)) in p.beats.iter().enumerate() {
            let t = (c as f32 * per + at + r.range(-0.03, 0.03) * p.loose * 5.0) / p.hz; let i0 = (t.rem_euclid(l) * SR) as usize; let g = g * wander * (1.0 + r.range(-p.loose, p.loose)); let mut lo = 0.0f32;
            for j in 0..tail { let u = j as f32 / SR; let e = (1.0 - (-u / (p.len * 0.08)).exp()) * (-u / p.len).exp(); lo += (r.range(-1.0, 1.0) - lo) * 0.35; o[(i0 + j) % n] += g * (e * (1.0 - 0.9 * u / p.len * 0.3) + lo * p.gas * 1.6 * (-u / (p.len * 1.8)).exp() * (u / (p.len * 0.3)).min(1.0)) }
            if k % 2 == 0 { let a = p.tick.0 * r.range(0.6, 1.2) * 3.0; let i1 = i0 + ns(0.42 / p.hz); for j in 0..tl { let u = j as f32 / SR; o[(i1 + j) % n] += a * (TAU * p.tick.1 * u).sin() * (-u / 0.0007).exp() } }
        } }
    let m = o.iter().sum::<f32>() / n as f32; for x in &mut o { *x -= m }
    ringed(S(o), |mut s| { for &(f, q, g) in p.tone { s = s.pk(f, q, g) } s.hp(34.0).lp4(p.lp) }).norm().drive(p.drive)
}
pub fn truck_low(r: &mut Rng) -> S { pipe(r, &TRUCK_LOW) }
pub fn truck_high(r: &mut Rng) -> S { pipe(r, &TRUCK_HIGH) }
pub fn buggy_low(r: &mut Rng) -> S { pipe(r, &BUGGY_LOW) }
pub fn buggy_high(r: &mut Rng) -> S { pipe(r, &BUGGY_HIGH) }
/// the exhaust leaves under water: the pulses come and go behind bubbles
pub fn skiff_low(r: &mut Rng) -> S {
    let s = pipe(r, &SKIFF_LOW); let l = s.secs(); let a: Vec<(f32, f32)> = (0..5).map(|_| ((r.range(5.0, 13.0) * l).round(), r.f() * TAU)).collect();
    let mut ev = vec![]; for i in 0..44 { let f = r.range(260.0, 900.0); ev.push((i as f32 * l / 44.0 + r.range(0.0, 0.04), sine(0.07, move |t| f * (1.0 + 9.0 * t)).dec(0.004, 0.014), r.range(0.15, 0.6))) }
    s.map(|t, x| x * (0.62 + a.iter().map(|&(k, p)| (t * cyc(k, l) + p).sin()).sum::<f32>() * 0.13).max(0.08)).mix(wraps(r, l, ev).cut(l), 1.1, 0.0)
}
pub fn skiff_high(r: &mut Rng) -> S { pipe(r, &SKIFF_HIGH) }
// Eight open stubs with nothing behind them, and four wooden blades that chop the air: the blades pass once every second pulse.
const PLANE_LOW: Pipe = Pipe { hz: 40.0, beats: &[(0.0, 1.0), (1.0, 0.86), (2.0, 0.97), (3.0, 0.80), (4.0, 0.94), (5.0, 0.83), (6.0, 1.0), (7.0, 0.76)], len: 0.0052, gas: 0.75, tone: &[(80.0, 1.6, 9.0), (290.0, 1.0, -9.0), (520.0, 1.0, -7.0), (1700.0, 1.0, 6.0), (3200.0, 1.2, 6.0)], lp: 6000.0, drive: 1.7, loose: 0.15, tick: (0.05, 2400.0) };
const PLANE_HIGH: Pipe = Pipe { hz: 88.0, beats: &[(0.0, 1.0), (1.0, 0.90), (2.0, 0.98), (3.0, 0.86)], len: 0.0034, gas: 0.55, tone: &[(88.0, 1.6, 7.0), (240.0, 1.0, -6.0), (1250.0, 1.0, 9.0), (2500.0, 1.2, 6.0)], lp: 5200.0, drive: 2.3, loose: 0.05, tick: (0.02, 2400.0) };
fn blades(r: &mut Rng, s: S, hz: f32) -> S { let l = s.secs(); let w = cyc((hz * l).round(), l); let air = looped(S::pink(l + X, r).bp(1500.0, 0.8), X).cut(l).norm(); s.map(|t, x| x * (0.82 + 0.18 * (t * w).sin())).mix(air.map(|t, x| x * (0.5 + 0.5 * (t * w).sin()).powi(3)), 0.55, 0.0) }
pub fn plane_low(r: &mut Rng) -> S { let s = pipe(r, &PLANE_LOW); blades(r, s, 20.0) }
pub fn plane_high(r: &mut Rng) -> S { let s = pipe(r, &PLANE_HIGH); blades(r, s, 44.0) }
pub fn start_plane(r: &mut Rng) -> S { let c = catch(9.0, 30.0, 0.80, 1.75); S::zero(1.75).mix(starter(r, 0.84, 104.0, 4.5), 0.55, 0.0).mix(puffs(r, 1.75, 74.0, 1900.0, &c), 1.0, 0.0).drive(1.5).finish(0.4) }
/// straight-cut gears singing when the wheels push the engine
pub fn gear_whine(r: &mut Rng) -> S {
    let l = 3.0; let air = looped(S::noise(l + 0.3, r).bp(1500.0, 3.0), 0.3).norm(); let w = move |t: f32, hz: f32| (t * cyc((hz * l).round(), l)).sin();
    S::zero(l).map(|t, _| (w(t, 740.0) + 0.55 * w(t, 746.0) + 0.42 * w(t, 1480.0) + 0.30 * w(t, 2221.0) + 0.16 * w(t, 370.0) + 0.12 * w(t, 3700.0)) * (0.80 + 0.12 * w(t, 23.0) + 0.08 * w(t, 7.0))).mix(air, 0.16, 0.0)
}
/// planks, side boards and a loose chain on the flatbed
pub fn bed_rattle(r: &mut Rng) -> S {
    let l = 3.6; let mut ev = vec![]; let mut t = 0.0f32;
    while t < l { let k = r.range(0.3, 1.0); let f = r.range(150.0, 330.0); ev.push((t, wood(r, f, 0.14, 0.9), k)); if r.chance(0.45) { let (dt, f2) = (r.range(0.02, 0.05), f * r.range(1.1, 1.5)); ev.push((t + dt, wood(r, f2, 0.10, 0.6), k * 0.6)) }
        if r.chance(0.30) { let f = r.range(1900.0, 3400.0); ev.push((t + r.range(0.0, 0.06), body(0.09, r, f, &[(1.0, 1.0, 0.011), (1.63, 0.7, 0.008), (2.71, 0.4, 0.005)], 0.08), k * 0.35)) } t += r.range(0.05, 0.17) }
    wraps(r, l, ev).cut(l)
}
pub fn roll_loose(r: &mut Rng) -> S { let l = 4.0; let a = looped(S::pink(l + X, r).hp(120.0).lp(1900.0), X).norm(); let mut ev = vec![]; for _ in 0..170 { let f = r.range(900.0, 4200.0); ev.push((r.f() * l, S::noise(0.02, r).bp(f, 1.6).dec(0.0002, 0.003), r.f().powi(2) + 0.1)) } a.mix(wraps(r, l, ev).cut(l), 0.5, 0.0) }
pub fn roll_hard(r: &mut Rng) -> S { let l = 4.0; let a = looped(S::pink(l + X, r).hp(70.0).lp(900.0), X).norm(); let b = looped(S::noise(l + X, r).bp(760.0, 2.2), X).norm(); a.mix(b.map(|t, x| x * (0.7 + 0.2 * (t * cyc(9.0, l)).sin())), 0.40, 0.0) }
/// rubber letting go of a hard road: a stick-slip tone that never settles
pub fn squeal(r: &mut Rng) -> S {
    let l = 2.4; let n = ns(l); let (mut p, mut q) = (0.0f32, 0.0f32); let ph: Vec<f32> = (0..6).map(|_| r.f() * TAU).collect(); let mut raw = vec![0.0; n + ns(0.4)];
    for (i, x) in raw.iter_mut().enumerate() { let t = i as f32 / SR; let m = |k: f32, j: usize| (t * cyc(k, l) + ph[j]).sin(); let f = 690.0 * (1.0 + 0.030 * m(5.0, 0) + 0.018 * m(13.0, 1) + 0.010 * m(41.0, 2)); p = (p + f / SR).fract(); q = (q + f * 1.273 / SR).fract(); let a = 0.7 + 0.2 * m(7.0, 3) + 0.1 * m(29.0, 4); *x = a * ((TAU * p).sin() + 0.5 * (TAU * p * 2.0).sin() + 0.25 * (TAU * p * 3.0).sin() + 0.45 * (TAU * q).sin()) }
    let air = looped(S::noise(l + 0.4, r).bp(1500.0, 1.0), 0.4).norm(); looped(S(raw), 0.4).norm().drive(1.4).mix(air, 0.30, 0.0)
}
pub fn scrub(r: &mut Rng) -> S { let l = 3.0; let a = looped(S::noise(l + X, r).bp(620.0, 0.7), X).norm(); let mut ev = vec![]; for _ in 0..260 { let f = r.range(700.0, 3600.0); ev.push((r.f() * l, S::noise(0.03, r).bp(f, 1.3).dec(0.0003, 0.005), r.f() + 0.1)) } a.map(|t, x| x * (0.75 + 0.2 * (t * cyc(8.0, l)).sin())).mix(wraps(r, l, ev).cut(l), 0.65, 0.0) }
/// water running along the hull and curling off the bow
pub fn hull_wash(r: &mut Rng) -> S {
    let l = 5.0; let a = looped(S::pink(l + X, r).hp(160.0).lp(1300.0), X).norm(); let b = looped(S::noise(l + X, r).hp(1800.0).lp(6500.0), X).norm(); let lap = move |t: f32| 0.55 + 0.25 * (t * cyc(11.0, l)).sin() + 0.2 * (t * cyc(17.0, l) + 1.0).sin();
    a.map(|t, x| x * (0.6 + 0.4 * lap(t))).mix(b.map(|t, x| x * lap(t)), 0.45, 0.0)
}
fn reeds(l: f32, f: &[(f32, f32)], lp: f32, form: f32) -> S { let v = f.to_vec(); let k = move |hz: f32| (hz * l).round() / l; ringed(S::zero(l).map(|t, _| v.iter().map(|&(f, g)| { let f = k(f); (1..14).map(|h| { let h = h as f32; (TAU * (f * h * t).fract()).sin() / h.powf(0.85) }).sum::<f32>() * g }).sum()), |s| s.pk(form, 1.8, 9.0).lp4(lp)).norm() }
pub fn horn_truck(_: &mut Rng) -> S { reeds(2.0, &[(146.8, 1.0), (147.8, 0.5), (185.0, 0.9), (184.1, 0.4)], 1900.0, 620.0).drive(1.6) }
pub fn horn_buggy(_: &mut Rng) -> S { reeds(2.0, &[(440.0, 1.0), (443.0, 0.4), (554.4, 0.55)], 4200.0, 1700.0).drive(1.3) }
pub fn horn_skiff(r: &mut Rng) -> S { let l = 2.0; let air = looped(S::noise(l + 0.3, r).bp(1300.0, 1.4), 0.3).norm(); reeds(l, &[(293.7, 1.0), (294.7, 0.6), (220.0, 0.35)], 1500.0, 900.0).mix(air, 0.16, 0.0) }
pub fn fire(r: &mut Rng) -> S {
    let l = 4.0; let a = looped(S::pink(l + X, r).hp(60.0).lp(700.0), X).norm(); let mut ev = vec![]; for _ in 0..70 { let f = r.range(900.0, 4500.0); ev.push((r.f() * l, S::noise(0.02, r).bp(f, 1.0).dec(0.0001, r.range(0.0015, 0.005)), r.f().powi(3) + 0.08)) }
    a.map(|t, x| x * (0.7 + 0.2 * (t * cyc(9.0, l)).sin() + 0.12 * (t * cyc(23.0, l)).sin())).mix(wraps(r, l, ev).cut(l), 0.7, 0.0)
}
/// pressure looking for a way out: the mixer raises pitch and level as the fuse runs down
pub fn vent(r: &mut Rng) -> S { let l = 2.0; let a = looped(S::noise(l + 0.4, r).bp(2300.0, 5.0), 0.4).norm(); let b = looped(S::noise(l + 0.4, r).hp(3000.0), 0.4).norm(); let w = move |t: f32, hz: f32| (t * cyc((hz * l).round(), l)).sin(); a.mix(b, 0.30, 0.0).mix(S::zero(l).map(|t, _| (w(t, 1174.0) + 0.6 * w(t, 1246.0) + 0.3 * w(t, 2350.0)) * (0.7 + 0.3 * w(t, 11.0))), 0.42, 0.0) }

// ---- one-shots
pub fn door(r: &mut Rng) -> S { S::zero(0.62).mix(clack(r, 0.9, 1.0), 0.6, 0.0).mix(creak(r, 0.12, 240.0, 330.0), 0.18, 0.03).mix(thud(84.0, 0.045, 0.3), 1.0, 0.17).mix(body(0.3, r, 175.0, &PLATE, 0.05), 0.30, 0.172).mix(clack(r, 0.7, 0.9), 0.6, 0.18).mix(bits(r, 0.12, 9, 1800.0, 4200.0, 2.0), 0.15, 0.19).finish(0.2) }
pub fn hop(r: &mut Rng) -> S { S::zero(0.42).mix(cloth(r, 0.24, 2600.0), 0.7, 0.0).mix(thud(108.0, 0.032, 0.2), 0.9, 0.12).mix(clack(r, 0.8, 0.8), 0.28, 0.13).mix(creak(r, 0.10, 380.0, 300.0), 0.14, 0.17).finish(0.15) }
/// a few engine pulses, `at` seconds and strength, for starts, coughs and run-downs
fn puffs(r: &mut Rng, l: f32, f: f32, bright: f32, at: &[(f32, f32)]) -> S { let mut s = S::zero(l); for &(t, g) in at { let j = r.range(0.94, 1.06); s = s.mix(thud(f * j, 0.030, 0.16).mix(S::noise(0.10, r).lp4(bright).hp(f).dec(0.002, 0.020), 0.75, 0.0), g, t) } s }
fn starter(r: &mut Rng, l: f32, f: f32, chug: f32) -> S { let n = S::noise(l, r).bp(f * 3.1, 2.0).norm(); osc(l, W::Saw, 0.0, move |t| f * (0.8 + 0.2 * smooth(0.0, 0.12, t)) * (1.0 + 0.10 * (TAU * chug * t).sin())).lp4(f * 9.0).hp(f * 0.8).norm().mix(n, 0.5, 0.0).map(move |t, x| x * (0.62 + 0.38 * (TAU * chug * t).sin())).hold(0.012, l - 0.08, 0.02) }
fn catch(from: f32, to: f32, t0: f32, l: f32) -> Vec<(f32, f32)> { let mut v = vec![]; let mut t = t0; while t < l - 0.12 { let u = (t - t0) / (l - t0); v.push((t, (1.0 - 0.75 * u) * if v.len() % 3 == 1 { 0.8 } else { 1.0 })); t += 1.0 / (from + (to - from) * smooth(0.0, 0.5, u)) } v }
pub fn start_truck(r: &mut Rng) -> S { let c = catch(12.0, 26.0, 0.72, 1.46); S::zero(1.46).mix(clack(r, 0.7, 1.0), 0.5, 0.0).mix(starter(r, 0.74, 132.0, 6.5), 0.55, 0.03).mix(puffs(r, 1.46, 62.0, 900.0, &c), 1.0, 0.0).drive(1.3).finish(0.4) }
pub fn start_buggy(r: &mut Rng) -> S { let c = catch(24.0, 44.0, 0.36, 1.05); S::zero(1.05).mix(starter(r, 0.38, 236.0, 11.0), 0.5, 0.0).mix(puffs(r, 1.05, 118.0, 2400.0, &c), 1.0, 0.0).drive(1.3).finish(0.3) }
pub fn start_skiff(r: &mut Rng) -> S { let mut c = vec![(0.24, 0.8), (0.36, 0.5)]; c.extend(catch(18.0, 40.0, 0.58, 1.2)); let cord = S::noise(0.24, r).vbp(1.6, |t| 700.0 + 5200.0 * t).map(|t, x| x * (0.6 + 0.4 * (TAU * 60.0 * t).sin())).swell(0.12, 0.07, 0.06); S::zero(1.2).mix(cord, 0.6, 0.0).mix(puffs(r, 1.2, 92.0, 1100.0, &c), 1.0, 0.0).mix(splash(r, 0.4, 0.4), 0.18, 0.6).finish(0.35) }
pub fn stop(r: &mut Rng) -> S { S::zero(0.8).mix(puffs(r, 0.6, 74.0, 700.0, &[(0.0, 0.8), (0.07, 0.65), (0.16, 0.5), (0.29, 0.4)]), 1.0, 0.0).mix(clack(r, 0.55, 1.4), 0.4, 0.33).mix(S::noise(0.35, r).hp(2500.0).dec(0.02, 0.09), 0.10, 0.34).finish(0.25) }
pub fn stall(r: &mut Rng) -> S { S::zero(1.3).mix(puffs(r, 1.0, 80.0, 1100.0, &[(0.0, 0.9), (0.06, 0.6), (0.21, 0.9), (0.27, 0.4), (0.52, 0.7)]), 1.0, 0.0).mix(S::noise(0.12, r).lp4(1900.0).dec(0.001, 0.018), 0.9, 0.70).mix(clack(r, 0.5, 1.3), 0.4, 0.84).mix(S::noise(0.4, r).hp(2600.0).dec(0.04, 0.11), 0.14, 0.86).finish(0.3) }
pub fn shift_truck(r: &mut Rng) -> S { S::zero(0.34).mix(clack(r, 0.60, 1.0), 0.8, 0.0).mix(thud(96.0, 0.028, 0.16), 0.8, 0.045).mix(clack(r, 0.85, 0.8), 0.5, 0.05).mix(S::noise(0.18, r).bp(3400.0, 0.8).dec(0.008, 0.040), 0.22, 0.09).finish(0.12) }
pub fn shift_buggy(r: &mut Rng) -> S { S::zero(0.16).mix(clack(r, 1.5, 0.7), 0.9, 0.0).mix(clack(r, 1.15, 0.8), 0.6, 0.032).finish(0.06) }
pub fn crash_light(r: &mut Rng) -> S { let f = r.range(190.0, 250.0); S::zero(0.7).mix(thud(104.0, 0.040, 0.25), 0.9, 0.0).mix(body(0.6, r, f, &PLATE, 0.07), 0.62, 0.002).mix(clack(r, 0.6, 1.2), 0.6, 0.012).mix(bits(r, 0.4, 16, 1200.0, 3800.0, 3.0), 0.28, 0.03).finish(0.25) }
pub fn crash_heavy(r: &mut Rng) -> S { let f = r.range(104.0, 128.0); S::zero(1.45).mix(thud(52.0, 0.095, 0.5), 1.0, 0.0).mix(S::noise(0.4, r).lp4(1500.0).dec(0.0015, 0.055), 0.9, 0.0).mix(body(1.2, r, f, &PLATE, 0.08), 0.6, 0.004).mix(break_metal(r).cut(1.0), 0.45, 0.03).mix(glass(r, 0.7, 26), 0.34, 0.06).mix(bits(r, 0.9, 30, 1000.0, 3600.0, 4.0), 0.25, 0.10).drive(1.6).finish(0.5) }
pub fn wheels_down(r: &mut Rng) -> S { S::zero(0.75).mix(thud(66.0, 0.060, 0.32), 1.0, 0.0).mix(thud(80.0, 0.045, 0.25), 0.7, 0.075).mix(S::noise(0.15, r).lp(1200.0).hp(120.0).dec(0.002, 0.028), 0.6, 0.0).mix(creak(r, 0.22, 210.0, 160.0), 0.20, 0.10).mix(clack(r, 0.7, 1.2), 0.35, 0.09).mix(bits(r, 0.3, 12, 900.0, 2800.0, 3.0), 0.18, 0.05).finish(0.25) }
/// a flat bottom coming down on water
pub fn hull_slap(r: &mut Rng) -> S { let f = r.range(118.0, 140.0); S::zero(0.95).mix(S::noise(0.2, r).lp4(1700.0).dec(0.0008, 0.024), 1.0, 0.0).mix(thud(72.0, 0.050, 0.3), 0.9, 0.0).mix(wood(r, f, 0.3, 1.5), 0.55, 0.003).mix(splash(r, 0.75, 1.1), 0.55, 0.03).finish(0.35) }
pub fn plunge(r: &mut Rng) -> S { S::zero(1.45).mix(thud(58.0, 0.10, 0.5), 0.8, 0.0).mix(splash(r, 1.0, 1.9), 1.0, 0.0).mix(S::noise(1.2, r).hp(1400.0).lp(6000.0).swell(0.16, 0.08, 0.36), 0.55, 0.0).mix(splash(r, 0.6, 0.7), 0.35, 0.34).finish(0.5) }
pub fn ram(r: &mut Rng) -> S { S::zero(0.5).mix(thud(76.0, 0.055, 0.3), 1.0, 0.0).mix(S::noise(0.12, r).lp4(900.0).dec(0.001, 0.022), 0.8, 0.0).mix(body(0.3, r, 210.0, &PLATE, 0.06), 0.25, 0.004).mix(cloth(r, 0.22, 2200.0), 0.35, 0.05).finish(0.2) }
pub fn steam(r: &mut Rng) -> S { S::zero(1.3).mix(clack(r, 0.6, 1.5), 0.6, 0.0).mix(S::noise(1.2, r).vbp(0.8, |t| 4200.0 - 2000.0 * smooth(0.0, 1.0, t)).hold(0.02, 0.25, 0.26), 0.9, 0.02).mix(bits(r, 0.5, 14, 900.0, 2400.0, 3.0), 0.2, 0.05).finish(0.4) }
pub fn ignite(r: &mut Rng) -> S { S::zero(1.3).mix(S::noise(1.2, r).vlp(0.8, |t| 260.0 + 1900.0 * (-t / 0.22).exp()).swell(0.11, 0.05, 0.36), 1.0, 0.0).mix(thud(68.0, 0.09, 0.4), 0.7, 0.06).mix(bits(r, 1.0, 34, 1200.0, 4200.0, 3.0), 0.3, 0.12).finish(0.45) }
/// a seam gives: the sound that says get out
pub fn alarm(r: &mut Rng) -> S { let f = NOTE(81.0); S::zero(1.2).mix(clack(r, 0.8, 1.2), 0.8, 0.0).mix(sine(1.1, move |t| f * (1.0 + 0.5 * smooth(0.0, 0.9, t))).mix(sine(1.1, move |t| f * 1.06 * (1.0 + 0.5 * smooth(0.0, 0.9, t))), 0.7, 0.0).swell(0.5, 0.28, 0.2), 0.6, 0.0).mix(S::noise(1.1, r).vbp(2.5, |t| 1800.0 + 2600.0 * t).swell(0.55, 0.3, 0.2), 0.7, 0.0).finish(0.25) }
pub fn hot_tick(r: &mut Rng) -> S { let f = r.range(1500.0, 1750.0); S::zero(0.14).mix(body(0.12, r, f, &[(1.0, 1.0, 0.014), (1.52, 0.7, 0.009), (2.44, 0.4, 0.006)], 0.03), 1.0, 0.0).mix(click(r, 2600.0, 1.0), 0.5, 0.0).finish(0.04) }
/// panels and wheels coming back down after the blast
pub fn wreck(r: &mut Rng) -> S {
    let g = grains(1.15, r, 13, 0.8, |r, _| { let f = r.range(130.0, 520.0); if r.chance(0.7) { body(0.32, r, f, &PLATE, 0.08) } else { wood(r, f, 0.15, 0.9) } });
    S::zero(1.48).mix(g, 1.0, 0.0).mix(bits(r, 1.2, 40, 900.0, 4200.0, 4.0), 0.3, 0.0).mix(thud(70.0, 0.05, 0.3), 0.8, 0.30).mix(body(0.7, r, 160.0, &PLATE, 0.05), 0.55, 0.302).finish(0.4)
}
pub fn righted(r: &mut Rng) -> S { S::zero(1.4).mix(creak(r, 0.6, 130.0, 230.0), 0.6, 0.0).mix(cloth(r, 0.4, 1800.0), 0.3, 0.05).mix(wheels_down(r), 1.0, 0.62).finish(0.3) }
pub fn refuel(r: &mut Rng) -> S { let mut s = S::zero(1.4).mix(clack(r, 1.1, 0.9), 0.6, 0.0); for i in 0..6 { let f = 210.0 + 34.0 * i as f32 + r.range(-12.0, 12.0); s = s.mix(sine(0.13, move |t| f * (1.0 + 3.2 * t)).dec(0.008, 0.030), 0.8, 0.16 + 0.145 * i as f32) } s.mix(S::noise(0.95, r).bp(900.0, 1.0).swell(0.5, 0.35, 0.3), 0.22, 0.12).mix(clack(r, 0.9, 1.0), 0.7, 1.12).finish(0.12) }
/// The air lets go of the wings: heavy uneven shaking of the frame, wires that lose their note. The warning of a stall.
pub fn buffet(r: &mut Rng) -> S {
    let l = 2.0; let mut ev = vec![]; for k in 0..18 { let t = (k as f32 + r.range(0.0, 0.45)) / 18.0 * l; ev.push((t, thud(58.0 * r.range(0.9, 1.15), 0.03, 0.14).mix(body(0.09, r, 210.0, &PLATE, 0.10), 0.25, 0.0), r.range(0.45, 1.0))) }
    let flap = looped(S::noise(l + X, r).bp(520.0, 0.9), X).norm().map(|t, x| x * (0.35 + 0.65 * (t * cyc(9.0, l)).sin().max(0.0).powi(2))); S::zero(l).mix(wraps(r, l, ev).norm(), 0.8, 0.0).mix(flap, 0.40, 0.0)
}
/// a bullet goes into the vehicle one sits in: sheet metal right beside the ear, a splinter after it
pub fn body_hit(r: &mut Rng) -> S { let f = r.range(330.0, 520.0); S::zero(0.4).mix(click(r, 3400.0, 0.9), 0.7, 0.0).mix(body(0.3, r, f, &PLATE, 0.08).map(|t, x| x * (-t / 0.05).exp()), 0.9, 0.001).mix(thud(120.0, 0.02, 0.1), 0.6, 0.0).mix(chips(r, 0.12, 4, 1800.0, 4200.0), 0.2, 0.05).finish(0.12) }
/// A landing as one feels it from the seat: the springs bottom out, everything on board jumps once and settles
pub fn springs(r: &mut Rng) -> S { let s = S::zero(0.9).mix(thud(66.0, 0.07, 0.4), 1.0, 0.0).mix(body(0.4, r, 172.0, &PLATE, 0.06).map(|t, x| x * (-t / 0.09).exp()), 0.75, 0.004).mix(S::noise(0.25, r).bp(480.0, 0.8).dec(0.002, 0.05), 0.6, 0.0); let rattle = grains(0.5, r, 16, 1.4, |r, _| { let f = r.range(420.0, 1500.0); body(0.06, r, f, &PLATE, 0.05).map(|t, x| x * (-t / 0.012).exp()) }); s.mix(rattle, 0.32, 0.05).mix(creak(r, 0.3, 160.0, 120.0), 0.22, 0.16).drive(1.3).finish(0.2) }
