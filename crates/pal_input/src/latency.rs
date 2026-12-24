//! Measures the time from an input event to the picture that shows it, for `--bench --latency`. Nothing here runs in normal play.
//!
//! A thread fires probe events at irregular times, like a hand would, and wakes the host's event loop. The host tells the probe when the loop
//! delivered them (`arrived`), when a frame reads its input (`read`), which frame that was (`submitted`) and when the display showed it
//! (`presented`, from Metal). Mouse look shows in the frame that read it; a click needs a simulation tick, so it waits if the frame had none.
//! Not included: mouse hardware and USB, macOS handing the event to the application, and the panel lighting up after the refresh began.
use pal_core::math::Rng;
use std::{collections::VecDeque, sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex}, time::Duration};

/// Seconds on the clock that Metal's `presentedTime` uses (time since start, not counting sleep).
#[cfg(target_os = "macos")]
pub fn now() -> f64 { extern "C" { fn clock_gettime_nsec_np(id: u32) -> u64; } const UPTIME_RAW: u32 = 8; /* SAFETY: plain libSystem call without pointers. */ unsafe { clock_gettime_nsec_np(UPTIME_RAW) as f64 * 1e-9 } }
#[cfg(not(target_os = "macos"))]
pub fn now() -> f64 { static T0: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new(); T0.get_or_init(std::time::Instant::now).elapsed().as_secs_f64() }

/// An event and when its frame read it.
#[derive(Clone, Copy)]
struct Ev { at: f64, read: f64 }
#[derive(Default)]
struct Frame { id: u64, look: Vec<Ev>, click: Vec<Ev> }
#[derive(Default)]
pub struct Probe { fired: Arc<Mutex<VecDeque<f64>>>, stop: Arc<AtomicBool>, arrived: Vec<f64>, look: Vec<Ev>, click: Vec<Ev>, frames: VecDeque<Frame>,
    look_ms: Vec<f32>, click_ms: Vec<f32>, wait_ms: Vec<f32>, pipe_ms: Vec<f32>, body_ms: Vec<f32>, idle: u32, skipped: u32, lost: u32 }
impl Drop for Probe { fn drop(&mut self) { self.stop.store(true, Ordering::Relaxed) } }
impl Probe {
    /// `wake` runs on the probe's thread right after an event: `EventLoopProxy::send_event(())`.
    pub fn start(wake: impl Fn() + Send + 'static) -> Probe {
        let p = Probe::default(); let (q, stop) = (p.fired.clone(), p.stop.clone());
        // 23 to 71 ms apart: never in step with the display, about 21 a second.
        let _ = std::thread::Builder::new().name("latency-probe".into()).spawn(move || { let mut r = Rng::new(17); while !stop.load(Ordering::Relaxed) { std::thread::sleep(Duration::from_secs_f32(r.range(0.023, 0.071))); q.lock().unwrap_or_else(|e| e.into_inner()).push_back(now()); wake() } }); p
    }
    /// The event loop delivered what was fired: call it from `user_event`.
    pub fn arrived(&mut self) { self.arrived.extend(self.fired.lock().unwrap_or_else(|e| e.into_inner()).drain(..)) }
    /// A frame reads its input now. With `record` off (warm-up, menus) events are thrown away.
    pub fn read(&mut self, record: bool) { self.read_at(now(), record) }
    fn read_at(&mut self, t: f64, record: bool) { if !record { self.arrived.clear(); self.look.clear(); self.click.clear(); return } for at in self.arrived.drain(..) { self.look.push(Ev { at, read: t }); self.click.push(Ev { at, read: t }) } }
    /// The frame went to the renderer under this number, after `ticks` simulation ticks. `alpha` = how far between the last two ticks bodies are drawn.
    pub fn submitted(&mut self, id: u64, ticks: u32, alpha: f32, record: bool) {
        if !record { return } self.body_ms.push((1.0 - alpha.clamp(0.0, 1.0)) * 1000.0 / 60.0); let click = if ticks > 0 { std::mem::take(&mut self.click) } else { self.idle += 1; vec![] };
        let f = Frame { id, look: std::mem::take(&mut self.look), click }; if f.look.len() + f.click.len() > 0 { self.frames.push_back(f) }
        while self.frames.len() > 64 { if let Some(f) = self.frames.pop_front() { self.lost += f.look.len() as u32 } }
    }
    /// The display showed frame `id` at `t` seconds (see `now`); 0 = it was never shown, so its events wait for the next picture.
    pub fn presented(&mut self, id: u64, t: f64) {
        let Some(i) = self.frames.iter().position(|f| f.id == id) else { if t <= 0.0 { self.skipped += 1 } return }; let Some(mut f) = self.frames.remove(i) else { return };
        if t <= 0.0 { self.skipped += 1; match self.frames.get_mut(i) { Some(n) => { n.look.append(&mut f.look); n.click.append(&mut f.click) } None => { self.look.append(&mut f.look); self.click.append(&mut f.click) } } return }
        let ms = |s: f64| (s * 1e3) as f32; for e in &f.look { self.look_ms.push(ms(t - e.at)); self.wait_ms.push(ms(e.read - e.at)); self.pipe_ms.push(ms(t - e.read)) } for e in &f.click { self.click_ms.push(ms(t - e.at)) }
    }
    /// JSON object. `event_to_picture` = `event_to_read` + `read_to_picture`; `body_late` = how old the drawn position of bodies is.
    pub fn json(&self) -> String {
        format!("{{\"look_event_to_picture_ms\":{},\"click_event_to_picture_ms\":{},\"event_to_read_ms\":{},\"read_to_picture_ms\":{},\"body_late_ms\":{},\"frames_without_tick\":{},\"frames_not_shown\":{},\"events_lost\":{}}}", stat(&self.look_ms), stat(&self.click_ms), stat(&self.wait_ms), stat(&self.pipe_ms), stat(&self.body_ms), self.idle, self.skipped, self.lost)
    }
}
pub(crate) fn stat(v: &[f32]) -> String {
    if v.is_empty() { return "{\"n\":0}".into() } let mut s = v.to_vec(); s.sort_by(f32::total_cmp); let p = |q: f32| s.get(((s.len() as f32 * q).ceil() as usize).clamp(1, s.len()) - 1).copied().unwrap_or(0.0);
    format!("{{\"n\":{},\"p50\":{:.2},\"p95\":{:.2},\"p99\":{:.2},\"mean\":{:.2},\"max\":{:.2}}}", s.len(), p(0.5), p(0.95), p(0.99), s.iter().sum::<f32>() / s.len() as f32, p(1.0))
}

