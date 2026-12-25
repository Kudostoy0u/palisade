//! The graphics device over Apple's Metal: resources, command lists, passes, the window's layer, MetalFX and GPU timestamps.
//! Every type and function here that is `pub` has the same name and meaning on every graphics system; see `mod.rs`.
//! Shaders and pipelines are in `metal/shaders.rs`.
mod shaders;
pub use shaders::Shaders;

use super::*;
use objc2::rc::{autoreleasepool, Retained};
use objc2::runtime::ProtocolObject;
use objc2_core_foundation::CGSize;
use objc2_foundation::{NSRange, NSString};
use objc2_metal::*;
use objc2_metal_fx::*;
use objc2_quartz_core::{CAMetalDrawable, CAMetalLayer};
use std::ptr::NonNull;
use std::sync::Arc;

type Obj<T> = Retained<ProtocolObject<T>>;
pub type Tex = Obj<dyn MTLTexture>;
pub type Buf = Obj<dyn MTLBuffer>;
/// a render pipeline
pub type Rps = Obj<dyn MTLRenderPipelineState>;
/// a compute pipeline
pub type Cps = Obj<dyn MTLComputePipelineState>;
type CommandBuffer = ProtocolObject<dyn MTLCommandBuffer>;

fn ns(s: &str) -> Retained<NSString> {
    NSString::from_str(s)
}
fn size(w: u32, h: u32, d: u32) -> MTLSize {
    MTLSize { width: w as usize, height: h as usize, depth: d as usize }
}
const ORIGIN: MTLOrigin = MTLOrigin { x: 0, y: 0, z: 0 };

fn native(f: Fmt) -> MTLPixelFormat {
    use MTLPixelFormat as F;
    match f {
        Fmt::R8 => F::R8Unorm,
        Fmt::Rg8 => F::RG8Unorm,
        Fmt::Rgba8 => F::RGBA8Unorm,
        Fmt::Rgba8Srgb => F::RGBA8Unorm_sRGB,
        Fmt::Bgra8 => F::BGRA8Unorm,
        Fmt::Rgb10a2 => F::RGB10A2Unorm,
        Fmt::Rg11b10f => F::RG11B10Float,
        Fmt::Rg16f => F::RG16Float,
        Fmt::Rgba16f => F::RGBA16Float,
        Fmt::R32f => F::R32Float,
        Fmt::Bc5 => F::BC5_RGUnorm,
        Fmt::Bc7 => F::BC7_RGBAUnorm,
        Fmt::Bc7Srgb => F::BC7_RGBAUnorm_sRGB,
        Fmt::Depth16 => F::Depth16Unorm,
        Fmt::Depth32f => F::Depth32Float,
    }
}

/// Texture uses that only MetalFX knows by name.
#[derive(Clone, Copy)]
pub struct NativeUsage(MTLTextureUsage);
impl Default for NativeUsage {
    fn default() -> Self {
        NativeUsage(MTLTextureUsage::Unknown)
    }
}

/// Runs `f` and frees at once what the system handed out during it. One frame = one call.
pub fn pool<R>(f: impl FnOnce() -> R) -> R {
    autoreleasepool(|_| f())
}
/// macOS: 0 nominal, 1 fair, 2 serious, 3 critical.
pub fn thermal_level() -> i32 {
    objc2_foundation::NSProcessInfo::processInfo().thermalState().0 as i32
}

// ---------- device ----------

#[derive(Clone)]
pub struct Gpu {
    dev: Obj<dyn MTLDevice>,
    queue: Obj<dyn MTLCommandQueue>,
    states: Arc<States>,
}

/// Fixed states that every render pass uses.
struct States {
    /// in the order of [`DEPTHS`]
    depth: Vec<Obj<dyn MTLDepthStencilState>>,
    /// for shaders made by Slang; empty while the hand-written ones are used, which carry their own
    samplers: Vec<Obj<dyn MTLSamplerState>>,
}

