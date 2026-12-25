//! Tests of the whole device against a driver that only keeps books: which objects live, what was submitted, what a copy reads.
//! It says nothing about a real card. It finds hangs, wrong orders, things freed too early or never, and staging memory that is
//! overwritten while a copy still needs it: its "GPU" finishes work as late as possible, only when somebody waits for it.
use super::memory::Memory;
use super::queue::{lock, Parts};
use super::start::Started;
use super::*;
use ash::vk::Handle;
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

#[derive(Default)]
struct Books {
    last: u64,
    /// every object that was made and not destroyed
    live: HashMap<u64, &'static str>,
    /// real memory behind the blocks
    memory: HashMap<u64, Vec<u8>>,
    /// where a buffer lies
    bound: HashMap<u64, (u64, u64)>,
    /// per open or running command buffer: image, address, length and first byte of each copy
    copies: HashMap<u64, Vec<(u64, usize, usize, u8)>>,
    /// pool and its command buffer
    pools: HashMap<u64, u64>,
    /// value of the timeline and command buffer, in the order of submission
    running: Vec<(u64, u64)>,
    device_gone: bool,
}

static BOOKS: Mutex<Option<Books>> = Mutex::new(None);
/// One test at a time: the books are shared.
static TURN: Mutex<()> = Mutex::new(());
static LOST: AtomicBool = AtomicBool::new(false);

fn books<R>(f: impl FnOnce(&mut Books) -> R) -> R {
    f(lock(&BOOKS).get_or_insert_with(Books::default))
}
fn make<T: Handle>(what: &'static str, out: *mut T) -> vk::Result {
    let n = books(|b| {
        b.last += 1;
        b.live.insert(b.last, what);
        b.last
    });
    unsafe { *out = T::from_raw(n) };
    vk::Result::SUCCESS
}
fn end<T: Handle>(what: &'static str, h: T) {
    let h = h.as_raw();
    if h != 0 {
        books(|b| {
            let used = b.running.iter().any(|(_, cb)| b.copies.get(cb).is_some_and(|c| c.iter().any(|c| c.0 == h)));
            assert!(!used, "{what} destroyed while the GPU uses it");
            assert_eq!(b.live.remove(&h), Some(what))
        })
    }
}

