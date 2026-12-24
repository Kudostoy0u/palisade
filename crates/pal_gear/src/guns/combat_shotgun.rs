//! Fully automatic 12 gauge shotgun: one long straight polymer shell from butt to fore-end round a cast steel frame, two tall steel sight posts, a hooked
//! charging handle on top, an open steel bow from the grip foot to the magazine, and a 20-round drum that lies across the gun with its clear cover to the rear.
//! Real size: 966 mm overall, 457 mm barrel. Side outlines are in millimetres (forward, y, corner radius) from the palm.
use super::tactical_shotgun::{cast, digits, poly, slabbed, steps};
use super::*;
use pal_core::math::sdf::*;

const BORE: f32 = 0.1000; const MUZZLE: f32 = 0.6760; const SIGHT: f32 = 0.2090; const SIGHT_F: f32 = 0.0050;
/// Half width of the shell: an estimate from the parts inside it (gas tube 29.5 mm, sheet steel receiver, polymer wall); no top view was found.
const HX: f32 = 0.0250;
/// Ejection port (forward, y, length, height); the shell is bevelled away round it.
const PORT: (f32, f32, f32, f32) = (0.1370, 0.1080, 0.0850, 0.0290);
/// Drum: middle of the black case (forward, y), radius, thickness of the case and of the clear cover behind it, lean of the well.
const DRUM: (f32, f32) = (0.1620, -0.0290); const DRUM_R: f32 = 0.0880; const CASE: f32 = 0.0660; const COVER: f32 = 0.0140; const LEAN: f32 = 0.055;
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, 0.0708, 0.3200), eject: g(0.0212, PORT.1, PORT.0), mag: g(0.0, DRUM.1, DRUM.0), sight: g(0.0, SIGHT, SIGHT_F) };

// Shared finishes of docs/ART_BIBLE.md section 7: 1 dark steel, 2 grey steel (drum cover), 3 bare steel (worn rail of the bolt), 4 black polymer, 8 rubber, 9 brass, 10 shell hull.
const STEEL: Pt = pt(Mat::MetalPainted, 0x42464B, 0.16); const GREY: Pt = pt(Mat::MetalPainted, 0x54585C, 0.12); const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.30); const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.14);
const RUBBER: Pt = pt(Mat::Rubber, 0x282A2C, 0.0); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.0); const HULL: Pt = pt(Mat::Plastic, 0x9A2A24, 0.0);

type Out = &'static [(f32, f32, f32)];
const SHELL: Out = &[(-262.0, 146.0, 0.0), (-40.0, 151.0, 60.0), (250.0, 152.0, 60.0), (477.0, 151.0, 2.0), (485.0, 144.0, 2.0), (485.0, 87.0, 2.0), (477.0, 79.0, 3.0), (300.0, 70.0, 60.0), (191.0, 61.0, 2.0), (191.0, 58.0, 1.0), (118.0, 58.0, 1.0), (118.0, 41.5, 2.0),
    (58.0, 41.0, 7.0), (47.0, 30.0, 8.0), (45.0, 19.0, 6.0), (49.0, 7.0, 3.0), (45.0, 3.0, 2.0), (37.0, 1.0, 5.0), (22.0, -24.0, 30.0), (11.0, -50.0, 20.0), (10.0, -69.0, 6.0), (17.0, -79.0, 3.0), (13.0, -83.0, 3.0), (-14.0, -78.5, 6.0), (-37.0, -72.0, 7.0), (-43.0, -60.0, 8.0), (-36.0, -28.0, 30.0), (-20.0, 3.0, 24.0), (-6.0, 18.0, 14.0), (-5.0, 38.0, 16.0), (-22.0, 63.0, 22.0), (-55.0, 63.0, 20.0), (-262.0, 9.0, 0.0)];