impl Gpu {
    pub fn new() -> Result<Gpu, String> {
        let dev = MTLCreateSystemDefaultDevice().ok_or("no Metal device")?;
        if !dev.supportsBCTextureCompression() {
            return Err("GPU lacks BC texture support".into());
        }
        let queue = dev.newCommandQueue().ok_or("no command queue")?;
        queue.setLabel(Some(&ns("palisade")));
        let depth = DEPTHS.iter().map(|&d| depth_state(&dev, d)).collect::<Result<_, _>>()?;
        let samplers = if shaders::slang_folder().is_some() { shaders::samplers(&dev)? } else { vec![] };
        Ok(Gpu { dev, queue, states: Arc::new(States { depth, samplers }) })
    }

    pub fn tex(&self, d: TexDesc, label: &str) -> Result<Tex, String> {
        let mut usage = d.usage.more.0;
        if !d.usage.tile_only {
            usage |= MTLTextureUsage::ShaderRead
        }
        if d.usage.target {
            usage |= MTLTextureUsage::RenderTarget
        }
        if d.usage.storage {
            usage |= MTLTextureUsage::ShaderWrite
        }
        let kind = if d.d > 1 {
            MTLTextureType::Type3D
        } else if d.array {
            MTLTextureType::Type2DArray
        } else {
            MTLTextureType::Type2D
        };
        let t = MTLTextureDescriptor::new();
        t.setTextureType(kind);
        t.setPixelFormat(native(d.fmt));
        // SAFETY: all values are in Metal's documented ranges (dimensions clamped >= 1 by TexDesc::new).
        unsafe {
            t.setWidth(d.w as usize);
            t.setHeight(d.h as usize);
            t.setDepth(d.d as usize);
            t.setMipmapLevelCount(d.mips as usize);
            t.setArrayLength(d.layers as usize);
        }
        t.setUsage(usage);
        t.setStorageMode(if d.usage.tile_only { MTLStorageMode::Memoryless } else { MTLStorageMode::Private });
        let r = self.dev.newTextureWithDescriptor(&t).ok_or_else(|| format!("texture {label} {}x{} failed", d.w, d.h))?;
        r.setLabel(Some(&ns(label)));
        Ok(r)
    }

    pub fn buf(&self, len: usize, label: &str) -> Result<Buf, String> {
        let shared = MTLResourceOptions::StorageModeShared;
        let b = self.dev.newBufferWithLength_options(len.max(16), shared).ok_or_else(|| format!("buffer {label} ({len} B) failed"))?;
        b.setLabel(Some(&ns(label)));
        Ok(b)
    }
    pub fn buf_with<T: bytemuck::Pod>(&self, data: &[T], label: &str) -> Result<Buf, String> {
        let b = self.buf(std::mem::size_of_val(data), label)?;
        write_buf(&b, 0, data);
        Ok(b)
    }

    /// Upload tightly packed texel/block rows for every (layer, mip) from one staging buffer. `block` = (dimension, bytes).
    pub fn upload(&self, t: &Tex, d: TexDesc, data: &[u8], block: (u32, u32), gen_mips: bool) -> Result<(), String> {
        let staging = self.buf_with(data, "staging")?;
        let cb = self.command_buffer("upload")?;
        let e = cb.blitCommandEncoder().ok_or("blit encoder")?;
        let mut off = 0usize;
        for l in 0..d.layers {
            for m in 0..if gen_mips { 1 } else { d.mips } {
                let (w, h) = ((d.w >> m).max(1), (d.h >> m).max(1));
                let row = (w.div_ceil(block.0) * block.1) as usize;
                let slice = row * h.div_ceil(block.0) as usize;
                if off + slice * d.d as usize > data.len() {
                    return Err(format!("texture data too short: layer {l} mip {m}"));
                }
                // SAFETY: ranges were just checked against the staging buffer; texture region is the full mip.
                unsafe {
                    e.copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(
                        &staging, off, row, slice, size(w, h, d.d), t, l as usize, m as usize, ORIGIN,
                    )
                };
                off += slice * d.d as usize;
            }
        }
        if gen_mips && d.mips > 1 {
            e.generateMipmapsForTexture(t)
        }
        e.endEncoding();
        cb.commit();
        cb.waitUntilCompleted();
        Ok(())
    }

