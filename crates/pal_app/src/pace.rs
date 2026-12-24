//! Frame rate of the last ten seconds for the counter in the corner. Definitions are the Performance lead's, the same as in the tables:
//! average = frames / elapsed time; p95 and p99 = nearest rank; 1 % low = 1000 / mean of the slowest 1 % of frames (at least one). Owner: Settings.
use pal_core::FrameStats;

const N: usize = 1024; const WINDOW_MS: f32 = 10_000.0; const EVERY_MS: f32 = 500.0;
/// A ring of frame times. Nothing is allocated or sorted while frames are pushed, only twice a second.
pub struct Pace { ms: [f32; N], at: usize, len: usize, since: f32, pub stats: FrameStats }
impl Default for Pace { fn default() -> Self { Pace { ms: [0.0; N], at: 0, len: 0, since: 0.0, stats: FrameStats::default() } } }
impl Pace {
    /// Time between two pictures in milliseconds.
    pub fn push(&mut self, ms: f32) {
        if !(ms > 0.0 && ms.is_finite()) { return } self.ms[self.at] = ms; self.at = (self.at + 1) % N; self.len = (self.len + 1).min(N); self.since += ms; if self.since < EVERY_MS { return } self.since = 0.0;
        let mut v = [0.0f32; N]; let (mut n, mut sum) = (0, 0.0f32); while n < self.len && sum < WINDOW_MS { let x = self.ms[(self.at + N - 1 - n) % N]; v[n] = x; sum += x; n += 1 }
        let v = &mut v[..n]; v.sort_unstable_by(f32::total_cmp); let rank = |p: f32| v[((n as f32 * p).ceil() as usize).clamp(1, n) - 1]; let slow = (n / 100).max(1);
        self.stats = FrameStats { average: n as f32 * 1000.0 / sum, low1: 1000.0 * slow as f32 / v[n - slow..].iter().sum::<f32>(), p95: rank(0.95), p99: rank(0.99) }
    }
}
#[cfg(test)]
mod t { use super::*;
    #[test] fn numbers_follow_the_definitions() {
        let mut p = Pace::default(); for i in 0..600 { p.push(if i % 120 == 50 { 50.0 } else { 16.0 }) } let s = p.stats;
        assert!((s.low1 - 20.0).abs() < 0.5, "{}", s.low1); assert_eq!((s.p95, s.p99), (16.0, 16.0)); assert!((s.average - 1000.0 / 16.283).abs() < 0.2, "{}", s.average);
        for _ in 0..3000 { p.push(8.0) } assert!((p.stats.average - 125.0).abs() < 0.1 && (p.stats.low1 - 125.0).abs() < 0.1); for x in [f32::NAN, -1.0, 0.0, f32::INFINITY] { p.push(x) } assert!(p.stats.average.is_finite());
    }
}
