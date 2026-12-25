//! The real-time mixer. `render` is called from the audio callback: no allocation, no locks, no syscalls.
use crate::{bank::*, kernel::*, music::Track, reverb::Fdn, ring::Consumer, sfx::{Bus, DEFS}};
use pal_core::Vec3;
use std::sync::{atomic::{AtomicU32, AtomicU64, Ordering::*}, Arc};

pub const VOICES: usize = 80;
/// loops are tagged with this plus their slot, so `Cmd::Stop` can end one
pub(crate) const LOOP_TAG: u32 = 1 << 31;
/// extra slots so stolen voices can fade out instead of clicking
const SLOTS: usize = VOICES + 24;
/// sounds on their way: a shot from 600 m takes 1.75 s, and its echoes longer
const PEND: usize = 512;
/// samples of history before the play position (largest ear delay plus interpolation)
const PRE: usize = 40;
pub use crate::kernel::BLOCK;
const ITD_MAX: f32 = 34.0;

#[derive(Clone, Copy, Debug)]
pub struct Play { pub id: u16, pub var: u8, /// None = head-locked
    pub pos: Option<Vec3>, pub gain: f32, pub rate: f32, pub delay: u32, pub occ: f32, /// Hz; >= 20000 / 0 disable
    pub lp: f32, pub hp: f32, pub tag: u32, pub pan: f32,
    /// > 0: danger to the player. Mixed on its own bus that nothing ducks, and pushes own feedback, ambience and music down by its level times this.
    /// 0 lets `Audio::play` decide from the sound and its distance; < 0 = never a threat
    pub threat: f32 }
impl Default for Play { fn default() -> Self { Play { id: 0, var: 0, pos: None, gain: 1.0, rate: 1.0, delay: 0, occ: 0.0, lp: 20_000.0, hp: 0.0, tag: 0, pan: 0.0, threat: 0.0 } } }
#[derive(Clone, Copy, Debug)]
pub struct LoopSet { pub slot: u8, pub id: u16, pub gain: f32, pub rate: f32, pub lp: f32, pub pos: Option<Vec3>, pub occ: f32, /// decorrelated stereo for head-locked beds
    pub wide: bool, /// as `Play::threat`, but 0 means none
    pub threat: f32 }
#[derive(Clone, Copy, Debug)]
pub enum Cmd {
    Play(Play), Stop { tag: u32, secs: f32 }, Loop(LoopSet),
    Frame { pos: Vec3, right: Vec3, fwd: Vec3, volume: f32, music: f32, indoors: f32, /// 0..1 how much of a fight the player is in: thins ambience and music
        fight: f32 },
    /// ears ring after a heavy hit: everything but the cues goes dull and quiet, then recovers
    Dip { depth: f32, secs: f32 },
    /// target gain per stem and fade seconds; `restart` bit i rewinds stem i if it is silent
    Music { gains: [f32; Track::N], fade: f32, restart: u32 },
    /// As `Music`, but it waits for the next multiple of `unit` bars of whatever is playing (0 = now). `rise` and `fall` are the fades of what comes and goes.
    Cue { gains: [f32; Track::N], fall: f32, rise: f32, restart: u32, unit: f32 },
    /// 0 = ears in the air, 1 = under water
    Water { k: f32 },
    AllOff,
}
#[derive(Default)]
pub struct Stats { pub callbacks: AtomicU64, pub frames: AtomicU64, pub ns: AtomicU64, pub max_ns: AtomicU64, pub voices: AtomicU32, pub peak_voices: AtomicU32, pub stolen: AtomicU32, pub rejected: AtomicU32, pub overruns: AtomicU32, pub nan_resets: AtomicU32, pub limited_db: AtomicU32 }

#[derive(Clone, Copy)]
struct Voice { on: bool, id: u16, var: u8, slot: u8, spatial: bool, wide: bool, dying: bool, fresh: bool, pos: Vec3, gain: f32, tgt: f32, rate: f32, rate_t: f32, occ: f32, lp: f32, hp: f32, tag: u32, pan: f32, prio: f32, age: u32,
    play: usize, frac: f32, g: [f32; 2], d: [f32; 2], a: [f32; 2], s1: [f32; 2], s2: [f32; 2], s3: [f32; 2], fade: f32, fade_v: f32, level: f32, gt: [f32; 2], dt: [f32; 2], at: [f32; 2], hpk: f32, wet: f32, threat: f32, lite: bool, dl: [u8; 2] }
