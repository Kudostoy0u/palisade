//! Bakes parked vehicles, the roadside set, the fuel stop roof and furnished rooms for the real renderer. On the build box:
//! `PAL_LANE=clutter tools/remote.sh cargo run --release -p pal_props --example clutter_engine`, then on the Mac
//! `cargo run --release -p pal_render --example view -- shots/pal_props/clutter_scene shots/pal_props/polish/clNN [filter]` (through tools/gpu.sh)
#[allow(dead_code, unused_imports)] mod kit_common;
#[path = "../../pal_app/src/world_cache.rs"] #[allow(dead_code)] mod world_cache;
#[allow(dead_code)] mod paths { pub fn write_atomic(p: &std::path::Path, d: &[u8]) -> std::io::Result<()> { std::fs::write(p, d) } } // world_cache.rs expects it at the crate root
use pal_core::{math::*, *};
use pal_props::{clutter, kit};
use std::{f32::consts::PI, fmt::Write, path::Path};
const G: f32 = 9.0;
/// Finished wall face of an outer panel, measured from its centre plane: kit half thickness plus the lining.
const FACE: f32 = 0.131;
fn main() { if let Err(e) = run() { eprintln!("clutter_engine: {e}"); std::process::exit(1) } }
fn run() -> std::io::Result<()> {
    let d = Path::new("shots/pal_props/clutter_scene"); std::fs::create_dir_all(d)?; let mut reg = MeshRegistry::new(); kit::register(&mut reg); clutter::register(&mut reg);
    let n = 1025; let hf = phys::HeightField { n, spacing: 2.0, origin: vec2(-1024.0, -1024.0), h: vec![G; n * n] }; let (mut cams, mut lights) = (String::new(), String::new()); let mut objects: Vec<WorldObject> = vec![];
    let cell: Vec<_> = (0..n * n).map(|k| { let p = vec2((k % n) as f32, (k / n) as f32) * 2.0 - 1024.0; let r = p.x.abs() < 130.0 && (p.y.abs() < 5.0 || (p.y - 200.0).abs() < 14.0); let t = (128.0 * (1.0 + fbm2(p * 0.02, 3, 77) * 0.2)) as u8; (if r { [0; 4] } else { [220, 35, 0, 0] }, if r { [0u8, 0, 255, 0] } else { [0; 4] }, [t, t, t, if r { 0 } else { 210 }]) }).collect();
    let mut cam = |name: &str, e: Vec3, t: Vec3, fov: f32| { let _ = writeln!(cams, "{name} {} {} {} {} {} {} {fov}", e.x, e.y, e.z, t.x, t.y, t.z); };
    let mut put = |name: &str, pos: Vec3, yaw: f32, tint: [u8; 4]| if let Some(mesh) = reg.get(name) { objects.push(WorldObject { mesh, pos, rot: Quat::from_rotation_y(yaw), scale: 1.0, tint, harvest: None, surface: Surface::Wood, solid: true }) } else { eprintln!("missing {name}") };
    const W: [u8; 4] = [255; 4];
    // houses on both sides of the street, vehicles parked along the kerb
    let mut x = -70.0; for (i, s) in ["suburb", "brick", "suburb", "modern", "brick", "suburb"].iter().enumerate() { let h = kit_common::house(s, (i % 4) as u8, i as u32 * 7 + 1, (i % 3) as u8); x += h.half.x + 3.0; let o = vec3(x, G + 0.45, -11.0 - h.half.y); x += h.half.x; for p in &h.parts { put(&p.name, o + Quat::from_rotation_y(PI) * p.pos, PI + p.yaw, p.tint) } }
    for (i, (name, l)) in [("car_sedan", 4.4), ("car_pickup", 5.0), ("van", 4.8), ("tractor", 3.5)].into_iter().enumerate() { let c = vec3(-48.0 + i as f32 * 24.0, G, 2.4); let t = clutter::tints(name); let tint = |k: usize| if t.is_empty() { W } else { t[k % t.len()] }; put(&format!("clutter/{name}"), c, PI * 0.5, tint([0, 6, 2, 0][i])); put(&format!("clutter/{name}"), c + vec3(9.0, 0.0, -4.9), -PI * 0.5, tint([3, 0, 4, 0][i]));
        let half = l * 0.5; for (v, a) in [("front", 0.62f32), ("side", PI * 0.5), ("back", 2.55)] { let dir = vec3(-a.cos(), 0.0, a.sin()); let e = c + dir * (5.0 + half * a.cos().abs()) + Vec3::Y * 1.65; cam(&format!("{name}_{v}"), e, c + Vec3::Y * 0.95, 58.0) }
        cam(&format!("{name}_glass"), c + vec3(0.3, 1.65, 3.0), c + vec3(0.1, 1.2, 0.0), 62.0); cam(&format!("{name}_rear"), c + vec3(half + 3.5, 1.7, 0.4), c + vec3(half - 0.6, 1.2, 0.0), 50.0) }
    // roadside set on grass, seen from standing height at 4 m and from 60 m above
    let ways: Vec<&str> = clutter::NAMES.iter().copied().skip_while(|n| *n != "wheelbarrow").filter(|n| !n.starts_with("gas_")).collect();
    for (i, n) in ways.iter().enumerate() { let c = vec3((i % 10) as f32 * 9.0 - 40.0, G, 60.0 + (i / 10) as f32 * 12.0); let t = clutter::tints(n); put(&format!("clutter/{n}"), c, 0.0, if t.is_empty() { W } else { t[i % t.len()] }); cam(&format!("way_{n}"), c + vec3(-2.2, 1.65, -3.6), c + Vec3::Y * 0.6, 60.0) }
    // a hedge of two pieces that stops at a gap, and the boat from behind and from the side
    { let c = vec3(-20.0, G, 100.0); for i in 0..2 { put("clutter/hedge", c + Vec3::X * (5.0 * i as f32), 0.0, W) } cam("hedge_end", c + vec3(-5.2, 1.7, -2.6), c + vec3(-2.0, 0.6, 0.0), 60.0); cam("hedge_top", c + vec3(0.6, 2.1, -2.6), c + vec3(2.6, 1.0, 0.0), 60.0);
        let b = vec3(10.0, G, 100.0); put("clutter/boat_small", b, 0.0, clutter::tints("boat_small")[4]); cam("boat_stern", b + vec3(-0.6, 1.7, 5.0), b + vec3(0.0, 0.5, 1.5), 50.0); cam("boat_side", b + vec3(-4.4, 1.6, 0.6), b + vec3(0.0, 0.5, 0.0), 60.0) }
    { let c = vec3(40.0, G, 100.0); put("clutter/radio_mast", c, 0.0, W); cam("mast_near", c + vec3(-9.0, 1.7, 11.0), c + vec3(0.0, 6.5, 0.0), 62.0); cam("mast_deck", c + vec3(-1.9, 13.6, 1.0), c + vec3(-9.0, 9.0, 9.0), 70.0) }
    cam("way_air", vec3(0.0, G + 60.0, 40.0), vec3(0.0, G, 68.0), 62.0);
    // fuel stop: whole, coming down, stump
    for (j, parts) in [&["gas_canopy"][..], &["gas_canopy_roof", "gas_canopy_frame"], &["gas_canopy_frame"]].iter().enumerate() { let c = vec3(-30.0 + j as f32 * 24.0, G, 200.0); for p in *parts { put(&format!("clutter/{p}"), c, 0.0, W) } cam(&format!("fuel_{j}"), c + vec3(-7.5, 1.7, -10.5), c + vec3(0.0, 3.2, 0.0), 62.0) }
    // rooms: lined 10 x 5 m boxes with the wall objects on the long wall
    let rooms: [(&str, &[(&str, f32, f32)]); 4] = [("bed", &[("wall_pic_field", -2.9, 1.95), ("wall_pic_snow", -1.75, 1.95), ("wall_clock_round", 0.3, 2.05), ("wall_pic_birds", 1.7, 1.95), ("wall_pic_oval", 2.6, 1.95)]), ("study", &[("wall_shelf_books", -3.3, 1.85), ("wall_chart_sea", -1.6, 1.78), ("wall_chart_plan", 0.6, 1.8), ("wall_lamp", 1.7, 1.95), ("wall_clock_case", 2.6, 1.85)]), ("kitchen", &[("wall_shelf_tins", -3.2, 1.9), ("wall_plates", -1.3, 1.97), ("wall_pans", 1.0, 1.83)]), ("hall", &[("wall_coats", -3.4, 1.7), ("wall_mirror", -1.9, 1.78), ("wall_coats_b", 0.6, 1.7), ("wall_hats", 2.3, 1.78), ("wall_damp", 3.7, 1.95)])];
    for (i, (room, items)) in rooms.iter().enumerate() { let o = vec3(-45.0 + i as f32 * 24.0, G + 0.45, 120.0); let tint = kit::lining::tint_for(room, 1); let st = "suburb";
        for x in [-2.5f32, 2.5] { for (n, y) in [("foundation", 0.0), ("floor", 0.0), ("roof_flat", 4.0)] { put(&format!("kit/{st}/{n}"), o + vec3(x, y, 0.0), 0.0, W) } put(&format!("kit/{st}/ceiling_light"), o + vec3(x, 3.75, 0.0), 0.0, W); let _ = writeln!(lights, "{} {} {} 6.5 1.3 1.0 0.65", o.x + x, o.y + 3.15, o.z); }
        for (part, p, dd) in [("wall", vec3(-2.5, 0.0, -2.5), 'N'), ("wall", vec3(2.5, 0.0, -2.5), 'N'), ("wall_door", vec3(-2.5, 0.0, 2.5), 'S'), ("wall_window2", vec3(2.5, 0.0, 2.5), 'S'), ("wall_window", vec3(5.0, 0.0, 0.0), 'E'), ("wall", vec3(-5.0, 0.0, 0.0), 'W')] { let y = kit::yaw_facing(dd); put(&format!("kit/{st}/{part}"), o + p, y, W); if let Some(l) = kit::lining(st, part, room) { put(&l, o + p, y, tint) } }
        for (n, x, y) in *items { put(&format!("clutter/{n}"), o + vec3(*x, *y, -2.5 + FACE), PI, W) } cam(&format!("room_{room}"), o + vec3(1.6, 1.65, 2.0), o + vec3(-1.6, 1.7, -2.5), 74.0); cam(&format!("room_{room}_b"), o + vec3(-1.4, 1.65, 1.6), o + vec3(1.9, 1.75, -2.5), 66.0) }
    let count = objects.len(); let w = WorldData { terrain: Terrain { splat_a: cell.iter().map(|c| c.0).collect(), splat_b: cell.iter().map(|c| c.1).collect(), tint: cell.iter().map(|c| c.2).collect(), hf }, objects, loot: vec![], pois: vec![], water: vec![], map: Image::new(8, 8), lobby: Vec3::ZERO };
    // hash of the sources, so an old picture is never judged as new
    let mut hash = 0xcbf29ce484222325u64; let mut src: Vec<_> = std::fs::read_dir("crates/pal_props/src")?.flatten().map(|e| e.path()).filter(|p| p.file_name().is_some_and(|f| f.to_string_lossy().starts_with("clutter"))).collect(); src.sort(); for f in &src { for b in std::fs::read(f)? { hash = (hash ^ b as u64).wrapping_mul(0x100000001b3) } }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()); reg.save(&d.join("meshes.bin"))?; world_cache::save(&w, &reg, &d.join("world.bin"))?; std::fs::write(d.join("cams.txt"), cams)?; std::fs::write(d.join("lights.txt"), lights)?; let info = format!("{:08x} clutter sources, baked at unix {now}, {} meshes, {count} objects\n", hash as u32, reg.meshes.len()); std::fs::write(d.join("info.txt"), &info)?;
    let m = pal_textures::flatten(&pal_textures::generate_set()); let mut o: Vec<u8> = [m.size, m.layers, m.mips].iter().flat_map(|v| v.to_le_bytes()).collect(); o.extend((m.albedo.len() as u64).to_le_bytes()); o.extend(&m.albedo); o.extend(&m.nrm); std::fs::write(d.join("mats.bin"), o)?; print!("{info}"); Ok(())
}
