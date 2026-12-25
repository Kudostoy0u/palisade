//! What is left on the player's own Mac when the game ends badly. Nothing is ever sent anywhere.
//!
//! - A panic writes `crash_<time>_<pid>.txt` into the log folder at once.
//! - While somebody plays there is a file `running_<pid>.txt` beside the settings; a proper end removes it. One that is left over
//!   means the game was stopped from outside: closed by force, by the system, or by an empty battery. The next start then writes
//!   the report from the log of that run, unless the panic already did, and the menu says where it lies (`pal_ui/src/note.rs`).
use crate::paths::{write_atomic, Paths};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Reports that stay in the log folder.
const KEEP: usize = 10;
/// Lines of the log at the end of a report.
const LINES: usize = 60;
/// The report about the last run, until the menu has shown it.
static LAST: Mutex<Option<PathBuf>> = Mutex::new(None);

pub fn install(p: &Paths) {
    let dir = p.logs.clone();
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let what = format!("thread: {}\nwhat: {info}\nmemory: {:.0} MB\n\nbacktrace:\n{}", thread.name().unwrap_or("?"), crate::threads::rss_mb(), std::backtrace::Backtrace::force_capture());
        let f = file(&dir, std::process::id());
        if std::fs::write(&f, report(&crate::version::line(), &what, &crate::log::recent())).is_ok() { eprintln!("palisade: crash report written to {}", f.display()) }
        prev(info);
    }));
}
fn file(logs: &Path, pid: u32) -> PathBuf { logs.join(format!("crash_{}_{pid}.txt", crate::log::epoch())) }
/// Players may pass it on, so the name of their home folder stays out.
fn report(version: &str, what: &str, log: &[String]) -> String {
    let s = format!("PALISADE crash report. This file is only on your Mac; nothing was sent.\ngame: {version}\nmac: {}\n{what}\n\nlast lines of the log:\n{}\n", crate::version::machine(), log.join("\n"));
    match std::env::var("HOME") { Ok(h) if h.len() > 1 => s.replace(&h, "~"), _ => s }
}

/// A player's run begins. Looks for one that did not end properly, then marks this one.
pub fn begin(p: &Paths) {
    let last = left_over(p);
    if let Some(f) = &last { crate::warn!("crash", "the last run did not end properly, report {}", f.display()) }
    *LAST.lock().unwrap_or_else(|e| e.into_inner()) = last;
    let text = format!("{}\n", crate::version::line());
    if let Err(e) = write_atomic(&mark(p, std::process::id()), text.as_bytes()) { crate::warn!("crash", "cannot mark this run: {e}") }
}
/// Every proper way out ends here; harmless when nothing was marked.
pub fn end(p: &Paths) { let _ = std::fs::remove_file(mark(p, std::process::id())); }
/// The report the menu should speak about, once.
pub fn take_last() -> Option<PathBuf> { LAST.lock().unwrap_or_else(|e| e.into_inner()).take() }

fn mark(p: &Paths, pid: u32) -> PathBuf { p.support.join(format!("running_{pid}.txt")) }
fn files(dir: &Path, start: &str, end: &str) -> Vec<PathBuf> {
    let fits = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with(start) && n.ends_with(end));
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(fits).collect();
    v.sort();
    v
}
/// The report about the newest run that left its mark. Marks of games that still run stay.
fn left_over(p: &Paths) -> Option<PathBuf> {
    let mut newest = None;
    for m in files(&p.support, "running_", ".txt") {
        let Some(pid) = m.file_stem().and_then(|s| s.to_str()).and_then(|s| s.strip_prefix("running_")).and_then(|n| n.parse::<u32>().ok()) else { continue };
        if pid != std::process::id() && crate::threads::alive(pid) { continue }
        let version = std::fs::read_to_string(&m).unwrap_or_default();
        let when = m.metadata().and_then(|d| d.modified()).ok();
        // gone before the report is written: a report that cannot be written must not come back at every start
        if std::fs::remove_file(&m).is_err() { continue }
        let Some(f) = report_of(p, pid, version.trim()) else { continue };
        if newest.as_ref().is_none_or(|(t, _)| when > *t) { newest = Some((when, f)) }
    }
    let all = files(&p.logs, "crash_", ".txt");
    for f in all.iter().rev().skip(KEEP) { let _ = std::fs::remove_file(f); }
    newest.map(|n| n.1)
}
/// The panic's own report, or a new one from the log of that run.
fn report_of(p: &Paths, pid: u32, version: &str) -> Option<PathBuf> {
    if let Some(f) = files(&p.logs, "crash_", &format!("_{pid}.txt")).pop() { return Some(f) }
    let log = files(&p.logs, "palisade_", &format!("_{pid}.jsonl")).pop().and_then(|f| std::fs::read(f).ok()).unwrap_or_default();
    let log = String::from_utf8_lossy(&log);
    let lines: Vec<String> = log.lines().rev().take(LINES).map(String::from).collect();
    let what = "what: the game stopped without a message of its own: closed by force, by the system, or the Mac went off.\nmacOS may have a report too: Console, Crash Reports, PALISADE";
    let f = file(&p.logs, pid);
    write_atomic(&f, report(version, what, &lines.into_iter().rev().collect::<Vec<_>>()).as_bytes()).ok()?;
    Some(f)
}
/// Best-effort text of a caught panic payload.
pub fn payload(e: &(dyn std::any::Any + Send)) -> String { e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "unknown panic".into()) }