const NO_SLOT: u8 = 255;
const DEAD: Voice = Voice { on: false, id: 0, var: 0, slot: NO_SLOT, spatial: false, wide: false, dying: false, fresh: true, pos: Vec3::ZERO, gain: 0.0, tgt: 0.0, rate: 1.0, rate_t: 1.0, occ: 0.0, lp: 20_000.0, hp: 0.0, tag: 0, pan: 0.0, prio: 0.0, age: 0,
    play: 0, frac: 0.0, g: [0.0; 2], d: [0.0; 2], a: [1.0; 2], s1: [0.0; 2], s2: [0.0; 2], s3: [0.0; 2], fade: 1.0, fade_v: 0.0, level: 0.0, gt: [0.0; 2], dt: [0.0; 2], at: [1.0; 2], hpk: 0.0, wet: 0.0, threat: 0.0, lite: false, dl: [0; 2] };

#[inline] fn pole(fc: f32) -> f32 { if fc >= 19_000.0 { 1.0 } else { 1.0 - (-std::f32::consts::TAU * fc / 48_000.0).exp() } }
/// Level versus distance: flat to `near`, a little gentler than inverse distance, smooth to silence at `far`.
pub fn attenuation(d: f32, near: f32, far: f32) -> f32 {
    if d >= far { return 0.0 } if d <= near { return 1.0 }
    let u = (d - near) / (far - near); let w = 1.0 - u * u; (near / d).powf(0.9) * w * w
}

/// samples by which the far ear lags; `s` = |sine of the bearing|
#[inline] fn ear_delay(s: f32) -> f32 { (0.0875 / 343.0 * 48_000.0 * (s.asin() + s)).min(ITD_MAX) }
const LANES: usize = 8;
/// One voice between resampling and output. `lanes` 2 = an ear each; 1 = shared by both ears.
#[derive(Clone, Copy)] struct Job { slot: usize, lane: usize, lanes: usize, bus: usize, g: [f32; 2], d: [f32; 2], wet: f32, hp: f32, near: usize, dark: f32, lite: bool, open: bool }
const NO_JOB: Job = Job { slot: 0, lane: 0, lanes: 1, bus: 0, g: [0.0; 2], d: [0.0; 2], wet: 0.0, hp: 0.0, near: 0, dark: 0.0, lite: false, open: false };
/// what a block tells the side-chain
#[derive(Default)] struct Keys { duck: f32, cue: f32, threat: f32, top: f32 }

