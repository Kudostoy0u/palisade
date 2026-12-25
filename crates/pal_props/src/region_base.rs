//! The island's air base at Windsock Field (docs/AVIATION.md 4), registered as `plain/<name>` beside the region's own list. This file belongs to the base's mesh maker.
//! One paint for everything: olive sheet, grey-green, concrete, cream stencils; black and yellow only on what moves or bites. No nation, flag, badge or unit.
//! Fronts face -Z. The layout (`pal_world`, r_plain.rs) puts them at yaw PI, front to the runway. Doors, stairs and floors are walked by a test: move one only together with the layout.
//! The houses with numbers: hangar 1, tower 2, workshop 3, barracks 4, armoury 5, mess 6. The number stands on the roof too, to be read from the air.
use crate::clutter::{px, util::*, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

// ---- paint ----
/// Profiled sheet outside and inside, boards of the huts, dark steel edges.
const SHEET: S = s(Mat::Corrugated, 0x8E9874);
const SHEET_IN: S = s(Mat::Corrugated, 0xB9C0A8);
const BOARD: S = s(Mat::Siding, 0x929B78);
const BOARD_IN: S = s(Mat::WoodPainted, 0xC9CBB4);
pub(crate) const TRIM: S = s(Mat::MetalPainted, 0x4C5644);
const TRIM_W: S = s(Mat::WoodPainted, 0x566049);
pub(crate) const PLATE: S = s(Mat::MetalPainted, 0x7C8770);
pub(crate) const PLATE_D: S = s(Mat::MetalPainted, 0x535C4B);
const GRATE: S = s(Mat::MetalPanel, 0x7E867A);
pub(crate) const BASE: S = s(Mat::Concrete, 0xB9B7AA);
pub(crate) const BASE_D: S = s(Mat::Concrete, 0x8F8F84);
pub(crate) const STENCIL: S = s(Mat::Flat, 0xE8E2CC);
pub(crate) const STENCIL_D: S = s(Mat::Flat, 0x38403A);
pub(crate) const YELLOW: S = s(Mat::MetalPainted, 0xD6A63E);
pub(crate) const RED: S = s(Mat::MetalPainted, 0xA93F36);
pub(crate) const PALE: S = s(Mat::MetalPainted, 0xCDD0C0);
const SAND: S = s(Mat::Fabric, 0xB9A67C);
const BLANKET: S = s(Mat::Fabric, 0x7D7A58);
const BLANKET_B: S = s(Mat::Fabric, 0x5F7078);
const PILLOW: S = s(Mat::Fabric, 0xE6E0CE);
/// Planks that have been outside for years, tarred poles.
pub(crate) const DECK: S = s(Mat::WoodRough, 0x99907A);
pub(crate) const DECK_D: S = s(Mat::WoodRough, 0x6E6655);
pub(crate) const OIL: S = s(Mat::Concrete, 0x5D5A54);
/// The three tones that are sprayed over roofs and nets.
const SPRAY: [[u8; 3]; 3] = [[126, 137, 98], [84, 95, 70], [156, 158, 130]];

// ---- tools ----
fn h2(a: i32, b: i32) -> f32 { hash2(a, b, 53) }
fn j2(a: i32, b: i32) -> f32 { h2(a, b) * 2.0 - 1.0 }
fn quarter(j: usize) -> Mat4 { ry(j as f32 * PI * 0.5) }
/// Frames of the four walls of a house `hx` x `hz` (half sizes): the wall runs along local x. In the frames of front and left the outside is -Z, in those of back and right +Z.
fn front(hz: f32, th: f32) -> Mat4 { t(0.0, 0.0, -hz + th * 0.5) }
fn back(hz: f32, th: f32) -> Mat4 { t(0.0, 0.0, hz - th * 0.5) }
fn left(hx: f32, th: f32) -> Mat4 { t(-hx + th * 0.5, 0.0, 0.0) * ry(PI * 0.5) }
fn right(hx: f32, th: f32) -> Mat4 { t(hx - th * 0.5, 0.0, 0.0) * ry(PI * 0.5) }
/// Draws `f` as if the prop had the radius `r`: a smaller one keeps thin parts in the far versions that the shape cannot do without. Colliders made inside are dropped.
fn keep(k: &mut K, r: f32, f: impl FnOnce(&mut K)) { let mut q = K::new(k.lod, r); q.jit = k.jit; q.tl = k.tl; f(&mut q); let m = q.m; k.raw(m) }
/// Solid block that is seen and felt.
pub(crate) fn block(k: &mut K, c: Vec3, q: Vec3, p: S) { k.b(c, q, 0.0, p); k.sb(c, q) }
/// Opening in a wall: left, right, sill, head.
type Gap = (f32, f32, f32, f32);
/// Wall along local x at z = 0 from x0 to x1, foot 0.3 m in the ground, with openings from left to right; what is left is solid. Two skins, `out` on the side `o` (-1 or 1), `inn` on the other.
/// Each skin is one part, so the pattern of the sheet runs on over the openings.
fn wall(k: &mut K, x0: f32, x1: f32, h: f32, th: f32, gaps: &[Gap], o: f32, out: S, inn: S) {
    let mut parts: Vec<Gap> = vec![]; let mut x = x0;
    for g in gaps { parts.push((x, g.0, -0.3, h)); parts.push((g.0, g.1, -0.3, g.2)); parts.push((g.0, g.1, g.3, h)); x = g.1 }
    parts.push((x, x1, -0.3, h)); parts.retain(|q| q.1 - q.0 > 0.02 && q.3 - q.2 > 0.02);
    // the skins end a finger before the corner, so that those of two walls never lie in one plane
    for (p, z) in [(out, o * th * 0.25), (inn, -o * th * 0.25)] {
        let mut m = MeshData::new(); for q in &parts { let q = (if q.0 == x0 { x0 + 0.012 } else { q.0 }, if q.1 == x1 { x1 - 0.012 } else { q.1 }, q.2, q.3); m.append(&cbox(vec3(q.1 - q.0, q.3 - q.2, th * 0.5), 0.0, false).at(vec3((q.0 + q.1) * 0.5, (q.2 + q.3) * 0.5, z))); } k.put(m.uv_box(), p)
    }
    for q in &parts { k.sb(vec3((q.0 + q.1) * 0.5, (q.2 + q.3) * 0.5, 0.0), vec3(q.1 - q.0, q.3 - q.2, th)) }
}
/// Flat band on a wall between two heights, broken where an opening is: plinth, belt, dado.
fn band(k: &mut K, x0: f32, x1: f32, y0: f32, y1: f32, z: f32, d: f32, gaps: &[Gap], p: S) {
    let mut x = x0; let mut parts = vec![]; for g in gaps.iter().filter(|g| g.2 < y1 && g.3 > y0) { parts.push((x, g.0)); x = g.1 } parts.push((x, x1));
    let mut m = MeshData::new(); for (a, b) in parts { if b - a > 0.02 { m.append(&cbox(vec3(b - a, y1 - y0, d), 0.0, false).at(vec3((a + b) * 0.5, (y0 + y1) * 0.5, z))); } } k.put(m.uv_box(), p)
}
/// Steel window with its sash pushed up: frame, sill, the glass in the upper third, the rest open. `z` = outer face of the wall, `o` = side of the outside.
fn window(k: &mut K, g: Gap, z: f32, o: f32, p: S) {
    let (xm, w, h) = ((g.0 + g.1) * 0.5, g.1 - g.0, g.3 - g.2); let q = z + o * 0.02; let e = h * 0.34; k.b(vec3(xm, g.2, z + o * 0.05), vec3(w + 0.2, 0.08, 0.2), 0.0, BASE); k.b(vec3(xm, g.3, q), vec3(w + 0.16, 0.09, 0.12), 0.0, p); for x in [g.0, g.1] { k.b(vec3(x, (g.2 + g.3) * 0.5, q), vec3(0.09, h, 0.12), 0.0, p) }
    let zg = z - o * 0.1; keep(k, 1.0, |k| { k.b(vec3(xm, g.3 - e * 0.5, zg), vec3(w, e, 0.02), 0.0, GLASS); k.b(vec3(xm, g.3 - e, zg), vec3(w, 0.07, 0.07), 0.0, p); if k.lod < 2 { let n = (w / 0.5).round().max(2.0) as i32; for i in 1..n { k.b(vec3(g.0 + w * i as f32 / n as f32, g.3 - e * 0.5, zg), vec3(0.04, e, 0.05), 0.0, p) } } })
}
/// Door that stands open: frame, two leaves folded back flat on the wall, a caged lamp and a small roof over it.
fn doorway(k: &mut K, g: Gap, z: f32, o: f32, p: S, hood: bool) {
    let (xm, w) = ((g.0 + g.1) * 0.5, g.1 - g.0); let q = z + o * 0.03; for x in [g.0, g.1] { k.b(vec3(x, g.3 * 0.5, q), vec3(0.1, g.3 + 0.1, 0.12), 0.0, TRIM) } k.b(vec3(xm, g.3, q), vec3(w + 0.1, 0.1, 0.12), 0.0, TRIM);
    k.b(vec3(xm, 0.0, z + o * 0.35), vec3(w + 0.5, 0.07, 0.7), 0.0, BASE);
    for sx in [-1.0f32, 1.0] { let lw = w * 0.5; let c = vec3(xm + sx * (w * 0.5 + 0.06 + lw * 0.5), g.3 * 0.5 + 0.02, z + o * 0.07); k.b(c, vec3(lw - 0.02, g.3 - 0.08, 0.05), 0.0, p);
        if k.lod < 2 { for y in [-0.62f32, 0.05, 0.72] { k.b(c + vec3(0.0, y, o * 0.03), vec3(lw - 0.14, 0.09, 0.02), 0.0, TRIM) } } if k.hi() { k.b(c + vec3(sx * (lw * 0.5 - 0.09), -0.1, o * 0.05), vec3(0.03, 0.2, 0.05), 0.0, GALV) } }
    if hood { let y = g.3 + 0.4; k.b(vec3(xm, y, z + o * 0.36), vec3(w + 0.5, 0.1, 0.78), 0.0, PLATE_D); k.b(vec3(xm, y, z + o * 0.76), vec3(w + 0.54, 0.16, 0.05), 0.0, TRIM); for sx in [-1.0f32, 1.0] { let x = xm + sx * (w * 0.5 + 0.18); k.beam(vec3(x, y + 0.5, z), vec3(x, y + 0.04, z + o * 0.7), 0.03, 0.03, 0.0, TRIM) } }
    lamp(k, vec3(xm, g.3 + if hood { 0.2 } else { 0.35 }, z), o);
}
/// Lamp in a cage on a wall.
fn lamp(k: &mut K, c: Vec3, o: f32) { if k.lod > 1 { return } k.b(c + vec3(0.0, 0.03, o * 0.04), vec3(0.16, 0.2, 0.08), 0.0, TRIM); k.ball(c + vec3(0.0, -0.02, o * 0.14), 0.075, 8, LAMP); if k.hi() { k.b(c + vec3(0.0, 0.08, o * 0.15), vec3(0.24, 0.03, 0.2), 0.0, TRIM) } }
/// Stair as a ramp with treads, stringers and a handrail on the open sides, `w` wide, foot `a`, head `b`. `rails`: bit 0 left of the way up, bit 1 right.
fn flight(k: &mut K, a: Vec3, b: Vec3, w: f32, p: S, rails: u8) {
    k.sramp(a, b, w, 0.14); let d = b - a; let along_x = d.x.abs() > d.z.abs(); let side = vec3(d.z, 0.0, -d.x).normalize_or_zero(); let n = [(d.y.abs() / 0.25) as i32, (d.y.abs() / 0.5) as i32, 0][k.lod.min(2) as usize];
    for i in 0..n { let q = a + d * ((i as f32 + 0.5) / n as f32); k.b(q, if along_x { vec3(0.34, 0.05, w) } else { vec3(w, 0.05, 0.34) }, 0.0, p) } if n == 0 { k.beam(a, b, w, 0.06, 0.0, p) }
    for sx in [-1.0f32, 1.0] { let e = side * (sx * w * 0.5) - Vec3::Y * 0.1; k.beam(a + e, b + e, 0.06, 0.26, 0.0, TRIM); if rails & (if sx < 0.0 { 2 } else { 1 }) == 0 { continue }
        let u = Vec3::Y * 1.02; k.beam(a + e + u, b + e + u, 0.05, 0.05, 0.0, YELLOW); let m = 3; for i in 0..=m { let q = a + e + d * (i as f32 / m as f32); k.b(q + Vec3::Y * 0.5, vec3(0.045, 1.0, 0.045), 0.0, YELLOW) } }
}
/// Tube rail 1 m high from `a` to `b`, felt as one thin wall.
fn rail(k: &mut K, a: Vec3, b: Vec3, p: S) {
    let d = b - a; let n = (d.length() / 1.4).round().max(1.0) as i32; for y in [0.52f32, 1.02] { k.beam(a + Vec3::Y * y, b + Vec3::Y * y, 0.05, 0.05, 0.0, p) } k.beam(a + Vec3::Y * 0.09, b + Vec3::Y * 0.09, 0.03, 0.16, 0.0, p);
    if k.lod < 2 { for i in 0..=n { let q = a + d * (i as f32 / n as f32); k.b(q + Vec3::Y * 0.5, vec3(0.05, 1.0, 0.05), 0.0, p) } } k.sb((a + b) * 0.5 + Vec3::Y * 0.52, vec3(d.x.abs().max(0.08), 1.0, d.z.abs().max(0.08)))
}
/// Black and yellow bars from `a` to `b`, `w` wide: the edge of everything that moves.
pub(crate) fn hazard(k: &mut K, a: Vec3, b: Vec3, w: f32) { let n = (((b - a).length() / if k.lod == 2 { 1.0 } else { 0.5 }).round() as i32 | 1).max(1); let d = (b - a) / n as f32; let q = vec3(d.x.abs().max(w), d.y.abs().max(w), d.z.abs().max(0.05)); keep(k, 4.0, |k| for i in 0..n { k.b(a + d * (i as f32 + 0.5), q, 0.0, if i % 2 == 0 { YELLOW } else { DARK }) }) }
/// Slab between two opposite faces: `q` = the four corners of the middle plane, round once.
fn slab(q: [Vec3; 4], th: f32) -> MeshData {
    let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize_or(Vec3::Y) * th * 0.5; let mut m = MeshData::new();
    let mut face = |c: [Vec3; 4]| { let e = (c[1] - c[0]).cross(c[2] - c[0]).normalize_or(Vec3::Y); let o = m.verts.len() as u32; for v in c { m.verts.push(Vertex::new(v, e, Vec2::ZERO)) } m.idx.extend([o, o + 1, o + 2, o, o + 2, o + 3]) };
    face(q.map(|v| v + n)); face([q[3] - n, q[2] - n, q[1] - n, q[0] - n]); for i in 0..4 { let (a, b) = (q[i], q[(i + 1) % 4]); face([a - n, b - n, b + n, a + n]) } m.uv_box()
}
/// What is left of flat lettering when the strip lo..hi of the axis `ax` is taken out.
fn cut(m: &MeshData, ax: usize, lo: f32, hi: f32) -> MeshData {
    let mut o = MeshData::new(); for c in m.idx.chunks(3) { for (sg, l) in [(-1.0f32, lo), (1.0, hi)] {
        let p = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); let mut q: Vec<Vec3> = vec![]; for i in 0..3 { let (a, b) = (p[i], p[(i + 1) % 3]); let (da, db) = (sg * (a[ax] - l), sg * (b[ax] - l)); if da >= 0.0 { q.push(a) } if (da >= 0.0) != (db >= 0.0) { q.push(a.lerp(b, da / (da - db))) } }
        if q.len() < 3 { continue } let s0 = o.verts.len() as u32; for v in &q { o.verts.push(Vertex::new(*v, Vec3::Z, vec2(v.x, -v.y))) } for i in 1..q.len() as u32 - 1 { o.idx.extend([s0, s0 + i, s0 + i + 1]) } } } o
}
/// Stencilled letters of height `h`, centred, flat, reading from +Z: every sign has the bridge that keeps a stencil in one piece.
fn stencil(txt: &str, h: f32) -> MeshData {
    let u = h / 6.0; let mut x = 0.0; let mut m = MeshData::new();
    for ch in txt.chars() { if ch == ' ' { x += 3.0 * u; continue } let g = lettering(&ch.to_string(), h, 0.0, 1.3, false); if g.idx.is_empty() { continue } let (a, b) = g.bounds(); let w = b.x - a.x; let (c, e) = ((a.x + b.x) * 0.5, u * 0.27);
        let g = if matches!(ch, '1' | 'I' | 'T' | 'Y' | '-' | '.') { cut(&g, 1, -e, e) } else { cut(&g, 0, c - e, c + e) }; m.append(&g.at(vec3(x + w * 0.5 - c, 0.0, 0.0))); x += w + 0.75 * u }
    m.at(vec3(-(x - 0.75 * u) * 0.5, 0.0, 0.0))
}
/// Stencil on a surface: `m` puts it there, it reads from the frame's -Z like everything that faces the front. Stays at every distance as long as it is big enough to be seen.
pub(crate) fn sten(k: &mut K, m: Mat4, txt: &str, h: f32, p: S) { k.at(m, |k| { let q = stencil(txt, h).ry(PI).at(vec3(0.0, 0.0, -0.03)); k.put(q, p) }) }
/// Frame of a flat roof or floor that is read from the front: letters lie on it, their heads away from the front.
fn lying() -> Mat4 { Mat4::from_cols(vec4(-1.0, 0.0, 0.0, 0.0), vec4(0.0, 0.0, 1.0, 0.0), vec4(0.0, 1.0, 0.0, 0.0), Vec4::W) }
/// Paint sprayed in soft clouds of three tones, the same at every distance because it follows the place and not the part.
fn sprayed(m: MeshData, mat: Mat, scale: f32, seed: i32) -> MeshData {
    let mix = |a: [u8; 3], b: [u8; 3], f: f32| [0, 1, 2].map(|i| lerp(a[i] as f32, b[i] as f32, f) as u8); let edge = |v: f32, at: f32| ((v - at) / 0.05 + 0.5).clamp(0.0, 1.0);
    m.paint(mat, SPRAY[0]).map(|v| { let p = v.p() / scale; let a = fbm3(p + Vec3::splat(seed as f32), 2, seed as u32); let b = fbm3(p * 1.15 + vec3(9.0, 3.0, 5.0), 2, seed as u32 + 7); let c = mix(SPRAY[0], SPRAY[1], edge(a, 0.06)); let c = mix(c, SPRAY[2], edge(b, 0.14)); v.col[..3].copy_from_slice(&c) })
}
/// Dark spot that oil has left on a floor.
fn oil(k: &mut K, c: Vec3, r: f32, seed: i32) { if k.lod > 1 { return } let n = if k.hi() { 26 } else { 14 }; let ph = h2(3, seed) * TAU; let mut m = MeshData::new(); m.verts.push(Vertex::new(c, Vec3::Y, vec2(c.x, c.z))); for i in 0..n { let a = -(i as f32) / n as f32 * TAU; let q = c + vec3(a.cos(), 0.0, a.sin()) * r * (0.86 + 0.13 * (a * 2.0 + ph).sin() + 0.09 * (a * 3.0 - ph).cos() + 0.05 * (a * 7.0 + ph).sin()); m.verts.push(Vertex::new(q, Vec3::Y, vec2(q.x, q.z))) } for i in 0..n as u32 { m.idx.extend([0, 1 + i, 1 + (i + 1) % n as u32]) } k.put(m, OIL) }
/// Filled sack, soft and a little uneven.
pub(crate) fn sack(k: &mut K, c: Vec3, q: Vec3, yaw: f32, seed: i32) {
    let q = if k.lod == 1 { q * 1.05 } else { q }; let (nu, nv) = match k.lod { 0 => (10, 5), 1 => (8, 4), _ => { k.br(c, q * vec3(0.97, 0.97, 0.94), 0.0, Quat::from_rotation_y(yaw), SAND); return } }; let sq = |v: f32| v.signum() * v.abs().powf(0.55);
    let m = grid(&lin(0.0, TAU, nu), &lin(-PI * 0.5, PI * 0.5, nv), 70.0, |u, v| vec3(sq(u.cos()) * sq(v.cos()) * q.x, sq(v.sin()) * q.y, -sq(u.sin()) * sq(v.cos()) * q.z) * 0.5); let c = c + vec3(j2(seed, 1), 0.0, j2(seed, 2)) * 0.02; k.put(m.rot(Quat::from_rotation_y(yaw + 0.07 * j2(seed, 3)) * Quat::from_rotation_z(0.05 * j2(seed, 4))).at(c), SAND.k(0.93 + 0.14 * h2(seed, 5)))
}
/// Lattice between points on two chords: straight bars from one to the other and back.
fn zigzag(k: &mut K, a: &[Vec3], b: &[Vec3], w: f32, p: S) { for i in 0..a.len().min(b.len()) - 1 { let (q, r) = if i % 2 == 0 { (a[i], b[i + 1]) } else { (b[i], a[i + 1]) }; k.beam(q, r, w, w, 0.0, p) } }
/// Work bench along local x, back at +Z: vice, drawers, things on it, a board with tools above.
fn bench(k: &mut K, c: Vec3, len: f32, yaw: f32, seed: i32) {
    k.at(Mat4::from_translation(c) * ry(yaw), |k| {
        block(k, vec3(0.0, 0.86, 0.0), vec3(len, 0.09, 0.78), DECK); k.b(vec3(0.0, 0.25, 0.03), vec3(len - 0.2, 0.05, 0.6), 0.0, DECK_D); let n = (len / 1.4).round() as i32; for i in 0..=n { let x = -len * 0.5 + 0.1 + (len - 0.2) * i as f32 / n as f32; for z in [-0.3f32, 0.3] { k.b(vec3(x, 0.42, z), vec3(0.08, 0.84, 0.08), 0.0, TRIM) } } k.sb(vec3(0.0, 0.42, 0.0), vec3(len, 0.84, 0.7));
        if k.lod > 1 { return } k.b(vec3(0.0, 1.62, 0.36), vec3(len - 0.5, 0.95, 0.04), 0.0, PLATE); k.b(vec3(-len * 0.5 + 0.55, 0.66, -0.05), vec3(0.8, 0.32, 0.66), 0.0, PLATE_D);
        for i in 0..(len * 1.1) as i32 { let x = -len * 0.5 + 0.5 + i as f32 * 0.86; let e = h2(i, seed); k.b(vec3(x, 0.4, 0.05), vec3(0.42 + 0.2 * e, 0.26, 0.4), 0.0, if e > 0.5 { TIMBER_G } else { PLATE }); if k.hi() { k.b(vec3(x + 0.1, 0.96 + 0.05 * e, 0.12), vec3(0.18 + 0.2 * e, 0.1 + 0.1 * e, 0.2), 0.0, [RED, GALV, PLATE_D, DECK_D][(e * 3.99) as usize]);
            for (j, d) in [0.0f32, 0.17, 0.33].into_iter().enumerate() { let l = 0.22 + 0.3 * h2(i * 3 + j as i32, seed + 9); k.b(vec3(x - 0.1 + d, 1.98 - l * 0.5, 0.325), vec3(0.035, l, 0.025), 0.0, GALV); k.b(vec3(x - 0.1 + d, 1.97, 0.32), vec3(0.09, 0.07, 0.03), 0.0, if j == 1 { RED } else { DARK }) } } }
        if k.hi() { let x = len * 0.5 - 0.45; k.b(vec3(x, 0.98, -0.25), vec3(0.16, 0.16, 0.2), 0.0, PLATE_D); k.b(vec3(x, 1.06, -0.42), vec3(0.2, 0.14, 0.08), 0.0, GALV); k.rod(vec3(x - 0.14, 1.0, -0.5), vec3(x + 0.14, 1.0, -0.5), 0.012, 5, GALV) }
    })
}

