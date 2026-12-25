//! The graphics device over Vulkan 1.3, without a window for now (docs/VULKAN.md, stage 6 brings one).
//! Every `pub` type and function has the same name and meaning as in `metal.rs`; `mod.rs` says what they are for.
//!
//! - `vulkan/device.rs`: device, memory, textures, buffers, submission
//! - `vulkan/bind.rs`: descriptors and small constants, `vulkan/shaders.rs`: pipelines, `vulkan/spirv.rs`: what a shader binds
//! - here: command lists, passes, timestamps
//!
//! Rules that keep it short: every image stays in the layout GENERAL, and one barrier over all memory stands before each pass and each
//! dispatch. The viewport is upside down (negative height), so clip space and winding are those of Metal.
mod bind;
mod device;
mod shaders;
mod spirv;
pub use device::{buf_len, mip_count, read_buf, write_buf, Buf, Tex};
pub use shaders::{Cps, Rps, Shaders};

use super::*;
use ash::vk;
use bind::{Binder, Shared, Stage};
use device::{barrier, Device, ANY};
use std::cell::{Cell, RefCell};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;

/// Wishes of a system's own upscaler: Vulkan has none, see [`Upscaler`].
#[derive(Clone, Copy, Default)]
pub struct NativeUsage;

/// Runs `f`. On the Mac it also frees what the system handed out.
pub fn pool<R>(f: impl FnOnce() -> R) -> R {
    f()
}
/// 0 nominal: other systems do not say.
pub fn thermal_level() -> i32 {
    0
}

// ---------- device ----------

#[derive(Clone)]
pub struct Gpu {
    pub(super) dev: Arc<Device>,
    pub(super) shared: Arc<Shared>,
    lists: Arc<Clock>,
}

impl Gpu {
    pub fn new() -> Result<Gpu, String> {
        let dev = Device::new()?;
        let shared = Arc::new(Shared::new(&dev)?);
        let lists = Arc::new(Clock::new(&dev, LISTS * 2)?);
        Ok(Gpu { dev, shared, lists })
    }
    pub fn tex(&self, d: TexDesc, label: &str) -> Result<Tex, String> {
        self.dev.tex(d, label)
    }
    pub fn buf(&self, len: usize, label: &str) -> Result<Buf, String> {
        self.dev.buf(len.max(16), label)
    }
    pub fn buf_with<T: bytemuck::Pod>(&self, data: &[T], label: &str) -> Result<Buf, String> {
        let b = self.buf(std::mem::size_of_val(data), label)?;
        write_buf(&b, 0, data);
        Ok(b)
    }
    /// Upload tightly packed texel/block rows for every (layer, mip). `block` = (dimension, bytes).
    pub fn upload(&self, t: &Tex, d: TexDesc, data: &[u8], block: (u32, u32), gen_mips: bool) -> Result<(), String> {
        self.dev.upload(t, d, data, block, gen_mips)
    }
    /// The texels of a four-byte texture, row by row, in the texture's own channel order. Waits for the GPU.
    pub fn read(&self, t: &Tex, w: u32, h: u32) -> Result<Vec<[u8; 4]>, String> {
        self.dev.read(t, w, h)
    }
    pub fn commands(&self, label: &str) -> Result<CommandList, String> {
        let binder = Binder::new(self)?;
        let cb = self.dev.begin(label)?;
        let number = self.lists.next.fetch_add(1, Ordering::Relaxed) % LISTS;
        self.lists.start(cb, number * 2, 2);
        self.lists.stamp(cb, number * 2);
        Ok(CommandList {
            gpu: self.clone(),
            cb,
            number,
            binder: RefCell::new(Some(binder)),
            fault: RefCell::default(),
            submitted: Cell::new(false),
        })
    }
}

// ---------- command lists ----------

/// Work for the GPU in the order it was recorded; runs after [`CommandList::submit`].
pub struct CommandList {
    gpu: Gpu,
    cb: vk::CommandBuffer,
    /// its two timestamps in `Gpu::lists`
    number: u32,
    /// taken away by `submit`
    binder: RefCell<Option<Binder>>,
    /// the first thing that went wrong in a call without a result; reported with the frame
    fault: RefCell<Option<String>>,
    submitted: Cell<bool>,
}

/// When pictures appeared on the display: (frame, seconds).
pub type Shown = Arc<Mutex<Vec<(u64, f64)>>>;

