//! Three-round burst bullpup rifle: straight magazine behind the grip, deep square butt, one long carrying handle over the whole front half with the sights
//! inside its open channel, hooked charging handle under it, bipod legs folded back along both sides, short ringed barrel.
//! Real size: 757 mm overall. Side outlines were measured on one side photo and stay in its units, `U` metres each: (along the gun, down, corner radius).
use super::tactical_shotgun::{cast, digits, poly, slabbed, steps};
use super::*;
use pal_core::math::sdf::*;

const U: f32 = 0.000_888;
/// Photo position of the palm, the origin of every gun.
const PALM: (f32, f32) = (416.0, 392.0);
const fn fw(px: f32) -> f32 { (px - PALM.0) * U }
const fn up(py: f32) -> f32 { (PALM.1 - py) * U }
const BORE: f32 = up(315.0); const MUZZLE: f32 = fw(891.0); const SIGHT: f32 = 0.1500; const SIGHT_F: f32 = fw(372.0);
/// Half widths. Handle: roughly measured on one photo taken at an angle (two camera fits: 21 and 24 mm in all, 18 to 24 with single points left out), made 25.6.
/// ESTIMATES: stock (the same photo only says 28 to 47 mm at the lower pin), handguard, grip, magazine, legs. None of the photos looked at shows the gun from above or from the front.
const HX: f32 = 0.0180; const GX: f32 = 0.0190; const CX: f32 = 0.0128;
/// Ejection port on the right (rear, front, top, bottom) in photo units.
const PORT: (f32, f32, f32, f32) = (207.0, 322.0, 291.0, 311.0);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, up(346.5), 0.1900), eject: g(0.0150, up(301.0), fw(265.0)), mag: g(0.0, up(362.0), fw(264.0)), sight: g(0.0, SIGHT, SIGHT_F) };

// Shared finishes of docs/ART_BIBLE.md section 7: 1 dark steel, 3 bare steel (worn strip of the bolt), 4 black polymer, 8 rubber, 9 brass.
const STEEL: Pt = pt(Mat::MetalPainted, 0x42464B, 0.16); const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.30); const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.14); const RUBBER: Pt = pt(Mat::Rubber, 0x282A2C, 0.0); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.0);

type Out = &'static [(f32, f32, f32)];
const BODY: Out = &[(47.0, 262.0, 3.0), (52.0, 256.0, 3.0), (140.0, 256.0, 2.0), (160.0, 279.0, 3.0), (345.0, 279.0, 2.0), (404.0, 300.0, 0.0), (404.0, 342.0, 0.0), (376.0, 340.0, 16.0), (352.0, 347.0, 24.0), (332.0, 362.0, 20.0), (316.0, 389.0, 4.0), (304.0, 391.0, 2.0), (298.0, 388.0, 1.0),
    (298.0, 364.0, 0.0), (225.0, 363.0, 1.0), (125.0, 358.0, 4.0), (110.0, 379.0, 12.0), (90.0, 401.0, 4.0), (47.0, 401.0, 3.0), (45.0, 378.0, 3.0), (43.0, 330.0, 20.0)];
const PAD: Out = &[(40.5, 332.0, 10.0), (41.5, 290.0, 8.0), (45.0, 266.0, 3.0), (60.0, 266.0, 0.0), (60.0, 376.0, 0.0), (44.0, 376.0, 2.0)];
const CHEEK: Out = &[(195.0, 282.0, 1.0), (200.0, 272.5, 4.0), (326.0, 272.5, 5.0), (333.0, 281.0, 2.0), (333.0, 288.0, 1.0), (195.0, 288.0, 1.0)];
const PLATE: Out = &[(222.0, 361.0, 1.0), (231.0, 346.0, 8.0), (297.0, 345.0, 2.0), (303.0, 390.0, 3.0), (291.0, 390.0, 3.0), (245.0, 361.0, 3.0)];
const CATCH: Out = &[(299.0, 386.0, 0.0), (304.0, 403.0, 3.0), (314.0, 406.0, 3.0), (320.0, 400.0, 2.0), (313.0, 386.0, 0.0)];
const GUARD_HAND: Out = &[(345.0, 308.0, 0.0), (560.0, 312.0, 0.0), (722.0, 318.0, 1.0), (727.0, 326.0, 3.0), (721.0, 341.0, 4.0), (713.0, 347.0, 5.0), (540.0, 347.0, 2.0), (440.0, 345.0, 1.0), (398.0, 342.0, 2.0), (376.0, 340.0, 12.0), (350.0, 330.0, 6.0)];
const HANDLE: Out = &[(341.0, 313.0, 0.0), (341.0, 278.0, 4.0), (350.5, 204.5, 21.0), (560.0, 212.0, 0.0), (738.0, 218.5, 24.0), (738.0, 298.0, 4.0), (720.0, 321.0, 1.0)];
const HANDLE_FLOOR: Out = &[(343.0, 312.0, 0.0), (343.0, 280.0, 0.0), (348.0, 230.0, 3.0), (730.0, 231.0, 6.0), (736.0, 246.0, 8.0), (736.0, 298.0, 3.0), (719.0, 320.0, 1.0)];
const HOLE: Out = &[(390.0, 283.0, 2.0), (388.0, 239.5, 21.0), (702.0, 239.5, 21.0), (702.0, 283.0, 2.0)];
const GRIP: Out = &[(392.0, 334.0, 0.0), (446.0, 340.0, 0.0), (452.0, 352.0, 2.0), (453.0, 366.0, 4.0), (457.0, 384.0, 4.0), (446.0, 397.0, 6.0), (445.0, 411.0, 4.0), (434.0, 421.0, 6.0), (433.0, 437.0, 4.0), (424.0, 445.0, 6.0), (419.0, 464.0, 3.0), (411.0, 468.0, 3.0), (381.0, 459.0, 3.0), (372.0, 452.0, 6.0),
    (371.0, 438.0, 12.0), (375.0, 416.0, 24.0), (385.0, 392.0, 30.0), (404.0, 372.0, 14.0), (406.0, 358.0, 8.0), (398.0, 346.0, 6.0)];
