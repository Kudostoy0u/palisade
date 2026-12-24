//! Full-body poses that replace the ground rig: freefall, glider hang, transport seat, elimination collapse and the winner's celebration.
//! Each writes a complete `Rig` in model space; the animator inertialises between them, so generators only need to be continuous within a mode.
use super::anim_math::*;
use pal_core::math::*;
use pal_core::*;
use std::f32::consts::{PI, TAU};

/// Glider hand grips in glider space (origin = grip point, see pal_gear) and where that origin sits in model space before sway.
pub const GLIDER_HANDS: [Vec3; 2] = [Vec3::new(-0.24, 0.0, 0.0), Vec3::new(0.24, 0.0, 0.0)];
const GLIDER_AT: Vec3 = Vec3::new(0.0, 2.08, -0.14);

#[derive(Clone, Debug, Default)]
pub struct Modes { /// 0 spread .. 1 head-down dive
    pub dive: f32, bank: Spring, surge: Spring, pub glider: (Vec3, Quat), pub fall: Fall }

/// Helper: body frame anchored at the hips.
struct Body { hp: Vec3, q: Quat }
impl Body { fn at(&self, x: f32, y: f32, z: f32) -> Vec3 { self.hp + self.q * vec3(x, y, z) } }

impl Modes {
    /// `hit`: direction the killing shot travelled, model space.
    pub fn enter(&mut self, m: MoveMode, v: Vec2, seed: f32, hit: Option<Vec3>) { if m == MoveMode::Dead { self.fall = Fall { side: if seed > 0.5 { 1.0 } else { -1.0 }, mom: v.clamp_length_max(8.0) / 8.0, push: hit.map_or(Vec2::ZERO, |h| vec2(h.x, h.z).normalize_or_zero()), ..Default::default() } } if m == MoveMode::Skydive { self.dive = 0.0 } }
    /// Decide how the body goes down: along the shot, plus its own momentum, plus downhill. Samples the ground once.
    pub fn lie(&mut self, ground: &dyn Fn(f32, f32) -> f32) {
        let g = |p: Vec2| { let y = ground(p.x, p.y); if y.is_finite() { y.clamp(-0.6, 0.5) } else { 0.0 } }; let f = &mut self.fall; let c = g(Vec2::ZERO); let grad = |r: f32, o: Vec2| vec2(g(o + vec2(r, 0.0)) - g(o - vec2(r, 0.0)), g(o + vec2(0.0, r)) - g(o - vec2(0.0, r))) / (2.0 * r);
        let hill = -grad(0.5, Vec2::ZERO).clamp_length_max(0.8); let want = f.push * 1.0 + f.mom * 1.1 + hill * 1.3; let fwd = vec2(0.0, -1.0);
        let (dir, kind) = if want.length() < 0.35 { (vec2(f.side, -0.25).normalize(), Kind::Crumple) } else { let d = want.normalize(); let a = d.angle_to(fwd).abs(); (d, if a < 1.05 { if f.mom.length() > 0.55 && f.mom.dot(d) > 0.4 { Kind::Tumble } else { Kind::Forward } } else if a > 2.0 { Kind::Back } else { Kind::Side }) };
        // yaw that brings the front, the back or a flank square onto the fall direction; +yaw turns left
        let yaw = (-dir.x).atan2(-dir.y); f.turn = match kind { Kind::Forward | Kind::Tumble => yaw, Kind::Back => wrap_angle(yaw - PI), _ => { f.side = if yaw > 0.0 { -1.0 } else { 1.0 }; wrap_angle(yaw + f.side * PI * 0.5) } }; f.dir = dir; f.kind = kind;
        // a wall or a ledge ahead: stay on this side of it
        let far = match kind { Kind::Tumble => 0.75 * f.mom.length() + 0.15, Kind::Back => 0.28, Kind::Forward => 0.22, Kind::Side => 0.16, Kind::Crumple => 0.08 }; let mut run = far; for k in 1..=4 { let d = (far + 0.7) * k as f32 / 4.0; if (g(dir * d) - c).abs() > 0.45 { run = (d - 1.0).clamp(0.0, far); break } } f.slide = dir * run;
        // plane through the ground under the body as it will lie
        let gr = grad(0.45, f.slide).clamp_length_max(0.9); f.h = g(f.slide) - gr.dot(f.slide); f.g = gr; f.n = vec3(-gr.x, 1.0, -gr.y).normalize();
    }
    /// `v` model-space velocity, `t` seconds since the mode began, `time` a free-running clock.
    pub fn pose(&mut self, rig: &mut Rig, i: &AnimInput, v: Vec3, t: f32, time: f32, dt: f32) {
        match i.mode { MoveMode::Skydive => self.skydive(rig, i, v, t, time, dt), MoveMode::Glide => self.glide(rig, i, v, t, time, dt), MoveMode::Dead => self.dead(rig, t), _ => self.seat(rig, time) }
        rig.wfree = None;
    }
    fn skydive(&mut self, rig: &mut Rig, i: &AnimInput, v: Vec3, _t: f32, time: f32, dt: f32) {
        self.dive = damp(self.dive, smoothstep(31.0, 46.0, -v.y), 12.0, dt); let d = self.dive; let side = self.bank.update((v.x * 0.022 - i.yaw_rate * 0.10).clamp(-0.6, 0.6), 1.3, 0.8, dt); let push = self.surge.update((-v.z * 0.012).clamp(-0.25, 0.3), 1.2, 0.8, dt);
        let n = |f: f32, p: f32| (time * f * TAU + p).sin() * 0.6 + (time * f * 2.7 * TAU + p * 1.7).sin() * 0.4; let buzz = lerp(1.0, 0.45, d);
        // belly-to-earth spread -> streamlined head-down
        let pitch = lerp(-1.38, -2.72, d) - push * (1.0 - d) + 0.035 * n(0.7, 0.0) * buzz; let q = ry(-side * 0.5) * rx(pitch) * ry(side * 1.1); let b = Body { hp: vec3(0.0, 0.98, 0.0), q };
        rig.hp = b.hp; let arch = lerp(0.20, 0.04, d); let cq = q * rx(arch) * ry(0.05 * n(0.5, 1.0)); rig.set_torso(q * rx(-arch * 0.5), cq, cq * rx(lerp(0.62, 0.62, d)) * ry(-side * 0.5)); let to = rig.torso();
        for s in 0..2 { let k = sgn(s); let w = n(2.1, s as f32 * 2.0) * 0.022 * buzz; let ph = n(1.7, 4.0 + s as f32 * 1.3) * 0.022 * buzz;
            let sp = vec3(k * (0.33 - side * k * 0.04), 0.10 + k * side * 0.10, 0.10 + w); let dv = vec3(k * 0.10, -0.49, 0.09 + w * 0.5); let p = to.sh[s] + cq * sp.lerp(dv, d);
            let h = cq * vec3(k * 0.85, 0.55, 0.12 + w * 3.0).lerp(vec3(k * 0.05, -1.0, 0.1), d); let n_ = cq * vec3(0.0, 0.05, -1.0).lerp(vec3(-k, 0.0, 0.1), d);
            rig.hand[s] = HandT { p, q: hand_rot(s, h, n_), pole: cq * vec3(k * 0.35, -0.85, 0.35).lerp(vec3(k * 0.8, 0.0, 0.7), d), curl: 0.15 }; rig.shrug[s] = vec2(0.12 * (1.0 - d), 0.0);
            let fp = b.at(k * 0.27, -0.62, 0.33 + ph).lerp(b.at(k * 0.075, -0.875, 0.035 + ph * 0.5), d); let fq = q * ry(-k * 0.2) * rx(lerp(-1.25, -1.15, d));
            rig.foot[s] = FootT { p: fp, q: fq, pole: q * vec3(k * 0.45, 0.0, -1.0), toe: -0.1 }; }
    }
    fn glide(&mut self, rig: &mut Rig, i: &AnimInput, v: Vec3, t: f32, time: f32, dt: f32) {
        let bank = self.bank.update((v.x * 0.030 - i.yaw_rate * 0.16).clamp(-0.5, 0.5), 0.75, 0.55, dt); let trail = self.surge.update((-v.z * 0.026).clamp(-0.15, 0.48) + if t < 0.5 { 0.35 * (1.0 - t * 2.0) } else { 0.0 }, 0.7, 0.45, dt); let idle = (time * 0.33 * TAU).sin();
        let gq = rz(-bank * 0.8) * rx(-0.06 + 0.02 * idle); let gp = GLIDER_AT + vec3(0.0, 0.012 * idle, 0.0); self.glider = (gp, gq);
        // the body is a pendulum below the bar
        let sw = rz(-bank * 0.55) * rx(-trail - 0.03 * idle); let hp = gp + sw * vec3(0.0, -1.105, 0.12); let hq = sw * rx(-0.06); let cq = sw * rx(0.12) * ry(-bank * 0.2);
        rig.hp = hp; rig.set_torso(hq, cq, ry(-i.yaw_rate * -0.06) * rx((i.aim_pitch * 0.6).clamp(-0.8, 0.5)) * rz(-bank * 0.2)); let b = Body { hp, q: sw };
        for s in 0..2 { let k = sgn(s); let g = gp + gq * GLIDER_HANDS[s]; let q = hand_rot(s, gq * vec3(-k * 0.05, 0.75, -0.62), gq * vec3(-k * 0.05, -0.62, -0.75)); let bn = binds(); rig.hand[s] = HandT { p: g - q * (bn.h0[s] * 0.075 + bn.p0[s] * 0.018), q, pole: sw * vec3(k * 0.9, -0.35, -0.25), curl: 1.0 }; rig.shrug[s] = vec2(0.32, 0.03);
            let lag = (time * 0.33 * TAU - 0.9 - s as f32 * 0.5).sin(); let f = b.at(k * 0.10 - bank * 0.10, if s == L { -0.80 } else { -0.72 }, if s == L { 0.10 } else { 0.24 } + trail * 0.22 + 0.025 * lag); rig.foot[s] = FootT { p: f, q: sw * ry(-k * 0.12) * rx(-0.62 - trail * 0.4), pole: sw * vec3(k * 0.18, 0.0, -1.0), toe: 0.0 }; }
    }
    fn seat(&mut self, rig: &mut Rig, time: f32) {
        let br = (time * 1.7).sin(); let hp = vec3(0.0, 0.52, 0.10); rig.hp = hp; rig.set_torso(rx(0.10), rx(-0.10 + 0.012 * br), rx(0.0)); let to = rig.torso(); let _ = to;
        for s in 0..2 { let k = sgn(s); rig.foot[s] = FootT { p: vec3(k * 0.17, 0.09, -0.36), q: ry(-k * 0.18), pole: vec3(k * 0.15, 0.6, -1.0), toe: 0.0 }; rig.hand[s] = HandT { p: vec3(k * 0.15, 0.66, -0.20), q: hand_rot(s, vec3(-k * 0.35, -0.2, -1.0), vec3(-k * 0.2, -1.0, 0.1)), pole: vec3(k * 0.8, -0.2, 0.5), curl: 0.35 }; }
    }
    /// Five ways down, all from one description: the body tips about its feet along `dir`, turns to land flush, lies on the slope and settles with one bounce.
    fn dead(&mut self, rig: &mut Rig, t: f32) {
        use Kind::*; let f = &self.fall; let k = f.side; type C<'a> = &'a [(f32, f32)];
        // tip (fraction of a quarter turn), hip height, knee buckle, chest pitch (+ = arched back), slide along the ground
        let (tip, high, knee, arch, go): (C, C, C, C, C) = match f.kind {
            Forward => (&[(0.0, 0.0), (0.12, 0.05), (0.30, 0.36), (0.50, 1.0), (0.57, 0.965), (0.68, 1.0)], &[(0.0, 0.95), (0.12, 0.84), (0.28, 0.56), (0.50, 0.145), (0.57, 0.175), (0.68, 0.135)], &[(0.0, 0.0), (0.22, 1.0)], &[(0.0, 0.0), (0.05, 0.22), (0.24, -0.22), (0.46, 0.14), (0.62, 0.03)], &[(0.0, 0.0), (0.5, 0.9), (0.75, 1.0)]),
            Tumble => (&[(0.0, 0.0), (0.10, 0.14), (0.26, 0.60), (0.40, 1.03), (0.50, 0.96), (0.62, 1.0)], &[(0.0, 0.95), (0.12, 0.84), (0.26, 0.55), (0.40, 0.15), (0.49, 0.20), (0.62, 0.135)], &[(0.0, 0.0), (0.14, 0.7), (0.30, 0.45)], &[(0.0, 0.0), (0.10, -0.25), (0.36, 0.28), (0.60, 0.04)], &[(0.0, 0.0), (0.40, 0.72), (0.95, 1.0)]),
            Back => (&[(0.0, 0.0), (0.07, 0.10), (0.24, 0.40), (0.45, 1.0), (0.53, 0.96), (0.66, 1.0)], &[(0.0, 0.95), (0.10, 0.88), (0.26, 0.58), (0.45, 0.15), (0.53, 0.175), (0.66, 0.130)], &[(0.0, 0.0), (0.28, 0.55)], &[(0.0, 0.0), (0.06, 0.32), (0.30, -0.30), (0.46, 0.05), (0.60, 0.0)], &[(0.0, 0.0), (0.45, 0.95), (0.7, 1.0)]),
            Side => (&[(0.0, 0.0), (0.10, 0.06), (0.32, 0.36), (0.54, 1.0), (0.62, 0.955), (0.74, 1.0)], &[(0.0, 0.95), (0.24, 0.58), (0.40, 0.36), (0.54, 0.150), (0.62, 0.18), (0.74, 0.150)], &[(0.0, 0.0), (0.22, 1.0)], &[(0.0, 0.0), (0.24, -0.26), (0.60, -0.18)], &[(0.0, 0.0), (0.54, 0.9), (0.8, 1.0)]),
            Crumple => (&[(0.0, 0.0), (0.36, 0.05), (0.58, 0.34), (0.80, 1.0), (0.88, 0.965), (0.99, 1.0)], &[(0.0, 0.95), (0.16, 0.74), (0.30, 0.50), (0.36, 0.52), (0.46, 0.48), (0.80, 0.150), (0.88, 0.17), (0.99, 0.150)], &[(0.0, 0.0), (0.28, 1.0)], &[(0.0, 0.0), (0.30, -0.12), (0.52, -0.55), (0.84, -0.24)], &[(0.3, 0.0), (0.8, 1.0)]) };
        let (tip, high, knee, arch, go) = (curve(tip, t), curve(high, t), curve(knee, t), curve(arch, t), curve(go, t)); let lie = smoothstep(0.35, 1.0, tip); let limp = smoothstep(0.05, 0.55, t);
        let land = |x: f32, z: f32| f.h + f.g.x * x + f.g.y * z; let s = f.slide * go; rig.hp = vec3(s.x, land(s.x, s.y) + high, s.y);
        let slope = nlerp(Quat::IDENTITY, Quat::from_rotation_arc(Vec3::Y, f.n), smoothstep(0.1, 1.0, tip)); let q = slope * tilt(f.dir * (tip * PI * 0.5)) * ry(f.turn * smoothstep(0.0, 0.6, tip)); let flank = matches!(f.kind, Side | Crumple); let front = matches!(f.kind, Forward | Tumble);
        // knees folding under a still-upright body tip the pelvis back a little
        let hq = q * rx(0.20 * knee * (1.0 - tip)) * ry(if flank { -k * 0.30 } else { k * 0.10 } * lie); let cq = q * rx(arch) * ry(if flank { -k * 0.45 } else { -k * 0.10 } * lie) * rz(k * 0.08 * lie);
        let head = if front { cq * ry(k * 1.02 * lie) * rx(-0.25 * limp * (1.0 - lie) + 0.06 * lie) } else if flank { cq * rx(-0.30 * limp) * rz(-k * 0.20 * lie) } else { cq * rx(-0.42 * limp * (1.0 - lie)) * ry(k * 0.65 * lie) * rx(0.10 * lie) }; rig.set_torso(hq, cq, head); let to = rig.torso();
        let yaw0 = ry(f.turn * 0.25);
        for s in 0..2 { let g = sgn(s); let near = g == k; // `near`: the ground side of a side fall, the bent-leg side otherwise
            // --- legs: stay where they stood until the body has gone past them, then follow it down
            let st = yaw0 * vec3(g * 0.13, 0.0, if s == L { -0.09 } else { 0.10 }); let st = vec3(st.x, land(st.x, st.z) + 0.09, st.z); let kn = vec3(st.x + rig.hp.x * 0.6, 0.0, 0.0) + yaw0 * vec3(0.0, 0.0, 0.34) + vec3(0.0, 0.0, rig.hp.z * 0.6); let kn = vec3(kn.x, land(kn.x, kn.z) + 0.12, kn.z);
            let (o, foot, out) = match f.kind { Forward => if near { (vec3(g * 0.21, -0.66, -0.02), rx(-1.25) * ry(-g * 0.5), 0.9) } else { (vec3(g * 0.10, -0.83, -0.04), rx(-1.30) * ry(g * 0.35), 0.15) }, Tumble => if near { (vec3(g * 0.17, -0.78, -0.03), rx(-1.30) * ry(-g * 0.4), 0.5) } else { (vec3(g * 0.13, -0.70, 0.02), rx(-1.20) * ry(g * 0.3), 0.7) },
                Back => if near { (vec3(g * 0.17, -0.56, 0.035), rx(-1.40), 0.45) } else { (vec3(g * 0.14, -0.84, 0.045), rx(-0.62) * ry(-g * 0.65), 0.5) }, _ => if near { (vec3(g * 0.05, -0.66, 0.30), rx(-0.65), 0.1) } else { (vec3(g * 0.05, -0.60, 0.0), rx(-0.65), 0.1) } };
            let whip = if f.kind == Back { window(t, 0.22, 0.40, 0.46, 0.66) * 0.16 } else if f.kind == Tumble { window(t, 0.22, 0.38, 0.42, 0.60) * 0.26 } else { 0.0 };
            let lp = rig.hp + q * o + Vec3::Y * whip; let fold = knee * if f.kind == Back { 0.0 } else if f.kind == Tumble { 0.35 } else { 1.0 }; let mut p = st.lerp(kn, fold).lerp(lp, lie); p.y = p.y.max(land(p.x, p.z) + 0.07 + 0.02 * lie);
            let up = nlerp(ry(-g * 0.12), rx(-1.1), fold); rig.foot[s] = FootT { p, q: nlerp(up, q * foot, lie), pole: (yaw0 * vec3(g * 0.2, 0.0, -1.0)).lerp(q * if front { vec3(g, 0.0, 0.12 - 0.3 * out) } else { vec3(g * out, 0.0, -1.0) }, lie), toe: 0.0 };
            // --- arms: thrown by the hit, then either reaching for the ground or trailing the body
            let fling = window(t, 0.0, 0.10, 0.16, 0.42); let reach = if front { smoothstep(0.10, 0.34, t) } else { 0.0 }; let hang = arm_fk(s, to.sh[s], nlerp(cq, Quat::IDENTITY, 0.5 * (1.0 - tip)), lerp(0.1, match f.kind { Back => 1.25, Tumble => 1.5, _ => -0.35 }, fling).max(reach * 1.35), 0.22 + 0.55 * fling, lerp(0.75, 0.45, limp), 0.25, 0.3);
            let (h, kx, n) = match f.kind { Forward | Tumble => if near { (vec3(g * 0.20, 0.27, -0.055), vec3(-g * 0.15, 1.0, 0.0), -Vec3::Z) } else { (vec3(g * 0.23, if f.kind == Tumble { 0.16 } else { -0.40 }, -0.055), vec3(g * 0.25, if f.kind == Tumble { 1.0 } else { -1.0 }, 0.0), if f.kind == Tumble { -Vec3::Z } else { Vec3::Z }) },
                Back => if near { (vec3(g * 0.40, 0.14, 0.060), vec3(g * 0.8, 0.6, 0.0), -Vec3::Z) } else { (vec3(-g * 0.09, -0.27, -0.165), vec3(-g * 0.9, -0.3, 0.05), Vec3::Z) }, _ => if near { (vec3(g * 0.10, 0.10, -0.42), vec3(-g * 0.1, 0.15, -1.0), vec3(-g, 0.0, 0.0)) } else { (vec3(-g * 0.05, -0.24, -0.34), vec3(-g * 0.1, 0.15, -1.0), vec3(-g, 0.0, 0.0)) } };
            let mut lp = to.sh[s] + cq * h; lp.y = lp.y.max(land(lp.x, lp.z) + 0.05); let laid = HandT { p: lp, q: hand_rot(s, cq * kx, cq * n), pole: if front { cq * vec3(g * 1.0, -0.25, 0.25) } else if f.kind == Back { cq * vec3(g * 0.9, -0.5, 0.35) } else { cq * vec3(g * 0.2, -0.8, 0.4) + Vec3::Y * 0.3 }, curl: 0.35 };
            let mut h = hang.mix(&laid, lie); h.p.y = h.p.y.max(land(h.p.x, h.p.z) + 0.045); rig.hand[s] = h; }
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Kind { Forward, Tumble, Back, Side, #[default] Crumple }
/// How this body falls: direction (model x, z), yaw to land flush, slide, and the ground plane it ends on.
#[derive(Clone, Debug, Default)]
pub struct Fall { pub kind: Kind, side: f32, mom: Vec2, push: Vec2, dir: Vec2, turn: f32, slide: Vec2, h: f32, g: Vec2, n: Vec3 }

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