// ---- the two halls ----
/// What makes one arched hall different from the other.
struct Hall { hx: f32, hz: f32, h: f32, rise: f32, gate: (f32, f32), back: &'static [Gap], left: &'static [Gap], right: &'static [Gap], name: &'static str, no: &'static str, seed: i32 }
impl Hall { /// Height of the roof's upper face over x.
    fn roof(&self, x: f32) -> f32 { let f = x / (self.hx + 0.35); self.h + self.rise * (1.0 - f * f) } }
/// Arched hall: sheet walls on a concrete foot, sprayed roof with the number on it, closed gables, gate with its leaves pushed aside on their rails, steel frames inside.
fn hall(k: &mut K, a: &Hall) {
    let (hx, hz, h, th) = (a.hx, a.hz, a.h, 0.3f32); let (gw, gh) = a.gate; let gate = [(-gw, gw, -0.3, gh)];
    for (m, half, o, g, posts) in [(front(hz, th), hx, -1.0f32, &gate[..], false), (back(hz, th), hx, 1.0, a.back, true), (left(hx, th), hz, -1.0, a.left, true), (right(hx, th), hz, 1.0, a.right, true)] { k.at(m, |k| {
        wall(k, -half, half, h, th, g, o, SHEET, SHEET_IN); let z = o * th * 0.5; band(k, -half - 0.058, half + 0.058, -0.3, 0.55, z, 0.12, g, BASE); band(k, -half, half, h * 0.6, h * 0.6 + 0.12, z, 0.1, g, TRIM);
        for q in g { if q.2 > 0.0 { let n = if k.lod == 0 { 3 } else { 1 }; let (xm, ym) = ((q.0 + q.1) * 0.5, (q.2 + q.3) * 0.5); k.b(vec3(xm, ym, z), vec3(q.1 - q.0 + 0.16, 0.1, 0.12), 0.0, TRIM); for y in [q.2, q.3] { k.b(vec3(xm, y, z), vec3(q.1 - q.0 + 0.16, 0.1, 0.16), 0.0, TRIM) } for i in 0..=n { k.b(vec3(lerp(q.0, q.1, i as f32 / n as f32), ym, z), vec3(0.08, q.3 - q.2, 0.12), 0.0, TRIM) } k.b(vec3(xm, ym, 0.0), vec3(q.1 - q.0, q.3 - q.2, 0.02), 0.0, GLASS); k.sb(vec3(xm, ym, 0.0), vec3(q.1 - q.0, q.3 - q.2, 0.06)) } else if q.1 - q.0 < 3.0 { doorway(k, *q, z, o, PLATE, true) } }
        // posts outside, never in front of an opening
        let n = if posts { (half / 2.4).round() as i32 } else { 0 }; for i in 0..=n { let x = -half + 0.12 + (half * 2.0 - 0.24) * i as f32 / n.max(1) as f32; if posts && !g.iter().any(|q| x > q.0 - 0.75 && x < q.1 + 0.75) { k.b(vec3(x, h * 0.5, z + o * 0.05), vec3(0.18, h, 0.2), 0.0, TRIM) } } }) }
    // floor: slab, joints, the line a plane is rolled in on, oil
    block(k, vec3(0.0, -0.05, 0.0), vec3(hx * 2.0, 0.14, hz * 2.0), s(Mat::Concrete, 0xA9A79C)); if k.lod < 2 { let n = (hz / 2.6) as i32; for i in -n..=n { k.b(vec3(0.0, 0.022, i as f32 * 2.6 + 0.6), vec3(hx * 2.0 - 0.7, 0.008, 0.035), 0.0, OIL) } for i in -1..=1 { k.b(vec3(i as f32 * hx * 0.52 + 1.4, 0.022, 0.0), vec3(0.035, 0.009, hz * 2.0 - 0.7), 0.0, OIL) } }
    k.b(vec3(0.0, 0.028, -hz * 0.1), vec3(0.18, 0.014, hz * 1.7), 0.0, YELLOW); for sx in [-1.0f32, 1.0] { k.b(vec3(sx * (gw - 0.4), 0.028, -hz * 0.1), vec3(0.1, 0.013, hz * 1.5), 0.0, STENCIL) } for (i, (x, z, r)) in [(-0.5f32, 0.8f32, 0.8f32), (1.3, 2.4, 0.5), (-gw * 0.7, -hz * 0.5, 0.65), (gw * 0.5, hz * 0.45, 0.55), (-0.2, -hz * 0.65, 0.4)].into_iter().enumerate() { oil(k, vec3(x, 0.038 + i as f32 * 0.001, z), r, a.seed + i as i32) }
    // roof: sprayed sheet above, light sheet below, dark edge round it
    let ex = hx + 0.35; let ez = hz + 0.35; let (nx, nz) = [(20usize, 13usize), (16, 10), (10, 7)][k.lod.min(2) as usize]; let (xs, zs) = (lin(-ex, ex, nx), lin(-ez, ez, nz));
    let top = grid(&zs, &xs, 80.0, |z, x| vec3(x, a.roof(x), z)).map(|v| v.uv = [v.pos[2], v.pos[0]]); k.raw(sprayed(top, Mat::Corrugated, 5.2, a.seed));
    let low = grid(&[ez, -ez], &xs, 80.0, |z, x| vec3(x, a.roof(x) - 0.14, z)).map(|v| v.uv = [v.pos[2], v.pos[0]]); k.put(low, SHEET_IN);
    for z in [-ez, ez] { for w in xs.windows(2) { let (p, q) = (vec3(w[0], a.roof(w[0]) - 0.08, z), vec3(w[1], a.roof(w[1]) - 0.08, z)); k.beam(p, q, 0.1, 0.24, 0.0, TRIM) } } for sx in [-1.0f32, 1.0] { k.b(vec3(sx * ex, h - 0.08, 0.0), vec3(0.16, 0.2, ez * 2.0), 0.0, TRIM) }
    for i in 0..5 { let (x0, x1) = (-ex + ex * 0.4 * i as f32, -ex + ex * 0.4 * (i + 1) as f32); let d = vec3(x1 - x0, a.roof(x1) - a.roof(x0), 0.0); k.sbr(vec3((x0 + x1) * 0.5, (a.roof(x0) + a.roof(x1)) * 0.5, 0.0), vec3(d.length() + 0.06, 0.16, ez * 2.0), Quat::from_rotation_z(d.y.atan2(d.x))) }
    // gables: the wall goes on up into the roof, so no light comes in between them
    for (z, o) in [(-hz, -1.0f32), (hz, 1.0)] { for (d, p, f) in [(0.0f32, SHEET, o), (th, SHEET_IN, -o)] { let mut us: Vec<f32> = lin(-hx, hx, nx); if f < 0.0 { us.reverse() } let m = grid(&us, &[0.0, 1.0], 80.0, |x, v| vec3(x, lerp(h - 0.02, a.roof(x) - 0.06, v), z - o * d)); k.put(m, p) }
        for i in 0..5 { let x = -hx + hx * 0.4 * (i as f32 + 0.5); let t0 = a.roof(x) - 0.1; k.sb(vec3(x, (h + t0) * 0.5, z - o * 0.15), vec3(hx * 0.4, t0 - h, 0.28)) }
        k.b(vec3(0.0, h, z + o * 0.03), vec3(hx * 2.0, 0.16, 0.12), 0.0, TRIM); if o > 0.0 { if k.lod < 2 { for i in 0..5 { k.br(vec3(0.0, h + 0.6 + i as f32 * 0.22, z + 0.06), vec3(1.7, 0.03, 0.18), 0.0, Quat::from_rotation_x(0.6), TRIM) } } } }
    // the number on the roof, and pipes and cowls beside it
    let mut no = tess(stencil(a.no, hx * 0.5), 0.9).transform(lying()); for v in &mut no.verts { v.pos[1] += a.roof(v.pos[0]) + 0.04 } k.put(no, STENCIL);
    for (x, z) in [(-hx * 0.45, -hz * 0.62), (-hx * 0.45, hz * 0.62), (hx * 0.45, -hz * 0.62), (hx * 0.45, hz * 0.62)] { let y = a.roof(x) - 0.1; k.c(vec3(x, y, z), 0.26, 0.26, 0.55, 12, 0.0, PLATE); k.c(vec3(x, y + 0.55, z), 0.46, 0.12, 0.26, 12, 0.0, TRIM) }
    // gate: upper rail with its hood, lower rail in the ground, two leaves on each side
    let zf = -hz; let y = gh + 0.25; k.b(vec3(0.0, y + 0.08, zf - 0.24), vec3(hx * 1.9, 0.07, 0.5), 0.0, TRIM); k.b(vec3(0.0, y - 0.08, zf - 0.3), vec3(hx * 1.88, 0.2, 0.08), 0.0, TRIM); for d in [0.14f32, 0.28] { k.b(vec3(0.0, 0.02, zf - d), vec3(hx * 1.88, 0.06, 0.05), 0.0, GALV) }
    let lw = gw * 0.5; for sx in [-1.0f32, 1.0] { for j in 0..2 { let c = vec3(sx * (gw + 0.15 + lw * 0.5 + j as f32 * (hx * 0.94 - gw - lw - 0.15)), gh * 0.5 + 0.04, zf - 0.28 + j as f32 * 0.14); leaf(k, c, lw, gh, j == 0) } let w = hx * 0.94 - gw; k.sb(vec3(sx * (gw + 0.15 + w * 0.5), gh * 0.5, zf - 0.2), vec3(w, gh, 0.26)); hazard(k, vec3(sx * (gw + 0.1), 0.0, zf - 0.36), vec3(sx * (gw + 0.1), gh, zf - 0.36), 0.2) }
    hazard(k, vec3(-gw, 0.012, zf + 0.35), vec3(gw, 0.012, zf + 0.35), 0.05); hazard(k, vec3(-gw, gh + 0.06, zf - 0.03), vec3(gw, gh + 0.06, zf - 0.03), 0.2);
    let ty = (y + 0.3 + a.roof(0.0) - 0.2) * 0.5; sten(k, t(0.0, ty, zf), a.name, (a.roof(0.0) - y) * 0.44, STENCIL); sten(k, t(-hx * 0.76, h * 0.78, hz) * ry(PI), a.no, h * 0.26, STENCIL); for m in [t(-hx, h * 0.8, 0.0) * ry(PI * 0.5), t(hx, h * 0.8, 0.0) * ry(-PI * 0.5)] { sten(k, m, a.no, h * 0.26, STENCIL) }
    for sx in [-1.0f32, 1.0] { let c = vec3(sx * gw * 0.82, y + 0.45, zf - 0.5); k.beam(vec3(c.x, y + 0.5, zf), c, 0.06, 0.06, 0.0, TRIM); k.br(c, vec3(0.62, 0.36, 0.22), 0.0, Quat::from_rotation_x(-0.6), TRIM); k.br(c + vec3(0.0, -0.075, -0.105), vec3(0.52, 0.27, 0.04), 0.0, Quat::from_rotation_x(-0.6), LAMP) }
    // steel inside: posts, bow, tie and lattice; lamps hang from it
    if k.lod > 1 { return } let n = 5; for i in 0..n { let z = -hz + 1.4 + (hz * 2.0 - 2.8) * i as f32 / (n - 1) as f32; for sx in [-1.0f32, 1.0] { k.b(vec3(sx * (hx - 0.42), h * 0.5, z), vec3(0.24, h, 0.2), 0.0, PLATE) } let m = if k.hi() { 8 } else { 6 }; let xs = lin(-hx + 0.4, hx - 0.4, m); let up: Vec<Vec3> = xs.iter().map(|x| vec3(*x, a.roof(*x) - 0.24, z)).collect(); let lo: Vec<Vec3> = xs.iter().map(|x| vec3(*x, h - 0.12, z)).collect();
        for w in up.windows(2) { k.beam(w[0], w[1], 0.12, 0.16, 0.0, PLATE) } k.b(vec3(0.0, h - 0.12, z), vec3(hx * 2.0 - 0.8, 0.12, 0.12), 0.0, PLATE); if k.hi() { zigzag(k, &lo, &up, 0.06, PLATE) } if i % 2 == 0 { for x in [-hx * 0.5, 0.0, hx * 0.5] { k.rod(vec3(x, h - 0.16, z), vec3(x, h - 0.55, z), 0.02, 4, DARK); k.c(vec3(x, h - 0.82, z), 0.36, 0.1, 0.28, 9, 0.0, TRIM); k.c(vec3(x, h - 0.85, z), 0.25, 0.25, 0.05, 8, 0.0, LAMP) } } }
}
/// One leaf of a sliding gate: sheet in a steel frame with a cross, rollers above.
fn leaf(k: &mut K, c: Vec3, w: f32, h: f32, near: bool) {
    k.at(Mat4::from_translation(c), |k| { k.put(cbox(vec3(w, h, 0.07), 0.0, false).uv_box(), SHEET.k(0.86)); if !near && k.lod > 0 { return } for y in [-0.5f32, 0.0, 0.5] { k.b(vec3(0.0, y * (h - 0.16), -0.05), vec3(w, 0.16, 0.06), 0.0, TRIM) } for x in [-0.5f32, 0.5] { k.b(vec3(x * (w - 0.14), 0.0, -0.05), vec3(0.14, h, 0.06), 0.0, TRIM) }
        if k.lod < 2 { for (y, s0) in [(-0.25f32, 1.0f32), (0.25, -1.0)] { k.beam(vec3(-w * 0.46, (y - 0.22 * s0) * h, -0.045), vec3(w * 0.46, (y + 0.22 * s0) * h, -0.045), 0.05, 0.1, 0.0, TRIM) } for x in [-0.36f32, 0.36] { k.at(t(x * w, h * 0.5 + 0.06, -0.05) * rx(PI * 0.5), |k| k.c(Vec3::ZERO, 0.11, 0.11, 0.05, 10, 0.0, GALV)) } } })
}
/// Hangar one, 24 x 22 m: gate 14 x 5.6 in the front, a door at the back and one on the left (-X), a gallery on three sides at 3.4 m with a stair along either side wall.
fn hangar(k: &mut K) {
    const A: Hall = Hall { hx: 12.0, hz: 11.0, h: 7.0, rise: 2.4, gate: (7.0, 5.6), back: &[(-1.0, 1.0, -0.3, 2.5)], left: &[(-9.0, -6.6, 4.4, 5.6), (1.6, 3.4, -0.3, 2.5), (6.4, 8.8, 4.4, 5.6)], right: &[(-9.0, -6.6, 4.4, 5.6), (-4.0, -1.6, 4.4, 5.6), (1.6, 4.0, 4.4, 5.6), (6.4, 8.8, 4.4, 5.6)], name: "HANGAR 1", no: "1", seed: 3 };
    hall(k, &A); let (hx, hz, g) = (A.hx, A.hz, 3.4f32);
    // gallery: left, right, back; the stairs come up along the side walls
    for (c, q) in [(vec3(-hx + 1.2, g, 0.0), vec3(1.8, 0.14, 13.0)), (vec3(hx - 1.2, g, 0.0), vec3(1.8, 0.14, 13.0)), (vec3(0.0, g, hz - 1.2), vec3(hx * 2.0 - 0.6, 0.14, 1.8))] { block(k, c, q, GRATE) }
    for sx in [-1.0f32, 1.0] { block(k, vec3(sx * (hx - 1.2), g, 7.6), vec3(1.8, 0.14, 2.6), GRATE); flight(k, vec3(sx * (hx - 2.8), 0.0, 1.2), vec3(sx * (hx - 2.8), g, 7.4), 1.3, GRATE, if sx < 0.0 { 1 } else { 2 }); block(k, vec3(sx * (hx - 2.8), g, 8.4), vec3(1.4, 0.14, 2.0), GRATE); let rx = sx * (hx - 2.1); rail(k, vec3(rx, g, -6.4), vec3(rx, g, 1.0), YELLOW); rail(k, vec3(sx * (hx - 2.05), g, -6.45), vec3(sx * (hx - 0.35), g, -6.45), YELLOW);
        for z in [-6.2f32, -3.6, 0.6] { k.beam(vec3(sx * (hx - 0.35), g - 1.1, z), vec3(sx * (hx - 2.0), g - 0.1, z), 0.1, 0.1, 0.0, PLATE) } }
    rail(k, vec3(-8.2, g, hz - 2.1), vec3(8.2, g, hz - 2.1), YELLOW); for x in [-7.8f32, -2.6, 2.6, 7.8] { k.beam(vec3(x, g - 1.1, hz - 0.35), vec3(x, g - 0.1, hz - 2.0), 0.1, 0.1, 0.0, PLATE) }
    // along the walls: benches, wheels on their rack, an engine on its stand, a hoist under the roof
    bench(k, vec3(-hx + 0.72, 0.0, -7.0), 5.0, -PI * 0.5, 1); bench(k, vec3(hx - 0.72, 0.0, -2.2), 5.0, PI * 0.5, 2); bench(k, vec3(-5.4, 0.0, hz - 0.72), 5.0, 0.0, 3);
    for y in [0.35f32, 1.25] { for z in [1.0f32, 4.0] { block(k, vec3(-hx + 0.7, 0.95, z), vec3(0.7, 1.9, 0.07), TRIM) } for x in [-0.22f32, 0.22] { k.b(vec3(-hx + 0.7 + x, y, 2.5), vec3(0.06, 0.06, 3.0), 0.0, TRIM) } for i in 0..if k.lod == 2 { 0 } else { 6 } { k.at(t(-hx + 0.7, y + 0.4, 1.45 + i as f32 * 0.42) * rx(PI * 0.5), |k| { k.c(vec3(0.0, -0.12, 0.0), 0.4, 0.4, 0.24, 11, 0.04, BLACK); k.c(vec3(0.0, -0.125, 0.0), 0.17, 0.17, 0.25, 6, 0.0, PALE) }) } } k.sb(vec3(-hx + 0.7, 0.95, 2.5), vec3(0.8, 1.9, 3.0));
    k.at(t(-8.6, 0.0, -8.9) * ry(0.5), |k| { for sx in [-1.0f32, 1.0] { k.b(vec3(sx * 0.42, 0.1, 0.0), vec3(0.1, 0.1, 1.3), 0.0, YELLOW); k.beam(vec3(sx * 0.42, 0.1, -0.5), vec3(sx * 0.3, 0.95, 0.0), 0.08, 0.08, 0.0, YELLOW); k.beam(vec3(sx * 0.42, 0.1, 0.5), vec3(sx * 0.3, 0.95, 0.0), 0.08, 0.08, 0.0, YELLOW) } k.b(vec3(0.0, 0.1, 0.55), vec3(0.94, 0.1, 0.1), 0.0, YELLOW); k.b(vec3(0.0, 1.1, 0.0), vec3(0.5, 0.5, 0.9), 0.06, PLATE_D); if k.lod < 2 { for sx in [-1.0f32, 1.0] { for i in 0..3 { let z = -0.28 + i as f32 * 0.28; k.rod(vec3(sx * 0.2, 1.2, z), vec3(sx * 0.52, 1.52, z), 0.1, 10, GALV); k.rod(vec3(sx * 0.25, 1.0, z), vec3(sx * 0.6, 0.86, z), 0.035, 6, RUST) } } k.rod(vec3(0.0, 1.1, -0.45), vec3(0.0, 1.1, -0.7), 0.07, 8, GALV) } k.sb(vec3(0.0, 0.8, 0.0), vec3(1.1, 1.6, 1.3)) });
    k.b(vec3(0.0, 6.62, 0.0), vec3(0.18, 0.3, 19.0), 0.0, YELLOW); if k.lod < 2 { k.b(vec3(0.0, 6.3, -4.0), vec3(0.4, 0.4, 0.6), 0.0, PLATE_D); k.rod(vec3(0.0, 6.2, -4.0), vec3(0.0, 4.5, -4.0), 0.025, 5, GALV); k.b(vec3(0.0, 4.4, -4.0), vec3(0.16, 0.26, 0.1), 0.0, YELLOW); k.pipe(&[vec3(0.0, 4.3, -4.0), vec3(0.0, 4.05, -4.0), vec3(0.13, 3.98, -4.0), vec3(0.16, 4.12, -4.0)], 0.05, 0.025, 6, GALV) }
    for i in 0..3 { let x = 2.0 + i as f32 * 0.42; k.c(vec3(x, 1.1, hz - 0.52), 0.11, 0.15, 0.28, 10, 0.0, RED) } k.b(vec3(2.42, 1.44, hz - 0.4), vec3(1.4, 0.08, 0.1), 0.0, DECK_D);
}
/// Workshop, 20 x 20 m, the hangar's small brother: gate 9 x 4.3 in the front, a door at the back and one on the left (-X). The middle stays free for the patched mail plane.
fn workshop(k: &mut K) {
    const A: Hall = Hall { hx: 10.0, hz: 10.0, h: 5.2, rise: 2.0, gate: (4.5, 4.3), back: &[(-2.0, -0.2, -0.3, 2.5)], left: &[(-7.6, -5.0, 2.6, 3.9), (1.2, 3.0, -0.3, 2.5), (5.4, 8.0, 2.6, 3.9)], right: &[(-7.6, -5.0, 2.6, 3.9), (-1.3, 1.3, 2.6, 3.9), (5.0, 7.6, 2.6, 3.9)], name: "WORKS 3", no: "3", seed: 11 };
    hall(k, &A); bench(k, vec3(9.28, 0.0, 0.0), 7.0, PI * 0.5, 5); bench(k, vec3(5.0, 0.0, 9.28), 5.0, 0.0, 6); bench(k, vec3(-9.28, 0.0, -6.8), 4.0, -PI * 0.5, 7);
    // lathe, sheets of tin on a stand, drums
    k.at(t(-8.9, 0.0, 4.2) * ry(PI * 0.5), |k| { block(k, vec3(0.0, 0.42, 0.0), vec3(2.2, 0.84, 0.6), PLATE); k.b(vec3(-0.8, 1.05, 0.0), vec3(0.6, 0.45, 0.55), 0.04, PLATE_D); k.rod(vec3(-0.5, 1.08, 0.0), vec3(0.5, 1.08, 0.0), 0.05, 8, GALV); k.rod(vec3(-0.5, 1.08, 0.0), vec3(-0.38, 1.08, 0.0), 0.16, 12, GALV); k.b(vec3(0.75, 1.0, 0.0), vec3(0.4, 0.34, 0.4), 0.03, PLATE_D); k.b(vec3(0.0, 0.88, 0.0), vec3(2.0, 0.08, 0.3), 0.0, GALV) });
    for i in 0..3 { let c = vec3(-9.2 + 0.68 * (i % 2) as f32, 0.02, 7.6 + i as f32 * 0.6); k.c(c, 0.29, 0.29, 0.88, 14, 0.02, [PLATE, RED, PLATE_D][i]); k.sc(c, 0.29, 0.88) }
    for i in 0..4 { k.br(vec3(8.2 - i as f32 * 0.1, 0.78, 8.0 - i as f32 * 0.05), vec3(1.5 - 0.15 * i as f32, 1.5, 0.03), 0.0, Quat::from_rotation_y(0.9) * Quat::from_rotation_x(0.14), if i % 2 == 0 { GALV } else { PLATE }) }
}

// ---- the two huts ----
/// Ridge roof over a hut of half sizes `hx`, `hz`: eaves at `y0`, ridge at `y1`, sprayed sheet, boarded gables, gutters, and the number of the house on the front slope.
fn hut_roof(k: &mut K, hx: f32, hz: f32, y0: f32, y1: f32, no: &str, seed: i32) {
    let (ex, ez) = (hx + 0.35, hz + 0.6); let sl = (y1 - y0) / hz; let ye = y0 - 0.6 * sl; let (nx, nz) = [(26usize, 8usize), (13, 4), (8, 2)][k.lod.min(2) as usize];
    for o in [-1.0f32, 1.0] { let xs = lin(-ex, ex, nx); let zs = lin(0.0, ez, nz); let at = |x: f32, d: f32, dy: f32| vec3(x, y1 - d * sl + dy, o * d);
        let top = grid(&xs, &zs, 30.0, |x, d| at(x, d, 0.1)).map(|v| v.uv = [v.pos[0], v.pos[2]]); k.raw(sprayed(outward_up(top, 1.0), Mat::Corrugated, 4.6, seed)); let low = grid(&xs, &[0.0, ez], 30.0, |x, d| at(x, d, 0.0)); k.put(outward_up(low, -1.0), BOARD_IN);
        k.b(vec3(0.0, ye + 0.04, o * ez), vec3(ex * 2.0, 0.16, 0.05), 0.0, TRIM); k.b(vec3(0.0, ye + 0.02, o * (ez + 0.08)), vec3(ex * 2.0, 0.1, 0.12), 0.0, PLATE_D); for x in [-ex, ex] { k.beam(vec3(x, y1 + 0.06, 0.0), vec3(x, ye + 0.06, o * ez), 0.06, 0.2, 0.0, TRIM) }
        let d = vec3(0.0, ye - y1, o * ez); k.sbr(vec3(0.0, (y1 + ye) * 0.5 + 0.03, o * ez * 0.5), vec3(ex * 2.0, 0.16, d.length()), Quat::from_rotation_x((-(ye - y1)).atan2(ez) * o)); if k.lod < 2 { for x in [-hx + 0.1, hx - 0.1] { k.rod(vec3(x, ye, o * (ez + 0.05)), vec3(x, ye - 0.45, o * (hz + 0.08)), 0.05, 6, PLATE_D); k.rod(vec3(x, ye - 0.45, o * (hz + 0.08)), vec3(x, 0.1, o * (hz + 0.08)), 0.05, 6, PLATE_D) } } }
    k.b(vec3(0.0, y1 + 0.12, 0.0), vec3(ex * 2.0, 0.08, 0.36), 0.0, TRIM); for o in [-1.0f32, 1.0] { for (d, p, f) in [(0.0f32, BOARD, o), (0.28, BOARD_IN, -o)] { let x = o * (hx - d); let v = [vec3(x, y0 - 0.02, -hz), vec3(x, y0 - 0.02, hz), vec3(x, y1 + 0.02, 0.0)]; let mut m = MeshData::new(); for q in v { m.verts.push(Vertex::new(q, vec3(f, 0.0, 0.0), Vec2::ZERO)) } m.idx = if f > 0.0 { vec![0, 2, 1] } else { vec![0, 1, 2] }; k.put(m.uv_box(), p) }
        k.sb(vec3(o * (hx - 0.14), y0 + (y1 - y0) * 0.28, 0.0), vec3(0.28, (y1 - y0) * 0.56, hz)); k.b(vec3(o * (hx + 0.01), y0, 0.0), vec3(0.08, 0.16, hz * 2.0), 0.0, TRIM_W); if k.lod < 2 { for i in 0..4 { k.br(vec3(o * (hx + 0.05), y0 + (y1 - y0) * 0.45 + i as f32 * 0.14, 0.0), vec3(0.14, 0.025, 0.8), 0.0, Quat::from_rotation_z(-o * 0.6), TRIM_W) } } }
    // the number lies on the front slope, its head at the ridge
    let a = sl.atan(); let mid = ez * 0.52; sten(k, Mat4::from_translation(vec3(-hx * 0.62, y1 + 0.12 - mid * sl, -mid)) * rx(PI * 0.5 - a), no, ez * 0.66, STENCIL);
}
/// Turns a sheet so that it looks up (`way` 1) or down (-1).
fn outward_up(mut m: MeshData, way: f32) -> MeshData { if m.verts.iter().map(|v| v.n().y).sum::<f32>() * way < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } for v in &mut m.verts { let n = -v.n(); v.set_n(n) } } m }
/// One wall of a hut: boards outside, concrete foot, corner boards, windows and doors.
fn hut_wall(k: &mut K, half: f32, y: f32, h: f32, o: f32, gaps: &[Gap], hood: bool) {
    k.at(t(0.0, y, 0.0), |k| { wall(k, -half, half, h, 0.3, gaps, o, BOARD, BOARD_IN); let z = o * 0.15; if y == 0.0 { band(k, -half - 0.048, half + 0.048, -0.3, 0.42, z, 0.1, gaps, BASE_D) } band(k, -half, half, h - 0.1, h + 0.12, z, 0.08, gaps, TRIM_W); for x in [-half + 0.07, half - 0.07] { k.b(vec3(x, h * 0.5, z + o * 0.02), vec3(0.18, h, 0.07), 0.0, TRIM_W) }
        for g in gaps { if g.2 > 0.0 { window(k, *g, z, o, TRIM_W) } else { doorway(k, *g, z, o, PLATE_D, hood) } } })
}
fn win(x: f32) -> Gap { (x - 0.8, x + 0.8, 0.95, 2.1) }
fn door(a: f32, b: f32) -> Gap { (a, b, -0.3, 2.35) }
/// Stove pipe with its hat, from the ceiling up through the roof.
fn pipe_up(k: &mut K, x: f32, z: f32, y0: f32, y1: f32) { k.c(vec3(x, y0, z), 0.13, 0.13, y1 - y0, 8, 0.0, PLATE_D); k.c(vec3(x, y1 - 0.05, z), 0.26, 0.1, 0.2, 10, 0.0, TRIM) }
/// Bunk bed, two storeys, blankets of one colour drawn tight.
fn bunk(k: &mut K, x: f32, y: f32, z: f32, c: S) {
    for l in [0.42f32, 1.38] { k.b(vec3(x, y + l, z), vec3(0.95, 0.07, 2.05), 0.0, TRIM); if k.lod < 2 { let q = vec3(0.86, 0.16, 1.94); if k.hi() { k.b(vec3(x, y + l + 0.11, z), q, 0.05, c) } else { k.b(vec3(x, y + l + 0.11, z), q, 0.0, c) } k.b(vec3(x, y + l + 0.23, z + 0.72), vec3(0.6, 0.12, 0.34), 0.05, PILLOW); k.b(vec3(x, y + l + 0.17, z + 0.4), vec3(0.88, 0.07, 0.22), 0.0, PILLOW) } }
    if k.lod < 2 { for (a, b) in [(-0.45f32, -1.0f32), (0.45, -1.0), (-0.45, 1.0), (0.45, 1.0)] { k.b(vec3(x + a, y + 0.88, z + b), vec3(0.06, 1.76, 0.06), 0.0, TRIM) } if k.hi() { k.b(vec3(x, y + 0.16, z - 0.7), vec3(0.7, 0.3, 0.45), 0.02, TIMBER_G) } } k.sb(vec3(x, y + 0.8, z), vec3(0.98, 1.6, 2.1))
}
/// Barracks, 24 x 10 m, two floors: doors front, back and right (+X), a stair inside along the back wall, one outside at the left end up to the upper door. Rooms with bunks below, two long rooms above.
fn barracks(k: &mut K) {
    let (hx, hz, f, up) = (12.0f32, 5.0f32, 3.2f32, 3.5f32); let w7 = [win(-9.6), win(-6.2), win(-2.8), win(0.0), win(2.8), win(6.2), win(9.6)]; let mut f1 = w7; f1[3] = door(-0.8, 0.8);
    k.at(front(hz, 0.3), |k| { hut_wall(k, hx, 0.0, f, -1.0, &f1, true); hut_wall(k, hx, up, 2.8, -1.0, &w7, false) }); k.at(back(hz, 0.3), |k| { hut_wall(k, hx, 0.0, f, 1.0, &[win(-9.6), door(-6.2, -4.8), win(-1.8), win(1.8)], true); hut_wall(k, hx, up, 2.8, 1.0, &[win(-9.6), win(-5.5), win(-1.8), win(1.8)], false) });
    k.at(right(hx, 0.3), |k| { hut_wall(k, hz, 0.0, f, 1.0, &[door(-1.0, 0.6)], true); hut_wall(k, hz, up, 2.8, 1.0, &[win(0.0)], false) }); k.at(left(hx, 0.3), |k| { hut_wall(k, hz, 0.0, f, -1.0, &[win(0.0)], false); hut_wall(k, hz, up, 2.8, -1.0, &[door(1.7, 3.1)], false) });
    for (m, half, o) in [(front(hz, 0.3), hx, -1.0f32), (back(hz, 0.3), hx, 1.0), (left(hx, 0.3), hz, -1.0), (right(hx, 0.3), hz, 1.0)] { k.at(m, |k| { k.b(vec3(0.0, f + 0.15, o * 0.02), vec3(half * 2.0, 0.34, 0.3), 0.0, TRIM_W); k.sb(vec3(0.0, f + 0.15, 0.0), vec3(half * 2.0, 0.34, 0.28)) }) }
    block(k, vec3(0.0, -0.05, 0.0), vec3(hx * 2.0, 0.14, hz * 2.0), s(Mat::WoodFloor, 0x978B76)); let boards = s(Mat::WoodFloor, 0x9C937E); for (x0, x1, z0, z1) in [(-11.85f32, 11.85f32, -4.85f32, 3.5f32), (-11.85, 4.9, 3.5, 4.85)] { block(k, vec3((x0 + x1) * 0.5, f - 0.1, (z0 + z1) * 0.5), vec3(x1 - x0, 0.2, z1 - z0), boards) }
    flight(k, vec3(10.4, 0.0, 4.15), vec3(5.0, f, 4.15), 1.2, DECK, 0); k.sb(vec3(8.4, f + 0.5, 3.42), vec3(6.6, 1.0, 0.1)); for y in [0.5f32, 1.0] { k.b(vec3(8.4, f + y, 3.42), vec3(6.6, 0.06, 0.07), 0.0, DECK_D) } for i in 0..if k.lod == 2 { 0 } else { 8 } { k.b(vec3(5.15 + i as f32 * 0.93, f + 0.5, 3.42), vec3(0.07, 1.0, 0.07), 0.0, DECK_D) }
    for x in [-4.0f32, 4.0] { k.at(t(x, 0.0, 0.0) * ry(PI * 0.5), |k| wall(k, -4.7, 4.7, f - 0.2, 0.16, &[(-0.9, 0.7, -0.3, 2.35)], 1.0, BOARD_IN, BOARD_IN)) } k.at(t(-3.0, f + 0.3, 0.0) * ry(PI * 0.5), |k| wall(k, -4.7, 4.7, 2.7, 0.16, &[(-0.9, 0.9, -0.3, 2.1)], 1.0, BOARD_IN, BOARD_IN));
    for (i, x) in [-11.1f32, -8.0, -5.0].into_iter().enumerate() { bunk(k, x, 0.0, -3.7, if i == 1 { BLANKET_B } else { BLANKET }) } for x in [-11.1f32, -8.0] { bunk(k, x, 0.0, 3.7, BLANKET) } for x in [5.0f32, 8.0] { bunk(k, x, 0.0, -3.7, BLANKET_B) } for x in [-11.1f32, -8.0, -4.6] { bunk(k, x, f, 3.7, BLANKET) } for x in [-7.9f32, -4.6, 1.4, 4.6, 8.0] { bunk(k, x, f, -3.7, if x > 1.0 { BLANKET_B } else { BLANKET }) }
    for i in 0..4 { let x = -0.4 + i as f32 * 0.52; k.b(vec3(x, 0.95, 4.5), vec3(0.5, 1.9, 0.5), 0.0, if i % 2 == 0 { PLATE } else { PLATE_D }); if k.hi() { for y in [1.6f32, 1.66, 1.72] { k.b(vec3(x, y, 4.24), vec3(0.26, 0.02, 0.02), 0.0, TRIM) } k.b(vec3(x + 0.17, 1.0, 4.24), vec3(0.03, 0.12, 0.03), 0.0, GALV) } } k.sb(vec3(0.38, 0.95, 4.5), vec3(2.08, 1.9, 0.5));
    // hall: notice board and orders on one wall, a row of coats and caps on the other
    if k.lod < 2 { k.b(vec3(-3.89, 1.6, -2.9), vec3(0.05, 1.1, 1.9), 0.0, TIMBER_G); for i in 0..7 { let (y, z) = (1.88 - (i / 4) as f32 * 0.5, -3.55 + (i % 4) as f32 * 0.42 + (i / 4) as f32 * 0.15); k.b(vec3(-3.86, y, z), vec3(0.012, 0.3 + 0.08 * h2(i, 4), 0.22 + 0.08 * h2(i, 6)), 0.0, if i == 2 { YELLOW } else { PILLOW }) }
        for (y, w) in [(1.75f32, 0.12f32), (2.05, 0.3)] { k.b(vec3(3.9 - w * 0.5, y, 2.9), vec3(w * 0.4 + 0.02, 0.05, 2.7), 0.0, DECK_D) } for i in 0..6 { let z = 1.75 + i as f32 * 0.46; if i != 3 { k.b(vec3(3.78, 1.25, z), vec3(0.2, 0.92, 0.36), 0.06, if i % 2 == 0 { BLANKET } else { BLANKET_B }) } k.c(vec3(3.77, 2.08, z), 0.13, 0.1, 0.1, 10, 0.02, if i == 1 { DARK } else { PLATE }) } }
    block(k, vec3(1.0, 0.74, 0.9), vec3(3.0, 0.08, 0.9), DECK); for x in [-0.3f32, 2.3] { k.b(vec3(x, 0.36, 0.9), vec3(0.1, 0.72, 0.7), 0.0, DECK_D) }
    block(k, vec3(0.0, 6.36, 0.0), vec3(hx * 2.0 - 0.05, 0.1, hz * 2.0 - 0.05), BOARD_IN); hut_roof(k, hx, hz, 6.35, 8.4, "4", 21); pipe_up(k, 7.0, 2.4, 6.4, 8.9); pipe_up(k, -6.5, 2.4, 6.4, 8.9);
    // outside stair at the left end
    flight(k, vec3(-13.0, 0.0, 4.4), vec3(-13.0, f, -1.5), 1.2, DECK, 2); block(k, vec3(-12.9, f - 0.08, -2.4), vec3(1.8, 0.16, 1.8), DECK); for z in [-3.2f32, -1.6] { block(k, vec3(-13.7, 1.55, z), vec3(0.14, 3.1, 0.14), TRIM_W) } k.beam(vec3(-13.7, 0.3, -3.2), vec3(-13.7, 2.9, -1.6), 0.06, 0.1, 0.0, TRIM_W); rail(k, vec3(-13.75, f, -3.28), vec3(-13.75, f, -1.5), YELLOW); rail(k, vec3(-13.75, f, -3.28), vec3(-12.05, f, -3.28), YELLOW);
    sten(k, t(4.5, 2.72, -hz), "BARRACKS", 0.5, STENCIL); sten(k, t(hx, 5.0, 3.0) * ry(-PI * 0.5), "4", 1.5, STENCIL); sten(k, t(-hx, 1.9, -3.2) * ry(PI * 0.5), "4", 1.5, STENCIL); clutter_front(k, hz);
}
/// What stands along the front of a hut: fire bucket point, boot scraper, bench, water butt.
fn clutter_front(k: &mut K, hz: f32) {
    if k.lod > 1 { return } let z = -hz - 0.25; k.b(vec3(-4.45, 1.35, z + 0.14), vec3(1.0, 0.9, 0.05), 0.0, TRIM_W); for x in [-4.72f32, -4.2] { keep(k, 6.0, |k| k.c(vec3(x, 1.15, z - 0.03), 0.11, 0.15, 0.27, if k.hi() { 10 } else { 6 }, 0.0, RED)) } k.b(vec3(4.45, 0.45, z - 0.05), vec3(1.7, 0.06, 0.4), 0.0, DECK); for x in [3.8f32, 5.1] { k.b(vec3(x, 0.21, z - 0.05), vec3(0.07, 0.42, 0.34), 0.0, DECK_D) }
    if k.hi() { for i in 0..3 { k.b(vec3(4.1 + i as f32 * 0.32, 0.56, z - 0.05), vec3(0.12, 0.16, 0.3), 0.03, DARK) } } k.c(vec3(11.6, 0.0, z - 0.2), 0.3, 0.3, 0.95, 12, 0.02, PLATE_D)
}
/// Mess, 24 x 10 m, one floor: doors front, back and right (+X); three long tables, the serving hatch and the kitchen at the left end.
fn mess(k: &mut K) {
    let (hx, hz, h) = (12.0f32, 5.0f32, 3.2f32); let f1 = [win(-9.6), win(-6.2), win(-2.8), door(-0.8, 0.8), win(2.8), win(6.2), win(9.6)];
    k.at(front(hz, 0.3), |k| hut_wall(k, hx, 0.0, h, -1.0, &f1, true)); k.at(back(hz, 0.3), |k| hut_wall(k, hx, 0.0, h, 1.0, &f1, true)); k.at(right(hx, 0.3), |k| hut_wall(k, hz, 0.0, h, 1.0, &[door(-0.8, 0.8)], true)); k.at(left(hx, 0.3), |k| hut_wall(k, hz, 0.0, h, -1.0, &[win(0.0)], false));
    block(k, vec3(0.0, -0.05, 0.0), vec3(hx * 2.0, 0.14, hz * 2.0), s(Mat::WoodFloor, 0x978B76)); hut_roof(k, hx, hz, h + 0.1, h + 2.4, "6", 33); if k.lod < 2 { for i in 0..5 { let x = -9.6 + i as f32 * 4.8; k.b(vec3(x, h + 0.02, 0.0), vec3(0.16, 0.2, hz * 2.0 - 0.3), 0.0, DECK_D); k.b(vec3(x, h + 1.2, 0.0), vec3(0.12, 2.3, 0.12), 0.0, DECK_D); for o in [-1.0f32, 1.0] { k.beam(vec3(x, h + 0.1, o * 2.4), vec3(x, h + 1.9, o * 0.2), 0.08, 0.1, 0.0, DECK_D) } if i % 2 == 1 { k.rod(vec3(x, h, 0.0), vec3(x, h - 0.4, 0.0), 0.015, 4, DARK); k.c(vec3(x, h - 0.6, 0.0), 0.32, 0.08, 0.22, 12, 0.0, TRIM); k.c(vec3(x, h - 0.62, 0.0), 0.2, 0.2, 0.04, 10, 0.0, LAMP) } } }
    // long tables with their benches, laid for the next watch
    for x in [3.4f32, 6.2, 9.0] { for z in [-2.9f32, 2.9] { block(k, vec3(x, 0.76, z), vec3(0.85, 0.07, 3.2), DECK); for sx in [-1.0f32, 1.0] { block(k, vec3(x + sx * 0.72, 0.43, z), vec3(0.3, 0.06, 3.2), TIMBER_G); if k.lod < 2 { for e in [-1.25f32, 1.25] { k.b(vec3(x + sx * 0.72, 0.2, z + e), vec3(0.24, 0.42, 0.06), 0.0, DECK_D) } } } if k.lod < 2 { for e in [-1.2f32, 1.2] { for sx in [-1.0f32, 1.0] { k.beam(vec3(x + sx * 0.36, 0.0, z + e), vec3(x - sx * 0.22, 0.73, z + e), 0.06, 0.09, 0.0, DECK_D) } } k.b(vec3(x, 0.36, z), vec3(0.07, 0.09, 2.4), 0.0, DECK_D) }
        if k.hi() { for i in 0..4 { for sx in [-1.0f32, 1.0] { let q = vec3(x + sx * 0.25, 0.795, z - 1.2 + i as f32 * 0.8); k.c(q, 0.12, 0.13, 0.02, 10, 0.0, PALE); if (i + (x as i32)) % 2 == 0 { k.c(q + vec3(0.0, 0.0, 0.22), 0.04, 0.04, 0.09, 7, 0.0, if sx > 0.0 { PLATE } else { PALE }) } } } } } }
    // kitchen behind a wall with a hatch
    k.at(t(-5.6, 0.0, 0.0) * ry(PI * 0.5), |k| wall(k, -4.7, 4.7, h - 0.05, 0.16, &[(-4.2, -2.8, -0.3, 2.3), (-1.8, 2.4, 1.05, 2.2)], 1.0, BOARD_IN, BOARD_IN)); block(k, vec3(-5.1, 1.0, -0.3), vec3(0.8, 0.08, 4.2), PALE); k.b(vec3(-5.2, 0.5, -0.3), vec3(0.5, 0.96, 4.0), 0.0, PLATE); k.sb(vec3(-5.2, 0.5, -0.3), vec3(0.5, 0.96, 4.0));
    block(k, vec3(-11.3, 0.45, -3.0), vec3(0.8, 0.9, 2.2), PLATE_D); block(k, vec3(-9.0, 0.45, 4.35), vec3(3.4, 0.9, 0.7), PLATE); if k.lod < 2 { for z in [-3.6f32, -2.6] { k.c(vec3(-11.3, 0.9, z), 0.26, 0.26, 0.3, 12, 0.02, GALV) } for x in [-9.9f32, -9.1, -8.2] { k.c(vec3(x, 0.9, 4.35), 0.15, 0.13, 0.24, 10, 0.02, PALE) } for i in 0..3 { k.b(vec3(-11.72, 1.75 + i as f32 * 0.02, 1.9 + i as f32 * 0.9), vec3(0.3, 0.3, 0.6), 0.0, TIMBER_G) } }
    if k.lod < 2 { // the cook's side: a rail of ladles and pans over the hatch, plates and tins on shelves, trays, pots, sacks; on both sides of the wall the menu, the same for eleven weeks
        k.rod(vec3(-5.95, 2.42, -2.4), vec3(-5.95, 2.42, 1.8), 0.018, 6, GALV); for i in 0..9 { let z = -2.2 + i as f32 * 0.47; let l = 0.28 + 0.1 * h2(i, 4); k.rod(vec3(-5.95, 2.42, z), vec3(-5.95, 2.42 - l, z), 0.012, 5, GALV); if i % 3 == 0 { k.at(t(-5.95, 2.3 - l, z) * rz(PI * 0.5), |k| k.c(vec3(0.0, -0.03, 0.0), 0.15, 0.17, 0.06, 12, 0.0, PLATE_D)) } else { k.ball(vec3(-5.95, 2.4 - l, z), 0.06, 8, GALV) } }
        for (zs, n) in [(4.55f32, 0i32), (-4.55, 7)] { for y in [1.35f32, 1.8] { k.b(vec3(-7.9, y, zs), vec3(1.5, 0.05, 0.36), 0.0, DECK); for i in 0..5 { let e = h2(i + n, (y * 10.0) as i32); let c = vec3(-8.5 + i as f32 * 0.3, y + 0.025, zs); if e > 0.3 { k.c(c, 0.09, 0.09, 0.14 + 0.12 * e, 10, 0.0, if e > 0.75 { RED } else if e > 0.55 { PALE } else { GALV }) } else { for j in 0..3 { k.c(c + Vec3::Y * j as f32 * 0.03, 0.12, 0.14, 0.025, 10, 0.0, PALE) } } } } }
        for i in 0..7 { k.b(vec3(-5.1, 1.06 + i as f32 * 0.028, 1.4), vec3(0.46, 0.02, 0.62), 0.0, if i % 2 == 0 { PLATE } else { PALE }) } k.c(vec3(-5.15, 1.04, -1.5), 0.27, 0.27, 0.34, 14, 0.02, GALV); k.c(vec3(-5.15, 1.38, -1.5), 0.29, 0.27, 0.04, 14, 0.0, PLATE_D); k.beam(vec3(-5.15, 1.3, -1.5), vec3(-4.9, 1.75, -1.2), 0.02, 0.02, 0.0, GALV);
        for (x, z, i) in [(-6.9f32, -4.3f32, 1i32), (-6.4, -4.25, 2), (-6.6, -3.8, 3)] { k.rb(vec3(x, 0.32, z), vec3(0.46, 0.66, 0.42), 0.14, 3, SAND.k(0.9 + 0.06 * i as f32)) } block(k, vec3(-8.6, 0.88, -1.0), vec3(1.9, 0.07, 0.95), DECK); for x in [-9.4f32, -7.8] { for z in [-1.4f32, -0.6] { k.b(vec3(x, 0.42, z), vec3(0.08, 0.86, 0.08), 0.0, DECK_D) } } for i in 0..5 { k.ball(vec3(-8.9 + 0.17 * i as f32, 0.97, -1.0 + 0.1 * j2(i, 9)), 0.055, 7, DECK_D) } k.b(vec3(-8.0, 0.93, -0.95), vec3(0.3, 0.03, 0.42), 0.0, TIMBER_G);
        for (x, o) in [(-5.49f32, 1.0f32), (-5.71, -1.0)] { k.at(t(x, 1.62, -3.55) * ry(-o * PI * 0.5), |k| { k.b(Vec3::ZERO, vec3(1.3, 1.5, 0.04), 0.0, DECK_D); k.b(vec3(0.0, 0.0, -0.015), vec3(1.2, 1.4, 0.04), 0.0, s(Mat::Flat, 0x2F3A36)); if k.hi() { for (i, q) in ["MON SOUP", "TUE SOUP", "WED SOUP", "THU STEW", "FRI SOUP"].iter().enumerate() { sten(k, t(0.0, 0.52 - i as f32 * 0.24, -0.02), q, 0.13, STENCIL) } k.at(t(0.22, -0.2, -0.05) * rz(0.12), |k| k.b(Vec3::ZERO, vec3(0.52, 0.03, 0.012), 0.0, RED)); sten(k, t(0.0, -0.64, -0.02), "WEEK 11", 0.09, YELLOW) } }) }
    }
    pipe_up(k, -11.3, -2.0, 0.9, h + 2.3); pipe_up(k, 1.2, 2.2, 0.95, h + 2.6); k.c(vec3(1.2, 0.02, 2.2), 0.34, 0.3, 0.95, 12, 0.03, DARK); k.sc(vec3(1.2, 0.0, 2.2), 0.36, 1.1);
    sten(k, t(4.5, 2.62, -hz), "MESS", 0.5, STENCIL); sten(k, t(hx, 2.1, 3.0) * ry(-PI * 0.5), "6", 1.4, STENCIL); sten(k, t(-hx, 2.1, 3.0) * ry(PI * 0.5), "6", 1.4, STENCIL); k.at(t(-5.48, 2.5, 0.3) * ry(-PI * 0.5), |k| sten(k, Mat4::IDENTITY, "SOUP", 0.28, STENCIL_D)); clutter_front(k, hz);
}

