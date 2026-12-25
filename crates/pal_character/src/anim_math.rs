//! Rig maths: authored curves, two-bone IK in bind frames, hand frames, and the target-space `Rig` every pose generator fills in.
use pal_core::{math::*, skeleton::*, *};
use std::sync::OnceLock;

pub const L: usize = 0;
pub const R: usize = 1;
/// -1 for left, +1 for right.
pub fn sgn(s: usize) -> f32 { if s == L { -1.0 } else { 1.0 } }
pub fn bp(j: J) -> Vec3 { JOINTS[j as usize].2 }
pub fn rx(a: f32) -> Quat { Quat::from_rotation_x(a) }
pub fn ry(a: f32) -> Quat { Quat::from_rotation_y(a) }
pub fn rz(a: f32) -> Quat { Quat::from_rotation_z(a) }
/// Shortest-arc normalised lerp: much cheaper than slerp and indistinguishable for layered pose blending.
pub fn nlerp(a: Quat, b: Quat, t: f32) -> Quat {
    if t <= 0.0 { return a } if t >= 1.0 { return b }
    let b = if a.dot(b) < 0.0 { -b } else { b }; (a * (1.0 - t) + b * t).normalize()
}
/// Rotation tilting +Y toward the horizontal vector `l` (x, z) by |l| radians.
pub fn tilt(l: Vec2) -> Quat { Quat::from_scaled_axis(vec3(l.y, 0.0, -l.x)) }
/// Rotate a ground-plane (x, z) vector by yaw (same sense as Quat::from_rotation_y).
pub fn rot2(v: Vec2, yaw: f32) -> Vec2 { let (s, c) = yaw.sin_cos(); vec2(v.x * c + v.y * s, v.y * c - v.x * s) }
/// Yaw-pitch-roll of an item: yaw + left, pitch + up, roll + counter-clockwise seen from behind.
pub fn ypr(y: f32, p: f32, r: f32) -> Quat { ry(y) * rx(p) * rz(r) }
pub fn ease(t: f32) -> f32 { let t = saturate(t); t * t * (3.0 - 2.0 * t) }
/// 0 -> 1 -> 0 window with eased shoulders.
pub fn window(t: f32, a: f32, b: f32, c: f32, d: f32) -> f32 { smoothstep(a, b, t) * (1.0 - smoothstep(c, d, t)) }

/// Keyframed curve with auto-clamped tangents: flat at local extremes, so authored poses are never overshot.
pub fn curve(k: &[(f32, f32)], t: f32) -> f32 {
    let n = k.len(); if t <= k[0].0 { return k[0].1 } if t >= k[n - 1].0 { return k[n - 1].1 }
    let mut i = 0; while t > k[i + 1].0 { i += 1 }
    let sl = |i: usize| (k[i + 1].1 - k[i].1) / (k[i + 1].0 - k[i].0);
    let tan = |i: usize| if i == 0 || i == n - 1 { 0.0 } else { let (a, b) = (sl(i - 1), sl(i)); if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) } };
    let h = k[i + 1].0 - k[i].0; hermite(k[i].1, k[i + 1].1, tan(i) * h, tan(i + 1) * h, (t - k[i].0) / h)
}
pub fn curve_n<const N: usize>(k: &[(f32, [f32; N])], t: f32) -> [f32; N] {
    let n = k.len(); if t <= k[0].0 { return k[0].1 } if t >= k[n - 1].0 { return k[n - 1].1 }
    let mut i = 0; while t > k[i + 1].0 { i += 1 }
    let h = k[i + 1].0 - k[i].0; let u = (t - k[i].0) / h;
    std::array::from_fn(|c| {
        let sl = |i: usize| (k[i + 1].1[c] - k[i].1[c]) / (k[i + 1].0 - k[i].0);
        let tan = |i: usize| if i == 0 || i == n - 1 { 0.0 } else { let (a, b) = (sl(i - 1), sl(i)); if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) } };
        hermite(k[i].1[c], k[i + 1].1[c], tan(i) * h, tan(i + 1) * h, u)
    })
}
pub fn hermite(a: f32, b: f32, m0: f32, m1: f32, s: f32) -> f32 { let (s2, s3) = (s * s, s * s * s); a * (2.0 * s3 - 3.0 * s2 + 1.0) + m0 * (s3 - 2.0 * s2 + s) + b * (3.0 * s2 - 2.0 * s3) + m1 * (s3 - s2) }

