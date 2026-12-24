//! Props that only region `north` uses (Emberside, the reservoir with drowned Underquill, Sluicegate, the abbey, the cape). Registered as `north/<name>`. This file belongs to the region's designer.
//! Same kit as the clutter: `fn name(k: &mut K)`, then one line in PROPS, e.g. `p("name", name, 1.2)`. Contract: origin at ground centre, metres, front = -Z.
//! `no_1`..`no_8` are shared with region `quill`: the same house number hangs on both twins of a plot.
use crate::clutter::{p, px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

// The region's own three colours: charcoal, kiln orange, birch white.
const FIRED: S = s(Mat::Brick, 0xFFC7A0);
const FIRED_D: S = s(Mat::Brick, 0xD99A7C);
const SOOT: S = s(Mat::Brick, 0x8A7672);
const WET: S = s(Mat::Brick, 0xC2A390);
const LIME: S = s(Mat::BrickPainted, 0xF1EADB);
const BIRCH: S = s(Mat::StoneBlock, 0xF4EEE2);
const CHAR: S = s(Mat::MetalPainted, 0x34343E);
const ORANGE: S = s(Mat::MetalPainted, 0xE0702E);
const WHITE_E: S = s(Mat::MetalPainted, 0xF1EADB);
const PLANK: S = s(Mat::WoodRough, 0xB79C7C);
const PLANK_D: S = s(Mat::WoodRough, 0x7F6650);
const CLAY: S = s(Mat::Plaster, 0xB98D6B);
const FIRE_O: S = s(Mat::Emissive, 0xF26A1E).glow(90);
const FIRE_Y: S = s(Mat::Emissive, 0xFFA832).glow(110);
const EMBER: S = s(Mat::Emissive, 0xE8602A).glow(90);
fn h2(i: i32, j: i32) -> f32 { hash2(i, j, 977) }

// ---------------------------------------------------------------------------------------------------------------- the Stay-Lit
/// Outer radius of the tower at height y: a kiln bottle with a slow belly, long shoulder and lipped neck.
fn rt(y: f32) -> f32 { const T: &[(f32, f32)] = &[(0.0, 7.5), (4.0, 7.9), (8.0, 8.0), (11.5, 7.8), (14.5, 7.25), (17.6, 6.3), (20.5, 5.1), (23.5, 3.95), (26.5, 3.2), (30.0, 2.8), (33.0, 2.65), (36.6, 2.65)]; let mut k = 0; while k + 2 < T.len() && y > T[k + 1].0 { k += 1 }
    // Catmull-Rom through the table, so no ring shows as a crease
    let g = |i: i32| T[i.clamp(0, T.len() as i32 - 1) as usize].1; let u = ((y - T[k].0) / (T[k + 1].0 - T[k].0)).clamp(0.0, 1.0); let (a, b, c, d) = (g(k as i32 - 1), g(k as i32), g(k as i32 + 1), g(k as i32 + 2)); b + 0.5 * u * (c - a + u * (2.0 * a - 5.0 * b + 4.0 * c - d + u * (3.0 * (b - c) + d - a))) }
const WALL: f32 = 0.55;
/// Opening in the wall: angle of its middle in degrees (0 = +X, 90 = +Z, steps of 15), width in 24ths of the turn, sill and head.
struct Hole { a: f32, n: i32, y0: f32, y1: f32 }
impl Hole { fn seg0(&self) -> i32 { (self.a / 15.0 - (self.n - 1) as f32 * 0.5).round() as i32 } fn has(&self, s24: i32, y: f32) -> bool { (s24 - self.seg0()).rem_euclid(24) < self.n && y > self.y0 && y < self.y1 } }
/// One face of the round wall between y0 and y1 with the openings left out.
fn skin(n: u32, y0: f32, y1: f32, step: f32, r: impl Fn(f32) -> f32, holes: &[Hole], inner: bool) -> MeshData {
    let mut ys: Vec<f32> = vec![y0, y1]; for h in holes { for y in [h.y0, h.y1] { if y > y0 + 0.02 && y < y1 - 0.02 { ys.push(y) } } } let edges = ys.clone(); for y in lin(y0, y1, ((y1 - y0) / step).ceil().max(1.0) as usize) { if edges.iter().all(|e| (e - y).abs() > step * 0.35) { ys.push(y) } } ys.sort_by(f32::total_cmp); ys.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    let mut m = MeshData::new(); let w = n + 1; for y in &ys { let sl = (r(y - 0.05) - r(y + 0.05)) / 0.1; for i in 0..=n { let a = i as f32 / n as f32 * TAU - PI / 24.0; let d = vec3(a.cos(), 0.0, a.sin()); let nn = (d + Vec3::Y * sl).normalize(); m.verts.push(Vertex::new(d * r(*y) + Vec3::Y * *y, if inner { -nn } else { nn }, vec2(a * 6.0, -*y))) } }
    for j in 0..ys.len() as u32 - 1 { let my = (ys[j as usize] + ys[j as usize + 1]) * 0.5; for i in 0..n { let s24 = (i * 24 / n) as i32; if holes.iter().any(|h| h.has(s24, my)) { continue } let a = j * w + i; if inner { m.idx.extend([a, a + 1, a + w, a + 1, a + w + 1, a + w]) } else { m.idx.extend([a, a + w, a + 1, a + 1, a + w, a + w + 1]) } } } m }
/// Flat ring sector, `a0`..`a1` in degrees, top at y, thickness th.
fn sector(k: &mut K, r0: f32, r1: f32, a0: f32, a1: f32, y: f32, th: f32, p: S) { let n = ((a1 - a0) / if k.hi() && a1 - a0 < 20.0 { 7.5 } else { 15.0 }).ceil().max(1.0) as usize; let an = lin(a0.to_radians(), a1.to_radians(), n); let mut m = MeshData::new();
    let mut quad = |q: [Vec3; 4], nn: Vec3| { let o = m.verts.len() as u32; for v in q { let uv = if nn.y.abs() > 0.5 { vec2(v.x, v.z) } else { vec2(v.x + v.z, -v.y) }; m.verts.push(Vertex::new(v, nn, uv)) } if (q[1] - q[0]).cross(q[2] - q[0]).dot(nn) > 0.0 { m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } else { m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } };
    let at = |r: f32, a: f32, y: f32| vec3(a.cos() * r, y, a.sin() * r);
    for w in an.windows(2) { let mid = (w[0] + w[1]) * 0.5; let d = vec3(mid.cos(), 0.0, mid.sin()); quad([at(r0, w[0], y), at(r1, w[0], y), at(r1, w[1], y), at(r0, w[1], y)], Vec3::Y); quad([at(r0, w[0], y - th), at(r1, w[0], y - th), at(r1, w[1], y - th), at(r0, w[1], y - th)], -Vec3::Y); quad([at(r1, w[0], y - th), at(r1, w[1], y - th), at(r1, w[1], y), at(r1, w[0], y)], d); if r0 > 0.05 { quad([at(r0, w[0], y - th), at(r0, w[1], y - th), at(r0, w[1], y), at(r0, w[0], y)], -d) } }
    if a1 - a0 < 359.0 { for (a, sg) in [(an[0], -1.0f32), (an[n], 1.0)] { let t = vec3(-a.sin(), 0.0, a.cos()) * sg; quad([at(r0, a, y - th), at(r1, a, y - th), at(r1, a, y), at(r0, a, y)], t) } }
    k.put(m, p) }
/// Soot or rain run on the round wall: hangs from y down by len, w wide at the top, ragged to a point.
fn streak(k: &mut K, a_deg: f32, y: f32, len: f32, w: f32, p: S) { let n = 4; let mut m = MeshData::new(); for i in 0..=n { let u = i as f32 / n as f32; let yy = y - len * u; let r = rt(yy) + 0.03; let hw = w * 0.5 * (1.0 - u * u) / r; let mid = a_deg.to_radians() + 0.03 * (u * 7.0 + a_deg).sin() / r; for sg in [-1.0f32, 1.0] { let a = mid + sg * hw; m.verts.push(Vertex::new(vec3(a.cos() * r, yy, a.sin() * r), vec3(a.cos(), 0.0, a.sin()), vec2(sg * w * 0.5, -yy))) } } for i in 0..n as u32 { let o = i * 2; m.idx.extend([o, o + 1, o + 3, o, o + 3, o + 2]) } let q = m.idx.chunks(3).next().map(|c| { let v = |i: usize| m.verts[c[i] as usize].p(); (v(1) - v(0)).cross(v(2) - v(0)).dot(vec3(a_deg.to_radians().cos(), 0.0, a_deg.to_radians().sin())) }); if q.is_some_and(|d| d < 0.0) { for c in m.idx.chunks_mut(3) { c.swap(1, 2) } } k.put(m, p) }
/// Colliders for a ring sector.
fn sector_box(k: &mut K, r0: f32, r1: f32, a0: f32, a1: f32, y: f32, th: f32) { let n = ((a1 - a0) / 20.0).ceil().max(1.0); for i in 0..n as i32 { let st = (a1 - a0) / n; let a = (a0 + (i as f32 + 0.5) * st).to_radians(); let w = 2.0 * r1 * (st * 0.5).to_radians().tan(); let c = (r0 + r1) * 0.5; k.sbr(vec3(a.cos() * c, y - th * 0.5, a.sin() * c), vec3(r1 - r0, th, w), Quat::from_rotation_y(-a)) } }
/// Winding stair from r0 out to the leaning wall, so that nobody can wedge between: from a0 climbing to a1 (degrees).
fn winder(k: &mut K, r0: f32, a0: f32, a1: f32, y0: f32, y1: f32) { let n = ((y1 - y0) / 0.25).round() as i32; let out = |y: f32| rt(y) - WALL + 0.06; if k.lod < 2 { for i in 0..n { let u = (i as f32 + 0.5) / n as f32; let a = lerp(a0, a1, u).to_radians(); let y = lerp(y0, y1, (i + 1) as f32 / n as f32); let r1 = out(y); let c = (r0 + r1) * 0.5; let run = ((a1 - a0).to_radians() / n as f32).abs() * r1; block(k, vec3(a.cos() * c, y - 0.05, a.sin() * c), vec3(r1 - r0, 0.1, run + 0.05), Quat::from_rotation_y(-a), [true, false, true, true, true, true], PLANK.k(0.92 + 0.14 * h2(i, 3))) }
        let m = if k.hi() { 16 } else { 10 }; let path: Vec<Vec3> = (0..=m).map(|i| { let u = i as f32 / m as f32; let a = lerp(a0, a1, u).to_radians(); vec3(a.cos() * (r0 + 0.05), lerp(y0, y1, u) + 0.95, a.sin() * (r0 + 0.05)) }).collect(); k.tube(&path, &[0.035], 4, CHAR); let str_: Vec<Vec3> = path.iter().map(|p| *p - Vec3::Y * 1.12).collect(); k.tube(&str_, &[0.09], 4, PLANK_D);
        if k.hi() { for i in (0..n).step_by(9) { let u = (i as f32 + 0.5) / n as f32; let a = lerp(a0, a1, u).to_radians(); let q = vec3(a.cos() * (r0 + 0.05), lerp(y0, y1, u), a.sin() * (r0 + 0.05)); k.rod(q, q + Vec3::Y * 0.95, 0.018, 5, CHAR) } } }
    let b = ((a1 - a0).abs() / 15.0).ceil() as i32; for i in 0..b { let (u, v) = (i as f32 / b as f32, (i + 1) as f32 / b as f32); let ym = lerp(y0, y1, (u + v) * 0.5); let r1 = out(ym) - 0.04; let c = (r0 + r1) * 0.5; let f = |t: f32| { let a = lerp(a0, a1, t).to_radians(); vec3(a.cos() * c, lerp(y0, y1, t), a.sin() * c) }; let (p, q) = (f(u - 0.015), f(v + 0.015)); k.sramp(p, q, r1 - r0, 0.16) } }
/// A tongue of fire: leaning teardrop.
fn flame(k: &mut K, c: Vec3, r: f32, h: f32, lean: f32, p: S) { let q = [vec2(0.0, 0.0), vec2(0.62, 0.08), vec2(1.0, 0.26), vec2(0.9, 0.45), vec2(0.5, 0.7), vec2(0.18, 0.88), vec2(0.0, 1.0)]; let m = lathe(&q, if k.hi() { 5 } else { 4 }).scaled(vec3(r, h, r)).map(|v| { let t = v.pos[1] / h; v.pos[0] += lean * t * t; v.pos[2] += (t * 5.0 + c.x * 3.0).sin() * r * 0.22 * t }); k.put(m.at(c), p) }
fn frame(a_deg: f32, r: f32, y: f32) -> Mat4 { let a = a_deg.to_radians(); t(a.cos() * r, y, a.sin() * r) * ry(-a - PI * 0.5) } // local -Z looks outward
/// A square block with only the faces somebody can see: f = -X +X -Y +Y -Z +Z. Every vertex left out saves 40 rays of shading when the mesh is built.
fn block(k: &mut K, c: Vec3, sz: Vec3, q: Quat, f: [bool; 6], p: S) { let h = sz * 0.5; let mut m = MeshData::new(); for (i, on) in f.into_iter().enumerate() { if !on { continue } let sg = if i % 2 == 0 { -1.0f32 } else { 1.0 }; let (n, u, v) = match i / 2 { 0 => (Vec3::X * sg, Vec3::Z, Vec3::Y), 1 => (Vec3::Y * sg, Vec3::X, Vec3::Z), _ => (Vec3::Z * sg, Vec3::X, Vec3::Y) }; let o = m.verts.len() as u32;
        for (a, b) in [(-1.0f32, -1.0f32), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] { let l = n * h + u * h * a + v * h * b; m.verts.push(Vertex::new(c + q * l, q * n, vec2(l.dot(u), -l.dot(v)))) } if u.cross(v).dot(n) > 0.0 { m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } else { m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } } k.put(m, p) }
/// Openings of the tower, shared by shell and rooms.
fn holes() -> Vec<Hole> {
    let mut holes = vec![Hole { a: 180.0, n: 1, y0: 0.0, y1: 2.9 }, Hole { a: 180.0, n: 1, y0: 9.2, y1: 12.1 }, Hole { a: 0.0, n: 1, y0: 9.2, y1: 12.1 }, Hole { a: 90.0, n: 1, y0: 17.6, y1: 20.2 }];
    for a in [45.0, 90.0, 135.0, 225.0, 315.0] { holes.push(Hole { a, n: 1, y0: 13.0, y1: 14.7 }) } for a in [105.0, 285.0] { holes.push(Hole { a, n: 1, y0: 4.2, y1: 6.0 }) } for i in 0..8 { holes.push(Hole { a: i as f32 * 45.0 + 15.0, n: 1, y0: 28.4, y1: 33.2 }) }
    holes
}
/// Balustrade round a stair opening: along the floor's edge at `r` from `a0` to `a1` degrees, and across the ring out to `r1` at `a0`. Without it one can hang on the bare edge.
fn guard(k: &mut K, r: f32, a0: f32, a1: f32, r1: f32, y: f32) {
    let at = |a: f32, r: f32, h: f32| { let q = a.to_radians(); vec3(q.cos() * r, y + h, q.sin() * r) }; let n = ((a1 - a0) / 15.0).ceil() as i32; let st = (a1 - a0) / n as f32; let ri = r - 0.08;
    if k.lod < 2 { for h in [1.0f32, 0.52] { let mut path: Vec<Vec3> = vec![at(a0 - 1.0, r1, h)]; path.extend((0..=n).map(|i| at(a0 - 1.0 + i as f32 * (a1 - a0 + 1.0) / n as f32, ri, h))); k.tube(&path, &[if h > 0.9 { 0.035 } else { 0.02 }], 4, CHAR) } for i in 0..=n { k.b(at(a0 - 1.0 + i as f32 * (a1 - a0 + 1.0) / n as f32, ri, 0.5), vec3(0.06, 1.0, 0.06), 0.0, PLANK_D) } }
    for i in 0..n { let a = a0 + (i as f32 + 0.5) * st; k.sbr(at(a, ri, 0.5), vec3(0.08, 1.0, 2.0 * ri * (st * 0.5).to_radians().tan() + 0.06), Quat::from_rotation_y(-a.to_radians())) }
    k.sbr(at(a0 - 1.0, (ri + r1) * 0.5, 0.5), vec3(r1 - ri, 1.0, 0.08), Quat::from_rotation_y(-(a0 - 1.0).to_radians()));
}
/// The stoker's stair: from the gallery once and a quarter round the outside to the lip, where a grate lies over the fire. Whoever lands up there walks down.
fn stoker_stair(k: &mut K) {
    let (y0, y1) = (17.6f32, 40.0f32); let wall = |y: f32| (rt(y) + 0.02).max(3.1); let out = |y: f32| wall(y) + 1.25; // colliders of the neck are 3.1 m round
    let turn = |y: f32| 230.0f32.to_radians() + (0..40).map(|i| { let u = y0 + (y - y0) * (i as f32 + 0.5) / 40.0; (y - y0) / 40.0 / ((wall(u) + 0.62) * 0.7) }).sum::<f32>();
    let at = |r: f32, y: f32, up: f32| { let a = turn(y); vec3(a.cos() * r, y + up, a.sin() * r) };
    let m = match k.lod { 0 => 56, 1 => 32, _ => 18 }; let line = |r: f32, up: f32| -> Vec<Vec3> { (0..=m).map(|i| { let y = lerp(y0, y1, i as f32 / m as f32); at(out(y) - r, y, up) }).collect() };
    k.tube(&line(0.05, -0.1), &[0.08], 4, CHAR); k.tube(&line(0.05, 0.98), &[0.035], 4, CHAR); if k.lod < 2 { k.tube(&line(0.05, 0.5), &[0.02], 4, CHAR) }
    if k.lod < 2 { let n = 88; for i in 0..n { let y = lerp(y0, y1, (i + 1) as f32 / n as f32); let ym = y - 0.5 * (y1 - y0) / n as f32; let a = turn(ym); let r0 = if y > 34.0 { 2.95 } else { rt(y) - 0.02 }; let r1 = out(y) - 0.03; let c = (r0 + r1) * 0.5; let run = (turn(y) - turn(y - (y1 - y0) / n as f32)) * r1;
        block(k, vec3(a.cos() * c, y - 0.04, a.sin() * c), vec3(r1 - r0, 0.08, run + 0.04), Quat::from_rotation_y(-a), [false, true, true, true, true, true], PLANK.k(0.8 + 0.16 * h2(i, 81)));
        if i % 7 == 3 { let (p, q) = (vec3(a.cos() * r1, y - 0.1, a.sin() * r1), vec3(a.cos() * r1, y + 0.98, a.sin() * r1)); k.rod(p, q, 0.025, 4, CHAR); let w = (y - 1.0).max(y0); k.rod(vec3(a.cos() * (rt(w) - 0.05), w, a.sin() * (rt(w) - 0.05)), p, 0.045, 4, CHAR) } } }
    let b = 34; for i in 0..b { let (u, v) = (i as f32 / b as f32, (i + 1) as f32 / b as f32); let f = |t: f32| { let y = lerp(y0, y1, t); at(wall(y) + 0.6, y, 0.0) }; let (p, q) = (f(u - 0.002), f(v + 0.002)); k.sramp(p, q, 1.3, 0.16);
        let g = |t: f32| { let y = lerp(y0, y1, t); at(out(y) - 0.05, y, 0.5) }; let (p, q) = (g(u), g(v)); let z = (q - p).normalize(); let x = Vec3::Y.cross(z).normalize(); k.sbr((p + q) * 0.5, vec3(0.07, 1.0, p.distance(q) + 0.05), Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z))) }
    // landing at the lip, and the grate
    let a = turn(y1).to_degrees(); let r1 = out(y1); sector(k, 2.9, r1, a - 1.0, a + 30.0, y1, 0.1, PLANK); sector_box(k, 2.9, r1, a - 1.0, a + 30.0, y1, 0.16);
    let deg = |a: f32, r: f32, h: f32| { let q = a.to_radians(); vec3(q.cos() * r, y1 + h, q.sin() * r) }; if k.lod < 2 { k.tube(&[deg(a, r1 - 0.05, 0.98), deg(a + 15.0, r1 - 0.05, 0.98), deg(a + 30.0, r1 - 0.05, 0.98), deg(a + 30.0, 3.1, 0.98)], &[0.035], 4, CHAR); for (q, r) in [(15.0f32, r1 - 0.05), (30.0, r1 - 0.05), (30.0, 3.1)] { k.rod(deg(a + q, r, 0.0), deg(a + q, r, 0.98), 0.025, 4, CHAR) } k.rod(deg(a + 15.0, 2.9, -1.2), deg(a + 15.0, r1 - 0.1, -0.1), 0.05, 4, CHAR) }
    for i in 0..2 { let q = a + 7.5 + 15.0 * i as f32; k.sbr(deg(q, r1 - 0.05, 0.5), vec3(0.07, 1.0, 1.2), Quat::from_rotation_y(-q.to_radians())) } k.sbr(deg(a + 30.0, (3.1 + r1) * 0.5, 0.5), vec3(r1 - 3.1, 1.0, 0.07), Quat::from_rotation_y(-(a + 30.0).to_radians()));
    if k.lod < 2 { for i in -4..=4 { let z = i as f32 * 0.55; let h = (2.6f32 * 2.6 - z * z).sqrt(); k.rod(vec3(-h, 39.96, z), vec3(h, 39.96, z), 0.04, 4, CHAR) } for x in [-1.2f32, 1.2] { k.rod(vec3(x, 39.92, -2.3), vec3(x, 39.92, 2.3), 0.05, 4, CHAR) } }
}
/// The kiln tower that would not go out. Floor 0 stands at 12 m, water at +8.6, dry floor at +9.2, gallery at +17.6, lip at +40.
/// Openings: base door W, water arches W and E at +9.2, gallery door S; a gap in the rail N to jump from.
fn stay_lit(k: &mut K) {
    k.jit = 0.03; let hi = k.hi(); let n = if hi { 48 } else { 24 }; let step = match k.lod { 0 => 3.2, 1 => 2.2, _ => 3.6 };
    let holes = holes();
    // outside, in zones: wet brick, lime crust at the water line, fired brick, limewash, fired shoulder, sooty neck
    for (y0, y1, p) in [(0.8, 8.35, WET), (8.35, 8.75, LIME.k(0.86)), (8.75, 10.3, FIRED_D.k(0.86)), (10.3, 10.5, LIME.k(0.84)), (10.5, 16.0, FIRED), (16.0, 24.0, FIRED.k(0.94)), (24.0, 28.0, FIRED_D), (28.0, 36.7, SOOT)] { k.put(skin(n, y0, y1, step, rt, &holes, false), p) }
    if k.lod < 2 { for (y0, y1, p) in [(0.0, 9.0, WET.k(0.95)), (9.0, 17.4, LIME.k(0.94)), (17.4, 28.0, SOOT)] { k.put(skin(24, y0, y1, step * 1.5, |y| rt(y) - WALL, &holes, true), p) } }
    // stone plinth with an offset course
    k.lathe(Vec3::ZERO, &[(8.5, -1.2), (8.5, 0.45), (8.2, 0.55), (8.15, 0.95), (7.8, 1.05), (7.5, 1.05)], if hi { 32 } else { n / 2 }, BIRCH.k(0.72));
    if k.lod < 2 { for h in holes.iter().filter(|h| h.y1 - h.y0 < 2.4 && h.y0 > 9.0 || h.y0 > 25.0) { let slot = h.y0 > 25.0; for i in 0..if hi { 2 } else { 1 } { let q = h2(h.a as i32, i + 60); streak(k, h.a + (i as f32 - 0.3) * if slot { 5.0 } else { 4.0 }, h.y0 - if slot { 0.0 } else { 0.16 }, if slot { 3.2 + 2.6 * q } else { 1.1 + 1.3 * q }, if slot { 0.7 } else { 0.55 }, SOOT.k(if slot { 0.8 } else { 1.05 })) } } }
    // reveals and pale surrounds
    if k.lod < 2 { for h in &holes { let (a0, a1) = (h.seg0() as f32 * 15.0 - 7.5, (h.seg0() + h.n) as f32 * 15.0 - 7.5); let mid = (a0 + a1) * 0.5; let mut m = MeshData::new(); let mut quad = |q: [Vec3; 4], nn: Vec3| { let o = m.verts.len() as u32; for v in q { m.verts.push(Vertex::new(v, nn, vec2(v.x + v.z, -v.y))) } if (q[1] - q[0]).cross(q[2] - q[0]).dot(nn) > 0.0 { m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) } else { m.idx.extend([o, o + 2, o + 1, o, o + 3, o + 2]) } };
            let at = |a: f32, y: f32, inn: bool| { let r = rt(y) - if inn { WALL } else { 0.0 }; let a = a.to_radians(); vec3(a.cos() * r, y, a.sin() * r) };
            for (a, sg) in [(a0, 1.0f32), (a1, -1.0)] { let q = a.to_radians(); quad([at(a, h.y0, false), at(a, h.y0, true), at(a, h.y1, true), at(a, h.y1, false)], vec3(-q.sin(), 0.0, q.cos()) * sg) } for i in 0..h.n * 2 { let (b0, b1) = (a0 + i as f32 * 7.5, a0 + (i + 1) as f32 * 7.5); for (y, u) in [(h.y0, 1.0f32), (h.y1, -1.0)] { quad([at(b0, y, false), at(b1, y, false), at(b1, y, true), at(b0, y, true)], Vec3::Y * u) } } k.put(m, if h.y0 > 25.0 { FIRED } else { BIRCH.k(0.9) }); if h.y0 > 25.0 { continue }
            let w = 2.0 * rt(h.y0) * ((a1 - a0) * 0.5).to_radians().sin(); let tilt = ((rt(h.y0) - rt(h.y1)) / (h.y1 - h.y0)).atan(); let hh = h.y1 - h.y0;
            k.at(frame(mid, rt(h.y0) * ((a1 - a0) * 0.5).to_radians().cos() + 0.02, h.y0) * rx(tilt), |k| { let nb = (hh / 0.56).round() as i32; for sd in [-1.0f32, 1.0] { for i in 0..nb { let bw = if i % 2 == 0 { 0.42 } else { 0.28 }; let wide = i % 2 == 0; block(k, vec3(sd * (w * 0.5 + bw * 0.5 - 0.06), (i as f32 + 0.5) * hh / nb as f32, 0.0), vec3(bw, hh / nb as f32 - 0.025, 0.2), Quat::IDENTITY, [true, true, wide, wide, true, false], BIRCH) } }
                // flat arch: splayed blocks and a proud key
                let c = 7; for i in 0..c { let u = (i as f32 + 0.5) / c as f32 - 0.5; let key = i == c / 2; block(k, vec3(u * (w + 0.5), hh + 0.24 + if key { 0.06 } else { 0.0 }, if key { -0.05 } else { 0.0 }), vec3((w + 0.5) / c as f32 - 0.02, if key { 0.62 } else { 0.48 }, 0.22), Quat::from_rotation_z(-u * 0.55), [key || i == 0, key || i == c - 1, true, true, true, false], if key { FIRED } else { BIRCH }) } if hh < 2.0 { k.b(vec3(0.0, -0.08, -0.08), vec3(w + 0.5, 0.16, 0.36), 0.0, BIRCH.k(0.92)) } }) } }
    // iron bonts that hold a kiln together, with their tensioners
    for (i, y) in [6.6f32, 12.5, 16.4, 21.4, 23.6, 26.2].into_iter().enumerate() { let r = rt(y) + 0.045; let sl = rt(y + 0.1) - rt(y - 0.1); k.lathe(Vec3::ZERO, &[(r - 0.05 - sl * 0.5, y - 0.1), (r - sl * 0.5, y - 0.09), (r + sl * 0.5, y + 0.09), (r - 0.05 + sl * 0.5, y + 0.1)], n, CHAR); if hi { for q in 0..1 { k.at(frame(75.0 + i as f32 * 19.0 + q as f32 * 180.0, r, y), |k| { for x in [-0.22f32, 0.22] { k.b(vec3(x, 0.0, -0.05), vec3(0.09, 0.3, 0.14), 0.0, CHAR.k(1.25)) } k.rod(vec3(-0.34, 0.0, -0.07), vec3(0.34, 0.0, -0.07), 0.028, 6, STEEL) }) } } }
    // the fire: eight tall slots in the neck with the flames behind them, a heavy lip, and tongues over the top
    k.c(vec3(0.0, 27.6, 0.0), 1.25, 1.25, 6.2, if k.lod == 2 { 6 } else { 12 }, 0.0, EMBER); if k.lod < 2 { for i in 0..8 { let a = (i as f32 * 45.0 + 15.0f32).to_radians(); let c = vec3(a.cos() * 1.75, 28.3, a.sin() * 1.75); flame(k, c, 0.42, 4.2 * (0.8 + 0.3 * h2(i, 9)), 0.12, if i % 2 == 0 { FIRE_Y } else { FIRE_O }) } }
    for y in [30.0f32, 31.6] { k.c(vec3(0.0, y - 0.05, 0.0), rt(y) + 0.05, rt(y) + 0.05, 0.1, 24, 0.0, CHAR) }
    k.lathe(Vec3::ZERO, &[(2.6, 34.6), (2.95, 34.7), (3.05, 34.95), (2.95, 35.2), (2.66, 35.35), (2.66, 38.0), (2.8, 38.6), (3.15, 39.0), (3.2, 39.7), (3.0, 40.0), (2.5, 40.0), (2.25, 38.6)], if hi { 32 } else { n / 2 }, SOOT.k(0.9)); for y in [36.2f32, 37.6] { k.c(vec3(0.0, y - 0.06, 0.0), 2.72, 2.72, 0.12, 24, 0.0, CHAR) } k.c(vec3(0.0, 38.9, 0.0), 2.25, 2.25, 0.2, 12, 0.0, EMBER);
    for i in 0..if k.lod == 2 { 3 } else { 7 } { let a = i as f32 * 2.4; let q = if i == 0 { 0.0 } else { 1.3 }; flame(k, vec3(a.cos() * q, 38.9, a.sin() * q), if i == 0 { 1.1 } else { 0.75 }, if i == 0 { 5.0 } else { 2.4 + 1.5 * h2(i, 14) }, 0.7, if i % 3 == 0 { FIRE_Y } else { FIRE_O }) }
    // gallery on struts, with a rail that opens to the north
    let (g0, g1, gy) = (rt(17.6) - 0.1, 8.2, 17.6); for i in 0..if hi { 48 } else { 12 } { let st = if hi { 7.5 } else { 30.0 }; let g = if hi { 0.35 } else { 0.0 }; sector(k, g0, g1, i as f32 * st + g, (i + 1) as f32 * st - g, gy - 0.004 * (i % 3) as f32, 0.09, PLANK.k(0.9 + 0.16 * h2(i, 5))) }
    sector(k, g1 - 0.14, g1 + 0.02, 0.0, 360.0, gy - 0.09, 0.2, PLANK_D); k.around(if k.lod == 2 { 8 } else { 16 }, |k, _| { let y = 15.6; k.beam(vec3(rt(y) - 0.1, y, 0.0), vec3(g1 - 0.25, gy - 0.22, 0.0), 0.15, 0.17, 0.0, PLANK_D); if k.lod < 2 { block(k, vec3((g0 + g1) * 0.5, gy - 0.18, 0.0), vec3(g1 - g0, 0.18, 0.15), Quat::IDENTITY, [false, false, true, false, true, true], PLANK_D) } });
    let gap = |a: f32| (a - 270.0).abs() < 14.0; for i in 0..24 { let (a, b) = (i as f32 * 15.0, (i + 1) as f32 * 15.0); let at = |a: f32, y: f32| { let q = a.to_radians(); vec3(q.cos() * (g1 - 0.1), gy + y, q.sin() * (g1 - 0.1)) }; if k.lod < 2 || i % 2 == 0 { k.b(at(a, 0.52), vec3(0.09, 1.06, 0.09), 0.0, CHAR) } if gap((a + b) * 0.5) { continue } for y in [1.02f32, 0.55] { k.rod(at(a, y), at(b, y), if y > 1.0 { 0.04 } else { 0.022 }, 4, CHAR) } let m = ((a + b) * 0.5).to_radians(); k.sbr(vec3(m.cos() * (g1 - 0.1), gy + 0.53, m.sin() * (g1 - 0.1)), vec3(0.08, 1.06, 2.14), Quat::from_rotation_y(-m)) }
    // charcoal hoist, washing, flower boxes: somebody keeps house here
    k.at(ry(-(205.0f32).to_radians()), |k| { let r = rt(21.0); k.beam(vec3(r - 0.4, 21.9, 0.0), vec3(9.3, 21.9, 0.0), 0.16, 0.2, 0.015, PLANK_D); k.beam(vec3(r + 0.1, 20.4, 0.0), vec3(7.9, 21.8, 0.0), 0.1, 0.12, 0.01, PLANK_D); if k.lod < 2 { k.rod(vec3(9.1, 21.8, 0.0), vec3(9.1, 14.9, 0.0), 0.02, 4, TIMBER_G); k.c(vec3(9.1, 14.0, 0.0), 0.32, 0.4, 0.7, 12, 0.02, CHAR); k.ring(vec3(9.1, 14.68, 0.0), 0.41, 0.03, 12, ORANGE); k.ball(vec3(9.1, 14.7, 0.0), 0.34, 8, s(Mat::Rock, 0x3A3A44)) } });
    if k.lod < 2 { let c: [u32; 6] = [0xF1EADB, 0xE0702E, 0xF1EADB, 0x7F9BB0, 0xE8C27A, 0xF1EADB]; for (i, c) in c.into_iter().enumerate() { let a = (127.0 + i as f32 * 8.2f32).to_radians(); let r = 7.9; let w = [0.75f32, 0.5, 0.9, 0.55, 0.7, 0.6][i]; let h = [0.8f32, 1.05, 0.7, 1.1, 0.85, 1.0][i]; let m = grid(&lin(-w * 0.5, w * 0.5, if hi { 3 } else { 2 }), &lin(0.0, 1.0, if hi { 2 } else { 1 }), 60.0, |x, v| vec3(x, -v * h, 0.14 * v * (x * 7.0 + i as f32).sin() - 0.12 * v * v)); k.at(t(a.cos() * r, gy + 2.02, a.sin() * r) * ry(-a - PI * 0.5), |k| k.put(two_sided(m), s(Mat::Fabric, c))) }
        for a in [120.0f32, 180.0] { let q = a.to_radians(); k.rod(vec3(q.cos() * 7.9, gy, q.sin() * 7.9), vec3(q.cos() * 7.9, gy + 2.1, q.sin() * 7.9), 0.04, 6, PLANK_D) } let line: Vec<Vec3> = (0..=6).map(|i| { let q = (120.0 + i as f32 * 10.0f32).to_radians(); vec3(q.cos() * 7.9, gy + 2.06 - 0.05 * (i as f32 * 0.52).sin(), q.sin() * 7.9) }).collect(); k.tube(&line, &[0.012], 4, WHITE_E);
        for a in [67.5f32, 112.5, 337.5] { k.at(frame(a, g1 + 0.12, gy + 0.62), |k| { k.b(Vec3::ZERO, vec3(1.3, 0.26, 0.28), 0.0, ORANGE.k(0.9)); if hi { for i in 0..11 { let x = -0.55 + i as f32 * 0.11; let q = vec3(x, 0.12, 0.07 * j(i)); let e = q + vec3(0.09 * j(i + 9), 0.16 + 0.13 * h2(i, 21), 0.1 * j(i + 5)); let c = s(Mat::Flat, if i % 3 == 1 { 0xF29A3E } else if i % 3 == 2 { 0xF4EEE2 } else { 0x6F9A46 }); k.put(two_sided(tri_leaf(q, e, 0.075)), if i % 3 == 0 { c } else { s(Mat::Flat, 0x5E8A3C) }); if i % 3 != 0 { k.br(e, vec3(0.1, 0.05, 0.1), 0.0, Quat::from_rotation_x(0.4 * j(i + 2)), c) } } } else { k.b(vec3(0.0, 0.2, 0.0), vec3(1.2, 0.16, 0.26), 0.0, s(Mat::Flat, 0x8FA04A)) } }) } }
    // water gauge up the south side, numbered in metres above the sea, and the tower's own plate: number 0
    k.at(frame(135.0, 8.06, 0.0), |k| { k.b(vec3(0.0, 6.6, -0.04), vec3(0.62, 11.2, 0.08), 0.01, WHITE_E); if k.lod < 2 { for i in 0..12 { let y = 1.0 + i as f32; k.b(vec3(if i % 2 == 0 { 0.16 } else { 0.22 }, y, -0.09), vec3(if i % 2 == 0 { 0.3 } else { 0.18 }, 0.07, 0.02), 0.0, CHAR); if i % 2 == 0 && i > 6 && hi { k.text(vec3(0.0, y + 0.42, -0.085), &format!("{}", 12 + y as i32), 0.4, 0.015, CHAR) } } k.b(vec3(0.0, 8.6, -0.1), vec3(0.8, 0.1, 0.04), 0.0, ORANGE) } });
    k.at(frame(112.5, rt(11.0) + 0.03, 11.0), |k| number(k, "0"));
    // colliders: wall by bands and 24ths, shoulder by 12ths, floors, neck
    let doors: Vec<&Hole> = holes.iter().filter(|h| h.y1 - h.y0 > 2.4 && h.y0 < 25.0).collect(); for (y0, y1) in [(-1.0, 0.0), (0.0, 2.9), (2.9, 9.2), (9.2, 12.1), (12.1, 15.0), (15.0, 17.6)] { let ym = (y0 + y1) * 0.5; for i in 0..24 { if doors.iter().any(|h| h.has(i, ym)) { continue } let a = i as f32 * TAU / 24.0; let r = rt(ym) - WALL * 0.5; k.sbr(vec3(a.cos() * r, ym, a.sin() * r), vec3(WALL, y1 - y0, 0.268 * (r + 0.3)), Quat::from_rotation_y(-a)) } }
    for (y0, y1) in [(17.6f32, 20.2f32), (20.2, 23.0), (23.0, 26.5)] { for i in 0..12 { if i == 3 && y0 < 18.0 { for q in [74.5f32, 105.5] { let q = q.to_radians(); let r = rt(18.9) - 0.27; k.sbr(vec3(q.cos() * r, 18.9, q.sin() * r), vec3(0.5, 2.6, 0.95), Quat::from_rotation_y(-q)) } continue } let a = i as f32 * TAU / 12.0; let (r0, r1) = (rt(y0) - 0.27, rt(y1) - 0.27); let (p, q) = (vec3(a.cos() * r0, y0, a.sin() * r0), vec3(a.cos() * r1, y1, a.sin() * r1)); let up = (q - p).normalize(); let side = vec3(-a.sin(), 0.0, a.cos()); let out = up.cross(side); k.sbr((p + q) * 0.5, vec3(0.5, p.distance(q), 2.0 * r0 * (PI / 12.0).tan() + 0.1), Quat::from_mat3(&Mat3::from_cols(out, up, side))) } }
    k.sc(vec3(0.0, 26.5, 0.0), 3.1, 13.5);
    sector_box(k, 5.85, g1, 0.0, 360.0, gy, 0.2);
    stoker_stair(k);
}
/// Rooms of the Stay-Lit, a mesh of their own at the same place: seen only through its openings, so they need not be drawn from the far shore. The lining stands 3 cm before the tower's own inner face and gives the rooms their corner shade.
fn stay_lit_rooms(k: &mut K) {
    k.jit = 0.03; if k.hi() { for (y0, y1, p) in [(0.0, 9.0, WET.k(0.95)), (9.0, 17.4, LIME.k(0.94)), (17.4, 28.0, SOOT)] { k.put(skin(24, y0, y1, 4.8, |y| rt(y) - WALL - 0.03, &holes(), true), p) } }
    // inside: two floors, two winding stairs, hearth
    if k.lod < 2 { sector(k, 0.0, 5.55, 0.0, 360.0, 9.2, 0.22, PLANK); sector(k, 5.55, 7.4, 100.0, 400.0, 9.2, 0.22, PLANK.k(0.95)); sector(k, 0.0, 4.15, 0.0, 360.0, 17.6, 0.22, BIRCH.k(0.8)); sector(k, 4.15, 5.8, 70.0, 365.0, 17.6, 0.22, PLANK); k.c(vec3(0.0, -0.1, 0.0), 7.2, 7.2, 0.12, 24, 0.0, BIRCH.k(0.7)); }
    winder(k, 5.55, 210.0, 460.0, 0.0, 9.2); winder(k, 4.15, 200.0, 430.0, 9.2, 17.6);
    if k.lod < 2 { k.c(vec3(0.0, 0.0, 0.0), 0.5, 0.42, 9.0, 8, 0.0, FIRED_D); k.c(vec3(0.0, 9.2, 0.0), 0.42, 0.36, 8.2, 10, 0.0, FIRED_D); k.lathe(vec3(0.0, 17.6, 0.0), &[(1.45, 0.0), (1.5, 0.5), (1.3, 0.62), (1.1, 0.5), (0.0, 0.42)], 16, FIRED); k.c(vec3(0.0, 18.05, 0.0), 1.1, 0.9, 0.22, 12, 0.0, EMBER); for i in 0..5 { let a = i as f32 * 1.257; flame(k, vec3(a.cos() * 0.5, 18.2, a.sin() * 0.5), 0.34, 1.0 + 0.4 * h2(i, 4), 0.12, FIRE_O) } flame(k, vec3(0.0, 18.2, 0.0), 0.42, 1.6, 0.1, FIRE_Y) }
    k.sc(vec3(0.0, -0.16, 0.0), 7.2, 0.16); k.sc(vec3(0.0, 8.98, 0.0), 5.55, 0.22); k.sc(vec3(0.0, 17.38, 0.0), 4.15, 0.22); k.sc(vec3(0.0, 0.0, 0.0), 0.5, 17.4); k.sc(vec3(0.0, 17.6, 0.0), 1.45, 0.6);
    sector_box(k, 5.5, 7.3, 100.0, 400.0, 9.2, 0.22); sector_box(k, 4.1, 5.9, 70.0, 365.0, 17.6, 0.22);
    guard(k, 5.55, 40.0, 94.0, 7.2, 9.2); guard(k, 4.15, 5.0, 64.0, 5.7, 17.6);
}
fn j(i: i32) -> f32 { h2(i, 41) * 2.0 - 1.0 }
/// One pointed leaf from a to b.
fn tri_leaf(a: Vec3, b: Vec3, w: f32) -> MeshData { let mut m = MeshData::new(); let n = vec3(0.0, 0.5, -0.87); for (p, u) in [(a - Vec3::X * w * 0.3, 0.0), (a.lerp(b, 0.5) - Vec3::X * w, 0.0), (b, 0.5), (a.lerp(b, 0.5) + Vec3::X * w, 1.0), (a + Vec3::X * w * 0.3, 1.0)] { m.verts.push(Vertex::new(p, n, vec2(u * w, -p.y))) } m.idx.extend([0, 1, 2, 0, 2, 3, 0, 3, 4]); m }

