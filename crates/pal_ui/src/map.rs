//! Minimap, full chart and everything drawn on them.
use crate::{draw::*, hud::{clock, grid_ref, sides, squall_moving}, icons::Icon, motion::*, *};
use crate::team::team_on_tape;
use crate::rose::{bearing, bearing_line, heading, on_tape, reading};
use std::f32::consts::{PI, TAU};

/// World (x,z) <-> screen mapping for a map view.
#[derive(Clone, Copy)]
struct View { c: Vec2, /// screen centre
    o: Vec2, /// design units per metre
    k: f32, rot: f32 }
impl View {
    fn to(&self, w: Vec2) -> Vec2 { let v = (w - self.c) * self.k; let (s, c) = self.rot.sin_cos(); self.o + vec2(v.x * c - v.y * s, v.x * s + v.y * c) }
    fn from(&self, p: Vec2) -> Vec2 { let v = (p - self.o) / self.k; let (s, c) = self.rot.sin_cos(); self.c + vec2(v.x * c + v.y * s, -v.x * s + v.y * c) }
}
const EDGE: f32 = WORLD_HALF;
const COL: f32 = 272.0;

impl Ui {
    fn overlays(&mut self, cx: &mut Cx, v: View, reach: f32, sz: f32) {
        let h = cx.h; let me = vec2(h.player_pos.x, h.player_pos.z); let segs = |rad: f32| (36.0 + rad * 0.34).clamp(48.0, 170.0) as usize;
        // outside the circle: slate weather, its edge a coral line
        let (zc, zr) = h.zone; if zr > 0.0 && zr < EDGE * 3.0 { let (c, rad) = (v.to(zc), zr * v.k); let far = (c - v.o).length() + reach * 2.0 + 20.0; if far > rad { let w = far - rad; cx.p.arc(c, rad + w * 0.5, w, 0., TAU, segs(rad), |_| fade(hex(0x2C344C), 0.56)); } cx.p.arc(c, rad, 5.0 * sz, 0., TAU, segs(rad), |_| fade(pal::DEEP, 0.35)); cx.p.arc(c, rad, 2.8 * sz, 0., TAU, segs(rad), |_| pal::CORAL) }
        if let Some((middle, radius)) = h.sandbox.next_ring { crate::second_ring::draw(&mut cx.p, v.to(middle), radius * v.k, sz) }
        if let Some((nc, nr)) = h.next_zone { let (c, rad) = (v.to(nc), nr * v.k); cx.p.arc(c, rad, 4.4 * sz, 0., TAU, segs(rad), |_| fade(pal::DEEP, 0.45)); cx.p.arc(c, rad, 2.2 * sz, 0., TAU, segs(rad), |_| pal::CHALK); let d = nc - me; let l = d.length(); if l > nr && nr > 0.0 { let (a, b) = (v.to(me), v.to(nc - d / l * nr)); self.dash(cx, a, b, 4.0 * sz, fade(pal::DEEP, 0.4)); self.dash(cx, a, b, 2.2 * sz, pal::CHALK) } }
        if let Some((a, b, t)) = h.transport { let (pa, pb) = (v.to(a), v.to(b)); cx.p.line(pa, pb, 5.4 * sz, fade(pal::DEEP, 0.45)); cx.p.line(pa, pb, 2.6 * sz, pal::AMBER); let p = pa + (pb - pa) * t.clamp(0., 1.); let d = pb - pa; if (p - v.to(me)).length() < 16.0 { return } cx.p.icon_rot(Icon::Courier, p, 28.0 * sz, d.x.atan2(-d.y), pal::DEEP); cx.p.icon_rot(Icon::Courier, p, 23.0 * sz, d.x.atan2(-d.y), pal::CHALK) }
    }
    fn dash(&mut self, cx: &mut Cx, a: Vec2, b: Vec2, w: f32, c: Col) { let d = b - a; let l = d.length(); if !(l >= 2.0) { return } let d = d / l; let n = ((l / 10.0) as usize).clamp(1, 120); let st = l / n as f32; for i in 0..n { let s = i as f32 * st; cx.p.line(a + d * (s + st * 0.2), a + d * (s + st * 0.75), w, c) } }
    fn arrow(cx: &mut Cx, p: Vec2, s: f32, a: f32) { cx.p.icon_rot(Icon::Arrow, p, s * 1.45, a, pal::DEEP); cx.p.icon_rot(Icon::Arrow, p, s, a, pal::AMBER) }

