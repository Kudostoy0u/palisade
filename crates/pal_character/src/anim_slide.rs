//! The sprint slide: he throws the hips to the ground and rides on them, the right leg stretched ahead, the left folded under it, the trunk behind.
//! Hips and legs point the way he slides, trunk and head the way he looks. The left hand skims the ground unless it is needed; how he comes out decides the gait.
use super::{anim_gait::{Gait, Stride}, swing_to};
use super::anim_math::*;
use super::anim_upper::{def, Ctx, Upper};
use pal_core::{math::*, skeleton::*, *};

/// Hips above the ground, metres: the seat of a figure without a coat is then 2 to 3 cm above it, a coat lies on it
const LOW: f32 = 0.175;
/// From the ankle to the ball of the foot (`ANKLE_BACK` of the gait)
const BALL: f32 = 0.13;
/// Wrist and ankles above the ground while palm, heel and the folded foot touch it
const PALM: f32 = 0.070;
const HEEL: f32 = 0.128;
const FOLDED: f32 = 0.138;
/// Seconds from the end of the slide into the crouch
const RISE: f32 = 0.30;
/// The same into a sprint
const DASH: f32 = 0.30;
/// How much lower the hips of an outfit without padding go, or it would hover (m)
pub fn seat_drop(outfit: u8) -> f32 { match outfit { 3 => 0.020, 4 => 0.045, _ => 0.0 } }
/// Long loose tails behind that would hang into the ground. Not capes and short coats: laid back, their hem folds over and shows the lining.
pub fn loose_tails(outfit: u8) -> bool { outfit == 2 }
/// How far the legs may point away from where he looks, radians: beyond it the spine would have to turn too far
const TWIST: f32 = 1.25;

#[derive(Clone, Debug, Default)]
pub struct Slide { /// where the legs point (yaw, 0 = the way he looks)
    way: f32, /// how far the trunk lies back, radians, and the stretch of the front leg, 0..1
    back: Spring, reach: Spring, /// 1 = the left hand is free for the ground
    free: f32, /// seconds since the slide began, and how long he still needs to get up into the crouch
    t: f32, up: f32, /// seconds left in which his feet are kept out of the ground on the way out, and how far each leg is bent for it
    after: f32, lift: [f32; 2], /// up into a sprint, not into the crouch
    dash: bool, /// `seat_drop` of what he wears
    pub seat: f32, /// `loose_tails` of what he wears
    pub tails: bool, /// front heel and dragging hand where they touch the ground, model space
    pub touch: Option<(Vec3, Option<Vec3>)> }

/// The gun beside the ribs in the right hand alone, muzzle ahead and a little up.
fn one_hand(rig: &mut Rig, i: &AnimInput, k: f32) {
    if k < 0.002 || !def(i.hold).gun { return }
    let gun = ry(0.06) * rx(0.10 + i.aim_pitch.clamp(-0.5, 0.7) * 0.8);
    let hold = HandT { p: rig.torso().sh[R] + vec3(0.13, -0.11, -0.22), q: (gun * rig.wq.conjugate()).normalize(), pole: vec3(0.45, -0.55, 0.70), curl: rig.hand[R].curl };
    rig.hand[R] = rig.hand[R].mix(&hold, k);
}

fn way(v: Vec2) -> f32 { if v.length_squared() > 0.25 { (-v.x).atan2(-v.y).clamp(-TWIST, TWIST) } else { 0.0 } }
/// The left hand is needed: he aims, has just shot (`aimed`) or does something. Else it leaves even a rifle for the ground.
fn busy(i: &AnimInput, aimed: f32) -> bool { aimed > 0.25 || i.ads > 0.1 || i.action != ActionKind::None || i.hold == Hold::Hip }

