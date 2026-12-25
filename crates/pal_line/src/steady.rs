//! How much may be under way at once. The usual rules of the internet slow a connection down when packets get lost; a game that sends little and always the
//! same amount would then see its messages wait in a queue, which is worse than losing them. The rates are limited elsewhere: every message kind in the
//! game's protocol has its own limit, and the server's system lets out a fixed number of bits a second.
use quinn_proto::congestion::{Controller, ControllerFactory};
use std::any::Any;
use std::sync::Arc;
use std::time::Instant;

/// Bytes under way to one player at most: 40 kB a second over a line of 1.5 seconds.
const WINDOW: u64 = 60_000;

#[derive(Clone, Debug)]
pub(crate) struct Steady;

impl ControllerFactory for Steady {
    fn build(self: Arc<Self>, _now: Instant, _mtu: u16) -> Box<dyn Controller> {
        Box::new(Steady)
    }
}

impl Controller for Steady {
    fn on_congestion_event(&mut self, _now: Instant, _sent: Instant, _persistent: bool, _lost_bytes: u64) {}
    fn on_mtu_update(&mut self, _mtu: u16) {}
    fn window(&self) -> u64 {
        WINDOW
    }
    fn clone_box(&self) -> Box<dyn Controller> {
        Box::new(self.clone())
    }
    fn initial_window(&self) -> u64 {
        WINDOW
    }
    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }
}