type Pn = *const c_void;
macro_rules! make_and_end {
    ($($make:ident $end:ident $t:ty, $name:literal;)+) => {$(
        unsafe extern "system" fn $make(_: vk::Device, _: Pn, _: Pn, out: *mut $t) -> vk::Result { make($name, out) }
        unsafe extern "system" fn $end(_: vk::Device, h: $t, _: Pn) { end($name, h) }
    )+};
}
make_and_end! {
    new_pool end_pool vk::CommandPool, "pool";
    new_buffer end_buffer vk::Buffer, "buffer";
    new_image end_image vk::Image, "image";
    new_view end_view vk::ImageView, "view";
    new_semaphore end_semaphore vk::Semaphore, "semaphore";
}
unsafe extern "system" fn new_cb(_: vk::Device, i: *const vk::CommandBufferAllocateInfo<'_>, out: *mut vk::CommandBuffer) -> vk::Result {
    let n = books(|b| {
        b.last += 1;
        b.pools.insert((*i).command_pool.as_raw(), b.last);
        b.last
    });
    *out = vk::CommandBuffer::from_raw(n);
    vk::Result::SUCCESS
}
unsafe extern "system" fn ok_begin(cb: vk::CommandBuffer, _: Pn) -> vk::Result {
    books(|b| assert!(b.copies.insert(cb.as_raw(), vec![]).is_none(), "begun twice"));
    vk::Result::SUCCESS
}
unsafe extern "system" fn ok_end(_: vk::CommandBuffer) -> vk::Result {
    vk::Result::SUCCESS
}
unsafe extern "system" fn reset_pool(_: vk::Device, pool: vk::CommandPool, _: u32) -> vk::Result {
    books(|b| {
        let cb = b.pools[&pool.as_raw()];
        assert!(b.running.iter().all(|r| r.1 != cb), "reset while the GPU uses it");
        b.copies.remove(&cb)
    });
    vk::Result::SUCCESS
}
unsafe extern "system" fn needs(_: vk::Device, _: Pn, out: *mut vk::MemoryRequirements2<'_>) {
    // Every image and buffer of the tests asks for its own size through this, see `SIZE`.
    let size = SIZE.load(Ordering::Relaxed) as u64;
    (*out).memory_requirements = vk::MemoryRequirements { size, alignment: 256, memory_type_bits: !0 }
}
static SIZE: AtomicUsize = AtomicUsize::new(0);
unsafe extern "system" fn new_buffer_sized(d: vk::Device, i: *const vk::BufferCreateInfo<'_>, a: Pn, out: *mut vk::Buffer) -> vk::Result {
    SIZE.store((*i).size as usize, Ordering::Relaxed);
    new_buffer(d, i.cast(), a, out)
}
unsafe extern "system" fn new_image_sized(d: vk::Device, i: *const vk::ImageCreateInfo<'_>, a: Pn, out: *mut vk::Image) -> vk::Result {
    SIZE.store(4096, Ordering::Relaxed);
    new_image(d, i.cast(), a, out)
}
unsafe extern "system" fn allocate(_: vk::Device, i: *const vk::MemoryAllocateInfo<'_>, _: Pn, out: *mut vk::DeviceMemory) -> vk::Result {
    let made = make("memory", out);
    // not zero on purpose: nothing may count on that
    let size = (*i).allocation_size as usize;
    books(|b| b.memory.insert((*out).as_raw(), vec![0xAA; size]));
    made
}
unsafe extern "system" fn free(_: vk::Device, m: vk::DeviceMemory, _: Pn) {
    end("memory", m);
    books(|b| b.memory.remove(&m.as_raw()));
}
unsafe extern "system" fn map(_: vk::Device, m: vk::DeviceMemory, _: u64, _: u64, _: u32, out: *mut *mut c_void) -> vk::Result {
    *out = books(|b| b.memory.get_mut(&m.as_raw()).unwrap().as_mut_ptr()).cast();
    vk::Result::SUCCESS
}
unsafe extern "system" fn bind_buffer(_: vk::Device, h: vk::Buffer, m: vk::DeviceMemory, at: u64) -> vk::Result {
    books(|b| b.bound.insert(h.as_raw(), (m.as_raw(), at)));
    vk::Result::SUCCESS
}
unsafe extern "system" fn bind_image(_: vk::Device, _: vk::Image, _: vk::DeviceMemory, _: u64) -> vk::Result {
    vk::Result::SUCCESS
}
unsafe extern "system" fn barrier(_: vk::CommandBuffer, _: Pn) {}
unsafe extern "system" fn clear(_: vk::CommandBuffer, _: vk::Image, _: vk::ImageLayout, _: Pn, _: u32, _: Pn) {}
unsafe extern "system" fn blit(_: vk::CommandBuffer, _: Pn) {}
unsafe extern "system" fn copy_out(_: vk::CommandBuffer, _: Pn) {}
unsafe extern "system" fn copy_in(cb: vk::CommandBuffer, i: *const vk::CopyBufferToImageInfo2<'_>) {
    let r = &*(*i).p_regions;
    let e = r.image_extent;
    let len = (e.width * e.height * e.depth) as usize;
    books(|b| {
        let (m, at) = b.bound[&(*i).src_buffer.as_raw()];
        let from = (at + r.buffer_offset) as usize;
        let bytes = &b.memory[&m][from..from + len];
        let first = bytes[0];
        let address = bytes.as_ptr() as usize;
        b.copies.get_mut(&cb.as_raw()).unwrap().push(((*i).dst_image.as_raw(), address, len, first))
    })
}
unsafe extern "system" fn submit(_: vk::Queue, _: u32, i: *const vk::SubmitInfo2<'_>, _: vk::Fence) -> vk::Result {
    if LOST.load(Ordering::Relaxed) {
        return vk::Result::ERROR_DEVICE_LOST;
    }
    let value = (*(*i).p_signal_semaphore_infos).value;
    let cb = (*(*i).p_command_buffer_infos).command_buffer.as_raw();
    books(|b| {
        assert!(b.running.last().is_none_or(|l| l.0 < value), "the timeline goes back");
        b.running.push((value, cb))
    });
    vk::Result::SUCCESS
}
/// Now the "GPU" does its work, and looks whether each copy still finds the bytes that were there when it was recorded.
unsafe extern "system" fn wait(_: vk::Device, i: *const vk::SemaphoreWaitInfo<'_>, _: u64) -> vk::Result {
    finish(*(*i).p_values);
    vk::Result::SUCCESS
}
fn finish(value: u64) {
    books(|b| {
        while b.running.first().is_some_and(|r| r.0 <= value) {
            let (_, cb) = b.running.remove(0);
            for (_, address, len, first) in b.copies.remove(&cb).unwrap() {
                // SAFETY: inside of a block of `memory`; freeing it earlier fails in `end`.
                let same = (0..len).step_by(997).all(|k| unsafe { *((address + k) as *const u8) } == first);
                assert!(same, "staging memory was overwritten too early")
            }
        }
    })
}
unsafe extern "system" fn idle(_: vk::Device) -> vk::Result {
    finish(u64::MAX);
    vk::Result::SUCCESS
}
unsafe extern "system" fn end_device(_: vk::Device, _: Pn) {
    books(|b| b.device_gone = true)
}
unsafe extern "system" fn end_instance(_: vk::Instance, _: Pn) {}
unsafe extern "system" fn image_limits(
    _: vk::PhysicalDevice,
    _: vk::Format,
    _: vk::ImageType,
    _: vk::ImageTiling,
    _: vk::ImageUsageFlags,
    _: vk::ImageCreateFlags,
    out: *mut vk::ImageFormatProperties,
) -> vk::Result {
    (*out).max_extent = vk::Extent3D { width: 16384, height: 16384, depth: 2048 };
    (*out).max_mip_levels = 15;
    (*out).max_array_layers = 2048;
    vk::Result::SUCCESS
}
unsafe extern "system" fn format_limits(_: vk::PhysicalDevice, _: vk::Format, out: *mut vk::FormatProperties) {
    (*out).optimal_tiling_features = vk::FormatFeatureFlags::from_raw(!0)
}
unsafe extern "system" fn no_loader(_: vk::Instance, _: *const c_char) -> vk::PFN_vkVoidFunction {
    None
}

