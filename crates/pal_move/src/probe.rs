//! Geometry queries shared by the controller and the camera. All work on a list of nearby primitives gathered once.
use crate::*;

/// cos(MAX_SLOPE_DEG)
pub const WALK_COS: f32 = 0.642_787_6;

pub(crate) struct Near3<'a> { pub shapes: &'a [Near], pub hf: &'a HeightField, pub water: f32, /// for the camera's boom: posts, rails and small things of the world do not count
    pub lens: bool, /// the vehicle somebody sits in: not there for his camera and his aim
    pub own: Option<Owner>, /// house walls the view passes through at the moment
    pub past: [Option<Owner>; 3] }

/// Half the width of the thickest rail or beam that does not hold the camera, and of the thickest upright post or trunk (32 cm across: cargo lines, porches, fences).
/// Lying things keep the smaller limit: the floor strips around a stairwell are 25 cm thick, and nobody may look under a floor.
const SLIM: f32 = 0.12;
const POST: f32 = 0.16;
/// And of the thickest round trunk or mast: one behind a running player would push the lens into his neck.
const TRUNK: f32 = 0.5;
/// Too slim or too small to hide anybody: the view passes by it (and what is drawn there fades) instead of being pushed in. Never something a player built.
pub(crate) fn slight(c: &Near) -> bool {
    if matches!(c.owner, Owner::Piece(_) | Owner::Terrain) { return false }
    let tall = c.hi.y - c.lo.y; let slim = |half: f32| if tall >= half * 1.9 { POST } else { SLIM };
    match c.shape { Shape::Box { h, .. } => { let hi = h.max_element(); let lo = h.min_element(); hi <= 0.3 || h.x + h.y + h.z - hi - lo <= slim(hi) } Shape::Cyl { r, .. } => r <= if tall >= r * 4.0 { TRUNK } else { SLIM }, Shape::Sphere { r, .. } => r <= 0.3 }
}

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

