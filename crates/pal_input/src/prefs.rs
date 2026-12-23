//! All player options: one table drives the file, the limits and the settings pages.
//!
//! The file is `key = value` lines with a version. Old files are read as they are; unknown lines survive a save, broken values fall back
//! one by one, and nothing in a damaged file can lock the player out of the menus.
use crate::{actions::*, keys::*, stick::Curve};
use pal_core::{Settings, Vision};

pub const VERSION: u32 = 2;
/// Per action: false = hold, true = press once to start and again to stop.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Modes { pub aim: bool, pub sprint: bool, pub crouch: bool, pub edit: bool }
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct PadPrefs { pub sens: f32, /// relative to `sens`
    pub ads: f32, pub scope: f32, pub build: f32, pub invert_y: bool, pub curve: Curve, /// extra turn speed after holding the stick at the rim, 0..1
    pub boost: f32, pub inner_l: f32, pub inner_r: f32, pub outer: f32, pub trigger: f32, pub rumble: f32, /// 0 = off
    pub aim_help: f32, pub auto_sprint: bool }
impl Default for PadPrefs { fn default() -> Self { PadPrefs { sens: 1.0, ads: 0.6, scope: 0.45, build: 1.25, invert_y: false, curve: Curve::Steady, boost: 0.4, inner_l: 0.12, inner_r: 0.10, outer: 0.04, trigger: 0.30, rumble: 0.8, aim_help: 0.6, auto_sprint: false } } }
#[derive(Clone, PartialEq, Debug)]
pub struct Prefs { /// what the other crates read
    pub base: Settings, pub binds: Bindings, pub pad: PadPrefs, pub key_modes: Modes, pub pad_modes: Modes, /// keyboard piece keys place at once; pad piece buttons always do
    pub quick_place: bool, /// letting go of fire while editing confirms the edit
    pub edit_release: bool, /// lines this version does not know, kept for the program that wrote them (the app's own keys arrive here too)
    pub extra: Vec<(String, String)> }
impl Default for Prefs { fn default() -> Self { Prefs { base: Settings::default(), binds: Bindings::default(), pad: PadPrefs::default(), key_modes: Modes { aim: false, sprint: false, crouch: true, edit: true }, pad_modes: Modes { aim: false, sprint: true, crouch: true, edit: true }, quick_place: false, edit_release: false, extra: vec![] } } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page { Controls, Controller, Video, Sound, Access }
impl Page { pub const ALL: [Page; 5] = [Page::Controls, Page::Controller, Page::Video, Page::Sound, Page::Access]; pub fn label(self) -> &'static str { ["Keyboard and mouse", "Controller", "Picture", "Sound", "Accessibility"][self as usize] } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Unit { /// two decimals
    Plain, /// value times 100, "%"
    Percent, Degrees }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Slider { lo: f32, hi: f32, step: f32, unit: Unit }, Toggle, Choice(&'static [&'static str]) }
/// One option. Values travel as f32: a toggle is 0 or 1, a choice is its index.
pub struct Item { /// key in the file and in `Edit::Set`
    pub id: &'static str, pub page: Page, pub label: &'static str, pub help: &'static str, pub kind: Kind, /// what a file may contain; can be wider than the slider
    pub limits: (f32, f32), get: fn(&Prefs) -> f32, set: fn(&mut Prefs, f32) }
