//! Full-body poses that replace the ground rig: free fall and glider (in `anim_sky`), transport seat, elimination collapse and the winner's celebration.
//! Each writes a complete `Rig` in model space; the animator inertialises between them, so generators only need to be continuous within a mode.
use super::anim_fall::Fall;
use super::anim_math::*;
use super::anim_sky::Sky;
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::TAU;

#[derive(Clone, Debug, Default)]
pub struct Modes { /// free fall and glider
    pub sky: Sky, pub fall: Fall }

impl Modes {
    /// `v` model-space velocity, `t` seconds since the mode began, `near` the last metre above the ground (see `Sky::glide`), `time` a free-running clock.
    #[allow(clippy::too_many_arguments)]
    pub fn pose(&mut self, rig: &mut Rig, i: &AnimInput, v: Vec3, t: f32, near: Option<f32>, time: f32, dt: f32) {
        match i.mode { MoveMode::Skydive => self.sky.fall(rig, v, i.yaw, time, dt), MoveMode::Glide => self.sky.glide(rig, i, v, t, near, time, dt), MoveMode::Dead => self.fall.pose(rig, v, t), _ => self.seat(rig, time) }
        rig.wfree = None;
    }
    fn seat(&mut self, rig: &mut Rig, time: f32) {
        let br = (time * 1.7).sin(); let hp = vec3(0.0, 0.52, 0.10); rig.hp = hp; rig.set_torso(rx(0.10), rx(-0.10 + 0.012 * br), rx(0.0)); let to = rig.torso(); let _ = to;
        for s in 0..2 { let k = sgn(s); rig.foot[s] = FootT { p: vec3(k * 0.17, 0.09, -0.36), q: ry(-k * 0.18), pole: vec3(k * 0.15, 0.6, -1.0), toe: 0.0 }; rig.hand[s] = HandT { p: vec3(k * 0.15, 0.66, -0.20), q: hand_rot(s, vec3(-k * 0.35, -0.2, -1.0), vec3(-k * 0.2, -1.0, 0.1)), pole: vec3(k * 0.8, -0.2, 0.5), curl: 0.35 }; }
    }
}

/// Celebration layered over the grounded rig: two small hops with a fist pump, then an open-armed wave to the crowd. Loops every 3.2 s.
/// Returns (hip offset y, foot lift) and is followed by `celebrate_arms` once the torso is posed.
pub fn celebrate_body(t: f32) -> (f32, f32) {
    let c = t.rem_euclid(3.2); let hop = |c: f32| -> (f32, f32) { let a = c / 0.62; if !(0.0..1.0).contains(&a) { return (0.0, 0.0) } let y = curve(&[(0.0, 0.0), (0.24, -0.13), (0.38, 0.0), (0.58, 0.17), (0.78, 0.0), (0.88, -0.09), (1.0, 0.0)], a); (y, if (0.38..0.78).contains(&a) { y } else { 0.0 }) };
    let (a, b) = (hop(c - 0.05), hop(c - 0.72)); (a.0 + b.0, a.1 + b.1)
}
pub fn celebrate_arms(rig: &mut Rig, t: f32, empty: bool, w: f32) {
    let to = rig.torso(); let c = t.rem_euclid(3.2); let cq = rig.cq; let pump = window(c, 0.10, 0.36, 1.25, 1.55); let beat = curve(&[(0.05, 0.0), (0.22, 1.0), (0.38, 0.0), (0.66, 0.0), (0.88, 1.0), (1.05, 0.0)], c); let open = window(c, 1.45, 1.85, 2.75, 3.15); let wave = (c * TAU * 1.5).sin() * open;
    for s in [L, R] { let k = sgn(s); let main = s == L; let hold = !empty && s == R;
        let rest = rig.hand[s]; let up = HandT { p: to.sh[s] + cq * vec3(k * lerp(0.14, 0.22, beat), lerp(0.46, 0.14, beat), lerp(-0.12, -0.16, beat)), q: hand_rot(s, cq * vec3(k * 0.02, 1.0, -0.12), cq * vec3(-k * 0.25, 0.05, 1.0)), pole: cq * vec3(k * 0.8, -0.5, -0.35), curl: 1.0 };
        let cheer = HandT { p: to.sh[s] + cq * vec3(k * (0.33 + 0.07 * wave * k), 0.29, -0.10), q: hand_rot(s, cq * vec3(k * (0.35 + 0.35 * wave * k), 1.0, -0.05), cq * vec3(-k * 0.1, 0.05, -1.0)), pole: cq * vec3(k * 0.6, -0.8, 0.1), curl: if hold { 1.0 } else { 0.05 } };
        let a = if main { pump } else { 0.0 }; let brace = if main || hold { 0.0 } else { pump }; let hip = HandT { p: to.sh[s] + cq * vec3(k * 0.13, -0.30 - 0.03 * beat, -0.19 + 0.10 * beat), q: hand_rot(s, cq * vec3(-k * 0.1, 0.25, -1.0), cq * vec3(-k, 0.1, 0.0)), pole: cq * vec3(k * 0.45, -0.2, 1.0), curl: 1.0 }; rig.hand[s] = rest.mix(&up, a * w).mix(&hip, brace * w).mix(&cheer, open * w * if hold { 0.0 } else { 1.0 }); rig.shrug[s].x += (a + open) * 0.25 * w; }
}
