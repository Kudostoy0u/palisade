//! In the air: free fall and the glider.
//!
//! Free fall: four ways of falling, chosen by the keys and the view (`fall_goal`). Holding forward flies him flat and far, forward with a steep view is the dive,
//! hands off he drops, back spreads him against the wind. The speed goes to its goal critically damped, so it answers within a third of a second and never jerks.
//!
//! Glider: it has a way of its own. The way flown turns after the view at a limited rate (`AirState::turn`, which is also what it banks by), nose down buys speed for
//! height, and speed above the trim gives lift back, never more than it cost (test `no_free_height`). Close to the ground it rounds out by itself (`flare`).
//! Opening is a jerk (`kick`): the harder the fall, the harder the pull, gone after 0.6 s. Without a key he runs out a step or two after landing (`run_out`).
use crate::*;
use pal_core::math::*;

/// What free fall and glider carry from tick to tick. Part of the state that has to match when a tick is run again (online play).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirState {
    /// change of speed right now, m/s per second
    pub acc: Vec3,
    /// rate at which the way of the glider turns, rad/s, positive to the left
    pub turn: f32,
    /// seconds since the glider opened, 0 in free fall
    pub open: f32,
    /// upward speed the opening canopy pulls with, m/s
    pub kick: f32,
    /// 0..1 rounding out before the ground
    pub flare: f32,
    /// seconds it has been hanging on something without losing height
    pub stuck: f32,
    /// the place he has not got away from, and for how many seconds
    pub rest: Vec3, pub rest_for: f32,
    /// the way out of there goes in a straight line, not up first and then across
    pub straight: bool,
    /// Running out after a landing: how hard he slows down, m/s per second. 0 = not running out.
    pub out: f32,
}
impl AirState {
    /// Lean of the glider that belongs to its turn, radians, positive to the right. `speed`: over the ground.
    pub fn bank(&self, speed: f32) -> f32 { (-self.turn * speed / GRAVITY).atan().clamp(-0.75, 0.75) }
}

/// The switch: `false` and free fall and glider fly as they did until 23 December (`before`). The body follows by itself, it goes by the speed.
pub const NEW_AIR: bool = true;

// ---- free fall: (over the ground, down), m/s
const DROP: f32 = 28.0;
const TRACK: (f32, f32) = (26.0, 22.0);
const DIVE: (f32, f32) = (14.0, 50.0);
const SPREAD: (f32, f32) = (8.0, 25.0);
const SIDE: f32 = 18.0;
/// The dive begins with the view this far down (radians) and is full there.
const STEEP: (f32, f32) = (0.62, 1.2);
/// How fast free fall answers: over the ground, up and down, per second.
const ANSWER: (f32, f32) = (9.0, 4.5);

// ---- glider: (over the ground, down), m/s
const CRUISE: (f32, f32) = (20.0, 6.5);
const HANDS_OFF: (f32, f32) = (0.0, 6.0);
const BRAKE: (f32, f32) = (-18.0, 6.5);
const NOSE_DOWN: (f32, f32) = (24.0, 13.0);
const STRAFE: f32 = 18.0;
/// The nose goes down with the view between these angles.
const NOSE: (f32, f32) = (0.35, 1.05);
/// Fastest turn, rad/s, how eagerly the way follows the view, how quickly the turn itself builds up.
const TURN: f32 = 1.9;
const FOLLOW: f32 = 3.4;
const ROLL_IN: f32 = 7.0;
/// Extra sink in a full turn, m/s, and the lift that speed above the trim gives back: m/s for each m/s, at most.
const TURN_SINK: f32 = 1.5;
const LIFT: f32 = 1.25;
const LIFT_MAX: f32 = 9.0;
/// Opening: seconds until both hands hold the bar. Until then he falls on; the pull, its sound and the camera (`GliderOpened`) start together.
const GRAB: f32 = 0.15;
/// Share of the falling speed the canopy answers with, at most; seconds of full pull and until it is over, from `GRAB` on.
const KICK: f32 = 0.72;
const KICK_MAX: f32 = 13.0;
/// Falling speeds from which on the canopy pulls at all, and fully: folding and opening again and again carries nobody (test `folding_never_climbs`).
const KICK_FROM: (f32, f32) = (8.0, 20.0);
const PULL: (f32, f32) = (0.26, 0.5);
/// Rounding out: speed left over the ground and sink just before the feet touch.
const TOUCH: (f32, f32) = (0.62, 3.0);
/// Running out after a landing without a key: seconds, and metres at most.
const RUN_OUT: (f32, f32) = (0.36, 1.2);
/// He never runs out over a drop deeper than this, metres.
const LEDGE: f32 = 1.0;
/// Seconds the glider stays open at least before he can fold it again.
const OPEN_MIN: f32 = 0.6;

