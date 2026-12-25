//! Props that only region `water` uses (Stiltmere, the river and delta). Registered as `water/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS, e.g. `p("name", name, 1.2)`. Contract: origin at ground centre, metres, front = -Z.
use crate::clutter::{p, px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::TAU;

pub const PROPS: &[Prop] = &[p("withy_a", withy_a, 1.3), p("withy_b", withy_b, 1.3), p("kerb_a", kerb_a, 1.6), p("hurdle", hurdle, 1.4), p("basket_hoist", basket_hoist, 2.0), p("weir_post", weir_post, 1.8),
    px("barge_stern", barge_stern, 6.5, 2.6, false, true), px("barge_hold", barge_hold, 6.5, 2.6, false, true), px("barge_bow", barge_bow, 6.5, 2.6, false, true),
    px("wheel", wheel, 6.0, 2.6, false, true), px("hall_bay", hall_bay, 9.0, 2.8, false, true), px("hall_end", hall_end, 9.0, 2.8, false, true), px("hall_room", hall_room, 5.0, 2.6, false, true), px("cowl", cowl, 7.0, 3.0, false, true), p("stair_foot", stair_foot, 1.6), p("deck_rail", deck_rail, 2.6),
    p("ferry", ferry, 3.2), px("ferry_rope", ferry_rope, 12.0, 2.0, false, true), p("punt_a", punt_a, 2.4), p("punt_b", punt_b, 2.4), p("punt_caulked", punt_caulked, 2.4), p("dye_frame", dye_frame, 2.2), p("dye_vat_a", dye_vat_a, 1.4), p("dye_vat_b", dye_vat_b, 1.4), px("dye_ground", dye_ground, 4.4, 9.0, false, false), px("dye_run", dye_run, 1.3, 2.0, false, false), px("dye_prints_a", dye_prints_a, 1.3, 1.4, false, false), px("dye_prints_b", dye_prints_b, 1.3, 1.4, false, false), p("net_frame", net_frame, 2.2), p("stook", stook, 1.6), p("root_vault", root_vault, 4.5), p("stilt_tree", stilt_tree, 4.0), p("last_stake", last_stake, 4.0),
    p("strand_tram", strand_tram, 4.0), p("strand_cabin", strand_cabin, 3.0), p("strand_gondola", strand_gondola, 3.0), p("strand_lantern", strand_lantern, 4.0)];

const SILVER: S = s(Mat::WoodRough, 0xB9B4A4);
const SILVER_D: S = s(Mat::WoodRough, 0x928C7E);
const TAR: S = s(Mat::WoodRough, 0x4A4644);
const BLUE: S = s(Mat::WoodPainted, 0x5B7399);
const CLOTH: S = s(Mat::Fabric, 0x5B7399);
const STRAW: S = s(Mat::WoodRough, 0xE6BE68);
const REED: S = s(Mat::WoodRough, 0xB08E48);
const WICKER: S = s(Mat::WoodRough, 0xA78A5E);
const ROPE: S = s(Mat::Fabric, 0xD9C391);
const STONE: S = s(Mat::Concrete, 0xCFC9B8);
const RAG: S = s(Mat::Fabric, 0xEE6345);

/// Cloth: both faces, a centimetre apart so that neither shows through the other.
fn sheet2(m: MeshData) -> MeshData { let mut o = m.clone(); for v in &mut o.verts { let n = v.n(); v.pos = (v.p() - n * 0.012).into(); v.set_n(-n) } for c in o.idx.chunks_mut(3) { c.swap(1, 2) } m.with(o) }
trait Mirror { fn mir_z(&mut self, f: impl Fn(&mut K)); fn mir_at(&mut self, z: f32, f: impl Fn(&mut K)); }
impl Mirror for K {
    /// Build once as is, once mirrored in Z (colliders too).
    fn mir_z(&mut self, f: impl Fn(&mut K)) { f(self); self.at(Mat4::from_scale(vec3(1.0, 1.0, -1.0)), &f) }
    /// The same about the plane z, in coordinates measured from it.
    fn mir_at(&mut self, z: f32, f: impl Fn(&mut K)) { self.at(t(0.0, 0.0, z), |k| k.mir_z(f)) }
}
/// 0..1 from two integers, the same at every LOD.
fn h2(a: i32, b: i32) -> f32 { hash2(a, b, 41) }
fn j2(a: i32, b: i32) -> f32 { h2(a, b) * 2.0 - 1.0 }

// ---------------------------------------------------------------- the Low Road
/// Stake with a besom of reeds tied to its head: the mark of the Low Road. Origin = the path's bed; the foot goes 1.7 m deeper. Leans downwind (+X).
fn withy(k: &mut K, sd: i32, h: f32, lean: f32, rag: bool) {
    let q = |y: f32| vec3(lean * y + 0.035 * (y * 2.1 + sd as f32).sin(), y, 0.03 * (y * 1.7 + 2.0 * sd as f32).cos());
    let ys: Vec<f32> = if k.hi() { vec![-1.7, -0.4, 0.3, 0.9, 1.5, h] } else { vec![-1.7, 0.6, h] }; let v: Vec<Vec3> = ys.iter().map(|y| q(*y)).collect(); let r: Vec<f32> = ys.iter().map(|y| 0.052 - 0.007 * y.max(0.0)).collect(); k.tube(&v, &r, 7, SILVER);
    // the besom: bound at the waist, open above, a short skirt below
    let c = q(h - 0.30); let up = (q(h) - q(h - 0.3)).normalize_or(Vec3::Y); let n = if k.hi() { 22 } else { 9 };
    k.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, up), c), |k| {
        k.lathe(vec3(0.0, -0.14, 0.0), &[(0.05, 0.0), (0.095, 0.03), (0.085, 0.14), (0.11, 0.28), (0.165, 0.50), (0.09, 0.62), (0.0, 0.64)], 9, STRAW);
        if k.lod < 2 { for i in 0..n { let a = i as f32 / n as f32 * std::f32::consts::TAU + 0.4 * j2(sd, i); let d = vec3(a.cos(), 0.0, a.sin()); let o = 0.20 + 0.13 * h2(sd + 3, i); let l = 0.62 + 0.24 * h2(sd + 5, i); k.cone(d * 0.085 + Vec3::Y * 0.10, d * o + vec3(0.05, l, 0.0), 0.026, 0.006, 4, if i % 3 == 0 { REED } else { STRAW }) }
            for i in 0..n / 2 { let a = i as f32 / (n / 2) as f32 * std::f32::consts::TAU; let d = vec3(a.cos(), 0.0, a.sin()); k.cone(d * 0.085 - Vec3::Y * 0.02, d * 0.17 - Vec3::Y * (0.18 + 0.08 * h2(sd, i)), 0.022, 0.006, 4, REED) } }
        k.c(vec3(0.0, -0.03, 0.0), 0.115, 0.112, 0.085, 10, 0.0, if rag { RAG } else { ROPE }); });
    if rag { let a = q(h - 0.36); for (i, l) in [(0, 0.50f32), (1, 0.38)] { let w = 0.10; let m = grid(&[0.0, 1.0], &lin(0.0, 1.0, if k.hi() { 5 } else { 2 }), 60.0, |u, v| a + vec3(0.09 + v * l * 0.72, -v * l * 0.55 + 0.02 * (v * 7.0 + i as f32 * 2.0).sin() + (u - 0.5) * w * (1.0 - 0.3 * v), 0.04 * (i as f32 * 2.0 - 1.0) + 0.05 * (v * 6.0 + i as f32).sin())); k.put(sheet2(m), RAG) } }
    k.sc(vec3(lean * 0.6, 0.0, 0.0), 0.07, h - 0.3);
}
fn withy_a(k: &mut K) { withy(k, 1, 2.35, 0.13, false) }
fn withy_b(k: &mut K) { withy(k, 6, 2.65, 0.16, true) }

/// Four metres of the old towpath's coping: stones just proud of the water when the bed is 0.24 m down. Runs along X.
fn kerb(k: &mut K, sd: i32) { let mut x = -2.0; let mut i = 0; while x < 1.75 { let l = 0.62 + 0.40 * h2(sd, i); let sunk = h2(sd + 1, i) < 0.26; let top = if sunk { 0.12 } else { 0.27 + 0.07 * h2(sd + 2, i) }; let l = l.min(2.0 - x); let d = 0.46 + 0.10 * j2(sd + 3, i);
        let rot = Quat::from_euler(EulerRot::YXZ, 0.10 * j2(sd + 4, i), if sunk { 0.20 } else { 0.05 * j2(sd + 5, i) }, 0.05 * j2(sd + 6, i)); k.br(vec3(x + l * 0.5, top - 0.35, 0.09 * j2(sd + 7, i)), vec3(l - 0.05, 0.70, d), 0.07, rot, if i % 3 == 1 { STONE.k(0.88) } else { STONE }); x += l; i += 1 }
    k.sb(vec3(0.0, -0.05, 0.0), vec3(4.0, 0.66, 0.5)); }
fn kerb_a(k: &mut K) { kerb(k, 11) }

/// Woven hurdle, 2.5 m of it along X, 1.4 m above the bed it is driven into.
fn hurdle(k: &mut K) {
    let n = 7; for i in 0..n { let x = -1.2 + 0.4 * i as f32; let h = 1.44 + 0.14 * j2(7, i); k.rod(vec3(x, -0.9, 0.0), vec3(x + 0.05 * j2(8, i), h, 0.02 * j2(9, i)), 0.034, 6, SILVER) }
    let rows = match k.lod { 0 => 24, 1 => 11, _ => 0 }; let y0 = -0.10; let y1 = 1.30;
    for r in 0..rows { let y = lerp(y0, y1, r as f32 / (rows - 1) as f32); let ph = if r % 2 == 0 { 1.0 } else { -1.0 }; let e = 0.05 + 0.10 * h2(12, r); let m = if k.hi() { 18 } else { 9 };
        let v: Vec<Vec3> = (0..=m).map(|i| { let x = lerp(-1.25 - e, 1.25 + e * 0.6, i as f32 / m as f32); vec3(x, y + 0.018 * (x * 3.0 + r as f32).sin(), ph * 0.052 * ((x + 1.2) / 0.4 * std::f32::consts::PI).cos()) }).collect(); let t = if k.hi() { 0.038 } else { 0.080 };
        k.tube(&v, &[t], if k.hi() { 5 } else { 4 }, [WICKER, SILVER_D, WICKER.k(0.86), SILVER][(r % 4) as usize]) }
    if k.lod == 2 { k.b(vec3(0.0, 0.6, 0.0), vec3(2.5, 1.42, 0.09), 0.0, WICKER.k(0.9)) }
    k.sb(vec3(0.0, 0.42, 0.0), vec3(2.5, 1.80, 0.14));
}

/// Where the wattle of a weir ends: a stout post with the end of the weave lashed to it, held against the current by a raked strut (+Z).
fn weir_post(k: &mut K) {
    k.tube(&[vec3(0.0, -1.2, 0.0), vec3(0.01, 0.5, 0.0), vec3(-0.02, 1.96, 0.02)], &[0.125, 0.12, 0.10], if k.hi() { 10 } else { 6 }, SILVER); k.rod(vec3(-0.02, 1.95, 0.02), vec3(-0.02, 2.0, 0.02), 0.085, 8, SILVER_D);
    k.beam(vec3(0.0, -0.9, 1.35), vec3(0.0, 1.34, 0.10), 0.11, 0.11, 0.012, SILVER_D);
    if k.lod < 2 { for (y, r) in [(1.18f32, 0.150f32), (1.24, 0.156), (1.30, 0.150), (0.42, 0.146), (0.48, 0.146)] { k.ring(vec3(0.0, y, 0.01), r, 0.030, if k.hi() { 14 } else { 8 }, ROPE) } k.pipe(&[vec3(0.13, 1.24, 0.05), vec3(0.20, 0.98, 0.09), vec3(0.17, 0.72, 0.06)], 0.0, 0.020, 5, ROPE) }
    k.sc(Vec3::ZERO, 0.13, 2.0); k.sbr(vec3(0.0, 0.22, 0.72), vec3(0.12, 2.56, 0.12), Quat::from_rotation_arc(Vec3::Y, vec3(0.0, 2.24, -1.25).normalize()));
}

