//! Bolt-action sniper rifle: long plain barrel with a clamped, ported muzzle brake, flat-sided receiver bolted into a thumbhole stock of two shells,
//! cheek piece, butt spacers, short magazine in front of a wide guard, big scope on a one-piece base, folded bipod. The knob of the bolt hangs down on the right.
//! Estimated, no photo gives them: width of fore-end (48 mm), grip (35), guard (25), magazine (27), receiver (38), scope base (24), reach of the knob.
//! Real size: 1,180 mm overall, 660 mm barrel, bolt 19.9 mm; butt 40 mm wide (photos). Side outlines are in (forward, y, corner radius), metres from the palm.
use super::bullpup_rifle::poly;
use super::*;
use pal_core::mesh::sdf_mesh;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, PI};

const BORE: f32 = 0.0890; const MUZZLE: f32 = 0.8380; const SCOPE: f32 = 0.1387;
/// Centre of the knob, for the hand that closes round it (`hand` in PARTS lies on its surface, as the crate's test wants it).
pub const KNOB: Vec3 = g(0.0570, 0.0305, 0.0725);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(-0.0120, 0.0455, 0.2620), eject: g(0.0165, 0.0945, 0.1440), mag: g(0.0, 0.0200, 0.1483), sight: g(0.0, SCOPE, -0.0021) };

// docs/ART_BIBLE.md 7: finish 1 dark steel, 3 bare steel, 4 black polymer, 6b stock olive, 8 rubber
const PARK: Pt = pt(Mat::MetalPainted, 0x42464B, 0.18); const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.3); const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.14); const OLIVE: Pt = pt(Mat::GunPolymer, 0x454B34, 0.14);
const RUBBER: Pt = pt(Mat::Rubber, 0x282A2C, 0.0); /// Dark steel without bright edges or shine: clamps of the scope, stock screws, inside of the brake. The bake goes by the colour, so it paints them as steel.
const CLAMP: Pt = pt(Mat::GunPolymer, 0x42464B, 0.05); const SPACER: Pt = pt(Mat::GunPolymer, 0x303235, 0.0); const RUBBED: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.0); const STUD: Pt = pt(Mat::GunPolymer, 0x42464B, 0.0); const GLASS: Pt = pt(Mat::Plastic, 0x27425C, 0.0); const HOLE: Pt = pt(Mat::GunPolymer, 0x0C0D0E, 0.0);

