//! Where a player carries head and chest, so that the shapes shots can hit follow the body everybody sees. Measured on the drawn body;
//! the test `every_pose_is_hit_where_it_is_seen` of the animator holds the two together to 10 cm, crouched to 3. The step and the lean of a pickaxe blow come on top (strike_step.rs).
use glam::Vec3;
use crate::game::ActionKind;
#[path = "carried_air.rs"] mod air;
pub use air::Air;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Way { #[default] Foot, /// metres of water above his feet (`SwimState::depth`) and `SwimState::effort`, which both the body and the shapes lie down with
    Swim(f32, f32), Dive, Glide, /// under a cargo line: the way he goes (world axes) and m/s, from `BodyPose::Ride`
    Ride(Vec3, f32), /// in a vehicle: `SeatPose::hip`, height of the soles, `enter`, `side`. Seats tilt, so ask in the seat's own space (`fwd` = -Z, `vel` = 0) and turn the answer by `SeatPose::rot`
    Seat(Vec3, f32, f32, f32), /// the sprint slide (`MoveState::slide` > 0): on the hips, one leg ahead the way he goes
    Slide }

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

/// What a blow or a throw adds to [`sneaking`]: head to the right, up and ahead, chest up and ahead (m), at `t` = 0..1 of the action; `go` = 0..1 he moves, `back` = 0..1 he backs away.
fn sneaking_blow(swing: bool, t: f32, go: f32, back: f32) -> [f32; 5] {
    let busy = at(&[(0.0, 0.0), (0.1, 1.0), (0.9, 1.0), (1.0, 0.4)], t);
    let (up, ahead) = (0.02 * go * busy, -0.025 * back * busy);
    if swing {
        [
            0.0, // blows come from the right and from the left in turn
            at(&[(0.00, 0.006), (0.03, 0.009), (0.10, 0.018), (0.13, 0.038), (0.17, 0.034), (0.20, 0.021), (0.23, 0.014), (0.27, 0.009), (0.30, 0.010), (0.37, 0.013), (0.43, 0.011), (0.50, 0.008), (0.57, 0.010), (0.63, 0.008), (0.70, 0.007), (0.77, 0.008), (0.83, 0.004), (0.90, 0.005), (1.00, 0.006)], t),
            at(&[(0.00, -0.021), (0.03, 0.006), (0.10, 0.050), (0.13, 0.051), (0.17, 0.041), (0.20, 0.014), (0.23, -0.035), (0.27, -0.073), (0.30, -0.109), (0.37, -0.121), (0.43, -0.115), (0.50, -0.098), (0.57, -0.086), (0.63, -0.081), (0.70, -0.067), (0.77, -0.048), (0.83, -0.031), (0.90, -0.021), (1.00, -0.021)], t),
            at(&[(0.00, 0.0), (0.03, 0.0), (0.10, 0.003), (0.13, 0.009), (0.17, 0.0), (0.20, -0.012), (0.23, -0.024), (0.27, -0.032), (0.30, -0.034), (0.37, -0.035), (0.43, -0.034), (0.50, -0.031), (0.57, -0.025), (0.63, -0.021), (0.70, -0.014), (0.77, -0.006), (0.83, -0.003), (0.90, 0.0), (1.00, -0.001)], t),
            at(&[(0.00, -0.009), (0.03, -0.012), (0.10, -0.029), (0.13, -0.047), (0.17, -0.050), (0.20, -0.046), (0.23, -0.054), (0.27, -0.059), (0.30, -0.059), (0.37, -0.062), (0.43, -0.060), (0.50, -0.054), (0.57, -0.044), (0.63, -0.030), (0.70, -0.020), (0.77, -0.012), (0.83, -0.006), (0.90, -0.007), (1.00, -0.009)], t),
        ]
    } else {
        [
            at(&[(0.0, 0.0), (0.03, -0.017), (0.10, -0.045), (0.17, -0.010), (0.23, 0.030), (0.30, 0.050), (0.43, 0.057), (0.57, 0.040), (0.70, 0.013), (0.83, -0.005), (1.0, 0.0)], t),
            up + at(&[(0.0, 0.0), (0.03, 0.004), (0.10, 0.012), (0.17, -0.018), (0.23, -0.007), (0.50, 0.0), (0.77, 0.012), (0.90, 0.003), (1.0, 0.0)], t),
            ahead + at(&[(0.0, 0.0), (0.10, -0.018), (0.17, -0.020), (0.23, 0.0), (0.43, 0.004), (0.63, -0.018), (0.77, -0.010), (0.90, 0.0)], t),
            0.007 * busy,
            0.010 * at(&[(0.10, 0.0), (0.23, 1.0), (0.50, 1.0), (0.70, 0.0)], t),
        ]
    }
}

