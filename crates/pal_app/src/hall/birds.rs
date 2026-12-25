//! Gulls far behind the discs, so that the backdrop is alive. They only glide in wide circles; those of a match, who fly
//! up when somebody shoots, are in `pal_living`, and these borrow their shape.
use super::Ground;
use crate::assets::Assets;
use pal_core::{math::lerp, scene::*, *};
use std::f32::consts::TAU;

/// Body, left and right arm, left and right hand of the wings.
const PARTS: [&str; 5] =
    ["animals/gull_body", "animals/gull_arm_l", "animals/gull_arm_r", "animals/gull_hand_l", "animals/gull_hand_r"];
/// Where the wings are joined, metres: shoulder from the middle of the body, hand from the shoulder.
const SHOULDER: Vec3 = vec3(0.055, 0.045, -0.035);
const ARM: f32 = 0.27;

/// Middle of a circle (right, back, up from the discs), its radius, seconds for one round, where the bird begins.
type Circle = (Vec3, f32, f32, f32);
/// None of them crosses the player's head: they stay on the left and on the right of the picture.
const CIRCLES: [Circle; 5] = [
    (vec3(-10.0, 46.0, 9.5), 5.0, 23.0, 0.0),
    (vec3(-11.5, 50.0, 10.6), 6.5, 27.0, 0.35),
    (vec3(12.0, 52.0, 11.5), 6.0, 25.0, 0.6),
    (vec3(-15.0, 62.0, 13.0), 8.0, -34.0, 0.8),
    (vec3(17.0, 66.0, 13.5), 8.0, -31.0, 0.15),
];
/// How far the birds lean into the curve, radians.
const LEAN: f32 = 0.34;
/// Strokes in a second, and how high the arms go; between two bouts they glide.
const STROKES: f32 = 2.4;
const STROKE: f32 = 0.62;
const GLIDE: f32 = 0.12;

/// No birds over the snow, and at night they sleep.
pub fn fly(backdrop: u8) -> bool {
    !matches!(backdrop, 2 | 4)
}

pub fn draw(assets: &Assets, ground: &Ground, time: f32, out: &mut FrameScene) {
    let [Some(body), Some(arm_l), Some(arm_r), Some(hand_l), Some(hand_r)] = PARTS.map(|name| assets.reg.get(name))
    else {
        return;
    };
    for (index, &(middle, radius, round, begin)) in CIRCLES.iter().enumerate() {
        let angle = (time / round + begin) * TAU;
        let place = ground.at(middle.x + radius * angle.cos(), middle.y + radius * angle.sin(), middle.z);
        let next = angle + round.signum() * 0.02;
        let ahead = ground.at(middle.x + radius * next.cos(), middle.y + radius * next.sin(), middle.z) - place;
        // `ahead` turns the same way round as seen from above for all circles of one sign
        let heading = Quat::from_rotation_y((-ahead.x).atan2(-ahead.z)) * Quat::from_rotation_z(LEAN * round.signum());
        let bout = ((time * 0.4 + index as f32 * 1.7).sin() * 2.5 - 0.6).clamp(0.0, 1.0);
        let beat = time * STROKES * TAU + index as f32 * 2.1;
        let up = lerp(GLIDE, GLIDE + STROKE * beat.sin(), bout);
        let bend = lerp(-0.16, 0.5 * (beat - 1.2).sin() - 0.12, bout);
        let mut part = |mesh, turned: Quat, at: Vec3| {
            out.instances.push((mesh, Instance::new(Mat4::from_rotation_translation(turned, at))));
        };
        part(body, heading, place);
        for (side, arm, hand) in [(-1.0, arm_l, hand_l), (1.0, arm_r, hand_r)] {
            let wing = heading * Quat::from_rotation_z(up * side);
            let shoulder = place + heading * vec3(SHOULDER.x * side, SHOULDER.y, SHOULDER.z);
            part(arm, wing, shoulder);
            part(hand, wing * Quat::from_rotation_z(bend * side), shoulder + wing * Vec3::X * ARM * side);
        }
    }
}
