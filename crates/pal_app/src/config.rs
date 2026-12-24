//! The player's settings file. Options and controls are read, checked and written by pal_input; this adds what only the application knows:
//! outfit, window size, what suits this machine. Unknown lines survive, damaged ones fall back to their defaults.
use pal_core::{recommend, Fill, Level, MatchMode, Settings, PLACES};
use pal_input::Prefs;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub struct Config { pub prefs: Prefs, /// the last mode played, and what happens with the places after the player's own
    pub mode: MatchMode, pub fill: [Fill; PLACES - 1], pub outfit: u8, /// no settings file yet: the first start on this machine
    pub first: bool, pub window: (u32, u32) }
impl Default for Config { fn default() -> Self { Config { prefs: Prefs::default(), mode: MatchMode::default(), fill: [Fill::Bot; PLACES - 1], outfit: 0, first: false, window: (1440, 900) } } }
impl Config {
    pub fn load(p: &PathBuf) -> Config {
        match std::fs::read(p) {
            Ok(b) => Config::parse(&b),
            Err(e) => { if e.kind() != std::io::ErrorKind::NotFound { crate::warn!("config", "cannot read settings: {e}") } Config { first: e.kind() == std::io::ErrorKind::NotFound, ..Default::default() } }
        }
    }
    pub fn parse(b: &[u8]) -> Config {
        let (prefs, report) = Prefs::parse_bytes(b); for p in &report.problems { crate::warn!("config", "settings: {p}") } let mut c = Config { prefs, ..Default::default() };
        if let Some(n) = c.prefs.extra("outfit").and_then(|v| v.parse::<u8>().ok()) { c.outfit = n % pal_character::OUTFITS_READY.max(1) as u8 }
        if let Some(mode) = c.prefs.extra("mode").and_then(MatchMode::parse) { c.mode = mode }
        if let Some(words) = c.prefs.extra("places") { c.fill = crate::connect::home::parse_fill(words) }
        if let Some((w, h)) = c.prefs.extra("window").and_then(|v| v.split_once('x')) { if let (Ok(w), Ok(h)) = (w.parse::<u32>(), h.parse::<u32>()) { c.window = (w.clamp(960, 7680), h.clamp(600, 4320)) } } c
    }
    pub fn text(&self) -> String { let mut p = self.prefs.clone(); p.set_extra("outfit", &self.outfit.to_string()); p.set_extra("mode", self.mode.key()); p.set_extra("places", &crate::connect::home::fill_text(&self.fill)); p.set_extra("window", &format!("{}x{}", self.window.0, self.window.1)); p.text() }
    /// Tests, benchmarks and scripts measure the game as it comes, whatever picture and match the player has chosen.
    pub fn for_automation(mut self) -> Config { let d = Settings::default(); let b = &mut self.prefs.base; b.quality = d.quality; b.vsync = d.vsync; b.frame_limit = d.frame_limit; b.display = d.display; b.players = d.players; b.skill = d.skill; b.ui_scale = d.ui_scale; b.vision = d.vision; b.minimap_turns = d.minimap_turns; b.minimap_range = d.minimap_range; self.mode = MatchMode::default(); self.fill = [Fill::Bot; PLACES - 1]; self.first = false; self }
    pub fn save(&self, p: &PathBuf) { if let Err(e) = crate::paths::write_atomic(p, self.text().as_bytes()) { crate::warn!("config", "cannot save settings: {e}") } }
}
/// The graphics level meant for this machine, by its chip and memory.
pub fn best_level() -> Level { let (chip, gb) = machine(); recommend(&chip, gb) }
#[cfg(target_os = "macos")]
fn machine() -> (String, f32) {
    let ask = |k: &str| std::process::Command::new("/usr/sbin/sysctl").args(["-n", k]).output().ok().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    (ask("machdep.cpu.brand_string"), ask("hw.memsize").parse::<f64>().map_or(0.0, |b| (b / 1073741824.0) as f32))
}
#[cfg(not(target_os = "macos"))]
fn machine() -> (String, f32) { (String::new(), 0.0) }
#[cfg(test)]
mod t { use super::*; use pal_input::{Act, Btn, Device};
    #[test] fn round_trip_and_damage() {
        let mut c = Config::default(); c.prefs.base.sens = 1.7; c.prefs.binds.set(Act::Jump, Device::Keys, &[Btn::Mouse(3)]); c.prefs.base.fullscreen = false; c.outfit = 1; let d = Config::parse(c.text().as_bytes());
        assert_eq!((d.outfit, d.prefs.base.fullscreen, d.window), (1, false, c.window)); assert_eq!(d.prefs.base, c.prefs.base); assert_eq!(d.prefs.binds, c.prefs.binds); assert_eq!(Config::parse(d.text().as_bytes()), d);
        let d = Config::parse(b"sensitivity = NaN\nbind.Menu =\nwindow = 3x4\nnonsense\nvolume = loud\nkeep.me = 5\n\xff\xfe"); assert!(d.prefs.base.sens.is_finite()); assert!(d.prefs.binds.on(Act::Menu, Device::Keys).next().is_some()); assert_eq!(d.window, (960, 600)); assert!(d.text().contains("keep.me = 5"));
    } }
