//! "Sandhopper": light dune buggy for survey crews. A pointed pressed-metal wedge hung in a tube frame, two buckets with webbing, a flat twin with its fan showing at the back,
//! long swing arms on coil-overs, a laced canvas sun panel, and a whip pole so the next dune sees it coming.
use super::kit::*;
use super::BUGGY;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const FAR: [f32; 3] = [24.0, 70.0, 600.0];
pub const PARTS: &[Part] = &[
    part("vehicle/buggy/body", body, 2.0, FAR).ground(), part("vehicle/buggy/body_worn1", body, 2.0, FAR).ground().dmg(1), part("vehicle/buggy/body_worn2", body, 2.0, FAR).ground().dmg(2), part("vehicle/buggy/wreck", wreck, 2.0, FAR).ground().dmg(3),
    part("vehicle/buggy/glass", glass, 2.0, FAR), part("vehicle/buggy/wheel_f", wheel_f, 1.2, FAR).road(Road::Tyre(0.40)), part("vehicle/buggy/wheel_r", wheel_r, 1.2, FAR).road(Road::Tyre(0.46)), part("vehicle/buggy/steer", steer, 0.8, [12.0, 30.0, 60.0]),
    part("vehicle/buggy/arm_f", arm_f, 1.0, FAR), part("vehicle/buggy/arm_r", arm_r, 1.0, FAR), part("vehicle/buggy/spring_f", spring_f, 0.8, FAR), part("vehicle/buggy/spring_r", spring_r, 0.8, FAR),
    part("vehicle/buggy/lights", lights, 2.0, FAR), part("vehicle/buggy/brake", brake, 2.0, FAR),
];

const CAGE: S = CREAM;
// ---------------------------------------------------------------- surfaces
fn nose_w(z: f32) -> f32 { spline(&[(-1.62, 0.262), (-1.20, 0.325), (-0.95, 0.392), (-0.66, 0.468)], z) }
fn nose_y(z: f32) -> f32 { spline(&[(-1.62, 0.690), (-1.40, 0.752), (-1.00, 0.858), (-0.66, 0.945)], z) }
const NR: f32 = 0.060; const NB: f32 = 0.480;
/// Wedge skin: `a` runs across the top, over the shoulder and down the flank.
fn hood(a: f32, z: f32) -> Vec3 {
    let (w, top) = (nose_w(z), nose_y(z)); let (sg, a) = (a.signum(), a.abs()); let flat = w - NR; let arc = NR * FRAC_PI_2; let spine = 0.022 * smoothstep(0.115, 0.075, a) * smoothstep(-1.60, -1.35, z);
    let c = |x: f32| 0.030 * (1.0 - (x / w).powi(2)); if a < flat { vec3(sg * a, top + c(a) - c(flat) + spine, z) } else if a < flat + arc { let k = (a - flat) / NR; vec3(sg * (flat + NR * k.sin()), top - NR + NR * k.cos(), z) } else { vec3(sg * w, top - NR - (a - flat - arc), z) }
}
/// The same skin with the shoulder at fixed `u` (1 to 1.2), so mesh lines run along the crease while the nose narrows.
fn hood_u(u: f32, z: f32) -> Vec3 { let (s, u) = (u.signum(), u.abs()); let flat = nose_w(z) - NR; let arc = NR * FRAC_PI_2; hood(s * if u < 1.0 { u * flat } else if u < 1.2 { flat + (u - 1.0) / 0.2 * arc } else { flat + arc + u - 1.2 }, z) }
fn hood_edge(z: f32) -> f32 { nose_w(z) - NR + NR * FRAC_PI_2 + (nose_y(z) - NR - NB) }
fn side(z: f32, y: f32) -> Vec3 { vec3(lerp(0.565, 0.615, smoothstep(-0.70, -0.20, z)) + 0.018 * (((y - 0.36) / 0.40).clamp(0.0, 1.0) * PI).sin(), y, z) }
const ROOF_Y: f32 = 1.690;
fn canvas(x: f32, z: f32) -> Vec3 { let (u, v) = (x / 0.50, (z - 0.24) / 0.40); vec3(x, ROOF_Y - 0.030 * (1.0 - u * u).max(0.0) * (1.0 - v * v).max(0.0) + 0.004 * (x * 22.0).sin() * (1.0 - v * v).max(0.0), z) }
/// Screen plane between the pillars.
fn screen(x: f32, y: f32) -> Vec3 { vec3(x, y, -0.705 + (y - 0.96) * 0.80) }

fn body(k: &mut K) {
    let d = k.dmg; tub(k); frame(k); seats(k); dash(k); engine(k); luggage(k); marks(k);
    let m = std::mem::take(&mut k.m); k.m = batter(m, match d { 1 => DENT1, 2 => DENT2, _ => &[] }, if d == 2 { 0.006 } else { 0.0 });
}
const DENT1: &[Dent] = &[dent([-0.25, 0.75, -1.50], 0.45, [0.05, -0.05, 0.08]), dent([0.62, 0.55, 0.10], 0.40, [-0.07, 0.0, 0.0]), dent([0.2, 0.90, -0.95], 0.30, [0.0, -0.05, 0.0]), dent([-0.12, 1.67, 0.17], 0.42, [0.0, -0.20, 0.03])];
const DENT2: &[Dent] = &[dent([-0.22, 0.72, -1.62], 0.46, [0.13, -0.08, 0.20]), dent([0.62, 0.55, 0.10], 0.50, [-0.11, 0.0, 0.0]), dent([0.06, 0.92, -0.95], 0.34, [0.0, -0.11, 0.03]), dent([-0.55, 1.60, 0.0], 0.60, [0.07, -0.10, 0.04]), dent([0.50, 1.66, -0.15], 0.62, [-0.10, -0.27, 0.09]), dent([-0.62, 0.6, 0.3], 0.45, [0.08, 0.0, 0.0])];