impl CommandList {
    fn raw(&self) -> &ash::Device {
        &self.gpu.dev.raw
    }
    fn bind(&self, f: impl FnOnce(&mut Binder)) {
        if let Some(b) = self.binder.borrow_mut().as_mut() {
            f(b)
        }
    }
    /// Descriptors for the next draw or dispatch. `false`: leave it out.
    fn ready(&self, at: vk::PipelineBindPoint, p: &shaders::Pipeline) -> bool {
        let mut b = self.binder.borrow_mut();
        match b.as_mut().map_or(Ok(false), |b| b.flush(self.cb, at, p)) {
            Ok(go) => go,
            Err(e) => {
                self.fault.borrow_mut().get_or_insert(e);
                false
            }
        }
    }

    /// Begins a render pass; `frame` is the slot of the frame in flight. End it with [`RenderPass::end`].
    pub fn render_pass(&self, p: &PassDesc, timers: &mut Timers, frame: usize) -> Result<RenderPass<'_>, String> {
        let named = |e: &str| format!("{}: {e}", p.label);
        let first = p.color.first().or(p.depth.as_ref()).ok_or_else(|| named("no target"))?;
        let (w, h) = (first.tex.desc.w, first.tex.desc.h);
        let color: Result<Vec<_>, _> = p.color.iter().map(|t| attachment(t, false)).collect();
        let color = color.map_err(named)?;
        let depth = p.depth.as_ref().map(|t| attachment(t, true)).transpose().map_err(named)?;
        let area = vk::Rect2D { offset: vk::Offset2D::default(), extent: vk::Extent2D { width: w, height: h } };
        let mut info = vk::RenderingInfo::default().render_area(area).layer_count(1).color_attachments(&color);
        if let Some(d) = &depth {
            info = info.depth_attachment(d)
        }
        barrier(self.raw(), self.cb, ANY, ANY);
        let clock = p.timer.and_then(|pass| timers.begin(self.cb, frame, pass));
        let targets: Vec<&Tex> = p.color.iter().map(|t| t.tex).collect();
        self.bind(|b| {
            b.reset();
            b.tiles(&targets)
        });
        // SAFETY: `info` and the attachments live until the call returns, the caller keeps the textures until the list has finished.
        unsafe { self.raw().cmd_begin_rendering(self.cb, &info) }
        let pass = RenderPass { list: self, pipeline: RefCell::new(None), clock, size: (w, h) };
        pass.start_states();
        Ok(pass)
    }

    /// Begins a compute pass. `timer`: pass number, `None` = not timed.
    pub fn compute_pass(
        &self,
        _label: &str,
        timer: Option<usize>,
        timers: &mut Timers,
        frame: usize,
    ) -> Result<ComputePass<'_>, String> {
        barrier(self.raw(), self.cb, ANY, ANY);
        self.bind(|b| b.reset());
        let clock = timer.and_then(|p| timers.begin(self.cb, frame, p));
        Ok(ComputePass { list: self, clock })
    }

    /// There is no window yet, so there is no [`Picture`] to show.
    pub fn present(&self, d: &Picture, _spacing: f64, _shown: Option<(Shown, u64)>) {
        match *d {}
    }

    /// Hands the work to the GPU. Its duration goes into `slot` of `sync`; `last` releases the frame.
    pub fn submit(self, sync: &Arc<Sync>, slot: usize, last: bool) {
        // the processor reads some buffers afterwards
        barrier(self.raw(), self.cb, ANY, (vk::PipelineStageFlags2::HOST, vk::AccessFlags2::HOST_READ));
        self.gpu.lists.stamp(self.cb, self.number * 2 + 1);
        let (sync, clock, at) = (sync.clone(), self.gpu.lists.clone(), self.number * 2);
        let (binder, fault) = (self.binder.take(), self.fault.take());
        let done = move |e: Option<String>| {
            let [start, end] = if e.is_none() { clock.seconds::<2>(at) } else { [0.0; 2] };
            if let Some(b) = binder {
                b.give_back()
            }
            sync.done(slot, start, end, last, e.or(fault))
        };
        self.submitted.set(true);
        // An error is not lost: `done` gets it, it is called in every case.
        let _ = self.gpu.dev.submit(self.cb, Box::new(done));
    }
}

impl Drop for CommandList {
    fn drop(&mut self) {
        if !self.submitted.get() {
            self.gpu.dev.cancel(self.cb)
        }
    }
}

