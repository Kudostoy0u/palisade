//! Battle rifle, 7.62 mm, tan: tall flat-sided receiver in one piece with a full-length top rail, dark barrel with gas block and flash hider in front
//! of it, black accessory rails on both sides and underneath, straight 20-round box magazine, boot-shaped folding stock with a cheek piece.
//! Outline measured from side photographs of the real gun type at 965 mm overall length; thin parts are about 7 % thicker than real.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};
/// Bore axis height, front face of the flash hider, half width of the receiver, its underside, underside of the lower rail, sight line.
const BORE: f32 = 0.1015; const MUZZLE: f32 = 0.701; const TUBE: f32 = 0.0108; const HW: f32 = 0.0208; const DECK: f32 = 0.0865; const WALL: f32 = 0.0040; const UNDER: f32 = 0.0740; const SIGHT: f32 = 0.1910; const SIGHT_F: f32 = -0.0160;
/// Receiver from its rear face to its front face; ejection port centre (y, f), length and height; magazine centre (f, y).
const RX: (f32, f32) = (-0.035, 0.403); const PORT: (f32, f32, f32, f32) = (0.1010, 0.1565, 0.098, 0.0150); const MAG: (f32, f32) = (0.1500, -0.0140);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, UNDER, 0.300), eject: g(HW - WALL + 0.0006, PORT.0, PORT.1), mag: g(0.0, MAG.1, MAG.0), sight: g(0.0, SIGHT, SIGHT_F) };

/// Service finishes (Art Bible 7). Tan: anodised receiver, then moulded stock, lower and grip and the painted magazine, each a shade duller.
const TAN: Pt = pt(Mat::MetalPainted, 0xA8906A, 0.14); const STOCK: Pt = pt(Mat::GunPolymer, 0xA18A66, 0.10); const LOWER: Pt = pt(Mat::GunPolymer, 0x9C8562, 0.10); const BOX: Pt = pt(Mat::MetalPainted, 0x958161, 0.14);
/// Near-black steels: barrel group; rails and sights; bolt. Pins and screws; black polymer; butt pad; bare worn steel; brass and copper of the rounds.
const PARK: Pt = pt(Mat::MetalPainted, 0x42464B, 0.16); const RAIL: Pt = pt(Mat::MetalPainted, 0x3F4348, 0.14); const BOLT: Pt = pt(Mat::MetalPainted, 0x43474C, 0.20); const PIN: Pt = pt(Mat::MetalPainted, 0x45494E, 0.20);
const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.14); const PAD: Pt = pt(Mat::Rubber, 0x282A2C, 0.10); const BARE: Pt = pt(Mat::MetalBare, 0x7E8184, 0.14); const CASE: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.20); const BALL: Pt = pt(Mat::MetalBare, 0x9A5E3C, 0.10);

