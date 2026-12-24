//! The sprint slide: he throws the hips to the ground and rides on them, the right leg stretched ahead, the left folded under it, the trunk behind.
//! Hips and legs point the way he slides, trunk and head the way he looks. The left hand skims the ground unless it is needed; how he comes out decides the gait.
use super::anim_gait::{Gait, Stride};
use super::anim_math::*;
use super::anim_upper::{def, Ctx, Upper};
use pal_core::{math::*, skeleton::*, *};

/// Hips above the ground, metres
const LOW: f32 = 0.30;
/// From the ankle to the ball of the foot (`ANKLE_BACK` of the gait)
const BALL: f32 = 0.13;
/// How far the legs may point away from where he looks, radians: beyond it the spine would have to turn too far
const TWIST: f32 = 1.25;

#[derive(Clone, Debug, Default)]
pub struct Slide { /// where the legs point (yaw, 0 = the way he looks)
    way: f32, /// how far the trunk lies back, radians, and the stretch of the front leg, 0..1
    back: Spring, reach: Spring, /// 1 = the left hand is free for the ground
    free: f32 }

fn way(v: Vec2) -> f32 { if v.length_squared() > 0.25 { (-v.x).atan2(-v.y).clamp(-TWIST, TWIST) } else { 0.0 } }
/// The left hand is needed: he aims, has just shot (`aimed`) or does something. Else it leaves even a rifle for the ground.
fn busy(i: &AnimInput, aimed: f32) -> bool { aimed > 0.25 || i.ads > 0.1 || i.action != ActionKind::None || i.hold == Hold::Hip }

impl Slide {
    /// `lean` = how far he leaned ahead when the slide began, radians: the trunk swings from there to behind the hips.
    pub fn enter(&mut self, v: Vec2, lean: f32, i: &AnimInput, aimed: f32) { *self = Slide { way: way(v), back: Spring { x: -lean.clamp(-0.2, 0.7), v: 5.0 }, reach: Spring { x: 0.35, v: 3.0 }, free: 0.5 * !busy(i, aimed) as u8 as f32 } }
    #[allow(clippy::too_many_arguments)]
    pub fn pose(&mut self, rig: &mut Rig, up: &mut Upper, i: &AnimInput, v: Vec2, time: f32, left: Option<Vec3>, sight: Option<f32>, ground: &dyn Fn(f32, f32) -> f32, dt: f32) {
        self.way = damp(self.way, way(v), 11.0, dt); self.free = damp(self.free, !busy(i, up.aimed) as u8 as f32, 16.0, dt); let free = ease(self.free); let fast = saturate(v.length() / 9.0);
        // fast he lies back with a stretched leg; as he runs out of speed the trunk comes up over it and the knee gives, ready to stand
        let slow = 1.0 - smoothstep(4.0, 7.2, v.length()); let back = self.back.update(lerp(0.20, 0.52, free) - 0.20 * slow, 2.4, 0.62, dt).clamp(-0.7, 0.8); let reach = self.reach.update(1.0 - 0.32 * slow, 2.8, 0.60, dt).clamp(0.0, 1.05);
        let h = ry(self.way); let at = |p: Vec3| h * p; let ahead = { let d = at(Vec3::NEG_Z); vec2(d.x, d.z) }; let side = { let d = at(Vec3::NEG_X); vec2(d.x, d.z) };
        // the ground runs through under him: small knocks, never the same twice
        let knock = ((time * 41.0).sin() + (time * 67.0 + 1.3).sin() * 0.6) * 0.004 * fast; let y = |p: Vec3| { let g = ground(p.x, p.z); if g.is_finite() { g.clamp(-0.45, 0.45) } else { 0.0 } };
        let mut hp = at(vec3(0.0, 0.0, -0.10)); hp.y = LOW + knock + y(hp); rig.hp = hp;
        let st = Stride::default(); let ctx = Ctx { i, st: &st, time, hip_yaw: self.way, lean: -ahead * back + side * 0.24 * free, hip_roll: 0.10 * free, left, sight, air: 0.0, vy: 0.0, squash: 0.0, lead: 1.0, go: 0.0 }; up.pose(rig, &ctx); let bd = binds();
        // the hips roll back onto the seat, further than the trunk
        rig.hq = nlerp(rig.hq, tilt(-ahead * (back + 0.35)) * h * rz(0.12), 0.8); rig.sq = nlerp(rig.hq, rig.cq, 0.5);
        for s in 0..2 { let hj = rig.hp + rig.hq * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let full = bd.leg[s].reach();
            let (mut p, q, pole) = if s == R { (at(vec3(0.05, 0.0, -lerp(0.42, full * 0.93, reach))), h * rx(lerp(0.15, 0.80, reach)) * ry(-0.12), at(vec3(0.10, 1.0, -0.15))) } else { (at(vec3(0.20, 0.0, -0.30)), h * ry(-1.25) * rx(-0.35), at(vec3(-1.0, 0.25, -0.75))) };
            p += vec3(hj.x, 0.0, hj.z); p.y = y(p).max(y(p + q * vec3(0.0, 0.0, -BALL * 1.5))) + if s == R { 0.150 + knock * 1.5 } else { 0.115 }; let d = p - hj; let most = full * 0.985; if d.length() > most { p = hj + d.normalize() * most } rig.foot[s] = FootT { p, q, pole, toe: 0.0 } }
        // one hand is enough to keep a gun on its line: beside the ribs, muzzle ahead and a little up
        if free > 0.002 && def(i.hold).gun { let gun = ry(0.06) * rx(0.10 + i.aim_pitch.clamp(-0.5, 0.7) * 0.8); let sh = rig.torso().sh[R]; let hold = HandT { p: sh + vec3(0.06, -0.24, -0.22), q: (gun * rig.wq.conjugate()).normalize(), pole: vec3(0.45, -0.55, 0.70), curl: rig.hand[R].curl }; rig.hand[R] = rig.hand[R].mix(&hold, free) }
        if free > 0.002 { let sh = rig.torso().sh[L]; let len = bd.arm[L].reach() * 0.95; let mut p = sh + at(vec3(-0.55, -0.90, 0.42)).normalize() * len; let g = y(p) + 0.085 + knock; if p.y < g { p.y = g }
            let hand = HandT { p, q: hand_rot(L, at(vec3(-0.55, -0.22, 0.80)).normalize(), vec3(0.0, -1.0, 0.0)), pole: at(vec3(-0.5, 0.35, 0.8)), curl: 0.12 }; rig.hand[L] = rig.hand[L].mix(&hand, free) }
    }
    /// Where hips and legs point, for the gait that follows.
    pub fn hip_yaw(&self) -> f32 { self.way }
    /// He gets up over the folded leg, the other one comes back to him: the gait goes on from the feet as they are drawn (`ankles`: left, right), but no further
    /// from him than he can rise from, or he would sit in the air for a moment. Running on the way his legs point (`run` = his speed in a sprint) he pushes off from where they are.
    pub fn rise(&self, gait: &mut Gait, ankles: [Vec3; 2], run: Vec2) { gait.lead = R; let toes = ry(self.way) * vec3(0.0, 0.0, -BALL); let on = run.dot(vec2(toes.x, toes.z)) > 2.0 * BALL; for ((f, a), far) in gait.feet.iter_mut().zip(ankles).zip(if on { [0.75, 0.75] } else { [0.16, 0.44] }) { let p = a + toes; f.ball = vec2(p.x, p.z).clamp_length_max(far); f.yaw = self.way; } }
}
