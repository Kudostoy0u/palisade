//! Light of the lobby: sun, sky and haze of each backdrop, lamps on the people, and the far blur behind the discs.
//! Look at it with the lobby capture; the numbers are judged by eye. Colours are linear, not sRGB.
use super::{discs, Ground};
use pal_core::{math::smoothstep, scene::*, *};

/// Metres from the lens where the backdrop begins to blur, and where it is fully soft: behind the last disc.
/// Goes into `FrameScene::soft` as soon as Rendering's second patch is in this copy.
#[allow(dead_code)]
const SOFT: [f32; 2] = [14.0, 30.0];

/// Light of the ring in the player's disc, coral to amber. Four lamps, one on each side of the boots; it ends below the
/// knee. They sit below the disc, so that the metal does not mirror them as four bright dots.
const RING: Vec3 = vec3(1.20, 0.42, 0.13);
const RING_OUT: f32 = 0.50;
const RING_UP: f32 = -0.12;
const RING_RADIUS: f32 = 0.70;

/// The lamp of a friend, from the middle of his disc: right, back, up, in metres. How far it reaches, and its share of the key lamp.
const FRIEND_LAMP: Vec3 = vec3(-0.65, -1.20, 2.15);
const FRIEND_REACH: f32 = 2.9;
const FRIEND_KEY: f32 = 0.72;

/// A faint light over a disc where nobody stands, so that its bright rim is seen in front of the dark deck. It does not
/// glow: only the player's own disc does. Metres above its middle, and reach.
const EMPTY_UP: f32 = 1.6;
const EMPTY_REACH: f32 = 2.3;
const EMPTY: Vec3 = vec3(0.9, 0.94, 1.0);
/// A friend who walks up changes the light on his disc: from this far away on (metres, there and still coming).
const COMING: (f32, f32) = (0.35, 1.10);

/// The lamps from behind while the player hangs under a glider: metres back, metres higher than usual, and their share of the light.
/// Where they stand otherwise they would burn the raised arm on their side to white.
const HANGING: Vec3 = vec3(1.25, 0.45, 0.40);

/// Soft shadows on the disc: where from the middle of a figure (right, front), across in metres, how dark.
const SHADOWS: [(f32, f32, f32, f32); 3] = [(0.0, 0.0, 1.10, 0.45), (0.17, 0.05, 0.50, 0.60), (-0.17, 0.05, 0.50, 0.60)];
/// A figure this close to the middle of a disc stands on it, metres.
const ON_DISC: f32 = 0.6;

/// How one backdrop lights the scene.
struct Mood {
    /// Direction comes from `sun_at` and `sun_height`.
    light: SceneLight,
    /// Where the sun stands as the camera sees it: to the right and to the back.
    sun_at: Vec2,
    /// Degrees above the horizon.
    sun_height: f32,
    /// Lamp from the front left and above, on faces.
    key: Vec3,
    /// Lamps from behind, the strong one on the side of the sun: the edge on hair and shoulders.
    rim: Vec3,
}