/// Head height, head ahead of his feet, chest height, chest ahead (m) of a man who crouches: bent over by about 50 degrees, half of it behind a raised weapon and in a blow.
/// `v` = his velocity along his view and in all (m/s), `up` = 0..1 how far he has come up for the weapon or the blow, `eye` = 0..1 the weapon is at the eye, `a` = pitch (+ up).
/// Every number is a mean measured on the drawn body (pal_character, `crouched_he_is_hit_where_he_is_seen` prints them); the terms add up within 2 cm.
fn sneaking(v: (f32, f32), up: f32, eye: f32, a: f32) -> [f32; 4] {
    let go = (v.1 / 1.5).min(1.0);
    let ahead = (v.0 / 3.0).clamp(-1.0, 1.0);
    let (high, low) = (a.max(0.0), (-a).max(0.0));
    let part = |free: f32, aimed: f32| free + (aimed - free) * eye;
    [
        1.15 + 0.09 * go - 0.02 * ahead.max(0.0) + 0.015 * eye * (-ahead).max(0.0) + 0.145 * up + part(0.067, 0.045) * high - part(0.11, 0.145) * low,
        0.34 + 0.065 * go + 0.04 * ahead - 0.15 * up - part(0.19, 0.275) * high + part(0.133, 0.19) * low,
        0.85 + 0.095 * go + 0.05 * up,
        0.06 + 0.055 * go + 0.04 * ahead - 0.075 * up - 0.03 * high + 0.02 * low * eye,
    ]
}

/// The way his legs point in a slide (level, no further from where he looks than the spine turns) and the right of it.
fn slide_way(p: &Posture) -> (Vec3, Vec3) {
    let right = p.fwd.cross(Vec3::Y); let v = if p.vel.is_finite() { p.vel } else { Vec3::ZERO }; let (f, r) = (v.dot(p.fwd), v.dot(right)); let a = if f * f + r * r > 0.25 { r.atan2(f).clamp(-1.25, 1.25) } else { 0.0 };
    let d = p.fwd * a.cos() + right * a.sin(); (d, d.cross(Vec3::Y))
}
/// Hips and front ankle in a slide, from the point under him: the capsule of the leg that goes ahead.
pub fn slide_leg(p: &Posture) -> (Vec3, Vec3) { let (d, right) = slide_way(p); (Vec3::Y * 0.20 + d * 0.08, Vec3::Y * 0.14 + d * 0.92 + right * 0.12) }

/// How far the head goes ahead in a sprint, on top of what it does in a run. He throws himself where he runs, not where he looks: with W and D held that
/// is half to the side. Nobody sprints backwards or straight sideways; whoever is pushed that way so fast does not lean into it.
fn sprint_lean(p: &Posture, v: Vec3) -> Vec3 {
    let level = Vec3::new(v.x, 0.0, v.z);
    let dir = level.normalize_or_zero();
    let ahead = (dir.dot(p.fwd) * 2.0).clamp(0.0, 1.0);
    dir * at(&[(5.6, 0.0), (7.8, 0.25)], level.length()) * ahead
}

