//! Geometry queries shared by the controller and the camera. All work on a list of nearby primitives gathered once.
use crate::*;

/// cos(MAX_SLOPE_DEG)
pub const WALK_COS: f32 = 0.642_787_6;

pub(crate) struct Near3<'a> { pub shapes: &'a [Near], pub hf: &'a HeightField, pub water: f32 }

/// A surface under a vertical line.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Surf { pub y: f32, pub n: Vec3, pub on: Option<Owner>, /// highest point of the primitive it belongs to
    pub top: f32, pub swim: bool }

/// Terrain height and exact triangle normal at a point.
pub(crate) fn terrain(hf: &HeightField, x: f32, z: f32) -> (f32, Vec3) {
    let s = hf.spacing; let p = (vec2(x, z) - hf.origin) / s; let f = p.floor(); let (i, j) = (f.x as i32, f.y as i32); let q = p - f;
    let (a, d) = (hf.at(i, j), hf.at(i + 1, j + 1));
    let (gx, gz) = if q.x > q.y { let b = hf.at(i + 1, j); (b - a, d - b) } else { let c = hf.at(i, j + 1); (d - c, c - a) };
    (a + gx * q.x + gz * q.y, vec3(-gx, s, -gz).normalize())
}

impl Near3<'_> {
    /// Highest surface in (.., from] under (x, z). Terrain always counts, even above `from` (being under the ground is never valid).
    pub fn column(&self, x: f32, z: f32, from: f32, to: f32) -> Option<Surf> {
        let (h, n) = terrain(self.hf, x, z);
        let mut best = (h >= to).then_some(Surf { y: h, n, on: Some(Owner::Terrain), top: f32::MAX, swim: false });
        if let Some(s) = self.shape_column(x, z, from, to) { if best.map_or(true, |b| s.y > b.y) { best = Some(s) } }
        let float = self.water - SWIM_DEPTH;
        if float >= to && float <= from && h < float && best.map_or(true, |b| b.y < float) { best = Some(Surf { y: float, n: Vec3::Y, on: None, top: float, swim: true }) }
        best
    }
    pub fn shape_column(&self, x: f32, z: f32, from: f32, to: f32) -> Option<Surf> {
        let mut best: Option<Surf> = None; let mut lo = to;
        for c in self.shapes {
            if x < c.lo.x || x > c.hi.x || z < c.lo.z || z > c.hi.z || c.hi.y < lo || c.lo.y > from { continue }
            // start just above the primitive when it ends below `from`: shorter rays are more precise
            let o = from.min(c.hi.y + 0.01);
            if let Some((t, n)) = ray_shape(&c.shape, vec3(x, o, z), -Vec3::Y, o - lo) { let y = o - t; if best.map_or(true, |b| y > b.y) { lo = y; best = Some(Surf { y, n, on: Some(c.owner), top: c.hi.y, swim: false }) } }
        }
        best
    }
    /// Can `s` carry someone whose feet are at `feet`? Steep faces of things low enough to step over count as steps.
    pub fn walkable(&self, s: &Surf, x: f32, z: f32, feet: f32) -> bool {
        s.n.y >= WALK_COS || if s.on == Some(Owner::Terrain) { self.hf.normal(x, z).y >= WALK_COS } else { s.top <= feet + STEP_UP }
    }
    /// Deepest overlap of the vertical capsule spanning [y0, y1] at (x, z).
    pub fn deepest(&self, x: f32, z: f32, y0: f32, y1: f32, min: f32, pick: impl Fn(Vec3) -> bool) -> Option<(Vec3, f32)> {
        let a = vec3(x, y0 + RADIUS, z); let b = vec3(x, (y1 - RADIUS).max(y0 + RADIUS), z); let (lo, hi) = (vec3(x - RADIUS, y0, z - RADIUS), vec3(x + RADIUS, b.y + RADIUS, z + RADIUS));
        let mut best: Option<(Vec3, f32)> = None;
        for c in self.shapes { if c.lo.cmpgt(hi).any() || c.hi.cmplt(lo).any() { continue }
            if let Some((n, d)) = capsule_shape(&c.shape, a, b, RADIUS) { if d > best.map_or(min, |b| b.1) && pick(n) { best = Some((n, d)) } } }
        best
    }
}

/// Signed distance from a point to a primitive (negative inside).
pub(crate) fn sdf(s: &Shape, p: Vec3) -> f32 {
    match *s {
        Shape::Box { c, h, rot } => { let q = (rot.inverse() * (p - c)).abs() - h; q.max(Vec3::ZERO).length() + q.max_element().min(0.0) }
        Shape::Sphere { c, r } => (p - c).length() - r,
        Shape::Cyl { c, r, h } => { let q = vec2(vec2(p.x - c.x, p.z - c.z).length() - r, (p.y - c.y - h * 0.5).abs() - h * 0.5); q.max(Vec2::ZERO).length() + q.max_element().min(0.0) }
    }
}
impl Near3<'_> {
    /// Distance from a point to the nearest geometry; terrain distance is measured to the local plane.
    pub fn clearance(&self, p: Vec3) -> f32 { let (h, n) = terrain(self.hf, p.x, p.z); let mut d = (p.y - h) * n.y; for c in self.shapes {
        // AABB distance is a cheap lower bound
        if (c.lo - p).max(p - c.hi).max_element() >= d { continue } d = d.min(sdf(&c.shape, p)) } d }
    /// Sweep a sphere from `o` along unit `d`: how far the centre can travel (<= max) while keeping `r` clear.
    pub fn sweep(&self, o: Vec3, d: Vec3, max: f32, r: f32) -> f32 {
        if max <= 1e-5 { return 0.0 } let mut t = 0.0; let mut c = self.clearance(o); if c < r { return 0.0 }
        loop {
            // grazing walls keeps clearance ~r, so always advance a little and bisect when that turns out to be too much
            let n = (t + (c - r).max(0.04)).min(t + ((c - r) * 0.5).max(0.4)).min(max); let cn = self.clearance(o + d * n);
            if cn < r { let (mut lo, mut hi) = (t, n); for _ in 0..12 { let m = (lo + hi) * 0.5; if self.clearance(o + d * m) < r { hi = m } else { lo = m } } return lo }
            if n >= max { return max } t = n; c = cn;
        }
    }
}
