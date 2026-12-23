//! SKERROW "Meridian" survey rifle: cast ivory frame running unbroken into a clipped-corner stock, thick barrel cradled in an ink fore-end by two
//! brass instrument rings, a graduated sight bar carried clear of the receiver on two posts, brass carrying dials, and a straight side-windowed
//! magazine raked 20 degrees forward.
use super::*;
const BORE: f32 = 0.092; const MUZZLE: f32 = 0.52; const UNDER: f32 = 0.043; const SIGHT: f32 = 0.198; const LENS_F: f32 = 0.040; const HW: f32 = 0.0255;
const RAKE: f32 = 0.3491; // 20 degrees
/// Magazine centre and half length.
const MAG: (f32, f32, f32) = (0.1295, -0.050, 0.083);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, UNDER, 0.285), eject: g(HW + 0.0018, 0.099, 0.050), mag: g(0.0, MAG.1, MAG.0), sight: g(0.0, SIGHT, LENS_F) };

pub fn build() -> Built { finish(asm()) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm {
    let mut a = Asm::default();
    barrel(&mut a); fore_end(&mut a); receiver(&mut a); stock(&mut a); sights(&mut a); magazine(&mut a);
    pistol_grip(&mut a, CORK, RUBBER, 0.048, 0.112, 0.0172); trigger(&mut a, 0.024, 0.068, 0.044, 0.036, INK, DIAL);
    a
}
fn barrel(a: &mut Asm) {
    a.add(rod(0.0135, MUZZLE - 0.20, 0.001, 16).fwd().go(0.0, BORE, 0.17).pt(BLUED)); ranging_band(a, BORE, 0.410, 0.066, 0.0149, 16);
    // muzzle collar: stepped, with a real bore and two clipped relief windows
    let l = 0.040; a.add(turn(&[(0.0, 0.0), (0.0165, 0.0), (0.0165, 0.007), (0.0205, 0.012), (0.0205, l - 0.005), (0.0180, l), (0.0085, l), (0.0085, 0.006), (0.0, 0.006)], 0.0014, 16).fwd().go(0.0, BORE, MUZZLE - l).pt(BLUED));
    for f in [0.0, 0.0125] { a.add(plate(&slot(MUZZLE - 0.0225 + f, BORE, 0.0062, 0.019, 0.0, 0.0), &[], 0.0418, 0.0).pt(VOID)); a.add(deck(&slot(0.0, MUZZLE - 0.0225 + f, 0.019, 0.0062, 0.0, 0.0), &[], 0.0418, 0.0).go(0.0, BORE, 0.0).pt(VOID)); }
}
/// Ink cradle: boat-bottomed, open on top so that the barrel shows, with raked finger ribs and brass rings.
fn fore_end(a: &mut Asm) {
    let o = rnd(&[(0.190, UNDER + 0.006, 0.0), (0.225, UNDER, 0.012), (0.345, UNDER, 0.016), (0.392, UNDER + 0.018, 0.010), (0.402, 0.082, 0.005), (0.394, 0.0915, 0.003), (0.190, 0.0915, 0.0)], 3);
    let belly = |p: Vec3| vec3(p.x * lerp(0.66, 1.0, smoothstep(UNDER - 0.002, UNDER + 0.030, p.y)), p.y, p.z);
    a.add(plate(&o, &[], 0.054, 0.007).warp(belly).pt(INK));
    for i in 0..6 { let f = 0.232 + 0.0235 * i as f32; a.add(plate(&slot(f, 0.0705, 0.0095, 0.022, 0.009, 0.0), &[], 0.0566, 0.0014).pt(INK_LT)); }
    a.add(plate(&rrect(0.293, 0.0865, 0.186, 0.0052, 0.0, 1), &[], 0.0556, 0.0008).pt(DIAL));
    for f in [0.222, 0.374] { a.add(turn(&[(0.012, 0.0), (0.0205, 0.0), (0.0205, 0.0125), (0.012, 0.0125), (0.012, 0.0)], 0.0018, 16).fwd().go(0.0, BORE, f - 0.00625).pt(DIAL)); a.add(block(0.0125, 0.012, 0.011, 0.002).go(0.0, BORE + 0.0225, f).pt(DIAL)); a.add(screw(0.0036).go(0.0, BORE + 0.029, f).pt(STEEL_DK)); }
}
fn receiver(a: &mut Asm) {
    // ink chassis with the raked magazine well
    a.add(plate(&rnd(&[(-0.098, 0.050, 0.004), (0.070, 0.044, 0.004), (0.078, 0.008, 0.004), (0.150, 0.016, 0.004), (0.167, 0.046, 0.008), (0.200, 0.050, 0.0), (0.200, 0.072, 0.0), (-0.098, 0.072, 0.0)], 2), &[], 0.044, 0.004).pt(INK));
    a.add(plate(&pts(&[(0.0755, 0.017), (0.0775, 0.007), (0.1505, 0.015), (0.1545, 0.025)]), &[], 0.0475, 0.002).pt(BLUED));
    // ivory frame: stout wedge, one clipped corner at the upper rear
    let o = rnd(&[(-0.112, 0.064, 0.0), (0.060, 0.064, 0.004), (0.084, 0.054, 0.004), (0.200, 0.054, 0.0), (0.214, 0.066, 0.004), (0.214, 0.104, 0.006), (0.182, 0.128, 0.012), (-0.070, 0.133, 0.003), (-0.112, 0.106, 0.003)], 3);
    let lean = |p: Vec3| vec3(p.x * lerp(1.0, 0.80, smoothstep(0.092, 0.136, p.y)), p.y, p.z);
    a.add(tessellate(plate(&o, &[], HW * 2.0, 0.0065), 0.13).warp(lean).pt(IVORY));
    // pressed panel lines: a long recess band and a raised rear boss
    a.add(plate(&rnd(&[(0.108, 0.066, 0.004), (0.196, 0.066, 0.004), (0.196, 0.092, 0.004), (0.124, 0.092, 0.0), (0.108, 0.080, 0.0)], 2), &[], HW * 2.0 + 0.0022, 0.0009).pt(IVORY_DK)); stakes(a, HW + 0.0015, 0.0790, 0.154, 0.017, INK);
    // ejection port: frame, dark well, brass bolt; charging knob in its own slot
    let p = S.eject; let (y, f) = (p.y, -p.z);
    a.add(plate(&clip_rect(f, y, 0.068, 0.025, 0.008), &[clip_rect(f, y, 0.058, 0.0155, 0.0055)], 0.0036, 0.0009).go(HW, 0.0, 0.0).pt(STEEL_DK)); a.add(plate(&rrect(f, y, 0.060, 0.017, 0.0, 1), &[], 0.0012, 0.0).go(HW + 0.0001, 0.0, 0.0).pt(VOID)); a.add(plate(&rrect(f - 0.008, y, 0.040, 0.0125, 0.0025, 1), &[], 0.0024, 0.0008).go(HW + 0.0006, 0.0, 0.0).pt(DIAL));
    a.add(plate(&rrect(-0.018, 0.1125, 0.046, 0.0052, 0.0, 1), &[], 0.0014, 0.0).go(HW - 0.0022, 0.0, 0.0).pt(VOID)); a.add(rod(0.0042, 0.020, 0.001, 8).right().go(HW - 0.006, 0.1125, -0.006).pt(STEEL)); a.add(turn(&[(0.0, 0.0), (0.0078, 0.0), (0.0078, 0.011), (0.0, 0.011)], 0.002, 12).right().go(HW + 0.010, 0.1125, -0.006).pt(DIAL));
    // left flank: selector dial and cover plate
    a.add(dial(-HW - 0.003, 0.082, -0.014, 0.0115, 0.007, DIAL, INK)); a.add(plate(&clip_rect(0.052, 0.097, 0.070, 0.030, 0.009), &[], 0.0024, 0.0009).go(-HW, 0.0, 0.0).pt(IVORY_DK)); a.add(plate(&rrect(0.052, 0.097, 0.050, 0.004, 0.0, 1), &[], 0.0030, 0.0).go(-HW - 0.0001, 0.0, 0.0).pt(INK));
    a.add(screws(HW - 0.0002, 0.0040, &[(0.0735, -0.098), (0.0735, 0.010)]).pt(STEEL)); a.add(screws(0.0218, 0.0036, &[(0.058, -0.078), (0.031, 0.088)]).pt(DIAL));
    rarity_tag(a, HW - 0.0002, 0.0955, -0.072, 0.030, 0.021, INK);
    // spirit level across the clipped corner, facing the shooter
    a.add(rod(0.0056, 0.030, 0.001, 10).right().go(-0.015, 0.1245, -0.094).pt(pt(Mat::Plastic, 0xC8E05A, 0.0).glow(14))); for x in [-0.015, 0.015] { a.add(hoop(0.003, 0.0072, 0.005, 0.0012, 10).right().go(x, 0.1245, -0.094).pt(DIAL)); } a.add(rod(0.0059, 0.0055, 0.0, 10).right().go(-0.0022, 0.1245, -0.094).pt(IVORY));
}
/// Solid clipped-corner stock with an inset ink cheek panel, tension dial and rubber pad.
fn stock(a: &mut Asm) {
    let o = rnd(&[(-0.108, 0.060, 0.0), (-0.150, 0.052, 0.020), (-0.236, 0.006, 0.014), (-0.268, 0.006, 0.0), (-0.290, 0.028, 0.0), (-0.290, 0.121, 0.004), (-0.250, 0.124, 0.010), (-0.150, 0.108, 0.020), (-0.108, 0.108, 0.0)], 3);
    let waist = |p: Vec3| { let f = -p.z; vec3(p.x * lerp(1.12, 0.86, smoothstep(-0.285, -0.150, f)) * lerp(1.0, 0.84, smoothstep(0.09, 0.126, p.y)), p.y, p.z) };
    a.add(tessellate(plate(&o, &[], 0.040, 0.0065), 0.11).warp(waist).pt(IVORY));
    a.add(plate(&rnd(&[(-0.172, 0.058, 0.004), (-0.232, 0.026, 0.006), (-0.262, 0.026, 0.006), (-0.262, 0.092, 0.0), (-0.248, 0.104, 0.0), (-0.172, 0.090, 0.006)], 2), &[], 0.0452, 0.0016).warp(|p| vec3(p.x * lerp(1.06, 0.90, smoothstep(-0.265, -0.165, -p.z)), p.y, p.z)).pt(CORK));
    a.add(dial(0.0185, 0.082, -0.134, 0.0145, 0.0075, DIAL, INK)); a.add(dial(-0.0185, 0.082, -0.134, 0.0145, 0.0075, DIAL, INK));
    a.add(plate(&rnd(&[(-0.306, 0.032, 0.004), (-0.288, 0.020, 0.0), (-0.288, 0.125, 0.0), (-0.306, 0.123, 0.006), (-0.301, 0.075, 0.03)], 3), &[], 0.0465, 0.005).pt(RUBBER)); for i in 0..4 { a.add(block(0.0475, 0.0045, 0.012, 0.001).go(0.0, 0.045 + 0.020 * i as f32, -0.2945).pt(COAL)); }
}
/// Graduated bar on two posts, instrument ring with lens, front blade, brass carrying dials behind the sight.
fn sights(a: &mut Asm) {
    let bar = 0.1715; let post = |f: f32, y0: f32, w: f32, lean: f32| rnd(&[(f - w, y0, 0.0), (f + w, y0, 0.0), (f + w * 0.62 + lean, bar, 0.0), (f - w * 0.62 + lean, bar, 0.0)], 1);
    a.add(plate(&post(-0.042, 0.128, 0.017, 0.004), &[], 0.016, 0.0025).pt(INK)); a.add(plate(&post(0.222, 0.118, 0.012, -0.004), &[], 0.013, 0.002).pt(INK));
    a.add(plate(&rnd(&[(-0.064, bar - 0.006, 0.0), (0.262, bar - 0.006, 0.0), (0.276, bar + 0.001, 0.0), (0.262, bar + 0.006, 0.0), (-0.056, bar + 0.006, 0.0), (-0.064, bar - 0.001, 0.0)], 1), &[], 0.0145, 0.002).pt(INK));
    for i in 0..13 { let long = i % 4 == 0; a.add(plate(&rrect(0.076 + 0.0142 * i as f32, bar + if long { 0.0 } else { 0.0014 }, 0.0021, if long { 0.0078 } else { 0.0045 }, 0.0, 1), &[], 0.0157, 0.0).pt(DIAL)); }
    // sight ring: lens centre is S.sight
    let (y, f) = (S.sight.y, -S.sight.z); a.add(block(0.018, 0.013, 0.030, 0.002).go(0.0, y - 0.0205, f).pt(STEEL_DK)); a.add(hoop(0.0150, 0.0190, 0.034, 0.0016, 16).fwd().go(0.0, y, f).pt(INK)); a.add(hoop(0.0148, 0.0208, 0.006, 0.0014, 16).fwd().go(0.0, y, f - 0.0165).pt(DIAL));
    a.add(rod(0.0152, 0.0022, 0.0, 16).fwd().go(0.0, y, f - 0.0011).pt(LENS)); a.add(rod(0.0013, 0.0008, 0.0, 6).fwd().go(0.0, y, f - 0.0019).pt(CORAL.glow(110))); a.add(dial(0.0225, y, f + 0.006, 0.0075, 0.008, DIAL, INK));
    a.add(plate(&pts(&[(0.234, bar + 0.005), (0.250, bar + 0.005), (0.246, y + 0.001), (0.241, y + 0.001)]), &[], 0.0045, 0.001).pt(DIAL));
    for s in [-1.0, 1.0] { a.add(dial(s * 0.0135, 0.1510, -0.041, 0.0178, 0.0095, DIAL, INK)); }
}
/// Straight box raked 20 degrees with a cut window and brass rounds behind it.
fn magazine(a: &mut Asm) {
    let (c, l) = (vec2(MAG.0, MAG.1), MAG.2); let at = |u: f32, v: f32| { let (s, k) = RAKE.sin_cos(); c + vec2(u * k - v * s, u * s + v * k) }; // u across, v up the box
    let q = |p: &[(f32, f32)]| p.iter().map(|p| at(p.0, p.1)).collect::<Vec<_>>(); let w = 0.0285;
    a.add(plate(&q(&[(-w, -l), (w, -l), (w, l), (-w, l)]), &[q(&[(-0.0125, -l + 0.034), (0.0125, -l + 0.034), (0.0125, 0.034), (-0.0045, 0.034), (-0.0125, 0.026)])], 0.0285, 0.0035).pt(BLUED)); a.add(plate(&q(&[(-0.016, -l + 0.03), (0.016, -l + 0.03), (0.016, 0.038), (-0.016, 0.038)]), &[], 0.009, 0.0).pt(VOID));
    for i in 0..6 { let p = at(0.0, -l + 0.0415 + 0.0125 * i as f32); a.add(turn(&[(0.0, -0.0118), (0.0050, -0.0118), (0.0050, 0.004), (0.0018, 0.0118), (0.0, 0.0118)], 0.0, 7).fwd().rx(RAKE).at(g(0.0068, p.y, p.x)).both().pt(DIAL)); }
    for u in [-0.0215, 0.0215] { a.add(plate(&q(&[(u - 0.0026, -l + 0.018), (u + 0.0026, -l + 0.018), (u + 0.0026, 0.040), (u - 0.0026, 0.040)]), &[], 0.0312, 0.0012).pt(BLUED)); }
    a.add(plate(&q(&[(-w - 0.004, -l - 0.010), (w + 0.001, -l - 0.010), (w + 0.004, -l - 0.004), (w + 0.004, -l + 0.008), (-w - 0.004, -l + 0.008)]), &[], 0.0345, 0.003).pt(IVORY)); a.add(plate(&q(&[(-0.014, -l - 0.0045), (0.014, -l - 0.0045), (0.014, -l + 0.0025), (-0.014, -l + 0.0025)]), &[], 0.0361, 0.0008).pt(BAND[0]));
}
