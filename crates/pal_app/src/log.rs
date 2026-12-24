//! Structured log: one JSON object per line in ~/Library/Logs/Palisade, plus a ring of recent lines for crash reports.
//! The file is written by a thread of its own: a disk that is slow for a moment must not hold up a frame.
use crate::paths::Paths;
use std::{collections::VecDeque, fs::File, io::Write, path::PathBuf, sync::{mpsc, Mutex, OnceLock}, time::{Instant, SystemTime, UNIX_EPOCH}};

enum ToFile { Line(String), /// answer when everything before it is written
    Flush(mpsc::Sender<()>) }
struct Log { file: Option<mpsc::Sender<ToFile>>, ring: VecDeque<String>, start: Instant, verbose: bool, path: PathBuf }
static LOG: OnceLock<Mutex<Log>> = OnceLock::new();
const KEEP: usize = 8;

pub fn epoch() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0) }
pub fn init(p: &Paths, verbose: bool) {
    let mut old: Vec<PathBuf> = std::fs::read_dir(&p.logs).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("palisade_") && n.ends_with(".jsonl"))).collect();
    old.sort();
    for f in old.iter().rev().skip(KEEP - 1) { let _ = std::fs::remove_file(f); }
    let path = p.logs.join(format!("palisade_{}_{}.jsonl", epoch(), std::process::id()));
    let _ = LOG.set(Mutex::new(Log { file: File::create(&path).ok().and_then(writer), ring: VecDeque::new(), start: Instant::now(), verbose, path }));
}
fn writer(mut f: File) -> Option<mpsc::Sender<ToFile>> {
    let (tx, rx) = mpsc::channel();
    let run = move || for m in rx { match m { ToFile::Line(l) => { let _ = writeln!(f, "{l}"); } ToFile::Flush(done) => { let _ = f.flush(); let _ = done.send(()); } } };
    std::thread::Builder::new().name("log".into()).spawn(run).ok()?; Some(tx)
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
    if l.ring.len() >= 60 { l.ring.pop_front(); }
    l.ring.push_back(line.clone());
    if let Some(f) = &l.file { let _ = f.send(ToFile::Line(line)); }
}
pub fn recent() -> Vec<String> { LOG.get().and_then(|l| l.try_lock().ok().map(|l| l.ring.iter().cloned().collect())).unwrap_or_default() }
pub fn path() -> Option<PathBuf> { LOG.get().and_then(|l| l.try_lock().ok().map(|l| l.path.clone())) }
/// Waits until every line so far is in the file, a second at most.
pub fn flush() {
    let (done, wait) = mpsc::channel();
    let sent = LOG.get().is_some_and(|l| l.lock().unwrap_or_else(|e| e.into_inner()).file.as_ref().is_some_and(|f| f.send(ToFile::Flush(done)).is_ok()));
    if sent { let _ = wait.recv_timeout(std::time::Duration::from_secs(1)); }
}
#[macro_export] macro_rules! info { ($a:expr, $($t:tt)*) => { $crate::log::write("info", $a, format_args!($($t)*)) } }
#[macro_export] macro_rules! warn { ($a:expr, $($t:tt)*) => { $crate::log::write("warn", $a, format_args!($($t)*)) } }
#[macro_export] macro_rules! error { ($a:expr, $($t:tt)*) => { $crate::log::write("error", $a, format_args!($($t)*)) } }
