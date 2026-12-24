//! Shoulder-fired rocket launcher, 40 mm, 1960s pattern: thin steel tube with a thicker chamber, turned wooden heat sleeve, funnel-shaped rear end with a
//! wide rim, trigger group with its grip under the front tube and a second grip BEHIND it, folding iron sights on top, sight rail on the left flank.
//! The 85 mm warhead sticks out of the front; its long tail sits in the tube, which is open from end to end.
//! Outline measured on a straight side photograph of the real gun type, tube length 950 mm. Widths of flat parts (trigger group, grips, sight ears) are
//! judged from three-quarter photographs. Small parts are 5 to 8 % thicker than real.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};
/// Tube axis above the palm, muzzle, rear rim; bore radius; sight line and rear leaf.
const A: f32 = 0.120; const M: f32 = 0.206; const REAR: f32 = -0.744; const CAL: f32 = 0.0205; const SIGHT: f32 = 0.205; const LEAF: f32 = -0.1400;
/// Warhead length in front of the muzzle and tail length behind it.
const HEAD: f32 = 0.360; const TAIL: f32 = 0.555;
pub const S: Sockets = Sockets { muzzle: g(0.0, A, M), left_hand: g(0.0, 0.025, -0.1735), eject: g(0.0, A + 0.0630, REAR + 0.002), mag: g(0.0, A, M), sight: g(0.0, SIGHT - 0.002, LEAF) };
/// Where the back blast comes out.
pub const BLAST: Vec3 = g(0.0, A, REAR);
pub const PARTS: &[Part] = &[
    Part { name: "rocket", motion: Motion::Leave, moves: Moves::Both, pivot: S.mag, axis: Vec3::NEG_Z, travel: TAIL + 0.02, hand: Some(g(-0.0192, A, M - 0.200)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, 0.0779, 0.0336), axis: Vec3::NEG_X, travel: 0.25, hand: None },
];

/// Service finishes (Art Bible 7): 1 dark steel, 3 bare steel, 6 olive, 7 walnut.
const STEEL: Pt = pt(Mat::MetalPainted, 0x42464B, 0.16); const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.14); const OLIVE: Pt = pt(Mat::MetalPainted, 0x5A5F3C, 0.12); const NUT: Pt = pt(Mat::WoodPainted, 0x70452B, 0.14);

