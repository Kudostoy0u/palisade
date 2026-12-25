//! Bakes outfits of the wardrobe: `cargo run --release -p pal_bake --features character --example bake_ward -- [outfit_clinker] [--draft]`; no name = all.
//! A baker of its own: `examples/bake.rs` is part of the key of every pack, so a new outfit there would bake all the others again.
//! Pack and pictures in shots/hero/.
#[cfg(feature = "character")] #[path = "../bake/clinker.rs"] mod clinker;
#[cfg(feature = "character")] use pal_bake::{noise::{fbm3, noise3}, preview::*, *};
#[cfg(feature = "character")] use pal_core::{glam::*, math::{lerp, saturate, smoothstep, worley2}, mesh::*, Image, Mat};

#[cfg(not(feature = "character"))] fn main() { eprintln!("bake_ward needs --features character"); std::process::exit(2) }

/// The lit picture plus what glows, added the way mesh.metal does it.
#[cfg(feature = "character")]
fn glowing(b: &Baked, v: &View) -> Image {
    let mut im = render(b, v); let bvh = TriBvh::new(&b.mesh); let f = (v.at - v.eye).normalize_or(Vec3::NEG_Z); let rt = f.cross(Vec3::Y).normalize_or(Vec3::X); let up = rt.cross(f); let k = (v.fov.to_radians() * 0.5).tan(); let al = &b.albedo[0];
    for (i, px) in im.px.iter_mut().enumerate() { let (x, y) = (i as u32 % v.w, i as u32 / v.w); let q = vec2((x as f32 + 0.5) / v.w as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / v.h as f32 * 2.0); let d = (f + rt * q.x * k * v.w as f32 / v.h as f32 + up * q.y * k).normalize();
        let Some((t, tr)) = bvh.hit_tri(v.eye, d, 20.0) else { continue }; let c: [Vertex; 3] = std::array::from_fn(|j| b.mesh.verts[b.mesh.idx[tr as usize * 3 + j] as usize]); if c.iter().all(|v| v.emis == 0) { continue }
        let p = v.eye + d * t; let (e1, e2) = (c[1].p() - c[0].p(), c[2].p() - c[0].p()); let g = e1.cross(e2); let l = g.length_squared().max(1e-20); let (a, z) = ((p - c[0].p()).cross(e2).dot(g) / l, e1.cross(p - c[0].p()).dot(g) / l); let w = [1.0 - a - z, a, z];
        let (mut uv, mut col, mut em) = (Vec2::ZERO, Vec3::ZERO, 0.0); for j in 0..3 { uv += Vec2::from(c[j].uv) * w[j]; col += vec3(c[j].col[0] as f32, c[j].col[1] as f32, c[j].col[2] as f32) / 255.0 * w[j]; em += c[j].emis as f32 / 255.0 * w[j] }
        let q = al.px[((uv.y * al.h as f32) as u32).min(al.h - 1) as usize * al.w as usize + ((uv.x * al.w as f32) as u32).min(al.w - 1) as usize]; let tex = (vec3(q[0] as f32, q[1] as f32, q[2] as f32) / 255.0).powf(2.2); let e = col.powf(2.2) * em * 8.0 * tex.lerp(Vec3::ONE, 0.5);
        let e = e * (e * 0.35 + 1.0) / (e * 0.55 + 1.0); let was = (vec3(px[0] as f32, px[1] as f32, px[2] as f32) / 255.0).powf(2.2) * col.powf(2.2); /* the texture is white, the colour is the vertex's */ let o = (was + e).powf(1.0 / 2.2) * 255.0; *px = [o.x.min(255.0) as u8, o.y.min(255.0) as u8, o.z.min(255.0) as u8, 255] }
    im
}
#[cfg(feature = "character")]
fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect(); let names: Vec<&str> = a.iter().map(|s| s.as_str()).filter(|x| !x.starts_with("--")).collect(); let dir = "shots/hero"; if let Err(e) = std::fs::create_dir_all(dir) { eprintln!("{dir}: {e}"); std::process::exit(1) }
    for n in if names.is_empty() { vec!["outfit_clinker"] } else { names } {
        let title = match n { "outfit_clinker" => "Clinker", _ => { eprintln!("no outfit {n}"); std::process::exit(1) } };
        let Some(slot) = pal_character::OUTFIT_NAMES.iter().position(|x| *x == title) else { eprintln!("{title} has no slot in ward_table.rs"); std::process::exit(1) };
        let mut h = clinker::hero(&format!("outfit/{slot}")); for p in &h.parts { println!("  {} {} tris", p.name, p.mesh.tris()) } if a.iter().any(|x| x == "--draft") { h = h.draft() }
        let mut b = h.bake(); println!("{n} as outfit/{slot}: {}", b.stats); let j = seam_jump(&b); println!("    light jump at chart borders: median {:.1}, 95% {:.1}, worst {:.1} degrees at {:.3}", j.0, j.1, j.2, j.3);
        let (sun, back, lee) = (vec3(0.5, 0.62, -0.6), vec3(-0.5, 0.62, 0.6), Vec3::ZERO); let (f, bk) = (vec3(0.45, 0.12, -1.0), vec3(-0.35, 0.15, 1.0)); let mid = vec3(0.0, 0.95, 0.0);
        let v = |d: Vec3, at: Vec3, dist: f32, fov: f32, sun: Vec3| View { sun, ..View::new(at + d.normalize() * dist, at, fov, 720, 960) }; let save = |im: Image, what: &str| if let Err(e) = im.save_png(format!("{dir}/{n}_{what}.png")) { eprintln!("{what}: {e}"); std::process::exit(1) };
        let face = v(vec3(0.25, 0.05, -1.0), vec3(0.0, 1.66, 0.0), 0.75, 32.0, sun); let pale = glowing(&b, &face); let lost = clinker::relight(&mut b); println!("    fire: {lost} vertices without their colour"); if lost > 0 { std::process::exit(1) }
        save(row(&[pale, glowing(&b, &face)]), "fire"); save(row(&[glowing(&b, &v(f, mid, 3.1, 40.0, sun)), glowing(&b, &v(bk, mid, 3.1, 40.0, back)), glowing(&b, &v(f, mid, 3.1, 40.0, lee))]), "hero");
        save(row(&[glowing(&b, &v(f, vec3(0.0, 1.40, 0.0), 1.25, 40.0, sun)), glowing(&b, &v(bk, vec3(0.0, 1.42, 0.0), 1.25, 40.0, back)), glowing(&b, &v(f, vec3(0.0, 0.50, 0.0), 1.3, 44.0, sun))]), "near"); save(row(&[half(&b.albedo[0]), half(&b.normal), half(&b.orm), half(&b.layout)]), "maps");
        let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".."); let file = format!("{dir}/{}", key::file_name(n, key::key(&crates, n))); match b.pack(11.0, vec![]).save(std::path::Path::new(&file)) { Ok(()) => println!("wrote {file}"), Err(e) => { eprintln!("{file}: {e}"); std::process::exit(1) } }
    }
}