unsafe extern "system" fn no_extensions(_: vk::Device, _: *const c_char) -> vk::PFN_vkVoidFunction {
    None
}

/// What the program may call. Anything else ends it with ash's own message.
fn function(name: &CStr) -> *const c_void {
    macro_rules! table { ($($n:literal $f:ident)+) => { match name.to_bytes() { $($n => $f as *const c_void,)+ _ => std::ptr::null() } } }
    table! {
        b"vkCreateCommandPool" new_pool b"vkDestroyCommandPool" end_pool b"vkResetCommandPool" reset_pool
        b"vkAllocateCommandBuffers" new_cb b"vkBeginCommandBuffer" ok_begin b"vkEndCommandBuffer" ok_end
        b"vkCreateBuffer" new_buffer_sized b"vkDestroyBuffer" end_buffer b"vkCreateImage" new_image_sized b"vkDestroyImage" end_image
        b"vkCreateImageView" new_view b"vkDestroyImageView" end_view b"vkDestroySemaphore" end_semaphore
        b"vkGetBufferMemoryRequirements2" needs b"vkGetImageMemoryRequirements2" needs
        b"vkAllocateMemory" allocate b"vkFreeMemory" free b"vkMapMemory" map
        b"vkBindBufferMemory" bind_buffer b"vkBindImageMemory" bind_image
        b"vkCmdPipelineBarrier2" barrier b"vkCmdClearColorImage" clear b"vkCmdClearDepthStencilImage" clear
        b"vkCmdBlitImage2" blit b"vkCmdCopyBufferToImage2" copy_in b"vkCmdCopyImageToBuffer2" copy_out
        b"vkQueueSubmit2" submit b"vkWaitSemaphores" wait b"vkDeviceWaitIdle" idle
        b"vkGetDeviceProcAddr" no_extensions b"vkDestroyDevice" end_device b"vkDestroyInstance" end_instance
        b"vkGetPhysicalDeviceImageFormatProperties" image_limits b"vkGetPhysicalDeviceFormatProperties" format_limits
    }
}

