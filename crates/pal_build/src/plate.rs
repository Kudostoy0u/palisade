//! Flat slabs with openings: the common description behind every piece shape. Plate space: X right, Y up/away, Z toward the finished front/top side.
use crate::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part { Wall, Floor, /// ramp flight climbing along plate Y / X
    FlightY, FlightX, Landing, /// one side of the pyramid (0 near, 1 right, 2 far, 3 left)
    Face(u8), /// folded or tilted roof sheet; true = courses run along X
    Leaf(bool) }
impl Part { /// stable number, for seeding
    pub fn key(self) -> u64 { match self { Part::Wall => 1, Part::Floor => 2, Part::FlightY => 3, Part::FlightX => 4, Part::Landing => 5, Part::Face(i) => 8 + i as u64, Part::Leaf(x) => 16 + x as u64 } } }
#[derive(Clone, Debug)]
pub enum Region { Tiles { nx: usize, ny: usize, size: Vec2, org: Vec2, solid: [bool; 9] }, /// CCW
    Convex(Vec<Vec2>) }
#[derive(Clone, Debug)]
pub struct Plate { pub region: Region, /// plate space -> piece space (volume preserving shear + axis swap)
    pub frame: Mat4, pub z1: f32, pub z0: f32, pub part: Part }

/// Wall plates are drawn as seen from outside, so they are turned to face -Z.
pub fn wall_frame() -> Mat4 { Mat4::from_cols(-Vec4::X, Vec4::Y, -Vec4::Z, Vec4::W) }
/// Horizontal plate, plate Y pointing to -Z, sheared to height gx*X + gy*Y + c.
pub fn flat_frame(gx: f32, gy: f32, c: f32) -> Mat4 { Mat4::from_cols(vec4(1.0, gx, 0.0, 0.0), vec4(0.0, gy, -1.0, 0.0), Vec4::Y, vec4(0.0, c, 0.0, 1.0)) }

/// Keep the part of a convex polygon where n.p <= d.
pub fn clip_half(p: &[Vec2], n: Vec2, d: f32) -> Vec<Vec2> { let mut o = Vec::with_capacity(p.len() + 1);
    for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); let (da, db) = (n.dot(a) - d, n.dot(b) - d); if da <= 1e-5 { o.push(a) } if (da < -1e-5 && db > 1e-5) || (da > 1e-5 && db < -1e-5) { o.push(a.lerp(b, da / (da - db))) } } o }
pub fn area(p: &[Vec2]) -> f32 { (0..p.len()).map(|i| p[i].perp_dot(p[(i + 1) % p.len()])).sum::<f32>() * 0.5 }
/// Clip convex `p` by the inside of convex CCW `by`.
pub fn clip_convex(p: &[Vec2], by: &[Vec2]) -> Vec<Vec2> { let mut o = p.to_vec(); for i in 0..by.len() { let (a, b) = (by[i], by[(i + 1) % by.len()]); let n = -(b - a).normalize_or_zero().perp(); o = clip_half(&o, n, n.dot(a)); if o.len() < 3 { return vec![] } } o }

