use pal_core::*;
use std::sync::{Arc, OnceLock};

/// The shipped island and all world meshes. Slow, so built once per process.
pub fn real_world() -> &'static (Arc<WorldData>, MeshRegistry) { &both().0 }
/// What the island was planned from: fields, roads, paves.
pub fn real_plan() -> &'static pal_world::plan::Plan { &both().1 }
fn both() -> &'static ((Arc<WorldData>, MeshRegistry), pal_world::plan::Plan) { static R: OnceLock<((Arc<WorldData>, MeshRegistry), pal_world::plan::Plan)> = OnceLock::new();
    R.get_or_init(|| { let t = std::time::Instant::now(); let mut r = MeshRegistry::new(); pal_props::register(&mut r); pal_gear::register(&mut r); pal_build::register(&mut r); let a = t.elapsed();
        let (w, _, plan) = pal_world::generate_timed(seed_env(), &r); println!("real world: register {:.1}s generate {:.1}s objects {} loot {} pois {}", a.as_secs_f32(), (t.elapsed() - a).as_secs_f32(), w.objects.len(), w.loot.len(), w.pois.len()); ((Arc::new(w), r), plan) }) }
/// Island seed, override with PAL_QA_WORLD.
pub fn seed_env() -> u64 { std::env::var("PAL_QA_WORLD").ok().and_then(|s| s.parse().ok()).unwrap_or(1) }

