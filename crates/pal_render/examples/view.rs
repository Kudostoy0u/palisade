//! Any baked scene through the real renderer: how a department looks at its own assets in game light without building its crate here.
//! `cargo run --release -p pal_render --example view -- <scene folder> <output folder> [WxH] [scale] [name filter...]`
//! Folder: meshes.bin (MeshRegistry::save), world.bin (world_cache::save), mats.bin (see bake.rs), info.txt (build time + source hash: first word goes into
//! the file names), cams.txt (`name ex ey ez tx ty tz fov_degrees` per line), optional lights.txt (`x y z radius r g b` per line).
//! Default 1600x1000 at scale 1.0; every view is also written at 0.67, the game's default. Baker to copy: crates/pal_props/examples/kit_engine.rs
#[cfg(not(target_os = "macos"))] fn main() {}
#[cfg(target_os = "macos")] fn main() { if let Err(e) = imp::run() { eprintln!("view: {e}"); std::process::exit(1) } }
#[cfg(target_os = "macos")] #[path = "../../pal_app/src/world_cache.rs"] #[allow(dead_code)] mod world_cache;
#[cfg(target_os = "macos")] #[allow(dead_code)] mod paths { pub fn write_atomic(p: &std::path::Path, d: &[u8]) -> std::io::Result<()> { std::fs::write(p, d) } } // world_cache.rs expects it at the crate root
#[cfg(target_os = "macos")]
mod imp {
use pal_core::{math::*, scene::*, *};
use pal_render::*;
use std::{path::Path, sync::Arc};
fn materials(p: &Path) -> Option<pal_core::material::MaterialTextures> { let b = std::fs::read(p).ok()?; let u = |i: usize| b.get(i..i + 4).and_then(|s| s.try_into().ok()).map(u32::from_le_bytes); let n = u64::from_le_bytes(b.get(12..20)?.try_into().ok()?) as usize; let e = 20usize.checked_add(n)?; Some(pal_core::material::MaterialTextures { size: u(0)?, layers: u(4)?, mips: u(8)?, albedo: b.get(20..e)?.to_vec(), nrm: b.get(e..)?.to_vec() }) }
fn text(p: &Path) -> Result<String, String> { std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display())) }
fn nums<'a>(w: impl Iterator<Item = &'a str>, n: usize, line: &str) -> Result<Vec<f32>, String> { let v: Vec<f32> = w.filter_map(|s| s.parse().ok()).filter(|v: &f32| v.is_finite()).collect(); if v.len() == n { Ok(v) } else { Err(format!("expected {n} numbers in `{line}`")) } }
/// Starting values for staged light, for looking at them: `PAL_LIGHT=evening|sunset|night`. Anything else: the day of a match.
fn staged() -> Option<SceneLight> {
    let day = SceneLight::day();
    match std::env::var("PAL_LIGHT").as_deref() {
        Ok("evening") => Some(SceneLight {
            sun: vec3(1.0, 0.70, 0.40) * 2.55, sky: vec3(0.55, 0.60, 0.74) * 1.10, ground: vec3(0.42, 0.34, 0.24) * 0.95,
            zenith: vec3(0.045, 0.17, 0.52), middle: vec3(0.24, 0.42, 0.72), horizon: vec3(0.86, 0.70, 0.52), glow: vec3(1.4, 0.72, 0.30),
            haze: vec3(0.72, 0.62, 0.54), haze_sun: vec3(1.10, 0.72, 0.40), haze_density: 0.0011, ..day
        }.at_height(15.0)),
        Ok("sunset") => Some(SceneLight {
            sun: vec3(1.0, 0.50, 0.20) * 2.30, sky: vec3(0.62, 0.56, 0.62) * 0.82, ground: vec3(0.40, 0.27, 0.20) * 0.75,
            zenith: vec3(0.045, 0.13, 0.36), middle: vec3(0.42, 0.40, 0.46), horizon: vec3(1.05, 0.52, 0.26), glow: vec3(1.8, 0.62, 0.18),
            haze: vec3(0.74, 0.46, 0.36), haze_sun: vec3(1.25, 0.60, 0.26), haze_density: 0.0015, ..day
        }.at_height(6.5)),
        Ok("night") => Some(SceneLight {
            sun: vec3(0.55, 0.72, 1.0) * 0.16, sky: vec3(0.30, 0.45, 0.85) * 0.10, ground: vec3(0.25, 0.32, 0.45) * 0.05,
            zenith: vec3(0.003, 0.008, 0.028), middle: vec3(0.008, 0.020, 0.055), horizon: vec3(0.022, 0.045, 0.090), glow: vec3(0.05, 0.08, 0.14),
            haze: vec3(0.020, 0.040, 0.078), haze_sun: vec3(0.030, 0.052, 0.092), haze_density: 0.0011, exposure: 1.3, ..day
        }.at_height(38.0)),
        _ => None,
    }
}
pub fn run() -> Result<(), String> {
    let a: Vec<String> = std::env::args().skip(1).collect(); let (Some(src), Some(out)) = (a.first(), a.get(1)) else { return Err("usage: view <scene folder> <output folder> [WxH] [scale] [name filter...]".into()) }; let (d, out) = (Path::new(src), Path::new(out));
    let (mut size, mut scale, mut only) = ((1600u32, 1000u32), 1.0f32, vec![]); for s in &a[2..] { if let Some((w, h)) = s.split_once('x').and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))) { size = (w, h) } else if let Ok(v) = s.parse::<f32>() { scale = v } else { only.push(s.as_str()) } }
    if !(64..=4096).contains(&size.0) || !(64..=4096).contains(&size.1) || !(0.3..=1.0).contains(&scale) { return Err("size must be 64..4096 and scale 0.3..1".into()) }
    let bad = |f: &str| format!("{}: missing or damaged, bake it on the build box first", d.join(f).display()); let info = text(&d.join("info.txt"))?; let tag: String = info.split_whitespace().next().ok_or("info.txt is empty")?.chars().filter(|c| c.is_ascii_alphanumeric()).take(12).collect(); println!("scene {info}");
    let mut cams = vec![]; for l in text(&d.join("cams.txt"))?.lines().filter(|l| !l.trim().is_empty()) { let mut w = l.split_whitespace(); let name = w.next().unwrap_or("view").to_string(); let v = nums(w, 7, l)?; let (e, t) = (vec3(v[0], v[1], v[2]), vec3(v[3], v[4], v[5])); let (y, p) = dir_to_yaw_pitch((t - e).normalize_or(Vec3::NEG_Z)); if only.is_empty() || only.iter().any(|o| name.contains(o)) { cams.push((name, Camera { pos: e, rot: look_rot(y, p), fov_y: v[6].to_radians(), near: 0.08 })) } }
    let mut lights = vec![]; if d.join("lights.txt").exists() { for l in text(&d.join("lights.txt"))?.lines().filter(|l| !l.trim().is_empty()) { let v = nums(l.split_whitespace(), 7, l)?; lights.push(PointLight { pos: vec3(v[0], v[1], v[2]), radius: v[3], color: vec3(v[4], v[5], v[6]) }) } }
    let reg = MeshRegistry::load(&d.join("meshes.bin")).ok_or_else(|| bad("meshes.bin"))?; let w = Arc::new(super::world_cache::load(&d.join("world.bin"), &reg).ok_or_else(|| bad("world.bin"))?); let mats = materials(&d.join("mats.bin")).ok_or_else(|| bad("mats.bin"))?; std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    let one = Image::new(8, 8); let mut r = Renderer::new(&RenderInit { reg: &reg, materials: &mats, fx_atlas: &one, font: (8, 8, &[0u8; 64]), icons: &one, items: &one })?; r.set_world(w.clone()); println!("{} meshes, {} objects, {} views", reg.meshes.len(), w.objects.len(), cams.len());
    std::fs::write(out.join(format!("view_{tag}.txt")), &info).map_err(|e| e.to_string())?; let mut scales = vec![scale]; if (scale - 0.67).abs() > 0.005 { scales.push(0.67) }
    for (name, c) in cams { let mut l = lights.clone(); l.sort_by(|a, b| a.pos.distance_squared(c.pos).total_cmp(&b.pos.distance_squared(c.pos))); l.truncate(16); let s = FrameScene { cam: c, time: 20.0, dt: 1.0 / 60.0, cut: true, lights: l, light: staged(), ..Default::default() };
        for k in &scales { r.settings().scale = *k; let im = r.capture(&s, size.0, size.1); if let Some(e) = r.last_error.take() { return Err(format!("{name}: {e}")) } let f = out.join(format!("{name}_{tag}_{:.0}.png", k * 100.0)); im.save_png(&f).map_err(|e| format!("{}: {e}", f.display()))?; let st = r.stats(); println!("{name} @{k:.2}: {} draws, {:.2} M tris, gpu {:.1} ms", st.draws, st.tris as f64 / 1e6, st.gpu_ms) } }
    Ok(())
}
}