/// A device over the bookkeeping driver, with NVIDIA's kinds of memory.
fn device() -> Arc<Device> {
    use vk::MemoryPropertyFlags as F;
    *lock(&BOOKS) = None;
    LOST.store(false, Ordering::Relaxed);
    let host = F::HOST_VISIBLE | F::HOST_COHERENT;
    let mut memory = vk::PhysicalDeviceMemoryProperties { memory_type_count: 3, memory_heap_count: 1, ..Default::default() };
    memory.memory_heaps[0].size = 16 << 30;
    [F::DEVICE_LOCAL, host, host | F::HOST_CACHED].iter().zip(&mut memory.memory_types).for_each(|(&f, t)| t.property_flags = f);
    let mut timeline = vk::Semaphore::null();
    assert_eq!(make("semaphore", &mut timeline), vk::Result::SUCCESS);
    // SAFETY: the functions above have the signatures of the specification.
    let (entry, instance, raw) = unsafe {
        (
            ash::Entry::from_static_fn(ash::StaticFn { get_instance_proc_addr: no_loader }),
            ash::Instance::load_with(function, vk::Instance::from_raw(1)),
            ash::Device::load_with(function, vk::Device::from_raw(1)),
        )
    };
    let (messenger, queue, memory) = (None, vk::Queue::from_raw(1), Memory::new(memory));
    let parts = Parts { entry, instance, messenger, raw, family: 0, queue, timeline, memory };
    let limits = vk::PhysicalDeviceLimits::default();
    let phys = vk::PhysicalDevice::from_raw(1);
    Device::with(Started { parts, phys, limits, tick_ns: 1.0, local_read: true, names: None }).unwrap()
}
fn alive(what: &str) -> usize {
    books(|b| b.live.values().filter(|&&w| w == what).count())
}
/// After the last owner is gone, nothing may be left.
fn all_gone() {
    for _ in 0..500 {
        if books(|b| b.device_gone) {
            return books(|b| assert!(b.live.is_empty() && b.running.is_empty(), "left over: {:?}", b.live));
        }
        std::thread::sleep(Duration::from_millis(10))
    }
    panic!("the device was never destroyed")
}

#[test]
fn uploads_larger_than_the_staging_buffer() {
    let _turn = lock(&TURN);
    let g = device();
    for k in 0..6u8 {
        let d = TexDesc::new(4096, 4096, Fmt::R8);
        let t = g.tex(d, "flat").unwrap();
        g.upload(&t, d, &vec![k + 1; 1 << 24], (1, 1), false).unwrap();
        // somebody else's submission in between must not confuse the staging buffer
        if k % 2 == 0 {
            g.submit(g.begin("other").unwrap(), Box::new(|_| ())).unwrap()
        }
    }
    let d = TexDesc::new(512, 512, Fmt::R8).depth3(300);
    let t = g.tex(d, "volume").unwrap();
    g.upload(&t, d, &vec![9; 512 * 512 * 300], (1, 1), false).unwrap();
    let d = TexDesc::new(64, 64, Fmt::R8).rt().mips(7);
    let small = g.tex(d, "mips").unwrap();
    g.upload(&small, d, &[5; 4096], (1, 1), true).unwrap();
    assert!(g.upload(&small, d, &[5; 100], (1, 1), true).is_err());
    assert!(g.upload(&small, d, &[5; 4096], (4, 16), true).is_err());
    assert_eq!(g.read(&g.tex(TexDesc::new(8, 4, Fmt::Rgba8).rt(), "out").unwrap(), 8, 4).unwrap().len(), 32);
    drop((t, small, g));
    all_gone()
}

