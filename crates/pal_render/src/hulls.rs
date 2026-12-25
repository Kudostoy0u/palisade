//! Boats for the water pass: inside their planks the sea is left out.
use pal_core::{glam::*, hull};

/// The nearest ones count; more than this never lie side by side.
pub const MOST: usize = 8;

/// Mirrored in trans.metal.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct HullU {
    /// how many of `to_boat` count, then nothing
    count: [u32; 4],
    to_boat: [Mat4; MOST],
    along: [f32; 14],
    up: [f32; 6],
    half_width: [[f32; 6]; 14],
}

impl HullU {
    /// `hulls` lead from the world to each boat's own space.
    pub fn new(hulls: &[Mat4], eye: Vec3) -> HullU {
        let mut near: Vec<(f32, &Mat4)> = hulls.iter().filter(|m| m.is_finite()).map(|m| (m.transform_point3(eye).length_squared(), m)).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut to_boat = [Mat4::ZERO; MOST];
        for (slot, (_, m)) in to_boat.iter_mut().zip(&near) {
            *slot = **m;
        }
        HullU { count: [near.len().min(MOST) as u32, 0, 0, 0], to_boat, along: hull::ALONG, up: hull::UP, half_width: hull::HALF_WIDTH }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_boats_are_kept() {
        let at = |x: f32| Mat4::from_translation(vec3(x, 0.0, 0.0)).inverse();
        let boats: Vec<Mat4> = (0..12).map(|i| at(100.0 - i as f32 * 5.0)).collect();
        let u = HullU::new(&boats, Vec3::ZERO);
        assert_eq!((u.count[0], u.to_boat[0]), (8, at(45.0)));
        assert_eq!(HullU::new(&[], Vec3::ZERO).count[0], 0);
    }
}
