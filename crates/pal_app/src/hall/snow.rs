//! Snow in the air of High Camp: small, soft flakes that fall only behind the figures. The snow of a match falls round the
//! camera; in the lobby its flakes would hang before the faces.
use super::{backdrop, camera, Ground};
use pal_core::{math::hash2, scene::*, *};

const FLAKES: i32 = 160;
/// They fall between so many metres behind the player's disc: from the last disc to where a flake is a point.
const NEAR: f32 = 7.0;
const FAR: f32 = 42.0;
/// What the lens sees to each side and up or down, metres for every metre away from it, and a little more.
const ASIDE: f32 = 0.30;
const ABOVE: f32 = 0.17;
/// Metres per second: down, and with the wind to the left of the picture.
const FALL: f32 = 1.1;
const WIND: f32 = 0.7;
/// Radius of a flake, smallest and largest, metres.
const SIZE: (f32, f32) = (0.028, 0.055);
const WHITE: Vec4 = vec4(1.1, 1.1, 1.1, 0.75);
/// Flakes that come and go at the edge of their room do so softly: share of the room.
const EDGE: f32 = 0.08;

pub fn draw(ground: &Ground, backdrop: u8, time: f32, out: &mut FrameScene) {
    if backdrop != backdrop::CAMP {
        return;
    }
    for index in 0..FLAKES {
        let chance = |what: i32| hash2(index, what, 71);
        let back = NEAR + (FAR - NEAR) * chance(0);
        let away = back + camera::DISTANCE;
        // every flake falls through a room of its own as wide and high as the picture is there, and starts again
        let (wide, high) = (away * ASIDE, away * ABOVE);
        let pace = 0.8 + 0.4 * chance(1);
        let across = (chance(2) - time * WIND * pace / (2.0 * wide)).rem_euclid(1.0);
        let down = (chance(3) + time * FALL * pace / (2.0 * high)).rem_euclid(1.0);
        let sway = 0.12 * (time * (0.9 + chance(4)) + chance(5) * 6.3).sin();
        let edge = |at: f32| (at.min(1.0 - at) / EDGE).min(1.0);
        let place = ground.at((across * 2.0 - 1.0) * wide + sway, back, camera::EYE + (1.0 - down * 2.0) * high);
        out.particles.push(Particle {
            pos: place.to_array(),
            size: SIZE.0 + (SIZE.1 - SIZE.0) * chance(6),
            color: (WHITE.truncate()).extend(WHITE.w * edge(across) * edge(down)).to_array(),
            stretch: [0.0; 3],
            rot: 0.0,
            sprite: pal_fx::spr::GLOW_CORE,
            additive: 0.0,
            lit: 1.0,
            soft: 0.0,
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_flake_falls_before_the_figures() {
        let ground = Ground { floor: vec3(3.0, 120.0, -7.0), yaw: 0.6 };
        for (backdrop, flakes) in [(backdrop::CAMP, FLAKES as usize), (backdrop::HARBOUR, 0)] {
            for time in [0.0, 3.7, 4000.0] {
                let mut out = FrameScene::default();
                draw(&ground, backdrop, time, &mut out);
                assert_eq!(out.particles.len(), flakes);
                let ahead = math::yaw_dir(ground.view());
                assert!(out.particles.iter().all(|flake| (Vec3::from(flake.pos) - ground.floor).dot(ahead) > NEAR - 0.01));
            }
        }
    }
}
