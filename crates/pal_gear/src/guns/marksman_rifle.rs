//! Marksman rifle: long walnut stock with a half pistol grip, wooden handguard over the barrel, straight 20-round box magazine, operating rod with its handle on the
//! right, open bolt between two rails, gas cylinder with its plug under the barrel, long slotted flash hider, scope on a side mount above the sights.
//! Real size (published): 1,118 mm overall. Side outlines are in photo pixels (forward to the right, down positive), 0.662 mm each, read off a level right side view
//! (7,888 x 1,732, public domain); scope, rail and mount off a second right side view, laid over the first by shared points. File names are in the report.
//! Estimates, no view from above found: stock 44 mm at the butt, 54 beside the receiver, 47 at the fore-end; receiver 40, magazine 26, sight knobs, how far the rod handle stands out.
use super::bullpup_rifle::poly;
use super::*;
use pal_core::mesh::sdf_mesh;
use std::f32::consts::{FRAC_PI_2, TAU};

const K: f32 = 0.000662;
/// Photo column to forward, photo row to height, both from the palm round the wrist.
const fn at(x: f32) -> f32 { (x - 455.0) * K }
const fn up(y: f32) -> f32 { (180.0 - y) * K }
const BORE: f32 = up(108.0); const MUZZLE: f32 = at(1747.0); /// Middle of the scope, 2.4 mm higher than in the photo: it clears the rear sight by 4 mm.
const SCOPE: f32 = up(30.0);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, up(169.5), 0.3000), eject: g(0.0135, up(95.0), at(700.0)), mag: g(0.0, up(186.0), at(715.0)), sight: g(0.0, SCOPE, at(514.0)) };

// docs/ART_BIBLE.md 7: finish 1 dark steel, 4 black polymer, 7 walnut
const PARK: Pt = pt(Mat::MetalPainted, 0x42464B, 0.14); const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.08); const WALNUT: Pt = pt(Mat::WoodPainted, 0x70452B, 0.10); const TROUGH: Pt = pt(Mat::WoodPainted, 0x4A2E1D, 0.0);
const GLASS: Pt = pt(Mat::Plastic, 0x1A262E, 0.0); const BARE: Pt = pt(Mat::MetalPainted, 0x7C7F82, 0.10); const HOLE: Pt = pt(Mat::GunPolymer, 0x0C0D0E, 0.0); const CLAMP: Pt = pt(Mat::GunPolymer, 0x42464B, 0.0);

type Out = &'static [(f32, f32, f32)];
const STOCK: Out = &[(80.0, 151.0, 6.0), (100.0, 150.0, 0.0), (340.0, 146.0, 0.0), (376.0, 146.0, 20.0), (396.0, 156.0, 16.0), (420.0, 158.0, 24.0), (468.0, 133.0, 20.0), (497.0, 120.0, 12.0), (800.0, 119.5, 2.0), (808.0, 114.0, 2.0), (1294.0, 115.0, 0.0), (1294.0, 164.0, 4.0), (1140.0, 167.0, 0.0), (980.0, 168.0, 0.0), (860.0, 170.0, 60.0), (790.0, 179.0, 40.0), (690.0, 192.0, 30.0), (500.0, 194.0, 40.0), (460.0, 208.0, 30.0), (434.0, 230.0, 24.0), (420.0, 261.0, 4.0), (372.0, 258.0, 30.0), (338.0, 252.0, 40.0), (290.0, 267.0, 40.0), (90.0, 335.0, 5.0), (76.0, 322.0, 14.0), (66.0, 270.0, 60.0), (61.0, 210.0, 40.0), (63.0, 166.0, 16.0)];
/// Rear face of the butt plate by photo row: (row, column).
const REAR: [(f32, f32); 11] = [(149.0, 76.0), (152.0, 71.5), (158.0, 67.0), (168.0, 63.8), (186.0, 61.8), (212.0, 61.0), (270.0, 66.0), (314.0, 73.8), (326.0, 78.5), (334.0, 85.0), (340.0, 92.0)];
const RECEIVER: Out = &[(502.0, 124.0, 1.0), (507.0, 98.0, 4.0), (548.0, 96.0, 3.0), (558.0, 90.0, 3.0), (600.0, 90.0, 3.0), (606.0, 99.0, 3.0), (806.0, 99.0, 1.0), (806.0, 124.0, 1.0)];
const RING: Out = &[(762.0, 110.0, 0.0), (764.0, 86.0, 6.0), (774.0, 80.0, 6.0), (803.0, 80.0, 2.0), (806.0, 127.0, 1.0), (744.0, 126.0, 4.0), (736.0, 118.0, 2.0)];
const ROD: Out = &[(727.0, 116.0, 2.0), (727.0, 99.0, 2.0), (752.0, 97.5, 12.0), (763.0, 83.0, 12.0), (774.0, 79.0, 8.0), (796.0, 79.0, 3.0), (798.0, 96.0, 4.0), (806.0, 101.0, 2.0), (980.0, 101.0, 2.0), (1001.0, 107.0, 2.0), (1001.0, 116.0, 1.0)];
const SIGHT: Out = &[(556.0, 94.0, 0.0), (559.0, 72.0, 5.0), (567.0, 61.0, 6.0), (581.0, 60.0, 6.0), (592.0, 69.0, 5.0), (600.0, 78.0, 6.0), (634.0, 81.0, 2.0), (634.0, 86.0, 2.0), (604.0, 89.0, 4.0), (600.0, 94.0, 0.0)];
const GUARD: Out = &[(513.5, 190.0, 0.0), (513.0, 214.0, 0.0), (520.0, 228.0, 0.0), (533.0, 238.0, 0.0), (548.0, 240.5, 0.0), (565.0, 238.5, 0.0), (579.0, 229.0, 0.0), (586.5, 212.0, 0.0), (588.0, 190.0, 0.0)];
const BOW: Out = &[(518.0, 197.5, 0.0), (517.5, 213.0, 0.0), (524.0, 225.0, 0.0), (535.0, 233.5, 0.0), (548.0, 236.0, 0.0), (563.0, 234.0, 0.0), (575.0, 225.5, 0.0), (581.5, 211.0, 0.0), (582.5, 197.5, 0.0)];
const TRIGGER: Out = &[(541.0, 192.0, 0.0), (560.0, 192.0, 0.0), (550.0, 200.0, 0.0), (545.5, 212.0, 0.0), (550.5, 228.0, 0.0), (546.0, 229.0, 0.0), (540.0, 213.0, 0.0), (541.0, 202.0, 0.0)];
const MAGAZINE: Out = &[(657.0, 184.0, 0.0), (771.0, 172.0, 0.0), (778.6, 317.0, 1.0), (664.6, 322.0, 1.0)];

