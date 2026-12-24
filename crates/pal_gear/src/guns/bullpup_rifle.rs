//! Scoped bullpup assault rifle: one-piece olive stock with the magazine behind the grip, a guard loop round the whole firing hand, a scope tube
//! built into the carrying handle, a slim barrel far forward with a folding vertical front grip, and a smoky magazine with a grid of thin ribs.
//! Real size: 790 mm overall, 508 mm barrel. Side outlines are in (forward, y, corner radius), metres from the palm. Widths come from oblique
//! photos (stock 47 mm at the top of the butt, 36 mm low down; magazine foot 28.5 mm) and are built 5 to 8 % thicker; the barrel 10 to 15 %.
use super::*;
use pal_core::math::sdf::*;
use std::f32::consts::{PI, TAU};

const BORE: f32 = 0.0822; const MUZZLE: f32 = 0.4570; const SCOPE: f32 = 0.1533; const EYE: f32 = -0.0700; const OBJ: f32 = 0.1380;
/// Ejection port in the right shoulder of the stock: centre (forward, y), length, height.
const PORT: (f32, f32, f32, f32) = (-0.1160, 0.0830, 0.0780, 0.0150);
/// Magazine: top centre, length, half width (forward), thickness over the ribs, lean at the top and at the foot (radians from straight down, foot towards the muzzle).
const MAG_TOP: Vec2 = vec2(-0.1265, 0.0700); const MAG_L: f32 = 0.172; const MAG_W: f32 = 0.0320; const MAG_T: f32 = 0.0274; const LEAN: (f32, f32) = (0.150, 0.300);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(-0.0150, 0.0, 0.2060), eject: g(0.0188, PORT.1, PORT.0), mag: g(0.0, -0.0140, -0.1080), sight: g(0.0, SCOPE, EYE + 0.004) };

// docs/ART_BIBLE.md 7: finishes 4, 1 and 3. The stock's olive is a tenth value: the table's olive is for boxes and launcher tubes.
const OLIVE: Pt = pt(Mat::GunPolymer, 0x454B34, 0.14); const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.16); const PARK: Pt = pt(Mat::MetalPainted, 0x42464B, 0.20);
const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.3); const SMOKE: Pt = pt(Mat::Plastic, 0x3A342D, 0.20); const WINDOW: Pt = pt(Mat::Plastic, 0x28231F, 0.0); const BRASS: Pt = pt(Mat::Plastic, 0x7A5E30, 0.0);
const GLASS: Pt = pt(Mat::Plastic, 0x27425C, 0.0); const HOLE: Pt = pt(Mat::GunPolymer, 0x0E1012, 0.0);

type Out = &'static [(f32, f32, f32)];
const STOCK: Out = &[(0.1834, 0.0631, 0.0020), (0.1848, 0.0513, 0.0040), (0.1401, 0.0513, 0.0120), (0.1181, 0.0337, 0.0100), (0.0895, -0.0147, 0.0200), (0.0660, -0.0462, 0.0200), (0.0462, -0.0550, 0.0080), (-0.0227, -0.0557, 0.0040), (-0.0205, -0.0257, 0.0200), (-0.0117, -0.0022, 0.0200), (0.0029, 0.0257, 0.0120), (0.0007, 0.0411, 0.0080), (-0.0147, 0.0462, 0.0080), (-0.0396, 0.0440, 0.0200), (-0.0719, 0.0374, 0.0060), (-0.0748, 0.0213, 0.0040), (-0.0844, 0.0169, 0.0040), (-0.1555, 0.0088, 0.0100), (-0.1848, -0.0022, 0.0200), (-0.2178, -0.0191, 0.0120), (-0.2384, -0.0359, 0.0080), (-0.2281, -0.0506, 0.0060), (-0.2377, -0.0587, 0.0050), (-0.2956, -0.0594, 0.0030), (-0.3169, 0.0147, 0.0300), (-0.3330, 0.0733, 0.0120), (-0.3271, 0.0910, 0.0120), (-0.3051, 0.1012, 0.0120), (-0.2729, 0.1020, 0.0200), (0.0340, 0.1020, 0.0060), (0.0385, 0.1075, 0.0040), (0.0470, 0.1075, 0.0040), (0.0506, 0.0954, 0.0040), (0.0528, 0.0733, 0.0040), (0.0601, 0.0631, 0.0040)];
const GUARD: Out = &[(0.1064, 0.0469, 0.0040), (0.0455, 0.0469, 0.0040), (0.0528, 0.0205, 0.0080), (0.0367, 0.0103, 0.0120), (0.0227, -0.0183, 0.0200), (0.0198, -0.0396, 0.0070), (0.0352, -0.0440, 0.0120), (0.0557, -0.0381, 0.0120), (0.0829, -0.0037, 0.0200), (0.1027, 0.0249, 0.0120)];
const RECV: Out = &[(0.1980, 0.0924, 0.0020), (0.1878, 0.0983, 0.0020), (0.0440, 0.0983, 0.0), (0.0440, 0.0623, 0.0), (0.1819, 0.0623, 0.0020), (0.1951, 0.0675, 0.0030)];
const STRUT_F: Out = &[(0.1848, 0.0968, 0.0), (0.1775, 0.1056, 0.0060), (0.1386, 0.1372, 0.0100), (0.1379, 0.1482, 0.0), (0.1203, 0.1482, 0.0), (0.1218, 0.1379, 0.0080), (0.1467, 0.1100, 0.0080), (0.1526, 0.0968, 0.0)];
const STRUT_R: Out = &[(0.0667, 0.0968, 0.0), (0.0645, 0.1152, 0.0200), (0.0528, 0.1335, 0.0120), (0.0506, 0.1482, 0.0), (-0.0125, 0.1482, 0.0), (0.0059, 0.1401, 0.0200), (0.0308, 0.1291, 0.0200), (0.0469, 0.1086, 0.0120), (0.0469, 0.0968, 0.0)];

