//! Party and friends in the menu: four places at the top right, and a panel under them. Everything comes from `HudState::social`, wishes go back as `UiAction::Social`.
//! A place in the party is marked with one to four survey stakes and a colour, so that it can be told without the colour. Owner: Online; UI reviews.
use crate::{draw::*, home::PLACE_COLOURS as MATES, icons::Icon, *};

/// Ids: the row, the controls of the panel, two per member, two per friend.
const ROW: u32 = 7000; const CTL: u32 = 7010; const MATE: u32 = 7100; const PALS: u32 = 7200; const OPEN: u32 = 7008; const SCROLL: u32 = 7009;
const TOP: f32 = 28.0; const TALL: f32 = 60.0; const WIDE: f32 = 408.0; const PAD: f32 = 24.0; const LINE: f32 = 46.0;
/// A step lighter than on the open menu: here buttons lie on a panel of nearly the same ink.
const QUIET: Col = hex(0x31456C); const LIT: Col = hex(0x435C8C); const CHOSEN: Col = hex(0x5471A6);
/// Space for builds without a bundled service.
const HELP_TALL: f32 = 232.0;
const MODES: [&str; 4] = ["Solo", "Duo", "Trio", "Squad"];

/// Smaller first, then shorter with three dots.
fn fit(p: &Painter, mut t: T, s: &str, w: f32) -> (T, String) {
    let full = p.tw(t, s); if full <= w { return (t, s.into()) } let k = (w / full).max(0.78); t.size *= k; if p.tw(t, s) <= w { return (t, s.into()) }
    let mut o: String = s.into(); while o.pop().is_some() { let c = format!("{}...", o.trim_end()); if p.tw(t, &c) <= w { return (t, c) } } (t, String::new())
}
/// Show the compact help panel only when there is no pending party action.
fn only_help(v: &SocialView) -> bool {
    let quiet = v.party.is_none() && v.asked.is_none() && v.wants.is_none() && v.note.is_none();
    v.line == SocialLine::Uninvited && quiet
}
fn typing_code(v: &SocialView) -> bool { matches!(v.typing, Some((SocialField::Code, _))) }
fn ask(cx: &mut Cx, a: SocialAct) { cx.act.push(UiAction::Social(a)) }
#[derive(Clone, Copy, PartialEq)] enum Btn { Quiet, Main, Off }

impl Ui {
    /// Called by the menu after everything else, so that the panel lies on top.
    pub(crate) fn social(&mut self, cx: &mut Cx) {
        let h = cx.h; let v = &h.social; if !v.on { return } let sv = cx.p.alpha; let e = if self.still { 1.0 } else { ease((self.screen_t - 0.3) * 2.6) };
        cx.p.alpha = sv * e; if !h.lobby.on { self.party_row(cx, v, 18.0 * (1.0 - e)) } let mut k = self.hot.get(&OPEN).map_or(0.0, |t| t[0]); if self.still { k = v.open as u8 as f32 } else { step(&mut k, v.open, SLOW, cx.dt) } self.hot.insert(OPEN, [k, 0.0, 0.0]);
        if k > 0.01 { let was = self.ghost; if !v.open { self.ghost = true } cx.p.alpha = sv * e * ease(k); self.party_panel(cx, v, 26.0 * (1.0 - ease(k))); self.ghost = was } cx.p.alpha = sv;
    }

    fn party_button(&mut self, cx: &mut Cx, id: u32, q: R, icon: Option<Icon>, label: &str, b: Btn) -> bool {
        let (hv, ck) = if b == Btn::Off { (0.0, false) } else { self.hit(cx, id, q) }; let q = q.mv(0.0, if self.still { 0.0 } else { 1.5 * self.pressed(id) }); let cut = q.h * 0.24;
        let c = match b { Btn::Main => mix(pal::CORAL, hex(0xFF8468), hv), Btn::Quiet => mix(QUIET, LIT, hv), Btn::Off => fade(QUIET, 0.40) }; cx.p.shape(q, Bx { cut, top: c, bot: c, ..Bx::S }); if hv > 0.01 { cx.p.rect(r(q.x, q.b(), q.w * hv, 2.0), 0.0, if b == Btn::Main { pal::CHALK } else { pal::CORAL }) }
        let ink = if b == Btn::Off { pal::FAINT } else { pal::CHALK }; let size = (q.h * 0.44).min(21.0); let iw = if icon.is_some() { size * 1.25 } else { 0.0 }; let (t, s) = fit(&cx.p, T::label(size).col(ink), label, q.w - 16.0 - iw); let w = cx.p.tw(t, &s) + iw; let x = q.cx() - w * 0.5;
        if let Some(i) = icon { cx.p.icon(i, vec2(x + size * 0.42, q.cy()), size * 0.86, ink) } cx.p.textc(t, x + iw, q.cy(), &s); ck
    }