/// Two-bone chain with its bind frames. `pole0` is where the middle joint points in bind pose (elbow: back, knee: forward).
pub struct Limb { u0t: Mat3, l0t: Mat3, pub a: f32, pub b: f32, pub axis: Vec3 }
impl Limb {
    fn new(root: J, mid: J, end: J, pole0: Vec3) -> Limb {
        let (u, l) = (bp(mid) - bp(root), bp(end) - bp(mid)); let (a, b) = (u.length(), l.length()); let n = (u / a).cross(pole0).normalize();
        let f = |d: Vec3| { let n = (n - d * n.dot(d)).normalize(); Mat3::from_cols(d, n.cross(d), n).transpose() };
        Limb { u0t: f(u / a), l0t: f(l / b), a, b, axis: l / b }
    }
    pub fn reach(&self) -> f32 { self.a + self.b }
    /// A second hand on a round handle may lie anywhere round it. `tool` = its frame (the handle is +Y) and `o` a point on it, `hold` = wrist and hand in that frame, `was` = the hand against the
    /// forearm a frame ago. Takes the way round that the arm reaches and the wrist follows with the least turning, or the one given. Returns the wrist from the shoulder `sh`, the hand and the angle.
    pub fn round(&self, o: Vec3, tool: Quat, hold: (Vec3, Quat), sh: Vec3, pole: Vec3, was: Quat, given: Option<f32>, last: f32) -> (Vec3, Quat, f32) {
        let full = self.reach() - 0.002; let on = o + tool * (Vec3::Y * hold.0.y); let off = vec3(hold.0.x, 0.0, hold.0.z); let place = |a: f32| { let q = (tool * ry(a)).normalize(); (on + q * off - sh, (q * hold.1).normalize(), a) };
        let mut best = place(given.unwrap_or(0.0)); if given.is_none() {
            // all 23 ways round, those next to the last one first: what a way costs by its angle and by its distance alone is known at once, and one that is dearer already needs no arm
            let mut least = (f32::MAX, i32::MAX); let from = ((last / 0.2).round() as i32).clamp(-11, 11); let angle = |q: Quat| 2.0 * q.w.abs().min(1.0).acos();
            for k in 0..46 { let n = if k % 2 == 0 { from + k / 2 } else { from - (k + 1) / 2 }; if n.abs() > 11 { continue } let a = n as f32 * 0.2; let (turn, back) = (0.10 * a.abs(), 0.25 * (a - last).abs()); if dearer(turn + back, least.0) { continue }
                let c = place(a); let far = 12.0 * (c.0.length() - full).max(0.0); if dearer(far + turn + back, least.0) { continue }
                let (n0, _, l, _, _) = self.bend(sh, sh + c.0.clamp_length_max(full), pole); let w = share_twist(turned(l, n0, &self.l0t), c.1, self.axis, 0.5).conjugate() * c.1; let bent = angle(w);
                let cost = far + 0.7 * (angle(was.conjugate() * w) - 0.6).max(0.0) + 0.5 * (bent - 1.5).max(0.0) + 3.0 * (bent - 2.1).max(0.0) + turn + back; if (cost, n) < least { least = (cost, n); best = c } } }
        (best.0.clamp_length_max(full), best.1, best.2)
    }
    /// Returns (upper rotation, lower rotation, mid position, end position), all model space. Never over-extends: the last 2 cm are approached softly.
    pub fn solve(&self, root: Vec3, target: Vec3, pole: Vec3) -> (Quat, Quat, Vec3, Vec3) { let (n, u, l, mid, end) = self.bend(root, target, pole); (turned(u, n, &self.u0t), turned(l, n, &self.l0t), mid, end) }
    /// The same chain without the turns of its bones, for those who only ask where it lies: normal of the bend, way of the upper and of the lower bone, mid position, end position.
    pub fn bend(&self, root: Vec3, target: Vec3, pole: Vec3) -> (Vec3, Vec3, Vec3, Vec3, Vec3) {
        const SOFT: f32 = 0.02;
        let d = target - root; let raw = d.length().max(1e-4); let dir = d / raw; let full = self.reach() - 0.0005; let da = full - SOFT;
        let mut len = if raw > da { da + SOFT * (1.0 - (-(raw - da) / SOFT).exp()) } else { raw };
        len = len.max(full * 0.31); // calf meets thigh / forearm meets biceps
        let mut perp = pole - dir * pole.dot(dir); if perp.length_squared() < 1e-6 { perp = dir.any_orthonormal_vector() } let perp = perp.normalize(); let n = dir.cross(perp);
        let c = ((self.a * self.a + len * len - self.b * self.b) / (2.0 * self.a * len)).clamp(-1.0, 1.0); let s = (1.0 - c * c).sqrt();
        let mid = root + (dir * c + perp * s) * self.a; let end = root + dir * len; let u = (mid - root) / self.a; let l = (end - mid) / self.b;
        (n, u, l, mid, end)
    }
}
/// The turn of a bone that lies along `d` in a chain that bends about `n`; `m0` = its bind frame.
fn turned(d: Vec3, n: Vec3, m0: &Mat3) -> Quat { Quat::from_mat3(&(Mat3::from_cols(d, n.cross(d), n) * *m0)) }
/// In a search for the cheapest: what is known of the price of a try is more than the best one costs. The rest of a price is never below 0, so such a try is lost;
/// the small margin keeps the order in which the parts were added from deciding.
pub fn dearer(known: f32, best: f32) -> bool { known > best + best.abs() * 1e-4 + 1e-5 }

