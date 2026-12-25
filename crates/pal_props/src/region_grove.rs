//! Meshes of Copperleaf and Glasswort, registered as `grove/<name>`: the glasshouse that grew out of its house, the harvest that turned everything red, and the fields between them. `r_grove.rs` places them.
//! Front is -Z. Long pieces (house, tunnel, walls) run along X, so `Y::Span` lays them on a slope. The house bursts open at +X; the tunnel goes on from there.
use crate::clutter::{field_stone, px, util::*, Prop, FIELD_CORE};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

const FRAME: S = s(Mat::WoodPainted, 0xF1ECE0);
const PANE: S = s(Mat::Glass, 0xBFE3E0);
const BRICK: S = s(Mat::Brick, 0xFFF0E4);
const COPE: S = s(Mat::Concrete, 0xD8D0C2);
const EARTH: S = s(Mat::Dirt, 0x9A7350);
const STEM: S = s(Mat::Bark, 0x7F8C4A);
const STEM_D: S = s(Mat::Bark, 0x5C6A3C);
const TWIG: S = s(Mat::Bark, 0x6E8A3E);
/// Dry stalk of a ripe gourd.
const DRY: S = s(Mat::Bark, 0xB59A68);
const GOURD: S = s(Mat::Flat, 0xE07A2C);
const GOURD_G: S = s(Mat::Flat, 0x8FA048);
const OAK: S = s(Mat::WoodPlanks, 0xB07C4C);
const OAK_D: S = s(Mat::WoodRough, 0x7E5534);
const HOOP: S = s(Mat::MetalPainted, 0x4A5160);
const CHALK: S = s(Mat::Flat, 0xF3EBDD);
const STRAW: S = s(Mat::Hay, 0xE6C56C);
const DENIM: S = s(Mat::Fabric, 0x4A648E);
const CLOTH: S = s(Mat::Fabric, 0xE4D5B4);
const COPPER: [[u8; 3]; 4] = [[206, 96, 48], [176, 66, 40], [224, 142, 58], [150, 52, 40]];
const GREEN: [[u8; 3]; 4] = [[96, 148, 62], [124, 172, 70], [78, 126, 56], [152, 184, 78]];

pub const PROPS: &[Prop] = &[
    px("burst_house", burst_house, 7.5, 2.6, false, true), px("vine_tunnel", vine_tunnel, 3.4, 2.4, false, true), px("vine_tunnel_side", vine_tunnel_side, 3.4, 2.4, false, true), px("prize_gourd", prize_gourd, 2.6, 1.2, true, true),
    px("barrel_wall", barrel_wall, 2.9, 1.2, true, true), px("buried_joker", buried_joker, 2.6, 1.2, false, true), px("cider_press", cider_press, 2.4, 1.0, true, true), px("lame_trailer", lame_trailer, 3.4, 1.4, true, true),
    px("field_wall", field_wall, 2.7, 1.3, true, true), px("cold_frames", cold_frames, 2.7, 1.3, true, true),
    px("barrel_wall_straw", barrel_wall_straw, 2.9, 1.2, true, true), px("cider_press_straw", cider_press_straw, 2.4, 1.0, true, true), px("field_wall_green", field_wall_green, 2.7, 1.3, true, true),
    px("leaf_heap", leaf_heap, 6.0, 5.0, false, true), px("long_house", long_house, 6.0, 4.0, false, true), px("roof_pane", roof_pane, 2.2, 0.8, false, true),
];

// ---------- shared pieces ----------
fn h(i: i32, j: i32) -> f32 { hash2(i, j, 23) }
fn j(i: i32, q: i32) -> f32 { h(i, q) * 2.0 - 1.0 }
/// How many of `n` leaf cards a level keeps, and how much larger they are.
fn fewer(k: &K, n: i32) -> (i32, f32) { match k.lod { 0 => (n, 1.0), 1 => ((n * 2 / 5).max(3), 1.45), _ => ((n * 2 / 9).max(3), 2.0) } }
/// Cluster of leaves on one card: centre, direction it faces, size.
fn leaf(m: &mut MeshData, c: Vec3, n: Vec3, roll: f32, sz: f32, col: [u8; 3], wind: u8, ao: f32) {
    let n = n.normalize_or(Vec3::Y); let u = Quat::from_axis_angle(n, roll) * n.any_orthonormal_vector(); let v = n.cross(u); let o = m.verts.len() as u32; let lit = (n + Vec3::Y * 0.35).normalize_or(Vec3::Y);
    for (x, y) in [(-0.5f32, -0.5f32), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] { let e = u * x + v * y; let mut q = Vertex::new(c + e * sz, (lit + e * 0.7).normalize(), vec2(x + 0.5, 0.5 - y)); q.mat = Mat::Leaves as u8; q.col = [col[0], col[1], col[2], (saturate(ao) * 255.0) as u8]; q.wind = wind; m.verts.push(q) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) }
fn tone(p: &[[u8; 3]; 4], i: i32) -> [u8; 3] { mul_rgb(p[((h(i, 90) * 4.0) as usize).min(3)], 0.86 + 0.26 * h(i, 91)) }
/// Heap of raked copper leaves, `l` along X, `w` along Z, crest `hh`; its rim lies under the ground. `n` leaf cards cover it.
fn drift(k: &mut K, c: Vec3, l: f32, w: f32, hh: f32, sd: i32, n: i32) {
    let f = |x: f32, z: f32| { let e = (1.0 - x * x - z * z).max(0.0); let q = 0.8 + 0.4 * fbm2(vec2(x * 1.7 + sd as f32, z * 1.7), 2, sd as u32); vec3(x * l * 0.55, (hh + 0.3) * e.powf(0.72) * q - 0.3, z * w * 0.55) };
    let g = match k.lod { 0 => 12, 1 => 7, _ => 4 }; let m = grid(&lin(-1.0, 1.0, g), &lin(-1.0, 1.0, g), 180.0, |v, u| f(u * (1.0 - v * v * 0.5).sqrt(), v * (1.0 - u * u * 0.5).sqrt()) * vec3(0.97, 0.96, 0.97)); k.put(m.at(c), s(Mat::Flat, 0xA04A2A));
    let (n, big) = fewer(k, n); let mut m = MeshData::new(); for i in 0..n { let id = i + sd * 400; let a = h(id, 1) * TAU; let r = (h(id, 2)).sqrt() * 0.97; let (x, z) = (a.cos() * r, a.sin() * r); let p = f(x, z); let e = 0.02; let nn = (f(x, z + e) - p).cross(f(x + e, z) - p).normalize_or(Vec3::Y);
        leaf(&mut m, c + p + nn * 0.05 + Vec3::Y * 0.02, nn + vec3(j(id, 3), j(id, 4) * 0.4, j(id, 5)) * [0.35, 0.28, 0.12][k.lod.min(2) as usize], h(id, 6) * TAU, ((0.42 + 0.2 * h(id, 7)) * big).min(w * 0.55), tone(&COPPER, id), 6, 0.62 + 0.38 * saturate((p.y + 0.1) / hh.max(0.2))) } k.raw(m) }
/// Single leaves the wind has laid down from `c` along +X: `l` long, `w` deep towards -Z, dense at the start, in tongues, gone at the end.
fn blown(k: &mut K, c: Vec3, l: f32, w: f32, n: i32) {
    let (n, big) = fewer(k, n); let mut m = MeshData::new(); for i in 0..n { let id = i + 5200; let u = h(id, 151).powf(1.5); let tongue = 0.35 + 0.65 * (0.5 + 0.5 * (u * 9.0).sin()); leaf(&mut m, c + vec3(u * l, 0.03 + 0.12 * (1.0 - u) * h(id, 152), -w * (1.0 - 0.7 * u) * tongue * h(id, 153)), vec3(j(id, 3) * 0.3, 1.0, j(id, 5) * 0.3), h(id, 6) * TAU, (0.34 + 0.16 * h(id, 7)) * big, tone(&COPPER, id), 4, 0.8) } k.raw(m) }
/// Ribbed gourd standing on `c`: matt skin, darker in the grooves, paler on the side it lies on, one dent; from 0.2 m up with its dry stalk.
fn gourd(k: &mut K, c: Vec3, r: f32, hh: f32, ribs: f32, p: S) {
    let (a, b) = match k.lod { 0 => (((ribs * if r > 0.3 { 4.0 } else { 3.0 }) as usize).max(12), if r > 1.0 { 22 } else if r > 0.3 { 12 } else { 9 }), 1 => (((ribs * 2.0) as usize).max(9), 6), _ => (10, 5) }; let id = (c.x * 13.0 + c.z * 7.0) as i32; let ad = h(id, 111) * TAU; let dent = vec3(ad.cos(), 0.25, ad.sin()).normalize(); let lie = vec3(-ad.cos(), -0.75, -ad.sin() * 0.8).normalize();
    let way = |u: f32, v: f32| { let e = v.sin().max(0.0); vec3(u.cos() * e, -v.cos(), u.sin() * e) }; let groove = |u: f32| (0.5 + 0.5 * (u * ribs).cos()).powi(3);
    let (us, vs) = (lin(TAU, 0.0, a), lin(0.0, PI, b)); let mut m = grid(&us, &vs, 70.0, |u, v| { let e = v.sin().max(0.0); let q = 1.0 - if k.lod < 2 { 0.10 * groove(u) * e } else { 0.0 } - 0.10 * smoothstep(0.86, 0.99, way(u, v).dot(dent)); let dip = if v > 1.6 && k.lod < 2 { 0.16 * (1.0 - e).powi(2) } else { 0.0 }; vec3(u.cos() * e.powf(0.8) * r * q, hh * ((0.5 - 0.5 * v.cos()) * q - dip), u.sin() * e.powf(0.8) * r * q) }).paint(Mat::Plaster, p.c);
    for v in &mut m.verts { let q = v.p(); let d = vec3(q.x / r, (q.y / hh - 0.5) * 2.0, q.z / r); let pale = smoothstep(0.55, 1.0, d.normalize_or(Vec3::Y).dot(lie)) * 0.6; let dark = 1.0 - 0.20 * groove(q.z.atan2(q.x)) * (1.0 - d.y.abs()).max(0.0) + 0.05 * (q.y * 9.0 / hh + q.x * 7.0).sin(); for (i, to) in [236.0f32, 206.0, 140.0].into_iter().enumerate() { v.col[i] = (lerp(v.col[i] as f32, to, pale) * dark).clamp(0.0, 255.0) as u8 } }
    k.raw(m.at(c)); if r < 0.2 || r > 1.0 || k.lod == 2 { return } let (x, y) = (dent.x * r, c.y + hh * 0.86); k.tube(&[vec3(c.x, y - 0.03, c.z), vec3(c.x + x * 0.06, y + r * 0.24, c.z), vec3(c.x + x * 0.32, y + r * 0.42, c.z + r * 0.1)], &[r * 0.2, r * 0.1, r * 0.13], 6, DRY) }