/// Index in [`BACKDROPS`]; anything beyond it is lit like the first.
fn mood(backdrop: u8) -> Mood {
    let day = SceneLight::day();
    match backdrop {
        // the city across the water: the sun goes down behind it
        1 => Mood {
            light: SceneLight {
                sun: vec3(1.0, 0.46, 0.18) * 1.90,
                sky: vec3(0.38, 0.54, 0.74) * 0.68,
                ground: vec3(0.40, 0.27, 0.24) * 0.55,
                zenith: vec3(0.020, 0.075, 0.26),
                middle: vec3(0.09, 0.20, 0.46),
                horizon: vec3(0.86, 0.40, 0.15),
                glow: vec3(2.4, 0.80, 0.22),
                haze: vec3(0.56, 0.25, 0.19),
                haze_sun: vec3(1.15, 0.48, 0.18),
                haze_density: 0.0009,
                exposure: 1.12,
                ..day
            },
            sun_at: vec2(0.30, 0.95),
            sun_height: 5.0,
            key: vec3(1.0, 0.82, 0.65) * 5.0,
            rim: vec3(1.0, 0.52, 0.26) * 20.0,
        },
        // Lanternmouth at blue hour: the lanterns are the warm light
        2 => Mood {
            light: SceneLight {
                sun: vec3(0.55, 0.70, 1.0) * 0.34,
                sky: vec3(0.36, 0.48, 0.70) * 0.52,
                ground: vec3(0.42, 0.32, 0.24) * 0.22,
                zenith: vec3(0.007, 0.022, 0.085),
                middle: vec3(0.024, 0.058, 0.16),
                horizon: vec3(0.10, 0.14, 0.25),
                glow: vec3(0.10, 0.14, 0.24),
                haze: vec3(0.060, 0.092, 0.17),
                haze_sun: vec3(0.085, 0.12, 0.20),
                haze_density: 0.0016,
                exposure: 1.60,
                ..day
            },
            sun_at: vec2(0.70, 0.60),
            sun_height: 34.0,
            key: vec3(1.0, 0.72, 0.44) * 2.4,
            rim: vec3(0.46, 0.66, 1.0) * 6.0,
        },
        // the salvage rig: a low golden sun behind on the left
        3 => Mood {
            light: SceneLight {
                sun: vec3(1.0, 0.64, 0.32) * 3.10,
                sky: vec3(0.56, 0.54, 0.76) * 1.00,
                ground: vec3(0.42, 0.34, 0.26) * 0.85,
                zenith: vec3(0.032, 0.13, 0.50),
                middle: vec3(0.13, 0.23, 0.56),
                horizon: vec3(0.88, 0.42, 0.16),
                glow: vec3(2.1, 0.95, 0.34),
                haze: vec3(0.66, 0.38, 0.24),
                haze_sun: vec3(1.30, 0.72, 0.32),
                haze_density: 0.0010,
                exposure: 1.05,
                ..day
            },
            sun_at: vec2(-0.55, 0.84),
            sun_height: 13.0,
            key: vec3(1.0, 0.85, 0.70) * 4.8,
            rim: vec3(1.0, 0.64, 0.34) * 20.0,
        },
        // the camp on the heights: a pale sun behind snow in the air
        4 => Mood {
            light: SceneLight {
                sun: vec3(1.0, 0.94, 0.86) * 1.70,
                sky: vec3(0.62, 0.70, 0.84) * 1.45,
                ground: vec3(0.58, 0.64, 0.74) * 1.10,
                zenith: vec3(0.20, 0.34, 0.56),
                middle: vec3(0.26, 0.45, 0.78),
                horizon: vec3(0.58, 0.74, 0.92),
                glow: vec3(1.30, 0.98, 0.66),
                haze: vec3(0.66, 0.75, 0.85),
                haze_sun: vec3(0.86, 0.84, 0.80),
                haze_density: 0.0022,
                exposure: 0.92,
                ..day
            },
            sun_at: vec2(-0.80, 0.55),
            sun_height: 24.0,
            key: vec3(1.0, 0.86, 0.72) * 3.6,
            rim: vec3(0.60, 0.80, 1.0) * 7.0,
        },
        // a field of the Shoals on a glowing evening: the low sun behind on the right, just outside the picture
        _ => Mood {
            light: SceneLight {
                sun: vec3(1.0, 0.58, 0.27) * 3.20,
                sky: vec3(0.42, 0.56, 0.74) * 0.92,
                ground: vec3(0.46, 0.33, 0.24) * 0.85,
                zenith: vec3(0.030, 0.12, 0.46),
                middle: vec3(0.11, 0.23, 0.54),
                horizon: vec3(0.92, 0.42, 0.15),
                glow: vec3(2.0, 0.72, 0.20),
                haze: vec3(0.68, 0.31, 0.20),
                haze_sun: vec3(1.35, 0.62, 0.25),
                haze_density: 0.0011,
                exposure: 1.08,
                ..day
            },
            sun_at: vec2(0.48, 0.88),
            sun_height: 10.0,
            key: vec3(1.0, 0.85, 0.70) * 5.0,
            rim: vec3(1.0, 0.60, 0.30) * 20.0,
        },
    }
}

