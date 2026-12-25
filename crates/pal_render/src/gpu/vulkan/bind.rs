//! What shaders read and write while a command list is recorded:
//! buffers, textures, colour targets of the running pass, small constants, samplers.
//! [`Shared`] belongs to the device, a [`Binder`] to one command list. The numbers are those of `common.slang`:
//!
//! | What | Binding |
//! |---|---|
//! | buffer n | n, to 15 |
//! | texture n, sampled or written | 16 + n, to 39 |
//! | sampler n | 40 + n, fixed in the layout and never bound |
//! | colour target n, read inside the pass | 48 + n |
//!
//! Set 0 is for vertex and compute shaders, set 1 for fragment shaders. Whether a buffer is a uniform or a storage buffer says the shader
//! ([`super::spirv`]), so nobody keeps a table by hand.
use super::device::{write_buf, Buf, Device, Tex};
use super::shaders::Pipeline;
use super::spirv::{Kind, Resource, View};
use super::Gpu;
use crate::gpu::{Fmt, TexDesc};
use ash::vk;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

const BUFFERS: usize = 16;
const TEXTURES: usize = 24;
const TILES: usize = 8;
const TEXTURE_BASE: u32 = 16;
const SAMPLER_BASE: u32 = 40;
const TILE_BASE: u32 = 48;
/// Everything of a set that is written, samplers left out.
const WRITES: usize = BUFFERS + TEXTURES + TILES;
/// Descriptor sets of one pool. A command list takes another pool when it needs more.
const POOL_SETS: u32 = 512;
/// Bytes of one buffer for small constants.
const SMALL: usize = 64 << 10;
/// Every offset Vulkan can ask for divides this.
const ALIGN: usize = 256;
/// The buffer that stands in for one that is not bound.
const EMPTY_BYTES: usize = 64 << 10;

/// The shader stage a slot belongs to. Compute shaders use `Vertex`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Vertex = 0,
    Fragment = 1,
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

fn descriptor(k: Kind) -> vk::DescriptorType {
    use vk::DescriptorType as D;
    match k {
        Kind::Uniform => D::UNIFORM_BUFFER,
        Kind::Storage => D::STORAGE_BUFFER,
        Kind::Sampled => D::SAMPLED_IMAGE,
        Kind::StorageImage => D::STORAGE_IMAGE,
        Kind::Sampler => D::SAMPLER,
        Kind::Tile => D::INPUT_ATTACHMENT,
    }
}

/// First binding and number of slots for a sort of resource.
fn range(k: Kind, samplers: usize) -> (u32, usize) {
    match k {
        Kind::Uniform | Kind::Storage => (0, BUFFERS),
        Kind::Sampled | Kind::StorageImage => (TEXTURE_BASE, TEXTURES),
        Kind::Sampler => (SAMPLER_BASE, samplers),
        Kind::Tile => (TILE_BASE, TILES),
    }
}

/// The slot number of a resource, or what is wrong with its binding.
fn slot(r: &Resource, samplers: usize) -> Result<usize, String> {
    let (first, n) = range(r.kind, samplers);
    let i = r.binding.checked_sub(first).map(|i| i as usize).filter(|i| *i < n && r.count == 1);
    i.ok_or_else(|| format!("{:?} x {} at binding {} is not in the plan of bind.rs", r.kind, r.count, r.binding))
}

// ---------- shared by all command lists ----------

/// The slots of one descriptor set as one or more pipelines use them.
pub struct SetLayout {
    pub raw: vk::DescriptorSetLayout,
    /// what is written, by binding; samplers are part of the layout
    slots: Vec<(usize, Resource)>,
    /// bit n: binding n is written
    mask: u64,
}

/// Textures and a buffer full of zeros, for slots that only a switched-off part of a shader names.
struct Empty {
    flat: Tex,
    array: Tex,
    volume: Tex,
    shadow: Tex,
    shadow_array: Tex,
    buffer: Buf,
}

impl Empty {
    fn new(dev: &Arc<Device>) -> Result<Empty, String> {
        // targets and storage textures begin as zero
        let image = |d: TexDesc| dev.tex(d, "empty");
        let flat = |f: Fmt| TexDesc::new(1, 1, f).rt();
        Ok(Empty {
            flat: image(flat(Fmt::Rgba8))?,
            array: image(flat(Fmt::Rgba8).layers(1))?,
            volume: image(TexDesc::new(2, 2, Fmt::Rgba16f).depth3(2).rw())?,
            shadow: image(flat(Fmt::Depth16))?,
            shadow_array: image(flat(Fmt::Depth16).layers(1))?,
            buffer: dev.buf(EMPTY_BYTES, "empty")?,
        })
    }

