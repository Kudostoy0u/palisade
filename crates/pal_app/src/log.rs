//! Structured log: one JSON object per line in ~/Library/Logs/Palisade, plus a ring of recent lines for crash reports.
use crate::paths::Paths;
use std::{collections::VecDeque, fs::File, io::Write, path::PathBuf, sync::{Mutex, OnceLock}, time::{Instant, SystemTime, UNIX_EPOCH}};

struct Log { file: Option<File>, ring: VecDeque<String>, start: Instant, verbose: bool, path: PathBuf }
static LOG: OnceLock<Mutex<Log>> = OnceLock::new();
const KEEP: usize = 8;

pub fn epoch() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
pub fn init(p: &Paths, verbose: bool) {
    let mut old: Vec<PathBuf> = std::fs::read_dir(&p.logs).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("palisade_") && n.ends_with(".jsonl"))).collect();
    old.sort();
    for f in old.iter().rev().skip(KEEP - 1) { let _ = std::fs::remove_file(f); }
    let path = p.logs.join(format!("palisade_{}_{}.jsonl", epoch(), std::process::id()));
    let _ = LOG.set(Mutex::new(Log { file: File::create(&path).ok(), ring: VecDeque::new(), start: Instant::now(), verbose, path }));
}
pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    for c in s.chars() { match c { '"' => o.push_str("\\\""), '\\' => o.push_str("\\\\"), '\n' => o.push_str("\\n"), c if (c as u32) < 32 => o.push(' '), c => o.push(c) } }
    o
}
pub fn write(level: &str, area: &str, msg: std::fmt::Arguments) {
    let text = msg.to_string();
    let Some(l) = LOG.get() else { eprintln!("[{level}] {area}: {text}"); return };
    let mut l = l.lock().unwrap_or_else(|e| e.into_inner());
    let t = l.start.elapsed().as_secs_f32();
    let line = format!("{{\"t\":{t:.3},\"level\":\"{level}\",\"area\":\"{area}\",\"msg\":\"{}\"}}", esc(&text));
    if l.verbose || level != "info" { eprintln!("[{t:8.3}] {level:5} {area}: {text}") }
    if let Some(f) = &mut l.file { let _ = writeln!(f, "{line}"); }
    if l.ring.len() >= 60 { l.ring.pop_front(); }
    l.ring.push_back(line);
}
pub fn recent() -> Vec<String> { LOG.get().and_then(|l| l.try_lock().ok().map(|l| l.ring.iter().cloned().collect())).unwrap_or_default() }
pub fn path() -> Option<PathBuf> { LOG.get().and_then(|l| l.try_lock().ok().map(|l| l.path.clone())) }
pub fn flush() { if let Some(l) = LOG.get() { if let Some(f) = &mut l.lock().unwrap_or_else(|e| e.into_inner()).file { let _ = f.flush(); } } }
#[macro_export] macro_rules! info { ($a:expr, $($t:tt)*) => { $crate::log::write("info", $a, format_args!($($t)*)) } }
#[macro_export] macro_rules! warn { ($a:expr, $($t:tt)*) => { $crate::log::write("warn", $a, format_args!($($t)*)) } }
#[macro_export] macro_rules! error { ($a:expr, $($t:tt)*) => { $crate::log::write("error", $a, format_args!($($t)*)) } }
