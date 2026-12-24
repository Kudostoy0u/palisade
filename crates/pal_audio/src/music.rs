//! Original score. Everything below is composed for PALISADE and rendered from note data at startup.
//!
//! One motif ("the Shoals": D . C# A | A B C# E, a fall answered by a longer climb) is shared by the menu theme,
//! the drop cue, and both stings, so the game has a single musical identity.
use crate::{bank::{make_stem, Stem}, dsp::*, reverb::Fdn};
use pal_core::math::Rng;
use rayon::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Track { Menu, Drop, Tension1, Tension2, Tension3, Victory, Defeat, /// four bars that bring the flight home when boots touch the ground
    Landing, /// fourth tension layer, for the last few players: the motif in minor over running strings
    Final }
impl Track { pub const N: usize = 9; pub const ALL: [Track; 9] = [Track::Menu, Track::Drop, Track::Tension1, Track::Tension2, Track::Tension3, Track::Victory, Track::Defeat, Track::Landing, Track::Final];
    pub fn bpm(self) -> f32 { match self { Track::Menu => 92.0, Track::Drop | Track::Landing => 118.0, Track::Tension1 | Track::Tension2 | Track::Tension3 | Track::Final => 100.0, Track::Victory => 104.0, Track::Defeat => 76.0 } }
    /// samples per 4/4 bar; every piece starts on a bar line
    pub fn bar(self) -> f32 { 240.0 / self.bpm() * SR }
    /// layers that share one playhead
    pub fn layered(self) -> bool { matches!(self, Track::Tension1 | Track::Tension2 | Track::Tension3 | Track::Final) } }

#[derive(Clone, Copy, PartialEq, Debug)]
enum I { Pluck, Mute, Bell, Brass, Horn, Pad, Bass, Pulse, Trem, Kick, Tom, Taiko, Shake, Rim, Clap, Swell, Tick, Str, Flute, Marim, Voice, Crash }
#[derive(Clone, Copy)] struct Note { t: f32, d: f32, m: f32, v: f32, i: I, pan: f32 }
struct Score { bpm: f32, beats: f32, looped: bool, tail: f32, n: Vec<Note>, rng: Rng }
impl Score {
    fn new(bpm: f32, beats: f32, looped: bool, tail: f32) -> Score { Score { bpm, beats, looped, tail, n: vec![], rng: Rng::new(4242) } }
    fn add(&mut self, i: I, t: f32, m: f32, d: f32, v: f32, pan: f32) { self.n.push(Note { t, d, m, v, i, pan }) }
    /// humanised hit
    fn hit(&mut self, i: I, t: f32, m: f32, d: f32, v: f32, pan: f32) { let (a, b) = (self.rng.range(-0.012, 0.012), self.rng.range(0.88, 1.08)); self.add(i, (t + a).max(0.0), m, d, v * b, pan) }
    fn line(&mut self, i: I, start: f32, notes: &[(f32, f32)], v: f32, pan: f32) { let mut t = start; for &(m, d) in notes { if m > 0.0 { self.hit(i, t, m, d, v, pan) } t += d } }
    fn chord(&mut self, i: I, t: f32, ms: &[f32], d: f32, v: f32, spread: f32) { for (k, &m) in ms.iter().enumerate() { let p = if ms.len() > 1 { spread * (2.0 * k as f32 / (ms.len() - 1) as f32 - 1.0) } else { 0.0 }; self.add(i, t, m, d, v, p) } }
}

