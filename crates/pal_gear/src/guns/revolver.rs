//! Double-action magnum revolver: six-inch barrel with a full-length lug and a vented rib, six-shot fluted cylinder that swings out to the left on its
//! crane, spurred hammer, flared walnut grip. Length, height and width as published for the gun type (292 / 140 / 38 mm); layout from a right side photo.
//! ESTIMATES, no source: widths of frame, barrel, grip and hammer, cylinder length, place and angle of the crane's pivot, trigger and hammer travel.
use super::*;
/// Bore height; muzzle face; axis of the cylinder below the bore; radius of the cylinder (published overall width); half width of the frame.
const BORE: f32 = 0.0543; const MUZZLE: f32 = 0.2513; const CY: f32 = BORE - 0.0132; const CR: f32 = 0.0192; const HW: f32 = 0.0080;
/// Lower edge of the window for the cylinder and of the bay for the crane; upper edge of the bay.
const FLOOR: f32 = 0.0217; const ROOF: f32 = 0.0482;
/// Rear and front face of the cylinder; front of the frame, where the barrel starts; radius of the ring of chambers.
const C0: f32 = 0.0602; const C1: f32 = 0.0976; const FRONT: f32 = 0.1167; const RING: f32 = 0.0132;
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(-0.0170, -0.0120, -0.0040), eject: g(CR, CY, 0.0660), mag: g(0.0, CY, C0), sight: g(0.0, 0.0745, 0.0520) };
pub const TRIGGER_PIN: Vec3 = g(0.0, 0.0140, 0.0660); pub const HAMMER_PIN: Vec3 = g(0.0, 0.0380, 0.0450);
/// For the reload the crane turns about this point and the bore's direction, to the left and down; then the ejector pushes the rounds backwards.
pub const CRANE_PIN: Vec3 = g(-0.0072, 0.0200, 0.1080); pub const SWING: f32 = 1.90; pub const EJECT: f32 = 0.0220;
/// Each motion described at rest, gun closed; `CARRIED` adds what a piece does with the piece that carries it.
pub const PARTS: &[Part] = &[
    Part { name: "cylinder", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, CY, C0), axis: Vec3::NEG_Z, travel: std::f32::consts::FRAC_PI_3, hand: Some(g(-CR, CY, 0.0680)) },
    Part { name: "crane", motion: Motion::Turn, moves: Moves::Reload, pivot: CRANE_PIN, axis: Vec3::Z, travel: SWING, hand: None },
    Part { name: "ejector", motion: Motion::Slide, moves: Moves::Reload, pivot: g(0.0, CY, 0.1750), axis: Vec3::Z, travel: EJECT, hand: Some(g(0.0, CY, 0.1750)) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: g(0.0, CY, C0), axis: Vec3::Z, travel: 0.0180, hand: Some(g(0.0, CY + RING, C0 - 0.0014)) },
    Part { name: "hammer", motion: Motion::Turn, moves: Moves::Shot, pivot: HAMMER_PIN, axis: Vec3::X, travel: 0.60, hand: None },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: TRIGGER_PIN, axis: Vec3::NEG_X, travel: 0.30, hand: None },
];
/// (piece, piece that carries it): a piece first makes its own motion at rest, then everything its carrier does, and so on up the chain.
pub const CARRIED: &[(&str, &str)] = &[("cylinder", "crane"), ("ejector", "cylinder"), ("mag", "ejector")];

/// Finishes of docs/ART_BIBLE.md section 7, by number: 1 dark steel (blued), 7 walnut, 8 rubber (only for dark openings), 9 brass, bullets in copper.
const DARK: Pt = pt(Mat::GunMetal, 0x42464B, 0.20); const WOOD: Pt = pt(Mat::WoodPainted, 0x70452B, 0.10); const PAD: Pt = pt(Mat::Rubber, 0x282A2C, 0.10); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.16); const COPPER: Pt = pt(Mat::MetalBare, 0x9A5E3C, 0.10);