// ---------------------------------------------------------------------------------------------------------------- house numbers, shared by both twins
/// Glazed plate 1.5 m square, nine tiles in an iron frame, one corner clipped. Centre at the origin, back at z = 0.
fn number(k: &mut K, d: &str) { k.board(vec3(0.0, 0.0, -0.03), 1.56, 1.56, 0.06, CHAR, None); if k.lod < 2 { for i in 0..9 { let (x, y) = ((i % 3) as f32 - 1.0, (i / 3) as f32 - 1.0); if i == 6 { k.ex(&clipped(0.45, 0.45, 0.24), 0.04, 0.008, t(-0.47, 0.47, -0.07), WHITE_E.k(0.97)); continue } k.b(vec3(x * 0.47, y * 0.47, -0.07), vec3(0.45, 0.45, 0.04), 0.008, WHITE_E.k(0.95 + 0.07 * h2(i, 77))) } } else { k.b(vec3(0.0, 0.0, -0.065), vec3(1.36, 1.36, 0.02), 0.0, WHITE_E) }
    let hi = k.hi(); let m = lettering(d, 0.98, 0.035, 1.55, hi).ry(PI).at(vec3(0.0, 0.0, -0.088)); let l = k.lod; if l == 2 { k.lod = 0 } k.put(m, ORANGE); k.lod = l }
