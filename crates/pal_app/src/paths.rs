//! Where files live. Set PALISADE_HOME to redirect everything (tests never touch the player's real settings that way).
use std::{collections::BTreeMap, path::{Path, PathBuf}, time::{Duration, SystemTime}};

/// How old a generated file of another version has to be before it is removed.
const OUTDATED: Duration = Duration::from_secs(6 * 3600);

#[derive(Clone, Debug)]
pub struct Paths { pub support: PathBuf, pub cache: PathBuf, pub logs: PathBuf }
impl Paths {
    pub fn resolve() -> Paths {
        let p = if let Some(h) = std::env::var_os("PALISADE_HOME") {
            let h = PathBuf::from(h); Paths { support: h.join("support"), cache: h.join("cache"), logs: h.join("logs") }
        } else {
            use crate::system::{Here, System}; let [support, cache, logs] = Here::folders(std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)); Paths { support, cache, logs }
        };
        for d in [&p.support, &p.cache, &p.logs] { if let Err(e) = std::fs::create_dir_all(d) { eprintln!("palisade: cannot create {}: {e}", d.display()) } }
        p
    }
    pub fn settings(&self) -> PathBuf { self.support.join("settings.cfg") }
    /// Delete only what the game itself wrote.
    pub fn clear_cache(&self) -> i32 { for (p, _) in list(&self.cache) { if ours(&p) { remove(&p); } } 0 }
    /// Remove generated files of other versions of the game, once they are six hours old: another build may have just written them. What this version loads (`keep`) stays,
    /// and of every kind the newest other version, so that going back one release costs no new bake. Only names this game gives out, only in its own folder, never through a link.
    /// Returns how many went and their bytes. A folder that several builds share holds a file named `.shared`: nothing is removed there (24 Dec 00:58, a newer build emptied the cache of the last release).
    pub fn prune_cache(&self, keep: &[String]) -> (usize, u64) {
        if self.cache.join(".shared").exists() { return (0, 0) }
        let mut other: BTreeMap<String, Vec<(SystemTime, PathBuf)>> = BTreeMap::new();
        for (p, name) in list(&self.cache) {
            let (Some(k), false) = (kind(&name), keep.contains(&name)) else { continue };
            if let Ok(m) = p.symlink_metadata() { if let (false, Ok(t)) = (m.is_symlink(), m.modified()) { other.entry(k.to_string()).or_default().push((t, p)) } }
        }
        let (mut n, mut bytes) = (0, 0);
        for mut v in other.into_values() {
            v.sort_by(|a, b| b.cmp(a));
            for (t, p) in v.into_iter().skip(1) { if t.elapsed().is_ok_and(|a| a > OUTDATED) { let b = size(&p); if remove(&p) { n += 1; bytes += b } } }
        }
        if n > 0 { crate::info!("cache", "{n} files of older versions removed, {} MB", bytes / 1_000_000) }
        (n, bytes)
    }
    /// The same beside the running game, on a thread that gives way to everything else.
    pub fn prune_cache_later(&self, keep: Vec<String>) {
        let p = self.clone();
        let made = std::thread::Builder::new().name("cache-cleaning".into()).spawn(move || { crate::threads::yield_current_thread(); p.prune_cache(&keep); });
        if let Err(e) = made { crate::warn!("cache", "not cleaned: {e}") }
    }
}
fn ours(p: &Path) -> bool { p.file_name().and_then(|n| n.to_str()).is_some_and(|n| ["mesh_", "world_", "items_", "ware_", "textures_", "hero_"].iter().any(|k| n.starts_with(k))) }
/// "mesh_gear" for `mesh_gear_0123456789abcdef.bin`: what a generated file is, without the key of its version. None for every name this game does not give out.
fn kind(name: &str) -> Option<&str> {
    let (k, key) = name.strip_suffix(".bin").or(name.starts_with("textures_").then_some(name))?.rsplit_once('_')?;
    (ours(Path::new(name)) && key.len() == 16 && key.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))).then_some(k)
}
fn size(p: &Path) -> u64 { if p.is_dir() { list(p).iter().map(|(f, _)| size(f)).sum() } else { p.metadata().map_or(0, |m| m.len()) } }
fn list(d: &Path) -> Vec<(PathBuf, String)> { std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| (e.path(), e.file_name().to_string_lossy().into_owned())).collect() }
fn remove(p: &Path) -> bool { let r = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) }; if let Err(e) = &r { crate::warn!("cache", "cannot remove {}: {e}", p.display()) } r.is_ok() }
/// Write-then-rename, so a crash or a full disk never leaves a half-written file behind.
pub fn write_atomic(p: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = p.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, data).and_then(|_| std::fs::rename(&tmp, p)).inspect_err(|_| { let _ = std::fs::remove_file(&tmp); })
}
/// Can anything be kept in this folder? Tries it, because a full disk says nothing beforehand.
pub fn can_write(dir: &Path) -> std::io::Result<()> {
    let probe = dir.join(format!("probe_{}", std::process::id()));
    let tried = write_atomic(&probe, &[7; 4096]); let _ = std::fs::remove_file(&probe); tried
}
pub fn is_full(e: &std::io::Error) -> bool { e.kind() == std::io::ErrorKind::StorageFull }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_folder_is_tried_and_left_clean() {
        let d = std::env::temp_dir().join(format!("palisade_probe_{}", std::process::id())); std::fs::create_dir_all(&d).unwrap();
        assert!(can_write(&d).is_ok()); assert_eq!(std::fs::read_dir(&d).unwrap().count(), 0); let _ = std::fs::remove_dir_all(&d);
        let e = can_write(&d).unwrap_err(); assert!(!is_full(&e)); assert!(is_full(&std::io::Error::from_raw_os_error(28)));
    }
    /// A made-up cache folder, a file or folder in it with its age in hours, and the names that are left.
    fn made_up(n: &str) -> Paths { let d = std::env::temp_dir().join(format!("palisade_{n}_{}", std::process::id())); let _ = std::fs::remove_dir_all(&d); std::fs::create_dir_all(&d).unwrap(); Paths { support: d.clone(), cache: d.clone(), logs: d } }
    fn age(p: &Path, hours: u64) { std::fs::File::open(p).unwrap().set_modified(SystemTime::now() - Duration::from_secs(hours * 3600)).unwrap() }
    fn add(p: &Paths, name: &str, hours: u64) { let f = p.cache.join(name); std::fs::write(&f, b"0123456789").unwrap(); age(&f, hours) }
    fn left(p: &Paths) -> Vec<String> { let mut v: Vec<String> = list(&p.cache).into_iter().map(|x| x.1).collect(); v.sort(); v }
    #[test]
    fn older_versions_go_and_nothing_else() {
        let p = made_up("prune"); let key = |c: &str| c.repeat(16); let gear = |c: &str| format!("mesh_gear_{}.bin", key(c)); let keep = vec![gear("a"), "items_cells.bin".to_string()];
        add(&p, &gear("a"), 90); add(&p, &gear("b"), 7); add(&p, &gear("c"), 8); add(&p, &gear("d"), 9); // in use, newest other, two old ones
        add(&p, &format!("world_1_{}.bin", key("1")), 1); add(&p, &format!("world_1_{}.bin", key("2")), 5); add(&p, &format!("world_1_{}.bin", key("3")), 7); // only the last one is old enough
        for (c, h) in [("e", 7), ("f", 8)] { let d = p.cache.join(format!("textures_{}", key(c))); std::fs::create_dir_all(&d).unwrap(); std::fs::write(d.join("materials.bin"), b"12345").unwrap(); age(&d, h) }
        let strangers = ["items_cells.bin", "mesh_gear_old.bin", "mesh_gear_0123456789ABCDEF.bin", "photo_0123456789abcdef.bin", "mesh_gear_0123456789abcdef.png", "notes.txt"]; for s in strangers { add(&p, s, 90) }
        assert_eq!(p.prune_cache(&keep), (4, 35));
        let mut want: Vec<String> = strangers.iter().map(|s| s.to_string()).chain([gear("a"), gear("b"), format!("world_1_{}.bin", key("1")), format!("world_1_{}.bin", key("2")), format!("textures_{}", key("e"))]).collect(); want.sort();
        assert_eq!(left(&p), want); assert_eq!(p.prune_cache(&keep), (0, 0)); let _ = std::fs::remove_dir_all(&p.cache);
    }
    #[test]
    fn a_shared_cache_is_never_pruned() {
        let p = made_up("shared"); for c in ["a", "b"] { add(&p, &format!("mesh_gear_{}.bin", c.repeat(16)), 7) } add(&p, ".shared", 0);
        assert_eq!(p.prune_cache(&[]), (0, 0)); assert_eq!(left(&p).len(), 3); std::fs::remove_file(p.cache.join(".shared")).unwrap();
        assert_eq!(p.prune_cache(&[]).0, 1); let _ = std::fs::remove_dir_all(&p.cache);
    }
    #[cfg(unix)] #[test]
    fn a_link_out_of_the_folder_is_left_alone() {
        let (p, away) = (made_up("links"), made_up("away")); let name = |c: &str| format!("textures_{}", c.repeat(16)); std::fs::write(away.cache.join("mine.txt"), b"x").unwrap();
        for c in ["a", "b", "c"] { std::os::unix::fs::symlink(&away.cache, p.cache.join(name(c))).unwrap() }
        age(&away.cache, 90); assert_eq!(p.prune_cache(&[]), (0, 0)); assert_eq!((left(&p).len(), left(&away).len()), (3, 1)); for d in [p, away] { let _ = std::fs::remove_dir_all(&d.cache); }
    }
}
