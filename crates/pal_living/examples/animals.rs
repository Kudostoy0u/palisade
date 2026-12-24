//! Pictures of the animals, single and as they move: `cargo run --release -p pal_living --example animals`
use pal_core::{glam::*, *};
fn main() {
    let mut reg = MeshRegistry::new(); pal_living::animals::register(&mut reg); std::fs::create_dir_all("shots/pal_living").ok(); let get = |n: &str| reg.asset(reg.id(n)).lods[0].clone();
    for n in pal_living::animals::NAMES { let a = reg.asset(reg.id(n)); println!("{n} {:?} tris, {:?} .. {:?}", a.lods.iter().map(|l| l.tris()).collect::<Vec<_>>(), a.min, a.max) }
    pal_preview::turnaround(&get("animals/gull_sit"), "shots/pal_living/gull_sit.png");
    for (i, (up, hand)) in [(0.7f32, -0.3f32), (0.1, -0.16), (-0.5, 0.3)].iter().enumerate() { let mut m = get("animals/gull_body"); for s in [-1.0f32, 1.0] { let side = if s < 0.0 { "l" } else { "r" }; let r = Quat::from_rotation_z(up * s); let at = vec3(0.055 * s, 0.045, -0.035); m.append(&get(&format!("animals/gull_arm_{side}")).rot(r).at(at)); m.append(&get(&format!("animals/gull_hand_{side}")).rot(r * Quat::from_rotation_z(hand * s)).at(at + r * vec3(0.27 * 1.18 * s, 0.0, 0.0))); } pal_preview::turnaround(&m, &format!("shots/pal_living/gull_fly_{i}.png")) }
}