macro_rules! numbers { ($($n:ident $d:literal),*) => { $(fn $n(k: &mut K) { number(k, $d); k.sb(vec3(0.0, 0.0, -0.05), vec3(1.5, 1.5, 0.1)) })* } }
numbers!(no_1 "1", no_2 "2", no_3 "3", no_4 "4", no_5 "5", no_6 "6", no_7 "7", no_8 "8");

// ---------------------------------------------------------------------------------------------------------------- the keeper's way
/// 5 m of plank walk along Z, deck top at y = 0, one trestle down to the bed (9.6 m), a rope rail on +X.
fn plank_walk(k: &mut K) {
    k.jit = 0.07; let n = match k.lod { 0 => 15, 1 => 5, _ => 1 }; let w = 5.0 / n as f32; for i in 0..n { let z = -2.5 + (i as f32 + 0.5) * w; let e = 0.09 * j(i + 3); k.br(vec3(e * 0.6, -0.03 - 0.006 * h2(i, 6), z), vec3(1.7 + e * 0.8, 0.055, w - if n > 1 { 0.025 } else { 0.0 }), 0.0, Quat::from_rotation_y(0.02 * j(i + 40)), if i % 6 == 4 { WHITE_E.mat(Mat::WoodRough).k(0.9) } else { PLANK.k(0.86 + 0.24 * h2(i, 8)) }) }
    for x in [-0.6f32, 0.6] { k.b(vec3(x, -0.17, 0.0), vec3(0.13, 0.22, 5.0), 0.01, PLANK_D) }
    k.b(vec3(0.0, -0.36, 0.0), vec3(2.3, 0.18, 0.2), 0.012, PLANK_D); for x in [-1.0f32, 1.0] { k.rod(vec3(x * 0.86, 0.02, 0.0), vec3(x * 1.35, -9.6, 0.0), 0.12, 9, PLANK_D.k(0.9)); if k.lod < 2 { k.c(vec3(x * 0.86, 0.0, 0.0), 0.15, 0.12, 0.06, 16, 0.02, PLANK_D.k(1.12)) } }
    if k.lod < 2 { k.beam(vec3(-1.15, -3.6, 0.13), vec3(0.93, -0.7, 0.13), 0.06, 0.14, 0.008, PLANK_D); k.beam(vec3(1.15, -3.6, -0.13), vec3(-0.93, -0.7, -0.13), 0.06, 0.14, 0.008, PLANK_D) }
    for z in [-2.4f32, 0.0] { let top = vec3(0.9, 1.0, z); k.rod(vec3(0.88, -0.3, z), top, 0.05, 7, PLANK_D); if k.hi() { k.bands(top - Vec3::Y * 0.2, top + Vec3::Y * 0.02, 0.055, 8) } } if k.lod < 2 { for (a, b) in [(-2.4f32, 0.0f32), (0.0, 2.6)] { let q: Vec<Vec3> = (0..=6).map(|i| { let u = i as f32 / 6.0; vec3(0.9, 0.88 - 0.16 * (u * PI).sin(), lerp(a, b, u)) }).collect(); k.tube(&q, &[0.02], 5, s(Mat::Fabric, 0xD8C7A2)) } }
    k.sb(vec3(0.0, -0.14, 0.0), vec3(1.74, 0.28, 5.0)); for x in [-1.0f32, 1.0] { k.sb(vec3(x * 1.1, -5.0, 0.0), vec3(0.3, 9.4, 0.26)) } }
