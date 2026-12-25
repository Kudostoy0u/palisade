//! Thread placement and what the machine says about itself. How each system does it: `system.rs`.
use crate::system::{Here, System};
use std::sync::OnceLock;

pub fn boost_current_thread() { Here::boost_thread() }
/// For work that may take its time: runs on efficiency cores and lets every other thread and disk access go first.
pub fn yield_current_thread() { Here::yield_thread() }
/// Small pool for per-frame work. Sized to the performance cores so a join never waits on an efficiency core.
pub fn frame_pool() -> &'static rayon::ThreadPool {
    static P: OnceLock<rayon::ThreadPool> = OnceLock::new();
    P.get_or_init(|| rayon::ThreadPoolBuilder::new().num_threads(perf_cores().clamp(2, 6)).thread_name(|i| format!("frame-{i}"))
        .start_handler(|_| boost_current_thread()).build().expect("frame thread pool"))
}
pub fn perf_cores() -> usize { Here::fast_cores() }
/// A text macOS knows under this name, None elsewhere. `System` in system.rs has what other systems know too.
pub fn system_text(name: &std::ffi::CStr) -> Option<String> { Here::sysctl_text(name) }
/// A 64-bit number macOS knows under this name, 0 elsewhere.
pub fn system_number(name: &std::ffi::CStr) -> u64 { Here::sysctl_number(name) }
/// Does a process with this number exist, no matter whose?
pub fn alive(pid: u32) -> bool {
    let Ok(pid) = i32::try_from(pid) else { return false };
    // SAFETY: signal 0 only asks, nothing is sent.
    pid > 0 && (unsafe { libc::kill(pid, 0) } == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM))
}
/// Processor time used by this thread so far, in milliseconds.
pub fn cpu_ms() -> f32 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: writes one timespec owned by this frame.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }; (t.tv_sec as f64 * 1e3 + t.tv_nsec as f64 * 1e-6) as f32
}
/// Load average of the last minute, all programs together.
pub fn load() -> f32 { let mut v = [0.0f64; 3]; /* SAFETY: room for the three values asked for. */ let n = unsafe { libc::getloadavg(v.as_mut_ptr(), 3) }; if n > 0 { v[0] as f32 } else { 0.0 } }
/// How many graphics cores this machine has; None when the system does not say.
pub fn gpu_cores() -> Option<u32> { Here::gpu_cores() }
/// Resident memory in MB, for leak checks across matches.
pub fn rss_mb() -> f32 { Here::rss_mb() }
