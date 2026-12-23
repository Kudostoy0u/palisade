//! Offline synthesis toolkit: a fluent mono signal type, filters, resonators, grains, loudness metering.
//! Everything here runs at bank-render time, never in the audio callback.
use pal_core::math::Rng;
pub const SR: f32 = 48_000.0;
pub const TAU: f32 = std::f32::consts::TAU;
#[inline] pub fn ns(secs: f32) -> usize { (secs.max(0.0) * SR) as usize }
#[inline] pub fn db(d: f32) -> f32 { 10f32.powf(d / 20.0) }
#[inline] pub fn to_db(x: f32) -> f32 { 20.0 * x.max(1e-9).log10() }
#[inline] pub fn semis(s: f32) -> f32 { 2f32.powf(s / 12.0) }
#[inline] pub fn midi(m: f32) -> f32 { 440.0 * semis(m - 69.0) }
#[inline] pub fn smooth(a: f32, b: f32, x: f32) -> f32 { let t = ((x - a) / (b - a)).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

#[derive(Clone, Copy, Default)]
pub struct Biquad { b0: f32, b1: f32, b2: f32, a1: f32, a2: f32, z1: f32, z2: f32 }
impl Biquad {
    pub fn raw(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Self { Biquad { b0: b0 / a0, b1: b1 / a0, b2: b2 / a0, a1: a1 / a0, a2: a2 / a0, z1: 0.0, z2: 0.0 } }
    fn w(f: f32, q: f32) -> (f32, f32) { let w = TAU * f.clamp(5.0, SR * 0.47) / SR; (w.cos(), w.sin() / (2.0 * q)) }
    pub fn lp(f: f32, q: f32) -> Self { let (c, a) = Self::w(f, q); Self::raw((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + a, -2.0 * c, 1.0 - a) }
    pub fn hp(f: f32, q: f32) -> Self { let (c, a) = Self::w(f, q); Self::raw((1.0 + c) / 2.0, -1.0 - c, (1.0 + c) / 2.0, 1.0 + a, -2.0 * c, 1.0 - a) }
    /// constant 0 dB peak gain
    pub fn bp(f: f32, q: f32) -> Self { let (c, a) = Self::w(f, q); Self::raw(a, 0.0, -a, 1.0 + a, -2.0 * c, 1.0 - a) }
    pub fn pk(f: f32, q: f32, gdb: f32) -> Self { let (c, a) = Self::w(f, q); let g = 10f32.powf(gdb / 40.0); Self::raw(1.0 + a * g, -2.0 * c, 1.0 - a * g, 1.0 + a / g, -2.0 * c, 1.0 - a / g) }
    pub fn shelf(f: f32, gdb: f32, high: bool) -> Self {
        let (c, a) = Self::w(f, 0.707); let g = 10f32.powf(gdb / 40.0); let s = 2.0 * g.sqrt() * a; let k = if high { -1.0 } else { 1.0 };
        Self::raw(g * ((g + 1.0) - k * (g - 1.0) * c + s), k * 2.0 * g * ((g - 1.0) - k * (g + 1.0) * c), g * ((g + 1.0) - k * (g - 1.0) * c - s),
            (g + 1.0) + k * (g - 1.0) * c + s, -k * 2.0 * ((g - 1.0) + k * (g + 1.0) * c), (g + 1.0) + k * (g - 1.0) * c - s)
    }
    #[inline] pub fn tick(&mut self, x: f32) -> f32 { let y = self.b0 * x + self.z1; self.z1 = self.b1 * x - self.a1 * y + self.z2; self.z2 = self.b2 * x - self.a2 * y; y }
}
/// Topology-preserving state variable filter: safe under fast cutoff modulation.
#[derive(Clone, Copy, Default)]
pub struct Svf { a: f32, b: f32 }
impl Svf {
    #[inline] pub fn coef(f: f32) -> f32 { (std::f32::consts::PI * f.clamp(10.0, 20_000.0) / SR).tan() }
    /// (lp, bp, hp); `g` from `coef`
    #[inline] pub fn tick(&mut self, x: f32, g: f32, q: f32) -> (f32, f32, f32) {
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k)); let v3 = x - self.b;
        let v1 = a1 * self.a + g * a1 * v3; let v2 = self.b + g * v1;
        self.a = 2.0 * v1 - self.a; self.b = 2.0 * v2 - self.b;
        (v2, v1 * k, x - k * v1 - v2)
    }
}

