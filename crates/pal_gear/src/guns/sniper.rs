//! SKERROW "Longsight" bolt rifle: a theodolite that shoots. A big ivory telescope on two ring posts with a trunnion block, graduated circle and a side
//! eyepiece; slim ivory frame and stock with a brass-rimmed circle cut through it; half-hoop bolt; long tapered barrel with a ranging band and a
//! three-disc muzzle; folded survey-tripod legs under the fore-end.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI};
const BORE: f32 = 0.092; const MUZZLE: f32 = 0.840; const UNDER: f32 = 0.042; const HW: f32 = 0.0240; const TOP: f32 = 0.1230;
/// Telescope axis height, rear lens and front glass.
const AXIS: f32 = 0.1860; const LENS_F: f32 = -0.052; const NOSE_F: f32 = 0.290;
const BUTT: f32 = -0.332;
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, UNDER, 0.300), eject: g(HW + 0.0012, 0.0985, 0.066), mag: g(0.0, 0.010, 0.118), sight: g(0.0, AXIS, LENS_F) };

pub fn build() -> Built { (asm().done(0.24, 0.06, false), vec![]) } // coarser than `finish`: the long barrel and stock have few AO features
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm {
    let mut a = Asm::default();
    barrel(&mut a); fore_end(&mut a); legs(&mut a); receiver(&mut a); bolt(&mut a); magazine(&mut a); stock(&mut a); handle(&mut a); telescope(&mut a);
    trigger(&mut a, 0.026, 0.074, 0.046, 0.036, INK, DIAL);
    a
}
/// Plain brass dial with an ink hub: the shared knurled `dial` costs 370-400 triangles, this one about 110.
fn dial(x: f32, y: f32, f: f32, r: f32, t: f32, rim: Pt, hub: Pt) -> MeshData { let s = x.signum(); let o = |m: MeshData, d: f32| m.rz(-s * FRAC_PI_2).go(x + s * d, y, f); o(rod(r, t, t * 0.2, 10), -t * 0.5).pt(rim).with(o(rod(r * 0.6, t * 0.4, 0.0, 8), t * 0.3).pt(hub)) }
/// Open-backed ring: outer skin and faces only, for rings that sit on a solid.
fn band(ro: f32, h: f32, bevel: f32, segs: u32) -> MeshData { rod(ro, h, bevel, segs).at(vec3(0.0, -h * 0.5, 0.0)) }
/// Turning about the bore/optical axis: profile of (radius, forward) listed back to front.
fn along(p: &[(f32, f32)], bevel: f32, segs: u32, y: f32) -> MeshData { turn(p, bevel, segs).fwd().go(0.0, y, 0.0) }

