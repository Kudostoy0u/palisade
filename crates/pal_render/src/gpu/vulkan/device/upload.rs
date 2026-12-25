//! Texels on their way to the card. Everything goes through one staging buffer that is used again and again; the copies are only
//! recorded, into the command buffer that every submission sends ahead (see [`Setup`]). So a thousand small textures cost a few
//! submissions, and the processor waits only when the staging buffer is full.
use super::memory::{Owner, Place, Want};
use super::queue::{lock, Core, Setup};
use super::{aspect, native, Texture};
use crate::gpu::TexDesc;
use ash::vk;

/// Size of the staging buffer in bytes. The longest row (16384 blocks of 16 bytes) fits 256 times.
const ROOM: usize = 64 << 20;
/// Copies start at multiples of this; every block size (1 to 16 bytes) divides it, and cards like 256 best.
const STEP: usize = 256;

/// The buffer that carries texels to the card.
pub struct Staging {
    pub buffer: vk::Buffer,
    place: Place,
    /// bytes in use by copies that were recorded since the last wait
    used: usize,
}

/// One copy: whole rows of blocks of one mip. All in texels, `from` and `len` in bytes of the caller's data.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Piece {
    pub layer: u32,
    pub mip: u32,
    pub y: u32,
    pub z: u32,
    pub w: u32,
    pub h: u32,
    pub d: u32,
    pub from: usize,
    pub len: usize,
}

/// Bytes of one row of blocks and number of rows. `block` = (width and height in texels, bytes).
pub fn rows(w: u32, h: u32, block: (u32, u32)) -> (usize, usize) {
    let side = block.0.max(1);
    (w.div_ceil(side) as usize * block.1 as usize, h.div_ceil(side) as usize)
}

/// Cuts tightly packed data (layer after layer, in it mip after mip) into copies of at most `room` bytes.
pub fn pieces(d: &TexDesc, mips: u32, block: (u32, u32), have: usize, room: usize) -> Result<Vec<Piece>, String> {
    let mut list = vec![];
    let mut from = 0usize;
    for layer in 0..d.layers {
        for mip in 0..mips {
            let size = |n: u32| n.checked_shr(mip).unwrap_or(0).max(1);
            let (w, h, depth) = (size(d.w), size(d.h), size(d.d));
            let (row, count) = rows(w, h, block);
            let slice = row * count;
            if from + slice * depth as usize > have {
                return Err(format!("texture data too short: layer {layer} mip {mip}"));
            }
            if slice * depth as usize <= room {
                let len = slice * depth as usize;
                list.push(Piece { layer, mip, y: 0, z: 0, w, h, d: depth, from, len });
                from += len;
                continue;
            }
            let at_once = room / row.max(1);
            if at_once == 0 {
                return Err(format!("a row of {row} bytes does not fit into the staging buffer"));
            }
            for z in 0..depth {
                for first in (0..count).step_by(at_once) {
                    let n = at_once.min(count - first);
                    let y = first as u32 * block.0;
                    let h = (n as u32 * block.0).min(h - y);
                    list.push(Piece { layer, mip, y, z, w, h, d: 1, from, len: n * row });
                    from += n * row
                }
            }
        }
    }
    Ok(list)
}

/// Everything before this point is finished and visible for `stage`, and the other way round. Images stay in GENERAL, so one
/// barrier over all memory is enough.
pub fn barrier(raw: &ash::Device, cb: vk::CommandBuffer, from: Access, to: Access) {
    let b = [vk::MemoryBarrier2::default()
        .src_stage_mask(from.0)
        .src_access_mask(from.1)
        .dst_stage_mask(to.0)
        .dst_access_mask(to.1)];
    let info = vk::DependencyInfo::default().memory_barriers(&b);
    // SAFETY: `cb` is being recorded by the caller, outside of a render pass.
    unsafe { raw.cmd_pipeline_barrier2(cb, &info) }
}

/// Stages and kinds of access, one side of a barrier.
pub type Access = (vk::PipelineStageFlags2, vk::AccessFlags2);
pub const ANY: Access = (
    vk::PipelineStageFlags2::ALL_COMMANDS,
    vk::AccessFlags2::from_raw(vk::AccessFlags2::MEMORY_READ.as_raw() | vk::AccessFlags2::MEMORY_WRITE.as_raw()),
);
pub const COPY_READ: Access = (vk::PipelineStageFlags2::ALL_TRANSFER, vk::AccessFlags2::TRANSFER_READ);
pub const COPY_WRITE: Access = (vk::PipelineStageFlags2::ALL_TRANSFER, vk::AccessFlags2::TRANSFER_WRITE);

