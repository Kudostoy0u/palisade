//! Bakes tree groves for the real renderer. On the build box: `PAL_LANE=nature tools/remote.sh cargo run --release -p pal_props --example nature_engine`,
//! then on the Mac: `cargo run --release -p pal_render --example view -- shots/pal_props/nature_scene shots/pal_props/polish/natNN [filter]`
//! Each species gets its own grove of ten with mixed ages; cameras stand 5 m, 30 m and 120 m off, plus one view of all outlines at 400 m.
#[path = "../../pal_app/src/world_cache.rs"] #[allow(dead_code)] mod world_cache;
#[allow(dead_code)] mod paths { pub fn write_atomic(p: &std::path::Path, d: &[u8]) -> std::io::Result<()> { std::fs::write(p, d) } } // world_cache.rs expects it at the crate root
use pal_core::{math::*, *};
use std::{fmt::Write, path::Path};
const G: f32 = 9.0;
/// Grove mixes: species, member meshes (repeated = more common).
const GROVES: &[(&str, &[&str])] = &[("oak", &["oak_a", "oak_b", "oak_c", "oak_old", "oak_a", "oak_young"]), ("maple", &["maple_a"]), ("crimson", &["maple_c", "maple_c", "maple_old"]), ("gold", &["maple_b", "maple_b", "maple_b", "maple_young"]), ("birch", &["birch_a", "birch_b", "birch_a", "birch_old", "birch_young"]), ("poplar", &["poplar_a", "poplar_a", "poplar_old", "poplar_young"]),
    ("pine", &["pine_a", "pine_b", "pine_a", "pine_old", "pine_young"]), ("upland", &["pine_c", "pine_c", "pine_c_old", "pine_c_young"]), ("palm", &["palm_a", "palm_b", "palm_young"]), ("snow", &["pine_snow_a", "pine_snow_b", "oak_snow_a"])];
