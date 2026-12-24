//! WATER GAUGE: back piece made from the sight glass of a flood pump, on a slate frame with an enamel water staff. Our own design; fits any outfit.
//! Two meshes on the chest socket of `gear/backpack_*`: `gear/backpack_gauge` (frame, fittings, glass) and `gear/backpack_gauge_liquid` (the column).
//! Pack space: y up, +Z away from the back, origin where the packs have it. The column is a unit solid: `liquid(level, tilt)` gives its matrix.
//! The foot of the column always hides in the lower fitting and its surface in the window, so any level and tilt stay inside the glass.
use super::*;
use pal_core::mesh::tube;

/// Axis of the glass, bore radius of the liquid, foot of the column (inside the lower fitting), surface at level 0 and at level 1.
pub const AXIS: (f32, f32) = (-0.018, 0.086); pub const BORE: f32 = 0.0215; pub const FOOT: f32 = -0.288; pub const LOW: f32 = -0.250; pub const HIGH: f32 = 0.040;
/// Steepest surface, rise over run.
pub const STEEP: f32 = 0.55;
/// What everybody sees who may not know the wearer's shield.
pub const NEUTRAL: f32 = 0.66;

/// Matrix of `gear/backpack_gauge_liquid` in pack space. `level` 0..1; `tilt` = rise of the surface per metre towards +X and +Z (0 at rest).
/// Both are clamped, a value that is not a number counts as 0. Below `level` 0.005 the caller should not draw the column at all.
pub fn liquid(level: f32, tilt: Vec2) -> Mat4 {
    let ok = |v: f32| if v.is_finite() { v } else { 0.0 }; let t = vec2(ok(tilt.x), ok(tilt.y)).clamp_length_max(STEEP); let h = lerp(LOW, HIGH, saturate(ok(level))) - FOOT;
    Mat4::from_cols(vec4(1.0, t.x, 0.0, 0.0), vec4(0.0, h, 0.0, 0.0), vec4(0.0, t.y, 1.0, 0.0), vec4(AXIS.0, FOOT, AXIS.1, 1.0))
}

const FRAME: Pt = pt(Mat::MetalPainted, 0x3F454D, 0.24); const ENAMEL: Pt = pt(Mat::MetalPainted, 0xCDC6B4, 0.30); const MARK: Pt = pt(Mat::MetalPainted, 0x2B3A55, 0.12);
const COPPER: Pt = pt(Mat::MetalBare, 0x946C57, 0.30); const COPPER_DK: Pt = pt(Mat::MetalBare, 0x785A4D, 0.24); const PAD: Pt = pt(Mat::Fabric, 0x4A3B55, 0.08); const STRAP: Pt = pt(Mat::Leather, 0x483226, 0.18);
const TAP: Pt = pt(Mat::MetalPainted, 0xA55743, 0.26); const PANE: Pt = pt(Mat::Glass, 0xBFE3E0, 0.0);
const WATER: Pt = pt(Mat::Plastic, 0x2A8F88, 0.0).glow(8); const RIM: Pt = pt(Mat::Plastic, 0x74BDB3, 0.0).glow(12);

fn bx(w: f32, h: f32, d: f32, b: f32, x: f32, y: f32, z: f32) -> MeshData { block(w, h, d, b).at(vec3(x, y, z)) }
/// Turned solid, standing on the axis of the glass.
fn on_axis(p: &[(f32, f32)], b: f32, n: u32) -> MeshData { turn(p, b, n).at(vec3(AXIS.0, 0.0, AXIS.1)) }
/// Hexagon nut on the axis.
fn nut(r: f32, y: f32, h: f32) -> MeshData { slab(&ngon(0.0, 0.0, r, 6, 0.5), &[], h, 0.0016).rx(-std::f32::consts::FRAC_PI_2).at(vec3(AXIS.0, y, AXIS.1)) }
/// Screw head that looks out of the back.
fn head(x: f32, y: f32, z: f32, r: f32) -> MeshData { rod(r, r * 0.8, r * 0.22, 8).rx(std::f32::consts::FRAC_PI_2).at(vec3(x, y, z)) }