    pub(crate) fn minimap(&mut self, cx: &mut Cx) {
        let h = cx.h; let q = r(sides(cx).0, 24.0, 208.0, 208.0); let me = vec2(h.player_pos.x, h.player_pos.z); let rng = self.minimap_range * (1.0 + 1.2 * ease(self.an.air_k)); let rot = if self.minimap_rotate { h.yaw } else { 0.0 }; let k = q.w * 0.5 / rng; let v = View { c: me, o: q.c(), k, rot }; let cut = 24.0; let b = Bx { rad: 1.0, cut, ..Bx::S };
        cx.p.shadow_cut(q, 14.0, 0.22, cut, Cut::Tr); cx.p.shape(q, Bx { top: pal::SEA, bot: pal::SEA, ..b }); let uh = rng / (2.0 * EDGE); cx.p.image_rot(UiTex::Map, q, me / (2.0 * EDGE) + 0.5, Vec2::splat(uh), -rot, pal::WHITE, 1.0, cut, Cut::Tr);
        cx.p.set_clip(Some((q, 1.0, cut, Cut::Tr))); self.overlays(cx, v, q.w * 0.75, 0.9);
        let fov = 0.62; let a0 = rot - h.yaw; let cone: Vec<Vec2> = std::iter::once(q.c()).chain((0..=8).map(|i| { let a = a0 - fov + 2.0 * fov * i as f32 / 8.0; q.c() + vec2(a.sin(), -a.cos()) * 66.0 })).collect(); let o = q.c(); for i in 1..9 { let k = |j: usize| 0.50 * (1.0 - ((j as f32 - 5.0) / 4.0).powi(2)); let (a, b) = (fade(pal::CHALK, k(i)), fade(pal::CHALK, k(i + 1))); let z = fade(pal::CHALK, 0.0); cx.p.quad4([o, cone[i], cone[i + 1], o], [a, z, z, b]) }
        for place in &h.supply_marks { crate::supply::draw(&mut cx.p, v.to(*place), crate::supply::ON_MINIMAP) }
        cx.p.set_clip(None);
        let mark = h.marker.map(|m| { let p = v.to(m); let d = p - q.c(); let lim = 92.0; let e = d.x.abs().max(d.y.abs()); if e > lim { q.c() + d * (lim / e) } else { p - vec2(0.0, 8.0) } }); if let Some(p) = mark { cx.p.icon_w(Icon::Pin, p, 21.0, pal::AMBER) }
        if let Some(w) = self.dig(cx) { let p = v.to(w); let d = p - q.c(); let e = d.x.abs().max(d.y.abs()); let far = e > 92.0; let p = if far { q.c() + d * (92.0 / e) } else { p }; cx.p.icon_w(Icon::Dig, p, if far { 13.0 } else { 17.0 }, pal::AMBER) }
        self.team_on_minimap(cx, q.c(), 92.0, |w| v.to(w));
        Self::arrow(cx, q.c(), 19.0, a0);
        if self.minimap_rotate { let n = vec2(rot.sin(), -rot.cos()) * 90.0; cx.p.textc(T::label(15.0).mid().col(pal::CORAL).world(), q.cx() + n.x, q.cy() + n.y, "N"); } if self.key_hints { cx.p.textc(T::label(13.0).track(0.0).right().world(), q.r() - 7.0, q.b() - 12.0, &self.keys.map); }
        // bearing tape along the lower edge
        let tp = r(q.x, q.b(), q.w, 24.0); cx.p.rect(tp, 0.0, fade(hex(0x18233F), 0.86)); cx.p.set_scissor(Some(tp)); let ppr = tp.w / (PI * 0.62); let hd = heading(h.yaw); let at = |a: f32| tp.cx() + on_tape(a, hd, ppr);
        for i in 0..72 { let a = i as f32 * TAU / 72.0; let x = at(a); if x < tp.x - 12.0 || x > tp.r() + 12.0 { continue } let e = ease((tp.w * 0.5 - (x - tp.cx()).abs()) / 26.0); if i % 9 == 0 { let n = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][i / 9]; cx.p.textc(T::label(if n.len() == 1 { 17.0 } else { 13.5 }).mid().col(if i == 0 { hex(0xFF8A6C) } else { pal::TEXT }).a(e), x, tp.cy() + 0.5, n); } else { let l = if i % 3 == 0 { 8.0 } else { 4.5 }; cx.p.rect(r(x - 0.6, tp.b() - l - 1.0, 1.2, l), 0.0, fade(pal::TEXT, 0.62 * e)) } }
        team_on_tape(cx, tp, at);
        let dot = |cx: &mut Cx, w: Vec2, ic: Icon, c: Col| { let d = w - me; if d.length() > 4.0 { let x = at(bearing(me, w)).clamp(tp.x + 8.0, tp.r() - 8.0); cx.p.icon_w(ic, vec2(x, tp.y + 8.0), 14.0, c) } }; if let Some((c, rr)) = h.next_zone { if (c - me).length() > rr { dot(cx, c, Icon::Safe, pal::CHALK) } } if let Some(m) = h.marker { dot(cx, m, Icon::Pin, pal::AMBER) } if let Some(w) = self.dig(cx) { dot(cx, w, Icon::Dig, pal::AMBER) } cx.p.set_scissor(None); cx.p.poly(&[vec2(tp.cx() - 6.0, tp.y - 3.0), vec2(tp.cx() + 6.0, tp.y - 3.0), vec2(tp.cx(), tp.y + 4.5)], pal::CORAL);
        // one strip: who is left, how many are mine, and the weather
        let y = tp.b() + 4.0; let (hh, g) = (31.0, 4.0); let w3 = 84.0; let w1 = 60.0; let w2 = q.w - w3 - w1 - 2.0 * g; let mv = ease(self.an.squall_k); let urgent = mv > 0.5 || h.storm_secs < 10.0; let pu = if urgent { self.pulse(h.time, 1.0) } else { 0.0 }; let kp = if self.still { 0.0 } else { 1.0 - ease(self.an.kills_t / 0.25) };
        let b1 = r(q.x, y, w1, hh); cx.p.chip(b1, 0.0, 1.0 - ease(self.an.alive_t / 0.9)); cx.p.icon(Icon::Alive, vec2(b1.x + 15.0, b1.cy()), 19.0, pal::TEXT); self.an.alive.draw(&mut cx.p, T::disp(25.0).right(), b1.r() - 9.0, b1.cy() + 0.5);
        let b2 = r(b1.r() + g, y, w2, hh); cx.p.chip(b2, kp, 0.0); cx.p.icon(Icon::Elim, vec2(b2.x + 15.0, b2.cy()), 20.0 + 5.0 * kp, hex(0xFF8A6C)); self.an.kills.draw(&mut cx.p, T::disp(25.0).right(), b2.r() - 9.0, b2.cy() + 0.5);
        let b3 = r(b2.r() + g, y, w3, hh); cx.p.chip(b3, 0.0, mv * (0.55 + 0.45 * pu)); cx.p.icon_rot(Icon::Squall, vec2(b3.x + 15.0, b3.cy()), 21.0, if self.still { 0.0 } else { mv * h.time * 1.6 }, mix(hex(0xFF8A6C), pal::CHALK, mv)); cx.p.textc(T::disp(25.0).right(), b3.r() - 8.0, b3.cy() + 0.5, &clock(h.storm_secs)); if !h.storm_label.is_empty() { cx.p.textc(T::label(15.0).right().world(), q.r(), b3.b() + 13.0, &h.storm_label); }
    }

    /// Where the chart is shown: everything beside the column of notes. On very wide windows a list of places takes the right side.
    fn map_rect(cx: &Cx) -> (R, bool) { let wide = cx.w - COL - cx.hh > 330.0; (r(COL, 0.0, cx.w - COL - if wide { 280.0 } else { 0.0 }, cx.hh), wide) }
    pub(crate) fn open_map(&mut self, _h: &HudState) { self.map_z = 1.0; self.map_zt = 1.0; self.map_c = Vec2::ZERO; self.map_cur = None }
    fn map_fit(q: R) -> f32 { (q.w.min(q.h) - 28.0).max(60.0) / (2.0 * EDGE) }
    /// Arrow keys move a cursor over the chart, accept drops the pin there.
    pub(crate) fn map_key(&mut self, n: Nav, act: &mut Vec<UiAction>) {
        let c = self.map_cur.unwrap_or(self.map_me); let st = 26.0 / self.map_kk.max(1e-3); let d = match n { Nav::Up => vec2(0., -st), Nav::Down => vec2(0., st), Nav::Left => vec2(-st, 0.), Nav::Right => vec2(st, 0.), Nav::Accept => { act.push(UiAction::Click); act.push(UiAction::SetMarker(c)); self.map_cur = Some(c); return } _ => return }; let c = (c + d).clamp(Vec2::splat(-EDGE), Vec2::splat(EDGE)); self.map_cur = Some(c);
        // keep the cursor in view when zoomed in
        let half = self.map_half * 0.8; let o = c - self.map_c; self.map_c += o - o.clamp(-half, half);
    }
    pub(crate) fn full_map(&mut self, cx: &mut Cx) {
        let h = cx.h; let (q, wide) = Self::map_rect(cx); let me = vec2(h.player_pos.x, h.player_pos.z); let sv = cx.p.alpha; let k = self.open; cx.p.alpha = sv * if self.ghost { 1.0 } else { k }; let slide = if self.still { 0.0 } else { (1.0 - k) * 22.0 }; let fit = Self::map_fit(q); cx.p.rect(r(-2.0, -2.0, cx.w + 4.0, cx.hh + 4.0), 0.0, pal::SEA);
        // buttons first so they win the pointer
        let bs = 44.0; let bb = |i: f32| r(q.r() - 20.0 - bs, q.b() - 20.0 - bs - i * (bs + 8.0), bs, bs); let mut st = [0.0; 3]; let can = [self.map_zt > 1.001, self.map_zt < 7.99, true];
        for i in 0..3u32 { let (hv, ck) = self.hit(cx, 300 + i, bb(i as f32)); st[i as usize] = hv; if ck { match i { 0 => self.map_zt /= 1.6, 1 => { if self.map_zt < 1.01 { self.map_c = self.map_cur.unwrap_or(me) } self.map_zt *= 1.6 } _ => { self.map_zt = self.map_zt.max(2.5); self.map_c = me } } } } let over_btn = (0..3).any(|i| bb(i as f32).grow(4.0).has(self.ptr.p));
        let v0 = View { c: self.map_c, o: q.c(), k: fit * self.map_z, rot: 0.0 }; let inside = q.has(self.ptr.p) && !over_btn && !self.ghost; if self.wheel != 0.0 && inside { self.map_zt *= 1.18f32.powf(self.wheel.clamp(-6.0, 6.0)) } self.map_zt = self.map_zt.clamp(1.0, 8.0); let anchor = if inside && self.wheel != 0.0 { Some((self.ptr.p, v0.from(self.ptr.p))) } else { None };
        self.map_z += (self.map_zt - self.map_z) * (1.0 - (-cx.dt * 18.0).exp()); if anchor.is_some() || self.still { self.map_z = self.map_zt } let mut v = View { k: fit * self.map_z, ..v0 }; if let Some((p, w)) = anchor { self.map_c += w - v.from(p); v.c = self.map_c }
        if self.ptr.press && inside && self.held == 0 { self.map_drag = Some((self.ptr.p, 0.0)) } if let Some((last, mv)) = self.map_drag { let d = self.ptr.p - last; let mv = mv + d.length(); if mv > 5.0 && self.map_z > 1.001 { self.map_c -= d / v.k } self.map_drag = Some((self.ptr.p, mv)); if self.ptr.release { self.map_drag = None; if mv <= 5.0 && inside { let w = v.from(self.ptr.p); if w.abs().max_element() <= EDGE { cx.act.push(UiAction::Click); cx.act.push(UiAction::SetMarker(w)) } } } }
        let (ex, ey) = ((EDGE - q.w * 0.5 / v.k).max(0.0), (EDGE - q.h * 0.5 / v.k).max(0.0)); self.map_c = self.map_c.clamp(vec2(-ex, -ey), vec2(ex, ey)); v.c = self.map_c; self.map_me = me; self.map_kk = v.k; self.map_half = vec2(q.w, q.h) * 0.5 / v.k; v.o.y += slide;
        cx.p.set_scissor(Some(r(COL - 2.0, 0.0, cx.w - COL + 2.0, cx.hh))); let (a, b) = (v.to(Vec2::splat(-EDGE)), v.to(Vec2::splat(EDGE))); cx.p.image(UiTex::Map, r(a.x, a.y, b.x - a.x, b.y - a.y), [0., 0., 1., 1.], pal::WHITE);
        // soundings: depth figures carry on past the edge of the sheet
        let full = r(COL, 0.0, cx.w - COL, cx.hh); let cell = 74.0; let (nx, ny) = ((full.w / cell) as i32 + 1, (full.h / cell) as i32 + 1); for j in 0..ny { for i in 0..nx { let n = ((i * 7919 + j * 104729) as u32).wrapping_mul(2654435761); let p = vec2(full.x + (i as f32 + 0.2 + (n >> 8 & 63) as f32 / 105.0) * cell, (j as f32 + 0.2 + (n >> 16 & 63) as f32 / 105.0) * cell); if p.x > a.x - 16.0 && p.x < b.x + 16.0 { continue } cx.p.textc(T::ui(12.0).mid().col(hex(0x9CC4E8)).a(0.42), p.x, p.y, &format!("{}", 12 + n % 47)); } }
        for i in 0..=8 { let t = -EDGE + i as f32 * EDGE * 0.25; let p = v.to(vec2(t, t)); let c = fade(pal::CHALK, if i % 8 == 0 { 0.55 } else { 0.17 }); if p.x > q.x && p.x < full.r() { cx.p.line(vec2(p.x, a.y.max(0.0)), vec2(p.x, b.y.min(cx.hh)), if i % 8 == 0 { 1.6 } else { 1.0 }, c) } if p.y > 0.0 && p.y < cx.hh { cx.p.line(vec2(a.x.max(q.x), p.y), vec2(b.x.min(full.r()), p.y), if i % 8 == 0 { 1.6 } else { 1.0 }, c) } }
        self.overlays(cx, v, full.w.max(full.h), 1.25);
        let pois = std::mem::take(&mut self.pois); for (n, w, named) in &pois { let s = v.to(*w); if !q.has(s) || (!named && self.map_z < 2.2) { continue } if *named { let n = n.to_uppercase(); let t = T::sign(14.5 + 2.0 * (self.map_z - 1.0).min(2.0)).mid().shade(1.0); let hw = cx.p.tw(t, &n) * 0.5; let x = s.x.clamp(q.x + hw + 28.0, (q.r() - hw - 8.0).max(q.x + hw + 29.0)); cx.p.text(t, x, s.y + 5.0, &n); } else { cx.p.textc(T::ui(12.0).mid().world(), s.x, s.y, n); } }
        for place in &h.supply_marks { crate::supply::draw(&mut cx.p, v.to(*place), crate::supply::ON_CHART) }
        if let Some(w) = self.dig(cx) { let p = v.to(w); cx.p.disc(p, 6.0, 0.0, 12.0, fade(pal::DEEP, 0.5)); cx.p.icon_w(Icon::Dig, p, 27.0, pal::AMBER); cx.p.textc(T::label(14.0).mid().world(), p.x, p.y + 23.0, "Buried cache") ;}
        if let Some(m) = h.marker { bearing_line(&mut cx.p, v.to(me), v.to(m), &reading(me, m)); }
        self.team_on_chart(cx, |w| v.to(w));
        if let Some(m) = h.marker { let p = v.to(m); cx.p.disc(p, 7.0, 2.4, 0.0, pal::AMBER); cx.p.icon_w(Icon::Pin, p - vec2(0.0, 16.0), 36.0, pal::AMBER) } let p = v.to(me); cx.p.disc(p, 19.0, 0.0, 14.0, fade(pal::AMBER, 0.26 + 0.16 * self.pulse(h.time, 0.5))); Self::arrow(cx, p, 28.0, -h.yaw);
        // where the pointer or the key cursor is
        let cur = self.map_cur.or_else(|| inside.then(|| v.from(self.ptr.p)).filter(|w| w.abs().max_element() <= EDGE)); if let Some(w) = self.map_cur { let c = v.to(w); let s = 13.0; for (wd, k) in [(5.0, fade(pal::DEEP, 0.7)), (2.4, pal::CORAL)] { cx.p.strip(&[c + vec2(-s, -s), c + vec2(s * 0.4, -s), c + vec2(s, -s * 0.4), c + vec2(s, s), c + vec2(-s, s)], wd, true, |_| k) } cx.p.circle(c, 2.4, pal::CORAL) }
        for i in 0..8 { let t = -EDGE + (i as f32 + 0.5) * EDGE * 0.25; let p = v.to(vec2(t, t)); if p.x > q.x + 26.0 && p.x < q.r() - 16.0 { cx.p.textc(T::label(16.0).mid().world(), p.x, a.y.max(0.0) + 15.0, &((b'A' + i as u8) as char).to_string()); } if p.y > 26.0 && p.y < cx.hh - 12.0 { cx.p.textc(T::label(16.0).mid().world(), a.x.max(q.x) + 14.0, p.y, &format!("{}", i + 1)); } } self.rose(cx, q); cx.p.set_scissor(None);
        for (i, ic) in [Icon::Minus, Icon::Plus, Icon::Target].into_iter().enumerate() { let b = bb(i as f32).mv(0.0, 1.5 * self.pressed(300 + i as u32)); let e = if can[i] { 1.0 } else { 0.4 }; cx.p.chip(b, 0.0, 0.0); if st[i] > 0.01 && can[i] { cx.p.shape(b, Bx { rad: 0.5, cut: 9.0, top: fade(hex(0xF9684A), st[i]), bot: fade(hex(0xD04A2F), st[i]), ..Bx::S }) } cx.p.icon(ic, b.c(), 21.0, fade(pal::TEXT, e)) }
        // notes beside the chart
        let col = r(-2.0, -2.0, COL + 2.0, cx.hh + 4.0); cx.p.hgrad(r(COL, 0.0, 26.0, cx.hh), fade(pal::DEEP, 0.40), fade(pal::DEEP, 0.0)); cx.p.vgrad(col, hex(0x1B2745), hex(0x101830)); cx.p.rect(r(COL - 1.6, 0.0, 1.6, cx.hh), 0.0, fade(hex(0xF6EEDC), 0.8)); let x = 30.0 + cx.s[0]; let cw = COL - x - 26.0; let mut y = 34.0 + cx.s[1]; let dx = -slide;
        let mut tt = T::sign(27.0); let tw = cx.p.tw(tt, "THE SHOALS"); if tw > cw { tt.size *= cw / tw } cx.p.text(tt, x + dx, y + 18.0, "THE SHOALS"); y += 32.0; cx.p.band(r(x, y, cw, 4.0), false, k); cx.p.textc(T::ui(13.5).col(pal::DIM), x, y + 18.0, "North is up"); y += 44.0;
        let b = r(x, y, cw, 60.0); let mv = ease(self.an.squall_k); cx.p.chip(b, 0.0, mv); cx.p.icon(Icon::Squall, vec2(b.x + 27.0, b.cy()), 34.0, mix(hex(0xFF8A6C), pal::CHALK, mv)); cx.p.textc(T::ui(13.5), b.x + 54.0, b.y + 16.0, &h.storm_label); cx.p.textc(T::disp(32.0), b.x + 54.0, b.y + 39.0, &clock(h.storm_secs)); y += 70.0;
        for (ic, n, l, c) in [(Icon::Alive, h.alive, "Players left", pal::TEXT), (Icon::Elim, h.kills, "Eliminated by you", hex(0xFF8A6C))] { let b = r(x, y, cw, 40.0); cx.p.chip(b, 0.0, 0.0); cx.p.icon(ic, vec2(b.x + 23.0, b.cy()), 23.0, c); cx.p.textc(T::ui(13.5), b.x + 44.0, b.cy(), l); cx.p.textc(T::disp(27.0).right(), b.r() - 12.0, b.cy() + 0.5, &format!("{n}")); y += 47.0 } y += 20.0;
        for (c, dash, l) in [(pal::CORAL, false, if squall_moving(h) { "Squall edge, moving in" } else { "Squall edge" }), (pal::CHALK, false, "Next safe circle"), (pal::CHALK, true, "Distance to it")] { if dash { self.dash(cx, vec2(x + 2.0, y), vec2(x + 38.0, y), 2.6, c) } else { cx.p.arc(vec2(x + 20.0, y + 24.0), 28.0, 2.8, -0.72, 0.72, 14, |_| c) } cx.p.textc(T::ui(13.5), x + 50.0, y + 1.0, l); y += 26.0 }
        if h.sandbox.next_ring.is_some() { crate::second_ring::draw(&mut cx.p, vec2(x + 20.0, y), 9.0, 1.0); cx.p.textc(T::ui(13.5), x + 50.0, y + 1.0, "The circle after that"); y += 26.0 }
        if !h.supply_marks.is_empty() { crate::supply::draw(&mut cx.p, vec2(x + 20.0, y), crate::supply::IN_NOTES); cx.p.textc(T::ui(13.5), x + 50.0, y + 1.0, "Supply crate"); y += 26.0 }
        if let Some((nc, nr)) = h.next_zone { let d = ((nc - me).length() - nr).max(0.0); y += 6.0; cx.p.textc(T::label(18.0).col(if d > 0.0 { pal::AMBER } else { pal::HEALTH }), x, y, &if d > 0.5 { format!("{} m to the safe circle", d.round() as i32) } else { "You are inside the circle".into() }); }
        self.team_notes(cx, x, y + 34.0, cw, cx.hh - 185.0);
        let mut y = cx.hh - 126.0; let ks = self.keys.clone(); let tc = T::ui(13.5); if let Some(w) = cur { let n = format!("{} m from you", (w - me).length().round() as i32); let pw = cx.p.plate(x, y - 34.0, 22.0, 0.0, &grid_ref(w)); cx.p.textc(tc, x + pw + 10.0, y - 34.0, &n); }
        cx.p.icon(Icon::Pin, vec2(x + 10.0, y), 21.0, pal::AMBER); let s = h.marker.map_or("No marker".to_string(), |m| format!("Marker at {}: {}", grid_ref(m), reading(me, m))); cx.p.textc(tc, x + 28.0, y, &s); y += 29.0; let kw = key_w(&cx.p, 20.0, &ks.accept).max(20.0); cx.p.key(vec2(x + kw * 0.5, y), 20.0, &ks.accept, 0.0); cx.p.textc(tc.col(pal::DIM), x + kw + 8.0, y, "Place or remove a marker"); y += 27.0; if ks.accept == "LMB" { cx.p.key(vec2(x + 10.0, y), 20.0, "MMB", 0.0); cx.p.textc(tc.col(pal::DIM), x + 28.0, y, "Scroll to zoom, drag to move"); } else { cx.p.key(vec2(x + 13.0, y), 20.0, "RS", 0.0); cx.p.textc(tc.col(pal::DIM), x + 34.0, y, "Zoom"); } y += 27.0; let kw = key_w(&cx.p, 20.0, &ks.map); cx.p.key(vec2(x + kw * 0.5, y), 20.0, &ks.map, 0.0); cx.p.textc(tc.col(pal::DIM), x + kw.max(20.0) + 8.0, y, "Close map");
        if wide { let x = cx.w - 280.0 + 14.0 - cx.s[2]; let mut v: Vec<&(String, Vec2, bool)> = pois.iter().filter(|p| p.2).collect(); v.sort_by(|a, b| (a.1 - me).length().total_cmp(&(b.1 - me).length())); let n = v.len().min(((cx.hh - 120.0) / 30.0).max(0.0) as usize); let q = r(x, 34.0, 238.0, 52.0 + n as f32 * 30.0); cx.p.panel(q, 16.0, Cut::Tr, 1.1); cx.p.textc(T::label(20.0), q.x + 18.0, q.y + 25.0, "Nearest places"); for (i, p) in v.iter().take(n).enumerate() { let y = q.y + 58.0 + i as f32 * 30.0; cx.p.plate(q.x + 16.0, y, 19.0, 0.0, &grid_ref(p.1)); cx.p.textc(T::ui(14.0), q.x + 56.0, y, &p.0); cx.p.textc(T::label(17.0).right().col(pal::DIM), q.r() - 14.0, y, &format!("{} m", (p.1 - me).length().round() as i32)); } }
        self.pois = pois; cx.p.alpha = sv;
    }
}