impl Slide {
    /// `lean` = how far he leaned ahead when the slide began, radians: the trunk swings from there to behind the hips.
    pub fn enter(&mut self, v: Vec2, lean: f32, i: &AnimInput, aimed: f32) { *self = Slide { way: way(v), back: Spring { x: -lean.clamp(-0.2, 0.7), v: 5.0 }, reach: Spring { x: 1.0, v: 2.0 }, free: 0.9 * !busy(i, aimed) as u8 as f32, t: 0.0, up: 0.0, after: 0.0, lift: [0.0; 2], dash: false, seat: self.seat, tails: self.tails, touch: None } }
    #[allow(clippy::too_many_arguments)]
    pub fn pose(&mut self, rig: &mut Rig, up: &mut Upper, i: &AnimInput, v: Vec2, time: f32, left: Option<Vec3>, sight: Option<f32>, ground: &dyn Fn(f32, f32) -> f32, dt: f32) {
        self.t += dt; self.way = damp(self.way, way(v), 26.0, dt); self.free = damp(self.free, !busy(i, up.aimed) as u8 as f32, 16.0, dt); let free = ease(self.free); let fast = saturate(v.length() / 9.0);
        // fast he lies far back over a stretched leg; as he runs out of speed the trunk comes up over it and the knee gives, ready to stand
        let slow = 1.0 - smoothstep(4.0, 7.2, v.length());
        // the ground runs through under him: small knocks and now and then a hard one, never the same twice; the trunk gives way a little
        let wave = |f: f32, p: f32| (time * f + p).sin(); let knock = fast * (0.0050 * wave(23.0, 0.0) + 0.0035 * wave(37.3, 1.3) + 0.0020 * wave(61.0, 0.4)); let hit = fast * (wave(9.1, 0.0) * wave(14.7, 2.0)).max(0.0).powi(3);
        let back = self.back.update(lerp(0.20 - 0.12 * slow, (0.80 - 0.40 * slow) * lerp(0.62, 1.0, smoothstep(0.04, 0.20, self.t)), free), 2.4, 0.62, dt).clamp(-0.7, 0.95) + (0.045 * wave(12.7, 0.7) * fast + 0.12 * hit) * lerp(0.35, 1.0, free); let reach = self.reach.update(1.0 - 0.32 * slow, 2.8, 0.60, dt).clamp(0.0, 1.05);
        let h = ry(self.way); let at = |p: Vec3| h * p; let ahead = { let d = at(Vec3::NEG_Z); vec2(d.x, d.z) }; let side = { let d = at(Vec3::NEG_X); vec2(d.x, d.z) };
        let y = |p: Vec3| { let g = ground(p.x, p.z); if g.is_finite() { g.clamp(-0.45, 0.45) } else { 0.0 } };
        let mut hp = at(vec3(0.0, 0.0, -0.10)); // the leg shoots ahead first, the hips fall behind it
        hp.y = LOW - self.seat + knock + 0.012 * hit + y(hp).max(y(hp + at(vec3(0.0, 0.0, 0.13)))) + 0.28 * (1.0 - smoothstep(0.0, 0.13, self.t)); rig.hp = hp;
        let st = Stride::default(); let ctx = Ctx { i, st: &st, time, hip_yaw: self.way, lean: -ahead * back + side * 0.28 * free, hip_roll: 0.10 * free, left, sight, air: 0.0, vy: 0.0, squash: 0.0, lead: 1.0, go: 0.0 }; up.pose(rig, &ctx); let bd = binds();
        // the hips roll back onto the seat, further than the trunk
        rig.hq = nlerp(rig.hq, tilt(-ahead * (back + 0.35)) * h * rz(0.12), 0.8); rig.sq = nlerp(rig.hq, rig.cq, 0.5);
        for s in 0..2 { let hj = rig.hp + rig.hq * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let full = bd.leg[s].reach();
            let (mut p, q, pole) = if s == R { (at(vec3(0.05, 0.0, -lerp(0.42, full * 0.93, reach))), h * rx(lerp(0.15, 0.80, reach)) * ry(-0.12), at(vec3(0.10, 1.0, -0.15))) } else { (at(vec3(0.20, 0.0, -0.30)), h * ry(-1.25) * rx(-0.35), at(vec3(-1.0, 0.25, -0.75))) };
            p += vec3(hj.x, 0.0, hj.z); p.y = y(p).max(y(p + q * vec3(0.0, 0.0, -BALL * 1.5))) + if s == R { HEEL + knock } else { FOLDED }; let d = p - hj; let most = full * 0.985; if d.length() > most { p = hj + d.normalize() * most } rig.foot[s] = FootT { p, q, pole, toe: 0.0 } }
        // one hand is enough to keep a gun on its line: beside the ribs, muzzle ahead and a little up
        one_hand(rig, i, free);
        // the pickaxe is carried beside the leg, not through it
        if i.hold == Hold::Pickaxe { rig.hand[R].p += at(vec3(0.07, 0.05, 0.0)) }
        if free > 0.002 { let sh = rig.torso().sh[L]; rig.hand[L] = rig.hand[L].mix(&self.palm(sh, at(vec3(-0.55, 0.0, 0.42 + fast * (0.10 * wave(7.3, 0.0) + 0.25 * hit))), &y), free) }
    }
    /// The left hand on the ground, `side` = which way from the shoulder `sh`; the arm is nearly stretched.
    fn palm(&self, sh: Vec3, side: Vec3, y: &dyn Fn(Vec3) -> f32) -> HandT {
        let h = ry(self.way); let len = binds().arm[L].reach() * 0.97; let side = side.normalize_or(Vec3::NEG_X); let mut p = sh;
        // the whole hand lies on the slope, from the wrist to the finger tips
        let flat = (h * vec3(-0.55, 0.0, 0.80)).normalize(); let y = |p: Vec3| y(p).max(y(p + flat * 0.14));
        for _ in 0..2 { let down = (sh.y - y(p) - PALM).clamp(0.0, len); p = sh + side * (len * len - down * down).sqrt().clamp(0.05, 0.42); p.y = (y(p) + PALM).max(sh.y - len) }
        HandT { p, q: hand_rot(L, flat, vec3(0.0, -1.0, 0.0)), pole: h * vec3(-0.5, 0.35, 0.8), curl: 0.06 }
    }
    /// Getting up into the crouch: the hips stay down until the feet are under him, the free hand pushes off the ground, then he rises.
    pub fn push(&mut self, rig: &mut Rig, i: &AnimInput, aimed: f32, ground: &dyn Fn(f32, f32) -> f32, dt: f32) {
        if self.up <= 0.0 { return } self.up -= dt; if self.dash { return self.dash(rig, i, ground) } let t = RISE - self.up; let low = 1.0 - smoothstep(0.07, RISE, t); let y = |p: Vec3| { let g = ground(p.x, p.z); if g.is_finite() { g.clamp(-0.45, 0.45) } else { 0.0 } };
        let sink = (rig.hp.y - y(rig.hp) - 0.42).max(0.0) * low; let was = rig.hp; rig.hp.y -= sink; rig.hp += ry(self.way) * vec3(0.0, 0.0, 0.08 * low); let by = rig.hp - was; for h in &mut rig.hand { h.p += by }
        let k = (1.0 - smoothstep(0.08, 0.20, t)) * !busy(i, aimed) as u8 as f32; if k > 0.0 { let sh = rig.torso().sh[L]; let hand = self.palm(sh, ry(self.way) * vec3(-0.55, 0.0, 0.30), &y); rig.hand[L] = rig.hand[L].mix(&hand, k) }
        // the muzzle stays ahead of him until the feet are under him: hanging down it would hit the front foot
        one_hand(rig, i, (1.0 - smoothstep(0.14, RISE, t)) * !busy(i, aimed) as u8 as f32);
    }
    /// Up into a sprint: he throws the trunk ahead over the feet while the hips are still low, then the legs push.
    fn dash(&mut self, rig: &mut Rig, i: &AnimInput, ground: &dyn Fn(f32, f32) -> f32) {
        let t = DASH - self.up;
        let g = ground(rig.hp.x, rig.hp.z);
        let g = if g.is_finite() { g.clamp(-0.45, 0.45) } else { 0.0 };
        let sink = (rig.hp.y - g - 0.62).max(0.0) * (1.0 - smoothstep(0.03, 0.17, t));
        // where he runs next: ahead, and as far to the side as he is still sliding there
        let ahead = vec2(i.vel_local.x, -i.vel_local.z - 4.0).normalize_or(Vec2::NEG_Y);
        let tip = tilt(ahead * lerp(0.30, 0.70, self.free) * smoothstep(0.0, 0.04, t) * (1.0 - smoothstep(0.08, 0.27, t)));
        rig.hp.y -= sink;
        rig.set_torso(rig.hq, tip * rig.cq, rig.hdq);
        for h in &mut rig.hand { h.p = rig.hp + tip * (h.p + Vec3::NEG_Y * sink - rig.hp); h.q = tip * h.q }
    }
    /// Blended from one pose into the other, a foot would pass through the ground for a few frames: that leg bends as far as its sole is too low.
    pub fn clear(&mut self, on: bool, joints: &mut [Mat4], palette: &mut [Mat4], ground: &dyn Fn(f32, f32) -> f32, dt: f32) {
        self.touch = if on { self.touches(joints, ground) } else { None };
        if on { self.after = (self.t * 2.0).min(0.35) } else if self.after > 0.0 { self.after -= dt } else { return } let k = saturate(self.after * 10.0);
        for (s, [thigh, shin, foot, toe]) in [[J::ThighL, J::ShinL, J::FootL, J::ToeL], [J::ThighR, J::ShinR, J::FootR, J::ToeR]].map(|l| l.map(|j| j as usize)).into_iter().enumerate() {
            knee_up(joints, palette, [thigh, shin, foot], ground, k);
            // heel and tip of the toes, from their joints
            let under = [(foot, vec3(0.0, -0.085, 0.05)), (toe, vec3(0.0, -0.028, -0.08))].into_iter().map(|(j, o)| { let p = joints[j].transform_point3(o); let g = ground(p.x, p.z); if g.is_finite() { g.clamp(-0.45, 0.45) - p.y } else { 0.0 } }).fold(0.0f32, f32::max); let under = under.min(self.lift[s] + 5.0 * dt); self.lift[s] = under; if under < 0.001 { continue }
            let at = |j: usize| joints[j].w_axis.truncate(); let (hip, knee, ankle) = (at(thigh), at(shin), at(foot)); let up = Vec3::Y * (under * k); let (_, _, mid, end) = binds().leg[s].solve(hip, ankle + up, knee - (hip + ankle) * 0.5 + ry(self.way) * vec3(0.0, 0.02, -0.06));
            let (a, b, move_by) = (swing_to(knee - hip, mid - hip), swing_to(ankle - knee, end - mid), end - ankle); let toes = at(toe) + move_by;
            for (j, turn, p) in [(thigh, a, hip), (shin, b, mid), (foot, Quat::IDENTITY, end), (toe, Quat::IDENTITY, toes)] { let m = Mat4::from_quat(turn) * Mat4 { w_axis: Vec4::W, ..joints[j] }; joints[j] = Mat4 { w_axis: p.extend(1.0), ..m }; palette[j] = Mat4 { w_axis: (p - m.transform_vector3(JOINTS[j].2)).extend(1.0), ..m } } }
    }
    /// The front heel, and the left hand unless it is needed elsewhere, while they are at the ground.
    fn touches(&self, joints: &[Mat4], ground: &dyn Fn(f32, f32) -> f32) -> Option<(Vec3, Option<Vec3>)> {
        let near = |p: Vec3| { let g = ground(p.x, p.z); (g.is_finite() && p.y - g < 0.10).then_some(vec3(p.x, g, p.z)) };
        let palm = { let b = binds(); joints[J::HandL as usize].transform_point3(b.h0[L] * 0.075 + b.p0[L] * 0.03) };
        near(joints[J::FootR as usize].transform_point3(vec3(0.0, -0.085, 0.05))).map(|heel| (heel, near(palm)))
    }
    /// Along the ground, away from where his legs point; `slope` as in `AnimInput`.
    pub fn behind(&self, slope: f32) -> Vec3 { let up = if slope.is_finite() { -slope.clamp(-0.8, 0.8).tan() } else { 0.0 }; ry(self.way) * vec3(0.0, up * self.way.cos() + 0.10, 1.0) }
    /// Where hips and legs point, for the gait that follows.
    pub fn hip_yaw(&self) -> f32 { self.way }
    /// He gets up over the folded leg, the other one comes back to him: the gait goes on from the feet as they are drawn (`ankles`: left, right), but no further
    /// from him than he can rise from, or he would sit in the air for a moment. Running on the way his legs point (`run` = his speed in a sprint) he pushes off from where they are.
    pub fn rise(&mut self, gait: &mut Gait, ankles: [Vec3; 2], run: Option<Vec2>) { gait.lead = R; let toes = ry(self.way) * vec3(0.0, 0.0, -BALL); let on = run.is_some_and(|v| v.dot(vec2(toes.x, toes.z)) > 2.0 * BALL); self.dash = run.is_some(); self.up = if self.dash { DASH } else { RISE }; for ((f, a), far) in gait.feet.iter_mut().zip(ankles).zip(if on { [0.75, 0.75] } else { [0.10, 0.36] }) { let p = a + toes; f.ball = vec2(p.x, p.z).clamp_length_max(far); f.yaw = self.way; } }
}

