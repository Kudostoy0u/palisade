//! Heavy combat shotgun: slotted heat shield over the barrel, thick ribbed pump fore-end, tube magazine almost as long as the barrel, squared receiver
//! with pistol grip, folding metal stock (shown extended) with an arm hook.
//! Size, layout and working parts follow the gun type. Our own drawing: heat shield slots, fore-end ribs, front panel
//! and pins, stock cut-outs, latch, pad and arm hook, grip, rear sight, receiver seam, bolt release, take-down lever, safety, barrel clamp.
use super::*;
/// Bore and magazine tube heights; front of the receiver and muzzle face: the barrel is 0.546 m long. Rear end of the stock: 1.041 m behind the muzzle.
const BORE: f32 = 0.112; const TUBE: f32 = 0.079; const FRONT: f32 = 0.230; const MUZZLE: f32 = FRONT + 0.546; const BUTT: f32 = MUZZLE - 1.041;
/// Barrel and tube radius; half widths of receiver and heat shield (GUESS: no top or front view found); pump from, to.
const BR: f32 = 0.0118; const TR: f32 = 0.0140; const HW: f32 = 0.0195; const SW: f32 = 0.0225; const PUMP: (f32, f32) = (0.312, 0.582);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, 0.0400, 0.430), eject: g(HW, 0.104, 0.150), mag: g(0.0, 0.0610, 0.180), sight: g(0.0, 0.1420, 0.060) };
/// The stock folds up and forward about the sideways axis through this point.
pub const HINGE: Vec3 = g(0.0, 0.1000, 0.004);
/// The arm hook turns about the sideways axis through this point, in the butt plate; the trigger blade about the other one.
pub const HOOK_PIN: Vec3 = g(0.0, -0.0430, BUTT + 0.0110); pub const TRIGGER_PIN: Vec3 = g(0.0, 0.0560, 0.0800);
/// Backward travel of the pump, and of the bolt behind the ejection port.
pub const PUMP_TRAVEL: f32 = 0.078; pub const BOLT_TRAVEL: f32 = 0.048;
/// Cocking handle: height, forward. It runs inside the port, which limits the travel.
const HANDLE: (f32, f32) = (0.1020, 0.1680);

/// Finishes of docs/ART_BIBLE.md section 7, by number: 1 dark steel, 2 grey steel, 3 bare steel, 4 black polymer, 8 rubber, 9 brass.
const DARK: Pt = pt(Mat::GunMetal, 0x42464B, 0.20); const GREY: Pt = pt(Mat::GunMetal, 0x54585C, 0.20); const SLIDE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.20);
const POLY: Pt = pt(Mat::GunPolymer, 0x303235, 0.16); const PAD: Pt = pt(Mat::Rubber, 0x282A2C, 0.10); const CASE: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.20); const HULL: Pt = pt(Mat::Plastic, 0x9A2A24, 0.10);

