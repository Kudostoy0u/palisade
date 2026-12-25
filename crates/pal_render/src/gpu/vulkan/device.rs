//! The Vulkan device without a window: textures, buffers, uploads, reading back, and the way of command buffers to the GPU.
//! Start reading at [`Device`]. The parts:
//! - `device/start.rs`: loader, validation layer, choice of the card, features;
//! - `device/memory.rs`: where buffers and images lie;
//! - `device/queue.rs`: command buffers, completion callbacks, delayed freeing, the end;
//! - `device/upload.rs`: texels on their way to the card.
//!
//! Every image is in the layout GENERAL from its creation to its end. All of it may be used from several threads.
#[cfg(test)]
mod fake;
mod memory;
mod queue;
mod start;
mod upload;

pub use queue::Done;
#[allow(unused_imports)] // for tests on a real card
pub use start::{validation_messages, validation_too_old};
#[allow(unused_imports)] // for the passes of `vulkan.rs`
pub use upload::{barrier, Access, ANY};

use crate::gpu::{Fmt, TexDesc};
use ash::vk;
use bytemuck::Pod;
use memory::{Owner, Place, Want};
use queue::{lock, Core, Garbage};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

// ---------- formats ----------

/// Side of a block in texels, bytes of a block, and Vulkan's name.
fn format(f: Fmt) -> (u32, u32, vk::Format) {
    use vk::Format as F;
    match f {
        Fmt::R8 => (1, 1, F::R8_UNORM),
        Fmt::Rg8 => (1, 2, F::R8G8_UNORM),
        Fmt::Rgba8 => (1, 4, F::R8G8B8A8_UNORM),
        Fmt::Rgba8Srgb => (1, 4, F::R8G8B8A8_SRGB),
        Fmt::Bgra8 => (1, 4, F::B8G8R8A8_UNORM),
        // red in the lowest bits, as in Metal's RGB10A2Unorm
        Fmt::Rgb10a2 => (1, 4, F::A2B10G10R10_UNORM_PACK32),
        Fmt::Rg11b10f => (1, 4, F::B10G11R11_UFLOAT_PACK32),
        Fmt::Rg16f => (1, 4, F::R16G16_SFLOAT),
        Fmt::Rgba16f => (1, 8, F::R16G16B16A16_SFLOAT),
        Fmt::R32f => (1, 4, F::R32_SFLOAT),
        Fmt::Bc5 => (4, 16, F::BC5_UNORM_BLOCK),
        Fmt::Bc7 => (4, 16, F::BC7_UNORM_BLOCK),
        Fmt::Bc7Srgb => (4, 16, F::BC7_SRGB_BLOCK),
        Fmt::Depth16 => (1, 2, F::D16_UNORM),
        Fmt::Depth32f => (1, 4, F::D32_SFLOAT),
    }
}

pub fn native(f: Fmt) -> vk::Format {
    format(f).2
}

/// Side of a block in texels and its bytes, as [`Device::upload`] wants it.
pub fn block(f: Fmt) -> (u32, u32) {
    let (side, bytes, _) = format(f);
    (side, bytes)
}

/// Depth or colour.
pub fn aspect(f: Fmt) -> vk::ImageAspectFlags {
    match f {
        Fmt::Depth16 | Fmt::Depth32f => vk::ImageAspectFlags::DEPTH,
        _ => vk::ImageAspectFlags::COLOR,
    }
}

/// Everything an image of this description may be used for.
fn usage(d: &TexDesc) -> vk::ImageUsageFlags {
    use vk::ImageUsageFlags as U;
    let mut u = U::SAMPLED | U::TRANSFER_SRC | U::TRANSFER_DST;
    if d.usage.target {
        let depth = aspect(d.fmt) == vk::ImageAspectFlags::DEPTH;
        u |= U::INPUT_ATTACHMENT | if depth { U::DEPTH_STENCIL_ATTACHMENT } else { U::COLOR_ATTACHMENT }
    }
    if d.usage.storage {
        u |= U::STORAGE
    }
    u
}

// ---------- device ----------

