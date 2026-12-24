//! Timing for the whole interface: everything eases out in 80 to 180 ms, nothing overshoots but the lift of a chosen slot ([`settle`]).
use crate::draw::*;
pub const FAST: f32 = 0.08; pub const BASE: f32 = 0.14; pub const SLOW: f32 = 0.18;
/// Ease-out cubic.
pub fn ease(t: f32) -> f32 { let t = t.clamp(0., 1.); 1.0 - (1.0 - t).powi(3) }
/// Linear 0..1 progress towards on/off in `secs`; leaving is a little quicker. Apply [`ease`] when drawing.
pub fn step(v: &mut f32, on: bool, secs: f32, dt: f32) { *v = if on { (*v + dt / secs).min(1.0) } else { (*v - dt / (secs * 0.75)).max(0.0) } }
/// Exponential approach that lands: 95 % there after `secs`.
pub fn glide(v: &mut f32, to: f32, secs: f32, dt: f32) { *v += (to - *v) * (1.0 - (-3.0 * dt / secs).exp()); if (to - *v).abs() < 0.02 { *v = to } }
/// 0 to 1 and back to 0 with the peak at 40 %: a thing with weight goes a little past its place and settles.
pub fn settle(t: f32) -> f32 { let t = t.clamp(0., 1.); if t < 0.4 { ease(t / 0.4) } else { let k = 1.0 - (t - 0.4) / 0.6; k * k * (3.0 - 2.0 * k) } }
/// Visibility of something the app ages for us: in over [`BASE`], held, out over [`BASE`].
pub fn env(age: f32, hold: f32) -> f32 { if !(age >= 0.0) { 0.0 } else { ease(age / BASE).min(ease(1.0 - (age - hold) / BASE)) } }

/// A number whose changed digits slide.
#[derive(Clone, Copy, Default)] pub struct Roll { pub v: u32, from: u32, t: f32 }
impl Roll {
    pub fn snap(&mut self, v: u32) { *self = Roll { v, from: v, t: 1.0 } }
    pub fn set(&mut self, v: u32, dt: f32, still: bool) -> bool { let ch = v != self.v; if ch { self.from = self.v; self.v = v; self.t = if still { 1.0 } else { 0.0 } } else { self.t = (self.t + dt / BASE).min(1.0) } ch }
    /// Vertically centred on cy, aligned by `t.ax`. Returns the width.
    pub fn draw(&self, p: &mut Painter, t: T, x: f32, cy: f32) -> f32 {
        let t = t.track(0.0); let new = self.v.to_string(); if self.t >= 1.0 || self.from == self.v { return p.textc(t, x, cy, &new) }
        let old = self.from.to_string(); let (n, o) = (new.as_bytes(), old.as_bytes()); let da = p.tw(t, "0"); let w = da * n.len() as f32; let right = x + w * (1.0 - t.ax); let k = ease(self.t); let dir = if self.v > self.from { 1.0 } else { -1.0 }; /* a short push and a cut: the old digit is gone before the new one shows, and neither reaches the row above or below */ let h = t.size * 0.26; let m = T { ax: 0.5, ..t };
        for j in 0..n.len().max(o.len()) { let (a, b) = (n.len().checked_sub(j + 1).map(|i| n[i] as char), o.len().checked_sub(j + 1).map(|i| o[i] as char)); let c = right - (j as f32 + 0.5) * da; let mut e = [0u8; 4]; if a == b { if let Some(a) = a { p.textc(m, c, cy, a.encode_utf8(&mut e)); } continue }
            if let Some(b) = b { p.textc(m.a(1.0 - k * 2.3), c, cy - dir * h * k, b.encode_utf8(&mut e)); } if let Some(a) = a { p.textc(m.a((k - 0.42) / 0.40), c, cy + dir * h * (1.0 - k), a.encode_utf8(&mut e)); } }
        w
    }
}

/// Health or shield: the value moves at once, a loss leaves a trail that then drains, a gain shows its target first.
#[derive(Clone, Copy, Default)] pub struct Bar { pub v: f32, pub trail: f32, pub goal: f32, hold: f32, pub flash: f32 }
impl Bar {
    pub fn snap(&mut self, v: f32) { *self = Bar { v, trail: v, goal: v, hold: 0.0, flash: 0.0 } }
    /// Reduced motion: the bar stands at its value; what was lost stays lit for its moment and is then gone, without draining.
    pub fn rest(&mut self) { self.v = self.goal; if self.hold <= 0.0 { self.trail = self.v } }
    pub fn update(&mut self, to: f32, dt: f32) {
        if to < self.goal - 0.4 { self.flash = 1.0; self.hold = 0.30; self.trail = self.trail.max(self.v) } self.goal = to; let secs = if to < self.v { 0.05 } else { SLOW }; glide(&mut self.v, to, secs, dt); self.flash = (self.flash - dt / SLOW).max(0.0); self.hold -= dt;
        if self.trail < self.v { self.trail = self.v } else if self.hold <= 0.0 { self.trail = (self.trail - (40.0 + (self.trail - self.v) * 5.0) * dt).max(self.v) }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn a_settle_ends_where_it_began() { assert!(settle(0.0) == 0.0 && settle(1.0) == 0.0 && settle(0.4) > 0.99); for i in 0..100 { assert!((0.0..=1.0).contains(&settle(i as f32 / 99.0))) } }
    #[test] fn eases_finish_on_time_without_overshoot() { let mut v = 0.0; let mut n = 0; while v < 1.0 { step(&mut v, true, BASE, 1.0 / 60.0); assert!(ease(v) <= 1.0); n += 1 } assert!(n <= 9, "{n} frames"); assert!((0..=100).all(|i| ease(i as f32 / 100.0) <= 1.0)); assert_eq!(env(-1.0, 1.0), 0.0); assert_eq!(env(f32::NAN, 1.0), 0.0); assert_eq!(env(0.5, 1.0), 1.0); assert!(env(1.2, 1.0) < 0.01) }
    #[test] fn damage_leaves_a_trail_then_settles() { let mut b = Bar::default(); b.snap(100.0); for _ in 0..6 { b.update(60.0, 1.0 / 60.0) } assert!(b.v < 62.0 && b.trail > 95.0); for _ in 0..90 { b.update(60.0, 1.0 / 60.0) } assert_eq!((b.v, b.trail), (60.0, 60.0)) }
}
