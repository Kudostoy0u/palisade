//! Full-size 9 mm service pistol, the open-topped type: slide with a long cut that lays the barrel bare, ring hammer, hooked trigger guard, tang with a
//! deep web, broad straight grip with screwed panels. Shapes measured on photos of the real gun and scaled to the published 217 x 137 mm.
//! Our own drawing: plain chequered panels without a badge, own numbers, no maker's or model name.
use super::outline::*;
use super::*;
/// Bore height, muzzle face, front face of the slide, breech face (rear end of the barrel), rear end of the front ring.
const BORE: f32 = 0.0568; const MUZZLE: f32 = 0.1629; const NOSE: f32 = 0.1548; const BREECH: f32 = 0.0394; const RING: f32 = 0.1312;
/// Top of the frame, where the slide runs; front end of the frame; half widths of slide, frame and grip panels (GUESS, 28 mm slide and 35 mm grip); barrel radius.
const DECK: f32 = 0.0405; const FRONT: f32 = 0.1386; const HW: f32 = 0.0142; const FW: f32 = 0.0136; const GW: f32 = 0.0175; const TUBE: f32 = 0.0071;
/// Underside of the grip, height of both sights, bottom of the hammer slot in the slide.
const FOOT: f32 = -0.0613; const SIGHT: f32 = 0.0692; const SLOT: f32 = -0.0120;
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(-GW, -0.0200, -0.0140), eject: g(0.0078, 0.0600, BREECH), mag: g(0.0, -0.0679, -0.0175), sight: g(0.0, SIGHT, -0.0135) };
pub const TRIGGER_PIN: Vec3 = g(0.0, 0.0312, 0.0341); pub const HAMMER_PIN: Vec3 = g(0.0, 0.0355, -0.0274);
/// Backward travel of the slide (GUESS); angle of the cocked hammer; the magazine leaves along the grip.
pub const SLIDE_TRAVEL: f32 = 0.0470; pub const COCKED: f32 = 0.85; pub const RAKE: Vec3 = Vec3::new(0.0, -0.9716, 0.2368);

/// Finishes of docs/ART_BIBLE.md section 7: blued slide and controls, matt frame, grey steel barrel, bare steel, black polymer, rubber black for gaps, brass, red mark.
const DARK: Pt = pt(Mat::GunMetal, 0x42464B, 0.20); const FRAME: Pt = pt(Mat::MetalPainted, 0x42464B, 0.16); const STEEL: Pt = pt(Mat::GunMetal, 0x54585C, 0.20); const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.20);
const POLY: Pt = pt(Mat::GunPolymer, 0x303235, 0.16); const PAD: Pt = pt(Mat::Rubber, 0x282A2C, 0.10); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.0); const RED: Pt = pt(Mat::Plastic, 0x9A2A24, 0.0);

