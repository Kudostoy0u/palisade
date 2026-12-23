//! Pictures of our models: `cargo run --release -p pal_living --example models`, then open shots/pal_living/*.png
use pal_core::*;
fn main() {
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); pal_living::models::register(&mut reg); std::fs::create_dir_all("shots/pal_living").ok();
    for n in pal_living::models::NAMES { let Some(id) = reg.get(n) else { println!("{n} missing"); continue }; let a = reg.asset(id); println!("{n:26} tris {:?} at {:?}, {:.2} .. {:.2}", a.lods.iter().map(|l| l.tris()).collect::<Vec<_>>(), a.lod_dist, a.min, a.max); pal_preview::turnaround(&a.lods[0], &format!("shots/pal_living/{}.png", n.replace('/', "_"))) }
}
