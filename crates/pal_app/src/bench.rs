//! Frame statistics for `--bench` and headless runs, printed as one JSON line.
use crate::game::Timing;
use crate::gfx::RenderStats;

#[derive(Default)]
pub struct Bench { frame: Vec<f32>, cpu: Vec<f32>, gpu: Vec<f32>, sim: Vec<f32>, ai: Vec<f32>, anim: Vec<f32>, scene: Vec<f32>, fx: Vec<f32>, ui: Vec<f32>, render: Vec<f32>, tris: Vec<f32>, draws: Vec<f32>, scale: Vec<f32>, pub secs: f32, rss_max: f32, n: u32, posed: Vec<f32>, crowd: Vec<(u32, f32)>, pub table: String }
/// p in 0..1, nearest rank on a copy.
pub fn pct(v: &[f32], p: f32) -> f32 { if v.is_empty() { return 0.0 } let mut s = v.to_vec(); s.sort_by(f32::total_cmp); s[((s.len() as f32 * p).ceil() as usize).clamp(1, s.len()) - 1] }
/// Mean of the slowest `share` of the frames (at least one). `1000 / tail(v, 0.01)` is the "1 % low" in frames per second.
pub fn tail(v: &[f32], share: f32) -> f32 { if v.is_empty() { return 0.0 } let mut s = v.to_vec(); s.sort_by(|a, b| b.total_cmp(a)); let n = ((s.len() as f32 * share).ceil() as usize).clamp(1, s.len()); s[..n].iter().sum::<f32>() / n as f32 }
/// Upper limits (ms) of the histogram; the last count is everything above.
pub const BINS: [f32; 9] = [8.0, 11.0, 14.0, 16.8, 20.0, 25.0, 33.4, 50.0, 100.0];
pub fn histogram(v: &[f32]) -> [u32; 10] { let mut n = [0; 10]; for x in v { n[BINS.iter().position(|b| x <= b).unwrap_or(9)] += 1 } n }
fn stat(v: &[f32]) -> String { let mean = if v.is_empty() { 0.0 } else { v.iter().sum::<f32>() / v.len() as f32 }; format!("{{\"p50\":{:.3},\"p90\":{:.3},\"p95\":{:.3},\"p99\":{:.3},\"mean\":{mean:.3},\"max\":{:.3}}}", pct(v, 0.5), pct(v, 0.9), pct(v, 0.95), pct(v, 0.99), pct(v, 1.0)) }
impl Bench {
    /// `frame_ms`: interval between presented frames. `cpu_ms`: main-thread work excluding waiting for the display.
    pub fn push(&mut self, frame_ms: f32, cpu_ms: f32, t: &Timing, r: Option<RenderStats>) {
        self.n += 1; self.secs += frame_ms / 1e3; self.frame.push(frame_ms); self.cpu.push(cpu_ms); self.sim.push(t.sim_ms); self.ai.push(t.ai_ms); self.anim.push(t.anim_ms); self.posed.push(t.posed as f32); self.scene.push(t.scene_ms); self.fx.push(t.fx_ms); self.ui.push(t.ui_ms);
        if let Some(r) = r { self.gpu.push(r.gpu_ms); self.render.push(r.cpu_ms); self.tris.push(r.tris as f32); self.draws.push(r.draws as f32); self.scale.push(r.scale) }
        if self.n % 60 == 1 { self.rss_max = self.rss_max.max(crate::threads::rss_mb()) }
    }
    /// One frame of a back-to-back burst (`--gpu`). `ms` is the time between the ends of two frames, the true cost: `gpu_ms` adds up two command buffers that overlap.
    pub fn crowd(&mut self, match_t: f32, ms: f32, people: [u32; 4], r: &RenderStats) {
        use std::fmt::Write; self.crowd.push((people[3], ms)); if self.table.is_empty() { self.table = "match_s,frame_ms,scale,draws,tris,people_15m,people_40m,people_100m,people_all,gpu_sum_ms,passes_ms".into() }
        let _ = write!(self.table, "\n{match_t:.2},{ms:.3},{:.3},{},{},{},{},{},{},{:.3},{}", r.scale, r.draws, r.tris, people[0], people[1], people[2], people[3], r.gpu_ms, r.passes.iter().map(|p| format!("{p:.2}")).collect::<Vec<_>>().join(" "));
    }
    fn crowds(&self) -> String {
        if self.crowd.is_empty() { return String::new() }
        let v: Vec<String> = [(0, 1), (2, 3), (4, 6), (7, 10), (11, 99)].iter().filter_map(|&(a, b)| { let g: Vec<f32> = self.crowd.iter().filter(|c| c.0 >= a && c.0 <= b).map(|c| c.1).collect(); (!g.is_empty()).then(|| format!("\"{a}-{b}\":{{\"frames\":{},\"p50\":{:.2},\"p95\":{:.2},\"max\":{:.2}}}", g.len(), pct(&g, 0.5), pct(&g, 0.95), pct(&g, 1.0))) }).collect();
        let all: Vec<f32> = self.crowd.iter().map(|c| c.1).collect(); format!(",\"back_to_back_ms\":{},\"by_characters\":{{{}}}", stat(&all), v.join(","))
    }
    pub fn len(&self) -> usize { self.frame.len() }
    pub fn is_empty(&self) -> bool { self.frame.is_empty() }
    /// `refresh_ms`: display interval; a frame that took over 1.5 of them missed at least one refresh.
    pub fn json(&self, refresh_ms: f32, extra: &str) -> String {
        let dropped: u32 = self.frame.iter().map(|f| ((f / refresh_ms).round() as i32 - 1).max(0) as u32).sum(); let slow = self.frame.iter().filter(|f| **f > 33.4).count();
        let gpu = if self.gpu.is_empty() { String::new() } else { format!(",\"gpu_ms\":{},\"render_cpu_ms\":{},\"tris\":{},\"draws\":{},\"render_scale\":{}", stat(&self.gpu), stat(&self.render), stat(&self.tris), stat(&self.draws), stat(&self.scale)) };
        format!("{{\"frames\":{},\"seconds\":{:.2},\"frame_ms\":{},\"cpu_ms\":{}{gpu},\"dropped_frames\":{dropped},\"spikes_over_33ms\":{slow},\"refresh_ms\":{refresh_ms:.3},\"rate\":{{\"average_fps\":{:.2},\"low1_fps\":{:.2},\"low01_fps\":{:.2}}},\"histogram_upto_ms\":{BINS:?},\"histogram\":{:?},\"actors_posed\":{},\"phase\":{{\"sim_step\":{},\"think\":{},\"animate\":{},\"assemble\":{},\"effects\":{},\"interface\":{}}},\"memory_mb\":{{\"max\":{:.0}}}{}{extra}}}",
            self.frame.len(), self.secs, stat(&self.frame), stat(&self.cpu), self.frame.len() as f32 / self.secs.max(1e-3), 1e3 / tail(&self.frame, 0.01).max(1e-3), 1e3 / tail(&self.frame, 0.001).max(1e-3), histogram(&self.frame), stat(&self.posed), stat(&self.sim), stat(&self.ai), stat(&self.anim), stat(&self.scene), stat(&self.fx), stat(&self.ui), self.rss_max, self.crowds())
    }
}
#[cfg(test)]
mod t { use super::*; #[test] fn percentiles_and_drops() { let v: Vec<f32> = (1..=100).map(|x| x as f32).collect(); assert_eq!(pct(&v, 0.5), 50.0); assert_eq!(pct(&v, 0.99), 99.0); assert_eq!(pct(&[], 0.5), 0.0); assert_eq!((tail(&v, 0.01), tail(&v, 0.02), tail(&[], 0.01)), (100.0, 99.5, 0.0)); assert_eq!(histogram(&v)[0], 8); assert_eq!(histogram(&v).iter().sum::<u32>(), 100); let mut b = Bench::default(); for f in [16.7, 16.6, 33.3, 50.0] { b.push(f, 1.0, &Timing::default(), None) } assert!(b.json(16.667, "").contains("\"dropped_frames\":3")) } }
