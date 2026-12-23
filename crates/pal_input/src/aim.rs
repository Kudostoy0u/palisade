//! Aim help for controllers. It only ever makes the player's own stick movement slower near a target that can be seen.
//! It returns a factor, never an angle, so it cannot turn the view: a resting stick stays at rest whatever the factor is.
use glam::*;
use pal_core::math::{dir_to_yaw_pitch, saturate, smoothstep, wrap_angle};

/// A living opponent. Leave out the player, eliminated actors and anyone aboard the Courier.
#[derive(Clone, Copy, Debug)]
pub struct Target { pub feet: Vec3, pub height: f32, pub radius: f32 }
#[derive(Clone, Copy, Debug)]
pub struct AimView { /// where the crosshair ray starts: the camera
    pub eye: Vec3, pub yaw: f32, pub pitch: f32, /// vertical field of view, radians
    pub fov_y: f32 }

/// No help beyond this distance, metres; full help up to 60 % of it.
pub const RANGE: f32 = 110.0;
/// Strongest slowdown at strength 1.
pub const MIN_FACTOR: f32 = 0.42;

/// Speed factor for the look stick, `MIN_FACTOR..=1`. `turn` is the movement asked for (yaw, pitch; any length), `strength` 0..1 (0 = off).
/// `clear(from, to)` must say whether nothing solid lies between two points; it is asked only for targets near the crosshair.
pub fn slowdown(v: &AimView, turn: Vec2, targets: &[Target], strength: f32, mut clear: impl FnMut(Vec3, Vec3) -> bool) -> f32 {
    let strength = if strength.is_finite() { saturate(strength) } else { 0.0 }; if strength <= 0.0 || !v.eye.is_finite() { return 1.0 }
    // The soft ring around a body is a share of the picture, so it feels the same through a scope.
    let ring = (v.fov_y * 0.055).clamp(0.004, 0.09); let mut best = 0.0f32;
    for t in targets {
        let mid = t.feet + Vec3::Y * t.height * 0.55; let d = mid - v.eye; let dist = d.length(); if !(1.0..RANGE).contains(&dist) { continue }
        let (yaw, pm) = dir_to_yaw_pitch(d); if (d / dist).dot(pal_core::math::look_dir(v.yaw, v.pitch)) < 0.6 { continue }
        let (hw, hh) = ((t.radius / dist).atan(), (t.height * 0.5 * pm.cos() / dist).atan());
        // Offset from the crosshair to the target, in view angles, and how far outside the body it is.
        let o = vec2(wrap_angle(yaw - v.yaw) * v.pitch.cos(), pm - v.pitch); let out = vec2((o.x.abs() - hw).max(0.0), (o.y.abs() - hh).max(0.0)).length(); if out >= ring { continue }
        // Outside the body only a movement towards it is slowed: leaving a target is always free.
        let toward = if turn.length_squared() > 1e-12 && o.length_squared() > 1e-12 { smoothstep(-0.2, 0.4, turn.normalize().dot(o.normalize())) } else { 1.0 };
        let near = 1.0 - smoothstep(0.0, ring, out); let inside = 1.0 - saturate(out / (ring * 0.25)); let w = near * (inside + (1.0 - inside) * toward) * (1.0 - smoothstep(RANGE * 0.6, RANGE, dist)); if w <= best { continue }
        let (chest, head) = (t.feet + Vec3::Y * t.height * 0.68, t.feet + Vec3::Y * t.height * 0.94); if clear(v.eye, chest) || clear(v.eye, head) { best = w }
    }
    1.0 - best * strength * (1.0 - MIN_FACTOR)
}
#[cfg(test)]
mod t { use super::*; use pal_core::phys::*;
    fn view(yaw: f32) -> AimView { AimView { eye: vec3(0.0, 1.6, 0.0), yaw, pitch: 0.0, fov_y: 0.9 } }
    fn man(z: f32) -> Target { Target { feet: vec3(0.0, 0.0, -z), height: 1.82, radius: 0.38 } }
    const OPEN: fn(Vec3, Vec3) -> bool = |_, _| true;
    #[test] fn slows_on_target_only() {
        let t = [man(20.0)]; let on = slowdown(&view(0.0), Vec2::X, &t, 1.0, OPEN); assert!((on - MIN_FACTOR).abs() < 1e-3, "{on}");
        assert_eq!(slowdown(&view(0.3), Vec2::X, &t, 1.0, OPEN), 1.0); assert_eq!(slowdown(&view(3.1), Vec2::X, &t, 1.0, OPEN), 1.0, "behind"); assert_eq!(slowdown(&view(0.0), Vec2::X, &[], 1.0, OPEN), 1.0); assert_eq!(slowdown(&view(0.0), Vec2::X, &[man(150.0)], 1.0, OPEN), 1.0, "too far");
        let half = slowdown(&view(0.0), Vec2::X, &t, 0.5, OPEN); assert!((half - (1.0 + MIN_FACTOR) * 0.5).abs() < 1e-3);
    }
    #[test] fn off_and_broken_values_do_nothing() { let t = [man(20.0)]; for s in [0.0, -1.0, f32::NAN] { let mut asked = 0; assert_eq!(slowdown(&view(0.0), Vec2::X, &t, s, |_, _| { asked += 1; true }), 1.0); assert_eq!(asked, 0) } let f = slowdown(&view(0.0), Vec2::X, &[Target { feet: Vec3::NAN, height: 1.8, radius: 0.4 }], 1.0, OPEN); assert_eq!(f, 1.0) }
    #[test] fn leaving_is_free_approaching_is_not() { let t = [man(20.0)]; let v = view(0.05); let (to, away) = (slowdown(&v, -Vec2::X, &t, 1.0, OPEN), slowdown(&v, Vec2::X, &t, 1.0, OPEN)); assert!(to < 0.9 && away > 0.999, "{to} {away}") }
    #[test] fn never_through_walls() {
        let mut w = PhysWorld::new(HeightField::flat(64, 4.0, 0.0)); let t = [man(20.0)]; let see = |w: &PhysWorld, t: &[Target]| slowdown(&view(0.0), Vec2::X, t, 1.0, |a, b| w.line_clear(a, b, |_| false)); assert!(see(&w, &t) < 0.5);
        w.add(&pal_core::Shape::boxy(Vec3::ZERO, vec3(10.0, 8.0, 0.24)), vec3(0.0, 0.0, -10.0), Quat::IDENTITY, 1.0, Owner::Terrain); assert_eq!(see(&w, &t), 1.0); assert!(see(&w, &[t[0], man(6.0)]) < 0.5, "someone in front of the wall still counts");
    }
    #[test] fn smooth_across_the_edge() { let t = [man(15.0)]; let mut p = slowdown(&view(-0.3), Vec2::X, &t, 1.0, OPEN); let mut top = 0.0f32; for i in 1..=6000 { let f = slowdown(&view(-0.3 + i as f32 * 1e-4), Vec2::X, &t, 1.0, OPEN); assert!((MIN_FACTOR - 1e-4..=1.0).contains(&f)); top = top.max((f - p).abs()); p = f } assert!(top < 0.02, "step {top}") }
}
