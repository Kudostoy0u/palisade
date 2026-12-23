//! 0..1 noise for paint. pal_core's noise is signed, about -1..1 with most values inside +-0.6; layers want 0..1 around 0.5.
//! Not re-exported at the crate root, so that `use pal_bake::*` beside `use pal_core::math::*` stays unambiguous.
use glam::*;
use pal_core::math::{self, saturate};
fn unit(n: f32) -> f32 { saturate(0.5 + 0.75 * n) }
pub fn noise2(p: Vec2, seed: u32) -> f32 { unit(math::noise2(p, seed)) }
pub fn noise3(p: Vec3, seed: u32) -> f32 { unit(math::noise3(p, seed)) }
pub fn fbm2(p: Vec2, oct: u32, seed: u32) -> f32 { unit(math::fbm2(p, oct, seed)) }
pub fn fbm3(p: Vec3, oct: u32, seed: u32) -> f32 { unit(math::fbm3(p, oct, seed)) }
#[cfg(test)]
mod tests { use super::*;
    #[test] fn centred_on_half() { let v: Vec<f32> = (0..20000).map(|i| fbm3(vec3(i as f32 * 0.137, i as f32 * 0.071, 3.3), 3, 7)).collect(); let m = v.iter().sum::<f32>() / v.len() as f32; assert!((m - 0.5).abs() < 0.03, "mean {m}"); assert!(v.iter().any(|x| *x < 0.25) && v.iter().any(|x| *x > 0.75)) }
}