    /// The four places. Taken ones stand wide with a name, the first free one invites, the others are only marked ground.
    fn party_row(&mut self, cx: &mut Cx, v: &SocialView, dy: f32) {
        let alone = [MateView { name: v.name.clone(), here: true, ..Default::default() }]; let (mates, you) = v.party.as_ref().map_or((&alone[..], 0), |p| (&p.mates[..], p.you as usize)); let n = mates.len().min(PARTY_MAX);
        let wide = |i: usize| if i < n { 166.0 } else if i == n { 112.0 } else { 34.0 }; let total: f32 = (0..PARTY_MAX).map(wide).sum::<f32>() + 8.0 * (PARTY_MAX - 1) as f32; let mut x = cx.w - 32.0 - cx.s[2] - total; let y = TOP + cx.s[1] - dy;
        for i in 0..PARTY_MAX {
            let q = r(x, y, wide(i), TALL); x += q.w + 8.0; if i > n { let c = fade(pal::INK, 0.42); cx.p.shape(q, Bx { cut: 12.0, top: c, bot: c, ..Bx::S }); cx.p.stakes(q.cx() - 2.0, q.b() - 14.0, 1, 4.0, 3.0, 12.0, fade(pal::CHALK, 0.28)); continue }
            let (hv, ck) = self.hit(cx, ROW + i as u32, q); if ck { ask(cx, SocialAct::Open(!v.open || i < n)) } let c = fade(mix(hex(0x18233F), LIT, hv * 0.7), 0.88); cx.p.shadow_cut(q, 10.0, 0.20, 14.0, Cut::Tr); cx.p.shape(q, Bx { cut: 14.0, top: c, bot: c, ..Bx::S });
            if i == n { cx.p.icon(Icon::Plus, vec2(q.x + 24.0, q.cy()), 17.0, mix(pal::DIM, pal::CHALK, hv)); cx.p.textc(T::label(19.0).col(mix(pal::DIM, pal::CHALK, hv)), q.x + 42.0, q.cy(), if v.party.is_some() { "Invite" } else { "Party" }); continue }
            let m = &mates[i]; let col = if m.here { MATES[i] } else { fade(MATES[i], 0.45) }; cx.p.stakes(q.x + 13.0, q.b() - 17.0, i + 1, 4.0, 3.0, 26.0, col); let tx = q.x + 13.0 + 7.0 * (i + 1) as f32 + 8.0; let lead = v.party.as_ref().is_some_and(|p| p.leader as usize == i);
            let (t, s) = fit(&cx.p, T::label(20.0).col(if m.here { pal::CHALK } else { pal::DIM }), &m.name, q.r() - tx - if lead { 34.0 } else { 14.0 }); cx.p.textc(t, tx, q.y + 22.0, &s); if lead { cx.p.icon(Icon::Flag, vec2(q.r() - 21.0, q.y + 24.0), 15.0, pal::CHALK) }
            let (c, s) = if v.party.is_none() { (pal::DIM, "On your own") } else if !m.here { (pal::AMBER, "Connection lost") } else if m.ready { (pal::HEALTH, "Ready") } else if i == you { (pal::CHALK, "You") } else { (pal::DIM, "Not ready") }; cx.p.textc(T::ui(crate::lobby::SMALL).col(c), tx, q.y + 43.0, s);
            // a ready place stands on a green foot, which runs out from the stakes
            let k = { let f = self.hot.entry(ROW + 20 + i as u32).or_insert([0.0; 3]); let on = m.ready && m.here && v.party.is_some(); if self.still { f[0] = on as u8 as f32 } else { step(&mut f[0], on, BASE, cx.dt) } ease(f[0]) }; if k > 0.0 { cx.p.rect(r(q.x, q.b() - 3.0, q.w * k, 3.0), 0.0, pal::HEALTH) }
        }
    }