pub fn build() -> Built { finish(asm()) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Own LOD chain: the simplifier's error and the smallest part kept are tuned for this gun (see the test).
pub fn lods() -> Vec<(MeshData, f32)> {
    let m = build().0; let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let (d0, d1, d2) = ((r * 14.0).max(12.0), (r * 40.0).max(35.0), (r * 160.0).clamp(60.0, 1600.0));
    let (l1, l2) = (reduce(&m, LOD1.0, LOD1.1), reduce(&m, LOD2.0, LOD2.1)); vec![(m, d0), (l1, d1), (l2, d2)]
}
const LOD1: (f32, f32) = (0.0140, 0.0014); const LOD2: (f32, f32) = (0.0600, 0.0040);
/// What moves with a shot or a reload; slides go backwards.
pub const PARTS: &[Part] = &[
    Part { name: "pump", motion: Motion::Slide, moves: Moves::Both, pivot: g(0.0, 0.0750, (PUMP.0 + PUMP.1) * 0.5), axis: Vec3::Z, travel: PUMP_TRAVEL, hand: Some(g(-0.0264, 0.0750, 0.440)) },
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: g(HW - 0.0040, 0.104, 0.1475), axis: Vec3::Z, travel: BOLT_TRAVEL, hand: Some(g(HW + 0.0200, HANDLE.0, HANDLE.1)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: TRIGGER_PIN, axis: Vec3::NEG_X, travel: 0.30, hand: None },
    Part { name: "shell", motion: Motion::Leave, moves: Moves::Reload, pivot: g(0.0, 0.0690, 0.184), axis: Vec3::NEG_Y, travel: 0.12, hand: Some(g(-0.0098, 0.0690, 0.190)) },
];
/// The same parts sorted by what moves, all in gun space at rest.
pub fn groups() -> [(&'static str, Asm); 5] {
    let part = |f: fn(&mut Asm)| { let mut a = Asm::default(); f(&mut a); a };
    [("body", part(|a| { barrel(a); shield(a); receiver(a); grip_frame(a); stock(a); hook(a) })), ("pump", part(pump)), ("bolt", part(bolt)), ("trigger", part(blade)), ("shell", part(shell))]
}
/// The stock (turns about `HINGE`) and its hook (turns about `HOOK_PIN`) on their own, for a folded pose. `groups` keeps them in the body: no shot or reload moves them.
pub fn stock_parts() -> [(&'static str, Asm); 2] { let (mut s, mut h) = (Asm::default(), Asm::default()); stock(&mut s); hook(&mut h); [("stock", s), ("hook", h)] }
/// Tube profile with rings at most 0.11 m apart, so that `finish` does not split its long faces.
fn long(r: f32, l: f32, end: &[(f32, f32)]) -> Vec<(f32, f32)> { let n = (l / 0.11).ceil().max(1.0) as usize; let mut p = vec![(0.0, 0.0), (r, 0.0)]; p.extend((1..n).map(|i| (r, l * i as f32 / n as f32))); p.extend_from_slice(end); p }
fn barrel(a: &mut Asm) {
    let l = MUZZLE - FRONT; a.add(turn(&long(BR, l, &[(BR, l), (0.0093, l), (0.0093, l - 0.035), (0.0, l - 0.035)]), 0.0012, 16).fwd().go(0.0, BORE, FRONT).pt(DARK));
    a.add(turn(&[(BR - 0.001, 0.0), (0.0142, 0.0), (0.0142, 0.044), (BR - 0.001, 0.044)], 0.0014, 16).fwd().go(0.0, BORE, MUZZLE - 0.046).pt(DARK));
    let l = 0.536; a.add(turn(&long(TR, l, &[(TR, l), (0.0, l)]), 0.0030, 16).fwd().go(0.0, TUBE, FRONT).pt(DARK));
    // magazine nut, front sight on its ramp
    a.add(slab(&knurl(0.0192, 0.0206, 12), &[], 0.022, 0.0012).go(0.0, TUBE, 0.609).pt(DARK)); a.add(rod(0.0198, 0.008, 0.0014, 16).fwd().go(0.0, TUBE, 0.590).pt(DARK)); a.add(turn(&[(0.0100, 0.0), (0.0100, 0.005), (0.0, 0.005)], 0.0010, 12).fwd().go(0.0, TUBE, 0.765).pt(DARK));
    // clamp that ties barrel and tube together near the front
    a.add(slab(&rnd(&[(-0.0155, TUBE - 0.004, 0.008), (0.0155, TUBE - 0.004, 0.008), (0.0140, BORE + 0.004, 0.008), (-0.0140, BORE + 0.004, 0.008)], 3), &[], 0.012, 0.0014).go(0.0, 0.0, 0.672).pt(DARK)); a.add(screws(0.0152, 0.0028, &[((BORE + TUBE) * 0.5, 0.672)]).pt(DARK));
    a.add(plate(&rnd(&[(0.690, BORE + 0.009, 0.0), (0.730, BORE + 0.009, 0.0), (0.724, 0.1420, 0.002), (0.712, 0.1420, 0.002)], 2), &[], 0.0070, 0.0010).pt(DARK));
}
fn shield(a: &mut Asm) {
    let (f0, f1) = (FRONT, 0.572); let mid = (f0 + f1) * 0.5;
    // deep sides behind the pump, shallow ones above it; five long slots per side
    let o = rnd(&[(f0, 0.056, 0.002), (0.318, 0.056, 0.004), (0.318, 0.096, 0.0), (f1, 0.096, 0.003), (f1, 0.119, 0.0), (f0, 0.119, 0.0)], 2); let h: Vec<Vec<Vec2>> = [0.068, 0.084, 0.100].iter().map(|y| rrect(0.2740, *y, 0.060, 0.0072, 0.0034, 2)).collect();
    a.add(plate(&o, &h, 0.0030, 0.0008).go(SW - 0.0015, 0.0, 0.0).both().pt(GREY));
    a.add(plate(&rrect(0.2740, 0.0830, 0.082, 0.0480, 0.0, 1), &[], 0.0340, 0.0).pt(PAD));
    let h: Vec<Vec<Vec2>> = (0..7).map(|i| rrect(f0 + 0.030 + 0.0468 * i as f32, 0.0, 0.032, 0.0062, 0.0030, 2)).collect(); let c = plate(&rrect(mid, 0.0, f1 - f0, 0.0150, 0.0, 1), &h, 0.0030, 0.0006).rz(0.82).go(0.0170, 0.1232, 0.0); a.add(c.both().pt(GREY));
    a.add(block(0.0250, 0.0030, f1 - f0, 0.0008).go(0.0, 0.1277, mid).pt(GREY)); a.add(slab(&rnd(&[(-SW, 0.098, 0.0), (SW, 0.098, 0.0), (SW, 0.119, 0.0), (0.0125, 0.129, 0.0), (-0.0125, 0.129, 0.0), (-SW, 0.119, 0.0)], 1), &[], 0.0050, 0.0008).go(0.0, 0.0, f1 - 0.0025).pt(GREY));
}
fn receiver(a: &mut Asm) {
    let o = rnd(&[(0.030, 0.0610, 0.0), (FRONT + 0.006, 0.0610, 0.003), (FRONT + 0.006, 0.126, 0.003), (0.034, 0.126, 0.006)], 2); let port = rrect(0.150, 0.104, 0.072, 0.022, 0.004, 2);
    a.add(plate(&o, &[], HW * 2.0 - 0.0065, 0.0030).go(-0.00325, 0.0, 0.0).pt(DARK));
    // right wall with a real opening, 6 mm deep, dark inside; the bolt lies in it
    a.add(plate(&o, &[port], 0.0150, 0.0030).go(HW - 0.0075, 0.0, 0.0).pt(DARK)); a.add(plate(&rrect(0.150, 0.104, 0.076, 0.026, 0.0, 1), &[], 0.0010, 0.0).go(HW - 0.0063, 0.0, 0.0).pt(PAD));
    // raised lower band leaves a seam along the receiver; lip round the ejection port
    a.add(plate(&rnd(&[(0.056, 0.0625, 0.0), (0.224, 0.0625, 0.002), (0.224, 0.0800, 0.002), (0.098, 0.0800, 0.004), (0.090, 0.0740, 0.004), (0.056, 0.0740, 0.0)], 2), &[], HW * 2.0 + 0.0024, 0.0008).pt(DARK));
    a.add(plate(&rrect(0.150, 0.104, 0.080, 0.030, 0.006, 2), &[rrect(0.150, 0.104, 0.071, 0.021, 0.004, 2)], 0.0024, 0.0007).go(HW, 0.0, 0.0).pt(DARK));
    // two cross pins, bolt release on the right, take-down lever on the left
    for (y, f) in [(0.0690, 0.068), (0.0690, 0.146)] { a.add(rod(0.0036, 0.0022, 0.0006, 10).right().go(HW + 0.0008, y, f).both().pt(DARK)); }
    a.add(plate(&rrect(0.200, 0.0880, 0.020, 0.0090, 0.0040, 3), &[], 0.0048, 0.0012).go(HW + 0.0012, 0.0, 0.0).pt(DARK)); for i in 0..3 { a.add(block(0.0014, 0.0070, 0.0016, 0.0).go(HW + 0.0040, 0.0880, 0.196 + 0.004 * i as f32).pt(DARK)); }
    a.add(plate(&rnd(&[(0.186, 0.0850, 0.004), (0.216, 0.0880, 0.003), (0.216, 0.0950, 0.003), (0.186, 0.0950, 0.004)], 2), &[], 0.0044, 0.0012).go(-HW - 0.0012, 0.0, 0.0).pt(DARK)); a.add(rod(0.0050, 0.0064, 0.0010, 12).rz(std::f32::consts::FRAC_PI_2).go(-HW, 0.0900, 0.191).pt(DARK));
    // loading port in the underside
    a.add(deck(&rrect(0.0, 0.184, 0.0300, 0.074, 0.005, 2), &[rrect(0.0, 0.184, 0.0225, 0.066, 0.003, 2)], 0.0040, 0.0010).go(0.0, 0.0600, 0.0).pt(DARK)); a.add(deck(&rrect(0.0, 0.184, 0.0230, 0.067, 0.0, 1), &[], 0.0020, 0.0).go(0.0, 0.0605, 0.0).pt(PAD));
    // rear sight ring on a low foot
    let (y, f) = (S.sight.y, -S.sight.z); a.add(plate(&rnd(&[(f - 0.014, 0.124, 0.0), (f + 0.014, 0.124, 0.0), (f + 0.006, y - 0.008, 0.002), (f - 0.006, y - 0.008, 0.002)], 2), &[], 0.0120, 0.0012).pt(DARK)); a.add(slab(&ngon(0.0, 0.0, 0.0100, 16, 0.5), &[ngon(0.0, 0.0, 0.0047, 12, 0.5)], 0.0070, 0.0010).go(0.0, y, f).pt(DARK));
}
/// Polymer trigger housing that runs into a smooth one-piece grip: no foot plate, three shallow grooves in front, rounded heel.
fn grip_frame(a: &mut Asm) {
    a.add(plate(&rnd(&[(0.052, 0.050, 0.004), (0.052, 0.1235, 0.0), (-0.006, 0.1235, 0.016), (-0.037, 0.094, 0.014), (-0.034, 0.072, 0.014), (-0.014, 0.046, 0.0)], 4), &[], 0.0360, 0.0045).pt(POLY));
    let v = vec3(0.0, 0.20, -1.0); let at = |t: f32| g(0.0, 0.062 - 0.118 * t, 0.012 - 0.040 * t);
    a.add(grip(&[(at(0.0), 0.0165, 0.0300), (at(0.18), 0.0160, 0.0250), (at(0.38), 0.0172, 0.0236), (at(0.60), 0.0180, 0.0240), (at(0.82), 0.0178, 0.0262), (at(1.0), 0.0168, 0.0285)], v, 2.6, 18).pt(POLY));
    for i in 0..5 { let c = at(0.34 + 0.115 * i as f32); a.add(plate(&slot(-c.z - 0.003, c.y, 0.0260, 0.0034, 0.0, 0.0016), &[], 0.0372, 0.0010).pt(PAD)); }
    a.add(plate(&rnd(&[(0.040, 0.0540, 0.002), (0.144, 0.0540, 0.004), (0.144, 0.0630, 0.0), (0.040, 0.0630, 0.0)], 2), &[], 0.0280, 0.0015).pt(POLY));
    // guard, and the safety: a cross button in front of the trigger
    let (f0, f1, y, d, w) = (0.046, 0.124, 0.0560, 0.036, 0.0058); let o = rnd(&[(f0, y + 0.004, 0.0), (f0 - 0.004, y - d * 0.9, 0.008), (f0 + 0.012, y - d, 0.008), (f1 - 0.012, y - d, 0.012), (f1, y - d * 0.35, 0.008), (f1 + 0.006, y + 0.004, 0.0)], 2);
    let h = rnd(&[(f0 + w, y - 0.001, 0.002), (f0 + w, y - d + w, 0.007), (f1 - 0.012 - w * 0.3, y - d + w, 0.010), (f1 - w, y - d * 0.35, 0.006), (f1 - w * 0.6, y - 0.001, 0.002)], 2); a.add(plate(&o, &[h], 0.015, 0.0018).pt(DARK));
    a.add(rod(0.0046, 0.0340, 0.0010, 12).right().go(-0.0170, 0.0585, 0.118).pt(DARK));
}
fn blade(a: &mut Asm) { let (y, c, d) = (TRIGGER_PIN.y, -TRIGGER_PIN.z, 0.036); a.add(plate(&pts(&[(c + 0.004, y + 0.002), (c - 0.004, y + 0.002), (c - 0.0045, y - d * 0.32), (c + 0.001, y - d * 0.68), (c + 0.0055, y - d * 0.66), (c + 0.0015, y - d * 0.34)]), &[], 0.008, 0.0010).pt(DARK)); }
/// One shell waiting on the lifter, seen through the loading port.
fn shell(a: &mut Asm) { a.add(rod(0.0098, 0.0420, 0.0016, 14).fwd().go(0.0, 0.0690, 0.1710).pt(HULL)); a.add(turn(&[(0.0, 0.0), (0.0106, 0.0), (0.0106, 0.0020), (0.0100, 0.0026), (0.0100, 0.0160), (0.0, 0.0160)], 0.0004, 14).fwd().go(0.0, 0.0690, 0.1555).pt(CASE)); }
/// Thick fore-end round barrel and tube: ribbed where the hand sits, smooth and swelling towards the front.
fn pump(a: &mut Asm) {
    let (f0, f1) = PUMP; let st = [(f0, 0.0750, 0.0250, 0.0325), (f0 + 0.006, 0.0745, 0.0266, 0.0342), (f0 + 0.130, 0.0750, 0.0264, 0.0342), (f0 + 0.170, 0.0735, 0.0274, 0.0360), (f0 + 0.215, 0.0735, 0.0270, 0.0360), (f1 - 0.012, 0.0760, 0.0245, 0.0310), (f1, 0.0770, 0.0230, 0.0280)];
    let r: Vec<Vec<Vec3>> = st.iter().map(|(f, y, w, h)| ring(g(0.0, *y, *f), Vec3::X * *w, Vec3::Y * *h, 3.4, 20)).collect(); a.add(skin(&r, 40.0).pt(POLY));
    for i in 0..8 { let f = f0 + 0.018 + 0.0150 * i as f32; let r: Vec<Vec<Vec3>> = [(-0.0050, 0.0), (-0.0030, 0.0032), (0.0030, 0.0032), (0.0050, 0.0)].iter().map(|(d, u)| ring(g(0.0, 0.0748, f + d), Vec3::X * (0.0264 + u), Vec3::Y * (0.0341 + u), 3.4, 20)).collect(); a.add(skin(&r, 40.0).pt(POLY)); }
    // front half: parting line of the two shells, a shallow finger panel, two pins
    let (c, e) = (f0 + 0.143, f1 - 0.016); a.add(plate(&rnd(&[(c, 0.0725, 0.0), (e, 0.0750, 0.0), (e, 0.0766, 0.0), (c, 0.0741, 0.0)], 1), &[], 0.0556, 0.0006).pt(PAD));
    a.add(plate(&rnd(&[(c + 0.010, 0.0800, 0.005), (e - 0.018, 0.0820, 0.005), (e - 0.024, 0.0930, 0.005), (c + 0.010, 0.0930, 0.005)], 3), &[], 0.0548, 0.0016).pt(POLY));
    a.add(screws(0.0270, 0.0034, &[(0.0600, c + 0.014)]).pt(DARK)); a.add(screws(0.0256, 0.0034, &[(0.0620, e - 0.026)]).pt(DARK));
}
/// Bolt 4 mm below the wall, 3 mm short of the front edge of the port: lengthwise step, extractor claw in its slot, narrow worn strip, cocking handle.
fn bolt(a: &mut Asm) {
    let x = HW - 0.0040; let lay = |o: Vec<Vec2>, up: f32, b: f32| plate(&o, &[], 0.0020 + up, b).go(x - 0.0010 + up * 0.5, 0.0, 0.0);
    a.add(lay(rrect(0.1475, 0.1040, 0.071, 0.0180, 0.0020, 2), 0.0, 0.0005).pt(DARK)); a.add(lay(rrect(0.1455, 0.0980, 0.067, 0.0046, 0.0010, 2), 0.0009, 0.0004).pt(DARK));
    a.add(lay(rrect(0.1700, 0.1092, 0.0260, 0.0056, 0.0, 1), 0.0002, 0.0).pt(PAD)); a.add(lay(rnd(&[(0.1590, 0.1078, 0.0008), (0.1770, 0.1078, 0.0), (0.1785, 0.1066, 0.0), (0.1815, 0.1066, 0.0006), (0.1815, 0.1106, 0.0010), (0.1590, 0.1106, 0.0008)], 2), 0.0009, 0.0004).pt(DARK));
    a.add(lay(rrect(0.1360, 0.1098, 0.0400, 0.0018, 0.0, 1), 0.0002, 0.0).pt(SLIDE));
    a.add(rod(0.0045, 0.0250, 0.0012, 12).right().go(HW - 0.0050, HANDLE.0, HANDLE.1).pt(DARK)); a.add(rod(0.0062, 0.0016, 0.0005, 12).right().go(HW - 0.0040, HANDLE.0, HANDLE.1).pt(DARK));
}
/// Two pressed arms from the hinge, three long cut-outs, upright butt plate, rubber pad; the hook hangs below.
fn stock(a: &mut Asm) {
    let (y, f) = (HINGE.y, -HINGE.z); let o = rnd(&[(f + 0.014, y - 0.012, 0.012), (f + 0.014, y + 0.014, 0.012), (f - 0.010, y + 0.014, 0.008), (-0.140, 0.0760, 0.020), (BUTT + 0.010, 0.0760, 0.0), (BUTT + 0.010, 0.0430, 0.0), (-0.146, 0.0430, 0.020), (f - 0.012, y - 0.014, 0.008)], 3);
    let h: Vec<Vec<Vec2>> = (0..3).map(|i| rrect(-0.158 - 0.034 * i as f32, 0.0595, 0.024, 0.0130, 0.0060, 3)).collect(); a.add(plate(&o, &h, 0.0040, 0.0011).go(HW + 0.0030, 0.0, 0.0).both().pt(DARK));
    a.add(rod(0.0088, 0.0075, 0.0014, 12).right().go(HW - 0.0005, y, f).both().pt(DARK)); a.add(block(HW * 2.0 + 0.004, 0.0040, 0.108, 0.0010).go(0.0, 0.0735, -0.198).pt(DARK));
    a.add(plate(&rnd(&[(BUTT, -0.0300, 0.005), (BUTT + 0.018, -0.0300, 0.004), (BUTT + 0.022, 0.0820, 0.004), (BUTT, 0.0860, 0.006)], 3), &[], 0.0500, 0.0030).pt(DARK));
    // rubber pad, hook bearing, folding latch on the arms
    a.add(plate(&rrect(BUTT + 0.0026, 0.0290, 0.0052, 0.092, 0.0020, 2), &[], 0.0440, 0.0014).pt(PAD));
    let (y, f) = (HOOK_PIN.y, -HOOK_PIN.z); a.add(plate(&rnd(&[(f - 0.0100, -0.0260, 0.0), (f - 0.0100, y - 0.0100, 0.008), (f + 0.0100, y - 0.0100, 0.008), (f + 0.0100, -0.0260, 0.0)], 3), &[], 0.0060, 0.0012).go(0.0140, 0.0, 0.0).both().pt(DARK)); a.add(rod(0.0052, 0.0400, 0.0012, 12).right().go(-0.0200, y, f).pt(DARK));
    a.add(rod(0.0062, 0.0036, 0.0010, 12).right().go(HW + 0.0044, 0.0700, -0.112).both().pt(DARK));
}
/// Bent arm hook on its own pivot.
fn hook(a: &mut Asm) {
    // flat spring-steel bar, 20 x 9 mm, bent once; its eye sits between the two lugs of the butt plate
    let (y, f) = (HOOK_PIN.y, -HOOK_PIN.z); a.add(rod(0.0100, 0.0200, 0.0014, 14).right().go(-0.0100, y, f).pt(DARK));
    let c = spline(&[g(0.0, y, f), g(0.0, -0.066, BUTT + 0.016), g(0.0, -0.092, BUTT + 0.044), g(0.0, -0.100, BUTT + 0.084), g(0.0, -0.084, BUTT + 0.122), g(0.0, -0.048, BUTT + 0.139), g(0.0, -0.016, BUTT + 0.139)], 4); let n = c.len();
    let r: Vec<Vec<Vec3>> = (0..n).map(|i| { let t = (c[(i + 1).min(n - 1)] - c[i.saturating_sub(1)]).normalize_or(Vec3::NEG_Y); ring(c[i], Vec3::X * 0.0100, t.cross(Vec3::X) * 0.0046, 7.0, 12) }).collect(); a.add(skin(&r, 40.0).pt(DARK));
    a.add(block(0.0250, 0.0260, 0.0140, 0.0030).go(0.0, -0.020, BUTT + 0.139).pt(PAD));
}
#[cfg(test)]
mod tests {
    use super::*;
    /// `cargo test --release -p pal_gear --lib heavy_shotgun -- --include-ignored`: right side, black slot-size silhouette, three-quarter views.
    #[test]
    #[ignore = "writes shots/pal_gear/heavy_shotgun_detail.png and _close.png"]
    fn heavy_shotgun_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("tris {} size {:?} mm", m.tris(), (hi - lo) * 1000.0); let lods: Vec<_> = lods().iter().map(|l| l.0.tris()).collect(); println!("lods {lods:?}");
        for (n, g) in groups() { let (a, b) = g.0.bounds(); println!("group {n} {} width {:.1} mm", g.0.tris(), (b.x - a.x) * 1000.0) }
        // the preview adds a fixed sky reflection to every metal; the coated steels are matte, so show their paint without it
        let m = m.map(|v| if v.mat == Mat::GunMetal as u8 { v.mat = Mat::GunPolymer as u8 });
        let mut o = Image::new(1600, 1700); for p in o.px.iter_mut() { *p = [255; 4] } let mut shot = |m: &MeshData, dir: Vec3, k: f32, size: (u32, u32), x: u32, y: u32| { let i = render(std::slice::from_ref(m), &Shot { eye: c + dir.normalize() * k, target: c, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, Vec3::X, 2.45, (1200, 600), 0, 0); shot(&m, vec3(-1.0, 0.0, 0.0), 2.45, (1200, 600), 0, 600); shot(&m, vec3(0.02, 0.10, 1.0), 2.45, (400, 500), 1200, 700); shot(&m, vec3(0.80, 0.35, 0.75), 3.4, (800, 500), 0, 1200); shot(&m, vec3(0.75, 0.30, -0.80), 3.3, (800, 500), 800, 1200);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 5.2, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true });
        for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
            for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 30) * 1600 + 1240 + x * 5 + k) as usize] = px } } o.px[((y + 400) * 1600 + 1360 + x) as usize] = px } }
        o.save_png("../../shots/pal_gear/heavy_shotgun_detail.png").expect("saved");
        let mut o = Image::new(1600, 1200); for (i, (d, t)) in [(vec3(1.0, 0.25, 0.10), g(0.0, 0.10, 0.15)), (vec3(0.9, 0.20, 0.55), g(0.0, 0.0, -0.17)), (vec3(0.9, 0.30, -0.5), g(0.0, 0.09, 0.46)), (vec3(0.7, -0.75, -0.2), g(0.0, 0.05, 0.16))].into_iter().enumerate() { let v = render(std::slice::from_ref(&m), &Shot { eye: t + d.normalize() * 1.5, target: t, fov_deg: 13.0, size: (800, 600), ground: false, transparent: false }); o.blit(&v, i as u32 % 2 * 800, i as u32 / 2 * 600); }
        o.save_png("../../shots/pal_gear/heavy_shotgun_close.png").expect("saved");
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