thread_local! { static SIDES: std::cell::Cell<u32> = const { std::cell::Cell::new(99) }; }
/// Own LOD chain: the simplifier crumples the funnel, so round parts are rebuilt with fewer sides and only the rest is reduced.
pub fn lods() -> Vec<(MeshData, f32)> {
    let at = |sides: u32, min: f32, err: f32| { SIDES.with(|s| s.set(sides)); let m = build().0; SIDES.with(|s| s.set(99)); reduce(&m, min, err) }; let whole = build().0; let d = part_lods(&whole); let far = |i: usize, f: f32| d.get(i).map_or(f, |l| l.1);
    vec![(whole, far(0, 12.0)), (at(16, 0.0140, 0.0012), far(1, 35.0)), (at(9, 0.0320, 0.0040), far(2, 107.0))]
}
pub fn build() -> Built { finish(asm()) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
pub fn groups() -> [(&'static str, Asm); 3] { let (mut a, mut r, mut t) = (Asm::default(), Asm::default(), Asm::default()); tube(&mut a); trigger(&mut a, &mut t); grips(&mut a); sights(&mut a); rocket(&mut r); [("body", a), ("rocket", r), ("trigger", t)] }

/// Turned part on the tube axis: (radius, distance forward), outside running forwards.
fn lathe(p: &[(f32, f32)], bevel: f32, n: u32) -> MeshData { let c = SIDES.with(|s| s.get()); turn(p, if c < 24 { 0.0 } else { bevel }, n.min(c)).fwd().go(0.0, A, 0.0) }
/// Side photograph to gun space: pixels to (f, y).
fn q(x: f32, y: f32) -> (f32, f32) { (M - (x - 37.0) * 0.0003482, A - (y - 454.0) * 0.0003482) }
fn poly(p: &[(f32, f32, f32)], n: u32) -> Vec<Vec2> { let v: Vec<_> = p.iter().map(|&(x, y, r)| { let c = q(x, y); (c.0, c.1, r) }).collect(); rnd(&v, n) }
fn hole(x: f32, y: f32, r: f32) -> Vec<Vec2> { let c = q(x, y); ngon(c.0, c.1, r, 10, 0.5) }
/// Slotted screw heads on one flank at photo positions.
fn heads(a: &mut Asm, side: f32, x: f32, r: f32, at: &[(f32, f32)]) { for (u, v) in at { let c = q(*u, *v); a.add(turn(&[(r, -r * 0.4), (r, r * 0.30), (0.0, r * 0.30)], 0.0, 8).rz(-side * FRAC_PI_2).go(side * x, c.1, c.0).pt(STEEL)); a.add(block(0.0006, r * 0.34, r * 1.7, 0.0).rx(0.6).go(side * (x + r * 0.30), c.1, c.0).pt(VOID)); } }
/// Joint of the two sleeve halves: one unbroken dark strip along the whole profile `w` (radius, forward), 0.7 mm proud so that the rounded steps cannot cover it.
fn seam(a: &mut Asm, s: f32, w: &[(f32, f32)]) { let mut o: Vec<(f32, f32)> = w.iter().map(|&(r, z)| (z, r + 0.0007)).collect(); o.extend(w.iter().rev().map(|&(r, z)| (z, r - 0.0030))); a.add(plate(&pts(&o), &[], 0.0012, 0.0).rz(-s * TAU * 0.25).go(0.0, A, 0.0).pt(VOID)); }
/// Steel band with its clamp screw underneath (or on top, `up`).
fn band(a: &mut Asm, f: f32, w: f32, r: f32, up: bool) {
    a.add(lathe(&[(r - 0.004, f - w * 0.5), (r, f - w * 0.5), (r, f + w * 0.5), (r - 0.004, f + w * 0.5)], 0.0008, 24).pt(STEEL)); let s = if up { 1.0 } else { -1.0 };
    for x in [0.0042, -0.0042] { a.add(block(0.0040, 0.0125, w * 0.72, 0.0008).go(x, A + s * (r + 0.0040), f).pt(STEEL)); } a.add(rod(0.0024, 0.0210, 0.0004, 8).right().go(-0.0105, A + s * (r + 0.0052), f).pt(STEEL));
}
fn tube(a: &mut Asm) {
    // front tube with the thicker muzzle ring, then the bore: one pipe turned inside out, open from funnel to muzzle
    a.add(lathe(&[(0.0215, -0.050), (0.0232, -0.050), (0.0232, 0.110), (0.0240, 0.112), (0.0240, 0.1840), (0.0235, 0.1850), (0.0235, 0.1880), (0.0242, 0.1890), (0.0242, M), (CAL, M), (CAL, M - 0.012)], 0.0008, 24).pt(STEEL));
    let mut b = lathe(&[(CAL, -0.601), (CAL, M - 0.011)], 0.0, 20); for t in b.idx.chunks_mut(3) { t.swap(1, 2) } a.add(b.smooth_normals(60.0).pt(STEEL));
    a.add(lathe(&[(0.0230, -0.0490), (0.0262, -0.0490), (0.0262, -0.0435), (0.0230, -0.0435)], 0.0010, 24).pt(STEEL));
    // chamber
    a.add(lathe(&[(0.0300, -0.1840), (0.0345, -0.1840), (0.0345, -0.0720), (0.0330, -0.0655), (0.0262, -0.0495), (0.0230, -0.0495)], 0.0012, 24).pt(STEEL));
    // wooden sleeve: full behind the chamber, waisted towards the rear
    let mut w = vec![(0.0230, -0.5620), (0.0268, -0.5620), (0.0274, -0.5000), (0.0274, -0.4140)]; for i in 1..7 { let t = i as f32 / 7.0; w.push((lerp(0.0274, 0.0382, smoothstep(0.0, 1.0, t)), lerp(-0.4140, -0.3380, t))); } w.extend([(0.0384, -0.3300), (0.0384, -0.2000), (0.0300, -0.2000)]);
    a.add(lathe(&w, 0.0010, 24).pt(NUT));
    // the split between its two halves, on both sides
    for s in [1.0, -1.0] { seam(a, s, w.get(1..w.len() - 1).unwrap_or(&[])); }
    band(a, -0.1915, 0.0190, 0.0398, false); band(a, -0.4370, 0.0140, 0.0292, false); band(a, -0.5665, 0.0130, 0.0292, false);
    // threaded joint, its latch on top, then the funnel with the dished rim
    a.add(lathe(&[(0.0220, -0.5920), (0.0252, -0.5920), (0.0268, -0.5905), (0.0268, -0.5865), (0.0252, -0.5850), (0.0252, -0.5825), (0.0268, -0.5810), (0.0268, -0.5740), (0.0220, -0.5740)], 0.0, 24).pt(STEEL));
    a.add(block(0.0080, 0.0110, 0.0085, 0.0014).go(0.0, A + 0.0310, -0.5800).pt(STEEL)); a.add(rod(0.0038, 0.0085, 0.0010, 10).go(0.0, A + 0.0350, -0.5800).pt(STEEL));
    a.add(lathe(&[(CAL, -0.6000), (0.0232, -0.6150), (0.0385, -0.7300), (0.0470, -0.7375), (0.0570, REAR), (0.0635, REAR), (0.0640, -0.7415), (0.0600, -0.7370), (0.0500, -0.7325), (0.0425, -0.7240), (0.0262, -0.5960), (0.0258, -0.5905), (0.0220, -0.5905)], 0.0, 32).pt(STEEL));
    // sight rail on the left: raised pad, plate with two openings, screws at its ends
    let x = 0.0345; a.add(plate(&poly(&[(812.0, 448.0, 0.003), (1140.0, 448.0, 0.003), (1140.0, 516.0, 0.003), (960.0, 520.0, 0.0), (850.0, 548.0, 0.002), (812.0, 520.0, 0.003)], 2), &[], 0.0120, 0.0012).go(-x + 0.0035, 0.0, 0.0).pt(STEEL));
    let o = |u: f32| { let c = q(u, 486.0); rrect(c.0, c.1, 0.0250, 0.0080, 0.0035, 3) }; a.add(plate(&poly(&[(822.0, 456.0, 0.002), (1130.0, 456.0, 0.002), (1130.0, 512.0, 0.002), (822.0, 512.0, 0.002)], 2), &[o(912.0), o(1015.0)], 0.0070, 0.0012).go(-x - 0.0058, 0.0, 0.0).pt(STEEL)); heads(a, -1.0, x + 0.0093, 0.0042, &[(848.0, 486.0), (1088.0, 486.0)]);
    for u in [912.0, 1015.0] { let c = q(u, 486.0); a.add(block(0.0012, 0.0078, 0.0240, 0.0).go(-x - 0.0025, c.1, c.0).pt(VOID)); }
    // sling loops on the right
    for (f, r) in [(0.1300, 0.0235), (-0.5450, 0.0268)] { a.add(slab(&rrect(0.0, 0.0, 0.0150, 0.0230, 0.0050, 3), &[rrect(0.0, 0.0, 0.0090, 0.0170, 0.0030, 2)], 0.0034, 0.0008).go(r + 0.0055, A - 0.004, f).pt(STEEL)); }
}
/// Trigger group: flat pressed frame, open guard in front, curved trigger, hammer spur behind.
fn trigger(a: &mut Asm, pull: &mut Asm) {
    let t = 0.0240; a.add(plate(&poly(&[(470.0, 512.0, 0.0), (702.0, 512.0, 0.0), (696.0, 640.0, 0.003), (704.0, 662.0, 0.003), (738.0, 672.0, 0.0015), (734.0, 694.0, 0.002), (700.0, 700.0, 0.004), (680.0, 728.0, 0.002), (566.0, 728.0, 0.002), (545.0, 712.0, 0.002), (545.0, 575.0, 0.002), (470.0, 575.0, 0.0)], 3), &[], t, 0.0024).pt(STEEL));
    a.add(plate(&poly(&[(560.0, 556.0, 0.0), (455.0, 556.0, 0.007), (430.0, 585.0, 0.006), (430.0, 672.0, 0.008), (562.0, 728.0, 0.0), (562.0, 700.0, 0.0), (447.0, 655.0, 0.005), (447.0, 592.0, 0.005), (468.0, 575.0, 0.004), (560.0, 575.0, 0.0)], 3), &[], 0.0190, 0.0022).pt(STEEL));
    pull.add(plate(&poly(&[(512.0, 568.0, 0.0), (552.0, 568.0, 0.0), (552.0, 640.0, 0.004), (518.0, 676.0, 0.002), (506.0, 668.0, 0.002), (530.0, 632.0, 0.010), (528.0, 595.0, 0.008)], 4), &[], 0.0096, 0.0018).pt(STEEL));
    // front lug and rear block that hang the group on the tube, hammer with its thumb spur
    a.add(plate(&poly(&[(424.0, 505.0, 0.0), (474.0, 505.0, 0.0), (474.0, 554.0, 0.002), (424.0, 554.0, 0.003)], 2), &[], 0.0170, 0.0014).pt(STEEL)); a.add(plate(&poly(&[(698.0, 505.0, 0.0), (752.0, 505.0, 0.0), (752.0, 562.0, 0.003), (735.0, 584.0, 0.002), (698.0, 584.0, 0.0)], 2), &[], 0.0170, 0.0014).pt(STEEL));
    a.add(plate(&poly(&[(700.0, 575.0, 0.0), (722.0, 575.0, 0.0), (735.0, 598.0, 0.003), (766.0, 604.0, 0.0015), (762.0, 620.0, 0.0015), (735.0, 618.0, 0.003), (704.0, 650.0, 0.0)], 2), &[], 0.0090, 0.0014).pt(STEEL));
    for s in [1.0, -1.0] { heads(a, s, t * 0.5, 0.0034, &[(527.0, 557.0), (678.0, 535.0), (580.0, 655.0), (665.0, 670.0)]); heads(a, s, t * 0.5, 0.0022, &[(627.0, 562.0)]); }
}
/// Wooden grip scales: flat flanks with upright grooves, one screw each.
fn grips(a: &mut Asm) {
    a.add(plate(&poly(&[(569.0, 722.0, 0.001), (678.0, 722.0, 0.001), (694.0, 890.0, 0.006), (690.0, 912.0, 0.005), (562.0, 912.0, 0.005), (562.0, 890.0, 0.006)], 3), &[], 0.0310, 0.0060).pt(NUT));
    a.add(plate(&poly(&[(982.0, 556.0, 0.0), (1164.0, 556.0, 0.0), (1164.0, 590.0, 0.004), (1130.0, 636.0, 0.010), (1126.0, 838.0, 0.0), (1112.0, 858.0, 0.006), (1016.0, 858.0, 0.006), (1004.0, 838.0, 0.0), (1012.0, 640.0, 0.010), (982.0, 594.0, 0.004)], 3), &[], 0.0310, 0.0060).pt(NUT));
    a.add(block(0.0330, 0.0070, 0.0600, 0.0014).go(0.0, A - 0.0350, -0.1540).pt(STEEL));
    for s in [1.0, -1.0] { for i in 0..7 { for (u, v0, v1) in [(591.0 + 13.0 * i as f32, 748.0, 886.0), (1027.0 + 13.0 * i as f32, 622.0, 832.0)] { let (b, c) = (q(u, v0), q(u, v1)); a.add(block(0.0016, b.1 - c.1, 0.0022, 0.0).go(s * 0.0158, (b.1 + c.1) * 0.5, b.0).pt(NUT)); } } heads(a, s, 0.0160, 0.0052, &[(628.0, 826.0), (1066.0, 710.0)]); }
}
/// Folding iron sights, raised. Both centres lie on the sight line.
fn sights(a: &mut Asm) {
    for s in [1.0, -1.0] {
        a.add(plate(&poly(&[(88.0, 404.0, 0.0), (85.0, 330.0, 0.004), (110.0, 314.0, 0.003), (268.0, 314.0, 0.003), (287.0, 332.0, 0.004), (287.0, 376.0, 0.002), (270.0, 404.0, 0.0)], 2), &[hole(153.0, 341.0, 0.0036), hole(213.0, 339.0, 0.0036)], 0.0032, 0.0008).go(s * 0.0110, 0.0, 0.0).pt(STEEL));
        a.add(plate(&poly(&[(866.0, 388.0, 0.0), (866.0, 326.0, 0.003), (884.0, 302.0, 0.003), (930.0, 320.0, 0.004), (1010.0, 320.0, 0.004), (1040.0, 298.0, 0.003), (1064.0, 316.0, 0.003), (1064.0, 388.0, 0.0)], 2), &[], 0.0034, 0.0008).go(s * 0.0145, 0.0, 0.0).pt(STEEL));
    }
    a.add(block(0.0200, 0.0100, 0.0600, 0.0010).go(0.0, A + 0.0270, 0.1550).pt(STEEL)); a.add(block(0.0270, 0.0080, 0.0640, 0.0010).go(0.0, A + 0.0370, -0.1180).pt(STEEL));
    // front: arm leaning slightly back, thin blade between two ears
    a.add(plate(&poly(&[(98.0, 380.0, 0.0), (104.0, 310.0, 0.004), (118.0, 236.0, 0.0), (146.0, 236.0, 0.0), (138.0, 310.0, 0.006), (136.0, 380.0, 0.0)], 2), &[], 0.0110, 0.0014).pt(STEEL)); let f = q(132.0, 0.0).0;
    a.add(block(0.0170, 0.0040, 0.0095, 0.0008).go(0.0, A + 0.0765, f).pt(STEEL)); a.add(block(0.0020, 0.0080, 0.0030, 0.0).go(0.0, SIGHT - 0.0040, f).pt(STEEL)); for s in [1.0, -1.0] { a.add(block(0.0016, 0.0130, 0.0080, 0.0004).go(s * 0.0076, A + 0.0840, f).pt(STEEL)); } a.add(rod(0.0030, 0.0290, 0.0006, 8).right().go(-0.0145, A + 0.0400, q(118.0, 0.0).0).pt(STEEL));
    // rear: ladder leaf with the sliding notch
    a.add(slab(&rnd(&[(-0.0115, A + 0.0380, 0.0), (0.0115, A + 0.0380, 0.0), (0.0115, A + 0.1040, 0.004), (-0.0115, A + 0.1040, 0.004)], 3), &[rrect(0.0, A + 0.0780, 0.0125, 0.0400, 0.0015, 1)], 0.0036, 0.0008).go(0.0, 0.0, LEAF).pt(STEEL));
    a.add(slab(&pts(&[(-0.0150, SIGHT - 0.0100), (0.0150, SIGHT - 0.0100), (0.0150, SIGHT), (0.0026, SIGHT), (0.0026, SIGHT - 0.0052), (-0.0026, SIGHT - 0.0052), (-0.0026, SIGHT), (-0.0150, SIGHT)]), &[], 0.0070, 0.0005).go(0.0, 0.0, LEAF).pt(STEEL)); a.add(rod(0.0030, 0.0360, 0.0006, 8).right().go(-0.0180, A + 0.0460, LEAF).pt(STEEL));
}
/// 85 mm warhead with its fluted cone, nozzle block with six tabs, olive motor tube down the bore.
fn rocket(a: &mut Asm) {
    let t = M + HEAD; let w = |p: &[(f32, f32)]| -> Vec<(f32, f32)> { p.iter().map(|&(r, d)| (r, t - d)).collect() };
    a.add(lathe(&w(&[(0.0, 0.0245), (0.0092, 0.0245), (0.0092, 0.0040), (0.0076, 0.0), (0.0, 0.0)]), 0.0006, 16).pt(BARE));
    a.add(lathe(&w(&[(0.0, 0.0520), (0.0136, 0.0520), (0.0122, 0.0260), (0.0108, 0.0235), (0.0, 0.0235)]), 0.0008, 20).pt(OLIVE));
    // shell: tail cone, belt with its step, front cone
    a.add(lathe(&w(&[(0.0, HEAD), (0.0212, HEAD), (0.0212, 0.3230), (0.0245, 0.2980), (0.0300, 0.2680), (0.0362, 0.2360), (0.0405, 0.2100), (0.0425, 0.1880), (0.0425, 0.1650), (0.0412, 0.1520), (0.0388, 0.1490), (0.0366, 0.1470), (0.0338, 0.1300), (0.0268, 0.0920), (0.0190, 0.0560), (0.0165, 0.0500), (0.0, 0.0500)]), 0.0, 28).pt(OLIVE));
    let slope = ((0.0338f32 - 0.0190) / 0.0740).atan(); for i in 0..8 { let an = (i as f32 + 0.5) / 8.0 * TAU; a.add(block(0.0060, 0.0026, 0.0760, 0.0009).rx(-slope).go(0.0, 0.0272, 0.0).rz(an).go(0.0, A, t - 0.0935).pt(OLIVE)); }
    // nozzle block: six low tabs lying on the neck (real part of the round), dark ring between them and the mouth of the tube
    a.add(lathe(&w(&[(0.0190, 0.3530), (0.0228, 0.3530), (0.0228, 0.3260), (0.0200, 0.3215)]), 0.0008, 24).pt(OLIVE)); a.add(lathe(&w(&[(0.0190, 0.3595), (0.0217, 0.3595), (0.0217, 0.3525), (0.0190, 0.3525)]), 0.0, 20).pt(VOID));
    for i in 0..6 { let an = i as f32 / 6.0 * TAU; a.add(block(0.0150, 0.0050, 0.0260, 0.0012).rx(-0.05).go(0.0, 0.0228, 0.0).rz(an).go(0.0, A, t - 0.3390).pt(OLIVE)); }
    // motor tube with two bands, end cap
    a.add(lathe(&[(0.0, M - TAIL), (0.0192, M - TAIL), (0.0192, M + 0.004), (0.0, M + 0.004)], 0.0010, 14).pt(OLIVE)); for d in [0.018, 0.200, 0.235] { a.add(lathe(&[(0.0185, M - d - 0.008), (0.0199, M - d - 0.008), (0.0199, M - d), (0.0185, M - d)], 0.0, 14).pt(BARE)); }
}
/// The same round in flight, nose to -Z, centred: four blades have sprung out of the tail and a small turbine at its end keeps it turning.
pub fn flying() -> Built {
    let mut a = Asm::default(); rocket(&mut a); let blade = pts(&[(-0.212, 0.0170), (-0.190, 0.0170), (-0.262, 0.1500), (-0.288, 0.1500)]);
    for i in 0..4 { let t = i as f32 * FRAC_PI_2 + FRAC_PI_2 * 0.5; let set = |m: MeshData| m.rz(t).go(0.0, A, 0.0); a.add(set(plate(&blade, &[], 0.0034, 0.0008)).pt(BARE)); a.add(set(block(0.0120, 0.0100, 0.0300, 0.0015).go(0.0, 0.0215, -0.2020)).pt(OLIVE)); }
    for i in 0..6 { let t = i as f32 / 6.0 * TAU; a.add(block(0.0022, 0.0200, 0.0170, 0.0).ry(0.45).go(0.0, 0.0280, -0.3380).rz(t).go(0.0, A, 0.0).pt(BARE)); }
    let mid = g(0.0, A, (M + HEAD + M - TAIL) * 0.5); let mut b = Asm::default(); b.add(a.0.at(-mid)); (b.done(0.26, 0.06, false), vec![])
}
#[cfg(test)]
mod tests {
    use super::*;
    fn near(m: &MeshData, p: Vec3) -> f32 { m.idx.chunks(3).flat_map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (0..=10).flat_map(move |i| (0..=10 - i).map(move |j| (a * i as f32 + b * j as f32 + c * (10 - i - j) as f32) / 10.0)) }).map(|q| q.distance(p)).fold(f32::MAX, f32::min) }
    #[test] fn sockets_on_geometry() { let [(_, b), (_, r), _] = groups(); let (lo, hi) = b.0.bounds(); assert!((lo.z - S.muzzle.z).abs() < 0.002 && (hi.z - BLAST.z).abs() < 0.002); for (n, m, p) in [("left_hand", &b.0, S.left_hand), ("eject", &b.0, S.eject), ("sight", &b.0, S.sight), ("rocket", &r.0, PARTS[0].hand.unwrap_or_default())] { let d = near(m, p); println!("rocket_launcher {n} {:.1} mm", d * 1000.0); assert!(d < 0.005, "{n} {d}"); } }
    #[test] fn within_budget() { let l = lods(); println!("rocket_launcher {:?}", l.iter().map(|l| l.0.tris()).collect::<Vec<_>>()); assert!((8_000..=15_000).contains(&l[0].0.tris())); assert!(l.windows(2).all(|w| w[1].0.tris() < w[0].0.tris())); }
    /// The tail runs in the bore without touching it, and is clear of the tube after `travel`.
    #[test] fn rocket_fits_and_leaves() { assert!(0.0199 < CAL && PARTS[0].travel >= TAIL); }
}
