//! Pictures of the fish, alone and as a shoal: `cargo run --release -p pal_living --example fish`
use pal_core::{glam::*, *};
fn main() {
    let mut reg = MeshRegistry::new(); pal_living::fish::register(&mut reg); std::fs::create_dir_all("shots/pal_living").ok(); let n = pal_living::fish::NAMES; let get = |n: &str, l: usize| { let a = reg.asset(reg.id(n)); a.lods[l.min(a.lods.len() - 1)].clone() };
    for n in n { let a = reg.asset(reg.id(n)); println!("{n} {:?} tris, {:?} .. {:?}", a.lods.iter().map(|l| l.tris()).collect::<Vec<_>>(), a.min, a.max) }
    let whole = |i: usize, l: usize, bend: f32| { let mut m = get(n[i * 2], l); m.append(&get(n[i * 2 + 1], l).ry(bend).at(vec3(0.0, 0.0, 0.088))); m }; pal_preview::turnaround(&whole(0, 0, 0.3), "shots/pal_living/fish.png");
    let mut m = whole(0, 0, -0.3); m.append(&whole(1, 0, 0.3).at(vec3(0.16, 0.05, 0.1))); m.append(&whole(0, 1, 0.1).at(vec3(-0.16, -0.04, 0.06))); m.append(&whole(1, 1, -0.2).at(vec3(0.05, -0.12, 0.3))); pal_preview::turnaround(&m, "shots/pal_living/fish_group.png");
}
