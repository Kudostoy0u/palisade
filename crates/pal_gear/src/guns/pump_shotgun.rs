//! Pump shotgun: smooth rounded steel receiver, long plain barrel with a bead, magazine tube under it, wooden fore-end with checkered panels on two action bars,
//! walnut stock with a pistol-grip curve and a rubber pad, loading port open below.
//! Real size (published): 1029 mm overall with the 508 mm barrel. Our own: the number S 31074. Everything else visible follows photos.
//! Guesses, no source found: all widths (receiver 34 mm, fore-end 46, stock 41) and the 70 mm travel of the fore-end. Side outlines are in (forward, y, corner radius), metres from the palm round the wrist of the stock.
use super::*;

const BORE: f32 = 0.0340; const MUZZLE: f32 = 0.7215; const TUBE: f32 = 0.0035; const BEAD: f32 = 0.7008;
/// Receiver: half width, front face, underside, height of the ridge low on the flanks.
const HW: f32 = 0.0170; const FRONT: f32 = 0.2260; const UNDER: f32 = -0.0119; const RIDGE: f32 = 0.0036;
/// Ejection port: rear, front, bottom, top; its ends are half round. The loading port below runs forward to `GATE`.
const PORT: (f32, f32, f32, f32) = (0.1383, 0.2108, 0.0229, 0.0441); const GATE: f32 = 0.2075;
/// Fore-end: rear, front.
const FORE: (f32, f32) = (0.3185, 0.5080);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, -0.0200, 0.4060), eject: g(0.0150, 0.0330, 0.1745), mag: g(0.0, -0.0050, 0.1710), sight: g(0.0, 0.0490, 0.1100) };

// finishes of docs/ART_BIBLE.md 7: dark steel, bare steel, walnut, rubber, shell hull, brass; then what is no finish: dark of openings, small signs
const BLUED: Pt = pt(Mat::MetalPainted, 0x42464B, 0.22); const BARE: Pt = pt(Mat::MetalPainted, 0x7C7F82, 0.2); const WALNUT: Pt = pt(Mat::WoodPainted, 0x70452B, 0.12); const RUBBER: Pt = pt(Mat::Rubber, 0x282A2C, 0.10); const HULL: Pt = pt(Mat::GunPolymer, 0x9A2A24, 0.10); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.2);
const HOLE: Pt = pt(Mat::GunPolymer, 0x0C0D0F, 0.0); const MARK: Pt = pt(Mat::Flat, 0x8B8D8C, 0.0); const RED: Pt = pt(Mat::Flat, 0xA8372B, 0.0);

type Out = &'static [(f32, f32, f32)];
/// Butt pad seen from the side, by height from heel (0) to toe (1): the joint with the wood, the rear face.
const JOINT: [(f32, f32); 6] = [(0.0, -0.2690), (0.19, -0.2738), (0.36, -0.2760), (0.54, -0.2765), (0.83, -0.2742), (1.0, -0.2700)]; const REAR: [(f32, f32); 7] = [(0.0, -0.2945), (0.10, -0.2988), (0.25, -0.3020), (0.48, -0.3051), (0.75, -0.3074), (0.90, -0.3078), (1.0, -0.3068)];
const BOW: Out = &[(0.0360, -0.0080, 0.0), (0.0398, -0.0147, 0.0040), (0.0420, -0.0215, 0.0100), (0.0458, -0.0300, 0.0100), (0.0541, -0.0355, 0.0100), (0.0650, -0.0372, 0.0150), (0.0800, -0.0342, 0.0150), (0.0960, -0.0275, 0.0150), (0.1080, -0.0182, 0.0150), (0.1200, -0.0138, 0.0150), (0.1373, -0.0121, 0.0), (0.1373, -0.0060, 0.0), (0.0400, -0.0040, 0.0)];
const BOW_HOLE: Out = &[(0.0610, -0.0120, 0.0030), (0.0520, -0.0150, 0.0080), (0.0474, -0.0220, 0.0080), (0.0490, -0.0286, 0.0070), (0.0560, -0.0327, 0.0080), (0.0650, -0.0338, 0.0150), (0.0799, -0.0308, 0.0120), (0.0885, -0.0262, 0.0070), (0.0918, -0.0205, 0.0060), (0.0900, -0.0135, 0.0050), (0.0850, -0.0120, 0.0)];
const TRIGGER: Out = &[(0.0560, -0.0080, 0.0), (0.0672, -0.0080, 0.0), (0.0640, -0.0125, 0.0060), (0.0594, -0.0170, 0.0080), (0.0572, -0.0220, 0.0080), (0.0580, -0.0270, 0.0080), (0.0612, -0.0322, 0.0010), (0.0586, -0.0320, 0.0010), (0.0540, -0.0268, 0.0080), (0.0520, -0.0200, 0.0080), (0.0535, -0.0140, 0.0060)];

