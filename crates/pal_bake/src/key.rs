//! Which packs exist and the hash of the sources that produce each. std only: pal_app's build.rs includes this file with `#[path]`.
use std::path::{Path, PathBuf};
/// (asset, sources relative to `crates/`): a directory, a file, or a file-name prefix.
pub const PACKS: &[(&str, &[&str])] = &[
    ("outfit_0", &["pal_character/src/body", "pal_core/src/skeleton.rs", "pal_bake/bake/outfit_0.rs"]),
    ("pickaxe_0", &["pal_gear/src/guns/pickaxe", "pal_gear/src/style.rs"]),
    ("ar_0", &["pal_gear/src/guns/assault_rifle.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/assault_rifle.rs"]),
    ("pistol_0", &["pal_gear/src/guns/pistol.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/old.rs"]),
    ("sniper_0", &["pal_gear/src/guns/sniper.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs"]),
    ("pump_0", &["pal_gear/src/guns/pump.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/old.rs"]),
    ("tac_0", &["pal_gear/src/guns/tac.rs", "pal_gear/src/guns/pump.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/old.rs"]),
    ("smg_0", &["pal_gear/src/guns/smg.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/old.rs"]),
    ("battle_rifle_0", &["pal_gear/src/guns/battle_rifle.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/battle_rifle.rs"]),
    ("glider_0", &["pal_gear/src/props.rs", "pal_gear/src/items.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/src/guns/mod.rs", "pal_gear/bake/guns.rs"]),
    ("launcher_0", &["pal_gear/src/guns/rocket_launcher.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/rocket_launcher.rs"]),
];
/// Packs the game does not look for yet: the mesh is not registered, or the finish is not accepted. The baker makes them when asked by name.
/// Moving a line from here to PACKS changes no key.
pub const LATER: &[(&str, &[&str])] = &[
    ("minigun_0", &["pal_gear/src/guns/minigun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/minigun.rs"]),
    ("heavy_shotgun_0", &["pal_gear/src/guns/heavy_shotgun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/heavy_shotgun.rs"]),
    ("bullpup_rifle_0", &["pal_gear/src/guns/bullpup_rifle.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/bullpup_rifle.rs"]),
    ("combat_shotgun_0", &["pal_gear/src/guns/combat_shotgun.rs", "pal_gear/src/guns/tactical_shotgun.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/combat_shotgun.rs"]),
    ("compact_smg_0", &["pal_gear/src/guns/compact_smg.rs", "pal_gear/src/guns/bullpup_rifle.rs", "pal_gear/bake/bullpup_rifle.rs", "pal_gear/src/guns/mod.rs", "pal_gear/src/tk.rs", "pal_gear/src/style.rs", "pal_gear/bake/guns.rs", "pal_gear/bake/finish.rs", "pal_gear/bake/compact_smg.rs"]),
    ("cape_0", &["pal_cloth/src", "pal_character/src/body", "pal_core/src/skeleton.rs", "pal_bake/bake/outfit_0.rs"])];
const CORE: &[&str] = &["pal_bake/src", "pal_bake/examples/bake.rs", "pal_core/src/mesh.rs", "pal_core/src/asset.rs", "pal_core/src/hero.rs", "pal_core/src/math.rs", "pal_core/src/material.rs"];
fn walk(p: &Path, o: &mut Vec<PathBuf>) { if p.is_dir() { let mut v: Vec<_> = std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).collect(); v.sort(); for c in v { walk(&c, o) } } else if p.extension().is_some_and(|e| e == "rs") { o.push(p.into()) } }
/// Every source file of a pack, sorted. `crates` = the workspace's crates directory.
pub fn files(crates: &Path, asset: &str) -> Vec<PathBuf> {
    let own = PACKS.iter().chain(LATER).find(|p| p.0 == asset).map_or(&[][..], |p| p.1); let mut o = vec![];
    for part in CORE.iter().chain(own) { let p = crates.join(part); if p.exists() { walk(&p, &mut o); if p.is_file() { continue } } if let (Some(d), Some(s)) = (p.parent(), p.file_name()) { let s = s.to_string_lossy().into_owned(); if !p.is_dir() { let mut v: Vec<_> = std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).filter(|q| q.file_name().is_some_and(|n| n.to_string_lossy().starts_with(&s))).collect(); v.sort(); for q in v { walk(&q, &mut o) } } } }
    // This list and the preview renderer change no texture: a new asset must not force every other pack to be baked again.
    o.retain(|f| !["key.rs", "preview.rs"].iter().any(|n| f.ends_with(Path::new("pal_bake/src").join(n)))); o.sort(); o.dedup(); o
}
/// FNV-1a over names and contents.
pub fn key(crates: &Path, asset: &str) -> u64 { let mut h = 0xcbf29ce484222325u64; let mut eat = |b: &[u8]| for x in b { h ^= *x as u64; h = h.wrapping_mul(0x100000001b3) }; for f in files(crates, asset) { eat(f.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default().as_bytes()); eat(&std::fs::read(&f).unwrap_or_default()) } h }
pub fn file_name(asset: &str, key: u64) -> String { format!("hero_{asset}_{key:016x}.bin") }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn every_source_exists() { let c = Path::new(env!("CARGO_MANIFEST_DIR")).join(".."); for (a, own) in PACKS.iter().chain(LATER) { for p in CORE.iter().chain(own.iter()) { let q = c.join(p); let (d, s) = (q.parent().unwrap().to_path_buf(), q.file_name().unwrap().to_string_lossy().into_owned()); assert!(std::fs::read_dir(d).unwrap().flatten().any(|e| e.file_name().to_string_lossy().starts_with(&s)), "{a}: {p}"); } assert_eq!(key(&c, a), key(&c, a)); } }
}
