//! Marks and small hardware for yards, quays and squares (docs/REGIONS.md, "Squares and yards").
//! Marks are flat meshes at y = 0, long side along X: place them like the road wear, turned to the ground and lifted about 1.2 cm. They have no collider.
//! Painted marks take the object's tint (white = cream road paint); worn patches are real gaps, so any ground shows through.
use super::street::ROPE;
use super::util::*;
use super::{px, Prop};
use pal_core::math::*;
use pal_core::mesh::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

pub static PROPS: &[Prop] = &[px("mark_lane", mark_lane, 2.5, 9.0, false, false), px("mark_lane_end", mark_lane_end, 1.8, 9.0, false, false), px("mark_hatch", mark_hatch, 1.9, 9.0, false, false), px("mark_arrow", mark_arrow, 1.5, 9.0, false, false),
    px("mark_puddle", mark_puddle, 1.2, 9.0, false, false), px("mark_oil", mark_oil, 0.8, 9.0, false, false), px("drain_cover", drain_cover, 0.45, 0.9, false, false), px("rope_coil_heavy", rope_coil_heavy, 0.65, 0.9, true, false), px("hand_trolley", hand_trolley, 0.8, 0.9, true, false)];

const PAINT_W: S = s(Mat::Flat, 0xEFE8D6).tint();
const IRON: S = s(Mat::MetalPainted, 0x4A5160);

fn noise(p: Vec2, seed: i32) -> f32 { let (i, f) = (p.floor(), p - p.floor()); let f = f * f * (Vec2::splat(3.0) - f * 2.0); let h = |x: f32, y: f32| hash2((i.x + x) as i32, (i.y + y) as i32, seed as u32); lerp(lerp(h(0.0, 0.0), h(1.0, 0.0), f.x), lerp(h(0.0, 1.0), h(1.0, 1.0), f.x), f.y) }
/// Flat upward quad.
fn quad(m: &mut MeshData, q: [Vec2; 4]) { let o = m.verts.len() as u32; for p in q { m.verts.push(Vertex::new(vec3(p.x, 0.0, p.y), Vec3::Y, p)) } let up = (q[1] - q[0]).perp_dot(q[2] - q[0]) < 0.0; m.idx.extend(if up { [o, o + 1, o + 2, o, o + 2, o + 3] } else { [o, o + 2, o + 1, o, o + 3, o + 2] }) }
/// One stroke of worn paint from `a` along `d`, `l` long, its width going from w0 to w1. `wear(u)` 0 = fresh, 1 = gone. Paint that is still there comes as long quads between the gaps.
fn stroke(k: &K, m: &mut MeshData, a: Vec2, d: Vec2, l: f32, (w0, w1): (f32, f32), seed: i32, wear: impl Fn(f32) -> f32) {
    let n = d.perp(); let p = |u: f32, v: f32| a + d * u + n * (v * lerp(w0, w1, u / l)); if k.lod > 0 { let e = if wear(l) > 0.8 { l * 0.7 } else { l }; quad(m, [p(0.0, -0.5), p(e, -0.5), p(e, 0.5), p(0.0, 0.5)]); return }
    let rows = ((w0.max(w1) / 0.024).round() as i32).clamp(4, 16); let cells = (l / 0.045).round() as i32; let c = l / cells as f32;
    for r in 0..rows { let (v0, v1) = (r as f32 / rows as f32 - 0.5, (r + 1) as f32 / rows as f32 - 0.5); let edge = r == 0 || r == rows - 1; let mut from: Option<i32> = None;
        for i in 0..=cells { let there = i < cells && { let u = (i as f32 + 0.5) * c; let q = p(u, (v0 + v1) * 0.5) + vec2(seed as f32 * 3.7, 0.0); 0.34 * noise(q * 2.6, seed) + 0.66 * noise(q * vec2(15.0, 21.0), seed + 5) > lerp(0.08, 0.95, wear(u)) + if edge { 0.07 } else { 0.0 } };
            match (there, from) { (true, None) => from = Some(i), (false, Some(b)) => { let j = |i: i32| (hash2(i, r + seed * 7, 9) - 0.5) * 0.8 * c; let (u0, u1) = (if b == 0 { 0.0 } else { b as f32 * c + j(b) }, if i == cells { l } else { i as f32 * c + j(i) }); if u1 - u0 > 0.012 { quad(m, [p(u0, v0), p(u1, v0), p(u1, v1), p(u0, v1)]) } from = None } _ => {} } } }
}
/// Straight painted line, 5 m along X, 12 cm wide. Pieces join end to end.
fn mark_lane(k: &mut K) { let mut m = MeshData::new(); stroke(k, &mut m, vec2(-2.5, 0.0), Vec2::X, 5.0, (0.12, 0.12), 3, |_| 0.34); k.put(m, PAINT_W) }
/// 2.5 m that join a lane at -X and wear away toward +X.
fn mark_lane_end(k: &mut K) { let mut m = MeshData::new(); stroke(k, &mut m, vec2(-1.25, 0.0), Vec2::X, 2.5, (0.12, 0.12), 8, |u| lerp(0.34, 1.0, (u / 2.5).powf(1.5))); k.put(m, PAINT_W) }
/// Keep-clear box, 3 x 2 m: frame and diagonals.
fn mark_hatch(k: &mut K) {
    let (hx, hz, w) = (1.5f32, 1.0f32, 0.10f32); let mut m = MeshData::new(); let wr = |s: f32| move |u: f32| 0.36 + 0.10 * (u * 1.7 + s).sin();
    for sg in [-1.0f32, 1.0] { stroke(k, &mut m, vec2(-hx, sg * (hz - w * 0.5)), Vec2::X, hx * 2.0, (w, w), 11 + sg as i32, wr(sg)); stroke(k, &mut m, vec2(sg * (hx - w * 0.5), -hz + w), Vec2::Y, hz * 2.0 - w * 2.0, (w, w), 15 + sg as i32, wr(sg + 2.0)) }
    let (ix, iz) = (hx - w, hz - w); let d = vec2(1.0, 1.0).normalize(); for i in 0..6 { let c = -2.0 + 0.8 * i as f32; let (x0, x1) = ((c - iz).max(-ix), (c + iz).min(ix)); if x1 - x0 < 0.25 { continue } let a = vec2(x0, x0 - c); stroke(k, &mut m, a, d, (x1 - x0) * 2f32.sqrt(), (w, w), 20 + i, wr(i as f32)) }
    k.put(m, PAINT_W)
}
/// Direction arrow, 2.6 m long, pointing to -Z. Traffic wears the shaft; the head stays whole so that it reads from far away.
fn mark_arrow(k: &mut K) { let mut m = MeshData::new(); stroke(k, &mut m, vec2(0.0, 1.3), -Vec2::Y, 1.62, (0.18, 0.18), 31, |u| 0.24 + 0.05 * (u * 3.0).sin()); stroke(k, &mut m, vec2(0.0, -0.32), -Vec2::Y, 0.98, (0.74, 0.03), 33, |u| lerp(0.20, 0.02, u / 0.98)); k.put(m, PAINT_W) }

