//! Character controller and third-person camera: pure functions over MoveState + PhysWorld.
//!
//! **Start with** [`MoveState`] (where a body is and what it is doing), [`step`] (one tick of walking, falling, gliding, swimming), [`CameraRig`]
//! (the camera behind it).
//!
//! **Not here:** health, items and events of the match (pal_sim), poses (pal_character), camera shake and kick (`feel.rs` in pal_app).
//!
//! How the body meets the world (why it never catches on edges): walking is driven by a *support* query at the feet (what surface is under the
//! centre, or under the rim of the feet at a ledge), while a capsule that starts `STEP_UP` above the feet handles walls and ceilings.
//! Everything the feet can step on is therefore invisible to the wall solver. Physical position is exact and immediate; `step_offset`
//! carries the visual smoothing, so gameplay never lags and pictures never pop.
//!
//! App notes: draw the character at `visual_pos()` (interpolated between ticks); feed the CAMERA the interpolated raw `pos`, it does its own smoothing.
mod air;
mod camera;
mod controller;
mod downhill;
mod ladder;
pub use ladder::Ladder;
mod crowd;
mod probe;
pub use probe::steep_terrain;
/// The camera passes by this primitive (a post, a rail, a trunk) instead of being pushed in; what is drawn there fades.
pub fn lens_passes(c: &phys::Near) -> bool { probe::slight(c) }
mod slide;
mod swim;
pub use air::{AirState, NEW_AIR};
pub use camera::*;
pub use controller::*;
pub use downhill::{Downhill, DOWNHILL};
pub use crowd::{apart, nudge, Stander, APART, KEEP};
pub use slide::{slippery, SLIDE, SLIDE_END, SLIDE_FROM, SLIDE_KICK, SLIDE_REST, SLIDE_TOP};
pub use swim::{CLIMB_OUT, SWIM_CYCLE, SWIM_HOLD};
use pal_core::{phys::*, *};

#[derive(Clone, Debug, Default)]
pub struct MoveState { /// feet position
    pub pos: Vec3, /// on the ground vel.y is the climb rate of the slope being walked
    pub vel: Vec3, pub yaw: f32, pub pitch: f32, pub mode: MoveMode, pub grounded: bool, pub crouch: bool, pub sprinting: bool, pub air_time: f32,
    /// smoothed vertical offset added to the VISUAL position after step-ups / ramps
    pub step_offset: f32, pub ground_nrm: Vec3, pub on: Option<Owner>, /// 0..1 through the current footstep; wraps when a foot lands
    pub stride: f32, pub coyote: f32, pub jump_buf: f32, /// highest point since leaving the ground
    pub fall_from: f32,
    /// surface height of the water at this position (default 0 = sea). Set it to `WaterBody::level` while the actor is inside a lake's rectangle.
    pub water_level: f32,
    /// feet cannot reach the bottom; floating at chest depth
    pub swimming: bool,
    /// metres of water above the feet (0 when dry)
    pub wade: f32,
    /// stroke phase, effort and depths for animation, sound and effects (pal_core::water); fresh after every `step`
    pub swim: SwimState,
    /// crouched only because of a low ceiling: stands up as soon as there is room
    pub auto_crouch: bool,
    /// Set before `step` on every tick something else holds the actor up (a cargo line): hanging level in the air is then not taken for being jammed. `step` clears it.
    pub carried: bool,
    /// Height of the crop standing at this actor's feet, metres (`CropMap::height`; 0 = open ground). Whoever knows the field sets it before `step`.
    pub crop: f32,
    /// Lift view and aim over a crop lower than 1.9 m (`raised`)? Off until the crops show who moves in them.
    pub see_over: bool,
    /// On ground too steep to stand on, sliding down (set by `step`).
    pub sliding: bool,
    pub on_ladder: bool, pub(crate) ladder_rest: f32,
    /// Seconds into a sprint slide (see `slide.rs`), 0 when there is none. Not `sliding`, which is losing hold on a steep slope.
    pub slide: f32,
    /// Seconds until the next slide may start.
    pub slide_rest: f32,
    /// Seconds a crouch press still waits for the landing, and seconds the slide has been off the ground. Public for whoever restores a state (online play).
    pub slide_buf: f32, pub slide_air: f32,
    /// How far view and crosshair ray are lifted over that crop right now, metres: eased by `step`, gone while aiming down sights (see `raise`). Body, hit shapes and muzzle stay.
    pub raised: f32,
    /// Does a player hold a gun ready, neither building nor editing? Whoever knows it sets it before `step`; view and aim then stand farther to his right (`wide`).
    pub armed: bool,
    /// How long for, seconds, and how far they have gone there, 0..1: out half a second after he took the gun, back at once.
    pub armed_for: f32, pub wide: f32,
    /// How far the floor under this actor went in this tick, metres (moving machines, ferries). Add to it before `step`, which takes him along and clears it. Not part of `vel`.
    pub floor_by: Vec3,
    /// How far that floor turned to the left, radians. Taken and cleared by `step`; view and body stay with the player's own hand for now.
    pub floor_turn: f32,
    /// colliders of the vehicle this actor sits in: `aim` looks past them. Whoever seats him sets it, whoever lets him out clears it
    pub aboard: Option<Owner>,
    /// free fall and glider: what carries over from tick to tick
    pub air: AirState,
    pub(crate) wet: swim::Wet, pub(crate) step_vel: f32, pub(crate) climb: f32, pub(crate) wedged: f32,
    /// ticks spent caught inside or under something, and the overlap and displacement of the last tick
    pub(crate) caught: u8, pub(crate) overlap: f32, pub(crate) moved: f32,
    /// being carried to this free spot
    pub(crate) freeing: Option<Vec3>, /// speed of the floor in this tick
    pub(crate) floor_v: Vec2 }