const BUTT: Out = &[(-250.0, 148.8, 0.0), (-285.0, 148.5, 6.0), (-291.0, 139.0, 9.0), (-291.0, 90.0, 60.0), (-286.0, 12.0, 8.0), (-279.0, 3.0, 4.0), (-250.0, 10.0, 0.0)];
const TRIGGER: Out = &[(52.0, 44.0, 0.0), (55.0, 32.0, 6.0), (57.5, 20.0, 10.0), (67.0, 8.5, 1.0), (69.0, 10.0, 1.0), (64.0, 22.0, 10.0), (63.5, 34.0, 6.0), (66.0, 44.0, 0.0)];
const HOOK: Out = &[(212.0, 151.0, 0.0), (213.0, 154.5, 1.0), (221.0, 157.0, 5.0), (230.0, 171.0, 14.0), (244.5, 182.5, 1.5), (242.5, 170.0, 10.0), (251.0, 154.5, 3.0), (252.0, 151.0, 0.0)];
const FRONT_POST: Out = &[(456.0, 148.0, 0.0), (459.0, 164.0, 2.0), (469.5, 205.0, 4.0), (481.5, 207.0, 3.0), (482.5, 148.0, 0.0)];
const FRONT_GAP: Out = &[(464.5, 166.0, 1.5), (472.5, 198.0, 1.5), (478.0, 199.0, 1.5), (478.0, 166.0, 1.5)];
const REAR_POST: Out = &[(-38.0, 150.0, 0.0), (-36.0, 153.5, 2.0), (-20.0, 158.0, 4.0), (-3.0, 219.0, 6.0), (4.0, 226.0, 5.0), (13.0, 224.0, 5.0), (16.0, 212.0, 6.0), (17.5, 150.0, 0.0)];
const REAR_GAP: Out = &[(-8.5, 164.5, 3.0), (1.5, 199.0, 3.0), (8.0, 199.0, 2.5), (8.8, 164.5, 2.5)];
fn mm(o: Out, n: u32) -> Vec<Vec2> { rnd(&o.iter().map(|p| (p.0 * 0.001, p.1 * 0.001, p.2 * 0.001)).collect::<Vec<_>>(), n) }

