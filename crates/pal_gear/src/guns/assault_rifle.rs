//! Carbine with a collapsible stock: flat-top receiver with a clamped carrying handle and rear sight, triangular front sight on the gas block, ribbed
//! round hand guard, slightly curved 30-round magazine, forward assist and hanging port cover on the right.
//! Real size (published): 838 mm with the stock out, 757 mm pushed in, 368 mm barrel. Side outlines: (forward, y, corner radius) from the palm,
//! read off a side photo in photo units; `K` turns them into metres (rail slots: 11.1 units apart in the photo, 10.0 mm by the rail standard).
//! Our own, not from the real gun: the number S 40718 and the selector signs (bar, red dot). Everything else visible follows the photos.
use super::*;

const K: f32 = 0.905;
/// How far the stock stands out of its innermost position, metres.
const STOCK_OUT: f32 = 0.0810;
const BORE: f32 = 0.0920; const MUZZLE: f32 = 0.6100; const SIGHT: f32 = 0.1580; const REAR: f32 = 0.0150;
/// Ejection port: rear, front, bottom, top.
const PORT: (f32, f32, f32, f32) = (0.0800, 0.1665, 0.0868, 0.1050);
/// Line between upper and lower receiver, and the slope of the magazine well's mouth.
const SPLIT: f32 = 0.0765; const SLANT: f32 = 0.208;
/// Hand guard: rear, front, centre height, half height, half width.
const GUARD: (f32, f32, f32, f32, f32) = (0.2078, 0.3780, 0.0915, 0.0342, 0.0364);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE * K, MUZZLE * K), left_hand: g(0.0, (GUARD.2 - GUARD.3) * K, 0.2900 * K), eject: g(0.0126 * K, 0.0940 * K, 0.1232 * K), mag: g(0.0, -0.0450 * K, 0.1370 * K), sight: g(0.0, SIGHT * K, REAR * K) };

// finishes of docs/ART_BIBLE.md 7; blued steel is one step off parkerised so that the bake can tell them apart
const ALU: Pt = pt(Mat::MetalPainted, 0x42464B, 0.18); const PARK: Pt = pt(Mat::MetalPainted, 0x42464C, 0.18); const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.12); const BARE: Pt = pt(Mat::MetalPainted, 0x7C7F82, 0.2); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.2);
// not finishes: the dark of openings, and our small lettering
const HOLE: Pt = pt(Mat::GunPolymer, 0x0C0D0F, 0.0); const MARK: Pt = pt(Mat::Flat, 0x8B8D8C, 0.0); const RED: Pt = pt(Mat::Flat, 0xA8372B, 0.0);

type Out = &'static [(f32, f32, f32)];
const LOWER: Out = &[(-0.0345, SPLIT, 0.0), (-0.0345, 0.0560, 0.0050), (-0.0200, 0.0521, 0.0150), (-0.0100, 0.0425, 0.0100), (-0.0087, 0.0362, 0.0), (0.0960, 0.0352, 0.0), (0.0960, SPLIT, 0.0)];
const LUG_R: Out = &[(0.0313, 0.0370, 0.0), (0.0313, 0.0034, 0.0020), (0.0461, 0.0032, 0.0020), (0.0455, 0.0092, 0.0020), (0.0401, 0.0143, 0.0060), (0.0372, 0.0228, 0.0080), (0.0403, 0.0311, 0.0060), (0.0451, 0.0370, 0.0)];
const LUG_F: Out = &[(0.0866, 0.0370, 0.0), (0.0926, 0.0255, 0.0080), (0.0906, 0.0137, 0.0060), (0.0870, 0.0098, 0.0020), (0.0872, 0.0034, 0.0025), (0.0960, 0.0034, 0.0), (0.0960, 0.0370, 0.0)];
const TRIGGER: Out = &[(0.0508, 0.0400, 0.0), (0.0604, 0.0400, 0.0), (0.0590, 0.0320, 0.0060), (0.0562, 0.0240, 0.0100), (0.0572, 0.0165, 0.0080), (0.0606, 0.0092, 0.0010), (0.0582, 0.0084, 0.0010), (0.0536, 0.0130, 0.0080), (0.0509, 0.0215, 0.0080), (0.0500, 0.0300, 0.0080)];
const TOWER: Out = &[(0.3853, 0.0960, 0.0), (0.3846, 0.1129, 0.0040), (0.4065, 0.1457, 0.0), (0.4329, 0.1457, 0.0), (0.4347, 0.0960, 0.0), (0.4229, 0.0960, 0.0), (0.4229, 0.1040, 0.0020), (0.3960, 0.1040, 0.0020), (0.3960, 0.0960, 0.0)];
const TOWER_HOLE: Out = &[(0.4112, 0.1410, 0.0020), (0.4246, 0.1410, 0.0020), (0.4246, 0.1140, 0.0020), (0.3938, 0.1140, 0.0020)];
const EAR: Out = &[(0.4060, 0.1445, 0.0), (0.4165, 0.1603, 0.0060), (0.4232, 0.1640, 0.0060), (0.4300, 0.1620, 0.0060), (0.4326, 0.1561, 0.0060), (0.4329, 0.1445, 0.0)];
const CARRY: Out = &[(-0.0112, 0.1238, 0.0), (-0.0027, 0.1481, 0.0030), (0.0320, 0.1481, 0.0), (0.0320, 0.1540, 0.0), (0.1690, 0.1540, 0.0040), (0.1764, 0.1500, 0.0060), (0.1800, 0.1439, 0.0080), (0.1807, 0.1238, 0.0)];
const CARRY_HOLE: Out = &[(0.0600, 0.1306, 0.0020), (0.0510, 0.1346, 0.0060), (0.0463, 0.1361, 0.0030), (0.0471, 0.1500, 0.0080), (0.1682, 0.1490, 0.0080), (0.1698, 0.1356, 0.0040), (0.1560, 0.1306, 0.0020)];
const CHEEK: Out = &[(0.0290, 0.1500, 0.0), (0.0290, 0.1682, 0.0), (0.1690, 0.1568, 0.0050), (0.1764, 0.1517, 0.0060), (0.1790, 0.1440, 0.0), (0.1702, 0.1440, 0.0), (0.1684, 0.1495, 0.0040), (0.1622, 0.1515, 0.0)];
const PEDESTAL: Out = &[(-0.0112, 0.1238, 0.0), (-0.0027, 0.1481, 0.0030), (0.0400, 0.1481, 0.0080), (0.0463, 0.1375, 0.0060), (0.0475, 0.1238, 0.0)];
const SIGHT_EAR: Out = &[(0.0013, 0.1465, 0.0), (0.0013, 0.1652, 0.0030), (0.0083, 0.1715, 0.0060), (0.0312, 0.1706, 0.0020), (0.0322, 0.1465, 0.0)];
/// Butt slices from top to toe: height, rear, front, half width.
const BUTT: [(f32, f32, f32, f32); 11] = [(0.1132, -0.2205, -0.2110, 0.0120), (0.1122, -0.2245, -0.2030, 0.0172), (0.1085, -0.2262, -0.1965, 0.0217), (0.1010, -0.2264, -0.1985, 0.0226), (0.0900, -0.2257, -0.2150, 0.0226), (0.0620, -0.2238, -0.2150, 0.0226), (0.0560, -0.2233, -0.2135, 0.0226), (0.0060, -0.2168, -0.2070, 0.0221), (-0.0160, -0.2138, -0.2010, 0.0208), (-0.0235, -0.2125, -0.2020, 0.0176), (-0.0258, -0.2105, -0.2045, 0.0135)];
const WEB: Out = &[(-0.2180, 0.0640, 0.0), (-0.0837, 0.0640, 0.0), (-0.0837, 0.0373, 0.0030), (-0.1560, 0.0330, 0.0200), (-0.1735, 0.0250, 0.0140), (-0.1800, 0.0080, 0.0200), (-0.1885, -0.0110, 0.0120), (-0.2010, -0.0215, 0.0040), (-0.2085, -0.0215, 0.0)];
/// Waffle slots in the side of the stock: first column, pitch, the heights of the three rows.
const WAFFLE: (f32, f32, [f32; 3]) = (-0.2017, 0.0311, [0.0835, 0.0755, 0.0675]);
const LEVER: Out = &[(-0.1632, 0.0103, 0.0010), (-0.1651, 0.0225, 0.0030), (-0.1609, 0.0352, 0.0060), (-0.1385, 0.0511, 0.0060), (-0.1334, 0.0541, 0.0060), (-0.0930, 0.0530, 0.0050), (-0.0887, 0.0485, 0.0030), (-0.0888, 0.0370, 0.0010), (-0.1269, 0.0371, 0.0060)];
/// Magazine edges from the well's mouth to the foot: rear and front, (forward, y).
const MAG_R: [(f32, f32); 6] = [(0.0966, 0.0680), (0.0966, 0.0040), (0.0995, -0.0285), (0.1052, -0.0588), (0.1123, -0.0858), (0.1205, -0.1102)];
const MAG_F: [(f32, f32); 6] = [(0.1655, 0.0680), (0.1655, 0.0110), (0.1684, -0.0200), (0.1735, -0.0480), (0.1791, -0.0715), (0.1849, -0.0934)];