    /// Where the open window lies. What stands under it on the page Play is left out there.
    pub(crate) fn party_window(cx: &Cx) -> R {
        let top = TOP + TALL + 12.0 + cx.s[1];
        let high = if only_help(&cx.h.social) { HELP_TALL } else { cx.hh - 40.0 - cx.s[3] - top };
        r(cx.w - 32.0 - cx.s[2] - WIDE, top, WIDE, high)
    }

    fn party_panel(&mut self, cx: &mut Cx, v: &SocialView, dx: f32) {
        let q = Self::party_window(cx).mv(dx, 0.0); cx.p.panel(q, 22.0, Cut::Tr, 1.12); let l = r(q.x + PAD, q.y, q.w - 2.0 * PAD, q.h);
        let x = r(q.r() - 62.0, q.y + 16.0, 36.0, 36.0); let (hv, ck) = self.hit(cx, CTL, x); cx.p.icon(Icon::Close, x.c(), 15.0, mix(pal::DIM, pal::CORAL, hv)); if ck { ask(cx, SocialAct::Open(false)) }
        let title = match (&v.party, v.line) { (_, SocialLine::Down) => "NO ANSWER", (_, SocialLine::Closed(_)) => "CLOSED FOR NOW", (Some(_), _) => "PARTY", _ => "PLAY TOGETHER" }; let w = display::line(&mut cx.p, display::Style::cream(27.0).wear(0.4), l.x, q.y + 48.0, title, |_| display::Pose::REST); self.stroke(cx, vec2(l.x + 2.0, q.y + 58.0), w * 0.92, 5.0, pal::CORAL, 1.0, 3.0, 0.5);
        let mut y = q.y + 80.0; let foot = q.b() - 58.0;
        if let Some(who) = &v.asked { if let Some(yes) = self.party_question(cx, r(q.x, y, q.w, 52.0), l, &format!("{who} invites you"), ["Join", "No"], CTL + 1) { ask(cx, SocialAct::Answer(yes)) } y += 66.0 }
        if let Some(who) = &v.wants { if let Some(yes) = self.party_question(cx, r(q.x, y, q.w, 52.0), l, &format!("{who} wants to be friends"), ["Yes", "No"], CTL + 30) { ask(cx, SocialAct::AnswerFriend(yes)) } y += 66.0 }
        match (v.line, &v.party) {
            (SocialLine::Waking(t, all), _) => { y = self.party_waking(cx, l, y, t, all); if self.party_button(cx, CTL + 3, r(l.x, y, l.w, 42.0), None, "Stop waiting", Btn::Quiet) { ask(cx, SocialAct::Leave) } y += 60.0 }
            (SocialLine::Down, _) => { y += 12.0 + cx.p.wrap(T::ui(15.5).col(pal::TEXT), l.x, y + 12.0, l.w, 21.0, "The server cannot be reached. Solo matches do not need it and work as always.") + 14.0; if self.party_button(cx, CTL + 4, r(l.x, y, l.w, 50.0), Some(Icon::Reload), "Try again", Btn::Main) { ask(cx, SocialAct::Again) } y += 70.0 }
            (SocialLine::Closed(h), _) => { let t = match h { 0 => "The server has played its hours for this month.".into(), 1 => "The server has played its hours for today. It opens again within the hour.".into(), h => format!("The server has played its hours for today. It opens again in about {h} hours.") };
                y += 12.0 + cx.p.wrap(T::ui(15.5).col(pal::TEXT), l.x, y + 12.0, l.w, 21.0, &format!("{t} Solo matches do not need it.")) + 14.0; if self.party_button(cx, CTL + 4, r(l.x, y, l.w, 44.0), Some(Icon::Reload), "Ask again", Btn::Quiet) { ask(cx, SocialAct::Again) } y += 64.0 }
            (SocialLine::Uninvited, _) => { y += 12.0 + cx.p.wrap(T::ui(15.5).col(pal::TEXT), l.x, y + 12.0, l.w, 21.0, "This build has no online service. You can still play solo or use a private server invitation.") + 14.0;
                if self.party_button(cx, CTL + 12, r(l.x, y, l.w, 50.0), Some(Icon::Check), "Use the copied invitation", Btn::Main) { ask(cx, SocialAct::Invitation) } y += 70.0 }
            (_, _) if matches!(v.typing, Some((SocialField::Friend, _))) => {
                y += cx.p.wrap(T::ui(17.0).col(pal::TEXT), l.x, y, l.w, 22.0, "Enter the username shown on your friend’s Play screen. Both of you need to be online.") + 24.0;
            }
            (_, Some(p)) => y = self.party_mine(cx, l, y, p), _ => y = self.party_none(cx, l, y, v) }
        // what was refused or done, one line over the foot
        let mut end = foot - 8.0; let word = if let SocialLine::Quiet(s) = v.line { Some((format!("No word from the server for {} s", s.clamp(0.0, 999.0) as u32), true)) } else { v.note.clone().filter(|n| !(n.1 && v.party.is_none() && typing_code(v))) }; if let Some((s, bad)) = word { end -= 30.0; let (t, s) = fit(&cx.p, T::ui(crate::lobby::SMALL).col(if bad { pal::AMBER } else { pal::HEALTH }), &s, l.w); cx.p.textc(t, l.x, end + 18.0, &s); }
        if v.line != SocialLine::Uninvited { self.party_friends(cx, r(l.x, y, l.w, end - y), v) }
        if !only_help(v) { self.party_name(cx, r(l.x, foot, l.w, 58.0), v) }
    }
    /// Somebody asks for something: a strip across the panel with two buttons, `id` and the next one.
    fn party_question(&mut self, cx: &mut Cx, strip: R, l: R, question: &str, words: [&str; 2], id: u32) -> Option<bool> {
        cx.p.rect(strip, 0.0, fade(pal::AMBER, 0.16));
        cx.p.rect(r(strip.x, strip.y, 4.0, strip.h), 0.0, pal::AMBER);
        let (style, text) = fit(&cx.p, T::label(18.0), question, l.w - 176.0);
        cx.p.textc(style, l.x, strip.cy(), &text);
        let yes = self.party_button(cx, id, r(l.r() - 164.0, strip.y + 8.0, 88.0, 36.0), None, words[0], Btn::Main);
        let no = self.party_button(cx, id + 1, r(l.r() - 68.0, strip.y + 8.0, 68.0, 36.0), None, words[1], Btn::Quiet);
        (yes || no).then_some(yes)
    }
    fn party_head(cx: &mut Cx, l: R, y: f32, s: &str, right: &str) { cx.p.textc(T::label(17.0).col(pal::AMBER), l.x, y + 10.0, s); if !right.is_empty() { cx.p.textc(T::ui(crate::lobby::SMALL).right().col(pal::DIM), l.r(), y + 10.0, right); } }