    fn view(&self, v: Option<View>) -> vk::ImageView {
        match v {
            Some(View::Array) => self.array.view,
            Some(View::Volume) => self.volume.view,
            Some(View::Shadow) => self.shadow.view,
            Some(View::ShadowArray) => self.shadow_array.view,
            Some(View::Flat) | None => self.flat.view,
        }
    }
}

/// Used up by a command list and ready for the next one.
#[derive(Default)]
struct Stock {
    pools: Vec<vk::DescriptorPool>,
    small: Vec<Buf>,
    /// all pools ever made, for the end
    made: Vec<vk::DescriptorPool>,
}

type SetKey = (vk::ShaderStageFlags, Vec<Resource>);

/// Samplers, layouts, the pipeline cache and the stock of descriptor pools: one for each device, used by all threads.
pub struct Shared {
    pub(super) dev: Arc<Device>,
    pub(super) cache: vk::PipelineCache,
    samplers: Vec<vk::Sampler>,
    sets: Mutex<HashMap<SetKey, Arc<SetLayout>>>,
    layouts: Mutex<HashMap<Vec<vk::DescriptorSetLayout>, vk::PipelineLayout>>,
    stock: Mutex<Stock>,
    empty: Empty,
}

impl Shared {
    pub fn new(dev: &Arc<Device>) -> Result<Shared, String> {
        let empty = Empty::new(dev)?;
        // SAFETY: an empty description; the cache is destroyed in `drop`.
        let cache = unsafe { dev.raw.create_pipeline_cache(&vk::PipelineCacheCreateInfo::default(), None) };
        let mut s = Shared {
            dev: dev.clone(),
            cache: cache.map_err(|e| format!("pipeline cache: {e}"))?,
            samplers: vec![],
            sets: Mutex::default(),
            layouts: Mutex::default(),
            stock: Mutex::default(),
            empty,
        };
        for info in samplers(dev.limits.max_sampler_anisotropy) {
            // SAFETY: a complete description. What exists already is destroyed in `drop` if this one fails.
            s.samplers.push(unsafe { dev.raw.create_sampler(&info, None) }.map_err(|e| format!("sampler: {e}"))?)
        }
        Ok(s)
    }

    /// The layout of one set for these resources. Equal ones are the same object.
    pub(super) fn set_layout(
        &self,
        resources: &[Resource],
        stages: vk::ShaderStageFlags,
    ) -> Result<Arc<SetLayout>, String> {
        let key = (stages, resources.to_vec());
        let mut sets = lock(&self.sets);
        if let Some(l) = sets.get(&key) {
            return Ok(l.clone());
        }
        let (mut slots, mut mask, mut bindings) = (vec![], 0, vec![]);
        for r in resources {
            let i = slot(r, self.samplers.len())?;
            let b = vk::DescriptorSetLayoutBinding::default().binding(r.binding).stage_flags(stages);
            let b = b.descriptor_type(descriptor(r.kind));
            bindings.push(if r.kind == Kind::Sampler {
                b.immutable_samplers(self.samplers.get(i..=i).unwrap_or_default())
            } else {
                slots.push((i, r.clone()));
                mask |= 1 << r.binding;
                b.descriptor_count(1)
            })
        }
        let info = vk::DescriptorSetLayoutCreateInfo::default().bindings(&bindings);
        // SAFETY: `bindings` and the samplers in them live until the call returns; the samplers live as long as the layout.
        let raw = unsafe { self.dev.raw.create_descriptor_set_layout(&info, None) };
        let made = Arc::new(SetLayout { raw: raw.map_err(|e| format!("set layout: {e}"))?, slots, mask });
        sets.insert(key, made.clone());
        Ok(made)
    }

    pub(super) fn pipeline_layout(&self, sets: &[Arc<SetLayout>]) -> Result<vk::PipelineLayout, String> {
        let raw: Vec<_> = sets.iter().map(|s| s.raw).collect();
        let mut layouts = lock(&self.layouts);
        if let Some(l) = layouts.get(&raw) {
            return Ok(*l);
        }
        let info = vk::PipelineLayoutCreateInfo::default().set_layouts(&raw);
        // SAFETY: the set layouts belong to `self.sets`, which never gives one away.
        let made = unsafe { self.dev.raw.create_pipeline_layout(&info, None) };
        let made = made.map_err(|e| format!("pipeline layout: {e}"))?;
        layouts.insert(raw, made);
        Ok(made)
    }