// ---------------------------------------------------------------- pressed metal
fn tub(k: &mut K) {
    let d = k.dmg; let lift = if d == 2 { 0.05 } else { 0.0 };
    let zs = [-1.615, -1.40, -1.20, -0.95, -0.675]; let mut o: Vec<Vec2> = zs.iter().map(|z| vec2(1.2 + nose_y(*z) - NR - NB, *z)).collect(); o.extend(zs.iter().rev().map(|z| vec2(-(1.2 + nose_y(*z) - NR - NB), *z)));
    let up = |z: f32| { let q = ((z + 0.675) / -0.94).clamp(0.0, 1.0); vec3(lift * 0.6 * q, lift * q, 0.0) }; let f = |a: f32, z: f32| hood(a, z) + up(z);
    if d >= 2 { bare_nose(k, &o, &up) } else { k.panel(&|u, z| hood_u(u, z) + up(z), Vec3::Y, &o, &[], PN.xs(&[-1.2, -1.13, -1.07, -1.0, -0.66, -0.33, -0.21, 0.21, 0.33, 0.66, 1.0, 1.07, 1.13, 1.2]).cell(0.1, if d > 0 && k.hi() { 0.05 } else { 0.13 }).bev(0.013, 0.030), PAINT) }
    // blunt tip with a clipped slot, belly pan
    let slot = poly(&[(-0.155, 0.545, 0.012), (0.155, 0.545, 0.012), (0.155, 0.628, 0.012), (-0.105, 0.628, 0.010), (-0.155, 0.588, 0.010)], 2); let nf = |x: f32, y: f32| vec3(x + lift * 0.6, y + lift, -1.640 + (y - 0.48) * 0.12 + 0.05 * (x / 0.26).powi(2));
    k.panel(&nf, -Vec3::Z, &poly(&[(-0.255, 0.485, 0.03), (0.255, 0.485, 0.03), (0.255, 0.684, 0.055), (-0.255, 0.684, 0.055)], 3), &if k.mid() { vec![slot] } else { vec![] }, PN.cell(0.2, 0.2).bev(0.012, 0.035), PAINT);
    if k.mid() { k.b(vec3(0.0, 0.585, -1.575), vec3(0.40, 0.15, 0.03), 0.0, SEAM); if k.hi() { for i in 0..3 { k.b(vec3(-0.075 + i as f32 * 0.075, 0.586, -1.612), vec3(0.018, 0.09, 0.02), 0.0, ZINC) } } }
    k.panel(&|x, z| vec3(x, lerp(0.47, 0.385, smoothstep(-1.60, -0.80, z)), z), -Vec3::Y, &[vec2(-0.25, -1.60), vec2(0.25, -1.60), vec2(0.45, -0.68), vec2(-0.45, -0.68)], &[], PN.cell(0.5, 0.3).bev(0.0, 0.01).back(), ZINC_D);
    // cowl lip and the shoulders beside it
    k.panel(&|x, z| vec3(x, 0.962 + 0.030 * (1.0 - (x / 0.47).powi(2)) + (z + 0.60) * 0.10, z), Vec3::Y, &poly(&[(-0.462, -0.662, 0.02), (0.462, -0.662, 0.02), (0.462, -0.500, 0.03), (-0.462, -0.500, 0.03)], 2), &[], PN.cell(0.16, 0.2).bev(0.012, 0.030), PAINT);
    k.mir(|k| { k.panel(&|x, y| vec3(x, y, -0.688), -Vec3::Z, &poly(&[(0.440, 0.372, 0.0), (0.572, 0.372, 0.02), (0.572, 0.775, 0.03), (0.440, 0.875, 0.02)], 2), &[], PN.cell(0.3, 0.3).bev(0.010, 0.025).back(), PAINT) });
    // flanks of the tub
    k.both(|k, sd| { let o = poly(&[(-0.678, 0.372, 0.03), (0.640, 0.372, 0.03), (0.640, 0.800, 0.03), (0.470, 0.700, 0.10), (-0.300, 0.640, 0.16), (-0.678, 0.790, 0.03)], 3);
        k.panel(&side, Vec3::X, &o, &[], if d > 0 && k.hi() { PN.cell(0.085, 0.085) } else { PN.cell(k.pick(0.22, 0.32, 0.32), 0.14) }.bev(0.013, 0.026).back(), PAINT);
        if k.mid() { k.pipe(&[side(-0.670, 0.785) - Vec3::X * 0.012, side(-0.300, 0.644) - Vec3::X * 0.012, side(0.470, 0.704) - Vec3::X * 0.012, side(0.636, 0.796) - Vec3::X * 0.012], 0.16, 0.017, 7, INK.wear(2)); k.beam(vec3(0.610, 0.380, -0.66), vec3(0.635, 0.380, 0.63), 0.050, 0.055, 0.012, INK.wear(3)) }
        if k.lod == 2 { k.keep = true; k.patch(vec3(0.645, 0.515, 0.18), Vec3::Z * -0.76, Vec3::Y * 0.15, CREAM); k.keep = false }
        if k.lod == 1 { k.panel(&side, Vec3::X, &[vec2(-0.20, 0.440), vec2(0.560, 0.440), vec2(0.560, 0.600), vec2(0.530, 0.625), vec2(-0.20, 0.585)], &[], PN.cell(0.2, 0.2).bev(0.0, 0.0).off(0.010), CREAM) }
        if k.hi() { let l = poly(&[(-0.20, 0.440, 0.03), (0.560, 0.440, 0.03), (0.560, 0.585, 0.03), (0.500, 0.630, 0.02), (-0.20, 0.585, 0.03)], 2); k.panel(&side, Vec3::X, &l, &[], if d > 0 { PN.cell(0.045, 0.045) } else { PN.cell(0.4, 0.2) }.bev(0.010, 0.008).off(if d > 0 { 0.013 } else { 0.008 }), CREAM); let l = poly(&[(-0.600, 0.440, 0.03), (-0.270, 0.440, 0.03), (-0.270, 0.580, 0.03), (-0.420, 0.640, 0.04), (-0.600, 0.705, 0.03)], 2); k.panel(&side, Vec3::X, &l, &[], PN.cell(0.4, 0.3).bev(0.012, 0.008).off(0.009), PAINT); for z in [-0.645, -0.235, 0.61] { k.bolt(side(z, 0.43), Vec3::X, 0.010, ZINC) } }
        k.decal(lettering("12", 0.115, 1.45), &side, Vec3::X, if d > 0 { 0.0175 } else { 0.0125 }, |q| vec2(0.415 - sd * q.x, 0.527 + q.y), INK); if k.hi() { k.decal(lettering("SANDHOPPER", 0.040, 1.3), &side, Vec3::X, if d > 0 { 0.0175 } else { 0.0125 }, |q| vec2(0.045 - sd * q.x, 0.530 + q.y), INK); k.decal(ribbon(&[vec2(-0.20, 0.0), vec2(0.20, 0.0)], 0.012, 0.0), &side, Vec3::X, if d > 0 { 0.0175 } else { 0.0125 }, |q| vec2(0.045 - sd * q.x, 0.485 + q.y), CORAL) } });
    // floor and the firewall behind the seats
    k.b(vec3(0.0, 0.378, -0.02), vec3(1.16, 0.028, 1.32), 0.0, ZINC_D); if k.mid() { k.b(vec3(0.0, 0.392, -0.82), vec3(0.76, 0.026, 0.34), 0.0, ZINC_D); k.b(vec3(0.0, 0.44, -0.10), vec3(0.16, 0.13, 1.18), 0.03, PAINT_IN);
        k.br(vec3(0.0, 0.56, -0.95), vec3(0.72, 0.38, 0.02), 0.0, Quat::from_rotation_x(-0.45), DASH); if k.hi() { for i in 0..5 { for sx in [-0.35f32, 0.35] { k.b(vec3(sx, 0.396, -0.66 + i as f32 * 0.075), vec3(0.36, 0.010, 0.026), 0.0, SEAM) } } } }
    k.panel(&|x, y| vec3(x, y, 0.640), Vec3::Z, &poly(&[(-0.585, 0.372, 0.0), (0.585, 0.372, 0.0), (0.585, 0.780, 0.02), (0.500, 0.930, 0.03), (-0.500, 0.930, 0.03), (-0.585, 0.780, 0.02)], 2), &[], PN.cell(0.6, 0.6).bev(0.010, 0.024).back(), PAINT);
    // nose furniture: number, read from in front; strap latches
    if d >= 2 { return } if k.mid() { k.decal(lettering("12", 0.17, 1.45), &f, Vec3::Y, 0.009, |q| vec2(0.225 - q.x, -0.845 + q.y), CREAM) }
    if k.hi() { let l: Vec<Vec2> = poly(&[(-0.31, -1.02, 0.02), (-0.145, -1.02, 0.02), (-0.145, -0.80, 0.02), (-0.27, -0.80, 0.01), (-0.31, -0.84, 0.01)], 2); k.panel(&f, Vec3::Y, &l, &[], PN.cell(0.3, 0.3).bev(0.008, 0.012).off(0.010), INK); for i in 0..4 { let p = f(-0.227, -0.985 + i as f32 * 0.043); k.br(p + vec3(0.0, 0.016, 0.0), vec3(0.115, 0.012, 0.022), 0.0, Quat::from_rotation_x(-0.15), ZINC) }
        k.mir(|k| { let p = hood(hood_edge(-0.80) - 0.24, -0.80); k.b(p + vec3(0.010, 0.0, 0.0), vec3(0.022, 0.085, 0.036), 0.0, AMBER); let p = hood(hood_edge(-1.42) - 0.10, -1.42); k.b(p + vec3(0.010, 0.0, 0.0), vec3(0.022, 0.065, 0.034), 0.0, AMBER) }) }
}

