//! Thin helpers over objc2-metal: resource creation, per-frame ring memory, pipelines, pass timestamps.
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2_foundation::{NSRange, NSString};
use objc2_metal::*;
use std::ptr::NonNull;
use std::sync::{Arc, Condvar, Mutex};

pub type Dev = Retained<ProtocolObject<dyn MTLDevice>>;
pub type Tex = Retained<ProtocolObject<dyn MTLTexture>>;
pub type Buf = Retained<ProtocolObject<dyn MTLBuffer>>;
pub type Rps = Retained<ProtocolObject<dyn MTLRenderPipelineState>>;
pub type Cps = Retained<ProtocolObject<dyn MTLComputePipelineState>>;
pub type Lib = Retained<ProtocolObject<dyn MTLLibrary>>;
pub type Dss = Retained<ProtocolObject<dyn MTLDepthStencilState>>;
pub type Cmd = ProtocolObject<dyn MTLCommandBuffer>;
pub type Renc = ProtocolObject<dyn MTLRenderCommandEncoder>;
pub type Cenc = ProtocolObject<dyn MTLComputeCommandEncoder>;
pub type Fmt = MTLPixelFormat;

pub fn ns(s: &str) -> Retained<NSString> { NSString::from_str(s) }
pub fn size(w: u32, h: u32, d: u32) -> MTLSize { MTLSize { width: w as usize, height: h as usize, depth: d as usize } }

#[derive(Clone)]
pub struct Gpu { pub dev: Dev, pub queue: Retained<ProtocolObject<dyn MTLCommandQueue>> }

#[derive(Clone, Copy)]
pub struct TexDesc { pub w: u32, pub h: u32, pub d: u32, pub layers: u32, pub mips: u32, pub fmt: Fmt, pub usage: MTLTextureUsage, pub memoryless: bool, pub array: bool }
impl TexDesc {
    pub fn new(w: u32, h: u32, fmt: Fmt) -> Self { TexDesc { w: w.max(1), h: h.max(1), d: 1, layers: 1, mips: 1, fmt, usage: MTLTextureUsage::ShaderRead, memoryless: false, array: false } }
    pub fn rt(mut self) -> Self { self.usage |= MTLTextureUsage::RenderTarget; self }
    pub fn rw(mut self) -> Self { self.usage |= MTLTextureUsage::ShaderWrite; self }
    pub fn usage(mut self, u: MTLTextureUsage) -> Self { self.usage |= u; self }
    pub fn tile_only(mut self) -> Self { self.usage = MTLTextureUsage::RenderTarget; self.memoryless = true; self }
    pub fn mips(mut self, m: u32) -> Self { self.mips = m; self }
    pub fn layers(mut self, n: u32) -> Self { self.layers = n; self.array = true; self }
    pub fn depth3(mut self, d: u32) -> Self { self.d = d; self }
}
pub fn full_mips(w: u32, h: u32) -> u32 { 32 - w.max(h).max(1).leading_zeros() }

