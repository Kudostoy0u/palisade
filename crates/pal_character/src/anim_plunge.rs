//! A long fall: arms wheel backwards, legs pedal, and just before the ground he pulls himself together and braces.
//! Works on the finished airborne pose. The falling speed decides, not the time in the air: an ordinary jump lands at 8 m/s and never comes here.
use super::anim_math::*;
use pal_core::{math::*, *};
use std::f32::consts::TAU;

/// Falling speed (m/s) at which it begins, and at which it is full.
const FALL: (f32, f32) = (9.5, 16.0);
/// Turns per second of legs and arms. Not a multiple of each other, so the two never fall into step.
const TURNS: (f32, f32) = (1.6, 1.3);
/// The longer, the wilder: this much more after so many seconds.
const WILDER: (f32, f32) = (1.25, 1.2);
/// Seconds before the ground: the brace begins, and is complete.
const BRACE: (f32, f32) = (0.28, 0.06);
/// On the ground: seconds in which the arms get where the brace would have had them, and how fast (1/s) they are handed over to the landing.
const LAND: (f32, f32) = (0.40, 6.0);
/// Where the arms stop for the brace (radians forward from hanging), and how far one may turn back to get there; from further on it goes round.
const DOWN: f32 = 0.35;
const BACK: f32 = 2.9;

#[derive(Clone, Copy, Debug, Default)]
pub struct Plunge { /// seconds until the ground, if somebody knows
    pub land_in: Option<f32>, /// how much of the arms, of the legs, and of the brace is on (0..1)
    arms: f32, legs: f32, brace: f32, /// seconds since it began
    t: f32, /// how far each arm has turned, and where it is to stop once the brace begins
    turned: [f32; 2], stop: [f32; 2] }

/// What pulls a falling actor down, m/s2 (pal_move `GRAVITY`).
const PULL: f32 = 24.0;
/// Seconds until the ground from the metres below him (`AnimInput::drop`, 0 = not known) and his vertical speed.
fn ground_in(drop: f32, vy: f32) -> Option<f32> { let v = (-vy).max(0.0); (drop > 0.0 && v.is_finite()).then(|| ((v * v + 2.0 * PULL * drop).sqrt() - v) / PULL) }

