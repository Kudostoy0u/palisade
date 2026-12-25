//! Swimming: strokes, thrust, getting out. What everybody else follows is `pal_core::water::SwimState`; this file keeps it up to date.
//!
//! Speed comes in surges because thrust does: each pull pushes hardest 0.30 of a cycle after its hand went in, and drag does the rest. The body itself
//! floats at a fixed depth (`SWIM_DEPTH`), so nothing here can lift anyone through anything.
use crate::controller::with_near;
use crate::probe::{Near3, WALK_COS};
use crate::*;
use pal_core::math::*;
use std::f32::consts::PI;

/// Seconds per full cycle of both arms: treading, normal stroke, fast stroke.
pub const SWIM_CYCLE: [f32; 3] = [2.6, 1.1, 0.75];
/// Once afloat, the bottom has to come up this far above the floating depth before the feet take over again. Keeps `swimming` steady over bumps.
pub const SWIM_HOLD: f32 = 0.12;
/// Highest edge above the water that a jump gets out onto.
pub const CLIMB_OUT: f32 = 1.6;
/// How far away that edge may be.
const EDGE_REACH: f32 = 1.15;
/// How fast speed follows thrust, and how fast it is lost when nobody swims, 1/s.
const DRAG: f32 = 4.5;
const COAST: f32 = 1.6;
/// Swing of the thrust within one pull, as a share of its mean.
const PULL: f32 = 0.4;
const EASE: f32 = 5.0;
/// Backing out from under an edge: how far at most, and the speed that does it within the jump buffer (6 ticks), m/s.
const BACK_REACH: f32 = 0.46;
const BACK_OUT: f32 = 5.0;
/// Less effort than this is treading: hands stay under and send no strokes.
const TREAD: f32 = 0.15;

/// Private memory between ticks.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Wet { /// left the water by a jump and has not landed yet
    pub hop: bool, /// height of the edge that jump is meant for
    edge: Option<f32>, /// backing out from under the edge this jump is meant for
    back: bool, backed: bool, /// falling speed when this tick began, and whether it began afloat
    fall: f32, was: bool,
    enter: Option<f32>, exit: Option<bool>, stroke: Option<bool> }

/// Before anything else in a tick.
pub(crate) fn begin(s: &mut MoveState) { let fall = if s.grounded { 0.0 } else { (-s.vel.y).max(0.0) }; let hop = s.wet.hop && !s.grounded; s.wet = Wet { hop, edge: s.wet.edge.filter(|_| hop), backed: s.wet.back, fall, was: s.swimming, ..Wet::default() } }

fn rate(effort: f32) -> f32 { let r = SWIM_CYCLE.map(|c| 1.0 / c); if effort < 0.5 { lerp(r[0], r[1], effort * 2.0) } else { lerp(r[1], r[2], (effort * 2.0 - 1.0).min(1.0)) } }

/// One tick of swimming: moves the phase on and returns the new horizontal velocity. `top` = mean speed to reach along `dir` (0 = treading).
pub(crate) fn thrust(s: &mut MoveState, v: Vec2, dir: Vec2, top: f32, dt: f32) -> Vec2 {
    if s.wet.back { return (if dir == Vec2::ZERO { let d = yaw_dir(s.yaw); vec2(d.x, d.z) } else { dir }) * -BACK_OUT }
    let on = top > 1e-3; let goal = if !on { 0.0 } else if s.sprinting { 1.0 } else { 0.5 }; let e = &mut s.swim.effort; *e = damp(*e, goal, EASE, dt); if goal == 0.0 && *e < 0.01 { *e = 0.0 }
    let (a, e) = (s.swim.phase, s.swim.effort); let b = a + rate(e) * dt; if e > TREAD { if b >= 1.0 { s.wet.stroke = Some(true) } else if a < 0.5 && b >= 0.5 { s.wet.stroke = Some(false) } } s.swim.phase = b.rem_euclid(1.0);
    if !on { return v * (-COAST * dt).exp() }
    let push = dir * top * (1.0 + PULL * (4.0 * PI * (s.swim.phase - 0.30)).cos()); push + (v - push) * (-DRAG * dt).exp()
}

/// Floating, or still floating although the bottom just touches the feet?
pub(crate) fn afloat(s: &MoveState, floats: bool) -> bool { s.grounded && (floats || s.wet.was && !s.wet.hop && s.water_level - s.pos.y > SWIM_DEPTH - SWIM_HOLD) }