impl Item {
    pub fn get(&self, p: &Prefs) -> f32 { (self.get)(p) }
    pub fn default(&self) -> f32 { (self.get)(&Prefs::default()) }
    pub fn is_default(&self, p: &Prefs) -> bool { (self.get(p) - self.default()).abs() < 1e-4 }
    /// Any number is safe: clamped to the limits, not-a-number becomes the default.
    pub fn set(&self, p: &mut Prefs, v: f32) { let v = if v.is_finite() { v.clamp(self.limits.0, self.limits.1) } else { self.default() }; (self.set)(p, v) }
    /// One step left or right for keys and pads: sliders stop at their ends, toggles and choices go round.
    pub fn nudge(&self, p: &mut Prefs, dir: i32) { let v = self.get(p); let n = match self.kind { Kind::Slider { lo, hi, step, .. } => (((v / step).round() + dir as f32) * step).clamp(lo, hi), Kind::Toggle => 1.0 - v, Kind::Choice(c) => (v as i32 + dir).rem_euclid(c.len() as i32) as f32 }; self.set(p, n) }
    /// Value as shown to the player.
    pub fn text(&self, v: f32) -> String { match self.kind { Kind::Slider { unit: Unit::Plain, .. } => format!("{v:.2}"), Kind::Slider { unit: Unit::Percent, .. } => format!("{}%", (v * 100.0).round() as i32), Kind::Slider { unit: Unit::Degrees, .. } => format!("{}°", v.round() as i32), Kind::Toggle => if v > 0.5 { "On" } else { "Off" }.into(), Kind::Choice(c) => c.get(v as usize).copied().unwrap_or("?").into() } }
    fn write(&self, v: f32) -> String { match self.kind { Kind::Slider { .. } => format!("{v}"), Kind::Toggle => (v > 0.5).to_string(), Kind::Choice(c) => c.get(v as usize).map_or(String::new(), |s| s.replace(' ', "_").to_lowercase()) } }
    fn read(&self, s: &str) -> Option<f32> {
        match self.kind { Kind::Slider { .. } => s.parse().ok().filter(|v: &f32| v.is_finite()), Kind::Toggle => match s.to_ascii_lowercase().as_str() { "true" | "1" | "on" | "yes" => Some(1.0), "false" | "0" | "off" | "no" => Some(0.0), _ => None },
            Kind::Choice(c) => c.iter().position(|n| n.replace(' ', "_").eq_ignore_ascii_case(s)).map(|i| i as f32) }
    }
}
const HOLD: Kind = Kind::Choice(&["Hold", "Toggle"]);
const VISION: Kind = Kind::Choice(&["Standard", "Red-weak", "Green-weak", "Blue-weak"]);
const fn sl(lo: f32, hi: f32, step: f32, unit: Unit) -> Kind { Kind::Slider { lo, hi, step, unit } }
macro_rules! items { ($($id:literal $page:ident $label:literal $help:literal $kind:expr, $limits:expr, |$p:ident| $get:expr, |$v:ident| $set:expr;)*) => {
    pub static ITEMS: &[Item] = &[$(Item { id: $id, page: Page::$page, label: $label, help: $help, kind: $kind, limits: $limits, get: |$p| $get as f32, set: |$p, $v| $set }),*]; } }
