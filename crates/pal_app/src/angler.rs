//! The hand that fishes for a script (`angler POWER`): one whole cast through the same button a player holds. Winds up to POWER (0..1), lets go, strikes at the bite, reels in and gives line
//! before it tears. The script turns him towards the water first; `until fish=Bite 40` and so on follow the cast.
use crate::{game::Game, play::ME};
use pal_core::sandbox::FishStage::*;
use pal_input::{Act, Input};

/// He strikes this long after the float went under, in seconds, and holds the line up to this strain: while the fish pulls, and while it rests.
const STRIKE: f32 = 0.3;
const PULLING: f32 = 0.35;
const RESTING: f32 = 0.7;

pub struct Angler { power: f32, pressed: bool, /// the line has been out, so the next time there is no cast he is done
    cast: bool }
impl Angler {
    pub fn new(power: f32) -> Angler { Angler { power: power.clamp(0.0, 1.0), pressed: false, cast: false } }
    /// Once for each picture. False when the cast is over and the button is up.
    pub fn step(&mut self, g: &Game, input: &mut Input) -> bool {
        let cast = g.m.as_ref().and_then(|m| m.extra.sandbox.as_ref()).and_then(|l| l.sb.cast(ME)); self.cast |= cast.is_some();
        let want = match cast { None => !self.cast, Some(c) => match c.stage { Charge => c.power < self.power, Bite => c.t > STRIKE, Reel => c.strain < if c.pulling() { PULLING } else { RESTING }, _ => false } };
        if want != self.pressed { if want { input.press(Act::Fire) } else { input.release(Act::Fire) } self.pressed = want } !self.cast || cast.is_some() || self.pressed
    }
}
