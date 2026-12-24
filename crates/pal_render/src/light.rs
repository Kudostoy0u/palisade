//! `FrameScene::light` turned into what the shaders read. The day gives exactly the numbers that used to stand in the shaders.
use bytemuck::{Pod, Zeroable};
use pal_core::{glam::*, scene::SceneLight};

/// Sun disc, clouds, upper haze and the sky below the horizon have no field of their own: they follow the sun, the sky light, the haze and the horizon.
const DAY_DISC: Vec3 = Vec3::new(1.0, 0.86, 0.62);
const DAY_CLOUD_SUN: Vec3 = Vec3::new(1.0, 0.922, 0.775);
const DAY_CLOUD_LOW: Vec3 = Vec3::new(0.40, 0.515, 0.71);
const DAY_CLOUD_TOP: Vec3 = Vec3::new(0.62, 0.75, 0.93);
const DAY_HAZE_UP: Vec3 = Vec3::new(0.30, 0.55, 0.86);
const DAY_SKY_LOW: Vec3 = Vec3::new(0.30, 0.48, 0.60);
/// Lowest and highest sun, degrees. At 2 the shadow of a man is 50 m long; straight overhead the shadow maps would have no fixed direction.
const SUN_HEIGHT: (f32, f32) = (2.0, 85.0);
const MAX_COLOUR: f32 = 50.0;
const MAX_HAZE: f32 = 0.02;

/// End of `Frame` in common.metal, same order.
#[repr(C)] #[derive(Clone, Copy, Pod, Zeroable)]
pub struct SkyU {
    pub zenith: Vec4, pub middle: Vec4, pub horizon: Vec4, pub low: Vec4, pub glow: Vec4, pub disc: Vec4,
    pub haze: Vec4, pub haze_up: Vec4, pub haze_sun: Vec4,
    pub cloud_sun: Vec4, pub cloud_low: Vec4, pub cloud_top: Vec4,
}
impl SkyU {
    pub fn new(l: &SceneLight) -> SkyU {
        let day = SceneLight::day(); let (sun, sky) = (l.sun / day.sun, l.sky / day.sky); let v = |c: Vec3| c.extend(0.0);
        SkyU {
            zenith: v(l.zenith), middle: v(l.middle), horizon: v(l.horizon), low: v(DAY_SKY_LOW * (l.horizon / day.horizon)), glow: v(l.glow), disc: v(DAY_DISC * sun),
            haze: v(l.haze), haze_up: v(DAY_HAZE_UP * (l.haze / day.haze)), haze_sun: v(l.haze_sun),
            cloud_sun: v(DAY_CLOUD_SUN * sun), cloud_low: v(DAY_CLOUD_LOW * sky), cloud_top: v(DAY_CLOUD_TOP * sky),
        }
    }
}
fn luma(c: Vec3) -> f32 { c.dot(vec3(0.2126, 0.7152, 0.0722)) }
/// Brightness of things the shaders give a colour but no light (water body, Squall), 1 by day.
pub fn unlit(l: &SceneLight) -> f32 { let day = luma(SceneLight::day().sky); (luma(l.sky) / day).min(1.5) }

/// The light to draw with: the scene's own, made safe, or the day.
pub fn of(scene: Option<SceneLight>) -> SceneLight {
    let day = SceneLight::day(); let Some(l) = scene else { return day };
    let colour = |c: Vec3, or: Vec3| if c.is_finite() { c.clamp(Vec3::ZERO, Vec3::splat(MAX_COLOUR)) } else { or };
    let number = |x: f32, max: f32, or: f32| if x.is_finite() { x.clamp(0.0, max) } else { or };
    let dir = if l.dir.is_normalized() { l.dir } else if l.dir.is_finite() { l.dir.normalize_or(day.dir) } else { day.dir };
    let height = dir.y.clamp(-1.0, 1.0).asin().to_degrees(); let safe = height.clamp(SUN_HEIGHT.0, SUN_HEIGHT.1);
    let mut o = SceneLight {
        dir, sun: colour(l.sun, day.sun), sky: colour(l.sky, day.sky), ground: colour(l.ground, day.ground),
        zenith: colour(l.zenith, day.zenith), middle: colour(l.middle, day.middle), horizon: colour(l.horizon, day.horizon), glow: colour(l.glow, day.glow),
        haze: colour(l.haze, day.haze), haze_sun: colour(l.haze_sun, day.haze_sun), haze_density: number(l.haze_density, MAX_HAZE, day.haze_density), exposure: number(l.exposure, 8.0, 0.0),
    };
    if safe != height { o = o.at_height(safe) } o
}
/// Too different to let the clouds and far shadows catch up over the next frames.
pub fn jumped(a: &SceneLight, b: &SceneLight) -> bool {
    let far = |p: Vec3, q: Vec3| (p - q).abs().max_element() > 0.05 * p.max(q).max_element().max(0.02);
    a.dir.dot(b.dir) < 0.9998 || far(a.sun, b.sun) || far(a.sky, b.sky) || far(a.horizon, b.horizon)
}

#[cfg(test)]
mod tests { use super::*;
    #[test] fn no_light_is_exactly_the_day() {
        assert_eq!(of(None), SceneLight::day()); assert_eq!(of(Some(SceneLight::day())), SceneLight::day()); assert_eq!(unlit(&of(None)), 1.0);
        let u = SkyU::new(&of(None)); assert_eq!((u.disc.truncate(), u.cloud_sun.truncate(), u.cloud_low.truncate(), u.cloud_top.truncate()), (DAY_DISC, DAY_CLOUD_SUN, DAY_CLOUD_LOW, DAY_CLOUD_TOP));
        assert_eq!((u.low.truncate(), u.haze_up.truncate()), (DAY_SKY_LOW, DAY_HAZE_UP));
    }
    #[test] fn broken_light_is_made_safe() {
        let bad = SceneLight { dir: Vec3::NAN, sun: vec3(f32::INFINITY, 0.0, 0.0), haze_density: f32::NAN, sky: -Vec3::ONE, ..SceneLight::day() }; let l = of(Some(bad)); let day = SceneLight::day();
        assert_eq!((l.dir, l.sun, l.haze_density, l.sky), (day.dir, day.sun, day.haze_density, Vec3::ZERO));
        let set = of(Some(SceneLight { dir: vec3(1.0, -0.4, 0.0), ..day })); assert!((set.dir.y.asin().to_degrees() - 2.0).abs() < 0.01 && set.dir.x > 0.9);
    }
    #[test] fn a_low_sun_keeps_casters_outside_the_picture() {
        const MAP: u32 = 2048; use crate::frame::{cascade, cascade_to}; let cam = pal_core::scene::Camera { pos: vec3(0.0, 2.0, 0.0), ..Default::default() };
        for deg in [5.0, 8.0, 15.0] { let l = SceneLight::day().at_height(deg); assert!((l.dir.y.asin().to_degrees() - deg).abs() < 0.01);
            for i in 0..4 { let c = cascade_to(i, &cam, MAP, l.dir); let v = c.view.expect("view"); let seen = cam.pos + cam.fwd() * 5.0; let caster = seen + l.dir * 90.0; assert!(v.sphere(caster, 1.0), "{deg} degrees, cascade {i}") } }
        assert_eq!(cascade(1, &cam, MAP).vp, cascade_to(1, &cam, MAP, SceneLight::day().dir).vp);
    }
}