    /// Without a party: start one, or type the code of another.
    fn party_none(&mut self, cx: &mut Cx, l: R, mut y: f32, v: &SocialView) -> f32 {
        if self.party_button(cx, CTL + 5, r(l.x, y, l.w, 54.0), Some(Icon::Flag), "Start a party", if v.asked.is_some() { Btn::Quiet } else { Btn::Main }) { ask(cx, SocialAct::Start) } y += 76.0;
        let no = v.note.as_ref().filter(|n| n.1 && typing_code(v)); if let Some((s, _)) = no { let (t, s) = fit(&cx.p, T::ui(crate::lobby::SMALL).col(pal::AMBER), s, l.w); cx.p.textc(t, l.x, y + 10.0, &s); } else { Self::party_head(cx, l, y, "Join with a code", "") } y += 24.0; let typed = match &v.typing { Some((SocialField::Code, s)) => Some(s.as_str()), _ => None }; let q = r(l.x, y, l.w - 104.0, 62.0); let (hv, ck) = self.hit(cx, CTL + 6, q); if ck && typed.is_none() { ask(cx, SocialAct::Type(SocialField::Code)) }
        // six places on the ground, the code stands on them
        let signs: Vec<char> = typed.unwrap_or("").chars().filter(|c| c.is_ascii_alphanumeric()).take(CODE_LEN).collect(); let dash = 20.0; let cell = (q.w - dash) / CODE_LEN as f32; for i in 0..CODE_LEN { let x = q.x + cell * i as f32 + if i >= CODE_LEN / 2 { dash } else { 0.0 }; let next = typed.is_some() && i == signs.len(); let c = if i < signs.len() { pal::CHALK } else if next { pal::AMBER } else { fade(pal::CHALK, 0.24 + 0.3 * hv) }; cx.p.rect(r(x + 3.0, q.b() - 8.0, cell - 6.0, 3.0), 0.0, c);
            if let Some(s) = signs.get(i) { cx.p.textc(T::disp(36.0).mid().col(pal::CHALK), x + cell * 0.5, q.y + 28.0, &s.to_ascii_uppercase().to_string()); } else if next && (self.still || cx.h.time.fract() < 0.55) { cx.p.rect(r(x + cell * 0.5 - 1.0, q.y + 13.0, 2.0, 30.0), 0.0, pal::AMBER) } }
        cx.p.rect(r(q.x + cell * 3.0 + 5.0, q.y + 27.0, dash - 10.0, 3.0), 0.0, fade(pal::CHALK, 0.4)); let full = signs.len() == CODE_LEN; if self.party_button(cx, CTL + 7, r(l.r() - 88.0, q.y + 10.0, 88.0, 44.0), None, "Join", if full { Btn::Main } else { Btn::Off }) { ask(cx, SocialAct::Enter) } y + 82.0
    }

