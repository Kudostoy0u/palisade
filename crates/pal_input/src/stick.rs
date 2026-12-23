//! Stick shaping: dead zones and response curves. Pure functions.
use glam::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[repr(u8)]
pub enum Curve { /// speed follows the stick exactly
    Linear, /// calmer near the middle, full speed at the rim
    #[default] Steady, /// very calm near the middle, for small corrections
    Fine }
impl Curve {
    pub const NAMES: &'static [&'static str] = &["Linear", "Steady", "Fine"];
    pub fn from_index(i: usize) -> Curve { [Curve::Linear, Curve::Steady, Curve::Fine][i.min(2)] }
    /// 0..1 -> 0..1, always rising, never flat at 0 so small movements still answer.
    pub fn at(self, x: f32) -> f32 { let x = x.clamp(0.0, 1.0); match self { Curve::Linear => x, Curve::Steady => 0.35 * x + 0.65 * x * x, Curve::Fine => 0.18 * x + 0.82 * x * x * x } }
}
/// Radial dead zones, so diagonals feel like the axes. `inner` hides drift, `outer` reaches full deflection before the plastic rim.
/// Leaves the direction untouched and starts from 0 at the edge of the inner zone. Broken values read as centred.
pub fn shape(raw: Vec2, inner: f32, outer: f32, c: Curve) -> Vec2 {
    if !raw.is_finite() { return Vec2::ZERO }
    let l = raw.length(); let (a, b) = (inner.clamp(0.0, 0.8), 1.0 - outer.clamp(0.0, 0.5)); if l <= a || l < 1e-6 { return Vec2::ZERO }
    raw / l * c.at((l - a) / (b - a).max(0.05))
}
/// Trigger as a button: presses at `point`, lets go a little earlier so a trembling finger does not repeat it.
pub fn trigger(value: f32, was: bool, point: f32) -> bool { let p = point.clamp(0.02, 0.95); if value.is_nan() { false } else if was { value > p - (0.08f32).min(p * 0.5) } else { value >= p } }

#[cfg(test)]
mod t { use super::*;
    const ALL: [Curve; 3] = [Curve::Linear, Curve::Steady, Curve::Fine];
    #[test] fn curves_rise_from_zero_to_one() { for c in ALL { assert_eq!(c.at(0.0), 0.0); assert!((c.at(1.0) - 1.0).abs() < 1e-6); let mut p = 0.0; for i in 1..=200 { let v = c.at(i as f32 / 200.0); assert!(v > p && v <= i as f32 / 200.0 + 1e-6); p = v } } }
    #[test] fn dead_zones() {
        for c in ALL { for d in 0..32 { let u = Vec2::from_angle(d as f32 * 0.196);
            assert_eq!(shape(u * 0.099, 0.1, 0.05, c), Vec2::ZERO); assert!(shape(u * 0.101, 0.1, 0.05, c).length() < 0.01, "no jump at the edge"); assert!((shape(u * 0.951, 0.1, 0.05, c).length() - 1.0).abs() < 1e-4, "full before the rim"); assert!(shape(u * 1.4, 0.1, 0.05, c).length() < 1.0001);
            let v = shape(u * 0.6, 0.1, 0.05, c); assert!(v.normalize().dot(u) > 0.99999, "direction kept") } }
        for bad in [vec2(f32::NAN, 0.0), vec2(f32::INFINITY, 1.0)] { assert_eq!(shape(bad, 0.1, 0.0, Curve::Linear), Vec2::ZERO) } assert!(shape(Vec2::X, 9.0, 9.0, Curve::Linear).is_finite());
    }
    #[test] fn trigger_does_not_chatter() { let mut on = false; let mut n = 0; for v in [0.1, 0.34, 0.36, 0.33, 0.36, 0.31, 0.35, 0.2, 0.0] { let w = trigger(v, on, 0.35); n += (w && !on) as u32; on = w } assert_eq!(n, 1); assert!(!on && !trigger(f32::NAN, true, 0.3)); assert!(trigger(0.02, false, 0.0) && !trigger(0.0, true, 0.0)) }
}
