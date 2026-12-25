//! Everything that stands on the island as a mesh with colliders and versions for the distance: nature, house parts, small things, and what single regions have for themselves.
//!
//! **Start with** [`Prop`](clutter::Prop) (one row: name, builder, size), [`K`](clutter::util::K) (the kit a builder works with), [`REGIONS`] (which
//! lists of props belong to which region).
//!
//! **Not here:** where a thing stands (pal_world), what it does (pal_living, pal_sandbox), and what hands hold (pal_gear).
pub mod clutter;
pub mod kit;
pub mod lobby_disc;
pub mod nature;
pub mod region_high;
pub mod region_high_camp;
pub mod region_lantern;
pub mod region_lantern_shops;
pub mod region_lantern_walls;
pub mod region_base;
pub mod region_city;
pub mod region_crane;
pub mod region_city_far;
pub mod region_north;
pub mod region_farm;
pub mod region_south;
pub mod region_grove;
pub mod region_plain;
pub mod region_yard;
pub mod region_east;
pub mod region_water;
pub mod region_kerf;
pub mod region_quill;
pub mod region_town;
pub mod region_rig;
pub mod regions;
use pal_core::MeshRegistry;
/// Props of the island's regions, one list per designer (docs/REGIONS.md).
pub const REGIONS: &[(&str, &[clutter::Prop])] = &[("high", region_high::PROPS), ("high", region_high_camp::PROPS), ("high", region_high::TILE_HILL), ("kerf", region_kerf::PROPS), ("quill", region_quill::PROPS), ("lantern", region_lantern::PROPS), ("lantern", region_lantern_shops::PROPS), ("lantern", region_lantern_walls::PROPS), ("city", region_city::PROPS), ("north", region_north::PROPS), ("farm", region_farm::PROPS), ("south", region_south::PROPS), ("grove", region_grove::PROPS), ("plain", region_plain::PROPS), ("plain", region_base::PROPS), ("plain", region_yard::PROPS), ("east", region_east::PROPS), ("water", region_water::PROPS), ("town", region_town::PROPS), ("rig", region_rig::PROPS), ("crane", region_crane::PROPS)];
pub fn register(reg: &mut MeshRegistry) { nature::register(reg); kit::register(reg); clutter::register(reg); lobby_disc::register(reg);
    regions::register(reg);
    }
