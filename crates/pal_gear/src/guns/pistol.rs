//! SKERROW "Plumb" sidearm: a short ivory frame with one clipped corner over a deep ink housing that carries a plumb lamp under the barrel, a small
//! sight bar on two posts with a square peep plate, one brass drawing knob on the rear face, a round level on the clip and a proud magazine foot.
use super::*;
const BORE: f32 = 0.046; const MUZZLE: f32 = 0.175; const SIGHT: f32 = 0.100; const SIGHT_F: f32 = -0.0204; const HW: f32 = 0.0190;
/// Frame underside, frame top at the back, rear face, sight bar centre height.
const BASE: f32 = 0.0245; const TOP: f32 = 0.0705; const BACK: f32 = -0.050; const BAR: f32 = 0.0862;
/// Grip axis from the tang down through the palm: height and forward position at t = 0..1, half width, rake (radians).
const fn on_grip(t: f32) -> (f32, f32) { (0.030 - 0.090 * t, 0.0115 - 0.034 * t) }
const GRIP_W: f32 = 0.0190; const RAKE: f32 = 0.3612; const FOOT: (f32, f32) = on_grip(1.12);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(-GRIP_W - 0.0016, -0.020, 0.0), eject: g(HW + 0.0010, 0.0535, 0.034), mag: g(0.0, FOOT.0, FOOT.1), sight: g(0.0, SIGHT, SIGHT_F) };