    /// In a party: the code to read out, how many play together, who is here.
    fn party_mine(&mut self, cx: &mut Cx, l: R, mut y: f32, p: &PartyView) -> f32 {
        let lead = p.leader == p.you; let (t, s) = fit(&cx.p, T::disp(50.0), &p.code, l.w - 112.0); cx.p.textc(t, l.x, y + 22.0, &s); if self.party_button(cx, CTL + 8, r(l.r() - 100.0, y + 2.0, 100.0, 40.0), p.copied.then_some(Icon::Check), if p.copied { "Copied" } else { "Copy" }, Btn::Quiet) { ask(cx, SocialAct::Copy) }
        y += 60.0; cx.p.textc(T::ui(crate::lobby::SMALL).col(pal::DIM), l.x, y, if p.playing { "The match is running. Whoever comes now waits here." } else { "Invite friends below. Press T for party chat." }); y += 22.0;
        // solo, duo, squad: the leader chooses, too small for the party cannot be chosen
        let k = r(l.x, y, l.w, 40.0); let cell = k.w / MODES.len() as f32; cx.p.shape(k, Bx { cut: 10.0, top: QUIET, bot: QUIET, ..Bx::S }); for (i, name) in MODES.iter().enumerate() { let b = r(k.x + cell * i as f32, k.y, cell, k.h); let on = p.mode as usize == i; let can = lead && !p.playing && !on && i + 1 >= p.mates.len(); let (hv, ck) = if can { self.hit(cx, CTL + 20 + i as u32, b) } else { (0.0, false) }; if ck { ask(cx, SocialAct::Mode(i as u8)) }
            if on || hv > 0.01 { let c = if on { CHOSEN } else { fade(LIT, hv) }; cx.p.shape(b, Bx { cut: 10.0, top: c, bot: c, ..Bx::S }) } if on { cx.p.rect(r(b.x, b.b() - 2.5, b.w, 2.5), 0.0, pal::CHALK) } cx.p.textc(T::label(18.0).mid().col(if on || can { pal::CHALK } else { pal::FAINT }), b.cx(), b.cy(), name); } y += 46.0;
        if cx.h.home.build_choice { y = self.party_building(cx, l, y, p, lead) }
        for (i, m) in p.mates.iter().enumerate().take(PARTY_MAX) { if i == p.you as usize { continue } let b = r(l.x, y, l.w, 38.0); cx.p.stakes(b.x, b.b() - 10.0, i + 1, 4.0, 3.0, 18.0, MATES[i]); let mut x = b.r(); let id = MATE + 2 * i as u32;
            if lead && !p.playing { x -= 34.0; let c = r(x, b.y + 2.0, 34.0, 34.0); let (hv, ck) = self.hit(cx, id, c); cx.p.icon(Icon::Close, c.c(), 13.0, mix(pal::DIM, pal::CORAL, hv)); if ck { ask(cx, SocialAct::Kick(i as u8)) } }
            if !m.friend { x -= 116.0; if self.party_button(cx, id + 1, r(x, b.y + 3.0, 110.0, 32.0), Some(Icon::Plus), "Add friend", Btn::Quiet) { ask(cx, SocialAct::Befriend(i as u8)) } } let (t, s) = fit(&cx.p, T::label(18.0).col(if m.here { pal::CHALK } else { pal::DIM }), &m.name, x - b.x - 48.0); cx.p.textc(t, b.x + 38.0, b.cy(), &s); y += 40.0 }
        y + if p.mates.len() > 1 { 18.0 } else { 6.0 }
    }

