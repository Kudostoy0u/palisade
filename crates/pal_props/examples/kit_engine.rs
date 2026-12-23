//! Bakes a street of dressed kit buildings for the real renderer. Runs on the build box:
//! `PAL_LANE=kit tools/remote.sh cargo run --release -p pal_props --example kit_engine`, then on the Mac (ask Rendering for the GPU first)
//! `cargo run --release -p pal_render --example view -- shots/pal_props/scene shots/pal_props/polish/rNN`
mod kit_common;
#[path = "../../pal_app/src/world_cache.rs"] #[allow(dead_code)] mod world_cache;
#[allow(dead_code)] mod paths { pub fn write_atomic(p: &std::path::Path, d: &[u8]) -> std::io::Result<()> { std::fs::write(p, d) } } // world_cache.rs expects it at the crate root
use kit_common::*;
use pal_core::{math::*, *};
use pal_props::kit;
use std::{f32::consts::PI, fmt::Write, path::Path};
const G: f32 = 9.0;
fn main() { if let Err(e) = run() { eprintln!("kit_engine: {e}"); std::process::exit(1) } }
fn run() -> std::io::Result<()> {
    let d = Path::new("shots/pal_props/scene"); std::fs::create_dir_all(d)?; let mut reg = MeshRegistry::new(); kit::register(&mut reg); // a player's wooden wall as a plain board in the real material: the value reference inside rooms
    let swatch = reg.add("ref/build_wood", mesh::bbox(vec3(5.0, 3.7, 0.16), 0.03, 1).paint(Mat::BuildWood, [250, 244, 236]).at(Vec3::Y * 1.85), vec![]);
    let metal = reg.add("ref/build_metal", mesh::bbox(vec3(5.0, 3.7, 0.16), 0.03, 1).paint(Mat::BuildMetal, [252, 250, 230]).at(Vec3::Y * 1.85), vec![]);
    let n = 1025; let hf = phys::HeightField { n, spacing: 2.0, origin: vec2(-1024.0, -1024.0), h: vec![G; n * n] };
    let cell: Vec<_> = (0..n * n).map(|k| { let p = vec2((k % n) as f32, (k / n) as f32) * 2.0 - 1024.0; let r = p.x.abs() < 130.0 && p.y.abs() < 3.5; let t = (128.0 * (1.0 + fbm2(p * 0.02, 3, 77) * 0.2)) as u8; (if r { [0; 4] } else { [220, 35, 0, 0] }, if r { [0u8, 0, 255, 0] } else { [0; 4] }, [t, t, t, if r { 0 } else { 210 }]) }).collect();
    let (mut objects, mut cams, mut lights) = (vec![], String::new(), String::new()); let (mut xa, mut xb) = (-95.0f32, -95.0f32);
    let mut cam = |name: &str, e: Vec3, t: Vec3, fov: f32| { let _ = writeln!(cams, "{name} {} {} {} {} {} {} {fov}", e.x, e.y, e.z, t.x, t.y, t.z); };
    // two rows facing each other; every style in all three layouts, finishes rotating so that neighbours differ
    let mut i = 0; for v in 0..LAYOUTS { for s in kit::style::STYLES.map(|s| s.1) { let h = house(s, ((i + v as usize) % 4) as u8, i as u32 * 7 + 1, v); let south = i % 2 == 0; let x = if south { &mut xa } else { &mut xb }; *x += h.half.x + 4.5; let (yaw, z) = if south { (0.0, 9.5 + h.half.y) } else { (PI, -9.5 - h.half.y) }; let o = vec3(*x, G + 0.45, z); *x += h.half.x; let q = Quat::from_rotation_y(yaw); let at = |x: f32, y: f32, z: f32| o + q * vec3(x, y, z);
        for p in &h.parts { objects.push(WorldObject { mesh: reg.id(&p.name), pos: o + q * p.pos, rot: q * Quat::from_rotation_y(p.yaw), scale: 1.0, tint: p.tint, harvest: None, surface: Surface::Wood, solid: true }) } for l in &h.lights { let l = o + q * *l; let _ = writeln!(lights, "{} {} {} 6.5 1.3 1.0 0.65", l.x, l.y, l.z); }
        if v == 0 { let (x, z, k) = if s == "suburb" { (1.2, -2.2, 0.5) } else { (-1.6, -1.2, 0.5) }; for (mesh, dx) in [(swatch, 0.0), (metal, 2.7)] { objects.push(WorldObject { mesh, pos: at(x - dx, 0.0, z - dx * 0.35), rot: q * Quat::from_rotation_y(0.55), scale: k, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: true }) } }
        let k = h.half.y; cam(&format!("front_{s}{v}"), at(-h.half.x - 1.0, 1.3, -k - 8.6), at(0.3, 3.2, -k + 3.0), 62.0); if v == 0 { cam(&format!("back_{s}"), at(h.half.x + 4.0, 3.0, k + 9.5), at(0.0, 3.0, 1.0), 60.0); cam(&format!("room_{s}"), at(h.half.x - 0.9, 1.65, k - 0.8), at(-3.0, 1.75, -k + 0.4), 72.0); if v == 0 && matches!(s, "brick" | "industrial") { let x = if s == "brick" { 2.5 } else { -5.0 }; cam(&format!("sign_{s}"), at(x - 1.5, 1.8, -k - 4.5), at(x, 3.3, -k), 50.0) } cam(&format!("eave_{s}"), at(-1.5, 1.2, -k - 4.2), at(1.5, if h.tall { 7.6 } else { 3.9 }, -k), 60.0) } i += 1 } }
    let mut x = -20.0f32; for (st, part) in [("suburb", "wall_window"), ("brick", "wall"), ("industrial", "wall"), ("cabin", "wall")] { for c in kit::breakage::debris(st, part) { if let Some(m) = reg.get(&c.mesh) { objects.push(WorldObject { mesh: m, pos: vec3(x, G + 0.2, -60.0) + c.pos, rot: c.rot, scale: 1.0, tint: [255; 4], harvest: None, surface: Surface::Wood, solid: false }) } } x += 5.4 }
    cam("break", vec3(-12.0, G + 2.2, -74.0), vec3(-12.0, G + 1.9, -60.0), 58.0); cam("street", vec3(-88.0, G + 2.1, 1.0), vec3(-40.0, G + 3.4, 0.0), 62.0); cam("street2", vec3(60.0, G + 7.0, -1.0), vec3(0.0, G + 3.0, 0.0), 58.0); cam("air", vec3(-90.0, G + 30.0, 42.0), vec3(-30.0, G + 2.0, 0.0), 50.0);
    let count = objects.len(); let w = WorldData { terrain: Terrain { splat_a: cell.iter().map(|c| c.0).collect(), splat_b: cell.iter().map(|c| c.1).collect(), tint: cell.iter().map(|c| c.2).collect(), hf }, objects, loot: vec![], pois: vec![], water: vec![], map: Image::new(8, 8), lobby: Vec3::ZERO };
    // hash of the kit sources, so an old picture is never judged as new
    let mut hash = 0xcbf29ce484222325u64; let mut src: Vec<_> = std::fs::read_dir("crates/pal_props/src")?.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|f| f.to_string_lossy().starts_with("kit"))).collect(); src.push("crates/pal_props/examples/kit_common/mod.rs".into()); src.push("crates/pal_props/examples/kit_engine.rs".into()); src.sort(); for f in &src { for b in std::fs::read(f)? { hash = (hash ^ b as u64).wrapping_mul(0x100000001b3) } }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()); reg.save(&d.join("meshes.bin"))?; world_cache::save(&w, &reg, &d.join("world.bin"))?; std::fs::write(d.join("cams.txt"), cams)?; std::fs::write(d.join("lights.txt"), lights)?; let info = format!("{:08x} kit sources, baked at unix {now}, {} meshes, {count} objects\n", hash as u32, reg.meshes.len()); std::fs::write(d.join("info.txt"), &info)?;
    let m = pal_textures::flatten(&pal_textures::generate_set()); let mut o: Vec<u8> = [m.size, m.layers, m.mips].iter().flat_map(|v| v.to_le_bytes()).collect(); o.extend((m.albedo.len() as u64).to_le_bytes()); o.extend(&m.albedo); o.extend(&m.nrm); std::fs::write(d.join("mats.bin"), o)?; print!("{info}"); Ok(())
}
