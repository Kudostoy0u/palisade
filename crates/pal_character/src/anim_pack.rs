//! Room for what he wears on his back: a free arm swings past it, not through it. The further the arm would go in, the further the elbow
//! stays out and the shorter the swing behind; without a pack, or while the arm is clear of it all through the stride, nothing changes.
use super::anim_math::*;
use pal_core::{math::{damp, lerp}, *};

/// The box a back piece stays in, metres in the space of the chest joint (+X right, +Z behind).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BackRoom {
    pub min: Vec3,
    pub max: Vec3,
}

/// Half the thickness of a sleeve, and a finger's breadth of air.
const SLEEVE: f32 = 0.055;
/// The arm fully out of the way: how much further the elbow is lifted to the side (radians). Nothing is left of its swing behind him then:
/// with part of that swing kept, the hand had to reach 55 instead of 37 cm to the side of the largest pack in the sprint.
const OUT: f32 = 0.45;
/// How fast it goes aside, and how fast it comes back at rest and in a run (per second).
const ASIDE: f32 = 14.0;
const BACK: f32 = 5.0;
const KEPT: f32 = 0.1;

/// How a free arm hangs, as `arm_fk` wants it.
#[derive(Clone, Copy)]
pub struct Loose {
    pub sh: Vec3,
    pub frame: Quat,
    pub swing: f32,
    pub abd: f32,
    pub flex: f32,
    pub inward: f32,
    pub curl: f32,
}

impl Loose {
    pub fn hand(&self, s: usize) -> HandT {
        arm_fk(s, self.sh, self.frame, self.swing, self.abd, self.flex, self.inward, self.curl)
    }

    /// `out` 0 leaves the arm as it is, 1 is as far out of the way as it goes.
    fn aside(&self, out: f32) -> Loose {
        let swing = if self.swing < 0.0 { self.swing * (1.0 - out) } else { self.swing };
        Loose { swing, abd: self.abd + OUT * out, inward: self.inward * (1.0 - out), ..*self }
    }

    /// Does any part of the arm from the middle of the upper arm to the fingertips lie in the box? `chest`: where the chest joint is.
    fn inside(&self, s: usize, chest: (Vec3, Quat), room: &BackRoom) -> bool {
        let k = if s == 0 { -1.0 } else { 1.0 };
        let elbow = self.sh + self.frame * (rz(k * self.abd) * rx(self.swing) * -Vec3::Y) * binds().arm[s].a;
        let wrist = self.hand(s).p;
        let tip = wrist + (wrist - elbow).normalize_or_zero() * 0.17;
        let (min, max) = (room.min - SLEEVE, room.max + SLEEVE);
        let hit = |p: Vec3| {
            let q = chest.1.conjugate() * (p - chest.0);
            q.cmpgt(min).all() && q.cmplt(max).all()
        };
        let along = |a: Vec3, b: Vec3| (0..=4).any(|n| hit(a.lerp(b, n as f32 / 4.0)));
        along(self.sh.lerp(elbow, 0.5), elbow) || along(elbow, wrist) || hit(tip)
    }

    /// How far aside the arm must go: `kept`, or further.
    fn needs(&self, s: usize, chest: (Vec3, Quat), room: &BackRoom, kept: f32) -> f32 {
        if !self.aside(kept).inside(s, chest, room) {
            return kept;
        }
        let (mut near, mut far) = (kept, 1.0);
        for _ in 0..6 {
            let mid = (near + far) * 0.5;
            if self.aside(mid).inside(s, chest, room) {
                near = mid
            } else {
                far = mid
            }
        }
        far
    }
}

/// What he wears on his back, and how far each free arm keeps out of its way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pack {
    pub room: Option<BackRoom>,
    out: [f32; 2],
    dt: f32,
}

impl Pack {
    pub fn tick(&mut self, dt: f32) {
        self.dt = dt;
    }

    /// The hand of a free arm. The widest point of the stride decides: out it goes quickly, and while he runs (`run` 0..1) it stays out,
    /// otherwise the elbow would jerk aside in every stride. It comes back when he slows down.
    pub fn hand(&mut self, s: usize, arm: Loose, chest: (Vec3, Quat), run: f32) -> HandT {
        let kept = damp(self.out[s], 0.0, lerp(BACK, KEPT, run), self.dt);
        let need = self.room.map_or(0.0, |room| arm.needs(s, chest, &room, kept));
        self.out[s] = if need > kept { damp(kept, need, ASIDE, self.dt) } else { kept };
        if self.out[s] < 0.004 {
            return arm.hand(s);
        }
        arm.aside(self.out[s]).hand(s)
    }
}
