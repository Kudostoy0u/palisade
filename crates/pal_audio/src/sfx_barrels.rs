//! Two guns that load by hand: the double-barrel shotgun that breaks open, and the six-shot grenade launcher with its drum.
use super::guns::{Real, iron};
use super::*;

/// 12 gauge out of two short barrels with nothing behind them but a block of steel: a deep, short blow. No action moves and little answers.
pub const DOUBLE: Real = Real { len: 0.62, pulse: 3.4, shock: 1.0, gas: (4200.0, 260.0, 0.034, 1.25), low: (43.0, 0.085, 1.0), back: (0.05, 0.0), home: (0.10, 0.0), steel: 620.0, bark: (215.0, 1.35), slap: (0.02, 0.0) };

/// a paper-and-brass shell in or out of a steel chamber: a scrape and a round, hollow stop
fn hull_in(r: &mut Rng, f: f32) -> S { S::zero(0.22).mix(slide(r, 0.06, 900.0, 1500.0), 0.40, 0.0).mix(modal(0.12, &[(f, 1.0, 0.016), (f * 2.02, 0.5, 0.010), (f * 3.1, 0.25, 0.006)]), 0.75, 0.058).mix(iron(r, f * 2.3, 0.6), 0.55, 0.058).mix(thud(170.0, 0.016, 0.08), 0.5, 0.058).finish(0.05) }
/// The thumb pushes the lever, the barrels drop until the hinge stops them, both cases are pulled out (0.24 s); at 1.4 s the first new shell goes in.
/// Fits reloads of 2.2 to 2.6 s; the cases on the ground are clips of their own, see `Audio::cases_fall`.
pub fn open(r: &mut Rng) -> S {
    let f = r.range(0.97, 1.03); S::zero(1.62).mix(iron(r, 1450.0 * f, 0.6), 0.6, 0.0).mix(click(r, 2400.0, 1.0), 0.4, 0.004).mix(slide(r, 0.09, 700.0, 460.0), 0.35, 0.035)
        .mix(iron(r, 560.0 * f, 1.8), 1.0, 0.130).mix(thud(112.0, 0.034, 0.16), 0.9, 0.130).mix(iron(r, 1050.0, 0.7), 0.30, 0.152)
        .mix(slide(r, 0.08, 1300.0, 2300.0), 0.60, 0.205).mix(modal(0.12, &[(395.0 * f, 1.0, 0.018), (810.0 * f, 0.5, 0.010)]), 0.45, 0.262).mix(cloth(r, 0.30, 1500.0), 0.16, 0.84).mix(hull_in(r, 520.0 * f).norm(), 0.75, 1.34).finish(0.06)
}
/// the second shell, a little higher because the first one lies beside it
pub fn load(r: &mut Rng) -> S { let f = 575.0 * r.range(0.97, 1.03); hull_in(r, f) }
/// the barrels come up and the bolt catches them: one heavy clap of steel
pub fn shut(r: &mut Rng) -> S { let f = r.range(0.97, 1.03); S::zero(0.30).mix(iron(r, 500.0 * f, 2.0), 1.0, 0.0).mix(thud(98.0, 0.036, 0.18), 1.0, 0.0).mix(iron(r, 1240.0 * f, 0.8), 0.55, 0.018).drive(1.4).finish(0.08) }