impl Gpu {
    pub fn new() -> Result<Gpu, String> {
        let dev = MTLCreateSystemDefaultDevice().ok_or("no Metal device")?;
        if !dev.supportsBCTextureCompression() { return Err("GPU lacks BC texture support".into()) }
        let queue = dev.newCommandQueue().ok_or("no command queue")?; queue.setLabel(Some(&ns("palisade")));
        Ok(Gpu { dev, queue })
    }
    pub fn tex(&self, d: TexDesc, label: &str) -> Result<Tex, String> {
        let t = MTLTextureDescriptor::new();
        // SAFETY: all values are in Metal's documented ranges (dimensions clamped >= 1 by TexDesc::new).
        unsafe {
            t.setTextureType(if d.d > 1 { MTLTextureType::Type3D } else if d.array { MTLTextureType::Type2DArray } else { MTLTextureType::Type2D });
            t.setPixelFormat(d.fmt); t.setWidth(d.w as usize); t.setHeight(d.h as usize); t.setDepth(d.d as usize);
            t.setMipmapLevelCount(d.mips as usize); t.setArrayLength(d.layers as usize); t.setUsage(d.usage);
        }
        t.setStorageMode(if d.memoryless { MTLStorageMode::Memoryless } else { MTLStorageMode::Private });
        let r = self.dev.newTextureWithDescriptor(&t).ok_or_else(|| format!("texture {label} {}x{} failed", d.w, d.h))?;
        r.setLabel(Some(&ns(label))); Ok(r)
    }
    pub fn buf(&self, len: usize, label: &str) -> Result<Buf, String> {
        let b = self.dev.newBufferWithLength_options(len.max(16), MTLResourceOptions::StorageModeShared).ok_or_else(|| format!("buffer {label} ({len} B) failed"))?;
        b.setLabel(Some(&ns(label))); Ok(b)
    }
    pub fn buf_with<T: bytemuck::Pod>(&self, data: &[T], label: &str) -> Result<Buf, String> { let b = self.buf(std::mem::size_of_val(data), label)?; write_buf(&b, 0, data); Ok(b) }
    /// Upload tightly packed texel/block rows for every (layer, mip) from one staging buffer. `block` = (dimension, bytes).
    pub fn upload(&self, t: &Tex, d: TexDesc, data: &[u8], block: (u32, u32), gen_mips: bool) -> Result<(), String> {
        let staging = self.buf_with(data, "staging")?; let cb = self.cmd("upload")?; let e = cb.blitCommandEncoder().ok_or("blit encoder")?; let mut off = 0usize;
        for l in 0..d.layers { for m in 0..if gen_mips { 1 } else { d.mips } {
            let (w, h) = ((d.w >> m).max(1), (d.h >> m).max(1)); let row = (w.div_ceil(block.0) * block.1) as usize; let slice = row * h.div_ceil(block.0) as usize;
            if off + slice * d.d as usize > data.len() { return Err(format!("texture data too short: layer {l} mip {m}")) }
            // SAFETY: ranges were just checked against the staging buffer; texture region is the full mip.
            unsafe { e.copyFromBuffer_sourceOffset_sourceBytesPerRow_sourceBytesPerImage_sourceSize_toTexture_destinationSlice_destinationLevel_destinationOrigin(&staging, off, row, slice, size(w, h, d.d), t, l as usize, m as usize, MTLOrigin { x: 0, y: 0, z: 0 }) };
            off += slice * d.d as usize;
        } }
        if gen_mips && d.mips > 1 { e.generateMipmapsForTexture(t) }
        e.endEncoding(); cb.commit(); cb.waitUntilCompleted(); Ok(())
    }
    pub fn cmd(&self, label: &str) -> Result<Retained<Cmd>, String> { let c = self.queue.commandBuffer().ok_or("no command buffer")?; c.setLabel(Some(&ns(label))); Ok(c) }
    pub fn depth_state(&self, f: MTLCompareFunction, write: bool) -> Result<Dss, String> {
        let d = MTLDepthStencilDescriptor::new(); d.setDepthCompareFunction(f); d.setDepthWriteEnabled(write); self.dev.newDepthStencilStateWithDescriptor(&d).ok_or("depth state".into())
    }
    pub fn library(&self, name: &str, src: &str) -> Result<Lib, String> {
        let o = MTLCompileOptions::new(); o.setLanguageVersion(MTLLanguageVersion::Version3_1);
        #[allow(deprecated)] o.setFastMathEnabled(true);
        self.dev.newLibraryWithSource_options_error(&ns(src), Some(&o)).map_err(|e| format!("shader {name}: {}", e.localizedDescription()))
    }
}
/// Copy into a shared buffer. Panics never: silently truncates (callers size the buffer first).
pub fn read_buf<T: bytemuck::Pod>(b: &Buf, out: &mut [T]) {
    let d: &mut [u8] = bytemuck::cast_slice_mut(out); let n = d.len().min(b.length());
    // SAFETY: shared-storage buffer, range clamped to its length; callers drain the GPU first.
    unsafe { std::ptr::copy_nonoverlapping(b.contents().as_ptr() as *const u8, d.as_mut_ptr(), n) }
}
pub fn write_buf<T: bytemuck::Pod>(b: &Buf, off: usize, data: &[T]) {
    let src: &[u8] = bytemuck::cast_slice(data); let n = src.len().min(b.length().saturating_sub(off)); debug_assert!(n == src.len());
    // SAFETY: shared-storage buffer, range clamped to its length; caller guarantees the GPU is not reading this range.
    unsafe { std::ptr::copy_nonoverlapping(src.as_ptr(), (b.contents().as_ptr() as *mut u8).add(off), n) }
}

