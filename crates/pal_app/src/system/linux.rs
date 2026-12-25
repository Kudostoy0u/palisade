//! Linux. Folders follow the XDG rules; the clipboard and the message box use the small programs most desktops bring, and do without when there are none.
use super::System;
use std::{io::Write, path::PathBuf, process::{Command, Stdio}};

pub struct Linux;
/// The text behind `key` and a colon or equals sign, in a file of such lines.
fn field(file: &str, key: &str) -> Option<String> {
    std::fs::read_to_string(file).ok()?.lines().find_map(|l| { let (k, v) = l.split_once([':', '='])?; (k.trim() == key).then(|| v.trim().trim_matches('"').to_string()) }).filter(|v| !v.is_empty())
}
impl System for Linux {
    fn yield_thread() {
        // SAFETY: plain libc calls; on Linux the number of a thread makes this about that thread alone.
        unsafe { libc::setpriority(libc::PRIO_PROCESS, libc::syscall(libc::SYS_gettid) as libc::id_t, 19); }
    }
    /// Two threads share a core on most PCs.
    fn fast_cores() -> usize { std::thread::available_parallelism().map_or(4, |n| (n.get() / 2).max(1)) }
    /// ARM machines have no name in there, only a number of the part.
    fn chip() -> Option<String> { let f = "/proc/cpuinfo"; field(f, "model name").or_else(|| field(f, "CPU part").map(|p| format!("ARM part {p}"))).or_else(|| Some(std::env::consts::ARCH.into())) }
    fn memory_gb() -> f32 { field("/proc/meminfo", "MemTotal").and_then(|v| v.split(' ').next()?.parse::<f32>().ok()).map_or(0.0, |kb| kb / 1048576.0) }
    fn name() -> String { field("/etc/os-release", "PRETTY_NAME").unwrap_or_else(|| "Linux".into()) }
    fn rss_mb() -> f32 { std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split(' ').nth(1)?.parse::<f32>().ok()).map_or(0.0, |p| p * 4096.0 / 1048576.0) }
    fn folders(home: PathBuf) -> [PathBuf; 3] {
        let at = |var: &str, or: &str| std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute()).unwrap_or_else(|| home.join(or));
        [at("XDG_DATA_HOME", ".local/share").join("palisade"), at("XDG_CACHE_HOME", ".cache").join("palisade"), at("XDG_STATE_HOME", ".local/state").join("palisade")]
    }
    /// There is no common way to select a file, so its folder opens.
    fn show_file(file: &str) -> std::io::Result<()> { Command::new("xdg-open").arg(std::path::Path::new(file).parent().unwrap_or_else(|| "/".as_ref())).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|_| ()) }
    fn copy(text: &str) {
        for (p, a) in [("wl-copy", &[][..]), ("xclip", &["-selection", "clipboard"]), ("xsel", &["-ib"])] {
            let Ok(mut c) = Command::new(p).args(a).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() else { continue };
            let sent = c.stdin.take().is_some_and(|mut i| i.write_all(text.as_bytes()).is_ok());
            if c.wait().is_ok_and(|s| s.success()) && sent { return }
        }
        crate::warn!("app", "no clipboard program (wl-copy, xclip or xsel)");
    }
    fn pasted() -> Option<String> {
        [("wl-paste", &["-n"][..]), ("xclip", &["-selection", "clipboard", "-o"]), ("xsel", &["-ob"])].into_iter().find_map(|(p, a)| {
            let o = Command::new(p).args(a).stderr(Stdio::null()).output().ok()?; o.status.success().then(|| String::from_utf8_lossy(&o.stdout).into_owned())
        })
    }
    fn alert(title: &str, text: &str) {
        let (t, b) = (format!("--title={title}"), format!("--text={text}"));
        for (p, a) in [("zenity", vec!["--error", "--no-markup", &t, &b]), ("kdialog", vec!["--title", title, "--error", text])] { if Command::new(p).args(a).stderr(Stdio::null()).status().is_ok() { return } }
        eprintln!("{title}: {text}");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fields_are_found() {
        let f = std::env::temp_dir().join(format!("palisade_field_{}", std::process::id())); std::fs::write(&f, "a : 1\nNAME=\"Two words\"\nempty=\n").unwrap(); let p = f.to_str().unwrap();
        assert_eq!((field(p, "a").as_deref(), field(p, "NAME").as_deref(), field(p, "empty"), field(p, "b")), (Some("1"), Some("Two words"), None, None)); let _ = std::fs::remove_file(f);
    }
}
