//! BRACK & DAUGHTERS "Snatchblock" tactical shotgun, the quick little sister of the pump: a bare-steel barrel with a riveted boiler sleeve, lashed into a
//! blunt-bowed pram hull, cartridges stacked in a tall two-wheel rigger's block that hangs from a pin, a rope-served grip, a mooring cleat that holds the ring
//! sight, and a ship's rudder hung on pintles as the stock. Told from the pump by its open stock, hanging block and pale barrel.
use super::pump::*;
use super::*;
use pal_core::math::fbm3;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI};
const BORE: f32 = 0.090; const MUZZLE: f32 = 0.460; const UNDER: f32 = 0.020; const SIGHT: f32 = 0.160; const SIGHT_F: f32 = 0.030; const HW: f32 = 0.0320; const R: f32 = 0.0262; const TOP: f32 = 0.133;
/// Axle of the pulley block (forward, y) and its rake: it hangs plumb.
const AXLE: (f32, f32) = (0.121, -0.017); const RAKE: f32 = 0.0;
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, UNDER, 0.285), eject: g(HW + 0.0020, 0.098, 0.052), mag: g(0.0, AXLE.1, AXLE.0), sight: g(0.0, SIGHT, SIGHT_F) };

pub fn build() -> Built { finish(asm(true)) }
/// The unfinished parts. `asm(false)` leaves out all painted wear, for the bake.
pub fn asm(toned: bool) -> Asm { with_tone(toned, |a| {
    barrel(a); fore_end(a); receiver(a); block_mag(a); cleat(a); rudder(a);
    served_grip(a); trigger(a, 0.022, 0.066, 0.047, 0.036, STEEL_DK, DIAL);
}) }
fn blotch(x: f32, y: f32, f: f32, k: f32, seed: u32) -> f32 { fbm3(vec3(x, y, f) * k, 2, seed) }
/// Heat-darkened barrel steel, a clear step darker than the rope that lashes it.
const BLUED: Pt = pt(Mat::MetalPainted, 0x59626B, 0.0);
/// Plain barrel, sooty towards the muzzle, with its sleeve and chock.
fn barrel(a: &mut Asm) {
    let j = gun_tube(R, 0.160, 0.432, BORE, 4).pt(BLUED);
    a.add(tone(j, |_, y, f| (lerp(0.55, 1.05, smoothstep(BORE - R, BORE + R, y)), SOOT, 0.45 * smoothstep(0.350, 0.425, f) + 0.10 * saturate(blotch(0.0, y, f, 30.0, 3) * 2.0))));
    // boiler sleeve riveted round the barrel between the lashings (the barrel itself is solid)
    a.add(tone(turn(&[(R - 0.001, 0.0), (R + 0.0026, 0.0018), (R + 0.0026, 0.0762), (R - 0.001, 0.0780)], 0.0, 22).fwd().go(0.0, BORE, 0.2550).pt(TEAL_B), |x, y, f| (0.60 + 9.0 * (y - BORE).max(-0.02), SOOT, 0.14 * saturate(blotch(x, y, f, 30.0, 19) * 2.0))));
    for f in [0.2630, 0.3250] { for w in [0.42f32, 1.12] { let (s, c) = w.sin_cos(); a.add(nail(0.0044).rz(-w).at(g(s * (R + 0.0026), BORE + c * (R + 0.0026), f)).both().pt(DIAL)); } }
    // square chock muzzle with a round bore, and a brass-bound ring worn to steel behind it
    let ring_ = turn(&[(R - 0.001, 0.0), (R + 0.0022, 0.0), (R + 0.0036, 0.0020), (R + 0.0040, 0.0075), (R + 0.0036, 0.0130), (R + 0.0022, 0.0150), (R - 0.001, 0.0150)], 0.0, 20).fwd().go(0.0, BORE, 0.4090).pt(DIAL); a.add(tone(ring_, |x, y, f| (1.0, BARE.col, 0.85 * smoothstep(0.10, 0.22, blotch(x, y, f, 55.0, 14)))));
    let q: Vec<Vec<Vec3>> = [(0.427, 0.0280, 5.0), (0.4310, 0.0365, 5.0), (0.4480, 0.0375, 5.0), (0.4530, 0.0345, 5.0), (0.4600, 0.0318, 3.4), (0.4600, 0.0242, 2.0), (0.4585, 0.0226, 2.0), (0.4330, 0.0226, 2.0)].iter().map(|&(f, h, e)| ring(g(0.0, BORE, f), Vec3::X * h, Vec3::Y * h, e, 20)).collect();
    a.add(tone(skin(&q, 40.0).pt(TEAL_B), |x, y, f| { let r = vec2(x, y - BORE).length(); if r < 0.0234 && f < 0.4595 { return (0.2, SOOT, 0.9) } let n = 0.75 + 0.6 * blotch(x, y, f, 60.0, 8); (0.92, if r < 0.034 && f > 0.4590 { BARE.col } else { SOOT }, saturate(n) * smoothstep(0.428, 0.4540, f) * 0.80) }));
    for s in [-1.0f32, 1.0] { a.add(flakes(s * 0.0382, &[(0.4335, 0.106, 0.010, 0.0040, 1.4), (0.4440, 0.076, 0.012, 0.0036, 1.7), (0.4400, 0.094, 0.013, 0.0014, 0.5)]).pt(BARE)); }
    a.add(rivet(0.0044).go(0.0, BORE + 0.0368, 0.4395).pt(DIAL));
}
/// Pram dinghy: three wide planks a side, square section, flat raised bow.
fn hull(crown: f32) -> Hull { let k = UNDER + 0.0070; Hull { crown, full: 0.66, st: vec![[0.168, 0.0800, k + 0.0040, 0.0318, 0.007], [0.205, 0.0790, k + 0.0008, 0.0352, 0.007], [0.250, 0.0785, k, 0.0368, 0.007], [0.300, 0.0785, k, 0.0368, 0.007], [0.335, 0.0795, k + 0.0040, 0.0358, 0.007], [0.362, 0.0815, k + 0.0125, 0.0338, 0.007], [0.386, 0.0845, k + 0.0250, 0.0312, 0.007]] } }
fn fore_end(a: &mut Asm) {
    let h = hull(0.0); a.add(tone(tessellate(h.planked(3, 0.0034, OILED), 0.09), |x, y, f| (lerp(0.74, 1.08, smoothstep(0.03, 0.08, y)), GRIME, 0.30 * saturate(1.0 - ((f - 0.285) / 0.045).powi(2)) * smoothstep(0.075, 0.035, y) + 0.12 * saturate(blotch(x, y, f, 26.0, 4) * 2.0))));
    a.add(h.wale(0.169, 0.385, 4, 0.0, 0.0074, 0.0088).both().pt(TIMBER_DK));
    let keel: Vec<Vec3> = h.st.iter().map(|s| g(0.0, s[2] - 0.0024, s[0])).collect(); a.add(strip(&keel, 0.0135, 0.0092).pt(STEEL_LT));
    a.add(h.nails(0.42, 0.0024, 0.0030, &[0.262, 0.326]).pt(DIAL));
    // flat bow plate with a ring bolt
    a.add(slab(&h.outline(0.386, 0.0044), &[], 0.0080, 0.0022).go(0.0, 0.0, 0.3885).pt(TEAL_B)); for x in [-0.021, 0.021] { a.add(nail(0.0044).fwd().go(x, 0.0735, 0.3922).pt(DIAL)); } a.add(hoop(0.0045, 0.0078, 0.0034, 0.0, 9).fwd().go(0.0, 0.0500, 0.3945).pt(STEEL_LT));
    // rope lashings hold jacket and hull together
    let l = hull(BORE + R - 0.0770); for (f0, f1) in [(0.2150, 0.2400), (0.3475, 0.3655)] { a.add(tone(l.whip(f0, f1, 3, 0.0078).pt(ROPE), |x, y, f| (lerp(0.70, 1.0, smoothstep(0.02, 0.10, y)), GRIME, 0.10 + 0.22 * saturate(blotch(x, y, f, 40.0, 6) * 2.0)))); }
}
fn lean(p: Vec3) -> Vec3 { vec3(p.x * lerp(1.0, 0.80, smoothstep(0.112, 0.136, p.y)), p.y, p.z) }
fn receiver(a: &mut Asm) {
    // boxy dark body, one clipped corner at the upper rear
    let o = rnd(&[(-0.088, 0.052, 0.004), (0.062, 0.047, 0.004), (0.166, 0.047, 0.005), (0.176, 0.057, 0.004), (0.176, 0.121, 0.006), (0.164, TOP, 0.006), (-0.060, TOP, 0.0), (-0.088, 0.106, 0.0)], 2);
    let body = tessellate(plate(&o, &[], HW * 2.0, 0.0060), 0.065).warp(lean).pt(TEAL_B);
    a.add(tone(body, |x, y, f| (0.50 + 5.6 * (y - 0.048), GRIME, 0.30 * saturate((0.070 - y) / 0.02) * saturate((0.075 - f) / 0.05) + 0.14 * saturate(blotch(x, y, f, 22.0, 2) * 2.2))));
    // lighter shell plate lapped over the front half, riveted along the lap like hull plating
    let sh = plate(&rnd(&[(0.092, 0.0600, 0.003), (0.171, 0.0600, 0.003), (0.171, 0.112, 0.003), (0.106, 0.112, 0.0), (0.092, 0.099, 0.0)], 2), &[], HW * 2.0 + 0.0040, 0.0016);
    a.add(tone(tessellate(sh, 0.08).pt(TEAL_A), |x, y, f| (0.60 + 5.0 * (y - 0.058), GRIME, 0.20 * smoothstep(0.075, 0.060, y) + 0.12 * saturate(blotch(x, y, f, 28.0, 5) * 2.0))));
    studs(a, HW + 0.0018, 0.0058, &[(0.0885, 0.1005), (0.0685, 0.1625)]); stakes(a, HW + 0.0024, 0.0860, 0.1310, 0.021, UNDERCOAT);
    // ejection port: brass frame, dark well, bright bolt; timber toggle for charging in a slot behind it
    let (y, f) = (S.eject.y, -S.eject.z); a.add(plate(&clip_rect(f, y, 0.068, 0.029, 0.008), &[clip_rect(f, y, 0.057, 0.0185, 0.0055)], 0.0040, 0.0010).go(HW, 0.0, 0.0).pt(DIAL)); a.add(plate(&rrect(f, y, 0.059, 0.020, 0.0, 1), &[], 0.0012, 0.0).go(HW + 0.0002, 0.0, 0.0).pt(VOID)); a.add(plate(&rrect(f - 0.009, y, 0.038, 0.0150, 0.0025, 1), &[], 0.0026, 0.0008).go(HW + 0.0007, 0.0, 0.0).pt(STEEL_LT));
    a.add(plate(&rrect(-0.022, 0.1005, 0.056, 0.0062, 0.0, 1), &[], 0.0016, 0.0).go(HW, 0.0, 0.0).pt(VOID)); a.add(rod(0.0044, 0.018, 0.0, 8).right().go(HW - 0.004, 0.1005, -0.006).pt(STEEL_LT)); a.add(turn(&[(0.0, 0.0), (0.0062, 0.0), (0.0062, 0.004), (0.0086, 0.011), (0.0094, 0.019), (0.0070, 0.0245), (0.0, 0.0262)], 0.0, 10).right().go(HW + 0.0045, 0.1005, -0.006).pt(OILED));
    // left flank: riveted repair patch in cream undercoat
    a.add(plate(&clip_rect(0.030, 0.0960, 0.066, 0.036, 0.010), &[], 0.0028, 0.0010).go(-HW, 0.0, 0.0).pt(UNDERCOAT)); for (y, f) in [(0.084, 0.004), (0.084, 0.056), (0.108, 0.056)] { a.add(nail(0.0030).rz(FRAC_PI_2).go(-HW - 0.0012, y, f).pt(STEEL_DK)); }
    enamel_boss(a, HW, 0.0765, -0.0600);
    // wear: chips where the hand drags along the lower edge and at the front corners, long scratches behind the block
    for s in [-1.0f32, 1.0] { a.add(flakes(s * (HW + 0.0007), &[(-0.079, 0.099, 0.013, 0.0060, 0.9), (-0.080, 0.062, 0.010, 0.0050, 1.5), (0.030, 0.0550, 0.016, 0.0036, 0.1), (0.074, 0.0555, 0.011, 0.0044, -0.2)]).pt(UNDERCOAT)); a.add(flakes(s * (HW + 0.0013), &[(-0.0795, 0.0995, 0.007, 0.0030, 0.9), (0.029, 0.0550, 0.009, 0.0018, 0.1), (0.0735, 0.0555, 0.006, 0.0022, -0.2), (-0.030, 0.0700, 0.030, 0.0009, 0.35), (-0.022, 0.0675, 0.022, 0.0008, 0.42), (0.042, 0.0720, 0.026, 0.0009, -0.25)]).pt(BARE));
        a.add(flakes(s * (HW + 0.0027), &[(0.1665, 0.0780, 0.008, 0.0040, 1.3), (0.1450, 0.1090, 0.016, 0.0028, 0.0), (0.1450, 0.0680, 0.024, 0.0009, 0.2)]).pt(UNDERCOAT)); }
    // breech band
    a.add(rod(0.0305, 0.012, 0.002, 18).fwd().go(0.0, BORE, 0.172).pt(DIAL));
}
/// Rigger's pulley block: two timber cheeks, steel strap and axle, cartridges round the wheel between them.
fn block_mag(a: &mut Asm) {
    const W: [(f32, f32); 9] = [(0.0600, 0.0190), (0.0460, 0.0275), (0.0180, 0.0315), (-0.0060, 0.0295), (-0.0280, 0.0215), (-0.0460, 0.0235), (-0.0620, 0.0225), (-0.0780, 0.0130), (-0.0840, 0.0050)];
    let side = |inset: f32| -> Vec<Vec2> { let k = 1.0 - inset * 12.0; W.iter().filter(|v| v.1 > inset + 0.001).map(|&(y, w)| vec2(w - inset, y * k)).chain(W.iter().rev().filter(|v| v.1 > inset + 0.001).map(|&(y, w)| vec2(inset - w, y * k))).rev().collect() };
    let half = |y: f32| W.windows(2).find(|v| y <= v[0].0 && y >= v[1].0).map_or(0.02, |v| lerp(v[0].1, v[1].1, (v[0].0 - y) / (v[0].0 - v[1].0)));
    let put = |m: MeshData| m.rx(RAKE).at(g(0.0, AXLE.1, AXLE.0)); let mut t = Asm::default();
    // cartridges stacked in two upright columns between the cheeks, following the block's waist
    t.add(plate(&side(0.0110), &[], 0.0300, 0.0).pt(STEEL_DK));
    let shell = |r: f32, h: f32| turn(&[(r, 0.0), (r, h)], 0.0, 9).right();
    for i in 0..5 { let y = 0.0290 - 0.0212 * i as f32; for s in [-1.0f32, 1.0] { let p = g(-0.0145, y, s * (half(y) - 0.0106)); t.add(shell(0.0098, 0.0290).at(p).pt(BAND[0])); t.add(shell(0.0104, 0.0095).at(p - Vec3::X * 0.0003).pt(DIAL)); } }
    let grain = |x: f32, y: f32, f: f32| (lerp(1.12, 0.66, smoothstep(0.010, 0.085, vec2(f * 1.6, y).length())), GRIME, 0.16 * saturate(blotch(x, y, f, 34.0, 7) * 2.0));
    t.add(tone(plate(&side(0.0), &[], 0.0150, 0.0044).pt(OILED), grain).at(vec3(0.0232, 0.0, 0.0)).both()); t.add(tone(plate(&side(0.0065), &[], 0.0040, 0.0016).pt(OILED), grain).at(vec3(0.0315, 0.0, 0.0)).both());
    // steel strap up to the pin in the well, a large and a small axle
    let sw = 0.0075; t.add(plate(&rnd(&[(-sw, -0.0720, 0.004), (sw, -0.0720, 0.004), (sw, 0.066, 0.0), (-sw, 0.066, 0.0)], 2), &[], 0.0036, 0.0012).at(vec3(0.0344, 0.0, 0.0)).both().pt(STEEL_LT));
    t.add(turn(&[(0.0165, -0.002), (0.0165, 0.0022), (0.0155, 0.0032), (0.0122, 0.0032), (0.0108, 0.0066), (0.0, 0.0072)], 0.0, 12).right().at(vec3(0.0350, 0.0060, 0.0)).both().pt(DIAL)); t.add(hexnut(0.0420, 0.0060, 0.0, 0.0056, 0.0050, STEEL_DK).both());
    t.add(turn(&[(0.0112, -0.002), (0.0108, 0.0028), (0.0060, 0.0052), (0.0, 0.0056)], 0.0, 10).right().at(vec3(0.0350, -0.0500, 0.0)).both().pt(DIAL));
    for s in [-1.0f32, 1.0] { t.add(flakes(s * 0.0344, &[(0.016, -0.018, 0.018, 0.0012, 1.2), (-0.019, 0.024, 0.015, 0.0012, 1.3), (0.018, 0.026, 0.010, 0.0030, 1.2), (-0.012, -0.046, 0.016, 0.0010, 1.5)]).pt(DENT)); }
    // becket: rope pull loop at the tail
    let lp: Vec<Vec3> = (0..=8).map(|i| { let (s, c) = (PI * (1.0 + i as f32 / 8.0)).sin_cos(); g(0.0, -0.0790 + s * 0.0170, c * 0.0100) }).collect(); t.add(tube(&lp, &[0.0038], 7).pt(ROPE)); a.add(put(t.0));
    // steel well collar on the receiver
    let c = rnd(&[(0.0690, 0.0580, 0.003), (0.0660, 0.0260, 0.004), (0.0780, 0.0240, 0.004), (0.0900, 0.0400, 0.012), (0.1500, 0.0370, 0.014), (0.1740, 0.0160, 0.004), (0.1850, 0.0180, 0.004), (0.1820, 0.0580, 0.0)], 1);
    a.add(tone(plate(&c, &[], HW * 2.0 + 0.0130, 0.0030).pt(TEAL_B), |_, y, _| (lerp(0.55, 0.85, smoothstep(0.016, 0.056, y)), GRIME, 0.10))); studs(a, HW + 0.0063, 0.0050, &[(0.0490, 0.1740)]);
    // the well is the hanger: the strap hangs from this brass pin, and the steel lever with its worn thumb pad draws it
    let x = HW + 0.0065; a.add(plate(&rnd(&[(0.1130, 0.0425, 0.004), (0.1480, 0.0445, 0.002), (0.1600, 0.0400, 0.003), (0.1610, 0.0500, 0.003), (0.1480, 0.0530, 0.002), (0.1130, 0.0535, 0.004)], 1), &[], 0.0050, 0.0010).go(x, 0.0, 0.0).both().pt(STEEL_LT));
    a.add(turn(&[(0.0078, 0.0), (0.0078, 0.0048), (0.0050, 0.0064), (0.0, 0.0066)], 0.0, 10).right().go(x, 0.0480, 0.1210).both().pt(DIAL));
}
/// Mooring cleat on the top cover: its horns are the carrying handle, the ring sight stands between them. A brass rowlock guards the bead.
fn cleat(a: &mut Asm) {
    let (y, f) = (SIGHT, SIGHT_F); let t = TOP - 0.003;
    a.add(deck(&rrect(0.0, f, 0.0320, 0.104, 0.005, 2), &[], 0.0060, 0.0016).go(0.0, TOP + 0.0006, 0.0).pt(TEAL_A)); for (x, d) in [(0.0, -0.046), (0.0, 0.046)] { a.add(nail(0.0048).go(x, TOP + 0.0034, f + d).pt(DIAL)); }
    let c = rnd(&[(f - 0.026, t, 0.0), (f + 0.026, t, 0.0), (f + 0.022, y - 0.0165, 0.006), (f + 0.052, y - 0.0125, 0.005), (f + 0.068, y - 0.0055, 0.004), (f + 0.064, y + 0.0005, 0.004), (f + 0.040, y - 0.0045, 0.010), (f, y - 0.0085, 0.0), (f - 0.040, y - 0.0045, 0.010), (f - 0.064, y + 0.0005, 0.004), (f - 0.068, y - 0.0055, 0.004), (f - 0.052, y - 0.0125, 0.005), (f - 0.022, y - 0.0165, 0.006)], 2);
    a.add(tone(plate(&c, &[], 0.0150, 0.0034).pt(STEEL_LT), |_, y, _| (lerp(0.66, 1.05, smoothstep(TOP, SIGHT, y)), GRIME, 0.0)));
    porthole(a, y, f, 0.0112, 0.0176, DIAL);
    // rowlock front sight
    let f = 0.3565; let b = BORE + R; a.add(slab(&rnd(&[(-0.0045, b - 0.002, 0.0), (0.0045, b - 0.002, 0.0), (0.0045, y - 0.0200, 0.004), (0.0150, y - 0.0130, 0.008), (0.0155, y + 0.0060, 0.002), (0.0110, y + 0.0060, 0.002), (0.0100, y - 0.0090, 0.007), (-0.0100, y - 0.0090, 0.007), (-0.0110, y + 0.0060, 0.002), (-0.0155, y + 0.0060, 0.002), (-0.0150, y - 0.0130, 0.008), (-0.0045, y - 0.0200, 0.004)], 1), &[], 0.0090, 0.0016).go(0.0, 0.0, f).pt(DIAL));
    a.add(block(0.0026, 0.0130, 0.0040, 0.0006).go(0.0, y - 0.0065, f).pt(STEEL_DK)); a.add(block(0.0040, 0.0034, 0.0046, 0.0009).go(0.0, y - 0.0004, f).pt(BAND[0]));
}
/// Rudder stock: open steel frame, two pintle hinges with straps, planked blade with a painted waterline and a worn trailing edge.
fn rudder(a: &mut Asm) {
    let fr = plate(&rnd(&[(-0.070, 0.054, 0.0), (-0.104, 0.044, 0.014), (-0.166, -0.014, 0.008), (-0.183, -0.014, 0.0), (-0.183, 0.122, 0.0), (-0.160, 0.125, 0.004), (-0.070, 0.118, 0.0)], 2), &[rnd(&[(-0.102, 0.070, 0.008), (-0.160, 0.018, 0.008), (-0.160, 0.096, 0.008), (-0.102, 0.094, 0.008)], 2)], 0.0250, 0.0040);
    a.add(tone(tessellate(fr, 0.08).pt(TEAL_B), |_, y, f| (0.55 + 3.4 * (y + 0.01), GRIME, 0.25 * smoothstep(-0.150, -0.180, f))));
    let te = |y: f32| lerp(-0.2660, -0.2380, smoothstep(-0.05, 0.13, y)); let w = 0.0340;
    let blade = rnd(&[(-0.184, -0.042, 0.008), (-0.246, -0.052, 0.016), (te(-0.036), -0.036, 0.014), (te(0.010), 0.010, 0.0), (te(0.060), 0.060, 0.0), (te(0.110), 0.110, 0.008), (-0.226, 0.125, 0.008), (-0.184, 0.127, 0.006)], 2);
    a.add(tone(tessellate(plate(&blade, &[], w, 0.0055), 0.055).pt(OILED), |x, y, f| (lerp(0.76, 1.10, smoothstep(-0.05, 0.12, y)), if f < -0.225 { 0xD8A873 } else { GRIME }, 0.34 * smoothstep(-0.232, -0.262, f) + 0.14 * saturate(blotch(x, y, f, 24.0, 9) * 2.0))));
    for (f0, f1) in [(-0.2060, -0.2100), (-0.2270, -0.2370)] { a.add(plate(&pts(&[(f0 - 0.0008, 0.1180), (f1 - 0.0008, 0.0060), (f1 + 0.0008, 0.0060), (f0 + 0.0008, 0.1180)]), &[], w + 0.0014, 0.0).pt(DENT)); }
    // cream below the waterline, thin ink boot-top
    let wl = plate(&rnd(&[(-0.1845, -0.0405, 0.006), (-0.2450, -0.0500, 0.015), (te(-0.036) + 0.0010, -0.0350, 0.013), (te(0.001) + 0.0010, 0.0010, 0.0), (-0.1845, 0.0040, 0.0)], 3), &[], w + 0.0022, 0.0050);
    a.add(tone(wl.pt(BAND[1]), |x, y, f| (lerp(0.80, 1.0, smoothstep(-0.05, 0.0, y)), 0x8E9A78, 0.26 * smoothstep(-0.02, -0.05, y) + 0.12 * saturate(blotch(x, y, f, 40.0, 1) * 2.0)))); a.add(plate(&pts(&[(-0.1845, 0.0035), (te(0.001) + 0.0012, 0.0005), (te(0.007) + 0.0012, 0.0065), (-0.1845, 0.0095)]), &[], w + 0.0026, 0.0010).pt(STEEL_DK));
    // pintles, gudgeon straps, rivets
    for y in [0.0950, 0.0270] { a.add(rod(0.0125, 0.0230, 0.0022, 10).go(0.0, y - 0.0115, -0.1800).pt(STEEL_LT)); a.add(plate(&pts(&[(-0.2310, y - 0.0065), (-0.1800, y - 0.0085), (-0.1800, y + 0.0085), (-0.2280, y + 0.0070), (-0.2330, y + 0.0030)]), &[], w + 0.0060, 0.0014).pt(STEEL_LT)); studs(a, w * 0.5 + 0.0028, 0.0042, &[(y, -0.2100)]); } a.add(rivet(0.0072).go(0.0, 0.1235, -0.1760).pt(DIAL));
    for s in [-1.0f32, 1.0] { let x = s * w * 0.5; a.add(flakes(x + s * 0.0008, &[(-0.216, 0.062, 0.020, 0.0014, 0.9), (-0.196, 0.070, 0.014, 0.0012, 1.2), (-0.228, 0.112, 0.012, 0.0030, 0.6), (-0.245, 0.046, 0.013, 0.0032, 1.4)]).pt(DENT)); a.add(flakes(x + s * 0.0018, &[(-0.2480, -0.034, 0.014, 0.0060, 0.7), (-0.2090, -0.040, 0.016, 0.0044, 0.1), (-0.2560, -0.010, 0.010, 0.0044, 1.4)]).pt(TIMBER_DK)); }
    // butt: rubber strip on the trailing edge between brass caps
    let pad = |y0: f32, y1: f32, d: f32| { let m = (y0 + y1) * 0.5; rnd(&[(te(y0) + 0.004, y0, 0.0), (te(m) + 0.004, m, 0.0), (te(y1) + 0.004, y1, 0.0), (te(y1) - d, y1, 0.004), (te(m) - d, m, 0.0), (te(y0) - d, y0, 0.004)], 2) };
    a.add(tone(tessellate(plate(&pad(-0.026, 0.104, 0.0130), &[], 0.0400, 0.0045), 0.07).pt(RUBBER), |x, y, f| (1.0, 0x8A8580, 0.30 * saturate(0.4 + blotch(x, y, f, 45.0, 11)) * smoothstep(-0.250, -0.275, f)))); for y in [-0.020, 0.098] { a.add(plate(&pad(y - 0.0080, y + 0.0080, 0.0150), &[], 0.0424, 0.0026).pt(DIAL)); }
    for i in 0..5 { let y = 0.004 + 0.0175 * i as f32; a.add(block(0.0300, 0.0056, 0.0050, 0.0).go(0.0, y, te(y) - 0.0128).pt(COAL)); }
}
/// Grip served with tarred line: pale against the dark receiver, greasy where the palm closes on it, steel heel shoe.
fn served_grip(a: &mut Asm) {
    let v = vec3(0.0, 0.26, -1.0); let vn = v.normalize(); let at = |t: f32| g(0.0, 0.056 - 0.108 * t, 0.010 - 0.066 * t + 0.022 * t * t); let wd = |t: f32| (lerp(0.0160, 0.0184, smoothstep(0.0, 0.5, t)), lerp(0.0270, 0.0246, smoothstep(0.0, 0.3, t)) + 0.0016 * smoothstep(0.7, 1.0, t));
    let k = 20; let r: Vec<Vec<Vec3>> = (0..=k).map(|i| { let t = 0.06 + 0.84 * i as f32 / k as f32; let (w, d) = wd(t); let o = if i % 2 == 1 { 0.0026 } else { 0.0 }; ring(at(t), Vec3::X * (w + o), vn * (d + o), 2.6, 12) }).collect();
    a.add(tone(skin(&r, 70.0).pt(ROPE), |_, y, _| (0.92 + 1.6 * y, 0x5E4632, 0.14 + 0.62 * saturate(1.0 - ((y - 0.004) / 0.034).powi(2)))));
    let (w, d) = (0.0212, 0.0300); a.add(grip(&[(at(0.88), w, d), (at(1.0), w + 0.0010, d + 0.0022)], v, 3.0, 10).pt(STEEL_DK)); a.add(rivet(0.0048).right().at(at(0.945) + Vec3::X * w).both().pt(DIAL)); a.add(grip(&[(at(0.0), 0.0192, 0.0310), (at(0.075), 0.0186, 0.0290)], v, 3.0, 10).pt(STEEL_DK));
}

#[cfg(test)]
mod tests {
    use super::*;
    /// The bake reads one paint per part: without tone, a gun must come apart into a short list of paints, and toned geometry must be gone.
    #[test]
    fn bake_version_has_flat_paints() {
        for (n, f) in [("pump", super::super::pump::asm as fn(bool) -> Asm), ("tac", asm)] {
            let paints = |t: bool| paint_parts(f(t)).iter().map(|p| format!("{:?} {:06x}", p.mat, p.col)).collect::<Vec<_>>();
            let (on, off) = (paints(true), paints(false)); println!("{n}: {} paints toned, {} plain: {off:?}", on.len(), off.len());
            assert!(off.len() <= 20 && off.len() < on.len()); assert!(f(false).0.tris() < f(true).0.tris());
        }
    }
}
