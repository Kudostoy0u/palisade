//! Building materials and the two tools of the bag that are neither gun nor medicine: timber, brick and metal as they lie on the ground, the survey board
//! for building, the hexagonal frag charge. Painted in bake/stores.rs. Materials stand on y = 0; board and charge have the palm at the origin.
use crate::aid::{CORAL, CREAM, IRON, ZINC};
use crate::ammo::{BATTEN, CASE, ROPE, SLATE, TEAL};
use crate::items::{clip1, line, poly_prism, ribbon};
use crate::style::{AMBER, RUBBER, VOID};
use crate::tk::*;
use crate::Built;
use pal_core::math::Rng;
use pal_core::mesh::tube;
use pal_core::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const WOOD: Pt = pt(Mat::WoodPainted, 0xC08F56, 0.30);
pub const CLAY: Pt = pt(Mat::Concrete, 0xC9714F, 0.30);
pub const MORTAR: Pt = pt(Mat::Concrete, 0xD9CDB4, 0.10);
pub const PAPER: Pt = pt(Mat::Flat, 0xF1E6CE, 0.0);
pub const DRAWN: Pt = pt(Mat::Flat, 0x24304F, 0.0);
pub const CAST: Pt = pt(Mat::MetalPainted, 0xB98322, 0.40);
fn bx(w: f32, h: f32, d: f32, b: f32, x: f32, y: f32, z: f32) -> MeshData { block(w, h, d, b).at(vec3(x, y, z)) }
/// Band around a cylinder about +Y, centred on y = 0.
fn band(r: f32, h: f32, b: f32, segs: u32) -> MeshData { turn(&[(0.0, -h * 0.5), (r, -h * 0.5), (r, h * 0.5), (0.0, h * 0.5)], b, segs) }
fn chain(m: MeshData, k: f32) -> Vec<(MeshData, f32)> { let (b, c) = (reduce(&m, 0.0100 * k, 0.0011 * k), reduce(&m, 0.0260 * k, 0.0026 * k)); vec![(m, 14.0), (b, 38.0), (c, 75.0)] }

pub fn wood() -> Built { (wood_asm().done(0.26, 0.10, true), vec![]) }
pub fn wood_lods() -> Vec<(MeshData, f32)> { chain(wood().0, 1.0) }
/// Salvaged boards on two bearers, lashed with rope, a coral-painted end on some.
pub fn wood_asm() -> Asm {
    let mut a = Asm::default(); let mut rng = Rng::new(5);
    for x in [-0.150, 0.150] { a.add(bx(0.050, 0.034, 0.270, 0.005, x, 0.017, 0.0).ry(0.0).pt(BATTEN)); }
    let hues = [0xC08F56, 0x8C6240, 0xD3AC74, 0xA3937C, 0xA8733F]; let rows: [&[(f32, f32)]; 3] = [&[(-0.090, 0.084), (0.002, 0.092), (0.092, 0.080)], &[(-0.073, 0.112), (0.056, 0.128)], &[(-0.056, 0.076), (0.034, 0.094)]]; let mut k = 0;
    for (j, row) in rows.iter().enumerate() { for (z, w) in row.iter() { let l = 0.46 + rng.range(-0.02, 0.04); let (dx, yaw) = (rng.range(-0.018, 0.018), rng.range(-0.022, 0.022)); let y = 0.034 + 0.021 + 0.043 * j as f32; let put = |m: MeshData| m.ry(yaw).at(vec3(dx, y, *z));
        a.add(put(block(l, 0.040, *w, 0.006)).pt(WOOD.hue(hues[k % 5]))); for s in [-1.0f32, 1.0] { a.add(put(bx(0.004, 0.0290, w - 0.0110, 0.0, s * (l * 0.5 - 0.0017), 0.0, 0.0)).pt(WOOD.hue(0xE2C08A))); }
        if k == 1 || k == 3 || k == 6 { a.add(put(bx(0.052, 0.0424, w + 0.0024, 0.006, if k == 3 { -l * 0.5 + 0.050 } else { l * 0.5 - 0.050 }, 0.0, 0.0)).pt(CORAL)); } k += 1; } }
    for x in [-0.118f32, 0.118] { for (q, dx) in [(0u32, 0.0f32), (1, 0.017)] { let xx = x + dx; let e = 0.0065; let y = [0.0290, 0.082, 0.124, 0.162 + e]; let low = q as f32 * 0.0020;
        let p = [vec3(xx, y[0], 0.0), vec3(xx, y[0], -0.118), vec3(xx, 0.0360, -0.1390), vec3(xx, y[1], -0.1400), vec3(xx, y[2], -0.1290), vec3(xx, y[3] - 0.004, -0.0960), vec3(xx, y[3] + low, -0.0400), vec3(xx, y[3] + low, 0.0300), vec3(xx, y[3] - 0.004, 0.0800), vec3(xx, y[2], 0.1270), vec3(xx, y[1], 0.1400), vec3(xx, 0.0360, 0.1380), vec3(xx, y[0], 0.118), vec3(xx, y[0], 0.0)]; a.add(tube(&spline(&p, 2), &[0.0070], 7).pt(ROPE)); } a.add(tube(&spline(&[vec3(x - 0.012, 0.172, -0.026), vec3(x + 0.004, 0.183, -0.020), vec3(x + 0.026, 0.180, -0.006), vec3(x + 0.022, 0.176, 0.010), vec3(x + 0.004, 0.184, 0.004), vec3(x - 0.010, 0.180, -0.012), vec3(x - 0.020, 0.172, 0.008), vec3(x - 0.034, 0.171, 0.020)], 2), &[0.0066], 7).pt(ROPE)); }
    a
}

