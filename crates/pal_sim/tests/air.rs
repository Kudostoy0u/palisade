//! In free fall and under the glider the legs are not below the body: shots have to find them where they are drawn.
mod common;
use common::*;
use pal_core::carried::{Posture, Way};
use pal_core::*;
use pal_sim::*;

/// Middle between the drawn ankles in metres (up, ahead) after ten steady seconds, printed by the animator
/// (`table_for_the_hit_shapes` in pal_character), for a way to fly and a velocity (down, ahead).
const DRAWN: [(MoveMode, f32, f32, f32, f32); 9] = [
    (MoveMode::Skydive, 50.0, 0.0, 1.79, -0.34),
    (MoveMode::Skydive, 40.0, 6.0, 1.63, -0.57),
    (MoveMode::Skydive, 28.0, 0.0, 1.26, -0.72),
    (MoveMode::Skydive, 28.0, 18.0, 1.20, -0.84),
    (MoveMode::Skydive, 22.0, 0.0, 0.64, -0.66),
    (MoveMode::Glide, 7.0, 2.5, 0.46, 1.02),
    (MoveMode::Glide, 7.0, 8.0, 0.18, -0.22),
    (MoveMode::Glide, 7.0, 16.0, 0.29, -0.49),
    (MoveMode::Glide, 7.0, 24.0, 0.95, -1.08),
];

/// Somebody who has been flying like this for ten seconds, looking along -Z.
fn flying(mode: MoveMode, down: f32, ahead: f32) -> Actor {
    let mut a = arena(&[Vec3::ZERO]).actors.swap_remove(0);
    a.mv.mode = mode;
    a.mv.yaw = 0.0;
    a.mv.vel = vec3(0.0, -down, -ahead);
    let way = if mode == MoveMode::Glide { Way::Glide } else { Way::Dive };
    for _ in 0..600 {
        a.change = a.change.tick(way, a.mv.vel, ActionKind::None, 0.0, DT);
    }
    a
}

#[test]
fn legs_in_the_air_are_hit_where_they_are_drawn() {
    for (mode, down, ahead, up, front) in DRAWN {
        let a = flying(mode, down, ahead);
        let name = format!("{mode:?} {down} down, {ahead} ahead");
        let shapes = hit_shapes(&a);
        let ankles = a.mv.pos + vec3(0.0, up, -front);
        let hip = a.mv.pos + Vec3::Y * 0.98;
        let from_the_side = |at: Vec3| shapes.ray(at + Vec3::X * 60.0, Vec3::NEG_X, 100.0);

        let hit = from_the_side(ankles);
        assert!(matches!(hit, Some((_, false))), "{name}: a shot at the ankles gives {hit:?}");
        let shin = ankles.lerp(shapes.body[1].1, 0.3);
        assert!(from_the_side(shin).is_some(), "{name}: a shot at the shins misses");
        let beyond = ankles + (ankles - hip).normalize() * 0.36;
        assert!(from_the_side(beyond).is_none(), "{name}: a shot past his feet hits");
        println!("air {name}: legs end {:.2} m from the drawn ankles", shapes.body[1].0.distance(ankles));
    }
}

/// Head down nothing of him is where his legs used to be: flat behind him at the height of his hips.
#[test]
fn no_legs_behind_a_dive() {
    let a = flying(MoveMode::Skydive, 50.0, 0.0);
    let old_feet = a.mv.pos + vec3(0.0, 1.0, 0.85);
    assert!(hit_shapes(&a).ray(old_feet + Vec3::X * 60.0, Vec3::NEG_X, 100.0).is_none());
}
