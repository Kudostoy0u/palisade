//! Shape of an open boat below the rail: where the sea must not be drawn, because the planks keep it out.
//! Boat space in metres: x right, bow at -z, y = 0 at the keel line. The numbers are printed from the model of the skiff
//! (pal_vehicle/src/models/skiff.rs); when the model changes, print them again.
use glam::Vec3;

/// Stations along the boat, bow first.
pub const ALONG: [f32; 14] = [-2.60, -2.45, -2.30, -2.15, -1.80, -1.60, -1.10, -0.90, -0.20, 0.40, 0.80, 1.50, 1.70, 2.45];
/// Heights over the keel at which the width is known. Between the last one and the rail the sides hardly widen.
pub const UP: [f32; 6] = [0.04, 0.10, 0.20, 0.30, 0.45, 0.60];
/// Outside half width at each station and height.
pub const HALF_WIDTH: [[f32; 6]; 14] = [
    [0.0, 0.000, 0.000, 0.000, 0.000, 0.000],
    [0.0, 0.000, 0.000, 0.000, 0.019, 0.051],
    [0.0, 0.000, 0.000, 0.026, 0.074, 0.124],
    [0.0, 0.000, 0.022, 0.067, 0.133, 0.196],
    [0.0, 0.024, 0.125, 0.204, 0.297, 0.371],
    [0.0, 0.060, 0.209, 0.307, 0.403, 0.471],
    [0.0, 0.227, 0.454, 0.565, 0.649, 0.687],
    [0.0, 0.292, 0.532, 0.636, 0.714, 0.746],
    [0.0, 0.395, 0.631, 0.727, 0.803, 0.835],
    [0.0, 0.419, 0.656, 0.752, 0.828, 0.862],
    [0.0, 0.405, 0.653, 0.751, 0.828, 0.862],
    [0.0, 0.313, 0.608, 0.721, 0.802, 0.835],
    [0.0, 0.272, 0.585, 0.705, 0.787, 0.820],
    [0.0, 0.112, 0.480, 0.619, 0.703, 0.732],
];
/// Lowest point of the rail over the keel: a sea above it comes in.
pub const RAIL: f32 = 0.83;
/// Thickness of the planks. The edge of the hole in the sea lies inside them, where nobody sees it.
pub const PLANK: f32 = 0.02;

/// Is a point in boat space inside the planks? The water shader (`in_hull` in trans.metal) does the same.
pub fn inside(at: Vec3) -> bool {
    let last = ALONG.len() - 1;
    if at.y < UP[0] || at.y > RAIL || at.z < ALONG[0] || at.z > ALONG[last] {
        return false;
    }
    let (station, along) = between(&ALONG, at.z);
    let (level, up) = between(&UP, at.y);
    let width = |s: usize| HALF_WIDTH[s][level] + (HALF_WIDTH[s][level + 1] - HALF_WIDTH[s][level]) * up;
    at.x.abs() < width(station) + (width(station + 1) - width(station)) * along - PLANK
}

/// The step that holds `value`, and how far into it, 0 to 1.
fn between(steps: &[f32], value: f32) -> (usize, f32) {
    let step = steps.iter().skip(1).take(steps.len() - 2).filter(|s| value >= **s).count();
    (step, ((value - steps[step]) / (steps[step + 1] - steps[step])).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;

    /// Height of the still sea over the keel.
    const SEA: f32 = 0.26;

    #[test]
    fn the_floor_is_dry_and_the_sea_reaches_the_planks() {
        assert!(inside(vec3(0.0, SEA, 0.0)) && inside(vec3(0.65, SEA, 0.4)) && inside(vec3(-0.3, SEA, -1.6 + 0.4)));
        // outside the planks at the water line, though still under the rail
        assert!(!inside(vec3(0.74, SEA, 0.4)) && !inside(vec3(0.30, SEA, -1.8)));
        assert!(!inside(vec3(0.0, SEA, -2.7)) && !inside(vec3(0.0, SEA, 2.5)) && !inside(vec3(0.0, 0.9, 0.0)));
    }

    #[test]
    fn stations_and_heights_rise() {
        assert!(ALONG.windows(2).all(|w| w[0] < w[1]) && UP.windows(2).all(|w| w[0] < w[1]) && UP[5] < RAIL);
    }
}
