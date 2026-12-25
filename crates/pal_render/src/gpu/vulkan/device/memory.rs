//! Graphics memory: a few large blocks per memory type, handed out in pieces.
//!
//! [`Room`] only counts (and is tested without a graphics card), [`Memory`] owns the blocks. Buffers and images never share a block,
//! so `bufferImageGranularity` cannot matter. Large things get a block of their own ("dedicated allocation"), which is given back at once.
use ash::vk;

/// Size of an ordinary block in bytes. 4096 blocks are the least that every card allows.
const BLOCK: u64 = 64 << 20;
/// Whatever is at least this large gets a block of its own.
const LARGE: u64 = 16 << 20;
/// Buffers may fill this much of a small heap that both sides reach fast (often only 256 MB); the rest goes to ordinary memory.
const SMALL_HEAP: u64 = 1 << 30;

/// The free ranges of one block: (start, length), sorted, never touching each other.
#[derive(Debug)]
pub struct Room {
    free: Vec<(u64, u64)>,
    size: u64,
}

impl Room {
    pub fn new(size: u64) -> Room {
        Room { free: vec![(0, size)], size }
    }

    /// Takes `len` bytes at a multiple of `align` (a power of two) from the smallest range that fits.
    pub fn take(&mut self, len: u64, align: u64) -> Option<u64> {
        let align = align.max(1);
        let start = |r: &(u64, u64)| r.0.checked_next_multiple_of(align);
        let fits = |r: &(u64, u64)| start(r).is_some_and(|s| (s - r.0).checked_add(len).is_some_and(|n| n <= r.1));
        let (i, range) =
            self.free.iter().copied().enumerate().filter(|(_, r)| fits(r)).min_by_key(|(_, r)| r.1)?;
        let at = start(&range)?;
        let before = (range.0, at - range.0);
        let after = (at + len, range.0 + range.1 - at - len);
        self.free.splice(i..=i, [before, after].into_iter().filter(|r| r.1 > 0));
        Some(at)
    }

    /// Gives back exactly what `take` handed out.
    pub fn give(&mut self, at: u64, len: u64) {
        if len == 0 {
            return;
        }
        let i = self.free.partition_point(|r| r.0 < at);
        self.free.insert(i, (at, len));
        self.join(i);
        if i > 0 {
            self.join(i - 1)
        }
    }

    /// Makes one range of number `i` and the next one if they touch.
    fn join(&mut self, i: usize) {
        if let (Some(&a), Some(&b)) = (self.free.get(i), self.free.get(i + 1)) {
            if a.0 + a.1 == b.0 {
                self.free.splice(i..=i + 1, [(a.0, a.1 + b.1)]);
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.free.first() == Some(&(0, self.size))
    }
}

/// What the memory is for; decides which memory type is preferred.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Want {
    /// images: only the card touches it
    Image,
    /// buffers that the processor writes and the card reads
    Shared,
    /// the way to the card: ordinary memory
    Staging,
    /// the way back: the processor reads it, so it should be cached
    Readback,
}

/// The memory types that serve `want`, best first. `allowed`: bit n = type n may be used.
fn candidates(p: &vk::PhysicalDeviceMemoryProperties, want: Want, allowed: u32) -> Vec<usize> {
    use vk::MemoryPropertyFlags as F;
    let mapped = F::HOST_VISIBLE | F::HOST_COHERENT;
    let (must, good, bad) = match want {
        Want::Image => (F::empty(), F::DEVICE_LOCAL, F::HOST_VISIBLE),
        Want::Shared => (mapped, F::DEVICE_LOCAL, F::HOST_CACHED),
        Want::Staging => (mapped, F::empty(), F::DEVICE_LOCAL | F::HOST_CACHED),
        Want::Readback => (mapped, F::HOST_CACHED, F::DEVICE_LOCAL),
    };
    // memory with special rules that this renderer does not follow
    let never = F::LAZILY_ALLOCATED | F::PROTECTED | F::DEVICE_COHERENT_AMD | F::RDMA_CAPABLE_NV;
    let types = p.memory_types.iter().take(p.memory_type_count as usize).enumerate();
    let mut list: Vec<(u32, usize)> = types
        .filter(|(i, t)| {
            allowed & (1u32 << i) != 0
                && t.property_flags.contains(must)
                && !t.property_flags.intersects(never)
        })
        .map(|(i, t)| {
            let missing = !t.property_flags.contains(good);
            let unwanted = (t.property_flags & bad).as_raw().count_ones();
            (missing as u32 * 8 + unwanted, i)
        })
        .collect();
    list.sort();
    list.into_iter().map(|(_, i)| i).collect()
}

struct Block {
    memory: vk::DeviceMemory,
    /// address of the first byte for the processor, 0 = not mapped
    mapped: usize,
    kind: usize,
    images: bool,
    /// made for one thing only
    alone: bool,
    size: u64,
    room: Room,
}

/// A piece of a block. Belongs to one buffer or image.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    pub memory: vk::DeviceMemory,
    pub offset: u64,
    /// address for the processor, 0 = not mapped
    pub mapped: usize,
    block: usize,
    len: u64,
}