    /// The texels of a four-byte texture, row by row, in the texture's own channel order. Waits for the GPU.
    pub fn read(&self, t: &Tex, w: u32, h: u32) -> Result<Vec<[u8; 4]>, String> {
        let row = w as usize * 4;
        let b = self.buf(row * h as usize, "readback")?;
        let cb = self.command_buffer("readback")?;
        let e = cb.blitCommandEncoder().ok_or("blit")?;
        // SAFETY: buffer sized for the whole texture.
        unsafe {
            e.copyFromTexture_sourceSlice_sourceLevel_sourceOrigin_sourceSize_toBuffer_destinationOffset_destinationBytesPerRow_destinationBytesPerImage(
                t, 0, 0, ORIGIN, size(w, h, 1), &b, 0, row, row * h as usize,
            )
        };
        e.endEncoding();
        cb.commit();
        cb.waitUntilCompleted();
        let mut px = vec![[0u8; 4]; w as usize * h as usize];
        read_buf(&b, &mut px);
        Ok(px)
    }

    fn command_buffer(&self, label: &str) -> Result<Retained<CommandBuffer>, String> {
        let c = self.queue.commandBuffer().ok_or("no command buffer")?;
        c.setLabel(Some(&ns(label)));
        Ok(c)
    }
    pub fn commands(&self, label: &str) -> Result<CommandList, String> {
        Ok(CommandList { cb: self.command_buffer(label)?, states: self.states.clone() })
    }
}

fn depth_state(dev: &ProtocolObject<dyn MTLDevice>, d: Depth) -> Result<Obj<dyn MTLDepthStencilState>, String> {
    use MTLCompareFunction as Cf;
    let (test, write) = match d {
        Depth::Write => (Cf::Greater, true),
        Depth::Read => (Cf::GreaterEqual, false),
        Depth::Always => (Cf::Always, false),
        Depth::Shadow => (Cf::LessEqual, true),
    };
    let s = MTLDepthStencilDescriptor::new();
    s.setDepthCompareFunction(test);
    s.setDepthWriteEnabled(write);
    dev.newDepthStencilStateWithDescriptor(&s).ok_or("depth state".into())
}

pub fn buf_len(b: &Buf) -> usize {
    b.length()
}
pub fn tex_width(t: &Tex) -> u32 {
    t.width() as u32
}
pub fn mip_count(t: &Tex) -> u32 {
    t.mipmapLevelCount() as u32
}
pub fn read_buf<T: bytemuck::Pod>(b: &Buf, out: &mut [T]) {
    let d: &mut [u8] = bytemuck::cast_slice_mut(out);
    let n = d.len().min(b.length());
    // SAFETY: shared-storage buffer, range clamped to its length; callers drain the GPU first.
    unsafe { std::ptr::copy_nonoverlapping(b.contents().as_ptr() as *const u8, d.as_mut_ptr(), n) }
}
/// Copy into a shared buffer. Panics never: silently truncates (callers size the buffer first).
pub fn write_buf<T: bytemuck::Pod>(b: &Buf, off: usize, data: &[T]) {
    let src: &[u8] = bytemuck::cast_slice(data);
    let n = src.len().min(b.length().saturating_sub(off));
    debug_assert!(n == src.len());
    // SAFETY: shared-storage buffer, range clamped to its length; caller guarantees the GPU is not reading this range.
    unsafe { std::ptr::copy_nonoverlapping(src.as_ptr(), (b.contents().as_ptr() as *mut u8).add(off), n) }
}

// ---------- command lists ----------

/// Work for the GPU in the order it was recorded; runs after [`CommandList::submit`].
pub struct CommandList {
    cb: Retained<CommandBuffer>,
    states: Arc<States>,
}