#[derive(Clone, Copy, Debug)]
pub struct MoveMods { pub speed_mul: f32, pub ads: f32, pub can_sprint: bool, pub max_y: f32, /// he stands on a floor that is marked as slippery (`slippery`)
    pub slick: bool, pub ladder: Option<Ladder> }
impl Default for MoveMods { fn default() -> Self { MoveMods { speed_mul: 1.0, ads: 0.0, can_sprint: true, max_y: 1000.0, slick: false, ladder: None } } }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MoveEvent { Jumped, Landed { speed: f32, fall_height: f32 }, Footstep { loud: f32 }, GliderOpened, GliderClosed, SlideStart { speed: f32 }, SlideEnd }

pub const RADIUS: f32 = 0.38; pub const HEIGHT: f32 = 1.82; pub const CROUCH_HEIGHT: f32 = 1.25;
pub const RUN: f32 = 5.6; pub const SPRINT: f32 = 7.8; pub const CROUCH: f32 = 3.0;
pub const GRAVITY: f32 = 24.0; pub const JUMP_APEX: f32 = 1.35;
pub const COYOTE: f32 = 0.10; pub const JUMP_BUFFER: f32 = 0.12;
pub const STEP_UP: f32 = 0.5; pub const MAX_SLOPE_DEG: f32 = 50.0;
/// Chest-deep: beyond this the actor floats.
pub const SWIM_DEPTH: f32 = 1.1;
/// Glider opens by itself this far above the surface, and cannot be stowed below it.
pub const AUTO_GLIDE: f32 = 70.0;

impl MoveState {
    pub fn eye(&self) -> Vec3 { self.pos + Vec3::Y * if self.crouch { 1.1 } else { 1.62 } }
    pub fn height(&self) -> f32 { if self.crouch { CROUCH_HEIGHT } else { HEIGHT } }
    /// Where to draw the character.
    pub fn visual_pos(&self) -> Vec3 { self.pos + Vec3::Y * self.step_offset }
    /// Teleport / spawn: clears all motion and smoothing.
    pub fn spawn(pos: Vec3, yaw: f32, mode: MoveMode) -> Self { MoveState { pos, yaw, mode, fall_from: pos.y, ground_nrm: Vec3::Y, ..Default::default() } }
    /// Leave the Courier: falls free with (part of) the transport's velocity.
    pub fn drop_from_transport(&mut self, transport_vel: Vec3) { self.mode = MoveMode::Skydive; self.vel = transport_vel * vec3(0.5, 0.0, 0.5) - Vec3::Y * 6.0; self.grounded = false; self.air_time = 0.0; self.fall_from = self.pos.y }
    /// External shove (explosions). Lifts the actor off the ground when it points up.
    pub fn knock(&mut self, dv: Vec3) { self.vel = (self.vel + dv).clamp_length_max(40.0); if dv.y > 1.0 { self.grounded = false; self.coyote = 0.0; self.fall_from = self.pos.y } }
}
/// Damage for a landing: nothing up to a 10 m drop, then steep; lethal from full health at about 25 m.
pub fn fall_damage(fall_height: f32) -> f32 { let h = fall_height - 10.0; if h <= 0.0 { 0.0 } else { (5.0 + h * 6.4).min(200.0) } }

#[cfg(test)]
mod tests;
