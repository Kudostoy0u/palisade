//! After the deciding hit: place and eliminator over the live world, whom you are watching, and the recap with marks, rank pole and what comes next.
//! State and timing of the match itself come from the app (`HudState::ending`, `log`, `route`); this file only decides when each line shows.
use crate::{draw::*, hud::{pips, pips_w}, icons::Icon, motion::*, *};

/// One line of the count.
const LINE: f32 = 0.18;
/// Before the first line lands.
const LEAD: f32 = 0.30;
/// The rank-up moment: the full pole, a beat of stillness, the plate, light across the picture, the new thing turning. Later ones in one count are shorter.
const RANK_UP: f32 = 2.6;
const RANK_UP_MORE: f32 = 1.3;
/// The stillness before the pole locks.
const STILL: f32 = 0.25;
/// The buttons stay deaf this long, so a key still being hammered does not start a match.
const DEAF: f32 = 0.35;
const ID_AGAIN: u32 = 700; const ID_WATCH: u32 = 701; const ID_MENU: u32 = 702; const ID_WEAR: u32 = 703; const ID_TAB: u32 = 710;
/// Names of players and items get smaller, then end in three dots; they never leave their box.
pub(crate) fn fit(p: &Painter, mut t: T, s: &str, w: f32) -> (T, String) {
    let full = p.tw(t, s); if full <= w { return (t, s.into()) } let k = (w / full).max(0.72); t.size *= k; if p.tw(t, s) <= w { return (t, s.into()) }
    let mut o: String = s.into(); while o.pop().is_some() { let c = format!("{}...", o.trim_end()); if p.tw(t, &c) <= w { return (t, c) } } (t, String::new())
}
pub(crate) fn ordinal(n: u32) -> String { let e = match (n % 10, n % 100) { (_, 11..=13) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" }; format!("{n}{e}") }

/// Out of how many, and that it was without building: "of 50", "of 25 teams, No Build".
pub(crate) fn among(e: &Ending, place: u32) -> String {
    let field = if e.teams > 0 { format!("of {} teams", e.teams.max(place)) } else { format!("of {}", e.players.max(place).max(1)) };
    if e.no_build { field + ", No Build" } else { field }
}
fn played_no_build(h: &HudState) -> bool { h.ending.as_ref().is_some_and(|e| e.no_build) }
/// The headline of a win.
pub(crate) fn title(e: Option<&Ending>) -> &'static str { if e.is_some_and(|e| e.teams > 0) { "LAST TEAM STANDING" } else { "LAST ONE STANDING" } }
/// Worth the gold lettering: the last five, or the last three teams.
pub(crate) fn close(e: &Ending, place: u32) -> bool { place <= if e.teams > 0 { 3 } else { 5 } }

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

/// What the app does for this page: sounds, the thing that turns in 3D, and a wish to wear it. Each beat is reported once.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Beats { pub place: bool, pub tag: bool, /// this line has just landed (0 = first)
    pub line: Option<u32>, /// a pole has just locked (0 = the first in this count)
    pub rank_up: Option<u32>, pub done: bool, pub show: Option<Show>, /// index into `LogView::finishes`
    pub wear: Option<usize> }
/// Draw the finish `LogView::finishes[item]` here, turning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Show { pub item: usize, /// centre, 0..1 from the top left
    pub at: Vec2, /// height as part of the picture's height
    pub size: f32, /// seconds since it appeared
    pub age: f32 }
#[derive(Default)]
pub(crate) struct State { /// jump to the end of the count
    skip: bool, leafed: i32, tab: u8, tab_t: f32, last: f32, seen: Count, ups: u32, placed: bool, tagged: bool, beats: Beats, /// the last thing that was unlocked, and when
    won: Option<(usize, f32)> }

/// The item on its one flat rarity colour (docs/POLISH.md, "Slot row", 4): nothing round it, nothing over it.
fn tile(cx: &mut Cx, q: R, item: Option<ItemKind>, rarity: Option<Rarity>, on: bool) {
    let Some(k) = item else { cx.p.shape(q, Bx { cut: q.w * 0.14, top: fade(pal::TEXT, 0.16), bot: fade(pal::TEXT, 0.16), ..Bx::S }); return };
    let c = crate::rack::field(&SlotView { item, rarity, ..Default::default() }); cx.p.shape(q, Bx { rad: 1.0, cut: q.w * 0.14, top: c, bot: mix(c, pal::DEEP, 0.10), ..Bx::S }); cx.p.item(k, q.c(), q.w * 0.98, pal::WHITE);
    if on { cx.p.rect(r(q.x, q.b() + 2.0, q.w, 3.0), 0.0, pal::CORAL) }
}

