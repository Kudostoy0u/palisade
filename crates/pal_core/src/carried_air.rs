//! Head and chest of somebody in free fall or under a glider, for `carried.rs`. The numbers are those of the drawn body (`anim_sky.rs` in pal_character);
//! its test `in_the_air_he_is_hit_where_he_is_seen` holds the two together. A body in the air is a weight: it follows its velocity through springs, so the shapes keep the same springs.
use super::at;
use glam::Vec3;

fn ramp(a: f32, b: f32, x: f32) -> f32 { let x = ((x - a) / (b - a)).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }
fn mix(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
fn sane(v: Vec3) -> Vec3 { if v.is_finite() { v.clamp_length_max(120.0) } else { Vec3::ZERO } }

/// A damped spring in world axes: where it is and how fast it goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Follow { x: Vec3, v: Vec3 }
impl Follow {
    /// `hz` own frequency, `z` damping (1 = no overshoot). Exact at rest and stable for any step up to a tenth of a second.
    fn to(&mut self, goal: Vec3, hz: f32, z: f32, dt: f32) { let w = hz * std::f32::consts::TAU; let d = 1.0 + 2.0 * z * w * dt + w * w * dt * dt; self.v = (self.v + (goal - self.x) * (w * w * dt)) / d; self.x += self.v * dt }
}

/// What the air has made of his velocity so far; part of `Change`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Air { /// the velocity a tenth of a second ago: the difference is how hard he turns or brakes
    past: Vec3, /// the velocity his attitude answers to
    tip: Follow, /// the one his length turns into
    heading: Follow, /// how hard the turn pulls at him, m/s²: he rolls into it, or swings out from under the bar
    pull: Follow, /// the same for his legs, which come after the trunk
    tail: Follow, /// 0..1 how much of a dive his turning still feels: stretched head down he turns less, and comes out of that last
    still: f32 }
struct Hang { /// radians his length points behind the bar in flight, and on top of that while it opens
    trail: f32, brake: f32, lie: f32, /// metres the bar is snatched up, and he is pulled up to it
    snatch: f32, short: f32, /// radians out of the turn, + = to the left
    swing: f32, legs: f32, t: f32 }
impl Air {
    /// Just let go or just grabbed the bar.
    pub fn start(vel: Vec3) -> Air { let x = sane(vel); let f = Follow { x, v: Vec3::ZERO }; Air { past: x, tip: f, heading: f, pull: Follow::default(), tail: Follow::default(), still: ramp(32.0, 46.0, -x.y) } }
    pub fn tick(mut self, glide: bool, vel: Vec3, dt: f32) -> Air {
        let v = sane(vel); let dt = if dt.is_finite() { dt.clamp(0.0, 0.1) } else { 0.0 }; self.past = v + (self.past - v) * (-10.0 * dt).exp(); let gain = (v - self.past) * 10.0; let level = Vec3::new(gain.x, 0.0, gain.z);
        // the wing banks no further than it banks, however hard the pull: 40 degrees in a turn, 20 where he drifts with the pull (`Sky::glide`). Going nose down the pull is ahead, not to the side
        if glide { let most = mix(32.0, 11.3, ramp(-1.0, 3.0, self.past.dot(level.normalize_or_zero())) * (1.0 - ramp(1.5, 5.0, gain.y.abs()))); self.tip.to(v + level * 0.16, 1.3, 0.55, dt); self.pull.to(level.clamp_length_max(most), 1.30, 0.55, dt); self.tail.to(self.pull.x, 1.15, 0.45, dt) } else { self.tip.to(v + level * 0.09 + Vec3::Y * gain.y.min(0.0) * 0.12, 2.35, 0.88, dt); self.pull.to(level, 2.4, 0.75, dt) }
        self.heading.to(v, 2.3, 0.85, dt); self.still += (ramp(32.0, 46.0, -self.tip.x.y) - self.still) * (1.0 - (-9.0 * dt).exp()); self
    }