pub fn build() -> Built { finish(asm()) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// The gun sorted by what moves, all in gun space at rest. The stock does not move in play: `STOCK_OUT` places it.
pub fn groups() -> [(&'static str, Asm); 5] {
    let (mut a, mut b, mut c, mut m, mut t, mut s) = (Asm::default(), Asm::default(), Asm::default(), Asm::default(), Asm::default(), Asm::default());
    barrel(&mut a); front_sight(&mut a); hand_guard(&mut a); tube(&mut a); housing(&mut a); stock(&mut s); a.0.append(&s.0.at(Vec3::Z * STOCK_OUT / K));
    bolt(&mut b); charging(&mut c); magazine(&mut m); t.add(plate(&rnd(TRIGGER, 3), &[], 0.0078, 0.0016).pt(PARK));
    [("body", a), ("bolt", b), ("charge", c), ("mag", m), ("trigger", t)].map(|(n, p)| (n, metres(p)))
}
fn housing(a: &mut Asm) { upper(a); carry(a); lower(a); hand_grip(a); controls(a); marks(a); }
/// Photo units to metres.
fn metres(a: Asm) -> Asm { let mut q = Asm::default(); q.0 = a.0.warp(|v| v * K); q }
pub const BOLT_TRAVEL: f32 = 0.082 * K;
pub const PARTS: &[Part] = &[
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: S.eject, axis: Vec3::Z, travel: BOLT_TRAVEL, hand: None },
    Part { name: "charge", motion: Motion::Slide, moves: Moves::Reload, pivot: g(0.0, 0.1165 * K, -0.0220 * K), axis: Vec3::Z, travel: 0.085 * K, hand: Some(g(-0.0165 * K, 0.1198 * K, -0.0215 * K)) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: Vec3::NEG_Y, travel: 0.110, hand: Some(g(-0.0113 * K, S.mag.y, 0.1370 * K)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, 0.0478 * K, 0.0525 * K), axis: Vec3::NEG_X, travel: 0.21, hand: None },
];

/// Middle version: the housing simplified, everything round built anew with fewer sides (the simplifier twists tubes). Far version: a few plain bodies
/// on the same outlines, so that the silhouette stays whole.
pub fn lods() -> Vec<(MeshData, f32)> {
    let m = build().0; let mut l = part_lods(&m); if l.len() < 3 { return l } let d = l[0].1;
    let (mut a, mut r) = (Asm::default(), Asm::default()); front_sight(&mut a); housing(&mut a); stock(&mut r); a.0.append(&r.0.at(Vec3::Z * STOCK_OUT / K)); charging(&mut a); magazine(&mut a); a.add(plate(&rnd(TRIGGER, 2), &[], 0.0078, 0.0).pt(PARK));
    let mut r = Asm::default(); rounds(&mut r, 10); l[1].0 = reduce(&finish(metres(a)).0, d * 0.0012, d * 0.0002).with(finish(metres(r)).0); l[2].0 = finish(metres(far())).0; l
}
/// Barrel, flash hider, hand guard, collar and stock tube with `n` sides.
fn rounds(a: &mut Asm, n: u32) {
    let near = n > 8; let q = |r: f32, f: f32| (r, f - 0.3700);
    if near { a.add(turn(&[q(0.01105, 0.3700), q(0.01105, 0.4730), q(0.00915, 0.4775), q(0.00915, 0.4980), q(0.01105, 0.5005), q(0.01105, 0.5615), q(0.0120, 0.5616), q(0.0120, MUZZLE), q(0.0076, MUZZLE), q(0.0076, 0.5834), (0.0, 0.5834 - 0.3700)], 0.0, n).fwd().go(0.0, BORE, 0.3700).pt(PARK)); for y in [0.0, 1.0] { a.add(strip(0.0121 * (1.0 - 2.0 * y), (0.5835, BORE), (0.6040, BORE), 0.0066).pt(HOLE)); } }
    let pipe = |p: &[(f32, f32)], y: f32| skin(&p.iter().map(|(r, f)| ring(g(0.0, y, *f), Vec3::X * *r, Vec3::Y * *r, 2.0, n)).collect::<Vec<_>>(), 62.0); if !near { a.add(pipe(&[(0.01105, 0.3700), (0.01105, 0.5615), (0.0120, 0.5620), (0.0120, MUZZLE)], BORE).pt(PARK)); }
    let (f0, f1, y, h, w) = GUARD; let r = |f: f32, d: f32| ring(g(0.0, y, f), Vec3::X * (w - d), Vec3::Y * (h - d), 2.25, n.max(8)); let mut s = vec![r(f0, 0.0060), r(f0 + 0.0040, 0.0)]; if near { let p = 0.01389; for i in 0..11 { let c = 0.2235 + p * i as f32; for (d, k) in [(-0.0019, 0.0), (0.0, 0.0019), (0.0019, 0.0)] { s.push(r(c + d, k)); } } }
    s.extend([r(f1 - 0.0040, 0.0004), r(f1, 0.0070)]); a.add(skin(&s, 40.0).pt(BLACK)); a.add(pipe(&[(0.0205, 0.1825), (0.0282, 0.1910), (0.0282, 0.2093)], y).pt(PARK)); a.add(pipe(&[(0.0162, -0.2300), (0.0162, -0.0350)], BORE).pt(ALU));
    if near { a.add(pipe(&[(0.0126, PORT.0), (0.0126, 0.1156), (0.0112, 0.1158), (0.0112, 0.1442), (0.0126, 0.1444), (0.0126, PORT.1 - 0.0031)], BORE).pt(PARK)); for (f0, f1) in [(0.0815, 0.1150), (0.1450, 0.1630)] { a.add(strip(0.0128, (f0, 0.0968), (f1, 0.0968), 0.0022).pt(BARE)); } }
}
fn far() -> Asm {
    let mut a = Asm::default(); let raw = |o: &[(f32, f32, f32)]| o.iter().map(|p| vec2(p.0, p.1)).collect::<Vec<_>>(); let c = |f0: f32, f1: f32, y0: f32, y1: f32, w: f32| plate(&pts(&[(f0, y0), (f1, y0), (f1, y1), (f0, y1)]), &[], w, 0.0); rounds(&mut a, 6);
    a.add(along(&raw(&[(0.0145, SPLIT, 0.0), (0.0168, 0.0930, 0.0), (0.0150, 0.1080, 0.0), (0.0086, 0.1165, 0.0), (0.0118, 0.1185, 0.0), (0.0118, 0.1245, 0.0), (-0.0118, 0.1245, 0.0), (-0.0118, 0.1185, 0.0), (-0.0086, 0.1165, 0.0), (-0.0150, 0.1080, 0.0), (-0.0168, 0.0930, 0.0), (-0.0145, SPLIT, 0.0)]), -0.0200, 0.1830, 0.0).pt(ALU));
    a.add(strip(0.0171, (PORT.0, 0.0959), (PORT.1, 0.0959), 0.0182).pt(HOLE)); a.add(strip(0.0174, (PORT.0, 0.0959), (PORT.1 - 0.0031, 0.0959), 0.0160).pt(PARK)); a.add(strip(0.0177, (0.0815, 0.0968), (0.1630, 0.0968), 0.0022).pt(BARE)); a.add(c(PORT.0, PORT.1, 0.0610, 0.0814, 0.0060).go(0.0170, 0.0, 0.0).pt(ALU)); a.add(c(0.0560, 0.0810, 0.0900, 0.1130, 0.0120).go(0.0190, 0.0, 0.0).pt(ALU));
    a.add(plate(&raw(CARRY), &[raw(CARRY_HOLE)], 0.0136, 0.0).pt(ALU)); a.add(plate(&raw(PEDESTAL), &[], 0.0235, 0.0).pt(ALU)); a.add(plate(&raw(SIGHT_EAR), &[], 0.0234, 0.0).pt(ALU)); a.add(c(0.0060, 0.0230, 0.1490, 0.1680, 0.0080).go(0.0150, 0.0, 0.0).pt(PARK)); a.add(c(-0.0285, -0.0165, 0.1120, 0.1210, 0.0440).pt(ALU));
    a.add(plate(&raw(LOWER), &[], 0.0256, 0.0).pt(ALU)); a.add(plate(&raw(LUG_R), &[], 0.0220, 0.0).pt(ALU)); a.add(plate(&raw(LUG_F), &[], 0.0160, 0.0).pt(ALU)); a.add(c(0.0440, 0.0900, 0.0049, 0.0079, 0.0120).pt(ALU)); a.add(plate(&raw(TRIGGER), &[], 0.0078, 0.0).pt(PARK));
    a.add(plate(&raw(&[(0.0932, SPLIT, 0.0), (0.0922, 0.0060, 0.0), (0.1722, 0.0226, 0.0), (0.1750, 0.0610, 0.0), (0.1838, 0.0650, 0.0), (0.1838, SPLIT, 0.0)]), &[], 0.0300, 0.0).pt(ALU)); a.add(rod(0.0186, 0.0150, 0.0, 8).fwd().go(0.0, BORE, -0.0345).pt(ALU));
    a.add(loft(&[(-0.0087, 0.0374, 0.0317, 0.0372, 0.0126), (-0.0116, 0.0200, 0.0315, 0.0141, 0.0130), (-0.0267, -0.0021, 0.0210, -0.0094, 0.0137), (-0.0507, -0.0372, 0.0058, -0.0445, 0.0147), (-0.0608, -0.0572, -0.0046, -0.0682, 0.0148)], 3.0, 8).pt(BLACK));
    let mut o = vec![]; for (e, k) in [(&MAG_R, 1), (&MAG_F, 0)] { for i in 0..6 { let i = if k == 1 { i } else { 5 - i }; o.push(vec2(e[i].0, e[i].1)) } } a.add(plate(&o, &[], 0.0240, 0.0).pt(ALU));
    a.add(plate(&raw(TOWER), &[raw(TOWER_HOLE)], 0.0135, 0.0).pt(PARK)); a.add(plate(&raw(EAR), &[], 0.0136, 0.0).pt(PARK)); a.add(c(0.3853, 0.4347, 0.0760, 0.1060, 0.0230).pt(PARK)); a.add(c(0.4229, 0.4410, 0.0680, 0.0800, 0.0100).pt(PARK));
    let mut s = Asm::default(); let r = 0.0194; s.add(along(&raw(&[(-0.0165, 0.0618, 0.0), (0.0165, 0.0618, 0.0), (r, 0.0866, 0.0), (0.0168, 0.1020, 0.0), (0.0097, 0.1083, 0.0), (-0.0097, 0.1083, 0.0), (-0.0168, 0.1020, 0.0), (-r, 0.0866, 0.0)]), -0.2200, -0.0475, 0.0).pt(BLACK));
    for y in WAFFLE.2 { for x in [-1.0f32, 1.0] { s.add(strip(x * (r + 0.0003), (WAFFLE.0 - 0.0130, y), (WAFFLE.0 + WAFFLE.1 * 4.0 + 0.0140, y), 0.0040).pt(HOLE)); } }
    s.add(plate(&raw(WEB), &[], 0.0215, 0.0).pt(BLACK)); s.add(plate(&raw(LEVER), &[], 0.0265, 0.0).pt(BLACK)); s.add(skin(&[10usize, 8, 5, 2, 0].map(|i| { let b = BUTT[i]; ring(g(0.0, b.0, (b.1 + b.2) * 0.5), Vec3::X * b.3, g(0.0, 0.0, (b.2 - b.1) * 0.5), 5.0, 8) }), 38.0).pt(BLACK)); a.0.append(&s.0.at(Vec3::Z * STOCK_OUT / K)); a
}

/// Flat strip on a side face at `x` (its sign picks the side) from one (forward, y) point to another.
fn strip(x: f32, a: (f32, f32), b: (f32, f32), w: f32) -> MeshData {
    let (p, q) = (g(x, a.1, a.0), g(x, b.1, b.0)); let n = Vec3::X * x.signum(); let s = (q - p).normalize_or_zero().cross(n) * w * 0.5; let mut m = MeshData::new();
    for c in [p - s, p + s, q + s, q - s] { m.verts.push(Vertex::new(c, n, vec2(-c.z, c.y))) } let u = (m.verts[1].p() - m.verts[0].p()).cross(m.verts[2].p() - m.verts[0].p()).dot(n) > 0.0; m.idx.extend(if u { [0u32, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] }); m
}
/// Extrude an outline drawn in (x, y) along the barrel from `f0` to `f1`.
fn along(o: &[Vec2], f0: f32, f1: f32, bevel: f32) -> MeshData { slab(o, &[], f1 - f0, bevel).at(vec3(0.0, 0.0, -(f0 + f1) * 0.5)) }
/// Limb skinned over slices, each given by its rear point, front point (forward, y) and half width.
fn loft(st: &[(f32, f32, f32, f32, f32)], e: f32, n: u32) -> MeshData { skin(&st.iter().map(|s| ring(g(0.0, (s.1 + s.3) * 0.5, (s.0 + s.2) * 0.5), Vec3::X * s.4, g(0.0, (s.3 - s.1) * 0.5, (s.2 - s.0) * 0.5), e, n)).collect::<Vec<_>>(), 40.0) }

fn barrel(a: &mut Asm) {
    let f0 = 0.3700; let q = |r: f32, f: f32| (r, f - f0);
    a.add(turn(&[(0.0, 0.0), q(0.01105, f0), q(0.01105, 0.4730), q(0.00915, 0.4775), q(0.00915, 0.4980), q(0.01105, 0.5005), q(0.01105, 0.5615), (0.0, 0.5615 - f0)], 0.0, 16).fwd().go(0.0, BORE, f0).pt(PARK));
    // flash hider: two crush rings, then a cage with five slots, closed below, open at the mouth
    let h = 0.5605; let q = |r: f32, f: f32| (r, f - h);
    a.add(turn(&[(0.0, 0.0), q(0.0120, h), q(0.0120, 0.5665), q(0.0106, 0.5682), q(0.0120, 0.5700), q(0.0120, 0.5742), q(0.0106, 0.5759), q(0.0120, 0.5777), q(0.0120, 0.5835), (0.0, 0.5835 - h)], 0.0, 16).fwd().go(0.0, BORE, h).pt(PARK));
    for (c, w) in [(0.0f32, 0.30f32), (60.0, 0.30), (120.0, 0.30), (180.0, 0.30), (270.0, 0.82)] { let c = c.to_radians(); let arc = |r: f32, k: f32| vec2(r * (c + k * w).cos(), BORE + r * (c + k * w).sin()); a.add(along(&[arc(0.0078, -1.0), arc(0.0120, -1.0), arc(0.0120, -0.5), arc(0.0120, 0.0), arc(0.0120, 0.5), arc(0.0120, 1.0), arc(0.0078, 1.0)], 0.5830, 0.6045, 0.0).pt(PARK)); }
    a.add(turn(&[(0.0076, 0.0), (0.0120, 0.0), (0.0120, 0.0065), (0.0076, 0.0065), (0.0076, 0.0)], 0.0007, 18).fwd().go(0.0, BORE, MUZZLE - 0.0065).pt(PARK)); a.add(rod(0.0076, 0.0008, 0.0, 12).fwd().go(0.0, BORE, 0.5834).pt(HOLE));
}
/// Gas block with the triangular tower, two protecting ears and the post between them.
fn front_sight(a: &mut Asm) {
    for (f, l) in [(0.3853, 0.0107), (0.4229, 0.0118)] { a.add(rod(0.0134, l, 0.0012, 16).fwd().go(0.0, BORE, f).pt(PARK)); a.add(block(0.0150, 0.0100, l, 0.0015).go(0.0, BORE - 0.0105, f + l * 0.5).pt(PARK)); }
    a.add(plate(&rnd(TOWER, 2), &[rnd(TOWER_HOLE, 2)], 0.0135, 0.0018).pt(PARK));
    for x in [-0.0056, 0.0056] { a.add(plate(&rnd(EAR, 3), &[], 0.0024, 0.0006).go(x, 0.0, 0.0).pt(PARK)); }
    a.add(rod(0.0013, SIGHT - 0.1445, 0.0003, 8).go(0.0, 0.1445, 0.4235).pt(PARK));
    // detent boss under the apex, sling eye under the rear ring, taper pins, bayonet lug under the front ring
    a.add(rod(0.0054, 0.0140, 0.0, 10).go(0.0, 0.1315, 0.4225).pt(PARK)); a.add(plate(&rnd(&[(0.3836, 0.0830, 0.0), (0.3836, 0.0692, 0.0030), (0.3932, 0.0692, 0.0030), (0.3932, 0.0830, 0.0)], 2), &[ngon(0.3884, 0.0746, 0.0020, 8, 0.0)], 0.0070, 0.0010).pt(PARK)); for f in [0.3906, 0.4288] { a.add(rod(0.0017, 0.0186, 0.0, 8).right().go(-0.0093, 0.0822, f).pt(PARK)); }
    a.add(plate(&rnd(&[(0.4229, 0.0800, 0.0), (0.4229, 0.0670, 0.0015), (0.4400, 0.0690, 0.0015), (0.4414, 0.0755, 0.0010), (0.4347, 0.0800, 0.0)], 2), &[], 0.0100, 0.0012).pt(PARK));
}
fn hand_guard(a: &mut Asm) {
    let (f0, f1, y, h, w) = GUARD; let r = |f: f32, d: f32| ring(g(0.0, y, f), Vec3::X * (w - d), Vec3::Y * (h - d), 2.25, 16); let mut s = vec![r(f0, 0.0070), r(f0 + 0.0014, 0.0022), r(f0 + 0.0040, 0.0)];
    // eleven narrow grooves between twelve pads
    let p = 0.01389; let first = 0.2235; for i in 0..11 { let c = first + p * i as f32; for (d, k) in [(-0.0019, 0.0), (0.0, 0.0019), (0.0019, 0.0)] { s.push(r(c + d, k)); } }
    s.extend([r(f1 - 0.0040, 0.0004), r(f1 - 0.0014, 0.0026), r(f1, 0.0080)]); a.add(skin(&s, 32.0).pt(BLACK));
    // joint of the two halves
    a.add(plate(&rrect((f0 + f1) * 0.5, y, f1 - f0 - 0.0090, 0.0046, 0.0010, 1), &[], w * 2.0 + 0.0016, 0.0010).pt(BLACK));
    a.add(turn(&[(0.0, 0.0), (0.0226, 0.0), (0.0226, 0.0072), (0.0, 0.0072)], 0.0012, 20).fwd().go(0.0, y, f1 - 0.0008).pt(PARK));
    // sprung collar and barrel nut behind
    a.add(turn(&[(0.0, 0.0), (0.0205, 0.0), (0.0240, 0.0030), (0.0282, 0.0085), (0.0282, 0.0135), (0.0268, 0.0150), (0.0282, 0.0165), (0.0282, 0.0268), (0.0, 0.0268)], 0.0, 20).fwd().go(0.0, y, 0.1825).pt(PARK));
}
fn upper(a: &mut Asm) {
    // cross-section: rounded body with shoulders up to the rail; around the port it is an open C round the bolt's tunnel
    let half: [(f32, f32, f32); 7] = [(0.0128, SPLIT, 0.0), (0.0164, 0.0835, 0.0040), (0.0168, 0.0930, 0.0060), (0.0162, 0.1035, 0.0060), (0.0126, 0.1125, 0.0050), (0.0086, 0.1165, 0.0020), (0.0082, 0.1200, 0.0)];
    let full: Vec<_> = half.iter().copied().chain(half.iter().rev().map(|p| (-p.0, p.1, p.2))).collect(); let o = rnd(&full, 3);
    a.add(along(&o, -0.0200, PORT.0, 0.0).pt(ALU)); a.add(along(&o, PORT.1, 0.1830, 0.0).pt(ALU));
    let r = 0.0136; let (t0, t1) = (((PORT.2 - BORE) / r).asin(), std::f32::consts::PI * 2.0 - ((PORT.3 - BORE) / r).asin()); // from the lower lip round the left side to the upper lip
    let mut c: Vec<(f32, f32, f32)> = vec![half[0], half[1], (0.0166, PORT.2, 0.0)]; for i in 0..=14 { let t = t0 - (t0 + t1) * i as f32 / 14.0; c.push((r * t.cos(), BORE + r * t.sin(), 0.0)) }
    c.push((0.0158, PORT.3, 0.0)); c.extend(&half[4..]); c.extend(half.iter().rev().map(|p| (-p.0, p.1, p.2))); a.add(along(&rnd(&c, 3), PORT.0, PORT.1, 0.0).pt(ALU));
    // raised frame with rounded corners round the port, hinge rod and the cover hanging open
    let (pc, py, pl, ph) = ((PORT.0 + PORT.1) * 0.5, (PORT.2 + PORT.3) * 0.5, PORT.1 - PORT.0, PORT.3 - PORT.2);
    a.add(plate(&rrect(pc, py + 0.0004, pl + 0.0060, ph + 0.0050, 0.0060, 3), &[rrect(pc, py, pl - 0.0010, ph - 0.0010, 0.0050, 3)], 0.0040, 0.0008).go(0.0158, 0.0, 0.0).pt(ALU));
    a.add(rod(0.0021, 0.0960, 0.0004, 8).fwd().go(0.0186, 0.0846, 0.0782).pt(PARK));
    a.add(plate(&rrect(pc, 0.0712, pl + 0.0010, 0.0204, 0.0040, 2), &[], 0.0026, 0.0008).go(0.0186, 0.0, 0.0).pt(ALU));
    for f in [0.0988, 0.1477] { a.add(plate(&rrect(f, 0.0712, 0.0350, 0.0146, 0.0030, 2), &[], 0.0040, 0.0008).go(0.0186, 0.0, 0.0).pt(ALU)); } a.add(block(0.0056, 0.0120, 0.0062, 0.0008).go(0.0190, 0.0724, 0.1233).pt(PARK));
    a.add(rod(0.0135, 0.0006, 0.0, 16).fwd().go(0.0, BORE, PORT.1 - 0.0004).pt(HOLE)); let arc = |r: f32| (0..=10).map(move |i| { let t = t0 - (t0 + t1) * i as f32 / 10.0; vec2(r * t.cos(), BORE + r * t.sin()) }); a.add(along(&arc(0.0133).chain(arc(0.0130).rev()).collect::<Vec<_>>(), PORT.0, PORT.1, 0.0).pt(HOLE));
    // case deflector: a wedge that grows towards the port
    a.add(plate(&rnd(&[(0.0545, 0.0900, 0.0030), (0.0800, 0.0895, 0.0), (0.0812, 0.1080, 0.0030), (0.0790, 0.1135, 0.0020), (0.0575, 0.1125, 0.0050), (0.0540, 0.1017, 0.0040)], 2), &[], 0.0200, 0.0030).go(0.0165, 0.0, 0.0).warp(|p| { let f = -p.z; if p.x > 0.0150 { vec3(p.x - lerp(0.0085, 0.0, smoothstep(0.0530, 0.0800, f)) - 0.0030 * smoothstep(0.1040, 0.1135, p.y), p.y, p.z) } else { p } }).pt(ALU));
    // forward assist: a short tube that sinks into the receiver behind the deflector, plunger with a wide head
    a.add(skin(&[(-0.0170, 0.0186, 0.0078), (-0.0160, 0.0186, 0.0086), (0.0100, 0.0164, 0.0088), (0.0280, 0.0126, 0.0088), (0.0400, 0.0070, 0.0082)].map(|(f, x, r)| ring(g(x, 0.0920, f), Vec3::X * r, Vec3::Y * r, 2.0, 14)), 40.0).pt(ALU));
    a.add(turn(&[(0.0, 0.0), (0.0050, 0.0), (0.0078, 0.0010), (0.0078, 0.0052), (0.0048, 0.0062), (0.0048, 0.0160), (0.0, 0.0160)], 0.0, 14).fwd().ry(0.075).go(0.0196, 0.0920, -0.0290).pt(PARK));
    // rail with shallow cross slots: at slot size deep teeth turn into dots
    let (r0, r1, n) = (-0.0150, 0.1807, 20); let k = (r1 - r0) / n as f32; let mut p = vec![vec2(r0, 0.1180), vec2(r1, 0.1180), vec2(r1, 0.1245)]; for i in (1..n).rev() { let f = r0 + k * i as f32; for (d, y) in [(0.0026, 0.1245), (0.0026, 0.1229), (-0.0026, 0.1229), (-0.0026, 0.1245)] { p.push(vec2(f + d, y)) } } p.push(vec2(r0, 0.1245));
    a.add(plate(&p, &[], 0.0236, 0.0).pt(ALU));
}
/// Carrying handle clamped on the rail; the sight line runs through a trough along its top.
fn carry(a: &mut Asm) {
    a.add(plate(&rnd(CARRY, 2), &[rnd(CARRY_HOLE, 2)], 0.0130, 0.0020).pt(ALU)); for x in [-0.0052, 0.0052] { a.add(plate(&rnd(CHEEK, 2), &[], 0.0032, 0.0009).go(x, 0.0, 0.0).pt(ALU)); }
    a.add(plate(&rrect(0.0848, 0.1265, 0.1905, 0.0084, 0.0, 1), &[], 0.0206, 0.0014).pt(ALU));
    a.add(plate(&rnd(PEDESTAL, 2), &[], 0.0235, 0.0024).pt(ALU)); for x in [-0.0094, 0.0094] { a.add(plate(&rnd(SIGHT_EAR, 2), &[], 0.0046, 0.0012).go(x, 0.0, 0.0).pt(ALU)); }
    for (f, l) in [(0.0448, 0.0275), (0.1664, 0.0286)] { a.add(plate(&rrect(f, 0.1258, l, 0.0136, 0.0030, 2), &[], 0.0310, 0.0030).pt(ALU)); }
    for x in [-0.01185, 0.01185] { a.add(strip(x, (0.0008, 0.1392), (0.0288, 0.1392), 0.0100).pt(HOLE)); } a.add(rod(0.0028, 0.0205, 0.0, 8).fwd().go(0.0186, 0.0846, 0.1130).pt(PARK));
    // rear sight: aperture leaf across the bore, windage drum on the right, elevation wheel in the pedestal
    a.add(slab(&rnd(&[(-0.0050, 0.1465, 0.0), (0.0050, 0.1465, 0.0), (0.0050, 0.1620, 0.0045), (-0.0050, 0.1620, 0.0045)], 3), &[ngon(0.0, SIGHT, 0.0021, 10, 0.0)], 0.0030, 0.0006).at(g(0.0, 0.0, REAR)).pt(PARK));
    a.add(rod(0.0098, 0.0082, 0.0012, 16).right().go(0.0112, 0.1588, 0.0142).pt(PARK)); a.add(rod(0.0135, 0.0072, 0.0, 14).go(0.0, 0.1362, 0.0160).pt(PARK));
}
fn lower(a: &mut Asm) {
    a.add(plate(&rnd(LOWER, 3), &[], 0.0256, 0.0022).pt(ALU)); a.add(rod(0.0186, 0.0150, 0.0, 20).fwd().go(0.0, BORE, -0.0345).pt(ALU));
    a.add(plate(&rnd(LUG_R, 2), &[], 0.0220, 0.0018).pt(ALU)); a.add(plate(&rnd(LUG_F, 2), &[], 0.0160, 0.0014).pt(ALU)); a.add(plate(&rrect(0.0670, 0.0064, 0.0460, 0.0030, 0.0008, 1), &[], 0.0120, 0.0008).pt(ALU));
    // magazine well: a real open shaft with a slanted mouth and a flared lip
    let slant = |m: MeshData, y0: f32| m.warp(move |p| if p.y < 0.0200 { vec3(p.x, p.y - y0 + 0.0042 + SLANT * (-p.z - 0.0949), p.z) } else { p });
    let shaft = |x: f32, f0: f32, f1: f32, r: f32| rrect(0.0, (f0 + f1) * 0.5, x * 2.0, f1 - f0, r, 3); let hole = shaft(0.0130, 0.0956, 0.1667, 0.0015);
    a.add(slant(deck(&shaft(0.0148, 0.0932, 0.1698, 0.0045), std::slice::from_ref(&hole), SPLIT, 0.0).go(0.0, SPLIT * 0.5, 0.0), 0.0).pt(ALU));
    a.add(deck(&shaft(0.0160, 0.0922, 0.1722, 0.0050), &[hole], 0.0062, 0.0012).warp(|p| vec3(p.x, p.y + 0.0070 + SLANT * (-p.z - 0.0949), p.z)).pt(ALU));
    a.add(deck(&shaft(0.0134, 0.0950, 0.1672, 0.0), &[], 0.0010, 0.0).go(0.0, 0.0762, 0.0).pt(HOLE));
    // front pivot lug
    a.add(plate(&rnd(&[(0.1650, 0.0470, 0.0), (0.1700, 0.0490, 0.0060), (0.1745, 0.0610, 0.0060), (0.1835, 0.0640, 0.0070), (0.1840, SPLIT + 0.0010, 0.0), (0.1650, SPLIT + 0.0010, 0.0)], 3), &[], 0.0225, 0.0020).pt(ALU));
}
fn hand_grip(a: &mut Asm) {
    a.add(loft(&[(-0.0087, 0.0374, 0.0317, 0.0372, 0.0126), (-0.0116, 0.0200, 0.0315, 0.0141, 0.0130), (-0.0171, 0.0120, 0.0300, 0.0044, 0.0132), (-0.0212, 0.0059, 0.0240, -0.0017, 0.0134), (-0.0267, -0.0021, 0.0210, -0.0094, 0.0137),
        (-0.0315, -0.0091, 0.0203, -0.0154, 0.0140), (-0.0349, -0.0141, 0.0219, -0.0200, 0.0142), (-0.0377, -0.0182, 0.0206, -0.0240, 0.0143), (-0.0404, -0.0221, 0.0150, -0.0285, 0.0144), (-0.0438, -0.0272, 0.0114, -0.0338, 0.0145), (-0.0507, -0.0372, 0.0058, -0.0445, 0.0147),
        (-0.0600, -0.0506, -0.0038, -0.0600, 0.0151), (-0.0618, -0.0535, -0.0026, -0.0642, 0.0152), (-0.0608, -0.0572, -0.0046, -0.0682, 0.0144)], 3.0, 16).pt(BLACK));
}
/// Pins, selector, magazine release and bolt catch.
fn controls(a: &mut Asm) {
    let pin = |x: f32, r: f32, h: f32, f: f32, y: f32| rod(r, 0.0040 + h, if r > 0.004 { h * 0.6 } else { 0.0 }, if r > 0.004 { 12 } else { 8 }).right().go(x - 0.0040, y, f).pt(PARK);
    for (f, y, r, x) in [(-0.0015, 0.0655, 0.0058, 0.0128), (0.1762, 0.0680, 0.0054, 0.0113), (0.0521, 0.0478, 0.0025, 0.0128), (0.0749, 0.0572, 0.0025, 0.0128)] { a.add(pin(x, r, if r > 0.004 { 0.0014 } else { 0.0005 }, f, y).both()); }
    a.add(rod(0.0022, 0.0170, 0.0004, 10).right().go(-0.0085, 0.0066, 0.0918).pt(PARK));
    // selector: stub on the right, lever on the left
    a.add(pin(0.0128, 0.0055, 0.0008, 0.0208, 0.0540)); a.add(strip(0.0137, (0.0170, 0.0540), (0.0208, 0.0540), 0.0014).pt(HOLE));
    a.add(rod(0.0062, 0.0040, 0.0008, 10).right().go(-0.0168, 0.0540, 0.0208).pt(PARK)); a.add(plate(&rnd(&[(0.0180, 0.0500, 0.0030), (0.0420, 0.0512, 0.0030), (0.0440, 0.0540, 0.0020), (0.0420, 0.0568, 0.0030), (0.0180, 0.0580, 0.0030)], 2), &[], 0.0032, 0.0010).go(-0.0168, 0.0, 0.0).pt(PARK));
    // magazine release in its fence on the right, the catch's flat end on the left
    let fence = rnd(&[(0.0800, 0.0605, 0.0025), (0.0800, 0.0372, 0.0025), (0.1000, 0.0372, 0.0020), (0.1035, 0.0290, 0.0030), (0.1078, 0.0290, 0.0030), (0.1092, 0.0605, 0.0025)], 2);
    a.add(plate(&fence, &[rrect(0.0907, 0.0500, 0.0142, 0.0176, 0.0030, 2)], 0.0050, 0.0007).go(0.0152, 0.0, 0.0).pt(ALU)); a.add(plate(&rrect(0.0907, 0.0500, 0.0150, 0.0184, 0.0, 1), &[], 0.0040, 0.0).go(0.0138, 0.0, 0.0).pt(HOLE));
    a.add(plate(&rrect(0.0905, 0.0500, 0.0084, 0.0140, 0.0038, 3), &[], 0.0060, 0.0010).go(0.0143, 0.0, 0.0).pt(PARK)); a.add(plate(&rrect(0.0945, 0.0500, 0.0170, 0.0082, 0.0038, 3), &[], 0.0030, 0.0008).go(-0.0152, 0.0, 0.0).pt(PARK));
    // bolt catch: ribbed paddle over a stem on the left
    a.add(plate(&rnd(&[(0.0800, 0.0600, 0.0020), (0.0790, 0.0660, 0.0030), (0.0800, 0.0740, 0.0040), (0.0925, 0.0740, 0.0040), (0.0930, 0.0660, 0.0030), (0.0905, 0.0600, 0.0020)], 2), &[], 0.0052, 0.0014).go(-0.0145, 0.0, 0.0).pt(PARK)); for y in [0.0672, 0.0695, 0.0718] { a.add(strip(-0.0173, (0.0810, y), (0.0912, y), 0.0010).pt(HOLE)); }
}
/// Our own number and the selector's two signs, engraved and filled: a bar for safe, a red dot for fire.
fn marks(a: &mut Asm) {
    // strokes per character in a cell 0.6 wide, 1 high: S 4 0 7 1 8
    const N: [&[(f32, f32, f32, f32)]; 6] = [&[(0.6, 1.0, 0.0, 1.0), (0.0, 1.0, 0.0, 0.5), (0.0, 0.5, 0.6, 0.5), (0.6, 0.5, 0.6, 0.0), (0.6, 0.0, 0.0, 0.0)], &[(0.45, 0.0, 0.45, 1.0), (0.45, 1.0, 0.0, 0.35), (0.0, 0.35, 0.6, 0.35)], &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.6, 1.0), (0.6, 1.0, 0.6, 0.0), (0.6, 0.0, 0.0, 0.0)], &[(0.0, 1.0, 0.6, 1.0), (0.6, 1.0, 0.2, 0.0)], &[(0.3, 0.0, 0.3, 1.0), (0.3, 1.0, 0.1, 0.8)], &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.6, 1.0), (0.6, 1.0, 0.6, 0.0), (0.6, 0.0, 0.0, 0.0), (0.0, 0.5, 0.6, 0.5)]];
    let h = 0.0052; for (i, c) in N.iter().enumerate() { let f = 0.1560 - i as f32 * h * 0.95 - if i > 0 { 0.0030 } else { 0.0 }; for q in c.iter() { a.add(strip(-0.01495, (f - q.0 * h, 0.0400 + q.1 * h), (f - q.2 * h, 0.0400 + q.3 * h), 0.0007).pt(MARK)); } }
    for s in [1.0f32, -1.0] { let x = 0.01292 * s; a.add(strip(x, (0.0310, 0.0625), (0.0350, 0.0625), 0.0016).pt(MARK)); a.add(strip(x, (0.0196, 0.0650), (0.0220, 0.0650), 0.0024).pt(RED)); }
}
/// Receiver extension with its nut and end plate; the stock slides on it.
fn tube(a: &mut Asm) {
    a.add(rod(0.0162, 0.1950, 0.0010, 18).fwd().go(0.0, BORE, -0.2300).pt(ALU)); a.add(turn(&[(0.0, 0.0), (0.0178, 0.0), (0.0178, 0.0036), (0.0166, 0.0052), (0.0178, 0.0068), (0.0178, 0.0105), (0.0, 0.0105)], 0.0, 18).fwd().go(0.0, BORE, -0.0478).pt(PARK));
    a.add(along(&rnd(&[(-0.0160, 0.0570, 0.0100), (0.0160, 0.0570, 0.0100), (0.0186, 0.0920, 0.0), (0.0160, 0.1110, 0.0150), (-0.0160, 0.1110, 0.0150), (-0.0186, 0.0920, 0.0)], 4), -0.0373, -0.0343, 0.0006).pt(PARK));
}
/// Collapsible stock: sleeve with waffle slots, thin web below, release lever with its pin, butt with a long toe.
fn stock(a: &mut Asm) {
    let r = 0.0194; let mut o: Vec<(f32, f32, f32)> = vec![(-0.0165, 0.0618, 0.0030), (0.0165, 0.0618, 0.0030), (r - 0.0028, 0.0640, 0.0), (r - 0.0028, 0.0862, 0.0), (r, 0.0866, 0.0)]; for i in 1..=11 { let t = std::f32::consts::PI * i as f32 / 12.0; o.push((r * t.cos(), BORE + r * 0.97 * t.sin(), 0.0)) } o.extend([(-r, 0.0866, 0.0), (0.0028 - r, 0.0862, 0.0), (0.0028 - r, 0.0640, 0.0)]);
    a.add(along(&rnd(&o, 2), -0.2200, -0.0475, 0.0012).pt(BLACK));
    // the slots are real openings in a skin over the sleeve's sunk flank
    let mut h = vec![]; for i in 0..5 { for y in WAFFLE.2 { h.push(rrect(WAFFLE.0 + WAFFLE.1 * i as f32, y, 0.0276, 0.0046, 0.0, 1)) } }
    a.add(plate(&rrect(-0.1333, 0.0755, 0.1716, 0.0262, 0.0, 1), &h, 0.0030, 0.0).go(r - 0.0015, 0.0, 0.0).both().pt(BLACK)); for x in [-1.0f32, 1.0] { for y in WAFFLE.2 { a.add(strip(x * (r - 0.0026), (WAFFLE.0 - 0.0150, y), (WAFFLE.0 + WAFFLE.1 * 4.0 + 0.0150, y), 0.0060).pt(HOLE)); } }
    a.add(skin(&BUTT.iter().rev().map(|b| ring(g(0.0, b.0, (b.1 + b.2) * 0.5), Vec3::X * b.3, g(0.0, 0.0, (b.2 - b.1) * 0.5), 5.0, 16)).collect::<Vec<_>>(), 38.0).pt(BLACK));
    a.add(plate(&rnd(WEB, 3), &[], 0.0215, 0.0026).pt(BLACK)); for x in [-0.01085, 0.01085] { a.add(strip(x, (-0.2110, 0.0568), (-0.1750, 0.0568), 0.0052).pt(HOLE)); }
    a.add(plate(&rnd(LEVER, 2), &[], 0.0265, 0.0026).pt(BLACK)); a.add(rod(0.0058, 0.0385, 0.0010, 12).go(0.0, 0.0245, -0.1115).pt(PARK));
    // sling loop at the toe
    a.add(hoop(0.0040, 0.0062, 0.0030, 0.0006, 12).right().go(0.0, -0.0205, -0.1935).pt(PARK));
}
/// Carrier as the port shows it: dark steel 4 mm below the wall, teeth low on the rear part, a waist with two gas holes, extractor claw at the front;
/// only two narrow strips are worn bare. It ends 3 mm short of the port's front edge.
fn bolt(a: &mut Asm) {
    let f0 = PORT.0 + 0.0005; let f3 = PORT.1 - 0.0031; for (r, b, e) in [(0.0126, f0, 0.1156), (0.0112, 0.1150, 0.1450), (0.0126, 0.1444, f3)] { a.add(rod(r, e - b, if r > 0.012 { 0.0006 } else { 0.0 }, 16).fwd().go(0.0, BORE, b).pt(PARK)); }
    for i in 0..12 { let f = 0.0818 + i as f32 * 0.0027; a.add(strip(0.0127, (f, 0.0902), (f + 0.0012, 0.0948), 0.0011).pt(HOLE)); } a.add(strip(0.01272, (f0 + 0.0008, 0.0968), (0.1150, 0.0968), 0.0016).pt(BARE)); a.add(strip(0.01272, (0.1450, 0.0968), (f3 - 0.0006, 0.0968), 0.0022).pt(BARE));
    for y in [0.0925, 0.0994] { a.add(rod(0.0017, 0.0006, 0.0, 8).right().go((0.0112f32 * 0.0112 - (y - BORE) * (y - BORE)).max(0.0).sqrt() - 0.0003, y, 0.1291).pt(HOLE)); }
    a.add(strip(0.01268, (0.1500, 0.0912), (f3, 0.0912), 0.0066).pt(HOLE)); a.add(plate(&rnd(&[(0.1508, 0.0888, 0.0010), (f3, 0.0888, 0.0), (f3, 0.0936, 0.0), (0.1508, 0.0936, 0.0010)], 1), &[], 0.0016, 0.0004).go(0.0127, 0.0, 0.0).pt(PARK));
}/// T-shaped charging handle with a latch on its left wing.
fn charging(a: &mut Asm) {
    a.add(deck(&rnd(&[(-0.0222, -0.0285, 0.0030), (-0.0222, -0.0195, 0.0030), (-0.0070, -0.0165, 0.0030), (0.0070, -0.0165, 0.0030), (0.0222, -0.0195, 0.0030), (0.0222, -0.0285, 0.0030), (0.0070, -0.0268, 0.0060), (-0.0070, -0.0268, 0.0060)], 2), &[], 0.0092, 0.0020).go(0.0, 0.1165, 0.0).pt(ALU));
    a.add(block(0.0120, 0.0060, 0.0120, 0.0014).go(-0.0165, 0.1168, -0.0215).pt(PARK)); a.add(block(0.0120, 0.0070, 0.1100, 0.0010).go(0.0, 0.1120, 0.0320).pt(ALU));
}
/// Point between the magazine's rear (u = 0) and front edge (u = 1), `t` = 0 at the lips, 1 at the foot.
fn on_mag(t: f32, u: f32) -> Vec2 { let at = |e: &[(f32, f32); 6]| { let q: Vec<Vec3> = e[1..].iter().map(|p| vec3(p.0, p.1, 0.0)).collect(); let c = spline(&q, 8); let k = ((t - 0.35) / 0.65).clamp(0.0, 1.0) * (c.len() - 1) as f32; let i = (k as usize).min(c.len() - 2); if t < 0.35 { vec2(e[0].0, e[0].1).lerp(vec2(e[1].0, e[1].1), t / 0.35) } else { c[i].lerp(c[i + 1], k - i as f32).truncate() } }; at(&MAG_R).lerp(at(&MAG_F), u) }
/// Curved patch of the magazine's side.
fn patch(t0: f32, t1: f32, u0: f32, u1: f32, n: u32) -> Vec<Vec2> { let mut o = vec![]; for i in 0..=n { o.push(on_mag(lerp(t0, t1, i as f32 / n as f32), u0)) } for i in 0..=n { o.push(on_mag(lerp(t1, t0, i as f32 / n as f32), u1)) } o }
fn magazine(a: &mut Asm) {
    let mut o = vec![on_mag(0.06, 0.0)]; for i in 0..=8 { o.push(on_mag(0.35 + 0.65 * i as f32 / 8.0, 0.0)) } for i in 0..=8 { o.push(on_mag(1.0 - 0.65 * i as f32 / 8.0, 1.0)) } o.push(on_mag(0.06, 1.0));
    a.add(plate(&o, &[], 0.0226, 0.0030).pt(ALU));
    // four pressed ribs, then the floor plate
    for u in [0.13, 0.37, 0.65, 0.87] { a.add(plate(&patch(0.385, 0.960, u - 0.042, u + 0.042, 5), &[], 0.0256, 0.0014).pt(ALU)); }
    a.add(plate(&patch(0.972, 1.0, -0.014, 1.017, 1), &[], 0.0254, 0.0012).pt(ALU));
    // feed lips with the two top rounds between them
    for s in [1.0f32, -1.0] { a.add(plate(&rnd(&[(0.0975, 0.0620, 0.0), (0.1450, 0.0620, 0.0), (0.1420, 0.0712, 0.0030), (0.0990, 0.0728, 0.0020)], 2), &[], 0.0016, 0.0004).warp(move |p| vec3(p.x + s * (0.0103 - 0.0036 * smoothstep(0.0660, 0.0728, p.y)), p.y, p.z)).pt(ALU)); }
    for (x, y) in [(0.0022, 0.0705), (-0.0040, 0.0655)] { a.add(turn(&[(0.0, 0.0), (0.0048, 0.0), (0.0048, 0.0360), (0.0032, 0.0395), (0.0032, 0.0445), (0.0, 0.0445)], 0.0, 9).fwd().go(x, y, 0.1000).pt(BRASS)); a.add(turn(&[(0.0, 0.0), (0.0028, 0.0), (0.0026, 0.0050), (0.0015, 0.0095), (0.0, 0.0118)], 0.0, 8).fwd().go(x, y, 0.1444).pt(BRASS)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Shortest distance from a point to a mesh, metres.
    fn gap(m: &MeshData, p: Vec3) -> f32 { m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let mut d = f32::MAX; for i in 0..=16 { for j in 0..=16 - i { d = d.min((a + (b - a) * (i as f32 / 16.0) + (c - a) * (j as f32 / 16.0)).distance(p)) } } d }).fold(f32::MAX, f32::min) }
    fn part(n: &str) -> MeshData { groups().into_iter().find(|p| p.0 == n).map(|p| p.1 .0).unwrap_or_default() }
    #[test]
    fn assault_rifle_points() {
        let body = part("body"); for (n, m, p) in [("left hand", "body", S.left_hand), ("sight", "body", S.sight), ("eject", "bolt", S.eject)] { let d = gap(&part(m), p) * 1000.0; println!("{n} {d:.1} mm"); assert!(d <= 5.0, "{n} {d} mm") }
        for p in PARTS { if let Some(h) = p.hand { let d = gap(&part(p.name), h) * 1000.0; println!("hand on {} {d:.1} mm", p.name); assert!(d <= 2.0, "hand on {} {d} mm", p.name) } } assert!(groups().iter().skip(1).map(|g| g.0).eq(PARTS.iter().map(|p| p.name)));
        let ring: Vec<Vec3> = body.verts.iter().map(|v| v.p()).filter(|p| (p.z - S.muzzle.z).abs() < 0.0008).collect(); let c = ring.iter().copied().sum::<Vec3>() / ring.len().max(1) as f32; assert!(ring.len() > 8 && (c - S.muzzle).truncate().length() < 0.0008, "muzzle {c}");
    }
    #[test]
    fn assault_rifle_travel() {
        let (bolt, mag, trig) = (part("bolt"), part("mag"), part("trigger"));
        // what sits inside the well leaves it without touching the walls, and is clear of the lip at the end
        for v in &mag.verts { let p = v.p(); if p.y > 0.0200 * K { assert!(p.x.abs() < 0.0130 * K && (0.0956 * K..0.1667 * K).contains(&-p.z), "magazine touches the well at {p}") } } let top = mag.bounds().1.y - PARTS[2].travel; println!("magazine top at the end {:.1} mm", top * 1000.0); assert!(top < 0.0035 * K);
        let (lo, hi) = bolt.bounds(); assert!(-hi.z <= PORT.0 * K + 0.0010 && (0.0020..0.0032).contains(&(PORT.1 * K + lo.z)), "bolt closes the port up to a dark gap"); assert!(-lo.z - BOLT_TRAVEL < PORT.0 * K + 0.0060, "bolt clears the port");
        // the blade goes back and stays inside the guard
        let t = PARTS[3]; let q = Quat::from_axis_angle(t.axis, t.travel); let tip = trig.verts.iter().map(|v| v.p()).fold(Vec3::Y, |a, b| if b.y < a.y { b } else { a }); let to = t.pivot + q * (tip - t.pivot); println!("trigger tip {:.1} mm back", (to.z - tip.z) * 1000.0); assert!(to.z > tip.z + 0.004 && -to.z > 0.0461 * K);
        let l = lods(); println!("lods {:?}", l.iter().map(|l| l.0.tris()).collect::<Vec<_>>()); assert!(l[0].0.tris() <= 15000 && (2500..=3500).contains(&l[1].0.tris()) && (800..=1300).contains(&l[2].0.tris())); let (a, b) = (l[0].0.bounds(), l[2].0.bounds()); assert!(a.0.distance(b.0) < 0.012 && a.1.distance(b.1) < 0.012, "far version keeps the size");
    }
}
