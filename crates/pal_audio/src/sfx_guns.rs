//! Real gun types. A shot is what a shot consists of: the pressure pulse and its echo off the ground, the shock front, the gas that follows, the weight below, then
//! the action working. Brass, the answer of the surroundings and the distant sound are their own clips.
use super::*;
pub struct Real { pub len: f32, /// length of the pressure pulse, ms: 5.56 about 1.1, 7.62 1.5, 12 gauge 2.6
    pub pulse: f32, pub shock: f32, /// gas: where it starts and ends (Hz), how long it lasts
    pub gas: (f32, f32, f32, f32), /// weight: Hz, seconds, amount
    pub low: (f32, f32, f32), /// bolt back and bolt home: when, how much, and the pitch of the steel
    pub back: (f32, f32), pub home: (f32, f32), pub steel: f32, /// what barrel, receiver and stock colour the blast with: Hz, amount. This is what tells two guns apart
    pub bark: (f32, f32), /// a second, duller blow off the ground and the shooter's surroundings: when, how much
    pub slap: (f32, f32) }
pub const BATTLE: Real = Real { len: 0.52, pulse: 1.5, shock: 1.9, gas: (12000.0, 1500.0, 0.048, 1.2), low: (80.0, 0.080, 0.42), back: (0.034, 0.22), home: (0.094, 0.30), steel: 880.0, bark: (720.0, 0.85), slap: (0.026, 0.32) };
/// steel on steel, held in a hand and a stock: short, hard, no ringing
pub fn iron(r: &mut Rng, f: f32, ring: f32) -> S { S::zero(0.16).mix(body(0.15, r, f, &[(1.0, 1.0, 0.009 * ring), (1.47, 0.9, 0.010 * ring), (2.09, 0.8, 0.008 * ring), (2.96, 0.6, 0.006 * ring), (4.3, 0.4, 0.004 * ring)], 0.05), 1.0, 0.0).mix(S::noise(0.03, r).bp(2700.0, 0.6).dec(0.0001, 0.0028), 0.9, 0.0).mix(thud(f * 0.17, 0.012, 0.07), 0.55, 0.0) }
pub fn blast(r: &mut Rng, g: &Real) -> S {
    let mut v = |x: f32, j: f32| x * (1.0 + r.range(-j, j)); let (p, gt, lf, lt, st, back, home, echo) = (v(g.pulse, 0.10) * 0.001, v(g.gas.2, 0.12), v(g.low.0, 0.05), v(g.low.1, 0.10), v(g.steel, 0.05), v(g.back.0, 0.08), v(g.home.0, 0.06), v(0.0026, 0.20)); let l = g.len;
    let pulse = S::zero(0.05).map(|t, _| { let u = t / p; (1.0 - u) * (-1.1 * u).exp() }).drive(1.6); let ground = pulse.clone().lp(3200.0);
    let shock = S::noise(0.03, r).hp(1400.0).dec(0.00005, 0.0024).drive(2.4);
    // torn, not hissed: the gas is chopped by its own turbulence
    let rough = S::noise(l, r).lp4(240.0).norm(); let (f0, f1) = (g.gas.0, g.gas.1); let gas = S::noise(l, r).hp(170.0).vlp(0.8, |t| f1 + (f0 - f1) * (-t / (gt * 0.55)).exp()).norm(); let gas = gas.map(|t, x| x * (0.62 + 0.7 * rough.0[((t * SR) as usize).min(rough.0.len().saturating_sub(1))])).dec(0.0004, gt).drive(2.6);
    // what a small speaker can still play of the weight
    let bark = S::noise(l, r).bp(g.bark.0 * r.range(0.96, 1.04), 0.9).norm().dec(0.0003, gt.max(0.016) * 0.9).drive(2.0); let slap = S::noise(l * 0.6, r).lp4((g.bark.0 * 1.6).min(2600.0)).hp(110.0).norm().dec(0.003, gt * 0.9);
    let weight = S::noise(l, r).lp4(lf * 2.6).hp(38.0).norm().dec(0.0014, lt).drive(2.0); let knock = sine(l, |t| lf * (1.0 + 1.5 * (-t / 0.010).exp())).dec(0.0004, lt * 0.55).drive(1.6);
    S::zero(l).mix(pulse, 0.95, 0.0).mix(ground, 0.45, echo).mix(shock, g.shock, 0.0).mix(bark, g.bark.1, 0.0).mix(slap, g.slap.1, g.slap.0).mix(gas, g.gas.3, 0.0002).mix(weight, g.low.2, 0.0006).mix(knock, g.low.2 * 0.6, 0.0).drive(1.8)
        .mix(iron(r, st, 1.1), g.back.1, back).mix(iron(r, st * 0.80, 1.4), g.home.1, home).finish(l * 0.35)
}
/// From far away the crack is gone: a dull blow, then the country answers in one long roll
pub fn away(r: &mut Rng, lf: f32, bright: f32, tau: f32, roll: f32) -> S {
    let l = 1.48; let mut s = S::zero(l).mix(S::noise(0.5, r).lp4(bright).hp(lf * 0.7).dec(0.0016, tau), 1.0, 0.0).mix(S::noise(0.6, r).lp4(lf * 2.2).dec(0.003, tau * 1.6).norm(), 0.75, 0.0).mix(sine(0.3, |t| lf * (1.0 + 0.6 * (-t / 0.014).exp())).dec(0.0015, tau * 0.7), 0.5, 0.0);
    for _ in 0..16 { let u = r.f(); let t = 0.05 + 0.95 * u.powf(1.4); let (f, d) = (bright * (0.62 - 0.36 * u) * r.range(0.8, 1.2), 0.02 + 0.05 * u); let n = S::noise(0.34, r).lp4(f).hp(90.0).dec(0.010 + 0.02 * u, d).norm(); s = s.mix(n, roll * r.range(0.35, 1.0) * (-t / 0.36).exp(), t) }
    s.finish(0.5)
}
/// an empty case: on something hard it sings and hops, on soil it only ticks
pub fn case(r: &mut Rng, f: f32, hard: bool) -> S {
    let f = f * r.range(0.93, 1.08); if !hard { return S::zero(0.24).mix(S::noise(0.02, r).bp(1500.0, 0.9).dec(0.0004, 0.003), 1.0, 0.0).mix(modal(0.06, &[(f, 1.0, 0.006), (f * 2.4, 0.4, 0.003)]), 0.6, 0.0).mix(S::noise(0.02, r).bp(1200.0, 0.9).dec(0.0004, 0.003), 0.35, r.range(0.08, 0.12)).finish(0.06) }
    let mut s = S::zero(0.62); let (mut t, mut dt, mut g) = (0.0, r.range(0.10, 0.15), 1.0f32); for _ in 0..6 { let k = f * r.range(0.96, 1.05); s = s.mix(modal(0.3, &[(k, 1.0, 0.030 * g.sqrt()), (k * 2.18, 0.8, 0.020 * g.sqrt()), (k * 3.9, 0.35, 0.010)]).mix(click(r, 4200.0, 0.4), 0.35, 0.0), g, t); t += dt; dt *= 0.60; g *= 0.52 } s.finish(0.15)
}
/// catch, the magazine drags out, and it is gone from the well
pub fn mag_out(r: &mut Rng, f: f32) -> S { S::zero(0.40).mix(iron(r, f * 1.7, 0.7), 0.95, 0.0).mix(S::noise(0.12, r).vbp(1.0, |t| 1500.0 - 4200.0 * t).swell(0.06, 0.03, 0.03), 0.5, 0.035).mix(thud(190.0, 0.020, 0.1), 0.45, 0.13).mix(iron(r, f * 0.75, 0.7), 0.35, 0.132).finish(0.08) }
/// lips find the well, then the palm drives it home
pub fn mag_in(r: &mut Rng, f: f32) -> S { S::zero(0.34).mix(iron(r, f * 1.25, 0.6), 0.28, 0.0).mix(S::noise(0.06, r).bp(1000.0, 1.0).swell(0.035, 0.02, 0.015), 0.45, 0.010).mix(iron(r, f * 0.78, 1.2), 1.0, 0.062).mix(thud(118.0, 0.030, 0.14), 0.85, 0.062).drive(1.3).finish(0.08) }
/// revolver: the latch, the cylinder swings out, the rod throws six cases out, then five rounds go in one by one (fits a reload of 2.2 s)
pub fn cylinder_out(r: &mut Rng) -> S {
    let mut s = S::zero(1.85).mix(click(r, 2600.0, 1.0), 0.6, 0.0).mix(iron(r, 1250.0, 0.9), 0.85, 0.045).mix(iron(r, 820.0, 1.1), 0.9, 0.24).mix(thud(210.0, 0.014, 0.08), 0.5, 0.24);
    let mut t = 0.30; for _ in 0..6 { let f = r.range(2900.0, 4000.0); s = s.mix(case(r, f, true).norm(), r.range(0.10, 0.20), t); t += r.range(0.015, 0.06) }
    for i in 0..5 { let at = 0.86 + 0.185 * i as f32 + r.range(-0.012, 0.012); let f = r.range(1500.0, 1750.0); s = s.mix(S::noise(0.05, r).bp(1900.0, 1.2).swell(0.025, 0.014, 0.010), 0.30, at - 0.03).mix(iron(r, f, 0.5), 0.5, at).mix(thud(260.0, 0.008, 0.05), 0.3, at) } s.finish(0.06)
}
/// the sixth round, and the thumb turns the cylinder: small ratchet teeth
pub fn cylinder_turn(r: &mut Rng) -> S { let mut s = S::zero(0.30).mix(iron(r, 1580.0, 0.5), 0.9, 0.0).mix(thud(260.0, 0.008, 0.05), 0.5, 0.0); for i in 0..5 { let k = i as f32; s = s.mix(click(r, 3000.0, 0.7), 0.55 - 0.06 * k, 0.075 + 0.030 * k) } s.finish(0.05) }
/// swung home: a solid clack and the latch behind it
pub fn cylinder_shut(r: &mut Rng) -> S { S::zero(0.24).mix(iron(r, 900.0, 1.3), 1.0, 0.0).mix(thud(150.0, 0.022, 0.12), 0.8, 0.0).mix(iron(r, 2100.0, 0.6), 0.5, 0.028).drive(1.3).finish(0.07) }
/// the bolt is let go and slams on a fresh round
pub fn bolt(r: &mut Rng, f: f32) -> S { S::zero(0.24).mix(iron(r, f * 1.6, 0.6), 0.35, 0.0).mix(iron(r, f * 0.86, 1.7), 1.0, 0.030).mix(thud(105.0, 0.026, 0.12), 0.7, 0.030).mix(iron(r, f, 1.0), 0.22, 0.060).drive(1.4).finish(0.07) }
/// shouldered: strap and sleeve, the palm on the grip, the other hand under the barrel
pub fn draw(r: &mut Rng, f: f32, secs: f32) -> S { S::zero(secs + 0.18).mix(cloth(r, secs * 0.9, 2400.0), 0.9, 0.0).mix(thud(175.0, 0.016, 0.08), 0.8, 0.0).mix(iron(r, f * 1.2, 0.6), 0.55, 0.0).mix(thud(140.0, 0.022, 0.1), 0.9, secs * 0.85).mix(iron(r, f * 0.7, 0.8), 0.40, secs * 0.85).finish(0.07) }
/// the hammer falls on nothing
pub fn dry(r: &mut Rng, f: f32) -> S { S::zero(0.14).mix(iron(r, f * 1.9, 0.55), 1.0, 0.0).mix(iron(r, f * 1.1, 0.5), 0.3, 0.007).finish(0.04) }
/// six barrels: each shot short and hard, because the next one is 60 ms behind
pub const ROTARY: Real = Real { len: 0.3, pulse: 1.3, shock: 1.1, gas: (8500.0, 900.0, 0.018, 1.1), low: (74.0, 0.04, 0.72), back: (0.018, 0.06), home: (0.034, 0.06), steel: 700.0, bark: (1000.0, 0.9), slap: (0.02, 0.0) };
/// a turn of the barrel cluster at full speed (rate 1): motor, straight-cut gears, and six barrels passing the air
pub fn spin(r: &mut Rng) -> S {
    let l = 2.0; let w = move |t: f32, hz: f32| (t * cyc((hz * l).round(), l)).sin(); let gear = S::zero(l).map(|t, _| { let k = 0.8 + 0.2 * w(t, 16.0); (w(t, 540.0) + 0.55 * w(t, 1080.0) + 0.35 * w(t, 1621.0) + 0.5 * w(t, 270.0) + 0.3 * w(t, 811.0)) * k }).drive(1.6);
    let grind = looped(S::noise(l + X, r).bp(1500.0, 0.7), X).norm().map(|t, x| x * (0.6 + 0.4 * w(t, 96.0))); let air = looped(S::pink(l + X, r).hp(150.0).lp(800.0), X).norm().map(|t, x| x * (0.65 + 0.35 * w(t, 96.0)));
    let mut ev = vec![]; for k in 0..32 { let f = 640.0 * r.range(0.96, 1.04); ev.push((k as f32 / 16.0 + 0.02, iron(r, f, 0.7), 0.55 + 0.45 * (k % 2) as f32)) }
    gear.norm().g(0.34).mix(grind, 0.75, 0.0).mix(air, 0.8, 0.0).mix(wraps(r, l, ev).cut(l), 0.4, 0.0)
}
/// the clutch bites / the cluster runs down against its brake
pub fn clutch(r: &mut Rng, off: bool) -> S { let a = iron(r, if off { 520.0 } else { 700.0 }, 1.2); S::zero(0.35).mix(a, 1.0, 0.0).mix(thud(if off { 95.0 } else { 130.0 }, 0.03, 0.15), 0.7, 0.0).mix(S::noise(0.2, r).bp(1300.0, 0.9).swell(0.05, 0.03, 0.05), 0.3, 0.0).finish(0.08) }
/// heavy gun lifted by two handles, a belt of brass drapes over the feed
pub fn draw_heavy(r: &mut Rng, secs: f32) -> S { let mut s = draw(r, 560.0, secs); for k in 0..5 { let f = r.range(1500.0, 2100.0); let x = iron(r, f, 0.6); s = s.mix(x, 0.16, secs * (0.35 + 0.1 * k as f32)) } s.finish(0.08) }
/// the round leaves the tube on a hard booster charge, half of it goes out of the back; the motor lights a little later
pub fn rocket(r: &mut Rng) -> S {
    let l = 1.40; let f = r.range(0.95, 1.05); let g = Real { len: 0.6, pulse: 3.2 * f, shock: 0.9, gas: (6500.0, 420.0, 0.075, 1.3), low: (58.0 * f, 0.13, 0.75), back: (0.06, 0.05), home: (0.10, 0.05), steel: 520.0, bark: (420.0, 0.8), slap: (0.05, 0.3) };
    let back = S::noise(0.7, r).hp(90.0).vlp(0.8, |t| 380.0 + 3000.0 * (-t / 0.07).exp()).hold(0.004, 0.03, 0.11).drive(2.2); let motor = S::noise(l, r).vbp(0.6, |t| 2700.0 - 1500.0 * smooth(0.15, 1.0, t)).hold(0.03, 0.10, 0.26); let tear = S::noise(l, r).lp4(70.0).norm(); let motor = motor.map(|t, x| x * (0.7 + 0.5 * tear.0[((t * SR) as usize).min(tear.0.len().saturating_sub(1))]));
    S::zero(l).mix(blast(r, &g), 1.0, 0.0).mix(back, 0.8, 0.002).mix(motor, 0.55, 0.13).drive(1.3).finish(0.4)
}
/// a round is taken from the back: strap, wood and steel
pub fn round_out(r: &mut Rng) -> S { S::zero(0.55).mix(iron(r, 900.0, 0.7), 0.7, 0.0).mix(cloth(r, 0.35, 2000.0), 0.9, 0.04).mix(wood(r, 420.0, 0.12, 0.6), 0.5, 0.22).mix(thud(170.0, 0.02, 0.1), 0.6, 0.30).finish(0.1) }
/// the tail slides down the tube and seats with a hollow knock
pub fn round_in(r: &mut Rng) -> S { S::zero(0.55).mix(S::noise(0.07, r).bp(1300.0, 1.2).swell(0.03, 0.02, 0.03), 0.6, 0.0).mix(thud(112.0, 0.045, 0.2), 1.0, 0.062).mix(iron(r, 620.0, 1.5), 0.9, 0.062).mix(modal(0.4, &[(236.0, 1.0, 0.06), (471.0, 0.5, 0.045), (712.0, 0.3, 0.03)]), 0.45, 0.064).finish(0.12) }
pub fn round_lock(r: &mut Rng) -> S { S::zero(0.22).mix(iron(r, 1150.0, 0.8), 0.8, 0.0).mix(iron(r, 760.0, 1.2), 1.0, 0.055).finish(0.06) }
/// 5.56 out of a short barrel: sharper and lighter than the battle rifle
pub const M4: Real = Real { len: 0.42, pulse: 1.1, shock: 1.9, gas: (13500.0, 2500.0, 0.023, 1.3), low: (98.0, 0.042, 0.24), back: (0.028, 0.20), home: (0.075, 0.25), steel: 1050.0, bark: (1500.0, 0.95), slap: (0.018, 0.12) };
/// 9 mm, heavy bolt that travels the whole receiver
pub const UZI: Real = Real { len: 0.34, pulse: 0.9, shock: 0.4, gas: (3300.0, 500.0, 0.025, 0.95), low: (112.0, 0.048, 0.66), back: (0.030, 0.34), home: (0.066, 0.38), steel: 640.0, bark: (470.0, 1.5), slap: (0.02, 0.0) };
/// service pistol: the slide is close to the ear
pub const PISTOL: Real = Real { len: 0.40, pulse: 0.8, shock: 1.7, gas: (11500.0, 1800.0, 0.013, 1.0), low: (140.0, 0.026, 0.16), back: (0.026, 0.42), home: (0.068, 0.48), steel: 1750.0, bark: (2100.0, 1.25), slap: (0.02, 0.0) };
/// 12 gauge, nothing moves until the hand does it
pub const PUMP: Real = Real { len: 0.70, pulse: 2.6, shock: 0.5, gas: (5400.0, 380.0, 0.066, 1.2), low: (57.0, 0.12, 0.78), back: (0.05, 0.0), home: (0.10, 0.0), steel: 700.0, bark: (300.0, 1.25), slap: (0.034, 0.30) };
/// semi-automatic 12 gauge
pub const SEMI12: Real = Real { len: 0.6, pulse: 2.3, shock: 0.5, gas: (5000.0, 480.0, 0.036, 1.15), low: (74.0, 0.075, 0.55), back: (0.045, 0.36), home: (0.125, 0.42), steel: 900.0, bark: (380.0, 1.2), slap: (0.024, 0.15) };
/// full rifle round from a long barrel
pub const BOLT308: Real = Real { len: 0.95, pulse: 1.7, shock: 2.4, gas: (15000.0, 1500.0, 0.07, 1.25), low: (64.0, 0.09, 0.28), back: (0.05, 0.0), home: (0.1, 0.0), steel: 900.0, bark: (1050.0, 0.55), slap: (0.074, 0.8) };
/// heaviest shoulder gun: long push, a big steel action behind it
pub const SPAS: Real = Real { len: 0.95, pulse: 3.0, shock: 1.1, gas: (6800.0, 300.0, 0.118, 1.45), low: (44.0, 0.15, 0.85), back: (0.066, 0.62), home: (0.178, 0.8), steel: 540.0, bark: (200.0, 1.0), slap: (0.08, 0.75) };
/// 5.56 with the action beside the cheek, muffled by a polymer stock; three rounds in 0.15 s
pub const AUG: Real = Real { len: 0.32, pulse: 1.1, shock: 2.2, gas: (13500.0, 2000.0, 0.022, 1.05), low: (145.0, 0.05, 0.72), back: (0.024, 0.1), home: (0.058, 0.14), steel: 1500.0, bark: (420.0, 1.2), slap: (0.014, 0.5) };
/// small fast round: nearly all crack
pub const P90: Real = Real { len: 0.24, pulse: 0.7, shock: 1.9, gas: (15000.0, 3200.0, 0.01, 1.0), low: (175.0, 0.018, 0.16), back: (0.016, 0.1), home: (0.04, 0.14), steel: 2000.0, bark: (2700.0, 0.9), slap: (0.02, 0.0) };
/// magazine-fed 12 gauge: the bolt of a rifle and the push of a shotgun
pub const BOX12: Real = Real { len: 0.62, pulse: 2.4, shock: 1.6, gas: (11500.0, 2400.0, 0.019, 1.15), low: (60.0, 0.07, 1.0), back: (0.062, 0.62), home: (0.19, 0.8), steel: 600.0, bark: (1350.0, 1.0), slap: (0.02, 0.0) };
/// the heaviest pistol: a rifle's push out of a hand
pub const HEAVY_PISTOL: Real = Real { len: 0.6, pulse: 1.8, shock: 1.0, gas: (8200.0, 1300.0, 0.066, 1.2), low: (104.0, 0.06, 0.8), back: (0.046, 0.72), home: (0.122, 0.85), steel: 1250.0, bark: (360.0, 1.15), slap: (0.034, 0.45) };
/// magnum from an open cylinder: a flat hard crack and nothing moves behind it
pub const REVOLVER: Real = Real { len: 0.7, pulse: 1.3, shock: 2.6, gas: (15000.0, 2000.0, 0.05, 1.2), low: (96.0, 0.05, 0.2), back: (0.05, 0.0), home: (0.1, 0.0), steel: 1400.0, bark: (1450.0, 1.0), slap: (0.066, 0.95) };
/// .50 rifle: the muzzle brake throws it back at the shooter and the ground answers
pub const HEAVY_SNIPER: Real = Real { len: 1.15, pulse: 3.4, shock: 2.2, gas: (11000.0, 420.0, 0.14, 1.5), low: (41.0, 0.2, 0.95), back: (0.064, 0.36), home: (0.19, 0.46), steel: 470.0, bark: (320.0, 1.1), slap: (0.072, 0.7) };
/// 5.56 from a long barrel in a short gun, three at a time: thin, bright and dry
pub const BURST_RIFLE: Real = Real { len: 0.46, pulse: 0.8, shock: 2.4, gas: (16000.0, 6000.0, 0.007, 1.0), low: (240.0, 0.014, 0.06), back: (0.022, 0.62), home: (0.05, 0.78), steel: 2050.0, bark: (3900.0, 1.1), slap: (0.066, 1.1) };
/// fore-end back, fore-end forward: two blows with a steel tube sliding between them
pub fn pump(r: &mut Rng) -> S { let j = r.range(0.95, 1.05); S::zero(0.46).mix(iron(r, 820.0, 0.8), 0.45, 0.0).mix(slide(r, 0.10, 1200.0, 2000.0), 0.45, 0.008).mix(iron(r, 640.0, 1.4), 1.0, 0.105 * j).mix(thud(125.0, 0.024, 0.12), 0.5, 0.105 * j).mix(slide(r, 0.09, 2000.0, 1300.0), 0.42, 0.175 * j).mix(iron(r, 560.0, 1.6), 1.1, 0.262 * j).mix(thud(105.0, 0.030, 0.14), 0.8, 0.262 * j).drive(1.3).finish(0.1) }
/// handle up, back, forward, down
pub fn turn_bolt(r: &mut Rng) -> S { S::zero(0.78).mix(iron(r, 1150.0, 1.0), 0.65, 0.0).mix(slide(r, 0.13, 1400.0, 2500.0), 0.40, 0.085).mix(iron(r, 800.0, 1.6), 0.95, 0.215).mix(thud(130.0, 0.022, 0.1), 0.4, 0.215).mix(slide(r, 0.12, 2500.0, 1400.0), 0.38, 0.34).mix(iron(r, 700.0, 1.5), 1.0, 0.465).mix(thud(115.0, 0.026, 0.12), 0.6, 0.465).mix(iron(r, 980.0, 0.9), 0.8, 0.575).drive(1.3).finish(0.12) }
/// a shell pushed under the gate until the stop catches it
pub fn shell(r: &mut Rng) -> S { let f = r.range(0.95, 1.05); S::zero(0.24).mix(slide(r, 0.05, 800.0, 1300.0), 0.6, 0.0).mix(iron(r, 760.0 * f, 0.8), 0.9, 0.052).mix(thud(165.0 * f, 0.020, 0.09), 0.6, 0.052).mix(iron(r, 1500.0 * f, 0.6), 0.35, 0.088).finish(0.06) }
/// a fast bullet is heard before its gun: the crack passes, then the blow arrives
pub fn cracked(r: &mut Rng, lf: f32, bright: f32, tau: f32, roll: f32, crack: f32, gap: f32) -> S { let gap = gap * r.range(0.9, 1.1); let a = away(r, lf, bright, tau, roll); let c = S::noise(0.05, r).hp(1100.0).lp(5200.0).dec(0.0002, 0.0055).norm(); S::zero(1.49).mix(a.norm(), 1.0, gap).mix(c, crack, 0.0).cut(1.49).finish(0.4) }
/// the striker inside a steel shell: one hard bright tick over a spit of burning powder
pub fn fuse(r: &mut Rng) -> S { let f = r.range(0.985, 1.015); S::zero(0.09).mix(modal(0.09, &[(2480.0 * f, 1.0, 0.011), (3910.0 * f, 0.9, 0.009), (6120.0 * f, 0.6, 0.006)]), 1.0, 0.0).mix(S::noise(0.06, r).bp(5200.0, 0.8).dec(0.0004, 0.009), 0.7, 0.0).finish(0.02) }
/// A wall of air: it leans on the ear, passes and pulls back. No crack, no fire, nothing falls
pub fn push(r: &mut Rng) -> S {
    let l = 1.45; let j = r.range(0.95, 1.05); let sub = sine(l, move |t| 34.0 * j * (1.0 + 1.9 * (-t / 0.075).exp())).hold(0.006, 0.05, 0.13).drive(1.9); let wall = S::noise(l, r).vlp(0.9, |t| 150.0 + 800.0 * (-t / 0.09).exp()).hold(0.007, 0.03, 0.12).drive(2.2);
    let wake = S::noise(l, r).vbp(0.9, |t| 300.0 + 520.0 * smooth(0.10, 0.75, t)).swell(0.34, 0.13, 0.30); let ring = sine(l, move |t| 148.0 * j * (1.0 - 0.28 * smooth(0.0, 0.5, t))).swell(0.03, 0.02, 0.20);
    S::zero(l).mix(sub, 1.0, 0.0).mix(wall, 1.0, 0.0).mix(wake.norm(), 0.34, 0.0).mix(ring, 0.30, 0.0).cut(l).lp4(2600.0).finish(0.5)
}

/// A shot thrown back by a slope or a row of houses: many copies of the thump, each from another spot, so it swells for a moment and has no edge.
pub fn answer(r: &mut Rng, lf: f32, bright: f32, tau: f32) -> S {
    let mut s = S::zero(1.3); for i in 0..9 { let u = i as f32 / 8.0; let t = 0.16 * u.powf(1.3) * r.range(0.85, 1.15); let f = bright * (1.0 - 0.45 * u); let thump = S::noise(0.7, r).lp4(f).hp(lf * 0.7).dec(0.006, tau * r.range(0.8, 1.3)).norm(); s = s.mix(thump, r.range(0.5, 1.0) * (1.0 - 0.5 * u), t) }
    let low = S::noise(1.1, r).lp4(lf * 2.0).dec(0.02, tau * 2.2).norm(); s.mix(low, 0.7, 0.02).finish(0.35)
}
