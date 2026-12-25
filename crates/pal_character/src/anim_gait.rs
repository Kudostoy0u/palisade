//! Locomotion: distance-phased gait with truly planted feet. A planted foot is locked to the ground and carried by -velocity and -yaw,
//! so it cannot slide; swings are authored hermite arcs from lift-off to the predicted landing. Idle uses the same feet with timed corrective
//! steps, which gives turn-in-place, start and stop steps for free.
use super::anim_math::*;
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

/// Ankle relative to the ball of the foot in bind pose: 6 cm above it, 13 cm behind.
pub(super) const ANKLE_BACK: f32 = 0.13;
pub(super) const ANKLE_UP: f32 = 0.06;
const BALL_Y: f32 = 0.03;

#[derive(Clone, Copy, Debug, Default)]
pub struct Foot {
    /// ball of the foot on the ground plane, model space (x, z)
    pub ball: Vec2, pub yaw: f32, pub planted: bool,
    /// swing progress (0..1), progress offset at lift-off, and where the swing began
    s: f32, s0: f32, from: Vec2, from_yaw: f32,
    /// clearance and pitch of the previous frame, plus decaying offsets that hide regime switches
    h: f32, pitch: f32, dh: f32, dp: f32, /// toe-joint bend
    toe: f32,
    /// smoothed ground height / slope under the foot
    pub gy: f32, pub gp: f32, /// last raw sample, and the decaying offset that hides a step in it
    ry: f32, oy: f32,
    /// extra heel lift used to reach at the end of a stance; released during the swing
    pub roll: f32,
    /// true on the frame the foot touches down
    pub strike: bool,
}
#[derive(Clone, Debug)]
pub struct Gait {
    pub feet: [Foot; 2], /// left-foot phase 0..1; the right foot is half a cycle later. Contact at 0.
    pub phase: f32, pub moving: bool, pub hip_yaw: f32, back: bool, still: f32, /// smoothed movement direction (x, z) and speed
    pub dir: Vec2, pub speed: f32, /// posture speed: follows `speed` up at once, lets go of the run slowly after a stop
    pub pose: f32, /// smoothed `fwd`, picks between the forward, sideways and backward foot rolls
    way: f32, /// true on the frame the direction of travel reversed: the stride restarts from where the feet are
    pub flip: bool, pub duty: f32, pub lead: usize, /// body rhythm shown last frame and the offsets that hide a jump of the phase
    beat: [f32; 5], bofs: [f32; 5], /// rise per metre along the direction of travel
    grade: f32, fold: f32, /// speed one frame ago
    last: f32, /// 0..1: short quick steps, while he strikes or throws
    pub haste: f32,
}
/// What the rest of the body needs to know about this frame's stride.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stride { pub mv: f32, pub run: f32, pub sprint: f32, pub crouch: f32, pub ph: f32, /// dot of movement with hip facing
    pub fwd: f32, pub bob: f32, pub sway: f32, pub pel_yaw: f32, pub pel_roll: f32, /// arm swing, -1..1
    pub arm: f32, /// how far the arms are in their running carriage, 0..1: they fold and open slower than the legs change pace
    pub fold: f32 }

/// Seconds per full cycle against speed. Shared with `cycle_length` so audio can match.
fn period(v: f32, crouch: f32) -> f32 { let w = curve(&[(0.4, 1.06), (1.5, 0.98), (3.0, 0.83), (4.2, 0.73), (5.6, 0.667), (7.8, 0.597), (10.0, 0.54)], v); lerp(w, curve(&[(0.4, 1.20), (1.5, 1.05), (3.0, 0.80), (5.0, 0.64)], v), crouch) }
/// Ground contact as a fraction of the full cycle. Both feet are free for 0.5 - duty per step.
fn duty(v: f32, crouch: f32) -> f32 { let w = curve(&[(0.4, 0.66), (1.5, 0.58), (3.0, 0.39), (4.2, 0.323), (5.6, 0.266), (7.8, 0.190), (10.0, 0.175)], v) - smoothstep(4.8, 5.6, v) * lerp(0.035, 0.009, smoothstep(5.6, 7.8, v)); lerp(w, curve(&[(0.4, 0.66), (1.5, 0.60), (3.0, 0.53), (5.0, 0.34)], v), crouch) }
/// Metres travelled per full two-step cycle at a given speed (footsteps land every half of this).
pub fn cycle_length(speed: f32, crouch: bool) -> f32 { let c = crouch as u8 as f32; (period(speed, c) * speed).max(0.45) }

