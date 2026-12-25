//! Linux: ALSA's "default" device, which PipeWire and PulseAudio answer on a desktop. The library is looked up while running (no package needed to build,
//! no sound instead of no game where it is missing). ALSA has no callback, so a thread renders 10 ms at a time and waits inside `snd_pcm_writei`.
use super::{fill, Speaker};
use crate::engine::Engine;
use std::{ffi::{c_char, c_int, c_long, c_uint, c_ulong, c_void, CStr}, ptr::null_mut, sync::{atomic::{AtomicBool, Ordering::Relaxed}, Arc}, thread::JoinHandle};

type Pcm = *mut c_void;
extern "C" {
    fn dlopen(name: *const c_char, flags: c_int) -> *mut c_void;
    fn dlsym(lib: *mut c_void, name: *const c_char) -> *mut c_void;
}
const NOW: c_int = 2;
const PLAYBACK: c_int = 0;
const FLOAT_LE: c_int = 14;
const INTERLEAVED: c_int = 3;
/// 10 ms per turn, 40 ms in the device: late by less than a picture or two, and safe against a busy machine.
const TURN: usize = 480;
const LATENCY_US: c_uint = 40_000;
#[derive(Clone, Copy)]
struct Alsa {
    open: unsafe extern "C" fn(*mut Pcm, *const c_char, c_int, c_int) -> c_int,
    set: unsafe extern "C" fn(Pcm, c_int, c_int, c_uint, c_uint, c_int, c_uint) -> c_int,
    write: unsafe extern "C" fn(Pcm, *const c_void, c_ulong) -> c_long,
    recover: unsafe extern "C" fn(Pcm, c_int, c_int) -> c_int,
    drop: unsafe extern "C" fn(Pcm) -> c_int,
    close: unsafe extern "C" fn(Pcm) -> c_int,
}
impl Alsa {
    #[allow(clippy::missing_transmute_annotations)] // each field of `Alsa` says the type
    fn load() -> Option<Alsa> {
        // SAFETY: the names and types below are ALSA's own (alsa/pcm.h, unchanged since version 1.0); a missing one ends the search. The library stays loaded.
        unsafe {
            let lib = dlopen(c"libasound.so.2".as_ptr(), NOW); if lib.is_null() { return None }
            macro_rules! f { ($n:literal) => {{ let p = dlsym(lib, $n.as_ptr()); if p.is_null() { return None } std::mem::transmute(p) }} }
            Some(Alsa { open: f!(c"snd_pcm_open"), set: f!(c"snd_pcm_set_params"), write: f!(c"snd_pcm_writei"), recover: f!(c"snd_pcm_recover"), drop: f!(c"snd_pcm_drop"), close: f!(c"snd_pcm_close") })
        }
    }
}
/// The open device, used by one thread at a time.
struct Device { a: Alsa, pcm: Pcm }
// SAFETY: ALSA allows a handle on any thread as long as only one uses it; it moves into the sound thread and stays there.
unsafe impl Send for Device {}
impl Device {
    fn open(name: &CStr) -> Option<Device> {
        let a = Alsa::load()?; let mut pcm = null_mut();
        // SAFETY: `pcm` is written by the call and only used when it succeeded; from then on `Drop` closes it.
        unsafe {
            if (a.open)(&mut pcm, name.as_ptr(), PLAYBACK, 0) < 0 || pcm.is_null() { return None }
            let d = Device { a, pcm }; ((a.set)(pcm, FLOAT_LE, INTERLEAVED, 2, 48_000, 1, LATENCY_US) >= 0).then_some(d)
        }
    }
    /// Plays the whole block. False when the device is gone for good.
    fn play(&mut self, mut block: &[f32]) -> bool {
        let mut tries = 0;
        while !block.is_empty() {
            // SAFETY: the pointer covers `block.len() / 2` frames of two floats.
            let n = unsafe { (self.a.write)(self.pcm, block.as_ptr().cast(), (block.len() / 2) as c_ulong) };
            if n > 0 { block = &block[(n as usize * 2).min(block.len())..]; tries = 0; continue }
            tries += 1;
            // SAFETY: a plain call on the open device: starts it again after a gap or a sleep of the machine.
            if tries > 3 || (n < 0 && unsafe { (self.a.recover)(self.pcm, n as c_int, 1) } < 0) { return false }
        }
        true
    }
}
impl Drop for Device {
    fn drop(&mut self) { /* SAFETY: opened by us, closed once. */ unsafe { (self.a.drop)(self.pcm); (self.a.close)(self.pcm); } }
}

pub struct Output { stop: Arc<AtomicBool>, thread: Option<JoinHandle<()>> }
impl Speaker for Output {
    fn open(eng: Engine) -> Option<Output> { Output::on(c"default", eng) }
}
impl Output {
    fn on(name: &CStr, mut eng: Engine) -> Option<Output> {
        let mut dev = Some(Device::open(name)?); let stop = Arc::new(AtomicBool::new(false)); let end = stop.clone();
        let thread = std::thread::Builder::new().name("sound".into()).spawn(move || {
            let (mut block, mut without) = ([0.0f32; TURN * 2], 0u32);
            while !end.load(Relaxed) {
                fill(&mut eng, &mut block);
                if dev.as_mut().is_some_and(|d| d.play(&block)) { continue }
                // Unplugged or switched. The engine runs on unheard, or every sound of the pause would start at once when the device is back;
                // twice a second the default device is looked for again.
                dev = None; std::thread::sleep(std::time::Duration::from_millis(10)); without += 1; if without % 50 == 0 { dev = Device::open(c"default") }
            }
        }).ok()?;
        Some(Output { stop, thread: Some(thread) })
    }
}
impl Drop for Output {
    fn drop(&mut self) { self.stop.store(true, Relaxed); if let Some(t) = self.thread.take() { let _ = t.join(); } }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// ALSA's "null" device takes everything and plays nothing. Without the library the test has nothing to say.
    #[test]
    fn a_device_takes_blocks() {
        let Some(mut d) = Device::open(c"null") else { eprintln!("no ALSA here, not tested"); return };
        assert!((0..100).all(|_| d.play(&[0.25; TURN * 2])));
    }
    #[test]
    fn an_unknown_device_is_no_sound() { assert!(Device::open(c"palisade_has_no_such_device").is_none()) }
}