fn barrel(a: &mut Asm) {
    let m = MUZZLE;
    a.add(along(&[(0.0, 0.180), (0.0205, 0.180), (0.0205, 0.236), (0.0190, 0.250), (0.0134, m - 0.050), (0.0, m - 0.050)], 0.0010, 18, BORE).pt(BLUED));
    ranging_band(a, BORE, 0.610, 0.100, 0.0170, 18);
    for f in [0.604, 0.713] { a.add(band(0.0184, 0.006, 0.0012, 18).fwd().go(0.0, BORE, f).pt(DIAL)); }
    // muzzle: core with a real bore and three discs, smallest in front
    a.add(along(&[(0.0, m - 0.066), (0.0135, m - 0.066), (0.0135, m), (0.0078, m), (0.0078, m - 0.012), (0.0, m - 0.012)], 0.0012, 16, BORE).pt(BLUED));
    for (f, r) in [(0.054, 0.0235), (0.036, 0.0212), (0.018, 0.0190)] { a.add(band(r, 0.0085, 0.0018, 18).fwd().go(0.0, BORE, m - f).pt(BLUED)); }
}
/// Slim ink cradle, open on top, with raked finger ribs, brass datum strip and two barrel rings.
fn fore_end(a: &mut Asm) {
    let o = rnd(&[(0.176, UNDER + 0.006, 0.0), (0.226, UNDER, 0.012), (0.380, UNDER, 0.016), (0.462, UNDER + 0.020, 0.010), (0.476, 0.078, 0.005), (0.468, 0.0890, 0.003), (0.176, 0.0890, 0.0)], 1);
    let belly = |p: Vec3| vec3(p.x * lerp(0.62, 1.0, smoothstep(UNDER - 0.002, UNDER + 0.028, p.y)) * lerp(1.0, 0.86, smoothstep(0.20, 0.47, -p.z)), p.y, p.z);
    a.add(tessellate(plate(&o, &[], 0.0500, 0.0065), 0.10).warp(belly).pt(INK));
// waxed canvas wrap, stitched along both flanks (stitches are baked)
    a.add(tessellate(plate(&rnd(&[(0.246, UNDER - 0.0014, 0.003), (0.384, UNDER - 0.0010, 0.003), (0.384, 0.0795, 0.001), (0.246, 0.0795, 0.001)], 1), &[], 0.0556, 0.0070), 0.05).warp(belly).pt(CANVAS));
    a.add(plate(&rrect(0.3175, 0.0835, 0.236, 0.0050, 0.0, 1), &[], 0.0504, 0.0008).warp(|p| vec3(p.x * lerp(1.0, 0.89, smoothstep(0.20, 0.47, -p.z)), p.y, p.z)).pt(DIAL));
    for f in [0.232, 0.446] { a.add(band(0.0236, 0.0120, 0.0018, 18).fwd().go(0.0, BORE, f).pt(DIAL)); a.add(block(0.0120, 0.010, 0.0105, 0.002).go(0.0, BORE + 0.0235, f).pt(DIAL)); a.add(screw(0.0034).go(0.0, BORE + 0.0290, f).pt(STEEL_DK)); }
}
/// Three survey-tripod legs folded forward under the barrel: slotted ivory rails, ink clamps, brass shoes.
fn legs(a: &mut Asm) {
    let (h, y) = (0.470, 0.0555); a.add(plate(&clip_rect(h - 0.012, y, 0.044, 0.024, 0.007), &[], 0.0360, 0.0030).pt(INK_DK));
    for s in [-1.0, 1.0] { a.add(dial(s * 0.0200, y, h, 0.0120, 0.0065, DIAL, INK)); }
    for (x, y0, drop, l) in [(-0.0125f32, y + 0.002, 0.012f32, 0.238), (0.0125, y + 0.002, 0.012, 0.238), (0.0, y - 0.006, 0.018, 0.214)] {
        let tilt = (drop / l).atan(); let put = |m: MeshData, d: f32| m.rx(-tilt).go(x, y0 - drop * d / l, h + d);
        a.add(put(plate(&rrect(0.0, 0.0, l - 0.030, 0.0115, 0.0, 1), &[rrect(-0.004, 0.0, l - 0.090, 0.0042, 0.0, 1)], 0.0092, 0.0018), l * 0.5).pt(IVORY));
        a.add(put(plate(&rrect(0.0, 0.0, 0.016, 0.0145, 0.0, 1), &[], 0.0114, 0.0016), l * 0.56).pt(INK));
        a.add(put(turn(&[(0.0, -0.016), (0.0072, -0.016), (0.0072, 0.002), (0.0042, 0.006), (0.0016, 0.024), (0.0, 0.024)], 0.0, 6).fwd(), l - 0.004).pt(DIAL));
    }
}
fn receiver(a: &mut Asm) {
    // ink chassis: tang, trigger bed and raked magazine well
    a.add(plate(&rnd(&[(-0.076, 0.052, 0.004), (0.074, 0.046, 0.004), (0.082, 0.026, 0.004), (0.146, 0.034, 0.004), (0.160, 0.048, 0.006), (0.200, 0.050, 0.0), (0.200, 0.074, 0.0), (-0.076, 0.074, 0.0)], 1), &[], 0.0420, 0.0040).pt(INK));
    // ivory frame: slim, tapering forward, stepped nose
    let o = rnd(&[(-0.086, 0.064, 0.0), (0.066, 0.064, 0.004), (0.084, 0.056, 0.004), (0.186, 0.056, 0.004), (0.206, 0.070, 0.004), (0.206, 0.104, 0.006), (0.180, 0.1190, 0.010), (-0.040, TOP, 0.004), (-0.086, 0.108, 0.006)], 1);
    let lean = |p: Vec3| vec3(p.x * lerp(1.0, 0.78, smoothstep(0.106, TOP + 0.003, p.y)), p.y, p.z);
    a.add(tessellate(plate(&o, &[], HW * 2.0, 0.0060), 0.13).warp(lean).pt(IVORY));
    a.add(plate(&rnd(&[(0.116, 0.0665, 0.003), (0.194, 0.0665, 0.003), (0.194, 0.0790, 0.003), (0.128, 0.0790, 0.0)], 1), &[], HW * 2.0 + 0.0022, 0.0009).pt(IVORY_DK));
    // ejection port: frame, dark well, brass bolt
    let (y, f) = (S.eject.y, -S.eject.z);
    a.add(plate(&clip_rect(f, y, 0.078, 0.0220, 0.007), &[clip_rect(f, y, 0.068, 0.0130, 0.005)], 0.0036, 0.0009).go(HW - 0.0004, 0.0, 0.0).pt(STEEL_DK)); a.add(plate(&rrect(f, y, 0.070, 0.0145, 0.0, 1), &[], 0.0014, 0.0).go(HW - 0.0002, 0.0, 0.0).pt(VOID)); a.add(plate(&rrect(f - 0.012, y, 0.044, 0.0104, 0.0025, 1), &[], 0.0024, 0.0008).go(HW, 0.0, 0.0).pt(DIAL));
    // left flank: cover plate, safety dial
    a.add(plate(&clip_rect(0.066, 0.0965, 0.074, 0.0220, 0.007), &[], 0.0024, 0.0009).go(-HW, 0.0, 0.0).pt(IVORY_DK)); a.add(plate(&rrect(0.066, 0.0965, 0.052, 0.0040, 0.0, 1), &[], 0.0032, 0.0).go(-HW - 0.0001, 0.0, 0.0).pt(INK)); a.add(dial(-HW - 0.0030, 0.0850, -0.028, 0.0110, 0.0070, DIAL, INK));
    a.add(screws(HW - 0.0002, 0.0038, &[(0.0735, -0.070)]).pt(STEEL));
    rarity_tag(a, HW - 0.0002, 0.0975, 0.152, 0.032, 0.0190, INK);
}
/// Bolt in its slot with a half-hoop pull on the right.
fn bolt(a: &mut Asm) {
    let f = -0.030; a.add(plate(&rrect(f + 0.006, 0.0985, 0.056, 0.0064, 0.0, 1), &[], 0.0014, 0.0).go(HW - 0.0002, 0.0, 0.0).pt(VOID));
    a.add(plate(&clip_rect(f, 0.0925, 0.018, 0.0340, 0.005), &[], 0.0060, 0.0016).go(HW + 0.0014, 0.0, 0.0).pt(STEEL_DK));
    let hoop = |t: f32| { let (s, c) = (PI * t).sin_cos(); let out = 0.0360 * s; g(HW + 0.002 + out * 0.92, 0.0915 + 0.0130 * c - 0.006 * s, f - out * 0.42) };
    let run = |a0: f32, a1: f32, n: usize| (0..=n).map(|i| hoop(a0 + (a1 - a0) * i as f32 / n as f32)).collect::<Vec<_>>();
    a.add(pal_core::mesh::tube(&run(0.0, 1.0, 9), &[0.0042], 6).pt(STEEL)); a.add(pal_core::mesh::tube(&run(0.30, 0.70, 4), &[0.0068], 8).pt(DIAL));
}
/// Short straight box raked like the rest of the family, brass round behind a slot, ivory shoe.
fn magazine(a: &mut Asm) {
    let (c, r) = (vec2(-S.mag.z, S.mag.y), 0.3491f32); let (s, k) = r.sin_cos(); let q = |p: &[(f32, f32)]| p.iter().map(|p| c + vec2(p.0 * k - p.1 * s, p.0 * s + p.1 * k)).collect::<Vec<_>>();
    a.add(plate(&q(&[(-0.0290, -0.026), (0.0290, -0.026), (0.0290, 0.040), (-0.0290, 0.040)]), &[], 0.0280, 0.0032).pt(BLUED)); a.add(plate(&q(&[(-0.0190, -0.012), (0.0190, -0.012), (0.0190, 0.014), (-0.0120, 0.014), (-0.0190, 0.007)]), &[], 0.0288, 0.0).pt(VOID));
    for d in [-0.0062, 0.0062] { let p = q(&[(0.0, d)])[0]; a.add(turn(&[(0.0, -0.0175), (0.0052, -0.0175), (0.0052, 0.004), (0.0018, 0.0175), (0.0, 0.0175)], 0.0, 6).fwd().rx(r).at(g(0.0108, p.y, p.x)).both().pt(DIAL)); }
    a.add(plate(&q(&[(-0.0330, -0.0350), (0.0300, -0.0350), (0.0330, -0.0300), (0.0330, -0.0190), (-0.0330, -0.0190)]), &[], 0.0340, 0.0030).pt(IVORY));
}
/// Ivory stock, one clipped corner at the upper rear, brass-rimmed circle right through it, ink cheek rest on two brass posts, thumb shelf.
fn stock(a: &mut Asm) {
    let (cy, cf, cr) = (0.0560, -0.2450, 0.0250); let hole = |r: f32| ngon(cf, cy, r, 14, 0.5);
    let o = rnd(&[(-0.080, 0.062, 0.0), (-0.128, 0.050, 0.030), (-0.222, 0.002, 0.018), (-0.290, -0.014, 0.012), (BUTT, -0.014, 0.0), (BUTT, 0.083, 0.003), (BUTT + 0.030, 0.113, 0.003), (-0.150, 0.110, 0.020), (-0.080, 0.108, 0.0)], 1);
    let waist = |p: Vec3| { let f = -p.z; vec3(p.x * lerp(1.10, 0.90, smoothstep(-0.300, -0.140, f)) * lerp(1.0, 0.86, smoothstep(0.085, 0.114, p.y)), p.y, p.z) };
    a.add(tessellate(plate(&o, &[hole(cr)], 0.0400, 0.0060), 0.11).warp(waist).pt(IVORY));
    a.add(plate(&hole(cr + 0.0045), &[hole(cr - 0.0035)], 0.0466, 0.0016).pt(DIAL));
    for i in 0..8 { let t = i as f32 / 8.0 * std::f32::consts::TAU; let r = cr + 0.0095; let l = if i % 2 == 0 { 0.0065 } else { 0.0040 }; a.add(slab(&rrect(0.0, 0.0, 0.0018, l, 0.0, 1), &[], 0.0462, 0.0).rz(t - FRAC_PI_2).at(vec3(t.cos() * r, t.sin() * r, 0.0)).ry(FRAC_PI_2).go(0.0, cy, cf).pt(INK)); }
    // cheek rest
    for f in [-0.150, -0.248] { a.add(rod(0.0055, 0.024, 0.001, 10).go(0.0, 0.104, f).pt(DIAL)); }
    a.add(plate(&rnd(&[(-0.116, 0.1235, 0.003), (-0.122, 0.1330, 0.006), (-0.160, 0.1385, 0.010), (-0.270, 0.1385, 0.004), (-0.284, 0.1290, 0.003), (-0.284, 0.1215, 0.003)], 1), &[], 0.0340, 0.0055).pt(LEATHER));
    a.add(dial(0.0185, 0.0850, -0.128, 0.0135, 0.0070, DIAL, INK)); a.add(dial(-0.0185, 0.0850, -0.128, 0.0135, 0.0070, DIAL, INK));
    stakes(a, 0.0205, 0.0885, -0.190, 0.0170, INK);
    // butt pad follows the clip
    a.add(plate(&rnd(&[(BUTT - 0.018, -0.010, 0.004), (BUTT + 0.002, -0.019, 0.0), (BUTT + 0.002, 0.086, 0.0), (BUTT - 0.004, 0.086, 0.002), (BUTT - 0.018, 0.074, 0.004), (BUTT - 0.013, 0.032, 0.03)], 1), &[], 0.0470, 0.0050).pt(RUBBER)); for i in 0..4 { a.add(block(0.0480, 0.0045, 0.0120, 0.001).go(0.0, 0.006 + 0.0190 * i as f32, BUTT - 0.0065).pt(COAL)); }
}
/// Palm grip under the frame: steeper than the pistol's, with a thumb shelf on both sides.
fn handle(a: &mut Asm) {
    let rake = 0.300f32; let (sn, cs) = rake.sin_cos(); let v = vec3(0.0, -sn, -cs); let w = 0.0186; let c = |u: f32, d: f32| vec2(-0.003 + u * cs - d * sn, -0.004 - u * sn - d * cs); let at = |d: f32| { let p = c(0.0, d); g(0.0, p.y, p.x) };
    a.add(grip(&[(at(-0.060), w * 0.90, 0.0300), (at(-0.040), w * 0.92, 0.0255), (at(-0.020), w, 0.0265), (at(-0.004), w * 1.02, 0.0248), (at(0.014), w * 1.02, 0.0268), (at(0.032), w, 0.0250), (at(0.050), w * 1.04, 0.0285), (at(0.062), w * 1.07, 0.0300)], v, 3.4, 12).pt(INK));
    let q = |p: &[(f32, f32)]| p.iter().map(|p| c(p.0, p.1)).collect::<Vec<_>>();
    a.add(plate(&q(&[(0.0150, -0.030), (-0.0090, -0.030), (-0.0165, -0.0225), (-0.0165, 0.040), (0.0150, 0.040)]), &[], w * 2.04 + 0.0030, 0.0016).pt(LEATHER)); for i in 0..4 { let d = -0.012 + 0.0125 * i as f32; a.add(plate(&q(&[(0.0100, d - 0.0060), (-0.0110, d), (-0.0110, d + 0.0045), (0.0100, d - 0.0015)]), &[], w * 2.04 + 0.0040, 0.0005).pt(LEATHER)); }
    for i in 0..4 { let p = c(-0.0262, -0.024 + 0.0150 * i as f32); a.add(block(w * 1.15, 0.0065, 0.0050, 0.0010).rx(-rake).go(0.0, p.y, p.x).pt(INK_LT)); }
    let p = c(0.0, 0.068); a.add(block(w * 2.40, 0.0110, 0.0640, 0.0030).rx(-rake).go(0.0, p.y, p.x).pt(IVORY));
    a.add(plate(&clip_rect(-0.058, 0.0590, 0.040, 0.0085, 0.003), &[], 0.0560, 0.0025).pt(INK_DK)); for i in 0..3 { a.add(block(0.0540, 0.0018, 0.0050, 0.0007).go(0.0, 0.0635, -0.048 - 0.0095 * i as f32).pt(INK_LT)); }
}
/// The instrument. Everything is placed from the optical axis; the rear glass is S.sight.
fn telescope(a: &mut Asm) {
    let (y, l, n) = (S.sight.y, -S.sight.z, NOSE_F); let r = 0.0205;
    // ring posts
    for (f, w) in [(0.000, 0.0170), (0.178, 0.0140)] {
        a.add(plate(&rnd(&[(f - w, TOP - 0.008, 0.0), (f + w, TOP - 0.008, 0.0), (f + w * 0.62, y - r + 0.003, 0.0), (f - w * 0.62, y - r + 0.003, 0.0)], 1), &[], 0.0180, 0.0025).pt(INK));
        a.add(band(r + 0.0050, 0.0165, 0.0020, 20).fwd().go(0.0, y, f).pt(DIAL)); a.add(block(0.0110, 0.0080, 0.0130, 0.0018).go(0.0, y + r + 0.0060, f).pt(DIAL)); a.add(screw(0.0034).go(0.0, y + r + 0.0102, f).pt(STEEL_DK));
    }
    // tube, eyepiece bell, objective bell with a deep shade
    a.add(along(&[(0.0, l + 0.020), (r, l + 0.020), (r, n - 0.080), (0.0, n - 0.080)], 0.0010, 20, y).pt(IVORY));
    a.add(along(&[(0.0200, l - 0.004), (0.0262, l - 0.004), (0.0262, l + 0.026), (0.0215, l + 0.036), (0.0, l + 0.036), (0.0, l + 0.002), (0.0200, l + 0.002), (0.0200, l - 0.004)], 0.0016, 20, y).pt(INK));
    a.add(along(&[(0.0, n - 0.092), (0.0225, n - 0.092), (0.0330, n - 0.060), (0.0330, n), (0.0290, n), (0.0290, n - 0.016), (0.0, n - 0.016)], 0.0018, 20, y).pt(INK));
    a.add(hoop(0.0195, 0.0278, 0.0070, 0.0016, 20).fwd().go(0.0, y, l - 0.0030).pt(DIAL)); a.add(hoop(0.0285, 0.0352, 0.0080, 0.0018, 20).fwd().go(0.0, y, n - 0.0050).pt(DIAL));
    a.add(rod(0.0202, 0.0024, 0.0, 20).fwd().go(0.0, y, l).pt(LENS)); a.add(rod(0.0292, 0.0030, 0.0, 20).fwd().go(0.0, y, n - 0.0165).pt(LENS));
    // reticle hint: thin ink cross and a coral centre on the rear glass
    a.add(rod(0.0016, 0.0008, 0.0, 6).fwd().go(0.0, y, l - 0.0006).pt(CORAL.glow(110)));
    // trunnion block with elevation drum on top and the graduated circle on the left
    let c = 0.088; a.add(plate(&clip_rect(c, y, 0.052, 0.0500, 0.012), &[], 0.0480, 0.0045).pt(INK));
    a.add(slab(&knurl(0.0142, 0.0158, 12), &[], 0.0130, 0.0020).rx(-FRAC_PI_2).go(0.0, y + 0.0320, c).pt(DIAL)); a.add(rod(0.0100, 0.0030, 0.0010, 12).go(0.0, y + 0.0382, c).pt(INK)); a.add(screw(0.0036).go(0.0, y + 0.0412, c).pt(STEEL_LT));
    a.add(rod(0.0245, 0.0060, 0.0014, 16).right().go(-0.0300, y, c).pt(DIAL)); a.add(rod(0.0190, 0.0074, 0.0008, 14).right().go(-0.0308, y, c).pt(IVORY)); a.add(dial(-0.0335, y, c, 0.0100, 0.0070, DIAL, INK));
    // side eyepiece: elbow out of the block, then back towards the shooter
    let x = 0.0440; a.add(rod(0.0112, 0.0260, 0.0012, 14).right().go(0.0200, y + 0.004, c).pt(DIAL)); a.add(block(0.0240, 0.0240, 0.0240, 0.0040).go(x, y + 0.004, c).pt(IVORY));
    a.add(along(&[(0.0, c - 0.0640), (0.0098, c - 0.0640), (0.0098, c - 0.0100), (0.0, c - 0.0100)], 0.0010, 10, y + 0.004).at(vec3(x, 0.0, 0.0)).pt(INK)); a.add(along(&[(0.0085, c - 0.0720), (0.0128, c - 0.0720), (0.0128, c - 0.0560), (0.0098, c - 0.0500), (0.0085, c - 0.0500), (0.0085, c - 0.0720)], 0.0012, 10, y + 0.004).at(vec3(x, 0.0, 0.0)).pt(DIAL)); a.add(rod(0.0088, 0.0020, 0.0, 20).fwd().go(x, y + 0.004, c - 0.0690).pt(LENS));
    // level vial along the top of the tube
    let (v, vy) = (0.140, y + r + 0.0060); a.add(rod(0.0056, 0.0400, 0.0010, 10).fwd().go(0.0, vy, v - 0.020).pt(pt(Mat::Plastic, 0xC8E05A, 0.0).glow(14))); for d in [-0.0200, 0.0200] { a.add(band(0.0075, 0.0055, 0.0010, 8).fwd().go(0.0, vy, v + d).pt(DIAL)); } a.add(rod(0.0059, 0.0070, 0.0, 10).fwd().go(0.0, vy, v - 0.0035).pt(IVORY)); a.add(block(0.0085, 0.0060, 0.0460, 0.0010).go(0.0, y + r + 0.0005, v).pt(INK));
}