fn detuned(l: f32, f: f32, ds: &[f32], w: W, vib: f32) -> S { let mut s = S::zero(l); let g = 1.0 / ds.len() as f32; for (k, &d) in ds.iter().enumerate() { let f = f * semis(d / 100.0); s.add(&osc(l, w, k as f32 * 0.37 + 0.1, move |t| f * (1.0 + vib * smooth(0.25, 0.7, t) * (TAU * 5.1 * t).sin())), g, 0.0) } s }
fn voice(n: &Note, spb: f32, seed: u64) -> S {
    let mut r = Rng::new(seed); let f = midi(n.m); let d = n.d * spb; let v = n.v; let ad = |s: S, a: f32, rel: f32| { let hold = d.max(a + 0.01); s.map(move |t, x| x * smooth(0.0, a, t) * if t > hold { (-(t - hold) / rel).exp() } else { 1.0 }) };
    match n.i {
        // plucked string: delay line with fractional tuning, position comb, wooden body
        I::Pluck | I::Mute => {
            let mute = n.i == I::Mute; let l = if mute { 0.30 } else { (d * 1.2 + 0.7).min(2.6) }; let per = SR / f; let lp = if mute { 0.30 } else { 0.62 + 0.2 * v };
            let len = (per - 0.5 - (1.0 - lp) / lp * 0.5).max(4.0); let n0 = len as usize; let fr = len - n0 as f32; let mut buf: Vec<f32> = S::noise((n0 + 4) as f32 / SR + 0.001, &mut r).lp(1800.0 + 5200.0 * v).0; let sz = n0 + 2; buf.truncate(sz);
            let mean = buf.iter().sum::<f32>() / sz as f32; for x in &mut buf { *x -= mean }
            let dec = (-6.9 * per / SR / if mute { 0.22 } else { 2.6 * (220.0 / f).powf(0.35) }).exp(); let (mut w, mut z) = (0usize, 0.0f32);
            let s = S((0..ns(l)).map(|_| { let a = buf[(w + sz - n0) % sz]; let b = buf[(w + sz - n0 - 1) % sz]; let y = a + (b - a) * fr; z += (y - z) * lp; buf[w] = z * dec; w = (w + 1) % sz; y }).collect());
            let k = (per * 0.21) as usize; let c = s.0.clone(); let s = S(s.0.iter().enumerate().map(|(i, x)| x - if i >= k { 0.7 * c[i - k] } else { 0.0 }).collect());
            s.pk(190.0, 1.2, 4.0).pk(420.0, 1.5, 2.5).hi(6000.0, -3.0).map(move |t, x| x * smooth(0.0, 0.0015, t) * (1.0 - smooth(l - 0.12, l, t))).norm().g(v)
        }
        I::Bell => { let t = 0.55 * (880.0 / f).powf(0.4); modal(t * 5.0, &[(f, 1.0, t), (f * 2.0, 0.28, t * 0.6), (f * 3.98, 0.22, t * 0.25), (f * 9.1, 0.06, t * 0.06)]).map(|t, x| x * smooth(0.0, 0.002, t)).finish(0.2).norm().g(v) }
        // brass: saw stack whose brightness follows its own swell
        I::Brass => { let l = d + 0.35; let s = detuned(l, f, &[-6.0, 0.0, 5.0], W::Saw, 0.0035); let b = 2.2 + 5.5 * v; s.vlp(0.85, move |t| (f * (1.1 + b * smooth(0.0, 0.07, t) * (0.62 + 0.38 * (-t / 0.22).exp()) * if t > d { (-(t - d) / 0.08).exp() } else { 1.0 })).min(9000.0)).map(|t, x| x * (1.0 + 0.25 * (-t / 0.05).exp())).drive(1.3).pipe(|s| ad(s, 0.028, 0.085)).finish(0.05).norm().g(v) }
        I::Horn => { let l = d + 0.5; let s = detuned(l, f, &[-4.0, 4.0], W::Saw, 0.0028); s.vlp(0.75, move |t| f * (1.0 + (1.6 + 2.2 * v) * smooth(0.0, 0.22, t))).lp(2400.0).pipe(|s| ad(s, 0.10, 0.16)).finish(0.08).norm().g(v) }
        I::Pad => { let l = d + 1.2; let s = detuned(l, f, &[-11.0, -3.0, 4.0, 10.0], W::Saw, 0.002); s.vlp(0.7, move |t| 500.0 + 900.0 * v + 350.0 * (t * 0.9 + f).sin()).hp(140.0).pipe(|s| ad(s, 0.45, 0.40)).finish(0.1).norm().g(v) }
        I::Bass => { let l = d + 0.25; osc(l, W::Tri, 0.25, move |_| f).mix(osc(l, W::Saw, 0.0, move |_| f).lp(420.0), 0.5, 0.0).drive(1.6).vlp(0.7, |t| 350.0 + 900.0 * (-t / 0.09).exp()).pipe(|s| ad(s, 0.006, 0.07)).finish(0.04).norm().g(v) }
        I::Pulse => { let l = d.min(0.4) + 0.12; detuned(l, f, &[-7.0, 7.0], W::Saw, 0.0).vlp(1.6, move |t| 160.0 + (500.0 + 1600.0 * v) * (-t / 0.07).exp()).drive(1.8).pipe(|s| ad(s, 0.004, 0.04)).finish(0.03).norm().g(v) }
        I::Trem => { let l = d + 0.6; let rate = 13.0; detuned(l, f, &[-9.0, 0.0, 8.0], W::Saw, 0.0).lp4(3200.0).hp(300.0).map(move |t, x| x * (0.55 + 0.45 * (TAU * rate * t).sin().abs())).pipe(|s| ad(s, d * 0.35, 0.2)).finish(0.1).norm().g(v) }
        I::Kick => sine(0.4, |t| 48.0 * (1.0 + 2.4 * (-t / 0.022).exp())).dec(0.001, 0.10).drive(2.0).mix(S::noise(0.03, &mut r).lp(3000.0).dec(0.0003, 0.004), 0.25, 0.0).finish(0.1).norm().g(v),
        I::Tom => { let f = f.max(60.0); sine(0.6, move |t| f * (1.0 + 0.7 * (-t / 0.03).exp())).dec(0.001, 0.13).mix(S::noise(0.1, &mut r).bp(700.0, 0.6).dec(0.0005, 0.016), 0.3, 0.0).mix(sine(0.3, move |_| f * 1.59).dec(0.001, 0.05), 0.35, 0.0).finish(0.1).norm().g(v) }
        I::Taiko => { let f = f.max(40.0); sine(1.1, move |t| f * (1.0 + 0.5 * (-t / 0.045).exp())).dec(0.002, 0.24).drive(1.7).mix(sine(0.5, move |_| f * 1.51).dec(0.001, 0.09), 0.4, 0.0).mix(S::noise(0.2, &mut r).lp(900.0).dec(0.0008, 0.030), 0.55, 0.0).mix(S::noise(0.03, &mut r).hp(1800.0).dec(0.0002, 0.004), 0.16, 0.0).finish(0.3).norm().g(v) }
        I::Shake => S::noise(0.10, &mut r).hp(4200.0).lp(11_000.0).swell(0.018, 0.010, 0.022).finish(0.03).norm().g(v),
        I::Rim => S::zero(0.12).mix(modal(0.12, &[(820.0, 1.0, 0.012), (1730.0, 0.7, 0.009), (2900.0, 0.35, 0.006)]), 1.0, 0.0).mix(S::noise(0.02, &mut r).hp(1500.0).dec(0.0002, 0.003), 0.5, 0.0).finish(0.03).norm().g(v),
        I::Clap => { let mut s = S::zero(0.3); for (k, at) in [0.0, 0.011, 0.021, 0.030].iter().enumerate() { s = s.mix(S::noise(0.2, &mut r).bp(1300.0, 0.9).dec(0.0006, if k == 3 { 0.05 } else { 0.005 }), 0.8, *at) } s.finish(0.08).norm().g(v) }
        I::Swell => { let q = d; S::noise(d + 0.4, &mut r).vbp(0.7, move |t| 500.0 + 6000.0 * (t / q).min(1.0).powi(2)).map(move |t, x| x * if t < q { (t / q).powi(3) } else { (-(t - q) / 0.05).exp() }).finish(0.1).norm().g(v) }
        // strings: seven players, each with their own vibrato and drift
        I::Str => { let l = d + 0.7; let short = d < 0.45; let mut s = S::zero(l); for _ in 0..7 { let (c, vr, vp, dp, p0) = (r.range(-9.0, 9.0), r.range(4.6, 6.0), r.f() * TAU, r.f() * TAU, r.f()); let f = f * semis(c / 100.0); s.add(&osc(l, W::Saw, p0, move |t| f * (1.0 + 0.0032 * smooth(0.12, 0.6, t) * (TAU * vr * t + vp).sin() + 0.0012 * (1.7 * t + dp).sin())), 0.15, 0.0) }
            let bow = S::noise(l, &mut r).bp((f * 5.0).min(5200.0), 0.8).g(0.05); let top = (f * (3.0 + 5.0 * v)).clamp(900.0, 8500.0); s.add(&bow, 1.0, 0.0); s.vlp(0.7, move |t| top * (0.55 + 0.45 * smooth(0.0, if short { 0.03 } else { 0.35 }, t))).pk(480.0, 1.0, 2.0).hp(110.0).pipe(|s| ad(s, if short { 0.022 } else { 0.13 }, if short { 0.07 } else { 0.20 })).finish(0.1).norm().g(v) }
        I::Flute => { let l = d + 0.35; let air = S::noise(l, &mut r).bp((f * 2.0).min(6000.0), 1.4).g(0.16).map(|t, x| x * (0.5 + 1.4 * (-t / 0.05).exp())); let p = move |t: f32| f * (1.0 - 0.012 * (-t / 0.03).exp() + 0.0048 * smooth(0.25, 0.8, t) * (TAU * 5.2 * t).sin()); sine(l, p).mix(sine(l, move |t| 2.0 * p(t)), 0.30 + 0.2 * v, 0.0).mix(sine(l, move |t| 3.0 * p(t)), 0.12, 0.0).mix(air, 0.5, 0.0).map(|t, x| x * (1.0 + 0.10 * smooth(0.25, 0.8, t) * (TAU * 5.2 * t + 0.8).sin())).pipe(|s| ad(s, 0.045, 0.09)).finish(0.06).norm().g(v) }
        I::Marim => { let t = 0.20 * (440.0 / f).powf(0.6); modal((t * 6.0).min(1.6), &[(f, 1.0, t), (f * 3.93, 0.26 * v, t * 0.24), (f * 9.4, 0.10 * v, t * 0.07)]).mix(S::noise(0.02, &mut r).bp(1900.0, 0.8).dec(0.0003, 0.004), 0.22 * v, 0.0).map(|t, x| x * smooth(0.0, 0.0012, t)).finish(0.1).norm().g(v) }
        // a wordless choir: two vowels that open as the note goes on
        I::Voice => { let l = d + 0.9; let s = detuned(l, f, &[-12.0, -5.0, 2.0, 8.0, 13.0], W::Saw, 0.0045); let air = S::noise(l, &mut r).hp(2500.0).lp(7000.0).g(0.03); s.lp(1100.0).pk(620.0, 3.0, 9.0).pk(1120.0, 4.0, 8.0).pk(2750.0, 3.5, 9.0).hp(150.0).mix(air, 0.25, 0.0).pipe(|s| ad(s, 0.28, 0.30)).finish(0.1).norm().g(v) }
        I::Crash => { let l = 2.6; let m = modal(l, &[(3170.0, 0.5, 0.5), (4410.0, 0.5, 0.45), (5830.0, 0.4, 0.38), (7390.0, 0.35, 0.3)]); S::noise(l, &mut r).hp(2600.0).lp(12_500.0).map(|t, x| x * ((-t / 0.10).exp() + 0.55 * (-t / 0.62).exp())).mix(m, 0.10, 0.0).map(|t, x| x * smooth(0.0, 0.004, t)).finish(0.4).norm().g(v) }
        I::Tick => modal(0.1, &[(f, 1.0, 0.014), (f * 2.7, 0.4, 0.007)]).finish(0.03).norm().g(v),
    }
}
trait Pipe: Sized { fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R { f(self) } }
impl Pipe for S {}
/// per-instrument balance and reverb send
fn mixdesk(i: I) -> (f32, f32) { match i { I::Pluck => (0.44, 0.34), I::Mute => (0.30, 0.18), I::Bell => (0.15, 0.55), I::Brass => (0.33, 0.38), I::Horn => (0.27, 0.45), I::Pad => (0.13, 0.45), I::Bass => (0.24, 0.03), I::Pulse => (0.24, 0.08), I::Trem => (0.17, 0.5), I::Kick => (0.34, 0.04), I::Tom => (0.34, 0.25), I::Taiko => (0.40, 0.28), I::Shake => (0.13, 0.12), I::Rim => (0.17, 0.25), I::Clap => (0.20, 0.32), I::Swell => (0.16, 0.35), I::Tick => (0.14, 0.4), I::Str => (0.23, 0.42), I::Flute => (0.20, 0.45), I::Marim => (0.26, 0.28), I::Voice => (0.17, 0.55), I::Crash => (0.15, 0.30) } }

