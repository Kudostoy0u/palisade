//! Hand-carried rotary machine gun: six long barrels in clamps, bell-shaped housing, electric drive motor on top, feeder on the right with a flexible
//! link chute into the hanging ammunition box. Hip gun: the right hand holds the rear grip, the left hand the carrying handle on top, from above.
//! Barrels, clamps, housing and motor follow the gun type; our own drawing are the carrying handle,
//! sights, rear grip, control box, ammunition box with bracket, chute path and links, clamp screws, left cover, motor slots and plate.
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
/// Barrel axis height, muzzle face and rear face of the drive end: muzzle to drive end is 0.8016 m. The rear grip stands behind it.
const BORE: f32 = 0.100; const BACK: f32 = 0.045; const MUZZLE: f32 = BACK + 0.8016;
/// Barrel length; pitch radius and barrel radius.
const BARREL: f32 = 0.5588; const PITCH: f32 = 0.0360; const BR: f32 = 0.0106;
/// Housing radius; motor axis height and radius; handle bar height and radius.
const HR: f32 = 0.054; const MOTOR: f32 = 0.189; const MR: f32 = 0.0350; const BAR: f32 = 0.243; const BAR_R: f32 = 0.0150;
/// Ammunition box: centre (y, forward), height, length, width.
const BOX: (f32, f32, f32, f32, f32) = (-0.0780, 0.175, 0.145, 0.180, 0.105);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, BAR + BAR_R, 0.358), eject: g(HR + 0.0135, BORE, 0.106), mag: g(0.0, BOX.0, BOX.1), sight: g(0.0, 0.2760, 0.279) };
/// The barrel cluster turns about the forward axis through this point.
pub const SPIN: Vec3 = g(0.0, BORE, 0.0);
/// The trigger blade turns about the sideways axis through this point.
pub const TRIGGER_PIN: Vec3 = g(0.0, 0.060, 0.045);

/// Finishes of docs/ART_BIBLE.md section 7, by number: 1 dark steel, 2 grey steel, 4 black polymer, 6 olive, 8 rubber, 9 brass.
const DARK: Pt = pt(Mat::GunMetal, 0x42464B, 0.20); const GREY: Pt = pt(Mat::GunMetal, 0x54585C, 0.20); const POLY: Pt = pt(Mat::GunPolymer, 0x303235, 0.16);
const OLIVE: Pt = pt(Mat::GunPolymer, 0x5A5F3C, 0.20); const PAD: Pt = pt(Mat::Rubber, 0x282A2C, 0.10); const CASE: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.20);