fn main() { if let Err(e) = run() { eprintln!("nature_engine: {e}"); std::process::exit(1) } }
fn run() -> std::io::Result<()> {
    let d = Path::new("shots/pal_props/nature_scene"); std::fs::create_dir_all(d)?; let mut reg = MeshRegistry::new(); pal_props::nature::register(&mut reg); let n = 1025; let hf = phys::HeightField { n, spacing: 2.0, origin: vec2(-1024.0, -1024.0), h: vec![G; n * n] };
    let cell: Vec<_> = (0..n * n).map(|k| { let p = vec2((k % n) as f32, (k / n) as f32) * 2.0 - 1024.0; let t = (128.0 * (1.0 + fbm2(p * 0.02, 3, 77) * 0.2)) as u8; ([225u8, 30, 0, 0], [0u8; 4], [t, t, t, 190]) }).collect();
    // every LOD as a mesh of its own: the renderer corrects LOD distance for field of view, so a zoom lens can never show the far ones
    let dbg = ["oak_a", "oak_old", "maple_a", "birch_a", "poplar_a", "pine_a", "pine_c", "palm_a", "pine_snow_a"]; for s in dbg { let l = reg.get(&format!("nature/{s}")).map(|i| reg.asset(i).lods.clone()).unwrap_or_default(); for (i, m) in l.into_iter().enumerate() { reg.add_lods(&format!("nature/dbg_{s}_{i}"), vec![(m, 2000.0)], vec![]); } }
    // stand-in for a person: a red box 0.5 x 1.8 x 0.4 m
    let mut post = MeshData::new(); for (n, u) in [(Vec3::X, Vec3::Y), (Vec3::NEG_X, Vec3::Y), (Vec3::Z, Vec3::Y), (Vec3::NEG_Z, Vec3::Y), (Vec3::Y, Vec3::Z)] { let r = u.cross(n); let b = post.verts.len() as u32; for (s, q) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let mut v = Vertex::new((n + r * s + u * q) * vec3(0.25, 0.9, 0.2) + Vec3::Y * 0.9, n, vec2(s, q)); v.mat = Mat::Flat as u8; v.col = [235, 30, 40, 255]; post.verts.push(v) } post.idx.extend([b, b + 1, b + 2, b, b + 2, b + 3]) }
    reg.add_lods("nature/dbg_person", vec![(post, 2000.0)], vec![]);
    let (mut objects, mut cams) = (vec![], String::new()); let mut put = |n: &str, p: Vec3, yaw: f32, s: f32| if let Some(m) = reg.get(&format!("nature/{n}")) { objects.push(WorldObject { mesh: m, pos: p, rot: Quat::from_rotation_y(yaw), scale: s, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: true }) };
    let mut r = Rng::new(17); let mut cam = |name: String, e: Vec3, t: Vec3, fov: f32| { let _ = writeln!(cams, "{name} {} {} {} {} {} {} {fov}", e.x, e.y, e.z, t.x, t.y, t.z); };
    // groves in a row along X facing -Z cameras; members on a jittered golden-angle disc. Yaw stays small so that the wind lean is shared.
    for (g, (name, mix)) in GROVES.iter().enumerate() { let c = vec3((g as f32 - 4.0) * 62.0, G, 0.0); for i in 0..10 { let a = i as f32 * 2.399963 + g as f32; let q = (i as f32 + 0.6).sqrt() * 5.4; put(mix[i % mix.len()], c + vec3(a.cos() * q * 1.35, 0.0, a.sin() * q) + vec3(r.range(-1.0, 1.0), 0.0, r.range(-1.0, 1.0)), r.range(-0.6, 0.6), r.range(0.9, 1.12)) }
        cam(format!("{name}_030"), c + vec3(-9.0, 2.2, -36.0), c + vec3(0.0, 5.0, 0.0), 50.0); cam(format!("{name}_005"), c + vec3(-4.5, 1.7, -17.0), c + vec3(0.5, 4.6, -4.0), 62.0); cam(format!("{name}_120"), c + vec3(20.0, 4.0, -130.0), c + vec3(0.0, 6.0, 0.0), 24.0) }
    cam("all_400".into(), vec3(0.0, G + 14.0, -400.0), vec3(0.0, G + 6.0, 0.0), 44.0);
    // single portraits, one of each age, on open ground
    let solo = ["oak_young", "oak_a", "oak_b", "oak_c", "oak_old", "maple_young", "maple_a", "maple_b", "maple_old", "birch_young", "birch_a", "birch_b", "birch_old", "poplar_young", "poplar_a", "poplar_old"]; for (i, s) in solo.iter().enumerate() { put(s, vec3((i as f32 - 7.5) * 20.0, G, -600.0), 0.0, 1.0) }
    for (k, x) in [(0, -100.0f32), (1, 0.0), (2, 100.0)] { cam(format!("ages_{k}"), vec3(x, G + 5.0, -672.0), vec3(x, G + 6.0, -600.0), 60.0) } for (j, s) in dbg.iter().enumerate() { let x = (j as f32 - 4.0) * 90.0; for i in 0..4 { put(&format!("dbg_{s}_{i}"), vec3(x + (1.5 - i as f32) * 17.0, G, 500.0), 0.0, 1.0) } cam(format!("lods_{s}"), vec3(x, G + 4.0, 440.0), vec3(x, G + 5.5, 500.0), 38.0) }
    // crop fields 28 x 28 m at z = 900, patches half-turned at random like World does; two 1.8 m posts stand two and four rows in as stand-ins for people
    for (j, k) in ["wheat", "maize", "sunflower", "barley", "reed", "lavender", "poppy", "stubble", "bare5", "bare7"].iter().enumerate() { let c = vec3((j as f32 - 4.5) * 44.0, G, 900.0); for a in 0..7 { for b in 0..7 { let h = hash2(a, b, 611 + j as u32); put(&format!("crop_{k}_a"), c + vec3((a as f32 - 3.0) * 4.0, -0.03, (b as f32 - 3.0) * 4.0), if h < 0.5 { 0.0 } else { std::f32::consts::PI }, 1.0) } }
        for (x, z) in [(-12.0f32, -6.0f32), (0.9, -3.6), (0.2, -2.0), (1.6, 0.5)] { put("dbg_person", c + vec3(x, 0.0, z), 0.0, 1.0) }
        cam(format!("crop_{k}_edge"), c + vec3(-19.0, 1.7, -13.0), c + vec3(-4.0, 0.9, 2.0), 62.0); cam(format!("crop_{k}_in"), c + vec3(0.1, 1.55, -5.0), c + vec3(1.2, 1.35, 4.0), 72.0); let row = if ["maize", "sunflower", "bare7"].contains(k) { 2.0 / 3.0 } else { 0.5 }; let e = vec3(6.0 - row * 0.5, 1.6, 5.1);
        // hide test: two full rows between the eye and somebody standing, four between the eye and somebody crouching (1.1 m); the bare plots are the reference
        put("dbg_person", c + e.with_y(0.0) + Vec3::X * row * 3.0, 0.0, 1.0); cam(format!("crop_{k}_stand"), c + e, c + e + vec3(row * 3.0, -0.7, 0.0), 90.0); let e = e - Vec3::Z * 6.0; put("dbg_person", c + e.with_y(0.0) + Vec3::X * row * 5.0, 0.0, 0.61); cam(format!("crop_{k}_crouch"), c + e, c + e + vec3(row * 5.0, -1.05, 0.0), 60.0);
        cam(format!("crop_{k}_air"), c + vec3(-30.0, 60.0, -44.0), c, 36.0) }
    // fairness test: ten people crouching (1.25 m) 8 to 12 m inside wheat scaled to 1.4 m, seen from outside at each level of detail; the bare plot is the reference
    for (j, k) in ["wheat", "bare"].iter().enumerate() { let c = vec3(j as f32 * 400.0 - 200.0, G, 1500.0); let s = 1.4 / 1.2; for a in 0..7 { for b in 0..7 { let h = hash2(a, b, 911); put(&format!("crop_{k}_a"), c + vec3((a as f32 - 3.0) * 4.0 * s, -0.03, (b as f32 - 3.0) * 4.0 * s), if h < 0.5 { 0.0 } else { std::f32::consts::PI }, s) } }
        for i in 0..10 { put("dbg_person", c + vec3(i as f32 * 2.3 - 10.3, 0.0, -14.0 * s + 8.0 + (i * 7 % 5) as f32), 0.0, 1.25 / 1.8) }
        for d in [20.0f32, 50.0, 110.0, 200.0] { for (n, y) in [("eye", 1.6f32), ("hill", 9.0)] { cam(format!("fair_{k}_{n}_{d:.0}"), c + vec3(0.0, y, -14.0 * s + 10.0 - d), c + vec3(0.0, 0.8, -14.0 * s + 10.0), 50.0) } } }
    cam("crops_far".into(), vec3(0.0, G + 24.0, 660.0), vec3(0.0, G, 900.0), 62.0);
    cam("under_oak".into(), vec3(-124.0, G + 1.7, -604.5), vec3(-128.5, G + 5.5, -600.0), 78.0);
    let count = objects.len(); let w = WorldData { terrain: Terrain { splat_a: cell.iter().map(|c| c.0).collect(), splat_b: cell.iter().map(|c| c.1).collect(), tint: cell.iter().map(|c| c.2).collect(), hf }, objects, loot: vec![], pois: vec![], water: vec![], map: Image::new(8, 8), lobby: Vec3::ZERO };
    let mut hash = 0xcbf29ce484222325u64; let mut src: Vec<_> = std::fs::read_dir("crates/pal_props/src")?.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|f| f.to_string_lossy().starts_with("nature"))).collect(); src.sort(); for f in &src { for b in std::fs::read(f)? { hash = (hash ^ b as u64).wrapping_mul(0x100000001b3) } }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()); reg.save(&d.join("meshes.bin"))?; world_cache::save(&w, &reg, &d.join("world.bin"))?; std::fs::write(d.join("cams.txt"), cams)?; let info = format!("{:08x} nature sources, baked at unix {now}, {} meshes, {count} objects\n", hash as u32, reg.meshes.len()); std::fs::write(d.join("info.txt"), &info)?;
    let m = pal_textures::flatten(&pal_textures::generate_set()); let mut o: Vec<u8> = [m.size, m.layers, m.mips].iter().flat_map(|v| v.to_le_bytes()).collect(); o.extend((m.albedo.len() as u64).to_le_bytes()); o.extend(&m.albedo); o.extend(&m.nrm); std::fs::write(d.join("mats.bin"), o)?; print!("{info}"); Ok(())
}