/// Photo outline to gun space.
fn o(p: &[(f32, f32, f32)], n: u32) -> Vec<Vec2> { rnd(&p.iter().map(|q| (at(q.0), up(q.1), q.2 * K)).collect::<Vec<_>>(), n) }
/// The same with every corner cut twice: an even curve without corners. Points less than 0.1 mm off the line of their neighbours are left out.
fn soft(p: &[(f32, f32, f32)]) -> Vec<Vec2> { let mut p: Vec<Vec2> = p.iter().map(|q| vec2(at(q.0), up(q.1))).collect(); for _ in 0..2 { p = (0..p.len()).flat_map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); [a.lerp(b, 0.25), a.lerp(b, 0.75)] }).collect(); }
    let mut q: Vec<Vec2> = vec![]; for i in 0..p.len() { let (a, b, c) = (q.last().copied().unwrap_or(p[p.len() - 1]), p[i], p[(i + 1) % p.len()]); if (b - a).perp_dot((c - a).normalize_or_zero()).abs() > 0.0001 { q.push(b) } } q }
/// Four-cornered sheet by photo columns and rows.
fn sheet(x0: f32, x1: f32, y0: f32, y1: f32, r: f32, width: f32, bevel: f32) -> MeshData { plate(&o(&[(x0, y1, r), (x1, y1, r), (x1, y0, r), (x0, y0, r)], 2), &[], width, bevel) }
/// Rod along the gun between two photo columns.
fn bar(r: f32, y: f32, x0: f32, x1: f32, b: f32, n: u32) -> MeshData { rod(r, at(x1) - at(x0), b, n).fwd().go(0.0, y, at(x0)) }

