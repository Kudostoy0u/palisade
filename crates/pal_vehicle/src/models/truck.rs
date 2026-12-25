//! "Stevedore": flatbed harbour truck. Stub nose, wheelhouse cab whose screen leans FORWARD like a pilot boat's, shelf-topped mudguards with 45 degree ends,
//! timber baulk for a bumper, timber bed with drop sides, and a headboard rack that carries a ranging pole.
use super::kit::*;
use super::TRUCK;
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{FRAC_1_SQRT_2, FRAC_PI_2, PI};

/// Pressed card that lines the cab: smooth, because the weave of cloth is far too coarse a hand's breadth from the lens.
const LINING: S = s(Mat::Plastic, 0xB9AF9C);
const FAR: [f32; 3] = [26.0, 75.0, 700.0];
pub const PARTS: &[Part] = &[
    part("vehicle/truck/body", body, 3.0, FAR).ground(), part("vehicle/truck/body_worn1", body, 3.0, FAR).ground().dmg(1), part("vehicle/truck/body_worn2", body, 3.0, FAR).ground().dmg(2), part("vehicle/truck/wreck", wreck, 3.0, FAR).ground().dmg(3),
    part("vehicle/truck/glass", glass, 3.0, FAR), part("vehicle/truck/wheel_f", wheel_f, 1.4, FAR).road(Road::Tyre(0.48)), part("vehicle/truck/wheel_r", wheel_r, 1.4, FAR).road(Road::Tyre(0.48)), part("vehicle/truck/steer", steer, 0.9, [12.0, 30.0, 60.0]),
    part("vehicle/truck/door_l", door_l, 2.4, FAR).road(Road::Above(1.10)), part("vehicle/truck/door_r", door_r, 2.4, FAR).road(Road::Above(1.10)), part("vehicle/truck/door_l_worn", door_l, 2.4, FAR).road(Road::Above(1.10)).dmg(2), part("vehicle/truck/tailgate", tailgate, 2.4, FAR).road(Road::Above(0.92)), part("vehicle/truck/tailgate_worn", tailgate, 2.4, FAR).road(Road::Above(0.92)).dmg(2),
    part("vehicle/truck/lights", lights, 3.0, FAR), part("vehicle/truck/brake", brake, 3.0, FAR),
];

// ---------------------------------------------------------------- the metal as surfaces
/// Half width of the cab below and above the belt.
fn low_x(y: f32) -> f32 { spline(&[(0.55, 0.990), (0.80, 1.034), (1.08, 1.056), (1.36, 1.046)], y) }
fn up_x(y: f32) -> f32 { lerp(1.022, 0.935, (y - BELT) / (HEAD - BELT)) }
const BELT: f32 = 1.385; const HEAD: f32 = 2.215;
/// Screen plane: the top leans out over the bonnet; the middle stands a little proud.
fn screen_z(x: f32, y: f32) -> f32 { lerp(-1.700, -1.905, (y - BELT) / (HEAD - BELT)) - 0.045 * (1.0 - (x / 0.95).powi(2)) }
/// Bonnet skin: `a` runs across over the rounded shoulder and down the flank, metres from the centre line.
fn bonnet(a: f32, z: f32) -> Vec3 {
    let q = (z + 2.76) / 1.05; let w = lerp(0.665, 0.765, q); let top = lerp(1.335, 1.435, q.clamp(0.0, 1.0)) - 0.062 * (1.0 - (q / 0.10).clamp(0.0, 1.0)).powi(2); let r = 0.085; let (s, a) = (a.signum(), a.abs()); let flat = w - r; let arc = r * FRAC_PI_2;
    let c = |x: f32| 0.038 * (1.0 - (x / w).powi(2)); let dome = 0.026 * smoothstep(0.305, 0.245, a) * smoothstep(-2.60, -2.45, z);
    if a < flat { vec3(s * a, top + c(a) - c(flat) + dome, z) } else if a < flat + arc { let k = (a - flat) / r; vec3(s * (flat + r * k.sin()), top - r + r * k.cos(), z) } else { vec3(s * w, top - r - (a - flat - arc), z) }
}
const BONNET_X: [f32; 17] = [-0.83, -0.745, -0.69, -0.635, -0.58, -0.45, -0.305, -0.245, 0.0, 0.245, 0.305, 0.45, 0.58, 0.635, 0.69, 0.745, 0.83];
/// Nose face, leaning back as it rises.
fn nose(x: f32, y: f32) -> Vec3 { vec3(x, y, -2.845 + (y - 0.66) * 0.115 + 0.075 * (x / 0.67).powi(2)) }
/// Mudguard centre line in side view (z, y) for the front wheel, front foot to rear foot.
fn guard_path() -> Vec<Vec2> { poly(&[(-2.655, 0.66, 0.0), (-2.655, 0.93, 0.16), (-2.36, 1.225, 0.16), (-1.44, 1.225, 0.13), (-1.075, 0.86, 0.10), (-1.075, 0.62, 0.0)], 3) }
/// Rear arch in the bed side: centre and radius.
const ARCH: (f32, f32, f32) = (1.72, 0.615, 0.580);
fn side_x(y: f32) -> f32 { lerp(1.082, 1.100, (y - 0.80) / 0.60) }
/// The strip between y and y1, below the top of the rear arch: one piece in front of the wheel and one behind it.
fn beside(z0: f32, z1: f32, y: f32, y1: f32, n: usize) -> [Vec<Vec2>; 2] {
    let (zc, yc, r) = ARCH; let a = |y: f32| ((y - yc) / r).clamp(-1.0, 1.0).asin(); let arc = |s: f32| (0..=n).map(move |i| { let q = lerp(a(y), a(y1), i as f32 / n as f32); vec2(zc + s * r * q.cos(), yc + r * q.sin()) }); let mut f = vec![vec2(z0, y1), vec2(z0, y)]; f.extend(arc(-1.0)); let mut b = vec![vec2(z1, y), vec2(z1, y1)]; b.extend(arc(1.0).collect::<Vec<_>>().into_iter().rev()); [f, b]
}
/// Straight lower edge from z0 to z1 at height y with the rear arch cut out of it; closed over the top at y1.
fn arched(z0: f32, z1: f32, y: f32, y1: f32, n: usize) -> Vec<Vec2> {
    let (zc, yc, r) = ARCH; let d = (r * r - (y - yc).powi(2)).max(0.0).sqrt(); let mut o = vec![vec2(z0, y1), vec2(z0, y)]; if zc - d > z0 && zc + d < z1 { let a = ((y - yc) / r).asin(); for i in 0..=n { let q = lerp(PI - a, a, i as f32 / n as f32); o.push(vec2(zc + r * q.cos(), yc + r * q.sin())) } } o.push(vec2(z1, y)); o.push(vec2(z1, y1)); o
}

fn body(k: &mut K) {
    let d = k.dmg; front(k); cab(k); interior(k); bed(k); under(k); damage_marks(k);
    let m = std::mem::take(&mut k.m); k.m = batter(m, match d { 1 => DENT1, 2 => DENT2, _ => &[] }, if d == 2 { 0.012 } else { 0.0 });
}
const DENT1: &[Dent] = &[dent([-0.95, 1.05, -2.60], 0.62, [0.08, -0.05, 0.15]), dent([0.35, 1.40, -2.45], 0.50, [0.0, -0.085, 0.03]), dent([1.10, 1.15, 0.85], 0.65, [-0.10, 0.0, 0.0]), dent([-1.10, 1.2, 2.5], 0.50, [0.09, 0.02, -0.05]), dent([0.5, 2.3, -1.6], 0.55, [0.0, -0.07, 0.0])];
const DENT2: &[Dent] = &[dent([-0.95, 1.05, -2.60], 0.80, [0.16, -0.10, 0.26]), dent([0.30, 1.40, -2.50], 0.70, [0.0, -0.15, 0.12]), dent([1.10, 1.15, 0.85], 0.85, [-0.17, -0.03, 0.0]), dent([-1.10, 1.2, 2.5], 0.70, [0.18, 0.05, -0.12]), dent([0.5, 2.3, -1.6], 0.80, [0.04, -0.16, 0.05]), dent([1.0, 0.95, -2.5], 0.60, [-0.12, 0.0, 0.20]), dent([-0.98, 1.9, -0.45], 0.60, [0.12, 0.0, 0.0]), dent([0.2, 1.8, -0.2], 0.6, [0.0, -0.05, -0.10])];