/// The same on the ground or in a bed, with the earth it has pressed up round its foot.
fn gourd_down(k: &mut K, c: Vec3, r: f32, hh: f32, ribs: f32, p: S) { gourd(k, c - Vec3::Y * r * 0.06, r, hh, ribs, p); if k.lod < 2 { k.lathe(c - Vec3::Y * 0.05, &[(r * 1.42, 0.0), (r * 1.12, 0.05 + r * 0.07), (r * 0.92, 0.05 + r * 0.17), (r * 0.7, 0.05 + r * 0.12)], 13, EARTH) } }
/// Runner that thins out along `pts` and ends in a curl; `side` is the way it curls.
fn tendril(k: &mut K, pts: &[Vec3], r0: f32, curl: f32, side: Vec3, p: S) {
    let mut v = bend(pts, 0.5, match k.lod { 0 => 5, 1 => 2, _ => 1 }); let n0 = v.len(); if v.len() < 2 { return } let end = v[n0 - 1]; let d = (end - v[n0 - 2]).normalize_or(Vec3::X); let w = (side - d * side.dot(d)).normalize_or(d.any_orthonormal_vector());
    let m = n0 - 1; let tip = r0.min(0.013); let rr: Vec<f32> = (0..=m).map(|i| tip + (r0 - tip) * (1.0 - i as f32 / m as f32).powf(1.25)).collect(); k.tube(&v, &rr, if r0 > 0.06 { 9 } else { 5 }, p); if k.lod == 2 || curl <= 0.0 { return }
    // two and a half turns, each closer than the last, and pulled out sideways like a spring
    v.clear(); v.push(end); let n = if k.hi() { 34 } else { 13 }; for q in 1..=n { let u = q as f32 / n as f32; let a = u * TAU * 2.5; let c = curl * (1.0 - 0.75 * u); v.push(end + w * curl + (d * a.sin() - w * a.cos()) * c + (d.cross(w) * 1.5 + d * 0.5) * curl * u) }
    let rr: Vec<f32> = (0..v.len()).map(|i| tip * (1.0 - 0.75 * i as f32 / n as f32)).collect(); k.tube(&v, &rr, if k.hi() { 6 } else { 3 }, p) }
/// Lying cider barrel, its axis along Z, resting on y = c.y; heads at +-0.55.
fn barrel(k: &mut K, c: Vec3, r: f32, i: i32) { let q = 0.88 + 0.22 * h(i, 51); k.at(t(c.x, c.y + r, c.z) * rz(h(i, 52) * 3.0) * rx(PI * 0.5), |k| {
    let e = r * 0.84; k.lathe(Vec3::ZERO, &[(0.0, -0.5), (e - 0.04, -0.5), (e - 0.04, -0.55), (e, -0.55), (r * 0.95, -0.3), (r, 0.0), (r * 0.95, 0.3), (e, 0.55), (e - 0.04, 0.55), (e - 0.04, 0.5), (0.0, 0.5)], if k.lod == 2 { 22 } else { 14 }, OAK.k(q));
    if k.lod < 2 { for (y, a, b) in [(-0.5f32, e + 0.004, e + 0.02), (-0.24, r * 0.965, r * 0.985), (0.18, r * 0.985, r * 0.965), (0.44, e + 0.02, e + 0.004)] { k.lathe(vec3(0.0, y, 0.0), &[(a - 0.02, 0.0), (a + 0.012, 0.0), (b + 0.012, 0.06), (b - 0.02, 0.06)], 14, HOOP) } k.c(vec3(0.0, 0.5, -e * 0.5), 0.04, 0.035, 0.035, 7, 0.0, OAK_D) } }) }
fn spoked(k: &mut K, c: Vec3, r: f32, w: f32, x: Mat4) { k.at(t(c.x, c.y, c.z) * x * rz(PI * 0.5), |k| { k.lathe(Vec3::ZERO, &[(r - 0.09, -w * 0.5), (r, -w * 0.5), (r, w * 0.5), (r - 0.09, w * 0.5), (r - 0.09, -w * 0.5)], 18, HOOP); k.c(vec3(0.0, -w * 0.8, 0.0), 0.12, 0.12, w * 1.6, 10, 0.01, CORAL); if k.lod < 2 { for i in 0..8 { let a = i as f32 / 8.0 * TAU; k.rod(vec3(a.cos() * 0.1, 0.0, a.sin() * 0.1), vec3(a.cos() * (r - 0.06), 0.0, a.sin() * (r - 0.06)), 0.03, 5, CORAL) } } else { k.c(vec3(0.0, -0.02, 0.0), r - 0.08, r - 0.08, 0.04, 10, 0.0, CORAL.k(0.8)) } }) }
fn bale(k: &mut K, c: Vec3, q: Quat, i: i32) { k.br(c, vec3(1.1, 0.46, 0.55), 0.05, q, STRAW.k(0.86 + 0.24 * h(i, 61))); if k.lod < 2 { for x in [-0.28f32, 0.28] { k.br(c + q * vec3(x, 0.0, 0.0), vec3(0.025, 0.475, 0.565), 0.0, q, TIMBER_D) } } if k.hi() { for n in 0..7 { let p = vec3(j(i * 9 + n, 1) * 0.5, 0.23, j(i * 9 + n, 2) * 0.25); k.br(c + q * p, vec3(0.2, 0.012, 0.012), 0.0, q * Quat::from_rotation_y(h(i * 9 + n, 3) * 3.0) * Quat::from_rotation_z(0.4), STRAW) } } }

// ---------- Glasswort: the house, the tunnel, the prize ----------
/// Ways of a thick stem through one 5 m piece; every one meets itself at +-2.5, so pieces join.
/// The seven stems of the tunnel: height, side, thickness.
const STEMS: [(f32, f32, f32); 7] = [(0.16, 1.42, 0.15), (0.95, 1.52, 0.10), (1.75, 1.40, 0.085), (0.22, -1.44, 0.14), (1.1, -1.52, 0.095), (2.0, -1.28, 0.08), (2.62, 0.35, 0.09)];
/// Where stem `i` runs at `x` of a piece; every piece joins every other, and the house and the prize take the stems up from here.
fn stem_p(i: usize, x: f32) -> Vec3 { let (y0, z0, _) = STEMS[i % 7]; let (f, a) = (i as f32 * 1.3, x / 5.0 * TAU); vec3(x, y0 + 0.13 * (a + f).sin() + 0.05 * (a * 2.0 + f).cos(), z0 + 0.09 * (a + f * 2.0).cos()) }
fn stems(k: &mut K, side: bool) { let n = match k.lod { 0 => 16, 1 => 8, _ => 4 }; for (i, (y0, z0, r)) in STEMS.into_iter().enumerate() {
        let v: Vec<Vec3> = (0..=n).map(|q| { let x = -2.52 + 5.04 * q as f32 / n as f32; let mut p = stem_p(i, x); if side && z0 < 0.0 { let e = smoothstep(1.55, 0.75, x.abs()); if y0 < 0.5 { p.y = lerp(p.y, 0.02, e) } else { p.y = lerp(p.y, 2.38 + 0.12 * (i as f32 - 4.0), e); p.z = lerp(p.z, -1.12, e * 0.5) } } p }).collect();
        k.tube(&v, &[r], 7, if i % 2 == 0 { STEM } else { STEM_D }) } }
/// Point and outward direction of the green vault at angle `a` (0 = ground at -Z, PI = ground at +Z).
fn vault(a: f32) -> (Vec3, Vec3) { let (c, q) = (a.cos(), a.sin()); let p = vec3(0.0, 2.78 * q.abs().powf(0.62), -1.62 * c.signum() * c.abs().powf(0.62)); (p, vec3(0.0, q + 0.02, -c).normalize()) }
/// The angle at a share of the vault's length, so leaves lie as thick on the sides as on top.
fn along(u: f32) -> f32 { let n = 48; let at = |i: i32| vault(0.02 + (PI - 0.04) * i as f32 / n as f32).0; let all: f32 = (0..n).map(|i| at(i).distance(at(i + 1))).sum(); let mut s = u * all; for i in 0..n { let d = at(i).distance(at(i + 1)); if s <= d { return 0.02 + (PI - 0.04) * (i as f32 + s / d.max(1e-4)) / n as f32 } s -= d } PI - 0.02 }
fn tunnel(k: &mut K, side: bool) {
    // ribs of the glasshouse that the vine took along, some with a pane still in them
    for (i, x) in [-1.88f32, -0.95, 0.95, 1.88].into_iter().enumerate() { let e = j(i as i32, 31) * 0.05; let v: Vec<Vec3> = (0..=8).map(|q| { let (p, _) = vault(0.04 + (PI - 0.08) * q as f32 / 8.0); vec3(x + e * p.y, p.y - 0.06, p.z * 0.97) }).collect(); for w in v.windows(2) { k.beam(w[0], w[1], 0.07, 0.07, 0.0, FRAME) } }
    if k.lod < 2 { for (x, a, w) in [(-1.41f32, 0.95f32, 0.78f32), (1.42, 2.15, 0.8), (0.0, 1.35, 0.6)] { let (p, n) = vault(a); k.br(vec3(x, p.y - 0.05, p.z), vec3(w, 0.02, 0.62), 0.0, Quat::from_rotation_arc(Vec3::Y, n), PANE) } }
    stems(k, side); let gap = |x: f32, p: Vec3| side && p.z < -0.2 && p.y < 2.2 && x.abs() < 1.0;
    // dark inner skin low on both sides: nobody looks through where nobody can shoot through
    for z in [-1.0f32, 1.0] { let parts: &[(f32, f32)] = if side && z < 0.0 { &[(-2.5, -0.95), (0.95, 2.5)] } else { &[(-2.5, 2.5)] }; for (a, b) in parts { let g = if k.lod == 2 { 2 } else { 8 }; for e in [-1.0f32, 1.0] { let m = grid(&lin(*a, *b, g), &lin(0.0, 1.0, 4), 180.0, |x, v| { let w = 0.09 * (x * 2.5133 + v * 4.0 + z).sin() + 0.05 * (x * 5.0265 + v * 7.0).cos(); vec3(if e * z > 0.0 { a + b - x } else { x }, -0.3 + (2.05 + w * 2.0) * v, z * (1.66 + w * 0.4 + e * 0.05 * (1.0 - v) - 0.12 * v * v)) }); k.put(m, s(Mat::Flat, 0x5A8740)) } } }
    let mut m = MeshData::new(); let (n, big) = fewer(k, 640); for i in 0..n { let x = -2.6 + 5.2 * (i as f32 + h(i, 11)) / n as f32; let a = along(h(i, 12)); let (p, o) = vault(a); if gap(x, p) { continue } let out = i % 9 < 5; let d = if out { 0.10 + 0.13 * h(i, 13) } else { -0.12 * h(i, 13) }; let q = vec3(x, p.y + j(i, 17) * 0.06, p.z) + o * d;
        leaf(&mut m, vec3(q.x, q.y.max(0.14), q.z), (if out { o } else { -o }) + vec3(j(i, 14), j(i, 15) * 0.6 + if out { 0.3 } else { 0.0 }, j(i, 16)) * 0.5, h(i, 18) * TAU, (0.5 + 0.24 * h(i, 19)) * big, tone(&GREEN, i + 7), (30.0 + 40.0 * p.y / 2.7) as u8, if out { 0.72 + 0.28 * p.y / 2.7 } else { 0.6 + 0.1 * p.y }) }
    // the walls as seen from the way: leaves flat against them, thick enough to hide the skin
    let (n, big) = fewer(k, 190); for i in 0..n { let e = if i % 2 == 0 { 1.0 } else { -1.0 }; let (x, y) = (-2.55 + 5.1 * (i as f32 + h(i, 51)) / n as f32, 0.12 + 2.0 * h(i, 52)); let q = vec3(x, y, e * (1.50 - 0.09 * h(i, 53) - 0.10 * smoothstep(1.5, 2.1, y))); if gap(x, q) { continue } leaf(&mut m, q, vec3(j(i, 54) * 0.22, 0.12 + j(i, 55) * 0.2, -e), h(i, 56) * TAU, (0.52 + 0.2 * h(i, 57)) * big, tone(&GREEN, i + 300), 14, 0.66 + 0.1 * y) }
    // shoots that hang into the way, above head height, and runners on the ground outside
    let (n, big) = fewer(k, 26); for i in 0..n { let (x, z) = (-2.3 + 4.6 * h(i, 21), j(i, 22) * 0.9); leaf(&mut m, vec3(x, 2.36 + 0.2 * h(i, 23), z), vec3(j(i, 24), 0.2, j(i, 25)), h(i, 26) * TAU, 0.42 * big, tone(&GREEN, i + 70), 90, 0.75) }
    let (n, big) = fewer(k, 44); for i in 0..n { let e = if i % 2 == 0 { 1.0 } else { -1.0 }; let x = -2.4 + 4.8 * h(i, 27); let z = e * (1.85 + 0.6 * h(i, 28)); if gap(x, vec3(0.0, 0.0, z)) { continue } leaf(&mut m, vec3(x, 0.16 + 0.12 * h(i, 29), z), vec3(j(i, 30) * 0.5, 1.0, e * 0.6), h(i, 32) * TAU, 0.6 * big, tone(&GREEN, i + 130), 20, 0.7) } k.raw(m);
    // blossoms and small gourds, warm spots that show the way
    for (i, (x, a, r)) in [(-2.0f32, 0.75f32, 0.13f32), (-0.5, 2.3, 0.16), (1.2, 0.95, 0.12), (2.1, 2.05, 0.15), (0.35, 1.45, 0.10)].into_iter().enumerate() { let (p, o) = vault(a); let c = vec3(x, p.y - 0.16, p.z) - o * 0.22; if gap(x, c) { continue } k.rod(c + Vec3::Y * r * 1.6, c + o * 0.3 + Vec3::Y * (r * 1.6 + 0.1), 0.015, 5, STEM); gourd(k, c - Vec3::Y * r * 0.2, r, r * 1.9, 6.0, if i % 2 == 0 { GOURD } else { GOURD_G }) }
    if k.lod < 2 { for i in 0..9 { let (p, o) = vault(0.5 + 2.1 * h(i, 41)); let x = -2.3 + 4.6 * h(i, 42); if gap(x, p) { continue } let c = vec3(x, p.y, p.z) + o * if i % 2 == 0 { 0.26 } else { -0.16 }; let d = if i % 2 == 0 { o } else { -o }; k.cone(c, c + d * 0.13, 0.02, 0.075, 6, s(Mat::Flat, 0xF2B23C)) } }
    // solid: both sides to 2.2 m, the vault above; the side way is a real gap 1.7 m wide
    k.sb(vec3(0.0, 1.0, 1.66), vec3(5.1, 2.5, 0.34)); if side { for e in [-1.0f32, 1.0] { k.sb(vec3(e * 1.7, 1.0, -1.66), vec3(1.7, 2.5, 0.34)) } k.sb(vec3(0.0, 2.48, -1.5), vec3(1.8, 0.2, 0.5)) } else { k.sb(vec3(0.0, 1.0, -1.66), vec3(5.1, 2.5, 0.34)) }
    k.sb(vec3(0.0, 2.8, 0.0), vec3(5.1, 0.2, 2.2)); for e in [-1.0f32, 1.0] { k.sbr(vec3(0.0, 2.5, e * 1.36), vec3(5.1, 0.18, 0.75), Quat::from_rotation_x(e * 0.72)) }
}
/// Five metres of the green tunnel, way 2.8 m wide and 2.4 m high along X.
fn vine_tunnel(k: &mut K) { tunnel(k, false) }
/// The same with a way out on the -Z side.
fn vine_tunnel_side(k: &mut K) { tunnel(k, true) }