pub fn build() -> Built { finish(asm()) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Parts sorted by what moves, all in gun space at rest with the bolt closed. The real gun fires from an open bolt: ready to fire, the bolt waits
/// `BOLT_TRAVEL` further back and the port is open. The handle stands still while firing.
pub fn groups() -> [(&'static str, Asm); 5] { parts(true) }
/// `fine` adds pins, plates, cartridge heads and the serial number; the far LODs do without them.
fn parts(fine: bool) -> [(&'static str, Asm); 5] {
    let (mut a, mut b, mut h, mut t, mut m) = (Asm::default(), Asm::default(), Asm::default(), Asm::default(), Asm::default());
    a.add(shell()); a.add(butt()); front(&mut a); sights(&mut a); bow(&mut a); if fine { small(&mut a); }
    bolt(&mut b); h.add(plate(&mm(HOOK, 3), &[], 0.0080, 0.0014).pt(STEEL)); t.add(plate(&mm(TRIGGER, 3), &[], 0.0090, 0.0018).pt(STEEL)); drum(&mut m, fine);
    [("body", a), ("bolt", b), ("handle", h), ("trigger", t), ("mag", m)]
}
pub const BOLT_TRAVEL: f32 = 0.105; pub const HANDLE_TRAVEL: f32 = 0.105;
pub const TRIGGER_PIVOT: Vec3 = g(0.0, 0.0420, 0.0590); pub const TRIGGER_PULL: f32 = 0.20;
/// Direction in which the drum leaves the well: down, a little forward (`LEAN`).
const MAG_OUT: Vec3 = g(0.0, -0.998_488, 0.054_972);
pub const PARTS: &[Part] = &[
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: S.eject, axis: Vec3::Z, travel: BOLT_TRAVEL, hand: None },
    Part { name: "handle", motion: Motion::Slide, moves: Moves::Reload, pivot: g(0.0, 0.1700, 0.2370), axis: Vec3::Z, travel: HANDLE_TRAVEL, hand: Some(g(-0.0040, 0.1700, 0.2370)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: TRIGGER_PIVOT, axis: Vec3::NEG_X, travel: TRIGGER_PULL, hand: None },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: MAG_OUT, travel: 0.20, hand: Some(g(-DRUM_R, DRUM.1, DRUM.0)) },
];
/// Own LOD chain: drum, both sights and the bow have to stay.
pub fn lods() -> Vec<(MeshData, f32)> { let mut a = Asm::default(); for (_, g) in parts(false) { a.add(g.0); } steps(build().0, &a.0, (0.0110, 0.00080), (0.0300, 0.00350)) }

fn shell() -> MeshData {
    let o = mm(SHELL, 4);
    let palm = rnd(&[(0.0300, -0.0040, 0.003), (0.0180, -0.0260, 0.02), (0.0065, -0.0500, 0.01), (0.0060, -0.0660, 0.003), (-0.0190, -0.0620, 0.003), (-0.0130, -0.0300, 0.02), (0.0030, -0.0040, 0.003)], 2);
    cast("combat shell", vec3(-0.029, -0.087, -0.265), vec3(0.029, 0.156, 0.489), 0.0016, 0.00022, |x, y, f| { let q = vec2(f, y); let ax = x.abs();
        let hand = smoothstep(0.052, 0.022, y + 0.10 * (f + 0.02).min(0.0)) * smoothstep(-0.075, -0.045, f);
        let hx = lerp(HX - 0.0030 * smoothstep(-0.080, -0.250, f), 0.0165 + 0.0020 * smoothstep(-0.055, -0.080, y), hand); let mut d = slabbed(poly(q, &o), x, hx, lerp(0.0085, 0.0120, hand));
        d = ss(d, poly(q, &palm).max(hx - 0.0011 - ax), 0.0006); // textured grip sides
        let cavity = rbox(vec3(x, y, f), vec3(0.0, 0.1060, 0.0900), vec3(0.0205, 0.0190, 0.1080), 0.004); d = ss(d, cavity, 0.0010);
        let port = rbox(vec3(f, y, 0.0), vec3(PORT.0, PORT.1, 0.0), vec3(PORT.2 * 0.5, PORT.3 * 0.5, 1.0), 0.004) - (x - 0.0205).clamp(0.0, 0.0100); d = ss(d, port.max(0.008 - x), 0.0010);
        d = ss(d, rbox(vec3(x, y, f), vec3(0.0, 0.0600, 0.1545), vec3(0.0208, 0.0350, 0.0350), 0.002), 0.0008); // magazine well
        ss(d, rbox(vec3(x, y, f), vec3(0.0, 0.1500, 0.1900), vec3(0.0050, 0.0120, 0.0640), 0.003), 0.0006) * 0.9 }).pt(BLACK)
}
/// Rubber pad: domed at the back, cut off straight where it meets the shell, standing out by the same small step all round.
fn butt() -> MeshData { let o = mm(BUTT, 4); cast("combat butt", vec3(-0.027, 0.0, -0.294), vec3(0.027, 0.152, -0.255), 0.0014, 0.00025, |x, y, f| slabbed(poly(vec2(f, y), &o), x, 0.0236, 0.0075).max(f + 0.2585)).pt(RUBBER) }
/// Pins and plates in the shell, all seen on photos of the real gun. OUR OWN: the serial number; the plain round joints of the bow are simplified.
fn small(a: &mut Asm) {
    let pin = |x: f32, y: f32, f: f32, r: f32, h: f32| turn(&[(0.0, 0.0), (r, 0.0), (r, h * 0.6), (r * 0.7, h), (0.0, h)], 0.0, 12).rz(-x.signum() * std::f32::consts::FRAC_PI_2).go(x, y, f).pt(STEEL);
    for s in [-1.0f32, 1.0] { a.add(pin(s * (HX - 0.0004), 0.1160, 0.4720, 0.0070, 0.0030)); a.add(pin(s * (HX + 0.0010), 0.1135, 0.2125, 0.0032, 0.0022)); }
    // takedown plate with its keyhole, through both halves behind the front panels
    a.add(plate(&rrect(0.2210, 0.1135, 0.0270, 0.0110, 0.0045, 3), &[rrect(0.2255, 0.1135, 0.0110, 0.0040, 0.0018, 2)], HX * 2.0 + 0.0030, 0.0008).pt(STEEL));
    // outline of the textured front panels, one line on both sides
    let line = |i: f32| rnd(&[(0.2430 + i, 0.0880 + i, 0.006 - i), (0.4240 - i, 0.0980 + i, 0.006 - i), (0.4240 - i, 0.1320 - i, 0.006 - i), (0.2430 + i, 0.1340 - i, 0.006 - i)], 3); a.add(plate(&line(0.0), &[line(0.0013)], HX * 2.0 + 0.0004, 0.0).pt(RUBBER));
    // safety on the left above the trigger: plate, hub, lever, two rivets
    let x = -(HX + 0.0003); a.add(plate(&rrect(0.0430, 0.0690, 0.0280, 0.0270, 0.0045, 3), &[], 0.0030, 0.0008).go(x, 0.0, 0.0).pt(STEEL)); a.add(pin(x - 0.0012, 0.0710, 0.0440, 0.0075, 0.0026)); a.add(plate(&rnd(&[(0.0410, 0.0740, 0.001), (0.0560, 0.0640, 0.002), (0.0530, 0.0600, 0.002), (0.0390, 0.0690, 0.001)], 2), &[], 0.0040, 0.0008).go(x - 0.0045, 0.0, 0.0).pt(STEEL));
    for (f, y) in [(0.0335, 0.0600), (0.0335, 0.0780)] { a.add(pin(x - 0.0012, y, f, 0.0024, 0.0012)); }
    // seam of the two shell halves along the spine: dark strips 0.15 mm proud
    for p in [&[(-0.2550, 0.1463), (-0.0450, 0.1510)][..], &[(0.0240, 0.1514), (0.1230, 0.1518)][..], &[(0.2570, 0.1521), (0.4530, 0.1513)][..]] { let (u, v) = (p[0], p[1]); a.add(plate(&pts(&[(u.0, u.1 - 0.0020), (v.0, v.1 - 0.0020), v, u]), &[], 0.0013, 0.0).pt(RUBBER)); }
    // sling slot at the butt, right side
    a.add(plate(&rrect(-0.2480, 0.0870, 0.0210, 0.0085, 0.0040, 3), &[rrect(-0.2480, 0.0870, 0.0150, 0.0036, 0.0016, 2)], 0.0030, 0.0008).go(HX - 0.0030, 0.0, 0.0).pt(STEEL));
    a.add(digits(HX + 0.00015, vec2(0.0560, 0.0850), &[4, 0, 7, 1, 1, 4]).pt(BARE));
}
/// Steel front plate with the gas tube nose, and the barrel.
fn front(a: &mut Asm) {
    a.add(plate(&rrect(0.4850, 0.1135, 0.0050, 0.0530, 0.001, 1), &[], 0.0420, 0.0012).pt(STEEL));
    a.add(turn(&[(0.0, 0.0), (0.0074, 0.0), (0.0074, 0.0040), (0.0020, 0.0130), (0.0, 0.0130)], 0.0008, 16).fwd().go(0.0, 0.1320, 0.4865).pt(STEEL));
    let l = MUZZLE - 0.4800; let r = 0.0121;
    a.add(turn(&[(0.0, 0.0), (0.0155, 0.0), (0.0155, 0.0110), (r, 0.0145), (r, l - 0.0268), (r - 0.0010, l - 0.0262), (r - 0.0010, l - 0.0240), (r, l - 0.0234), (r, l), (0.0094, l), (0.0094, l - 0.0700), (0.0, l - 0.0700)], 0.0007, 26).fwd().go(0.0, BORE, 0.4800).pt(STEEL));
    a.add(turn(&[(0.0094, 0.0), (0.0089, 0.0), (0.0089, -0.0600), (0.0, -0.0600)], 0.0, 26).both().fwd().go(0.0, BORE, MUZZLE - 0.0025).pt(RUBBER));
}
fn sights(a: &mut Asm) {
    // front: open sheet steel frame with the blade between its cheeks
    let (o, h) = (mm(FRONT_POST, 3), mm(FRONT_GAP, 2)); for s in [-1.0f32, 1.0] { a.add(plate(&o, std::slice::from_ref(&h), 0.0032, 0.0007).go(s * 0.0072, 0.0, 0.0).pt(STEEL)); }
    a.add(plate(&rrect(0.4805, 0.1720, 0.0030, 0.0440, 0.0, 1), &[], 0.0150, 0.0006).pt(STEEL)); a.add(plate(&rrect(0.4740, SIGHT - 0.0090, 0.0060, 0.0200, 0.001, 1), &[], 0.0030, 0.0005).pt(STEEL));
    // rear: frame with a front upright and a raked leg, ring across the top, foot let into the shell
    let (o, h) = (mm(REAR_POST, 3), mm(REAR_GAP, 2)); for s in [-1.0f32, 1.0] { a.add(plate(&o, std::slice::from_ref(&h), 0.0032, 0.0007).go(s * 0.0092, 0.0, 0.0).pt(STEEL)); }
    a.add(hoop(0.0036, 0.0078, 0.0060, 0.0008, 18).fwd().go(0.0, SIGHT, SIGHT_F).pt(STEEL)); for s in [-1.0f32, 1.0] { a.add(block(0.0050, 0.0050, 0.0050, 0.0008).go(s * 0.0082, SIGHT, SIGHT_F).pt(STEEL)); }
    a.add(plate(&rnd(&[(-0.0420, 0.1485, 0.0), (-0.0400, 0.1545, 0.002), (-0.0200, 0.1625, 0.004), (0.0190, 0.1625, 0.002), (0.0215, 0.1485, 0.0)], 2), &[], 0.0170, 0.0010).pt(STEEL));
}
/// Open steel frame: trigger bar, upright behind the drum, folding strap from the grip foot.
fn bow(a: &mut Asm) {
    let bar = |p: &[(f32, f32)], w: f32| plate(&pts(p), &[], w, 0.0012).pt(STEEL);
    a.add(bar(&[(0.0410, 0.0022), (0.1080, 0.0027), (0.1080, 0.0088), (0.0410, 0.0083)], 0.0120)); a.add(bar(&[(0.1010, 0.0450), (0.1076, 0.0450), (0.1151, -0.1000), (0.1085, -0.1000)], 0.0140));
    a.add(plate(&rnd(&[(0.0710, 0.0060, 0.0), (0.0840, 0.0060, 0.0), (0.0840, -0.0110, 0.005), (0.0710, -0.0110, 0.005)], 2), &[], 0.0110, 0.0014).pt(STEEL));
    // joints: lug under the receiver, corner where the bar meets the upright, knuckle at the foot, hinge at the grip with its thumb screw
    a.add(bar(&[(0.0975, 0.0430), (0.1110, 0.0430), (0.1110, 0.0355), (0.0975, 0.0355)], 0.0170)); a.add(bar(&[(0.0990, 0.0102), (0.1105, 0.0102), (0.1112, 0.0006), (0.0990, 0.0006)], 0.0155));
    let across = std::f32::consts::FRAC_PI_2; a.add(rod(0.0055, 0.0170, 0.0010, 14).rz(across).go(0.0085, -0.1010, 0.1112).pt(STEEL)); a.add(rod(0.0056, 0.0170, 0.0010, 14).rz(across).go(0.0085, -0.0815, -0.0080).pt(STEEL)); a.add(rod(0.0052, 0.0080, 0.0010, 12).go(0.0, -0.0850, 0.0290).pt(STEEL));
    a.add(plate(&rnd(&[(-0.0130, -0.0770, 0.002), (0.0140, -0.0805, 0.004), (0.1130, -0.0970, 0.003), (0.1130, -0.1050, 0.003), (0.0520, -0.1070, 0.008), (-0.0110, -0.0860, 0.003)], 2), &[rnd(&[(0.0240, -0.0880, 0.001), (0.0960, -0.0995, 0.001), (0.0960, -0.1008, 0.001), (0.0540, -0.1018, 0.002)], 1)], 0.0125, 0.0012).pt(STEEL));
}
/// Long dark bolt, 5 mm below the wall and 2.5 mm short of the front edge of the port: carrier with a step above, worn guide rail, extractor claw in its slot.
fn bolt(a: &mut Asm) {
    let (f, y) = (PORT.0 - 0.0070, PORT.1); let bar = |cf: f32, cy: f32, w: f32, h: f32, x: f32, p: Pt| plate(&rrect(f + cf, y + cy, w, h, 0.0010, 1), &[], x, 0.0008).pt(p);
    a.add(plate(&rrect(f, y, 0.0940, 0.0330, 0.002, 2), &[], 0.0350, 0.0020).pt(STEEL));
    a.add(plate(&rnd(&[(f - 0.0465, y + 0.0020, 0.001), (f + 0.0270, y + 0.0020, 0.001), (f + 0.0270, y + 0.0095, 0.001), (f - 0.0130, y + 0.0150, 0.001), (f - 0.0465, y + 0.0150, 0.001)], 1), &[], 0.0396, 0.0010).pt(STEEL));
    a.add(bar(0.0010, -0.0020, 0.0910, 0.0040, 0.0402, BARE)); a.add(bar(-0.0150, -0.0112, 0.0620, 0.0110, 0.0372, STEEL)); a.add(bar(0.0, -0.0158, 0.0930, 0.0030, 0.0406, RUBBER)); a.add(bar(-0.0060, 0.0085, 0.0095, 0.0048, 0.0404, STEEL));
    a.add(bar(0.0325, -0.0088, 0.0280, 0.0082, 0.0374, RUBBER)); a.add(bar(0.0355, -0.0088, 0.0220, 0.0044, 0.0402, STEEL));
}
/// The drum stands across the gun: smooth black case in front; at the rear the rim of its clear cover, the steel plate with six holes, the cartridge
/// heads round the edge and the upright latch bar. The clear pane itself is left out: seen from the shoulder it would only cost a second pass.
fn drum(a: &mut Asm, fine: bool) {
    let (f, y) = DRUM; let f0 = f - CASE * 0.5; let lean = |m: MeshData| m.warp(|p| vec3(p.x, p.y, p.z + LEAN * (p.y - 0.060))); let r = DRUM_R; let round = |k: f32, n: f32, c: f32| { let (s, q) = (k / n * std::f32::consts::TAU).sin_cos(); (c * q, y + c * s) };
    a.add(lean(turn(&[(0.0, 0.0), (r - 0.0065, 0.0), (r, 0.0), (r, CASE - 0.0060), (r - 0.0060, CASE), (r * 0.42, CASE), (r * 0.38, CASE - 0.0030), (0.0, CASE - 0.0030)], 0.0016, 48).fwd().go(0.0, y, f0)).pt(BLACK));
    a.add(lean(hoop(r - 0.0042, r + 0.0012, COVER, 0.0010, 48).fwd().go(0.0, y, f0 - COVER * 0.5)).pt(GREY)); a.add(lean(rod(r - 0.0040, 0.0020, 0.0, 40).fwd().go(0.0, y, f0 - 0.0020)).pt(STEEL));
    if fine {
        for k in 0..20 { let (cx, cy) = round(k as f32 + 0.5, 20.0, r - 0.0156); a.add(lean(slab(&ngon(cx, cy, 0.0107, 12, 0.0), &[], 0.0040, 0.0).go(0.0, 0.0, f0 - 0.0030)).pt(BRASS)); a.add(lean(slab(&ngon(cx, cy, 0.0030, 6, 0.0), &[], 0.0010, 0.0).go(0.0, 0.0, f0 - 0.0050)).pt(STEEL)); }
        for k in 0..6 { let (cx, cy) = round(k as f32, 6.0, 0.0390); a.add(lean(slab(&ngon(cx, cy, 0.0125, 14, 0.0), &[], 0.0008, 0.0).go(0.0, 0.0, f0 - 0.0020)).pt(RUBBER)); }
        a.add(lean(hoop(0.0100, 0.0190, 0.0040, 0.0008, 18).fwd().go(0.0, y, f0 - 0.0030)).pt(GREY));
    } else { a.add(lean(hoop(r - 0.0215, r - 0.0095, 0.0040, 0.0, 20).fwd().go(0.0, y, f0 - 0.0030)).pt(BRASS)); }
    a.add(lean(block(0.0230, 0.1660, 0.0036, 0.0008).go(0.0, y, f0 - COVER + 0.0030)).pt(GREY)); for s in [-1.0f32, 1.0] { a.add(lean(block(0.0034, 0.1660, 0.0100, 0.0008).go(s * 0.0105, y, f0 - COVER + 0.0030)).pt(GREY)); }
    // tower into the well, one cartridge on top
    a.add(lean(plate(&rrect(f - 0.0065, 0.0600, 0.0680, 0.0480, 0.002, 1), &[], 0.0400, 0.0020)).pt(BLACK));
    a.add(turn(&[(0.0, 0.0), (0.0112, 0.0), (0.0112, 0.0016), (0.0102, 0.0024), (0.0102, 0.0150), (0.0, 0.0150)], 0.0004, 16).fwd().go(0.0, 0.0785, f - 0.0380).pt(BRASS)); a.add(rod(0.0099, 0.0480, 0.0010, 16).fwd().go(0.0, 0.0785, f - 0.0232).pt(HULL));
}

#[cfg(test)]
mod tests {
    use super::super::tactical_shotgun::tests::{check, close, sheet};
    use super::*;
    #[test]
    #[ignore = "measures the finished gun, run by its maker"]
    fn combat_in_order() { check("combat", &lods(), &S) }
    /// `cargo test --release -p pal_gear --lib combat_picture -- --ignored`
    #[test]
    #[ignore = "writes shots/pal_gear/combat_shotgun_*.png"]
    fn combat_picture() {
        for (n, g) in groups() { println!("body-part {n} {} tris", g.0.tris()) }
        let m = build().0; sheet(&m, "combat_shotgun_shape", 1.24);
        for (i, q) in lods().iter().enumerate().skip(1) { close(&q.0, &format!("combat_shotgun_lod{i}"), &[(vec3(1.0, 0.15, -0.2), g(0.0, 0.05, 0.19), 4.4), (vec3(-0.6, 0.3, 1.0), g(0.0, 0.04, 0.10), 2.2)]); }
        let mut o = Asm::default(); for (n, q) in groups() { o.add(match PARTS.iter().find(|p| p.name == n) { Some(p) if p.motion == Motion::Turn => { let r = Quat::from_axis_angle(p.axis, p.travel); q.0.map(|v| { let w = p.pivot + r * (v.p() - p.pivot); v.pos = w.to_array(); }) } Some(p) => q.0.at(p.axis * p.travel * if n == "mag" { 0.6 } else { 1.0 }), None => q.0 }); }
        let o = finish(o).0; close(&o, "combat_shotgun_moved", &[(vec3(1.0, 0.25, -0.25), g(0.0, 0.04, 0.14), 2.3), (vec3(-0.6, 0.5, 1.0), g(0.0, 0.04, 0.16), 2.3)]);
        close(&m, "combat_shotgun_near", &[(vec3(1.0, 0.25, -0.25), g(0.0, 0.07, 0.14), 1.7), (vec3(0.7, 0.2, -1.0), g(0.0, 0.10, 0.45), 1.7), (vec3(-1.0, 0.1, -0.35), g(0.0, 0.06, 0.12), 1.9), (vec3(0.6, 0.15, 1.0), g(0.0, 0.03, 0.05), 1.8), (vec3(0.45, 0.35, 1.0), g(0.0, 0.18, 0.02), 1.0), (vec3(0.8, 0.5, 1.0), g(0.0, 0.07, -0.18), 1.6), (vec3(1.0, 0.1, 0.1), g(0.0, 0.105, 0.16), 0.9), (vec3(-0.7, -0.5, 0.6), g(0.0, -0.03, 0.06), 1.4)]);
    }
}
