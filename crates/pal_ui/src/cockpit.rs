//! What the pilot of a plane reads without looking away: speed left and height right of the view, each on a
//! levelling staff (`staff.rs`), and one warning at a time near the middle.
//!
//! Guns, boost, condition and fuel are bars and stand in the block at the bottom right (`wheel.rs`); the gun
//! sight is there too. Data: [`PilotHud`], which only the pilot gets. Passengers see the plain block.

use crate::staff::{Staff, AWAY};
use crate::{draw::*, motion::*, *};
use pal_core::vehicle::PilotHud;

/// Below this the wings let go, and from this on the plane lifts off, km/h.
const TOO_SLOW: f32 = 58.0;
const LIFT_OFF: f32 = 68.0;
/// A landing is soft up to this rate of fall, m/s, and this long before the ground it is time to say so, seconds.
const SOFT_FALL: f32 = 6.0;
const NOTICE_TIME: f32 = 2.5;
/// A warning stays at least this long, seconds, so that it can be read and does not flicker.
const WARN_HOLD: f32 = 0.8;

/// Time constant of the shown numbers, seconds.
const CALM: f32 = 0.10;

/// What is wrong in the air, the most urgent first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Warning {
    Sinking,
    Stalling,
}

impl Warning {
    pub(crate) fn of(f: &PilotHud) -> Option<Warning> {
        let sinking = !f.rotor && f.fall > SOFT_FALL && f.height < NOTICE_TIME * f.fall;
        match (f.flying, sinking, f.stall) {
            (true, true, _) => Some(Warning::Sinking),
            (true, false, true) => Some(Warning::Stalling),
            _ => None,
        }
    }

    pub(crate) fn text(self) -> &'static str {
        match self {
            Warning::Sinking => "Pull up",
            Warning::Stalling => "Too slow",
        }
    }
}

#[derive(Default)]
pub(crate) struct State {
    /// 0..1: how much of the display is there.
    shown: f32,
    last: Option<PilotHud>,
    speed: f32,
    height: f32,
    warning: Option<Warning>,
    /// Seconds the present warning still stays.
    hold: f32,
}

impl State {
    /// Once a frame. `speed` in km/h; `still`: the player wants no movement in the interface.
    pub(crate) fn follow(&mut self, now: Option<PilotHud>, speed: f32, dt: f32, still: bool) {
        let now = now.filter(|f| f.height.is_finite() && f.fall.is_finite());
        if let Some(f) = now {
            let height = f.height.max(0.0);
            if self.last.is_none() || self.shown <= 0.0 {
                (self.speed, self.height) = (speed, height);
            }
            let step = if still { 9.0 } else { dt };
            glide(&mut self.speed, speed, CALM, step);
            glide(&mut self.height, height, CALM, step);
            self.last = Some(f);
        }
        step(&mut self.shown, now.is_some(), 0.14, dt);
        self.hold -= dt;
        match now.as_ref().and_then(Warning::of) {
            Some(w) => (self.warning, self.hold) = (Some(w), WARN_HOLD),
            None if self.hold <= 0.0 || now.is_none() => self.warning = None,
            None => {}
        }
    }

    pub(crate) fn warning(&self) -> Option<Warning> {
        self.warning
    }
}

impl Ui {
    /// The two staffs of the pilot. Call after `wheel_tick`.
    pub(crate) fn cockpit(&mut self, cx: &mut Cx) {
        let speed = cx.h.vehicle.map_or(0.0, |v| v.speed).max(0.0);
        let speed = if speed.is_finite() { speed } else { 0.0 };
        self.cockpit.follow(cx.h.pilot, speed, cx.dt, self.still);
        let s = &self.cockpit;
        let (k, Some(f)) = (ease(s.shown), s.last) else { return };
        if k < 0.01 {
            return;
        }
        let kept = cx.p.alpha;
        cx.p.alpha = kept * k;
        let middle = vec2(cx.w * 0.5, cx.hh * 0.5);
        if f.rotor {
            let words = format!("[{}] Climb    /    Look down to descend    /    [{}] Boost", self.keys.jump, self.keys.sprint);
            let font = T::label(15.0).world();
            let w = cx.p.tw(font,&words);
            cx.p.textc(font, middle.x-w*0.5, middle.y+145., &words);
        }
        let warned = s.warning();
        let tone = |w: Warning| if warned == Some(w) { pal::AMBER } else { pal::TEXT };
        let mark = if f.flying { (TOO_SLOW, "Too slow") } else { (LIFT_OFF, "Lift-off") };
        Staff {
            at: middle - vec2(AWAY, 0.0),
            side: -1.0,
            value: s.speed,
            unit: "km/h",
            tone: tone(Warning::Stalling),
            mark: (!f.rotor).then_some(mark),
            quiet: true,
        }
        .draw(&mut cx.p);
        Staff {
            at: middle + vec2(AWAY, 0.0),
            side: 1.0,
            value: s.height,
            unit: "m",
            mark: None,
            tone: tone(Warning::Sinking),
            quiet: true,
        }
        .draw(&mut cx.p);
        cx.p.alpha = kept;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flying(height: f32, fall: f32, stall: bool) -> PilotHud {
        PilotHud { height, fall, stall, flying: true, ..Default::default() }
    }

    #[test]
    fn warns_of_the_ground_before_the_wings() {
        assert_eq!(Warning::of(&flying(12.0, 8.0, true)), Some(Warning::Sinking));
        assert_eq!(Warning::of(&flying(60.0, 8.0, true)), Some(Warning::Stalling));
        assert_eq!(Warning::of(&flying(12.0, 4.0, false)), None, "a soft landing");
        assert_eq!(Warning::of(&PilotHud { flying: false, ..flying(0.0, 9.0, true) }), None, "on the ground");
    }

    #[test]
    fn a_warning_stays_long_enough_to_read() {
        let mut s = State::default();
        s.follow(Some(flying(60.0, 1.0, true)), 50.0, 0.016, false);
        s.follow(Some(flying(60.0, 1.0, false)), 60.0, 0.4, false);
        assert_eq!(s.warning(), Some(Warning::Stalling));
        s.follow(Some(flying(60.0, 1.0, false)), 70.0, 0.5, false);
        assert_eq!(s.warning(), None);
    }

    #[test]
    fn nonsense_does_no_harm() {
        let mut s = State::default();
        s.follow(Some(flying(f32::NAN, 1.0, false)), 0.0, 0.016, false);
        assert!(s.last.is_none() && s.height == 0.0);
    }
}