/// The weir's catch: a wicker trap as long as a man, hauled half out of the water on a gallows. Origin = the sill's bed; trap to the south (+Z).
fn basket_hoist(k: &mut K) {
    k.mir(|k| { k.beam(vec3(1.10, -1.4, 0.0), vec3(0.80, 4.30, 0.0), 0.13, 0.13, 0.015, SILVER); k.beam(vec3(1.0, -0.6, 1.0), vec3(0.88, 2.6, 0.0), 0.09, 0.09, 0.0, SILVER_D) });
    k.beam(vec3(-1.25, 4.30, 0.0), vec3(1.25, 4.30, 0.0), 0.15, 0.15, 0.015, SILVER); k.bands(vec3(0.92, 2.0, 0.0), vec3(0.88, 2.8, 0.0), 0.108, 8);
    k.rod(vec3(-0.12, 4.10, 0.0), vec3(0.12, 4.10, 0.0), 0.11, 10, DARK); let hook = vec3(0.0, 3.05, 0.62); k.rod(vec3(0.0, 4.06, 0.1), hook, 0.014, 5, ROPE); k.pipe(&[vec3(0.0, 4.06, -0.1), vec3(0.35, 1.5, -0.12), vec3(0.84, 1.0, -0.05)], 0.0, 0.013, 5, ROPE);
    // trap: hoops and staves, mouth up to the north, tail in the water
    let (a, b) = (vec3(0.0, 2.95, 0.42), vec3(0.0, 0.70, 1.75)); let ax = (b - a).normalize(); let l = a.distance(b);
    k.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, ax), a), |k| { let r = |y: f32| keys(&[(0.0, 0.62), (0.7, 0.50), (1.6, 0.44), (l, 0.10)], y); let ns = if k.hi() { 20 } else { 10 }; let q = if k.hi() { 7 } else { 3 };
        if k.lod < 2 { for i in 0..ns { let g = i as f32 / ns as f32 * std::f32::consts::TAU; let v: Vec<Vec3> = lin(0.0, l, q).iter().map(|y| vec3(g.cos() * r(*y), *y, g.sin() * r(*y))).collect(); k.tube(&v, &[if k.hi() { 0.016 } else { 0.03 }], 4, if i % 3 == 0 { SILVER } else { WICKER }) }
            for i in 0..if k.hi() { 11 } else { 6 } { let y = l * i as f32 / if k.hi() { 11.0 } else { 6.0 }; k.ring(vec3(0.0, y, 0.0), r(y), if i == 0 { 0.045 } else { 0.022 }, 20, WICKER.k(0.85)) } } else { let p: Vec<(f32, f32)> = lin(0.0, l, 4).iter().map(|y| (r(*y), *y)).collect(); k.lathe(Vec3::ZERO, &p, 10, WICKER.k(0.8)) } });
    k.mir(|k| k.sb(vec3(0.94, 1.45, 0.0), vec3(0.20, 5.7, 0.18))); k.sb(vec3(0.0, 4.30, 0.0), vec3(2.5, 0.16, 0.16)); k.sbr((a + b) * 0.5, vec3(0.80, l, 0.80), Quat::from_rotation_arc(Vec3::Y, ax));
}

// ---------------------------------------------------------------- the High Barge: 39 m of river carrier wedged across the gorge, in three pieces that share one frame
/// Pitch of the whole barge: the east end sits higher. Baked in, because props only turn about Y.
pub const TILT: f32 = 0.012;
const FLOOR: f32 = 0.95; const DECK: f32 = 2.25;
fn bw(x: f32) -> f32 { if x > 10.5 { 1.0 - 0.93 * ((x - 10.5) / 9.0).powf(2.4) } else if x < -14.0 { 1.0 - 0.12 * ((-14.0 - x) / 5.5).powi(2) } else { 1.0 } }
fn rise(x: f32) -> f32 { if x > 9.0 { 0.9 * ((x - 9.0) / 10.5).powf(2.2) } else if x < -15.0 { 0.35 * ((-15.0 - x) / 4.5).powi(2) } else { 0.0 } }
fn sheer(x: f32) -> f32 { DECK + 0.5 * ((x - 7.0) / 12.5).max(0.0).powi(2) + 0.2 * ((-12.0 - x) / 7.5).max(0.0).powi(2) }
/// Skin of the hull on the +Z side: u 0 = bottom edge, 0.24 = chine, 1 = gunwale; `o` metres outwards.
fn side(x: f32, u: f32, o: f32) -> Vec3 { let r = rise(x); let (z, y) = if u < 0.24 { let t = u / 0.24; (lerp(2.05, 2.5, t), r + 0.55 * t) } else { let t = (u - 0.24) / 0.76; (lerp(2.5, 2.72, t), lerp(r + 0.55, sheer(x), t)) }; vec3(x, y, z * bw(x) + o) }
/// Surface from `grid`, turned so that it faces `d`.
fn face(m: MeshData, d: Vec3) -> MeshData { let s: Vec3 = m.verts.iter().map(|v| v.n()).sum(); if s.dot(d) >= 0.0 { return m } let mut m = m; for v in &mut m.verts { let n = -v.n(); v.set_n(n) } for c in m.idx.chunks_mut(3) { c.swap(1, 2) } m }

/// Planks, ribs, bottom and floor between x0 and x1. `gone(side, strake or board, plank)` leaves one out; side 0 south, 1 north, 2 bottom and floor.
fn hull(k: &mut K, x0: f32, x1: f32, floor_to: f32, gone: &dyn Fn(i32, i32, i32) -> bool) {
    const L: f32 = 3.25; let np = ((x1 - x0) / L).round() as i32; let ns = 8; let sub = match k.lod { 0 => 4, 1 => 2, _ => 1 };
    for sd in 0..2 { k.at(Mat4::from_scale(vec3(1.0, 1.0, if sd == 0 { 1.0 } else { -1.0 })), |k| { for j in 0..ns { let (u0, u1) = (j as f32 / ns as f32, (j + 1) as f32 / ns as f32);
        for i in 0..np { if gone(sd, j, i) { continue } let id = j * 37 + i + ((x0 + 20.0) as i32) * 5 + sd * 400; let (a, b) = (x0 + L * i as f32 + 0.012, x0 + L * (i + 1) as f32 - 0.012); let w = 0.02 * h2(id, 1);
            let c = if j < 2 { TAR } else if j == ns - 2 { BLUE.k(0.94 + 0.12 * h2(id, 2)) } else if j == ns - 1 { SILVER_D } else if h2(id, 3) < 0.16 { SILVER_D } else { SILVER };
            // outside, laid like clapboard: the lower edge stands proud; then the inside
            let o = grid(&lin(a, b, sub), if k.lod < 2 { &[0.0, 0.5, 1.0] } else { &[0.0, 1.0] }, 40.0, |x, v| if k.lod < 2 { if v < 0.25 { side(x, u0, 0.0) } else if v < 0.75 { side(x, u0, 0.05 + w) } else { side(x, u1, 0.012 + w) } } else { side(x, lerp(u0, u1, v), 0.03) }); k.put(face(o, vec3(0.0, 0.0, 1.0)), c);
            if k.lod < 2 { let n = grid(&[a - 0.012, b + 0.012], &[0.0, 1.0], 40.0, |x, v| side(x, lerp(u0, u1, v), -0.05)); k.put(face(n, vec3(0.0, 0.0, -1.0)), if j == ns - 1 { BLUE.k(0.8) } else { SILVER_D.k(0.94) }) } } }
        // gunwale and ribs
        for i in 0..np { if gone(sd, ns - 1, i) { continue } let (a, b) = (x0 + L * i as f32, x0 + L * (i + 1) as f32); let m = if k.hi() { 2 } else { 1 }; for q in 0..m { let (p0, p1) = (lerp(a, b, q as f32 / m as f32), lerp(a, b, (q + 1) as f32 / m as f32)); k.beam(side(p0, 1.0, -0.02), side(p1, 1.0, -0.02), 0.24, 0.10, 0.015, BLUE.k(0.86)) } }
        if k.lod < 2 { let nr = ((x1 - x0) / 1.3).round() as i32; for i in 0..nr { let x = x0 + 1.3 * (i as f32 + 0.5); if x > 17.5 { continue } k.beam(side(x, 0.26, -0.10), side(x, 0.99, -0.10), 0.13, 0.11, 0.0, SILVER) } } }) }
    // bottom boards, bearers and the floor above them
    let nb = 10; let bs = 4.1 / nb as f32; for j in 0..nb { for i in 0..np { if gone(2, j, i) { continue } let (a, b) = (x0 + L * i as f32, x0 + L * (i + 1) as f32); let z = |x: f32, e: f32| (-2.05 + bs * (j as f32 + e)) * bw(x); let id = j * 31 + i + ((x0 + 20.0) as i32) * 7;
        let d = 0.025 * h2(id, 5); let m = grid(&lin(a, b, sub), &[0.0, 1.0], 40.0, |x, v| vec3(x, rise(x) - d, z(x, v))); k.put(face(m, -Vec3::Y), if h2(id, 6) < 0.3 { TAR.k(1.25) } else { TAR });
        if a > floor_to - 0.5 { continue } let zc = (-2.30 + 0.46 * (j as f32 + 0.5)) * bw((a + b) * 0.5); k.br(vec3((a + b) * 0.5, FLOOR - 0.03, zc), vec3(b.min(floor_to) - a - 0.016, 0.06, 0.445 * bw((a + b) * 0.5)), 0.0, Quat::from_rotation_x(0.012 * j2(id, 7)), if h2(id, 8) < 0.35 { SILVER_D } else { SILVER }) } }
    if k.lod < 2 { let nr = ((x1 - x0) / 1.3).round() as i32; for i in 0..nr { let x = x0 + 1.3 * (i as f32 + 0.5); if x > floor_to { continue } k.b(vec3(x, 0.47 + rise(x) * 0.5, 0.0), vec3(0.14, 0.84 - rise(x), 4.2 * bw(x)), 0.0, SILVER_D) } }
}
/// Side walls as colliders, one box per `l` metres so that they follow the taper.
fn hull_walls(k: &mut K, x0: f32, x1: f32, l: f32) { let n = ((x1 - x0) / l).round().max(1.0) as i32; for i in 0..n { let (a, b) = (lerp(x0, x1, i as f32 / n as f32), lerp(x0, x1, (i + 1) as f32 / n as f32)); let (p, q) = (side(a, 0.8, -0.02), side(b, 0.8, -0.02)); let yaw = -(q.z - p.z).atan2(q.x - p.x); let len = (q - p).length() + 0.06; let r = (rise(a) + rise(b)) * 0.5; let top = (sheer(a) + sheer(b)) * 0.5; for s in [1.0f32, -1.0] { k.sbr(vec3((a + b) * 0.5, (r + top) * 0.5, s * (p.z + q.z) * 0.5), vec3(len, top - r, 0.20), Quat::from_rotation_y(yaw * s)) } } }
fn piece(k: &mut K, x0: f32, f: impl FnOnce(&mut K)) { k.at(rz(TILT) * t(-x0, 0.0, 0.0), f) }

