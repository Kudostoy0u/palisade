//! Environment meshes. Names are listed in docs/DESIGN.md.
pub mod clutter;
pub mod kit;
pub mod lobby_disc;
pub mod nature;
pub mod region_high;
pub mod region_high_camp;
pub mod region_lantern;
pub mod region_base;
pub mod region_city;
pub mod region_north;
pub mod region_farm;
pub mod region_south;
pub mod region_plain;
pub mod region_east;
pub mod region_water;
pub mod region_kerf;
pub mod region_quill;
pub mod region_town;
pub mod region_rig;
use pal_core::MeshRegistry;
use rayon::prelude::*;
/// Props of the island's regions, one list per designer (docs/REGIONS.md).
pub const REGIONS: &[(&str, &[clutter::Prop])] = &[("high", region_high::PROPS), ("high", region_high_camp::PROPS), ("kerf", region_kerf::PROPS), ("quill", region_quill::PROPS), ("lantern", region_lantern::PROPS), ("city", region_city::PROPS), ("north", region_north::PROPS), ("farm", region_farm::PROPS), ("south", region_south::PROPS), ("plain", region_plain::PROPS), ("plain", region_base::PROPS), ("east", region_east::PROPS), ("water", region_water::PROPS), ("town", region_town::PROPS), ("rig", region_rig::PROPS)];
pub fn register(reg: &mut MeshRegistry) { nature::register(reg); kit::register(reg); clutter::register(reg); lobby_disc::register(reg);
    for (key, list) in REGIONS { let built: Vec<_> = list.par_iter().map(clutter::build).collect(); for (q, (l, s)) in list.iter().zip(built) { reg.add_lods(&format!("{key}/{}", q.name), l, s); } } }
