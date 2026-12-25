//! Dynamic resolution. Steers on when frames finish, not on GPU milliseconds: at a fixed 60 Hz the Mac seems to lower the GPU clock until the
//! work fills the frame, so GPU time reads about 17 ms at any resolution and would drive the scale to its floor for nothing (examples/island bench).
//! Early warning: with frames queued, a GPU that falls behind finishes them further than one refresh apart for a while before one is missed.
const PERIOD: f32 = 1000.0 / 60.0;
/// Work of the GPU (ms) below which a late frame is somebody else's fault (CPU hitch, loading) and fewer pixels would not help. At 60 Hz the clock of the
/// GPU drops and ordinary frames read up to 14 ms with none missed; one that misses its refresh by itself works 0.9 of it or more.
const GPU_BOUND: f32 = 15.0;
/// Down when the GPU owes this many frames. It is forgiven one in 200, the share of missed frames we allow (0.5 %), so a lone one changes nothing. Forgiving
/// one a second hid a GPU that was 2 % too slow: 58 pictures a second, for good.
const OWED: f32 = 2.5;
const FORGIVEN: f32 = 1.0 / 200.0;
/// What a lone long frame owes. Fewer pixels help against many frames that are each too slow, not against a rare hitch (loading, an effect, another program):
/// one of those a second is forgiven in that second ([`FORGIVEN`] times 60). The price: a GPU that misses exactly one refresh a second stays as it is.
const HITCH: f32 = 0.3;
/// Calm: over the last two seconds or so frames came at most this share of a refresh late, on average. Not an unbroken row of good ones: one long frame a
/// second would else hold the picture down for good. A GPU 2 % too slow is not calm.
const CALM: f32 = 0.010;
/// Work per frame (ms, average of the last second or so) that leaves room for a step up. Above it the GPU may just about keep up, or only have a low clock:
/// then the next try waits for [`RETRY_MAX`].
const RESERVE: f32 = 15.8;
/// One step down and one step up, small enough not to be seen.
const DOWN: f32 = 0.97;
const UP: f32 = 1.02;
/// Frames that were on their way when the scale changed say nothing about the new one.
const UNDER_WAY: u32 = 4;
/// Calm frames before the first step up, and between two of them.
const RETRY: u32 = 120;
const UP_EVERY: u32 = 40;
/// A step up that is taken back within this many frames has failed (just too much shows late) and doubles the wait for the next try, to at most [`RETRY_MAX`].
const FAILED: u32 = 600;
const RETRY_MAX: u32 = 1200;
/// `hi`: the setting it works for. `owed`: how far the GPU is behind, in frames. `age`: frames since the latest step up. `work`: average work of a frame, ms. `lag`: average delay, in refreshes. `long`: the latest frame was a long one.
#[derive(Clone, Copy, Debug)]
pub struct Scaler { pub scale: f32, hi: f32, owed: f32, calm: u32, hold: u32, retry: u32, climbing: bool, age: u32, work: f32, lag: f32, long: bool }
/// Before the first step the renderer takes the smaller of this scale and the setting: the setting.
impl Default for Scaler { fn default() -> Self { Scaler::at(1.0) } }
impl Scaler {
    pub fn at(scale: f32) -> Scaler { Scaler { scale, hi: scale, owed: 0.0, calm: 0, hold: 0, retry: RETRY, climbing: false, age: FAILED, work: PERIOD, lag: 0.0, long: false } }
    /// Before every frame: another level or slider shows in this very frame, whether or not the GPU has finished one since.
    pub fn limit(&mut self, hi: f32) { let hi = hi.clamp(0.34, 1.0); if hi != self.hi { *self = Scaler::at(hi) } }
    /// One look at the GPU: `frames` have finished since the last one, `elapsed_ms` between their ends, `work_ms` of it at work. Two frames often finish
    /// between two looks; each took its share.
    pub fn seen(&mut self, want_ms: f32, elapsed_ms: f32, work_ms: f32, frames: u32, hi: f32) -> f32 {
        let n = frames.max(1) as f32; for _ in 0..frames.min(8) { self.step_for(want_ms, elapsed_ms / n, work_ms / n, hi); } self.scale
    }
    /// The same for another frame time wanted, in milliseconds (a frame limit): everything counts in shares of it.
    pub fn step_for(&mut self, want_ms: f32, interval_ms: f32, gpu_ms: f32, hi: f32) -> f32 { let k = if want_ms > 1.0 { PERIOD / want_ms } else { 1.0 }; self.step(if interval_ms > 250.0 { interval_ms } else { interval_ms * k }, gpu_ms * k, hi) }
    /// One finished frame: time since the previous one finished, how long the GPU worked on it, and the quality setting (upper limit).
    pub fn step(&mut self, interval_ms: f32, gpu_ms: f32, hi: f32) -> f32 {
        self.limit(hi); let hi = self.hi;
        let lo = pal_core::quality::softest_scale(hi); // never softer; a slower frame has to be made cheaper instead
        self.scale = self.scale.clamp(lo, hi);
        if !(interval_ms > 0.0) || interval_ms > 250.0 { return self.scale } // pause, loading
        if self.hold > 0 { self.hold -= 1; return self.scale }
        // Single intervals jump by many milliseconds although the display gets every picture; only what they add up to tells. A long one counts as one frame.
        let long = interval_ms > PERIOD * 1.5; let late = if long && !self.long { HITCH } else { (interval_ms / PERIOD - 1.0).clamp(-1.0, 1.0) }; self.long = long; // a whole refresh lost while the GPU worked less than one: it waited for the program
        let bound = if long { PERIOD } else { GPU_BOUND }; let late = if gpu_ms > bound { late } else { late.min(0.0) };
        self.owed = (self.owed + late - FORGIVEN).clamp(0.0, OWED);
        self.lag = (self.lag + (late.max(-0.5) - self.lag) / 120.0).min(CALM * 5.0); // no higher, or a slow stretch would be remembered for long
        self.age = self.age.saturating_add(1); self.calm = if self.lag > CALM { 0 } else { self.calm + 1 }; self.work += (gpu_ms.min(2.0 * PERIOD) - self.work) / 60.0;
        let wait = if self.work > RESERVE { RETRY_MAX } else if self.climbing { UP_EVERY } else { self.retry };
        if self.owed >= OWED && self.scale > lo {
            if self.age < FAILED { self.retry = (self.retry * 2).min(RETRY_MAX) }
            *self = Scaler { scale: (self.scale * DOWN).max(lo), owed: 0.0, calm: 0, hold: UNDER_WAY, climbing: false, age: FAILED, ..*self }
        } else if self.scale < hi && self.calm > wait {
            *self = Scaler { scale: (self.scale * UP).min(hi), calm: 0, hold: UNDER_WAY, climbing: true, age: 0, ..*self }
        } else if self.scale >= hi && self.calm > RETRY_MAX { self.retry = RETRY }
        self.scale
    }
}
/// Frame time (ms) to aim at: that of `limit` (pictures a second, 0 = none: 60), but with `vsync` never faster than the display's `refresh` (Hz).
/// A display of 50 or 59 Hz would else look like a GPU that is always late.
pub fn wanted_ms(vsync: bool, limit: f32, refresh: f32) -> f32 {
    let want = if limit > 0.0 { 1000.0 / limit.max(20.0) } else { PERIOD };
    if vsync && (20.0..1000.0).contains(&refresh) { want.max(1000.0 / refresh) } else { want }
}
#[cfg(test)]
mod tests {
    use super::*;
    const HI: f32 = 0.90;
    fn run(s: &mut Scaler, n: u32, f: impl Fn(u32, f32) -> (f32, f32)) -> u32 { let (mut c, mut last) = (0, s.scale); for i in 0..n { let (a, b) = f(i, s.scale); let v = s.step(a, b, HI); c += (v != last) as u32; last = v } c }
    #[test] fn holds_when_the_clock_drops_but_frames_arrive() { let mut s = Scaler::at(HI); run(&mut s, 4000, |i, _| (if i % 2 == 0 { 19.0 } else { 14.3 }, 17.5)); assert_eq!(s.scale, HI) }
    #[test] fn steps_down_on_the_warning_before_a_miss() { let mut s = Scaler::at(HI); run(&mut s, 90, |_, _| (17.9, 17.9)); assert!(s.scale < HI && s.scale > HI * 0.94, "{}", s.scale) }
    #[test] fn starts_at_the_setting_and_follows_a_new_one() { let mut s = Scaler::default(); for hi in [0.80, 0.67, 0.50, 0.85, 0.80] { s.limit(hi); assert_eq!(s.scale, hi); assert_eq!(s.step(16.7, 14.0, hi), hi) } }
    #[test] fn a_lone_slow_frame_changes_nothing() { let mut s = Scaler::at(0.80); for i in 0..12000 { let slow = i % 240 == 7; assert_eq!(s.step(if slow { 33.4 } else { 16.667 }, if slow { 32.0 } else { 14.0 }, 0.80), 0.80) } }
    /// As recorded in a match at 60 Hz: ends 10 to 24 ms apart, often two between two looks, and no picture missing.
    #[test] fn uneven_ends_are_no_delay() { let mut s = Scaler::at(0.80); for _ in 0..1000 { for (ms, n) in [(21.7, 1), (12.9, 1), (32.1, 2), (22.5, 1), (10.8, 1), (33.336, 2)] { assert_eq!(s.seen(PERIOD, ms, 14.0 * n as f32, n, 0.80), 0.80) } } }
    #[test] fn a_slow_program_does_not_make_the_picture_soft() { for work in [11.0, 14.0] { let mut s = Scaler::at(0.80); for _ in 0..3000 { assert_eq!(s.step(33.3, work, 0.80), 0.80) } } }
    #[test] fn work_longer_than_a_refresh_counts_when_the_gpu_waits_for_the_display() { let mut s = Scaler::at(0.80); for _ in 0..600 { s.step(33.3, 18.0, 0.80); } assert_eq!(s.scale, 0.76) }
    #[test] fn a_slow_view_reaches_the_floor_in_three_seconds_and_a_calm_one_the_setting_in_fifteen() {
        for (ms, secs) in [(17.9, 10.0), (22.0, 3.0), (25.0, 3.0), (40.0, 3.0)] {
            let mut s = Scaler::at(0.85); let (mut t, mut last) = (0.0, 0.85);
            while s.scale > 0.67 { let v = s.step(ms, ms - 1.0, 0.85); assert!(v >= last * 0.969); last = v; t += ms; assert!(t < secs * 1e3, "{ms}: at {v}") }
            t = 0.0; while s.scale < 0.85 { let v = s.step(16.667, 14.0, 0.85); assert!(v <= last * 1.021); last = v; t += 16.7; assert!(t < 15000.0, "{ms}: at {v}") }
        }
    }
    #[test] fn a_long_heavy_view_is_forgotten_soon() { let mut s = Scaler::at(0.80); for _ in 0..3000 { s.step(24.0, 23.0, 0.80); } assert_eq!(s.scale, 0.76); for _ in 0..600 { s.step(16.667, 14.0, 0.80); } assert_eq!(s.scale, 0.80) }
    /// The limit lies just under the setting: every climb fails, and the tries become rare.
    #[test] fn a_climb_that_fails_is_tried_less_often() { let mut s = Scaler::at(0.80); let (mut c, mut last) = (0, 0.80); for _ in 0..7200 { let v = s.step(if s.scale > 0.785 { 18.5 } else { 16.667 }, 17.0, 0.80); c += (v != last) as u32; last = v } assert!(c < 60, "{c}"); assert!(s.scale > 0.75) }
    #[test] fn a_slower_display_is_no_slow_gpu() {
        for (hz, want) in [(60.0, PERIOD), (120.0, PERIOD), (59.94, 1000.0 / 59.94), (50.0, 20.0), (0.0, PERIOD), (f32::NAN, PERIOD)] { assert_eq!(wanted_ms(true, 0.0, hz), want) }
        assert_eq!((wanted_ms(false, 0.0, 50.0), wanted_ms(true, 120.0, 60.0), wanted_ms(true, 30.0, 60.0)), (PERIOD, PERIOD, 1000.0 / 30.0));
        let mut s = Scaler::at(0.80); for _ in 0..6000 { s.step_for(wanted_ms(true, 0.0, 50.0), 20.0, 18.5, 0.80); } assert_eq!(s.scale, 0.80)
    }
    #[test] fn never_goes_below_the_floor() { let mut s = Scaler::at(HI); run(&mut s, 5000, |_, _| (40.0, 39.0)); assert_eq!(s.scale, 0.67); let mut s = Scaler::at(0.67); for _ in 0..5000 { s.step(40.0, 39.0, 0.67); } assert_eq!(s.scale, 0.67); let mut s = Scaler::at(0.6); for _ in 0..5000 { s.step(40.0, 39.0, 0.6); } assert_eq!(s.scale, 0.50) }
    /// As measured in the heaviest forest at 60 Hz (24 Dec): work 17.1 ms at 0.75, a little less below it. It gets under one refresh within 15 s and stays there.
    #[test] fn a_gpu_a_little_too_slow_goes_down_and_stays() {
        let mut s = Scaler::at(0.85); let (mut ups, mut last, mut late) = (0, 0.85, 0.0f32);
        for i in 0..5400 { let work = 17.1 + 5.0 * (s.scale * s.scale - 0.5625) + if i % 2 == 0 { 0.3 } else { -0.3 }; let v = s.step(work.max(PERIOD), work, 0.85);
            if v > last { ups += 1; assert!(i > 1500, "up after {i}") } if i > 900 { late += (work - PERIOD).max(0.0) / PERIOD; assert!(v < 0.75, "at {v} after {i}") } last = v }
        assert!(ups < 5 && late < 40.0, "{ups} steps up, {late} frames late in 75 s");
        let mut n = 0; while s.scale < 0.85 { s.step(16.667, 14.0, 0.85); n += 1; assert!(n < 1200) }
    }
    /// Low, Medium, High, Ultra, and sliders beside High, in a view that is far too slow.
    #[test] fn each_level_has_its_floor() { for (hi, floor) in [(0.50, 0.50), (0.67, 0.67), (0.80, 0.76), (0.85, 0.67), (0.75, 0.67), (0.90, 0.67)] { let mut s = Scaler::at(hi); for _ in 0..5000 { s.step(40.0, 39.0, hi); } assert_eq!(s.scale, floor, "{hi}") } }
    /// Ends as recorded in a match (uneven, no picture missing) and one frame of 60 ms a second: a sharp picture stays sharp, and a soft one gets sharp again.
    #[test] fn one_long_frame_a_second_does_not_hold_it_down() {
        const ENDS: [f32; 8] = [21.7, 12.9, 16.05, 16.05, 22.5, 10.8, 16.668, 16.668]; let hitch = |i: usize| if i % 60 == 30 { (60.0, 58.0) } else { (ENDS[i % 8], 14.0) };
        let mut s = Scaler::at(0.85); for i in 0..18000 { let (a, b) = hitch(i); assert_eq!(s.step(a, b, 0.85), 0.85, "{i}") }
        for _ in 0..1200 { s.step(24.0, 23.0, 0.85); } assert_eq!(s.scale, 0.67); let (mut n, mut ms) = (0, 0.0); while s.scale < 0.85 { let (a, b) = hitch(n); s.step(a, b, 0.85); n += 1; ms += a; assert!(ms < 20e3, "still at {}", s.scale) }
    }
    /// 7 % too slow with uneven ends: early ends must not hide it.
    #[test] fn a_slow_gpu_with_uneven_ends_goes_down() { let mut s = Scaler::at(0.80); for i in 0..90 { s.step(if i % 2 == 0 { 24.9 } else { 10.9 }, 17.9, 0.80); } assert!(s.scale < 0.80) }
    #[test] fn two_percent_too_slow_is_not_calm() { let mut s = Scaler::at(0.85); let mut last = 0.85; for i in 0..3000 { let v = s.step(17.0, 17.0, 0.85); assert!(v <= last, "up after {i}"); last = v } assert_eq!(s.scale, 0.67) }
    #[test] fn never_rests_at_the_floor() { let mut s = Scaler::at(HI); run(&mut s, 900, |_, _| (24.0, 23.0)); let c = run(&mut s, 1500, |_, _| (16.7, 16.0)); assert!(c > 0); run(&mut s, 9000, |_, _| (16.7, 16.0)); assert!(s.scale > 0.75, "{}", s.scale); run(&mut s, 1200, |_, _| (16.7, 15.0)); assert_eq!(s.scale, HI) }
    #[test] fn ignores_cpu_hitches_and_pauses() { let mut s = Scaler::at(HI); run(&mut s, 2000, |i, _| (if i % 5 == 0 { 40.0 } else { 16.7 }, 9.0)); run(&mut s, 50, |_, _| (900.0, 20.0)); run(&mut s, 2000, |i, _| (if i % 90 == 0 { 33.0 } else { 16.7 }, 16.0)); assert_eq!(s.scale, HI) }
    #[test] fn a_frame_limit_moves_the_goal() { let mut s = Scaler::at(HI); for _ in 0..600 { s.step_for(1000.0 / 30.0, 33.3, 22.0, HI); } assert_eq!(s.scale, HI); for _ in 0..240 { s.step_for(1000.0 / 120.0, 12.0, 11.8, HI); } assert_eq!(s.scale, 0.67) }
    #[test] fn settles_instead_of_hunting() { let mut s = Scaler::at(HI); let c = run(&mut s, 7200, |_, k| (if k > 0.80 { 18.5 } else { 16.7 }, 17.0)); assert!(s.scale > 0.70 && c < 80, "{c} changes in two minutes, at {}", s.scale) }
}
