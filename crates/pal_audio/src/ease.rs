//! The ear gets used to what goes on and on. A warning is loud when it is news and steps back when it is known,
//! so that three minutes with little health or beside the Squall do not cover the steps of an enemy.
use super::*;

pub(crate) struct Ease {
    /// when the player's health became low; None while it is not
    weak: Option<f64>,
    /// 0 the Squall is news, 1 it has been roaring for a while
    squall: f32,
    /// when it thundered last
    bolt: f64,
}

impl Ease {
    pub(crate) const fn new() -> Ease {
        Ease { weak: None, squall: 0.0, bolt: -99.0 }
    }

    /// Level of the heartbeat: clear for four seconds after the health fell or the last hit, then a reminder.
    pub(crate) fn heart(&mut self, low: bool, now: f64, last_hit: f64) -> f32 {
        const NEWS: f32 = 0.50;
        const REMINDER: f32 = 0.17;
        if !low {
            self.weak = None;
            return 0.0;
        }
        let since = *self.weak.get_or_insert(now);
        let known = smooth(4.0, 14.0, (now - since.max(last_hit)) as f32);
        NEWS + (REMINDER - NEWS) * known
    }

    /// Factor for the roar of the Squall. `near` 0..1, 1 at the wall and inside.
    pub(crate) fn squall(&mut self, near: f32, dt: f32) -> f32 {
        const USED_TO_IT: f32 = 25.0;
        const FORGOTTEN: f32 = 15.0;
        const LEFT: f32 = 0.45;
        let step = if near > 0.4 { dt / USED_TO_IT } else { -dt / FORGOTTEN };
        self.squall = (self.squall + step).clamp(0.0, 1.0);
        1.0 - (1.0 - LEFT) * smooth(0.0, 1.0, self.squall)
    }

    /// Whether a flash that is due may be heard: thunder that comes every nine seconds is no thunder any more.
    pub(crate) fn thunder(&mut self, inside: bool, now: f64) -> bool {
        let due = now - self.bolt > if inside { 6.0 } else { 18.0 };
        if due {
            self.bolt = now;
        }
        due
    }
}

/// Seconds until a landed crate calls again: often at first, seldom once everybody knows where it lies.
pub(crate) fn beacon_gap(landed_for: f64) -> f64 {
    1.7 + 4.3 * smooth(10.0, 45.0, landed_for as f32) as f64
}
