//! After the deciding hit: place and eliminator over the live world, whom you are watching, and the recap with marks, rank pole and what comes next.
//! State and timing of the match itself come from the app (`HudState::ending`, `log`, `route`); this file only decides when each line shows.
use crate::{draw::*, hud::{pips, pips_w}, icons::Icon, motion::*, *};

/// One line of the count.
const LINE: f32 = 0.18;
/// Before the first line lands.
const LEAD: f32 = 0.30;
/// The rank-up moment; later ones in the same count are shorter.
const RANK_UP: f32 = 1.2;
const RANK_UP_MORE: f32 = 0.75;
/// The buttons stay deaf this long, so a key still being hammered does not start a match.
const DEAF: f32 = 0.35;
const ID_AGAIN: u32 = 700; const ID_WATCH: u32 = 701; const ID_MENU: u32 = 702; const ID_TAB: u32 = 710;
/// Names of players and items get smaller, then end in three dots; they never leave their box.
fn fit(p: &Painter, mut t: T, s: &str, w: f32) -> (T, String) {
    let full = p.tw(t, s); if full <= w { return (t, s.into()) } let k = (w / full).max(0.72); t.size *= k; if p.tw(t, s) <= w { return (t, s.into()) }
    let mut o: String = s.into(); while o.pop().is_some() { let c = format!("{}...", o.trim_end()); if p.tw(t, &c) <= w { return (t, c) } } (t, String::new())
}
pub(crate) fn ordinal(n: u32) -> String { let e = match (n % 10, n % 100) { (_, 11..=13) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" }; format!("{n}{e}") }

/// Where the count stands at one instant.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Count { /// lines that have landed, and seconds since the last one did
    pub lines: usize, pub since: f32, pub marks: u32, /// index into `steps`, and marks inside that rank
    pub step: usize, pub at: f32, /// seconds into the moment in which `steps[step]` was completed
    pub up: Option<f32>, pub done: bool }
/// Lines land one after the other and push the pole up; when a rank fills, everything waits for its moment. A pure function of time.
pub(crate) fn count(l: &LogView, t: f32) -> Count {
    let mut c = Count { at: l.steps.first().map_or(l.have, |s| s.from) as f32, ..Default::default() }; let mut clock = LEAD; let mut ups = 0;
    for line in &l.lines {
        if t < clock { return c } c.lines += 1; c.since = t - clock; c.marks += line.marks; let mut left = line.marks as f32;
        loop {
            let Some(s) = l.steps.get(c.step) else { c.at += left * ((t - clock) / LINE).clamp(0.0, 1.0); break };
            let last = c.step + 1 >= l.steps.len(); let room = (if last { s.to } else { s.need } as f32 - c.at).max(0.0); let go = left.min(room); let k = ((t - clock) / LINE).clamp(0.0, 1.0);
            if last || left < room { c.at += go * k; break }
            if k < 1.0 { c.at += go * k; return c } c.at = s.need as f32; clock += LINE; let hold = if ups == 0 { RANK_UP } else { RANK_UP_MORE }; ups += 1;
            if t < clock + hold { c.up = Some(t - clock); return c } clock += hold; left -= go; c.step += 1; c.at = l.steps.get(c.step).map_or(0.0, |s| s.from as f32); if left <= 0.0 { break }
        }
        clock += LINE;
    }
    c.done = t >= clock; c
}

#[derive(Default)]
pub(crate) struct State { /// seconds added to jump to the end of the count
    skip: bool, tab: u8 }

/// The item on its one flat rarity colour (docs/POLISH.md, "Slot row", 4): nothing round it, nothing over it.
fn tile(cx: &mut Cx, q: R, item: Option<ItemKind>, rarity: Option<Rarity>, on: bool) {
    let Some(k) = item else { cx.p.shape(q, Bx { cut: q.w * 0.14, top: fade(pal::TEXT, 0.16), bot: fade(pal::TEXT, 0.16), ..Bx::S }); return };
    let c = crate::rack::field(&SlotView { item, rarity, ..Default::default() }); cx.p.shape(q, Bx { rad: 1.0, cut: q.w * 0.14, top: c, bot: mix(c, pal::DEEP, 0.10), ..Bx::S }); cx.p.item(k, q.c(), q.w * 0.98, pal::WHITE);
    if on { cx.p.rect(r(q.x, q.b() + 2.0, q.w, 3.0), 0.0, pal::CORAL) }
}

impl Ui {
    /// Over the live match, from the deciding hit until the recap.
    pub(crate) fn ending_live(&mut self, cx: &mut Cx) {
        let Some(e) = &cx.h.ending else { return }; self.en = State::default(); self.place(cx, e.age - 1.0, 0.15); self.culprit(cx, e.age - 1.4); self.watching(cx); self.go_on(cx, e);
    }
    /// The mark with one stake down, and the place on a datum line.
    fn place(&mut self, cx: &mut Cx, t: f32, at: f32) {
        if t <= 0.0 { return } let h = cx.h; let Some(e) = &h.ending else { return }; let sv = cx.p.alpha; let k = ease(t / SLOW); let mv = if self.still { 0.0 } else { 1.0 }; let c = cx.w * 0.5; let y = cx.hh * at + cx.s[1];
        let s = ordinal(h.place.max(1)).to_uppercase(); let tt = T::sign(46.0).shade(0.95); let (mh, tw) = (52.0, cx.p.tw(tt, &s)); let mw = Painter::mark_w(mh); let full = mw + 20.0 + tw; let x = c - full * 0.5; cx.p.alpha = sv * k;
        let rise = std::array::from_fn(|i| if self.still { 1.0 } else { ease((t - 0.05 * i as f32) / 0.18) }); let rail = if self.still { 1.0 } else { ease((t - 0.22) / 0.16) };
        cx.p.mark(x + 1.5, y + 2.0, mh, rise, rail, Some(2), fade(pal::DEEP, 0.55)); cx.p.mark(x, y, mh, rise, rail, Some(2), pal::CORAL); cx.p.text(tt, x + mw + 20.0 + 10.0 * (1.0 - k) * mv, y, &s);
        let l = (full * 0.5 + 16.0) * if self.still { 1.0 } else { ease((t - 0.12) / SLOW) }; cx.p.rect(r(c - l, y + 11.4, l * 2.0, 3.2), 0.0, fade(pal::DEEP, 0.5)); cx.p.rect(r(c - l, y + 12.0, l * 2.0, 2.0), 0.0, pal::TEXT);
        let left = match h.alive { 1 => "One salvager still standing".to_string(), n => format!("{n} of {} still standing", e.players.max(n)) }; cx.p.alpha = sv * ease((t - 0.2) / SLOW); cx.p.textc(T::label(19.0).mid().world(), c, y + 33.0, &left); cx.p.alpha = sv;
    }
    /// Who or what did it: a tag on the left edge, clear of the person it is about.
    fn culprit(&mut self, cx: &mut Cx, t: f32) {
        if t <= 0.0 { return } let h = cx.h; let Some(e) = &h.ending else { return };
        // it leaves when you look at somebody else, or have had time to read it
        let gone = h.spectating.as_ref().is_some_and(|n| !e.by.is_empty() && *n != e.by); let mut k = self.en_tag; step(&mut k, !gone && t < 9.0, SLOW, cx.dt); self.en_tag = k; let k = ease(k); if k < 0.01 { return }
        let mv = if self.still { 0.0 } else { 1.0 }; let sv = cx.p.alpha; cx.p.alpha = sv * k; let rival = e.cause == EndCause::Rival; let (w, hh) = (372.0, if rival { 154.0 } else { 116.0 }); let q = r(30.0 + cx.s[0] - 26.0 * (1.0 - k) * mv, cx.hh * 0.40 - hh * 0.5, w, hh);
        cx.p.panel(q, 18.0, Cut::Tr, 0.92); cx.p.band(r(q.x, q.y, 5.0, q.h), true, if self.still { 1.0 } else { ease((t - 0.05) / 0.16) });
        let sq = r(q.x + 18.0, q.y + 14.0, 88.0, 88.0); let sign = match e.cause { EndCause::Squall => Some(Icon::Squall), EndCause::Fall => Some(Icon::Drop), _ => None };
        // no picture is better than a stand-in for one
        let pic = e.item.is_some() || sign.is_some(); if let Some(i) = sign { cx.p.icon(i, sq.c(), 56.0, pal::CORAL) } else if pic { tile(cx, sq, e.item, e.rarity, false) } let item = e.item.map_or(String::new(), |i| Self::name(h, i));
        let x = if pic { sq.r() + 16.0 } else { q.x + 20.0 }; let room = q.r() - 18.0 - x; let (cap, head, sub) = match e.cause {
            EndCause::Rival => ("Knocked out by", e.by.clone(), item), EndCause::Squall => ("Caught by", "The Squall".into(), "Stay inside the white circle".into()), EndCause::Fall => ("Knocked out by", "A long way down".into(), "Land in water, or on a ramp".into()), EndCause::Own => ("Knocked out by", "Your own blast".into(), item) };
        cx.p.textc(T::ui(CAP).col(pal::DIM), x, q.y + 25.0, cap); let (t1, s1) = fit(&cx.p, T::disp(30.0), &head, room); cx.p.textc(t1, x, q.y + 50.0, &s1);
        let (t2, s2) = fit(&cx.p, T::ui(14.0), &sub, room - pips_w(e.rarity) - 8.0); let iw = cx.p.textc(t2, x, q.y + 78.0, &s2); if e.item.is_some() { pips(&mut cx.p, x + iw + 8.0, q.y + 83.0, e.rarity); }
        if rival {
            cx.p.textc(T::label(17.0).col(pal::DIM), x, q.y + 100.0, &format!("{} m", e.distance.round().max(0.0) as i32)); let n = format!("{}", e.by_kills); cx.p.icon(Icon::Elim, vec2(x + 76.0, q.y + 99.0), 16.0, pal::CORAL); cx.p.textc(T::label(17.0), x + 90.0, q.y + 100.0, &n);
            // what they had left: how close it was
            let y = q.y + 126.0; let half = (w - 18.0 * 2.0 - 12.0) * 0.5; for (i, (v, c, i2)) in [(e.health, pal::HEALTH, Icon::Health), (e.shield, pal::SHIELD, Icon::Shield)].into_iter().enumerate() { let b = r(q.x + 18.0 + i as f32 * (half + 12.0), y - 4.0, half, 8.0); let s = format!("{}", v.ceil().max(0.0) as i32); cx.p.icon(i2, vec2(b.x + 8.0, y), 16.0, c); let bw = half - 22.0 - 34.0; let b = r(b.x + 22.0, b.y, bw, 8.0); cx.p.rect(b, 0.0, fade(pal::TEXT, 0.16)); cx.p.rect(r(b.x, b.y, bw * (v / 100.0).clamp(0.0, 1.0) * if self.still { 1.0 } else { ease((t - 0.15) / SLOW) }, b.h), 0.0, c); cx.p.textc(T::label(17.0).right(), b.r() + 32.0, y, &s); }
        }
        cx.p.alpha = sv;
    }
    /// Whom you are watching: their things, their name, and the keys to move on. Their health is in the usual corner.
    fn watching(&mut self, cx: &mut Cx) {
        let k = ease(self.an.spec_k); if k < 0.01 { return } let h = cx.h; let name = self.an.spec.clone(); let fire = self.keys.fire.clone(); let mv = if self.still { 0.0 } else { 1.0 }; let sv = cx.p.alpha; cx.p.alpha = sv * k; let c = cx.w * 0.5; let base = cx.hh - 24.0 - cx.s[3] + 14.0 * (1.0 - k) * mv; let tk = ease(self.an.spec_t / BASE);
        let (t, name) = fit(&cx.p, T::disp(30.0), &name, 300.0); let w = cx.p.tw(t, &name).max(170.0) + 150.0; let q = r(c - w * 0.5, base - 62.0, w, 62.0); cx.p.panel(q, 14.0, Cut::Tr, 1.0);
        let kf = key_w(&cx.p, 22.0, &fire); cx.p.key(vec2(q.x + 26.0, q.cy()), 22.0, "RMB", 0.0); cx.p.icon(Icon::ChevL, vec2(q.x + 48.0, q.cy()), 13.0, pal::DIM); cx.p.key(vec2(q.r() - 14.0 - kf * 0.5, q.cy()), 22.0, &fire, 0.0); cx.p.icon(Icon::ChevR, vec2(q.r() - 25.0 - kf, q.cy()), 13.0, pal::DIM);
        let kills = h.ending.as_ref().map_or(0, |e| e.watch_kills); let sub = match kills { 0 => "Watching".to_string(), 1 => "Watching, 1 elimination".into(), n => format!("Watching, {n} eliminations") }; cx.p.textc(T::ui(CAP).mid().col(pal::DIM), c, q.y + 15.0, &sub); cx.p.textc(t.mid().a(tk), c + 12.0 * (1.0 - tk) * mv, q.y + 39.0, &name);
        let (s, g) = (46.0, 5.0); let mut x = c - (5.0 * s + 4.0 * g) * 0.5; for (i, v) in h.slots.iter().enumerate() { let on = h.selected as usize == i + 1; let b = r(x, q.y - 8.0 - s - if on { 5.0 } else { 0.0 }, s, s); tile(cx, b, v.item, v.rarity, on); x += s + g } cx.p.alpha = sv;
    }
    /// "One key continues", from the moment it does.
    fn go_on(&mut self, cx: &mut Cx, e: &Ending) {
        if !e.can_continue { return } let k = ease((e.age - 1.2) / SLOW); let key = self.keys.jump.clone(); let t = T::label(22.0); let kw = key_w(&cx.p, 26.0, &key); let w = kw + 12.0 + cx.p.tw(t, "Continue") + 32.0; let q = r(cx.w - 28.0 - cx.s[2] - w, cx.hh - 24.0 - cx.s[3] - 46.0, w, 46.0); let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 12.0, Cut::Tr, 1.0); cx.p.key(vec2(q.x + 16.0 + kw * 0.5, q.cy()), 26.0, &key, 0.0); cx.p.textc(t, q.x + 16.0 + kw + 12.0, q.cy(), "Continue"); cx.p.alpha = sv;
    }

    /// The page after "Continue" or after a win: the match goes on behind it.
    pub(crate) fn recap(&mut self, cx: &mut Cx, won: bool) {
        let h = cx.h; let t = self.screen_t; let o = ease(t / SLOW); let c = count(&h.log, if self.en.skip { 1e6 } else { t });
        // a light tint, ink on the reading side and a breath of coral under it; the world stays visible on the right
        let (ink, z) = (fade(pal::INK, 0.80 * o), fade(pal::INK, 0.10 * o)); cx.p.quad4([vec2(0., 0.), vec2(cx.w * 0.72, 0.), vec2(cx.w * 0.72, cx.hh), vec2(0., cx.hh)], [ink, z, z, ink]); cx.p.quad4([vec2(cx.w * 0.72, 0.), vec2(cx.w, 0.), vec2(cx.w, cx.hh), vec2(cx.w * 0.72, cx.hh)], [z; 4]); cx.p.vgrad(r(0., cx.hh * 0.80, cx.w, cx.hh * 0.20), fade(pal::CORAL_D, 0.0), fade(pal::CORAL_D, 0.20 * o));
        let sv = cx.p.alpha; cx.p.alpha = sv * o; let x = 64.0 + cx.s[0]; let top = 60.0 + cx.s[1]; self.recap_head(cx, x, top, won); let body = r(x, top + 84.0, 430.0f32.min(cx.w * 0.36), cx.hh - top - 84.0 - 136.0);
        match self.en.tab { 1 => self.numbers_page(cx, body), 2 => self.orders_page(cx, body), _ => self.marks(cx, body, &c) } self.rank_pole(cx, r(body.r() + 78.0, top + 40.0, 30.0, cx.hh - top - 40.0 - 172.0), &c); self.recap_keys(cx, x, won, &c); cx.p.alpha = sv;
    }
    fn recap_head(&mut self, cx: &mut Cx, x: f32, y: f32, won: bool) {
        let h = cx.h; let (mh, s) = (44.0, if won { "LAST ONE STANDING".to_string() } else { ordinal(h.place.max(1)).to_uppercase() }); let t = self.screen_t; let rise = [1.0; 4]; cx.p.mark(x + 2.0, y + 40.0, mh, rise, 1.0, (!won).then_some(2), if won { pal::AMBER } else { pal::CORAL }); let tx = x + Painter::mark_w(mh) + 20.0;
        let w = cx.p.text(T::sign(40.0), tx, y + 40.0, &s); if !won { if let Some(e) = &h.ending { cx.p.text(T::label(19.0).col(pal::DIM), tx + w + 14.0, y + 40.0, &format!("of {}", e.players.max(h.place))); } }
        let mut tx = x; for (i, n) in ["Recap", "Numbers", "Commissions"].into_iter().enumerate() { let tt = T::label(19.0); let w = cx.p.tw(tt, n); let q = r(tx - 6.0, y + 52.0, w + 12.0, 30.0); let (hv, ck) = self.hit(cx, ID_TAB + i as u32, q); if ck { self.en.tab = i as u8 } let on = self.en.tab == i as u8; cx.p.textc(tt.col(mix(if on { pal::TEXT } else { pal::DIM }, pal::CHALK, hv)), tx, q.cy(), n); if on { cx.p.rect(r(tx, q.b() - 1.0, w, 2.0), 0.0, pal::CORAL) } tx += w + 26.0 }
    }
    /// What the match paid, line by line.
    fn marks(&mut self, cx: &mut Cx, q: R, c: &Count) {
        let h = cx.h; let n = h.log.lines.len(); if n == 0 { cx.p.wrap(T::ui(15.0).col(pal::DIM), q.x, q.y + 30.0, q.w, 22.0, "Nothing to enter this time. The log opens when you leave the Courier."); return }
        // the sum stands above its lines, so it never moves
        let mv = if self.still { 0.0 } else { 1.0 }; let total = c.marks.saturating_sub(if c.lines > 0 && c.since < LINE && !self.still { ((1.0 - c.since / LINE) * h.log.lines[c.lines - 1].marks as f32) as u32 } else { 0 }); let w = cx.p.text(T::disp(54.0).col(pal::AMBER), q.x, q.y + 54.0, &total.to_string()); cx.p.text(T::label(19.0).col(pal::DIM), q.x + w + 10.0, q.y + 54.0, "marks");
        let y0 = q.y + 74.0; let lh = ((q.b() - y0) / n as f32).min(33.0);
        for (i, l) in h.log.lines.iter().enumerate().take(c.lines) { let k = if i + 1 == c.lines && !self.still { ease(c.since / BASE) } else { 1.0 }; let y = y0 + lh * (i as f32 + 0.5); let a = cx.p.alpha; cx.p.alpha = a * k; cx.p.rect(r(q.x, y + lh * 0.5 - 0.5, q.w * k, 1.0), 0.0, fade(pal::TEXT, 0.16)); let (tt, s) = fit(&cx.p, T::label((lh * 0.58).min(19.0)), &l.text, q.w - 76.0); cx.p.textc(tt, q.x + 14.0 * (1.0 - k) * mv, y, &s); cx.p.textc(T::label((lh * 0.62).min(20.0)).right().col(pal::AMBER), q.r(), y, &format!("+{}", l.marks)); cx.p.alpha = a }
    }
    fn rows<'s>(cx: &mut Cx, q: R, rows: impl Iterator<Item = (&'s str, String)>) { let mut y = q.y + 34.0; for (a, b) in rows { if y > q.b() { break } let (t, s) = fit(&cx.p, T::ui(15.0).col(pal::DIM), a, q.w * 0.6); cx.p.textc(t, q.x, y, &s); cx.p.textc(T::label(20.0).right(), q.r(), y, &b); cx.p.rect(r(q.x, y + 15.5, q.w, 1.0), 0.0, fade(pal::TEXT, 0.16)); y += 33.0 } }
    fn numbers_page(&mut self, cx: &mut Cx, q: R) {
        let h = cx.h; let me = [("Eliminations", h.kills.to_string()), ("Damage dealt", format!("{}", h.damage_dealt.round().max(0.0) as i64)), ("Shots that hit", format!("{}%", (h.accuracy.clamp(0.0, 1.0) * 100.0).round() as i32)), ("Time on the island", crate::hud::clock(h.survived))]; Self::rows(cx, q, me.into_iter().chain(h.log.stats.iter().map(|(a, b)| (a.as_str(), b.clone()))))
    }
    fn orders_page(&mut self, cx: &mut Cx, q: R) {
        let h = cx.h; let mut y = q.y + 26.0; for (i, c) in h.log.commissions.iter().enumerate() { let need = c.need.max(1); let done = c.have >= need; let (t, s) = fit(&cx.p, T::label(20.0), &c.text, q.w - 90.0); cx.p.textc(t, q.x, y, &s); cx.p.textc(T::label(19.0).right().col(if done { pal::AMBER } else { pal::DIM }), q.r(), y, &if done { "Done".to_string() } else { format!("{} of {need}", c.have) }); if let Some(n) = h.log.notes.get(i) { let (t, s) = fit(&cx.p, T::ui(13.0).col(pal::DIM), n, q.w); cx.p.textc(t, q.x, y + 22.0, &s); } let b = r(q.x, y + 36.0, q.w, 6.0); cx.p.rect(b, 0.0, fade(pal::TEXT, 0.16)); cx.p.rect(r(b.x, b.y, b.w * (c.have as f32 / need as f32).min(1.0), b.h), 0.0, if done { pal::AMBER } else { pal::CORAL }); y += 84.0 }
    }
    /// The rank as a ranging pole. It fills from the ground; a full pole locks, its plate is stamped and light runs up it.
    fn rank_pole(&mut self, cx: &mut Cx, q: R, c: &Count) {
        let h = cx.h; let steps = &h.log.steps; let s = steps.get(c.step); let need = s.map_or(h.log.need, |s| s.need).max(1) as f32; let f = (c.at / need).clamp(0.0, 1.0); let a = cx.p.alpha; const BANDS: usize = 15; let q = r(q.x, q.y, q.w, q.h.max(60.0)); let bh = q.h / BANDS as f32;
        cx.p.shadow(q, 14.0, 0.4); cx.p.rect(q.grow(2.5), 0.0, fade(pal::DEEP, 0.92)); let level = q.b() - q.h * f;
        for i in 0..BANDS { let (y1, y0) = (q.b() - i as f32 * bh, q.b() - (i + 1) as f32 * bh); let col = match i % 5 { 0..=2 => pal::CORAL, 3 => pal::TEXT, _ => hex(0x33466B) }; cx.p.rect(r(q.x, y0, q.w, bh), 0.0, fade(col, 0.16)); let y = y0.max(level); if y < y1 { cx.p.rect(r(q.x, y, q.w, y1 - y), 0.0, col); cx.p.rect(r(q.x, y, q.w * 0.22, y1 - y), 0.0, fade(pal::CHALK, 0.18)); cx.p.rect(r(q.r() - q.w * 0.26, y, q.w * 0.26, y1 - y), 0.0, fade(pal::DEEP, 0.22)) } }
        // the staff man's target slides with the level
        let x = q.r() + 9.0; cx.p.rect(r(q.x - 6.0, level - 1.5, q.w + 12.0, 3.0), 0.0, pal::CHALK); cx.p.poly(&[vec2(x, level), vec2(x + 11.0, level - 7.0), vec2(x + 11.0, level + 7.0)], pal::CHALK); let w = cx.p.textc(T::disp(28.0).world(), x + 20.0, level.min(q.b() - 14.0).max(q.y + 44.0), &format!("{}", c.at.round() as i32)); cx.p.textc(T::ui(14.0).col(pal::DIM).world(), x + 27.0 + w, level.min(q.b() - 14.0).max(q.y + 44.0) + 3.0, &format!("of {}", need as i32));
        let rank = s.map_or_else(|| h.log.rank.clone(), |s| format!("Rank {}, {}", s.rank, s.title)); let up = c.up;
        cx.p.textc(T::label(22.0).world(), q.x - 4.0, q.b() + 26.0, &rank);
        if let Some(t) = up {
            // stamp: the plate comes down on the head of the pole and stays
            let k = ease(t / 0.12); let z = if self.still { 1.0 } else { 1.0 + 0.5 * (1.0 - k) }; let next = s.map_or(0, |s| s.rank + 1); let hp = 44.0 * z; cx.p.alpha = a * k; let pw = cx.p.plate(q.cx(), q.y - 30.0, hp, 0.5, &format!("RANK {next}")); cx.p.alpha = a;
            let sweep = ((t - 0.12) / 0.5).clamp(0.0, 1.0); if !self.still && sweep > 0.0 && sweep < 1.0 { let y = q.b() - (q.h + 90.0) * sweep; let g = fade(pal::CHALK, 0.75); let z = fade(pal::CHALK, 0.0); let (a0, b0) = (y.max(q.y).min(q.b()), (y + 90.0).max(q.y).min(q.b())); if b0 > a0 { cx.p.vgrad(r(q.x, a0, q.w, b0 - a0), g, z) } } let _ = pw;
            if let Some(u) = s.filter(|s| !s.unlock.is_empty()).map(|s| s.unlock.clone()) { cx.p.alpha = a * ease((t - 0.25) / SLOW); cx.p.textc(T::ui(14.0).col(pal::DIM).world(), q.cx() + 92.0, q.y - 41.0, "Unlocked"); cx.p.textc(T::label(24.0).world(), q.cx() + 92.0, q.y - 19.0, &u); cx.p.alpha = a }
        } else if !h.log.next_rank.is_empty() { let to = (need - c.at).round().max(0.0) as i32; let (n, tx) = (c.step == 0, q.r() + 24.0); let next = if n { h.log.next_rank.clone() } else { h.log.finishes.iter().find(|f| s.is_some_and(|s| f.rank == s.rank + 1)).map_or(String::new(), |f| f.name.clone()) }; if !next.is_empty() { cx.p.textc(T::label(20.0).world(), tx, q.y - 6.0, &next); cx.p.textc(T::ui(14.0).col(pal::DIM).world(), tx, q.y + 15.0, &format!("in {to} marks")); } }
    }
    fn recap_keys(&mut self, cx: &mut Cx, x: f32, won: bool, c: &Count) {
        let y = cx.hh - 40.0 - 64.0 - cx.s[3]; let q = r(x, y, 280.0, 64.0); self.primary = ID_AGAIN; if self.focus == 0 { self.focus = ID_AGAIN } let deaf = self.screen_t < DEAF;
        if self.big_button(cx, ID_AGAIN, q, "DROP AGAIN", true) && !deaf { if won && !c.done && !self.en.skip { self.en.skip = true } else { cx.act.push(UiAction::Play) } }
        let mut bx = q.r() + 14.0; if !won { if self.big_button(cx, ID_WATCH, r(bx, y + 8.0, 196.0, 48.0), "Keep watching", false) && !deaf { cx.act.push(UiAction::Back) } bx += 210.0 } if self.big_button(cx, ID_MENU, r(bx, y + 8.0, 150.0, 48.0), "Main menu", false) && !deaf { cx.act.push(UiAction::QuitToMenu) }
    }
    fn big_button(&mut self, cx: &mut Cx, id: u32, q: R, label: &str, primary: bool) -> bool {
        let (hv, ck) = self.hit(cx, id, q); let q = q.mv(0.0, 1.5 * self.pressed(id)); let cut = q.h * 0.26;
        if primary { cx.p.shadow_cut(q, 14.0, 0.36, cut, Cut::Tr); let c = mix(pal::CORAL, hex(0xFF8467), hv); cx.p.shape(q, Bx { rad: 1.5, cut, top: c, bot: mix(c, pal::CORAL_D, 0.35), ..Bx::S }); cx.p.shape(q.grow(-3.0), Bx { rad: 1.0, cut: cut * 0.94, border: 1.2, top: fade(pal::CHALK, 0.6), bot: fade(pal::CHALK, 0.6), ..Bx::S }); cx.p.textc(T::sign(27.0).mid().col(pal::CHALK), q.cx(), q.cy(), label); }
        else { cx.p.panel(q, cut, Cut::Tr, 1.0); if hv > 0.01 { cx.p.shape(q, Bx { rad: 1.5, cut, top: fade(pal::TEXT, 0.14 * hv), bot: fade(pal::TEXT, 0.14 * hv), ..Bx::S }) } cx.p.textc(T::label(21.0).mid(), q.cx(), q.cy(), label); } ck
    }
}

