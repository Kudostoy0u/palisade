//! Roller-locked 9 mm submachine gun: pressed steel receiver with the cocking tube over the barrel, drum rear sight, ringed front sight, slim checkered
//! handguard, curved 30-round magazine and a butt plate on two rails, drawn out. The plain gun without a suppressor.
//! Real size: 680 mm with the stock out, 340 mm between the sights. Side outlines were measured on one side photo and stay in its units, `U` metres each:
//! (along the gun, down, corner radius). Details of the left side come from a second photo, taken at an angle.
use super::tactical_shotgun::{cast, digits, poly, slabbed, steps};
use super::*;
use pal_core::math::sdf::*;
use std::f32::consts::FRAC_PI_2;

const U: f32 = 0.000_595;
/// Photo position of the palm, the origin of every gun.
const PALM: (f32, f32) = (545.0, 322.0);
const fn fw(px: f32) -> f32 { (px - PALM.0) * U }
const fn up(py: f32) -> f32 { (PALM.1 - py) * U }
const BORE: f32 = up(162.5); const MUZZLE: f32 = fw(1200.0); const SIGHT: f32 = up(68.0); const SIGHT_F: f32 = -0.0004;
/// Axis of the cocking tube and of the bolt.
const TUBE: f32 = up(116.5); const BOLT: f32 = up(131.0);
/// Half widths, ESTIMATES from the published overall width of about 50 mm; no photo from above or from the front was found. Receiver, lower lip and stock rails,
/// grip housing, magazine well, magazine, handguard.
const HX: f32 = 0.0168; const LIP: f32 = 0.0182; const RAIL: f32 = 0.0200; const LX: f32 = 0.0160; const WX: f32 = 0.0146; const MX: f32 = 0.0110; const GX: f32 = 0.0192;
/// Ejection port on the right (rear, front, top, bottom) in photo units.
const PORT: (f32, f32, f32, f32) = (708.0, 773.0, 111.0, 142.0);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, up(191.0), fw(970.0)), eject: g(0.0140, up(131.0), fw(740.0)), mag: g(0.0, up(262.0), fw(786.0)), sight: g(0.0, SIGHT, SIGHT_F) };

// Shared finishes of docs/ART_BIBLE.md section 7: 1 dark steel, 3 bare steel (bolt), 4 black polymer, 8 rubber, 9 brass.
const STEEL: Pt = pt(Mat::MetalPainted, 0x42464B, 0.16); const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.30); const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.14); const RUBBER: Pt = pt(Mat::Rubber, 0x282A2C, 0.0); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.0);

type Out = &'static [(f32, f32, f32)];
/// Receiver below the cocking tube.
const RECV: Out = &[(496.0, 118.0, 0.0), (868.0, 118.0, 4.0), (874.0, 130.0, 4.0), (874.0, 186.0, 4.0), (866.0, 196.0, 5.0), (818.0, 196.0, 5.0), (806.0, 184.0, 3.0), (496.0, 184.0, 0.0)];
const WELL: Out = &[(730.0, 180.0, 0.0), (812.0, 180.0, 0.0), (814.0, 231.0, 4.0), (819.0, 239.0, 1.0), (755.0, 264.0, 1.0), (745.0, 262.0, 1.0)];
const WELL_PANEL: Out = &[(752.0, 200.0, 4.0), (758.0, 196.0, 4.0), (796.0, 196.0, 5.0), (800.0, 201.0, 4.0), (800.0, 222.0, 5.0), (767.0, 236.0, 6.0), (760.0, 233.0, 5.0)];
const WELL_LIP: Out = &[(752.5, 255.0, 1.0), (815.0, 231.0, 1.0), (820.0, 239.0, 1.0), (755.0, 265.0, 1.0)];
/// Mouth of the well: the magazine and a little air, open below.
const MOUTH: Out = &[(741.0, 190.0, 0.0), (802.5, 190.0, 0.0), (809.5, 236.0, 0.0), (822.0, 290.0, 0.0), (763.0, 290.0, 0.0)];
/// Grip housing and grip in one moulding.
const LOWER: Out = &[(494.0, 180.0, 1.0), (736.0, 180.0, 1.0), (753.0, 262.0, 2.0), (747.0, 267.0, 2.0), (618.0, 267.0, 2.0), (609.0, 273.0, 6.0), (598.0, 297.0, 10.0), (597.0, 307.0, 8.0), (603.0, 317.0, 3.0), (597.0, 322.0, 6.0), (585.0, 328.0, 8.0), (569.0, 358.0, 20.0), (548.0, 403.0, 10.0), (544.0, 421.0, 4.0), (537.0, 424.5, 4.0), (511.0, 411.0, 10.0),
    (464.0, 384.0, 3.0), (463.0, 377.0, 4.0), (481.0, 350.0, 20.0), (520.0, 291.0, 30.0), (533.5, 266.0, 14.0), (533.0, 247.0, 12.0), (521.0, 230.0, 12.0), (508.0, 226.0, 10.0), (493.0, 218.0, 6.0), (490.0, 214.0, 2.0)];
