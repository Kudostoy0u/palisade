//! The sprint slide: crouch during a sprint drops the body to the ground, and it slides on what speed it has.
//!
//! Three rules keep it from replacing the run: on the flat it loses speed faster than it gains any (about 6 m in a second, a sprint does 7.8 m), only a slope feeds it,
//! and even a slope only for a while (`TIRE_FROM`). Ending it hands back to the ordinary stance rules of the controller: whoever still sprints stands up where there is
//! room, everybody else stays crouched. Running, jumping and crouching themselves know nothing about it.
//!
//! The controller calls `stance` before the jump, `drive` instead of the ground acceleration while `MoveState::slide > 0`, and `settle` after the move.
use crate::*;

/// The switch: `false` and crouching during a sprint does what it did before.
pub const SLIDE: bool = true;
/// Slowest run that turns into a slide, and the speed below which one ends, m/s.
pub const SLIDE_FROM: f32 = 6.5;
pub const SLIDE_END: f32 = 4.0;
/// Speed a slide starts with at least, and the most a slope can give it, m/s.
pub const SLIDE_KICK: f32 = 8.8;
pub const SLIDE_TOP: f32 = 13.0;
/// Seconds before the next slide.
pub const SLIDE_REST: f32 = 0.4;
/// Speed lost on the flat, m/s per second; the part of gravity a slope gives back. Together: even at about 15 degrees.
const DRAG: f32 = 5.0;
const PULL: f32 = 0.8;
/// After this many seconds the drag grows by `TIRE` each second, so that the longest hill comes to an end.
const TIRE_FROM: f32 = 1.8;
const TIRE: f32 = 4.0;
/// Sideways change of direction, m/s per second (35 % of what running has), and the extra drag of pulling back.
const STEER: f32 = RUN * 10.0 * 0.35;
const BRAKE: f32 = 7.0;
/// A press this long before landing still counts; a slide survives a hop this long.
const EARLY: f32 = 0.15;
const HOP: f32 = 0.2;
/// Climbing this steeply (sine) no slide starts or goes on: about 9 degrees.
const UPHILL: f32 = 0.16;

/// Sine of the slope along `dir` (level, unit), positive uphill.
fn grade(s: &MoveState, dir: Vec2) -> f32 { let n = s.ground_nrm; -(vec2(n.x, n.z).dot(dir)) }

/// Starts and ends slides from the player's keys. `sprint`: he asks for a sprint and may. True: the crouch key was meant for the slide, the ordinary stance rules skip it.
pub(crate) fn stance(s: &mut MoveState, i: &InputFrame, sprint: bool, dt: f32, ev: &mut Vec<MoveEvent>) -> bool {
    s.slide_rest = (s.slide_rest - dt).max(0.0); s.slide_buf = (s.slide_buf - dt).max(0.0);
    if s.slide > 0.0 { if i.crouch_pressed { end(s, ev) } return true }
    if SLIDE && i.crouch_pressed && sprint && !s.crouch { s.slide_buf = EARLY.max(dt * 1.5) }
    let v = vec2(s.vel.x, s.vel.z); let speed = v.length();
    if s.slide_buf <= 0.0 || !sprint || !s.grounded || s.swimming || s.wade > 0.35 || s.slide_rest > 0.0 || speed < SLIDE_FROM || grade(s, v / speed) > UPHILL { return false }
    s.slide_buf = 0.0; s.slide = dt; s.slide_air = 0.0; s.crouch = true; s.auto_crouch = false;
    let k = (SLIDE_KICK / speed).max(1.0); s.vel.x *= k; s.vel.z *= k; ev.push(MoveEvent::SlideStart { speed: speed * k }); true
}

/// Level velocity after one tick of sliding. `wish`: where the player pushes (level, up to 1 long).
pub(crate) fn drive(s: &MoveState, v: Vec2, wish: Vec2, dt: f32) -> Vec2 {
    let speed = v.length(); if speed < 1e-3 || !s.grounded { return v } let dir = v / speed; let side = vec2(-dir.y, dir.x);
    let back = (-wish.dot(dir)).max(0.0); let drag = DRAG + TIRE * (s.slide - TIRE_FROM).max(0.0) + BRAKE * back;
    // the slope pulls along its fall line, so a slide across a hill bends down it
    let n = s.ground_nrm; let pull = vec2(n.x, n.z) * (GRAVITY * PULL);
    let along = (speed + (pull.dot(dir) - drag) * dt).clamp(0.0, SLIDE_TOP.max(speed)); let across = (pull.dot(side) + wish.dot(side) * STEER) * dt;
    // steering turns the way, it does not add to the speed
    (dir * speed + side * across).normalize_or(dir) * along
}

/// After the move: counts the time and ends the slide where it has run out.
pub(crate) fn settle(s: &mut MoveState, dt: f32, ev: &mut Vec<MoveEvent>) {
    if s.slide <= 0.0 { return } s.slide += dt; s.slide_air = if s.grounded { 0.0 } else { s.slide_air + dt };
    let v = vec2(s.vel.x, s.vel.z); let speed = v.length();
    if speed < SLIDE_END || s.slide_air > HOP || s.swimming || s.wade > 0.35 || !s.crouch || (s.grounded && grade(s, v / speed.max(1e-3)) > UPHILL) { end(s, ev) }
}

/// Most that the view rises during a slide, m, and what it keeps between lens and grass.
const LIFT: f32 = 0.9;
const OVER_GRASS: f32 = 0.5;
/// How far view and aim rise (`MoveState::raised`): the hill behind somebody who slides down it would push a lens at the height of a crouch into his back.
pub(crate) fn lift(s: &MoveState, phys: &PhysWorld) -> f32 {
    let back = -math::yaw_dir(s.yaw); let (_, h) = crate::camera::shoulder_offset(true); let tilt = s.pitch.clamp(-1.0, 1.0).tan();
    let need = (1..=6).map(|k| { let t = k as f32 * 0.55; let p = s.pos + back * t; phys.ground(p.x, p.z) - s.pos.y + OVER_GRASS + tilt * t }).fold(0.0, f32::max);
    (need - h).clamp(0.0, LIFT)
}

/// Ends it. He stays crouched; the stance rules stand him up in the next tick if he sprints and there is room.
pub(crate) fn end(s: &mut MoveState, ev: &mut Vec<MoveEvent>) { if s.slide > 0.0 { s.slide = 0.0; s.slide_air = 0.0; s.slide_rest = SLIDE_REST; ev.push(MoveEvent::SlideEnd) } }