    fn pool(&self) -> Result<vk::DescriptorPool, String> {
        if let Some(p) = lock(&self.stock).pools.pop() {
            return Ok(p);
        }
        let size = |ty, per_set: u32| vk::DescriptorPoolSize { ty, descriptor_count: POOL_SETS * per_set };
        use vk::DescriptorType as D;
        // on average; what runs out first closes the pool
        let sizes = [
            size(D::UNIFORM_BUFFER, 2),
            size(D::STORAGE_BUFFER, 6),
            size(D::SAMPLED_IMAGE, 12),
            size(D::STORAGE_IMAGE, 1),
            size(D::SAMPLER, 6),
            size(D::INPUT_ATTACHMENT, 2),
        ];
        let info = vk::DescriptorPoolCreateInfo::default().max_sets(POOL_SETS).pool_sizes(&sizes);
        // SAFETY: a complete description; the pool is destroyed in `drop`.
        let p = unsafe { self.dev.raw.create_descriptor_pool(&info, None) };
        let p = p.map_err(|e| format!("descriptor pool: {e}"))?;
        lock(&self.stock).made.push(p);
        Ok(p)
    }

    /// A buffer for small constants with room for `bytes`.
    fn small(&self, bytes: usize) -> Result<Buf, String> {
        if bytes <= SMALL {
            if let Some(b) = lock(&self.stock).small.pop() {
                return Ok(b);
            }
        }
        self.dev.buf(bytes.max(SMALL), "small constants")
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        let sets = std::mem::take(&mut *lock(&self.sets));
        let layouts = std::mem::take(&mut *lock(&self.layouts));
        let pools = std::mem::take(&mut lock(&self.stock).made);
        let raw = &self.dev.raw;
        // SAFETY: every Binder and every pipeline holds an Arc of this, so none is left; a Binder goes only when the GPU has finished
        // its command list. Destroyed in the reverse order of their making, each exactly once.
        unsafe {
            pools.into_iter().for_each(|p| raw.destroy_descriptor_pool(p, None));
            layouts.into_values().for_each(|l| raw.destroy_pipeline_layout(l, None));
            sets.into_values().for_each(|s| raw.destroy_descriptor_set_layout(s.raw, None));
            self.samplers.drain(..).for_each(|s| raw.destroy_sampler(s, None));
            raw.destroy_pipeline_cache(self.cache, None)
        }
    }
}

/// The samplers of common.slang, in its order.
fn samplers(max_anisotropy: f32) -> [vk::SamplerCreateInfo<'static>; 6] {
    use vk::{Filter as F, SamplerAddressMode as A, SamplerMipmapMode as M};
    let (clamp, repeat) = (A::CLAMP_TO_EDGE, A::REPEAT);
    // without mips: only the largest one is ever read
    let make = |address, filter, mips: bool, anisotropy: f32| {
        let mip = if mips { M::LINEAR } else { M::NEAREST };
        let anisotropy = anisotropy.min(max_anisotropy);
        vk::SamplerCreateInfo::default()
            .mag_filter(filter)
            .min_filter(filter)
            .mipmap_mode(mip)
            .address_mode_u(address)
            .address_mode_v(address)
            .address_mode_w(address)
            .anisotropy_enable(anisotropy > 1.0)
            .max_anisotropy(anisotropy.max(1.0))
            .max_lod(if mips { vk::LOD_CLAMP_NONE } else { 0.0 })
    };
    [
        make(clamp, F::LINEAR, true, 1.0),
        make(repeat, F::LINEAR, true, 1.0),
        make(clamp, F::NEAREST, false, 1.0),
        make(repeat, F::LINEAR, true, 4.0),
        make(repeat, F::LINEAR, true, 8.0),
        make(clamp, F::LINEAR, false, 1.0).compare_enable(true).compare_op(vk::CompareOp::LESS_OR_EQUAL),
    ]
}

// ---------- one command list ----------

/// Part of a buffer. A null `buffer`: nothing is bound.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
struct Part {
    buffer: vk::Buffer,
    offset: usize,
    /// bytes from `offset` to the end of the buffer
    len: usize,
}

/// What is bound for one stage, and the descriptor set that was made from it last.
#[derive(Default)]
struct Slots {
    buffers: [Part; BUFFERS],
    textures: [vk::ImageView; TEXTURES],
    /// bit n: binding n is not what `set` holds
    changed: u64,
    layout: vk::DescriptorSetLayout,
    set: vk::DescriptorSet,
}

