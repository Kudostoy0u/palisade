//! What this program is called: in the menu, in the log and in crash reports.
use crate::assets::{preview_name, shipped};

/// "Preview 23:55 baa89609" for a preview, "Version 0.1.0, 6B 24 December baa89609" for a release, "Version 0.1.0" for anything else.
pub fn line() -> String { preview_name().unwrap_or_else(|| release(shipped().and_then(|d| std::fs::read_to_string(d.join("release.txt")).ok()).as_deref())) }
/// `release.txt` is written by scripts/app.sh from the stamp of the release.
fn release(stamp: Option<&str>) -> String {
    let number = concat!("Version ", env!("CARGO_PKG_VERSION"));
    let stamp: String = stamp.unwrap_or_default().trim().chars().filter(|c| !c.is_control()).take(60).collect();
    if stamp.is_empty() { number.into() } else { format!("{number}, {stamp}") }
}
/// Chip, memory and system: what a report needs to be understood, and nothing about the person.
pub fn machine() -> String {
    use crate::system::{Here, System};
    let cores = Here::gpu_cores().map(|n| format!(" with {n} graphics cores")).unwrap_or_default();
    format!("{}{cores}, {:.0} GB, {}", Here::chip().as_deref().unwrap_or("unknown chip"), Here::memory_gb(), Here::name())
}
/// Opens the Finder (or what the system has in its place) with this file selected.
pub fn show_in_finder(file: &str) {
    use crate::system::{Here, System}; if let Err(e) = Here::show_file(file) { crate::warn!("app", "cannot show {file}: {e}") }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_release_names_itself() {
        assert_eq!(release(Some("6B 24 December baa89609\n")), format!("Version {}, 6B 24 December baa89609", env!("CARGO_PKG_VERSION")));
        assert_eq!(release(None), release(Some(" \n"))); assert!(release(Some(&"x".repeat(500))).len() < 100);
    }
    #[test] fn a_test_program_has_a_version() { assert!(line().starts_with("Version ")); assert!(!machine().is_empty()) }
}