/// Carry a dolphin leap forward, but go straight up past a dock edge to clear it.
pub(crate) fn drift(s: &MoveState, w: &Near3, v: Vec2, dir: Vec2, top: f32, full: f32, dt: f32) -> Vec2 {
    if top <= 1e-3 { return v } let target = dir * (top * 1.23).max(v.length() * (-1.1 * dt).exp()); let d = target - v; let (l, r) = (d.length(), full * 2.0 * dt); let v = if l <= r { target } else { v + d * (r / l) }; let p = s.pos;
    let passing = s.vel.y > 0.0 && s.wet.edge.is_some_and(|e| p.y + 0.3 < e); if passing && w.deepest(p.x + v.x * dt, p.z + v.y * dt, p.y + 0.3, p.y + HEIGHT + 0.6, 0.002, |_| true).is_some() { Vec2::ZERO } else { v }
}

/// A jump was asked for while afloat: how high it goes. Just over an edge in front one can stand on, with room above for the whole way; else a low, fast leap in the direction of travel.
/// None = not yet: shoulders are still under that edge, so back out first (the jump stays buffered).
pub(crate) fn leap(s: &mut MoveState, phys: &PhysWorld, wish: Vec3, dt: f32) -> Option<f32> {
    let dir = vec3(wish.x, 0.0, wish.z).normalize_or(yaw_dir(s.yaw)); let p = s.pos; let top = s.water_level + CLIMB_OUT; let r = EDGE_REACH + RADIUS;
    let (up, under) = with_near(phys, p - vec3(r, 0.2, r), vec3(p.x + r, top + HEIGHT + 0.4, p.z + r), s.water_level, |w| {
        let shaft = |c: Vec3, top: f32| w.deepest(c.x, c.z, p.y + 0.3, top + 0.2 + HEIGHT, 0.03, |_| true).is_none(); let mut under = false;
        let up = (1..=7).find_map(|k| { let q = p + dir * (EDGE_REACH * k as f32 / 7.0); let e = w.column(q.x, q.z, top, s.water_level - 0.3)?;
            if e.swim || e.y > top || e.n.y < WALK_COS || !w.walkable(&e, e.y - STEP_UP) || w.deepest(q.x, q.z, e.y + STEP_UP, e.y + HEIGHT, 0.03, |_| true).is_some() { return None }
            if shaft(p, e.y) { return Some(e.y - p.y + 0.3) } under |= shaft(p - dir * BACK_REACH, e.y); None }); (up, under) });
    if up.is_none() && under && s.jump_buf > dt * 1.5 { s.wet.back = true; return None }
    if s.wet.backed { s.vel = Vec3::ZERO } if up.is_none() && !s.wet.backed && wish.length_squared() > 0.1 {
        let launch = wish.normalize_or_zero() * 9.5;
        s.vel.x = launch.x;
        s.vel.z = launch.z;
        s.wet.edge = None;
        return Some(JUMP_APEX * 0.78);
    }
    s.wet.edge = up.map(|u| p.y + u - 0.3); Some(up.map_or(JUMP_APEX, |u| u.clamp(JUMP_APEX, SWIM_DEPTH + CLIMB_OUT + 0.3)))
}

/// After the move: publish where the water is and what happened.
pub(crate) fn settle(s: &mut MoveState, phys: &PhysWorld, dt: f32) {
    let depth = (s.water_level - s.pos.y).max(0.0); let w = &mut s.swim; w.afloat = s.swimming; w.level = s.water_level; w.depth = depth; w.under = if depth > 0.0 { (s.pos.y - phys.ground(s.pos.x, s.pos.z)).max(0.0) } else { 0.0 };
    if !s.swimming { w.effort = damp(w.effort, 0.0, EASE, dt); if w.effort < 0.01 { w.effort = 0.0 } }
    match (s.wet.was, s.swimming) { (false, true) => s.wet.enter = Some(s.wet.fall), (true, false) => s.wet.exit = Some(s.wet.hop), _ => {} }
}

impl MoveState {
    /// What happened in the water during the last `step`, for the event stream.
    pub fn water_events(&self, actor: ActorId) -> [Option<WaterEvent>; 2] {
        let pos = vec3(self.pos.x, self.water_level, self.pos.z);
        let edge = self.wet.enter.map(|speed| WaterEvent::Enter { actor, pos, speed }).or(self.wet.exit.map(|jumped| WaterEvent::Exit { actor, pos, jumped }));
        let hand = self.wet.stroke.map(|left| WaterEvent::Stroke { actor, pos: pos + yaw_dir(self.yaw) * 0.6 + yaw_right(self.yaw) * if left { -0.22 } else { 0.22 }, left, effort: self.swim.effort }); [edge, hand]
    }
}
