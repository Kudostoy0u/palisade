//! 60 Hz capsule controller.
use crate::probe::*;
use crate::*;
use pal_core::math::*;
use std::cell::Cell;

/// Clearance kept under the wall capsule while airborne: feet this far below a ledge still make it.
const AIR_STEP: f32 = 0.3;
/// On foot: this long in the air without landing or getting 1.5 m away, jumping included, and he is lifted out, never through anything.
const HUNG: f32 = 1.5;
/// Ground this far below the feet is stuck to when walking down stairs, ramps and crests.
const SNAP: f32 = 0.5;
/// Feet keep standing on a ledge until the centre is this far beyond it (and step onto it this early).
const FOOT_R: f32 = 0.28;
/// Radius that keeps the shins out of things a little too high to step on.
const SHIN_R: f32 = 0.30;
/// How fast somebody climbs out of a place they are caught in, metres per tick (6 m/s).
const CLIMB: f32 = 0.10;
const TERMINAL: f32 = 50.0;
/// Fastest the body may be squeezed out of something that appeared around it, metres per tick.
const EJECT: f32 = 0.13;
/// Visual step smoothing, rad/s of a critically damped spring.
const STEP_W: f32 = 18.0;
const MAX_SUB: f32 = 0.15;
const RING: [Vec2; 8] = { const D: f32 = std::f32::consts::FRAC_1_SQRT_2; [vec2(1., 0.), vec2(D, D), vec2(0., 1.), vec2(-D, D), vec2(-1., 0.), vec2(-D, -D), vec2(0., -1.), vec2(D, -D)] };

/// One buffer per nesting level: a call inside `f` must not find the buffer taken and allocate a new one every tick.
const NEST: usize = 3;
thread_local! { static SCRATCH: [Cell<Vec<Near>>; NEST] = const { [const { Cell::new(Vec::new()) }; NEST] }; static DEPTH: Cell<usize> = const { Cell::new(0) }; }
/// Run `f` with a reused broadphase buffer. Does not allocate once the buffers have grown, also when nested.
pub(crate) fn with_near<R>(phys: &PhysWorld, lo: Vec3, hi: Vec3, water: f32, f: impl FnOnce(&Near3) -> R) -> R {
    let d = DEPTH.get(); let k = d.min(NEST - 1); DEPTH.set(d + 1);
    let mut v = SCRATCH.with(|s| s[k].take()); phys.gather(lo, hi, &mut v); let r = f(&Near3 { shapes: &v, hf: &phys.hf, water, lens: false, own: None, past: [None; 3] }); SCRATCH.with(|s| s[k].set(v)); DEPTH.set(d); r
}
fn h2(v: Vec3) -> Vec2 { vec2(v.x, v.z) }
/// Climb rate of horizontal velocity `v` on a surface with normal `n`.
fn slope_rate(n: Vec3, v: Vec3) -> f32 { if n.y < WALK_COS * 0.95 { 0.0 } else { -(n.x * v.x + n.z * v.z) / n.y } }
fn clip_h(v: &mut Vec3, n: Vec2) { let d = v.x * n.x + v.z * n.y; if d < 0.0 { v.x -= n.x * d; v.z -= n.y * d } }
fn clip(v: &mut Vec3, n: Vec3) { let l = h2(n).length(); if n.y > 0.0 && l > 1e-3 { clip_h(v, h2(n) / l) } let d = v.dot(n); if d < 0.0 { *v -= n * d } }

impl Near3<'_> {
    fn body(&self, p: Vec3, lift: f32, height: f32, min: f32) -> Option<(Vec3, f32)> { self.deepest(p.x, p.z, p.y + lift, p.y + height, min, |_| true) }
    /// A ceiling too low for a body of this height standing at `y`.
    fn low(&self, x: f32, z: f32, y: f32, height: f32) -> bool { self.deepest(x, z, y + STEP_UP, y + height, 0.012, |n| n.y < -0.6).is_some() }
    /// Edge of something within FOOT_R that the centre is not over, expressed as the height it gives the centre.
    fn ledge(&self, p: Vec3, up: f32, centre: Option<&Surf>) -> Option<Surf> {
        let floor = centre.map_or(p.y - SNAP, |c| c.y + 0.08);
        if !self.shapes.iter().any(|c| c.hi.y > floor && c.lo.y <= p.y + up && c.lo.x < p.x + FOOT_R && c.hi.x > p.x - FOOT_R && c.lo.z < p.z + FOOT_R && c.hi.z > p.z - FOOT_R) { return None }
        let mut best: Option<Surf> = None;
        // eight points on a ring step over a rim or a chair back, so the nearest point of every upright thing in reach is tried as well
        let near = self.shapes.iter().filter(|c| c.hi.y > floor && c.lo.y <= p.y + up && c.lo.x < p.x + FOOT_R && c.hi.x > p.x - FOOT_R && c.lo.z < p.z + FOOT_R && c.hi.z > p.z - FOOT_R).filter_map(|c| nearest(&c.shape, p)).filter(|o| { let l = o.length_squared(); l < FOOT_R * FOOT_R && l > 1e-6 });
        for o in RING.iter().map(|d| *d * FOOT_R).chain(near) {
            let Some(mut s) = self.shape_column(p.x + o.x, p.z + o.y, p.y + up + 0.02, floor - 0.3) else { continue };
            if s.n.y < WALK_COS { continue }
            // a slope the centre already stands on explains this height: not a ledge
            // (a side face too steep to stand on explains nothing: with the top edge still within reach the feet stay on top instead of sinking down along it)
            if let Some(c) = centre { if c.n.y >= WALK_COS * 0.95 && c.y - (c.n.x * o.x + c.n.z * o.y) / c.n.y > s.y - 0.08 { continue } }
            s.y = (s.y + (s.n.x * o.x + s.n.z * o.y) / s.n.y).min(s.top);
            if s.y <= floor || s.y > p.y + up + 0.02 || best.map_or(false, |b| b.y >= s.y) { continue } best = Some(s);
        }
        best
    }
}