impl Ui {
    /// Over the live match, from the deciding hit until the recap.
    pub(crate) fn ending_live(&mut self, cx: &mut Cx) {
        let Some(e) = &cx.h.ending else { return }; let had = (self.en.placed, self.en.tagged); let known = e.age - e.late; let now = (e.mates == 0 && known >= crate::downed::place_after(e), e.age >= 1.4); let mut b = self.en.beats; b.show = None; b.place |= now.0 && !had.0; b.tag |= now.1 && !had.1;
        self.en = State { placed: now.0, tagged: now.1, beats: b, ..Default::default() }; if e.mates > 0 { self.team_plays_on(cx, e, 0.15) } else { self.place(cx, known - crate::downed::place_after(e), 0.15) } self.culprit(cx, e.age - 1.4); self.watching(cx); self.go_on(cx, e);
    }
    /// What the match came to, in one breath: used under the title and at the head of the recap.
    fn sum(h: &HudState) -> String { let s = h.survived.max(0.0) as u32; let out = match h.kills { 0 => "nobody eliminated".to_string(), n => format!("{n} eliminated") }; if s == 0 { out } else if s < 60 { format!("{out}, {s} s survived") } else { format!("{out}, {} min {:02} s survived", s / 60, s % 60) } }
    /// The win over the live picture: the winner stands in the middle, so the words keep to the top quarter. (The lettering is the Presentation lead's: `win_line` takes this place.)
    pub(crate) fn ending_won(&mut self, cx: &mut Cx) {
        let Some(e) = &cx.h.ending else { return }; let t = e.age - 1.3; let had = self.en.placed; let mut b = self.en.beats; b.show = None; b.place |= t >= 0.0 && !had; self.en = State { placed: t >= 0.0, beats: b, ..Default::default() }; /* one headline at a time: the last elimination leaves before the title comes */ if self.moments && t < 0.0 { let sv = cx.p.alpha; cx.p.alpha = sv * (-t / 0.16).min(1.0); self.elim_line(cx); cx.p.alpha = sv } if t <= 0.0 { return } if self.moments { self.win_line(cx, t, cx.h.kills, cx.h.survived); return self.go_on(cx, e) }
        let k = if self.still { 1.0 } else { ease(t / 0.22) }; let sv = cx.p.alpha; let c = cx.w * 0.5; let y = cx.hh * 0.135 + cx.s[1]; let mut tt = T::sign(84.0).shade(0.95); let s = title(Some(e)); let fit = (cx.w - 160.0) / cx.p.tw(tt, s).max(1.0); if fit < 1.0 { tt.size *= fit } tt.size *= 1.0 + 0.5 * (1.0 - k);
        let w = cx.p.tw(tt, s); cx.p.alpha = sv * k; cx.p.text(tt, c - w * 0.5, y, s); let l = w * 0.5 * if self.still { 1.0 } else { ease((t - 0.18) / 0.22) }; cx.p.rect(r(c - l, y + 14.0, l * 2.0, 3.0), 0.0, pal::AMBER);
        let line = format!("1st {}, {}", among(e, 1), Self::sum(cx.h)); cx.p.alpha = sv * ease((t - 0.35) / SLOW); cx.p.textc(T::label(27.0).mid().world(), c, y + 40.0, &line); cx.p.alpha = sv; self.go_on(cx, e);
    }
    /// The mark with one stake down, and the place on a datum line.
    fn place(&mut self, cx: &mut Cx, t: f32, at: f32) {
        if self.moments { return self.place_line(cx, t, at) }
        if t <= 0.0 { return } let h = cx.h; let Some(e) = &h.ending else { return }; let sv = cx.p.alpha; let k = ease(t / SLOW); let mv = if self.still { 0.0 } else { 1.0 }; let c = cx.w * 0.5; let y = cx.hh * at + cx.s[1];
        let s = ordinal(h.place.max(1)).to_uppercase(); let tt = T::sign(46.0).shade(0.95); let (mh, tw) = (52.0, cx.p.tw(tt, &s)); let mw = Painter::mark_w(mh); let full = mw + 20.0 + tw; let x = c - full * 0.5; cx.p.alpha = sv * k; let pw = full.max(230.0) + 52.0; cx.p.panel(r(c - pw * 0.5, y - mh - 16.0, pw, mh + 70.0), 18.0, Cut::Tr, 1.0);
        let rise = std::array::from_fn(|i| if self.still { 1.0 } else { ease((t - 0.05 * i as f32) / 0.18) }); let rail = if self.still { 1.0 } else { ease((t - 0.22) / 0.16) };
        cx.p.mark(x + 1.5, y + 2.0, mh, rise, rail, Some(2), fade(pal::DEEP, 0.55)); cx.p.mark(x, y, mh, rise, rail, Some(2), pal::CORAL); cx.p.text(tt, x + mw + 20.0 + 10.0 * (1.0 - k) * mv, y, &s);
        let l = (pw * 0.5 - 18.0) * if self.still { 1.0 } else { ease((t - 0.12) / SLOW) }; cx.p.rect(r(c - l, y + 12.0, l * 2.0, 2.0), 0.0, pal::TEXT);
        let left = if e.teams > 0 { format!("{} of {} teams left", e.teams_left, e.teams) } else { match h.alive { 1 => "1 player left".to_string(), n => format!("{n} of {} players left", e.players.max(n)) } }; cx.p.alpha = sv * ease((t - 0.2) / SLOW); cx.p.textc(T::label(19.0).mid(), c, y + 33.0, &left); cx.p.alpha = sv;
    }
    /// Who or what did it: a tag on the left edge, clear of the person it is about.
    fn culprit(&mut self, cx: &mut Cx, t: f32) {
        if t <= 0.0 { return } let h = cx.h; let Some(e) = &h.ending else { return };
        // it leaves when you look at somebody else, or have had time to read it
        let gone = h.spectating.as_ref().is_some_and(|n| !e.by.is_empty() && *n != e.by); let mut k = self.en_tag; step(&mut k, !gone && t < if self.moments { 3.6 } else { 5.0 }, SLOW, cx.dt); self.en_tag = k; let k = ease(k); if self.moments { return self.culprit_strip(cx, t, if t < 1.0 && !gone { 0.0 } else { 1.0 - k }) } if k < 0.01 { return }
        let mv = if self.still { 0.0 } else { 1.0 }; let sv = cx.p.alpha; cx.p.alpha = sv * k; let rival = e.cause == EndCause::Rival; let (w, hh) = (372.0, if rival { 126.0 } else { 116.0 }); let q = r(30.0 + cx.s[0] - 26.0 * (1.0 - k) * mv, cx.hh * 0.40 - hh * 0.5, w, hh);
        cx.p.panel(q, 18.0, Cut::Tr, 0.92); cx.p.band(r(q.x, q.y, 5.0, q.h), true, if self.still { 1.0 } else { ease((t - 0.05) / 0.16) });
        let sq = r(q.x + 18.0, q.y + 14.0, 88.0, 88.0); let sign = match e.cause { EndCause::Squall => Some(Icon::Squall), EndCause::Fall => Some(Icon::Drop), _ => None };
        // no picture is better than a stand-in for one
        let pic = e.item.is_some() || sign.is_some(); if let Some(i) = sign { cx.p.icon(i, sq.c(), 56.0, pal::CORAL) } else if pic { tile(cx, sq, e.item, e.rarity, false) } let item = e.item.map_or(String::new(), |i| Self::name(h, i));
        let x = if pic { sq.r() + 16.0 } else { q.x + 20.0 }; let room = q.r() - 18.0 - x; let (cap, head, sub) = match e.cause {
            EndCause::Rival => ("Eliminated by", e.by.clone(), item), EndCause::Squall => ("Caught by", "The Squall".into(), "Stay inside the white circle".into()), EndCause::Fall => ("Eliminated by", "A long way down".into(), "Land in water, or on a ramp".into()), EndCause::Own => ("Eliminated by", "Your own blast".into(), item) };
        cx.p.textc(T::ui(CAP).col(pal::DIM), x, q.y + 25.0, cap); let (t1, s1) = fit(&cx.p, T::disp(30.0), &head, room); cx.p.textc(t1, x, q.y + 50.0, &s1);
        let (t2, s2) = fit(&cx.p, T::ui(14.0), &sub, room - pips_w(e.rarity) - 8.0); let iw = cx.p.textc(t2, x, q.y + 78.0, &s2); if e.item.is_some() { pips(&mut cx.p, x + iw + 8.0, q.y + 83.0, e.rarity); }
        // health in words: the bar in the corner is already theirs
        if rival {
            let left = match (e.health.ceil() as i32, e.shield.ceil() as i32) { (h, s) if s > 0 => format!("{h} health and {s} shield left"), (h, _) => format!("{} health left", h.max(1)) };
            let (t3, s3) = fit(&cx.p, T::ui(14.0).col(pal::DIM), &format!("{} m away, {left}", e.distance.round().max(0.0) as i32), room); cx.p.textc(t3, x, q.y + 102.0, &s3);
        }
        cx.p.alpha = sv;
    }
    /// How much of the foot of the picture is free: whoever did it stands there first, then the health and the bar of the one being watched.
    pub(crate) fn foot(&self, h: &HudState) -> f32 { match &h.ending { Some(e) if !e.won => if e.age < 2.0 { 1.0 - ease(self.an.end_k) } else { 1.0 - ease(self.en_tag) }, _ => 1.0 } }
    /// Whom you are watching: their things, their name, and the keys to move on. Their health is in the usual corner.
    fn watching(&mut self, cx: &mut Cx) {
        let k = ease(self.an.spec_k) * self.foot(cx.h); if k < 0.01 { return } let h = cx.h; let name = self.an.spec.clone(); let (fire, aim) = (self.keys.fire.clone(), self.keys.aim.clone()); let mv = if self.still { 0.0 } else { 1.0 }; let sv = cx.p.alpha; cx.p.alpha = sv * k; let c = cx.w * 0.5; let base = cx.hh - 24.0 - cx.s[3] + 14.0 * (1.0 - k) * mv; let tk = ease(self.an.spec_t / BASE);
        let (t, name) = fit(&cx.p, T::disp(30.0), &name, 300.0); let (ka, kf) = (key_w(&cx.p, 22.0, &aim), key_w(&cx.p, 22.0, &fire)); let w = cx.p.tw(t, &name).max(170.0) + 94.0 + 2.0 * ka.max(kf); let q = r(c - w * 0.5, base - 62.0, w, 62.0); cx.p.panel(q, 14.0, Cut::Tr, 1.0);
        cx.p.key(vec2(q.x + 14.0 + ka * 0.5, q.cy()), 22.0, &aim, 0.0); cx.p.icon(Icon::ChevL, vec2(q.x + 25.0 + ka, q.cy()), 13.0, pal::DIM); cx.p.key(vec2(q.r() - 14.0 - kf * 0.5, q.cy()), 22.0, &fire, 0.0); cx.p.icon(Icon::ChevR, vec2(q.r() - 25.0 - kf, q.cy()), 13.0, pal::DIM);
        let kills = h.ending.as_ref().map_or(0, |e| e.watch_kills); let sub = match kills { 0 => "Watching".to_string(), 1 => "Watching, 1 elimination".into(), n => format!("Watching, {n} eliminations") }; cx.p.textc(T::ui(CAP).mid().col(pal::DIM), c, q.y + 15.0, &sub); cx.p.textc(t.mid().a(tk), c + 12.0 * (1.0 - tk) * mv, q.y + 39.0, &name);
        cx.p.alpha = sv * k; let (s, g) = (46.0, 5.0); let mut x = c - (5.0 * s + 4.0 * g) * 0.5; for (i, v) in h.slots.iter().enumerate() { let on = h.selected as usize == i + 1; let b = r(x, q.y - 8.0 - s - if on { 5.0 } else { 0.0 }, s, s); tile(cx, b, v.item, v.rarity, on); x += s + g } cx.p.alpha = sv;
    }
    /// "One key continues", from the moment it does.
    fn go_on(&mut self, cx: &mut Cx, e: &Ending) {
        if !e.can_continue { return } let k = ease((e.age - e.late - if e.teams > 0 { 1.5 } else { 1.2 }) / SLOW); let key = self.keys.jump.clone(); let t = T::label(22.0); let kw = key_w(&cx.p, 26.0, &key); let w = kw + 12.0 + cx.p.tw(t, "Continue") + 32.0; let q = r(cx.w - 28.0 - cx.s[2] - w, cx.hh - 24.0 - cx.s[3] - 46.0, w, 46.0); let sv = cx.p.alpha; cx.p.alpha = sv * k; cx.p.panel(q, 12.0, Cut::Tr, 1.0); cx.p.key(vec2(q.x + 16.0 + kw * 0.5, q.cy()), 26.0, &key, 0.0); cx.p.textc(t, q.x + 16.0 + kw + 12.0, q.cy(), "Continue"); cx.p.alpha = sv;
    }

