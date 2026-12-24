//! Dynamic resolution. Steers on when frames finish, not on GPU milliseconds: at a fixed 60 Hz the Mac seems to lower the GPU clock until the
//! work fills the frame, so GPU time reads about 17 ms at any resolution and would drive the scale to its floor for nothing (examples/island bench).
//! Early warning: with frames queued, a GPU that falls behind finishes them further than one refresh apart for a while before one is missed.
const PERIOD: f32 = 1000.0 / 60.0;
/// GPU time below which a late frame is somebody else's fault (CPU hitch, loading) and fewer pixels would not help.
const GPU_BOUND: f32 = 13.0;
/// Never softer than this; a slower frame has to be made cheaper instead.
const FLOOR: f32 = 0.67;
/// Only for players who chose less than [`FLOOR`] themselves (the level Low, or the slider).
const CHOSEN_FLOOR: f32 = 0.50;
#[derive(Clone, Copy, Debug)]
pub struct Scaler { pub scale: f32, slow: u32, calm: u32, hold: u32, retry: u32 }
impl Default for Scaler { fn default() -> Self { Scaler { scale: 0.67, slow: 0, calm: 0, hold: 0, retry: 150 } } }
impl Scaler {
    pub fn at(scale: f32) -> Scaler { Scaler { scale, ..Default::default() } }
    /// The same for another frame time wanted, in milliseconds (a frame limit): everything counts in shares of it.
    pub fn step_for(&mut self, want_ms: f32, interval_ms: f32, gpu_ms: f32, hi: f32) -> f32 { let k = if want_ms > 1.0 { PERIOD / want_ms } else { 1.0 }; self.step(if interval_ms > 250.0 { interval_ms } else { interval_ms * k }, gpu_ms * k, hi) }
    /// One finished frame: time since the previous one finished, its GPU time, and the quality setting (upper limit).
    pub fn step(&mut self, interval_ms: f32, gpu_ms: f32, hi: f32) -> f32 {
        let hi = hi.clamp(0.34, 1.0); let lo = if hi < FLOOR - 0.005 { CHOSEN_FLOOR.min(hi) } else { FLOOR.min(hi) }; self.scale = self.scale.clamp(lo, hi); if !(interval_ms > 0.0) || interval_ms > 250.0 { return self.scale } // pause, loading
        let gpu = gpu_ms > GPU_BOUND; let (slip, miss) = (gpu && interval_ms > PERIOD * 1.04, gpu && interval_ms > PERIOD * 1.5);
        self.slow = if miss { self.slow + 3 } else if slip { self.slow + 1 } else { self.slow.saturating_sub(2) }; self.calm = if slip { 0 } else { self.calm + 1 }; self.hold = self.hold.saturating_sub(1); if self.hold > 0 { return self.scale }
        if self.slow >= 5 && self.scale > lo { self.scale = (self.scale * if miss { 0.86 } else { 0.92 }).max(lo); self.slow = 0; self.hold = 8; self.retry = (self.retry * 3 / 2).min(600) } // down within about five frames; at most 10 s to the next try
        else if self.calm > self.retry && self.scale < hi { self.scale = (self.scale * 1.03).min(hi); self.calm = self.retry / 2; self.hold = 8; if self.scale >= hi { self.retry = 150 } }
        self.scale
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    const HI: f32 = 0.90;
    fn run(s: &mut Scaler, n: u32, f: impl Fn(u32, f32) -> (f32, f32)) -> u32 { let (mut c, mut last) = (0, s.scale); for i in 0..n { let (a, b) = f(i, s.scale); let v = s.step(a, b, HI); c += (v != last) as u32; last = v } c }
    #[test] fn holds_when_the_clock_drops_but_frames_arrive() { let mut s = Scaler::at(HI); run(&mut s, 4000, |i, _| (if i % 2 == 0 { 19.0 } else { 14.3 }, 17.5)); assert_eq!(s.scale, HI) }
    #[test] fn steps_down_on_the_warning_before_a_miss() { let mut s = Scaler::at(HI); run(&mut s, 6, |_, _| (17.9, 17.9)); assert!(s.scale < 0.84, "{}", s.scale) }
    #[test] fn never_goes_below_the_floor() { let mut s = Scaler::at(HI); run(&mut s, 5000, |_, _| (40.0, 39.0)); assert_eq!(s.scale, 0.67); let mut s = Scaler::at(0.67); for _ in 0..5000 { s.step(40.0, 39.0, 0.67); } assert_eq!(s.scale, 0.67); let mut s = Scaler::at(0.6); for _ in 0..5000 { s.step(40.0, 39.0, 0.6); } assert_eq!(s.scale, 0.50) }
    #[test] fn never_rests_at_the_floor() { let mut s = Scaler::at(HI); run(&mut s, 900, |_, _| (24.0, 23.0)); let c = run(&mut s, 1500, |_, _| (16.7, 16.0)); assert!(c > 0); run(&mut s, 9000, |_, _| (16.7, 16.0)); assert_eq!(s.scale, HI) }
    #[test] fn ignores_cpu_hitches_and_pauses() { let mut s = Scaler::at(HI); run(&mut s, 2000, |i, _| (if i % 5 == 0 { 40.0 } else { 16.7 }, 9.0)); run(&mut s, 50, |_, _| (900.0, 20.0)); run(&mut s, 2000, |i, _| (if i % 90 == 0 { 33.0 } else { 16.7 }, 16.0)); assert_eq!(s.scale, HI) }
    #[test] fn a_frame_limit_moves_the_goal() { let mut s = Scaler::at(HI); for _ in 0..600 { s.step_for(1000.0 / 30.0, 33.3, 22.0, HI); } assert_eq!(s.scale, HI); for _ in 0..60 { s.step_for(1000.0 / 120.0, 12.0, 11.8, HI); } assert_eq!(s.scale, 0.67) }
    #[test] fn settles_instead_of_hunting() { let mut s = Scaler::at(HI); let c = run(&mut s, 7200, |_, k| (if k > 0.80 { 18.5 } else { 16.7 }, 17.0)); assert!(s.scale > 0.70 && c < 80, "{c} changes in two minutes, at {}", s.scale) }
}