pub fn build() -> Built { finish(asm()) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// The gun sorted by what moves, all in gun space at rest. The shell waits out of sight above the lifter.
pub fn groups() -> [(&'static str, Asm); 5] {
    let (mut a, mut p, mut b, mut s, mut t) = (Asm::default(), Asm::default(), Asm::default(), Asm::default(), Asm::default());
    barrel(&mut a); receiver(&mut a); guard(&mut a); marks(&mut a); stock(&mut a); fore_end(&mut p); bolt(&mut b); shell(&mut s); t.add(plate(&rnd(TRIGGER, 3), &[], 0.0080, 0.0018).pt(BLUED));
    [("body", a), ("pump", p), ("bolt", b), ("shell", s), ("trigger", t)]
}
pub const PUMP_TRAVEL: f32 = 0.070;
pub const PARTS: &[Part] = &[
    Part { name: "pump", motion: Motion::Slide, moves: Moves::Both, pivot: g(0.0, TUBE, 0.4100), axis: Vec3::Z, travel: PUMP_TRAVEL, hand: Some(S.left_hand) },
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: S.eject, axis: Vec3::Z, travel: PUMP_TRAVEL, hand: None },
    Part { name: "shell", motion: Motion::Leave, moves: Moves::Reload, pivot: g(0.0, SHELL, 0.1700), axis: Vec3::NEG_Y, travel: 0.045, hand: Some(g(-0.0102, SHELL, 0.1700)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, -0.0040, 0.0630), axis: Vec3::NEG_X, travel: 0.16, hand: None },
];
/// Height at which the shell waits.
const SHELL: f32 = 0.0127;

/// Middle and far versions: everything round built anew with fewer sides (the simplifier twists tubes), the rest simplified.
pub fn lods() -> Vec<(MeshData, f32)> {
    let mut l = part_lods(&build().0); if l.len() < 3 { return l }
    let m = { let mut a = Asm::default(); receiver(&mut a); guard(&mut a); stock(&mut a); fore_end(&mut a); bolt(&mut a); a.add(plate(&rnd(TRIGGER, 2), &[], 0.0080, 0.0).pt(BLUED)); finish(a).0 };
    for (i, n, min, err) in [(1usize, 12u32, 0.0140f32, 0.00072f32), (2, 8, 0.0400, 0.0015)] { let mut r = Asm::default(); rounds(&mut r, n); l[i].0 = reduce(&m, min, err).with(finish(r).0); } l
}
/// Barrel with its bead, magazine tube, clamp and cap with `n` sides.
fn rounds(a: &mut Asm, n: u32) {
    let pipe = |p: &[(f32, f32)], y: f32| skin(&p.iter().map(|(r, f)| ring(g(0.0, y, *f), Vec3::X * *r, Vec3::Y * *r, 2.0, n)).collect::<Vec<_>>(), 62.0);
    a.add(pipe(&[(0.0122, 0.2100), (0.0110, 0.5000), (0.0105, 0.6600), (0.0105, MUZZLE)], BORE).pt(BLUED)); a.add(rod(0.0088, 0.0004, 0.0, n).fwd().go(0.0, BORE, MUZZLE).pt(HOLE)); a.add(block(0.0056, 0.0066, 0.0056, 0.0).go(0.0, BORE + 0.0130, BEAD).pt(BARE));
    a.add(pipe(&[(0.0138, 0.2180), (0.0138, 0.5120)], TUBE).pt(BLUED)); a.add(pipe(&[(0.0152, 0.5118), (0.0152, 0.5190), (0.0085, 0.5250)], TUBE).pt(BLUED)); a.add(block(0.0140, 0.0200, 0.0060, 0.0).go(0.0, 0.0210, 0.5090).pt(BLUED));
}
/// Outline with every corner cut twice: an even curve.
fn soft(o: &[(f32, f32, f32)]) -> Vec<Vec2> { let mut p: Vec<Vec2> = o.iter().map(|q| vec2(q.0, q.1)).collect(); for _ in 0..2 { p = (0..p.len()).flat_map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); [a.lerp(b, 0.25), a.lerp(b, 0.75)] }).collect(); } p }
fn along(o: &[Vec2], f0: f32, f1: f32, bevel: f32) -> MeshData { slab(o, &[], f1 - f0, bevel).at(vec3(0.0, 0.0, -(f0 + f1) * 0.5)) }
fn poly(p: &[(f32, f32)], x: f32) -> f32 { for w in p.windows(2) { if x <= w[1].0 { return lerp(w[0].1, w[1].1, saturate((x - w[0].0) / (w[1].0 - w[0].0))) } } p[p.len() - 1].1 }

