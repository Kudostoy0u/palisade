//! Cheap secondary motion for things that are not cloth. A `Chain` is a string of links hanging from a joint (strap end, tassel, plait, antenna, plumb
//! line); a `Bounce` is one stiff thing on a damped spring (pack, pouch, tool). Both return additive model-space transforms.
use crate::wind::*;
use glam::*;

/// The actor's motion as felt by whatever hangs on it. Update once per actor and frame, then hand it to all its chains and bounces.
#[derive(Clone, Copy, Debug)]
pub struct Motion { root: Mat4, vel: Vec3, /// velocity change this frame, model axes, capped
    pub dv: Vec3, /// airflow at the actor, model axes
    pub flow: Vec3, /// gravity direction, model axes
    pub down: Vec3, turn: Mat3, dt: f32, fresh: bool }
impl Default for Motion { fn default() -> Self { Motion { root: Mat4::IDENTITY, vel: Vec3::ZERO, dv: Vec3::ZERO, flow: Vec3::ZERO, down: Vec3::NEG_Y, turn: Mat3::IDENTITY, dt: 0.0, fresh: true } } }
impl Motion {
    pub fn reset(&mut self) { self.fresh = true }
    pub fn update(&mut self, root: Mat4, wind: &Wind, time: f32, dt: f32) {
        if !(dt.is_finite() && time.is_finite() && root.to_cols_array().iter().all(|x| x.is_finite())) || dt <= 1e-5 { self.dt = 0.0; return } let dt = dt.clamp(1e-3, 0.1); let p = root.w_axis.truncate(); let r = Mat3::from_quat(Quat::from_mat4(&root).normalize());
        let mv = (p - self.root.w_axis.truncate()) / dt; if mv.length() > 110.0 && mv.length() * dt > 2.0 { self.fresh = true } let v0 = self.vel; self.vel = if self.fresh { Vec3::ZERO } else { v0 + (mv - v0) * (1.0 - (-dt / 0.030).exp()) };
        let d = if self.fresh { Vec3::ZERO } else { self.vel - v0 }; let ri = r.transpose(); let r0 = Mat3::from_quat(Quat::from_mat4(&self.root).normalize()); self.dv = ri * (d / (1.0 + d.length() / 3.5)); self.flow = ri * soften(wind.at(p, time) - self.vel); self.down = ri * Vec3::NEG_Y;
        self.turn = if self.fresh { Mat3::IDENTITY } else { ri * r0 }; self.root = root; self.dt = dt; self.fresh = false;
    }
}

/// `points`: rest positions in bind-pose model space, first one fixed to `joint`.
#[derive(Clone, Debug)]
pub struct Chain { pub joint: u8, points: Vec<Vec3>, /// pull toward the animated shape, 1/s2: 0 = plumb line, 60 = plait, 900 = antenna
    pub stiff: f32, /// speed loss, 1/s
    pub damp: f32, /// response to airflow, 1/s (0.1 lead, 1 strap, 3 ribbon)
    pub air: f32, /// 1 = hangs, 0 = weightless
    pub weight: f32, /// largest bend away from the animated direction, radians
    pub limit: f32, x: Vec<Vec3>, v: Vec<Vec3>, out: Vec<Mat4>, fresh: bool }
