//! Physics of one vehicle: a rigid body on four sprung wheels, or a hull on water. Forgiving on purpose: tyres hold like rails until they let go,
//! a slide can be steered, the lever that would tip the body is shortened (`Spec::tip`), and in the air it finds its feet again.
//! Everything works on a list of nearby shapes gathered once per tick. No time, no luck, no maps: same inputs, same path.
use crate::tune::{grip_of, spec, Spec, Wheel, GRAVITY};
use pal_core::{math::*, phys::*, *};

/// No vehicle is ever faster than this, whatever pushes it.
pub const MAX_SPEED: f32 = 45.0;
/// Longest way per sub-step: well below the smallest ball of `Spec::balls`, so nothing thin is skipped.
const STRIDE: f32 = 0.09;
/// Air drag as a share of the drive at top speed. The rest is in hand for hills.
const DRAG: f32 = 0.35;
/// How hard the governor pulls the last metres per second together, 1/s.
const GOVERN: f32 = 4.0;
/// Slowing down with the foot off, m/s2.
const COAST: f32 = 1.5;

/// What the driver wants, after all rules: -1..1 each; `steer` + = left.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Pedals { pub boost: bool, pub gas: f32, pub steer: f32, pub hand: bool, pub horn: bool, /// jump held: turns a flipped vehicle over
    pub lift: bool }

/// `pos` = centre of mass, `ang` = world axis times rad/s.
#[derive(Clone, Copy, Debug)]
pub struct Body { pub pos: Vec3, pub rot: Quat, pub vel: Vec3, pub ang: Vec3, pub com: Vec3, im: f32, ii: Vec3 }
impl Default for Body { fn default() -> Self { Body { pos: Vec3::ZERO, rot: Quat::IDENTITY, vel: Vec3::ZERO, ang: Vec3::ZERO, com: Vec3::ZERO, im: 1.0, ii: Vec3::ONE } } }
impl Body {
    /// `origin` = model origin (on the ground, in the middle).
    pub fn new(s: &Spec, origin: Vec3, rot: Quat) -> Body {
        let q = s.size * s.size; let i = vec3(q.y + q.z, q.x + q.z, q.x + q.y) * s.mass / 12.0;
        Body { pos: origin + rot * s.com, rot, com: s.com, im: 1.0 / s.mass, ii: i.recip(), ..Default::default() }
    }
    pub fn at(&self, model: Vec3) -> Vec3 { self.pos + self.rot * (model - self.com) }
    pub fn origin(&self) -> Vec3 { self.at(Vec3::ZERO) }
    pub fn up(&self) -> Vec3 { self.rot * Vec3::Y }
    pub fn fwd(&self) -> Vec3 { self.rot * Vec3::NEG_Z }
    pub fn yaw(&self) -> f32 { let f = self.fwd(); if f.y.abs() < 0.98 { dir_to_yaw_pitch(f).0 } else { dir_to_yaw_pitch(self.up() * -f.y.signum()).0 } }
    pub fn vel_at(&self, p: Vec3) -> Vec3 { self.vel + self.ang.cross(p - self.pos) }
    fn turn(&self, l: Vec3) -> Vec3 { self.rot * (self.ii * (self.rot.inverse() * l)) }
    pub fn push(&mut self, p: Vec3, j: Vec3) { self.vel += j * self.im; self.ang += self.turn((p - self.pos).cross(j)) }
    /// Lifted `up` metres out of something: speed pays for the height, so that no energy comes from nowhere.
    pub(crate) fn pay(&mut self, up: f32) { let e = self.vel.length_squared(); if up > 0.0 && e > 1e-4 { self.vel *= ((e - 2.0 * GRAVITY * up).max(0.0) / e).sqrt() } }
    /// 1 / mass felt at `p` along `n`.
    pub fn give(&self, p: Vec3, n: Vec3) -> f32 { let r = p - self.pos; self.im + n.dot(self.turn(r.cross(n)).cross(r)) }
    pub fn mass(&self) -> f32 { 1.0 / self.im }
    pub fn sane(&self) -> bool { self.pos.is_finite() && self.rot.is_finite() && self.vel.is_finite() && self.ang.is_finite() }
    fn go(&mut self, h: f32) { self.vel = self.vel.clamp_length_max(MAX_SPEED); self.ang = self.ang.clamp_length_max(9.0); self.pos += self.vel * h; self.rot = (Quat::from_scaled_axis(self.ang * h) * self.rot).normalize() }
}