/// The graphics card. Lives as long as anything that was made with it.
pub struct Device {
    pub raw: ash::Device,
    pub state3: ash::ext::extended_dynamic_state3::Device,
    /// nanoseconds of one step of a timestamp, 0 = this queue has no timestamps
    pub tick_ns: f32,
    /// Targets can be read inside the pass (VK_KHR_dynamic_rendering_local_read).
    pub local_read: bool,
    pub limits: vk::PhysicalDeviceLimits,
    phys: vk::PhysicalDevice,
    names: Option<ash::ext::debug_utils::Device>,
    core: Arc<Core>,
    helper: Mutex<Option<JoinHandle<()>>>,
}

impl Device {
    /// Takes a discrete card, else any; `PAL_GPU` = part of a name chooses. `PAL_VK_VALIDATE=1` switches the validation layer on.
    pub fn new() -> Result<Arc<Device>, String> {
        Device::with(start::start()?)
    }

    fn with(s: start::Started) -> Result<Arc<Device>, String> {
        let raw = s.parts.raw.clone();
        let state3 = ash::ext::extended_dynamic_state3::Device::new(&s.parts.instance, &raw);
        let core = Arc::new(Core::new(s.parts));
        let shared = core.clone();
        let helper = std::thread::Builder::new().name("vulkan done".into()).spawn(move || shared.run());
        let helper = match helper {
            Ok(h) => h,
            Err(e) => {
                core.quit();
                core.run();
                return Err(format!("helper thread: {e}"));
            }
        };
        Ok(Arc::new(Device {
            raw,
            state3,
            tick_ns: s.tick_ns,
            local_read: s.local_read,
            limits: s.limits,
            phys: s.phys,
            names: s.names,
            core,
            helper: Mutex::new(Some(helper)),
        }))
    }

    /// A texture. Targets and storage textures begin as zero, others hold nothing until [`Device::upload`].
    pub fn tex(self: &Arc<Self>, d: TexDesc, label: &str) -> Result<Tex, String> {
        self.new_texture(d, label).map_err(|e| format!("texture {label} {}x{} {:?}: {e}", d.w, d.h, d.fmt))
    }

    fn new_texture(self: &Arc<Self>, d: TexDesc, label: &str) -> Result<Tex, String> {
        let kind = if d.d > 1 { vk::ImageType::TYPE_3D } else { vk::ImageType::TYPE_2D };
        let info = vk::ImageCreateInfo::default()
            .image_type(kind)
            .format(native(d.fmt))
            .extent(vk::Extent3D { width: d.w, height: d.h, depth: d.d })
            .mip_levels(d.mips)
            .array_layers(d.layers)
            .samples(vk::SampleCountFlags::TYPE_1)
            .tiling(vk::ImageTiling::OPTIMAL)
            .usage(usage(&d))
            .sharing_mode(vk::SharingMode::EXCLUSIVE)
            .initial_layout(vk::ImageLayout::UNDEFINED);
        self.check(&d, &info)?;
        // SAFETY: the card just said that it can make an image like this.
        let image = unsafe { self.raw.create_image(&info, None) }.map_err(|e| format!("create: {e}"))?;
        let place = match self.place_image(image, d.usage.target) {
            Ok(p) => p,
            Err(e) => {
                // SAFETY: nobody else knows the image yet.
                unsafe { self.raw.destroy_image(image, None) };
                return Err(e);
            }
        };
        // From here on, dropping `t` cleans up.
        let view = vk::ImageView::null();
        let mut t = Texture { image, view, targets: vec![], desc: d, place, dev: self.clone() };
        let shape = match (d.d > 1, d.array) {
            (true, _) => vk::ImageViewType::TYPE_3D,
            (_, true) => vk::ImageViewType::TYPE_2D_ARRAY,
            _ => vk::ImageViewType::TYPE_2D,
        };
        t.view = self.view(&t, shape, upload::everything(&d))?;
        start::name(&self.names, image, label);
        start::name(&self.names, t.view, label);
        if d.usage.target && d.d == 1 {
            for layer in 0..d.layers {
                let one = upload::everything(&d).level_count(1).base_array_layer(layer).layer_count(1);
                let v = self.view(&t, vk::ImageViewType::TYPE_2D, one)?;
                t.targets.push(v);
                start::name(&self.names, v, label)
            }
        }
        self.core.first_use(&t)?;
        Ok(Arc::new(t))
    }

