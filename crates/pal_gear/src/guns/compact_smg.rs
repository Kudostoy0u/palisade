//! Compact personal-defence weapon: one rounded polymer block with a thumbhole grip, a second finger hole in front of it, a flat translucent
//! magazine lying along the top, a stub of a barrel and a small reflex sight in a tower at the front. Rounds lie across the gun in the magazine.
//! Real size: 505 mm overall, 55 mm wide, 264 mm barrel (most of it inside). Side outlines are in (forward, y, corner radius), metres from the palm.
use super::bullpup_rifle::poly;
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

const BORE: f32 = 0.0423; const MUZZLE: f32 = 0.2092; const SIGHT: f32 = 0.1299;
/// Magazine: rear end, front end, bottom, top (forward, forward, y, y), width.
const MAG: (f32, f32, f32, f32, f32) = (-0.1387, 0.1211, 0.0589, 0.0793, 0.0500);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(-0.0150, -0.0316, 0.0876), eject: g(0.0, -0.0428, -0.1265), mag: g(0.0, (MAG.2 + MAG.3) * 0.5, (MAG.0 + MAG.1) * 0.5), sight: g(0.0, SIGHT, 0.0496) };

// docs/ART_BIBLE.md 7: finish 4 black polymer, 1 dark steel, 8 rubber
const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.14); const PARK: Pt = pt(Mat::MetalPainted, 0x42464B, 0.18); const RUBBER: Pt = pt(Mat::Rubber, 0x282A2C, 0.0);
const SMOKE: Pt = pt(Mat::Plastic, 0x3A342D, 0.20); const WINDOW: Pt = pt(Mat::Plastic, 0x28231F, 0.0); const BRASS: Pt = pt(Mat::Plastic, 0x7A5E30, 0.0); const GLASS: Pt = pt(Mat::Plastic, 0x27425C, 0.0); const HOLE: Pt = pt(Mat::GunPolymer, 0x0C0D0E, 0.0);