/// West end: the transom is stove in, so you walk in from the ledge; then the cabin, a room with a door at each end.
fn barge_stern(k: &mut K) { piece(k, -13.0, |k| {
    hull(k, -19.5, -6.5, 99.0, &|s, j, i| i == 0 && s < 2 && j > 4 && (s == 0 || j > 6));
    // what is left of the transom
    for (i, z) in [-2.05f32, -1.62, 1.55, 2.0].iter().enumerate() { let h = [1.75, 0.95, 0.55, 1.35][i]; k.br(vec3(-19.42, 0.35 + h * 0.5, *z), vec3(0.09, h, 0.40), 0.01, Quat::from_rotation_z(0.06 * j2(i as i32, 61)), if i % 2 == 0 { BLUE } else { SILVER }) }
    // cabin
    let (a, b, z, y0, y1) = (-16.9f32, -9.6f32, 2.30f32, DECK, 3.22f32); let mid = (a + b) * 0.5;
    k.mir_z(|k| { k.b(vec3(mid, y0 + 0.13, z), vec3(b - a, 0.30, 0.09), 0.01, BLUE); k.b(vec3(mid, y1 - 0.10, z), vec3(b - a, 0.20, 0.09), 0.01, SILVER); for x in [a + 0.35, mid - 0.9, mid + 0.9, b - 0.35] { k.b(vec3(x, (y0 + y1) * 0.5, z), vec3(0.70, y1 - y0, 0.075), 0.0, SILVER) } if k.hi() { for x in [a + 1.62, mid, b - 1.62] { k.b(vec3(x, y0 + 0.31, z + 0.06), vec3(1.0, 0.05, 0.16), 0.01, CREAM.mat(Mat::WoodPainted)) } } });
    for x in [a, b] { k.mir_z(|k| k.b(vec3(x, (FLOOR + y1) * 0.5, 1.50), vec3(0.09, y1 - FLOOR, 1.60), 0.01, SILVER)); k.b(vec3(x, y1 - 0.06, 0.0), vec3(0.11, 0.12, 1.5), 0.0, BLUE); k.mir_z(|k| k.b(vec3(x, (FLOOR + y1) * 0.5, 0.72), vec3(0.14, y1 - FLOOR, 0.10), 0.01, BLUE)) }
    // cambered roof in blue canvas over boards, a stove pipe, a rail of rope fenders
    let n = if k.hi() { 8 } else { 3 }; let cam = |z: f32| 3.24 + 0.26 * (1.0 - (z / 2.55).powi(2)); let top = grid(&lin(a - 0.3, b + 0.3, 3), &lin(-2.55, 2.55, n), 60.0, |x, z| vec3(x, cam(z) + 0.05, z)); k.put(face(top, Vec3::Y), CLOTH); let bot = grid(&[a - 0.3, b + 0.3], &lin(-2.55, 2.55, n), 60.0, |x, z| vec3(x, cam(z) - 0.03, z)); k.put(face(bot, -Vec3::Y), SILVER_D);
    k.mir_z(|k| k.b(vec3(mid, 3.25, 2.55), vec3(b - a + 0.66, 0.13, 0.07), 0.01, SILVER)); for x in [a - 0.32, b + 0.32] { let v: Vec<Vec2> = { let mut v: Vec<Vec2> = lin(-2.55, 2.55, n).iter().map(|z| vec2(*z, cam(*z) + 0.07)).collect(); v.extend(lin(2.55, -2.55, n).iter().map(|z| vec2(*z, cam(*z) - 0.07))); v }; for w in 0..n { let q = [v[w], v[w + 1], v[2 * n + 1 - w - 1], v[2 * n + 1 - w]]; k.ex(&q, 0.05, 0.0, t(x, 0.0, 0.0) * ry(-std::f32::consts::FRAC_PI_2), SILVER) } }
    k.c(vec3(b - 1.2, 3.35, -1.2), 0.10, 0.10, 0.75, 10, 0.0, DARK); k.lathe(vec3(b - 1.2, 4.12, -1.2), &[(0.19, 0.0), (0.17, 0.05), (0.0, 0.16)], 10, DARK); k.bands(vec3(b - 1.2, 3.62, -1.2), vec3(b - 1.2, 3.92, -1.2), 0.108, 10);
    if k.lod < 2 { for x in [-15.4f32, -12.1, -8.3] { let p = side(x, 0.96, 0.10); k.rod(p, p - Vec3::Y * 0.55, 0.016, 4, ROPE); k.lathe(p - Vec3::Y * 1.25, &[(0.05, 0.0), (0.13, 0.08), (0.15, 0.35), (0.12, 0.64), (0.04, 0.72)], 8, ROPE.k(0.82)) } }
    // inside: a bench bed along the north wall
    k.b(vec3(-14.9, FLOOR + 0.24, -1.78), vec3(2.6, 0.48, 0.85), 0.015, SILVER_D); k.rb(vec3(-14.9, FLOOR + 0.55, -1.78), vec3(2.5, 0.16, 0.80), 0.06, 1, CLOTH.k(1.15)); k.b(vec3(-16.52, FLOOR + 0.30, -1.78), vec3(0.60, 0.60, 0.85), 0.015, BLUE);
    // colliders
    k.sb(vec3(-13.0, FLOOR - 0.08, 0.0), vec3(13.0, 0.16, 4.7)); k.sb(vec3(-13.0, 0.06, 0.0), vec3(12.4, 0.12, 4.0)); hull_walls(k, -16.25, -6.5, 4.9); k.sb(vec3(mid, 3.36, 0.0), vec3(b - a + 0.6, 0.22, 5.1));
    k.mir_z(|k| { k.sb(vec3(mid, y0 + 0.14, z), vec3(b - a, 0.30, 0.12)); for x in [a + 0.35, mid - 0.9, mid + 0.9, b - 0.35] { k.sb(vec3(x, 2.73, z), vec3(0.70, 0.98, 0.12)) } for x in [a, b] { k.sb(vec3(x, (FLOOR + y1) * 0.5, 1.50), vec3(0.14, y1 - FLOOR, 1.60)) } }); k.sb(vec3(-15.215, FLOOR + 0.30, -1.78), vec3(3.23, 0.60, 0.85)); // bed and locker, up to the wall: no gap to get wedged in
}) }
/// The hold: open to the sky, and in one place to the river. Three boards are gone; below them is deep water.
fn barge_hold(k: &mut K) { piece(k, 0.0, |k| {
    hull(k, -6.5, 6.5, 99.0, &|s, j, i| (s == 2 && i == 2 && (4..7).contains(&j)) || (s == 0 && i == 0 && j == 4) || (s == 1 && i == 3 && (3..5).contains(&j)));
    if k.hi() { for (z, l) in [(-0.62f32, 0.5f32), (0.18, 0.8)] { k.br(vec3(0.02 + l * 0.5, FLOOR - 0.10, z), vec3(l, 0.055, 0.40), 0.0, Quat::from_rotation_z(-0.16), SILVER_D) } }
    // a length of blue sailcloth over the south side, hanging well below the hull: the colour you see from the path
    let n = if k.hi() { 14 } else if k.lod == 1 { 7 } else { 3 }; let m = grid(&lin(0.0, 1.0, n), &lin(0.0, 1.0, if k.hi() { 9 } else { 4 }), 70.0, |u, v| { let x = -4.9 + 3.9 * u; let fold = 0.10 * (u * 17.0).sin() * (0.25 + v); let drop = 3.9 + 1.0 * (u * 3.0).sin() - 1.3 * u; if v < 0.15 { vec3(x, sheer(x) + 0.09 - 0.5 * (0.15 - v), 2.45 + 0.42 * v / 0.15) } else { let q = (v - 0.15) / 0.85; vec3(x + 0.25 * q, sheer(x) + 0.09 - drop * q, 2.90 + fold + 0.10 * q) } }); k.put(sheet2(m), CLOTH);
    let c = vec3(1.7, -2.7, 0.23); k.br(c, Vec3::splat(0.95), 0.02, Quat::from_rotation_y(0.5), SILVER); k.br(c + Vec3::Y * 0.02, vec3(1.0, 0.14, 1.0), 0.01, Quat::from_rotation_y(0.5), BLUE); k.rod(c + Vec3::Y * 1.25, vec3(1.7, 1.02, 0.23), 0.02, 5, ROPE); k.b(vec3(1.7, 1.06, 0.23), vec3(0.16, 0.16, 2.3), 0.02, SILVER_D);
    for i in 0..4 { let a = 0.5 + std::f32::consts::FRAC_PI_4 + i as f32 * std::f32::consts::FRAC_PI_2; let d = vec3(a.cos(), 0.0, a.sin()) * 0.69; k.rod(c + Vec3::Y * 1.27, c + d + Vec3::Y * 0.48, 0.018, 4, ROPE); k.rod(c + d + Vec3::Y * 0.48, c + d - Vec3::Y * 0.5, 0.018, 4, ROPE) }
    k.sbr(c, Vec3::splat(0.95), Quat::from_rotation_y(0.5)); k.sb(vec3(1.7, 1.06, 0.23), vec3(0.16, 0.16, 2.3));
    k.mir_z(|k| if k.lod < 2 { for x in [-6.0f32, 5.6] { let p = side(x, 0.96, 0.10); k.rod(p, p - Vec3::Y * 0.5, 0.016, 4, ROPE); k.lathe(p - Vec3::Y * 1.2, &[(0.05, 0.0), (0.13, 0.08), (0.15, 0.35), (0.12, 0.64), (0.04, 0.72)], 8, ROPE.k(0.82)) } });
    // floor round the hole: x 0..3.25, z -0.46..0.92
    k.sb(vec3(-3.25, FLOOR - 0.08, 0.0), vec3(6.5, 0.16, 4.7)); k.sb(vec3(4.875, FLOOR - 0.08, 0.0), vec3(3.25, 0.16, 4.7)); k.sb(vec3(1.625, FLOOR - 0.08, -1.405), vec3(3.25, 0.16, 1.89)); k.sb(vec3(1.625, FLOOR - 0.08, 1.635), vec3(3.25, 0.16, 1.43));
    k.sb(vec3(-3.25, 0.06, 0.0), vec3(6.5, 0.12, 4.1)); k.sb(vec3(4.875, 0.06, 0.0), vec3(3.25, 0.12, 4.1)); hull_walls(k, -6.5, 6.5, 6.5);
}) }
/// East end: mast, steps up to the foredeck, and off over the bow on to the rock.
fn barge_bow(k: &mut K) { piece(k, 13.0, |k| {
    hull(k, 6.5, 19.5, 12.6, &|s, j, i| s == 1 && i == 0 && j == 5);
    // foredeck, its bulkhead, stem post
    let nb = if k.lod == 0 { 20 } else { 7 }; for i in 0..nb { let l = (18.9 - 12.5) / nb as f32; let x = 12.5 + l * (i as f32 + 0.5); let w = (2.62 * bw(x + l * 0.5) - 0.02).max(0.1); k.b(vec3(x, DECK - 0.04, 0.0), vec3(l - 0.015, 0.08, w * 2.0), 0.008, if h2(i, 71) < 0.3 { SILVER_D } else { SILVER }) }
    for i in 0..9 { let z = -2.2 + 0.55 * i as f32; k.b(vec3(12.52, (FLOOR + DECK) * 0.5, z), vec3(0.07, DECK - FLOOR, 0.53), 0.01, if i % 4 == 1 { BLUE } else { SILVER_D }) } k.beam(vec3(18.9, 0.55, 0.0), vec3(19.75, 3.15, 0.0), 0.26, 0.30, 0.03, SILVER); k.b(vec3(19.72, 3.2, 0.0), vec3(0.40, 0.12, 0.34), 0.02, BLUE);
    // steps on the south side
    for i in 0..3 { let y = FLOOR + 0.325 * (i + 1) as f32; k.b(vec3(11.25 + 0.42 * i as f32, y - 0.04, 1.35), vec3(0.42, 0.08, 1.3), 0.01, SILVER); k.mir_at(1.35, |k| k.b(vec3(11.25 + 0.42 * i as f32, (y + FLOOR) * 0.5 - 0.04, 0.62), vec3(0.42, y - FLOOR - 0.06, 0.05), 0.0, SILVER_D)) }
    // mast, boom and furled sail, high enough to walk beneath
    let mz = -0.2; k.cone(vec3(9.2, 0.5, mz), vec3(9.0, 11.2, mz), 0.17, 0.09, 10, SILVER); k.bands(vec3(9.17, 2.4, mz), vec3(9.15, 3.2, mz), 0.19, 10); k.ball(vec3(9.0, 11.28, mz), 0.14, 8, BLUE); let (a, b) = (vec3(8.9, 3.75, mz), vec3(2.2, 4.35, mz)); k.cone(a, b, 0.09, 0.06, 8, SILVER_D);
    let n = if k.hi() { 16 } else { 5 }; let v: Vec<Vec3> = lin(0.03, 0.95, n).iter().map(|f| a.lerp(b, *f) + Vec3::Y * 0.20).collect(); let r: Vec<f32> = (0..=n).map(|i| 0.23 * (1.0 - 0.45 * i as f32 / n as f32) * if i % 3 == 0 && k.hi() { 0.72 } else { 1.0 }).collect(); k.tube(&v, &r, 9, CLOTH);
    if k.lod < 2 { for i in 0..6 { let f = 0.03 + 0.92 * (i * 3) as f32 / 16.0; let c = a.lerp(b, f.min(0.95)) + Vec3::Y * 0.12; k.b(c, vec3(0.05, 0.50 - 0.03 * i as f32, 0.40 - 0.03 * i as f32), 0.02, ROPE) } }
    let m = vec3(9.02, 10.6, mz); k.rod(m, vec3(19.4, 3.1, 0.0), 0.014, 4, ROPE); k.rod(m, side(6.9, 1.0, 0.0), 0.014, 4, ROPE); k.rod(m, side(6.9, 1.0, 0.0) * vec3(1.0, 1.0, -1.0), 0.014, 4, ROPE); k.rod(m, b + Vec3::Y * 0.1, 0.012, 4, ROPE);
    // dressed overall: flags from the masthead to the stem and back over the hold
    if k.lod < 2 { let top = vec3(9.02, 11.0, mz); for (e, n, sag) in [(vec3(19.4, 3.4, 0.0), 11, 0.7f32), (vec3(-15.5, 4.4, mz), 24, 1.5)] { let at = |f: f32| top.lerp(e, f) - Vec3::Y * sag * 4.0 * f * (1.0 - f); let m = if k.hi() { 8 } else { 4 }; for i in 0..m { k.rod(at(i as f32 / m as f32), at((i + 1) as f32 / m as f32), 0.014, 3, ROPE) }
        for i in 1..n { let f = i as f32 / n as f32; let (a, b) = (at(f - 0.011), at(f + 0.011)); let w = 0.06 * j2(i, 91); let tip = (a + b) * 0.5 + vec3(0.03, -0.72, w); let m = grid(&[0.0, 1.0], &[0.0, 1.0], 60.0, |u, v| a.lerp(b, u).lerp(tip + (b - a) * (u - 0.5) * 0.25, v)); k.put(sheet2(m), [CLOTH, CREAM.mat(Mat::Fabric), RAG][(i % 3) as usize]) } } }
    // her name, on both bows
    let yaw = -((side(13.6, 0.8, 0.0).z - side(10.6, 0.8, 0.0).z) / 3.0).atan(); for s in [1.0f32, -1.0] { let q = side(12.1, 0.80, 0.09); k.at(t(q.x, q.y, q.z * s) * ry(if s > 0.0 { std::f32::consts::PI + yaw } else { -yaw }), |k| { k.board(Vec3::ZERO, 3.3, 0.50, 0.05, CREAM.mat(Mat::WoodPainted), Some(SILVER)); k.text(vec3(0.0, 0.0, -0.03), "EVEN KEEL", 0.30, 0.015, INK) }) }
    k.sb(vec3(9.55, FLOOR - 0.08, 0.0), vec3(6.1, 0.16, 4.7)); k.sb(vec3(9.0, 0.06, 0.0), vec3(5.0, 0.12, 4.1)); k.sb(vec3(14.0, DECK - 0.65, 0.0), vec3(3.0, 1.30, 4.6)); k.sb(vec3(16.5, DECK - 0.45, 0.0), vec3(2.0, 0.90, 3.4)); k.sb(vec3(18.3, DECK - 0.30, 0.0), vec3(1.6, 0.60, 1.5)); hull_walls(k, 6.5, 12.5, 6.0); hull_walls(k, 12.5, 18.8, 2.1);
    k.sramp(vec3(10.75, FLOOR, 1.35), vec3(12.5, DECK, 1.35), 1.3, 0.12); k.sc(vec3(9.1, FLOOR, mz), 0.18, 9.5);
}) }

