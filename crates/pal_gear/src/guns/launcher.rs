//! HAGSTANE "Quarry Bell": a hand-carried mortar. Fat amber drum held by three buckled charcoal straps, a clipped octagon breech pot with a swing-bolt
//! hatch facing the shooter, a pressure gauge, a feed hose under clamps, one off-centre carrying hoop, and two bent tubes back to a buffered pad.
//! Hidden undersides are left out (`shell`, `stud`) and small detail is paint (`tone`, `chip`, `lot_number`), so the triangles go to the outline.
use super::*;
use pal_core::math::{fbm3, Rng};
use pal_core::mesh::{mix_rgb, mul_rgb, rgb, tube};
use std::f32::consts::{FRAC_PI_2, TAU};
const BORE: f32 = 0.120; const MUZZLE: f32 = 0.420; const HAND_F: f32 = 0.250; const HAND_Y: f32 = 0.0020; const SX: f32 = -0.055; const SIGHT: f32 = 0.2040; const SIGHT_F: f32 = 0.040;
/// Breech pot: half size of the clipped octagon, rear and front face.
const POT: f32 = 0.0720; const POT_R: f32 = -0.050; const POT_F: f32 = 0.075;
/// Bore radius, drum radius at the breech and at the muzzle, lip radius, lip chamfer.
const CAL: f32 = 0.0500; const R0: f32 = 0.0810; const R1: f32 = 0.0745; const LIP: f32 = 0.0850; const CH: f32 = 0.0055;
const HOOPS: [f32; 3] = [0.108, 0.232, 0.356]; const HW: f32 = 0.0100;
/// Bearing of the strap ears and of the carrying hoop, clockwise from the top as the shooter sees it.
const EARS: f32 = 1.12; const CARRY: f32 = 0.42;
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, HAND_Y, HAND_F), eject: g(POT, 0.1350, 0.0440), mag: g(0.0, BORE, POT_R - 0.014), sight: g(SX, SIGHT, SIGHT_F) };
/// Worn amber enamel (set below #E0A030, which sunlight turns lemon), its shade, charcoal casting, pale undercoat, hose rubber, bare tube steel.
const PAINT: Pt = CAST.hue(0xD68A28); const PAINT_DK: Pt = CAST_DK.hue(0xAE6C20); const IRON: Pt = pt(Mat::GunPolymer, 0x4A4C5C, 0.34); const CREAM: Pt = pt(Mat::MetalPainted, 0xEFE4CB, 0.4); const HOSE: Pt = pt(Mat::Rubber, 0x2E3038, 0.2); const TUBE: Pt = pt(Mat::GunMetal, 0x77828C, 0.4);