/// Glasshouse 12 x 7 m, ridge 4.9 m. Door in the gable at -X; the gable at +X is gone, pushed out by what grew inside.
/// From a tunnel piece's own space to the house's: the first piece begins 6.9 m from its middle.
const GO: Vec3 = vec3(9.32, 0.0, 0.0);
fn burst_house(k: &mut K) {
    let (l, w, y0, y1, top) = (6.0f32, 3.5f32, 0.75f32, 2.6f32, 4.9f32); let bays = 10; let bl = l * 2.0 / bays as f32; k.jit = 0.03;
    k.b(vec3(0.0, -0.2, 0.0), vec3(12.4, 0.44, 7.4), 0.03, COPE); k.sb(vec3(0.0, -0.2, 0.0), vec3(12.4, 0.44, 7.4));
    // brick feet and copings; the burst end keeps only its two stumps
    for z in [-w, w] { k.b(vec3(0.0, y0 * 0.5, z), vec3(l * 2.0 + 0.24, y0, 0.24), 0.02, BRICK); k.b(vec3(0.0, y0 + 0.03, z), vec3(l * 2.0 + 0.32, 0.08, 0.34), 0.02, COPE); k.sb(vec3(0.0, y1 * 0.5, z), vec3(l * 2.0 + 0.24, y1, 0.24)) }
    for e in [-1.0f32, 1.0] { let c = e * (w + 0.75) * 0.5; k.b(vec3(-l, y0 * 0.5, c), vec3(0.24, y0, w - 0.75), 0.02, BRICK); k.b(vec3(-l, y0 + 0.03, c), vec3(0.34, 0.08, w - 0.7), 0.02, COPE); k.sb(vec3(-l, 1.55, c), vec3(0.24, 3.1, w - 0.75)); k.b(vec3(-l, 1.65, c), vec3(0.03, y1 - y0, w - 0.85), 0.0, PANE); k.b(vec3(-l, 1.2, e * 0.78), vec3(0.16, 2.4, 0.13), 0.02, FRAME); k.b(vec3(-l, 1.65, c), vec3(0.06, y1 - y0, 0.07), 0.0, FRAME);
        k.br(vec3(l, 0.3, e * 2.85), vec3(0.24, 0.62, 1.1), 0.03, Quat::from_rotation_x(-e * 0.05), BRICK); k.sb(vec3(l, 0.35, e * 2.85), vec3(0.26, 0.74, 1.1)) }
    k.b(vec3(-l, 2.42, 0.0), vec3(0.16, 0.13, 1.7), 0.02, FRAME); for q in [-1.0f32, 1.0] { k.at(t(-l, 0.0, 0.0) * ry(-PI * 0.5), |k| { let pts = [vec2(0.05 * q, y1 + 0.05), vec2(w * q * 0.96, y1 + 0.03), vec2(0.05 * q, top - 0.08)]; k.ex(&pts, 0.025, 0.0, Mat4::IDENTITY, PANE); k.b(vec3(q * w * 0.5, y1 + 0.55, 0.0), vec3(0.06, 1.1, 0.06), 0.0, FRAME) }) } k.b(vec3(-l, (y1 + top) * 0.5, 0.0), vec3(0.08, top - y1, 0.08), 0.0, FRAME); k.b(vec3(-l, y1, 0.0), vec3(0.14, 0.13, w * 2.0), 0.02, FRAME); k.sb(vec3(-l, 3.3, 0.0), vec3(0.2, 1.7, 3.6));
    // the door stands open, with a notice that comes too late
    k.at(t(-l - 0.12, 0.0, -0.8) * ry(-1.9), |k| { for z in [0.05, 1.35] { k.b(vec3(0.0, 1.15, z), vec3(0.06, 2.2, 0.1), 0.0, FRAME) } for y in [0.1, 0.95, 2.2] { k.b(vec3(0.0, y, 0.7), vec3(0.06, 0.1, 1.36), 0.0, FRAME) } k.b(vec3(0.0, 0.52, 0.7), vec3(0.04, 0.78, 1.24), 0.0, TEAL); k.b(vec3(0.0, 1.57, 0.7), vec3(0.02, 1.16, 1.24), 0.0, PANE) });
    k.at(t(-l - 0.16, 1.62, 2.1) * ry(PI * 0.5), |k| { k.board(Vec3::ZERO, 1.5, 0.62, 0.05, CREAM, Some(TEAL)); k.text(vec3(0.0, 0.12, -0.06), "KEEP THE", 0.16, 0.01, INK); k.text(vec3(0.0, -0.14, -0.06), "DOOR SHUT", 0.16, 0.01, INK) });
    // side walls and roof: one rhythm of posts, bars and panes; panes are missing where the vine went through
    let gone = |e: f32, i: i32, u: i32| -> bool { let v = i * 7 + u * 3 + if e > 0.0 { 1 } else { 0 }; i >= bays - 1 || (i >= 5 && h(v, 71) < 0.42) || h(v, 72) < 0.08 };
    for e in [-1.0f32, 1.0] { let nr = vec3(0.0, w, e * (top - y1)).normalize(); let lean = |i: i32| if i == bays { 0.32 } else { 0.0 };
        k.beam(vec3(-l, y1, e * w), vec3(l, y1, e * w), 0.14, 0.14, 0.02, FRAME); k.beam(vec3(-l, 1.68, e * w), vec3(l - 0.4, 1.68, e * w), 0.05, 0.05, 0.0, FRAME); k.beam(vec3(-l, (y1 + top) * 0.5, e * w * 0.5), vec3(l - 0.5, (y1 + top) * 0.5, e * w * 0.5), 0.06, 0.06, 0.0, FRAME);
        for i in 0..=bays { let x = -l + i as f32 * bl; let g = if i == 0 || i == bays { 0.14 } else { 0.08 }; k.beam(vec3(x, y0, e * w), vec3(x + lean(i), y1, e * (w + lean(i) * 0.5)), g, g, 0.0, FRAME); k.beam(vec3(x, y1, e * w), vec3(x, top, 0.0), g, 0.1, 0.0, FRAME); if i == bays { continue }
            let xc = x + bl * 0.5; if !gone(e, i, 0) { k.b(vec3(xc, (y0 + y1) * 0.5, e * w), vec3(bl - 0.08, y1 - y0, 0.025), 0.0, PANE) } for u in 0..2 { if gone(e, i, u + 1) { continue } let (a, b) = (vec3(xc, y1, e * w).lerp(vec3(xc, top, 0.0), u as f32 * 0.5), vec3(xc, y1, e * w).lerp(vec3(xc, top, 0.0), u as f32 * 0.5 + 0.49)); k.br((a + b) * 0.5 + nr * 0.02, vec3(bl - 0.09, 0.025, a.distance(b)), 0.0, Quat::from_rotation_arc(Vec3::Y, nr), PANE) } }
        k.sramp(vec3(0.0, y1 + 0.04, e * w * 1.03), vec3(0.0, top + 0.06, 0.0), l * 2.0 + 0.1, 0.12) }
    k.beam(vec3(-l - 0.15, top + 0.05, 0.0), vec3(l - 0.2, top + 0.05, 0.0), 0.22, 0.18, 0.03, TEAL); for (x, a) in [(-l, 0.0f32), (l - 0.25, 0.5)] { k.at(t(x, top + 0.1, 0.0) * rz(-a), |k| { k.beam(Vec3::ZERO, vec3(0.0, 0.5, 0.0), 0.1, 0.1, 0.015, TEAL); k.ball(vec3(0.0, 0.56, 0.0), 0.1, 8, AMBER) }) }
    // the pushed-out gable: bars bent outwards, two frames lying where they fell
    for (i, z) in [-2.6f32, -1.75, 1.75, 2.6].into_iter().enumerate() { let a = 0.55 + 0.35 * h(i as i32, 73); k.beam(vec3(l, y1, z), vec3(l + a * 1.2, y1 - 1.2 + a * 0.3, z * 1.12), 0.08, 0.07, 0.0, FRAME) } for z in [-3.35f32, 3.45] { k.at(t(l + 1.3, 0.06, z) * ry(0.4 * z) * rz(0.05), |k| { for q in [-0.6f32, 0.6] { k.b(vec3(q, 0.03, 0.0), vec3(0.08, 0.06, 1.3), 0.0, FRAME); k.b(vec3(0.0, 0.03, q), vec3(1.28, 0.06, 0.08), 0.0, FRAME) } k.b(vec3(0.0, 0.02, 0.2), vec3(1.1, 0.015, 0.8), 0.0, PANE) }) }
    // beds on both sides of the aisle, 2.6 m free between them
    for e in [-1.0f32, 1.0] { let z = e * 2.36; for (x0, x1) in [(-5.4f32, -1.7f32), (-0.1, 4.6)] { let (c, d) = ((x0 + x1) * 0.5, x1 - x0); k.b(vec3(c, 0.31, z), vec3(d, 0.66, 1.9), 0.03, OAK); k.b(vec3(c, 0.6, z), vec3(d - 0.14, 0.12, 1.76), 0.0, EARTH); k.b(vec3(c, 0.64, z - e * 0.95), vec3(d + 0.06, 0.06, 0.12), 0.01, TIMBER); k.sb(vec3(c, 0.33, z), vec3(d, 0.68, 1.9)) } }
    // what grew: a knot of trunks in the far beds, along the ridge and out through the roof
    let n = |k: &K, a: usize| if k.hi() { a } else if k.lod == 1 { a / 2 } else { a / 4 }.max(2); for (i, (a, b, c, d, r)) in [(vec3(2.6, 0.55, -2.3), vec3(3.4, 2.4, -1.7), vec3(4.6, 3.5, -0.9), stem_p(6, -1.75) + GO, 0.24f32), (vec3(1.4, 0.55, 2.4), vec3(2.4, 2.7, 1.9), vec3(4.4, 3.2, 1.3), stem_p(2, -1.75) + GO, 0.2), (vec3(3.6, 0.5, -2.6), vec3(4.6, 0.95, -2.2), vec3(5.6, 0.75, -1.75), stem_p(3, -1.75) + GO, 0.19), (vec3(3.4, 0.5, 2.5), vec3(4.8, 0.95, 2.0), vec3(5.8, 0.6, 1.7), stem_p(0, -1.75) + GO, 0.17), (vec3(0.6, 0.55, -2.4), vec3(1.0, 2.4, -2.2), vec3(1.7, 4.5, -1.5), vec3(3.4, 5.2, -0.6), 0.15), (vec3(2.0, 0.55, 2.5), vec3(1.6, 2.5, 2.7), vec3(0.6, 4.2, 2.0), vec3(-1.6, 4.35, 1.35), 0.12)].into_iter().enumerate() {
        let m = n(k, 14); let mut v: Vec<Vec3> = (0..=m).map(|q| { let u = q as f32 / m as f32; let o = 1.0 - u; a * o * o * o + b * 3.0 * o * o * u + c * 3.0 * o * u * u + d * u * u * u + vec3(0.0, (u * 9.0 + i as f32).sin(), (u * 8.0 + i as f32 * 2.0).cos()) * 0.07 * (u * PI).sin() }).collect();
        let d0 = (v[1] - v[0]).normalize_or(Vec3::Y); let out = vec3(-d0.x, 0.0, -d0.z).normalize_or(Vec3::X); v[0] -= d0 * 0.02; v.insert(0, a + out * 0.16 - Vec3::Y * 0.16); v.insert(0, a + out * 0.22 - Vec3::Y * 0.42);
        let col = if i % 2 == 0 { STEM } else { STEM_D }; let e = [0.092f32, 0.087, 0.135, 0.145, 0.05, 0.045][i]; let m = v.len() - 1; let rr: Vec<f32> = (0..=m).map(|q| { let u = q as f32 / m as f32; lerp(r, e, u) + r * 0.45 * smoothstep(0.16, 0.0, u) }).collect(); k.tube(&v, &rr, if i > 3 { 6 } else { 7 }, col);
        if i > 3 { let (q, w) = (v[m], v[m] - v[m - 1]); let w = w.normalize_or(Vec3::X); tendril(k, &[q - w * 0.03, q + w * 0.35 + Vec3::Y * 0.02, q + w * 0.6], e, 0.17, Vec3::Y, col) } }
    // the thinner stems of the tunnel begin as runners on the last posts
    for (i, e) in [(1usize, 1.0f32), (4, -1.0), (5, -1.0)] { let to = stem_p(i, -1.9) + GO; let r = STEMS[i].2; let v = bend(&[to, to.lerp(vec3(6.1, to.y * 0.8, e * 3.2), 0.45) + Vec3::Y * 0.12, vec3(6.0, to.y * 0.7, e * 3.3), vec3(5.2, to.y * 0.7 + 0.25, e * 3.42)], 0.5, if k.hi() { 5 } else { 2 }); let m = v.len() - 1; let rr: Vec<f32> = (0..=m).map(|q| r * (1.0 - 0.8 * q as f32 / m as f32)).collect(); k.tube(&v, &rr, 6, if i % 2 == 0 { STEM } else { STEM_D }) }
    // thin runners on bars, purlins and ridge carry every cluster on the glass
    let roof = |x: f32, v: f32, e: f32, u: f32| vec3(x, lerp(y1, top, v) + 0.10 + u, e * w * (1.0 - v)); let ns = match k.lod { 0 => 6, 1 => 3, _ => 1 };
    for e in [-1.0f32, 1.0] { for b in 4..=bays { let x = -l + b as f32 * bl; let from = 0.34 * h(b as i32 + if e > 0.0 { 20 } else { 0 }, 112) * smoothstep(9.0, 4.0, b as f32); let v: Vec<Vec3> = (0..=ns).map(|q| { let u = q as f32 / ns as f32; roof(x + 0.05 * (u * 8.0 + b as f32).sin(), lerp(1.0, from, u), e, 0.02 * (u * 17.0).sin()) }).collect(); let rr: Vec<f32> = (0..=ns).map(|q| lerp(0.042, 0.016, q as f32 / ns as f32)).collect(); k.tube(&v, &rr, 4, TWIG) }
        for (t0, x0) in [(0.5f32, -1.4f32), (0.03, 0.8)] { let v: Vec<Vec3> = (0..=ns * 2).map(|q| { let u = q as f32 / (ns * 2) as f32; roof(lerp(6.1, x0, u), t0 + 0.012 * (u * 21.0).sin(), e, 0.02 + 0.015 * (u * 13.0).cos()) }).collect(); let rr: Vec<f32> = (0..=ns * 2).map(|q| lerp(0.05, 0.016, q as f32 / (ns * 2) as f32)).collect(); k.tube(&v, &rr, 4, TWIG) }
        for b in 6..=bays { let x = -l + b as f32 * bl; k.tube(&[vec3(x, -0.05, e * (w + 0.30)), vec3(x + 0.08, 0.7, e * (w + 0.24)), vec3(x - 0.04, 1.7, e * (w + 0.14)), roof(x, 0.0, e, 0.04)], &[0.05, 0.04, 0.03, 0.025], 4, TWIG) } }
    let v: Vec<Vec3> = (0..=ns * 2).map(|q| { let u = q as f32 / (ns * 2) as f32; vec3(lerp(5.9, -2.6, u), top + 0.17, 0.10 * (u * 12.0).sin()) }).collect(); let rr: Vec<f32> = (0..=ns * 2).map(|q| lerp(0.07, 0.02, q as f32 / (ns * 2) as f32)).collect(); k.tube(&v, &rr, 4, STEM);
    // two runners make the green ring round the burst end
    let ring = |x: f32, a: f32| { let q = vec3(l + x + 0.07 * (a * 5.0).sin(), 0.15 + 3.35 * a.sin(), 2.78 * a.cos()); if a == 0.0 || a == PI { q - Vec3::Y * 0.2 } else { q } }; for x in [0.35f32, 0.85] { let n = match k.lod { 0 => 14, 1 => 9, _ => 6 }; let v: Vec<Vec3> = (0..=n).map(|q| ring(x, PI * q as f32 / n as f32)).collect(); k.tube(&v, &[0.055], 4, TWIG) }
    let mut m = MeshData::new(); let (c, big) = fewer(k, 620); for i in 0..c { let e = if i % 2 == 0 { 1.0 } else { -1.0 }; let part = i % 10; let (p, n, z) = if part < 4 { let u = h(i, 81).sqrt(); let line = h(i, 113) < 0.36; let at = if line { let low = h(i, 114) < 0.45; (lerp(if low { 0.9 } else { -1.3 }, 6.0, u), if low { 0.04 } else { 0.5 }) } else { let b = 4.0 + (u * 6.99).floor(); (-l + b * bl, lerp(0.34 * smoothstep(9.0, 4.0, b), 1.0, h(i, 82))) };
                (roof(at.0 + j(i, 115) * 0.14, (at.1 + j(i, 116) * 0.03).clamp(0.0, 1.0), e, 0.05 + 0.07 * h(i, 83)), vec3(0.0, 1.0, e * 0.6), 0.6) }
            else if part < 6 { let x = -l + (6.0 + (h(i, 84) * 4.99).floor()) * bl + j(i, 117) * 0.16; (vec3(x, 0.2 + 2.4 * h(i, 85), e * (w + 0.27 + 0.1 * h(i, 86))), vec3(0.0, 0.3, e), 0.6) } else if part < 8 { let x = lerp(-5.2, 4.6, h(i, 87)); (vec3(x, 0.85 + 0.55 * h(i, 88) * saturate((x + 5.0) / 6.0), e * (1.65 + 1.4 * h(i, 89))), vec3(0.0, 0.8, -e * 0.5), 0.5) }
            else { let a = (0.02 + 0.96 * h(i, 92)) * PI; let q = ring(if h(i, 94) < 0.5 { 0.35 } else { 0.85 }, a); (q + vec3(j(i, 93) * 0.16, a.sin() * 0.1, a.cos() * 0.12), vec3(0.8, 0.4, a.cos()), 0.68) };
        if part >= 8 && p.y < 2.5 && p.z.abs() < 1.75 { continue } leaf(&mut m, p, n + vec3(j(i, 95), j(i, 96) * 0.5, j(i, 97)) * 0.5, h(i, 98) * TAU, z * (0.85 + 0.4 * h(i, 99)) * big, tone(&GREEN, i + 300), 40, 0.66 + 0.3 * saturate(p.y / 4.0)) } k.raw(m);
    for (i, (p, r)) in [(vec3(-4.4, 0.64, -2.2), 0.26f32), (vec3(-3.1, 0.64, 2.3), 0.3), (vec3(0.6, 0.64, 2.0), 0.36), (vec3(3.9, 0.64, -1.95), 0.42), (vec3(1.6, 4.0, -1.55), 0.24), (vec3(7.0, 0.0, -2.7), 0.38), (vec3(6.9, 0.0, 2.9), 0.3)].into_iter().enumerate() { let c = if i % 3 == 1 { GOURD_G } else { GOURD.k(0.92 + 0.12 * h(i as i32, 74)) }; if i == 4 { gourd(k, p, r, r * 1.45, 9.0, c) } else { gourd_down(k, p, r, r * 1.45, 9.0, c) } }
    if k.lod < 2 { for i in 0..5 { let z = if i % 2 == 0 { -2.2 } else { 2.2 }; k.lathe(vec3(-5.0 + i as f32 * 0.62, 0.66, z + 0.3), &[(0.09, 0.0), (0.13, 0.16), (0.15, 0.16), (0.15, 0.2), (0.0, 0.19)], 9, s(Mat::Plaster, 0xC97D5B)) } k.c(vec3(-5.35, 0.02, 1.15), 0.14, 0.13, 0.3, 10, 0.01, TEAL); k.rod(vec3(-5.35, 0.12, 1.02), vec3(-5.35, 0.36, 0.74), 0.022, 6, TEAL) }
}
/// The end of the vine: a gourd 2.7 m wide on a market scale that gave up. A ribbon, a dial past its last mark, a sign.
fn prize_gourd(k: &mut K) {
    k.at(rz(-0.045) * rx(0.03), |k| { k.b(vec3(0.0, 0.06, 0.0), vec3(3.3, 0.34, 2.9), 0.03, HOOP); for i in 0..7 { k.b(vec3(-1.38 + i as f32 * 0.46, 0.26, 0.0), vec3(0.43, 0.07, 2.8), 0.012, OAK.k(0.9 + 0.15 * h(i, 75))) } }); k.sb(vec3(0.0, 0.08, 0.0), vec3(3.3, 0.42, 2.9));
    gourd(k, vec3(0.0, 0.22, 0.05), 1.36, 1.82, 13.0, GOURD); k.sc(vec3(0.0, 0.2, 0.05), 1.22, 1.7); let v: Vec<Vec3> = [vec3(0.0, 1.72, 0.05), vec3(0.06, 2.05, 0.1), vec3(0.6, 2.3, 0.35), vec3(1.5, 1.7, 0.5), vec3(2.1, 0.5, 0.0), vec3(2.9, 0.12, -1.6), vec3(3.15, -0.22, -2.1)].to_vec(); let v = bend(&v, 0.4, if k.hi() { 5 } else { 2 }); let m = v.len(); let rr: Vec<f32> = (0..m).map(|i| lerp(0.17, 0.1, i as f32 / m as f32)).collect(); k.tube(&v, &rr, 8, STEM);
    let mut m = MeshData::new(); let (n, big) = fewer(k, 40); for i in 0..n { let p = v[((h(i, 1) * v.len() as f32) as usize).min(v.len() - 1)] + vec3(j(i, 2), j(i, 3) * 0.5, j(i, 4)) * 0.3; leaf(&mut m, p.max(vec3(-9.0, 0.15, -9.0)), vec3(j(i, 5), 1.0, j(i, 6)), h(i, 7) * TAU, 0.55 * big, tone(&GREEN, i + 500), 40, 0.9) } k.raw(m);
    // seen from here the tunnel ends 5.6 m away: its stems thin out into curls
    k.at(ry(-(PI * 0.5 + 0.35)) * t(-8.02, 0.0, 0.0), |k| for (i, (y0, z0, r)) in STEMS.into_iter().enumerate() { let (a, b) = (stem_p(i, 2.3), stem_p(i, 2.6)); let e = if z0 > 0.0 { 1.0 } else { -1.0 }; let low = y0 < 0.5; let c = vec3(3.15, if low { 0.07 } else { b.y + 0.16 }, b.z + e * if low { 0.35 } else { 0.18 }); let d = vec3(3.55 + 0.35 * h(i as i32, 118), if low { 0.06 } else { b.y - 0.05 }, c.z + e * 0.22); tendril(k, &[a, b, c, d], r, 0.055 + 0.3 * r, if low { vec3(0.0, 0.0, e) } else { vec3(0.0, -1.0, 0.0) }, if i % 2 == 0 { STEM } else { STEM_D }) });
    // the scale's pillar with its dial; the hand went round and stuck
    k.at(t(-1.42, 0.2, -1.15), |k| { k.c(Vec3::ZERO, 0.13, 0.09, 1.55, 10, 0.02, TEAL); k.at(t(0.0, 1.95, 0.0) * rx(PI * 0.5), |k| { k.c(vec3(0.0, -0.09, 0.0), 0.46, 0.46, 0.18, 20, 0.02, TEAL) }); k.at(t(0.0, 1.95, -0.1) * rx(-PI * 0.5), |k| k.c(Vec3::ZERO, 0.4, 0.4, 0.012, 20, 0.0, CREAM)); if k.lod < 2 { for i in 0..12 { let a = i as f32 / 12.0 * TAU; k.br(vec3(a.sin() * 0.34, 1.95 + a.cos() * 0.34, -0.118), vec3(0.018, 0.07, 0.01), 0.0, Quat::from_rotation_z(-a), INK) } } k.beam(vec3(0.0, 1.95, -0.13), vec3(0.23, 2.13, -0.13), 0.035, 0.015, 0.0, CORAL); k.beam(vec3(0.23, 2.13, -0.13), vec3(0.3, 1.98, -0.17), 0.03, 0.012, 0.0, CORAL); k.sc(Vec3::ZERO, 0.16, 2.3) });
    // rosette on the gourd, and the grower's sign
    k.at(t(0.35, 1.25, -1.24) * rx(0.28), |k| { k.at(rx(-PI * 0.5), |k| { k.c(Vec3::ZERO, 0.27, 0.27, 0.05, 16, 0.01, CORAL); k.c(vec3(0.0, 0.05, 0.0), 0.17, 0.17, 0.03, 16, 0.01, CREAM) }); k.text(vec3(0.0, 0.0, -0.09), "1", 0.2, 0.01, INK); for e in [-1.0f32, 1.0] { k.br(vec3(e * 0.09, -0.4, 0.0), vec3(0.11, 0.42, 0.02), 0.0, Quat::from_rotation_z(e * 0.2), CORAL) } });
    k.at(t(1.35, 0.0, -1.75) * ry(-0.25), |k| { k.rod(vec3(0.0, -0.3, 0.03), vec3(0.0, 1.05, 0.03), 0.035, 7, TIMBER_D); k.board(vec3(0.0, 0.98, 0.0), 1.15, 0.58, 0.05, CREAM, Some(TEAL)); k.text(vec3(0.0, 1.09, -0.06), "STILL", 0.17, 0.01, INK); k.text(vec3(0.0, 0.84, -0.06), "GROWING", 0.17, 0.01, INK) });
}

