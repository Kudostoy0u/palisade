//! PALISADE hard-surface gear: tools, weapons, consumables, pickups, containers, transport and backpacks.
//! Every design is original and belongs to one of four fictional Shoals makers (see `style`).
//!
//! Origins: weapons/tools/consumables at the right palm, pointing -Z, up +Y. Pickups (ammo_*, res_*) and containers: bottom centre.
//! Glider: hand grip point. Courier: hull centre. Rotor: hub, spinning about +Y. Backpacks: upper-back surface, body on +Z.
use pal_core::*;
use rayon::prelude::*;
pub mod fish;
pub mod guns;
pub mod items;
pub mod props;
pub mod style;
pub mod tk;
pub use guns::{sockets, Sockets};
pub use props::{COURIER_HUBS, COURIER_RAMP};

/// Built mesh plus colliders.
pub type Built = (MeshData, Vec<Shape>);
pub type Entry = (&'static str, fn() -> Built);

/// Everything this crate registers.
pub fn entries() -> Vec<Entry> { let mut v = guns::list(); v.extend(items::list()); v.extend(props::list()); v.extend(fish::list()); v }

pub fn register(reg: &mut MeshRegistry) {
    let built: Vec<MeshRegistry> = entries().par_iter().map(|(name, f)| { let (m, s) = f(); let mut r = MeshRegistry::new(); r.add_lods(name, props::lods(name).unwrap_or_else(|| tk::part_lods(&m)), s); r }).collect();
    for r in built { reg.merge(r) }
}
