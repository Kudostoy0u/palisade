//! Bakes and photographs the back pieces: `bake_back NAME... [--draft]`; no name = all. Pack in shots/hero/, pictures in shots/pal_gear/backs/NAME_baked.png
//! (four sides, two close, one with the moving piece displaced) and NAME_maps.png.
#[path = "../bake/backs/mod.rs"] mod backs;
use pal_bake::preview::*; use pal_core::glam::*; use pal_gear::backs::Carry; use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let draft = a.iter().any(|x| x == "--draft"); let mut names: Vec<String> = a.into_iter().filter(|x| !x.starts_with("--")).collect(); if names.is_empty() { names = backs::all().iter().map(|r| r.back.name.to_string()).collect() }
    let dir = "shots/pal_gear/backs"; for d in [dir, "shots/hero"] { let _ = std::fs::create_dir_all(d); }
    for n in names {
        let asset = format!("back_{n}_0"); let Some((mut h, back)) = backs::hero(&asset) else { eprintln!("no back piece {n}"); std::process::exit(1) }; if draft { h = h.draft() }
        let mut b = h.bake(); println!("{n}: {}", b.stats); println!("{n}: {} faces the wrong way", pal_bake::flipped(&b.mesh)); let sun = vec3(-0.5, 0.75, 0.6); let c = if n == "boxkite" { vec3(-0.02, -0.01, 0.08) } else { vec3(-0.01, -0.09, 0.08) }; let big = if n == "boxkite" { 0.42f32 } else if n == "platecam" { 0.41 } else { 0.31 };
        let shot = |b: &pal_bake::Baked, d: Vec3, at: Vec3, half: f32, size: (u32, u32)| { let far = 6.0f32; render(b, &View { sun, ..View::new(at + d.normalize() * far, at, (half / far).atan().to_degrees() * 2.0, size.0, size.1) }) };
        let mut o = pal_core::Image::new(2400, 2300); for (i, (d, at, k)) in [(vec3(0.15, 0.15, 1.0), c, big), (vec3(0.9, 0.35, 0.8), c, big), (vec3(-0.9, 0.35, 0.8), c, big), (vec3(0.3, 0.3, 1.0), vec3(0.0, -0.07, 0.14), 0.13), (vec3(0.3, 0.8, 1.0), vec3(0.0, 0.10, 0.08), 0.15)].into_iter().enumerate() { let (x, y, w, hh) = if i < 3 { (i as u32 * 800, 0, 800, 1100) } else { ((i as u32 - 3) * 800, 1100, 800, 1200) }; o.blit(&shot(&b, d, at, k, (w, hh)), x, y) }
        // the moving piece as he stands for a while (bird) or runs (all others)
        let q = back.at(1, &if n == "birdbox" { Carry { still: 4.0, time: 2.2, ..Carry::REST } } else { Carry { speed: 1.0, time: 0.52, up: vec3(0.05, 1.0, 0.35), ..Carry::REST } }); let rest = b.mesh.clone(); if let Some((_, m)) = b.also.iter().find(|(n, _)| n == back.pieces[1]) { let moving: std::collections::HashSet<[u32; 3]> = m.verts.iter().map(|v| v.pos.map(f32::to_bits)).collect(); for v in &mut b.mesh.verts { if moving.contains(&v.pos.map(f32::to_bits)) { v.pos = q.transform_point3(v.p()).into(); v.set_n(q.transform_vector3(v.n())) } } }
        o.blit(&shot(&b, vec3(0.5, 0.35, 1.0), vec3(0.0, -0.07, 0.14), 0.16, (800, 1200)), 1600, 1100); b.mesh = rest;
        let p = format!("{dir}/{n}_baked.png"); if let Err(e) = o.save_png(&p) { eprintln!("{p}: {e}") } else { println!("{p}") } let _ = row(&[half(&b.albedo[0]), half(&b.normal), half(&b.orm), half(&b.layout)]).save_png(format!("{dir}/{n}_maps.png"));
        if draft { continue } let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join(".."); let f = format!("shots/hero/{}", pal_bake::key::file_name(&asset, pal_bake::key::key(&crates, &asset))); match b.pack(pal_gear::backs::NEAR, vec![]).save(Path::new(&f)) { Ok(()) => println!("wrote {f}"), Err(e) => { eprintln!("{f}: {e}"); std::process::exit(1) } }
    }
}
