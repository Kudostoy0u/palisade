//! The four discs: where they lie, and the ring of light in the player's own.
use super::{Ground, Guests};
use crate::assets::Assets;
use pal_core::{scene::*, *};

/// Metres to the right in the picture and back from the player: one disc on the left, two on the right on a diagonal.
const BESIDE: [Vec2; PLACES] = [Vec2::ZERO, vec2(-0.82, 3.55), vec2(0.96, 3.55), vec2(1.90, 6.1)];
/// Colours of the places, linear; the plates of the interface have the same ones.
const PLACE_LIGHT: [Vec3; PLACES] =
    [vec3(1.0, 0.36, 0.06), vec3(0.05, 0.60, 0.80), vec3(0.30, 0.16, 0.95), vec3(0.95, 0.16, 0.36)];
/// The Props team made them 2.2 m across; here they lie closer together.
const SCALE: f32 = 0.78;
/// Brightness of the ring at rest, and of a friend's as a share of it.
const REST: f32 = 1.7;
const FRIEND: f32 = 0.35;
/// The metal of the three others is darker than the player's own disc.
const METAL: f32 = 0.8;
/// The slow drift of the light: how much, and how often in a second.
const DRIFT: (f32, f32) = (0.10, 0.13);
const PULSE: f32 = 2.6;
/// How fast the pulse fades, per second.
const FADE: f32 = 2.4;

/// Middle of a disc's standing surface; the player's own is 0.
pub fn middle(ground: &Ground, index: usize) -> Vec3 {
    let beside = BESIDE.get(index).copied().unwrap_or(Vec2::ZERO);
    ground.at(beside.x, beside.y, 0.0)
}

#[derive(Default)]
pub struct Glow {
    pulse: f32,
}

impl Glow {
    pub fn pulse(&mut self) {
        self.pulse = 1.0;
    }

    pub fn strength(&self, time: f32) -> f32 {
        let drift = 1.0 + DRIFT.0 * (time * DRIFT.1 * std::f32::consts::TAU).sin();
        REST * drift + PULSE * self.pulse
    }

    pub fn draw(&mut self, a: &Assets, ground: &Ground, guests: &Guests, dt: f32, time: f32, out: &mut FrameScene) {
        self.pulse *= (-FADE * dt).exp();
        let turned = Mat4::from_rotation_y(ground.yaw) * Mat4::from_scale(Vec3::splat(SCALE));
        if let Some(stage) = a.reg.get("lobby/stage") {
            let place = Mat4::from_translation(ground.floor) * Mat4::from_rotation_y(ground.yaw);
            out.instances.push((stage, Instance::new(place)));
        }
        for (index, colour) in PLACE_LIGHT.into_iter().enumerate() {
            let friend = index.checked_sub(1).and_then(|at| guests.get(at)).is_some_and(Option::is_some);
            let lit = index == 0 || friend;
            let place = Mat4::from_translation(middle(ground, index)) * turned;
            if let Some(mesh) = a.reg.get(if lit { "lobby/disc_own" } else { "lobby/disc" }) {
                let mut disc = Instance::new(place);
                if index > 0 {
                    disc.tint = Vec3::splat(METAL).extend(1.0);
                }
                out.instances.push((mesh, disc));
            }
            if let Some(ring) = a.reg.get("lobby/disc_ring").filter(|_| lit) {
                let strength = if index == 0 { self.strength(time) } else { REST * FRIEND };
                let mut light = Instance::new(place);
                light.tint = (colour * strength).extend(1.0);
                out.instances.push((ring, light));
            }
        }
    }
}