/// Critically damped step of a speed and its rate of change towards `goal`.
fn ease(v: &mut f32, a: &mut f32, goal: f32, w: f32, dt: f32) { let e = *v - goal; let k = *a + w * e; let x = (-w * dt).exp(); *v = goal + (e + k * dt) * x; *a = (*a - w * k * dt) * x }
fn mix(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) { (lerp(a.0, b.0, t), lerp(a.1, b.1, t)) }

/// Where free fall is heading: (right, forward) and down. `mv` as in `InputFrame`, `down`: view below the horizon, radians.
fn fall_goal(mv: Vec2, down: f32) -> (Vec2, f32) {
    let ahead = mv.y.max(0.0); let dive = smoothstep(STEEP.0, STEEP.1, down) * ahead;
    let (f, d) = if mv.y >= 0.0 { mix(mix((0.0, DROP), TRACK, ahead), DIVE, dive) } else { mix((0.0, DROP), (-SPREAD.0, SPREAD.1), -mv.y) };
    (vec2(mv.x * SIDE * (1.0 - 0.6 * dive), f), d - mv.x.abs() * (1.0 - ahead) * 1.0)
}
/// Trim of the glider: (right, forward) and sink.
fn glide_goal(mv: Vec2, down: f32) -> (Vec2, f32) {
    let ahead = mv.y.max(0.0); let nose = smoothstep(NOSE.0, NOSE.1, down) * ahead;
    let (f, d) = if mv.y >= 0.0 { mix(mix(HANDS_OFF, CRUISE, ahead), NOSE_DOWN, nose) } else { mix(HANDS_OFF, BRAKE, -mv.y) };
    let w = vec2(mv.x * STRAFE, f).clamp_length_max(f.max(CRUISE.0)); (w, d.max(CRUISE.1 * w.length() / CRUISE.0))
}

/// One tick in the air. `mv`: the player's push, right and forward, at most 1 long.
pub(crate) fn fly(s: &mut MoveState, i: &InputFrame, phys: &PhysWorld, m: &MoveMods, mv: Vec2, dt: f32, ev: &mut Vec<MoveEvent>) {
    let floor = phys.ground(s.pos.x, s.pos.z).max(s.water_level); let below = phys.raycast(s.pos + Vec3::Y * 0.5, -Vec3::Y, AUTO_GLIDE + 10.0, |_| false).map_or(f32::MAX, |h| h.t - 0.5); let alt = (s.pos.y - floor).min(below);
    if !NEW_AIR { return before(s, i, m, mv, alt, dt, ev) }
    if !(s.air.acc.is_finite() && s.air.turn.is_finite() && s.air.open.is_finite()) { s.air = AirState::default() }
    if s.mode == MoveMode::Skydive { if alt < AUTO_GLIDE || i.jump_pressed { s.mode = MoveMode::Glide; s.air.open = 0.0; s.air.turn = 0.0; s.air.flare = 0.0; s.air.kick = ((-s.vel.y - CRUISE.1) * KICK).clamp(0.0, KICK_MAX) * smoothstep(KICK_FROM.0, KICK_FROM.1, -s.vel.y); } }
    else if i.jump_pressed && alt > AUTO_GLIDE + 6.0 && s.air.open > OPEN_MIN { s.mode = MoveMode::Skydive; s.air = AirState { acc: s.air.acc, ..Default::default() }; ev.push(MoveEvent::GliderClosed) }
    s.jump_buf = 0.0; let k = m.speed_mul.clamp(0.0, 1.5); let (fwd, right) = (yaw_dir(s.yaw), yaw_right(s.yaw)); let world = |v: Vec2| { let w = fwd * v.y + right * v.x; vec2(w.x, w.z) * k };
    if s.mode == MoveMode::Skydive { let (go, down) = fall_goal(mv, -s.pitch); s.air.open = 0.0; let go = world(go);
        ease(&mut s.vel.x, &mut s.air.acc.x, go.x, ANSWER.0, dt); ease(&mut s.vel.z, &mut s.air.acc.z, go.y, ANSWER.0, dt); ease(&mut s.vel.y, &mut s.air.acc.y, -down, ANSWER.1, dt) }
    else { let was = s.air.open; s.air.open += dt; if was < GRAB && s.air.open >= GRAB { ev.push(MoveEvent::GliderOpened) } glide(s, mv, alt, &world, dt) }
}