pub fn brick() -> Built { (brick_asm().done(0.26, 0.10, true), vec![]) }
pub fn brick_lods() -> Vec<(MeshData, f32)> { chain(brick().0, 1.0) }
/// Clay and cream blocks in running bond on a steel hod.
pub fn brick_asm() -> Asm {
    let mut a = Asm::default(); let mut rng = Rng::new(9); let hues = [0xC9714F, 0xB85F42, 0xD68560, 0xC36A4A, 0xDAB48E];
    a.add(deck(&rrect(0.0, 0.0, 0.390, 0.246, 0.012, 2), &[], 0.014, 0.004).at(vec3(0.0, 0.031, 0.0)).pt(SLATE)); for z in [-0.085, 0.085] { a.add(bx(0.420, 0.026, 0.036, 0.006, 0.0, 0.013, z).pt(BATTEN)); }
    let (h, g) = (0.056, 0.060); let mut k = 0usize;
    for j in 0..3 { let y = 0.038 + h * 0.5 + g * j as f32; for z in [-0.057f32, 0.057] { let xs: &[(f32, f32)] = match j { 0 | 2 => &[(-0.090, 0.172), (0.090, 0.172)], _ => &[(-0.135, 0.084), (0.0, 0.172), (0.135, 0.084)] };
        for (x, l) in xs { k += 1; if j == 2 && z < 0.0 && *x > 0.0 { continue } let c = hues[if matches!(k, 2 | 8 | 13) { 4 } else { (k * 3) % 4 }]; a.add(block(*l, h, 0.106, 0.007).ry(rng.range(-0.03, 0.03)).at(vec3(*x + rng.range(-0.003, 0.003), y, z)).pt(CLAY.hue(c))); if j == 2 { a.add(bx(*l * 0.62, 0.003, 0.050, 0.0012, *x, y + h * 0.5, z).pt(CLAY.hue(0x8E4632))); } } } }
    a.add(block(0.172, h, 0.106, 0.007).rz(0.0).ry(0.42).at(vec3(0.098, 0.038 + g * 2.0 + h * 0.5, -0.050)).pt(CLAY.hue(0xDAB48E)));
    // mortar smears between courses
    for y in [0.096, 0.156] { a.add(bx(0.336, 0.006, 0.206, 0.0, 0.0, y, 0.0).pt(MORTAR)); }
    for x in [-1.0f32, 1.0] { a.add(slab(&rnd(&[(-0.122, 0.021, 0.004), (0.122, 0.021, 0.004), (0.122, 0.090, 0.010), (0.096, 0.112, 0.010), (-0.096, 0.112, 0.010), (-0.122, 0.090, 0.010)], 2), &[rrect(0.0, 0.074, 0.120, 0.034, 0.010, 2)], 0.012, 0.003).ry(FRAC_PI_2).at(vec3(x * 0.194, 0.0, 0.0)).pt(SLATE)); }
    a
}

