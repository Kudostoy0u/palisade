//! The default output device. One trait, one file per system, chosen when the program is built; the engine knows none of them.
use crate::engine::Engine;
use std::sync::atomic::Ordering::Relaxed;

/// Plays what the engine renders (48 kHz, stereo, 32-bit float) on the system's default device until it is dropped. None: no device, the game goes on silently.
pub trait Speaker: Sized + Send { fn open(eng: Engine) -> Option<Self>; }

/// One block for the device, with the count of what it cost. Every system's file calls this and nothing else of the engine.
#[cfg_attr(not(unix), allow(dead_code))]
fn fill(e: &mut Engine, out: &mut [f32]) {
    let t = std::time::Instant::now(); e.render(out); let ns = t.elapsed().as_nanos() as u64; let frames = out.len() as u64 / 2;
    let s = &e.stats; s.callbacks.fetch_add(1, Relaxed); s.frames.fetch_add(frames, Relaxed); s.ns.fetch_add(ns, Relaxed); s.max_ns.fetch_max(ns, Relaxed);
    if ns as f64 > frames as f64 / 48_000.0 * 1e9 { s.overruns.fetch_add(1, Relaxed); }
}

#[cfg(target_os = "macos")] mod mac;
#[cfg(target_os = "macos")] pub use mac::Output;
#[cfg(all(unix, not(target_os = "macos")))] mod linux;
#[cfg(all(unix, not(target_os = "macos")))] pub use linux::Output;
#[cfg(not(unix))] pub struct Output;
#[cfg(not(unix))] impl Speaker for Output { fn open(_: Engine) -> Option<Output> { None } }