type Out = &'static [(f32, f32, f32)];
const STOCK: Out = &[(0.4823, 0.0849, 0.0040), (0.2601, 0.0849, 0.0020), (0.2553, 0.0925, 0.0010), (0.0718, 0.0925, 0.0020), (0.0580, 0.0793, 0.0040), (0.0317, 0.0787, 0.0020), (-0.2456, 0.0787, 0.0010), (-0.2518, 0.0428, 0.0000), (-0.2601, -0.0414, 0.0010), (-0.2118, -0.0435, 0.0050), (-0.2042, -0.0338, 0.0040), (-0.2029, -0.0159, 0.0060), (-0.1911, -0.0097, 0.0080), (-0.1490, -0.0083, 0.0150), (-0.1332, -0.0138, 0.0120), (-0.1132, -0.0255, 0.0120), (-0.0890, -0.0379, 0.0120), (-0.0607, -0.0428, 0.0200), (-0.0407, -0.0497, 0.0200), (-0.0048, -0.0538, 0.0060), (0.0062, -0.0476, 0.0040), (0.0214, -0.0021, 0.0060), (0.0283, 0.0083, 0.0080), (0.0366, -0.0007, 0.0100), (0.0862, -0.0007, 0.0100), (0.0945, 0.0103, 0.0060), (0.0959, 0.0235, 0.0040), (0.1180, 0.0241, 0.0040), (0.1263, 0.0324, 0.0080), (0.1366, 0.0373, 0.0100), (0.1525, 0.0352, 0.0100), (0.1663, 0.0262, 0.0060), (0.2070, 0.0297, 0.0200), (0.2553, 0.0407, 0.0200), (0.2753, 0.0476, 0.0200), (0.4844, 0.0476, 0.0030), (0.4844, 0.0628, 0.0020)];
const GUARD: Out = &[(0.0835, 0.0400, 0.0060), (0.0393, 0.0400, 0.0080), (0.0338, 0.0283, 0.0080), (0.0366, 0.0145, 0.0080), (0.0490, 0.0103, 0.0080), (0.0835, 0.0103, 0.0080), (0.0904, 0.0200, 0.0080), (0.0904, 0.0338, 0.0080)];
const THUMB: Out = &[(-0.0124, 0.0324, 0.0300), (-0.0214, 0.0407, 0.0300), (-0.0483, 0.0407, 0.0300), (-0.0669, 0.0304, 0.0300), (-0.0752, 0.0145, 0.0300), (-0.0690, 0.0021, 0.0300), (-0.0504, -0.0014, 0.0300), (-0.0304, 0.0062, 0.0300), (-0.0166, 0.0207, 0.0300)];
const RECEIVER: Out = &[(0.2553, 0.1049, 0.0020), (0.0745, 0.1049, 0.0020), (0.0718, 0.0862, 0.0020), (0.2553, 0.0862, 0.0010)];
const BASE: Out = &[(0.2284, 0.1207, 0.0010), (0.2215, 0.1228, 0.0010), (0.0862, 0.1228, 0.0010), (0.0849, 0.1035, 0.0010), (0.2284, 0.1035, 0.0010)];
const MAGAZINE: Out = &[(0.1877, 0.0449, 0.0000), (0.1090, 0.0449, 0.0000), (0.1090, -0.0048, 0.0020), (0.1366, -0.0021, 0.0010), (0.1877, 0.0055, 0.0020)];
const TRIGGER: Out = &[(0.0642, 0.0435, 0.0000), (0.0586, 0.0435, 0.0010), (0.0545, 0.0338, 0.0060), (0.0538, 0.0241, 0.0080), (0.0586, 0.0159, 0.0060), (0.0649, 0.0124, 0.0010), (0.0662, 0.0145, 0.0010), (0.0607, 0.0193, 0.0050), (0.0580, 0.0262, 0.0080), (0.0593, 0.0338, 0.0060)];
const SHROUD: Out = &[(0.0662, 0.1028, 0.0010), (0.0366, 0.1042, 0.0020), (0.0352, 0.0883, 0.0010), (0.0304, 0.0862, 0.0020), (0.0304, 0.0793, 0.0020), (0.0573, 0.0793, 0.0020), (0.0662, 0.0876, 0.0020)];
/// Ejection opening on the right: rear, front (forward), bottom, top (y).
const PORT: (f32, f32, f32, f32) = (0.1104, 0.187, 0.0835, 0.0985);

