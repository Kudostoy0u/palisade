//! Pictures of what things fall into: `cargo run --release -p pal_living --example breaks [name...]`. Pulled apart, so that one sees the parts.
use pal_core::*;
fn main() {
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); pal_living::models::register(&mut reg); let t = std::time::Instant::now(); pal_living::shards::register(&mut reg); println!("cut in {:.0} ms", t.elapsed().as_secs_f32() * 1e3); std::fs::create_dir_all("shots/pal_living").ok();
    let only: Vec<String> = std::env::args().skip(1).collect(); let (mut n, mut sum) = (0, 0);
    let doors: Vec<String> = reg.meshes.iter().filter(|m| pal_living::is_door(&m.name)).map(|m| m.name.clone()).collect();
    for (name, kind) in pal_living::shards::LIST.iter().map(|l| (l.0, Some(l.1))).chain(doors.iter().map(|d| (d.as_str(), None))) { let Some(id) = reg.get(name) else { println!("{name} missing"); continue }; let o = WorldObject { mesh: id, pos: glam::Vec3::ZERO, rot: glam::Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: true };
        let b = pal_living::shards::bits(&reg, &o); let tris: Vec<usize> = b.iter().map(|b| reg.asset(b.mesh).lods[0].tris()).collect(); n += b.len(); sum += tris.iter().sum::<usize>(); println!("{name:24} {kind:?}: {} parts, tris {tris:?}, longest {:.2} m", b.len(), b.iter().map(|b| b.half.max_element() * 2.0).fold(0.0, f32::max));
        if !only.is_empty() && !only.iter().any(|x| name.ends_with(x.as_str()) && !name.contains("@")) { continue } let mid = (reg.asset(id).min + reg.asset(id).max) * 0.5; let mut m = MeshData::new(); for b in &b { m.append(&reg.asset(b.mesh).lods[0].clone().at(b.pos + (b.pos - mid) * vec3(0.9, 0.5, 0.9))); }
        pal_preview::turnaround(&m, &format!("shots/pal_living/break_{}.png", name.replace('/', "_"))) }
    println!("{n} parts, {sum} triangles");
}