/// Descriptors and small constants of one command list. Goes back to the shared stock when the GPU has finished.
/// A Binder that is dropped instead is never used again, its pools are freed with the device.
pub struct Binder {
    shared: Arc<Shared>,
    stages: [Slots; 2],
    tiles: [vk::ImageView; TILES],
    /// layout and sort of the sets that the command buffer has now
    bound: (vk::PipelineLayout, vk::PipelineBindPoint),
    pools: Vec<vk::DescriptorPool>,
    small: Vec<Buf>,
    /// bytes in use of the last buffer in `small`
    used: usize,
    /// something went wrong in a call that has no result; the next `flush` says so
    failed: Option<String>,
}

impl Binder {
    pub fn new(g: &Gpu) -> Result<Binder, String> {
        Ok(Binder {
            shared: g.shared.clone(),
            stages: Default::default(),
            tiles: Default::default(),
            bound: Default::default(),
            pools: vec![],
            small: vec![],
            used: 0,
            failed: None,
        })
    }

    fn stage(&mut self, s: Stage) -> &mut Slots {
        let [vertex, fragment] = &mut self.stages;
        match s {
            Stage::Vertex => vertex,
            Stage::Fragment => fragment,
        }
    }

    fn part(&mut self, s: Stage, slot: usize, p: Part) {
        let stage = self.stage(s);
        match stage.buffers.get_mut(slot) {
            Some(b) if *b != p => {
                *b = p;
                stage.changed |= 1 << slot
            }
            Some(_) => {}
            None => self.failed = Some(format!("{s:?} buffer slot {slot} does not exist")),
        }
    }

    /// From byte `offset` on; the shader says how much of it is seen. The caller keeps the buffer until the list is submitted.
    pub fn buffer(&mut self, s: Stage, slot: usize, b: &Buf, offset: usize) {
        self.part(s, slot, Part { buffer: b.raw, offset, len: b.len.saturating_sub(offset) })
    }

    pub fn texture(&mut self, s: Stage, slot: usize, t: &Tex) {
        let stage = self.stage(s);
        match stage.textures.get_mut(slot) {
            Some(v) if *v != t.view => {
                *v = t.view;
                stage.changed |= 1 << (TEXTURE_BASE as usize + slot)
            }
            Some(_) => {}
            None => self.failed = Some(format!("{s:?} texture slot {slot} does not exist")),
        }
    }

    /// A few constants, copied at once.
    pub fn bytes(&mut self, s: Stage, slot: usize, data: &[u8]) {
        let len = data.len().max(1).next_multiple_of(ALIGN);
        if self.small.last().is_none_or(|b| b.len - self.used < len) {
            match self.shared.small(len) {
                Ok(b) => self.small.push(b),
                Err(e) => return self.failed = Some(e),
            }
            self.used = 0
        }
        let Some(b) = self.small.last() else { return };
        write_buf(b, self.used, data);
        let p = Part { buffer: b.raw, offset: self.used, len };
        self.used += len;
        self.part(s, slot, p)
    }

    /// The colour targets of the pass that begins, in order. Call it after [`Binder::reset`].
    pub fn tiles(&mut self, t: &[&Tex]) {
        for (i, v) in self.tiles.iter_mut().enumerate() {
            *v = t.get(i).and_then(|t| t.targets.first()).copied().unwrap_or_default()
        }
        self.stage(Stage::Fragment).changed |= ((1 << TILES) - 1) << TILE_BASE
    }

    /// A new pass: nothing is bound any more. Memory stays in use until [`Binder::give_back`].
    pub fn reset(&mut self) {
        self.stages = Default::default();
        self.tiles = Default::default();
        self.bound = Default::default()
    }