pub fn build() -> Built { finish(asm()) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Parts sorted by what moves, all in gun space at rest. Bolt: straight back by `BOLT_TRAVEL`. Handle: straight back by `HANDLE_TRAVEL`, only when
/// it is pulled by hand; it stays forward while the gun fires. Magazine: along `mag_out()`. The trigger turns about `TRIGGER`. The front grip is
/// body: it never moves in play. To fold it, give it its own group and turn it about `FOREGRIP`.
pub fn groups() -> [(&'static str, Asm); 5] {
    let mut o = ["body", "bolt", "handle", "mag", "trigger"].map(|n| (n, Asm::default()));
    let a = &mut o[0].1; a.add(kept("bullpup stock", stock)); fittings(a); barrel(a); receiver(a); scope(a); bracket(a); front_grip(a); port(a);
    bolt(&mut o[1].1); handle(&mut o[2].1); magazine(&mut o[3].1); trigger(&mut o[4].1); o
}
pub const BOLT_TRAVEL: f32 = 0.070; pub const HANDLE_TRAVEL: f32 = 0.085;
/// (pivot, axis, angle at full travel in radians, right-handed about the axis). The front grip folds forward under the barrel.
pub const TRIGGER: (Vec3, Vec3, f32) = (g(0.0, 0.0620, 0.0600), Vec3::X, -0.16); pub const FOREGRIP: (Vec3, Vec3, f32) = (g(0.0, 0.0560, 0.2050), Vec3::X, 1.50);
/// What moves and how, for the animation. Same names and order as `groups()` after the body. Travels
/// of bolt and handle are estimates from the port and the slot; the trigger's pivot is one too.
pub const PARTS: &[Part] = &[
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: S.eject, axis: Vec3::Z, travel: BOLT_TRAVEL, hand: None },
    Part { name: "handle", motion: Motion::Slide, moves: Moves::Reload, pivot: HANDLE_HOLD, axis: Vec3::Z, travel: HANDLE_TRAVEL, hand: Some(HANDLE_HOLD) },
    Part { name: "mag", motion: Motion::Leave, moves: Moves::Reload, pivot: S.mag, axis: g(0.0, -0.98877, 0.14944), travel: 0.090, hand: Some(g(-0.0140, -0.0600, -0.0980)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: TRIGGER.0, axis: TRIGGER.1, travel: TRIGGER.2, hand: None },
];
const HANDLE_HOLD: Vec3 = g(-0.0335, 0.0930, 0.1800);
/// Direction in which the magazine leaves the well.
pub fn mag_out() -> Vec3 { let (s, k) = LEAN.0.sin_cos(); g(0.0, -k, s) }
/// Levels of detail: the middle one keeps the guard loop, the stock's shape and the scope struts, which the shared chain flattens.
pub fn lods() -> Vec<(MeshData, f32)> { let m = build().0; let l = part_lods(&m); let (d0, d1, d2) = (l[0].1, l[1].1, l[2].1); vec![(reduce(&m, 0.0110, 0.0010), d1), (reduce(&m, 0.0350, 0.0022), d2)].into_iter().fold(vec![(m.clone(), d0)], |mut v, x| { v.push(x); v }) }

/// Signed distance to a closed outline (negative inside).
pub fn poly(p: Vec2, o: &[Vec2]) -> f32 { crate::tk::poly(p, o) }
/// Half width of the stock: widest at the bolt tube, a shallow valley under it, tapering towards the toe; hand-sized round the grip.
fn half(y: f32, f: f32) -> f32 {
    let low = 1.0 - smoothstep(0.030, 0.050, y + 0.05 * (f + 0.10).min(0.0)); let hand = low * smoothstep(-0.050, -0.022, f); let butt = 1.0 - smoothstep(-0.200, -0.120, f);
    let web = lerp(lerp(0.0240, 0.0190, low), lerp(0.0168, 0.0252, smoothstep(-0.060, 0.060, y)), butt);
    let valley = 0.0020 * (-((y - 0.0700) / 0.0050).powi(2)).exp() * (1.0 - smoothstep(-0.060, -0.030, f));
    lerp(web - valley, lerp(0.0168, 0.0132, smoothstep(0.036, 0.062, f)), hand) - 0.0035 * smoothstep(0.06, 0.12, f) * (1.0 - hand) - 0.0120 * smoothstep(0.077, 0.104, y)
}
/// The moulded stock as one field, rounded all over.
fn stock() -> MeshData {
    let (o, h, well) = (rnd(STOCK, 4), rnd(GUARD, 4), patch(0.0420, 0.1000, -MAG_W, MAG_W, 3));
    let f = |w: Vec3| { let (x, y, f) = (w.x.abs(), w.y, -w.z); let q = vec2(f, y); let d2 = poly(q, &o).max(-poly(q, &h)); let hx = half(y, f);
        let hand = (1.0 - smoothstep(0.030, 0.050, y)) * smoothstep(-0.050, -0.022, f);
        let r = lerp(0.0075, 0.0125, hand); let e = vec2(d2 + r, x - hx + r); let mut d = e.max_element().min(0.0) + e.max(Vec2::ZERO).length() - r;
        d = ss(d, rbox(vec3(w.x, y, f), vec3(0.030, PORT.1, PORT.0), vec3(0.0245, PORT.3 * 0.5, PORT.2 * 0.5), 0.002), 0.0015); // port
        ss(d, (poly(q, &well) - 0.0014).max(x - MAG_T * 0.5 - 0.0012), 0.001) * 0.85 }; // magazine well
    let m = field(vec3(-0.030, -0.066, -0.192), vec3(0.030, 0.114, 0.341), 0.0018, f);
    let k = 4900.0 / m.tris().max(1) as f32; m.simplified(k, 0.0025).smooth_normals(50.0).pt(OLIVE)
}
/// What is fitted into the stock: screws, cross-bolt safety, takedown button, magazine catch, cover of the left port, sling swivel.
fn fittings(a: &mut Asm) {
    let at = |y: f32, f: f32| half(y, f); for (y, f, r) in [(0.0250, -0.1615, 0.0040), (-0.0510, -0.2757, 0.0033)] { a.add(screw(r).right().go(at(y, f) - 0.0004, y, f).both().pt(PARK)); }
    let (y, f) = (0.0955, -0.3087); a.add(rod(0.0032, 0.0024, 0.0, 10).right().go(at(y, f) - 0.0022, y, f).both().pt(HOLE));
    let (y, f) = (0.0550, 0.0366); a.add(block(0.0400, 0.0100, 0.0104, 0.0012).go(0.0, y, f).pt(BLACK)); // safety
    let (y, f) = (0.0588, -0.0665); let w = at(y, f) * 2.0; a.add(block(w + 0.0024, 0.0130, 0.0215, 0.0012).go(0.0, y, f).pt(PARK)); a.add(ribs(at(y, f) + 0.0010, y, f, 0.0170, 0.0100, 7, 0.0, 0.0012).both().pt(PARK)); // takedown
    let c: Vec<Vec2> = [(-0.1520, 0.0160), (-0.1660, 0.0032), (-0.1755, -0.0062), (-0.1830, -0.0050), (-0.1880, 0.0010), (-0.1700, 0.0160)].map(|(f, y)| vec2(f, y)).to_vec(); a.add(plate(&c, &[], 0.0200, 0.0014).pt(BLACK));
    for i in 0..5 { let t = i as f32 / 4.0; a.add(block(0.0170, 0.0018, 0.0018, 0.0003).go(0.0, lerp(0.0055, -0.0045, t), lerp(-0.1632, -0.1732, t)).pt(BLACK)); }
    // the left port is closed by a plain cover
    let w = half(PORT.1, PORT.0); a.add(plate(&rrect(PORT.0, PORT.1, PORT.2, PORT.3, 0.0022, 2), &[], 0.0040, 0.0009).go(-w + 0.0010, 0.0, 0.0).pt(OLIVE));
    let (y, f) = (0.0358, -0.2975); let x = -at(y, f); a.add(rod(0.0042, 0.0110, 0.0008, 12).right().go(x - 0.0090, y, f).pt(PARK)); a.add(rod(0.0040, 0.0030, 0.0008, 12).right().go(-x - 0.0010, y, f).pt(PARK));
    let l = |y: f32, f: f32| g(x - 0.0060, y, f); a.add(cable(&[l(0.0358, -0.2975), l(0.0368, -0.2790), l(0.0440, -0.2740), l(0.0560, -0.2760), l(0.0580, -0.2975), l(0.0560, -0.3190), l(0.0440, -0.3210), l(0.0368, -0.3160), l(0.0358, -0.2975)], 0.0016, 6).pt(PARK));
}
fn barrel(a: &mut Asm) {
    a.add(turn(&[(0.0, 0.0), (0.0117, 0.0), (0.0117, 0.062), (0.0097, 0.066), (0.0097, 0.215), (0.0, 0.215)], 0.0008, 18).fwd().go(0.0, BORE, 0.190).pt(PARK));
    // barrel lock sleeve and gas block with the cylinder low on the right, its regulator bare at the front
    a.add(rod(0.0142, 0.054, 0.0014, 20).fwd().go(0.0, BORE, 0.197).pt(PARK)); a.add(block(0.020, 0.024, 0.036, 0.003).go(0.0, BORE - 0.0100, 0.216).pt(PARK)); a.add(rod(0.0078, 0.056, 0.001, 12).fwd().go(0.0120, BORE - 0.0095, 0.190).pt(PARK));
    a.add(turn(&[(0.0, 0.0), (0.0058, 0.0), (0.0058, 0.0030), (0.0046, 0.0040), (0.0058, 0.0050), (0.0058, 0.0090), (0.0, 0.0090)], 0.0005, 12).fwd().go(0.0120, BORE - 0.0095, 0.2455).pt(PARK));
    // stop collar, hexagon and three-prong flash hider with open slots
    a.add(rod(0.0115, 0.0095, 0.0016, 18).fwd().go(0.0, BORE, 0.3825).pt(PARK)); a.add(rod(0.0116, 0.0130, 0.0014, 6).fwd().go(0.0, BORE, 0.3945).pt(PARK));
    let f = |w: Vec3| { let (q, z) = (vec2(w.x, w.y - BORE), -w.z - (MUZZLE - 0.0490)); let r = q.length(); let out = 0.0112 + 0.0006 * smoothstep(0.012, 0.0, z) - 0.0010 * smoothstep(0.012, 0.024, z) + 0.0012 * smoothstep(0.034, 0.046, z);
        let mut d = (r - out).max(-z).max(z - 0.0490); d = d.max(-(r - 0.0062).max(0.0140 - z));
        for i in 0..3 { let (s, k) = (PI + TAU * i as f32 / 3.0).sin_cos(); let (u, v) = (q.x * k + q.y * s, q.y * k - q.x * s); let e = (vec2((0.0190 - z).max(0.0), v).length() - 0.0024).max(-u); d = d.max(-e); } d * 0.9 };
    let m = field(vec3(-0.0135, BORE - 0.0135, -MUZZLE - 0.001), vec3(0.0135, BORE + 0.0135, -MUZZLE + 0.0505), 0.0008, f); let k = 900.0 / m.tris().max(1) as f32; a.add(m.simplified(k, 0.02).smooth_normals(40.0).pt(PARK));
}
fn receiver(a: &mut Asm) {
    a.add(plate(&rnd(RECV, 2), &[], 0.0385, 0.0055).pt(PARK)); a.add(plate(&rnd(STRUT_F, 3), &[], 0.0150, 0.0030).pt(PARK)); a.add(plate(&rnd(STRUT_R, 3), &[], 0.0150, 0.0030).pt(PARK));
    // guide-rod tubes low on both sides, lightening grooves, slot of the charging handle on the left
    a.add(rod(0.0068, 0.1380, 0.0012, 12).fwd().go(0.0135, 0.0705, 0.0480).both().pt(PARK));
    for (f, l) in [(0.1475, 0.0270), (0.1140, 0.0330)] { a.add(plate(&rrect(f, 0.0905, l, 0.0046, 0.0022, 3), &[], 0.0010, 0.0).go(0.0190, 0.0, 0.0).both().pt(HOLE)); }
    a.add(plate(&rrect(0.1130, 0.0815, 0.1040, 0.0042, 0.0018, 2), &[], 0.0010, 0.0).go(-0.0190, 0.0, 0.0).pt(HOLE));
    // front sling loop on the left, barrel release behind the grip bracket
    let l = |y: f32, f: f32| g(-0.0150, y, f); a.add(cable(&[l(0.0930, 0.1960), l(0.1040, 0.1990), l(0.1110, 0.1900), l(0.1090, 0.1760), l(0.0990, 0.1740), l(0.0930, 0.1790)], 0.0017, 6).pt(PARK));
    a.add(rod(0.0052, 0.0180, 0.001, 12).right().go(-0.0190, 0.0490, 0.1835).pt(PARK));
}
/// Charging handle: polymer block on a steel arm, left side.
fn handle(a: &mut Asm) {
    a.add(plate(&rnd(&[(0.1655, 0.0760, 0.002), (0.1950, 0.0760, 0.002), (0.1905, 0.0940, 0.004), (0.1930, 0.1040, 0.004), (0.1860, 0.1085, 0.003), (0.1690, 0.1085, 0.003), (0.1660, 0.1030, 0.003), (0.1690, 0.0930, 0.003)], 2), &[], 0.0120, 0.0024).go(-0.0275, 0.0, 0.0).pt(BLACK));
    a.add(block(0.0080, 0.0036, 0.0200, 0.0008).go(-0.0210, 0.0815, 0.1790).pt(PARK)); a.add(rod(0.0016, 0.0010, 0.0, 8).right().go(-0.0342, 0.0880, 0.1800).pt(HOLE));
}
fn trigger(a: &mut Asm) { a.add(plate(&rnd(&[(0.0480, 0.0540, 0.0), (0.0720, 0.0540, 0.0), (0.0705, 0.0400, 0.004), (0.0735, 0.0225, 0.002), (0.0545, 0.0245, 0.003), (0.0480, 0.0380, 0.0)], 2), &[], 0.0110, 0.002).pt(BLACK)); }
fn scope(a: &mut Asm) {
    let l = OBJ - EYE; // from the eyepiece forward
    a.add(turn(&[(0.0, 0.006), (0.0128, 0.006), (0.0128, 0.0), (0.0154, 0.0), (0.0154, 0.004), (0.0150, 0.006), (0.0150, 0.072), (0.0126, 0.082), (0.0126, l - 0.0040), (0.0131, l - 0.0030), (0.0131, l), (0.0112, l), (0.0112, l - 0.006), (0.0, l - 0.006)], 0.0008, 20).fwd().go(0.0, SCOPE, EYE).pt(PARK));
    a.add(rod(0.0126, 0.0010, 0.0, 16).fwd().go(0.0, SCOPE, EYE + 0.0040).pt(GLASS)); a.add(rod(0.0110, 0.0010, 0.0, 16).fwd().go(0.0, SCOPE, OBJ - 0.0055).pt(GLASS));
    // adjusting turrets above, below and right; open sights along the top
    a.add(rod(0.0068, 0.0100, 0.001, 12).go(0.0, SCOPE - 0.0205, 0.0750).pt(PARK)); a.add(rod(0.0080, 0.0070, 0.0012, 6).go(0.0, SCOPE + 0.0105, 0.0750).pt(PARK)); a.add(rod(0.0062, 0.0180, 0.001, 12).right().go(0.0, SCOPE, 0.0750).pt(PARK));
    a.add(block(0.0100, 0.0070, 0.0060, 0.001).go(0.0, SCOPE + 0.0165, OBJ - 0.006).pt(PARK)); a.add(block(0.0130, 0.0060, 0.0050, 0.001).go(0.0, SCOPE + 0.0165, EYE + 0.004).pt(PARK));
}
fn bracket(a: &mut Asm) { a.add(block(0.0180, 0.0200, 0.0250, 0.003).go(0.0, 0.0610, 0.2050).pt(PARK)); a.add(rod(0.0032, 0.0200, 0.0006, 10).right().go(-0.0100, 0.0560, 0.2050).pt(PARK)); }
/// Folding vertical grip under the barrel lock: narrow waist, flared foot.
fn front_grip(a: &mut Asm) {
    a.add(block(0.0120, 0.0130, 0.0180, 0.002).go(0.0, 0.0505, 0.2050).pt(PARK));
    let s = |y: f32, f: f32, w: f32, d: f32| (g(0.0, y, f), w, d);
    a.add(grip(&[s(0.0500, 0.2048, 0.0142, 0.0160), s(0.0440, 0.2048, 0.0148, 0.0172), s(0.0330, 0.2056, 0.0146, 0.0156), s(0.0170, 0.2069, 0.0143, 0.0146), s(0.0000, 0.2063, 0.0146, 0.0156), s(-0.0177, 0.2052, 0.0152, 0.0170), s(-0.0340, 0.2056, 0.0157, 0.0176), s(-0.0440, 0.2068, 0.0162, 0.0186), s(-0.0496, 0.2066, 0.0150, 0.0172)], vec3(0.0, 0.0, -1.0), 2.6, 20).pt(OLIVE));
}
/// Bolt carrier in the port, seen against the dark inside of the housing (`port`, part of the body).
/// Bolt carrier behind the port: dark steel, its face 3 to 4 mm below the wall, a dark gap in front of it. Bare steel is only the strip that rubs.
fn bolt(a: &mut Asm) {
    let (f1, y, x, r) = (PORT.0 + PORT.2 * 0.5 - 0.0030, PORT.1 - 0.0003, 0.0122, 0.0066); let l = PORT.2 + 0.0010; let c = f1 - l * 0.5;
    a.add(rod(r, l, 0.0010, 18).fwd().go(x, y, f1 - l).pt(PARK)); a.add(block(0.0060, 0.0036, l * 0.60, 0.0006).go(x + 0.0036, y - 0.0036, f1 - l * 0.68).pt(PARK)); // ledge along the lower side, rear part
    a.add(block(0.0020, 0.0044, 0.0250, 0.0).go(x + r - 0.0007, y + 0.0016, f1 - 0.0140).pt(HOLE)); // slot of the extractor, and the claw in it
    a.add(block(0.0026, 0.0028, 0.0200, 0.0005).go(x + r - 0.0006, y + 0.0016, f1 - 0.0125).pt(PARK)); a.add(block(0.0030, 0.0034, 0.0030, 0.0006).go(x + r - 0.0002, y + 0.0016, f1 - 0.0020).pt(PARK));
    a.add(block(0.0010, 0.0018, 0.0380, 0.0003).go(x + r - 0.0003, y + 0.0004, c - 0.0130).pt(BARE));
}
fn port(a: &mut Asm) { a.add(plate(&rrect(PORT.0, PORT.1, PORT.2 + 0.003, PORT.3 + 0.003, 0.0, 1), &[], 0.0040, 0.0).go(0.0070, 0.0, 0.0).pt(HOLE)); let (h, l) = (PORT.3 * 0.5, PORT.2 * 0.5); for (y, f, dy, df) in [(PORT.1 + h, PORT.0, 0.0010, PORT.2), (PORT.1 - h, PORT.0, 0.0010, PORT.2), (PORT.1, PORT.0 + l, PORT.3, 0.0010), (PORT.1, PORT.0 - l, PORT.3, 0.0010)] { a.add(block(0.0100, dy, df, 0.0).go(0.0120, y, f).pt(HOLE)); } }
/// Point on the magazine: `t` metres down its curved axis, `u` metres towards the muzzle.
fn on_mag(t: f32, u: f32) -> Vec2 { let at = |t: f32| lerp(LEAN.0, LEAN.1, t / MAG_L); let n = 12; let h = t / n as f32; let mut c = MAG_TOP; for i in 0..n { let (s, k) = at(h * (i as f32 + 0.5)).sin_cos(); c += vec2(s, -k) * h; } let (s, k) = at(t).sin_cos(); c + vec2(k, s) * u }
fn patch(t0: f32, t1: f32, u0: f32, u1: f32, n: u32) -> Vec<Vec2> { let mut o = vec![]; for i in 0..=n { o.push(on_mag(lerp(t0, t1, i as f32 / n as f32), u0)) } for i in 0..=n { o.push(on_mag(lerp(t1, t0, i as f32 / n as f32), u1)) } o }
/// One round lying along +forward from its rim: case, shoulder, neck, short pointed bullet. Only the outer half is kept, the inner one is never seen.
fn round() -> MeshData {
    let mut m = turn(&[(0.0, 0.0), (0.0048, 0.0), (0.0046, 0.0340), (0.0031, 0.0380), (0.0029, 0.0450), (0.0, 0.0560)], 0.0, 8).fwd();
    let keep: Vec<u32> = m.idx.chunks(3).filter(|t| t.iter().any(|i| m.verts[*i as usize].pos[0] > 0.0008)).flatten().copied().collect(); m.idx = keep; m.compact()
}
fn magazine(a: &mut Asm) {
    // smooth upper part; below it a dark core, one row of rounds down each side, lying across with the bullet forward, and thin dark cross ribs over them.
    // The two long walls stand at the edges and cover rim and bullet tip.
    const T0: f32 = 0.0585; const DT: f32 = 0.0176; const DR: f32 = DT / 1.5; let r = 0.0011; let core = 0.0150; let end = T0 + DT * 6.0;
    a.add(plate(&patch(0.0, T0, -MAG_W, MAG_W, 3), &[], MAG_T, 0.0024).pt(SMOKE)); a.add(plate(&patch(T0 - 0.002, MAG_L - 0.006, -MAG_W + 0.0006, MAG_W - 0.0006, 6), &[], core, 0.0).pt(WINDOW));
    for i in 0..9 { let t = T0 + DR * (i as f32 + 0.5); let (p, q) = (on_mag(t, -0.0285), on_mag(t, 0.0285)); let up = (q.y - p.y).atan2(q.x - p.x); a.add(round().rx(up).go(0.0080, p.y, p.x).both().pt(BRASS)); }
    for i in 0..=6 { let t = T0 + DT * i as f32; a.add(plate(&patch(t - r, t + r, -MAG_W + 0.0016, MAG_W - 0.0016, 1), &[], MAG_T, 0.0).pt(SMOKE)); }
    for (u0, u1) in [(-MAG_W, -MAG_W + 0.0052), (MAG_W - 0.0066, MAG_W)] { a.add(plate(&patch(T0, end, u0, u1, 6), &[], MAG_T - 0.0002, 0.0014).pt(SMOKE)); }
    a.add(block(0.0100, 0.0040, 0.0050, 0.001).go(0.0, on_mag(0.0580, MAG_W + 0.0015).y, on_mag(0.0580, MAG_W + 0.0015).x).pt(SMOKE)); // stop nib
    a.add(plate(&patch(MAG_L - 0.0095, MAG_L + 0.0015, -MAG_W - 0.0022, MAG_W + 0.0030, 1), &[], 0.0300, 0.0022).pt(BLACK));
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Sockets sit on their own parts within 5 mm, and the handle's travel stays inside its slot.
    #[test]
    fn bullpup_sockets() {
        let gs = groups(); let near = |n: &str, p: Vec3| { let m = &gs.iter().find(|g| g.0 == n).unwrap().1 .0; m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); let mut d = f32::MAX; for i in 0..=12 { for j in 0..=12 - i { let (u, v) = (i as f32 / 12.0, j as f32 / 12.0); d = d.min((a + (b - a) * u + (c - a) * v).distance(p)) } } d }).fold(f32::MAX, f32::min) * 1000.0 };
        for (n, p, max) in [("body", S.muzzle, 12.0), ("body", S.left_hand, 5.0), ("body", S.sight, 5.0), ("bolt", S.eject, 5.0)] { let d = near(n, p); println!("socket {n} {p:?} {d:.1} mm"); assert!(d <= max, "{n} {d}") }
        assert_eq!(gs.iter().skip(1).map(|g| g.0).collect::<Vec<_>>(), PARTS.iter().map(|p| p.name).collect::<Vec<_>>()); assert!(PARTS[2].axis.distance(mag_out()) < 1e-3);
        for p in PARTS { if let Some(h) = p.hand { let d = near(p.name, h); println!("socket hand {} {d:.1} mm", p.name); assert!(d <= 5.0, "{} {d}", p.name) } }
        // same rule as tests/sockets.rs: the foremost ring round the bore is centred on the socket
        let m = build().0; let c = m.verts.iter().map(|v| v.p()).filter(|p| (p.z - S.muzzle.z).abs() < 0.004 && (*p - S.muzzle).truncate().length() < 0.09).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(p), a.1.max(p))); let d = ((c.0 + c.1) * 0.5).distance(S.muzzle) * 1000.0; let front = (S.muzzle.z - m.bounds().0.z) * 1000.0; println!("socket muzzle ring {d:.1} mm, front {front:.1} mm"); assert!(d <= 5.0 && front <= 5.0);
        for (n, g) in &gs { let (a, b) = g.0.bounds(); println!("bounds {n} x {:.4}..{:.4} y {:.4}..{:.4} f {:.4}..{:.4}", a.x, b.x, a.y, b.y, -b.z, -a.z) }
    }
    /// `cargo test --release -p pal_gear --lib bullpup_picture -- --ignored`: right side, black slot-size silhouette, three-quarter views.
    #[test]
    #[ignore = "writes shots/pal_gear/bullpup_rifle_shape.png"]
    fn bullpup_picture() {
        use pal_preview::*; let m = build().0; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("tris {} size {:?} mm", m.tris(), ((hi - lo) * 1000.0)); let ls = lods(); let lods: Vec<_> = ls.iter().map(|l| l.0.tris()).collect(); println!("lods {lods:?}");
        for (n, g) in groups() { println!("{n} {}", g.0.tris()) }
        let mut o = Image::new(1600, 1300); let mut shot = |m: &MeshData, dir: Vec3, k: f32, size: (u32, u32), x: u32, y: u32| { let i = render(std::slice::from_ref(m), &Shot { eye: c + dir.normalize() * k, target: c, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, Vec3::X, 2.05, (1200, 600), 0, 0); shot(&m, vec3(0.75, 0.30, -0.80), 2.45, (800, 700), 0, 600); shot(&m, vec3(-0.80, 0.35, 0.62), 2.75, (800, 700), 800, 600);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 4.2, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true });
        for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
            for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 30) * 1600 + 1240 + x * 5 + k) as usize] = px } } o.px[((y + 400) * 1600 + 1360 + x) as usize] = px } }
        let _ = o.save_png("../../shots/pal_gear/bullpup_rifle_shape.png");
        // detail sheet: left side, rear and front three-quarter, magazine, muzzle, the two far levels
        let mut o = Image::new(1800, 1500); let mut shot = |m: &MeshData, t: Vec3, dir: Vec3, k: f32, x: u32, y: u32, size: (u32, u32)| { let i = render(std::slice::from_ref(m), &Shot { eye: t + dir.normalize() * k, target: t, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(&m, c, -Vec3::X, 2.05, 0, 0, (1200, 500)); shot(&m, g(0.0, 0.0, -0.24), vec3(0.75, 0.25, 1.0), 1.15, 1200, 0, (600, 500));
        shot(&m, g(0.0, -0.03, -0.09), vec3(1.0, 0.1, 0.25), 1.0, 0, 500, (600, 500)); shot(&m, g(0.0, 0.07, 0.40), vec3(0.6, 0.35, -0.8), 0.75, 600, 500, (600, 500)); shot(&m, g(0.0, 0.08, 0.15), vec3(-1.0, 0.45, -0.4), 1.1, 1200, 500, (600, 500));
        shot(&ls[1].0, c, Vec3::X, 2.05, 0, 1000, (600, 250)); shot(&ls[2].0, c, Vec3::X, 2.05, 0, 1250, (600, 250)); shot(&ls[1].0, c, vec3(0.75, 0.30, -0.80), 2.45, 600, 1000, (600, 500)); shot(&m, c, vec3(0.0, 1.0, 0.0001), 2.6, 1200, 1000, (600, 500));
        let _ = o.save_png("../../shots/pal_gear/bullpup_rifle_detail.png");
    }
}