/// One wheel. `x` = metres up from full droop, `Spec::droop` at rest.
#[derive(Clone, Copy, Debug)]
pub struct Tyre { pub x: f32, pub on: bool, pub p: Vec3, pub n: Vec3, pub owner: Owner, pub surface: Surface, pub skid: f32, pub load: f32, /// rolled angle and rad/s, forward positive
    pub angle: f32, pub spin: f32 }
impl Default for Tyre { fn default() -> Self { Tyre { x: 0.0, on: false, p: Vec3::ZERO, n: Vec3::Y, owner: Owner::Terrain, surface: Surface::Dirt, skid: 0.0, load: 0.0, angle: 0.0, spin: 0.0 } } }

/// What the sub-steps of one tick need besides the body.
#[derive(Clone, Copy, Debug)]
pub struct Drive { /// share of the engine's push that arrives: 0 without fuel or with a wet engine
    pub engine: f32, pub gas: f32, pub steer: f32, pub hand: bool, /// nobody at the wheel: brakes stay on
    pub parked: bool, /// surface of the water here, if any
    pub level: Option<f32> }

/// Sub-steps this tick needs.
pub fn steps(s: &Spec, b: &Body, dt: f32) -> usize { (((b.vel.length() + b.ang.length() * s.size.z * 0.5) * dt / STRIDE).ceil() as usize).clamp(3, 10) }
/// Share of the weight on wheel `i` at rest.
pub fn share(s: &Spec, i: usize) -> f32 { let (f, r) = axles(s); 0.5 * if i < 2 { (r - s.com.z) / (r - f) } else { (s.com.z - f) / (r - f) } }
fn axles(s: &Spec) -> (f32, f32) { match s.wheels { [a, _, b, _] => (a.hub.z, b.hub.z), _ => (-1.0, 1.0) } }
pub fn wheelbase(s: &Spec) -> f32 { let (f, r) = axles(s); r - f }
fn drag(s: &Spec, v: f32) -> f32 { DRAG * s.power / s.top.powi(3) * v * v }
/// Push of the engine, m/s2, at forward speed `v`. `gas` may be negative (reverse). `slow` = share of the top speed the ground allows.
pub fn thrust(s: &Spec, v: f32, gas: f32, slow: f32) -> f32 {
    if gas > 0.0 { (s.push.min(s.power / v.max(0.5)) * gas).min(((s.top * slow - v) * GOVERN + drag(s, v)).max(0.0)) }
    else if gas < 0.0 { -((s.push * 0.75).min(s.power / v.abs().max(0.5)) * -gas).min(((s.back * slow + v) * GOVERN).max(0.0)) } else { 0.0 }
}
/// Largest useful angle of the front wheels at speed `v`: at speed a little more than the tyres can hold, so the car answers but does not plough.
pub fn lock_at(s: &Spec, v: f32) -> f32 {
    let v = v.abs(); let l = lerp(s.lock, s.lock_fast, saturate((v - 3.0) / (s.top - 3.0))); if s.wheels.is_empty() { return l }
    l.min((wheelbase(s) * s.grip * GRAVITY * 1.2 / (v * v).max(1.0)).atan() + 0.06)
}
/// The pedal means brake while rolling the other way.
fn braking(gas: f32, v: f32) -> f32 { if gas > 0.0 && v < -0.4 || gas < 0.0 && v > 0.4 { gas.abs() } else { 0.0 } }

