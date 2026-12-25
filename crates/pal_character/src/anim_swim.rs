//! Swimming. One shared stroke phase (owned by the simulation) drives four full-body motions that blend into each other: treading water, a
//! breaststroke for the normal pace, a front crawl for the fast one, and the plunge after a fall. The strokes are different motions on purpose:
//! at a distance the pace must be readable from the silhouette alone.
use super::anim_math::*;
use pal_core::{math::*, skeleton::*};
use pal_core::*;
use std::f32::consts::{PI, TAU};

/// What the simulation knows about somebody in the water. Pass it before every `Animator::update`; `None` on dry land.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swim { /// 0..1 through a full cycle of both arms. The left hand reaches the front at 0, the right one at 0.5; thrust peaks at 0.30 and 0.80. Keeps running while treading
    pub phase: f32, /// 0 treading, 0.5 normal stroke, 1 fast stroke
    pub effort: f32, /// metres of water above the feet
    pub depth: f32, /// metres of water left below the feet
    pub under: f32, /// true = floating, false = wading
    pub afloat: bool }
impl Swim { pub(super) fn clean(self) -> Swim { let f = |x: f32, a: f32, b: f32| if x.is_finite() { x.clamp(a, b) } else { a }; Swim { phase: if self.phase.is_finite() { self.phase.rem_euclid(1.0) } else { 0.0 }, effort: f(self.effort, 0.0, 1.0), depth: f(self.depth, 0.0, 3.0), under: f(self.under, 0.0, 50.0), afloat: self.afloat } } }

/// Periodic version of `curve_n`: keys lie in 0..1 and wrap around.
fn cyc<const N: usize>(k: &[(f32, [f32; N])], p: f32) -> [f32; N] {
    let n = k.len(); let p = p.rem_euclid(1.0); let mut i = n - 1; for j in 0..n { if p >= k[j].0 { i = j } } if p < k[0].0 { i = n - 1 }
    let at = |j: isize| { let m = n as isize; let w = j.div_euclid(m); let e = &k[j.rem_euclid(m) as usize]; (e.0 + w as f32, &e.1) }; let i = i as isize; let base = if p < k[0].0 { -1.0 } else { 0.0 };
    let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2)); let h = c.0 - b.0; let u = ((p - base) - b.0) / h;
    std::array::from_fn(|e| { let tan = |x: f32, y: f32| if x * y <= 0.0 { 0.0 } else { 2.0 * x * y / (x + y) }; let (s0, s1, s2) = ((b.1[e] - a.1[e]) / (b.0 - a.0), (c.1[e] - b.1[e]) / h, (d.1[e] - c.1[e]) / (d.0 - c.0)); hermite(b.1[e], c.1[e], tan(s0, s1) * h, tan(s1, s2) * h, u) })
}
type K9<'a> = &'a [(f32, [f32; 9])];
type K3<'a> = &'a [(f32, [f32; 3])];
/// Left/right mirrored: x is OUTWARD. Wrist from the shoulder (heading frame: outward, up, back), finger direction, palm normal.
const BREAST_ARM: K9 = &[
    (0.02, [-0.125, -0.03, -0.515, -0.05, -0.02, -1.0, 0.25, -1.0, 0.0]), (0.12, [-0.04, -0.06, -0.510, 0.20, -0.10, -1.0, 0.85, -0.45, 0.10]), (0.25, [0.250, -0.16, -0.385, 0.45, -0.45, -0.75, 0.25, -0.45, 0.90]),
    (0.35, [0.235, -0.31, -0.130, -0.10, -0.85, -0.50, -0.55, -0.20, 0.85]), (0.44, [0.020, -0.27, -0.140, -0.55, -0.10, -0.85, -0.65, -0.60, 0.30]), (0.53, [-0.110, -0.15, -0.230, -0.25, 0.10, -1.0, -0.35, -1.0, 0.0]), (0.70, [-0.130, -0.04, -0.480, -0.06, 0.0, -1.0, 0.0, -1.0, 0.0]) ];