#[test]
fn freed_after_older_lists_only() {
    let _turn = lock(&TURN);
    let g = device();
    let t = g.tex(TexDesc::new(8, 8, Fmt::Rgba8).rt().layers(3), "t").unwrap();
    assert_eq!((t.targets.len(), alive("view")), (3, 4));
    let a = g.begin("a").unwrap();
    drop(t);
    g.wait_idle();
    assert_eq!((alive("image"), alive("view")), (1, 4), "a may still use it");
    let b = g.begin("b").unwrap();
    g.submit(a, Box::new(|e| assert!(e.is_none()))).unwrap();
    g.wait_idle();
    assert_eq!((alive("image"), alive("view")), (0, 0));
    g.cancel(b);
    let pools = alive("pool");
    for _ in 0..20 {
        g.submit(g.begin("again").unwrap(), Box::new(|_| ())).unwrap();
        g.wait_idle()
    }
    assert_eq!(alive("pool"), pools, "command buffers are used again");
    drop(g);
    all_gone()
}

#[test]
fn callbacks_come_in_order_from_many_threads() {
    let _turn = lock(&TURN);
    let g = device();
    let seen: Arc<Mutex<Vec<(usize, usize)>>> = Arc::default();
    std::thread::scope(|s| {
        for who in 0..4 {
            let (g, seen) = (&g, &seen);
            s.spawn(move || {
                for n in 0..200 {
                    let b = g.buf(1000, "b").unwrap();
                    write_buf(&b, 0, &[who as u8; 1000]);
                    let cb = g.begin("work").unwrap();
                    let seen = seen.clone();
                    g.submit(cb, Box::new(move |_| {
                        let mut back = [0u8; 1000];
                        read_buf(&b, &mut back);
                        assert!(back.iter().all(|&x| x == who as u8));
                        lock(&seen).push((who, n))
                    }))
                    .unwrap()
                }
            });
        }
    });
    g.wait_idle();
    let seen = lock(&seen);
    assert_eq!(seen.len(), 800);
    for who in 0..4 {
        let mine: Vec<usize> = seen.iter().filter(|s| s.0 == who).map(|s| s.1).collect();
        assert!(mine.windows(2).all(|w| w[0] < w[1]))
    }
    drop(g);
    all_gone()
}

/// The program lets go of everything while a callback still holds a buffer: the helper thread is the last owner.
#[test]
fn last_owner_in_a_callback() {
    let _turn = lock(&TURN);
    let g = device();
    let b = g.buf(100, "last").unwrap();
    let mut first = [1u8; 100];
    read_buf(&b, &mut first);
    assert_eq!(first, [0; 100], "a new buffer is zero");
    let hold = Duration::from_millis(100);
    g.submit(g.begin("x").unwrap(), Box::new(move |_| {
        std::thread::sleep(hold);
        drop(b)
    }))
    .unwrap();
    drop(g);
    all_gone()
}

#[test]
fn a_lost_device_neither_hangs_nor_stays_silent() {
    let _turn = lock(&TURN);
    let g = device();
    let t = g.tex(TexDesc::new(8, 8, Fmt::Rgba8), "t").unwrap();
    LOST.store(true, Ordering::Relaxed);
    let error: Arc<Mutex<Option<String>>> = Arc::default();
    let e = error.clone();
    assert!(g.submit(g.begin("x").unwrap(), Box::new(move |r| *lock(&e) = r)).is_err());
    g.wait_idle();
    assert!(lock(&error).as_ref().is_some_and(|e| e.contains("submit")));
    assert!(g.read(&t, 8, 8).is_err());
    drop((t, g));
    all_gone()
}
