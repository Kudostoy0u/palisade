//! Outfits without the gear on their own backs, for players who wear a back piece from the Locker. Datum has such a version already
//! (`outfit/0/seated`, made for people in seats).
use crate::body::{build, rig, LOD_DIST, LOD_TRIS};
use pal_core::{MeshRegistry, Vec3};
use rayon::prelude::*;

/// Outfits that get a version here.
const CLEARED: std::ops::RangeInclusive<usize> = 1..=3;

/// Mesh of an outfit with a free back; `None` where the back belongs to the outfit's own shape.
pub fn mesh_name(outfit: usize) -> Option<String> {
    match outfit {
        0 => Some("outfit/0/seated".into()),
        i if CLEARED.contains(&i) => Some(format!("outfit/{i}/back_free")),
        _ => None,
    }
}

/// Registers the skinned meshes "outfit/1/back_free" to "outfit/3/back_free".
pub fn register(reg: &mut MeshRegistry) {
    let built: Vec<_> = CLEARED.into_par_iter().map(|i| (i, cleared(i).finish(&LOD_TRIS))).collect();
    for (i, levels) in built {
        if let Some(name) = mesh_name(i) {
            reg.add_lods(&name, levels.into_iter().zip(LOD_DIST).collect(), vec![]);
        }
    }
}

fn cleared(outfit: usize) -> rig::Kit {
    let mut kit = build(outfit);
    kit.parts.retain(|part| !on_the_back(part));
    kit
}

/// Gear between the shoulder blades and the belt that stands off the back: coil, peg-board, tongs, barometer. Clothes reach round
/// to the front, pouches hang lower or at the side, and seams are only a few triangles.
fn on_the_back(part: &rig::Part) -> bool {
    let (mut lo, mut hi) = (Vec3::MAX, Vec3::MIN);
    for v in &part.m.verts {
        lo = lo.min(v.p());
        hi = hi.max(v.p());
    }
    let middle = (lo + hi) * 0.5;
    let between = middle.x.abs() < 0.2 && (1.0..1.5).contains(&middle.y);
    between && lo.z > 0.055 && hi.z > 0.155 && part.m.tris() >= 150
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cleared_back_is_flat_and_nothing_else_is_missing() {
        for outfit in CLEARED {
            let (before, after) = (build(outfit), cleared(outfit));
            let gone = before.parts.len() - after.parts.len();
            assert!((1..=3).contains(&gone), "outfit {outfit}: {gone} parts taken off");
            let inside = |p: Vec3| p.x.abs() < 0.14 && (1.10..1.45).contains(&p.y);
            let back = after.parts.iter().flat_map(|part| &part.m.verts).map(|v| v.p()).filter(|p| inside(*p));
            let most = back.map(|p| p.z).fold(0.0, f32::max);
            println!("outfit {outfit}: {gone} parts off, back at {most:.3}");
            assert!(most < 0.19, "outfit {outfit}: something still stands off the back, {most:.3} m");
        }
    }
}