// ---------------------------------------------------------------- nose, guards, bumper
fn front(k: &mut K) {
    let d = k.dmg; let hi = k.hi();
    // bonnet, one pressing wrapped over both shoulders
    let ask = if d >= 2 { 0.030 } else { 0.0 }; let bf = move |a: f32, z: f32| { let mut p = bonnet(a, z); p.z += 0.075 * (p.x / 0.67).powi(2) * smoothstep(-2.30, -2.76, z); let q = ((z + 1.74) / -1.0).clamp(0.0, 1.0); p + vec3(ask * q, ask * 2.6 * q, 0.0) };
    k.panel(&bf, Vec3::Y, &poly(&[(-0.875, -2.768, 0.03), (0.875, -2.768, 0.03), (0.965, -1.735, 0.02), (-0.965, -1.735, 0.02)], 3), &[], PN.cell(0.1, 0.25).xs(&BONNET_X).bev(0.012, 0.0), PAINT);
    k.panel(&|a, z| { let mut p = bonnet(a, z); p.z += 0.075 * (p.x / 0.67).powi(2) * smoothstep(-2.30, -2.70, z); p }, Vec3::Y, &[vec2(-0.86, -2.74), vec2(0.86, -2.74), vec2(1.10, -1.70), vec2(-1.10, -1.70)], &[], PN.cell(0.16, 0.5).bev(0.0, 0.0).off(-0.034), SEAM);
    // flanks under the bonnet, down behind the guards
    k.mir(|k| { k.panel(&|z, y| { let q = (z + 2.76) / 1.05; vec3(lerp(0.665, 0.765, q) - 0.004, y, z) }, Vec3::X, &[vec2(-2.72, 0.70), vec2(-2.50, 0.70), vec2(-2.36, 1.14), vec2(-1.71, 1.14), vec2(-1.71, 1.262), vec2(-2.72, 1.170)], &[], PN.cell(0.5, 0.3), PAINT);
        if k.hi() { for i in 0..5 { let z = -2.42 + i as f32 * 0.085; k.blind(&[-Vec3::X], |k| k.br(vec3(0.712 + i as f32 * 0.008, 1.268 + i as f32 * 0.008, z), vec3(0.022, 0.075, 0.032), 0.006, Quat::from_rotation_y(-0.35), INK)) } let p = bonnet(0.80, -2.52); k.b(p + vec3(0.012, -0.02, 0.0), vec3(0.035, 0.10, 0.045), 0.010, ZINC); let p = bonnet(0.86, -1.90); k.b(p + vec3(0.012, -0.015, 0.0), vec3(0.035, 0.10, 0.045), 0.010, ZINC); } });
    // nose face with the clipped intake
    let g = poly(&[(-0.44, 0.80, 0.03), (0.44, 0.80, 0.03), (0.44, 1.20, 0.03), (-0.34, 1.20, 0.02), (-0.44, 1.10, 0.02)], 3); // cut corner reads upper right from the front
    k.panel(&nose, -Vec3::Z, &poly(&[(-0.655, 0.68, 0.04), (0.655, 0.68, 0.04), (0.655, 1.272, 0.09), (-0.655, 1.272, 0.09)], 3), std::slice::from_ref(&g), PN.cell(if d > 0 { 0.22 } else { 0.30 }, 0.3).bev(0.012, 0.05), PAINT);
    if k.lod == 2 { k.keep = true;  k.blind(&[Vec3::Z], |k| k.br(vec3(0.0, 1.0, -2.80), vec3(0.90, 0.43, 0.03), 0.0, Quat::from_rotation_x(0.11), CREAM.k(0.72))); k.mir(|k| k.b(vec3(0.905, 1.03, -2.70), vec3(0.21, 0.21, 0.10), 0.0, LENS)); k.keep = false }
    if k.mid() { let nz = |y: f32| nose(0.0, y, ).z; k.b(vec3(0.0, 0.98, -2.70), vec3(1.0, 0.56, 0.05), 0.0, SEAM);
        // cream surround, then four fat bars, the lowest a ranging band
        let ring: Vec<Vec2> = poly(&[(-0.475, 0.765, 0.05), (0.475, 0.765, 0.05), (0.475, 1.235, 0.05), (-0.355, 1.235, 0.03), (-0.475, 1.115, 0.03)], 3); k.panel(&nose, -Vec3::Z, &ring, &[g], PN.cell(0.3, 0.3).bev(0.010, 0.02).off(0.014), CREAM);
        for i in 0..4 { let y = 0.865 + i as f32 * 0.093; if d == 2 && i == 2 { k.br(vec3(-0.12, y - 0.03, nz(y) + 0.01), vec3(0.62, 0.045, 0.045), 0.012, Quat::from_rotation_z(0.10), ZINC); continue } let x0 = if i == 3 { -0.385 } else { -0.435 }; k.rb(vec3((x0 + 0.435) * 0.5, y, nz(y) + 0.028), vec3(0.435 - x0, 0.046, 0.05), 0.014, 1, if d > 0 { ZINC } else { ZINC.k(1.1) }) }
    }
    // mudguards: a flat shelf with 45 degree ends, rolled outer edge
    let path = guard_path();
    k.both(|k, sd| { let gone = d == 2 && sd < 0.0; let n = path.len(); let sec: Vec<Vec2> = if k.hi() { vec![vec2(0.715, 0.0), vec2(1.055, 0.004), vec2(1.092, -0.004), vec2(1.113, -0.026), vec2(1.116, -0.070), vec2(1.100, -0.078), vec2(1.088, -0.036)] } else { vec![vec2(0.715, 0.0), vec2(1.10, 0.0), vec2(1.115, -0.06), vec2(1.07, -0.03)] }; let ribs: &[f32] = if d > 0 && k.hi() { &[0.80, 0.885, 0.97] } else { &[] }; // a dent needs something to bend
        let sec: Vec<Vec2> = { let mut o = vec![sec[0]]; o.extend(ribs.iter().map(|x| vec2(*x, 0.002))); o.extend(&sec[1..]); o }; // the liner closes it from below
        let nrm = |i: usize| { let a = path[i.saturating_sub(1)]; let b = path[(i + 1).min(n - 1)]; let e = (b - a).normalize_or_zero(); vec2(-e.y, e.x) }; // (z, y): outward = left of travel
        let step = if k.lod == 2 { 4 } else if k.lod == 1 { 2 } else { 1 }; let mut ids: Vec<usize> = (0..n).step_by(step).collect(); if ids.last() != Some(&(n - 1)) { ids.push(n - 1) } if gone { ids.retain(|i| *i > n / 3) }
        let m = skin(ids.len(), &sec, false, true, 38.0, |i| { let q = path[ids[i]]; let e = nrm(ids[i]); (vec3(0.0, q.y, q.x), Vec3::X, vec3(0.0, e.y, e.x)) }); let m = if k.hi() { m.map(|v| if v.pos[0] > 1.085 { v.wind = 120 }) } else { m }; k.put(m, PAINT);
        // dark liner, seen from below only, and inner wall
        if k.mid() { let xs = [0.50, 1.09]; let m = sheet(ids.len(), xs.len(), 50.0, |i, j| { let q = path[ids[i]] - nrm(ids[i]) * 0.034; vec3(xs[j], q.y, q.x) }); k.put(face(m, 50.0, |p| vec3(0.0, 0.6 - p.y, -1.78 - p.z)), SEAM); let mut w: Vec<Vec2> = ids.iter().map(|i| path[*i] - nrm(*i) * 0.02).collect(); if k.dmg < 3 { w.retain(|q| q.x < -1.55); } w.push(vec2(-1.60, 0.55)); w.push(vec2(-2.62, 0.55)); let zl: Vec<Vec2> = w.iter().map(|q| vec2(-q.x, q.y)).collect(); k.blind(&[-Vec3::X, Vec3::Y, -Vec3::Y], |k| k.ex(&zl, 0.03, 0.0, t(0.500, 0.0, 0.0) * ry(FRAC_PI_2), SEAM)); }
        if k.hi() { // rubber tread mat on the shelf and its bolts
            k.blind(&[-Vec3::Y], |k| for i in 0..6 { k.b(vec3(0.91, 1.229, -2.20 + i as f32 * 0.115), vec3(0.26, 0.012, 0.045), 0.004, SEAM) }); for z in [-2.30, -1.90, -1.50] { k.bolt(vec3(0.80, 1.227, z), Vec3::Y, 0.012, ZINC) } }
        // head lamp in its own bucket on the front slope
        if !gone { k.lamp(vec3(0.905, 1.030, -2.708), 0.122, 0.16, CREAM, LENS); if k.hi() { k.raw(vec3(0.905, 0.985, -2.60), vec3(0.17, 0.20, 0.10), INK); for a in [-0.045, 0.045] { k.b(vec3(0.905 + a, 1.030, -2.742), vec3(0.010, 0.226, 0.012), 0.003, INK) } }
            k.lamp(vec3(0.905, 0.805, -2.684), 0.055, 0.05, INK, INDIC); } else if k.hi() { k.pipe(&[vec3(0.90, 0.95, -2.40), vec3(0.93, 0.90, -2.55), vec3(0.90, 0.80, -2.60)], 0.03, 0.008, 5, CORAL); k.rod(vec3(0.72, 0.95, -2.50), vec3(1.0, 0.92, -2.48), 0.018, 6, IRON) } });
    // apron, and the bumper: a timber baulk strapped to the frame, rubber fenders either side
    if k.mid() { k.raw(vec3(0.0, 0.62, -2.70), vec3(1.90, 0.10, 0.24), INK) }
    let bz = -2.835; let tip = if d == 2 { Quat::from_rotation_z(0.045) } else { Quat::IDENTITY }; if k.lod == 2 { k.blind(&[Vec3::Z], |k| { let e = if d == 2 { 0.018 } else { 0.03 }; k.br(vec3(0.0, 0.575, bz - e), vec3(2.06, 0.20, 0.13 + e * 2.0), 0.0, tip, SEAM) }) } else { k.br(vec3(0.0, 0.575, bz), vec3(2.06, 0.20, 0.13), 0.028, tip, TIMBER.wear(2)) } if k.mid() { k.b(vec3(0.0, 0.445, bz + 0.03), vec3(1.86, 0.06, 0.10), 0.012, INK) }
    if k.mid() { k.mir(|k| { k.b(vec3(0.985, 0.575, bz), vec3(0.085, 0.225, 0.155), 0.012, INK); k.raw(vec3(0.36, 0.575, bz), vec3(0.07, 0.225, 0.150), INK); for y in [0.53, 0.62] { k.bolt(vec3(0.36, y, bz - 0.075), -Vec3::Z, 0.014, ZINC); k.bolt(vec3(0.985, y, bz - 0.078), -Vec3::Z, 0.014, ZINC) }
        k.at(t(0.67, 0.575, bz - 0.063) * rz(FRAC_PI_2), |k| { let sec: Vec<Vec2> = [(0.075, 0.0), (0.066, 0.050), (0.030, 0.078), (-0.030, 0.078), (-0.066, 0.050), (-0.075, 0.0)].iter().map(|q| vec2(q.0, q.1)).collect(); let m = sweep(2, &sec, 40.0, |i| (vec3(0.0, 0.21 - i as f32 * 0.42, 0.0), Vec3::X, -Vec3::Z)); k.put(m, SEAM) });
        k.open(|k| k.pipe(&[vec3(0.20, 0.44, -2.80), vec3(0.20, 0.44, -2.90), vec3(0.20, 0.36, -2.90), vec3(0.20, 0.36, -2.80)], 0.03, 0.0134, 6, CORAL)); }); k.plate(t(0.0, 0.575, bz - 0.072), 0.40, 0.13, "TS 07", CREAM, INK) }
    if hi { // bonnet furniture: two louvre banks, washer jets, a mascot-free lifting handle
        for sg in [-1.0, 1.0f32] { for i in 0..5 { let p = bonnet(sg * 0.40, -2.18 + i as f32 * 0.075); k.blind(&[-Vec3::Y], |k| k.br(p + vec3(0.0, 0.004, 0.0), vec3(0.20, 0.022, 0.036), 0.006, Quat::from_rotation_x(-0.32), PAINT)); k.patch(p + vec3(0.0, 0.003, 0.026), Vec3::X * 0.19, -Vec3::Z * 0.018, SEAM) } } let p = bonnet(0.0, -2.66); k.pipe(&[p + vec3(-0.09, 0.0, 0.0), p + vec3(-0.08, 0.035, 0.0), p + vec3(0.08, 0.035, 0.0), p + vec3(0.09, 0.0, 0.0)], 0.015, 0.009, 6, CHROME); }
}

