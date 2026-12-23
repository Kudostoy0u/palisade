//! Panic hook: writes a local, human-readable crash report. Nothing is ever sent anywhere.
use crate::paths::Paths;
pub fn install(p: &Paths) {
    let dir = p.logs.clone(); let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let bt = std::backtrace::Backtrace::force_capture();
        let th = std::thread::current(); let name = th.name().unwrap_or("?");
        let mut s = format!("PALISADE {} crash report\nthread: {name}\nwhat: {info}\nmemory: {:.0} MB\n\nbacktrace:\n{bt}\n\nrecent log:\n", env!("CARGO_PKG_VERSION"), crate::threads::rss_mb());
        for l in crate::log::recent() { s.push_str(&l); s.push('\n') }
        let f = dir.join(format!("crash_{}_{}.txt", crate::log::epoch(), std::process::id()));
        if std::fs::write(&f, s).is_ok() { eprintln!("palisade: crash report written to {}", f.display()) }
        prev(info);
    }));
}
/// Best-effort text of a caught panic payload.
pub fn payload(e: &(dyn std::any::Any + Send)) -> String { e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_else(|| "unknown panic".into()) }
