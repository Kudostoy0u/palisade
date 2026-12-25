//! Quick, unbaked pictures of the back pieces on a figure: `back_view [NAME ...] [--outfit N]`, no name = all.
//! The figure is Datum without his own cape and poles (`outfit/0/seated`): a plain back.
//! shots/pal_gear/backs/outlines.png: every piece as a black shape: alone from behind, three quarters and the side; then on the figure, the same three standing, crouched and sprinting from the side.
//! shots/pal_gear/backs/NAME_view.png: on the figure and alone, close, then six moments of its movement.
use pal_character::*;
use pal_core::{skeleton::J, *};
use pal_gear::backs::{self, Back, Carry};
use pal_preview::*;
fn skinned(m: &MeshData, pal: &[Mat4]) -> MeshData { let mut o = m.clone(); for (v, s) in o.verts.iter_mut().zip(&m.skin) { let (mut p, mut n) = (Vec3::ZERO, Vec3::ZERO); for k in 0..4 { let w = s.weights[k] as f32 / 255.0; if w > 0.0 { let b = pal[s.joints[k] as usize]; p += b.transform_point3(v.p()) * w; n += b.transform_vector3(v.n()) * w } } v.pos = p.into(); v.set_n(n) } o.skin.clear(); o }
fn posed(b: &Back, p: &[MeshData], c: &Carry) -> MeshData { let mut o = MeshData::new(); for (i, m) in p.iter().enumerate() { o.append(&m.clone().transform(b.at(i, c))); } o }
fn black(m: &MeshData) -> MeshData { m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }) }
/// The figure in one of three attitudes and the place of its back piece (`PACK_OFFSET` in pal_app's scene.rs).
fn figure(outfit: &MeshData, mode: usize) -> (MeshData, Mat4) { let mut an = Animator::new(); let i = match mode { 0 => AnimInput { grounded: true, ..Default::default() }, 1 => AnimInput { grounded: true, crouch: true, ..Default::default() }, _ => AnimInput { grounded: true, sprint: true, vel_local: vec3(0.0, 0.0, 6.5), ..Default::default() } }; for _ in 0..130 { an.update(&i, 1.0 / 60.0, 0, &|_, _| 0.0) } (skinned(outfit, &an.palette), an.joints[J::Chest as usize] * Mat4::from_translation(vec3(0.0, 0.05, 0.14))) }
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let outfit = a.iter().position(|x| x == "--outfit").and_then(|i| a.get(i + 1)).cloned().unwrap_or("0/seated".into()); let dir = "shots/pal_gear/backs"; let _ = std::fs::create_dir_all(dir); let mut reg = MeshRegistry::new(); pal_character::register(&mut reg); let body = reg.get(&format!("outfit/{outfit}")).map(|id| reg.asset(id).lods[0].clone()).unwrap_or_default();
    let named: Vec<&&Back> = backs::ALL.iter().filter(|b| a.iter().any(|n| n == b.name)).collect(); let all: Vec<&&Back> = if named.is_empty() { backs::ALL.iter().collect() } else { named }; let poses = [figure(&body, 0), figure(&body, 1), figure(&body, 2)];
    let from = |at: Vec3, d: Vec3, half: f32, size: (u32, u32), ground: bool| { let k = 9.0f32; Shot { eye: at + d.normalize() * k, target: at, fov_deg: (half / k).atan().to_degrees() * 2.0, size, ground, transparent: false } }; let (behind, quarter, beside) = (Vec3::Z, vec3(0.75, 0.12, 0.8), Vec3::X); let (w, h) = (330u32, 460u32); let mut sheet = Image::new(w * 8, h * all.len() as u32);
    for (r, b) in all.iter().enumerate() {
        let pieces: Vec<MeshData> = b.pieces.iter().filter_map(|p| backs::lods(p).map(|l| l[0].0.clone())).collect(); println!("{}: {} triangles, pieces {:?}", b.name, pieces.iter().map(|p| p.tris()).sum::<usize>(), pieces.iter().map(|p| p.tris()).collect::<Vec<_>>()); let rest = posed(b, &pieces, &Carry::REST);
        for (i, (mode, d)) in [(3, behind), (3, quarter), (3, beside), (0, behind), (0, quarter), (0, beside), (1, beside), (2, beside)].into_iter().enumerate() { let mut im = if mode == 3 { render(&[black(&rest)], &from(vec3(0.0, 0.0, 0.08), d, 0.46, (w, h), false)) } else { let (f, x) = &poses[mode]; render(&[black(f), black(&rest.clone().transform(*x))], &from(vec3(0.0, 0.98, 0.0), d, 1.02, (w, h), false)) }; for p in im.px.iter_mut() { *p = if p[0] < 90 && p[2] < 90 { [20, 20, 20, 255] } else { [255, 255, 255, 255] } } sheet.blit(&im, i as u32 * w, r as u32 * h) }
        // on the figure from behind and three quarters; alone from four sides; six moments: standing, 2.1 s, 2.4 s, 4 s, walking, sprinting
        let (f, x) = &poses[0]; let mut o = Image::new(2400, 2300); for (i, d) in [behind, quarter, beside].into_iter().enumerate() { o.blit(&render(&[f.clone(), rest.clone().transform(*x)], &from(vec3(0.0, 1.22, 0.05), d, 0.62, (800, 800), false)), i as u32 * 800, 0) }
        let (c, big) = if b.name == "boxkite" { (vec3(-0.02, 0.0, 0.08), 0.42f32) } else if b.name == "platecam" { (vec3(0.0, -0.09, 0.08), 0.42) } else { (vec3(-0.01, -0.06, 0.08), 0.33) }; for (i, d) in [vec3(0.35, 0.35, 1.0), vec3(-0.9, 0.35, 0.8), vec3(0.2, 1.0, 0.7)].into_iter().enumerate() { o.blit(&render(&[rest.clone()], &from(c, d, big, (800, 900), false)), i as u32 * 800, 800) }
        for (i, q) in [Carry { still: 1.0, ..Carry::REST }, Carry { still: 2.1, time: 0.2, ..Carry::REST }, Carry { still: 2.45, time: 0.9, ..Carry::REST }, Carry { still: 4.0, time: 2.2, ..Carry::REST }, Carry { speed: 0.5, time: 0.35, up: vec3(0.0, 1.0, 0.15), ..Carry::REST }, Carry { speed: 1.0, time: 0.52, up: vec3(0.05, 1.0, 0.35), ..Carry::REST }].into_iter().enumerate() { o.blit(&render(&[posed(b, &pieces, &q)], &from(c, vec3(0.45, 0.2, 1.0), big, (400, 600), false)), i as u32 * 400, 1700) }
        let p = format!("{dir}/{}_view.png", b.name); if let Err(e) = o.save_png(&p) { eprintln!("{p}: {e}") } else { println!("{p}") }
    }
    let p = format!("{dir}/outlines.png"); match sheet.save_png(&p) { Ok(()) => println!("{p}"), Err(e) => { eprintln!("{p}: {e}"); std::process::exit(1) } }
}