// ---------- pipelines ----------
#[derive(Clone, Copy, PartialEq)]
pub enum Blend { Off, /// src.rgb + dst*(1-src.a)
    Premul, /// straight alpha, dst alpha kept
    Alpha }
#[derive(Clone)]
pub struct Pso { pub lib: usize, pub vs: &'static str, pub fs: Option<&'static str>, pub consts: Vec<(usize, bool)>, pub color: Vec<Fmt>, pub depth: Option<Fmt>, pub blend: Blend, pub label: &'static str }
fn func(lib: &Lib, name: &str, consts: &[(usize, bool)]) -> Result<Retained<ProtocolObject<dyn MTLFunction>>, String> {
    let c = MTLFunctionConstantValues::new();
    for (i, v) in consts { let v = *v; // SAFETY: pointer to a live bool, matching the declared type.
        unsafe { c.setConstantValue_type_atIndex(NonNull::from(&v).cast(), MTLDataType::Bool, *i) } }
    lib.newFunctionWithName_constantValues_error(&ns(name), &c).map_err(|e| format!("function {name}: {}", e.localizedDescription()))
}
impl Gpu {
    pub fn render_pso(&self, libs: &[Lib], p: &Pso) -> Result<Rps, String> {
        let d = MTLRenderPipelineDescriptor::new(); d.setLabel(Some(&ns(p.label))); d.setVertexFunction(Some(&*func(&libs[p.lib], p.vs, &p.consts)?));
        if let Some(fs) = p.fs { d.setFragmentFunction(Some(&*func(&libs[p.lib], fs, &p.consts)?)); }
        for (i, f) in p.color.iter().enumerate() { // SAFETY: at most 8 attachments are ever described.
            let c = unsafe { d.colorAttachments().objectAtIndexedSubscript(i) }; c.setPixelFormat(*f);
            if i == 1 && *f == MTLPixelFormat::R8Unorm { c.setBlendingEnabled(true); c.setRgbBlendOperation(MTLBlendOperation::Max); c.setSourceRGBBlendFactor(MTLBlendFactor::One); c.setDestinationRGBBlendFactor(MTLBlendFactor::One); continue }
            if p.blend != Blend::Off { use MTLBlendFactor as B; c.setBlendingEnabled(true);
                let (s, t, sa, da) = match p.blend { Blend::Premul => (B::One, B::OneMinusSourceAlpha, B::One, B::OneMinusSourceAlpha), _ => (B::SourceAlpha, B::OneMinusSourceAlpha, B::One, B::OneMinusSourceAlpha) };
                c.setSourceRGBBlendFactor(s); c.setDestinationRGBBlendFactor(t); c.setSourceAlphaBlendFactor(sa); c.setDestinationAlphaBlendFactor(da); }
        }
        if let Some(f) = p.depth { d.setDepthAttachmentPixelFormat(f) }
        self.dev.newRenderPipelineStateWithDescriptor_error(&d).map_err(|e| format!("pipeline {}: {}", p.label, e.localizedDescription()))
    }
    pub fn compute_pso(&self, lib: &Lib, name: &str, consts: &[(usize, bool)]) -> Result<Cps, String> {
        let f = func(lib, name, consts)?; self.dev.newComputePipelineStateWithFunction_error(&f).map_err(|e| format!("compute {name}: {}", e.localizedDescription()))
    }
}

// ---------- encoder sugar ----------
pub trait REnc { fn vb(&self, i: usize, b: &Buf, o: usize); fn fb(&self, i: usize, b: &Buf, o: usize); fn ft(&self, i: usize, t: &Tex); fn vt(&self, i: usize, t: &Tex); fn vbytes<T: bytemuck::Pod>(&self, i: usize, v: &T); fn fbytes<T: bytemuck::Pod>(&self, i: usize, v: &T); fn tri(&self); fn inst(&self, verts: usize, n: usize, base: usize); fn indexed(&self, ib: &Buf, first: u32, count: u32, base_v: u32, n: u32, base_i: u32); }
// SAFETY (whole impl): slot indices are constants matching the shaders; resources are retained by the renderer for the life of the command buffer.
impl REnc for Renc {
    fn vb(&self, i: usize, b: &Buf, o: usize) { unsafe { self.setVertexBuffer_offset_atIndex(Some(b), o, i) } }
    fn fb(&self, i: usize, b: &Buf, o: usize) { unsafe { self.setFragmentBuffer_offset_atIndex(Some(b), o, i) } }
    fn ft(&self, i: usize, t: &Tex) { unsafe { self.setFragmentTexture_atIndex(Some(t), i) } }
    fn vt(&self, i: usize, t: &Tex) { unsafe { self.setVertexTexture_atIndex(Some(t), i) } }
    fn vbytes<T: bytemuck::Pod>(&self, i: usize, v: &T) { unsafe { self.setVertexBytes_length_atIndex(NonNull::from(v).cast(), std::mem::size_of::<T>(), i) } }
    fn fbytes<T: bytemuck::Pod>(&self, i: usize, v: &T) { unsafe { self.setFragmentBytes_length_atIndex(NonNull::from(v).cast(), std::mem::size_of::<T>(), i) } }
    fn tri(&self) { unsafe { self.drawPrimitives_vertexStart_vertexCount(MTLPrimitiveType::Triangle, 0, 3) } }
    fn inst(&self, verts: usize, n: usize, base: usize) { if n > 0 { unsafe { self.drawPrimitives_vertexStart_vertexCount_instanceCount_baseInstance(MTLPrimitiveType::Triangle, 0, verts, n, base) } } }
    fn indexed(&self, ib: &Buf, first: u32, count: u32, base_v: u32, n: u32, base_i: u32) { unsafe { self.drawIndexedPrimitives_indexCount_indexType_indexBuffer_indexBufferOffset_instanceCount_baseVertex_baseInstance(MTLPrimitiveType::Triangle, count as usize, MTLIndexType::UInt32, ib, first as usize * 4, n as usize, base_v as isize, base_i as usize) } }
}
pub trait CEnc { fn b(&self, i: usize, b: &Buf, o: usize); fn t(&self, i: usize, t: &Tex); fn bytes<T: bytemuck::Pod>(&self, i: usize, v: &T); fn run(&self, p: &Cps, w: u32, h: u32); }
// SAFETY (whole impl): as above.
impl CEnc for Cenc {
    fn b(&self, i: usize, b: &Buf, o: usize) { unsafe { self.setBuffer_offset_atIndex(Some(b), o, i) } }
    fn t(&self, i: usize, t: &Tex) { unsafe { self.setTexture_atIndex(Some(t), i) } }
    fn bytes<T: bytemuck::Pod>(&self, i: usize, v: &T) { unsafe { self.setBytes_length_atIndex(NonNull::from(v).cast(), std::mem::size_of::<T>(), i) } }
    fn run(&self, p: &Cps, w: u32, h: u32) { self.setComputePipelineState(p); if w * h > 0 { self.dispatchThreadgroups_threadsPerThreadgroup(size(w.div_ceil(8), h.div_ceil(8), 1), size(8, 8, 1)) } }
}

// ---------- per-frame ring memory ----------
pub const FRAMES: usize = 3;
/// Bump allocator over one shared buffer per in-flight frame. `begin` grows the buffer if the frame's upper bound needs it.
pub struct Ring { bufs: Vec<Buf>, cur: usize, off: usize }
#[derive(Clone, Copy, Default, Debug)]
pub struct Span { pub off: usize, pub cap: usize }
impl Ring {
    pub fn new(g: &Gpu, bytes: usize) -> Result<Ring, String> { Ok(Ring { bufs: (0..FRAMES).map(|_| g.buf(bytes, "ring")).collect::<Result<_, _>>()?, cur: 0, off: 0 }) }
    pub fn begin(&mut self, g: &Gpu, frame: usize, need: usize) -> Result<(), String> { self.cur = frame; self.off = 0; if self.bufs[frame].length() < need { self.bufs[frame] = g.buf(need * 3 / 2, "ring")? } Ok(()) }
    pub fn buf(&self) -> &Buf { &self.bufs[self.cur] }
    pub fn alloc(&mut self, bytes: usize) -> Span { let off = (self.off + 255) & !255; let room = self.buf().length().saturating_sub(off); let cap = bytes.min(room); self.off = off + cap; Span { off: off.min(self.buf().length() - 16), cap } }
    pub fn push<T: bytemuck::Pod>(&mut self, d: &[T]) -> Span { let s = self.alloc(std::mem::size_of_val(d)); let n = s.cap / std::mem::size_of::<T>().max(1); write_buf(self.buf(), s.off, &d[..n.min(d.len())]); s }
}
/// Counts frames in flight (CPU blocks when FRAMES are queued) and collects GPU times from completion handlers.
#[derive(Default)]
pub struct Sync { state: Mutex<SyncState>, cv: Condvar }
#[derive(Default)]
struct SyncState { inflight: usize, gpu: [f64; 2], end: f64, /// GPU start and end (s) of the scene and of the final command buffer, latest frames
    spans: std::collections::VecDeque<[f64; 4]>, open: [f64; 2], finished: u64, errors: Option<String> }
impl Sync {
    pub fn acquire(&self) { let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner()); while s.inflight >= FRAMES { s = self.cv.wait(s).unwrap_or_else(|e| e.into_inner()) } s.inflight += 1 }
    /// Waits like `acquire`, but takes nothing.
    pub fn wait_free(&self) { let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner()); while s.inflight >= FRAMES { s = self.cv.wait(s).unwrap_or_else(|e| e.into_inner()) } }
    pub fn abort(&self) { let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner()); s.inflight = s.inflight.saturating_sub(1); self.cv.notify_all() }
    pub fn drain(&self) { let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner()); while s.inflight > 0 { s = self.cv.wait(s).unwrap_or_else(|e| e.into_inner()) } }
    pub fn gpu_ms(&self) -> f32 { let s = self.state.lock().unwrap_or_else(|e| e.into_inner()); ((s.gpu[0] + s.gpu[1]) * 1000.0) as f32 }
    /// GPU timestamp (seconds) at which the newest finished frame ended.
    pub fn last_end(&self) -> f64 { self.state.lock().unwrap_or_else(|e| e.into_inner()).end }
    /// End times of the latest frames: back to back, their distances are what a frame really costs (frames overlap, so start-to-end counts work twice).
    pub fn ends(&self) -> Vec<f64> { self.state.lock().unwrap_or_else(|e| e.into_inner()).spans.iter().map(|s| s[3]).collect() }
    /// GPU start and end of both command buffers of frame number `seq` (counted from 0 in the order of submission), once it has finished.
    pub fn span(&self, seq: u64) -> Option<[f64; 4]> { let s = self.state.lock().unwrap_or_else(|e| e.into_inner()); let first = s.finished - s.spans.len() as u64; seq.checked_sub(first).and_then(|i| s.spans.get(i as usize).copied()) }
    pub fn take_error(&self) -> Option<String> { self.state.lock().unwrap_or_else(|e| e.into_inner()).errors.take() }
    fn done(&self, slot: usize, start: f64, end: f64, last: bool, err: Option<String>) { let t = end - start; let mut s = self.state.lock().unwrap_or_else(|e| e.into_inner()); if !last { s.open = [start, end] } else { if s.spans.len() >= 256 { s.spans.pop_front(); } let o = s.open; s.spans.push_back([o[0], o[1], start, end]); s.finished += 1 } if t > 0.0 && t < 5.0 { s.gpu[slot] = t } if last && end > s.end { s.end = end } if err.is_some() { s.errors = err } if last { s.inflight = s.inflight.saturating_sub(1); self.cv.notify_all() } }
}
/// Record the command buffer's GPU duration into `slot`; `last` releases the frame.
pub fn on_done(cb: &Cmd, sync: &Arc<Sync>, slot: usize, last: bool) {
    let s = sync.clone();
    let b = block2::RcBlock::new(move |c: NonNull<Cmd>| { // SAFETY: Metal passes a valid command buffer.
        let c = unsafe { c.as_ref() }; let err = c.error().map(|e| e.localizedDescription().to_string()); s.done(slot, c.GPUStartTime(), c.GPUEndTime(), last, err) });
    // SAFETY: the block is copied by Metal; captured state is Send + Sync.
    unsafe { cb.addCompletedHandler(block2::RcBlock::as_ptr(&b)) }
}

