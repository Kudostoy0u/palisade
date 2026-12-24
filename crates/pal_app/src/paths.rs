//! Where files live. Set PALISADE_HOME to redirect everything (tests never touch the player's real settings that way).
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Paths { pub support: PathBuf, pub cache: PathBuf, pub logs: PathBuf }
impl Paths {
    pub fn resolve() -> Paths {
        let p = if let Some(h) = std::env::var_os("PALISADE_HOME") {
            let h = PathBuf::from(h); Paths { support: h.join("support"), cache: h.join("cache"), logs: h.join("logs") }
        } else {
            let lib = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir).join("Library");
            Paths { support: lib.join("Application Support/Palisade"), cache: lib.join("Caches/Palisade"), logs: lib.join("Logs/Palisade") }
        };
        for d in [&p.support, &p.cache, &p.logs] { if let Err(e) = std::fs::create_dir_all(d) { eprintln!("palisade: cannot create {}: {e}", d.display()) } }
        p
    }
    pub fn settings(&self) -> PathBuf { self.support.join("settings.cfg") }
    /// Delete only what the game itself wrote.
    pub fn clear_cache(&self) -> i32 { for (p, _) in list(&self.cache) { if ours(&p) { remove(&p) } } 0 }
    /// Remove cache entries whose content key is no longer current, once they are six hours old: another build of the game may have just written them.
    /// A folder that several builds share holds a file named `.shared`: nothing is removed there (24 Dec 00:58, a newer build emptied the cache of the last release).
    pub fn prune_cache(&self, keep: &[String]) { if self.cache.join(".shared").exists() { return } for (p, name) in list(&self.cache) { if ours(&p) && !keep.contains(&name) && p.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|a| a.as_secs() > 6 * 3600)) { crate::info!("cache", "pruning stale {name}"); remove(&p) } } }
}
fn ours(p: &Path) -> bool { p.file_name().and_then(|n| n.to_str()).is_some_and(|n| ["mesh_", "world_", "items_", "textures_", "hero_"].iter().any(|k| n.starts_with(k))) }
fn list(d: &Path) -> Vec<(PathBuf, String)> { std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| (e.path(), e.file_name().to_string_lossy().into_owned())).collect() }
fn remove(p: &Path) { let r = if p.is_dir() { std::fs::remove_dir_all(p) } else { std::fs::remove_file(p) }; if let Err(e) = r { crate::warn!("cache", "cannot remove {}: {e}", p.display()) } }
/// Write-then-rename, so a crash or a full disk never leaves a half-written file behind.
pub fn write_atomic(p: &Path, data: &[u8]) -> std::io::Result<()> {
    let tmp = p.with_extension(format!("tmp{}", std::process::id()));
    std::fs::write(&tmp, data).and_then(|_| std::fs::rename(&tmp, p)).inspect_err(|_| { let _ = std::fs::remove_file(&tmp); })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_shared_cache_is_never_pruned() {
        let d = std::env::temp_dir().join(format!("palisade_prune_{}", std::process::id())); let p = Paths { support: d.clone(), cache: d.clone(), logs: d.clone() };
        std::fs::create_dir_all(&d).unwrap(); let f = d.join("mesh_old_0.bin"); std::fs::write(&f, b"x").unwrap();
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(7 * 3600); std::fs::File::options().write(true).open(&f).unwrap().set_modified(old).unwrap();
        std::fs::write(d.join(".shared"), b"").unwrap(); p.prune_cache(&[]); assert!(f.exists());
        std::fs::remove_file(d.join(".shared")).unwrap(); p.prune_cache(&[]); assert!(!f.exists()); let _ = std::fs::remove_dir_all(&d);
    }
}
