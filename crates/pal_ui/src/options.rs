//! Settings pages from `HudState::options`, marks for sounds round the crosshair, and captions. Nothing here knows an option: rows come from the app, wishes go back
//! as `UiAction::Opt`. The sheet stands on the left and leaves the scene clear, so that a change can be seen while it is made. Owner: Settings; UI may restyle.
use crate::{draw::*, ending::fit, icons::Icon, *};

/// Ids of a row: base + 8 * row + part (0 and 1 the control, 2 and 3 empty a key field, 6 the place of its mark, 7 back to default).
/// Choices that could be picked but are not: small text, so at least 4.5:1 even with the brightest scene behind the sheet.
const PALE: Col = [0xF7, 0xF0, 0xE1, 214];
const ROWS: u32 = 20_000; const PAGES: u32 = 19_900; const BTN: u32 = 19_950; const MEMO: u32 = 19_999; const FIELD: u32 = 19_998;
const ROW: f32 = 45.0; const HEAD: f32 = 42.0; const TALL: f32 = 108.0; const SIDE: f32 = 176.0;
fn tall(o: &OptRow) -> f32 { match o.control { OptControl::Heading => HEAD, OptControl::Levels(..) => TALL, _ => ROW } }
const QUIET: Col = hex(0x233253); const LIT: Col = hex(0x33476F); const CHOSEN: Col = hex(0x46608F);

impl Ui {
    /// Flat button of the pages: quiet, or the one main action of its row in coral.
    pub(crate) fn opt_button(&mut self, cx: &mut Cx, id: u32, q: R, label: &str, main: bool) -> bool {
        let (hv, ck) = self.hit(cx, id, q); let q = q.mv(0.0, if self.still { 0.0 } else { 1.5 * self.pressed(id) }); let c = if main { mix(pal::CORAL, hex(0xFF8468), hv) } else { mix(QUIET, LIT, hv) }; let cut = q.h * 0.24;
        cx.p.shape(q, Bx { cut, top: c, bot: c, ..Bx::S }); if hv > 0.01 { cx.p.rect(r(q.x, q.b(), q.w * hv, 2.0), 0.0, if main { pal::CHALK } else { pal::CORAL }) } let (t, s) = fit(&cx.p, T::label((q.h * 0.44).min(19.0)).mid().col(pal::CHALK), label, q.w - 16.0); cx.p.textc(t, q.cx(), q.cy(), &s); ck
    }
    /// A control that makes no click sound of its own.
    fn opt_hit(&mut self, cx: &mut Cx, id: u32, q: R) -> (f32, bool) { let n = cx.act.len(); let o = self.hit_adj(cx, id, q, true); cx.act.truncate(n); o }

