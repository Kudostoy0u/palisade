//! What the island gives away: a buried cache from a torn chart, closed lockers through walls, what the hook reaches, the glider key. Data: `pal_core::sandbox::SandboxHud`. Owner: UI.
use crate::{draw::*, icons::Icon, motion::*, *};
use std::f32::consts::PI;

/// Marks stay clear of the edges and the instruments: sides, top, foot.
const FREE: [f32; 3] = [40.0, 70.0, 190.0];
fn far() -> T { T::disp(23.0).mid().world().shade(0.95) }
#[derive(Default)] pub(crate) struct Finds { glide: f32, hook: f32, on: f32 }

impl Ui {
    /// Where the chart says something is buried, seen on the ground plan.
    pub(crate) fn dig(&self, cx: &Cx) -> Option<Vec2> { cx.h.sandbox.chart.filter(|p| p.is_finite()).map(|p| vec2(p.x, p.z)) }
    fn seen(cx: &Cx, w: Vec3) -> Option<Vec2> { if !w.is_finite() { return None } let s = cx.h.cam.project(w, cx.h.size)?; let s = vec2(s.x, s.y) / cx.p.u; (s.x > FREE[0] && s.x < cx.w - FREE[0] && s.y > FREE[1] && s.y < cx.hh - FREE[2]).then_some(s) }
    pub(crate) fn finds(&mut self, cx: &mut Cx) {
        let h = cx.h; let dt = cx.dt; let still = self.still; let f = &mut self.fi; step(&mut f.glide, h.sandbox.glide, 0.12, dt); step(&mut f.hook, h.sandbox.hook == Some(true), 0.09, dt); step(&mut f.on, h.sandbox.hook.is_some(), 0.12, dt); let (gk, mid) = (ease(f.glide), vec2(cx.w, cx.hh) * 0.5);
        // a mark never covers what is being aimed at: it pales near the middle
        let calm = |s: Vec2| 0.30 + 0.70 * ((s.distance(mid) - 26.0) / 60.0).clamp(0.0, 1.0); let sv = cx.p.alpha;
        for w in h.sandbox.lockers.iter().flatten() { let Some(s) = Self::seen(cx, *w) else { continue }; let d = w.distance(h.player_pos); let e = (33.0 - 0.25 * d).clamp(23.0, 32.0); let p = &mut cx.p; p.alpha = sv * calm(s); p.disc(s, e * 0.42, 0.0, e * 0.55, fade(pal::DEEP, 0.50)); p.icon_w(Icon::Locker, s, e, hex(0x8FF0FF)); p.textc(far(), s.x, s.y + e * 0.5 + 12.0, &format!("{} m", d.round() as i32)); }
        cx.p.alpha = sv;
        if let Some((s, d)) = h.sandbox.chart.and_then(|w| Self::seen(cx, w + vec3(0.0, 1.0, 0.0)).map(|s| (s, w.distance(h.player_pos)))).filter(|x| x.1 > 2.5) { let p = &mut cx.p; p.alpha = sv * calm(s); let q = r(s.x - 15.0, s.y - 15.0, 30.0, 30.0); let ink = fade(hex(0x18233F), 0.92);
            p.shadow_cut(q, 7.0, 0.36, 8.0, Cut::Tr); p.shape(q, Bx { cut: 8.0, top: fade(hex(0x2A3A63), 0.92), bot: ink, ..Bx::S }); p.poly(&[vec2(s.x - 5.0, q.b()), vec2(s.x + 5.0, q.b()), vec2(s.x, q.b() + 7.0)], ink); p.icon_w(Icon::Dig, s, 18.0, pal::AMBER); p.textc(far(), s.x, q.b() + 21.0, &format!("{} m", d.round() as i32)); p.alpha = sv }
        // right of the crosshair: the player flies with spread arms left of the middle and below it
        if gk > 0.01 { let key = self.keys.jump.clone(); let p = &mut cx.p; p.alpha = sv * gk; let t = T::label(16.0).world(); let kw = key_w(p, 22.0, &key); let x = mid.x + 96.0; let y = mid.y + 54.0 + if still { 0.0 } else { 6.0 * (1.0 - gk) }; p.key(vec2(x + kw * 0.5, y), 22.0, &key, 0.0); p.textc(t, x + kw + 9.0, y, "Open glider"); p.alpha = sv }
    }
    /// Four corners round the crosshair while the grappler is in hand: they close on what the hook reaches, and stand open and pale otherwise. `g` = gap of the crosshair.
    pub(crate) fn hook(&self, cx: &mut Cx, c: Vec2, g: f32, al: f32) {
        let on = ease(self.fi.on); if on < 0.01 { return } let k = ease(self.fi.hook); let rad = g + 14.0 + 9.0 * (1.0 - k); let col = mix(fade(pal::TEXT, 0.60), hex(0x8FF0FF), k);
        for (w, q) in [(4.4, fade(pal::DEEP, 0.60 * al * on)), (2.2, fade(col, al * on))] { for i in 0..4 { let m = i as f32 * PI * 0.5 + PI * 0.25; cx.p.arc(c, rad, w, m - 0.30, m + 0.30, 8, |_| q) } }
    }
}