/// Pull towards upright, rad/s2 for each unit of sin(roll) beyond 0.5.
const UPRIGHT: f32 = 200.0;
/// How far down along `-up` the ground is from `o`; negative if `o` is below it, infinite if there is none within `far`. Secant steps: exact on any slope at any
/// tilt, where dividing the height by `up.y` puts the ground of a 45 degree bank right under a car that flies parallel to it, at any distance.
fn down_to(hf: &HeightField, o: Vec3, up: Vec3, far: f32) -> f32 {
    let f = |t: f32| { let q = o - up * t; q.y - hf.height(q.x, q.z) }; let (mut a, mut fa) = (0.0, f(0.0)); let mut b = (fa / up.y).clamp(-far, far); let (mut over, mut under) = if fa > 0.0 { (Some(0.0), None) } else { (None, Some(0.0)) };
    for _ in 0..4 { let fb = f(b); if fb.abs() < 0.002 { return b } if fb > 0.0 { over = Some(b) } else { under = Some(b) } let d = fa - fb; if d * (b - a) < 1e-6 { break } let c = (b + fb * (b - a) / d).clamp(-2.0 * far, 2.0 * far); a = b; fa = fb; b = c; }
    if f(b).abs() < 0.01 { return b }
    // a sharp edge: halve the stretch between a point above the ground and one below it
    if let (Some(mut x), Some(mut y)) = (over, under) { for _ in 0..7 { let m = (x + y) * 0.5; if f(m) > 0.0 { x = m } else { y = m } } return (x + y) * 0.5 } f32::INFINITY
}
/// Where wheel `w` meets something: (way down from full bump, normal, point, owner). The tyre is round: three rays along it.
fn cast(s: &Spec, w: &Wheel, b: &Body, hf: &HeightField, near: &[Near]) -> Option<(f32, Vec3, Vec3, Owner)> {
    let up = b.up(); if up.y < 0.25 { return None } let reach = s.bump + s.droop; let mut best: Option<(f32, Vec3, Vec3, Owner)> = None; let mut low = reach;
    for k in [0.0, -0.6, 0.6] {
        let dz = w.r * k; let o = b.at(w.hub + vec3(0.0, s.bump, dz)); let rise = (w.r * w.r - dz * dz).sqrt();
        let t = down_to(hf, o, up, reach + w.r); if t - rise < low { let q = o - up * t; low = t - rise; best = Some((low, hf.normal(q.x, q.z), q, Owner::Terrain)) }
        let max = low + rise; if max <= 0.0 { continue } let e = o - up * max; let (lo, hi) = (o.min(e), o.max(e));
        for c in near { if c.lo.cmpgt(hi).any() || c.hi.cmplt(lo).any() { continue } if let Some((t, n)) = ray_shape(&c.shape, o, -up, max) { if n.dot(up) > 0.35 && t - rise < low { low = t - rise; best = Some((low, n, o - up * t, c.owner)) } } }
    }
    best
}