// ---------- Copperleaf: the harvest ----------
/// Nine cider barrels in two rows, 4.4 m, with copper leaves raked against the front to the chest.
fn barrel_wall(k: &mut K) { barrels(k); drift(k, vec3(-1.0, 0.0, -0.62), 3.0, 1.7, 1.02, 1, 190); drift(k, vec3(0.75, 0.0, -0.5), 2.5, 1.2, 0.72, 2, 100); blown(k, vec3(-2.2, 0.0, -0.9), 4.7, 1.9, 140) }
/// The same barrels where no copper tree stands (Glasswort, the shores): straw bales and full sacks in front, as high as the leaves are.
fn barrel_wall_straw(k: &mut K) {
    barrels(k); for (i, (x, y, a)) in [(-1.72f32, 0.23f32, 0.03f32), (-0.56, 0.23, -0.04), (0.62, 0.23, 0.05), (-1.2, 0.68, -0.05)].into_iter().enumerate() { bale(k, vec3(x, y, -0.8), Quat::from_rotation_y(a), i as i32) }
    sack(k, vec3(-0.18, 0.46, -0.8), 0.12, 0); sack(k, vec3(0.42, 0.46, -0.84), -0.2, 1); sack(k, vec3(1.42, 0.0, -0.86), 0.25, 2); straw(k, vec3(-0.4, 0.0, -1.15), 4.2, 1.1, 60);
}
/// Full sack standing on `c`, 0.55 m high, tied at the neck.
fn sack(k: &mut K, c: Vec3, a: f32, i: i32) { k.at(Mat4::from_translation(c) * ry(a) * rz(0.05 * j(i, 161)), |k| { k.rb(vec3(0.0, 0.21, 0.0), vec3(0.5, 0.42, 0.36), 0.12, 3, CLOTH.k(0.86 + 0.14 * h(i, 162))); k.cone(vec3(0.0, 0.38, 0.0), vec3(0.0, 0.47, 0.0), 0.13, 0.045, 9, CLOTH.k(0.9)); k.cone(vec3(0.0, 0.47, 0.0), vec3(0.02, 0.56, 0.0), 0.045, 0.085, 9, CLOTH); if k.lod < 2 { k.c(vec3(0.0, 0.47, 0.0), 0.052, 0.052, 0.025, 9, 0.0, OAK_D) } }) }
/// Loose stalks on the ground round `c`, `l` x `w` m, `n` of them.
fn straw(k: &mut K, c: Vec3, l: f32, w: f32, n: i32) { let n = match k.lod { 0 => n, 1 => n / 3, _ => 0 }; for i in 0..n { let p = c + vec3(j(i, 163) * l * 0.5, 0.012, j(i, 164) * w * 0.5); let a = h(i, 165) * TAU; let d = vec3(a.cos(), 0.04 * h(i, 166), a.sin()) * (0.1 + 0.12 * h(i, 167)); k.cone(p - d, p + d, 0.009, 0.006, 3, STRAW.k(0.85 + 0.3 * h(i, 168))) } }
fn barrels(k: &mut K) {
    for z in [-0.34f32, 0.34] { k.b(vec3(0.0, 0.04, z), vec3(4.5, 0.18, 0.14), 0.02, OAK_D) } for i in 0..5 { barrel(k, vec3(-1.76 + i as f32 * 0.88, 0.12, j(i, 53) * 0.04), 0.43, i) } for i in 0..4 { barrel(k, vec3(-1.32 + i as f32 * 0.88, 0.86, j(i, 54) * 0.05), 0.43, i + 5) }
    for e in [-1.0f32, 1.0] { k.ex(&[vec2(0.0, 0.0), vec2(0.34, 0.0), vec2(0.0, 0.3)], 0.6, 0.01, t(e * 2.13, 0.13, 0.0) * ry(if e > 0.0 { 0.0 } else { PI }), TIMBER_D) }
    k.at(t(0.44, 0.0, 0.0), |k| { k.rod(vec3(0.0, 1.05, -0.5), vec3(0.0, 1.05, -0.68), 0.03, 7, AMBER); k.rod(vec3(0.0, 1.05, -0.64), vec3(0.0, 0.96, -0.66), 0.02, 6, AMBER); k.b(vec3(0.0, 1.11, -0.62), vec3(0.12, 0.03, 0.03), 0.008, AMBER) });
    if k.lod < 2 { k.text(vec3(-1.32, 1.27, -0.56), "8", 0.3, 0.008, CHALK); k.text(vec3(1.32, 1.27, -0.56), "9", 0.3, 0.008, CHALK) }
    k.sb(vec3(0.0, 0.8, 0.0), vec3(4.4, 1.7, 1.05)); k.sb(vec3(-0.5, 0.35, -0.82), vec3(3.6, 1.0, 0.6));
}
/// Free-standing heap with two legs sticking out: straw in the trousers, so it is only the scarecrow.
fn buried_joker(k: &mut K) {
    drift(k, vec3(0.0, 0.0, 0.1), 4.4, 2.7, 1.28, 4, 270); drift(k, vec3(1.5, 0.0, -0.35), 2.2, 1.9, 0.8, 5, 70);
    for (x, a, b) in [(-0.62f32, 0.5f32, 0.16f32), (-0.2, 0.78, -0.12)] { k.at(t(x, 0.62, -0.72) * ry(b) * rx(a - PI * 0.5), |k| { k.c(vec3(0.0, -0.3, 0.0), 0.125, 0.105, 0.95, 10, 0.02, DENIM); if k.lod < 2 { for i in 0..9 { let q = i as f32 / 9.0 * TAU; k.cone(vec3(q.cos() * 0.06, 0.6, q.sin() * 0.06), vec3(q.cos() * 0.12, 0.78 + 0.05 * h(i, 55), q.sin() * 0.12), 0.012, 0.004, 4, STRAW) } } k.c(vec3(0.0, 0.62, 0.0), 0.055, 0.055, 0.16, 7, 0.0, STRAW); k.rb(vec3(0.0, 0.84, 0.03), vec3(0.17, 0.17, 0.2), 0.05, 2, OAK_D.mat(Mat::Fabric)); k.rb(vec3(0.0, 0.89, 0.13), vec3(0.16, 0.11, 0.36), 0.045, 2, OAK_D.mat(Mat::Fabric)); k.b(vec3(0.0, 0.955, 0.12), vec3(0.17, 0.035, 0.4), 0.012, BLACK) }) }
    k.b(vec3(-0.6, 0.9, -0.99), vec3(0.15, 0.13, 0.02), 0.0, CORAL.mat(Mat::Fabric));
    // his hat on the handle of the rake that did it
    k.at(t(1.05, 0.55, 0.1) * rz(-0.16) * rx(0.1), |k| { k.rod(Vec3::ZERO, vec3(0.0, 1.5, 0.0), 0.022, 6, TIMBER); k.at(t(0.0, 1.46, 0.0) * rz(0.18), |k| { k.lathe(Vec3::ZERO, &[(0.32, 0.0), (0.33, 0.015), (0.15, 0.04), (0.135, 0.16), (0.06, 0.2), (0.0, 0.2)], 16, STRAW); k.lathe(vec3(0.0, 0.0, 0.0), &[(0.152, 0.045), (0.147, 0.09)], 16, CORAL.mat(Mat::Fabric)) }) });
    k.sb(vec3(0.0, 0.25, 0.1), vec3(3.7, 0.9, 1.9)); k.sb(vec3(0.0, 0.55, 0.12), vec3(2.6, 1.3, 1.25)); k.sb(vec3(-0.42, 0.7, -1.1), vec3(0.8, 0.8, 0.9));
}
/// Village cider press, 3 m high: oak frame, one iron screw, a cheese of cloths, the tray, a tub and a heap of apples.
fn cider_press(k: &mut K) { press(k); drift(k, vec3(0.9, 0.0, 0.9), 2.4, 1.4, 0.45, 6, 60); drift(k, vec3(-0.9, 0.0, 0.85), 1.6, 1.1, 0.3, 7, 30) }
/// The press where no copper tree stands: two sacks wait behind it, straw on the ground.
fn cider_press_straw(k: &mut K) { press(k); sack(k, vec3(0.75, 0.0, 1.0), 0.3, 3); sack(k, vec3(1.3, 0.0, 0.92), -0.15, 4); straw(k, vec3(0.2, 0.0, 1.1), 2.8, 1.1, 50) }
fn press(k: &mut K) {
    for x in [-1.05f32, 1.05] { k.b(vec3(x, 0.02, 0.0), vec3(0.34, 0.3, 1.9), 0.03, OAK_D); k.b(vec3(x, 1.4, 0.0), vec3(0.28, 2.7, 0.3), 0.03, OAK_D.k(1.1)); for e in [-1.0f32, 1.0] { k.beam(vec3(x, 0.16, e * 0.8), vec3(x, 1.05, e * 0.12), 0.14, 0.13, 0.01, OAK_D) } } for y in [0.55f32, 2.55] { k.b(vec3(0.0, y, 0.0), vec3(2.75, 0.34, 0.36), 0.03, OAK_D.k(1.1)) } for x in [-1.29f32, 1.29] { for y in [0.55, 2.55] { k.b(vec3(x, y, 0.0), vec3(0.06, 0.2, 0.1), 0.01, TIMBER) } }
    k.b(vec3(0.0, 0.8, 0.0), vec3(1.75, 0.16, 1.6), 0.03, OAK); for e in [-1.0f32, 1.0] { k.b(vec3(0.0, 0.93, e * 0.77), vec3(1.75, 0.14, 0.07), 0.015, OAK); k.b(vec3(e * 0.85, 0.93, 0.0), vec3(0.07, 0.14, 1.5), 0.015, OAK) } k.b(vec3(0.35, 0.86, -0.93), vec3(0.22, 0.06, 0.34), 0.01, OAK); k.b(vec3(0.35, 0.89, -0.75), vec3(0.18, 0.05, 0.5), 0.0, s(Mat::Glass, 0xC8742C));
    for i in 0..7 { let q = 0.03 * j(i, 56); k.rbr(vec3(q, 0.97 + i as f32 * 0.115, 0.03 * j(i, 57)), vec3(1.18, 0.105, 1.1), 0.045, 2, Quat::from_rotation_y(q), CLOTH.k(0.88 + 0.14 * h(i, 58))); if k.lod < 2 { k.b(vec3(0.0, 1.025 + i as f32 * 0.115, 0.0), vec3(1.26, 0.02, 1.18), 0.0, OAK_D) } } k.b(vec3(0.0, 1.84, 0.0), vec3(1.3, 0.13, 1.2), 0.02, OAK); k.b(vec3(0.0, 1.97, 0.0), vec3(0.5, 0.16, 0.5), 0.02, OAK_D);
    k.c(vec3(0.0, 2.02, 0.0), 0.075, 0.075, 1.1, 10, 0.01, HOOP); if k.hi() { for i in 0..9 { k.ring(vec3(0.0, 2.1 + i as f32 * 0.1, 0.0), 0.075, 0.014, 10, HOOP) } } k.c(vec3(0.0, 2.73, 0.0), 0.2, 0.2, 0.12, 10, 0.015, HOOP); k.rod(vec3(-1.25, 2.95, -0.62), vec3(1.0, 2.95, 0.5), 0.045, 7, TIMBER); k.c(vec3(0.0, 2.88, 0.0), 0.13, 0.13, 0.16, 8, 0.01, HOOP);
    // tub under the spout, ladle, apples heaped at the side
    k.lathe(vec3(0.35, 0.0, -1.2), &[(0.0, 0.05), (0.29, 0.0), (0.36, 0.44), (0.325, 0.44), (0.27, 0.36), (0.0, 0.36)], 16, OAK); for (y, r) in [(0.1f32, 0.31f32), (0.33, 0.348)] { k.lathe(vec3(0.35, y, -1.2), &[(r - 0.02, 0.0), (r + 0.012, 0.0), (r + 0.018, 0.05), (r - 0.02, 0.05)], 16, HOOP) } k.c(vec3(0.35, 0.35, -1.2), 0.3, 0.3, 0.02, 14, 0.0, s(Mat::Flat, 0xB4602A));
    k.b(vec3(-0.62, 0.24, -1.22), vec3(0.66, 0.4, 0.5), 0.0, TIMBER_D.k(0.7)); for y in [0.1f32, 0.25, 0.4] { for e in [-1.0f32, 1.0] { k.b(vec3(-0.62, y, -1.22 + e * 0.27), vec3(0.76, 0.12, 0.025), 0.005, TIMBER.k(0.9 + 0.1 * e)); k.b(vec3(-0.62 + e * 0.37, y, -1.22), vec3(0.025, 0.12, 0.56), 0.005, TIMBER) } } let n = if k.hi() { 26 } else if k.lod == 1 { 12 } else { 0 }; for i in 0..n { let (x, z) = (j(i, 61) * 0.3, j(i, 62) * 0.22); let c = if i % 5 == 4 { s(Mat::Flat, 0xD8A83C) } else { s(Mat::Flat, 0xC23A2C).k(0.85 + 0.3 * h(i, 63)) }; let p = if i < 18 { vec3(-0.62 + x, 0.49 + 0.09 * (1.0 - x.abs() / 0.3), -1.22 + z) } else { vec3(-0.6 + x * 3.0, 0.045, -1.62 + z * 1.2) }; k.ball(p, 0.055, 7, c) } if k.lod == 2 { k.b(vec3(-0.62, 0.48, -1.22), vec3(0.6, 0.12, 0.46), 0.0, s(Mat::Flat, 0xC23A2C)) }
    k.sb(vec3(0.0, 0.88, 0.0), vec3(2.4, 2.0, 1.55)); k.sb(vec3(0.0, 2.55, 0.0), vec3(2.75, 0.4, 0.36)); for x in [-1.05f32, 1.05] { k.sb(vec3(x, 1.4, 0.0), vec3(0.3, 2.75, 0.32)) } k.sb(vec3(-0.1, 0.22, -1.2), vec3(1.6, 0.5, 0.62));
}
/// Four-wheeled hay trailer, 5 m, that lost its front left wheel here and its load with it.
fn lame_trailer(k: &mut K) {
    let q = Quat::from_rotation_z(-0.085) * Quat::from_rotation_x(-0.10); k.at(t(0.0, 0.0, 0.0) * Mat4::from_quat(q), |k| {
        k.b(vec3(0.0, 0.92, 0.0), vec3(4.8, 0.1, 2.1), 0.015, OAK); for z in [-0.6f32, 0.6] { k.b(vec3(0.0, 0.79, z), vec3(4.7, 0.18, 0.13), 0.015, OAK_D) } for i in 0..5 { k.b(vec3(-2.0 + i as f32, 0.99, 0.0), vec3(0.05, 0.05, 2.1), 0.0, HOOP) } for x in [-2.37f32, 2.37] { for i in 0..5 { k.b(vec3(x, 1.55, -0.95 + i as f32 * 0.475), vec3(0.06, 1.2, 0.07), 0.01, CORAL.mat(Mat::WoodPainted)) } for y in [1.35f32, 1.75, 2.13] { k.b(vec3(x, y, 0.0), vec3(0.05, 0.11, 2.05), 0.01, CORAL.mat(Mat::WoodPainted)) } }
        for x in [-1.6f32, 1.6] { k.rod(vec3(x, 0.52, -1.12), vec3(x, 0.52, 1.12), 0.05, 8, HOOP); k.b(vec3(x, 0.66, 0.0), vec3(0.16, 0.22, 1.5), 0.02, OAK_D) }
        for (i, (x, y, z)) in [(-1.75f32, 1.2f32, -0.35f32), (-0.6, 1.2, -0.35), (0.55, 1.2, -0.3), (-1.75, 1.2, 0.3), (-0.6, 1.2, 0.32), (0.55, 1.2, 0.35), (1.65, 1.2, 0.4), (-1.5, 1.66, 0.0), (-0.35, 1.66, 0.15), (-1.0, 2.12, 0.05)].into_iter().enumerate() { bale(k, vec3(x, y, z), Quat::from_rotation_y(0.08 * j(i as i32, 64)), i as i32) } });
    for (x, z, y) in [(-1.6f32, -1.2f32, 0.58f32), (-1.6, 1.2, 0.5), (1.6, 1.2, 0.46)] { spoked(k, vec3(x, y, z), 0.52, 0.13, ry(PI * 0.5)) }
    // the lost wheel, the block someone put under the axle, and what slid down
    spoked(k, vec3(2.75, 0.44, -1.6), 0.52, 0.13, ry(0.5) * rx(0.0) * rz(0.0)); k.at(t(1.6, 0.0, -0.95), |k| { k.c(vec3(0.0, -0.05, 0.0), 0.2, 0.19, 0.3, 9, 0.02, s(Mat::Bark, 0x8C6A4A)) });
    for (i, (x, y, z, a, b)) in [(0.9f32, 0.21f32, -1.62f32, 0.2f32, 0.0f32), (-0.35, 0.21, -1.68, -0.1, 0.0), (0.35, 0.66, -1.6, 0.12, 0.05), (-1.5, 0.21, -1.95, 0.5, 0.0), (0.7, 0.72, -1.15, 0.9, 0.5), (0.2, 1.09, -1.45, -0.2, 0.12)].into_iter().enumerate() { bale(k, vec3(x, y, z), Quat::from_rotation_y(a) * Quat::from_rotation_x(b), i as i32 + 20) }
    k.beam(vec3(2.5, 0.72, 0.35), vec3(3.55, 0.05, 0.2), 0.09, 0.1, 0.01, OAK_D); k.beam(vec3(2.5, 0.72, -0.35), vec3(3.55, 0.05, 0.1), 0.09, 0.1, 0.01, OAK_D);
    if k.lod < 2 { for i in 0..46 { let p = vec3(j(i, 65) * 2.6, 0.03, -1.7 + j(i, 66) * 0.9); k.br(p, vec3(0.26 + 0.2 * h(i, 68), 0.018, 0.022), 0.0, Quat::from_rotation_y(h(i, 67) * PI), STRAW.k(0.9)) } }
    k.sbr(vec3(0.0, 0.92, 0.0), vec3(4.8, 0.36, 2.1), q); k.sb(vec3(-0.55, 1.52, -0.12), vec3(3.3, 1.3, 1.5)); k.sb(vec3(1.66, 1.07, 0.4), vec3(1.1, 0.48, 0.56)); /* upright: a leaning box would overhang whoever stands on the fallen bales; the empty end of the deck stays free to stand on */ for x in [-2.37f32, 2.37] { k.sbr(q * vec3(x, 1.55, 0.0), vec3(0.1, 1.3, 2.05), q) } k.sb(vec3(0.27, 0.42, -1.62), vec3(2.3, 0.9, 0.62)); k.sb(vec3(0.3, 0.9, -1.14), vec3(1.2, 0.86, 1.17)); k.sb(vec3(-1.5, 0.2, -1.95), vec3(1.15, 0.46, 0.75)); for (x, z) in [(-1.6f32, 1.2f32), (1.6, 1.2), (-1.6, -1.2)] { k.sb(vec3(x, 0.5, z), vec3(1.0, 1.0, 0.16)) }
}

