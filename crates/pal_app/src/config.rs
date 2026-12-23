//! The player's settings file. Options and controls are read, checked and written by pal_input; this adds what only the application knows:
//! outfit, window size, full screen. Unknown lines survive, damaged ones fall back to their defaults.
use pal_input::Prefs;
use std::path::PathBuf;

#[derive(Clone, PartialEq, Debug)]
pub struct Config { pub prefs: Prefs, pub outfit: u8, pub fullscreen: bool, pub window: (u32, u32) }
impl Default for Config { fn default() -> Self { Config { prefs: Prefs::default(), outfit: 0, fullscreen: true, window: (1440, 900) } } }
impl Config {
    pub fn load(p: &PathBuf) -> Config {
        match std::fs::read(p) {
            Ok(b) => Config::parse(&b),
            Err(e) => { if e.kind() != std::io::ErrorKind::NotFound { crate::warn!("config", "cannot read settings: {e}") } Config::default() }
        }
    }
    pub fn parse(b: &[u8]) -> Config {
        let (prefs, report) = Prefs::parse_bytes(b); for p in &report.problems { crate::warn!("config", "settings: {p}") } let mut c = Config { prefs, ..Default::default() };
        if let Some(n) = c.prefs.extra("outfit").and_then(|v| v.parse::<u8>().ok()) { c.outfit = n % pal_character::OUTFITS_READY.max(1) as u8 }
        match c.prefs.extra("fullscreen") { Some("true" | "1" | "on") => c.fullscreen = true, Some("false" | "0" | "off") => c.fullscreen = false, _ => {} }
        if let Some((w, h)) = c.prefs.extra("window").and_then(|v| v.split_once('x')) { if let (Ok(w), Ok(h)) = (w.parse::<u32>(), h.parse::<u32>()) { c.window = (w.clamp(960, 7680), h.clamp(600, 4320)) } } c
    }
    pub fn text(&self) -> String { let mut p = self.prefs.clone(); p.set_extra("outfit", &self.outfit.to_string()); p.set_extra("fullscreen", &self.fullscreen.to_string()); p.set_extra("window", &format!("{}x{}", self.window.0, self.window.1)); p.text() }
    pub fn save(&self, p: &PathBuf) { if let Err(e) = crate::paths::write_atomic(p, self.text().as_bytes()) { crate::warn!("config", "cannot save settings: {e}") } }
}
#[cfg(test)]
mod t { use super::*; use pal_input::{Act, Btn, Device};
    #[test] fn round_trip_and_damage() {
        let mut c = Config::default(); c.prefs.base.sens = 1.7; c.prefs.binds.set(Act::Jump, Device::Keys, &[Btn::Mouse(3)]); c.fullscreen = false; c.outfit = 1; let d = Config::parse(c.text().as_bytes());
        assert_eq!((d.outfit, d.fullscreen, d.window), (1, false, c.window)); assert_eq!(d.prefs.base, c.prefs.base); assert_eq!(d.prefs.binds, c.prefs.binds); assert_eq!(Config::parse(d.text().as_bytes()), d);
        let d = Config::parse(b"sensitivity = NaN\nbind.Menu =\nwindow = 3x4\nnonsense\nvolume = loud\nkeep.me = 5\n\xff\xfe"); assert!(d.prefs.base.sens.is_finite()); assert!(d.prefs.binds.on(Act::Menu, Device::Keys).next().is_some()); assert_eq!(d.window, (960, 600)); assert!(d.text().contains("keep.me = 5"));
    } }