/// Mono signal at 48 kHz.
#[derive(Clone, Default)]
pub struct S(pub Vec<f32>);
impl S {
    pub fn zero(secs: f32) -> S { S(vec![0.0; ns(secs)]) }
    pub fn noise(secs: f32, r: &mut Rng) -> S { S((0..ns(secs)).map(|_| r.f() * 2.0 - 1.0).collect()) }
    pub fn pink(secs: f32, r: &mut Rng) -> S {
        let (mut a, mut b, mut c) = (0.0f32, 0.0f32, 0.0f32);
        S((0..ns(secs)).map(|_| { let w = r.f() * 2.0 - 1.0; a = 0.99765 * a + w * 0.0990460; b = 0.963 * b + w * 0.2965164; c = 0.57 * c + w * 1.0526913; (a + b + c + w * 0.1848) * 0.2 }).collect())
    }
    pub fn secs(&self) -> f32 { self.0.len() as f32 / SR }
    pub fn map(mut self, mut f: impl FnMut(f32, f32) -> f32) -> S { for (i, x) in self.0.iter_mut().enumerate() { *x = f(i as f32 / SR, *x) } self }
    pub fn bq(mut self, mut q: Biquad) -> S { for x in &mut self.0 { *x = q.tick(*x) } self }
    pub fn lp(self, f: f32) -> S { self.bq(Biquad::lp(f, 0.707)) }
    pub fn hp(self, f: f32) -> S { self.bq(Biquad::hp(f, 0.707)) }
    pub fn lp4(self, f: f32) -> S { self.bq(Biquad::lp(f, 0.541)).bq(Biquad::lp(f, 1.307)) }
    pub fn hp4(self, f: f32) -> S { self.bq(Biquad::hp(f, 0.541)).bq(Biquad::hp(f, 1.307)) }
    pub fn bp(self, f: f32, q: f32) -> S { self.bq(Biquad::bp(f, q)) }
    pub fn pk(self, f: f32, q: f32, g: f32) -> S { self.bq(Biquad::pk(f, q, g)) }
    pub fn lo(self, f: f32, g: f32) -> S { self.bq(Biquad::shelf(f, g, false)) }
    pub fn hi(self, f: f32, g: f32) -> S { self.bq(Biquad::shelf(f, g, true)) }
    fn svf(mut self, q: f32, f: impl Fn(f32) -> f32, pick: impl Fn((f32, f32, f32)) -> f32) -> S {
        // cutoff evaluated every 12 samples and interpolated
        let mut s = Svf::default(); let mut g = Svf::coef(f(0.0));
        for (k, c) in self.0.chunks_mut(12).enumerate() { let g1 = Svf::coef(f((k + 1) as f32 * 12.0 / SR)); let d = (g1 - g) / 12.0; for x in c { *x = pick(s.tick(*x, g, q)); g += d } g = g1 }
        self
    }
    /// low-pass whose cutoff follows `f(t)`
    pub fn vlp(self, q: f32, f: impl Fn(f32) -> f32) -> S { self.svf(q, f, |o| o.0) }
    pub fn vbp(self, q: f32, f: impl Fn(f32) -> f32) -> S { self.svf(q, f, |o| o.1) }
    /// cosine attack then exponential decay (tau seconds)
    pub fn dec(self, atk: f32, tau: f32) -> S { self.hold(atk, 0.0, tau) }
    pub fn hold(self, atk: f32, hold: f32, tau: f32) -> S {
        self.map(|t, x| x * if t < atk { 0.5 - 0.5 * (std::f32::consts::PI * t / atk).cos() } else if t < atk + hold { 1.0 } else { (-(t - atk - hold) / tau).exp() })
    }
    pub fn bell(self, t0: f32, w: f32) -> S { self.map(|t, x| { let u = (t - t0) / w; x * (-u * u).exp() }) }
    /// asymmetrical swell: rises over `up` seconds before t0, falls over `dn` after
    pub fn swell(self, t0: f32, up: f32, dn: f32) -> S { self.map(|t, x| { let u = if t < t0 { (t - t0) / up } else { (t - t0) / dn }; x * (-u * u).exp() }) }
    pub fn drive(self, g: f32) -> S { let k = 1.0 / g.tanh(); self.map(|_, x| (x * g).tanh() * k) }
    pub fn g(self, g: f32) -> S { self.map(|_, x| x * g) }
    pub fn peak(&self) -> f32 { self.0.iter().fold(0.0, |a, x| a.max(x.abs())) }
    pub fn norm(self) -> S { let p = self.peak(); if p < 1e-9 { self } else { self.g(1.0 / p) } }
    /// loudest 5 ms, RMS
    pub fn dense(&self) -> f32 { let w = 240; let mut b = 0f32; for c in self.0.chunks(w / 2).collect::<Vec<_>>().windows(2) { b = b.max((c[0].iter().chain(c[1]).map(|x| x * x).sum::<f32>() / w as f32).sqrt()) } b.max(1e-9) }
    /// adds `o` at `at` seconds, extending as needed. `gain` 1 is a full-scale sine; noise and clicks are weighed half by peak, half by
    /// energy so tonal layers do not bury them.
    pub fn mix(mut self, mut o: S, gain: f32, at: f32) -> S {
        // a layer that ends inside the sound is eased out; full-length layers (loops) are left alone
        if at > 0.0 || o.0.len() != self.0.len() { let f = (o.0.len() / 5).min(1400); for (i, x) in o.0.iter_mut().rev().take(f).enumerate() { let u = i as f32 / f as f32; *x *= u * u * (3.0 - 2.0 * u) } }
        let p = (o.peak() * (o.dense() * 1.414).max(o.peak() * 0.12)).sqrt(); if p > 1e-9 { self.add(&o, gain / p, at) } self }
    pub fn add(&mut self, o: &S, gain: f32, at: f32) {
        let i = ns(at); if self.0.len() < i + o.0.len() { self.0.resize(i + o.0.len(), 0.0) }
        for (a, b) in self.0[i..].iter_mut().zip(&o.0) { *a += b * gain }
    }
    /// sparse early reflections, each darker than the last
    pub fn taps(self, t: &[(f32, f32)], lp: f32) -> S { let w = self.clone().lp(lp); let mut o = self; for &(at, g) in t { o.add(&w, g, at) } o }
    pub fn cut(mut self, secs: f32) -> S { self.0.truncate(ns(secs)); self }
    /// remove DC, fade the end so nothing stops abruptly
    pub fn finish(self, fade: f32) -> S {
        let mut s = self.hp(22.0); let n = s.0.len(); let f = ns(fade).clamp(1, n.max(1));
        for (i, x) in s.0.iter_mut().rev().take(f).enumerate() { let u = i as f32 / f as f32; *x *= u * u * (3.0 - 2.0 * u) }
        for (i, x) in s.0.iter_mut().take(12).enumerate() { *x *= (i as f32 + 0.5) / 12.0 }
        s
    }
}
#[derive(Clone, Copy)]
pub enum W { Sin, Tri, Saw, Sq }
/// Oscillator with frequency as a function of time; saw/square are polyBLEP band-limited.
pub fn osc(secs: f32, w: W, phase: f32, f: impl Fn(f32) -> f32) -> S {
    let mut p = phase.fract();
    let blep = |p: f32, d: f32| if p < d { let t = p / d; t + t - t * t - 1.0 } else if p > 1.0 - d { let t = (p - 1.0) / d; t * t + t + t + 1.0 } else { 0.0 };
    S((0..ns(secs)).map(|i| {
        let d = (f(i as f32 / SR) / SR).clamp(0.0, 0.45);
        let y = match w {
            W::Sin => (p * TAU).sin(), W::Tri => 1.0 - 4.0 * (p - 0.5).abs(),
            W::Saw => 2.0 * p - 1.0 - blep(p, d.max(1e-6)),
            W::Sq => { let e = d.max(1e-6); (if p < 0.5 { 1.0 } else { -1.0 }) + blep(p, e) - blep((p + 0.5).fract(), e) }
        };
        p += d; if p >= 1.0 { p -= 1.0 } y
    }).collect())
}
pub fn sine(secs: f32, f: impl Fn(f32) -> f32) -> S { osc(secs, W::Sin, 0.0, f) }
/// Sum of exponentially decaying partials (Hz, amplitude, tau s): struck objects.
pub fn modal(secs: f32, m: &[(f32, f32, f32)]) -> S {
    let mut o = S::zero(secs); let n = o.0.len();
    for &(f, a, tau) in m {
        if f > SR * 0.45 || f < 10.0 { continue }
        let w = TAU * f / SR; let rr = (-1.0 / (tau * SR)).exp(); let (c, r2) = (2.0 * rr * w.cos(), rr * rr);
        let (mut y1, mut y2) = (0.0f32, -a * w.sin() / rr); // starts at zero crossing
        let stop = n.min((tau * SR * 9.0) as usize);
        for x in &mut o.0[..stop] { let y = c * y1 - r2 * y2; y2 = y1; y1 = y; *x += y; }
    }
    o
}
/// Scales a modal table: base frequency, ratios with amplitude and decay; randomised a little per hit.
pub fn body(secs: f32, r: &mut Rng, f0: f32, tab: &[(f32, f32, f32)], jit: f32) -> S {
    let m: Vec<_> = tab.iter().map(|&(k, a, t)| (f0 * k * (1.0 + r.range(-jit, jit)), a * r.range(0.65, 1.2), t * r.range(0.85, 1.15))).collect();
    modal(secs, &m)
}
/// Scatter `count` grains across `secs`, denser early when `pow` > 1.
pub fn grains(secs: f32, r: &mut Rng, count: usize, pow: f32, mut mk: impl FnMut(&mut Rng, f32) -> S) -> S {
    let mut o = S::zero(secs);
    for _ in 0..count { let u = r.f().powf(pow); let s = mk(r, u); let p = s.peak().max(1e-6); let g = (1.0 - u * 0.8) * r.range(0.25, 1.0) / p; o.add(&s, g, u * secs) }
    o
}
/// Seamless loop: the last `x` seconds are cross-faded (equal power) into the start and removed.
pub fn looped(s: S, x: f32) -> S {
    let k = ns(x); let n = s.0.len() - k; let mut v = s.0;
    for i in 0..k { let u = (i as f32 + 0.5) / k as f32 * std::f32::consts::FRAC_PI_2; v[i] = v[i] * u.sin() + v[n + i] * u.cos() }
    v.truncate(n); S(v)
}
fn kweight() -> [Biquad; 2] { [Biquad::raw(1.5351249, -2.6916962, 1.1983928, 1.0, -1.6906593, 0.73248077), Biquad::raw(1.0, -2.0, 1.0, 1.0, -1.9900475, 0.99007225)] }
/// Loudest K-weighted window, dB (LUFS-like). `win` = 0 gives the integrated value over the whole signal.
pub fn loudness(v: &[f32], win: f32) -> f32 {
    let mut k = kweight(); let mut acc = Vec::with_capacity(v.len() + 1); acc.push(0.0f64); let mut s = 0.0f64;
    for &x in v { let [a, b] = &mut k; let y = b.tick(a.tick(x)) as f64; s += y * y; acc.push(s) }
    let w = if win <= 0.0 { v.len().max(1) } else { ns(win) }; let mut best = 0.0f64; let mut i = 0;
    loop { let e = (i + w).min(v.len()); best = best.max((acc[e] - acc[i.min(e)]) / w as f64); if e >= v.len() { break } i += (w / 8).max(1) }
    -0.691 + 10.0 * (best.max(1e-12)).log10() as f32
}
