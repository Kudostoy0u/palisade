//! Cheap secondary motion for things that are not cloth. A `Chain` is a string of links hanging from a joint (strap end, tassel, plait, antenna, plumb
//! line); a `Bounce` is one stiff thing on a damped spring (pack, pouch, tool). Both return additive model-space transforms.
use crate::wind::*;
use glam::*;

/// The actor's motion as felt by whatever hangs on it. Update once per actor and frame, then hand it to all its chains and bounces.
#[derive(Clone, Copy, Debug)]
pub struct Motion { root: Mat4, vel: Vec3, /// velocity change this frame, model axes, capped
    pub dv: Vec3, /// airflow at the actor, model axes
    pub flow: Vec3, /// gravity direction, model axes
    pub down: Vec3, /// 1 = the gusts of `wind::flutter` are felt in full: there is a breeze, and the wearer stands or strolls
    pub breeze: f32, time: f32, turn: Mat3, dt: f32, fresh: bool }
impl Default for Motion { fn default() -> Self { Motion { root: Mat4::IDENTITY, vel: Vec3::ZERO, dv: Vec3::ZERO, flow: Vec3::ZERO, down: Vec3::NEG_Y, breeze: 0.0, time: 0.0, turn: Mat3::IDENTITY, dt: 0.0, fresh: true } } }
impl Motion {
    pub fn reset(&mut self) { self.fresh = true }
    pub fn update(&mut self, root: Mat4, wind: &Wind, time: f32, dt: f32) {
        if !(dt.is_finite() && time.is_finite() && root.to_cols_array().iter().all(|x| x.is_finite())) || dt <= 1e-5 { self.dt = 0.0; return } let dt = dt.clamp(1e-3, 0.1); let p = root.w_axis.truncate(); let r = Mat3::from_quat(Quat::from_mat4(&root).normalize());
        let mv = (p - self.root.w_axis.truncate()) / dt; if mv.length() > 110.0 && mv.length() * dt > 2.0 { self.fresh = true } let v0 = self.vel; self.vel = if self.fresh { Vec3::ZERO } else { v0 + (mv - v0) * (1.0 - (-dt / 0.030).exp()) };
        let d = if self.fresh { Vec3::ZERO } else { self.vel - v0 }; let ri = r.transpose(); let r0 = Mat3::from_quat(Quat::from_mat4(&self.root).normalize()); self.dv = ri * (d / (1.0 + d.length() / 3.5)); self.flow = ri * soften(wind.at(p, time) - self.vel); self.down = ri * Vec3::NEG_Y;
        self.turn = if self.fresh { Mat3::IDENTITY } else { ri * r0 }; self.root = root; self.dt = dt; self.fresh = false;
        // calm air moves nothing, and from a run on the airflow itself does it
        self.time = time; self.breeze = wind.mean.length().min(1.0) * (1.0 - ((self.vel.length() - 2.0) / 3.0).clamp(0.0, 1.0));
    }
}

/// The nearest point on the axis of a capsule, and the capsule's radius there.
fn nearest(c: &crate::Capsule, p: Vec3) -> (Vec3, f32) { let ab = c.b - c.a; let t = ((p - c.a).dot(ab) / ab.length_squared().max(1e-8)).clamp(0.0, 1.0); (c.a + ab * t, c.ra + (c.rb - c.ra) * t) }

/// Turns a link of length `len` about `root` just so far that its end `q` leaves a ball of radius `r` round `at`. The length stays, so there is nothing to correct afterwards.
fn turn_clear(root: Vec3, q: Vec3, len: f32, at: Vec3, r: f32) -> Vec3 {
    let to = at - root; let l = to.length(); if l < 1e-4 { return q }
    let to = to / l; let cos = ((len * len + l * l - r * r) / (2.0 * len * l)).clamp(-1.0, 1.0); let d = q - root;
    root + (to * cos + (d - to * d.dot(to)).normalize_or(to.any_orthonormal_vector()) * (1.0 - cos * cos).sqrt()) * len
}