/// Drum surface radius at a distance forward.
fn drum(f: f32) -> f32 { lerp(R0, R1, saturate((f - 0.092) / (0.386 - 0.092))) }
/// Place a part drawn with +Y outwards on the drum: `r` from the bore axis.
fn around(m: MeshData, ang: f32, r: f32, f: f32) -> MeshData { m.rz(-ang).go(r * ang.sin(), BORE + r * ang.cos(), f) }
/// Turn a +Y part towards the shooter.
fn rear(m: MeshData) -> MeshData { m.rx(FRAC_PI_2) }
fn oct(h: f32, c: f32) -> Vec<Vec2> { pts(&[(-h + c, -h), (h - c, -h), (h, -h + c), (h, h - c), (h - c, h), (-h + c, h), (-h, h - c), (-h, -h + c)]) }
fn pill(w: f32, l: f32) -> Vec<Vec2> { let (a, b) = (w * 0.5, l * 0.5); let c = a.min(b) * 0.6; pts(&[(-a + c, -b), (a - c, -b), (a, -b + c), (a, b - c), (a - c, b), (-a + c, b), (-a, b - c), (-a, -b + c)]) }
fn boxy(w: f32, l: f32) -> Vec<Vec2> { let (a, b) = (w * 0.5, l * 0.5); pts(&[(-a, -b), (a, -b), (a, b), (-a, b)]) }
/// Open surface of revolution about +Y. (radius, y, wear): outside runs upwards, inside downwards; `wear` marks the band that starts there.
fn shell(p: &[(f32, f32, u8)], segs: u32) -> MeshData {
    let mut m = MeshData::new(); let w = segs + 1; let mut l = 0.0;
    for k in p.windows(2) { let ((r0, y0, e), (r1, y1, _)) = (k[0], k[1]); let o = m.verts.len() as u32; let d = vec2(r0, y0).distance(vec2(r1, y1));
        for (r, y, l) in [(r0, y0, l), (r1, y1, l + d)] { for s in 0..=segs { let a = (s % segs) as f32 / segs as f32 * TAU; let mut v = Vertex::new(vec3(a.cos() * r, y, a.sin() * r), Vec3::Y, vec2(s as f32 / segs as f32 * TAU * r0.max(r1), -l)); v.wind = e; m.verts.push(v) } } l += d;
        for i in 0..segs { let k = o + i; if r0 > 1e-6 { m.idx.extend([k, k + w, k + 1]) } if r1 > 1e-6 { m.idx.extend([k + 1, k + w, k + w + 1]) } } }
    m.smooth_normals(50.0)
}
/// Boss with sloped sides and no underside: outline in (x, forward), base at y = 0, top `h` up and drawn in by `inset`.
fn stud(o: &[Vec2], h: f32, inset: f32) -> MeshData {
    let mut m = MeshData::new(); let n = o.len(); let top: Vec<Vec2> = o.iter().map(|p| vec2(p.x.signum() * (p.x.abs() - inset).max(0.0), p.y.signum() * (p.y.abs() - inset).max(0.0))).collect(); let v = |p: Vec2, y: f32| vec3(p.x, y, -p.y);
    for p in &top { m.verts.push(Vertex::new(v(*p, h), Vec3::Y, *p)) } for i in 1..n as u32 - 1 { m.idx.extend([0, i, i + 1]) } let mut l = 0.0;
    for i in 0..n { let j = (i + 1) % n; let k = m.verts.len() as u32; let d = o[i].distance(o[j]); for (p, y, u, e) in [(o[i], 0.0, l, 0), (o[j], 0.0, l + d, 0), (top[j], h, l + d, 1), (top[i], h, l, 1)] { let mut q = Vertex::new(v(p, y), Vec3::Y, vec2(u, y)); q.wind = e; m.verts.push(q) } m.idx.extend([k, k + 1, k + 2, k, k + 2, k + 3]); l += d; }
    m.smooth_normals(35.0)
}
fn nut(r: f32, h: f32) -> MeshData { stud(&ngon(0.0, 0.0, r, 6, 0.25), h, r * 0.16) }
fn pipe(p: &[Vec3], sub: u32, r: f32, segs: u32) -> MeshData { tube(&spline(p, sub), &[r], segs) }
/// Repaint a finished part by position.
fn tone(m: MeshData, f: impl Fn(Vec3, [u8; 3]) -> [u8; 3]) -> MeshData { m.map(|v| { let c = f(v.p(), [v.col[0], v.col[1], v.col[2]]); v.col[..3].copy_from_slice(&c) }) }
/// Drum paint: warm light top, deep ochre belly, paint rubbed dark against the straps, faint cast mottling.
fn drum_paint(p: Vec3, c: [u8; 3]) -> [u8; 3] {
    let (y, f) = (p.y - BORE, -p.z); let r = vec2(p.x, y).length().max(1e-4); let up = y / r;
    let c = if up > 0.0 { mix_rgb(c, rgb(0xDE922E), up * 0.60) } else { mix_rgb(c, rgb(0x8A5519), -up * 0.62) }; let d = HOOPS.iter().map(|h| ((f - h).abs() - HW).abs()).fold(9.0, f32::min).min((f - 0.074).abs());
    let c = mix_rgb(c, rgb(0x5E4122), 0.62 * (1.0 - smoothstep(0.0, 0.0120, d))); mul_rgb(c, 1.0 + 0.16 * fbm3(p * 26.0, 3, 21))
}
/// Paint chip down to steel on a surface of revolution: pale undercoat rim, bare metal inside. `surf(t)` = (radius, forward, outward lean), `t` clamped to `lim`.
#[allow(clippy::too_many_arguments)]
fn chip(a: &mut Asm, rng: &mut Rng, surf: &dyn Fn(f32) -> (f32, f32, f32), ang: f32, t: f32, w: f32, h: f32, lim: (f32, f32)) {
    let n = 7; let k: Vec<f32> = (0..n).map(|_| rng.range(0.68, 1.22)).collect();
    for (s, out, p) in [(1.0f32, 0.0007f32, CREAM.hue(0xCF9F52)), (0.74, 0.0013, STEEL.hue(0x646B71))] { let mut m = MeshData::new();
        let mut put = |x: f32, y: f32| { let (r, f, lean) = surf((t + y).clamp(lim.0, lim.1)); let b = ang + x / r; let (ro, fo) = (r + out * lean.cos(), f + out * lean.sin()); m.verts.push(Vertex::new(g(ro * b.sin(), BORE + ro * b.cos(), fo), vec3(b.sin() * lean.cos(), b.cos() * lean.cos(), -lean.sin()), vec2(x, y))) };
        put(0.0, 0.0); for i in 0..n { let q = i as f32 / n as f32 * TAU; put(q.cos() * w * k[i] * s, q.sin() * h * k[(i + 3) % n] * s) } for i in 0..n as u32 { m.idx.extend([0, 1 + i, 1 + (i + 1) % n as u32]) } a.add(m.pt(p)); }
}
/// Lot number stencilled on the right flank between the second and third strap: brushed strokes with stencil bridges, laid on the curve.
fn lot_number(a: &mut Asm, f: f32, h: f32) {
    // strokes per glyph in a unit cell (x 0..0.66, y 0..1), every one a separate cut in the stencil: 4 1 7
    const GLYPHS: [&[(f32, f32, f32, f32)]; 3] = [&[(0.02, 0.36, 0.34, 1.0), (0.0, 0.25, 0.38, 0.25), (0.50, 0.0, 0.50, 0.40), (0.50, 0.48, 0.50, 0.76)], &[(0.33, 0.24, 0.33, 1.0), (0.12, 0.78, 0.26, 0.92), (0.08, 0.09, 0.58, 0.09)], &[(0.02, 0.91, 0.62, 0.91), (0.52, 0.76, 0.38, 0.44), (0.34, 0.36, 0.22, 0.0)]];
    let mut m = MeshData::new(); let half = h * 0.090; let step = h * 0.86;
    for (i, strokes) in GLYPHS.iter().enumerate() { for &(x0, y0, x1, y1) in strokes.iter() { let (p0, p1) = (vec2(x0 - 0.33, y0 - 0.38) * h, vec2(x1 - 0.33, y1 - 0.38) * h); let side = (p1 - p0).normalize_or_zero().perp() * half; let n = 1 + ((p1 - p0).y.abs() / 0.006) as usize; let o = m.verts.len() as u32;
        for k in 0..=n { let c = p0.lerp(p1, k as f32 / n as f32); for q in [c - side, c + side] { let u = f + (i as f32 - 1.0) * step + q.x; let r = drum(u) + 0.0010; let b = FRAC_PI_2 - q.y / r; m.verts.push(Vertex::new(g(r * b.sin(), BORE + r * b.cos(), u), vec3(b.sin(), b.cos(), 0.0), q)) } if k > 0 { let e = o + 2 * k as u32; m.idx.extend([e - 2, e, e + 1, e - 2, e + 1, e - 1]) } } } }
    a.add(m.pt(pt(Mat::MetalPainted, 0x3A3340, 0.0)));
}