/// The bonnet has flown off: only the flanks of the wedge stand, and one looks down on spare tank, battery and hoses.
fn bare_nose(k: &mut K, skin: &[Vec2], up: &dyn Fn(f32) -> Vec3) {
    let half = skin.len() / 2; let flank: Vec<Vec2> = skin[..half].iter().copied().chain(skin[..half].iter().rev().map(|q| vec2(1.02, q.y))).collect();
    k.both(|k, sd| k.panel(&|u, z| { let p = hood_u(u, z) + up(z) * vec3(sd, 1.0, 1.0); p }, Vec3::X, &flank, &[], PN.cell(0.2, 0.2).bev(0.010, 0.020).back(), PAINT));
    k.b(vec3(0.0, 0.50, -1.12), vec3(0.52, 0.03, 0.80), 0.0, SEAM); if !k.mid() { return }
    k.rod(vec3(-0.19, 0.64, -1.34), vec3(0.19, 0.64, -1.34), 0.095, 12, ZINC); k.rb(vec3(-0.12, 0.61, -1.03), vec3(0.20, 0.17, 0.25), 0.015, 1, INK); if !k.hi() { return }
    k.b(vec3(-0.12, 0.700, -1.03), vec3(0.205, 0.014, 0.045), 0.0, AMBER); k.c(vec3(0.08, 0.725, -1.34), 0.032, 0.032, 0.030, 9, 0.0, CORAL); k.pipe(&[vec3(-0.06, 0.70, -1.08), vec3(0.06, 0.80, -1.02), vec3(0.18, 0.74, -0.88), vec3(0.20, 0.62, -0.80)], 0.05, 0.012, 6, CORAL); k.pipe(&[vec3(0.17, 0.60, -1.30), vec3(0.24, 0.66, -1.10), vec3(0.16, 0.56, -0.90)], 0.05, 0.014, 6, SEAM);
}