/// Steps from the walk (y = 0 at -Z) down 1.2 m to an upper floor (+Z), 3.8 m long.
fn plank_steps(k: &mut K) { let n = 6; for i in 0..n { let y = -0.2 * (i + 1) as f32 + 0.0; let z = -1.9 + (i as f32 + 0.5) * 3.8 / n as f32; k.b(vec3(0.0, y - 0.03, z), vec3(1.5, 0.06, 0.62), 0.01, PLANK.k(0.88 + 0.2 * h2(i, 12))) } for x in [-0.66f32, 0.66] { k.beam(vec3(x, -0.24, -1.95), vec3(x, -1.42, 1.9), 0.09, 0.2, 0.01, PLANK_D) } k.rod(vec3(0.72, -0.1, -1.8), vec3(0.72, 0.85, -1.8), 0.045, 7, PLANK_D); k.rod(vec3(0.72, -1.3, 1.7), vec3(0.72, -0.35, 1.7), 0.045, 7, PLANK_D); k.rod(vec3(0.72, 0.8, -1.8), vec3(0.72, -0.4, 1.7), 0.03, 6, PLANK); k.sramp(vec3(0.0, -0.02, -1.95), vec3(0.0, -1.2, 1.9), 1.5, 0.16) }
/// Bare roof truss 10 m wide, feet at y = 0 on the wall heads, ridge at 2.5: what was too long for the carts.
fn truss(k: &mut K) { let o = PLANK.k(0.92); k.b(vec3(0.0, 0.12, 0.0), vec3(10.2, 0.24, 0.2), 0.015, o); k.mir(|k| { k.beam(vec3(-5.0, 0.2, 0.0), vec3(0.02, 2.62, 0.0), 0.18, 0.22, 0.015, o.k(0.95)); k.beam(vec3(-0.1, 0.4, 0.0), vec3(-2.5, 1.35, 0.0), 0.13, 0.15, 0.01, o.k(0.9)); if k.lod < 2 { k.b(vec3(-4.6, 0.3, 0.0), vec3(0.4, 0.3, 0.26), 0.01, CHAR) } }); k.b(vec3(0.0, 1.35, 0.0), vec3(0.24, 2.4, 0.2), 0.015, o); if k.lod < 2 { k.b(vec3(0.0, 0.28, 0.0), vec3(0.34, 0.42, 0.24), 0.01, CHAR) }
    k.sb(vec3(0.0, 0.12, 0.0), vec3(10.2, 0.24, 0.2)); for x in [-1.0f32, 1.0] { k.sbr(vec3(x * 2.5, 1.4, 0.0), vec3(5.55, 0.22, 0.18), Quat::from_rotation_z(-x * 0.45)) } }
