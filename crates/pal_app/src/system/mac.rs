//! macOS. It schedules by QoS class: user-interactive threads land on performance cores.
use super::System;
use std::{io::Write, path::PathBuf, process::{Command, Stdio}};

pub struct Mac;
impl System for Mac {
    fn boost_thread() {
        // SAFETY: plain libc call affecting only the calling thread.
        unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0); }
    }
    /// Runs on efficiency cores and lets every other thread and disk access go first.
    fn yield_thread() {
        // SAFETY: plain libc call affecting only the calling thread.
        unsafe { libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_BACKGROUND, 0); }
    }
    fn fast_cores() -> usize { sysctl_u32(c"hw.perflevel0.physicalcpu").unwrap_or(4) as usize }
    fn chip() -> Option<String> { system_text(c"machdep.cpu.brand_string") }
    fn memory_gb() -> f32 { (system_number(c"hw.memsize") as f64 / 1073741824.0) as f32 }
    fn name() -> String { format!("macOS {}", system_text(c"kern.osproductversion").as_deref().unwrap_or("unknown")) }
    fn gpu_cores() -> Option<u32> {
        use std::ffi::{c_char, c_void};
        #[link(name = "IOKit", kind = "framework")]
        extern "C" {
            fn IOServiceMatching(name: *const c_char) -> *mut c_void;
            fn IOServiceGetMatchingService(port: u32, matching: *mut c_void) -> u32;
            fn IORegistryEntryCreateCFProperty(entry: u32, key: *const c_void, allocator: *const c_void, options: u32) -> *const c_void;
            fn IOObjectRelease(object: u32) -> i32;
        }
        #[link(name = "CoreFoundation", kind = "framework")]
        extern "C" {
            fn CFStringCreateWithCString(allocator: *const c_void, text: *const c_char, encoding: u32) -> *const c_void;
            fn CFGetTypeID(value: *const c_void) -> usize;
            fn CFNumberGetTypeID() -> usize;
            fn CFNumberGetValue(number: *const c_void, kind: isize, out: *mut c_void) -> u8;
            fn CFRelease(value: *const c_void);
        }
        const UTF8: u32 = 0x0800_0100;
        const SINT32: isize = 3;
        // SAFETY: every object is checked before use and released once; the matching dictionary is consumed by IOServiceGetMatchingService.
        unsafe {
            let matching = IOServiceMatching(c"AGXAccelerator".as_ptr()); if matching.is_null() { return None }
            let gpu = IOServiceGetMatchingService(0, matching); if gpu == 0 { return None }
            let key = CFStringCreateWithCString(std::ptr::null(), c"gpu-core-count".as_ptr(), UTF8);
            let value = if key.is_null() { std::ptr::null() } else { IORegistryEntryCreateCFProperty(gpu, key, std::ptr::null(), 0) };
            let mut cores = 0i32;
            let known = !value.is_null() && CFGetTypeID(value) == CFNumberGetTypeID() && CFNumberGetValue(value, SINT32, (&mut cores as *mut i32).cast()) != 0;
            if !value.is_null() { CFRelease(value) }
            if !key.is_null() { CFRelease(key) }
            IOObjectRelease(gpu);
            (known && cores > 0).then_some(cores as u32)
        }
    }
    fn rss_mb() -> f32 {
        // SAFETY: zeroed POD out-structure with the matching size constant.
        unsafe {
            let mut i: libc::proc_taskinfo = std::mem::zeroed(); let n = std::mem::size_of::<libc::proc_taskinfo>() as i32;
            if libc::proc_pidinfo(libc::getpid(), libc::PROC_PIDTASKINFO, 0, &mut i as *mut _ as *mut _, n) == n { i.pti_resident_size as f32 / 1048576.0 } else { 0.0 }
        }
    }
    fn folders(home: PathBuf) -> [PathBuf; 3] {
        let lib = home.join("Library"); [lib.join("Application Support/Palisade"), lib.join("Caches/Palisade"), lib.join("Logs/Palisade")]
    }
    fn show_file(file: &str) -> std::io::Result<()> { Command::new("/usr/bin/open").arg("-R").arg(file).spawn().map(|_| ()) }
    fn copy(text: &str) {
        let Ok(mut c) = Command::new("/usr/bin/pbcopy").stdin(Stdio::piped()).spawn() else { return };
        if let Some(mut i) = c.stdin.take() { let _ = i.write_all(text.as_bytes()); }
        let _ = c.wait();
    }
    fn pasted() -> Option<String> { Command::new("/usr/bin/pbpaste").output().ok().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()) }
    fn alert(title: &str, text: &str) {
        let clean = |s: &str| s.replace(['"', '\\', '\n'], " ");
        let ask = format!("display dialog \"{}\" buttons {{\"Quit\"}} default button 1 with icon stop with title \"{}\"", clean(text), clean(title));
        let _ = Command::new("osascript").args(["-e", &ask]).status();
    }
    fn sysctl_text(name: &std::ffi::CStr) -> Option<String> { system_text(name) }
    fn sysctl_number(name: &std::ffi::CStr) -> u64 { system_number(name) }
}
fn sysctl_u32(name: &std::ffi::CStr) -> Option<u32> {
    let mut v = 0u32; let mut n = 4usize;
    // SAFETY: buffer and length describe `v`.
    (unsafe { libc::sysctlbyname(name.as_ptr(), &mut v as *mut u32 as *mut _, &mut n, std::ptr::null_mut(), 0) } == 0).then_some(v)
}
/// A text the system knows about this Mac: the chip's name, the version of macOS.
fn system_text(name: &std::ffi::CStr) -> Option<String> {
    let mut v = [0u8; 128]; let mut n = v.len();
    // SAFETY: buffer and length describe `v`.
    let ok = unsafe { libc::sysctlbyname(name.as_ptr(), v.as_mut_ptr() as *mut _, &mut n, std::ptr::null_mut(), 0) } == 0;
    ok.then(|| String::from_utf8_lossy(&v[..n.min(v.len())]).trim_end_matches('\0').to_string())
}
/// A 64-bit number the system knows, 0 when it does not.
fn system_number(name: &std::ffi::CStr) -> u64 {
    let mut v = 0u64; let mut n = std::mem::size_of::<u64>();
    // SAFETY: buffer and length describe `v`.
    unsafe { libc::sysctlbyname(name.as_ptr(), &mut v as *mut u64 as *mut _, &mut n, std::ptr::null_mut(), 0) }; v
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The first graphics level of a new player comes from these two; until 24 Dec the game asked the program `sysctl` for them.
    #[test]
    fn chip_and_memory_are_what_sysctl_prints() {
        let ask = |k: &str| { let o = Command::new("/usr/sbin/sysctl").args(["-n", k]).output().unwrap(); String::from_utf8_lossy(&o.stdout).trim().to_string() };
        assert_eq!(Mac::chip().unwrap(), ask("machdep.cpu.brand_string"));
        assert_eq!(Mac::memory_gb(), (ask("hw.memsize").parse::<f64>().unwrap() / 1073741824.0) as f32);
    }
}