// ---------------------------------------------------------------- cab
fn cab(k: &mut K) {
    let d = k.dmg; let up = |z: f32, y: f32| vec3(up_x(y), y, z); let low = |z: f32, y: f32| vec3(low_x(y), y, z);
    // scuttle: the ledge between bonnet and screen, and the cab's front shoulders
    k.panel(&|x, y| vec3(x, y, -1.722), -Vec3::Z, &poly(&[(-1.03, 1.10, 0.0), (1.03, 1.10, 0.0), (1.03, 1.392, 0.03), (-1.03, 1.392, 0.03)], 2), &[], PN.cell(0.4, 0.3), PAINT); if k.mid() { k.b(vec3(0.0, 1.452, -1.755), vec3(1.42, 0.028, 0.10), 0.010, INK) }
    k.mir(|k| {
        // front quarter ahead of the door, rear quarter behind it
        k.panel(&low, Vec3::X, &poly(&[(-1.722, 1.20, 0.0), (-1.600, 1.20, 0.0), (-1.600, 1.372, 0.0), (-1.722, 1.372, 0.02)], 2), &[], PN, PAINT);
        k.panel(&low, Vec3::X, &poly(&[(-0.492, 0.62, 0.02), (-0.385, 0.62, 0.02), (-0.385, 1.372, 0.03), (-0.492, 1.372, 0.0)], 2), &[], PN.cell(0.3, 0.2), PAINT);
        let waist = if k.lod == 2 { 1.360 } else { 1.400 }; k.panel(&up, Vec3::X, &poly(&[(-0.492, waist, 0.0), (-0.385, waist, 0.0), (-0.405, 2.235, 0.0), (-0.505, 2.235, 0.0)], 2), &[], PN.cell(0.3, 0.3), PAINT);
        // sill and the pillars, honest thick tubes
        if k.mid() { k.b(vec3(0.985, 0.635, -0.76), vec3(0.09, 0.07, 0.62), 0.016, INK) } let a = [vec3(0.975, 1.36, -1.690), vec3(0.900, 2.235, -1.905)]; let q = Quat::from_rotation_arc(Vec3::Y, (a[1] - a[0]).normalize()); k.open(|k| k.rbr((a[0] + a[1]) * 0.5, vec3(0.092, a[0].distance(a[1]) + 0.03, 0.085), 0.022, 1, q, PAINT.wear(2)));
        if k.mid() { let (x0, x1) = (0.985, 0.902); k.open(|k| { k.beam(vec3(x0, 1.37, -0.435), vec3(x1, 2.23, -0.450), 0.085, 0.075, 0.02, PAINT); k.beam(vec3(0.915, 2.232, -1.90), vec3(0.915, 2.232, -0.42), 0.075, 0.055, 0.016, PAINT) }) }
        // jambs behind the door gap
        k.panel(&|z, y| vec3(low_x(y) - 0.034, y, z), Vec3::X, &[vec2(-1.62, 1.22), vec2(-1.42, 1.22), vec2(-1.04, 0.84), vec2(-1.04, 0.63), vec2(-0.47, 0.63), vec2(-0.47, 0.70), vec2(-1.0, 0.70), vec2(-1.0, 0.86), vec2(-1.40, 1.27), vec2(-1.62, 1.27)], &[], PN.cell(0.6, 0.6).bev(0.0, 0.0), SEAM);
        if k.mid() { if d != 1 { mirror(k, d) } } else if d != 1 && d != 2 { far_mirror(k) }
    });
    if d == 1 { if k.mid() { mirror(k, d) } else { far_mirror(k) } } // a battered one has lost the left mirror
    // belt moulding, cream, round the whole wheelhouse
    if k.mid() { k.b(vec3(0.0, BELT, -0.378), vec3(2.03, 0.034, 0.030), 0.010, CREAM); k.mir(|k| k.beam(vec3(1.040, BELT + 0.001, -1.72), vec3(1.040, BELT + 0.001, -1.60), 0.026, 0.034, 0.008, CREAM)) }
    // screen surround and header
    let sc = |x: f32, y: f32| vec3(x, y, screen_z(x, y)); let hole = poly(&SCREEN, 3);
    k.panel(&sc, -Vec3::Z, &poly(&[(-0.955, 1.395, 0.0), (0.955, 1.395, 0.0), (0.885, 2.235, 0.0), (-0.885, 2.235, 0.0)], 2), std::slice::from_ref(&hole), PN.cell(0.32, 0.4).bev(0.010, 0.045), PAINT);
    if k.hi() { let l: Vec<Vec2> = hole.iter().chain(hole.first()).copied().collect(); k.decal(ribbon(&l, 0.034, 0.0), &sc, -Vec3::Z, 0.006, |q| q, SEAM); // gasket
        k.b(vec3(0.0, 2.185, -1.80), vec3(1.7, 0.09, 0.02), 0.0, DASH);
        for x in [-0.52, 0.18] { if d >= 2 && x > 0.0 { continue } let a = vec3(x, 1.440, -1.785); let q = |f: f32, y: f32| vec3(x + f, y, screen_z(x + f, y) - 0.022); k.c(vec3(x, 1.43, -1.775), 0.018, 0.014, 0.05, 8, 0.004, INK); k.pipe(&[a, q(0.10, 1.53), q(0.30, 1.60)], 0.02, 0.007, 5, INK); k.beam(q(0.05, 1.525), q(0.52, 1.645), 0.012, 0.022, 0.0, SEAM) } }
    // back wall with its window
    k.panel(&|x, y| vec3(x, y, -0.392), Vec3::Z, &poly(&[(-1.02, 0.66, 0.0), (1.02, 0.66, 0.0), (1.02, 1.372, 0.0), (0.925, 2.235, 0.0), (-0.925, 2.235, 0.0), (-1.02, 1.372, 0.0)], 2), &[poly(&BACKLIGHT, k.pick(3, 2, 1))], PN.cell(if d > 0 { 0.5 } else { 0.7 }, 0.5).bev(0.008, 0.04), PAINT);
    if k.mid() { k.raw(vec3(-0.030, 1.8475, -0.414), vec3(0.030, 0.655, 0.030), SEAM) } if k.hi() { let l = poly(&BACKLIGHT, 3); let l: Vec<Vec2> = l.iter().chain(l.first()).copied().collect(); k.decal(ribbon(&l, 0.034, 0.0), &|x, y| vec3(x, y, -0.392), Vec3::Z, 0.006, |q| q, SEAM) }
    k.panel(&|x, y| vec3(x, y, -0.445), -Vec3::Z, &[vec2(-0.96, 0.8), vec2(0.96, 0.8), vec2(0.88, 2.22), vec2(-0.88, 2.22)], &[poly(&BACKLIGHT, 2)], PN.cell(0.5, 0.5).bev(0.0, 0.03), LINING.k(0.76));
    roof(k);
}
const SCREEN: [(f32, f32, f32); 4] = [(-0.865, 1.470, 0.07), (0.865, 1.470, 0.07), (0.815, 2.150, 0.07), (-0.815, 2.150, 0.07)];
/// The rear window slides, and stands open behind the driver: the pane covers the other half only.
const PANE: [(f32, f32, f32); 5] = [(-0.03, 1.52, 0.0), (0.70, 1.52, 0.06), (0.70, 2.035, 0.03), (0.56, 2.175, 0.03), (-0.03, 2.175, 0.0)];
const BACKLIGHT: [(f32, f32, f32); 5] = [(-0.70, 1.52, 0.06), (0.70, 1.52, 0.06), (0.70, 2.035, 0.03), (0.56, 2.175, 0.03), (-0.70, 2.175, 0.06)];
fn far_mirror(k: &mut K) { k.keep = true; k.blind(&[Vec3::X, -Vec3::X, Vec3::Y, -Vec3::Y], |k| k.b(vec3(1.175, 1.71, -1.765), vec3(0.135, 0.27, 0.045), 0.0, INK)); k.keep = false }
fn mirror(k: &mut K, d: u8) { if d == 2 { return } let p = vec3(1.030, 1.47, -1.66); k.keep = k.lod == 1; k.open(|k| k.pipe(&[p, vec3(1.17, 1.52, -1.74), vec3(1.17, 1.90, -1.78), vec3(0.96, 1.98, -1.84)], 0.03, 0.011, 6, INK)); k.keep = false; k.rb(vec3(1.175, 1.71, -1.765), vec3(0.135, 0.27, 0.045), 0.016, 1, INK); if k.hi() { k.patch(vec3(1.175, 1.71, -1.7405), Vec3::X * 0.112, Vec3::Y * 0.245, CHROME) } }
/// Roof pressing: three long swages, drip rail, brow over the screen, vent and lamps.
fn roof_y(x: f32, z: f32) -> f32 { let c = 0.050 * (1.0 - (x / 1.0).powi(2)) + 0.012 * (1.0 - ((z + 1.19) / 0.85).powi(2)).max(0.0); let e = smoothstep(-0.52, -0.62, z) * smoothstep(-1.92, -1.80, z); let w = |c0: f32| smoothstep(0.081, 0.034, (x - c0).abs()); 2.300 + c + 0.030 * e * (w(-0.52) + w(0.0) + w(0.52)) }
fn roof(k: &mut K) {
    let d = k.dmg; if k.lod == 2 { let q = d == 2; k.b(vec3(0.0, if q { 2.275 } else { 2.290 }, -1.20), vec3(1.96, 0.085, 1.67), 0.0, CREAM); k.blind(&[Vec3::Z, -Vec3::Y], |k| k.b(if q { vec3(0.0, 2.19, -2.075) } else { vec3(0.0, 2.215, -2.09) }, vec3(1.76, 0.03, 0.17), 0.0, INK)); if d < 2 { k.keep = true; k.lathe(vec3(-0.60, 2.33, -0.62), &[(0.065, 0.0), (0.0, 0.10)], 4, INDIC); k.keep = false } if q { k.patch(vec3(0.26, 2.385, -0.92), Vec3::X * 0.44, -Vec3::Z * 0.42, CREAM) } return } let out = poly(&[(-0.985, -2.035, 0.13), (0.985, -2.035, 0.13), (0.965, -0.360, 0.11), (-0.965, -0.360, 0.11)], k.pick(4, 2, 1)); let f = |x: f32, z: f32| vec3(x, roof_y(x, z), z);
    k.panel(&f, Vec3::Y, &out, &[], PN.xs(&[-0.60, -0.555, -0.485, -0.44, -0.08, -0.035, 0.035, 0.08, 0.44, 0.485, 0.555, 0.60, 0.80, -0.80]).ys(&[-1.92, -1.80, -1.20, -0.62, -0.52]).bev(0.025, 0.0), CREAM);
    // drip rail
    let l: Vec<Vec2> = out.iter().chain(out.first()).copied().collect(); let n = l.len(); let sec: Vec<Vec2> = if k.hi() { vec![vec2(-0.05, -0.036), vec2(0.024, -0.036), vec2(0.024, -0.005), vec2(0.014, 0.003), vec2(-0.03, 0.003)] } else { vec![vec2(-0.05, -0.036), vec2(0.022, -0.036), vec2(0.022, 0.0), vec2(-0.03, 0.0)] };
    if k.mid() { let m = skin(n, &sec, false, false, 40.0, |i| { let a = l[if i == 0 { n - 2 } else { i - 1 }]; let b = l[if i + 1 == n { 1 } else { i + 1 }]; let e = (b - a).normalize_or_zero(); (vec3(l[i].x, roof_y(l[i].x, l[i].y) - 0.028, l[i].y), vec3(e.y, 0.0, -e.x), Vec3::Y) }); k.put(m, INK) }
    k.panel(&|x, z| vec3(x, 2.245, z), -Vec3::Y, &[vec2(-0.93, -1.95), vec2(0.93, -1.95), vec2(0.91, -0.42), vec2(-0.91, -0.42)], &[], PN.cell(0.6, 0.6).bev(0.0, 0.0), LINING); 
    // brow
    k.panel(&|x, z| vec3(x, 2.262 - (z + 2.02) * -0.42 - 0.03 * (x / 0.9).powi(2), z), Vec3::Y, &poly(&[(-0.86, -2.175, 0.07), (0.86, -2.175, 0.07), (0.90, -2.03, 0.0), (-0.90, -2.03, 0.0)], 3), &[], PN.cell(0.3, 0.2).bev(0.008, 0.018).back(), INK);
    // hatch, amber beacon on the left, two marker lamps
    let y = roof_y(0.26, -1.0); k.rb(vec3(0.26, y + 0.026, -0.92), vec3(0.44, 0.045, 0.42), 0.018, 1, CREAM); if k.hi() { k.b(vec3(0.26, y + 0.004, -0.92), vec3(0.47, 0.02, 0.45), 0.0, SEAM); k.b(vec3(0.26, y + 0.055, -0.735), vec3(0.12, 0.02, 0.03), 0.006, ZINC); for x in [0.13, 0.39] { k.b(vec3(x, y + 0.03, -1.135), vec3(0.06, 0.03, 0.03), 0.006, ZINC) } }
    let q = vec3(-0.60, roof_y(-0.60, -0.62), -0.62); k.c(q - Vec3::Y * 0.01, 0.075, 0.070, 0.035, 14, 0.006, INK); if d < 2 { k.lathe(q + Vec3::Y * 0.022, &[(0.058, 0.0), (0.058, 0.034), (0.050, 0.054), (0.034, 0.067), (0.0, 0.072)], 20, INDIC) }
    if k.hi() { for x in [-0.72, 0.72] { let q = vec3(x, roof_y(x, -1.93), -1.94); k.rb(q + Vec3::Y * 0.012, vec3(0.10, 0.034, 0.055), 0.014, 1, INDIC) } let q = vec3(-0.80, roof_y(-0.80, -1.55) - 0.005, -1.55); if d < 2 { k.c(q, 0.022, 0.014, 0.03, 8, 0.004, SEAM); k.rod(q, q + vec3(-0.02, 0.42, 0.22), 0.0045, 5, INK); k.ball(q + vec3(-0.02, 0.42, 0.22), 0.011, 6, CORAL) } }
}
fn glass(k: &mut K) { let sc = |x: f32, y: f32| vec3(x, y, screen_z(x, y) + 0.022); let big = |p: &[(f32, f32, f32)]| { let c = p.iter().fold(Vec2::ZERO, |a, q| a + vec2(q.0, q.1)) / p.len() as f32; poly(&p.iter().map(|q| { let v = vec2(q.0, q.1); let v = v + (v - c).signum() * 0.012; (v.x, v.y, q.2) }).collect::<Vec<_>>(), 3) };
    let o = PN.cell(0.45, 0.8).bev(0.0, 0.0); k.panel(&sc, -Vec3::Z, &big(&SCREEN), &[], o, GLASS); k.panel(&|x, y| vec3(x, y, -0.418), Vec3::Z, &big(&PANE), &[], o, GLASS); }