// ---- the tower ----
/// How far a pane of the cab leans out, metres per metre of height, and the heights where the glass begins and ends.
const LEAN: f32 = 0.27;
const PANE: (f32, f32) = (0.85, 2.75);
/// Control tower: a low block 14 x 10 m, a square shaft with the stair round a core, and on top the glazed cab, wider than the shaft, panes leaning out, a gallery round it.
/// Doors: front and right (+X); the cab has one to the front and one to the back of its gallery.
fn tower(k: &mut K) {
    let w = |a: f32, b: f32| -> Gap { (a, b, 1.0, 2.2) }; let wall_c = s(Mat::Concrete, 0xBDBCAC); let inn = s(Mat::Plaster, 0xC6CAB4); let bh = 3.4f32;
    let f = [w(-6.2, -5.0), (-4.2, -2.8, -0.3, 2.35), w(-1.4, 0.6), w(1.8, 3.8), w(4.8, 6.0)]; let sides: [(Mat4, f32, f32, &[Gap]); 4] = [(front(5.0, 0.3), 7.0, -1.0, &f), (back(5.0, 0.3), 7.0, 1.0, &[(-5.6, -3.6, 1.0, 2.2)]), (left(7.0, 0.3), 5.0, -1.0, &[(-3.0, -1.0, 1.0, 2.2), (1.0, 3.0, 1.0, 2.2)]), (right(7.0, 0.3), 5.0, 1.0, &[(2.4, 3.8, -0.3, 2.35)])];
    for (m, half, o, g) in sides { k.at(m, |k| { wall(k, -half, half, bh, 0.3, g, o, wall_c, inn); let z = o * 0.15; band(k, -half - 0.028, half + 0.028, -0.3, 0.9, z, 0.06, g, PLATE); band(k, -half, half, 2.42, 2.54, z, 0.1, g, TRIM); for q in g { if q.2 > 0.0 { window(k, *q, z, o, TRIM) } else { doorway(k, *q, z, o, PLATE_D, true) } } }) }
    block(k, vec3(0.0, -0.05, 0.0), vec3(14.0, 0.14, 10.0), BASE_D); let c = vec3(2.6, 0.0, 1.5); let top = 12.0f32;
    // roof of the block, open where the shaft goes through, with a kerb round it
    for (x0, x1, z0, z1) in [(-7.2f32, 7.2f32, -5.2f32, -1.3f32), (-7.2, -0.2, -1.3, 5.2), (5.4, 7.2, -1.3, 5.2), (-0.2, 5.4, 4.3, 5.2)] { block(k, vec3((x0 + x1) * 0.5, 3.52, (z0 + z1) * 0.5), vec3(x1 - x0, 0.24, z1 - z0), PLATE_D) }
    for (q, e) in [(vec3(0.0, 3.68, -5.16), vec3(14.5, 0.2, 0.18)), (vec3(-7.16, 3.68, 0.0), vec3(0.18, 0.2, 10.5)), (vec3(7.16, 3.68, 0.0), vec3(0.18, 0.2, 10.5)), (vec3(0.0, 3.68, 5.16), vec3(14.5, 0.2, 0.18))] { k.b(q, e, 0.0, BASE) }
    if k.lod < 2 { k.b(vec3(-5.0, 4.05, 2.6), vec3(1.5, 0.8, 1.1), 0.0, PLATE); for i in 0..4 { k.b(vec3(-5.0, 3.85 + i as f32 * 0.14, 2.03), vec3(1.2, 0.05, 0.04), 0.0, TRIM) } k.pipe(&[vec3(-4.2, 3.9, 2.8), vec3(-2.0, 3.9, 2.8), vec3(-0.35, 3.9, 2.8), vec3(-0.35, 7.0, 2.8)], 0.25, 0.09, 8, GALV); k.pipe(&[vec3(-3.0, 3.6, -3.4), vec3(-3.0, 4.5, -3.4), vec3(-3.0, 4.6, -3.0)], 0.12, 0.14, 8, PLATE_D) }
    sten(k, t(3.8, 2.96, -5.0), "TOWER", 0.55, STENCIL_D);
    k.at(t(c.x, 0.0, c.z), |k| { shaft(k, top, wall_c, inn); k.at(t(0.0, top, 0.0), cab) });
    block(k, vec3(-4.6, 0.45, 1.6), vec3(2.6, 0.9, 1.0), PLATE); block(k, vec3(-5.9, 0.9, 4.2), vec3(1.4, 1.8, 0.6), PLATE_D); if k.hi() { k.b(vec3(-4.9, 1.05, 1.7), vec3(0.5, 0.3, 0.35), 0.03, TRIM); k.b(vec3(-4.1, 0.92, 1.5), vec3(0.6, 0.03, 0.42), 0.0, PILLOW) }
    // the tally on the roof of the block, to be read from the apron: one more went up than came down; the one that did not is beside the runway
    k.at(t(-4.7, bh, -4.35), |k| { for x in [-1.15f32, 1.15] { k.b(vec3(x, 0.9, 0.08), vec3(0.1, 1.9, 0.1), 0.0, TRIM); k.beam(vec3(x, 1.5, 0.1), vec3(x, 0.05, 1.0), 0.06, 0.06, 0.0, TRIM) } k.b(vec3(0.0, 1.25, 0.0), vec3(2.9, 1.3, 0.07), 0.02, PLATE_D); keep(k, 2.0, |k| { for (y, q, n) in [(1.55f32, "TAKE-OFFS", "42"), (0.95, "LANDINGS", "41")] { sten(k, t(0.42, y, -0.035), q, 0.26, STENCIL); sten(k, t(-1.1, y, -0.035), n, 0.4, YELLOW) } }); k.sb(vec3(0.0, 1.0, 0.0), vec3(2.9, 1.9, 0.16)) });
}
/// Shaft of the tower, 6 x 6 m, with the stair going up round a core in five flights.
fn shaft(k: &mut K, top: f32, wall_c: S, inn: S) {
    for j in 0..4 { k.at(quarter(j) * t(0.0, 0.0, -2.88), |k| { let g: [Gap; 1] = [match j { 0 => (-0.8, 0.8, -0.3, 2.35), 2 => (-0.5, 0.5, 5.4, 6.6), _ => (-0.5, 0.5, 8.0, 9.2) }]; wall(k, -3.0, 3.0, top - 0.2, 0.24, &g, -1.0, wall_c, inn); for sx in [-1.0f32, 1.0] { k.b(vec3(sx * 2.86, top * 0.5 + 1.6, -0.17), vec3(0.42, top - 3.6, 0.14), 0.0, BASE) }
            for y in [6.0f32, 8.4] { band(k, -2.65, 2.65, y, y + 0.05, -0.12, 0.05, &g, BASE_D) } if j > 0 { window(k, g[0], -0.12, -1.0, TRIM) }
            // the head of the shaft spreads to carry the gallery
            for x in [-2.7f32, -0.9, 0.9, 2.7] { let m = slab([vec3(x, top - 2.0, -0.1), vec3(x, top - 0.24, -0.1), vec3(x, top - 0.24, -2.6), vec3(x, top - 0.5, -2.6)], 0.2); k.put(m, PLATE_D) } k.b(vec3(0.0, top - 2.0, -0.16), vec3(6.2, 0.16, 0.12), 0.0, TRIM) }) }
    for (j, y, h) in [(0usize, 6.9f32, 2.6f32), (2, 7.8, 1.2), (3, 5.6, 1.6)] { sten(k, quarter(j) * t(0.0, y, -3.0), "2", h, STENCIL_D) }
    block(k, vec3(0.0, 6.9, 0.0), vec3(3.1, 8.6, 3.1), BASE_D); for (x, z) in [(-1.4f32, -1.4f32), (1.4, -1.4), (-1.4, 1.4), (1.4, 1.4)] { block(k, vec3(x, 1.3, z), vec3(0.26, 2.7, 0.26), BASE_D) } let c = [vec2(2.15, 2.15), vec2(-2.15, 2.15), vec2(-2.15, -2.15), vec2(2.15, -2.15)];
    for i in 0..5usize { let (a, b) = (c[i % 4], c[(i + 1) % 4]); let u = (b - a).normalize(); let (y0, y1) = (i as f32 * 2.4, (i + 1) as f32 * 2.4); let (p, q) = (a + u * 0.55, b - u * 0.55); flight(k, vec3(p.x, y0 + 0.02, p.y), vec3(q.x, y1, q.y), 1.1, GRATE, 0);
        if i < 4 { block(k, vec3(b.x, y1 - 0.07, b.y), vec3(1.12, 0.14, 1.12), GRATE); if k.lod < 2 { k.b(vec3(b.x.signum() * 2.72, y1 + 1.6, b.y), vec3(0.05, 0.12, 0.3), 0.0, LAMP) } } }
}
/// The cab, floor at y = 0 of its frame: gallery, low wall, leaning glass, wide roof with everything that listens and blinks.
fn cab(k: &mut K) {
    let r = 3.9f32; let e = 5.6f32; let z_at = |y: f32| -(r + (y - PANE.0).max(0.0) * LEAN); let zt = z_at(PANE.1);
    for (x0, x1, z0, z1) in [(-e, e, -e, 1.55f32), (-e, -1.6, 1.55, e), (2.75, e, 1.55, e), (-1.6, 2.75, 2.75, e)] { block(k, vec3((x0 + x1) * 0.5, -0.12, (z0 + z1) * 0.5), vec3(x1 - x0, 0.24, z1 - z0), GRATE) } rail(k, vec3(-1.2, 0.0, 1.5), vec3(2.8, 0.0, 1.5), YELLOW);
    for j in 0..4 { k.at(quarter(j), |k| {
        let way = j % 2 == 0; let posts: &[f32] = if way { &[-3.9, -1.9, -0.7, 1.5, 3.9] } else { &[-3.9, -1.3, 1.3, 3.9] }; let at = |x: f32, y: f32| vec3(if x.abs() > 3.8 { x.signum() * -z_at(y) } else { x }, y, z_at(y));
        for w in posts.windows(2) { let (a, b) = (w[0], w[1]); let is_door = way && a == -1.9; let y0 = if is_door { 2.3 } else { PANE.0 };
            if is_door { k.put(slab([at(b, 2.3), at(a, 2.3), at(a, PANE.1), at(b, PANE.1)], 0.1), PLATE_D); k.sb(vec3((a + b) * 0.5, 2.55, z_at(2.5)), vec3(b - a, 0.5, 0.16));
                // the door is a slide that stands open inside
                k.at(t(b + 0.62, 1.12, -r + 0.13), |k| { k.b(vec3(0.0, -0.66, 0.0), vec3(1.12, 0.9, 0.05), 0.0, PLATE_D); k.b(vec3(0.0, 0.44, 0.0), vec3(1.0, 1.2, 0.02), 0.0, GLASS); for x in [-0.53f32, 0.53] { k.b(vec3(x, 0.0, 0.0), vec3(0.07, 2.2, 0.06), 0.0, TRIM) } k.b(vec3(0.0, 1.07, 0.0), vec3(1.12, 0.07, 0.06), 0.0, TRIM) }) }
            else { let (xm, d) = ((a + b) * 0.5, b - a); k.b(vec3(xm, y0 * 0.5, -r), vec3(d, y0, 0.16), 0.0, PLATE); k.sb(vec3(xm, y0 * 0.5, -r), vec3(d, y0, 0.16)); k.b(vec3(xm, 0.34, -r - 0.09), vec3(d - 0.2, 0.36, 0.03), 0.0, PLATE_D);
                k.put(slab([at(b, y0), at(a, y0), at(a, PANE.1), at(b, PANE.1)], 0.03), GLASS); let my = (y0 + PANE.1) * 0.5; k.sbr(vec3(xm, my, z_at(my)), vec3(d, (PANE.1 - y0) * (1.0 + LEAN * LEAN).sqrt(), 0.07), Quat::from_rotation_x(-LEAN.atan())) }
            let q = vec3(0.0, 0.0, -0.02); k.beam(at(a, y0) + q, at(b, y0) + q, 0.2, 0.09, 0.0, TRIM) }
        for x in posts { let w = if x.abs() > 3.8 { 0.17 } else { 0.1 }; k.beam(at(*x, 0.8), at(*x, PANE.1 + 0.05), w, w, 0.0, TRIM); if way && (*x == -1.9 || *x == -0.7) { k.b(vec3(*x, 0.42, -r), vec3(0.12, 0.86, 0.18), 0.0, TRIM) } }
        k.b(vec3(0.0, PANE.1 + 0.08, zt), vec3(-zt * 2.0 + 0.2, 0.2, 0.22), 0.0, TRIM); rail(k, vec3(-e + 0.1, 0.0, -e + 0.1), vec3(e - 0.1, 0.0, -e + 0.1), PALE); k.b(vec3(0.0, -0.16, -e), vec3(e * 2.0, 0.3, 0.06), 0.0, TRIM)
    }) }
    // roof: thin edge, thicker inside, so that it seems to float over the glass
    let y = PANE.1 + 0.18; k.b(vec3(0.0, y + 0.06, 0.0), vec3(9.3, 0.14, 9.3), 0.0, PALE); k.b(vec3(0.0, y + 0.22, 0.0), vec3(10.6, 0.18, 10.6), 0.0, TRIM); k.sb(vec3(0.0, y + 0.15, 0.0), vec3(10.6, 0.32, 10.6)); let yr = y + 0.31;
    k.b(vec3(0.0, yr + 0.02, 0.0), vec3(9.8, 0.05, 9.8), 0.0, SHEET); block(k, vec3(1.5, yr + 0.5, 1.2), vec3(2.2, 1.0, 2.0), PLATE); k.b(vec3(1.5, yr + 1.03, 1.2), vec3(2.4, 0.08, 2.2), 0.0, TRIM);
    // aerials: a lattice mast with yards, whips, a drum, a turning vane, the lamp for the night
    let m = vec3(-2.6, yr, 1.8); for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (0.0, 1.0)] { k.beam(m + vec3(sx * 0.32, 0.0, sz * 0.3), m + vec3(sx * 0.09, 4.6, sz * 0.09), 0.055, 0.055, 0.0, GALV) }
    if k.lod < 2 { let w = |y: f32| 0.32 - 0.05 * y; for i in 0..7 { let (a, b) = (i as f32 * 0.62, (i + 1) as f32 * 0.62); let sg = if i % 2 == 0 { 1.0 } else { -1.0 }; k.beam(m + vec3(-sg * w(a), a, -w(a)), m + vec3(sg * w(b), b, -w(b)), 0.03, 0.03, 0.0, GALV); k.beam(m + vec3(-w(a), a, -w(a)), m + vec3(0.0, b, w(b)), 0.03, 0.03, 0.0, GALV) } }
    for (h, l) in [(3.3f32, 1.5f32), (4.0, 1.1), (4.5, 0.7)] { k.beam(m + vec3(-l, h, 0.0), m + vec3(l, h, 0.0), 0.05, 0.05, 0.0, GALV); for sx in [-1.0f32, 1.0] { k.beam(m + vec3(sx * l, h - 0.35, 0.0), m + vec3(sx * l, h + 0.35, 0.0), 0.04, 0.04, 0.0, GALV) } } k.beam(m + vec3(0.0, 4.5, 0.0), m + vec3(0.0, 6.4, 0.0), 0.06, 0.06, 0.0, GALV);
    for (x, z, h) in [(4.4f32, 4.4f32, 3.4f32), (4.4, -4.4, 2.6), (-4.4, 4.4, 2.2), (0.6, 4.5, 3.0)] { k.c(vec3(x, yr, z), 0.09, 0.07, 0.28, 8, 0.0, TRIM); k.beam(vec3(x, yr + 0.25, z), vec3(x, yr + h, z), 0.05, 0.05, 0.0, PALE) }
    k.c(vec3(-4.0, yr, -3.8), 0.07, 0.07, 1.1, 8, 0.0, GALV); k.at(t(-4.0, yr + 1.25, -3.8) * ry(0.5) * rx(-PI * 0.5 + 0.12), |k| { k.lathe(vec3(0.0, -0.2, 0.0), &[(0.0, 0.0), (0.35, 0.06), (0.62, 0.24), (0.66, 0.42), (0.62, 0.42), (0.35, 0.12), (0.0, 0.08)], 18, PALE); k.rod(vec3(0.0, -0.12, 0.0), vec3(0.0, 0.5, 0.0), 0.03, 5, DARK) });
    k.c(vec3(1.5, yr + 1.07, 1.2), 0.2, 0.2, 0.18, 12, 0.0, TRIM); k.c(vec3(1.5, yr + 1.25, 1.2), 0.17, 0.15, 0.34, 12, 0.0, s(Mat::Emissive, 0xF0B050).glow(60)); k.c(vec3(1.5, yr + 1.59, 1.2), 0.2, 0.08, 0.1, 12, 0.0, TRIM); k.c(m + vec3(0.0, 6.4, 0.0), 0.08, 0.06, 0.16, 8, 0.0, TAIL);
    k.rod(vec3(3.2, yr, -0.8), vec3(3.2, yr + 1.5, -0.8), 0.03, 5, GALV); for i in 0..3 { let a = i as f32 * TAU / 3.0; let q = vec3(3.2 + a.cos() * 0.24, yr + 1.5, -0.8 + a.sin() * 0.24); k.rod(vec3(3.2, yr + 1.5, -0.8), q, 0.012, 4, GALV); if k.lod < 2 { k.ball(q, 0.07, 6, DARK) } }
    for sx in [-1.0f32, 1.0] { k.at(t(sx * 4.9, yr - 0.45, -4.9) * ry(sx * -0.5) * rx(-0.6), |k| { k.b(Vec3::ZERO, vec3(0.5, 0.34, 0.26), 0.02, TRIM); k.b(vec3(0.0, 0.0, -0.14), vec3(0.42, 0.26, 0.03), 0.0, LAMP) }) }
    // desk along the front glass: slanted panels with dials, a round screen, chairs; charts at the side; a mug on the rail outside
    block(k, vec3(1.4, 0.45, -3.3), vec3(3.8, 0.9, 0.7), PLATE); k.br(vec3(1.4, 0.98, -3.25), vec3(3.8, 0.06, 0.66), 0.0, Quat::from_rotation_x(-0.16), PLATE_D); block(k, vec3(-3.35, 0.45, 0.4), vec3(0.7, 0.9, 3.4), PLATE);
    if k.lod < 2 { for i in 0..5 { let x = -0.2 + i as f32 * 0.8; let q = Quat::from_rotation_x(-0.45); k.br(vec3(x, 1.16, -3.45), vec3(0.7, 0.34, 0.1), 0.0, q, TRIM); k.br(vec3(x, 1.17, -3.395), vec3(0.56, 0.22, 0.02), 0.0, q, if i == 2 { s(Mat::Emissive, 0x9ED8A0).glow(45) } else { PLATE }); if k.hi() { for q in 0..3 { k.c(vec3(x - 0.2 + q as f32 * 0.2, 1.03, -3.05), 0.03, 0.025, 0.04, 8, 0.0, [RED, YELLOW, PALE][q]) } } }
        for (x, z) in [(1.0f32, -2.4f32), (2.5, -2.4)] { k.c(vec3(x, 0.0, z), 0.24, 0.2, 0.05, 10, 0.0, TRIM); k.c(vec3(x, 0.05, z), 0.03, 0.03, 0.42, 6, 0.0, GALV); k.b(vec3(x, 0.5, z), vec3(0.44, 0.08, 0.42), 0.02, DARK); k.b(vec3(x, 0.82, z + 0.22), vec3(0.4, 0.36, 0.06), 0.02, DARK) } k.b(vec3(-3.35, 0.92, 0.2), vec3(0.6, 0.02, 1.2), 0.0, PILLOW); k.b(vec3(-3.4, 1.05, 1.5), vec3(0.3, 0.3, 0.4), 0.03, TRIM); k.c(vec3(0.0, PANE.1 - 0.02, 0.0), 0.3, 0.3, 0.08, 14, 0.0, LAMP) }
    k.c(vec3(0.8, 1.05, -e + 0.1), 0.05, 0.05, 0.1, 8, 0.0, RED);
}