pub struct Engine {
    bank: Arc<Bank>, rx: Consumer<Cmd>, pub stats: Arc<Stats>, v: Box<[Voice; SLOTS]>, pend: [Play; PEND], pn: usize,
    lpos: Vec3, right: Vec3, fwd: Vec3, vol: f32, vol_t: f32, mus: f32, mus_t: f32, indoors: f32, in_s: f32, rev_s: f32,
    mg: [f32; Track::N], mt: [f32; Track::N], mfade: f32, mrise: f32, mp: [usize; Track::N], /// a change of music waiting for its bar line
    cued: Option<([f32; Track::N], f32, f32, u32, f32)>, under: f32, under_t: f32, mdull: [f32; 2], /// samples since the start: where a radio station is in its programme
    now: usize,
    rev: Fdn, duck: f32, cue: f32, /// level of the loudest danger, smoothed
    threat: f32, /// loudest voice, smoothed: anything far below it cannot be heard
    top: f32, fight: f32, fight_t: f32, dip: f32, dip_v: f32, dull: [f32; 2], lim_prev: [[f32; 2]; BLOCK], req_prev: f32, node: f32, out: [[f32; 2]; BLOCK], out_i: usize,
    bus: Box<[[[f32; BLOCK]; 2]; 4]>, hist: Box<[[f32; PRE]; SLOTS]>, send: [f32; BLOCK], work: Box<[[f32; BLOCK]; LANES]>, lanes: [Lane; LANES], ln: usize, jobs: [Job; LANES], jn: usize, scr: Box<[f32; SCR]>, wide_scr: Box<[f32; SCR]>,
}
impl Engine {
    pub fn new(bank: Arc<Bank>, rx: Consumer<Cmd>, stats: Arc<Stats>) -> Engine {
        Engine { bank, rx, stats, v: Box::new([DEAD; SLOTS]), pend: [Play::default(); PEND], pn: 0, lpos: Vec3::ZERO, right: Vec3::X, fwd: Vec3::NEG_Z, vol: 0.0, vol_t: 0.0, mus: 0.0, mus_t: 0.0, indoors: 0.0, in_s: 0.0, rev_s: -1.0,
            mg: [0.0; Track::N], mt: [0.0; Track::N], mfade: 1.0, mrise: 1.0, mp: [0; Track::N], cued: None, under: 0.0, under_t: 0.0, mdull: [0.0; 2], now: 0, rev: Fdn::new(), duck: 0.0, cue: 0.0, lim_prev: [[0.0; 2]; BLOCK], req_prev: 1.0, node: 1.0, out: [[0.0; 2]; BLOCK], out_i: BLOCK,
            bus: Box::new([[[0.0; BLOCK]; 2]; 4]), hist: Box::new([[0.0; PRE]; SLOTS]), threat: 0.0, top: 0.0, fight: 0.0, fight_t: 0.0, dip: 0.0, dip_v: 1.0, dull: [0.0; 2], send: [0.0; BLOCK], work: Box::new([[0.0; BLOCK]; LANES]), lanes: [Lane::default(); LANES], ln: 0, jobs: [NO_JOB; LANES], jn: 0, scr: Box::new([0.0; SCR]), wide_scr: Box::new([0.0; SCR]) }
    }
    fn command(&mut self, c: Cmd) {
        match c {
            Cmd::Play(p) => if p.delay as usize >= BLOCK { if self.pn < PEND { self.pend[self.pn] = p; self.pn += 1 } else { self.stats.rejected.fetch_add(1, Relaxed); } } else { self.start(p) },
            Cmd::Stop { tag, secs } => {
                let k = BLOCK as f32 / 48_000.0 / secs.max(0.002);
                for v in self.v.iter_mut().filter(|v| v.on && v.tag == tag) { v.dying = true; v.fade_v = k }
                let mut i = 0; while i < self.pn { if self.pend[i].tag == tag { self.pn -= 1; self.pend[i] = self.pend[self.pn] } else { i += 1 } }
            }
            Cmd::Loop(l) => self.set_loop(l),
            Cmd::Frame { pos, right, fwd, volume, music, indoors, fight } => { self.fight_t = fight.clamp(0.0, 1.0); self.lpos = pos; self.right = right; self.fwd = fwd; self.vol_t = volume; self.mus_t = music; self.indoors = indoors }
            Cmd::Dip { depth, secs } => { self.dip = self.dip.max(depth.clamp(0.0, 1.0)); self.dip_v = self.dip * BLOCK as f32 / 48_000.0 / secs.max(0.05) }
            Cmd::Music { gains, fade, restart } => { self.cued = None; self.cue_music(gains, fade, fade, restart) }
            // the same wish repeated must not lose its place in the queue
            Cmd::Cue { gains, fall, rise, restart, unit } => if self.cued.is_none_or(|q| q.0 != gains) { if unit <= 0.0 { self.cued = None; self.cue_music(gains, fall, rise, restart) } else { self.cued = Some((gains, fall, rise, restart, unit)) } },
            Cmd::Water { k } => self.under_t = if k.is_finite() { k.clamp(0.0, 1.0) } else { 0.0 },
            Cmd::AllOff => { self.pn = 0; for v in self.v.iter_mut().filter(|v| v.on) { v.dying = true; v.fade_v = 0.02 } self.mt = [0.0; Track::N]; self.mfade = 0.4; self.cued = None; self.under_t = 0.0 }
        }
    }
    fn cue_music(&mut self, gains: [f32; Track::N], fall: f32, rise: f32, restart: u32) {
        self.mt = gains; self.mfade = fall.max(0.01); self.mrise = rise.max(0.004); for i in 0..Track::N { if restart >> i & 1 == 1 && self.mg[i] < 0.02 { self.mp[i] = 0; self.mg[i] = 0.0 } }
    }
    fn head(&self, i: usize) -> usize { self.mp[Track::ALL[i].lead() as usize] }
    fn slot(&mut self, prio: f32) -> Option<usize> {
        let mut live = 0; let (mut free, mut low, mut li) = (None, f32::MAX, 0);
        for (i, v) in self.v.iter().enumerate() {
            if !v.on { if free.is_none() { free = Some(i) } } else if !v.dying { live += 1; let s = if v.slot != NO_SLOT { v.prio + 40.0 } else { v.prio }; if s < low { low = s; li = i } }
        }
        if live >= VOICES {
            if low > prio { self.stats.rejected.fetch_add(1, Relaxed); return None }
            self.stats.stolen.fetch_add(1, Relaxed); let v = &mut self.v[li]; v.dying = true; v.fade_v = 0.34;
        }
        if free.is_none() { self.stats.rejected.fetch_add(1, Relaxed); } free
    }
    fn start(&mut self, p: Play) {
        let Some(d) = DEFS.get(p.id as usize) else { return }; let Some(clip) = self.bank.clip(p.id, p.var) else { return };
        let att = p.pos.map_or(1.0, |q| attenuation(q.distance(self.lpos), d.near, d.far)); if att * p.gain * clip.scale * clip.peak < if p.threat > 0.0 { 2.5e-4 } else { (0.0022 * self.top).max(2.5e-4) } { return } // could not be heard even at its peak
        // per-sound polyphony cap: the oldest instance gives way
        let (mut n, mut old, mut oi) = (0, 0, usize::MAX);
        for (i, v) in self.v.iter().enumerate() { if v.on && !v.dying && v.id == p.id && v.slot == NO_SLOT { n += 1; if v.age >= old { old = v.age; oi = i } } }
        if n >= d.cap && oi < SLOTS { let v = &mut self.v[oi]; v.dying = true; v.fade_v = 0.2 }
        let prio = d.prio as f32 + 12.0 * (att * p.gain).max(1e-4).log10();
        let Some(i) = self.slot(prio) else { return };
        // Cheap path for whatever does not need a moving head model: ear delay frozen at the start (one-shots last under 1.5 s), one filter for both ears.
        let mut dl = [0u8; 2]; let mut lite = false;
        if let Some(q) = p.pos { let rel = q - self.lpos; let dist = rel.length(); lite = p.threat <= 0.0 || dist > 70.0;
            if lite { self.hist[i] = [0.0; PRE]; let r = (rel / dist.max(1e-3)).dot(self.right).clamp(-1.0, 1.0) * ((dist - 0.4) / 1.6).clamp(0.0, 1.0); dl[(r <= 0.0) as usize] = ear_delay(r.abs()) as u8 } }
        self.v[i] = Voice { on: true, id: p.id, var: p.var, spatial: p.pos.is_some(), pos: p.pos.unwrap_or(Vec3::ZERO), gain: p.gain, tgt: p.gain, rate: p.rate, rate_t: p.rate, occ: p.occ, lp: p.lp, hp: p.hp, tag: p.tag, pan: p.pan, prio, threat: p.threat.max(0.0), lite, dl, ..DEAD };
    }
    fn set_loop(&mut self, l: LoopSet) {
        if let Some(v) = self.v.iter_mut().find(|v| v.on && !v.dying && v.slot == l.slot && v.id == l.id) {
            v.threat = l.threat; v.tgt = l.gain; v.rate_t = l.rate; v.lp = l.lp; v.occ = l.occ; if let Some(p) = l.pos { if v.pos.distance_squared(p) > 9.0 && v.level > 1e-4 && ((128..140).contains(&v.slot) || v.slot >= 160 && v.pos.distance_squared(p) > 400.0) { v.dying = true; v.fade_v = 0.01 } else { v.pos = p; return } } else { return }
        }
        if l.gain <= 1e-4 || self.bank.clip(l.id, 0).is_none() { return }
        for v in self.v.iter_mut().filter(|v| v.on && v.slot == l.slot && !v.dying) { v.dying = true; v.fade_v = 0.01 }
        let Some(i) = self.slot(DEFS[l.id as usize].prio as f32) else { return };
        // a loop starts at its beginning, a radio where its station is by now, so that two cars play the same bar
        let play = if crate::sfx::Sfx::ALL[l.id as usize].radio() { self.bank.clip(l.id, 0).map_or(0, |c| self.now % c.data.len().max(1)) } else { 0 };
        self.v[i] = Voice { on: true, play, id: l.id, slot: l.slot, spatial: l.pos.is_some(), wide: l.wide, pos: l.pos.unwrap_or(Vec3::ZERO), gain: 0.0, tgt: l.gain, rate: l.rate, rate_t: l.rate, occ: l.occ, lp: l.lp, prio: DEFS[l.id as usize].prio as f32, tag: LOOP_TAG | l.slot as u32, threat: l.threat.max(0.0), ..DEAD };
    }