/// The bump stops push a wheel out no faster than this, m/s.
const LET_GO: f32 = 1.5;
/// Springs and tyres, one sub-step of `h` seconds. Gravity must have been added already.
pub fn roll(s: &Spec, b: &mut Body, t: &mut [Tyre; 4], d: &Drive, hf: &HeightField, near: &[Near], h: f32) {
    let m = b.mass(); let reach = s.bump + s.droop; let base = wheelbase(s);
    for (i, w) in s.wheels.iter().enumerate().take(4) { match cast(s, w, b, hf, near) { Some((low, n, p, o)) => { let y = &mut t[i]; y.x = reach - low.max(-0.4); y.on = true; y.n = n; y.p = p; y.owner = o } None => { let y = &mut t[i]; y.on = false; y.x = (y.x - 2.5 * h).max(0.0); y.p = b.at(w.hub + Vec3::Y * (y.x - s.droop - w.r)); y.n = Vec3::Y } } }
    // ---- springs
    let mut load = [0.0f32; 4];
    for i in 0..s.wheels.len().min(4) { if !t[i].on { continue }
        let mw = m * share(s, i); let k = mw * GRAVITY / s.droop; let c = 2.0 * (k * mw).sqrt(); let v = -b.vel_at(t[i].p).dot(t[i].n);
        let over = (t[i].x - reach).max(0.0); let mut f = k * (t[i].x - over) + c * v * if v > 0.0 { s.damp_in } else { s.damp_out } + s.bar * 0.5 * k * (t[i].x - t[i ^ 1].x);
        // beyond full bump it holds as hard as it must, but lets go gently: a car that lay against a bank has its wheels deep in it when they begin to carry again, and that must not throw it off
        if over > 0.0 { f += k * 7.0 * over * saturate(1.0 + v / LET_GO) + c * 1.6 * v.max(0.0) }
        load[i] = f.clamp(0.0, mw * GRAVITY * 14.0); }
    for i in 0..4 { if t[i].on { b.push(t[i].p, t[i].n * load[i] * h) } }
    // ---- tyres
    let v = b.vel.dot(b.fwd()); let brake = braking(d.gas, v); let ground = t.iter().filter(|t| t.on).count(); let slow = if ground == 0 { 1.0 } else { 1.0 - 1.5 * t.iter().filter(|t| t.on).map(|t| grip_of(t.surface).1).sum::<f32>() / ground as f32 };
    let a = if brake > 0.0 { 0.0 } else { thrust(s, v, d.gas, slow) * d.engine }; let hold = d.parked || d.gas == 0.0 && v.abs() < 0.8; let driven: f32 = s.wheels.iter().enumerate().filter(|w| w.1.drive).map(|w| share(s, w.0)).sum::<f32>().max(0.1);
    // all four from the same state, then all at once: one after the other the first wheel would always win and pull to its side
    let mut js4 = [(Vec3::ZERO, Vec3::ZERO); 4]; let mut lost_v = 0.0;
    for (i, w) in s.wheels.iter().enumerate().take(4) {
        let y = &mut t[i]; let mw = m * share(s, i); y.load = load[i] / (mw * GRAVITY); if !y.on { y.skid = 0.0; y.spin += ((v + d.gas * 6.0) / w.r - y.spin) * 2.0 * h; y.angle += y.spin * h; continue }
        // both front wheels turn about the same point
        let st = if w.steer && d.steer.abs() > 1e-3 { let r = base / d.steer.tan(); (base / (r + w.hub.x)).atan() } else { 0.0 };
        let dir = b.rot * yaw_dir(st); let f = (dir - y.n * dir.dot(y.n)).normalize_or(dir); let side = f.cross(y.n);
        let hand = d.hand && !w.steer; let (stick, drag) = grip_of(y.surface); let arm = y.p + y.n * ((b.pos - y.p).dot(y.n) * (1.0 - if hold { 0.0 } else { s.tip })); let u = b.vel_at(arm); let (vf, vs) = (u.dot(f), u.dot(side));
        let slide = saturate((vs.abs() - 0.6) / 3.0); let mu = lerp(s.grip, s.grip_slide, slide) * stick * if hand { s.hand_grip } else { 1.0 }; let most = mu * load[i].clamp(0.5 * mw * GRAVITY, 1.6 * mw * GRAVITY) * h;
        let mut j = if w.drive { a * share(s, i) / driven * m * h } else { 0.0 };
        let stop = if hold { 1e3 } else if hand { s.brake * 0.55 } else if brake > 0.0 { (s.brake * brake - self::drag(s, v)).max(0.0) } else if d.gas == 0.0 || d.engine == 0.0 { COAST } else { 0.0 } + drag * vf.abs(); j -= vf.signum() * (vf.abs() * mw).min(stop * mw * h);
        let raw = j; j = j.clamp(-most, most); let left = (most * most - 0.36 * j * j).max(0.0).sqrt(); let want = -vs * mw; let js = want.clamp(-left, left);
        js4[i] = (arm, f * j + side * js); if !hand { lost_v += (js * vs).abs() / m }
        let lost = if want.abs() > left { saturate(vs.abs() / 4.0) } else { 0.0 }; let burn = if raw.abs() > most * 1.05 { 0.6 } else { 0.0 }; let locked = if hand { saturate(vf.abs() / 6.0) } else { 0.0 }; y.skid = damp(y.skid, lost.max(burn).max(locked), 25.0, h);
        y.spin = if hand { 0.0 } else { (vf + if burn > 0.0 { d.gas.signum() * 4.0 } else { 0.0 }) / w.r }; y.angle += y.spin * h;
    }
    for (p, j) in js4 { if j != Vec3::ZERO { b.push(p, j) } }
    // sliding sideways costs speed; with the foot down most of it comes back along the nose, so a slide is a way round a corner and not a brake
    if d.gas > 0.0 && d.engine > 0.0 && ground > 1 && v > 0.0 && v < s.top * 0.9 { b.vel += b.fwd() * (0.75 * d.gas * lost_v / b.vel.length().max(5.0)) }
    let sp = b.vel.length(); if sp > 0.1 { b.vel -= b.vel * (drag(s, sp) / sp * h).min(1.0) }
    // ---- helpers nobody should notice
    let up = b.up();
    if ground == 0 { if up.y > 0.1 { b.ang += up.cross(Vec3::Y) * 16.0 * h } b.ang -= b.ang * (2.6 * h) }
    else { let n = t.iter().filter(|t| t.on).map(|t| t.n).sum::<Vec3>().normalize_or(Vec3::Y); let lean = up.cross(n); if up.dot(n) < 0.94 { b.ang += lean * 28.0 * h }
        // leaning more than 30 degrees to one side it is held towards upright: `n` is only what the touching wheels stand on, and on the edge of a bank that is the bank
        let f = b.fwd(); let roll = up.cross(Vec3::Y).dot(f); if roll.abs() > 0.5 { b.ang += f * ((roll.abs() - 0.5) * roll.signum() * UPRIGHT * h) }
        b.ang -= (b.ang - n * b.ang.dot(n)) * (1.2 * h);
        // one axle over an edge: the nose drops, but it does not dive
        if t[0].on as u8 + t[1].on as u8 == 0 || t[2].on as u8 + t[3].on as u8 == 0 { let a = b.rot * Vec3::X; b.ang -= a * b.ang.dot(a) * (7.0 * h).min(1.0) }
        // no spin beyond what a hand on the wheel can catch; without the handbrake the tail comes back by itself
        let yaw = b.ang.dot(n); let most = if d.hand { 2.9 } else { 2.4 }; if yaw.abs() > most && ground > 1 { b.ang -= n * (yaw - most * yaw.signum()) * (12.0 * h).min(1.0) }
        // the tail goes out only as far as it can be brought back: further with the handbrake
        let flat = b.vel - n * b.vel.dot(n); let sp = flat.length(); if ground > 1 && sp > 5.0 { let slip = b.fwd().cross(flat / sp).dot(n).atan2(b.fwd().dot(flat / sp)); let free = if d.hand { 0.6 } else { 0.25 }; if slip.abs() > free && slip.abs() < 2.2 { let k = (slip.abs() - free) * slip.signum(); b.ang += n * (k * 22.0 - if b.ang.dot(n) * k < 0.0 { b.ang.dot(n) * 4.0 } else { 0.0 }) * h } } }
}