/// When pictures appeared on the display: (frame, seconds).
pub type Shown = Arc<Mutex<Vec<(u64, f64)>>>;

impl CommandList {
    /// Begins a render pass; `frame` is the slot of the frame in flight. End it with [`RenderPass::end`].
    pub fn render_pass(&self, p: &PassDesc, timers: &mut Timers, frame: usize) -> Result<RenderPass, String> {
        let d = MTLRenderPassDescriptor::new();
        for (i, t) in p.color.iter().enumerate() {
            // SAFETY: at most 8 attachments are ever described.
            let a = unsafe { d.colorAttachments().objectAtIndexedSubscript(i) };
            attach(&a, t);
            a.setClearColor(MTLClearColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.0 });
        }
        if let Some(t) = &p.depth {
            let a = d.depthAttachment();
            attach(&a, t);
            if let Load::Clear(v) = t.load {
                a.setClearDepth(v)
            }
        }
        if let Some(pass) = p.timer {
            timers.render(frame, pass, &d)
        }
        let e = self.cb.renderCommandEncoderWithDescriptor(&d).ok_or_else(|| format!("{} encoder", p.label))?;
        e.setLabel(Some(&ns(p.label)));
        e.setFrontFacingWinding(MTLWinding::CounterClockwise);
        for (i, s) in self.states.samplers.iter().enumerate() {
            // SAFETY: six slots, all below Metal's limit of 16.
            unsafe {
                e.setFragmentSamplerState_atIndex(Some(s), i);
                e.setVertexSamplerState_atIndex(Some(s), i)
            }
        }
        Ok(RenderPass { e, states: self.states.clone() })
    }

    /// Begins a compute pass. `timer`: pass number, `None` = not timed.
    pub fn compute_pass(&self, label: &str, timer: Option<usize>, timers: &mut Timers, frame: usize) -> Result<ComputePass, String> {
        let d = MTLComputePassDescriptor::new();
        if let Some(pass) = timer {
            timers.compute(frame, pass, &d)
        }
        let e = self.cb.computeCommandEncoderWithDescriptor(&d).ok_or_else(|| format!("{label} encoder"))?;
        e.setLabel(Some(&ns(label)));
        for (i, s) in self.states.samplers.iter().enumerate() {
            // SAFETY: six slots, all below Metal's limit of 16.
            unsafe { e.setSamplerState_atIndex(Some(s), i) }
        }
        Ok(ComputePass { e })
    }

    /// Shows the picture at the next refresh. `shown`: write down when it appeared, under this frame number.
    pub fn present(&self, d: &Picture, spacing: f64, shown: Option<(Shown, u64)>) {
        if let Some((list, id)) = shown {
            let b = block2::RcBlock::new(move |d: NonNull<ProtocolObject<dyn MTLDrawable>>| {
                // SAFETY: Metal passes the drawable that was shown.
                let t = unsafe { d.as_ref() }.presentedTime();
                list.lock().unwrap_or_else(|e| e.into_inner()).push((id, t))
            });
            // SAFETY: Metal copies the block; what it captures is Send + Sync.
            unsafe { d.0.addPresentedHandler(block2::RcBlock::as_ptr(&b)) }
        }
        let picture = ProtocolObject::from_ref(&*d.0);
        if spacing > 0.0 { self.cb.presentDrawable_afterMinimumDuration(picture, spacing) } else { self.cb.presentDrawable(picture) }
    }

    /// Hands the work to the GPU. Its duration goes into `slot` of `sync`; `last` releases the frame.
    pub fn submit(self, sync: &Arc<Sync>, slot: usize, last: bool) {
        let s = sync.clone();
        let b = block2::RcBlock::new(move |c: NonNull<CommandBuffer>| {
            // SAFETY: Metal passes a valid command buffer.
            let c = unsafe { c.as_ref() };
            let err = c.error().map(|e| e.localizedDescription().to_string());
            s.done(slot, c.GPUStartTime(), c.GPUEndTime(), last, err)
        });
        // SAFETY: the block is copied by Metal; captured state is Send + Sync.
        unsafe { self.cb.addCompletedHandler(block2::RcBlock::as_ptr(&b)) }
        self.cb.commit()
    }
}