// ---------------------------------------------------------------- the pump hall: 30 m wide, bays of 10 m along Z, y 0 = the river
const WALL: S = s(Mat::Concrete, 0xDCD5C2);
const SLATE: S = s(Mat::WoodPainted, 0x48607F);
const MOSS: S = s(Mat::WoodRough, 0x56603F);
const IRON: S = s(Mat::MetalPainted, 0x3F5670);

/// Wall in the XY plane at z = 0, from x0 to x1, with one round-headed opening (centre, half width, spring line). `top(x)` is its upper edge.
fn arch_wall(k: &mut K, x0: f32, x1: f32, th: f32, (c, hw, spring): (f32, f32, f32), top: &dyn Fn(f32) -> f32) {
    let base = -1.4; let n = match k.lod { 0 => 12, 1 => 8, _ => 4 }; let head = |x: f32| spring + (hw * hw - (x - c) * (x - c)).max(0.0).sqrt(); let h = th * 0.5;
    for (a, b) in [(x0, c - hw), (c + hw, x1)] { if b - a > 0.02 { let xs = lin(a, b, if k.hi() { 4 } else { 1 }); for q in [-1.0f32, 1.0] { let m = grid(&xs, &[0.0, 1.0], 40.0, |x, v| vec3(x, lerp(base, top(x), v), q * h)); k.put(face(m, vec3(0.0, 0.0, q)), WALL) } } }
    let xs: Vec<f32> = (0..=n).map(|i| c - hw * (i as f32 / n as f32 * std::f32::consts::PI).cos()).collect(); for q in [-1.0f32, 1.0] { let m = grid(&xs, &[0.0, 1.0], 40.0, |x, v| vec3(x, lerp(head(x), top(x), v), q * h)); k.put(face(m, vec3(0.0, 0.0, q)), WALL) }
    let m = grid(&xs, &[-1.0, 1.0], 60.0, |x, v| vec3(x, head(x), v * h)); k.put(face(m, -Vec3::Y), WALL.k(0.8)); for q in [-1.0f32, 1.0] { let m = grid(&[-1.0, 1.0], &[0.0, 1.0], 40.0, |u, v| vec3(c + q * hw, lerp(base, spring, v), u * h)); k.put(face(m, vec3(-q, 0.0, 0.0)), WALL.k(0.86)) }
    // dressed stones round the head, and the river's own line: dark and mossy to a hand above the water
    if k.lod < 2 { let v = if k.hi() { 11 } else { 5 }; for i in 0..v { let a = (i as f32 + 0.5) / v as f32 * std::f32::consts::PI; let d = vec3(-a.cos(), a.sin(), 0.0); let key = i == v / 2; k.br(vec3(c, spring, 0.0) + d * (hw + 0.24), vec3(if key { 0.62 } else { 0.50 }, hw * 3.05 / v as f32, th + if key { 0.20 } else { 0.12 }), 0.02, Quat::from_rotation_z(-a + std::f32::consts::PI), if key { SLATE.mat(Mat::Concrete) } else { STONE }) } }
    for (a, b) in [(x0, c - hw), (c + hw, x1)] { if b - a > 0.02 { k.b(vec3((a + b) * 0.5, -0.45, 0.0), vec3(b - a + 0.02, 1.9, th + 0.14), 0.02, STONE.k(0.52)); k.b(vec3((a + b) * 0.5, 0.56, 0.0), vec3(b - a + 0.02, 0.16, th + 0.10), 0.0, MOSS) } }
}
fn roof_y(x: f32) -> f32 { 20.0 - x.abs() * (10.0 / 15.0) }
/// One bay of ten metres. Both long walls have two arches down to the water; the third arch from the north on the west side takes the boardwalk at y 4.
fn hall_bay(k: &mut K) {
    for sx in [-1.0f32, 1.0] { for z in [-2.5f32, 2.5] { k.at(t(sx * 14.6, 0.0, z) * ry(std::f32::consts::FRAC_PI_2), |k| arch_wall(k, -2.5, 2.5, 0.8, (0.0, 1.7, 5.4), &|_| 10.2)) }
        k.b(vec3(sx * 15.05, 9.95, 0.0), vec3(0.7, 0.35, 10.0), 0.03, STONE); for z in [-5.0f32, 0.0] { k.b(vec3(sx * 15.15, 4.2, z), vec3(0.5, 11.2, 0.9), 0.04, WALL.k(0.93)) }
        k.sb(vec3(sx * 14.6, 4.4, 0.0), vec3(0.8, 11.6, 1.6)); for z in [-4.6f32, 4.6] { k.sb(vec3(sx * 14.6, 4.4, z), vec3(0.8, 11.6, 0.8)) } k.sb(vec3(sx * 14.6, 8.65, 0.0), vec3(0.8, 3.1, 10.0)); }
    // slates in courses, boards beneath, an open lantern along the ridge
    k.mir(|k| { let n = match k.lod { 0 => 13, 1 => 6, _ => 1 }; let (a, b) = (1.3f32, 16.0f32); for i in 0..n { let (x0, x1) = (lerp(a, b, i as f32 / n as f32), lerp(a, b, (i + 1) as f32 / n as f32)); let lift = if k.lod < 2 { 0.10 } else { 0.0 }; let m = if k.hi() { 4 } else { 1 };
            for j in 0..m { let (z0, z1) = (-5.0 + 10.0 * j as f32 / m as f32, -5.0 + 10.0 * (j + 1) as f32 / m as f32); let id = i * 7 + j; let drop = if k.hi() && h2(id, 95) < 0.07 { 0.16 } else { 0.0 }; let g = grid(&[x0, x1 + 0.12], &[z0, z1], 40.0, |x, z| vec3(x, roof_y(x) + 0.12 + lift * ((x - x0) / (x1 - x0)) - drop * ((x - x0) / (x1 - x0)), z)); k.put(face(g, Vec3::Y), if h2(id, 96) < 0.13 { MOSS } else { SLATE.k(0.90 + 0.2 * h2(id, 97)) }); if lift > 0.0 { let e = grid(&[z0, z1], &[0.0, 1.0], 40.0, |z, v| vec3(x1 + 0.12, roof_y(x1 + 0.12) + 0.12 + lift * v, z)); k.put(face(e, Vec3::X), SLATE.k(0.6)) } } }
        let g = grid(&[a, b], &[-5.0, 5.0], 40.0, |x, z| vec3(x, roof_y(x) - 0.06, z)); k.put(face(g, -Vec3::Y), SILVER_D); for x in [4.5f32, 8.0, 11.5] { k.b(vec3(x, roof_y(x) - 0.20, 0.0), vec3(0.20, 0.24, 10.0), 0.0, SILVER) }
        k.b(vec3(1.32, 20.15, 0.0), vec3(0.14, 1.9, 0.14), 0.0, SILVER); if k.lod < 2 { for z in [-3.3f32, 3.3] { k.b(vec3(1.32, 20.15, z), vec3(0.14, 1.9, 0.14), 0.0, SILVER) } } let g = grid(&[0.0, 1.9], &[-5.0, 5.0], 40.0, |x, z| vec3(x, 21.75 - x * 0.45, z)); k.put(sheet2(g), SLATE);
        let (p, q) = (vec2(1.2, roof_y(1.2)), vec2(16.0, roof_y(16.0))); let d = q - p; k.sbr(vec3((p.x + q.x) * 0.5, (p.y + q.y) * 0.5, 0.0), vec3(d.length(), 0.24, 10.0), Quat::from_rotation_z(d.y.atan2(d.x)));
    });
    // truss on the bay's north edge
    k.b(vec3(0.0, 10.25, -5.0), vec3(29.4, 0.42, 0.34), 0.02, SILVER); k.b(vec3(0.0, 15.0, -5.0), vec3(0.34, 9.6, 0.30), 0.02, SILVER); k.mir(|k| { k.beam(vec3(0.3, 19.6, -5.0), vec3(14.6, 10.1, -5.0), 0.30, 0.36, 0.0, SILVER); k.beam(vec3(0.3, 11.0, -5.0), vec3(7.2, 14.7, -5.0), 0.24, 0.24, 0.0, SILVER_D); k.beam(vec3(14.3, 7.8, -5.0), vec3(12.2, 10.1, -5.0), 0.24, 0.24, 0.0, SILVER_D) });
}
/// Gable: the arch the Low Road runs through, a round window, a painted board. Front = outside = -Z.
fn hall_end(k: &mut K) {
    arch_wall(k, -15.0, 15.0, 0.9, (0.0, 3.0, 4.6), &|x| roof_y(x) + 0.05); k.mir(|k| { k.beam(vec3(0.0, 20.25, -0.2), vec3(16.0, 9.6, -0.2), 0.30, 1.1, 0.02, STONE); for x in [7.0f32, 14.6] { k.b(vec3(x, 4.0, -0.55), vec3(0.9, 11.0, 0.5), 0.04, WALL.k(0.93)) } });
    let c = vec3(0.0, 13.2, -0.50); k.at(t(c.x, c.y, c.z) * rx(std::f32::consts::FRAC_PI_2), |k| { k.ring(Vec3::ZERO, 2.0, 0.22, 22, STONE); k.c(vec3(0.0, -0.03, 0.0), 1.95, 1.95, 0.06, 22, 0.0, GLASS_D.mat(Mat::Concrete)); k.around(6, |k, _| k.b(vec3(1.0, -0.05, 0.0), vec3(1.9, 0.10, 0.10), 0.0, SILVER)) });
    k.board(vec3(0.0, 9.35, -0.55), 7.4, 1.1, 0.08, CREAM.mat(Mat::WoodPainted), Some(SLATE)); k.text(vec3(0.0, 9.35, -0.61), "FIVE PUMPS", 0.66, 0.03, INK);
    k.mir(|k| { k.sb(vec3(9.0, 4.4, 0.0), vec3(12.0, 11.6, 0.9)); k.sb(vec3(5.0, 13.4, 0.0), vec3(8.0, 6.4, 0.9)) }); k.sb(vec3(0.0, 8.9, 0.0), vec3(6.0, 2.6, 0.9)); k.sb(vec3(0.0, 14.2, 0.0), vec3(8.0, 8.0, 0.9));
}
/// The room behind the count: a buttress like any other from outside. 8 m x 8 m, a crouching way in on -X, a square hole in the roof beneath the sixth cowl.
fn hall_room(k: &mut K) {
    let (h, w) = (4.0f32, 0.6f32); for (c, z) in [(vec3(0.0, 1.7, -h + w * 0.5), vec3(8.0, 6.4, w)), (vec3(0.0, 1.7, h - w * 0.5), vec3(8.0, 6.4, w)), (vec3(h - w * 0.5, 1.7, 0.0), vec3(w, 6.4, 6.8)), (vec3(-h + w * 0.5, 1.7, -2.15), vec3(w, 6.4, 2.5)), (vec3(-h + w * 0.5, 1.7, 2.15), vec3(w, 6.4, 2.5)), (vec3(-h + w * 0.5, 3.525, 0.0), vec3(w, 2.75, 1.8)), (vec3(-1.95, 5.0, 0.0), vec3(2.7, 0.3, 6.8)), (vec3(2.35, 5.0, 0.0), vec3(1.9, 0.3, 6.8)), (vec3(0.4, 5.0, -2.2), vec3(2.0, 0.3, 2.4)), (vec3(0.4, 5.0, 2.2), vec3(2.0, 0.3, 2.4))] { k.b(c, z, 0.03, if z.y < 1.0 { SILVER_D } else { WALL.k(0.93) }); k.sb(c, z) }
    k.b(vec3(0.0, 0.02, 0.0), vec3(6.8, 0.20, 6.8), 0.0, SILVER); k.sb(vec3(0.0, 0.02, 0.0), vec3(6.8, 0.20, 6.8));
    for z in [-0.98f32, 0.98] { k.b(vec3(-4.35, 0.825, z), vec3(1.5, 2.65, 0.20), 0.02, STONE.k(0.6)); k.sb(vec3(-4.35, 0.825, z), vec3(1.5, 2.65, 0.2)) } k.b(vec3(-4.35, 2.25, 0.0), vec3(1.5, 0.2, 2.2), 0.02, STONE.k(0.6)); k.sb(vec3(-4.35, 2.25, 0.0), vec3(1.5, 0.2, 2.2));
    // the sixth pump's desk: five handles worn bright, the sixth still in its paint, and a lamp that is always lit
    k.b(vec3(1.2, 0.62, 2.9), vec3(3.4, 1.0, 0.7), 0.03, IRON); for i in 0..6 { let x = -0.2 + 0.56 * i as f32; k.rod(vec3(x, 1.1, 2.75), vec3(x, 1.62, 2.55), 0.03, 6, if i == 5 { RAG.mat(Mat::MetalPainted) } else { CHROME }); k.ball(vec3(x, 1.65, 2.54), 0.06, 8, if i == 5 { RAG.mat(Mat::MetalPainted) } else { CHROME }) } k.sb(vec3(1.2, 0.62, 2.9), vec3(3.4, 1.0, 0.7)); k.ball(vec3(-2.6, 3.6, 2.8), 0.20, 10, LAMP); k.rod(vec3(-2.6, 3.7, 2.8), vec3(-2.6, 4.85, 2.8), 0.02, 5, DARK);
}
/// A pump's river wheel, 9.4 m across, turning about X; origin at its axle, which lies at the water's level. It stands in brick cheeks.
fn wheel(k: &mut K) {
    let r = 4.6; for x in [-0.62f32, 0.62] { k.at(t(x, 0.0, 0.0) * rz(std::f32::consts::FRAC_PI_2), |k| { k.ring(Vec3::ZERO, r, 0.13, 40, IRON); k.ring(Vec3::ZERO, 3.3, 0.08, 32, IRON.k(0.9)); k.c(vec3(0.0, -0.12, 0.0), 0.62, 0.62, 0.24, 16, 0.02, IRON.k(0.85)) }); let n = if k.lod == 2 { 6 } else { 10 }; for i in 0..n { let a = i as f32 / n as f32 * std::f32::consts::TAU; let d = vec3(0.0, a.sin(), a.cos()); k.beam(vec3(x, 0.0, 0.0) + d * 0.5, vec3(x, 0.0, 0.0) + d * r, 0.12, 0.17, 0.0, SILVER) } }
    let n = if k.lod == 2 { 10 } else { 20 }; for i in 0..n { let a = i as f32 / n as f32 * std::f32::consts::TAU; let d = vec3(0.0, a.sin(), a.cos()); let q = Quat::from_rotation_x(-a); let c = if d.y < 0.05 { SILVER_D.k(0.62) } else if h2(i, 99) < 0.2 { MOSS } else { SILVER }; k.br(d * (r - 0.55), vec3(1.5, 0.07, 1.5), 0.0, q, c); if k.hi() { k.br(d * (r - 1.35), vec3(1.30, 0.30, 0.06), 0.0, q * Quat::from_rotation_x(0.5), c.k(0.9)) } }
    k.rod(vec3(-2.0, 0.0, 0.0), vec3(2.0, 0.0, 0.0), 0.17, 12, CHROME.k(0.8)); for x in [-1.55f32, 1.55] { k.b(vec3(x, -2.5, 0.0), vec3(0.75, 5.4, 1.7), 0.04, STONE.k(0.72)); k.b(vec3(x, 0.32, 0.0), vec3(0.62, 0.30, 1.0), 0.04, IRON); k.sb(vec3(x, -2.4, 0.0), vec3(0.75, 5.7, 1.7)) }
    for i in 0..3 { k.sbr(Vec3::ZERO, vec3(1.45, 9.3, 4.6), Quat::from_rotation_x(i as f32 * std::f32::consts::FRAC_PI_3)) }
}
/// Heron-necked draught cowl, 11 m, with a beak and a crest; looks along -Z, stands on the roof's slope.
/// Five metres of rail for the edge of a deck: three posts pegged to the boards, a top bar worn by hands, and a rope that sags below it. 1.05 m high: one can jump it.
fn deck_rail(k: &mut K) {
    for (i, x) in [-2.38f32, 0.0, 2.38].into_iter().enumerate() { let l = 0.03 * j2(131, i as i32); k.rod(vec3(x, -0.04, 0.0), vec3(x + l, 1.12 + 0.05 * h2(132, i as i32), 0.0), 0.065, 8, SILVER_D) }
    k.rod(vec3(-2.5, 1.0, 0.0), vec3(2.5, 1.0, 0.0), 0.05, 8, SILVER); if k.lod == 2 { k.sb(vec3(0.0, 0.52, 0.0), vec3(5.0, 1.04, 0.12)); return }
    let n = if k.hi() { 8 } else { 4 }; for s in [-1.0f32, 1.0] { let at = |f: f32| vec3(s * 2.38 * f, 0.60 - 0.13 * (1.0 - (2.0 * f - 1.0).powi(2)), 0.0); for i in 0..n { k.rod(at(i as f32 / n as f32), at((i + 1) as f32 / n as f32), 0.022, 5, CREAM) } }
    k.sb(vec3(0.0, 0.52, 0.0), vec3(5.0, 1.04, 0.12))
}
/// Three worn slabs that a flight of stairs stands on where its foot is in shallow water; the top is 10 cm above the water line, clear of the waves.
fn stair_foot(k: &mut K) { for (i, z) in [-0.92f32, 0.0, 0.92].into_iter().enumerate() { let o = 0.06 * j2(121, i as i32); k.b(vec3(o, -0.21, z), vec3(2.3, 0.62 - 0.02 * i as f32, 0.88), 0.05, STONE.k(0.92 + 0.12 * h2(122, i as i32))) } k.sb(vec3(0.0, -0.21, 0.0), vec3(2.3, 0.62, 2.72)) }
fn cowl(k: &mut K) {
    k.b(vec3(0.0, -0.1, 0.0), vec3(2.6, 1.8, 2.6), 0.05, STONE); let n = if k.hi() { 14 } else if k.lod == 1 { 8 } else { 5 }; let pts: Vec<Vec3> = (0..=n).map(|i| { let f = i as f32 / n as f32; vec3(0.0, keys(&[(0.0, 0.6), (0.62, 8.6), (0.85, 10.6), (1.0, 10.0)], f), keys(&[(0.0, 0.0), (0.45, 0.45), (0.72, 0.1), (1.0, -2.3)], f)) }).collect(); let r: Vec<f32> = (0..=n).map(|i| key(&[(0.0, 0.95), (0.3, 0.62), (0.75, 0.60), (1.0, 1.05)], i as f32 / n as f32)).collect(); k.tube(&pts, &r, 14, BLUE.mat(Mat::MetalPainted));
    k.cone(vec3(0.0, 10.05, -2.2), vec3(0.0, 9.2, -4.4), 0.62, 0.06, 10, CREAM); k.ex(&[vec2(0.0, 0.0), vec2(2.3, 0.75), vec2(1.7, 1.25), vec2(0.0, 0.5)], 0.08, 0.0, t(0.0, 10.7, 0.0) * ry(-std::f32::consts::FRAC_PI_2), SLATE); for y in [1.2f32, 4.4, 7.6] { k.ring(vec3(0.0, y, keys(&[(0.6, 0.0), (6.0, 0.45), (8.6, 0.2)], y)), 0.78, 0.07, 14, IRON) }
    k.sc(vec3(0.0, -1.0, 0.0), 0.95, 11.0);
}