/// Points of the hull that carry it, model space, and how deep they lie at rest.
const HULL: [Vec3; 8] = [vec3(-0.45, 0.06, -1.75), vec3(0.45, 0.06, -1.75), vec3(-0.68, 0.0, -0.45), vec3(0.68, 0.0, -0.45), vec3(-0.68, 0.0, 0.95), vec3(0.68, 0.0, 0.95), vec3(-0.6, 0.0, 2.3), vec3(0.6, 0.0, 2.3)];
pub const DRAUGHT: f32 = 0.26;
/// Hold of the screw in water this deep: all of it from 0.4 m, none under 0.1 m.
fn bite(deep: f32) -> f32 { saturate((deep - 0.10) / 0.30) }
/// So shallow under the stern that the screw cannot move her: the crew has to shove.
pub(crate) fn shallow(b: &Body, hf: &HeightField, level: Option<f32>) -> bool { let q = b.at(SCREW); level.is_none_or(|l| bite(l - hf.height(q.x, q.z)) < 0.5) }
/// Braking of a hull close over the bottom, 1/m: nothing at a crawl, much at speed.
const SHOAL: f32 = 0.06;
/// The forefoot, for spray.
pub const STEM: Vec3 = vec3(0.0, 0.06, -1.75);
/// Where the screw pushes; it must be under water.
pub const SCREW: Vec3 = vec3(0.0, 0.05, 2.6);
/// The hull turns about a point this far ahead of the screw.
pub const HULL_BASE: f32 = 3.0;
/// Fastest turn of the hull, rad/s: beyond it she spins on the spot and slides sideways instead of carving a bend.
pub const HULL_SWING: f32 = 1.25;
/// Waves: length m, height above and below still water m, direction (unit vector). Low, because the sea is drawn flat with its waves only shaded: she must not seem to hover or sink.
const WAVES: [(f32, f32, Vec2); 3] = [(17.0, 0.025, vec2(0.80, 0.60)), (11.0, 0.036, vec2(-0.50, 0.866)), (7.0, 0.015, vec2(0.96, -0.28))];
/// Surface above the still level at a point, metres, `t` seconds into the match; `deep` = depth of the water there: no waves where it is shallow.
pub fn swell(x: f32, z: f32, deep: f32, t: f32) -> f32 { let mut y = 0.0; for (l, a, d) in WAVES { let k = std::f32::consts::TAU / l; y += a * (k * (d.x * x + d.y * z) - (k * GRAVITY).sqrt() * t).sin() } y * smoothstep(0.5, 2.5, deep) }
/// How far the hull lifts its bow, rad: she climbs onto her own bow wave under power, comes down onto the plane, and settles by the head when the gas goes and her wake catches up with the stern.
fn trim(v: f32, push: f32) -> f32 { let hump = smoothstep(1.0, 4.0, v) * (1.0 - smoothstep(6.0, 12.0, v)); let settle = smoothstep(1.5, 4.0, v) * (1.0 - smoothstep(6.0, 11.0, v)); 0.098 * hump * push + 0.040 * smoothstep(5.0, 13.0, v) - 0.026 * settle * (1.0 - push) }
/// A hull on still water, one sub-step. Returns (share of the hull in the water, screw in the water).
pub fn float(s: &Spec, b: &mut Body, d: &Drive, hf: &HeightField, h: f32) -> (f32, bool) { sail(s, b, d, hf, h, None) }
/// The same with the waves of that moment: seconds into the match, and how high they are (1 = as at sea).
pub fn sail(s: &Spec, b: &mut Body, d: &Drive, hf: &HeightField, h: f32, waves: Option<(f32, f32)>) -> (f32, bool) {
    let Some(level) = d.level else { b.ang -= b.ang * (1.0 * h); return (0.0, false) }; let m = b.mass(); let mut wet = 0.0; let mut shoal = 0.0; let v = b.vel.dot(b.fwd()); let plane = smoothstep(5.0, 13.0, v);
    // the angles she wants: the bow up or down, and leaning into a bend. The water carries her as if she lay level at them
    let bow = trim(v, d.gas.max(0.0) * d.engine); let roll = (b.ang.y * v * 0.012).clamp(-0.22, 0.22);
    for (i, q) in HULL.iter().enumerate() { let p = b.at(*q); let bed = level - hf.height(p.x, p.z); shoal += 0.125 * (1.0 - smoothstep(0.05, 0.65, p.y - level + bed)); let deep = level + waves.map_or(0.0, |(t, high)| high * swell(p.x, p.z, bed, t)) - p.y; if deep <= 0.0 || bed < 0.0 { continue }
        wet += 0.125; let vy = b.vel_at(p).y; let lift = if i < 4 { 1.0 + 0.9 * plane } else { 1.0 + 0.25 * plane };
        let f = m / 8.0 * (GRAVITY / DRAUGHT * (deep - bow * q.z + roll * q.x).clamp(0.0, 0.9) * lift - vy * 7.0); b.push(p, Vec3::Y * f.max(0.0) * h) }
    // the screw loses its hold where the water under the stern gets shallow, and the hull drags its own wave over the bottom
    let q = b.at(SCREW); let bite = if level > q.y { bite(level - hf.height(q.x, q.z)) } else { 0.0 }; let screw = bite > 0.0;
    if wet > 0.0 {
        let f = b.fwd(); let f = vec3(f.x, 0.0, f.z).normalize_or(Vec3::NEG_Z); let side = f.cross(Vec3::Y); let brake = braking(d.gas, v);
        let mut a = if screw && brake == 0.0 { thrust(s, v, d.gas, 1.0) * d.engine * bite } else { 0.0 }; if brake > 0.0 && screw { a -= v.signum() * s.brake * brake * d.engine * bite } if d.gas == 0.0 { a -= v * 0.45 } a -= v * v.abs() * SHOAL * shoal;
        let vs = b.vel.dot(side); b.vel += f * a * h - side * vs * (2.6 * wet * h).min(1.0); let sp = b.vel.length(); if sp > 0.1 { b.vel -= b.vel * (drag(s, sp) / sp * h).min(1.0) }
        // the motor swings the stern: at a crawl it still turns a little with the throttle open
        let go = v + d.gas * 1.2 * (1.0 - saturate(v.abs() / 3.0)) * screw as u8 as f32; let want = (go * d.steer.tan() / HULL_BASE).clamp(-HULL_SWING, HULL_SWING); b.ang.y += (want - b.ang.y) * (5.0 * wet * h).min(1.0);
        let up = b.up(); let lean = (Vec3::Y - side * roll - f * bow).normalize(); let r = up.cross(lean); b.ang += (r - Vec3::Y * r.y) * 9.0 * wet * h; let a = b.ang; b.ang -= vec3(a.x, 0.0, a.z) * (2.5 * wet * h) }
    else { b.ang -= b.ang * (1.2 * h); if b.up().y > 0.1 { b.ang += b.up().cross(Vec3::Y) * 5.0 * h } }
    (wet, screw)
}