#[cfg(test)]
impl Place {
    /// For tests that need a place and no card.
    pub fn nowhere() -> Place {
        Place { memory: vk::DeviceMemory::null(), offset: 0, mapped: 0, block: usize::MAX, len: 0 }
    }
}

/// The thing that asks for memory; dedicated allocations name it.
#[derive(Clone, Copy)]
pub enum Owner {
    Image(vk::Image),
    Buffer(vk::Buffer),
}

/// All blocks of the device. Not locked itself: the device keeps it behind a mutex.
pub struct Memory {
    props: vk::PhysicalDeviceMemoryProperties,
    /// `None`: given back, the number is used again
    blocks: Vec<Option<Block>>,
    /// bytes in blocks, per heap
    used: Vec<u64>,
}

impl Memory {
    pub fn new(props: vk::PhysicalDeviceMemoryProperties) -> Memory {
        Memory { props, blocks: vec![], used: vec![0; vk::MAX_MEMORY_HEAPS] }
    }

    /// Bytes that the blocks take from the card and from ordinary memory together.
    pub fn total(&self) -> u64 {
        self.used.iter().sum()
    }

    /// Finds memory for `owner`. `alone`: the driver asked for a block of its own.
    pub fn take(
        &mut self,
        dev: &ash::Device,
        need: vk::MemoryRequirements,
        want: Want,
        owner: Owner,
        alone: bool,
    ) -> Result<Place, String> {
        let alone = alone || need.size >= LARGE;
        let images = matches!(owner, Owner::Image(_));
        let mut why = "no fitting memory type".to_string();
        for kind in candidates(&self.props, want, need.memory_type_bits) {
            if !alone {
                if let Some(p) = self.from_old(kind, images, need) {
                    return Ok(p);
                }
            }
            let size = if alone { need.size } else { BLOCK };
            if !self.allows(kind, want, size) {
                why = "the small shared heap is full".into();
                continue;
            }
            match self.new_block(dev, kind, size, images, alone.then_some(owner), want != Want::Image) {
                Ok(i) => {
                    if let Some(p) = self.from_block(i, need) {
                        return Ok(p);
                    }
                    why = format!("a new block cannot hold {} bytes at {}", need.size, need.alignment)
                }
                Err(e) => why = e,
            }
        }
        let mb = |b: u64| b >> 20;
        Err(format!("no memory for {} MB ({} MB in use): {why}", mb(need.size), mb(self.total())))
    }

    fn from_old(&mut self, kind: usize, images: bool, need: vk::MemoryRequirements) -> Option<Place> {
        (0..self.blocks.len()).find_map(|i| {
            let fits = matches!(self.blocks.get(i), Some(Some(b)) if b.kind == kind && b.images == images && !b.alone);
            fits.then(|| self.from_block(i, need)).flatten()
        })
    }

    fn from_block(&mut self, i: usize, need: vk::MemoryRequirements) -> Option<Place> {
        let b = self.blocks.get_mut(i)?.as_mut()?;
        let offset = b.room.take(need.size, need.alignment)?;
        let mapped = if b.mapped == 0 { 0 } else { b.mapped + offset as usize };
        Some(Place { memory: b.memory, offset, mapped, block: i, len: need.size })
    }

    fn heap(&self, kind: usize) -> usize {
        self.props.memory_types.get(kind).map_or(0, |t| t.heap_index as usize)
    }

    /// Keeps a quarter of a small heap on the card free, the driver needs some of it itself.
    fn allows(&self, kind: usize, want: Want, more: u64) -> bool {
        let heap = self.heap(kind);
        let (Some(h), Some(used)) = (self.props.memory_heaps.get(heap), self.used.get(heap)) else {
            return false;
        };
        let small = h.flags.contains(vk::MemoryHeapFlags::DEVICE_LOCAL) && h.size < SMALL_HEAP;
        want == Want::Image || !small || used + more <= h.size / 4 * 3
    }

    fn new_block(
        &mut self,
        dev: &ash::Device,
        kind: usize,
        size: u64,
        images: bool,
        only_for: Option<Owner>,
        map: bool,
    ) -> Result<usize, String> {
        let mut dedicated = vk::MemoryDedicatedAllocateInfo::default();
        let mut info = vk::MemoryAllocateInfo::default().allocation_size(size).memory_type_index(kind as u32);
        if let Some(o) = only_for {
            dedicated = match o {
                Owner::Image(i) => dedicated.image(i),
                Owner::Buffer(b) => dedicated.buffer(b),
            };
            info = info.push_next(&mut dedicated);
        }
        // SAFETY: the type number comes from this card's own list; a dedicated block has exactly the size its owner asked for.
        let memory = unsafe { dev.allocate_memory(&info, None) }.map_err(|e| format!("allocate: {e}"))?;
        let mut mapped = 0;
        if map {
            // SAFETY: fresh memory of a host visible type (every `want` but Image demands it), mapped once until it is freed.
            match unsafe { dev.map_memory(memory, 0, vk::WHOLE_SIZE, vk::MemoryMapFlags::empty()) } {
                Ok(p) => mapped = p as usize,
                Err(e) => {
                    // SAFETY: nothing was bound to it yet.
                    unsafe { dev.free_memory(memory, None) };
                    return Err(format!("map: {e}"));
                }
            }
        }
        let heap = self.heap(kind);
        if let Some(u) = self.used.get_mut(heap) {
            *u += size
        }
        let alone = only_for.is_some();
        let block = Block { memory, mapped, kind, images, alone, size, room: Room::new(size) };
        let i = self.blocks.iter().position(|b| b.is_none()).unwrap_or(self.blocks.len());
        match self.blocks.get_mut(i) {
            Some(b) => *b = Some(block),
            None => self.blocks.push(Some(block)),
        }
        Ok(i)
    }