/// Ankle from the hip joint in the body frame (outward, along the body, toward the back) and how far the foot is flexed and turned out.
const BREAST_LEG: K3 = &[(0.0, [-0.05, -0.850, 0.030]), (0.36, [-0.03, -0.835, 0.040]), (0.57, [0.06, -0.455, 0.235]), (0.65, [0.21, -0.480, 0.170]), (0.76, [0.30, -0.700, 0.070]), (0.86, [0.02, -0.845, 0.020])];
const BREAST_FOOT: K3 = &[(0.0, [0.0, 0.0, 0.0]), (0.42, [0.0, 0.0, 0.0]), (0.62, [1.0, 1.0, 0.0]), (0.76, [0.9, 1.0, 0.0]), (0.88, [0.1, 0.0, 0.0])];
const CRAWL_ARM: K9 = &[
    (0.02, [-0.02, -0.05, -0.525, 0.0, -0.18, -1.0, 0.10, -1.0, 0.10]), (0.13, [0.03, -0.20, -0.455, 0.0, -0.60, -0.85, 0.0, -0.75, 0.70]), (0.30, [-0.10, -0.455, -0.100, -0.25, -1.0, -0.05, 0.0, 0.0, 1.0]), (0.45, [0.02, -0.330, 0.300, 0.05, -0.80, 0.60, -0.20, 0.35, 0.95]),
    (0.55, [0.12, -0.055, 0.395, 0.10, -0.60, 0.75, -0.80, 0.50, 0.45]), (0.68, [0.27, 0.080, 0.130, 0.15, -0.90, 0.05, -0.65, 0.15, 0.80]), (0.80, [0.23, 0.115, -0.190, 0.0, -0.75, -0.70, -0.25, -0.65, 0.70]), (0.92, [0.06, 0.055, -0.460, 0.0, -0.40, -1.0, 0.0, -1.0, 0.30]) ];
/// Where the elbow points during the crawl: high and outside while the hand recovers and while it catches.
const CRAWL_ELBOW: K3 = &[(0.02, [0.8, -0.2, 0.2]), (0.16, [1.0, 0.45, 0.0]), (0.32, [1.0, 0.25, 0.1]), (0.50, [0.5, 0.9, 0.3]), (0.68, [0.45, 1.0, 0.0]), (0.85, [0.75, 0.8, 0.0])];

#[derive(Clone, Debug, Default)]
pub struct Swimmer {
    pub dolphin: bool,
    /// travel direction against the actor's yaw, + = left
    pub head: f32, /// 0 upright .. 1 lying on the water
    pub prone: f32, fast: f32, bank: Spring, /// how far a fall still pushes the body under (negative = down)
    dip: Spring, plunge: f32, /// 1 = the held item hangs on the back or belt
    pub sling: f32, still: f32 }

impl Swimmer {
    /// Streamline along the leap, rotating from ascent through to the entry angle.
    pub fn dive(&mut self, r: &mut Rig, v: Vec2, vy: f32, dt: f32) {
        self.sling = damp(self.sling, 1.0, 24.0, dt);
        self.head = (-v.x).atan2(-v.y);
        let axis = ry(self.head) * rx(-PI * 0.5 + vy.atan2(v.length().max(0.1)).clamp(-0.70, 0.70));
        r.hp = vec3(0.0, 0.94, 0.0);
        r.set_torso(axis * rx(-0.08), axis, axis * rx(0.24));
        let to = r.torso();
        for n in 0..2 {
            let k = sgn(n);
            r.hand[n] = HandT {
                p: to.sh[n] + axis * vec3(-k * 0.15, 0.56, -0.06),
                q: hand_rot(n, axis * Vec3::Y, axis * vec3(-k, 0.0, 0.0)),
                pole: axis * vec3(k, 0.0, 0.25), curl: 0.04,
            };
            r.shrug[n] = vec2(0.32, 0.12);
            r.foot[n] = FootT {
                p: hip(r, n) + axis * vec3(-k * 0.044, -0.84, 0.03),
                q: axis * rx(-1.23), pole: axis * vec3(k * 0.07, 0.0, -1.0), toe: 0.0,
            };
        }
    }