/// One touch of a body ball. `vn` = closing speed before anything was done about it.
#[derive(Clone, Copy, Debug)]
pub struct Touch { pub p: Vec3, pub n: Vec3, pub depth: f32, pub owner: Owner, pub vn: f32, pub j: f32 }
/// All touches of the body with terrain and shapes.
pub fn touches(s: &Spec, b: &Body, hf: &HeightField, near: &[Near], out: &mut Vec<Touch>) {
    out.clear();
    for &(c, r) in s.balls { let c = b.at(c);
        let n = hf.normal(c.x, c.z); let d = r - (c.y - hf.height(c.x, c.z)) * n.y; if d > 0.0 { let p = c - n * r; out.push(Touch { p, n, depth: d, owner: Owner::Terrain, vn: -b.vel_at(p).dot(n), j: 0.0 }) }
        for q in near { if q.lo.cmpgt(c + r).any() || q.hi.cmplt(c - r).any() { continue } if let Some((n, depth)) = capsule_shape(&q.shape, c, c, r) { let p = c - n * r; if out.len() < 96 { out.push(Touch { p, n, depth, owner: q.owner, vn: -b.vel_at(p).dot(n), j: 0.0 }) } } } }
}
/// Is the middle of any ball inside something solid? A resting or pressed body never gets there.
pub fn buried(s: &Spec, b: &Body, near: &[Near]) -> bool { s.balls.iter().any(|&(c, r)| { let c = b.at(c); near.iter().any(|q| !(q.lo.cmpgt(c).any() || q.hi.cmplt(c).any()) && capsule_shape(&q.shape, c, c, r).is_some_and(|x| x.1 > r + 1e-3)) }) }
/// Lift that keeps every ball's middle above the terrain.
pub fn sunk(s: &Spec, b: &Body, hf: &HeightField) -> f32 { s.balls.iter().map(|&(c, r)| { let c = b.at(c); hf.height(c.x, c.z) + r * 0.3 - c.y }).fold(0.0, f32::max) }

