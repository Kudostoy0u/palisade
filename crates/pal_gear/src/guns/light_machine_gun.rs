//! Belt-fed light machine gun: long flat receiver under a feed cover that carries the rear sight, belt box hung below, carrying handle and perforated
//! heat shield over the barrel, gas cylinder underneath with a folded bipod, moulded fore-end, fixed stock.
//! Size, layout and working parts follow the gun type. Our own drawing: ribs of fore-end and grip, cover panel, latches, rivets, belt mouth and guide
//! cheeks, box ribs, catch and stake mark, grooves of the shoulder plate, collapsed bipod legs.
//! ESTIMATES, no source: every width (receiver, cover, fore-end, stock, grip), size of the belt box, run of the belt, length of the folded legs, handle travel.
use super::*;
/// Bore height; muzzle face; butt: 1.035 m behind the muzzle (published length). Heights and positions from a side photo, 0.79 mm a pixel.
const BORE: f32 = 0.1226; const MUZZLE: f32 = 0.6998; const BUTT: f32 = MUZZLE - 1.035;
/// Half widths, all ESTIMATES: receiver, rear part of the feed cover, its front part over the tray, fore-end, stock.
const HW: f32 = 0.0235; const CW: f32 = 0.0250; const TW: f32 = 0.0340; const FW: f32 = 0.0280; const SW: f32 = 0.0205;
/// Ejection port: forward, height, length, height.
const PORT: (f32, f32, f32, f32) = (0.1630, 0.0935, 0.0800, 0.0170);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, 0.0370, 0.2900), eject: g(HW, PORT.1, PORT.0), mag: g(-0.0280, 0.0050, 0.1570), sight: g(0.0, 0.1676, 0.0087) };
/// The cover opens upwards about its front end; the latch is at the rear.
pub const COVER_HINGE: Vec3 = g(0.0, 0.1400, 0.2130); pub const TRIGGER_PIN: Vec3 = g(0.0, 0.0500, 0.0640);
/// Step of the belt, one round, along the straight run from the box to the tray; backward travel of the cocking handle (ESTIMATE).
pub const STEP: f32 = 0.0105; pub const RUN: Vec3 = Vec3::new(0.3215, 0.9469, 0.0); pub const HANDLE_TRAVEL: f32 = 0.085;

/// Finishes of docs/ART_BIBLE.md section 7, by number: 1 dark steel, 2 grey steel (heat shield), 3 bare steel, 4 black polymer, 6 olive, 8 rubber, 9 brass; copper of the bullets as on the battle rifle.
const DARK: Pt = pt(Mat::GunMetal, 0x42464B, 0.20); const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.20); const POLY: Pt = pt(Mat::GunPolymer, 0x303235, 0.16); const GREY: Pt = pt(Mat::GunMetal, 0x54585C, 0.20); const GREEN: Pt = pt(Mat::GunPolymer, 0x5A5F3C, 0.16); const PAD: Pt = pt(Mat::Rubber, 0x282A2C, 0.10); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.16); const COPPER: Pt = pt(Mat::MetalBare, 0x9A5E3C, 0.10);

