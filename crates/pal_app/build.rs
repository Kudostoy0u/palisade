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
/// The crates that decide what a picture looks like, with a hash over everything in their src and their build.rs. The same rule stands in tools/stamp.py, which
/// compares the two: files sorted by relative path, and for each the path, 0, the content, 0.
const SEEN: [&str; 13] = ["pal_gear", "pal_character", "pal_cloth", "pal_bake", "pal_props", "pal_world", "pal_textures", "pal_build", "pal_vehicle", "pal_sandbox", "pal_render", "pal_fx", "pal_ui"];
fn all_files(d: &Path, rel: &str, out: &mut Vec<(String, PathBuf)>) {
    for e in std::fs::read_dir(d).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned(); if n.starts_with('.') { continue }
        let (p, r) = (e.path(), format!("{rel}/{n}")); if p.is_dir() { all_files(&p, &r, out) } else { out.push((r, p)) }
    }
}
fn stamp(root: &Path) -> String {
    SEEN.map(|c| {
        let d = root.join(c); let mut v = vec![]; all_files(&d.join("src"), "src", &mut v); let own = d.join("build.rs"); if own.is_file() { v.push(("build.rs".into(), own)) }
        v.sort(); let mut h = 0xcbf29ce484222325u64; let mut eat = |b: &[u8]| for x in b { h ^= *x as u64; h = h.wrapping_mul(0x100000001b3) };
        for (r, p) in &v { eat(r.as_bytes()); eat(&[0]); eat(&std::fs::read(p).unwrap_or_default()); eat(&[0]) }
        println!("cargo:rerun-if-changed={}", d.join("src").display()); format!("\"{c}\":\"{h:016x}\"")
    }).join(",")
}
/// `pal_gpu`: this build draws with pal_render. Always on macOS; elsewhere only with the feature `vulkan`, otherwise src/gfx.rs puts a stand-in in its place.
fn renderer() {
    println!("cargo:rustc-check-cfg=cfg(pal_gpu)");
    let mac = std::env::var("CARGO_CFG_TARGET_OS").is_ok_and(|os| os == "macos");
    if mac || std::env::var_os("CARGO_FEATURE_VULKAN").is_some() { println!("cargo:rustc-cfg=pal_gpu") }
}
// Embed only the public trust anchor, never the server key or a developer's local path.
fn lobby_certificate() {
    println!("cargo:rerun-if-env-changed=PALISADE_LOBBY_CA");
    let pem = match std::env::var_os("PALISADE_LOBBY_CA").filter(|v| !v.is_empty()) {
        None => String::new(),
        Some(path) => {
            println!("cargo:rerun-if-changed={}", Path::new(&path).display());
            let cert = std::fs::read_to_string(path).expect("cannot read PALISADE_LOBBY_CA");
            assert!(cert.trim().starts_with("-----BEGIN CERTIFICATE-----")
                && cert.trim().ends_with("-----END CERTIFICATE-----")
                && !cert.contains("PRIVATE KEY"), "PALISADE_LOBBY_CA must be a public PEM certificate");
            cert
        }
    };
    let out = PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(out.join("lobby.pem"), pem).expect("cannot package lobby certificate");
}
fn main() {
    lobby_certificate();
    renderer();
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../pal_props/src");
    let root = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("..");
    const CORE: [&str; 5] = ["pal_core/src/mesh.rs", "pal_core/src/asset.rs", "pal_core/src/math.rs", "pal_core/src/material.rs", "pal_core/src/skeleton.rs"];
    let groups: [(&str, &[&str]); 11] = [
        ("GEAR", &["pal_gear/src"]), ("NATURE", &["pal_props/src/nature"]), ("KIT", &["pal_props/src/kit"]),
        ("CLUTTER", &["pal_props/src/clutter", "pal_props/src/region_city_far"]), ("REGIONS", &["pal_props/src/region", "pal_props/src/clutter"]), ("BUILD", &["pal_build/src"]), ("CHARACTER", &["pal_character/src"]),
        ("WORLD", &["pal_world/src", "pal_core/src/world.rs", "pal_core/src/phys.rs", "pal_props/src/nature", "pal_props/src/kit", "pal_props/src/clutter", "pal_props/src/region", "pal_app/src/world_cache.rs", "pal_living/src/furnish.rs", "pal_living/src/leaf.rs", "pal_living/src/stock.rs", "pal_living/src/models.rs"]), ("TEXTURES", &["pal_textures/src"]),
        ("VEHICLE", &["pal_vehicle/src/models", "pal_vehicle/src/guns"]),
        ("SANDBOX", &["pal_sandbox/src", "pal_gear/src/forage"]),
    ];
    println!("cargo:rerun-if-changed=../pal_bake/src/key.rs");
    let packs: Vec<String> = key::PACKS.iter().map(|(a, _)| { for f in key::files(&root, a) { println!("cargo:rerun-if-changed={}", f.display()) } format!("{a}:{:016x}", key::key(&root, a)) }).collect();
    println!("cargo:rustc-env=PAL_HERO={}", packs.join(","));
    println!("cargo:rustc-env=PAL_STAMP={}", stamp(&root));
    println!("cargo:rustc-env=PAL_BUILT={}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs()));
    for (name, parts) in groups {
        let mut all: Vec<&str> = CORE.to_vec();
        all.extend(parts);
        println!("cargo:rustc-env=PAL_KEY_{name}={:016x}", hash(&root, &all));
        for p in all { for f in expand(&root, p) { println!("cargo:rerun-if-changed={}", f.display()) } }
    }
}
