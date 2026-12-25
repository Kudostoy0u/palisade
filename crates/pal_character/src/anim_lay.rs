//! Setting something flat on the ground two metres in front of him (the launch pad): the knees give, both arms push it down and away, palms flat, and come back.
//! Shots still hit him where he stands, so his head must not go further than 10 cm out of its hit shape: the bend stays small (test below holds it).
//! One call starts it, it lasts half a second, and a gun that comes up ends it at once. It lies on top of standing, walking and crouching.
use super::anim_math::*;
use pal_core::{math::*, *};

/// Seconds from the call until he is upright again, and until both palms are lowest.
const LEN: f32 = 0.55;
const DOWN: f32 = 0.13;

#[derive(Clone, Debug)]
pub struct Lay { t: f32, /// where it lies, as a yaw from where he looks
    turn: f32, /// faded out by a raised gun
    on: f32 }
impl Default for Lay { fn default() -> Self { Lay { t: LEN, turn: 0.0, on: 0.0 } } }

impl Lay {
    /// `at` = the spot, local to the actor.
    pub fn start(&mut self, at: Vec3) { let y = if at.is_finite() && vec2(at.x, at.z).length_squared() > 0.01 { (-at.x).atan2(-at.z).clamp(-0.6, 0.6) } else { 0.0 }; *self = Lay { t: 0.0, turn: y, on: 1.0 } }
    pub fn tick(&mut self, busy: bool, dt: f32) { self.t = (self.t + dt).min(LEN); if busy { self.on = (self.on - dt * 14.0).max(0.0) } }
    /// 0..1 how much of the body belongs to it.
    pub fn weight(&self) -> f32 { if self.t >= LEN { 0.0 } else { self.on * window(self.t, -0.02, DOWN * 0.8, DOWN + 0.10, LEN) } }
    /// How far the hips go down, and the bend of the back (model x, z).
    pub fn bend(&self, crouch: f32) -> (f32, Vec2) { let w = self.weight(); let d = ry(self.turn) * Vec3::NEG_Z; (0.075 * w * (1.0 - 0.7 * crouch), vec2(d.x, d.z) * 0.08 * w) }
    pub fn hands(&self, rig: &mut Rig, ground: f32, run: f32) {
        let w = self.weight(); if w <= 0.0 { return } let q = ry(self.turn);
        // the back bends a little over it (on the run it leans already: less), the seat goes back, the eyes go to the spot
        let was = rig.torso(); let less = 1.0 - 0.35 * run; let over = |a: f32| q * rx(-a * less * w) * q.conjugate(); let (hq, cq, hd) = (over(0.10) * rig.hq, over(0.22) * rig.cq, over(0.22) * rig.hdq); rig.set_torso(hq, cq, hd); rig.hp += q * Vec3::Z * 0.05 * w; let to = rig.torso(); for s in 0..2 { rig.hand[s].p += to.sh[s] - was.sh[s] }
        let press = smoothstep(0.02, DOWN, self.t); let bd = binds();
        for s in 0..2 { let k = sgn(s); let p = vec3(rig.hp.x, ground, rig.hp.z) + q * vec3(k * 0.20, lerp(0.60, 0.16, press), -lerp(0.42, 0.52, press)); let p = to.sh[s] + (p - to.sh[s]).clamp_length_max(bd.arm[s].reach() * 0.94);
            let h = HandT { p, q: hand_rot(s, q * vec3(-k * 0.12, -0.10, -1.0), q * vec3(-k * 0.18, -1.0, 0.05)), pole: q * vec3(k * 0.8, 0.1, 0.5), curl: 0.10 }; rig.hand[s] = rig.hand[s].mix(&h, w) }
    }
}