// ---- the gate ----
/// Barrier: post with the bearing, arm from the short end with its weight to the tip. `up` = angle over the ground. Frame: foot at the origin, the arm reaches to +X.
fn boom(k: &mut K, len: f32, up: f32, sign: bool) {
    k.b(vec3(0.0, 0.08, 0.0), vec3(0.75, 0.2, 0.75), 0.0, BASE); for z in [-0.17f32, 0.17] { k.b(vec3(0.0, 0.68, z), vec3(0.3, 1.1, 0.09), 0.0, PLATE_D) } k.at(t(0.0, 1.05, 0.0) * rx(PI * 0.5), |k| k.c(vec3(0.0, -0.26, 0.0), 0.09, 0.09, 0.52, 10, 0.0, GALV)); k.sb(vec3(0.0, 0.62, 0.0), vec3(0.5, 1.24, 0.5));
    k.at(t(0.0, 1.05, 0.0) * rz(up), |k| { keep(k, 2.0, |k| {
        k.b(vec3(-0.42, 0.0, 0.0), vec3(0.84, 0.14, 0.12), 0.0, TRIM); k.b(vec3(-0.72, -0.08, 0.0), vec3(0.44, 0.5, 0.34), 0.03, DARK); hazard(k, vec3(-0.94, 0.1, -0.19), vec3(-0.5, 0.1, -0.19), 0.12);
        let n = 7; let w = len / n as f32; for i in 0..n { k.b(vec3(w * (i as f32 + 0.5), 0.0, 0.0), vec3(w, 0.17 - 0.012 * i as f32, 0.09), 0.0, if i % 2 == 0 { RED } else { PALE }) } if k.lod < 2 { for (a, b) in [(vec3(-0.66, 0.17, 0.0), vec3(0.0, 0.42, 0.0)), (vec3(0.0, 0.42, 0.0), vec3(len * 0.72, 0.07, 0.0))] { k.rod(a, b, 0.012, 4, GALV) } k.b(vec3(0.0, 0.22, 0.0), vec3(0.06, 0.42, 0.06), 0.0, TRIM); k.ball(vec3(len * 0.96, 0.12, 0.0), 0.06, 8, TAIL) }
        if sign { k.b(vec3(len * 0.52, -0.02, -0.08), vec3(1.25, 0.5, 0.03), 0.0, PALE); sten(k, t(len * 0.52, -0.02, -0.095), "HALT", 0.32, STENCIL_D); if k.lod < 2 { for i in 0..9 { let x = 0.5 + i as f32 * (len - 0.8) / 8.0; k.b(vec3(x, -0.36, 0.0), vec3(0.03, 0.62, 0.03), 0.0, PALE) } k.b(vec3(len * 0.5 + 0.05, -0.68, 0.0), vec3(len - 0.7, 0.04, 0.04), 0.0, RED) } }
        }); k.sb(vec3(len * 0.5, if sign { -0.25 } else { 0.0 }, 0.0), vec3(len, if sign { 0.7 } else { 0.18 }, 0.12)); k.sb(vec3(-0.6, -0.05, 0.0), vec3(0.7, 0.5, 0.34)) })
}
/// Main gate. The hut stands at the origin, its serving window looks at the road (+X, middle at x = 5.7, 6.8 m wide). Barrier one lies across the lane beside the hut, barrier two over the other lane is up,
/// so a car can pass; people walk round its foot. The door of the hut is at the back.
fn guard_post(k: &mut K) {
    let (e, h) = (1.3f32, 2.5f32); for j in 0..4 { let g: [Gap; 1] = [if j == 2 { (-0.5, 0.5, -0.3, 2.1) } else { (-0.95, 0.95, 1.0, 2.05) }]; k.at(quarter(j) * t(0.0, 0.0, -e + 0.06), |k| { wall(k, -e, e, h, 0.12, &g, -1.0, BOARD, BOARD_IN); let z = -0.06; band(k, -e - 0.033, e + 0.033, -0.3, 0.34, z, 0.07, &g, BASE_D); for x in [-e + 0.04, e - 0.04] { k.b(vec3(x, h * 0.5, z), vec3(0.12, h, 0.06), 0.0, TRIM_W) }
            let q = g[0]; let xm = (q.0 + q.1) * 0.5; for x in [q.0, q.1] { k.b(vec3(x, (q.2.max(0.0) + q.3) * 0.5, z), vec3(0.09, q.3 - q.2.max(0.0), 0.1), 0.0, TRIM_W) } k.b(vec3(xm, q.3, z), vec3(q.1 - q.0 + 0.1, 0.1, 0.1), 0.0, TRIM_W);
            if j != 2 { k.b(vec3(xm, q.2, z - 0.08), vec3(2.05, 0.06, 0.3), 0.0, DECK); let sq = Quat::from_rotation_x(0.16); k.br(vec3(xm, q.3 + 0.13, z - 0.42), vec3(1.86, 0.05, 0.8), 0.0, sq, PLATE_D); for x in [-0.7f32, 0.7] { k.br(vec3(xm + x, q.3 + 0.17, z - 0.42), vec3(0.09, 0.05, 0.78), 0.0, sq, TRIM); k.beam(vec3(xm + x * 1.24, q.3 - 0.35, z - 0.04), vec3(xm + x * 1.24, q.3 + 0.16, z - 0.72), 0.03, 0.03, 0.0, GALV) } for x in [-0.32f32, 0.32] { k.b(vec3(x, (q.2 + q.3) * 0.5, z + 0.03), vec3(0.045, q.3 - q.2, 0.045), 0.0, TRIM_W) } } }) }
    k.b(vec3(0.0, -0.1, 0.0), vec3(2.6, 0.28, 2.6), 0.0, BASE); k.sb(vec3(0.0, -0.1, 0.0), vec3(2.6, 0.28, 2.6)); block(k, vec3(0.0, h + 0.1, 0.0), vec3(3.5, 0.2, 3.5), TRIM); k.b(vec3(0.0, h + 0.24, 0.0), vec3(3.1, 0.1, 3.1), 0.0, SHEET); k.b(vec3(0.0, h - 0.01, 0.0), vec3(3.2, 0.03, 3.2), 0.0, BOARD_IN);
    k.b(vec3(0.0, h + 0.58, -1.5), vec3(2.5, 0.62, 0.07), 0.0, TRIM); for x in [-0.9f32, 0.9] { k.b(vec3(x, h + 0.4, -1.42), vec3(0.07, 0.7, 0.07), 0.0, TRIM) } sten(k, t(0.0, h + 0.58, -1.54), "GATE", 0.44, STENCIL); sten(k, t(0.0, h + 0.58, -1.46) * ry(PI), "GATE", 0.44, STENCIL);
    // inside: desk under the front window with its lamp on, papers, telephone, stool, keys on the wall; on the roof a lamp to turn
    k.b(vec3(0.0, 0.92, -0.92), vec3(2.3, 0.06, 0.5), 0.0, DECK); for x in [-1.05f32, 1.05] { k.b(vec3(x, 0.45, -0.9), vec3(0.06, 0.9, 0.4), 0.0, DECK_D) } k.sb(vec3(0.0, 0.85, -0.95), vec3(2.3, 0.2, 0.46));
    if k.lod < 2 { k.c(vec3(-0.7, 0.95, -0.95), 0.1, 0.09, 0.03, 10, 0.0, TRIM); k.pipe(&[vec3(-0.7, 0.97, -0.95), vec3(-0.7, 1.32, -0.95), vec3(-0.5, 1.4, -0.92)], 0.08, 0.014, 5, GALV); k.c(vec3(-0.45, 1.29, -0.92), 0.15, 0.05, 0.12, 12, 0.0, PLATE_D); k.c(vec3(-0.45, 1.265, -0.92), 0.11, 0.11, 0.03, 10, 0.0, LAMP); k.b(vec3(-0.2, 0.955, -0.92), vec3(0.42, 0.012, 0.3), 0.0, s(Mat::Emissive, 0xF2E2B8).glow(18)); k.b(vec3(0.55, 1.0, -0.95), vec3(0.24, 0.12, 0.2), 0.02, DARK); k.b(vec3(0.55, 1.08, -0.95), vec3(0.28, 0.05, 0.06), 0.015, DARK); k.c(vec3(0.1, 0.0, -0.3), 0.17, 0.17, 0.06, 10, 0.0, TRIM); k.c(vec3(0.1, 0.05, -0.3), 0.04, 0.04, 0.5, 6, 0.0, TRIM); k.c(vec3(0.1, 0.55, -0.3), 0.19, 0.19, 0.07, 12, 0.0, DECK);
        k.b(vec3(0.85, 1.55, 1.15), vec3(0.6, 0.5, 0.04), 0.0, DECK_D); for i in 0..8 { k.b(vec3(0.65 + (i % 4) as f32 * 0.13, 1.66 - (i / 4) as f32 * 0.22, 1.11), vec3(0.03, 0.1, 0.02), 0.0, if i % 3 == 0 { YELLOW } else { GALV }) } k.c(vec3(0.0, h - 0.08, 0.0), 0.16, 0.16, 0.05, 12, 0.0, LAMP) }
    k.c(vec3(0.95, h + 0.29, 0.7), 0.06, 0.06, 0.4, 8, 0.0, TRIM); k.at(t(0.95, h + 0.84, 0.7) * ry(0.5) * rx(-PI * 0.5 - 0.15), |k| { k.c(vec3(0.0, -0.2, 0.0), 0.2, 0.26, 0.42, 14, 0.02, PLATE_D); k.c(vec3(0.0, 0.215, 0.0), 0.22, 0.22, 0.02, 14, 0.0, LAMP) }); k.rod(vec3(-1.2, h + 0.2, 1.2), vec3(-1.2, h + 2.7, 1.2), 0.02, 5, PALE);
    k.at(t(2.15, 0.0, -0.32), |k| boom(k, 3.55, 0.0, true)); k.at(t(9.65, 0.0, -0.32) * Mat4::from_scale(vec3(-1.0, 1.0, 1.0)), |k| boom(k, 3.55, 1.1, false));
}
/// Concrete block for the bend behind the gate, 2.4 m, black and yellow along the top and in slanting bars on both faces.
fn gate_block(k: &mut K) {
    let p = [vec2(-0.36, -0.1), vec2(0.36, -0.1), vec2(0.36, 0.16), vec2(0.17, 0.36), vec2(0.12, 0.95), vec2(-0.12, 0.95), vec2(-0.17, 0.36), vec2(-0.36, 0.16)]; k.ex(&p, 2.4, 0.03, ry(PI * 0.5), s(Mat::Concrete, 0xBBB8A8)); hazard(k, vec3(-1.15, 0.965, 0.0), vec3(1.15, 0.965, 0.0), 0.05);
    for o in [-1.0f32, 1.0] { k.at(t(0.0, 0.66, o * 0.147) * rx(o * -0.085), |k| for i in 0..7 { let x = -0.98 + i as f32 * 0.327; let q = [vec3(x - 0.16, -0.17, 0.0), vec3(x, -0.17, 0.0), vec3(x + 0.16, 0.17, 0.0), vec3(x, 0.17, 0.0)]; k.put(slab(q, 0.02), if i % 2 == 0 { YELLOW } else { DARK }) }) }
    for x in [-0.7f32, 0.7] { k.pipe(&[vec3(x - 0.12, 0.93, 0.0), vec3(x - 0.12, 1.08, 0.0), vec3(x + 0.12, 1.08, 0.0), vec3(x + 0.12, 0.93, 0.0)], 0.05, 0.02, 6, TRIM) } k.sb(vec3(0.0, 0.1, 0.0), vec3(2.4, 0.46, 0.7)); k.sb(vec3(0.0, 0.64, 0.0), vec3(2.4, 0.64, 0.34));
}
/// Floodlight mast, 9 m: lattice on a concrete foot, ladder, a railed stand under two rows of lamps that look forward (-Z).
fn flood_mast(k: &mut K) {
    let (w, h) = (0.36f32, 8.2f32); let r = |y: f32| w * (1.0 - 0.4 * y / h); for (x, z) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] { k.beam(vec3(x * w, -0.3, z * w), vec3(x * r(h), h, z * r(h)), 0.08, 0.08, 0.0, PLATE_D) } k.b(vec3(0.0, 0.05, 0.0), vec3(1.2, 0.4, 1.2), 0.03, BASE);
    let n = if k.lod == 2 { 4 } else { 9 }; for i in 0..n { let (y0, y1) = (0.25 + i as f32 * (h - 0.25) / n as f32, 0.25 + (i + 1) as f32 * (h - 0.25) / n as f32); let s0 = if i % 2 == 0 { 1.0 } else { -1.0 }; for j in 0..4 { k.at(quarter(j), |k| { k.beam(vec3(-s0 * r(y0), y0, -r(y0)), vec3(s0 * r(y1), y1, -r(y1)), 0.04, 0.04, 0.0, PLATE_D); if k.hi() { k.b(vec3(0.0, y1, -r(y1)), vec3(r(y1) * 2.0, 0.04, 0.04), 0.0, PLATE_D) } }) } }
    if k.lod < 2 { for x in [-0.16f32, 0.16] { k.beam(vec3(x, 0.3, w + 0.1), vec3(x, h, r(h) + 0.1), 0.035, 0.035, 0.0, YELLOW) } if k.hi() { for i in 0..26 { let y = 0.5 + i as f32 * 0.3; k.b(vec3(0.0, y, r(y) + 0.1), vec3(0.32, 0.025, 0.025), 0.0, YELLOW) } } k.b(vec3(0.45, 1.3, -0.1), vec3(0.24, 0.6, 0.4), 0.02, PLATE); k.rod(vec3(0.36, 1.6, 0.0), vec3(0.24, h, 0.0), 0.02, 4, DARK) }
    k.b(vec3(0.0, h, 0.1), vec3(2.9, 0.08, 1.1), 0.0, GRATE); for (a, b) in [(vec3(-1.4, h, 0.62), vec3(1.4, h, 0.62)), (vec3(-1.4, h, -0.4), vec3(-1.4, h, 0.62)), (vec3(1.4, h, -0.4), vec3(1.4, h, 0.62))] { for y in [0.5f32, 0.95] { k.beam(a + Vec3::Y * y, b + Vec3::Y * y, 0.04, 0.04, 0.0, PLATE_D) } k.b(b + Vec3::Y * 0.48, vec3(0.045, 0.96, 0.045), 0.0, PLATE_D) }
    keep(k, 2.0, |k| { for x in [-1.45f32, 1.45] { k.b(vec3(x, h + 0.85, -0.42), vec3(0.08, 1.7, 0.08), 0.0, TRIM) } for y in [h + 0.55, h + 1.35] { k.b(vec3(0.0, y, -0.4), vec3(3.0, 0.08, 0.08), 0.0, TRIM); for i in 0..3 { let x = -0.96 + i as f32 * 0.96; k.at(t(x, y + 0.04, -0.58) * rx(-0.42), |k| { k.b(vec3(0.0, 0.0, 0.03), vec3(0.76, 0.56, 0.16), 0.03, TRIM); k.b(vec3(0.0, 0.0, -0.06), vec3(0.64, 0.44, 0.03), 0.0, LAMP); if k.hi() { k.b(vec3(0.0, 0.3, -0.14), vec3(0.76, 0.03, 0.2), 0.0, TRIM); for j in 0..4 { k.b(vec3(-0.27 + j as f32 * 0.18, 0.0, 0.15), vec3(0.03, 0.4, 0.1), 0.0, PLATE_D) } } }) } }
    }); k.sb(vec3(0.0, h * 0.5, 0.0), vec3(0.62, h, 0.62)); k.sb(vec3(0.0, h, 0.1), vec3(2.9, 0.1, 1.1)); k.sb(vec3(0.0, h + 0.95, -0.5), vec3(3.0, 1.5, 0.3));
}

