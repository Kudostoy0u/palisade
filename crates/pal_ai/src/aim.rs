//! The bot's "mouse hand": a second-order tracker with overshoot, limited speed and an error that shrinks while it stays on a target.
use pal_core::math::*;
use pal_core::*;

/// How hard the hand works right now.
#[derive(Clone, Copy, Debug)]
pub struct Grip { /// natural frequency in Hz (higher = quicker) and damping (below 1 overshoots)
    pub freq: f32, pub damp: f32, /// rad/s
    pub max: f32 }

#[derive(Clone, Debug)]
pub struct AimCtl { pub yaw: f32, pub pitch: f32, vel: Vec2, last: Vec2, /// aim error in units of its current sigma, slowly wandering
    err: Vec2, /// seconds spent on the current target
    pub on: f32 }
impl AimCtl {
    pub fn new(yaw: f32, pitch: f32) -> Self { AimCtl { yaw, pitch, vel: Vec2::ZERO, last: vec2(yaw, pitch), err: Vec2::ZERO, on: 0.0 } }
    /// Start on a target with this error, in units of sigma (see `acquire` in nerve.rs).
    pub(crate) fn start(&mut self, err: Vec2) { self.on = 0.0; self.err = err }
    /// Wandering error (Ornstein-Uhlenbeck). Returns the offset in radians for a given sigma.
    pub fn error(&mut self, sigma: f32, rng: &mut Rng, dt: f32) -> Vec2 {
        self.on += dt; let k = 2.6; self.err += -self.err * k * dt + gauss2(rng) * (2.0 * k * dt).sqrt(); self.err * sigma
    }
    /// Advance one tick towards absolute angles.
    pub fn track(&mut self, yaw: f32, pitch: f32, g: Grip, dt: f32) {
        let want = vec2(self.yaw + wrap_angle(yaw - self.yaw), pitch.clamp(-1.5, 1.5));
        // velocity feed-forward: people anticipate steady motion, only partly
        let ff = (vec2(wrap_angle(want.x - self.last.x), want.y - self.last.y) / dt).clamp_length_max(4.0) * 0.55; self.last = want;
        let w = g.freq * std::f32::consts::TAU; let e = want - vec2(self.yaw, self.pitch);
        let v = self.vel + (e * w * w - (self.vel - ff) * 2.0 * g.damp * w) * dt; // semi-implicit
        let v = self.vel + (v - self.vel).clamp_length_max(g.max * 14.0 * dt); self.vel = v.clamp_length_max(g.max);
        self.yaw = wrap_angle(self.yaw + self.vel.x * dt); self.pitch = (self.pitch + self.vel.y * dt).clamp(-1.5, 1.5);
    }
    /// Angular distance to a direction.
    pub fn off(&self, yaw: f32, pitch: f32) -> f32 { vec2(wrap_angle(yaw - self.yaw) * self.pitch.cos(), pitch - self.pitch).length() }
}
pub fn gauss2(rng: &mut Rng) -> Vec2 { let r = (-2.0 * rng.f().max(1e-6).ln()).sqrt().min(3.0); let a = rng.f() * std::f32::consts::TAU; vec2(a.cos(), a.sin()) * r }

#[cfg(test)]
mod t {
    use super::*;
    const DT: f32 = 1.0 / 60.0;
    #[test] fn settles_without_snapping() {
        for (freq, damp, least, most) in [(1.6, 0.6, 0.03, 0.4), (4.5, 0.85, 0.0, 0.03)] { // a sloppy hand visibly overshoots, an expert's hardly
            let g = Grip { freq, damp, max: 10.0 }; let mut a = AimCtl::new(0.0, 0.0); let mut biggest = 0.0f32; let mut prev = 0.0; let mut over = 0.0f32;
            for _ in 0..150 { a.track(1.5, 0.2, g, DT); biggest = biggest.max((a.yaw - prev).abs()); prev = a.yaw; over = over.max(a.yaw - 1.5) }
            assert!(biggest < 0.17, "snapped by {biggest}"); assert!(a.off(1.5, 0.2) < 0.02, "{freq}: {}", a.off(1.5, 0.2)); assert!(over >= least && over < most, "{freq} Hz: overshoot {over}");
        }
    }
    #[test] fn wraps_the_short_way() { let mut a = AimCtl::new(3.0, 0.0); for _ in 0..60 { a.track(-3.0, 0.0, Grip { freq: 3.0, damp: 0.9, max: 9.0 }, DT); assert!(a.yaw.abs() > 2.5) } }
    #[test] fn error_has_the_asked_size() { let mut r = Rng::new(3); let mut a = AimCtl::new(0.0, 0.0); let n = 20000; let s: f32 = (0..n).map(|_| a.error(0.01, &mut r, DT).x.powi(2)).sum::<f32>() / n as f32; assert!((s.sqrt() - 0.01).abs() < 0.003, "{}", s.sqrt()) }
}