    pub fn enter(&mut self, v: Vec2, vy: f32) { self.head = if v.length() > 0.8 { (-v.x).atan2(-v.y) } else { 0.0 }; self.prone = 0.0; self.fast = 0.0; self.bank = Spring::default(); self.still = 0.0; self.plunge = smoothstep(3.0, 13.0, -vy); self.dip = Spring { v: vy.clamp(-16.0, 0.0) * 0.62 * smoothstep(1.5, 5.0, -vy), ..Default::default() }; }
    /// `v` model-space velocity on the water plane, `t` seconds since entering, `armed` 0..1 = the upper body belongs to a weapon or an action.
    #[allow(clippy::too_many_arguments)]
    pub fn pose(&mut self, rig: &mut Rig, i: &AnimInput, w: &Swim, v: Vec2, dyaw: f32, t: f32, time: f32, seed: f32, armed: f32, dt: f32) {
        let speed = v.length(); let go = smoothstep(0.25, 1.3, speed) * (1.0 - armed); self.still = if speed < 0.3 { self.still + dt } else { 0.0 };
        // --- heading: the body turns through the water with a lag and banks into the turn
        let old = self.head; let mut h = wrap_angle(self.head - dyaw); let want = if go > 0.05 { (-v.x).atan2(-v.y) } else { 0.0 }; h = damp_angle(h, want, lerp(lerp(2.4, 9.0, armed), 5.5, go), dt); self.head = h;
        let rate = wrap_angle(h - old + dyaw) / dt; let bank = self.bank.update((rate * 0.16).clamp(-0.55, 0.55) * go, 1.6, 0.85, dt);
        // --- the body lies down once it is moving, and comes up again where the bottom is close
        // effort is eased by the movement already, and the hit shapes lie down by it as well (pal_core::carried)
        let lie = (w.effort * 2.0).min(1.0) * (1.0 - armed) * smoothstep(0.02, 0.45, w.under) * (1.0 - self.plunge * (1.0 - smoothstep(0.35, 0.9, t))); self.prone = damp(self.prone, lie, lerp(22.0, 4.0, armed), dt); self.fast = damp(self.fast, smoothstep(0.55, 0.95, w.effort), 3.4, dt);
        self.dip.update(0.0, 0.62, 0.72, dt); let dip = self.dip.x.clamp(-1.3, 0.12); let calm = 1.0 - 0.6 * self.prone; let s = w.depth + dip + (0.022 * (time * 1.9).sin() + 0.012 * (time * 3.1 + 1.0).sin()) * calm;
        let hd = ry(h); let p = w.phase; let mut a = tread(hd, s, p, time, seed, i, self.still);
        if self.prone > 0.001 { let mut b = breast(hd, s, p, bank, i); if self.fast > 0.001 { b = mix(&b, &crawl(hd, s, p, bank), ease(self.fast)) } a = mix(&a, &b, ease(self.prone)) }
        let sink = self.plunge * window(t, -0.05, 0.02, 0.28, 0.85); if sink > 0.001 { a = mix(&a, &falling(hd, s), sink) }
        // the bottom is solid
        let floor = -w.under + 0.09; for f in &mut a.foot { f.p.y = f.p.y.max(floor) } a.hp.y = a.hp.y.max(floor + 0.35);
        *rig = a;
    }
    /// Where a held item goes while both hands swim: long things across the back, small ones on the belt.
    pub fn stow(&self, rig: &Rig, hold: Hold) -> (Vec3, Quat) {
        let to = rig.torso(); let long = !matches!(hold, Hold::Pistol | Hold::Throwable | Hold::Consumable | Hold::BuildPlan | Hold::Empty);
        let place = |q: Quat, d: Vec3, side: Vec3| { let z = -d.normalize(); let x = (side - z * side.dot(z)).normalize(); q * Quat::from_mat3(&Mat3::from_cols(x, z.cross(x), z)) };
        if long { (to.chest + rig.cq * vec3(0.10, 0.10, 0.215), place(rig.cq, vec3(-0.45, -1.0, 0.06), Vec3::Z)) } else { (rig.hp + rig.hq * vec3(0.205, -0.02, 0.04), place(rig.hq, vec3(0.05, -1.0, -0.15), Vec3::X)) }
    }
}

/// Every channel of two rigs blended.
fn mix(a: &Rig, b: &Rig, t: f32) -> Rig {
    let f = |i: usize| FootT { p: a.foot[i].p.lerp(b.foot[i].p, t), q: nlerp(a.foot[i].q, b.foot[i].q, t), pole: a.foot[i].pole.lerp(b.foot[i].pole, t), toe: lerp(a.foot[i].toe, b.foot[i].toe, t) };
    let mut o = Rig { hp: a.hp.lerp(b.hp, t), hq: nlerp(a.hq, b.hq, t), sq: nlerp(a.sq, b.sq, t), cq: nlerp(a.cq, b.cq, t), nq: nlerp(a.nq, b.nq, t), hdq: nlerp(a.hdq, b.hdq, t), hand: [a.hand[0].mix(&b.hand[0], t), a.hand[1].mix(&b.hand[1], t)], foot: [f(0), f(1)], shrug: [a.shrug[0].lerp(b.shrug[0], t), a.shrug[1].lerp(b.shrug[1], t)], ..*a };
    // hands on opposite sides of the shoulder must travel around it, not through it: a folded elbow whips
    let (ta, tb, to) = (a.torso(), b.torso(), o.torso()); for n in 0..2 { let (da, db) = (a.hand[n].p - ta.sh[n], b.hand[n].p - tb.sh[n]); let d = da.lerp(db, t); let l = d.length(); let want = lerp(da.length(), db.length(), t).min(0.40); if l < want { let side = o.cq * vec3(sgn(n) * 0.75, -0.55, -0.35); let e = (want * want - l * l).max(0.0).sqrt(); let out = side - d * (side.dot(d) / (l * l).max(1e-4)); o.hand[n].p = to.sh[n] + d + out.normalize_or_zero() * e } else { o.hand[n].p = to.sh[n] + d } }
    o
}
/// Arm from a mirrored key: `f` is the frame it is written in.
fn arm(s: usize, sh: Vec3, f: Quat, k: &[f32; 9], pole: Vec3, curl: f32) -> HandT { let g = sgn(s); let v = |i: usize| f * vec3(g * k[i], k[i + 1], k[i + 2]); HandT { p: sh + v(0), q: hand_rot(s, v(3), v(6)), pole, curl } }
fn hip(rig: &Rig, s: usize) -> Vec3 { rig.hp + rig.hq * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)) }