// ---- the small houses ----
/// Armoury, 10 x 10 m, concrete: doors front and left (-X), barred slits, racks, a stair outside at the back and a hatch in the roof.
fn armoury(k: &mut K) {
    let (e, h) = (5.0f32, 3.4f32); let conc = s(Mat::Concrete, 0xB4B4A4); let inn = s(Mat::Plaster, 0xC2C6B0);
    for j in 0..4 { let door: [Gap; 1] = [(-0.8, 0.8, -0.3, 2.4)]; let slit: [Gap; 2] = [(-3.6, -2.4, 2.3, 2.9), (2.4, 3.6, 2.3, 2.9)]; let g: &[Gap] = if j < 2 { &door } else { &slit }; k.at(quarter(j) * t(0.0, 0.0, -e + 0.2), |k| {
        wall(k, -e, e, h, 0.4, g, -1.0, conc, inn); band(k, -e - 0.04, e + 0.04, -0.3, 1.0, -0.2, 0.08, g, PLATE); band(k, -e, e, h - 0.42, h - 0.3, -0.2, 0.08, g, TRIM); for x in [-4.72f32, -2.0, 2.0, 4.72] { let m = slab([vec3(x, -0.2, -0.2), vec3(x, h - 0.1, -0.2), vec3(x, h - 0.1, -0.36), vec3(x, -0.2, -0.62)], 0.5); k.put(m, BASE_D) }
        if j < 2 { for sx in [-1.0f32, 1.0] { hazard(k, vec3(sx * 0.93, 0.0, -0.26), vec3(sx * 0.93, 2.5, -0.26), 0.18) } hazard(k, vec3(-1.02, 2.5, -0.26), vec3(1.02, 2.5, -0.26), 0.18); lamp(k, vec3(0.0, 2.82, -0.2), -1.0);
            k.at(t(0.92, 1.2, -0.3) * ry(0.35), |k| { k.b(vec3(0.76, 0.0, 0.0), vec3(1.5, 2.36, 0.12), 0.02, PLATE_D); if k.lod < 2 { for y in [-0.85f32, 0.0, 0.85] { k.b(vec3(0.76, y, -0.07), vec3(1.4, 0.12, 0.04), 0.0, TRIM) } k.at(t(0.76, 0.42, -0.1) * rx(PI * 0.5), |k| k.ring(Vec3::ZERO, 0.17, 0.022, 16, GALV)) } }); k.b(vec3(0.0, 0.0, -0.6), vec3(2.2, 0.07, 0.9), 0.0, BASE) }
        else { for g in &slit { k.b(vec3((g.0 + g.1) * 0.5, 2.26, -0.24), vec3(1.4, 0.1, 0.2), 0.0, TRIM); k.b(vec3((g.0 + g.1) * 0.5, 2.94, -0.24), vec3(1.4, 0.1, 0.2), 0.0, TRIM); if k.lod < 2 { for i in 0..5 { k.b(vec3(g.0 + 0.12 + i as f32 * 0.24, 2.6, -0.12), vec3(0.04, 0.6, 0.04), 0.0, DARK) } } } } }) }
    sten(k, t(-3.35, 2.1, -e), "ARMS", 0.44, STENCIL_D); sten(k, t(3.4, 2.05, -e), "5", 1.2, STENCIL_D); sten(k, t(-e, 2.05, -3.4) * ry(PI * 0.5), "5", 1.2, STENCIL_D); sten(k, t(e, 1.65, 0.0) * ry(-PI * 0.5), "5", 1.5, STENCIL_D); sten(k, t(0.0, 1.65, e) * ry(PI), "5", 1.5, STENCIL_D);
    block(k, vec3(0.0, -0.05, 0.0), vec3(10.0, 0.14, 10.0), BASE_D); for (x0, x1, z0, z1) in [(-5.2f32, 1.6f32, -5.2f32, 5.2f32), (3.2, 5.2, -5.2, 5.2), (1.6, 3.2, -5.2, 1.0), (1.6, 3.2, 2.6, 5.2)] { block(k, vec3((x0 + x1) * 0.5, h + 0.12, (z0 + z1) * 0.5), vec3(x1 - x0, 0.24, z1 - z0), BASE) }
    for (c, q) in [(vec3(0.0, h + 0.55, -5.1), vec3(10.4, 0.7, 0.2)), (vec3(-5.1, h + 0.55, 0.0), vec3(0.2, 0.7, 10.4)), (vec3(5.1, h + 0.55, 0.0), vec3(0.2, 0.7, 10.4)), (vec3(-1.4, h + 0.55, 5.1), vec3(7.6, 0.7, 0.2))] { block(k, c, q, conc); k.b(c + vec3(0.0, 0.38, 0.0), q * vec3(1.0, 0.1, 1.0) + vec3(0.08, 0.0, 0.08), 0.0, TRIM) }
    let no = stencil("5", 3.4).transform(t(-1.7, h + 0.27, 0.0) * lying()); k.put(no, STENCIL);
    k.br(vec3(2.4, 4.3, 0.62), vec3(1.7, 0.08, 1.5), 0.0, Quat::from_rotation_x(1.2), PLATE_D); for (c, q) in [(vec3(2.4, h + 0.3, 2.65), vec3(1.8, 0.14, 0.1)), (vec3(1.55, h + 0.3, 1.8), vec3(0.1, 0.14, 1.7)), (vec3(3.25, h + 0.3, 1.8), vec3(0.1, 0.14, 1.7))] { k.b(c, q, 0.0, YELLOW) } if k.lod < 2 { for (x, z) in [(3.9f32, -3.6f32), (-3.9, 3.6)] { k.c(vec3(x, h + 0.2, z), 0.16, 0.16, 0.6, 10, 0.0, PLATE); k.c(vec3(x, h + 0.8, z), 0.32, 0.1, 0.18, 10, 0.0, TRIM) } }
    flight(k, vec3(-3.6, 0.0, 5.9), vec3(2.6, h + 0.2, 5.9), 1.3, GRATE, 1); block(k, vec3(3.6, h + 0.14, 5.9), vec3(2.2, 0.16, 1.4), GRATE); for (x, z) in [(4.55f32, 6.5f32), (2.75, 6.5)] { k.b(vec3(x, 1.7, z), vec3(0.12, 3.5, 0.12), 0.0, TRIM) } for (a, b) in [(vec3(2.6, h + 0.2, 6.55), vec3(4.65, h + 0.2, 6.55)), (vec3(4.65, h + 0.2, 5.25), vec3(4.65, h + 0.2, 6.55))] { for y in [0.52f32, 1.02] { k.beam(a + Vec3::Y * y, b + Vec3::Y * y, 0.05, 0.05, 0.0, YELLOW) } k.b(b + Vec3::Y * 0.5, vec3(0.05, 1.0, 0.05), 0.0, YELLOW) }
    // racks: uprights, three shelves, long cases with their numbers, a counter by the hatch
    for (n, (x, z)) in [(-2.6f32, 0.8f32), (0.2, -1.6), (0.2, 2.6)].into_iter().enumerate() { for sx in [-0.97f32, 0.97] { for z1 in [-0.22f32, 0.22] { k.b(vec3(x + sx, 1.0, z + z1), vec3(0.06, 2.0, 0.06), 0.0, TRIM) } } for (i, y) in [0.25f32, 0.95, 1.65].into_iter().enumerate() { k.b(vec3(x, y, z), vec3(1.9, 0.05, 0.5), 0.0, TRIM); if k.lod < 2 { for j in 0..2 { let c = vec3(x - 0.46 + j as f32 * 0.92, y + 0.17, z); k.b(c, vec3(0.82, 0.28, 0.4), 0.02, if (i + j + n) % 3 == 0 { DECK } else { PLATE }); if k.hi() { for q in [-0.28f32, 0.28] { k.b(c + vec3(q, 0.0, 0.0), vec3(0.05, 0.3, 0.42), 0.0, TRIM) } sten(k, Mat4::from_translation(c - Vec3::Z * 0.2), ["17", "42", "08"][(i + n) % 3], 0.13, STENCIL) } } } } k.sb(vec3(x, 1.0, z), vec3(2.0, 2.0, 0.5)) }
    block(k, vec3(2.4, 0.55, 1.8), vec3(1.2, 1.1, 1.2), PLATE); if k.hi() { for z in [1.4f32, 2.2] { k.b(vec3(2.4, 0.55, z), vec3(1.24, 1.12, 0.08), 0.0, TRIM) } }
}
/// Radar: a square hut with doors front and back, a stair on the right side up to its roof, on a post the curved lattice that listens.
fn radar(k: &mut K) {
    let (e, h) = (2.6f32, 3.0f32); let conc = s(Mat::Concrete, 0xB4B4A4); for j in 0..4 { let g: &[Gap] = if j % 2 == 0 { &[(-0.7, 0.7, -0.6, 2.3)] } else { &[(-1.4, 1.4, 1.1, 2.2)] }; k.at(quarter(j) * t(0.0, 0.0, -e + 0.15), |k| { wall(k, -e, e, h, 0.3, g, -1.0, conc, BOARD_IN); band(k, -e - 0.03, e + 0.03, -0.3, 0.9, -0.15, 0.07, g, PLATE); if j % 2 == 0 { doorway(k, g[0], -0.15, -1.0, PLATE_D, false) } else if j == 1 { window(k, g[0], -0.15, -1.0, TRIM) } }) }
    block(k, vec3(0.0, -0.05, 0.0), vec3(5.2, 0.14, 5.2), BASE_D); block(k, vec3(0.0, h + 0.1, 0.0), vec3(5.6, 0.2, 5.6), PLATE_D); flight(k, vec3(3.4, 0.0, 3.0), vec3(3.4, h + 0.15, -1.6), 1.2, GRATE, 2); k.sb(vec3(3.3, h + 0.1, -2.2), vec3(1.4, 0.2, 1.2)); k.b(vec3(3.41, h + 0.095, -2.2), vec3(1.2, 0.19, 1.2), 0.0, GRATE); k.b(vec3(3.85, 1.5, -2.6), vec3(0.12, 3.0, 0.12), 0.0, TRIM);
    // inside: two cabinets with lamps
    block(k, vec3(1.95, 0.9, -1.2), vec3(0.6, 1.8, 1.2), PLATE); if k.lod < 2 { k.b(vec3(1.64, 1.35, -1.2), vec3(0.02, 0.5, 0.9), 0.0, TRIM); k.at(t(1.62, 1.35, -1.2) * rz(PI * 0.5), |k| k.c(Vec3::ZERO, 0.17, 0.17, 0.02, 16, 0.0, s(Mat::Emissive, 0x9ED8A0).glow(45))); for i in 0..5 { k.b(vec3(1.64, 0.9, -1.55 + i as f32 * 0.17), vec3(0.03, 0.05, 0.05), 0.0, if i % 2 == 0 { YELLOW } else { RED }) } }
    // post with its turning head, the drum of the motor, cable down to the hut
    let c = vec3(-0.6, 7.3, 0.0); for j in 0..4 { let a = (j as f32 + 0.5) * PI * 0.5; let d = vec3(a.cos(), 0.0, a.sin()); k.beam(vec3(-0.6, h + 0.2, 0.0) + d * 0.95, vec3(-0.6, 5.2, 0.0) + d * 0.2, 0.1, 0.1, 0.0, TRIM) } k.c(vec3(-0.6, h + 0.2, 0.0), 0.3, 0.24, 2.2, 14, 0.0, PLATE); k.c(vec3(-0.6, 5.35, 0.0), 0.52, 0.52, 0.34, 18, 0.03, PLATE_D); k.c(vec3(-0.6, 5.69, 0.0), 0.3, 0.2, 0.3, 14, 0.0, PLATE); k.sc(vec3(-0.6, h + 0.2, 0.0), 0.4, 2.6);
    k.pipe(&[vec3(-0.32, 5.2, 0.0), vec3(-0.3, h + 0.3, 0.1), vec3(1.2, h + 0.26, 0.3), vec3(1.9, h + 0.26, 0.4)], 0.2, 0.04, 6, DARK);
    // the ear: curved both ways, open lattice, its corners cut round; behind it a back of girders, before it the horn on two arms
    let half = |v: f32| 3.05 * (1.0 - (v / 1.95).powi(4)).sqrt(); let f = |x: f32, v: f32| c + vec3(x, v, -0.085 * x * x - 0.15 * v * v + 0.35); let (rows, cols, seg) = match k.lod { 0 => (11, 15, 8), 1 => (7, 9, 5), _ => (5, 5, 3) }; let w = [0.035f32, 0.05, 0.08][k.lod.min(2) as usize]; let vh = 1.5f32;
    keep(k, 0.6, |k| {
    for i in 0..rows { let v = -vh + vh * 2.0 * i as f32 / (rows - 1) as f32; let edge = i == 0 || i == rows - 1; let xs = lin(-half(v), half(v), seg); for q in xs.windows(2) { k.beam(f(q[0], v), f(q[1], v), if edge { 0.1 } else { w }, if edge { 0.1 } else { w }, 0.0, PALE) } }
    for i in 0..cols { let x = -2.9 + 5.8 * i as f32 / (cols - 1) as f32; let mut vm = vh; while vm > 0.2 && half(vm) < x.abs() { vm -= 0.05 } let vs = lin(-vm, vm, seg.min(5)); for q in vs.windows(2) { k.beam(f(x, q[0]), f(x, q[1]), w, w, 0.0, PALE) } } for sx in [-1.0f32, 1.0] { let vs = lin(-vh, vh, seg); for q in vs.windows(2) { k.beam(f(sx * half(q[0]), q[0]), f(sx * half(q[1]), q[1]), 0.1, 0.1, 0.0, PALE) } }
    });
    for y in [-0.7f32, 0.7] { k.beam(c + vec3(-2.2, y, 0.42), c + vec3(2.2, y, 0.42), 0.1, 0.1, 0.0, PLATE_D); for x in [-2.0f32, -0.7, 0.7, 2.0] { k.beam(c + vec3(x, y, 0.42), f(x, y), 0.07, 0.07, 0.0, PLATE_D) } k.beam(c + vec3(0.0, -1.35, 0.1), c + vec3(0.0, y, 0.42), 0.14, 0.14, 0.0, PLATE_D) } k.beam(c + vec3(-2.0, -0.7, 0.42), c + vec3(0.0, 0.7, 0.42), 0.06, 0.06, 0.0, PLATE_D); k.beam(c + vec3(2.0, -0.7, 0.42), c + vec3(0.0, 0.7, 0.42), 0.06, 0.06, 0.0, PLATE_D);
    for sx in [-1.0f32, 1.0] { k.beam(c + vec3(sx * 0.5, -1.5, 0.05), c + vec3(sx * 0.12, -0.25, -2.1), 0.07, 0.07, 0.0, PLATE_D) } k.b(c + vec3(0.0, -0.1, -2.1), vec3(0.7, 0.34, 0.3), 0.03, PLATE_D); k.b(c + vec3(0.0, -0.1, -1.93), vec3(0.56, 0.22, 0.06), 0.0, YELLOW); k.b(c + vec3(0.0, -0.75, 1.0), vec3(0.8, 0.5, 0.5), 0.03, TRIM); k.beam(c + vec3(0.0, -0.75, 0.42), c + vec3(0.0, -0.75, 1.0), 0.14, 0.14, 0.0, PLATE_D); k.sb(c, vec3(6.0, 3.0, 0.3)); k.c(c + vec3(0.0, 1.52, 0.35), 0.07, 0.05, 0.16, 8, 0.0, TAIL);
    for m in [t(-2.03, 1.7, -e), t(2.03, 1.7, e) * ry(PI)] { sten(k, m, "7", 1.0, STENCIL_D) }
}
/// Watchtower, 5.95 m in all because two of them stand beside the runway: platform at 3.4 m under a roof, stairs in two flights, way in at the front right corner, a searchlight on the parapet.
fn watchtower(k: &mut K) {
    let f = 3.4f32; for (x, z) in [(-1.5f32, -1.5f32), (1.5, -1.5), (-1.5, 1.5), (1.5, 1.5)] { block(k, vec3(x, 2.55, z), vec3(0.2, 6.5, 0.2), TRIM_W); k.b(vec3(x, 0.05, z), vec3(0.5, 0.3, 0.5), 0.0, BASE) } block(k, vec3(0.0, f - 0.1, 0.0), vec3(3.4, 0.2, 3.4), DECK);
    for (a, b) in [(vec3(-1.5, 0.3, -1.5), vec3(1.5, 3.1, -1.5)), (vec3(1.5, 0.3, -1.5), vec3(-1.5, 3.1, -1.5)), (vec3(-1.5, 0.3, 1.5), vec3(-1.5, 3.1, -1.5)), (vec3(-1.5, 0.3, -1.5), vec3(-1.5, 3.1, 1.5))] { k.beam(a, b, 0.07, 0.13, 0.0, TRIM_W) } for z in [-1.5f32, 1.5] { k.b(vec3(0.0, f - 0.3, z), vec3(3.4, 0.2, 0.12), 0.0, TRIM_W); k.b(vec3(z, f - 0.3, 0.0), vec3(0.12, 0.2, 3.4), 0.0, TRIM_W); k.b(vec3(0.0, 5.62, z), vec3(3.2, 0.16, 0.12), 0.0, TRIM_W); k.b(vec3(z, 5.62, 0.0), vec3(0.12, 0.16, 3.2), 0.0, TRIM_W) }
    // parapet of sheet between rails; the opening is where the stair arrives
    for (c, q) in [(vec3(-0.85, f + 0.5, -1.62), vec3(1.7, 1.0, 0.14)), (vec3(-1.62, f + 0.5, 0.0), vec3(0.14, 1.0, 3.4)), (vec3(1.62, f + 0.5, 0.0), vec3(0.14, 1.0, 3.4)), (vec3(0.0, f + 0.5, 1.62), vec3(3.4, 1.0, 0.14))] { k.b(c, vec3(q.x.max(0.05), 0.96, q.z.max(0.05)) * vec3(if q.x < 0.2 { 0.4 } else { 1.0 }, 1.0, if q.z < 0.2 { 0.4 } else { 1.0 }), 0.0, SHEET); k.sb(c, q); for y in [-0.46f32, 0.46] { k.b(c + Vec3::Y * y, vec3(q.x, 0.1, q.z), 0.0, TRIM_W) } }
    // a flat hipped roof with a rim
    let m = { let (e, y0, y1) = (2.15f32, 5.8f32, 5.94f32); let p = [vec3(-e, y0, -e), vec3(e, y0, -e), vec3(e, y0, e), vec3(-e, y0, e)]; let mut m = MeshData::new(); for i in 0..4 { let (a, b, c) = (p[(i + 1) % 4], p[i], vec3(0.0, y1, 0.0)); let n = (b - a).cross(c - a).normalize_or(Vec3::Y); let o = m.verts.len() as u32; for v in [a, b, c] { m.verts.push(Vertex::new(v, n, Vec2::ZERO)) } m.idx.extend([o, o + 1, o + 2]) } m.uv_box() }; k.raw(sprayed(m, Mat::Corrugated, 2.2, 41)); k.b(vec3(0.0, 5.76, 0.0), vec3(4.3, 0.09, 4.3), 0.0, TRIM_W); k.sb(vec3(0.0, 5.85, 0.0), vec3(4.2, 0.14, 4.2));
    flight(k, vec3(-2.6, 0.0, 2.4), vec3(1.6, 1.7, 2.4), 1.1, DECK, 1); block(k, vec3(2.4, 1.62, 2.4), vec3(1.7, 0.16, 1.3), DECK); block(k, vec3(3.1, 0.5, 2.4), vec3(0.2, 2.2, 0.2), TRIM_W); flight(k, vec3(2.4, 1.7, 1.9), vec3(2.4, f, -2.2), 1.1, DECK, 2); block(k, vec3(2.4, f - 0.08, -2.8), vec3(1.4, 0.16, 1.3), DECK); block(k, vec3(0.8, f - 0.08, -2.35), vec3(2.0, 0.16, 1.4), DECK);
    for (x, z) in [(3.0f32, -3.35f32), (1.85, -3.35), (-0.1, -2.95)] { k.b(vec3(x, 1.6, z), vec3(0.13, 3.4, 0.13), 0.0, TRIM_W) } for (a, b) in [(vec3(3.05, f, -3.4), vec3(3.05, f, -2.2)), (vec3(1.8, f, -3.4), vec3(3.05, f, -3.4)), (vec3(-0.15, f, -3.0), vec3(1.7, f, -3.0))] { for y in [0.5f32, 1.0] { k.beam(a + Vec3::Y * y, b + Vec3::Y * y, 0.06, 0.09, 0.0, TRIM_W) } for q in [a, b] { k.b(q + Vec3::Y * 0.5, vec3(0.08, 1.0, 0.08), 0.0, TRIM_W) } }
    // searchlight on a yoke at the left front corner, a stool, a horn under the roof
    k.at(t(-1.2, f + 1.0, -1.3) * ry(0.35), |k| { k.c(vec3(0.0, 0.0, 0.0), 0.07, 0.07, 0.22, 8, 0.0, TRIM); for sx in [-1.0f32, 1.0] { k.b(vec3(sx * 0.32, 0.42, 0.0), vec3(0.05, 0.5, 0.1), 0.0, TRIM) } k.b(vec3(0.0, 0.2, 0.0), vec3(0.68, 0.05, 0.1), 0.0, TRIM); k.at(t(0.0, 0.52, 0.0) * rx(-PI * 0.5 - 0.22), |k| { k.c(vec3(0.0, -0.22, 0.0), 0.2, 0.3, 0.46, 16, 0.03, PLATE_D); k.c(vec3(0.0, 0.235, 0.0), 0.26, 0.26, 0.02, 16, 0.0, LAMP) }) });
    if k.lod < 2 { k.c(vec3(0.6, f, 0.9), 0.17, 0.17, 0.46, 10, 0.0, TIMBER_G); k.beam(vec3(1.0, 5.6, -1.5), vec3(1.0, 5.42, -1.62), 0.05, 0.05, 0.0, TRIM); k.at(t(1.0, 5.4, -1.58) * rx(-PI * 0.5), |k| k.c(vec3(0.0, 0.0, 0.0), 0.05, 0.2, 0.34, 12, 0.0, PLATE)) }
}
/// Fuel store: three tanks with their pipes behind a waist-high wall with two gaps.
fn fuel_store(k: &mut K) {
    let conc = s(Mat::Concrete, 0xB4B4A4); for (z, g, o) in [(-4.9f32, (3.0f32, 5.0f32, -0.3f32, 0.95f32), -1.0f32), (4.9, (-5.0, -3.0, -0.3, 0.95), 1.0)] { k.at(t(0.0, 0.0, z), |k| { wall(k, -7.0, 7.0, 0.95, 0.3, &[g], o, conc, conc); for (a, b) in [(-7.0, g.0), (g.1, 7.0)] { hazard(k, vec3(a, 0.96, 0.0), vec3(b, 0.96, 0.0), 0.05) } }) } for x in [-6.85f32, 6.85] { block(k, vec3(x, 0.33, 0.0), vec3(0.3, 1.25, 9.6), conc) } k.b(vec3(0.0, -0.03, 0.0), vec3(13.6, 0.1, 9.6), 0.0, BASE_D);
    for (i, x) in [-4.0f32, 0.0, 4.0].into_iter().enumerate() { k.at(t(x, 0.0, 0.0), |k| {
        k.c(vec3(0.0, -0.1, 0.0), 1.82, 1.82, 0.22, 24, 0.03, BASE); k.sc(vec3(0.0, 0.0, 0.0), 1.7, 3.2); let paint = s(Mat::MetalPainted, 0x8F9A7C); k.lathe(vec3(0.0, 0.1, 0.0), &[(1.66, 0.0), (1.7, 0.04), (1.7, 2.75), (1.62, 2.9), (1.2, 3.06), (0.6, 3.15), (0.0, 3.17)], 28, paint); for y in [0.95f32, 1.85, 2.72] { k.lathe(vec3(0.0, y, 0.0), &[(1.69, 0.0), (1.74, 0.02), (1.74, 0.08), (1.69, 0.1)], 28, TRIM) }
        // the shell is made of bent plates in three courses: the middle one a tone darker, lapped seams with rivets, staggered, none under the word
        k.lathe(vec3(0.0, 1.05, 0.0), &[(1.7, 0.0), (1.708, 0.01), (1.708, 0.79), (1.7, 0.8)], 28, s(Mat::MetalPainted, 0x86926F));
        for (y0, y1, a0, n) in [(0.16f32, 0.94f32, PI / 6.0, 6), (1.06, 1.84, 0.0, 4), (1.96, 2.71, PI / 6.0, 6)] { for j in 0..n {
            let a = if n == 4 { [0.85f32, PI - 0.85, PI + 0.85, -0.85][j as usize] } else { a0 + j as f32 * PI / 3.0 };
            keep(k, 5.0, |k| k.at(ry(a), |k| { k.b(vec3(0.0, (y0 + y1) * 0.5, -1.708), vec3(0.13, y1 - y0, 0.03), 0.0, PLATE);
                if k.hi() { for m in 0..6 { k.b(vec3(if m % 2 == 0 { -0.035 } else { 0.035 }, y0 + 0.12 + (m / 2) as f32 * (y1 - y0 - 0.24) * 0.5, -1.728), vec3(0.028, 0.028, 0.02), 0.0, TRIM) } } })) } }
        // the word is bent round the belly
        let bend = |m: MeshData, y: f32| tess(m, 0.4).map(|v| { let a = v.pos[0] / 1.72; let q = vec3(-a.sin() * 1.735, v.pos[1] + y, -a.cos() * 1.735); v.pos = q.into(); v.set_n(vec3(q.x, 0.0, q.z).normalize_or(Vec3::Z)) }); let word = bend(stencil(["FUEL 1", "FUEL 2", "FUEL 3"][i], 0.5), 1.45); k.put(word.clone(), STENCIL); k.put(word.ry(PI), STENCIL);
        k.c(vec3(0.5, 3.2, 0.3), 0.3, 0.3, 0.12, 12, 0.0, TRIM); k.c(vec3(-0.5, 3.2, -0.2), 0.08, 0.08, 0.4, 8, 0.0, GALV); k.c(vec3(-0.5, 3.6, -0.2), 0.18, 0.05, 0.12, 8, 0.0, TRIM);
        // ladder on the right, rail round the top, outlet with a hand wheel in front
        if k.lod < 2 { for z in [-0.2f32, 0.2] { k.b(vec3(1.92, 1.75, z), vec3(0.05, 3.4, 0.05), 0.0, YELLOW) } for i in 0..if k.hi() { 10 } else { 5 } { k.b(vec3(1.92, 0.4 + i as f32 * if k.hi() { 0.3 } else { 0.6 }, 0.0), vec3(0.03, 0.03, 0.4), 0.0, YELLOW) } for y in [0.8f32, 1.7, 2.6] { for z in [-0.2f32, 0.2] { k.b(vec3(1.8, y, z), vec3(0.26, 0.05, 0.04), 0.0, TRIM) } } k.at(t(0.0, 3.98, 0.0), |k| k.ring(Vec3::ZERO, 1.5, 0.025, 24, YELLOW)); for j in 0..8 { let a = j as f32 * PI * 0.25 + 0.4; k.b(vec3(a.cos() * 1.5, 3.5, a.sin() * 1.5), vec3(0.04, 0.96, 0.04), 0.0, YELLOW) } } else { keep(k, 1.0, |k| { k.at(t(0.0, 3.98, 0.0), |k| k.ring(Vec3::ZERO, 1.5, 0.03, 10, YELLOW)); for j in 0..4 { let a = j as f32 * PI * 0.5 + 0.4; k.b(vec3(a.cos() * 1.5, 3.5, a.sin() * 1.5), vec3(0.05, 0.96, 0.05), 0.0, YELLOW) } }) }
        k.pipe(&[vec3(0.0, 0.42, -1.6), vec3(0.0, 0.42, -2.6), vec3(0.0, 0.42, -3.1)], 0.1, 0.09, 10, GALV); k.b(vec3(0.0, 0.46, -2.3), vec3(0.26, 0.3, 0.26), 0.03, RED); if k.lod < 2 { k.c(vec3(0.0, 0.6, -2.3), 0.025, 0.025, 0.2, 6, 0.0, GALV); k.ring(vec3(0.0, 0.8, -2.3), 0.15, 0.02, 14, RED); for z in [-1.78f32, -2.1, -2.5, -2.92] { k.at(t(0.0, 0.42, z) * rx(PI * 0.5), |k| k.c(vec3(0.0, -0.02, 0.0), 0.15, 0.15, 0.04, 10, 0.0, PLATE_D)) } } }) }
    k.rod(vec3(-5.2, 0.42, -3.1), vec3(5.0, 0.42, -3.1), 0.11, 10, GALV); for x in [-4.6f32, -2.0, 2.0] { k.b(vec3(x, 0.15, -3.1), vec3(0.2, 0.4, 0.3), 0.0, BASE) } k.sb(vec3(-0.1, 0.3, -3.1), vec3(10.4, 0.5, 0.24)); block(k, vec3(-5.6, 0.75, -3.1), vec3(0.9, 1.5, 0.7), PLATE); if k.lod < 2 { k.at(t(-5.6, 1.1, -3.46) * rx(-PI * 0.5), |k| k.c(Vec3::ZERO, 0.2, 0.2, 0.03, 16, 0.0, PALE)); k.pipe(&[vec3(-5.6, 0.62, -3.44), vec3(-5.6, 0.62, -3.75), vec3(-5.6, 0.62, -4.2)], 0.08, 0.035, 7, GALV) }
    // hose reel beside the pump: a drum between two discs on trestles, crank, hose wound on, nozzle hung on its hook
    k.at(t(-6.1, 0.0, -4.2), |k| { k.sb(vec3(0.0, 0.54, 0.0), vec3(1.0, 1.08, 0.9)); k.b(vec3(0.0, 0.05, 0.0), vec3(0.96, 0.08, 0.84), 0.0, BASE);
        k.at(t(0.0, 0.62, 0.0) * rz(PI * 0.5), |k| { let n = [18u32, 12, 8][k.lod.min(2) as usize]; for y in [-0.3f32, 0.27] { k.c(vec3(0.0, y, 0.0), 0.45, 0.45, 0.03, n, 0.0, PLATE_D) } k.c(vec3(0.0, -0.27, 0.0), 0.3, 0.3, 0.54, n, 0.0, BLACK);
            if k.lod < 2 { for i in 0..5 { k.ring(vec3(0.0, -0.21 + i as f32 * 0.105, 0.0), 0.32, 0.052, if k.hi() { 16 } else { 10 }, BLACK) } k.c(vec3(0.0, -0.44, 0.0), 0.05, 0.05, 0.88, 8, 0.0, GALV) } });
        for x in [-0.4f32, 0.4] { for z in [-0.34f32, 0.34] { k.beam(vec3(x, 0.08, z), vec3(x, 0.64, 0.0), 0.05, 0.06, 0.0, YELLOW) } }
        if k.lod < 2 { k.beam(vec3(-0.46, 0.62, 0.0), vec3(-0.46, 0.84, -0.14), 0.03, 0.05, 0.0, GALV); k.rod(vec3(-0.46, 0.84, -0.14), vec3(-0.62, 0.84, -0.14), 0.022, 6, RED); k.pipe(&[vec3(0.18, 0.62, -0.36), vec3(0.18, 0.34, -0.42), vec3(0.24, 0.2, -0.42), vec3(0.36, 0.3, -0.42), vec3(0.38, 0.5, -0.4)], 0.08, 0.035, 7, BLACK); k.b(vec3(0.385, 0.6, -0.39), vec3(0.06, 0.22, 0.07), 0.01, RED); k.rod(vec3(0.385, 0.7, -0.39), vec3(0.385, 0.86, -0.38), 0.02, 6, GALV) } });
    k.b(vec3(0.6, 1.2, -5.09), vec3(2.6, 0.62, 0.04), 0.0, TRIM); for x in [-0.4f32, 1.6] { k.b(vec3(x, 0.75, -5.06), vec3(0.06, 1.5, 0.05), 0.0, TRIM) } sten(k, t(0.6, 1.2, -5.11), "NO FLAME", 0.32, STENCIL);
}

