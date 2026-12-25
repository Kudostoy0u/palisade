//! The first moments on somebody a bot has just caught sight of. For a while it looks for him with the sight, aims
//! at the body and gets no better. A hit in that time does not help either: it was luck, and the sight has to find him
//! once more. That way nobody falls before he can answer. Snipers and shotguns up close are left out: the glint and
//! the steps warn of those. Off: `Tune::first = 0`.
use crate::bot::Bot;
use crate::sense::Contact;
use crate::World;
use pal_core::math::*;
use pal_core::{ActorId, ItemKind};
use pal_sim::Actor;

/// So long somebody counts as just seen (seconds on the target).
const FIRST: f32 = 1.0;
/// After that he makes up for the time so many times faster, until he aims as well as he always does.
const CATCH_UP: f32 = 4.0;
/// From the first distance on (metres) the rule fades out, and from the second on it is gone: so far away nobody falls
/// within a moment, and few shots hit anyway.
const FAR: [f32; 2] = [30.0, 50.0];
/// Shotguns nearer than this are as quick as ever (metres).
const POINT_BLANK: f32 = 6.0;
/// From this strength of the setting on the rule fades out, and from the second on it is gone.
const FADE: [f32; 2] = [0.75, 0.9];
/// Where a bot aims in that time: height above the feet of somebody who stands (metres). The belt, so that a shot
/// that goes high still meets the chest.
const BELT: f32 = 0.95;

/// How much of the rule applies to a bot of a setting of this strength, 0..1.
pub(crate) fn share_of(strength: f32) -> f32 {
    remap(strength, FADE[0], FADE[1], 1.0, 0.0)
}

/// Hits on the same person that lie further apart than this do not belong together (seconds).
const APART: f32 = 5.0;

/// What the first moments change for one weapon at one distance.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FirstLook {
    /// 0 = as always, 1 = in full
    share: f32,
    /// multiplier of the hand's error while he is new
    error: f32,
    /// is he still new?
    new: bool,
}

impl FirstLook {
    /// Height to aim at (metres above the feet) where `usual` would be aimed at otherwise.
    pub fn height(&self, usual: f32) -> f32 {
        if self.new { lerp(usual, usual.min(BELT), self.share) } else { usual }
    }

    /// Multiplier of the hand's error.
    pub fn error(&self) -> f32 {
        if self.new { lerp(1.0, self.error, self.share) } else { 1.0 }
    }

    /// Seconds that count for finding the target after `on` seconds: none at first, so no shot is better than the
    /// one before.
    pub fn found(&self, on: f32) -> f32 {
        lerp(on, ((on - FIRST) * CATCH_UP).clamp(0.0, on), self.share)
    }

    /// No aiming at the head, and no shot while only the head is in view.
    pub fn no_head(&self) -> bool {
        self.new && self.share > 0.5
    }
}

impl Bot {
    /// The rule for `item` at `d` metres. `strength` is `Tune::first`: 0 = off, above 1 the error grows as well.
    pub(crate) fn first_look(&self, strength: f32, item: ItemKind, d: f32) -> FirstLook {
        let quick = crate::heavy::scoped(item) || item.is_shotgun() && d < POINT_BLANK;
        let share = if quick {
            0.0
        } else {
            self.nerve.first * strength.clamp(0.0, 1.0) * remap(d, FAR[0], FAR[1], 1.0, 0.0)
        };
        FirstLook { share, error: strength.max(1.0), new: self.aim.on < FIRST }
    }

    /// This bot has hit `target`. A lucky first hit, in the first moment, throws the sight off him again.
    pub(crate) fn has_hit(&mut self, w: &World, a: &Actor, target: ActorId) {
        let now = w.sim.time;
        let first = self.nerve.struck.is_none_or(|(id, at)| id != target || now - at > APART);
        self.nerve.struck = Some((target, now));
        let (Some(item), Some(k)) = (a.held(), self.senses.get(target)) else { return };
        let look = self.first_look(w.tune.first, item, k.pos.distance(a.mv.pos));
        let share = look.share;
        if first && look.new && share > 0.0 && self.rng.chance(share) {
            self.aim.acquire(&mut self.rng);
        }
    }

    /// Is there enough of him to shoot at?
    pub(crate) fn sees_body(&self, k: &Contact, look: &FirstLook) -> bool {
        k.body || !look.no_head()
    }
}

#[cfg(test)]
mod t {
    use super::*;

    #[test]
    fn hard_fades_and_expert_is_as_before() {
        assert_eq!([0.2, 0.5, 0.75, 0.9, 1.0].map(share_of), [1.0, 1.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn no_shot_is_better_than_the_one_before() {
        let look = FirstLook { share: 1.0, error: 1.0, new: true };
        assert_eq!([0.0, FIRST].map(|on| look.found(on)), [0.0; 2]);
        assert!(look.found(FIRST + 0.1) < 0.5);
        assert_eq!([2.0, 5.0].map(|on| look.found(on)), [2.0, 5.0]);
        let off = FirstLook { share: 0.0, ..look };
        assert_eq!((off.found(0.7), off.height(1.58), off.error()), (0.7, 1.58, 1.0));
    }
}