pub fn metal() -> Built { (metal_asm().done(0.26, 0.10, true), vec![]) }
pub fn metal_lods() -> Vec<(MeshData, f32)> { chain(metal().0, 1.0) }
/// Lapped teal and zinc plates, a beam and two pipes, strapped together.
pub fn metal_asm() -> Asm {
    let mut a = Asm::default(); let sheet = |w: f32, d: f32, y: f32, yaw: f32, dx: f32, p: Pt| deck(&clip1(0.0, 0.0, w, d, 0.006, 0.040), &[], 0.013, 0.003).ry(yaw).at(vec3(dx, y, 0.0)).pt(p);
    for x in [-0.130, 0.130] { a.add(bx(0.044, 0.030, 0.250, 0.005, x, 0.015, 0.0).pt(BATTEN)); }
    a.add(sheet(0.450, 0.270, 0.0375, 0.0, 0.0, ZINC)); a.add(sheet(0.440, 0.262, 0.0515, 0.03, -0.008, TEAL)); a.add(sheet(0.445, 0.266, 0.0655, -0.025, 0.006, ZINC)); a.add(sheet(0.430, 0.262, 0.0795, 0.015, 0.0, TEAL));
    let top = 0.086; let (bw, bh, t) = (0.088, 0.092, 0.013); let i = pts(&[(-bw * 0.5, 0.0), (bw * 0.5, 0.0), (bw * 0.5, t), (t * 0.5, t + 0.006), (t * 0.5, bh - t - 0.006), (bw * 0.5, bh - t), (bw * 0.5, bh), (-bw * 0.5, bh), (-bw * 0.5, bh - t), (-t * 0.5, bh - t - 0.006), (-t * 0.5, t + 0.006), (-bw * 0.5, t)]);
    a.add(slab(&i, &[], 0.490, 0.003).ry(FRAC_PI_2).at(vec3(0.0, top, 0.052)).pt(CORAL));
    for (y, z, l) in [(top + 0.030, -0.030f32, 0.44f32), (top + 0.030, -0.092, 0.47)] { a.add(turn(&[(0.0, 0.010), (0.022, 0.010), (0.022, 0.0), (0.030, 0.0), (0.030, l), (0.022, l), (0.022, l - 0.010), (0.0, l - 0.010)], 0.002, 20).right().at(vec3(-l * 0.5 + 0.01, y, z)).pt(ZINC)); a.add(rod(0.0215, l - 0.018, 0.0, 16).right().at(vec3(-l * 0.5 + 0.019, y, z)).pt(VOID)); }
    for x in [-0.110, 0.120] { let s = [vec3(x, 0.0285, 0.0), vec3(x, 0.0285, -0.132), vec3(x, 0.0330, -0.1400), vec3(x, 0.090, -0.139), vec3(x, 0.122, -0.128), vec3(x, 0.148, -0.098), vec3(x, 0.166, -0.030), vec3(x, 0.181, 0.012), vec3(x, 0.181, 0.092), vec3(x, 0.172, 0.103), vec3(x, 0.090, 0.139), vec3(x, 0.0330, 0.1400), vec3(x, 0.0285, 0.132), vec3(x, 0.0285, 0.0)]; a.add(ribbon(&s, Vec3::X, 0.026, 0.004).pt(IRON)); a.add(bx(0.036, 0.012, 0.030, 0.003, x, 0.184, 0.052).pt(CASE)); }
    a
}

