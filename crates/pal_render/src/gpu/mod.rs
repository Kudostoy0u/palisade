//! The graphics device as the renderer sees it. Two halves:
//! - this file: plain descriptions (formats, pipelines, passes) and what needs no graphics system (frame counting, ring memory);
//! - `metal.rs` (Mac) and `vulkan.rs` (everywhere else): the same small set of types and calls over a graphics system.
//!
//! The choice is made when the program is compiled, there is no `dyn` in the frame loop. Nothing outside this folder names either.
//! Start reading at [`PassDesc`] and at `CommandList::render_pass` in `metal.rs`.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))] // no window and no upscaler there yet, so some descriptions wait for them
#[cfg(target_os = "macos")]
mod metal;
#[cfg(target_os = "macos")]
pub use metal::*;
#[cfg(not(target_os = "macos"))]
mod vulkan;
#[cfg(not(target_os = "macos"))]
pub use vulkan::*;

use std::sync::{Condvar, Mutex};

// ---------- textures ----------

/// Texel formats in use. The names follow the channel layout; `Srgb` converts on reading and writing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fmt {
    R8,
    Rg8,
    Rgba8,
    Rgba8Srgb,
    Bgra8,
    Rgb10a2,
    Rg11b10f,
    Rg16f,
    Rgba16f,
    R32f,
    Bc5,
    Bc7,
    Bc7Srgb,
    Depth16,
    Depth32f,
}

/// What a texture is made for besides being sampled. `more` carries wishes of the upscaler, see [`Upscaler::usage`].
#[derive(Clone, Copy, Default)]
pub struct Usage {
    /// drawn into by a render pass
    pub target: bool,
    /// written by compute shaders
    pub storage: bool,
    /// lives only inside one render pass and is never stored
    pub tile_only: bool,
    pub more: NativeUsage,
}

#[derive(Clone, Copy)]
pub struct TexDesc {
    pub w: u32,
    pub h: u32,
    /// over 1: a volume
    pub d: u32,
    pub layers: u32,
    pub mips: u32,
    pub fmt: Fmt,
    pub usage: Usage,
    /// an array even with a single layer
    pub array: bool,
}

impl TexDesc {
    pub fn new(w: u32, h: u32, fmt: Fmt) -> Self {
        TexDesc { w: w.max(1), h: h.max(1), d: 1, layers: 1, mips: 1, fmt, usage: Usage::default(), array: false }
    }
    pub fn rt(mut self) -> Self {
        self.usage.target = true;
        self
    }
    pub fn rw(mut self) -> Self {
        self.usage.storage = true;
        self
    }
    pub fn also(mut self, more: NativeUsage) -> Self {
        self.usage.more = more;
        self
    }
    pub fn tile_only(mut self) -> Self {
        self.usage = Usage { target: true, tile_only: true, ..Default::default() };
        self
    }
    pub fn mips(mut self, m: u32) -> Self {
        self.mips = m;
        self
    }
    pub fn layers(mut self, n: u32) -> Self {
        self.layers = n;
        self.array = true;
        self
    }
    pub fn depth3(mut self, d: u32) -> Self {
        self.d = d;
        self
    }
}

/// Number of mip levels down to 1 x 1.
pub fn full_mips(w: u32, h: u32) -> u32 {
    32 - w.max(h).max(1).leading_zeros()
}

// ---------- pipelines ----------

/// The shader files, in the order in which the device compiles them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Module {
    Mesh,
    Terrain,
    Light,
    Trans,
    Post,
    Sky,
    /// the clouds with colours from the frame block instead of the fixed ones of the day
    SkyStaged,
}
pub const MODULES: [Module; 7] = [Module::Mesh, Module::Terrain, Module::Light, Module::Trans, Module::Post, Module::Sky, Module::SkyStaged];

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Blend {
    Off,
    /// src.rgb + dst * (1 - src.a)
    Premul,
    /// straight alpha, dst alpha kept
    Alpha,
}

