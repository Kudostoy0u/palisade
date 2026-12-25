//! The glint of a scope: a fair warning for whoever it is pointed at from afar.
//!
//! One rule for the picture and for the bots, so that a bot never knows more than a player could have seen.
//! Everything is read from the actors, so it holds in online matches too. How the star looks, eases in and pulses is the
//! business of the picture; how fast a bot notices it is the business of the bot.

use crate::{Actor, Sim};
use pal_core::{math, ActorId, Vec3};

/// Degrees between the direction of the scope and the person looking: full up to the first, gone at the second.
pub const GLINT_ANGLE: (f32, f32) = (2.0, 5.0);
/// Metres between the two: nothing up to the first, full from the second on, without an upper limit.
pub const GLINT_RANGE: (f32, f32) = (60.0, 80.0);
/// Metres to both sides of the lens where a line of sight is tried as well: a fence post alone does not hide the glint.
const BESIDE: f32 = 0.25;

impl Actor {
    /// Looks through a scope, on whichever step of the magnification.
    pub fn scope_up(&self) -> bool {
        self.alive && self.ads > 0.5 && self.build_piece.is_none() && self.gun().is_some_and(|gun| gun.scoped)
    }
}

impl Sim {
    /// How strongly the scope of `of` glints for `to`, from 0 (not at all) to 1. `eye` is the place `to` looks from: the camera
    /// for a player, the eyes for a bot. Mates never see each other's scopes glint. Only something solid in between hides it.
    ///
    /// The angle is taken to the body and not to `eye`: the camera stands metres beside the person who is in danger.
    pub fn glint(&self, of: ActorId, to: ActorId, eye: Vec3) -> f32 {
        let (Some(shooter), Some(target)) = (self.actors.get(of as usize), self.actors.get(to as usize)) else { return 0.0 };
        if of == to || !shooter.scope_up() || self.mates(of, to) {
            return 0.0;
        }
        let lens = shooter.mv.eye();
        let way = target.center() - lens;
        let near = math::smoothstep(GLINT_RANGE.0, GLINT_RANGE.1, way.length());
        if near <= 0.0 {
            return 0.0;
        }
        let (yaw, pitch) = shooter.view();
        let aim = math::look_dir(yaw, pitch);
        let degrees = aim.angle_between(way).to_degrees();
        let k = near * (1.0 - math::smoothstep(GLINT_ANGLE.0, GLINT_ANGLE.1, degrees));
        // the lines of sight cost most, so they come last
        if k > 0.0 && self.lens_in_sight(lens, aim, eye) { k } else { 0.0 }
    }

    fn lens_in_sight(&self, lens: Vec3, aim: Vec3, eye: Vec3) -> bool {
        let side = aim.cross(Vec3::Y).normalize_or_zero() * BESIDE;
        [Vec3::ZERO, side, -side].iter().any(|&beside| self.phys.line_clear(eye, lens + beside, |_| false))
    }
}