// Foot pitch, + = heel up. Stance is indexed by stance progress, swing by swing progress; the ends of each pair match.
const ST_RUN: &[(f32, f32)] = &[(0.0, -0.16), (0.16, 0.0), (0.45, 0.0), (0.78, 0.38), (1.0, 0.95)];
const SW_RUN: &[(f32, f32)] = &[(0.0, 0.95), (0.16, 1.25), (0.42, 1.0), (0.66, 0.42), (0.86, -0.14), (1.0, -0.16)];
const ST_WALK: &[(f32, f32)] = &[(0.0, -0.32), (0.16, 0.0), (0.55, 0.0), (0.82, 0.35), (1.0, 0.78)];
const SW_WALK: &[(f32, f32)] = &[(0.0, 0.78), (0.2, 0.8), (0.5, 0.25), (0.75, -0.18), (1.0, -0.32)];
/// Sneaking: set down on the heel, rolled over the whole sole, off the toes; the free foot stays close to the ground and reaches far ahead.
const ST_SNEAK: &[(f32, f32)] = &[(0.0, -0.42), (0.20, 0.0), (0.50, 0.0), (0.80, 0.28), (1.0, 0.66)];
const SW_SNEAK: &[(f32, f32)] = &[(0.0, 0.66), (0.18, 0.68), (0.48, 0.25), (0.74, -0.30), (1.0, -0.42)];
const LIFT_SNEAK: &[(f32, f32)] = &[(0.0, 0.0), (0.18, 0.085), (0.45, 0.13), (0.75, 0.085), (0.92, 0.03), (1.0, 0.0)];
const ST_BACK: &[(f32, f32)] = &[(0.0, 0.42), (0.22, 0.05), (0.35, 0.0), (0.8, 0.0), (1.0, -0.10)];
const SW_BACK: &[(f32, f32)] = &[(0.0, -0.10), (0.3, 0.45), (0.65, 0.65), (1.0, 0.42)];
const ST_SIDE: &[(f32, f32)] = &[(0.0, 0.08), (0.2, 0.0), (0.6, 0.0), (1.0, 0.55)];
const SW_SIDE: &[(f32, f32)] = &[(0.0, 0.55), (0.25, 0.65), (0.65, 0.2), (1.0, 0.08)];
/// Ball-of-foot clearance.
const LIFT_FWD: &[(f32, f32)] = &[(0.0, 0.0), (0.14, 0.10), (0.34, 0.215), (0.56, 0.16), (0.8, 0.085), (0.93, 0.036), (1.0, 0.0)];
/// Sprinting: recover the heel early, then unfold the knee through the forward swing.
const LIFT_SPRINT: &[(f32, f32)] = &[(0.0, 0.0), (0.10, 0.13), (0.32, 0.32), (0.56, 0.265), (0.8, 0.15), (0.93, 0.055), (1.0, 0.0)];
const LIFT_LOW: &[(f32, f32)] = &[(0.0, 0.0), (0.2, 0.07), (0.5, 0.12), (0.8, 0.06), (1.0, 0.0)];