fn door_r(k: &mut K) { let h = TRUCK.doors.map_or(Vec3::ZERO, |d| d.0[1]); k.at(t(-h.x, -h.y, -h.z), |k| door(k, 1.0)) }
fn door_l(k: &mut K) { let h = TRUCK.doors.map_or(Vec3::ZERO, |d| d.0[1]); k.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)) * t(-h.x, -h.y, -h.z), |k| door(k, -1.0)) }
/// Right-hand door in model space (`sd` -1 while it is being mirrored: lettering must not turn round).
fn door(k: &mut K, sd: f32) {
    let low = |z: f32, y: f32| vec3(low_x(y), y, z); let up = |z: f32, y: f32| vec3(up_x(y), y, z);
    let skin = poly(&[(-1.590, 1.284, 0.03), (-1.408, 1.284, 0.05), (-1.028, 0.880, 0.06), (-1.028, 0.665, 0.03), (-0.502, 0.665, 0.04), (-0.502, 1.372, 0.0), (-1.590, 1.372, 0.0)], 3); k.panel(&low, Vec3::X, &skin, &[], PN.cell(if k.dmg > 0 { 0.20 } else { 0.6 }, 0.12).bev(0.011, 0.028), PAINT);
    // inner card
    k.panel(&|z, y| vec3(low_x(y) - 0.075, y, z), -Vec3::X, &poly(&[(-1.58, 1.30, 0.0), (-1.40, 1.30, 0.0), (-1.03, 0.90, 0.0), (-1.03, 0.80, 0.0), (-0.51, 0.80, 0.0), (-0.51, 1.395, 0.0), (-1.58, 1.395, 0.0)], 1), &[], PN.cell(0.3, 0.3).bev(0.006, 0.05), s(Mat::Leather, 0x8B6E58));
    if k.mid() { k.beam(vec3(1.012, BELT, -1.592), vec3(1.012, BELT, -0.50), 0.085, 0.034, 0.010, CREAM.wear(2)) }
    // window frame; the pane is wound down, its top edge just shows
    let win = poly(&[(-1.530, 1.415, 0.02), (-0.560, 1.415, 0.02), (-0.572, 2.020, 0.03), (-0.675, 2.130, 0.03), (-1.692, 2.130, 0.05)], 3);
    let waist = if k.lod == 2 { 1.360 } else { 1.400 }; k.panel(&up, Vec3::X, &poly(&[(-1.592, waist, 0.0), (-0.502, waist, 0.0), (-0.515, 2.195, 0.02), (-1.770, 2.195, 0.02)], 2), std::slice::from_ref(&win), PN.cell(if k.dmg > 0 { 0.32 } else { 0.9 }, 0.5).bev(0.009, 0.05), PAINT); if k.hi() { let l: Vec<Vec2> = win.iter().chain(win.first()).copied().collect(); k.decal(ribbon(&l, 0.022, 0.0), &up, Vec3::X, 0.004, |q| q, SEAM) } if k.mid() { k.panel(&|z, y| up(z, y) - Vec3::X * 0.052, -Vec3::X, &[vec2(-1.592, 1.40), vec2(-0.502, 1.40), vec2(-0.515, 2.195), vec2(-1.77, 2.195)], &[win], if k.hi() { PN.cell(0.5, 0.6) } else { PN.cell(2.0, 2.0) }.bev(0.0, 0.01), DASH); }
    if k.hi() { k.beam(vec3(0.985, 1.425, -1.51), vec3(0.985, 1.425, -0.57), 0.007, 0.035, 0.0, s(Mat::Plastic, 0x9CC3C6));
        // handle in its dish, hinges, lettering, checked grab strap and winder inside
        let h = low(-0.62, 1.20); k.b(h - vec3(0.004, 0.0, 0.0), vec3(0.012, 0.075, 0.175), 0.004, SEAM); k.rb(h + vec3(0.024, 0.006, 0.0), vec3(0.024, 0.030, 0.155), 0.010, 1, CHROME); for z in [-0.685, -0.555] { k.b(vec3(h.x + 0.010, h.y + 0.006, z), vec3(0.03, 0.026, 0.02), 0.004, CHROME) } for y in [1.325, 1.185] { let z = if y > 1.3 { -1.585 } else { -1.32 }; let p = low(z, y); k.b(p + vec3(0.012, 0.0, 0.0), vec3(0.026, 0.05, 0.075), 0.007, INK) }
        k.b(vec3(0.955, 1.17, -0.80), vec3(0.035, 0.05, 0.28), 0.014, DASH); k.at(t(0.962, 1.08, -1.12) * rz(FRAC_PI_2), |k| { k.c(Vec3::ZERO, 0.022, 0.018, 0.03, 9, 0.004, DASH); k.b(vec3(0.0, 0.03, 0.05), vec3(0.016, 0.012, 0.11), 0.004, CHROME); k.ball(vec3(0.0, 0.045, 0.10), 0.014, 7, DASH) }); }
    k.decal(lettering("07", 0.235, 1.30), &low, Vec3::X, 0.0035, |q| vec2(-0.80 - sd * q.x, 1.055 + q.y), CREAM); if k.hi() { k.decal(lettering("LANTERN QUAY", 0.036, 1.25), &low, Vec3::X, 0.0035, |q| vec2(-0.755 - sd * q.x, 0.870 + q.y), CREAM) }
    k.decal(ribbon(&[vec2(-0.24, 0.0), vec2(0.24, 0.0)], 0.010, 0.0), &low, Vec3::X, 0.0035, |q| vec2(-0.80 - sd * q.x, 0.910 + q.y), CREAM);
    if k.dmg > 0 { k.scrape(&low, Vec3::X, vec2(-1.02, 1.20), 0.42, 0.080, 3); k.scrape(&low, Vec3::X, vec2(-0.74, 0.77), 0.21, 0.070, 5); let m = std::mem::take(&mut k.m); let sg = sd; k.m = batter(m, &[dent([0.0, -0.1, 0.55], 0.55, [-0.09 * sg, 0.0, 0.0]), dent([0.0, 0.9, 0.5], 0.5, [-0.05 * sg, -0.03, 0.0])], 0.008) }
}