impl Core {
    /// The command buffer that runs before everything that is submitted later.
    pub fn setup_list(&self, s: &mut Setup) -> Result<vk::CommandBuffer, String> {
        match s.cb {
            Some(cb) => Ok(cb),
            None => {
                let cb = self.begin()?;
                s.cb = Some(cb);
                Ok(cb)
            }
        }
    }

    /// Brings a new image into the layout GENERAL. What passes draw into or compute begins as zero, as it does on Metal.
    pub fn first_use(&self, t: &Texture) -> Result<(), String> {
        let mut setup = lock(&self.setup);
        let cb = self.setup_list(&mut setup)?;
        let all = [everything(&t.desc)];
        let clear = t.desc.usage.target || t.desc.usage.storage;
        let to = if clear { COPY_WRITE } else { ANY };
        let b = [vk::ImageMemoryBarrier2::default()
            .src_stage_mask(vk::PipelineStageFlags2::NONE)
            .dst_stage_mask(to.0)
            .dst_access_mask(to.1)
            .old_layout(vk::ImageLayout::UNDEFINED)
            .new_layout(vk::ImageLayout::GENERAL)
            .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
            .image(t.image)
            .subresource_range(all[0])];
        let info = vk::DependencyInfo::default().image_memory_barriers(&b);
        // SAFETY: the list is being recorded and locked; the image is new, has TRANSFER_DST and is not a block format when it is cleared
        // (block formats can be neither target nor storage, `tex` refuses that).
        unsafe {
            self.raw.cmd_pipeline_barrier2(cb, &info);
            if clear && aspect(t.desc.fmt) == vk::ImageAspectFlags::DEPTH {
                let zero = vk::ClearDepthStencilValue::default();
                self.raw.cmd_clear_depth_stencil_image(cb, t.image, vk::ImageLayout::GENERAL, &zero, &all)
            } else if clear {
                let zero = vk::ClearColorValue::default();
                self.raw.cmd_clear_color_image(cb, t.image, vk::ImageLayout::GENERAL, &zero, &all)
            }
        }
        if clear {
            barrier(&self.raw, cb, COPY_WRITE, ANY)
        }
        Ok(())
    }

    /// Records the copies of `data` into `t`, and the smaller mips if `gen_mips` (`data` then holds only the first of each layer).
    pub fn upload(&self, t: &Texture, d: &TexDesc, data: &[u8], block: (u32, u32), gen_mips: bool) -> Result<(), String> {
        let list = pieces(d, if gen_mips { 1 } else { d.mips }, block, data.len(), ROOM)?;
        let mut setup = lock(&self.setup);
        let cb = self.setup_list(&mut setup)?;
        // the texture may be in use by an earlier frame
        barrier(&self.raw, cb, ANY, COPY_WRITE);
        for p in list {
            let bytes = p.from.checked_add(p.len).and_then(|end| data.get(p.from..end)).ok_or("texture data too short")?;
            let at = self.stage(&mut setup, bytes)?;
            // `stage` may have sent the list away and begun a new one
            let cb = self.setup_list(&mut setup)?;
            let Some(from) = setup.staging.as_ref().map(|s| s.buffer) else { return Err("no staging buffer".into()) };
            let what = vk::ImageSubresourceLayers::default()
                .aspect_mask(aspect(d.fmt))
                .mip_level(p.mip)
                .base_array_layer(p.layer)
                .layer_count(1);
            let region = [vk::BufferImageCopy2::default()
                .buffer_offset(at)
                .image_subresource(what)
                .image_offset(vk::Offset3D { x: 0, y: p.y as i32, z: p.z as i32 })
                .image_extent(vk::Extent3D { width: p.w, height: p.h, depth: p.d })];
            let copy = vk::CopyBufferToImageInfo2::default()
                .src_buffer(from)
                .dst_image(t.image)
                .dst_image_layout(vk::ImageLayout::GENERAL)
                .regions(&region);
            // SAFETY: the bytes lie in the staging buffer from `at` on, tightly packed; `Device::upload` checked that `d` fits the image;
            // the pieces cover each texel once, so the copies need no barrier between them.
            unsafe { self.raw.cmd_copy_buffer_to_image2(cb, &copy) }
        }
        let cb = self.setup_list(&mut setup)?;
        if gen_mips && d.mips > 1 {
            self.smaller_mips(cb, t, d)
        }
        barrier(&self.raw, cb, COPY_WRITE, ANY);
        Ok(())
    }