/// Everything with the glass.
pub fn asm() -> Asm { let mut a = body(); a.add(pane()); a }
/// The glass: its outer skin, so that the column behind it stays bright, and two narrow second coats that read as highlights from any side light.
pub fn pane() -> MeshData {
    let mut m = turn(&[(0.0238, -0.268), (0.0238, 0.056)], 0.0, 24); let fine = turn(&[(0.0241, -0.262), (0.0241, 0.050)], 0.0, 72); let v = fine.verts.clone();
    let mut lit = fine; lit.idx = lit.idx.chunks(3).filter(|t| { let c = (v[t[0] as usize].p() + v[t[1] as usize].p() + v[t[2] as usize].p()) / 3.0; let a = c.x.atan2(c.z).to_degrees(); (-46.0..-31.0).contains(&a) || (52.0..57.0).contains(&a) }).flatten().copied().collect(); m.append(&lit); m.at(vec3(AXIS.0, 0.0, AXIS.1)).pt(PANE)
}
/// Frame and fittings without the glass.
pub fn body() -> Asm {
    let mut a = Asm::default(); let (ax, az) = AXIS;
    // cushions towards the back, two straps that run over the shoulders like those of the packs
    for (y, h) in [(0.020f32, 0.076f32), (-0.108, 0.120), (-0.250, 0.110)] { a.add(slab(&rrect(0.0, y, 0.150, h, 0.020, 3), &[], 0.024, 0.008).at(Vec3::Z * 0.004).pt(PAD)); }
    for x in [-0.060f32, 0.060] { a.add(crate::items::ribbon(&[vec3(x, -0.030, 0.008), vec3(x, 0.052, 0.012), vec3(x * 1.02, 0.074, 0.002), vec3(x * 1.05, 0.074, -0.014), vec3(x * 1.08, 0.064, -0.026)], Vec3::X, 0.036, 0.007).pt(STRAP)); a.add(bx(0.046, 0.026, 0.008, 0.002, x, 0.030, 0.022).pt(COPPER_DK)); }
    // frame plate with one clipped corner and three lightening slots behind the glass, folded edges left and right
    let plate = [(-0.076f32, -0.330f32, 0.010f32), (0.076, -0.330, 0.010), (0.076, 0.066, 0.006), (0.044, 0.098, 0.006), (-0.076, 0.098, 0.010)]; let holes: Vec<Vec<Vec2>> = [-0.232f32, -0.112, 0.008].iter().map(|y| rrect(ax, *y, 0.026, 0.074, 0.012, 3)).collect();
    a.add(slab(&rnd(&plate, 3), &holes, 0.012, 0.003).at(Vec3::Z * 0.024).pt(FRAME)); for (x, y, h) in [(-0.0715f32, -0.116f32, 0.392f32), (0.0715, -0.136, 0.372)] { a.add(bx(0.009, h, 0.026, 0.003, x, y, 0.035).pt(FRAME)); }
    // enamel staff right of the glass: ten steps in two columns as on a harbour wall, a longer mark every fifth
    let sx = 0.044; a.add(slab(&rrect(sx, (LOW + HIGH) * 0.5, 0.040, HIGH - LOW + 0.030, 0.005, 2), &[], 0.007, 0.002).at(Vec3::Z * 0.041).pt(ENAMEL));
    for i in 0..=10 { let y = lerp(LOW, HIGH, i as f32 / 10.0); let w = if i % 5 == 0 { 0.034 } else { 0.012 }; a.add(bx(w, 0.0036, 0.003, 0.0006, sx - 0.017 + w * 0.5, y, 0.0452).pt(MARK)); if i < 10 && i % 2 == 0 { a.add(bx(0.013, 0.0245, 0.003, 0.0006, sx + 0.0085, y + 0.0148, 0.0452).pt(if i == 0 { TAP } else { MARK })); } }
    for y in [LOW - 0.009, HIGH + 0.009] { for x in [-0.013f32, 0.013] { a.add(head(sx + x, y, 0.0440, 0.0030).pt(COPPER_DK)); } }
    // lower fitting: cup with packing nut, drain cock with a red lever
    a.add(on_axis(&[(0.0, -0.346), (0.020, -0.346), (0.020, -0.334), (0.034, -0.322), (0.034, -0.292), (0.0295, -0.286), (0.0295, -0.262), (0.0245, -0.262), (0.0245, -0.300), (0.0, -0.300)], 0.0016, 24).pt(COPPER)); a.add(nut(0.0375, -0.306, 0.016).pt(COPPER_DK));
    a.add(rod(0.0105, 0.046, 0.0015, 14).rz(std::f32::consts::FRAC_PI_2).at(vec3(ax - 0.018, -0.318, az)).pt(COPPER)); a.add(rod(0.0155, 0.014, 0.002, 6).rz(std::f32::consts::FRAC_PI_2).at(vec3(ax - 0.036, -0.318, az)).pt(COPPER_DK));
    a.add(tube(&spline(&[vec3(ax - 0.060, -0.318, az), vec3(ax - 0.070, -0.319, az), vec3(ax - 0.076, -0.327, az), vec3(ax - 0.077, -0.343, az)], 4), &[0.0088], 12).pt(COPPER)); a.add(rod(0.0105, 0.010, 0.0015, 12).at(vec3(ax - 0.077, -0.350, az)).pt(COPPER_DK));
    a.add(rod(0.0055, 0.024, 0.001, 10).rx(std::f32::consts::FRAC_PI_2).at(vec3(ax - 0.043, -0.318, az + 0.010)).pt(COPPER_DK)); a.add(slab(&rnd(&[(-0.007, -0.008, 0.004), (0.007, -0.008, 0.004), (0.0055, 0.046, 0.004), (-0.0055, 0.046, 0.004)], 3), &[], 0.006, 0.0015).rz(0.35).at(vec3(ax - 0.043, -0.318, az + 0.030)).pt(TAP));
    // upper fitting: bonnet, packing nut, hand wheel on its spindle
    a.add(on_axis(&[(0.0245, 0.050), (0.0295, 0.050), (0.0295, 0.074), (0.034, 0.080), (0.034, 0.100), (0.022, 0.112), (0.014, 0.114), (0.014, 0.126), (0.0, 0.126), (0.0, 0.088), (0.0245, 0.088)], 0.0016, 24).pt(COPPER)); a.add(nut(0.0375, 0.088, 0.016).pt(COPPER_DK));
    a.add(rod(0.0048, 0.030, 0.001, 10).at(vec3(ax, 0.124, az)).pt(COPPER_DK)); let hub = vec3(ax, 0.147, az); a.add(rod(0.0095, 0.009, 0.0015, 12).at(hub - Vec3::Y * 0.0045).pt(TAP));
    let wheel: Vec<Vec3> = (0..=20).map(|i| { let t = i as f32 / 20.0 * std::f32::consts::TAU; hub + vec3(t.cos() * 0.027, 0.0, t.sin() * 0.027) }).collect(); a.add(tube(&wheel, &[0.0042], 8).pt(TAP)); for i in 0..5 { a.add(rod(0.0030, 0.025, 0.0, 6).rz(-std::f32::consts::FRAC_PI_2).ry(i as f32 * std::f32::consts::TAU / 5.0).at(hub).pt(TAP)); }
    // equalising pipe: out of the bonnet, down the right edge of the frame, back into the cup
    let px = 0.082; a.add(tube(&spline(&[vec3(ax + 0.028, 0.090, az), vec3(px - 0.022, 0.090, az - 0.004), vec3(px - 0.004, 0.084, az - 0.014), vec3(px, 0.066, az - 0.022), vec3(px, -0.100, az - 0.024), vec3(px, -0.286, az - 0.022), vec3(px - 0.004, -0.304, az - 0.014), vec3(px - 0.022, -0.311, az - 0.004), vec3(ax + 0.028, -0.311, az)], 4), &[0.0068], 12).pt(COPPER));
    for y in [0.052f32, -0.110, -0.272] { a.add(rod(0.0098, 0.013, 0.0018, 6).at(vec3(px, y - 0.0065, az - 0.0235)).pt(COPPER_DK)); } for y in [-0.030f32, -0.190] { a.add(bx(0.022, 0.014, 0.034, 0.002, px - 0.006, y, 0.053).pt(FRAME)); a.add(head(px - 0.006, y, 0.070, 0.0036).pt(COPPER_DK)); }
    // guard: four rods round the glass, three hoops, brackets to the frame
    for i in 0..4 { let t = (i as f32 + 0.5) * std::f32::consts::FRAC_PI_2; let p = vec3(ax + t.cos() * 0.0335, 0.0, az + t.sin() * 0.0335); a.add(rod(0.0030, 0.372, 0.0, 8).at(p - Vec3::Y * 0.292).pt(FRAME)); }
    for y in [-0.176f32, -0.036] { a.add(hoop(0.0305, 0.0372, 0.009, 0.0012, 24).at(vec3(ax, y, az)).pt(FRAME)); a.add(bx(0.024, 0.012, 0.024, 0.002, ax, y, 0.040).pt(FRAME)); }
    for y in [-0.318f32, 0.094] { a.add(bx(0.036, 0.026, 0.030, 0.003, ax, y, 0.041).pt(FRAME)); }
    for (x, y) in [(-0.060f32, -0.312f32), (0.060, -0.318), (-0.060, 0.080), (0.040, 0.076)] { a.add(head(x, y, 0.0300, 0.0050).pt(COPPER_DK)); }
    a
}
pub fn build() -> Built { (asm().done(0.10, 0.07, false), vec![]) }
/// Unit column: foot at y 0, surface at y 1, with a brighter rim where the surface meets the glass.
pub fn build_liquid() -> Built {
    let mut m = turn(&[(0.0, 0.0), (BORE, 0.0), (BORE, 0.975)], 0.0, 24).pt(WATER); m.append(&turn(&[(BORE, 0.975), (BORE, 1.0), (0.0, 1.0)], 0.0, 24).pt(RIM)); (m, vec![])
}