pub struct Binds {
    pub arm: [Limb; 2], pub leg: [Limb; 2], hand0t: [Mat3; 2],
    /// hand-space: wrist -> knuckles, palm normal
    pub h0: [Vec3; 2], pub p0: [Vec3; 2],
    /// finger and thumb curl axes, and the finger rotation of a closed fist
    pub curl: [(Vec3, Vec3); 2], pub fist: [Quat; 2],
}
pub fn binds() -> &'static Binds {
    static B: OnceLock<Binds> = OnceLock::new();
    B.get_or_init(|| {
        let h = [(bp(J::FingersL) - bp(J::HandL)).normalize(), (bp(J::FingersR) - bp(J::HandR)).normalize()];
        // palms face down and in, thumbs forward (-Z), in the A-pose
        let p = [0, 1].map(|s| { let q = vec3(-0.64 * sgn(s), -0.77, 0.0); (q - h[s] * q.dot(h[s])).normalize() });
        Binds {
            arm: [Limb::new(J::UpArmL, J::ForeArmL, J::HandL, Vec3::Z), Limb::new(J::UpArmR, J::ForeArmR, J::HandR, Vec3::Z)],
            leg: [Limb::new(J::ThighL, J::ShinL, J::FootL, -Vec3::Z), Limb::new(J::ThighR, J::ShinR, J::FootR, -Vec3::Z)],
            hand0t: [0, 1].map(|s| Mat3::from_cols(h[s], p[s], h[s].cross(p[s])).transpose()), h0: h, p0: p,
            curl: [0, 1].map(|s| (h[s].cross(p[s]).normalize(), (-Vec3::Z).cross(p[s]).normalize())), fist: [0, 1].map(|s| Quat::from_axis_angle(h[s].cross(p[s]).normalize(), 1.3)),
        }
    })
}
/// Hand rotation whose knuckles point along `h` with the palm facing `p` (p is orthogonalised).
pub fn hand_rot(s: usize, h: Vec3, p: Vec3) -> Quat {
    let h = h.normalize_or(-Vec3::Z); let q = p - h * p.dot(h); let p = if q.length_squared() < 1e-6 { h.any_orthonormal_vector() } else { q.normalize() };
    Quat::from_mat3(&(Mat3::from_cols(h, p, h.cross(p)) * binds().hand0t[s]))
}
/// Half of the wrist roll belongs to the forearm (pronation), otherwise the wrist candy-wraps.
pub fn share_twist(fore: Quat, hand: Quat, axis: Vec3, k: f32) -> Quat {
    let r = fore.conjugate() * hand; let d = r.xyz().dot(axis); let tw = Quat::from_xyzw(axis.x * d, axis.y * d, axis.z * d, r.w); let l = tw.length(); if l < 1e-4 { return fore }
    let tw = tw * (1.0 / l); (fore * nlerp(Quat::IDENTITY, tw, k)).normalize()
}

#[derive(Clone, Copy, Debug)]
pub struct HandT { /// wrist position, model space
    pub p: Vec3, pub q: Quat, /// direction the elbow points
    pub pole: Vec3, /// 0 open hand .. 1 fist
    pub curl: f32 }
