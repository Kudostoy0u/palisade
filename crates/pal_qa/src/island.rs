//! The real island for tests: built once per process, with every mesh, as the game builds it.
use pal_core::*;
use std::sync::{Arc, OnceLock};

/// The shipped island and all world meshes. Slow, so built once per process. PAL_QA_NEW=north,farm switches those new regions on; PAL_QA_NEW=none builds the old island everywhere; without it the island is as shipped.
pub fn real_world() -> &'static (Arc<WorldData>, MeshRegistry) { &both().0 }
/// What the island was planned from: fields, roads, paves.
pub fn real_plan() -> &'static pal_world::plan::Plan { &both().1 }
fn both() -> &'static ((Arc<WorldData>, MeshRegistry), pal_world::plan::Plan) { static R: OnceLock<((Arc<WorldData>, MeshRegistry), pal_world::plan::Plan)> = OnceLock::new();
    R.get_or_init(|| { let t = std::time::Instant::now(); let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_gear::register(&mut r); pal_build::register(&mut r); pal_living::models::register(&mut r); pal_world::register(&mut r); let a = t.elapsed();
        let on = std::env::var("PAL_QA_NEW").unwrap_or_default(); let on: Vec<&str> = on.split(',').filter(|s| !s.is_empty()).collect();
        let g = if on.is_empty() { pal_world::generate_full(seed_env(), &r) } else { pal_world::generate_layout(seed_env(), &r, &on) }; if !on.is_empty() { println!("new regions on: {on:?}, missing names {}: {:?}", g.missing.len(), &g.missing[..g.missing.len().min(12)]) } // an object without its mesh is left out of the world, and then no test sees it: green would mean nothing
        assert!(g.missing.is_empty(), "NOT TESTED: {} mesh names are missing, their objects are not on this island; register their crate above: {:?}", g.missing.len(), g.missing); let (w, plan) = (g.world, g.plan); println!("real world: register {:.1}s generate {:.1}s objects {} loot {} pois {}", a.as_secs_f32(), (t.elapsed() - a).as_secs_f32(), w.objects.len(), w.loot.len(), w.pois.len()); ((Arc::new(w), r), plan) }) }
/// Island seed, override with PAL_QA_WORLD.
pub fn seed_env() -> u64 { std::env::var("PAL_QA_WORLD").ok().and_then(|s| s.parse().ok()).unwrap_or(1) }

