//! All player options: one table drives the file, the limits and the settings pages.
//!
//! The file is `key = value` lines with a version. Old files are read as they are; unknown lines survive a save, broken values fall back
//! one by one, and nothing in a damaged file can lock the player out of the menus.
use crate::{actions::*, keys::*, stick::Curve};
use pal_core::{Level, Settings, Vision};

pub const VERSION: u32 = 3;
/// First version in which High draws with our own upscaler.
const OWN_UPSCALER: u32 = 3;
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
pub struct Prefs { pub run_default: bool, /// what the other crates read
    pub base: Settings, pub binds: Bindings, pub pad: PadPrefs, pub key_modes: Modes, pub pad_modes: Modes, /// keyboard piece keys place at once; pad piece buttons always do
    pub quick_place: bool, /// letting go of fire while editing confirms the edit
    pub edit_release: bool, /// lines this version does not know, kept for the program that wrote them (the app's own keys arrive here too)
    pub extra: Vec<(String, String)> }
impl Default for Prefs { fn default() -> Self { Prefs { run_default: true, base: Settings::default(), binds: Bindings::default(), pad: PadPrefs::default(), key_modes: Modes { aim: false, sprint: false, crouch: true, edit: true }, pad_modes: Modes { aim: false, sprint: true, crouch: true, edit: true }, quick_place: false, edit_release: false, extra: vec![] } } }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page { Controls, Controller, Video, Sound, Access, Graphics, Building, Interface, Match }
impl Page { /// the pages of the first version; use [`Page::LIST`]
    pub const ALL: [Page; 5] = [Page::Controls, Page::Controller, Page::Video, Page::Sound, Page::Access];
    /// Every page in the order shown.
    pub const LIST: &'static [Page] = &[Page::Graphics, Page::Video, Page::Sound, Page::Controls, Page::Controller, Page::Building, Page::Interface, Page::Access, Page::Match];
    pub fn label(self) -> &'static str { ["Mouse and keyboard", "Controller", "Display", "Sound", "Accessibility", "Graphics", "Building", "Interface", "Match"][self as usize] } }
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Unit { /// two decimals
    Plain, /// value times 100, "%"
    Percent, Degrees, /// a whole number
    Count, /// a whole number of metres, "m"
    Metres }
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
    pub fn text(&self, v: f32) -> String { match self.kind { Kind::Slider { unit: Unit::Plain, .. } => format!("{v:.2}"), Kind::Slider { unit: Unit::Percent, .. } => format!("{}%", (v * 100.0).round() as i32), Kind::Slider { unit: Unit::Degrees, .. } => format!("{}°", v.round() as i32), Kind::Slider { unit: Unit::Count, .. } => format!("{}", v.round() as i32), Kind::Slider { unit: Unit::Metres, .. } => format!("{} m", v.round() as i32), Kind::Toggle => if v > 0.5 { "On" } else { "Off" }.into(), Kind::Choice(c) => c.get(v as usize).copied().unwrap_or("?").into() } }
    fn write(&self, v: f32) -> String { match self.kind { Kind::Slider { .. } => format!("{v}"), Kind::Toggle => (v > 0.5).to_string(), Kind::Choice(c) => c.get(v as usize).map_or(String::new(), |s| s.replace(' ', "_").to_lowercase()) } }
    fn read(&self, s: &str) -> Option<f32> {
        match self.kind { Kind::Slider { .. } => s.parse().ok().filter(|v: &f32| v.is_finite()), Kind::Toggle => match s.to_ascii_lowercase().as_str() { "true" | "1" | "on" | "yes" => Some(1.0), "false" | "0" | "off" | "no" => Some(0.0), _ => None },
            Kind::Choice(c) => c.iter().position(|n| n.replace(' ', "_").eq_ignore_ascii_case(s)).or_else(|| match s { "true" | "sharp" => Some(1), "false" | "soft" => Some(0), _ => None }).map(|i| i as f32) } // a switch that became a choice; the upscaler's names until 24 Dec
    }
}
const HOLD: Kind = Kind::Choice(&["Hold", "Toggle"]);
const STEPS: Kind = Kind::Choice(&["Low", "Medium", "High", "Ultra"]);
const THREE: Kind = Kind::Choice(&["Low", "High", "Ultra"]);
/// Pictures a second for each step of the frame limit, 0 = none.
pub const FRAME_LIMITS: [u16; 4] = [30, 60, 120, 0];
/// `Settings::skill` for each step.
pub const SKILLS: [f32; 4] = [0.2, 0.5, 0.75, 1.0];
fn nearest(v: f32) -> usize { let mut b = 0; for (i, s) in SKILLS.iter().enumerate() { if (s - v).abs() < (SKILLS[b] - v).abs() { b = i } } b }
const MATES: Kind = Kind::Choice(&["Each their own", "Amber", "Blue", "Violet", "Pink"]);
const VISION: Kind = Kind::Choice(&["Standard", "Red-weak", "Green-weak", "Blue-weak"]);
const fn sl(lo: f32, hi: f32, step: f32, unit: Unit) -> Kind { Kind::Slider { lo, hi, step, unit } }
macro_rules! items { ($($id:literal $page:ident $label:literal $help:literal $kind:expr, $limits:expr, |$p:ident| $get:expr, |$v:ident| $set:expr;)*) => {
    pub static ITEMS: &[Item] = &[$(Item { id: $id, page: Page::$page, label: $label, help: $help, kind: $kind, limits: $limits, get: |$p| $get as f32, set: |$p, $v| $set }),*]; } }