// ---------------------------------------------------------------- craft
/// Rope ferry: a decked raft on two canoes, a railing on both long sides, a wheel on the rope and the bell that calls it. Travels along X; y 0 = the river.
fn ferry(k: &mut K) {
    k.mir_z(|k| { k.at(t(0.0, 0.0, 1.45), |k| { let m = grid(&lin(-3.4, 3.4, if k.hi() { 12 } else { 5 }), &lin(-1.0, 1.0, if k.hi() { 6 } else { 3 }), 60.0, |x, v| { let f = 1.0 - (x / 3.45).abs().powi(4); vec3(x, 0.30 - 0.75 * f * (1.0 - v * v) + 0.22 * (1.0 - f), v * 0.52 * f.max(0.04)) }); k.put(face(m, -Vec3::Y), TAR) });
        for x in [-2.6f32, -0.9, 0.9, 2.6] { k.b(vec3(x, 0.98, 1.92), vec3(0.09, 1.1, 0.09), 0.01, SILVER) } k.b(vec3(0.0, 1.50, 1.92), vec3(5.5, 0.08, 0.13), 0.015, BLUE); k.b(vec3(0.0, 1.0, 1.92), vec3(5.4, 0.05, 0.05), 0.0, SILVER_D); k.sb(vec3(0.0, 1.0, 1.92), vec3(5.4, 1.1, 0.10)) });
    let n = if k.lod == 2 { 6 } else { 20 }; let l = 6.6 / n as f32; for i in 0..n { let x = -3.3 + l * (i as f32 + 0.5); k.b(vec3(x, 0.38, 0.05 * j2(i, 101)), vec3(l - 0.025, 0.08, 4.0), 0.0, if h2(i, 102) < 0.25 { SILVER_D } else { SILVER }) } k.sb(vec3(0.0, 0.32, 0.0), vec3(6.6, 0.20, 4.0));
    k.b(vec3(0.0, 1.75, -1.92), vec3(0.16, 2.8, 0.16), 0.015, SILVER); k.at(t(0.0, 3.0, -1.92) * rx(std::f32::consts::FRAC_PI_2), |k| { k.ring(Vec3::ZERO, 0.42, 0.06, 18, IRON); k.around(5, |k, _| k.b(vec3(0.2, 0.0, 0.0), vec3(0.42, 0.05, 0.05), 0.0, IRON)) }); k.b(vec3(1.4, 1.65, 1.92), vec3(0.10, 2.5, 0.10), 0.01, SILVER); k.lathe(vec3(1.4, 2.34, 1.62), &[(0.22, 0.0), (0.19, 0.06), (0.13, 0.22), (0.08, 0.30), (0.0, 0.33)], 14, AMBER); k.rod(vec3(1.4, 2.8, 1.95), vec3(1.4, 2.72, 1.55), 0.03, 5, SILVER);
    k.b(vec3(-1.9, 0.66, 1.35), vec3(1.6, 0.46, 0.5), 0.02, SILVER_D); k.sb(vec3(-1.9, 0.66, 1.35), vec3(1.6, 0.46, 0.5)); k.bands(vec3(3.2, 0.42, 1.92), vec3(3.2, 1.5, 1.92), 0.06, 8); k.bands(vec3(-3.2, 0.42, 1.92), vec3(-3.2, 1.5, 1.92), 0.06, 8);
}
/// The ferry's rope, 66 m along X between two braced posts; hangs to 3 m over the river. Origin in the middle, y 0 = the river.
fn ferry_rope(k: &mut K) {
    let y = |x: f32| 3.0 + 2.4 * (x / 33.0).powi(2); let n = if k.lod == 2 { 6 } else { 18 }; let v: Vec<Vec3> = lin(-33.0, 33.0, n).iter().map(|x| vec3(*x, y(*x), 0.0)).collect(); k.tube(&v, &[if k.lod == 2 { 0.05 } else { 0.035 }], 5, ROPE);
    k.mir(|k| { k.b(vec3(33.0, 2.6, 0.0), vec3(0.34, 6.8, 0.34), 0.04, SILVER); k.beam(vec3(35.4, -0.2, 0.0), vec3(33.1, 4.6, 0.0), 0.2, 0.2, 0.02, SILVER_D); k.bands(vec3(33.0, 3.6, 0.0), vec3(33.0, 4.7, 0.0), 0.27, 10); k.b(vec3(33.0, 6.1, 0.0), vec3(0.5, 0.14, 0.5), 0.03, BLUE); k.sb(vec3(33.0, 2.6, 0.0), vec3(0.36, 6.8, 0.36)) });
}
/// Punt, 6.4 m along X, flat ends closed by a board each; it lies in the water over its whole length. y 0 = the river.
fn punt(k: &mut K, c: S) {
    punt_hull(k, c, TAR); k.sb(vec3(0.0, 0.0, 0.0), vec3(5.4, 0.36, 1.4)); k.mir_z(|k| k.sb(vec3(0.0, 0.24, 0.70), vec3(5.6, 0.36, 0.10))); for x in [-2.75f32, 2.75] { k.sb(vec3(x, 0.30, 0.0), vec3(0.95, 0.30, 1.3)) }
}
/// The bare boat: sides `c`, underside `under`.
fn punt_hull(k: &mut K, c: S, under: S) {
    let w = |x: f32| 0.72 - 0.16 * (x / 3.2).abs().powi(3); let y = |x: f32| -0.18 + 0.13 * ((x.abs() - 1.9).max(0.0) / 1.3).powi(2); let xs = lin(-3.2, 3.2, match k.lod { 0 => 12, 1 => 6, _ => 2 });
    let m = grid(&xs, &[-1.0, 1.0], 40.0, |x, v| vec3(x, y(x), v * w(x))); k.put(face(m.clone(), -Vec3::Y), under); let f = grid(&xs, &[-1.0, 1.0], 40.0, |x, v| vec3(x, y(x) + 0.06, v * (w(x) - 0.04))); k.put(face(f, Vec3::Y), SILVER_D);
    k.mir_z(|k| { let m = grid(&xs, &[0.0, 1.0], 40.0, |x, v| vec3(x, lerp(y(x), 0.36 + 0.03 * x * x * 0.3, v), w(x) + 0.05 * v)); k.put(face(m, Vec3::Z), c); let m = grid(&xs, &[0.0, 1.0], 40.0, |x, v| vec3(x, lerp(y(x) + 0.05, 0.36 + 0.03 * x * x * 0.3, v), w(x) - 0.05 + 0.05 * v)); k.put(face(m, -Vec3::Z), SILVER); for q in xs.windows(2) { let e = |x: f32| vec3(x, 0.38 + 0.009 * x * x, w(x) + 0.02); k.beam(e(q[0]), e(q[1]), 0.11, 0.06, 0.0, BLUE) } });
    for sg in [-1.0f32, 1.0] { k.b(vec3(sg * 3.19, 0.19, 0.0), vec3(0.08, 0.60, 1.20), 0.01, c); k.b(vec3(sg * 3.20, 0.49, 0.0), vec3(0.14, 0.07, 1.28), 0.01, BLUE) }
    for x in [-2.75f32, 2.75] { k.b(vec3(x, 0.42, 0.0), vec3(0.9, 0.07, 1.22), 0.01, SILVER) }
}
/// The half of the turned punt that is done: tar over underside and sides, in strokes of the brush that end at different lengths.
fn tarred(k: &mut K) {
    let w = |x: f32| 0.72 - 0.16 * (x / 3.2).abs().powi(3); let y = |x: f32| -0.18 + 0.13 * ((x.abs() - 1.9).max(0.0) / 1.3).powi(2); let end = |i: i32| 0.15 + 0.38 * j2(i, 81); let n = if k.lod == 2 { 2 } else { 6 };
    for i in 0..7 { let (a, b) = (-1.0 + 2.0 * i as f32 / 7.0, -1.0 + 2.0 * (i + 1) as f32 / 7.0); let m = grid(&lin(-3.2, end(i), n), &[a, b], 40.0, |x, v| vec3(x, y(x) - 0.006, v * w(x))); k.put(face(m, -Vec3::Y), TAR) }
    for (sd, mirrored) in [(20, false), (30, true)] { for i in 0..4 { let (a, b) = (i as f32 / 4.0, (i + 1) as f32 / 4.0); let sg = if mirrored { -1.0 } else { 1.0 }; let m = grid(&lin(-3.2, end(sd + i), n), &[a, b], 40.0, |x, v| vec3(x, lerp(y(x), 0.36 + 0.03 * x * x * 0.3, v), sg * (w(x) + 0.05 * v + 0.006))); k.put(face(m, Vec3::Z * sg), TAR) } }
    k.b(vec3(-3.195, 0.17, 0.0), vec3(0.09, 0.54, 1.22), 0.01, TAR);
}
/// The punt of the square: keel up on two trestles, half its seams fresh with tar, planks under it, the pot still warm on its stove. 6.4 x 1.9 m, 1.45 m high: people gather round it, and it is cover.
fn punt_caulked(k: &mut K) {
    k.at(Mat4::from_translation(vec3(0.0, 1.27, 0.0)) * Mat4::from_rotation_x(std::f32::consts::PI), |k| { punt_hull(k, SILVER, SILVER); tarred(k) }); k.sb(vec3(0.0, 1.14, 0.0), vec3(6.3, 0.60, 1.42));
    for x in [-1.9f32, 1.9] { k.b(vec3(x, 0.80, 0.0), vec3(0.14, 0.12, 1.7), 0.01, SILVER_D); k.mir_z(|k| { for q in [-1.0f32, 1.0] { k.beam(vec3(x + 0.30 * q, 0.0, 0.72), vec3(x, 0.80, 0.55), 0.08, 0.08, 0.01, SILVER_D) } }); k.sb(vec3(x, 0.43, 0.0), vec3(0.6, 0.86, 1.6)) }
    for i in 0..6 { let (r, c) = (i / 3, i % 3); k.b(vec3(0.04 * j2(i, 71), 0.07 + 0.13 * r as f32, -0.32 + 0.32 * c as f32), vec3(2.9 - 0.3 * h2(i, 72), 0.10, 0.27), 0.008, SILVER.k(0.9 + 0.2 * h2(i, 73))) } k.sb(vec3(0.0, 0.14, 0.0), vec3(2.8, 0.28, 0.95));
    if k.lod < 2 { for (i, z) in [-0.42f32, -0.14, 0.14, 0.42].into_iter().enumerate() { let l = [2.0f32, 1.5, 1.8, 1.1][i]; k.b(vec3(l * 0.5, 1.452, z), vec3(l, 0.012, 0.05), 0.0, TAR) } }
    let q = vec3(2.55, 0.0, -1.55); k.c(q, 0.24, 0.27, 0.34, 10, 0.02, IRON); k.c(q + Vec3::Y * 0.34, 0.19, 0.23, 0.26, 12, 0.02, TAR); k.sc(q, 0.27, 0.6); if k.lod < 2 { k.rod(q + vec3(0.05, 0.45, 0.0), q + vec3(0.36, 0.92, 0.12), 0.018, 5, SILVER) }
}
/// Market punt: trays of green things and roots, scales with the goods still on them, a blue awning on four poles.
fn punt_a(k: &mut K) {
    punt(k, SILVER); for (i, x) in [-1.75f32, -0.85, 0.05].iter().enumerate() { k.b(vec3(*x, 0.34, 0.0), vec3(0.78, 0.30, 1.05), 0.015, WICKER); k.sb(vec3(*x, 0.40, 0.0), vec3(0.78, 0.44, 1.05)); if k.lod < 2 { let c = [s(Mat::Plastic, 0x7FA04C), s(Mat::Plastic, 0xD98A3C), s(Mat::Plastic, 0xB5506A)][i]; for a in 0..3 { for b in 0..4 { let q = vec3(x - 0.24 + 0.24 * a as f32 + 0.04 * j2(a + i as i32 * 9, b), 0.54 + 0.05 * h2(a, b + 7), -0.36 + 0.24 * b as f32); k.ball(q, 0.115 + 0.02 * h2(b, a), 7, c.k(0.88 + 0.24 * h2(a * 5 + b, i as i32))) } } } }
    k.b(vec3(1.25, 0.55, 0.0), vec3(0.6, 0.72, 0.6), 0.02, SILVER); k.rod(vec3(1.25, 0.9, 0.0), vec3(1.25, 1.55, 0.0), 0.025, 6, CHROME); k.rod(vec3(1.25, 1.52, -0.42), vec3(1.25, 1.42, 0.42), 0.018, 5, CHROME); k.c(vec3(1.25, 1.10, -0.42), 0.17, 0.20, 0.04, 12, 0.0, CHROME); k.c(vec3(1.25, 1.0, 0.42), 0.17, 0.20, 0.04, 12, 0.0, CHROME); k.ball(vec3(1.25, 1.12, 0.42), 0.10, 8, s(Mat::Plastic, 0xD98A3C)); k.sb(vec3(1.25, 0.55, 0.0), vec3(0.6, 0.72, 0.6));
    for (x, z) in [(-2.25f32, -0.62f32), (-2.25, 0.62), (0.55, -0.62), (0.55, 0.62)] { k.rod(vec3(x, 0.1, z), vec3(x, 2.35, z), 0.035, 6, SILVER) } let m = grid(&lin(-2.6, 0.9, if k.hi() { 10 } else { 3 }), &lin(-1.0, 1.0, if k.hi() { 6 } else { 2 }), 60.0, |x, v| vec3(x, 2.62 - 0.34 * v * v - 0.05 * ((x * 2.2).sin() + 1.0) * (1.0 - v.abs()), v * 0.98)); k.put(sheet2(m), CLOTH);
}
/// Lamp punt: nets, floats and a lantern on a crook, still lit.
fn punt_b(k: &mut K) {
    punt(k, BLUE); k.rb(vec3(-1.1, 0.34, 0.0), vec3(1.7, 0.44, 1.05), 0.18, 3, WICKER.k(0.8).mat(Mat::Fabric)); k.sb(vec3(-1.1, 0.30, 0.0), vec3(1.6, 0.42, 1.0)); if k.lod < 2 { for i in 0..9 { k.ball(vec3(-1.8 + 0.18 * i as f32, 0.52 + 0.06 * h2(i, 111), 0.42 * j2(i, 112)), 0.10, 7, if i % 3 == 0 { RAG.mat(Mat::Plastic) } else { CREAM.mat(Mat::Plastic) }) } } k.c(vec3(0.6, 0.0, 0.15), 0.27, 0.32, 0.52, 14, 0.02, WICKER); k.sc(vec3(0.6, 0.0, 0.15), 0.30, 0.52);
    k.pipe(&[vec3(1.7, 0.1, 0.0), vec3(1.7, 2.7, 0.0), vec3(2.2, 3.1, 0.0), vec3(2.7, 2.85, 0.0)], 0.25, 0.04, 6, SILVER); let c = vec3(2.7, 2.42, 0.0); k.rod(c + Vec3::Y * 0.2, vec3(2.7, 2.85, 0.0), 0.012, 4, DARK); k.lathe(c - Vec3::Y * 0.20, &[(0.0, 0.0), (0.12, 0.02), (0.17, 0.18), (0.12, 0.34), (0.0, 0.36)], 10, LAMP); k.c(c + Vec3::Y * 0.15, 0.20, 0.06, 0.12, 10, 0.0, IRON); k.c(c - Vec3::Y * 0.25, 0.14, 0.16, 0.06, 10, 0.0, IRON); k.cone(vec3(-3.0, 0.5, 0.45), vec3(3.4, 0.62, 0.30), 0.035, 0.03, 6, SILVER_D);
}

