//! Cold build vs cached load, using the real entry points. timing [cache dir, default target/tex_cache] [--cold = stop after the cold build].
use std::time::Instant;
fn mb(t: &pal_core::material::MaterialTextures) -> f32 { (t.albedo.len() + t.nrm.len()) as f32 / 1048576.0 }
fn main() {
    let d = std::env::args().nth(1).unwrap_or("target/tex_cache".into()); let d = std::path::Path::new(&d); let _ = std::fs::remove_file(pal_textures::cache_path(d));
    let t = Instant::now(); let a = pal_textures::build_material_set(d); println!("cold  {:.2} s", t.elapsed().as_secs_f32());
    if std::env::args().any(|a| a == "--cold") { return } // one build only: use this one to read peak memory
    println!("hi    {} layers at {} / {} mips, {:.1} MB\nbase  {} layers at {} / {} mips, {:.1} MB\ntotal {:.1} MB", a.hi.layers, a.hi.size, a.hi.mips, mb(&a.hi), a.base.layers, a.base.size, a.base.mips, mb(&a.base), mb(&a.hi) + mb(&a.base));
    let t = Instant::now(); let b = pal_textures::build_material_set(d); println!("cache {:.3} s, identical: {}", t.elapsed().as_secs_f32(), a.hi.albedo == b.hi.albedo && a.hi.nrm == b.hi.nrm && a.base.albedo == b.base.albedo && a.base.nrm == b.base.nrm && a.slot == b.slot);
    let t = Instant::now(); let u = pal_textures::build_materials(d); println!("uniform 1024 array from cache {:.3} s, {} layers, {:.1} MB", t.elapsed().as_secs_f32(), u.layers, mb(&u));
    let t = Instant::now(); let c = pal_textures::generate_set(); println!("regen {:.2} s, deterministic: {}", t.elapsed().as_secs_f32(), a.hi.albedo == c.hi.albedo && a.hi.nrm == c.hi.nrm && a.base.albedo == c.base.albedo && a.base.nrm == c.base.nrm);
}
