//! Sound bank storage: every sound is rendered once at startup and published through `OnceLock`,
//! so the audio callback only ever performs an atomic load.
use crate::dsp::*;
use crate::{music, sfx::{Sfx, DEFS}};
use pal_core::math::Rng;
use rayon::prelude::*;
use std::sync::{atomic::{AtomicBool, AtomicU32, Ordering::*}, Arc, OnceLock};

/// 16-bit mono sample; `scale` converts to linear output level (loudness target included).
pub struct Clip { pub data: Box<[i16]>, pub scale: f32, pub looped: bool, /// largest |sample|
    pub peak: f32, /// per 256 samples: largest |sample| from there to the end
    rest: Box<[f32]> }
impl Clip {
    fn new(data: Box<[i16]>, scale: f32, looped: bool) -> Clip { let mut m = 0.0f32; let mut rest: Vec<f32> = data.chunks(256).rev().map(|c| { m = c.iter().fold(m, |a, x| a.max((*x as f32).abs())); m }).collect(); rest.reverse(); Clip { data, scale, looped, peak: m, rest: rest.into() } }
    /// loudest raw sample still to come after `at`
    #[inline] pub fn rest(&self, at: usize) -> f32 { self.rest.get(at / 256).copied().unwrap_or(0.0) }
}
/// 16-bit interleaved stereo music stem.
pub struct Stem { pub data: Box<[i16]>, pub scale: f32, pub looped: bool }
impl Stem { pub fn frames(&self) -> usize { self.data.len() / 2 } }

pub const MAX_VAR: usize = 6;
/// one-shots never ring longer than this
pub const MAX_SECS: f32 = 1.49;
/// except what places say now and then, a wave takes its time, the tunes of gestures, and a bell
pub const LONG_SECS: f32 = 8.0;
pub struct Bank { pub lobby_choice: std::sync::atomic::AtomicUsize, discs: [OnceLock<Stem>;3], clips: Vec<[OnceLock<Clip>; MAX_VAR]>, stems: Vec<OnceLock<Stem>>, pub sfx_ready: AtomicBool, pub music_ready: AtomicBool, pub sfx_ms: AtomicU32, pub music_ms: AtomicU32 }