/// The hearth and its stack, what no cart could carry: stands on the upper floor (y = 0) against the back wall, opening to -Z, pots at 9.4.
fn hearth_stack(k: &mut K) { k.jit = 0.05; let br = FIRED; for x in [-0.95f32, 0.95] { k.b(vec3(x, 0.75, 0.0), vec3(0.5, 1.5, 0.9), 0.02, br) } k.b(vec3(0.0, 0.75, 0.38), vec3(1.42, 1.5, 0.14), 0.0, SOOT.k(0.7)); k.b(vec3(0.0, 0.06, -0.5), vec3(2.5, 0.12, 0.6), 0.02, BIRCH); k.b(vec3(0.0, 1.66, -0.06), vec3(2.6, 0.32, 1.04), 0.02, br.k(0.93)); k.b(vec3(0.0, 1.88, -0.12), vec3(2.9, 0.12, 1.24), 0.02, BIRCH);
    if k.lod < 2 { k.b(vec3(0.0, 1.58, -0.6), vec3(0.24, 0.46, 0.1), 0.015, BIRCH); k.c(vec3(-0.9, 1.94, -0.4), 0.1, 0.08, 0.26, 10, 0.0, ORANGE); k.b(vec3(0.7, 2.06, -0.4), vec3(0.3, 0.24, 0.12), 0.01, WHITE_E) } // jug and clock nobody came back for
    k.put(cyl(1.62, 1.02, 1.5, 4, 0.0, 0).ry(PI * 0.25).scaled(vec3(1.0, 1.0, 0.62)).at(vec3(0.0, 1.94, 0.02)), br); k.b(vec3(0.0, 5.9, 0.02), vec3(1.4, 5.2, 0.88), 0.02, br); for (y, w, h, p) in [(5.2f32, 0.12f32, 0.16f32, BIRCH), (7.7, 0.1, 0.12, br.k(0.9)), (8.25, 0.16, 0.18, br), (8.45, 0.28, 0.2, br.k(0.93)), (8.63, 0.36, 0.14, BIRCH)] { k.b(vec3(0.0, y, 0.02), vec3(1.4 + w, h, 0.88 + w), 0.015, p) }
    for x in [-0.38f32, 0.38] { k.lathe(vec3(x, 8.7, 0.02), &[(0.22, 0.0), (0.24, 0.1), (0.18, 0.2), (0.16, 0.55), (0.22, 0.66), (0.22, 0.74), (0.14, 0.74), (0.12, 0.3)], if k.lod == 2 { 6 } else { 10 }, if x < 0.0 { ORANGE.mat(Mat::Plaster) } else { FIRED_D }) }
    for x in [-0.95f32, 0.95] { k.sb(vec3(x, 0.75, 0.0), vec3(0.5, 1.5, 0.9)) } k.sb(vec3(0.0, 0.75, 0.38), vec3(1.42, 1.5, 0.14)); k.sb(vec3(0.0, 1.72, -0.08), vec3(2.7, 0.44, 1.1)); k.sb(vec3(0.0, 5.3, 0.02), vec3(1.45, 6.8, 0.95)) }
