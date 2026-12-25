//! The island that the tests of pal_ai, pal_sim and pal_vehicle stand on: no mesh name may be missing in it, or whole places are left out in silence
//! (on 24 Dec it was the city, 10,508 objects).
use pal_core::*;
use pal_world::*;

#[test]
fn every_placed_name_has_a_stand_in() {
    let mut real = MeshRegistry::new();
    pal_props::register(&mut real);
    let mut reg = MeshRegistry::new();
    proxy::boxes_for(&mut reg);
    let boxes = reg.meshes.len();
    proxy::fill_from(&mut reg, &real);
    let g = generate_full(ISLAND_SEED, &reg);
    println!("{boxes} boxes, {} names from the real props, {} objects", reg.meshes.len() - boxes, g.world.objects.len());
    let missing = g.missing.iter().take(20).collect::<Vec<_>>();
    assert!(missing.is_empty(), "{} names that neither pal_props nor pal_world makes, e.g. {missing:?}", g.missing.len());
}

/// Somebody standing shows from the chest up above every crop on the island, whatever a place asks for (Director, 24 Dec).
#[test]
fn nobody_vanishes_in_a_crop() {
    let mut real = MeshRegistry::new();
    pal_props::register(&mut real);
    let g = generate_full(ISLAND_SEED, &real);
    let mut tallest = std::collections::BTreeMap::<&str, (f32, usize)>::new();
    for o in &g.world.objects {
        let a = real.asset(o.mesh);
        // the maze is the one exception and has its own test (maze.rs)
        if !a.name.starts_with("nature/crop_") || a.name.starts_with("nature/crop_maze_") { continue }
        let t = tallest.entry(&a.name).or_default();
        *t = (t.0.max(a.max.y * o.scale), t.1 + 1);
    }
    println!("tallest tip in metres, how many: {tallest:?}");
    assert!(tallest.values().map(|t| t.1).sum::<usize>() > 1000, "the fields are gone");
    let high: Vec<_> = tallest.iter().filter(|(_, t)| t.0 > 1.305).collect();
    assert!(high.is_empty(), "taller than {} m: {high:?}", 1.3);
}