/// As `finish`, but long plain faces (barrel, stock) are not cut into 12 cm pieces: that alone cost 1,660 triangles.
pub fn build() -> Built { (asm().done(0.30, 0.06, false), vec![]) }
/// Three levels of its own: the second keeps guard, thumbhole, bolt handle and bipod, the last the outline. The brake is thinned out apart from the rest,
/// so the far level keeps its knob at the muzzle and its full length.
pub fn lods() -> Vec<(MeshData, f32)> {
    let m = build().0; let l = part_lods(&m); let mid = reduce(&m, 0.0240, 0.0016); let (mut brake, mut rest) = (m.clone(), m.clone()); let z = |t: &[u32]| t.iter().all(|i| m.verts[*i as usize].pos[2] < -at(108.0));
    brake.idx = m.idx.chunks(3).filter(|t| z(t)).flatten().copied().collect(); rest.idx = m.idx.chunks(3).filter(|t| !z(t)).flatten().copied().collect();
    let mut far = reduce(&rest.compact(), 0.0470, 0.0030); far.append(&reduce(&brake.compact(), 0.0375, 0.0300)); vec![(m, l[0].1), (mid, l[1].1), (far, l[2].1)]
}
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Parts sorted by what moves, all in gun space at rest. After the handle has turned up it has to follow the bolt back.
pub fn groups() -> [(&'static str, Asm); 5] {
    let mut o = ["body", "bolt", "handle", "mag", "trigger"].map(|n| (n, Asm::default()));
    let a = &mut o[0].1; a.add(stock()); butt(a); receiver(a); barrel(a); scope(a); bipod(a);
    bolt(&mut o[1].1); handle(&mut o[2].1); magazine(&mut o[3].1); o[4].1.add(plate(&rnd(TRIGGER, 2), &[], 0.0070, 0.0015).pt(PARK)); o
}
/// The handle lifts by 60 degrees, then slides with the bolt. Slide length, magazine way and trigger pivot are estimates.
pub const PARTS: &[Part] = &[
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: g(0.0, BORE, 0.0642), axis: Vec3::Z, travel: 0.105, hand: None },
    Part { name: "handle", motion: Motion::Turn, moves: Moves::Both, pivot: g(0.0, BORE, KNOB_ROOT), axis: Vec3::Z, travel: 1.0472, hand: Some(g(0.0660, 0.0250, 0.0725)) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: Vec3::NEG_Y, travel: 0.100, hand: Some(g(0.0, -0.0010, 0.1401)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, 0.0420, 0.0614), axis: Vec3::X, travel: -0.14, hand: None },
];
const KNOB_ROOT: f32 = 0.0600;
/// Forward distance of a photo column (0.69 mm each).
const fn at(px: f32) -> f32 { (1243.0 - px) * 0.00069 }
/// Half width of the stock: full beside the receiver and along the fore-end, slimmer at the butt, hand-sized at the grip, thin round the guard.
fn half(y: f32, f: f32) -> f32 {
    let butt = 1.0 - smoothstep(-0.1200, 0.0100, f); let low = 1.0 - smoothstep(0.0300, 0.0560, y); let grip = low * smoothstep(-0.1100, -0.0600, f) * (1.0 - smoothstep(0.0180, 0.0340, f)); let guard = low * smoothstep(0.0180, 0.0340, f) * (1.0 - smoothstep(0.0900, 0.1000, f));
    lerp(lerp(lerp(0.0240, 0.0200, butt), 0.0175, grip), 0.0125, guard)
}
fn stock() -> MeshData {
    let (o, h1, h2) = (rnd(STOCK, 5), rnd(GUARD, 5), rnd(THUMB, 7));
    let d = |w: Vec3| { let (x, y, f) = (w.x.abs(), w.y, -w.z); let q = vec2(f, y); let hx = half(y, f); let e = |d2: f32, r: f32| { let e = vec2(d2 + r, x - hx + r); e.max_element().min(0.0) + e.max(Vec2::ZERO).length() - r };
        let rear = 1.0 - smoothstep(-0.1000, -0.0300, f); let top = smoothstep(0.0600, 0.0760, y) * (1.0 - rear); let r = lerp(lerp(0.0095, 0.0040, top), 0.0185, rear);
        // free-floating barrel lies in a channel; the opening for the cases cuts into the right wall
        let ch = (vec2(x, y - BORE).length() - 0.0128).max(0.2550 - f); let port = (PORT.0 - f).max(f - PORT.1).max(PORT.2 - y).max(-w.x); let pocket = (f + 0.2170).max(0.0505 - y).max(hx - 0.0022 - x);
        e(poly(q, &o), r).max(e(-poly(q, &h1), 0.0060)).max(e(-poly(q, &h2), 0.0130)).max(-ch).max(-port).max(-pocket) * 0.85 };
    let m = sdf_mesh(vec3(-0.0270, -0.0570, -0.4880), vec3(0.0270, 0.0960, 0.2640), 0.0021, d, |_, _, _| {}); let k = 5000.0 / m.tris().max(1) as f32;
    // stretched round grip and thumbhole while it is thinned out, so the visible curves there keep more points than the flat sides
    let st = |p: Vec3, back: bool| { let s = |t: f32, a: f32, b: f32| if back { t - (t - a).clamp(0.0, (b - a) * 2.2) * (1.2 / 2.2) } else { t + (t - a).clamp(0.0, b - a) * 1.2 }; vec3(p.x, s(p.y, -0.0080, 0.0460), s(p.z, 0.0060, 0.0820)) };
    m.map(|v| v.pos = st(v.p(), false).into()).simplified(k, 0.0006).map(|v| v.pos = st(v.p(), true).into()).smooth_normals(50.0).pt(OLIVE)
}
/// Cheek piece, two spacers and the rubber pad; the joints lean more and more towards the pad.
fn butt(a: &mut Asm) {
    a.add(slab(&rrect(0.0, 0.0800, 0.0365, 0.0268, 0.0125, 4), &[], at(1364.0) - at(1596.0), 0.0045).go(0.0, 0.0, at(1480.0)).pt(SPACER)); let mut c = block(0.0280, 0.1060, at(1604.0) - at(1712.0), 0.0).go(0.0, 0.0225, at(1658.0)); for v in &mut c.verts { v.pos[2] -= 0.165 * (v.pos[1] - 0.0230) } a.add(c.pt(HOLE)); // dark joints
    for (f0, f1, s0, y0, m) in [(at(1610.0), at(1666.0), 0.125, -0.0405, SPACER), (at(1667.0), at(1699.0), 0.165, -0.0425, SPACER), (at(1700.0), at(1720.0), 0.215, -0.0445, RUBBER)] {
        let y1 = 0.0862; let mut p = slab(&rrect(0.0, (y0 + y1) * 0.5, 0.0400, y1 - y0, 0.0192, 4), &[], f0 - f1 - 0.0008, 0.0015).go(0.0, 0.0, (f0 + f1) * 0.5); for v in &mut p.verts { v.pos[2] -= s0 * (v.pos[1] - 0.0230) } a.add(p.pt(m)); }
}
fn receiver(a: &mut Asm) {
    let (p0, p1, _, y1) = PORT; let hole = rnd(&[(p0, 0.0790, 0.0), (p1, 0.0790, 0.0), (p1, y1, 0.0020), (p0, y1, 0.0020)], 3);
    // left wall whole, right wall open; the bolt runs in the dark between them
    a.add(plate(&rnd(RECEIVER, 3), &[], 0.0180, 0.0040).go(-0.0090, 0.0, 0.0).pt(PARK)); a.add(plate(&rnd(RECEIVER, 3), &[hole], 0.0190, 0.0030).go(0.0095, 0.0, 0.0).pt(PARK)); a.add(block(0.0010, 0.0230, p1 - p0 + 0.0020, 0.0).go(0.0002, 0.0880, (p0 + p1) * 0.5).pt(HOLE));
    a.add(plate(&rnd(BASE, 2), &[], 0.0240, 0.0020).pt(PARK)); a.add(screws(0.0118, 0.0050, &[921.0, 983.0, 1047.0, 1111.0].map(|x| (0.1118, at(x)))).pt(PARK));
    a.add(plate(&rnd(&[(at(1099.0), 0.0320, 0.0), (at(1099.0), 0.0090, 0.0020), (at(1106.0), 0.0050, 0.0010), (at(1106.0), 0.0025, 0.0010), (at(1094.0), 0.0040, 0.0020), (at(1090.0), 0.0100, 0.0020), (at(1090.0), 0.0320, 0.0)], 2), &[], 0.0140, 0.0012).pt(PARK)); // magazine catch, hinged in a housing below the stock
    a.add(plate(&rnd(&[(at(1108.0), 0.0290, 0.0), (at(1108.0), 0.0190, 0.0030), (at(1086.0), 0.0190, 0.0030), (at(1086.0), 0.0290, 0.0)], 2), &[], 0.0200, 0.0015).pt(PARK)); a.add(rod(0.0022, 0.0212, 0.0, 8).rz(-FRAC_PI_2).go(-0.0106, 0.0222, at(1096.0)).pt(HOLE));
    // bolt release on the left as on the photo: ribbed slide and its knob; joint of the two shells; sling sockets with a dark hole
    for i in 0..4 { a.add(block(0.0024, 0.0060, 0.0018, 0.0).go(-0.0186, 0.0935, at(1105.0) - 0.0032 * i as f32).pt(PARK)); } a.add(rod(0.0036, 0.0040, 0.0006, 10).rz(FRAC_PI_2).go(-0.0165, 0.0935, at(1135.0)).pt(PARK));
    a.add(block(0.0009, 0.0010, at(1200.0) - at(1362.0), 0.0).go(0.0, 0.0784, at(1281.0)).pt(HOLE)); a.add(block(0.0009, 0.0010, at(545.0) - at(790.0), 0.0).go(0.0, 0.0479, at(667.0)).pt(HOLE));
    for (y, f, x) in [(0.0672, at(1585.0), 0.0172), (0.0757, at(562.0), 0.0232)] { a.add(rod(0.0066, 0.0022, 0.0, 12).rz(-FRAC_PI_2).go(x - 0.0008, y, f).both().pt(PARK)); a.add(rod(0.0044, 0.0024, 0.0, 10).rz(-FRAC_PI_2).go(x - 0.0008, y, f).both().pt(HOLE)); }
    for (y, f) in [(0.0676, at(1265.0)), (0.0662, at(1513.0)), (0.0145, at(1580.0)), (-0.0166, at(1263.0)), (0.0614, at(1093.0)), (0.0573, at(923.0))] { a.add(screws(half(y, f) - 0.0012, 0.0055, &[(y, f)]).pt(STUD)); }
}
fn barrel(a: &mut Asm) {
    a.add(rod(0.0105, at(100.0) - at(880.0), 0.0, 18).fwd().go(0.0, BORE, at(880.0)).pt(PARK)); a.add(rod(0.0160, 0.0200, 0.0015, 20).fwd().go(0.0, BORE, at(876.0)).pt(PARK));
    // brake: clamp with its screw, fat part with two windows a side, slim tip
    a.add(slab(&ngon(0.0, 0.0, 0.0168, 8, 0.5), &[], 0.0165, 0.0010).go(0.0, BORE, at(97.0)).pt(PARK)); a.add(screws(0.0150, 0.0030, &[(BORE - 0.0040, at(97.0))]).pt(PARK));
    for (p, l) in [(85.0, 0.0036), (72.5, 0.0028), (59.0, 0.0044)] { a.add(rod(0.0163, l, 0.0007, 16).fwd().go(0.0, BORE, at(p) - l * 0.5).pt(PARK)); }
    let shell: Vec<Vec2> = (0..=4).map(|i| (0.0156, 52.0 + 76.0 * i as f32 / 4.0)).chain((0..=4).map(|i| (0.0070, 128.0 - 76.0 * i as f32 / 4.0))).map(|(r, d): (f32, f32)| { let (s, c) = d.to_radians().sin_cos(); vec2(c * r, s * r) }).collect();
    for t in [0.0, PI] { a.add(slab(&shell, &[], at(59.0) - at(85.0), 0.0).rz(t).go(0.0, BORE, at(72.0)).pt(STUD)); } a.add(rod(0.0080, at(59.0) - at(85.0), 0.0, 10).fwd().go(0.0, BORE, at(85.0)).pt(HOLE));
    a.add(bored(0.0113, 0.0052, MUZZLE - at(60.0), 0.0205, 0.0010, 16).fwd().go(0.0, BORE, at(60.0)).pt(PARK)); a.add(rod(0.0051, 0.0004, 0.0, 12).fwd().go(0.0, BORE, MUZZLE - 0.0204).pt(HOLE));
}
fn scope(a: &mut Asm) {
    let r0 = at(1246.0);
    let p: Vec<(f32, f32)> = [(1246.0, 0.0), (1246.0, 0.0200), (1234.0, 0.0203), (1231.5, 0.0188), (1229.0, 0.0201), (1160.0, 0.0200), (1148.0, 0.0185), (1112.0, 0.0165), (1106.0, 0.0135), (926.0, 0.0135), (853.0, 0.0248), (768.0, 0.0249), (765.5, 0.0235), (763.0, 0.0249), (679.0, 0.0249), (678.0, 0.0257), (667.0, 0.0257), (666.0, 0.0222), (676.0, 0.0212), (676.0, 0.0)].map(|(x, r)| (r, at(x) - r0)).to_vec();
    a.add(turn(&p, 0.0, 22).fwd().go(0.0, SCOPE, r0).pt(BLACK)); a.add(rod(0.0165, 0.0005, 0.0, 20).fwd().go(0.0, SCOPE, r0 - 0.0005).pt(GLASS)); a.add(rod(0.0208, 0.0005, 0.0, 24).fwd().go(0.0, SCOPE, at(676.0) + 0.0001).pt(GLASS));
    a.add(slab(&knurl(0.0203, 0.0216, 13), &[], 0.0085, 0.0).go(0.0, SCOPE, at(1137.0)).pt(BLACK)); // zoom ring
    a.add(rod(0.0163, 0.0340, 0.0025, 18).fwd().go(0.0, SCOPE, at(1002.0) - 0.0170).pt(BLACK)); let f = at(1002.0); let top = 0.1773;
    // turrets: plain skirt, ribbed grip, flat cap
    a.add(rod(0.0132, top - 0.0140 - SCOPE, 0.0, 14).go(0.0, SCOPE, f).pt(BLACK)); a.add(deck(&knurl(0.0137, 0.0147, 12), &[], 0.0110, 0.0).go(0.0, top - 0.0085, f).pt(BLACK)); a.add(rod(0.0132, 0.0030, 0.0008, 14).go(0.0, top - 0.0030, f).pt(BLACK));
    for s in [-1.0, 1.0] { a.add(rod(0.0112, 0.0150, 0.0006, 12).rz(-FRAC_PI_2 * s).go(0.0130 * s, SCOPE, f).pt(BLACK)); a.add(plate(&knurl(0.0116, 0.0127, 9), &[], 0.0065, 0.0).go(0.0235 * s, SCOPE, f).pt(BLACK)); }
    for x in [940.0, 1093.0] { a.add(hoop(0.0130, 0.0178, 0.0195, 0.0, 18).fwd().go(0.0, SCOPE, at(x)).pt(CLAMP)); a.add(block(0.0222, 0.0200, 0.0195, 0.0015).go(0.0, SCOPE - 0.0180, at(x)).pt(CLAMP)); a.add(block(0.0430, 0.0080, 0.0195, 0.0012).go(0.0, SCOPE, at(x)).pt(CLAMP));
        a.add(block(0.0434, 0.0007, 0.0190, 0.0).go(0.0, SCOPE, at(x)).pt(HOLE)); for k in [-0.0052, 0.0052] { a.add(rod(0.0019, 0.0084, 0.0, 6).go(0.0194, SCOPE - 0.0042, at(x) + k).both().pt(HOLE)); } }
}
/// Folded bipod, turned straight (on the photo it hangs swivelled to one side): chamfered head on a stub in the stock, fork with a cross pivot, clamp screw,
/// two equal legs lying back close under the fore-end, round feet.
fn bipod(a: &mut Asm) {
    let y = 0.0370;
    a.add(plate(&rnd(&[(at(548.0), 0.0690, 0.0), (at(512.0), 0.0690, 0.0030), (at(500.0), 0.0600, 0.0030), (at(500.0), 0.0470, 0.0030), (at(512.0), 0.0380, 0.0030), (at(548.0), 0.0380, 0.0)], 2), &[], 0.0280, 0.0050).pt(PARK));
    for s in [-1.0, 1.0] { a.add(plate(&rnd(&[(at(513.0), 0.0560, 0.0060), (at(513.0), 0.0260, 0.0100), (at(541.0), 0.0260, 0.0100), (at(541.0), 0.0560, 0.0060)], 3), &[], 0.0050, 0.0010).go(0.0175 * s, 0.0, 0.0).pt(PARK)); }
    a.add(rod(0.0066, 0.0440, 0.0012, 12).rz(-FRAC_PI_2).go(-0.0220, y, at(527.0)).pt(PARK)); a.add(rod(0.0036, 0.0450, 0.0, 6).rz(-FRAC_PI_2).go(-0.0225, y, at(527.0)).pt(HOLE));
    // rest under the fore-end that holds both legs (ours: no photo shows how they are held)
    a.add(block(0.0400, 0.0060, 0.0110, 0.0012).go(0.0, 0.0478, at(700.0)).pt(PARK)); for s in [-1.0, 0.0, 1.0] { a.add(block(if s == 0.0 { 0.0044 } else { 0.0026 }, 0.0165, 0.0110, 0.0008).go(0.0200 * s, 0.0395, at(700.0)).pt(PARK)); }
    a.add(rod(0.0042, 0.0070, 0.0008, 10).fwd().go(0.0, 0.0535, at(500.0) - 0.0010).pt(PARK)); a.add(block(0.0240, 0.0050, 0.0040, 0.0012).go(0.0, 0.0535, at(500.0) + 0.0050).pt(PARK)); // clamp screw with its cross bar
    for x in [-0.0110, 0.0110] {
        a.add(rod(0.0046, at(530.0) - at(762.0), 0.0, 8).fwd().go(x, y, at(762.0)).pt(PARK)); a.add(rod(0.0080, at(620.0) - at(732.0), 0.0012, 10).fwd().go(x, y, at(732.0)).pt(PARK)); a.add(rod(0.0084, at(536.0) - at(582.0), 0.0015, 10).fwd().go(x, y, at(582.0)).pt(PARK));
        a.add(turn(&[(0.0, 0.0), (0.0105, -0.0016), (0.0108, 0.0), (0.0056, 0.0050), (0.0, 0.0050)], 0.0, 11).fwd().go(x, y - 0.0020, at(762.0)).pt(PARK)); }
}
fn bolt(a: &mut Asm) { a.add(rod(0.0100, PORT.1 - 0.0030 - at(1150.0), 0.0010, 20).fwd().go(0.0, BORE, at(1150.0)).pt(PARK)); a.add(block(0.0014, 0.0022, 0.0450, 0.0).rz(0.55).go(0.0100 * 0.8525, BORE + 0.0100 * 0.5227, PORT.0 + 0.0400).pt(BARE)); a.add(block(0.0016, 0.0062, 0.0190, 0.0).go(0.0096, BORE - 0.0005, PORT.1 - 0.0150).pt(HOLE)); a.add(block(0.0024, 0.0044, 0.0170, 0.0006).go(0.0098, BORE - 0.0005, PORT.1 - 0.0145).pt(PARK)); // rubbed strip, extractor in its slot
    a.add(rod(0.0042, 0.0020, 0.0005, 10).rz(FRAC_PI_2).go(-0.0105, 0.0835, at(1173.0)).pt(PARK)); a.add(plate(&rnd(SHROUD, 3), &[], 0.0220, 0.0030).pt(PARK)); a.add(rod(0.0030, 0.0120, 0.0008, 12).fwd().go(0.0, 0.0883, at(1205.0)).pt(BARE)); }
