//! Menu gestures as contact sheets: `cargo run -p pal_character --release --example anim_menu -- [outfit=N] [fps=F] [views=front,right,left,back] [gesture ...]` -> shots/pal_character/menu_o<N>_<gesture>_<view>.png
//! One sheet per gesture and view, time left to right and down, in the framing of the main menu. The tool is a stand-in with the real sizes.
use pal_character::*;
use pal_core::{math::*, mesh::*, *};
use rayon::prelude::*;
fn flat(_: f32, _: f32) -> f32 { 0.0 }
fn tool() -> MeshData { let b = |x: f32, y: f32, z: f32, at: Vec3, c: [u8; 3]| bbox(vec3(x, y, z), 0.006, 1).at(at).paint(Mat::Flat, c); b(0.036, 0.84, 0.036, vec3(0.0, 0.145, 0.0), [170, 120, 70]).with(b(0.07, 0.10, 0.16, vec3(0.0, 0.44, 0.0), [214, 140, 40])).with(b(0.12, 0.13, 0.19, vec3(0.0, 0.432, 0.203), [240, 70, 50])).with(b(0.05, 0.03, 0.20, vec3(0.0, 0.41, -0.18), [165, 176, 182])).with(b(0.05, 0.09, 0.09, vec3(0.0, 0.36, -0.32), [165, 176, 182])) }
fn skin(m: &MeshData, pal: &[Mat4]) -> MeshData { let mut o = m.clone(); for (v, s) in o.verts.iter_mut().zip(&m.skin) { let mut p = Vec3::ZERO; let mut n = Vec3::ZERO; for k in 0..4 { let w = s.weights[k] as f32 / 255.0; if w > 0.0 { let j = pal[s.joints[k] as usize]; p += j.transform_point3(v.p()) * w; n += j.transform_vector3(v.n()) * w; } } v.pos = p.into(); v.set_n(n); } o.skin.clear(); o }
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect(); let val = |k: &str| args.iter().find_map(|a| a.strip_prefix(k).map(|s| s.to_string())); let fps: f32 = val("fps=").and_then(|s| s.parse().ok()).unwrap_or(4.0); let want: Vec<&String> = args.iter().filter(|a| !a.contains('=')).collect();
    let views: Vec<(&str, f32, f32)> = [("front", 0.0, 0.05), ("right", -1.5708, 0.05), ("left", 1.5708, 0.05), ("back", 3.1416, 0.10)].into_iter().filter(|v| val("views=").is_none_or(|s| s.split(',').any(|x| x == v.0))).collect();
    for o in val("outfit=").unwrap_or("0".into()).split(',').filter_map(|s| s.parse::<usize>().ok()) { let body = build(o).finish(&LOD_TRIS).swap_remove(0);
        for g in MenuGesture::ALL { if !want.is_empty() && !want.iter().any(|w| w.as_str() == g.name()) { continue }
            let mut a = Animator::new(); a.set_item(Some(ItemKind::Pickaxe)); a.set_menu(true); let i = AnimInput { grounded: true, hold: Hold::Pickaxe, aim_pitch: 0.04, yaw: 0.9, action_t: 1.0, ..Default::default() }; for _ in 0..90 { a.update(&i, 1.0 / 60.0, 0, &flat) } a.menu_play(g);
            let every = (60.0 / fps).round().max(1.0) as usize; let mut f = vec![]; for n in 0..(g.seconds() * 60.0) as usize + 8 { a.update(&i, 1.0 / 60.0, 0, &flat); if n % every == 0 { f.push(vec![skin(&body, &a.palette), tool().transform(a.weapon_xform())]) } }
            for (name, yaw, pitch) in &views { let (w, h) = (300u32, 400u32); let per = 8usize.min(f.len()); let mut sheet = Image::new(w * per as u32, h * f.len().div_ceil(per) as u32); let tg = vec3(0.08, 0.95, 0.0); let d = look_dir(*yaw, *pitch);
                let ims: Vec<Image> = f.par_iter().map(|m| pal_preview::render(m, &pal_preview::Shot { eye: tg + d * 4.7, target: tg, fov_deg: 27.0, size: (w, h), ground: true, transparent: false })).collect(); for (n, im) in ims.iter().enumerate() { sheet.blit(im, (n % per) as u32 * w, (n / per) as u32 * h) }
                let p = format!("shots/pal_character/menu_o{o}_{}_{name}.png", g.name()); if let Err(e) = sheet.save_png(&p) { eprintln!("{p}: {e}") } else { println!("{p}") } } } }
}