pub fn build() -> Built {
    let mut a = Asm::default();
    barrel(&mut a); breech(&mut a); keel(&mut a); fittings(&mut a); sights(&mut a); stock(&mut a);
    pistol_grip(&mut a, IRON, RUBBER, 0.050, 0.112, 0.0180); trigger(&mut a, 0.026, 0.072, 0.0330, 0.036, IRON, PAINT);
    finish(a)
}
fn barrel(a: &mut Asm) {
    // drum: shoulder, long taper, thick lip; the extra rings carry the rubbed paint against each strap
    let mut p = vec![(0.0640, 0.070, 0), (0.0745, 0.0740, 0), (0.0800, 0.0830, 0)]; for f in HOOPS { for d in [-0.0125f32, -0.0095, 0.0095, 0.0125] { p.push((drum(f + d), f + d, 0)) } }
    p.insert(7, (drum(0.170), 0.170, 0)); p.insert(12, (drum(0.294), 0.294, 0)); p.extend([(R1, 0.3790, 0), (LIP - 0.003, 0.3860, 1), (LIP, 0.3890, 0), (LIP, MUZZLE - CH, 1), (LIP - CH, MUZZLE, 0), (CAL + 0.0055, MUZZLE, 1), (CAL + 0.0030, MUZZLE - 0.0025, 0), (CAL + 0.0030, MUZZLE - 0.0080, 0)]);
    a.add(tone(shell(&p, 28).fwd().go(0.0, BORE, 0.0).pt(PAINT), |p, c| { let c = drum_paint(p, c); if -p.z > MUZZLE - 0.001 { let r = vec2(p.x, p.y - BORE).length(); mix_rgb(c, rgb(0x2A2620), smoothstep(LIP, CAL, r) * 0.75) } else { c } }));
    // liner: scorched at the mouth, soot fading into bare steel over the first 10 cm
    a.add(tone(shell(&[(CAL + 0.0032, MUZZLE - 0.0070, 1), (CAL, MUZZLE - 0.0095, 0), (CAL, 0.3150, 0)], 26).fwd().go(0.0, BORE, 0.0).pt(VOID.hue(0x4A4E55)), |p, c| mix_rgb(c, rgb(0x17161A), lerp(1.0, 0.45, smoothstep(0.412, 0.320, -p.z)))));
    // loaded round, same colours as the pickup: brass driving band, orange warhead, charcoal fuze ring, cream pin, stopping short of the lip
    let q = |p: &[(f32, f32, u8)], n: u32, c: Pt| shell(p, n).fwd().go(0.0, BORE, 0.0).pt(c); a.add(q(&[(CAL, 0.3450, 0), (0.0484, 0.3450, 0), (0.0484, 0.3510, 1), (0.0460, 0.3530, 0)], 22, DIAL)); a.add(q(&[(0.0462, 0.3525, 0), (0.0455, 0.3680, 0), (0.0400, 0.3830, 0), (0.0290, 0.3950, 1), (0.0230, 0.3985, 0)], 22, ORANGE)); a.add(q(&[(0.0240, 0.3975, 0), (0.0230, 0.4030, 1), (0.0150, 0.4060, 0)], 14, IRON)); a.add(q(&[(0.0125, 0.4050, 0), (0.0118, 0.4110, 1), (0.0080, 0.4140, 0), (0.0, 0.4145, 0)], 10, CREAM));
    for (i, f) in HOOPS.into_iter().enumerate() { let (r, b) = (drum(f) + 0.0078, 0.0028); let s = |f: f32| drum(f) - 0.001;
        a.add(tone(shell(&[(s(f), f - HW, 0), (r - b, f - HW, 1), (r, f - HW + b, 0), (r, f + HW - b, 1), (r - b, f + HW, 0), (s(f), f + HW, 0)], 28).fwd().go(0.0, BORE, 0.0).pt(IRON), |p, c| mul_rgb(c, lerp(0.80, 1.22, saturate((p.y - BORE) / r * 0.5 + 0.5)))));
        // closing ears with a through bolt, then the buckle that takes the free end
        for s in [-1.0f32, 1.0] { a.add(around(stud(&boxy(0.0092, 0.0205), 0.0195, 0.0012).at(vec3(s * 0.0074, 0.0, 0.0)), EARS, r - 0.0020, f).pt(IRON)); a.add(around(nut(0.0078, 0.0070).rz(-s * FRAC_PI_2).at(vec3(s * 0.0118, 0.0, 0.0)), EARS, r + 0.0085, f).pt(STEEL_LT)); } a.add(around(shell(&[(0.0034, -0.006, 0), (0.0034, 0.006, 0)], 6).right(), EARS, r + 0.0085, f).pt(STEEL_LT));
        for d in [-0.0088f32, 0.0088] { a.add(around(stud(&boxy(0.0044, 0.0270), 0.0050, 0.0010), EARS - 0.40 + d / r, r - 0.0008, f).pt(STEEL)); a.add(around(stud(&boxy(0.0230, 0.0040), 0.0050, 0.0010), EARS - 0.40, r - 0.0012, f + d * 1.33).pt(STEEL)); }
        if i < 2 { let (f0, f1) = (f + 0.0175, HOOPS[i + 1] - 0.0175); let m = (f0 + f1) * 0.5; let lean = ((R0 - R1) / 0.294).atan(); for k in 0..8 { let ang = (k as f32 + 0.5) / 8.0 * TAU; a.add(tone(around(stud(&pill(0.0135, f1 - f0), 0.0062, 0.0030).rx(-lean), ang, drum(m) - 0.0008, m).pt(PAINT_DK), drum_paint)); } } }
    lot_number(a, 0.2945, 0.0250);
    // chips: along the straps, where the ears are wrenched, and around the lip
    let mut rng = Rng::new(77); let body = |t: f32| (drum(t), t, 0.0); let lip = |t: f32| if t <= MUZZLE - CH { (LIP, t, 0.0) } else { (LIP - (t - MUZZLE + CH), t, 0.785) };
    for (hp, ang) in [(0usize, 0.90f32), (0, 1.47), (0, -0.62), (0, -1.75), (0, 2.35), (1, 0.90), (1, 1.52), (1, 0.05), (1, -1.15), (1, -2.2), (2, 0.92), (2, 1.50), (2, 0.30), (2, -0.75), (2, -1.65)] { let s = if rng.chance(0.5) { 1.0 } else { -1.0 }; let (w, h) = (rng.range(0.0050, 0.0115), rng.range(0.0032, 0.0052)); let edge = HOOPS[hp] + s * HW; let lim = if s > 0.0 { (edge, edge + 0.0070) } else { (edge - 0.0070, edge) }; let ang = ang + rng.range(-0.05, 0.05); chip(a, &mut rng, &body, ang, edge + s * h * 0.45, w, h, lim); }
    for ang in [0.35f32, 1.05, 1.62, 2.5, -0.30, -0.95, -1.55, -2.6] { let (w, h) = (rng.range(0.0060, 0.0140), rng.range(0.0040, 0.0085)); let e = MUZZLE - CH; chip(a, &mut rng, &lip, ang, e - h * 0.35, w, h, (0.3900, e)); chip(a, &mut rng, &lip, ang + 0.01, e + CH * 0.35, w * 0.9, CH * 0.9, (e, MUZZLE)); }
}
fn breech(a: &mut Asm) {
    let (m, l) = ((POT_R + POT_F) * 0.5, POT_F - POT_R); let c = 0.0290; let lit = |p: Vec3, c: [u8; 3]| mul_rgb(c, lerp(0.78, 1.20, saturate((p.y - 0.048) / 0.150)) * (1.0 + 0.14 * fbm3(p * 30.0, 2, 4)));
    a.add(tone(slab(&oct(POT, c), &[], l, 0.0070).go(0.0, BORE, m).pt(IRON), lit)); a.add(tone(slab(&oct(POT + 0.0050, c + 0.002), &[], 0.0180, 0.0040).go(0.0, BORE, POT_R + 0.016).pt(PAINT), lit));
    // hatch: dished cover with a dark dish, four swing bolts, centre nut, pull hoop, hinge on the left
    let f = POT_R; let r = |m: MeshData, x: f32, y: f32, d: f32| rear(m).go(x, BORE + y, f - d); a.add(tone(r(shell(&[(0.0580, 0.0, 0), (0.0580, 0.0085, 1), (0.0555, 0.0110, 0), (0.0500, 0.0145, 1), (0.0470, 0.0145, 0), (0.0420, 0.0085, 0), (0.0260, 0.0085, 0), (0.0240, 0.0115, 1), (0.0200, 0.0115, 0)], 24), 0.0, 0.0, 0.0).pt(PAINT), |p, c| { let q = vec2(p.x, p.y - BORE).length(); let c = lit(p, c); if q < 0.0425 && q > 0.0255 { mix_rgb(c, rgb(0x6A4619), 0.62) } else { c } }));
    for (x, y) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] { let k = 0.0420; a.add(r(stud(&boxy(0.0160, 0.0340), 0.0120, 0.0022).ry(-x * y * FRAC_PI_2 * 0.5), x * (k + 0.0030), y * (k + 0.0030), 0.0065).pt(IRON)); a.add(r(nut(0.0102, 0.0085), x * k, y * k, 0.0185).pt(STEEL_LT)); }
    a.add(r(nut(0.0205, 0.0115), 0.0, 0.0, 0.0100).pt(TUBE)); a.add(r(shell(&[(0.0090, 0.0, 0), (0.0090, 0.0070, 1), (0.0065, 0.0095, 0), (0.0, 0.0095, 0)], 9), 0.0, 0.0, 0.0215).pt(STEEL_LT));
    let h = |x: f32, y: f32, d: f32| g(x, BORE + y, f - d); a.add(pipe(&[h(-0.0270, -0.0100, 0.009), h(-0.0270, -0.0150, 0.028), h(-0.0170, -0.0290, 0.036), h(0.0170, -0.0290, 0.036), h(0.0270, -0.0150, 0.028), h(0.0270, -0.0100, 0.009)], 3, 0.0046, 6).pt(TUBE));
    a.add(shell(&[(0.0, -0.0200, 0), (0.0062, -0.0200, 0), (0.0062, 0.0200, 0), (0.0, 0.0200, 0)], 8).go(-0.0630, BORE, f - 0.0060).pt(TUBE)); for y in [-0.0100, 0.0100] { a.add(r(stud(&boxy(0.0220, 0.0085), 0.0125, 0.0015), -0.0560, y, 0.0).pt(PAINT)); }
    // flanks: stamped enamel rarity plate under two hex nuts, maker's stakes, corner bolts
    let on = |m: MeshData, y: f32, f: f32, d: f32| m.right().go(POT - 0.0003 + d, y, f).both(); let (y, f) = (0.1230, -0.0040);
    a.add(on(stud(&boxy(0.0220, 0.0400), 0.0022, 0.0008), y, f, 0.0).pt(TAG)); for s in [-1.0, 1.0] { a.add(on(nut(0.0062, 0.0046), y, f + s * 0.0145, 0.0020).pt(STEEL_LT)); } stakes(a, POT + 0.0004, 0.1080, 0.0500, 0.0230, PAINT);
    for (y, f) in [(0.1520, 0.056), (0.1520, -0.0130), (0.0880, 0.022)] { a.add(on(nut(0.0074, 0.0052), y, f, 0.0).pt(STEEL_LT)); }
}
/// Charcoal keel carrying grip, trigger, breech pot and the front hand bar.
fn keel(a: &mut Asm) {
    a.add(plate(&rnd(&[(-0.078, 0.066, 0.0), (-0.078, 0.052, 0.0), (-0.040, 0.034, 0.010), (0.150, 0.030, 0.0), (0.172, 0.008, 0.0), (0.200, 0.004, 0.0), (0.200, 0.030, 0.0), (0.184, 0.050, 0.0), (0.150, 0.066, 0.0)], 1), &[], 0.0460, 0.0050).pt(IRON)); a.add(plate(&pts(&[(0.300, 0.004), (0.318, 0.006), (0.326, 0.020), (0.330, 0.055), (0.300, 0.055)]), &[], 0.0400, 0.0050).pt(IRON));
    // hand bar: one ribbed rubber sleeve between two painted collars
    let (y, r) = (HAND_Y + 0.0175, 0.0175); let mut p = vec![]; for i in 0..5 { let c = HAND_F - 0.0340 + 0.0170 * i as f32; p.extend([(r - 0.0026, c - 0.0080, 1), (r, c - 0.0048, 0), (r, c + 0.0048, 0)]); } p.push((r - 0.0026, HAND_F + 0.0425, 0)); a.add(shell(&p, 10).fwd().go(0.0, y, 0.0).pt(RUBBER));
    for f in [0.2030, 0.2970] { a.add(shell(&[(0.0100, -0.0045, 0), (r + 0.0012, -0.0045, 1), (r + 0.0026, -0.0028, 0), (r + 0.0026, 0.0028, 1), (r + 0.0012, 0.0045, 0), (0.0100, 0.0045, 0)], 12).fwd().go(0.0, y, f).pt(PAINT)); }
    for (y, f) in [(0.0480, 0.134), (0.0470, -0.052)] { a.add(nut(0.0085, 0.0062).right().go(0.0228, y, f).both().pt(STEEL_LT)); }
}
/// Carrying hoop, feed hose with clamps, pressure gauge.
fn fittings(a: &mut Asm) {
    let p = |r: f32, f: f32| g(r * CARRY.sin(), BORE + r * CARRY.cos(), f); let (f0, f1) = (HOOPS[0], HOOPS[1]); let r = R0 + 0.006; let m = (f0 + f1) * 0.5;
    for f in [f0, f1] { a.add(around(stud(&pill(0.0260, 0.0240), 0.0150, 0.0026), CARRY, r - 0.0030, f).pt(IRON)); for s in [-1.0f32, 1.0] { a.add(around(nut(0.0068, 0.0050).rz(-s * FRAC_PI_2).at(vec3(s * 0.0110, 0.0, 0.0)), CARRY, r + 0.0050, f).pt(STEEL_LT)); } }
    a.add(pipe(&[p(r, f0), p(r + 0.026, f0 + 0.002), p(r + 0.044, f0 + 0.022), p(r + 0.046, m), p(r + 0.044, f1 - 0.022), p(r + 0.026, f1 - 0.002), p(r, f1)], 3, 0.0064, 8).pt(TUBE)); let mut s = vec![(0.0062, -0.0310, 1)]; for i in 0..3 { let c = -0.0200 + 0.0200 * i as f32; s.extend([(0.0092, c - 0.0088, 1), (0.0108, c - 0.0050, 0), (0.0108, c + 0.0050, 0), (0.0092, c + 0.0088, 0)]); } s.push((0.0062, 0.0310, 0)); a.add(around(shell(&s, 10).fwd(), CARRY, r + 0.0457, m).pt(RUBBER));
    // hose: leaves the pot low on the right, enters the drum behind the muzzle strap
    let c = [g(0.0600, 0.0780, -0.022), g(0.0860, 0.0740, -0.010), g(0.0920, 0.0760, 0.040), g(0.0880, 0.0780, 0.120), g(0.0900, 0.0760, 0.200), g(0.0880, 0.0790, 0.275), g(0.0660, 0.0920, 0.302)]; a.add(pipe(&c, 3, 0.0098, 8).pt(HOSE));
    for (f, x, y) in [(0.030, 0.0918, 0.0757), (0.170, 0.0896, 0.0766), (0.258, 0.0893, 0.0780)] { a.add(shell(&[(0.0095, -0.0062, 0), (0.0122, -0.0055, 0), (0.0122, 0.0055, 0), (0.0095, 0.0062, 0)], 10).fwd().go(x, y, f).pt(ZINC)); a.add(stud(&pill(0.0110, 0.0130), 0.0070, 0.0015).go(x + 0.0020, y + 0.0105, f).pt(STEEL_LT)); }
    // gauge: cream face turned to the shooter
    let (x, y, f) = (0.0300, BORE + POT + 0.0200, -0.018); let back = |m: MeshData| rear(m).rx(-0.30).go(x, y, f); a.add(shell(&[(0.0095, 0.0, 0), (0.0080, 0.0140, 0)], 6).go(x, BORE + POT - 0.002, f - 0.001).pt(TUBE));
    a.add(back(shell(&[(0.0, -0.0100, 0), (0.0160, -0.0100, 1), (0.0195, -0.0070, 0), (0.0205, 0.0060, 1), (0.0192, 0.0078, 0), (0.0172, 0.0078, 0), (0.0165, 0.0030, 0)], 18)).pt(PAINT)); a.add(back(shell(&[(0.0170, 0.0032, 0), (0.0, 0.0034, 0)], 16)).pt(CREAM));
    let mark = |w: f32, l: f32, d: f32, h: f32, t: f32| back(stud(&boxy(w, l), 0.0008, 0.0002).at(vec3(0.0, h, -d)).ry(t)); for i in 0..5 { a.add(mark(0.0024, 0.0048, 0.0124, 0.0036, -1.2 + 0.6 * i as f32).pt(COAL)); } a.add(mark(0.0028, 0.0150, 0.0050, 0.0044, -0.75).pt(CORAL)); a.add(back(nut(0.0030, 0.0030).at(vec3(0.0, 0.0034, 0.0))).pt(STEEL_DK));
}
/// Ring sight on a cast bracket left of the drum, post on the front strap.
fn sights(a: &mut Asm) {
    let (y, f) = (SIGHT, SIGHT_F); a.add(plate(&pts(&[(f - 0.022, 0.166), (f + 0.020, 0.166), (f + 0.011, y - 0.0165), (f - 0.011, y - 0.0165)]), &[], 0.0140, 0.0026).go(SX, 0.0, 0.0).pt(PAINT)); let q = |p: &[(f32, f32, u8)], n: u32, c: Pt| shell(p, n).fwd().go(SX, y, f).pt(c);
    a.add(q(&[(0.0180, -0.0125, 0), (0.0195, -0.0110, 0), (0.0195, 0.0125, 1), (0.0180, 0.0140, 0), (0.0148, 0.0140, 0), (0.0148, -0.0150, 0)], 16, IRON)); a.add(q(&[(0.0146, -0.0155, 1), (0.0160, -0.0170, 0), (0.0196, -0.0170, 1), (0.0212, -0.0155, 0), (0.0212, -0.0120, 0), (0.0190, -0.0105, 0)], 16, PAINT));
    a.add(rod(0.0150, 0.0020, 0.0, 14).fwd().go(SX, y, f - 0.0010).pt(LENS)); a.add(rod(0.0014, 0.0008, 0.0, 6).fwd().go(SX, y, f - 0.0019).pt(CORAL.glow(110)));
    let f = HOOPS[2]; a.add(stud(&boxy(0.0170, 0.0170), 0.0220, 0.0022).go(SX, 0.1700, f).pt(IRON)); a.add(plate(&pts(&[(f - 0.006, 0.188), (f + 0.006, 0.188), (f + 0.002, y + 0.002), (f - 0.002, y + 0.002)]), &[], 0.0050, 0.0010).go(SX, 0.0, 0.0).pt(CREAM));
}
/// Two bent tubes, rubber bellows and a bolted shoulder pad.
fn stock(a: &mut Asm) {
    let c = |s: f32| [g(s * 0.0560, 0.0740, -0.030), g(s * 0.0560, 0.0740, -0.090), g(s * 0.0470, 0.0790, -0.170), g(s * 0.0320, 0.0840, -0.250), g(s * 0.0300, 0.0850, -0.316)];
    for s in [-1.0, 1.0] { a.add(pipe(&c(s), 3, 0.0102, 8).pt(TUBE)); a.add(shell(&[(0.0100, -0.0145, 0), (0.0145, -0.0145, 1), (0.0178, -0.0110, 0), (0.0178, 0.0110, 0)], 6).fwd().go(s * 0.0560, 0.0740, -0.056).pt(PAINT));
        let mut p = vec![(0.0100, -0.0210, 0)]; for i in 0..3 { let b = -0.0136 + 0.0136 * i as f32; p.extend([(0.0122, b - 0.0062, 0), (0.0172, b - 0.0014, 1), (0.0172, b + 0.0014, 0), (0.0122, b + 0.0062, 0)]); } p.push((0.0100, 0.0210, 0)); a.add(shell(&p, 9).fwd().go(s * 0.0305, 0.0848, -0.2866).pt(RUBBER)); }
    a.add(deck(&pts(&[(-0.056, -0.197), (0.056, -0.197), (0.063, -0.190), (0.066, -0.160), (-0.066, -0.160), (-0.063, -0.190)]), &[], 0.0280, 0.0050).go(0.0, 0.0800, 0.0).pt(PAINT)); for s in [-1.0, 1.0] { a.add(nut(0.0088, 0.0062).go(s * 0.0240, 0.0937, -0.178).pt(STEEL_LT)); }
    let y = 0.0860; a.add(slab(&oct(1.0, 0.30).iter().map(|p| vec2(p.x * 0.0450, p.y * 0.0600)).collect::<Vec<_>>(), &[], 0.0140, 0.0035).go(0.0, y, -0.3180).pt(PAINT));
    let st = |f: f32, w: f32, h: f32| (g(0.0, y, f), w, h); a.add(grip(&[st(-0.3310, 0.0460, 0.0620), st(-0.3400, 0.0490, 0.0660), st(-0.3480, 0.0470, 0.0640)], Vec3::Y, 3.6, 20).pt(RUBBER)); for i in 0..4 { a.add(rear(stud(&pill(0.0700, 0.0125), 0.0070, 0.0026)).go(0.0, y - 0.0330 + 0.0220 * i as f32, -0.3620).pt(RUBBER.hue(0x3C424B))); }
}