/// Rounded irregular outline, unit size.
fn blob(n: usize, seed: i32, rough: f32) -> Vec<Vec2> { let q = |i: u32| hash2(i as i32, seed, 3) * TAU; (0..n).map(|i| { let a = i as f32 / n as f32 * TAU; let r = 1.0 + rough * (0.5 * (2.0 * a + q(1)).sin() + 0.32 * (3.0 * a + q(2)).sin() + 0.2 * (5.0 * a + q(3)).sin() + 0.1 * (9.0 * a + q(4)).sin()); vec2(a.cos(), a.sin()) * r }).collect() }
fn pool(m: &mut MeshData, l: &[Vec2], c: Vec2, r: Vec2, y: f32) { let o = m.verts.len() as u32; m.verts.push(Vertex::new(vec3(c.x, y, c.y), Vec3::Y, Vec2::ZERO)); for p in l { let p = c + *p * r; m.verts.push(Vertex::new(vec3(p.x, y, p.y), Vec3::Y, p)) } let n = l.len() as u32; for i in 0..n { m.idx.extend([o, o + 1 + (i + 1) % n, o + 1 + i]) } }
/// Standing water: a mirror on the ground, about 1.9 x 1.2 m, with two small ones beside it.
fn mark_puddle(k: &mut K) { let n = [36, 18, 10][k.lod as usize]; let mut m = MeshData::new(); pool(&mut m, &blob(n, 4, 0.30), vec2(-0.08, 0.0), vec2(0.80, 0.50), 0.0); if k.lod < 2 { pool(&mut m, &blob(n / 2, 9, 0.2), vec2(0.92, 0.32), vec2(0.17, 0.11), 0.0); pool(&mut m, &blob(n / 3, 12, 0.2), vec2(0.74, -0.50), vec2(0.09, 0.06), 0.0) } k.put(m, s(Mat::Glass, 0x55666B)) }
/// Old oil under a parked machine: a dark blot, a glossier heart, drops that thin out around it.
fn mark_oil(k: &mut K) {
    let n = [30, 14, 8][k.lod as usize]; let mut m = MeshData::new(); pool(&mut m, &blob(n, 21, 0.34), Vec2::ZERO, vec2(0.40, 0.31), 0.0);
    if k.hi() { for i in 0..34 { let h = |a: u32| hash2(i, 77, a); let a = h(1) * TAU; let f = h(2) * h(2); let r = lerp(0.034, 0.008, f) * (0.6 + 0.6 * h(3)); pool(&mut m, &blob(7, i, 0.2), vec2(a.cos() * 1.25, a.sin()) * (0.36 + 0.34 * f), vec2(r * 1.2, r), 0.0) } } k.put(m, s(Mat::Concrete, 0x3B3A40));
    if k.lod < 2 { let mut m = MeshData::new(); pool(&mut m, &blob(n, 26, 0.36), vec2(0.03, -0.01), vec2(0.25, 0.18), 0.002); k.put(m, s(Mat::Plastic, 0x26262E)) }
}
/// Cast-iron cover in a stone frame, 0.7 m square, flush with the ground.
fn drain_cover(k: &mut K) {
    k.b(vec3(0.0, -0.035, 0.0), vec3(0.70, 0.09, 0.70), 0.012, s(Mat::Concrete, 0x9C968F)); if k.lod == 2 { return } k.c(vec3(0.0, 0.0, 0.0), 0.285, 0.285, 0.016, 28, 0.0, s(Mat::Rubber, 0x23262E)); k.c(vec3(0.0, 0.0, 0.0), 0.27, 0.265, 0.020, 28, 0.0, IRON);
    if !k.hi() { return } for i in 0..7 { let x = (i as f32 - 3.0) * 0.068; let h = (0.235f32 * 0.235 - x * x).sqrt(); if i == 3 { for sg in [-1.0f32, 1.0] { k.b(vec3(0.0, 0.022, sg * h * 0.62), vec3(0.03, 0.008, h * 0.6), 0.0, s(Mat::MetalPainted, 0x78808C)) } } else { k.b(vec3(x, 0.022, 0.0), vec3(0.03, 0.008, h * 1.85), 0.0, s(Mat::MetalPainted, 0x78808C)) } } k.c(vec3(0.0, 0.016, 0.0), 0.05, 0.047, 0.010, 12, 0.0, IRON); k.b(vec3(0.0, 0.0268, 0.0), vec3(0.055, 0.002, 0.012), 0.0, s(Mat::Rubber, 0x1C1E24));
}
/// Laid strands: shade runs diagonally round the rope, one turn every three segments of the ring.
fn twist(k: &mut K, from: usize, c: Vec3, ring: f32, n: u32) { for v in &mut k.m.verts[from..] { let p = v.p() - c; let a = p.z.atan2(p.x); let b = p.y.atan2(vec2(p.x, p.z).length() - ring); let f = 0.80 + 0.20 * (a * (n / 3) as f32 + b).sin(); for q in &mut v.col[..3] { *q = (*q as f32 * f) as u8 } } }
/// Mooring hawser, 8 cm thick, laid down in a coil 1.1 m across with one end trailing off.
fn rope_coil_heavy(k: &mut K) {
    let r = 0.042f32; if k.lod == 2 { k.lathe(Vec3::ZERO, &[(0.52, 0.0), (0.54, 0.08), (0.46, 0.24), (0.26, 0.24), (0.24, 0.0)], 10, ROPE); k.sc(Vec3::ZERO, 0.5, 0.24); return }
    let hemp = |i: i32| ROPE.k(0.92 + 0.1 * hash2(i, 5, 1)); let mut id = 0; for (y, rs) in [(0.0f32, &[0.50f32, 0.33][..]), (1.0, &[0.465, 0.295][..]), (2.0, &[0.43, 0.345][..])] { for q in rs { id += 1; let (dx, dz) = ((hash2(id, 6, 1) - 0.5) * 0.03, (hash2(id, 6, 2) - 0.5) * 0.03); let at = k.m.verts.len(); let n = if k.hi() { 24 } else { 15 }; let c = vec3(dx, r + y * r * 1.72, dz); k.ring(c, *q, r, n, hemp(id)); twist(k, at, c, *q, n) } }
    k.pipe(&[vec3(0.36, r * 5.6, 0.20), vec3(0.47, r * 5.0, -0.06), vec3(0.60, r, -0.24), vec3(0.72, r, -0.52), vec3(0.62, r, -0.78)], 0.16, r, 7, hemp(3)); if k.hi() { k.rod(vec3(0.632, r, -0.75), vec3(0.612, r, -0.80), r * 1.12, 9, CORAL) } k.sc(Vec3::ZERO, 0.54, 0.24)
}
/// Two-wheeled sack truck standing on its toe plate; front (the plate) to -Z.
fn hand_trolley(k: &mut K) {
    let st = |x: f32| [vec3(x, 0.07, -0.03), vec3(x, 0.95, 0.0), vec3(x * 0.96, 1.16, 0.05), vec3(x * 0.96, 1.23, 0.21)]; k.mir(|k| { k.pipe(&st(0.20), 0.09, 0.016, 7, CORAL); if k.lod < 2 { let e = st(0.20); k.rod(e[2].lerp(e[3], 0.35), e[3] + vec3(0.0, 0.004, 0.012), 0.022, 9, s(Mat::Rubber, 0x2B2D36)) } });
    k.b(vec3(0.0, 0.012, -0.16), vec3(0.46, 0.012, 0.25), 0.003, STEEL); k.b(vec3(0.0, 0.07, -0.035), vec3(0.46, 0.12, 0.012), 0.0, STEEL); for y in if k.lod == 2 { [0.62f32].iter() } else { [0.34f32, 0.62, 0.90].iter() } { let y = *y; k.b(vec3(0.0, y, -0.012), vec3(0.40, 0.035, 0.012), 0.0, CORAL) } if k.lod < 2 { for x in [-0.07f32, 0.07] { k.b(vec3(x, 0.50, -0.016), vec3(0.028, 0.86, 0.010), 0.0, CORAL) } }
    k.mir(|k| { k.at(t(0.265, 0.125, 0.115) * rz(-PI * 0.5), |k| { k.lathe(Vec3::ZERO, &[(0.0, -0.022), (0.075, -0.028), (0.115, -0.032), (0.125, -0.016), (0.125, 0.016), (0.115, 0.032), (0.075, 0.028)], if k.hi() { 20 } else { 14 }, s(Mat::Rubber, 0x33353E)); if k.lod == 2 { return } k.lathe(Vec3::ZERO, &[(0.078, 0.027), (0.06, 0.018), (0.025, 0.02), (0.02, 0.036), (0.0, 0.038)], if k.hi() { 16 } else { 10 }, CREAM) }); if k.lod < 2 { k.beam(vec3(0.195, 0.125, 0.115), vec3(0.20, 0.24, 0.0), 0.02, 0.03, 0.0, INK); k.beam(vec3(0.195, 0.125, 0.115), vec3(0.20, 0.09, -0.02), 0.02, 0.03, 0.0, INK) } });
    k.rod(vec3(-0.27, 0.125, 0.115), vec3(0.27, 0.125, 0.115), 0.011, 7, STEEL); k.sb(vec3(0.0, 0.62, 0.05), vec3(0.50, 1.22, 0.24))
}

#[cfg(test)]
mod tests { use super::*;
    /// Marks lie flat, face up and stay small enough to be scattered over a yard.
    #[test] fn marks_are_flat_and_cheap() { for q in PROPS { let (l, sh) = super::super::build(q); let (a, b) = l[0].0.bounds(); let t: Vec<usize> = l.iter().map(|m| m.0.tris()).collect(); println!("{} {t:?} {:?}", q.name, (b - a).to_array()); let mark = q.name.starts_with("mark_");
        assert!(t[0] <= if mark { 700 } else { 2600 } && t[t.len() - 1] < 260, "{} {t:?}", q.name); if mark { assert!(sh.is_empty() && a.y > -0.001 && b.y < 0.004, "{} is not flat", q.name); for (m, _) in &l { for c in m.idx.chunks(3) { let w = [0, 1, 2].map(|i| m.verts[c[i] as usize].p()); assert!((w[1] - w[0]).cross(w[2] - w[0]).y > -1e-9, "{} has a face turned down", q.name) } } } }
        let e = super::super::build(&PROPS[0]).0[0].0.bounds(); assert!((e.1.x - e.0.x - 5.0).abs() < 0.06, "lane pieces must join") }
}
