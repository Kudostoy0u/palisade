//! Heavy semi-automatic rifle for .50 cartridges: long eight-sided sheet steel receiver with two rows of slots, fluted barrel that slides back at every shot,
//! arrow-shaped muzzle brake with open sides, ten-round box magazine in a slanted well, skeleton butt, telescope on a full-length rail, folded two-leg rest.
//! Real size (published): 1448 mm overall, 737 mm barrel, about 25 mm barrel recoil. Outlines in metres from the palm: (forward, y, corner radius), read
//! off a square side photo (0.74 mm per pixel). Widths: brake 57 and magazine 37 from a front photo; receiver 57 because its section is a regular
//! octagon (the front photo gives 59 +-8). Not measured: well 50, butt frame 30, pad 42, carrying handle 22 mm, the bolt's 150 mm of travel, bolt head.
//! Ours, not from the real gun: the number S 60114, and the carrying handle folded up on the left (in the photo it hangs below).
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

/// Bore height = centre of the octagon, its half width, half the length of one side.
const BORE: f32 = 0.0934; const HALF: f32 = 0.02865; const SIDE: f32 = 0.01187; const TOP: f32 = BORE + HALF;
const MUZZLE: f32 = 1.1100; const REAR: f32 = -0.3036; const FRONT: f32 = 0.6437;
/// Ejection port: rear end, slope of its top edge from and to, front end; bottom, low top, high top.
const PORT: ([f32; 4], [f32; 3]) = ([0.0117, 0.0725, 0.1017, 0.2735], [0.0886, 0.1024, 0.1120]);
/// Telescope: axis height, rear lens.
const AXIS: f32 = 0.1730; const LENS: f32 = -0.0300;
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, BORE - HALF, 0.3150), eject: g(0.0225, 0.0957, 0.1800), mag: g(0.0, -0.0300, 0.1790), sight: g(0.0, AXIS, LENS) };

// finishes of docs/ART_BIBLE.md 7: dark steel, bare steel, black polymer, rubber; then the dark of openings
// dark steel three times, one step apart so that the bake can tell them: receiver, telescope (smoother), magazine (rougher)
const STEEL: Pt = pt(Mat::MetalPainted, 0x42464B, 0.20); const BARE: Pt = pt(Mat::MetalPainted, 0x7C7F82, 0.2); const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.12); const RUBBER: Pt = pt(Mat::Rubber, 0x282A2C, 0.10);
const SCOPE: Pt = pt(Mat::MetalPainted, 0x42464D, 0.20); const MAGS: Pt = pt(Mat::MetalPainted, 0x42464E, 0.20); const MARK: Pt = pt(Mat::Flat, 0x8B8D8C, 0.0);
const HOLE: Pt = pt(Mat::GunPolymer, 0x0C0D0F, 0.0);

type Out = &'static [(f32, f32, f32)];
const PAD: Out = &[(-0.3036, 0.1190, 0.0), (-0.3300, 0.1190, 0.0060), (-0.3385, 0.1080, 0.0060), (-0.3300, 0.0580, 0.0300), (-0.3300, 0.0350, 0.0300), (-0.3350, 0.0005, 0.0060), (-0.3270, -0.0085, 0.0060), (-0.3036, -0.0160, 0.0)];
const FRAME: Out = &[(-0.3036, 0.0700, 0.0), (-0.3036, -0.0160, 0.0), (-0.2980, -0.0175, 0.0020), (-0.1810, -0.0025, 0.0030), (-0.1480, 0.0650, 0.0), (-0.1480, 0.0700, 0.0)];
const FRAME_HOLE: Out = &[(-0.2916, 0.0640, 0.0020), (-0.2916, 0.0120, 0.0020), (-0.1794, 0.0279, 0.0030), (-0.1600, 0.0640, 0.0020)];
const HOUSING: Out = &[(-0.0330, 0.0660, 0.0), (-0.0016, 0.0334, 0.0040), (0.0930, 0.0334, 0.0), (0.0930, 0.0660, 0.0)];
const BOW: Out = &[(0.0290, 0.0350, 0.0), (0.0335, 0.0040, 0.0060), (0.0660, -0.0050, 0.0200), (0.0930, 0.0060, 0.0), (0.0930, 0.0350, 0.0)];
const BOW_HOLE: Out = &[(0.0365, 0.0320, 0.0020), (0.0378, 0.0072, 0.0050), (0.0660, -0.0008, 0.0180), (0.0895, 0.0090, 0.0030), (0.0895, 0.0320, 0.0020)];
const TRIGGER: Out = &[(0.0540, 0.0370, 0.0), (0.0640, 0.0370, 0.0), (0.0625, 0.0260, 0.0080), (0.0612, 0.0160, 0.0100), (0.0668, 0.0042, 0.0010), (0.0640, 0.0025, 0.0010), (0.0565, 0.0120, 0.0100), (0.0545, 0.0240, 0.0080)];
const WELL: Out = &[(0.0913, 0.0880, 0.0), (0.0913, 0.0060, 0.0030), (0.2760, 0.0416, 0.0040), (0.2955, 0.0810, 0.0030), (0.2955, 0.0880, 0.0)];
const MAG: Out = &[(0.1056, 0.0750, 0.0), (0.1056, -0.0740, 0.0020), (0.2522, -0.0505, 0.0020), (0.2522, 0.0750, 0.0)];
/// Magazine catch: a paddle behind the magazine, below the well.
const CATCH: Out = &[(0.0985, 0.0130, 0.0), (0.1050, 0.0130, 0.0), (0.1046, 0.0020, 0.0030), (0.0932, -0.0150, 0.0015), (0.0888, -0.0132, 0.0015), (0.0985, 0.0020, 0.0040)];