// ---------------------------------------------------------------- tubes
fn frame(k: &mut K) {
    let d = k.dmg; let r = 0.0265; let sg = 9;
    // main hoop, roof rails running down into the pillars, cross tubes
    k.pipe(&[vec3(-0.600, 0.40, 0.685), vec3(-0.590, 1.16, 0.700), vec3(-0.505, 1.660, 0.640), vec3(0.505, 1.660, 0.640), vec3(0.590, 1.16, 0.700), vec3(0.600, 0.40, 0.685)], 0.13, r, sg, CAGE.wear(2));
    k.mir(|k| { k.pipe(&[vec3(0.505, 1.655, 0.640), vec3(0.495, 1.660, -0.150), vec3(0.505, 0.960, -0.705), vec3(0.515, 0.40, -0.715)], 0.14, r, sg, CAGE.wear(2));
        if k.mid() { k.rod(vec3(0.300, 0.40, 0.66), vec3(0.300, 0.44, 1.66), 0.022, 7, CAGE); k.rod(vec3(0.240, 0.46, -1.58), vec3(0.440, 0.375, -0.70), 0.020, 7, CAGE); k.rod(vec3(0.595, 0.95, 0.693), vec3(0.425, 1.05, 1.36), 0.018, 7, CAGE) }
        // elbow rail: bows outward past the seats, the passenger's outer hand holds it
        k.pipe(&[vec3(0.588, 1.175, 0.695), vec3(0.765, 1.085, 0.30), vec3(0.785, 1.085, -0.22), vec3(0.510, 0.985, -0.680)], 0.20, 0.022, 8, CAGE.wear(2)); if k.mid() { k.rod(vec3(0.775, 1.085, 0.12), vec3(0.784, 1.086, -0.20), 0.0275, 9, SEAM); k.rod(vec3(0.768, 1.075, 0.24), vec3(0.622, 0.680, 0.20), 0.016, 7, CAGE) } });
    // rear stays; from stage 2 on the left one has snapped at the hoop and sticks out
    k.both(|k, s| if d >= 2 && s < 0.0 { k.pipe(&[vec3(0.400, 0.60, 1.640), vec3(0.440, 1.12, 1.320), vec3(0.640, 1.42, 1.180)], 0.16, 0.022, 8, CAGE); k.rod(vec3(0.500, 1.630, 0.650), vec3(0.492, 1.540, 0.775), 0.022, 8, CAGE) } else { k.pipe(&[vec3(0.500, 1.630, 0.650), vec3(0.440, 1.20, 1.270), vec3(0.400, 0.60, 1.640)], 0.12, 0.022, 8, CAGE) });
    k.rod(vec3(-0.497, 1.655, -0.135), vec3(0.497, 1.655, -0.135), 0.022, 8, CAGE); if k.mid() { k.pipe(&[vec3(-0.596, 0.985, 0.696), vec3(-0.050, 0.985, 0.700), vec3(0.030, 1.165, 0.700), vec3(0.590, 1.165, 0.700)], 0.06, 0.022, 8, CAGE); k.rod(vec3(0.500, 1.600, 0.655), vec3(-0.560, 0.72, 0.700), 0.017, 7, CAGE); k.rod(vec3(-0.400, 0.60, 1.640), vec3(0.400, 0.60, 1.640), 0.022, 8, CAGE); k.rod(vec3(-0.436, 1.175, 1.290), vec3(0.436, 1.175, 1.290), 0.018, 7, CAGE);
        // spring towers
        for (a, y, z, lo) in [(0.36, 0.915, -1.20, 0.47), (0.42, 1.075, 1.00, 0.46)] { k.pipe(&[vec3(-a + 0.045, lo, z), vec3(-a, y, z), vec3(a, y, z), vec3(a - 0.045, lo, z)], 0.07, 0.022, 8, CAGE); k.mir(|k| k.b(vec3(a, y - 0.015, z), vec3(0.05, 0.075, 0.075), 0.010, INK)) } }
    // bumpers: a two-storey hoop in front carrying the lamps, a single one behind
    let bx = if d == 1 || d == 2 { 0.05 } else { 0.0 }; k.pipe(&[vec3(-0.30, 0.46, -1.52), vec3(-0.435, 0.53 - bx, -1.70 + bx * 1.5), vec3(0.435, 0.53, -1.70), vec3(0.30, 0.46, -1.52)], 0.08, 0.026, 9, INK.wear(3)); if k.lod == 2 { k.keep = true; k.rod(vec3(-0.27, 0.760 - bx, -1.695 + bx), vec3(0.27, 0.760, -1.695), 0.022, 3, INK); k.keep = false } if k.mid() { k.pipe(&[vec3(-0.30, 0.53, -1.69), vec3(-0.27, 0.760 - bx, -1.695 + bx), vec3(0.27, 0.760, -1.695), vec3(0.30, 0.53, -1.69)], 0.07, 0.019, 8, INK.wear(3)); k.mir(|k| k.pipe(&[vec3(0.262, 0.70, -1.690), vec3(0.345, 0.70, -1.655), vec3(0.345, 0.64, -1.640)], 0.03, 0.013, 6, INK)) }
    k.both(|k, s| { if (d == 1 || d == 2) && s < 0.0 { if k.hi() { k.pipe(&[vec3(0.345, 0.64, -1.64), vec3(0.37, 0.58, -1.68), vec3(0.34, 0.50, -1.70)], 0.03, 0.006, 5, CORAL) } return } k.lamp(vec3(0.350, 0.650, -1.660), 0.088, 0.115, INK, LENS); if k.hi() { k.b(vec3(0.350, 0.650, -1.688), vec3(0.150, 0.010, 0.010), 0.0, INK); k.b(vec3(0.350, 0.650, -1.688), vec3(0.010, 0.150, 0.010), 0.0, INK) } });
    k.pipe(&[vec3(-0.40, 0.52, 1.52), vec3(-0.50, 0.545, 1.715), vec3(0.50, 0.545, 1.715), vec3(0.40, 0.52, 1.52)], 0.07, 0.026, 9, INK.wear(3)); if k.mid() { k.mir(|k| k.rod(vec3(0.40, 0.60, 1.64), vec3(0.40, 0.54, 1.71), 0.018, 6, INK)); k.plate(t(-0.10, 0.552, 1.748) * ry(PI), 0.30, 0.100, "SH 12", CREAM, INK) }
    // tail lamps on stalks from the rear stays
    k.both(|k, s| if !(d == 2 && s > 0.0) { k.at(t(0.448, 0.780, 1.625) * ry(PI), |k| k.lamp(Vec3::ZERO, 0.054, 0.055, INK, TAIL)); if k.hi() { k.b(vec3(0.425, 0.775, 1.575), vec3(0.05, 0.035, 0.05), 0.0, INK); k.at(t(0.448, 0.690, 1.628) * ry(PI), |k| k.lamp(Vec3::ZERO, 0.032, 0.035, INK, INDIC)) } });
    // sun panel: laced canvas with a hem; torn back by the first hard knock
    let rag = d >= 1; let e = [0.462, -0.100, 0.590]; let o: Vec<Vec2> = if rag { vec![vec2(-e[0], 0.20), vec2(-0.31, 0.13), vec2(-0.20, 0.22), vec2(-0.02, 0.05), vec2(0.12, 0.10), vec2(0.22, -0.06), vec2(e[0], e[1]), vec2(e[0], e[2]), vec2(-e[0], e[2])] } else { poly(&[(-e[0], e[1], 0.03), (e[0], e[1], 0.03), (e[0], e[2] - 0.12, 0.01), (e[0] - 0.12, e[2], 0.01), (-e[0], e[2], 0.03)], 2) };
    k.panel(&canvas, Vec3::Y, &o, &[], if k.hi() { PN.cell(0.12, 0.12) } else { PN.cell(0.2, 0.2) }.bev(0.006, 0.014).back(), CANVAS.k(1.05)); if k.mid() { // ranging band across its trailing edge, number for the lookout
        for (a, b, p) in [(-e[0] + 0.012, 0.085, CORAL), (0.085, 0.262, s(Mat::Fabric, 0xF0E6CE)), (0.262, e[0] - 0.115, INK)] { let p = S { m: Mat::Fabric, f: 0, w: 0, ..p }; k.panel(&canvas, Vec3::Y, &[vec2(a, 0.455), vec2(b, 0.455), vec2(b, 0.560), vec2(a, 0.560)], &[], PN.cell(0.12, 0.3).bev(0.0, 0.003).off(0.0045), p) }
        if !rag { k.decal(lettering("12", 0.26, 1.5), &canvas, Vec3::Y, 0.0045, |q| vec2(q.x, 0.185 - q.y), INK) } }
    if k.hi() { for i in 0..5 { let z = e[1] + 0.07 + i as f32 * 0.13; if rag && i < 2 { continue } k.mir(|k| k.ring(vec3(0.485, 1.674, z), Quat::from_rotation_x(FRAC_PI_2) * Quat::from_rotation_z(0.0), 0.030, 0.0055, 8, ROPE)) } for i in 0..6 { let x = -0.35 + i as f32 * 0.14; k.ring(vec3(x, 1.672, 0.618), Quat::from_rotation_z(FRAC_PI_2), 0.030, 0.0055, 8, ROPE); if !rag { k.ring(vec3(x, 1.670, -0.118), Quat::from_rotation_z(FRAC_PI_2), 0.030, 0.0055, 8, ROPE) } } }
    // whip pole and pennant, far away too: the flag is what one sees of the buggy behind a dune
    if d < 2 { let b = vec3(-0.560, 1.02, 0.745); let p: Vec<Vec3> = (0..6).map(|i| { let q = i as f32 / 5.0; b + vec3(-0.03 * q, 1.62 * q, 0.13 * q * q) }).collect(); if k.mid() { k.c(b - Vec3::Y * 0.12, 0.020, 0.016, 0.16, 8, 0.0, INK); k.tube(&p, &[0.0085, 0.008, 0.007, 0.006, 0.005, 0.004], 5, CREAM) } else { k.keep = true; k.tube(&[p[0], p[5]], &[0.010], 3, CREAM) }
        let top = p[5]; k.keep = true; let fl = |u: f32, v: f32| top + vec3(0.025 * (u * 11.0).sin(), v * (1.0 - u / 0.36) - 0.075, u); let o: &[Vec2] = if k.lod == 2 { &[vec2(0.0, -0.075), vec2(0.34, 0.0), vec2(0.0, 0.075)] } else { &[vec2(0.0, -0.075), vec2(0.34, -0.075), vec2(0.34, 0.075), vec2(0.0, 0.075)] }; k.panel(&fl, Vec3::X, o, &[], if k.lod == 2 { PN.cell(1.0, 1.0) } else { PN.cell(0.06, 0.2) }.bev(0.0, 0.004).back(), S { m: Mat::Fabric, w: 0, ..CORAL }); k.keep = false }
}

