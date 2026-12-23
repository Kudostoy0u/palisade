//! Region `south`: Copperleaf, Glasswort Co-op, Port Ballast. Area (x; z): 220..950; 230..900. Plan: docs/REGIONS.md. This file belongs to the region's designer.
use crate::out::Info;
#[allow(unused_imports)]
use crate::plan::*;
#[allow(unused_imports)]
use pal_core::*;

/// Everything this region puts on the island. The calls are the places as they stand today: replace one with your own code when you rebuild it.
pub fn region(p: &mut Plan, seed: u64) {
    super::coast::port_ballast(p, seed);
    super::inland::glasswort(p, seed);
    super::inland::copperleaf(p, seed);
}
/// Harvest, surface and solidity of this region's own meshes (`south/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(_name: &str) -> Option<Info> { None }