fn attachment<'a>(t: &Target, depth: bool) -> Result<vk::RenderingAttachmentInfo<'a>, &'static str> {
    let view = t.tex.targets.get(t.layer).ok_or("a texture that is no target")?;
    let (load, clear) = match t.load {
        Load::Clear(v) => (vk::AttachmentLoadOp::CLEAR, v as f32),
        Load::Keep => (vk::AttachmentLoadOp::LOAD, 0.0),
        Load::Any => (vk::AttachmentLoadOp::DONT_CARE, 0.0),
    };
    let store = if t.store { vk::AttachmentStoreOp::STORE } else { vk::AttachmentStoreOp::DONT_CARE };
    let value = if depth {
        vk::ClearValue { depth_stencil: vk::ClearDepthStencilValue { depth: clear, stencil: 0 } }
    } else {
        vk::ClearValue::default()
    };
    let a = vk::RenderingAttachmentInfo::default().image_view(*view).image_layout(vk::ImageLayout::GENERAL);
    Ok(a.load_op(load).store_op(store).clear_value(value))
}

/// Records draws. Slot numbers are the ones in the shaders: `v..` for the vertex, `f..` for the fragment stage, `b` buffer, `t` texture.
pub struct RenderPass<'a> {
    list: &'a CommandList,
    pipeline: RefCell<Option<Rps>>,
    clock: Option<Stop>,
    size: (u32, u32),
}

