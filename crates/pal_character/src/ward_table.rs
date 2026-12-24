//! The wardrobe: which outfits exist, what they are called and who builds them.
//!
//! A new outfit needs three lines here: its module, its name, its row in `levels`. Nothing else in the crate changes, so the baked
//! textures of the other outfits stay valid (`body.rs` and the `body_*` files are part of Datum's key, this file is not).
use super::{face, form, hair, hero, rig, sculpt, set_b, shell, wear, LOD_TRIS};
use pal_core::mesh::MeshData;

#[path = "ward_davit.rs"]
pub mod davit;
#[path = "ward_hem.rs"]
pub mod hem;
#[path = "ward_swim.rs"]
pub mod swim;
#[path = "ward_swim_face.rs"]
pub mod swim_face;
#[path = "ward_swim_gear.rs"]
pub mod swim_gear;
#[path = "ward_swim_hair.rs"]
pub mod swim_hair;

/// Slots with a mesh. Any stored index below it can be drawn.
pub const OUTFITS: usize = 8;
/// Outfits that are finished, in the order of `OUTFIT_NAMES`.
const FINISHED: usize = 5;
/// Outfits that exist: `FINISHED`, then those that still wait for their baked textures.
const BUILT: usize = 7;
/// Outfits that can be chosen: 0..OUTFITS_READY. Higher slots draw Datum; pickers must stop here.
/// A preview build (`PAL_PREVIEW=1` while compiling) offers the ones without baked textures as well.
pub const OUTFITS_READY: usize = if option_env!("PAL_PREVIEW").is_some() { BUILT } else { FINISHED };
pub const OUTFIT_NAMES: [&str; OUTFITS] = ["Datum", "Tidewright", "Kilnhand", "Weatherglass", "Davit", "Leadline", "Dulse", "Haywarden"];

/// The outfit as modelled, before shading and far versions.
pub fn build(i: usize) -> rig::Kit {
    match i {
        1 => set_b::tidewright(),
        2 => set_b::kilnhand(),
        3 => set_b::weatherglass(),
        4 => davit::davit(),
        5 => swim::leadline_body(),
        6 => swim::dulse_body(),
        _ => hero::Datum::new().kit(false, true),
    }
}

/// All versions of outfit `i`, near to far.
pub fn levels(i: usize) -> Vec<MeshData> {
    match i {
        4 => davit::levels(&LOD_TRIS),
        5 | 6 => hem::levels(build(i), &LOD_TRIS),
        _ => build(i).finish(&LOD_TRIS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Also the outfits a player cannot choose yet: every version is there, within its budget, and bound to at most four joints.
    #[test]
    fn every_outfit_has_all_versions() {
        for (i, name) in OUTFIT_NAMES.iter().enumerate().take(BUILT) {
            let tris: Vec<usize> = levels(i).iter().map(|m| m.tris()).collect();
            println!("wardrobe {name}: {tris:?}");
            assert_eq!(tris.len(), 4, "{name}");
            assert!(tris[0] <= 25_000 && tris[1] <= 6_000 && tris[2] <= 1_300 && tris[3] <= 400, "{name}: {tris:?}");
        }
    }
}
