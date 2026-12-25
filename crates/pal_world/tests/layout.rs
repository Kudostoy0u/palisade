//! The switch between old and new versions of a region (`places::NEW`, `places::NEW_ON`).
use pal_core::*;
use pal_world::*;

/// Everything that is placed, in order, bit for bit: objects, loot, and the ground with its painting.
fn print(g: &Generated) -> (Vec<String>, Vec<String>, Vec<u32>) {
    let w = &g.world; let b = |v: Vec3| [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()];
    let o = w.objects.iter().map(|o| format!("{:?} {:?} {:?} {} {:?}", o.mesh, b(o.pos), o.rot.to_array().map(f32::to_bits), o.scale.to_bits(), o.tint)).collect(); let l = w.loot.iter().map(|l| format!("{l:?}")).collect();
    let t = &w.terrain; let h = t.hf.h.iter().map(|v| v.to_bits()).chain(t.splat_a.iter().chain(&t.splat_b).map(|s| u32::from_le_bytes(*s))).collect(); (o, l, h)
}
#[test] fn nothing_named_is_the_old_island() { let reg = proxy::dev_registry(); for seed in [1u64, 7] { let (a, b) = (print(&generate_layout(seed, &reg, &[])), print(&generate_layout(seed, &reg, &["no such region"]))); assert!(!a.0.is_empty() && !a.1.is_empty()); assert!(a == b, "an unknown key changed the island of seed {seed}"); if places::NEW_ON.is_empty() { assert!(a == print(&generate_full(seed, &reg)), "seed {seed}") } } }
#[test] fn a_key_swaps_its_own_region_only() {
    // What each region lays out on an empty plan. Not the address of its function: the compiler may give one function two.
    let laid = |v: Vec<(&'static str, fn(&mut plan::Plan, u64))>| -> Vec<(&'static str, String)> { v.into_iter().map(|(name, lay)| { let mut p = plan::Plan::default(); lay(&mut p, 1); let count = [p.blds.len(), p.props.len(), p.roads.len(), p.paths.len(), p.pads.len(), p.paves.len(), p.forms.len(), p.looks.len()]; (name, format!("{count:?} {:?}", p.props.iter().map(|q| (q.mesh.clone(), q.p)).collect::<Vec<_>>())) }).collect() };
    let old = laid(places::layout(&[])); assert_eq!(old, laid(places::REGIONS.to_vec()));
    for (key, _) in places::NEW { let l = laid(places::layout(&[key])); assert_eq!(l.len(), old.len()); assert_eq!(l.iter().filter(|r| r.0 == *key).count(), 1, "{key} must stand once in the order");
        for (a, b) in l.iter().zip(&old) { assert_eq!(a.0, b.0, "the order moved"); if a.0 == *key { assert!(a.1 != b.1, "{key}: old and new lay out the same") } else { assert!(a.1 == b.1, "{key} changed {}", a.0) } } }
}
/// Real meshes that another crate makes, so the cache of pal_props does not hold them. Whole names only.
const NOT_IN_CACHE: &[&str] = &["gear/courier", "living/cool_box", "living/tool_bag"];
/// Without stand-ins: every mesh name that a new version asks for exists. A version in the list may be switched on any day, so all of them are built, not only `NEW_ON`.
#[test] fn new_versions_ask_only_for_real_meshes() {
    let Some(mut reg) = MeshRegistry::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/pal_world_props.bin"))) else {
        assert!(places::NEW_ON.is_empty(), "regions are switched on, but there is no cache of the real meshes: cargo run -p pal_world --features props --example cache_props"); println!("NOT CHECKED: no cache of the real meshes"); return };
    register(&mut reg); let all: Vec<&str> = places::NEW.iter().map(|n| n.0).collect(); for on in [places::NEW_ON.to_vec(), all] { let g = generate_layout(ISLAND_SEED, &reg, &on); let lost: Vec<&String> = g.missing.iter().filter(|m| !NOT_IN_CACHE.contains(&m.as_str())).collect(); assert!(lost.is_empty(), "new versions {on:?}: nobody made {:?} (or the cache is old: cargo run -p pal_world --features props --example cache_props)", lost) }
}
/// A place named twice stands twice on the map and is drawn twice as often as a start.
#[test] fn no_place_is_named_twice() { let reg = proxy::dev_registry(); let g = generate_layout(ISLAND_SEED, &reg, places::NEW_ON); let mut n: Vec<&str> = g.world.pois.iter().filter(|p| p.named).map(|p| p.name.as_str()).collect(); n.sort_unstable(); assert!(n.len() > 10, "{n:?}"); for w in n.windows(2) { assert_ne!(w[0], w[1], "named twice") } }
#[test] fn every_switched_key_has_a_new_version() { for k in places::NEW_ON { assert!(places::NEW.iter().any(|n| n.0 == *k), "{k}") } }