impl Region {
    /// `mask` bits are removed tiles.
    pub fn tiles(nx: usize, ny: usize, w: f32, h: f32, org: Vec2, mask: u16) -> Region { let mut solid = [false; 9]; for (i, s) in solid.iter_mut().enumerate().take(nx * ny) { *s = mask >> i & 1 == 0 } Region::Tiles { nx, ny, size: vec2(w, h), org, solid } }
    /// Solid convex pieces covering the region exactly (tiles merged greedily into rectangles).
    pub fn convex_parts(&self) -> Vec<Vec<Vec2>> { match self { Region::Convex(p) => vec![p.clone()], Region::Tiles { nx, ny, size, org, solid } => {
        let mut left = *solid; let mut out = vec![];
        while let Some((x0, y0, x1, y1)) = biggest(&left, *nx, *ny) { for y in y0..y1 { for x in x0..x1 { left[y * nx + x] = false } } let (a, b) = (*org + *size * vec2(x0 as f32, y0 as f32), *org + *size * vec2(x1 as f32, y1 as f32)); out.push(vec![a, vec2(b.x, a.y), b, vec2(a.x, b.y)]) } out } } }
    /// Largest solid rectangle of a tile region.
    pub fn biggest_rect(&self) -> Option<(Vec2, Vec2)> { let Region::Tiles { nx, ny, size, org, solid } = self else { return None }; biggest(solid, *nx, *ny).map(|(x0, y0, x1, y1)| (*org + *size * vec2(x0 as f32, y0 as f32), *org + *size * vec2(x1 as f32, y1 as f32))) }
    /// Boundary loops with the solid on the left; collinear edges merged.
    pub fn loops(&self) -> Vec<Vec<Vec2>> { let Region::Tiles { nx, ny, size, org, solid } = self else { let Region::Convex(p) = self else { unreachable!() }; return vec![p.clone()] };
        let at = |x: i32, y: i32| x >= 0 && y >= 0 && x < *nx as i32 && y < *ny as i32 && solid[y as usize * nx + x as usize]; let mut e: Vec<(IVec2, IVec2)> = vec![];
        for y in 0..*ny as i32 { for x in 0..*nx as i32 { if !at(x, y) { continue } let v = |a: i32, b: i32| glam::ivec2(x + a, y + b); if !at(x, y - 1) { e.push((v(0, 0), v(1, 0))) } if !at(x + 1, y) { e.push((v(1, 0), v(1, 1))) } if !at(x, y + 1) { e.push((v(1, 1), v(0, 1))) } if !at(x - 1, y) { e.push((v(0, 1), v(0, 0))) } } }
        let mut out = vec![]; while let Some(first) = e.pop() { let mut l = vec![first.0]; let mut cur = first; while cur.1 != first.0 {
                // at a pinch point turn left, keeping diagonal tiles apart
                let d = cur.1 - cur.0; let Some(i) = (0..e.len()).filter(|i| e[*i].0 == cur.1).max_by_key(|i| { let q = e[*i].1 - e[*i].0; d.perp_dot(q) }) else { break }; let n = e.swap_remove(i); if n.1 - n.0 != d { l.push(n.0) } cur = n }
            if l.len() > 3 { let k = l.len(); let c = l[1] - l[0]; let p = l[0] - l[k - 1]; if c.perp_dot(p) == 0 { l.remove(0); } } out.push(l.iter().map(|p| *org + p.as_vec2() * *size).collect()) } out }
    pub fn contains(&self, p: Vec2) -> bool { match self { Region::Convex(q) => (0..q.len()).all(|i| (q[(i + 1) % q.len()] - q[i]).perp_dot(p - q[i]) >= 0.0), Region::Tiles { nx, ny, size, org, solid } => { let q = ((p - *org) / *size).floor(); q.x >= 0.0 && q.y >= 0.0 && (q.x as usize) < *nx && (q.y as usize) < *ny && solid[q.y as usize * nx + q.x as usize] } } }
}
fn biggest(s: &[bool; 9], nx: usize, ny: usize) -> Option<(usize, usize, usize, usize)> { let mut best = None; let mut ba = 0;
    for y0 in 0..ny { for x0 in 0..nx { for y1 in y0 + 1..=ny { for x1 in x0 + 1..=nx { let a = (x1 - x0) * (y1 - y0); if a > ba && (y0..y1).all(|y| (x0..x1).all(|x| s[y * nx + x])) { ba = a; best = Some((x0, y0, x1, y1)) } } } } } best }

/// Horizontal extent of a convex polygon at height y.
fn span(p: &[Vec2], y: f32) -> Option<(f32, f32)> { let (mut a, mut b) = (f32::MAX, f32::MIN); for i in 0..p.len() { let (q, r) = (p[i], p[(i + 1) % p.len()]); let (lo, hi) = (q.y.min(r.y), q.y.max(r.y)); if y < lo - 1e-4 || y > hi + 1e-4 { continue }
    if hi - lo < 1e-4 { a = a.min(q.x.min(r.x)); b = b.max(q.x.max(r.x)) } else { let x = q.x + (r.x - q.x) * ((y - q.y) / (r.y - q.y)).clamp(0.0, 1.0); a = a.min(x); b = b.max(x) } } (a <= b).then_some((a, b)) }