fn attach(a: &MTLRenderPassAttachmentDescriptor, t: &Target) {
    a.setTexture(Some(t.tex));
    a.setSlice(t.layer);
    a.setLoadAction(match t.load {
        Load::Clear(_) => MTLLoadAction::Clear,
        Load::Keep => MTLLoadAction::Load,
        Load::Any => MTLLoadAction::DontCare,
    });
    a.setStoreAction(if t.store { MTLStoreAction::Store } else { MTLStoreAction::DontCare })
}

/// Records draws. Slot numbers are the ones in the shaders: `v..` for the vertex, `f..` for the fragment stage, `b` buffer, `t` texture.
pub struct RenderPass {
    e: Obj<dyn MTLRenderCommandEncoder>,
    states: Arc<States>,
}

const TRIANGLES: MTLPrimitiveType = MTLPrimitiveType::Triangle;

// SAFETY (all unsafe calls in this impl): slot indices are constants matching the shaders; draw ranges come from the renderer's own tables;
// resources are retained by the renderer for the life of the command buffer.
impl RenderPass {
    pub fn pipeline(&self, p: &Rps) {
        self.e.setRenderPipelineState(p)
    }
    pub fn depth(&self, d: Depth) {
        self.e.setDepthStencilState(self.states.depth.get(d as usize).map(|s| &**s))
    }
    pub fn cull(&self, c: Cull) {
        self.e.setCullMode(match c {
            Cull::None => MTLCullMode::None,
            Cull::Front => MTLCullMode::Front,
            Cull::Back => MTLCullMode::Back,
        })
    }
    /// From here to the end of the pass, what lies before the near or behind the far plane is flattened onto it instead of cut off.
    pub fn depth_clamp(&self) {
        self.e.setDepthClipMode(MTLDepthClipMode::Clamp)
    }
    pub fn depth_bias(&self, bias: f32, slope: f32, clamp: f32) {
        self.e.setDepthBias_slopeScale_clamp(bias, slope, clamp)
    }
    pub fn viewport(&self, w: u32, h: u32) {
        self.e.setViewport(MTLViewport { originX: 0.0, originY: 0.0, width: w as f64, height: h as f64, znear: 0.0, zfar: 1.0 })
    }
    pub fn scissor(&self, r: Rect) {
        self.e.setScissorRect(MTLScissorRect { x: r.x, y: r.y, width: r.w, height: r.h })
    }
    pub fn vb(&self, i: usize, b: &Buf, o: usize) {
        unsafe { self.e.setVertexBuffer_offset_atIndex(Some(b), o, i) }
    }
    pub fn fb(&self, i: usize, b: &Buf, o: usize) {
        unsafe { self.e.setFragmentBuffer_offset_atIndex(Some(b), o, i) }
    }
    pub fn vt(&self, i: usize, t: &Tex) {
        unsafe { self.e.setVertexTexture_atIndex(Some(t), i) }
    }
    pub fn ft(&self, i: usize, t: &Tex) {
        unsafe { self.e.setFragmentTexture_atIndex(Some(t), i) }
    }
    /// A few constants, copied into the command list.
    pub fn vbytes<T: bytemuck::Pod>(&self, i: usize, v: &T) {
        unsafe { self.e.setVertexBytes_length_atIndex(NonNull::from(v).cast(), std::mem::size_of::<T>(), i) }
    }
    pub fn fbytes<T: bytemuck::Pod>(&self, i: usize, v: &T) {
        unsafe { self.e.setFragmentBytes_length_atIndex(NonNull::from(v).cast(), std::mem::size_of::<T>(), i) }
    }
    /// One triangle that covers the screen.
    pub fn tri(&self) {
        self.range(0, 3)
    }
    pub fn range(&self, first: usize, count: usize) {
        unsafe { self.e.drawPrimitives_vertexStart_vertexCount(TRIANGLES, first, count) }
    }
    pub fn inst(&self, verts: usize, n: usize, base: usize) {
        if n > 0 {
            unsafe { self.e.drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(TRIANGLES, 0, verts, n, base) }
        }
    }
    /// 32-bit indices; the shader sees instance numbers that include `base_i`.
    pub fn indexed(&self, ib: &Buf, first: u32, count: u32, base_v: u32, n: u32, base_i: u32) {
        unsafe {
            self.e.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(
                TRIANGLES, count as usize, MTLIndexType::UInt32, ib, first as usize * 4, n as usize, base_v as isize, base_i as usize,
            )
        }
    }
    pub fn end(self) {
        self.e.endEncoding()
    }
}