    /// Fill interleaved stereo. Any length.
    pub fn render(&mut self, out: &mut [f32]) {
        for f in out.chunks_exact_mut(2) {
            if self.out_i == BLOCK { self.block(); self.out_i = 0 }
            f.copy_from_slice(&self.out[self.out_i]); self.out_i += 1;
        }
    }
    fn block(&mut self) {
        self.now += BLOCK;
        while let Some(c) = self.rx.pop() { self.command(c) }
        let mut i = 0; while i < self.pn { if (self.pend[i].delay as usize) < BLOCK { let p = self.pend[i]; self.pn -= 1; self.pend[i] = self.pend[self.pn]; self.start(p) } else { self.pend[i].delay -= BLOCK as u32; i += 1 } }
        for b in self.bus.iter_mut() { *b = [[0.0; BLOCK]; 2] } self.send.fill(0.0);
        let bank = self.bank.clone(); // refcount only
        let mut key = Keys::default(); let mut live = 0u32;
        self.in_s += (self.indoors - self.in_s) * 0.01; self.fight += (self.fight_t - self.fight) * 0.004;
        for i in 0..SLOTS { if self.v[i].on { live += 1; self.voice(i, &bank); if self.ln + 2 > LANES { self.flush(&mut key) } } } self.flush(&mut key);
        self.stats.voices.store(live, Relaxed); self.stats.peak_voices.fetch_max(live, Relaxed);
        self.top = if key.top > self.top { key.top } else { self.top + (key.top - self.top) * 0.012 };
        // side-chain: fast attack, slow release
        let k = |env: f32, x: f32| if x > env { env + (x - env) * 0.5 } else { env + (x - env) * 0.0045 };
        let (d0, c0, t0) = (self.duck, self.cue, self.threat); self.duck = k(self.duck, (key.duck * 4.5).min(1.0)); self.cue = k(self.cue, (key.cue * 5.0).min(1.0)); self.threat = k(self.threat, (key.threat * 4.5).min(1.0));
        let (d1, c1, t1) = (self.duck, self.cue, self.threat);
        let mut mix = [[0.0f32; 2]; BLOCK]; let (mut wl, mut wr) = ([0.0f32; BLOCK], [0.0f32; BLOCK]);
        if (self.in_s - self.rev_s).abs() > 0.004 { let s = self.in_s; self.rev_s = s; self.rev.set(1.35 - 0.93 * s, 3200.0 + 2600.0 * s) }
        self.rev.run(&self.send, &mut wl, &mut wr, 0.55 + 16.0 * self.in_s, 3.2 * self.in_s);
        let v0 = self.vol; self.vol += (self.vol_t - self.vol) * 0.08; let dv = (self.vol - v0) / BLOCK as f32;
        // Order of importance: threats are never ducked, own feedback gives way to threats, ambience and music give way to both.
        let gains = |d: f32, c: f32, t: f32| ((1.0 - 0.30 * t) * (1.0 - 0.22 * c), (1.0 - 0.6 * d.max(t)) * (1.0 - 0.4 * c) * (1.0 - 0.6 * self.fight));
        let ((w0, a0), (w1, a1)) = (gains(d0, c0, t0), gains(d1, c1, t1)); let e0 = self.dip; self.dip = (self.dip - self.dip_v).max(0.0); let (q0, q1) = (1.0 - 0.6 * e0, 1.0 - 0.6 * self.dip); let nb = 1.0 / BLOCK as f32;
        let [bw, ba, bc, bt] = &*self.bus;
        for (n, m) in mix.iter_mut().enumerate() {
            let t = n as f32 * nb; let (gw, ga, q) = (w0 + (w1 - w0) * t, a0 + (a1 - a0) * t, q0 + (q1 - q0) * t); let w = [wl[n], wr[n]];
            for e in 0..2 { m[e] = ((bw[e][n] + w[e]) * gw + ba[e][n] * ga + bt[e][n]) * q }
        }
        let u0 = self.under; self.under += (self.under_t - self.under) * if self.under_t > self.under { 0.05 } else { 0.02 }; if self.under < 1e-3 && self.under_t == 0.0 { self.under = 0.0 } let wet = u0.max(self.under);
        if e0 > 0.0 || wet > 0.0 { let a = pole(16_000.0 * 0.045f32.powf(self.dip.max(self.under))); let g = 1.0 - 0.25 * self.under; for m in &mut mix { for e in 0..2 { self.dull[e] += (m[e] - self.dull[e]) * a; m[e] = self.dull[e] * g } } } else { self.dull = mix[BLOCK - 1] }
        for (n, m) in mix.iter_mut().enumerate() { let vol = v0 + dv * n as f32; for e in 0..2 { m[e] = (m[e] + bc[e][n]) * vol } }
        let mg = |d: f32, c: f32, t: f32, q: f32| (1.0 - 0.45 * d.max(c).max(t)) * (1.0 - 0.35 * self.fight) * q; let (m0, m1) = (mg(d0, c0, t0, q0), mg(d1, c1, t1, q1));
        if wet > 0.0 { let mut m = [[0.0f32; 2]; BLOCK]; self.music(&bank, &mut m, m0, m1); let a = pole(16_000.0 * 0.06f32.powf(self.under)); for (o, x) in mix.iter_mut().zip(&m) { for e in 0..2 { self.mdull[e] += (x[e] - self.mdull[e]) * a; o[e] += self.mdull[e] } } } else { self.mdull = [0.0; 2]; self.music(&bank, &mut mix, m0, m1) }
        self.limit(&mix);
    }
    fn music(&mut self, bank: &Bank, mix: &mut [[f32; 2]; BLOCK], d0: f32, d1: f32) {
        let m0 = self.mus; self.mus += (self.mus_t - self.mus) * 0.08; // a waiting change starts with the block that holds the bar line of the loudest piece
        if let Some((g, fall, rise, restart, unit)) = self.cued {
            let lead = (0..Track::N).filter(|&i| self.mg[i] > 0.04 && bank.stem(i).is_some_and(|s| s.looped || self.head(i) < s.frames())).max_by(|a, b| self.mg[*a].total_cmp(&self.mg[*b]));
            if lead.is_none_or(|i| { let u = Track::ALL[i].bar() * unit; (self.head(i) as f32 + 2.0) % u + BLOCK as f32 >= u }) { self.cued = None; self.cue_music(g, fall, rise, restart) }
        }
        let (step, rise) = (BLOCK as f32 / 48_000.0 / self.mfade, BLOCK as f32 / 48_000.0 / self.mrise);
        // layers follow the playhead of their lead, which moves once a block, after all of them were read
        let heads = self.mp; let mut played = [false; Track::N];
        for i in 0..Track::N {
            let Some(s) = bank.stem(i) else { continue }; let n = s.frames(); if n == 0 { continue }
            let (g0, t) = (self.mg[i], self.mt[i]); self.mg[i] = if t > g0 { (g0 + rise).min(t) } else { (g0 - step).max(t) }; let g1 = self.mg[i];
            if g0 <= 0.0 && g1 <= 0.0 { continue }
            let lead = Track::ALL[i].lead() as usize; let mut p = heads[lead];
            if p >= n { if s.looped { p %= n } else { continue } }
            let (a, b) = (g0 * (2.0 - g0) * m0 * s.scale * d0, g1 * (2.0 - g1) * self.mus * s.scale * d1); let k = (b - a) / BLOCK as f32;
            for (j, m) in mix.iter_mut().enumerate() { let mut q = p + j; if q >= n { if !s.looped { break } q -= n } let g = a + k * j as f32; m[0] += s.data[q * 2] as f32 * g; m[1] += s.data[q * 2 + 1] as f32 * g }
            if !played[lead] { played[lead] = true; let n = bank.stem(lead).map_or(n, |s| s.frames()); self.mp[lead] = if s.looped { (heads[lead] + BLOCK) % n.max(1) } else { p + BLOCK } }
        }
    }
    /// Block look-ahead limiter: gain is interpolated between nodes that each satisfy both neighbouring blocks, so peaks never pass the ceiling.
    fn limit(&mut self, mix: &[[f32; 2]; BLOCK]) {
        const CEIL: f32 = 0.89; let mut pk = 0.0f32; let mut sum = 0.0f32;
        for m in mix { pk = pk.max(m[0].abs()).max(m[1].abs()); sum += m[0] + m[1] }
        if !sum.is_finite() || !pk.is_finite() {
            self.stats.nan_resets.fetch_add(1, Relaxed); self.rev.clear(); self.v.fill(DEAD); self.duck = 0.0; self.cue = 0.0; self.threat = 0.0; self.top = 0.0; self.dull = [0.0; 2]; self.hist.fill([0.0; PRE]);
            self.out = [[0.0; 2]; BLOCK]; self.lim_prev = [[0.0; 2]; BLOCK]; self.req_prev = 1.0; self.node = 1.0; return
        }
        let req = if pk > CEIL { CEIL / pk } else { 1.0 };
        let n0 = self.node; let n1 = (n0 + (1.0 - n0) * 0.012).min(req).min(self.req_prev); self.node = n1;
        if n1 < 0.999 { self.stats.limited_db.fetch_max((-20.0 * n1.log10() * 100.0) as u32, Relaxed); }
        for (j, (o, x)) in self.out.iter_mut().zip(&self.lim_prev).enumerate() { let g = n0 + (n1 - n0) * ((j + 1) as f32 / BLOCK as f32); *o = [(x[0] * g).clamp(-CEIL, CEIL), (x[1] * g).clamp(-CEIL, CEIL)] }
        self.lim_prev = *mix; self.req_prev = req;
    }