const BOW: Out = &[(456.0, 343.0, 0.0), (455.0, 375.0, 9.0), (463.0, 386.0, 6.0), (482.0, 391.0, 6.0), (508.0, 395.5, 10.0), (524.0, 389.0, 8.0), (533.0, 372.0, 8.0), (529.0, 360.0, 5.0), (526.0, 343.0, 0.0)];
const BOW_HOLE: Out = &[(461.0, 350.0, 0.0), (459.2, 374.0, 7.0), (466.0, 382.5, 5.0), (483.0, 387.0, 5.0), (507.0, 391.2, 8.0), (521.0, 386.0, 6.0), (528.7, 372.0, 6.0), (524.8, 361.0, 4.0), (521.0, 350.0, 0.0)];
const TRIGGER: Out = &[(471.0, 342.0, 0.0), (470.0, 360.0, 8.0), (474.0, 376.0, 8.0), (481.0, 385.5, 1.0), (484.0, 383.0, 1.0), (480.0, 372.0, 8.0), (479.0, 360.0, 6.0), (486.0, 342.0, 0.0)];
const SELECTOR: Out = &[(508.0, 352.0, 3.0), (508.0, 361.0, 3.0), (500.0, 364.0, 4.0), (494.0, 373.0, 2.0), (484.0, 374.0, 2.0), (484.0, 365.0, 2.0), (494.0, 355.0, 3.0)];
const HOOK: Out = &[(533.0, 284.0, 0.0), (533.0, 276.0, 1.0), (536.5, 260.0, 8.0), (543.0, 249.0, 8.0), (556.0, 239.5, 1.0), (559.5, 244.5, 1.0), (550.5, 252.0, 6.0), (547.0, 263.0, 6.0), (553.0, 275.0, 2.0), (586.0, 275.0, 1.0), (586.0, 284.0, 0.0)];
const FORK: Out = &[(638.0, 283.0, 3.0), (660.0, 282.0, 6.0), (674.0, 275.0, 8.0), (690.0, 272.0, 12.0), (706.0, 280.0, 12.0), (706.0, 297.0, 10.0), (690.0, 305.0, 12.0), (666.0, 300.0, 8.0), (638.0, 298.0, 3.0)];
const FOOT: Out = &[(379.0, 286.0, 2.0), (391.0, 276.0, 3.0), (394.5, 284.0, 1.0), (395.5, 317.0, 2.0), (381.0, 313.0, 3.0)];
const MAG: Out = &[(230.0, 345.0, 0.0), (298.0, 345.0, 0.0), (298.0, 477.0, 0.0), (230.0, 491.0, 0.0)];
const MAG_FLOOR: Out = &[(229.0, 485.0, 1.0), (299.0, 471.5, 1.0), (299.5, 480.5, 2.0), (229.0, 495.0, 2.0)];
/// Front shell of the housing with its stepped rear edge, the raised frame round the port, the lid under the butt.
const FRONT: Out = &[(334.0, 283.0, 1.0), (334.0, 305.0, 3.0), (318.0, 313.0, 4.0), (298.0, 321.0, 4.0), (288.0, 336.0, 4.0), (240.0, 339.0, 4.0), (231.0, 346.0, 1.0), (297.0, 345.0, 2.0), (304.0, 391.0, 1.0), (316.0, 389.5, 4.0), (332.0, 362.5, 20.0), (352.0, 347.5, 24.0), (376.0, 340.5, 16.0), (404.0, 342.0, 0.0), (404.0, 311.0, 0.0), (343.0, 311.0, 1.0), (343.0, 283.0, 1.0)];
const FRAME: Out = &[(196.0, 285.0, 1.0), (333.0, 285.0, 1.0), (333.0, 304.0, 3.0), (322.0, 315.0, 3.0), (201.0, 315.0, 3.0), (196.0, 305.0, 3.0)];
const LID: Out = &[(126.0, 360.0, 1.0), (138.0, 350.0, 3.0), (212.0, 352.0, 3.0), (221.0, 361.0, 1.0), (212.0, 366.0, 2.0), (150.0, 363.5, 2.0)];
const ARM_BASE: Out = &[(603.0, 285.0, 0.0), (603.0, 279.5, 1.0), (706.0, 279.5, 1.0), (706.0, 285.0, 0.0)];
const ARM: Out = &[(615.0, 266.0, 1.0), (676.0, 266.5, 4.0), (705.0, 274.0, 2.0), (705.0, 282.0, 0.0), (676.0, 274.0, 4.0), (615.0, 273.5, 0.0)];
const CLAW: Out = &[(217.0, 309.0, 1.0), (219.0, 300.0, 3.0), (225.0, 296.0, 3.0), (231.0, 301.0, 3.0), (240.0, 304.0, 2.0), (240.0, 309.0, 1.0)];
const CLAW_SLOT: Out = &[(230.0, 303.5, 0.5), (236.0, 305.0, 0.5), (236.0, 307.0, 0.5), (229.0, 306.5, 0.5)];
fn px(o: Out, n: u32) -> Vec<Vec2> { rnd(&o.iter().map(|p| (fw(p.0), up(p.1), p.2 * U)).collect::<Vec<_>>(), n) }
/// The same outline as a smooth line through its points; points with a radius under `sharp` stay corners.
fn curve(o: Out, sharp: f32, n: u32) -> Vec<Vec2> { smooth(&o.iter().map(|p| (vec2(fw(p.0), up(p.1)), p.2 < sharp)).collect::<Vec<_>>(), n) }
/// Closed smooth line through (point, corner?), `n` steps from one point to the next. Between two corners it stays straight.
pub(super) fn smooth(o: &[(Vec2, bool)], n: u32) -> Vec<Vec2> {
    let k = o.len(); let p = |i: usize| o[i % k].0; let sharp = |i: usize| o[i % k].1; let mut v = Vec::new();
    for i in 0..k { let (a, b) = (p(i), p(i + 1)); v.push(a); if sharp(i) && sharp(i + 1) { continue } let l = a.distance(b);
        let slope = |j: usize, own: Vec2| if sharp(j) { own } else { ((p(j) - p(j + k - 1)).normalize_or_zero() + (p(j + 1) - p(j)).normalize_or_zero()).normalize_or_zero() * l };
        let (s, e) = (slope(i, b - a), slope(i + 1, b - a));
        for q in 1..n { let t = q as f32 / n as f32; let (t2, t3) = (t * t, t * t * t); v.push(a * (2.0 * t3 - 3.0 * t2 + 1.0) + s * (t3 - 2.0 * t2 + t) + b * (3.0 * t2 - 2.0 * t3) + e * (t3 - t2)); } }
    v
}
/// Flat dark patch on a wall facing +X: a slot or a slit too fine to cut.
fn patch(x: f32, o: &[Vec2]) -> MeshData {
    let mut m = MeshData::new(); for c in o { m.verts.push(Vertex::new(g(x, c.y, c.x), Vec3::X, *c)) }
    let up = o.iter().zip(o.iter().cycle().skip(1)).map(|(a, b)| a.perp_dot(*b)).sum::<f32>() > 0.0; for i in 1..o.len() as u32 - 1 { m.idx.extend(if up { [0, i, i + 1] } else { [0, i + 1, i] }) } m
}

