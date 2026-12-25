//! What gliders share: cloth with thickness, ropes, lashings, eyelets, buckles, and the bar with its ring and straps.
use super::*;
use pal_core::mesh::tube;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// Ring where all lines meet, above the bar.
pub const HUB: Vec3 = Vec3::new(0.0, 0.235, 0.0);

// ---------- cloth ----------
/// Closed cloth `t` thick on a grid of points. `up` = the side that keeps the grid's place. Real folds and sag belong into the grid.
pub fn cloth(grid: &[Vec<Vec3>], t: f32, up: Vec3) -> MeshData {
    let (h, w) = (grid.len(), grid[0].len()); let at = |i: usize, j: usize| grid[i][j];
    let low: Vec<Vec<Vec3>> = (0..h).map(|i| (0..w).map(|j| { let n = (at((i + 1).min(h - 1), j) - at(i.saturating_sub(1), j)).cross(at(i, (j + 1).min(w - 1)) - at(i, j.saturating_sub(1))).normalize_or(up); at(i, j) - if n.dot(up) < 0.0 { -n } else { n } * t }).collect()).collect();
    let mut m = patch(grid, 40.0, |_| up); m.append(&patch(&low, 40.0, |_| -up));
    let mut rim: Vec<(usize, usize)> = (0..w).map(|j| (0, j)).collect(); rim.extend((1..h).map(|i| (i, w - 1))); rim.extend((0..w - 1).rev().map(|j| (h - 1, j))); rim.extend((0..h - 1).rev().map(|i| (i, 0)));
    let c = (at(0, 0) + at(h - 1, w - 1) + at(0, w - 1) + at(h - 1, 0)) * 0.25; let e = [rim.iter().map(|q| at(q.0, q.1)).collect::<Vec<_>>(), rim.iter().map(|q| low[q.0][q.1]).collect()];
    m.with(patch(&e, 40.0, |p| p - c))
}
/// Points `f(u, v)` for `u`, `v` 0..1: rows along `v`, `nu` and `nv` steps.
pub fn grid(nu: usize, nv: usize, f: impl Fn(f32, f32) -> Vec3) -> Vec<Vec<Vec3>> { (0..=nv).map(|i| (0..=nu).map(|j| f(j as f32 / nu as f32, i as f32 / nv as f32)).collect()).collect() }
/// Open surface through a grid of points, facing along `out(point)`.
pub fn patch(gr: &[Vec<Vec3>], angle: f32, out: impl Fn(Vec3) -> Vec3) -> MeshData {
    let w = gr[0].len() as u32; let mut m = MeshData::new(); let mut l = 0.0;
    for (i, r) in gr.iter().enumerate() { if i > 0 { l += r[r.len() / 2].distance(gr[i - 1][r.len() / 2]) } let mut u = 0.0; for (j, p) in r.iter().enumerate() { if j > 0 { u += p.distance(r[j - 1]) } m.verts.push(Vertex::new(*p, Vec3::Y, vec2(u, l))) } }
    let mut side = 0.0; for i in 0..gr.len() as u32 - 1 { for j in 0..w - 1 { let a = i * w + j; for t in [[a, a + 1, a + w + 1], [a, a + w + 1, a + w]] { let [p, q, r] = t.map(|k| m.verts[k as usize].p()); let n = (q - p).cross(r - p); if n.length_squared() > 1e-14 { side += n.dot(out((p + q + r) / 3.0).normalize_or_zero()); m.idx.extend(t) } } } }
    if side < 0.0 { for t in m.idx.chunks_mut(3) { t.swap(1, 2) } } m.smooth_normals(angle)
}
/// Flat strap along a path, `w` wide towards `side`, `t` thick. As `items::ribbon`, but our own: the packs of the gliders must not depend on the med kit's file.
pub fn strap(p: &[Vec3], side: Vec3, w: f32, t: f32) -> MeshData {
    let n = p.len(); let r: Vec<Vec<Vec3>> = (0..n).map(|i| { let d = (p[(i + 1).min(n - 1)] - p[i.saturating_sub(1)]).normalize_or(Vec3::Y); let s = (side - d * side.dot(d)).normalize_or(Vec3::X) * w * 0.5; let u = s.cross(d).normalize_or(Vec3::Z) * t * 0.5; vec![p[i] + s + u, p[i] - s + u, p[i] - s - u, p[i] + s - u] }).collect();
    skin(&r, 40.0)
}