/// Flat strip on a side face at `x` (its sign picks the side) from one (forward, y) point to another.
fn strip(x: f32, a: (f32, f32), b: (f32, f32), w: f32) -> MeshData {
    let (p, q) = (g(x, a.1, a.0), g(x, b.1, b.0)); let n = Vec3::X * x.signum(); let s = (q - p).normalize_or_zero().cross(n) * w * 0.5; let mut m = MeshData::new();
    for c in [p - s, p + s, q + s, q - s] { m.verts.push(Vertex::new(c, n, vec2(-c.z, c.y))) } let u = (m.verts[1].p() - m.verts[0].p()).cross(m.verts[2].p() - m.verts[0].p()).dot(n) > 0.0; m.idx.extend(if u { [0u32, 1, 2, 0, 2, 3] } else { [0, 2, 1, 0, 3, 2] }); m
}
/// Our own number on the left flank.
fn marks(a: &mut Asm) {
    // strokes per character in a cell 0.6 wide, 1 high: S 3 1 0 7 4
    const N: [&[(f32, f32, f32, f32)]; 6] = [&[(0.6, 1.0, 0.0, 1.0), (0.0, 1.0, 0.0, 0.5), (0.0, 0.5, 0.6, 0.5), (0.6, 0.5, 0.6, 0.0), (0.6, 0.0, 0.0, 0.0)], &[(0.0, 1.0, 0.6, 1.0), (0.6, 1.0, 0.6, 0.0), (0.6, 0.0, 0.0, 0.0), (0.15, 0.5, 0.6, 0.5)], &[(0.3, 0.0, 0.3, 1.0), (0.3, 1.0, 0.1, 0.8)], &[(0.0, 0.0, 0.0, 1.0), (0.0, 1.0, 0.6, 1.0), (0.6, 1.0, 0.6, 0.0), (0.6, 0.0, 0.0, 0.0)], &[(0.0, 1.0, 0.6, 1.0), (0.6, 1.0, 0.2, 0.0)], &[(0.45, 0.0, 0.45, 1.0), (0.45, 1.0, 0.0, 0.35), (0.0, 0.35, 0.6, 0.35)]];
    let h = 0.0048; for (i, c) in N.iter().enumerate() { let f = 0.2060 - i as f32 * h * 0.95 - if i > 0 { 0.0028 } else { 0.0 }; for q in c.iter() { a.add(strip(-HW - 0.00012, (f - q.0 * h, 0.0085 + q.1 * h), (f - q.2 * h, 0.0085 + q.3 * h), 0.0006).pt(MARK)); } }
}
/// Cross-section of the butt between two heights, bent to follow `at` (forward position by height from heel 0 to toe 1).
fn bent(top: f32, foot: f32, w: f32, at: &[(f32, f32)], shift: f32, k: f32) -> Vec<Vec3> { ring(Vec3::ZERO, Vec3::X * w, Vec3::Y, 2.5, 36).into_iter().map(|p| { let y = lerp(foot, top, p.y * 0.5 + 0.5); let c = (top + foot) * 0.5; g(p.x * k, c + (y - c) * lerp(1.0, k, 0.35), poly(at, 0.5 - p.y * 0.5) + shift) }).collect() }
/// 12-gauge shell: brass head with its rim, red hull, crimped mouth forward.
fn shell(a: &mut Asm) { a.add(turn(&[(0.0, 0.0), (0.0112, 0.0), (0.0112, 0.0018), (0.0103, 0.0020), (0.0103, 0.0125), (0.0, 0.0125)], 0.0, 12).fwd().go(0.0, SHELL, 0.1390).pt(BRASS)); a.add(turn(&[(0.0, 0.0), (0.0101, 0.0), (0.0101, 0.0490), (0.0082, 0.0515), (0.0, 0.0500)], 0.0, 12).fwd().go(0.0, SHELL, 0.1514).pt(HULL)); }