/// Horizontal way from `p` to the nearest point over an upright primitive, a hair inside its edge.
fn nearest(s: &Shape, p: Vec3) -> Option<Vec2> {
    match *s {
        Shape::Box { c, h, rot } if (rot * Vec3::Y).y > 0.97 => { let ax = rot * Vec3::X; let a = vec2(ax.x, ax.z).normalize_or(Vec2::X); let b = vec2(-a.y, a.x); let c = c + rot * Vec3::Y * h.y; /* the top face: a leaning back is not over its own middle */ let d = vec2(p.x - c.x, p.z - c.z); let q = vec2(d.dot(a), d.dot(b)); let e = (vec2(h.x, h.z) - 0.004).max(Vec2::ZERO); let g = q.clamp(-e, e) - q; Some(a * g.x + b * g.y) }
        Shape::Cyl { c, r, .. } => { let d = vec2(p.x - c.x, p.z - c.z); let l = d.length(); (l > r).then(|| d * ((r - 0.004).max(0.0) / l - 1.0)) }
        _ => None }
}

/// Everything one tick needs while moving.
struct Mover<'a> { w: &'a Near3<'a>, p: Vec3, v: Vec3, height: f32, grounded: bool, sup: Option<Surf>, /// remaining push allowance while being squeezed out of new geometry
    eject: Option<f32>, /// height gained by popping over an edge in the air
    pop: f32, landed: Option<f32>, steep: bool, /// highest edge he goes over without a jump
    step: f32 }
