//! Where a player carries head and chest, so that the shapes shots can hit follow the body everybody sees. Measured on the drawn body;
//! the test `every_pose_is_hit_where_it_is_seen` of the animator holds the two together to 10 cm, crouched to 3. The step and the lean of a pickaxe blow come on top (strike_step.rs).
use glam::Vec3;
use crate::game::ActionKind;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Way { #[default] Foot, /// metres of water above his feet (`SwimState::depth`) and `SwimState::effort`, which both the body and the shapes lie down with
    Swim(f32, f32), Dive, Glide, /// under a cargo line: the way he goes (world axes) and m/s, from `BodyPose::Ride`
    Ride(Vec3, f32), /// in a vehicle: `SeatPose::hip`, height of the soles, `enter`, `side`. Seats tilt, so ask in the seat's own space (`fwd` = -Z, `vel` = 0) and turn the answer by `SeatPose::rot`
    Seat(Vec3, f32, f32, f32) }

#[derive(Clone, Copy, Debug)]
pub struct Posture { pub way: Way, /// 0..1
    pub crouch: f32, /// world axes, like `fwd`
    pub vel: Vec3, /// level unit vector: where he faces
    pub fwd: Vec3, /// positive looks up
    pub pitch: f32, /// 0..1 a gun held up to the eye: `ads`, or 1 for as long as it stays up after a shot (1.8 s)
    pub aim: f32, /// the gun is a pistol: held in front of him instead of at the right shoulder
    pub pistol: bool, pub action: ActionKind, /// 0..1 through the action
    pub t: f32, /// what he uses while the action is `Consume`; each has its own bow
    pub heal: Heal }

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Heal { /// pressed into the chest plate, and whatever else is used up
    #[default] Cell, Bandage, Medkit }
impl Heal { pub fn of(k: Option<crate::game::ItemKind>) -> Heal { match k { Some(crate::game::ItemKind::Bandage) => Heal::Bandage, Some(crate::game::ItemKind::Medkit) => Heal::Medkit, _ => Heal::Cell } } }

fn at(k: &[(f32, f32)], x: f32) -> f32 { let mut a = k[0]; for &b in k { if x < b.0 { return a.1 + (b.1 - a.1) * ((x - a.0) / (b.0 - a.0).max(1e-6)).clamp(0.0, 1.0) } a = b } a.1 }

/// How far the hips still are from the seat while he climbs in (`SeatPose::enter` 0..1), in the seat's own space: the arc of the drawn body (`anim_seat.rs`).
pub fn climb(hip: Vec3, floor: f32, enter: f32, side: f32) -> Vec3 {
    if !(hip.is_finite() && floor.is_finite() && enter.is_finite()) || enter >= 0.999 { return Vec3::ZERO } let side = if side.is_finite() { side.clamp(-1.0, 1.0) } else { 0.0 }; let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
    let out = if side.abs() < 0.3 { Vec3::new(0.0, 0.0, 0.85) } else { Vec3::new(side * 0.85, 0.0, 0.10) }; let a = s(s((enter - 0.08) / 0.84)); (Vec3::new(0.0, floor + 0.62 - hip.y, 0.0) + out) * (1.0 - a) + Vec3::Y * 0.17 * (a * std::f32::consts::PI).sin()
}

/// Climbing in he ducks towards the seat: (level direction in the seat's space, angle).
fn duck(enter: f32, side: f32) -> (Vec3, f32) { if !enter.is_finite() || enter >= 0.999 { return (Vec3::ZERO, 0.0) } let side = if side.is_finite() { side.clamp(-1.0, 1.0) } else { 0.0 }; let s = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; let a = s(s((enter - 0.08) / 0.84));
    (if side.abs() < 0.3 { -Vec3::Z } else { -Vec3::new(side * 0.85, 0.0, 0.10).normalize_or(Vec3::X) }, 0.42 * (a * std::f32::consts::PI).sin() + 0.10 * (1.0 - a)) }

/// (centre of the head, upper end of the upper body), both from the point between his feet.
pub fn carried(p: Posture) -> (Vec3, Vec3) {
    let v = if p.vel.is_finite() { p.vel } else { Vec3::ZERO }; let v = if p.action == ActionKind::Swing && p.way == Way::Foot { v.clamp_length_max(6.4) } else { v }; let fast = Vec3::new(v.x, 0.0, v.z).length(); let c = p.crouch.clamp(0.0, 1.0); let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let right = p.fwd.cross(Vec3::Y); let m = p.aim.clamp(0.0, 1.0);
    if let Way::Ride(dir, speed) = p.way { let low = if p.pitch.is_finite() { (-p.pitch).clamp(0.0, 1.0) } else { 0.0 }; let ok = dir.is_finite() && speed.is_finite(); let f = if ok { (speed / 13.0).clamp(0.0, 1.0) } else { 0.0 }; let back = if ok { -Vec3::new(dir.x, 0.0, dir.z).clamp_length_max(1.0) } else { Vec3::ZERO };
        return (Vec3::Y * 1.53 + right * (0.19 + 0.01 * m) - p.fwd * (0.04 + 0.06 * m - 0.12 * m * low) + back * (0.01 + 0.10 * f), Vec3::Y * 1.07 + right * (0.13 - 0.04 * m) - p.fwd * (0.06 + 0.08 * m) + back * (0.03 + 0.17 * f)) }
    if let Way::Seat(hip, floor, enter, side) = p.way { let at = hip + climb(hip, floor, enter, side); let (d, u) = duck(enter, side); let (s, c) = u.sin_cos(); return (at + Vec3::Y * 0.70 * c + d * 0.62 * s + p.fwd * 0.05, at + Vec3::Y * 0.40 * c + d * 0.40 * s) }
    // height and forward of the head, the same of the chest; the head's way to the right
    let mut side = 0.0;
    let mut q = match p.way {
        Way::Dive => { let k = -v.y; [at(&[(28.0, 1.24), (35.0, 1.07), (40.0, 0.64), (45.0, 0.39)], k), at(&[(28.0, 0.65), (35.0, 0.70), (40.0, 0.62), (45.0, 0.40)], k), at(&[(30.0, 1.00), (40.0, 0.80), (55.0, 0.73)], k), at(&[(30.0, 0.28), (40.0, 0.22), (55.0, 0.12)], k)] }
        Way::Ride(..) | Way::Seat(..) => [1.5, 0.0, 1.1, 0.0], // done above
        Way::Glide => [1.75, -0.13, 1.34, -0.15],
        Way::Swim(d, e) => { let e = if e.is_finite() { e.clamp(0.0, 1.0) } else { 0.0 }; let s = (e * 2.1).min(1.0); let s = s * s * (3.0 - 2.0 * s); let d = if d.is_finite() { d.clamp(0.0, 1.7) } else { 1.1 }; let k = ((e - 0.55) / 0.4).clamp(0.0, 1.0); [d + l(0.16, 0.17, s) - 0.07 * k, l(0.04, 0.37, s) + 0.04 * k, d + l(-0.15, 0.02, s), l(0.0, 0.10, s)] }
        Way::Foot => { let f = v.dot(p.fwd).max(0.0); let s = fast; [l(at(&[(0.0, 1.68), (2.8, 1.64), (5.6, 1.60), (7.8, 1.52)], s), 1.33, c), l(at(&[(0.0, 0.03), (2.8, 0.04), (5.6, 0.13), (7.8, 0.30)], f), 0.05, c), l(at(&[(0.0, 1.36), (5.6, 1.30), (7.8, 1.25)], s), 0.96, c), l(at(&[(0.0, 0.0), (5.6, 0.04), (7.8, 0.13)], f), 0.0, c)] }
    };
    if p.way == Way::Foot {
        // the cheek comes down to a gun; looking up leans him back, looking down leans him over, more so behind a gun; creeping sideways leans him that way
        let a = if p.pitch.is_finite() { p.pitch.clamp(-1.4, 1.4) } else { 0.0 }; let (up, low) = (a.max(0.0), (-a).max(0.0)); let r = (v.dot(p.fwd.cross(Vec3::Y)) / 3.0).clamp(-1.0, 1.0);
        q[1] += m * l(0.05, 0.08, c) - a * l(0.215, 0.265, m); side = m * if p.pistol { 0.065 } else { l(0.08, l(0.125, 0.10, (v.dot(p.fwd).abs() / 3.0).min(1.0)), c) } + r * l(0.04, 0.055, c); q[3] -= a * 0.035;
        q[0] -= m * 0.03 + low * low * l(0.075, 0.03, m) + low * m * 0.11 + up * up * l(0.045, 0.05, m) - up * m * 0.035;
        // (head forward, how much of it is also down, chest forward and chest down as a share of the head's)
        let (f, down, cf, cd) = match p.action {
            ActionKind::Fire => (-0.025 * c, 0.0, 0.0, 0.0), ActionKind::Throw => (at(&[(0.0, 0.0), (0.08, -0.11), (0.17, 0.02), (0.25, 0.18), (0.42, 0.23), (0.50, 0.20), (0.67, 0.10), (0.83, 0.03), (0.92, 0.0)], p.t), 0.36, 0.60, 0.70),
            ActionKind::Open => (at(&[(0.0, 0.0), (0.07, 0.02), (0.14, 0.07), (0.27, 0.18), (0.34, 0.21), (0.68, 0.21), (0.75, 0.19), (0.88, 0.07), (1.0, 0.0)], p.t), 1.55 + 0.12 * c, 0.33, 0.85),
            ActionKind::Consume if p.heal == Heal::Bandage => (at(&[(0.0, 0.0), (0.04, 0.075), (0.08, 0.11), (0.91, 0.105), (1.0, 0.0)], p.t), 0.55, 0.14, 0.10),
            ActionKind::Consume if p.heal == Heal::Medkit => (at(&[(0.0, 0.0), (0.04, 0.17), (0.16, 0.175), (0.20, 0.108), (0.31, 0.098), (0.36, 0.162), (0.48, 0.165), (0.53, 0.10), (0.64, 0.10), (0.69, 0.17), (0.80, 0.17), (0.85, 0.105), (0.90, 0.165), (0.96, 0.165), (1.0, 0.0)], p.t), 1.0, 0.16, 0.10),
            ActionKind::Consume => (at(&[(0.0, 0.0), (0.08, 0.03), (0.31, 0.04), (0.42, 0.11), (0.80, 0.11), (0.86, -0.07), (1.0, 0.0)], p.t), 0.75, 0.40, 0.85), _ => (0.0, 0.0, 0.0, 0.0) };
        if p.action == ActionKind::Consume && p.heal == Heal::Medkit { side += at(&[(0.36, 0.01), (0.52, 0.045), (0.65, 0.065), (0.84, 0.09), (0.90, 0.07), (0.97, 0.07), (1.0, 0.0)], p.t) * l(1.0, 0.35, c) }
        // throwing and striking go across the body: first to the right, then far to the left
        side += match p.action {
            ActionKind::Throw => at(&[(0.0, 0.0), (0.08, 0.04), (0.15, 0.04), (0.22, -0.03), (0.31, -0.08), (0.42, -0.10), (0.50, -0.09), (0.67, -0.03), (0.83, 0.0)], p.t),
            ActionKind::Swing => at(&[(0.0, 0.0), (0.08, 0.05), (0.17, 0.05), (0.24, 0.0), (0.31, -0.05), (0.38, -0.08), (0.55, -0.085), (0.66, -0.06), (0.79, -0.01), (0.90, 0.0)], p.t), _ => 0.0 };
        if p.action == ActionKind::Throw { let w = (fast / 3.0).min(1.0); q[1] -= f.max(0.0) * 0.4 * w; q[3] -= f.max(0.0) * 0.25 * w }
        // what `StrikeStep::lean` leaves out: he leans back to swing
        if p.action == ActionKind::Swing { q[1] += at(&[(0.0, 0.0), (0.10, -0.09), (0.14, -0.13), (0.17, -0.12), (0.24, -0.05), (0.31, 0.0), (0.55, 0.0), (0.66, 0.03), (0.92, 0.0)], p.t);
            let w = at(&[(0.10, 0.0), (0.20, 0.45), (0.25, 0.80), (0.31, 1.0), (0.45, 0.95), (0.55, 0.75), (0.67, 0.38), (0.80, 0.08), (0.92, 0.0)], p.t); side += r * 0.03 * w }
        if p.action == ActionKind::Open { side += r * 0.15 * f }
        q[0] -= f.max(0.0) * down; q[1] += f; q[2] -= f.max(0.0) * down * cd; q[3] += f * cf;
    }
    (Vec3::Y * q[0] + p.fwd * q[1] + p.fwd.cross(Vec3::Y) * side, Vec3::Y * q[2] + p.fwd * q[3])
}

/// The drawn body eases from one state into the next, so the shapes do too: from the time since the change, never from a remembered pose. The simulation keeps one per player and ticks it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change { /// way, velocity, action and its 0..1, as of the last tick
    pub now: (Way, Vec3, ActionKind, f32), /// the same just before the last change
    pub was: (Way, Vec3, ActionKind, f32), /// seconds since then
    pub since: f32, /// the velocity his lean follows: a body needs a moment to lean into a run and to come upright
    pub slow: Vec3 }
