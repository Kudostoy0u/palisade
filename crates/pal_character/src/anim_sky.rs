//! The body in the air: free fall and the glider.
//!
//! Everything is read from what the animator already gets: velocity, turn, aim. Nothing here has to be told what the player presses.
//! * Free fall blends four attitudes (`OPEN`, `WIDE`, `TRACK`, `DIVE`) by the real velocity. They are lists of joint angles, so any mix of them keeps every bone at its length.
//! * Under the glider the body is a weight on a bar: the wing answers first, the trunk swings after it, the legs after the trunk. Opening it is the curves in `OPENING`.
//! Model space as everywhere: -Z ahead, +X right. "Body space" is the same with the trunk upright, so belly = -Z and head = +Y.
use super::anim_math::*;
use pal_core::math::*;
use pal_core::{skeleton::J, *};
use std::f32::consts::TAU;

/// Hand grips in glider space (origin = middle of the bar, see pal_gear).
pub const GLIDER_HANDS: [Vec3; 2] = [Vec3::new(-0.24, 0.0, 0.0), Vec3::new(0.24, 0.0, 0.0)];
/// Where the bar is when he hangs quietly, and how far his hips are from it then.
const BAR: Vec3 = Vec3::new(0.0, 2.08, -0.14);
const HANG: f32 = 1.15;
/// The folded glider in his pack, from the chest joint.
const PACK: Vec3 = Vec3::new(0.0, 0.10, 0.24);
/// How far a wrist gets from the resting shoulder with the arm straight and the shoulder pulled up.
const ARM: f32 = 0.595;
const HIPS: Vec3 = Vec3::new(0.0, 0.98, 0.0);