// ---------- pass timestamps ----------
pub const PASSES: usize = 12;
/// Stage-boundary GPU timestamps, 4 per pass (vertex start/end, fragment start/end; compute uses the first two).
pub struct Timers { bufs: Vec<Retained<ProtocolObject<dyn MTLCounterSampleBuffer>>>, used: [u16; FRAMES], pub ms: [f32; PASSES], pub raw: Vec<[f64; 4]> }
impl Timers {
    pub fn new(g: &Gpu) -> Timers {
        let mut bufs = vec![];
        if g.dev.supportsCounterSampling(MTLCounterSamplingPoint::AtStageBoundary) {
            if let Some(set) = g.dev.counterSets().and_then(|s| s.iter().find(|s| s.name().to_string() == "timestamp")) {
                for _ in 0..FRAMES { let d = MTLCounterSampleBufferDescriptor::new(); d.setCounterSet(Some(&set)); d.setStorageMode(MTLStorageMode::Shared); // SAFETY: small fixed count.
                    unsafe { d.setSampleCount(PASSES * 4) }; if let Ok(b) = g.dev.newCounterSampleBufferWithDescriptor_error(&d) { bufs.push(b) } }
            }
        }
        if bufs.len() < FRAMES { bufs.clear() }
        Timers { bufs, used: [0; FRAMES], ms: [0.0; PASSES], raw: vec![[0.0; 4]; PASSES] }
    }
    pub fn render(&mut self, frame: usize, pass: usize, d: &MTLRenderPassDescriptor) {
        let Some(b) = self.bufs.get(frame) else { return }; self.used[frame] |= 1 << pass; // SAFETY: indices < PASSES * 4.
        unsafe { let a = d.sampleBufferAttachments().objectAtIndexedSubscript(0); a.setSampleBuffer(Some(b)); a.setStartOfVertexSampleIndex(pass * 4); a.setEndOfVertexSampleIndex(pass * 4 + 1); a.setStartOfFragmentSampleIndex(pass * 4 + 2); a.setEndOfFragmentSampleIndex(pass * 4 + 3) }
    }
    pub fn compute(&mut self, frame: usize, pass: usize, d: &MTLComputePassDescriptor) {
        let Some(b) = self.bufs.get(frame) else { return }; self.used[frame] |= 1 << pass; // SAFETY: as above.
        unsafe { let a = d.sampleBufferAttachments().objectAtIndexedSubscript(0); a.setSampleBuffer(Some(b)); a.setStartOfEncoderSampleIndex(pass * 4); a.setEndOfEncoderSampleIndex(pass * 4 + 1) }
    }
    /// Read results of a frame slot whose command buffers have completed. `render_mask` = passes with a fragment stage.
    pub fn resolve(&mut self, frame: usize, render_mask: u16) {
        let Some(b) = self.bufs.get(frame) else { return }; let used = std::mem::take(&mut self.used[frame]); if used == 0 { return }
        // SAFETY: full range of the buffer; result is an NSData of u64 timestamps in nanoseconds on Apple GPUs.
        let Some(data) = (unsafe { b.resolveCounterRange(NSRange::new(0, PASSES * 4)) }) else { return }; let v = data.to_vec(); if v.len() < PASSES * 32 { return }
        let t = |i: usize| { let x = u64::from_le_bytes(v[i * 8..i * 8 + 8].try_into().unwrap_or([0; 8])); if x == u64::MAX || x == 0 { None } else { Some(x as f64 * 1e-6) } };
        for p in 0..PASSES { let d = |a: usize| match (t(p * 4 + a), t(p * 4 + a + 1)) { (Some(a), Some(b)) if b > a && b - a < 200.0 => (b - a) as f32, _ => 0.0 };
            for k in 0..4 { self.raw[p][k] = if used >> p & 1 == 1 { t(p * 4 + k).unwrap_or(0.0) } else { 0.0 } }
            let ms = if used >> p & 1 == 0 { 0.0 } else { d(0) + if render_mask >> p & 1 == 1 { d(2) } else { 0.0 } }; self.ms[p] = if self.ms[p] == 0.0 { ms } else { self.ms[p] * 0.9 + ms * 0.1 }; }
    }
}
