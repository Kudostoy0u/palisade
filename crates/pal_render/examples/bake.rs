//! Generates the real game content into shots/pal_render/cache for examples/island.rs.
//! Platform independent and CPU heavy: `tools/remote.sh cargo run -p pal_render --features bake --example bake`
use pal_core::*;
use std::{path::Path, time::Instant};
#[path = "../../pal_app/src/world_cache.rs"] #[allow(dead_code)] mod world_cache;
mod paths { pub fn write_atomic(p: &std::path::Path, d: &[u8]) -> std::io::Result<()> { std::fs::write(p, d) } } // world_cache.rs expects it at the crate root
fn main() {
    let d = Path::new("shots/pal_render/cache"); std::fs::create_dir_all(d.join("tex")).expect("cache dir"); let t = Instant::now(); let mut reg = MeshRegistry::new();
    for f in [pal_gear::register as fn(&mut MeshRegistry), pal_props::register, pal_build::register, pal_character::register] { let mut r = MeshRegistry::new(); f(&mut r); reg.merge(r) } println!("meshes {} in {:.1} s", reg.meshes.len(), t.elapsed().as_secs_f32()); reg.save(&d.join("meshes.bin")).expect("save meshes");
    let t = Instant::now(); let w = pal_world::generate(7, &reg); println!("world {:.1} s: {} objects", t.elapsed().as_secs_f32(), w.objects.len()); world_cache::save(&w, &reg, &d.join("world.bin")).expect("save world"); w.map.save_png(d.join("map.png")).expect("save map");
    for p in &w.pois { println!("poi {} {:.0},{:.0} r {:.0} named {}", p.name, p.pos.x, p.pos.y, p.radius, p.named) } for b in &w.water { println!("water {:?}", b) } println!("lobby {:?}", w.lobby);
    let t = Instant::now(); let set = pal_textures::generate_set(); let _ = std::fs::remove_file(d.join("mats.bin")); let m = &set.base; for (n, m) in [("mats_hi.bin", &set.hi), ("mats_base.bin", &set.base)] { let mut o: Vec<u8> = [m.size, m.layers, m.mips].iter().flat_map(|v| v.to_le_bytes()).collect(); o.extend((m.albedo.len() as u64).to_le_bytes()); o.extend(&m.albedo); o.extend(&m.nrm); std::fs::write(d.join(n), o).expect("write materials") } std::fs::write(d.join("mats_slot.bin"), &set.slot).expect("write slots"); println!("materials {:.1} s, {} layers of {}", t.elapsed().as_secs_f32(), m.layers, m.size);
}
