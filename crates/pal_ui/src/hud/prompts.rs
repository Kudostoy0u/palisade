//! What the player can do now: the sign on the thing in reach, the short instruction, the key legend, the progress plank.
use super::*;

impl Ui {
    /// One-line key legend above the bottom edge: editing, aboard the Courier, free fall.
    pub(super) fn legend(&mut self, cx: &mut Cx) {
        let k = ease(self.an.legend_k); if k < 0.01 { return } let ks = self.keys.clone(); let kind = self.an.edit.as_ref().map_or("", |e| ["wall", "floor", "ramp", "pyramid"][(e.kind as usize).min(3)]);
        let (title, items): (String, Vec<(&str, &str)>) = match self.an.legend { 1 => (format!("Editing {kind}"), vec![(&ks.fire, "Mark"), (&ks.edit, "Cut"), (&ks.aim, "Reset")]), 2 => ("Aboard the Courier".into(), vec![(&ks.jump, "Jump")]), _ => ("Free fall".into(), vec![(&ks.forward, "Fly forward, look down to dive"), (&ks.jump, "Open glider")]) };
        let (t, l) = (T::label(LAB).col(pal::AMBER), T::ui(CAP + 0.5)); let mut w = cx.p.tw(t, &title) + 34.0; for (k, s) in &items { w += key_w(&cx.p, 20.0, k) + cx.p.tw(l, s) + 26.0 } let y = cx.hh - 152.0 + if self.still { 0.0 } else { 8.0 * (1.0 - k) }; let q = r(cx.w * 0.5 - w * 0.5, y - 18.0, w, 36.0); let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 10.0, Cut::Tr, 1.0);
        let mut x = q.x + 17.0; x += cx.p.textc(t, x, y, &title) + 20.0; for (k, s) in &items { let kw = key_w(&cx.p, 20.0, k); cx.p.key(vec2(x + kw * 0.5, y), 20.0, k, 0.0); x += kw + 7.0; x += cx.p.textc(l, x, y, s) + 19.0 } cx.p.alpha = sv;
    }

    pub(super) fn hint(&mut self, cx: &mut Cx) {
        let k = ease(self.an.hint_k); if k < 0.01 { return } let Some(g) = self.an.hint.clone() else { return }; let t = T::label(LAB).col(if g.bad { hex(0xFFC9BA) } else { pal::TEXT }); let kw = if g.key.is_empty() { 20.0 } else { key_w(&cx.p, 20.0, &g.key) }; let w = kw + 9.0 + cx.p.tw(t, &g.text) + 26.0; /* never over the marks of the scope (BASICS 165) */ let place = if cx.h.scope > 0.3 { crate::scope::below_glass(cx.hh) } else { cx.hh * 0.5 + 68.0 }; let c = vec2(cx.w * 0.5 + self.shake(), place + if self.still { 0.0 } else { 5.0 * (1.0 - k) });
        let q = r(c.x - 14.0, c.y - 16.0, w, 32.0); /* to the right of the player, who stands left of the middle */ let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 9.0, Cut::Tr, 1.0); if g.bad { cx.p.rect(r(q.x, q.y, 3.0, q.h), 0.0, pal::CORAL) } let x = q.x + 13.0; if g.key.is_empty() { cx.p.icon(Icon::Blocked, vec2(x + 9.0, c.y), 18.0, pal::CORAL) } else { cx.p.key(vec2(x + kw * 0.5, c.y), 20.0, &g.key, 0.0); } cx.p.textc(t, x + kw + 9.0, c.y, &g.text); cx.p.alpha = sv;
    }

    /// Sideways refusal shake, 200 ms.
    pub(crate) fn shake(&self) -> f32 { let t = self.an.deny_t; if t < 0.2 && !self.still { (t * 55.0).sin() * 4.0 * (1.0 - t / 0.2) } else { 0.0 } }

    /// Reloading, mending, charging: a plank in four parts that fills left to right.
    /// Reloading, mending, charging: a plank low in the middle, clear of the hands and the gun.
    pub(super) fn progress(&mut self, cx: &mut Cx) {
        let k = ease(self.an.prog_k); if k < 0.01 { return } let Some((label, t)) = self.an.prog.clone() else { return }; let t = t.clamp(0., 1.); let sv = cx.p.alpha; cx.p.alpha = sv * k; let (w, x, y) = (168.0, cx.w * 0.5 - 84.0, progress_y(cx) + if self.still { 0.0 } else { 5.0 * (1.0 - k) }); let done = t >= 1.0; let q = r(x - 12.0, y - 24.0, w + 24.0, 44.0); cx.p.panel(q, 10.0, Cut::Tr, 1.0);
        cx.p.textc(T::label(LAB - 1.0), x, y - 9.0, &label); cx.p.textc(T::ui(CAP).col(pal::DIM).right(), x + w, y - 8.5, &format!("{}%", (t * 100.0) as i32)); let (g, cw) = (3.0, (w - 9.0) / 4.0); for i in 0..4 { let b = r(x + i as f32 * (cw + g), y + 5.0, cw, 7.0); cx.p.rect(b, 0.0, fade(pal::TEXT, 0.16)); let f = (t * 4.0 - i as f32).clamp(0., 1.); if f > 0.0 { cx.p.rect(r(b.x, b.y, b.w * f, b.h), 0.0, if done { pal::CHALK } else { pal::AMBER }) } } cx.p.alpha = sv;
    }

    pub(super) fn prompt(&mut self, cx: &mut Cx) {
        let h = cx.h; let k = ease(self.an.prompt_k); if k < 0.01 { return } let Some(pr) = self.an.prompt.clone() else { return }; let u = cx.p.u; let Some(s) = h.cam.project(pr.pos, h.size) else { return }; let rc = rar_word(pr.rarity); let swap = swaps(&pr);
        // a full bag: say what will be left behind (the held slot, or the last one held when the pick is out)
        let out = if swap { h.slots.get(self.an.last_slot.max(1) as usize - 1).and_then(|v| v.item).map(|i| Self::name(h, i)) } else { None }; let sub = match &out { Some(n) => format!("Bag full, leaves {n}"), None if pr.sub == "Pick up" => String::new(), None => pr.sub.clone() };
        let (tt, st) = (T::label(21.0), T::ui(CAP).col(if swap { pal::AMBER } else { pal::DIM })); let kw = key_w(&cx.p, 28.0, &pr.key); let tx = 14.0 + kw + 13.0; let rn = pr.rarity.filter(|_| pr.item.is_some()).map(rar_name); let rw = rn.map_or(0.0, |n| cx.p.tw(T::ui(CAP), n) + pips_w(pr.rarity) + 14.0); let l2 = rn.is_some() || !sub.is_empty(); let icw = if swap { 18.0 } else { 0.0 };
        let has = pr.item.is_some(); let body = cx.p.tw(tt, &pr.title).max(rw + icw + cx.p.tw(st, &sub)); let w = tx + body + 20.0 + if has { 66.0 } else { 0.0 }; let hh = if l2 { 58.0 } else { 44.0 }; let (lo, hi) = (24.0, (cx.w - w - 24.0).max(24.0));
        let y = (s.y / u - hh - 18.0 + if self.still { 0.0 } else { 7.0 * (1.0 - k) }).clamp(96.0 + cx.s[1], (cx.hh - 230.0 - hh).max(97.0 + cx.s[1])); let mut q = r((s.x / u + 28.0).clamp(lo, hi), y, w, hh); if q.x < cx.w * 0.5 + 50.0 && q.r() > cx.w * 0.5 - 50.0 && q.y < cx.hh * 0.5 + 84.0 && q.b() > cx.hh * 0.5 - 50.0 { q.x = (cx.w * 0.5 + 54.0).min(hi) } /* the player stands left of the middle, and close to the camera at a locker: the card goes to the right of the crosshair instead of over his head */ if q.x < cx.w * 0.50 && q.r() > cx.w * 0.18 && q.b() > cx.hh * 0.42 { q.x = (cx.w * 0.5 + 54.0).min(hi) } let (ml, _) = sides(cx); if q.y < 330.0 && q.x < ml + 220.0 { q.x = (ml + 232.0).min(hi) }
        if ease(self.an.prog_k) > 0.01 && q.x < cx.w * 0.5 + 104.0 && q.r() > cx.w * 0.5 - 104.0 { q.y = q.y.min(progress_y(cx) - 34.0 - q.h) } // the plank of a reload keeps its place, the card moves up
        let sv = cx.p.alpha; cx.p.alpha = sv * k; let a = vec2(s.x / u, s.y / u); if (a - q.c()).length() < 280.0 { let e = vec2(q.x + 16.0, q.b()); let m = vec2(e.x, a.y.max(q.b() + 6.0)); if (m - a).length() > 3.0 { cx.p.strip(&[e, m, a], 1.6, false, |_| fade(pal::TEXT, 0.9)) } cx.p.shape(r(a.x - 3.0, a.y - 3.0, 6.0, 6.0), Bx { cut: 2.0, top: pal::TEXT, bot: pal::TEXT, ..Bx::S }); }
        cx.p.panel(q, 14.0, Cut::Tr, 1.12); if has { let c = crate::rack::field(&SlotView { item: pr.item, rarity: pr.rarity, count: 0, is_gun: false }); cx.p.shape(r(q.r() - q.h, q.y, q.h, q.h), Bx { top: c, bot: mix(c, pal::DEEP, 0.12), cut: 14.0, ..Bx::S }) }
        cx.p.key(vec2(q.x + 15.0 + kw * 0.5, q.cy()), 28.0, &pr.key, if pr.progress > 0.0 { 1.0 } else { 0.0 }); let x = q.x + tx; if !l2 { cx.p.textc(tt, x, q.cy(), &pr.title); } else { cx.p.textc(tt, x, q.y + 20.0, &pr.title); let y = q.y + 41.0; let mut bx = x; if let Some(n) = rn { bx += pips(&mut cx.p, bx, y + 4.5, pr.rarity) + 4.0; bx += cx.p.textc(T::ui(CAP).col(rc), bx, y, n) + 10.0 } if swap { cx.p.icon(Icon::Bag, vec2(bx + 6.0, y - 0.5), 14.0, pal::AMBER); bx += icw } cx.p.textc(st, bx, y, &sub); }
        if let Some(i) = pr.item { cx.p.item_in(i, vec2(q.r() - q.h * 0.5, q.cy()), q.h, 1.0, pal::WHITE) }
        if pr.progress > 0.0 { let b = r(q.x, q.b() + 4.0, q.w, 6.0); cx.p.rect(b.grow(1.0), 0.0, fade(pal::DEEP, 0.75)); cx.p.rect(r(b.x, b.y, b.w * pr.progress.min(1.0), b.h), 0.0, pal::AMBER) } cx.p.alpha = sv;
    }
}
