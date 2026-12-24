//! Oversized magnum pistol: fixed barrel with a flat-topped, sloping-sided profile and an accessory rail, tall slide block behind it with two long
//! arms beside the barrel, gas cylinder underneath, squared trigger guard, deep raked grip.
//! Size, layout and working parts follow the gun type; it ejects through the open step between slide block and barrel, there is no window in the
//! slide. Our own drawing: chequered field and screw of the grip shells, extractor and bolt in the breech gap, latches, pins and hammer ribs.
use super::*;
/// Bore height; muzzle face; rear tip of the tang: 0.2731 m behind the muzzle. Half widths of slide (published 31.8 mm, 5 % added) and grip (GUESS).
const BORE: f32 = 0.0535; const MUZZLE: f32 = 0.2050; const TANG: f32 = MUZZLE - 0.2731; const HW: f32 = 0.0167; const GW: f32 = 0.0174;
/// Top of the frame, where the slide runs; front of the slide block; front end of the slide arms and rear face of the muzzle block; breech gap; front face of the muzzle block.
const DECK: f32 = 0.0406; const STEP: f32 = 0.0490; const NOSE: f32 = 0.1780; const GAP: f32 = 0.0032; const FACE: f32 = MUZZLE - 0.0008; const SLOT: f32 = -0.0180;
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(-GW, -0.0200, -0.0080), eject: g(0.0118, 0.0650, STEP), mag: g(0.0, -0.0730, -0.0100), sight: g(0.0, 0.0775, -0.0120) };
pub const TRIGGER_PIN: Vec3 = g(0.0, 0.0310, 0.0450); pub const HAMMER_PIN: Vec3 = g(0.0, 0.0430, -0.0390);
/// Backward travel of the slide (GUESS); the magazine leaves along the raked grip.
pub const SLIDE_TRAVEL: f32 = 0.055; pub const RAKE: Vec3 = Vec3::new(0.0, -0.9466, 0.3223);

/// Finishes of docs/ART_BIBLE.md section 7, by number: 1 dark steel (blued), 3 bare steel, 4 black polymer, 8 rubber.
const DARK: Pt = pt(Mat::GunMetal, 0x42464B, 0.20); const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.20); const POLY: Pt = pt(Mat::GunPolymer, 0x303235, 0.16); const PAD: Pt = pt(Mat::Rubber, 0x282A2C, 0.10);

