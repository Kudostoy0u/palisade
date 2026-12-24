//! Thread placement. macOS schedules by QoS class: user-interactive threads land on performance cores.
use std::sync::OnceLock;

pub fn boost_current_thread() {
    #[cfg(target_os = "macos")]
    // SAFETY: plain libc call affecting only the calling thread.
    unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0); }
}
/// Small pool for per-frame work. Sized to the performance cores so a join never waits on an efficiency core.
pub fn frame_pool() -> &'static rayon::ThreadPool {
    static P: OnceLock<rayon::ThreadPool> = OnceLock::new();
    P.get_or_init(|| rayon::ThreadPoolBuilder::new().num_threads(perf_cores().clamp(2, 6)).thread_name(|i| format!("frame-{i}"))
        .start_handler(|_| boost_current_thread()).build().expect("frame thread pool"))
}
pub fn perf_cores() -> usize { sysctl_u32(c"hw.perflevel0.physicalcpu").unwrap_or(4) as usize }
#[cfg(not(target_os = "macos"))]
fn sysctl_u32(_: &std::ffi::CStr) -> Option<u32> { None }
#[cfg(target_os = "macos")]
fn sysctl_u32(name: &std::ffi::CStr) -> Option<u32> {
    let mut v = 0u32; let mut n = 4usize;
    // SAFETY: buffer and length describe `v`.
    (unsafe { libc::sysctlbyname(name.as_ptr(), &mut v as *mut u32 as *mut _, &mut n, std::ptr::null_mut(), 0) } == 0).then_some(v)
}
/// Processor time used by this thread so far, in milliseconds.
pub fn cpu_ms() -> f32 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: writes one timespec owned by this frame.
    unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut t) }; (t.tv_sec as f64 * 1e3 + t.tv_nsec as f64 * 1e-6) as f32
}
/// Load average of the last minute, all programs together.
pub fn load() -> f32 { let mut v = [0.0f64; 3]; /* SAFETY: room for the three values asked for. */ let n = unsafe { libc::getloadavg(v.as_mut_ptr(), 3) }; if n > 0 { v[0] as f32 } else { 0.0 } }
/// Resident memory in MB, for leak checks across matches.
#[cfg(not(target_os = "macos"))]
pub fn rss_mb() -> f32 { std::fs::read_to_string("/proc/self/statm").ok().and_then(|s| s.split(' ').nth(1)?.parse::<f32>().ok()).map_or(0.0, |p| p * 4096.0 / 1048576.0) }
#[cfg(target_os = "macos")]
pub fn rss_mb() -> f32 {
    // SAFETY: zeroed POD out-structure with the matching size constant.
    unsafe {
        let mut i: libc::proc_taskinfo = std::mem::zeroed(); let n = std::mem::size_of::<libc::proc_taskinfo>() as i32;
        if libc::proc_pidinfo(libc::getpid(), libc::PROC_PIDTASKINFO, 0, &mut i as *mut _ as *mut _, n) == n { i.pti_resident_size as f32 / 1048576.0 } else { 0.0 }
    }
}
