//! Riding in and on vehicles. The seat owns the hips and the feet, the upper body keeps its own life: a driver steers with both hands on the
//! grips, a passenger carries, aims and works the weapon exactly as on foot, or holds on with the free hand.
use super::anim_math::*;
use super::anim_upper::{Ctx, Upper};
use super::anim_gait::Stride;
use pal_core::{math::*, skeleton::*, vehicle::*};
use pal_core::*;

#[derive(Clone, Debug, Default)]
pub struct Seated { /// felt acceleration after the body's own give: first thrown, then leaning against it
    roll: Spring, nod: Spring, jolt: Spring, /// aim direction against the seat, + = left
    turn: f32, /// 1 = both hands belong to the weapon or an action, 0 = the free hand holds on
    pub busy: f32, was: Vec3 }

/// Hand closed around a bar at `at`: `h` knuckle direction, `n` palm normal, `r` bar radius.
fn hold_bar(s: usize, at: Vec3, h: Vec3, n: Vec3, r: f32, pole: Vec3) -> HandT { let b = binds(); let q = hand_rot(s, h, n); HandT { p: at - q * (b.h0[s] * 0.075 + b.p0[s] * r), q, pole, curl: 1.0 } }

/// Riding along with the pickaxe: it stands on its head between his feet, the right hand on the end of the handle. Across the lap it went through the door.
fn prop_tool(rig: &mut Rig, s: &SeatPose) {
    const HEAD: f32 = 0.51; const GRIP: f32 = 0.15; // from the tool's origin to the top of the head, and to where the hand closes
    let at = |v: Vec3| if v.is_finite() { v.clamp_length_max(4.0) } else { Vec3::ZERO }; let floor = (at(s.feet[0]) + at(s.feet[1])) * 0.5 + vec3(0.0, 0.01, 0.10);
    let up = vec3(0.04, 1.0, 0.20).normalize(); let q = Quat::from_rotation_arc(Vec3::Y, up) * rx(std::f32::consts::PI); let p = floor + up * HEAD;
    rig.wfree = Some((p, q, 1.0)); rig.hand[R] = hold_bar(R, p + up * GRIP, up, Vec3::NEG_X, 0.018, vec3(0.85, -0.45, 0.30));
}

