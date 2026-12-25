//! On a taut grappler line: both hands on the gun and the gun on the hook, arms long, the trunk drawn out behind them, legs trailing the way he flies.
//! The gun is pulled first, the body follows, the legs last: that is where the weight at the start comes from.
use super::anim_gait::Stride;
use super::anim_math::*;
use super::anim_upper::{Ctx, Upper};
use pal_core::{math::*, skeleton::*, *};

#[derive(Clone, Debug, Default)]
pub struct Hooked { /// seconds since the line went taut
    t: f32, /// way of the line against the way he faces
    turn: f32, /// where the trunk points (from hips to neck) and where the legs hang, in the frame of the line
    axis: [Spring; 3], legs: [Spring; 3] }

/// The hook, local to the actor, while the line is taut.
pub fn taut(p: Option<sandbox::BodyPose>) -> Option<Vec3> { match p { Some(sandbox::BodyPose::Hook { to, pull: true }) if to.is_finite() => Some(to.clamp_length_max(500.0)), _ => None } }
fn follow(s: &mut [Spring; 3], to: Vec3, hz: f32, dt: f32) -> Vec3 { vec3(s[0].update(to.x, hz, 0.45, dt), s[1].update(to.y, hz, 0.45, dt), s[2].update(to.z, hz, 0.45, dt)) }

/// Where the solver will put this shoulder: the collar bone goes along with the hand (the same sum as in `Animator::solve`).
fn shoulder(rig: &Rig, t: &Torso, s: usize) -> Vec3 {
    let k = sgn(s); let r = rig.cq.conjugate() * (rig.hand[s].p - t.sh[s]) / 0.54; let up = (rig.shrug[s].x + (r.y + 0.35).max(0.0) * 0.32).min(0.62); let fw = (rig.shrug[s].y + (-r.z - 0.25).max(0.0) * 0.40 + (-r.x * k).max(0.0) * 0.25 - r.z.max(0.0) * 0.25).clamp(-0.35, 0.55);
    let (c, a) = [(J::ClavL, J::UpArmL), (J::ClavR, J::UpArmR)][s]; t.chest + rig.cq * (bp(c) - bp(J::Chest) + rz(k * up) * ry(k * fw) * (bp(a) - bp(c)))
}