fn glide(s: &mut MoveState, mv: Vec2, alt: f32, world: &dyn Fn(Vec2) -> Vec2, dt: f32) {
    let (go, sink) = glide_goal(mv, -s.pitch); let a = &mut s.air;
    // the last metres: the faster it sinks, the earlier it rounds out
    let start = (4.0 + -s.vel.y * 0.45).clamp(4.0, 11.0); a.flare = damp(a.flare, saturate(1.25 * (1.0 - alt / start)), 14.0, dt);
    let goal = world(go) * lerp(1.0, TOUCH.0, a.flare); let mut v = vec2(s.vel.x, s.vel.z); let want = goal.length();
    let speed = v.length();
    // the way swings round to where he looks; slowly flown it simply follows
    let off = if speed > 1.0 && want > 0.5 { v.angle_to(goal) } else { 0.0 }; let free = smoothstep(1.0, 5.0, speed);
    // (`turn` counts to the left like yaw, angles in the x-z plane to the right)
    a.turn = damp(a.turn, (-off * FOLLOW).clamp(-TURN, TURN) * free, ROLL_IN, dt); if speed > 1.0 { v = Vec2::from_angle(-a.turn * dt).rotate(v) }
    // along the way: quick on the brake, slow to lose what the nose bought, brisk when it goes down; the opening canopy takes the speed of the fall away
    let over = speed - want; let w = if mv.y < -0.1 { lerp(2.0, 4.5, -mv.y) } else if over > 0.0 { lerp(5.0, 1.5, smoothstep(0.4, 0.9, a.open)) } else { 2.6 }; let hard = lerp(9.0, lerp(w, w.max(4.5), a.flare), free);
    let pull = if speed > 1.0 { let d = v / speed; let on = d * want * lerp(0.7, 1.0, 0.5 + 0.5 * off.cos()); goal.lerp(on, free * smoothstep(-0.8, 0.0, off.cos())) } else { goal }; // on its way, not sideways: the turn does that
    if want < 0.001 {
        // Release preserves inertia without adding any thrust. At cruise,
        // coast about nine metres before settling to a vertical descent.
        v *= (-lerp(2.2, 5.0, a.flare) * dt).exp();
        if v.length_squared() < 0.0004 { v = Vec2::ZERO; }
        a.acc.x = 0.;
        a.acc.z = 0.;
    } else {
        if a.open <= dt * 1.5 { a.acc.x = 0.; a.acc.z = 0.; }
        ease(&mut v.x, &mut a.acc.x, pull.x, hard, dt);
        ease(&mut v.y, &mut a.acc.z, pull.y, hard, dt);
    }
    s.vel.x = v.x; s.vel.z = v.y;
    // speed above the trim carries; a turn costs height; the canopy pulls while it opens
    let t = a.open - GRAB; // Only trade dive speed above cruise for lift. Easing off the stick
    // must not turn a partial input into free altitude.
    let lift = ((speed - want.max(CRUISE.0)).max(0.0) * LIFT).min(LIFT_MAX) * (1.0 - a.flare) * smoothstep(PULL.0, PULL.1 * 2.0, t); let turn = (a.turn / TURN).powi(2) * TURN_SINK; let pull = a.kick * (1.0 - smoothstep(PULL.0, PULL.1, t));
    let down = lerp(sink + turn - lift, TOUCH.1, a.flare) - pull; let w = lerp(3.2, 11.0, (1.0 - smoothstep(PULL.0, PULL.1, t)).max(a.flare));
    if t >= 0.0 { ease(&mut s.vel.y, &mut a.acc.y, -down, w, dt) }
}