impl Mover<'_> {
    fn push(&mut self, p: &mut Vec3, d: Vec3) -> bool { let l = d.length(); if l < 1e-6 { return false } let m = match &mut self.eject { Some(b) => { let m = l.min(*b); *b -= m; m } None => l.min(0.4) }; *p += d * (m / l); m > 1e-6 }
    /// Slide out of whatever the feet column says is too steep to stand on.
    fn push_steep(&mut self, p: &mut Vec3, s: &Surf, y: f32) -> bool { let n = h2(s.n); let l = n.length().max(0.05); let d = n / l * ((s.y - y) * s.n.y / l + 0.001).min(0.3); *p += vec3(d.x, 0.0, d.y); clip_h(&mut self.v, n / l); true }

    /// Room to be on a surface at height `y`? Ducks when only a crouched body fits. False: not a place to stand, however reachable it looks.
    fn admit(&mut self, p: Vec3, y: f32) -> bool {
        if !self.w.low(p.x, p.z, y, self.height) { return true }
        if self.height > CROUCH_HEIGHT && !self.w.low(p.x, p.z, y, CROUCH_HEIGHT) { self.height = CROUCH_HEIGHT; return true } false
    }

    fn ground(&mut self, dt: f32) {
        let prev = self.p; let mut p = prev + vec3(self.v.x, 0.0, self.v.z) * dt; let was = self.sup; let mut sup = None;
        for _ in 0..8 {
            p.y = prev.y; sup = None;
            let c = self.w.column(p.x, p.z, prev.y + self.step + 0.02, prev.y - SNAP);
            if let Some(s) = &c { if self.w.walkable(s, prev.y) { sup = c } else if s.y > prev.y + 0.004 && self.push_steep(&mut p, s, prev.y) { continue } }
            if let Some(l) = self.w.ledge(p, self.step, sup.as_ref()) { sup = Some(l) }
            if let Some(s) = &sup { p.y = s.y }
            let lift = if sup.is_some() { self.step } else { AIR_STEP };
            let body = self.w.deepest(p.x, p.z, p.y + lift, p.y + self.height, 0.0005, |n| n.y < 0.95); let shins = if sup.is_some() && self.eject.is_none() { self.w.shins(p.x, p.z, p.y, SHIN_R) } else { None };
            let Some((n, d)) = (match (body, shins) { (Some(a), Some(b)) => Some(if b.1 > a.1 { b } else { a }), (a, b) => a.or(b) }) else { break };
            let l = h2(n).length();
            let (dir, dist) = if l > 0.2 { (h2(n) / l, d / l) } else {
                // flat ceiling: back down the slope that carried us up into it
                let g = sup.or(was).map_or(Vec3::Y, |s| s.n); let gl = h2(g).length(); if d < 0.01 { break }
                if gl > 0.05 { (h2(g) / gl, d * g.y / gl) } else { break } };
            clip_h(&mut self.v, dir); if !self.push(&mut p, vec3(dir.x, 0.0, dir.y) * (dist + 0.0002)) { break }
        }
        // Wedged into a corner or under something: try each axis alone, else stay put. Never end deeper than we began.
        if self.eject.is_none() { let pen = |w: &Near3, q: Vec3, l: f32| w.body(q, l, self.height, 0.02).map_or(0.0, |c| c.1); let now = pen(self.w, p, if sup.is_some() { self.step } else { AIR_STEP });
            if now > 0.02 && now > pen(self.w, prev, self.step) + 0.002 {
                let mut ok = None;
                for q in [vec3(p.x, prev.y, prev.z), vec3(prev.x, prev.y, p.z)] { if let Some(s) = self.w.column(q.x, q.z, prev.y + self.step + 0.02, prev.y - SNAP) { if self.w.walkable(&s, prev.y) { let q = vec3(q.x, s.y, q.z); if pen(self.w, q, self.step) == 0.0 { ok = Some((q, s)); break } } } }
                if let Some((q, s)) = ok { p = q; sup = Some(s) } else { p = prev; sup = was }
                let moved = (p - prev) / dt; self.v.x = moved.x.clamp(-self.v.x.abs(), self.v.x.abs()); self.v.z = moved.z.clamp(-self.v.z.abs(), self.v.z.abs());
            } }
        self.p = p; self.grounded = sup.is_some(); self.sup = sup;
        self.v.y = match &sup { Some(s) => slope_rate(s.n, self.v), None => self.v.y.min(0.0) };
    }

    fn air(&mut self, dt: f32, g: f32) {
        let prev = self.p; let mut p = prev + self.v * dt - Vec3::Y * (0.5 * g * dt * dt); self.v.y -= g * dt; if self.v.y < -TERMINAL { self.v.y = self.v.y.max(-TERMINAL) }
        self.steep = false; let mut barred = false;
        for _ in 0..8 {
            if let Some(s) = self.w.column(p.x, p.z, p.y.max(prev.y - 0.02) + AIR_STEP, p.y) {
                if self.w.walkable(&s, p.y) {
                    // a gap too low even to crouch in is a wall: stay in front of it
                    if s.y > p.y + 0.004 && s.on != Some(Owner::Terrain) && !self.admit(p, s.y) { if barred { break } barred = true; p.x = prev.x; p.z = prev.z; self.v.x = 0.0; self.v.z = 0.0; continue }
                    let into = s.n.y >= WALK_COS && self.v.dot(s.n) <= 0.0 || self.v.y <= 0.0;
                    let up = s.y - p.y; if up > (prev.y - p.y).max(0.0) + 0.05 && !s.swim { self.pop += up } p.y = s.y;
                    if into { self.landed = Some(-self.v.y); self.grounded = true; self.sup = Some(s) }
                } else if s.y > p.y + 0.0005 { self.steep = true; let y = p.y; self.push_steep(&mut p, &s, y); clip(&mut self.v, s.n); continue }
            }
            if !self.grounded && self.v.y <= 0.0 { if let Some(s) = self.w.ledge(vec3(p.x, p.y, p.z), 0.0_f32.max(prev.y - p.y + 0.02), None) { if s.y >= p.y && self.admit(p, s.y) { p.y = s.y; self.landed = Some(-self.v.y); self.grounded = true; self.sup = Some(s) } } }
            let lift = if self.grounded { STEP_UP } else { AIR_STEP };
            let Some((n, d)) = self.w.body(p, lift, self.height, 0.0005) else { break };
            if n.y > 0.3 && n.y < WALK_COS { self.steep = true }
            let v0 = self.v.y; clip(&mut self.v, n); if n.y > 0.0 && v0 > 0.0 { self.v.y = self.v.y.min(v0) }
            // grounded this substep: stay on the surface, move out sideways only
            let l = h2(n).length(); if self.grounded && n.y < -0.6 && l <= 0.2 { break } let out = if self.grounded && l > 0.2 { vec3(n.x, 0.0, n.z) * (d / (l * l)) } else { n * d };
            if !self.push(&mut p, out * 1.0005) { break }
        }
        if self.eject.is_none() { let pen = |q: Vec3, g: bool| self.w.body(q, if g { STEP_UP } else { AIR_STEP }, self.height, 0.03).map_or(0.0, |c| c.1); let now = pen(p, self.grounded);
            if now > 0.03 && now > pen(prev, false) + 0.002 { p = prev; self.v *= vec3(0.0, 1.0, 0.0); if self.v.y > 0.0 { self.v.y = 0.0 } self.grounded = false; self.landed = None; self.sup = None } }
        self.p = p; if self.grounded { self.v.y = self.sup.map_or(0.0, |s| slope_rate(s.n, self.v)) }
    }
    fn run(&mut self, dt: f32, g: f32) {
        let n = ((self.v.abs().max_element().max(self.v.length() * 0.7) + g * dt) * dt / MAX_SUB).ceil().clamp(1.0, 12.0); let h = dt / n;
        for _ in 0..n as i32 { if self.grounded { self.ground(h) } else { self.air(h, g) } }
    }
}