// SAFETY (all unsafe calls in this impl): the command buffer is being recorded inside a render pass; ranges come from the renderer's own
// tables; the renderer keeps what it binds until the frame has finished.
impl RenderPass<'_> {
    /// What Metal sets by itself at the beginning of a pass.
    fn start_states(&self) {
        let (raw, cb) = (self.list.raw(), self.list.cb);
        self.viewport(self.size.0, self.size.1);
        self.scissor(Rect { x: 0, y: 0, w: self.size.0 as usize, h: self.size.1 as usize });
        self.depth(Depth::Always);
        self.cull(Cull::None);
        unsafe {
            raw.cmd_set_depth_bias_enable(cb, false);
            raw.cmd_set_depth_bias(cb, 0.0, 0.0, 0.0);
            self.list.gpu.dev.state3.cmd_set_depth_clamp_enable(cb, false)
        }
    }

    pub fn pipeline(&self, p: &Rps) {
        if p.raw != vk::Pipeline::null() {
            unsafe { self.list.raw().cmd_bind_pipeline(self.list.cb, vk::PipelineBindPoint::GRAPHICS, p.raw) }
        }
        self.pipeline.replace(Some(p.clone()));
    }
    pub fn depth(&self, d: Depth) {
        use vk::CompareOp as Op;
        let (test, write) = match d {
            Depth::Write => (Op::GREATER, true),
            Depth::Read => (Op::GREATER_OR_EQUAL, false),
            Depth::Always => (Op::ALWAYS, false),
            Depth::Shadow => (Op::LESS_OR_EQUAL, true),
        };
        let (raw, cb) = (self.list.raw(), self.list.cb);
        unsafe {
            raw.cmd_set_depth_test_enable(cb, d != Depth::Always);
            raw.cmd_set_depth_write_enable(cb, write);
            raw.cmd_set_depth_compare_op(cb, test)
        }
    }
    pub fn cull(&self, c: Cull) {
        let mode = match c {
            Cull::None => vk::CullModeFlags::NONE,
            Cull::Front => vk::CullModeFlags::FRONT,
            Cull::Back => vk::CullModeFlags::BACK,
        };
        unsafe { self.list.raw().cmd_set_cull_mode(self.list.cb, mode) }
    }
    /// From here to the end of the pass, what lies before the near or behind the far plane is flattened onto it instead of cut off.
    pub fn depth_clamp(&self) {
        unsafe { self.list.gpu.dev.state3.cmd_set_depth_clamp_enable(self.list.cb, true) }
    }
    pub fn depth_bias(&self, bias: f32, slope: f32, clamp: f32) {
        let (raw, cb) = (self.list.raw(), self.list.cb);
        unsafe {
            raw.cmd_set_depth_bias_enable(cb, true);
            raw.cmd_set_depth_bias(cb, bias, clamp, slope)
        }
    }
    pub fn viewport(&self, w: u32, h: u32) {
        let (w, h) = (w as f32, h as f32);
        let v = vk::Viewport { x: 0.0, y: h, width: w, height: -h, min_depth: 0.0, max_depth: 1.0 };
        unsafe { self.list.raw().cmd_set_viewport(self.list.cb, 0, &[v]) }
    }
    pub fn scissor(&self, r: Rect) {
        let r = vk::Rect2D {
            offset: vk::Offset2D { x: r.x as i32, y: r.y as i32 },
            extent: vk::Extent2D { width: r.w as u32, height: r.h as u32 },
        };
        unsafe { self.list.raw().cmd_set_scissor(self.list.cb, 0, &[r]) }
    }
    pub fn vb(&self, i: usize, b: &Buf, o: usize) {
        self.list.bind(|x| x.buffer(Stage::Vertex, i, b, o))
    }
    pub fn fb(&self, i: usize, b: &Buf, o: usize) {
        self.list.bind(|x| x.buffer(Stage::Fragment, i, b, o))
    }
    pub fn vt(&self, i: usize, t: &Tex) {
        self.list.bind(|x| x.texture(Stage::Vertex, i, t))
    }
    pub fn ft(&self, i: usize, t: &Tex) {
        self.list.bind(|x| x.texture(Stage::Fragment, i, t))
    }
    /// A few constants, copied into the command list.
    pub fn vbytes<T: bytemuck::Pod>(&self, i: usize, v: &T) {
        self.list.bind(|x| x.bytes(Stage::Vertex, i, bytemuck::bytes_of(v)))
    }
    pub fn fbytes<T: bytemuck::Pod>(&self, i: usize, v: &T) {
        self.list.bind(|x| x.bytes(Stage::Fragment, i, bytemuck::bytes_of(v)))
    }

    /// Calls `draw(first instance, instances)`. Shaders that read colour targets of this pass see what earlier draws wrote only after a
    /// barrier, so their instances are drawn one by one.
    fn draw(&self, n: u32, base: u32, draw: impl Fn(u32, u32)) {
        let p = self.pipeline.borrow();
        let Some(p) = p.as_ref().filter(|_| n > 0) else { return };
        if !self.list.ready(vk::PipelineBindPoint::GRAPHICS, p) {
            return;
        }
        if !p.reads_tile {
            return draw(base, n);
        }
        for i in base..base + n {
            self.tile_barrier();
            draw(i, 1)
        }
    }
    fn tile_barrier(&self) {
        use vk::{AccessFlags2 as A, PipelineStageFlags2 as S};
        let b = [vk::MemoryBarrier2::default()
            .src_stage_mask(S::COLOR_ATTACHMENT_OUTPUT)
            .src_access_mask(A::COLOR_ATTACHMENT_WRITE)
            .dst_stage_mask(S::FRAGMENT_SHADER | S::COLOR_ATTACHMENT_OUTPUT)
            .dst_access_mask(A::INPUT_ATTACHMENT_READ | A::COLOR_ATTACHMENT_READ | A::COLOR_ATTACHMENT_WRITE)];
        let info = vk::DependencyInfo::default().dependency_flags(vk::DependencyFlags::BY_REGION).memory_barriers(&b);
        unsafe { self.list.raw().cmd_pipeline_barrier2(self.list.cb, &info) }
    }
    /// One triangle that covers the screen.
    pub fn tri(&self) {
        self.range(0, 3)
    }
    pub fn range(&self, first: usize, count: usize) {
        let (raw, cb) = (self.list.raw(), self.list.cb);
        self.draw(1, 0, |i, n| unsafe { raw.cmd_draw(cb, count as u32, n, first as u32, i) })
    }
    pub fn inst(&self, verts: usize, n: usize, base: usize) {
        let (raw, cb) = (self.list.raw(), self.list.cb);
        self.draw(n as u32, base as u32, |i, n| unsafe { raw.cmd_draw(cb, verts as u32, n, 0, i) })
    }
    /// 32-bit indices; the shader sees instance numbers that include `base_i`.
    pub fn indexed(&self, ib: &Buf, first: u32, count: u32, base_v: u32, n: u32, base_i: u32) {
        let (raw, cb) = (self.list.raw(), self.list.cb);
        self.draw(n, base_i, |i, n| unsafe {
            raw.cmd_bind_index_buffer(cb, ib.raw, 0, vk::IndexType::UINT32);
            raw.cmd_draw_indexed(cb, count, n, first, base_v as i32, i)
        })
    }
    pub fn end(self) {
        unsafe { self.list.raw().cmd_end_rendering(self.list.cb) }
        if let Some(c) = &self.clock {
            c.stop(self.list.cb)
        }
    }
}

