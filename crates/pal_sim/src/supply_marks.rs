//! Where supply crates stand on everybody's map.
//!
//! A mark stands from the announcement until some time after the crate was opened. The delay is the point: a mark that
//! vanished at once would tell every player that somebody stands there now. So nothing here says whether a crate is
//! open. The map and the bots ask the same `Sim::supply_marks`, so no bot knows more than a player can see.
//!
//! In a match on the player's own Mac the marks are on. In an online match the server works them out and the client only
//! repeats them; as long as a server does not send them there are none, on the maps and for its bots alike.

use crate::{Sim, DT};
use pal_core::{vec2, Vec2, SUPPLY_ON_MAP};

/// Seconds a mark stays after its crate was opened.
pub const MARK_AFTER_OPEN: f32 = 20.0;
/// The most marks there are at one time; an online match keeps room for exactly these.
pub const MOST_MARKS: usize = 12;

#[derive(Clone, Debug, Default)]
pub(crate) struct SupplyMarks {
    /// Seconds since each crate was opened, in the order of `Sim::supplies`; 0 while it is closed.
    open_for: Vec<f32>,
    /// What the server said; None: this simulation works it out.
    told: Option<Vec<Vec2>>,
}

impl Sim {
    pub(crate) fn step_supply_marks(&mut self) {
        let ages = &mut self.crate_marks.open_for;
        ages.resize(self.supplies.len(), 0.0);
        for (age, supply) in ages.iter_mut().zip(&self.supplies) {
            if supply.opened {
                *age += DT;
            }
        }
    }

    /// Whether this match shows supply crates on the map at all.
    pub fn supply_on_map(&self) -> bool {
        // `steady` is set in every online match, on both sides of the wire
        SUPPLY_ON_MAP && (!self.net.steady || self.net.sends_marks || self.crate_marks.told.is_some())
    }

    /// The places (x, z) of the marks, metres, in the order of the crates' numbers: where a crate lands or has landed.
    /// Empty in a match that does not show them.
    pub fn supply_marks(&self) -> Vec<Vec2> {
        if !self.supply_on_map() {
            return Vec::new();
        }
        if let Some(told) = &self.crate_marks.told {
            return told.clone();
        }
        let age = |index: usize| self.crate_marks.open_for.get(index).copied().unwrap_or(0.0);
        let standing = self.supplies.iter().enumerate().filter(|(index, _)| age(*index) < MARK_AFTER_OPEN);
        standing.map(|(_, supply)| vec2(supply.pos.x, supply.pos.z)).take(MOST_MARKS).collect()
    }

    /// Client: the marks as the server has them. From then on `supply_marks` repeats these. An empty list counts as well:
    /// it says that this server does send them.
    pub fn set_supply_marks(&mut self, mut marks: Vec<Vec2>) {
        marks.retain(|place| place.is_finite());
        marks.truncate(MOST_MARKS);
        self.crate_marks.told = Some(marks);
    }
}