/// Speed the actor may reach with this input right now (before wading penalties).
fn top_speed(s: &MoveState, mv: Vec2, m: &MoveMods) -> f32 {
    let l = mv.length(); if l < 1e-3 { return 0.0 } let d = mv / l;
    let base = if s.crouch { CROUCH } else if s.sprinting { SPRINT } else { RUN };
    let dir = if d.y < 0.0 { lerp(0.95, 0.9, -d.y) } else { lerp(0.95, 1.0, d.y) };
    base * if s.sprinting { 1.0 } else { dir } * lerp(1.0, 0.75, saturate(m.ads)) * m.speed_mul.max(0.0) * l.min(1.0)
}
fn water_drag(s: &MoveState, bottom: f32) -> f32 { if s.swimming || s.wet.hop { remap(s.water_level - bottom, SWIM_DEPTH, 6.0, 0.6, 0.42) } else { remap(s.wade, 0.35, SWIM_DEPTH, 1.0, 0.6) } }
/// Closed-form step of a critically damped spring to 0 whose damper moves at `u`.
fn spring0(x: &mut f32, v: &mut f32, u: f32, w: f32, dt: f32) { let c = 2.0 * u / w; let f = *x - c; let k = *v + w * f; let e = (-w * dt).exp(); *x = c + (f + k * dt) * e; *v = (*v - w * k * dt) * e }

/// Advance one 60 Hz tick.
pub fn step(s: &mut MoveState, i: &InputFrame, phys: &PhysWorld, m: &MoveMods, dt: f32, ev: &mut Vec<MoveEvent>) {
    swim::begin(s); if i.yaw.is_finite() { s.yaw = i.yaw } if i.pitch.is_finite() { s.pitch = i.pitch.clamp(-1.55, 1.55) }
    if s.mode == MoveMode::Transport { s.on_ladder = false; s.grounded = false; s.on = None; s.air_time = 0.0; s.fall_from = s.pos.y; s.step_offset = 0.0; s.step_vel = 0.0; s.sprinting = false; s.crouch = false; slide::end(s, ev); return }
    if !(s.pos.is_finite() && s.vel.is_finite()) { s.vel = Vec3::ZERO; if !s.pos.is_finite() { s.pos = vec3(0.0, phys.ground(0.0, 0.0).max(0.0), 0.0) } }
    s.vel = s.vel.clamp_length_max(80.0);
    let by = std::mem::take(&mut s.floor_by); s.floor_turn = 0.0; let by = if by.is_finite() && s.grounded && s.mode == MoveMode::Ground { by.clamp_length_max(1.0) } else { Vec3::ZERO }; s.floor_v = if dt > 1e-6 { h2(by) / dt } else { Vec2::ZERO };
    let reach = s.vel.abs() * dt + by.abs() + vec3(RADIUS + 0.45, 0.0, RADIUS + 0.45);
    let lo = s.pos - vec3(reach.x, SNAP + 0.1 + reach.y + 0.5, reach.z); let hi = s.pos + vec3(reach.x, HEIGHT + reach.y + 0.6, reach.z);
    let prev = s.pos;
    with_near(phys, lo, hi, s.water_level, |w| {
        // the floor takes him along, unless something stands in the way: then it slides through under his feet
        if by != Vec3::ZERO { let to = s.pos + by; let into = |p: Vec3| w.body(p, STEP_UP, s.height(), 0.01).map_or(0.0, |x| x.1); if into(to) <= into(s.pos) + 0.002 { s.pos = to } else { s.pos.y = to.y; s.floor_v = Vec2::ZERO } }
        advance(s, i, phys, w, m, dt, ev) });
    if !(s.pos.is_finite() && s.vel.is_finite()) { s.pos = prev; s.vel = Vec3::ZERO }
    s.armed_for = if s.armed && s.mode == MoveMode::Ground { (s.armed_for + dt).min(9.0) } else { 0.0 }; s.wide = (s.wide + if s.armed_for > 0.5 { dt / 0.4 } else { -dt / 0.2 }).clamp(0.0, 1.0);
    let goal = if s.mode != MoveMode::Ground || s.swimming { 0.0 } else if s.slide > 0.0 || s.slide_rest > 0.0 { slide::lift(s, phys) } else if s.see_over { crate::camera::over_crop(s.crop, s.crouch) } else { 0.0 }; if !s.raised.is_finite() { s.raised = 0.0 }
    let to = damp(s.raised, goal, 14.0, dt) - s.raised; let most = if s.slide > 0.0 || s.slide_rest > 0.0 { slide::LIFT_RATE } else { 3.2 }; s.raised += to.clamp(-3.2 * dt, most * dt); if goal == 0.0 && s.raised < 0.002 { s.raised = 0.0 }
    swim::settle(s, phys, dt)
}

