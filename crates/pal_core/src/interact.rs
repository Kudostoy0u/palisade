//! One "use key" for the whole game. A contract between crates: add, never change. Lockers, pickups, doors, food, vehicles, pumps, cargo lines all go through this,
//! so a player sees one prompt, one press does one thing, and bots learn one rule.
//!
//! Each tick: (1) every feature crate offers what an actor could use, (2) pal_sim compares ALL offers with its own pickups and lockers through
//! [`UseView::score`], picks the lowest score with a clear line of sight, runs the hold, draws the prompt, (3) when the hold completes, it reports
//! one [`UseDone`] and the crate named in `target.owner` acts on it in the same or the next tick. Feature crates never read `use_pressed` or
//! `use_held` to start something, and never draw their own prompt. Ending something that is already going on (leaving a seat, letting go of a line)
//! stays with its crate, which then makes no offers for that actor.
//!
//! Rules for feature crates (from Combat, 23 Dec):
//! - Offer every tick while it applies: an offer missing for one tick resets the hold.
//! - `pos` lies outside the thing's own collider, unless that collider is `Owner::Prop`, which the sight test ignores.
//! - If the best target has no line of sight, the next best is tried, so a gun behind a door never switches the door off.
//! - Two actors can complete the same target in one tick. Both get a `UseDone`; the owner crate decides who wins.
//! - Completed uses are readable after the step and cleared at the start of the next. The actor may have been eliminated in that tick: check `alive`.
//! - After a feature-crate use completes, the key must be released before the next hold starts. Lockers and pickups are unchanged.
use crate::math;
use crate::{ActorId, Rarity};
use glam::*;

/// Who acts when the use completes. Append only.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum UseOwner { Sim, Sandbox, Living, Vehicle }

/// `id` belongs to the owner crate; it must stay valid while the thing exists.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash, PartialOrd, Ord)]
pub struct UseTarget { pub owner: UseOwner, pub id: u32 }

/// Something an actor could use now. Offer only things within `reach`; pal_sim does the looking and the line of sight.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UseOffer {
    pub target: UseTarget, pub pos: Vec3,
    /// metres from the middle of the body; [`USE_REACH`] unless the thing is large
    pub reach: f32,
    /// lower wins: 0 pickup, -0.2 locker, -0.3 supply crate, +0.15 door, +0.1 food, so loot in a doorway beats the door
    pub bias: f32,
    /// seconds to hold; 0 = one press
    pub hold: f32,
    /// what it is ("Fridge") and what the key does ("Search")
    pub title: &'static str, pub verb: &'static str, pub rarity: Option<Rarity>,
    /// false: the prompt shows `verb` as the reason ("Health is full") and the key only gives the refusal sound
    pub enabled: bool,
}
/// A completed use: exactly one per completed hold or press.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct UseDone { pub actor: ActorId, pub target: UseTarget }

pub const USE_REACH: f32 = 2.6;

/// From where, and in which direction, an actor reaches for things.
#[derive(Clone, Copy, Debug)]
pub struct UseView { /// middle of the body
    pub center: Vec3, /// eye moved to the camera's shoulder
    pub origin: Vec3, /// unit view direction
    pub look: Vec3 }
impl UseView {
    pub fn new(center: Vec3, eye: Vec3, yaw: f32, pitch: f32, shoulder: f32) -> Self { UseView { center, origin: eye + math::yaw_right(yaw) * shoulder, look: math::look_dir(yaw, pitch) } }
    /// Lower is better; None = out of reach, or neither roughly looked at nor at the feet. Bad input is None.
    pub fn score(&self, pos: Vec3, reach: f32, bias: f32) -> Option<f32> {
        let l = (pos - self.center).length(); if !(l <= reach) { return None }
        let w = pos - self.origin; let off = (w - self.look * w.dot(self.look).max(0.0)).length();
        if off > 0.35 + w.length() * 0.45 && l > 1.35 { return None }
        let s = off + l * 0.25 + bias; s.is_finite().then_some(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn view() -> UseView { UseView::new(vec3(0.0, 0.95, 0.0), vec3(0.0, 1.6, 0.0), 0.0, 0.0, 0.0) }
    #[test] fn reach_and_look() {
        let v = view();
        assert!(v.score(vec3(0.0, 1.2, -2.0), USE_REACH, 0.0).is_some(), "in front");
        assert!(v.score(vec3(0.0, 1.2, -3.5), USE_REACH, 0.0).is_none(), "too far");
        assert!(v.score(vec3(0.0, 1.2, 2.0), USE_REACH, 0.0).is_none(), "behind");
        assert!(v.score(vec3(0.0, 0.1, 0.5), USE_REACH, 0.0).is_some(), "at the feet");
        for bad in [f32::NAN, f32::INFINITY] { assert!(v.score(vec3(bad, 0.0, 0.0), USE_REACH, 0.0).is_none()); assert!(v.score(Vec3::NEG_Z, USE_REACH, bad).is_none()) }
    }
    #[test] fn loot_in_a_doorway_beats_the_door() {
        let v = view(); let p = vec3(0.1, 1.2, -1.8);
        assert!(v.score(p, USE_REACH, 0.0) < v.score(p, USE_REACH, 0.15)); assert!(v.score(p, USE_REACH, -0.2) < v.score(p, USE_REACH, 0.0));
    }
}