/// (centre of the head, upper end of the upper body), both from the point between his feet.
pub fn carried(p: Posture) -> (Vec3, Vec3) {
    let v = if p.vel.is_finite() { p.vel } else { Vec3::ZERO }; let v = if p.action == ActionKind::Swing && p.way == Way::Foot { v.clamp_length_max(6.4) } else { v }; let fast = Vec3::new(v.x, 0.0, v.z).length(); let c = p.crouch.clamp(0.0, 1.0); let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let right = p.fwd.cross(Vec3::Y); let m = p.aim.clamp(0.0, 1.0);
    if let Way::Ride(dir, speed) = p.way { let low = if p.pitch.is_finite() { (-p.pitch).clamp(0.0, 1.0) } else { 0.0 }; let ok = dir.is_finite() && speed.is_finite(); let f = if ok { (speed / 13.0).clamp(0.0, 1.0) } else { 0.0 }; let back = if ok { -Vec3::new(dir.x, 0.0, dir.z).clamp_length_max(1.0) } else { Vec3::ZERO };
        return (Vec3::Y * 1.53 + right * (0.19 + 0.01 * m) - p.fwd * (0.04 + 0.06 * m - 0.12 * m * low) + back * (0.01 + 0.10 * f), Vec3::Y * 1.07 + right * (0.13 - 0.04 * m) - p.fwd * (0.06 + 0.08 * m) + back * (0.03 + 0.17 * f)) }
    if let Way::Seat(hip, floor, enter, side) = p.way { let at = hip + climb(hip, floor, enter, side); let (d, u) = duck(enter, side); let (s, c) = u.sin_cos(); return (at + Vec3::Y * 0.70 * c + d * 0.62 * s + p.fwd * 0.05, at + Vec3::Y * 0.40 * c + d * 0.40 * s) }
    if p.way == Way::Dive { return Air::start(v).fall(p.fwd) } if p.way == Way::Glide { return Air::start(v).hang(p.fwd, 9.0) }
    if p.way == Way::Slide { // measured on `anim_slide.rs`: a free hand lets him lie back; a gun at the eye sits him up, and so does running out of speed
        let (d, side) = slide_way(&p); let busy = if p.action == ActionKind::None { m } else { 1.0 }; let a = if p.pitch.is_finite() { p.pitch.clamp(-1.4, 1.4) } else { 0.0 }; let slow = { let x = ((7.2 - fast) / 3.2).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) };
        let free = (Vec3::Y * (0.69 + 0.13 * slow - 0.06 * a) - d * (0.376 - 0.206 * slow) - side * 0.10, Vec3::Y * (0.345 + 0.06 * slow) - d * (0.133 - 0.083 * slow) - side * 0.04);
        let gun = (Vec3::Y * (0.865 - 0.03 * a) + p.fwd * 0.06 + right * 0.06 + d * (0.07 * slow - 0.045), Vec3::Y * 0.44 + d * 0.015 - side * 0.02);
        return (free.0 + (gun.0 - free.0) * busy - p.fwd * (a * l(0.23, 0.28, busy)), free.1 + (gun.1 - free.1) * busy - p.fwd * (a * 0.035)) }
    // height and forward of the head, the same of the chest; the head's way to the right
    let mut side = 0.0;
    let mut q = match p.way {
        Way::Dive | Way::Glide => [1.5, 0.0, 1.1, 0.0], // done above
        Way::Ride(..) | Way::Seat(..) | Way::Slide => [1.5, 0.0, 1.1, 0.0], // done above
        Way::Swim(d, e) => { let e = if e.is_finite() { e.clamp(0.0, 1.0) } else { 0.0 }; let s = (e * 2.1).min(1.0); let s = s * s * (3.0 - 2.0 * s); let d = if d.is_finite() { d.clamp(0.0, 1.7) } else { 1.1 }; let k = ((e - 0.55) / 0.4).clamp(0.0, 1.0); [d + l(0.16, 0.17, s) - 0.07 * k, l(0.04, 0.37, s) + 0.04 * k, d + l(-0.15, 0.02, s), l(0.0, 0.10, s)] }
        Way::Foot => { let s = fast; let f = s.min(5.6); [at(&[(0.0, 1.68), (2.8, 1.64), (5.6, 1.60), (7.8, 1.44)], s), at(&[(0.0, 0.03), (2.8, 0.04), (5.6, 0.13)], f), at(&[(0.0, 1.36), (5.6, 1.30), (7.8, 1.21)], s), at(&[(0.0, 0.0), (5.6, 0.04)], f)] }
    };
    if p.way == Way::Foot {
        // the cheek comes down to a gun; looking up leans him back, looking down leans him over, more so behind a gun; creeping sideways leans him that way
        let a = if p.pitch.is_finite() { p.pitch.clamp(-1.4, 1.4) } else { 0.0 }; let (up, low) = (a.max(0.0), (-a).max(0.0)); let r = (v.dot(p.fwd.cross(Vec3::Y)) / 3.0).clamp(-1.0, 1.0);
        // running straight ahead he leans over more than sideways and back; in the sprint `sprint_lean` has it already
        let on = { let x = ((v.dot(p.fwd) / fast.max(0.1) - 0.5) / 0.5).clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) * ((fast - 3.0) / 2.6).clamp(0.0, 1.0) * ((7.8 - fast) / 2.2).clamp(0.0, 1.0) * (1.0 - 0.45 * m) }; q[0] -= 0.01 * on; q[1] += 0.035 * on;
        q[1] += m * 0.05 - a * l(0.215, 0.265, m); side = m * if p.pistol { l(0.065, 0.04, c) } else { l(0.08, 0.05, c) } + r * l(0.04 + 0.04 * (1.0 - m) * ((fast - 3.0) / 2.6).clamp(0.0, 1.0), 0.01 + 0.01 * m, c); q[3] -= a * 0.035;
        q[0] -= m * 0.03 + low * low * l(0.075, 0.03, m) + low * m * 0.11 + up * up * l(0.045, 0.05, m) - up * m * 0.035;
        // a blow or a throw brings him half upright, `Upper::pose` does the same with his back
        let s3 = |x: f32| { let x = x.clamp(0.0, 1.0); x * x * (3.0 - 2.0 * x) }; let blow = if p.action == ActionKind::Throw { 1.14 * s3(p.t / 0.22) * (1.0 - s3((p.t - 0.60) / 0.40)) } else { 0.0 };
        let low = sneaking((v.dot(p.fwd), fast), m + blow * (1.0 - m), m, a); for (q, low) in q.iter_mut().zip(low) { *q = l(*q, low, c) }
        if matches!(p.action, ActionKind::Swing | ActionKind::Throw) { let e = sneaking_blow(p.action == ActionKind::Swing, p.t, (fast / 1.5).min(1.0), (-v.dot(p.fwd) / 3.0).clamp(0.0, 1.0)); side += e[0] * c; for (q, e) in q.iter_mut().zip(&e[1..]) { *q += e * c } }
        // (head forward, how much of it is also down, chest forward and chest down as a share of the head's)
        let (f, down, cf, cd) = match p.action {
            ActionKind::Fire => (-0.025 * c, 0.0, 0.0, 0.0), ActionKind::Throw => (at(&[(0.0, 0.0), (0.08, -0.11), (0.17, 0.02), (0.25, 0.18), (0.42, 0.23), (0.50, 0.20), (0.67, 0.10), (0.83, 0.03), (0.92, 0.0)], p.t) * l(1.0, 0.5, c), l(0.36, 0.90, c), 0.60, 0.70),
            ActionKind::Open => (at(&[(0.0, 0.0), (0.07, 0.02), (0.14, 0.07), (0.27, 0.18), (0.34, 0.21), (0.68, 0.21), (0.75, 0.19), (0.88, 0.07), (1.0, 0.0)], p.t) * l(1.0, 0.55, c), l(1.55, 3.2, c), l(0.33, 0.13, c), 0.85),
            ActionKind::Consume if p.heal == Heal::Bandage => (at(&[(0.0, 0.0), (0.04, 0.075), (0.08, 0.11), (0.91, 0.105), (1.0, 0.0)], p.t), 0.55, 0.14, 0.10),
            ActionKind::Consume if p.heal == Heal::Medkit => (at(&[(0.0, 0.0), (0.04, 0.17), (0.16, 0.175), (0.20, 0.108), (0.31, 0.098), (0.36, 0.162), (0.48, 0.165), (0.53, 0.10), (0.64, 0.10), (0.69, 0.17), (0.80, 0.17), (0.85, 0.105), (0.90, 0.165), (0.96, 0.165), (1.0, 0.0)], p.t), 1.0, 0.16, 0.10),
            ActionKind::Consume => (at(&[(0.0, 0.0), (0.08, 0.03), (0.31, 0.04), (0.42, 0.11), (0.80, 0.11), (0.86, -0.07), (1.0, 0.0)], p.t), l(0.75, 1.25, c), l(0.40, 0.15, c), l(0.85, 0.62, c)), _ => (0.0, 0.0, 0.0, 0.0) };
        if p.action == ActionKind::Consume && p.heal == Heal::Medkit { side += at(&[(0.36, 0.01), (0.52, 0.045), (0.65, 0.065), (0.84, 0.09), (0.90, 0.07), (0.97, 0.07), (1.0, 0.0)], p.t) * l(1.0, 0.35, c) }
        // throwing goes across the body: first to the right, then far to the left. A pickaxe blow does not: it comes from either side, under a head that stays on the target
        side += match p.action {
            ActionKind::Throw => at(&[(0.0, 0.0), (0.08, 0.04), (0.15, 0.04), (0.22, -0.03), (0.31, -0.08), (0.42, -0.10), (0.50, -0.09), (0.67, -0.03), (0.83, 0.0)], p.t),
            _ => 0.0 };
        if p.action == ActionKind::Throw { let w = (fast / 3.0).min(1.0); q[1] -= f.max(0.0) * 0.4 * w; q[3] -= f.max(0.0) * 0.25 * w }
        // what `StrikeStep::lean` leaves out: he leans back to swing
        if p.action == ActionKind::Swing { q[1] += at(&[(0.0, 0.0), (0.10, -0.09), (0.14, -0.13), (0.17, -0.12), (0.24, -0.05), (0.31, 0.0), (0.55, 0.0), (0.66, 0.03), (0.92, 0.0)], p.t);
            let w = at(&[(0.10, 0.0), (0.20, 0.45), (0.25, 0.80), (0.31, 1.0), (0.45, 0.95), (0.55, 0.75), (0.67, 0.38), (0.80, 0.08), (0.92, 0.0)], p.t); side += r * 0.03 * w }
        if p.action == ActionKind::Open { side += r * 0.15 * f }
        q[0] -= f.max(0.0) * down; q[1] += f; q[2] -= f.max(0.0) * down * cd; q[3] += f * cf;
    }
    let rush = if p.way == Way::Foot { sprint_lean(&p, v) * (1.0 - c) } else { Vec3::ZERO };
    (Vec3::Y * q[0] + p.fwd * q[1] + p.fwd.cross(Vec3::Y) * side + rush, Vec3::Y * q[2] + p.fwd * q[3] + rush * 0.52)
}