fn advance(s: &mut MoveState, i: &InputFrame, phys: &PhysWorld, w: &Near3, m: &MoveMods, dt: f32, ev: &mut Vec<MoveEvent>) {
    if ladder::climb(s, i, w, m, dt, ev) { return }
    let carried = std::mem::take(&mut s.carried); let dead = s.mode == MoveMode::Dead; let flying = matches!(s.mode, MoveMode::Skydive | MoveMode::Glide);
    let mv = if dead || !i.mv.is_finite() { Vec2::ZERO } else { i.mv.clamp_length_max(1.0) };
    let wish = yaw_right(s.yaw) * mv.x + yaw_dir(s.yaw) * mv.y; let y0 = s.pos.y; let (g0, r0) = (s.grounded, s.vel.y); let mut lifted = 0.0;
    if flying { s.crouch = false; s.auto_crouch = false; s.sprinting = false }
    // ---- geometry that appeared around us (somebody built here)
    let mut eject = None;
    if !dead { if let Some(up) = embedded(w, s) { s.pos.y += up; lifted = up; s.vel.y = 0.0; if !flying { s.grounded = true } }
        if let Some((n, d)) = w.body(s.pos, STEP_UP, s.height(), 0.1) { eject = Some(EJECT + h2(s.vel).length() * dt); if n.y < -0.9 && !s.crouch && d < HEIGHT - CROUCH_HEIGHT + 0.05 { s.crouch = true; s.auto_crouch = true } } }
    if !dead && !flying { let y = s.pos.y; if s.freeing.is_none() { let hung = s.air.rest_for > HUNG; if free_if_caught(s, phys, mv.length() > 0.3 || i.jump_pressed, hung) || hung { s.air.rest_for = HUNG - 0.4 } }
        if let Some(to) = s.freeing { // climb first, then glide sideways, along the way `free_if_caught` found clear
            if s.air.straight { s.pos = straight_step(w.hf, s.pos, to); if s.pos == to { s.freeing = None } s.step_offset = (s.step_offset - (s.pos.y - y)).clamp(-2.6, 0.7); spring0(&mut s.step_offset, &mut s.step_vel, 0.0, STEP_W, dt); s.vel = Vec3::ZERO; s.grounded = true; s.fall_from = to.y; s.air_time = 0.0; s.moved = 1.0; return }
            if to.y - s.pos.y > CLIMB { s.pos.y += CLIMB; spring0(&mut s.step_offset, &mut s.step_vel, 0.0, STEP_W, dt); s.vel = Vec3::ZERO; s.grounded = true; s.fall_from = to.y; s.air_time = 0.0; s.moved = 1.0; return }
            let d = h2(to - s.pos); let l = d.length(); let k = if l > EJECT { EJECT / l } else { s.freeing = None; 1.0 }; let (x, z) = (s.pos.x + d.x * k, s.pos.z + d.y * k); s.pos = vec3(x, to.y.max(terrain(w.hf, x, z).0), z); s.step_offset = (s.step_offset - (s.pos.y - y)).clamp(-2.6, 0.7); spring0(&mut s.step_offset, &mut s.step_vel, 0.0, STEP_W, dt);
            s.vel = Vec3::ZERO; s.grounded = true; s.fall_from = to.y; s.air_time = 0.0; s.moved = 1.0; if i.jump_pressed { s.jump_buf = JUMP_BUFFER } return } } else { s.freeing = None; s.caught = 0 }
    let from = s.pos;
    // ---- stance
    let can_stand = |s: &MoveState| !s.crouch || w.body(s.pos, STEP_UP, HEIGHT, 0.01).is_none();
    let sprint_wish = i.sprint && m.can_sprint && m.ads < 0.3 && mv.y > 0.1 && mv.y >= 0.6 * mv.length() && !flying && !dead;
    if flying || dead { slide::end(s, ev) }
    if !flying && !dead && !slide::stance(s, i, sprint_wish, dt, ev) {
        if i.crouch_pressed { if !s.crouch { s.crouch = true; s.auto_crouch = false } else if can_stand(s) { s.crouch = false; s.auto_crouch = false } else { s.auto_crouch = !s.auto_crouch } }
        else if s.crouch && (s.auto_crouch || sprint_wish || s.swimming) && can_stand(s) { s.crouch = false; s.auto_crouch = false }
    }
    s.sprinting = sprint_wish && !s.crouch;
    // ---- jump
    if i.jump_pressed && !dead { s.jump_buf = JUMP_BUFFER } else { s.jump_buf = (s.jump_buf - dt).max(0.0) }
    if s.grounded { s.coyote = COYOTE } else { s.coyote = (s.coyote - dt).max(0.0) }
    let mut jumped = false;
    let ask = !flying && s.jump_buf > 0.0 && s.coyote > 0.0 && can_stand(s);
    if let Some(up) = if !ask { None } else if s.swimming { swim::leap(s, phys, wish, dt) } else { Some(JUMP_APEX) } { if s.slide > 0.0 { slide::end(s, ev); let v = h2(s.vel).clamp_length_max(SPRINT); s.vel.x = v.x; s.vel.z = v.y } s.crouch = false; s.auto_crouch = false; s.jump_buf = 0.0; s.coyote = 0.0; s.grounded = false; s.wet.hop = s.swimming; s.vel.y = (2.0 * GRAVITY * up).sqrt(); s.air_time = 0.0; s.fall_from = s.pos.y; s.swimming = false; jumped = true; let v = s.floor_v; s.vel.x += v.x; s.vel.z += v.y; ev.push(MoveEvent::Jumped) }
    // ---- horizontal velocity
    let mut gravity = GRAVITY; let mut vh = h2(s.vel);
    if flying { gravity = 0.0; air::fly(s, i, phys, m, mv, dt, ev) } else {
        let bottom = phys.ground(s.pos.x, s.pos.z); let top = top_speed(s, mv, m) * water_drag(s, bottom); let dir = h2(wish).normalize_or_zero(); let full = if s.crouch { CROUCH } else if s.sprinting { SPRINT } else { RUN };
        if s.swimming { vh = swim::thrust(s, vh, dir, top * 1.23, dt) }
        else if s.slide > 0.0 { vh = slide::drive(s, vh, h2(wish), m.slick, dt) }
        else if s.wet.hop { vh = swim::drift(s, w, vh, dir, top, full, dt) }
        else if s.grounded || s.wedged > 0.1 {
            if let Some(v) = air::run_out(s, i, phys, vh, dt) { vh = v } else if top < 1e-3 { let l = vh.length(); vh = if l > 1e-4 { vh * ((l - (l * 18.0 + 30.0) * dt).max(0.0) / l) } else { Vec2::ZERO } }
            else { let d = dir * top - vh; let l = d.length(); let x = saturate(1.0 - l / top); let turn = if vh.dot(dir) < 0.0 { 1.6 } else { 1.0 }; let r = full.max(top) * 10.0 * (1.4 - 0.7 * x) * turn * dt; vh = if l <= r { dir * top } else { vh + d * (r / l) } }
        } else if top > 1e-3 {
            // steer freely, keep momentum already earned, never gain beyond it
            let cur = vh.length(); let keep = top.max(cur.min(SPRINT * 1.05) * saturate(vh.normalize_or_zero().dot(dir))); let d = dir * keep - vh; let l = d.length(); let r = full * 6.0 * dt; vh = if l <= r { dir * keep } else { vh + d * (r / l) }; vh = vh.clamp_length_max(cur.max(top));
        } else { let l = vh.length(); vh *= if l > 1e-4 { (l - 5.0 * dt).max(0.0) / l } else { 0.0 } }
        // Air steering must not cancel gravity on a cliff. Keep the component
        // earned down the fall line, allowing steering across the face.
        if s.sliding && !jumped && !s.grounded && s.pos.y - bottom < 0.05 {
            let n = terrain(w.hf, s.pos.x, s.pos.z).1;
            if n.y < TERRAIN_COS {
                let down = h2(n).normalize_or_zero();
                let keep = h2(s.vel).dot(down).max(0.);
                vh += down * (keep - vh.dot(down)).max(0.);
            }
        }
        s.vel.x = vh.x; s.vel.z = vh.y;
    }
    // ---- move
    let mut mo = Mover { w, p: s.pos, v: s.vel, height: s.height(), grounded: s.grounded, sup: s.grounded.then_some(Surf { y: s.pos.y, n: s.ground_nrm, on: s.on, top: s.pos.y, swim: s.swimming }), eject, pop: 0.0, landed: None, steep: false, step: if s.slide > 0.0 { slide::STEP } else { STEP_UP } };
    mo.run(dt, gravity);
    // geometry that appeared around us may ask for a big sideways correction: spread it over a few ticks
    let d = h2(mo.p - s.pos); let most = h2(s.vel).length() * dt + EJECT; let l = d.length(); if l > most { let k = most / l; mo.p.x = s.pos.x + d.x * k; mo.p.z = s.pos.z + d.y * k }
    s.pos = mo.p; s.vel = mo.v; s.grounded = mo.grounded; if mo.height < s.height() { s.crouch = true; s.auto_crouch = true }
    // sliding down something too steep: lose height at a bounded speed and without storing up a lethal fall
    s.sliding = mo.steep && !s.grounded && !flying && !s.swimming;
    if mo.steep && !s.grounded && !flying { s.vel = s.vel.clamp_length_max(13.0); s.fall_from = s.pos.y + s.vel.y * s.vel.y / (2.0 * GRAVITY) }
    let e = WORLD_HALF - 2.0; for a in [0, 2] { if s.pos[a].abs() > e { s.pos[a] = s.pos[a].clamp(-e, e); if s.vel[a] * s.pos[a] > 0.0 { s.vel[a] = 0.0 } } }
    if s.pos.y > m.max_y { s.pos.y = m.max_y; s.vel.y = s.vel.y.min(0.0) }
    let g = phys.ground(s.pos.x, s.pos.z); if s.pos.y < g { s.pos.y = g }
    let sup = if s.grounded { mo.sup } else { None }; s.moved = s.pos.distance(from);
    s.ground_nrm = sup.map_or(Vec3::Y, |s| if s.n.y < WALK_COS * 0.95 { Vec3::Y } else { s.n }); s.on = sup.and_then(|s| s.on); s.swimming = swim::afloat(s, sup.map_or(false, |s| s.swim)); s.wade = (s.water_level - s.pos.y).max(0.0);
    // jammed between steep things: not falling although airborne. Allow walking and jumping out.
    if !s.grounded && !flying && !jumped && !carried && s.vel.y <= 0.5 && (s.pos.y - y0).abs() < 0.006 { s.wedged += dt } else { s.wedged = 0.0 }
    if s.wedged > 0.1 { s.coyote = COYOTE; s.vel.y = s.vel.y.max(-1.0); s.fall_from = s.pos.y }
    // a glider caught on a ledge, a mast or between two crowns, or in a gap too narrow to stand in: a third of a second without losing height folds it, then the rules on foot get him out
    // nobody hangs under a glider: it folds as soon as he stands still in the air, and whatever he touches when for a second he has come neither on nor down
    let away = s.pos - s.air.rest; let near = if flying { away.y.abs() < 0.3 && h2(away).length_squared() < 1.0 } else { away.length_squared() < 1.5 * 1.5 };
    if near && !s.grounded && !carried && !dead && !s.swimming { s.air.rest_for += dt } else { s.air.rest = s.pos; s.air.rest_for = 0.0 }
    let still = flying && !s.grounded && !carried && (s.pos.y - y0).abs() < 0.006;
    if still || flying && s.air.rest_for > 1.0 { s.air.stuck += dt; if s.air.stuck > 0.3 || s.air.rest_for > 1.0 { s.mode = MoveMode::Ground; s.air = AirState::default(); s.fall_from = s.pos.y; ev.push(MoveEvent::GliderClosed) } } else { s.air.stuck = 0.0 }
    // ---- landing, air bookkeeping
    if let (Some(speed), true) = (mo.landed, s.grounded) {
        if flying { s.mode = MoveMode::Ground; ev.push(MoveEvent::GliderClosed); ev.push(MoveEvent::Landed { speed, fall_height: 0.0 }); let v = h2(s.vel).clamp_length_max(SPRINT); s.vel.x = v.x; s.vel.z = v.y; s.crouch = false; air::landed(s, v.length()) }
        else if s.air_time > 0.1 || speed > 2.5 { ev.push(MoveEvent::Landed { speed, fall_height: if s.swimming { 0.0 } else { (s.fall_from - s.pos.y).max(0.0) } }) }
    }
    if s.grounded { s.air_time = 0.0; s.fall_from = s.pos.y } else { s.air_time += dt; if g0 && !jumped { s.fall_from = y0.max(s.pos.y) } s.fall_from = s.fall_from.max(s.pos.y) }
    // ---- visual height: continuous position AND velocity across steps, kinks and lifts
    s.step_offset -= lifted + mo.pop;
    if s.grounded && g0 && !jumped { let r1 = s.vel.y; let dy = s.pos.y - y0 - lifted; s.step_offset -= dy - r1 * dt; s.step_vel += r0 - r1; s.climb = damp(s.climb, dy / dt - (r0 + r1) * 0.5, 12.0, dt) } else { s.climb = 0.0 }
    // `climb`: average rise rate made of discrete steps, so long stairs do not build up lag
    let u = s.climb.clamp(-6.0, 6.0); spring0(&mut s.step_offset, &mut s.step_vel, u, STEP_W, dt); s.step_offset = s.step_offset.clamp(-2.6, 0.7);
    if !s.grounded { s.step_vel *= 0.9 }
    if s.step_offset.abs() < 1e-4 && s.step_vel.abs() < 1e-3 { s.step_offset = 0.0; s.step_vel = 0.0 }
    slide::settle(s, dt, ev);
    // ---- footsteps
    let sp = h2(s.vel).length();
    if s.grounded && !s.swimming && s.slide <= 0.0 && sp > 0.6 { let (len, loud) = if s.crouch { (1.35, 0.15) } else if s.sprinting { (2.45, 1.0) } else if m.ads > 0.5 { (1.8, 0.35) } else { (2.0, 0.6) };
        s.stride += sp * dt / len; if s.stride >= 1.0 { s.stride = s.stride.fract(); ev.push(MoveEvent::Footstep { loud }) } } else if s.grounded { s.stride = 0.6 }
}