/// One render pipeline: shader functions, their switches (`consts`: number, value), targets and blending.
#[derive(Clone)]
pub struct Pso {
    pub module: Module,
    pub vs: &'static str,
    /// none: depth only
    pub fs: Option<&'static str>,
    pub consts: Vec<(usize, bool)>,
    pub color: Vec<Fmt>,
    pub depth: Option<Fmt>,
    pub blend: Blend,
    pub label: &'static str,
}

/// Depth test and write. The scene runs with reversed depth (far = 0), shadow maps do not.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum Depth {
    Write,
    Read,
    Always,
    Shadow,
}
pub const DEPTHS: [Depth; 4] = [Depth::Write, Depth::Read, Depth::Always, Depth::Shadow];

/// Which side of a triangle is left out. Counter-clockwise is the front.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cull {
    None,
    Front,
    Back,
}

// ---------- passes ----------

/// What a target holds when the pass begins.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Load {
    /// zero for colours, the given value for depth
    Clear(f64),
    Keep,
    /// every pixel is written anyway
    Any,
}

/// One target of a render pass.
pub struct Target<'a> {
    pub tex: &'a Tex,
    /// layer of an array texture
    pub layer: usize,
    pub load: Load,
    /// false: the contents end with the pass
    pub store: bool,
}

impl<'a> Target<'a> {
    pub fn new(tex: &'a Tex, load: Load) -> Self {
        Target { tex, layer: 0, load, store: true }
    }
}

/// A render pass. `timer`: pass number for [`Timers`].
pub struct PassDesc<'a> {
    pub label: &'a str,
    pub color: &'a [Target<'a>],
    pub depth: Option<Target<'a>>,
    pub timer: Option<usize>,
}

/// Pixels from the top left corner.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rect {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
}

/// One frame for the temporal upscaler. `w`, `h`: the part of the inputs that is filled. `jitter` in pixels of the input.
pub struct UpscaleInput<'a> {
    pub color: &'a Tex,
    pub depth: &'a Tex,
    pub motion: &'a Tex,
    pub reactive: &'a Tex,
    pub out: &'a Tex,
    pub w: u32,
    pub h: u32,
    pub jitter: [f32; 2],
    pub motion_scale: [f32; 2],
    /// the camera jumped: forget the history
    pub reset: bool,
}

// ---------- per-frame ring memory ----------

pub const FRAMES: usize = 3;

