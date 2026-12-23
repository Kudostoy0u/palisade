//! Contact sheet of all sandbox meshes and triangle counts. `cargo run -p pal_sandbox --example sheet` -> shots/pal_sandbox/
use pal_core::*;
use pal_preview::*;
fn main() {
    let mut r = MeshRegistry::new(); let t = std::time::Instant::now(); pal_sandbox::register(&mut r); println!("register {:.2} s", t.elapsed().as_secs_f32());
    for m in &r.meshes { println!("{:28} tris {:?} size {:.2?}", m.name, m.lods.iter().map(|l| l.tris()).collect::<Vec<_>>(), (m.max - m.min).to_array()) }
    let v: Vec<&MeshData> = r.meshes.iter().map(|m| &m.lods[0]).collect(); sheet(&v, 4, "shots/pal_sandbox/sheet.png");
    let set: Vec<MeshData> = [(5usize, -1.6f32, 0.0f32, 0.4f32), (6, 0.2, 0.0, 0.2), (6, 0.85, 0.1, 1.0), (6, 0.5, 0.7, 2.0), (7, 2.1, 0.3, 0.3)].iter().filter_map(|a| r.meshes.get(a.0).map(|m| m.lods[0].clone().ry(a.3).at(glam::vec3(a.1, 0.0, a.2)))).collect();
    render(&set, &Shot { eye: glam::vec3(0.6, 1.9, -5.0), target: glam::vec3(0.2, 0.4, 0.0), fov_deg: 45.0, size: (1300, 800), ..Default::default() }).save_png("shots/pal_sandbox/fuel.png").ok();
    // as seen in play: on the ground, 3.4 m camera boom
    let row: Vec<MeshData> = r.meshes.iter().enumerate().map(|(i, m)| m.lods[0].clone().at(glam::vec3((i % 5) as f32 * 1.1 - 2.2, 0.0, (i / 5) as f32 * -1.8))).collect();
    render(&row, &Shot { eye: glam::vec3(0.6, 2.1, 3.6), target: glam::vec3(0.0, 0.2, 0.0), fov_deg: 55.0, ..Default::default() }).save_png("shots/pal_sandbox/play_view.png").ok();
    // the whole brine works, from a scout's eye and from inside
    let mut small = MeshRegistry::new(); small.add("x", pal_core::mesh::bbox(glam::Vec3::ONE, 0.0, 1), vec![]); let w = std::sync::Arc::new(WorldData { terrain: Terrain { hf: phys::HeightField::flat(65, 32.0, 0.0), splat_a: vec![], splat_b: vec![], tint: vec![] }, objects: vec![], loot: vec![], pois: vec![], water: vec![], map: Image::new(1, 1), lobby: glam::Vec3::ZERO });
    let mut sim = pal_sim::Sim::new(w, &small, &pal_sim::SimConfig { seed: 1, bots: 0, ground_start: true }); let sb = pal_sandbox::Sandbox::with_sites(&mut sim, pal_sandbox::Sites { works: vec![(glam::Vec3::ZERO, 0.0)], ..Default::default() }, 1); let mut set = vec![];
    sb.draw(glam::Vec3::ZERO, 500.0, |k, p, q, s| if let Some(m) = r.get(pal_sandbox::models::NAMES[k]) { set.push(r.asset(m).lods[0].clone().transform(glam::Mat4::from_scale_rotation_translation(glam::Vec3::splat(s), q, p))) });
    for (n, e, t, f) in [("works", glam::vec3(-17.0, 11.0, -26.0), glam::vec3(0.0, 0.5, 0.0), 45.0f32), ("works_low", glam::vec3(13.0, 2.2, -13.0), glam::vec3(-1.0, 1.4, 4.0), 60.0)] { render(&set, &Shot { eye: e, target: t, fov_deg: f, size: (1500, 900), ..Default::default() }).save_png(format!("shots/pal_sandbox/{n}.png")).ok(); }
    // a line from its low end, with somebody's trolley on it
    { use glam::*; let m = |n: &str| r.asset(r.id(n)).lods[0].clone(); let (a, b) = (vec3(0.0, 0.0, 0.0), vec3(0.0, 6.0, -60.0)); let sag = pal_sandbox::line::sag(a, b); let c = |t: f32| pal_sandbox::line::cable(a, b, sag, t); let mut set = vec![m("sandbox/line_post"), m("sandbox/line_post_broken").at(vec3(3.2, 0.0, 0.4)), m("sandbox/line_post").ry(3.14).at(b)]; for i in 0..6 { let (p, q) = (c(i as f32 / 6.0), c((i + 1) as f32 / 6.0)); set.push(m("sandbox/line_cable").rot(pal_sandbox::pool::along(q - p)).at(p)) } let t = c(0.05); set.push(m("sandbox/line_trolley").rot(pal_sandbox::pool::along(c(0.06) - t)).at(t));
    render(&set, &Shot { eye: vec3(4.4, 1.7, 5.4), target: vec3(0.6, 2.5, -6.0), fov_deg: 55.0, size: (1500, 900), ..Default::default() }).save_png("shots/pal_sandbox/line.png").ok(); render(&[m("sandbox/line_trolley").at(Vec3::Y * 0.6)], &Shot { eye: vec3(0.7, 0.75, 0.8), target: vec3(0.0, 0.5, 0.0), fov_deg: 35.0, size: (900, 700), ..Default::default() }).save_png("shots/pal_sandbox/trolley.png").ok(); }
    let v: Vec<&MeshData> = r.meshes.iter().filter_map(|m| m.lods.last()).collect(); sheet(&v, 3, "shots/pal_sandbox/sheet_far.png");
}
