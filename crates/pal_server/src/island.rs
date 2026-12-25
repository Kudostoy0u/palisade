//! The island as the server needs it: collision shapes, loot and places. Built once per process and shared by all matches.
use crate::world_cache;
use pal_core::*;
use std::{path::Path, sync::Arc};
pub struct Island { pub world: Arc<WorldData>, pub reg: MeshRegistry }
pub fn build(seed: u64) -> Island {
    // the same meshes in the same order as `pal_app::assets`: what is furnished and where depends on which meshes there are. People have no part in the island
    let mut reg = MeshRegistry::new(); pal_gear::register(&mut reg); pal_props::register(&mut reg); pal_build::register(&mut reg); pal_sandbox::register(&mut reg); pal_living::models::register(&mut reg); pal_living::shards::register(&mut reg); pal_world::register(&mut reg);
    let mut w = pal_world::generate(seed, &reg); pal_living::furnish(&mut w, &reg, seed);
    // the server draws nothing: keep names, bounds and collision shapes only
    for m in &mut reg.meshes { for l in &mut m.lods { *l = MeshData::default() } }
    Island { world: Arc::new(w), reg }
}

impl Island {
    /// Two files, so that a small machine is ready at once.
    pub fn save(&self, folder: &Path) -> std::io::Result<()> {
        std::fs::create_dir_all(folder)?;
        self.reg.save(&folder.join("meshes.bin"))?;
        world_cache::save(&self.world, &self.reg, &folder.join("world.bin"))
    }
}

/// None if a file is missing or damaged.
pub fn load(folder: &Path) -> Option<Island> {
    let reg = MeshRegistry::load(&folder.join("meshes.bin"))?;
    let world = world_cache::load(&folder.join("world.bin"), &reg)?;
    Some(Island { world: Arc::new(world), reg })
}
