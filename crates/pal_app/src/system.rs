//! What the game asks of the operating system, apart from the window (`window.rs`), pictures (`gfx.rs`), sound (pal_audio) and controllers (pal_input).
//! One trait, one file per system; `Here` is the one this program was built for, so nothing is decided while it runs.
//! A new system is a new file with this trait and one line below. No other file of pal_app should name a system for these things.
use std::path::PathBuf;

pub trait System {
    /// This thread draws or feeds the frame: the fastest cores, before everything else.
    fn boost_thread() {}
    /// This thread may take its time.
    fn yield_thread() {}
    /// Cores fit for work every frame waits on.
    fn fast_cores() -> usize;
    /// The processor's name.
    fn chip() -> Option<String>;
    fn memory_gb() -> f32;
    /// The system and its version, for reports: "macOS 27.0".
    fn name() -> String;
    /// None when the system does not say.
    fn gpu_cores() -> Option<u32> { None }
    /// Resident memory of this program in MB.
    fn rss_mb() -> f32;
    /// Where the player's files, generated content and logs belong.
    fn folders(home: PathBuf) -> [PathBuf; 3];
    /// Show a file to the player in the system's own file window.
    fn show_file(file: &str) -> std::io::Result<()>;
    /// The clipboard. May take a moment: never call these two from the frame.
    fn copy(text: &str);
    fn pasted() -> Option<String>;
    /// Tell the player why the game cannot go on, and wait until they have read it.
    fn alert(title: &str, text: &str);
    /// macOS only, for `threads::system_text` and `system_number`.
    fn sysctl_text(_: &std::ffi::CStr) -> Option<String> { None }
    fn sysctl_number(_: &std::ffi::CStr) -> u64 { 0 }
}

#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
pub use mac::Mac as Here;

#[cfg(all(unix, not(target_os = "macos")))]
mod linux;
#[cfg(all(unix, not(target_os = "macos")))]
pub use linux::Linux as Here;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_system_answers() {
        assert!(Here::fast_cores() > 0 && Here::memory_gb() > 0.5 && Here::rss_mb() > 1.0);
        assert!(Here::chip().is_some_and(|c| !c.trim().is_empty()), "no name for the processor");
        assert!(!Here::name().contains('\n') && Here::name().len() < 100);
    }
    #[test]
    fn three_folders_below_home() {
        let home = PathBuf::from("/home/ada"); let f = Here::folders(home.clone());
        assert!(f[0] != f[1] && f[1] != f[2] && f[0] != f[2]);
        if std::env::vars_os().all(|(k, _)| !k.to_string_lossy().starts_with("XDG_")) { assert!(f.iter().all(|d| d.starts_with(&home))) }
    }
}