// ---------------------------------------------------------------- marsh and delta
/// Drying frame with three lengths of dusk-blue cloth, dyed deeper from left to right. 4.6 m along X.
fn dye_frame(k: &mut K) {
    for x in [-2.3f32, 0.0, 2.3] { k.mir_z(|k| k.beam(vec3(x, -0.2, 0.75), vec3(x, 3.15, 0.0), 0.10, 0.10, 0.01, SILVER)); k.sb(vec3(x, 1.4, 0.0), vec3(0.14, 3.2, 0.5)) } k.b(vec3(0.0, 3.16, 0.0), vec3(5.0, 0.12, 0.12), 0.01, SILVER_D);
    for (i, (x, w, l)) in [(-1.65f32, 1.15f32, 2.5f32), (-0.45, 0.85, 1.9), (1.15, 1.9, 2.75)].iter().enumerate() { let n = if k.hi() { 9 } else { 3 }; for q in [-1.0f32, 1.0] { let m = grid(&lin(-0.5, 0.5, n), &lin(0.0, 1.0, if k.hi() { 6 } else { 2 }), 70.0, |u, v| vec3(x + u * w, 3.24 - v * l * if q > 0.0 { 1.0 } else { 0.7 }, q * (0.07 + 0.10 * v) + 0.045 * (u * 14.0 + i as f32 * 2.0).sin() * v)); k.put(sheet2(m), [CLOTH.k(1.5), CLOTH.k(1.15), CLOTH.k(0.72)][i]) } } 
}
/// Dye vat sunk in the ground: a ring of stones 0.3 m high, the liquor a hand under it, a paddle standing in it. 2.6 m across, low enough to step on.
fn dye_vat(k: &mut K, liquor: S, cloth: bool) {
    let n = [14, 10, 8][k.lod as usize]; for i in 0..n { let a = i as f32 / n as f32 * TAU; let h = 0.27 + 0.06 * h2(i, 91); k.at(ry(a) * t(1.16, 0.0, 0.0), |k| k.b(vec3(0.0, h * 0.5 - 0.06, 0.0), vec3(0.28, h + 0.12, 1.16 * TAU / n as f32 * 0.97), 0.035, STONE.k(0.86 + 0.2 * h2(i, 92)))) }
    k.c(vec3(0.0, 0.0, 0.0), 1.04, 1.04, 0.19, 20, 0.0, liquor); k.sc(Vec3::ZERO, 1.28, 0.27);
    if cloth { let m = grid(&lin(-0.5, 0.5, if k.hi() { 8 } else { 3 }), &lin(0.0, 1.0, if k.hi() { 8 } else { 4 }), 70.0, |u, v| vec3(0.45 + v * 0.95 + 0.04 * (u * 9.0).sin(), 0.20 + 0.20 * (v * 3.0).min(1.0) - (v - 0.72).max(0.0) * 1.15 + 0.015 * (u * 17.0).sin(), u * (0.62 + 0.38 * v) - 0.15)); k.put(sheet2(face(m, Vec3::Y)), CLOTH.k(0.8)) }
    k.rod(vec3(-0.35, 0.05, 0.25), vec3(-0.98, 1.55, 0.55), 0.026, 6, SILVER); if k.lod < 2 { k.rod(vec3(-0.98, 1.50, 0.40), vec3(-0.98, 1.50, 0.70), 0.022, 5, SILVER_D) }
}
fn dye_vat_a(k: &mut K) { dye_vat(k, s(Mat::Flat, 0x2B3F78), true) }
fn dye_vat_b(k: &mut K) { dye_vat(k, s(Mat::Flat, 0x6F8CBE), false) }
/// Ground that has drunk dye for years: a wide pale blot, a deeper heart, drops around it. About 8 x 6.4 m, flat.
fn dye_ground(k: &mut K) {
    let n = [48usize, 24, 12][k.lod as usize]; let c = |c: u32| s(Mat::Concrete, c); blot(k, n, vec3(0.0, 0.012, 0.0), vec2(3.9, 3.1), 5, c(0x9DB0CC)); blot(k, n, vec3(0.2, 0.024, 0.1), vec2(2.9, 2.3), 8, c(0x6E89B8));
    if k.lod < 2 { for i in 0..9 { let a = i as f32 * 0.7 + h2(i, 95); let q = 1.12 + 0.22 * h2(i, 96); let w = 0.10 + 0.20 * h2(i, 97); blot(k, 10, vec3(a.cos() * 3.9 * q, 0.014, a.sin() * 3.1 * q), vec2(w, w * 0.8), 20 + i, c(0x7E97C2)) } }
}
/// One flat blot with an uneven outline of `n` points, `r` its half axes.
fn blot(k: &mut K, n: usize, c: Vec3, r: Vec2, sd: i32, col: S) {
    let q = |m: i32| h2(m, sd) * TAU; let mut m = MeshData::new(); m.verts.push(Vertex::new(c, Vec3::Y, vec2(c.x, c.z)));
    for i in 0..n { let a = i as f32 / n as f32 * TAU; let w = 1.0 + 0.30 * (0.5 * (2.0 * a + q(1)).sin() + 0.34 * (3.0 * a + q(2)).sin() + 0.24 * (7.0 * a + q(3)).sin() + 0.14 * (13.0 * a + q(4)).sin()); let v = c + vec3(a.cos() * r.x * w, 0.0, a.sin() * r.y * w); m.verts.push(Vertex::new(v, Vec3::Y, vec2(v.x, v.z))) }
    let n = n as u32; for i in 0..n { m.idx.extend([0, 1 + (i + 1) % n, 1 + i]) } k.put(m, col);
}
/// One metre of cloth laid over a slope to bleach, 1.15 m wide; the pieces follow the ground one by one and overlap a little. A stone on each edge.
fn dye_run(k: &mut K) {
    let hi = k.hi(); let m = grid(&lin(-0.575, 0.575, if hi { 8 } else { 2 }), &lin(-0.56, 0.56, if hi { 6 } else { 1 }), 70.0, |x, z| vec3(x + 0.02 * (z * 5.6).cos(), 0.045 + 0.016 * (x * 11.0).sin() + 0.012 * (z * 11.2).cos(), z)); k.put(sheet2(face(m, Vec3::Y)), CLOTH.k(1.25));
    if k.lod < 2 { for (i, x) in [-0.52f32, 0.52].into_iter().enumerate() { k.b(vec3(x, 0.08, 0.1 - 0.2 * i as f32), vec3(0.16, 0.10, 0.20), 0.03, STONE.k(0.9)) } }
}
/// Barefoot from the vats, 2.6 m toward -Z: `a` four steps still wet and dark, `b` nearly walked off, one of them gone.
fn dye_prints(k: &mut K, c: S, gone: i32) {
    let n = [14usize, 9, 6][k.lod as usize];
    for i in 0..4 { if i == gone { continue } let o = if i % 2 == 0 { -1.0f32 } else { 1.0 }; // stains, not tiles: a heel and a ball, flat on the ground, no two with the same outline
        for (part, dz, r) in [(0, -0.06f32, vec2(0.062, 0.098)), (1, 0.11, vec2(0.046, 0.060))] { k.at(t(o * 0.12, 0.0, 0.98 - i as f32 * 0.65 + dz) * ry(o * -0.12), |k| blot(k, n, vec3(0.0, 0.009, 0.0), r, 40 + i * 2 + part + gone * 8, c)) } }
}
fn dye_prints_a(k: &mut K) { dye_prints(k, s(Mat::Concrete, 0x35507F), 9) }
fn dye_prints_b(k: &mut K) { dye_prints(k, s(Mat::Concrete, 0x5C7592), 2) }
/// A net hung up to dry and to be mended: two trestles, a pole, the net thrown over it with its floats along the foot. 4.4 m along X.
fn net_frame(k: &mut K) {
    for x in [-2.0f32, 2.0] { k.mir_z(|k| k.beam(vec3(x, 0.0, 0.62), vec3(x, 2.72, 0.02), 0.09, 0.09, 0.01, SILVER)); k.b(vec3(x, 0.95, 0.0), vec3(0.07, 0.09, 0.86), 0.01, SILVER_D); k.sb(vec3(x, 1.35, 0.0), vec3(0.14, 2.7, 0.6)) } k.rod(vec3(-2.3, 2.76, 0.0), vec3(2.3, 2.70, 0.0), 0.055, 8, SILVER);
    let at = |x: f32, v: f32, q: f32| vec3(x + 0.05 * (v * 5.0 + x * 2.0).sin(), 2.79 - v * (2.25 + 0.16 * (x * 2.3 + q).sin()), q * (0.05 + 0.52 * v + 0.07 * (v * 3.1).sin() * (x * 1.9).cos())); let (nx, ny, r) = match k.lod { 0 => (17, 9, 0.011), 1 => (9, 5, 0.022), _ => (5, 3, 0.045) }; let tw = s(Mat::Fabric, 0x4F7A74);
    k.mir_z(|k| { for i in 0..nx { let x = lerp(-1.85, 1.85, i as f32 / (nx - 1) as f32); let v: Vec<Vec3> = lin(0.0, 1.0, if k.hi() { 5 } else { 2 }).iter().map(|v| at(x, *v, 1.0)).collect(); k.tube(&v, &[r], 4, tw) } for j in 1..=ny { let y = j as f32 / ny as f32; let v: Vec<Vec3> = lin(-1.85, 1.85, if k.hi() { 9 } else { 3 }).iter().map(|x| at(*x, y, 1.0)).collect(); k.tube(&v, &[if j == ny { r * 1.7 } else { r }], 4, if j == ny { ROPE } else { tw }) }
        if k.lod < 2 { for i in 0..8 { k.ball(at(-1.75 + 0.5 * i as f32, 1.0, 1.0), 0.075, if k.hi() { 8 } else { 5 }, if i % 3 == 1 { CREAM.mat(Mat::Plastic) } else { RAG.mat(Mat::Plastic) }) } } });
    k.sb(vec3(0.0, 1.45, 0.0), vec3(3.8, 2.6, 0.16));
}
/// Sheaves of cut reed set up against each other: higher than a man, as deep as two.
fn stook(k: &mut K) {
    for i in 0..7 { let a = i as f32 * 0.9 + 0.2 * j2(i, 141); let d = vec3(a.cos() * 0.62, 0.0, a.sin() * 0.44); let h = 1.95 + 0.25 * j2(i, 142); let top = vec3(d.x * 0.28, h, d.z * 0.28); let ax = (top - d).normalize(); let c = if i % 3 == 0 { REED } else { STRAW.k(0.9) };
        k.at(Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, ax), d), |k| { k.lathe(Vec3::ZERO, &[(0.26, -0.02), (0.24, 0.35), (0.15, h * 0.62), (0.22, h * 0.82), (0.27, h * 0.96), (0.0, h * 1.02)], if k.hi() { 10 } else { 6 }, c); if k.lod < 2 { k.c(vec3(0.0, h * 0.60, 0.0), 0.165, 0.162, 0.07, 9, 0.0, ROPE); let n = if k.hi() { 12 } else { 5 }; for q in 0..n { let g = q as f32 / n as f32 * std::f32::consts::TAU; let u = vec3(g.cos(), 0.0, g.sin()); k.cone(u * 0.18 + Vec3::Y * h * 0.80, u * (0.32 + 0.08 * h2(q, 143 + i)) + Vec3::Y * h * (1.02 + 0.10 * h2(q, 150 + i)), 0.030, 0.006, 4, if q % 2 == 0 { REED } else { STRAW }) } } }) }
    k.sb(vec3(0.0, 0.95, 0.0), vec3(1.5, 1.9, 1.15));
}
/// Cloud of leaf cards in an ellipsoid; the light falls on it as on one round body. Fewer, larger cards farther away.
fn crown(k: &mut K, c: Vec3, r: Vec3, n: i32, sd: i32) { let (n, z) = match k.lod { 0 => (n * 2, 0.95), 1 => (n * 2 / 3, 1.6), _ => (n / 6, 2.9) }; for i in 0..n { let a = i as f32 * 2.399 + sd as f32; let y = 1.0 - 1.7 * (i as f32 + 0.5) / n as f32; let q = (1.0 - y * y).max(0.0).sqrt(); let d = vec3(a.cos() * q, y, a.sin() * q); let p = c + d * r * (0.62 + 0.38 * h2(i, sd)); let t = 0.78 + 0.22 * y + 0.22 * h2(i, sd + 1);
    let mut m = card(z, z).at(vec3(0.0, -z * 0.5, 0.0)).rot(Quat::from_rotation_arc(Vec3::Z, (d + Vec3::Y * 0.5 + 0.5 * vec3(j2(i, sd + 2), j2(i, sd + 3), j2(i, sd + 4))).normalize_or(Vec3::Y)) * Quat::from_rotation_z(6.28 * h2(i, sd + 5))).at(p); for v in &mut m.verts { v.set_n((d + Vec3::Y * 0.45).normalize()) } k.raw(m.card_paint(Mat::Leaves, mul_rgb([0x7A, 0x9A, 0x52], t), 90)) } }
