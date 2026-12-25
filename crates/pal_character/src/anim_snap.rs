//! Building by hand: a reel of chalk line at the left hip, the end of the line in the right hand. Every placed piece is one pull of the line,
//! the way the piece stands. Arms and shoulders only; the finished standing or running pose stays underneath.
use super::anim_math::*;
use pal_core::{math::*, *};

/// Seconds from the start of a pull to its end, where the line snaps, and until the hand lets it run back: early enough that six pulls a second are still six.
const PULL: (f32, f32) = (0.07, 0.10);
/// Never more often than this (seconds from pull to pull), however fast he builds.
const EVERY: f32 = 1.0 / 6.0;
/// How fast the hand follows (1/s). The next piece starts from wherever the hand is: nothing jumps back.
const HAND: f32 = 40.0;
/// The right hand when nothing happens, from its shoulder: x right, y up, z back.
const REST: Vec3 = vec3(0.07, -0.34, -0.20);

/// Where the right hand pulls to, from its shoulder; `t` = seconds since the pull began. Out to the side, clear of his back: the player only ever sees him from
/// behind. And clear of the crosshair, which passes 0.53 m right of this shoulder and 0.3 m above it (`the_crosshair_stays_free`).
fn pull(piece: PieceKind, t: f32) -> Vec3 { match piece {
    PieceKind::Wall => vec3(-0.03, 0.40, -0.14), PieceKind::Floor => vec3(0.54, -0.34, 0.04), PieceKind::Ramp => vec3(0.09, 0.01, -0.26),
    // a tent: a short way up, then the long way down, far out to the height of the hip
    PieceKind::Pyramid => vec3(-0.02, 0.22, -0.18).lerp(vec3(0.47, -0.48, 0.04), smoothstep(PULL.0 * 0.35, PULL.0 * 0.85, t)) } }

#[derive(Clone, Copy, Debug, Default)]
pub struct Snap { /// what he is about to place
    pub piece: Option<PieceKind>, /// the right hand from its shoulder, and its speed; seconds since the pull began
    at: Vec3, v: Vec3, t: f32, seq: u32, on: bool, /// tests only: the arms as they were before this module
    #[cfg(test)] pub off: bool, /// a piece placed before the last pull was over: it gets the next one
    next: bool, /// both ends of the line, model space
    line: (Vec3, Vec3) }

impl Snap {
    /// Reel, hand, and how tight the line is (0..1), while he holds it.
    pub fn line(&self) -> Option<(Vec3, Vec3, f32)> { self.on.then(|| (self.line.0, self.line.1, smoothstep(0.0, PULL.0, self.t) * (1.0 - smoothstep(PULL.1, PULL.1 * 2.0, self.t)))) }
    /// After everything else has had its say about the arms. Taking the line up and putting it away is a change of `hold` or the start of an edit: the animator softens that as ever.
    pub fn pose(&mut self, rig: &mut Rig, i: &AnimInput, dt: f32) {
        #[cfg(test)] if self.off { return }
        if i.hold != Hold::BuildPlan || i.action == ActionKind::EditPiece { self.on = false; return }
        if !self.on { *self = Snap { piece: self.piece, at: REST, t: 9.0, seq: i.action_seq, on: true, ..Default::default() } }
        self.t += dt; self.next |= i.action == ActionKind::PlacePiece && i.action_seq != self.seq; self.seq = i.action_seq; if self.next && self.t > EVERY - dt * 0.5 { (self.t, self.next) = (0.0, false) }
        let out = self.t < PULL.1;
        let aim = if out { pull(self.piece.unwrap_or(PieceKind::Wall), self.t) } else { REST };
        // critically damped, exact: the same at any frame rate
        let w = if out { HAND } else { HAND * 0.80 }; let d = self.at - aim; let k = (self.v + d * w) * dt; let e = (-w * dt).exp(); self.at = aim + (d + k) * e; self.v = (self.v - k * w) * e;
        self.arms(rig);
    }
    fn arms(&mut self, rig: &mut Rig) {
        let far = (self.at - REST).length().min(0.7) / 0.7; let head = rig.hdq;
        // the right shoulder goes with the pull, the head stays with the eyes
        rig.set_torso(rig.hq, ry(0.10 * far) * rig.cq, head); let to = rig.torso(); let fwd = rig.cq * Vec3::NEG_Z; let yaw = ry((-fwd.x).atan2(-fwd.z)); let hips = rig.hq * Vec3::NEG_Z; let hip = ry((-hips.x).atan2(-hips.z));
        let b = binds(); let palm = |h: &HandT, s: usize, up: f32| h.p + h.q * (b.h0[s] * 0.075 + b.p0[s] * up);
        // left: the reel, held against the hip, the line leaves it forward
        let l = HandT { p: rig.hp + hip * vec3(-0.34, 0.13, -0.10), q: hand_rot(L, hip * vec3(0.30, -0.22, -0.93), hip * vec3(0.93, 0.10, 0.28)), pole: hip * vec3(-0.75, -0.25, 0.70), curl: 0.85 };
        let reel = palm(&l, L, 0.035); let p = to.sh[R] + yaw * self.at;
        // right: the end of the line between finger and thumb; the fingers point along the line, away from the reel
        let along = (p - reel).normalize_or(fwd); let r = HandT { p, q: hand_rot(R, (along + yaw * vec3(-0.15, 0.10, -0.55)).normalize_or(fwd), yaw * vec3(-0.75, -0.55, 0.15)), pole: yaw * vec3(0.75, -0.70, 0.25), curl: 0.80 };
        rig.hand = [l, r]; rig.shrug[R] = vec2(0.10, 0.16) * far; rig.shrug[L] = Vec2::ZERO;
        rig.wfree = Some((reel, l.q * rig.wq, 1.0)); self.line = (reel, palm(&r, R, 0.03));
    }
}