pub struct Mixed { pub l: Vec<f32>, pub r: Vec<f32>, pub looped: bool }
fn mixdown(s: Score, rt: f32) -> Mixed {
    let spb = 60.0 / s.bpm; let body = ns(s.beats * spb); let n = if s.looped { body } else { body + ns(s.tail) };
    let (mut l, mut r, mut send) = (vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]);
    // Equal notes share one of three recordings of themselves, so a long piece costs little more than a short one.
    let mut seen = std::collections::HashMap::new(); let mut uniq: Vec<(Note, u64)> = vec![]; let mut turn = [0u64; 32];
    let pick: Vec<usize> = s.n.iter().map(|q| { let k = q.i as usize; turn[k] += 1; let (d, v) = ((q.d * 8.0).round().max(1.0), (q.v * 14.0).round().max(1.0)); *seen.entry((k, (q.m * 4.0) as i32, d as i32, v as i32, turn[k] % 3)).or_insert_with(|| { uniq.push((Note { d: d / 8.0, v: v / 14.0, ..*q }, turn[k] % 3)); uniq.len() - 1 }) }).collect();
    let tones: Vec<S> = uniq.par_iter().map(|(q, k)| voice(q, spb, q.i as u64 * 131 + (q.m * 4.0) as u64 * 7919 + k * 104_729 + 13)).collect();
    for (q, &u) in s.n.iter().zip(&pick) { let w = &tones[u];
        let (g, sd) = mixdesk(q.i); let a = (q.pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4; let (gl, gr) = (a.cos() * 1.414 * g, a.sin() * 1.414 * g); let at = ns(q.t * spb);
        // looped pieces wrap their note tails onto the start
        for (i, x) in w.0.iter().enumerate() { let mut p = at + i; if p >= n { if s.looped { p %= n } else { break } } l[p] += x * gl; r[p] += x * gr; send[p] += x * g * sd }
    }
    let mut f = Fdn::new(); f.set(rt, 5200.0); f.predelay = 900;
    if s.looped { let k = ns(rt * 1.6).min(n); let (mut a, mut b) = (vec![0.0; k], vec![0.0; k]); f.run(&send[n - k..], &mut a, &mut b, 0.0, 0.0) }
    f.run(&send, &mut l, &mut r, 0.62, 0.0);
    if !s.looped { let k = ns(0.8).min(n); for (i, j) in (n - k..n).enumerate() { let u = 1.0 - i as f32 / k as f32; let u = u * u * (3.0 - 2.0 * u); l[j] *= u; r[j] *= u } }
    let eq = |v: Vec<f32>| { let mut q = [Biquad::hp(34.0, 0.707), Biquad::shelf(120.0, -2.5, false), Biquad::pk(2600.0, 0.6, 2.5), Biquad::shelf(6500.0, 3.0, true)]; let k = if s.looped { n.min(9600) } else { 0 }; for i in n - k..n { let mut x = v[i]; for b in &mut q { x = b.tick(x) } } v.into_iter().map(|mut x| { for b in &mut q { x = b.tick(x) } x }).collect::<Vec<f32>>() };
    let (mut l, mut r) = (eq(l), eq(r));
    // widen: lift the side signal a little
    for (a, b) in l.iter_mut().zip(&mut r) { let (m, d) = ((*a + *b) * 0.5, (*a - *b) * 0.72); *a = m + d; *b = m - d }
    // gentle bus glue: tanh only bends the loudest hits
    for x in l.iter_mut().chain(r.iter_mut()) { *x = (*x * 0.9).tanh() / 0.9 }
    Mixed { l, r, looped: s.looped }
}
pub fn mix(t: Track) -> Mixed { match t { Track::Menu => mixdown(menu(), 2.2), Track::Drop => mixdown(drop_cue(), 1.9), Track::Tension1 => mixdown(tension(1), 2.4), Track::Tension2 => mixdown(tension(2), 1.6), Track::Tension3 => mixdown(tension(3), 1.8), Track::Final => mixdown(tension(4), 2.2), Track::Landing => mixdown(landing(), 2.4), Track::Victory => mixdown(victory(), 2.4), Track::Defeat => mixdown(defeat(), 2.8) } }
/// integrated loudness target per stem, dB
fn target(t: Track) -> f32 { match t { Track::Menu => -17.5, Track::Drop => -17.0, Track::Tension1 => -26.0, Track::Tension2 => -24.0, Track::Tension3 => -21.5, Track::Victory => -13.5, Track::Defeat => -17.0, Track::Landing => -18.5, Track::Final => -21.5 } }
pub fn stereo_loudness(l: &[f32], r: &[f32]) -> f32 { let p = |v: &[f32]| 10f32.powf(loudness(v, 0.0) / 10.0); 10.0 * (p(l) + p(r)).max(1e-12).log10() }
pub fn render(t: Track) -> Stem { let m = mix(t); let g = db(target(t) - stereo_loudness(&m.l, &m.r)); make_stem(&m.l, &m.r, g, m.looped) }

const R: f32 = 0.0; // rest
// chord = (bass, four voicing tones low to high)
type Ch = (f32, [f32; 4]);
const D: Ch = (38.0, [57.0, 62.0, 66.0, 69.0]); const D_FS: Ch = (42.0, [57.0, 62.0, 66.0, 74.0]); const A_CS: Ch = (37.0, [57.0, 61.0, 64.0, 69.0]); const A: Ch = (33.0, [57.0, 61.0, 64.0, 69.0]); const ASUS: Ch = (33.0, [57.0, 62.0, 64.0, 69.0]);
const BM: Ch = (35.0, [54.0, 62.0, 66.0, 69.0]); const G: Ch = (31.0, [55.0, 59.0, 62.0, 69.0]); const EM: Ch = (40.0, [55.0, 59.0, 62.0, 67.0]); const FSM: Ch = (42.0, [57.0, 61.0, 64.0, 66.0]); const C9: Ch = (36.0, [55.0, 60.0, 62.0, 67.0]);
const MOTIF: [&[(f32, f32)]; 8] = [
    &[(74.0, 1.5), (73.0, 0.5), (69.0, 2.0)], &[(69.0, 0.5), (71.0, 0.5), (73.0, 1.0), (76.0, 2.0)], &[(74.0, 1.5), (71.0, 0.5), (66.0, 2.0)], &[(67.0, 0.5), (69.0, 0.5), (71.0, 1.0), (74.0, 2.0)],
    &[(78.0, 1.5), (76.0, 0.5), (74.0, 2.0)], &[(71.0, 1.0), (74.0, 1.0), (76.0, 1.0), (74.0, 1.0)], &[(71.0, 1.5), (69.0, 0.5), (67.0, 1.0), (66.0, 1.0)], &[(64.0, 2.0), (69.0, 2.0)]];

const E: Ch = (40.0, [56.0, 59.0, 64.0, 68.0]); const CM: Ch = (36.0, [55.0, 60.0, 64.0, 67.0]); const B7: Ch = (35.0, [54.0, 59.0, 63.0, 66.0]);
type Line = &'static [(f32, f32)];
/// roots stay in the register small speakers can follow
fn low(c: &Ch) -> f32 { if c.0 < 34.0 { c.0 + 12.0 } else { c.0 } }
impl Score {
    /// everything pitched from note `from` on moves to another key
    fn shift(&mut self, from: usize, by: f32) { for q in &mut self.n[from..] { if !matches!(q.i, I::Kick | I::Tom | I::Taiko | I::Shake | I::Rim | I::Clap | I::Swell | I::Crash) { q.m += by } } }
    /// one bar of a melody per entry; a phrase breathes: it leans in towards its third bar and lets go in the fourth
    fn tune(&mut self, i: I, t: f32, bars: &[Line], v: f32, pan: f32, up: f32) { for (b, m) in bars.iter().enumerate() { let k = [0.90, 0.97, 1.06, 0.93][b % 4]; let m: Vec<_> = m.iter().map(|&(p, d)| (if p > 0.0 { p + up } else { p }, d)).collect(); self.line(i, t + b as f32 * 4.0, &m, v * k, pan) } }
    fn fill(&mut self, t: f32, n: usize, hi: f32, v: f32) { for k in 0..n { self.hit(I::Tom, t + k as f32 * 0.25, hi - k as f32 * 9.0 / n as f32, 0.4, v * (0.75 + 0.35 * k as f32 / n as f32), 0.5 - k as f32 / n as f32) } }
}
/// the motif again, as a singer would take it the second time round: held back, then hurried
const MOTIF_B: [Line; 8] = [&[(74.0, 1.0), (76.0, 0.25), (74.0, 0.25), (73.0, 0.5), (69.0, 2.0)], &[(R, 0.5), (69.0, 0.5), (71.0, 0.5), (73.0, 0.5), (76.0, 1.5), (78.0, 0.5)], &[(74.0, 1.5), (73.0, 0.25), (71.0, 0.25), (66.0, 1.5), (69.0, 0.5)], &[(67.0, 1.0), (71.0, 0.5), (74.0, 1.5), (76.0, 0.5), (74.0, 0.5)],
    &[(78.0, 1.0), (79.0, 0.25), (78.0, 0.25), (76.0, 0.5), (74.0, 2.0)], &[(R, 0.5), (71.0, 0.5), (74.0, 0.5), (79.0, 1.5), (78.0, 0.5), (76.0, 0.5)], &[(76.0, 1.5), (74.0, 0.5), (71.0, 1.0), (67.0, 1.0)], &[(69.0, 1.0), (73.0, 1.0), (76.0, 2.0)]];

