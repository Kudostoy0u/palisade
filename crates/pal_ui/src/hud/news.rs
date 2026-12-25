//! What has just happened: who took out whom, banners, what was earned, and whom one is watching.
use super::*;

impl Ui {
    pub(super) fn feed(&mut self, cx: &mut Cx) {
        let (_, rr) = sides(cx); let mut y = 24.0;
        if let Some(key) = &cx.h.thank_key {
            let label = format!("[{key}]  Thank the Osprey driver");
            let font = T::label(17.0).col(pal::AMBER);
            let w = cx.p.tw(font,&label)+24.0;
            let q = r(rr-w,y,w,28.0);
            cx.p.panel(q,8.0,Cut::Tr,0.90);
            cx.p.textc(font,q.x+12.0,q.cy(),&label);
            y += 33.0;
        }
        for (name,age,mine) in &cx.h.driver_notes {
            let sv = cx.p.alpha;
            cx.p.alpha *= env(*age,4.2);
            let font = T::label(17.0);
            let action = "  thanked the Osprey driver";
            let w = cx.p.tw(font,name)+cx.p.tw(font,action)+24.0;
            let q = r(rr-w,y,w,27.0);
            cx.p.panel(q,8.0,Cut::Tr,0.78);
            let x = q.x + 12.0;
            let nw = cx.p.textc(font.col(if *mine {pal::AMBER} else {pal::TEXT}),x,q.cy(),name);
            cx.p.textc(font.col(pal::DIM),x+nw,q.cy(),action);
            cx.p.alpha = sv;
            y += 31.0;
        }
        for f in cx.h.feed.iter().filter(|f| f.age < 7.0).take(6) { let a = env(f.age, 6.7); if a <= 0.0 { continue } let nt = T::label(17.0); let slide = if self.still { 0.0 } else { 26.0 * (1.0 - ease(f.age / BASE)) }; let icw = if f.item.is_some() { 42.0 } else { 30.0 }; let (kw, vw) = (cx.p.tw(nt, &f.killer), cx.p.tw(nt, &f.victim)); let solo = f.killer.is_empty(); let tag = T::label(15.0).col(pal::CORAL); let tw = if f.down { cx.p.tw(tag, "Down") + 9.0 } else { 0.0 }; let w = 22.0 + vw + tw + icw + if solo { 0.0 } else { kw }; let q = r(rr - w + slide, y, w, 27.0); let sv = cx.p.alpha; cx.p.alpha = sv * a;
            let k = if f.mine { fade(hex(0x4A2433), 0.88) } else { fade(pal::INK, 0.70) }; cx.p.shape(q, Bx { rad: 1.0, cut: 8.0, top: k, bot: k, ..Bx::S }); cx.p.clip_edge(q, 8.0, Cut::Tr, fade(pal::TEXT, 0.5), 1.2); if f.mine { cx.p.rect(r(q.x, q.y, 3.0, q.h), 0.0, pal::CORAL) }
            let mut x = q.x + 11.0; if !solo { x += cx.p.textc(nt.col(if f.mine { pal::AMBER } else { pal::TEXT }), x, q.cy(), &f.killer) } let ic = vec2(x + icw * 0.5, q.cy()); match f.item { Some(i) => { /* two guns may share a name: the picture and its colour tell which it was */ if f.rarity.is_some() { let c = crate::rack::field(&SlotView { item: f.item, rarity: f.rarity, count: 0, is_gun: true }); cx.p.shape(r(x + 4.0, q.y, icw - 8.0, q.h), Bx { top: c, bot: mix(c, pal::DEEP, 0.12), ..Bx::S }) } cx.p.item(i, ic, 34.0, pal::WHITE) } None => cx.p.icon(if solo { Icon::Squall } else { Icon::Elim }, ic, 18.0, if solo { pal::CORAL } else { pal::DIM }) } cx.p.textc(nt.col(if f.mine { pal::TEXT } else { pal::DIM }), x + icw, q.cy(), &f.victim); if f.down { cx.p.textc(tag, x + icw + vw + 9.0, q.cy(), "Down"); } cx.p.alpha = sv; y += 31.0 * a.max(ease(f.age / BASE)).min(ease((7.0 - f.age) / BASE)) }
    }