/// This gun is 1.45 m long: faces are split at 0.24 m, not at the usual 0.12, for the same density along its length.
pub fn build() -> Built { (asm().done(0.24, 0.06, false), vec![]) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// The gun sorted by what moves, all in gun space at rest.
pub fn groups() -> [(&'static str, Asm); 5] {
    let (mut a, mut b, mut c, mut m, mut t) = (Asm::default(), Asm::default(), Asm::default(), Asm::default(), Asm::default());
    receiver(&mut a); shroud(&mut a); lower(&mut a); butt(&mut a); sights(&mut a); telescope(&mut a); legs(&mut a); handle(&mut a); marks(&mut a);
    barrel(&mut b); brake(&mut b); bolt(&mut c); magazine(&mut m); t.add(plate(&rnd(TRIGGER, 3), &[], 0.0085, 0.0018).pt(STEEL));
    [("body", a), ("barrel", b), ("bolt", c), ("mag", m), ("trigger", t)]
}
pub const PARTS: &[Part] = &[
    Part { name: "barrel", motion: Motion::Slide, moves: Moves::Shot, pivot: g(0.0, BORE, FRONT), axis: Vec3::Z, travel: 0.025, hand: None },
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: S.eject, axis: Vec3::Z, travel: 0.150, hand: Some(g(0.0560, 0.0775, 0.2630)) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: Vec3::NEG_Y, travel: 0.125, hand: Some(g(-0.0175, -0.0300, 0.1790)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, 0.0400, 0.0590), axis: Vec3::NEG_X, travel: 0.16, hand: None },
];

/// Extrude an outline drawn in (x, y) along the barrel from `f0` to `f1`.
fn along(o: &[Vec2], holes: &[Vec<Vec2>], f0: f32, f1: f32, bevel: f32) -> MeshData { slab(o, holes, f1 - f0, bevel).at(vec3(0.0, 0.0, -(f0 + f1) * 0.5)) }

/// Flat strip on a side face at `x` (its sign picks the side) from one (forward, y) point to another.
fn strip(x: f32, a: (f32, f32), b: (f32, f32), w: f32) -> MeshData {
    let (p, q) = (g(x, a.1, a.0), g(x, b.1, b.0)); let n = Vec3::X * x.signum(); let s = (q - p).normalize_or_zero().cross(n) * w * 0.5; let mut m = MeshData::new();
    for c in [p - s, p + s, q + s, q - s] { m.verts.push(Vertex::new(c, n, vec2(-c.z, c.y))) } let u = (m.verts[1].p() - m.verts[0].p()).cross(m.verts[2].p() - m.verts[0].p()).dot(n) > 0.0; m.idx.extend(if u { [0u32, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] }); m
}

/// Middle version by simplifying; far version from a few plain bodies on the same outlines, so that the silhouette stays whole.
pub fn lods() -> Vec<(MeshData, f32)> { let m = build().0; let mut l = part_lods(&m); if l.len() < 3 { return l } let d = l[0].1; 
    let (mut a, mut r) = (Asm::default(), Asm::default()); for f in [receiver, lower, butt, sights, legs, handle, brake, bolt, magazine] { f(&mut a) } a.add(plate(&rnd(TRIGGER, 2), &[], 0.0085, 0.0).pt(STEEL)); rounds(&mut r);
    l[1].0 = reduce(&a.done(0.24, 0.06, false), d * 0.0012, d * LOD_ERR).with(r.done(0.24, 0.06, false)); l[2].0 = far().done(0.24, 0.06, false); l }
const LOD_ERR: f32 = 0.0003;
/// Section of the receiver with narrow cut corners, so that its sides shade flat.
fn octagon() -> Vec<Vec2> { rnd(&ngon(0.0, BORE, HALF / (FRAC_PI_4 * 0.5).cos(), 8, 0.5).iter().map(|p| (p.x, p.y, 0.0030)).collect::<Vec<_>>(), 1) }
/// What the simplifier would twist, built anew with fewer sides: slotted shroud, barrel, telescope.
fn rounds(a: &mut Asm) {
    a.add(along(&octagon(), &[], PORT.0[3], FRONT, 0.0).pt(STEEL)); for i in [1, 3, 5, 7] { for k in 0..8 { let f = 0.3873 + 0.0296 * k as f32; for (l, w) in [(0.0107, 0.0072), (0.0080, 0.0122)] { a.add(strip(HALF + 0.0002 + 0.02 * (l - 0.0080), (f - l, 0.0), (f + l, 0.0), w).rz(i as f32 * FRAC_PI_4).go(0.0, BORE, 0.0).pt(HOLE)); } } }
    let ring = |r: f32, f: f32| -> Vec<Vec3> { (0..12).map(|i| { let t = (i as f32 + 0.5) / 12.0 * TAU; g(r * t.cos(), BORE + r * t.sin(), f) }).collect() }; a.add(skin(&[ring(0.0138, 0.6400), ring(0.0133, 1.0150)], 40.0).pt(STEEL)); a.add(rod(0.0185, 0.0060, 0.0, 12).fwd().go(0.0, BORE, 0.2690).pt(BARE));
    a.add(turn(&[(0.0, 0.0), (0.0205, 0.0), (0.0205, 0.0480), (0.0185, 0.0580), (0.0215, 0.0650), (0.0215, 0.0900), (0.0150, 0.0990), (0.0150, 0.2300), (0.0295, 0.3000), (0.0295, 0.3500), (0.0, 0.3500)], 0.0, 14).fwd().go(0.0, AXIS, LENS).pt(SCOPE)); a.add(rod(0.0262, 0.0004, 0.0, 14).fwd().go(0.0, AXIS, LENS + 0.3500).pt(HOLE)); a.add(rod(0.0165, 0.0004, 0.0, 12).fwd().go(0.0, AXIS, LENS - 0.0004).pt(HOLE));
    let f = LENS + 0.1750; a.add(rod(0.0185, 0.0320, 0.0, 12).fwd().go(0.0, AXIS, f - 0.0160).pt(SCOPE)); for r in 0..3 { a.add(rod(0.0130, 0.0370, 0.0, 10).rz(FRAC_PI_2 * (1.0 - r as f32)).go(0.0, AXIS, f).pt(SCOPE)); }
    for f in [LENS + 0.1290, LENS + 0.2170] { a.add(rod(0.0195, 0.0200, 0.0, 12).fwd().go(0.0, AXIS, f - 0.0100).pt(SCOPE)); a.add(block(0.0170, AXIS - TOP - 0.0100, 0.0200, 0.0).go(0.0, (TOP + AXIS - 0.0100) * 0.5, f).pt(SCOPE)); a.add(block(0.0460, 0.0080, 0.0160, 0.0).go(0.0, AXIS, f).pt(SCOPE)); }
}
fn far() -> Asm {
    let mut a = Asm::default(); let raw = |o: &[(f32, f32, f32)]| o.iter().map(|p| vec2(p.0, p.1)).collect::<Vec<_>>(); let c = |f0: f32, f1: f32, y0: f32, y1: f32, w: f32| block(w, y1 - y0, f1 - f0, 0.0).go(0.0, (y0 + y1) * 0.5, (f0 + f1) * 0.5);
    a.add(along(&octagon(), &[], REAR, FRONT, 0.0).pt(STEEL)); for i in [1, 3, 5, 7] { for k in 0..4 { let f = 0.3780 + 0.0592 * k as f32; a.add(strip(HALF + 0.0004, (f, 0.0), (f + 0.0480, 0.0), 0.0100).rz(i as f32 * FRAC_PI_4).go(0.0, BORE, 0.0).pt(HOLE)); } }
    a.add(strip(HALF + 0.0004, (PORT.0[0], 0.0966), (PORT.0[3], 0.0966), 0.0160).pt(HOLE)); a.add(strip(HALF + 0.0007, (0.0660, 0.0955), (0.2600, 0.0955), 0.0125).pt(STEEL)); a.add(block(0.0300, 0.0130, 0.0100, 0.0).go(0.0400, 0.0860, 0.2600).pt(STEEL));
    a.add(c(REAR, 0.0913, 0.0640, 0.0900, 0.0470).pt(STEEL)); a.add(plate(&raw(HOUSING), &[], 0.0340, 0.0).pt(STEEL)); a.add(plate(&raw(BOW), &[raw(BOW_HOLE)], 0.0130, 0.0).pt(STEEL)); a.add(plate(&raw(TRIGGER), &[], 0.0085, 0.0).pt(STEEL)); a.add(plate(&raw(WELL), &[], 0.0500, 0.0).pt(STEEL)); a.add(plate(&raw(MAG), &[], 0.0370, 0.0).pt(MAGS)); a.add(plate(&raw(CATCH), &[], 0.0160, 0.0).pt(STEEL));
    a.add(hand_grip(&[0, 2, 5, 7, 9], 8).pt(BLACK)); a.add(plate(&raw(FRAME), &[raw(FRAME_HOLE)], 0.0300, 0.0).pt(STEEL)); a.add(plate(&raw(PAD), &[], 0.0420, 0.0).pt(RUBBER));
    let ring = |r: f32, f: f32| -> Vec<Vec3> { (0..8).map(|i| { let t = (i as f32 + 0.5) / 8.0 * TAU; g(r * t.cos(), BORE + r * t.sin(), f) }).collect() }; a.add(skin(&[ring(0.0138, 0.6400), ring(0.0133, 1.0150)], 60.0).pt(STEEL));
    a.add(c(1.0139, 1.0290, BORE - 0.0185, BORE + 0.0185, 0.0400).pt(STEEL)); let [r0, r1] = WINDOWS.map(|(f, l)| rrect(f, BORE, l, 0.0326, 0.0, 1)); a.add(plate(&pts(&[(1.0265, BORE - 0.0205), (1.0908, BORE - 0.0205), (1.0908, BORE + 0.0205), (1.0265, BORE + 0.0205)]), &[r0, r1], 0.0570, 0.0).pt(STEEL)); a.add(nose().pt(STEEL)); a.add(c(1.0980, MUZZLE, BORE - 0.0095, BORE + 0.0095, 0.0190).pt(STEEL));
    a.add(c(0.0500, 0.6320, TOP, TOP + 0.0090, 0.0210).pt(STEEL)); a.add(c(0.0020, 0.0460, TOP, TOP + 0.0190, 0.0230).pt(STEEL)); a.add(c(0.5610, 0.6250, TOP + 0.0090, TOP + 0.0215, 0.0180).pt(STEEL));
    a.add(turn(&[(0.0, 0.0), (0.0205, 0.0), (0.0215, 0.0900), (0.0150, 0.0990), (0.0150, 0.2300), (0.0295, 0.3000), (0.0295, 0.3500), (0.0, 0.3500)], 0.0, 8).fwd().go(0.0, AXIS, LENS).pt(SCOPE)); let f = LENS + 0.1750; a.add(block(0.0740, 0.0230, 0.0230, 0.0).go(0.0, AXIS, f).pt(SCOPE)); a.add(block(0.0230, 0.0370, 0.0230, 0.0).go(0.0, AXIS + 0.0185, f).pt(SCOPE));
    for f in [LENS + 0.1290, LENS + 0.2170] { a.add(c(f - 0.0100, f + 0.0100, TOP, AXIS, 0.0290).pt(SCOPE)); }
    a.add(plate(&pts(&[(0.3580, 0.0375), (0.5880, 0.0390), (0.5940, 0.0480), (0.5850, 0.0640), (0.5700, 0.0560), (0.3580, 0.0525)]), &[], 0.0110, 0.0).at(Vec3::X * 0.0160).both().pt(STEEL));
    a.add(plate(&pts(&[(0.2520, LIFT - 0.0230), (0.3740, LIFT - 0.0230), (0.3740, LIFT), (0.2520, LIFT)]), &[], 0.0180, 0.0).at(Vec3::X * SIDEWAYS).pt(BLACK)); a.add(block(0.0076, 0.0420, 0.0076, 0.0).go(SIDEWAYS, LIFT - 0.0410, 0.3700).pt(STEEL)); a
}

// ---------- receiver ----------
fn receiver(a: &mut Asm) {
    // rear: upper half of the octagon, with the port cut into its right side; the port's top edge climbs from y1 to y2
    let ([f0, fa, fb, f2], [y0, y1, y2]) = PORT; let e = BORE + SIDE; let left = [(-HALF, y0, 0.0), (-HALF, e, 0.0030), (-SIDE, TOP, 0.0030), (SIDE, TOP, 0.0030)]; let shape = |r: &[(f32, f32, f32)]| { let mut p = left.to_vec(); p.extend_from_slice(r); rnd(&p, 2) };
    a.add(along(&shape(&[(HALF, e, 0.0030), (HALF, y0, 0.0)]), &[], REAR, f0, 0.0010).pt(STEEL));
    a.add(along(&shape(&[(HALF, e, 0.0), (HALF, y1, 0.0), (0.0080, y1, 0.0), (0.0080, y0, 0.0)]), &[], f0, fa, 0.0).pt(STEEL));
    a.add(along(&shape(&[(SIDE + TOP - y2, y2, 0.0), (0.0080, y2, 0.0), (0.0080, y0, 0.0)]), &[], fb, f2, 0.0).pt(STEEL));
    let cut = |t: f32, f: f32| -> Vec<Vec3> { let (x, k) = if t < e { (HALF, (HALF, e)) } else { let x = SIDE + TOP - t; (x, (x - 0.0002, t + 0.0002)) }; shape(&[(k.0, k.1, 0.0), (x, t, 0.0), (0.0080, t, 0.0), (0.0080, y0, 0.0)]).iter().rev().map(|p| g(p.x, p.y, f)).collect() };
    a.add(skin(&[cut(y1, fa), cut(e, fa + (fb - fa) * (e - y1) / (y2 - y1)), cut(y2, fb)], 25.0).pt(STEEL)); a.add(block(0.0010, y2 - y0, f2 - f0, 0.0).go(0.0086, (y0 + y2) * 0.5, (f0 + f2) * 0.5).pt(HOLE));
    // return spring on its rod behind the bolt
    a.add(rod(0.0043, 0.0600, 0.0, 10).fwd().go(0.0160, 0.0939, f0).pt(STEEL)); for f in [0.0162, 0.0251, 0.0332, 0.0428] { a.add(rod(0.0060, 0.0017, 0.0, 12).fwd().go(0.0160, 0.0939, f).pt(STEEL)); } a.add(rod(0.0056, 0.0086, 0.0006, 12).fwd().go(0.0160, 0.0939, 0.0472).pt(STEEL));
    // cross pin at the back, slanted bar beside it
    a.add(rod(0.0035, 0.0030, 0.0006, 10).right().go(HALF - 0.0012, 0.0958, -0.2960).both().pt(STEEL)); a.add(cable(&[g(0.0150, 0.1189, -0.2840), g(0.0275, 0.1064, -0.2620)], 0.0022, 6).pt(STEEL));
}
/// Front of the receiver around the barrel: eight plates; the four slanted ones have eight slots each.
fn shroud(a: &mut Asm) {
    let f2 = PORT.0[3];
    let slots: Vec<Vec<Vec2>> = (0..8).map(|i| rrect(0.3873 + 0.0296 * i as f32, 0.0, 0.0215, 0.0125, 0.0062, 3)).collect();
    for i in 0..8 { let o = pts(&[(f2, -SIDE), (FRONT, -SIDE), (FRONT, SIDE), (f2, SIDE)]); let h: &[Vec<Vec2>] = if i % 2 == 1 { &slots } else { &[] }; a.add(plate(&o, h, 0.0030, 0.0).at(Vec3::X * (HALF - 0.0015)).rz(i as f32 * FRAC_PI_4).go(0.0, BORE, 0.0).pt(STEEL)); }
    let oct = |r: f32| ngon(0.0, BORE, r / (FRAC_PI_4 * 0.5).cos(), 8, 0.5); a.add(along(&oct(HALF - 0.0012), &[ngon(0.0, BORE, 0.0160, 20, 0.0)], FRONT - 0.0070, FRONT - 0.0020, 0.0008).pt(STEEL)); a.add(along(&oct(HALF - 0.0020), &[], f2, f2 + 0.0040, 0.0).pt(HOLE));
}
/// Lower receiver, trigger housing, magazine well with its catch, grip.
fn lower(a: &mut Asm) {
    // the octagon goes on below the port as a lip; the well hangs 4 mm inside it
    let w = 0.0235; a.add(along(&rnd(&[(-w, 0.0640, 0.0020), (w, 0.0640, 0.0020), (w, 0.0765, 0.0), (HALF, BORE - SIDE, 0.0), (HALF, 0.0880, 0.0), (-HALF, 0.0880, 0.0), (-HALF, BORE - SIDE, 0.0), (-w, 0.0765, 0.0)], 2), &[], REAR, 0.0950, 0.0008).pt(STEEL));
    a.add(along(&pts(&[(-w, 0.0765), (w, 0.0765), (HALF, BORE - SIDE), (HALF, 0.0880), (-HALF, 0.0880), (-HALF, BORE - SIDE)]), &[], 0.0950, PORT.0[3], 0.0).pt(STEEL));
    a.add(plate(&rnd(HOUSING, 3), &[], 0.0340, 0.0020).pt(STEEL)); a.add(plate(&rnd(BOW, 3), &[rnd(BOW_HOLE, 3)], 0.0130, 0.0010).pt(STEEL));
    // two slanted cheeks, a wall behind and one in front, dark lid over the magazine
    a.add(plate(&rnd(WELL, 2), &[], 0.0050, 0.0016).at(Vec3::X * 0.0225).both().pt(STEEL)); a.add(block(0.0420, 0.0760, 0.0100, 0.0).go(0.0, 0.0500, 0.0985).pt(STEEL)); a.add(block(0.0420, 0.0420, 0.0220, 0.0020).go(0.0, 0.0655, 0.2660).pt(STEEL)); a.add(block(0.0420, 0.0040, 0.1700, 0.0).go(0.0, 0.0770, 0.1830).pt(HOLE));
    // magazine catch: wide paddle with three grooves for the thumb, on a pin through both cheeks
    a.add(plate(&rnd(CATCH, 3), &[], 0.0180, 0.0012).pt(STEEL)); for i in 0..3 { let k = i as f32; a.add(block(0.0150, 0.0010, 0.0014, 0.0).rx(-0.62).go(0.0, -0.0085 + 0.0030 * k, 0.0917 + 0.0021 * k).pt(HOLE)); } a.add(screws(0.0250, 0.0022, &[(0.0112, 0.0985)]).pt(STEEL));
    a.add(screws(0.0170, 0.0045, &[(0.0506, 0.0266)]).pt(STEEL)); a.add(screws(0.0170, 0.0020, &[(0.0590, 0.0086), (0.0460, 0.0547)]).pt(STEEL));
    a.add(hand_grip(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], 16).pt(BLACK));
}
/// The usual rifle grip, photo units of its own; the stations in `at`, `n` points around.
fn hand_grip(at: &[usize], n: u32) -> MeshData {
    let grip = [(-0.0087, 0.0374, 0.0317, 0.0372, 0.0126), (-0.0116, 0.0200, 0.0315, 0.0141, 0.0130), (-0.0212, 0.0059, 0.0240, -0.0017, 0.0134), (-0.0267, -0.0021, 0.0210, -0.0094, 0.0137), (-0.0349, -0.0141, 0.0219, -0.0200, 0.0142), (-0.0404, -0.0221, 0.0150, -0.0285, 0.0144), (-0.0507, -0.0372, 0.0058, -0.0445, 0.0147), (-0.0600, -0.0506, -0.0038, -0.0600, 0.0151), (-0.0618, -0.0535, -0.0026, -0.0642, 0.0152), (-0.0608, -0.0572, -0.0046, -0.0682, 0.0144)];
    skin(&at.iter().filter_map(|i| grip.get(*i)).map(|s: &(f32, f32, f32, f32, f32)| ring(g(0.0, (s.1 + s.3) * 0.5, (s.0 + s.2) * 0.5) * 0.905, Vec3::X * s.4 * 0.905, g(0.0, (s.3 - s.1) * 0.5, (s.2 - s.0) * 0.5) * 0.905, 3.0, n)).collect::<Vec<_>>(), 40.0)
}
/// Skeleton butt with its rubber pad.
fn butt(a: &mut Asm) {
    a.add(plate(&rnd(FRAME, 2), &[rnd(FRAME_HOLE, 3)], 0.0300, 0.0016).pt(STEEL)); a.add(plate(&rnd(PAD, 4), &[], 0.0420, 0.0040).pt(RUBBER));
}
/// Carrying handle, folded up on the left: bent rod from the lower left facet, grip with four finger bumps on its inner edge.
/// `SIDEWAYS` is the plane of the grip, `LIFT` its upper edge; everything stays 60 mm from the left palm.
const SIDEWAYS: f32 = -0.0495; const LIFT: f32 = 0.1376;
fn handle(a: &mut Asm) {
    let mut o = vec![(0.3621, LIFT, 0.0040), (0.3621, LIFT - 0.0215, 0.0020)]; for (f, d) in [(0.3562, 0.0266), (0.3418, 0.0202), (0.3296, 0.0266), (0.3163, 0.0202), (0.3033, 0.0266), (0.2912, 0.0202), (0.2769, 0.0266), (0.2653, 0.0202), (0.2545, 0.0235)] { o.push((f, LIFT - d, 0.0060)); } o.push((0.2520, LIFT - 0.0040, 0.0060)); o.push((0.2580, LIFT, 0.0060));
    let holes: Vec<Vec<Vec2>> = [0.2912, 0.3163, 0.3418].iter().map(|f| ngon(*f, LIFT - 0.0120, 0.0028, 8, 0.0)).collect(); a.add(plate(&rnd(&o, 2), &holes, 0.0220, 0.0022).at(Vec3::X * SIDEWAYS).pt(BLACK));
    a.add(tube(&spline(&[g(-0.0225, 0.0755, 0.3700), g(-0.0345, 0.0690, 0.3700), g(-0.0455, 0.0790, 0.3700), g(SIDEWAYS, 0.1000, 0.3700), g(SIDEWAYS, LIFT - 0.0190, 0.3700), g(SIDEWAYS, LIFT - 0.0125, 0.3600)], 3), &[0.0038], 8).pt(STEEL)); a.add(block(0.0100, 0.0110, 0.0120, 0.0015).rz(FRAC_PI_4).go(-0.0220, 0.0750, 0.3700).pt(STEEL));
}
/// Our own number on the left cheek of the well.
fn marks(a: &mut Asm) {
    // strokes per character in a cell 0.6 wide, 1 high: S 6 0 1 1 4
    const S1: &[(f32, f32, f32, f32)] = &[(0.6, 1.0, 0.0, 1.0), (0.0, 1.0, 0.0, 0.5), (0.0, 0.5, 0.6, 0.5), (0.6, 0.5, 0.6, 0.0), (0.6, 0.0, 0.0, 0.0)]; const SIX: &[(f32, f32, f32, f32)] = &[(0.6, 1.0, 0.0, 1.0), (0.0, 1.0, 0.0, 0.0), (0.0, 0.0, 0.6, 0.0), (0.6, 0.0, 0.6, 0.5), (0.6, 0.5, 0.0, 0.5)];
    const NIL: &[(f32, f32, f32, f32)] = &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.6, 1.0), (0.6, 1.0, 0.6, 0.0), (0.6, 0.0, 0.0, 0.0)]; const ONE: &[(f32, f32, f32, f32)] = &[(0.3, 0.0, 0.3, 1.0), (0.3, 1.0, 0.1, 0.8)]; const FOUR: &[(f32, f32, f32, f32)] = &[(0.45, 0.0, 0.45, 1.0), (0.45, 1.0, 0.0, 0.35), (0.0, 0.35, 0.6, 0.35)];
    let h = 0.0060; for (i, c) in [S1, SIX, NIL, ONE, ONE, FOUR].iter().enumerate() { let f = 0.2050 - i as f32 * h * 0.95 - if i > 0 { 0.0034 } else { 0.0 }; for q in c.iter() { a.add(strip(-0.02506, (f - q.0 * h, 0.0640 + q.1 * h), (f - q.2 * h, 0.0640 + q.3 * h), 0.0008).pt(MARK)); } }
}

