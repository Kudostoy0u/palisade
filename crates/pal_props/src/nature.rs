//! Vegetation and rock meshes (nature/ names in docs/DESIGN.md). Each family lives in its own nature_*.rs file and returns named builders;
//! everything is generated in parallel and registered in a fixed order.
#[path = "nature_conifer.rs"]
mod conifer;
#[path = "nature_crop.rs"]
mod crop;
#[path = "nature_ground.rs"]
mod ground;
#[path = "nature_pot.rs"]
mod pot;
#[path = "nature_rock.rs"]
mod rock;
#[path = "nature_tree.rs"]
mod tree;
#[path = "nature_util.rs"]
mod util;
use pal_core::*;
use rayon::prelude::*;
use util::Built;

pub type Entry = (&'static str, fn() -> Built);

pub const NAMES: &[&str] = &["oak_a", "oak_b", "oak_c", "maple_a", "maple_b", "birch_a", "birch_b", "pine_a", "pine_b", "pine_c", "pine_snow_a", "pine_snow_b", "oak_snow_a", "palm_a", "palm_b", "dead_tree",
    "bush_a", "bush_b", "bush_c", "bush_snow", "fern_a", "flowers_a", "flowers_b", "reeds_a", "grass_tuft_a", "mushroom_a",
    "rock_s_a", "rock_s_b", "rock_m_a", "rock_m_b", "rock_l_a", "rock_l_b", "rock_snow_a", "cliff_a", "cliff_b", "cliff_c", "arch_a", "sea_stack_a", "log_a", "stump_a",
    // polish round: ages, poplars
    "oak_young", "oak_old", "maple_young", "maple_old", "birch_young", "birch_old", "poplar_young", "poplar_a", "poplar_old", "maple_c",
    // round clipped trees of the city streets
    "oak_street_a", "oak_street_b", "oak_street_c",
    // polish round: conifer ages, cliff pieces, rubble, grass lips, ground layer
    "cliff_end_a", "cliff_low_a", "cliff_tall_a", "cliff_wall_a", "cliff_wall_b", "dead_tree_b", "fern_b", "flower_drift_a", "flower_drift_b", "flower_drift_c", "grass_dry_a", "grass_lip_a", "grass_lip_b", "grass_mix_a", "grass_tall_a", "grass_tall_b", "litter_leaves_a", "litter_leaves_b", "litter_needles_a", "palm_young", "pine_c_old", "pine_c_young", "pine_old", "pine_snow_young", "pine_young", "reeds_b", "root_moss_a", "rubble_a", "rubble_b", "rubble_c",
    // standing crops, patches of 4 m and 2 m
    "crop_wheat_a", "crop_wheat_s", "crop_maize_a", "crop_maize_s", "crop_sunflower_a", "crop_sunflower_s", "crop_barley_a", "crop_barley_s", "crop_reed_a", "crop_reed_s", "crop_lavender_a", "crop_lavender_s", "crop_poppy_a", "crop_poppy_s", "crop_stubble_a", "crop_stubble_s",
    // the maze at the farm: hedges of 2.4 m, and the rope round them
    "crop_maze_a", "crop_maze_s", "maze_rope", "maze_post",
    // ragged field borders (2 x 1.5 m), stones without turf for steep faces
    "crop_wheat_e", "crop_barley_e", "crop_maize_e", "crop_sunflower_e", "rock_m_a_bare", "rock_l_a_bare", "rock_l_b_bare", "cliff_a_bare",
    // plants for the pots of Lanternmouth
    "pot_citrus", "pot_canna"];

pub fn register(reg: &mut MeshRegistry) {
    let all: Vec<Entry> = [tree::entries(), conifer::entries(), rock::entries(), ground::entries(), crop::entries(), pot::entries()].concat();
    let built: Vec<(&str, Built, f32)> = all.par_iter().map(|(n, f)| { let t = std::time::Instant::now(); let b = f(); (*n, b, t.elapsed().as_secs_f32()) }).collect();
    if std::env::var_os("NATURE_TIMES").is_some() { let mut v: Vec<_> = built.iter().map(|b| (b.2, b.0)).collect(); v.sort_by(|a, b| b.0.total_cmp(&a.0)); println!("slowest nature builders (s, thread time): {:?}", &v[..v.len().min(12)]); }
    for (n, b, _) in built { if !b.lods.is_empty() { reg.add_lods(&format!("nature/{n}"), b.lods, b.shapes); } }
}

#[cfg(test)]
mod t {
    use super::*;
    /// Every contracted name exists, meshes are finite, LODs shrink and switch outward, trees keep far LODs cheap and visible to 900 m.
    #[test]
    fn contract() {
        let mut reg = MeshRegistry::new(); register(&mut reg);
        for n in NAMES.iter().filter(|n| crop::TORN_EDGES || !n.ends_with("_e")) { let a = reg.asset(reg.get(&format!("nature/{n}")).unwrap_or_else(|| panic!("missing nature/{n}")));
            assert!((a.min.y <= 0.0 || n.starts_with("pot_")) && a.min.y > -4.0, "{n} base {}", a.min.y); assert_eq!(a.lods.len(), a.lod_dist.len());
            for l in &a.lods { assert!(!l.idx.is_empty() && l.verts.iter().all(|v| v.p().is_finite() && Vec2::from(v.uv).is_finite()), "{n}"); assert!(l.idx.iter().all(|i| (*i as usize) < l.verts.len())); }
            for i in 1..a.lods.len() { assert!(a.lods[i].tris() < a.lods[i - 1].tris() && a.lod_dist[i] > a.lod_dist[i - 1], "{n} lod {i}"); }
            let tree = ["oak", "maple", "birch", "poplar", "pine", "palm", "dead"].iter().any(|k| n.starts_with(k)); if tree { let l = a.lods.len() - 1; assert!(a.lods[0].tris() <= 6000 && a.lods[l].tris() <= 120 && a.lod_dist[l] >= 900.0, "{n} budget"); assert!(a.shapes.iter().all(|s| matches!(s, Shape::Cyl { .. })) && !a.shapes.is_empty()); } }
    }
}