/// Turns a link so that it reaches only `most` along `ahead`. The length stays.
fn level(d: Vec3, len: f32, ahead: Vec3, most: f32) -> Vec3 {
    let most = most.clamp(-len, len);
    ahead * most + (d - ahead * d.dot(ahead)).normalize_or(ahead.any_orthonormal_vector()) * (len * len - most * most).max(0.0).sqrt()
}

/// `points`: rest positions in bind-pose model space, first one fixed to `joint`.
#[derive(Clone, Debug)]
pub struct Chain { pub joint: u8, points: Vec<Vec3>, /// pull toward the animated shape, 1/s2: 0 = plumb line, 60 = plait, 900 = antenna
    pub stiff: f32, /// speed loss, 1/s
    pub damp: f32, /// response to airflow, 1/s (0.1 lead, 1 strap, 3 ribbon)
    pub air: f32, /// 1 = hangs, 0 = weightless
    pub weight: f32, /// largest bend away from the animated direction, radians
    pub limit: f32, /// how much stiffer the first link is than the last: 1 = all alike
    pub root: f32, /// the rest shape already hangs, so gravity only acts when the joint tilts
    pub hung: bool, /// the hardest jolt of the wearer that gets through, m/s2: a stop within a frame would whip hair over the face
    pub jolt: f32, /// the fastest swing of the joint that hair may lag behind, m/s: beyond it, as when a dive ends under the glider, the joint takes it along
    pub swing: f32, /// fastest it is seen to move against its joint, m/s: a strand that flips over a shoulder takes a few pictures for it
    pub ease: f32, /// drag grows with the wind: this much more for every m/s above a brisk walk, so that hair hangs in a breeze and streams in a sprint
    pub rush: f32, /// how far a link may swing in front of the chain's own root, metres as the joint sees it: hair thrown forward by a stop stays off the face
    pub front: f32, /// weight that tells only in a strong wind, m/s2 at the tip: hair modelled as flying then streams in an arc instead of standing out like a board
    pub heft: f32, /// no link rises above level, unless it does at rest: when the head drops, as at the start of a slide, the hair would stand up like a block
    pub low: bool, /// gusts that shake a tail flying at rest, m/s2 at the tip
    pub gale: f32, /// how much later than others this one feels them, seconds
    pub lag: f32, shown: Vec<Vec3>, seat: Vec<Vec3>, /// per point and `keep_out` capsule: how close the rest shape comes to it, metres, see `clear`
    clear: Vec<f32>, x: Vec<Vec3>, v: Vec<Vec3>, out: Vec<Mat4>, fresh: bool }
