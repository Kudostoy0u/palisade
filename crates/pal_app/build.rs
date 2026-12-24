//! Hashes the sources of every content-generating crate so the on-disk asset cache invalidates itself when (and only when)
//! the code that produced it changes. One key per asset group keeps regeneration small.
use std::path::{Path, PathBuf};

/// Which hero packs exist and what they are made from; shared with the baker.
#[path = "../pal_bake/src/key.rs"] #[allow(dead_code)] mod key;

fn walk(p: &Path, out: &mut Vec<PathBuf>) {
    if p.is_dir() {
        let mut v: Vec<_> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect();
        v.sort();
        for c in v { walk(&c, out) }
    } else if p.extension().is_some_and(|e| e == "rs") { out.push(p.into()) }
}
/// A part is a file, a directory, or a file-name prefix such as `pal_props/src/kit` (kit.rs, kit_geo.rs, kit/...).
fn expand(root: &Path, part: &str) -> Vec<PathBuf> {
    let p = root.join(part);
    if p.exists() && p.extension().is_some() || p.is_dir() && !part.starts_with("pal_props/src/") { return vec![p] }
    let (dir, stem) = (p.parent().unwrap().to_path_buf(), p.file_name().unwrap().to_string_lossy().into_owned());
    let mut v: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|q| q.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&stem))).collect();
    v.sort(); v
}
fn hash(root: &Path, parts: &[&str]) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for part in parts {
        let mut files = vec![];
        for p in expand(root, part) { walk(&p, &mut files) }
        for f in files {
            for b in std::fs::read(&f).unwrap_or_default() { h ^= b as u64; h = h.wrapping_mul(0x100000001b3) }
        }
    }
    h
}
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../pal_props/src");
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("..");
    const CORE: [&str; 5] = ["pal_core/src/mesh.rs", "pal_core/src/asset.rs", "pal_core/src/math.rs", "pal_core/src/material.rs", "pal_core/src/skeleton.rs"];
    let groups: [(&str, &[&str]); 11] = [
        ("GEAR", &["pal_gear/src"]), ("NATURE", &["pal_props/src/nature"]), ("KIT", &["pal_props/src/kit"]),
        ("CLUTTER", &["pal_props/src/clutter"]), ("REGIONS", &["pal_props/src/region", "pal_props/src/clutter"]), ("BUILD", &["pal_build/src"]), ("CHARACTER", &["pal_character/src"]),
        ("WORLD", &["pal_world/src", "pal_core/src/world.rs", "pal_core/src/phys.rs", "pal_props/src/nature", "pal_props/src/kit", "pal_props/src/clutter", "pal_props/src/region", "pal_app/src/world_cache.rs", "pal_living/src/furnish.rs", "pal_living/src/leaf.rs", "pal_living/src/stock.rs", "pal_living/src/models.rs"]), ("TEXTURES", &["pal_textures/src"]),
        ("VEHICLE", &["pal_vehicle/src/models"]),
        ("SANDBOX", &["pal_sandbox/src/models.rs", "pal_sandbox/src/pool.rs", "pal_sandbox/src/catch.rs", "pal_sandbox/src/fire.rs"]),
    ];
    println!("cargo:rerun-if-changed=../pal_bake/src/key.rs");
    let packs: Vec<String> = key::PACKS.iter().map(|(a, _)| { for f in key::files(&root, a) { println!("cargo:rerun-if-changed={}", f.display()) } format!("{a}:{:016x}", key::key(&root, a)) }).collect();
    println!("cargo:rustc-env=PAL_HERO={}", packs.join(","));
    for (name, parts) in groups {
        let mut all: Vec<&str> = CORE.to_vec();
        all.extend(parts);
        println!("cargo:rustc-env=PAL_KEY_{name}={:016x}", hash(&root, &all));
        for p in all { for f in expand(&root, p) { println!("cargo:rerun-if-changed={}", f.display()) } }
    }
}
