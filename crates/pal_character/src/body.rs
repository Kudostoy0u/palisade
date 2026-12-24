//! The eight salvager outfits: skinned, AO-baked, LODed meshes on the shared skeleton.
use pal_core::*;
#[path = "body_face.rs"] pub mod face;
#[path = "body_fold.rs"] pub mod fold;
#[path = "body_form.rs"] pub mod form;
#[path = "body_hair.rs"] pub mod hair;
#[path = "body_hero.rs"] pub mod hero;
#[path = "body_hero_kit.rs"] pub mod hero_kit;
#[path = "body_hero_low.rs"] pub mod hero_low;
#[path = "body_rig.rs"] pub mod rig;
#[path = "body_sculpt.rs"] pub mod sculpt;
#[path = "body_set_a.rs"] pub mod set_a;
#[path = "body_set_b.rs"] pub mod set_b;
#[path = "body_shell.rs"] pub mod shell;
#[path = "body_wear.rs"] pub mod wear;
pub const OUTFITS: usize = 8;
/// Outfits that really exist: 0..OUTFITS_READY. Higher slots still draw Datum so any stored index has a mesh; pickers must stop here.
pub const OUTFITS_READY: usize = 4;
pub const OUTFIT_NAMES: [&str; OUTFITS] = ["Datum", "Tidewright", "Kilnhand", "Weatherglass", "Haywarden", "Switchline", "Floe", "Brightwork"];
/// Triangle targets for LOD1..3 (LOD0 is the outfit as built, 15-25k) and the view distance at which each LOD hands over.
pub const LOD_TRIS: [usize; 3] = [5000, 1200, 350];
pub const LOD_DIST: [f32; 4] = [11.0, 30.0, 85.0, 420.0];
/// Unfinished outfit geometry for `i` (0..OUTFITS).
pub fn build(i: usize) -> rig::Kit { match i { 1 => set_b::tidewright(), 2 => set_b::kilnhand(), 3 => set_b::weatherglass(), _ => hero::Datum::new().kit(false, true) } }
/// Registers skinned meshes "outfit/0".."outfit/{OUTFITS-1}" bound to pal_core::skeleton.
pub fn register(reg: &mut MeshRegistry) {
    use rayon::prelude::*;
    let mut k: Vec<(String, rig::Kit)> = (0..OUTFITS_READY).into_par_iter().map(|i| (format!("outfit/{i}"), build(i))).collect();
    let more = k.first().map(|(_, d)| [("outfit/0/seated".to_string(), hero::Datum::seated(d)), ("outfit/0/bare".to_string(), hero::Datum::bare(d))]); k.extend(more.into_iter().flatten()); // Datum in a vehicle, and under pal_cloth's moving cape
    let done: Vec<(String, Vec<MeshData>)> = k.into_par_iter().map(|(n, k)| (n, k.finish(&LOD_TRIS))).collect();
    if let Some((_, d)) = done.first() { for i in OUTFITS_READY..OUTFITS { reg.add_lods(&format!("outfit/{i}"), d.iter().cloned().zip(LOD_DIST).collect(), vec![]); } } // the empty slots repeat Datum
    for (n, l) in done { reg.add_lods(&n, l.into_iter().zip(LOD_DIST).collect(), vec![]); }
}