pub fn build() -> Built { finish(asm()) }
/// LOD chain of the whole gun. Same as `part_lods`, except that the barrel keeps 8 sides in the middle LOD: the simplifier leaves it 4, which shows
/// as a flat bar against the sky.
pub fn lods() -> Vec<(MeshData, f32)> {
    let mut l = part_lods(&build().0); if l.len() < 2 { return l } let mut a = Asm::default(); for (_, g) in rifle(8) { a.add(g.0); } let m = finish(a).0; let d = l[0].1;
    let on = |i: &u32| { let p = m.verts[*i as usize].p(); let r = (p.truncate() - vec2(0.0, BORE)).length() / TUBE; (0.90..1.02).contains(&r) && (0.394..0.651).contains(&-p.z) }; let (tube, rest): (Vec<&[u32]>, Vec<&[u32]>) = m.idx.chunks(3).partition(|t| t.iter().all(on));
    let part = |t: Vec<&[u32]>| MeshData { verts: m.verts.clone(), idx: t.concat(), skin: vec![] }.compact(); let mut round = part(tube); for v in &mut round.verts { let n = (v.p().truncate() - vec2(0.0, BORE)).normalize_or_zero(); v.set_n(n.extend(0.0)); }
    l[1].0 = reduce(&part(rest), d * 0.0012, d * 0.0002).with(round); l
}
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// The same parts sorted by what moves, all in gun space at rest.
pub fn groups() -> [(&'static str, Asm); 4] { rifle(16) }
/// `sides` = facets of the barrel.
fn rifle(sides: u32) -> [(&'static str, Asm); 4] {
    let (mut a, mut b, mut m, mut t) = (Asm::default(), Asm::default(), Asm::default(), Asm::default());
    barrel(&mut a, sides); receiver(&mut a); rails(&mut a); lower(&mut a); stock(&mut a); sights(&mut a); bolt(&mut b); magazine(&mut m); trigger(&mut t);
    [("body", a), ("bolt", b), ("mag", m), ("trigger", t)]
}
/// Metres the bolt and its handle run back per shot; at rest it closes the port.
pub const BOLT_TRAVEL: f32 = 0.085;
pub const PARTS: &[Part] = &[
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: S.eject, axis: Vec3::Z, travel: BOLT_TRAVEL, hand: Some(g(HAND * (HW + 0.0202), 0.1270, 0.2390)) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: Vec3::NEG_Y, travel: 0.16, hand: Some(g(-0.0136, -0.0300, 0.1370)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, 0.0500, 0.0750), axis: Vec3::NEG_X, travel: 0.24, hand: None },
];
/// Direction in which the magazine leaves the well.
pub fn mag_out() -> Vec3 { g(0.0, -1.0, 0.0) }

/// Dark socket-head screws on one flank: `side` is +1 right, -1 left; positions are (f, y).
fn heads(a: &mut Asm, side: f32, x: f32, r: f32, at: &[(f32, f32)]) { for (f, y) in at { a.add(turn(&[(r, -r * 0.4), (r, r * 0.34), (r * 0.5, r * 0.34), (0.0, r * 0.02)], 0.0, 6).rz(-side * FRAC_PI_2).go(side * (x + r * 0.10), *y, *f).pt(PIN)); } }
/// Accessory rail with its real cross-section (bevelled flanks, 10 mm pitch): foot at y = 0, `h` high, teeth upwards.
fn acc_rail(f0: f32, f1: f32, h: f32, n: u32) -> MeshData {
    let k = (f1 - f0) / n as f32; let (w, b) = (0.01125, 0.0084); let mut m = slab(&pts(&[(b, 0.0), (b, h * 0.52), (-b, h * 0.52), (-b, 0.0)]), &[], f1 - f0, 0.0).go(0.0, 0.0, (f0 + f1) * 0.5);
    let t = pts(&[(w, h * 0.38), (w, h * 0.66), (b, h), (-b, h), (-w, h * 0.66), (-w, h * 0.38)]); for i in 0..n { m.append(&slab(&t, &[], k * 0.54, 0.0).go(0.0, 0.0, f0 + k * (i as f32 + 0.5))); } m
}
/// Receiver built from walls, so that port, handle slot and cooling slots are openings into a dark inside.
fn receiver(a: &mut Asm) {
    let (l, c) = (RX.1 - RX.0, (RX.0 + RX.1) * 0.5); let side = pts(&[(RX.0, DECK), (RX.1, DECK), (RX.1, 0.1335), (RX.0, 0.1335)]);
    let mut cut = vec![rrect(0.1720, 0.1270, 0.146, 0.0076, 0.0034, 2)]; for f in [0.2825, 0.3190, 0.3555] { cut.push(rrect(f, 0.1270, 0.030, 0.0072, 0.0033, 2)); }
    a.add(plate(&side, &cut, WALL, 0.0007).go(WALL * 0.5 - HW, 0.0, 0.0).pt(TAN)); cut.push(rrect(PORT.1, PORT.0, PORT.2, PORT.3, 0.0022, 2)); a.add(plate(&side, &cut, WALL, 0.0007).go(HW - WALL * 0.5, 0.0, 0.0).pt(TAN));
    a.add(slab(&pts(&[(HW - 0.0004, 0.1330), (0.0125, 0.1435), (-0.0125, 0.1435), (0.0004 - HW, 0.1330)]), &[], l, 0.0).go(0.0, 0.0, c).pt(TAN)); a.add(acc_rail(RX.0 + 0.002, RX.1 - 0.002, 0.0095, 43).go(0.0, 0.1425, 0.0).pt(TAN));
    a.add(block((HW - 0.0072) * 2.0, 0.0465, l - 0.004, 0.0).go(0.0, 0.1108, c).pt(VOID));
    // raised handle stop in front of the port on both sides (three screws), wedge that throws the cases clear behind it
    let guide = rnd(&[(0.2090, 0.0925, 0.005), (0.2420, 0.0925, 0.010), (0.2620, 0.0985, 0.005), (0.2420, 0.1075, 0.010), (0.2090, 0.1075, 0.005)], 3); let ramp = |p: Vec3| { let f = -p.z; vec3(p.x * lerp(1.0, 0.86, smoothstep(0.236, 0.262, f)), p.y, p.z) };
    a.add(plate(&guide, &[], HW * 2.0 + 0.0120, 0.0034).warp(ramp).pt(BLACK)); for s in [1.0, -1.0] { heads(a, s, HW + 0.0060, 0.0030, &[(0.2170, 0.1000), (0.2290, 0.1000), (0.2410, 0.1000)]); }
    let wedge = |p: Vec3| { let t = smoothstep(0.070, 0.102, -p.z); vec3(if p.x > 0.0 { p.x * lerp(0.12, 1.0, t) } else { p.x }, p.y, p.z) };
    a.add(tessellate(plate(&rnd(&[(0.0700, 0.0960, 0.002), (0.1050, 0.0915, 0.002), (0.1050, 0.1090, 0.002), (0.0880, 0.1090, 0.005)], 2), &[], 0.0180, 0.0022), 0.016).warp(wedge).go(HW - 0.0010, 0.0, 0.0).pt(BLACK));
    heads(a, 1.0, HW, 0.0032, &[(-0.0220, 0.1005), (-0.0100, 0.1005)]); heads(a, -1.0, HW, 0.0032, &[(-0.0260, 0.1040), (-0.0140, 0.1040), (0.0020, 0.1040), (0.0760, 0.1040), (0.1520, 0.1040)]); for s in [1.0, -1.0] { heads(a, s, HW, 0.0030, &[(0.3890, 0.1270)]); }
    stakes(a, HW - 0.0003, 0.1130, 0.0330, 0.0110, LOWER);
    // black front plate with a sling loop on each side
    a.add(slab(&pts(&[(HW, DECK), (HW, 0.1335), (0.0125, 0.1470), (-0.0125, 0.1470), (-HW, 0.1335), (-HW, DECK)]), &[], 0.0045, 0.0010).go(0.0, 0.0, RX.1 + 0.0016).pt(RAIL)); for s in [1.0, -1.0] { a.add(slab(&rrect(s * 0.0195, 0.1240, 0.0130, 0.0230, 0.0050, 2), &[rrect(s * 0.0203, 0.1240, 0.0054, 0.0140, 0.0020, 1)], 0.0040, 0.0008).go(0.0, 0.0, RX.1 + 0.0022).pt(RAIL)); }
}
fn barrel(a: &mut Asm, sides: u32) {
    a.add(rod(TUBE, 0.255, 0.0006, sides).fwd().go(0.0, BORE, 0.395).pt(PARK));
    // gas block around the barrel, gas tube above it with a slotted regulator knob
    a.add(turn(&[(0.0, 0.0), (0.0160, 0.0), (0.0160, 0.0050), (0.0175, 0.0065), (0.0175, 0.0430), (0.0155, 0.0460), (0.0, 0.0460)], 0.0006, 16).fwd().go(0.0, BORE, 0.4060).pt(PARK)); a.add(block(0.0170, 0.0260, 0.0380, 0.0018).go(0.0, 0.1200, 0.4270).pt(PARK));
    a.add(rod(0.0090, 0.0500, 0.0010, 14).fwd().go(0.0, 0.1290, 0.4040).pt(PARK)); a.add(slab(&knurl(0.0080, 0.0098, 8), &[], 0.0060, 0.0006).go(0.0, 0.1290, 0.4570).pt(RAIL)); a.add(block(0.0290, 0.0044, 0.0042, 0.0008).go(0.0, 0.1290, 0.4620).pt(RAIL)); heads(a, 1.0, 0.0085, 0.0030, &[(0.4180, 0.1210), (0.4350, 0.1210)]);
    // flash hider: collar, then four open prongs around the bore
    let l = 0.062; a.add(turn(&[(0.0, 0.0), (0.0136, 0.0), (0.0136, 0.0100), (0.0120, 0.0120), (0.0120, 0.0160), (0.0142, 0.0190), (0.0142, 0.0250), (0.0, 0.0250)], 0.0006, 16).fwd().go(0.0, BORE, MUZZLE - l).pt(PARK)); a.add(rod(0.0046, 0.0006, 0.0, 12).fwd().go(0.0, BORE, MUZZLE - l + 0.0250).pt(VOID));
    for k in 0..4 { let arc = |r: f32, d: f32, i: usize| { let t = FRAC_PI_2 * (k as f32 + 0.5) + d * (i as f32 / 4.0 - 0.5); vec2(t.cos() * r, t.sin() * r) }; let mut p: Vec<Vec2> = (0..5).map(|i| arc(0.0142, 1.14, i)).collect(); p.extend((0..5).rev().map(|i| arc(0.0092, 0.98, i))); a.add(slab(&p, &[], 0.0380, 0.0007).go(0.0, BORE, MUZZLE - 0.0190).pt(PARK)); }
}
/// Black accessory rails: both sides of the front end, and the long one underneath.
fn rails(a: &mut Asm) {
    a.add(acc_rail(0.2920, 0.4010, 0.0110, 11).rz(-FRAC_PI_2).go(HW - 0.0010, 0.0980, 0.0).both().pt(RAIL));
    a.add(acc_rail(0.2090, 0.4010, DECK - UNDER, 19).rz(PI).go(0.0, DECK, 0.0).pt(RAIL)); a.add(block(0.0360, 0.0050, 0.192, 0.0).go(0.0, DECK - 0.0015, 0.3050).pt(RAIL));
}
/// A trigger that a gloved finger finds; it turns about a pin inside the lower.
fn trigger(a: &mut Asm) {
    a.add(plate(&rnd(&[(0.0820, 0.0480, 0.0), (0.0680, 0.0480, 0.0), (0.0690, 0.0350, 0.006), (0.0765, 0.0215, 0.002), (0.0815, 0.0215, 0.002), (0.0760, 0.0350, 0.010)], 4), &[], 0.0096, 0.0018).pt(BLACK));
}
/// Moulded lower: magazine well with its slanted, thickened mouth, front lug, trigger guard, controls on both sides.
fn lower(a: &mut Asm) {
    let o = rnd(&[(0.2130, 0.0880, 0.0), (0.2130, 0.0745, 0.004), (0.1985, 0.0700, 0.003), (0.1965, 0.0420, 0.006), (0.2005, 0.0330, 0.002), (0.2005, 0.0265, 0.002), (0.1040, 0.0105, 0.003), (0.1010, 0.0450, 0.0), (0.0440, 0.0450, 0.0), (0.0400, 0.0400, 0.0), (0.0010, 0.0420, 0.008), (-0.0080, 0.0560, 0.010), (-0.0350, 0.0575, 0.0), (-0.0350, 0.0880, 0.0)], 3);
    a.add(plate(&o, &[], 0.0345, 0.0030).pt(LOWER)); a.add(plate(&pts(&[(0.2012, 0.0352), (0.1036, 0.0190), (0.1036, 0.0102), (0.2012, 0.0262)]), &[], 0.0372, 0.0016).pt(LOWER)); a.add(plate(&pts(&[(0.1080, 0.0140), (0.1080, 0.0105), (0.1925, 0.0243), (0.1925, 0.0280)]), &[], 0.0290, 0.0).pt(VOID));
    // guard strap
    a.add(plate(&rnd(&[(0.0330, 0.0480, 0.0), (0.0330, 0.0105, 0.004), (0.1060, 0.0105, 0.0), (0.1060, 0.0480, 0.0), (0.0985, 0.0480, 0.0), (0.0960, 0.0182, 0.006), (0.0430, 0.0182, 0.007), (0.0470, 0.0480, 0.0)], 3), &[], 0.0200, 0.0022).pt(LOWER));
    // selector: hub and lever on both sides; magazine catch inside its fence (right), its paddle and the bolt catch (left)
    let hx = 0.01725; for s in [1.0, -1.0] { a.add(rod(0.0072, 0.0050, 0.0010, 14).rz(-s * FRAC_PI_2).go(s * (hx - 0.0010), 0.0665, 0.0400).pt(BLACK)); a.add(plate(&slot(0.0500, 0.0668, 0.0190, 0.0056, 0.0, 0.002), &[], 0.0036, 0.0010).go(s * (hx + 0.0030), 0.0, 0.0).pt(BLACK)); heads(a, s, hx, 0.0030, &[(0.0605, 0.0530), (0.0220, 0.0780), (0.1900, 0.0780)]); heads(a, s, hx, 0.0050, &[(0.2060, 0.0790)]); }
    a.add(plate(&rrect(0.1100, 0.0620, 0.0270, 0.0290, 0.0040, 2), &[rrect(0.1100, 0.0620, 0.0180, 0.0190, 0.0, 1)], 0.0060, 0.0012).go(hx, 0.0, 0.0).pt(LOWER)); a.add(plate(&rrect(0.1100, 0.0620, 0.0150, 0.0160, 0.0025, 2), &[], 0.0052, 0.0012).go(hx, 0.0, 0.0).pt(BLACK)); for i in 0..3 { a.add(block(0.0020, 0.0016, 0.0110, 0.0).go(hx + 0.0028, 0.0575 + 0.0045 * i as f32, 0.1100).pt(BLACK)); }
    a.add(plate(&rnd(&[(0.0930, 0.0530, 0.002), (0.1120, 0.0530, 0.002), (0.1120, 0.0610, 0.0), (0.1330, 0.0610, 0.002), (0.1330, 0.0665, 0.002), (0.0930, 0.0665, 0.002)], 2), &[], 0.0070, 0.0014).go(-hx, 0.0, 0.0).pt(BLACK)); a.add(plate(&rnd(&[(0.0955, 0.0720, 0.002), (0.1035, 0.0720, 0.002), (0.1040, 0.0900, 0.0), (0.1060, 0.1010, 0.004), (0.0930, 0.1010, 0.004), (0.0950, 0.0900, 0.0)], 2), &[], 0.0060, 0.0014).go(-hx - 0.0040, 0.0, 0.0).pt(BLACK));
    grip_a(a);
}
/// Pistol grip: slim neck, flat textured flanks, finger shelf in front, ribbed back strap with a clear edge, flared foot.
fn grip_a(a: &mut Asm) {
    let at = |t: f32| g(0.0, 0.0420 - 0.0920 * t, 0.0190 - 0.0390 * t); let v = vec3(0.0, -0.27, -1.0); let n = v.normalize();
    a.add(grip(&[(at(0.0), 0.0142, 0.0205), (at(0.16), 0.0138, 0.0198), (at(0.40), 0.0152, 0.0212), (at(0.70), 0.0162, 0.0232), (at(0.93), 0.0166, 0.0272), (at(1.0), 0.0172, 0.0288)], v, 4.6, 20).pt(LOWER));
    let q = |t: f32, d: f32| { let p = at(t) + n * d; vec2(-p.z, p.y) }; a.add(plate(&[q(0.36, 0.0170), q(0.40, 0.0236), q(0.47, 0.0325), q(0.53, 0.0322), q(0.56, 0.0235), q(0.61, 0.0190)], &[], 0.0225, 0.0045).pt(LOWER));
    // raised flank panels cut by raked grooves
    for i in 0..11 { let t = 0.27 + 0.057 * i as f32; let (d0, d1) = (-0.0118 - 0.0055 * t, 0.0100 + 0.0040 * t); let w = 0.0014 + 2.0 * if t < 0.40 { lerp(0.0138, 0.0152, (t - 0.16) / 0.24) } else { lerp(0.0152, 0.0165, (t - 0.40) / 0.45) }; a.add(plate(&[q(t, d0), q(t, d1), q(t + 0.036, d1), q(t + 0.036, d0)], &[], w, 0.0007).pt(LOWER)); }
    let strap = |t: f32| lerp(0.0198, 0.0282, smoothstep(0.25, 1.0, t)); let k: Vec<f32> = (0..=6).map(|i| 0.10 + 0.86 * i as f32 / 6.0).collect(); let mut o: Vec<Vec2> = k.iter().map(|t| q(*t, -strap(*t) - 0.0012)).collect(); o.extend(k.iter().rev().map(|t| q(*t, -strap(*t) + 0.0040))); a.add(plate(&o, &[], 0.0190, 0.0010).pt(LOWER));
    for i in 0..9 { let t = 0.20 + 0.078 * i as f32; let d = -strap(t) - 0.0010; a.add(plate(&[q(t, d), q(t, d - 0.0011), q(t + 0.036, d - 0.0011), q(t + 0.036, d)], &[], 0.0130, 0.0).pt(LOWER)); }
}
/// Folding stock: dark rear plate, hinge with a dark pin on the right, body with the cheek piece, sliding boot-shaped butt with rubber pad.
fn stock(a: &mut Asm) {
    a.add(plate(&rnd(&[(-0.0540, 0.0600, 0.002), (-0.0340, 0.0570, 0.0), (-0.0340, 0.1510, 0.0), (-0.0480, 0.1510, 0.003), (-0.0540, 0.1420, 0.0)], 2), &[], 0.0380, 0.0015).pt(BLACK));
    let hx = HW + 0.0036; a.add(plate(&rrect(-0.0580, 0.0925, 0.0120, 0.0740, 0.002, 1), &[], 0.0080, 0.0016).go(HW - 0.0010, 0.0, 0.0).pt(STOCK)); a.add(rod(0.0042, 0.0860, 0.0008, 10).go(hx, 0.0495, -0.0480).pt(PIN));
    for y in [0.0635, 0.0925, 0.1215] { a.add(turn(&[(0.0, 0.0), (0.0066, 0.0), (0.0066, 0.0180), (0.0, 0.0180)], 0.0008, 10).go(hx, y - 0.0090, -0.0480).pt(STOCK)); a.add(block(0.0090, 0.0180, 0.0100, 0.0).go(hx - 0.0021, y, -0.0530).pt(STOCK)); }
    for y in [0.0760, 0.1210] { a.add(slab(&rrect(-0.0200, y, 0.0120, 0.0210, 0.0045, 2), &[rrect(-0.0212, y, 0.0050, 0.0130, 0.0, 1)], 0.0040, 0.0).go(0.0, 0.0, -0.0400).pt(BLACK)); }
    let taper = |p: Vec3| vec3(p.x * lerp(0.84, 1.0, smoothstep(-0.200, -0.060, -p.z)) * lerp(1.0, 0.58, smoothstep(0.120, 0.150, p.y)), p.y, p.z);
    a.add(tessellate(plate(&rnd(&[(-0.0525, 0.0590, 0.0), (-0.1750, 0.0600, 0.004), (-0.2010, 0.1120, 0.0), (-0.2010, 0.1190, 0.0), (-0.0525, 0.1190, 0.0)], 2), &[], 0.0385, 0.0040), 0.05).warp(taper).pt(STOCK));
    a.add(tessellate(plate(&rnd(&[(-0.0525, 0.1165, 0.0), (-0.2010, 0.1165, 0.0), (-0.2010, 0.1290, 0.004), (-0.1530, 0.1375, 0.020), (-0.1000, 0.1440, 0.020), (-0.0600, 0.1465, 0.006), (-0.0525, 0.1430, 0.002)], 3), &[], 0.0405, 0.0045), 0.05).warp(taper).pt(STOCK));
    // cheek height knob, folding latch button (left), screws
    for s in [1.0, -1.0] { a.add(rod(0.0062, 0.0040, 0.0010, 14).rz(-s * FRAC_PI_2).go(s * 0.0160, 0.1115, -0.1840).pt(PIN)); heads(a, s, 0.0160, 0.0032, &[(-0.2330, 0.0480)]); } a.add(plate(&rrect(-0.0740, 0.1050, 0.0200, 0.0200, 0.005, 3), &[], 0.0050, 0.0014).go(-0.0186, 0.0, 0.0).pt(BLACK)); heads(a, 1.0, 0.0190, 0.0032, &[(-0.0720, 0.1080)]); heads(a, 1.0, 0.0172, 0.0030, &[(-0.1600, 0.0720)]);
    a.add(plate(&rnd(&[(-0.1760, 0.1215, 0.0), (-0.2420, 0.1215, 0.0), (-0.2420, -0.0210, 0.0), (-0.2240, -0.0170, 0.010), (-0.1960, 0.0370, 0.006), (-0.1780, 0.0620, 0.004)], 3), &[rrect(-0.2200, 0.1085, 0.0320, 0.0050, 0.0015, 1)], 0.0320, 0.0030).pt(STOCK));
    // length lever in its frame, finger ribs under the butt
    a.add(plate(&rrect(-0.2190, 0.0770, 0.0300, 0.0210, 0.0040, 2), &[], 0.0344, 0.0012).pt(STOCK)); a.add(plate(&rrect(-0.2190, 0.0770, 0.0230, 0.0140, 0.0020, 1), &[], 0.0354, 0.0).pt(VOID)); a.add(plate(&rrect(-0.2175, 0.0770, 0.0150, 0.0110, 0.0020, 2), &[], 0.0374, 0.0012).pt(BLACK));
    for i in 0..8 { let t = (i as f32 + 0.6) / 8.0; let (f, y) = (lerp(-0.1835, -0.2215, t), lerp(0.0560, -0.0130, t)); a.add(block(0.0310, 0.0062, 0.0095, 0.0).rx(-0.50).go(0.0, y + 0.0019, f - 0.0035).pt(STOCK)); }
    let arch = |p: Vec3| { let d = (p.y - 0.110).max(-0.007 - p.y).max(0.0) / 0.0225; vec3(p.x * (1.0 - d * d * 0.92).max(0.05).sqrt(), p.y, p.z) };
    a.add(tessellate(plate(&rnd(&[(-0.2400, 0.1285, 0.003), (-0.2630, 0.1305, 0.006), (-0.2590, 0.0760, 0.030), (-0.2595, 0.0200, 0.030), (-0.2645, -0.0270, 0.006), (-0.2400, -0.0260, 0.004)], 3), &[], 0.0440, 0.0050), 0.045).warp(arch).pt(PAD));
    for i in 0..10 { let y = 0.0080 + 0.0102 * i as f32; let f = -0.2597 - 0.0012 * ((y - 0.052) / 0.05).powi(2); a.add(block(0.0320, 0.0048, 0.0030, 0.0).go(0.0, y, f).pt(PAD)); }
}
/// Folding iron sights, raised: hooded post on the gas block, aperture tower at the rear of the rail. Both centres lie on the sight line.
/// Rear sight parts stay under 31 mm each, so the farthest LOD drops the whole sight instead of leaving a stump.
fn sights(a: &mut Asm) {
    a.add(block(0.0210, 0.0120, 0.0240, 0.0018).go(0.0, 0.1430, 0.4200).pt(RAIL)); a.add(rod(0.0042, 0.0260, 0.0008, 10).right().go(-0.0130, 0.1500, 0.4190).pt(PIN));
    a.add(plate(&rnd(&[(0.4120, 0.1470, 0.0), (0.4270, 0.1470, 0.0), (0.4255, 0.1650, 0.006), (0.4235, 0.1760, 0.006), (0.4270, 0.1840, 0.0), (0.4110, 0.1840, 0.0), (0.4135, 0.1700, 0.010)], 3), &[], 0.0135, 0.0018).pt(RAIL)); a.add(hoop(0.0080, 0.0102, 0.0170, 0.0008, 24).fwd().go(0.0, SIGHT, 0.4190).pt(RAIL)); a.add(block(0.0018, 0.0090, 0.0022, 0.0).go(0.0, SIGHT - 0.0050, 0.4190).pt(RAIL));
    let f = SIGHT_F; a.add(block(0.0170, 0.0120, 0.0220, 0.0018).go(0.0, 0.1560, f).pt(RAIL)); a.add(plate(&rnd(&[(f + 0.0100, 0.1505, 0.0), (f + 0.0290, 0.1505, 0.002), (f + 0.0270, 0.1560, 0.002), (f + 0.0100, 0.1610, 0.0)], 2), &[], 0.0170, 0.0015).pt(RAIL));
    for s in [1.0, -1.0] { a.add(slab(&ngon(0.0, 0.0, 0.0074, 10, 0.5), &[], 0.0070, 0.0008).ry(FRAC_PI_2).go(s * 0.0142, 0.1575, f).pt(RAIL)); heads(a, s, 0.0177, 0.0030, &[(f, 0.1575)]); a.add(block(0.0018, 0.0150, 0.0070, 0.0004).go(s * 0.0071, SIGHT - 0.0005, f).pt(RAIL)); }
    a.add(block(0.0130, 0.0160, 0.0100, 0.0014).go(0.0, 0.1680, f).pt(RAIL)); a.add(slab(&ngon(0.0, 0.0, 0.0072, 10, 0.5), &[], 0.0045, 0.0005).rx(FRAC_PI_2).go(0.0, 0.1780, f).pt(PIN)); a.add(hoop(0.0048, 0.0070, 0.0080, 0.0006, 32).fwd().go(0.0, SIGHT, f).pt(RAIL)); a.add(block(0.0110, 0.0080, 0.0070, 0.0010).go(0.0, SIGHT - 0.0090, f).pt(RAIL));
}
/// The real gun takes the charging handle on either side; here it is on the left, so that the hand that changed the magazine reaches it.
const HAND: f32 = -1.0;
/// Bolt carrier behind the port, 3 mm below the wall, with extractor and ejector cut; charging handle in its slot.
fn bolt(a: &mut Asm) {
    let x = HW - WALL - 0.0013; a.add(plate(&rrect(PORT.1 + 0.0010, PORT.0, PORT.2 + 0.0060, PORT.3 + 0.0020, 0.001, 1), &[], 0.0022, 0.0005).go(x, 0.0, 0.0).pt(BOLT));
    a.add(plate(&rrect(0.1690, PORT.0 + 0.0005, 0.0640, 0.0060, 0.0026, 2), &[], 0.0014, 0.0005).go(x + 0.0012, 0.0, 0.0).pt(BARE)); a.add(plate(&rrect(0.1240, PORT.0, 0.0060, 0.0130, 0.0, 1), &[], 0.0010, 0.0).go(x + 0.0009, 0.0, 0.0).pt(VOID)); a.add(rod(0.0022, 0.0010, 0.0002, 8).right().go(x + 0.0008, PORT.0, 0.1330).pt(BARE));
    // the strip that runs with the handle and shows through the slot
    a.add(plate(&rrect(0.2150, 0.1270, 0.0440, 0.0086, 0.001, 1), &[], 0.0016, 0.0004).go(HAND * (HW - WALL - 0.0012), 0.0, 0.0).pt(PARK));
    a.add(turn(&[(0.0, 0.0), (0.0034, 0.0), (0.0034, 0.0060), (0.0050, 0.0070), (0.0050, 0.0200), (0.0070, 0.0215), (0.0070, 0.0252), (0.0, 0.0252)], 0.0006, 11).rz(-HAND * FRAC_PI_2).go(HAND * (HW - 0.0050), 0.1270, 0.2390).pt(BLACK));
}
/// Straight steel box: pressed panels with grooves between them, bumper foot with a recessed triangle, feed lips and the two top rounds inside the well.
fn magazine(a: &mut Asm) {
    a.add(plate(&pts(&[(0.1095, -0.0600), (0.1905, -0.0525), (0.1900, 0.0710), (0.1095, 0.0710)]), &[], 0.0245, 0.0030).pt(BOX));
    for (f0, f1) in [(0.1125, 0.1235), (0.1275, 0.1475), (0.1515, 0.1700), (0.1740, 0.1875)] { let b = |f: f32| lerp(-0.0560, -0.0487, (f - 0.1095) / 0.081); a.add(plate(&rnd(&[(f0, b(f0), 0.002), (f1, b(f1), 0.002), (f1, 0.0600, 0.002), (f0, 0.0600, 0.002)], 1), &[], 0.0272, 0.0012).pt(BOX)); }
    a.add(plate(&rnd(&[(0.1075, -0.0680, 0.002), (0.1940, -0.0705, 0.003), (0.1940, -0.0470, 0.002), (0.1075, -0.0580, 0.002)], 2), &[rnd(&[(0.1270, -0.0634, 0.001), (0.1870, -0.0652, 0.002), (0.1870, -0.0555, 0.002), (0.1270, -0.0628, 0.0)], 2)], 0.0305, 0.0018).pt(BOX));
    // the triangle in the foot is a 3 mm recess with a wall behind it, not a hole
    a.add(plate(&pts(&[(0.1200, -0.0660), (0.1905, -0.0675), (0.1905, -0.0500), (0.1200, -0.0590)]), &[], 0.0245, 0.0).pt(BOX));
    for s in [1.0, -1.0] { a.add(plate(&pts(&[(0.1110, 0.0690), (0.1885, 0.0690), (0.1700, 0.0790), (0.1140, 0.0800)]), &[], 0.0014, 0.0).rz(s * 0.24).go(s * 0.0102, 0.0010, 0.0).pt(BOX));
        // 7.62 x 51: case 51 mm, 71 mm with the ball
        let p = g(s * 0.0044, if s > 0.0 { 0.0765 } else { 0.0690 }, 0.1135); a.add(turn(&[(0.0, 0.0), (0.0060, 0.0), (0.0060, 0.0014), (0.0053, 0.0018), (0.0060, 0.0030), (0.0058, 0.0390), (0.0043, 0.0440), (0.0043, 0.0510)], 0.0, 9).fwd().at(p).pt(CASE)); a.add(turn(&[(0.0, 0.0), (0.0039, 0.0), (0.0039, 0.0070), (0.0028, 0.0145), (0.0, 0.0204)], 0.0, 8).fwd().at(p - Vec3::Z * 0.0508).pt(BALL)); }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn near(m: &MeshData, p: Vec3) -> f32 { m.idx.chunks(3).flat_map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (0..=10).flat_map(move |i| (0..=10 - i).map(move |j| (a * i as f32 + b * j as f32 + c * (10 - i - j) as f32) / 10.0)) }).map(|q| q.distance(p)).fold(f32::MAX, f32::min) }
    /// Same rule as tests/sockets.rs (5 mm), for as long as no `ItemKind` points at this gun.
    #[test] fn sockets_on_geometry() { let m = build().0; let b = m.bounds(); assert!((b.0.z - S.muzzle.z).abs() < 0.002); for (n, p) in [("left_hand", S.left_hand), ("eject", S.eject), ("sight", S.sight)] { let d = near(&m, p); println!("battle_rifle {n} {:.1} mm", d * 1000.0); assert!(d < 0.005, "{n} {d}"); } }
    #[test] fn within_budget() { let l = lods(); println!("battle_rifle {:?}", l.iter().map(|l| l.0.tris()).collect::<Vec<_>>()); assert!((10_000..=15_000).contains(&l[0].0.tris())); assert!(l.windows(2).all(|w| w[1].0.tris() < w[0].0.tris())); }
    #[test] fn bolt_closes_the_port() { let [_, b, ..] = groups(); let (lo, hi) = b.1.0.bounds(); assert!(-lo.z >= PORT.1 + PORT.2 * 0.5 && -hi.z <= PORT.1 - PORT.2 * 0.5); }
}