    /// With building or without: one switch, only for the leader.
    fn party_building(&mut self, cx: &mut Cx, l: R, y: f32, p: &PartyView, lead: bool) -> f32 {
        let b = r(l.x, y, l.w, 36.0); let can = lead && !p.playing; let (hv, ck) = if can { self.hit(cx, CTL + 24, b) } else { (0.0, false) }; if ck { ask(cx, SocialAct::Build(!p.build)) }
        if hv > 0.01 { cx.p.shape(b, Bx { cut: 10.0, top: fade(LIT, hv), bot: fade(LIT, hv), ..Bx::S }) }
        cx.p.textc(T::label(17.0).col(if can { pal::CHALK } else { pal::DIM }), b.x + 10.0, b.cy(), "Building"); let track = r(b.r() - 52.0, b.cy() - 9.0, 42.0, 18.0);
        cx.p.shape(track, Bx { cut: 5.0, top: if p.build { CHOSEN } else { QUIET }, bot: if p.build { CHOSEN } else { QUIET }, ..Bx::S });
        cx.p.rect(r(if p.build { track.r() - 18.0 } else { track.x + 2.0 }, track.y + 2.0, 16.0, 14.0), 2.0, if p.build { pal::CHALK } else { pal::DIM });
        cx.p.textc(T::label(16.0).right().col(if p.build { pal::CHALK } else { pal::AMBER }), track.x - 10.0, b.cy(), if p.build { "On" } else { "Off" }); y + 46.0
    }

    /// The server is starting: stakes are driven in one after the other along a line, as many as the time that has passed.
    fn party_waking(&mut self, cx: &mut Cx, l: R, mut y: f32, t: f32, all: f32) -> f32 {
        let (t, all) = (if t.is_finite() { t.max(0.0) } else { 0.0 }, if all.is_finite() { all.max(1.0) } else { 40.0 }); let left = (all - t).ceil(); let s = if left > 1.0 { format!("Waking the island, about {} s", left as u32) } else { "Waking the island, a moment more".into() }; let (tt, s) = fit(&cx.p, T::label(21.0), &s, l.w); cx.p.textc(tt, l.x, y + 10.0, &s); y += 34.0;
        const N: usize = 16; let gap = (l.w - 6.0) / (N - 1) as f32; let at = (t / all).min(1.0) * N as f32; let ground = y + 44.0; cx.p.rect(r(l.x, ground, l.w, 2.0), 0.0, fade(pal::CHALK, 0.22)); for i in 0..N { let k = (at - i as f32).clamp(0.0, 1.0); let x = l.x + gap * i as f32; let tall = if i % 5 == 0 { 34.0 } else { 24.0 };
            // driven in from above; without motion a stake simply stands when its time has come
            let (drop, a) = if self.still { (0.0, if k > 0.0 { 1.0 } else { 0.0 }) } else { let e = ease(k * 2.2); (22.0 * (1.0 - e), e) }; if a > 0.0 { cx.p.stake(x, ground - drop, 6.0, tall, 3.0, fade(if k < 1.0 && i + 1 < N { pal::AMBER } else { pal::CHALK }, a)) } else { cx.p.rect(r(x, ground - 5.0, 6.0, 5.0), 0.0, fade(pal::CHALK, 0.18)) } }
        y = ground + 26.0; y + cx.p.wrap(T::ui(crate::lobby::SMALL).col(pal::DIM), l.x, y, l.w, 19.0, "The server sleeps while nobody plays.") + 22.0
    }

