//! The player's settings file. Options and controls are read, checked and written by pal_input; this adds what only the application knows:
//! outfit, window size, what suits this machine. Unknown lines survive, damaged ones fall back to their defaults.
use pal_core::{recommend_for, Fill, Level, MatchMode, Settings, PLACES};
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
    pub fn save(&self, p: &PathBuf) { let _ = self.try_save(p); }
    pub fn try_save(&self, p: &PathBuf) -> std::io::Result<()> { keep_other_version(p); crate::paths::write_atomic(p, self.text().as_bytes()).inspect_err(|e| crate::warn!("config", "cannot save settings: {e}")) }
}
/// A file that another version of the game wrote, older or newer, is copied beside before it is written over ("settings.txt.v2"): whoever goes back to that
/// version finds everything again. Once per version; an existing copy is never touched.
fn keep_other_version(p: &PathBuf) {
    let Ok(old) = std::fs::read(p) else { return }; let v = Prefs::parse_bytes(&old).1.version; if old.is_empty() || v == pal_input::prefs::VERSION { return }
    let mut to = p.clone().into_os_string(); to.push(format!(".v{v}")); let to = PathBuf::from(to); if to.exists() { return }
    if let Err(e) = crate::paths::write_atomic(&to, &old) { crate::warn!("config", "cannot keep a copy of the settings of version {v}: {e}") }
}
/// The graphics level meant for this machine, by its chip and memory.
pub fn best_level() -> Level { use crate::system::{Here, System}; recommend_for(&Here::chip().unwrap_or_default(), Here::memory_gb(), Here::gpu_cores()) }
#[cfg(test)]
mod t { use super::*; use pal_input::{Act, Btn, Device};
    #[test] fn round_trip_and_damage() {
        let mut c = Config::default(); c.prefs.base.sens = 1.7; c.prefs.binds.set(Act::Jump, Device::Keys, &[Btn::Mouse(3)]); c.prefs.base.fullscreen = false; c.outfit = 1; let d = Config::parse(c.text().as_bytes());
        assert_eq!((d.outfit, d.prefs.base.fullscreen, d.window), (1, false, c.window)); assert_eq!(d.prefs.base, c.prefs.base); assert_eq!(d.prefs.binds, c.prefs.binds); assert_eq!(Config::parse(d.text().as_bytes()), d);
        let d = Config::parse(b"sensitivity = NaN\nbind.Menu =\nwindow = 3x4\nnonsense\nvolume = loud\nkeep.me = 5\n\xff\xfe"); assert!(d.prefs.base.sens.is_finite()); assert!(d.prefs.binds.on(Act::Menu, Device::Keys).next().is_some()); assert_eq!(d.window, (960, 600)); assert!(d.text().contains("keep.me = 5"));
    }
    #[test] fn settings_of_another_version_are_kept_beside() {
        let dir = std::env::temp_dir().join(format!("pal_settings_{}", std::process::id())); std::fs::create_dir_all(&dir).expect("a folder for the test"); let p = dir.join("settings.txt"); let beside = |v: u32| dir.join(format!("settings.txt.v{v}"));
        let now = pal_input::prefs::VERSION; let names = || { let mut n: Vec<_> = std::fs::read_dir(&dir).expect("the folder").flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect(); n.sort(); n };
        Config::default().save(&p); Config::load(&p).save(&p); assert_eq!(names(), ["settings.txt"], "our own file needs no copy");
        for v in [now + 1, 2] { let theirs = format!("version = {v}\nsensitivity = 1.7\nhologram = 3\n"); std::fs::write(&p, &theirs).expect("their file"); let mut c = Config::load(&p); assert_eq!(c.prefs.base.sens, 1.7); c.save(&p);
            assert_eq!(std::fs::read_to_string(beside(v)).expect("the copy"), theirs, "as they wrote it"); assert!(c.text().contains("hologram = 3") && Prefs::parse(&std::fs::read_to_string(&p).expect("ours")).1.version == now);
            c.prefs.base.sens = 0.5; c.save(&p); std::fs::write(&p, format!("version = {v}\nsensitivity = 0.9\n")).expect("their second file"); Config::load(&p).save(&p); assert_eq!(std::fs::read_to_string(beside(v)).expect("the copy"), theirs, "the first copy stays") }
        let _ = std::fs::remove_dir_all(&dir);
    } }