pub fn build() -> Built { finish(asm()) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, q) in groups() { a.add(q.0); } a }
/// Own LOD chain: the simplifier's error and the smallest part kept are tuned for this gun (see the test).
pub fn lods() -> Vec<(MeshData, f32)> {
    let m = build().0; let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let (d0, d1, d2) = ((r * 14.0).max(12.0), (r * 40.0).max(35.0), (r * 160.0).clamp(60.0, 1600.0));
    let (l1, l2) = (reduce(&m, LOD1.0, LOD1.1), reduce(&m, LOD2.0, LOD2.1)); vec![(m, d0), (l1, d1), (l2, d2)]
}
const LOD1: (f32, f32) = (0.0070, 0.0006); const LOD2: (f32, f32) = (0.0180, 0.0016);
/// What moves with a shot or a reload; the slide goes backwards over the hammer, which falls forwards from its cocked rest.
pub const PARTS: &[Part] = &[
    Part { name: "slide", motion: Motion::Slide, moves: Moves::Both, pivot: g(0.0, 0.0520, 0.0), axis: Vec3::Z, travel: SLIDE_TRAVEL, hand: Some(g(-HW, 0.0480, 0.0170)) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: g(0.0, -0.0679, -0.0175), axis: RAKE, travel: 0.150, hand: Some(g(-0.0145, -0.0646, -0.0175)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: TRIGGER_PIN, axis: Vec3::NEG_X, travel: 0.20, hand: None },
    Part { name: "hammer", motion: Motion::Turn, moves: Moves::Shot, pivot: HAMMER_PIN, axis: Vec3::NEG_X, travel: COCKED, hand: None },
];
/// Sorted by what moves, all in gun space at rest (hammer cocked).
pub fn groups() -> [(&'static str, Asm); 5] {
    let part = |f: fn(&mut Asm)| { let mut a = Asm::default(); f(&mut a); a };
    [("body", part(|a| { barrel(a); frame(a); controls(a); panels(a) })), ("slide", part(slide)), ("mag", part(mag)), ("trigger", part(blade)), ("hammer", part(hammer))]
}
/// Barrel with its chamber block, lying open in the slide, and the end of the spring guide that shows when the slide is back.
fn barrel(a: &mut Asm) {
    a.add(bored(TUBE, 0.0046, MUZZLE - BREECH - 0.0004, 0.0150, 0.0008, 26).fwd().go(0.0, BORE, BREECH + 0.0004).pt(STEEL)); a.add(rod(0.0047, 0.0008, 0.0, 14).fwd().go(0.0, BORE, MUZZLE - 0.0148).pt(PAD));
    let hood = both(&[(0.0080, 0.0480), (0.0084, 0.0560), (0.0076, 0.0602), (0.0056, 0.0628), (0.0026, 0.0640)]); let slim = both(&[(0.0068, 0.0490), (0.0071, 0.0560), (0.0065, 0.0597), (0.0048, 0.0620), (0.0022, 0.0635)]);
    let r = |o: &[Vec2], f: f32| o.iter().map(|p| g(p.x, p.y, f)).collect::<Vec<Vec3>>(); a.add(skin(&[r(&hood, BREECH + 0.0002), r(&hood, 0.0610), r(&slim, 0.0660)], 26.0).pt(STEEL));
    a.add(rod(0.0034, 0.0240, 0.0008, 14).fwd().go(0.0, 0.0358, 0.1300).pt(DARK));
}
/// Half cross-section of the front ring: round over the barrel, `w` wide below it.
fn ring_of(w: f32, cut: f32) -> Vec<Vec2> { let r = 0.0078 - cut; let w = w - cut; let at = |deg: f32| { let (s, c) = deg.to_radians().sin_cos(); (r * c, BORE + r * s) }; both(&[(w - 0.0008, DECK), (w, DECK + 0.0010), (w, 0.0500), (w - 0.0002, 0.0534), lerp2((w, 0.0546), at(8.0), 0.45), at(16.0), at(38.0), at(58.0), at(78.0)]) }
fn lerp2(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) { (lerp(a.0, b.0, t), lerp(a.1, b.1, t)) }
/// Rear end of the slide as (height, forward): upright at the bottom, then falling forwards in a curve.
const REAR: [(f32, f32); 5] = [(DECK, -0.0382), (0.0480, -0.0352), (0.0550, -0.0292), (0.0600, -0.0232), (0.0640, -0.0170)];
/// Outer half of the breech block from the deck up to its round top.
const BLOCK: [(f32, f32); 8] = [(HW - 0.0006, DECK), (HW, DECK + 0.0008), (HW, 0.0532), (HW - 0.0008, 0.0544), (0.0114, 0.0556), (0.0104, 0.0592), (0.0078, 0.0622), (0.0040, 0.0640)];
fn slide(a: &mut Asm) {
    // front ring: slim round nose that flares out to the flanks, with the housing of the spring below it (slides back into the frame)
    let nose = |f: f32, cut: f32| { let t = smoothstep(0.1490, 0.1378, f); ring_of(lerp(0.0112, HW, t), cut).iter().map(|p| g(p.x, p.y, f)).collect::<Vec<Vec3>>() };
    a.add(skin(&[nose(RING, 0.0), nose(0.1378, 0.0), nose(0.1400, 0.0), nose(0.1434, 0.0), nose(0.1468, 0.0), nose(0.1490, 0.0), nose(NOSE - 0.0008, 0.0), nose(NOSE, 0.0008)], 22.0).pt(DARK));
    let lug = both(&[(0.0040, 0.0303), (0.0076, 0.0314), (0.0096, 0.0340), (0.0098, DECK + 0.0006)]); a.add(prism(&lug, |_| 0.1340, |_| NOSE - 0.0006).pt(DARK)); a.add(rod(0.0040, 0.0006, 0.0, 14).fwd().go(0.0, 0.0358, NOSE - 0.0008).pt(PAD)); a.add(rod(0.0031, 0.0010, 0.0003, 14).fwd().go(0.0, 0.0358, NOSE - 0.0008).pt(BARE));
    // the two walls beside the barrel, a step higher at the chamber
    a.add(prism(&pts(&[(0.0090, DECK), (HW - 0.0006, DECK), (HW, DECK + 0.0008), (HW, 0.0532), (HW - 0.0008, 0.0544), (0.0094, 0.0553), (0.0090, 0.0550)]), |_| BREECH, |_| RING).both().pt(DARK));
    a.add(prism(&pts(&[(0.0092, 0.0540), (0.0124, 0.0540), (0.0114, 0.0556), (0.0104, 0.0582), (0.0096, 0.0590), (0.0092, 0.0588)]), |_| BREECH, |y| 0.0640 - (y - 0.0540) * 1.6).both().pt(DARK));
    // dark bed under the barrel and the front half of the strip that lets no light through over the frame: they go back with the slide, so nothing black lies open before it
    a.add(block(0.0160, 0.0056, RING - BREECH - 0.0010, 0.0).go(0.0, 0.0428, (RING + BREECH) * 0.5).pt(PAD)); a.add(block(0.0226, 0.0026, SLIDE_TRAVEL + 0.0020, 0.0).go(0.0, DECK - 0.0004, 0.1365 - SLIDE_TRAVEL * 0.5).pt(PAD));
    // breech block: two cheeks beside the slot of the hammer, a bridge over it, solid in front
    a.add(prism(&both(&BLOCK), |_| SLOT, |_| BREECH).pt(DARK)); let mut cheek = pts(&[(0.0063, DECK)]); cheek.extend(pts(&BLOCK[..7])); cheek.push(vec2(0.0063, 0.0628)); a.add(prism(&cheek, |y| along(&REAR, y), |_| SLOT).both().pt(DARK));
    a.add(prism(&both(&[(0.0063, 0.0560), (0.0063, 0.0628), (0.0040, 0.0640)]), |y| along(&REAR, y), |_| SLOT).pt(DARK)); a.add(rod(0.0058, 0.0008, 0.0002, 18).fwd().go(0.0, BORE, BREECH - 0.0002).pt(BARE));
    // extractor in its slot, on the right shoulder only
    let out = |m: MeshData, d: f32, f: f32| m.rz(0.70).go(0.0096 + d * 0.765, 0.0606 + d * 0.644, f); a.add(out(block(0.0008, 0.0048, 0.0350, 0.0), -0.0001, 0.0212).pt(PAD)); a.add(out(block(0.0030, 0.0034, 0.0336, 0.0006), -0.0011, 0.0215).pt(STEEL)); a.add(out(rod(0.0008, 0.0012, 0.0002, 8).right(), -0.0002, 0.0060).pt(BARE));
    // cocking ribs, leaning forwards
    for i in 0..17 { let f0 = -0.0024 + 0.0023 * i as f32; let r = |y: f32| [(-0.0010, -0.00075), (0.0006, -0.00040), (0.0006, 0.00040), (-0.0010, 0.00075)].map(|p| g(HW + p.0, y, f0 + (y - 0.0424) * 0.32 + p.1)).to_vec(); a.add(skin(&[r(0.0420), r(0.0530)], 20.0).both().pt(DARK)); }
    // sights: blade on a ramp, square notch between two posts; white dots are paint
    a.add(plate(&rnd(&[(0.1420, 0.0630, 0.0), (0.1540, 0.0630, 0.0), (0.1532, 0.0652, 0.001), (0.1478, SIGHT, 0.004), (0.1452, SIGHT, 0.0008), (0.1436, 0.0652, 0.001)], 2), &[], 0.0034, 0.0005).pt(DARK));
    a.add(plate(&rnd(&[(-0.0188, 0.0626, 0.0), (-0.0080, 0.0626, 0.0), (-0.0092, 0.0656, 0.001), (-0.0178, 0.0656, 0.001)], 2), &[], 0.0200, 0.0008).pt(DARK)); for x in [-0.0060, 0.0060] { a.add(plate(&rnd(&[(-0.0172, 0.0650, 0.0), (-0.0098, 0.0650, 0.0), (-0.0114, SIGHT, 0.001), (-0.0166, SIGHT, 0.0006)], 2), &[], 0.0080, 0.0006).go(x, 0.0, 0.0).pt(DARK)); }
    // safety on both sides: round hub, arm, thumb piece that stands out; a red dot that lies open while the gun is ready
    a.add(plate(&rnd(&[(-0.0226, 0.0520, 0.004), (-0.0140, 0.0428, 0.004), (-0.0060, 0.0510, 0.004), (-0.0070, 0.0562, 0.002), (-0.0200, 0.0572, 0.002)], 2), &[], 0.0040, 0.0010).go(HW - 0.0012, 0.0, 0.0).both().pt(DARK));
    a.add(rod(0.0050, 0.0022, 0.0005, 14).right().go(HW + 0.0006, 0.0536, -0.0180).both().pt(DARK)); a.add(plate(&rnd(&[(-0.0205, 0.0502, 0.002), (-0.0040, 0.0492, 0.002), (-0.0032, 0.0530, 0.002), (-0.0120, 0.0564, 0.004), (-0.0205, 0.0574, 0.002)], 2), &[], 0.0020, 0.0007).go(HW + 0.0024, 0.0, 0.0).both().pt(DARK));
    a.add(plate(&rnd(&[(-0.0092, 0.0494, 0.001), (-0.0038, 0.0492, 0.001), (-0.0034, 0.0530, 0.001), (-0.0088, 0.0540, 0.001)], 1), &[], 0.0040, 0.0010).go(HW + 0.0030, 0.0, 0.0).both().pt(DARK)); a.add(rod(0.0013, 0.0006, 0.0, 12).right().go(HW + 0.0004, 0.0456, -0.0140).both().pt(RED));
}
/// Alloy frame: dust cover, guard with its hooked front, grip with straps and tang in one flowing piece.
fn frame(a: &mut Asm) {
    a.add(plate(&rnd(&[(-0.0384, 0.0250, 0.0), (0.0230, 0.0215, 0.0), (0.0740, 0.0220, 0.010), (0.0880, 0.0270, 0.016), (0.1000, 0.0276, 0.004), (0.1130, 0.0276, 0.0), (0.1260, 0.0276, 0.0), (FRONT, 0.0276, 0.0034), (FRONT, DECK - 0.0005, 0.0), (0.0900, DECK - 0.0005, 0.0), (0.0400, DECK - 0.0005, 0.0), (-0.0396, DECK - 0.0005, 0.0)], 4), &[], FW * 2.0, 0.0015).pt(FRAME)); a.add(block(0.0230, 0.0030, 0.1690 - SLIDE_TRAVEL, 0.0).go(0.0, DECK - 0.0005, 0.0520 - SLIDE_TRAVEL * 0.5).pt(PAD)); // no light between slide and frame
    let guard = rnd(&[(0.0060, -0.0190, 0.0), (0.0150, -0.0064, 0.010), (0.0345, -0.0095, 0.020), (0.0545, -0.0084, 0.010), (0.0704, -0.0026, 0.0010), (0.0704, 0.0140, 0.002), (0.0800, 0.0250, 0.010), (0.0800, 0.0290, 0.0), (0.0140, 0.0290, 0.0)], 3);
    let hole = rnd(&[(0.0190, 0.0219, 0.006), (0.0164, 0.0100, 0.012), (0.0200, -0.0030, 0.010), (0.0400, -0.0062, 0.020), (0.0600, -0.0030, 0.012), (0.0676, 0.0090, 0.012), (0.0630, 0.0219, 0.010)], 4); a.add(plate(&guard, &[hole], 0.0140, 0.0011).pt(FRAME));
    for i in 0..7 { a.add(block(0.0110, 0.0009, 0.0012, 0.0).go(0.0, -0.0002 + 0.0021 * i as f32, 0.0702).pt(FRAME)); }
    // grip, then the tang whose hook keeps the hand under the slide
    let core = rnd(&[(-0.0521, FOOT, 0.002), (0.0036, FOOT, 0.002), (0.0040, -0.0389, 0.030), (0.0078, -0.0202, 0.020), (0.0165, 0.0010, 0.010), (0.0200, 0.0230, 0.010), (0.0200, DECK - 0.0012, 0.0), (-0.0388, DECK - 0.0012, 0.0010), (-0.0380, 0.0260, 0.006), (-0.0342, 0.0145, 0.016), (-0.0356, -0.0010, 0.030), (-0.0452, -0.0202, 0.040), (-0.0518, -0.0400, 0.030)], 3);
    a.add(pillow(&core, vec2(-0.0150, 0.0180), &[(0.0070, 0.0), (0.0104, 0.0010), (0.0124, 0.0030), (0.0131, 0.0056)]).pt(FRAME)); a.add(plate(&rnd(&[(-0.0400, FOOT - 0.0002, 0.0), (0.0010, FOOT - 0.0002, 0.0), (0.0010, FOOT + 0.0020, 0.0), (-0.0400, FOOT + 0.0020, 0.0)], 1), &[], 0.0212, 0.0).pt(PAD));
    a.add(pillow(&rnd(&[(-0.0240, 0.0070, 0.0), (-0.0240, DECK - 0.0008, 0.0), (-0.0394, DECK - 0.0008, 0.0010), (-0.0416, 0.0344, 0.006), (-0.0545, 0.0308, 0.0014), (-0.0549, 0.0263, 0.0016), (-0.0440, 0.0242, 0.010), (-0.0368, 0.0172, 0.010), (-0.0316, 0.0070, 0.002)], 3), vec2(-0.0350, 0.0290), &[(0.0078, 0.0), (0.0106, 0.0007), (0.0118, 0.0018)]).pt(FRAME));
    a.add(hoop(0.0024, 0.0044, 0.0030, 0.0007, 10).right().go(0.0, FOOT - 0.0018, -0.0466).pt(FRAME));
}
/// Slide catch and take-down lever on the left, trigger bar and buttons on the right, magazine catch.
fn controls(a: &mut Asm) {
    let side = |m: MeshData, x: f32| m.go(x, 0.0, 0.0);
    a.add(side(plate(&rnd(&[(0.0180, 0.0312, 0.002), (0.0390, 0.0314, 0.002), (0.0408, 0.0346, 0.003), (0.0390, 0.0394, 0.003), (0.0070, 0.0398, 0.001), (0.0070, 0.0376, 0.001), (0.0172, 0.0360, 0.003)], 2), &[], 0.0032, 0.0009), -FW - 0.0010).pt(DARK)); a.add(side(plate(&rnd(&[(0.0200, 0.0326, 0.001), (0.0350, 0.0326, 0.001), (0.0376, 0.0350, 0.002), (0.0360, 0.0372, 0.001), (0.0200, 0.0364, 0.001)], 2), &[], 0.0024, 0.0008), -FW - 0.0024).pt(DARK));
    a.add(side(plate(&rnd(&[(0.0588, 0.0276, 0.003), (0.0660, 0.0272, 0.003), (0.0680, 0.0330, 0.004), (0.0668, 0.0394, 0.004), (0.0545, 0.0394, 0.001), (0.0545, 0.0330, 0.006)], 2), &[], 0.0026, 0.0008), -FW - 0.0006).pt(DARK)); a.add(rod(0.0021, 0.0022, 0.0006, 12).right().go(-FW - 0.0030, 0.0284, 0.0652).pt(DARK));
    a.add(rod(0.0028, 0.0010, 0.0003, 14).right().go(-FW - 0.0006, 0.0262, 0.0381).pt(DARK)); a.add(rod(0.0015, 0.0010, 0.0002, 10).right().go(-FW - 0.0009, 0.0262, 0.0381).pt(BARE));
    a.add(side(plate(&rnd(&[(0.0140, 0.0262, 0.001), (0.0200, 0.0262, 0.001), (0.0300, 0.0298, 0.003), (0.0424, 0.0304, 0.003), (0.0436, 0.0350, 0.003), (0.0402, 0.0386, 0.002), (0.0270, 0.0386, 0.002), (0.0240, 0.0322, 0.002), (0.0140, 0.0318, 0.001)], 2), &[], 0.0024, 0.0008), FW + 0.0006).pt(DARK));
    a.add(rod(0.0038, 0.0016, 0.0006, 18).right().go(FW - 0.0004, 0.0358, 0.0618).pt(DARK)); a.add(side(plate(&rrect(0.0670, 0.0278, 0.0096, 0.0048, 0.0018, 3), &[], 0.0026, 0.0008), FW + 0.0004).pt(DARK)); a.add(rod(0.0012, 0.0010, 0.0002, 10).right().go(FW - 0.0004, 0.0262, 0.0366).pt(BARE));
    // magazine catch in the corner behind the guard, a grooved button on both sides
    a.add(turn(&[(0.0050, 0.0), (0.0050, 0.0027), (0.0047, 0.0030), (0.0036, 0.0030), (0.0034, 0.0020), (0.0028, 0.0020), (0.0026, 0.0034), (0.0, 0.0034)], 0.0, 16).right().go(0.0126, -0.0004, 0.0082).both().pt(DARK));
}
/// Outline of the grip panel, anticlockwise from its lower rear corner; the bay in front goes round the magazine catch.
fn panel() -> Vec<Vec2> { rnd(&[(-0.0463, -0.0586, 0.0020), (-0.0090, -0.0588, 0.0020), (-0.0026, -0.0215, 0.020), (0.0002, -0.0080, 0.004), (0.0014, -0.0012, 0.004), (0.0040, 0.0060, 0.004), (0.0094, 0.0120, 0.004), (0.0126, 0.0306, 0.0020), (-0.0060, 0.0316, 0.004), (-0.0150, 0.0372, 0.004), (-0.0358, 0.0376, 0.0020), (-0.0372, 0.0284, 0.004), (-0.0304, 0.0196, 0.010), (-0.0276, 0.0090, 0.014), (-0.0304, -0.0030, 0.020), (-0.0376, -0.0170, 0.030), (-0.0440, -0.0352, 0.030), (-0.0468, -0.0500, 0.010)], 2) }
/// Chequered field of the panel in (forward, height), for the paint: outline, half diagonals of a diamond, both screws.
pub fn field() -> (Vec<Vec2>, Vec2, Vec2, [Vec2; 2]) { (rnd(&[(-0.0446, -0.0535, 0.002), (-0.0102, -0.0535, 0.002), (-0.0044, -0.0200, 0.010), (-0.0014, -0.0040, 0.006), (0.0064, 0.0120, 0.004), (0.0088, 0.0244, 0.002), (-0.0150, 0.0244, 0.003), (-0.0256, 0.0142, 0.004), (-0.0260, 0.0060, 0.006), (-0.0300, -0.0060, 0.014), (-0.0400, -0.0300, 0.030)], 3), vec2(0.00090, 0.00024), vec2(-0.00036, 0.00136), SCREWS) }
const SCREWS: [Vec2; 2] = [vec2(-0.0050, 0.0206), vec2(-0.0239, -0.0445)];
fn panels(a: &mut Asm) {
    a.add(pillow(&panel(), vec2(-0.0160, 0.0080), &[(0.0122, 0.0), (0.0162, 0.0011), (GW, 0.0040)]).pt(POLY));
    for s in SCREWS { a.add(rod(0.0045, 0.0008, 0.0, 14).right().go(GW - 0.0006, s.y, s.x).both().pt(PAD)); a.add(rod(0.0040, 0.0010, 0.0004, 14).right().go(GW - 0.0002, s.y, s.x).both().pt(BARE)); a.add(block(0.0004, 0.0011, 0.0072, 0.0).rx(0.9).go(GW + 0.0007, s.y, s.x).both().pt(PAD)); }
}
/// Double-column magazine; at rest only the floor plate shows. The top round waits under the breech.
fn mag(a: &mut Asm) {
    a.add(plate(&rnd(&[(-0.0392, -0.0620, 0.0), (0.0004, -0.0620, 0.0), (0.0206, 0.0240, 0.002), (-0.0150, 0.0240, 0.002)], 2), &[], 0.0204, 0.0036).pt(DARK)); a.add(plate(&rnd(&[(-0.0152, 0.0230, 0.0), (0.0204, 0.0230, 0.0), (0.0224, 0.0330, 0.002), (-0.0126, 0.0330, 0.002)], 2), &[], 0.0140, 0.0030).pt(DARK));
    for (i, y) in [-0.0440, -0.0310, -0.0180, -0.0050].into_iter().enumerate() { let f = -0.0244 + (y + 0.0440) * 0.236 + if i % 2 == 0 { 0.0 } else { 0.0040 }; a.add(rod(0.0017, 0.0212, 0.0, 10).right().go(-0.0106, y, f).pt(PAD)); }
    a.add(turn(&[(0.0, 0.0), (0.0048, 0.0), (0.0048, 0.0186), (0.0044, 0.0222), (0.0030, 0.0262), (0.0, 0.0284)], 0.0003, 14).fwd().go(0.0, 0.0334, -0.0098).pt(BRASS));
    a.add(plate(&rnd(&[(-0.0396, -0.0668, 0.001), (0.0034, -0.0682, 0.002), (0.0050, -0.0616, 0.001), (-0.0392, -0.0616, 0.001)], 3), &[], 0.0290, 0.0022).pt(POLY));
}
fn blade(a: &mut Asm) { a.add(plate(&rnd(&[(0.0300, 0.0290, 0.0), (0.0325, 0.0190, 0.006), (0.0360, 0.0090, 0.010), (0.0440, 0.0008, 0.008), (0.0502, -0.0026, 0.0008), (0.0512, -0.0012, 0.0008), (0.0440, 0.0056, 0.012), (0.0398, 0.0140, 0.010), (0.0408, 0.0290, 0.0)], 3).into_iter().rev().collect::<Vec<_>>(), &[], 0.0086, 0.0014).pt(DARK)); }
/// Ring hammer, drawn as it lies on the firing pin and then cocked.
fn hammer(a: &mut Asm) {
    let mut m = plate(&rnd(&[(-0.0316, 0.0330, 0.002), (-0.0232, 0.0330, 0.002), (-0.0238, 0.0500, 0.0), (-0.0262, 0.0612, 0.001), (-0.0392, 0.0616, 0.004), (-0.0416, 0.0560, 0.004), (-0.0364, 0.0506, 0.004), (-0.0330, 0.0450, 0.006)], 3), &[ngon(-0.0364, 0.0566, 0.0021, 14, 0.0)], 0.0104, 0.0014);
    for i in 0..5 { let t = i as f32 / 4.0; m = m.with(block(0.0092, 0.0010, 0.0009, 0.0).go(0.0, lerp(0.0612, 0.0578, t * t), lerp(-0.0350, -0.0410, t))); }
    let p = HAMMER_PIN; a.add(m.go(0.0, -p.y, p.z).rx(COCKED).go(0.0, p.y, -p.z).pt(DARK));
}
#[cfg(test)]
mod tests {
    use super::*;
    /// `cargo test --release -p pal_gear --lib service_pistol -- --include-ignored`: both sides, slot-size silhouette, three-quarter views, pieces moved.
    #[test]
    #[ignore = "writes shots/pal_gear/service_pistol_*.png"]
    fn service_pistol_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("tris {} size {:?} mm", m.tris(), (hi - lo) * 1000.0);
        for (n, q) in groups() { let (a, b) = q.0.bounds(); println!("group {n} {} width {:.1} mm", q.0.tris(), (b.x - a.x) * 1000.0) }
        let matte = |m: MeshData| m.map(|v| if v.mat == Mat::GunMetal as u8 { v.mat = Mat::GunPolymer as u8 }); let m = matte(m);
        let view = |m: &MeshData, dir: Vec3, t: Vec3, k: f32, size: (u32, u32)| render(std::slice::from_ref(m), &Shot { eye: t + dir.normalize() * k, target: t, fov_deg: 13.0, size, ground: false, transparent: false });
        let mut o = Image::new(1600, 1200); for (i, d) in [Vec3::NEG_X, Vec3::X, vec3(0.80, 0.45, 0.75), vec3(0.75, 0.40, -0.80)].into_iter().enumerate() { o.blit(&view(&m, d, c, 0.92, (800, 600)), i as u32 % 2 * 800, i as u32 / 2 * 600) } o.save_png("../../shots/pal_gear/service_pistol_shape.png").expect("saved");
        // everything at the end of its way
        let mut open = Asm::default(); for (n, q) in groups() { let mut p = finish(q).0; if let Some(k) = PARTS.iter().find(|k| k.name == n) { p = match k.motion { Motion::Turn => { let t = Mat4::from_translation(k.pivot) * Mat4::from_axis_angle(k.axis, k.travel) * Mat4::from_translation(-k.pivot); p.transform(t) } _ => p.transform(Mat4::from_translation(k.axis * k.travel * if n == "mag" { 0.55 } else { 1.0 })) } } open.add(p); } let open = matte(open.0);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let mut o = Image::new(1600, 1200);
        o.blit(&view(&open, Vec3::X, c - Vec3::Y * 0.02, 1.15, (800, 600)), 0, 0); o.blit(&view(&open, vec3(0.6, 0.9, -0.5), g(0.0, 0.05, 0.05), 0.80, (800, 600)), 800, 0); o.blit(&view(&m, vec3(-0.25, 0.32, 1.0), g(0.0, 0.05, 0.0), 0.60, (800, 600)), 0, 600); o.blit(&view(&dark, Vec3::X, c, 0.92, (800, 600)), 800, 600); o.save_png("../../shots/pal_gear/service_pistol_open.png").expect("saved");
    }
    /// LOD budgets, and every part's name and hand point.
    #[test]
    fn lods_and_parts_fit() {
        if std::env::var_os("PAL_SWEEP").is_some() { let m = build().0; for min in [0.006, 0.010, 0.014, 0.020, 0.030, 0.045] { println!("sweep min {min} {:?}", [0.0003, 0.0005, 0.0008, 0.0012, 0.0016, 0.0024, 0.004].map(|e| (e, reduce(&m, min, e).tris()))) } }
        let l: Vec<usize> = lods().iter().map(|l| l.0.tris()).collect(); println!("service pistol lods {l:?}"); assert!((6_000..=10_000).contains(&l[0]) && (1_800..=3_500).contains(&l[1]) && (600..=1_300).contains(&l[2]), "{l:?}");
        let g = groups(); assert!(g.iter().skip(1).map(|q| q.0).eq(PARTS.iter().map(|p| p.name)));
    }
    /// The magazine lies inside the grip at rest, the housing of the spring inside the frame when the slide is back, and the slide keeps clear of the sights line.
    #[test]
    fn pieces_fit_into_each_other() {
        let part = |n: &str| groups().into_iter().find(|q| q.0 == n).map(|q| q.1 .0).unwrap_or_default();
        for v in &part("mag").verts { let p = v.p(); if p.y > FOOT + 0.002 && p.y < 0.0230 { assert!(p.x.abs() < 0.0112, "magazine wider than the grip at {p}"); let front = along(&[(FOOT, 0.0036), (-0.0389, 0.0040), (-0.0202, 0.0078), (0.0010, 0.0165), (0.0240, 0.0230)], p.y); assert!(-p.z < front - 0.0008, "magazine in front of the grip at {p}, {front}") } }
        for v in &part("slide").verts { let p = v.p(); let f = -p.z - SLIDE_TRAVEL; if p.y < DECK - 0.0010 { assert!(p.x.abs() < FW - 0.0020 && p.y > 0.0285 && f < FRONT - 0.0010, "spring housing outside the frame at {p}") } }
        let t = PARTS[2]; let q = Quat::from_axis_angle(t.axis, t.travel); let tip = part("trigger").verts.iter().map(|v| v.p()).fold(Vec3::Y, |a, b| if b.y < a.y { b } else { a }); let to = t.pivot + q * (tip - t.pivot); println!("trigger tip {:.1} mm back", (to.z - tip.z) * 1000.0); assert!(to.z > tip.z + 0.004 && -to.z > 0.0200);
        let (_, hi) = part("hammer").bounds(); assert!(hi.y < 0.0560 && hi.z < 0.0600, "cocked hammer stays below the sights {hi}");
    }
}