// ---------- rope and fittings ----------
/// Rope between two points with `sag` metres of slack in the middle.
pub fn rope(p: Vec3, q: Vec3, sag: f32, r: f32, sides: u32) -> MeshData { tube(&(0..=4).map(|i| { let t = i as f32 / 4.0; p.lerp(q, t) - Vec3::Y * sag * (t * PI).sin() }).collect::<Vec<_>>(), &[r], sides) }
/// Line from a sail to the ring at `HUB`, spliced at both ends; stops short of the ring.
pub fn line(a: &mut Asm, p: Vec3, r: f32, c: Pt, splice: Pt) { let d = (HUB - p).normalize_or(Vec3::NEG_Y); let e = HUB - d * 0.036; a.add(rope(p, e, 0.010, r, 5).pt(c)); a.add(tube(&[p, p + d * 0.05], &[r * 1.7, r * 1.25], 6).pt(splice)); a.add(tube(&[e - d * 0.045, e], &[r * 1.25, r * 1.7], 6).pt(splice)); }
/// Rope wound `turns` times round a pole of radius `r` that runs along `dir` through `c`.
pub fn lashing(c: Vec3, dir: Vec3, r: f32, turns: u32, rope_r: f32) -> MeshData { let q = Quat::from_rotation_arc(Vec3::Y, dir.normalize_or(Vec3::Y)); let n = turns * 6; let pitch = rope_r * 2.05; let p: Vec<Vec3> = (0..=n).map(|i| { let t = i as f32 / 6.0; let a = t * TAU; c + q * vec3(a.cos() * (r + rope_r * 0.8), (t - turns as f32 * 0.5) * pitch, a.sin() * (r + rope_r * 0.8)) }).collect(); tube(&p, &[rope_r], 4) }
/// Ring of thickness `r` about +Y.
pub fn torus(big: f32, r: f32, segs: u32, n: u32) -> MeshData { let p: Vec<(f32, f32)> = (0..=n).map(|i| { let a = (i % n) as f32 / n as f32 * TAU; (big + a.cos() * r, a.sin() * r) }).collect(); turn(&p, 0.0, segs) }
/// Pressed metal eyelet in cloth at `p`, cloth normal `n`.
pub fn eyelet(p: Vec3, n: Vec3, r: f32) -> MeshData { torus(r, r * 0.30, 8, 4).rot(Quat::from_rotation_arc(Vec3::Y, n.normalize_or(Vec3::Y))).at(p) }
/// Three-bar slide buckle on a strap of width `w`: the strap runs along local Y, its flat side is X.
pub fn buckle(w: f32) -> MeshData { let mut m = MeshData::new(); for z in [-1.0f32, 1.0] { m.append(&block(0.012, w * 1.15, 0.006, 0.0).at(Vec3::Z * z * (w * 0.5 + 0.004))); } for y in [-0.5f32, 0.0, 0.5] { m.append(&block(0.012, 0.006, w + 0.012, 0.0).at(Vec3::Y * y * w)); } m }
/// Straight pole between two points.
pub fn pole(p: Vec3, q: Vec3, r: f32, sides: u32) -> MeshData { rod(r, p.distance(q), (r * 0.12).min(0.002), sides).rot(Quat::from_rotation_arc(Vec3::Y, (q - p).normalize_or(Vec3::Y))).at(p) }
/// Squared timber or bar between two points, `w` along `side`, `h` across.
pub fn beam(p: Vec3, q: Vec3, side: Vec3, w: f32, h: f32, bevel: f32) -> MeshData { let y = (q - p).normalize_or(Vec3::Y); let x = (side - y * side.dot(y)).normalize_or(y.any_orthonormal_vector()); block(w, p.distance(q), h, bevel).rot(Quat::from_mat3(&Mat3::from_cols(x, y, x.cross(y)))).at((p + q) * 0.5) }

