//! Fishing: its item kinds live in pal_core. `LIVE` switches the rules on: racks and ripples are placed and rods may turn up in lockers.
//! On since 24 Dec 05:15.
pub use pal_core::ItemKind::{FishBrass, FishBream, FishChar, FishDab, FishPerch, FishSprat, FishWireling, TideRod};
pub const LIVE: bool = true;
/// pal_gear has the hook of the grappler and the Launch Pad. Whether players find one says its row in pal_core `items.rs`: both, the grappler since 24 Dec 04:50.
pub const HELD: bool = true;
/// Called once at the start of a match.
pub(crate) fn begin(sim: &mut pal_sim::Sim) { sim.fishing = LIVE }
