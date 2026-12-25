//! Pictures of the crab, alone and with its hole: `cargo run --release -p pal_living --example crabs`
use pal_core::{glam::*, *};
fn main() {
    let mut reg = MeshRegistry::new(); pal_living::crabs::register(&mut reg); std::fs::create_dir_all("shots/pal_living").ok(); let n = pal_living::crabs::NAMES; let get = |n: &str, l: usize| { let a = reg.asset(reg.id(n)); a.lods[l.min(a.lods.len() - 1)].clone() };
    for n in n { let a = reg.asset(reg.id(n)); println!("{n} {:?} tris, {:?} .. {:?}", a.lods.iter().map(|l| l.tris()).collect::<Vec<_>>(), a.min, a.max) }
    let whole = |l: usize, lift: f32| { let mut m = get(n[0], l); m.append(&get(n[1], l).rz(lift)); m.append(&get(n[2], l).rz(-lift)); m }; pal_preview::turnaround(&whole(0, 0.0), "shots/pal_living/crab.png"); pal_preview::turnaround(&get(n[3], 0), "shots/pal_living/crab_hole.png");
    let mut m = whole(0, 0.14); m.append(&whole(1, 0.0).at(vec3(0.42, 0.0, 0.1))); m.append(&get(n[3], 0).at(vec3(-0.4, 0.0, 0.0))); m.append(&whole(0, 0.0).rx(0.35).at(vec3(-0.4, -0.05, 0.0))); pal_preview::turnaround(&m, "shots/pal_living/crab_group.png");
}
