//! Wait-free single-producer single-consumer ring for `Copy` commands.
use std::{cell::UnsafeCell, mem::MaybeUninit, sync::{atomic::{AtomicUsize, Ordering::*}, Arc}};
#[repr(align(128))] struct Pad(AtomicUsize);
struct Inner<T> { buf: Box<[UnsafeCell<MaybeUninit<T>>]>, head: Pad, tail: Pad }
unsafe impl<T: Send> Send for Inner<T> {}
unsafe impl<T: Send> Sync for Inner<T> {}
pub struct Producer<T>(Arc<Inner<T>>);
pub struct Consumer<T>(Arc<Inner<T>>);
/// `cap` must be a power of two.
pub fn ring<T: Copy + Send>(cap: usize) -> (Producer<T>, Consumer<T>) {
    let cap = cap.next_power_of_two();
    let i = Arc::new(Inner { buf: (0..cap).map(|_| UnsafeCell::new(MaybeUninit::uninit())).collect(), head: Pad(AtomicUsize::new(0)), tail: Pad(AtomicUsize::new(0)) });
    (Producer(i.clone()), Consumer(i))
}
impl<T: Copy + Send> Producer<T> {
    /// false if full (the command is dropped: audio must never stall the game)
    pub fn push(&mut self, v: T) -> bool {
        let i = &*self.0; let h = i.head.0.load(Relaxed);
        if h.wrapping_sub(i.tail.0.load(Acquire)) >= i.buf.len() { return false }
        // SAFETY: the slot is outside the consumer's range until `head` is published below; there is one producer (&mut self).
        unsafe { (*i.buf[h & (i.buf.len() - 1)].get()).write(v); }
        i.head.0.store(h.wrapping_add(1), Release); true
    }
    pub fn free(&self) -> usize { self.0.buf.len() - self.0.head.0.load(Relaxed).wrapping_sub(self.0.tail.0.load(Acquire)) }
}
impl<T: Copy + Send> Consumer<T> {
    pub fn pop(&mut self) -> Option<T> {
        let i = &*self.0; let t = i.tail.0.load(Relaxed);
        if t == i.head.0.load(Acquire) { return None }
        // SAFETY: slot was initialised before `head` was released past it; there is one consumer (&mut self).
        let v = unsafe { (*i.buf[t & (i.buf.len() - 1)].get()).assume_init_read() };
        i.tail.0.store(t.wrapping_add(1), Release); Some(v)
    }
}