/// Records compute work.
pub struct ComputePass<'a> {
    list: &'a CommandList,
    clock: Option<Stop>,
}

impl ComputePass<'_> {
    pub fn b(&self, i: usize, b: &Buf, o: usize) {
        self.list.bind(|x| x.buffer(Stage::Vertex, i, b, o))
    }
    pub fn t(&self, i: usize, t: &Tex) {
        self.list.bind(|x| x.texture(Stage::Vertex, i, t))
    }
    pub fn bytes<T: bytemuck::Pod>(&self, i: usize, v: &T) {
        self.list.bind(|x| x.bytes(Stage::Vertex, i, bytemuck::bytes_of(v)))
    }
    /// Runs the shader for `w` x `h` points, in groups of 8 x 8. It sees everything that ran before it.
    pub fn run(&self, p: &Cps, w: u32, h: u32) {
        let (raw, cb, at) = (self.list.raw(), self.list.cb, vk::PipelineBindPoint::COMPUTE);
        if w * h == 0 || !self.list.ready(at, p) {
            return;
        }
        barrier(raw, cb, ANY, ANY);
        // SAFETY: the command buffer is being recorded outside of a render pass; `ready` has bound what the pipeline wants.
        unsafe {
            raw.cmd_bind_pipeline(cb, at, p.raw);
            raw.cmd_dispatch(cb, w.div_ceil(8), h.div_ceil(8), 1)
        }
    }
    pub fn end(self) {
        if let Some(c) = &self.clock {
            c.stop(self.list.cb)
        }
    }
}

// ---------- window ----------

/// The pictures of the game's window. Not there yet: [`WindowSurface::acquire`] never has one.
pub struct WindowSurface;
/// One picture of the window. There is none, so no value of this type exists.
pub enum Picture {}

impl WindowSurface {
    pub const FORMAT: Fmt = Fmt::Bgra8;
    pub fn new(_: &Gpu) -> WindowSurface {
        WindowSurface
    }
    pub fn raw(&self) -> *mut std::ffi::c_void {
        std::ptr::null_mut()
    }
    pub fn set_vsync(&self, _on: bool) {}
    pub fn resize(&self, _w: u32, _h: u32) {}
    pub fn acquire(&self) -> Option<Picture> {
        None
    }
}

impl Picture {
    pub fn texture(&self) -> Tex {
        match *self {}
    }
}

// ---------- temporal upscaling ----------

/// The system has none; the renderer uses its own `taa_cs`. No value of this type exists.
pub enum Upscaler {}

/// What the textures of the upscaler must allow; empty without one.
#[derive(Clone, Copy, Default)]
pub struct UpscaleUsage {
    pub color: NativeUsage,
    pub motion: NativeUsage,
    pub depth: NativeUsage,
    pub reactive: NativeUsage,
    pub out: NativeUsage,
}

impl Upscaler {
    pub fn new(_: &Gpu, _from: (u32, u32), _to: (u32, u32), _hdr: Fmt) -> Option<Upscaler> {
        None
    }
    pub fn usage(&self) -> UpscaleUsage {
        match *self {}
    }
    pub fn run(&self, _: &CommandList, _: &UpscaleInput) {
        match *self {}
    }
}

// ---------- timestamps ----------

/// Command lists whose start and end are kept at the same time; more than can be in flight.
const LISTS: u32 = 64;

/// A row of timestamps on the GPU. Does nothing on a card without them.
struct Clock {
    dev: Arc<Device>,
    pool: vk::QueryPool,
    /// number of the next command list
    next: AtomicU32,
}