    fn friend_lookup(&mut self, cx: &mut Cx, area: R, v: &SocialView) {
        let typed = match &v.typing { Some((SocialField::Friend, text)) => Some(text.as_str()), _ => None };
        let field = r(area.x, area.y, area.w - 106.0, 38.0);
        let (hover, click) = self.hit(cx, CTL + 32, field);
        if click && typed.is_none() { ask(cx, SocialAct::Type(SocialField::Friend)) }
        cx.p.rect(field, 4.0, mix(pal::INK, QUIET, hover));
        let value = typed.unwrap_or_default();
        let (label, ink) = if value.is_empty() { ("Friend’s username", pal::DIM) } else { (value, pal::CHALK) };
        let (style, label) = fit(&cx.p, T::label(17.0).col(ink), label, field.w - 28.0);
        let width = cx.p.textc(style, field.x + 12.0, field.cy(), &label);
        if typed.is_some() {
            cx.p.rect(r(field.x, field.b() - 2.0, field.w, 2.0), 0.0, pal::AMBER);
            if self.still || cx.h.time.fract() < 0.55 {
                let pos = if value.is_empty() { field.x + 8.0 } else { field.x + 14.0 + width };
                cx.p.rect(r(pos, field.cy() - 10.0, 2.0, 20.0), 0.0, pal::AMBER);
            }
        }
        let (caption, style, action) = match typed {
            None => ("Add friend", Btn::Quiet, SocialAct::Type(SocialField::Friend)),
            Some(text) if text.trim().is_empty() => ("Cancel", Btn::Quiet, SocialAct::Cancel),
            Some(_) => ("Send", Btn::Main, SocialAct::Enter),
        };
        if self.party_button(cx, CTL + 33, r(field.r() + 10.0, field.y, 96.0, field.h), None, caption, style) {
            ask(cx, action)
        }
    }

    fn party_friends(&mut self, cx: &mut Cx, q: R, v: &SocialView) {
        if q.h < 60.0 { return } let known = matches!(v.line, SocialLine::Ready | SocialLine::Quiet(_)); let here = v.friends.iter().filter(|f| f.state != FriendState::Away).count(); let count = if v.friends.is_empty() || !known { String::new() } else { format!("{here} of {} here", v.friends.len()) }; cx.p.rect(r(q.x, q.y - 8.0, q.w, 1.0), 0.0, fade(pal::WHITE, 0.14)); Self::party_head(cx, q, q.y + 4.0, "Friends", &count);
        let mut l = r(q.x, q.y + 28.0, q.w, q.h - 28.0);
        if known && l.h >= 42.0 {
            self.friend_lookup(cx, l, v);
            l.y += 48.0;
            l.h -= 48.0;
        }
        if l.h < LINE { return }
        if v.friends.is_empty() {
            if known && !matches!(v.typing, Some((SocialField::Friend, _))) {
                cx.p.wrap(T::ui(crate::lobby::SMALL).col(pal::DIM), l.x, l.y + 4.0, l.w, 20.0, "Find friends by username while they’re online.");
            }
            return
        }
        let far = (v.friends.len() as f32 * LINE - l.h).max(0.0); let mut m = *self.hot.entry(SCROLL).or_insert([0.0; 3]); if self.wheel != 0.0 && !self.ghost && l.has(self.ptr.p) { m[1] -= self.wheel.clamp(-6.0, 6.0) * 40.0; self.foc_vis = false }
        if self.foc_vis && (PALS..PALS + 2 * v.friends.len() as u32).contains(&self.focus) { let y = ((self.focus - PALS) / 2) as f32 * LINE; m[1] = m[1].min(y).max(y + LINE - l.h) } m[1] = m[1].clamp(0.0, far); if self.still { m[0] = m[1] } else { let to = m[1]; glide(&mut m[0], to, 0.12, cx.dt) } self.hot.insert(SCROLL, m);
        let ptr = self.ptr; if !l.has(ptr.p) && self.held == 0 { self.ptr.p = Vec2::splat(-1e4) } cx.p.set_scissor(Some(r(l.x - 5.0, l.y - 2.0, l.w + 10.0, l.h + 4.0))); let party = v.party.is_some(); let room = v.party.as_ref().is_none_or(|p| p.mates.len() < PARTY_MAX && !p.playing);
        for (i, f) in v.friends.iter().enumerate() { let state = if known { f.state } else { FriendState::Away }; let b = r(l.x, l.y + i as f32 * LINE - m[0], l.w - if far > 0.0 { 12.0 } else { 0.0 }, LINE); let id = PALS + 2 * i as u32; let k = r(b.r() - 92.0, b.y + 6.0, 92.0, 34.0); let join = !party && matches!(state, FriendState::Party(n) if (n as usize) < PARTY_MAX); let act = !matches!(state, FriendState::Away | FriendState::Match) && !f.sent && (join || room);
            if b.b() <= l.y || b.y >= l.b() { if act && !self.ghost { self.foc_new.push((id, k.mv(0.0, m[0] - m[1]), false)) } continue } let there = state != FriendState::Away; cx.p.shape(r(b.x + 1.0, b.cy() - 6.0, 9.0, 12.0), Bx { cut: 4.0, top: if there { pal::HEALTH } else { fade(pal::CHALK, 0.2) }, bot: if there { pal::HEALTH } else { fade(pal::CHALK, 0.2) }, ..Bx::S });
            let (t, s) = fit(&cx.p, T::label(17.5).col(if there { pal::CHALK } else { pal::DIM }), &f.name, b.w - 122.0); cx.p.textc(t, b.x + 22.0, b.y + 15.0, &s); let s = match state { FriendState::Away => if known { "Away" } else { "" }.to_string(), FriendState::Here => "Online".into(), FriendState::Party(n) => format!("In a party of {n}"), FriendState::Match => "In a match".into() }; cx.p.textc(T::ui(crate::lobby::SMALL).col(pal::DIM), b.x + 22.0, b.y + 33.0, &s);
            if f.sent { cx.p.textc(T::ui(crate::lobby::SMALL).mid().col(pal::AMBER), k.cx(), k.cy(), "Invited"); } else if act { if self.party_button(cx, id, k, None, if join { "Join" } else { "Invite" }, Btn::Quiet) { ask(cx, if join { SocialAct::Join(f.id) } else { SocialAct::Invite(f.id) }) } if let Some(e) = self.foc_new.last_mut().filter(|e| e.0 == id) { e.1.y += m[0] - m[1] } }
            else if !there { let c = r(b.r() - 34.0, b.y + 6.0, 34.0, 34.0); if b.has(self.ptr.p) || self.focus == id + 1 && self.foc_vis { let (hv, ck) = self.hit(cx, id + 1, c); cx.p.icon(Icon::Close, c.c(), 12.0, mix(pal::FAINT, pal::CORAL, hv)); if ck { ask(cx, SocialAct::Forget(f.id)) } } } }
        cx.p.set_scissor(None); self.ptr = ptr; if m[0] < far - 1.0 { let c = hex(0x1D2744); cx.p.vgrad(r(l.x, l.b() - 34.0, l.w - 12.0, 28.0), fade(c, 0.0), c); cx.p.rect(r(l.x, l.b() - 6.0, l.w - 12.0, 9.0), 0.0, c) } if far > 0.0 { let k = l.h / (far + l.h); cx.p.rect(r(l.r() - 4.0, l.y, 4.0, l.h), 2.0, fade(pal::WHITE, 0.08)); cx.p.rect(r(l.r() - 4.0, l.y + m[0] * k, 4.0, l.h * k), 2.0, fade(pal::WHITE, 0.38)) }
    }