#[cfg(test)]
mod t { use super::*;
    fn fire(p: &mut Probe, t: f64) { p.fired.lock().unwrap().push_back(t); p.arrived() }
    #[test] fn look_and_click_reach_the_right_picture() {
        let mut p = Probe::default(); fire(&mut p, 1.000); p.read_at(1.010, true); p.submitted(7, 0, 0.5, true); fire(&mut p, 1.012); p.read_at(1.026, true); p.submitted(8, 1, 1.0, true); p.presented(7, 1.050); p.presented(8, 1.067);
        // The first click waited for the tick of frame 8.
        assert_eq!(p.look_ms.iter().map(|v| v.round()).collect::<Vec<_>>(), [50.0, 55.0]); assert_eq!(p.click_ms.iter().map(|v| v.round()).collect::<Vec<_>>(), [67.0, 55.0]); assert_eq!(p.idle, 1); assert!((p.body_ms[0] - 8.33).abs() < 0.01 && p.body_ms[1] == 0.0);
        assert!(p.look_ms.iter().zip(p.wait_ms.iter().zip(&p.pipe_ms)).all(|(a, (b, c))| (a - b - c).abs() < 0.01)); assert!(p.json().contains("\"n\":2"));
    }
    #[test] fn a_picture_never_shown_hands_its_events_on() {
        let mut p = Probe::default(); fire(&mut p, 1.0); p.read_at(1.001, true); p.submitted(1, 1, 1.0, true); fire(&mut p, 1.01); p.read_at(1.017, true); p.submitted(2, 1, 1.0, true); p.presented(1, 0.0); p.presented(2, 1.05); assert_eq!((p.look_ms.len(), p.skipped, p.look_ms.iter().fold(0.0f32, |a, b| a.max(*b)).round()), (2, 1, 50.0));
        fire(&mut p, 2.0); p.read_at(2.0, true); p.submitted(3, 1, 1.0, true); p.presented(3, 0.0); p.read_at(2.017, true); p.submitted(4, 1, 1.0, true); p.presented(4, 2.05); assert_eq!((p.look_ms.len(), p.click_ms.len()), (3, 3));
    }
    #[test] fn warm_up_and_missing_answers_do_not_count() { let mut p = Probe::default(); fire(&mut p, 1.0); p.read_at(1.0, false); p.submitted(1, 1, 1.0, false); p.presented(1, 1.05); assert!(p.look_ms.is_empty()); for i in 0..200 { fire(&mut p, i as f64); p.read_at(i as f64, true); p.submitted(i, 1, 1.0, true) } assert!(p.frames.len() <= 64 && p.lost == 136); assert_eq!(stat(&[]), "{\"n\":0}") }
    /// Waits for the result, never for a fixed time: a busy machine may take long. The thread owns `m`, so it has ended when `n` is the only one left.
    #[test] fn the_thread_fires_and_stops() {
        let until = |f: &mut dyn FnMut() -> bool| { let t = now(); while !f() { assert!(now() - t < 30.0, "waited 30 s"); std::thread::sleep(Duration::from_millis(5)) } };
        let n = Arc::new(()); let m = n.clone(); let mut p = Probe::start(move || { let _ = &m; }); until(&mut || { p.arrived(); p.arrived.len() >= 3 });
        let t = now(); assert!(p.arrived.iter().all(|a| *a > 0.0 && *a <= t) && p.arrived.windows(2).all(|w| w[0] < w[1])); drop(p); until(&mut || Arc::strong_count(&n) == 1)
    }
}