pub fn build() -> Built { finish(asm()) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Own LOD chain: the simplifier's error and the smallest part kept are tuned for this gun (see the test).
pub fn lods() -> Vec<(MeshData, f32)> {
    let m = build().0; let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let (d0, d1, d2) = ((r * 14.0).max(12.0), (r * 40.0).max(35.0), (r * 160.0).clamp(60.0, 1600.0));
    let (l1, l2) = (reduce(&m, LOD1.0, LOD1.1), reduce(&m, LOD2.0, LOD2.1)); vec![(m, d0), (l1, d1), (l2, d2)]
}
const LOD1: (f32, f32) = (0.0080, 0.0006); const LOD2: (f32, f32) = (0.0200, 0.0020);
/// What moves with a shot or a reload; the slide goes backwards, the hammer falls forwards from its cocked rest into the slot in the slide.
pub const PARTS: &[Part] = &[
    Part { name: "slide", motion: Motion::Slide, moves: Moves::Both, pivot: g(0.0, 0.0560, 0.0), axis: Vec3::Z, travel: SLIDE_TRAVEL, hand: Some(g(-HW, 0.0520, 0.0100)) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: g(0.0, -0.0730, -0.0100), axis: RAKE, travel: 0.160, hand: Some(g(-0.0150, -0.0730, -0.0100)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: TRIGGER_PIN, axis: Vec3::NEG_X, travel: 0.20, hand: None },
    Part { name: "hammer", motion: Motion::Turn, moves: Moves::Shot, pivot: HAMMER_PIN, axis: Vec3::NEG_X, travel: 0.60, hand: None },
];
/// Sorted by what moves, all in gun space at rest (hammer cocked).
pub fn groups() -> [(&'static str, Asm); 5] {
    let part = |f: fn(&mut Asm)| { let mut a = Asm::default(); f(&mut a); a };
    [("body", part(|a| { barrel(a); frame(a); handle(a) })), ("slide", part(slide)), ("mag", part(mag)), ("trigger", part(blade)), ("hammer", part(hammer))]
}
/// Right half of a cross-section, bottom to top, mirrored to a closed outline.
fn both(h: &[(f32, f32)]) -> Vec<Vec2> { h.iter().map(|p| vec2(p.0, p.1)).chain(h.iter().rev().map(|p| vec2(-p.0, p.1))).collect() }
/// Cross-section drawn out between two end faces whose forward position may change with height.
fn prism(o: &[Vec2], back: impl Fn(f32) -> f32, front: impl Fn(f32) -> f32) -> MeshData { let r = |f: &dyn Fn(f32) -> f32| o.iter().map(|p| g(p.x, p.y, f(p.y))).collect::<Vec<Vec3>>(); skin(&[r(&back), r(&front)], 20.0) }
/// Round underside, bottom to top: half width `w`, reached at height `y`, `h` deep.
fn belly(w: f32, y: f32, h: f32) -> Vec<(f32, f32)> { (0..=8).map(|i| { let (s, c) = ((i as f32 + 0.5) / 8.5 * std::f32::consts::FRAC_PI_2).sin_cos(); (w * s.powf(0.85), y - h * c.max(0.0).powf(0.85)) }).collect() }
/// Straight lines through (height, forward) points.
fn along(p: &[(f32, f32)], y: f32) -> f32 { let i = p.windows(2).position(|w| y <= w[1].0).unwrap_or(p.len() - 2); let (a, b) = (p[i], p[i + 1]); lerp(a.1, b.1, saturate((y - a.0) / (b.0 - a.0))) }
/// Anticlockwise outline moved inwards by `b`, point for point. Where a corner is tighter than `b` allows, the points would fold over each other
/// (flipped triangles, holes in the bake): folded edges are drawn together to one point.
fn shrink(p: &[Vec2], b: f32) -> Vec<Vec2> {
    let n = p.len(); let mut q: Vec<Vec2> = (0..n).map(|i| { let (u, w) = ((p[i] - p[(i + n - 1) % n]).normalize_or_zero().perp(), (p[(i + 1) % n] - p[i]).normalize_or_zero().perp()); p[i] + (u + w) / (1.0 + u.dot(w)).max(0.5) * b }).collect();
    for _ in 0..12 { for i in 0..n { let k = (i + 1) % n; if (q[k] - q[i]).dot(p[k] - p[i]) < 0.0 { let m = (q[i] + q[k]) * 0.5; q[i] = m; q[k] = m } } }
    q
}
/// Side outline (anticlockwise) with softly rounded edges: (half width, inset) from the middle outwards. `hub` sees the whole outline.
/// The flat sides are fans round `hub`.
fn pillow(o: &[Vec2], hub: Vec2, st: &[(f32, f32)]) -> MeshData {
    let l = st[st.len() - 1]; let r = |x: f32, i: f32| shrink(o, i).iter().map(|p| g(x, p.y, p.x)).collect::<Vec<Vec3>>(); let end = |x: f32| vec![g(x, hub.y, hub.x); o.len()];
    let mut v = vec![end(0.006 - l.0)]; v.extend(st.iter().rev().map(|s| r(-s.0, s.1))); v.extend(st.iter().map(|s| r(s.0, s.1))); v.push(end(l.0 - 0.006)); let mut m = skin(&v, 50.0);
    for x in [l.0, -l.0] { let n = Vec3::X * x.signum(); let mut f = MeshData::new(); f.verts.push(Vertex::new(g(x, hub.y, hub.x), n, hub)); for (p, q) in r(x, l.1).into_iter().zip(shrink(o, l.1)) { f.verts.push(Vertex::new(p, n, q)) }
        let k = o.len() as u32; for i in 0..k { let (a, b) = (1 + i, 1 + (i + 1) % k); f.idx.extend(if x > 0.0 { [0, a, b] } else { [0, b, a] }) } m = m.with(f) }
    m
}
/// Fixed barrel with its muzzle block, gas cylinder and rail. The chamber end is round, a scallop leads over to the sloping flanks.
fn barrel(a: &mut Asm) {
    let round = both(&[(0.0124, DECK - 0.002), (0.0124, 0.0560), (0.0116, 0.0608), (0.0086, 0.0656), (0.0040, 0.0684)]); let flat = both(&[(0.0124, DECK - 0.002), (0.0124, 0.0560), (0.0118, 0.0580), (0.0064, 0.0685), (0.0050, 0.0692)]);
    let r = |o: &[Vec2], d: f32| o.iter().map(|p| g(p.x, p.y, d + saturate((p.y - 0.056) / 0.013) * 0.0100)).collect::<Vec<Vec3>>(); let q = |o: &[Vec2], f: f32| o.iter().map(|p| g(p.x, p.y, f)).collect::<Vec<Vec3>>();
    a.add(skin(&[q(&round, STEP), r(&round, 0.0660), r(&flat, 0.0710), q(&flat, NOSE + 0.002)], 24.0).pt(DARK)); a.add(rod(0.0070, 0.0008, 0.0, 16).fwd().go(0.0, BORE, STEP - 0.0004).pt(PAD));
    let mut o = belly(0.0162, 0.0390, 0.0120); o.extend([(0.0162, 0.0530), (0.0160, 0.0546), (0.0154, 0.0560), (0.0144, 0.0574), (0.0076, 0.0672), (0.0068, 0.0684), (0.0050, 0.0693)]); let o = both(&o);
    a.add(skin(&[q(&o, NOSE), q(&o, FACE - 0.0011), q(&shrink(&o, 0.0011), FACE)], 20.0).pt(DARK));
    a.add(turn(&[(0.0, 0.0), (0.0084, 0.0), (0.0084, 0.0258), (0.0066, 0.0258), (0.0066, 0.0060), (0.0, 0.0060)], 0.0007, 24).fwd().go(0.0, BORE, MUZZLE - 0.0258).pt(DARK)); a.add(rod(0.0066, 0.0010, 0.0, 16).fwd().go(0.0, BORE, MUZZLE - 0.0010).pt(PAD));
    let mut o = belly(0.0152, 0.0385, 0.0112); o.push((0.0152, DECK - 0.0006)); a.add(prism(&both(&o), |_| 0.0720, |_| NOSE + 0.002).pt(DARK)); a.add(rod(0.0034, 0.0014, 0.0004, 14).right().go(0.0154, 0.0400, 0.1880).both().pt(DARK));
    // rail: narrow neck, seven lugs with open gaps; front sight blade on its own foot
    a.add(prism(&both(&[(0.0078, 0.0650), (0.0070, 0.0700)]), |_| 0.0790, |_| NOSE + 0.006).pt(DARK)); for i in 0..7 { let f = 0.0790 + 0.0146 * i as f32; a.add(prism(&both(&[(0.0074, 0.0676), (0.0100, 0.0700), (0.0100, 0.0722), (0.0084, 0.0742)]), move |y| f + if y > 0.073 { 0.0005 } else { 0.0 }, move |y| f + if y > 0.073 { 0.0089 } else { 0.0094 }).pt(DARK)); }
    a.add(plate(&rnd(&[(0.1812, 0.0680, 0.0), (0.1975, 0.0680, 0.0), (0.1965, 0.0708, 0.001), (0.1935, 0.0716, 0.0), (0.1915, 0.0775, 0.001), (0.1880, 0.0775, 0.001), (0.1820, 0.0716, 0.002)], 2), &[], 0.0036, 0.0006).pt(DARK));
}
/// Half width of the slide's flank at height `y`.
fn flank(y: f32) -> f32 { if y < 0.0592 { HW } else { HW - 0.0004 - (y - 0.0592) * 0.63 } }
/// Tall block over the grip, sloping back face, two arms beside the barrel, rear sight and safety levers. Bolt and extractor show in the breech gap.
fn slide(a: &mut Asm) {
    let rear = [(DECK, -0.0440), (0.0727, -0.0205)];
    let side = [(HW - 0.0006, DECK), (HW, DECK + 0.0008), (HW, 0.0585), (HW - 0.0006, 0.0600), (0.0086, 0.0720), (0.0074, 0.0727)]; a.add(prism(&both(&side), |_| SLOT, |_| STEP - GAP).pt(DARK));
    // slot for the falling hammer: two cheeks and a bridge over it
    let mut cheek = pts(&[(0.0068, DECK)]); cheek.extend(pts(&side)); cheek.push(vec2(0.0068, 0.0727)); a.add(prism(&cheek, |y| along(&rear, y), |_| SLOT).both().pt(DARK)); a.add(prism(&both(&[(0.0068, 0.0610), (0.0068, 0.0727)]), |y| along(&rear, y), |_| SLOT).pt(DARK));
    a.add(plate(&rnd(&[(STEP - 0.008, DECK, 0.0), (NOSE - 0.0004, DECK, 0.0), (NOSE - 0.0004, 0.0560, 0.001), (0.0580, 0.0560, 0.010), (0.0500, 0.0600, 0.0), (STEP - 0.008, 0.0600, 0.0)], 3), &[], HW - 0.0126, 0.0008).go((HW + 0.0126) * 0.5, 0.0, 0.0).both().pt(DARK));
    // breech gap: dark face, bolt with a worn strip, extractor in its slot on the right slope
    a.add(prism(&both(&[(0.0118, 0.0560), (0.0108, 0.0620), (0.0070, 0.0680)]), |_| STEP - GAP - 0.001, |_| STEP - GAP + 0.0003).pt(PAD)); a.add(rod(0.0098, GAP + 0.0007, 0.0005, 20).fwd().go(0.0, BORE, STEP - GAP - 0.0010).pt(DARK)); a.add(block(0.0040, 0.0008, GAP - 0.0008, 0.0).go(0.0, BORE + 0.0098, STEP - GAP * 0.5).pt(BARE));
    let out = |m: MeshData, d: f32, f: f32| m.rz(0.562).go(flank(0.0660) + d * 0.846, 0.0660 + d * 0.533, f); a.add(out(block(0.0008, 0.0056, 0.0270, 0.0), 0.0, STEP - GAP - 0.0135).pt(PAD)); a.add(out(block(0.0026, 0.0038, 0.0240, 0.0007), 0.0004, STEP - GAP - 0.0120).pt(DARK)); a.add(out(rod(0.0011, 0.0016, 0.0003, 8).right(), 0.0008, STEP - 0.0190).pt(DARK));
    // slanted cocking ribs over the whole block, shorter under the safety
    for i in 0..17 { let f0 = -0.0364 + 0.0047 * i as f32; let top = if i < 9 { 0.0535 } else { 0.0622 }; let r = |y: f32| { let (x, f) = (flank(y), f0 + (y - 0.0432) * 0.40); [(-0.0010, -0.0015), (0.0009, -0.0008), (0.0009, 0.0008), (-0.0010, 0.0015)].map(|p| g(x + p.0, y, f + p.1)).to_vec() };
        let ys: &[f32] = if i < 9 { &[0.0430, 0.0535] } else { &[0.0430, 0.0590, top] }; a.add(skin(&ys.iter().map(|y| r(*y)).collect::<Vec<_>>(), 20.0).both().pt(DARK)); }
    a.add(block(0.0150, 0.0040, 0.0160, 0.0008).go(0.0, 0.0738, -0.0110).pt(DARK)); for x in [-0.0046, 0.0046] { a.add(block(0.0054, 0.0060, 0.0080, 0.0007).go(x, 0.0762, -0.0120).pt(DARK)); } a.add(screw(0.0018).right().go(0.0074, 0.0738, -0.0080).pt(DARK));
    // safety: round hub with a screw, short arm, slanted ribbed thumb piece; mirrored
    a.add(plate(&rnd(&[(-0.0225, 0.0560, 0.0072), (-0.0100, 0.0545, 0.006), (0.0050, 0.0580, 0.003), (0.0070, 0.0640, 0.003), (-0.0080, 0.0690, 0.006), (-0.0225, 0.0700, 0.0072)], 3), &[], 0.0070, 0.0012).go(HW - 0.0014, 0.0, 0.0).both().pt(DARK));
    a.add(rod(0.0050, 0.0014, 0.0004, 18).right().go(HW + 0.0018, 0.0630, -0.0150).both().pt(DARK)); a.add(block(0.0008, 0.0014, 0.0084, 0.0).rx(0.5).go(HW + 0.0031, 0.0630, -0.0150).both().pt(PAD));
    a.add(plate(&slot(0.0020, 0.0600, 0.0062, 0.0125, 0.0070, 0.0020), &[], 0.0050, 0.0012).go(HW + 0.0030, 0.0, 0.0).both().pt(DARK)); for i in 0..3 { a.add(plate(&slot(0.0001 + 0.0019 * i as f32, 0.0600, 0.0009, 0.0095, 0.0053, 0.0), &[], 0.0010, 0.0003).go(HW + 0.0056, 0.0, 0.0).both().pt(DARK)); }
}
/// Steel frame: tang, front strap and foot in one flowing piece, slide rails, squared guard, latches and pins.
fn frame(a: &mut Asm) {
    let core = rnd(&[(-0.0580, -0.0610, 0.006), (0.0128, -0.0610, 0.006), (0.0310, 0.0040, 0.0), (0.0335, DECK - 0.0012, 0.006), (-0.0430, DECK - 0.0012, 0.012), (-0.0555, 0.0366, 0.014), (TANG, 0.0325, 0.0056), (TANG + 0.0046, 0.0195, 0.0062), (-0.0385, 0.0192, 0.016), (-0.0292, 0.0075, 0.014), (-0.0571, -0.0390, 0.0)], 3);
    a.add(pillow(&core, vec2(-0.0120, 0.0260), &[(0.0110, 0.0), (0.0142, 0.0014), (0.0156, 0.0042)]).pt(DARK));
    a.add(plate(&rnd(&[(-0.0400, 0.0312, 0.0), (0.0880, 0.0312, 0.002), (0.0960, DECK - 0.0004, 0.0), (-0.0430, DECK - 0.0004, 0.004)], 3), &[], 0.0318, 0.0008).pt(DARK));
    a.add(plate(&rnd(&[(-0.0612, -0.0578, 0.002), (-0.0598, -0.0646, 0.003), (0.0204, -0.0646, 0.003), (0.0196, -0.0575, 0.003), (0.0110, -0.0548, 0.010), (-0.0200, -0.0528, 0.060)], 3), &[], 0.0338, 0.0022).pt(DARK));
    let o = rnd(&[(0.0180, -0.0100, 0.0), (0.0262, -0.0130, 0.0), (0.0330, -0.0030, 0.012), (0.0745, -0.0064, 0.004), (0.0784, -0.0036, 0.003), (0.0766, 0.0140, 0.010), (0.0860, 0.0268, 0.018), (0.1040, 0.0310, 0.010), (0.1040, 0.0330, 0.0), (0.0240, 0.0320, 0.0)], 4);
    let h = rnd(&[(0.0385, 0.0290, 0.005), (0.0330, 0.0170, 0.010), (0.0420, 0.0042, 0.012), (0.0725, 0.0036, 0.006), (0.0722, 0.0230, 0.010), (0.0680, 0.0290, 0.006)], 4); a.add(plate(&o, &[h], 0.0190, 0.0024).pt(DARK));
    // take-down latch over its pin, grip screw arm, frame pin; the slide catch is on the left only
    a.add(plate(&rrect(0.0690, 0.0382, 0.0200, 0.0052, 0.0014, 2), &[], 0.0346, 0.0010).pt(DARK)); for i in 0..4 { a.add(block(0.0360, 0.0006, 0.0170, 0.0).go(0.0, 0.0365 + 0.0012 * i as f32, 0.0690).pt(DARK)); }
    a.add(turn(&[(0.0, 0.0), (0.0040, 0.0), (0.0040, 0.0332), (0.0022, 0.0332), (0.0022, 0.0320), (0.0, 0.0320)], 0.0006, 16).right().go(-0.0166, 0.0302, 0.0739).pt(DARK)); a.add(rod(0.0018, 0.0322, 0.0004, 10).right().go(-0.0161, 0.0337, 0.0396).pt(DARK));
    a.add(plate(&rnd(&[(0.0165, 0.0085, 0.002), (0.0270, 0.0060, 0.004), (0.0325, 0.0085, 0.004), (0.0315, 0.0140, 0.004), (0.0260, 0.0145, 0.004), (0.0165, 0.0130, 0.002)], 3), &[], 0.0020, 0.0007).go(0.0158, 0.0, 0.0).pt(DARK)); a.add(screw(0.0028).right().go(0.0168, 0.0102, 0.0287).pt(DARK));
    a.add(plate(&rnd(&[(0.0100, 0.0350, 0.001), (0.0560, 0.0350, 0.002), (0.0560, 0.0398, 0.002), (0.0240, 0.0398, 0.002), (0.0100, 0.0392, 0.001)], 2), &[], 0.0024, 0.0008).go(-0.0166, 0.0, 0.0).pt(DARK)); for i in 0..4 { a.add(block(0.0008, 0.0038, 0.0008, 0.0).go(-0.0180, 0.0374, 0.0440 + 0.0025 * i as f32).pt(DARK)); }
}
/// Outline of the grip shell, anticlockwise from the lower front corner.
fn shell() -> Vec<Vec2> { rnd(&[(0.0022, -0.0562, 0.0060), (0.0232, 0.0062, 0.0070), (0.0160, 0.0130, 0.0050), (0.0218, 0.0198, 0.0080), (0.0246, 0.0305, 0.0060), (-0.0150, 0.0360, 0.0065), (-0.0243, 0.0200, 0.012), (-0.0302, 0.0075, 0.010), (-0.0582, -0.0400, 0.030), (-0.0616, -0.0606, 0.0060), (-0.0220, -0.0532, 0.060)], 3) }
/// Chequered field of the grip shell in (forward, height), for the paint: outline inside a plain border, half diagonals of a diamond, grip screw.
pub fn field() -> (Vec<Vec2>, Vec2, Vec2, Vec2) { (shrink(&shell(), 0.0062), vec2(0.00191, 0.0), vec2(0.00104, 0.00305), SCREW) }
const SCREW: Vec2 = vec2(-0.0180, -0.0110);
/// Wrap-round polymer shell with one screw either side; its diamonds are painted as height.
fn handle(a: &mut Asm) {
    a.add(pillow(&shell(), vec2(-0.0120, -0.0050), &[(GW - 0.0050, 0.0), (GW - 0.0016, 0.0012), (GW, 0.0044)]).pt(POLY));
    a.add(rod(0.0050, 0.0012, 0.0004, 18).right().go(GW - 0.0004, SCREW.y, SCREW.x).both().pt(POLY)); a.add(screw(0.0030).right().go(GW + 0.0008, SCREW.y, SCREW.x).both().pt(DARK));
}
/// Single-column magazine; at rest only the thick floor plate shows, tight under the foot.
fn mag(a: &mut Asm) {
    a.add(plate(&rnd(&[(-0.0420, -0.0660, 0.0), (0.0060, -0.0660, 0.0), (0.0330, 0.0130, 0.002), (-0.0130, 0.0130, 0.002)], 2), &[], 0.0220, 0.0024).pt(DARK)); for y in [-0.0450, -0.0280, -0.0110] { a.add(rod(0.0022, 0.0230, 0.0, 10).right().go(-0.0115, y, -0.0065 + y * 0.34).pt(PAD)); }
    a.add(plate(&rnd(&[(-0.0400, -0.0799, 0.004), (0.0170, -0.0786, 0.005), (0.0236, -0.0720, 0.004), (0.0222, -0.0640, 0.002), (-0.0470, -0.0640, 0.002)], 4), &[], 0.0300, 0.0024).pt(DARK)); a.add(plate(&rrect(-0.0110, -0.0716, 0.0440, 0.0052, 0.0018, 2), &[], 0.0312, 0.0006).pt(DARK)); a.add(rod(0.0018, 0.0306, 0.0, 10).right().go(-0.0153, -0.0745, 0.0165).pt(PAD));
}
fn blade(a: &mut Asm) { a.add(plate(&rnd(&[(0.0400, 0.0310, 0.0), (0.0500, 0.0310, 0.0), (0.0430, 0.0190, 0.014), (0.0515, 0.0070, 0.001), (0.0482, 0.0058, 0.001), (0.0382, 0.0175, 0.012)], 4), &[], 0.0092, 0.0014).pt(DARK)); }
/// Broad cocked hammer with a ribbed thumb spur.
fn hammer(a: &mut Asm) {
    a.add(plate(&rnd(&[(-0.0300, 0.0400, 0.0), (-0.0260, 0.0560, 0.004), (-0.0370, 0.0600, 0.006), (-0.0480, 0.0660, 0.003), (-0.0545, 0.0630, 0.003), (-0.0500, 0.0530, 0.006), (-0.0470, 0.0400, 0.0)], 6), &[], 0.0124, 0.0024).pt(DARK));
    for i in 0..4 { let t = i as f32 / 3.0; a.add(block(0.0100, 0.0012, 0.0011, 0.0).rx(-0.5).go(0.0, lerp(0.0615, 0.0654, t), lerp(-0.0395, -0.0480, t)).pt(DARK)); }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// `cargo test --release -p pal_gear --lib heavy_pistol -- --include-ignored`: right side, black slot-size silhouette, three-quarter views.
    #[test]
    #[ignore = "writes shots/pal_gear/heavy_pistol_detail.png"]
    fn heavy_pistol_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("tris {} size {:?} mm", m.tris(), (hi - lo) * 1000.0);
        for (n, g) in groups() { let (a, b) = g.0.bounds(); println!("group {n} {} width {:.1} mm", g.0.tris(), (b.x - a.x) * 1000.0) }
        // the preview adds a fixed sky reflection to every metal; the coated steels are matte, so show their paint without it
        let matte = |m: MeshData| m.map(|v| if v.mat == Mat::GunMetal as u8 { v.mat = Mat::GunPolymer as u8 }); let m = matte(m);
        let view = |m: &MeshData, dir: Vec3, k: f32, size: (u32, u32)| render(std::slice::from_ref(m), &Shot { eye: c + dir.normalize() * k, target: c, fov_deg: 14.0, size, ground: false, transparent: false });
        let mut o = Image::new(1600, 1300); for p in o.px.iter_mut() { *p = [255; 4] }
        o.blit(&view(&m, Vec3::X, 0.95, (1200, 700)), 0, 0); o.blit(&view(&m, vec3(0.80, 0.35, 0.75), 1.05, (800, 600)), 0, 700); o.blit(&view(&m, vec3(0.75, 0.30, -0.80), 1.05, (800, 600)), 800, 700);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 1.45, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true });
        for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
            for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 30) * 1600 + 1240 + x * 5 + k) as usize] = px } } o.px[((y + 400) * 1600 + 1360 + x) as usize] = px } }
        o.save_png("../../shots/pal_gear/heavy_pistol_detail.png").expect("saved");
        let mut o = Image::new(1600, 1200); for (i, (d, t)) in [(vec3(1.0, 0.35, 0.10), g(0.0, 0.045, 0.02)), (vec3(-1.0, 0.25, 0.25), g(0.0, 0.010, 0.0)), (vec3(0.8, 0.8, -0.7), g(0.0, 0.060, 0.06)), (vec3(1.0, 0.15, 0.55), g(0.0, -0.020, -0.01))].into_iter().enumerate() { let v = render(std::slice::from_ref(&m), &Shot { eye: t + d.normalize() * 0.7, target: t, fov_deg: 13.0, size: (800, 600), ground: false, transparent: false }); o.blit(&v, i as u32 % 2 * 800, i as u32 / 2 * 600); }
        o.save_png("../../shots/pal_gear/heavy_pistol_close.png").expect("saved");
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
        let m = build().0; assert!(m.tris() <= 10_000, "{} tris", m.tris()); let p: Vec<[Vec3; 3]> = m.idx.chunks(3).map(|t| [0, 1, 2].map(|k| m.verts[t[k] as usize].p())).collect();
        let near = |q: Vec3| p.iter().filter(|t| t.iter().any(|v| v.distance(q) < 0.14)).flat_map(|t| { let k = ((t[0].distance(t[1]).max(t[1].distance(t[2])).max(t[2].distance(t[0])) / 0.0015).ceil() as usize).clamp(1, 90); let t = *t; (0..=k).flat_map(move |i| (0..=k - i).map(move |j| (t[0] * i as f32 + t[1] * j as f32 + t[2] * (k - i - j) as f32) / k as f32)) }).map(|v| v.distance(q)).fold(f32::MAX, f32::min);
        for (n, q) in [("left_hand", S.left_hand), ("eject", S.eject), ("sight", S.sight)] { let d = near(q); println!("socket {n} {:.1} mm", d * 1000.0); assert!(d < 0.005, "{n} {d}") }
        assert!((m.bounds().0.z - S.muzzle.z).abs() < 0.001);
    }
}
