//! Command buffers from begin to end: one queue, a helper thread that waits for the GPU and calls back in the order of submission,
//! and the freeing of buffers and images once no command buffer can use them any more.
//!
//! Every command buffer gets a ticket when it begins; tickets only grow. What is dropped remembers the next ticket and is freed when
//! all smaller ones are closed. The helper thread owns the end: when the [`super::Device`] is dropped, it finishes what is running and
//! destroys the device. So the last owner may even be a completion callback on that very thread.
use super::memory::{Memory, Place};
use super::upload::Staging;
use ash::vk;
use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::thread::ThreadId;

/// Called when the GPU has finished; the text says what went wrong.
pub type Done = Box<dyn FnOnce(Option<String>) + Send>;

/// Locks, also after a panic of another thread: the data is a plain list in every case.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// A command buffer with a pool of its own, so that several threads may record at the same time.
#[derive(Clone, Copy)]
struct List {
    pool: vk::CommandPool,
    cb: vk::CommandBuffer,
}

/// Something dropped that the GPU may still use.
pub enum Garbage {
    Image { image: vk::Image, views: Vec<vk::ImageView>, place: Place },
    Buffer { buffer: vk::Buffer, place: Place },
}

struct Job {
    /// what the timeline shows when it has finished
    value: u64,
    list: List,
    ticket: u64,
    done: Done,
    /// it never reached the GPU
    failed: Option<String>,
}

#[derive(Default)]
struct State {
    next_ticket: u64,
    open: BTreeSet<u64>,
    begun: HashMap<vk::CommandBuffer, (List, u64)>,
    free: Vec<List>,
    garbage: VecDeque<(u64, Garbage)>,
    jobs: VecDeque<Job>,
    /// timeline value of the newest submission
    submitted: u64,
    /// jobs ever put into `jobs`, and those whose callback has returned
    queued: u64,
    returned: u64,
    helper: Option<ThreadId>,
    quit: bool,
}

/// What the device and its helper thread share.
pub struct Core {
    // The loader must outlive everything that was made through it: it is dropped with this struct, after `destroy`.
    pub entry: ash::Entry,
    pub instance: ash::Instance,
    pub messenger: Option<(ash::ext::debug_utils::Instance, vk::DebugUtilsMessengerEXT)>,
    pub raw: ash::Device,
    pub family: u32,
    /// The queue; held while something is submitted, which also keeps `jobs` in the order of submission.
    pub queue: Mutex<vk::Queue>,
    pub timeline: vk::Semaphore,
    pub memory: Mutex<Memory>,
    /// Uploads and first transitions that nobody has submitted yet; every `submit` sends them ahead. Locked before `queue`.
    pub setup: Mutex<Setup>,
    state: Mutex<State>,
    changed: Condvar,
}

/// The command buffer that collects small work which must be done before anything else.
#[derive(Default)]
pub struct Setup {
    pub cb: Option<vk::CommandBuffer>,
    pub staging: Option<Staging>,
}

/// The parts of a [`Core`] that are made before it.
pub struct Parts {
    pub entry: ash::Entry,
    pub instance: ash::Instance,
    pub messenger: Option<(ash::ext::debug_utils::Instance, vk::DebugUtilsMessengerEXT)>,
    pub raw: ash::Device,
    pub family: u32,
    pub queue: vk::Queue,
    pub timeline: vk::Semaphore,
    pub memory: Memory,
}

impl Core {
    pub fn new(p: Parts) -> Core {
        Core {
            entry: p.entry,
            instance: p.instance,
            messenger: p.messenger,
            raw: p.raw,
            family: p.family,
            queue: Mutex::new(p.queue),
            timeline: p.timeline,
            memory: Mutex::new(p.memory),
            setup: Mutex::default(),
            state: Mutex::default(),
            changed: Condvar::new(),
        }
    }

    // ---------- recording and submitting ----------

