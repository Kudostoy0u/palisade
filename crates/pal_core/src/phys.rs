//! Collision world: heightfield + convex primitives in a 2D hash grid. Dynamic add/remove is O(cells touched).
use crate::asset::Shape;
use glam::*;
use std::collections::HashMap;

/// What a collider belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Owner { Terrain, /// index into WorldData.objects
    Object(u32), /// player-built piece id
    Piece(u32), /// chests, supply crates etc.
    Prop(u32) }
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ColliderId(pub u32);
#[derive(Clone, Copy, Debug)]
pub struct RayHit { pub t: f32, pub pos: Vec3, pub nrm: Vec3, pub owner: Owner }
#[derive(Clone, Copy, Debug)]
pub struct Contact { /// unit push-out direction
    pub nrm: Vec3, pub depth: f32, pub owner: Owner }

/// A world-space primitive returned by `PhysWorld::gather`.
#[derive(Clone, Copy, Debug)]
pub struct Near { pub shape: Shape, pub owner: Owner, pub lo: Vec3, pub hi: Vec3 }
#[derive(Clone, Copy)]
struct Col { shape: Shape, owner: Owner, lo: Vec3, hi: Vec3 }

/// A primitive that `PhysWorld::lift` took out. Dropping it leaves its number unused.
pub struct Lifted { id: ColliderId, col: Col }

pub struct HeightField { /// samples per side
    pub n: usize, pub spacing: f32, pub origin: Vec2, pub h: Vec<f32> }
impl HeightField {
    pub fn flat(n: usize, spacing: f32, y: f32) -> Self { let s = (n - 1) as f32 * spacing * 0.5; HeightField { n, spacing, origin: vec2(-s, -s), h: vec![y; n * n] } }
    pub fn at(&self, i: i32, j: i32) -> f32 { let m = self.n as i32 - 1; self.h[(j.clamp(0, m) * self.n as i32 + i.clamp(0, m)) as usize] }
    /// Triangulated height, matching the rendered mesh (diagonal from (i,j) to (i+1,j+1)).
    pub fn height(&self, x: f32, z: f32) -> f32 { let p = (vec2(x, z) - self.origin) / self.spacing; let f = p.floor(); let (i, j) = (f.x as i32, f.y as i32); let q = p - f;
        let (a, b, c, d) = (self.at(i, j), self.at(i + 1, j), self.at(i, j + 1), self.at(i + 1, j + 1)); if q.x > q.y { a + (b - a) * q.x + (d - b) * q.y } else { a + (d - c) * q.x + (c - a) * q.y } }
    pub fn normal(&self, x: f32, z: f32) -> Vec3 { let e = self.spacing; vec3(self.height(x - e, z) - self.height(x + e, z), 2.0 * e, self.height(x, z - e) - self.height(x, z + e)).normalize() }
}

const CELL: f32 = 8.0;
pub struct PhysWorld { pub hf: HeightField, cols: Vec<Option<Col>>, free: Vec<u32>, grid: HashMap<(i32, i32), Vec<u32>> }

fn xform(s: &Shape, p: Vec3, r: Quat, k: f32) -> Shape { match *s { Shape::Box { c, h, rot } => Shape::Box { c: p + r * (c * k), h: h * k, rot: r * rot }, Shape::Cyl { c, r: rad, h } => Shape::Cyl { c: p + r * (c * k), r: rad * k, h: h * k }, Shape::Sphere { c, r: rad } => Shape::Sphere { c: p + r * (c * k), r: rad * k } } }
fn aabb(s: &Shape) -> (Vec3, Vec3) { match *s { Shape::Box { c, h, rot } => { let m = Mat3::from_quat(rot); let e = m.x_axis.abs() * h.x + m.y_axis.abs() * h.y + m.z_axis.abs() * h.z; (c - e, c + e) } Shape::Cyl { c, r, h } => (c - vec3(r, 0., r), c + vec3(r, h, r)), Shape::Sphere { c, r } => (c - r, c + r) } }
fn cells(lo: Vec3, hi: Vec3) -> impl Iterator<Item = (i32, i32)> { let a = (lo / CELL).floor().as_ivec3(); let b = (hi / CELL).floor().as_ivec3(); (a.z..=b.z).flat_map(move |z| (a.x..=b.x).map(move |x| (x, z))) }