/// A tube open at one end speaks at its own pitch and at three and five times that: this is what makes a thump hollow.
fn tube(r: &mut Rng, f: f32, secs: f32, tau: f32) -> S { let breath = S::noise(secs, r).lp4(f * 6.0).norm(); S::zero(secs).mix(breath.clone().bp(f, 7.0).norm(), 1.0, 0.0).mix(breath.clone().bp(f * 3.0, 9.0).norm(), 0.42, 0.0).mix(breath.bp(f * 5.0, 10.0).norm(), 0.18, 0.0).dec(0.0015, tau) }
/// The launcher pushes instead of cracking: a puff in a wide tube, no shock front. Then its spring turns the drum by one chamber.
pub fn lob(r: &mut Rng) -> S {
    let f = r.range(0.96, 1.04); let l = 0.62; let puff = S::noise(0.2, r).lp4(1300.0).hp(120.0).dec(0.0012, 0.020).norm(); let push = sine(l, move |t| 96.0 * f * (1.0 + 1.1 * (-t / 0.014).exp())).dec(0.0010, 0.022).drive(1.5).norm(); let air = S::noise(l, r).lp4(210.0).hp(50.0).dec(0.002, 0.048).norm(); let ring = modal(l, &[(232.0 * f, 1.0, 0.050), (699.0 * f, 0.45, 0.026), (1168.0 * f, 0.18, 0.014)]);
    let thump = S::zero(l).mix(push, 0.80, 0.0).mix(air, 0.55, 0.0).mix(tube(r, 232.0 * f, 0.4, 0.055).norm(), 0.95, 0.0).mix(ring.norm(), 0.55, 0.001).mix(puff, 0.60, 0.0).drive(1.4).norm();
    thump.mix(turn(r).norm(), 0.30, 0.150).finish(0.10)
}
/// one chamber further: the pawl lifts, the drum swings, the stop catches it
fn turn(r: &mut Rng) -> S { S::zero(0.24).mix(click(r, 2600.0, 0.9), 0.5, 0.0).mix(click(r, 3000.0, 0.7), 0.35, 0.026).mix(click(r, 3100.0, 0.7), 0.35, 0.048).mix(iron(r, 940.0, 1.0), 1.0, 0.078).mix(thud(185.0, 0.014, 0.08), 0.5, 0.078).finish(0.04) }
/// catch, and the heavy drum swings out of the frame
pub fn drum_out(r: &mut Rng) -> S { S::zero(0.44).mix(iron(r, 1300.0, 0.7), 0.7, 0.0).mix(slide(r, 0.13, 620.0, 900.0), 0.45, 0.045).mix(iron(r, 480.0, 1.7), 1.0, 0.175).mix(thud(120.0, 0.030, 0.14), 0.8, 0.175).finish(0.10) }
/// one charge drops into its chamber, the thumb presses it home and the drum moves on
pub fn drum_load(r: &mut Rng) -> S { let f = r.range(0.95, 1.05); S::zero(0.42).mix(slide(r, 0.08, 520.0, 800.0), 0.55, 0.0).mix(modal(0.2, &[(268.0 * f, 1.0, 0.034), (806.0 * f, 0.45, 0.018)]), 0.80, 0.078).mix(iron(r, 700.0 * f, 0.9), 0.75, 0.078).mix(thud(140.0, 0.022, 0.1), 0.7, 0.078).mix(click(r, 2700.0, 0.9), 0.45, 0.235).mix(iron(r, 1120.0 * f, 0.6), 0.45, 0.262).finish(0.06) }
/// swung back and locked, then the wound spring takes up its slack
pub fn drum_in(r: &mut Rng) -> S { S::zero(0.36).mix(iron(r, 430.0, 1.9), 1.0, 0.0).mix(thud(104.0, 0.036, 0.16), 0.9, 0.0).mix(iron(r, 1180.0, 0.8), 0.6, 0.034).mix(click(r, 2600.0, 0.9), 0.35, 0.105).mix(click(r, 2900.0, 0.8), 0.28, 0.140).drive(1.3).finish(0.08) }

#[derive(Clone, Copy)] pub enum On { Ground, Stone, Wood, Metal }
/// A charge of a good quarter kilo comes down: its own short, dull knock, and what it lands on answers louder than itself.
pub fn bounce(r: &mut Rng, on: On) -> S {
    let f = r.range(0.94, 1.06); let own = modal(0.12, &[(610.0 * f, 1.0, 0.010), (1390.0 * f, 0.5, 0.006)]);
    let (own_g, s) = match on {
        On::Ground => (0.22, S::zero(0.30).mix(thud(96.0 * f, 0.032, 0.18), 1.0, 0.0).mix(S::noise(0.14, r).lp4(900.0).dec(0.0015, 0.020).norm(), 0.55, 0.0).mix(bits(r, 0.16, 9, 700.0, 2400.0, 3.0).norm(), 0.18, 0.012)),
        On::Stone => (0.75, S::zero(0.30).mix(thud(160.0 * f, 0.015, 0.1), 0.8, 0.0).mix(click(r, 2100.0, 1.2), 0.8, 0.0).mix(bits(r, 0.12, 7, 1800.0, 4800.0, 2.0).norm(), 0.20, 0.010)),
        On::Wood => (0.35, S::zero(0.36).mix(wood(r, 205.0 * f, 0.30, 1.3), 1.0, 0.0).mix(thud(118.0 * f, 0.026, 0.14), 0.8, 0.0).mix(click(r, 1700.0, 1.0), 0.3, 0.0)),
        On::Metal => (0.45, S::zero(0.62).mix(body(0.6, r, 330.0 * f, &PLATE, 0.05), 1.0, 0.0).mix(click(r, 2300.0, 1.2), 0.7, 0.0).mix(thud(150.0 * f, 0.018, 0.1), 0.6, 0.0)),
    };
    s.norm().mix(own.norm(), own_g, 0.0).finish(0.08)
}
/// The charge bursts: a sharp crack and a short body. It has neither the long fire nor the depth of a rocket's blast.
pub fn burst(r: &mut Rng) -> S {
    let l = 1.0; let j = r.range(0.95, 1.05); let sub = sine(l, move |t| 58.0 * j * (1.0 + 2.2 * (-t / 0.030).exp())).hold(0.0006, 0.015, 0.060).drive(2.0); let body = S::noise(l, r).vlp(0.8, |t| 420.0 + 6500.0 * (-t / 0.030).exp()).hold(0.0003, 0.008, 0.075).drive(3.0);
    let crack = S::noise(0.12, r).hp(1700.0).dec(0.00008, 0.011).drive(3.0); let roll = S::pink(l, r).vlp(0.7, |t| 240.0 + 900.0 * (-t / 0.14).exp()).hold(0.02, 0.04, 0.15);
    S::zero(l).mix(sub, 0.75, 0.0).mix(body, 1.0, 0.0).mix(crack, 0.80, 0.0).mix(roll, 0.45, 0.0).drive(1.4).finish(0.35)
}