impl Default for HandT { fn default() -> Self { HandT { p: Vec3::ZERO, q: Quat::IDENTITY, pole: Vec3::Z, curl: 0.25 } } }
impl HandT {
    pub fn mix(&self, o: &HandT, t: f32) -> HandT { if t <= 0.0 { return *self } if t >= 1.0 { return *o } HandT { p: self.p.lerp(o.p, t), q: nlerp(self.q, o.q, t), pole: self.pole.lerp(o.pole, t), curl: lerp(self.curl, o.curl, t) } }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct FootT { /// ankle position
    pub p: Vec3, pub q: Quat, pub pole: Vec3, /// toe-joint bend relative to the foot (radians, + = toes up)
    pub toe: f32 }
/// Model-space targets for the whole body. Generators write this; one solver turns it into joint rotations.
#[derive(Clone, Copy, Debug)]
pub struct Rig { /// 0..1: hold the drawn hands to `hand` exactly, past all smoothing (a blow that lands)
    pub pin: f32, /// the point a blow lies on, the maul face as seen from the palm, and how the tool lies at the hit
    pub hit: Vec3, pub face: Vec3, pub tool: Quat, pub free: Quat, /// (`free`: how it lies on the free arc it goes back to) and the palm there
    pub up: Vec3,
    pub hp: Vec3, pub hq: Quat, pub sq: Quat, pub cq: Quat, pub nq: Quat, pub hdq: Quat,
    pub hand: [HandT; 2], pub foot: [FootT; 2],
    /// extra clavicle motion (raise, protract)
    pub shrug: [Vec2; 2],
    /// thumb (radians, negative stands up, positive closes round something) and pointing finger (on top of `HandT::curl`, negative stretches; only on the right). A gesture sets them
    pub digits: [Vec2; 2],
    /// weapon rotation / offset in right-hand space
    pub wq: Quat, pub wt: Vec3,
    /// weapon held by something other than the right hand (bolt cycling): model-space pose and weight
    pub wfree: Option<(Vec3, Quat, f32)>,
}
impl Default for Rig { fn default() -> Self { let i = Quat::IDENTITY; Rig { pin: 0.0, hit: Vec3::ZERO, face: Vec3::ZERO, tool: Quat::IDENTITY, free: Quat::IDENTITY, up: Vec3::ZERO, hp: bp(J::Hips), hq: i, sq: i, cq: i, nq: i, hdq: i, hand: [HandT::default(); 2], foot: [FootT::default(); 2], shrug: [Vec2::ZERO; 2], digits: [Vec2::ZERO; 2], wq: i, wt: bp(J::Weapon) - bp(J::HandR), wfree: None } } }
/// Positions of the torso joints for a rig whose hips/spine/chest/neck/head rotations are already set.
#[derive(Clone, Copy, Debug)]
pub struct Torso { pub chest: Vec3, pub sh: [Vec3; 2], pub eye: Vec3 }
impl Rig {
    /// Spine takes its share of the hips -> chest rotation.
    pub fn set_torso(&mut self, hq: Quat, cq: Quat, head: Quat) { let rel = cq.conjugate() * head; let far = rel.angle_between(Quat::IDENTITY); let head = if far > 1.97 { cq * Quat::IDENTITY.slerp(rel, 1.97 / far) } else { head }; self.hq = hq; self.cq = cq; self.sq = nlerp(hq, cq, 0.5); self.hdq = head; self.nq = nlerp(cq, head, 0.42); }
    pub fn torso(&self) -> Torso {
        let spine = self.hp + self.hq * (bp(J::Spine) - bp(J::Hips)); let chest = spine + self.sq * (bp(J::Chest) - bp(J::Spine)); let neck = chest + self.cq * (bp(J::Neck) - bp(J::Chest));
        let head = neck + self.nq * (bp(J::Head) - bp(J::Neck));
        Torso { chest, sh: [chest + self.cq * (bp(J::UpArmL) - bp(J::Chest)), chest + self.cq * (bp(J::UpArmR) - bp(J::Chest))], eye: head + self.hdq * vec3(0.03, 0.095, -0.085) }
    }
}
/// Free-hanging arm: `swing` forward angle of the upper arm, `abd` outward angle, `flex` elbow bend, `inward` how far the forearm crosses the body.
#[allow(clippy::too_many_arguments)]
pub fn arm_fk(s: usize, sh: Vec3, frame: Quat, swing: f32, abd: f32, flex: f32, inward: f32, curl: f32) -> HandT {
    let b = binds(); let k = sgn(s); let rot = rz(k * abd) * rx(swing); let u = rot * -Vec3::Y;
    let l = rot * (ry(k * inward) * vec3(0.0, -flex.cos(), -flex.sin())); let (u, l) = (frame * u, frame * l.normalize());
    let mid = sh + u * b.arm[s].a; let p = mid + l * b.arm[s].b;
    let pole = frame * (rot * vec3(k * 0.25, -0.15, 1.0)); let palm = frame * (rot * vec3(-k, 0.0, 0.15));
    HandT { p, q: hand_rot(s, l + frame * vec3(-k * 0.05, -0.1, 0.0), palm), pole, curl }
}