    /// Before every draw or dispatch, with the pipeline that is bound (binding it is the caller's work). Writes and binds only what changed.
    /// `false`: the pipeline is empty because a shader is missing, leave the draw out.
    pub fn flush(
        &mut self,
        cb: vk::CommandBuffer,
        at: vk::PipelineBindPoint,
        p: &Pipeline,
    ) -> Result<bool, String> {
        if let Some(e) = self.failed.take() {
            return Err(format!("{}: {e}", p.label));
        }
        if p.raw == vk::Pipeline::null() {
            return Ok(false);
        }
        let mut bind = self.bound != (p.layout, at);
        for (stage, layout) in [Stage::Vertex, Stage::Fragment].into_iter().zip(&p.sets) {
            let s = self.stage(stage);
            if s.layout != layout.raw || s.changed & layout.mask != 0 {
                let set = self.write(stage, layout, p)?;
                let s = self.stage(stage);
                (s.layout, s.set, s.changed) = (layout.raw, set, 0);
                bind = true
            }
        }
        if bind {
            let [a, b] = &self.stages;
            let sets = [a.set, b.set];
            let sets = sets.get(..p.sets.len()).unwrap_or(&sets);
            // SAFETY: `cb` is being recorded by the caller; the sets were made for these layouts and are not written again before
            // the command list has finished.
            unsafe { self.shared.dev.raw.cmd_bind_descriptor_sets(cb, at, p.layout, 0, sets, &[]) };
            self.bound = (p.layout, at)
        }
        Ok(true)
    }

    fn allocate(&mut self, layout: &SetLayout) -> Result<vk::DescriptorSet, String> {
        let layouts = [layout.raw];
        let mut fresh = false;
        loop {
            if let Some(pool) = self.pools.last() {
                let info = vk::DescriptorSetAllocateInfo::default().descriptor_pool(*pool).set_layouts(&layouts);
                let mut set = vk::DescriptorSet::null();
                let raw = &self.shared.dev.raw;
                // SAFETY: exactly one set is asked for and `set` has room for it. Only this Binder uses the pool.
                // The function itself instead of ash's wrapper, which makes a Vec for every call.
                let r = unsafe { (raw.fp_v1_0().allocate_descriptor_sets)(raw.handle(), &info, &mut set) };
                match r {
                    vk::Result::SUCCESS => return Ok(set),
                    vk::Result::ERROR_OUT_OF_POOL_MEMORY | vk::Result::ERROR_FRAGMENTED_POOL if !fresh => {}
                    e => return Err(format!("descriptor set: {e}")),
                }
            }
            self.pools.push(self.shared.pool()?);
            fresh = true
        }
    }

    /// A new descriptor set with what is bound now.
    fn write(&mut self, stage: Stage, layout: &SetLayout, p: &Pipeline) -> Result<vk::DescriptorSet, String> {
        let set = self.allocate(layout)?;
        let s = &self.stages[stage as usize];
        let (empty, limits) = (&self.shared.empty, &self.shared.dev.limits);
        let mut buffers = [vk::DescriptorBufferInfo::default(); WRITES];
        let mut images = [vk::DescriptorImageInfo::default(); WRITES];
        let mut missing = 0u64;
        for (((i, r), buffer), image) in layout.slots.iter().zip(&mut buffers).zip(&mut images) {
            let mut view = match r.kind {
                Kind::Uniform | Kind::Storage => {
                    let mut b = s.buffers.get(*i).copied().unwrap_or_default();
                    if b.buffer == vk::Buffer::null() {
                        missing |= 1 << r.binding;
                        b = Part { buffer: empty.buffer.raw, offset: 0, len: empty.buffer.len }
                    }
                    *buffer = part_info(&b, r, limits).map_err(|e| format!("{}: {stage:?} buffer {i}: {e}", p.label))?;
                    continue;
                }
                Kind::Tile => self.tiles.get(*i).copied().unwrap_or_default(),
                _ => s.textures.get(*i).copied().unwrap_or_default(),
            };
            if view == vk::ImageView::null() {
                missing |= 1 << r.binding;
                if r.kind != Kind::Sampled {
                    return Err(format!("{}: {stage:?} {:?} {i} is not bound", p.label, r.kind));
                }
                view = empty.view(r.view)
            }
            *image = vk::DescriptorImageInfo::default().image_view(view).image_layout(vk::ImageLayout::GENERAL)
        }
        if missing != 0 {
            p.not_bound(stage, missing)?
        }
        let mut writes = [vk::WriteDescriptorSet::default(); WRITES];
        let infos = buffers.chunks_exact(1).zip(images.chunks_exact(1));
        for ((w, (_, r)), (buffer, image)) in writes.iter_mut().zip(&layout.slots).zip(infos) {
            let x = vk::WriteDescriptorSet::default().dst_set(set).dst_binding(r.binding);
            let x = x.descriptor_type(descriptor(r.kind));
            let is_buffer = matches!(r.kind, Kind::Uniform | Kind::Storage);
            *w = if is_buffer { x.buffer_info(buffer) } else { x.image_info(image) }
        }
        let writes = writes.get(..layout.slots.len()).ok_or("too many slots")?;
        // SAFETY: `set` is new and unknown to the GPU; the infos live until the call returns; buffers and views are alive, because the
        // caller keeps what it binds until the list is submitted.
        unsafe { self.shared.dev.raw.update_descriptor_sets(writes, &[]) };
        Ok(set)
    }