impl Plunge {
    /// How much of the brace is on, 0..1.
    #[cfg(test)] pub fn braced(&self) -> f32 { self.brace }
    /// How much of it is in the arms, 0..1.
    pub fn on(&self) -> f32 { self.arms }
    /// `vy` = vertical speed, `airborne` = falling freely (not on the ground), `aimed` = 0..1 weapon up: then only the legs move.
    pub fn pose(&mut self, rig: &mut Rig, i: &AnimInput, vy: f32, airborne: bool, aimed: f32, seed: f32, dt: f32) {
        let want = if airborne { smoothstep(FALL.0, FALL.1, -vy) } else { 0.0 };
        // both hands have work to do: aiming, building, reloading, healing
        let busy = !matches!(i.action, ActionKind::None | ActionKind::Swap) || i.hold == Hold::BuildPlan;
        let near = self.land_in.or_else(|| ground_in(i.drop, vy)).filter(|_| want > 0.0).map_or(0.0, |s| smoothstep(BRACE.0, BRACE.1, s));
        // on the ground the arms come down the way they would in a brace, while the landing takes over
        let braced = self.brace; self.brace = if airborne { near } else { (self.brace + dt / LAND.0).min(1.0) }; self.legs = want;
        self.arms = if airborne { damp(self.arms, want * if busy { 0.0 } else { 1.0 - saturate(aimed * 2.0) }, 24.0, dt) } else { damp(self.arms, 0.0, if busy || aimed > 0.3 { 24.0 } else { LAND.1 }, dt) };
        if self.arms < 0.002 && self.legs <= 0.0 { *self = Plunge { land_in: self.land_in, ..Default::default() }; return }
        if self.t == 0.0 { self.turned = [0.9 + 0.4 * seed, -1.2 + 0.4 * seed] } self.t += dt; for a in &mut self.turned { *a += TAU * TURNS.1 * self.arms * dt } // both begin near where they hang, one ahead of the other
        if braced == 0.0 && self.brace > 0.0 { self.stop = self.turned.map(|a| a + (DOWN - a + BACK).rem_euclid(TAU) - BACK) }
        let amp = lerp(1.0, WILDER.0, smoothstep(0.0, WILDER.1, self.t)); let wheel = self.turned[L]; let pedal = TAU * (TURNS.0 * self.t + seed * 0.7);
        self.trunk(rig, wheel, amp);
        if self.legs > 0.0 { for s in 0..2 { rig.foot[s] = self.foot(rig, s, pedal, amp) } }
        self.reach(rig, i, wheel, amp);
    }
    /// Back and head answer the arms; the body tips forward a little.
    fn trunk(&self, rig: &mut Rig, wheel: f32, amp: f32) {
        let loose = self.arms * (1.0 - self.brace); let (twist, roll) = (wheel.sin() * 0.16 * amp * loose, wheel.cos() * 0.07 * amp * loose); let lean = (0.06 + 0.10 * (amp - 1.0) / (WILDER.0 - 1.0)) * loose + 0.16 * self.arms * self.brace;
        let head = ry(-twist * 0.5) * rx(-0.16 * self.arms) * rig.hdq; rig.set_torso(ry(-twist * 0.4) * rig.hq, rx(-lean) * ry(twist) * rz(roll) * rig.cq, head);
    }
    /// Pedalling: forward over the top with the knee high, back underneath. Braced: legs together and a little ahead, knees bent.
    fn foot(&self, rig: &Rig, s: usize, pedal: f32, amp: f32) -> FootT {
        let k = sgn(s); let a = pedal + if s == L { 0.0 } else { TAU * 0.5 }; let hips = rig.hq * -Vec3::Z; let yaw = ry((-hips.x).atan2(-hips.z)); let was = rig.foot[s];
        let run = vec3(k * 0.11, -0.60 + 0.15 * amp * a.cos(), -0.08 - 0.175 * amp * a.sin()); let set = vec3(k * 0.095, -0.74, -0.17 + k * 0.02);
        let p = was.p.lerp(rig.hp + yaw * run.lerp(set, self.brace), self.legs); let q = nlerp(was.q, yaw * ry(-k * 0.08) * rx(lerp(-0.55 + 0.35 * a.sin(), 0.10, self.brace)), self.legs);
        FootT { p, q, pole: was.pole.lerp(yaw * vec3(k * 0.16, 0.10, -1.0), self.legs), toe: lerp(was.toe, -0.05, self.legs) }
    }
    /// Empty arms wheel backwards from the shoulder. What he carries stays in the right hand, held out to the side.
    fn reach(&self, rig: &mut Rig, i: &AnimInput, wheel: f32, amp: f32) {
        let to = rig.torso(); let frame = rig.cq; let full = i.hold == Hold::Empty;
        for s in 0..2 { let k = sgn(s); let carry = s == R && !full; let was = rig.hand[s];
            let free = if carry { let h = 0.05 * amp; let out = vec3(0.40 + h * wheel.cos(), -0.12 + h * wheel.sin(), -0.16); let grip = to.sh[R] + frame * out.lerp(vec3(0.32, -0.30, -0.20), self.brace); self.carried(rig, i, frame, grip) }
                else { // upper arm once round about the shoulder; behind him it cannot go straight back, so it goes wider
                    let a = lerp(self.turned[s], self.stop[s], self.brace); let behind = (-a.sin()).max(0.0); arm_fk(s, to.sh[s], frame * rx(a), 0.0, lerp(0.42 + 0.42 * behind, 0.72, self.brace), lerp(0.45 + 0.35 * behind / amp, 0.65, self.brace), 0.10, 0.22) };
            rig.hand[s] = was.mix(&free, self.arms); rig.shrug[s] = rig.shrug[s].lerp(vec2(0.10 + 0.05 * k * wheel.cos(), 0.0), self.arms); }
    }
    /// The right hand with the item, `grip` in model space: a gun points out and down, a pickaxe stands off from him.
    fn carried(&self, rig: &Rig, i: &AnimInput, frame: Quat, grip: Vec3) -> HandT {
        let item = frame * if i.hold == Hold::Pickaxe { ypr(-0.5, -0.45, -0.75) } else { ypr(-0.65, -0.45, -0.35) }; let q = (item * rig.wq.conjugate()).normalize(); HandT { p: grip - q * rig.wt, q, pole: frame * vec3(0.55, -0.75, 0.40), curl: rig.hand[R].curl }
    }
}