const SW: (f32, f32) = (0.0, 1.0);
use Unit::*;
items! {
    "sensitivity" Controls "Look speed" "How far the view turns when the mouse moves." sl(0.1, 3.0, 0.05, Plain), (0.05, 5.0), |p| p.base.sens, |v| p.base.sens = v;
    "ads_sensitivity" Controls "Aim speed" "Look speed while aiming, compared with normal looking." sl(0.1, 2.0, 0.05, Plain), (0.05, 3.0), |p| p.base.ads_sens, |v| p.base.ads_sens = v;
    "scope_sensitivity" Controls "Scope speed" "Look speed through a scope." sl(0.1, 2.0, 0.05, Plain), (0.05, 3.0), |p| p.base.scope_sens, |v| p.base.scope_sens = v;
    "build_sensitivity" Controls "Building speed" "Look speed while building and editing. Higher turns faster between walls." sl(0.1, 3.0, 0.05, Plain), (0.05, 5.0), |p| p.base.build_sens, |v| p.base.build_sens = v;
    "invert_y" Controls "Invert mouse up/down" "Moving the mouse forward looks down." Kind::Toggle, SW, |p| p.base.invert_y as u8, |v| p.base.invert_y = v > 0.5;
    "turbo_build" Controls "Keep placing" "Hold the button to keep placing pieces." Kind::Toggle, SW, |p| p.base.turbo_build as u8, |v| p.base.turbo_build = v > 0.5;
    "quick_place" Controls "Piece keys place" "A piece key places at once instead of only choosing the piece." Kind::Toggle, SW, |p| p.quick_place as u8, |v| p.quick_place = v > 0.5;
    "edit_on_release" Controls "Confirm edit on release" "Letting go after marking tiles finishes the edit. Also for controllers." Kind::Toggle, SW, |p| p.edit_release as u8, |v| p.edit_release = v > 0.5;
    "aim_mode" Controls "Aim" "Hold the button, or press once to start and again to stop." HOLD, SW, |p| p.key_modes.aim as u8, |v| p.key_modes.aim = v > 0.5;
    "sprint_mode" Controls "Sprint" "Hold the button, or press once to start and again to stop." HOLD, SW, |p| p.key_modes.sprint as u8, |v| p.key_modes.sprint = v > 0.5;
    "crouch_mode" Controls "Crouch" "Hold the button, or press once to start and again to stop." HOLD, SW, |p| p.key_modes.crouch as u8, |v| p.key_modes.crouch = v > 0.5;
    "edit_mode" Controls "Edit" "Hold: letting go of the key confirms. Toggle: press again to confirm." HOLD, SW, |p| p.key_modes.edit as u8, |v| p.key_modes.edit = v > 0.5;

    "pad_sensitivity" Controller "Look speed" "How fast the right stick turns the view." sl(0.2, 3.0, 0.05, Plain), (0.1, 5.0), |p| p.pad.sens, |v| p.pad.sens = v;
    "pad_ads_sensitivity" Controller "Aim speed" "Stick speed while aiming, compared with normal looking." sl(0.1, 2.0, 0.05, Plain), (0.05, 3.0), |p| p.pad.ads, |v| p.pad.ads = v;
    "pad_scope_sensitivity" Controller "Scope speed" "Stick speed through a scope." sl(0.1, 2.0, 0.05, Plain), (0.05, 3.0), |p| p.pad.scope, |v| p.pad.scope = v;
    "pad_build_sensitivity" Controller "Building speed" "Stick speed while building and editing." sl(0.2, 3.0, 0.05, Plain), (0.1, 5.0), |p| p.pad.build, |v| p.pad.build = v;
    "pad_curve" Controller "Stick response" "Steady and Fine are calmer near the middle, for small corrections." Kind::Choice(Curve::NAMES), (0.0, 2.0), |p| p.pad.curve as u8, |v| p.pad.curve = Curve::from_index(v as usize);
    "pad_boost" Controller "Turn boost" "Extra turning speed while the stick is held all the way over." sl(0.0, 1.0, 0.05, Percent), SW, |p| p.pad.boost, |v| p.pad.boost = v;
    "pad_invert_y" Controller "Invert stick up/down" "Pushing the right stick forward looks down." Kind::Toggle, SW, |p| p.pad.invert_y as u8, |v| p.pad.invert_y = v > 0.5;
    "pad_deadzone_move" Controller "Left stick dead zone" "Raise it if you walk without touching the stick." sl(0.0, 0.4, 0.01, Percent), (0.0, 0.6), |p| p.pad.inner_l, |v| p.pad.inner_l = v;
    "pad_deadzone_look" Controller "Right stick dead zone" "Raise it if the view drifts without touching the stick." sl(0.0, 0.4, 0.01, Percent), (0.0, 0.6), |p| p.pad.inner_r, |v| p.pad.inner_r = v;
    "pad_deadzone_outer" Controller "Outer dead zone" "Raise it if a worn stick no longer reaches full speed." sl(0.0, 0.3, 0.01, Percent), (0.0, 0.4), |p| p.pad.outer, |v| p.pad.outer = v;
    "pad_trigger" Controller "Trigger point" "How far a trigger must be pulled before it counts." sl(0.05, 0.9, 0.05, Percent), (0.02, 0.95), |p| p.pad.trigger, |v| p.pad.trigger = v;
    "pad_aim_help" Controller "Aim help" "Slows the stick near opponents you can see. It never aims for you. 0% is off." sl(0.0, 1.0, 0.05, Percent), SW, |p| p.pad.aim_help, |v| p.pad.aim_help = v;
    "pad_rumble" Controller "Rumble" "Strength of vibration. 0% is off." sl(0.0, 1.0, 0.05, Percent), SW, |p| p.pad.rumble, |v| p.pad.rumble = v;
    "pad_auto_sprint" Controller "Always sprint" "Sprint whenever the left stick is pushed fully forward." Kind::Toggle, SW, |p| p.pad.auto_sprint as u8, |v| p.pad.auto_sprint = v > 0.5;
    "pad_aim_mode" Controller "Aim" "Hold the button, or press once to start and again to stop." HOLD, SW, |p| p.pad_modes.aim as u8, |v| p.pad_modes.aim = v > 0.5;
    "pad_sprint_mode" Controller "Sprint" "Hold the button, or press once to start and again to stop." HOLD, SW, |p| p.pad_modes.sprint as u8, |v| p.pad_modes.sprint = v > 0.5;
    "pad_crouch_mode" Controller "Crouch" "Hold the button, or press once to start and again to stop." HOLD, SW, |p| p.pad_modes.crouch as u8, |v| p.pad_modes.crouch = v > 0.5;
    "pad_edit_mode" Controller "Edit" "Hold: letting go of the button confirms. Toggle: press again to confirm." HOLD, SW, |p| p.pad_modes.edit as u8, |v| p.pad_modes.edit = v > 0.5;

    "fov" Video "Field of view" "How much of the world fits on the screen." sl(65.0, 100.0, 1.0, Degrees), (60.0, 110.0), |p| p.base.fov, |v| p.base.fov = v;
    "render_scale" Video "Render resolution" "Lower is faster, higher is sharper." sl(0.4, 1.0, 0.01, Percent), (0.4, 1.0), |p| p.base.render_scale, |v| p.base.render_scale = v;
    "dynamic_resolution" Video "Dynamic resolution" "Lowers detail for a moment to keep movement smooth." Kind::Toggle, SW, |p| p.base.dynamic_res as u8, |v| p.base.dynamic_res = v > 0.5;
    "show_fps" Video "Show frame rate" "A small counter in the corner." Kind::Toggle, SW, |p| p.base.show_fps as u8, |v| p.base.show_fps = v > 0.5;

    "volume" Sound "Effects volume" "Everything except music." sl(0.0, 1.0, 0.01, Percent), SW, |p| p.base.volume, |v| p.base.volume = v;
    "music" Sound "Music volume" "Menu and match music." sl(0.0, 1.0, 0.01, Percent), SW, |p| p.base.music, |v| p.base.music = v;

    "sound_ring" Access "Sound directions" "Marks around the crosshair show where shots, steps and lockers are heard." Kind::Toggle, SW, |p| p.base.sound_ring as u8, |v| p.base.sound_ring = v > 0.5;
    "captions" Access "Captions" "Important sounds as text, with direction and distance." Kind::Toggle, SW, |p| p.base.captions as u8, |v| p.base.captions = v > 0.5;
    "colour_vision" Access "Colour vision" "Changes the colours of opponents, rarities and the Squall." VISION, (0.0, 3.0), |p| p.base.vision as u8, |v| p.base.vision = [Vision::Normal, Vision::Red, Vision::Green, Vision::Blue][(v as usize).min(3)];
    "interface_scale" Access "Interface size" "Size of text, bars and buttons." sl(0.8, 1.3, 0.05, Percent), (0.8, 1.3), |p| p.base.ui_scale, |v| p.base.ui_scale = v;
    "camera_shake" Access "Camera shake" "Shaking, rolling and dips of the view. Weapon recoil is not changed." sl(0.0, 1.0, 0.05, Percent), SW, |p| p.base.shake, |v| p.base.shake = v;
    "reduced_motion" Access "Calm interface" "No sliding or pulsing in menus and on the HUD." Kind::Toggle, SW, |p| p.base.reduced_motion as u8, |v| p.base.reduced_motion = v > 0.5;
}
pub fn item(id: &str) -> Option<&'static Item> { ITEMS.iter().find(|i| i.id == id) }