    fn voice(&mut self, i: usize, bank: &Bank) {
        let v = &mut self.v[i]; let def = &DEFS[v.id as usize];
        let Some(clip) = bank.clip(v.id, v.var) else { v.on = false; return };
        v.age = v.age.saturating_add(1);
        let smooth = if v.slot != NO_SLOT { 0.03 } else { 0.25 }; v.gain += (v.tgt - v.gain) * smooth; v.rate += (v.rate_t - v.rate) * 0.05;
        if v.slot != NO_SLOT && v.tgt <= 1e-4 && v.gain < 1e-4 { v.on = false; return }
        // too quiet to hear: below about -72 dBFS, or 53 dB under the loudest thing playing. Dangers are never masked away.
        let floor = if v.threat > 0.0 { 2.5e-4 } else { (0.0022 * self.top).max(2.5e-4) };
        // a one-shot whose remaining tail stays below that is over
        if !clip.looped && !v.fresh && !v.dying && clip.rest(v.play) * v.g[0].abs().max(v.g[1].abs()).max(v.gt[0]).max(v.gt[1]) < floor { v.dying = true; v.fade_v = 0.5 }
        // ---- spatial targets at control rate: every 4th block (5 ms), 8th for the cheap path, staggered across voices; ramps below hide the steps
        if v.fresh || (v.age as usize + i) & if v.lite { 7 } else { 3 } == 0 {
        let mut g = v.gain; let mut fc = v.lp * 2f32.powf(-3.6 * v.occ); g *= 1.0 - 0.55 * v.occ;
        let (mut gt, mut dt, mut at) = ([1.0f32; 2], [0.0f32; 2], [0.0f32; 2]); let mut wet = def.send;
        if v.spatial {
            let rel = v.pos - self.lpos; let d = rel.length(); let dir = if d > 1e-3 { rel / d } else { Vec3::ZERO };
            g *= attenuation(d, def.near, def.far);
            let close = ((d - 0.4) / 1.6).clamp(0.0, 1.0); let r = (dir.dot(self.right) * close).clamp(-1.0, 1.0); let f = dir.dot(self.fwd);
            fc *= 1.0 / (1.0 + (d / 85.0).powf(1.15)); // air absorption
            if f < 0.0 { fc *= 1.0 + 0.45 * f * close }
                        let far = if r > 0.0 { 0 } else { 1 }; dt[far] = ear_delay(r.abs());
            let s = r.abs(); gt[far] = 0.7071 * (1.0 - 0.62 * s); gt[1 - far] = 0.7071 * (1.0 + 0.38 * s);
            at[1 - far] = pole(fc); at[far] = pole(fc.min(20_000.0) * 2f32.powf(-3.3 * s * s.sqrt()));
            wet *= 0.6 + 1.6 * (d / (d + 40.0)); // direct/reverberant ratio grows with distance
        } else { let p = v.pan.clamp(-1.0, 1.0); gt = [(1.0 - p).min(1.0), (1.0 + p).min(1.0)]; at = [pole(fc); 2]; }
        let hp = if v.hp > 0.0 { pole(v.hp.min(8000.0)) } else { 0.0 };
        gt[0] *= g * clip.scale; gt[1] *= g * clip.scale; v.gt = gt; v.dt = dt; v.at = at; v.hpk = hp; v.wet = wet;
        }
        let (gt, dt, at, hp, wet) = (v.gt, v.dt, v.at, v.hpk, v.wet);
        if v.fresh { v.fresh = false; v.d = dt; v.a = at; if !clip.looped { v.g = gt } }
        let f0 = v.fade; if v.dying { v.fade = (v.fade - v.fade_v).max(0.0) } let f1 = v.fade;
        let sm = 0.22; // ~6 ms parameter smoothing per 1.3 ms block
        let nb = 1.0 / BLOCK as f32;
        let ge: [f32; 2] = std::array::from_fn(|e| v.g[e] + (gt[e] - v.g[e]) * sm); let de: [f32; 2] = std::array::from_fn(|e| v.d[e] + (dt[e] - v.d[e]) * sm);
        let g0 = [v.g[0] * f0, v.g[1] * f0]; let gs = [(ge[0] * f1 - g0[0]) * nb, (ge[1] * f1 - g0[1]) * nb]; let ds = [(de[0] - v.d[0]) * nb, (de[1] - v.d[1]) * nb];
        for e in 0..2 { v.a[e] += (at[e] - v.a[e]) * sm }
        // ---- source window: [play - 40, play + rate * BLOCK + 2)
        let rate = v.rate.clamp(0.05, 3.9); let n = clip.data.len(); let need = PRE + (rate * BLOCK as f32) as usize + 4;
        fn fetch(dst: &mut [f32], clip: &Clip, start: isize) {
            let n = clip.data.len() as isize;
            if start >= 0 && start + dst.len() as isize <= n { for (o, x) in dst.iter_mut().zip(&clip.data[start as usize..]) { *o = *x as f32 } }
            else if clip.looped { let mut p = start.rem_euclid(n) as usize; for o in dst { *o = clip.data[p] as f32; p += 1; if p == n as usize { p = 0 } } }
            else { for (k, o) in dst.iter_mut().enumerate() { let p = start + k as isize; *o = if p >= 0 && p < n { clip.data[p as usize] as f32 } else { 0.0 } } }
        }
        // inaudible and not on its way up: keep time, skip the work
        let quiet = v.g[0].abs().max(v.g[1].abs()).max(gt[0].abs()).max(gt[1].abs()) * clip.peak < floor;
        // stage 1: resample into work lanes. `flush` filters them four at a time and mixes
        if !quiet {
            let n = clip.data.len(); fetch(&mut self.scr[..need], clip, v.play as isize - PRE as isize);
            let second = v.wide && clip.looped; if second { fetch(&mut self.wide_scr[..need], clip, v.play as isize - PRE as isize + (n as isize) * 7 / 16) }
            let two = !v.lite && (v.spatial || second || at[0] != at[1]); let lanes = 1 + two as usize; let near = (v.a[1] > v.a[0]) as usize; let ln = self.ln;
            for e in 0..lanes {
                let ear = if two { e } else { near }; let (dl, dd) = if two { (v.d[e], ds[e]) } else { (0.0, 0.0) };
                resample(&mut self.work[ln + e], if e == 1 && second { &self.wide_scr } else { &self.scr }, PRE as f32 + v.frac - dl, rate - dd); self.lanes[ln + e] = Lane { a: v.a[ear], s1: v.s1[e], s2: v.s2[e] };
            }
            let dark = if v.lite { 1.0 - (v.a[1 - near] / v.a[near].max(1e-6)).min(1.0) } else { 0.0 };
            self.jobs[self.jn] = Job { slot: i, lane: ln, lanes, bus: if v.threat > 0.0 { 3 } else { def.bus as usize }, g: g0, d: gs, wet: wet * 0.5, hp, near, dark, lite: v.lite, open: !two && v.a[near] >= 0.9999 }; self.jn += 1; self.ln += lanes;
        } else { v.level = 0.0 }
        v.g = ge; v.d = de;
        let adv = v.frac + rate * BLOCK as f32; let whole = adv as usize; v.frac = adv - whole as f32; v.play += whole;
        if clip.looped { if v.play >= n { v.play %= n } } else if v.play >= n + PRE { v.on = false }
        if v.dying && f1 <= 0.0 { v.on = false }
    }
    /// Stages 2 and 3: filter the waiting lanes, then gain, pan and accumulate each voice and report its level.
    fn flush(&mut self, key: &mut Keys) {
        let n = self.ln; if self.jobs[..self.jn].iter().any(|j| !j.open) { for (w, l) in self.work[..n].chunks_mut(4).zip(self.lanes[..n].chunks_mut(4)) { filter4(w, l) } }
        for q in 0..self.jn {
            let j = self.jobs[q]; let v = &mut self.v[j.slot]; let def = &DEFS[v.id as usize]; let mut peak = 0.0f32;
            for e in 0..j.lanes { let l = self.lanes[j.lane + e]; v.s1[e] = l.s1; v.s2[e] = l.s2; if j.hp > 0.0 { let mut s = v.s3[e]; for x in &mut self.work[j.lane + e] { s += (*x - s) * j.hp; *x -= s } v.s3[e] = s } }
            let (g, d, bus) = (j.g, j.d, &mut self.bus[j.bus]);
            if j.lite {
                // ear delay from a short history; the shadowed ear is dulled by averaging a few late samples
                let mut x = [0.0f32; PRE + BLOCK]; x[..PRE].copy_from_slice(&self.hist[j.slot]); x[PRE..].copy_from_slice(&self.work[j.lane]); self.hist[j.slot].copy_from_slice(&x[BLOCK..]);
                fn at(x: &[f32; PRE + BLOCK], lag: usize) -> &Buf { let o = PRE - lag.min(PRE); match x[o..o + BLOCK].try_into() { Ok(b) => b, Err(_) => unreachable!() } }
                let l = (v.dl[1 - j.near] as usize).min(PRE - 6); let (a, b, c, e) = (at(&x, l), at(&x, l + 2), at(&x, l + 4), at(&x, l + 6)); let (m, keep) = (j.dark * 0.25, 1.0 - j.dark * 0.75); let mut far = [0.0f32; BLOCK];
                for k in 0..BLOCK { far[k] = a[k] * keep + (b[k] + c[k] + e[k]) * m }
                let (n, f) = (j.near, 1 - j.near); peak = mix(at(&x, v.dl[n] as usize), &mut bus[n], &mut self.send, g[n], d[n], j.wet).max(mix(&far, &mut bus[f], &mut self.send, g[f], d[f], j.wet));
            } else { for e in 0..2 { peak = peak.max(mix(&self.work[j.lane + if j.lanes == 2 { e } else { 0 }], &mut bus[e], &mut self.send, g[e], d[e], j.wet)) } }
            v.level = peak; key.duck = key.duck.max(peak * def.duck); key.top = key.top.max(peak); if def.bus == Bus::Cue { key.cue = key.cue.max(peak * def.duck) } if v.threat > 0.0 { key.threat = key.threat.max(peak * v.threat) }
        }
        self.ln = 0; self.jn = 0;
    }
    pub fn debug_voices(&self) -> impl Iterator<Item = (&'static str, f32)> + '_ { self.v.iter().filter(|v| v.on).map(|v| (DEFS[v.id as usize].name, v.level)) }
}