// ---------------------------------------------------------------- crew
fn seats(k: &mut K) {
    // the driver's back is 10 cm shorter and the shoulder tube dips behind it: whoever follows sees the head and shoulders
    let d = k.dmg; for (i, x) in [-0.35f32, 0.35].into_iter().enumerate() { let e = if i == 0 { 0.10 } else { 0.0 }; let h = e * 0.5;
        if k.lod == 2 { k.blind(&[-Vec3::Y, Vec3::Z], |k| k.b(vec3(x, 0.50, 0.18), vec3(0.42, 0.14, 0.44), 0.0, TAN)); let q = Quat::from_rotation_x(0.20); k.blind(&[q * -Vec3::Y], |k| k.br(vec3(x, 0.85, 0.48) - q * Vec3::Y * h, vec3(0.47, 0.62 - e, 0.13), 0.0, q, INK)); k.patch(vec3(x, 0.85, 0.48) - q * vec3(0.0, h, 0.069), q * Vec3::X * -0.38, q * Vec3::Y * (0.55 - e), TAN); continue }
        // pressed shell with raised sides, two channelled pads, webbing over the shoulders
        k.b(vec3(x, 0.445, 0.19), vec3(0.34, 0.10, 0.40), 0.02, INK_D); let lean = 0.20 + if d == 2 && i == 1 { 0.10 } else { 0.0 };
        k.at(t(x, 0.505, 0.185) * rx(-FRAC_PI_2 + 0.10), |k| { k.pad(0.40, 0.46, 0.075, 0.035, 4, Mat4::IDENTITY, TAN); if k.mid() { k.mir(|k| k.rb(vec3(0.215, -0.01, 0.040), vec3(0.050, 0.44, 0.125), 0.022, 1, INK)) } });
        k.at(t(x, 0.565, 0.440) * rx(lean), |k| { k.rb(vec3(0.0, 0.28 - h, 0.030), vec3(0.47, 0.62 - e, 0.045), 0.022, 1, INK); k.pad(0.38, 0.54 - e, 0.075, 0.035, 4, t(0.0, 0.285 - h, 0.010) * ry(PI), TAN); k.mir(|k| k.rb(vec3(0.215, 0.24 - h, -0.030), vec3(0.048, 0.46 - e, 0.135), 0.022, 1, INK));
            if k.hi() { if i > 0 { k.rb(vec3(0.0, 0.575, -0.030), vec3(0.24, 0.10, 0.085), 0.030, 1, TAN) } k.mir(|k| { k.strap(&[vec3(0.078, 0.56 - e, 0.150), vec3(0.080, 0.635 - e, 0.085), vec3(0.085, 0.62 - e, -0.015), vec3(0.090, 0.48 - e, -0.085), vec3(0.120, 0.20, -0.105), vec3(0.165, 0.02, -0.085)], Vec3::X, 0.048, 0.005, CORAL); k.b(vec3(0.103, 0.36, -0.105), vec3(0.060, 0.045, 0.012), 0.0, ZINC) }); k.b(vec3(0.0, 0.10, -0.112), vec3(0.075, 0.055, 0.020), 0.0, CHROME) } });
    }
}
fn dash(k: &mut K) {
    if k.lod == 2 { return } let pr: Vec<Vec2> = [(-0.690, 0.965), (-0.505, 0.985), (-0.480, 0.965), (-0.485, 0.930), (-0.530, 0.820), (-0.690, 0.800)].iter().map(|q| vec2(q.0, q.1)).collect(); k.put(sweep(2, &pr, 30.0, |i| (vec3(-0.450 + 0.900 * i as f32, 0.0, 0.0), Vec3::Z, Vec3::Y)), DASH); if !k.hi() { return }
    let fx = |x: f32, y: f32| vec3(x, y, -0.484 - (0.935 - y) * 0.41); k.panel(&fx, Vec3::Z, &poly(&[(-0.43, 0.838, 0.01), (0.43, 0.838, 0.01), (0.43, 0.895, 0.01), (0.395, 0.928, 0.01), (-0.43, 0.928, 0.01)], 2), &[], PN.cell(0.9, 0.3).bev(0.004, 0.008).off(0.006), CREAM);
    for (x, r) in [(-0.41, 0.034), (-0.29, 0.034), (0.0, 0.026)] { k.at(t(x, 0.885, -0.500) * rx(FRAC_PI_2 - 0.39), |k| { k.lathe(Vec3::ZERO, &[(r * 1.15, -0.01), (r * 1.15, 0.012), (r * 0.98, 0.012), (r * 0.96, 0.005), (0.0, 0.005)], 14, INK); k.br(vec3(r * 0.2, 0.008, -r * 0.25), vec3(0.005, 0.003, r * 0.9), 0.0, Quat::from_rotation_y(-0.7), CORAL) }) } for i in 0..3 { k.at(t(0.08 + i as f32 * 0.055, 0.885, -0.500) * rx(FRAC_PI_2 - 0.39), |k| k.c(Vec3::ZERO, 0.011, 0.009, 0.026, 7, 0.0, if i == 0 { CORAL } else { ZINC })) }
    // passenger's inner grab bar, column, levers, pedals, compass on the cowl
    k.pipe(&[vec3(0.09, 0.90, -0.51), vec3(0.09, 0.955, -0.325), vec3(0.31, 0.955, -0.325), vec3(0.31, 0.90, -0.51)], 0.05, 0.0155, 8, AMBER.wear(3)); let s0 = BUGGY.steer.map_or(Vec3::ZERO, |s| s.0); k.rod(s0 + vec3(0.0, -0.012, -0.020), vec3(-0.35, 0.66, -0.86), 0.021, 8, DASH);
    k.rod(vec3(0.0, 0.49, -0.24), vec3(0.0, 0.76, -0.16), 0.010, 6, ZINC); k.ball(vec3(0.0, 0.775, -0.156), 0.027, 8, CORAL); k.lathe(vec3(0.0, 0.50, -0.24), &[(0.055, 0.0), (0.040, 0.03), (0.012, 0.055)], 9, SEAM); k.rod(vec3(0.045, 0.49, 0.05), vec3(0.045, 0.66, -0.10), 0.013, 6, INK);
    for x in [-0.36, -0.27, -0.18] { k.br(vec3(x, 0.485, -0.805), vec3(0.065, 0.080, 0.014), 0.0, Quat::from_rotation_x(-0.6), SEAM); k.rod(vec3(x, 0.50, -0.815), vec3(x, 0.64, -0.90), 0.008, 5, ZINC) } let q = vec3(0.0, 0.990, -0.565); k.c(q, 0.046, 0.042, 0.022, 14, 0.004, INK); k.lathe(q + Vec3::Y * 0.020, &[(0.040, 0.0), (0.030, 0.018), (0.0, 0.026)], 12, LENS);
}
fn steer(k: &mut K) {
    let r = BUGGY.steer.map_or(0.165, |s| s.2); k.ring(Vec3::ZERO, Quat::IDENTITY, r, 0.0145, 24, SEAM); if k.hi() { for a in [0.0f32, PI, -FRAC_PI_2] { let q = vec3(a.cos(), 0.0, -a.sin()); k.beam(q * 0.02 - Vec3::Y * 0.022, q * (r - 0.004), 0.030, 0.007, 0.0, ZINC) } k.c(vec3(0.0, -0.036, 0.0), 0.034, 0.030, 0.030, 12, 0.005, INK); k.c(vec3(0.0, -0.006, 0.0), 0.018, 0.016, 0.006, 10, 0.0, CORAL); k.ring(vec3(0.0, 0.0, -r), Quat::from_rotation_z(FRAC_PI_2), 0.0145, 0.004, 8, CREAM) } else { k.b(Vec3::ZERO, vec3(r * 2.0, 0.012, 0.03), 0.0, ZINC) }
}
fn glass(k: &mut K) { k.panel(&screen, -Vec3::Z, &SCREEN.map(|q| vec2(q.0, q.1)), &[], PN.cell(0.5, 0.4).bev(0.0, 0.0), GLASS) }
const SCREEN: [(f32, f32); 5] = [(-0.445, 1.000), (0.445, 1.000), (0.445, 1.225), (0.385, 1.285), (-0.445, 1.285)];