/// He has touched down at `speed` over the ground.
pub(crate) fn landed(s: &mut MoveState, speed: f32) { s.air.out = if NEW_AIR && speed > 0.5 { (speed / RUN_OUT.0).max(speed * speed / (2.0 * RUN_OUT.1)) } else { 0.0 } }
/// The speed over the ground after one more tick of running out; `None` once it is over: a key of any kind, a drop ahead, or he stands.
pub(crate) fn run_out(s: &mut MoveState, i: &InputFrame, phys: &PhysWorld, vh: Vec2, dt: f32) -> Option<Vec2> {
    if s.air.out <= 0.0 { return None } let v = vh.length();
    let key = i.mv != Vec2::ZERO || i.jump || i.jump_pressed || i.crouch_pressed || i.fire || i.fire_pressed || i.ads || i.reload_pressed || i.use_held || i.use_pressed || i.select_slot.is_some() || i.slot_delta != 0 || i.build_toggle || i.build_piece.is_some() || i.edit_pressed;
    let edge = || { let p = s.pos + (vec3(vh.x, 0.0, vh.y) / v) * (v * dt + RADIUS + 0.15); s.pos.y - phys.ground(p.x, p.z).max(s.water_level) > LEDGE && phys.raycast(p + Vec3::Y * 0.6, -Vec3::Y, 0.6 + LEDGE, |_| false).is_none() };
    if key || !s.grounded || s.swimming || v < 0.3 || edge() { s.air.out = 0.0; return None }
    Some(vh * ((v - s.air.out * dt).max(0.0) / v))
}

/// Free fall and glider as they were: 13 m/s forward and 28 down whatever is pressed, 16 and 7 under the glider. Only behind `NEW_AIR`; goes once the new one is accepted.
fn before(s: &mut MoveState, i: &InputFrame, m: &MoveMods, mv: Vec2, alt: f32, dt: f32, ev: &mut Vec<MoveEvent>) {
    if s.mode == MoveMode::Skydive { if alt < AUTO_GLIDE || i.jump_pressed { s.mode = MoveMode::Glide; ev.push(MoveEvent::GliderOpened) } }
    else if i.jump_pressed && alt > AUTO_GLIDE + 6.0 { s.mode = MoveMode::Skydive; ev.push(MoveEvent::GliderClosed) }
    s.jump_buf = 0.0; let (fwd, right) = (yaw_dir(s.yaw), yaw_right(s.yaw)); let k = m.speed_mul.clamp(0.0, 1.5);
    let (way, down, rh, rv) = if s.mode == MoveMode::Skydive { let dive = if mv.y < -0.1 { 0.0 } else { smoothstep(0.35, 1.2, -s.pitch) }; (mv * lerp(13.0, 9.0, dive) + Vec2::Y * (dive * 7.0), lerp(28.0, 50.0, dive), 1.8, 1.3) }
        else { (vec2(mv.x * 11.0, if mv.y >= 0.0 { lerp(4.0, 16.0, mv.y) } else { lerp(4.0, -4.0, -mv.y) }).clamp_length_max(16.0), 7.0, 2.6, 4.5) };
    let goal = (fwd * way.y + right * way.x) * k - Vec3::Y * down; s.vel.x = damp(s.vel.x, goal.x, rh, dt); s.vel.z = damp(s.vel.z, goal.z, rh, dt); s.vel.y = damp(s.vel.y, goal.y, rv, dt);
}

#[cfg(test)]
#[test] fn the_old_way_still_flies() {
    for (mode, mv, over, down) in [(MoveMode::Skydive, Vec2::Y, 13.0, 28.0), (MoveMode::Glide, Vec2::Y, 16.0, 7.0), (MoveMode::Glide, Vec2::ZERO, 4.0, 7.0)] {
        let mut s = MoveState::spawn(Vec3::Y * 900.0, 0.0, mode); for _ in 0..600 { before(&mut s, &InputFrame::default(), &MoveMods::default(), mv, 500.0, 1.0 / 60.0, &mut vec![]) }
        assert!((vec2(s.vel.x, s.vel.z).length() - over).abs() < 0.1 && (s.vel.y + down).abs() < 0.1, "{mode:?}: {:?}", s.vel); }
}