    /// Each mip from the one above it, half the size, averaged. sRGB formats are averaged as light, not as bytes.
    fn smaller_mips(&self, cb: vk::CommandBuffer, t: &Texture, d: &TexDesc) {
        let level = |mip: u32| {
            vk::ImageSubresourceLayers::default().aspect_mask(aspect(d.fmt)).mip_level(mip).layer_count(d.layers)
        };
        let corner = |mip: u32| {
            let size = |n: u32| n.checked_shr(mip).unwrap_or(0).max(1) as i32;
            [vk::Offset3D::default(), vk::Offset3D { x: size(d.w), y: size(d.h), z: size(d.d) }]
        };
        for mip in 1..d.mips {
            // the level above was written by a copy or by the blit before
            barrier(&self.raw, cb, COPY_WRITE, (COPY_READ.0, COPY_READ.1 | COPY_WRITE.1));
            let region = [vk::ImageBlit2::default()
                .src_subresource(level(mip - 1))
                .src_offsets(corner(mip - 1))
                .dst_subresource(level(mip))
                .dst_offsets(corner(mip))];
            let blit = vk::BlitImageInfo2::default()
                .src_image(t.image)
                .src_image_layout(vk::ImageLayout::GENERAL)
                .dst_image(t.image)
                .dst_image_layout(vk::ImageLayout::GENERAL)
                .regions(&region)
                .filter(vk::Filter::LINEAR);
            // SAFETY: both mips exist (`Device::upload` checked), have the transfer usages, and the format can be blitted with a filter.
            unsafe { self.raw.cmd_blit_image2(cb, &blit) }
        }
    }

    /// Copies `bytes` into the staging buffer and says where. Waits for the GPU when there is no room left.
    fn stage(&self, setup: &mut Setup, bytes: &[u8]) -> Result<u64, String> {
        if setup.staging.is_none() {
            let (buffer, place) = self.new_buffer(ROOM as u64, vk::BufferUsageFlags::TRANSFER_SRC, Want::Staging)?;
            setup.staging = Some(Staging { buffer, place, used: 0 })
        }
        let used = setup.staging.as_ref().map_or(0, |s| s.used);
        if used + bytes.len() > ROOM {
            // Copies that somebody else's `submit` sent away may still read here too: wait for the newest submission of all.
            let value = match self.flush(setup)? {
                Some(v) => v,
                None => self.last_value(),
            };
            self.wait_for(value)?;
            if let Some(s) = &mut setup.staging {
                s.used = 0
            }
        }
        let s = setup.staging.as_mut().ok_or("no staging buffer")?;
        let at = s.used;
        if s.place.mapped == 0 || at + bytes.len() > ROOM {
            return Err(format!("{} bytes do not fit into the staging buffer", bytes.len()));
        }
        // SAFETY: mapped for its whole length, the range was just checked, and no recorded copy reads from it (`used` only grows between waits).
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), (s.place.mapped + at) as *mut u8, bytes.len()) };
        s.used = (at + bytes.len()).next_multiple_of(STEP);
        Ok(at as u64)
    }

    /// A buffer with memory. Not filled.
    pub fn new_buffer(&self, len: u64, usage: vk::BufferUsageFlags, want: Want) -> Result<(vk::Buffer, Place), String> {
        let info = vk::BufferCreateInfo::default().size(len).usage(usage).sharing_mode(vk::SharingMode::EXCLUSIVE);
        // SAFETY: `len` is not zero (all callers see to it), the usages need no extension.
        let buffer = unsafe { self.raw.create_buffer(&info, None) }.map_err(|e| format!("create: {e}"))?;
        let mut dedicated = vk::MemoryDedicatedRequirements::default();
        let mut need = vk::MemoryRequirements2::default().push_next(&mut dedicated);
        // SAFETY: the buffer was just made.
        unsafe {
            self.raw.get_buffer_memory_requirements2(&vk::BufferMemoryRequirementsInfo2::default().buffer(buffer), &mut need)
        };
        let need = need.memory_requirements;
        let alone = dedicated.requires_dedicated_allocation == vk::TRUE;
        let place = lock(&self.memory).take(&self.raw, need, want, Owner::Buffer(buffer), alone);
        let bound = place.and_then(|p| {
            // SAFETY: the place was made for exactly these requirements and belongs to this buffer alone.
            match unsafe { self.raw.bind_buffer_memory(buffer, p.memory, p.offset) } {
                Ok(()) => Ok(p),
                Err(e) => {
                    lock(&self.memory).give(&self.raw, p);
                    Err(format!("bind: {e}"))
                }
            }
        });
        // SAFETY: nobody else knows the buffer yet.
        bound.map(|p| (buffer, p)).inspect_err(|_| unsafe { self.raw.destroy_buffer(buffer, None) })
    }
}

