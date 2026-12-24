//! Hanging under a cargo line: the left hand closed round the handle, the body below it like a weight on a string, legs trailing, the right arm free for the weapon.
//! Faster means further out behind the hand. Starts, stops and bends of the line swing him, nothing runs.
use super::anim_gait::Stride;
use super::anim_math::*;
use super::anim_upper::{Ctx, Upper};
use pal_core::{math::*, skeleton::*, *};

#[derive(Clone, Debug, Default)]
pub struct Ride { /// how far the trunk hangs out behind the hand, and the legs behind the trunk (model x, z; tangent of the angle)
    body: [Spring; 2], legs: [Spring; 2], t: f32 }

/// What the line asks for, checked: `grip` above the feet, `dir` level part of the way he goes, `speed` m/s.
pub fn line(p: Option<sandbox::BodyPose>) -> Option<(Vec3, Vec2, f32)> { match p { Some(sandbox::BodyPose::Ride { grip, dir, speed }) if grip.is_finite() && dir.is_finite() && speed.is_finite() => Some((vec3(grip.x.clamp(-0.6, 0.6), grip.y.clamp(1.6, 2.3), grip.z.clamp(-0.6, 0.6)), vec2(dir.x, dir.z).clamp_length_max(1.0), speed.clamp(0.0, 25.0))), _ => None } }

impl Ride {
    /// `v` = the way he was moving when he took hold (model x, z): the legs swing on with it.
    pub fn enter(&mut self, v: Vec2) { *self = Ride::default(); let v = v.clamp_length_max(8.0); for (s, x) in self.legs.iter_mut().zip([v.x, v.y]) { s.v = x * 0.45 } for (s, x) in self.body.iter_mut().zip([v.x, v.y]) { s.v = x * 0.12 } }
    #[allow(clippy::too_many_arguments)]
    pub fn pose(&mut self, rig: &mut Rig, up: &mut Upper, i: &AnimInput, (grip, dir, speed): (Vec3, Vec2, f32), time: f32, seed: f32, left: Option<Vec3>, sight: Option<f32>, dt: f32) {
        self.t += dt; let fast = saturate(speed / 13.0); let ph = time * 2.3 + seed * 6.0; let sway = vec2((ph * 0.71).sin(), ph.sin()) * lerp(0.018, 0.035, fast); let back = -dir;
        let (b, l) = (back * lerp(0.05, 0.24, fast) + sway, back * lerp(0.10, 0.52, fast) + sway * 1.6);
        let mut hang = [Vec2::ZERO; 2]; for (k, (s, to, hz)) in [(&mut self.body, b, 0.95), (&mut self.legs, l, 0.80)].into_iter().enumerate() { hang[k] = vec2(s[0].update(to.x, hz, 0.42, dt), s[1].update(to.y, hz, 0.42, dt)).clamp_length_max([0.55, 1.0][k]) } let [body, legs] = hang;
        // --- the weapon layer makes trunk, head and right arm as if he stood leaning the way he goes; then all of it is hung on the left hand
        let st = Stride::default(); let ctx = Ctx { i, st: &st, time, hip_yaw: 0.0, lean: -body, hip_roll: 0.13, left, sight, air: 0.0, vy: 0.0, squash: 0.0, lead: 1.0, go: 0.0 }; up.pose(rig, &ctx);
        let bar = { let d = dir.normalize_or(vec2(0.0, -1.0)); vec3(d.x, 0.0, d.y) }; let n = { let n = Vec3::Y.cross(bar); if n.dot(vec3(0.75, 0.0, -0.66)) < 0.0 { -n } else { n } }; // the palm turns to where the wrist need not twist: forward and in
        let pull = Vec3::new(body.x, 0.0, body.y); let hq = hand_rot(L, (Vec3::Y - pull * 0.5).normalize(), n); let bd = binds(); let wrist = grip - hq * (bd.h0[L] * 0.075 + bd.p0[L] * 0.02);
        // the weight pulls the left shoulder up to the ear and the ribs out of line; hips and trunk are turned first, only then is he hung up
        let slack = rz(-0.17); let was = rig.torso(); rig.cq = slack * rig.cq; rig.hq = nlerp(rig.hq, tilt(-(body + legs) * 0.5) * rz(0.10), 0.75); rig.sq = nlerp(rig.hq, rig.cq, 0.5); let now = rig.torso(); let turned = (now.sh[R] - was.sh[R]).lerp(now.eye - was.eye, saturate(i.ads));
        rig.hand[R].p += turned; if let Some(w) = &mut rig.wfree { w.0 += turned } rig.shrug[L] = vec2(0.62, 0.0);
        let sh = { let t = rig.torso(); let (c, u) = (bp(J::ClavL), bp(J::UpArmL)); t.sh[L] + rig.cq * (rz(-0.62) * (u - c) - (u - c)) }; let arm = (vec3(0.10, -1.0, 0.04) + pull).normalize() * (bd.arm[L].reach() - 0.022); let by = wrist + arm - sh;
        rig.hp += by; rig.hand[R].p += by; if let Some(w) = &mut rig.wfree { w.0 += by } rig.hand[L] = HandT { p: wrist, q: hq, pole: vec3(-0.75, -0.25, 0.60), curl: 1.0 };
        // --- hips and legs: behind the trunk, knees a little bent, one leg over the other, feet hanging
        let trail = vec3(legs.x, 0.0, legs.y); let behind = saturate(legs.y * 1.6 + 0.35);
        for s in 0..2 { let k = sgn(s); let hj = rig.hp + rig.hq * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)); let own = (ph * 0.9 + k * 1.1).sin() * 0.03; let len = bd.leg[s].reach() * if s == L { 0.965 } else { 0.86 } - 0.04 * behind;
            let d = (vec3(k * 0.03 + if s == R { -0.05 } else { 0.0 }, -1.0, own + if s == R { -0.20 } else { 0.05 }) + trail).normalize(); let q = tilt(-legs * 0.8) * ry(-k * 0.10) * rx(-0.62 - 0.35 * behind);
            let mut p = hj + d * len; p.y = p.y.max(0.13); // the root is where he would stand: nothing hangs lower
            rig.foot[s] = FootT { p, q, pole: vec3(k * 0.16, 0.10, -1.0), toe: -0.10 }; }
    }
}