// ---- wire, net, sacks, lamps ----
/// Fence panel of the base, 5 m: two families of slanting wires in a grey pipe frame, no plate on it, and the razor wire on top. Solid up to 2.2 m.
fn fence(k: &mut K) {
    let (x1, y0, y1) = (2.455f32, 0.12f32, 2.12f32); let (pitch, w) = match k.lod { 0 => (0.2, 0.011), 1 => (0.4, 0.02), _ => (0.8, 0.036) }; let h = y1 - y0; let n = ((2.0 * x1 + h) / pitch).ceil() as i32; let mut m = MeshData::new();
    for d in 0..2 { for i in 0..n { let c = -x1 - h + (i as f32 + 0.5) * pitch; let (a, b) = ((-x1 - c).max(0.0), (x1 - c).min(h)); if b - a < 0.02 { continue } let sx = if d == 0 { 1.0 } else { -1.0 }; let z = (d as f32 - 0.5) * 0.012; strand(&mut m, vec3(sx * (c + a), y0 + a, z), vec3(sx * (c + b), y0 + b, z), w) } } k.put(m, GALV);
    for x in [-x1, x1] { k.rod(vec3(x, -0.5, 0.0), vec3(x, 2.2, 0.0), 0.042, 8, PLATE_D) } k.rod(vec3(0.0, -0.5, 0.045), vec3(0.0, y1, 0.045), 0.03, 6, PLATE_D); for y in [y0, y1] { k.rod(vec3(-x1, y, 0.0), vec3(x1, y, 0.0), 0.028, 6, PLATE_D) }
    k.sb(vec3(0.0, 0.85, 0.0), vec3(5.0, 2.7, 0.1)); razor(k)
}
/// One wire as a flat ribbon, to be seen from both sides (front and back along Z).
fn strand(m: &mut MeshData, a: Vec3, b: Vec3, w: f32) {
    let side = (b - a).cross(Vec3::Z).normalize_or(Vec3::X) * w * 0.5; let l = a.distance(b); for s in [1.0f32, -1.0] { let o = m.verts.len() as u32; for (p, u) in [(a - side, vec2(0.0, 0.0)), (a + side, vec2(w, 0.0)), (b + side, vec2(w, l)), (b - side, vec2(0.0, l))] { m.verts.push(Vertex::new(p + Vec3::Z * s * 0.0012, (Vec3::Z * s + side / w * 0.4).normalize(), u)) }
        let q = [o, o + 1, o + 2, o, o + 2, o + 3]; if ((side * 2.0).cross(b - a).z > 0.0) == (s > 0.0) { m.idx.extend(q) } else { m.idx.extend([q[0], q[2], q[1], q[3], q[5], q[4]]) } }
}
/// Lattice mast of the base's radio, 23 m, three legs, grey from foot to top; dishes, cross arms and three guys. The way up is the tower, not this.
fn mast(k: &mut K) {
    let h = 21.0f32; let v = |i: usize, y: f32| { let a = i as f32 / 3.0 * TAU + PI / 6.0; let r = 0.62 * (1.0 - 0.45 * y / h); vec3(a.cos() * r, y, a.sin() * r) }; let n = [14, 10, 5][k.lod.min(2) as usize]; let w = [0.05f32, 0.055, 0.1][k.lod.min(2) as usize];
    k.c(vec3(0.0, -0.4, 0.0), 0.95, 0.88, 0.7, 12, 0.04, BASE); for i in 0..3 { let j = (i + 1) % 3; k.beam(v(i, 0.2), v(i, h), w * 1.7, w * 1.7, 0.0, PLATE_D); for b in 0..n { let (y, z) = (0.3 + (h - 0.4) * b as f32 / n as f32, 0.3 + (h - 0.4) * (b + 1) as f32 / n as f32); let (p, q) = if b % 2 == 0 { (v(i, y), v(j, z)) } else { (v(j, y), v(i, z)) }; k.beam(p, q, w, w, 0.0, PLATE_D); if k.lod < 2 { k.beam(v(i, z), v(j, z), w, w, 0.0, PLATE_D) } } }
    k.rod(vec3(0.0, h - 0.2, 0.0), vec3(0.0, h + 2.4, 0.0), 0.035, 6, GALV); for (y, l) in [(h - 0.6, 2.2f32), (h - 2.4, 1.6)] { k.b(vec3(0.0, y, 0.0), vec3(l * 2.0, 0.07, 0.07), 0.0, PLATE_D); for x in [-1.0f32, -0.5, 0.5, 1.0] { k.rod(vec3(x * l, y - 0.45, 0.0), vec3(x * l, y + 0.55, 0.0), 0.025, 5, GALV) } }
    for (y, a, r) in [(13.5f32, 0.4f32, 0.62f32), (16.0, 2.6, 0.48), (10.5, 4.4, 0.42)] { k.at(t(0.0, y, 0.0) * ry(a) * t(0.0, 0.0, -0.62) * rx(-PI * 0.5), |k| { k.c(vec3(0.0, 0.0, 0.0), r * 0.25, r, 0.2, 14, 0.0, PALE); k.rod(vec3(0.0, 0.1, 0.0), vec3(0.0, 0.42, 0.0), 0.03, 5, PLATE_D) }) }
    for i in 0..3 { let a = i as f32 / 3.0 * TAU + PI / 6.0; let g = vec3(a.cos() * 6.4, 0.0, a.sin() * 6.4); if k.lod < 2 { for y in [11.0f32, 19.0] { k.beam(v(i, y), g + Vec3::Y * 0.3, 0.03, 0.03, 0.0, TRIM) } } block(k, g + Vec3::Y * 0.1, vec3(0.6, 0.5, 0.6), BASE_D) }
    k.sc(vec3(0.0, -0.4, 0.0), 0.9, 0.7); k.sc(vec3(0.0, 0.3, 0.0), 0.62, h);
}
/// The razor wire on it: slanting arms, three strands, one coil with its blades. Not solid.
fn razor(k: &mut K) {
    for x in [-2.46f32, 2.46] { k.beam(vec3(x, 2.12, 0.0), vec3(x, 2.52, -0.32), 0.05, 0.05, 0.0, TRIM) } for i in 0..3 { let f = 0.3 + i as f32 * 0.33; k.raw(cbox(vec3(5.0, 0.018, 0.018), 0.0, false).at(vec3(0.0, 2.12 + 0.4 * f, -0.32 * f)).paint(GALV.m, GALV.c)) }
    let (turns, per, w) = match k.lod { 0 => (13, 9, 0.014f32), 1 => (13, 5, 0.018), _ => (9, 4, 0.024) }; let at = |a: f32| vec3(-2.5 + 5.0 * a / (turns as f32 * TAU), 2.44 + 0.22 * a.sin(), -0.1 + 0.22 * a.cos()); let pts: Vec<Vec3> = (0..=turns * per).map(|i| at(i as f32 / per as f32 * TAU)).collect(); let m = tube(&pts, &[w], if k.lod == 0 { 4 } else { 3 }); k.raw(m.paint(GALV.m, GALV.c));
    if k.hi() { let mut m = MeshData::new(); for i in 0..turns * 6 { let a = (i as f32 + 0.5) / 6.0 * TAU; let (p, q) = (at(a), at(a + 0.1)); let u = (q - p).normalize_or(Vec3::X); let out = vec3(0.0, a.sin(), a.cos()); m.append(&slab([p - u * 0.045, p - out * 0.03, p + u * 0.045, p + out * 0.03], 0.004)); } k.raw(m.paint(GALV.m, GALV.c)) }
}
/// Lamp at the runway's edge: a hand high, so that a wheel rolls past.
fn runway_lamp(k: &mut K) { k.c(vec3(0.0, -0.02, 0.0), 0.17, 0.15, 0.06, 12, 0.012, TRIM); k.c(vec3(0.0, 0.04, 0.0), 0.075, 0.07, 0.08, 10, 0.0, YELLOW); k.lathe(vec3(0.0, 0.11, 0.0), &[(0.07, 0.0), (0.092, 0.03), (0.088, 0.075), (0.055, 0.1), (0.0, 0.108)], 12, LAMP); k.c(vec3(0.0, 0.1, 0.0), 0.1, 0.1, 0.018, 12, 0.0, TRIM); if k.hi() { for i in 0..4 { let a = i as f32 * PI * 0.5; let d = vec3(a.cos(), 0.0, a.sin()); k.beam(vec3(0.0, 0.225, 0.0), d * 0.075 + Vec3::Y * 0.21, 0.012, 0.01, 0.0, TRIM); k.beam(d * 0.075 + Vec3::Y * 0.21, d * 0.105 + Vec3::Y * 0.11, 0.012, 0.01, 0.0, TRIM); k.bolt(d * 0.125 + Vec3::Y * 0.03, Vec3::Y, 0.014, GALV) } } k.sc(vec3(0.0, 0.0, 0.0), 0.12, 0.25) }
/// Net over a parking place, 9 x 7 m on six poles, 3.4 m high in the middle: strands with strips of cloth knotted in, patches of three greens, light falls through. One can lie on it.
fn camo_net(k: &mut K) {
    for x in [-4.4f32, 0.0, 4.4] { for z in [-3.4f32, 3.4] { block(k, vec3(x, 1.3, z), vec3(0.1, 2.8, 0.1), TRIM_W); if k.lod < 2 { let g = vec3(x * 1.1, 0.02, z * 1.36); k.beam(vec3(x, 2.65, z), g, 0.025, 0.025, 0.0, TIMBER_G); k.beam(g + vec3(0.0, 0.2, z.signum() * 0.06), g - Vec3::Y * 0.1, 0.05, 0.05, 0.0, DECK_D) } } }
    let y = |x: f32, z: f32| 2.65 + 0.75 * (1.0 - (x / 4.6).powi(2)).max(0.0) * (1.0 - (z / 3.6).powi(2)).max(0.0) + 0.1 * (x * 2.3).sin() * (z * 1.9).cos() - 0.35 * ((x.abs() - 4.6).max(0.0) + (z.abs() - 3.6).max(0.0)); let (nx, nz, pts, grow) = match k.lod { 0 => (30, 23, 6, 1.0f32), 1 => (18, 14, 5, 1.1), _ => (11, 9, 4, 1.25) }; let (sx, sz) = (10.0 / nx as f32, 8.0 / nz as f32);
    let tone = |x: f32, z: f32| { let a = fbm3(vec3(x * 0.42, 1.0, z * 0.42), 2, 5); if a > 0.1 { [146, 136, 96] } else if a < -0.1 { [76, 90, 56] } else { [112, 124, 78] } }; let mut m = MeshData::new();
    for i in 0..nx { for j in 0..nz { if h2(i * 7 + 3, j * 5 + 1) > [0.9, 0.92, 0.97][k.lod.min(2) as usize] { continue } let (x, z) = (-5.0 + (i as f32 + 0.5 + 0.4 * j2(i, j + 40)) * sx, -4.0 + (j as f32 + 0.5 + 0.4 * j2(i + 60, j)) * sz); let a = h2(i + 9, j + 5) * TAU; let (u, v) = (vec2(a.cos(), a.sin()) * sx * 1.05 * grow, vec2(-a.sin(), a.cos()) * sz * 0.62 * grow);
        let mut poly = MeshData::new(); for q in 0..pts { let b = -(q as f32) / pts as f32 * TAU; let r = 0.8 + 0.35 * h2(i * 31 + q, j * 17); let d = (u * b.cos() + v * b.sin()) * r; let p = vec2(x, z) + d; poly.verts.push(Vertex::new(vec3(p.x, y(p.x, p.y) + 0.05 * j2(i + q * 3, j), p.y), Vec3::Y, vec2(p.x, p.y))) } for q in 1..pts as u32 - 1 { poly.idx.extend([0, q, q + 1]) } let c = mul_rgb(tone(x, z), 0.88 + 0.24 * h2(i, j + 77)); m.append(&poly.smooth_normals(80.0).paint(Mat::Fabric, c)); } }
    k.raw(two_sided(outward_up(m, 1.0))); if k.lod < 2 { let mut w = MeshData::new(); let n = if k.hi() { 12 } else { 6 }; for (cnt, along) in [(13, true), (11, false)] { for i in 0..cnt { let o = -1.0 + 2.0 * i as f32 / (cnt - 1) as f32; for s0 in 0..n { let at = |f: f32| { let (x, z) = if along { (o * 4.95, (f * 2.0 - 1.0) * 3.95) } else { ((f * 2.0 - 1.0) * 4.95, o * 3.95) }; vec3(x, y(x, z) - 0.02, z) }; let (a, b) = (at(s0 as f32 / n as f32), at((s0 + 1) as f32 / n as f32)); let e = if along { Vec3::X } else { Vec3::Z } * 0.014; w.append(&slab([a - e, b - e, b + e, a + e], 0.01)); } } } k.raw(w.paint(Mat::Fabric, [92, 92, 66])) }
    for (x, w) in [(-3.4f32, 2.4f32), (0.0, 4.4), (3.4, 2.4)] { k.sb(vec3(x, if w > 3.0 { 3.2 } else { 2.85 }, 0.0), vec3(w, 0.12, 6.8)) }
}
/// Sandbag post: a low wall bent round on both sides, a board and a box behind it.
fn sandbags(k: &mut K) {
    for r in 0..4 { let y = 0.17 + r as f32 * 0.33; let odd = r % 2 == 1; for i in 0..7 { let w = 0.82; sack(k, vec3(-2.46 + w * i as f32 + if odd { 0.1 } else { -0.04 }, y, 0.0), vec3(w * 1.05, 0.38, 0.56), 0.0, r * 20 + i) } for sx in [-1.0f32, 1.0] { for i in 0..2 { sack(k, vec3(sx * 2.75, y, 0.62 + i as f32 * 0.74 + if odd { -0.1 } else { 0.05 }), vec3(0.78, 0.38, 0.54), PI * 0.5, r * 20 + 11 + i + sx as i32 * 3) } } }
    if k.lod < 2 { k.b(vec3(0.3, 1.38, 0.02), vec3(1.9, 0.05, 0.34), 0.0, DECK); k.b(vec3(-1.5, 0.2, 0.62), vec3(0.75, 0.4, 0.42), 0.02, PLATE); k.b(vec3(-1.5, 0.41, 0.62), vec3(0.79, 0.05, 0.46), 0.0, PLATE_D) } k.sb(vec3(0.0, 0.63, 0.0), vec3(6.0, 1.26, 0.55)); for sx in [-1.0f32, 1.0] { k.sb(vec3(sx * 2.75, 0.63, 0.95), vec3(0.55, 1.26, 1.5)) }
}

/// Name, function, radius (LOD distances, culling of small parts), longest edge near, stands on the ground, visible to the horizon.
pub const PROPS: &[Prop] = &[
    px("hangar", hangar, 16.5, 5.0, true, true), px("workshop", workshop, 14.5, 5.0, true, true), px("tower", tower, 13.0, 4.0, true, true), px("barracks", barracks, 14.0, 4.0, true, true), px("mess", mess, 13.5, 4.0, true, true),
    px("armoury", armoury, 7.5, 3.0, true, false), px("radar", radar, 5.5, 3.0, true, true), px("watchtower", watchtower, 5.0, 3.0, true, true), px("fuel_store", fuel_store, 8.5, 3.0, true, false),
    px("guard_post", guard_post, 6.0, 2.0, true, false), px("gate_block", gate_block, 1.4, 1.0, true, false), px("flood_mast", flood_mast, 5.0, 2.0, true, true), px("fence", fence, 2.8, 5.2, true, false), px("mast", mast, 12.0, 4.0, true, true), px("runway_lamp", runway_lamp, 0.3, 0.2, true, false),
    px("camo_net", camo_net, 5.5, 2.0, true, false), px("sandbags", sandbags, 3.2, 1.2, true, false),
];