// ---------- what recoils ----------
fn barrel(a: &mut Asm) {
    // eight flutes from just before the receiver to just behind the brake
    let r = |f: f32, r: f32, d: f32| -> Vec<Vec3> { (0..32).map(|i| { let t = i as f32 / 32.0 * TAU; let q = r - d * ((t * 8.0).cos() * 1.6).clamp(0.0, 1.0); g(q * t.cos(), BORE + q * t.sin(), f) }).collect() };
    a.add(skin(&[r(0.2780, 0.0140, 0.0), r(0.6750, 0.0139, 0.0), r(0.6900, 0.0139, 0.0030), r(0.9900, 0.0134, 0.0030), r(1.0020, 0.0134, 0.0), r(1.0160, 0.0134, 0.0)], 32.0).pt(STEEL));
    // rear end of the barrel, seen in the front corner of the port across a dark gap from the bolt head
    a.add(rod(0.0185, 0.0080, 0.0006, 20).fwd().go(0.0, BORE, 0.2690).pt(BARE));
}
/// Windows of the brake: centre and length, off the photo.
const WINDOWS: [(f32, f32); 2] = [(1.0429, 0.0284), (1.0749, 0.0273)];
/// Nose of the brake: runs to an edge seen from above and loses a fifth of its height.
fn nose() -> MeshData { let r = |w: f32, h: f32, f: f32| -> Vec<Vec3> { let c = 0.0020; [(w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c), (-w + c, -h), (w - c, -h)].iter().map(|p| g(p.0, BORE + p.1, f)).collect() }; skin(&[r(0.0285, 0.0205, 1.0900), r(0.0060, 0.0167, 1.1063)], 35.0) }
/// Arrow-shaped seen from above, 41 mm high: a clamp behind, a frame with two windows a side, slanted walls inside that throw the gas back, a pointed nose.
fn brake(a: &mut Asm) {
    let (w, h) = (0.0285, 0.0205); let up = |o: &[(f32, f32)], t: f32, y: f32, b: f32| deck(&pts(o), &[], t, b).at(Vec3::Y * y);
    let holes: Vec<Vec<Vec2>> = WINDOWS.iter().map(|(f, l)| rrect(*f, BORE, *l, 0.0326, 0.0040, 2)).collect(); a.add(plate(&rrect(1.05865, BORE, 0.0643, h * 2.0, 0.0012, 1), &holes, 0.0036, 0.0008).at(Vec3::X * (w - 0.0018)).both().pt(STEEL));
    for s in [-1.0, 1.0] { a.add(up(&[(-w + 0.0010, 1.0265), (w - 0.0010, 1.0265), (w - 0.0010, 1.0908), (-w + 0.0010, 1.0908)], 0.0042, BORE + s * (h - 0.0021), 0.0006).pt(STEEL)); }
    let wall = |f: f32, t: f32| up(&[(-w + 0.0020, f), (0.0, f + 0.0180), (w - 0.0020, f), (w - 0.0020, f - t), (0.0, f + 0.0180 - t), (-w + 0.0020, f - t)], h * 2.0 - 0.0080, BORE, 0.0);
    a.add(up(&[(-w + 0.0020, 1.0265), (w - 0.0020, 1.0265), (w - 0.0020, 1.0290), (0.0, 1.0450), (-w + 0.0020, 1.0290)], h * 2.0 - 0.0080, BORE, 0.0).pt(STEEL)); a.add(wall(1.0612, 0.0041).pt(STEEL)); a.add(nose().pt(STEEL));
    a.add(hoop(0.0070, 0.0100, 0.0130, 0.0010, 18).fwd().go(0.0, BORE, MUZZLE - 0.0065).pt(STEEL)); a.add(rod(0.0072, 0.0010, 0.0, 14).fwd().go(0.0, BORE, MUZZLE - 0.0050).pt(HOLE));
    a.add(block(0.0360, 0.0370, 0.0136, 0.0020).go(0.0, BORE, 1.0205).pt(STEEL)); a.add(strip(0.01806, (1.0215, BORE - 0.0165), (1.0215, BORE + 0.0165), 0.0012).both().pt(HOLE)); a.add(screws(0.0180, 0.0024, &[(BORE - 0.0110, 1.0172), (BORE + 0.0110, 1.0172)]).pt(STEEL));
}
/// Carrier as the port shows it: flat flank 4 mm below the wall, rounded shoulder, a ledge on top, bare only along its lower edge; then the bolt head with
/// its extractor, and 3 mm of dark before the barrel. The cocking handle bends out and down over the well.
fn bolt(a: &mut Asm) {
    a.add(along(&rnd(&[(0.0090, 0.0800, 0.0), (0.0247, 0.0800, 0.0), (0.0247, 0.0975, 0.0045), (0.0170, 0.1062, 0.0050), (0.0090, 0.1062, 0.0)], 2), &[], 0.0660, 0.2500, 0.0008).pt(STEEL)); a.add(block(0.0120, 0.0060, 0.0200, 0.0008).go(0.0180, 0.0915, 0.0570).pt(STEEL));
    a.add(strip(0.0248, (0.0690, 0.0897), (0.2440, 0.0897), 0.0014).pt(BARE)); a.add(strip(0.0248, (0.2462, 0.0888), (0.2462, 0.0970), 0.0014).pt(HOLE)); a.add(block(0.0040, 0.0026, 0.0620, 0.0007).rz(-0.85).go(0.0214, 0.1022, 0.1445).pt(STEEL));
    a.add(rod(0.0150, 0.0170, 0.0008, 22).fwd().go(0.0, BORE, 0.2490).pt(STEEL)); let t = |m: MeshData, r: f32| m.at(Vec3::X * r).rz(0.72).go(0.0, BORE, 0.2584); a.add(t(block(0.0010, 0.0088, 0.0150, 0.0), 0.0149).pt(HOLE)); a.add(t(block(0.0028, 0.0056, 0.0146, 0.0006), 0.0148).pt(STEEL));
    let p = [(0.0180, 0.0950, 0.2580, 0.0075, 0.0042), (0.0320, 0.0943, 0.2584, 0.0070, 0.0040), (0.0440, 0.0890, 0.2596, 0.0056, 0.0040), (0.0515, 0.0790, 0.2622, 0.0040, 0.0044), (0.0530, 0.0715, 0.2640, 0.0030, 0.0042)]; let c = |i: usize| g(p[i].0, p[i].1, p[i].2);
    a.add(skin(&(0..5).map(|i| { let d = (c((i + 1).min(4)) - c(i.saturating_sub(1))).normalize_or(Vec3::X); let u = g(0.0, 0.0, 1.0); ring(c(i), u * p[i].3, d.cross(u).normalize_or(Vec3::Y) * p[i].4, 4.0, 12) }).collect::<Vec<_>>(), 42.0).pt(STEEL));
}
/// Sheet steel box: long pressed panels with a deep groove between the last two, folded floor plate on two clips.
fn magazine(a: &mut Asm) {
    a.add(plate(&rnd(MAG, 2), &[], 0.0340, 0.0024).pt(MAGS)); let foot = |f: f32| lerp(-0.0740, -0.0505, (f - 0.1056) / 0.1466);
    for (f0, f1) in [(0.1075, 0.1217), (0.1233, 0.1707), (0.1723, 0.2042), (0.2174, 0.2505)] { a.add(plate(&pts(&[(f0, 0.0600), (f0, foot(f0) + 0.0040), (f1, foot(f1) + 0.0040), (f1, 0.0600)]), &[], 0.0370, 0.0009).pt(MAGS)); }
    a.add(plate(&pts(&[(0.1050, -0.0705), (0.1050, -0.0755), (0.2530, -0.0520), (0.2530, -0.0470)]), &[], 0.0375, 0.0012).pt(MAGS)); for (f0, f1) in [(0.1355, 0.1663), (0.2178, 0.2408)] { a.add(plate(&pts(&[(f0, foot(f0)), (f0, foot(f0) - 0.0042), (f1, foot(f1) - 0.0042), (f1, foot(f1))]), &[], 0.0300, 0.0008).pt(MAGS)); }
}