#[cfg(test)]
mod tests {
    use super::*;
    /// A process number that nobody has: macOS and Linux count to 99998 and 4194304.
    const GONE: u32 = 999_999_999;
    fn home(name: &str) -> Paths {
        let d = std::env::temp_dir().join(format!("palisade_crash_{name}_{}", std::process::id()));
        let p = Paths { support: d.join("support"), cache: d.join("cache"), logs: d.join("logs") };
        for d in [&p.support, &p.logs] { std::fs::create_dir_all(d).unwrap() }
        p
    }
    fn gone(p: &Paths) { std::fs::remove_dir_all(p.support.parent().unwrap()).unwrap() }
    #[test] fn a_run_that_was_cut_off_leaves_a_report_once() {
        let p = home("cut"); std::fs::write(mark(&p, GONE), "Version 0.1.0\n").unwrap();
        std::fs::write(p.logs.join(format!("palisade_5_{GONE}.jsonl")), (0..200).map(|n| format!("line {n}\n")).collect::<String>()).unwrap();
        let f = left_over(&p).unwrap(); let t = std::fs::read_to_string(&f).unwrap();
        assert!(t.contains("Version 0.1.0") && t.contains("line 199") && t.contains("line 140") && !t.contains("line 139") && t.contains("nothing was sent"), "{t}");
        assert!(left_over(&p).is_none(), "said once, not at every start"); gone(&p);
    }
    #[test] fn the_panics_own_report_is_the_one_shown() {
        let p = home("panic"); std::fs::write(mark(&p, GONE), "").unwrap(); let f = p.logs.join(format!("crash_7_{GONE}.txt")); std::fs::write(&f, "what: x").unwrap();
        assert_eq!(left_over(&p), Some(f)); assert_eq!(files(&p.logs, "crash_", ".txt").len(), 1); gone(&p);
    }
    #[test] fn a_proper_end_and_a_second_game_say_nothing() {
        let p = home("fine"); begin(&p); assert!(mark(&p, std::process::id()).exists()); end(&p); assert!(left_over(&p).is_none());
        std::fs::write(mark(&p, 1), "").unwrap(); assert!(left_over(&p).is_none(), "process 1 always runs"); assert!(mark(&p, 1).exists()); gone(&p);
    }
    #[test] fn old_reports_do_not_pile_up() {
        let p = home("many"); for n in 10..40 { std::fs::write(p.logs.join(format!("crash_{n}_{n}.txt")), "").unwrap() }
        left_over(&p); let left = files(&p.logs, "crash_", ".txt"); assert_eq!(left.len(), KEEP); assert!(left[0].ends_with("crash_30_30.txt")); gone(&p);
    }
    #[test] fn without_a_log_or_a_folder_nothing_breaks() {
        let p = home("bare"); std::fs::write(mark(&p, GONE), [0xff, 0xfe]).unwrap(); std::fs::remove_dir_all(&p.logs).unwrap();
        assert!(left_over(&p).is_none()); assert!(!mark(&p, GONE).exists()); gone(&p);
    }
    #[test] fn the_home_folder_is_not_named() { if let Ok(h) = std::env::var("HOME") { if h.len() > 1 { assert!(!report("v", &format!("at {h}/x"), &[]).contains(&h)) } } }
}