    /// What the app has to do for this frame's page. Ask once per frame, after `draw`.
    pub fn take_ending(&mut self) -> Beats { let b = self.en.beats; self.en.beats = Beats::default(); b }
    /// Opens a page of the recap (0 to 3) as a click on its name does: for pictures and scripts.
    /// Leafs through the four parts of the page, as often as the keys for it were pressed since the last picture.
    fn leaf(&mut self, cx: &mut Cx) {
        let leafed = cx.h.ending.as_ref().map_or(0, |e| e.leafed);
        let steps = leafed - std::mem::replace(&mut self.en.leafed, leafed);
        if steps != 0 {
            self.turn_recap((self.en.tab as i32 + steps).rem_euclid(4) as u8);
            cx.act.push(UiAction::Hover);
        }
    }
    pub fn turn_recap(&mut self, page: u8) { self.en.tab = page.min(3); self.en.tab_t = self.screen_t }
    /// The page after "Continue" or after a win: the match goes on behind it.
    pub(crate) fn recap(&mut self, cx: &mut Cx, won: bool) {
        let h = cx.h; let t = self.screen_t; if t < self.en.last { self.en = State::default() } self.en.last = t; let o = ease(t / SLOW); let c = count(&h.log, if self.en.skip { 1e6 } else { t });
        // beats: one report per event, none for what a press jumped over except the full stop
        let was = self.en.seen; if !self.en.skip && c.lines > was.lines { self.en.beats.line = Some(c.lines as u32 - 1) } let locked = |c: &Count| c.up.is_some_and(|t| t >= STILL);
        if locked(&c) && (!locked(&was) || c.step != was.step) { self.en.beats.rank_up = Some(self.en.ups); self.en.ups += 1 } if c.done && !was.done && !h.log.lines.is_empty() { self.en.beats.done = true } self.en.seen = c;
        // the last thing this count has unlocked so far
        let upto = c.step + locked(&c) as usize; if let Some(f) = h.log.steps.iter().take(upto).rev().filter(|s| !s.unlock.is_empty()).find_map(|s| h.log.finishes.iter().position(|f| f.rank == s.rank + 1)) { if self.en.won.map(|w| w.0) != Some(f) { self.en.won = Some((f, t)) } }
        // everything that is read stands on ink that hides what is behind it, up to a leaning edge; right of that the world is untouched
        let (a, b) = (cx.w * 0.555, cx.w * 0.515); let go = if self.still { 0.0 } else { -cx.w * 0.06 * (1.0 - o) }; let (ink, z) = (fade(pal::INK, 0.92 * o), fade(pal::INK, 0.80 * o));
        cx.p.quad4([vec2(0., 0.), vec2(a + go, 0.), vec2(b + go, cx.hh), vec2(0., cx.hh)], [ink, z, z, ink]); let lip = fade(pal::DEEP, 0.40 * o); let none = fade(pal::DEEP, 0.0); cx.p.quad4([vec2(a + go, 0.), vec2(a + go + 46.0, 0.), vec2(b + go + 46.0, cx.hh), vec2(b + go, cx.hh)], [lip, none, none, lip]);
        cx.p.quad4([vec2(a + go - 3.0, 0.), vec2(a + go, 0.), vec2(b + go, cx.hh), vec2(b + go - 3.0, cx.hh)], [fade(pal::CORAL, o); 4]);
        let sv = cx.p.alpha; cx.p.alpha = sv * o; let x = 64.0 + cx.s[0]; let top = 60.0 + cx.s[1]; let gun = (cx.h.selected as usize).checked_sub(1).and_then(|i| cx.h.slots.get(i)).and_then(|s| s.item).filter(|i| i.is_gun()); let feats = won && self.moments; let down = if feats { 48.0 } else { 0.0 }; self.recap_head(cx, x, top, down, won); if feats { self.feats(cx, x, top + 68.0, cx.w * 0.27, gun, self.screen_t) } let body = r(x, top + 136.0 + down, 352.0f32.min(cx.w * 0.28), (cx.hh - top - 272.0 - down).max(60.0));
        match self.en.tab { 1 => self.route_page(cx, body), 2 => self.numbers_page(cx, body), 3 => self.orders_page(cx, body), _ => self.marks(cx, body, &c) } let pole = r(body.r() + 46.0, top + 104.0 + down, 30.0, cx.hh - top - 276.0 - down); self.rank_pole(cx, pole, &c); self.reward(cx, &c); let acted = self.recap_keys(cx, x, won, &c);
        // a press anywhere else finishes the count at once
        if h.mouse_clicked && !acted && t > DEAF && self.hovered == 0 { self.en.skip = true } cx.p.alpha = sv;
    }
    /// The moment itself on the free side of the picture, then what was won, kept small beside the pole.
    fn reward(&mut self, cx: &mut Cx, c: &Count) {
        let h = cx.h; let a = cx.p.alpha; let up = c.up.filter(|t| *t >= STILL).map(|t| t - STILL); let long = if self.en.ups <= 1 { RANK_UP } else { RANK_UP_MORE } - STILL; let mv = !self.still;
        let sx = cx.w * 0.865; /* right of the person, who stands at about 0.64 */ let step = h.log.steps.get(c.step); let new_here = step.is_some_and(|s| !s.unlock.is_empty());
        // how far the thing has gone from the stage to its place beside the pole
        let rest = up.map_or(1.0, |t| if mv { ease((t - (long - 0.35)) / 0.35) } else { 0.0 }); let (stage, small) = (vec2(sx, cx.hh * 0.37), vec2(cx.w - 26.0 - cx.s[2] - cx.w * 0.075, cx.hh - 104.0 - cx.s[3] - cx.hh * 0.075));
        if let Some((item, born)) = self.en.won {
            if up.is_none() || new_here { let k = if up.is_some() { rest } else { 1.0 }; let at = stage.lerp(small, k); self.en.beats.show = Some(Show { item, at: vec2(at.x / cx.w, at.y / cx.hh), size: pal_core::math::lerp(0.30, 0.20, k), age: self.screen_t - born }) }
            if let (None, Some(f)) = (up, h.log.finishes.get(item)) {
                // one strip in the bottom right corner, level with the buttons: a watched fighter who aims fills the middle down to his gun, a team its whole height
                let tt = T::label(22.0); let s = format!("New canvas: {}", f.name); let w = cx.p.tw(tt, &s) + 20.0 + 18.0 + 132.0 + 13.0; let q = r(cx.w - 26.0 - cx.s[2] - w, cx.hh - 40.0 - 64.0 - cx.s[3], w, 64.0);
                cx.p.panel(q, 12.0, Cut::Tr, 1.0); cx.p.textc(tt, q.x + 20.0, q.cy(), &s); if self.big_button(cx, ID_WEAR, r(q.r() - 145.0, q.cy() - 20.0, 132.0, 40.0), if f.worn { "Wearing it" } else { "Wear it" }, false) && !f.worn && self.screen_t > DEAF { self.en.beats.wear = Some(item) }
            }
        }
        let Some(t) = up else { return }; let next = step.map_or(0, |s| s.rank + 1); let out = 1.0 - ease((t - (long - 0.30)) / 0.30);
        // light runs over the world once
        let sw = (t - 0.05) / 0.60; if mv && (0.0..1.0).contains(&sw) { self.gleam(cx, sw) }
        if self.moments { let steps = &h.log.steps; let title = steps.get(c.step + 1).map_or(String::new(), |n| n.title.clone()); let un = self.en.won.filter(|_| new_here).and_then(|w| h.log.finishes.get(w.0)).map_or(String::new(), |f| format!("{} canvas", f.name)); return self.rank_up(cx, t + STILL, long + STILL, next, &title, &un, vec2(cx.w * 0.865, cx.hh * 0.66), cx.w * 0.24) }
        // the plate comes down
        let k = ease(t / 0.12); let z = if mv { 1.0 + 0.6 * (1.0 - k) } else { 1.0 }; let y = if new_here { cx.hh * 0.70 } else { cx.hh * 0.46 }; cx.p.alpha = a * k * out; cx.p.plate(sx, y, 84.0 * z, 0.5, &format!("LEVEL {next}"));
        if let Some(f) = self.en.won.filter(|_| new_here).and_then(|w| h.log.finishes.get(w.0)) { cx.p.alpha = a * ease((t - 0.30) / SLOW) * out; let s = format!("New canvas: {}", f.name); let tt = T::label(27.0).mid(); let w = cx.p.tw(tt, &s) + 44.0; let q = r(sx - w * 0.5, y + 56.0, w, 46.0); cx.p.panel(q, 12.0, Cut::Tr, 1.0); cx.p.textc(tt, q.cx(), q.cy(), &s); } cx.p.alpha = a;
    }
    fn recap_head(&mut self, cx: &mut Cx, x: f32, y: f32, down: f32, won: bool) {
        // at a win the title has no "of 50" behind it, so the mode stands over it
        if won && played_no_build(cx.h) { cx.p.text(T::label(18.0).col(pal::DIM), x, y - 8.0, "No Build"); }
        if self.moments { self.place_head(cx, x, y, won) } else {
        let h = cx.h; let (mh, s) = (62.0, if won { title(h.ending.as_ref()).to_string() } else { ordinal(h.place.max(1)).to_uppercase() }); let rise = [1.0; 4]; cx.p.mark(x + 2.0, y + 56.0, mh, rise, 1.0, (!won).then_some(2), if won { pal::AMBER } else { pal::CORAL }); let tx = x + Painter::mark_w(mh) + 20.0;
        let mut tt = T::sign(if won { 44.0 } else { 58.0 }); if won { tt.size *= ((352.0f32.min(cx.w * 0.28) + 90.0 - (tx - x)) / cx.p.tw(tt, &s).max(1.0)).min(1.0) } let w = cx.p.text(tt, tx, y + 56.0, &s); if !won { if let Some(e) = &h.ending { cx.p.text(T::label(21.0).col(pal::DIM), tx + w + 14.0, y + 56.0, &among(e, h.place));
            let who = match e.cause { EndCause::Rival if e.by.is_empty() => String::new(), EndCause::Rival => { let m = e.distance.round().max(1.0) as i32; match e.item { Some(i) => format!("Eliminated by {}, {}, {m} m away", e.by, Self::name(h, i)), None => format!("Eliminated by {}, {m} m away", e.by) } } EndCause::Squall => "Caught by the Squall".into(), EndCause::Fall => "Fell from too high up".into(), EndCause::Own => "Caught in your own blast".into() };
            let (t2, s2) = fit(&cx.p, T::label(21.0), &who, 520.0f32.min(cx.w * 0.42)); cx.p.textc(t2, x, y + 82.0, &s2); } }
        else { let (t2, s2) = fit(&cx.p, T::label(21.0), &Self::sum(h), 520.0f32.min(cx.w * 0.42)); cx.p.textc(t2, x, y + 82.0, &s2); }
        }
        self.leaf(cx);
        let caps = cx.h.ending.as_ref().map(|e| e.page_keys.clone()).unwrap_or_default();
        let mut tx = x; if !caps[0].is_empty() { let w = key_w(&cx.p, 20.0, &caps[0]); cx.p.key(vec2(tx + w * 0.5, y + 117.0 + down), 20.0, &caps[0], 0.0); tx += w + 14.0 }
        for (i, n) in ["Recap", "Route", "Numbers", "Quests"].into_iter().enumerate() { let tt = T::label(19.0); let w = cx.p.tw(tt, n); let q = r(tx - 6.0, y + 102.0 + down, w + 12.0, 30.0); let (hv, ck) = self.hit(cx, ID_TAB + i as u32, q); if ck && self.en.tab != i as u8 { self.en.tab = i as u8; self.en.tab_t = self.screen_t } let on = self.en.tab == i as u8; cx.p.textc(tt.col(mix(if on { pal::TEXT } else { pal::DIM }, pal::CHALK, hv)), tx, q.cy(), n); if on { cx.p.rect(r(tx, q.b() - 1.0, w, 2.0), 0.0, pal::CORAL) } if i == 3 && !on && cx.h.log.moved.iter().any(|quest| quest.is_done()) { cx.p.circle(vec2(tx + w + 6.0, q.y + 8.0), 3.5, pal::CORAL) } tx += w + 24.0 }
        if !caps[1].is_empty() { let w = key_w(&cx.p, 20.0, &caps[1]); cx.p.key(vec2(tx - 10.0 + w * 0.5, y + 117.0 + down), 20.0, &caps[1], 0.0); }
    }
    /// What the match paid, line by line.
    fn marks(&mut self, cx: &mut Cx, q: R, c: &Count) {
        let h = cx.h; let n = h.log.lines.len(); if n == 0 { cx.p.wrap(T::ui(15.0).col(pal::DIM), q.x, q.y + 30.0, q.w, 22.0, "No marks this time. You start earning them once you jump."); return }
        // the sum stands above its lines, so it never moves
        let mv = if self.still { 0.0 } else { 1.0 }; let total = c.marks.saturating_sub(if c.lines > 0 && c.since < LINE && !self.still { ((1.0 - c.since / LINE) * h.log.lines[c.lines - 1].marks as f32) as u32 } else { 0 }); let w = cx.p.text(T::disp(54.0).col(pal::AMBER), q.x, q.y + 54.0, &total.to_string()); cx.p.text(T::label(19.0).col(pal::DIM), q.x + w + 10.0, q.y + 54.0, "marks earned");
        let y0 = q.y + 74.0; let lh = ((q.b() - y0) / n as f32).min(33.0);
        for (i, l) in h.log.lines.iter().enumerate().take(c.lines) { let k = if i + 1 == c.lines && !self.still { ease(c.since / BASE) } else { 1.0 }; let y = y0 + lh * (i as f32 + 0.5); let a = cx.p.alpha; cx.p.alpha = a * k; cx.p.rect(r(q.x, y + lh * 0.5 - 0.5, q.w * k, 1.0), 0.0, fade(pal::TEXT, 0.16)); let (tt, s) = fit(&cx.p, T::label((lh * 0.58).min(19.0)), &l.text, q.w - 76.0); cx.p.textc(tt, q.x + 14.0 * (1.0 - k) * mv, y, &s); cx.p.textc(T::label((lh * 0.62).min(20.0)).right().col(pal::AMBER), q.r(), y, &format!("+{}", l.marks)); cx.p.alpha = a }
    }
    /// Rows of a word and a number under a heading, as many as find room. Returns where they end.
    fn numbers_of<'s>(cx: &mut Cx, q: R, heading: &str, rows: impl Iterator<Item = (&'s str, String)>) -> f32 {
        const ROW: f32 = 33.0;
        cx.p.textc(T::label(17.0).col(pal::AMBER), q.x, q.y + 12.0, heading);
        let mut y = q.y + 43.0;
        for (word, value) in rows {
            if y > q.b() {
                break;
            }
            let (style, word) = fit(&cx.p, T::ui(15.0).col(pal::DIM), word, q.w * 0.6);
            cx.p.textc(style, q.x, y, &word);
            cx.p.textc(T::label(20.0).right(), q.r(), y, &value);
            cx.p.rect(r(q.x, y + 15.5, q.w, 1.0), 0.0, fade(pal::TEXT, 0.16));
            y += ROW;
        }
        y - ROW * 0.5
    }
    /// The island with this match's way across it: the view closes in on the ground covered while the line draws itself, and every stop lands as the line gets there.
    fn route_page(&mut self, cx: &mut Cx, q: R) {
        let h = cx.h; let (path, stops) = (&h.route.path, &h.route.stops); let t = self.screen_t - self.en.tab_t; let mv = !self.still; let side = q.w.min(q.h - 40.0).max(60.0); let m = r(q.x, q.y + 16.0, side, side); let cut = 22.0;
        let (lo, hi) = path.iter().fold((Vec2::MAX, Vec2::MIN), |(a, b), p| (a.min(*p), b.max(*p))); let (c1, r1) = if path.is_empty() { (Vec2::ZERO, WORLD_HALF) } else { ((lo + hi) * 0.5, ((hi - lo).max_element() * 0.68).clamp(170.0, WORLD_HALF)) };
        let z = if mv { pal_core::math::smoothstep(0.0, 1.0, t / 0.9) } else { 1.0 }; let rng = (WORLD_HALF.ln() * (1.0 - z) + r1.ln() * z).exp(); let lim = WORLD_HALF - rng; let c = (c1 * z).clamp(Vec2::splat(-lim.max(0.0)), Vec2::splat(lim.max(0.0))); let to = |w: Vec2| m.c() + (w - c) * (side * 0.5 / rng);
        cx.p.shadow_cut(m, 14.0, 0.36, cut, Cut::Tr); cx.p.shape(m.grow(2.4), Bx { rad: 2.0, cut: cut + 1.4, top: pal::DEEP, bot: pal::DEEP, ..Bx::S }); cx.p.shape(m, Bx { rad: 1.0, cut, top: pal::SEA, bot: pal::SEA, ..Bx::S }); cx.p.image_rot(UiTex::Map, m, c / (2.0 * WORLD_HALF) + 0.5, Vec2::splat(rng / (2.0 * WORLD_HALF)), 0.0, pal::WHITE, 1.0, cut, Cut::Tr);
        if path.is_empty() { cx.p.textc(T::ui(15.0).col(pal::TEXT), q.x, m.b() + 22.0, "You never touched the ground this time."); return }
        // the line moves at an even pace over the ground, however unevenly its points were taken
        cx.p.set_clip(Some((m, 1.0, cut, Cut::Tr))); let len: f32 = path.windows(2).map(|w| w[0].distance(w[1])).sum(); let k = if mv { pal_core::math::smoothstep(0.0, 1.0, (t - 0.55) / (1.0 + len / 700.0).min(2.6)) } else { 1.0 }; let goal = len * k; let mut tip = path[0]; let mut done = 0;
        for (w, col) in [(6.5, fade(pal::DEEP, 0.55)), (3.2, pal::AMBER)] { let mut s = 0.0; tip = path[0]; done = 0; for (i, p) in path.windows(2).enumerate() { let l = p[0].distance(p[1]); if s >= goal && l > 0.0 { break } let f = if l > 0.0 { ((goal - s) / l).min(1.0) } else { 1.0 }; tip = p[0].lerp(p[1], f); let (a, b) = (to(p[0]), to(tip)); if a.distance(b) > 0.05 { cx.p.line(a, b, w, col); cx.p.circle(b, w * 0.5, col) } s += l; if f >= 1.0 { done = i + 1 } } }
        for (what, p, i) in stops { if *i as usize > done { continue } let at = to(*p); let (ic, bg) = match what { RouteStop::Landed => (Icon::Drop, pal::INK), RouteStop::Fought => (Icon::Elim, pal::CORAL_D), RouteStop::Charted => (Icon::Pin, pal::INK), RouteStop::Fell => (Icon::Close, pal::CORAL), RouteStop::Won => (Icon::Safe, pal::AMBER) }; let big = matches!(what, RouteStop::Fell | RouteStop::Won); let s = if big { 13.0 } else { 9.5 }; cx.p.circle(at, s + 2.0, fade(pal::CHALK, 0.95)); cx.p.circle(at, s, bg); cx.p.icon(ic, at, s * 1.5, pal::CHALK) }
        if k < 1.0 { cx.p.circle(to(tip), 5.5, pal::CHALK) } cx.p.set_clip(None); cx.p.clip_edge(m, cut, Cut::Tr, pal::CHALK, 2.0);
        let count = |f: fn(&RouteStop) -> bool| stops.iter().filter(|s| f(&s.0)).count(); let (places, fights) = (count(|s| matches!(s, RouteStop::Charted)), count(|s| matches!(s, RouteStop::Fought)));
        let mut say = if len < 1000.0 { format!("{} m on the move", (len / 10.0).round() as i32 * 10) } else { format!("{:.1} km on the move", len / 1000.0) }; if places > 0 { say += &format!(", {places} {} visited", if places == 1 { "place" } else { "places" }) } if fights > 0 { say += &format!(", {fights} {}", if fights == 1 { "fight" } else { "fights" }) } let (tt, s) = fit(&cx.p, T::label(18.0), &say, q.w); cx.p.textc(tt, q.x, m.b() + 24.0, &s);
    }
    fn numbers_page(&mut self, cx: &mut Cx, q: R) {
        let h = cx.h;
        let match_rows = [
            ("Eliminations", h.kills.to_string()),
            ("Damage dealt", format!("{}", h.damage_dealt.round().max(0.0) as i64)),
            ("Shots that hit", format!("{}%", (h.accuracy.clamp(0.0, 1.0) * 100.0).round() as i32)),
            ("Time on the island", crate::hud::clock(h.survived)),
        ];
        let below = Self::numbers_of(cx, q, "This match", match_rows.into_iter()) + 12.0;
        let rest = r(q.x, below, q.w, q.b() - below);
        Self::numbers_of(cx, rest, "All matches", h.log.stats.iter().map(|(word, value)| (word.as_str(), value.clone())));
    }
    fn orders_page(&mut self, cx: &mut Cx, q: R) {
        let log = &cx.h.log; if !log.moved.is_empty() { let age = self.screen_t - self.en.tab_t; return self.quests_moved(cx, q, &log.moved, age) }
        let h = cx.h; let mut y = q.y + 26.0; for (i, c) in h.log.commissions.iter().enumerate() { let need = c.need.max(1); let done = c.have >= need; let (t, s) = fit(&cx.p, T::label(20.0), &c.text, q.w - 90.0); cx.p.textc(t, q.x, y, &s); cx.p.textc(T::label(19.0).right().col(if done { pal::AMBER } else { pal::DIM }), q.r(), y, &if done { "Done".to_string() } else { format!("{} of {need}", c.have) }); if let Some(n) = h.log.notes.get(i) { let (t, s) = fit(&cx.p, T::ui(13.0).col(pal::DIM), n, q.w); cx.p.textc(t, q.x, y + 22.0, &s); } let b = r(q.x, y + 36.0, q.w, 6.0); cx.p.rect(b, 0.0, fade(pal::TEXT, 0.16)); cx.p.rect(r(b.x, b.y, b.w * (c.have as f32 / need as f32).min(1.0), b.h), 0.0, if done { pal::AMBER } else { pal::CORAL }); y += 84.0 }
    }
    /// The rank as a ranging pole. It fills from the ground; a full pole locks, its plate is stamped and light runs up it.
    fn rank_pole(&mut self, cx: &mut Cx, q: R, c: &Count) {
        let h = cx.h; let steps = &h.log.steps; let s = steps.get(c.step); let need = s.map_or(h.log.need, |s| s.need).max(1) as f32; let f = (c.at / need).clamp(0.0, 1.0); const BANDS: usize = 15; let q = r(q.x, q.y, q.w, q.h.max(60.0)); let bh = q.h / BANDS as f32;
        cx.p.shadow(q, 14.0, 0.4); cx.p.rect(q.grow(2.5), 0.0, fade(pal::DEEP, 0.92)); let level = q.b() - q.h * f;
        for i in 0..BANDS { let (y1, y0) = (q.b() - i as f32 * bh, q.b() - (i + 1) as f32 * bh); let col = match i % 5 { 0..=2 => pal::CORAL, 3 => pal::TEXT, _ => hex(0x33466B) }; cx.p.rect(r(q.x, y0, q.w, bh), 0.0, fade(col, 0.16)); let y = y0.max(level); if y < y1 { cx.p.rect(r(q.x, y, q.w, y1 - y), 0.0, col); cx.p.rect(r(q.x, y, q.w * 0.22, y1 - y), 0.0, fade(pal::CHALK, 0.18)); cx.p.rect(r(q.r() - q.w * 0.26, y, q.w * 0.26, y1 - y), 0.0, fade(pal::DEEP, 0.22)) } }
        // the staff man's target slides with the level
        let x = q.r() + 9.0; cx.p.rect(r(q.x - 6.0, level - 1.5, q.w + 12.0, 3.0), 0.0, pal::CHALK); cx.p.poly(&[vec2(x, level), vec2(x + 11.0, level - 7.0), vec2(x + 11.0, level + 7.0)], pal::CHALK); let w = cx.p.textc(T::disp(28.0).world(), x + 20.0, level.min(q.b() - 14.0).max(q.y + 16.0), &format!("{}", c.at.round() as i32)); cx.p.textc(T::ui(14.0).col(pal::DIM).world(), x + 27.0 + w, level.min(q.b() - 14.0).max(q.y + 16.0) + 3.0, &format!("of {}", need as i32));
        if let Some(n) = s.map(|s| s.rank + c.up.is_some_and(|t| self.still || t + STILL >= 0.37) as u32) { /* the number turns with the blow of the plate beside it */ let tt = T::label(24.0).world(); let name = format!("Level {n}"); cx.p.textc(tt, q.x - 4.0, q.b() + 25.0, &name); if c.up.is_none() { cx.p.textc(T::ui(15.0).world(), q.x - 4.0, q.b() + 48.0, &format!("{} marks to level {}", (need - c.at).round().max(0.0) as i32, n + 1)); } }
        if let Some(t) = c.up.filter(|t| *t >= STILL && !self.still) { let sweep = (t - STILL) / 0.5; if sweep < 1.0 { let y = q.b() - (q.h + 90.0) * sweep; let g = fade(pal::CHALK, 0.8); let z = fade(pal::CHALK, 0.0); let (a0, b0) = (y.max(q.y).min(q.b()), (y + 90.0).max(q.y).min(q.b())); if b0 > a0 { cx.p.vgrad(r(q.x, a0, q.w, b0 - a0), g, z) } } }
    }
    fn recap_keys(&mut self, cx: &mut Cx, x: f32, won: bool, c: &Count) -> bool {
        let (n0, skip0) = (cx.act.len(), self.en.skip);
        let y = cx.hh - 40.0 - 64.0 - cx.s[3]; let q = r(x, y, 280.0, 64.0); self.primary = ID_AGAIN; if self.focus == 0 { self.focus = ID_AGAIN } let deaf = self.screen_t < DEAF;
        if self.big_button(cx, ID_AGAIN, q, "DROP AGAIN", true) && !deaf { if won && !c.done && !self.en.skip { self.en.skip = true } else { cx.act.push(UiAction::Play) } }
        let mut bx = q.r() + 14.0; if !won { if self.big_button(cx, ID_WATCH, r(bx, y + 8.0, 196.0, 48.0), "Keep watching", false) && !deaf { cx.act.push(UiAction::Back) } bx += 210.0 } if self.big_button(cx, ID_MENU, r(bx, y + 8.0, 150.0, 48.0), "Main menu", false) && !deaf { cx.act.push(UiAction::QuitToMenu) }
        cx.act.len() > n0 || self.en.skip != skip0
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