/// Records compute work.
pub struct ComputePass {
    e: Obj<dyn MTLComputeCommandEncoder>,
}

// SAFETY (all unsafe calls in this impl): as for `RenderPass`.
impl ComputePass {
    pub fn b(&self, i: usize, b: &Buf, o: usize) {
        unsafe { self.e.setBuffer_offset_atIndex(Some(b), o, i) }
    }
    pub fn t(&self, i: usize, t: &Tex) {
        unsafe { self.e.setTexture_atIndex(Some(t), i) }
    }
    pub fn bytes<T: bytemuck::Pod>(&self, i: usize, v: &T) {
        unsafe { self.e.setBytes_length_atIndex(NonNull::from(v).cast(), std::mem::size_of::<T>(), i) }
    }
    /// Runs the shader for `w` x `h` points, in groups of 8 x 8.
    pub fn run(&self, p: &Cps, w: u32, h: u32) {
        self.e.setComputePipelineState(p);
        if w * h > 0 {
            self.e.dispatchThreadgroups_threadsPerThreadgroup(size(w.div_ceil(8), h.div_ceil(8), 1), size(8, 8, 1))
        }
    }
    pub fn end(self) {
        self.e.endEncoding()
    }
}

// ---------- window ----------

/// The pictures of the game's window, a `CAMetalLayer` that the window makes its own.
pub struct WindowSurface(Retained<CAMetalLayer>);
/// One picture of the window, to be drawn into and shown.
pub struct Picture(Obj<dyn CAMetalDrawable>);

impl WindowSurface {
    pub const FORMAT: Fmt = Fmt::Bgra8;
    pub fn new(g: &Gpu) -> WindowSurface {
        let layer = CAMetalLayer::new();
        layer.setDevice(Some(&g.dev));
        layer.setPixelFormat(native(Self::FORMAT));
        layer.setFramebufferOnly(true);
        layer.setMaximumDrawableCount(3);
        layer.setDisplaySyncEnabled(true);
        layer.setOpaque(true);
        // SAFETY: a constant of the system.
        let name = unsafe { objc2_core_graphics::kCGColorSpaceSRGB };
        let srgb = objc2_core_graphics::CGColorSpace::with_name(Some(name));
        layer.setColorspace(srgb.as_deref());
        WindowSurface(layer)
    }
    /// For the window: a pointer to the layer.
    pub fn raw(&self) -> *mut std::ffi::c_void {
        Retained::as_ptr(&self.0) as *mut _
    }
    /// Show pictures with the refresh of the display (`true`), or as soon as they are done.
    pub fn set_vsync(&self, on: bool) {
        self.0.setDisplaySyncEnabled(on)
    }
    pub fn resize(&self, w: u32, h: u32) {
        self.0.setDrawableSize(CGSize { width: w as f64, height: h as f64 })
    }
    /// The next free picture; waits while all are on their way to the display.
    pub fn acquire(&self) -> Option<Picture> {
        self.0.nextDrawable().map(Picture)
    }
}