    /// Everything can be used by the next command list. Only when the GPU has finished this one: call it from the completion callback.
    pub fn give_back(self) {
        let mut stock = lock(&self.shared.stock);
        for p in self.pools {
            // SAFETY: the GPU has finished the only command list that used sets of this pool.
            if unsafe { self.shared.dev.raw.reset_descriptor_pool(p, vk::DescriptorPoolResetFlags::empty()) }.is_ok() {
                stock.pools.push(p)
            }
        }
        // a larger one was made for one call and goes
        stock.small.extend(self.small.into_iter().filter(|b| b.len == SMALL))
    }
}

/// What the shader sees of a bound part: a uniform block exactly, a storage buffer to its end.
fn part_info(b: &Part, r: &Resource, limits: &vk::PhysicalDeviceLimits) -> Result<vk::DescriptorBufferInfo, String> {
    let uniform = r.kind == Kind::Uniform;
    let (align, most) = if uniform {
        (limits.min_uniform_buffer_offset_alignment, limits.max_uniform_buffer_range)
    } else {
        (limits.min_storage_buffer_offset_alignment, limits.max_storage_buffer_range)
    };
    let offset = b.offset as u64;
    if offset % align.max(1) != 0 {
        return Err(format!("offset {offset} is not a multiple of {align}"));
    }
    let want = if uniform { r.size as usize } else { b.len.min(most as usize) };
    if want == 0 || want > b.len || want > most as usize {
        return Err(format!("{want} bytes wanted, {} there, the card allows {most}", b.len));
    }
    Ok(vk::DescriptorBufferInfo { buffer: b.buffer, offset, range: want as u64 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn resource(kind: Kind, binding: u32, size: u32) -> Resource {
        Resource { set: 0, binding, kind, count: 1, size, attachment: None, view: None }
    }

    #[test]
    fn bindings_become_slots() {
        for (kind, binding, want) in [
            (Kind::Uniform, 3, Some(3)),
            (Kind::Storage, 16, None),
            (Kind::Sampled, 16, Some(0)),
            (Kind::StorageImage, 39, Some(23)),
            (Kind::Sampled, 40, None),
            (Kind::Sampler, 45, Some(5)),
            (Kind::Sampler, 46, None),
            (Kind::Tile, 53, Some(5)),
            (Kind::Tile, 3, None),
        ] {
            assert_eq!(slot(&resource(kind, binding, 0), 6).ok(), want, "{kind:?} {binding}")
        }
    }

    #[test]
    fn parts_are_checked_against_the_card() {
        let limits = vk::PhysicalDeviceLimits {
            min_uniform_buffer_offset_alignment: 256,
            min_storage_buffer_offset_alignment: 16,
            max_uniform_buffer_range: 65536,
            max_storage_buffer_range: 1 << 27,
            ..Default::default()
        };
        let part = |offset, len| Part { buffer: vk::Buffer::null(), offset, len };
        let see = |p: Part, r: Resource| part_info(&p, &r, &limits).ok().map(|i| (i.offset, i.range));
        assert_eq!(see(part(512, 4096), resource(Kind::Uniform, 0, 64)), Some((512, 64)));
        assert_eq!(see(part(512, 48), resource(Kind::Uniform, 0, 64)), None);
        assert_eq!(see(part(128, 4096), resource(Kind::Uniform, 0, 64)), None);
        assert_eq!(see(part(48, 4096), resource(Kind::Storage, 1, 0)), Some((48, 4096)));
        assert_eq!(see(part(0, 1 << 28), resource(Kind::Storage, 1, 0)), Some((0, 1 << 27)));
        assert_eq!(see(part(4096, 0), resource(Kind::Storage, 1, 0)), None);
    }

    #[test]
    fn samplers_follow_common_slang() {
        let s = samplers(16.0);
        assert_eq!(s.map(|s| s.max_anisotropy), [1.0, 1.0, 1.0, 4.0, 8.0, 1.0]);
        assert_eq!(s.map(|s| s.compare_enable), [0, 0, 0, 0, 0, 1]);
        assert!(samplers(1.0).iter().all(|s| s.anisotropy_enable == vk::FALSE));
    }
}