// ---------------------------------------------------------------- engine and stowage
fn engine(k: &mut K) {
    let d = k.dmg; let c = ZINC.k(0.92); if k.lod == 2 { // crankcase, two barrels with their covers, the fan ring round a dark mouth, the silencer: the engine still reads as one
        k.keep = true; k.blind(&[-Vec3::Y, -Vec3::Z], |k| k.b(vec3(0.0, 0.67, 1.13), vec3(0.32, 0.48, 0.60), 0.0, c)); k.mir(|k| { k.blind(&[-Vec3::X], |k| { k.b(vec3(0.25, 0.715, 1.13), vec3(0.20, 0.24, 0.24), 0.0, ZINC_D); k.b(vec3(0.385, 0.715, 1.13), vec3(0.08, 0.18, 0.22), 0.0, CORAL) }); k.b(vec3(0.20, 1.02, 0.95), vec3(0.17, 0.12, 0.17), 0.0, CREAM) }); k.blind(&[-Vec3::Z], |k| k.b(vec3(0.0, 0.655, 1.555), vec3(0.62, 0.13, 0.13), 0.0, ZINC));
        let e = super::super::tune::BUGGY.exhaust; k.rod(vec3(0.33, 0.68, 1.59), e - Vec3::Y * if d == 2 { 0.10 } else { 0.0 }, 0.036, 3, ZINC);
        k.at(t(0.0, 0.985, 1.375) * rx(FRAC_PI_2), |k| { for (p, c) in [(&[(0.150, -0.13), (0.195, -0.08), (0.185, 0.0), (0.135, 0.0)][..], INK), (&[(0.140, -0.02), (0.0, -0.02)], SEAM), (&[(0.055, -0.018), (0.0, 0.004)], CORAL)] { let m = lathe(&p.iter().map(|q| vec2(q.0, q.1)).collect::<Vec<_>>(), if p.len() > 2 { 8 } else { 6 }); k.put(m, c) } }); k.keep = false; return }
    k.b(vec3(0.0, 0.415, 1.15), vec3(0.60, 0.024, 0.98), 0.0, ZINC_D); // skid plate
    k.b(vec3(0.0, 0.700, 1.13), vec3(0.32, 0.30, 0.58), 0.035, c); k.c(vec3(0.0, 0.43, 1.13), 0.14, 0.17, 0.14, 12, 0.012, ZINC_D); k.rod(vec3(0.0, 0.66, 0.86), vec3(0.0, 0.60, 0.66), 0.115, 12, c);
    k.mir(|k| { // one fat finned barrel each side, rocker cover, plug lead
        k.rod(vec3(0.14, 0.715, 1.13), vec3(0.345, 0.715, 1.13), 0.088, 10, ZINC_D); let n = k.pick(6, 2, 1); for i in 0..n { let x = 0.175 + i as f32 * 0.165 / n as f32; k.at(t(x, 0.715, 1.13) * rz(-FRAC_PI_2), |k| k.c(Vec3::ZERO, 0.132, 0.132, if k.hi() { 0.012 } else { 0.03 }, 12, 0.0, c)) } k.rb(vec3(0.385, 0.715, 1.13), vec3(0.075, 0.175, 0.215), 0.030, 1, CORAL); if k.hi() { for z in [1.07, 1.19] { k.bolt(vec3(0.421, 0.715, z), Vec3::X, 0.013, CHROME) } k.pipe(&[vec3(0.36, 0.80, 1.06), vec3(0.36, 0.92, 1.03), vec3(0.17, 0.95, 1.12), vec3(0.10, 0.86, 1.20)], 0.06, 0.0075, 5, CORAL) }
        // cream mushroom air cleaner on its throat, header pipe
        k.pipe(&[vec3(0.24, 0.80, 1.04), vec3(0.24, 0.94, 0.98), vec3(0.20, 1.02, 0.95)], 0.05, 0.030, 8, c); k.lathe(vec3(0.20, 1.005, 0.95), &[(0.055, 0.0), (0.095, 0.012), (0.098, 0.060), (0.070, 0.082), (0.0, 0.088)], 14, CREAM); if k.hi() { k.lathe(vec3(0.20, 1.022, 0.95), &[(0.100, 0.0), (0.100, 0.026)], 14, SEAM); k.c(vec3(0.20, 1.088, 0.95), 0.014, 0.010, 0.018, 6, 0.0, CHROME) }
        k.pipe(&[vec3(0.29, 0.60, 1.18), vec3(0.29, 0.50, 1.26), vec3(0.25, 0.50, 1.50), vec3(0.22, 0.60, 1.555)], 0.07, 0.027, 8, RUST) });
    // fan in its snail housing: the thing the camera sees first
    k.at(t(0.0, 0.985, 1.375) * rx(FRAC_PI_2), |k| { let sg = 20; k.lathe(Vec3::ZERO, &[(0.150, -0.13), (0.185, -0.12), (0.192, -0.02), (0.180, 0.004), (0.160, 0.004), (0.155, -0.030)], sg, INK.wear(2)); k.lathe(Vec3::ZERO, &[(0.158, -0.055), (0.0, -0.055)], 14, SEAM); if k.hi() { let mut m = MeshData::new(); for i in 0..11 { let a = i as f32 / 11.0 * TAU; m.append(&cbox(vec3(0.106, 0.006, 0.042), 0.0, false, 0, 0.0).transform(ry(a) * t(0.098, -0.036, 0.0) * rx(0.62))); } k.put(m, ZINC); for r in [0.075, 0.125] { k.ring(Vec3::Y * 0.004, Quat::IDENTITY, r, 0.0040, 16, CHROME) } for i in 0..3 { let a = i as f32 / 3.0 * TAU + 0.5; k.rod(vec3(a.cos() * 0.03, 0.004, a.sin() * 0.03), vec3(a.cos() * 0.165, 0.004, a.sin() * 0.165), 0.0045, 4, CHROME) } } k.lathe(Vec3::Y * -0.045, &[(0.048, 0.0), (0.044, 0.034), (0.0, 0.050)], 12, CORAL) });
    k.b(vec3(0.0, 0.885, 1.29), vec3(0.24, 0.13, 0.13), 0.02, INK); if k.hi() { k.rod(vec3(0.0, 0.70, 1.42), vec3(0.0, 0.70, 1.445), 0.075, 14, ZINC_D); k.strap(&[vec3(0.066, 0.70, 1.436), vec3(0.046, 0.94, 1.436)], Vec3::Z, 0.016, 0.006, SEAM); k.strap(&[vec3(-0.066, 0.70, 1.436), vec3(-0.046, 0.94, 1.436)], Vec3::Z, 0.016, 0.006, SEAM) }
    // silencer lying across the back with a kicked-up tail pipe
    let e = super::super::tune::BUGGY.exhaust; k.rod(vec3(-0.30, 0.655, 1.555), vec3(0.30, 0.655, 1.555), 0.072, 13, ZINC); if k.hi() { for x in [-0.20, 0.20] { k.at(t(x, 0.655, 1.555) * rz(-FRAC_PI_2), |k| k.c(-Vec3::Y * 0.012, 0.0765, 0.0765, 0.024, 13, 0.0, INK)) } } let droop = if d == 2 { -0.10 } else { 0.0 }; k.pipe(&[vec3(0.26, 0.665, 1.56), vec3(0.34, 0.68, 1.60), vec3(e.x, e.y - 0.05 + droop, e.z - 0.065), vec3(e.x, e.y + droop, e.z)], 0.06, 0.034, 9, ZINC); if k.hi() { let a = vec3(e.x, e.y + droop, e.z); k.rod(a - vec3(0.0, 0.004, 0.006), a + vec3(0.0, 0.0015, 0.002), 0.027, 9, SEAM) }
}
fn luggage(k: &mut K) {
    let d = k.dmg;
    // left: drum tank with its cap to the outside; right: a water can roped to the stay
    k.mir(|k| k.b(vec3(0.475, 0.655, 0.818), vec3(0.230, 0.020, 0.200), 0.0, INK)); let c = vec3(-0.448, 0.666, 0.818);
    k.lathe(c, &[(0.080, 0.0), (0.097, 0.012), (0.097, 0.205), (0.080, 0.232), (0.0, 0.240)], 18, ZINC); if k.mid() { let q = c + vec3(-0.026, 0.224, 0.0); k.c(q, 0.036, 0.034, 0.028, 10, 0.0, ZINC_D); k.c(q + Vec3::Y * 0.024, 0.048, 0.044, 0.022, 14, 0.005, CORAL); if k.hi() { for y in [0.050, 0.165] { k.ring(c + Vec3::Y * y, Quat::IDENTITY, 0.0985, 0.0065, 18, INK) } } }
    if d < 2 { k.at(t(0.452, 0.666, 0.818), |k| { let o = poly(&[(-0.094, 0.0, 0.025), (0.094, 0.0, 0.025), (0.094, 0.315, 0.02), (0.044, 0.365, 0.02), (-0.094, 0.365, 0.025)], 2); k.ex(&o, 0.155, 0.018, ry(FRAC_PI_2), TEAL.wear(2)); if k.hi() { for s in [-1.0, 1.0] { let q = poly(&[(-0.056, 0.05, 0.02), (0.056, 0.05, 0.02), (0.056, 0.27, 0.02), (-0.056, 0.27, 0.02)], 1); k.ex(&q, 0.012, 0.004, t(s * 0.078, 0.0, 0.0) * ry(FRAC_PI_2), TEAL.k(1.12)) } k.pipe(&[vec3(0.0, 0.360, 0.074), vec3(0.0, 0.415, 0.062), vec3(0.0, 0.415, -0.018), vec3(0.0, 0.360, -0.028)], 0.03, 0.011, 7, TEAL); k.at(t(0.0, 0.338, -0.069) * rx(-0.78), |k| k.c(Vec3::ZERO, 0.028, 0.026, 0.035, 10, 0.0, CREAM));
        for y in [0.10, 0.235] { let r = |x: f32, z: f32, j: f32| vec3(x, y + j, z); k.pipe(&[r(-0.086, -0.103, 0.0), r(0.090, -0.103, 0.006), r(0.090, 0.103, -0.004), r(-0.086, 0.103, 0.006), r(-0.086, -0.103, 0.0)], 0.02, 0.0085, 6, ROPE) } } }) }
    if k.lod == 2 { k.blind(&[-Vec3::Y], |k| k.b(vec3(0.25, 1.262, 0.775), vec3(0.46, 0.135, 0.135), 0.0, s(Mat::Fabric, 0x9C7B56))) }
    // tool roll strapped over the shoulder tube, on the passenger's side: the driver shows from behind
    if k.mid() { let y = 1.262; let z = 0.775; let pts: Vec<Vec3> = (0..5).map(|i| vec3(0.03 + i as f32 * 0.11, y + 0.004 * (i as f32 * 2.1).sin(), z)).collect(); k.tube(&pts, &[0.070, 0.076, 0.071, 0.077, 0.069], 11, s(Mat::Fabric, 0x9C7B56)); if k.hi() { let q = Quat::from_rotation_z(FRAC_PI_2); for x in [0.12, 0.38] { k.ring(vec3(x, y, z), q, 0.076, 0.009, 13, CORAL); k.b(vec3(x, y + 0.02, z + 0.076), vec3(0.036, 0.040, 0.014), 0.0, ZINC); k.strap(&[vec3(x, y - 0.07, z - 0.01), vec3(x, y - 0.115, z - 0.06)], Vec3::X, 0.030, 0.005, CORAL) } for (x, s) in [(0.025, -1.0), (0.475, 1.0f32)] { k.rod(vec3(x, y, z), vec3(x + s * 0.004, y, z), 0.046, 10, s_dark()); for (dy, dz, l) in [(0.022, 0.0, 0.045), (-0.018, 0.020, 0.06), (-0.015, -0.022, 0.03)] { k.rod(vec3(x, y + dy, z + dz), vec3(x + s * l, y + dy, z + dz), 0.010, 6, if dy > 0.0 { AMBER } else { CHROME }) } } } }
    // shovel along the right rear stay
    if k.hi() && d < 2 { let (a, b) = (vec3(0.565, 1.225, 0.80), vec3(0.488, 0.96, 1.40)); let q = (b - a).normalize(); k.rod(a, b, 0.013, 7, TIMBER); for f in [0.16f32, 0.80] { k.ring(a.lerp(b, f) - Vec3::X * 0.012, Quat::from_rotation_arc(Vec3::Y, q), 0.032, 0.007, 9, CORAL) } let m = extrude(&poly(&[(-0.060, 0.0, 0.03), (0.060, 0.0, 0.03), (0.055, -0.17, 0.05), (0.0, -0.20, 0.03), (-0.055, -0.17, 0.05)], 2), 0.007, 0.0); k.put(m.rot(Quat::from_rotation_arc(-Vec3::Y, q)).at(b), ZINC.k(0.85)); k.br(a, vec3(0.022, 0.022, 0.10), 0.0, Quat::IDENTITY, TIMBER_D) }
}
fn s_dark() -> S { s(Mat::Fabric, 0x6E563D) }