const BOW: Out = &[(578.0, 312.0, 0.0), (605.0, 316.0, 6.0), (620.5, 331.0, 8.0), (675.0, 333.0, 12.0), (690.0, 326.0, 12.0), (709.0, 279.0, 5.0), (719.0, 270.0, 3.0), (719.0, 252.0, 0.0), (578.0, 252.0, 0.0)];
const BOW_HOLE: Out = &[(590.0, 299.0, 0.0), (599.0, 309.0, 6.0), (622.0, 326.5, 7.0), (673.0, 328.0, 9.0), (684.0, 321.0, 9.0), (700.0, 278.0, 7.0), (694.0, 262.0, 2.0), (590.0, 262.0, 0.0)];
const TRIGGER: Out = &[(629.0, 262.0, 0.0), (631.0, 300.0, 16.0), (637.0, 311.0, 9.0), (647.0, 319.0, 2.0), (651.0, 316.0, 2.0), (640.0, 299.0, 12.0), (639.5, 283.0, 12.0), (646.0, 271.0, 8.0), (656.0, 262.0, 0.0)];
const PADDLE: Out = &[(733.0, 258.0, 0.0), (733.0, 275.0, 3.0), (727.0, 286.0, 3.0), (727.5, 292.0, 2.0), (735.0, 292.5, 2.0), (739.5, 280.0, 4.0), (742.0, 266.0, 1.0), (742.0, 258.0, 0.0)];
const MAG: Out = &[(745.0, 200.0, 2.0), (799.0, 200.0, 2.0), (811.0, 245.0, 60.0), (824.0, 310.0, 60.0), (839.0, 352.0, 60.0), (857.0, 402.0, 60.0), (871.0, 432.0, 60.0), (888.0, 468.0, 20.0), (894.0, 480.0, 1.0), (849.0, 503.0, 1.0), (841.0, 488.0, 20.0), (829.5, 466.0, 60.0), (805.0, 416.0, 60.0), (794.0, 391.0, 60.0), (781.0, 358.0, 60.0), (766.0, 302.0, 60.0), (757.0, 262.0, 60.0)];
const MAG_RIB: Out = &[(787.0, 200.0, 0.0), (791.0, 200.0, 0.0), (802.0, 247.0, 60.0), (814.0, 306.0, 60.0), (832.0, 361.0, 60.0), (848.0, 404.0, 60.0), (865.0, 440.0, 60.0), (883.0, 479.0, 1.0), (877.0, 482.0, 1.0), (858.0, 442.0, 60.0), (841.0, 406.0, 60.0), (825.0, 363.0, 60.0), (807.5, 308.0, 60.0), (796.0, 250.0, 60.0)];
const MAG_FLOOR: Out = &[(847.5, 499.0, 2.0), (892.0, 475.5, 2.0), (896.5, 481.0, 2.0), (895.0, 484.5, 1.5), (854.0, 508.0, 2.0), (850.5, 505.0, 2.0)];
/// End cap that locks the stock: sloped hump over a square collar, lever below, bracket with the rear pin.
const HUMP: Out = &[(413.0, 150.0, 0.0), (413.0, 141.0, 3.0), (437.0, 95.0, 6.0), (494.0, 94.0, 3.0), (498.0, 99.0, 3.0), (498.0, 150.0, 0.0)];
const COLLAR: Out = &[(412.0, 147.0, 3.0), (498.0, 145.5, 3.0), (499.0, 181.0, 2.0), (438.0, 184.0, 2.0), (412.0, 184.0, 3.0)];
const BRACKET: Out = &[(436.0, 178.0, 0.0), (500.0, 178.0, 0.0), (500.0, 210.0, 2.0), (491.0, 217.0, 3.0), (437.0, 217.0, 2.0)];
const LOCK: Out = &[(403.0, 180.0, 0.0), (432.0, 180.0, 0.0), (437.0, 213.0, 6.0), (428.0, 226.0, 8.0), (415.0, 227.0, 9.0), (405.0, 218.0, 9.0)];
const BRIDGE: Out = &[(371.0, 154.0, 1.0), (378.0, 144.0, 5.0), (390.0, 140.0, 6.0), (416.0, 139.0, 0.0), (416.0, 154.0, 0.0)];
const BUTT: Out = &[(67.0, 150.0, 20.0), (68.5, 133.0, 5.0), (80.0, 124.0, 9.0), (89.0, 121.0, 9.0), (108.0, 128.0, 10.0), (133.0, 134.0, 5.0), (142.0, 153.0, 3.0), (142.0, 183.0, 3.0), (128.0, 190.0, 14.0), (111.0, 208.0, 18.0), (104.0, 232.0, 40.0), (97.0, 276.0, 40.0), (92.0, 298.0, 14.0), (83.0, 315.0, 12.0), (70.0, 319.0, 9.0), (58.0, 306.0, 10.0), (55.5, 292.0, 10.0), (66.0, 258.0, 40.0), (69.5, 210.0, 40.0)];
const GUARD_HAND: Out = &[(871.0, 122.0, 1.0), (1112.0, 121.5, 3.0), (1117.0, 128.0, 4.0), (1116.0, 160.0, 8.0), (1108.0, 188.0, 4.0), (1085.0, 190.0, 2.0), (878.0, 191.5, 2.0), (871.0, 186.0, 3.0)];
const EAR: Out = &[(512.5, 94.0, 0.0), (513.0, 84.0, 6.0), (518.0, 72.0, 9.0), (529.0, 65.5, 9.0), (541.0, 65.5, 1.0), (541.0, 80.0, 3.0), (559.0, 90.0, 1.0), (566.0, 94.0, 0.0)];
const SEAT: Out = &[(509.0, 100.0, 0.0), (512.0, 91.0, 2.0), (564.0, 90.0, 3.0), (573.0, 97.0, 2.0), (573.0, 100.0, 0.0)];
const SELECTOR: Out = &[(581.0, 197.0, 4.0), (585.0, 191.0, 4.0), (593.0, 192.5, 5.0), (621.0, 211.0, 10.0), (624.0, 225.0, 9.0), (614.0, 239.0, 10.0), (600.0, 235.0, 10.0), (594.0, 220.0, 12.0), (589.0, 204.0, 12.0)];
/// Pins through the grip housing: (along, down, radius of the head).
const PINS: [(f32, f32, f32); 3] = [(469.0, 200.5, 7.5), (735.5, 224.5, 8.5), (735.5, 253.0, 6.5)];
fn px(o: Out, n: u32) -> Vec<Vec2> { rnd(&o.iter().map(|p| (fw(p.0), up(p.1), p.2 * U)).collect::<Vec<_>>(), n) }
/// Smooth line through the points of `o`; those with a radius under `sharp` stay corners.
fn curve(o: Out, sharp: f32, n: u32) -> Vec<Vec2> { super::burst_rifle::smooth(&o.iter().map(|p| (vec2(fw(p.0), up(p.1)), p.2 < sharp)).collect::<Vec<_>>(), n) }

