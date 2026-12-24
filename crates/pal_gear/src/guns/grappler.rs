//! Line thrower ("grappler"): our own design after the ship's line-throwing gun. Compressed-air bottle as the butt, cast frame, open drum of cream line slung
//! under it between two cheeks, short barrel with the folded grapnel in its mouth. Not a real gun type; paint from the Shoals palette, not the gun finishes.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};
/// Barrel axis above the palm; mouth of the barrel; axle of the drum.
const A: f32 = 0.078; const MOUTH: f32 = 0.300; const DF: f32 = 0.133; const DY: f32 = -0.017; const NOTCH: f32 = 0.040; const LINE: f32 = 0.139;
pub const S: Sockets = Sockets { muzzle: g(0.0, A, MOUTH), left_hand: g(0.0, 0.0165, 0.240), eject: g(0.0355, DY, DF), mag: g(0.0, DY - 0.0410, DF), sight: g(0.0, LINE - 0.003, NOTCH) };
pub const PARTS: &[Part] = &[
    Part { name: "hook", motion: Motion::Leave, moves: Moves::Both, pivot: g(0.0, A, MOUTH), axis: Vec3::NEG_Z, travel: 0.060, hand: Some(g(-0.0125, A, MOUTH + 0.0230)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, 0.0340, 0.0420), axis: Vec3::NEG_X, travel: 0.30, hand: None },
    Part { name: "drum", motion: Motion::Turn, moves: Moves::Spin, pivot: g(0.0, DY, DF), axis: Vec3::X, travel: 0.0, hand: Some(g(0.0710, DY - 0.0340, DF)) },
];
/// Worn teal enamel over cast metal, cream, dark steel (in two finishes) with rubber and black polymer. Coral marks what the tool is known by, against a dark coat too: the discs
/// of the drum, the hook and one band. The barbs of the hook are bare zinc. `DISC` and `HOOK` are coral with a number of their own, because each wears differently.
const BODY: Pt = pt(Mat::MetalPainted, 0x2F6463, 0.45); const CREAM: Pt = pt(Mat::MetalPainted, 0xE9DDC3, 0.45); const CORAL_P: Pt = pt(Mat::MetalPainted, 0xEE6345, 0.40); const IRON: Pt = pt(Mat::GunMetal, 0x42464B, 0.30); const GREY: Pt = pt(Mat::GunMetal, 0x5C6165, 0.34); const POLY: Pt = pt(Mat::GunPolymer, 0x303235, 0.16);
const DISC: Pt = pt(Mat::MetalPainted, 0xEE6346, 0.40); const HOOK: Pt = pt(Mat::MetalPainted, 0xEE6347, 0.40);
const GALV: Pt = pt(Mat::MetalBare, 0x7C8387, 0.34); const LINE_P: Pt = pt(Mat::Knit, 0xCDBB92, 0.20);
/// Own chains, finer than `part_lods`: crank, drum holes and flukes must survive the first step.
pub fn lods() -> Vec<(MeshData, f32)> { let m = build().0; vec![(m.clone(), 12.0), (reduce(&m, 0.0140, 0.0011), 35.0), (reduce(&finish(all(FAR)).0, 0.0300, 0.0025), 60.0)] }
/// Extra height of the bottle's band in the farthest level: more than its error, or the bottle breaks through the coral.
const FAR: f32 = 0.0045;
pub fn hook_lods() -> Vec<(MeshData, f32)> { let m = hook().0; vec![(m.clone(), 12.0), (reduce(&m, 0.0100, 0.0005), 35.0), (reduce(&m, 0.0200, 0.0018), 60.0)] }
pub fn build() -> Built { finish(asm()) }
pub fn asm() -> Asm { all(0.0) }
fn all(proud: f32) -> Asm { let mut a = Asm::default(); for (_, g) in split(proud) { a.add(g.0); } a }
pub fn groups() -> [(&'static str, Asm); 4] { split(0.0) }
fn split(proud: f32) -> [(&'static str, Asm); 4] {
    let (mut a, mut h, mut t, mut d) = (Asm::default(), Asm::default(), Asm::default(), Asm::default()); frame(&mut a); barrel(&mut a); bottle(&mut a, proud); grapnel(&mut h, false, g(0.0, A, MOUTH)); plug(&mut h); trig(&mut t); drum(&mut d);
    [("body", a), ("hook", h), ("trigger", t), ("drum", d)]
}
/// The thrown hook: origin at its eye, pointing along -Z, flukes open.
pub fn hook() -> Built { finish(hook_asm()) }
pub fn hook_asm() -> Asm { let mut a = Asm::default(); grapnel(&mut a, true, Vec3::ZERO); a }

/// Band around a tube: no inner face, centred on y = 0.
fn sleeve(ri: f32, ro: f32, h: f32, n: u32) -> MeshData { turn(&[(ri, -h * 0.5), (ro, -h * 0.5), (ro, h * 0.5), (ri, h * 0.5)], 0.0, n) }
fn frame(a: &mut Asm) {
    // cast frame, one clipped corner at the upper front; cheeks that carry the drum
    a.add(plate(&rnd(&[(-0.045, 0.040, 0.006), (0.072, 0.034, 0.004), (0.186, 0.046, 0.005), (0.186, 0.098, 0.0), (0.164, 0.120, 0.0), (0.010, 0.120, 0.012), (-0.045, 0.112, 0.008)], 3), &[], 0.0560, 0.0036).pt(BODY));
    for s in [1.0, -1.0] {
        a.add(plate(&rnd(&[(0.092, 0.066, 0.006), (0.176, 0.066, 0.006), (0.168, 0.030, 0.010), (DF + 0.019, DY - 0.006, 0.010), (DF + 0.008, DY - 0.021, 0.010), (DF - 0.008, DY - 0.021, 0.010), (DF - 0.019, DY - 0.006, 0.010), (0.098, 0.030, 0.010)], 4), &[], 0.0050, 0.0014).go(s * 0.0365, 0.0, 0.0).pt(IRON));
        for (y, f) in [(0.054, 0.106), (0.054, 0.162)] { a.add(screw(0.0052).rz(-s * FRAC_PI_2).go(s * 0.0390, y, f).pt(GREY)); } a.add(rod(0.0105, 0.0030, 0.0008, 14).rz(-s * FRAC_PI_2).go(s * 0.0388, DY, DF).pt(GREY));
        // lightening recess on the flank
        a.add(plate(&rnd(&[(-0.030, 0.062, 0.005), (0.078, 0.062, 0.005), (0.078, 0.096, 0.005), (0.062, 0.106, 0.004), (-0.030, 0.102, 0.005)], 2), &[], 0.0020, 0.0006).go(s * 0.0276, 0.0, 0.0).pt(BODY));
    }
    pistol_grip(a, POLY, RUBBER, 0.042, 0.108, 0.0165);
    let hole = rnd(&[(0.0180, 0.0310, 0.004), (0.0660, 0.0310, 0.004), (0.0630, 0.0000, 0.010), (0.0200, -0.0040, 0.008)], 4);
    a.add(plate(&rnd(&[(0.0080, 0.0400, 0.0), (0.0760, 0.0400, 0.0), (0.0710, -0.0060, 0.014), (0.0080, -0.0110, 0.006)], 5), &[hole], 0.0130, 0.0020).pt(IRON));
    // pressure gauge towards the shooter, left of the sight line
    let face = |m: MeshData| m.rx(FRAC_PI_2 - 0.55).go(-0.0265, 0.1300, 0.0020); a.add(face(turn(&[(0.0, -0.012), (0.0150, -0.012), (0.0175, -0.002), (0.0175, 0.0040), (0.0150, 0.0040), (0.0150, 0.0015), (0.0, 0.0015)], 0.0, 20)).pt(IRON)); a.add(face(rod(0.0148, 0.0008, 0.0, 20).at(Vec3::Y * 0.0014)).pt(CHALK));
    a.add(face(block(0.0018, 0.0008, 0.0130, 0.0).ry(0.7).at(vec3(0.0030, 0.0026, -0.0030))).pt(IRON)); a.add(face(rod(0.0024, 0.0014, 0.0, 8).at(Vec3::Y * 0.0018)).pt(IRON));
    // rear notch
    a.add(slab(&pts(&[(-0.0110, 0.1170), (0.0110, 0.1170), (0.0110, LINE), (0.0032, LINE), (0.0032, LINE - 0.0060), (-0.0032, LINE - 0.0060), (-0.0032, LINE), (-0.0110, LINE)]).iter().map(|p| vec2(p.x * if p.y > 0.12 { 0.86 } else { 1.0 }, p.y)).collect::<Vec<_>>(), &[], 0.0060, 0.0008).go(0.0, 0.0, NOTCH).pt(IRON));
    // line guide between drum and barrel
    a.add(hoop(0.0050, 0.0088, 0.0060, 0.0010, 14).rx(-0.95).go(0.0, 0.0360, 0.1850).pt(IRON)); a.add(cable(&[g(0.0, DY + 0.0385, DF + 0.004), g(0.0, 0.0290, 0.168), g(0.0, 0.0360, 0.1850), g(0.0, 0.0500, 0.2000)], 0.0026, 7).pt(LINE_P));
}
fn barrel(a: &mut Asm) {
    a.add(bored(0.0340, 0.0278, MOUTH - 0.172, 0.095, 0.0012, 28).fwd().go(0.0, A, 0.172).pt(IRON)); a.add(rod(0.0277, 0.0004, 0.0, 20).fwd().go(0.0, A, MOUTH - 0.0948).pt(VOID));
    a.add(hoop(0.0335, 0.0395, 0.0200, 0.0024, 28).fwd().go(0.0, A, MOUTH - 0.0100).pt(GREY)); a.add(sleeve(0.0335, 0.0385, 0.0100, 28).fwd().go(0.0, A, 0.1960).pt(GREY));
    // black fore-end, hollowed to fit the barrel
    let o: Vec<Vec2> = rnd(&[(-0.0200, A - 0.0237, 0.0), (-0.0290, A - 0.0110, 0.0), (-0.0310, A - 0.0110, 0.0), (-0.0310, 0.0300, 0.010), (-0.0200, 0.0160, 0.008), (0.0200, 0.0160, 0.008), (0.0310, 0.0300, 0.010), (0.0310, A - 0.0110, 0.0), (0.0290, A - 0.0110, 0.0), (0.0200, A - 0.0237, 0.0), (0.0, A - 0.0310, 0.0)], 3); a.add(slab(&o, &[], 0.0700, 0.0008).go(0.0, 0.0, 0.2400).pt(POLY));
    for i in 0..4 { for s in [1.0, -1.0] { a.add(block(0.0010, 0.0240, 0.0030, 0.0).rz(-s * 0.06).go(s * 0.0306, 0.0440, 0.2190 + 0.0140 * i as f32).pt(VOID)); } }
    // front post
    a.add(plate(&pts(&[(0.2830, 0.1140), (0.2990, 0.1140), (0.2930, LINE), (0.2880, LINE)]), &[], 0.0032, 0.0006).pt(IRON));
}
/// Air bottle with one coral band, cradle, valve and hose to the breech.
fn bottle(a: &mut Asm, proud: f32) {
    let b = |m: MeshData| m.rx(FRAC_PI_2).go(0.0, A, -0.0340); a.add(b(turn(&[(0.0, 0.0), (0.0170, 0.0), (0.0170, 0.0120), (0.0290, 0.0170), (0.0400, 0.0270), (0.0440, 0.0400), (0.0440, 0.1540), (0.0400, 0.1690), (0.0290, 0.1800), (0.0140, 0.1850), (0.0, 0.1860)], 0.0, 28)).pt(CREAM));
    for (y, h, p) in [(0.0905, 0.0260, CORAL_P)] { a.add(b(sleeve(0.0430, 0.0447 + proud, h, 28).at(Vec3::Y * y)).pt(p)); }
    for y in [0.0480, 0.1330] { a.add(b(sleeve(0.0436, 0.0468 + proud, 0.0140, 28).at(Vec3::Y * y)).pt(GREY)); a.add(block(0.0180, 0.0120, 0.0160, 0.0020).go(0.0, A - 0.0480, -0.0340 - y).pt(GREY)); }
    a.add(plate(&rnd(&[(-0.0300, 0.0300, 0.0), (-0.0300, 0.0500, 0.0), (-0.0480, 0.0290, 0.006), (-0.1800, 0.0260, 0.004), (-0.1780, 0.0140, 0.006), (-0.0500, 0.0190, 0.010)], 3), &[], 0.0200, 0.0026).pt(IRON));
    a.add(b(turn(&[(0.0, 0.1780), (0.0300, 0.1760), (0.0340, 0.1800), (0.0320, 0.1920), (0.0240, 0.1970), (0.0, 0.1970)], 0.0, 24)).pt(RUBBER));
    // valve body on the right, hand wheel, hose
    a.add(rod(0.0095, 0.0200, 0.0014, 12).right().go(0.0140, 0.1000, -0.0320).pt(IRON)); a.add(turn(&[(0.0, 0.0), (0.0140, 0.0), (0.0150, 0.0030), (0.0140, 0.0070), (0.0, 0.0070)], 0.0010, 10).right().go(0.0350, 0.1000, -0.0320).pt(IRON));
    a.add(cable(&[g(0.0250, 0.1080, -0.0320), g(0.0330, 0.1230, -0.0100), g(0.0350, 0.1270, 0.0500), g(0.0340, 0.1220, 0.1300), g(0.0290, 0.1000, 0.1780), g(0.0200, 0.0960, 0.2000)], 0.0052, 7).pt(RUBBER)); a.add(rod(0.0080, 0.0130, 0.0012, 6).rx(-0.4).go(0.0265, 0.1040, -0.0310).pt(IRON)); a.add(rod(0.0080, 0.0140, 0.0012, 6).fwd().go(0.0290, 0.1000, 0.1700).pt(IRON));
}
/// Folding grapnel with four flukes; `o` is the centre of its eye.
fn grapnel(a: &mut Asm, open: bool, o: Vec3) {
    a.add(hoop(0.0080, 0.0124, 0.0050, 0.0010, 18).right().at(o).pt(HOOK)); a.add(rod(0.0058, 0.0800, 0.0, 12).fwd().at(o + g(0.0, 0.0, 0.0110)).pt(HOOK)); a.add(rod(0.0125, 0.0180, 0.0020, 16).fwd().at(o + g(0.0, 0.0, 0.0140)).pt(CREAM));
    a.add(turn(&[(0.0, 0.0860), (0.0150, 0.0860), (0.0180, 0.0920), (0.0175, 0.1020), (0.0090, 0.1140), (0.0, 0.1160)], 0.0010, 16).fwd().at(o).pt(HOOK));
    // side view of one fluke: (radius, forward)
    let p: &[(f32, f32)] = if open { &[(0.0100, 0.0960), (0.0300, 0.0985), (0.0500, 0.0900), (0.0620, 0.0700), (0.0640, 0.0560)] } else { &[(0.0100, 0.0980), (0.0200, 0.0920), (0.0226, 0.0760), (0.0226, 0.0450), (0.0226, 0.0200)] };
    let path: Vec<Vec3> = p.iter().map(|q| g(0.0, q.0, q.1)).collect(); let e = p[p.len() - 1];
    for i in 0..4 { let r = |m: MeshData| m.rz((i as f32 + 0.5) * FRAC_PI_2).at(o); a.add(r(pal_core::mesh::tube(&spline(&path, 3), &[0.0040], 7)).pt(HOOK)); a.add(r(block(0.0100, 0.0100, 0.0120, 0.0016).at(g(0.0, 0.0150, 0.0960))).pt(IRON));
        // flat barb at the end, drawn to a point
        let (w, t) = (0.0085, 0.0026); let barb = slab(&pts(&[(-w * 0.7, 0.0), (w * 0.7, 0.0), (w, 0.0080), (0.0, 0.0280), (-w, 0.0080)]), &[], t * 2.0, 0.0010).rx(FRAC_PI_2); let lean = if open { -0.10 } else { 0.0 }; a.add(r(barb.rx(lean).at(g(0.0, e.0, e.1 + 0.0060))).pt(GALV)); }
}
/// Rubber seat that holds the folded hook in the barrel.
fn plug(a: &mut Asm) { a.add(turn(&[(0.0, -0.0420), (0.0266, -0.0420), (0.0266, -0.0120), (0.0190, -0.0080), (0.0, -0.0080)], 0.0010, 24).fwd().go(0.0, A, MOUTH).pt(RUBBER));  }
fn trig(a: &mut Asm) { a.add(plate(&rnd(&[(0.0360, 0.0360, 0.0), (0.0500, 0.0360, 0.0), (0.0440, 0.0200, 0.010), (0.0490, 0.0030, 0.002), (0.0430, 0.0020, 0.002), (0.0350, 0.0180, 0.010)], 4), &[], 0.0090, 0.0018).pt(IRON)); }
fn drum(a: &mut Asm) {
    let c = |m: MeshData| m.right().go(0.0, DY, DF);
    // two flanges with six holes, wound line in rows, crank with a black knob
    for s in [1.0, -1.0] { let holes: Vec<Vec<Vec2>> = (0..6).map(|i| { let t = i as f32 / 6.0 * TAU; ngon(t.cos() * 0.0300, t.sin() * 0.0300, 0.0068, 8, 0.0) }).collect(); a.add(plate(&ngon(0.0, 0.0, 0.0510, 32, 0.0), &holes, 0.0036, 0.0).go(s * 0.0305, DY, DF).pt(DISC)); }
    let n = 8; let mut p = vec![(0.0, -0.0288)]; for i in 0..n { let y = -0.0288 + 0.0576 * i as f32 / n as f32; let k = 0.0576 / n as f32; p.push((0.0372, y + 0.0003)); p.push((0.0412, y + k * 0.28)); p.push((0.0412, y + k * 0.72)); } p.push((0.0372, 0.0288)); p.push((0.0, 0.0288)); a.add(c(turn(&p, 0.0, 20)).pt(LINE_P));
    a.add(c(rod(0.0060, 0.0920, 0.0008, 12).at(Vec3::Y * -0.0410)).pt(IRON));
    a.add(plate(&rnd(&[(DF - 0.0090, DY + 0.0080, 0.007), (DF + 0.0090, DY + 0.0080, 0.007), (DF + 0.0065, DY - 0.0410, 0.006), (DF - 0.0065, DY - 0.0410, 0.006)], 4), &[], 0.0046, 0.0012).go(0.0480, 0.0, 0.0).pt(GREY));
    a.add(turn(&[(0.0, 0.0), (0.0062, 0.0), (0.0090, 0.0060), (0.0094, 0.0170), (0.0070, 0.0220), (0.0, 0.0230)], 0.0, 14).right().go(0.0500, DY - 0.0340, DF).pt(POLY));
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn within_budget() { let t = build().0.tris(); let h = hook().0; println!("grappler {t}, hook {} {:?}", h.tris(), h.bounds()); assert!((7_000..=12_000).contains(&t)); assert!((900..=2_000).contains(&h.tris())); }
    fn near(m: &MeshData, p: Vec3) -> f32 { m.idx.chunks(3).flat_map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (0..=10).flat_map(move |i| (0..=10 - i).map(move |j| (a * i as f32 + b * j as f32 + c * (10 - i - j) as f32) / 10.0)) }).map(|q| q.distance(p)).fold(f32::MAX, f32::min) }
    #[test] fn points_on_surface() { let m = build().0; let mut bad = 0; let mut say = |n: &str, d: f32| { println!("grappler {n} {:.1} mm", d * 1000.0); if d > 0.005 { bad += 1 } }; for (n, p) in [("left_hand", S.left_hand), ("eject", S.eject), ("mag", S.mag), ("sight", S.sight)] { say(n, near(&m, p)); } let gs = groups(); for p in PARTS { if let Some(h) = p.hand { let q = finish(Asm(gs.iter().find(|x| x.0 == p.name).unwrap().1.0.clone())).0; say(p.name, near(&q, h)); } } assert_eq!(bad, 0); }
    #[test] fn folded_hook_fits_the_mouth() { let h = groups()[1].1.0.bounds(); assert!(h.1.z - S.muzzle.z < 0.060 && PARTS[0].travel >= h.1.z - S.muzzle.z, "{h:?}"); }
}
