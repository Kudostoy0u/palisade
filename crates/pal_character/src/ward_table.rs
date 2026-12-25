//! The wardrobe: which outfits exist, what they are called and who builds them.
//!
//! A new outfit needs three lines here: its module, its name, its row in `levels`. Nothing else in the crate changes, so the baked
//! textures of the other outfits stay valid (`body.rs` and the `body_*` files are part of Datum's key, this file is not).
use super::{face, form, hair, hero, rig, sculpt, set_b, shell, wear, LOD_TRIS};
use pal_core::mesh::MeshData;

#[path = "ward_clinker.rs"]
pub mod clinker;
#[path = "ward_davit.rs"]
pub mod davit;
#[path = "ward_fetch.rs"]
pub mod fetch;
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
#[path = "ward_reef.rs"]
mod reef;

/// Slots with a mesh. Any stored index below it can be drawn.
pub const OUTFITS: usize = 13;
/// Outfits that are finished, in the order of `OUTFIT_NAMES`.
const FINISHED: usize = OUTFITS;
/// Outfits that exist: `FINISHED`, then those that still wait for their baked textures. The tests walk through all of them.
#[cfg(test)]
const BUILT: usize = OUTFITS;
/// Outfits that can be chosen: 0..OUTFITS_READY. Higher slots draw Datum; pickers must stop here.
pub const OUTFITS_READY: usize = FINISHED;
pub const OUTFIT_NAMES: [&str; OUTFITS] = ["Datum", "Tidewright", "Kilnhand", "Weatherglass", "Davit", "Clinker", "Fetch", "Leadline", "Dulse", "Sunbreak", "Breaker", "Undertow", "Halocline"];
/// Outfits that Head of look has not released, by name, wherever they stand in the row: no player, bot, shop or shipped file has them.
/// To release one, take its name out of here and raise `FINISHED`; if only one of the two is done, nothing compiles.
pub const WAITING: &[&str] = &[];

const fn waits(name: &str) -> bool {
    let mut at = 0;
    while at < WAITING.len() {
        if same(WAITING[at], name) {
            return true;
        }
        at += 1;
    }
    false
}

const fn same(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let mut at = 0;
    while at < a.len() && at < b.len() && a[at] == b[at] {
        at += 1;
    }
    at == a.len() && at == b.len()
}

const _: () = {
    let mut slot = 0;
    while slot < OUTFITS {
        assert!(waits(OUTFIT_NAMES[slot]) == (slot >= FINISHED), "FINISHED and WAITING do not name the same outfits");
        slot += 1;
    }
    assert!(FINISHED + WAITING.len() == OUTFITS, "WAITING has a name that no outfit has");
};

/// The outfit as modelled, before shading and far versions.
pub fn build(i: usize) -> rig::Kit {
    match i {
        1 => set_b::tidewright(),
        2 => set_b::kilnhand(),
        3 => set_b::weatherglass(),
        4 => davit::davit(),
        5 => clinker::clinker(),
        6 => fetch::fetch(),
        7 => swim::leadline_body(),
        8 => swim::dulse_body(),
        9..=12 => reef::outfit(i),
        _ => hero::Datum::new().kit(false, true),
    }
}

/// All versions of outfit `i`, near to far.
pub fn levels(i: usize) -> Vec<MeshData> {
    match i {
        4 => davit::levels(&LOD_TRIS),
        5 => clinker::levels(&LOD_TRIS),
        6 => fetch::lods(),
        7 | 8 => hem::levels(build(i), &LOD_TRIS),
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