pub fn build() -> Built { finish(asm()) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Own LOD chain: the simplifier's error and the smallest part kept are tuned for this gun (see the test).
pub fn lods() -> Vec<(MeshData, f32)> {
    let m = build().0; let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let (d0, d1, d2) = ((r * 14.0).max(12.0), (r * 40.0).max(35.0), (r * 160.0).clamp(60.0, 1600.0));
    let (l1, l2) = (reduce(&m, LOD1.0, LOD1.1), reduce(&m, LOD2.0, LOD2.1)); vec![(m, d0), (l1, d1), (l2, d2)]
}
const LOD1: (f32, f32) = (0.0140, 0.0024); const LOD2: (f32, f32) = (0.0600, 0.0075);
/// What moves. The chute belongs to the body and stays still.
pub const PARTS: &[Part] = &[
    Part { name: "barrels", motion: Motion::Turn, moves: Moves::Spin, pivot: SPIN, axis: Vec3::NEG_Z, travel: 0.0, hand: None },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: TRIGGER_PIN, axis: Vec3::NEG_X, travel: 0.30, hand: None },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: g(0.0, BOX.0, BOX.1), axis: Vec3::NEG_Y, travel: 0.25, hand: Some(g(-BOX.4 * 0.5, BOX.0, BOX.1 + 0.026)) },
];
/// The same parts sorted by what moves, all in gun space at rest: `barrels` turns about `SPIN`, `trigger` about `TRIGGER_PIN`, `mag` is the box with its lid.
pub fn groups() -> [(&'static str, Asm); 4] {
    let (mut a, mut b, mut t, mut m) = (Asm::default(), Asm::default(), Asm::default(), Asm::default());
    housing(&mut a); motor(&mut a); feeder(&mut a); handle(&mut a); rear(&mut a); chute(&mut a); barrels(&mut b); blade(&mut t); ammo_box(&mut m);
    [("body", a), ("barrels", b), ("trigger", t), ("mag", m)]
}
fn circle(r: f32, n: u32) -> Vec<Vec2> { ngon(0.0, 0.0, r, n, 0.5) }
/// Bolt heads in a circle about the bore, facing forward at `f`.
fn bolts(a: &mut Asm, r: f32, n: u32, phase: f32, f: f32, size: f32) { for i in 0..n { let (s, c) = ((i as f32 + phase) / n as f32 * TAU).sin_cos(); a.add(slab(&ngon(0.0, 0.0, size, 6, 0.0), &[], 0.007, 0.0008).go(c * r, BORE + s * r, f).pt(DARK)); } }
fn barrels(a: &mut Asm) {
    // rings along the tube keep its long faces short enough for the shading, so that `finish` does not split them
    let mut p = vec![(0.0, 0.0), (BR, 0.0)]; p.extend((1..5).map(|i| (BR, BARREL * i as f32 / 5.0))); p.extend([(BR, BARREL), (0.0050, BARREL), (0.0050, BARREL - 0.030), (0.0, BARREL - 0.030)]);
    // one barrel left and one right at rest: from the side three rows show with daylight between them
    for i in 0..6 { let (s, c) = (i as f32 / 6.0 * TAU).sin_cos(); a.add(turn(&p, 0.0012, 12).fwd().go(c * PITCH, BORE + s * PITCH, MUZZLE - BARREL).pt(DARK)); }
    for (f, l, r) in [(MUZZLE - 0.036, 0.022, 0.0490), (MUZZLE - 0.273, 0.036, 0.0495), (0.332, 0.014, 0.0480)] { a.add(slab(&circle(r, 24), &[circle(0.0190, 10)], l, 0.0022).go(0.0, BORE, f).pt(GREY)); }
    // clamp screws between the barrels, heads outward
    for (f, r) in [(MUZZLE - 0.036, 0.0485), (MUZZLE - 0.273, 0.0490)] { for i in 0..6 { let t = (i as f32 + 0.5) / 6.0 * TAU; a.add(rod(0.0052, 0.0036, 0.0008, 6).rz(t - FRAC_PI_2).go(t.cos() * r, BORE + t.sin() * r, f).pt(DARK)); } }
}
fn housing(a: &mut Asm) {
    let p = [(0.0, 0.0), (0.036, 0.0), (0.044, 0.008), (0.044, 0.032), (HR, 0.038), (HR, 0.196), (0.049, 0.203), (0.049, 0.226), (0.0625, 0.232), (0.0625, 0.260), (0.0515, 0.260), (0.0515, 0.246), (0.0, 0.246)];
    a.add(turn(&p, 0.0016, 24).fwd().go(0.0, BORE, BACK).pt(GREY));
    for f in [0.104, 0.236] { a.add(rod(HR + 0.0030, 0.010, 0.0014, 24).fwd().go(0.0, BORE, f).pt(GREY)); }
    a.add(hoop(0.0515, 0.0580, 0.006, 0.0, 20).fwd().go(0.0, BORE, 0.3065).pt(DARK)); bolts(a, 0.0572, 6, 0.5, 0.276, 0.0046);
    // inspection cover on the left with four screws, our own serial plate below it
    a.add(plate(&rrect(0.176, BORE + 0.004, 0.092, 0.046, 0.006, 2), &[], 0.010, 0.0016).go(-HR + 0.0006, 0.0, 0.0).pt(GREY)); for (y, f) in [(0.018, -0.038), (0.018, 0.038), (-0.018, -0.038), (-0.018, 0.038)] { a.add(screw(0.0036).rz(FRAC_PI_2).go(-HR - 0.0050, BORE + 0.004 + y, 0.176 + f).pt(DARK)); }
    // case ejection spout on the right
    let (y, f) = (S.eject.y, -S.eject.z); a.add(plate(&rrect(f, y, 0.056, 0.040, 0.004, 2), &[rrect(f, y, 0.044, 0.027, 0.002, 1)], 0.030, 0.0016).go(HR - 0.0015, 0.0, 0.0).pt(GREY)); a.add(plate(&rrect(f, y, 0.046, 0.029, 0.0, 1), &[], 0.022, 0.0).go(HR + 0.0025, 0.0, 0.0).pt(PAD));
}
fn motor(a: &mut Asm) {
    a.add(turn(&[(0.0, 0.0), (0.026, 0.0), (0.030, 0.006), (0.030, 0.022), (MR, 0.024), (MR, 0.166), (0.030, 0.170), (0.030, 0.190), (0.0, 0.190)], 0.0016, 18).fwd().go(0.0, MOTOR, 0.056).pt(GREY));
    // steel end bells, cooling slots, name plate on the left
    for f in [0.082, 0.212] { a.add(rod(MR + 0.0014, 0.009, 0.0012, 18).fwd().go(0.0, MOTOR, f).pt(GREY)); }
    for x in [-1.0, 1.0] { for i in 0..4 { a.add(block(0.0030, 0.0046, 0.030, 0.0).go(x * (MR - 0.0006), MOTOR + 0.012 - 0.008 * i as f32, 0.186).pt(PAD)); } a.add(plate(&rrect(0.128, MOTOR, 0.046, 0.022, 0.002, 1), &[], 0.0030, 0.0006).go(x * MR, 0.0, 0.0).pt(DARK)); }
    // gear case ties motor and rotor together
    let o = rnd(&[(-0.050, BORE + 0.006, 0.010), (0.050, BORE + 0.006, 0.010), (0.044, MOTOR + 0.012, 0.022), (0.022, MOTOR + 0.040, 0.016), (-0.022, MOTOR + 0.040, 0.016), (-0.044, MOTOR + 0.012, 0.022)], 4); a.add(slab(&o, &[], 0.032, 0.0035).go(0.0, 0.0, 0.258).pt(GREY));
    for (x, y) in [(-0.034, MOTOR), (0.034, MOTOR), (-0.039, MOTOR - 0.038), (0.039, MOTOR - 0.038)] { a.add(slab(&ngon(0.0, 0.0, 0.0050, 6, 0.0), &[], 0.008, 0.0008).go(x, y, 0.274).pt(DARK)); }
    // plug and power lead to the control box
    a.add(block(0.036, 0.030, 0.046, 0.003).go(0.0, MOTOR + 0.044, 0.108).pt(GREY)); a.add(rod(0.0110, 0.018, 0.0015, 12).fwd().rx(PI).go(0.0, MOTOR + 0.045, 0.086).pt(DARK));
    let c = spline(&[g(0.0, MOTOR + 0.045, 0.072), g(0.0, MOTOR + 0.046, 0.030), g(0.0, MOTOR + 0.018, -0.006), g(0.0, 0.158, -0.010), g(0.0, 0.140, -0.010)], 4); a.add(tube(&c, &[0.0072], 9).pt(PAD)); a.add(rod(0.0105, 0.012, 0.0014, 12).go(0.0, 0.142, -0.010).pt(DARK));
}
/// Feeder: drum and gear cover beside the rotor, bolted front plate, downward mouth for the chute.
fn feeder(a: &mut Asm) {
    let (x, y) = (0.071, BORE - 0.012); a.add(rod(0.0330, 0.086, 0.0030, 16).fwd().go(x, y, 0.150).pt(GREY)); a.add(rod(0.0240, 0.102, 0.0020, 14).fwd().go(x, y, 0.142).pt(GREY)); a.add(block(0.052, 0.046, 0.074, 0.003).go(0.046, y, 0.193).pt(GREY));
    for i in 0..4 { let (s, c) = ((i as f32 + 0.5) / 4.0 * TAU).sin_cos(); a.add(screw(0.0034).fwd().go(x + c * 0.0270, y + s * 0.0270, 0.2360).pt(DARK)); }
    a.add(block(0.0290, 0.030, 0.080, 0.0025).rz(0.42).go(0.0830, 0.0560, 0.193).pt(GREY));
}
/// Carrying handle: a closed loop from the gear case, high enough above the turning barrels for gloved fingers.
fn handle(a: &mut Asm) {
    let t = BAR + 0.0085; let o = rnd(&[(0.262, 0.146, 0.0), (0.300, 0.146, 0.004), (0.322, 0.1575, 0.010), (0.440, 0.1575, 0.014), (0.460, 0.180, 0.012), (0.452, t, 0.008), (0.270, t, 0.008), (0.262, 0.226, 0.0)], 3); let h = rnd(&[(0.284, 0.1740, 0.006), (0.434, 0.1715, 0.010), (0.442, 0.184, 0.008), (0.436, BAR - 0.0085, 0.005), (0.284, BAR - 0.0085, 0.006)], 3);
    a.add(plate(&o, &[h], 0.018, 0.0030).pt(DARK));
    // rubber sleeve, 130 mm for a gloved hand
    a.add(turn(&[(0.0, 0.0), (BAR_R, 0.0), (BAR_R, 0.130), (0.0, 0.130)], 0.0030, 14).fwd().go(0.0, BAR, 0.293).pt(PAD));
    for f in [0.273, 0.447] { a.add(screws(0.0090, 0.0036, &[(BAR - 0.002, f)]).pt(DARK)); }
    // rear ring and front post on proper feet
    let (y, f) = (S.sight.y, -S.sight.z); a.add(plate(&rnd(&[(f - 0.013, t - 0.002, 0.0), (f + 0.013, t - 0.002, 0.0), (f + 0.006, y - 0.0085, 0.003), (f - 0.006, y - 0.0085, 0.003)], 2), &[], 0.012, 0.0014).pt(DARK)); a.add(slab(&circle(0.0118, 16), &[circle(0.0046, 12)], 0.0085, 0.0012).go(0.0, y, f).pt(DARK));
    let p = 0.446; a.add(plate(&rnd(&[(p - 0.012, t - 0.002, 0.0), (p + 0.010, t - 0.002, 0.0), (p + 0.005, y - 0.010, 0.003), (p - 0.005, y - 0.010, 0.003)], 2), &[], 0.014, 0.0014).pt(DARK)); a.add(block(0.0050, 0.016, 0.0060, 0.0008).go(0.0, y - 0.006, p).pt(DARK));
    for x in [-0.0068, 0.0068] { a.add(block(0.0030, 0.020, 0.0090, 0.0009).go(x, y - 0.005, p).pt(DARK)); }
}
/// Control box behind the drive end with cover, guarded switch and lamp; pistol grip and trigger guard under it.
fn rear(a: &mut Asm) {
    let o = rnd(&[(-0.058, 0.058, 0.006), (0.056, 0.058, 0.0), (0.056, 0.144, 0.0), (-0.034, 0.144, 0.004), (-0.058, 0.122, 0.004)], 2); a.add(plate(&o, &[], 0.064, 0.0045).pt(POLY));
    for x in [-1.0, 1.0] { a.add(plate(&rnd(&[(-0.046, 0.070, 0.004), (0.034, 0.070, 0.004), (0.034, 0.132, 0.004), (-0.030, 0.132, 0.004), (-0.046, 0.116, 0.004)], 2), &[], 0.0040, 0.0010).go(x * 0.0325, 0.0, 0.0).pt(DARK)); }
    a.add(screws(0.0345, 0.0032, &[(0.076, -0.040), (0.076, 0.028), (0.126, 0.028), (0.124, -0.028)]).pt(DARK));
    // back face: switch between two guards, one lamp window
    a.add(rod(0.0042, 0.014, 0.0010, 8).fwd().rx(PI).go(0.010, 0.098, -0.057).pt(DARK)); for x in [0.001, 0.019] { a.add(block(0.0030, 0.024, 0.017, 0.0010).go(x, 0.098, -0.0645).pt(DARK)); } a.add(rod(0.0060, 0.004, 0.0010, 10).fwd().rx(PI).go(-0.014, 0.098, -0.057).pt(DARK));
    // yoke to the drive end
    for x in [-0.030, 0.030] { a.add(block(0.010, 0.018, 0.052, 0.002).go(x, 0.126, 0.062).pt(GREY)); }
    // one-piece grip: the heel is part of the body, with a flush rubber back strap and side ribs
    let v = vec3(0.0, 0.26, -1.0); let at = |t: f32| g(0.0, 0.062 - 0.124 * t, 0.010 - 0.050 * t);
    a.add(grip(&[(at(0.0), 0.0165, 0.0290), (at(0.16), 0.0162, 0.0248), (at(0.36), 0.0180, 0.0258), (at(0.58), 0.0188, 0.0262), (at(0.80), 0.0184, 0.0262), (at(0.93), 0.0194, 0.0292), (at(1.0), 0.0196, 0.0300)], v, 3.0, 16).pt(POLY));
    for i in 0..5 { let c = at(0.30 + 0.115 * i as f32); a.add(plate(&slot(-c.z, c.y, 0.0270, 0.0056, 0.0050, 0.0), &[], 0.0396, 0.0011).pt(PAD)); }
    let (f0, f1, y, d, w) = (0.024, 0.074, 0.060, 0.038, 0.0058); let o = rnd(&[(f0, y + 0.004, 0.0), (f0 - 0.004, y - d * 0.9, 0.008), (f0 + 0.012, y - d, 0.008), (f1 - 0.012, y - d, 0.012), (f1, y - d * 0.35, 0.008), (f1 + 0.006, y + 0.004, 0.0)], 2);
    let h = rnd(&[(f0 + w, y - 0.001, 0.002), (f0 + w, y - d + w, 0.007), (f1 - 0.012 - w * 0.3, y - d + w, 0.010), (f1 - w, y - d * 0.35, 0.006), (f1 - w * 0.6, y - 0.001, 0.002)], 2); a.add(plate(&o, &[h], 0.015, 0.0018).pt(DARK));
}
fn blade(a: &mut Asm) { let (y, c, d) = (TRIGGER_PIN.y, -TRIGGER_PIN.z, 0.038); a.add(plate(&pts(&[(c + 0.004, y + 0.002), (c - 0.004, y + 0.002), (c - 0.0045, y - d * 0.32), (c + 0.001, y - d * 0.68), (c + 0.0055, y - d * 0.66), (c + 0.0015, y - d * 0.34)]), &[], 0.008, 0.0010).pt(DARK)); }
/// Olive steel box: pressed ribs, lid with a front latch, folding loop, one bracket to the housing.
fn ammo_box(a: &mut Asm) {
    let (y, f, h, l, w) = BOX; let top = y + h * 0.5; a.add(plate(&rrect(f, y - 0.008, l, h - 0.016, 0.010, 3), &[], w, 0.0050).pt(OLIVE)); a.add(plate(&rrect(f, top - 0.010, l + 0.008, 0.022, 0.004, 2), &[], w + 0.008, 0.0030).pt(OLIVE));
    // pressed ribs: two upright on the free left side, a frame line on both ends
    for i in 0..3 { a.add(plate(&rrect(f - 0.052 + 0.052 * i as f32, y - 0.012, 0.016, h - 0.056, 0.005, 2), &[], 0.0070, 0.0024).go(-w * 0.5, 0.0, 0.0).pt(OLIVE)); }
    for d in [-0.066, 0.066] { a.add(plate(&rrect(f + d, y - 0.012, 0.016, h - 0.056, 0.005, 2), &[], 0.0070, 0.0024).go(w * 0.5, 0.0, 0.0).pt(OLIVE)); }
    for e in [f - l * 0.5, f + l * 0.5] { a.add(block(w - 0.030, 0.012, 0.0070, 0.0024).go(0.0, y - 0.048, e).pt(OLIVE)); }
    // latch in front, hinge pin at the rear, loop on the rear face
    let e = f + l * 0.5; a.add(block(0.026, 0.040, 0.0060, 0.0014).go(0.0, top - 0.026, e + 0.0060).pt(DARK)); a.add(block(0.030, 0.007, 0.0110, 0.0016).go(0.0, top - 0.046, e + 0.0060).pt(DARK)); a.add(rod(0.0040, w - 0.016, 0.0008, 8).right().go(-w * 0.5 + 0.008, top - 0.020, f - l * 0.5 - 0.0050).pt(DARK));
    let b = f - l * 0.5; let c = spline(&[g(-0.030, y + 0.018, b), g(-0.030, y + 0.013, b - 0.013), g(-0.022, y - 0.004, b - 0.018), g(0.022, y - 0.004, b - 0.018), g(0.030, y + 0.013, b - 0.013), g(0.030, y + 0.018, b)], 3); a.add(tube(&c, &[0.0034], 6).pt(DARK)); for x in [-0.030, 0.030] { a.add(block(0.014, 0.012, 0.0100, 0.0014).go(x, y + 0.018, b - 0.0030).pt(OLIVE)); }
    // one solid bracket: foot bolted along the lid, web with a window, cheeks up to the housing
    a.add(block(0.074, 0.0070, 0.168, 0.0016).go(0.0, top + 0.0025, f).pt(GREY)); for x in [-0.030, 0.030] { for d in [-0.072, 0.072] { a.add(screw(0.0040).go(x, top + 0.0062, f + d).pt(DARK)); } }
    let o = rnd(&[(f - 0.078, top, 0.0), (f + 0.078, top, 0.0), (f + 0.066, 0.056, 0.0), (f - 0.066, 0.056, 0.0)], 1); a.add(plate(&o, &[rrect(f, 0.0200, 0.0560, 0.0220, 0.0060, 3)], 0.054, 0.0020).pt(GREY)); a.add(screws(0.0270, 0.0042, &[(0.0200, f - 0.050), (0.0200, f + 0.050)]).pt(DARK));
}
/// Flexible chute: links of one width hang in one curve from the feeder mouth, outward and down, and meet the side of the box squarely, just under its lid. Rounds lie along the gun.
fn chute(a: &mut Asm) {
    let c = spline(&[g(0.0860, 0.0500, 0.193), g(0.1090, 0.0290, 0.190), g(0.1220, 0.0010, 0.185), g(0.1150, -0.0270, 0.180), g(0.0910, -0.0440, 0.176), g(0.0480, -0.0470, 0.175)], 8);
    let mut d = vec![0.0f32]; for i in 1..c.len() { d.push(d[i - 1] + c[i].distance(c[i - 1])) } let len = d[d.len() - 1];
    let at = |s: f32| { let i = d.iter().position(|x| *x >= s).unwrap_or(d.len() - 1).max(1); c[i - 1].lerp(c[i], ((s - d[i - 1]) / (d[i] - d[i - 1]).max(1e-6)).clamp(0.0, 1.0)) };
    let frame = |s: f32| { let t = (at((s + 0.008).min(len)) - at((s - 0.008).max(0.0))).normalize_or(Vec3::NEG_Y); let w = (Vec3::NEG_Z + t * t.z).normalize_or(Vec3::NEG_Z); (at(s), w, t.cross(w), t) };
    let put = |m: MeshData, s: f32| { let (p, w, n, t) = frame(s); m.warp(|q| p + w * q.x + n * q.y + t * q.z) };
    // two spring-steel edges run the whole way, so the width never changes
    for e in [-0.0315, 0.0315] { let r: Vec<Vec<Vec3>> = (0..=14).map(|k| { let (p, w, n, _) = frame(len * k as f32 / 14.0); ring(p + w * e, w * 0.0024, n * 0.0086, 6.0, 6) }).collect(); a.add(skin(&r, 40.0).pt(DARK)); }
    let n = (len / 0.0158).round().max(1.0) as u32; let u = len / n as f32;
    for k in 0..n { let s = u * (k as f32 + 0.5); a.add(put(block(0.068, 0.0205, 0.0108, 0.0012).rx(0.16), s).pt(GREY)); if k > 0 { let s = u * k as f32; a.add(put(rod(0.0060, 0.056, 0.0, 8).rz(-FRAC_PI_2).at(vec3(-0.028, 0.0, 0.0)), s).pt(CASE)); } }
    // collar on the box
    a.add(block(0.0120, 0.0300, 0.0780, 0.0020).go(0.0560, -0.0470, 0.175).pt(GREY));
}
#[cfg(test)]
mod tests {
    use super::*;
    /// `cargo test --release -p pal_gear --lib minigun_picture -- --ignored`: right side, black slot-size silhouette, three-quarter views.
    #[test]
    #[ignore = "writes shots/pal_gear/minigun_shape.png"]
    fn minigun_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("tris {} size {:?} mm", m.tris(), (hi - lo) * 1000.0); let lods: Vec<_> = lods().iter().map(|l| l.0.tris()).collect(); println!("lods {lods:?}");
        for (n, g) in groups() { println!("group {n} {}", g.0.tris()) }
        type Part = (&'static str, fn(&mut Asm)); let parts: [Part; 9] = [("housing", housing), ("motor", motor), ("feeder", feeder), ("handle", handle), ("rear", rear), ("chute", chute), ("barrels", barrels), ("blade", blade), ("box", ammo_box)];
        for (n, f) in parts { let mut a = Asm::default(); f(&mut a); let raw = a.0.tris(); println!("group   {n} {raw} finished {}", finish(a).0.tris()) }
        // the preview adds a fixed sky reflection to every metal; the coated steels are matte, so show their paint without it
        let m = m.map(|v| if v.mat == Mat::GunMetal as u8 { v.mat = Mat::GunPolymer as u8 });
        let mut o = Image::new(1600, 1700); for p in o.px.iter_mut() { *p = [255; 4] } let mut shot = |m: &MeshData, dir: Vec3, k: f32, size: (u32, u32), x: u32, y: u32| { let i = render(std::slice::from_ref(m), &Shot { eye: c + dir.normalize() * k, target: c, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, Vec3::X, 2.45, (1200, 600), 0, 0); shot(&m, vec3(-1.0, 0.0, 0.0), 2.45, (1200, 600), 0, 600); shot(&m, vec3(0.02, 0.10, 1.0), 2.45, (400, 500), 1200, 700); shot(&m, vec3(0.80, 0.35, 0.75), 3.0, (800, 500), 0, 1200); shot(&m, vec3(0.75, 0.30, -0.80), 3.0, (800, 500), 800, 1200);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 4.6, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true });
        for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
            for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 30) * 1600 + 1240 + x * 5 + k) as usize] = px } } o.px[((y + 400) * 1600 + 1360 + x) as usize] = px } }
        o.save_png("../../shots/pal_gear/minigun_detail.png").expect("saved");
        let mut o = Image::new(1600, 1200); for (i, (d, t)) in [(vec3(1.0, 0.25, 0.45), g(0.06, 0.02, 0.17)), (vec3(-0.5, 0.45, 1.0), g(0.0, 0.10, 0.02)), (vec3(-1.0, 0.35, -0.6), g(0.0, 0.16, 0.30)), (vec3(0.6, 0.25, -1.0), g(0.0, 0.10, 0.75))].into_iter().enumerate() { let v = render(std::slice::from_ref(&m), &Shot { eye: t + d.normalize() * 1.5, target: t, fov_deg: 13.0, size: (800, 600), ground: false, transparent: false }); o.blit(&v, i as u32 % 2 * 800, i as u32 / 2 * 600); }
        o.save_png("../../shots/pal_gear/minigun_close.png").expect("saved");
    }
    /// LOD budgets, and every part's name and hand point.
    #[test]
    fn lods_and_parts_fit() {
        if std::env::var_os("PAL_SWEEP").is_some() { let m = build().0; for min in [0.010, 0.014, 0.020, 0.030, 0.045, 0.060] { println!("sweep min {min} {:?}", [0.0006, 0.001, 0.0016, 0.0024, 0.004, 0.006, 0.009].map(|e| (e, reduce(&m, min, e).tris()))) } }
        let l: Vec<usize> = lods().iter().map(|l| l.0.tris()).collect(); println!("lods {l:?}"); assert!((2_500..=3_500).contains(&l[1]) && (800..=1_300).contains(&l[2]), "{l:?}");
        let g = groups(); assert_eq!(g[0].0, "body"); assert_eq!(g.iter().skip(1).map(|g| g.0).collect::<Vec<_>>(), PARTS.iter().map(|p| p.name).collect::<Vec<_>>());
        for (p, g) in PARTS.iter().zip(g.iter().skip(1)) { if let Some(h) = p.hand { let d = g.1.0.idx.chunks(3).flat_map(|t| { let [a, b, c] = [0, 1, 2].map(|k| g.1.0.verts[t[k] as usize].p()); (0..=40).flat_map(move |i| (0..=40 - i).map(move |j| (a * i as f32 + b * j as f32 + c * (40 - i - j) as f32) / 40.0)) }).map(|q| q.distance(h)).fold(f32::MAX, f32::min); println!("hand {} {:.1} mm", p.name, d * 1000.0); assert!(d < 0.005, "{} {d}", p.name) } }
    }
    /// The checks of tests/sockets.rs, until this gun has an item of its own.
    #[test]
    fn sockets_sit_on_mesh() {
        let m = build().0; assert!(m.tris() <= 15_000, "{} tris", m.tris()); let p: Vec<[Vec3; 3]> = m.idx.chunks(3).map(|t| [0, 1, 2].map(|k| m.verts[t[k] as usize].p())).collect();
        // dense samples on every face: at most 1 mm coarser than the exact distance
        let near = |q: Vec3| p.iter().filter(|t| t.iter().any(|v| v.distance(q) < 0.14)).flat_map(|t| { let k = ((t[0].distance(t[1]).max(t[1].distance(t[2])).max(t[2].distance(t[0])) / 0.0015).ceil() as usize).clamp(1, 90); let t = *t; (0..=k).flat_map(move |i| (0..=k - i).map(move |j| (t[0] * i as f32 + t[1] * j as f32 + t[2] * (k - i - j) as f32) / k as f32)) }).map(|v| v.distance(q)).fold(f32::MAX, f32::min);
        for (n, q) in [("left_hand", S.left_hand), ("eject", S.eject), ("sight", S.sight)] { let d = near(q); println!("socket {n} {:.1} mm", d * 1000.0); assert!(d < 0.005, "{n} {d}") }
        assert!((m.bounds().0.z - S.muzzle.z).abs() < 0.001);
    }
}
