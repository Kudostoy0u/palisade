//! Graphics options as pure data: the steps a player chooses ([`Quality`]), the named levels ([`Level`]) and the numbers the renderer reads ([`Tuning`]).
//! Owner: Settings; the numbers are agreed with Rendering. `High` is the picture the game is made for, and the default. Nothing here may change what
//! one player sees of another: people, vehicles, build pieces, loot, plants and houses keep their distance on every step, and grass, 0.9 m at most, hides nobody (crouching is 1.25 m) on any step.

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
#[repr(u8)]
pub enum Level { Low, Medium, High, Ultra }
impl Level { pub const ALL: [Level; 4] = [Level::Low, Level::Medium, Level::High, Level::Ultra]; pub fn label(self) -> &'static str { ["Low", "Medium", "High", "Ultra"][self as usize] }
    /// Internal resolution of the level (upper limit while the dynamic resolution is on). Only Low goes under 0.67, where the picture gets soft.
    pub fn scale(self) -> f32 { [0.5, 0.67, 0.67, 0.85][self as usize] }
    pub fn quality(self) -> Quality { let q = Quality::default(); match self { Level::Low => Quality { detail: 0, shadows: 0, grass: 0, textures: 0, effects: 0, ambient: 0, water: 0, sky: 0, upscaler: 0, ..q }, Level::Medium => Quality { detail: 1, grass: 1, effects: 1, ambient: 0, sky: 0, upscaler: 0, ..q }, Level::High => q, Level::Ultra => Quality { detail: 3, shadows: 2, grass: 3, effects: 3, ambient: 2, ..q } } } }

/// One step per item, 0 = least. The last four are taste, not cost: no level changes them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Quality { /// 0..=3, how far fine shapes and small things are drawn
    pub detail: u8, /// 0..=2
    pub shadows: u8, /// 0..=3, number of blades
    pub grass: u8, /// 0..=1, read when the game starts
    pub textures: u8, /// 0..=3, sparks, dust and light sources; never the smoke somebody hides in
    pub effects: u8, /// 0..=2
    pub ambient: u8, /// 0..=1
    pub water: u8, /// 0..=1
    pub sky: u8, /// 0 our own, 1 MetalFX
    pub upscaler: u8, /// light around bright things
    pub glow: bool, /// darker corners
    pub vignette: bool, /// 1 = as designed
    pub sharpness: f32, /// 1 = as designed
    pub brightness: f32 }
impl Default for Quality { fn default() -> Self { Quality { detail: 2, shadows: 1, grass: 2, textures: 1, effects: 2, ambient: 1, water: 1, sky: 1, upscaler: 1, glow: true, vignette: true, sharpness: 1.0, brightness: 1.0 } } }
impl Quality {
    pub fn steps(&self) -> [u8; 9] { [self.detail, self.shadows, self.grass, self.textures, self.effects, self.ambient, self.water, self.sky, self.upscaler] }
    pub fn tuning(&self) -> Tuning {
        let s = |v: u8, n: usize| (v as usize).min(n - 1); let f = |v: f32, lo: f32, hi: f32| if v.is_finite() { v.clamp(lo, hi) } else { 1.0 };
        Tuning { lod: [0.6, 0.8, 1.0, 1.5][s(self.detail, 4)], shadow_res: [1024, 2048, 3072][s(self.shadows, 3)], shadow_taps: [4, 8, 12][s(self.shadows, 3)], blades: [0.45, 0.7, 1.0, Tuning::BLADES_MAX][s(self.grass, 4)], half_textures: self.textures == 0,
            particles: [0.45, 0.7, 1.0, 1.4][s(self.effects, 4)], lights: [12, 24, 32, 32][s(self.effects, 4)], ao: [[1, 4], [2, 4], [3, 6]][s(self.ambient, 3)], rich_water: self.water > 0, cloud_rows: [2, 4][s(self.sky, 2)], metalfx: self.upscaler > 0,
            glow: self.glow, vignette: if self.vignette { 1.0 } else { 0.0 }, sharpen: f(self.sharpness, 0.0, 2.0), gamma: 1.0 / f(self.brightness, 0.5, 1.5) }
    }
}
/// What the steps mean. At `Quality::default()` every factor is exactly 1 and every count is the one the picture was made with.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Tuning { /// factor on the distances at which houses and clutter change to a simpler shape, and at which things under half a metre end
    pub lod: f32, /// edge of a cascade; the overhead map stays
    pub shadow_res: u32, pub shadow_taps: u32, /// factor on the number of blades
    pub blades: f32, /// leave out the largest version of every texture
    pub half_textures: bool, /// factor on particles that only decorate
    pub particles: f32, /// most point lights at once
    pub lights: u32, /// directions and samples per direction
    pub ao: [u32; 2], /// clouds mirrored in the water, all wave layers and the fine glitter
    pub rich_water: bool, /// rows of the cloud dome per frame: the sky renews more slowly with fewer
    pub cloud_rows: u32, pub metalfx: bool, pub glow: bool, pub vignette: f32, pub sharpen: f32, /// exponent after the tone curve
    pub gamma: f32 }