/// Numbered bricks on a pallet, tied, one corner already taken: 1.3 x 1.1 m, 1.26 m high. The number stands on a board of its own, clear of straps and corner.
fn brick_stack(k: &mut K) { k.jit = 0.1; for z in [-0.42f32, 0.0, 0.42] { k.b(vec3(0.0, 0.06, z), vec3(1.3, 0.12, 0.12), 0.008, PLANK_D) } let ch = 0.228;
    if k.lod == 2 { k.b(vec3(0.0, 0.69, 0.0), vec3(1.26, 1.14, 1.06), 0.0, FIRED) } else {
        for c in 0..5 { let y = 0.12 + (c as f32 + 0.5) * ch; for i in 0..10 { let flip = c % 2 == 0; let (a, b) = ((i % 5) as f32, (i / 5) as f32); let (x, z, sx, sz) = if flip { (-0.63 + (a + 0.5) * 0.252, -0.53 + (b + 0.5) * 0.53, 0.24, 0.515) } else { (-0.63 + (b + 0.5) * 0.63, -0.53 + (a + 0.5) * 0.212, 0.615, 0.2) }; if c == 4 && x > 0.1 && z < 0.1 || c == 3 && x > 0.35 && z < -0.2 { continue }
            let id = c * 10 + i; k.br(vec3(x + 0.008 * j(id), y, z + 0.008 * j(id + 90)), vec3(sx, ch - 0.012, sz), if c == 4 { 0.012 } else { 0.0 }, Quat::from_rotation_y(0.02 * j(id + 50)), if h2(id, 31) > 0.86 { LIME.k(0.92) } else { FIRED.k(0.9 + 0.2 * h2(id, 33)) }) } }
        for x in [-0.42f32, 0.27] { let e = if x > 0.0 { 1.04 } else { 1.27 }; k.pipe(&[vec3(x, 0.1, -0.545), vec3(x, e, -0.545), vec3(x, 1.27, if x > 0.0 { 0.0 } else { -0.4 }), vec3(x, 1.27, 0.4), vec3(x, 1.14, 0.545), vec3(x, 0.1, 0.545)], 0.04, 0.012, 4, WHITE_E) }
        for (z, y) in [(-0.565f32, 0.55f32), (0.565, 0.62)] { k.b(vec3(-0.075, y, z), vec3(0.6, 0.27, 0.025), 0.004, WHITE_E.mat(Mat::WoodRough)) } k.text(vec3(-0.075, 0.55, -0.58), "4-112", 0.125, 0.006, CHAR); k.text_b(vec3(-0.075, 0.62, 0.58), "4-112", 0.125, 0.006, CHAR) }
    k.sb(vec3(0.0, 0.63, 0.0), vec3(1.3, 1.26, 1.1)) }