/// Stilt roots: one trunk held 2.2 m above the mud by arching roots; a flat, wide crown.
fn stilt_tree(k: &mut K) {
    let bark = s(Mat::Bark, 0x8B8172); let n = if k.lod == 2 { 6 } else { 11 }; for i in 0..n { let a = i as f32 / n as f32 * std::f32::consts::TAU + 0.35 * j2(i, 121); let d = vec3(a.cos(), 0.0, a.sin()); let r = 1.7 + 1.1 * h2(i, 122); let v = [vec3(0.0, 2.7 - 0.5 * h2(i, 123), 0.0), d * r * 0.45 + Vec3::Y * 2.0, d * r * 0.85 + Vec3::Y * 0.9, d * r - Vec3::Y * 0.7]; let v = if k.hi() { bend(&v, 0.6, 3) } else { v.to_vec() }; k.tube(&v, &[0.17, 0.05], 6, bark.k(0.8 + 0.3 * h2(i, 124))) }
    k.tube(&[vec3(0.0, 2.0, 0.0), vec3(0.15, 3.6, 0.1), vec3(-0.1, 5.2, 0.0)], &[0.30, 0.22], 9, bark); let nb = 7; for i in 0..nb { let a = i as f32 / nb as f32 * std::f32::consts::TAU + 0.5 * j2(i, 125); let d = vec3(a.cos(), 0.0, a.sin()); let l = 1.8 + 1.0 * h2(i, 126); let tip = vec3(-0.1, 5.2, 0.0) + d * l + Vec3::Y * (0.5 + 0.7 * h2(i, 127)); k.tube(&[vec3(-0.05, 4.8 - 0.5 * h2(i, 128), 0.0), vec3(-0.1, 5.2, 0.0) + d * l * 0.5, tip], &[0.13, 0.05], 5, bark);
        crown(k, tip + Vec3::Y * 0.3, vec3(1.7, 0.75, 1.7), 26, 130 + i) }
    k.sc(vec3(0.0, 1.9, 0.0), 0.32, 3.4); for i in 0..4 { let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.4; k.sc(vec3(a.cos() * 1.5, -0.4, a.sin() * 1.5), 0.12, 1.9) }
}
/// Roots that closed round a rowing boat and lifted it off the sand. You go in between them on all sides; the boat is the roof.
fn root_vault(k: &mut K) {
    let bark = s(Mat::Bark, 0x8B8172); let n = if k.lod == 2 { 8 } else { 14 }; for i in 0..n { let a = i as f32 / n as f32 * std::f32::consts::TAU; if (i * 14 / n) % 4 == 1 { continue } let d = vec3(a.cos() * 1.25, 0.0, a.sin()); let r = 3.1 + 0.8 * h2(i, 151); let v = [d * 0.7 + Vec3::Y * 4.6, d * r * 0.62 + Vec3::Y * 3.9, d * r * 0.98 + Vec3::Y * 1.9, d * r * 1.12 - Vec3::Y * 0.6]; let v = if k.hi() { bend(&v, 1.0, 4) } else { v.to_vec() }; k.tube(&v, &[0.30, 0.16], 8, bark.k(0.8 + 0.3 * h2(i, 152))); if k.lod < 2 { let e = vec3(d.z, 0.0, -d.x) * 0.9; k.tube(&[d * r * 0.8 + Vec3::Y * 3.0, d * r + e * 0.6 + Vec3::Y * 1.6, d * r * 1.05 + e - Vec3::Y * 0.5], &[0.12, 0.06], 5, bark) } k.sc(vec3(d.x * r * 1.02, -0.5, d.z * r * 1.02), 0.24, 3.2) }
    let m = grid(&lin(-2.6, 2.6, if k.hi() { 12 } else { 5 }), &lin(-1.0, 1.0, if k.hi() { 8 } else { 4 }), 60.0, |x, v| { let f = (1.0 - (x / 2.65).abs().powi(3)).max(0.02); vec3(x, 3.95 - 0.62 * f * (1.0 - v * v) + 0.06 * x, v * 0.85 * f.powf(0.6)) }); k.put(sheet2(m), BLUE); k.b(vec3(0.6, 3.82, 0.0), vec3(0.28, 0.05, 1.5), 0.01, SILVER); k.sb(vec3(0.0, 3.7, 0.0), vec3(5.0, 0.5, 1.6));
    k.tube(&[vec3(0.0, 4.3, 0.0), vec3(0.3, 6.4, 0.2), vec3(-0.2, 8.0, 0.0)], &[0.55, 0.28], 10, bark); for i in 0..9 { let a = i as f32 * 2.4; let q = 0.6 + 2.5 * (i as f32 / 9.0).sqrt(); let c = vec3(a.cos() * q, 8.1 + 0.8 * h2(i, 153) - 0.12 * q, a.sin() * q); k.rod(vec3(-0.1, 7.4, 0.0), c, 0.07, 5, bark); crown(k, c, vec3(1.8, 0.85, 1.8), 28, 160 + i) } k.sc(vec3(0.0, 4.0, 0.0), 0.45, 4.0);
}
/// End of the road: a squared oak post, 9 m, a year cut and a coloured band at the height of every flood, a besom as big as a man on top.
fn last_stake(k: &mut K) {
    k.b(vec3(0.0, 3.6, 0.0), vec3(0.62, 9.6, 0.62), 0.06, SILVER); for (i, (y, c)) in [(1.3f32, "31"), (2.1, "38"), (2.7, "44"), (3.9, "52"), (4.5, "57"), (6.5, "61")].iter().enumerate() { k.b(vec3(0.0, *y, 0.0), vec3(0.68, 0.10, 0.68), 0.01, if i == 5 { RAG.mat(Mat::WoodPainted) } else { BLUE }); k.text(vec3(0.0, *y + 0.28, -0.32), c, 0.28, 0.02, INK) }
    k.lathe(vec3(0.0, 8.2, 0.0), &[(0.30, 0.0), (0.42, 0.10), (0.38, 0.5), (0.62, 1.5), (0.40, 2.0), (0.0, 2.1)], 12, STRAW); if k.lod < 2 { let n = if k.hi() { 34 } else { 14 }; for i in 0..n { let a = i as f32 / n as f32 * std::f32::consts::TAU; let d = vec3(a.cos(), 0.0, a.sin()); k.cone(d * 0.34 + Vec3::Y * 8.7, d * (0.75 + 0.35 * h2(i, 161)) + Vec3::Y * (10.5 + 0.7 * h2(i, 162)), 0.07, 0.015, 4, if i % 3 == 0 { REED } else { STRAW }) } } k.c(vec3(0.0, 8.5, 0.0), 0.44, 0.44, 0.26, 12, 0.02, RAG); for i in 0..5 { let a = i as f32 * 1.257 + 0.3; let d = vec3(a.cos(), 0.0, a.sin()); k.br(d * 0.85 + Vec3::Y * 0.1, vec3(0.7, 0.6, 0.6), 0.10, Quat::from_rotation_y(a), STONE.k(0.8 + 0.2 * h2(i, 163))); k.sc(d * 0.85 - Vec3::Y * 0.3, 0.36, 0.68) } k.sb(vec3(0.0, 3.6, 0.0), vec3(0.62, 9.6, 0.62));
}
/// Lost Property's tag: a card on a cord, big enough to read from the next strand.
fn tag(k: &mut K, c: Vec3, yaw: f32, no: &str) { k.at(t(c.x, c.y, c.z) * ry(yaw), |k| { k.rod(vec3(0.0, 0.42, 0.0), vec3(0.0, 0.95, 0.05), 0.014, 4, ROPE); k.board(Vec3::ZERO, 0.62, 0.84, 0.03, CREAM.mat(Mat::WoodPainted), Some(RAG.mat(Mat::WoodPainted))); k.text(vec3(0.0, 0.05, -0.02), no, 0.34, 0.012, INK) }) }
/// A city tram, nose up out of the sand: the front six metres, tilted, its windows full of drift. Origin on the sand; nose to -Z.
fn strand_tram(k: &mut K) {
    let body = s(Mat::MetalPainted, 0x8E3B3A); k.at(t(0.0, 0.25, 0.8) * Mat4::from_euler(EulerRot::YXZ, 0.0, 0.30, 0.14), |k| {
        k.b(vec3(0.0, 0.55, 0.0), vec3(2.4, 1.15, 7.4), 0.10, body); k.b(vec3(0.0, 1.16, 0.0), vec3(2.46, 0.10, 7.46), 0.02, CREAM); k.b(vec3(0.0, 2.78, 0.0), vec3(2.5, 0.22, 7.5), 0.09, CREAM); k.rb(vec3(0.0, 2.98, 0.0), vec3(2.0, 0.26, 6.9), 0.10, 2, SLATE); k.b(vec3(0.0, 0.02, 0.0), vec3(2.2, 0.16, 7.0), 0.0, DARK);
        k.mir(|k| { for i in 0..5 { k.b(vec3(1.17, 1.95, -3.6 + 1.8 * i as f32), vec3(0.09, 1.5, 0.16), 0.02, body) } k.b(vec3(1.17, 2.52, 0.0), vec3(0.06, 0.10, 7.2), 0.0, CREAM); k.b(vec3(0.75, 1.10, 1.0), vec3(0.6, 0.10, 4.2), 0.02, SILVER); k.sb(vec3(1.15, 0.6, 0.3), vec3(0.14, 1.2, 6.6)) }); k.b(vec3(0.0, 1.95, -3.62), vec3(0.10, 1.5, 0.12), 0.02, body);
        k.at(t(0.0, 0.62, -3.74) * rx(-std::f32::consts::FRAC_PI_2), |k| { k.c(Vec3::ZERO, 0.24, 0.20, 0.10, 16, 0.02, CHROME); k.c(vec3(0.0, 0.10, 0.0), 0.17, 0.17, 0.03, 14, 0.0, GLASS) }); k.b(vec3(0.0, 0.10, -3.85), vec3(1.7, 0.22, 0.30), 0.04, DARK); k.pipe(&[vec3(0.0, 3.1, 1.6), vec3(0.0, 4.5, 0.3), vec3(0.0, 4.2, 0.0)], 0.0, 0.035, 5, DARK); tag(k, vec3(1.32, 1.3, -2.7), -std::f32::consts::FRAC_PI_2, "14");
        k.sb(vec3(0.0, 0.30, 0.0), vec3(2.4, 0.6, 7.4)); k.sb(vec3(0.0, 2.9, 0.0), vec3(2.5, 0.36, 7.5)); k.sb(vec3(0.0, 0.7, -3.6), vec3(2.4, 1.2, 0.2)) });
    heap(k, vec3(0.2, -0.1, 3.4), 2.9, 1.0, 171);
}
/// Low drift of sand that buries whatever stands in it.
fn heap(k: &mut K, c: Vec3, r: f32, h: f32, sd: i32) { let n = if k.hi() { 14 } else { 7 }; let m = grid(&lin(0.0, std::f32::consts::TAU, n), &lin(0.0, 1.0, if k.hi() { 5 } else { 2 }), 60.0, |a, v| { let w = 1.0 + 0.16 * (a * 2.0 + sd as f32).sin() + 0.08 * (a * 3.0).cos(); c + vec3(a.cos() * r * v * w, h * (1.0 - v * v) - 0.35 * v, a.sin() * r * 0.85 * v * w) }); k.put(face(m, Vec3::Y), s(Mat::Sand, 0xF0E4C6)) }
/// A cabin off the mountain's cable, coral, on its side in the sand; its hanger points at the sky.
fn strand_cabin(k: &mut K) {
    k.at(t(0.0, 0.85, 0.0) * Mat4::from_euler(EulerRot::YXZ, 0.0, 0.18, 0.62), |k| { k.rb(vec3(0.0, -0.55, 0.0), vec3(2.3, 1.1, 3.3), 0.24, 3, CORAL); k.rb(vec3(0.0, 1.42, 0.0), vec3(2.3, 0.34, 3.3), 0.16, 3, CORAL); k.b(vec3(0.0, 0.03, 0.0), vec3(2.34, 0.09, 3.34), 0.02, CREAM); for (x, z) in [(-1.05f32, -1.5f32), (1.05, -1.5), (-1.05, 1.5), (1.05, 1.5)] { k.b(vec3(x, 0.65, z), vec3(0.13, 1.4, 0.13), 0.02, CORAL) } k.mir(|k| k.b(vec3(1.05, 0.65, 0.0), vec3(0.08, 1.4, 0.08), 0.0, CORAL)); k.b(vec3(0.0, 0.15, 1.15), vec3(1.9, 0.10, 0.6), 0.02, SILVER);
        k.pipe(&[vec3(0.0, 1.55, 0.0), vec3(0.0, 2.7, 0.0), vec3(0.55, 3.2, 0.0), vec3(0.55, 4.0, 0.0)], 0.3, 0.08, 8, DARK); k.b(vec3(0.55, 4.05, 0.0), vec3(0.22, 0.26, 1.1), 0.03, DARK); for z in [-0.4f32, 0.4] { k.at(t(0.55, 4.2, z) * rz(std::f32::consts::FRAC_PI_2), |k| k.c(vec3(0.0, -0.05, 0.0), 0.17, 0.17, 0.10, 12, 0.01, CHROME)) } tag(k, vec3(0.0, 0.62, -1.72), 0.0, "7"); k.sb(vec3(0.0, -0.45, 0.0), vec3(2.3, 1.2, 3.3)); k.sb(vec3(0.0, 1.42, 0.0), vec3(2.3, 0.34, 3.3)) });
    heap(k, vec3(0.9, -0.05, 0.3), 2.4, 0.7, 181);
}
/// A car of the great fair wheel: a round tub with a striped canvas top, sunk to its seats.
fn strand_gondola(k: &mut K) {
    k.at(t(0.0, 0.05, 0.0) * Mat4::from_euler(EulerRot::YXZ, 0.0, -0.20, 0.16), |k| { k.lathe(vec3(0.0, -0.2, 0.0), &[(0.0, 0.0), (0.9, 0.05), (1.35, 0.55), (1.45, 1.15)], 20, CREAM.mat(Mat::WoodPainted)); k.lathe(vec3(0.0, -0.05, 0.0), &[(1.36, 1.0), (1.26, 0.45), (0.0, 0.32)], 20, SILVER); k.ring(vec3(0.0, 0.96, 0.0), 1.43, 0.08, 22, s(Mat::WoodPainted, 0x8C74B4)); k.ring(vec3(0.0, 0.55, 0.0), 0.98, 0.16, 18, s(Mat::Fabric, 0xD2463C)); for i in 0..5 { let a = i as f32 * 1.2566; let d = vec3(a.cos(), 0.0, a.sin()) * 1.36; k.rod(d + Vec3::Y * 0.9, d * 0.98 + Vec3::Y * 2.5, 0.035, 6, CREAM) }
        let n = if k.lod == 2 { 10 } else { 20 }; for i in 0..n { let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, (i + 1) as f32 / n as f32 * std::f32::consts::TAU); let g = grid(&[a, b], &[0.0, 0.55, 1.0], 60.0, |a, v| vec3(a.cos() * 1.75 * v, 3.35 - 0.62 * v - 0.28 * v * v, a.sin() * 1.75 * v)); k.put(sheet2(face(g, Vec3::Y)), if (i * 10 / n) % 2 == 0 { s(Mat::Fabric, 0xF3EEE2) } else { s(Mat::Fabric, 0x8C74B4) }) } k.rod(vec3(0.0, 3.3, 0.0), vec3(0.0, 4.0, 0.0), 0.06, 8, DARK); k.ring(vec3(0.0, 4.05, 0.0), 0.15, 0.04, 10, DARK); tag(k, vec3(0.0, 1.5, -1.5), 0.0, "23"); k.sc(vec3(0.0, -0.4, 0.0), 1.42, 1.38); k.sc(vec3(0.0, 2.6, 0.0), 1.6, 0.5) });
    heap(k, vec3(-0.5, -0.05, 0.6), 2.3, 0.45, 191);
}
/// A house-high harbour lantern that floated down the coast and grounded: hoops and paper, two panels torn out, big enough to stand in.
fn strand_lantern(k: &mut K) {
    let paper = s(Mat::Fabric, 0xE8703A); k.at(t(0.0, 1.35, 0.0) * Mat4::from_euler(EulerRot::YXZ, 0.0, 0.10, -0.24), |k| { let prof = |y: f32| keys(&[(-1.9, 1.1), (-0.6, 2.15), (0.6, 2.15), (1.9, 1.1)], y); let n = 12; let ys = lin(-1.9, 1.9, if k.hi() { 8 } else { 4 }); for i in 0..n { if i == 3 || i == 4 || i == 9 { continue } let (a, b) = (i as f32 / n as f32 * std::f32::consts::TAU, (i + 1) as f32 / n as f32 * std::f32::consts::TAU); let g = grid(&[a, b], &ys, 60.0, |a, y| vec3(a.cos() * prof(y), y, a.sin() * prof(y))); let c = vec3(((a + b) * 0.5).cos(), 0.0, ((a + b) * 0.5).sin()); k.put(sheet2(face(g, c)), paper.k(0.92 + 0.16 * h2(i, 201))) }
        for y in &ys { k.ring(vec3(0.0, *y, 0.0), prof(*y) + 0.02, 0.035, 24, TIMBER_D) } for y in [-2.0f32, 2.0] { k.c(vec3(0.0, y - 0.1, 0.0), 1.15, 1.15, 0.2, 18, 0.03, TIMBER_D) } k.rod(vec3(0.0, 2.1, 0.0), vec3(0.0, 2.9, 0.0), 0.07, 8, TIMBER_D); k.ring(vec3(0.0, 3.1, 0.0), 0.25, 0.05, 12, DARK); tag(k, vec3(0.0, 1.9, -2.0), 0.0, "9"); for i in 0..12 { if (2..6).contains(&i) || (8..11).contains(&i) { continue } let a = (i as f32 + 0.5) / 12.0 * std::f32::consts::TAU; k.sbr(vec3(a.cos() * 2.1, 0.0, a.sin() * 2.1), vec3(1.1, 3.4, 0.12), Quat::from_rotation_y(-a + std::f32::consts::FRAC_PI_2)) } k.sc(vec3(0.0, 1.95, 0.0), 1.15, 0.25) });
    heap(k, vec3(1.2, -0.05, 0.9), 2.2, 0.6, 211);
}