    /// How far the trunk is tipped forward in free fall (a quarter turn = flat, more = head low), and how far his length is turned to the right.
    fn attitude(&self, fwd: Vec3) -> (f32, f32) {
        let (ahead, down) = (self.tip.x.dot(fwd), -self.tip.x.y); let dive = ramp(32.0, 46.0, down);
        let brake = ramp(-1.0, -6.0, ahead).max(ramp(25.0, 22.0, down) * ramp(9.0, 5.0, ahead) * ramp(10.0, 16.0, down)); (mix(mix(mix(1.42, 1.02, brake), 1.77, ramp(4.0, 21.0, ahead)), 2.70, dive),
            (self.heading.x.dot(fwd.cross(Vec3::Y)).atan2(self.heading.x.dot(fwd).max(9.0)) * 0.85).clamp(-0.8, 0.8) * (1.0 - 0.55 * self.still))
    }
    /// Which shoulder is down in free fall, radians, + = the right one; less to be seen when he is stretched out.
    fn roll(&self, fwd: Vec3) -> f32 {
        let right = fwd.cross(Vec3::Y); let ahead = self.tip.x.dot(fwd); let long = ramp(4.0, 21.0, ahead).max(ramp(32.0, 46.0, -self.tip.x.y));
        (self.heading.x.dot(right) * 0.026 + (self.pull.x.dot(right) / 30.0).atan() * 0.62).clamp(-0.95, 0.95) * (1.0 - 0.5 * long)
    }
    /// (centre of the head, chest) in free fall, from the point between his feet.
    pub fn fall(&self, fwd: Vec3) -> (Vec3, Vec3) {
        let (tip, turn) = self.attitude(fwd); let right = fwd.cross(Vec3::Y); let to = |a: f32| fwd * a.cos() + right * a.sin(); let roll = self.roll(fwd);
        (Vec3::Y * (at(&[(1.02, 1.51), (1.28, 1.38), (1.42, 1.29), (1.69, 1.07), (1.92, 0.88), (2.20, 0.68), (2.39, 0.53), (2.63, 0.39), (2.70, 0.36)], tip) - 0.09 * turn * turn - 0.2 * (1.0 - (1.2 * roll).cos())) + to(turn * 1.26 + roll * 0.25) * at(&[(1.02, 0.46), (1.28, 0.58), (1.42, 0.62), (1.69, 0.69), (1.92, 0.68), (2.20, 0.65), (2.39, 0.56), (2.63, 0.42), (2.70, 0.37)], tip),
            Vec3::Y * at(&[(1.02, 1.13), (1.42, 1.03), (1.69, 0.95), (1.92, 0.89), (2.20, 0.82), (2.70, 0.73)], tip) + to(turn * 1.08) * at(&[(1.02, 0.23), (1.42, 0.27), (1.69, 0.28), (1.92, 0.26), (2.20, 0.23), (2.39, 0.19), (2.70, 0.12)], tip))
    }

    /// Middle between his ankles in free fall.
    pub fn trailing(&self, fwd: Vec3) -> Vec3 {
        let (tip, turn) = self.attitude(fwd); let right = fwd.cross(Vec3::Y); let back = -(fwd * turn.cos() + right * turn.sin());
        right * (0.35 * self.roll(fwd).sin()) + Vec3::Y * at(&[(1.02, 0.64), (1.28, 1.05), (1.42, 1.26), (1.92, 1.32), (2.07, 1.44), (2.39, 1.65), (2.63, 1.78), (2.70, 1.79)], tip) + back * at(&[(1.02, 0.66), (1.28, 0.78), (1.42, 0.72), (1.69, 0.80), (1.92, 0.81), (2.07, 0.75), (2.39, 0.57), (2.63, 0.38), (2.70, 0.34)], tip)
    }