/// Two weeks of raked leaves against the front of the inn, 12 m wide, 4.9 m high, 11.5 m deep: one jumps in from the roof and stands inside unseen. No collider at all.
/// The wall is the plane z = 2.45; the crest leans on it, so that a mere step off the roof edge ends in the thick of it; it reaches so far out, and its corners are so full, because a sprinter comes down up to 11 m from the wall; one metre more would leave less than 4 m of the road.
fn leaf_heap(k: &mut K) {
    const R: f32 = 6.0; const OUT: f32 = 10.0; const WALL: f32 = 2.45;
    let top = |x: f32, z: f32| { let e = (1.0 - (x / R).abs().powi(3) - ((z - 1.0).min(0.0) / OUT).abs().powi(3)).max(0.0); 5.2 * e.powf(0.62) * (0.84 + 0.32 * fbm2(vec2(x * 0.33 + 7.0, z * 0.33), 3, 5)) - 0.3 };
    let half = |x: f32| 1.0 - (1.0 - (x / R).abs().powi(3)).max(0.0).cbrt() * OUT; let g = match k.lod { 0 => 26, 1 => 13, _ => 7 };
    let m = grid(&lin(-1.0, 1.0, g), &lin(0.0, 1.0, g), 180.0, |u, v| { let x = R * (u * PI * 0.5).sin(); let z = lerp(WALL, half(x), v); vec3(x, top(x, z) - 0.06, z) }); k.put(m, s(Mat::LeafLitter, 0xE89C6C));
    let (n, big) = fewer(k, 2250); let mut m = MeshData::new(); for i in 0..n { let id = i + 9000; let x = R * j(id, 121) * 0.99; let z = lerp(WALL - 0.1, half(x), h(id, 122)); let p = vec3(x, top(x, z), z); let e = 0.12; let nn = (vec3(x, top(x, z + e), z + e) - p).cross(vec3(x + e, top(x + e, z), z) - p).normalize_or(Vec3::Y);
        leaf(&mut m, p + nn * 0.05, nn + vec3(j(id, 3), j(id, 4) * 0.4, j(id, 5)) * [0.45, 0.3, 0.12][k.lod.min(2) as usize], h(id, 6) * TAU, (0.5 + 0.34 * h(id, 7)) * big, tone(&COPPER, id), 8, 0.55 + 0.45 * saturate(p.y / 3.0)) }
    // blown a little further on the grass, thinning out
    let (n, big) = fewer(k, 120); for i in 0..n { let id = i + 12000; let a = PI + h(id, 123) * PI; let r = R * (0.98 + 0.2 * h(id, 124).powi(2)) / (a.cos().abs().powi(3) + a.sin().abs().powi(3)).cbrt(); leaf(&mut m, vec3(a.cos() * r, 0.03 + 0.03 * h(id, 125), 1.0 + a.sin() * r * OUT / R), vec3(j(id, 3) * 0.2, 1.0, j(id, 5) * 0.2), h(id, 6) * TAU, (0.4 + 0.2 * h(id, 7)) * big, tone(&COPPER, id), 4, 0.85) } k.raw(m);
    // nobody has seen who sweeps: only the broom stands on top
    k.at(t(0.9, top(0.9, 0.4) - 0.7, 0.4) * rz(-0.2) * rx(0.12), |k| { k.rod(Vec3::ZERO, vec3(0.0, 1.55, 0.0), 0.02, 6, TIMBER); k.c(vec3(0.0, 1.42, 0.0), 0.05, 0.05, 0.12, 8, 0.0, CORAL.mat(Mat::Fabric)); let n = if k.hi() { 26 } else if k.lod == 1 { 9 } else { 4 }; for i in 0..n { let a = i as f32 * 2.4; let q = 0.17 * (i as f32 / n as f32).sqrt(); k.cone(vec3(a.cos() * 0.03, 1.5, a.sin() * 0.03), vec3(a.cos() * q, 2.05 + 0.08 * h(i, 126), a.sin() * q), 0.016, 0.005, 4, STRAW) } });
}