impl Picture {
    pub fn texture(&self) -> Tex {
        self.0.texture()
    }
}

// ---------- temporal upscaling ----------

/// MetalFX. Where it is missing, the renderer uses its own `taa_cs`.
pub struct Upscaler(Obj<dyn MTLFXTemporalScaler>);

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
    /// From at most `aw` x `ah` to `w` x `h`; colours in `hdr`. `None`: this GPU cannot.
    pub fn new(g: &Gpu, (aw, ah): (u32, u32), (w, h): (u32, u32), hdr: Fmt) -> Option<Upscaler> {
        // SAFETY: MetalFX descriptor setters take plain values; support is queried first.
        unsafe {
            if !MTLFXTemporalScalerDescriptor::supportsDevice(&g.dev) {
                return None;
            }
            let d = MTLFXTemporalScalerDescriptor::new();
            d.setColorTextureFormat(native(hdr));
            d.setDepthTextureFormat(native(Fmt::Depth32f));
            d.setMotionTextureFormat(native(Fmt::Rg16f));
            d.setOutputTextureFormat(native(hdr));
            d.setInputWidth(aw as usize);
            d.setInputHeight(ah as usize);
            d.setOutputWidth(w as usize);
            d.setOutputHeight(h as usize);
            d.setAutoExposureEnabled(false);
            d.setRequiresSynchronousInitialization(true);
            d.setInputContentPropertiesEnabled(true);
            let most = MTLFXTemporalScalerDescriptor::supportedInputContentMaxScaleForDevice(&g.dev);
            d.setInputContentMinScale(1.0);
            d.setInputContentMaxScale(most.min(3.0));
            d.setReactiveMaskTextureEnabled(true);
            d.setReactiveMaskTextureFormat(native(Fmt::R8));
            d.newTemporalScalerWithDevice(&g.dev).map(Upscaler)
        }
    }
    pub fn usage(&self) -> UpscaleUsage {
        // SAFETY: plain getters.
        unsafe {
            UpscaleUsage {
                color: NativeUsage(self.0.colorTextureUsage()),
                motion: NativeUsage(self.0.motionTextureUsage()),
                depth: NativeUsage(self.0.depthTextureUsage()),
                reactive: NativeUsage(self.0.reactiveTextureUsage()),
                out: NativeUsage(self.0.outputTextureUsage()),
            }
        }
    }
    pub fn run(&self, c: &CommandList, i: &UpscaleInput) {
        let m = &self.0;
        // SAFETY: textures match the descriptor formats/sizes and carry the usages MetalFX asked for.
        unsafe {
            m.setColorTexture(Some(i.color));
            m.setDepthTexture(Some(i.depth));
            m.setMotionTexture(Some(i.motion));
            m.setOutputTexture(Some(i.out));
            m.setReactiveMaskTexture(Some(i.reactive));
            m.setInputContentWidth(i.w as usize);
            m.setInputContentHeight(i.h as usize);
            m.setPreExposure(1.0);
            m.setJitterOffsetX(i.jitter[0]);
            m.setJitterOffsetY(i.jitter[1]);
            m.setMotionVectorScaleX(i.motion_scale[0]);
            m.setMotionVectorScaleY(i.motion_scale[1]);
            m.setDepthReversed(true);
            m.setReset(i.reset);
            m.encodeToCommandBuffer(&c.cb)
        }
    }
}

// ---------- pass timestamps ----------

/// Stage-boundary GPU timestamps, 4 per pass (vertex start/end, fragment start/end; compute uses the first two).
pub struct Timers {
    bufs: Vec<Obj<dyn MTLCounterSampleBuffer>>,
    used: [u16; FRAMES],
    /// smoothed milliseconds per pass
    pub ms: [f32; PASSES],
    /// timestamps (ms) of the latest resolved frame
    pub raw: Vec<[f64; 4]>,
}

