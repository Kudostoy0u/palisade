//! The eight salvager outfits: skinned, AO-baked, LODed meshes on the shared skeleton.
use pal_core::*;
#[path = "body_face.rs"] pub mod face;
#[path = "body_fold.rs"] pub mod fold;
#[path = "body_form.rs"] pub mod form;
#[path = "body_hair.rs"] pub mod hair;
#[path = "body_heads.rs"] pub mod heads;
#[path = "body_hero.rs"] pub mod hero;
#[path = "body_hero_kit.rs"] pub mod hero_kit;
#[path = "body_hero_low.rs"] pub mod hero_low;
#[path = "body_rig.rs"] pub mod rig;
#[path = "body_sculpt.rs"] pub mod sculpt;
#[path = "body_set_a.rs"] pub mod set_a;
#[path = "body_set_b.rs"] pub mod set_b;
#[path = "body_shell.rs"] pub mod shell;
#[path = "body_wear.rs"] pub mod wear;
#[path = "ward_table.rs"] pub mod table;
pub use table::*; // which outfits exist: the wardrobe keeps the table
/// Triangle targets for LOD1..3 (LOD0 is the outfit as built, 15-25k) and the view distance at which each LOD hands over.
pub const LOD_TRIS: [usize; 3] = [5000, 1200, 350];
pub const LOD_DIST: [f32; 4] = [11.0, 30.0, 85.0, 420.0];
/// Registers skinned meshes "outfit/0".."outfit/{OUTFITS-1}" bound to pal_core::skeleton.
pub fn register(reg: &mut MeshRegistry) {
    use rayon::prelude::*;
    type Built = Vec<(String, Vec<MeshData>)>;
    let datum = || -> Built { let d = build(0); let more = [("outfit/0/seated", hero::Datum::seated(&d)), ("outfit/0/bare", hero::Datum::bare(&d))]; // Datum in a vehicle, and under pal_cloth's moving cape
        [("outfit/0", d)].into_par_iter().chain(more).map(|(n, k)| (n.to_string(), k.finish(&LOD_TRIS))).collect() };
    let others = || -> Built { (1..OUTFITS_READY).into_par_iter().map(|i| (format!("outfit/{i}"), levels(i))).collect() };
    let (mut done, others) = rayon::join(datum, others); done.extend(others);
    if let Some((_, d)) = done.first() { for i in OUTFITS_READY..OUTFITS { reg.add_lods(&format!("outfit/{i}"), d.iter().cloned().zip(LOD_DIST).collect(), vec![]); } } // the empty slots repeat Datum
    for (n, l) in done { reg.add_lods(&n, l.into_iter().zip(LOD_DIST).collect(), vec![]); }
}