// ---------- Glasswort: the long glasshouse ----------
/// Slope of the long roof, middle of a pane above the ground and its length: `r_grove.rs` hangs the panes with the same numbers.
const PITCH: f32 = 0.3588;
/// Vines trained on the garden wall of the long house: where each one stands, between the pilasters and clear of the roof's ties.
const VINES: [f32; 4] = [-3.95, -1.72, 1.72, 3.95];
fn vine_stem(v: i32) -> [Vec3; 5] { let x = VINES[v.rem_euclid(4) as usize]; [0.0f32, 1.0, 1.75, 2.55, 3.3].map(|y| vec3(x + 0.07 * (y * 2.3 + v as f32).sin(), y, 1.90 - 0.02 * h(v, 150))) }
/// Arm `a` of vine `v`, three to each side, one above the other: from the stem outwards, a little up at the end.
fn vine_arm(v: i32, a: i32) -> [Vec3; 4] { let (id, e, y) = (v * 6 + a, if a % 2 == 0 { 1.0f32 } else { -1.0 }, 1.6 + (a / 2) as f32 * 0.62 + 0.12 * j(v * 6 + a, 151)); let l = 0.92 + 0.14 * j(id, 152); let x = VINES[v.rem_euclid(4) as usize] + 0.07 * (y * 2.3 + v as f32).sin(); [0.0f32, 0.34, 0.68, 1.0].map(|u| vec3(x + e * l * u, y + 0.16 * u + 0.05 * (u * 7.0 + id as f32).sin() * u.min(0.5) * 2.0, 1.905)) }
/// 11 m of a lean-to glasshouse against an old garden wall (the wall stands at +Z), ten bays of 1.1 m, a way in through the front. Its roof is open: every pane is a `roof_pane`.
fn long_house(k: &mut K) {
    k.b(vec3(0.0, 1.85, 2.15), vec3(11.0, 4.3, 0.34), 0.02, BRICK); for i in 0..10 { k.b(vec3(-4.95 + i as f32 * 1.1, 4.05, 2.15), vec3(1.085, 0.12, 0.5), 0.02, COPE) } for x in [-5.3f32, 0.0] { k.b(vec3(x, 1.85, 1.93), vec3(0.4, 4.3, 0.16), 0.02, BRICK) }
    let door = |x: f32| x > -1.15 && x < 1.05; for i in 0..10 { let x = -4.95 + i as f32 * 1.1; if door(x) { continue } k.b(vec3(x, 0.2, -2.0), vec3(1.1, 1.1, 0.24), 0.0, BRICK); k.b(vec3(x, 0.78, -2.0), vec3(1.1, 0.07, 0.34), 0.012, COPE); k.b(vec3(x, 1.5, -2.0), vec3(1.04, 1.38, 0.012), 0.0, PANE); if k.lod < 2 { k.b(vec3(x, 1.5, -2.0), vec3(1.06, 0.04, 0.04), 0.006, FRAME) } }
    for i in 0..=10 { let x = -5.5 + i as f32 * 1.1; if i != 5 { k.b(vec3(x, 1.46, -2.0), vec3(0.07, 1.46, 0.09), 0.01, FRAME) } k.beam(vec3(x, 2.2, -2.08), vec3(x, 3.72, 1.99), 0.055, 0.1, 0.01, FRAME); if i % 2 == 0 && i > 0 && i < 10 { k.rod(vec3(x, 2.05, 1.97), vec3(x, 2.93, 0.05), 0.022, 6, HOOP) } }
    k.b(vec3(0.0, 2.2, -2.02), vec3(11.0, 0.12, 0.13), 0.012, FRAME); k.b(vec3(0.0, 2.93, 0.0), vec3(11.0, 0.07, 0.07), 0.01, FRAME); k.b(vec3(0.0, 3.68, 1.95), vec3(11.0, 0.12, 0.1), 0.01, FRAME); k.b(vec3(0.0, 2.12, -2.14), vec3(11.0, 0.09, 0.12), 0.02, HOOP);
    // staging along the wall with pots, a grape rod trained on wires, the floor a path of slabs
    for y in [0.42f32, 0.86] { for z in [1.32f32, 1.52, 1.72] { k.b(vec3(0.0, y, z), vec3(10.6, 0.045, 0.17), 0.008, OAK) } } for i in 0..6 { let x = -5.1 + i as f32 * 2.04; for z in [1.28f32, 1.76] { k.b(vec3(x, 0.42, z), vec3(0.07, 0.86, 0.07), 0.008, OAK_D) } }
    for i in 0..8 { k.b(vec3(-4.8 + i as f32 * 1.37, 0.0, -0.3), vec3(1.3, 0.07, 1.46 + 0.08 * h(i, 131)), 0.015, COPE.k(0.8 + 0.2 * h(i, 132))) } let n = if k.lod < 2 { 22 } else { 0 }; for i in 0..n { let x = -4.9 + i as f32 * 0.46; if h(i, 133) < 0.22 { continue } let r = 0.09 + 0.05 * h(i, 134); let y = if i % 3 == 0 { 0.445 } else { 0.885 }; k.lathe(vec3(x, y, 1.52 + 0.1 * j(i, 135)), &[(r * 0.7, 0.0), (r, r * 1.5), (r * 1.15, r * 1.5), (r * 1.15, r * 1.9), (0.0, r * 1.8)], 9, s(Mat::Plaster, 0xC97D5B)) }
    let mut m = MeshData::new(); let (n, big) = fewer(k, 60); for i in 0..n { let pot = i % 22; if h(pot, 133) < 0.22 { continue } let y = if pot % 3 == 0 { 0.66 } else { 1.13 }; leaf(&mut m, vec3(-4.9 + pot as f32 * 0.46 + j(i, 136) * 0.12, y + 0.2 * h(i, 137), 1.5 + 0.14 * j(i, 138)), vec3(j(i, 139), 0.8, -0.8), h(i, 140) * TAU, (0.24 + 0.14 * h(i, 141)) * big, tone(&GREEN, i + 1500), 8, 0.9) }
    for v in 0..VINES.len() as i32 { k.tube(&vine_stem(v), &[0.055, 0.046, 0.04, 0.03, 0.02], if k.lod == 0 { 7 } else { 4 }, STEM_D); for a in 0..6 { let p = vine_arm(v, a); if k.lod < 2 { let q = if k.hi() { bend(&p, 0.5, 3) } else { p.to_vec() }; let rr: Vec<f32> = (0..q.len()).map(|i| lerp(0.027, 0.006, i as f32 / (q.len() - 1).max(1) as f32)).collect(); k.tube(&q, &rr, if k.hi() { 5 } else { 3 }, STEM) } } }
    let (n, big) = fewer(k, 144); for i in 0..n { let (v, a) = (i % 4, i / 4 % 6); let p = vine_arm(v, a); let u = 0.12 + 0.88 * h(i, 142); let q = (u * 3.0).min(2.99); let w = q as usize; let c = p[w].lerp(p[w + 1], q.fract()); leaf(&mut m, c + vec3(0.0, 0.13 * j(i, 143), -0.035 - 0.03 * h(i, 147)), vec3(j(i, 144) * 0.5, 0.35, -1.0), h(i, 145) * TAU, (0.30 + 0.16 * h(i, 146)) * (1.15 - 0.35 * u) * big, tone(&GREEN, i + 1600), 8, 0.8) } k.raw(m);
    k.sb(vec3(0.0, 0.0, -0.3), vec3(11.0, 0.07, 1.54)); /* the path: World keeps the grass off every solid floor */ k.sb(vec3(0.0, 1.85, 2.15), vec3(11.0, 4.4, 0.4)); for e in [-1.0f32, 1.0] { let (a, b) = if e < 0.0 { (-5.5, -1.1) } else { (1.1, 5.5) }; k.sb(vec3((a + b) * 0.5, 0.2, -2.0), vec3(b - a, 1.2, 0.28)); k.sb(vec3((a + b) * 0.5, 1.5, -2.0), vec3(b - a, 1.4, 0.08)) } k.sb(vec3(0.0, 0.44, 1.52), vec3(10.6, 0.9, 0.6)); k.sb(vec3(0.0, 2.2, -2.03), vec3(11.0, 0.16, 0.2));
}
/// One pane of the long roof, 1.06 x 4.2 m, hung at its middle; rises towards +Z. It breaks by itself and Living World lets the next one follow.
fn roof_pane(k: &mut K) {
    let q = Quat::from_rotation_x(-PITCH); k.br(Vec3::ZERO, vec3(1.045, 0.016, 4.2), 0.0, q, PANE); for e in [-1.0f32, 1.0] { k.br(q * vec3(e * 0.51, 0.012, 0.0), vec3(0.03, 0.03, 4.2), 0.0, q, FRAME); k.br(q * vec3(0.0, 0.012, e * 2.08), vec3(1.045, 0.03, 0.035), 0.0, q, FRAME) }
    k.sbr(Vec3::ZERO, vec3(1.06, 0.06, 4.2), q);
}