    pub(crate) fn options(&mut self, cx: &mut Cx) {
        let h = cx.h; let v = &h.options; let sv = cx.p.alpha; let e = if self.ghost { 1.0 } else { ease(self.screen_t / SLOW) }; let inert = v.listening.is_some() || v.question.is_some(); let mv = if self.still || self.ghost { 0.0 } else { let t = (self.screen_t / SLOW).min(1.0) - 1.0; -t * t * (2.2 * t + 1.2) }; // one small overshoot
        // the sheet takes the left side; a wide window leaves more of the scene free, a small one is filled
        let w = (cx.w * 0.62).max(790.0).min(880.0).min(cx.w - 32.0); let q = r(20.0 + cx.s[0] - 26.0 * mv, 20.0 + cx.s[1], w, cx.hh - 40.0 - cx.s[1] - cx.s[3]); cx.p.alpha = sv * e; cx.p.panel(q, 26.0, Cut::Tr, 1.12);
        let reveal = if self.still || self.ghost { 1.0 } else { ease(self.screen_t / 0.35) }; self.stroke(cx, vec2(q.x + 28.0, q.y + 74.0), 196.0, 6.0, pal::CORAL, reveal, 3.0, 0.5); display::line(&mut cx.p, display::Style::cream(40.0).wear(0.4).reveal(reveal), q.x + 24.0, q.y + 63.0, "SETTINGS", |_| display::Pose::REST);
        if !v.status.is_empty() { cx.p.textc(T::ui(13.5).right().col(pal::DIM), q.r() - 40.0, q.y + 46.0, &v.status); }
        // Behind a question nothing else answers; afterwards the focus is back where it was.
        self.primary = 0; { let f = self.hot.entry(FIELD).or_insert([0.0; 3]); if v.question.is_some() { if self.focus != 0 && !(BTN + 10..BTN + 20).contains(&self.focus) { f[1] = self.focus as f32; self.focus = 0 } } else if f[1] != 0.0 { if self.focus == 0 || (BTN + 10..BTN + 20).contains(&self.focus) { self.focus = f[1] as u32 } f[1] = 0.0 } }
        let ptr = self.ptr; if inert { self.ptr.p = Vec2::splat(-1e4) }
        let top = q.y + 88.0; let foot = q.b() - 118.0; let sx = q.x + 24.0; self.search_field(cx, r(sx, top, SIDE, 36.0), inert);
        let n = v.pages.len().max(1) as f32; let ph = ((foot + 86.0 - top - 48.0) / n).min(46.0); for (i, name) in v.pages.iter().enumerate() { let b = r(sx, top + 48.0 + i as f32 * ph, SIDE, ph - 6.0); let on = i == v.page && v.search.is_none();
            let (hv, ck) = if inert { (0.0, false) } else { self.hit(cx, PAGES + i as u32, b) }; let c = if on { pal::CHALK } else { fade(mix(QUIET, LIT, hv), if hv > 0.0 { 1.0 } else { 0.62 }) }; cx.p.shape(b, Bx { cut: b.h * 0.24, top: c, bot: c, ..Bx::S });
            let (t, s) = fit(&cx.p, T::label((b.h * 0.46).min(18.0)).col(if on { pal::INK } else { pal::CHALK }), name, b.w - 24.0); cx.p.textc(t, b.x + 14.0, b.cy(), &s); if ck && !on { cx.act.push(UiAction::Opt(OptAction::Page(i as u8))) } }
        let l = r(sx + SIDE + 22.0, top, q.r() - 24.0 - (sx + SIDE + 22.0), foot - top); self.option_rows(cx, l, inert);
        // what the row under the pointer or the focus does; a refusal goes before it
        cx.p.rect(r(l.x, foot + 7.0, l.w, 1.0), 0.0, fade(pal::WHITE, 0.14)); let row = self.help.checked_sub(ROWS).and_then(|k| v.rows.iter().find(|o| o.id as u32 == k / 8 && o.control != OptControl::Heading)); let th = T::ui(14.5);
        let line = |cx: &mut Cx, c: Col, s: &str| { cx.p.wrap(th.col(c), l.x + 12.0, foot + 29.0, l.w - 24.0, 19.0, s); };
        if let Some((id, _)) = v.listening { let what = v.rows.iter().find(|o| o.id == id).map_or("", |o| o.label); line(cx, pal::AMBER, &format!("{what}: press the key or button you want. Esc leaves it as it is.")) } else if let (Some(m), None) = (&v.message, &v.question) { line(cx, pal::AMBER, m) } else if let Some(o) = row { line(cx, pal::DIM, o.help) }
        let by = q.b() - 60.0; let (g, bw) = (10.0, (l.w - 20.0) / 3.0); { let (a, g0) = (cx.p.alpha, self.ghost); if inert { cx.p.alpha = a * 0.35; self.ghost = true } if v.search.is_none() && self.opt_button(cx, BTN + 1, r(l.x, by, bw, 40.0), "Reset page", false) { cx.act.push(UiAction::Opt(OptAction::ResetPage)) } if self.opt_button(cx, BTN + 2, r(l.x + bw + g, by, bw, 40.0), "Reset everything", false) { cx.act.push(UiAction::Opt(OptAction::ResetAll)) } if self.opt_button(cx, BTN, r(l.r() - bw, by, bw, 40.0), "Done", true) { cx.act.push(UiAction::Back) } cx.p.alpha = a; self.ghost = g0 }
        self.ptr = ptr; if v.question.is_some() { self.option_question(cx) } cx.p.alpha = sv;
    }
    /// The option or key field that keys and pads are on: row and field.
    pub fn option_focus(&self) -> Option<(u16, u8)> { let k = self.focus.checked_sub(ROWS).filter(|_| self.foc_vis)?; Some(((k / 8) as u16, (k % 8).min(1) as u8)) }
    fn search_field(&mut self, cx: &mut Cx, q: R, inert: bool) {
        let v = &cx.h.options; let open = v.search.is_some(); let (hv, ck) = if inert { (0.0, false) } else { self.hit(cx, BTN + 3, q) }; if ck && !open { cx.act.push(UiAction::Opt(OptAction::Search(true))) }
        let c = if open { pal::CHALK } else { fade(mix(pal::DEEP, LIT, hv * 0.6), 0.72) }; cx.p.shape(q, Bx { cut: q.h * 0.24, top: c, bot: c, ..Bx::S }); let t = T::ui(15.0);
        if let Some(s) = &v.search { let (tt, s) = fit(&cx.p, t.col(pal::INK), s, q.w - 48.0); let w = cx.p.tw(tt, &s); cx.p.textc(tt, q.x + 12.0, q.cy(), &s); if self.still || cx.h.time.fract() < 0.55 { cx.p.rect(r(q.x + 13.0 + w, q.cy() - 9.0, 1.8, 18.0), 0.0, pal::INK) }
            let x = r(q.r() - 34.0, q.y, 34.0, q.h); let (hv, ck) = if inert { (0.0, false) } else { self.hit(cx, BTN + 4, x) }; cx.p.icon(Icon::Close, x.c(), 14.0, mix(pal::NAVY2, pal::CORAL_D, hv)); if ck { self.focus = BTN + 3; cx.act.push(UiAction::Opt(OptAction::Search(false))) }
        } else { cx.p.textc(t.col(pal::DIM), q.x + 12.0, q.cy(), "Search"); }
    }
    fn option_rows(&mut self, cx: &mut Cx, l: R, inert: bool) {
        let h = cx.h; let v = &h.options; let total: f32 = v.rows.iter().map(tall).sum(); let far = (total - l.h).max(0.0); let key = v.search.as_ref().map_or(v.page as f32, |s| 100.0 + s.chars().count() as f32);
        // scroll now, scroll wanted, page; and how long this page has been open
        let mut m = *self.hot.entry(MEMO).or_insert([0.0, 0.0, key]); let kept = *self.hot.entry(FIELD).or_insert([0.0; 3]); let mut age = kept[0] + cx.dt; let fresh = m[2] != key; if fresh { if key < 100.0 || m[2] < 100.0 { age = 0.0 } m = [0.0, 0.0, key] } self.hot.insert(FIELD, [age, kept[1], 0.0]);
        if self.wheel != 0.0 && !inert && !self.ghost { m[1] -= self.wheel.clamp(-6.0, 6.0) * 40.0; self.foc_vis = false }
        if self.foc_vis { let mut y = 0.0f32; for o in &v.rows { let hh = tall(o); if self.focus >= ROWS && (self.focus - ROWS) / 8 == o.id as u32 { m[1] = m[1].min((y - 50.0).max(0.0)).max(y + hh + 8.0 - l.h) } y += hh } }
        m[1] = m[1].clamp(0.0, far); if self.still || fresh { m[0] = m[1] } else { let to = m[1]; glide(&mut m[0], to, 0.12, cx.dt) } self.hot.insert(MEMO, m);
        if v.rows.is_empty() { let s = if v.search.as_ref().is_some_and(|s| !s.is_empty()) { "Nothing has that name." } else { "Type a word, for example shadows, volume or jump." }; cx.p.textc(T::ui(16.0).col(pal::DIM), l.x + 12.0, l.y + 22.0, s); return }
        let ptr = self.ptr; if !l.has(ptr.p) && self.held == 0 { self.ptr.p = Vec2::splat(-1e4) } let clip = r(l.x - 5.0, l.y - 3.0, l.w + 10.0, l.h + 6.0); cx.p.set_scissor(Some(clip)); let mut y = l.y - m[0]; let sv = cx.p.alpha; let mut nth = 0.0f32;
        for o in &v.rows {
            let head = o.control == OptControl::Heading; let mut q = r(l.x, y, l.w - 12.0, tall(o)); y += q.h; let id = ROWS + o.id as u32 * 8; let c = r(q.r() - 330.0, q.y, 296.0, q.h);
            // Rows out of sight keep their place for the focus, so that arrow keys can walk down to them: the place they will have when the page has stopped moving.
            if q.b() <= l.y || q.y >= l.b() { if !head && !inert && !self.ghost { let one = r(c.x, c.y + 6.0 + m[0] - m[1], c.w, c.h - 12.0); match o.control { OptControl::Keys(_) => { self.foc_new.push((id, r(c.x, one.y, 146.0, one.h), false)); self.foc_new.push((id + 1, r(c.x + 150.0, one.y, 146.0, one.h), false)) } _ => self.foc_new.push((id, one, true)) } } continue }
            let k = if self.still || self.ghost { 1.0 } else { ease((age - (nth * 0.015).min(0.13)) / 0.12) }; nth += 1.0; q.x -= 12.0 * (1.0 - k); let c = c.mv(-12.0 * (1.0 - k), 0.0); cx.p.alpha = sv * k;
            if head { cx.p.text(T::label(18.0).col(pal::AMBER), q.x + 12.0, q.b() - 12.0, o.label); continue }
            if inert { self.ptr.p = Vec2::splat(-1e4) } let n = self.foc_new.len(); self.option_row(cx, o, id, q, c, inert); for f in &mut self.foc_new[n..] { f.1.y += m[0] - m[1] }
        }
        cx.p.alpha = sv; cx.p.set_scissor(None); self.ptr = ptr;
        if far > 1.0 { let k = l.h / total; cx.p.rect(r(l.r() - 4.0, l.y, 4.0, l.h), 2.0, fade(pal::WHITE, 0.08)); cx.p.rect(r(l.r() - 4.0, l.y + m[0] * k, 4.0, l.h * k), 2.0, fade(pal::WHITE, 0.38)) }
    }
    fn option_row(&mut self, cx: &mut Cx, o: &OptRow, id: u32, q: R, c: R, inert: bool) {
        let ask = |cx: &mut Cx, a: OptAction| cx.act.push(UiAction::Opt(a)); let over = q.has(self.ptr.p); if over { self.help = id } else if self.foc_vis && self.focus >= ROWS && self.focus / 8 == id / 8 { self.help = id } let lit = !inert && self.help / 8 == id / 8 && (self.foc_vis || over);
        if lit { cx.p.rect(r(q.x, q.y + 1.0, q.w, q.h - 2.0), 0.0, fade(pal::WHITE, 0.055)) } if o.changed && !matches!(o.control, OptControl::Levels(..)) { cx.p.rect(r(q.x, q.y + 12.0, 3.0, q.h - 24.0), 0.0, pal::AMBER) }
        let adj = |s: &Self, i: u32| if s.focus == i && s.foc_vis && !inert { s.adj } else { 0 }; let k = r(c.x, c.y + 6.0, c.w, c.h - 12.0);
        if let OptControl::Levels(on, best) = o.control { return self.levels(cx, o, id, q, on, best, inert) }
        let room = c.x - q.x - 22.0; let note = matches!(o.control, OptControl::Keys(_)) && !o.value.is_empty(); let (t, s) = fit(&cx.p, T::ui(15.5), o.label, room); cx.p.textc(t, q.x + 12.0, q.cy() - if note { 8.0 } else { 0.0 }, &s);
        // what is wrong with these buttons stays readable after the question is gone
        if note { let (t, s) = fit(&cx.p, T::ui(12.5).col(pal::AMBER), &o.value, room); cx.p.textc(t, q.x + 12.0, q.cy() + 10.0, &s); }
        match &o.control {
            OptControl::Slider(t) => { let tr = r(k.x + 6.0, k.cy() - 3.0, k.w - 82.0, 6.0); let hv = if inert { 0.0 } else { self.opt_hit(cx, id, k).0 };
                if !inert && self.held == id && (self.ptr.down || self.ptr.press) { let n = ((self.ptr.p.x - tr.x) / tr.w).clamp(0.0, 1.0); if (n - t).abs() > 0.002 { ask(cx, OptAction::Set(o.id, n)) } } let a = adj(self, id); if a != 0 { ask(cx, OptAction::Step(o.id, a as i8)) }
                let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 }; cx.p.rect(tr, 0.0, fade(pal::WHITE, 0.16)); if t > 0.0 { cx.p.rect(r(tr.x, tr.y, tr.w * t, tr.h), 0.0, pal::CHALK) } let x = tr.x + tr.w * t; cx.p.shape(r(x - 6.0 - hv, tr.cy() - 11.0 - hv, 12.0 + 2.0 * hv, 22.0 + 2.0 * hv), Bx { rad: 1.0, cut: 5.0, top: pal::CHALK, bot: pal::CHALK, ..Bx::S });
                cx.p.textc(T::label(18.0).right(), k.r(), k.cy(), &o.value); }
            OptControl::Switch(on) => { if let Some(n) = self.segments(cx, id, k, &["Off", "On"], *on as usize, 0, inert) { if (n == 1) != *on { ask(cx, OptAction::Step(o.id, if n == 1 { 1 } else { -1 })) } } }
            OptControl::Choice(names, at, no) => if let Some(n) = self.segments(cx, id, k, names, *at as usize, *no, inert) { ask(cx, OptAction::Choose(o.id, n as u8)) },
            OptControl::Keys(s) => for (i, name) in s.iter().enumerate() { let b = r(k.x + i as f32 * 150.0, k.y, 146.0, k.h); let me = id + i as u32; let waits = cx.h.options.listening == Some((o.id, i as u8)); let full = !name.is_empty();
                let (hv, ck) = if inert { (0.0, false) } else { self.hit(cx, me, if full { r(b.x, b.y, b.w - 28.0, b.h) } else { b }) }; if let Some(f) = self.foc_new.last_mut().filter(|f| f.0 == me) { f.1 = b } /* one column for the arrows, with or without the cross */ if ck { ask(cx, OptAction::Listen(o.id, i as u8)) }
                let beat = if self.still { 1.0 } else { 0.89 + 0.11 * (cx.h.time * 6.0).cos() }; let c0 = if waits { fade(pal::AMBER, beat) } else { fade(mix(QUIET, LIT, hv), if full || hv > 0.0 { 1.0 } else { 0.55 }) }; cx.p.shape(b, Bx { cut: b.h * 0.24, top: c0, bot: c0, ..Bx::S });
                if waits { cx.p.textc(T::label(16.0).mid().col(pal::INK), b.cx(), b.cy(), "Press a key"); continue }
                if !full { cx.p.textc(T::ui(13.5).mid().col(PALE), b.cx(), b.cy(), "Add"); continue }
                let room = b.w - 34.0; let (t, name) = if key_w(&cx.p, 22.0, name) > room { let (t, s) = fit(&cx.p, T::label(14.5).mid(), name, room); (Some(t), s) } else { (None, name.clone()) }; let mx = b.x + (b.w - 24.0) * 0.5; if let Some(t) = t { cx.p.textc(t, mx, b.cy(), &name); } else { cx.p.key(vec2(mx, b.cy()), 22.0, &name, 0.0); }
                // the pointer can empty a field; keys and pads use "Reset or special" on it
                if !inert && b.has(self.ptr.p) { let x = r(b.r() - 28.0, b.y, 28.0, b.h); let over = x.has(self.ptr.p); cx.p.icon(Icon::Close, x.c(), 12.0, if over { pal::CORAL } else { pal::DIM }); if over && self.ptr.press { cx.act.push(UiAction::Click); ask(cx, OptAction::Clear(o.id, i as u8)) } } }
            _ => {}
        }
        if o.changed && !inert { let b = r(q.r() - 30.0, q.cy() - 14.0, 28.0, 28.0); let (hv, ck) = self.hit(cx, id + 7, b); cx.p.icon(Icon::Reload, b.c(), 15.0, mix(pal::DIM, pal::WHITE, hv)); if ck { self.focus = id; ask(cx, OptAction::Reset(o.id)) } }
    }
    /// Names side by side, the chosen one on chalk. Too many words: one name between arrows. Returns what was asked for.
    fn segments(&mut self, cx: &mut Cx, id: u32, k: R, names: &[&str], at: usize, no: u8, inert: bool) -> Option<usize> {
        if names.is_empty() { return None } let can = |i: usize| i < names.len() && (i > 7 || no >> i & 1 == 0); let (_, ck) = if inert { (0.0, false) } else { self.hit_adj(cx, id, k, true) }; let mouse = ck && k.has(self.ptr.p) && self.fire != id; let a = if self.focus == id && self.foc_vis && !inert { self.adj } else { 0 };
        let next = |d: i32| { let mut i = at as i32 + d; while i >= 0 && (i as usize) < names.len() { if can(i as usize) { return Some(i as usize) } i += d } None }; let mut out = if a != 0 { next(a) } else if ck && !mouse { next(1).or_else(|| (0..names.len()).find(|i| can(*i) && *i != at)) } else { None };
        let mut ts = 15.5; let need = |cx: &Cx, ts: f32| names.iter().map(|n| cx.p.tw(T::label(ts), n)).sum::<f32>(); let pad = 14.0; while need(cx, ts) + pad * names.len() as f32 > k.w && ts > 12.6 { ts -= 0.5 }
        cx.p.shape(k, Bx { cut: k.h * 0.24, top: QUIET, bot: QUIET, ..Bx::S });
        if need(cx, ts) + pad * names.len() as f32 > k.w {
            let (l, rr) = (r(k.x, k.y, 40.0, k.h), r(k.r() - 40.0, k.y, 40.0, k.h)); for (b, i, d) in [(l, Icon::ChevL, -1), (rr, Icon::ChevR, 1)] { let ok = next(d).is_some(); let hot = !inert && b.has(self.ptr.p); cx.p.icon(i, b.c(), 14.0, if !ok { pal::FAINT } else if hot { pal::CHALK } else { pal::DIM }); } if mouse { out = next(if self.ptr.p.x < k.cx() { -1 } else { 1 }) }
            let (t, s) = fit(&cx.p, T::label(15.5).mid().col(pal::CHALK), names.get(at).copied().unwrap_or(""), k.w - 88.0); cx.p.textc(t, k.cx(), k.cy(), &s); return out
        }
        // Equal cells where every word fits, so that rows line up; a row without "Medium" keeps "High" and "Ultra" under those of the others.
        let n = names.len() as f32; let free = (k.w - need(cx, ts)) / n; let cell = k.w / n; let words: Vec<f32> = names.iter().map(|n| cx.p.tw(T::label(ts), n)).collect(); let three = names == ["Low", "High", "Ultra"]; let even = words.iter().all(|w| w + 10.0 <= cell);
        let wide = |i: usize| if three { k.w * if i == 0 { 0.5 } else { 0.25 } } else if even { cell } else { words[i] + free }; let mut x = k.x; let cells: Vec<R> = (0..names.len()).map(|i| { let b = r(x, k.y, wide(i), k.h); x += b.w; b }).collect();
        // The mark glides to the chosen cell and never jumps, except when the page has just opened.
        if let Some(b) = cells.get(at) { let to = b.x - k.x; let m = self.hot.entry(id + 6).or_insert([to, b.w, 0.0]); if self.still || self.ghost { *m = [to, b.w, 0.0] } else { glide(&mut m[0], to, 0.05, cx.dt); glide(&mut m[1], b.w, 0.05, cx.dt) } let g = r(k.x + m[0], k.y, m[1].min(k.w - m[0]), k.h); cx.p.shape(g, Bx { cut: g.h * 0.24, top: CHOSEN, bot: CHOSEN, ..Bx::S }); cx.p.rect(r(g.x, g.b() - 2.5, g.w, 2.5), 0.0, pal::CHALK) }
        for (i, (n, b)) in names.iter().zip(&cells).enumerate() { let hot = !inert && b.has(self.ptr.p); if mouse && hot && i != at && can(i) { out = Some(i) } if i != at && hot && can(i) { cx.p.shape(*b, Bx { cut: b.h * 0.24, top: LIT, bot: LIT, ..Bx::S }) }
            cx.p.textc(T::label(ts).mid().col(if i == at { pal::WHITE } else if can(i) { PALE } else { pal::FAINT }), b.cx(), b.cy(), n); }
        out
    }
    /// The graphics levels as four large fields. Four strokes grow with the level; the one meant for this machine says so.
    fn levels(&mut self, cx: &mut Cx, o: &OptRow, id: u32, q: R, on: Option<u8>, best: u8, inert: bool) {
        let f = r(q.x + 1.0, q.y + 4.0, q.w - 4.0, 66.0); let mut about = on.map(|l| l as usize); let (_, ck) = if inert { (0.0, false) } else { self.hit_adj(cx, id, f, true) }; let mouse = ck && f.has(self.ptr.p) && self.fire != id; let a = if self.focus == id && self.foc_vis && !inert { self.adj } else { 0 }; let g = 8.0; let w = (f.w - 3.0 * g) / 4.0;
        if a != 0 { cx.act.push(UiAction::Opt(OptAction::Step(o.id, a as i8))) } else if ck && !mouse && on != Some(best) { cx.act.push(UiAction::Opt(OptAction::Choose(o.id, best))) }
        for (i, l) in Level::ALL.iter().enumerate() { let b = r(f.x + i as f32 * (w + g), f.y, w, f.h); let me = on == Some(i as u8); let hot = !inert && b.has(self.ptr.p); if hot { about = Some(i) } if mouse && hot && !me { cx.act.push(UiAction::Opt(OptAction::Choose(o.id, i as u8))) }
            let c = if me { pal::CHALK } else if hot { LIT } else { QUIET }; cx.p.shape(b, Bx { cut: 16.0, top: c, bot: c, ..Bx::S }); let ink = if me { pal::INK } else { pal::CHALK }; cx.p.textc(T::label(22.0).col(ink), b.x + 14.0, b.y + 26.0, l.label());
            for s in 0..4 { let hh = 5.0 + s as f32 * 3.5; cx.p.rect(r(b.r() - 46.0 + s as f32 * 7.0, b.y + 35.0 - hh, 4.5, hh), 0.0, if s <= i { ink } else { fade(ink, 0.22) }) }
            let sub = if i == best as usize { "For this Mac" } else if me { "Chosen" } else { "" }; cx.p.textc(T::ui(13.0).col(fade(ink, 0.78)), b.x + 14.0, b.y + 52.0, sub); }
        const ABOUT: [&str; 4] = ["Softest picture, least work: for older or hot Macs and long battery life.", "Same scene, fewer small things and simpler shading.", "The picture this game is made for.", "Finer shadows, more grass and detail. For Macs with a strong graphics chip."];
        let y = f.b() + 18.0; match about { Some(i) => { cx.p.textc(T::ui(14.5).col(pal::DIM), q.x + 12.0, y, ABOUT[i.min(3)]); } None => { let w = cx.p.textc(T::label(17.0).col(pal::AMBER), q.x + 12.0, y, "Custom"); cx.p.textc(T::ui(14.5).col(pal::DIM), q.x + 22.0 + w, y, "Your own mix. Choose a level to go back to it."); } }
    }
    fn option_question(&mut self, cx: &mut Cx) {
        let Some(v) = &cx.h.options.question else { return }; let (w, hh) = (540.0f32.min(cx.w - 40.0), 196.0); let q = r((cx.w - w) * 0.5, (cx.hh - hh) * 0.5, w, hh); cx.p.quad4([vec2(0., 0.), vec2(cx.w, 0.), vec2(cx.w, cx.hh), vec2(0., cx.hh)], [fade(pal::INK, 0.45); 4]); for _ in 0..2 { cx.p.panel(q, 22.0, Cut::Tr, 1.25) } // twice: no rows shine through
        cx.p.textc(T::disp(28.0), q.x + 28.0, q.y + 40.0, &v.title); cx.p.wrap(T::ui(16.0).col(pal::TEXT), q.x + 28.0, q.y + 78.0, q.w - 56.0, 22.0, &v.text);
        if let Some(t) = v.left { cx.p.rect(r(q.x, q.b() - 4.0, q.w * (t / 10.0).clamp(0.0, 1.0), 4.0), 0.0, pal::AMBER) } let n = v.answers.len().max(1) as f32; let bw = ((q.w - 56.0 - 10.0 * (n - 1.0)) / n).min(200.0);
        self.primary = BTN + 10; for (i, a) in v.answers.iter().enumerate() { if self.opt_button(cx, BTN + 10 + i as u32, r(q.x + 28.0 + i as f32 * (bw + 10.0), q.b() - 66.0, bw, 42.0), a, i == 0) { cx.act.push(UiAction::Opt(OptAction::Answer(i as u8))) } }
    }

    /// Where shots, steps, engines and lockers are heard: short arcs outside the damage arcs, wider when louder.
    pub(crate) fn sound_marks(&mut self, cx: &mut Cx) {
        let c = vec2(cx.w, cx.hh) * 0.5; const RAD: f32 = 168.0;
        for m in cx.h.sounds.iter().take(10) { if !m.angle.is_finite() || !(m.strength > 0.02) { continue } let k = m.strength.min(1.0); let col = [pal::CHALK, pal::AMBER, pal::CORAL][m.threat.min(2) as usize]; let w = 0.05 + 0.07 * k;
            let soft = |t: f32| 1.0 - (2.0 * t - 1.0).powi(2); cx.p.arc(c, RAD, 10.0 + 4.0 * k, m.angle - w - 0.02, m.angle + w + 0.02, 10, |t| fade(pal::DEEP, (0.35 + 0.5 * k) * soft(t).sqrt())); cx.p.arc(c, RAD, 3.0 + 4.0 * k, m.angle - w, m.angle + w, 10, |t| fade(col, (0.25 + 0.75 * k) * soft(t).sqrt()));
            if m.level != 0 { let p = c + vec2(m.angle.sin(), -m.angle.cos()) * (RAD + 15.0); let s = -(m.level as f32).signum() * 5.0; cx.p.poly(&[p + vec2(-6.0, -s * 0.6), p + vec2(0.0, s), p + vec2(6.0, -s * 0.6)], fade(col, 0.25 + 0.75 * k)) } }
    }
    /// Newest at the bottom, above the health and the slots. Only one line while the progress bar or a banner needs the middle.
    pub(crate) fn captions(&mut self, cx: &mut Cx) {
        let h = cx.h; let room = if h.progress.is_some() || h.kills > 0 && self.an.kills_t < 3.0 { 1 } else { 4 }; let mut y = cx.hh - 226.0;
        for (s, age) in h.captions.iter().rev().take(room) { let a = ((3.0 - age) / 0.4).clamp(0.0, 1.0) * (age / 0.08 + 0.3).min(1.0); let t = T::ui(16.0).mid(); let w = cx.p.tw(t, s) + 24.0; cx.p.rect(r(cx.w * 0.5 - w * 0.5, y - 12.0, w, 24.0), 4.0, fade(pal::INK, 0.66 * a)); cx.p.textc(t.a(a), cx.w * 0.5, y, s); y -= 27.0 }
    }
}
/// Colour vision: a colour and all its lighter and darker shades move together, as far as the shade is saturated. The bars, the slots and the glow around them are drawn in shades, not in the plain colour.
pub(crate) fn recoloured(c: [u8; 3], table: &[([u8; 3], [u8; 3])]) -> [u8; 3] {
    let hue = |c: [u8; 3]| { let f = c.map(|x| x as f32); let (lo, hi) = (f[0].min(f[1]).min(f[2]), f[0].max(f[1]).max(f[2])); (f.map(|x| (x - lo) / (hi - lo).max(1.0)), hi - lo) }; let (h, sat) = hue(c); if sat < 24.0 {
        // a grey has no hue to go by: the same grey, up to a fifth lighter or darker. Text and panels are much lighter and much darker
        let sum = |c: [u8; 3]| c.iter().map(|x| *x as f32).sum::<f32>().max(1.0); let like = |a: [u8; 3]| { let k = sum(c) / sum(a); if hue(a).1 < 24.0 && (0.8..1.2).contains(&k) && (0..3).all(|i| (c[i] as f32 - a[i] as f32 * k).abs() <= 8.0) { Some(k) } else { None } };
        return table.iter().filter_map(|x| like(x.0).map(|k| (k, x.1))).min_by(|a, b| (a.0 - 1.0).abs().total_cmp(&(b.0 - 1.0).abs())).map_or(c, |(k, b)| b.map(|x| (x as f32 * k).round().min(255.0) as u8)) }
    let off = |a: [u8; 3]| { let (g, s) = hue(a); if s < 24.0 { 9.0 } else { (0..3).map(|i| (g[i] - h[i]).abs()).fold(0.0, f32::max) } };
    let Some((a, b)) = table.iter().min_by(|x, y| off(x.0).total_cmp(&off(y.0))).filter(|x| off(x.0) < if table.len() > 3 { 0.07 } else { 0.22 }) else { return c }; let k = (sat / hue(*a).1).min(1.0); std::array::from_fn(|i| (c[i] as f32 + (b[i] as f32 - a[i] as f32) * k).round().clamp(0.0, 255.0) as u8)
}
#[cfg(test)]
mod recolour_tests { use super::{recoloured, PALE, pal};
    #[test] fn pale_choices_can_be_read_on_a_white_scene() {
        let light = |c: [f32; 3]| { let l = c.map(|x| { let x = x / 255.0; if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) } }); 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2] }; let over = |t: [u8; 4], a: f32, b: [f32; 3]| -> [f32; 3] { std::array::from_fn(|i| t[i] as f32 * a + b[i] * (1.0 - a)) };
        // the sheet (`panel` with 1.12), then a field of `NAVY2` on it
        let sheet = over([0x18, 0x23, 0x3F, 255], 0.896, [255.0; 3]); for ground in [sheet, over(pal::NAVY2, 0.5, sheet)] { let t = over(PALE, PALE[3] as f32 / 255.0, ground); let c = (light(t) + 0.05) / (light(ground) + 0.05); println!("contrast {c:.1}"); assert!(c >= 4.5, "{c}") }
    }
    #[test] fn shades_move_with_their_colour_and_greys_stay() {
        let t = [([0x9B, 0xD3, 0x6A], [0xA4, 0xD1, 0x57]), ([0xFF, 0x6B, 0x4A], [0xBA, 0x34, 0x26]), ([0xB4, 0xBE, 0xC0], [0xA7, 0xA8, 0xAE])];
        for (a, b) in t { assert_eq!(recoloured(a, &t), b) } let dark = recoloured([0x80, 0x36, 0x25], &t); assert!(dark[0] < 0x68 && dark[0] > 0x50, "{dark:?}"); for c in [[0xFB, 0xFA, 0xF4], [0x13, 0x1C, 0x33], [0x24, 0x33, 0x58], [0, 0, 0], [255, 255, 255]] { assert_eq!(recoloured(c, &t), c, "text and panels stay") }
    }
}