// ---------- on top and below ----------
fn sights(a: &mut Asm) {
    a.add(block(0.0210, 0.0052, 0.5820, 0.0008).go(0.0, TOP + 0.0024, 0.3410).pt(STEEL)); for i in 0..58 { a.add(block(0.0210, 0.0050, 0.0052, 0.0).go(0.0, TOP + 0.0070, 0.0530 + 0.0100 * i as f32).pt(STEEL)); }
    a.add(block(0.0240, 0.0100, 0.0440, 0.0016).go(0.0, TOP + 0.0050, 0.0240).pt(STEEL)); a.add(rod(0.0060, 0.0280, 0.0010, 12).right().go(-0.0140, TOP + 0.0150, 0.0090).pt(STEEL)); a.add(block(0.0120, 0.0070, 0.0300, 0.0014).go(0.0, TOP + 0.0145, 0.0280).pt(STEEL));
    let y = TOP + 0.0095; a.add(block(0.0250, 0.0100, 0.0300, 0.0016).go(0.0, y + 0.0050, 0.5760).pt(STEEL)); a.add(rod(0.0050, 0.0290, 0.0010, 12).right().go(-0.0145, y + 0.0080, 0.5880).pt(STEEL)); a.add(block(0.0090, 0.0060, 0.0400, 0.0014).go(0.0, y + 0.0085, 0.6050).pt(STEEL));
}
fn telescope(a: &mut Asm) {
    a.add(turn(&[(0.0, 0.0050), (0.0170, 0.0050), (0.0180, 0.0), (0.0205, 0.0), (0.0205, 0.0480), (0.0185, 0.0580), (0.0185, 0.0640), (0.0215, 0.0650), (0.0215, 0.0900), (0.0160, 0.0960), (0.0150, 0.0990), (0.0150, 0.2300), (0.0275, 0.2980), (0.0295, 0.3000), (0.0295, 0.3480), (0.0265, 0.3500), (0.0265, 0.3400), (0.0, 0.3400)], 0.0, 24).fwd().go(0.0, AXIS, LENS).pt(SCOPE));
    a.add(rod(0.0165, 0.0010, 0.0, 16).fwd().go(0.0, AXIS, LENS + 0.0044).pt(HOLE)); a.add(rod(0.0262, 0.0010, 0.0, 24).fwd().go(0.0, AXIS, LENS + 0.3396).pt(HOLE));
    let f = LENS + 0.1750; a.add(rod(0.0185, 0.0320, 0.0060, 18).fwd().go(0.0, AXIS, f - 0.0160).pt(SCOPE)); for r in 0..3 { let t = turn(&[(0.0, 0.0), (0.0115, 0.0), (0.0115, 0.0270), (0.0135, 0.0280), (0.0135, 0.0370), (0.0, 0.0370)], 0.0008, 16); a.add(t.rz(FRAC_PI_2 * (1.0 - r as f32)).go(0.0, AXIS, f).pt(SCOPE)); }
    let y = TOP + 0.0095; for f in [LENS + 0.1290, LENS + 0.2170] { a.add(hoop(0.0145, 0.0195, 0.0200, 0.0012, 14).fwd().go(0.0, AXIS, f).pt(SCOPE)); a.add(block(0.0170, AXIS - y - 0.0130, 0.0200, 0.0014).go(0.0, (y + AXIS - 0.0130) * 0.5, f).pt(SCOPE)); a.add(block(0.0290, 0.0120, 0.0200, 0.0020).go(0.0, y - 0.0020, f).pt(SCOPE)); a.add(block(0.0460, 0.0080, 0.0160, 0.0014).go(0.0, AXIS, f).pt(SCOPE)); }
}
/// Two perforated legs folded back under the receiver, spiked feet towards the magazine.
fn legs(a: &mut Asm) {
    a.add(block(0.0300, 0.0140, 0.0320, 0.0020).go(0.0, BORE - HALF - 0.0050, 0.5850).pt(STEEL)); a.add(rod(0.0055, 0.0560, 0.0010, 12).right().go(-0.0280, 0.0480, 0.5850).pt(STEEL));
    let holes: Vec<Vec<Vec2>> = (0..10).map(|i| ngon(0.4200 + 0.0155 * i as f32, 0.0450, 0.0032, 6, 0.0)).collect();
    a.add(plate(&rnd(&[(0.4040, 0.0375, 0.0020), (0.5880, 0.0390, 0.0060), (0.5940, 0.0480, 0.0060), (0.5850, 0.0560, 0.0060), (0.4040, 0.0525, 0.0020)], 3), &holes, 0.0110, 0.0).at(Vec3::X * 0.0160).both().pt(STEEL));
    a.add(rod(0.0045, 0.0420, 0.0008, 10).fwd().go(0.0160, 0.0450, 0.3640).both().pt(STEEL)); a.add(plate(&rnd(&[(0.3580, 0.0550, 0.0010), (0.3580, 0.0350, 0.0010), (0.3640, 0.0340, 0.0010), (0.3700, 0.0400, 0.0), (0.3700, 0.0500, 0.0), (0.3640, 0.0560, 0.0010)], 1), &[], 0.0200, 0.0010).at(Vec3::X * 0.0160).both().pt(STEEL));
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Shortest distance from a point to a mesh, metres.
    fn gap(m: &MeshData, p: Vec3) -> f32 { m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let mut d = f32::MAX; for i in 0..=60 { for j in 0..=60 - i { d = d.min((a + (b - a) * (i as f32 / 60.0) + (c - a) * (j as f32 / 60.0)).distance(p)) } } d }).fold(f32::MAX, f32::min) }
    fn part(n: &str) -> MeshData { groups().into_iter().find(|p| p.0 == n).map(|p| p.1 .0).unwrap_or_default() }
    #[test]
    fn heavy_sniper_points() {
        for (n, m, p) in [("left hand", "body", S.left_hand), ("sight", "body", S.sight), ("eject", "bolt", S.eject), ("muzzle", "barrel", S.muzzle)] { let d = gap(&part(m), p) * 1000.0; println!("{n} {d:.1} mm"); assert!(d <= 5.0, "{n} {d} mm") }
        for p in PARTS { if let Some(h) = p.hand { let d = gap(&part(p.name), h) * 1000.0; println!("hand on {} {d:.1} mm", p.name); assert!(d <= 2.0, "hand on {} {d} mm", p.name) } } assert!(groups().iter().skip(1).map(|g| g.0).eq(PARTS.iter().map(|p| p.name)));
        let (lo, hi) = build().0.bounds(); println!("length {:.1} mm", (hi.z - lo.z) * 1000.0); assert!((hi.z - lo.z - 1.448).abs() < 0.003);
        let l = lods(); println!("lods {:?}", l.iter().map(|l| l.0.tris()).collect::<Vec<_>>()); assert!((10_000..=15_000).contains(&l[0].0.tris()) && (2500..=3500).contains(&l[1].0.tris()) && (800..=1300).contains(&l[2].0.tris())); let (a, b) = (l[0].0.bounds(), l[2].0.bounds()); println!("near {a:?} far {b:?}"); assert!(a.0.distance(b.0) < 0.012 && a.1.distance(b.1) < 0.012, "far version keeps the size");
    }
    #[test]
    fn heavy_sniper_travel() {
        // the bolt stays inside the receiver all the way back, its handle inside the port; a dark gap in front; the handle clears the left palm
        let (bolt, barrel) = (part("bolt"), part("barrel")); let travel = PARTS[1].travel; let sum = HALF + BORE + SIDE;
        for v in &bolt.verts { let p = v.p(); if p.x < 0.0262 { assert!(p.x < HALF - 0.0030 && p.x + p.y < sum - 0.0025 && p.y < TOP - 0.0030, "bolt outside at {p}") } else { let f = -p.z; if p.x < 0.0330 { assert!(p.y > PORT.1[0] && p.y < PORT.1[1] && f - travel > PORT.0[0], "handle hits the port at {p}") } } }
        let head = bolt.verts.iter().map(|v| -v.p().z).fold(0.0, f32::max); let rear = barrel.verts.iter().map(|v| -v.p().z).fold(9.0, f32::min); println!("gap {:.1} mm", (rear - head) * 1000.0); assert!((0.0020..0.0035).contains(&(rear - head)));
        let mut h = Asm::default(); handle(&mut h); let d = gap(&h.0, S.left_hand) * 1000.0; let near = h.0.idx.chunks(3).map(|t| [0, 1, 2].map(|k| h.0.verts[t[k] as usize].p())).filter(|t| t.iter().all(|p| -p.z < 0.3625)).map(|t| t.iter().map(|p| p.distance(S.left_hand)).fold(f32::MAX, f32::min)).fold(f32::MAX, f32::min) * 1000.0; println!("handle to palm: grip {near:.1} mm, rod in front of the hand {d:.1} mm"); assert!(d >= 50.0 && near >= 59.0);
        let (lo, hi) = part("mag").bounds(); println!("magazine {lo} {hi}"); assert!(hi.y - PARTS[2].travel < 0.0060, "magazine clears the well");
    }
}