/// All mips and layers.
pub fn everything(d: &TexDesc) -> vk::ImageSubresourceRange {
    vk::ImageSubresourceRange::default().aspect_mask(aspect(d.fmt)).level_count(d.mips).layer_count(d.layers)
}

/// Can the card make smaller mips of this format by itself?
pub fn can_blit(core: &Core, phys: vk::PhysicalDevice, d: &TexDesc) -> bool {
    use vk::FormatFeatureFlags as F;
    // SAFETY: the card belongs to this instance.
    let p = unsafe { core.instance.get_physical_device_format_properties(phys, native(d.fmt)) };
    p.optimal_tiling_features.contains(F::BLIT_SRC | F::BLIT_DST | F::SAMPLED_IMAGE_FILTER_LINEAR)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gpu::Fmt;

    #[test]
    fn rows_of_blocks() {
        assert_eq!(rows(5, 3, (1, 4)), (20, 3));
        assert_eq!(rows(5, 3, (4, 16)), (32, 1));
        assert_eq!(rows(1, 1, (4, 16)), (16, 1), "the smallest mips still take a whole block");
        assert_eq!(rows(64, 64, (4, 16)), (256, 16));
    }

    #[test]
    fn layers_then_mips() {
        let d = TexDesc::new(8, 8, Fmt::Bc7).layers(2).mips(4);
        let bytes = 64 + 16 + 16 + 16;
        let p = pieces(&d, 4, (4, 16), 2 * bytes, 1 << 20).unwrap();
        let order: Vec<_> = p.iter().map(|p| (p.layer, p.mip, p.from, p.len)).collect();
        assert_eq!(order[..4], [(0, 0, 0, 64), (0, 1, 64, 16), (0, 2, 80, 16), (0, 3, 96, 16)]);
        assert_eq!(order[4], (1, 0, bytes, 64));
        assert!(pieces(&d, 4, (4, 16), 2 * bytes - 1, 1 << 20).is_err(), "too short");
    }

    /// Whatever the room, the pieces cover the data once, in order, and every texel of the mip.
    #[test]
    fn small_rooms_split() {
        let flat = TexDesc::new(100, 50, Fmt::Bc7);
        let volume = TexDesc::new(16, 10, Fmt::Rg8).depth3(6);
        for (d, block, len) in [(flat, (4u32, 16u32), 25 * 13 * 16), (volume, (1, 2), 16 * 10 * 6 * 2)] {
            for room in [400, 1000, 3000, 1 << 20] {
                let p = pieces(&d, 1, block, len, room).unwrap();
                let mut at = 0;
                for q in &p {
                    assert_eq!(q.from, at);
                    assert!(q.len <= room && q.y % block.0 == 0);
                    assert!(q.h % block.0 == 0 || q.y + q.h == d.h, "part of a block only at the edge");
                    let (row, n) = rows(q.w, q.h, block);
                    assert_eq!(row * n * q.d as usize, q.len);
                    at += q.len
                }
                assert_eq!(at, len);
                assert_eq!(p.iter().map(|q| q.h * q.d).sum::<u32>(), d.h * d.d);
            }
        }
        assert!(pieces(&flat, 1, (4, 16), 25 * 13 * 16, 100).is_err(), "not even one row fits");
    }
}