impl Gait {
    pub fn new() -> Gait {
        let f = |x: f32| Foot { ball: vec2(x, -ANKLE_BACK), planted: true, ..Default::default() };
        Gait { feet: [f(-0.115), f(0.115)], phase: 0.0, moving: false, hip_yaw: 0.0, back: false, still: 1.0, dir: vec2(0.0, -1.0), speed: 0.0, pose: 0.0, way: 1.0, flip: false, beat: [0.0; 5], bofs: [0.0; 5], grade: 0.0, fold: 0.0, last: 0.0, haste: 0.0, duty: 0.6, lead: L }
    }
    /// Where each foot wants to rest: ball position and yaw for the current stance.
    fn rest(s: usize, bladed: f32, crouch: f32) -> (Vec2, f32) {
        // relaxed: feet under hips, slightly staggered. bladed: left foot leads, right foot back and turned out. crouch: wide, right heel up behind.
        let (r, b, c) = if s == L { ((vec2(-0.125, -0.165), 0.10), (vec2(-0.13, -0.30), -0.06), (vec2(-0.16, -0.37), 0.02)) } else { ((vec2(0.135, -0.10), -0.24), (vec2(0.17, 0.045), -0.62), (vec2(0.17, 0.13), -0.42)) };
        let p = r.0.lerp(b.0, bladed); (p.lerp(c.0, crouch), lerp(lerp(r.1, b.1, bladed), c.1, crouch))
    }
    /// Advance and return the stride signals. `v` model-space ground velocity (x, z), `dyaw` how far the actor turned this frame,
    /// `blade` the hip yaw the current hold prefers, `bladed` 0..1 how much of a shooting stance to take.
    #[allow(clippy::too_many_arguments)]
    pub fn update(&mut self, v: Vec2, dyaw: f32, dt: f32, grounded: bool, sprint: f32, crouch: f32, blade: f32, bladed: f32, yaw_rate: f32) -> Stride {
        let speed = v.length(); for f in &mut self.feet { f.strike = false }
        // the ground moves under the body
        for f in &mut self.feet { if f.planted || !grounded { f.ball = rot2(f.ball, -dyaw); f.yaw -= dyaw } else { f.from = rot2(f.from, -dyaw); f.from_yaw -= dyaw } if f.planted && grounded { f.ball -= v * dt } }
        self.hip_yaw = wrap_angle(self.hip_yaw - dyaw * (1.0 - smoothstep(0.5, 2.5, speed)));
        self.flip = false; if speed > 0.2 { let d = v / speed; self.flip = d.dot(self.dir) < -0.3 && (self.moving || speed > 0.45); self.dir = if self.speed < 0.6 || self.flip { d } else { let k = 1.0 - (-26.0 * dt).exp(); let m = self.dir.lerp(d, k); if m.length() > 0.2 { m.normalize() } else { d } } }
        self.speed = damp(self.speed, speed, 30.0, dt); self.pose = damp(self.pose, speed, if speed < self.pose { 9.5 } else { 30.0 }, dt);
        let vs = speed.max(0.4); let facing = self.dir.dot(vec2(-self.hip_yaw.sin(), -self.hip_yaw.cos())); // sideways and backward strides are shorter and quicker
        let quick = 1.0 - 0.27 * (1.0 - facing.abs()).powf(0.7) - 0.13 * (-facing).max(0.0); let haste = self.haste * smoothstep(1.5, 3.5, speed); let quick = quick * (1.0 - 0.52 * (self.grade.abs() - 0.12).clamp(0.0, 0.60)); let (t, d) = (period(vs, crouch) * quick * (1.0 - 0.18 * haste), duty(vs, crouch) * (1.0 + 0.22 * haste) * (1.0 - 0.45 * self.grade.clamp(0.0, 0.6) * smoothstep(3.0, 6.0, speed))); // uphill the rear foot, below and behind, has to let go earlier
        let len = (t * vs).max(0.45); self.duty = damp(self.duty, d, 13.0, dt); let d = self.duty;
        let was = self.moving && !self.flip; let brakes = speed < 2.6 && self.last - speed > 20.0 * dt; self.last = speed; // braking hard: the stride is over, the front foot goes down now and takes the weight
        self.moving = grounded && speed > if was { 0.25 } else { 0.45 } && !brakes;
        // --- hips turn toward the direction of travel; past ~95 degrees they face away from it and the feet run backwards
        let th = (-self.dir.x).atan2(-self.dir.y); let lim = if self.back { 1.45 } else { 1.8 }; if self.moving || !grounded { self.back = th.abs() > lim }
        let rel = if self.back { wrap_angle(th - PI) } else { th };
        let max = lerp(0.86, 1.05, sprint); let turn = rel.signum() * max * (1.0 - (-rel.abs() * 1.25 / max).exp()).min(1.0); let turn = lerp(turn, rel, sprint * 0.6);
        let mv = smoothstep(0.3, 2.2, self.pose);
        let feet_yaw = { let (a, b) = (self.feet[L], self.feet[R]); let (ra, rb) = (Self::rest(L, bladed, crouch).1, Self::rest(R, bladed, crouch).1); (wrap_angle(a.yaw - ra) + wrap_angle(b.yaw - rb)) * 0.5 };
        let want = if self.moving || !grounded { turn + blade * 0.35 * (1.0 - sprint) } else { blade + feet_yaw.clamp(-0.95, 0.95) * 0.85 };
        self.hip_yaw = damp_angle(self.hip_yaw, want.clamp(-1.35, 1.35), if self.moving { 16.0 } else { 12.0 }, dt).clamp(-1.4, 1.4);
        // --- phase
        let jump = self.moving && !was;
        if jump {
            // start: the rear foot (along the travel direction) swings first; the other one is already loaded and mid-stance
            let front = |f: &Foot| f.ball.dot(self.dir); let sup = if front(&self.feet[L]) > front(&self.feet[R]) { L } else { R };
            let sup = if self.feet[sup].planted || !self.feet[1 - sup].planted { sup } else { 1 - sup };
            self.phase = 0.40 * d + if sup == L { 0.0 } else { 0.5 };
        }
        let dphi = if self.moving { v.length() * dt / len } else { 0.0 }; if self.moving || !grounded { self.phase = (self.phase + if grounded { dphi } else { dt * 0.45 }).fract() }
        self.still = if self.moving { 0.0 } else { self.still + dt };
        let fwd = self.dir.dot(vec2(-self.hip_yaw.sin(), -self.hip_yaw.cos()));
        self.way = if self.moving && !was { fwd } else { damp(self.way, fwd, 11.0, dt) }; let way = self.way;
        // when both feet are out of place the worse one recovers first
        let landing = [L, R].map(|s| self.feet[s].planted || self.feet[s].s > 0.6 && self.feet[s].ball.dot(self.dir) > 0.0);
        let err = [L, R].map(|s| { let (p, y) = Self::rest(s, bladed, crouch); let f = &self.feet[s]; f.ball.distance(p) + 0.25 * wrap_angle(y - f.yaw).abs() });
        if grounded { for s in 0..2 {
            let travel = d * len; let width = lerp(lerp(0.105, 0.075, smoothstep(3.0, 7.0, speed)), 0.13, crouch);
            let side = rot2(vec2(sgn(s) * width, 0.0), self.hip_yaw); let land = side + self.dir * travel * lerp(lerp(lerp(0.47, lerp(0.42, 0.41, smoothstep(3.6, 5.6, speed)), fwd.max(0.0)), 0.50, 1.0 - fwd.abs()), 0.52, crouch) - rot2(vec2(0.0, 1.0), self.hip_yaw) * 0.03;
            let toe_out = -sgn(s) * lerp(0.10, 0.02, sprint); let land_yaw = self.hip_yaw + toe_out;
            let other = self.feet[1 - s].planted; let f = &mut self.feet[s];
            if self.moving {
                let p = (self.phase + if s == L { 0.0 } else { 0.5 }).fract();
                // braking stretches the stance: a foot that has just left the ground is not caught again behind him, it goes on into the next step
                let late = !f.planted && p > d * 0.5 && f.s < 0.6;
                if p < d && !late {
                    if !f.planted { f.planted = true; f.strike = true; let over = p * len; if f.s > 0.95 { f.ball = land - self.dir * over; f.yaw = land_yaw } else { f.dh += f.h; f.dp += f.pitch } }
                    let u = p / d; let w = smoothstep(2.4, 4.6, speed) * (1.0 - crouch); let fw = way.max(0.0); let bw = (-way).max(0.0); let sw = (1.0 - fw - bw).max(0.0);
                    f.pitch = (fw * lerp(lerp(curve(ST_WALK, u), curve(ST_SNEAK, u), crouch), curve(ST_RUN, u), w) + bw * curve(ST_BACK, u) + sw * curve(ST_SIDE, u)) / (fw + bw + sw) * smoothstep(0.3, 1.6, speed); f.h = 0.0; f.s = 0.0;
                } else {
                    let q = ((p - d) / (1.0 - d)).max(0.0);
                    if f.planted || !was { f.s0 = if f.planted && was { 0.0 } else { q.min(0.7) }; f.planted = false; f.from = f.ball; f.from_yaw = f.yaw; }
                    // timing shifts with speed; a foot in the air never skips ahead because of it
                    let u = saturate((q - f.s0) / (1.0 - f.s0)).min(f.s + 5.5 * dt); f.s = u;
                    // leave the ground at ground speed, overshoot slightly and retract into contact
                    let back = -self.dir * len * (1.0 - d) * (1.0 - f.s0); let (m0, m1) = (back * 0.64, back * 0.52);
                    f.ball = vec2(hermite(f.from.x, land.x, m0.x, m1.x, u), hermite(f.from.y, land.y, m0.y, m1.y, u)); f.yaw = f.from_yaw + wrap_angle(land_yaw - f.from_yaw) * ease(u * 1.15);
                    let w = smoothstep(2.4, 4.6, speed) * (1.0 - crouch); let fw = way.max(0.0); let bw = (-way).max(0.0); let sw = (1.0 - fw - bw).max(0.0); let n = fw + bw + sw; let k = smoothstep(0.3, 1.6, speed);
                    f.pitch = (fw * lerp(lerp(curve(SW_WALK, q), curve(SW_SNEAK, q), crouch), curve(SW_RUN, q), w) + bw * curve(SW_BACK, q) + sw * curve(SW_SIDE, q)) / n * k;
                    let hi = lerp(curve(LIFT_FWD, u), curve(LIFT_SPRINT, u), smoothstep(5.6, 7.8, speed)); let lo = curve(LIFT_LOW, u); f.h = (fw * lerp(lerp(lo, curve(LIFT_SNEAK, u), crouch), hi, w) + (bw + sw) * lo * lerp(0.9, 1.25, w)) / n;
                }
            } else {
                let (rp, ry) = Self::rest(s, bladed, crouch);
                if f.planted {
                    f.h = 0.0; f.pitch = 0.0; let e = f.ball.distance(rp); let ey = wrap_angle(ry - f.yaw).abs(); let k = smoothstep(0.15, 0.7, self.still);
                    let fast = yaw_rate.abs() > 0.4; let (lp, ly) = if fast { (0.17, 0.60) } else { (lerp(0.17, 0.045, k), lerp(0.60, 0.20, k)) };
                    // a stop leaves one foot far behind: it follows as soon as the front foot carries him
                    let left = self.still < 0.4 && f.ball.dot(self.dir) < -0.40 && landing[1 - s]; if (other && err[s] + 0.02 >= err[1 - s] || left) && (e > lp || ey > ly) { f.planted = false; f.s = 0.0; f.from = f.ball; f.from_yaw = f.yaw; }
                } else {
                    if was { f.from = f.ball; f.from_yaw = f.yaw; f.s0 = f.s.min(0.75); f.s = 0.0; }
                    // right after a stop the airborne foot plants at once so the trailing one can catch up
                    let stop = 1.0 - smoothstep(0.10, 0.22, self.still); let ahead = f.from.dot(self.dir) > 0.12 && self.still - dt * (1.0 + f.s * 9.0) < 0.10 && stop > 0.0; let rp = if ahead { rp.lerp(f.from, 0.70) } else { rp }; f.s += dt / lerp(lerp(0.27, 0.17, smoothstep(1.5, 6.0, yaw_rate.abs()).max(smoothstep(0.18, 0.40, f.from.distance(rp)) * 0.8)), if ahead { 0.075 } else { lerp(0.12, 0.19, smoothstep(0.40, 0.75, f.from.distance(rp))) /* a long way back takes its time */ }, stop); let u = ease(f.s); let big = saturate(f.from.distance(rp) / 0.35 + wrap_angle(ry - f.from_yaw).abs() * 0.4);
                    // aim slightly past the target while turning so the step does not immediately fall behind
                    f.ball = f.from.lerp(rot2(rp, (yaw_rate * 0.05).clamp(-0.35, 0.35)), u); f.yaw = f.from_yaw + wrap_angle(ry + (yaw_rate * 0.07).clamp(-0.5, 0.5) - f.from_yaw) * u;
                    let a = saturate(f.s); f.h = 4.0 * a * (1.0 - a) * lerp(0.035, 0.075, big); f.pitch = curve(&[(0.0, 0.0), (0.25, 0.42), (0.6, 0.12), (0.85, -0.08), (1.0, 0.0)], a) * lerp(0.6, 1.0, big);
                    if f.s >= 1.0 { f.planted = true; f.strike = big > 0.3; f.h = 0.0; f.pitch = 0.0 }
                }
            }
        } }
        // uphill the slope itself already bends the ankle, so the heel lifts less
        if self.moving { let k = 1.0 - 0.6 * self.grade.clamp(0.0, 0.7); for f in &mut self.feet { if f.pitch > 0.0 { f.pitch *= k } } }
        // a loaded foot pivots on its ball before the ankle or the leg run out of range (fast turns, reversals)
        let pull = 1.0 - (-60.0 * dt).exp(); for f in &mut self.feet { let e = wrap_angle(f.yaw - self.hip_yaw); let c = e.clamp(-0.95, 0.95); if e != c { f.yaw = self.hip_yaw + lerp(e.clamp(-1.35, 1.35), c, pull) } let l = f.ball.length(); if l > 0.80 { f.ball *= if f.planted { lerp(1.0, 0.80 / l, pull) } else { (0.80 + (l - 0.80) * 0.3).min(0.95) / l } } }
        // --- pelvis rhythm: lowest at mid-stance when running, highest at mid-stance when walking
        let run = smoothstep(2.6, 4.8, self.pose) * (1.0 - crouch); let mid = TAU * (self.phase - d * 0.5); let g = mv * grounded as u8 as f32;
        let amp = lerp(lerp(-0.016, 0.046, run), 0.060, sprint) * lerp(1.0, 0.35, crouch);
        self.fold = damp(self.fold, run.max(sprint) * mv, if run * mv > self.fold { 11.0 } else { 7.0 }, dt); let fwd = way; let mut st = Stride { mv: g, run, sprint, crouch, ph: self.phase, fwd, arm: (TAU * (self.phase - 0.03)).cos() * fwd, fold: self.fold, bob: -amp * (2.0 * mid).cos() * g, sway: -lerp(lerp(0.028, 0.016, run), 0.034, crouch) * mid.cos() * g, pel_yaw: -lerp(lerp(lerp(0.10, 0.23, run), 0.28, sprint), 0.24, crouch) * (TAU * self.phase).cos() * fwd * g, pel_roll: -lerp(lerp(0.05, 0.065, run), 0.025, crouch) * mid.cos() * g };
        // the phase jumps when the stride restarts: hips and arms glide over to the new beat
        let now = [st.bob, st.sway, st.pel_yaw, st.pel_roll, st.arm]; let k = (-11.0 * dt).exp(); for n in 0..5 { if jump { self.bofs[n] = self.beat[n] - now[n] } self.bofs[n] *= k; self.beat[n] = now[n] + self.bofs[n]; }
        [st.bob, st.sway, st.pel_yaw, st.pel_roll, st.arm] = self.beat; st
    }
    /// Remember what was shown so a regime switch can be blended out, and fold in the decaying offsets. Call once after `update`.
    pub fn settle(&mut self, prev: [(f32, f32); 2], switched: bool, dt: f32) { let halt = !self.moving; for (f, p) in self.feet.iter_mut().zip(prev) { if switched { f.dh = p.0 - f.h; f.dp = p.1 - f.pitch } let k = if halt && !f.planted { -44.0f32 } else { -16.0 }; /* a braking foot is flat when it lands, else the toe creeps after it */ let k = (k * dt).exp(); f.dh *= k; f.dp *= k; let up = (f.pitch + f.dp + f.roll).clamp(0.0, 1.0); f.toe = damp(f.toe, up * if f.planted { 1.0 } else { 1.0 - smoothstep(0.0, 0.35, f.s) * 0.75 }, 24.0, dt); } }
    pub fn shown(&self) -> [(f32, f32); 2] { [0, 1].map(|i| { let f = &self.feet[i]; (f.h + f.dh, f.pitch + f.dp) }) }
    /// Sample the ground under both feet (detail 0 only).
    pub fn ground(&mut self, g: Option<&dyn Fn(f32, f32) -> f32>, dt: f32) {
        for f in &mut self.feet { let (mut y, mut p) = (0.0, 0.0);
            if let Some(g) = g { let fd = vec2(-f.yaw.sin(), -f.yaw.cos()); let (a, b) = (f.ball + fd * 0.03, f.ball - fd * 0.19); let (ya, yb) = (g(a.x, a.y), g(b.x, b.y)); if ya.is_finite() && yb.is_finite() { let (ya, yb) = (ya.clamp(-0.62, 0.60), yb.clamp(-0.62, 0.60)); p = ((ya - yb) / 0.22).atan(); y = ya;
                // steep: a hillside is straight between toe and heel, the edge of a step is not
                if p.abs() > 0.40 { let c = (a + b) * 0.5; let m = g(c.x, c.y); if !m.is_finite() || (m - (ya + yb) * 0.5).abs() > 0.025 || p.abs() > 0.80 { p = 0.0; y = ya.max(yb) } } } }
            // the ground may pass under the foot as fast as a hillside does; anything quicker is a step and is blended in
            let r = if f.planted { 22.0 } else { 14.0 }; let lim = (self.speed * 0.9 + 0.3) * dt; let j = y - f.ry; f.ry = y; f.oy -= j - j.clamp(-lim, lim); f.oy *= (-r * dt).exp(); f.gy = y + f.oy; f.gp = damp(f.gp, p, r, dt); }
        let slope = (self.feet[L].gp + self.feet[R].gp) * 0.5; self.grade = damp(self.grade, slope.clamp(-0.7, 0.7).tan() * self.way, 7.0, dt);
    }
    /// Ankle target for a grounded foot; `extra` rolls it further onto the ball when the leg runs out of length.
    /// Somebody else decides where this foot is (a gesture): ball (x, z), yaw, metres off the ground, heel up (+) or toes up (-), whether it stands, and whether it came down just now.
    /// Standing about afterwards goes on from there, so nothing slides when the gesture ends.
    #[allow(clippy::too_many_arguments)]
    pub fn place(&mut self, s: usize, ball: Vec2, yaw: f32, lift: f32, heel: f32, planted: bool, strike: bool) {
        let old = self.feet[s];
        self.feet[s] = Foot { ball, yaw, planted, from: ball, from_yaw: yaw, s: 0.0, s0: 0.0, h: lift, pitch: heel, dh: 0.0, dp: 0.0, toe: heel.clamp(0.0, 1.0), roll: 0.0, strike, ..old };
        self.moving = false; self.still = 1.0; self.hip_yaw = 0.0; self.speed = 0.0; self.pose = 0.0;
    }
    /// The gesture is over: a foot in the air steps to where it rests, from exactly where it is; one that stands comes down on its sole.
    pub fn release(&mut self) {
        for f in &mut self.feet {
            (f.dh, f.dp) = (f.h, f.pitch);
            if !f.planted { f.s = 0.0; f.from = f.ball; f.from_yaw = f.yaw; }
            (f.h, f.pitch) = (0.0, 0.0);
        }
    }
    pub fn foot(&self, s: usize, extra: f32) -> FootT {
        let f = &self.feet[s]; let (h, pitch) = (f.h + f.dh, f.pitch + f.dp + extra); let heel = (-pitch).max(0.0); let base = ry(f.yaw) * rx(f.gp); let q = base * rx(-pitch);
        // pivot about the ball when the heel is up, about the heel when the toe is up
        let ball = vec3(f.ball.x, f.gy + BALL_Y + h.max(0.0) + heel.sin() * 0.19, f.ball.y);
        let knee_out = -sgn(s) * 0.10; FootT { p: ball + q * vec3(0.0, ANKLE_UP, ANKLE_BACK), q, pole: ry(lerp(self.hip_yaw, self.hip_yaw + wrap_angle(f.yaw - self.hip_yaw).clamp(-0.9, 0.9), 0.6) + knee_out) * -Vec3::Z, toe: f.toe }
    }
    /// Airborne legs: lead knee drives up on the rise, both legs reach for the ground on the fall.
    pub fn air_feet(&mut self, hp: Vec3, vy: f32, speed: f32, t: f32) -> [FootT; 2] {
        let rise = smoothstep(-3.5, 3.0, vy); let go = smoothstep(0.5, 4.0, speed); let long = smoothstep(0.7, 1.6, t); let pedal = (t * 7.0).sin() * long; let hy = ry(self.hip_yaw);
        [0, 1].map(|s| { let lead = s == self.lead; let k = sgn(s); let ph = if lead { pedal } else { -pedal };
            let up = if lead { vec3(k * 0.10, lerp(-0.60, -0.44, go), lerp(-0.06, -0.30, go)) } else { vec3(k * 0.10, lerp(-0.66, -0.68, go), lerp(0.08, 0.40, go)) };
            let dn = if lead { vec3(k * 0.12, -0.76, lerp(-0.05, -0.20, go)) } else { vec3(k * 0.13, -0.73, lerp(0.10, 0.20, go)) } + vec3(0.0, ph.max(0.0) * 0.12, -ph * 0.16);
            let p = hp + hy * dn.lerp(up, rise); let pitch = lerp(if lead { 0.10 } else { 0.45 }, if lead { 0.45 } else { 1.0 }, rise); let q = hy * ry(-k * 0.08) * rx(-pitch);
            let f = &mut self.feet[s]; let b = p + q * vec3(0.0, -ANKLE_UP, -ANKLE_BACK); f.ball = vec2(b.x, b.z); f.yaw = self.hip_yaw - k * 0.08; f.planted = false; f.h = 0.0; f.pitch = 0.0; f.dh = 0.0; f.dp = 0.0; f.s = 0.0; f.from = f.ball; f.from_yaw = f.yaw;
            FootT { p, q, pole: ry(self.hip_yaw - k * 0.16) * -Vec3::Z, toe: 0.1 } })
    }
    pub fn takeoff(&mut self) { let f = |i: usize| self.feet[i].ball.dot(self.dir); self.lead = if self.moving { if f(L) > f(R) { R } else { L } } else { L }; }
    /// Touch down: running landings strike with the lead foot, standing landings plant both.
    pub fn land(&mut self, speed: f32) {
        if speed > 0.8 { self.moving = true; self.phase = if self.lead == L { 0.04 } else { 0.54 }; let l = self.lead; self.feet[l].planted = true; self.feet[l].strike = true; let o = &mut self.feet[1 - l]; o.planted = false; o.s0 = 0.3; o.from = o.ball; o.from_yaw = o.yaw; }
        else { self.moving = false; self.still = 0.0; for f in &mut self.feet { f.planted = true; f.strike = true; } }
    }
}
