//! Fishing: both hands on the rod, laid over the standing or walking body. The feet stay where the gait puts them; trunk, hips and arms follow one set of numbers per stage
//! (`aim`), and springs carry him from stage to stage, so every stage may be cut short at any moment.
use super::anim_math::*;
use pal_core::{math::*, sandbox::{BodyPose, FishStage}, *};

/// Where the front palm lies on the rod, and where it holds the butt while he casts (metres ahead of the right fist, along the rod).
const FRONT: f32 = 0.30; const BUTT: f32 = -0.22;
/// Seconds to take the rod up and to let the pose go.
const IN: f32 = 0.22; const OUT: f32 = 0.24;
const N: usize = 12;
/// How far he bends his back while he crouches (radians): over the rod, and with the rod or the catch held up.
const BENT: f32 = 0.92; const RAISED: f32 = 0.98;

/// One pose in numbers. Hand and catch are measured from the middle between the shoulders, x right, y up, z back.
#[derive(Clone, Copy, Debug)]
struct Aim { /// right fist
    hand: Vec3, /// rod above level, and to the left (radians; past a quarter turn it points behind him)
    up: f32, left: f32, /// left palm: 1 front grip, 0 butt
    front: f32, /// chest turned to the left, and leant ahead
    twist: f32, lean: f32, /// hips back and down, metres
    back: f32, drop: f32, /// left hand holds out the catch
    show: f32, /// bent forwards, radians: only in a crouch
    bow: f32 }
impl Aim {
    fn list(&self) -> [f32; N] { [self.hand.x, self.hand.y, self.hand.z, self.up, self.left, self.front, self.twist, self.lean, self.back, self.drop, self.show, self.bow] }
    fn of(v: [f32; N]) -> Aim { Aim { hand: vec3(v[0], v[1], v[2]), up: v[3], left: v[4], front: v[5], twist: v[6], lean: v[7], back: v[8], drop: v[9], show: v[10], bow: v[11] } }
}

#[derive(Clone, Copy, Debug)]
pub struct Cast { stage: FishStage, t: f32, k: f32, lure: Vec3 }
/// What the rod asks for, checked.
pub fn cast(p: Option<BodyPose>) -> Option<Cast> { match p { Some(BodyPose::Fish { stage, t, k, lure }) if t.is_finite() && k.is_finite() && lure.is_finite() => Some(Cast { stage, t: t.clamp(0.0, 600.0), k: saturate(k), lure }), _ => None } }

