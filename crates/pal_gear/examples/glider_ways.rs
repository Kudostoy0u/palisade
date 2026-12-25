//! Colourings of a glider side by side, as a draft: `glider_ways NAME...` -> shots/pal_gear/gliders/NAME_ways.png, one column per colouring; from behind above,
//! from below, close from behind. The pack itself, all colourings in it, comes from `bake_glider`.
#[path = "../bake/gliders/mod.rs"] mod gliders;
use pal_bake::preview::*; use pal_core::glam::*;
fn main() {
    let dir = "shots/pal_gear/gliders"; let _ = std::fs::create_dir_all(dir);
    for n in std::env::args().skip(1) {
        let Some((h, _)) = gliders::hero(&format!("glider_{n}_0")) else { eprintln!("no glider {n}"); std::process::exit(1) }; let ways = h.ways; let b = h.draft().bake(); println!("{n}: {ways} colourings, {}", b.stats); let (w, r) = (900u32, 640u32); let mut o = pal_core::Image::new(w * ways, r * 3);
        for way in 0..ways { for (i, (d, at, k)) in [(vec3(0.12, 0.85, 1.0), vec3(0.0, 1.35, 0.0), 1.36f32), (vec3(0.20, -0.45, 1.0), vec3(0.0, 1.25, 0.0), 1.36), (vec3(0.2, 1.0, 0.9), vec3(0.95, 1.50, 0.1), 0.52)].into_iter().enumerate() {
            let far = 14.0f32; let v = View { sun: vec3(-0.6, 0.65, 0.3), way: way as usize, ..View::new(at + d.normalize() * far, at, (k / far).atan().to_degrees() * 2.0, w, r) }; o.blit(&render(&b, &v), way * w, i as u32 * r) } }
        let p = format!("{dir}/{n}_ways.png"); match o.save_png(&p) { Ok(()) => println!("{p}"), Err(e) => { eprintln!("{p}: {e}"); std::process::exit(1) } }
    }
}