/// A knee that would go into the ground turns outwards about the line from the hip to the ankle, as far as it has to; `k` = how much of it.
fn knee_up(joints: &mut [Mat4], palette: &mut [Mat4], [thigh, shin, foot]: [usize; 3], ground: &dyn Fn(f32, f32) -> f32, k: f32) {
    const CLEAR: f32 = 0.075;
    let at = |j: usize| joints[j].w_axis.truncate();
    let (hip, knee, ankle) = (at(thigh), at(shin), at(foot));
    let high = |p: Vec3| { let g = ground(p.x, p.z); if g.is_finite() { p.y - g.clamp(-0.45, 0.45) } else { CLEAR } };
    let axis = (ankle - hip).normalize_or_zero();
    let foot_of = hip + axis * (knee - hip).dot(axis);
    let out = knee - foot_of;
    let up = (Vec3::Y - axis * axis.y).normalize_or_zero();
    if high(knee) >= CLEAR || out.length() < 0.01 || up == Vec3::ZERO { return }
    // the smallest turn towards straight up that is enough
    let whole = swing_to(out, up);
    let (mut a, mut b) = (0.0f32, 1.0f32);
    for _ in 0..7 { let m = (a + b) * 0.5; if high(foot_of + Quat::IDENTITY.slerp(whole, m) * out) < CLEAR { a = m } else { b = m } }
    let turn = Quat::IDENTITY.slerp(whole, b * k);
    let mid = foot_of + turn * out;
    for (j, p) in [(thigh, hip), (shin, mid)] {
        let m = Mat4::from_quat(turn) * Mat4 { w_axis: Vec4::W, ..joints[j] };
        joints[j] = Mat4 { w_axis: p.extend(1.0), ..m };
        palette[j] = Mat4 { w_axis: (p - m.transform_vector3(JOINTS[j].2)).extend(1.0), ..m };
    }
}