/// If a build piece or something dropped from the sky now crosses the body's axis and has a top one can stand on, how far to rise to be on it.
fn embedded(w: &Near3, s: &MoveState) -> Option<f32> {
    let (x, z, f) = (s.pos.x, s.pos.z, s.pos.y); let mut top = f;
    for c in w.shapes {
        if x < c.lo.x || x > c.hi.x || z < c.lo.z || z > c.hi.z || c.hi.y <= f + STEP_UP + 0.02 || c.lo.y >= f + s.height() - 0.1 { continue }
        if !matches!(c.owner, Owner::Piece(_) | Owner::Prop(_)) { continue }
        let h = c.hi.y - c.lo.y + 0.04; let (Some((t, n)), Some((b, _))) = (ray_shape(&c.shape, vec3(x, c.hi.y + 0.02, z), -Vec3::Y, h), ray_shape(&c.shape, vec3(x, c.lo.y - 0.02, z), Vec3::Y, h)) else { continue };
        let (yt, yb) = (c.hi.y + 0.02 - t, c.lo.y - 0.02 + b); if n.y >= WALK_COS && yt > f + STEP_UP + 0.02 && yb < f + s.height() - 0.1 { top = top.max(yt) }
    }
    let up = top - f; if up <= 0.0 || up > 2.4 { return None }
    w.body(vec3(x, top, z), STEP_UP, s.height(), 0.06).is_none().then_some(up)
}

