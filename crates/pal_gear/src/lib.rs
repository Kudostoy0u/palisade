//! PALISADE hard-surface gear: tools, weapons, consumables, pickups, containers, transport and backpacks.
//! Guns are real gun types, modelled by us from published dimensions and photos (docs/ART_BIBLE.md 7); everything else is original Shoals design.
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
pub use guns::{parts, sockets, Motion, Moves, Part, Sockets};
pub use props::{COURIER_HUBS, COURIER_RAMP};

/// Built mesh plus colliders.
pub type Built = (MeshData, Vec<Shape>);
pub type Entry = (&'static str, fn() -> Built);

/// Everything this crate registers.
pub fn entries() -> Vec<Entry> { let mut v = guns::list(); v.extend(items::list()); v.extend(props::list()); v.extend(fish::list()); v }

pub fn register(reg: &mut MeshRegistry) {
    // one task per gun: its meshes share pieces that are built once (`tk::kept`)
    let all = entries(); let tasks: Vec<&[Entry]> = all.chunk_by(|a, b| guns::whole(a.0).is_some_and(|g| guns::whole(b.0) == Some(g))).collect();
    let built: Vec<MeshRegistry> = tasks.par_iter().map(|t| { let mut r = MeshRegistry::new(); for (name, f) in t.iter() {
        // guns carry no colliders, and their own chain starts with the finished gun: do not build that twice
        if let Some(l) = guns::lods(name) { r.add_lods(name, l, vec![]); } else { let (m, s) = f(); r.add_lods(name, props::lods(name).unwrap_or_else(|| tk::part_lods(&m)), s); } } r }).collect();
    tk::forget();
    for r in built { reg.merge(r) }
}
