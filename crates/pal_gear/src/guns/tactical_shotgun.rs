//! Semi-automatic 12 gauge fighting shotgun: slim sloped receiver with a short rail and a ring sight, full-length magazine tube clamped under the barrel,
//! gas housing with two short piston cylinders in front of a black fore-end, pistol grip, and a telescoping stock pulled right out on its bare tube.
//! Real size: 1010 mm overall, 470 mm barrel. Side outlines are in millimetres (forward, y, corner radius) from the palm.
use super::*;
use pal_core::math::sdf::*;

const BORE: f32 = 0.0880; const MUZZLE: f32 = 0.6910; const TUBE: f32 = 0.0575; const SIGHT: f32 = 0.1185; const SIGHT_F: f32 = 0.0620; const UNDER: f32 = 0.0375;
/// Half width of the receiver.
const HX: f32 = 0.0200;
/// Ejection port in the right shoulder (forward, y, length, height) and the handle slot behind it (rear end, y, height).
const PORT: (f32, f32, f32, f32) = (0.1845, 0.0900, 0.0730, 0.0240); const SLOT: (f32, f32, f32) = (0.0890, 0.0822, 0.0084);
/// Charging handle axis (forward, y).
const HANDLE: (f32, f32) = (0.1950, 0.0822);
pub const S: Sockets = Sockets { muzzle: g(0.0, BORE, MUZZLE), left_hand: g(0.0, UNDER, 0.3100), eject: g(0.0118, 0.0900, PORT.0), mag: g(0.0, 0.0470, 0.1700), sight: g(0.0, SIGHT, SIGHT_F) };

// Shared finishes of docs/ART_BIBLE.md section 7: dark steel, black polymer, bare steel only for the worn edge of the bolt, rubber, brass.
const ANOD: Pt = pt(Mat::MetalPainted, 0x42464B, 0.16); const BLACK: Pt = pt(Mat::GunPolymer, 0x303235, 0.14); const PARK: Pt = ANOD; const BARE: Pt = pt(Mat::MetalBare, 0x7C7F82, 0.30); const RUBBER: Pt = pt(Mat::Rubber, 0x282A2C, 0.0);
/// Finish 10, shotgun shells only. The red ring of the safety button is paint and comes with the baked texture.
const HULL: Pt = pt(Mat::Plastic, 0x9A2A24, 0.0); const BRASS: Pt = pt(Mat::MetalBare, 0xB08A4A, 0.0); const MARK: Pt = BARE;

type Out = &'static [(f32, f32, f32)];
const RECV: Out = &[(-28.0, 50.5, 1.0), (-12.0, 66.0, 3.0), (-3.0, 81.0, 4.0), (20.0, 90.5, 6.0), (44.0, 104.0, 6.0), (260.0, 104.0, 0.0), (260.0, 46.0, 0.0), (27.0, 46.0, 1.0), (26.0, 50.5, 1.0)];
const GRIP: Out = &[(-29.0, 52.0, 0.0), (-39.0, 41.0, 6.0), (-44.5, 32.0, 5.0), (-43.5, 24.5, 3.0), (-33.0, 26.5, 6.0), (-22.0, 20.0, 8.0), (-17.5, 9.0, 10.0), (-23.0, -5.0, 20.0), (-39.0, -36.0, 20.0), (-47.0, -50.0, 5.0), (-44.0, -55.5, 4.0), (-20.0, -59.0, 10.0), (10.0, -66.5, 5.0), (18.5, -65.5, 4.0), (16.5, -58.0, 5.0), (9.5, -51.0, 8.0), (14.5, -31.0, 20.0), (27.0, 1.0, 16.0), (38.0, 17.0, 5.0), (47.0, 18.5, 1.0), (47.0, 21.0, 1.0), (40.0, 33.0, 3.0), (34.0, 47.0, 0.0), (32.0, 52.0, 0.0)];
const GUARD: Out = &[(33.0, 49.5, 0.0), (38.5, 33.0, 6.0), (46.0, 20.5, 8.0), (56.0, 16.8, 8.0), (74.0, 17.4, 14.0), (92.0, 25.0, 14.0), (103.0, 38.5, 14.0), (124.0, 43.5, 4.0), (124.0, 49.5, 0.0)];
const GUARD_HOLE: Out = &[(46.0, 45.5, 3.0), (42.8, 33.5, 5.0), (47.5, 24.0, 8.0), (57.0, 20.4, 8.0), (74.0, 21.2, 12.0), (87.0, 27.5, 9.0), (88.0, 45.5, 8.0)];
const TRIGGER: Out = &[(49.0, 48.0, 0.0), (47.0, 38.0, 2.0), (50.0, 35.0, 2.0), (51.5, 27.0, 8.0), (57.6, 20.8, 0.8), (59.0, 21.8, 0.8), (54.6, 30.0, 8.0), (56.0, 39.0, 8.0), (63.0, 45.0, 3.0), (63.0, 48.0, 0.0)];
const REAR_SIGHT: Out = &[(47.0, 102.0, 0.0), (47.3, 110.0, 4.0), (50.5, 117.0, 4.0), (57.5, 124.0, 4.0), (64.5, 125.0, 5.0), (72.0, 119.5, 8.0), (82.0, 115.3, 8.0), (95.0, 114.6, 2.0), (98.8, 110.0, 2.0), (99.0, 102.0, 0.0)];
/// Stock outlines were measured in the middle of its three positions; `pull` slides them out along the tube to the last one.
const PAD: Out = &[(-224.0, 70.0, 2.0), (-239.0, 67.0, 9.0), (-245.6, 57.0, 12.0), (-245.6, 5.0, 40.0), (-241.0, -50.5, 4.0), (-223.0, -47.0, 1.0), (-226.0, 0.0, 60.0)];
const BUTT: Out = &[(-227.0, 70.3, 1.0), (-216.0, 70.5, 3.0), (-217.5, 40.0, 50.0), (-214.0, -8.0, 40.0), (-206.0, -42.0, 4.0), (-222.0, -47.0, 1.0), (-227.0, 0.0, 60.0)];
const WEB: Out = &[(-219.0, 70.3, 0.0), (-186.0, 70.5, 1.0), (-100.0, 66.0, 1.0), (-86.0, 58.0, 3.0), (-74.0, 45.0, 3.0), (-200.0, 8.0, 1.0), (-219.0, 4.0, 0.0)];
const CHEEK: Out = &[(-191.5, 58.0, 8.0), (-190.0, 72.5, 6.0), (-120.0, 81.5, 0.0), (-36.0, 91.6, 4.0), (-30.0, 84.0, 3.0), (-58.0, 66.5, 6.0), (-96.0, 55.5, 2.0), (-99.0, 62.0, 3.0), (-115.0, 58.5, 6.0), (-121.0, 50.0, 4.0), (-122.0, 32.0, 5.0), (-153.0, 22.5, 12.0), (-176.0, 27.0, 16.0)];