impl Seated {
    pub fn enter(&mut self) { *self = Seated::default() }
    #[allow(clippy::too_many_arguments)]
    pub fn pose(&mut self, rig: &mut Rig, up: &mut Upper, i: &AnimInput, s: &SeatPose, time: f32, left: Option<Vec3>, sight: Option<f32>, dt: f32) {
        let fin = |v: Vec3, m: f32| if v.is_finite() { v.clamp_length_max(m) } else { Vec3::ZERO }; let sway = fin(s.sway, 2.5); let steer = if s.steer.is_finite() { s.steer.clamp(-1.0, 1.0) } else { 0.0 }; let e = if s.enter.is_finite() { saturate(s.enter) } else { 1.0 };
        let open = s.role == SeatRole::Open; let driver = s.role == SeatRole::Driver; let give = if open { 1.25 } else { 0.85 };
        // thrown first (the spring overshoots into the lean), then braced against the load
        let kick = (sway - self.was).clamp_length_max(1.0); self.was = sway; self.roll.v -= kick.x * 1.3 * give; self.nod.v += kick.z * 1.1 * give; self.jolt.v += kick.y * 0.25;
        let roll = self.roll.update((sway.x * 0.17).clamp(-0.26, 0.26) * give + steer * if driver { 0.05 } else { 0.0 }, 1.7, 0.55, dt).clamp(-0.45, 0.45); let nod = self.nod.update((sway.z * -0.13).clamp(-0.20, 0.22) * give, 1.8, 0.55, dt).clamp(-0.40, 0.40); let jolt = self.jolt.update(0.0, 3.2, 0.45, dt).clamp(-0.05, 0.05);
        // where the passenger looks and aims, against the direction the seat faces
        let f = s.rot * -Vec3::Z; let seat_yaw = (-f.x).atan2(-f.z); let rel = if s.rot.is_finite() { wrap_angle(i.yaw - seat_yaw) } else { 0.0 }; let act = !driver && (up.aimed > 0.2 || !matches!(i.action, ActionKind::None | ActionKind::Swap)); self.busy = damp(self.busy, act as u8 as f32, if act { 15.0 } else { 6.0 }, dt); let busy = self.busy;
        self.turn = damp_angle(self.turn, rel.clamp(-2.5, 2.5) * if driver { 0.0 } else { lerp(0.35, 1.0, busy) }, lerp(7.0, 22.0, busy), dt); let turn = self.turn;
        // --- hips and torso
        let hips_yaw = turn * if open { 0.45 } else { 0.22 }; let back = if driver { 0.13 } else if open { -0.06 } else { 0.07 } * (1.0 - busy); let breath = (time * 1.65).sin() * 0.008; let hip = fin(s.hip, 4.0) + vec3(0.0, jolt, 0.0);
        let hq = ry(hips_yaw) * rz(roll * 0.45) * rx(back * 1.1 + nod * 0.35); let look = rel.clamp(-1.25, 1.25); let prop = i.hold == Hold::Pickaxe && !driver; let gun = i.hold != Hold::Empty && !driver && !prop;
        if gun || busy > 0.02 {
            // the weapon layer thinks the body faces the aim: give it that frame, then turn everything it made back into the seat
            let q = ry(turn); let inv = q.conjugate(); let mut r = Rig { hp: inv * hip, ..Default::default() }; let st = Stride::default(); let hy = wrap_angle(hips_yaw - turn);
            let c = Ctx { i, st: &st, time, hip_yaw: hy.clamp(-1.35, 1.35), lean: Vec2::ZERO, hip_roll: 0.0, left, sight, air: 0.0, vy: 0.0, squash: 0.0, lead: 1.0, go: 0.0 }; up.pose(&mut r, &c);
            let tilt = rz(roll) * rx(nod + back * 0.5); let piv = hip; let t = |p: Vec3| piv + tilt * (q * p - piv); *rig = Rig { hp: hip, hq: hq, sq: tilt * q * r.sq, cq: tilt * q * r.cq, nq: rz(roll * 0.5) * q * r.nq, hdq: rz(roll * 0.15) * q * r.hdq, hand: [L, R].map(|n| HandT { p: t(r.hand[n].p), q: tilt * q * r.hand[n].q, pole: tilt * q * r.hand[n].pole, ..r.hand[n] }), wfree: r.wfree.map(|(p, w, k)| (t(p), tilt * q * w, k)), ..r };
        } else {
            let cq = ry(turn * 0.7 + steer * if driver { 0.10 } else { 0.0 }) * rz(roll) * rx(back * 0.35 + nod + breath - 0.04); rig.set_torso(hq, cq, ry(look * 0.95 + steer * if driver { 0.22 } else { 0.0 }) * rz(roll * 0.15) * rx((i.aim_pitch * 0.6).clamp(-0.6, 0.6))); rig.hp = hip; let to = rig.torso();
            for n in 0..2 { let k = sgn(n); rig.hand[n] = HandT { p: hip + ry(hips_yaw) * vec3(k * 0.15, 0.13, -0.30), q: hand_rot(n, vec3(-k * 0.30, -0.20, -1.0), vec3(0.0, -1.0, 0.0)), pole: vec3(k * 0.9, -0.4, 0.4), curl: 0.35 }; rig.shrug[n] = vec2(0.03, 0.0); } let _ = to;
        }
        // --- grips
        for n in 0..2 { let k = sgn(n); let at = fin(s.hands[n], 4.0); let w = if driver { 1.0 } else if n == L { 1.0 - busy } else if gun || prop || !open { 0.0 } else { 1.0 - busy }; if w < 0.002 { continue }
            let bar = if driver { let a = steer * 0.9; hold_bar(n, at, rz(a) * vec3(-k * 0.42, 0.50, -0.76), rz(a) * vec3(-k * 0.62, -0.42, -0.66), 0.018, vec3(k * 0.62, -0.90, 0.10)) } else { hold_bar(n, at, vec3(k * 0.35, 0.10, -0.93), vec3(k * 0.10, -1.0, -0.05), 0.020, vec3(k * 0.85, -0.35, 0.45)) };
            // a grip out of reach is let go rather than stretched for
            let sh = rig.torso().sh[n]; let far = smoothstep(0.60, 0.72, bar.p.distance(sh)); rig.hand[n] = rig.hand[n].mix(&bar, ease(w * (1.0 - far))); }
        if prop { prop_tool(rig, s) }
        // --- legs: soles on the floor, knees up and slightly apart, one heel working the pedal
        for n in 0..2 { let k = sgn(n); let sole = fin(s.feet[n], 4.0); let hj = hip + hq * (bp([J::ThighL, J::ThighR][n]) - bp(J::Hips)); let ahead = smoothstep(0.35, 0.75, hj.z - sole.z); let press = if driver && n == R { (sway.z * 0.25).clamp(-0.12, 0.12) } else { 0.0 }; let q = ry(-k * 0.12 + hips_yaw * 0.35) * rx(0.38 * ahead + press); rig.foot[n] = FootT { p: sole + q * vec3(0.0, 0.09, 0.05), q, pole: vec3(k * if open { 0.42 } else { 0.20 }, 0.75, -0.70), toe: 0.0 }; }
        if e < 0.999 { self.climb(rig, s, e) }
    }
    /// Climbing in: a hand on the frame first, the near leg over, the hips follow in an arc, the far leg last.
    fn climb(&self, rig: &mut Rig, s: &SeatPose, e: f32) {
        let side = if s.side.is_finite() { s.side.clamp(-1.0, 1.0) } else { 0.0 }; let out = if side.abs() < 0.3 { vec3(0.0, 0.0, 0.85) } else { vec3(side * 0.85, 0.0, 0.10) }; let floor = (s.feet[0].y + s.feet[1].y) * 0.5; let from = vec3(s.hip.x, floor + 0.62, s.hip.z) + out;
        let a = ease(smoothstep(0.08, 0.92, e)); let arc = (a * std::f32::consts::PI).sin(); let to = rig.hp; let hp = from.lerp(to, a) + Vec3::Y * 0.17 * arc; let d = hp - to; rig.hp = hp;
        let duck = Quat::from_axis_angle(Vec3::Y.cross(-out).normalize_or(Vec3::X), 0.42 * arc + 0.10 * (1.0 - a)); rig.hq = duck * rig.hq; rig.sq = duck * rig.sq; rig.cq = duck * rig.cq; rig.nq = nlerp(rig.nq, duck * rig.nq, 0.5);
        let near = if side < -0.3 { R } else { L }; let sh = rig.torso().sh; for n in 0..2 { let lead = n == near; let u = if lead { smoothstep(0.02, 0.52, e) } else { smoothstep(0.42, 0.96, e) }; let f = &mut rig.foot[n]; let start = vec3(f.p.x, floor - 0.22, f.p.z) + out; let u2 = ease(u); let over = (u2 * std::f32::consts::PI).sin(); f.p = start.lerp(f.p, u2) + Vec3::Y * 0.34 * over; f.q = nlerp(Quat::IDENTITY, f.q, u2) * rx(-0.45 * over);
            // the first hand finds its grip early and pulls, the other one comes in with the body
            let g = if lead { smoothstep(0.0, 0.30, e) } else { smoothstep(0.45, 0.90, e) }; let k = sgn(n); let h = &mut rig.hand[n]; let hang = HandT { p: sh[n] + vec3(k * 0.16, -0.36, -0.20), q: hand_rot(n, vec3(0.0, -0.6, -0.8), vec3(-k, 0.0, 0.0)), pole: vec3(k, -0.3, 0.6), curl: 0.3 }; *h = hang.mix(h, g); }
        if let Some(w) = &mut rig.wfree { w.0 += d }
    }
}