    /// Can the card make this image? Says why not.
    fn check(&self, d: &TexDesc, i: &vk::ImageCreateInfo) -> Result<(), String> {
        if block(d.fmt).0 > 1 && (d.usage.target || d.usage.storage) {
            return Err("a block format can be neither target nor storage".into());
        }
        // SAFETY: a plain query for the card this device was made from.
        let limits = unsafe {
            self.core.instance.get_physical_device_image_format_properties(
                self.phys,
                i.format,
                i.image_type,
                i.tiling,
                i.usage,
                i.flags,
            )
        }
        .map_err(|e| format!("not possible on this card with the usages {:?}: {e}", i.usage))?;
        let (max, e) = (limits.max_extent, i.extent);
        let sides = [(e.width, max.width), (e.height, max.height), (e.depth, max.depth)];
        let counts = [
            (d.mips, limits.max_mip_levels.min(crate::gpu::full_mips(d.w.max(d.d), d.h))),
            (d.layers, limits.max_array_layers),
        ];
        match sides.iter().chain(&counts).find(|(n, max)| n > max || *n == 0) {
            Some((n, max)) => Err(format!("{n} is outside of what is possible here (1 to {max})")),
            None => Ok(()),
        }
    }

    fn place_image(&self, image: vk::Image, target: bool) -> Result<Place, String> {
        let mut dedicated = vk::MemoryDedicatedRequirements::default();
        let mut need = vk::MemoryRequirements2::default().push_next(&mut dedicated);
        // SAFETY: the image was just made.
        unsafe {
            self.raw.get_image_memory_requirements2(&vk::ImageMemoryRequirementsInfo2::default().image(image), &mut need)
        };
        let need = need.memory_requirements;
        let alone = dedicated.requires_dedicated_allocation == vk::TRUE
            || (target && dedicated.prefers_dedicated_allocation == vk::TRUE);
        let p = lock(&self.core.memory).take(&self.raw, need, Want::Image, Owner::Image(image), alone)?;
        // SAFETY: the place was made for exactly these requirements and belongs to this image alone.
        unsafe { self.raw.bind_image_memory(image, p.memory, p.offset) }.map_err(|e| {
            lock(&self.core.memory).give(&self.raw, p);
            format!("bind: {e}")
        })?;
        Ok(p)
    }

    fn view(
        &self,
        t: &Texture,
        shape: vk::ImageViewType,
        range: vk::ImageSubresourceRange,
    ) -> Result<vk::ImageView, String> {
        let info = vk::ImageViewCreateInfo::default()
            .image(t.image)
            .view_type(shape)
            .format(native(t.desc.fmt))
            .subresource_range(range);
        // SAFETY: the range lies inside the image, the shape fits its type.
        unsafe { self.raw.create_image_view(&info, None) }.map_err(|e| format!("view: {e}"))
    }

    /// A buffer of at least 16 bytes that the processor can write at any time. Begins as zero.
    /// Reading it back with [`read_buf`] is slow when it lies on the card.
    pub fn buf(self: &Arc<Self>, len: usize, label: &str) -> Result<Buf, String> {
        self.mapped_buffer(len, label, Want::Shared)
    }

    fn mapped_buffer(self: &Arc<Self>, len: usize, label: &str, want: Want) -> Result<Buf, String> {
        use vk::BufferUsageFlags as U;
        let len = len.max(16);
        let usage = U::UNIFORM_BUFFER
            | U::STORAGE_BUFFER
            | U::INDEX_BUFFER
            | U::VERTEX_BUFFER
            | U::INDIRECT_BUFFER
            | U::TRANSFER_SRC
            | U::TRANSFER_DST;
        let made = self.core.new_buffer(len as u64, usage, want);
        let (raw, place) = made.map_err(|e| format!("buffer {label} ({len} B): {e}"))?;
        let b = Buffer { raw, len, place, dev: self.clone() };
        if place.mapped == 0 {
            return Err(format!("buffer {label}: not mapped"));
        }
        // SAFETY: mapped for its whole length; nobody else knows the buffer yet.
        unsafe { std::ptr::write_bytes(place.mapped as *mut u8, 0, len) };
        start::name(&self.names, raw, label);
        Ok(Arc::new(b))
    }

