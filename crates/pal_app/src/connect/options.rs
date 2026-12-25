//! Settings pages, rebinding, sound marks and captions: joins pal_input's tables to the generic rows of `pal_core::options`.
use pal_core::{scene::Camera, *};
use pal_input::{Act, Captured, Conflict, Device, Edit, Family, Input, Item, Kind, Page, Prefs, Resolve, SoundKind, SoundRing, ACTS, FRAME_LIMITS, ITEMS};

/// Row ids: options by their place in `ITEMS`, headings, then keys and controller buttons by action.
const HEADS: u16 = 500; const KEYS: u16 = 1000; const PADS: u16 = 2000;
const HOW: &str = "Choose a field, then press the key or button you want. Up to two for each action.";
/// Instead of the explanation of "Opponents" while `first_matches` applies.
const EASIER: &str = "Easier in your first three matches. Choose a strength yourself and it counts at once.";
/// Seconds to say that a changed window or display is fine.
const TRIAL: f32 = 10.0;
/// Loudness on the scale of `pal_audio::audible` from which a mark appears.
const EDGE: f32 = 0.02;
#[derive(Clone, Copy, PartialEq, Debug)]
enum Tab { Of(Page), Keys }
const TABS: [Tab; 10] = [Tab::Of(Page::Graphics), Tab::Of(Page::Video), Tab::Of(Page::Sound), Tab::Of(Page::Controls), Tab::Keys, Tab::Of(Page::Controller), Tab::Of(Page::Building), Tab::Of(Page::Interface), Tab::Of(Page::Access), Tab::Of(Page::Match)];
impl Tab { fn label(self) -> &'static str { match self { Tab::Of(p) => p.label(), Tab::Keys => "Key bindings" } } }
enum Ask { /// a button that something else uses already: action, field, button, the question
    Taken(Act, usize, pal_input::Btn, String), /// window or display before the change, seconds left
    Trial((bool, u8), f32), Everything }

pub struct Options { page: usize, ask: Option<Ask>, note: Option<String>, ring: SoundRing, humming: Vec<Vec3>, running: Vec<VehicleId>, search: Option<String>, /// what the host knows about the machine
    pub displays: usize, pub refresh: f32, pub best: Level, /// the next match is easier than "Opponents" says
    pub easier: bool, /// the player has set "Opponents" himself
    pub chose_opponents: bool, status: String, status_t: f32, /// seconds of matches at the softest picture the level allows, and the level it was
    soft: (f32, Option<Level>) }
impl Default for Options { fn default() -> Self { Options { page: 0, ask: None, note: None, ring: SoundRing::default(), humming: vec![], running: vec![], search: None, displays: 1, refresh: 60.0, best: Level::High, easier: false, chose_opponents: false, status: String::new(), status_t: 0.0, soft: (0.0, None) } } }
/// So long at the softest picture, and the level is too much for this Mac.
const TOO_MUCH: f32 = 60.0;
fn item(id: u16) -> Option<&'static Item> { ITEMS.get(id as usize) }
fn bind(id: u16) -> Option<(Act, Device)> { let (d, i) = if id >= PADS { (Device::Pad, id - PADS) } else { (Device::Keys, id.checked_sub(KEYS)?) }; ACTS.get(i as usize).filter(|a| a.layers(d) != 0).map(|a| (*a, d)) }
fn window(p: &Prefs) -> (bool, u8) { (p.base.fullscreen, p.base.display) }
impl Options {
    fn tab(&self) -> Tab { TABS[self.page.min(TABS.len() - 1)] }
    /// Names on a controller's buttons follow the one in use; for keys they do not matter.
    fn family(i: &Input) -> Family { i.using().family() }
    /// Steps of a choice that change nothing on this machine, as bits.
    fn cannot(&self, o: &Item, p: &Prefs) -> u8 { match o.id { "display" => (0u8..5).filter(|i| *i as usize > self.displays).fold(0, |b, i| b | 1 << i), "frame_limit" if p.base.vsync => FRAME_LIMITS.iter().enumerate().filter(|(_, f)| **f as f32 > self.refresh + 2.0).fold(0, |b, (i, _)| b | 1 << i), _ => 0 } }
    fn hidden(&self, o: &Item) -> bool { o.id == "display" && self.displays < 2 }
    fn row(&self, i: usize, o: &'static Item, p: &Prefs) -> OptRow {
        let v = o.get(p); OptRow { id: i as u16, label: o.label, help: if self.easier && o.id == "skill" { EASIER } else { o.help }, value: o.text(v), changed: !o.is_default(p), control: match o.kind { _ if o.id == "graphics_level" => OptControl::Levels(p.base.level().map(|l| l as u8), self.best as u8), Kind::Slider { lo, hi, .. } => OptControl::Slider(((v - lo) / (hi - lo)).clamp(0.0, 1.0)), Kind::Toggle => OptControl::Switch(v > 0.5), Kind::Choice(n) => OptControl::Choice(n, v as u8, self.cannot(o, p)) } }
    }
    fn heading(n: usize, label: &'static str) -> OptRow { OptRow { id: HEADS + n as u16, label, help: "", value: String::new(), changed: false, control: OptControl::Heading } }
    /// What stays wrong with an action's buttons after the question was answered: shared with another action, or none left. Empty = fine, and always empty as the game comes.
    fn trouble(a: Act, d: Device, p: &Prefs, clash: &[Conflict]) -> String {
        let with: Vec<&str> = clash.iter().filter(|c| c.btn.is_pad() == (d == Device::Pad)).filter_map(|c| if c.a == a { Some(c.b.label()) } else if c.b == a { Some(c.a.label()) } else { None }).collect();
        if !with.is_empty() { format!("Same button as {}", with.join(" and ")) } else if p.binds.slots(a, d) == [None, None] && !p.binds.is_default(a, d) { "No button".into() } else { String::new() }
    }
    fn button(i: usize, a: Act, d: Device, p: &Prefs, fam: Family, clash: &[Conflict]) -> OptRow { OptRow { id: if d == Device::Pad { PADS } else { KEYS } + i as u16, label: a.label(), help: HOW, value: Self::trouble(a, d, p, clash), changed: !p.binds.is_default(a, d), control: OptControl::Keys(p.binds.slots(a, d).map(|b| b.map_or(String::new(), |b| b.label_on(fam)))) } }
    fn buttons(d: Device, p: &Prefs, fam: Family, rows: &mut Vec<OptRow>) {
        let clash = p.binds.conflicts(); let mut last = None; for (i, a) in ACTS.iter().enumerate().filter(|(_, a)| a.layers(d) != 0) { let g = a.group(); if last != Some(g) { last = Some(g); rows.push(Self::heading(g as usize, g.label())) } rows.push(Self::button(i, *a, d, p, fam, &clash)) }
    }
    /// Everything whose name or explanation contains every word typed, page by page.
    fn found(&self, q: &str, p: &Prefs, fam: Family) -> Vec<OptRow> {
        let words: Vec<String> = q.split_whitespace().map(str::to_lowercase).collect(); let mut rows = vec![]; if words.is_empty() { return rows } let clash = p.binds.conflicts(); let hit = |s: &[&str]| { let s = s.join(" ").to_lowercase(); words.iter().all(|w| s.contains(w.as_str())) };
        for (n, t) in TABS.iter().enumerate() { let mut r = vec![]; match t { Tab::Of(pg) => { r.extend(ITEMS.iter().enumerate().filter(|(_, o)| o.page == *pg && !self.hidden(o) && hit(&[o.label, o.help, t.label()])).map(|(i, o)| self.row(i, o, p))); if *pg == Page::Controller { r.extend(ACTS.iter().enumerate().filter(|(_, a)| a.layers(Device::Pad) != 0 && hit(&[a.label(), "controller button"])).map(|(i, a)| Self::button(i, *a, Device::Pad, p, fam, &clash))) } } Tab::Keys => r.extend(ACTS.iter().enumerate().filter(|(_, a)| a.layers(Device::Keys) != 0 && hit(&[a.label(), "key binding"])).map(|(i, a)| Self::button(i, *a, Device::Keys, p, fam, &clash))) }
            if !r.is_empty() { rows.push(Self::heading(100 + n, t.label())); rows.extend(r) } } rows
    }
    pub fn view(&self, p: &Prefs, input: &Input) -> OptionsView {
        let fam = Self::family(input); let mut rows = vec![];
        if let Some(q) = &self.search { rows = self.found(q, p, fam) } else { match self.tab() { Tab::Of(pg) => { rows.extend(ITEMS.iter().enumerate().filter(|(_, o)| o.page == pg && !self.hidden(o)).map(|(i, o)| self.row(i, o, p))); if pg == Page::Controller { Self::buttons(Device::Pad, p, fam, &mut rows) } } Tab::Keys => Self::buttons(Device::Keys, p, fam, &mut rows) } }
        let question = self.ask.as_ref().map(|a| match a {
            Ask::Taken(_, _, _, m) => OptQuestion { title: "Already in use".into(), text: m.clone(), answers: vec!["Swap them", "Take it", "Keep both", "Cancel"], left: None },
            Ask::Trial(_, t) => OptQuestion { title: "Keep this display?".into(), text: format!("Going back by itself in {} seconds.", t.ceil().max(1.0) as i32), answers: vec!["Keep it", "Go back"], left: Some(*t) },
            Ask::Everything => OptQuestion { title: "Reset everything?".into(), text: "All options, keys and controller buttons go back to how the game came.".into(), answers: vec!["Reset all", "Cancel"], left: None } });
        OptionsView { pages: TABS.iter().map(|p| p.label()).collect(), page: self.page, rows, listening: input.capturing().and_then(|(a, d, s)| Some((if d == Device::Pad { PADS } else { KEYS } + ACTS.iter().position(|x| *x == a)? as u16, s as u8))), message: self.note.clone(), question, search: self.search.clone(),
            status: if matches!(self.tab(), Tab::Of(Page::Graphics | Page::Video)) && self.search.is_none() { self.status.clone() } else { String::new() } }
    }
    /// Once per frame of a match: the share of the width really drawn. Time at the softest the level allows adds up; a view with room to spare takes it back.
    pub fn drawn(&mut self, dt: f32, scale: f32, p: &Prefs) {
        let (set, level) = (p.base.render_scale, p.base.level()); if self.soft.1 != level { self.soft = (0.0, level) }
        let low = p.base.dynamic_res && scale > 0.0 && scale < set - 0.005 && scale <= pal_core::quality::softest_scale(set) + 0.002;
        if low { self.soft.0 = (self.soft.0 + dt.min(0.1)).min(TOO_MUCH * 2.0) } else if scale >= set - 0.005 { self.soft.0 = (self.soft.0 - dt.min(0.1) * 0.1).max(0.0) }
    }
    /// What to say about it. Never changes anything by itself.
    fn too_much(&self) -> Option<String> { let l = self.soft.1?; let less = Level::ALL.get((l as usize).checked_sub(1)?)?; (self.soft.0 >= TOO_MUCH).then(|| format!("{} is a little too much for this Mac. {} runs more evenly.", l.label(), less.label())) }
    /// Once per frame while the pages are open: the countdown and the live numbers.
    pub fn update(&mut self, dt: f32, fps: f32, gpu_ms: f32, p: &mut Prefs) {
        if let Some(Ask::Trial(was, t)) = &mut self.ask { *t -= dt; if *t <= 0.0 { (p.base.fullscreen, p.base.display) = *was; self.ask = None; self.note = Some("The display went back to how it was.".into()) } }
        self.status_t -= dt; if self.status_t <= 0.0 { self.status_t = 0.5; self.soft.1 = self.soft.1.filter(|l| p.base.level() == Some(*l)); self.status = if let Some(s) = self.too_much() { s } else if gpu_ms > 0.0 { format!("Now {} pictures a second, {gpu_ms:.1} ms of graphics work each", fps.round() as i32) } else { String::new() } }
    }
    pub fn act(&mut self, a: OptAction, p: &mut Prefs, input: &mut Input) {
        if let OptAction::Set(id, _) | OptAction::Step(id, _) | OptAction::Choose(id, _) = a { if self.ask.is_none() && item(id).is_some_and(|i| i.id == "skill") { self.chose_opponents = true } }
        let was = window(p); let tex = p.base.quality.textures; let trial = matches!(self.ask, Some(Ask::Trial(..))); self.act_on(a, p, input);
        if p.base.quality.textures != tex && self.note.is_none() { self.note = Some("Textures change at the next start of the game.".into()) }
        if window(p) != was && !trial { self.ask = Some(Ask::Trial(was, TRIAL)) }
    }
    fn act_on(&mut self, a: OptAction, p: &mut Prefs, input: &mut Input) {
        let fam = Self::family(input); if !matches!(a, OptAction::Answer(_)) { self.note = None } if self.ask.is_some() && !matches!(a, OptAction::Answer(_) | OptAction::Cancel) { return }
        let edit = match a {
            OptAction::Page(n) => { self.close(p, input); self.search = None; self.page = (n as usize).min(TABS.len() - 1); return }
            OptAction::Set(id, t) => item(id).and_then(|i| match i.kind { Kind::Slider { lo, hi, step, .. } if t.is_finite() => Some(Edit::Set(i.id, (((lo + (hi - lo) * t) / step).round() * step).clamp(lo, hi))), _ => None }),
            // Choices stop at their ends here: with the names side by side, going round would look like a jump.
            OptAction::Step(id, n) => { if let Some(i) = item(id) { match i.kind { Kind::Toggle => i.set(p, if n == 0 { 1.0 - i.get(p) } else { (n > 0) as u8 as f32 }), Kind::Choice(c) => { let no = self.cannot(i, p); let len = if i.id == "graphics_level" { 4 } else { c.len() as i32 }; let mut v = i.get(p) as i32; if v >= len { v = if n > 0 { self.best as i32 - 1 } else { self.best as i32 + 1 } } loop { v += (n as i32).signum(); if n == 0 || v < 0 || v >= len { break } if no >> v & 1 == 0 { i.set(p, v as f32); break } } } _ => i.nudge(p, n as i32) } } return }
            OptAction::Choose(id, n) => { if let Some(i) = item(id) { if let Kind::Choice(c) = i.kind { if (n as usize) < c.len() && self.cannot(i, p) >> n.min(7) & 1 == 0 { i.set(p, n as f32) } } } return }
            OptAction::Listen(id, slot) => { if let Some((a, d)) = bind(id) { input.begin_capture(a, d, slot.min(1) as usize) } return }
            OptAction::Clear(id, slot) => bind(id).filter(|_| slot < 2).map(|(act, device)| Edit::Clear { act, device, slot: slot as usize }),
            OptAction::Reset(id) => bind(id).map(|(act, device)| Edit::ResetAct { act, device }).or_else(|| item(id).map(|i| Edit::ResetItem(i.id))),
            OptAction::ResetPage => match self.tab() { Tab::Keys => Some(Edit::ResetBinds(Device::Keys)), Tab::Of(g) => { if g == Page::Controller { let _ = p.apply(&Edit::ResetBinds(Device::Pad), fam); } Some(Edit::ResetPage(g)) } },
            OptAction::ResetAll => { self.ask = Some(Ask::Everything); return }
            OptAction::Answer(n) => match (self.ask.take(), n) {
                (Some(Ask::Taken(act, slot, btn, _)), 0..=2) => Some(Edit::Bind { act, slot, btn, how: [Resolve::Swap, Resolve::Take, Resolve::Both][n as usize] }),
                (Some(Ask::Trial(was, _)), 1..) => { (p.base.fullscreen, p.base.display) = was; None }
                (Some(Ask::Everything), 0) => { for g in Page::LIST { let _ = p.apply(&Edit::ResetPage(*g), fam); } for d in [Device::Keys, Device::Pad] { let _ = p.apply(&Edit::ResetBinds(d), fam); } p.base.set_level(self.best); self.note = Some("Everything is back to how the game came.".into()); None }
                _ => None },
            OptAction::Cancel => { self.close(p, input); return }
            OptAction::Search(on) => { self.close(p, input); self.search = on.then(String::new); return }
        };
        if let Some(e) = edit { if let Err(m) = p.apply(&e, fam) { self.note = Some(m) } }
    }
    /// The player is typing: letters belong to the search field and not to the menus.
    pub fn typing(&self) -> bool { self.search.is_some() && self.ask.is_none() }
    /// Text from the keyboard while [`Self::typing`]; '\u{8}' takes one letter away.
    pub fn typed(&mut self, t: &str) { if let Some(q) = &mut self.search { for c in t.chars() { if c == '\u{8}' || c == '\u{7f}' { q.pop(); } else if !c.is_control() && q.chars().count() < 24 && !(c == ' ' && q.is_empty()) { q.push(c) } } } }
    /// Another page by a key or a shoulder button.
    pub fn turn(&mut self, by: i32, p: &mut Prefs, input: &mut Input) { if self.ask.is_none() { self.close(p, input); self.search = None; self.page = (self.page as i32 + by).rem_euclid(TABS.len() as i32) as usize } }
    /// Leave a question, a listening field or the search, one at a time. True if there was something to leave. An unanswered display change goes back.
    pub fn close(&mut self, p: &mut Prefs, input: &mut Input) -> bool {
        if let Some(Ask::Trial(was, _)) = &self.ask { (p.base.fullscreen, p.base.display) = *was } let was = self.ask.take().is_some() || input.capturing().is_some(); self.note = None; input.cancel_capture(); was || self.search.take().is_some()
    }
    /// Every frame while the pages are open: the button that was pressed for a field.
    pub fn listen(&mut self, p: &mut Prefs, input: &mut Input) {
        let Some(Captured::Button { act, slot, btn }) = input.take_capture() else { return }; let fam = Self::family(input); let c = p.binds.check(act, slot, btn, fam);
        if c.refused { self.note = c.message } else if c.conflicts.is_empty() { self.note = p.binds.assign(act, slot, btn, Resolve::Take, fam).err().or(c.message) } else { self.ask = Some(Ask::Taken(act, slot, btn, c.message.unwrap_or_else(|| "Something else uses that button.".into()))) }
    }

    // ---- what is heard ----
    /// Loudness comes from the mix itself (`pal_audio::audible`), with the wall that muffles it there: what nobody can hear is never shown. `occ` is the value the sound was played with.
    pub fn heard(&mut self, e: &GameEvent, me: ActorId, ear: Vec3, occ: f32) { self.ring.event(e, me, pal_audio::audible(e, ear, me, occ)) }
    /// Every frame: the hum of the closed lockers. Four at most, the nearest, as in the mix. A mark appears a little above the edge of hearing and stays down to the edge, so it cannot flicker there.
    pub fn hum(&mut self, lockers: &[Vec3], ear: Vec3) {
        let mut l: Vec<(Vec3, f32)> = lockers.iter().map(|p| (*p, pal_audio::locker_audible(*p, ear))).filter(|(p, a)| *a > EDGE || *a > 0.0 && self.humming.contains(p)).collect(); l.sort_by(|a, b| b.1.total_cmp(&a.1)); l.truncate(4);
        for (p, a) in &l { self.ring.steady(SoundKind::Locker, *p, a.max(EDGE * 1.05)) } self.humming.clear(); self.humming.extend(l.iter().map(|x| x.0));
    }
    /// Every frame: engines that run, as loud as the mix plays them, the four nearest as there. `own` is the vehicle the player sits in: his own engine is no news.
    pub fn engines(&mut self, all: &[VehicleSnapshot], own: Option<VehicleId>, ear: Vec3) {
        let mut near: Vec<(&VehicleSnapshot, f32)> = all.iter().filter(|v| Some(v.id) != own).map(|v| (v, pal_audio::vehicle_audible(v, ear))).filter(|(v, a)| *a > EDGE || *a > 0.0 && self.running.contains(&v.id)).collect();
        near.sort_by(|a, b| a.0.pos.distance_squared(ear).total_cmp(&b.0.pos.distance_squared(ear))); near.truncate(4);
        for (v, a) in &near { self.ring.steady(SoundKind::Engine, v.pos, a.max(EDGE * 1.05)) } self.running.clear(); self.running.extend(near.iter().map(|x| x.0.id));
    }
    /// Every frame: a thrown charge or a leaking tank that ticks near the player, as loud as the mix plays it.
    pub fn ticking(&mut self, pos: Vec3, heard: f32) { self.ring.steady(SoundKind::Alarm, pos, heard) }
    pub fn hud(&mut self, s: &Settings, cam: &Camera, dt: f32, h: &mut HudState) {
        h.sounds.clear(); h.captions.clear(); if !s.sound_ring && !s.captions { return } self.ring.update(dt, cam.pos, math::dir_to_yaw_pitch(cam.fwd()).0);
        if s.sound_ring { h.sounds.extend(self.ring.marks().iter().map(|m| SoundMark { angle: m.angle, strength: m.strength, level: m.level, threat: match m.kind { SoundKind::Shot | SoundKind::Explosion | SoundKind::Alarm => 2, SoundKind::Locker | SoundKind::Supply => 0, _ => 1 } })) }
        if s.captions { h.captions.extend(self.ring.captions().iter().map(|c| (c.text.clone(), c.age))) }
    }
    pub fn new_match(&mut self) { self.ring.clear(); self.humming.clear(); self.running.clear() }
}
#[cfg(test)]
mod t { use super::*; use pal_input::Btn;
    fn id(a: Act) -> u16 { KEYS + ACTS.iter().position(|x| *x == a).unwrap() as u16 } fn it(s: &str) -> u16 { ITEMS.iter().position(|i| i.id == s).unwrap() as u16 }
    fn new() -> (Options, Prefs, Input) { (Options { displays: 4, refresh: 120.0, ..Default::default() }, Prefs::default(), Input::new()) }
    /// High held at its softest for a minute of a match is said on the page, with the level to take; other levels, and a Mac that keeps up, hear nothing.
    #[test] fn a_level_that_is_too_much_is_said_and_nothing_changes_by_itself() {
        let mut p = Prefs::default(); p.base.set_level(Level::High); p.base.dynamic_res = true; let mut o = Options::default(); let play = |o: &mut Options, p: &Prefs, secs: f32, scale: f32| for _ in 0..(secs * 60.0) as u32 { o.drawn(1.0 / 60.0, scale, p) };
        play(&mut o, &p, 300.0, 0.80); play(&mut o, &p, 300.0, 0.78); assert_eq!(o.too_much(), None); play(&mut o, &p, 50.0, 0.76); assert_eq!(o.too_much(), None); play(&mut o, &p, 15.0, 0.76);
        o.update(1.0, 58.0, 16.0, &mut p); assert_eq!(o.status, "High is a little too much for this Mac. Medium runs more evenly."); assert_eq!(p.base.level(), Some(Level::High));
        p.base.set_level(Level::Medium); o.update(1.0, 60.0, 11.0, &mut p); assert!(o.status.starts_with("Now 60 pictures"), "{}", o.status); play(&mut o, &p, 300.0, 0.67); assert_eq!(o.too_much(), None);
        p.base.set_level(Level::Ultra); play(&mut o, &p, 90.0, 0.76); assert_eq!(o.too_much(), None); play(&mut o, &p, 90.0, 0.67); assert!(o.too_much().unwrap().contains("High runs more evenly"));
    }
    #[test] fn the_ring_shows_what_the_mix_plays_and_nothing_else() {
        let shown = |e: &GameEvent, occ: f32| { let mut o = Options::default(); let mut h = HudState::default(); let s = Settings { sound_ring: true, captions: true, ..Settings::default() }; o.heard(e, 0, Vec3::ZERO, occ); o.hud(&s, &Camera::default(), 0.0, &mut h); assert_eq!(h.sounds.is_empty(), h.captions.is_empty()); !h.sounds.is_empty() };
        let step = |d: f32| GameEvent::Footstep { actor: 1, pos: Vec3::X * d, surface: Surface::Grass, loud: 1.0 }; let shot = |d: f32| GameEvent::Shot { actor: 1, item: ItemKind::AssaultRifle, muzzle: Vec3::X * d, dir: Vec3::X };
        for occ in [0.0, 0.8] { let mut far = [0.0f32; 2]; for d in 1..700 { let d = d as f32; for (k, e) in [step(d), shot(d)].iter().enumerate() { let a = pal_audio::audible(e, Vec3::ZERO, 0, occ); assert_eq!(shown(e, occ), a > 0.02, "{d} m, loudness {a}"); if a > 0.02 { far[k] = d } } } println!("wall {occ}: last step shown at {} m, last rifle shot at {} m", far[0], far[1]); assert!(far[0] > 5.0 && far[1] > far[0]) }
        println!("wall 0: locker hum to {} m", (1..60).rev().find(|d| pal_audio::locker_audible(Vec3::X * *d as f32, Vec3::ZERO) > EDGE).unwrap_or(0)); let mut o = Options::default(); o.hum(&[vec3(4.0, 0.0, 0.0), vec3(400.0, 0.0, 0.0)], Vec3::ZERO); assert_eq!(o.ring.marks().len(), 1);
        let mut o = Options::default(); for _ in 0..60 { o.ticking(vec3(3.0, 0.0, 0.0), 0.5) } assert_eq!(o.ring.marks().len(), 1);
    }
    #[test] fn engines_of_others_are_marked_while_they_can_be_heard() {
        let car = |id: VehicleId, x: f32, engine: bool| { let pos = Vec3::X * x; VehicleSnapshot { id, kind: VehicleKind::Truck, pos, rot: Quat::IDENTITY, vel: Vec3::ZERO, occupied: true, driver: None, engine, rpm: 0.6, load: 0.7, gear: 1, wheels: Default::default(), airborne: false, brake: false, horn: false, lights: false, wade: 0.0, plane: 0.0, health: 1.0, fuel: 1.0, stage: 0, fuse: None, exhaust: pos, bonnet: pos } }; let marks = |all: &[VehicleSnapshot], own| { let mut o = Options::default(); o.engines(all, own, Vec3::ZERO); o.ring.marks().len() };
        assert_eq!(marks(&[car(1, 12.0, true)], None), 1); assert_eq!(marks(&[car(1, 12.0, true)], Some(1)), 0, "my own"); assert_eq!(marks(&[car(1, 12.0, false)], None), 0, "parked");
        let far = (1..900).rev().find(|d| marks(&[car(1, *d as f32, true)], None) > 0).unwrap_or(0); println!("a truck under load is shown up to {far} m"); assert!(far > 30 && far < 899); for d in 1..900 { let c = car(1, d as f32, true); assert_eq!(marks(&[c], None) > 0, pal_audio::vehicle_audible(&c, Vec3::ZERO) > EDGE, "{d} m") }
        let mut o = Options::default(); let s = Settings { sound_ring: true, captions: true, ..Settings::default() }; let mut h = HudState::default(); o.engines(&[car(1, 12.0, true)], None, Vec3::ZERO); o.hud(&s, &Camera::default(), 0.0, &mut h); assert_eq!((h.sounds.len(), h.sounds[0].threat), (1, 1)); assert!(h.captions[0].0.starts_with("Engine, "), "{:?}", h.captions);
    }
    /// The chosen colour vision and the chosen colour reach the picture: the list of mates is drawn in the colours the table promises.
    #[test] fn mates_are_drawn_in_the_colours_of_the_setting() {
        use pal_input::palette::palette; use pal_ui::soft::{composite, SoftTex}; use pal_core::scene::UiDrawList; let (w, hh) = (1280u32, 832u32);
        for v in [Vision::Normal, Vision::Red, Vision::Green, Vision::Blue] { for chosen in 0..=4u8 { for place in 1..4u8 {
            let mut s = HudState { screen: Screen::Playing, size: vec2(w as f32, hh as f32), scale: 1.0, dt: 1.0 / 60.0, health: 100.0, mouse: vec2(-9.0, -9.0), team: vec![MateHud { name: "Rook".into(), place, health: 80.0, pos: vec3(0.0, 0.0, 60.0), ..Default::default() }], ..Default::default() }; s.settings.mate_colour = chosen;
            let mut ui = pal_ui::Ui::new().0; ui.recolour = crate::game::recolour(v); let mut l = UiDrawList::default(); for _ in 0..60 { ui.frame(&s, &mut l); } let mut im = Image::new(w, hh); im.px.fill([0x8F, 0xA8, 0x90, 255]); composite(&mut im, &l, &SoftTex::default());
            // the stakes stand left of the name in the first line of the list
            let count = |want: [u8; 3]| (320..358).flat_map(|y| (0..120).map(move |x| (y * w + x) as usize)).filter(|i| (0..3).all(|c| im.px[*i][c].abs_diff(want[c]) <= 12)).count();
            let own = if chosen == 0 { place } else { chosen - 1 }; let got = palette(v).mates.map(count); assert!(got[own as usize] >= 20, "{v:?}, setting {chosen}, place {place}: {got:?}"); for (i, n) in got.iter().enumerate() { assert!(i == own as usize || i == 1 || *n < 8, "{v:?}, setting {chosen}, place {place}: also {i}, {got:?}") } } } }
    }
    /// Measured on the drawn picture, through the eyes the set is made for: not on the table of colours.
    #[test] fn colours_stay_apart_on_the_finished_picture() {
        use pal_input::palette::difference; use pal_ui::soft::{composite, SoftTex}; use std::collections::BTreeMap; use pal_core::options::SoundMark; use pal_core::scene::UiDrawList;
        let (w, h) = (1280u32, 832u32); let base = |hp: f32, sh: f32| HudState { screen: Screen::Playing, size: vec2(w as f32, h as f32), scale: 1.0, dt: 1.0 / 60.0, health: hp, shield: sh, mouse: vec2(-9.0, -9.0), ..Default::default() };
        for v in [Vision::Red, Vision::Green, Vision::Blue] {
            let draw = |s: &HudState| -> Image { let mut ui = pal_ui::Ui::new().0; ui.recolour = crate::game::recolour(v); let mut l = UiDrawList::default(); for _ in 0..240 { ui.frame(s, &mut l); } let mut im = Image::new(w, h); im.px.fill([0x8F, 0xA8, 0x90, 255]); composite(&mut im, &l, &SoftTex::default()); im };
            // the most frequent colour among the pixels that one thing alone changes
            let look = |a: &Image, b: &Image, what: &str| -> [u8; 3] { let mut n: BTreeMap<[u8; 3], (u32, [u32; 3])> = BTreeMap::new(); let mut all = 0; for (p, q) in a.px.iter().zip(&b.px) { if (0..3).any(|i| p[i].abs_diff(q[i]) > 24) { all += 1; let e = n.entry([p[0] >> 4, p[1] >> 4, p[2] >> 4]).or_default(); e.0 += 1; for i in 0..3 { e.1[i] += p[i] as u32 } } }
                assert!(all > 60, "{v:?}: {what}: {all} pixels"); let e = n.values().max_by_key(|e| e.0).unwrap(); e.1.map(|x| (x / e.0) as u8) };
            let empty = draw(&base(100.0, 100.0)); let last = base(1.0, 1.0).slots.len() - 1;
            let tiles: Vec<[u8; 3]> = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary].into_iter().map(|r| { let mut s = base(100.0, 100.0); s.slots[last] = SlotView { item: Some(ItemKind::AssaultRifle), rarity: Some(r), count: 30, is_gun: true }; look(&draw(&s), &empty, "a slot") }).collect();
            let mut worst = (9.0f32, 0, 0); for i in 0..5 { for j in 0..i { let d = difference(tiles[i], tiles[j], v); if d < worst.0 { worst = (d, j, i) } } }
            let life = look(&empty, &draw(&base(40.0, 100.0)), "health"); let shield = look(&empty, &draw(&base(100.0, 40.0)), "shield"); let bars = difference(life, shield, v);
            let mark = |t: u8| { let mut s = base(100.0, 100.0); s.sounds = vec![SoundMark { angle: 0.6, strength: 1.0, level: 0, threat: t }]; look(&draw(&s), &empty, "a mark") }; let (calm, near, foe) = (mark(0), mark(1), mark(2)); let marks = difference(foe, calm, v).min(difference(foe, near, v));
            println!("{v:?}: rarities {:.3} (steps {} and {}) health/shield {bars:.3} shot/other marks {marks:.3}; tiles {tiles:?} health {life:?} shield {shield:?} marks {calm:?} {near:?} {foe:?}", worst.0, worst.1, worst.2);
            assert!(worst.0 >= 0.12 && bars >= 0.12 && marks >= 0.12, "{v:?}: rarities {worst:?}, bars {bars}, marks {marks}");
        }
    }
    #[test] fn a_newcomer_reads_that_it_is_easier_and_his_choice_is_noticed() {
        let (mut o, mut p, mut i) = new(); o.act(OptAction::Page(TABS.iter().position(|t| *t == Tab::Of(Page::Match)).unwrap() as u8), &mut p, &mut i);
        let row = |o: &Options, p: &Prefs, i: &Input| o.view(p, i).rows.into_iter().find(|r| r.id == it("skill")).unwrap();
        let usual = row(&o, &p, &i).help; o.easier = true; let r = row(&o, &p, &i); assert_eq!((r.value.as_str(), r.help), ("Normal", EASIER)); assert_ne!(usual, EASIER);
        o.act(OptAction::Reset(it("skill")), &mut p, &mut i); assert!(!o.chose_opponents, "going back to how the game came is no choice");
        o.act(OptAction::Choose(it("skill"), 1), &mut p, &mut i); assert!(o.chose_opponents);
    }
    #[test] fn every_option_has_a_row_and_works() {
        let (mut o, mut p, mut i) = new(); let mut seen = 0;
        for n in 0..TABS.len() { o.act(OptAction::Page(n as u8), &mut p, &mut i); for r in o.view(&p, &i).rows { if r.id >= HEADS { continue } seen += 1; let was = r.value.clone(); let get = |p: &Prefs, i: &Input, o: &Options| o.view(p, i).rows.into_iter().find(|x| x.id == r.id).unwrap();
            let by = if matches!(r.control, OptControl::Slider(t) if t > 0.99) || matches!(r.control, OptControl::Choice(n, v, _) if v as usize + 1 == n.len()) || matches!(r.control, OptControl::Switch(true)) { -1 } else { 1 }; o.act(OptAction::Step(r.id, by), &mut p, &mut i); if o.ask.is_some() { o.act(OptAction::Answer(0), &mut p, &mut i) } let now = get(&p, &i, &o); assert!(now.value != was && now.changed, "{} did not move", r.label);
            o.act(OptAction::Reset(r.id), &mut p, &mut i); if o.ask.is_some() { o.act(OptAction::Answer(0), &mut p, &mut i) } assert!(!get(&p, &i, &o).changed, "{}", r.label) } }
        assert_eq!(seen, ITEMS.iter().filter(|x| !o.hidden(x)).count()); assert_eq!(p, Prefs::default());
    }
    /// As the game starts it, on one display: the Graphics page once went out empty because all its rows were held back.
    #[test] fn no_page_is_empty_for_the_player() {
        let (mut o, mut p, mut i) = (Options::default(), Prefs::default(), Input::new());
        for (n, tab) in TABS.iter().enumerate() { o.act(OptAction::Page(n as u8), &mut p, &mut i); let rows = o.view(&p, &i).rows.into_iter().filter(|r| r.id < HEADS || r.id >= KEYS).count(); assert!(rows > 0, "page {n} {tab:?} is empty") }
        o.act(OptAction::Page(0), &mut p, &mut i); let g = o.view(&p, &i).rows; for want in ["graphics_level", "shadows", "grass", "frame_limit"] { let on_graphics = g.iter().any(|r| r.id == it(want)); let item = &ITEMS[it(want) as usize]; assert!(on_graphics || item.page != Page::Graphics, "{want} is missing") }
    }
    #[test] fn a_shared_or_missing_button_stays_marked_until_it_is_solved() {
        let (mut o, mut p, mut i) = new(); let note = |o: &Options, p: &Prefs, i: &Input, a: Act| o.view(p, i).rows.into_iter().find(|r| r.id == id(a)).unwrap().value;
        for t in [4, 5] { o.act(OptAction::Page(t), &mut p, &mut i); assert!(o.view(&p, &i).rows.iter().filter(|r| matches!(r.control, OptControl::Keys(_))).all(|r| r.value.is_empty()), "as the game comes, nothing is marked") }
        o.act(OptAction::Page(4), &mut p, &mut i); o.act(OptAction::Listen(id(Act::Jump), 0), &mut p, &mut i); let f = Btn::key("KeyF").unwrap(); i.button(f, true); i.button(f, false); o.listen(&mut p, &mut i); o.act(OptAction::Answer(2), &mut p, &mut i);
        assert!(note(&o, &p, &i, Act::Jump).contains(Act::Pickaxe.label()) && note(&o, &p, &i, Act::Pickaxe).contains(Act::Jump.label()));
        o.act(OptAction::Reset(id(Act::Jump)), &mut p, &mut i); assert!(note(&o, &p, &i, Act::Jump).is_empty() && note(&o, &p, &i, Act::Pickaxe).is_empty());
        for s in 0..2 { o.act(OptAction::Clear(id(Act::Pickaxe), s), &mut p, &mut i) } assert_eq!(note(&o, &p, &i, Act::Pickaxe), "No button"); o.act(OptAction::ResetPage, &mut p, &mut i); assert!(p == Prefs::default());
    }
    #[test] fn a_key_is_rebound_asked_about_and_reset() {
        let (mut o, mut p, mut i) = new(); let key = |s: &str| Btn::key(s).unwrap(); let press = |o: &mut Options, p: &mut Prefs, i: &mut Input, b: Btn| { i.button(b, true); i.button(b, false); o.listen(p, i) }; let on = |p: &Prefs, a| p.binds.slots(a, Device::Keys)[0];
        o.act(OptAction::Page(4), &mut p, &mut i); assert_eq!(o.tab(), Tab::Keys); o.act(OptAction::Listen(id(Act::Jump), 0), &mut p, &mut i); assert!(o.view(&p, &i).listening.is_some()); press(&mut o, &mut p, &mut i, key("KeyP")); assert_eq!(on(&p, Act::Jump), Some(key("KeyP")));
        // taken by the pickaxe: nothing changes until the player answers
        o.act(OptAction::Listen(id(Act::Jump), 0), &mut p, &mut i); press(&mut o, &mut p, &mut i, key("KeyF")); let v = o.view(&p, &i); assert_eq!(v.question.unwrap().answers.len(), 4); assert_eq!(on(&p, Act::Jump), Some(key("KeyP")));
        o.act(OptAction::Answer(0), &mut p, &mut i); assert_eq!(on(&p, Act::Jump), Some(key("KeyF"))); assert_eq!(on(&p, Act::Pickaxe), Some(key("KeyP"))); assert!(o.view(&p, &i).question.is_none());
        // Esc leaves everything alone
        o.act(OptAction::Listen(id(Act::Fire), 0), &mut p, &mut i); let was = p.clone(); press(&mut o, &mut p, &mut i, key("Escape")); assert!(p == was && !o.close(&mut p, &mut i));
        for b in [Btn::Mouse(4), Btn::WheelUp] { o.act(OptAction::Listen(id(Act::Reload), 1), &mut p, &mut i); press(&mut o, &mut p, &mut i, b); if o.ask.is_some() { o.act(OptAction::Answer(1), &mut p, &mut i) } assert_eq!(p.binds.slots(Act::Reload, Device::Keys)[1], Some(b)) }
        o.act(OptAction::ResetPage, &mut p, &mut i); assert!(p == Prefs::default());
    }
    #[test] fn a_new_display_goes_back_unless_it_is_kept() {
        let (mut o, mut p, mut i) = new(); let f = it("fullscreen"); assert!(p.base.fullscreen); o.act(OptAction::Step(f, -1), &mut p, &mut i); assert!(!p.base.fullscreen); assert_eq!(o.view(&p, &i).question.unwrap().answers, ["Keep it", "Go back"]);
        // nothing else answers meanwhile, and after ten seconds it is as before
        o.act(OptAction::Step(f, 1), &mut p, &mut i); assert!(!p.base.fullscreen); for _ in 0..590 { o.update(1.0 / 60.0, 60.0, 9.0, &mut p) } assert!(!p.base.fullscreen); for _ in 0..20 { o.update(1.0 / 60.0, 60.0, 9.0, &mut p) } assert!(p.base.fullscreen && o.ask.is_none());
        o.act(OptAction::Step(f, -1), &mut p, &mut i); o.act(OptAction::Answer(0), &mut p, &mut i); for _ in 0..900 { o.update(1.0 / 60.0, 60.0, 9.0, &mut p) } assert!(!p.base.fullscreen); o.act(OptAction::Step(f, 1), &mut p, &mut i); assert!(o.close(&mut p, &mut i) && !p.base.fullscreen);
    }
    #[test] fn reset_everything_asks_first_and_takes_the_keys_too() { let (mut o, mut p, mut i) = new(); p.base.sens = 2.0; p.pad.sens = 2.0; p.binds.set(Act::Jump, Device::Pad, &[Btn::Pad(pal_input::PadBtn::L3)]); p.binds.set(Act::Jump, Device::Keys, &[Btn::Mouse(4)]); let was = p.clone(); o.act(OptAction::ResetAll, &mut p, &mut i); assert_eq!(p, was); o.act(OptAction::Answer(0), &mut p, &mut i); assert_eq!(p, Prefs::default()) }
    #[test] fn search_finds_options_and_keys() { let (mut o, mut p, mut i) = new(); o.act(OptAction::Search(true), &mut p, &mut i); assert!(o.typing() && o.view(&p, &i).rows.is_empty()); o.typed("shadx\u{8}"); let v = o.view(&p, &i); assert!(v.rows.iter().any(|r| r.label == "Shadows")); for _ in 0..9 { o.typed("\u{8}") } o.typed("Jump"); assert!(o.view(&p, &i).rows.iter().any(|r| r.id == id(Act::Jump))); assert!(o.close(&mut p, &mut i) && !o.typing()) }
    #[test] fn a_limit_the_display_cannot_show_is_not_offered() { let (mut o, mut p, mut i) = new(); o.refresh = 60.0; let f = it("frame_limit"); p.base.frame_limit = 60; o.act(OptAction::Step(f, 1), &mut p, &mut i); assert_eq!(p.base.frame_limit, 0); o.act(OptAction::Choose(f, 2), &mut p, &mut i); assert_eq!(p.base.frame_limit, 0); p.base.vsync = false; o.act(OptAction::Choose(f, 2), &mut p, &mut i); assert_eq!(p.base.frame_limit, 120) }
    /// The real interface with nothing but Tab, the arrows and Enter: every page opens, every row can be focused and moved, and the way out works.
    #[test] fn keys_alone_reach_everything_and_leave() {
        use pal_ui::{Nav, Ui}; let (mut o, mut p, mut i) = new(); let mut ui = Ui::new().0; let mut dl = pal_core::scene::UiDrawList::default(); let mut h = HudState { screen: Screen::Settings, size: vec2(1920.0, 1200.0), scale: 2.0, dt: 1.0 / 30.0, mouse: vec2(-9.0, -9.0), ..Default::default() };
        let mut go = |n: Option<Nav>, o: &mut Options, p: &mut Prefs, i: &mut Input| { let mut all = vec![]; if let Some(n) = n { ui.nav(n) } for _ in 0..2 { h.options = o.view(p, i); for a in ui.frame(&h, &mut dl) { if let UiAction::Opt(a) = a { o.act(a, p, i) } all.push(a) } } (all, ui.option_focus()) };
        for _ in 0..40 { go(None, &mut o, &mut p, &mut i); }
        // once round with Enter on whatever has the focus: pages open, a question or a wait for a key is left with Esc (the app sends Cancel)
        let (mut pages, mut left) = (std::collections::BTreeSet::new(), false);
        for _ in 0..140 { go(Some(Nav::Next), &mut o, &mut p, &mut i); let a = go(Some(Nav::Accept), &mut o, &mut p, &mut i).0; left |= a.contains(&UiAction::Back); pages.insert(o.page); if o.typing() || o.ask.is_some() || o.view(&p, &i).listening.is_some() { o.close(&mut p, &mut i); go(None, &mut o, &mut p, &mut i); } }
        assert_eq!(pages.len(), TABS.len(), "{pages:?}"); assert!(left, "Done was never reached");
        for n in 0..TABS.len() { o.act(OptAction::Page(n as u8), &mut p, &mut i); let want: std::collections::BTreeSet<u16> = o.view(&p, &i).rows.iter().filter(|r| r.control != OptControl::Heading).map(|r| r.id).collect(); let mut got = std::collections::BTreeSet::new(); let mut moved = 0;
            for _ in 0..want.len() * 3 + 40 { if let (_, Some((id, _))) = go(Some(Nav::Next), &mut o, &mut p, &mut i) { if want.contains(&id) && got.insert(id) { let was = p.clone(); go(Some(Nav::Right), &mut o, &mut p, &mut i); if p == was { go(Some(Nav::Left), &mut o, &mut p, &mut i); } moved += (p != was) as u32; if o.ask.is_some() { o.close(&mut p, &mut i); go(None, &mut o, &mut p, &mut i); } } } }
            assert_eq!(got, want, "page {n}"); if n != 4 { assert!(moved > 0, "page {n}") } }
    }
    #[test] fn nonsense_from_the_interface_is_harmless() { let (mut o, mut p, mut i) = new(); for a in [OptAction::Page(200), OptAction::Set(60_000, 0.5), OptAction::Set(0, f32::NAN), OptAction::Step(60_000, 1), OptAction::Step(0, 0), OptAction::Choose(0, 200), OptAction::Listen(60_000, 9), OptAction::Listen(1000, 9), OptAction::Clear(1000, 9), OptAction::Answer(9), OptAction::Reset(499), OptAction::Cancel] { o.act(a, &mut p, &mut i); let _ = o.view(&p, &i); } }
}
