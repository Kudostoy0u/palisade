//! Frame statistics for `--bench` and headless runs, printed as one JSON line.
use crate::game::Timing;
use crate::gfx::RenderStats;

#[derive(Default)]
pub struct Bench { frame: Vec<f32>, cpu: Vec<f32>, gpu: Vec<f32>, sim: Vec<f32>, ai: Vec<f32>, anim: Vec<f32>, scene: Vec<f32>, fx: Vec<f32>, ui: Vec<f32>, render: Vec<f32>, tris: Vec<f32>, draws: Vec<f32>, scale: Vec<f32>, pub secs: f32, rss_max: f32, n: u32, posed: Vec<f32> }
/// p in 0..1, nearest rank on a copy.
pub fn pct(v: &[f32], p: f32) -> f32 { if v.is_empty() { return 0.0 } let mut s = v.to_vec(); s.sort_by(f32::total_cmp); s[((s.len() as f32 * p).ceil() as usize).clamp(1, s.len()) - 1] }
fn stat(v: &[f32]) -> String { let mean = if v.is_empty() { 0.0 } else { v.iter().sum::<f32>() / v.len() as f32 }; format!("{{\"p50\":{:.3},\"p95\":{:.3},\"p99\":{:.3},\"mean\":{mean:.3},\"max\":{:.3}}}", pct(v, 0.5), pct(v, 0.95), pct(v, 0.99), pct(v, 1.0)) }
impl Bench {
    /// `frame_ms`: interval between presented frames. `cpu_ms`: main-thread work excluding waiting for the display.
    pub fn push(&mut self, frame_ms: f32, cpu_ms: f32, t: &Timing, r: Option<RenderStats>) {
        self.n += 1; self.secs += frame_ms / 1e3; self.frame.push(frame_ms); self.cpu.push(cpu_ms); self.sim.push(t.sim_ms); self.ai.push(t.ai_ms); self.anim.push(t.anim_ms); self.posed.push(t.posed as f32); self.scene.push(t.scene_ms); self.fx.push(t.fx_ms); self.ui.push(t.ui_ms);
        if let Some(r) = r { self.gpu.push(r.gpu_ms); self.render.push(r.cpu_ms); self.tris.push(r.tris as f32); self.draws.push(r.draws as f32); self.scale.push(r.scale) }
        if self.n % 60 == 1 { self.rss_max = self.rss_max.max(crate::threads::rss_mb()) }
    }
    pub fn len(&self) -> usize { self.frame.len() }
    pub fn is_empty(&self) -> bool { self.frame.is_empty() }
    /// `refresh_ms`: display interval; a frame that took over 1.5 of them missed at least one refresh.
    pub fn json(&self, refresh_ms: f32, extra: &str) -> String {
        let dropped: u32 = self.frame.iter().map(|f| ((f / refresh_ms).round() as i32 - 1).max(0) as u32).sum(); let slow = self.frame.iter().filter(|f| **f > 33.4).count();
        let gpu = if self.gpu.is_empty() { String::new() } else { format!(",\"gpu_ms\":{},\"render_cpu_ms\":{},\"tris\":{},\"draws\":{},\"render_scale\":{}", stat(&self.gpu), stat(&self.render), stat(&self.tris), stat(&self.draws), stat(&self.scale)) };
        format!("{{\"frames\":{},\"seconds\":{:.2},\"frame_ms\":{},\"cpu_ms\":{}{gpu},\"dropped_frames\":{dropped},\"spikes_over_33ms\":{slow},\"refresh_ms\":{refresh_ms:.3},\"actors_posed\":{},\"phase\":{{\"sim_step\":{},\"think\":{},\"animate\":{},\"assemble\":{},\"effects\":{},\"interface\":{}}},\"memory_mb\":{{\"max\":{:.0}}}{extra}}}",
            self.frame.len(), self.secs, stat(&self.frame), stat(&self.cpu), stat(&self.posed), stat(&self.sim), stat(&self.ai), stat(&self.anim), stat(&self.scene), stat(&self.fx), stat(&self.ui), self.rss_max)
    }
}
#[cfg(test)]
mod t { use super::*; #[test] fn percentiles_and_drops() { let v: Vec<f32> = (1..=100).map(|x| x as f32).collect(); assert_eq!(pct(&v, 0.5), 50.0); assert_eq!(pct(&v, 0.99), 99.0); assert_eq!(pct(&[], 0.5), 0.0); let mut b = Bench::default(); for f in [16.7, 16.6, 33.3, 50.0] { b.push(f, 1.0, &Timing::default(), None) } assert!(b.json(16.667, "").contains("\"dropped_frames\":3")) } }
