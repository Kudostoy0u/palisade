//! What a hit does to somebody who stays on his feet: hips and chest go with the shot for a tenth of a second, the shoulders turn, the knees give.
//! Only the picture: the head keeps its place (it is what the other one aims at), an aimed weapon keeps its line, the simulation knows nothing of it.
//! A burst holds him where one hit would have put him. It cannot add up, because every hit only fills the same measure again.
use super::anim_math::*;
use pal_core::{math::*, *};
use pal_core::skeleton::*;

/// How strong it is; 0.0 turns it off.
const FLINCH: f32 = 1.0;
/// Farthest a hit takes him: hips along the shot (m), hips across it (m), trunk leaning (rad), shoulders turning (rad), hips down (m), one shoulder up and the other down (rad).
const FAR: [f32; 6] = [0.068, 0.050, 0.070, 0.100, 0.022, 0.11];
/// Seconds the hit pushes, seconds the push takes to fade to a third, and how quickly the body follows it (Hz).
const PUSH: [f32; 3] = [0.035, 0.052, 9.0];
/// Hits closer together than this belong to one burst and throw the same shoulder.
const BURST: f32 = 0.35;

/// Everything a hit moves, as shares of `FAR`.
#[derive(Clone, Copy, Debug, Default)]
struct Pose { along: Vec2, side: f32, sink: f32 }

#[derive(Clone, Debug, Default)]
pub struct Flinch { /// 0..1: how hard he is being pushed, and for how long yet
    push: f32, left: f32, /// where to, model space (x, z), and which shoulder goes back
    dir: Vec2, side: f32, /// seconds since the last hit
    quiet: f32, /// what the body has made of it: along x, along z, turn, sink
    at: [Spring; 4], /// share of the push the legs can follow; comes back over a tenth of a second
    give: f32 }

impl Flinch {
    /// Hit by something travelling along `d` (model space, any length); `k` 0..1.
    pub fn hit(&mut self, d: Vec3, k: f32) {
        let d = vec2(d.x, d.z).normalize_or_zero(); if self.quiet > BURST || self.side == 0.0 { self.side = if self.side > 0.0 { -1.0 } else { 1.0 } } self.quiet = 0.0;
        self.dir = d; self.push = self.push.max(saturate(k).powf(0.7) * FLINCH); self.left = PUSH[0];
    }
    /// `busy`: he swings, builds or sits in something; then nothing shakes him.
    pub fn tick(&mut self, busy: bool, dt: f32) {
        self.quiet += dt; self.left -= dt; if self.left < 0.0 { self.push *= (-dt / PUSH[1]).exp() } if busy || self.push < 1e-3 { self.push = 0.0 } self.give = (self.give + 10.0 * dt).min(1.0);
        // from the front and the back he turns about the shoulder that was hit; from the side he is turned the way the shot goes
        let turn = lerp(self.side * if self.dir.y < 0.0 { -1.0 } else { 1.0 }, -self.dir.x.signum(), self.dir.x.abs()); let to = [self.dir.x * self.push, self.dir.y * self.push, turn * self.push, self.push];
        let n = (dt * 120.0).ceil().clamp(1.0, 6.0); for _ in 0..n as u32 { for (s, t) in self.at.iter_mut().zip(to) { s.update(t, PUSH[2], 1.0, dt / n); } }
    }
    fn now(&self, aimed: f32) -> Option<Pose> {
        if self.at.iter().all(|s| s.x.abs() < 1e-4) { return None } let soft = lerp(1.0, 0.95, aimed);
        Some(Pose { along: vec2(self.at[0].x, self.at[1].x) * soft, side: self.at[2].x * soft, sink: self.at[3].x })
    }
    /// What the shoulders add to `Rig::shrug` (raise).
    pub fn shrug(&self) -> [f32; 2] { let k = FAR[5] * self.at[2].x; [k, -k] }
    /// Move the finished trunk. The feet stay where they stand, the head comes back over its place. `calm` 0..1: how much less of it on the run and crouched, where the legs have other things to do.
    pub fn apply(&mut self, rig: &mut Rig, aimed: f32, calm: f32) {
        let Some(p) = self.now(aimed) else { return }; let eye = |r: &Rig| r.torso().eye - r.hdq * vec3(0.03, -0.005, -0.085); let was = eye(rig); let cq = rig.cq; let k = lerp(1.0, 0.58, calm);
        let across = vec2(-p.along.y, p.along.x) * p.side.signum() * p.side.abs().min(1.0); let m = (p.along * FAR[0] + across * FAR[1]) * k; let push = vec3(m.x, -FAR[4] * p.sink * k, m.y); self.give = self.give.min(hold_feet(rig, push)); let push = push * self.give;
        rig.hp += push; let less = lerp(1.0, 0.60, calm); let turn = ry(p.side * FAR[3] * less); let mut lean = -p.along * FAR[2] * less; let set = |r: &mut Rig, lean: Vec2| { let (hq, hdq) = (r.hq, r.hdq); r.set_torso(hq, tilt(lean) * turn * cq, hdq) };
        set(rig, lean); for _ in 0..2 { let e = eye(rig) - was; lean = (lean - vec2(e.x, e.z) * 1.6).clamp_length_max(LEAN_MAX); set(rig, lean) }
        // bent far over he cannot take the head back by leaning: the hips give up the rest
        let e = (eye(rig) - was).with_y(0.0); rig.hp -= e * 0.7;
    }
}
/// The trunk never tips further than this, whatever the head asks for (rad).
const LEAN_MAX: f32 = 0.088;

/// How much (0..1) of a push on the hips the legs can follow without a foot leaving its place.
fn hold_feet(rig: &Rig, push: Vec3) -> f32 {
    let aa = push.length_squared(); if aa < 1e-9 { return 1.0 } let b = binds(); let mut k = 1.0f32;
    for s in 0..2 { let h = rig.hp + rig.hq * (bp([J::ThighL, J::ThighR][s]) - bp(J::Hips)) - rig.foot[s].p; let m = b.leg[s].reach() * 0.992; let hb = h.dot(push); let c = (h.length_squared() - m * m).min(0.0); k = k.min((-hb + (hb * hb - aa * c).max(0.0).sqrt()) / aa) }
    k.max(0.0)
}