impl Default for Change { fn default() -> Change { let n = (Way::Foot, Vec3::ZERO, ActionKind::None, 0.0); Change { now: n, was: n, since: 9.0, slow: Vec3::ZERO } } }
impl Change {
    /// Once a tick, with the values of this tick.
    pub fn tick(mut self, way: Way, vel: Vec3, action: ActionKind, t: f32, dt: f32) -> Change {
        // an action that runs to its end comes back by itself; one that is cut short does not
        let cut = matches!(self.now.2, ActionKind::Throw | ActionKind::Swing | ActionKind::Open | ActionKind::Consume) && (action != self.now.2 || t + 1e-4 < self.now.3) && self.now.3 < 0.9;
        if cut || std::mem::discriminant(&way) != std::mem::discriminant(&self.now.0) { self.was = self.now; self.since = 0.0 } self.since = (self.since + dt).min(9.0); self.now = (way, vel, action, t);
        let v = if vel.is_finite() { vel } else { Vec3::ZERO }; let blow = action == ActionKind::Swing; let hop = matches!(self.was.0, Way::Ride(..)) && self.since < 0.6; let v = if hop && way == Way::Foot { v.clamp_length_max(5.6) } else if blow && way == Way::Foot { v.clamp_length_max(6.4) } else { v }; // a blow takes him out of the lean of the sprint
        let k = if blow { 16.0 } else { 9.0 }; if way == Way::Foot { self.slow += (v - self.slow) * (1.0 - (-k * dt.max(0.0)).exp()) } else { self.slow = v } self
    }
    /// Like [`carried`], but on the way from the last state to this one.
    pub fn carried(&self, p: Posture) -> (Vec3, Vec3) {
        let p = if p.way == Way::Foot { Posture { vel: self.slow, ..p } } else { p }; let n = carried(p); if self.since > 1.0 { return n }
        // half-lives of the picture (`Animator::update`, `soften`)
        let half = match (self.was.0, p.way) { (Way::Foot, Way::Foot) => 0.05, (_, Way::Ride(..)) => 0.055, (Way::Ride(..), _) => 0.05, (_, Way::Seat(..)) => 0.07, (Way::Seat(..), _) => 0.10, (_, Way::Swim(..)) => 0.11, (Way::Swim(..), _) => 0.13, (_, Way::Foot) => 0.08, _ => 0.13 };
        let x = self.since * 1.386 / half; let w = 1.0 / (1.0 + x * x * (0.27 + x * (0.05 + 0.01 * x))); let o = carried(Posture { way: self.was.0, vel: self.was.1, action: self.was.2, t: self.was.3, ..p }); 
        // he swings round his hips, he does not slide through them: out of a dive the head goes forward and up in an arc
        let hip = Vec3::Y * 0.98; let arc = |a: Vec3, b: Vec3| { let (a, b) = (a - hip, b - hip); let far = a.length() + (b.length() - a.length()) * w; let (mut lo, mut hi, mut k) = (a.normalize_or_zero(), b.normalize_or_zero(), w);
            for _ in 0..7 { let m = (lo + hi).normalize_or(p.fwd); if k < 0.5 { hi = m; k *= 2.0 } else { lo = m; k = k * 2.0 - 1.0 } } hip + lo * far * (1.0 - 0.8 * w * (1.0 - w)) };
        // the opening glider pulls the chest up and back before he hangs still
        let pull = if self.was.0 == Way::Dive && p.way == Way::Glide { at(&[(0.15, 0.0), (0.30, 0.6), (0.45, 1.0), (0.65, 1.0), (0.80, 0.6), (1.0, 0.0)], self.since) } else { 0.0 };
        if self.was.0 == Way::Dive || p.way == Way::Dive { (arc(n.0, o.0), arc(n.1, o.1) + (Vec3::Y * 0.05 - p.fwd * 0.17) * pull) } else { (n.0 + (o.0 - n.0) * w, n.1 + (o.1 - n.1) * w) }
    }
}