/// `ring` = brightness of the player's disc. `hangs`: he hangs under a glider, higher up and with raised arms.
pub fn draw(ground: &Ground, backdrop: u8, ring: f32, hangs: bool, out: &mut FrameScene) {
    let Mood { light, sun_at, sun_height, key, rim } = mood(backdrop);
    let dir = ground.at(sun_at.x, sun_at.y, 0.0) - ground.floor;
    out.light = Some(SceneLight { dir, ..light }.at_height(sun_height));
    let mut lamp = |right: f32, back: f32, up: f32, radius: f32, color: Vec3| {
        out.lights.push(PointLight { pos: ground.at(right, back, up), radius, color });
    };
    // close to the player and above his eyes: his face is the brightest thing in the picture
    lamp(-0.95, -1.55, 2.35, 3.6, key);
    let side = if sun_at.x < 0.0 { -1.0 } else { 1.0 };
    let (back, up, rim) = if hangs { (HANGING.x, HANGING.y, rim * HANGING.z) } else { (0.75, 0.0, rim) };
    lamp(0.85 * side, back, 2.25 + up, 2.4, rim);
    lamp(-0.85 * side, back, 2.15 + up, 2.4, rim * 0.35);
    for (right, back) in [(-RING_OUT, 0.0), (RING_OUT, 0.0), (0.0, -RING_OUT), (0.0, RING_OUT)] {
        lamp(right, back, RING_UP, RING_RADIUS, RING * ring);
    }
    // a lamp of their own for the friends, from the front left: eyes and mouth can be read, but he stays the brightest
    for index in 1..PLACES {
        let middle = discs::middle(ground, index);
        let free = smoothstep(COMING.0, COMING.1, nearest(middle, out));
        if free > 0.0 {
            out.lights.push(PointLight { pos: middle + Vec3::Y * EMPTY_UP, radius: EMPTY_REACH, color: EMPTY * free });
        }
        if free < 1.0 {
            let pos = middle + ground.at(FRIEND_LAMP.x, FRIEND_LAMP.y, FRIEND_LAMP.z) - ground.floor;
            out.lights.push(PointLight { pos, radius: FRIEND_REACH, color: key * FRIEND_KEY * (1.0 - free) });
        }
    }
    shadows(ground, out);
}

/// Metres from the middle of a disc to whoever is nearest to it.
fn nearest(middle: Vec3, out: &FrameScene) -> f32 {
    let far = |figure: &SkinnedInstance| figure.inst.xform.w_axis.truncate().distance(middle);
    out.skinned.iter().map(far).fold(f32::MAX, f32::min)
}

/// Where somebody stands who is on the disc with this middle.
fn on_disc(middle: Vec3, out: &FrameScene) -> Option<Mat4> {
    let stands = |figure: &&SkinnedInstance| figure.inst.xform.w_axis.truncate().distance(middle) < ON_DISC;
    out.skinned.iter().find(stands).map(|figure| figure.inst.xform)
}

/// Dark under the boots of everybody who stands on a disc. A low sun leaves too little shadow there and they seem to float.
fn shadows(ground: &Ground, out: &mut FrameScene) {
    for index in 0..PLACES {
        let middle = discs::middle(ground, index);
        let Some(place) = on_disc(middle, out) else { continue };
        for (right, front, size, dark) in SHADOWS {
            let pos = place.transform_point3(vec3(right, 0.0, -front));
            let color = Vec3::ZERO.extend(dark);
            out.decals.push(Decal { pos: vec3(pos.x, middle.y, pos.z), nrm: Vec3::Y, size, rot: 0.0, sprite: pal_fx::spr::GLOW, color });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_disc_is_lit_from_above() {
        let ground = Ground { floor: vec3(40.0, 12.0, -90.0), yaw: 0.9 };
        let mut scene = FrameScene::default();
        draw(&ground, 0, 1.0, false, &mut scene);
        for index in 1..PLACES {
            let above = discs::middle(&ground, index) + Vec3::Y * EMPTY_UP;
            assert!(scene.lights.iter().any(|lamp| lamp.pos.distance(above) < 1e-3), "{index}");
        }
    }

    #[test]
    fn every_backdrop_has_its_own_light() {
        let ground = Ground { floor: vec3(40.0, 12.0, -90.0), yaw: 0.9 };
        let lights: Vec<_> = (0..BACKDROPS.len() as u8)
            .map(|backdrop| {
                let mut scene = FrameScene::default();
                draw(&ground, backdrop, 1.0, false, &mut scene);
                scene.light.expect("a light")
            })
            .collect();
        for (index, light) in lights.iter().enumerate() {
            assert!(light.dir.is_normalized() && light.dir.y > 0.0, "{index}");
            assert!(lights[..index].iter().all(|other| other != light), "{index} is lit like another");
        }
    }
}