/// Ray vs primitive: (t, normal). Rays starting inside report no hit.
pub fn ray_shape(s: &Shape, o: Vec3, d: Vec3, max: f32) -> Option<(f32, Vec3)> {
    match *s {
        Shape::Box { c, h, rot } => { let i = rot.inverse(); let (lo, mut ld) = (i * (o - c), i * d); /* 0 * inf = NaN when a ray runs exactly in a face plane */ for k in 0..3 { if ld[k].abs() < 1e-12 { ld[k] = 1e-12 } } let inv = ld.recip(); let (a, b) = ((-h - lo) * inv, (h - lo) * inv); let (n, f) = (a.min(b), a.max(b)); let t = n.max_element(); if t > f.min_element() || t < 0.0 || t > max || !t.is_finite() { return None } let ax = if n.x >= n.y && n.x >= n.z { 0 } else if n.y >= n.z { 1 } else { 2 }; let mut nn = Vec3::ZERO; nn[ax] = -ld[ax].signum(); Some((t, rot * nn)) }
        Shape::Sphere { c, r } => { let m = o - c; let b = m.dot(d); let q = m.length_squared() - r * r; if q < 0.0 { return None } let disc = b * b - q; if disc < 0.0 { return None } let t = -b - disc.sqrt(); (t >= 0.0 && t <= max).then(|| (t, (o + d * t - c) / r)) }
        Shape::Cyl { c, r, h } => { let m = o - c; let a = d.x * d.x + d.z * d.z; let mut best: Option<(f32, Vec3)> = None; let q = m.x * m.x + m.z * m.z - r * r; if q < 0.0 && m.y > 0.0 && m.y < h { return None }
            if a > 1e-9 { let b = m.x * d.x + m.z * d.z; let disc = b * b - a * q; if disc >= 0.0 { let t = (-b - disc.sqrt()) / a; let y = m.y + d.y * t; if t >= 0.0 && t <= max && y >= 0.0 && y <= h { best = Some((t, vec3(m.x + d.x * t, 0.0, m.z + d.z * t) / r)) } } }
            if d.y.abs() > 1e-9 { let (y, n) = if d.y < 0.0 { (h, Vec3::Y) } else { (0.0, -Vec3::Y) }; let t = (y - m.y) / d.y; if t >= 0.0 && t <= max && best.map_or(true, |b| t < b.0) { let p = m + d * t; if p.x * p.x + p.z * p.z <= r * r { best = Some((t, n)) } } } best }
    }
}
/// Capsule (segment a-b, a below b, radius r) vs primitive.
pub fn capsule_shape(s: &Shape, a: Vec3, b: Vec3, r: f32) -> Option<(Vec3, f32)> {
    let seg = |p: Vec3| { let ab = b - a; a + ab * ((p - a).dot(ab) / ab.length_squared().max(1e-9)).clamp(0.0, 1.0) };
    match *s {
        Shape::Sphere { c, r: q } => { let p = seg(c); let d = p - c; let l = d.length(); (l < r + q).then(|| (if l > 1e-5 { d / l } else { Vec3::Y }, r + q - l)) }
        Shape::Box { c, h, rot } => { let i = rot.inverse(); let (la, lb) = (i * (a - c), i * (b - c)); let ab = lb - la;
            // Distance(t) from segment point to the box is convex, its derivative g is piecewise linear with kinks at the slab planes: shrink [lo, hi] over the kinks, then solve exactly.
            let g = |t: f32| { let p = la + ab * t; (p - p.clamp(-h, h)).dot(ab) };
            let t = { let (mut lo, mut glo, mut hi, mut ghi) = (0.0f32, g(0.0), 1.0f32, g(1.0)); if glo >= 0.0 { 0.0 } else if ghi <= 0.0 { 1.0 } else {
                for ax in 0..3 { if ab[ax].abs() > 1e-6 { for e in [-h[ax], h[ax]] { let k = (e - la[ax]) / ab[ax]; if k > lo && k < hi { let gk = g(k); if gk < 0.0 { lo = k; glo = gk } else { hi = k; ghi = gk } } } } }
                if ghi - glo > 1e-12 { lo + (hi - lo) * (-glo / (ghi - glo)).clamp(0.0, 1.0) } else { hi } } };
            let p = la + ab * t; let q = p.clamp(-h, h);
            let d = p - q; let l = d.length(); if l > 1e-5 { return (l < r).then(|| (rot * (d / l), r - l)) }
            // segment passes through the box: push out along the axis needing least travel for the whole segment
            let (mn, mx) = (la.min(lb), la.max(lb)); let mut best = (Vec3::Y, f32::MAX); for ax in 0..3 { for (sg, dep) in [(1.0, h[ax] - mn[ax]), (-1.0, mx[ax] + h[ax])] { if dep < best.1 { let mut n = Vec3::ZERO; n[ax] = sg; best = (n, dep) } } } Some((rot * best.0, best.1 + r)) }
        Shape::Cyl { c, r: q, h } => { let y = (c.y + h * 0.5).clamp(a.y.min(b.y), a.y.max(b.y)); let p = seg(vec3(c.x, y, c.z)); let rad = vec2(p.x - c.x, p.z - c.z); let l = rad.length(); let cy = p.y.clamp(c.y, c.y + h); let dy = p.y - cy;
            if l <= q && dy == 0.0 { let side = q - l; let up = c.y + h - a.y.min(b.y); if up < side { return Some((Vec3::Y, up + r)) } let n = if l > 1e-5 { rad / l } else { Vec2::X }; return Some((vec3(n.x, 0.0, n.y), side + r)) }
            let k = if l > q { rad * (q / l) } else { rad }; let d = vec3(rad.x - k.x, dy, rad.y - k.y); let l2 = d.length(); (l2 < r && l2 > 1e-6).then(|| (d / l2, r - l2)) }
    }
}