const SW: (f32, f32) = (0.0, 1.0);
use Unit::*;
items! {
    // first of all: the lines below it in the file say what differs from the level
    "graphics_level" Graphics "Level" "Sets the rows below and the resolution. Opponents are drawn equally far on all." Kind::Choice(&["Low", "Medium", "High", "Ultra", "Custom"]), (0.0, 4.0), |p| p.base.level().map_or(4, |l| l as u8), |v| p.base = { let mut b = p.base; if let Some(l) = Level::ALL.get(v as usize) { b.set_level(*l) } b };
    "render_scale" Video "Resolution" "Share of the display's resolution that is drawn. Decides most about sharpness and speed." sl(0.5, 1.0, 0.01, Percent), (0.5, 1.0), |p| p.base.render_scale, |v| p.base.render_scale = v;
    "dynamic_resolution" Video "Dynamic resolution" "Draws fewer pixels for a moment when a frame would come too late." Kind::Toggle, SW, |p| p.base.dynamic_res as u8, |v| p.base.dynamic_res = v > 0.5;
    "upscaler" Graphics "Upscaling" "Fast takes less time per frame." Kind::Choice(&["Fast", "Standard"]), SW, |p| p.base.quality.upscaler, |v| p.base.quality.upscaler = v as u8;
    "detail" Graphics "Distant detail" "How far away houses keep their fine shapes and small clutter is drawn." STEPS, (0.0, 3.0), |p| p.base.quality.detail, |v| p.base.quality.detail = v as u8;
    "shadows" Graphics "Shadows" "Sharpness and softness of shadows. Their reach never changes." THREE, (0.0, 2.0), |p| p.base.quality.shadows, |v| p.base.quality.shadows = v as u8;
    "grass" Graphics "Grass" "Number of blades. Grass never hides a player, not even one who crouches." STEPS, (0.0, 3.0), |p| p.base.quality.grass, |v| p.base.quality.grass = v as u8;
    "textures" Graphics "Textures" "Fineness of surfaces close up. Soft needs much less memory. From the next start on." Kind::Choice(&["Soft", "Sharp"]), SW, |p| p.base.quality.textures, |v| p.base.quality.textures = v as u8;
    "effects" Graphics "Effects" "Sparks, dust and lights. Smoke that hides somebody stays the same." STEPS, (0.0, 3.0), |p| p.base.quality.effects, |v| p.base.quality.effects = v as u8;
    "ambient_shading" Graphics "Contact shading" "Soft darkness in corners and under things." THREE, (0.0, 2.0), |p| p.base.quality.ambient, |v| p.base.quality.ambient = v as u8;
    "water" Graphics "Water" "Rich mirrors the clouds and adds small waves and glitter." Kind::Choice(&["Plain", "Rich"]), SW, |p| p.base.quality.water, |v| p.base.quality.water = v as u8;
    "sky" Graphics "Drifting clouds" "Whether the clouds glide along or move on in small steps." Kind::Choice(&["In steps", "Smooth"]), SW, |p| p.base.quality.sky, |v| p.base.quality.sky = v as u8;
    "glow" Graphics "Glow" "Light around bright things. A matter of taste." Kind::Toggle, SW, |p| p.base.quality.glow as u8, |v| p.base.quality.glow = v > 0.5;
    "dark_corners" Graphics "Darker corners" "Dims the edges of the picture a little. A matter of taste." Kind::Toggle, SW, |p| p.base.quality.vignette as u8, |v| p.base.quality.vignette = v > 0.5;
    "sharpness" Graphics "Sharpening" "Crisper edges after scaling. 100% is the designed look." sl(0.0, 2.0, 0.1, Percent), (0.0, 2.0), |p| p.base.quality.sharpness, |v| p.base.quality.sharpness = v;

    "fullscreen" Video "Full screen" "Fills the display. Off opens a window you can resize." Kind::Toggle, SW, |p| p.base.fullscreen as u8, |v| p.base.fullscreen = v > 0.5;
    "display" Video "Display" "Where the game is shown in full screen." Kind::Choice(&["Current", "First", "Second", "Third", "Fourth"]), (0.0, 4.0), |p| p.base.display, |v| p.base.display = v as u8;
    "vsync" Video "Vertical sync" "Waits for the display, so pictures never tear." Kind::Toggle, SW, |p| p.base.vsync as u8, |v| p.base.vsync = v > 0.5;
    "frame_limit" Video "Frame limit" "Most pictures a second. 30 keeps a laptop cool and saves battery." Kind::Choice(&["30", "60", "120", "No limit"]), (0.0, 3.0), |p| FRAME_LIMITS.iter().position(|f| *f == p.base.frame_limit).unwrap_or(3), |v| p.base.frame_limit = FRAME_LIMITS[(v as usize).min(3)];
    "brightness" Video "Brightness" "Brightens or darkens the middle tones. 100% is the designed look." sl(0.5, 1.5, 0.05, Percent), (0.5, 1.5), |p| p.base.quality.brightness, |v| p.base.quality.brightness = v;
    "fov" Video "Field of view" "How wide you see, in degrees. Aiming and scopes narrow the view from there." sl(65.0, 100.0, 1.0, Degrees), (60.0, 110.0), |p| p.base.fov, |v| p.base.fov = v;

    "master_volume" Sound "Overall volume" "Everything together." sl(0.0, 1.0, 0.01, Percent), SW, |p| p.base.master, |v| p.base.master = v;
    "volume" Sound "Sound effects" "Shots, steps, building, vehicles." sl(0.0, 1.0, 0.01, Percent), SW, |p| p.base.volume, |v| p.base.volume = v;
    "music" Sound "Music" "Menu and match music." sl(0.0, 1.0, 0.01, Percent), SW, |p| p.base.music, |v| p.base.music = v;
    "interface_volume" Sound "Interface" "Buttons, menus and pickup sounds." sl(0.0, 1.0, 0.01, Percent), SW, |p| p.base.interface_volume, |v| p.base.interface_volume = v;
    "ambience_volume" Sound "Surroundings" "Wind, sea, birds and the roar of the Squall. Its warning stays loud." sl(0.2, 1.0, 0.01, Percent), (0.2, 1.0), |p| p.base.ambience, |v| p.base.ambience = v;
    "unfocused_volume" Sound "Sound in the background" "What is left of the sound while you use another program." sl(0.0, 1.0, 0.05, Percent), SW, |p| p.base.unfocused, |v| p.base.unfocused = v;

    "sensitivity" Controls "Look speed" "How far the view turns when the mouse moves." sl(0.1, 3.0, 0.05, Plain), (0.05, 5.0), |p| p.base.sens, |v| p.base.sens = v;
    "ads_sensitivity" Controls "Aim speed" "Look speed while aiming, compared with normal looking." sl(0.1, 2.0, 0.05, Plain), (0.05, 3.0), |p| p.base.ads_sens, |v| p.base.ads_sens = v;
    "scope_sensitivity" Controls "Scope speed" "Look speed through a scope." sl(0.1, 2.0, 0.05, Plain), (0.05, 3.0), |p| p.base.scope_sens, |v| p.base.scope_sens = v;
    "invert_y" Controls "Invert mouse up/down" "Moving the mouse forward looks down." Kind::Toggle, SW, |p| p.base.invert_y as u8, |v| p.base.invert_y = v > 0.5;
    "aim_mode" Controls "Aim" "Hold the button, or press once to start and again to stop." HOLD, SW, |p| p.key_modes.aim as u8, |v| p.key_modes.aim = v > 0.5;
    "run_default" Controls "Run by default" "Sprint when moving forward on foot. Vehicle boost still needs the sprint button." Kind::Toggle, SW, |p| p.run_default as u8, |v| p.run_default = v > 0.5;
    "sprint_mode" Controls "Sprint" "Hold the button, or press once to start and again to stop." HOLD, SW, |p| p.key_modes.sprint as u8, |v| p.key_modes.sprint = v > 0.5;
    "crouch_mode" Controls "Crouch" "In toggle mode, tap to crouch or stand. Hold while sprinting to slide." HOLD, SW, |p| p.key_modes.crouch as u8, |v| p.key_modes.crouch = v > 0.5;

    "pad_sensitivity" Controller "Look speed" "How fast the right stick turns the view." sl(0.2, 3.0, 0.05, Plain), (0.1, 5.0), |p| p.pad.sens, |v| p.pad.sens = v;
    "pad_ads_sensitivity" Controller "Aim speed" "Stick speed while aiming, compared with normal looking." sl(0.1, 2.0, 0.05, Plain), (0.05, 3.0), |p| p.pad.ads, |v| p.pad.ads = v;
    "pad_scope_sensitivity" Controller "Scope speed" "Stick speed through a scope." sl(0.1, 2.0, 0.05, Plain), (0.05, 3.0), |p| p.pad.scope, |v| p.pad.scope = v;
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

    "turbo_build" Building "Keep placing" "Hold the button to keep placing pieces." Kind::Toggle, SW, |p| p.base.turbo_build as u8, |v| p.base.turbo_build = v > 0.5;
    "quick_place" Building "Piece keys place" "A piece key places at once instead of only choosing the piece." Kind::Toggle, SW, |p| p.quick_place as u8, |v| p.quick_place = v > 0.5;
    "edit_on_release" Building "Confirm edit on release" "Letting go after marking tiles finishes the edit. Also for controllers." Kind::Toggle, SW, |p| p.edit_release as u8, |v| p.edit_release = v > 0.5;
    "edit_mode" Building "Editing with keyboard" "Hold: letting go of the key confirms. Toggle: press again to confirm." HOLD, SW, |p| p.key_modes.edit as u8, |v| p.key_modes.edit = v > 0.5;
    "pad_edit_mode" Building "Editing with controller" "Hold: letting go of the button confirms. Toggle: press again to confirm." HOLD, SW, |p| p.pad_modes.edit as u8, |v| p.pad_modes.edit = v > 0.5;
    "build_sensitivity" Building "Mouse speed" "Look speed while building and editing. Higher turns faster between walls." sl(0.1, 3.0, 0.05, Plain), (0.05, 5.0), |p| p.base.build_sens, |v| p.base.build_sens = v;
    "pad_build_sensitivity" Building "Stick speed" "Stick speed while building and editing." sl(0.2, 3.0, 0.05, Plain), (0.1, 5.0), |p| p.pad.build, |v| p.pad.build = v;

    "interface_scale" Interface "Interface size" "Size of text, bars and buttons." sl(0.8, 1.3, 0.05, Percent), (0.8, 1.3), |p| p.base.ui_scale, |v| p.base.ui_scale = v;
    "show_fps" Video "Frame counter" "Detailed adds the average, the slowest 1 % and frame times of the last ten seconds." Kind::Choice(&["Off", "Rate", "Detailed"]), (0.0, 2.0), |p| p.base.show_fps as u8 + (p.base.show_fps && p.base.fps_detail) as u8, |v| { p.base.show_fps = v > 0.5; p.base.fps_detail = v > 1.5 };
    "minimap_turns" Interface "Turning map" "The small map turns with you, so that ahead is up. Otherwise north is up." Kind::Toggle, SW, |p| p.base.minimap_turns as u8, |v| p.base.minimap_turns = v > 0.5;
    "minimap_range" Interface "Small map range" "From you to the edge of the small map." sl(80.0, 250.0, 10.0, Metres), (50.0, 400.0), |p| p.base.minimap_range, |v| p.base.minimap_range = v;
    "newcomer_hints" Interface "Hints for new players" "One short hint at a time in your first three matches, with your own keys." Kind::Toggle, SW, |p| p.base.hints as u8, |v| p.base.hints = v > 0.5;
    "reduced_motion" Access "Calm interface" "No sliding or pulsing in menus and on the HUD." Kind::Toggle, SW, |p| p.base.reduced_motion as u8, |v| p.base.reduced_motion = v > 0.5;

    "sound_ring" Access "Sound directions" "Marks around the crosshair show where shots, steps, engines and lockers are heard." Kind::Toggle, SW, |p| p.base.sound_ring as u8, |v| p.base.sound_ring = v > 0.5;
    "captions" Access "Captions" "Important sounds as text, with direction and distance." Kind::Toggle, SW, |p| p.base.captions as u8, |v| p.base.captions = v > 0.5;
    "colour_vision" Access "Colour vision" "Other colours for opponents, rarities, health and the Squall on the HUD and the map." VISION, (0.0, 3.0), |p| p.base.vision as u8, |v| p.base.vision = [Vision::Normal, Vision::Red, Vision::Green, Vision::Blue][(v as usize).min(3)];
    "team_colour" Access "Team mates" "One colour for all your mates, or each their own. Their stakes always tell them apart." MATES, (0.0, 4.0), |p| p.base.mate_colour, |v| p.base.mate_colour = v as u8;
    "camera_shake" Access "Camera shake" "Shaking, rolling and dips of the view. Weapon recoil is not changed." sl(0.0, 1.0, 0.05, Percent), SW, |p| p.base.shake, |v| p.base.shake = v;

    "players" Match "Players" "People in a match against the computer, you among them. Counts from the next match." sl(10.0, 50.0, 1.0, Count), (2.0, 100.0), |p| p.base.players, |v| p.base.players = v.round() as u8;
    "skill" Match "Opponents" "How well they aim, build and look after themselves. Counts from the next match." Kind::Choice(&["Easy", "Normal", "Hard", "Expert"]), (0.0, 3.0), |p| nearest(p.base.skill), |v| p.base.skill = SKILLS[(v as usize).min(3)];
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
        if r.version < OWN_UPSCALER { p.old_high(t) } p.binds.repair(); (p, r)
    }
    /// Until version 2 High was Apple's upscaler at 0.67. Who had exactly that gets the High of today; whoever changed a row keeps what he chose.
    fn old_high(&mut self, t: &str) {
        let says = |k: &str| t.lines().filter_map(|l| l.split('#').next()?.split_once('=')).filter(|l| l.0.trim() == k).last().map(|l| l.1.trim());
        let named = says("graphics_level").and_then(|v| item("graphics_level")?.read(v)).and_then(|v| Level::ALL.get(v as usize)); let b = &mut self.base;
        // a row that is missing had the value of the old High, unless the file names another level
        if named.map_or(true, |l| *l == Level::High) { if says("upscaler").is_none() { b.quality.upscaler = 1 } if says("render_scale").is_none() { b.render_scale = 0.67 } }
        let old = pal_core::Quality { upscaler: 1, ..Level::High.quality() }; if b.quality.steps() == old.steps() && (b.render_scale - 0.67).abs() < 1e-3 { b.set_level(Level::High) }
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
    /// Asking for a switch that is an option by now (older versions kept "fullscreen" here) gives the option.
    pub fn extra(&self, k: &str) -> Option<&str> { if let Some(i) = item(k).filter(|i| matches!(i.kind, Kind::Toggle)) { return Some(if i.get(self) > 0.5 { "true" } else { "false" }) } self.extra.iter().rev().find(|e| e.0 == k).map(|e| e.1.as_str()) }
    /// A key that is an option sets the option, so that no key is ever written twice.
    pub fn set_extra(&mut self, k: &str, v: &str) { if let Some(i) = item(k) { if let Some(v) = i.read(v) { i.set(self, v) } return } keep(&mut self.extra, k, v) }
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
        assert_eq!((p.extra("outfit"), p.base.fullscreen, p.extra("window")), (Some("3"), false, Some("1440x900"))); assert_eq!(p.base.level(), Some(pal_core::Level::High)); let (q, r) = Prefs::parse(&p.text()); assert_eq!(q, p); assert_eq!(r.version, VERSION);
    }
    #[test] fn every_option_round_trips() {
        let mut p = Prefs::default(); for i in ITEMS { let v = match i.kind { Kind::Slider { lo, hi, step, .. } => { assert!(lo >= i.limits.0 && hi <= i.limits.1 && step > 0.0); if (i.default() - lo).abs() < 1e-6 { hi } else { lo } } Kind::Toggle => 1.0 - i.default(), Kind::Choice(c) => { assert_eq!(i.limits.1 as usize, c.len() - 1); ((i.default() as usize + 1) % c.len()) as f32 } }; i.set(&mut p, v); assert!(!i.is_default(&p), "{}", i.id) }
        p.binds.set(Act::Jump, Device::Pad, &[Btn::Pad(PadBtn::Paddle1), Btn::Pad(PadBtn::South)]); p.set_extra("from_the_future", "7, 8"); let (q, r) = Prefs::parse(&p.text()); assert_eq!(q, p); assert!(r.problems.is_empty());
        for &g in Page::LIST { p.apply(&Edit::ResetPage(g), Family::Letters).unwrap() } p.apply(&Edit::ResetBinds(Device::Pad), Family::Letters).unwrap(); p.extra.clear(); assert_eq!(p, Prefs::default());
    }
    #[test] fn levels_set_everything_and_custom_is_kept() {
        let l = item("graphics_level").unwrap(); let mut p = Prefs::default(); assert_eq!(l.text(l.get(&p)), "High"); p.base.quality.brightness = 1.3;
        for i in 0..4 { l.set(&mut p, i as f32); assert_eq!(l.get(&p), i as f32); let (q, r) = Prefs::parse(&p.text()); assert!(q == p && r.problems.is_empty()); assert_eq!(p.base.quality.brightness, 1.3) }
        item("shadows").unwrap().set(&mut p, 0.0); assert_eq!(l.text(l.get(&p)), "Custom"); let was = p.clone(); l.set(&mut p, 4.0); assert_eq!(p, was); assert_eq!(Prefs::parse(&p.text()).0, was);
    }
    #[test] fn every_graphics_item_changes_what_the_renderer_reads() { for i in ITEMS.iter().filter(|i| i.page == Page::Graphics && !["graphics_level", "render_scale", "dynamic_resolution"].contains(&i.id)) { let mut p = Prefs::default(); let mut seen = vec![]; let n = match i.kind { Kind::Choice(c) => c.len(), _ => 2 }; for v in 0..n { i.set(&mut p, v as f32); let t = p.base.quality.tuning(); assert!(!seen.contains(&t), "{}: step {v} changes nothing", i.id); seen.push(t) } } }
    #[test] fn a_key_that_became_an_option_is_never_written_twice() { for on in ["true", "false"] { let (mut p, _) = Prefs::parse(&format!("fullscreen = {on}")); assert_eq!(p.extra("fullscreen"), Some(on)); let other = if on == "true" { "false" } else { "true" }; p.set_extra("fullscreen", other); assert_eq!((p.extra("fullscreen"), p.base.fullscreen, p.text().matches("fullscreen = ").count()), (Some(other), other == "true", 1)); assert_eq!(Prefs::parse(&p.text()).0, p); p.set_extra("fullscreen", "maybe"); assert_eq!(p.extra("fullscreen"), Some(other)) } }
    #[test] fn a_file_without_an_option_loads_with_its_default() {
        for i in ITEMS.iter().filter(|i| i.id != "graphics_level") {
            let mut p = Prefs::default(); i.set(&mut p, if i.default() > (i.limits.0 + i.limits.1) * 0.5 { i.limits.0 } else { i.limits.1 }); assert!(p != Prefs::default(), "{} changes nothing", i.id);
            let line = format!("{} = ", i.id); let t = p.text(); assert_eq!(t.lines().filter(|l| l.starts_with(&line)).count(), 1, "{}", i.id);
            let old: String = t.lines().filter(|l| !l.starts_with(&line)).map(|l| format!("{l}\n")).collect(); let (q, r) = Prefs::parse(&old); assert_eq!(i.get(&q), i.default(), "{}", i.id); assert!(r.problems.is_empty(), "{}: {:?}", i.id, r.problems);
        }
    }
    #[test] fn yesterdays_high_becomes_todays() {
        let level = |t: &str| Prefs::parse(t).0.base; let today = Prefs::default(); let old = today.text().replace(&format!("version = {VERSION}"), "version = 2").replace(&format!("render_scale = {}", today.base.render_scale), "render_scale = 0.67").replace("upscaler = fast", "upscaler = sharp"); assert!(old.contains("version = 2") && old.contains("render_scale = 0.67") && old.contains("upscaler = sharp"));
        assert_eq!(level(&old), today.base, "the same High as a new player's"); assert_eq!(level("render_scale = 0.67\nfov = 92\n").level(), Some(Level::High), "a file from before there were rows");
        let bright = level(&old.replace("brightness = 1", "brightness = 1.2")); assert!(bright.level() == Some(Level::High) && bright.quality.brightness == 1.2, "taste stays");
        let grass = level(&old.replace("\ngrass = high", "\ngrass = low")); if old.contains("\ngrass = high") { assert!(grass.level().is_none() && grass.quality.upscaler == 1 && grass.render_scale == 0.67, "his own choice stays") }
        let own = level(&old.replace("render_scale = 0.67", "render_scale = 0.8")); assert!(own.level().is_none() && own.render_scale == 0.8 && own.quality.upscaler == 1);
        let now = today.text().replace(&format!("render_scale = {}", today.base.render_scale), "render_scale = 0.67").replace("upscaler = fast", "upscaler = standard"); assert_eq!(level(&now).render_scale, 0.67, "chosen today stays");
        for short in ["", "fov = 92", "version = 2\ngraphics_level = high", "graphics_level = custom"] { assert_eq!(level(short).level(), Some(Level::High), "{short:?}") }
        for (name, l) in [("low", Level::Low), ("medium", Level::Medium), ("ultra", Level::Ultra)] { assert_eq!(level(&format!("graphics_level = {name} # by hand")).level(), Some(l)) }
        for l in [Level::Low, Level::Medium, Level::Ultra] { let mut p = Prefs::default(); p.base.set_level(l); assert_eq!(level(&p.text().replace(&format!("version = {VERSION}"), "version = 2")).level(), Some(l)) }
    }
    /// Every row of the file moved away from its default, keys and buttons changed: a file of version 2 comes through the new version whole.
    #[test] fn a_file_of_version_2_loses_nothing() {
        let mut p = Prefs::default(); for i in ITEMS.iter().filter(|i| i.id != "graphics_level") { let (lo, hi) = i.limits; let d = i.default(); let v = match i.kind { Kind::Slider { .. } => if (hi - d) > (d - lo) { d + (hi - d) * 0.5 } else { lo + (d - lo) * 0.5 }, _ => if d > lo { d - 1.0 } else { d + 1.0 } }; i.set(&mut p, v) }
        p.binds.set(Act::Jump, Device::Keys, &[Btn::Mouse(3)]); p.binds.set(Act::Jump, Device::Pad, &[Btn::parse_pad("L3").expect("a button")]); p.set_extra("outfit", "3"); p.set_extra("hologram", "7");
        let older = |t: &str| t.replace(&format!("version = {VERSION}"), "version = 2").replace("upscaler = fast", "upscaler = soft").replace("upscaler = standard", "upscaler = sharp"); let old = older(&p.text()); assert!(old.contains("version = 2") && !old.contains("upscaler = fast") && !old.contains("upscaler = standard"));
        let (a, r) = Prefs::parse(&old); assert_eq!((r.version, r.problems), (2, vec![])); let (b, r) = Prefs::parse(&a.text()); assert_eq!((r.version, r.problems), (VERSION, vec![])); assert_eq!(a, b);
        for i in ITEMS { assert!((i.get(&p) - i.get(&b)).abs() < 1e-3, "{}: {} became {}", i.id, i.get(&p), i.get(&b)); assert!(i.id == "graphics_level" || i.get(&b) != i.default(), "{} was not moved", i.id) }
        assert_eq!(b.binds, p.binds); assert_eq!((b.extra("outfit"), b.extra("hologram")), (Some("3"), Some("7")));
        // each level, with keys and sound changed: only the old High moves
        for l in Level::ALL { let mut q = p.clone(); q.base.set_level(l); let mut want = q.clone(); if l == Level::High { q.base.quality.upscaler = 1; q.base.render_scale = 0.67; want.base.set_level(Level::High) } assert_eq!(Prefs::parse(&older(&q.text())).0, want, "{l:?}") }
        // several rows changed by hand stay, the old upscaler and the old resolution with them
        let mut q = p.clone(); q.base.set_level(Level::High); q.base.quality.upscaler = 1; q.base.render_scale = 0.67; q.base.quality.grass = 0; q.base.quality.shadows = 2; assert_eq!(Prefs::parse(&older(&q.text())).0, q);
    }
    #[test] fn upscaler_keeps_its_old_names() {
        for (old, step) in [("soft", 0), ("sharp", 1), ("fast", 0), ("standard", 1)] { let (p, _) = Prefs::parse(&format!("upscaler = {old}\ntextures = soft\n")); assert_eq!((p.base.quality.upscaler, p.base.quality.textures), (step, 0), "{old}") }
        let mut p = Prefs::default(); p.base.set_level(Level::Medium); let t = p.text().replace("upscaler = fast", "upscaler = soft"); assert!(t.contains("upscaler = soft")); assert_eq!(Prefs::parse(&t).0.base.level(), Some(Level::Medium), "nobody's level becomes Custom");
    }
    #[test] fn every_page_has_options() { for p in Page::LIST { assert!(ITEMS.iter().any(|i| i.page == *p), "{}", p.label()) } assert!(ITEMS.iter().all(|i| Page::LIST.contains(&i.page))) }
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
