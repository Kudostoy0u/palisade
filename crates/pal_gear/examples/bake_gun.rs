//! Bakes and photographs weapon surfaces: `bake_gun ar_0 [--draft]` -> shots/pal_gear/<asset>_hero.png (right, left), _near.png (details, over the shoulder), _maps.png.
#[path = "../bake/guns.rs"]
mod guns;
use pal_bake::preview::*;
use pal_core::glam::*;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let draft = a.iter().any(|x| x == "--draft"); let dir = "shots/pal_gear"; let _ = std::fs::create_dir_all(dir);
    for n in a.iter().filter(|x| !x.starts_with("--")) {
        let Some(mut h) = guns::hero(n) else { eprintln!("no weapon {n}"); std::process::exit(1) }; for p in &h.parts { println!("  {} {} tris", p.name, p.mesh.tris()) } if draft { h = h.draft() }
        let b = h.bake(); println!("{n}: {}", b.stats); let (lo, hi) = b.mesh.bounds(); let c = (lo + hi) * 0.5; let e = hi - lo; let r = e.length() * 0.5;
        let v = |d: Vec3, at: Vec3, dist: f32, fov: f32, w: u32, h: u32, sun: Vec3| render(&b, &View { sun, ..View::new(at + d.normalize() * dist, at, fov, w, h) }); let (s, t) = (vec3(0.75, 0.62, -0.25), vec3(-0.6, 0.65, 0.3)); let far = if r > 1.0 { 14.0 } else { 7.0 }; let fov = |x: f32| (x / far).atan().to_degrees() * 2.0;
        if n.starts_with("glider") { // seen from below and behind as the player does, from the front, the hub, a line patch
            let mut o = pal_core::Image::new(1600, 1800); let m = vec3(0.0, 0.45, 0.0); o.blit(&v(vec3(0.35, -0.28, 1.0), m, far, fov(1.05), 1600, 900, t), 0, 0); o.blit(&v(vec3(-0.6, 0.55, 1.0), m, far, fov(1.05), 1600, 900, t), 0, 900); let _ = o.save_png(format!("{dir}/{n}_hero.png"));
            let mut o = pal_core::Image::new(1800, 1400); o.blit(&v(vec3(0.2, 0.05, 1.0), vec3(0.0, 0.15, 0.0), far, fov(0.34), 900, 700, t), 0, 0); o.blit(&v(vec3(0.3, -1.0, 0.5), vec3(0.62, 0.75, 0.1), far, fov(0.45), 900, 700, t), 900, 0); o.blit(&v(vec3(0.4, 0.8, 1.0), vec3(1.5, 0.6, 0.3), far, fov(0.45), 900, 700, t), 0, 700); o.blit(&v(vec3(0.5, -0.35, -1.0), m, far, fov(1.25), 900, 700, vec3(-0.5, 0.65, -0.4)), 900, 700); let _ = o.save_png(format!("{dir}/{n}_near.png"));
            let _ = row(&[half(&b.albedo[0]), half(&b.normal), half(&b.orm), half(&b.layout)]).save_png(format!("{dir}/{n}_maps.png")); continue }
        let side = fov((e.y * 0.56).max(e.z * 0.53 * 0.42)); let mut o = pal_core::Image::new(1600, 1344); o.blit(&v(Vec3::X, c, far, side, 1600, 672, s), 0, 0); o.blit(&v(vec3(-1.0, 0.16, -0.35), c, far, side, 1600, 672, vec3(-0.75, 0.62, -0.25)), 0, 672); let _ = o.save_png(format!("{dir}/{n}_hero.png"));
        let at = |k: f32, y: f32| vec3(0.0, lo.y + e.y * y, hi.z - e.z * k); let q = r * 0.42; let mut o = pal_core::Image::new(1800, 1400);
        o.blit(&v(vec3(1.0, 0.22, 0.25), at(0.40, 0.62), far, fov(q * 0.62), 900, 700, s), 0, 0); o.blit(&v(vec3(1.0, 0.25, 0.55), at(0.12, 0.6), far, fov(q * 0.62), 900, 700, s), 900, 0); o.blit(&v(vec3(1.0, 0.2, -0.45), at(0.82, 0.62), far, fov(q * 0.62), 900, 700, s), 0, 700); o.blit(&v(vec3(0.42, 0.36, 1.0), c, far, fov(r * 0.60), 900, 700, t), 900, 700); let _ = o.save_png(format!("{dir}/{n}_near.png"));
        let _ = row(&[half(&b.albedo[0]), half(&b.normal), half(&b.orm), half(&b.layout)]).save_png(format!("{dir}/{n}_maps.png"));
    }
}