impl Tuning { /// most blades of any step, for buffer sizes
    pub const BLADES_MAX: f32 = 1.3; }
impl Default for Tuning { fn default() -> Self { Quality::default().tuning() } }

impl crate::Settings {
    /// None = custom.
    pub fn level(&self) -> Option<Level> { Level::ALL.into_iter().find(|l| l.quality().steps() == self.quality.steps() && (l.scale() - self.render_scale).abs() < 1e-3) }
    /// Every step and the resolution of a level; taste (glow, brightness ...) stays.
    pub fn set_level(&mut self, l: Level) { let q = self.quality; self.quality = Quality { glow: q.glow, vignette: q.vignette, sharpness: q.sharpness, brightness: q.brightness, ..l.quality() }; self.render_scale = l.scale() }
}

/// The level this Mac should start with, from the chip's name and its memory. Only the M4 with ten graphics cores was measured; the others are estimates,
/// so the dynamic resolution stays on everywhere. Unknown chips count as newer ones.
pub fn recommend(chip: &str, memory_gb: f32) -> Level {
    let c = chip.trim(); let c = c.strip_prefix("Apple ").unwrap_or(c); let (strong, pro) = (c.contains("Max") || c.contains("Ultra"), c.contains("Pro")); let gen = c.split(' ').next().and_then(|g| g.strip_prefix('M')).and_then(|n| n.parse::<u32>().ok());
    let l = match gen { Some(1) => if strong || pro { Level::High } else { Level::Low }, Some(2) => if strong || pro { Level::High } else { Level::Medium }, Some(3) => if strong { Level::Ultra } else if pro { Level::High } else { Level::Medium }, Some(_) => if strong { Level::Ultra } else { Level::High }, None => if c.starts_with('A') || c.contains("Intel") { Level::Low } else { Level::High } };
    if memory_gb > 0.0 && memory_gb < 12.0 { l.min(Level::Medium) } else { l }
}

#[cfg(test)]
mod t { use super::*; use crate::Settings;
    #[test] fn high_is_the_default_and_changes_nothing() { let s = Settings::default(); assert_eq!(s.level(), Some(Level::High)); let t = Tuning::default(); assert_eq!((t.lod, t.blades, t.particles, t.gamma, t.vignette, t.sharpen), (1.0, 1.0, 1.0, 1.0, 1.0, 1.0)); assert_eq!((t.shadow_res, t.shadow_taps, t.lights, t.ao, t.cloud_rows), (2048, 8, 32, [2, 4], 4)); assert!(t.metalfx && t.glow && t.rich_water && !t.half_textures) }
    #[test] fn levels_are_told_apart_and_leave_taste_alone() {
        let mut s = Settings::default(); s.quality.brightness = 1.2; s.quality.glow = false;
        for l in Level::ALL { s.set_level(l); assert_eq!(s.level(), Some(l)); assert!(s.quality.brightness == 1.2 && !s.quality.glow); assert!(l == Level::Low || l.scale() >= 0.67) } s.quality.grass = 0; assert_eq!(s.level(), None);
        for (a, b) in [(Level::Low, Level::Medium), (Level::Medium, Level::High), (Level::High, Level::Ultra)] { assert!(a.quality().steps().iter().zip(b.quality().steps()).all(|(x, y)| *x <= y)) }
    }
    #[test] fn nonsense_steps_are_harmless() { let q = Quality { detail: 200, shadows: 99, grass: 9, textures: 7, effects: 255, ambient: 9, water: 9, sky: 9, upscaler: 9, sharpness: f32::NAN, brightness: 0.0, ..Default::default() }; let t = q.tuning(); assert!(t.gamma == 2.0 && t.sharpen == 1.0 && t.blades <= Tuning::BLADES_MAX) }
    #[test] fn weak_machines_start_lower() { assert_eq!(recommend("Apple M4", 16.0), Level::High); assert_eq!(recommend("Apple M1", 8.0), Level::Low); assert_eq!(recommend("Apple M2", 16.0), Level::Medium); assert_eq!(recommend("Apple M4 Max", 36.0), Level::Ultra); assert_eq!(recommend("Apple M4", 8.0), Level::Medium); assert_eq!(recommend("", 0.0), Level::High); assert_eq!(recommend("Apple M12", 32.0), Level::High) }
}