impl Hooked {
    pub fn enter(&mut self) { *self = Hooked::default(); self.axis[1].x = 1.0; self.legs[1].x = -1.0; }
    #[allow(clippy::too_many_arguments)]
    pub fn pose(&mut self, rig: &mut Rig, up: &mut Upper, i: &AnimInput, to: Vec3, vel: Vec3, time: f32, left: Option<Vec3>, dt: f32) {
        let behind = smoothstep(-0.3, 0.7, to.normalize_or(Vec3::NEG_Z).z); let c = Vec3::Y * (1.14 - 0.06 * behind); // the chest; lower with the line behind him, where the hit shape stoops and he does not
        // the line bites: hips and legs are left behind for a moment. Close to the hook the knees come up for the edge
        self.t += dt; let jolt = window(self.t, 0.0, 0.05, 0.07, 0.30); let tuck = 1.0 - smoothstep(1.5, 5.5, (to - c).length());
        let u = (to - c).normalize_or(Vec3::NEG_Z); let ahead = lerp(0.3, 1.0, smoothstep(-0.7, 0.3, -u.z)); let flat = vec2(to.x, to.z).length(); if flat > 0.6 { self.turn = damp_angle(self.turn, (-u.x).atan2(-u.z), 16.0, dt) } let q = ry(self.turn); let inv = q.conjugate(); let u = inv * u; let v = (inv * vel).clamp_length_max(30.0);
        // the trunk leans into the line, but nobody is drawn head first downwards, nor far back over a line behind him: shots find him where he is seen
        let axis = follow(&mut self.axis, (Vec3::Y * 0.40 + vec3(u.x * ahead, u.y.max(-0.15), u.z * ahead) * 0.60).normalize(), 1.7, dt).normalize_or(Vec3::Y); let axis = vec3(axis.x, axis.y.max(0.25), axis.z).normalize();
        let legs = follow(&mut self.legs, (Vec3::NEG_Y - vec3(v.x, v.y.max(-6.0), v.z) * 0.085).normalize(), 1.15, dt).normalize_or(Vec3::NEG_Y);
        let aim = AnimInput { aim_pitch: u.y.clamp(-1.0, 1.0).asin().clamp(-1.3, 1.3), ads: 1.0, vel_local: Vec3::ZERO, ..*i };
        let st = Stride::default(); let ctx = Ctx { i: &aim, st: &st, time, hip_yaw: 0.0, lean: Vec2::ZERO, hip_roll: 0.0, left, sight: None, air: 0.0, vy: 0.0, squash: 0.0, lead: 1.0, go: 0.0 }; up.pose(rig, &ctx);
        // --- trunk: chest along the axis, hips halfway to the legs, the face on the hook
        let arc = |d: Vec3| Quat::from_rotation_arc(Vec3::Y, d); let waist = (axis * 0.55 - legs * 0.45).normalize_or(axis); let waist = vec3(waist.x, waist.y.max(0.15), waist.z).normalize();
        let look = rx(aim.aim_pitch * 0.8); let across = ry(-0.95); // the left hand holds the gun further forward, so that shoulder goes ahead and both arms come out long
        rig.set_torso(arc(waist) * nlerp(Quat::IDENTITY, across, 0.35), arc(axis) * across, nlerp(arc(axis), look, 0.85)); let t = rig.torso(); rig.hp += c - t.chest - vec3(u.x, u.y.max(0.0), u.z) * 0.05 * jolt; let t = rig.torso();
        // --- as far out along the line as both arms allow
        let bd = binds(); let mid = (t.sh[L] + t.sh[R]) * 0.5; let apart = rig.hand[L].p - rig.hand[R].p; let at = mid + vec3(0.02, 0.03, 0.0); rig.shrug = [vec2(0.10, 0.30); 2];
        for _ in 0..3 { let mut s = 0.62f32; for (n, o) in [(R, at), (L, at + apart)] { let w = o - shoulder(rig, &t, n); let r = bd.arm[n].reach() - 0.025; let b = w.dot(u); s = s.min(-b + (b * b - w.length_squared() + r * r).max(0.0).sqrt()) }
            let by = at + u * s.max(0.18) - rig.hand[R].p; for h in &mut rig.hand { h.p += by } if let Some(w) = &mut rig.wfree { w.0 += by } }
        // --- legs: trailing, one knee drawn up, a slow kick in them; straight up they hang long
        // off the ground they hang down straight, past the soles of somebody who stands
        let steep = smoothstep(0.45, 0.95, u.y); let low = lerp(0.13, -0.10, smoothstep(0.12, 0.35, i.time_in_air));
        for n in 0..2 { let k = sgn(n); let hj = rig.hp + rig.hq * (bp([J::ThighL, J::ThighR][n]) - bp(J::Hips)); let kick = k * (time * std::f32::consts::TAU / 0.8).sin() * lerp(0.05, 0.075, steep) * (1.0 - tuck); let front = arc(-legs) * Vec3::NEG_Z;
            let up = tuck * [0.75, 1.0][n];
            let d = (legs + vec3(k * 0.06, 0.0, 0.0) + front * (kick + [-0.06, lerp(0.26, 0.16, steep)][n] - 0.22 * jolt + 0.75 * up)).normalize(); let mut p = hj + d * bd.leg[n].reach() * (lerp([0.975, 0.84][n], [0.99, 0.94][n], steep) - 0.05 * jolt) * lerp(1.0, 0.68, up); p.y = p.y.max(low);
            rig.foot[n] = FootT { p, q: arc(-legs) * ry(-k * 0.10) * rx(-0.75), pole: front + vec3(k * 0.18, 0.0, 0.0), toe: -0.12 }; }
        // --- back into the frame of the body
        rig.hp = q * rig.hp; for r in [&mut rig.hq, &mut rig.sq, &mut rig.cq, &mut rig.nq, &mut rig.hdq] { *r = q * *r }
        for h in &mut rig.hand { h.p = q * h.p; h.q = q * h.q; h.pole = q * h.pole } for f in &mut rig.foot { f.p = q * f.p; f.q = q * f.q; f.pole = q * f.pole } if let Some(w) = &mut rig.wfree { w.0 = q * w.0; w.1 = q * w.1 }
    }
}