/// What a settings page asks for. Collect them from the UI and give them to `Prefs::apply`.
#[derive(Clone, PartialEq, Debug)]
pub enum Edit { Set(&'static str, f32), ResetItem(&'static str), ResetPage(Page), /// start listening for a button: the app calls `Input::begin_capture`
    Listen { act: Act, device: Device, slot: usize }, Bind { act: Act, slot: usize, btn: Btn, how: Resolve }, Clear { act: Act, device: Device, slot: usize }, ResetAct { act: Act, device: Device }, ResetBinds(Device) }

/// What was noticed while reading a file. Nothing here is fatal.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Report { /// 1 for files from before versions
    pub version: u32, pub problems: Vec<String> }
impl Prefs {
    /// Err is a sentence for the player; nothing changed then.
    pub fn apply(&mut self, e: &Edit, f: Family) -> Result<(), String> {
        match *e {
            Edit::Set(id, v) => { if let Some(i) = item(id) { i.set(self, v) } } Edit::ResetItem(id) => { if let Some(i) = item(id) { i.set(self, i.default()) } } Edit::ResetPage(p) => for i in ITEMS.iter().filter(|i| i.page == p) { i.set(self, i.default()) },
            Edit::Listen { .. } => {} Edit::Bind { act, slot, btn, how } => return self.binds.assign(act, slot, btn, how, f), Edit::Clear { act, device, slot } => return self.binds.clear(act, device, slot),
            Edit::ResetAct { act, device } => self.binds.reset(act, device), Edit::ResetBinds(d) => self.binds.reset_all(d),
        } Ok(())
    }
    /// Take over values another part of the program changed (`UiAction::SetSettings`), limits applied.
    pub fn set_base(&mut self, s: Settings) { self.base = s; for i in ITEMS { let v = i.get(self); i.set(self, v) } }
    /// Damaged text is fine: bytes that are not text are replaced, not refused.
    pub fn parse_bytes(b: &[u8]) -> (Prefs, Report) { Prefs::parse(&String::from_utf8_lossy(b)) }
    pub fn parse(t: &str) -> (Prefs, Report) {
        let mut p = Prefs::default(); let mut r = Report { version: 1, ..Default::default() }; let say = |r: &mut Report, m: String| if r.problems.len() < 32 { r.problems.push(m) };
        for line in t.trim_start_matches('\u{feff}').lines() {
            let line = line.split('#').next().unwrap_or("").trim(); if line.is_empty() { continue } let Some((k, v)) = line.split_once('=') else { say(&mut r, format!("not a setting: {}", clip(line))); continue }; let (k, v) = (k.trim(), v.trim());
            if k == "version" { match v.parse() { Ok(n) => { r.version = n; if n > VERSION { say(&mut r, format!("written by a newer version ({n}); unknown lines are kept")) } } Err(_) => say(&mut r, "version is not a number".into()) } }
            else if let Some(i) = item(k) { match i.read(v) { Some(x) => { if x < i.limits.0 || x > i.limits.1 { say(&mut r, format!("{k} = {} is out of range", clip(v))) } i.set(&mut p, x) } None => say(&mut r, format!("{k} = {} is not understood, default kept", clip(v))) } }
            else if let Some((d, a)) = k.strip_prefix("bind.").map(|a| (Device::Keys, a)).or_else(|| k.strip_prefix("pad.").map(|a| (Device::Pad, a))) {
                let Some(a) = Act::parse(a) else { keep(&mut p.extra, k, v); continue };
                let mut b = vec![]; let mut bad = false; for n in v.split(',').map(str::trim).filter(|n| !n.is_empty()) { match if d == Device::Pad { Btn::parse_pad(n) } else { Btn::parse(n) } { Some(x) => b.push(x), None => { bad = true; say(&mut r, format!("{k}: no button called {}", clip(n))) } } }
                // A line that names only unknown buttons is damage, an empty line is a choice.
                if !(bad && b.is_empty()) { p.binds.set(a, d, &b) }
            } else { keep(&mut p.extra, k, v) }
        }
        p.binds.repair(); (p, r)
    }
    pub fn text(&self) -> String {
        let mut o = format!("# PALISADE settings. Safe to edit while the game is closed; delete to restore defaults.\nversion = {VERSION}\n"); let mut page = None;
        for i in ITEMS { if page != Some(i.page) { page = Some(i.page); o += &format!("\n# {}\n", i.page.label()) } o += &format!("{} = {}\n", i.id, i.write(i.get(self))) }
        for (d, pre, head) in [(Device::Keys, "bind", "Keys: at most two, comma separated, e.g. KeyW, Space, ShiftLeft, Mouse1, WheelUp"), (Device::Pad, "pad", "Controller buttons by position: South, East, West, North, L1, R1, L2, R2, L3, R3, Up, Down, Left, Right, Menu, View")] {
            o += &format!("\n# {head}\n"); for a in ACTS.iter().filter(|a| a.layers(d) != 0) { o += &format!("{pre}.{} = {}\n", a.name(), self.binds.on(*a, d).map(|b| b.name()).collect::<Vec<_>>().join(", ")) }
        }
        if !self.extra.is_empty() { o += "\n# Other\n"; for (k, v) in &self.extra { o += &format!("{k} = {v}\n") } } o
    }
    /// A line this crate does not know, e.g. the app's `fullscreen`.
    pub fn extra(&self, k: &str) -> Option<&str> { self.extra.iter().rev().find(|e| e.0 == k).map(|e| e.1.as_str()) }
    pub fn set_extra(&mut self, k: &str, v: &str) { keep(&mut self.extra, k, v) }
}
fn clip(s: &str) -> String { s.chars().take(40).collect() }
fn keep(x: &mut Vec<(String, String)>, k: &str, v: &str) { let v: String = v.chars().filter(|c| !c.is_control() && *c != '#').take(256).collect(); match x.iter_mut().find(|e| e.0 == k) { Some(e) => e.1 = v, None => if x.len() < 64 && !k.is_empty() && k.len() <= 64 { x.push((k.into(), v)) } } }

