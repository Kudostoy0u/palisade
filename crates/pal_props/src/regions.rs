//! Props of the island's regions, one list per designer (docs/REGIONS.md). A new region only needs its line in [`crate::REGIONS`].
use crate::{clutter, region_city_far, REGIONS};
use pal_core::MeshRegistry;
use rayon::prelude::*;

/// Everything a region brings. The game builds this as a group with its own cache (pal_app/src/assets.rs), so what changes these meshes belongs in here.
pub fn register(reg: &mut MeshRegistry) {
    let all: Vec<_> = REGIONS.iter().flat_map(|(key, list)| list.iter().map(move |q| (*key, q))).collect();
    let built: Vec<_> = all.par_iter().map(|(_, q)| clutter::build(q)).collect();
    for ((key, q), (l, s)) in all.into_iter().zip(built) { reg.add_lods(&format!("{key}/{}", q.name), l, s); }
    region_city_far::improve_group(reg, "city"); // last: it replaces the levels of meshes registered above
}