type Out = &'static [(f32, f32, f32)];
const BODY: Out = &[(0.1567, 0.0311, 0.0010), (0.0229, 0.0311, 0.0010), (0.0229, 0.0443, 0.0010), (0.0000, 0.0443, 0.0020), (-0.0122, 0.0569, 0.0030), (-0.1085, 0.0569, 0.0030), (-0.1377, 0.0569, 0.0020), (-0.1396, 0.0774, 0.0060), (-0.1494, 0.0808, 0.0060), (-0.2865, 0.0817, 0.0010), (-0.2865, -0.0375, 0.0010), (-0.1688, -0.0375, 0.0020), (-0.1659, -0.0331, 0.0020), (-0.1562, -0.0331, 0.0040), (-0.0978, -0.0521, 0.0030), (-0.0934, -0.0584, 0.0030), (-0.0657, -0.0584, 0.0000), (-0.0559, -0.0584, 0.0000), (-0.0462, -0.0574, 0.0000), (-0.0365, -0.0555, 0.0000), (-0.0268, -0.0525, 0.0000), (-0.0170, -0.0486, 0.0000), (-0.0073, -0.0428, 0.0000), (0.0024, -0.0350, 0.0000), (0.0102, -0.0268, 0.0000), (0.0170, -0.0214, 0.0060), (0.0365, -0.0214, 0.0060), (0.0428, -0.0306, 0.0030), (0.0370, -0.0559, 0.0020), (0.0394, -0.0589, 0.0020), (0.0705, -0.0589, 0.0000), (0.0788, -0.0574, 0.0000), (0.0881, -0.0535, 0.0000), (0.0968, -0.0477, 0.0000), (0.1041, -0.0409, 0.0000), (0.1099, -0.0331, 0.0000), (0.1143, -0.0243, 0.0000), (0.1168, -0.0146, 0.0000), (0.1172, -0.0049, 0.0040), (0.1241, 0.0019, 0.0080), (0.1425, 0.0019, 0.0080), (0.1484, -0.0044, 0.0060), (0.1494, -0.0195, 0.0030), (0.1601, -0.0199, 0.0030), (0.1620, 0.0049, 0.0080), (0.1649, 0.0195, 0.0030)];
const FRONT_HOLE: Out = &[(0.0628, 0.0219, 0.0120), (0.0229, 0.0219, 0.0040), (0.0229, -0.0083, 0.0040), (0.0550, -0.0102, 0.0060), (0.0647, -0.0180, 0.0140), (0.0803, -0.0156, 0.0180), (0.0881, 0.0005, 0.0180), (0.0803, 0.0161, 0.0180)];
const THUMB_HOLE: Out = &[(-0.0341, 0.0234, 0.0200), (-0.0793, 0.0234, 0.0260), (-0.0939, 0.0063, 0.0260), (-0.0910, -0.0161, 0.0240), (-0.0696, -0.0238, 0.0180), (-0.0341, -0.0083, 0.0180), (-0.0234, 0.0049, 0.0200), (-0.0248, 0.0195, 0.0160)];
const BUTT: Out = &[(-0.2882, 0.0817, 0.0010), (-0.2924, 0.0817, 0.0040), (-0.2958, 0.0788, 0.0030), (-0.2914, 0.0219, 0.0600), (-0.2958, -0.0345, 0.0030), (-0.2924, -0.0379, 0.0040), (-0.2882, -0.0379, 0.0010)];
const TOWER: Out = &[(0.1562, 0.0302, 0.0000), (0.1640, 0.0355, 0.0020), (0.1640, 0.0550, 0.0100), (0.1625, 0.0924, 0.0200), (0.1562, 0.1095, 0.0040), (0.1289, 0.1095, 0.0040), (0.1260, 0.0900, 0.0030), (0.1299, 0.0812, 0.0040), (0.1299, 0.0550, 0.0030), (0.1182, 0.0530, 0.0030), (0.1182, 0.0302, 0.0000)];
const TOWER_PANEL: Out = &[(0.1375, 0.0590, 0.0020), (0.1565, 0.0590, 0.0020), (0.1565, 0.0745, 0.0020), (0.1375, 0.0745, 0.0020)];
const EARS: Out = &[(0.1615, 0.0919, 0.0000), (0.1562, 0.1221, 0.0020), (0.1377, 0.1221, 0.0030), (0.1275, 0.1114, 0.0060), (0.1275, 0.0919, 0.0000)];
const BAR: Out = &[(0.1328, 0.0540, 0.0010), (0.1241, 0.0501, 0.0020), (0.1114, 0.0550, 0.0020), (0.0209, 0.0559, 0.0000), (0.0209, 0.0297, 0.0000), (0.1328, 0.0297, 0.0000)];
const BRIDGE: Out = &[(0.1299, 0.1134, 0.0000), (0.0851, 0.1143, 0.0040), (0.0389, 0.1226, 0.0020), (0.0258, 0.1226, 0.0000), (0.0258, 0.0929, 0.0000), (0.0511, 0.0919, 0.0020), (0.1046, 0.0851, 0.0040), (0.1182, 0.0832, 0.0040), (0.1299, 0.0851, 0.0000)];
const SADDLE: Out = &[(0.0438, 0.1216, 0.0020), (0.0131, 0.1226, 0.0030), (0.0034, 0.0997, 0.0100), (-0.0083, 0.0778, 0.0100), (-0.0112, 0.0618, 0.0100), (-0.0092, 0.0482, 0.0040), (-0.0034, 0.0433, 0.0040), (0.0238, 0.0433, 0.0010), (0.0229, 0.0618, 0.0100), (0.0287, 0.0793, 0.0100), (0.0360, 0.0939, 0.0030), (0.0438, 0.0939, 0.0010)];
const SADDLE_GAP: Out = &[(0.0418, 0.1080, 0.0010), (0.0117, 0.1080, 0.0020), (0.0092, 0.1007, 0.0020), (0.0131, 0.1002, 0.0010), (0.0418, 0.1002, 0.0010)];
const OPTIC: Out = &[(0.1367, 0.1401, 0.0010), (0.0496, 0.1401, 0.0010), (0.0496, 0.1318, 0.0060), (0.0414, 0.1250, 0.0030), (0.0214, 0.1250, 0.0010), (0.0214, 0.1192, 0.0010), (0.0851, 0.1114, 0.0010), (0.1367, 0.1114, 0.0010)];
const EAR_KNOB: Out = &[(0.1065, 0.0448, 0.0020), (0.1182, 0.0452, 0.0060), (0.1270, 0.0414, 0.0060), (0.1294, 0.0355, 0.0060), (0.1260, 0.0287, 0.0060), (0.1172, 0.0268, 0.0060), (0.1065, 0.0302, 0.0020)];
const TRIGGER: Out = &[(0.0462, 0.0238, 0.0000), (0.0229, 0.0238, 0.0000), (0.0229, -0.0083, 0.0020), (0.0409, -0.0083, 0.0020), (0.0462, 0.0015, 0.0100), (0.0448, 0.0146, 0.0100)];

