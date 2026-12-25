//! Sliding down a steep slope the look goes down a little with it.
//!
//! The ground rises behind him there, so with a level look no lens can have a man in the picture who lies on the slope. Up to `MOST` the look itself turns down.
//! It is the player's own look, so the crosshair and his shots stay together, and the mouse stays his: nothing turns until it has been still for `STILL`, nor while
//! he aims or shoots; his first movement ends it for this slide, and what has been turned by then stays. (Rule of Head of play, 24 Dec.)
use crate::*;
use pal_core::math::yaw_dir;

/// Most it turns the look by, radians (10 degrees). 0 switches it off.
pub const DOWNHILL: f32 = 0.1745;
/// Slopes on which it begins and is all there, radians (20 and 30 degrees).
const SLOPE: (f32, f32) = (0.349, 0.524);
/// Seconds for all of it, down and back up, and how long the mouse has to be still before.
const DOWN: f32 = 0.3;
const UP: f32 = 0.8;
const STILL: f32 = 0.3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Downhill { /// what it has turned the look by, radians, never above 0
    given: f32, /// seconds the mouse has been still
    still: f32, /// the player has taken over until this slide ends
    his: bool }

impl Downhill {
    /// The mouse moved: the look is the player's from here on.
    pub fn moved(&mut self) { self.still = 0.0; if self.given < 0.0 { self.his = true; self.given = 0.0 } }
    /// The new pitch of his look. `busy`: he aims or shoots.
    pub fn tick(&mut self, s: &MoveState, pitch: f32, busy: bool, dt: f32) -> f32 {
        if DOWNHILL <= 0.0 || !pitch.is_finite() { return pitch } self.still += dt; if s.slide <= 0.0 { self.his = false } if busy { self.moved() }
        let want = if s.slide > 0.0 && s.grounded && !self.his && self.still >= STILL { (-DOWNHILL * smooth(slope(s)) - (pitch - self.given)).clamp(-DOWNHILL, 0.0) } else if s.slide > 0.0 { self.given } else { 0.0 };
        let turn = (want - self.given).clamp(-DOWNHILL / DOWN * dt, DOWNHILL / UP * dt); self.given += turn; pitch + turn
    }
}
/// More of it at the beginning: at 25 degrees a good two thirds.
fn smooth(slope: f32) -> f32 { ((slope - SLOPE.0) / (SLOPE.1 - SLOPE.0)).clamp(0.0, 1.0).sqrt() }
/// How steeply the ground under him falls away in the direction he looks, radians.
fn slope(s: &MoveState) -> f32 { s.ground_nrm.dot(yaw_dir(s.yaw)).atan2(s.ground_nrm.y.max(0.1)) }