/// The notice on the dam. Reads from -Z.
fn moved_board(k: &mut K) { for x in [-1.15f32, 1.15] { k.b(vec3(x, 1.35, 0.1), vec3(0.13, 2.7, 0.13), 0.012, PLANK_D); k.b(vec3(x, 2.74, 0.1), vec3(0.19, 0.08, 0.19), 0.012, CHAR) } k.beam(vec3(-1.15, 0.5, 0.17), vec3(1.15, 1.0, 0.17), 0.05, 0.1, 0.008, PLANK_D); k.board(vec3(0.0, 1.85, 0.0), 2.7, 1.4, 0.06, WHITE_E, Some(CHAR));
    k.text(vec3(0.0, 2.25, -0.032), "UNDERQUILL", 0.22, 0.012, CHAR); k.text(vec3(0.0, 1.86, -0.032), "HAS MOVED HOUSE", 0.145, 0.01, ORANGE); k.b(vec3(0.0, 1.66, -0.034), vec3(1.9, 0.018, 0.01), 0.0, CHAR); k.text(vec3(0.1, 1.42, -0.032), "QUILLHAVEN 630 M", 0.125, 0.01, CHAR); k.at(t(-1.0, 1.42, -0.036), |k| { k.ex(&[vec2(0.1, -0.1), vec2(0.1, 0.1), vec2(-0.09, 0.0)], 0.02, 0.0, Mat4::IDENTITY, ORANGE) }); if k.hi() { for (x, y) in [(-1.2f32, 1.25f32), (1.2, 1.25), (1.2, 2.45), (-0.95, 2.45)] { k.bolt(vec3(x, y, -0.034), -Vec3::Z, 0.025, CHAR) } }
    k.sb(vec3(0.0, 1.85, 0.03), vec3(2.7, 1.4, 0.14)); for x in [-1.15f32, 1.15] { k.sb(vec3(x, 0.6, 0.1), vec3(0.13, 1.2, 0.13)) } }

// ---------------------------------------------------------------------------------------------------------------- the new brickworks at Emberside
// Four houses came to Quillhaven a few thousand bricks short, so Emberside dug clay again. Everything here is cover: 1.25 m and more, and nothing over 1.35 m has no step beside it.
/// Green bricks drying in a row, 6 m along X, under a cap of old boards; the east end is still being laid.
fn brick_hack(k: &mut K) { k.jit = 0.12; let full = |x: f32| x < 1.75;
    for z in [-0.24f32, 0.24] { k.b(vec3(0.0, -0.05, z), vec3(6.0, 0.3, 0.16), 0.008, PLANK_D) }
    if k.lod == 2 { k.b(vec3(-0.6, 0.65, 0.0), vec3(4.8, 1.1, 0.6), 0.0, CLAY); k.b(vec3(2.4, 0.32, 0.0), vec3(1.2, 0.44, 0.6), 0.0, CLAY) } else { let n = if k.hi() { 24 } else { 12 }; let w = 6.0 / n as f32; for c in 0..5 { let y = 0.1 + (c as f32 + 0.5) * 0.22; for i in 0..n { let x = -3.0 + (i as f32 + 0.5) * w; if !full(x) && (c > 2 || c == 2 && x > 2.3) { continue } let id = c * 31 + i; k.br(vec3(x, y, 0.012 * j(id)), vec3(w * 0.8, 0.205, 0.6 - 0.03 * h2(id, 8)), 0.0, Quat::from_rotation_y(0.05 * j(id + 7)), CLAY.k(0.86 + 0.24 * h2(id, 9))) } } }
    for (i, x) in [-2.25f32, -0.75, 0.75].into_iter().enumerate() { let i = i as i32; for q in [-1.0f32, 1.0] { k.br(vec3(x - 0.08, 1.245 + 0.012 * h2(i, 3), q * 0.24), vec3(1.62, 0.035, 0.56), 0.006, Quat::from_rotation_x(q * 0.13) * Quat::from_rotation_y(0.02 * j(i + 60)), PLANK.k(0.84 + 0.22 * h2(i, 5 + q as i32))) } if k.lod < 2 { k.br(vec3(x + 0.3 * j(i + 4), 1.3, 0.0), vec3(0.24, 0.09, 0.115), 0.006, Quat::from_rotation_y(0.7 * j(i)), FIRED) } }
    if k.hi() { k.b(vec3(2.55, 0.57, 0.02), vec3(0.62, 0.025, 0.22), 0.004, PLANK); k.b(vec3(2.55, 0.65, 0.02), vec3(0.24, 0.13, 0.11), 0.006, CLAY.k(1.06)) } // the board he carries them on
    k.sb(vec3(-0.62, 0.65, 0.0), vec3(4.76, 1.3, 0.74)); k.sb(vec3(2.38, 0.29, 0.0), vec3(1.24, 0.58, 0.64)) }
/// Half-built clamp, a kiln made of its own bricks: 4.0 x 2.8 m, west half 1.95 m high, east half 1.25 m as its step; three fire holes under the long sides, laid and never lit.
fn clamp(k: &mut K) { k.jit = 0.06; let (l, w) = (4.0f32, 2.8f32);
    for (x, sx) in [(-1.7f32, 0.6f32), (-0.6, 0.5), (0.6, 0.5), (1.7, 0.6)] { k.b(vec3(x, 0.1, 0.0), vec3(sx, 1.0, w), 0.012, FIRED_D) } k.b(vec3(0.0, 0.1, 0.0), vec3(l - 0.2, 1.0, w - 1.1), 0.0, SOOT.k(0.5));
    k.b(vec3(0.0, 0.92, 0.0), vec3(l, 0.66, w), 0.015, FIRED); k.b(vec3(-1.05, 1.52, 0.0), vec3(1.9, 0.54, w - 0.14), 0.015, FIRED.k(0.95));
    if k.lod < 2 { for x in [-1.12f32, 0.0, 1.12] { for z in [-1.0f32, 1.0] { for i in 0..3 { k.rod(vec3(x - 0.2 + 0.2 * i as f32, 0.09 + 0.12 * (i % 2) as f32, z * 1.5), vec3(x - 0.18 + 0.18 * i as f32, 0.1 + 0.1 * (i % 2) as f32, z * 0.85), 0.06, 7, if i == 1 { BIRCH } else { PLANK_D }) } } }
        if k.hi() { for i in 0..64 { let long = i % 3 != 0; let side = if i % 2 == 0 { 1.0f32 } else { -1.0 }; let y = 0.69 + 0.11 * (h2(i, 71) * 9.0).floor(); let u = 2.0 * h2(i, 72) - 1.0; if y > 1.2 && (u > -0.1 || !long && side > 0.0) { continue } let out = 0.012 + 0.02 * h2(i, 73); let c = FIRED.k(0.78 + 0.4 * h2(i, 74)); if long { let hw = if y > 1.24 { w * 0.5 - 0.07 } else { w * 0.5 }; k.b(vec3(u * 1.86, y, side * hw), vec3(0.24, 0.095, out * 2.0), 0.0, c) } else { k.b(vec3(side * 2.0, y, u * 1.2), vec3(out * 2.0, 0.095, 0.24), 0.0, c) } } } // bricks that stand proud
        // the course being laid: bricks on edge, with gaps for the heat
        let id = |a: i32, b: i32| a * 17 + b; for (x0, n, y, zz) in [(-2.0f32, 7, 1.87f32, w - 0.3), (0.0, 5, 1.3, w * 0.55)] { let rows = (zz / 0.36) as i32; for a in 0..n { for b in 0..rows { if h2(id(a, b), 61) > if y > 1.5 { 0.86 } else { 0.4 } { continue } let x = x0 + 0.2 + a as f32 * 0.27; let z = -zz * 0.5 + (b as f32 + 0.5) * 0.36; k.br(vec3(x, y - 0.0, z), vec3(0.12, 0.17, 0.33), if k.hi() { 0.008 } else { 0.0 }, Quat::from_rotation_y(0.08 * j(id(a, b))), if h2(id(a, b), 5) > 0.8 { CLAY } else { FIRED.k(0.9 + 0.2 * h2(id(a, b), 6)) }) } } }
        k.board(vec3(-1.05, 1.45, -w * 0.5 + 0.02), 0.95, 0.5, 0.04, WHITE_E.mat(Mat::WoodRough), None); k.text(vec3(-1.05, 1.56, -w * 0.5 - 0.004), "NO FIRE", 0.13, 0.006, ORANGE); k.text(vec3(-1.05, 1.37, -w * 0.5 - 0.004), "BEFORE 9000", 0.085, 0.006, CHAR) }
    k.sb(vec3(-1.05, 0.96, 0.0), vec3(1.9, 1.92, w)); k.sb(vec3(0.95, 0.625, 0.0), vec3(2.1, 1.25, w)) }