impl PhysWorld {
    pub fn new(hf: HeightField) -> Self { PhysWorld { hf, cols: vec![], free: vec![], grid: HashMap::new() } }
    /// Add one primitive, transformed by a similarity (translation, rotation, uniform scale).
    pub fn add(&mut self, s: &Shape, pos: Vec3, rot: Quat, scale: f32, owner: Owner) -> ColliderId {
        let shape = xform(s, pos, rot, scale); let (lo, hi) = aabb(&shape); let c = Some(Col { shape, owner, lo, hi });
        let id = if let Some(i) = self.free.pop() { self.cols[i as usize] = c; i } else { self.cols.push(c); self.cols.len() as u32 - 1 };
        for k in cells(lo, hi) { self.grid.entry(k).or_default().push(id) } ColliderId(id)
    }
    pub fn add_all(&mut self, s: &[Shape], pos: Vec3, rot: Quat, scale: f32, owner: Owner) -> Vec<ColliderId> { s.iter().map(|s| self.add(s, pos, rot, scale, owner)).collect() }
    pub fn remove(&mut self, id: ColliderId) { if let Some(c) = self.cols[id.0 as usize].take() { for k in cells(c.lo, c.hi) { if let Some(v) = self.grid.get_mut(&k) { v.retain(|x| *x != id.0) } } self.free.push(id.0) } }
    /// Take a primitive out for a while. Nothing meets it any more, but its number and its place in the order stay reserved for `put_back`.
    pub fn lift(&mut self, id: ColliderId) -> Option<Lifted> { Some(Lifted { id, col: self.cols.get_mut(id.0 as usize)?.take()? }) }
    /// Put back what `lift` took out: every query answers as if it had never been away.
    pub fn put_back(&mut self, l: Lifted) -> ColliderId { if let Some(c) = self.cols.get_mut(l.id.0 as usize) { *c = Some(l.col) } l.id }
    pub fn ground(&self, x: f32, z: f32) -> f32 { self.hf.height(x, z) }
    /// Nearest hit against terrain + colliders. `d` must be unit length. `skip` returns true for owners to ignore.
    pub fn raycast(&self, o: Vec3, d: Vec3, max: f32, skip: impl Fn(Owner) -> bool) -> Option<RayHit> {
        let mut best = self.ray_terrain(o, d, max); let mut far = best.map_or(max, |b| b.t);
        let (mut x, mut z) = ((o.x / CELL).floor() as i32, (o.z / CELL).floor() as i32); let (sx, sz) = (if d.x >= 0.0 { 1 } else { -1 }, if d.z >= 0.0 { 1 } else { -1 });
        let nx = |x: i32| if d.x.abs() < 1e-9 { f32::MAX } else { ((x + (sx > 0) as i32) as f32 * CELL - o.x) / d.x }; let nz = |z: i32| if d.z.abs() < 1e-9 { f32::MAX } else { ((z + (sz > 0) as i32) as f32 * CELL - o.z) / d.z };
        let mut entry = 0.0f32;
        while entry <= far { if let Some(v) = self.grid.get(&(x, z)) { for &i in v { let Some(c) = &self.cols[i as usize] else { continue }; if skip(c.owner) { continue } if let Some((t, n)) = ray_shape(&c.shape, o, d, far) { if t < far || best.is_none() { far = t; best = Some(RayHit { t, pos: o + d * t, nrm: n, owner: c.owner }) } } } }
            let (tx, tz) = (nx(x), nz(z)); if tx < tz { entry = tx; x += sx } else { entry = tz; z += sz } if entry == f32::MAX { break } }
        best
    }
    fn ray_terrain(&self, o: Vec3, d: Vec3, max: f32) -> Option<RayHit> {
        let f = |t: f32| { let p = o + d * t; p.y - self.hf.height(p.x, p.z) }; let mut a = 0.0; let mut fa = f(0.0); if fa < 0.0 { return None }
        while a < max { let step = (fa * 0.5).clamp(self.hf.spacing * 0.5, 16.0); let b = (a + step).min(max); let fb = f(b); if fb < 0.0 { let (mut lo, mut hi) = (a, b); for _ in 0..12 { let m = (lo + hi) * 0.5; if f(m) < 0.0 { hi = m } else { lo = m } } let p = o + d * lo; return Some(RayHit { t: lo, pos: p, nrm: self.hf.normal(p.x, p.z), owner: Owner::Terrain }) } if b >= max { break } a = b; fa = fb } None
    }
    pub fn line_clear(&self, a: Vec3, b: Vec3, skip: impl Fn(Owner) -> bool) -> bool { let d = b - a; let l = d.length(); l < 1e-4 || self.raycast(a, d / l, l - 1e-3, skip).is_none() }
    /// All primitive contacts of a capsule (not terrain; use `ground`).
    pub fn capsule_contacts(&self, a: Vec3, b: Vec3, r: f32, out: &mut Vec<Contact>, skip: impl Fn(Owner) -> bool) {
        out.clear(); let (lo, hi) = (a.min(b) - r, a.max(b) + r); let mut seen: Vec<u32> = vec![];
        for k in cells(lo, hi) { if let Some(v) = self.grid.get(&k) { for &i in v { let Some(c) = &self.cols[i as usize] else { continue }; if c.lo.cmpgt(hi).any() || c.hi.cmplt(lo).any() || skip(c.owner) || seen.contains(&i) { continue } seen.push(i); if let Some((nrm, depth)) = capsule_shape(&c.shape, a, b, r) { out.push(Contact { nrm, depth, owner: c.owner }) } } } }
    }
    /// Every primitive whose AABB overlaps the box, each exactly once, without allocating (beyond growing `out`). Lets callers do one broadphase per tick and many narrow tests.
    pub fn gather(&self, lo: Vec3, hi: Vec3, out: &mut Vec<Near>) {
        out.clear(); let q = (lo / CELL).floor().as_ivec3();
        for k in cells(lo, hi) { if let Some(v) = self.grid.get(&k) { for &i in v { let Some(c) = &self.cols[i as usize] else { continue }; if c.lo.cmpgt(hi).any() || c.hi.cmplt(lo).any() { continue }
            // a primitive spanning several cells is reported only from the first cell shared with the query
            let f = (c.lo / CELL).floor().as_ivec3(); if (f.x.max(q.x), f.z.max(q.z)) != k { continue } out.push(Near { shape: c.shape, owner: c.owner, lo: c.lo, hi: c.hi }) } } }
    }
    /// Owners whose AABB overlaps the box.
    pub fn overlap_owners(&self, lo: Vec3, hi: Vec3) -> Vec<Owner> { let mut o = vec![]; for k in cells(lo, hi) { if let Some(v) = self.grid.get(&k) { for &i in v { if let Some(c) = &self.cols[i as usize] { if !(c.lo.cmpgt(hi).any() || c.hi.cmplt(lo).any()) && !o.contains(&c.owner) { o.push(c.owner) } } } } } o }
}
#[cfg(test)]
mod t { use super::*;
    #[test] fn rays_and_capsules() { let mut w = PhysWorld::new(HeightField::flat(65, 4.0, 0.0)); let id = w.add(&Shape::boxy(vec3(0., 2., 0.), vec3(5., 4., 0.3)), vec3(20., 0., -10.), Quat::IDENTITY, 1.0, Owner::Piece(1));
        let h = w.raycast(vec3(20., 1.5, 10.), -Vec3::Z, 100., |_| false).unwrap(); assert!((h.t - 19.85).abs() < 1e-3 && h.owner == Owner::Piece(1)); let g = w.raycast(vec3(0., 10., 0.), vec3(0.6, -0.8, 0.), 100., |_| false).unwrap(); assert!((g.t - 12.5).abs() < 0.05);
        let mut c = vec![]; w.capsule_contacts(vec3(20., 0.4, -9.6), vec3(20., 1.4, -9.6), 0.4, &mut c, |_| false); assert!(c.len() == 1 && (c[0].depth - 0.15).abs() < 1e-3 && c[0].nrm.z > 0.99); w.remove(id); assert!(w.raycast(vec3(20., 1.5, 10.), -Vec3::Z, 60., |_| false).is_none()); } 
    /// Exact capsule-box distance against dense sampling of the segment, for random orientations.
    #[test] fn capsule_box_matches_brute_force() { let mut g = crate::math::Rng::new(5); let mut hits = 0;
        for _ in 0..20000 { let rot = if g.chance(0.3) { Quat::from_rotation_y(g.range(0., 6.)) } else { Quat::from_euler(EulerRot::YXZ, g.range(0., 6.), g.range(-1.5, 1.5), g.range(-1.5, 1.5)) }; let h = vec3(g.range(0.05, 3.), g.range(0.05, 3.), g.range(0.05, 3.)); let c = vec3(g.range(-2., 2.), g.range(-2., 3.), g.range(-2., 2.));
            let (a, b) = (vec3(0., 0.4, 0.), vec3(0., 1.4, 0.)); let r = 0.38; let i = rot.inverse(); let mut m = f32::MAX; for k in 0..=400 { let p = i * (a.lerp(b, k as f32 / 400.) - c); m = m.min((p - p.clamp(-h, h)).length()) }
            match capsule_shape(&Shape::Box { c, h, rot }, a, b, r) { Some((n, d)) => { hits += 1; assert!(n.is_normalized() && d > 0.0); if m > 0.004 { assert!((d - (r - m)).abs() < 0.004, "{d} vs {}", r - m) } else { assert!(d > r - 0.005) } } None => assert!(m > r - 0.001, "missed contact at {m}") } }
        assert!(hits > 3000); }
    #[test] fn ray_in_face_plane_and_gather() { let b = Shape::boxy(Vec3::ZERO, Vec3::splat(2.0)); for x in [-1.0f32, 1.0] { if let Some((t, n)) = ray_shape(&b, vec3(x, 0., 5.), -Vec3::Z, 100.) { assert!(t.is_finite() && n.is_finite()) } } assert!((ray_shape(&b, vec3(0., 0., 5.), -Vec3::Z, 100.).unwrap().0 - 4.0).abs() < 1e-4);
        let mut w = PhysWorld::new(HeightField::flat(65, 4.0, 0.0)); w.add(&Shape::boxy(Vec3::ZERO, vec3(60., 1., 60.)), Vec3::ZERO, Quat::IDENTITY, 1.0, Owner::Piece(1)); w.add(&Shape::boxy(Vec3::ZERO, Vec3::ONE), vec3(8., 0., 8.), Quat::IDENTITY, 1.0, Owner::Piece(2)); w.add(&Shape::boxy(Vec3::ZERO, Vec3::ONE), vec3(40., 0., 8.), Quat::IDENTITY, 1.0, Owner::Piece(3));
        let mut o = vec![]; w.gather(vec3(-10., -1., -10.), vec3(12., 1., 12.), &mut o); assert_eq!(o.len(), 2); }
}
