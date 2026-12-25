//! Bakes and photographs the gliders: `bake_glider NAME... [--draft]`; no name = all. Pack in shots/hero/, pictures in shots/pal_gear/gliders/NAME_baked.png and
//! NAME_near.png, NAME_maps.png.
#[path = "../bake/gliders/mod.rs"] mod gliders;
use pal_bake::preview::*; use pal_core::glam::*; use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let draft = a.iter().any(|x| x == "--draft"); let mut names: Vec<String> = a.into_iter().filter(|x| !x.starts_with("--")).collect(); if names.is_empty() { names = gliders::all().iter().map(|r| r.glider.name.to_string()).collect() }
    let dir = "shots/pal_gear/gliders"; for d in [dir, "shots/hero"] { let _ = std::fs::create_dir_all(d); }
    for n in names {
        let asset = format!("glider_{n}_0"); let Some((mut h, g)) = gliders::hero(&asset) else { eprintln!("no glider {n}"); std::process::exit(1) }; if draft { h = h.draft() }
        let b = h.bake(); println!("{n}: {}", b.stats); println!("{n}: {} faces the wrong way", pal_bake::flipped(&b.mesh));
        // seen from the glider's own space: the figure hangs below, the camera stands behind and above
        let shot = |dir: Vec3, at: Vec3, half_h: f32, sun: Vec3, size: (u32, u32)| { let far = 14.0f32; render(&b, &View { sun, ..View::new(at + dir.normalize() * far, at, (half_h / far).atan().to_degrees() * 2.0, size.0, size.1) }) };
        let v = |x: f32, y: f32, z: f32| vec3(x, y, z); let t = v(-0.6, 0.65, 0.3); let c = v(0.0, 1.0, 0.0); let mut o = pal_core::Image::new(1500, 2700);
        for (i, d) in [v(0.25, 0.60, 1.0), v(0.20, -0.40, 1.0), v(1.0, 0.30, 0.55)].into_iter().enumerate() { o.blit(&shot(d, c, 1.22, t, (1500, 900)), 0, i as u32 * 900) } let p = format!("{dir}/{n}_baked.png"); if let Err(e) = o.save_png(&p) { eprintln!("{p}: {e}") } else { println!("{p}") }
        let mut o = pal_core::Image::new(1800, 1400); for (i, (d, at, k)) in [(v(0.2, 1.0, 0.9), v(-1.05, 1.45, 0.2), 0.42), (v(0.2, 1.0, 0.9), v(1.05, 1.45, 0.2), 0.42), (v(0.2, 0.7, 1.0), v(0.0, 1.55, 0.2), 0.42), (v(0.3, 0.4, 1.0), v(0.0, 0.10, 0.0), 0.30)].into_iter().enumerate() { let i = i as u32; o.blit(&shot(d, at, k, t, (900, 700)), i % 2 * 900, i / 2 * 700) } let _ = o.save_png(format!("{dir}/{n}_near.png"));
        let _ = row(&[half(&b.albedo[0]), half(&b.normal), half(&b.orm), half(&b.layout)]).save_png(format!("{dir}/{n}_maps.png"));
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join(".."); let f = format!("shots/hero/{}", pal_bake::key::file_name(&asset, pal_bake::key::key(&crates, &asset))); let mut far = pal_gear::tk::part_lods(&g.asm().done(1.2, 0.35, false)).split_off(1); if let Some(l) = far.last_mut() { l.1 = pal_gear::gliders::FAR } println!("{n}: far {:?}", far.iter().map(|l| (l.0.tris(), l.1)).collect::<Vec<_>>()); match b.pack(pal_gear::gliders::NEAR, far).save(Path::new(&f)) { Ok(()) => println!("wrote {f}"), Err(e) => { eprintln!("{f}: {e}"); std::process::exit(1) } }
    }
}