    /// Watching someone else: whose eyes, and how to move on. Their vitals show in the usual place.
    pub(super) fn spectate(&mut self, cx: &mut Cx) {
        let k = ease(self.an.spec_k); if k < 0.01 { return } let n = self.an.spec.clone(); let ks = self.keys.clone(); let t = T::disp(30.0); let nw = cx.p.tw(t, &n).max(130.0); let kf = key_w(&cx.p, 22.0, &ks.fire); let w = nw + 168.0; let tk = ease(self.an.spec_t / BASE); let ox = if self.still { 0.0 } else { 14.0 * (1.0 - tk) }; let q = r(cx.w * 0.5 - w * 0.5, cx.hh - 86.0 + if self.still { 0.0 } else { 16.0 * (1.0 - k) }, w, 62.0);
        let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 14.0, Cut::Tr, 1.0); cx.p.band(r(q.x, q.y, 4.0, q.h), true, 1.0); cx.p.key(vec2(q.x + 30.0, q.cy()), 22.0, &ks.aim, 0.0); cx.p.icon(Icon::ChevL, vec2(q.x + 53.0, q.cy()), 13.0, pal::DIM); cx.p.key(vec2(q.r() - 18.0 - kf * 0.5, q.cy()), 22.0, &ks.fire, 0.0); cx.p.icon(Icon::ChevR, vec2(q.r() - 29.0 - kf, q.cy()), 13.0, pal::DIM); cx.p.textc(T::ui(CAP).mid().col(pal::DIM), q.cx(), q.y + 15.0, "Watching"); cx.p.textc(t.mid().a(tk), q.cx() + ox, q.y + 39.0, &n); cx.p.alpha = sv;
    }

    pub(super) fn banners(&mut self, cx: &mut Cx) {
        let h = cx.h; let c = cx.w * 0.5; let mut y = 24.0 + cx.s[1]; let mv = if self.still { 0.0 } else { 1.0 }; let st = ease(self.an.storm_k);
        if st > 0.01 { let me = vec2(h.player_pos.x, h.player_pos.z); let v = h.zone.0 - me; let d = (v.length() - h.zone.1).max(0.0); let s = format!("{} m to clear air", d.round() as i32); let (t1, t2) = (T::label(21.0).col(pal::CHALK), T::ui(13.0).col(pal::CHALK)); let w = 46.0 + cx.p.tw(t1, "In the Squall") + 16.0 + cx.p.tw(t2, &s) + 46.0; let q = r(c - w * 0.5, y - 8.0 * (1.0 - st) * mv, w, 38.0); let sv = cx.p.alpha; cx.p.alpha = sv * st; let k = mix(hex(0xE25638), hex(0xF56C4C), self.pulse(h.time, 0.8));
            cx.p.shadow_cut(q, 12.0, 0.4, 11.0, Cut::Tr); cx.p.shape(q, Bx { rad: 1.0, cut: 11.0, top: k, bot: k, ..Bx::S }); cx.p.shape(q.grow(-3.0), Bx { rad: 0.5, cut: 10.0, border: 1.0, top: fade(pal::TEXT, 0.6), bot: fade(pal::TEXT, 0.6), ..Bx::S }); cx.p.icon(Icon::Squall, vec2(q.x + 25.0, q.cy()), 22.0, pal::CHALK); let x = q.x + 44.0; let x = x + cx.p.textc(t1, x, q.cy(), "In the Squall") + 16.0; cx.p.textc(t2, x, q.cy(), &s); cx.p.icon_rot(Icon::Arrow, vec2(q.r() - 23.0, q.cy()), 17.0, v.x.atan2(-v.y) + h.yaw, pal::CHALK); cx.p.alpha = sv; y += 48.0 * st }
        if self.moments { if let Some((a, b, age)) = &h.banner { y += self.news(cx, a, b, *age, y) } } else if let Some((a, b, age)) = &h.banner { let k = env(*age, 3.4); if k > 0.0 { let (t1, t2) = (T::disp(NUM).mid(), T::ui(14.0).mid().col(pal::DIM)); let w = cx.p.tw(t1, a).max(cx.p.tw(t2, b)) + 56.0; let ww = w * (1.0 - 0.35 * (1.0 - k) * mv); let hh = if b.is_empty() { 48.0 } else { 70.0 }; let q = r(c - ww * 0.5, y, ww, hh); let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 15.0, Cut::Tr, 1.0); cx.p.band(r(q.x, q.y, 5.0, hh), true, ease((*age - 0.04) / BASE)); let tk = ease((*age - 0.05) / BASE); let dy = 6.0 * (1.0 - tk) * mv; cx.p.alpha = sv * k * tk; cx.p.set_scissor(Some(q)); cx.p.textc(t1, c, q.y + if b.is_empty() { 25.0 } else { 27.0 } + dy, a); if !b.is_empty() { cx.p.textc(t2, c, q.y + 53.0 + dy, b); } cx.p.set_scissor(None); cx.p.alpha = sv; y += (hh + 10.0) * k } }
        // arriving somewhere: small sign capitals over a datum line, high in the view, 1.8 s, with the chart square on a lot plate
        if self.moments { if let Some((n, age)) = h.location.as_ref().filter(|_| !self.fallen()) { let g = grid_ref(vec2(h.player_pos.x, h.player_pos.z)); let at = (cx.hh * 0.155 + cx.s[1]).max(y + 40.0); self.place_name(cx, n, *age, at, &g) } } else if let Some((n, age)) = &h.location { let k = env(*age, 1.66); if k > 0.0 { let name = n.to_uppercase(); let e = ease(*age / 0.24); let mut t = T::sign(27.0).shade(0.9); let g = grid_ref(vec2(h.player_pos.x, h.player_pos.z)); let pw = cx.p.tw(T::label(20.0 * 0.70), &g) + 20.0 * 0.72 + 10.0; let fit = (cx.w - 160.0) / cx.p.tw(t, &name).max(1.0); if fit < 1.0 { t.size *= fit } let nw = cx.p.tw(t, &name); let hw = (nw + pw) * 0.5; let base = (cx.hh * 0.155 + cx.s[1]).max(y + 26.0); let sv = cx.p.alpha; cx.p.alpha = sv * k; let ty = base - 5.0 * (1.0 - k) * mv; cx.p.plate(c - hw, ty - 9.5, 20.0, 0.0, &g); cx.p.text(t, c - hw + pw, ty, &name); let l = if self.still { hw } else { hw * e }; let ly = base + 9.0; cx.p.rect(r(c - l, ly - 0.6, l * 2.0, 3.2), 0.0, fade(pal::DEEP, 0.5)); cx.p.rect(r(c - l, ly, l * 2.0, 1.8), 0.0, pal::TEXT); for i in 0..9 { let x = c - hw + hw * 0.25 * i as f32; if (x - c).abs() <= l + 0.5 { cx.p.rect(r(x - 0.7, ly, 1.4, if i % 4 == 0 { 8.0 } else { 4.5 }), 0.0, pal::TEXT) } } cx.p.alpha = sv } }
        // a knockout is one short line, well under the body, once the world effect has had its first quarter second
        if self.moments { self.elim_line(cx) } else if let Some((n, age)) = &h.elim_banner { let k = if *age > 0.25 { env(*age - 0.25, 1.75) } else { 0.0 }; if k > 0.0 { let (a, b) = (T::label(21.0).world().col(hex(0xFFC9BA)), T::label(21.0).world()); let w1 = cx.p.tw(a, "Eliminated"); let x = c - (w1 + 8.0 + cx.p.tw(b, n)) * 0.5; let y = cx.hh * 0.5 + 212.0 + 5.0 * (1.0 - k) * mv; let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.textc(a, x, y, "Eliminated"); cx.p.textc(b, x + w1 + 8.0, y, n); cx.p.alpha = sv } }
    }

    /// One quiet line above the vitals: what was just earned. 1.2 s, one at a time.
    pub(super) fn earned(&mut self, cx: &mut Cx) {
        if let Some(done) = &cx.h.log.quest_done { return self.quest_line(cx, done, 26.0 + cx.s[0], cx.hh - 98.0 - cx.s[3]) }
        let Some(e) = &cx.h.earned else { return }; let k = env(e.age, 1.06); if k <= 0.0 || e.text.is_empty() { return } let x = 26.0 + cx.s[0]; let y = cx.hh - 24.0 - cx.s[3] - 62.0 - 26.0 + if self.still { 0.0 } else { 6.0 * (1.0 - k) }; let t = T::label(17.0).world().a(k); cx.p.icon_w(Icon::Flag, vec2(x + 8.0, y), 16.0, fade(pal::AMBER, k)); let x = x + 22.0; let w = if e.marks > 0 { cx.p.textc(t.col(pal::AMBER), x, y, &format!("+{}", e.marks)) + 8.0 } else { 0.0 }; cx.p.textc(t, x + w, y, &e.text);
    }
}
