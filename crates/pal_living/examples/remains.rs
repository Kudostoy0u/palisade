//! Pictures of what stays behind: `cargo run --release -p pal_living --example remains`
use pal_core::*;
fn main() {
    let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); let t = std::time::Instant::now(); pal_living::remains::register(&mut reg); println!("made in {:.0} ms", t.elapsed().as_secs_f32() * 1e3); std::fs::create_dir_all("shots/pal_living").ok();
    for n in ["nature/rock_s_a", "nature/rock_m_a", "nature/rock_l_a", "nature/rock_snow_a", "clutter/car_sedan", "clutter/car_pickup", "clutter/van", "clutter/tractor"] { let Some(i) = reg.get(&format!("remains/{n}")) else { println!("{n} missing"); continue }; let mut m = reg.asset(i).lods[0].clone(); let b = m.verts.len() as u32; let (lo, hi) = m.bounds(); let w = (hi - lo).max_element() * 0.55;
        for (x, z) in [(-w, -w), (-w, w), (w, w), (w, -w)] { let mut v = Vertex::new(vec3(x, -0.08, z), Vec3::Y, vec2(x, z) * 0.5); v.col = [120, 142, 84, 255]; m.verts.push(v) } m.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
        pal_preview::turnaround(&m, &format!("shots/pal_living/remains_{}.png", n.split('/').nth(1).unwrap_or(n))) }
}