pub fn plan() -> Built { (plan_asm().done(0.12, 0.05, false), vec![]) }
pub fn plan_lods() -> Vec<(MeshData, f32)> { chain(plan().0, 1.0) }
/// Survey board seen from behind the hand: a sheet with an inked house plan over contours, an iron clamp, and a coral corner stake let into the right edge, lower than the board.
pub fn plan_asm() -> Asm {
    let mut a = Asm::default(); let o = vec3(-0.050, 0.085, -0.014); let zt = 0.0060; // paper top
    a.add(slab(&clip1(0.0, 0.0, 0.236, 0.316, 0.010, 0.034), &[], 0.009, 0.0025).at(o).pt(WOOD.hue(0xAD6E3C)));
    for y in [-0.09, 0.07] { a.add(bx(0.190, 0.014, 0.006, 0.002, -0.006, y, -0.006).at(o).pt(BATTEN)); }
    a.add(slab(&rrect(-0.0110, -0.0110, 0.203, 0.264, 0.002, 1), &[], 0.0012, 0.0).rz(0.012).at(o + Vec3::Z * 0.0046).pt(PAPER.hue(0xCDB98E))); a.add(slab(&rrect(-0.0110, -0.0090, 0.200, 0.262, 0.002, 1), &[], 0.0014, 0.0).at(o + Vec3::Z * (zt - 0.0007)).pt(PAPER));
    // a small house in plan: outer walls with a door gap, one inner wall, a stair, then the ground it stands on
    let ink = DRAWN; let mut m = MeshData::new(); let mut path = |p: &[(f32, f32)], w: f32| for q in pts(p).windows(2) { let c = vec2(-0.0130, 0.0); m.append(&line(q[0] + c, q[1] + c, w)); };
    path(&[(-0.0180, -0.0110), (-0.0660, -0.0110), (-0.0660, 0.0860), (0.0700, 0.0860), (0.0700, -0.0110), (0.0220, -0.0110)], 0.0082); path(&[(0.0090, 0.0820), (0.0090, 0.0380)], 0.0056); for i in 0..4 { let x = 0.0225 + 0.0115 * i as f32; path(&[(x, 0.0790), (x, 0.0530)], 0.0034); }
    for k in 0..3 { let p: Vec<(f32, f32)> = (0..=14).map(|i| { let x = -0.0800 + 0.1640 * i as f32 / 14.0; (x, -0.0560 - 0.0270 * k as f32 + 0.0105 * (x * 34.0 + 0.9 + 0.35 * k as f32).sin()) }).collect(); path(&p, 0.0038); }
    a.add(m.at(o + Vec3::Z * (zt + 0.0008)).pt(ink));
    // clamp
    a.add(bx(0.104, 0.028, 0.017, 0.0050, -0.006, 0.139, 0.0100).at(o).pt(IRON)); a.add(bx(0.074, 0.0085, 0.008, 0.0024, -0.006, 0.134, 0.0190).at(o).pt(CASE));
    // corner stake: its back is flush with the board, the lot mark is cut into the face
    let (w, x, z, top, neck) = (0.0270f32, 0.1230f32, 0.0190f32, 0.0560f32, -0.1700f32); let coral = CORAL; let at = |m: MeshData, y: f32, d: f32| m.at(o + vec3(x, y, z + d));
    a.add(at(block(w * 2.0, top - neck, w * 2.0, 0.0032), (top + neck) * 0.5, 0.0).pt(coral)); a.add(at(turn(&[(0.0, 0.0), (w * 1.36, 0.0), (w * 0.20, 0.0370), (0.0, 0.0370)], 0.0, 4).ry(PI * 0.25).rx(PI), neck + 0.0020, 0.0).pt(coral));
    a.add(at(block(w * 1.84, 0.0024, w * 1.84, 0.0), top + 0.0004, 0.0).pt(WOOD.hue(0xE9B98A))); for (i, h) in [0.0280f32, 0.0392, 0.0224, 0.0336].into_iter().enumerate() { a.add(at(block(0.0064, h, 0.0016, 0.0), top - 0.0660 + h * 0.5, w).at(vec3((i as f32 - 1.5) * 0.0108, 0.0, 0.0)).pt(ink)); } a.add(at(block(0.0440, 0.0046, 0.0018, 0.0), top - 0.0540, w).pt(ink));
    // two brass bands hold the stake; each ends in a tab screwed to the board
    for y in [-0.0400f32, -0.1300] { a.add(at(block(w * 2.0 + 0.0044, 0.0125, w * 2.0 + 0.0044, 0.0012), y, 0.0).pt(CASE)); a.add(bx(0.024, 0.0125, 0.0034, 0.0010, x - w - 0.0110, y, zt + 0.0012).at(o).pt(CASE)); a.add(turn(&[(0.0, 0.0), (0.0036, 0.0), (0.0030, 0.0018), (0.0, 0.0018)], 0.0, 8).rx(PI * 0.5).at(o + vec3(x - w - 0.0165, y, zt + 0.0028)).pt(ZINC)); }
    a
}