pub fn build() -> Built { finish(asm()) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm {
    let mut a = Asm::default();
    barrel(&mut a); housing(&mut a); frame(&mut a); rear(&mut a); sights(&mut a);
    handle(&mut a); trigger(&mut a, 0.026, 0.074, BASE - 0.004, 0.031, INK, DIAL);
    a
}
fn barrel(a: &mut Asm) {
    a.add(rod(0.0122, 0.080, 0.001, 16).fwd().go(0.0, BORE, 0.088).pt(STEEL)); ranging_band(a, BORE, 0.1065, 0.034, 0.0140, 16);
    // stepped collar with a real bore and one relief slot per side
    let l = 0.021; a.add(turn(&[(0.0, 0.0), (0.0145, 0.0), (0.0145, 0.004), (0.0168, 0.007), (0.0168, l - 0.004), (0.0145, l), (0.0075, l), (0.0075, 0.005), (0.0, 0.005)], 0.0013, 16).fwd().go(0.0, BORE, MUZZLE - l).pt(STEEL));
    a.add(plate(&slot(MUZZLE - 0.0092, BORE, 0.0056, 0.009, 0.0, 0.0), &[], 0.0338, 0.0).pt(VOID)); a.add(deck(&slot(0.0, MUZZLE - 0.0092, 0.009, 0.0056, 0.0, 0.0), &[], 0.0338, 0.0).go(0.0, BORE, 0.0).pt(VOID));
}
/// Ink housing: deep behind, clipped at the lower front, plumb lamp in its nose, brass datum strip along the lip.
fn housing(a: &mut Asm) {
    // drawn at full size, then shrunk towards its upper rear corner so that the sidearm does not look like a toy
    const K: f32 = 0.80; let h = |f: f32, y: f32| (0.066 + (f - 0.066) * K, 0.046 + (y - 0.046) * K);
    let o = rnd(&[(0.066, 0.046, 0.0), (0.066, 0.020, 0.0), (0.074, 0.000, 0.005), (0.083, -0.006, 0.004), (0.130, -0.003, 0.008), (0.160, 0.009, 0.004), (0.160, 0.040, 0.003), (0.155, 0.046, 0.002)].map(|q| { let p = h(q.0, q.1); (p.0, p.1, q.2 * K) }), 2);
    let belly = |p: Vec3| vec3(p.x * lerp(0.74, 1.0, smoothstep(0.004, 0.024, p.y)), p.y, p.z);
    a.add(plate(&o, &[], 0.0372, 0.0050).warp(belly).pt(INK));
    for i in 0..4 { let c = h(0.092 + 0.0155 * i as f32, 0.0175); a.add(plate(&slot(c.0, c.1, 0.0056, 0.0176, 0.0072, 0.0), &[], 0.0394, 0.0012).pt(INK_LT)); }
    let c = h(0.129, 0.0385); a.add(plate(&rrect(c.0, c.1, 0.040, 0.0038, 0.0, 1), &[], 0.0386, 0.0008).pt(DIAL));
    // plumb lamp
    let c = h(0.1605, 0.0185); a.add(hoop(0.0064, 0.0096, 0.010, 0.0014, 14).fwd().go(0.0, c.1, c.0).pt(DIAL)); a.add(rod(0.0066, 0.0040, 0.0008, 14).fwd().go(0.0, c.1, c.0 - 0.0025).pt(LENS));
}
fn frame(a: &mut Asm) {
    // ink chassis: tang over the web of the hand, runs forward into the housing
    a.add(plate(&rnd(&[(-0.057, BASE + 0.004, 0.002), (-0.052, BASE - 0.007, 0.003), (-0.020, BASE - 0.008, 0.004), (0.070, BASE - 0.007, 0.0), (0.090, BASE + 0.006, 0.0), (-0.050, BASE + 0.010, 0.0)], 2), &[], 0.0350, 0.0030).pt(INK));
    // ivory frame below, bare steel slide above: falling top line, one clipped corner at the upper rear, stepped nose
    let lean = |p: Vec3| vec3(p.x * lerp(1.0, 0.78, smoothstep(0.0575, TOP + 0.002, p.y)), p.y, p.z);
    a.add(plate(&rnd(&[(BACK, BASE, 0.002), (0.072, BASE, 0.003), (0.084, BASE + 0.010, 0.004), (0.098, BASE + 0.010, 0.002), (0.104, 0.0420, 0.002), (0.104, 0.0462, 0.001), (BACK, 0.0462, 0.001)], 3), &[], HW * 2.0, 0.0022).pt(IVORY));
    a.add(plate(&rnd(&[(BACK - 0.001, 0.0468, 0.001), (0.1055, 0.0468, 0.001), (0.1055, 0.0535, 0.004), (0.088, 0.0650, 0.006), (-0.026, TOP, 0.002), (BACK - 0.001, 0.055, 0.002)], 3), &[], HW * 2.0 - 0.0002, 0.0040).warp(lean).pt(STEEL)); a.add(plate(&rrect(0.027, 0.0465, 0.150, 0.0030, 0.0, 1), &[], HW * 2.0 - 0.0030, 0.0).pt(VOID));
    for i in 0..5 { a.add(plate(&slot(-0.0385 + 0.0056 * i as f32, 0.0555, 0.0028, 0.0125, 0.0035, 0.0), &[], HW * 2.0 + 0.0012, 0.0006).pt(STEEL)); }
    // ejection port: frame, dark well, brass bolt
    let (y, f) = (S.eject.y, -S.eject.z);
    a.add(plate(&clip_rect(f, y, 0.050, 0.0190, 0.006), &[clip_rect(f, y, 0.042, 0.0115, 0.004)], 0.0034, 0.0009).go(HW - 0.0006, 0.0, 0.0).pt(STEEL_DK)); a.add(plate(&rrect(f, y, 0.044, 0.013, 0.0, 1), &[], 0.0014, 0.0).go(HW - 0.0004, 0.0, 0.0).pt(VOID)); a.add(plate(&rrect(f - 0.005, y, 0.030, 0.0090, 0.002, 1), &[], 0.0024, 0.0008).go(HW - 0.0002, 0.0, 0.0).pt(DIAL));
    // pressed nose panel with the mark; cover plate and catch on the left
    a.add(plate(&clip_rect(0.0600, 0.0362, 0.034, 0.0135, 0.004), &[], HW * 2.0 + 0.0016, 0.0008).pt(IVORY_DK)); stakes(a, HW + 0.0012, 0.0362, 0.0600, 0.0100, INK);
    a.add(plate(&clip_rect(0.032, 0.0520, 0.046, 0.0170, 0.005), &[], 0.0024, 0.0009).go(-HW, 0.0, 0.0).pt(IVORY_DK)); a.add(plate(&slot(0.032, 0.0520, 0.032, 0.0036, 0.0, 0.0), &[], 0.0030, 0.0).go(-HW - 0.0003, 0.0, 0.0).pt(INK));
    a.add(plate(&rnd(&[(0.000, 0.0335, 0.001), (0.032, 0.0335, 0.001), (0.032, 0.0375, 0.001), (0.008, 0.0405, 0.001), (0.000, 0.0405, 0.001)], 1), &[], 0.0050, 0.0012).go(-HW - 0.0010, 0.0, 0.0).pt(STEEL_DK));
    a.add(screws(HW - 0.0002, 0.0032, &[(0.0350, -0.040)]).pt(STEEL)); a.add(screws(0.0174, 0.0030, &[(BASE - 0.0015, 0.012)]).pt(DIAL));
    rarity_tag(a, HW - 0.0002, 0.0358, -0.0170, 0.0225, 0.0135, INK);
}
/// What the player looks at all match: drawing knob, clip with the round level, ribbed ink spine.
fn rear(a: &mut Asm) {
    let y = 0.0425; let back = |m: MeshData| m.rx(std::f32::consts::FRAC_PI_2); // +Y turning -> points backwards
    a.add(back(rod(0.0085, 0.006, 0.0008, 12)).go(0.0, y, BACK + 0.002).pt(STEEL_DK));
    a.add(slab(&knurl(0.0120, 0.0134, 10), &[], 0.0095, 0.0016).go(0.0, y, BACK - 0.0085).pt(DIAL)); a.add(back(turn(&[(0.0088, 0.0), (0.0088, 0.0024), (0.0, 0.0024)], 0.0009, 12)).go(0.0, y, BACK - 0.0128).pt(INK)); a.add(back(screw(0.0034)).go(0.0, y, BACK - 0.0150).pt(STEEL_LT));
    let (c, t) = ((-0.0385, 0.0630), 0.70); let tilt = |m: MeshData, h: f32| m.rx(t).go(0.0, c.1 + h * t.cos(), c.0 - h * t.sin());
    a.add(tilt(turn(&[(0.0, -0.002), (0.0088, -0.002), (0.0088, 0.0026), (0.0062, 0.0026), (0.0062, 0.0010), (0.0, 0.0010)], 0.0008, 14), 0.0).pt(DIAL)); a.add(tilt(rod(0.0062, 0.0010, 0.0, 14), 0.0010).pt(pt(Mat::Plastic, 0xC8E05A, 0.0).glow(14))); a.add(tilt(rod(0.0022, 0.0007, 0.0, 8), 0.0020).pt(IVORY));
    a.add(deck(&rrect(0.0, 0.032, 0.0165, 0.100, 0.002, 1), &[], 0.0050, 0.0012).rx(-0.038).go(0.0, 0.0672, 0.0).pt(INK)); for i in 0..5 { let f = 0.022 + 0.013 * i as f32; a.add(block(0.0145, 0.0022, 0.0050, 0.0008).go(0.0, 0.0697 - 0.038 * (f - 0.0), f).pt(INK_LT)); }
}
/// Short graduated bar: rear post on the frame, front post on a brass ring around the barrel; square peep with one clipped corner.
fn sights(a: &mut Asm) {
    let ring = 0.1465; let post = |f: f32, y0: f32, w: f32| rnd(&[(f - w, y0, 0.0), (f + w, y0, 0.0), (f + w * 0.66, BAR, 0.0), (f - w * 0.66, BAR, 0.0)], 1);
    a.add(plate(&post(-0.010, TOP - 0.004, 0.0105), &[], 0.0120, 0.0020).pt(INK)); a.add(plate(&post(ring, BORE + 0.011, 0.0065), &[], 0.0100, 0.0016).pt(INK));
    a.add(turn(&[(0.011, 0.0), (0.0168, 0.0), (0.0168, 0.0095), (0.011, 0.0095), (0.011, 0.0)], 0.0015, 16).fwd().go(0.0, BORE, ring - 0.00475).pt(DIAL));
    a.add(plate(&rnd(&[(-0.027, BAR - 0.0042, 0.0), (0.150, BAR - 0.0042, 0.0), (0.161, BAR + 0.0010, 0.0), (0.150, BAR + 0.0042, 0.0), (-0.022, BAR + 0.0042, 0.0), (-0.027, BAR - 0.0008, 0.0)], 1), &[], 0.0110, 0.0016).pt(INK));
    for i in 0..9 { let long = i % 4 == 0; a.add(plate(&rrect(0.024 + 0.0125 * i as f32, BAR + if long { 0.0 } else { 0.0010 }, 0.0020, if long { 0.0058 } else { 0.0034 }, 0.0, 1), &[], 0.0122, 0.0).pt(DIAL)); }
    a.add(deck(&rrect(0.0, 0.072, 0.0042, 0.134, 0.0, 1), &[], 0.0016, 0.0).go(0.0, BAR + 0.0042, 0.0).pt(DIAL));
    // peep plate: its aperture centre is S.sight
    let (y, f) = (S.sight.y, -S.sight.z); let mut o = clip_rect(0.0, 0.0, 0.0230, 0.0205, 0.0055); for p in &mut o { p.x = -p.x }
    a.add(slab(&o, &[ngon(0.0, 0.0, 0.0054, 14, 0.0)], 0.0090, 0.0016).go(0.0, y, f + 0.0044).pt(INK)); a.add(hoop(0.0040, 0.0068, 0.0030, 0.0008, 14).fwd().go(0.0, y, f).pt(DIAL));
    a.add(plate(&pts(&[(0.136, BAR + 0.0035), (0.149, BAR + 0.0035), (0.1455, y + 0.0004), (0.1415, y + 0.0004)]), &[], 0.0036, 0.0009).pt(DIAL));
}
/// Raked grip that fills the hand: ink body with finger grooves, ivory side panels with one clipped corner, ribbed back strap, proud magazine foot.
fn handle(a: &mut Asm) {
    let (sn, cs) = RAKE.sin_cos(); let at = |t: f32| g(0.0, on_grip(t).0, on_grip(t).1); let v = vec3(0.0, -sn, -cs); let w = GRIP_W;
    a.add(grip(&[(at(0.0), w * 0.86, 0.0290), (at(0.17), w * 0.90, 0.0262), (at(0.33), w * 0.97, 0.0282), (at(0.49), w, 0.0260), (at(0.65), w, 0.0280), (at(0.81), w * 0.98, 0.0262), (at(0.97), w * 1.03, 0.0290), (at(1.07), w * 1.05, 0.0295)], v, 3.4, 16).pt(INK));
    // panel space: u across the grip, d down along it from the palm
    let q = |p: &[(f32, f32)]| p.iter().map(|&(u, d)| { let c = on_grip(0.55); vec2(c.1 + u * cs - d * sn, c.0 - u * sn - d * cs) }).collect::<Vec<_>>();
    a.add(plate(&q(&[(0.0160, -0.032), (-0.0095, -0.032), (-0.0170, -0.0245), (-0.0170, 0.033), (0.0160, 0.033)]), &[], w * 2.0 + 0.0032, 0.0018).pt(WALNUT));
    for i in 0..3 { let d = 0.0015 + 0.0110 * i as f32; a.add(plate(&q(&[(0.0100, d - 0.0060), (-0.0110, d), (-0.0110, d + 0.0040), (0.0100, d - 0.0020)]), &[], w * 2.0 + 0.0042, 0.0005).pt(WALNUT)); }
    let c = q(&[(0.0, -0.0185)])[0]; a.add(hexnut(w + 0.0016, c.y, c.x, 0.0058, 0.0030, DIAL).both()); a.add(screw(0.0026).right().go(w + 0.0032, c.y, c.x).both().pt(STEEL_DK));
    a.add(plate(&q(&[(-0.0200, -0.030), (-0.0278, -0.030), (-0.0278, 0.036), (-0.0200, 0.036)]), &[], w * 1.30, 0.0016).pt(INK_DK));
    for i in 0..5 { let c = q(&[(-0.0276, -0.0240 + 0.0125 * i as f32)])[0]; a.add(block(w * 1.12, 0.0056, 0.0030, 0.0010).rx(-RAKE).go(0.0, c.y, c.x).pt(INK_LT)); }
    let foot = |m: MeshData| m.rx(-RAKE).go(0.0, FOOT.0, FOOT.1);
    a.add(foot(plate(&rnd(&[(-0.0325, -0.0075, 0.003), (0.0280, -0.0075, 0.003), (0.0355, 0.0000, 0.002), (0.0355, 0.0075, 0.002), (-0.0325, 0.0075, 0.002)], 2), &[], w * 2.36, 0.0028)).pt(IVORY)); a.add(foot(plate(&rrect(0.003, 0.0, 0.028, 0.0060, 0.0, 1), &[], w * 2.36 + 0.0014, 0.0006)).pt(BAND[0]));
}
