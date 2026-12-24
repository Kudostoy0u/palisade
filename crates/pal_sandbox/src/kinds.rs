//! Fishing: its item kinds live in pal_core. `LIVE` switches the rules on: racks and ripples are placed and rods may turn up in lockers.
//! It stays off until every one of the kinds has a finished model, picture and sound.
pub use pal_core::ItemKind::{FishBrass, FishBream, FishChar, FishDab, FishPerch, FishSprat, FishWireling, TideRod};
pub const LIVE: bool = false;
/// pal_gear has the hook of the grappler and the Launch Pad. Whether players find one says its row in pal_core `items.rs`: the pad yes, the grappler not yet (`wip`).
pub const HELD: bool = true;
/// Called once at the start of a match.
pub(crate) fn begin(sim: &mut pal_sim::Sim) { sim.fishing = LIVE }
