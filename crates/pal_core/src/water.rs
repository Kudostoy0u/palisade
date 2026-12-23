//! Being in the water: what the movement code publishes and what animation, sound and effects follow. One stroke phase drives all of them.
//!
//! THE PHASE. 0..1 is one full cycle of both arms. The LEFT hand enters at 0.0, the RIGHT at 0.5; each pull pushes hardest 0.30 later (0.30 and
//! 0.80) and is over 0.45 after the entry. It never jumps and keeps running slowly while treading.
//! WHO MOVES THE BODY. `MoveState::pos` stays exactly `SWIM_DEPTH` under the surface while afloat. Plunge and bobbing are pose only (animation).
use crate::ActorId;
use glam::Vec3;

/// Lasting state, fresh every tick (`MoveState::swim`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SwimState { /// see THE PHASE
    pub phase: f32, /// eased: 0 treading, 0.5 normal stroke, 1 fast stroke (sprint held)
    pub effort: f32, /// metres of water above the feet; 0 on dry land
    pub depth: f32, /// metres of water left below the feet
    pub under: f32, /// height of the surface, world y
    pub level: f32, /// floating; false = dry or wading
    pub afloat: bool }

/// Things that happen once.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WaterEvent {
    /// Afloat from this tick on. `speed` = downward speed on arrival (0 when wading in). `pos` = on the surface.
    /// A fall also sends `GameEvent::Land` with `Surface::Water`: answer one of the two.
    Enter { actor: ActorId, pos: Vec3, speed: f32 },
    /// No longer afloat: feet on the ground, or out by a jump. `pos` = on the surface.
    Exit { actor: ActorId, pos: Vec3, jumped: bool },
    /// A hand enters the water, on the tick the phase passes 0.0 (left) or 0.5 (right); not sent while treading. `pos` = that hand, on the surface.
    Stroke { actor: ActorId, pos: Vec3, left: bool, effort: f32 },
}