#[cfg(test)]
mod tests { use super::*;
    fn log(have: u32, lines: &[u32], steps: &[(u32, u32, u32)]) -> LogView { LogView { have, lines: lines.iter().map(|m| Earned { text: "x".into(), marks: *m, age: 0.0 }).collect(), steps: steps.iter().enumerate().map(|(i, s)| RankStep { rank: 1 + i as u32, from: s.0, to: s.1, need: s.2, ..Default::default() }).collect(), ..Default::default() } }
    #[test] fn ordinals() { for (n, s) in [(1, "1st"), (2, "2nd"), (3, "3rd"), (4, "4th"), (11, "11th"), (12, "12th"), (13, "13th"), (21, "21st"), (42, "42nd"), (111, "111th")] { assert_eq!(ordinal(n), s) } }
    #[test] fn the_count_ends_where_the_log_says() {
        for l in [log(40, &[100, 60, 20], &[(40, 220, 900)]), log(40, &[100, 60, 20], &[(40, 120, 120), (0, 100, 850)]), log(0, &[100, 2000, 5], &[(0, 120, 120), (0, 850, 850), (0, 900, 900), (0, 235, 950)]), log(0, &[], &[]), log(10, &[120], &[(0, 120, 120), (0, 0, 850)])] {
            let e = count(&l, 1e6); assert!(e.done && e.up.is_none() && e.lines == l.lines.len()); assert_eq!(e.marks, l.lines.iter().map(|x| x.marks).sum::<u32>()); if let Some(s) = l.steps.last() { assert_eq!((e.step, e.at.round() as u32), (l.steps.len() - 1, s.to)) }
            // never runs backwards, every rank gets its moment
            let mut p = (0usize, -1.0f32); let mut seen = std::collections::HashSet::new(); for i in 0..2400 { let c = count(&l, i as f32 / 120.0); assert!((c.step, c.at) >= p || c.step > p.0, "{c:?} after {p:?}"); p = (c.step, c.at); if c.up.is_some() { seen.insert(c.step); } } assert_eq!(seen.len(), l.steps.len().saturating_sub(1)); assert!(count(&l, 20.0).done)
        }
    }
}