// ---------------------------------------------------------------- interior
fn interior(k: &mut K) {
    let d = k.dmg; if k.lod == 2 { k.blind(&[-Vec3::Y, Vec3::Z], |k| { k.b(vec3(0.0, 1.05, -1.0), vec3(1.7, 0.45, 1.15), 0.0, DASH); k.mir(|k| k.b(vec3(0.47, 1.39, -0.60), vec3(0.5, 0.52, 0.14), 0.0, TAN)) }); return } let floor = s(Mat::Rubber, 0x4A4D58);
    k.b(vec3(0.0, 0.765, -1.09), vec3(1.17, 0.05, 1.28), 0.0, floor); k.b(vec3(0.0, 0.765, -0.72), vec3(1.98, 0.05, 0.58), 0.0, floor); k.mir(|k| { k.b(vec3(0.590, 1.02, -1.40), vec3(0.025, 0.50, 0.64), 0.0, DASH); k.b(vec3(0.80, 1.245, -1.45), vec3(0.42, 0.025, 0.50), 0.0, DASH); k.br(vec3(0.80, 1.05, -1.11), vec3(0.42, 0.025, 0.52), 0.0, Quat::from_rotation_x(0.82), DASH) }); k.br(vec3(0.0, 0.95, -1.70), vec3(1.18, 0.55, 0.04), 0.0, Quat::from_rotation_x(-0.18), DASH);
    // dashboard: deep shelf, cream facia, gauges behind the wheel, open tray in front of the passenger
    let pr: Vec<Vec2> = [(-1.735, 1.44), (-1.50, 1.445), (-1.455, 1.425), (-1.445, 1.385), (-1.475, 1.25), (-1.52, 1.20), (-1.735, 1.18)].iter().map(|q| vec2(q.0, q.1)).collect(); let m = sweep(2, &pr, 32.0, |i| (vec3(-0.97 + 1.94 * i as f32, 0.0, 0.0), Vec3::Z, Vec3::Y)); k.put(m, DASH);
    if k.hi() { let fx = |x: f32, y: f32| vec3(x, y, -1.448 - (1.385 - y) * 0.222); k.panel(&fx, Vec3::Z, &poly(&[(-0.74, 1.262, 0.02), (-0.20, 1.262, 0.02), (-0.20, 1.342, 0.02), (-0.235, 1.377, 0.01), (-0.74, 1.377, 0.02)], 2), &[], PN.cell(0.6, 0.3).bev(0.004, 0.01).off(0.008), CREAM); k.panel(&fx, Vec3::Z, &poly(&[(0.20, 1.262, 0.02), (0.78, 1.262, 0.02), (0.78, 1.377, 0.02), (0.20, 1.377, 0.02)], 2), &[], PN.cell(0.6, 0.3).bev(0.004, 0.01).off(0.008), PAINT);
        for (x, r) in [(-0.58, 0.046), (-0.465, 0.034), (-0.355, 0.046)] { k.at(t(x, 1.322, -1.452) * rx(FRAC_PI_2 - 0.22), |k| { k.lathe(Vec3::ZERO, &[(r * 1.12, 0.0), (r * 1.08, 0.012), (r * 0.96, 0.006)], 14, CHROME); k.lathe(Vec3::ZERO, &[(r * 0.98, 0.006), (0.0, 0.006)], 14, INK_D); let q = Quat::from_rotation_y(-0.7); k.patch(vec3(r * 0.2, 0.0085, -r * 0.25), q * Vec3::X * 0.005, q * -Vec3::Z * r * 0.9, CORAL) }) } for i in 0..4 { let x = -0.12 + i as f32 * 0.08; k.at(t(x, 1.325, -1.455) * rx(FRAC_PI_2 - 0.22), |k| k.cap(Vec3::ZERO, 0.014, 0.011, 0.028, 8, if i == 1 { CORAL } else { ZINC })) }
        k.b(vec3(0.49, 1.375, -1.437), vec3(0.14, 0.018, 0.022), 0.005, CHROME); // pull
        // things that live on the dash: tide tables on a clip, a flask lying in the corner
        k.br(vec3(0.42, 1.452, -1.60), vec3(0.23, 0.010, 0.17), 0.003, Quat::from_rotation_y(0.3), TIMBER_D); k.br(vec3(0.42, 1.459, -1.60), vec3(0.19, 0.006, 0.14), 0.0, Quat::from_rotation_y(0.3), s(Mat::Plastic, 0xEFE6CF)); k.rod(vec3(0.68, 1.482, -1.66), vec3(0.88, 1.482, -1.56), 0.036, 12, TEAL); k.rod(vec3(0.88, 1.482, -1.56), vec3(0.94, 1.482, -1.53), 0.030, 12, CREAM);
        // column, pedals, levers, tunnel
        k.rod(vec3(-0.47, 1.545, -1.430), vec3(-0.47, 1.18, -1.69), 0.030, 9, DASH); k.b(vec3(-0.47, 1.455, -1.49), vec3(0.11, 0.09, 0.13), 0.025, DASH); k.pipe(&[vec3(-0.51, 1.49, -1.46), vec3(-0.64, 1.51, -1.46)], 0.0, 0.007, 5, SEAM); for (x, y) in [(-0.54, 0.90), (-0.43, 0.90), (-0.32, 0.875)] { k.br(vec3(x, y, -1.605), vec3(0.075, 0.085, 0.018), 0.006, Quat::from_rotation_x(-0.55), SEAM); k.rod(vec3(x, y + 0.02, -1.62), vec3(x, y + 0.20, -1.70), 0.009, 5, ZINC) }
        k.rod(vec3(0.0, 0.85, -1.28), vec3(-0.06, 1.24, -1.18), 0.011, 6, ZINC); k.ball(vec3(-0.06, 1.255, -1.176), 0.030, 9, CORAL); k.lathe(vec3(0.0, 0.84, -1.28), &[(0.075, 0.0), (0.055, 0.03), (0.030, 0.055), (0.012, 0.08)], 10, SEAM); k.rod(vec3(0.05, 0.87, -0.95), vec3(0.05, 1.10, -1.13), 0.014, 6, INK); k.b(vec3(0.0, 0.80, -1.10), vec3(0.20, 0.07, 1.20), 0.02, floor); }
    // two seats, channelled hide on cream frames
    for (i, x) in [-0.47f32, 0.47].into_iter().enumerate() { let slump = if d == 2 && i == 1 { 0.12 } else { 0.0 }; k.post(vec3(x, 0.89, -0.86), vec3(0.50, 0.20, 0.46), 0.02, INK_D); k.pad(0.56, 0.55, 0.165, 0.05, 4, t(x, 1.0, -0.865) * rx(-FRAC_PI_2 + 0.06), TAN); let back = t(x, 1.38, -0.510) * ry(PI) * rx(0.13 + slump); k.pad(0.54, 0.54, 0.135, 0.05, 4, back, TAN);
        // a pad is open behind: the steel shell closes it, everybody looks at it through the rear window
        if k.hi() { k.put(cbox(vec3(0.50, 0.50, 0.024), 0.0, false, 0, 0.0).at(vec3(0.0, 0.0, -0.010)).transform(back), INK.wear(1)) } if i == 1 { k.rb(vec3(x, 1.715, -0.520), vec3(0.20, 0.085, 0.075), 0.030, 1, TAN) } if k.hi() { if i == 1 { for a in [-0.05, 0.05] { k.rod(vec3(x + a, 1.60, -0.49), vec3(x + a, 1.69, -0.515), 0.008, 5, CHROME) } } let sx = x.signum(); k.strap(&[vec3(x + sx * 0.36, 1.92, -0.46), vec3(x + sx * 0.33, 1.70, -0.49), vec3(x + sx * 0.30, 1.30, -0.60), vec3(x + sx * 0.29, 1.10, -0.66)], Vec3::Z, 0.045, 0.004, WEB) } }
    if k.hi() { k.b(vec3(0.0, 1.09, -0.78), vec3(0.24, 0.22, 0.44), 0.03, DASH); k.c(vec3(0.0, 1.19, -0.88), 0.045, 0.045, 0.02, 12, 0.004, SEAM); k.b(vec3(-0.46, 2.215, -1.71), vec3(0.50, 0.025, 0.14), 0.010, CANVAS); k.b(vec3(0.46, 2.215, -1.71), vec3(0.50, 0.025, 0.14), 0.010, CANVAS) }
}
fn steer(k: &mut K) {
    let r = TRUCK.steer.map_or(0.2, |s| s.2); k.ring(Vec3::ZERO, Quat::IDENTITY, r, 0.0155, 26, DASH); if k.hi() { for i in 0..3 { let a = PI * 0.5 + (i as f32 - 1.0) * 1.75; let q = vec3(a.cos(), 0.0, a.sin()); k.beam(q * 0.03 - Vec3::Y * 0.035, q * (r - 0.005) - Vec3::Y * 0.002, 0.034, 0.010, 0.003, ZINC) } k.lathe(vec3(0.0, -0.06, 0.0), &[(0.030, 0.0), (0.045, 0.018), (0.048, 0.034), (0.036, 0.044), (0.0, 0.047)], 16, DASH); k.c(vec3(0.0, -0.014, 0.0), 0.024, 0.022, 0.006, 12, 0.002, CORAL) } else { k.beam(vec3(-r, -0.01, 0.0), vec3(r, -0.01, 0.0), 0.04, 0.012, 0.0, ZINC) }
}