impl Chain {
    pub fn new(joint: u8, points: Vec<Vec3>) -> Chain { let n = points.len().max(2); let mut points = points; while points.len() < n { points.push(points.last().map_or(Vec3::ZERO, |p| *p - Vec3::Y * 0.1)) } Chain { joint, x: points.clone(), v: vec![Vec3::ZERO; n], out: vec![Mat4::IDENTITY; n - 1], points, stiff: 60.0, damp: 2.5, air: 1.0, weight: 1.0, limit: 1.2, root: 1.0, hung: false, jolt: 1e4, swing: 1e4, ease: 1e4, rush: 0.0, front: 1e4, heft: 0.0, low: false, gale: 0.0, lag: 0.0, shown: vec![], seat: vec![], clear: vec![], fresh: true } }
    /// Tells the chain which capsules it will be given to keep out of, in bind-pose model space. What already touches at rest is then not pushed away.
    pub fn clear(mut self, bodies: &[crate::Capsule]) -> Chain { self.clear = self.points.iter().flat_map(|p| bodies.iter().map(|c| { let (at, r) = nearest(c, *p); (p.distance(at) - r).min(0.0) })).collect(); self }
    pub fn strap(joint: u8, points: Vec<Vec3>) -> Chain { Chain { stiff: 8.0, damp: 2.0, air: 1.0, limit: 1.5, ..Chain::new(joint, points) } }
    pub fn hair(joint: u8, points: Vec<Vec3>) -> Chain { Chain { stiff: 190.0, damp: 16.0, air: 2.2, weight: 0.8, limit: 1.25, root: 2.2, hung: true, jolt: 32.0, swing: 4.0, ease: 8.0, rush: 0.26, front: 0.02, ..Chain::new(joint, points) } }
    /// Hair worn open: lighter than a tied tail, so its tips trail.
    pub fn open_hair(joint: u8, points: Vec<Vec3>) -> Chain { Chain { air: 3.2, ..Chain::hair(joint, points) } }
    /// A tail that streams even in its rest shape.
    pub fn flying_hair(joint: u8, points: Vec<Vec3>) -> Chain { Chain { heft: 45.0, low: true, gale: 30.0, ..Chain::hair(joint, points) } }
    /// Ends of a headscarf: cloth, lighter and looser than hair.
    pub fn scarf(joint: u8, points: Vec<Vec3>) -> Chain { Chain { stiff: 140.0, damp: 12.0, rush: 0.12, root: 1.6, ..Chain::hair(joint, points) } }
    pub fn antenna(joint: u8, points: Vec<Vec3>) -> Chain { Chain { stiff: 900.0, damp: 3.0, air: 0.3, weight: 0.1, limit: 0.5, ..Chain::new(joint, points) } }
    pub fn plumb(joint: u8, points: Vec<Vec3>) -> Chain { Chain { stiff: 0.0, damp: 0.7, air: 0.06, limit: 2.0, ..Chain::new(joint, points) } }
    pub fn reset(&mut self) { self.fresh = true }
    /// `bones`: this frame's skinning matrices in model space. `keep_out`: posed capsules in model space (usually none or the nearest one).
    pub fn update(&mut self, m: &Motion, bones: &[Mat4], keep_out: &[crate::Capsule]) {
        let b = bones.get(self.joint as usize).copied().unwrap_or(Mat4::IDENTITY); if m.dt <= 0.0 || !b.to_cols_array().iter().all(|x| x.is_finite()) { return } let n = self.points.len(); let goal = |k: usize| b.transform_point3(self.points[k]);
        if self.fresh || m.fresh { for k in 0..n { self.x[k] = goal(k); self.v[k] = Vec3::ZERO } self.seat.clear(); self.shown.clear(); self.fresh = false } let steps = (m.dt * 120.0).round().clamp(1.0, 12.0); let h = m.dt / steps; let from = self.x[0]; let to = goal(0);
        if self.seat.len() == n { for k in 1..n { let way = goal(k) - m.turn * self.seat[k]; let far = way.length(); let free = self.swing * m.dt; if far > free { self.x[k] += m.turn.inverse() * (way * (1.0 - free / far)) } } }
        self.seat.clear(); self.seat.extend((0..n).map(goal));
        let jolt = m.dv.clamp_length_max(self.jolt * m.dt);
        for k in 1..n { self.x[k] = m.turn * self.x[k]; self.v[k] = m.turn * self.v[k] - jolt } let from = m.turn * from; let keep = (-self.damp * h).exp(); let wind = 1.0 - (-self.air * (1.0 + self.rush * (m.flow.length() - 3.0).max(0.0)) * h).exp(); let still = if self.hung { b.transform_vector3(Vec3::NEG_Y).normalize_or(Vec3::NEG_Y) } else { Vec3::ZERO };
        let heft = self.heft * ((m.flow.length() - 3.0) / 4.0).clamp(0.0, 1.0);
        let ahead = b.transform_vector3(Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
        let shake = if self.gale * m.breeze > 0.0 {
            let (rise, sway) = flutter(m.time - self.lag);
            let across = (goal(n - 1) - to).cross(m.down).normalize_or(Vec3::Z);
            (across * (sway * 0.7) - m.down * rise) * (self.gale * m.breeze)
        } else { Vec3::ZERO };
        for s in 0..steps as usize { self.x[0] = from.lerp(to, (s + 1) as f32 / steps);
            for k in 1..n {
                let p = self.x[k]; let up = goal(k) - goal(k - 1); let len = up.length().max(1e-4); let dir = up / len; let rest = self.x[k - 1] + up; let pull = self.stiff * (1.0 + (self.root - 1.0) * (n - 1 - k) as f32 / (n - 2).max(1) as f32) * h; self.v[k] = (self.v[k] + (m.flow - self.v[k]) * wind + (m.down - still) * (9.81 * self.weight * h) + (m.down * heft + shake) * (k as f32 / (n - 1) as f32 * h) + (rest - p) * (pull / (1.0 + pull * h))) * keep; let mut q = p + self.v[k] * h;
                let mut d = (q - self.x[k - 1]).normalize_or(dir); let cs = d.dot(dir).clamp(-1.0, 1.0); if cs.acos() > self.limit { let ax = dir.cross(d).normalize_or(dir.any_orthonormal_vector()); d = Quat::from_axis_angle(ax, self.limit) * dir }
                if self.low { let most = (-dir.dot(m.down)).max(0.0); if -d.dot(m.down) > most { d = level(d, 1.0, -m.down, most) } }
                // out of the body last, and more than once: between two capsules the way out of one can lead into the other
                q = self.x[k - 1] + d * len; for _ in 0..3 { let mut hit = false; let most = (self.x[0] - self.x[k - 1]).dot(ahead) + self.front.max(self.points[0].z - self.points[k].z); if (q - self.x[k - 1]).dot(ahead) > most + 1e-4 { q = self.x[k - 1] + level(q - self.x[k - 1], len, ahead, most); hit = true } for (i, c) in keep_out.iter().enumerate() { let (at, r) = nearest(c, q); let r = r + self.clear.get(k * keep_out.len() + i).copied().unwrap_or(0.0); if q.distance_squared(at) < r * r * 0.9999 { q = turn_clear(self.x[k - 1], q, len, at, r); hit = true } } if !hit { break } }
                self.v[k] = ((q - p) / h).clamp_length_max(16.0); self.x[k] = q; } }
        if !self.x.iter().all(|x| x.is_finite()) { self.reset(); for o in &mut self.out { *o = Mat4::IDENTITY } return }
        // what is drawn, as the joint sees it
        let back = b.inverse(); let most = self.ease * m.dt; if self.shown.len() != n || !back.is_finite() { self.shown.clear(); self.shown.extend(self.x.iter().map(|x| back.transform_point3(*x))) }
        for (s, x) in self.shown.iter_mut().zip(&self.x) { *s += (back.transform_point3(*x) - *s).clamp_length_max(most) } if !self.shown.iter().all(|x| x.is_finite()) { self.shown.clear(); return }
        let at = |k: usize| b.transform_point3(self.shown[k]);
        for k in 0..n - 1 { let (a, c) = (goal(k), goal(k + 1)); let q = Quat::from_rotation_arc((c - a).normalize_or(Vec3::NEG_Y), (at(k + 1) - at(k)).normalize_or(Vec3::NEG_Y)); self.out[k] = Mat4::from_translation(at(k)) * Mat4::from_quat(q) * Mat4::from_translation(-a) }
    }
    /// One additive transform per link: drawn matrix = `links()[k] * animated matrix`.
    pub fn links(&self) -> &[Mat4] { &self.out }
    /// Shortcut for links that are joints of the skeleton (Back1.., HairA): multiplies them into the palette.
    pub fn apply(&self, bones: &mut [Mat4], joints: &[u8]) { for (o, j) in self.out.iter().zip(joints) { if let Some(b) = bones.get_mut(*j as usize) { *b = *o * *b } } }
    pub fn points(&self) -> &[Vec3] { &self.x }
    /// The points as drawn, bind-pose model space of the joint.
    pub fn drawn(&self) -> &[Vec3] { &self.shown }
}

/// A stiff thing that lags, sinks on landing and rocks about its hanging point.
#[derive(Clone, Copy, Debug)]
pub struct Bounce { pub joint: u8, /// hanging point, bind-pose model space
    pub pivot: Vec3, /// centre of mass, same space
    pub heart: Vec3, /// own frequency, Hz (pack 3.2, full pouch 4.5, light tool 2.2)
    pub hz: f32, /// 1 = no overshoot, 0.3 = lively
    pub ratio: f32, /// metres and radians it may leave its place by
    pub travel: f32, pub tilt: f32, x: Vec3, v: Vec3, a: Vec3, w: Vec3, last: Vec3, fresh: bool }
impl Bounce {
    pub fn new(joint: u8, pivot: Vec3, heart: Vec3) -> Bounce { Bounce { joint, pivot, heart, hz: 3.2, ratio: 0.42, travel: 0.022, tilt: 0.16, x: Vec3::ZERO, v: Vec3::ZERO, a: Vec3::ZERO, w: Vec3::ZERO, last: Vec3::ZERO, fresh: true } }
    pub fn pack(joint: u8, pivot: Vec3, heart: Vec3) -> Bounce { Bounce::new(joint, pivot, heart) }
    pub fn pouch(joint: u8, pivot: Vec3, heart: Vec3) -> Bounce { Bounce { hz: 4.2, ratio: 0.35, travel: 0.010, tilt: 0.35, ..Bounce::new(joint, pivot, heart) } }
    pub fn reset(&mut self) { self.fresh = true }
    /// Additive transform: drawn matrix = result * animated matrix of the joint or attachment.
    pub fn update(&mut self, m: &Motion, bones: &[Mat4]) -> Mat4 {
        let b = bones.get(self.joint as usize).copied().unwrap_or(Mat4::IDENTITY); let (piv, heart) = (b.transform_point3(self.pivot), b.transform_point3(self.heart)); if !(piv.is_finite() && heart.is_finite()) { return Mat4::IDENTITY }
        if self.fresh || m.fresh { (self.x, self.v, self.a, self.w, self.last, self.fresh) = (Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, Vec3::ZERO, heart, false); return Mat4::IDENTITY }
        if m.dt > 0.0 {
            // what the place it hangs on did this frame, seen by the hanging thing
            let kick = -(heart - self.last) - m.dv * m.dt; self.last = heart; let arm = heart - piv; let l2 = arm.length_squared().max(1e-4); self.x += kick.clamp_length_max(0.2); self.a += arm.cross(kick) / l2; let lean = arm.cross(m.flow * 0.0022) / l2 * self.tilt;
            let om = self.hz * std::f32::consts::TAU; let n = (m.dt * 240.0).ceil().clamp(1.0, 24.0); let h = m.dt / n; for _ in 0..n as usize { self.v += (-self.x * om * om - self.v * 2.0 * self.ratio * om) * h; self.x += self.v * h; self.w += ((lean - self.a) * om * om - self.w * 2.0 * self.ratio * om) * h; self.a += self.w * h }
            let l = self.x.length(); if l > self.travel { self.x *= self.travel / l; self.v *= 0.6 } let l = self.a.length(); if l > self.tilt { self.a *= self.tilt / l; self.w *= 0.6 } if !(self.x.is_finite() && self.v.is_finite() && self.a.is_finite() && self.w.is_finite()) { self.fresh = true; return Mat4::IDENTITY }
        }
        Mat4::from_translation(piv + self.x) * Mat4::from_quat(Quat::from_scaled_axis(self.a)) * Mat4::from_translation(-piv)
    }
}