pub fn build() -> Built { finish(asm()) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
pub fn groups() -> [(&'static str, Asm); 5] { parts(true) }
/// Own LOD chain, reduced from the gun without its small parts. The far step gets a plain straight barrel of the real thickness: reducing the ringed one eats it.
pub fn lods() -> Vec<(MeshData, f32)> {
    let (mut a, mut b) = (Asm::default(), Asm::default()); for (_, g) in parts(false) { a.add(g.0); } handguard(&mut b, false); stock(&mut b, false); carry(&mut b, false); grip(&mut b, false); bipod(&mut b, false); for (n, g) in parts(false) { if n != "body" { b.add(g.0); } }
    let mut l = steps(build().0, &a.0, (0.0120, 0.00100), (0.0270, 0.00330)); let mut far = Asm::default(); far.add(reduce(&b.0, 0.0270, 0.00330));
    far.add(turn(&[(0.0, 0.0), (0.0126, 0.0), (0.0126, 31.0 * U), (0.0094, 38.0 * U), (0.0104, 171.0 * U), (0.0, 171.0 * U)], 0.0, 8).fwd().go(0.0, BORE, fw(720.0)).pt(STEEL)); if let Some(q) = l.last_mut() { q.0 = bake(grade(far.0, 0.12), 72, 0.06, false); } l
}
/// Parts sorted by what moves, all in gun space at rest, bolt closed. `fine` adds what only shows up close.
fn parts(fine: bool) -> [(&'static str, Asm); 5] {
    let (mut a, mut b, mut h, mut t, mut m) = (Asm::default(), Asm::default(), Asm::default(), Asm::default(), Asm::default());
    stock(&mut a, fine); handguard(&mut a, fine); carry(&mut a, fine); grip(&mut a, fine); barrel(&mut a, fine); bipod(&mut a, fine);
    bolt(&mut b, fine); h.add(plate(&px(HOOK, 3), &[], 0.0072, 0.0013).pt(STEEL)); t.add(plate(&px(TRIGGER, 3), &[], 0.0076, 0.0014).pt(STEEL)); magazine(&mut m, fine);
    [("body", a), ("bolt", b), ("handle", h), ("trigger", t), ("mag", m)]
}
pub const PARTS: &[Part] = &[
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: S.eject, axis: Vec3::Z, travel: 0.085, hand: None },
    Part { name: "handle", motion: Motion::Slide, moves: Moves::Reload, pivot: g(0.0, up(256.0), fw(542.0)), axis: Vec3::Z, travel: 0.090, hand: Some(g(-0.0036, up(256.0), fw(542.0))) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: g(0.0, up(346.0), fw(478.0)), axis: Vec3::NEG_X, travel: 0.18, hand: None },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: Vec3::NEG_Y, travel: 0.17, hand: Some(g(-0.0118, up(440.0), fw(264.0))) },
];

/// Head of a cross pin: washer with a recess and the screw in it, standing on the wall at `x`.
fn cup(x: f32, r: f32, h: f32, at: (f32, f32)) -> MeshData { turn(&[(0.0, -0.0010), (r, -0.0010), (r, h), (r * 0.76, h), (r * 0.66, h - 0.0013), (r * 0.44, h - 0.0013), (r * 0.44, h - 0.0003), (0.0, h - 0.0003)], 0.0, 12).rz(-x.signum() * std::f32::consts::FRAC_PI_2).go(x, up(at.1), fw(at.0)) }

/// Butt, receiver housing and magazine well in one shell; a crease runs along the sides, above and below it the walls lean in. A curved seam parts the butt cap from it.
fn stock(a: &mut Asm, fine: bool) {
    let o = curve(BODY, 14.0, 3); let (crease, low) = (up(306.0), up(376.0));
    a.add(cast("burst stock", vec3(-0.0215, -0.012, fw(38.0)), vec3(0.0215, 0.125, fw(408.0)), 0.0015, 0.00033, |x, y, f| {
        let k = (y - up(330.0)) / (70.0 * U); let seam = fw(72.0) - 13.0 * U * k * k;
        let mut hx = HX - 0.06 * (y - crease).max(0.0) - 0.20 * (low - y).max(0.0) - 0.0014 * ((seam - f) / 0.0012).clamp(0.0, 1.0) - 0.0030 * smoothstep(fw(68.0), fw(42.0), f);
        if y > up(309.0) && f > fw(343.0) { hx = hx.min(CX - 0.0010) }
        let mut d = slabbed(poly(vec2(f, y), &o), x, hx, 0.0042);
        d = ss(d, rbox(vec3(x, y, f), vec3(0.0, up(301.0), fw(235.0)), vec3(0.0142, 0.0120, 0.1000), 0.002), 0.0008); // where the bolt runs
        let port = rbox(vec3(f, y, 0.0), vec3(fw((PORT.0 + PORT.1) * 0.5), up((PORT.2 + PORT.3) * 0.5), 0.0), vec3((PORT.1 - PORT.0) * 0.5 * U, (PORT.3 - PORT.2) * 0.5 * U, 1.0), 0.003); d = ss(d, port.max(0.008 - x), 0.0008);
        ss(d, rbox(vec3(x, y, f), vec3(0.0, up(372.0), fw(264.0)), vec3(0.0123, 0.0400, 35.0 * U), 0.002), 0.0008) * 0.9 }).pt(BLACK));
    a.add(plate(&px(PAD, 3), &[], 0.0290, 0.0020).pt(RUBBER)); a.add(plate(&px(CHEEK, 3), &[], 0.0344, 0.0042).pt(BLACK));
    a.add(plate(&px(PLATE, 3), &[], HX * 2.0 - 0.0006, 0.0010).pt(STEEL)); a.add(plate(&px(CATCH, 3), &[], 0.0110, 0.0014).pt(STEEL)); a.add(plate(&curve(FRONT, 14.0, 3), &[], HX * 2.0 + 0.0016, 0.0009).pt(BLACK));
    for s in [-1.0f32, 1.0] { a.add(cup(s * (HX + 0.0008), 9.5 * U, 0.0016, (314.0, 336.0)).pt(STEEL)); }
    if !fine { return }
    for i in 0..8 { a.add(block(0.0270, 0.0036, 0.0030, 0.0007).go(0.0, up(296.0 + 9.6 * i as f32), fw(40.4)).pt(RUBBER)); }
    a.add(plate(&px(FRAME, 3), &[rrect(fw((PORT.0 + PORT.1) * 0.5), up((PORT.2 + PORT.3) * 0.5), (PORT.1 - PORT.0 + 3.0) * U, (PORT.3 - PORT.2 + 3.0) * U, 0.0030, 3)], 0.0024, 0.0006).go(HX - 0.0009, 0.0, 0.0).pt(BLACK));
    a.add(plate(&px(LID, 3), &[], HX * 2.0 + 0.0008, 0.0008).pt(BLACK)); a.add(rod(0.0034, 0.0160, 0.0008, 12).rz(-std::f32::consts::FRAC_PI_2).go(-0.0080, up(364.0), fw(172.0)).pt(STEEL));
    for s in [-1.0f32, 1.0] { for (x, y) in [(103.0, 267.0), (138.0, 274.0)] { a.add(turn(&[(0.0, 0.0), (0.0034, 0.0), (0.0030, 0.0008), (0.0016, 0.0014), (0.0, 0.0016)], 0.0, 9).rz(-s * std::f32::consts::FRAC_PI_2).go(s * (HX - 0.0023), up(y), fw(x)).pt(STEEL)); }
        let x = HX + 0.0012; a.add(rod(0.0014, 30.0 * U, 0.0, 7).go(s * x, up(344.0), fw(64.0)).pt(STEEL)); for y in [316.0, 342.0] { a.add(rod(0.0013, 0.0060, 0.0, 6).rz(s * std::f32::consts::FRAC_PI_2).go(s * x, up(y), fw(64.0)).pt(STEEL)); } }
    a.add(digits(HX - 0.00015, vec2(fw(237.0), up(357.0)), &[7, 1, 4, 1, 7, 4]).pt(BARE));
}
/// Handguard with five finger hollows along each lower edge.
fn handguard(a: &mut Asm, fine: bool) {
    let o = px(GUARD_HAND, 4);
    a.add(cast("burst handguard", vec3(-0.0225, 0.036, fw(340.0)), vec3(0.0225, 0.078, fw(732.0)), 0.0015, 0.00030, |x, y, f| {
        let hx = GX - 0.16 * (y - up(320.0)).max(0.0) - 0.18 * (up(332.0) - y).max(0.0); let mut d = slabbed(poly(vec2(f, y), &o), x, hx, 0.0030);
        for c in [545.0, 582.0, 620.0, 658.0, 695.0] { let q = vec3((x.abs() - GX - 0.0032) / 0.0110, (y - up(349.0)) / 0.0175, (f - fw(c)) / 0.0100); d = ss(d, (q.length() - 1.0) * 0.0100, 0.0016); }
        d * 0.8 }).pt(BLACK));
    if fine { for s in [-1.0f32, 1.0] { a.add(cup(s * (GX - 0.0002), 6.5 * U, 0.0012, (601.0, 328.0)).pt(BLACK)); } }
}
/// Carrying handle: two side walls with an open channel between them, sights inside. Below its window the roof of the housing, with the slot the charging hook slides in
/// and the folded arm of the second sight, which is screwed to a steel base on that roof.
fn carry(a: &mut Asm, fine: bool) {
    let (o, h) = (px(HANDLE, 5), px(HOLE, 5)); for s in [-1.0f32, 1.0] { a.add(plate(&o, std::slice::from_ref(&h), 0.0046, 0.0012).go(s * (CX - 0.0023), 0.0, 0.0).pt(BLACK)); a.add(cup(s * CX, 9.0 * U, 0.0014, (370.0, 277.0)).pt(STEEL)); a.add(cup(s * CX, 6.0 * U, 0.0012, (727.0, 253.0)).pt(BLACK)); }
    a.add(plate(&px(HANDLE_FLOOR, 3), &[px(HOLE, 5)], CX * 2.0 - 0.0060, 0.0008).pt(BLACK));
    a.add(hoop(0.0028, 0.0062, 0.0050, 0.0007, 16).fwd().go(0.0, SIGHT, SIGHT_F).pt(STEEL)); a.add(block(0.0130, 0.0070, 0.0080, 0.0008).go(0.0, SIGHT - 0.0085, SIGHT_F).pt(STEEL));
    a.add(block(0.0026, 0.0140, 0.0060, 0.0005).go(0.0, SIGHT - 0.0065, fw(712.0)).pt(STEEL)); a.add(block(0.0120, 0.0050, 0.0120, 0.0008).go(0.0, up(229.0), fw(712.0)).pt(STEEL));
    a.add(plate(&pts(&[(fw(400.0), up(285.0)), (fw(604.0), up(285.0)), (fw(604.0), up(282.4)), (fw(400.0), up(282.4))]), &[], 0.0088, 0.0).pt(RUBBER));
    a.add(plate(&px(ARM_BASE, 2), &[], 0.0170, 0.0008).pt(STEEL)); a.add(plate(&rrect(fw(613.0), up(272.0), 20.0 * U, 19.0 * U, 0.001, 2), &[], 0.0150, 0.0012).pt(STEEL)); a.add(plate(&px(ARM, 2), &[], 0.0086, 0.0010).pt(STEEL));
    if fine { a.add(turn(&[(0.0, 0.0), (0.0038, 0.0), (0.0038, 0.0014), (0.0012, 0.0020), (0.0, 0.0020)], 0.0003, 12).go(0.0, up(262.6), fw(613.0)).pt(STEEL)); a.add(rod(0.0030, 0.0190, 0.0006, 12).rz(-std::f32::consts::FRAC_PI_2).go(-0.0095, up(278.0), fw(698.0)).pt(STEEL));
        for s in [-1.0f32, 1.0] { a.add(block(0.0016, 0.0016, 200.0 * U, 0.0004).go(s * 0.0050, up(282.0), fw(502.0)).pt(BLACK)); } }
}
fn grip(a: &mut Asm, fine: bool) {
    let o = curve(GRIP, 3.5, 3); a.add(cast("burst grip", vec3(-0.0185, -0.072, fw(366.0)), vec3(0.0185, 0.053, fw(462.0)), 0.0014, 0.00028, |x, y, f| slabbed(poly(vec2(f, y), &o), x, 0.0152, 0.0095)).pt(BLACK));
    let n = if fine { 4 } else { 2 }; a.add(plate(&curve(BOW, 1.0, n), &[curve(BOW_HOLE, 1.0, n)], 0.0170, 0.0008).pt(STEEL));
    // selector: a flat lever on its pivot disc, off to the right of the trigger
    a.add(plate(&px(SELECTOR, 3), &[], 0.0030, 0.0008).go(0.0042, 0.0, 0.0).pt(STEEL)); a.add(rod(0.0062, 0.0130, 0.0008, 14).rz(-std::f32::consts::FRAC_PI_2).go(-0.0065, up(355.0), fw(505.0)).pt(STEEL));
}
/// Short barrel with its row of rings and the slotted flash hider.
fn barrel(a: &mut Asm, fine: bool) {
    let z = |p: f32| (p - 720.0) * U; let mut p = vec![(0.0, z(720.0)), (0.0110, z(720.0)), (0.0110, z(738.0)), (0.0130, z(738.5)), (0.0136, z(740.0)), (0.0136, z(750.0)), (0.0130, z(751.5)), (0.0098, z(757.0)), (0.0098, z(764.0))];
    for i in 0..7 { let c = 764.0 + 8.6 * i as f32; p.extend([(0.0080, z(c + 1.8)), (0.0080, z(c + 3.8)), (0.0096, z(c + 5.4)), (0.0096, z(c + 8.6))]); }
    p.extend([(0.0090, z(827.0)), (0.0090, z(837.5)), (0.0112, z(838.5)), (0.0112, z(842.0)), (0.0100, z(843.0)), (0.0100, z(844.5)), (0.0112, z(845.5)), (0.0112, z(849.0)), (0.0104, z(851.0)), (0.0106, z(890.3)), (0.0101, z(891.0)), (0.0066, z(891.0)), (0.0066, z(862.0)), (0.0, z(862.0))]);
    a.add(turn(&p, 0.0, if fine { 18 } else { 12 }).fwd().go(0.0, BORE, fw(720.0)).pt(STEEL)); a.add(rod(0.0064, 0.0010, 0.0, 12).fwd().go(0.0, BORE, fw(862.2)).pt(RUBBER));
    if fine { let e: Vec<Vec2> = (0..10).map(|i| { let t = i as f32 / 10.0 * std::f32::consts::TAU; vec2(fw(872.0) + t.cos() * 13.0 * U, t.sin() * 0.0022) }).collect();
        for i in 0..6 { a.add(patch(0.01072, &e).rz((i as f32 + 0.5) * std::f32::consts::FRAC_PI_3).go(0.0, BORE, 0.0).pt(RUBBER)); }
        a.add(rod(0.0032, 0.0050, 0.0008, 10).go(0.0, BORE - 0.0165, fw(745.0)).pt(STEEL)); }
}
/// Legs folded back along the handle: fork on the front pivot, six-sided collar, tube, flat foot at the rear.
fn bipod(a: &mut Asm, fine: bool) {
    for s in [-1.0f32, 1.0] { let x = s * (CX + 0.0072);
        a.add(rod(0.0062, 246.0 * U, 0.0, 12).fwd().go(x, up(291.0), fw(390.0)).pt(STEEL)); a.add(rod(0.0084, 16.0 * U, 0.0014, 6).fwd().go(x, up(291.0), fw(627.0)).pt(STEEL));
        a.add(plate(&px(FORK, 3), &[], 0.0084, 0.0020).go(x - s * 0.0010, 0.0, 0.0).pt(STEEL)); a.add(cup(x + s * 0.0032, 6.0 * U, 0.0022, (690.0, 285.0)).pt(STEEL));
        a.add(plate(&px(FOOT, 2), &[], 0.0130, 0.0020).go(x, 0.0, 0.0).pt(BLACK));
        if fine { for f in [598.0, 614.0] { a.add(turn(&[(0.0, 0.0), (0.0021, 0.0), (0.0015, 0.0010), (0.0, 0.0013)], 0.0, 8).rz(-s * std::f32::consts::FRAC_PI_2).go(x + s * 0.0060, up(291.0), fw(f)).pt(STEEL)); } } }
}
/// Dark block with a step along its upper half, one worn strip and the extractor claw at the rear.
fn bolt(a: &mut Asm, fine: bool) {
    let (y, r, f) = (up(301.0), fw(PORT.0 - 6.0), fw(PORT.1) - 0.0025); let c = (r + f) * 0.5; let l = f - r;
    a.add(plate(&rrect(c, y, l, 0.0210, 0.002, 2), &[], 0.0268, 0.0020).pt(STEEL)); if !fine { return }
    a.add(plate(&rrect(c, y + 0.0046, l, 0.0050, 0.001, 1), &[], 0.0282, 0.0008).pt(STEEL)); a.add(plate(&rrect(c + 0.0130, y - 0.0052, l - 0.0400, 0.0024, 0.0008, 1), &[], 0.0276, 0.0004).pt(BARE));
    a.add(plate(&px(CLAW, 2), &[], 0.0050, 0.0008).go(0.0124, 0.0, 0.0).pt(STEEL)); a.add(patch(0.01505, &px(CLAW_SLOT, 2)).pt(RUBBER));
}
fn magazine(a: &mut Asm, fine: bool) {
    a.add(plate(&px(MAG, 2), &[], 0.0225, 0.0022).pt(STEEL)); a.add(plate(&px(MAG_FLOOR, 2), &[], 0.0245, 0.0012).pt(STEEL)); if !fine { return }
    a.add(turn(&[(0.0, 0.0), (0.0048, 0.0), (0.0048, 0.0340), (0.0028, 0.0390), (0.0028, 0.0440), (0.0, 0.0540)], 0.0, 10).fwd().go(0.0, up(343.5), fw(233.0)).pt(BRASS)); // top cartridge, seen when the magazine is out
    for (c, b, t) in [(242.0, 481.0, 384.0), (264.0, 477.0, 392.0), (286.0, 472.0, 398.0)] { let w = 4.2; a.add(plate(&rnd(&[(fw(c - w), up(b), 3.8 * U), (fw(c + w), up(b), 3.8 * U), (fw(c + w), up(t), 3.8 * U), (fw(c - w), up(t), 3.8 * U)], 3), &[], 0.0231, 0.0003).pt(STEEL)); }
}

#[cfg(test)]
pub(super) mod tests {
    use super::super::tactical_shotgun::tests::{check, close, sheet};
    use super::*;
    #[test]
    #[ignore = "measures the finished gun, run by its maker"]
    fn burst_in_order() { check("burst", &lods(), &S); moving("burst", PARTS, groups().map(|(n, g)| (n, finish(g).0)).to_vec(), build().0.tris() as usize) }
    /// Every moving part has a mesh, a unit axis and its hand on it, and all groups together are the whole gun.
    pub fn moving(name: &str, l: &[Part], all: Vec<(&str, MeshData)>, whole: usize) {
        let near = |m: &MeshData, p: Vec3| m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let mut d = f32::MAX; for i in 0..=40 { for j in 0..=40 - i { let (u, v) = (i as f32 / 40.0, j as f32 / 40.0); d = d.min(p.distance(a + (b - a) * u + (c - a) * v)); } } d }).fold(f32::MAX, f32::min) * 1000.0;
        for p in l { let Some((_, g)) = all.iter().find(|x| x.0 == p.name) else { panic!("{name}: no mesh for {}", p.name) }; let far = p.hand.map_or(0.0, |h| near(g, h));
            println!("body-moves {name} {}: tris {} axis {:.3} hand off by {far:.1} mm", p.name, g.tris(), p.axis.length()); assert!(g.tris() > 0 && (p.axis.length() - 1.0).abs() < 1e-3 && far <= 5.0); }
        let sum: usize = all.iter().map(|x| x.1.tris() as usize).sum(); println!("body-moves {name}: groups {sum} tris, whole {whole} tris"); assert!((sum as f32 - whole as f32).abs() <= whole as f32 * 0.02);
    }
    /// `cargo test --release -p pal_gear --lib burst_picture -- --ignored`
    #[test]
    #[ignore = "writes shots/pal_gear/burst_rifle_*.png"]
    fn burst_picture() {
        for (n, g) in groups() { println!("body-part {n} {} tris", g.0.tris()) }
        for (n, f) in [("stock", stock as fn(&mut Asm, bool)), ("guard", handguard), ("carry", carry), ("barrel", barrel), ("bipod", bipod)] { let c = |k| { let mut a = Asm::default(); f(&mut a, k); a.0.tris() }; println!("body-part {n} plain {} fine {}", c(false), c(true)) }
        let m = build().0; sheet(&m, "burst_rifle_shape", 0.98);
        for (i, q) in lods().iter().enumerate().skip(1) { close(&q.0, &format!("burst_rifle_lod{i}"), &[(vec3(1.0, 0.15, -0.2), g(0.0, 0.05, 0.05), 3.4), (vec3(-0.6, 0.3, 1.0), g(0.0, 0.04, 0.0), 2.2)]); }
        let mut o = Asm::default(); for (n, q) in groups() { o.add(match PARTS.iter().find(|p| p.name == n) { Some(p) if p.motion == Motion::Turn => { let r = Quat::from_axis_angle(p.axis, p.travel); q.0.map(|v| { let w = p.pivot + r * (v.p() - p.pivot); v.pos = w.to_array(); }) } Some(p) => q.0.at(p.axis * p.travel * if n == "mag" { 0.6 } else { 1.0 }), None => q.0 }); }
        let o = finish(o).0; close(&o, "burst_rifle_moved", &[(vec3(1.0, 0.25, -0.25), g(0.0, 0.04, 0.05), 2.6), (vec3(-0.6, 0.5, 1.0), g(0.0, 0.04, 0.0), 2.3)]);
        close(&m, "burst_rifle_near", &[(vec3(1.0, 0.15, -0.25), g(0.0, 0.05, 0.12), 1.9), (vec3(0.7, 0.45, -1.0), g(0.0, 0.09, 0.30), 1.5), (vec3(0.25, 0.45, 1.0), g(0.0, 0.11, 0.05), 1.7), (vec3(-1.0, 0.2, 0.3), g(0.0, 0.05, -0.05), 2.6)]);
        close(&m, "burst_rifle_sight", &[(vec3(0.0, 0.0, 1.0), g(0.0, SIGHT, SIGHT_F), 0.45), (vec3(0.0, 0.10, 1.0), g(0.0, SIGHT, SIGHT_F), 0.60)]);
        close(&m, "burst_rifle_near2", &[(vec3(1.0, 0.1, 0.1), g(0.0, 0.06, -0.20), 1.2), (vec3(1.0, 0.4, 0.2), g(0.0, 0.10, 0.17), 0.9), (vec3(1.0, 0.0, -0.4), g(0.0, 0.02, 0.05), 1.0), (vec3(0.7, 0.2, 1.0), g(0.0, 0.05, -0.25), 1.2)]);
    }
}