    pub fn begin(&self) -> Result<vk::CommandBuffer, String> {
        let old = lock(&self.state).free.pop();
        let list = match old {
            Some(l) => l,
            None => self.new_list()?,
        };
        let once = vk::CommandBufferBeginInfo::default().flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT);
        // SAFETY: a list in `free` was reset after the GPU had finished, a new one is empty; nobody else holds it.
        if let Err(e) = unsafe { self.raw.begin_command_buffer(list.cb, &once) } {
            self.recycle(list);
            return Err(format!("begin: {e}"));
        }
        let mut s = lock(&self.state);
        let ticket = s.next_ticket;
        s.next_ticket += 1;
        s.open.insert(ticket);
        s.begun.insert(list.cb, (list, ticket));
        Ok(list.cb)
    }

    fn new_list(&self) -> Result<List, String> {
        let info = vk::CommandPoolCreateInfo::default()
            .flags(vk::CommandPoolCreateFlags::TRANSIENT)
            .queue_family_index(self.family);
        // SAFETY: the family is the one the device was made with.
        let pool = unsafe { self.raw.create_command_pool(&info, None) }.map_err(|e| format!("command pool: {e}"))?;
        let info = vk::CommandBufferAllocateInfo::default().command_pool(pool).command_buffer_count(1);
        // SAFETY: a fresh pool that only this list uses.
        let made = unsafe { self.raw.allocate_command_buffers(&info) };
        match made.map(|v| v.first().copied()) {
            Ok(Some(cb)) => Ok(List { pool, cb }),
            other => {
                // SAFETY: the pool is empty.
                unsafe { self.raw.destroy_command_pool(pool, None) };
                Err(format!("command buffer: {:?}", other.err()))
            }
        }
    }

    /// Empties a list that the GPU does not use and puts it back into the stock.
    fn recycle(&self, l: List) {
        // SAFETY: the caller says that the GPU has finished with the list or never got it.
        match unsafe { self.raw.reset_command_pool(l.pool, vk::CommandPoolResetFlags::empty()) } {
            Ok(()) => lock(&self.state).free.push(l),
            // SAFETY: as above.
            Err(_) => unsafe { self.raw.destroy_command_pool(l.pool, None) },
        }
    }

    /// Sends waiting uploads, then `cb`. `done` is called in any case, also after an error. The number is for [`Core::wait_for`].
    pub fn submit(&self, cb: vk::CommandBuffer, done: Done) -> Result<u64, String> {
        // Held until `cb` is in the queue: an upload that ended before this call must run before `cb`.
        let mut setup = lock(&self.setup);
        let first = self.flush(&mut setup);
        let sent = self.send(cb, done);
        first.and(sent)
    }

    /// Submits the collected uploads and returns at once. The number is for [`Core::wait_for`].
    pub fn flush(&self, setup: &mut Setup) -> Result<Option<u64>, String> {
        let Some(cb) = setup.cb.take() else { return Ok(None) };
        self.send(cb, Box::new(report)).map(Some).map_err(|e| format!("uploads: {e}"))
    }

    /// Ends and submits; returns the value that the timeline shows when it has finished.
    fn send(&self, cb: vk::CommandBuffer, done: Done) -> Result<u64, String> {
        let Some((list, ticket)) = lock(&self.state).begun.remove(&cb) else {
            let e = "submit: this command buffer was not begun here".to_string();
            done(Some(e.clone()));
            return Err(e);
        };
        // SAFETY: recorded by its only owner, who gave it away with this call.
        let ended = unsafe { self.raw.end_command_buffer(cb) }.map_err(|e| format!("command buffer: {e}"));
        let queue = lock(&self.queue);
        let value = lock(&self.state).submitted + 1;
        let sent = ended.and_then(|()| {
            let cbs = [vk::CommandBufferSubmitInfo::default().command_buffer(cb)];
            let signal = [vk::SemaphoreSubmitInfo::default()
                .semaphore(self.timeline)
                .value(value)
                .stage_mask(vk::PipelineStageFlags2::ALL_COMMANDS)];
            let info = [vk::SubmitInfo2::default().command_buffer_infos(&cbs).signal_semaphore_infos(&signal)];
            // SAFETY: the queue is locked; the command buffer is complete and used once; `value` is above all earlier ones.
            unsafe { self.raw.queue_submit2(*queue, &info, vk::Fence::null()) }.map_err(|e| format!("submit: {e}"))
        });
        let mut s = lock(&self.state);
        // Something that failed does not use up a value: the timeline would never show it.
        if sent.is_ok() {
            s.submitted = value
        }
        let at = s.submitted;
        s.queued += 1;
        s.jobs.push_back(Job { value: at, list, ticket, done, failed: sent.clone().err() });
        drop(s);
        drop(queue);
        self.changed.notify_all();
        sent.map(|()| value)
    }

    /// Gives up a command buffer that was begun and will not be submitted.
    pub fn cancel(&self, cb: vk::CommandBuffer) {
        let Some((list, ticket)) = lock(&self.state).begun.remove(&cb) else { return };
        self.recycle(list);
        self.close(ticket)
    }

    // ---------- waiting ----------

    /// Waits until everything submitted so far has finished and its callbacks have returned. Not from a callback.
    pub fn wait_idle(&self) {
        if let Err(e) = self.flush(&mut lock(&self.setup)) {
            eprintln!("vulkan: {e}")
        }
        let mut s = lock(&self.state);
        if s.helper == Some(std::thread::current().id()) {
            drop(s);
            let _queue = lock(&self.queue);
            // SAFETY: the only queue is locked, as the call demands. After a lost device there is nothing to wait for.
            let _ = unsafe { self.raw.device_wait_idle() };
            return;
        }
        let last = s.queued;
        while s.returned < last {
            s = self.changed.wait(s).unwrap_or_else(|e| e.into_inner())
        }
    }

    /// The helper thread: waits for one job after another until `quit`, then takes the device apart.
    pub fn run(&self) {
        lock(&self.state).helper = Some(std::thread::current().id());
        while let Some(job) = self.next_job() {
            let error = job.failed.clone().or_else(|| self.wait_for(job.value).err());
            self.recycle(job.list);
            self.close(job.ticket);
            (job.done)(error);
            lock(&self.state).returned += 1;
            self.changed.notify_all()
        }
        self.destroy()
    }

    /// The oldest job; sleeps until there is one. `None`: the device is gone and everything has finished.
    fn next_job(&self) -> Option<Job> {
        let mut s = lock(&self.state);
        loop {
            if let Some(j) = s.jobs.pop_front() {
                return Some(j);
            }
            if s.quit {
                return None;
            }
            s = self.changed.wait(s).unwrap_or_else(|e| e.into_inner())
        }
    }

    /// What the timeline shows when everything submitted so far has finished.
    pub fn last_value(&self) -> u64 {
        lock(&self.state).submitted
    }

    /// Waits for the GPU alone, not for callbacks; so it may be called while something is locked.
    pub fn wait_for(&self, value: u64) -> Result<(), String> {
        let (semaphores, values) = ([self.timeline], [value]);
        let info = vk::SemaphoreWaitInfo::default().semaphores(&semaphores).values(&values);
        // SAFETY: the timeline lives until `destroy`; `value` was submitted. A hung card ends the wait with DEVICE_LOST.
        unsafe { self.raw.wait_semaphores(&info, u64::MAX) }.map_err(|e| format!("GPU: {e}"))
    }

    // ---------- freeing ----------

    /// Frees `g` as soon as every command buffer that has begun until now is finished.
    pub fn discard(&self, g: Garbage) {
        let mut s = lock(&self.state);
        let ticket = s.next_ticket;
        s.garbage.push_back((ticket, g));
        let due = due(&mut s);
        drop(s);
        self.free(due)
    }

    fn close(&self, ticket: u64) {
        let mut s = lock(&self.state);
        s.open.remove(&ticket);
        let due = due(&mut s);
        drop(s);
        self.free(due)
    }

    fn free(&self, list: Vec<Garbage>) {
        if list.is_empty() {
            return;
        }
        let mut memory = lock(&self.memory);
        for g in list {
            // SAFETY: the owner was dropped, and all command buffers that could name the thing have finished.
            let place = unsafe {
                match g {
                    Garbage::Image { image, views, place } => {
                        views.into_iter().for_each(|v| self.raw.destroy_image_view(v, None));
                        self.raw.destroy_image(image, None);
                        place
                    }
                    Garbage::Buffer { buffer, place } => {
                        self.raw.destroy_buffer(buffer, None);
                        place
                    }
                }
            };
            memory.give(&self.raw, place)
        }
    }

    // ---------- the end ----------

    /// The device has no owner any more: the helper thread shall finish.
    pub fn quit(&self) {
        // The last uploads need not run, but their command buffer must be closed.
        let mut setup = lock(&self.setup);
        if let Some(cb) = setup.cb.take() {
            self.cancel(cb)
        }
        drop(setup);
        lock(&self.state).quit = true;
        self.changed.notify_all()
    }

    pub fn on_helper(&self) -> bool {
        lock(&self.state).helper == Some(std::thread::current().id())
    }

    /// Runs once, at the end of the helper thread, when nobody else can reach the device any more.
    fn destroy(&self) {
        let staging = lock(&self.setup).staging.take();
        // SAFETY: the last owner of the device is gone (every texture, buffer and pipeline holds one), so no call can come from outside;
        // the GPU is idle after the wait, or lost. Things go in the reverse order of their making.
        unsafe {
            let _ = self.raw.device_wait_idle();
            if let Some(s) = staging {
                self.raw.destroy_buffer(s.buffer, None)
            }
            let mut s = lock(&self.state);
            let left: Vec<Garbage> = s.garbage.drain(..).map(|(_, g)| g).collect();
            let begun: Vec<List> = s.begun.drain().map(|(_, (l, _))| l).collect();
            let lists: Vec<List> = s.free.drain(..).chain(begun).collect();
            drop(s);
            self.free(left);
            lists.iter().for_each(|l| self.raw.destroy_command_pool(l.pool, None));
            lock(&self.memory).free_all(&self.raw);
            self.raw.destroy_semaphore(self.timeline, None);
            self.raw.destroy_device(None);
            if let Some((debug, m)) = &self.messenger {
                debug.destroy_debug_utils_messenger(*m, None)
            }
            self.instance.destroy_instance(None)
        }
    }
}