    /// Gives a piece back. The GPU must have finished with it and its owner must be destroyed.
    pub fn give(&mut self, dev: &ash::Device, p: Place) {
        let Some(Some(b)) = self.blocks.get_mut(p.block) else { return };
        b.room.give(p.offset, p.len);
        if !b.room.is_empty() {
            return;
        }
        // One empty block of a sort stays, so that a texture that comes and goes does not cost an allocation each time.
        let sort = (b.kind, b.images);
        let spare = |o: &Block| !o.alone && (o.kind, o.images) == sort && o.room.is_empty();
        let another = self.blocks.iter().enumerate().any(|(i, o)| i != p.block && o.as_ref().is_some_and(spare));
        let alone = matches!(self.blocks.get(p.block), Some(Some(b)) if b.alone);
        if alone || another {
            self.free_block(dev, p.block)
        }
    }

    fn free_block(&mut self, dev: &ash::Device, i: usize) {
        let Some(b) = self.blocks.get_mut(i).and_then(|b| b.take()) else { return };
        let heap = self.heap(b.kind);
        if let Some(u) = self.used.get_mut(heap) {
            *u = u.saturating_sub(b.size)
        }
        // SAFETY: nothing lies in the block any more; freeing also ends the mapping.
        unsafe { dev.free_memory(b.memory, None) }
    }

    /// The end of the device: every block goes, whatever lies in it.
    pub fn free_all(&mut self, dev: &ash::Device) {
        for i in 0..self.blocks.len() {
            self.free_block(dev, i)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_are_aligned_and_join_again() {
        let mut r = Room::new(1000);
        let a = r.take(10, 1).unwrap();
        let b = r.take(100, 256).unwrap();
        let c = r.take(10, 16).unwrap();
        assert_eq!((a, b), (0, 256));
        assert_eq!(c % 16, 0);
        assert!(c + 10 <= 256, "the gap before the aligned piece is used");
        assert_eq!(r.take(700, 1), None);
        r.give(b, 100);
        r.give(a, 10);
        assert!(!r.is_empty());
        r.give(c, 10);
        assert!(r.is_empty());
        assert_eq!(r.take(1000, 1), Some(0));
        assert_eq!(r.take(1, 1), None);
    }

    /// Thousands of random pieces: never outside, never one over the other, and in the end everything is free again.
    #[test]
    fn random_pieces_never_overlap() {
        let mut rng = pal_core::math::Rng::new(7);
        let mut r = Room::new(1 << 20);
        let mut held: Vec<(u64, u64)> = vec![];
        for _ in 0..5000 {
            if held.len() > 40 || (rng.chance(0.4) && !held.is_empty()) {
                let (at, len) = held.swap_remove(rng.below(held.len()));
                r.give(at, len);
                continue;
            }
            let len = 1 + rng.below(60000) as u64;
            let align = 1u64 << rng.below(12);
            if let Some(at) = r.take(len, align) {
                assert_eq!(at % align, 0);
                assert!(at + len <= 1 << 20);
                assert!(held.iter().all(|&(a, l)| at + len <= a || a + l <= at));
                held.push((at, len));
            }
        }
        held.into_iter().for_each(|(at, len)| r.give(at, len));
        assert!(r.is_empty());
    }

    fn card(types: &[vk::MemoryPropertyFlags]) -> vk::PhysicalDeviceMemoryProperties {
        let mut p =
            vk::PhysicalDeviceMemoryProperties { memory_type_count: types.len() as u32, ..Default::default() };
        types.iter().zip(&mut p.memory_types).for_each(|(&f, t)| t.property_flags = f);
        p
    }

    /// The memory types as NVIDIA's cards list them.
    #[test]
    fn memory_types_are_chosen_by_purpose() {
        use vk::MemoryPropertyFlags as F;
        let host = F::HOST_VISIBLE | F::HOST_COHERENT;
        let p = card(&[F::empty(), F::DEVICE_LOCAL, host, host | F::HOST_CACHED, host | F::DEVICE_LOCAL]);
        assert_eq!(candidates(&p, Want::Image, !0).first(), Some(&1));
        assert_eq!(candidates(&p, Want::Shared, !0), [4, 2, 3]);
        assert_eq!(candidates(&p, Want::Staging, !0).first(), Some(&2));
        assert_eq!(candidates(&p, Want::Readback, !0).first(), Some(&3));
        assert_eq!(candidates(&p, Want::Shared, 0b01100), [2, 3], "only allowed types");
    }
}