#[cfg(test)]
mod tests {
    use super::*;
    /// `cargo test --release -p pal_gear --lib gauge -- --include-ignored`
    #[test]
    #[ignore = "writes shots/pal_gear/gauge.png, without the pane: the preview has no blending"]
    fn gauge_picture() {
        use pal_preview::*; let matte = |m: MeshData| m.map(|v| if v.mat == Mat::MetalBare as u8 { v.mat = Mat::GunPolymer as u8 }); let mut frame = matte(build().0); let v = frame.verts.clone(); frame.idx = frame.idx.chunks(3).filter(|t| v[t[0] as usize].mat != Mat::Glass as u8).flatten().copied().collect(); let c = vec3(0.0, -0.10, 0.05); let mut o = Image::new(1800, 1500);
        let shot = |level: f32, tilt: Vec2, dir: Vec3, t: Vec3, k: f32, size: (u32, u32)| { let l = build_liquid().0.map(|v| { let n = liquid(level, tilt).transform_point3(v.p()); v.pos = n.into(); }); render(&[l, frame.clone()], &Shot { eye: t + dir.normalize() * k, target: t, fov_deg: 14.0, size, ground: false, transparent: false }) };
        for (i, (l, t, d)) in [(1.0, Vec2::ZERO, vec3(0.0, 0.05, 1.0)), (NEUTRAL, vec2(0.5, 0.0), vec3(0.75, 0.25, 1.0)), (0.25, vec2(-0.4, 0.3), vec3(-0.8, 0.3, 0.8))].into_iter().enumerate() { o.blit(&shot(l, t, d, c, 2.9, (600, 800)), i as u32 * 600, 0); }
        o.blit(&shot(1.0, Vec2::ZERO, vec3(0.5, 0.5, 1.0), vec3(0.0, 0.07, 0.07), 1.25, (600, 700)), 0, 800); o.blit(&shot(0.05, vec2(0.55, 0.0), vec3(-0.5, 0.2, 1.0), vec3(-0.02, -0.29, 0.07), 1.25, (600, 700)), 600, 800); o.blit(&shot(NEUTRAL, Vec2::ZERO, vec3(1.0, 0.1, 0.0), c, 2.9, (600, 700)), 1200, 800);
        o.save_png("../../shots/pal_gear/gauge.png").expect("saved");
    }
    #[test]
    fn gauge_keeps_its_water() {
        let m = build().0; let (lo, hi) = m.bounds(); println!("gauge tris {} liquid {} lo {lo:?} hi {hi:?}", m.tris(), build_liquid().0.tris()); let l: Vec<usize> = crate::tk::part_lods(&m).iter().map(|l| l.0.tris()).collect(); println!("lods {l:?}");
        assert!((3_000..=15_000).contains(&m.tris()), "{}", m.tris()); assert!(lo.x > -0.13 && hi.x < 0.13 && lo.y > -0.37 && hi.y < 0.17 && hi.z < 0.15, "{lo:?} {hi:?}");
        for level in [-1.0, 0.0, 0.5, 1.0, 9.0, f32::NAN] { for t in [Vec2::ZERO, vec2(3.0, -3.0), vec2(-0.55, 0.0), vec2(f32::NAN, f32::INFINITY)] { let k = liquid(level, t); for v in &build_liquid().0.verts { let p = k.transform_point3(v.p()); let r = vec2(p.x - AXIS.0, p.z - AXIS.1).length();
            assert!(p.is_finite() && r <= BORE + 1e-4, "{level} {t:?}"); if v.p().y < 0.5 { assert!(p.y < -0.262, "the foot shows: {} at {level} {t:?}", p.y) } else { assert!(p.y > -0.264 && p.y < 0.088, "the surface leaves the glass: {} at {level} {t:?}", p.y) } } } }
    }
}