pub fn build() -> Built { finish(asm()) }
/// Three levels of its own: the second keeps both finger holes, the tower and the single rounds, the last only the outline.
pub fn lods() -> Vec<(MeshData, f32)> { let m = build().0; let l = part_lods(&m); vec![(reduce(&m, 0.0110, 0.0010), l[1].1), (reduce(&m, 0.0460, 0.0022), l[2].1)].into_iter().fold(vec![(m.clone(), l[0].1)], |mut v, x| { v.push(x); v }) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Parts sorted by what moves, all in gun space at rest. Handles: both sides together, straight back. Magazine: lifts at the rear, then slides out backwards.
pub fn groups() -> [(&'static str, Asm); 4] {
    let mut o = ["body", "handle", "mag", "trigger"].map(|n| (n, Asm::default()));
    let a = &mut o[0].1; a.add(kept("compact body", body)); a.add(plate(&rnd(BUTT, 4), &[], 0.0565, 0.0014).pt(RUBBER)); a.add(block(0.0535, 0.1160, 0.0060, 0.0).go(0.0, 0.0219, -0.2858).pt(HOLE)); // narrow dark joint in front of the pad
    receiver(a); barrel(a); optic(a);
    handles(&mut o[1].1); magazine(&mut o[2].1); trigger(&mut o[3].1); o
}
/// What moves and how. All travels are estimates; the trigger's pivot too. The magazine leaves along one line here, up and back, instead of lifting first.
pub const PARTS: &[Part] = &[
    Part { name: "handle", motion: Motion::Slide, moves: Moves::Reload, pivot: HANDLE_HOLD, axis: Vec3::Z, travel: 0.065, hand: Some(HANDLE_HOLD) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: g(0.0, 0.34202, -0.93969), travel: 0.300, hand: Some(g(-0.0250, 0.0605, -0.1290)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, 0.0200, 0.0350), axis: Vec3::X, travel: -0.12, hand: None },
];
const SCREWS: [(f32, f32); 10] = [(0.0131, 0.1586), (0.0141, 0.1099), (0.0136, -0.0054), (-0.0384, 0.0686), (-0.0331, -0.0263), (-0.0375, -0.0856), (-0.0170, -0.1700), (-0.0248, -0.2428), (0.0584, -0.2150), (0.0530, -0.2754)];
const HANDLE_HOLD: Vec3 = g(-0.0290, 0.0365, 0.1180);
/// Half width of the block: full at the rear and beside the magazine, narrower in the grip panel, narrowest round the front finger hole.
fn half(y: f32, f: f32) -> f32 {
    let lower = 1.0 - smoothstep(0.0248, 0.0297, y); let front = smoothstep(0.0097, 0.0389, f); let rear = 1.0 - smoothstep(-0.1640, -0.1591, f);
    let panel = lerp(0.0212, 0.0150, front); let cheek = 0.0100 * smoothstep(0.0632, 0.0827, y) * smoothstep(-0.2895, -0.2603, f);
    lerp(0.0280, panel, lower * (1.0 - rear)) - 0.0012 * rear * lower - cheek * (1.0 - smoothstep(-0.1508, -0.1338, f))
}
/// Slope of the underside behind the grip, where the empty cases fall out (forward, y).
const EJ: Vec2 = vec2(-0.95099, 0.30922); const SLING: [Vec2; 4] = [vec2(-0.2470, -0.0322), vec2(-0.2470, -0.0278), vec2(-0.2730, -0.0278), vec2(-0.2730, -0.0322)];
fn body() -> MeshData {
    let (o, h1, h2) = (rnd(BODY, 5), rnd(FRONT_HOLE, 9), rnd(THUMB_HOLE, 11));
    let f = |w: Vec3| { let (x, y, f) = (w.x.abs(), w.y, -w.z); let q = vec2(f, y); let holes = poly(q, &h1).min(poly(q, &h2)); let hx = half(y, f);
        let (a, b) = (poly(q, &o), -holes); let round = |d2: f32, r: f32| { let e = vec2(d2 + r, x - hx + r); e.max_element().min(0.0) + e.max(Vec2::ZERO).length() - r };
        let low = 1.0 - smoothstep(0.0219, 0.0306, y); let r = lerp(0.0050, 0.0110, low * smoothstep(-0.1640, -0.1591, f)); let sling = poly(q, &SLING); let e = vec2(f + 0.1270, y + 0.0426); let (u, n) = (e.dot(EJ), e.dot(vec2(EJ.y, -EJ.x))); let port = (u.abs() - 0.0190).max(x - 0.0115).max(-0.0058 - n); round(a, r).max(round(b, 0.0125)).max(-sling).max(-port) * 0.85 };
    let m = field(vec3(-0.030, -0.061, -0.168), vec3(0.030, 0.084, 0.289), 0.0019, f);
    let k = 4700.0 / m.tris().max(1) as f32; m.simplified(k, 0.0015).smooth_normals(50.0).pt(BLACK)
}
fn receiver(a: &mut Asm) {
    a.add(plate(&rnd(TOWER, 3), &[rnd(TOWER_PANEL, 2)], 0.0360, 0.0030).pt(BLACK)); a.add(block(0.0304, 0.0220, 0.0285, 0.0).go(0.0, 0.0654, 0.1462).pt(BLACK)); a.add(plate(&rnd(EARS, 3), &[], 0.0070, 0.0016).go(0.0145, 0.0, 0.0).both().pt(BLACK)); a.add(plate(&rnd(BAR, 2), &[], 0.0440, 0.0030).pt(BLACK)); a.add(plate(&rnd(BRIDGE, 2), &[], 0.0330, 0.0035).pt(BLACK));
    // saddle over the magazine: narrow under the sight, flaring to the full width of the gun, hollow inside
    let (o, h) = (rnd(SADDLE, 4), rnd(SADDLE_GAP, 2)); let f = |w: Vec3| { let (x, y, f) = (w.x.abs(), w.y, -w.z); let q = vec2(f, y); let hx = lerp(0.0165, 0.0286, smoothstep(0.1168, 0.0827, y));
        let d2 = poly(q, &o).max(-poly(q, &h)); let r = 0.0030; let e = vec2(d2 + r, x - hx + r); let d = e.max_element().min(0.0) + e.max(Vec2::ZERO).length() - r; let c = vec2(x - 0.0256, y - 0.0803); d.max(-c.max_element()) * 0.8 };
    let m = field(vec3(-0.030, 0.0414, -0.0462), vec3(0.030, 0.1241, 0.0136), 0.0016, f); let k = 1000.0 / m.tris().max(1) as f32; a.add(m.simplified(k, 0.01).smooth_normals(50.0).pt(BLACK));
    // guide rails of the bolt behind the charging handles, accessory rails beside the sight, magazine catch
    a.add(plate(&rnd(&[(0.1065, 0.0438, 0.0), (0.0219, 0.0438, 0.0), (0.0219, 0.0306, 0.0), (0.1065, 0.0306, 0.0)], 1), &[], 0.0490, 0.0020).pt(PARK));
    let (x0, x1, y0, y1) = (0.0472, 0.1245, 0.0958, 0.1138); a.add(block(0.0460, y1 - y0, x1 - x0, 0.0022).go(0.0, (y0 + y1) * 0.5, (x0 + x1) * 0.5).pt(PARK)); for i in 0..5 { a.add(block(0.0490, y1 - y0, 0.0048, 0.0012).go(0.0, (y0 + y1) * 0.5, x1 - 0.0195 - 0.0097 * i as f32).pt(PARK)); }
    a.add(block(0.0572, 0.0142, 0.0165, 0.0014).go(0.0, 0.0649, -0.1464).pt(BLACK)); for i in 0..5 { a.add(block(0.0584, 0.0126, 0.0014, 0.0003).go(0.0, 0.0649, -0.1406 - 0.0029 * i as f32).pt(BLACK)); }
    // body screws where the photo shows them, each on the wall it sits in; pivots and rail bolts of the tower
    for (y, f) in SCREWS { a.add(screws(half(y, f) - 0.0013, 0.0034, &[(y, f)]).pt(PARK)); } a.add(rod(0.0013, 0.0004, 0.0, 6).right().go(half(0.0141, -0.1061), 0.0141, -0.1061).both().pt(HOLE));
    a.add(screws(0.0173, 0.0030, &[(0.1062, 0.1401)]).pt(PARK)); a.add(screws(0.0222, 0.0036, &[(0.1046, 0.1163), (0.1046, 0.0560)]).pt(PARK));
    // joint of the two halves along the top, tabs of the butt pad, dark inside of the ejection opening
    a.add(block(0.0009, 0.0010, 0.1300, 0.0).go(0.0, 0.0811, -0.2190).pt(HOLE)); a.add(block(0.0300, 0.0030, 0.0080, 0.0008).go(0.0, 0.0809, -0.2835).pt(RUBBER));
    a.add(block(0.0225, 0.0010, 0.0370, 0.0).rx(-0.3144).go(0.0, -0.0426 + 0.0049 * 0.95099, -0.1270 + 0.0049 * 0.30922).pt(HOLE));
}
fn barrel(a: &mut Asm) {
    a.add(rod(0.0098, 0.0360, 0.0010, 18).fwd().go(0.0, BORE, MUZZLE - 0.0560).pt(PARK)); for f in [0.0205, 0.0255, 0.0305] { a.add(rod(0.0113, 0.0034, 0.0008, 18).fwd().go(0.0, BORE, MUZZLE - f - 0.0040).pt(PARK)); }
    // flash hider: rear collar, four posts with open windows between them, front ring cut off at a slant so that the lower lip stands forward
    a.add(bored(0.0116, 0.0050, 0.0075, 0.0060, 0.0008, 20).fwd().go(0.0, BORE, MUZZLE - 0.0268).pt(PARK)); a.add(rod(0.0051, 0.0006, 0.0, 12).fwd().go(0.0, BORE, MUZZLE - 0.0250).pt(HOLE));
    for i in 0..4 { a.add(block(0.0082, 0.0036, 0.0136, 0.0006).at(vec3(0.0, 0.0090, 0.0)).rz(FRAC_PI_4 + FRAC_PI_2 * i as f32).go(0.0, BORE, MUZZLE - 0.0138).pt(PARK)); }
    let mut m = turn(&[(0.0072, 0.0), (0.0116, 0.0), (0.0116, 0.0088), (0.0078, 0.0088), (0.0072, 0.0)], 0.0006, 20).fwd().go(0.0, BORE, MUZZLE - 0.0088);
    for v in &mut m.verts { let f = -v.pos[2] - (MUZZLE - 0.0088); if f > 0.0040 { v.pos[2] += 0.17 * (v.pos[1] - BORE) } } a.add(m.pt(PARK));
}
fn optic(a: &mut Asm) {
    a.add(plate(&rnd(OPTIC, 3), &[], 0.0235, 0.0034).pt(PARK)); let (f, r) = (0.1369, 0.0496);
    a.add(block(0.0150, 0.0180, 0.0010, 0.0).go(0.0, SIGHT, f).pt(HOLE)); a.add(rod(0.0062, 0.0008, 0.0, 14).fwd().go(0.0, SIGHT + 0.0010, f + 0.0003).pt(GLASS)); a.add(rod(0.0070, 0.0010, 0.0, 14).fwd().go(0.0, SIGHT, r - 0.0008).pt(GLASS));
}
fn handles(a: &mut Asm) { a.add(plate(&rnd(EAR_KNOB, 4), &[], 0.0075, 0.0022).go(0.0255, 0.0, 0.0).both().pt(BLACK)); a.add(block(0.0500, 0.0080, 0.0120, 0.001).go(0.0, 0.0365, 0.1119).pt(PARK)); a.add(screws(0.0282, 0.0026, &[(0.0365, 0.1119)]).pt(PARK)); }
/// One round lying across the gun: case head on the right, bullet to the left, as in the real magazine once it lies in the gun. `top` keeps the upper half and both ends, else only the two ends.
fn round(top: bool) -> MeshData {
    let l = 0.0215; let mut m = turn(&[(0.0, -l), (0.0040, -l), (0.0039, 0.0065), (0.0031, 0.0095), (0.0029, 0.0125), (0.0, l)], 0.0, 8).rz(FRAC_PI_2);
    let keep: Vec<u32> = m.idx.chunks(3).filter(|t| { let p = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let c = (p[0] + p[1] + p[2]) / 3.0; c.x < -0.0126 || c.x > l - 0.0001 || top && c.y > 0.0005 }).flatten().copied().collect(); m.idx = keep; m.compact()
}
/// Two staggered rows of 25 rounds seen through the smoky case: above between frame and two long ribs, on the right their heads, on the left their points.
fn magazine(a: &mut Asm) {
    let (r, f, y0, y1, w) = MAG; let (c, h, hw) = ((y0 + y1) * 0.5, y1 - y0, w * 0.5); let (w0, w1) = (-0.1060, 0.1143); let (yt, yb) = (0.0739, 0.0657);
    a.add(block(0.0315, h - 0.0060, f - r - 0.0060, 0.0).go(0.0043, c - 0.0010, (r + f) * 0.5).pt(WINDOW)); a.add(block(0.0115, 0.0010, f - r - 0.0060, 0.0).go(-0.0165, y1 - 0.0029, (r + f) * 0.5).pt(WINDOW)); // dark roof over the points: no daylight between them
    for i in 0..25 { let k = w1 - 0.0052 - 0.00825 * i as f32; a.add(round(true).go(0.0, yt, k).pt(BRASS)); a.add(round(false).go(0.0, yb, k - 0.00412).pt(BRASS)); }
    // frame: four long corners, solid ends, floor
    a.add(block(0.0046, 0.0040, f - r, 0.0010).go(hw - 0.0023, y1 - 0.0020, (r + f) * 0.5).both().pt(SMOKE)); a.add(block(w, 0.0034, f - r, 0.0010).go(0.0, y0 + 0.0017, (r + f) * 0.5).pt(SMOKE));
    a.add(block(w - 0.0004, h - 0.0004, w0 - r, 0.0016).go(0.0, c, (r + w0) * 0.5).pt(SMOKE)); a.add(block(w - 0.0004, h - 0.0004, f - w1, 0.0010).go(0.0, c, (f + w1) * 0.5).pt(SMOKE));
    // two long ribs on top, running out over the solid end with its moulded disc and two pins
    a.add(block(0.0032, 0.0026, w1 - w0, 0.0008).go(0.0143, y1 - 0.0012, (w0 + w1) * 0.5).both().pt(SMOKE));
    a.add(block(0.0032, 0.0012, 0.0260, 0.0003).go(0.0143, y1 + 0.0001, w0 - 0.0130).both().pt(SMOKE)); a.add(rod(0.0070, 0.0010, 0.0003, 16).go(0.0, y1 - 0.0004, -0.1215).pt(SMOKE)); a.add(rod(0.0013, 0.0010, 0.0, 8).go(0.0100, y1 - 0.0004, -0.1215).both().pt(PARK));
    a.add(plate(&rrect(f - 0.0005, c, 0.0070, h + 0.0045, 0.0014, 2), &[], w - 0.0010, 0.0014).pt(BLACK)); a.add(rod(0.0165, 0.0140, 0.0015, 18).go(0.0, y0 - 0.0130, r + 0.0165).pt(SMOKE)); // lip in front, turning feed tower at the rear
}
fn trigger(a: &mut Asm) { a.add(plate(&rnd(TRIGGER, 3), &[], 0.0130, 0.0030).pt(BLACK)); a.add(rod(0.0140, 0.0068, 0.0012, 20).go(0.0, -0.0131, 0.0438).pt(PARK)); for i in 0..5 { a.add(block(0.0012, 0.0064, 0.0011, 0.0).go(0.0140 - 0.0008 * i as f32, -0.0097, 0.0420 - 0.0026 * i as f32).both().pt(PARK)); } }

#[cfg(test)]
mod tests {
    use super::*;
    /// Sockets sit on their own parts within 5 mm.
    #[test]
    fn compact_sockets() {
        let gs = groups(); let near = |n: &str, p: Vec3| { let m = &gs.iter().find(|g| g.0 == n).unwrap().1 .0; m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let mut d = f32::MAX; for i in 0..=12 { for j in 0..=12 - i { let (u, v) = (i as f32 / 12.0, j as f32 / 12.0); d = d.min((a + (b - a) * u + (c - a) * v).distance(p)) } } d }).fold(f32::MAX, f32::min) * 1000.0 };
        for (n, p, max) in [("body", S.muzzle, 12.0), ("body", S.left_hand, 5.0), ("body", S.sight, 5.0), ("body", S.eject, 5.0)] { let d = near(n, p); println!("socket {n} {p:?} {d:.1} mm"); assert!(d <= max, "{n} {d}") }
        assert_eq!(gs.iter().skip(1).map(|g| g.0).collect::<Vec<_>>(), PARTS.iter().map(|p| p.name).collect::<Vec<_>>());
        for p in PARTS { if let Some(h) = p.hand { let d = near(p.name, h); println!("socket hand {} {d:.1} mm", p.name); assert!(d <= 5.0, "{} {d}", p.name) } }
        // same rule as tests/sockets.rs: the foremost ring round the bore is centred on the socket
        let m = build().0; let c = m.verts.iter().map(|v| v.p()).filter(|p| (p.z - S.muzzle.z).abs() < 0.004 && (*p - S.muzzle).truncate().length() < 0.09).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(p), a.1.max(p))); let d = ((c.0 + c.1) * 0.5).distance(S.muzzle) * 1000.0; let front = (S.muzzle.z - m.bounds().0.z) * 1000.0; println!("socket muzzle ring {d:.1} mm, front {front:.1} mm"); assert!(d <= 5.0 && front <= 5.0);
        for (n, g) in &gs { let (a, b) = g.0.bounds(); println!("bounds {n} x {:.4}..{:.4} y {:.4}..{:.4} f {:.4}..{:.4}", a.x, b.x, a.y, b.y, -b.z, -a.z) }
    }
    /// `cargo test --release -p pal_gear --lib compact_picture -- --ignored`: right side, black slot-size silhouette, three-quarter views.
    #[test]
    #[ignore = "writes shots/pal_gear/compact_smg_shape.png"]
    fn compact_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("tris {} size {:?} mm", m.tris(), ((hi - lo) * 1000.0)); let ls = lods(); let lods: Vec<_> = ls.iter().map(|l| l.0.tris()).collect(); println!("lods {lods:?}");
        for (n, g) in groups() { println!("{n} {}", g.0.tris()) }
        let mut o = Image::new(1600, 1300); let mut shot = |m: &MeshData, dir: Vec3, k: f32, size: (u32, u32), x: u32, y: u32| { let i = render(std::slice::from_ref(m), &Shot { eye: c + dir.normalize() * k, target: c, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, Vec3::X, 2.05, (1200, 600), 0, 0); shot(&m, vec3(0.75, 0.30, -0.80), 2.45, (800, 700), 0, 600); shot(&m, vec3(-0.80, 0.35, 0.62), 2.75, (800, 700), 800, 600);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 4.2, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true });
        for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
            for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 30) * 1600 + 1240 + x * 5 + k) as usize] = px } } o.px[((y + 400) * 1600 + 1360 + x) as usize] = px } }
        let _ = o.save_png("../../shots/pal_gear/compact_smg_shape.png");
        // detail sheet: left side, rear and front three-quarter, magazine, muzzle, the two far levels
        let mut o = Image::new(1800, 1500); let mut shot = |m: &MeshData, t: Vec3, dir: Vec3, k: f32, x: u32, y: u32, size: (u32, u32)| { let i = render(std::slice::from_ref(m), &Shot { eye: t + dir.normalize() * k, target: t, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, c, -Vec3::X, 2.05, 0, 0, (1200, 500)); shot(&m, g(0.0, 0.0, -0.20), vec3(0.75, -0.35, 1.0), 1.35, 1200, 0, (600, 500));
        shot(&m, g(0.0, 0.065, -0.05), vec3(0.8, 0.75, 0.3), 0.80, 0, 500, (600, 500)); shot(&m, g(0.0, 0.055, 0.14), vec3(0.7, 0.35, -0.8), 0.95, 600, 500, (600, 500)); shot(&m, g(0.0, 0.065, -0.05), vec3(-1.0, 0.30, 0.10), 0.62, 1200, 500, (600, 500));
        shot(&ls[1].0, c, Vec3::X, 2.05, 0, 1000, (600, 250)); shot(&ls[2].0, c, Vec3::X, 2.05, 0, 1250, (600, 250)); shot(&ls[1].0, c, vec3(0.75, 0.30, -0.80), 2.45, 600, 1000, (600, 500)); shot(&m, c, vec3(0.0, 1.0, 0.0001), 2.6, 1200, 1000, (600, 500));
        let _ = o.save_png("../../shots/pal_gear/compact_smg_detail.png");
    }
}