/// Own LOD chain: the simplifier's error and the smallest part kept are tuned for this gun (see the test).
pub fn lods() -> Vec<(MeshData, f32)> {
    let m = build().0; let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let (d0, d1, d2) = ((r * 14.0).max(12.0), (r * 40.0).max(35.0), (r * 160.0).clamp(60.0, 1600.0));
    let (l1, l2) = (reduce(&m, LOD1.0, LOD1.1), reduce(&m, LOD2.0, LOD2.1)); vec![(m, d0), (l1, d1), (l2, d2)]
}
const LOD1: (f32, f32) = (0.0080, 0.0006); const LOD2: (f32, f32) = (0.0200, 0.0018);
pub fn build() -> Built { finish(asm()) }
/// Unfinished parts, for pal_bake (see `guns::paint_parts`).
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Sorted by what moves, all in gun space at rest (hammer down, cylinder closed).
pub fn groups() -> [(&'static str, Asm); 7] {
    let part = |f: fn(&mut Asm)| { let mut a = Asm::default(); f(&mut a); a };
    [("body", part(|a| { barrel(a); frame(a); handle(a) })), ("cylinder", part(cylinder)), ("crane", part(crane)), ("ejector", part(ejector)), ("mag", part(rounds)), ("hammer", part(hammer)), ("trigger", part(blade))]
}
/// Right half of a cross-section, bottom to top, mirrored to a closed outline.
fn both(h: &[(f32, f32)]) -> Vec<Vec2> { h.iter().map(|p| vec2(p.0, p.1)).chain(h.iter().rev().map(|p| vec2(-p.0, p.1))).collect() }
/// Anticlockwise outline moved inwards by `b`, point for point.
fn shrink(p: &[Vec2], b: f32) -> Vec<Vec2> { let n = p.len(); (0..n).map(|i| { let (u, w) = ((p[i] - p[(i + n - 1) % n]).normalize_or_zero().perp(), (p[(i + 1) % n] - p[i]).normalize_or_zero().perp()); p[i] + (u + w) / (1.0 + u.dot(w)).max(0.5) * b }).collect() }
/// Barrel and lug as one forging of two round lobes with a waist between them; on the left the lug is open where the ejector rod lies. The rib on four posts,
/// ramp sight, recessed muzzle.
fn barrel(a: &mut Asm) {
    const END: f32 = 0.1770; // front end of the recess
    let h = [(0.0030, 0.0300), (0.0056, 0.0308), (0.0074, 0.0328), (0.0081, 0.0358), (0.0080, 0.0392), (0.0073, 0.0424), (0.0061, 0.0454), (0.0071, 0.0479), (0.0086, 0.0503), (0.0094, 0.0530), (0.0094, 0.0558), (0.0085, 0.0585), (0.0070, 0.0608), (0.0048, 0.0625), (0.0020, 0.0636)];
    let o = both(&h); let at = |o: &[Vec2], f: f32| o.iter().map(|p| g(p.x, p.y, f)).collect::<Vec<Vec3>>(); let open = |mut m: MeshData| { let v = &m.verts; let idx: Vec<u32> = m.idx.chunks(3).filter(|t| !t.iter().all(|i| (v[*i as usize].pos[2] + END).abs() < 1e-5)).flatten().copied().collect(); m.idx = idx; m };
    a.add(open(skin(&[at(&o, END), at(&o, MUZZLE - 0.0032), at(&shrink(&o, 0.0016), MUZZLE - 0.0016)], 50.0)).pt(DARK)); a.add(block(0.0098, 0.0084, 0.0004, 0.0).go(-0.0013, 0.0417, END + 0.0002).pt(DARK));
    let mut c: Vec<Vec2> = h.iter().map(|p| vec2(p.0, p.1)).collect(); c.extend(h.iter().rev().filter(|p| p.1 > 0.0460).map(|p| vec2(-p.0, p.1))); c.extend([vec2(-0.0064, 0.0457), vec2(0.0036, 0.0457), vec2(0.0036, 0.0377), vec2(-0.0081, 0.0377)]); c.extend(h.iter().rev().filter(|p| p.1 < 0.0370).map(|p| vec2(-p.0, p.1)));
    a.add(open(slab(&c, &[], END - FRONT, 0.0).go(0.0, 0.0, (END + FRONT) * 0.5)).pt(DARK));
    a.add(turn(&[(0.0, 0.0), (0.0083, 0.0), (0.0083, 0.0140), (0.0052, 0.0140), (0.0052, 0.0060), (0.0, 0.0060)], 0.0012, 20).fwd().go(0.0, BORE, MUZZLE - 0.0140).pt(DARK)); a.add(rod(0.0052, 0.0010, 0.0, 14).fwd().go(0.0, BORE, MUZZLE - 0.0070).pt(PAD));
    let slots: Vec<Vec<Vec2>> = [0.1420, 0.1760, 0.2100].iter().map(|f| rrect(*f, 0.0651, 0.0250, 0.0026, 0.0012, 2)).collect(); a.add(plate(&rnd(&[(FRONT - 0.0020, 0.0625, 0.0), (0.2440, 0.0625, 0.0), (0.2460, 0.0688, 0.002), (FRONT - 0.0020, 0.0688, 0.0)], 2), &slots, 0.0076, 0.0005).pt(DARK));
    a.add(plate(&rnd(&[(0.2130, 0.0680, 0.0), (0.2440, 0.0680, 0.0), (0.2424, 0.0752, 0.0010), (0.2380, 0.0757, 0.0040), (0.2190, 0.0698, 0.0100)], 3), &[], 0.0036, 0.0006).pt(DARK));
    // ribs across the ramp against glare, and the pin that holds the blade
    for i in 0..8 { let f = 0.2225 + 0.0019 * i as f32; a.add(block(0.0030, 0.0008, 0.0008, 0.0).rx(0.30).go(0.0, 0.0709 + (f - 0.2225) * 0.31, f).pt(DARK)); } a.add(rod(0.0009, 0.0042, 0.0002, 10).right().go(-0.0021, 0.0706, 0.2360).pt(DARK));
}
/// One side of a plate, cut along the plane x = `x`: `right` keeps what lies right of it and closes the cut, otherwise the left part stays open there.
fn side(mut m: MeshData, x: f32, right: bool) -> MeshData {
    let far = m.verts.iter().fold(f32::MAX, |k, v| k.min(v.pos[0])) + 1e-5; let idx: Vec<u32> = m.idx.chunks(3).filter(|t| { let p = [0, 1, 2].map(|k| m.verts[t[k] as usize].pos[0]); if right { !p.iter().all(|q| *q < x) || p.iter().all(|q| *q < far) } else { !p.iter().all(|q| *q > x) } }).flatten().copied().collect(); m.idx = idx;
    m.map(|v| v.pos[0] = if right { v.pos[0].max(x) } else { v.pos[0].min(x) })
}
/// Frame and grip straps in one line. In front of the cylinder the right side is solid; the left side has the bay that the crane fills, flush with the frame.
/// Round recoil shield, swelling that carries the barrel, guard, rear sight, screws, latch on the left.
fn frame(a: &mut Asm) {
    const CUT: f32 = 0.0042; const B: f32 = 0.0014; // wall of the bay, chamfer
    let row = grip_rows(); let line = |bay: bool| { let mut o = vec![(-0.0402, -0.0629, 0.0), (-0.0382, -0.0640, 0.0), (0.0110, -0.0640, 0.0), (0.0130, -0.0629, 0.0)]; o.extend(row.iter().filter(|k| k[3] < 0.0015).map(|k| (k[2] + 0.0003, k[3], 0.0)));
        o.extend([(0.0246, 0.0054, 0.005), (0.0430, 0.0125, 0.010), (0.0900, 0.0145, 0.010), (0.1055, 0.0155, 0.014)]);
        if bay { o.extend([(0.1144, FLOOR, 0.0), (0.0980, FLOOR, 0.0), (0.0588, FLOOR, 0.0010), (0.0588, 0.0619, 0.0010), (0.0980, 0.0619, 0.0010), (0.0980, ROOF, 0.0), (0.1170, ROOF, 0.0)]) } else { o.push((0.1170, 0.0232, 0.010)) }
        o.extend([(0.1170, 0.0688, 0.0026), (0.0490, 0.0700, 0.0030), (0.0445, 0.0668, 0.006), (0.0385, 0.0520, 0.010), (0.0330, 0.0468, 0.008), (0.0140, 0.0452, 0.021)]); o.extend(row.iter().rev().filter(|k| k[1] < 0.0287).map(|k| (k[0] - 0.0003, k[1], 0.0))); rnd(&o, 4) };
    a.add(side(plate(&line(false), &[rnd(&[(0.0588, FLOOR + 0.0002, 0.0016), (0.0980, FLOOR + 0.0002, 0.0012), (0.0980, 0.0605, 0.0012), (0.0588, 0.0605, 0.0016)], 2)], HW * 2.0, B).smooth_normals(30.0), CUT, true).pt(DARK));
    // no chamfer along the bay: only a fine seam stays between frame and crane
    a.add(side(plate(&line(true), &[], HW * 2.0, B).smooth_normals(30.0), CUT, false).map(|v| if v.pos[0] < -HW + 1e-4 && -v.pos[2] > 0.0965 { if (v.pos[1] - FLOOR + B).abs() < 2e-4 { v.pos[1] = FLOOR - 0.0001 } if (v.pos[1] - ROOF - B).abs() < 2e-4 { v.pos[1] = ROOF + 0.0001 } }).pt(DARK));
    a.add(turn(&[(0.0, 0.0), (0.0120, 0.0), (0.0165, 0.0030), (0.0172, 0.0048), (0.0172, 0.0060), (0.0, 0.0060)], 0.0006, 28).fwd().go(0.0, CY, 0.0530).pt(DARK));
    a.add(skin(&[(0.0990, 0.0076, 0.0090), (0.1050, 0.0088, 0.0098), (0.1130, 0.0097, 0.0102), (FRONT + 0.0006, 0.0098, 0.0102), (FRONT + 0.0010, 0.0094, 0.0098)].map(|(f, w, h)| ring(g(0.0, 0.0588, f), Vec3::X * w, Vec3::Y * h, 2.4, 20)), 50.0).pt(DARK));
    // guard: a flat band, longer than high, running into the frame behind the trigger and in front of it
    a.add(plate(&rnd(&[(0.0330, 0.0150, 0.0), (0.0402, 0.0082, 0.012), (0.0452, -0.0150, 0.022), (0.0905, -0.0150, 0.028), (0.1015, 0.0125, 0.020), (0.1110, 0.0210, 0.0), (0.1010, 0.0190, 0.0), (0.0962, 0.0130, 0.008), (0.0868, -0.0122, 0.025), (0.0482, -0.0122, 0.018), (0.0464, 0.0112, 0.004), (0.0430, 0.0160, 0.0)], 5), &[], 0.0120, 0.0012).pt(DARK));
    a.add(plate(&rnd(&[(0.0480, 0.0690, 0.0), (0.0800, 0.0690, 0.0), (0.0780, 0.0712, 0.001), (0.0560, 0.0722, 0.001), (0.0480, 0.0722, 0.0)], 1), &[], 0.0090, 0.0006).pt(DARK)); a.add(slab(&pts(&[(-0.0064, 0.0700), (0.0064, 0.0700), (0.0064, 0.0746), (0.0016, 0.0746), (0.0016, 0.0724), (-0.0016, 0.0724), (-0.0016, 0.0746), (-0.0064, 0.0746)]), &[], 0.0084, 0.0006).go(0.0, 0.0, 0.0522).pt(DARK));
    // screws of the frame, two pins through it, screws for height and side of the rear sight
    a.add(screws(HW, 0.0023, &[(0.0180, 0.0846), (0.0336, 0.0394)]).pt(DARK)); for (y, f) in [(0.0395, 0.0462), (0.0180, 0.0700)] { a.add(rod(0.0013, HW * 2.0 + 0.0005, 0.0002, 12).right().go(-HW - 0.00025, y, f).pt(DARK)); } a.add(screw(0.0018).go(0.0, 0.0723, 0.0690).pt(DARK)); a.add(screw(0.0013).right().go(0.0066, 0.0722, 0.0522).pt(DARK));
    a.add(plate(&rnd(&[(0.0400, 0.0350, 0.004), (0.0520, 0.0350, 0.003), (0.0520, 0.0450, 0.003), (0.0420, 0.0460, 0.005)], 3), &[], 0.0050, 0.0014).go(-HW - 0.0018, 0.0, 0.0).pt(DARK));
    for i in 0..5 { a.add(block(0.0010, 0.0066, 0.0008, 0.0).go(-HW - 0.0042, 0.0403, 0.0436 + 0.0014 * i as f32).pt(DARK)); } // grip ribs of the latch
}
/// Rear and front edge (forward, height) and half width of the grip, from the foot upwards.
fn grip_rows() -> Vec<[f32; 5]> {
    const K: [[f32; 5]; 9] = [[-0.0404, -0.0616, 0.0132, -0.0616, 0.0186], [-0.0396, -0.0530, 0.0132, -0.0510, 0.0184], [-0.0356, -0.0390, 0.0112, -0.0360, 0.0170], [-0.0296, -0.0250, 0.0112, -0.0220, 0.0170], [-0.0222, -0.0110, 0.0150, -0.0095, 0.0174], [-0.0146, 0.0030, 0.0222, 0.0010, 0.0164], [-0.0068, 0.0170, 0.0262, 0.0110, 0.0140], [0.0010, 0.0285, 0.0264, 0.0220, 0.0112], [0.0090, 0.0365, 0.0230, 0.0325, 0.0088]];
    let at = |t: f32| { let i = (t as usize).min(7); let u = t - i as f32; let k = |j: i32| K[(i as i32 + j).clamp(0, 8) as usize]; let (p, q, r, s) = (k(-1), k(0), k(1), k(2)); std::array::from_fn::<f32, 5, _>(|c| 0.5 * (2.0 * q[c] + (r[c] - p[c]) * u + (2.0 * p[c] - 5.0 * q[c] + 4.0 * r[c] - s[c]) * u * u + (3.0 * q[c] - p[c] - 3.0 * r[c] + s[c]) * u * u * u)) };
    (0..=20).map(|i| at(i as f32 * 0.4)).collect()
}
/// Walnut grip, full and round in section: belly for the palm, flare at the foot, tapering into the frame at the top. The steel of the frame shows as a strip
/// along its front and back; one plain screw on a washer.
fn handle(a: &mut Asm) {
    let oval = |k: [f32; 5], y: f32, i: f32| { let (b, f) = (g(0.0, k[1] + y, k[0]), g(0.0, k[3] + y, k[2])); let v = (f - b) * 0.5; ring((b + f) * 0.5, Vec3::X * (k[4] + 0.0006 - i), v - v.normalize() * i, 2.5, 26) };
    let row = grip_rows(); let n = row.len() - 1; let mut v = vec![oval(row[0], -0.0022, 0.0046), oval(row[0], -0.0016, 0.0018), oval(row[0], -0.0006, 0.0004)]; v.extend(row.iter().map(|k| oval(*k, 0.0, 0.0))); v.push(oval(row[n], 0.0014, 0.0022)); a.add(skin(&v, 50.0).pt(WOOD));
    a.add(rod(0.0034, 0.0014, 0.0003, 14).right().go(0.0170, -0.0100, -0.0040).both().pt(DARK)); a.add(screws(0.0182, 0.0018, &[(-0.0100, -0.0040)]).pt(DARK));
}
/// Fluted cylinder: each flute is cut by a ball-nosed cutter (radius `Q`, its path `D` from the axis), so it ends in a round like a finger tip. Every ring has points
/// exactly on the edges of the flutes, which keeps them crisp. Dark chamber mouths in front.
fn cylinder(a: &mut Asm) {
    const D: f32 = 0.0232; const Q: f32 = 0.0080; const NOSE: f32 = 0.0786; const PI6: f32 = std::f32::consts::FRAC_PI_6;
    // `r`: radius of the ring; `z`: how far behind the centre of the cutter it lies, None where there is no flute
    let ringat = |f: f32, r: f32, z: Option<f32>| { let q2 = z.map_or(0.0, |z| (Q * Q - z * z).max(0.0)); let edge = if z.is_some() { ((D * D + CR * CR - q2) / (2.0 * D * CR)).clamp(-1.0, 1.0).acos().max(0.05) } else { PI6 * 0.5 };
        (0..72).map(|i| { let j = (i % 12) as f32 - 3.0; let e = if j <= 3.0 { edge * j / 3.0 } else { edge + (2.0 * PI6 - 2.0 * edge) * (j - 3.0) / 6.0 }; let t = (i / 12) as f32 * 2.0 * PI6 + e; let s = q2 - (D * e.sin()).powi(2); let cut = if s > 0.0 && j.abs() < 3.0 { (D * e.cos() - s.sqrt()).min(CR) } else { CR }; let r = r - (CR - cut); g(-r * t.cos(), CY + r * t.sin(), f) }).collect::<Vec<Vec3>>() };
    let end = (Q * Q - (D - CR) * (D - CR)).sqrt(); let mut v = vec![ringat(C0, CR - 0.0010, None), ringat(C0 + 0.0010, CR, None), ringat(0.0700, CR, None)]; v.extend([1.0, 0.94, 0.82, 0.64, 0.40, 0.0].map(|k| ringat(NOSE - end * k, CR, Some(end * k)))); v.extend([ringat(C1 - 0.0012, CR, Some(0.0)), ringat(C1, CR - 0.0012, Some(0.0))]); 
    // the lands are parts of one round cylinder: light them as such, whatever the spacing of the points
    let lands = skin(&v, 24.0).map(|v| { let q = vec3(v.pos[0], v.pos[1] - CY, 0.0); if (q.length() - CR).abs() < 2e-5 && v.n().dot(q / CR) > 0.9 { v.set_n(q) } }); a.add(lands.pt(DARK));
    for i in 0..6 { let t = (i as f32 + 0.5) / 6.0 * std::f32::consts::TAU; let (s, c) = t.sin_cos(); a.add(rod(0.0047, 0.0007, 0.0, 12).fwd().go(RING * c, CY + RING * s, C1 - 0.0006).pt(PAD)); }
}
/// Crane: its arm fills the bay of the frame, flush on the left; its top is an arc about the pivot, so that it swings out under the barrel. A short tube carries the cylinder.
fn crane(a: &mut Asm) {
    let top = |x: f32| CRANE_PIN.y + (0.0281f32.powi(2) - (x - CRANE_PIN.x).powi(2)).max(0.0).sqrt() - 0.0001;
    a.add(plate(&rnd(&[(0.0983, FLOOR + 0.0002, 0.0), (0.1141, FLOOR + 0.0002, 0.0), (0.1165, 0.0252, 0.003), (0.1165, 0.0480, 0.0), (0.0983, 0.0480, 0.0)], 3), &[], 0.0120, 0.0002).go(-0.0020, 0.0, 0.0).map(|v| if v.pos[1] > 0.0470 { v.pos[1] = v.pos[1].min(top(v.pos[0])) }).pt(DARK)); a.add(rod(0.0040, 0.0020, 0.0, 12).fwd().go(0.0, CY, 0.0966).pt(DARK));
}
/// Star behind the cylinder on a rod through its axis; the front of the rod lies in the open recess of the lug. Pushed back by `EJECT` it lifts the rounds out.
fn ejector(a: &mut Asm) {
    let star: Vec<Vec2> = (0..12).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::PI / 6.0) * if i % 2 == 0 { 0.0098 } else { 0.0074 }).collect(); a.add(slab(&star, &[], 0.0014, 0.0003).go(0.0, CY, C0 - 0.0005).pt(DARK));
    a.add(rod(0.0024, 0.0560, 0.0, 8).fwd().go(0.0, CY, C0).pt(DARK)); a.add(rod(0.0022, 0.0530, 0.0, 10).fwd().go(0.0, CY, 0.1150).pt(DARK));
    let knurl: Vec<Vec2> = (0..36).map(|i| Vec2::from_angle(i as f32 * std::f32::consts::PI / 18.0) * if i % 2 == 0 { 0.0030 } else { 0.0026 }).collect(); a.add(slab(&knurl, &[], 0.0085, 0.0005).go(0.0, CY, 0.17075).pt(DARK));
}
/// Six rounds in the chambers; closed, only the case heads show in the gap in front of the recoil shield.
fn rounds(a: &mut Asm) {
    for i in 0..6 { let t = (i as f32 + 0.5) / 6.0 * std::f32::consts::TAU; let (x, y) = (RING * t.cos(), CY + RING * t.sin()); a.add(turn(&[(0.0, 0.0), (0.0055, 0.0), (0.0055, 0.0014), (0.0047, 0.0016), (0.0047, 0.0300)], 0.0, 10).fwd().go(x, y, C0 - 0.0014).pt(BRASS)); a.add(turn(&[(0.0047, 0.0), (0.0040, 0.0060), (0.0022, 0.0090), (0.0, 0.0095)], 0.0, 8).fwd().go(x, y, C0 + 0.0286).pt(COPPER)); a.add(rod(0.0022, 0.0005, 0.0, 8).fwd().go(x, y, C0 - 0.0015).pt(COPPER)); }
}
/// Hammer at rest against the frame; its spur is one tongue that thins and widens to the rear and curls up at the ribbed tip.
fn hammer(a: &mut Asm) {
    a.add(plate(&rnd(&[(0.0350, 0.0430, 0.0), (0.0530, 0.0400, 0.0), (0.0530, 0.0640, 0.001), (0.0455, 0.0660, 0.004), (0.0400, 0.0625, 0.006), (0.0330, 0.0555, 0.006)], 4), &[], 0.0084, 0.0010).pt(DARK));
    let k = [(0.0450, 0.0565, 0.0040, 0.0085), (0.0385, 0.0570, 0.0041, 0.0066), (0.0325, 0.0582, 0.0046, 0.0048), (0.0275, 0.0598, 0.0054, 0.0036), (0.0235, 0.0616, 0.0060, 0.0030), (0.0205, 0.0634, 0.0058, 0.0025), (0.0190, 0.0644, 0.0046, 0.0017)]; let n = k.len();
    a.add(skin(&(0..n).map(|i| { let (p, q) = (k[i.saturating_sub(1)], k[(i + 1).min(n - 1)]); let d = vec2(q.0 - p.0, q.1 - p.1).normalize_or_zero().perp(); let c = k[i]; ring(g(0.0, c.1, c.0), Vec3::X * c.2, g(0.0, d.y, d.x) * c.3, 2.6, 14) }).collect::<Vec<_>>(), 50.0).pt(DARK));
    for i in 0..5 { let f = 0.0254 - 0.0012 * i as f32; a.add(block(0.0078, 0.0011, 0.0006, 0.0).rx(-0.36).go(0.0, 0.0641 + (0.0235 - f) * 0.38, f).pt(DARK)); }
}
fn blade(a: &mut Asm) { a.add(plate(&rnd(&[(0.0610, 0.0175, 0.0), (0.0650, 0.0010, 0.012), (0.0722, -0.0088, 0.010), (0.0768, -0.0108, 0.0016), (0.0780, -0.0080, 0.0016), (0.0738, -0.0036, 0.010), (0.0722, 0.0030, 0.010), (0.0740, 0.0175, 0.0)], 5), &[], 0.0080, 0.0014).pt(DARK)); }
#[cfg(test)]
mod tests {
    use super::*;
    /// `cargo test --release -p pal_gear --lib revolver -- --include-ignored`: right side, black slot-size silhouette, three-quarter views.
    #[test]
    #[ignore = "writes shots/pal_gear/revolver_shape.png"]
    fn revolver_picture() {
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
        o.save_png("../../shots/pal_gear/revolver_shape.png").expect("saved"); let mut b = Image::new(1600, 700); b.px.copy_from_slice(&o.px[..1600 * 700]); b.save_png("../../shots/pal_gear/item_12.png").expect("saved");
        let mut o = Image::new(1600, 1200); for (i, (d, t)) in [(vec3(1.0, 0.35, 0.10), g(0.0, 0.045, 0.02)), (vec3(-1.0, 0.25, 0.25), g(0.0, 0.010, 0.0)), (vec3(0.8, 0.8, -0.7), g(0.0, 0.060, 0.06)), (vec3(1.0, 0.15, 0.55), g(0.0, -0.020, -0.01))].into_iter().enumerate() { let v = render(std::slice::from_ref(&m), &Shot { eye: t + d.normalize() * 0.7, target: t, fov_deg: 13.0, size: (800, 600), ground: false, transparent: false }); o.blit(&v, i as u32 % 2 * 800, i as u32 / 2 * 600); }
        o.save_png("../../shots/pal_gear/revolver_close.png").expect("saved");
        // left side closed, then swung out, from the left rear and from above, and with the rod pushed
        let open = |push: f32| matte(moved(1.0, push).into_iter().fold(MeshData::new(), |m, (_, g)| m.with(g)));
        let mut o = Image::new(1600, 1200); for (i, (m, d)) in [(m.clone(), -Vec3::X), (open(0.0), vec3(-0.8, 0.35, 0.75)), (open(0.0), vec3(-0.5, 0.9, -0.5)), (open(1.0), vec3(-0.9, 0.4, 0.4))].into_iter().enumerate() { o.blit(&view(&m, d, 1.05, (800, 600)), i as u32 % 2 * 800, i as u32 / 2 * 600); }
        o.save_png("../../shots/pal_gear/revolver_open.png").expect("saved");
    }
    /// Pieces with the crane turned by `swing` and the ejector pushed by `push` (0..1), each carried up the chain.
    fn moved(swing: f32, push: f32) -> Vec<(&'static str, MeshData)> {
        groups().into_iter().map(|(n, a)| { let mut m = a.0; let mut at = Some(n); while let Some(p) = at.and_then(|n| PARTS.iter().find(|p| p.name == n)) {
            m = match p.name { "ejector" => m.at(p.axis * p.travel * push), "crane" => m.at(-p.pivot).rz(p.travel * p.axis.z * swing).at(p.pivot), _ => m }; at = CARRIED.iter().find(|c| c.0 == p.name).map(|c| c.1) } (n, m) }).collect()
    }
    /// Points on the faces of a mesh, at most 0.8 mm apart.
    fn dots(m: &MeshData) -> Vec<Vec3> { m.idx.chunks(3).flat_map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let k = (a.distance(b).max(b.distance(c)).max(c.distance(a)) / 0.0008).ceil().clamp(1.0, 220.0) as usize; (0..=k).flat_map(move |i| (0..=k - i).map(move |j| (a * i as f32 + b * j as f32 + c * (k - i - j) as f32) / k as f32)) }).collect() }
    /// With the crane fully out, neither the cylinder nor the rounds touch frame, barrel, hammer or trigger, before and after the ejector's push.
    #[test]
    fn rounds_clear_the_frame() {
        let axis = |v: Vec3| { let o = v - CRANE_PIN; let (s, c) = SWING.sin_cos(); CRANE_PIN + vec3(o.x * c - o.y * s, o.x * s + o.y * c, o.z) };
        let gap = |p: Vec3, f0: f32, f1: f32, r: f32, q: &[Vec3]| q.iter().map(|d| { let z = d.z.clamp(-f1, -f0); let e = vec2(d.x - p.x, d.y - p.y).length() - r; if z == d.z { e } else { vec2(e.max(0.0), d.z - z).length() } }).fold(f32::MAX, f32::min);
        let solid: Vec<Vec3> = groups().iter().filter(|g| matches!(g.0, "body" | "hammer" | "trigger")).flat_map(|g| dots(&g.1.0)).collect(); let c = gap(axis(g(0.0, CY, C0)), C0, C1, CR, &solid); println!("clear cylinder {:.1} mm", c * 1000.0); assert!(c > 0.0003, "cylinder {c}");
        for back in [0.0, EJECT] { for i in 0..6 { let t = (i as f32 + 0.5) / 6.0 * std::f32::consts::TAU; let p = axis(g(RING * t.cos(), CY + RING * t.sin(), C0)); let d = gap(p, C0 - 0.0014 - back, C0 + 0.0381 - back, 0.0055, &solid); println!("clear round {i} pushed {:.0} mm: {:.1} mm", back * 1000.0, d * 1000.0); assert!(d > 0.0005, "round {i} {d}") } }
        let m = moved(1.0, 1.0); let (a, b) = m.iter().find(|m| m.0 == "mag").map(|m| m.1.bounds()).expect("mag"); let r = axis(g(0.0, CY, C0)); assert!((a.x + b.x - 2.0 * r.x).abs() < 0.0015 && (b.z - (-C0 + 0.0014 + EJECT)).abs() < 0.0002, "chain {a} {b}");
    }
    /// On its whole way out nothing of the crane, the cylinder or the rod dips into frame, barrel, hammer or trigger.
    #[test]
    fn crane_swings_free() {
        let mut solid = MeshData::new(); for (n, g) in groups() { if matches!(n, "body" | "hammer" | "trigger") { solid.append(&g.0); } } let bvh = pal_core::mesh::TriBvh::new(&solid); let nrm: Vec<Vec3> = solid.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| solid.verts[t[k] as usize].p()); (b - a).cross(c - a) }).collect();
        // inside: most of these directions first meet the back of a face
        let dirs = [vec3(0.05, 1.0, 0.03), vec3(-0.04, -1.0, 0.05), vec3(0.06, 0.03, 1.0), vec3(-0.05, 0.04, -1.0), vec3(-1.0, 0.05, 0.04)]; let inside = |p: Vec3| dirs.iter().filter(|d| bvh.hit_tri(p, d.normalize(), 0.5).is_some_and(|(_, k)| nrm[k as usize].dot(**d) > 0.0)).count() >= 3;
        let mut worst: Vec<(usize, f32, &str, Vec3)> = vec![]; for i in 0..=38 { let s = i as f32 / 38.0; for (n, m) in moved(s, 0.0) { if !matches!(n, "crane" | "cylinder" | "ejector") { continue }
            let hit: Vec<Vec3> = dots(&m).into_iter().step_by(3).filter(|p| (n != "ejector" || -p.z > 0.1) && inside(*p)).collect(); if let Some(p) = hit.first() { worst.push((hit.len(), s, n, *p * 1000.0)) } } }
        for w in &worst { println!("swing {:.2} {} touches at {} points, first {:.1?}", w.1, w.2, w.0, w.3) } println!("swing free {}", worst.is_empty()); assert!(worst.is_empty());
    }
    /// LOD budgets, and every part's name and hand point.
    #[test]
    fn lods_and_parts_fit() {
        if std::env::var_os("PAL_SWEEP").is_some() { let m = build().0; for min in [0.008, 0.010, 0.014, 0.020, 0.030, 0.045] { println!("sweep min {min} {:?}", [0.0003, 0.0006, 0.001, 0.0016, 0.0024, 0.004].map(|e| (e, reduce(&m, min, e).tris()))) } }
        let g = groups(); assert_eq!(g[0].0, "body"); assert_eq!(g.iter().skip(1).map(|g| g.0).collect::<Vec<_>>(), PARTS.iter().map(|p| p.name).collect::<Vec<_>>());
        for (p, g) in PARTS.iter().zip(g.iter().skip(1)) { if let Some(h) = p.hand { let d = dots(&g.1.0).iter().map(|q| q.distance(h)).fold(f32::MAX, f32::min); println!("hand {} {:.1} mm", p.name, d * 1000.0); assert!(d < 0.005, "{} {d}", p.name) } }
        let l: Vec<usize> = lods().iter().map(|l| l.0.tris()).collect(); println!("lods {l:?}"); assert!((2_300..=3_500).contains(&l[1]) && (700..=1_300).contains(&l[2]), "{l:?}");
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