// ---------------------------------------------------------------- running gear
/// Swing arm from its inner pivot (axis Z) along +X to the hub; `dy` = hub height over the pivot.
fn arm(k: &mut K, l: f32, dy: f32, half: f32, drive: bool, foot: Vec3) {
    let hub = vec3(l - 0.035, dy, 0.0); if k.lod == 2 { k.beam(Vec3::ZERO, hub, 0.16, 0.06, 0.0, INK); return }
    k.rod(vec3(0.0, 0.0, -half - 0.03), vec3(0.0, 0.0, half + 0.03), 0.026, 9, ZINC_D); for z in [-half, half] { k.rod(vec3(0.0, 0.0, z), hub - vec3(0.075, 0.0, -z.signum() * 0.030), 0.0225, 8, INK.wear(3)) } k.rod(vec3(l * 0.55, dy * 0.55, -half * 0.52), vec3(l * 0.55, dy * 0.55, half * 0.52), 0.016, 7, INK);
    let p: Vec<Vec2> = [(l * 0.36, half * 0.66), (l * 0.36, -half * 0.66), (l * 0.68, -half * 0.36), (l * 0.68, half * 0.36)].iter().map(|q| vec2(q.0, q.1)).collect(); k.ex(&p, 0.012, 0.0, t(0.0, dy * 0.5, 0.0) * rx(-FRAC_PI_2), INK); // gusset
    k.b(hub - vec3(0.055, 0.0, 0.0), vec3(0.060, 0.17, 0.095), 0.012, ZINC_D); k.rod(hub - vec3(0.05, 0.0, 0.0), hub + vec3(0.02, 0.0, 0.0), 0.050, 10, ZINC); k.b(foot - vec3(0.0, 0.010, 0.0), vec3(0.060, 0.050, 0.070), 0.0, INK);
    if drive { k.rod(vec3(-0.10, 0.045, 0.0), vec3(l - 0.10, dy + 0.045, 0.0), 0.017, 7, CHROME); for (a, r) in [(0.06, 0.044), (l - 0.17, 0.042)] { let n = k.pick(4, 1, 1); for i in 0..n { let x = a + i as f32 * 0.020; k.at(t(x, 0.045 + dy * x / l, 0.0) * rz(-FRAC_PI_2), |k| k.c(Vec3::ZERO, r - i as f32 * 0.005, r - 0.006 - i as f32 * 0.005, 0.020, 10, 0.0, SEAM)) } } }
    else if k.hi() { k.rod(vec3(-0.02, 0.075, -0.10), vec3(l - 0.095, dy + 0.055, -0.075), 0.010, 6, ZINC) } if k.hi() { k.pipe(&[vec3(0.02, 0.035, half), vec3(l * 0.5, dy + 0.055, half * 0.6), hub - vec3(0.05, -0.06, -0.03)], 0.10, 0.006, 5, CORAL) }
}
fn arm_f(k: &mut K) { arm(k, 0.55, -0.02, 0.145, false, vec3(0.30, 0.03, -0.08)) }
fn arm_r(k: &mut K) { arm(k, 0.53, -0.02, 0.170, true, vec3(0.27, 0.03, -0.14)) }
fn spring_f(k: &mut K) { k.coil(BUGGY.spring_len[0], 0.052, 0.0105, 6.0, CORAL) }
fn spring_r(k: &mut K) { k.coil(BUGGY.spring_len[1], 0.060, 0.0120, 6.5, CORAL) }
fn wheel_f(k: &mut K) { k.wheel(0.40, 0.22, 14, 0.205, CREAM, INK) }
fn wheel_r(k: &mut K) { k.wheel(0.46, 0.30, 14, 0.225, CREAM, INK) }
const LIT: S = s(Mat::Emissive, 0xFFE9BE).glow(95); const STOP: S = s(Mat::Emissive, 0xFF1808).glow(120);
fn lights(k: &mut K) { k.keep = true; k.mir(|k| disc(k, vec3(0.350, 0.650, -1.660), 0.088, LIT)) }
fn brake(k: &mut K) { k.keep = true; k.mir(|k| k.at(t(0.448, 0.780, 1.625) * ry(PI), |k| disc(k, Vec3::ZERO, 0.060, STOP))) }