/// Garden wall of the first kiln, broken off at the east end: 5 m along X, 1.25 m high for 3.7 m.
fn low_wall(k: &mut K) { k.jit = 0.08; let b = FIRED.k(0.96); let seg = [(-2.5f32, 1.2f32, 1.14f32), (1.2, 1.68, 0.92), (1.68, 2.1, 0.62), (2.1, 2.5, 0.32)]; for (x0, x1, h) in seg { k.b(vec3((x0 + x1) * 0.5, h * 0.5 - 0.2, 0.0), vec3(x1 - x0, h + 0.4, 0.36), 0.012, b) } k.b(vec3(-0.65, 0.1, 0.0), vec3(3.74, 0.24, 0.46), 0.012, FIRED_D);
    k.b(vec3(-2.38, 0.66, 0.0), vec3(0.5, 1.36, 0.5), 0.015, FIRED_D); k.b(vec3(-2.38, 1.375, 0.0), vec3(0.6, 0.07, 0.6), 0.015, BIRCH);
    if k.lod == 2 { k.b(vec3(-0.45, 1.19, 0.0), vec3(3.3, 0.12, 0.44), 0.0, FIRED_D) } else { let n = if k.hi() { 26 } else { 13 }; let w = 3.3 / n as f32; for i in 0..n { if k.hi() && (i == 9 || i == 17 || i == 18) { continue } k.br(vec3(-2.1 + (i as f32 + 0.5) * w, 1.2, 0.0), vec3(w * 0.86, 0.13, 0.44), if k.hi() { 0.01 } else { 0.0 }, Quat::from_rotation_z(0.05 * j(i)), if h2(i, 14) > 0.85 { LIME.k(0.9) } else { FIRED_D.k(0.9 + 0.25 * h2(i, 15)) }) }
        for i in 0..11 { let q = vec3(1.5 + 1.5 * h2(i, 16), 0.05, 0.75 * j(i + 20)); if q.z.abs() < 0.26 { continue } k.br(q, vec3(0.24, 0.1, 0.115), if k.hi() { 0.008 } else { 0.0 }, Quat::from_rotation_y(3.0 * h2(i, 17)) * Quat::from_rotation_z(0.2 * j(i + 30)), FIRED.k(0.85 + 0.25 * h2(i, 18))) } }
    k.sb(vec3(-0.65, 0.63, 0.0), vec3(3.7, 1.26, 0.42)); k.sb(vec3(1.44, 0.46, 0.0), vec3(0.48, 0.92, 0.36)); k.sb(vec3(1.89, 0.31, 0.0), vec3(0.42, 0.62, 0.36)) }
/// Clay cart with solid wheels, shafts on the ground to -Z, stuck in the load that ran out under it. 1.45 m high.
fn clay_cart(k: &mut K) { k.jit = 0.1; let tilt = Mat4::from_translation(vec3(0.0, 0.62, 0.15)) * Mat4::from_rotation_x(-0.13);
    k.at(tilt, |k| { for i in 0..5 { k.b(vec3(-0.56 + 0.28 * i as f32, 0.1, 0.0), vec3(0.27, 0.05, 2.3), 0.006, PLANK.k(0.84 + 0.2 * h2(i, 70))) } for x in [-0.72f32, 0.72] { for i in 0..2 { k.b(vec3(x, 0.24 + 0.23 * i as f32, 0.0), vec3(0.045, 0.215, 2.3), 0.006, if i == 1 { ORANGE.mat(Mat::WoodRough) } else { PLANK.k(0.95) }) } for z in [-1.0f32, 0.0, 1.0] { k.b(vec3(x * 1.05, 0.3, z), vec3(0.05, 0.56, 0.08), 0.006, PLANK_D) } k.beam(vec3(x * 0.8, 0.02, 1.1), vec3(x * 0.62, 0.02, -2.75), 0.08, 0.1, 0.01, PLANK_D) }
        k.b(vec3(0.0, 0.33, -1.13), vec3(1.44, 0.42, 0.045), 0.006, PLANK); k.rod(vec3(-0.95, -0.02, 0.0), vec3(0.95, -0.02, 0.0), 0.05, 8, CHAR);
        k.at(Mat4::from_scale(vec3(1.0, 0.62, 1.55)), |k| k.dome(vec3(0.0, 0.5, 0.0), 0.68, 0.7, 14, CLAY)); if k.lod < 2 { k.beam(vec3(0.25, 0.6, 0.35), vec3(0.62, 1.35, 0.75), 0.035, 0.035, 0.0, PLANK); k.br(vec3(0.2, 0.52, 0.3), vec3(0.24, 0.3, 0.03), 0.0, Quat::from_rotation_z(-0.4), CHAR) } });
    for x in [-0.88f32, 0.88] { k.at(Mat4::from_translation(vec3(x, 0.6, 0.15)) * Mat4::from_rotation_z(PI * 0.5), |k| { k.c(vec3(0.0, -0.045, 0.0), 0.6, 0.6, 0.09, 18, 0.01, PLANK_D.k(1.15)); k.c(vec3(0.0, -0.06, 0.0), 0.12, 0.12, 0.12, 10, 0.01, CHAR); if k.lod < 2 { k.ring(Vec3::ZERO, 0.6, 0.03, 20, CHAR); for z in [-0.28f32, 0.28] { k.b(vec3(0.0, 0.0, z), vec3(1.0, 0.13, 0.09), 0.006, PLANK) } } }) }
    for (x, z, r, h) in [(0.0f32, 0.9f32, 0.95f32, 0.62f32), (0.25, 0.0, 0.8, 0.5), (-0.35, 1.55, 0.6, 0.3)] { k.at(Mat4::from_scale(vec3(1.0, 1.0, 1.0)), |k| k.dome(vec3(x, -0.04, z), r, h, 12, CLAY.k(0.92))) }
    k.sb(vec3(0.0, 0.7, 0.15), vec3(1.85, 1.4, 2.35)) }

pub const PROPS: &[Prop] = &[
    px("stay_lit", stay_lit, 23.0, 7.0, false, true), px("stay_lit_rooms", stay_lit_rooms, 8.0, 7.0, false, false),
    px("no_1", no_1, 0.9, 9.0, false, true), px("no_2", no_2, 0.9, 9.0, false, true), px("no_3", no_3, 0.9, 9.0, false, true), px("no_4", no_4, 0.9, 9.0, false, true), px("no_5", no_5, 0.9, 9.0, false, true), px("no_6", no_6, 0.9, 9.0, false, true), px("no_7", no_7, 0.9, 9.0, false, true), px("no_8", no_8, 0.9, 9.0, false, true),
    px("plank_walk", plank_walk, 4.0, 2.0, false, false), px("plank_steps", plank_steps, 2.0, 2.0, false, false), px("truss", truss, 5.2, 3.0, false, false), p("brick_stack", brick_stack, 0.9), px("hearth_stack", hearth_stack, 5.0, 3.0, false, true), px("moved_board", moved_board, 1.7, 1.0, true, false),
    px("brick_hack", brick_hack, 3.0, 1.5, true, false), px("clamp", clamp, 2.4, 1.2, true, false), px("low_wall", low_wall, 2.6, 1.3, true, false), px("clay_cart", clay_cart, 1.9, 0.9, true, false),
];