pub fn build() -> Built { (asm().done(0.30, 0.06, false), vec![]) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Own far levels: the muzzle has its own limit, else the standard simplifier drops the front sight and shortens the gun.
pub fn lods() -> Vec<(MeshData, f32)> {
    let m = build().0; let l = part_lods(&m); let mid = reduce(&m, 0.0200, 0.0014); let (mut nose, mut rest) = (m.clone(), m.clone()); let z = |t: &[u32]| t.iter().all(|i| m.verts[*i as usize].pos[2] < -at(1300.0));
    nose.idx = m.idx.chunks(3).filter(|t| z(t)).flatten().copied().collect(); rest.idx = m.idx.chunks(3).filter(|t| !z(t)).flatten().copied().collect();
    let mut far = reduce(&rest.compact(), 0.0470, 0.0030); far.append(&reduce(&nose.compact(), 0.0200, 0.0300)); vec![(m, l[0].1), (mid, l[1].1), (far, l[2].1)]
}
/// Parts sorted by what moves, all in gun space at rest. "bolt" is the operating rod with its handle and the bolt it carries along.
pub fn groups() -> [(&'static str, Asm); 4] {
    let mut p = ["body", "bolt", "mag", "trigger"].map(|n| (n, Asm::default()));
    let a = &mut p[0].1; wood(a); receiver(a); barrel(a); scope(a);
    bolt(&mut p[1].1); let m = &mut p[2].1; m.add(plate(&o(MAGAZINE, 2), &[], 0.0260, 0.0022).pt(PARK));
    // pressed ribs, rim at the front, floor plate
    for (x, w) in [(672.5, 6.0), (735.0, 6.0), (766.0, 5.0)] { m.add(plate(&o(&[(x - w * 0.5, 196.0, 0.0), (x + w * 0.5, 196.0, 0.0), (x + w * 0.5 + 6.6, 313.0, 0.0), (x - w * 0.5 + 6.6, 313.0, 0.0)], 1), &[], 0.0274, 0.0005).pt(PARK)); }
    m.add(plate(&o(&[(662.6, 319.5, 1.0), (780.6, 314.3, 1.0), (781.0, 322.0, 2.5), (663.0, 327.2, 2.5)], 2), &[], 0.0284, 0.0010).pt(PARK));
    p[3].1.add(plate(&soft(TRIGGER), &[], 0.0080, 0.0014).pt(PARK)); p
}
/// Operating rod with its hook, and the bolt under it: round body with a flat top, tail below the rear bridge, extractor claw, lug that runs in the rod.
fn bolt(b: &mut Asm) {
    b.add(plate(&o(ROD, 2), &[], 0.0062, 0.0010).go(0.0225, 0.0, 0.0).pt(PARK));
    let c = |x: f32, col: f32, h: f32, t: f32, row: f32| ring(g(x, up(row), at(col)), Vec3::Z * t, Vec3::Y * h, 2.8, 14);
    b.add(skin(&[c(0.0215, 735.0, 0.0078, 0.0050, 106.5), c(0.0262, 732.0, 0.0084, 0.0040, 106.0), c(0.0310, 727.0, 0.0086, 0.0030, 106.0), c(0.0355, 721.5, 0.0082, 0.0024, 106.0), c(0.0385, 717.5, 0.0074, 0.0020, 106.0), c(0.0394, 716.5, 0.0062, 0.0012, 106.0)], 45.0).pt(PARK));
    let body = |r: f32, top: f32| -> Vec<Vec2> { ngon(0.0, 0.0, r, 16, 0.5).into_iter().map(|p| vec2(p.x, p.y.min(top))).collect() }; let part = |o: &[Vec2], x0: f32, x1: f32, bv: f32| slab(o, &[], at(x1) - at(x0), bv).go(0.0, BORE, at((x0 + x1) * 0.5));
    b.add(part(&body(0.0080, 0.0066), 655.0, 690.0, 0.0006).pt(PARK)); b.add(part(&body(0.0112, 0.0096), 688.0, 739.0, 0.0010).pt(PARK)); b.add(part(&body(0.0098, 0.0088), 738.0, 757.0, 0.0008).pt(PARK));
    b.add(block(0.0066, 0.0050, at(757.4) - at(728.0), 0.0009).rz(-0.62).go(0.0064, BORE + 0.0082, at(742.7)).pt(BARE)); b.add(block(0.0060, 0.0012, 0.0022, 0.0).rz(-0.62).go(0.0079, BORE + 0.0101, at(733.0)).pt(HOLE));
    b.add(block(0.0100, 0.0080, 0.0110, 0.0016).go(0.0155, BORE + 0.0030, at(745.0)).pt(PARK)); b.add(block(0.0070, 0.0080, 0.0100, 0.0014).go(-0.0112, BORE + 0.0010, at(745.0)).pt(PARK));
}
/// Ways of rod and magazine and the pivot of the trigger are estimates.
pub const PARTS: &[Part] = &[
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: g(0.0225, up(109.0), at(760.0)), axis: Vec3::Z, travel: 0.080, hand: Some(g(0.0340, up(106.0), at(726.5))) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: Vec3::NEG_Y, travel: 0.120, hand: Some(g(0.0, up(326.5), at(722.0))) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, up(192.0), at(549.0)), axis: Vec3::X, travel: -0.14, hand: None },
];
fn curve(p: &[(f32, f32)], x: f32) -> f32 { for w in p.windows(2) { if x <= w[1].0 { return lerp(w[0].1, w[1].1, saturate((x - w[0].0) / (w[1].0 - w[0].0))) } } p[p.len() - 1].1 }
/// Half width of the stock: round at butt and wrist, widest beside the receiver, slimmer along the fore-end.
fn half(f: f32) -> f32 { let wrist = smoothstep(at(300.0), at(400.0), f) * (1.0 - smoothstep(at(440.0), at(520.0), f)); let rec = smoothstep(at(450.0), at(540.0), f) * (1.0 - smoothstep(at(780.0), at(1000.0), f)); let fore = smoothstep(at(780.0), at(1000.0), f); 0.0220 - 0.0010 * wrist + 0.0050 * rec + 0.0015 * fore }
/// The comb is slimmer than the belly of the butt: share of the half width at a height.
fn slim(y: f32) -> f32 { 1.0 - 0.17 * smoothstep(up(245.0), up(150.0), y) }
fn wood(a: &mut Asm) {
    let p = o(STOCK, 5); let d = |w: Vec3| { let (x, y, f) = (w.x.abs(), w.y, -w.z); let butt = 1.0 - smoothstep(at(350.0), at(425.0), f); let fore = smoothstep(at(860.0), at(1050.0), f) * (1.0 - smoothstep(at(1120.0), at(1280.0), f)); let hx = half(f) * lerp(1.0, slim(y), butt) + 0.0012 * fore * smoothstep(up(118.0), up(140.0), y) + 0.0012 * smoothstep(up(205.0), up(235.0), y) * smoothstep(at(365.0), at(395.0), f) * (1.0 - smoothstep(at(440.0), at(470.0), f)); let round = 1.0 - smoothstep(at(470.0), at(560.0), f); let top = smoothstep(up(150.0), up(125.0), y); let r = lerp(lerp(0.0145, 0.0034, top), 0.0195, round);
        let e = vec2(poly(vec2(f, y), &p) + r, x - hx + r); let rod = (0.0186 - w.x).max(up(119.0) - 0.0010 - y).max(at(715.0) - f).max(f - at(1007.0));
        (e.max_element().min(0.0) + e.max(Vec2::ZERO).length() - r).max(-rod) * 0.85 };
    // the steel plate is a shell round the end of the wood, 1 mm proud
    let seam = |w: Vec3| -w.z - at(curve(&REAR, 180.0 - w.y / K) + 7.0);
    let m = sdf_mesh(vec3(-0.0300, up(338.0), -at(1296.0)), vec3(0.0300, up(110.0), -at(64.0)), 0.0022, |w| d(w).max(-seam(w)), |_, _, _| {}); let k = 2150.0 / m.tris().max(1) as f32; let m = m.simplified(k, 0.0008).smooth_normals(50.0);
    // the trough under the operating rod is a piece of its own, 0.05 mm away: joined to the outside its narrow strip folds over the side of the stock when it is unwrapped
    let floor = up(119.0) - 0.0010; let trough = |t: &[u32]| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let (c, n) = ((a + b + c) / 3.0, (b - a).cross(c - a).normalize_or_zero()); let d = (0.0186 - c.x).max(floor - c.y).max(at(715.0) + c.z).max(-c.z - at(1007.0)); d.abs() < 0.0012 && (n.y > 0.6 || c.y > floor + 0.0004) };
    let (mut outer, mut inner) = (m.clone(), m.clone()); outer.idx = m.idx.chunks(3).filter(|t| !trough(t)).flatten().copied().collect(); inner.idx = m.idx.chunks(3).filter(|t| trough(t)).flatten().copied().collect();
    a.add(outer.compact().pt(WALNUT)); a.add(inner.compact().go(0.00005, 0.00005, 0.0).pt(TROUGH));
    let (t, b) = (up(148.6), up(337.0)); let q = |shift: f32, k: f32| { let c = rrect(0.0, (t + b) * 0.5, 0.0462 - k * 2.0, t - b - k * 2.0, (0.0180 - k).max(0.0002), 4); let n = c.len();
        (0..n).flat_map(|i| { let (u, v) = (c[i], c[(i + 1) % n]); let m = if (u.y - v.y).abs() > 0.04 { 7 } else { 1 }; (0..m).map(move |j| u.lerp(v, j as f32 / m as f32)) }).map(|p| g(p.x * slim(p.y), p.y, at(curve(&REAR, 180.0 - p.y / K) + shift))).collect::<Vec<_>>() };
    // its rear face runs in level strips to the middle line, so the round of heel and toe has no facets
    let mut cap = skin(&[q(9.0, 0.0010), q(8.4, 0.0), q(2.2, 0.0), q(0.6, 0.0010), q(0.0, 0.0030), q(0.0, 0.0030).into_iter().map(|p| vec3(0.0, p.y, p.z)).collect()], 40.0); let v = cap.verts.clone(); cap.idx = cap.idx.chunks(3).filter(|t| { let [a, b, c] = [0, 1, 2].map(|k| v[t[k] as usize].p()); (b - a).cross(c - a).length() > 1e-9 }).flatten().copied().collect(); a.add(cap.compact().pt(PARK));
    // handguard over the barrel with its steel band behind, steel cap in front of both
    let s = |x: f32, ry: f32, rx: f32| ring(g(0.0, BORE, at(x)), Vec3::X * rx, Vec3::Y * ry, 2.3, 28);
    a.add(skin(&[s(808.0, 0.0150, 0.0180), s(809.0, 0.0184, 0.0215), s(1284.0, 0.0165, 0.0205), s(1285.0, 0.0140, 0.0180)], 40.0).pt(WALNUT)); a.add(skin(&[s(820.0, 0.0160, 0.0190), s(820.5, 0.0192, 0.0222), s(832.5, 0.0191, 0.0222), s(833.0, 0.0160, 0.0190)], 40.0).pt(PARK));
    a.add(slab(&rnd(&[(-0.0244, up(165.0), 0.0160), (0.0244, up(165.0), 0.0160), (0.0244, up(113.6), 0.0016), (-0.0244, up(113.6), 0.0016)], 5), &[], 17.0 * K, 0.0014).go(0.0, 0.0, at(1288.5)).pt(PARK)); a.add(skin(&[s(1284.0, 0.0168, 0.0208), s(1284.6, 0.0178, 0.0218), s(1296.0, 0.0178, 0.0218), s(1297.5, 0.0162, 0.0200)], 40.0).pt(PARK));
    // cooling slots on top of the handguard, hinge line of the butt plate, stock screw on both sides
    for i in 0..6 { for x in [-1.0, 1.0] { let c = at(872.0 + i as f32 * 74.0); let ry = lerp(0.0184, 0.0165, (c - at(809.0)) / (at(1284.0) - at(809.0))); a.add(block(0.0062, 0.0012, 0.0040, 0.0).rz(-0.22 * x).go(0.0078 * x, BORE + ry * 0.956 - 0.00050, c).pt(HOLE)); } }
    a.add(block(0.0350, 0.0009, 0.0010, 0.0).go(0.0, up(196.0), at(curve(&REAR, 196.0)) + 0.0001).pt(HOLE));
    for (r, x, p) in [(0.0066, 0.0266, HOLE), (0.0055, 0.0270, PARK)] { a.add(rod(r, 0.0010, 0.0, 12).rz(-FRAC_PI_2).go(x - 0.0008, up(153.5), at(620.0)).both().pt(p)); } for (y, f) in [(150.8, 623.0), (156.2, 617.0)] { a.add(rod(0.0011, 0.0004, 0.0, 5).rz(-FRAC_PI_2).go(0.0271, up(y), at(f)).both().pt(HOLE)); }
    // sling loops hang crosswise from a stud in the wood
    for (x, y, t) in [(1147.0, 167.0, 0.0), (178.0, 302.0, 0.38)] { let s = |m: MeshData| m.rx(t).go(0.0, up(y), at(x)); a.add(s(rod(0.0048, 0.0070, 0.0, 8).go(0.0, -0.0050, 0.0)).pt(PARK)); a.add(s(hoop(0.0140, 0.0168, 0.0034, 0.0, 13).fwd().map(|v| v.pos[1] *= 0.62).go(0.0, -0.0145, -0.0017)).pt(PARK)); }
}
fn receiver(a: &mut Asm) {
    // side walls: right one with the groove of the operating rod between two rails, left one with the bolt catch
    a.add(plate(&o(RECEIVER, 2), &[], 0.0046, 0.0008).go(0.0145, 0.0, 0.0).pt(PARK)); a.add(plate(&o(RECEIVER, 2), &[], 0.0068, 0.0010).go(-0.0160, 0.0, 0.0).pt(PARK));
    a.add(plate(&o(&[(502.5, 124.0, 1.0), (507.5, 98.0, 3.0), (546.0, 96.0, 2.0), (546.0, 110.0, 2.0), (538.0, 124.0, 2.0)], 2), &[], 0.0052, 0.0010).go(0.0172, 0.0, 0.0).pt(PARK)); a.add(sheet(544.0, 806.0, 115.0, 124.0, 1.0, 0.0050, 0.0008).go(0.0172, 0.0, 0.0).pt(PARK)); a.add(plate(&o(&[(544.0, 106.0, 1.0), (552.0, 98.5, 3.0), (764.0, 98.5, 1.0), (764.0, 104.5, 1.0), (556.0, 104.5, 2.0), (548.0, 110.0, 1.0)], 2), &[], 0.0040, 0.0008).go(0.0167, 0.0, 0.0).pt(PARK));
    a.add(sheet(548.0, 764.0, 104.0, 116.0, 0.0, 0.0010, 0.0).go(0.0169, 0.0, 0.0).pt(HOLE));
    // rear bridge, dark floor and dark ends of the opening, front ring
    a.add(plate(&o(&[(504.0, 124.0, 0.0), (509.0, 98.0, 3.0), (548.0, 95.0, 3.0), (558.0, 90.0, 3.0), (640.0, 90.0, 2.0), (642.0, 124.0, 0.0)], 2), &[], 0.0300, 0.0030).pt(PARK)); a.add(sheet(640.0, 764.0, 117.5, 124.0, 0.0, 0.0260, 0.0).pt(HOLE)); a.add(slab(&rrect(0.0, up(105.5), 0.0232, 0.0170, 0.0050, 3), &[], 0.0008, 0.0).go(0.0, 0.0, at(642.4)).pt(HOLE)); a.add(plate(&o(RING, 2), &[], 0.0370, 0.0058).pt(PARK)); a.add(rod(0.0126, 0.0006, 0.0, 20).fwd().go(0.0, BORE, at(736.0) - 0.0004).pt(HOLE));
    a.add(sheet(622.0, 664.0, 103.0, 118.0, 3.0, 0.0010, 0.0).go(-0.0192, 0.0, 0.0).pt(HOLE)); a.add(plate(&o(&[(626.0, 106.0, 2.0), (655.0, 105.0, 2.0), (660.0, 113.0, 2.0), (640.0, 113.0, 2.0), (627.0, 112.0, 2.0)], 2), &[], 0.0036, 0.0008).go(-0.0204, 0.0, 0.0).pt(PARK));
    // rear sight: two ears, knurled knob on each side, small plate with the peep hole between them
    for x in [-1.0, 1.0] { a.add(plate(&o(SIGHT, 2), &[], 0.0030, 0.0).go(0.0092 * x, 0.0, 0.0).pt(PARK)); let k = |m: MeshData, x0: f32| m.go(0.0, 0.0, 0.0).ry(FRAC_PI_2).go(x0 * x, up(77.0), at(576.0)); a.add(k(slab(&knurl(0.0088, 0.0095, 9), &[], 0.0052, 0.0), 0.0176).pt(PARK)); a.add(rod(0.0078, 0.0022, 0.0006, 12).rz(-FRAC_PI_2 * x).go(0.0196 * x, up(77.0), at(576.0)).pt(PARK)); a.add(rod(0.0060, 0.0060, 0.0, 9).rz(-FRAC_PI_2 * x).go(0.0095 * x, up(77.0), at(576.0)).pt(PARK)); a.add(rod(0.0030, 0.0004, 0.0, 8).rz(-FRAC_PI_2 * x).go(0.0217 * x, up(77.0), at(576.0)).pt(HOLE)); a.add(block(0.0006, 0.0052, 0.0011, 0.0).go(0.0221 * x, up(77.0), at(576.0)).pt(PARK)); }
    a.add(plate(&o(&[(560.0, 94.0, 0.0), (562.0, 80.0, 4.0), (596.0, 80.0, 6.0), (630.0, 83.0, 2.0), (630.0, 88.0, 2.0), (604.0, 94.0, 0.0)], 2), &[], 0.0160, 0.0010).pt(PARK)); a.add(slab(&rrect(0.0, up(75.0), 0.0100, 0.0110, 0.0040, 3), &[ngon(0.0, up(73.0), 0.0014, 10, 0.0)], 0.0030, 0.0005).go(0.0, 0.0, at(576.0)).pt(PARK));
    // clip guide: two hooks with the slot between them
    for x in [-1.0, 1.0] { a.add(plate(&o(&[(630.0, 88.0, 1.0), (632.0, 69.0, 2.0), (661.0, 69.0, 2.0), (662.0, 87.0, 2.0), (650.0, 90.0, 1.0), (656.0, 98.0, 1.0), (640.0, 98.0, 1.0)], 1), &[], 0.0060, 0.0008).go(0.0088 * x, 0.0, 0.0).pt(PARK)); } a.add(sheet(630.0, 652.0, 72.0, 92.0, 0.0, 0.0130, 0.0).pt(PARK)); for y in [75.0, 81.0] { a.add(sheet(652.0, 662.4, y, y + 2.4, 0.0, 0.0240, 0.0).pt(HOLE)); }
    // selector stud in its dark cut in the side of the stock
    let stud = |r: f32, h: f32, b: f32, n: u32, x: f32| rod(r, h, b, n).rz(-FRAC_PI_2).go(x, up(133.5), at(546.0)); a.add(stud(0.0066, 0.0020, 0.0, 16, 0.0254).pt(HOLE)); a.add(stud(0.0054, 0.0044, 0.0008, 14, 0.0256).pt(PARK)); a.add(stud(0.0017, 0.0005, 0.0, 8, 0.0297).pt(HOLE));
    // trigger housing, guard, safety with its finger hole, magazine catch as a paddle on its housing
    a.add(sheet(502.0, 640.0, 188.0, 196.5, 2.0, 0.0260, 0.0012).pt(PARK)); a.add(plate(&soft(GUARD), &[soft(BOW)], 0.0140, 0.0011).pt(PARK));
    a.add(plate(&soft(&[(583.0, 192.0, 0.0), (605.0, 192.0, 0.0), (604.0, 208.0, 0.0), (597.0, 220.0, 0.0), (584.0, 222.0, 0.0)]), &[soft(&[(586.5, 202.0, 0.0), (600.0, 202.0, 0.0), (598.0, 214.0, 0.0), (585.5, 216.0, 0.0)])], 0.0050, 0.0008).pt(PARK));
    a.add(plate(&o(&[(626.0, 186.0, 0.0), (633.0, 199.0, 4.0), (664.0, 200.0, 1.0), (666.0, 186.0, 0.0)], 2), &[], 0.0220, 0.0014).pt(PARK)); a.add(plate(&o(&[(641.0, 192.0, 0.0), (660.0, 192.0, 0.0), (657.5, 205.0, 4.0), (653.0, 221.0, 2.5), (643.5, 221.0, 2.5), (643.0, 205.0, 4.0)], 3), &[], 0.0150, 0.0012).pt(PARK)); for y in [208.0, 212.0, 216.0] { a.add(block(0.0120, 0.0008, 0.0007, 0.0).go(0.0, up(y), at(643.2)).pt(HOLE)); }
}
fn barrel(a: &mut Asm) {
    a.add(bar(0.0077, BORE, 1290.0, 1640.0, 0.0, 18).pt(PARK));
    // gas cylinder under the barrel, held by two loops, with its plug
    let gas = up(141.5); a.add(bar(0.0083, gas, 1290.0, 1391.0, 0.0012, 18).pt(PARK)); a.add(bar(0.0052, gas, 1388.0, 1416.0, 0.0006, 12).pt(PARK)); a.add(slab(&ngon(0.0, 0.0, 0.0056, 6, 0.0), &[], 12.0 * K, 0.0008).go(0.0, gas, at(1421.0)).pt(PARK));
    a.add(bar(0.0104, BORE, 1354.0, 1390.0, 0.0010, 18).pt(PARK)); a.add(bar(0.0100, BORE, 1297.0, 1313.0, 0.0010, 18).pt(PARK)); a.add(plate(&o(&[(1354.0, 112.0, 0.0), (1390.0, 112.0, 0.0), (1390.0, 140.0, 0.0), (1354.0, 140.0, 0.0)], 1), &[], 0.0110, 0.0012).pt(PARK)); a.add(plate(&o(&[(1297.0, 112.0, 0.0), (1313.0, 112.0, 0.0), (1313.0, 140.0, 0.0), (1297.0, 140.0, 0.0)], 1), &[], 0.0110, 0.0012).pt(PARK)); a.add(rod(0.0050, 0.0200, 0.0008, 12).rz(-FRAC_PI_2).go(-0.0100, up(126.0), at(1306.0)).pt(PARK));
    // front sight on its sleeve, lug below, long flash hider with five slots
    a.add(bar(0.0100, BORE, 1577.0, 1628.0, 0.0010, 18).pt(PARK)); a.add(plate(&o(&[(1598.0, 104.0, 0.0), (1598.0, 78.0, 2.0), (1624.0, 78.0, 2.0), (1624.0, 104.0, 0.0)], 1), &[], 0.0140, 0.0012).pt(PARK)); a.add(plate(&o(&[(1589.0, 118.0, 0.0), (1589.0, 143.0, 2.0), (1612.0, 143.0, 2.0), (1614.0, 118.0, 0.0)], 1), &[], 0.0090, 0.0012).pt(PARK));
    for s in [-1.0, 1.0] { a.add(plate(&o(&[(1600.0, 82.0, 0.0), (1603.0, 66.0, 5.0), (1611.0, 61.0, 5.0), (1620.0, 66.0, 5.0), (1621.0, 82.0, 0.0)], 3), &[], 0.0024, 0.0006).go(0.0058 * s, 0.0, 0.0).pt(PARK)); } a.add(block(0.0020, 0.0110, 0.0040, 0.0).go(0.0, up(73.0), at(1611.0)).pt(PARK));
    a.add(bar(0.0092, BORE, 1626.0, 1645.0, 0.0008, 20).pt(PARK)); a.add(bored(0.0092, 0.0062, at(1747.0) - at(1734.0), 0.0080, 0.0010, 20).fwd().go(0.0, BORE, at(1734.0)).pt(PARK)); a.add(bar(0.0050, BORE, 1640.0, 1742.0, 0.0, 10).pt(HOLE));
    for i in 0..5 { let c = TAU * (i as f32 + 0.5) / 5.0 + FRAC_PI_2; let w = 0.44; let s: Vec<Vec2> = (0..=3).map(|k| (0.0090, k as f32 / 3.0)).chain((0..=3).map(|k| (0.0058, 1.0 - k as f32 / 3.0))).map(|(r, t)| Vec2::from_angle(c - w + 2.0 * w * t) * r).collect(); a.add(slab(&s, &[], at(1738.0) - at(1642.0), 0.0).go(0.0, BORE, at(1690.0)).pt(PARK)); }
}
fn scope(a: &mut Asm) {
    let r0 = at(514.0); let p: Vec<(f32, f32)> = [(520.0, 0.0), (520.0, 0.0154), (514.0, 0.0166), (514.0, 0.0174), (516.0, 0.0178), (570.0, 0.0178), (592.0, 0.0145), (600.0, 0.0145), (606.0, 0.0172), (630.0, 0.0172), (634.0, 0.0131), (806.0, 0.0131), (884.0, 0.0205), (957.0, 0.0207), (959.0, 0.0202), (959.0, 0.0184), (948.0, 0.0174), (948.0, 0.0)].map(|(x, r)| (r, at(x) - r0)).to_vec();
    a.add(turn(&p, 0.0, 22).fwd().go(0.0, SCOPE, r0).pt(BLACK)); a.add(rod(0.0154, 0.0004, 0.0, 18).fwd().go(0.0, SCOPE, at(520.0) - 0.0006).pt(GLASS)); a.add(rod(0.0174, 0.0004, 0.0, 20).fwd().go(0.0, SCOPE, at(948.0) + 0.0002).pt(GLASS));
    // ribs of the eyepiece, zoom ring with its stud
    for x in [531.0, 549.0] { a.add(rod(0.0183, 0.0040, 0.0, 22).fwd().go(0.0, SCOPE, at(x) - 0.0020).pt(BLACK)); } a.add(slab(&knurl(0.0171, 0.0180, 12), &[], 13.0 * K, 0.0).go(0.0, SCOPE, at(618.0)).pt(BLACK)); a.add(rod(0.0022, 0.0060, 0.0, 7).rz(0.9).go(-0.0135, SCOPE + 0.0107, at(618.0)).pt(BLACK));
    let f = at(740.0); a.add(rod(0.0165, 0.0290, 0.0025, 20).fwd().go(0.0, SCOPE, f - 0.0145).pt(BLACK));
    for right in [false, true] { let q = |m: MeshData| if right { m.rz(-FRAC_PI_2).go(0.0, SCOPE, f) } else { m.go(0.0, SCOPE, f) }; a.add(q(rod(0.0118, 0.0172, 0.0, 16)).pt(BLACK)); a.add(q(slab(&knurl(0.0100, 0.0107, 10), &[], 0.0052, 0.0).rx(-FRAC_PI_2).go(0.0, 0.0198, 0.0)).pt(BLACK)); a.add(q(rod(0.0094, 0.0008, 0.0, 14).go(0.0, 0.0222, 0.0)).pt(BLACK)); a.add(q(block(0.0110, 0.0005, 0.0014, 0.0).go(0.0, 0.0231, 0.0)).pt(HOLE)); }
    // two rings with their clamping screws on a slotted rail, arm down the left side of the receiver with its large thumb screw and a small one
    for x in [656.0, 788.0] { a.add(rod(0.0162, 0.0140, 0.0010, 20).fwd().go(0.0, SCOPE, at(x) - 0.0070).pt(CLAMP)); a.add(block(0.0200, 0.0140, 0.0140, 0.0010).go(0.0, up(51.5), at(x)).pt(CLAMP)); for z in [-1.0, 1.0] { a.add(block(0.0060, 0.0072, 0.0140, 0.0).go(0.0172 * z, SCOPE, at(x)).pt(CLAMP)); for d in [-0.0036, 0.0036] { a.add(rod(0.0021, 0.0012, 0.0, 6).go(0.0176 * z, SCOPE + 0.0034, at(x) + d).pt(PARK)); } } a.add(rod(0.0042, 0.0030, 0.0, 6).rz(-FRAC_PI_2).go(0.0098, up(54.0), at(x)).pt(PARK)); }
    a.add(sheet(634.0, 799.0, 58.0, 66.0, 2.0, 0.0210, 0.0012).pt(PARK)); a.add(sheet(634.0, 799.0, 55.0, 59.0, 0.5, 0.0160, 0.0004).pt(PARK)); for x in [680.0, 695.0, 710.0, 725.0, 740.0, 755.0, 770.0] { a.add(sheet(x - 3.0, x + 3.0, 54.6, 58.0, 0.0, 0.0166, 0.0).pt(HOLE)); }
    a.add(sheet(693.0, 780.0, 64.0, 82.0, 0.0, 0.0100, 0.0010).go(-0.0150, 0.0, 0.0).pt(PARK)); a.add(plate(&o(&[(688.0, 82.0, 8.0), (700.0, 70.0, 6.0), (782.0, 70.0, 6.0), (793.0, 82.0, 8.0), (793.0, 119.0, 5.0), (688.0, 119.0, 5.0)], 2), &[], 0.0070, 0.0014).go(-0.0230, 0.0, 0.0).pt(PARK));
    for (r, x, y) in [(0.0112, 736.0, 97.0), (0.0052, 776.0, 88.0)] { let n = if r > 0.01 { 11 } else { 7 }; a.add(slab(&knurl(r * 0.93, r, n), &[], 0.0060, 0.0).ry(-FRAC_PI_2).go(-0.0292, up(y), at(x)).pt(PARK)); a.add(rod(r * 0.80, 0.0012, 0.0, n).rz(FRAC_PI_2).go(-0.0320, up(y), at(x)).pt(PARK)); a.add(block(0.0004, r * 1.5, 0.0016, 0.0).rx(0.5).go(-0.0334, up(y), at(x)).pt(HOLE)); }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Sockets sit on their own parts within 5 mm.
    #[test]
    fn dmr_sockets() {
        let gs = groups(); let near = |n: &str, p: Vec3| { let m = &gs.iter().find(|g| g.0 == n).unwrap().1 .0; m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let mut d = f32::MAX; for i in 0..=12 { for j in 0..=12 - i { let (u, v) = (i as f32 / 12.0, j as f32 / 12.0); d = d.min((a + (b - a) * u + (c - a) * v).distance(p)) } } d }).fold(f32::MAX, f32::min) * 1000.0 };
        for (n, p, max) in [("body", S.muzzle, 12.0), ("body", S.left_hand, 5.0), ("body", S.sight, 5.0), ("body", S.eject, 5.0)] { let d = near(n, p); println!("socket {n} {p:?} {d:.1} mm"); assert!(d <= max, "{n} {d}") }
        assert_eq!(gs.iter().skip(1).map(|g| g.0).collect::<Vec<_>>(), PARTS.iter().map(|p| p.name).collect::<Vec<_>>());
        for p in PARTS { if let Some(h) = p.hand { let d = near(p.name, h); println!("socket hand {} {d:.1} mm", p.name); assert!(d <= 5.0, "{} {d}", p.name) } }
        // same rule as tests/sockets.rs: the foremost ring round the bore is centred on the socket
        let m = build().0; let c = m.verts.iter().map(|v| v.p()).filter(|p| (p.z - S.muzzle.z).abs() < 0.004 && (*p - S.muzzle).truncate().length() < 0.09).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(p), a.1.max(p))); let d = ((c.0 + c.1) * 0.5).distance(S.muzzle) * 1000.0; let front = (S.muzzle.z - m.bounds().0.z) * 1000.0; println!("socket muzzle ring {d:.1} mm, front {front:.1} mm"); assert!(d <= 5.0 && front <= 5.0);
        for (n, g) in &gs { let (a, b) = g.0.bounds(); println!("bounds {n} x {:.4}..{:.4} y {:.4}..{:.4} f {:.4}..{:.4}", a.x, b.x, a.y, b.y, -b.z, -a.z) }
    }
    /// `cargo test --release -p pal_gear --lib dmr_picture -- --ignored`: right side, black slot-size silhouette, three-quarter views.
    #[test]
    #[ignore = "writes shots/pal_gear/marksman_rifle_shape.png"]
    fn dmr_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("tris {} size {:?} mm", m.tris(), ((hi - lo) * 1000.0)); let ls = lods(); for l in &ls { let (a, b) = l.0.bounds(); assert!((b - a - (hi - lo)).z.abs() < 0.006, "a far level changes the length") } let lods: Vec<_> = ls.iter().map(|l| l.0.tris()).collect(); println!("lods {lods:?}");
        for (n, g) in groups() { println!("{n} {}", g.0.tris()) }
        let mut o = Image::new(1600, 1300); let mut shot = |m: &MeshData, dir: Vec3, k: f32, size: (u32, u32), x: u32, y: u32| { let i = render(std::slice::from_ref(m), &Shot { eye: c + dir.normalize() * k, target: c, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, Vec3::X, 2.60, (1200, 600), 0, 0); shot(&m, vec3(0.75, 0.30, -0.80), 4.30, (800, 700), 0, 600); shot(&m, vec3(-0.80, 0.35, 0.62), 4.60, (800, 700), 800, 600);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 6.4, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true });
        for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
            for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 30) * 1600 + 1240 + x * 5 + k) as usize] = px } } o.px[((y + 400) * 1600 + 1360 + x) as usize] = px } }
        let _ = o.save_png("../../shots/pal_gear/marksman_rifle_shape.png");
        // detail sheet: left side, rear and front three-quarter, magazine, muzzle, the two far levels
        let mut o = Image::new(1800, 1500); let mut shot = |m: &MeshData, t: Vec3, dir: Vec3, k: f32, x: u32, y: u32, size: (u32, u32)| { let i = render(std::slice::from_ref(m), &Shot { eye: t + dir.normalize() * k, target: t, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, c, -Vec3::X, 2.45, 0, 0, (1200, 500)); shot(&m, g(0.0, 0.03, -0.20), vec3(0.75, 0.25, 1.0), 1.55, 1200, 0, (600, 500));
        shot(&m, g(0.0, 0.07, 0.10), vec3(1.0, 0.35, 0.25), 1.15, 0, 500, (600, 500)); shot(&m, g(0.0, 0.09, 0.80), vec3(0.8, 0.30, -0.6), 0.50, 600, 500, (600, 500)); shot(&m, g(0.0, 0.08, 0.10), vec3(-1.0, 0.45, 0.4), 1.4, 1200, 500, (600, 500));
        shot(&ls[1].0, c, Vec3::X, 2.5, 0, 1000, (600, 250)); let mut p = Image::new(1800, 1200); let mut q = |t: Vec3, dir: Vec3, k: f32, x: u32, y: u32| { let i = render(std::slice::from_ref(&m), &Shot { eye: t + dir.normalize() * k, target: t, fov_deg: 14.0, size: (900, 600), ground: false, transparent: false }); p.blit(&i, x, y) }; q(g(0.0, 0.05, -0.23), vec3(1.0, 0.5, 0.6), 0.75, 0, 0); q(g(0.0, 0.09, 0.80), vec3(0.8, 0.35, -0.5), 0.36, 900, 0); q(g(0.0, 0.05, 0.10), vec3(1.0, -0.15, 0.1), 0.9, 0, 600); q(g(0.0, 0.10, 0.14), vec3(1.0, 0.55, -0.1), 0.55, 900, 600); let _ = p.save_png("../../shots/pal_gear/marksman_zoom.png"); shot(&ls[2].0, c, Vec3::X, 2.5, 0, 1250, (600, 250)); shot(&m, g(0.0, 0.02, -0.02), Vec3::X, 1.4, 600, 1000, (600, 500)); shot(&m, g(0.0, 0.05, 0.42), vec3(0.8, 0.25, -0.7), 1.1, 1200, 1000, (600, 500));
        let _ = o.save_png("../../shots/pal_gear/marksman_rifle_detail.png");
    }
    /// The chain a `_body` mesh gets from the standard simplifier, near / middle / far, for this gun and the bolt action rifle.
    #[test]
    #[ignore = "writes shots/pal_gear/marksman_chain.png"]
    fn dmr_chain() {
        use pal_preview::*; let mut o = Image::new(1800, 1200);
        for (row, body) in [groups().into_iter().next().unwrap().1, super::super::sniper::groups().into_iter().next().unwrap().1].into_iter().enumerate() {
            let m = finish(body).0; let ls = part_lods(&m); println!("chain {row} {:?} to {:?} m", ls.iter().map(|l| l.0.tris()).collect::<Vec<_>>(), ls.iter().map(|l| l.1).collect::<Vec<_>>());
            for (i, l) in ls.iter().enumerate() { let t = g(0.0, 0.03, 0.12); let v = render(std::slice::from_ref(&l.0), &Shot { eye: t + vec3(0.9, 0.12, 0.35).normalize() * 2.0, target: t, fov_deg: 14.0, size: (600, 600), ground: false, transparent: false }); o.blit(&v, i as u32 * 600, row as u32 * 600) }
        }
        let _ = o.save_png("../../shots/pal_gear/marksman_chain.png");
    }
}