fn handle(a: &mut Asm) { let f = KNOB_ROOT; a.add(cable(&[g(0.0436, 0.0554, f + 0.0058), g(0.0463, 0.0504, f + 0.0071)], 0.0055, 8).pt(RUBBED)); a.add(cable(&[g(0.0060, BORE, f), g(0.0230, 0.0835, f), g(0.0400, 0.0620, f + 0.0040), g(0.0520, 0.0400, f + 0.0100)], 0.0048, 8).pt(PARK)); a.add(turn(&[(0.0, -0.0110), (0.0060, -0.0095), (0.0098, -0.0055), (0.0112, 0.0), (0.0098, 0.0055), (0.0060, 0.0095), (0.0, 0.0110)], 0.0, 13).rz(FRAC_PI_4 * 0.6).at(KNOB).pt(BLACK)); }
fn magazine(a: &mut Asm) { a.add(plate(&rnd(&[(at(969.0), 0.0072, 0.001), (at(1046.0), -0.0008, 0.001), (at(1087.0), -0.0040, 0.001), (at(1087.0), -0.0062, 0.001), (at(1045.0), -0.0030, 0.001), (at(969.0), 0.0048, 0.001)], 1), &[], 0.0290, 0.0006).pt(PARK)); a.add(plate(&rnd(MAGAZINE, 3), &[], 0.0270, 0.0025).pt(PARK)); a.add(plate(&rnd(&[(at(1022.0), 0.0060, 0.001), (at(1016.0), 0.0060, 0.001), (at(1016.0), 0.0320, 0.001), (at(1022.0), 0.0320, 0.001)], 2), &[], 0.0284, 0.0006).pt(PARK)); }