/// Upright, chin above the water: legs churn in opposite circles, forearms scull flat eights, the head looks around.
fn tread(hd: Quat, s: f32, p: f32, time: f32, seed: f32, i: &AnimInput, still: f32) -> Rig {
    let mut r = Rig::default(); let a = p * TAU; r.hp = vec3(0.0, s - 0.555 + 0.016 * (2.0 * a).sin(), 0.0) + hd * vec3(0.016 * a.sin(), 0.0, 0.05); let gaze = smoothstep(1.0, 2.5, still); let u = time * 0.42 + seed * 9.0; let g = { let x = u.sin() + 0.6 * (u * 0.53 + 1.0).sin(); (x / (0.45 + x.abs())) * 0.95 * gaze };
    let hq = hd * ry(0.06 * a.sin()) * rx(-0.20) * rz(0.03 * a.cos()); let cq = hd * ry(-0.05 * a.sin() + g * 0.22) * rx(-0.13 + 0.02 * (2.0 * a).cos()) * rz(-0.03 * a.cos()); r.set_torso(hq, cq, hd * ry(g) * rx((i.aim_pitch * 0.45).clamp(-0.45, 0.55) + 0.05)); let to = r.torso();
    for n in 0..2 { let k = sgn(n); let b = 2.0 * a + if n == L { 0.0 } else { 0.7 }; let (sb, cb) = b.sin_cos();
        r.hand[n] = HandT { p: to.sh[n] + cq * vec3(k * (0.215 + 0.115 * cb), -0.225 + 0.018 * (2.0 * b).sin(), -0.315 + 0.030 * sb), q: hand_rot(n, cq * vec3(k * (0.30 + 0.25 * cb), -0.10, -1.0), cq * vec3(k * 0.42 * sb, -1.0, 0.05)), pole: cq * vec3(k * 0.85, -0.75, 0.40), curl: 0.10 }; r.shrug[n] = vec2(0.10, 0.03);
        let c = a * if n == L { 1.0 } else { -1.0 } + if n == L { 0.0 } else { PI * 0.9 }; let (sc, cc) = c.sin_cos(); let hj = hip(&r, n); let lift = 0.5 + 0.5 * cc;
        r.foot[n] = FootT { p: hj + hd * vec3(k * (0.15 + 0.085 * sc), -0.745 + 0.135 * lift, 0.075 + 0.130 * cc), q: hd * ry(-k * (0.30 + 0.30 * lift)) * rx(-0.55 + 0.40 * lift), pole: hd * vec3(k * 0.55, 0.15, -1.0), toe: 0.0 }; }
    r
}
/// Pull (thrust at 0.30) with the chest rising to breathe, then the kick (0.80) into a long flat glide.
fn breast(hd: Quat, s: f32, p: f32, bank: f32, i: &AnimInput) -> Rig {
    let mut r = Rig::default(); let up = cyc(&[(0.10, [0.0]), (0.40, [1.0]), (0.70, [0.0])], p)[0]; let kick = cyc(&[(0.40, [0.0]), (0.62, [1.0]), (0.84, [0.0])], p)[0]; let th = lerp(1.37, 1.00, up);
    r.hp = vec3(0.0, s - lerp(0.17, 0.30, up) - 0.03 * kick, 0.0) + hd * vec3(0.0, 0.0, lerp(0.20, 0.13, up)); let hq = hd * rz(bank) * rx(-th - 0.16 * kick + 0.05 * up); let cq = hd * rz(bank) * rx(-th + 0.24 * up + 0.07); r.set_torso(hq, cq, hd * rz(bank * 0.4) * rx(lerp(-0.62, 0.02, up) + (i.aim_pitch * 0.25).clamp(-0.2, 0.25))); let to = r.torso(); let f = hd * rz(bank);
    for n in 0..2 { let k = sgn(n); let key = cyc(BREAST_ARM, p); r.hand[n] = arm(n, to.sh[n], f * rx(lerp(-0.06, 0.05, up)), &key, f * vec3(k * 1.0, lerp(-0.15, 0.10, up), 0.25), 0.06); let ext = smoothstep(0.30, 0.50, -key[2]); r.shrug[n] = vec2(0.22 * ext, 0.12 * ext);
        let l = cyc(BREAST_LEG, p); let t = cyc(BREAST_FOOT, p); let hj = hip(&r, n); r.foot[n] = FootT { p: hj + hq * vec3(k * l[0], l[1], l[2]), q: hq * ry(-k * 0.95 * t[1]) * rx(lerp(-1.25, -0.15, t[0])), pole: hq * vec3(k * lerp(0.25, 0.85, kick), 0.1, -1.0), toe: 0.0 }; }
    r
}
/// Long flat body rolling about its axis, high elbows over the water, six kicks to a cycle, a breath to the left once per cycle.
fn crawl(hd: Quat, s: f32, p: f32, bank: f32) -> Rig {
    let mut r = Rig::default(); let roll = -0.56 * (TAU * (p - 0.02)).sin() + bank * 0.8; let surge = 0.012 * (2.0 * TAU * (p - 0.05)).sin(); r.hp = vec3(0.0, s - 0.150 + surge, 0.0) + hd * vec3(0.014 * (TAU * p).cos(), 0.0, 0.20);
    let axis = hd * rx(-1.43); let hq = axis * ry(roll * 0.70 - 0.05); let cq = axis * rx(0.10) * ry(roll) * rz(0.05 * (TAU * p).cos()); let breath = cyc(&[(0.50, [0.0]), (0.70, [1.0]), (0.92, [0.0])], p)[0]; r.set_torso(hq, cq, axis * rx(lerp(0.52, 0.22, breath)) * ry(lerp(roll * 0.15, 1.02, breath))); let to = r.torso(); let f = hd * rz(roll * -0.12);
    for n in 0..2 { let k = sgn(n); let q = p + if n == L { 0.0 } else { 0.5 }; let key = cyc(CRAWL_ARM, q); let e = cyc(CRAWL_ELBOW, q); r.hand[n] = arm(n, to.sh[n], f, &key, f * vec3(k * e[0], e[1], e[2]), 0.05); let ext = smoothstep(0.30, 0.52, -key[2]); r.shrug[n] = vec2(0.34 * ext + 0.10, 0.10 * ext);
        let u = (TAU * (3.0 * p + if n == L { 0.08 } else { 0.58 })).sin(); let hj = hip(&r, n); r.foot[n] = FootT { p: hj + axis * vec3(k * 0.02, -0.835 + 0.02 * u.abs(), 0.03 - 0.125 * u), q: axis * ry(k * 0.12) * rx(-1.28 - 0.22 * u), pole: axis * vec3(k * 0.10, 0.0, -1.0), toe: 0.0 }; }
    r
}
/// Straight down with the arms swept up by the water.
fn falling(hd: Quat, s: f32) -> Rig {
    let mut r = Rig::default(); r.hp = vec3(0.0, s - 0.50, 0.0); let cq = hd * rx(0.10); r.set_torso(hd * rx(-0.06), cq, hd * rx(-0.12)); let to = r.torso();
    for n in 0..2 { let k = sgn(n); r.hand[n] = HandT { p: to.sh[n] + cq * vec3(k * 0.30, 0.34, -0.12), q: hand_rot(n, cq * vec3(k * 0.35, 1.0, 0.0), cq * vec3(k * 0.3, -0.2, -1.0)), pole: cq * vec3(k, -0.2, 0.3), curl: 0.12 }; r.shrug[n] = vec2(0.35, 0.0); let hj = hip(&r, n);
        r.foot[n] = FootT { p: hj + hd * vec3(k * 0.03, if n == L { -0.80 } else { -0.70 }, if n == L { 0.02 } else { 0.10 }), q: hd * rx(-0.95), pole: hd * vec3(k * 0.2, 0.0, -1.0), toe: 0.0 }; }
    r
}