impl Clock {
    fn new(dev: &Arc<Device>, count: u32) -> Result<Clock, String> {
        let info = vk::QueryPoolCreateInfo::default().query_type(vk::QueryType::TIMESTAMP).query_count(count);
        let mut pool = vk::QueryPool::null();
        if dev.tick_ns > 0.0 {
            // SAFETY: a complete description; destroyed in `drop`.
            pool = unsafe { dev.raw.create_query_pool(&info, None) }.map_err(|e| format!("timestamps: {e}"))?
        }
        Ok(Clock { dev: dev.clone(), pool, next: AtomicU32::new(0) })
    }
    fn on(&self) -> bool {
        self.pool != vk::QueryPool::null()
    }
    /// Makes `count` entries empty. Outside of a render pass.
    fn start(&self, cb: vk::CommandBuffer, first: u32, count: u32) {
        if self.on() {
            // SAFETY: numbers below the size of the pool; earlier users of these entries have finished.
            unsafe { self.dev.raw.cmd_reset_query_pool(cb, self.pool, first, count) }
        }
    }
    /// The time when everything recorded so far has finished.
    fn stamp(&self, cb: vk::CommandBuffer, i: u32) {
        if self.on() {
            // SAFETY: as above, and `start` has emptied the entry.
            unsafe { self.dev.raw.cmd_write_timestamp2(cb, vk::PipelineStageFlags2::ALL_COMMANDS, self.pool, i) }
        }
    }
    /// Entries from `first` on in seconds; zeros when they are not there. The command list must have finished.
    fn seconds<const N: usize>(&self, first: u32) -> [f64; N] {
        let mut t = [0u64; N];
        let wide = vk::QueryResultFlags::TYPE_64;
        // SAFETY: `t` has room for the results; without WAIT the call returns at once.
        let got = self.on() && unsafe { self.dev.raw.get_query_pool_results(self.pool, first, &mut t, wide) }.is_ok();
        if got { t.map(|t| t as f64 * self.dev.tick_ns as f64 * 1e-9) } else { [0.0; N] }
    }
}

impl Drop for Clock {
    fn drop(&mut self) {
        // SAFETY: destroyed once; command lists hold an Arc of it until they have finished, the renderer waits before it drops its timers.
        unsafe { self.dev.raw.destroy_query_pool(self.pool, None) }
    }
}

/// Writes the end of a pass.
struct Stop {
    clock: Arc<Clock>,
    at: u32,
}
impl Stop {
    fn stop(&self, cb: vk::CommandBuffer) {
        self.clock.stamp(cb, self.at)
    }
}

/// GPU time of each pass. A pass has one start and one end here, not one for each stage as on Apple's chips.
pub struct Timers {
    clock: Option<Arc<Clock>>,
    used: [u16; FRAMES],
    /// smoothed milliseconds per pass
    pub ms: [f32; PASSES],
    /// timestamps (ms) of the latest resolved frame: vertex start and end, fragment start and end; a render pass only fills the last two
    pub raw: Vec<[f64; 4]>,
}

impl Timers {
    pub fn new(g: &Gpu) -> Timers {
        let clock = Clock::new(&g.dev, (FRAMES * PASSES * 2) as u32).ok().map(Arc::new);
        Timers { clock, used: [0; FRAMES], ms: [0.0; PASSES], raw: vec![[0.0; 4]; PASSES] }
    }
    fn begin(&mut self, cb: vk::CommandBuffer, frame: usize, pass: usize) -> Option<Stop> {
        let clock = self.clock.clone().filter(|_| pass < PASSES)?;
        *self.used.get_mut(frame)? |= 1 << pass;
        let at = ((frame * PASSES + pass) * 2) as u32;
        clock.start(cb, at, 2);
        clock.stamp(cb, at);
        Some(Stop { clock, at: at + 1 })
    }
    /// Read results of a frame slot whose command lists have completed. `render_mask` = passes with a fragment stage.
    pub fn resolve(&mut self, frame: usize, render_mask: u16) {
        let Some(clock) = &self.clock else { return };
        let Some(used) = self.used.get_mut(frame).map(std::mem::take).filter(|u| *u != 0) else { return };
        for (p, (raw, ms)) in self.raw.iter_mut().zip(&mut self.ms).enumerate() {
            let at = ((frame * PASSES + p) * 2) as u32;
            let [a, b] = if used >> p & 1 == 1 { clock.seconds::<2>(at).map(|s| s * 1e3) } else { [0.0; 2] };
            *raw = if render_mask >> p & 1 == 1 { [0.0, 0.0, a, b] } else { [a, b, 0.0, 0.0] };
            let now = if b > a && b - a < 200.0 { (b - a) as f32 } else { 0.0 };
            *ms = if *ms == 0.0 { now } else { *ms * 0.9 + now * 0.1 }
        }
    }
}
