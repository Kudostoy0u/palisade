//! Region `quill`: Quillhaven, Gritstone Cut, the moor, the bay. Area (x; z): 115..540; -950..-200. Plan: docs/REGIONS.md. This file belongs to the region's designer.
use crate::out::Info;
#[allow(unused_imports)]
use crate::plan::*;
#[allow(unused_imports)]
use pal_core::*;

/// Everything this region puts on the island. The calls are the places as they stand today: replace one with your own code when you rebuild it.
pub fn region(p: &mut Plan, seed: u64) {
    super::upland::quillhaven(p, seed);
    super::upland::gritstone(p, seed);
}
/// Harvest, surface and solidity of this region's own meshes (`quill/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(_name: &str) -> Option<Info> { None }