// ---------------------------------------------------------------- bed
fn bed(k: &mut K) {
    let d = k.dmg; let hi = k.hi(); let fl = |z: f32, y: f32| vec3(side_x(y), y, z);
    // floor: nine salvaged boards between steel edges
    let nb = k.pick(9, 5, 1); let w = 2.02 / nb as f32; for i in 0..nb { let j = hash2(i, 5, 3); let x = -1.01 + w * (i as f32 + 0.5); if d == 2 && hi && i == 6 { snapped(k, vec3(x, 1.017, -0.235), 1.66, w - 0.012, Mat4::IDENTITY, 3); snapped(k, vec3(x + 0.02, 1.004, 2.80), 0.86, w - 0.016, ry(PI + 0.05) * rx(-0.012), 7); continue } let (y, wb, p) = (1.0175 + if hi { 0.004 * j } else { 0.0 }, w - if hi { 0.012 } else { 0.0 }, TIMBER.k(0.86 + 0.22 * j).wear(1));
            // the outer boards stop at the wheel tubs
            if k.mid() && x.abs() + w * 0.5 > 0.75 { k.board(vec3(x, y, 0.485), wb, 0.045, 1.49, 0.006, p); k.board(vec3(x, y, 2.51), wb, 0.045, 0.60, 0.006, p); if x.abs() - w * 0.5 < 0.66 { let (a, b) = (x.abs() - wb * 0.5 - 0.004, 0.695); k.patch(vec3(x.signum() * (a + b) * 0.5, y + 0.0225, 1.72), Vec3::X * (b - a), -Vec3::Z * 0.98, p) } } else if k.mid() { k.board(vec3(x, y, 1.275), wb, 0.045, 3.07, 0.006, p) } else { k.patch(vec3(x, y + 0.0225, 1.275), Vec3::X * wb, -Vec3::Z * 3.07, p) } }
    if k.mid() { k.b(vec3(0.0, 0.985, 1.27), vec3(1.38, 0.02, 3.06), 0.0, SEAM); k.b(vec3(0.0, 0.985, 0.48), vec3(2.06, 0.018, 1.48), 0.0, SEAM); k.b(vec3(0.0, 0.985, 2.51), vec3(2.06, 0.018, 0.58), 0.0, SEAM); if hi { for z in [-0.20, 0.72, 1.12, 2.32, 2.74] { k.raw(vec3(0.0, 0.945, z), vec3(2.06, 0.075, 0.07), INK_D) } } }
    if hi { for i in 0..nb { let x = -1.01 + w * (i as f32 + 0.5); k.bolt(vec3(x, 1.040, 2.74), Vec3::Y, 0.011, ZINC) } }
    k.both(|k, sd| {
        // valance below the deck, with the arch
        for o in beside(-0.335, 2.835, 0.815, 1.018, k.pick(3, 2, 1)) { k.panel(&fl, Vec3::X, &o, &[], PN.cell(if d > 0 { 0.42 } else { 0.6 }, 0.3).bev(0.010, 0.0), PAINT) }
        // rub rail: a steel channel people lean cargo on
        for (z0, z1) in [(-0.335, 1.345), (2.095, 2.835)] { k.beam(vec3(1.095, 1.042, z0), vec3(1.095, 1.042, z1), 0.044, 0.042, 0.010, INK.wear(3)) }
        // drop sides: three pressings between stake posts
        // far away the drop side closes on the rail and the valance
        let posts = [-0.335, 0.775, 2.835]; for i in 0..2 { let gap = if k.lod == 2 { 0.0 } else { 0.042 }; let (z0, z1) = (posts[i] + if i == 0 { 0.075 } else { gap }, posts[i + 1] - if i == 0 { gap } else { 0.075 }); let low = if k.lod == 2 { [1.045, 1.018][i] } else { 1.075 }; if d == 2 && i == 1 && sd > 0.0 { continue } let bent = if d == 2 { 0.05 } else { 0.0 }; let ff = |z: f32, y: f32| fl(z, y) + Vec3::X * (bent * (y - 1.05));
            let o = if i == 0 { vec![vec2(z0, low), vec2(z1, low), vec2(z1, 1.352), vec2(z0, 1.352)] } else { arched(z0, z1, low, 1.352, k.pick(10, 6, 3)) };
            k.panel(&ff, Vec3::X, &o, &[], PN.cell(if d > 0 && hi { 0.42 } else { 0.55 }, 0.3).bev(0.010, 0.030).back(), PAINT); // stamped fields, inked shadow line above
            if k.hi() { let (a, b) = if i == 0 { (z0 + 0.09, z1 - 0.09) } else { (z0 + 0.06, 1.24) }; for (p, q) in if i == 0 { vec![(a, b)] } else { vec![(a, b), (2.22, z1 - 0.06)] } { if (q - p) > 0.2 { let l = |n: usize| poly(&[(p, 1.125, 0.025), (q, 1.125, 0.025), (q, 1.305, 0.025), (p, 1.305, 0.025)], n); k.panel(&ff, Vec3::X, &l(2), &[], PN.cell(if d > 0 { 0.3 } else { 1.0 }, 0.3).bev(0.012, 0.010).off(0.009), PAINT); k.panel(&|z, y| ff(z, y) - Vec3::X * 0.030, -Vec3::X, &l(1), &[], PN.cell(if d > 0 { 0.3 } else { 1.0 }, 0.3).bev(0.012, 0.010).off(0.009), PAINT) } } }
            k.beam(vec3(side_x(1.365) - 0.014 + bent * 0.3, 1.368, z0), vec3(side_x(1.365) - 0.014 + bent * 0.3, 1.368, z1), 0.058, 0.040, 0.012, CREAM.wear(3)); if k.hi() { for z in [z0 + 0.10, z1 - 0.10] { k.b(vec3(1.106, 1.068, z), vec3(0.022, 0.06, 0.09), 0.006, ZINC); k.rod(vec3(1.112, 1.066, z - 0.05), vec3(1.112, 1.066, z + 0.05), 0.012, 5, ZINC) } for z in [z0 + 0.05, z1 - 0.05] { k.b(vec3(1.112, 1.32, z), vec3(0.020, 0.075, 0.035), 0.006, AMBER) } } }
        for (i, z) in posts.iter().enumerate() { let h = if i == 1 { 0.045 } else { 0.06 }; let z = if i == 0 { z + 0.035 } else if i == 2 { z - 0.035 } else { *z }; k.keep = k.lod == 2 && i == 2; k.post(vec3(1.082, 1.215, z), vec3(0.058, 0.36, h), 0.012, INK.wear(2)); k.keep = false; if k.hi() { k.b(vec3(1.082, 1.402, z), vec3(0.070, 0.016, h + 0.012), 0.005, INK) } }
        // arch lip and wheel tub on the deck
        let (zc, yc, r) = ARCH; let a0 = ((0.815 - yc) / r).asin(); let n = k.pick(14, 7, 4); let th = |i: usize| lerp(PI - a0, a0, i as f32 / n as f32);
        let sec: Vec<Vec2> = if k.hi() { vec![vec2(1.075, 0.040), vec2(1.112, 0.030), vec2(1.128, 0.010), vec2(1.112, -0.016), vec2(1.075, -0.004)] } else { vec![vec2(1.075, 0.04), vec2(1.125, 0.02), vec2(1.125, -0.014), vec2(1.075, -0.004)] };
        k.put(skin(n + 1, &sec, false, true, 42.0, |i| { let a = th(i); (vec3(0.0, yc + r * a.sin(), zc + r * a.cos()), Vec3::X, vec3(0.0, a.sin(), a.cos())) }).map(|v| if v.pos[0] > 1.12 { v.wind = 80 }), INK);
        if k.mid() { let m = sheet(n + 1, 2, 50.0, |i, j| { let a = th(i); vec3([0.70, 1.08][j], yc + (r - 0.004) * a.sin(), zc + (r - 0.004) * a.cos()) }); k.put(face(m, 50.0, |p| vec3(0.0, yc - p.y, zc - p.z)), SEAM); let mut w: Vec<Vec2> = (0..=n).map(|i| vec2(-(zc + r * th(i).cos()), yc + r * th(i).sin())).collect(); w.push(vec2(-(zc + r * th(n).cos()), 0.70)); w.push(vec2(-(zc + r * th(0).cos()), 0.70)); k.blind(&[-Vec3::X, Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z], |k| k.ex(&w, 0.02, 0.0, t(0.70, 0.0, 0.0) * ry(FRAC_PI_2), SEAM));
            }
        { // the tub stands 18 cm out of the floor: chequer plate with 45 degree ends. Its outer wall is cut out round the wheel, which comes up as far as this at full bump
            let c = k.pick(0.03, 0.03, 0.0); let p = poly(&[(1.225, 1.035, 0.0), (1.395, 1.222, c), (2.045, 1.222, c), (2.215, 1.035, 0.0)], 2); let p: Vec<Vec2> = p.iter().map(|q| vec2(-q.x, q.y)).collect(); let far = k.lod == 2; k.keep = far; k.blind(&[-Vec3::Y, Vec3::X, vec3(FRAC_1_SQRT_2, -FRAC_1_SQRT_2, 0.0)], |k| k.ex(&p, 0.385, 0.012, t(0.880, 0.0, 0.0) * ry(FRAC_PI_2), ZINC_D.wear(2))); if far { k.patch(vec3(1.0715, 1.120, 1.72), Vec3::Y * 0.17, Vec3::Z * 0.96, SEAM) } k.keep = false;
            if !far { let mut o = vec![vec2(1.235, 1.035), vec2(1.400, 1.218), vec2(2.040, 1.218), vec2(2.205, 1.035)]; let (r, m) = (r - 0.004, k.pick(8, 5, 3)); let a1 = ((1.035 - yc) / r).asin(); for i in 0..=m { let a = lerp(a1, PI - a1, i as f32 / m as f32); o.push(vec2(zc + r * a.cos(), yc + r * a.sin())) } k.panel(&|z, y| vec3(1.0715, y, z), Vec3::X, &o, &[], PN.cell(1.0, 1.0).bev(0.0, 0.0), ZINC_D) } }
        // grab hoops the bed passengers hold
        for z in [0.28, 0.95] { if k.mid() { k.open(|k| k.pipe(&[vec3(0.955, 1.04, z - 0.10), vec3(0.905, 1.525, z - 0.075), vec3(0.905, 1.525, z + 0.075), vec3(0.955, 1.04, z + 0.10)], 0.05, 0.0165, 7, AMBER.wear(3))); if k.hi() { for a in [-0.10, 0.10] { k.cap(vec3(0.955, 1.04, z + a), 0.034, 0.028, 0.012, 9, INK) } k.rod(vec3(0.905, 1.525, z - 0.045), vec3(0.905, 1.525, z + 0.045), 0.0205, 9, SEAM) } } }
        // tie-down hooks along the rub rail
        if k.hi() { for z in [-0.10, 0.45, 1.05, 2.35, 2.70] { let p = vec3(1.115, 1.03, z); k.open(|k| k.pipe(&[p, p + vec3(0.026, -0.030, 0.0), p + vec3(0.004, -0.072, 0.0)], 0.0, 0.0078, 4, ZINC)) } }
        // seat locker with a padded lid; the lid's outer rear corner is cut
        k.at(t(0.475, 0.0, 0.62), |k| { let (hide, n) = ([-Vec3::Y, Vec3::Y], if k.mid() { 0 } else { 1 }); k.blind(&hide[..n * 2], |k| k.post(vec3(0.0, 1.195, 0.0), vec3(0.45, 0.31, 1.02), 0.014, INK)); k.blind(&hide[..n], |k| k.b(vec3(0.0, 1.362, 0.0), vec3(0.485, 0.030, 1.06), 0.010, CREAM.wear(2))); if k.mid() { let m = poly(&[(-0.225, -0.51, 0.02), (0.225, -0.51, 0.02), (0.225, 0.41, 0.015), (0.125, 0.51, 0.015), (-0.225, 0.51, 0.02)], k.pick(2, 1, 1)); k.panel(&|x, z| vec3(x, 1.418 + 0.012 * (1.0 - (x / 0.225).powi(2)), z), Vec3::Y, &m, &[], PN.cell(0.11, 0.26).bev(0.020, 0.040), CANVAS); }
            if k.hi() { for z in [-0.30, 0.30] { k.b(vec3(0.236, 1.325, z), vec3(0.018, 0.075, 0.055), 0.005, AMBER); k.b(vec3(0.248, 1.335, z), vec3(0.012, 0.03, 0.035), 0.004, ZINC) } k.b(vec3(0.231, 1.19, 0.0), vec3(0.010, 0.17, 0.60), 0.004, INK.k(1.15)); for z in [-0.17, 0.0, 0.17] { k.open(|k| k.strap(&[vec3(-0.23, 1.392, z), vec3(-0.10, 1.434, z), vec3(0.10, 1.434, z), vec3(0.23, 1.392, z)], Vec3::Z, 0.028, 0.004, CORAL.k(0.95))) } } });
    });
    headboard(k);
    // rear frame: cross-member, lamps, step, tow eye, plate, mud flaps
    let hide = [-Vec3::Z]; k.blind(&hide[..if k.mid() { 0 } else { 1 }], |k| k.b(vec3(0.0, 0.915, 2.800), vec3(2.10, 0.200, 0.075), 0.014, INK.wear(2))); if k.lod == 2 { if d > 2 { return } k.keep = true; k.mir(|k| k.patch(vec3(0.835, 0.915, 2.842), Vec3::X * 0.33, Vec3::Y * 0.15, CREAM.k(0.86))); k.keep = false; return }
    k.b(vec3(0.0, 0.565, 2.785), vec3(1.86, 0.105, 0.115), 0.018, INK.wear(3)); for x in [-0.46, 0.46] { k.b(vec3(x, 0.71, 2.74), vec3(0.08, 0.24, 0.07), 0.010, IRON) } k.b(vec3(0.0, 0.621, 2.785), vec3(1.10, 0.010, 0.095), 0.0, ZINC_D);
    k.both(|k, sd| { if d == 2 && sd < 0.0 { if k.hi() { k.pipe(&[vec3(0.80, 0.93, 2.84), vec3(0.82, 0.86, 2.90), vec3(0.79, 0.76, 2.88)], 0.02, 0.006, 5, CORAL) } } else { k.at(t(0.835, 0.915, 2.838) * ry(PI), |k| { k.rb(vec3(0.0, 0.0, 0.004), vec3(0.330, 0.150, 0.05), 0.018, 1, CREAM); k.at(t(0.078, 0.0, -0.022), |k| k.lamp(Vec3::ZERO, 0.058, 0.03, INK, TAIL)); k.at(t(-0.062, 0.0, -0.022), |k| k.lamp(Vec3::ZERO, 0.045, 0.03, INK, INDIC)) }) }
        k.panel(&|x, y| vec3(x, y, 2.335 + (1.0 - y) * 0.04), Vec3::Z, &poly(&[(0.735, 0.26, 0.03), (1.105, 0.26, 0.03), (1.105, 0.86, 0.0), (0.735, 0.86, 0.0)], 2), &[], PN.cell(0.5, 0.5).bev(0.004, 0.012).back(), SEAM); if k.hi() { k.b(vec3(0.92, 0.33, 2.375), vec3(0.24, 0.05, 0.006), 0.0, CREAM) } });
    k.plate(t(-0.33, 0.915, 2.846) * ry(PI), 0.40, 0.135, "TS 07", CREAM, INK); if hi { k.pipe(&[vec3(-0.06, 0.52, 2.80), vec3(-0.06, 0.50, 2.90), vec3(0.06, 0.50, 2.90), vec3(0.06, 0.52, 2.80)], 0.05, 0.018, 8, CORAL.wear(3)); k.pipe(&[vec3(0.30, 0.86, 2.835), vec3(0.30, 0.84, 2.875), vec3(0.18, 0.80, 2.88), vec3(0.10, 0.84, 2.875), vec3(0.10, 0.86, 2.835)], 0.03, 0.007, 6, ZINC) }
}
/// Rack behind the cab: slatted below, barred over the window, a ranging pole lashed across the top; spare wheel, tarpaulin roll and shovel on its bed side.
fn headboard(k: &mut K) {
    let d = k.dmg; let hi = k.hi(); let z = -0.265; let fr = INK.wear(2); let lean = if d == 2 { 0.05 } else { 0.0 };
    k.mir(|k| k.open(|k| k.beam(vec3(0.985, 1.02, z), vec3(0.925 + lean, 2.285, z), 0.060, 0.060, 0.012, fr))); k.beam(vec3(-0.955, 2.285, z), vec3(0.955, 2.285 - lean, z), 0.058, 0.052, 0.012, fr);
    let n = k.pick(4, 2, 1); let h = 0.50 / n as f32; for i in 0..n { let y = 1.075 + h * (i as f32 + 0.5); k.at(Mat4::from_cols(Vec3::Y.extend(0.0), Vec3::Z.extend(0.0), Vec3::X.extend(0.0), vec3(0.0, y, z).extend(1.0)), |k| { let p = TIMBER.k(0.90 + 0.15 * hash2(i, 2, 8)).wear(1); if k.lod == 2 { k.blind(&[Vec3::Z, -Vec3::Z], |k| k.board(Vec3::ZERO, h, 0.034, 1.90, 0.0, p)) } else { k.board(Vec3::ZERO, h - if n == 4 { 0.014 } else { 0.0 }, 0.034, 1.90, 0.007, p) } }) } k.patch(vec3(0.0, 1.325, z - 0.015), -Vec3::X * 1.90, Vec3::Y * 0.50, TIMBER.k(0.8)); if k.lod == 2 { k.at(t(0.47, 1.525, -0.085) * rx(FRAC_PI_2), |k| { k.blind(&[-Vec3::Y], |k| k.c(vec3(0.0, -0.13, 0.0), 0.47, 0.47, 0.26, 21, 0.0, TYRE)); k.lathe(vec3(0.0, 0.134, 0.0), &[(0.27, 0.0), (0.0, 0.0)], 15, CREAM) }); if d < 1 { k.keep = true; k.rod(vec3(-1.02, 2.352, z), vec3(0.74, 2.352, z), 0.031, 3, CORAL); k.keep = false } return }
    // no slat behind the driver: whoever follows sees the head and shoulders
    for x in [-0.80, -0.08, 0.16] { k.open(|k| k.rod(vec3(x, 1.57, z), vec3(x, 2.27, z), 0.013, 7, fr)) } k.beam(vec3(-0.965, 1.60, z), vec3(0.965, 1.60, z), 0.05, 0.036, 0.008, fr);
    // the pole rides in two hooks on top
    let py = 2.350; if d < 1 { // the first hard knock takes the ranging pole along
        k.bands(vec3(-1.02, py, z), vec3(0.62, py, z), 0.031, 9); k.cone(vec3(0.62, py, z), vec3(0.76, py, z), 0.031, 0.006, 10, ZINC); for x in [-0.70, 0.36] { k.b(vec3(x, 2.325, z), vec3(0.045, 0.06, 0.085), 0.008, ZINC); if k.hi() { k.cuff(vec3(x, py, z), Quat::from_rotation_z(FRAC_PI_2), 0.034, 0.010, 9, ROPE) } } }
    // work lamp looking back over the load
    k.at(t(0.80, 2.16, z + 0.075) * ry(PI) * rx(-0.35), |k| k.lamp(Vec3::ZERO, 0.072, 0.09, AMBER, LENS)); if k.hi() { k.b(vec3(0.80, 2.22, z + 0.02), vec3(0.04, 0.10, 0.04), 0.006, INK) }
    // spare wheel, clamped upright
    k.at(t(0.47, 1.525, -0.085) * ry(-FRAC_PI_2) * rx(0.4), |k| wheel_f(k)); k.b(vec3(0.47, 1.525, -0.215), vec3(0.24, 0.24, 0.06), 0.012, INK); if k.hi() { k.b(vec3(0.47, 1.525, 0.045), vec3(0.24, 0.050, 0.022), 0.008, AMBER.wear(3)); k.c(vec3(0.47, 1.05, 0.0) - vec3(0.0, 0.01, 0.0), 0.02, 0.02, 0.02, 8, 0.0, INK) }
    // tarpaulin rolled up on the deck in the other corner, and a coil of line hung on the slats
    let tp = |i: usize| { let q = i as f32 / 5.0; vec3(-0.93 + q * 0.86, 1.142 + 0.006 * (q * 9.0).sin(), -0.125 + 0.010 * (q * 7.0).cos()) }; let pts: Vec<Vec3> = if k.hi() { (0..6).map(tp).collect() } else { vec![tp(0), tp(2), tp(5)] }; k.tube(&pts, if hi { &[0.096, 0.102, 0.094, 0.101, 0.095, 0.098] } else { &[0.098] }, 12, CANVAS); if k.hi() { let q = Quat::from_rotation_z(FRAC_PI_2); for i in [1, 4] { k.cuff(tp(i) + Vec3::X * 0.03, q, 0.100, 0.010, 14, CORAL) } k.at(Mat4::from_rotation_translation(q, tp(5)), |k| { k.c(Vec3::ZERO - Vec3::Y * 0.010, 0.068, 0.062, 0.010, 10, 0.0, CANVAS.k(0.78)); k.c(-Vec3::Y * 0.016, 0.034, 0.030, 0.010, 8, 0.0, CANVAS.k(0.6)) });
        k.at(t(-0.48, 1.40, -0.235) * rx(FRAC_PI_2), |k| { for i in 0..if d == 1 { 1 } else { 3 } { let j = hash2(i, 3, 4) - 0.5; k.ring(vec3(j * 0.02, 0.016 + i as f32 * 0.017, j * 0.03), Quat::from_rotation_x(j * 0.12), 0.135 + j * 0.018, 0.0144, 16, ROPE.k(1.0 + j * 0.15)) } }); k.b(vec3(-0.48, 1.545, -0.215), vec3(0.035, 0.05, 0.09), 0.008, INK) }
}
/// A deck board broken off after `len` metres along +Z: long dark splinters above, pale fresh wood below them.
fn snapped(k: &mut K, at: Vec3, len: f32, w: f32, x: Mat4, seed: i32) {
    k.at(t(at.x, at.y, at.z) * x * rx(FRAC_PI_2), |k| for (z, th, over, p) in [(-0.010, 0.025, 0.0, TIMBER.k(0.92)), (0.012, 0.020, 0.05, TIMBER.k(1.28))] {
        let n = 9; let mut l = vec![vec2(-w * 0.5, 0.0), vec2(w * 0.5, 0.0)]; for i in 0..=n { let h = hash2(i, seed, 5 + (over * 100.0) as u32); let f = i as f32 / n as f32; let up = if i % 2 == 0 { 0.03 + 0.05 * h } else { 0.10 + 0.17 * h * h }; l.push(vec2(lerp(w * 0.5, -w * 0.5, f), len - 0.24 + over + up)) }
        k.ex(&l, th, 0.0, t(0.0, 0.0, z), p) })
}
fn tailgate(k: &mut K) {
    let d = k.dmg; let h = 0.335; let sk = |x: f32, y: f32| vec3(x, y, 0.018); // seen from behind +X is the right-hand side: that upper corner is cut
    let o = poly(&[(-1.045, 0.028, 0.012), (1.045, 0.028, 0.012), (1.045, h - 0.095, 0.012), (0.950, h, 0.012), (-1.045, h, 0.012)], 2); k.panel(&sk, Vec3::Z, &o, &[], if d > 0 { PN.cell(0.18, 0.15) } else { PN.cell(0.8, 0.3) }.bev(0.011, 0.034).back(), PAINT);
    if k.mid() { let r = |a: f32, b: f32, n: usize| poly(&[(a, 0.075, 0.025), (b, 0.075, 0.025), (b, 0.265, 0.025), (a, 0.265, 0.025)], n); for (a, b) in [(-0.98, -0.46), (-0.40, 0.38), (0.44, 0.92)] { k.panel(&sk, Vec3::Z, &r(a, b, 2), &[], if d > 0 { PN.cell(0.15, 0.13).off(0.017) } else { PN.cell(0.4, 0.3).off(0.010) }.bev(0.012, 0.010), if a == -0.40 { CREAM } else { PAINT }); if k.hi() { k.panel(&|x, y| vec3(x, y, -0.016), -Vec3::Z, &r(a, b, 1), &[], PN.cell(0.6, 0.3).bev(0.012, 0.010).off(0.009), PAINT) } }
        k.beam(vec3(-1.050, h + 0.012, 0.0), vec3(0.945, h + 0.012, 0.0), 0.058, 0.034, 0.010, CREAM.wear(3)); k.beam(vec3(0.945, h + 0.010, 0.0), vec3(1.050, h - 0.095, 0.0), 0.058, 0.034, 0.010, CREAM.wear(3)); k.decal(lettering("07", 0.140, 1.35), &sk, Vec3::Z, if d > 0 { 0.0215 } else { 0.0135 }, |q| vec2(q.x - 0.255, q.y + 0.170), INK); if k.hi() { k.decal(lettering("STEVEDORE", 0.050, 1.3), &sk, Vec3::Z, if d > 0 { 0.0215 } else { 0.0135 }, |q| vec2(q.x + 0.095, q.y + 0.195), INK) } k.decal(ribbon(&lin(-0.225, 0.225, if d > 0 { 6 } else { 1 }).iter().map(|x| vec2(*x, 0.0)).collect::<Vec<_>>(), 0.014, 0.0), &sk, Vec3::Z, if d > 0 { 0.0215 } else { 0.0135 }, |q| vec2(q.x + 0.095, q.y + 0.138), CORAL); }
    if k.hi() { for x in [-0.85, 0.0, 0.85] { k.b(vec3(x, 0.018, 0.012), vec3(0.16, 0.042, 0.050), 0.008, ZINC); k.rod(vec3(x - 0.10, 0.0, 0.012), vec3(x + 0.10, 0.0, 0.012), 0.013, 8, ZINC) } for x in [-1.0, 0.985] { k.b(vec3(x, 0.215, 0.036), vec3(0.055, 0.085, 0.026), 0.007, AMBER.wear(3)); k.rod(vec3(x, 0.215, 0.048), vec3(x, 0.150, 0.062), 0.008, 6, ZINC) } }
    if d > 0 { k.scrape(&sk, Vec3::Z, vec2(-0.70, 0.17), 0.31, 0.10, 11); k.scrape(&sk, Vec3::Z, vec2(0.64, 0.12), 0.27, 0.075, 12); let m = std::mem::take(&mut k.m); k.m = batter(m, &[dent([-0.74, 0.25, 0.0], 0.50, [0.0, -0.05, -0.13]), dent([0.85, 0.2, 0.0], 0.4, [0.0, 0.0, 0.08])], 0.010) }
}