#[cfg(test)]
mod tests {
    use super::*;
    /// Sockets sit on their own parts within 5 mm.
    #[test]
    fn boltgun_sockets() {
        let gs = groups(); let near = |n: &str, p: Vec3| { let m = &gs.iter().find(|g| g.0 == n).unwrap().1 .0; m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let mut d = f32::MAX; for i in 0..=12 { for j in 0..=12 - i { let (u, v) = (i as f32 / 12.0, j as f32 / 12.0); d = d.min((a + (b - a) * u + (c - a) * v).distance(p)) } } d }).fold(f32::MAX, f32::min) * 1000.0 };
        for (n, p, max) in [("body", S.muzzle, 12.0), ("body", S.left_hand, 5.0), ("body", S.sight, 5.0), ("body", S.eject, 5.0)] { let d = near(n, p); println!("socket {n} {p:?} {d:.1} mm"); assert!(d <= max, "{n} {d}") }
        assert_eq!(gs.iter().skip(1).map(|g| g.0).collect::<Vec<_>>(), PARTS.iter().map(|p| p.name).collect::<Vec<_>>());
        for p in PARTS { if let Some(h) = p.hand { let d = near(p.name, h); println!("socket hand {} {d:.1} mm", p.name); assert!(d <= 5.0, "{} {d}", p.name) } }
        // same rule as tests/sockets.rs: the foremost ring round the bore is centred on the socket
        let m = build().0; let c = m.verts.iter().map(|v| v.p()).filter(|p| (p.z - S.muzzle.z).abs() < 0.004 && (*p - S.muzzle).truncate().length() < 0.09).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(p), a.1.max(p))); let d = ((c.0 + c.1) * 0.5).distance(S.muzzle) * 1000.0; let front = (S.muzzle.z - m.bounds().0.z) * 1000.0; println!("socket muzzle ring {d:.1} mm, front {front:.1} mm"); assert!(d <= 5.0 && front <= 5.0);
        for (n, g) in &gs { let (a, b) = g.0.bounds(); println!("bounds {n} x {:.4}..{:.4} y {:.4}..{:.4} f {:.4}..{:.4}", a.x, b.x, a.y, b.y, -b.z, -a.z) }
    }
    /// `cargo test --release -p pal_gear --lib boltgun_picture -- --ignored`: right side, black slot-size silhouette, three-quarter views.
    #[test]
    #[ignore = "writes shots/pal_gear/bolt_sniper_shape.png"]
    fn boltgun_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("tris {} size {:?} mm", m.tris(), ((hi - lo) * 1000.0)); let ls = lods(); let lods: Vec<_> = ls.iter().map(|l| l.0.tris()).collect(); println!("lods {lods:?}"); for l in &ls { let (a, b) = l.0.bounds(); println!("lods size {:?} metres {}", (b - a) * 1000.0, l.1); assert!((b - a - (hi - lo)).z.abs() < 0.006, "a far level changes the length") }
        for (n, g) in groups() { println!("{n} {}", g.0.tris()) }
        let mut o = Image::new(1600, 1300); let mut shot = |m: &MeshData, dir: Vec3, k: f32, size: (u32, u32), x: u32, y: u32| { let i = render(std::slice::from_ref(m), &Shot { eye: c + dir.normalize() * k, target: c, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, Vec3::X, 2.60, (1200, 600), 0, 0); shot(&m, vec3(0.75, 0.30, -0.80), 4.30, (800, 700), 0, 600); shot(&m, vec3(-0.80, 0.35, 0.62), 4.60, (800, 700), 800, 600);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 6.4, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true });
        for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
            for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 30) * 1600 + 1240 + x * 5 + k) as usize] = px } } o.px[((y + 400) * 1600 + 1360 + x) as usize] = px } }
        let _ = o.save_png("../../shots/pal_gear/bolt_sniper_shape.png");
        // detail sheet: left side, rear and front three-quarter, magazine, muzzle, the two far levels
        let mut o = Image::new(1800, 1500); let mut shot = |m: &MeshData, t: Vec3, dir: Vec3, k: f32, x: u32, y: u32, size: (u32, u32)| { let i = render(std::slice::from_ref(m), &Shot { eye: t + dir.normalize() * k, target: t, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, c, -Vec3::X, 2.45, 0, 0, (1200, 500)); shot(&m, g(0.0, 0.03, -0.20), vec3(0.75, 0.25, 1.0), 1.55, 1200, 0, (600, 500));
        shot(&m, g(0.0, 0.07, 0.10), vec3(1.0, 0.35, 0.25), 1.15, 0, 500, (600, 500)); shot(&m, g(0.0, 0.09, 0.80), vec3(0.8, 0.30, -0.6), 0.50, 600, 500, (600, 500)); shot(&m, g(0.0, 0.08, 0.10), vec3(-1.0, 0.45, 0.4), 1.4, 1200, 500, (600, 500));
        shot(&ls[1].0, c, Vec3::X, 2.5, 0, 1000, (600, 250)); let mut p = Image::new(1800, 1200); let mut q = |t: Vec3, dir: Vec3, k: f32, x: u32, y: u32| { let i = render(std::slice::from_ref(&m), &Shot { eye: t + dir.normalize() * k, target: t, fov_deg: 14.0, size: (900, 600), ground: false, transparent: false }); p.blit(&i, x, y) }; q(g(0.0, 0.05, -0.23), vec3(1.0, 0.5, 0.6), 0.75, 0, 0); q(g(0.0, 0.09, 0.80), vec3(0.8, 0.35, -0.5), 0.36, 900, 0); q(g(0.0, 0.05, 0.10), vec3(1.0, -0.15, 0.1), 0.9, 0, 600); q(g(0.0, 0.10, 0.14), vec3(1.0, 0.55, -0.1), 0.55, 900, 600); let _ = p.save_png("../../shots/pal_gear/sniper_zoom.png"); shot(&ls[2].0, c, Vec3::X, 2.5, 0, 1250, (600, 250)); shot(&m, g(0.0, 0.02, -0.02), Vec3::X, 1.4, 600, 1000, (600, 500)); shot(&m, g(0.0, 0.05, 0.42), vec3(0.8, 0.25, -0.7), 1.1, 1200, 1000, (600, 500));
        let _ = o.save_png("../../shots/pal_gear/bolt_sniper_detail.png");
    }
}