fn barrel(a: &mut Asm) {
    let f0 = 0.2100; let q = |r: f32, f: f32| (r, f - f0);
    a.add(turn(&[(0.0, 0.0), q(0.0122, f0), q(0.0119, 0.3000), q(0.0110, 0.5000), q(0.0105, 0.6600), q(0.0105, MUZZLE), q(0.0088, MUZZLE), q(0.0088, MUZZLE - 0.0450), (0.0, MUZZLE - 0.0450 - f0)], 0.0005, 22).fwd().go(0.0, BORE, f0).pt(BLUED));
    a.add(rod(0.0087, 0.0006, 0.0, 16).fwd().go(0.0, BORE, MUZZLE - 0.0446).pt(HOLE)); a.add(rod(0.0100, 0.0006, 0.0, 16).fwd().go(0.0, BORE, f0 - 0.0004).pt(HOLE));
    // bead, 6 mm across
    a.add(turn(&[(0.0018, 0.0), (0.0018, 0.0012), (0.0026, 0.0018), (0.0030, 0.0034), (0.0026, 0.0050), (0.0014, 0.0062), (0.0, 0.0065)], 0.0, 12).go(0.0, BORE + 0.0096, BEAD).pt(BARE));
    // magazine tube, the barrel's ring round it, and the cap
    a.add(rod(0.0138, 0.2950, 0.0008, 20).fwd().go(0.0, TUBE, 0.2180).pt(BLUED));
    a.add(along(&rnd(&[(-0.0148, 0.0035, 0.0), (-0.0105, -0.0070, 0.0040), (0.0, -0.0113, 0.0060), (0.0105, -0.0070, 0.0040), (0.0148, 0.0035, 0.0), (0.0105, 0.0140, 0.0040), (0.0070, 0.0240, 0.0), (0.0070, 0.0320, 0.0), (-0.0070, 0.0320, 0.0), (-0.0070, 0.0240, 0.0), (-0.0105, 0.0140, 0.0040)], 3), 0.5060, 0.5120, 0.0008).pt(BLUED));
    a.add(turn(&[(0.0, 0.0), (0.0152, 0.0), (0.0152, 0.0070), (0.0132, 0.0110), (0.0085, 0.0130), (0.0, 0.0133)], 0.0010, 22).fwd().go(0.0, TUBE, 0.5118).pt(BLUED));
}