/// One tick of the straight way out of a place where somebody hung: towards `to`, but never under the ground. Where the ground rises faster than he climbs, he goes up first.
fn straight_step(hf: &HeightField, at: Vec3, to: Vec3) -> Vec3 {
    let d = to - at; let l = d.length(); if l <= EJECT { return to }
    let next = at + d * (EJECT / l); let floor = terrain(hf, next.x, next.z).0; if floor > at.y + CLIMB { at + Vec3::Y * CLIMB } else { next.with_y(next.y.max(floor)) }
}

/// Something was built around the actor and the gentle ways out (rising onto it, being squeezed sideways) got nowhere: they overlap it, or fit so tightly
/// under it that no step in any direction is possible. Put them on the nearest free side: underneath where there is room to stand and move, else on top.
/// Only what caught them may be passed through, so this never leads out of a closed box. Returns true if the actor was moved.
/// `hung`: he hangs in the air between things of the world (a steep roof and a wall) and gets nowhere: the nearest place to stand, a little farther out but not as high.
fn free_if_caught(s: &mut MoveState, phys: &PhysWorld, wants: bool, hung: bool) -> bool {
    let r = RADIUS + 0.4;
    let overlap = with_near(phys, s.pos - vec3(r, 0.1, r), s.pos + vec3(r, HEIGHT + 0.1, r), s.water_level, |w| w.body(s.pos, STEP_UP, s.height(), 0.02).map_or(0.0, |c| c.1));
    let held = overlap > 0.0 && overlap > s.overlap - 0.004 || wants && s.moved < 0.002; s.overlap = overlap; if !hung { if !held { s.caught = 0; return false } s.caught = s.caught.saturating_add(1); if s.caught < 6 { return false }
    // retry a few times a second while nothing helps (truly walled in)
    if s.caught > 6 { if s.caught > 25 { s.caught = 5 } return false } }
    let sizes: &[(f32, f32)] = if hung { &[(2.4, 2.6), (5.0, 4.4)] } else { &[(1.6, 4.4)] };
    sizes.iter().any(|&(reach, rise)| with_near(phys, s.pos - vec3(reach + r, 1.5, reach + r), s.pos + vec3(reach + r, rise + HEIGHT + 0.5, reach + r), s.water_level, |w| {
        let fits = |p: Vec3, h: f32| w.body(p, STEP_UP, h, 0.012).is_none();
        // room to take a step somewhere
        let roomy = |p: Vec3, h: f32| RING.iter().any(|d| { let (x, z) = (p.x + d.x * 0.35, p.z + d.y * 0.35); let y = match w.column(x, z, p.y + STEP_UP, p.y - SNAP) { Some(q) if w.walkable(&q, p.y) => q.y, Some(_) => return false, None => p.y }; fits(vec3(x, y, z), h) });
        if !hung && overlap == 0.0 && roomy(s.pos, s.height()) { return false }
        // what caught us: anything overlapped, or hanging right over the head
        let (a, b) = (s.pos + Vec3::Y * (STEP_UP + RADIUS), s.pos + Vec3::Y * (s.height() - RADIUS)); let mut by = [Owner::Terrain; 12]; let mut nb = 0; let solid = |o: &Owner| matches!(o, Owner::Piece(_)); // the world was there first: it never lets anybody through
        for c in w.shapes { if let Some((n, d)) = capsule_shape(&c.shape, a, b, RADIUS + 0.35) { if (d > 0.35 + 0.012 || n.y < -0.3 && n.y > -0.99) && solid(&c.owner) && nb < by.len() && !by[..nb].contains(&c.owner) { by[nb] = c.owner; nb += 1 } } } let by = &by[..nb];
        let clear = |a: Vec3, b: Vec3| { let d = b - a; let l = d.length(); l < 1e-3 || [(a, d / l), (b, -d / l)].iter().all(|(o, d)| !w.shapes.iter().any(|c| !by.contains(&c.owner) && ray_shape(&c.shape, *o, *d, l).is_some())) };
        // somebody who hangs takes his whole body along: from the first step on nothing of the world may reach into it on the way
        let free = |p: Vec3| p.distance_squared(s.pos) <= 0.3 * 0.3 || w.body(p, STEP_UP, CROUCH_HEIGHT, 0.1).is_none();
        let body = |a: Vec3, b: Vec3| { let n = ((b - a).length() / 0.2).ceil() as i32; nb > 0 || (0..=n).map(|k| a.lerp(b, k as f32 / n.max(1) as f32)).all(|p| free(p.with_y(p.y.max(terrain(w.hf, p.x, p.z).0)))) };
        // the straight way is tried with the very steps he will take
        let direct = |to: Vec3| { let mut p = s.pos; for _ in 0..90 { p = straight_step(w.hf, p, to); if !free(p) { return false } if p == to { return true } } false };
        let mut best: Option<(f32, Vec3, bool, bool)> = None;
        for ring in 0..=8 { let q = ring as f32 / 8.0 * reach; for d in &RING[..if ring == 0 { 1 } else { 8 }] {
            let (x, z) = (s.pos.x + d.x * q, s.pos.z + d.y * q); let mut from = s.pos.y + rise;
            // every floor of this column, top down
            for _ in 0..8 { let Some(f) = w.column(x, z, from, s.pos.y - 1.2) else { break }; from = f.y - 0.05; if !w.walkable(&f, f.y - STEP_UP) || f.n.y < WALK_COS { if f.on == Some(Owner::Terrain) { break } continue }
                let p = vec3(x, f.y, z); let dy = p.y - s.pos.y;
                for crouch in [false, true] { let h = if crouch { CROUCH_HEIGHT } else { HEIGHT }; let cost = q * 2.0 + dy.abs() + if crouch { 6.0 } else { 0.0 } + if dy > STEP_UP { 1.0 } else { 0.0 };
                    if best.map_or(false, |b| b.0 <= cost) || !fits(p, h) || !roomy(p, h) { continue }
                    let up = vec3(s.pos.x, p.y + 0.9, s.pos.z); let mid = up - Vec3::Y * 0.9; let over = clear(s.pos + Vec3::Y * 0.9, up) && clear(up, p + Vec3::Y * 0.9) && (!hung || dy > -0.1 && body(s.pos, mid) && body(mid, p));
                    let straight = !over && hung && clear(s.pos + Vec3::Y * 0.9, p + Vec3::Y * 0.9) && direct(p); if over || straight { best = Some((cost, p, crouch, straight)) } break }
                if f.on == Some(Owner::Terrain) { break } } } }
        let Some((_, p, crouch, straight)) = best else { return false }; s.freeing = Some(p); s.air.straight = straight; s.crouch = crouch; s.auto_crouch = crouch; s.caught = 0; s.overlap = 0.0; true }))
}