    /// How he hangs, `t` seconds after the glider opened.
    fn weight(&self, fwd: Vec3, t: f32) -> Hang {
        let right = fwd.cross(Vec3::Y); let t = if t.is_finite() { t.max(0.0) } else { 9.0 }; let calm = ramp(0.55, 1.05, t); let (ahead, down) = (self.tip.x.dot(fwd), -self.tip.x.y);
        let flare = ramp(5.2, 3.9, down) * ramp(19.4, 18.0, self.past.dot(fwd)) * ramp(1.2, 1.6, t); let brake = (calm * ramp(7.0, 3.5, ahead)).max(flare); let trail = at(&[(0.0, 0.0), (8.0, 0.12), (16.0, 0.32), (24.0, 0.85)], ahead) * mix(0.3, 1.0, calm) - 0.34 * brake;
        // opening: he still lies in the air, swings through under the wing and back; the bar is snatched up, the arms pull him after it (`anim_sky::opening`)
        let open = |k: &[(f32, f32)]| if t < 1.15 { at(k, t) } else { 0.0 }; let lie = open(&[(0.0, 1.20), (0.08, 1.12), (0.17, 0.66), (0.26, 0.18), (0.35, -0.27), (0.44, -0.55), (0.52, -0.46), (0.68, 0.0), (0.78, 0.14), (0.95, 0.07), (1.15, 0.0)]);
        let snatch = open(&[(0.0, 0.0), (0.10, -0.03), (0.17, 0.05), (0.25, 0.15), (0.36, 0.07), (0.48, -0.03), (0.75, 0.0)]); let short = open(&[(0.24, 0.0), (0.42, 0.09), (0.60, 0.0)]);
        let most = |pull: Vec3| mix(0.69, 0.325, ramp(-1.0, 3.0, self.heading.x.dot(right) * pull.dot(right).signum())); let out = |pull: Vec3| ((pull.dot(right) / 24.0).atan() * 0.74 + self.heading.x.dot(right) * 0.026 * (1.0 - ramp(4.0, 14.0, pull.dot(right).abs()))).clamp(-most(pull), most(pull)) * ramp(0.15, 0.6, t); Hang { trail, brake, lie, snatch, short, swing: out(self.pull.x), legs: out(self.tail.x), t }
    }
    /// Middle between his ankles under the glider: behind him in fast flight, ahead against the wind.
    pub fn dangling(&self, fwd: Vec3, t: f32) -> Vec3 {
        let h = self.weight(fwd, t); let a = h.trail + 0.34 * h.brake + h.lie; let up = 0.26 * h.brake.powi(3) + at(&[(-0.50, 0.35), (0.0, 0.17), (0.12, 0.18), (0.32, 0.29), (0.45, 0.40), (0.58, 0.61), (0.85, 0.95), (1.20, 1.26)], a);
        let low = (2.08 - up - 1.05).max(0.0); Vec3::Y * (2.08 - 1.05 * h.swing.cos() - low * h.legs.cos()) - fwd.cross(Vec3::Y) * (1.05 * h.swing.sin() + low * h.legs.sin()) + fwd * (1.07 * h.brake + at(&[(-0.50, 0.75), (-0.25, 0.70), (0.0, -0.02), (0.12, -0.22), (0.32, -0.49), (0.45, -0.65), (0.58, -0.87), (0.85, -1.08), (1.20, -0.75)], a))
    }

    /// The same under the glider, `t` seconds after it opened. He hangs from the bar at the length of his arms: 0.82 m to the chest, whatever he does.
    pub fn hang(&self, fwd: Vec3, t: f32) -> (Vec3, Vec3) {
        let right = fwd.cross(Vec3::Y); let Hang { trail, lie, snatch, short, swing, t, .. } = self.weight(fwd, t);
        // turned back by `trail` and out of the turn by `swing`: he hangs in line with what pulls at him
        let a = trail + lie; let (sa, ca) = a.sin_cos(); let (ss, cs) = swing.sin_cos(); let turned = |up: f32, back: f32| { let (y, z) = (up * ca + back * sa, back * ca - up * sa); Vec3::Y * (y * cs) + right * (y * ss) - fwd * z };
        let bar = Vec3::Y * (2.08 + snatch) + fwd * (0.14 + 0.55 * trail.max(0.0).sin()); let grabbed = ramp(0.03, 0.25, t); let lying = Vec3::Y * 0.98 + turned(0.30, 0.0);
        let chest = lying + (bar + turned(short - 0.82, 0.10) - lying) * grabbed; let (sh, ch) = (sa * 0.27 - 0.03, 0.20 + 0.25 * ca); (chest + Vec3::Y * (ch * cs) + right * (ch * ss * 0.6) + fwd * sh, chest)
    }
}
