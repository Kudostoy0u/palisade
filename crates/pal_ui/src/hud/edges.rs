//! The edges of the picture: low health and Squall, the height staff in the air, the performance display.
use super::*;

impl Ui {
    pub(super) fn vignettes(&mut self, cx: &mut Cx) {
        let (w, hh, t) = (cx.w, cx.hh, cx.h.time); self.low_health(cx, self.an.low_k);
        // slate, as in the bible: the Squall is never violet
        if self.an.storm_k > 0.01 { let b = self.pulse(t, 0.33); cx.p.vignette(w, hh, 290.0, fade(hex(0x2C344C), ease(self.an.storm_k) * (0.62 + 0.12 * b))) }
    }

    /// Height above ground on a survey staff that slides past a datum mark.
    pub(super) fn altitude(&mut self, cx: &mut Cx) {
        let k = ease(self.an.air_k); if k < 0.01 { return } let a = cx.h.altitude.unwrap_or(self.an.alt); if !a.is_finite() { return }
        let sv = cx.p.alpha; cx.p.alpha = sv * k; let at = vec2(cx.w * 0.5 + crate::staff::AWAY + if self.still { 0.0 } else { 14.0 * (1.0 - k) }, cx.hh * 0.5);
        crate::staff::Staff { at, side: 1.0, value: a, unit: "m", tone: pal::TEXT, mark: None, quiet: false }.draw(&mut cx.p); cx.p.alpha = sv;
    }

    pub(crate) fn perf(&mut self, cx: &mut Cx) {
        let h = cx.h; if !h.show_perf && h.screen != Screen::Playing { return } let l = sides(cx).0 + 222.0; let more = !h.show_perf && h.settings.fps_detail; let q = if more { r(l, 24.0, 188.0, 84.0) } else if h.show_perf { r(l, 24.0, 176.0, 62.0) } else { r(l, 24.0, 72.0, 26.0) }; cx.p.panel(q, 8.0, Cut::Tr, 1.0); let c = if h.fps >= 57.0 { pal::HEALTH } else if h.fps >= 45.0 { pal::AMBER } else { pal::CORAL };
        let w = cx.p.textc(T::label(20.0).col(c), q.x + 10.0, q.y + 13.0, &format!("{}", h.fps.round() as i32)); cx.p.textc(T::ui(11.0).col(pal::DIM), q.x + 14.0 + w, q.y + 14.0, "fps"); if more { let f = &h.frames; let mut y = q.y + 35.0; cx.p.textc(T::ui(12.0).col(pal::DIM).right(), q.r() - 13.0, q.y + 14.0, &format!("GPU {:.1} ms", h.gpu_ms)); for (a, x, b, z) in [("Average", format!("{:.0}", f.average), "1% low", format!("{:.0}", f.low1)), ("95%", format!("{:.1} ms", f.p95), "99%", format!("{:.1} ms", f.p99))] { for (x0, x1, k, v) in [(q.x + 10.0, q.x + 92.0, a, x), (q.x + 102.0, q.r() - 13.0, b, z)] { cx.p.textc(T::ui(12.0).col(pal::DIM), x0, y, k); cx.p.textc(T::label(14.0).right(), x1, y, &v); } y += 23.0 } return } if !h.show_perf { return }
        cx.p.textc(T::ui(11.0).col(pal::DIM).right(), q.r() - 13.0, q.y + 14.0, &format!("GPU {:.1} ms", h.gpu_ms)); let g = r(q.x + 10.0, q.y + 26.0, q.w - 20.0, 28.0); let bw = g.w / 64.0; for i in 0..64 { let v = self.an.hist.0[(self.an.hist_i + i) % 64]; let k = (v / 33.3).clamp(0.02, 1.0); cx.p.rect(r(g.x + i as f32 * bw, g.b() - g.h * k, bw, g.h * k), 0.0, fade(if v < 17.5 { pal::HEALTH } else if v < 22.0 { pal::AMBER } else { pal::CORAL }, 0.8)) } cx.p.line(vec2(g.x, g.b() - g.h * 0.5), vec2(g.r(), g.b() - g.h * 0.5), 1.0, fade(pal::WHITE, 0.35));
    }
}