// ---------------------------------------------------------------- damage
fn marks(k: &mut K) {
    let d = k.dmg; if k.hi() && d < 3 { let l: Vec<Vec2> = SCREEN.iter().chain(SCREEN.first()).map(|q| vec2(q.0, q.1)).collect(); k.decal(ribbon(&l, 0.026, 0.0), &screen, -Vec3::Z, 0.004, |q| q, SEAM); k.decal(ribbon(&l, 0.026, 0.0), &screen, Vec3::Z, 0.004, |q| q, SEAM); k.mir(|k| k.b(screen(0.470, 1.12), vec3(0.05, 0.04, 0.05), 0.0, ZINC)) }
    if d == 0 || d > 2 || k.lod > 1 { return } k.scrape(&side, Vec3::X, vec2(0.02, 0.655), 0.34, 0.030, 41); if d == 1 { k.scrape(&hood, Vec3::Y, vec2(-0.12, -1.35), 0.17, 0.15, 42); k.scrape(&hood, Vec3::Y, vec2(0.05, -1.08), 0.22, 0.07, 43) }
    k.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| { k.scrape(&side, Vec3::X, vec2(-0.36, 0.55), 0.24, 0.085, 44); k.scrape(&hood, Vec3::Y, vec2(0.48, -1.20), 0.05, 0.18, 45) });
    // screen: starred, then only teeth left in the rubber
    if d == 1 { let white = s(Mat::Plastic, 0xE4EEEE); let hub = vec2(-0.20, 1.14); for i in 0..8 { let a = i as f32 * 0.785 + hash2(i, 3, 2) * 0.4; let l = 0.07 + 0.08 * hash2(i, 4, 2); let e = |r: f32, j: f32| hub + vec2((a + j).cos(), (a + j).sin()) * r; k.decal(ribbon(&[e(0.01, 0.0), e(l * 0.5, 0.12), e(l, -0.05)], 0.005, 0.0), &screen, -Vec3::Z, 0.003, |q| q, white); k.decal(ribbon(&[e(0.01, 0.0), e(l * 0.5, 0.12), e(l, -0.05)], 0.005, 0.0), &screen, Vec3::Z, 0.003, |q| q, white) } }
    else { for (i, x) in [-0.38f32, -0.24, -0.05, 0.16, 0.36].into_iter().enumerate() { let h = 0.05 + 0.09 * hash2(i as i32, 5, 5); let mut m = MeshData::new(); for v in [vec2(x - 0.06, 1.0), vec2(x + 0.055, 1.0), vec2(x + 0.02, 1.0 + h)] { m.verts.push(Vertex::new(v.extend(0.0), Vec3::Z, v)) } m.idx = vec![0, 1, 2]; k.decal(m.clone(), &screen, -Vec3::Z, 0.0, |q| q, GLASS); k.decal(m, &screen, Vec3::Z, 0.0, |q| q, GLASS) } }
}
fn wreck(k: &mut K) {
    tub(k); frame(k); seats(k); dash(k); engine(k);
    // rims in the ash, arms splayed
    for (i, h) in BUGGY.hubs.iter().enumerate() { let (r, w) = if i < 2 { (0.21, 0.10) } else { (0.23, 0.14) }; let left = i % 2 == 0; let y = 0.36; let a = BUGGY.arms.get(i).copied().unwrap_or(*h); k.at(t(a.x, a.y, a.z) * ry(if left { PI } else { 0.0 }), |k| if i < 2 { arm_f(k) } else { arm_r(k) }); k.at(t(h.x, y, h.z) * ry(if left { PI } else { 0.0 } + 0.25 * (i as f32 - 1.5)) * rz(0.12), |k| { let rim: Vec<Vec2> = [(0.0, -0.4), (0.76, -0.55), (0.94, -0.98), (1.02, -1.0), (0.96, 0.0), (1.02, 1.0), (0.94, 0.98), (0.78, 0.40), (0.0, 0.62)].iter().map(|q| vec2(q.0 * r, q.1 * w)).collect(); k.put(lathe(&rim, k.pick(16, 9, 6)).rz(-FRAC_PI_2), IRON) }) }
    let m = std::mem::take(&mut k.m); let m = batter(m, DENT2, 0.022); let m = batter(m, &[dent([0.35, 1.70, 0.1], 0.90, [-0.10, -0.30, 0.06]), dent([0.0, 0.72, -1.45], 0.60, [0.10, -0.10, 0.12]), dent([0.0, 1.0, 1.3], 0.50, [0.0, -0.10, 0.0])], 0.0);
    k.m = m.transform(t(0.0, -0.15, 0.0) * rz(-0.035) * rx(0.012)).map(|v| if v.pos[1] < -0.02 { v.pos[1] = -0.02 });
}