/// The pose a stage goes for, and how fast he gets there (Hz).
fn aim(c: &Cast, time: f32) -> (Aim, f32) {
    let calm = Aim { hand: vec3(0.23, -0.35, -0.15), up: 0.60, left: 0.34, front: 1.0, twist: -0.14, lean: 0.02, back: 0.0, drop: 0.015, show: 0.0, bow: 0.0 }; let breath = (time * 1.6).sin();
    let side = if vec2(c.lure.x, c.lure.z).length() > 1.0 { (-c.lure.x).atan2(-c.lure.z).clamp(-0.45, 0.45) } else { 0.0 };
    match c.stage {
        // both fists go up beside the right ear, the rod lies back over the shoulder
        FishStage::Charge => { let k = ease(c.k); (Aim { hand: vec3(0.22, 0.0, -0.30).lerp(vec3(0.25, 0.13, -0.08), k), up: lerp(1.25, 2.15, k), left: 0.0, front: 0.0, twist: lerp(-0.10, -0.34, k), lean: lerp(0.0, -0.07, k), back: 0.03 * k, drop: 0.03, show: 0.0, bow: 0.0 }, 3.0) }
        // thrown from the shoulder, stopped short, then the left hand goes ahead to the front grip
        FishStage::Fly => if c.t < 0.26 { (Aim { hand: vec3(0.10, -0.08, -0.43), up: 0.28, left: 0.05, front: 0.0, twist: 0.14, lean: 0.08, back: -0.02, drop: 0.035, show: 0.0, bow: 0.0 }, 4.6) } else { (Aim { up: 0.66, ..calm }, 2.0) },
        FishStage::Wait => (Aim { up: calm.up + 0.018 * breath, left: calm.left + side * 0.5 + 0.02 * (time * 0.7).sin(), hand: calm.hand + Vec3::Y * 0.004 * breath, ..calm }, 1.7),
        // the tip is pulled down, twice, and he goes with it
        FishStage::Bite => { let tug = (c.t * 15.0).sin().max(0.0) * (-c.t * 1.6).exp(); (Aim { up: 0.44 - 0.16 * tug, left: calm.left + side * 0.6, hand: calm.hand + vec3(0.0, 0.0, 0.03), lean: 0.035, drop: 0.028, ..calm }, 5.0) }
        // leant against the fish on bent knees, the rod pumped up and let down
        FishStage::Reel => { let pump = (c.t * 4.4).sin(); (Aim { hand: vec3(0.21, -0.32 + 0.025 * pump, -0.14), up: 0.98 + 0.17 * pump - 0.12 * c.k, left: 0.28 + side * 0.7, front: 1.0, twist: -0.12 + side * 0.4, lean: -0.015 - 0.02 * c.k - 0.01 * pump, back: 0.030 + 0.012 * c.k, drop: 0.035 + 0.012 * c.k, show: 0.0, bow: 0.0 }, 3.0) }
        FishStage::Land => (Aim { hand: vec3(0.17, -0.22, -0.20), up: 1.42, left: 0.10, front: 1.0, twist: -0.10, lean: -0.03, back: 0.015, drop: 0.015, show: 0.0, bow: 0.0 }, 3.4),
        FishStage::Show => (Aim { hand: vec3(0.30, -0.50, -0.10), up: 1.08, left: -0.32, front: 1.0, twist: -0.12, lean: 0.02, back: 0.0, drop: 0.0, show: 1.0, bow: 0.0 }, 2.6) }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Angler { now: [Spring; N], /// 0..1, how much of the body is his
    w: f32 }
impl Angler {
    /// Over a finished `rig` on the ground; `c` = `None` lets the pose go. Does nothing while no rod is out.
    pub fn pose(&mut self, rig: &mut Rig, c: Option<Cast>, i: &AnimInput, time: f32, dt: f32) {
        // the pose belongs to the rod: with anything else in the hands it is gone at once, the blend of the hold change covers it
        let c = c.filter(|_| i.mode == MoveMode::Ground); if i.hold != Hold::Pickaxe || i.action == ActionKind::Swing { self.w = 0.0; return }
        if let Some(c) = &c { let (mut to, hz) = aim(c, time); if i.crouch { to.bow = if matches!(c.stage, FishStage::Charge | FishStage::Show) { RAISED } else { BENT } } for (s, x) in self.now.iter_mut().zip(to.list()) { if self.w <= 0.0 { *s = Spring { x, v: 0.0 } } else { s.update(x, hz, 0.80, dt); } } }
        self.w = if c.is_some() { (self.w + dt / IN).min(1.0) } else { (self.w - dt / OUT).max(0.0) }; if self.w <= 0.0 { return }
        let (w, a) = (ease(self.w), Aim::of(self.now.map(|s| s.x)));
        // --- trunk: from the ankles, so the hips go with it
        // an angler stands still: the idle shift from leg to leg goes
        // bent over, the weight is on the front knee already: he leans back against the fish less, and the hips come along
        let up = 1.0 - saturate(a.bow); let (lean, back) = (a.lean * up, a.back * up - 0.05 * a.bow);
        rig.hp += vec3(((rig.foot[L].p.x + rig.foot[R].p.x) * 0.5 - rig.hp.x) * 0.75, -a.drop, back) * w; let cq = ry(a.twist) * tilt(vec2(0.0, -lean - a.bow)); let (hq, sq) = (nlerp(rig.hq, ry(a.twist * 0.45) * tilt(vec2(0.0, -lean * 0.4 - a.bow * 0.55)), w), nlerp(rig.cq, cq, w)); let look = (rig.hdq * nlerp(Quat::IDENTITY, ry(0.38) * rx(0.10), saturate(a.show) * w)).normalize(); rig.set_torso(hq, sq, look);
        // --- the rod, then the hands on it
        let to = rig.torso(); let mid = (to.sh[L] + to.sh[R]) * 0.5; let b = binds(); let rod = ry(a.left) * rx(a.up); let over = smoothstep(1.35, 1.95, a.up);
        let own = hand_rot(R, vec3(-0.10, -0.62, -0.78), vec3(-1.0, 0.0, 0.05)); let p = mid + a.hand; let right = HandT { p, q: rod * own, pole: vec3(0.45, -0.75, 0.55).lerp(vec3(0.45, -0.45, -0.75), over), curl: 0.92 }; let wt = b.h0[R] * 0.078 + b.p0[R] * 0.022; let grip = p + right.q * wt;
        let left = { let f = saturate(a.front); let q = rod * hand_rot(L, vec3(0.72, 0.20, -0.66), vec3(-0.10, 1.0, 0.15)); let palm = grip + rod * vec3(0.0, -0.018 - 0.30 * f * (1.0 - f), -lerp(BUTT, FRONT, f)); HandT { p: palm - q * (b.h0[L] * 0.075 + b.p0[L] * 0.02), q, pole: vec3(-0.55, -0.80, 0.20), curl: 0.88 } };
        let fish = { let q = hand_rot(L, vec3(0.30, 0.30, -0.90), vec3(0.15, 1.0, 0.25)); HandT { p: mid + vec3(-0.30, 0.20, -0.44) - q * (b.h0[L] * 0.075 + b.p0[L] * 0.03), q, pole: vec3(-0.60, -0.80, 0.10), curl: 0.55 } };
        let left = left.mix(&fish, ease(a.show)); let lie = right.q.conjugate() * rod * ry(std::f32::consts::PI); // `solve` draws whatever is held like a pickaxe turned half round
        rig.hand[R] = rig.hand[R].mix(&right, w); rig.hand[L] = rig.hand[L].mix(&left, w); rig.wq = nlerp(rig.wq, lie, w); rig.wt = rig.wt.lerp(wt, w);
    }
}
