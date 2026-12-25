//! A folded pressure plate. The deployed plate opens to five times this width.
use crate::*;
use pal_core::mesh::{bbox, cylinder};

pub fn build() -> Built {
    let mut plate = bbox(vec3(1.7, 0.1, 1.7), 0.04, 2).at(Vec3::Y * 0.05).paint(Mat::GunMetal, [38, 53, 66]);
    for sign in [-1.0, 1.0] {
        for (x, z) in [(sign, 0.0_f32), (0.0_f32, sign)] {
            let edge = vec3(x, 0.0, z);
            plate.append(&bbox(vec3(1.46 - x.abs()*1.38, 0.05, 1.46 - z.abs()*1.38), 0.013, 1)
                .at(edge * 0.77 + Vec3::Y * 0.11).paint(Mat::MetalPainted, [247, 147, 40]));
        }
    }
    for x in [-0.5, 0.0, 0.5] {
        for z in [-0.5, 0.0, 0.5] {
            let p = vec3(x, 0.10, z);
            plate.append(&bbox(vec3(0.465, 0.045, 0.465), 0.02, 1).at(p).paint(Mat::MetalPainted, [39, 127, 134]));
            plate.append(&cylinder(0.157, 0.143, 0.055, 12, 0.005).at(p).paint(Mat::GunMetal, [24, 37, 46]));
            plate.append(&cylinder(0.103, 0.014, 0.155, 8, 0.0).at(p + Vec3::Y * 0.055).paint(Mat::MetalBare, [213, 230, 238]));
        }
    }
    (plate.scaled(Vec3::splat(0.2)), vec![])
}