/// "First Light on the Shoals": 48 bars, 92 bpm. Dawn (4) - tune on strings of wire (8) - the same tune sung by a flute (8) - horns look out to sea (8)
/// - a still middle in B minor (8) - the tune with everybody, a tone higher (8) - walking home to D (4).
fn menu() -> Score {
    let mut s = Score::new(92.0, 192.0, true, 0.0);
    let prog = [D, G, D, ASUS, D, A_CS, BM, G, D_FS, G, EM, ASUS, D, A_CS, BM, G, D_FS, G, EM, A, G, A, FSM, BM, G, D_FS, C9, A, BM, FSM, G, D_FS, EM, BM, G, B7, D, A_CS, BM, G, D_FS, G, EM, D, E, CM, G, ASUS];
    let pat = [[0, 2, 1, 3, 2, 1, 3, 2], [0, 1, 2, 3, 1, 3, 2, 1], [1, 2, 0, 3, 2, 3, 1, 2], [0, 3, 2, 1, 3, 2, 0, 2], [2, 1, 3, 0, 1, 3, 2, 3]]; let mut key = 0;
    for (b, c) in prog.iter().enumerate() {
        if b == 36 { key = s.n.len() } if b == 44 { s.shift(key, 2.0) }
        let t = b as f32 * 4.0; let sec = match b { 0..=3 => 0, 4..=11 => 1, 12..=19 => 2, 20..=27 => 3, 28..=35 => 4, 36..=43 => 5, _ => 6 }; let (full, still) = (sec == 5, sec == 4); let p = pat[(sec * 2 + b / 2) % 5];
        for k in 0..8 { if (sec == 0 && b < 2 && k % 2 == 1) || (still && k % 4 != 0 && b < 32) { continue } let acc = if k % 4 == 0 { 1.0 } else if k % 2 == 0 { 0.78 } else { 0.62 }; s.hit(I::Pluck, t + k as f32 * 0.5, c.1[p[k]], if still { 2.0 } else { 0.9 }, acc * [0.85, 0.60, 0.60, 0.60, 0.5, 0.60, 0.60][sec], if k % 2 == 0 { -0.42 } else { 0.42 }) }
        s.hit(I::Pluck, t, c.0 + 12.0, 2.5, 0.7, -0.1); s.chord(I::Pad, t, &c.1, 3.9, [0.75, 0.55, 0.5, 0.55, 0.75, 0.8, 0.6][sec], 0.8);
        if sec > 0 { s.add(I::Bass, t, low(c), if sec == 1 || still { 3.4 } else { 1.8 }, 0.62, 0.0); if sec > 1 && !still { s.add(I::Bass, t + 2.5, low(c) + if b % 2 == 1 { 7.0 } else { 0.0 }, 1.2, 0.5, 0.0) } }
        // marimba answers off the beat
        if matches!(sec, 0 | 2 | 5) { for (k, j) in [(1.5, 3), (2.5, 2), (3.0, 3)] { if (b + (k * 2.0) as usize) % 3 != 0 { s.hit(I::Marim, t + k, c.1[j] + 12.0, 0.5, 0.6, 0.55) } } }
        if !still && (sec > 0 || b >= 2) { for k in 0..8 { s.hit(I::Shake, t + k as f32 * 0.5, 60.0, 0.1, if k % 2 == 1 { 0.85 } else { 0.45 }, 0.35) } }
        match sec { 1 => s.hit(I::Taiko, t, 38.0, 1.0, 0.42, 0.0), 2 | 3 | 5 => { s.hit(I::Taiko, t, 38.0, 1.0, 0.62, 0.0); s.hit(I::Taiko, t + 2.5, 38.0, 1.0, 0.45, 0.0); s.hit(I::Tom, t + if b % 2 == 0 { 1.5 } else { 3.5 }, 50.0, 0.5, 0.42, -0.4); s.hit(I::Rim, t + 1.0, 60.0, 0.1, 0.6, 0.25); s.hit(I::Rim, t + 3.0, 60.0, 0.1, 0.7, 0.25) } 4 if b >= 32 => { s.hit(I::Taiko, t, 36.0, 1.0, 0.35 + 0.08 * (b - 32) as f32, 0.0); if b == 35 { s.fill(t + 2.0, 8, 54.0, 0.7) } } _ => {} }
        if full { s.hit(I::Clap, t + 1.0, 60.0, 0.1, 0.6, 0.1); s.hit(I::Clap, t + 3.0, 60.0, 0.1, 0.65, 0.1); s.hit(I::Kick, t + 2.0, 36.0, 0.3, 0.5, 0.0); for k in [1.25, 3.25, 3.75] { s.hit(I::Shake, t + k, 60.0, 0.1, 0.5, 0.35) } }
        if matches!(b, 11 | 19 | 27) { s.fill(t + 3.0, 4, 55.0, 0.6) } if matches!(b, 3 | 11 | 19 | 35) { s.add(I::Swell, t + 1.0, 60.0, 3.0, 0.6, 0.0) } if matches!(b, 20 | 36) { s.add(I::Crash, t, 60.0, 1.0, if b == 36 { 0.9 } else { 0.5 }, 0.2) }
    }
    s.tune(I::Flute, 8.0, &[&[(R, 2.0), (69.0, 0.5), (71.0, 0.5), (73.0, 1.0)], &[(74.0, 2.5), (R, 1.5)]], 0.80, 0.2, 0.0);
    s.tune(I::Pluck, 16.0, &MOTIF, 0.95, 0.12, 0.0); for (t, m) in [(22.0, 88.0), (22.5, 85.0), (30.0, 86.0), (30.5, 83.0), (38.5, 86.0), (46.0, 81.0), (46.5, 88.0)] { s.hit(I::Bell, t, m, 1.0, 0.55, -0.5) }
    s.tune(I::Flute, 48.0, &MOTIF_B, 0.85, 0.18, 0.0); s.tune(I::Str, 48.0, &[&[(66.0, 4.0)], &[(64.0, 4.0)], &[(62.0, 2.0), (61.0, 2.0)], &[(59.0, 4.0)], &[(62.0, 4.0)], &[(67.0, 2.0), (66.0, 2.0)], &[(64.0, 4.0)], &[(64.0, 2.0), (61.0, 2.0)]], 0.6, -0.35, 0.0);
    let sea: [Line; 8] = [&[(67.0, 1.0), (71.0, 1.0), (74.0, 2.0)], &[(73.0, 1.5), (71.0, 0.5), (69.0, 2.0)], &[(69.0, 1.0), (73.0, 1.0), (76.0, 2.0)], &[(74.0, 1.5), (73.0, 0.5), (71.0, 2.0)], &[(71.0, 1.0), (74.0, 1.0), (79.0, 2.0)], &[(78.0, 1.5), (76.0, 0.5), (74.0, 2.0)], &[(76.0, 1.0), (74.0, 1.0), (72.0, 1.0), (67.0, 1.0)], &[(69.0, 3.5), (R, 0.5)]];
    s.tune(I::Horn, 80.0, &sea, 0.72, -0.18, 0.0); s.tune(I::Brass, 96.0, &sea[4..], 0.42, 0.15, 0.0); s.tune(I::Str, 80.0, &[&[(79.0, 4.0)], &[(76.0, 4.0)], &[(81.0, 4.0)], &[(78.0, 4.0)], &[(83.0, 4.0)], &[(81.0, 4.0)], &[(79.0, 4.0)], &[(76.0, 2.0), (73.0, 2.0)]], 0.45, 0.4, 0.0);
    let calm: [Line; 8] = [&[(66.0, 3.0), (69.0, 1.0)], &[(73.0, 2.0), (71.0, 1.0), (69.0, 1.0)], &[(71.0, 3.0), (74.0, 1.0)], &[(78.0, 2.0), (76.0, 1.0), (74.0, 1.0)], &[(79.0, 1.5), (78.0, 0.5), (76.0, 2.0)], &[(74.0, 1.0), (73.0, 1.0), (71.0, 2.0)], &[(74.0, 1.5), (76.0, 0.5), (79.0, 2.0)], &[(78.0, 1.0), (75.0, 3.0)]];
    s.tune(I::Str, 112.0, &calm, 0.8, -0.1, 0.0); s.tune(I::Voice, 128.0, &[&[(67.0, 4.0)], &[(66.0, 4.0)], &[(67.0, 4.0)], &[(66.0, 4.0)]], 0.6, 0.25, 0.0); for (k, m) in [86.0, 85.0, 83.0, 81.0, 88.0, 86.0, 91.0].iter().enumerate() { s.hit(I::Bell, 114.5 + k as f32 * 4.0, *m, 1.5, 0.42, if k % 2 == 0 { 0.5 } else { -0.5 }) }
    let key = s.n.len();
    let last: [Line; 8] = [MOTIF[0], MOTIF[1], MOTIF[2], MOTIF[3], MOTIF[4], MOTIF[5], &[(71.0, 1.0), (69.0, 1.0), (67.0, 0.5), (69.0, 0.5), (73.0, 1.0)], &[(74.0, 3.2), (R, 0.8)]];
    s.tune(I::Brass, 144.0, &last, 0.74, 0.12, 0.0); s.tune(I::Pluck, 144.0, &last, 0.55, 0.3, 0.0); s.tune(I::Horn, 144.0, &[&[(66.0, 3.7)], &[(64.0, 3.7)], &[(62.0, 3.7)], &[(62.0, 3.7)], &[(69.0, 3.7)], &[(67.0, 3.7)], &[(64.0, 3.7)], &[(66.0, 3.7)]], 0.55, -0.35, 0.0);
    s.tune(I::Str, 144.0, &[&[(81.0, 2.0), (78.0, 2.0)], &[(81.0, 2.0), (85.0, 2.0)], &[(86.0, 2.0), (83.0, 2.0)], &[(83.0, 2.0), (86.0, 2.0)], &[(90.0, 2.0), (86.0, 2.0)], &[(83.0, 2.0), (91.0, 2.0)], &[(88.0, 2.0), (83.0, 2.0)], &[(86.0, 4.0)]], 0.42, 0.45, 0.0); s.tune(I::Voice, 160.0, &[&[(69.0, 4.0)], &[(71.0, 4.0)], &[(67.0, 4.0)], &[(69.0, 4.0)]], 0.55, -0.2, 0.0);
    for b in 0..4 { for (k, m) in [81.0, 86.0, 88.0, 93.0].iter().enumerate() { s.hit(I::Bell, 150.0 + b as f32 * 8.0 + k as f32 * 0.5, *m - if b == 1 { 2.0 } else { 0.0 }, 0.8, 0.4, 0.55) } } s.shift(key, 2.0);
    s.tune(I::Pluck, 176.0, &[&[(76.0, 1.5), (75.0, 0.5), (71.0, 2.0)], &[(72.0, 0.5), (74.0, 0.5), (76.0, 1.0), (79.0, 2.0)], &[(79.0, 1.5), (78.0, 0.5), (74.0, 2.0)], &[(74.0, 2.0), (69.0, 2.0)]], 0.85, 0.1, 0.0); s.tune(I::Horn, 176.0, &[&[(64.0, 4.0)], &[(64.0, 4.0)], &[(62.0, 4.0)], &[(62.0, 2.0), (64.0, 2.0)]], 0.4, -0.3, 0.0);
    s
}
const FAN: [Line; 8] = [&[(66.0, 3.0), (69.0, 1.0)], &[(71.0, 4.0)], &[(67.0, 3.0), (71.0, 1.0)], &[(73.0, 4.0)], &[(74.0, 1.5), (73.0, 0.5), (69.0, 2.0)], &[(69.0, 0.5), (71.0, 0.5), (73.0, 1.0), (74.0, 2.0)], &[(71.0, 3.0), (74.0, 1.0)], &[(76.0, 4.0)]];
/// "Hatch Open": 60 bars at 118, B minor leaning to D, for the flight and the fall. Engines (4) - horns (8) - brass (8) - weightless (8) - strings climb (8)
/// - held breath (4) - the island theme in full (16) - back to the engines (4).
fn drop_cue() -> Score {
    let mut s = Score::new(118.0, 240.0, true, 0.0);
    let prog = [BM, BM, BM, BM, BM, BM, G, A, BM, D_FS, G, A, EM, EM, G, G, BM, A_CS, G, ASUS, G, G, A, A, BM, BM, D_FS, D_FS, EM, FSM, G, A, EM, FSM, G, ASUS, ASUS, ASUS, A, A, D, A_CS, BM, G, D, A_CS, G, A, BM, FSM, G, D_FS, EM, BM, G, A, BM, BM, G, ASUS];
    for (b, c) in prog.iter().enumerate() {
        let t = b as f32 * 4.0; let sec = match b { 0..=3 => 0, 4..=11 => 1, 12..=19 => 2, 20..=27 => 3, 28..=35 => 4, 36..=39 => 5, 40..=55 => 6, _ => 7 }; let drive = !matches!(sec, 3 | 5); let hi = matches!(sec, 2 | 6);
        // sixteenths grouped 3-3-3-3-2-2, turned round every other section
        let steps: [usize; 6] = match sec { 2 | 6 if b % 4 == 3 => [2, 2, 3, 3, 3, 3], 4 => [3, 3, 2, 3, 3, 2], _ => [3, 3, 3, 3, 2, 2] }; let mut k = 0;
        for step in steps { for j in 0..step { if sec == 3 && j > 0 { continue } let m = if j == 0 { c.1[if (b + k) % 5 == 0 { 3 } else { 2 }] + 12.0 } else { c.1[[0, 1, 3][(k + j + b) % 3]] }; s.hit(I::Mute, t + (k + j) as f32 * 0.25, m, 0.25, if j == 0 { 0.92 } else { 0.48 }, if (k + j) % 2 == 0 { -0.5 } else { 0.5 }) } if drive { s.hit(I::Pluck, t + k as f32 * 0.25, c.1[2] + 12.0, 0.7, 0.45, 0.0) } k += step }
        for k in 0..8 { if drive || k % 4 == 0 { s.add(I::Pulse, t + k as f32 * 0.5, low(c), if drive { 0.4 } else { 1.5 }, if k % 2 == 0 { 0.7 } else { 0.5 }, 0.0) } }
        s.chord(if sec == 3 { I::Voice } else { I::Pad }, t, &c.1, 3.9, if hi { 0.9 } else { 0.6 }, 0.8);
        if drive { for (k, v) in [(0.0, 0.95), (1.5, 0.6), (3.0, 0.7)] { s.hit(I::Taiko, t + k, 40.0, 1.0, v, 0.0) } s.hit(I::Tom, t + 0.75, 52.0, 0.4, 0.45, -0.5); s.hit(I::Tom, t + 2.25, 47.0, 0.4, 0.5, 0.5); if b % 2 == 1 { s.hit(I::Tom, t + 3.5, 45.0, 0.4, 0.55, 0.2) }
            for k in 0..16 { if k % 4 != 0 { s.hit(I::Shake, t + k as f32 * 0.25, 60.0, 0.1, if k % 4 == 2 { 0.9 } else { 0.42 }, 0.4) } } if matches!(sec, 1 | 2 | 4 | 6) { s.hit(I::Clap, t + 1.0, 60.0, 0.1, 0.5, 0.0); s.hit(I::Clap, t + 3.0, 60.0, 0.1, 0.55, 0.0) } if sec == 6 { s.hit(I::Kick, t + 2.0, 36.0, 0.3, 0.6, 0.0) } }
        else { s.hit(I::Taiko, t, 36.0, 1.0, if sec == 5 { 0.5 + 0.12 * (b - 36) as f32 } else { 0.55 }, 0.0) }
        if matches!(b, 3 | 11 | 19 | 27 | 35 | 39 | 47) { s.add(I::Swell, t, 60.0, 4.0, 0.85, 0.0) } if matches!(b, 11 | 19 | 35 | 39 | 47 | 55) { s.fill(t + 2.0, 8, 55.0, 0.65) } if matches!(b, 4 | 12 | 28 | 40 | 48) { s.add(I::Crash, t, 60.0, 1.0, if b >= 40 { 0.9 } else { 0.6 }, -0.2) }
    }
    s.tune(I::Horn, 16.0, &FAN, 0.75, -0.2, 0.0);
    let top: [Line; 8] = [&[(76.0, 1.5), (74.0, 0.5), (71.0, 2.0)], &[(71.0, 0.5), (74.0, 0.5), (76.0, 1.0), (79.0, 2.0)], &[(78.0, 1.5), (76.0, 0.5), (74.0, 2.0)], &[(71.0, 1.0), (74.0, 1.0), (76.0, 2.0)], &[(78.0, 1.5), (76.0, 0.5), (74.0, 2.0)], &[(73.0, 0.5), (74.0, 0.5), (76.0, 1.0), (73.0, 2.0)], &[(74.0, 2.0), (71.0, 2.0)], &[(76.0, 4.0)]];
    s.tune(I::Brass, 48.0, &top, 0.7, 0.12, 0.0); s.tune(I::Horn, 48.0, &top, 0.6, -0.25, -12.0);
    s.tune(I::Flute, 80.0, &[&[(R, 1.0), (74.0, 1.0), (71.0, 2.0)], &[(R, 1.0), (79.0, 3.0)], &[(R, 1.0), (76.0, 1.0), (73.0, 2.0)], &[(R, 1.0), (81.0, 3.0)], &[(R, 1.0), (78.0, 1.0), (74.0, 2.0)], &[(71.0, 1.0), (74.0, 1.0), (78.0, 2.0)], &[(81.0, 3.0), (78.0, 1.0)], &[(74.0, 4.0)]], 0.7, 0.3, 0.0);
    let climb: [Line; 8] = [&[(67.0, 1.0), (69.0, 1.0), (71.0, 2.0)], &[(69.0, 1.0), (71.0, 1.0), (73.0, 2.0)], &[(71.0, 1.0), (73.0, 1.0), (74.0, 2.0)], &[(73.0, 1.0), (74.0, 1.0), (76.0, 2.0)], &[(79.0, 1.5), (78.0, 0.5), (76.0, 2.0)], &[(81.0, 1.5), (79.0, 0.5), (78.0, 2.0)], &[(83.0, 1.5), (81.0, 0.5), (79.0, 2.0)], &[(81.0, 4.0)]];
    s.tune(I::Str, 112.0, &climb, 0.85, -0.1, 0.0); s.tune(I::Str, 112.0, &climb, 0.6, 0.35, -12.0); s.tune(I::Trem, 144.0, &[&[(81.0, 4.0)], &[(81.0, 4.0)], &[(85.0, 4.0)], &[(88.0, 4.0)]], 0.7, 0.1, 0.0);
    s.tune(I::Brass, 160.0, &[MOTIF[0], MOTIF[1], MOTIF[2], MOTIF[3], MOTIF[0], MOTIF[1], &[(74.0, 1.0), (79.0, 1.0), (78.0, 1.0), (74.0, 1.0)], &[(76.0, 4.0)]], 0.78, 0.1, 0.0); s.tune(I::Voice, 160.0, &[&[(69.0, 4.0)], &[(69.0, 4.0)], &[(66.0, 4.0)], &[(67.0, 4.0)], &[(74.0, 4.0)], &[(73.0, 4.0)], &[(71.0, 4.0)], &[(73.0, 4.0)]], 0.7, -0.3, 0.0);
    s.tune(I::Brass, 192.0, &[FAN[0], FAN[5], FAN[2], FAN[4], &[(76.0, 1.5), (78.0, 0.5), (79.0, 2.0)], &[(78.0, 1.5), (76.0, 0.5), (74.0, 2.0)], FAN[6], FAN[7]], 0.75, 0.1, 0.0); s.tune(I::Horn, 192.0, &[&[(62.0, 2.0), (66.0, 2.0)], &[(64.0, 4.0)], &[(62.0, 2.0), (67.0, 2.0)], &[(66.0, 4.0)], &[(67.0, 2.0), (71.0, 2.0)], &[(66.0, 4.0)], &[(67.0, 4.0)], &[(69.0, 4.0)]], 0.65, -0.3, 0.0);
    s.tune(I::Str, 192.0, &[&[(78.0, 4.0)], &[(81.0, 4.0)], &[(83.0, 4.0)], &[(86.0, 4.0)], &[(88.0, 4.0)], &[(86.0, 4.0)], &[(83.0, 2.0), (86.0, 2.0)], &[(85.0, 4.0)]], 0.5, 0.45, 0.0);
    s
}
/// Boots on the ground: the flight's pulse runs out under the first half of the motif, which for once comes home.
fn landing() -> Score {
    let mut s = Score::new(118.0, 14.0, false, 2.8);
    s.hit(I::Taiko, 0.0, 38.0, 1.0, 0.95, 0.0); s.add(I::Crash, 0.0, 60.0, 1.0, 0.55, 0.1); for (t, c, d) in [(0.0, D, 4.0), (4.0, G, 4.0), (8.0, D, 6.0)] { s.chord(I::Pad, t, &c.1, d * 0.98, 0.7, 0.8); s.chord(I::Str, t, &c.1[1..], d * 0.96, 0.4, 0.6); s.add(I::Bass, t, low(&c), d * 0.9, 0.65, 0.0); for (k, m) in c.1.iter().enumerate() { s.hit(I::Pluck, t + k as f32 * 0.07, *m, d.min(3.0), 0.7, -0.4 + 0.27 * k as f32) } }
    for k in 0..14 { let u = k as f32 / 14.0; s.hit(I::Mute, 0.5 + k as f32 * 0.5, D.1[[2, 1, 3, 1][k % 4]] + if k % 4 == 0 { 12.0 } else { 0.0 }, 0.25, 0.75 * (1.0 - u), if k % 2 == 0 { -0.5 } else { 0.5 }) }
    s.line(I::Flute, 1.0, &[(74.0, 1.5), (73.0, 0.5), (69.0, 2.0), (69.0, 0.5), (71.0, 0.5), (74.0, 1.0), (78.0, 5.0)], 0.8, 0.15); s.hit(I::Taiko, 8.0, 38.0, 1.0, 0.5, 0.0); for (k, m) in [86.0, 90.0, 93.0].iter().enumerate() { s.hit(I::Bell, 9.0 + k as f32 * 0.5, *m, 1.5, 0.45, 0.5 - 0.4 * k as f32) }
    s
}
/// "Closing Water": four sample-locked layers, 52 bars at 100 bpm, D minor with E-flat pressure. 1 = pulse and drone, 2 = motion, 3 = weight, 4 = the last few.
fn tension(layer: u8) -> Score {
    const DM: Ch = (38.0, [57.0, 62.0, 65.0, 69.0]); const D9: Ch = (38.0, [57.0, 62.0, 64.0, 69.0]); const EB: Ch = (39.0, [58.0, 63.0, 67.0, 70.0]); const EBT: Ch = (39.0, [58.0, 63.0, 67.0, 69.0]); const BB: Ch = (34.0, [58.0, 62.0, 65.0, 69.0]); const BBT: Ch = (34.0, [58.0, 62.0, 64.0, 67.0]); const F: Ch = (41.0, [57.0, 60.0, 65.0, 69.0]); const GM: Ch = (43.0, [55.0, 58.0, 62.0, 67.0]); const A7: Ch = (45.0, [57.0, 61.0, 64.0, 67.0]); const DB: Ch = (37.0, [56.0, 61.0, 65.0, 68.0]); const FD: Ch = (42.0, [57.0, 60.0, 63.0, 66.0]);
    let two = [DM, D9, EB, DM, BB, BBT, CM, EBT, DM, F, EB, D9, GM, GM, A7, A7, BB, CM, DM, EB, DB, EB, FD, A7, EBT, A7]; // two bars each
    let mut s = Score::new(100.0, 208.0, true, 0.0);
    for i in 0..52usize {
        let t = i as f32 * 4.0; let (r, c) = (two[i / 2].0, two[i / 2].1); let sec = i / 8; let end = i % 8 == 7 || i == 51;
        match layer {
            1 => {
                if i % 2 == 0 { s.add(I::Pad, t, r + 12.0, 7.8, 0.26, -0.4); s.add(I::Pad, t, c[[3, 2, 3, 1, 2, 3, 0][sec]] + if sec % 3 == 1 { 12.0 } else { 0.0 }, 7.8, 0.50, 0.4); s.add(I::Bass, t, r, 7.0, 0.18, 0.0);
                    // somebody else is out there: one long string note, never at the same place twice in a row
                    let u = i / 2; s.hit(I::Str, t + [1.0, 2.5, 0.5, 3.0, 2.0][u % 5], c[(u * 3 + sec) % 4] + 12.0, [5.0, 3.5, 6.0][u % 3], 0.62, if u % 2 == 0 { -0.35 } else { 0.35 }); if u % 3 == 1 { s.hit(I::Str, t + 6.5, c[(u + 2) % 4] + 12.0, 1.4, 0.5, 0.1) } if sec % 2 == 1 { s.add(I::Voice, t, c[1], 7.4, 0.35, 0.3) } }
                s.hit(I::Taiko, t, 41.0, 1.0, 0.40, 0.0); s.hit(I::Taiko, t + [0.75, 0.75, 1.0, 0.5, 0.75, 1.5, 0.75][sec], 41.0, 1.0, 0.25, 0.0); if sec == 3 || sec == 5 { s.hit(I::Taiko, t + 2.75, 41.0, 1.0, 0.21, 0.0) }
                let ticks: &[f32] = [&[1.5, 2.5, 3.5][..], &[1.5, 2.0, 3.5], &[0.5, 2.5, 3.25], &[1.0, 2.5, 3.0, 3.5], &[1.5, 2.5, 3.5], &[0.5, 1.5, 2.75, 3.5], &[1.5, 3.5]][sec]; for (k, at) in ticks.iter().enumerate() { s.hit(I::Tick, t + at, if k == 1 { 86.0 } else { 88.0 }, 0.1, 0.5, if k % 2 == 1 { -0.6 } else { 0.6 }) }
                if i % 4 == 3 { let (a, b) = (c[3] + 12.0, c[2] + if sec % 2 == 0 { 12.0 } else { 24.0 }); s.hit(I::Bell, t + 2.0, a, 2.0, 0.5, 0.3); s.hit(I::Bell, t + if sec % 3 == 0 { 3.0 } else { 2.75 }, b, 2.0, 0.42, -0.3) }
            }
            2 => {
                const ON: [[u8; 16]; 4] = [[1, 0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1, 0, 1, 1, 0], [1, 0, 0, 1, 0, 1, 1, 0, 1, 0, 1, 1, 0, 1, 0, 1], [1, 1, 0, 1, 1, 0, 1, 0, 1, 1, 0, 1, 1, 0, 1, 1], [1, 0, 1, 0, 1, 1, 0, 1, 1, 0, 1, 0, 1, 1, 1, 0]]; const GO: [[usize; 8]; 4] = [[0, 1, 2, 1, 3, 1, 2, 0], [0, 2, 1, 3, 2, 1, 0, 1], [3, 2, 1, 0, 2, 1, 3, 1], [0, 1, 3, 2, 0, 2, 1, 3]];
                let (on, go) = (ON[(sec + (i % 4 == 3) as usize) % 4], GO[sec % 4]); for k in 0..16 { if on[k] == 1 { s.hit(I::Mute, t + k as f32 * 0.25, c[go[k % 8]], 0.25, if k % 8 == 0 { 0.95 } else { 0.62 }, if k % 2 == 0 { -0.45 } else { 0.45 }) } }
                if sec != 3 { for k in 0..8 { if sec == 5 && k % 2 == 1 { continue } s.add(I::Pulse, t + k as f32 * 0.5, if k == 7 && i % 2 == 1 { r + 7.0 } else { r }, 0.35, if k % 4 == 0 { 0.75 } else { 0.5 }, 0.0) } } else if i % 2 == 0 { s.add(I::Bass, t, r, 7.5, 0.7, 0.0) }
                s.hit(I::Tom, t + 1.5, 45.0, 0.4, 0.55, -0.4); s.hit(I::Tom, t + [3.25, 2.75, 3.5][i % 3], 50.0, 0.4, 0.5, 0.4); s.hit(I::Rim, t + 1.0, 60.0, 0.1, 0.7, 0.2); s.hit(I::Rim, t + 3.0, 60.0, 0.1, 0.8, 0.2); if sec % 2 == 1 { for (k, j) in [(0.5, 3), (2.0, 2), (3.5, 3)] { s.hit(I::Marim, t + k, c[j] + 12.0, 0.5, 0.5, 0.6) } }
            }
            3 => {
                let beat: &[(f32, f32)] = if sec % 2 == 0 { &[(0.0, 1.0), (0.75, 0.6), (1.5, 0.85), (2.5, 0.7), (3.0, 0.9), (3.5, 0.6)] } else { &[(0.0, 1.0), (1.0, 0.6), (1.5, 0.8), (2.0, 0.7), (3.0, 0.95), (3.75, 0.6)] }; for &(k, v) in beat { s.hit(I::Taiko, t + k, 40.0, 1.0, v, 0.0) }
                for k in 0..16 { s.hit(I::Shake, t + k as f32 * 0.25, 60.0, 0.1, if k % 4 == 2 { 1.0 } else { 0.5 }, 0.4) } s.hit(I::Clap, t + 1.0, 60.0, 0.1, 0.7, 0.0); s.hit(I::Clap, t + 3.0, 60.0, 0.1, 0.75, 0.0);
                if i % 2 == 0 { s.chord(I::Trem, t, &[c[2] + 12.0, c[3] + 12.0], 7.6, 0.7, 0.7); for (m, g) in [(r + 12.0, 0.8), (c[1], 0.7), (c[2], 0.7)] { s.add(I::Brass, t, m, 0.8, g, 0.1); s.add(I::Brass, t + if sec % 2 == 0 { 1.5 } else { 2.5 }, m, 0.4, g * 0.75, 0.1) } s.add(I::Horn, t + 4.0, c[1], 3.4, 0.5, -0.3) }
                if end { s.add(I::Swell, t, 60.0, 4.0, 0.8, 0.0); s.fill(t + 2.5, 6, 52.0, 0.75) } if i % 16 == 0 { s.add(I::Crash, t, 60.0, 1.0, 0.7, 0.0) }
            }
            _ => {
                // two heartbeats a bar under strings that will not stop
                for k in [0.0, 0.35, 2.0, 2.35] { s.hit(I::Kick, t + k, 36.0, 0.3, if k == 0.0 || k == 2.0 { 0.75 } else { 0.5 }, 0.0) } let go = [[0, 1, 2, 1, 3, 2, 1, 2], [3, 1, 2, 0, 3, 1, 2, 1], [0, 2, 3, 2, 1, 2, 3, 1]][(sec + i % 2) % 3]; for k in 0..16 { s.hit(I::Str, t + k as f32 * 0.25, c[go[k % 8]] + 12.0, 0.25, if k % 4 == 0 { 0.8 } else { 0.5 }, if k % 2 == 0 { -0.3 } else { 0.3 }) }
            }
        }
    }
    if layer == 4 {
        let th: [&[(f32, f32)]; 13] = [&[(74.0, 3.0), (72.0, 1.0), (69.0, 4.0), (69.0, 1.0), (70.0, 1.0), (72.0, 2.0), (76.0, 4.0)], &[(75.0, 3.0), (74.0, 1.0), (70.0, 4.0), (69.0, 6.0), (R, 2.0)], &[(77.0, 3.0), (74.0, 1.0), (70.0, 4.0), (74.0, 2.0), (76.0, 2.0), (79.0, 4.0)], &[(76.0, 3.0), (74.0, 1.0), (72.0, 4.0), (75.0, 2.0), (74.0, 2.0), (70.0, 4.0)], &[(81.0, 3.0), (79.0, 1.0), (77.0, 4.0), (77.0, 1.0), (79.0, 1.0), (81.0, 2.0), (84.0, 4.0)], &[(82.0, 3.0), (79.0, 1.0), (75.0, 4.0), (76.0, 6.0), (R, 2.0)], &[(79.0, 3.0), (77.0, 1.0), (74.0, 4.0), (74.0, 2.0), (70.0, 2.0), (67.0, 4.0)], &[(73.0, 4.0), (76.0, 4.0), (79.0, 4.0), (81.0, 4.0)],
            &[(82.0, 3.0), (81.0, 1.0), (77.0, 4.0), (79.0, 2.0), (77.0, 2.0), (76.0, 4.0)], &[(77.0, 3.0), (76.0, 1.0), (74.0, 4.0), (75.0, 8.0)], &[(80.0, 4.0), (77.0, 4.0), (79.0, 4.0), (75.0, 4.0)], &[(78.0, 4.0), (75.0, 4.0), (76.0, 4.0), (73.0, 4.0)], &[(75.0, 4.0), (79.0, 4.0), (76.0, 7.5), (R, 0.5)]];
        for (k, m) in th.iter().enumerate() { let t = k as f32 * 16.0; s.line(I::Voice, t, m, 0.75, 0.1); if k % 4 != 0 { s.line(I::Horn, t, &m.iter().map(|&(p, d)| (if p > 0.0 { p - 12.0 } else { p }, d)).collect::<Vec<_>>(), 0.65, -0.25) } }
    }
    s
}
/// The motif pressed into a fanfare, then the whole island theme at a run, and a last long D with an added ninth.
fn victory() -> Score {
    let mut s = Score::new(104.0, 58.0, false, 3.2);
    for (k, v) in [(0.0, 1.0), (1.5, 0.7), (2.0, 0.8), (4.0, 1.0), (5.5, 0.7), (6.0, 0.8), (7.0, 0.85), (7.5, 0.9), (8.0, 1.0)] { s.hit(I::Taiko, k, 40.0, 1.0, v, 0.0) } s.add(I::Crash, 0.0, 60.0, 1.0, 0.7, 0.0); s.add(I::Swell, 5.0, 60.0, 3.0, 0.9, 0.0); s.add(I::Crash, 8.0, 60.0, 1.0, 1.0, 0.1);
    s.line(I::Brass, 0.0, &[(74.0, 1.0), (73.0, 0.5), (69.0, 1.5), (69.0, 0.25), (71.0, 0.25), (73.0, 0.5), (76.0, 1.5), (74.0, 0.5), (76.0, 1.0), (79.0, 1.0), (78.0, 5.0)], 0.9, 0.1);
    s.line(I::Horn, 0.0, &[(66.0, 1.5), (62.0, 1.5), (64.0, 1.0), (69.0, 2.0), (67.0, 1.0), (71.0, 1.0), (69.0, 5.0)], 0.8, -0.3);
    let run = [D, A_CS, BM, G, D_FS, G, EM, A]; let mut all = vec![(0.0, D, 1.5), (1.5, BM, 1.5), (3.0, A_CS, 1.0), (4.0, D_FS, 2.0), (6.0, G, 2.0), (8.0, D, 7.5)]; for (k, c) in run.iter().enumerate() { all.push((16.0 + 4.0 * k as f32, *c, 4.0)) } all.extend([(48.0, C9, 2.0), (50.0, G, 2.0), (52.0, D, 6.0)]);
    for (t, c, d) in all { s.chord(I::Pad, t, &c.1, d * 0.98, 0.85, 0.8); s.add(I::Bass, t, low(&c), d * 0.95, 0.8, 0.0); for (k, m) in c.1.iter().enumerate() { s.hit(I::Pluck, t + k as f32 * 0.06, *m, d.min(4.0), 0.75, -0.4 + 0.27 * k as f32) } if t >= 48.0 { s.chord(I::Voice, t, &c.1, d * 0.95, 0.6, 0.6); s.chord(I::Str, t, &[c.1[2] + 12.0, c.1[3] + 12.0], d * 0.95, 0.6, 0.6) } }
    for (k, m) in [74.0, 78.0, 81.0, 86.0, 88.0, 90.0, 93.0, 98.0].iter().enumerate() { s.hit(I::Bell, 8.0 + k as f32 * 0.25, *m, 1.0, 0.7 - 0.04 * k as f32, -0.6 + 0.17 * k as f32) }
    // from bar five: the menu theme, faster, with the counter-tune it always had room for
    for b in 0..8 { let t = 16.0 + b as f32 * 4.0; let c = run[b].1; for k in 0..8 { s.hit(I::Shake, t + k as f32 * 0.5, 60.0, 0.1, if k % 2 == 1 { 0.9 } else { 0.5 }, 0.35); s.hit(I::Marim, t + k as f32 * 0.5, c[[0, 2, 1, 3, 2, 3, 1, 2][(k + b) % 8]] + 12.0, 0.4, if k % 2 == 0 { 0.6 } else { 0.42 }, 0.5) } for (k, v) in [(0.0, 0.9), (1.5, 0.55), (2.5, 0.7)] { s.hit(I::Taiko, t + k, 40.0, 1.0, v, 0.0) } s.hit(I::Clap, t + 1.0, 60.0, 0.1, 0.6, 0.0); s.hit(I::Clap, t + 3.0, 60.0, 0.1, 0.65, 0.0); s.add(I::Bass, t + 2.5, low(&run[b]), 1.2, 0.6, 0.0) }
    s.fill(14.0, 8, 55.0, 0.7); s.fill(46.0, 8, 57.0, 0.8); s.add(I::Swell, 45.0, 60.0, 3.0, 0.8, 0.0); s.tune(I::Brass, 16.0, &MOTIF[..7], 0.8, 0.12, 0.0); s.line(I::Brass, 44.0, &[(73.0, 1.0), (74.0, 1.0), (76.0, 2.0), (79.0, 2.0), (79.0, 1.0), (81.0, 1.0), (78.0, 6.0)], 0.85, 0.1);
    s.tune(I::Str, 16.0, &[&[(81.0, 2.0), (78.0, 2.0)], &[(81.0, 2.0), (85.0, 2.0)], &[(86.0, 2.0), (83.0, 2.0)], &[(83.0, 2.0), (86.0, 2.0)], &[(90.0, 2.0), (86.0, 2.0)], &[(83.0, 2.0), (91.0, 2.0)], &[(88.0, 2.0), (83.0, 2.0)], &[(85.0, 4.0)]], 0.5, 0.45, 0.0); s.tune(I::Horn, 16.0, &[&[(66.0, 3.7)], &[(64.0, 3.7)], &[(62.0, 3.7)], &[(62.0, 3.7)], &[(69.0, 3.7)], &[(67.0, 3.7)], &[(64.0, 3.7)], &[(64.0, 3.7)]], 0.6, -0.35, 0.0);
    for k in [48.0, 50.0, 52.0] { s.hit(I::Taiko, k, 38.0, 1.0, 1.0, 0.0); s.add(I::Crash, k, 60.0, 1.0, if k == 52.0 { 1.0 } else { 0.5 }, 0.0) } for (k, m) in [74.0, 81.0, 86.0, 88.0, 93.0].iter().enumerate() { s.hit(I::Bell, 53.0 + k as f32 * 0.5, *m, 1.5, 0.6, -0.5 + 0.25 * k as f32) }
    s
}
/// The motif alone, slower; strings take it over and turn it towards home: "next time", not "game over".
fn defeat() -> Score {
    let mut s = Score::new(76.0, 26.0, false, 3.4);
    s.line(I::Pluck, 0.0, &[(74.0, 1.5), (73.0, 0.5), (69.0, 2.0), (67.0, 0.75), (66.0, 0.75), (64.0, 2.0), (66.0, 0.5), (69.0, 4.0)], 0.9, 0.05);
    for (k, (t, c, d)) in [(0.0, BM, 2.0), (2.0, FSM, 2.0), (4.0, G, 2.0), (6.0, EM, 2.0), (8.0, D, 4.0), (12.0, G, 2.0), (14.0, D_FS, 2.0), (16.0, EM, 2.0), (18.0, ASUS, 2.0), (20.0, D, 6.0)].into_iter().enumerate() { s.chord(I::Pad, t, &c.1, d * 0.98, 0.7, 0.8); s.add(I::Bass, t, low(&c), d * 0.9, 0.6, 0.0); for (j, m) in [0, 2, 1].iter().enumerate() { s.hit(I::Pluck, t + 0.5 + j as f32 * 0.5, c.1[(*m + k / 5) % 4], 1.2, 0.40, -0.4 + 0.4 * j as f32) } }
    s.line(I::Horn, 4.0, &[(62.0, 2.0), (59.0, 2.0), (57.0, 3.6)], 0.5, -0.3); s.line(I::Str, 12.0, &[(74.0, 1.5), (71.0, 0.5), (69.0, 2.0), (67.0, 0.5), (69.0, 0.5), (71.0, 1.0), (74.0, 1.0), (73.0, 1.0), (74.0, 5.0)], 0.75, -0.1); s.line(I::Voice, 16.0, &[(67.0, 2.0), (64.0, 2.0), (66.0, 5.0)], 0.45, 0.25);
    for (t, v) in [(0.0, 0.55), (8.0, 0.45), (20.0, 0.4)] { s.hit(I::Taiko, t, 36.0, 1.0, v, 0.0) } for (t, m) in [(9.0, 81.0), (9.75, 86.0), (21.0, 78.0), (21.75, 81.0), (22.5, 86.0)] { s.hit(I::Bell, t, m, 2.0, 0.45, if m > 80.0 { 0.4 } else { -0.4 }) }
    s
}