impl Timers {
    pub fn new(g: &Gpu) -> Timers {
        let mut bufs = vec![];
        if g.dev.supportsCounterSampling(MTLCounterSamplingPoint::AtStageBoundary) {
            let sets = g.dev.counterSets();
            if let Some(set) = sets.and_then(|s| s.iter().find(|s| s.name().to_string() == "timestamp")) {
                for _ in 0..FRAMES {
                    let d = MTLCounterSampleBufferDescriptor::new();
                    d.setCounterSet(Some(&set));
                    d.setStorageMode(MTLStorageMode::Shared);
                    // SAFETY: small fixed count.
                    unsafe { d.setSampleCount(PASSES * 4) };
                    if let Ok(b) = g.dev.newCounterSampleBufferWithDescriptor_error(&d) {
                        bufs.push(b)
                    }
                }
            }
        }
        if bufs.len() < FRAMES {
            bufs.clear()
        }
        Timers { bufs, used: [0; FRAMES], ms: [0.0; PASSES], raw: vec![[0.0; 4]; PASSES] }
    }
    fn render(&mut self, frame: usize, pass: usize, d: &MTLRenderPassDescriptor) {
        let Some(b) = self.bufs.get(frame) else { return };
        self.used[frame] |= 1 << pass;
        // SAFETY: indices < PASSES * 4.
        unsafe {
            let a = d.sampleBufferAttachments().objectAtIndexedSubscript(0);
            a.setSampleBuffer(Some(b));
            a.setStartOfVertexSampleIndex(pass * 4);
            a.setEndOfVertexSampleIndex(pass * 4 + 1);
            a.setStartOfFragmentSampleIndex(pass * 4 + 2);
            a.setEndOfFragmentSampleIndex(pass * 4 + 3)
        }
    }
    fn compute(&mut self, frame: usize, pass: usize, d: &MTLComputePassDescriptor) {
        let Some(b) = self.bufs.get(frame) else { return };
        self.used[frame] |= 1 << pass;
        // SAFETY: as above.
        unsafe {
            let a = d.sampleBufferAttachments().objectAtIndexedSubscript(0);
            a.setSampleBuffer(Some(b));
            a.setStartOfEncoderSampleIndex(pass * 4);
            a.setEndOfEncoderSampleIndex(pass * 4 + 1)
        }
    }
    /// Read results of a frame slot whose command lists have completed. `render_mask` = passes with a fragment stage.
    pub fn resolve(&mut self, frame: usize, render_mask: u16) {
        let Some(b) = self.bufs.get(frame) else { return };
        let used = std::mem::take(&mut self.used[frame]);
        if used == 0 {
            return;
        }
        // SAFETY: full range of the buffer; result is an NSData of u64 timestamps in nanoseconds on Apple GPUs.
        let Some(data) = (unsafe { b.resolveCounterRange(NSRange::new(0, PASSES * 4)) }) else { return };
        let v = data.to_vec();
        if v.len() < PASSES * 32 {
            return;
        }
        // milliseconds; None = not written
        let at = |i: usize| {
            let x = u64::from_le_bytes(v[i * 8..i * 8 + 8].try_into().unwrap_or([0; 8]));
            (x != u64::MAX && x != 0).then_some(x as f64 * 1e-6)
        };
        for p in 0..PASSES {
            let on = used >> p & 1 == 1;
            let span = |a: usize| match (at(p * 4 + a), at(p * 4 + a + 1)) {
                (Some(a), Some(b)) if b > a && b - a < 200.0 => (b - a) as f32,
                _ => 0.0,
            };
            for k in 0..4 {
                self.raw[p][k] = if on { at(p * 4 + k).unwrap_or(0.0) } else { 0.0 }
            }
            let fragment = if render_mask >> p & 1 == 1 { span(2) } else { 0.0 };
            let ms = if on { span(0) + fragment } else { 0.0 };
            self.ms[p] = if self.ms[p] == 0.0 { ms } else { self.ms[p] * 0.9 + ms * 0.1 };
        }
    }
}