fn mm(o: Out, n: u32) -> Vec<Vec2> { rnd(&o.iter().map(|p| (p.0 * 0.001, p.1 * 0.001, p.2 * 0.001)).collect::<Vec<_>>(), n) }
/// Centre line of the stock tube and how far the stock is pulled out along it.
const TILT: f32 = 0.28; const OUT: f32 = -0.0740;
fn axis(f: f32) -> f32 { 0.0610 + TILT * f }
fn pull(o: Out, n: u32) -> Vec<Vec2> { mm(o, n).into_iter().map(|p| p + vec2(OUT, OUT * TILT)).collect() }

pub fn build() -> Built { finish(asm()) }
pub fn asm() -> Asm { let mut a = Asm::default(); for (_, g) in groups() { a.add(g.0); } a }
/// Parts sorted by what moves, all in gun space at rest. Bolt with its handle: straight back by `BOLT_TRAVEL`. Trigger: turns about +X through
/// `TRIGGER_PIVOT` by `TRIGGER_PULL`. Gate: its front end swings up into the receiver about +X through `GATE_PIVOT` by `GATE_LIFT`.
pub fn groups() -> [(&'static str, Asm); 4] { parts(true) }
/// `fine` adds the ribs of grip and fore-end; the far LODs do without them.
fn parts(fine: bool) -> [(&'static str, Asm); 4] {
    let (mut a, mut b, mut t, mut l) = (Asm::default(), Asm::default(), Asm::default(), Asm::default());
    receiver(&mut a); hand_grip(&mut a, fine); fore_end(&mut a, fine); barrel(&mut a); magazine_tube(&mut a); sights(&mut a); stock(&mut a);
    bolt(&mut b); t.add(plate(&mm(TRIGGER, 3), &[], 0.0085, 0.0016).pt(PARK)); gate(&mut l);
    [("body", a), ("bolt", b), ("trigger", t), ("gate", l)]
}
pub const BOLT_TRAVEL: f32 = 0.100;
pub const TRIGGER_PIVOT: Vec3 = g(0.0, 0.0470, 0.0560); pub const TRIGGER_PULL: f32 = 0.18;
pub const GATE_PIVOT: Vec3 = g(0.0, 0.0480, 0.1290); pub const GATE_LIFT: f32 = 0.16;
pub const PARTS: &[Part] = &[
    Part { name: "bolt", motion: Motion::Slide, moves: Moves::Both, pivot: S.eject, axis: Vec3::Z, travel: BOLT_TRAVEL, hand: Some(g(0.0340, HANDLE.1, HANDLE.0)) },
    Part { name: "trigger", motion: Motion::Turn, moves: Moves::Shot, pivot: TRIGGER_PIVOT, axis: Vec3::NEG_X, travel: TRIGGER_PULL, hand: None },
    Part { name: "gate", motion: Motion::Turn, moves: Moves::Reload, pivot: GATE_PIVOT, axis: Vec3::X, travel: GATE_LIFT, hand: None },
];

/// Signed distance to a closed outline (negative inside).
pub(super) fn poly(p: Vec2, o: &[Vec2]) -> f32 { crate::tk::poly(p, o) }
/// Side outline `d2` given a half width, with rounded shoulders.
pub(super) fn slabbed(d2: f32, x: f32, hx: f32, r: f32) -> f32 { let e = vec2(d2 + r, x.abs() - hx + r); e.max_element().min(0.0) + e.max(Vec2::ZERO).length() - r }
/// Mesh a field given in (x, y, forward) between two gun-space corners (kept under `name` for the other meshes of the gun), then drop every triangle that is not needed within `err` metres.
pub(super) fn cast(name: &'static str, lo: Vec3, hi: Vec3, cell: f32, err: f32, f: impl Fn(f32, f32, f32) -> f32 + Sync) -> MeshData { kept(name, || {
    let m = field(vec3(lo.x, lo.y, -hi.z), vec3(hi.x, hi.y, -lo.z), cell, |p| f(p.x, p.y, -p.z));
    let (a, b) = m.bounds(); let Ok(ad) = meshopt::VertexDataAdapter::new(bytemuck::cast_slice(&m.verts), std::mem::size_of::<Vertex>(), 0) else { return m };
    let idx = meshopt::simplify(&m.idx, &ad, 12, err / (b - a).max_element().max(1e-3), meshopt::SimplifyOptions::None, None); MeshData { idx, ..m }.compact().smooth_normals(46.0)
}) }

fn receiver(a: &mut Asm) {
    let o = mm(RECV, 4); let front = 0.2340;
    let f = |x: f32, y: f32, f: f32| { let q = vec2(f, y); let up = smoothstep(0.052, 0.072, y);
        let mut d = slabbed(poly(q, &o), x, HX - 0.0009 * (1.0 - smoothstep(0.0530, 0.0538, y)), lerp(0.0030, 0.0125, up)); d = si(d, f - front, 0.0012);
        let bay = (vec2(x, y - BORE).length() - 0.0142).max(0.0440 - f); d = ss(d, bay, 0.0006); // bolt channel, open to the front for the barrel
        let port = rbox(vec3(f, y, 0.0), vec3(PORT.0, PORT.1, 0.0), vec3(PORT.2 * 0.5, PORT.3 * 0.5, 1.0), 0.0052).max(0.004 - x);
        let slot = rbox(vec3(f, y, 0.0), vec3((SLOT.0 + PORT.0) * 0.5, SLOT.1, 0.0), vec3((PORT.0 - SLOT.0) * 0.5, SLOT.2 * 0.5, 1.0), 0.0041).max(0.004 - x);
        d = ss(d, port.min(slot), 0.0010);
        ss(d, rbox(vec3(x, y, f), vec3(0.0, 0.048, 0.1700), vec3(0.0122, 0.0200, 0.0420), 0.004), 0.0012) }; // loading port in the belly
    // slanted joint: metal receiver in front of it, black end piece behind it
    let joint = |y: f32, f: f32| 0.0268 - 0.22 * (y - 0.046) - f;
    a.add(cast("tac receiver", vec3(-0.023, 0.043, 0.008), vec3(0.023, 0.107, 0.237), 0.0010, 0.00014, |x, y, z| f(x, y, z).max(joint(y, z))).pt(ANOD));
    a.add(cast("tac end piece", vec3(-0.023, 0.043, -0.031), vec3(0.023, 0.107, 0.031), 0.0011, 0.00020, |x, y, z| (f(x, y, z) + 0.0005).max(-joint(y, z) + 0.0002)).pt(BLACK));
    a.add(plate(&mm(GUARD, 2), &[mm(GUARD_HOLE, 2)], 0.0140, 0.0014).pt(ANOD));
    // seat of the barrel: a flat ring between receiver and fore-end
    a.add(block(0.0420, 0.0360, 0.0060, 0.002).go(0.0, 0.0640, 0.2368).pt(PARK));
    a.add(rail(0.1010, 0.2330, 0.1030, 0.0220, 0.0095, 13).pt(ANOD));
    // cross pins, bolt release on the right, safety through the rear root of the guard with its red ring
    let pin = |r: f32, out: f32, n: u32| turn(&[(r, -0.0010), (r, out), (r * 0.55, out), (r * 0.45, out * 0.4), (0.0, out * 0.4)], 0.0002, n).right();
    a.add(pin(0.0034, 0.0005, 10).go(HX, 0.0620, 0.1170).both().pt(PARK)); a.add(pin(0.0019, 0.0004, 6).go(HX - 0.0009, 0.0500, 0.0980).both().pt(PARK)); a.add(pin(0.0048, 0.0016, 12).go(HX, 0.0625, 0.1970).pt(PARK));
    let across = |r: f32, w: f32, f: f32, y: f32, n: u32| rod(r, w, 0.0008, n).right().go(-w * 0.5, y, f);
    a.add(across(0.0044, 0.0212, 0.0370, 0.0410, 12).pt(PARK)); a.add(across(0.0050, 0.0170, 0.0370, 0.0410, 12).pt(PARK));
    serial(a);
    // what the open gate shows: the next cartridge at the mouth of the tube
    a.add(turn(&[(0.0, 0.0), (0.0026, 0.0), (0.0026, 0.0004), (0.0108, 0.0004), (0.0108, 0.0018), (0.0100, 0.0024), (0.0100, 0.0160), (0.0, 0.0160)], 0.0, 14).fwd().go(0.0, TUBE, 0.2150).pt(BRASS)); a.add(rod(0.0098, 0.0200, 0.0, 14).fwd().go(0.0, TUBE, 0.2300).pt(HULL));
}
/// Our own serial number, cut into the right side as single strokes in a unit cell (x 0..0.6, y 0..1): `n` from 0, 1, 4 and 7, a gap after the second.
fn serial(a: &mut Asm) { a.add(digits(HX + 0.00012, vec2(0.0480, 0.0566), &[4, 0, 1, 7, 4, 7]).pt(MARK)); }
pub(super) fn digits(x: f32, at: Vec2, n: &[u8]) -> MeshData {
    const FOUR: &[[f32; 4]] = &[[0.36, 1.0, 0.0, 0.28], [0.0, 0.28, 0.6, 0.28], [0.42, 0.62, 0.42, 0.0]]; const ONE: &[[f32; 4]] = &[[0.12, 0.8, 0.34, 1.0], [0.34, 1.0, 0.34, 0.0]];
    const SEVEN: &[[f32; 4]] = &[[0.0, 1.0, 0.6, 1.0], [0.6, 1.0, 0.2, 0.0]]; const ZERO: &[[f32; 4]] = &[[0.0, 0.0, 0.0, 1.0], [0.0, 1.0, 0.55, 1.0], [0.55, 1.0, 0.55, 0.0], [0.55, 0.0, 0.0, 0.0]];
    let h = 0.0040; let mut m = MeshData::new();
    for (i, k) in n.iter().enumerate() { let d = match k { 0 => ZERO, 1 => ONE, 4 => FOUR, _ => SEVEN }; let o = at + vec2(0.0036 * i as f32 + if i > 1 { 0.0022 } else { 0.0 }, 0.0);
        for q in d.iter() { let (p, r) = (o + vec2(q[0], q[1]) * h, o + vec2(q[2], q[3]) * h); let n = (r - p).normalize_or(Vec2::X).perp() * 0.00030; let k = m.verts.len() as u32;
            for c in [p - n, r - n, r + n, p + n] { m.verts.push(Vertex::new(g(x, c.y, c.x), Vec3::X, vec2(c.x, c.y))) } m.idx.extend([k, k + 1, k + 2, k, k + 2, k + 3]); } }
    m
}
/// Raised rib that hugs a field given in (x, y, forward): starts at `c`, sweeps from angle `a0` to `a1` in the plane of `u` and `v`; `w` = half its width, `h` = height.
#[allow(clippy::too_many_arguments)]
pub(super) fn band(field: &dyn Fn(f32, f32, f32) -> f32, c: Vec3, u: Vec3, v: Vec3, a0: f32, a1: f32, n: u32, w: Vec3, h: f32) -> MeshData {
    let at = |p: Vec3| field(p.x, p.y, p.z); let mut rows: Vec<[Vec3; 4]> = vec![]; let mut out = Vec3::X;
    for i in 0..=n { let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians(); let d = u * a.cos() + v * a.sin(); let mut t = 0.0600f32; for _ in 0..48 { t -= at(c + d * t) * 0.8 } let p = c + d * t.clamp(0.001, 0.060);
        let e = 0.0006; let nn = vec3(at(p + Vec3::X * e) - at(p - Vec3::X * e), at(p + Vec3::Y * e) - at(p - Vec3::Y * e), at(p + Vec3::Z * e) - at(p - Vec3::Z * e)).normalize_or(d); if i == 0 { out = nn }
        let (lo, hi) = (nn * -0.0008, nn * h); rows.push([p - w + lo, p - w * 0.78 + hi, p + w * 0.78 + hi, p + w + lo]); }
    let q = |p: Vec3| g(p.x, p.y, p.z); let mut m = MeshData::new(); let flip = (q(rows[1][1]) - q(rows[0][1])).cross(q(rows[1][2]) - q(rows[0][1])).dot(q(out)) < 0.0;
    let mut quad = |a: Vec3, b: Vec3, c: Vec3, d: Vec3| { let k = m.verts.len() as u32; for p in [a, b, c, d] { m.verts.push(Vertex::new(q(p), Vec3::Y, vec2(p.x + p.z, p.y))) } if flip { m.idx.extend([k, k + 2, k + 1, k, k + 3, k + 2]) } else { m.idx.extend([k, k + 1, k + 2, k, k + 2, k + 3]) } };
    for r in rows.windows(2) { for k in 0..3 { quad(r[0][k], r[1][k], r[1][k + 1], r[0][k + 1]) } }
    let (f, l) = (rows[0], rows[rows.len() - 1]); quad(f[0], f[1], f[2], f[3]); quad(l[3], l[2], l[1], l[0]);
    m.smooth_normals(46.0)
}
fn hand_grip(a: &mut Asm, fine: bool) {
    let o = mm(GRIP, 4);
    let f = |x: f32, y: f32, f: f32| { let hand = 1.0 - smoothstep(0.018, 0.044, y);
        let hx = lerp(0.0185, 0.0160, hand) + 0.0022 * smoothstep(-0.040, -0.066, y) + 0.0010 * (1.0 - ((y + 0.012) / 0.030).powi(2)).max(0.0);
        slabbed(poly(vec2(f, y), &o), x, hx, lerp(0.0035, 0.0125, hand)) * 0.9 };
    a.add(cast("tac grip", vec3(-0.022, -0.069, -0.050), vec3(0.022, 0.054, 0.050), 0.0012, 0.00030, f).pt(BLACK));
    if fine { let mut m = MeshData::new(); for i in 0..12 { let y = 0.0080 - 0.0053 * i as f32; m.append(&band(&f, vec3(0.0, y, 0.0045 + 0.42 * (y - 0.005)), Vec3::X, Vec3::Z, -28.0, 208.0, 6, Vec3::Y * 0.0018, 0.0008)); } a.add(m.pt(BLACK)); }
    a.add(turn(&[(0.0026, -0.0010), (0.0026, 0.0004), (0.0014, 0.0004), (0.0012, -0.0004), (0.0, -0.0004)], 0.0, 8).right().go(0.0182, 0.0390, 0.0180).both().pt(PARK));
}
/// Cross-section of the fore-end, right half first (x, y, corner radius), millimetres.
const FORE: Out = &[(0.0, 37.5, 0.0), (12.0, 37.5, 9.0), (23.0, 47.0, 9.0), (25.2, 60.0, 8.0), (25.2, 71.0, 5.0), (18.5, 87.8, 1.5), (0.0, 87.8, 0.0)];
fn fore_end(a: &mut Asm, fine: bool) {
    let o = mm(FORE, 4); let (f0, f1) = (0.2390, 0.4290); let deep = 0.0014;
    let f = |x: f32, y: f32, f: f32| { // hand area let in by the height of the ribs that fill it again
        let waist = deep * smoothstep(0.2775, 0.2790, f) * smoothstep(0.3900, 0.3885, f) * smoothstep(0.0722, 0.0708, y);
        let d2 = poly(vec2(x.abs(), y), &o).max(-x.abs() - 1.0) + waist; let e = vec2(d2 + 0.0022, (f - (f0 + f1) * 0.5).abs() - (f1 - f0) * 0.5 + 0.0022);
        let d = e.max_element().min(0.0) + e.max(Vec2::ZERO).length() - 0.0022; ss(d, vec2(x, y - BORE).length() - 0.0131, 0.0008) };
    a.add(cast("tac fore-end", vec3(-0.028, 0.034, f0 - 0.003), vec3(0.028, 0.091, f1 + 0.003), 0.0012, 0.00022, f).pt(BLACK));
    if fine { let mut m = MeshData::new(); for i in 0..18 { m.append(&band(&f, vec3(0.0, 0.0600, 0.2820 + 0.0061 * i as f32), Vec3::X, Vec3::Y, 20.0, -200.0, 7, Vec3::Z * 0.0020, deep)); } a.add(m.pt(BLACK));
        // one straight ledge along the top of the ribs
        let y = 0.0712; let mut x = 0.0300f32; for _ in 0..48 { x -= f(x, y, 0.3330) * 0.8 } for s in [-1.0f32, 1.0] { a.add(block(0.0040, 0.0030, 0.1140, 0.0006).go(s * (x + deep - 0.0018), y, 0.3335).pt(BLACK)); } }
}
fn barrel(a: &mut Asm) {
    let l = MUZZLE - 0.2220; let r = 0.0124;
    a.add(turn(&[(0.0, 0.0500), (0.0106, 0.0500), (0.0106, 0.0), (0.0138, 0.0), (0.0138, 0.0150), (0.0126, 0.0220), (0.0118, 0.2000), (0.0118, 0.3300), (r, 0.4100), (r, l), (0.0095, l), (0.0095, l - 0.0300), (0.0, l - 0.0300)], 0.0006, 20).fwd().go(0.0, BORE, 0.2220).pt(PARK));
    a.add(rod(0.0094, 0.0010, 0.0, 14).fwd().go(0.0, BORE, MUZZLE - 0.0302).pt(RUBBER));
}
fn magazine_tube(a: &mut Asm) {
    a.add(rod(0.0130, 0.2320, 0.0005, 22).fwd().go(0.0, TUBE, 0.4250).pt(PARK));
    // gas housing: collar round the tube, saddle under the barrel, one short cylinder on each side
    a.add(turn(&[(0.012, 0.0), (0.0180, 0.0), (0.0180, 0.0085), (0.0170, 0.0100), (0.0170, 0.0285), (0.012, 0.0285), (0.012, 0.0)], 0.0006, 16).fwd().go(0.0, TUBE, 0.4295).pt(PARK));
    a.add(block(0.0240, 0.0120, 0.0300, 0.002).go(0.0, 0.0735, 0.4450).pt(PARK));
    for s in [-1.0f32, 1.0] { a.add(turn(&[(0.0, 0.0), (0.0080, 0.0), (0.0080, 0.0290), (0.0066, 0.0300), (0.0066, 0.0370), (0.0040, 0.0370), (0.0040, 0.0330), (0.0, 0.0330)], 0.0005, 12).fwd().go(s * 0.0148, 0.0705, 0.4300).pt(PARK)); }
    // sling plate with its loop
    a.add(hoop(0.0125, 0.0195, 0.0050, 0.0006, 14).fwd().go(0.0, TUBE - 0.0005, 0.4640).pt(PARK));
    a.add(slab(&rnd(&[(-0.0150, 0.0290, 0.003), (0.0150, 0.0290, 0.003), (0.0150, 0.0440, 0.002), (-0.0150, 0.0440, 0.002)], 2), &[rnd(&[(-0.0115, 0.0325, 0.002), (0.0115, 0.0325, 0.002), (0.0115, 0.0400, 0.001), (-0.0115, 0.0400, 0.001)], 2)], 0.0040, 0.0008).go(0.0, 0.0, 0.4640).pt(PARK));
    // barrel clamp and ribbed end cap
    a.add(hoop(0.0120, 0.0170, 0.0190, 0.0012, 20).fwd().go(0.0, TUBE, 0.6570).pt(PARK)); a.add(block(0.0160, 0.0140, 0.0160, 0.002).go(0.0, 0.0745, 0.6560).pt(PARK)); a.add(block(0.0170, 0.0060, 0.0390, 0.0015).go(0.0, 0.0780, 0.6515).pt(PARK));
    a.add(turn(&[(0.0, 0.0), (0.0166, 0.0), (0.0166, 0.0030), (0.0152, 0.0040), (0.0152, 0.0110), (0.0118, 0.0190), (0.0, 0.0195)], 0.0010, 22).fwd().go(0.0, TUBE, 0.6665).pt(BLACK));
    a.add(slab(&knurl(0.0150, 0.0168, 10), &[], 0.0078, 0.0006).go(0.0, TUBE, 0.6750).pt(BLACK));
}
fn sights(a: &mut Asm) {
    // rear: two ears with the ring between them
    let o = mm(REAR_SIGHT, 2); for s in [-1.0f32, 1.0] { a.add(plate(&o, &[], 0.0040, 0.0010).go(s * 0.0110, 0.0, 0.0).pt(PARK)); }
    a.add(block(0.0220, 0.0060, 0.0510, 0.001).go(0.0, 0.1050, 0.0730).pt(PARK)); a.add(block(0.0120, 0.0080, 0.0070, 0.001).go(0.0, 0.1100, SIGHT_F).pt(PARK)); a.add(hoop(0.0038, 0.0070, 0.0050, 0.0006, 16).fwd().go(0.0, SIGHT, SIGHT_F).pt(PARK));
    a.add(turn(&[(0.0046, -0.0010), (0.0046, 0.0006), (0.0, 0.0006)], 0.0002, 14).right().go(0.0130, 0.1105, 0.0535).pt(PARK)); a.add(block(0.0006, 0.0012, 0.0080, 0.0).rx(0.6).go(0.0137, 0.1105, 0.0535).pt(RUBBER));
    // front: open tower on the barrel, two wings, blade
    a.add(plate(&rnd(&[(0.6310, 0.0985, 0.0), (0.6720, 0.0985, 0.0), (0.6710, 0.1010, 0.001), (0.6640, 0.1110, 0.002), (0.6385, 0.1110, 0.002), (0.6320, 0.1010, 0.002)], 2), &[rnd(&[(0.6390, 0.1015, 0.001), (0.6610, 0.1015, 0.001), (0.6565, 0.1062, 0.001), (0.6425, 0.1062, 0.001)], 1)], 0.0110, 0.0012).pt(PARK));
    let w = rnd(&[(0.6380, 0.1085, 0.0), (0.6625, 0.1085, 0.0), (0.6600, 0.1165, 0.004), (0.6560, 0.1190, 0.004), (0.6440, 0.1215, 0.004), (0.6405, 0.1190, 0.003)], 2); for s in [-1.0f32, 1.0] { a.add(plate(&w, &[], 0.0030, 0.0008).go(s * 0.0080, 0.0, 0.0).pt(PARK)); }
    a.add(block(0.0190, 0.0030, 0.0250, 0.0008).go(0.0, 0.1100, 0.6505).pt(PARK)); a.add(block(0.0034, 0.0100, 0.0080, 0.0006).go(0.0, SIGHT - 0.0050, 0.6480).pt(PARK));
}
fn stock(a: &mut Asm) {
    // bare tube, then the moulded stock that slides on it
    let lean = -TILT.atan(); let len = 0.2450; a.add(rod(0.0101, len, 0.0008, 20).fwd().rx(-lean).at(g(0.0, axis(-0.250), -0.250)).pt(PARK));
    let (web, cheek, butt) = (pull(WEB, 3), pull(CHEEK, 4), pull(BUTT, 4)); let sling = pull(&[(-206.5, 27.0, 2.0), (-200.5, 28.5, 2.0), (-198.5, 57.0, 2.0), (-204.5, 57.0, 2.0)], 2); let c = 1.0 / (1.0 + TILT * TILT).sqrt(); let (r0, r1) = (-0.2900, -0.1390);
    a.add(cast("tac stock", vec3(-0.024, -0.071, -0.304), vec3(0.024, 0.075, -0.100), 0.0014, 0.00045, |x, y, f| { let q = vec2(f, y);
        let tube = (vec2(x, (y - axis(f)) * c).length() - 0.0129).max(f - r1).max(r0 - f); let d = su(tube, slabbed(poly(q, &web), x, 0.0070, 0.002), 0.004);
        let d = su(d, slabbed(poly(q, &cheek), x, 0.0180, 0.0070), 0.0015); let d = su(d, slabbed(poly(q, &butt), x, 0.0198, 0.0060), 0.004); ss(d, poly(q, &sling), 0.0010) * 0.9 }).pt(BLACK));
    // latch button through the front of the cheek piece, socket at the receiver (OUR OWN, no photo shows a ring there), collar where the tube enters the stock
    let w = 0.0390; a.add(rod(0.0078, w, 0.0016, 14).right().go(-w * 0.5, 0.0440 + OUT * TILT, -0.1090 + OUT).pt(BLACK));
    for (f, ro, l, p) in [(-0.0330, 0.0134, 0.0120, BLACK), (r1 - 0.0050, 0.0143, 0.0080, PARK)] { a.add(hoop(0.0098, ro, l, 0.0012, 14).fwd().rx(-lean).at(g(0.0, axis(f), f)).pt(p)); }
    let pad = pull(PAD, 4); a.add(cast("tac pad", vec3(-0.024, -0.075, -0.323), vec3(0.024, 0.053, -0.294), 0.0014, 0.00028, |x, y, f| slabbed(poly(vec2(f, y), &pad), x, 0.0205, 0.0065)).pt(RUBBER));
    let hook: Out = &[(-181.0, -1.0, 1.0), (-195.0, -21.0, 6.0), (-199.0, -38.0, 2.0), (-208.0, -38.0, 1.0), (-209.0, -2.0, 1.0)]; a.add(plate(&pull(hook, 2), &[ngon(-0.1980 + OUT, -0.0130 + OUT * TILT, 0.0048, 14, 0.0)], 0.0070, 0.0012).pt(PARK));
}
/// Round dark bolt in the port, its front 2.5 mm short of the edge, with extractor claw, worn guide edge and the handle through its right side.
fn bolt(a: &mut Asm) {
    a.add(turn(&[(0.0, 0.0), (0.0132, 0.0), (0.0132, 0.0755), (0.0110, 0.0755), (0.0110, 0.0737), (0.0, 0.0737)], 0.0006, 20).fwd().go(0.0, BORE, 0.1430).pt(PARK));
    a.add(block(0.0022, 0.0082, 0.0290, 0.0004).go(0.0121, BORE + 0.0036, 0.2035).pt(RUBBER)); a.add(block(0.0024, 0.0044, 0.0240, 0.0006).go(0.0127, BORE + 0.0036, 0.2060).pt(PARK)); a.add(block(0.0016, 0.0030, 0.0420, 0.0004).go(0.0129, BORE + 0.0050, 0.1665).pt(BARE));
    a.add(turn(&[(0.0, 0.0), (0.0036, 0.0), (0.0036, 0.0120), (0.0056, 0.0130), (0.0056, 0.0270), (0.0032, 0.0270), (0.0032, 0.0230), (0.0, 0.0230)], 0.0006, 14).right().go(0.0090, HANDLE.1, HANDLE.0).pt(PARK));
}
/// Own LOD chain: the shared one drops this many-parted gun to 1,350 triangles at the first step.
pub fn lods() -> Vec<(MeshData, f32)> { let mut a = Asm::default(); for (_, g) in parts(false) { a.add(g.0); } steps(build().0, &a.0, (0.0120, 0.00110), (0.0300, 0.00350)) }
/// The full mesh and two reductions of `plain`, each (smallest part kept, simplification error) in metres, at the shared switch distances.
pub(super) fn steps(m: MeshData, plain: &MeshData, near: (f32, f32), far: (f32, f32)) -> Vec<(MeshData, f32)> {
    let (a, b) = m.bounds(); let r = (b - a).length() * 0.5; let low = |k: (f32, f32)| bake(grade(reduce(plain, k.0, k.1), 0.12), 48, 0.06, false);
    let (l1, l2) = (low(near), low(far)); vec![(m, (r * 14.0).max(12.0)), (l1, (r * 40.0).max(35.0)), (l2, (r * 160.0).clamp(60.0, 1600.0))]
}

/// Loading gate in the belly: a hollowed steel tongue hinged at its rear end.
fn gate(a: &mut Asm) { a.add(plate(&rnd(&[(0.1290, 0.0470, 0.0), (0.2040, 0.0450, 0.001), (0.2090, 0.0425, 0.001), (0.2100, 0.0440, 0.001), (0.2050, 0.0482, 0.002), (0.1290, 0.0500, 0.0)], 2), &[], 0.0216, 0.0010).pt(PARK)); }

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    /// Right side, black slot-size silhouette (enlarged and true size), two three-quarter views; `zoom` = 1 fits a gun of 0.79 m.
    pub fn sheet(m: &MeshData, name: &str, zoom: f32) {
        use pal_preview::*; let (lo, hi) = m.bounds(); let c = (lo + hi) * 0.5; println!("{name}: tris {} size {:?} mm, lods {:?}", m.tris(), (hi - lo) * 1000.0, part_lods(m).iter().map(|l| l.0.tris()).collect::<Vec<_>>());
        let mut o = Image::new(1600, 1300); let mut shot = |m: &MeshData, dir: Vec3, k: f32, size: (u32, u32), x: u32, y: u32| { let i = render(std::slice::from_ref(m), &Shot { eye: c + dir.normalize() * k * zoom, target: c, fov_deg: 14.0, size, ground: false, transparent: false }); o.blit(&i, x, y) };
        shot(m, Vec3::X, 2.05, (1200, 600), 0, 0); shot(m, vec3(0.75, 0.30, -0.80), 2.45, (800, 700), 0, 600); shot(m, vec3(-0.80, 0.35, 0.62), 2.75, (800, 700), 800, 600);
        let dark = m.clone().map(|v| { v.col = [0, 0, 0, 0]; v.mat = Mat::Flat as u8; v.emis = 0 }); let i = render(&[dark], &Shot { eye: c + Vec3::X * 4.2 * zoom, target: c, fov_deg: 12.0, size: (512, 512), ground: false, transparent: true });
        for y in 0..64u32 { for x in 0..64u32 { let mut s = 0u32; for j in 0..8 { for k in 0..8 { s += i.px[((y * 8 + j) * 512 + x * 8 + k) as usize][3] as u32 } } let v = 228 - (s / 64 * 228 / 255) as u8; let px = [v, v, v, 255];
            for j in 0..5 { for k in 0..5 { o.px[((y * 5 + j + 30) * 1600 + 1240 + x * 5 + k) as usize] = px } } o.px[((y + 400) * 1600 + 1360 + x) as usize] = px } }
        let _ = o.save_png(&format!("../../shots/pal_gear/{name}.png"));
    }
    /// Close views for the maker: (eye direction, target, distance).
    pub fn close(m: &MeshData, name: &str, v: &[(Vec3, Vec3, f32)]) {
        use pal_preview::*; let n = v.len() as u32; let mut o = Image::new(1600, 600 * n.div_ceil(2)); for (i, (d, t, k)) in v.iter().enumerate() { let s = render(std::slice::from_ref(m), &Shot { eye: *t + d.normalize() * *k, target: *t, fov_deg: 14.0, size: (800, 600), ground: false, transparent: false }); o.blit(&s, 800 * (i as u32 % 2), 600 * (i as u32 / 2)); }
        let _ = o.save_png(&format!("../../shots/pal_gear/{name}.png"));
    }
    /// Sockets on the mesh within 5 mm, muzzle ring centred, nothing in front of it, budget.
    pub fn check(name: &str, l: &[(MeshData, f32)], s: &Sockets) {
        let m = &l[0].0; let tri = |p: Vec3, a: Vec3, b: Vec3, c: Vec3| { let n = (b - a).cross(c - a); let q = p - n * ((p - a).dot(n) / n.length_squared().max(1e-16)); if n.length_squared() > 1e-16 && [(a, b), (b, c), (c, a)].iter().all(|(u, v)| (*v - *u).cross(q - *u).dot(n) >= 0.0) { return p.distance(q) } [(a, b), (b, c), (c, a)].iter().map(|(u, v)| { let d = *v - *u; p.distance(*u + d * ((p - *u).dot(d) / d.length_squared().max(1e-12)).clamp(0.0, 1.0)) }).fold(f32::MAX, f32::min) };
        let near = |p: Vec3| m.idx.chunks(3).map(|t| { let [a, b, c] = [0, 1, 2].map(|k| m.verts[t[k] as usize].p()); tri(p, a, b, c) }).fold(f32::MAX, f32::min);
        let c = m.verts.iter().map(|v| v.p()).filter(|p| (p.z - s.muzzle.z).abs() < 0.004 && (*p - s.muzzle).truncate().length() < 0.09).fold((Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)), |a, p| (a.0.min(p), a.1.max(p)));
        println!("{name}: lod tris {:?}", l.iter().map(|x| x.0.tris()).collect::<Vec<_>>()); let mut bad = 0;
        for (n, d) in [("muzzle", ((c.0 + c.1) * 0.5).distance(s.muzzle)), ("front", (s.muzzle.z - m.bounds().0.z).max(0.0)), ("left_hand", near(s.left_hand)), ("sight", near(s.sight)), ("eject", near(s.eject))] { println!("{name}: {n} off by {:.1} mm, tris", d * 1000.0); if d > 0.005 { bad += 1 } }
        assert!(bad == 0 && l[0].0.tris() <= 15_000 && (2_500..=3_500).contains(&l[1].0.tris()) && (800..=1_200).contains(&l[2].0.tris()), "{name} is out of its order");
    }
    #[test]
    #[ignore = "measures the finished gun, run by its maker"]
    fn tactical_in_order() { check("tactical", &lods(), &S) }
    /// `cargo test --release -p pal_gear --lib tactical_picture -- --ignored`
    #[test]
    #[ignore = "writes shots/pal_gear/tactical_shotgun_*.png"]
    fn tactical_picture() {
        for (n, g) in groups() { println!("{n} {}", g.0.tris()) }
        let m = build().0; sheet(&m, "tactical_shotgun_shape", 1.28);
        for (i, q) in lods().iter().enumerate().skip(1) { close(&q.0, &format!("tactical_shotgun_lod{i}"), &[(vec3(1.0, 0.15, -0.2), g(0.0, 0.04, 0.19), 4.4), (vec3(0.6, 0.3, -1.0), g(0.0, 0.06, 0.40), 2.2)]); }
        let mut o = Asm::default(); for (n, q) in groups() { o.add(match n { "bolt" => q.0.at(vec3(0.0, 0.0, BOLT_TRAVEL)), "gate" => q.0.at(-GATE_PIVOT).rx(GATE_LIFT).at(GATE_PIVOT), "trigger" => q.0.at(-TRIGGER_PIVOT).rx(-TRIGGER_PULL).at(TRIGGER_PIVOT), _ => q.0 }); }
        let o = finish(o).0; close(&o, "tactical_shotgun_moved", &[(vec3(1.0, 0.25, -0.25), g(0.0, 0.08, 0.14), 1.3), (vec3(0.5, -1.0, -0.1), g(0.0, 0.05, 0.16), 1.1)]);
        close(&m, "tactical_shotgun_near", &[(vec3(1.0, 0.25, -0.25), g(0.0, 0.08, 0.14), 1.3), (vec3(0.6, 0.25, -1.0), g(0.0, 0.08, 0.60), 0.9), (vec3(0.7, -0.8, -0.4), g(0.0, 0.05, 0.16), 1.3), (vec3(-0.6, 0.5, 1.0), g(0.0, 0.03, -0.15), 1.5), (vec3(0.45, 0.35, 1.0), g(0.0, 0.10, 0.08), 0.9), (vec3(1.0, 0.1, 0.0), g(0.0, 0.06, 0.40), 1.4)]);
    }
}