impl Chain {
    pub fn new(joint: u8, points: Vec<Vec3>) -> Chain { let n = points.len().max(2); let mut points = points; while points.len() < n { points.push(points.last().map_or(Vec3::ZERO, |p| *p - Vec3::Y * 0.1)) } Chain { joint, x: points.clone(), v: vec![Vec3::ZERO; n], out: vec![Mat4::IDENTITY; n - 1], points, stiff: 60.0, damp: 2.5, air: 1.0, weight: 1.0, limit: 1.2, fresh: true } }
    pub fn strap(joint: u8, points: Vec<Vec3>) -> Chain { Chain { stiff: 8.0, damp: 2.0, air: 1.0, limit: 1.5, ..Chain::new(joint, points) } }
    pub fn hair(joint: u8, points: Vec<Vec3>) -> Chain { Chain { stiff: 110.0, damp: 5.0, air: 1.4, weight: 0.4, limit: 0.8, ..Chain::new(joint, points) } }
    pub fn antenna(joint: u8, points: Vec<Vec3>) -> Chain { Chain { stiff: 900.0, damp: 3.0, air: 0.3, weight: 0.1, limit: 0.5, ..Chain::new(joint, points) } }
    pub fn plumb(joint: u8, points: Vec<Vec3>) -> Chain { Chain { stiff: 0.0, damp: 0.7, air: 0.06, limit: 2.0, ..Chain::new(joint, points) } }
    pub fn reset(&mut self) { self.fresh = true }
    /// `bones`: this frame's skinning matrices in model space. `keep_out`: posed capsules in model space (usually none or the nearest one).
    pub fn update(&mut self, m: &Motion, bones: &[Mat4], keep_out: &[crate::Capsule]) {
        let b = bones.get(self.joint as usize).copied().unwrap_or(Mat4::IDENTITY); if m.dt <= 0.0 || !b.to_cols_array().iter().all(|x| x.is_finite()) { return } let n = self.points.len(); let goal = |k: usize| b.transform_point3(self.points[k]);
        if self.fresh || m.fresh { for k in 0..n { self.x[k] = goal(k); self.v[k] = Vec3::ZERO } self.fresh = false } let steps = (m.dt * 120.0).round().clamp(1.0, 12.0); let h = m.dt / steps; let from = self.x[0]; let to = goal(0);
        for k in 1..n { self.x[k] = m.turn * self.x[k]; self.v[k] = m.turn * self.v[k] - m.dv } let from = m.turn * from; let keep = (-self.damp * h).exp(); let wind = 1.0 - (-self.air * h).exp();
        for s in 0..steps as usize { self.x[0] = from.lerp(to, (s + 1) as f32 / steps);
            for k in 1..n {
                let p = self.x[k]; let up = goal(k) - goal(k - 1); let len = up.length().max(1e-4); let dir = up / len; let rest = self.x[k - 1] + up; let pull = self.stiff * h; self.v[k] = (self.v[k] + (m.flow - self.v[k]) * wind + m.down * (9.81 * self.weight * h) + (rest - p) * (pull / (1.0 + pull * h))) * keep; let mut q = p + self.v[k] * h;
                for c in keep_out { let ab = c.b - c.a; let t = ((q - c.a).dot(ab) / ab.length_squared().max(1e-8)).clamp(0.0, 1.0); let d = q - (c.a + ab * t); let r = c.ra + (c.rb - c.ra) * t; let l = d.length(); if l < r && l > 1e-5 { q += d * ((r - l) / l) } }
                let mut d = (q - self.x[k - 1]).normalize_or(dir); let cs = d.dot(dir).clamp(-1.0, 1.0); let a = cs.acos(); if a > self.limit { let ax = dir.cross(d).normalize_or(dir.any_orthonormal_vector()); d = Quat::from_axis_angle(ax, self.limit) * dir } let q = self.x[k - 1] + d * len; self.v[k] = ((q - p) / h).clamp_length_max(16.0); self.x[k] = q; } }
        if !self.x.iter().all(|x| x.is_finite()) { self.reset(); for o in &mut self.out { *o = Mat4::IDENTITY } return }
        for k in 0..n - 1 { let (a, c) = (goal(k), goal(k + 1)); let q = Quat::from_rotation_arc((c - a).normalize_or(Vec3::NEG_Y), (self.x[k + 1] - self.x[k]).normalize_or(Vec3::NEG_Y)); self.out[k] = Mat4::from_translation(self.x[k]) * Mat4::from_quat(q) * Mat4::from_translation(-a) }
    }
    /// One additive transform per link: drawn matrix = `links()[k] * animated matrix`.
    pub fn links(&self) -> &[Mat4] { &self.out }
    /// Shortcut for links that are joints of the skeleton (Back1.., HairA): multiplies them into the palette.
    pub fn apply(&self, bones: &mut [Mat4], joints: &[u8]) { for (o, j) in self.out.iter().zip(joints) { if let Some(b) = bones.get_mut(*j as usize) { *b = *o * *b } } }
    pub fn points(&self) -> &[Vec3] { &self.x }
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