// ---------- the bar ----------
/// Paints of ring, straps and bar.
pub struct Bar { pub ring: Pt, pub strap: Pt, pub tail: Pt, pub buckle: Pt, pub bar: Pt, pub grip: Pt, pub cap: Pt }
/// Ring, two straps with buckles and loose tails, and the bar. Grips x 0.115 to 0.255: that is where the hands are animated, do not move them.
pub fn bar(a: &mut Asm, b: &Bar) {
    a.add(torus(0.036, 0.0070, 16, 5).rx(FRAC_PI_2).at(HUB).pt(b.ring));
    for s in [-1.0f32, 1.0] {
        let (p, q) = (HUB + vec3(0.018 * s, -0.030, 0.0), vec3(0.296 * s, 0.016, 0.0)); let d = (q - p).normalize(); let side = d.cross(Vec3::Z) * s; let turn_to = Quat::from_rotation_arc(Vec3::Y, d);
        a.add(strap(&[p - d * 0.010, p.lerp(q, 0.5) - Vec3::Y * 0.004, q], Vec3::Z, 0.036, 0.0050).pt(b.strap)); a.add(buckle(0.036).rot(turn_to).at(p.lerp(q, 0.46)).pt(b.buckle));
        a.add(strap(&[p.lerp(q, 0.50) + side * 0.006, p.lerp(q, 0.72) + side * 0.009, p.lerp(q, 0.80) + side * 0.024], Vec3::Z, 0.034, 0.0034).pt(b.tail));
    }
    a.add(rod(0.0160, 0.65, 0.0, 12).right().at(vec3(-0.325, 0.0, 0.0)).pt(b.bar));
    a.add(turn(&[(0.0, 0.0), (0.0230, 0.0), (0.0240, 0.010), (0.0200, 0.018), (0.0210, 0.044), (0.0196, 0.058), (0.0210, 0.072), (0.0196, 0.086), (0.0210, 0.100), (0.0200, 0.122), (0.0240, 0.130), (0.0230, 0.140), (0.0, 0.140)], 0.0, 12).right().at(vec3(0.115, 0.0, 0.0)).both().pt(b.grip));
    for (x, r, h) in [(0.296, 0.0245, 0.036), (0.316, 0.0205, 0.020)] { a.add(rod(r, h, 0.003, 12).right().at(vec3(x - h * 0.5, 0.0, 0.0)).both().pt(b.cap)); }
}

// ---------- movement ----------
/// Turn by `angle` about the axis `dir` through `p`.
pub fn hinge(p: Vec3, dir: Vec3, angle: f32) -> Mat4 { Mat4::from_translation(p) * Mat4::from_axis_angle(dir.normalize_or(Vec3::Y), angle) * Mat4::from_translation(-p) }
/// Shrink towards `p`, by different amounts along the axes. Never flat: 0.02 is the least.
pub fn gather(p: Vec3, k: Vec3) -> Mat4 { Mat4::from_translation(p) * Mat4::from_scale(k.max(Vec3::splat(0.02))) * Mat4::from_translation(-p) }
/// All lines as one piece: they lie round the ring in the pack, run up as a bundle with the frame as soon as it leaves the hands, and spread out once it stands.
pub fn slack(f: &Flight, narrow: f32) -> Mat4 { let (k, up) = (smoothstep(0.62, 0.90, f.open), smoothstep(0.43, 0.56, f.open)); gather(HUB, vec3(lerp(narrow, 1.0, k), lerp(0.12, 1.0, up), lerp(narrow, 1.0, k))) }
