//! A tree falls, in pictures: `cargo run --release -p pal_living --example trees [oak_a ...]` draws what `Trees::draw` gives at ten moments, and the stump alone.
use pal_core::{phys::HeightField, *};
use pal_living::Living;
use pal_sim::*;
fn main() {
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); let t = std::time::Instant::now(); pal_living::shards::register(&mut reg); println!("cut in {:.0} ms", t.elapsed().as_secs_f32() * 1e3); std::fs::create_dir_all("shots/pal_living").ok();
    let mut only: Vec<String> = std::env::args().skip(1).collect(); if only.is_empty() { only = ["oak_a", "pine_a", "birch_a", "palm_a"].map(String::from).to_vec() }
    let ground = |w: f32, d: f32| MeshData { ..{ let mut m = MeshData::new(); for (x, z) in [(-w, -d), (-w, d), (w, d), (w, -d)] { let mut v = Vertex::new(vec3(x, 0.0, z), Vec3::Y, vec2(x, z)); v.col = [120, 142, 84, 255]; m.verts.push(v) } m.idx = vec![0, 1, 2, 0, 2, 3]; m } };
    for n in only { let Some(mesh) = reg.get(&format!("nature/{n}")) else { println!("{n} missing"); continue }; let o = WorldObject { mesh, pos: Vec3::ZERO, rot: glam::Quat::IDENTITY, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: true };
        let w = std::sync::Arc::new(WorldData { terrain: Terrain { hf: HeightField::flat(65, 32.0, 0.0), splat_a: vec![], splat_b: vec![], tint: vec![] }, objects: vec![o], loot: vec![], pois: vec![Poi { name: "A".into(), pos: glam::Vec2::ZERO, radius: 50.0, named: true }], water: vec![], map: Image::new(1, 1), lobby: Vec3::ZERO });
        let mut s = Sim::new(w.clone(), &reg, &SimConfig { seed: 1, bots: 0, ground_start: true }); s.actors[0].mv.pos = vec3(0.0, 0.0, 1.6); let mut l = Living::new(&s, &reg); l.fell = true; s.events.clear(); s.events.push(GameEvent::ObjectDestroyed { object: 0, pos: Vec3::Y * 2.0, half: Vec3::ONE, surface: Surface::Wood });
        let mut shot = 0; for k in 0..180 { l.after(&mut s); s.events.clear(); if [1, 40, 66, 86, 90, 100, 114, 126, 138, 150].contains(&k) { let mut m = ground(9.0, 13.0); l.draw(&w, Vec3::ZERO, 400.0, 1.0, |d| { let [y, k] = d.flat; m.append(&reg.asset(d.mesh).lods[0].clone().rot(d.rot).at(d.pos).map(|v| v.pos[1] = y + (v.pos[1] - y) * k)); }); pal_preview::turnaround(&m, &format!("shots/pal_living/fall_{n}_{shot}.png")); shot += 1 } }
        if let Some(i) = reg.get(&format!("bits/nature/{n}/stump")) { pal_preview::turnaround(&reg.asset(i).lods[0], &format!("shots/pal_living/stump_{n}.png")) } println!("{n} {shot}") }
}