/// A natural hillside loses traction above 40 degrees. Use the actual triangle:
/// averaging with a neighbouring flat terrace used to make cliff edges walkable.
pub(crate) const TERRAIN_COS: f32 = 0.766_0;
pub fn steep_terrain(hf: &HeightField, x: f32, z: f32) -> bool {
    terrain(hf, x, z).1.y < TERRAIN_COS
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
    pub fn walkable(&self, s: &Surf, feet: f32) -> bool {
        if s.on == Some(Owner::Terrain) { s.n.y >= TERRAIN_COS } else { s.n.y >= WALK_COS || s.top <= feet + STEP_UP }
    }
    /// The body's capsule starts a step above the feet and is round there, so something a little too high to step on (a seat, a tub, a log) would only meet
    /// its tip. Shins: a flat-bottomed ring of radius `r` against upright things whose top lies between a step and the full width of the capsule.
    pub fn shins(&self, x: f32, z: f32, feet: f32, r: f32) -> Option<(Vec3, f32)> {
        let (lo, hi) = (feet + STEP_UP + 0.02, feet + STEP_UP + RADIUS); let mut best: Option<(Vec3, f32)> = None;
        for c in self.shapes { if c.hi.y <= lo || c.hi.y >= hi || c.lo.y > feet + STEP_UP || x + r < c.lo.x || x - r > c.hi.x || z + r < c.lo.z || z - r > c.hi.z { continue }
            let hit = match c.shape {
                Shape::Box { c: o, h, rot } if (rot * Vec3::Y).y > 0.97 => { let ax = rot * Vec3::X; let a = vec2(ax.x, ax.z).normalize_or(Vec2::X); let b = vec2(-a.y, a.x); let o = o + rot * Vec3::Y * h.y; let d = vec2(x - o.x, z - o.z); let q = vec2(d.dot(a), d.dot(b));
                    // a leaning floor: what counts is the height of its top at the nearest point, not at its far edge
                    let up = rot * Vec3::Y; let m = o; let g = q.clamp(-vec2(h.x, h.z), vec2(h.x, h.z)); let w = a * g.x + b * g.y; if m.y - (up.x * (w.x + o.x - m.x) + up.z * (w.y + o.z - m.z)) / up.y <= lo { continue }
                    let e = q.abs() - vec2(h.x, h.z); let sg = vec2(if q.x < 0.0 { -1.0 } else { 1.0 }, if q.y < 0.0 { -1.0 } else { 1.0 });
                    let (n, out) = if e.max_element() > 0.0 { let g = e.max(Vec2::ZERO); let l = g.length(); (g / l * sg, l) } else if e.x > e.y { (vec2(sg.x, 0.0), e.x) } else { (vec2(0.0, sg.y), e.y) }; (a * n.x + b * n.y, r - out) }
                Shape::Cyl { c: o, r: cr, .. } => { let d = vec2(x - o.x, z - o.z); let l = d.length(); (if l > 1e-4 { d / l } else { Vec2::X }, r - (l - cr)) }
                _ => continue };
            if hit.1 > best.map_or(0.0005, |b| b.1) { best = Some((vec3(hit.0.x, 0.0, hit.0.y), hit.1)) } } best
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
    pub fn clearance(&self, p: Vec3) -> f32 { self.clearance_past(p, None) }
    pub fn clearance_past(&self, p: Vec3, skip: Option<Owner>) -> f32 { let (h, n) = terrain(self.hf, p.x, p.z); let mut d = (p.y - h) * n.y; for c in self.shapes { if skip == Some(c.owner) || self.past.contains(&Some(c.owner)) { continue }
        // AABB distance is a cheap lower bound
        if (c.lo - p).max(p - c.hi).max_element() >= d || (self.lens && slight(c)) || (self.own.is_some() && self.own == Some(c.owner)) { continue } d = d.min(sdf(&c.shape, p)) } d }
    /// Sweep a sphere from `o` along unit `d`: how far the centre can travel (<= max) while keeping `r` clear.
    pub fn sweep(&self, o: Vec3, d: Vec3, max: f32, r: f32) -> f32 { self.sweep_past(o, d, max, r, None) }
    /// How far back a lens of clearance `r` may sit along `d`: the line to it must be free, the room only where the lens is. A door frame that brushes the shoulder does not hold it.
    pub fn boom(&self, o: Vec3, d: Vec3, max: f32, r: f32, skip: Option<Owner>) -> f32 {
        let near = self.sweep_past(o, d, max, r, skip); if near >= max || !self.lens { return near } let thin = (self.clearance_past(o, skip) * 0.9).min(BOOM_R); if thin < 0.02 { return near }
        self.room_before(o, d, self.sweep_past(o, d, max, thin, skip), near, r, skip)
    }
    /// The first place from `t` on along `d`, at most `to`, where it has room.
    pub fn room_after(&self, o: Vec3, d: Vec3, mut t: f32, to: f32, r: f32, skip: Option<Owner>) -> f32 { for _ in 0..60 { if t >= to { return to } let c = self.clearance_past(o + d * t, skip); if c >= r - 0.001 { return t } t += (r - c).max(0.015) } to }
    /// Does somebody's built piece cross the line?
    pub fn built_between(&self, a: Vec3, b: Vec3) -> bool { let d = b - a; let l = d.length(); l > 1e-3 && self.shapes.iter().any(|c| matches!(c.owner, Owner::Piece(_)) && ray_shape(&c.shape, a, d / l, l).is_some()) }
    /// The last place not beyond `t` along `d` where a lens of clearance `r` has room; `near` when there is none before that.
    pub fn room_before(&self, o: Vec3, d: Vec3, mut t: f32, near: f32, r: f32, skip: Option<Owner>) -> f32 { for _ in 0..40 { if t <= near { return near } let c = self.clearance_past(o + d * t, skip); if c >= r - 0.001 { return t } t -= (r - c).max(0.015) } near }
    /// The same with one owner's shapes left out.
    pub fn sweep_past(&self, o: Vec3, d: Vec3, max: f32, r: f32, skip: Option<Owner>) -> f32 {
        if max <= 1e-5 { return 0.0 } let mut t = 0.0; let mut c = self.clearance_past(o, skip); if c < r { return 0.0 }
        loop {
            // grazing walls keeps clearance ~r, so always advance a little and bisect when that turns out to be too much
            let n = (t + (c - r).max(0.04)).min(t + ((c - r) * 0.5).max(0.4)).min(max); let cn = self.clearance_past(o + d * n, skip);
            if cn < r { let (mut lo, mut hi) = (t, n); for _ in 0..12 { let m = (lo + hi) * 0.5; if self.clearance_past(o + d * m, skip) < r { hi = m } else { lo = m } } return lo }
            if n >= max { return max } t = n; c = cn;
        }
    }
}
/// Free room around the line from the shoulder to the lens.
const BOOM_R: f32 = 0.06;