/// Everything that no open command buffer can use any more. The list is in the order of its tickets.
fn due(s: &mut State) -> Vec<Garbage> {
    let oldest = s.open.first().copied().unwrap_or(u64::MAX);
    let n = s.garbage.partition_point(|(ticket, _)| *ticket <= oldest);
    s.garbage.drain(..n).map(|(_, g)| g).collect()
}

/// What happens to an error that nobody waits for.
pub fn report(e: Option<String>) {
    if let Some(e) = e {
        eprintln!("vulkan: {e}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dropped_at(s: &mut State) {
        let ticket = s.next_ticket;
        let place = Place::nowhere();
        s.garbage.push_back((ticket, Garbage::Buffer { buffer: vk::Buffer::null(), place }))
    }
    fn begun(s: &mut State) -> u64 {
        let t = s.next_ticket;
        s.next_ticket += 1;
        s.open.insert(t);
        t
    }

    #[test]
    fn garbage_waits_for_lists_begun_before_it() {
        let mut s = State::default();
        dropped_at(&mut s);
        assert_eq!(due(&mut s).len(), 1, "nothing runs: at once");
        let a = begun(&mut s);
        let b = begun(&mut s);
        dropped_at(&mut s);
        let c = begun(&mut s);
        assert_eq!(due(&mut s).len(), 0);
        s.open.remove(&b);
        assert_eq!(due(&mut s).len(), 0, "a is older and still open");
        s.open.remove(&a);
        assert_eq!(due(&mut s).len(), 1, "c began later and does not count");
        s.open.remove(&c);
        assert_eq!(due(&mut s).len(), 0);
    }
}
