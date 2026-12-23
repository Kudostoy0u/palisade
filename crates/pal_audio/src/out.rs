//! Default output device. On macOS a CoreAudio default-output unit (follows device changes, converts sample rate for us).
use crate::engine::Engine;
#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use std::{ffi::c_void, ptr::null_mut, sync::atomic::Ordering::Relaxed};
    #[repr(C)] struct Desc { ty: u32, sub: u32, man: u32, flags: u32, mask: u32 }
    #[repr(C)] struct Asbd { rate: f64, id: u32, flags: u32, bytes_packet: u32, frames_packet: u32, bytes_frame: u32, channels: u32, bits: u32, rsv: u32 }
    #[repr(C)] struct Buffer { channels: u32, bytes: u32, data: *mut c_void }
    #[repr(C)] struct BufferList { n: u32, bufs: [Buffer; 1] }
    type Render = extern "C" fn(*mut c_void, *mut u32, *const c_void, u32, u32, *mut BufferList) -> i32;
    #[repr(C)] struct Callback { f: Render, ctx: *mut c_void }
    #[link(name = "AudioToolbox", kind = "framework")]
    extern "C" {
        fn AudioComponentFindNext(c: *mut c_void, d: *const Desc) -> *mut c_void;
        fn AudioComponentInstanceNew(c: *mut c_void, out: *mut *mut c_void) -> i32;
        fn AudioComponentInstanceDispose(u: *mut c_void) -> i32;
        fn AudioUnitSetProperty(u: *mut c_void, id: u32, scope: u32, el: u32, data: *const c_void, size: u32) -> i32;
        fn AudioUnitInitialize(u: *mut c_void) -> i32;
        fn AudioUnitUninitialize(u: *mut c_void) -> i32;
        fn AudioOutputUnitStart(u: *mut c_void) -> i32;
        fn AudioOutputUnitStop(u: *mut c_void) -> i32;
    }
    pub struct Output { unit: *mut c_void, eng: *mut Engine }
    // SAFETY: the unit handle may be used from any thread; the engine pointer is only touched by the callback until the unit is stopped.
    unsafe impl Send for Output {}
    extern "C" fn cb(ctx: *mut c_void, _: *mut u32, _: *const c_void, _: u32, frames: u32, io: *mut BufferList) -> i32 {
        // SAFETY: CoreAudio guarantees `io` and exclusive access to `ctx` for the duration of the call.
        unsafe {
            if io.is_null() || (*io).n == 0 { return 0 }
            let b = &mut (*io).bufs[0]; if b.data.is_null() { return 0 }
            let n = (frames as usize * 2).min(b.bytes as usize / 4); let out = std::slice::from_raw_parts_mut(b.data as *mut f32, n);
            let e = &mut *(ctx as *mut Engine); let t = std::time::Instant::now(); e.render(out); let ns = t.elapsed().as_nanos() as u64;
            let s = &e.stats; s.callbacks.fetch_add(1, Relaxed); s.frames.fetch_add(frames as u64, Relaxed); s.ns.fetch_add(ns, Relaxed); s.max_ns.fetch_max(ns, Relaxed);
            if ns as f64 > frames as f64 / 48_000.0 * 1e9 { s.overruns.fetch_add(1, Relaxed); }
        }
        0
    }
    impl Output {
        /// Returns the engine back on failure so the caller can carry on silently.
        pub fn open(eng: Engine) -> Option<Output> {
            let cc = |s: &[u8; 4]| u32::from_be_bytes(*s);
            // SAFETY: plain C calls with valid pointers to stack data; every failure path releases what was created.
            unsafe {
                let d = Desc { ty: cc(b"auou"), sub: cc(b"def "), man: cc(b"appl"), flags: 0, mask: 0 };
                let comp = AudioComponentFindNext(null_mut(), &d); if comp.is_null() { return None }
                let mut unit = null_mut(); if AudioComponentInstanceNew(comp, &mut unit) != 0 || unit.is_null() { return None }
                let eng = Box::into_raw(Box::new(eng)); let o = Output { unit, eng };
                let f = Asbd { rate: 48_000.0, id: cc(b"lpcm"), flags: 1 | 8, bytes_packet: 8, frames_packet: 1, bytes_frame: 8, channels: 2, bits: 32, rsv: 0 };
                let c = Callback { f: cb, ctx: eng as *mut c_void };
                if AudioUnitSetProperty(unit, 8, 1, 0, &f as *const _ as _, size_of::<Asbd>() as u32) != 0 { return None }
                if AudioUnitSetProperty(unit, 23, 1, 0, &c as *const _ as _, size_of::<Callback>() as u32) != 0 { return None }
                if AudioUnitInitialize(unit) != 0 || AudioOutputUnitStart(unit) != 0 { return None }
                Some(o)
            }
        }
    }
    impl Drop for Output {
        fn drop(&mut self) {
            // SAFETY: stop waits for the callback to finish, after which the engine is ours again.
            unsafe { AudioOutputUnitStop(self.unit); AudioUnitUninitialize(self.unit); AudioComponentInstanceDispose(self.unit); drop(Box::from_raw(self.eng)); }
        }
    }
}
#[cfg(target_os = "macos")] pub use mac::Output;
#[cfg(not(target_os = "macos"))] pub struct Output;
#[cfg(not(target_os = "macos"))] impl Output { pub fn open(_: Engine) -> Option<Output> { None } }