    /// Brings tightly packed rows of texels or blocks into the texture: layer after layer, in it mip after mip; volumes slice after slice.
    /// `block` = (side in texels, bytes). `gen_mips`: only the largest mip of each layer is in `data`, the card makes the others.
    /// Returns before the copy has run; every command buffer that is submitted after this call sees the result.
    pub fn upload(
        self: &Arc<Self>,
        t: &Tex,
        d: TexDesc,
        data: &[u8],
        block: (u32, u32),
        gen_mips: bool,
    ) -> Result<(), String> {
        let (is, size) = (&t.desc, |d: &TexDesc| (d.w, d.h, d.d, d.fmt));
        if size(is) != size(&d) || d.layers > is.layers || d.mips > is.mips {
            return Err("upload: the description does not fit the texture".into());
        }
        if block != self::block(d.fmt) {
            return Err(format!("upload: a block of {:?} is not {block:?}", d.fmt));
        }
        if gen_mips && d.mips > 1 && !upload::can_blit(&self.core, self.phys, &d) {
            return Err(format!("upload: this card cannot make mips of {:?}", d.fmt));
        }
        self.core.upload(t, &d, data, block, gen_mips)
    }

    /// The texels of the largest mip of a four-byte texture, row by row, in its own channel order. Waits for the GPU.
    pub fn read(self: &Arc<Self>, t: &Tex, w: u32, h: u32) -> Result<Vec<[u8; 4]>, String> {
        if block(t.desc.fmt) != (1, 4) || w == 0 || h == 0 || w > t.desc.w || h > t.desc.h {
            return Err(format!("read: {w}x{h} of a texture {}x{} {:?}", t.desc.w, t.desc.h, t.desc.fmt));
        }
        let count = w as usize * h as usize;
        let b = self.mapped_buffer(count * 4, "readback", Want::Readback)?;
        let cb = self.begin("readback")?;
        let from = vk::ImageSubresourceLayers::default().aspect_mask(aspect(t.desc.fmt)).layer_count(1);
        let region = [vk::BufferImageCopy2::default()
            .image_subresource(from)
            .image_extent(vk::Extent3D { width: w, height: h, depth: 1 })];
        let copy = vk::CopyImageToBufferInfo2::default()
            .src_image(t.image)
            .src_image_layout(vk::ImageLayout::GENERAL)
            .dst_buffer(b.raw)
            .regions(&region);
        let host = (vk::PipelineStageFlags2::HOST, vk::AccessFlags2::HOST_READ);
        barrier(&self.raw, cb, ANY, upload::COPY_READ);
        // SAFETY: the buffer holds the whole region, which was checked against the texture.
        unsafe { self.raw.cmd_copy_image_to_buffer2(cb, &copy) };
        barrier(&self.raw, cb, upload::COPY_WRITE, host);
        let value = self.core.submit(cb, Box::new(queue::report))?;
        self.core.wait_for(value)?;
        let mut px = vec![[0u8; 4]; count];
        read_buf(&b, &mut px);
        Ok(px)
    }

    // ---------- command buffers ----------

    /// A command buffer that is being recorded. End it with [`Device::submit`] or [`Device::cancel`]: while it is open, nothing that is
    /// dropped can be freed.
    pub fn begin(&self, label: &str) -> Result<vk::CommandBuffer, String> {
        let cb = self.core.begin().map_err(|e| format!("{label}: {e}"))?;
        start::name(&self.names, cb, label);
        Ok(cb)
    }

    /// Ends and submits. `done` runs exactly once, in the order of submission, on the helper thread; its argument says what went
    /// wrong. It runs with an error too when this returns one. It must not call [`Device::wait_idle`] or block.
    pub fn submit(&self, cb: vk::CommandBuffer, done: Done) -> Result<(), String> {
        self.core.submit(cb, done).map(drop)
    }

    /// Throws away what was recorded since [`Device::begin`].
    pub fn cancel(&self, cb: vk::CommandBuffer) {
        self.core.cancel(cb)
    }

    /// Waits until everything submitted so far has finished and its callbacks have returned.
    pub fn wait_idle(&self) {
        self.core.wait_idle()
    }

    /// Bytes of graphics memory in use, in whole blocks.
    pub fn memory_in_use(&self) -> u64 {
        lock(&self.core.memory).total()
    }
}

impl Drop for Device {
    fn drop(&mut self) {
        self.core.quit();
        // The helper finishes the running work and destroys the device. When the last owner was a callback, this is the helper itself.
        if let (false, Some(h)) = (self.core.on_helper(), lock(&self.helper).take()) {
            let _ = h.join();
        }
    }
}