pub fn build() -> Built { finish(asm()) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
pub fn groups() -> [(&'static str, Asm); 5] { parts(true) }
/// Own LOD chain, reduced from the gun without its small parts. In the far step the magazine keeps a finer limit than the rest, or its curve becomes two straight pieces.
pub fn lods() -> Vec<(MeshData, f32)> {
    let (mut a, mut rest, mut mag) = (Asm::default(), Asm::default(), Asm::default()); for (n, g) in parts(false) { (if n == "mag" { &mut mag } else { &mut rest }).add(g.0.clone()); a.add(g.0); }
    let mut v = steps(build().0, &a.0, (0.0110, 0.00090), (0.0260, 0.00260)); let mut far = Asm::default(); far.add(reduce(&rest.0, 0.0260, 0.00260)); far.add(reduce(&mag.0, 0.0260, 0.00070)); if let Some(l) = v.last_mut() { l.0 = bake(grade(far.0, 0.12), 48, 0.06, false) } v
}
/// Parts sorted by what moves, all in gun space at rest, bolt closed, stock out. `fine` adds what only shows up close.
fn parts(fine: bool) -> [(&'static str, Asm); 5] {
    let (mut a, mut b, mut h, mut m, mut t) = (Asm::default(), Asm::default(), Asm::default(), Asm::default(), Asm::default());
    receiver(&mut a, fine); lower(&mut a, fine); stock(&mut a, fine); handguard(&mut a, fine); front(&mut a, fine); rear_sight(&mut a, fine);
    bolt(&mut b, fine); handle(&mut h, fine); magazine(&mut m, fine); t.add(plate(&px(TRIGGER, 4), &[], 0.0078, 0.0016).pt(STEEL));
    [("body", a), ("bolt", b), ("handle", h), ("mag", m), ("trigger", t)]
}
/// Where the hand takes the cocking handle: the middle of its knob, folded out to the left.
const KNOB: Vec3 = g(-0.0225, TUBE + 0.0062, fw(978.0));
/// Travels of bolt and handle: as far as port and slot let them, not measured on a real one. The magazine leaves along its upper part.
pub const PARTS: &[Part] = &[
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: S.eject, axis: Vec3::Z, travel: 0.060, hand: None },
    Part { name: "handle", motion: Motion::Slide, moves: Moves::Reload, pivot: KNOB, axis: Vec3::Z, travel: 0.039, hand: Some(g(-0.0225, TUBE + 0.0136, fw(978.0))) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: g(0.0, -0.978_15, 0.207_91), travel: 0.21, hand: Some(g(-MX, up(400.0), fw(822.0))) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, up(262.0), fw(642.0)), axis: Vec3::NEG_X, travel: 0.20, hand: None },
];

/// Head of a cross pin on the wall at `x`: washer, recess and slotted core.
fn cup(x: f32, r: f32, h: f32, at: (f32, f32)) -> MeshData { turn(&[(0.0, -0.0010), (r, -0.0010), (r, h), (r * 0.74, h), (r * 0.64, h - 0.0012), (r * 0.42, h - 0.0012), (r * 0.42, h - 0.0003), (0.0, h - 0.0003)], 0.0, 12).rz(-x.signum() * FRAC_PI_2).go(x, up(at.1), fw(at.0)) }
fn knob(r: f32, h: f32) -> MeshData { turn(&[(0.0, -0.0010), (r, -0.0010), (r, h * 0.5), (r * 0.72, h), (0.0, h)], 0.0, 10) }

/// Pressed steel receiver: round tube on top, bulged side wall, the long channel in which the stock rails run, a lip below it; smooth and full round the chamber.
fn receiver(a: &mut Asm, fine: bool) {
    let (o, w, mouth) = (px(RECV, 4), px(WELL, 3), px(MOUTH, 1));
    a.add(cast("smg receiver", vec3(-0.0215, up(204.0), fw(490.0)), vec3(0.0215, up(94.0), fw(918.0)), 0.0013, 0.00028, |x, y, f| {
        let full = smoothstep(fw(772.0), fw(779.0), f); let q = 322.0 - y / U; // photo row
        let wall = lerp(0.0118, HX, smoothstep(119.0, 133.0, q)); let channel = smoothstep(146.0, 148.5, q) * (1.0 - smoothstep(162.0, 164.5, q)); let lip = smoothstep(162.0, 164.5, q) * (LIP - HX);
        let ribbed = wall - 0.0026 * channel + lip - 0.0014 * smoothstep(176.0, 184.0, q); let chamber = wall + 0.0008 * smoothstep(135.0, 160.0, q) - 0.0050 * smoothstep(180.0, 197.0, q);
        let body = slabbed(poly(vec2(f, y), &o), x, lerp(ribbed, chamber, full), 0.0018) * 0.9;
        let tube = (vec2(x, y - TUBE).length() - 0.0107).max(fw(497.0) - f).max(f - fw(911.0)); let mut d = su(tube, body, 0.0012);
        let bore = (vec2(x, y - BOLT).length() - 0.0108).max(x.abs() - wall + 0.0022).max(fw(600.0) - f).max(f - fw(786.0)); d = ss(d, bore, 0.0006);
        let port = rbox(vec3(f, y, 0.0), vec3(fw((PORT.0 + PORT.1) * 0.5), up((PORT.2 + PORT.3) * 0.5), 0.0), vec3((PORT.1 - PORT.0) * 0.5 * U, (PORT.3 - PORT.2) * 0.5 * U, 1.0), 0.0050); ss(d, port.max(0.0040 - x), 0.0008)
    }).pt(STEEL));
    a.add(cast("smg well", vec3(-0.0185, up(268.0), fw(727.0)), vec3(0.0185, up(177.0), fw(823.0)), 0.0012, 0.00022, |x, y, f| { let q = vec2(f, y); let d = slabbed(poly(q, &w), x, WX, 0.0022); ss(d, slabbed(poly(q, &mouth), x, MX + 0.0007, 0.0012), 0.0004) }).pt(STEEL));
    for s in [-1.0f32, 1.0] { a.add(plate(&px(WELL_LIP, 2), &[], 0.0028, 0.0010).go(s * (WX + 0.0003), 0.0, 0.0).pt(STEEL)); a.add(cup(s * (HX + 0.0004), 8.0 * U, 0.0014, (804.0, 157.0)).pt(STEEL)); }
    if !fine { return }
    let frame = rnd(&[(fw(747.0), up(190.0), 0.003), (fw(805.0), up(190.0), 0.003), (fw(805.5), up(226.0), 0.003), (fw(757.0), up(245.0), 0.003)], 3);
    for s in [-1.0f32, 1.0] { a.add(plate(&frame, &[px(WELL_PANEL, 3)], 0.0024, 0.0007).go(s * (WX + 0.0002), 0.0, 0.0).pt(STEEL));
        // the four notches for a scope mount, pressed out of the tube; spot weld and drain hole beside the chamber
        for (f0, f1) in [(670.0, 698.0), (788.0, 832.0)] { a.add(block(0.0032, 11.0 * U, (f1 - f0) * U, 0.0010).go(s * 0.0100, up(113.0), fw((f0 + f1) * 0.5)).pt(STEEL)); }
        a.add(knob(4.4 * U, 0.0006).rz(-s * FRAC_PI_2).go(s * HX, up(136.0), fw(855.0)).pt(STEEL)); a.add(rod(5.0 * U, 0.0012, 0.0, 12).rz(-s * FRAC_PI_2).go(s * (HX - 0.0002), up(177.0), fw(858.0)).pt(RUBBER)); }
    for (c, l) in [(684.0, 30.0), (812.0, 44.0)] { a.add(block(0.0100, 0.0030, l * U, 0.0010).go(0.0, up(97.5), fw(c)).pt(STEEL)); }
    a.add(digits(HX + 0.0009, vec2(fw(812.0), up(181.0)), &[4, 7, 0, 1, 7, 4]).pt(BARE));
}
/// Grip housing and grip: flat walls above the seam, a rounded swelling handle below it. Trigger guard, fire selector, magazine paddle, cross pins.
fn lower(a: &mut Asm, fine: bool) {
    let o = curve(LOWER, 2.5, 3);
    a.add(cast("smg lower", vec3(-0.0205, up(430.0), fw(458.0)), vec3(0.0205, up(177.0), fw(758.0)), 0.0014, 0.00034, |x, y, f| {
        let seam = up(262.0) + 36.0 * U * smoothstep(fw(548.0), fw(512.0), f); let grip = smoothstep(seam + 0.0008, seam - 0.0014, y);
        let t = (322.0 - y / U - 262.0) / 160.0; let swell = 0.0146 + 0.0016 * (-((t - 0.45) / 0.28).powi(2)).exp() + 0.0012 * smoothstep(0.80, 1.0, t);
        slabbed(poly(vec2(f, y), &o), x, lerp(LX, swell, grip), lerp(0.0032, 0.0100, grip)) * 0.92 }).pt(BLACK));
    let n = if fine { 4 } else { 2 }; a.add(plate(&px(BOW, n), &[px(BOW_HOLE, n)], 0.0150, 0.0012).pt(BLACK)); a.add(plate(&px(PADDLE, 3), &[], 0.0100, 0.0014).pt(STEEL));
    for s in [-1.0f32, 1.0] { for (i, p) in PINS.iter().enumerate() { a.add(cup(s * if i == 0 { 0.0152 } else { LX }, p.2 * U, 0.0014, (p.0, p.1)).pt(STEEL)); } }
    a.add(plate(&px(SELECTOR, 4), &[], 0.0030, 0.0010).go(LX, 0.0, 0.0).pt(STEEL));
    a.add(knob(12.0 * U, 0.0034).rz(FRAC_PI_2).go(-LX, up(222.0), fw(609.0)).pt(STEEL)); a.add(beam(g(-LX - 0.0026, up(218.0), fw(606.0)), g(-LX - 0.0062, up(196.0), fw(579.0)), 0.0044, 0.0062).pt(STEEL));
}
/// Bar from `p` to `q`, `w` across the gun, `h` high.
fn beam(p: Vec3, q: Vec3, w: f32, h: f32) -> MeshData { let d = q - p; let l = d.length(); let r = Quat::from_rotation_arc(Vec3::Z, d.normalize_or(Vec3::Z)); block(w, h, l, 0.0014).transform(Mat4::from_rotation_translation(r, (p + q) * 0.5)) }
/// Butt plate on two grooved rails, held in the square collar of the end cap.
fn stock(a: &mut Asm, fine: bool) {
    let (h, c) = (px(HUMP, 4), px(COLLAR, 3));
    a.add(cast("smg cap", vec3(-0.0265, up(188.0), fw(407.0)), vec3(0.0265, up(91.0), fw(503.0)), 0.0013, 0.00030, |x, y, f| {
        let q = 322.0 - y / U; let hump = slabbed(poly(vec2(f, y), &h), x, lerp(0.0112, 0.0172, smoothstep(95.0, 128.0, q)), 0.0050) * 0.88; let collar = slabbed(poly(vec2(f, y), &c), x, RAIL + 0.0042, 0.0022);
        let dent = rbox(vec3(x.abs(), y, f), vec3(0.0200, up(120.0), fw(472.0)), vec3(0.0062, 13.0 * U, 18.0 * U), 0.002); su(ss(hump, dent, 0.0016), collar, 0.0010) }).pt(STEEL));
    a.add(plate(&px(BRACKET, 3), &[], 0.0300, 0.0014).pt(STEEL)); a.add(plate(&px(LOCK, 4), &[], 0.0190, 0.0018).pt(STEEL)); a.add(plate(&px(BRIDGE, 3), &[], RAIL * 2.0, 0.0020).pt(STEEL));
    let (r, f) = (108.0, 440.0); let strip = |y0: f32, y1: f32| rrect(fw((r + f) * 0.5), up((y0 + y1) * 0.5), (f - r) * U, (y1 - y0) * U, 0.0008, 1);
    for s in [-1.0f32, 1.0] { a.add(plate(&strip(155.0, 182.0), &[], 0.0034, 0.0004).go(s * (RAIL - 0.0008), 0.0, 0.0).pt(STEEL)); if fine { for (y0, y1) in [(153.0, 160.0), (177.0, 184.0)] { a.add(plate(&strip(y0, y1), &[], 0.0060, 0.0009).go(s * RAIL, 0.0, 0.0).pt(STEEL)); } } else { a.add(plate(&strip(153.0, 184.0), &[], 0.0056, 0.0).go(s * RAIL, 0.0, 0.0).pt(STEEL)); } }
    let b = curve(BUTT, 4.0, 3);
    a.add(cast("smg butt", vec3(-0.0270, up(323.0), fw(52.0)), vec3(0.0270, up(118.0), fw(146.0)), 0.0012, 0.00030, |x, y, f| {
        let q = 322.0 - y / U; let hx = lerp(0.0246, 0.0162, smoothstep(170.0, 262.0, q)) - 0.0050 * smoothstep(146.0, 122.0, q); let d = slabbed(poly(vec2(f, y), &b), x, hx, 0.0072) * 0.92;
        let eye = vec2(f - fw(127.0), y - up(146.0)).length() - 6.5 * U; let hollow = rbox(vec3(x, y, f), vec3(0.0, up(172.0), fw(150.0)), vec3(0.0148, 0.0300, 0.0190), 0.006); ss(ss(d, eye, 0.0012), hollow, 0.0020) }).pt(BLACK));
}
/// Slim handguard: a checkered field above and one below, a smooth hollow along the middle, a pocket for its pin at the front.
fn handguard(a: &mut Asm, fine: bool) {
    let o = px(GUARD_HAND, 4);
    a.add(cast("smg handguard", vec3(-0.0215, up(196.0), fw(867.0)), vec3(0.0215, up(118.0), fw(1121.0)), 0.0013, 0.00024, |x, y, f| {
        let q = 322.0 - y / U; let mid = smoothstep(fw(885.0), fw(888.0), f) * smoothstep(fw(1084.0), fw(1081.0), f); let hollow = 0.0024 * smoothstep(149.5, 153.0, q) * smoothstep(170.0, 166.5, q);
        let hx = GX - 0.0040 * smoothstep(140.0, 121.0, q) - 0.0062 * smoothstep(166.0, 192.0, q).powi(2) - (hollow + 0.0007 * (1.0 - smoothstep(126.0, 129.0, q) * smoothstep(188.0, 185.0, q))) * mid - 0.0009 * smoothstep(0.0012, 0.0006, (f - fw(884.0)).abs());
        let d = slabbed(poly(vec2(f, y), &o), x, hx, 0.0046); let pocket = rbox(vec3(x.abs(), y, f), vec3(GX + 0.0010, up(138.0), fw(1101.0)), vec3(0.0036, 12.0 * U, 12.0 * U), 0.003);
        ss(d, pocket, 0.0008) * 0.88 }).pt(BLACK));
    for s in [-1.0f32, 1.0] { a.add(cup(s * (GX - 0.0030), 7.0 * U, 0.0022, (1101.0, 138.0)).pt(STEEL)); }
    a.add(cast("smg cocking tube", vec3(-0.0115, TUBE - 0.0115, fw(903.0)), vec3(0.0115, TUBE + 0.0115, fw(1086.0)), 0.0010, 0.00018, |x, y, f| {
        let r = vec2(x, y - TUBE).length(); let d = (r - 0.0098).max(fw(905.0) - f).max(f - fw(1084.0)); let slot = rbox(vec3(x, y, f), vec3(-0.0100, TUBE + 0.0014, fw(981.0)), vec3(0.0080, 0.0031, 71.0 * U), 0.0025); let notch = rbox(vec3(x, y, f), vec3(-0.0085, TUBE + 0.0050, fw(918.0)), vec3(0.0060, 0.0050, 6.5 * U), 0.002);
        ss(ss(d, (r - 0.0076).max(f - fw(1070.0)), 0.0004), su(slot, notch, 0.002), 0.0005) }).pt(STEEL));
    let _ = fine;
}
/// Barrel with its three lugs, the sight block round it, the cap of the cocking tube and the ring with the post.
fn front(a: &mut Asm, fine: bool) {
    let z = |p: f32| (p - 1080.0) * U; let n = if fine { 24 } else { 14 };
    a.add(turn(&[(0.0, z(1080.0)), (0.0088, z(1080.0)), (0.0088, z(1085.0)), (0.0100, z(1086.5)), (0.0100, z(1115.0)), (0.0092, z(1116.0)), (0.0092, z(1118.0)), (0.0101, z(1119.0)), (0.0101, z(1135.0)), (0.0111, z(1136.5)), (0.0111, z(1141.0)), (0.0098, z(1143.5)), (0.0, z(1144.5))], 0.0, n).fwd().go(0.0, TUBE - 0.0004, fw(1080.0)).pt(STEEL));
    let b = |p: f32| (p - 1110.0) * U; a.add(turn(&[(0.0, b(1110.0)), (0.0100, b(1110.0)), (0.0114, b(1117.0)), (0.0114, b(1138.0)), (0.0098, b(1141.5)), (0.0076, b(1141.5)), (0.0076, b(1145.0)), (0.0066, b(1146.0)), (0.0066, b(1198.5)), (0.0059, b(1200.0)), (0.0046, b(1200.0)), (0.0046, b(1160.0)), (0.0, b(1160.0))], 0.0, n).fwd().go(0.0, BORE, fw(1110.0)).pt(STEEL));
    a.add(rod(0.0045, 0.0010, 0.0, 12).fwd().go(0.0, BORE, fw(1162.0)).pt(RUBBER)); a.add(block(0.0128, 34.0 * U, 21.0 * U, 0.0022).go(0.0, up(139.0), fw(1129.0)).pt(STEEL));
    // ring: outer edge 20 mm across, the post ends in its middle
    let neck = rnd(&[(-0.0062, up(108.0), 0.0), (0.0062, up(108.0), 0.0), (0.0052, up(95.0), 0.006), (0.0066, up(82.0), 0.003), (-0.0066, up(82.0), 0.003), (-0.0052, up(95.0), 0.006)], 3); a.add(if fine { slab(&neck, &[], 24.0 * U, 0.0014).go(0.0, 0.0, fw(1124.5)) } else { block(0.0130, 34.0 * U, 26.0 * U, 0.0).go(0.0, up(95.0), fw(1124.5)) }.pt(STEEL));
    a.add(hoop(0.0074, 0.0104, 18.0 * U, 0.0010, if fine { 26 } else { 14 }).fwd().go(0.0, SIGHT, fw(1124.0)).pt(STEEL)); a.add(block(0.0022, 0.0080, 0.0050, 0.0003).go(0.0, SIGHT - 0.0040, fw(1124.0)).pt(STEEL));
    for i in 0..3 { let t = i as f32 / 3.0 * std::f32::consts::TAU; a.add(block(0.0074, 0.0042, 13.0 * U, 0.0008).go(0.0, 0.0076, 0.0).rz(t).go(0.0, BORE, fw(1154.0)).pt(STEEL)); }
    if !fine { return }
    a.add(cup(0.0062, 7.0 * U, 0.0016, (1130.0, 145.0)).pt(STEEL)); a.add(hoop(0.0040, 0.0060, 0.0026, 0.0008, 14).rz(FRAC_PI_2).go(-0.0076, up(147.0), fw(1129.0)).pt(STEEL));
    a.add(turn(&[(0.0, 0.0), (0.0030, 0.0), (0.0024, 0.0007), (0.0, 0.0009)], 0.0, 10).fwd().go(0.0, TUBE - 0.0004, fw(1144.4)).pt(STEEL));
}
/// Drum sight: leans forward between two ears, with an aperture drilled through both of its walls.
fn rear_sight(a: &mut Asm, fine: bool) {
    a.add(plate(&px(SEAT, 3), &[], 0.0210, 0.0010).pt(STEEL)); for s in [-1.0f32, 1.0] { a.add(plate(&px(EAR, 4), &[], 0.0036, 0.0010).go(s * 0.0091, 0.0, 0.0).pt(STEEL)); if fine { a.add(cup(s * 0.0106, 6.0 * U, 0.0012, (521.0, 84.0)).pt(STEEL)); } }
    let (c, ax) = (vec2(fw(556.0), up(74.0)), vec2(0.374_6, 0.927_2)); let r = if fine { 0.0007 } else { 0.0011 };
    a.add(cast(if fine { "smg drum" } else { "smg plain drum" }, vec3(-0.0092, up(94.0), fw(536.0)), vec3(0.0092, up(52.0), fw(577.0)), r, 0.00016, |x, y, f| {
        let q = vec2(f, y) - c; let h = q.dot(ax); let v = q.perp_dot(ax); let e = vec2(x, v).length(); let cap = 0.0004 * smoothstep(0.0030, 0.0034, h);
        let d = si(e - 0.0076 - cap, h.abs() - 0.0100, 0.0008); let d = ss(d, si(e - 0.0054, 0.0050 - h - 0.0110, 0.0005), 0.0005);
        let hole = vec2(x, y - SIGHT).length() - 0.0030; let side = vec2(f - fw(557.5), y - up(67.0)).length() - 0.0022; ss(d, hole.min(side), 0.0004) }).pt(STEEL));
}
/// Round bolt behind the port, with the worn flat and the extractor.
fn bolt(a: &mut Asm, fine: bool) {
    let (r, f) = (fw(PORT.0 - 6.0), fw(PORT.1 + 8.0)); a.add(rod(0.0103, f - r, 0.0010, if fine { 24 } else { 12 }).fwd().go(0.0, BOLT, r).pt(BARE)); if !fine { return }
    a.add(plate(&rrect(fw(757.0), up(127.0), 30.0 * U, 5.0 * U, 0.0008, 2), &[], 0.0030, 0.0004).go(0.0094, 0.0, 0.0).pt(STEEL));
}
/// Cocking handle: bolt in the tube and the knob that folds out to the left.
fn handle(a: &mut Asm, fine: bool) {
    let n = if fine { 16 } else { 9 }; a.add(rod(0.0070, 100.0 * U, 0.0006, n).fwd().go(0.0, TUBE, fw(955.0)).pt(STEEL));
    a.add(turn(&[(0.0, 0.0), (0.0040, 0.0), (0.0040, 0.0085), (0.0060, 0.0100), (0.0073, 0.0130), (0.0074, 0.0205), (0.0064, 0.0240), (0.0036, 0.0258), (0.0, 0.0262)], 0.0, n).rz(FRAC_PI_2 - 0.27).go(-0.0030, TUBE + 0.0010, fw(978.0)).pt(STEEL));
}
fn magazine(a: &mut Asm, fine: bool) {
    let n = if fine { 3 } else { 2 }; a.add(plate(&curve(MAG, 3.0, n), &[], MX * 2.0, 0.0022).pt(STEEL)); a.add(plate(&px(MAG_FLOOR, 2), &[], MX * 2.0 + 0.0026, 0.0010).pt(STEEL)); if !fine { return }
    a.add(plate(&curve(MAG_RIB, 3.0, 3), &[], MX * 2.0 + 0.0014, 0.0005).pt(STEEL));
    a.add(turn(&[(0.0, 0.0), (0.0049, 0.0), (0.0049, 0.0190), (0.0044, 0.0230), (0.0026, 0.0280), (0.0, 0.0295)], 0.0, 12).fwd().go(0.0020, up(197.0), fw(748.0)).pt(BRASS)); // top cartridge, seen when the magazine is out
}

#[cfg(test)]
mod tests {
    use super::super::tactical_shotgun::tests::{check, close, sheet};
    use super::*;
    #[test]
    #[ignore = "measures the finished gun, run by its maker"]
    fn smg_in_order() { check("smg", &lods(), &S); super::super::burst_rifle::tests::moving("smg", PARTS, groups().map(|(n, g)| (n, finish(g).0)).to_vec(), build().0.tris() as usize) }
    #[test]
    #[ignore = "time to build the gun with its steps and parts, nothing kept from before; run it alone"]
    fn smg_time() { let t = std::time::Instant::now(); let n = build().0.tris() + lods().iter().map(|l| l.0.tris()).sum::<usize>() + groups().map(|(_, g)| finish(g).0.tris()).iter().sum::<usize>(); println!("body-time smg {:.2} s, {n} tris", t.elapsed().as_secs_f32()) }
    /// `cargo test --release -p pal_gear --lib smg_picture -- --ignored`
    #[test]
    #[ignore = "writes shots/pal_gear/smg_*.png"]
    fn smg_picture() {
        for (n, g) in groups() { println!("body-part {n} {} tris", g.0.tris()) }
        for (n, f) in [("receiver", receiver as fn(&mut Asm, bool)), ("lower", lower), ("stock", stock), ("handguard", handguard), ("front", front), ("rear sight", rear_sight)] { let c = |k| { let mut a = Asm::default(); f(&mut a, k); a.0.tris() }; println!("body-part {n} plain {} fine {}", c(false), c(true)) }
        let m = build().0; sheet(&m, "smg_shape", 0.88);
        for (i, q) in lods().iter().enumerate().skip(1) { close(&q.0, &format!("smg_lod{i}"), &[(vec3(1.0, 0.15, -0.2), g(0.0, 0.05, 0.05), 3.0), (vec3(-0.6, 0.3, 1.0), g(0.0, 0.04, 0.0), 2.0)]); }
        let mut o = Asm::default(); for (n, q) in groups() { o.add(match PARTS.iter().find(|p| p.name == n) { Some(p) if p.motion == Motion::Turn => { let r = Quat::from_axis_angle(p.axis, p.travel); q.0.map(|v| { let w = p.pivot + r * (v.p() - p.pivot); v.pos = w.to_array(); }) } Some(p) => q.0.at(p.axis * p.travel * if n == "mag" { 0.6 } else { 1.0 }), None => q.0 }); }
        let o = finish(o).0; close(&o, "smg_moved", &[(vec3(1.0, 0.25, -0.25), g(0.0, 0.02, 0.09), 2.2), (vec3(-1.0, 0.35, -0.5), g(0.0, 0.02, 0.12), 2.2), (vec3(0.5, -1.0, 0.4), g(0.0, 0.05, 0.13), 1.1), (vec3(1.0, 0.3, -0.1), g(0.0, 0.10, 0.10), 0.8)]);
        close(&m, "smg_near", &[(vec3(1.0, 0.12, -0.1), g(0.0, 0.08, 0.10), 1.35), (vec3(0.7, 0.35, -1.0), g(0.0, 0.10, 0.30), 1.1), (vec3(-1.0, 0.35, -0.35), g(0.0, 0.10, 0.22), 1.3), (vec3(0.35, 0.45, 1.0), g(0.0, 0.10, -0.02), 1.0), (vec3(1.0, 0.1, 0.25), g(0.0, 0.05, -0.20), 1.4), (vec3(-1.0, 0.15, 0.3), g(0.0, 0.05, 0.02), 1.3)]);
        close(&m, "smg_sight", &[(vec3(0.0, 0.0, 1.0), g(0.0, SIGHT, SIGHT_F), 0.40), (vec3(0.0, 0.10, 1.0), g(0.0, SIGHT, SIGHT_F), 0.55)]);
    }
}
