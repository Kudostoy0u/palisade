//! The surface of living skin, the same for every outfit: pores and folds are rough, only forehead, tip of the nose and lower
//! lip are a little smoother, and blood shines through at nose, ears and cheeks. Without it a face looks like polished clay.
use pal_bake::noise::*;
use pal_bake::Px;
use pal_core::glam::*;
use pal_core::math::smoothstep;

/// Roughness of calm skin; everything below goes up or down from here.
const CALM: f32 = 0.66;

fn spot(q: Vec3, at: Vec3, size: Vec3) -> f32 {
    (-((q - at) / size).length_squared()).exp()
}

/// `q` = place in face space (front is +z), `p` = place on the body, `folds` = 0..1, how deep a line runs here; `blush` = how
/// much red is still missing: little where the face carries its own.
pub fn surface(q: Vec3, p: Vec3, folds: f32, blush: f32, o: &mut Px) {
    let side = vec3(q.x.abs(), q.y, q.z);
    let front = smoothstep(0.02, 0.05, q.z);
    // two sizes of pores: large ones on nose and cheeks, fine ones everywhere
    let coarse = smoothstep(0.60, 0.80, noise3(p * 520.0, 191)) * spot(side, vec3(0.018, -0.026, 0.092), vec3(0.030, 0.026, 0.040));
    let fine = smoothstep(0.52, 0.78, noise3(p * 820.0, 192));
    let uneven = fbm3(p * 70.0, 3, 193) - 0.5;
    let folds = folds.clamp(0.0, 1.0);
    let oily = 0.8 * spot(q, vec3(0.0, 0.046, 0.090), vec3(0.034, 0.014, 0.030))
        + spot(q, vec3(0.0, -0.032, 0.108), vec3(0.010, 0.009, 0.014))
        + 0.9 * spot(q, vec3(0.0, -0.077, 0.090), vec3(0.016, 0.005, 0.016));
    o.rough = (CALM + 0.13 * coarse + 0.09 * fine + 0.12 * folds + 0.16 * uneven - 0.09 * oily.min(1.0)).clamp(0.50, 0.92);
    o.h -= front * (0.00012 * coarse + 0.00005 * fine) + 0.00010 * folds;
    let blood = spot(side, vec3(0.046, -0.020, 0.072), vec3(0.018, 0.015, 0.028))
        + 0.9 * spot(q, vec3(0.0, -0.030, 0.106), vec3(0.013, 0.012, 0.018))
        + 0.9 * spot(side, vec3(0.084, -0.002, -0.010), vec3(0.014, 0.030, 0.024));
    let blotchy = 0.75 + 0.9 * (fbm3(p * 150.0, 2, 194) - 0.5);
    o.col = o.col.lerp(o.col * vec3(1.02, 0.80, 0.77), blush * (blood * blotchy).clamp(0.0, 1.0));
}

/// Stubble as single short hairs that lie downwards. `dense` = 0..1.
pub fn stubble(q: Vec3, hair: Vec3, dense: f32, o: &mut Px) {
    if dense <= 0.0 {
        return;
    }
    let single = noise3(vec3(q.x * 1100.0, q.y * 300.0 + q.x * 90.0, q.z * 1100.0), 195);
    let k = smoothstep(0.86 - 0.34 * dense, 0.96 - 0.30 * dense, single);
    o.col = o.col.lerp(hair, 0.55 * k * dense.min(1.0));
    o.h += 0.00006 * k;
    o.rough += 0.05 * k;
}
