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
    let addr = |v: Vec<(&'static str, fn(&mut plan::Plan, u64))>| v.into_iter().map(|r| (r.0, r.1 as usize)).collect::<Vec<_>>(); let old = addr(places::layout(&[])); assert_eq!(old, addr(places::REGIONS.to_vec()));
    for (key, new) in places::NEW { let l = addr(places::layout(&[key])); assert_eq!(l.len(), old.len()); assert_eq!(l.iter().filter(|r| r.0 == *key).count(), 1, "{key} must stand once in the order"); for (a, b) in l.iter().zip(&old) { assert_eq!(a.0, b.0, "the order moved"); if a.0 == *key { assert_eq!(a.1, *new as usize); assert_ne!(a.1, b.1, "{key}: old and new are the same function") } else { assert_eq!(a, b) } } }
}
/// Real meshes that another crate makes, so the cache of pal_props does not hold them. Whole names only.
const NOT_IN_CACHE: &[&str] = &["gear/courier", "living/cool_box", "living/tool_bag"];
/// Without stand-ins: every mesh name that a new version asks for exists. A version in the list may be switched on any day, so all of them are built, not only `NEW_ON`.
#[test] fn new_versions_ask_only_for_real_meshes() {
    let Some(mut reg) = MeshRegistry::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../target/pal_world_props.bin"))) else {
        assert!(places::NEW_ON.is_empty(), "regions are switched on, but there is no cache of the real meshes: cargo run -p pal_world --features props --example cache_props"); println!("NOT CHECKED: no cache of the real meshes"); return };
    register(&mut reg); let all: Vec<&str> = places::NEW.iter().map(|n| n.0).collect(); for on in [places::NEW_ON.to_vec(), all] { let g = generate_layout(ISLAND_SEED, &reg, &on); let lost: Vec<&String> = g.missing.iter().filter(|m| !NOT_IN_CACHE.contains(&m.as_str())).collect(); assert!(lost.is_empty(), "new versions {on:?}: nobody made {:?} (or the cache is old: cargo run -p pal_world --features props --example cache_props)", lost) }
}
#[test] fn every_switched_key_has_a_new_version() { for k in places::NEW_ON { assert!(places::NEW.iter().any(|n| n.0 == *k), "{k}") } }