pub fn frag() -> Built { (frag_asm().done(0.06, 0.035, false), vec![]) }
pub fn frag_lods() -> Vec<(MeshData, f32)> { chain(frag().0, 0.45) }
/// Hexagonal cast drum on a rubber foot, nut-headed fuse, back lever, pull ring, amber telltale.
pub fn frag_asm() -> Asm {
    let mut a = Asm::default();
    // striker foot: rubber ring with lugs, steel plunger
    a.add(turn(&[(0.0, -0.058), (0.029, -0.058), (0.037, -0.050), (0.037, -0.038), (0.030, -0.034), (0.0, -0.034)], 0.002, 18).pt(RUBBER));
    for i in 0..6 { let t = i as f32 / 6.0 * TAU; a.add(bx(0.010, 0.017, 0.016, 0.002, 0.0, -0.047, 0.0345).ry(t).pt(IRON)); }
    a.add(turn(&[(0.0, -0.064), (0.017, -0.064), (0.017, -0.056), (0.0, -0.056)], 0.002, 12).pt(ZINC));
    // cast body, swelling upwards
    let swell = |p: Vec3| { let k = 0.93 + 0.10 * ((p.y + 0.036) / 0.062).clamp(0.0, 1.0); vec3(p.x * k, p.y, p.z * k) };
    a.add(poly_prism(6, 0.0385, 0.060, 0.005, 0.006).at(vec3(0.0, -0.006, 0.0)).warp(swell).pt(CAST));
    // waist strap with screw clamp
    a.add(poly_prism(6, 0.0405, 0.011, 0.0016, 0.006).at(vec3(0.0, 0.010, 0.0)).pt(CREAM));
    let sc = |m: MeshData| m.ry(-PI / 6.0); a.add(sc(bx(0.018, 0.016, 0.010, 0.002, 0.0, 0.010, 0.0385)).pt(ZINC)); a.add(sc(rod(0.0045, 0.026, 0.0008, 8).right().at(vec3(-0.013, 0.010, 0.0395))).pt(ZINC));
    // cast plates on the six flats, leaning with the swell
    for i in 0..6 { a.add(slab(&clip1(0.0, 0.0, 0.0215, 0.032, 0.002, 0.007), &[], 0.0044, 0.0014).rx(0.054).at(vec3(0.0, -0.014, 0.0325)).ry((i as f32 + 0.5) / 6.0 * TAU).pt(if i % 2 == 0 { IRON } else { CAST })); }
    // fuse head
    a.add(turn(&[(0.0, 0.022), (0.034, 0.022), (0.030, 0.031), (0.0, 0.031)], 0.0018, 16).pt(IRON)); a.add(turn(&[(0.0, 0.030), (0.0205, 0.030), (0.0205, 0.0395), (0.0, 0.0395)], 0.0, 16).pt(AMBER));
    a.add(band(0.0235, 0.0022, 0.0, 16).at(Vec3::Y * 0.0350).pt(IRON));
    a.add(poly_prism(6, 0.0235, 0.014, 0.0022, 0.0).at(vec3(0.0, 0.046, 0.0)).pt(ZINC));
    a.add(turn(&[(0.0, 0.052), (0.0165, 0.052), (0.0165, 0.064), (0.010, 0.071), (0.0, 0.071)], 0.002, 16).pt(CORAL));
    // lever over the head and down the back
    a.add(plate(&rnd(&[(0.013, 0.068, 0.0), (0.013, 0.0745, 0.002), (-0.026, 0.0745, 0.010), (-0.050, 0.044, 0.010), (-0.049, -0.026, 0.004), (-0.056, -0.034, 0.002), (-0.0515, -0.037, 0.001), (-0.0445, -0.027, 0.006), (-0.0455, 0.040, 0.010), (-0.024, 0.068, 0.006)], 3), &[], 0.017, 0.0014).pt(ZINC));
    a.add(plate(&rnd(&[(-0.0440, -0.018, 0.0), (-0.0440, 0.028, 0.0), (-0.0515, 0.028, 0.001), (-0.0515, -0.018, 0.001)], 1), &[], 0.0115, 0.001).pt(IRON));
    // pin and pull ring on the right
    a.add(rod(0.0032, 0.056, 0.0006, 8).right().at(vec3(-0.026, 0.047, 0.0)).pt(CASE)); a.add(hoop(0.0139, 0.0191, 0.0052, 0.0016, 20).rx(FRAC_PI_2).ry(FRAC_PI_2).rz(0.18).at(vec3(0.0315, 0.031, 0.0)).pt(CASE));
    a
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn store_sizes() { for (n, m) in [("wood", wood().0), ("brick", brick().0), ("metal", metal().0), ("plan", plan().0), ("frag", frag().0)] { let (a, b) = m.bounds(); println!("store {n} {} tris {a:?} {b:?}", m.tris()); assert!((1_500..=6_000).contains(&m.tris()), "{n} {}", m.tris()); } }
}
