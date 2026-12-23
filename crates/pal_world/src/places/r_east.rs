//! Region `east`: Meridian, Cape Light and the lagoon. Area (x; z): 540..1000; -600..-200 and the ring around the lagoon to z 330. Plan: docs/REGIONS.md. This file belongs to the region's designer.
use crate::out::Info;
#[allow(unused_imports)]
use crate::plan::*;
#[allow(unused_imports)]
use pal_core::*;

/// Everything this region puts on the island. The calls are the places as they stand today: replace one with your own code when you rebuild it.
pub fn region(p: &mut Plan, seed: u64) {
    super::upland::meridian(p, seed);
    super::coast::cape_light(p, seed);
}
/// Harvest, surface and solidity of this region's own meshes (`east/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(_name: &str) -> Option<Info> { None }