/// Rectangles (centre, half, angle) that stay inside a convex polygon and cover it but for slivers at sharp corners.
/// Axis-aligned strips fill the body; along every slanted edge one more rectangle lies flush with that edge.
fn cover(p: &[Vec2]) -> Vec<(Vec2, Vec2, f32)> {
    const STRIP: f32 = 0.8; const RIM: f32 = 0.52; let mut ys: Vec<f32> = p.iter().map(|q| q.y).collect(); ys.sort_by(f32::total_cmp); ys.dedup_by(|a, b| (*a - *b).abs() < 1e-3); let mut out: Vec<(Vec2, Vec2, f32)> = vec![];
    let push = |o: &mut Vec<(Vec2, Vec2, f32)>, x0: f32, x1: f32, y0: f32, y1: f32| if x1 - x0 > 0.06 && y1 - y0 > 0.01 { o.push((vec2(x0 + x1, y0 + y1) * 0.5, vec2(x1 - x0, y1 - y0) * 0.5, 0.0)) };
    for w in ys.windows(2) { let e = 1e-3; let (Some(a), Some(b)) = (span(p, w[0] + e), span(p, w[1] - e)) else { continue }; if (a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01 { push(&mut out, a.0, a.1, w[0], w[1]); continue }
        let n = ((w[1] - w[0]) / STRIP).ceil() as usize; for i in 0..n { let (y0, y1) = (lerp(w[0], w[1], i as f32 / n as f32), lerp(w[0], w[1], (i + 1) as f32 / n as f32)); if let (Some(a), Some(b)) = (span(p, y0 + e), span(p, y1 - e)) { push(&mut out, a.0.max(b.0), a.1.min(b.1), y0, y1) } } }
    for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); let d = (b - a).normalize_or_zero(); if d.x.abs() < 0.02 || d.y.abs() < 0.02 { continue } let q: Vec<Vec2> = p.iter().map(|v| vec2((*v - a).dot(d), d.perp_dot(*v - a))).collect();
        for (y0, y1) in [(0.0, RIM * 0.45), (RIM * 0.45, RIM)] { if let (Some(s), Some(t)) = (span(&q, y0 + 1e-3), span(&q, y1)) { let (x0, x1) = (s.0.max(t.0), s.1.min(t.1)); if x1 - x0 > 0.06 { let c = vec2(x0 + x1, y0 + y1) * 0.5; out.push((a + d * c.x + d.perp() * c.y, vec2(x1 - x0, y1 - y0) * 0.5, d.y.atan2(d.x))) } } } }
    out
}
use pal_core::math::lerp;

impl Plate {
    pub fn colliders(&self) -> Vec<Shape> {
        let lift = |q: Vec2| self.frame.transform_point3(q.extend(self.z1)); let mut out = vec![];
        for part in self.region.convex_parts() { let p: Vec<Vec3> = part.iter().map(|q| lift(*q)).collect(); let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize();
            // in-plane axes: level line first, so strips run along contours
            let e1 = if n.y.abs() > 0.999 || n.y.abs() < 1e-3 { self.frame.x_axis.truncate().normalize() } else { Vec3::Y.cross(n).normalize() }; let e2 = n.cross(e1); let o = p[0]; let flat: Vec<Vec2> = p.iter().map(|v| vec2((*v - o).dot(e1), (*v - o).dot(e2))).collect();
            for (c, h, a) in cover(&flat) { let (s, k) = a.sin_cos(); let (u, v) = (e1 * k + e2 * s, e2 * k - e1 * s); out.push(Shape::Box { c: o + e1 * c.x + e2 * c.y - n * TOP, h: h.extend(TOP), rot: Quat::from_mat3(&Mat3::from_cols(u, v, n)).normalize() }) } }
        out
    }
}