    /// The name others see, at the foot of the panel.
    fn party_name(&mut self, cx: &mut Cx, q: R, v: &SocialView) {
        cx.p.rect(r(q.x, q.y, q.w, 1.0), 0.0, fade(pal::WHITE, 0.14)); let cy = q.y + 29.0; let w = cx.p.textc(T::ui(crate::lobby::SMALL).col(pal::DIM), q.x, cy, "Username"); let x = q.x + w + 12.0;
        if let Some((SocialField::Name, s)) = &v.typing { let (t, s) = fit(&cx.p, T::label(19.0).col(pal::CHALK), s, q.r() - x - 104.0); let w = cx.p.textc(t, x, cy, &s); cx.p.rect(r(x, cy + 14.0, q.r() - x - 100.0, 2.0), 0.0, pal::AMBER); if self.still || cx.h.time.fract() < 0.55 { cx.p.rect(r(x + w + 2.0, cy - 10.0, 2.0, 20.0), 0.0, pal::AMBER) } if self.party_button(cx, CTL + 10, r(q.r() - 84.0, cy - 17.0, 84.0, 34.0), None, "Keep", Btn::Main) { ask(cx, SocialAct::Enter) } }
        else { let (t, s) = fit(&cx.p, T::label(19.0).col(pal::CHALK), &v.name, q.r() - x - 104.0); cx.p.textc(t, x, cy, &s); let b = r(q.r() - 84.0, cy - 17.0, 84.0, 34.0); if v.party.is_some() { if self.party_button(cx, CTL + 9, b, None, "Leave", Btn::Quiet) { ask(cx, SocialAct::Leave) } } else if !matches!(v.line, SocialLine::Waking(..)) && self.party_button(cx, CTL + 11, b, None, "Change", Btn::Quiet) { ask(cx, SocialAct::Type(SocialField::Name)) } }
    }
}