/// Bump allocator over one shared buffer per in-flight frame. `begin` grows the buffer if the frame's upper bound needs it.
pub struct Ring {
    bufs: Vec<Buf>,
    cur: usize,
    off: usize,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Span {
    pub off: usize,
    pub cap: usize,
}

impl Ring {
    pub fn new(g: &Gpu, bytes: usize) -> Result<Ring, String> {
        let bufs = (0..FRAMES).map(|_| g.buf(bytes, "ring")).collect::<Result<_, _>>()?;
        Ok(Ring { bufs, cur: 0, off: 0 })
    }
    pub fn begin(&mut self, g: &Gpu, frame: usize, need: usize) -> Result<(), String> {
        self.cur = frame;
        self.off = 0;
        if buf_len(&self.bufs[frame]) < need {
            self.bufs[frame] = g.buf(need * 3 / 2, "ring")?
        }
        Ok(())
    }
    pub fn buf(&self) -> &Buf {
        &self.bufs[self.cur]
    }
    pub fn alloc(&mut self, bytes: usize) -> Span {
        let len = buf_len(self.buf());
        let off = (self.off + 255) & !255;
        let cap = bytes.min(len.saturating_sub(off));
        self.off = off + cap;
        Span { off: off.min(len - 16), cap }
    }
    pub fn push<T: bytemuck::Pod>(&mut self, d: &[T]) -> Span {
        let s = self.alloc(std::mem::size_of_val(d));
        let n = s.cap / std::mem::size_of::<T>().max(1);
        write_buf(self.buf(), s.off, &d[..n.min(d.len())]);
        s
    }
}

// ---------- frames in flight ----------

/// Counts frames in flight (CPU blocks when FRAMES are queued) and collects GPU times from completion handlers.
#[derive(Default)]
pub struct Sync {
    state: Mutex<SyncState>,
    cv: Condvar,
}

#[derive(Default)]
struct SyncState {
    inflight: usize,
    /// Seconds the GPU worked on the latest frame.
    frame: f64,
    end: f64,
    /// GPU start and end (s) of the scene and of the final command list, latest frames
    spans: std::collections::VecDeque<[f64; 4]>,
    open: [f64; 2],
    finished: u64,
    /// Seconds the GPU has worked in all, waiting not counted, and the time up to which that is counted.
    work: f64,
    covered: f64,
    errors: Option<String>,
}

impl Sync {
    fn state(&self) -> std::sync::MutexGuard<'_, SyncState> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn wait_while(&self, busy: impl Fn(&SyncState) -> bool) -> std::sync::MutexGuard<'_, SyncState> {
        let mut s = self.state();
        while busy(&s) {
            s = self.cv.wait(s).unwrap_or_else(|e| e.into_inner())
        }
        s
    }
    pub fn acquire(&self) {
        self.wait_while(|s| s.inflight >= FRAMES).inflight += 1
    }
    /// Waits like `acquire`, but takes nothing.
    pub fn wait_free(&self) {
        drop(self.wait_while(|s| s.inflight >= FRAMES))
    }
    pub fn drain(&self) {
        drop(self.wait_while(|s| s.inflight > 0))
    }
    pub fn abort(&self) {
        let mut s = self.state();
        s.inflight = s.inflight.saturating_sub(1);
        self.cv.notify_all()
    }
    /// Milliseconds the GPU worked on the latest finished frame. Time it shares with the frame before counts for that one, so nothing counts twice.
    pub fn gpu_ms(&self) -> f32 {
        (self.state().frame * 1000.0) as f32
    }
    /// GPU timestamp (seconds) at which the newest finished frame ended, how many have finished, and how long (s) the GPU has worked on them in all.
    pub fn progress(&self) -> (f64, u64, f64) {
        let s = self.state();
        (s.end, s.finished, s.work)
    }
    pub fn take_error(&self) -> Option<String> {
        self.state().errors.take()
    }
    /// End times of the latest frames: back to back, their distances are what a frame really costs (frames overlap, so start-to-end counts work twice).
    pub fn ends(&self) -> Vec<f64> {
        self.state().spans.iter().map(|s| s[3]).collect()
    }
    /// GPU start and end of both command lists of frame number `seq` (counted from 0 in the order of submission), once it has finished.
    pub fn span(&self, seq: u64) -> Option<[f64; 4]> {
        let s = self.state();
        let first = s.finished - s.spans.len() as u64;
        seq.checked_sub(first).and_then(|i| s.spans.get(i as usize).copied())
    }
    /// A command list has finished: `slot` 0 scene, 1 final. `last` releases the frame.
    fn done(&self, _slot: usize, start: f64, end: f64, last: bool, err: Option<String>) {
        let mut s = self.state();
        if !last {
            s.open = [start, end]
        } else {
            if s.spans.len() >= 256 {
                s.spans.pop_front();
            }
            let o = s.open;
            s.spans.push_back([o[0], o[1], start, end]);
            s.finished += 1;
            let before = s.work;
            for (a, b) in [(o[0], o[1]), (start, end)] {
                s.work += (b - a.max(s.covered)).max(0.0);
                s.covered = s.covered.max(b)
            }
            s.frame = s.work - before
        }
        if last && end > s.end {
            s.end = end
        }
        if err.is_some() {
            s.errors = err
        }
        if last {
            s.inflight = s.inflight.saturating_sub(1);
            self.cv.notify_all()
        }
    }
}

/// Number of timed passes, see `PASS_NAMES`.
pub const PASSES: usize = 12;