// ---------- textures and buffers ----------

/// An image in the layout GENERAL. Dropping it frees it once the GPU cannot use it any more.
pub struct Texture {
    pub image: vk::Image,
    /// all mips and layers, for shaders
    pub view: vk::ImageView,
    /// the largest mip of each layer, for drawing and for reading inside the pass; empty unless `usage.target`
    pub targets: Vec<vk::ImageView>,
    pub desc: TexDesc,
    place: Place,
    dev: Arc<Device>,
}

impl Drop for Texture {
    fn drop(&mut self) {
        let mut views = std::mem::take(&mut self.targets);
        views.push(self.view);
        self.dev.core.discard(Garbage::Image { image: self.image, views, place: self.place })
    }
}

/// A buffer that the processor sees too. Dropping it frees it once the GPU cannot use it any more.
pub struct Buffer {
    pub raw: vk::Buffer,
    /// bytes
    pub len: usize,
    place: Place,
    dev: Arc<Device>,
}

impl Drop for Buffer {
    fn drop(&mut self) {
        self.dev.core.discard(Garbage::Buffer { buffer: self.raw, place: self.place })
    }
}

pub type Tex = Arc<Texture>;
pub type Buf = Arc<Buffer>;

pub fn buf_len(b: &Buf) -> usize {
    b.len
}

pub fn mip_count(t: &Tex) -> u32 {
    t.desc.mips
}

/// Copies the beginning of the buffer. The GPU must have finished writing and have made it visible for HOST.
pub fn read_buf<T: Pod>(b: &Buf, out: &mut [T]) {
    let out: &mut [u8] = bytemuck::cast_slice_mut(out);
    let n = out.len().min(b.len);
    // SAFETY: mapped for its whole length and coherent, the range is cut to it; `out` is memory of our own.
    unsafe { std::ptr::copy_nonoverlapping(b.place.mapped as *const u8, out.as_mut_ptr(), n) }
}

/// Copies into the buffer from byte `off` on. What does not fit is left out (callers size the buffer first).
pub fn write_buf<T: Pod>(b: &Buf, off: usize, data: &[T]) {
    let src: &[u8] = bytemuck::cast_slice(data);
    let off = off.min(b.len);
    let n = src.len().min(b.len - off);
    debug_assert!(n == src.len());
    // SAFETY: mapped for its whole length and coherent, the range is cut to it; the caller knows that the GPU is not reading it.
    unsafe { std::ptr::copy_nonoverlapping(src.as_ptr(), (b.place.mapped + off) as *mut u8, n) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Block sizes against Vulkan's own format names: the numbers in them are the bits of each channel.
    #[test]
    fn bytes_fit_the_format_names() {
        use Fmt::*;
        let all = [
            R8, Rg8, Rgba8, Rgba8Srgb, Bgra8, Rgb10a2, Rg11b10f, Rg16f, Rgba16f, R32f, Bc5, Bc7, Bc7Srgb, Depth16, Depth32f,
        ];
        for f in all {
            let (side, bytes) = block(f);
            let name = format!("{:?}", native(f));
            if name.starts_with("BC") {
                assert_eq!((side, bytes), (4, 16), "{name}");
                continue;
            }
            let channels = name.split("_PACK").next().unwrap_or("");
            let numbers = channels.split(|c: char| !c.is_ascii_digit()).filter_map(|n| n.parse::<u32>().ok());
            assert_eq!((side, bytes * 8), (1, numbers.sum()), "{name}");
        }
    }

    #[test]
    fn targets_can_be_read_in_the_pass() {
        use vk::ImageUsageFlags as U;
        let color = usage(&TexDesc::new(8, 8, Fmt::Rgba16f).tile_only());
        assert!(color.contains(U::COLOR_ATTACHMENT | U::INPUT_ATTACHMENT | U::SAMPLED));
        let depth = usage(&TexDesc::new(8, 8, Fmt::Depth32f).rt());
        assert!(depth.contains(U::DEPTH_STENCIL_ATTACHMENT) && !depth.contains(U::COLOR_ATTACHMENT));
        assert!(!usage(&TexDesc::new(8, 8, Fmt::Bc7)).intersects(U::INPUT_ATTACHMENT | U::STORAGE));
    }
}