pub fn build() -> Built { finish(asm()) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Own LOD chain: the simplifier's error and the smallest part kept are tuned for this gun (see the test).
pub fn lods() -> Vec<(MeshData, f32)> {
    let m = build().0; let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let (d0, d1, d2) = ((r * 14.0).max(12.0), (r * 40.0).max(35.0), (r * 160.0).clamp(60.0, 1600.0));
    let (l1, l2) = (reduce(&m, LOD1.0, LOD1.1), reduce(&m, LOD2.0, LOD2.1)); vec![(m, d0), (l1, d1), (l2, d2)]
}
const LOD1: (f32, f32) = (0.0200, 0.0016); const LOD2: (f32, f32) = (0.0600, 0.0040);
/// What moves with a shot or a reload. The belt steps by one round and starts again; the cocking handle stays in front while the gun fires.
pub const PARTS: &[Part] = &[
    Part { name: "belt", motion: Motion::Slide, moves: Moves::Shot, pivot: g(BELT[4].0, BELT[4].1, 0.1300), axis: RUN, travel: STEP, hand: None },
    Part { name: "cover", motion: Motion::Turn, moves: Moves::Reload, pivot: COVER_HINGE, axis: Vec3::NEG_X, travel: 1.30, hand: Some(g(-CW, 0.1400, -0.0450)) },
    Part { name: "box", motion: Motion::Leave, moves: Moves::Reload, pivot: g(-0.0280, 0.0050, 0.1560), axis: Vec3::NEG_Y, travel: 0.200, hand: Some(g(-0.0880, 0.0000, 0.1700)) },
    Part { name: "handle", motion: Motion::Slide, moves: Moves::Reload, pivot: g(0.0, 0.1110, 0.1882), axis: Vec3::Z, travel: HANDLE_TRAVEL, hand: Some(g(HW + 0.0200, 0.1110, 0.1970)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: TRIGGER_PIN, axis: Vec3::NEG_X, travel: 0.22, hand: None },
];
/// Middles of the rounds (x, y) from the tray down into the box: two lie under the cover, the run bends over the lip and hangs into the box, the last is
/// hidden there. The step `RUN` follows the hanging part; under the cover nobody sees the difference.
const BELT: [(f32, f32); 10] = [(-0.0100, 0.1345), (-0.0204, 0.1343), (-0.0302, 0.1310), (-0.0376, 0.1236), (-0.0424, 0.1143), (-0.0461, 0.1045), (-0.0494, 0.0945), (-0.0524, 0.0845), (-0.0552, 0.0744), (-0.0578, 0.0642)];
/// Sorted by what moves, all in gun space at rest.
pub fn groups() -> [(&'static str, Asm); 6] {
    let part = |f: fn(&mut Asm)| { let mut a = Asm::default(); f(&mut a); a };
    [("body", part(|a| { barrel(a); gas(a); receiver(a); fore_end(a); lower(a); stock(a) })), ("belt", part(belt)), ("cover", part(cover)), ("box", part(ammo_box)), ("handle", part(handle)), ("trigger", part(blade))]
}
/// Right half of a cross-section, bottom to top, mirrored to a closed outline.
fn both(h: &[(f32, f32)]) -> Vec<Vec2> { h.iter().map(|p| vec2(p.0, p.1)).chain(h.iter().rev().map(|p| vec2(-p.0, p.1))).collect() }
/// Anticlockwise outline moved inwards by `b`, point for point.
fn shrink(p: &[Vec2], b: f32) -> Vec<Vec2> { let n = p.len(); (0..n).map(|i| { let (u, w) = ((p[i] - p[(i + n - 1) % n]).normalize_or_zero().perp(), (p[(i + 1) % n] - p[i]).normalize_or_zero().perp()); p[i] + (u + w) / (1.0 + u.dot(w)).max(0.5) * b }).collect() }
/// Side outline (anticlockwise) with softly rounded edges: (half width, inset) from the middle outwards. `hub` sees the whole outline.
fn pillow(o: &[Vec2], hub: Vec2, st: &[(f32, f32)]) -> MeshData {
    let l = st[st.len() - 1]; let r = |x: f32, i: f32| shrink(o, i).iter().map(|p| g(x, p.y, p.x)).collect::<Vec<Vec3>>(); let end = |x: f32| vec![g(x, hub.y, hub.x); o.len()];
    let mut v = vec![end(0.006 - l.0)]; v.extend(st.iter().rev().map(|s| r(-s.0, s.1))); v.extend(st.iter().map(|s| r(s.0, s.1))); v.push(end(l.0 - 0.006)); skin(&v, 50.0).with(plate(&shrink(o, l.1), &[], l.0 * 2.0, 0.0))
}
/// Barrel with flash hider and front sight, heat shield with two rows of holes, carrying handle.
fn barrel(a: &mut Asm) {
    a.add(turn(&[(0.0, 0.0), (0.0110, 0.0), (0.0110, 0.0860), (0.0082, 0.1000), (0.0073, 0.2300), (0.0088, 0.2480), (0.0088, 0.2560), (0.0, 0.2560)], 0.0008, 16).fwd().go(0.0, BORE, 0.4000).pt(DARK));
    a.add(turn(&[(0.0, 0.0), (0.0098, 0.0), (0.0098, 0.0440), (0.0062, 0.0440), (0.0062, 0.0200), (0.0, 0.0200)], 0.0010, 16).fwd().go(0.0, BORE, MUZZLE - 0.0440).pt(DARK)); a.add(rod(0.0062, 0.0010, 0.0, 14).fwd().go(0.0, BORE, MUZZLE - 0.0240).pt(PAD)); // its six slots are painted (bake/light_machine_gun.rs)
    // heat shield: folded sheet with seven real holes in each slope over a dark core 5 mm below. The slopes have no back face: two faces 1.6 mm apart
    // fall together in the simplified meshes and flicker
    let (f0, f1) = (0.2396, 0.4191); let fc = (f0 + f1) * 0.5; a.add(block(0.0060, 0.0145, f1 - f0, 0.0004).go(0.0179, 0.1295, fc).both().pt(GREY)); a.add(block(0.0196, 0.0060, f1 - f0, 0.0004).go(0.0, 0.1457, fc).pt(GREY));
    let holes: Vec<Vec<Vec2>> = (0..7).map(|i| ngon(0.0, 0.2640 + 0.0220 * i as f32, 0.0047, 8, 0.5)).collect(); a.add(top_only(deck(&pts(&[(-0.0082, f0), (0.0082, f0), (0.0082, f1), (-0.0082, f1)]), &holes, 0.0016, 0.0)).rz(-0.835).go(0.0150, 0.1420, 0.0).both().pt(GREY)); a.add(slab(&both(&[(0.0155, 0.1230), (0.0155, 0.1350), (0.0080, 0.1425)]), &[], f1 - f0 - 0.0020, 0.0).go(0.0, 0.0, fc).pt(PAD));
    for f in [f0 + 0.0040, f1 - 0.0040] { a.add(slab(&both(&[(0.0190, 0.1230), (0.0194, 0.1358), (0.0094, 0.1466)]), &[], 0.0030, 0.0).go(0.0, 0.0, f).pt(GREY)); }
    // gas block with front sight: post inside a ring on a waisted stem
    a.add(plate(&rnd(&[(0.4830, 0.0830, 0.002), (0.5080, 0.0830, 0.002), (0.5080, 0.1340, 0.003), (0.4830, 0.1360, 0.003)], 2), &[], 0.0240, 0.0030).pt(DARK)); a.add(plate(&rnd(&[(0.4840, 0.1330, 0.0), (0.5050, 0.1330, 0.0), (0.5010, 0.1480, 0.006), (0.5010, 0.1590, 0.003), (0.4860, 0.1590, 0.003), (0.4880, 0.1480, 0.006)], 3), &[], 0.0100, 0.0016).pt(DARK));
    a.add(slab(&ngon(0.0, 0.1690, 0.0112, 16, 0.5), &[ngon(0.0, 0.1690, 0.0084, 16, 0.5)], 0.0110, 0.0008).go(0.0, 0.0, 0.4935).pt(DARK)); a.add(rod(0.0012, 0.0100, 0.0, 8).go(0.0, 0.1580, 0.4935).pt(DARK));
    // carrying handle: collar on the barrel, bent wire, thick ribbed grip
    a.add(rod(0.0085, 0.0330, 0.0014, 16).fwd().go(0.0, 0.1518, 0.2270).pt(DARK)); a.add(cable(&[g(0.0, 0.1518, 0.2580), g(0.0, 0.1518, 0.2980), g(0.0, 0.1550, 0.3120), g(0.0, 0.1680, 0.3220), g(0.0, 0.1900, 0.3240), g(0.0, 0.1990, 0.3160)], 0.0036, 8).pt(DARK));
    a.add(turn(&[(0.0, 0.0), (0.0096, 0.0), (0.0114, 0.0080), (0.0096, 0.0200), (0.0114, 0.0320), (0.0096, 0.0450), (0.0114, 0.0570), (0.0096, 0.0700), (0.0114, 0.0820), (0.0100, 0.1020), (0.0, 0.1020)], 0.0020, 12).fwd().rx(-0.248).go(0.0, 0.2214, 0.2222).pt(POLY));
}
/// Gas cylinder, collar and regulator under the barrel, tripod bush, bipod folded forwards.
fn gas(a: &mut Asm) {
    a.add(rod(0.0108, 0.0800, 0.0010, 14).fwd().go(0.0, 0.0901, 0.4450).pt(DARK)); a.add(rod(0.0160, 0.0190, 0.0016, 16).fwd().go(0.0, 0.0901, 0.4600).pt(DARK)); a.add(rod(0.0145, 0.0120, 0.0016, 14).fwd().go(0.0, 0.0901, 0.5190).pt(DARK));
    a.add(rod(0.0140, 0.0600, 0.0014, 14).right().go(-0.0300, 0.0672, 0.3874).pt(DARK)); a.add(rod(0.0085, 0.0606, 0.0, 14).right().go(-0.0303, 0.0672, 0.3874).pt(PAD));
    // bipod folded forwards, parallel to the barrel and tight under the gas cylinder: yoke, sleeves, thinner lower legs, skids in line with them
    a.add(block(0.0300, 0.0200, 0.0220, 0.0030).go(0.0, 0.0760, 0.4580).pt(DARK)); a.add(rod(0.0052, 0.0480, 0.0010, 12).right().go(-0.0240, 0.0735, 0.4580).pt(DARK));
    for s in [-1.0f32, 1.0] { a.add(plate(&rrect(0.5160, 0.0735, 0.1300, 0.0100, 0.0040, 2), &[], 0.0090, 0.0018).go(s * 0.0175, 0.0, 0.0).pt(DARK)); a.add(plate(&rrect(0.6040, 0.0735, 0.0600, 0.0066, 0.0, 1), &[], 0.0060, 0.0012).go(s * 0.0175, 0.0, 0.0).pt(DARK)); a.add(plate(&rnd(&[(0.6240, 0.0700, 0.002), (0.6460, 0.0685, 0.002), (0.6520, 0.0735, 0.003), (0.6460, 0.0785, 0.002), (0.6240, 0.0770, 0.002)], 2), &[], 0.0120, 0.0014).go(s * 0.0175, 0.0, 0.0).pt(DARK)); a.add(rod(0.0024, 0.0100, 0.0004, 8).right().go(s * 0.0175 - 0.0050, 0.0735, 0.5700).pt(DARK)); a.add(plate(&rrect(0.5180, 0.0735, 0.0760, 0.0026, 0.0, 1), &[], 0.0094, 0.0).go(s * 0.0175, 0.0, 0.0).pt(PAD)); }
}
/// Flat receiver with a real ejection port low on the right, feed tray on top, trunnion in front, slanted rear plate.
fn receiver(a: &mut Asm) {
    let o = rnd(&[(-0.0750, 0.0660, 0.002), (0.2300, 0.0720, 0.002), (0.2300, 0.1290, 0.002), (-0.0920, 0.1290, 0.002)], 2); let p = |g: f32, r: f32| rrect(PORT.0, PORT.1, PORT.2 + g, PORT.3 + g, r, 3);
    let core = rnd(&[(-0.0746, 0.0664, 0.002), (0.2296, 0.0724, 0.002), (0.2296, 0.1286, 0.002), (-0.0916, 0.1286, 0.002)], 2); a.add(plate(&core, &[], HW * 2.0 - 0.0085, 0.0014).go(-0.00425, 0.0, 0.0).pt(DARK)); a.add(plate(&o, &[p(0.0, 0.006)], 0.0160, 0.0014).go(HW - 0.0080, 0.0, 0.0).pt(DARK)); a.add(plate(&p(0.004, 0.0), &[], 0.0010, 0.0).go(HW - 0.0083, 0.0, 0.0).pt(PAD));
    a.add(plate(&rrect(PORT.0 - 0.0020, PORT.1, PORT.2 - 0.0060, PORT.3 - 0.0040, 0.0020, 2), &[], 0.0040, 0.0010).go(HW - 0.0062, 0.0, 0.0).pt(DARK)); a.add(plate(&rrect(PORT.0 - 0.0140, PORT.1 + 0.0030, 0.0300, 0.0030, 0.0, 1), &[], 0.0006, 0.0).go(HW - 0.0041, 0.0, 0.0).pt(BARE));
    // guide rail of the cocking handle, rear plate that holds the stock, tray, trunnion
    a.add(plate(&rrect(0.0720, 0.1130, 0.2960, 0.0140, 0.0020, 2), &[], HW * 2.0 + 0.0050, 0.0016).pt(DARK)); a.add(plate(&rnd(&[(-0.0765, 0.0530, 0.004), (-0.0480, 0.0530, 0.004), (-0.0560, 0.1000, 0.010), (-0.0580, 0.1440, 0.004), (-0.0900, 0.1440, 0.006), (-0.0990, 0.1340, 0.004)], 2), &[], HW * 2.0 + 0.0060, 0.0020).pt(DARK));
    a.add(deck(&rnd(&[(-0.0060, 0.1120, 0.0), (TW, 0.1120, 0.004), (TW, 0.2120, 0.004), (-0.0060, 0.2120, 0.0)], 2), &[], 0.0080, 0.0012).go(0.0, 0.1256, 0.0).pt(DARK));
    // belt mouth: two cheeks that guide the rounds, dark behind them, a lip under the lowest round
    let cheek = rnd(&[(-0.0060, 0.1160, 0.0), (-0.0380, 0.1160, 0.003), (-0.0460, 0.1240, 0.003), (-0.0345, 0.1398, 0.001), (-0.0060, 0.1398, 0.0)], 2); for f in [0.1215, 0.1960] { a.add(slab(&cheek, &[], 0.0065, 0.0010).go(0.0, 0.0, f).pt(DARK)); }
    a.add(plate(&rrect(0.1588, 0.1220, 0.0690, 0.0200, 0.0, 1), &[], 0.0010, 0.0).go(-HW - 0.0026, 0.0, 0.0).pt(PAD)); a.add(block(0.0060, 0.0110, 0.0690, 0.0).go(-0.0070, 0.1345, 0.1588).pt(PAD)); a.add(plate(&rrect(0.1588, 0.1105, 0.0815, 0.0050, 0.0015, 1), &[], 0.0060, 0.0010).go(-HW - 0.0030, 0.0, 0.0).pt(DARK));
    a.add(plate(&rnd(&[(0.1720, 0.0900, 0.0), (0.1960, 0.0900, 0.001), (0.1960, 0.0940, 0.001), (0.1920, 0.0952, 0.0), (0.1720, 0.0952, 0.001)], 1), &[], 0.0010, 0.0003).go(HW - 0.0039, 0.0, 0.0).pt(DARK)); a.add(plate(&rrect(0.0600, 0.1130, 0.2600, 0.0030, 0.0, 1), &[], HW * 2.0 + 0.0054, 0.0).pt(PAD));
    for (y, f) in [(0.0800, -0.0500), (0.0800, -0.0360), (0.0860, 0.0900), (0.1200, 0.2220)] { a.add(rivet(0.0032, 0.0016).go(HW - 0.0002, y, f).both().pt(DARK)); } a.add(screws(HW + 0.0030, 0.0036, &[(0.0640, -0.0640), (0.1300, -0.0780)]).pt(DARK));
    a.add(plate(&rnd(&[(0.2200, 0.0760, 0.0), (0.4531, 0.0660, 0.004), (0.4531, 0.1230, 0.004), (0.4300, 0.1340, 0.004), (0.2200, 0.1300, 0.0)], 2), &[], 0.0380, 0.0030).pt(DARK));
}
/// Feed cover with the rear sight; the front part is open to the left for the belt.
fn cover(a: &mut Asm) {
    a.add(plate(&rnd(&[(-0.0700, 0.1292, 0.0), (0.1180, 0.1292, 0.0), (0.1180, 0.1500, 0.0), (-0.0600, 0.1500, 0.006), (-0.0700, 0.1430, 0.004)], 3), &[], CW * 2.0, 0.0034).pt(DARK)); a.add(plate(&rnd(&[(0.1120, 0.1400, 0.001), (0.2150, 0.1400, 0.002), (0.2150, 0.1470, 0.004), (0.2080, 0.1530, 0.004), (0.1120, 0.1530, 0.003)], 3), &[], TW * 2.0, 0.0030).pt(DARK));
    a.add(plate(&rrect(0.1620, 0.1375, 0.1000, 0.0150, 0.0010, 1), &[], 0.0050, 0.0008).go(TW - 0.0060, 0.0, 0.0).pt(DARK)); a.add(rod(0.0050, 0.0640, 0.0010, 14).right().go(-0.0320, 0.1400, 0.2130).pt(DARK));
    a.add(plate(&rnd(&[(-0.0480, 0.1320, 0.001), (0.0980, 0.1320, 0.001), (0.0980, 0.1400, 0.003), (0.0560, 0.1440, 0.004), (0.0060, 0.1440, 0.004), (-0.0480, 0.1370, 0.003)], 2), &[], CW * 2.0 + 0.0018, 0.0008).pt(DARK)); a.add(plate(&slot(-0.0590, 0.1400, 0.0130, 0.0070, 0.0030, 0.0015), &[], CW * 2.0 + 0.0060, 0.0014).pt(DARK)); for i in 0..3 { a.add(plate(&slot(-0.0620 + 0.0030 * i as f32, 0.1400, 0.0010, 0.0050, 0.0020, 0.0), &[], CW * 2.0 + 0.0070, 0.0).pt(DARK)); }
    for f in [-0.0300, 0.0300, 0.0850] { a.add(rivet(0.0028, 0.0014).go(CW + 0.0006, 0.1375, f).both().pt(DARK)); } for x in [-0.0190, 0.0190] { a.add(deck(&rrect(x, 0.1620, 0.0050, 0.0760, 0.0016, 1), &[], 0.0030, 0.0008).go(0.0, 0.1534, 0.0).pt(DARK)); } a.add(deck(&rrect(0.0, 0.1620, 0.0200, 0.0560, 0.0030, 2), &[], 0.0010, 0.0).go(0.0, 0.1529, 0.0).pt(PAD));
    // rear sight: two ears round an aperture plate
    let (y, f) = (S.sight.y, -S.sight.z); a.add(block(0.0360, 0.0070, 0.0620, 0.0016).go(0.0, 0.1530, 0.0080).pt(DARK)); a.add(plate(&rnd(&[(-0.0240, 0.1500, 0.0), (0.0400, 0.1500, 0.0), (0.0400, 0.1660, 0.004), (0.0170, 0.1815, 0.010), (-0.0080, 0.1815, 0.012), (-0.0240, 0.1700, 0.010)], 3), &[ngon(f, y, 0.0090, 14, 0.5)], 0.0040, 0.0010).go(0.0150, 0.0, 0.0).both().pt(DARK));
    a.add(slab(&rnd(&[(-0.0100, 0.1540, 0.0), (0.0100, 0.1540, 0.0), (0.0100, y + 0.0080, 0.007), (-0.0100, y + 0.0080, 0.007)], 4), &[ngon(0.0, y, 0.0040, 14, 0.5)], 0.0050, 0.0008).go(0.0, 0.0, f).pt(DARK));
}
/// Without the faces that look down.
fn top_only(mut m: MeshData) -> MeshData { let v = std::mem::take(&mut m.idx); m.idx = v.chunks(3).filter(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (b - a).cross(c - a).normalize_or_zero().y > -0.5 }).flatten().copied().collect(); m.compact() }
/// Domed rivet that stands out to the right.
fn rivet(r: f32, h: f32) -> MeshData { turn(&[(0.0, 0.0), (r, 0.0), (r * 0.62, h), (0.0, h)], 0.0, 7).right() }
/// Rounds along `BELT`, each in a dark link loop; a strap on the outside ties it to the next one.
fn belt(a: &mut Asm) {
    for (i, (x, y)) in BELT.into_iter().enumerate() { 
        // each round sits a little askew: turned about its middle, more so the further it hangs down
        let k = i as f32; let tilt = Quat::from_rotation_y(0.006 * k + if i % 2 == 0 { 0.022 } else { -0.022 }) * Quat::from_rotation_x(if i % 3 == 0 { 0.012 } else { -0.006 }); let put = |m: MeshData, f: f32| m.go(0.0, 0.0, f - 0.0250).rot(tilt).go(x, y, 0.1550);
        a.add(put(turn(&[(0.0, 0.0), (0.0048, 0.0), (0.0048, 0.0350), (0.0031, 0.0390), (0.0031, 0.0446)], 0.0, 8).fwd(), 0.0).pt(BRASS)); a.add(put(turn(&[(0.0031, 0.0440), (0.0028, 0.0446), (0.0022, 0.0510), (0.0006, 0.0572), (0.0, 0.0572)], 0.0, 7).fwd(), 0.0).pt(COPPER));
        a.add(put(turn(&[(0.0, 0.0), (0.0056, 0.0), (0.0056, 0.0050), (0.0, 0.0050)], 0.0, 8).fwd(), 0.0090).pt(PAD));
        if let Some(&(u, v)) = BELT.get(i + 1) { let d = vec2(u - x, v - y).normalize_or_zero(); let m = (vec2(x, y) + vec2(u, v)) * 0.5 + vec2(d.y, -d.x) * 0.0036; a.add(block(0.0080, 0.0024, 0.0080, 0.0).rz(d.y.atan2(d.x)).go(m.x, m.y, 0.1300 + 0.0245).pt(PAD)); } }
}
/// Belt box under the receiver, set to the left like the real one: lid with a seam and a catch either side, collar with an opening for the belt.
fn ammo_box(a: &mut Asm) {
    let o = rnd(&[(0.1060, -0.0560, 0.010), (0.2060, -0.0560, 0.010), (0.2060, 0.0600, 0.004), (0.1060, 0.0600, 0.004)], 3); a.add(plate(&o, &[], 0.1200, 0.0036).go(-0.0280, 0.0, 0.0).pt(GREEN)); a.add(plate(&rrect(0.1560, 0.0580, 0.1060, 0.0120, 0.0030, 2), &[], 0.1240, 0.0022).go(-0.0280, 0.0, 0.0).pt(GREEN)); a.add(plate(&rrect(0.1560, 0.0506, 0.1006, 0.0016, 0.0, 1), &[], 0.1206, 0.0).go(-0.0280, 0.0, 0.0).pt(PAD));
    a.add(block(0.0300, 0.0120, 0.0800, 0.0020).go(0.0, 0.0680, 0.1560).pt(DARK)); a.add(deck(&rrect(-0.0600, 0.1588, 0.0300, 0.0780, 0.0040, 1), &[rrect(-0.0600, 0.1588, 0.0200, 0.0660, 0.0020, 1)], 0.0080, 0.0014).go(0.0, 0.0670, 0.0).pt(GREEN)); a.add(block(0.0210, 0.0010, 0.0670, 0.0).go(-0.0600, 0.0646, 0.1588).pt(PAD));
    for f in [0.1180, 0.1940] { a.add(plate(&rrect(f, -0.0040, 0.0060, 0.0880, 0.0, 1), &[], 0.1240, 0.0016).go(-0.0280, 0.0, 0.0).pt(GREEN)); }
    a.add(plate(&rrect(0.1560, 0.0510, 0.0180, 0.0200, 0.0025, 2), &[], 0.1290, 0.0014).go(-0.0280, 0.0, 0.0).pt(DARK)); a.add(plate(&rrect(0.1560, 0.0450, 0.0130, 0.0040, 0.0, 1), &[], 0.1320, 0.0010).go(-0.0280, 0.0, 0.0).pt(DARK)); for x in [0.0316, -0.0876] { stakes(a, x, -0.0050, 0.1560, 0.0220, PAD); }
}
/// Cocking handle in its guide on the right: carrier and hollow finger tube.
fn handle(a: &mut Asm) { a.add(plate(&rrect(0.1700, 0.1130, 0.0560, 0.0100, 0.0030, 3), &[], 0.0060, 0.0014).go(HW + 0.0040, 0.0, 0.0).pt(DARK)); a.add(turn(&[(0.0, 0.0), (0.0088, 0.0), (0.0088, 0.0250), (0.0052, 0.0250), (0.0052, 0.0080), (0.0, 0.0080)], 0.0012, 14).right().go(HW + 0.0040, 0.1110, 0.1882).pt(DARK)); a.add(rod(0.0052, 0.0010, 0.0, 12).right().go(HW + 0.0118, 0.1110, 0.1882).pt(PAD)); }
/// Moulded fore-end with soft edges: raised ribs that leave grip slots between them, a parting line under the belly, two cross screws.
fn fore_end(a: &mut Asm) {
    let o = rnd(&[(0.2140, 0.0370, 0.0120), (0.3640, 0.0370, 0.0120), (0.3640, 0.0620, 0.014), (0.3780, 0.0850, 0.010), (0.4170, 0.0880, 0.0095), (0.4170, 0.1220, 0.0095), (0.2120, 0.1220, 0.0095)], 3); a.add(pillow(&o, vec2(0.3000, 0.1050), &[(FW - 0.0090, 0.0), (FW - 0.0038, 0.0016), (FW - 0.0010, 0.0046), (FW, 0.0088)]).pt(POLY));
    for (y, f1) in [(0.1060, 0.4050), (0.0935, 0.3660), (0.0810, 0.3610), (0.0685, 0.3530), (0.0560, 0.3520)] { a.add(plate(&rrect((0.2230 + f1) * 0.5, y, f1 - 0.2230, 0.0085, 0.0030, 2), &[], FW * 2.0 + 0.0036, 0.0015).pt(POLY)); }
    a.add(block(0.0012, 0.0010, 0.1380, 0.0).go(0.0, 0.0369, 0.2890).pt(PAD)); a.add(screws(FW + 0.0002, 0.0034, &[(0.1140, 0.2280), (0.0980, 0.4000)]).pt(DARK));
}
/// Trigger housing, thin guard, raked grip, mounting lug.
fn lower(a: &mut Asm) {
    a.add(plate(&rnd(&[(-0.0560, 0.0451, 0.003), (0.0860, 0.0451, 0.002), (0.0860, 0.0760, 0.0), (-0.0700, 0.0760, 0.0)], 2), &[], 0.0360, 0.0020).pt(DARK)); a.add(plate(&rnd(&[(0.0820, 0.0440, 0.003), (0.1067, 0.0440, 0.003), (0.1067, 0.0780, 0.002), (0.0820, 0.0780, 0.0)], 2), &[ngon(0.0949, 0.0563, 0.0066, 16, 0.5)], 0.0400, 0.0016).pt(DARK));
    a.add(plate(&rnd(&[(0.0400, 0.0480, 0.0), (0.0400, 0.0110, 0.006), (0.0960, 0.0110, 0.008), (0.0990, 0.0480, 0.0), (0.0955, 0.0480, 0.0), (0.0930, 0.0142, 0.005), (0.0434, 0.0142, 0.003), (0.0434, 0.0480, 0.0)], 3), &[], 0.0150, 0.0009).pt(DARK));
    let r = |y: f32, f: f32, b: f32, w: f32| ring(g(0.0, y, (f + b) * 0.5), Vec3::X * w, Vec3::NEG_Z * ((f - b) * 0.5), 3.0, 18); a.add(skin(&[r(0.0480, 0.0440, -0.0140, 0.0148), r(0.0300, 0.0420, -0.0105, 0.0148), r(0.0100, 0.0350, -0.0140, 0.0152), r(-0.0200, 0.0255, -0.0290, 0.0156), r(-0.0460, 0.0195, -0.0450, 0.0160), r(-0.0560, 0.0200, -0.0490, 0.0166), r(-0.0620, 0.0165, -0.0460, 0.0150)], 40.0).pt(POLY));
    for i in 0..8 { let y = 0.0120 - 0.0076 * i as f32; let t = (0.0120 - y) / 0.0580; a.add(plate(&slot(lerp(0.0105, -0.0125, t), y, 0.0360, 0.0042, 0.0014, 0.0), &[], lerp(0.0318, 0.0334, t), 0.0009).pt(POLY)); } a.add(rod(0.0044, 0.0376, 0.0, 10).right().go(-0.0188, 0.0570, -0.0020).pt(DARK)); a.add(rod(0.0026, 0.0376, 0.0, 8).right().go(-0.0188, 0.0560, 0.0500).pt(DARK));
}
/// Fixed moulded stock with soft edges: neck, deep butt with a hooked underside; steel shoulder plate with grooves and two screws.
fn stock(a: &mut Asm) {
    let o = rnd(&[(BUTT + 0.0010, -0.0070, 0.0), (-0.2130, 0.0010, 0.016), (-0.2040, 0.0170, 0.016), (-0.2110, 0.0400, 0.016), (-0.1518, 0.0546, 0.040), (-0.0600, 0.0560, 0.0), (-0.0780, 0.1390, 0.0), (-0.1040, 0.1360, 0.030), (-0.1676, 0.1010, 0.040), (-0.2160, 0.0940, 0.030), (-0.2500, 0.1190, 0.030), (BUTT + 0.0010, 0.1240, 0.0)], 4); a.add(pillow(&o, vec2(-0.2220, 0.0660), &[(SW - 0.0095, 0.0), (SW - 0.0045, 0.0016), (SW - 0.0014, 0.0050), (SW, 0.0100)]).pt(POLY));
    a.add(plate(&rnd(&[(BUTT, -0.0090, 0.004), (BUTT + 0.0110, -0.0090, 0.003), (BUTT + 0.0110, 0.1265, 0.003), (BUTT, 0.1265, 0.004)], 2), &[], SW * 2.0 + 0.0016, 0.0024).pt(DARK));
    for i in 0..7 { a.add(block(0.0300, 0.0032, 0.0010, 0.0).go(0.0, 0.0150 + 0.0148 * i as f32, BUTT + 0.0002).pt(PAD)); } for y in [0.0010, 0.1180] { a.add(screw(0.0032).rx(1.5708).go(0.0, y, BUTT + 0.0004).pt(DARK)); }
}
fn blade(a: &mut Asm) { a.add(plate(&rnd(&[(0.0560, 0.0500, 0.0), (0.0570, 0.0320, 0.012), (0.0715, 0.0155, 0.001), (0.0750, 0.0170, 0.001), (0.0640, 0.0330, 0.012), (0.0700, 0.0500, 0.0)], 5), &[], 0.0080, 0.0014).pt(DARK)); }
#[cfg(test)]
mod tests {
    use super::*;
    /// `cargo test --release -p pal_gear --lib light_machine_gun -- --include-ignored`: right side, black slot-size silhouette, three-quarter views.
    #[test]
    #[ignore = "writes shots/pal_gear/light_machine_gun_detail.png"]
    fn light_machine_gun_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("tris {} size {:?} mm", m.tris(), (hi - lo) * 1000.0);
        for (n, g) in groups() { let (a, b) = g.0.bounds(); println!("group {n} {} width {:.1} mm", g.0.tris(), (b.x - a.x) * 1000.0) }
        // the preview adds a fixed sky reflection to every metal; the coated steels are matte, so show their paint without it
        let matte = |m: MeshData| m.map(|v| if v.mat == Mat::GunMetal as u8 { v.mat = Mat::GunPolymer as u8 }); let m = matte(m);
        let view = |m: &MeshData, dir: Vec3, k: f32, size: (u32, u32)| render(std::slice::from_ref(m), &Shot { eye: c + dir.normalize() * k, target: c, fov_deg: 14.0, size, ground: false, transparent: false });
        let mut o = Image::new(1600, 1300); for p in o.px.iter_mut() { *p = [255; 4] }
        o.blit(&view(&m, Vec3::X, 2.75, (1200, 700)), 0, 0); o.blit(&view(&m, vec3(-0.90, 0.40, -0.60), 3.05, (800, 600)), 0, 700); o.blit(&view(&m, vec3(0.75, 0.30, -0.80), 3.05, (800, 600)), 800, 700);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 5.3, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true });
        for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
            for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 30) * 1600 + 1240 + x * 5 + k) as usize] = px } } o.px[((y + 400) * 1600 + 1360 + x) as usize] = px } }
        o.save_png("../../shots/pal_gear/light_machine_gun_detail.png").expect("saved");
        let mut o = Image::new(1600, 1800); for (i, (d, t)) in [(vec3(1.0, 0.25, 0.10), g(0.0, 0.08, 0.12)), (vec3(-1.0, 0.30, -0.20), g(0.0, 0.08, 0.14)), (vec3(-0.9, 0.9, 0.5), g(0.0, 0.10, 0.12)), (vec3(0.8, 0.35, -0.9), g(0.0, 0.10, 0.42)), (vec3(0.65, 0.30, 1.0), g(0.0, 0.07, -0.24)), (vec3(-1.0, 0.05, -0.25), g(-0.03, 0.10, 0.16))].into_iter().enumerate() { let v = render(std::slice::from_ref(&m), &Shot { eye: t + d.normalize() * 1.8, target: t, fov_deg: 13.0, size: (800, 600), ground: false, transparent: false }); o.blit(&v, i as u32 % 2 * 800, i as u32 / 2 * 600); }
        o.save_png("../../shots/pal_gear/light_machine_gun_close.png").expect("saved");
        // simplified meshes: whole gun (own chain) on top, the split body (tk::part_lods) below
        let body = part_lods(&groups()[0].1.0); let mut o = Image::new(1600, 1200); for (r, c) in [lods(), body].into_iter().enumerate() { for (i, l) in c.into_iter().skip(1).enumerate() { println!("row {r} lod {} {}", i + 1, l.0.tris()); let t = g(0.0, 0.10, 0.30); o.blit(&render(&[matte(l.0)], &Shot { eye: t + vec3(0.75, 0.45, -0.80).normalize() * 2.2, target: t, fov_deg: 14.0, size: (800, 600), ground: false, transparent: false }), i as u32 * 800, r as u32 * 600); } }
        o.save_png("../../shots/pal_gear/light_machine_gun_lods.png").expect("saved");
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
        let near = |q: Vec3| p.iter().filter(|t| t.iter().any(|v| v.distance(q) < 0.14)).flat_map(|t| { let k = ((t[0].distance(t[1]).max(t[1].distance(t[2])).max(t[2].distance(t[0])) / 0.0015).ceil() as usize).clamp(1, 90); let t = *t; (0..=k).flat_map(move |i| (0..=k - i).map(move |j| (t[0] * i as f32 + t[1] * j as f32 + t[2] * (k - i - j) as f32) / k as f32)) }).map(|v| v.distance(q)).fold(f32::MAX, f32::min);
        for (n, q) in [("left_hand", S.left_hand), ("eject", S.eject), ("sight", S.sight)] { let d = near(q); println!("socket {n} {:.1} mm", d * 1000.0); assert!(d < 0.005, "{n} {d}") }
        assert!((m.bounds().0.z - S.muzzle.z).abs() < 0.001);
    }
}