// ---------- receiver ----------
/// Height of the receiver's top along its length: straight, then rounding down into the stock.
fn top(f: f32) -> f32 { poly(&[(0.0333, 0.0340), (0.0400, 0.0363), (0.0470, 0.0385), (0.0540, 0.0405), (0.0620, 0.0424), (0.0717, 0.0441), (0.0861, 0.0455), (0.1004, 0.0462), (0.1148, 0.0464)], f) }
/// Flank and roof, `u` = 0 just above the ridge to 1 on the centre line; `inset` metres inside the surface.
fn flank(u: f32, t: f32, inset: f32) -> Vec2 { const U0: f32 = 0.35; let c = t - 0.0155; let y0 = RIDGE + 0.0022; if u < U0 { return vec2(HW - inset, lerp(y0, c, u / U0)) } let (s, k) = ((u - U0) / (1.0 - U0) * std::f32::consts::FRAC_PI_2).sin_cos(); let e = 2.0 / 2.25; vec2((HW - inset) * k.max(0.0).powf(e), c + (t - c - inset) * s.powf(e)) }
fn flank_at(y: f32, t: f32) -> f32 { let (mut a, mut b) = (0.0f32, 1.0f32); for _ in 0..24 { let m = (a + b) * 0.5; if flank(m, t, 0.0).y < y { a = m } else { b = m } } (a + b) * 0.5 }
fn receiver(a: &mut Asm) {
    let r = (PORT.3 - PORT.2) * 0.5; let mid = (PORT.2 + PORT.3) * 0.5; let um = flank_at(mid, top(PORT.0)); let e = 1e-5;
    let mut cols: Vec<f32> = vec![0.0333, 0.0400, 0.0470, 0.0540, 0.0620, 0.0717, 0.0861, 0.1004, 0.1180, GATE]; for i in 0..=6 { let d = r * (1.0 - (i as f32 / 6.0 * std::f32::consts::FRAC_PI_2).cos()); cols.push(PORT.0 + d); cols.push(PORT.1 - d) } cols.extend([0.2180, FRONT - 0.0008, FRONT]); cols.sort_by(f32::total_cmp);
    // profile of one column from the middle of the underside to the middle of the roof; rows 7 and 11 follow the rim of the port
    let col = |f: f32, open: bool| -> Vec<Vec3> { let t = top(f); let d = (f - PORT.0).min(PORT.1 - f); let (ul, uh) = if !open { (0.30, 0.80) } else if d >= 0.0 { let k = if d < r { (r * r - (r - d) * (r - d)).max(0.0).sqrt() } else { r }; (flank_at(mid - k, t), flank_at(mid + k, t)) } else { let k = saturate(-d / 0.0150); (lerp(um, 0.30, k), lerp(um, 0.80, k)) };
        let mut p: Vec<Vec2> = [(0.0, UNDER), (0.0122, UNDER), (0.0140, UNDER + 0.0016), (0.0149, -0.0085), (0.0153, -0.0052), (0.0167, RIDGE), (0.0170, RIDGE + 0.0022)].map(|q| vec2(q.0, q.1)).to_vec();
        for i in 0..=4 { p.push(flank(lerp(ul, uh, i as f32 / 4.0), t, 0.0)) } for i in 1..=4 { p.push(flank(lerp(uh, 1.0, i as f32 / 4.0), t, 0.0)) }
        let c = vec2(0.0, 0.0175); if f >= FRONT { for q in &mut p { *q = c + (*q - c) * 0.955 } }
        // the rear edge leans with the wood
        let lean = 1.0 - smoothstep(0.0333, 0.0800, f); p.iter().map(|q| g(q.x, q.y, f + lean * poly(&[(-0.0060, 0.0066), (0.0082, 0.0044), (0.0240, 0.0010), (0.0340, 0.0)], q.y))).collect() };
    let grid: Vec<Vec<Vec3>> = cols.iter().map(|f| col(*f, true)).collect(); let shut: Vec<Vec<Vec3>> = cols.iter().map(|f| col(*f, false)).collect(); let mut skin = MeshData::new(); let mut m = MeshData::new();
    let quad = |m: &mut MeshData, q: [Vec3; 4], out: Vec3| { let n = (q[1] - q[0]).cross(q[2] - q[0]) + (q[2] - q[0]).cross(q[3] - q[0]); let o = m.verts.len() as u32; for p in q { m.verts.push(Vertex::new(p, n.normalize_or(Vec3::Y), vec2(-p.z, p.y))) } if n.dot(out) > 0.0 { m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } else { m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } };
    let fx = |p: Vec3| vec3(-p.x, p.y, p.z);
    for i in 0..grid.len() - 1 { let (f0, f1) = (cols[i], cols[i + 1]); let port = f0 > PORT.0 - e && f1 < PORT.1 + e; let gate = f1 < GATE + e; let (p, n) = (&grid[i], &grid[i + 1]);
        for j in 0..p.len() - 1 { if gate && j < 4 { continue } let q = [p[j], n[j], n[j + 1], p[j + 1]]; let c = (q[0] + q[2]) * 0.5; let out = c - vec3(0.0, 0.0175, c.z); if !(port && (7..11).contains(&j)) { quad(&mut skin, q, out) } let (p, n) = (&shut[i], &shut[i + 1]); quad(&mut skin, [p[j], n[j], n[j + 1], p[j + 1]].map(fx), fx(out)); }
        // thickness of the wall at both openings
        let inw = |p: Vec3, s: f32| vec3(p.x - 0.0034 * s, p.y, p.z);
        if port { for (j, s) in [(7usize, 1.0f32), (11, -1.0)] { quad(&mut m, [p[j], n[j], inw(n[j], 1.0), inw(p[j], 1.0)], vec3(0.0, s, if f0 < 0.15 { -0.3 } else if f1 > 0.20 { 0.3 } else { 0.0 })) } }
        if gate { for s in [1.0f32, -1.0] { let k = |p: Vec3| if s < 0.0 { fx(p) } else { p }; quad(&mut m, [k(p[4]), k(n[4]), inw(k(n[4]), s), inw(k(p[4]), s)], Vec3::NEG_Y) } } }
    // front face, and the edge of the loading port's front end
    let l = &shut[shut.len() - 1]; let l2 = &grid[grid.len() - 1]; let rim: Vec<Vec3> = l2.iter().copied().chain(l.iter().rev().skip(1).map(|p| fx(*p))).collect(); let c = g(0.0, 0.0175, FRONT); for w in rim.windows(2) { quad(&mut m, [c, w[0], w[1], c], Vec3::NEG_Z) }
    if let Some(i) = cols.iter().position(|f| (*f - GATE).abs() < e) { for j in 0..4 { let (p, q) = (grid[i][j], grid[i][j + 1]); let up = |p: Vec3| p + vec3(-p.x * 0.2, 0.0030, 0.0); quad(&mut m, [p, q, up(q), up(p)], Vec3::Z); quad(&mut m, [p, q, up(q), up(p)].map(fx), Vec3::Z) } }
    for m in [&mut skin, &mut m] { let keep: Vec<u32> = m.idx.chunks(3).filter(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); (b - a).cross(c - a).length_squared() > 1e-16 }).flatten().copied().collect(); m.idx = keep; }
    // the flank is a known curve: take its normals from there, so that the narrow facets round the port cannot dent the shine
    let gap = |p: Vec3| { let (x, y, f) = (p.x.abs() / HW, p.y, -p.z); let (a, b) = (top(f - 0.004), top(f + 0.004)); let t = (a + b) * 0.5; let c = t - 0.0155; x.powf(2.25) + ((y - c) / 0.0155).max(0.0).powf(2.25) }; let h = 2e-4; let d = |p: Vec3, v: Vec3| gap(p + v * h) - gap(p - v * h);
    let mut skin = skin.compact().smooth_normals(36.0); for v in &mut skin.verts { let p = v.p(); if p.y > RIDGE + 0.0050 && -p.z < FRONT - 0.0004 { v.set_n(vec3(d(p, Vec3::X), d(p, Vec3::Y), d(p, Vec3::Z)).normalize_or(Vec3::Y)); } }
    a.add(skin.pt(BLUED)); a.add(m.compact().smooth_normals(36.0).pt(BLUED));
    // dark lining behind the port: far wall and roof
    let t = top(PORT.0); let mut o: Vec<Vec2> = (0..=8).map(|i| { let p = flank(i as f32 / 8.0, t, 0.0030); vec2(-p.x, p.y) }).collect(); o.extend((0..=8).rev().map(|i| { let p = flank(i as f32 / 8.0, t, 0.0042); vec2(-p.x, p.y) })); a.add(along(&o, 0.0950, 0.2230, 0.0).pt(HOLE));
    // dark wall in front of the bolt; shell lifter: a trough that lies recessed in the loading port, forked at its front end; dark above it
    a.add(rod(0.0130, 0.0006, 0.0, 14).fwd().go(0.0, 0.0310, 0.2094).pt(HOLE));
    let arc = |r: f32| (0..=6).map(move |i| { let t = (40.0 + 100.0 * i as f32 / 6.0).to_radians(); vec2(r * t.cos(), -0.0130 + r * t.sin()) }); a.add(along(&arc(0.0130).chain(arc(0.0117).rev()).collect::<Vec<_>>(), 0.1330, 0.1930, 0.0).pt(BLUED));
    for x in [-0.0070, 0.0070] { a.add(block(0.0046, 0.0013, 0.0120, 0.0004).go(x, -0.0026, 0.1985).pt(BLUED)); } a.add(block(0.0270, 0.0010, 0.0900, 0.0).go(0.0, 0.0010, 0.1740).pt(HOLE));
}
fn guard(a: &mut Asm) {
    a.add(plate(&soft(BOW), &[soft(BOW_HOLE)], 0.0132, 0.0011).pt(BLUED)); a.add(plate(&rnd(&[(0.0395, 0.0, 0.0), (0.0385, -0.0130, 0.0020), (0.1300, -0.0130, 0.0020), (0.1373, -0.0085, 0.0010), (0.1373, 0.0, 0.0)], 2), &[], 0.0232, 0.0014).pt(BLUED));
    a.add(rod(0.0042, 0.0180, 0.0008, 12).right().go(-0.0090, -0.0140, 0.0450).pt(BLUED)); a.add(rod(0.0047, 0.0007, 0.0, 12).right().go(-0.0076, -0.0140, 0.0450).pt(RED));
    // two cross pins through the receiver, latch that frees the bolt in front of the guard on the left
    for f in [0.0509, 0.1011] { a.add(rod(0.0030, 0.0346, 0.0, 10).right().go(-0.0173, 0.0086, f).pt(HOLE)); a.add(rod(0.0023, 0.0350, 0.0, 10).right().go(-0.0175, 0.0086, f).pt(BLUED)); }
    a.add(plate(&rnd(&[(0.1060, -0.0125, 0.0010), (0.1200, -0.0125, 0.0015), (0.1090, -0.0176, 0.0020)], 2), &[], 0.0030, 0.0006).go(-0.0078, 0.0, 0.0).pt(BLUED));
}
fn stock(a: &mut Asm) {
    // slices from butt to receiver: top point, bottom point (forward, y), half width, roundness
    let st: [(f32, f32, f32, f32, f32, f32); 22] = [(-0.2640, -0.0078, -0.2680, -0.1217, 0.0204, 2.5), (-0.2300, -0.0046, -0.2302, -0.1080, 0.0205, 2.4), (-0.1722, 0.0009, -0.1727, -0.0850, 0.0202, 2.3), (-0.1300, 0.0049, -0.1270, -0.0660, 0.0196, 2.2), (-0.1005, 0.0077, -0.1009, -0.0548, 0.0188, 2.2),
        (-0.0800, 0.0099, -0.0850, -0.0508, 0.0178, 2.2), (-0.0690, 0.0107, -0.0700, -0.0526, 0.0170, 2.3), (-0.0600, 0.0103, -0.0579, -0.0566, 0.0165, 2.4), (-0.0520, 0.0084, -0.0470, -0.0608, 0.0162, 2.3), (-0.0465, 0.0077, -0.0420, -0.0621, 0.0161, 2.2), (-0.0440, 0.0075, -0.0381, -0.0615, 0.0161, 2.2), (-0.0422, 0.0075, -0.0359, -0.0574, 0.0161, 2.3), (-0.0400, 0.0076, -0.0333, -0.0514, 0.0161, 2.4),
        (-0.0340, 0.0083, -0.0262, -0.0402, 0.0161, 2.3), (-0.0270, 0.0097, -0.0176, -0.0302, 0.0161, 2.3), (-0.0190, 0.0126, -0.0089, -0.0231, 0.0162, 2.3), (-0.0080, 0.0181, 0.0026, -0.0174, 0.0164, 2.4), (0.0050, 0.0240, 0.0140, -0.0146, 0.0167, 2.6), (0.0200, 0.0298, 0.0270, -0.0133, 0.0170, 2.8), (0.0322, 0.0336, 0.0379, -0.0094, 0.0170, 3.0), (0.0324, 0.0328, 0.0381, -0.0086, 0.0160, 3.0), (0.0400, 0.0325, 0.0460, -0.0040, 0.0150, 3.0)];
    let mut r = vec![bent(-0.0080, -0.1228, 0.0202, &JOINT, 0.0, 1.0)]; r.extend(st.iter().map(|s| ring(g(0.0, (s.1 + s.3) * 0.5, (s.0 + s.2) * 0.5), Vec3::X * s.4, g(0.0, (s.1 - s.3) * 0.5, (s.0 - s.2) * 0.5), s.5, 36))); a.add(skin(&r, 48.0).pt(WALNUT));
    // rubber pad: same section, a fine groove at the joint, rounded rear edge
    a.add(skin(&[bent(-0.0086, -0.1355, 0.0202, &REAR, 0.0000, 0.86), bent(-0.0084, -0.1355, 0.0202, &REAR, 0.0014, 0.95), bent(-0.0083, -0.1350, 0.0202, &REAR, 0.0050, 1.0), bent(-0.0081, -0.1231, 0.0202, &JOINT, -0.0010, 1.0), bent(-0.0081, -0.1231, 0.0202, &JOINT, -0.0004, 0.97), bent(-0.0081, -0.1231, 0.0202, &JOINT, 0.0010, 0.90)], 48.0).pt(RUBBER));
}
/// Smooth wood; its two checkered panels are painted (bake/pump_shotgun.rs).
fn fore_end(a: &mut Asm) {
    // half outline of the wood, bottom to top; `d` insets it
    let half = [(0.0, -0.0200), (0.0085, -0.0190), (0.0158, -0.0150), (0.0181, -0.0120), (0.0191, -0.0108), (0.0208, -0.0085), (0.0228, 0.0), (0.0232, 0.0090), (0.0229, 0.0180), (0.0227, 0.0195), (0.0225, 0.0207), (0.0220, 0.0255), (0.0195, 0.0310), (0.0150, 0.0326)]; let c = vec2(0.0, 0.0065);
    let slice = |f: f32, d: f32| -> Vec<Vec3> { let one = |p: (f32, f32), s: f32| { let q = vec2(p.0, p.1); let k = (q - c).normalize_or_zero(); let q = q - k * d; g(q.x * s, q.y, f) }; half.iter().map(|p| one(*p, 1.0)).chain(half.iter().skip(1).rev().map(|p| one(*p, -1.0))).collect() };
    let mut s = vec![slice(FORE.0, 0.0050), slice(FORE.0 + 0.0008, 0.0022), slice(FORE.0 + 0.0040, 0.0)];
    s.extend([slice(0.4900, 0.0), slice(0.5000, 0.0010), slice(0.5055, 0.0036), slice(FORE.1, 0.0075)]); a.add(skin(&s, 32.0).pt(WALNUT));
    a.add(plate(&rrect(0.2650, 0.0196, 0.1160, 0.0078, 0.0010, 1), &[], 0.0028, 0.0006).go(0.0127, 0.0, 0.0).both().pt(BLUED));
}
/// Bolt: dark steel 3.6 mm below the wall, 3 mm short of the port's front edge; extractor claw in its slot, a lengthwise groove, one narrow strip worn bare.
/// Its rear end is cut down so that it clears the falling roof when it runs back.
fn bolt(a: &mut Asm) {
    let f1 = PORT.1 - 0.0028; let r = |f: f32, d: f32, k: f32| ring(g(0.0, 0.0336 - d, f), Vec3::X * 0.0134 * k, Vec3::Y * 0.0108 * k, 2.4, 20); a.add(skin(&[r(PORT.0 - 0.0010, 0.0028, 0.82), r(PORT.0 + 0.0080, 0.0010, 0.93), r(PORT.0 + 0.0170, 0.0, 1.0), r(f1 - 0.0008, 0.0, 1.0), r(f1, 0.0, 0.95)], 40.0).pt(BLUED));
    a.add(block(0.0260, 0.0056, f1 - PORT.0 + 0.0010, 0.0008).go(0.0, 0.0198, (PORT.0 - 0.0010 + f1) * 0.5).pt(BLUED));
    a.add(strip(0.01350, (0.1480, 0.0292), (0.1830, 0.0292), 0.0012).pt(HOLE)); a.add(strip(0.01352, (0.1480, 0.0352), (0.1840, 0.0352), 0.0026).pt(BARE));
    a.add(strip(0.01350, (0.1870, 0.0340), (f1, 0.0340), 0.0074).pt(HOLE)); a.add(plate(&rnd(&[(0.1880, 0.0314, 0.0010), (f1, 0.0314, 0.0), (f1, 0.0366, 0.0), (0.1880, 0.0366, 0.0010)], 1), &[], 0.0020, 0.0004).go(0.0135, 0.0, 0.0).pt(BLUED));
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Shortest distance from a point to a mesh, metres.
    fn gap(m: &MeshData, p: Vec3) -> f32 { m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let mut d = f32::MAX; for i in 0..=16 { for j in 0..=16 - i { d = d.min((a + (b - a) * (i as f32 / 16.0) + (c - a) * (j as f32 / 16.0)).distance(p)) } } d }).fold(f32::MAX, f32::min) }
    fn part(n: &str) -> MeshData { groups().into_iter().find(|p| p.0 == n).map(|p| p.1 .0).unwrap_or_default() }
    #[test]
    fn pump_shotgun_points() {
        for (n, m, p) in [("left hand", "pump", S.left_hand), ("sight", "body", S.sight), ("eject", "bolt", S.eject), ("mag", "body", S.mag)] { let d = gap(&part(m), p) * 1000.0; println!("{n} {d:.1} mm"); assert!(d <= 5.0, "{n} {d} mm") }
        for p in PARTS { if let Some(h) = p.hand { let d = gap(&part(p.name), h) * 1000.0; println!("hand on {} {d:.1} mm", p.name); assert!(d <= 2.0, "hand on {} {d} mm", p.name) } } assert!(groups().iter().skip(1).map(|g| g.0).eq(PARTS.iter().map(|p| p.name)));
        let body = part("body"); let ring: Vec<Vec3> = body.verts.iter().map(|v| v.p()).filter(|p| (p.z - S.muzzle.z).abs() < 0.0008).collect(); let c = ring.iter().copied().sum::<Vec3>() / ring.len().max(1) as f32; assert!(ring.len() > 8 && (c - S.muzzle).truncate().length() < 0.0008, "muzzle {c}");
    }
    #[test]
    fn pump_shotgun_travel() {
        let (pump, bolt, shell, trig) = (part("pump"), part("bolt"), part("shell"), part("trigger"));
        // all the way: the bars stay inside the receiver, the wood stays in front of it, the bolt clears the port and stays below the roof
        for v in &pump.verts { let p = v.p(); if p.z.abs() < FORE.0 - 0.001 { assert!(p.x.abs() < HW - 0.0020 && p.y > UNDER && p.y < 0.0300, "bar outside at {p}") } } let (lo, hi) = pump.bounds(); assert!(-hi.z < FRONT && -hi.z - PUMP_TRAVEL > 0.0400 && FORE.0 - PUMP_TRAVEL > FRONT, "pump {lo} {hi}");
        let (lo, hi) = bolt.bounds(); assert!(-hi.z <= PORT.0 + 0.0010 && (0.0020..0.0032).contains(&(PORT.1 + lo.z)), "bolt closes the port up to a dark gap"); assert!(-lo.z - PUMP_TRAVEL < PORT.0 + 0.0010, "bolt clears the port");
        for v in &bolt.verts { let p = v.p(); for k in 0..=10 { let f = -p.z - PUMP_TRAVEL * k as f32 / 10.0; let t = top(f); assert!(p.y < t - 0.0008 && p.x.abs() <= flank(flank_at(p.y, t), t, 0.0004).x.max(0.0) + 0.0002, "bolt outside at {p}, {k}") } }
        // the shell waits out of sight and is clear of the gun at the end
        let (lo, hi) = shell.bounds(); assert!(lo.y > 0.0010 && hi.y - PARTS[2].travel < -0.0180, "shell {lo} {hi}");
        let t = PARTS[3]; let q = Quat::from_axis_angle(t.axis, t.travel); let tip = trig.verts.iter().map(|v| v.p()).fold(Vec3::Y, |a, b| if b.y < a.y { b } else { a }); let to = t.pivot + q * (tip - t.pivot); println!("trigger tip {:.1} mm back", (to.z - tip.z) * 1000.0); assert!(to.z > tip.z + 0.003 && -to.z > 0.0500);
        let l = lods(); println!("lods {:?}", l.iter().map(|l| l.0.tris()).collect::<Vec<_>>()); assert!((8_000..=15_000).contains(&l[0].0.tris()) && (1500..=3500).contains(&l[1].0.tris()) && (800..=1300).contains(&l[2].0.tris())); let (a, b) = (l[0].0.bounds(), l[2].0.bounds()); assert!(a.0.distance(b.0) < 0.012 && a.1.distance(b.1) < 0.012, "far version keeps the size");
    }
}