// ---------------------------------------------------------------- chassis, sides below the deck
fn under(k: &mut K) {
    if k.lod == 2 { // far away: the frame, the dark between the wheels, and what hangs outside it: drum, locker, rear step, flaps
        k.blind(&[Vec3::Y, -Vec3::Y], |k| k.b(vec3(0.0, 0.705, 0.03), vec3(1.30, 0.30, 5.42), 0.0, INK_D)); k.blind(&[Vec3::Y, -Vec3::Y, Vec3::Z, -Vec3::Z], |k| k.b(vec3(0.0, 0.925, -2.06), vec3(0.70, 0.49, 1.12), 0.0, SEAM));
        k.keep = true; if k.dmg < 3 { k.mir(|k| k.patch(vec3(0.20, 0.40, -2.905), Vec3::Y * 0.08, Vec3::X * 0.03, CORAL)) } for (x, z, h, p) in [(-0.86, 0.53, 0.38, ZINC), (0.915, 0.72, 0.36, CREAM)] { k.blind(&[Vec3::Y, Vec3::X * -f32::signum(x)], |k| k.b(vec3(x, 0.615, z), vec3(0.32, h, if x < 0.0 { 1.0 } else { 0.66 }), 0.0, p)) }
        k.blind(&[-Vec3::Z, -Vec3::Y], |k| k.b(vec3(0.0, 0.565, 2.785), vec3(1.86, 0.105, 0.115), 0.0, INK)); k.mir(|k| { let (u, v) = (Vec3::X * 0.37, Vec3::Y * 0.77); k.patch(vec3(0.92, 0.645, 2.352), u, v, SEAM); if k.dmg < 3 { k.patch(vec3(0.92, 0.645, 2.350), v, u, SEAM); k.patch(vec3(1.005, 0.432, -0.775), Vec3::X * 0.23, -Vec3::Z * 0.56, INK); /* back wall of the wheel arch: no daylight above the tyre */ k.patch(vec3(0.76, 0.87, 1.77), Vec3::Y * 0.40, Vec3::Z * 1.17, SEAM) } }); k.keep = false; return } let fr = IRON;
    k.mir(|k| { k.raw(vec3(0.42, 0.665, 0.05), vec3(0.09, 0.17, 5.45), INK_D); if k.hi() { for z in [-1.78, 1.72] { k.raw(vec3(0.56, 0.60, z), vec3(0.075, 0.030, 1.0), fr); k.raw(vec3(0.56, 0.575, z), vec3(0.075, 0.024, 0.70), fr) } } });
    k.rod(vec3(-0.78, 0.48, -1.78), vec3(0.78, 0.48, -1.78), 0.052, 9, fr); k.rod(vec3(-0.78, 0.48, 1.72), vec3(0.78, 0.48, 1.72), 0.070, 10, fr); k.rb(vec3(0.0, 0.48, 1.70), vec3(0.34, 0.32, 0.36), 0.12, 1, fr); k.rod(vec3(0.0, 0.58, -0.75), vec3(0.0, 0.50, 1.55), 0.045, 9, ZINC_D); k.raw(vec3(0.0, 0.62, -1.30), vec3(0.42, 0.34, 1.2), fr); k.raw(vec3(0.0, 0.82, -2.2), vec3(0.70, 0.46, 0.85), SEAM);
    // left: fuel drum with straps and filler; right: tool locker, silencer and side exhaust
    let fc = super::super::tune::TRUCK.fuel_cap; k.rod(vec3(-0.86, 0.625, 0.03), vec3(-0.86, 0.625, 1.03), 0.200, 15, ZINC); if k.hi() { for z in [0.22, 0.84] { k.cuff(vec3(-0.86, 0.625, z), Quat::from_rotation_x(FRAC_PI_2), 0.204, 0.012, 18, INK) } k.open(|k| k.pipe(&[vec3(-0.92, 0.78, fc.z), vec3(-1.02, 0.90, fc.z), vec3(-1.09, fc.y - 0.06, fc.z)], 0.03, 0.032, 9, ZINC_D)) }
    let c = vec3(fc.x + 0.022, fc.y - 0.075, fc.z); k.at(t(c.x, c.y, c.z) * rz(FRAC_PI_2), |k| { k.c(Vec3::ZERO, 0.062, 0.058, 0.022, 16, 0.006, CORAL); if k.hi() { k.b(vec3(0.0, 0.026, 0.0), vec3(0.018, 0.018, 0.088), 0.005, CORAL.k(0.9)) } });
    k.b(vec3(0.915, 0.610, 0.72), vec3(0.30, 0.36, 0.66), 0.018, CREAM); if k.hi() { let f = |z: f32, y: f32| vec3(1.066, y, z); k.panel(&f, Vec3::X, &poly(&[(0.42, 0.46, 0.02), (1.02, 0.46, 0.02), (1.02, 0.69, 0.015), (0.95, 0.76, 0.015), (0.42, 0.76, 0.02)], 3), &[], PN.cell(0.4, 0.4).bev(0.010, 0.012).off(0.012), CREAM); for z in [0.56, 0.86] { k.b(vec3(1.088, 0.715, z), vec3(0.022, 0.065, 0.045), 0.005, AMBER) } }
    let e = super::super::tune::TRUCK.exhaust; k.rod(vec3(0.74, 0.50, -0.52), vec3(0.74, 0.50, 0.06), 0.085, 14, ZINC_D); if k.hi() { k.pipe(&[vec3(0.30, 0.52, -1.10), vec3(0.66, 0.50, -0.80), vec3(0.74, 0.50, -0.50)], 0.10, 0.030, 8, RUST) } k.pipe(&[vec3(0.74, 0.50, 0.04), vec3(0.75, 0.52, e.z), vec3(e.x + 0.03, e.y, e.z)], 0.08, 0.034, 10, ZINC); if k.hi() { k.rod(vec3(e.x + 0.026, e.y, e.z), vec3(e.x + 0.032, e.y, e.z), 0.027, 10, SEAM) }
    // steps below the doors
    k.mir(|k| { k.b(vec3(1.005, 0.415, -0.775), vec3(0.23, 0.035, 0.56), 0.010, INK.wear(3)); if k.hi() { for i in 0..5 { k.blind(&[-Vec3::Y], |k| k.b(vec3(1.005, 0.436, -0.985 + i as f32 * 0.105), vec3(0.19, 0.012, 0.030), 0.003, ZINC)) } for z in [-0.99, -0.56] { k.beam(vec3(0.93, 0.41, z), vec3(0.90, 0.64, z), 0.035, 0.018, 0.004, INK) } } });
}