/// Stop the closing speed at every touch, with a little friction, then move out of the overlap. `other(owner)` = velocity of a moving counterpart and
/// its give; what it receives goes into `kick`.
pub fn solve(b: &mut Body, t: &mut [Touch], rub: f32, other: &dyn Fn(Owner, Vec3, Vec3) -> (Vec3, f32), kick: &mut Vec<(Owner, Vec3, Vec3)>) {
    for _ in 0..4 { for c in t.iter_mut() {
        let (ov, og) = if matches!(c.owner, Owner::Prop(_)) { other(c.owner, c.p, c.n) } else { (Vec3::ZERO, 0.0) }; let v = b.vel_at(c.p) - ov; let bounce = if c.vn > 4.0 { 0.12 * c.vn } else { 0.0 };
        let j = ((bounce - v.dot(c.n) - c.j * og) / (b.give(c.p, c.n) + og)).max(-c.j); c.j += j; let side = v - c.n * v.dot(c.n); let l = side.length(); let mut k = c.n * j;
        if l > 1e-3 && j > 0.0 { let d = side / l; k -= d * (l / b.give(c.p, d)).min(rub * j) } b.push(c.p, k); if og > 0.0 { kick.push((c.owner, c.p, -k)) } } }
    let mut out = Vec3::ZERO; for c in t.iter() { let d = c.depth - 0.008 - out.dot(c.n); if d > 0.0 { out += c.n * d * 0.7 } } let out = out.clamp_length_max(0.16); b.pos += out; b.pay(out.y);
}
/// Gravity, then the caller's forces, then this.
pub fn fall(b: &mut Body, h: f32) { b.vel.y -= GRAVITY * h }
pub fn advance(b: &mut Body, h: f32) { b.go(h) }
/// Speed and gear to the needle: (gear, 0..1).
pub fn gearbox(k: VehicleKind, gear: i8, v: f32, gas: f32) -> (i8, f32) {
    let s = spec(k); if v < -0.4 && gas <= 0.0 { return (-1, saturate(0.25 + 0.6 * -v / s.back)) } if s.gears < 2 { let g = if gas < 0.0 { -1 } else if gas == 0.0 && v.abs() < 1.0 { 0 } else { 1 }; return (g, saturate(gas.abs() * 0.35 + 0.65 * v.abs() / s.top)) }
    if gas == 0.0 && v.abs() < 0.4 { return (0, 0.0) } let top = |g: i8| s.top * [0.30, 0.54, 0.78, 1.02][(g.clamp(1, 4) - 1) as usize]; let mut g = gear.clamp(1, s.gears); if g < s.gears && v > top(g) * 0.97 { g += 1 } else if g > 1 && v < top(g - 1) * 0.80 { g -= 1 }
    let from = if g > 1 { top(g - 1) * 0.55 } else { 0.0 }; (g, saturate(0.18 + 0.8 * ((v - from) / (top(g) - from)).max(0.0)))
}