// ---------- between the two ----------
/// Dry-stone field wall, 5 m along X, 1.27 m high: low enough to jump, high enough to stand behind. Copper leaves have blown against it.
fn field_wall(k: &mut K) { stones(k); drift(k, vec3(-0.9, 0.0, -0.45), 3.1, 1.0, 0.34, 8, 46); drift(k, vec3(1.5, 0.0, 0.4), 1.8, 0.9, 0.24, 9, 22) }
/// The wall where no copper tree stands: green weeds at its foot.
fn field_wall_green(k: &mut K) { stones(k); let (n, big) = fewer(k, 90); let mut m = MeshData::new(); for i in 0..n { let e = if i % 3 == 0 { 1.0f32 } else { -1.0 }; let x = 2.3 * j(i / 6, 171) + 0.3 * j(i, 172); leaf(&mut m, vec3(x, 0.06 + 0.2 * h(i, 173), e * (0.36 + 0.12 * h(i, 174))), vec3(j(i, 175) * 0.6, 0.7, e), h(i, 176) * TAU, (0.24 + 0.16 * h(i, 177)) * big, tone(&GREEN, i + 1700), 6, 0.7 + 0.2 * h(i, 178)) } k.raw(m) }
fn stones(k: &mut K) {
    k.jit = 0.12; k.b(vec3(0.0, 0.3, 0.0), vec3(4.98, 1.45, 0.32), 0.0, FIELD_CORE); if k.lod == 2 { k.b(vec3(0.0, 0.35, 0.0), vec3(5.0, 1.5, 0.5), 0.0, field_stone(4)); k.b(vec3(0.0, 1.17, 0.0), vec3(5.0, 0.2, 0.42), 0.0, field_stone(2)) } else {
        let mut y = -0.3f32; for r in 0..5 { let hh = [0.42f32, 0.32, 0.27, 0.23, 0.2][r as usize]; let n = [6, 8, 8, 9, 10][r as usize]; let mut cut: Vec<f32> = (0..=n).map(|i| -2.5 + 5.0 * (i as f32 + if i == 0 || i == n { 0.0 } else { 0.3 * j(i + r * 20, 1) + (r % 2) as f32 * 0.35 - 0.17 }) / n as f32).collect(); cut.dedup_by(|a, b| (*a - *b).abs() < 0.05);
            for (i, w) in cut.windows(2).enumerate() { let id = r * 20 + i as i32; let d = 0.62 - 0.045 * r as f32 + 0.05 * j(id, 2); let e = 0.02 * j(id, 3); k.br(vec3((w[0] + w[1]) * 0.5, y + hh * 0.5, e), vec3(w[1] - w[0] - 0.018, hh - 0.018, d), 0.035, Quat::from_rotation_z(0.03 * j(id, 4)), field_stone(id + 40).k(0.88 + 0.2 * h(id, 5))) } y += hh }
        let n = if k.hi() { 17 } else { 11 }; for i in 0..n { let w = 5.0 / n as f32; let q = h(i, 6); if q > 0.94 { continue } k.br(vec3(-2.5 + w * (i as f32 + 0.5), 1.19 + 0.02 * q, 0.02 * j(i, 7)), vec3(w - 0.03, 0.17 + 0.05 * q, 0.40 + 0.06 * h(i, 8)), 0.03, Quat::from_rotation_z(0.18 * j(i, 9)), field_stone(i + 200).k(0.96 + 0.14 * h(i, 10))) } }
    k.sb(vec3(0.0, 0.45, 0.0), vec3(5.0, 1.64, 0.5));
}
/// Cold frames against a brick wall, 4.7 m along X: four beds, one lid up, one off, one with the crop coming out by itself.
fn cold_frames(k: &mut K) {
    k.b(vec3(0.0, 0.5, 0.42), vec3(4.7, 1.5, 0.3), 0.02, BRICK); for i in 0..5 { k.b(vec3(-1.88 + i as f32 * 0.94, 1.29, 0.42), vec3(0.92, 0.09, 0.42), 0.02, COPE) } for i in 0..5 { let x = -2.28 + i as f32 * 1.14; k.ex(&[vec2(-0.8, -0.2), vec2(0.27, -0.2), vec2(0.27, 0.72), vec2(-0.8, 0.42)], 0.12, 0.01, t(x, 0.0, 0.0) * ry(-PI * 0.5), BRICK) } k.b(vec3(0.0, 0.1, -0.8), vec3(4.7, 0.62, 0.13), 0.02, BRICK); k.b(vec3(0.0, 0.18, -0.26), vec3(4.5, 0.2, 1.0), 0.0, EARTH);
    let lid = |k: &mut K, x: f32, a: f32, glass: bool| k.at(t(x, 0.76, 0.27) * rx(a), |k| { for e in [-0.53f32, 0.53] { k.b(vec3(e, 0.0, -0.56), vec3(0.07, 0.05, 1.14), 0.008, FRAME) } for z in [-1.1f32, -0.56, -0.03] { k.b(vec3(0.0, 0.0, z), vec3(1.06, 0.05, 0.07), 0.008, FRAME) } if glass { k.b(vec3(0.0, 0.01, -0.56), vec3(1.0, 0.012, 1.04), 0.0, PANE) } });
    lid(k, -1.71, -0.28, true); lid(k, -0.57, 0.95, true); k.rod(vec3(-0.15, 0.42, -0.7), vec3(-0.12, 1.42, -0.42), 0.018, 6, TIMBER); lid(k, 0.57, 0.45, true); k.at(t(1.9, 0.03, -1.72) * rx(-0.45) * ry(PI), |k| { for e in [-0.53f32, 0.53] { k.b(vec3(e, 0.0, -0.56), vec3(0.07, 0.05, 1.14), 0.008, FRAME) } for z in [-1.1f32, -0.56, -0.03] { k.b(vec3(0.0, 0.0, z), vec3(1.06, 0.05, 0.07), 0.008, FRAME) } });
    let mut m = MeshData::new(); let (n, big) = fewer(k, 96); for i in 0..n { let bed = i % 4; let x = -1.71 + bed as f32 * 1.14 + j(i, 11) * 0.45; let up = [0.0f32, 0.2, 0.38, 0.22][bed as usize]; leaf(&mut m, vec3(x, 0.36 + up * h(i, 12), -0.3 + j(i, 13) * 0.42), vec3(j(i, 14) * 0.6, 1.0, -0.4), h(i, 15) * TAU, (0.3 + 0.16 * h(i, 16)) * big, tone(&GREEN, i + 700), 14, 0.8) }
    let (n, big) = fewer(k, 26); for i in 0..n { let u = h(i, 17); leaf(&mut m, vec3(0.6 + j(i, 18) * 0.4, 0.62 - 0.45 * u, -0.85 - 0.5 * u), vec3(j(i, 19) * 0.5, 0.8, -0.8), h(i, 20) * TAU, 0.42 * big, tone(&GREEN, i + 800), 20, 0.85) } k.raw(m); gourd(k, vec3(0.75, 0.0, -1.3), 0.24, 0.36, 8.0, GOURD); gourd(k, vec3(1.7, 0.27, -0.3), 0.16, 0.25, 7.0, GOURD_G);
    if k.lod < 2 { for (i, x) in [-1.9f32, -1.55, -1.3, 0.2].into_iter().enumerate() { let r = 0.09 + 0.03 * h(i as i32, 68); k.lathe(vec3(x, 1.335, 0.42), &[(r * 0.7, 0.0), (r, r * 1.5), (r * 1.15, r * 1.5), (r * 1.15, r * 1.9), (0.0, r * 1.8)], 9, s(Mat::Plaster, 0xC97D5B)) } }
    k.sb(vec3(0.0, 0.52, 0.42), vec3(4.7, 1.64, 0.36)); k.sb(vec3(0.0, 0.235, -0.3), vec3(4.7, 1.06, 1.12)); /* as high as the back edge: between 0.5 and 0.6 m a walker neither steps up nor stops */
}