/// An attitude in free fall. All in radians, in body space, the same for both sides.
macro_rules! attitude { ($($(#[$doc:meta])* $f:ident),*) => {
    #[derive(Clone, Copy)] struct Attitude { $($(#[$doc])* $f: f32),* }
    impl Attitude { fn mix(&self, o: &Attitude, t: f32) -> Attitude { Attitude { $($f: lerp(self.$f, o.$f, t)),* } } }
} }
attitude! {
    /// trunk tipped forward from upright: a quarter turn lies flat, more has the head low
    lean, /// chest bent back against the hips
    arch, /// chin up from the chest
    chin, /// upper arm: 0 along the body, a quarter turn straight out, more towards the head; and how far it points to the belly side
    arm_out, arm_low, /// the same for the forearm
    fore_out, fore_low, /// 0 palm to the ground .. 1 palm to the thigh
    palm, /// thigh: out to the side, and back
    leg_out, leg_back, knee, /// stretched toes
    point
}
/// Hands off: belly down in a relaxed arch, elbows and knees bent, the wind holds the limbs up.
const OPEN: Attitude = Attitude { lean: 1.42, arch: 0.30, chin: 0.62, arm_out: 1.42, arm_low: -0.20, fore_out: 2.60, fore_low: -0.12, palm: 0.0, leg_out: 0.36, leg_back: 0.10, knee: 0.85, point: 0.65 };
/// Braking: chest up, everything spread against the wind.
const WIDE: Attitude = Attitude { lean: 1.02, arch: 0.34, chin: 0.42, arm_out: 1.78, arm_low: 0.16, fore_out: 1.98, fore_low: 0.22, palm: 0.0, leg_out: 0.62, leg_back: -0.12, knee: 0.38, point: 0.35 };
/// Forward: one straight line along the flight, arms swept back. Limbs a little apart, or nobody could read it from the camera behind him.
const TRACK: Attitude = Attitude { lean: 1.77, arch: 0.02, chin: 0.90, arm_out: 0.85, arm_low: -0.24, fore_out: 0.80, fore_low: -0.20, palm: 0.30, leg_out: 0.15, leg_back: 0.02, knee: 0.06, point: 1.05 };
/// Head down, arms at the sides.
const DIVE: Attitude = Attitude { lean: 2.70, arch: 0.02, chin: 0.42, arm_out: 0.17, arm_low: -0.10, fore_out: 0.06, fore_low: -0.02, palm: 1.0, leg_out: 0.03, leg_back: 0.02, knee: 0.04, point: 1.10 };

/// What opening the glider does on top of flying it. Seconds since the bar was grabbed; 0 at the end of each curve is quiet flight.
mod opening {
    pub const LENGTH: f32 = 1.15;
    /// he still lies in the air as the wing catches, swings through under it, ahead of it and back (radians, + = feet behind)
    pub const SWING: &[(f32, f32)] = &[(0.0, 1.20), (0.08, 1.12), (0.26, 0.18), (0.44, -0.55), (0.78, 0.14), (LENGTH, 0.0)];
    /// the legs crack after the trunk (thighs, + = ahead)
    pub const KICK: &[(f32, f32)] = &[(0.0, -0.30), (0.17, -0.45), (0.47, 0.95), (0.82, -0.10), (LENGTH, 0.0)];
    /// distance from the bar: arms jerk straight, then he bounces up in them (metres)
    pub const STRETCH: &[(f32, f32)] = &[(0.0, 0.0), (0.12, 0.02), (0.24, 0.02), (0.42, -0.15), (0.68, 0.01), (0.90, 0.0)];
    /// the wing snatches the bar up and settles (metres)
    pub const SNATCH: &[(f32, f32)] = &[(0.0, 0.0), (0.10, -0.03), (0.25, 0.15), (0.48, -0.03), (0.75, 0.0)];
    /// the wing: folded until both hands hold the bar, then full at once with the pull (`MoveEvent::GliderOpened`), a little too far, still
    pub const UNFOLD: &[(f32, f32)] = &[(0.0, 0.0), (super::CATCH, 0.45), (0.21, 1.0), (0.27, 1.12), (0.46, 1.0)];
    /// A glider with ribs, wheels or a roof stands 0.56 s after the key (`Unfold` in pal_app wings.rs) and pulls a second time, about half as hard.
    /// The same four curves for that, seconds since the glider opened.
    pub const SWING_2: &[(f32, f32)] = &[(0.54, 0.0), (0.63, 0.09), (0.80, -0.16), (1.02, 0.03), (LENGTH, 0.0)];
    pub const KICK_2: &[(f32, f32)] = &[(0.54, 0.0), (0.65, -0.35), (0.84, 0.62), (1.04, -0.06), (LENGTH, 0.0)];
    pub const STRETCH_2: &[(f32, f32)] = &[(0.54, 0.0), (0.61, 0.07), (0.76, -0.07), (0.96, 0.0)];
    pub const SNATCH_2: &[(f32, f32)] = &[(0.54, 0.0), (0.62, 0.12), (0.80, -0.03), (1.00, 0.0)];
    /// and how long it takes to fold it away
    pub const FOLD: f32 = 0.22;
}

/// What the air does to him this frame, from his velocity.
struct Flow { /// m/s
    ahead: f32, down: f32, side: f32, /// m/s²: to his right, ahead and down
    turn: f32, surge: f32, sink: f32 }

/// What the wing does, for whoever draws it. Its place and tilt are in `Animator::glider_xform`, bank and nose included.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GliderAir { /// 0 folded in the pack, 1 open, up to 1.12 as it cracks open; draw it as long as this is above 0, he may stand on the ground by then
    pub open: f32, /// -1..1, + = right side down
    pub bank: f32, /// 0..1
    pub brake: f32 }

/// Free fall and glider, one per person.
#[derive(Clone, Debug, Default)]
pub struct Sky { /// the glider in model space
    pub glider: (Vec3, Quat), open: f32, /// seconds after the glider in which stopping is part of the landing: two easy steps, no skid
    pub alight: f32, /// his glider has a frame that needs time to stand, and pulls once more when it does
    pub frame: bool,
    slow: Vec3, track: Spring, dive: Spring, wide: Spring, heading: Spring, roll: Spring,
    wing: Spring, nose: Spring, swing: Spring, trail: Spring, legs: Spring, fast: Spring, brake: Spring, reach: f32 }

/// Direction of a limb in body space: `out` to its own side from hanging down, `low` towards the belly.
fn limb_dir(k: f32, out: f32, low: f32) -> Vec3 { let (s, c) = low.sin_cos(); let (so, co) = out.sin_cos(); vec3(k * so * c, -co * c, -s) }
/// End of a two-bone limb from the directions of its bones, and which way the joint between them points. `rest`: the same for a straight limb.
fn reach_out(l: &Limb, root: Vec3, q: Quat, upper: Vec3, lower: Vec3, rest: Vec3) -> (Vec3, Vec3) { (root + q * (upper * l.a + lower * l.b), q * (upper - lower + rest * 0.12)) }
/// Two slow sines: gusts, without randomness.
fn gust(time: f32, hz: f32, phase: f32) -> f32 { (time * hz * TAU + phase).sin() * 0.6 + (time * hz * 2.7 * TAU + phase * 1.7).sin() * 0.4 }

impl Sky {
    pub fn enter(&mut self, m: MoveMode, v: Vec3, yaw: f32) {
        self.slow = ry(yaw) * v; self.reach = 0.0;
        match m {
            MoveMode::Skydive => { self.track = Spring::default(); self.dive = Spring::default(); self.wide = Spring::default(); self.heading = Spring::default(); self.roll = Spring::default() }
            MoveMode::Glide => { self.open = 0.0; self.wing = Spring::default(); self.nose = Spring::default(); self.swing = Spring::default(); self.trail = Spring::default(); self.legs = Spring::default(); self.fast = Spring::default(); self.brake = Spring::default() }
            _ => {}
        }
    }
    /// Acceleration is what the velocity gained over its own past tenth of a second, in the world: calm at any frame rate, and a view that only swings round is no turn.
    fn flow(&mut self, v: Vec3, yaw: f32, dt: f32) -> Flow {
        const RATE: f32 = 10.0; let world = ry(yaw) * v; self.slow = damp3(self.slow, world, RATE, dt); let a = ry(-yaw) * (world - self.slow) * RATE;
        Flow { ahead: -v.z, down: -v.y, side: v.x, turn: a.x, surge: -a.z, sink: -a.y }
    }

    pub fn air(&self) -> GliderAir { let on = self.open.min(1.0); GliderAir { open: self.open, bank: (self.wing.x / 0.72).clamp(-1.0, 1.0) * on, brake: self.brake.x.clamp(0.0, 1.0) * on } }
    /// The bar comes out of the pack and over his shoulders to the hands (`hands`: the middle between them), never far from them. `chest`: as drawn.
    pub fn take_out(&mut self, hands: Vec3, chest: (Vec3, Quat), t: f32) {
        if t >= CATCH { return } let w = smoothstep(0.0, 0.8 * CATCH, t); let over = chest.1 * vec3(0.0, 0.0, 0.18) * (4.0 * w * (1.0 - w)); let way = (chest.0 + chest.1 * PACK).lerp(self.glider.0, w) + over;
        let far = lerp(0.70, 0.24, smoothstep(0.0, 0.06, t)) * (1.0 - smoothstep(0.6 * CATCH, CATCH, t)); self.glider = (hands + (way - hands).clamp_length_max(far), nlerp(chest.1, self.glider.1, w));
    }
    /// He has landed or let go: the wing folds and goes back into the pack, first behind him, then down. It stays there as long as he alights: the cloth is drawn a little longer than the frame.
    pub fn put_away(&mut self, chest: (Vec3, Quat), dt: f32) {
        self.alight = (self.alight - dt).max(0.0); if self.open <= 0.0 { if self.alight > 0.0 { self.glider = (chest.0 + chest.1 * PACK, chest.1) } return } let left = self.open.min(1.0) * opening::FOLD; let share = (dt / left).min(1.0); self.open = ((left - dt) / opening::FOLD).max(0.0);
        let (from, to) = (self.glider.0, chest.0 + chest.1 * PACK); let back = 1.0 - (1.0 - share).powf(2.4); self.glider = (vec3(lerp(from.x, to.x, share), lerp(from.y, to.y, share), lerp(from.z, to.z, back)), nlerp(self.glider.1, chest.1, share));
    }

    pub fn fall(&mut self, rig: &mut Rig, v: Vec3, yaw: f32, time: f32, dt: f32) {
        let f = self.flow(v, yaw, dt);
        // --- which attitude: the velocity a moment ahead, so that the body leads the fall instead of following it
        let ahead = f.ahead + 0.09 * f.surge; let down = f.down + 0.12 * f.sink.max(0.0);
        let dive = self.dive.update(smoothstep(32.0, 46.0, down), 2.2, 0.85, dt).clamp(-0.05, 1.05);
        let track = self.track.update(smoothstep(4.0, 21.0, ahead), 2.3, 0.80, dt).clamp(-0.08, 1.08);
        let brake = smoothstep(-1.0, -6.0, ahead).max(smoothstep(25.0, 22.0, f.down) * smoothstep(9.0, 5.0, ahead) * smoothstep(10.0, 16.0, f.down));
        let wide = self.wide.update(brake, 2.3, 0.80, dt).clamp(-0.05, 1.08);
        let a = OPEN.mix(&WIDE, wide).mix(&TRACK, track).mix(&DIVE, dive);
        // --- sideways: he turns his length into the way he goes, and drops the shoulder on that side; hardest while the way still bends
        let calm = 1.0 - 0.55 * dive; let heading = self.heading.update((f.side.atan2(f.ahead.max(9.0)) * 0.85).clamp(-0.8, 0.8) * calm, 1.9, 0.80, dt);
        let roll = self.roll.update((f.side * 0.026 + (f.turn / 30.0).atan() * 0.62).clamp(-0.95, 0.95), 2.4, 0.75, dt);
        // --- the air is never still: slow wandering of the whole body, quick trembling of the limbs, both less when he is stretched
        let loose = 1.0 - 0.7 * track.max(dive).clamp(0.0, 1.0); let wander = 0.045 * lerp(0.5, 1.0, loose); let shake = 0.030 * lerp(0.45, 1.0, loose) * smoothstep(12.0, 40.0, f.down.hypot(f.ahead));
        let q = ry(-heading) * rx(-a.lean + wander * gust(time, 0.55, 0.0)) * ry(roll + 1.4 * wander * gust(time, 0.40, 2.1)); let chest = q * rx(a.arch) * ry(roll * 0.22) * rz(-heading * 0.22);
        rig.hp = HIPS + vec3(0.02 * gust(time, 0.45, 1.0), 0.025 * gust(time, 0.60, 3.0), 0.0) * loose;
        rig.set_torso(q * rx(-a.arch * 0.35), chest, chest * rx(a.chin) * ry(-roll * 0.30) * rz(-heading * 0.35)); let to = rig.torso(); let b = binds();
        for s in 0..2 {
            let k = sgn(s); let phase = s as f32 * 2.3; let steer = k * roll * (1.0 - 0.6 * track.max(dive).clamp(0.0, 1.0));
            // the arm on the inside reaches down into the turn, the other is carried up
            let up = a.arm_low + steer * 0.42 + shake * gust(time, 3.1, phase); let low = a.fore_low + steer * 0.55 + 1.8 * shake * gust(time, 3.7, phase + 1.0);
            let (p, pole) = reach_out(&b.arm[s], to.sh[s], chest, limb_dir(k, a.arm_out - steer * 0.16, up), limb_dir(k, a.fore_out - steer * 0.30, low), vec3(k * 0.7, -0.3, 0.5));
            let along = limb_dir(k, a.fore_out + 0.06, low - 0.10); let palm = vec3(0.0, 0.0, -1.0).lerp(vec3(-k, 0.0, -0.25), a.palm);
            rig.hand[s] = HandT { p, q: hand_rot(s, chest * along, chest * palm), pole, curl: lerp(0.10, 0.28, track.clamp(0.0, 1.0)) }; rig.shrug[s] = vec2(0.10 * loose, 0.0);
            // the legs are the tail: they swing out against the turn, one knee gives more than the other
            let hip = rig.hp + rig.hq * (bp([J::ThighL, J::ThighR][s]) - HIPS); let knee = (a.knee + (0.10 * k + steer * 0.35) * loose + 1.6 * shake * gust(time, 2.7, phase + 4.0)).max(0.02); let back = a.leg_back + shake * gust(time, 2.3, phase + 2.0) - steer * 0.16; let out = a.leg_out + k * heading * 0.16;
            let (p, pole) = reach_out(&b.leg[s], hip, q, limb_dir(k, out, -back), limb_dir(k, out * 0.8, -(back + knee)), vec3(k * 0.25, 0.0, -1.0));
            rig.foot[s] = FootT { p, q: q * rz(k * out * 0.8) * rx(-(back + knee) - a.point), pole, toe: -0.10 };
        }
    }

    /// `t` seconds since the glider opened; `near` the air under his feet if there is less than a metre of it.
    pub fn glide(&mut self, rig: &mut Rig, i: &AnimInput, v: Vec3, t: f32, near: Option<f32>, time: f32, dt: f32) {
        use opening::*; let f = self.flow(v, i.yaw, dt); let settled = smoothstep(0.55, 1.05, t);
        // --- signals: nose down for speed, brake, and the last flare: he sinks slowly though he is not fast. After a nose down the wing carries him as gently, but at over 18.6 m/s (3C, 24 December); just opened he still rises
        let ahead = f.ahead + 0.16 * f.surge * settled;
        let fast = self.fast.update(smoothstep(15.5, 23.0, ahead) * settled, 2.2, 0.85, dt).clamp(-0.05, 1.05); let slow = smoothstep(7.0, 3.5, ahead) * settled; let flare = smoothstep(5.2, 3.9, f.down) * smoothstep(19.4, 18.0, f.ahead) * smoothstep(1.2, 1.6, t);
        let brake = self.brake.update(slow.max(flare), 2.2, 0.70, dt).clamp(-0.12, 1.15); let touch = near.map_or(0.0, |h| 1.0 - (h / 0.9).clamp(0.0, 1.0)); self.reach = damp(self.reach, touch.max(0.35 * flare), 14.0, dt); let reach = self.reach;
        // --- the wing answers first, the trunk hangs from it like a weight, the legs come last
        // in a turn he drifts against the pull, along the old course: full bank, and the drift must not take it away. A side held down drifts with the pull: 20 degrees and no more
        let along = f.side * f.turn.signum(); let most = lerp(0.72, 0.342, smoothstep(-1.0, 3.0, along)); let held = f.side * 0.041 * (1.0 - smoothstep(4.0, 14.0, f.turn.abs())); let bank = ((f.turn / 24.0).atan() * 0.80 + held).clamp(-most, most) * smoothstep(0.15, 0.6, t); let wing = self.wing.update(bank, 1.7, 0.70, dt); let swing = self.swing.update(bank * 0.92, 1.30, 0.55, dt); let legs = self.legs.update(self.swing.x, 1.15, 0.45, dt);
        let nose = self.nose.update(-0.05 - 0.26 * fast + 0.30 * brake + (f.surge * -0.005).clamp(-0.12, 0.12) * settled, 2.2, 0.75, dt);
        let drag = curve(&[(0.0, 0.0), (8.0, 0.12), (16.0, 0.32), (24.0, 0.85)], ahead) * lerp(0.3, 1.0, settled) - 0.34 * brake.max(0.0); let trail = self.trail.update(drag, 1.30, 0.50, dt); let breath = gust(time, 0.30, 0.0);
        // --- opening
        let (lie, kick, stretch, snatch) = if t < LENGTH { (curve(SWING, t), curve(KICK, t), curve(STRETCH, t), curve(SNATCH, t)) } else { (0.0, 0.0, 0.0, 0.0) };
        let (lie, kick, stretch, snatch) = if self.frame && (0.54..LENGTH).contains(&t) { (lie + curve(SWING_2, t), kick + curve(KICK_2, t), stretch + curve(STRETCH_2, t), snatch + curve(SNATCH_2, t)) } else { (lie, kick, stretch, snatch) };
        let trail = trail + lie + 0.02 * breath; let hang = HANG + stretch - 0.05 * brake.max(0.0) - 0.05 * reach; let sway = rz(-swing) * rx(-trail) * ry(-swing * 0.35); let arm = sway * vec3(0.0, -hang, 0.10);
        // the bar is where his hands were as he lay in the air, then over his head; in fast flight a little ahead, so that his weight stays under the camera
        let quiet = BAR + vec3(0.0, snatch + 0.012 * breath, -0.55 * (trail - lie).max(0.0).sin()); let bar = (HIPS - arm).lerp(quiet, smoothstep(0.03, 0.25, t));
        let gq = rz(-wing) * rx(nose + 0.015 * breath - 0.45 * lie.max(0.0)); self.alight = 1.0; self.glider = (bar, gq); self.open = if t < 0.46 { curve(UNFOLD, t) } else { 1.0 };
        // --- the body on it
        rig.hp = bar + arm; let hips = sway * rx(-0.05 - 0.10 * brake); let chest = sway * rx(0.13 + 0.10 * fast) * ry(-swing * 0.15); let look = ry(-(wing * 0.55).clamp(-0.5, 0.5)) * rx((i.aim_pitch * 0.6).clamp(-0.8, 0.5)) * rz(-swing * 0.35);
        rig.set_torso(hips, chest, look); let bn = binds();
        // arms do not stretch: where a wrist would be out of reach, the weight comes up to the bar by what is missing
        for s in 0..2 { let q = grip_turn(s, gq); let far = bar + gq * GLIDER_HANDS[s] - q * palm_of(s) - rig.torso().sh[s]; let missing = far.length() - ARM; if missing > 0.0 { rig.hp += far.normalize_or_zero() * missing } }
        for s in 0..2 {
            let k = sgn(s); let left = if s == L { 1.0 } else { 0.0 }; let grip = bar + gq * GLIDER_HANDS[s]; let q = grip_turn(s, gq);
            rig.hand[s] = HandT { p: grip - q * palm_of(s), q, pole: sway * vec3(k * 0.9, -0.35, -0.25), curl: 1.0 }; rig.shrug[s] = vec2(0.32, 0.03);
            // legs: one hangs a little lower than the other; stretched behind him in fast flight, ahead of him against the wind, and reaching for the ground at the end
            let idle = 0.05 * gust(time, 0.33, 1.3 * k); let quiet = (lerp(0.02, 0.20, left) + idle, lerp(0.62, 0.34, left) + idle, 0.60);
            let mix = |a: (f32, f32, f32), b: (f32, f32, f32), w: f32| (lerp(a.0, b.0, w), lerp(a.1, b.1, w), lerp(a.2, b.2, w)); let (thigh, knee, point) = mix(mix(mix(quiet, (-0.10, 0.10 + 0.08 * left, 1.0), fast), (0.80 + 0.12 * left, 0.62, 0.05), brake), (0.42 + 0.26 * left, 0.30, -0.12), reach);
            let (thigh, knee) = (thigh + kick, (knee + 0.35 * kick.abs() * (kick > 0.0) as u8 as f32).max(0.03)); let lag = rz(-(legs - swing) * 1.1); let out = lerp(0.10, 0.03, fast) + 0.05 * brake;
            let hip = rig.hp + rig.hq * (bp([J::ThighL, J::ThighR][s]) - HIPS); let lq = sway * lag;
            let (p, pole) = reach_out(&bn.leg[s], hip, lq, limb_dir(k, out, thigh), limb_dir(k, out * 0.6, thigh - knee), vec3(k * 0.18, 0.0, -1.0));
            rig.foot[s] = FootT { p, q: lq * ry(-k * 0.10) * rx(thigh - knee - point), pole, toe: 0.0 };
        }
    }
}
/// How a hand lies round the bar.
fn grip_turn(s: usize, bar: Quat) -> Quat { let k = sgn(s); hand_rot(s, bar * vec3(-k * 0.05, 0.75, -0.62), bar * vec3(-k * 0.05, -0.62, -0.75)) }
/// From the wrist to the middle of a closed hand, in hand space.
pub fn palm_of(s: usize) -> Vec3 { let b = binds(); b.h0[s] * 0.075 + b.p0[s] * 0.018 }

/// How long the hands need from wherever they were to the bar.
const CATCH: f32 = 0.15;
/// The joints of both arms (upper arm, forearm, hand) against their parents, as drawn last: what [`hold_on`] starts from.
pub fn arms(out: &[Quat]) -> [[Quat; 3]; 2] { [J::ClavL, J::ClavR].map(|c| [1, 2, 3].map(|n| out[c as usize + n])) }
/// While the body still swings from its last pose into the hang, the hands already go for the bar and have it after `CATCH`: the arms are solved again on the body as it is drawn.
/// Every joint turns from where it was (`last`) by the share of the way that is due in this frame, so it never changes its mind about which way round. `rot` and `at` are the joints
/// in model space, `out` the rotations against the parent that the next frame starts from, `t` the time since the glider opened. Returns the middle between the two palms.
pub fn hold_on(rig: &Rig, t: f32, dt: f32, last: [[Quat; 3]; 2], rot: &mut [Quat], at: &mut [Vec3], out: &mut [Quat]) -> Vec3 {
    let b = binds(); let mut palms = Vec3::ZERO; let parent = |j: usize| skeleton::JOINTS[j].1 as usize; let (done, due) = (smoothstep(0.0, CATCH, t - dt), smoothstep(0.0, CATCH, t)); let share = if done > 0.999 { 1.0 } else { ((due - done) / (1.0 - done)).clamp(0.0, 1.0) };
    for (s, clav) in [J::ClavL as usize, J::ClavR as usize].into_iter().enumerate() {
        // everything that hangs on the hand comes along: fingers, thumb and the trigger finger, which has its joints elsewhere
        let on_hand: [usize; 5] = if s == L { [clav + 4, clav + 5, clav + 6, 0, 0] } else { [clav + 4, clav + 5, clav + 6, J::IndexR as usize, J::Index2R as usize] }; let curls = on_hand.map(|j| if j == 0 { Quat::IDENTITY } else { (rot[parent(j)].conjugate() * rot[j]).normalize() });
        let hand = &rig.hand[s]; let (u, l, _, _) = b.arm[s].solve(at[clav + 1], hand.p, hand.pole); let held = [u, share_twist(l, hand.q, b.arm[s].axis, 0.5), hand.q]; let mut above = rot[clav];
        for (n, want) in held.into_iter().enumerate() {
            let j = clav + 1 + n; let q = nlerp(last[s][n], (above.conjugate() * want).normalize(), share); above = want;
            out[j] = q; rot[j] = (rot[parent(j)] * q).normalize(); at[j] = at[parent(j)] + rot[parent(j)] * (bp_of(j) - bp_of(parent(j)));
        }
        for (j, q) in on_hand.into_iter().zip(curls) { if j > 0 { rot[j] = (rot[parent(j)] * q).normalize(); at[j] = at[parent(j)] + rot[parent(j)] * (bp_of(j) - bp_of(parent(j))) } }
        palms += (at[clav + 3] + rot[clav + 3] * palm_of(s)) * 0.5;
    }
    palms
}
fn bp_of(j: usize) -> Vec3 { skeleton::JOINTS[j].2 }