/// Raw float render of one variation, before level matching. Deterministic.
pub fn render_raw(id: Sfx, var: usize) -> S {
    let mut r = Rng::new(0xA0D10 + id as u64 * 977 + var as u64 * 31);
    let d = &DEFS[id as usize]; let mut s = crate::recordings::take_for(id,var).unwrap_or_else(|| crate::recordings::layer(id,var,(d.gen)(&mut r,var)));
    if d.looped { // circular high-pass: second lap starts from the steady state, so the seam stays closed
        let mut q = Biquad::hp(32.0, 0.707); for x in &s.0 { q.tick(*x); } for x in &mut s.0 { *x = q.tick(*x) }
    } else { let most = if matches!(id, Sfx::LoopCharge | Sfx::Jet15 | Sfx::LockerOpen | Sfx::TransportHorn) || id as u16 >= Sfx::BedTown as u16 { LONG_SECS } else { MAX_SECS }; if s.secs() > most { s = s.cut(most).finish(0.35) } }
    s
}
/// Render and level-match one variation: K-weighted 50 ms loudness hits the table's target, spikes rounded so a single voice never exceeds -1 dBFS.
pub fn render_clip(id: Sfx, var: usize) -> Clip {
    let d = &DEFS[id as usize]; let s = render_raw(id, var);
    let win = if d.looped { 0.4 } else { 0.05 };
    let mut v = s.0; let ceil = 0.89f32;
    let mut g = db(d.loud - loudness(&v, win));
    // rounding transients lowers loudness slightly: converge in a few passes
    for _ in 0..4 {
        let pk = v.iter().fold(0f32, |a, x| a.max(x.abs())) * g;
        for x in &mut v { let y = *x * g; *x = if pk > ceil { let k = 0.55; let a = y.abs(); if a <= k { y } else { (k + (ceil - k) * ((a - k) / (ceil - k)).tanh()) * y.signum() } } else { y } }
        g = db(d.loud - loudness(&v, win)); if pk <= ceil { break }
    }
    let g = if v.iter().fold(0f32, |a, x| a.max(x.abs())) * g > ceil { 1.0 } else { g };
    let (data, scale) = quantise(&v, g);
    Clip::new(data, scale, d.looped)
}
fn quantise(v: &[f32], g: f32) -> (Box<[i16]>, f32) {
    let pk = v.iter().fold(1e-6f32, |a, x| if x.is_finite() { a.max(x.abs()) } else { a }); let q = 32000.0 / pk;
    (v.iter().map(|x| if x.is_finite() { (x * q).round() as i16 } else { 0 }).collect(), g / q)
}
pub fn make_stem(l: &[f32], r: &[f32], gain: f32, looped: bool) -> Stem {
    let mut v = Vec::with_capacity(l.len() * 2); for (a, b) in l.iter().zip(r) { v.push(*a); v.push(*b) }
    let (data, scale) = quantise(&v, gain); Stem { data, scale, looped }
}
impl Bank {
    pub fn new() -> Bank {
        Bank { lobby_choice: Default::default(), discs: Default::default(), clips: DEFS.iter().map(|_| std::array::from_fn(|_| OnceLock::new())).collect(), stems: music::Track::ALL.iter().map(|_| OnceLock::new()).collect(),
            sfx_ready: AtomicBool::new(false), music_ready: AtomicBool::new(false), sfx_ms: AtomicU32::new(0), music_ms: AtomicU32::new(0) }
    }
    #[inline] pub fn clip(&self, id: u16, var: u8) -> Option<&Clip> { self.clips.get(id as usize)?.get(var as usize)?.get() }
    #[inline] pub fn stem(&self, t: usize) -> Option<&Stem> { if t == 0 {
            let choice = self.lobby_choice.load(std::sync::atomic::Ordering::Relaxed);
            if let Some(s) = choice.checked_sub(1).and_then(|i| self.discs.get(i)).and_then(OnceLock::get) { return Some(s) }
        }
        self.stems.get(t)?.get() }
    pub fn render_sfx(&self) {
        let t = std::time::Instant::now();
        let mut jobs: Vec<(u16, u8)> = vec![];
        // first variation of everything first, so a quick start is never silent
        for v in 0..MAX_VAR { for (i, d) in DEFS.iter().enumerate() { if v < d.vars as usize && !Sfx::ALL[i].radio() { jobs.push((i as u16, v as u8)) } } }
        jobs.par_iter().with_max_len(1).for_each(|&(i, v)| { let _ = self.clips[i as usize][v as usize].set(render_clip(Sfx::ALL[i as usize], v as usize)); });
        self.sfx_ms.store(t.elapsed().as_millis() as u32, Relaxed); self.sfx_ready.store(true, Release);
    }
    pub fn render_music(&self) {
        let t = std::time::Instant::now();
        for (slot, data) in self.discs.iter().zip([include_bytes!("../media/tide.pcm").as_slice(), include_bytes!("../media/aurora.pcm").as_slice(),include_bytes!("../media/b16/lobby.pcm").as_slice()]) {
            let pcm = data.chunks_exact(2).map(|b| i16::from_le_bytes([b[0],b[1]])).collect();
            let _ = slot.set(Stem { data: pcm, scale: 0.42 / 32768.0, looped:true });
        }
        let _ = self.stems[0].set(music::render(music::Track::Menu)); // the first thing anybody hears
        (1..music::Track::N).into_par_iter().with_max_len(1).for_each(|i| { let _ = self.stems[i].set(music::render(music::Track::ALL[i])); });
        // the car radios last: a whole tune each, and nobody sits in a car in the first seconds
        Sfx::ALL.par_iter().filter(|id| id.radio()).for_each(|&id| { let _ = self.clips[id as usize][0].set(render_clip(id, 0)); });
        self.music_ms.store(t.elapsed().as_millis() as u32, Relaxed); self.music_ready.store(true, Release);
    }
    /// Render on background threads; sounds become audible as soon as each is ready.
    pub fn spawn(self: &Arc<Self>) {
        let b = self.clone();
        let r = std::thread::Builder::new().name("pal-audio-synth".into()).spawn(move || { b.render_sfx(); b.render_music(); });
        if r.is_err() { self.render_sfx(); self.render_music(); }
    }
    pub fn bytes(&self) -> usize { self.clips.iter().flatten().filter_map(|c| c.get()).map(|c| c.data.len() * 2).sum::<usize>() + self.stems.iter().filter_map(|c| c.get()).map(|c| c.data.len() * 2).sum::<usize>() }
}
impl Default for Bank { fn default() -> Self { Self::new() } }