#[cfg(test)]
mod t { use super::*; use pal_core::math::Rng;
    /// Written by the first version of the game, shortened.
    const OLD: &str = "# PALISADE settings.\nsensitivity = 1.7\nads_sensitivity = 0.7\nfov = 92\nvolume = 0.8\nmusic = 0.5\nrender_scale = 0.67\ndynamic_resolution = true\ninvert_y = true\nturbo_build = false\nshow_fps = false\noutfit = 3\nfullscreen = false\nwindow = 1440x900\n\nbind.Jump = Mouse3\nbind.Crouch = ControlLeft, KeyC, KeyN\nbind.Drop = \n";
    #[test] fn old_files_keep_everything() {
        let (p, r) = Prefs::parse(OLD); assert_eq!(r, Report { version: 1, problems: vec![] }); assert_eq!((p.base.sens, p.base.fov, p.base.invert_y, p.base.turbo_build), (1.7, 92.0, true, false));
        assert_eq!(p.binds.slots(Act::Jump, Device::Keys), [Some(Btn::Mouse(3)), None]); assert_eq!(p.binds.on(Act::Crouch, Device::Keys).count(), 2); assert_eq!(p.binds.on(Act::Drop, Device::Keys).count(), 0, "unbound on purpose"); assert_eq!(p.binds.slots(Act::Fire, Device::Pad), Bindings::default().slots(Act::Fire, Device::Pad));
        assert_eq!((p.extra("outfit"), p.extra("fullscreen"), p.extra("window")), (Some("3"), Some("false"), Some("1440x900"))); let (q, r) = Prefs::parse(&p.text()); assert_eq!(q, p); assert_eq!(r.version, VERSION);
    }
    #[test] fn every_option_round_trips() {
        let mut p = Prefs::default(); for i in ITEMS { let v = match i.kind { Kind::Slider { lo, hi, step, .. } => { assert!(lo >= i.limits.0 && hi <= i.limits.1 && step > 0.0); if (i.default() - lo).abs() < 1e-6 { hi } else { lo } } Kind::Toggle => 1.0 - i.default(), Kind::Choice(c) => { assert_eq!(i.limits.1 as usize, c.len() - 1); ((i.default() as usize + 1) % c.len()) as f32 } }; i.set(&mut p, v); assert!(!i.is_default(&p), "{}", i.id) }
        p.binds.set(Act::Jump, Device::Pad, &[Btn::Pad(PadBtn::Paddle1), Btn::Pad(PadBtn::South)]); p.set_extra("from_the_future", "7, 8"); let (q, r) = Prefs::parse(&p.text()); assert_eq!(q, p); assert!(r.problems.is_empty());
        for g in Page::ALL { p.apply(&Edit::ResetPage(g), Family::Letters).unwrap() } p.apply(&Edit::ResetBinds(Device::Pad), Family::Letters).unwrap(); p.extra.clear(); assert_eq!(p, Prefs::default());
    }
    #[test] fn texts_fit_the_page() { for i in ITEMS { assert!(i.label.chars().count() < 25, "{}", i.label); assert!(i.help.chars().count() < 90, "{}", i.help); assert_eq!(ITEMS.iter().filter(|o| o.id == i.id).count(), 1); assert_eq!(ITEMS.iter().filter(|o| o.page == i.page && o.label == i.label).count(), 1); assert!(!i.text(i.default()).is_empty()) } }
    #[test] fn broken_values_fall_back_one_by_one() {
        let (p, r) = Prefs::parse("version = banana\nsensitivity = NaN\nfov = 900\nvolume = loud\ncamera_shake = -4\ncolour_vision = plaid\nbind.Menu =\nbind.Fire = Blorp\npad.MenuAccept = Nope\nnonsense\n= 4\ncaptions = ON"); let d = Prefs::default();
        assert_eq!((p.base.sens, p.base.fov, p.base.volume, p.base.shake, p.base.vision), (d.base.sens, 110.0, d.base.volume, 0.0, Vision::Normal)); assert!(p.base.captions); assert_eq!(p.binds, d.binds); assert!(r.problems.len() >= 8, "{:?}", r.problems);
        let (p, r) = Prefs::parse("version = 9\nhologram_mode = 3"); assert_eq!(r.version, 9); assert!(p.text().contains("hologram_mode = 3") && r.problems.len() == 1);
    }
    #[test] fn noise_never_breaks_it() {
        let base = Prefs::default().text().into_bytes(); let mut r = Rng::new(11);
        for _ in 0..3000 { let mut b = base.clone(); for _ in 0..r.below(40) + 1 { if b.is_empty() { break } let i = r.below(b.len()); match r.below(3) { 0 => b[i] = r.u32() as u8, 1 => { b.remove(i); } _ => b.truncate(i.max(1)) } }
            let (p, _) = Prefs::parse_bytes(&b); for i in ITEMS { let v = i.get(&p); assert!(v >= i.limits.0 && v <= i.limits.1) } for a in ACTS { for d in [Device::Keys, Device::Pad] { assert!(!a.essential() || p.binds.on(*a, d).count() > 0) } } let (q, _) = Prefs::parse(&p.text()); assert_eq!(q, p) }
    }
    #[test] fn nudge_moves_and_stops() { let mut p = Prefs::default(); let i = item("interface_scale").unwrap(); for _ in 0..50 { i.nudge(&mut p, 1) } assert_eq!(i.text(i.get(&p)), "130%"); i.nudge(&mut p, -1); assert!((p.base.ui_scale - 1.25).abs() < 1e-5); let c = item("colour_vision").unwrap(); c.nudge(&mut p, -1); assert_eq!(p.base.vision, Vision::Blue); c.nudge(&mut p, 1); assert_eq!(p.base.vision, Vision::Normal); i.set(&mut p, f32::NAN); assert_eq!(p.base.ui_scale, 1.0) }
}