// ---------------------------------------------------------------- wheels and lamps
fn wheel_f(k: &mut K) { k.wheel_round(0.48, 0.30, 16, 0.275, 22, CREAM, CORAL) }
fn wheel_r(k: &mut K) { k.wheel_round(0.48, 0.34, 16, 0.275, 22, CREAM, CORAL) }
const LIT: S = s(Mat::Emissive, 0xFFE9BE).glow(95); const STOP: S = s(Mat::Emissive, 0xFF1808).glow(120);
fn lights(k: &mut K) { k.keep = true; k.mir(|k| disc(k, vec3(0.905, 1.030, -2.708), 0.122, LIT)) }
fn brake(k: &mut K) { k.keep = true; k.mir(|k| k.at(t(0.835, 0.915, 2.838) * ry(PI), |k| disc(k, vec3(0.078, 0.0, -0.022), 0.066, STOP))) }

// ---------------------------------------------------------------- damage
fn damage_marks(k: &mut K) {
    let d = k.dmg; if d == 0 || d > 2 || k.lod > 1 { return } let fl = |z: f32, y: f32| vec3(side_x(y), y, z); let q = d as f32;
    k.scrape(&fl, Vec3::X, vec2(0.30, 0.93), 0.40, 0.075, 21); k.scrape(&bonnet, Vec3::Y, vec2(0.30, -2.45), 0.14, 0.16 * q, 23);
    k.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| { k.scrape(&fl, Vec3::X, vec2(2.30, 0.93), 0.46, 0.085, 31); });
    // starred screen: chalk-white cracks just proud of the glass; at stage 2 only shards are left in the rubber
    let sc = |x: f32, y: f32| vec3(x, y, screen_z(x, y) + 0.012); let hub = vec2(0.34, 1.80);
    if d == 1 { let white = s(Mat::Plastic, 0xE4EEEE); for i in 0..9 { let a = i as f32 * 0.70 + hash2(i, 1, 2) * 0.4; let l = 0.12 + 0.22 * hash2(i, 2, 2); let e = |r: f32, j: f32| hub + vec2((a + j).cos(), (a + j).sin()) * r; k.decal(ribbon(&[e(0.015, 0.0), e(l * 0.5, 0.10), e(l, -0.05)], 0.0055, 0.0), &sc, -Vec3::Z, 0.0, |q| q, white) } for r in [0.045, 0.10] { let l: Vec<Vec2> = (0..=9).map(|i| { let a = i as f32 * 0.70; hub + vec2(a.cos(), a.sin()) * r * (0.85 + 0.3 * hash2(i % 9, 7, 3)) }).collect(); k.decal(ribbon(&l, 0.0045, 0.0), &sc, -Vec3::Z, 0.0, |q| q, white) } }
    else { let e = poly(&SCREEN, 1); let n = e.len(); for i in 0..n { let (a, b) = (e[i], e[(i + 1) % n]); let c = vec2(0.0, 1.81); let m = ((a.distance(b)) / 0.22).ceil() as usize; for j in 0..m { let h = hash2((i * 9 + j) as i32, 4, 6); if h < 0.35 { continue } let (p, q) = (a.lerp(b, j as f32 / m as f32), a.lerp(b, (j as f32 + 0.9) / m as f32)); let tip = (p + q) * 0.5 + (c - (p + q) * 0.5).normalize_or_zero() * (0.05 + 0.13 * h) + vec2(0.05 * (h - 0.6), 0.0); let mut m = MeshData::new(); for v in [p, q, tip] { m.verts.push(Vertex::new(v.extend(0.0), Vec3::Z, v)) } m.idx = vec![0, 1, 2]; k.decal(m, &sc, -Vec3::Z, -0.01, |q| q, GLASS) } } }
}
fn wreck(k: &mut K) {
    front(k); cab(k); interior(k); bed(k); under(k);
    // the doors hang, the tyres are gone: rims sit in the ash
    let h = TRUCK.doors.map_or(Vec3::ZERO, |d| d.0[1]); k.at(t(h.x, h.y - 0.06, h.z) * ry(0.9) * rz(0.06), |k| k.at(t(-h.x, -h.y, -h.z), |k| door(k, 1.0))); k.at(Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| door(k, -1.0)); k.at(t(0.0, 1.03, 2.83) * rx(1.9), tailgate);
    for (i, p) in TRUCK.hubs.iter().enumerate() { let y = if k.mid() { 0.40 } else { 0.42 }; k.at(t(p.x, y, p.z) * ry(if i % 2 == 0 { PI } else { 0.0 } + 0.12 * (i as f32 - 1.5)) * rz(0.05), |k| { let m = k.pick(16, 9, 6); let rim: Vec<Vec2> = [(0.0, -0.05), (0.20, -0.07), (0.262, -0.12), (0.285, -0.125), (0.270, 0.0), (0.285, 0.125), (0.262, 0.12), (0.22, 0.05), (0.0, 0.08)].iter().map(|q| vec2(q.0, q.1)).collect(); k.put(lathe(&rim, m).rz(-FRAC_PI_2), IRON) }) }
    let m = std::mem::take(&mut k.m); let m = batter(m, DENT2, 0.035); let m = batter(m, &[dent([0.1, 2.30, -1.2], 1.25, [0.10, -0.30, 0.05]), dent([0.0, 1.42, -2.4], 0.8, [0.05, -0.12, 0.10]), dent([0.3, 1.05, 1.9], 1.1, [0.0, -0.13, 0.0]), dent([-1.05, 1.2, 0.6], 0.8, [-0.14, -0.05, 0.0])], 0.0);
    // settled on its belly, nose down and to the left
    k.m = m.transform(t(0.0, -0.13, 0.0) * rz(0.028) * rx(-0.018)).map(|v| if v.pos[1] < -0.02 { v.pos[1] = -0.02 });
}