/// The drawn body eases from one state into the next, so the shapes do too: from the time since the change, never from a remembered pose. The simulation keeps one per player and ticks it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Change { /// way, velocity, action and its 0..1, as of the last tick
    pub now: (Way, Vec3, ActionKind, f32), /// the same just before the last change
    pub was: (Way, Vec3, ActionKind, f32), /// seconds since then
    pub since: f32, /// the velocity his lean follows: a body needs a moment to lean into a run and to come upright
    pub slow: Vec3, /// in free fall and under a glider: what the body has made of its velocity
    pub air: Air, /// how far he is down and how fast he goes, on the spring of the picture; `None` until [`Change::crouched`] is called, then `Posture::crouch` counts
    pub low: Option<(f32, f32)> }
impl Default for Change { fn default() -> Change { let n = (Way::Foot, Vec3::ZERO, ActionKind::None, 0.0); Change { now: n, was: n, since: 9.0, slow: Vec3::ZERO, air: Air::default(), low: None } } }
impl Change {
    /// Once a tick, with the values of this tick.
    pub fn tick(mut self, way: Way, vel: Vec3, action: ActionKind, t: f32, dt: f32) -> Change {
        // an action that runs to its end comes back by itself; one that is cut short does not
        let cut = matches!(self.now.2, ActionKind::Throw | ActionKind::Swing | ActionKind::Open | ActionKind::Consume) && (action != self.now.2 || t + 1e-4 < self.now.3) && self.now.3 < 0.9;
        let flies = matches!(way, Way::Dive | Way::Glide); if flies { let glide = way == Way::Glide; self.air = if way == self.now.0 { self.air.tick(glide, vel, dt) } else { Air::start(vel) } }
        if cut || std::mem::discriminant(&way) != std::mem::discriminant(&self.now.0) { self.was = self.now; self.since = 0.0 } self.since = (self.since + dt).min(9.0); self.now = (way, vel, action, t);
        let v = if vel.is_finite() { vel } else { Vec3::ZERO }; let blow = action == ActionKind::Swing; let hop = matches!(self.was.0, Way::Ride(..)) && self.since < 0.6; let v = if hop && way == Way::Foot { v.clamp_length_max(5.6) } else if blow && way == Way::Foot { v.clamp_length_max(6.4) } else { v }; // a blow takes him out of the lean of the sprint
        let k = if blow { 16.0 } else if v.length_squared() < self.slow.length_squared() && self.slow.length_squared() > 4.8 * 4.8 { 4.5 } else { 9.0 }; if way == Way::Foot { self.slow += (v - self.slow) * (1.0 - (-k * dt.max(0.0)).exp()) } else { self.slow = if matches!(way, Way::Ride(..)) { v.clamp_length_max(5.6) } else { v } } self
    }
    /// Once a tick beside [`Change::tick`]: he wants to be down or not. The same spring as in `Animator::update`, so head and chest are hit where they are seen on the way down and up.
    pub fn crouched(mut self, down: bool, dt: f32) -> Change {
        let want = down as u8 as f32; let (x, v) = self.low.unwrap_or((want, 0.0)); let mut s = crate::math::Spring { x, v }; s.update(want, 4.2, 0.85, dt.max(0.0)); self.low = Some((s.x, s.v)); self
    }
    /// Seconds since the glider opened.
    fn opened(&self) -> f32 { if self.was.0 == Way::Glide { 9.0 } else { self.since } }
    fn flown(&self, p: &Posture) -> Option<(Vec3, Vec3)> { match p.way { Way::Dive => Some(self.air.fall(p.fwd)), Way::Glide => Some(self.air.hang(p.fwd, self.opened())), _ => None } }
    /// Middle between his ankles in free fall and under the glider, where the legs are not below him. `None` on any other way.
    pub fn ankles(&self, p: &Posture) -> Option<Vec3> { match p.way { Way::Dive => Some(self.air.trailing(p.fwd)), Way::Glide => Some(self.air.dangling(p.fwd, self.opened())), _ => None } }
    /// Like [`carried`], but on the way from the last state to this one.
    pub fn carried(&self, p: Posture) -> (Vec3, Vec3) {
        let p = if p.way == Way::Foot { Posture { vel: self.slow, crouch: self.low.map_or(p.crouch, |s| s.0), ..p } } else { p }; let n = self.flown(&p).unwrap_or_else(|| carried(p)); if self.since > 1.0 { return n }
        // half-lives of the picture (`Animator::update`, `soften`)
        let half = match (self.was.0, p.way) { (Way::Foot, Way::Foot) => 0.05, (_, Way::Slide) => 0.085, (Way::Slide, _) => 0.070 + 0.035 * p.crouch.clamp(0.0, 1.0), (_, Way::Ride(..)) => 0.055, (Way::Ride(..), _) => 0.05, (_, Way::Seat(..)) => 0.07, (Way::Seat(..), _) => 0.10, (_, Way::Swim(..)) => 0.11, (Way::Swim(..), _) => 0.13, (_, Way::Foot) => 0.08, (Way::Dive, Way::Glide) => 0.07, _ => 0.13 };
        let x = self.since * 1.386 / half; let w = 1.0 / (1.0 + x * x * (0.27 + x * (0.05 + 0.01 * x))); let o = carried(Posture { way: self.was.0, vel: self.was.1, action: self.was.2, t: self.was.3, ..p }); 
        let flies = |w: Way| matches!(w, Way::Dive | Way::Glide); let tuck = if flies(self.was.0) && flies(p.way) { 0.25 } else { 0.8 }; // he tucks in to land, hardly between two flights
        // he swings round his hips, he does not slide through them: out of a dive the head goes forward and up in an arc
        let hip = Vec3::Y * 0.98; let arc = |a: Vec3, b: Vec3| { let (a, b) = (a - hip, b - hip); let far = a.length() + (b.length() - a.length()) * w; let (mut lo, mut hi, mut k) = (a.normalize_or_zero(), b.normalize_or_zero(), w);
            for _ in 0..7 { let m = (lo + hi).normalize_or(p.fwd); if k < 0.5 { hi = m; k *= 2.0 } else { lo = m; k = k * 2.0 - 1.0 } } hip + lo * far * (1.0 - tuck * w * (1.0 - w)) };
        if self.was.0 == Way::Dive || p.way == Way::Dive { (arc(n.0, o.0), arc(n.1, o.1)) } else { (n.0 + (o.0 - n.0) * w, n.1 + (o.1 - n.1) * w) }
    }
}
