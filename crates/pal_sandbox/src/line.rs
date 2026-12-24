//! Cargo lines: a cable between two posts and a powered trolley that carries a surveyor either way, one hand free to shoot. The rider stays an ordinary
//! body of the move controller: every tick it gets the speed that takes it to its place under the cable, so walls and builds stop it like anybody else,
//! and being stopped is noticed instead of forced.
use crate::*;
use pal_core::phys::*;

/// Cable above the foot of a post, feet below the cable, and the grip above the feet (Animation relies on the last one).
pub const POST: f32 = 3.4;
pub const HANG: f32 = 2.25;
pub const GRIP: f32 = 1.95;
/// The trolley stops this far from a post.
pub const END: f32 = 1.7;
pub const TOP: f32 = 17.0;
/// What a post takes before it breaks and the cable comes down.
pub const HP: f32 = 500.0;
const POSTS: u32 = SANDBOX_PROP + (3 << 16);
/// `UseTarget::id` of line 0; food has the ids below.
pub const USE: u32 = 1 << 24;
const HOIST: f32 = 0.22;
/// Further than this from its place under the cable the rider has run into something.
const LAG: f32 = 0.3;
pub(crate) const SOFT: f32 = 6.0;

/// `a` and `b` = feet of the posts; `on` = the world object each stands on, if any.
#[derive(Clone, Copy, Debug)]
pub struct LineSpot { pub a: Vec3, pub b: Vec3, pub on: [Option<u32>; 2] }
pub struct Line { pub a: Vec3, pub b: Vec3, pub len: f32, sag: f32, pub hp: [f32; 2], pub dead: bool, pub on: [Option<u32>; 2], cols: [Vec<ColliderId>; 2] }
impl Line {
    /// Cable at `s` metres along the chord from `a`.
    pub fn at(&self, s: f32) -> Vec3 { cable(self.a, self.b, self.sag, s / self.len) }
    /// Derivative of `at`: close to unit length.
    fn slope(&self, s: f32) -> Vec3 { (self.b - self.a) / self.len - Vec3::Y * self.sag * 4.0 * (1.0 - 2.0 * s / self.len) / self.len }
    pub fn dir(&self, s: f32) -> Vec3 { self.slope(s).normalize_or(Vec3::X) }
    pub(crate) fn nearest(&self, p: Vec3) -> f32 { self.along(p, END) }
    fn along(&self, p: Vec3, end: f32) -> f32 { let d = xz(self.b - self.a); let t = xz(p - self.a).dot(d) / d.length_squared().max(1e-3); (t * self.len).clamp(end, (self.len - end).max(end)) }
    fn yaw(&self) -> f32 { dir_to_yaw_pitch(self.b - self.a).0 }
}
/// Point of a cable between post feet `a` and `b`, `t` 0..1.
pub fn cable(a: Vec3, b: Vec3, sag: f32, t: f32) -> Vec3 { a.lerp(b, t) + Vec3::Y * (POST - sag * 4.0 * t * (1.0 - t)) }
pub fn sag(a: Vec3, b: Vec3) -> f32 { a.distance(b) * 0.015 }

/// `v` = speed along the cable, + towards `b`; `off` = what is left of the way from where the body was when it hooked on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ride { /// seconds in which the line lifts somebody from beside a post, past its foot and past the rail
    pub hoist: f32, pub line: u32, pub s: f32, pub v: f32, pub t: f32, off: Vec3 }
pub(crate) const RIDE: usize = 8;
impl Ride {
    pub(crate) fn pack(&self) -> [f32; RIDE] { [self.hoist, self.line as f32, self.s, self.v, self.t, self.off.x, self.off.y, self.off.z] }
    pub(crate) fn unpack(n: &[f32; RIDE]) -> Ride { Ride { hoist: n[0].clamp(0.0, HOIST), line: n[1].max(0.0) as u32, s: n[2], v: n[3].clamp(-TOP, TOP), t: n[4].max(0.0), off: vec3(n[5], n[6], n[7]).clamp_length_max(4.0) } }
}
/// For the camera, animation and sound. `pos` = on the cable, `dir` = the way it moves, `sway` = radians of the swing after hooking on.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct RideView { pub line: u32, pub pos: Vec3, pub dir: Vec3, pub speed: f32, pub sway: f32 }

pub struct Lines { pub lines: Vec<Line> }
impl Lines {
    /// A line that came down, as another machine says: bit 1 = post a is broken, bit 2 = post b.
    pub(crate) fn hear(&mut self, sim: &mut Sim, k: usize, broken: u8, changed: &mut Vec<(Vec3, Vec3)>) {
        let Some(l) = self.lines.get_mut(k) else { return }; for e in 0..2 { if broken >> e & 1 == 0 || l.hp[e] <= 0.0 { continue } l.hp[e] = 0.0; l.dead = true; let p = if e == 0 { l.a } else { l.b }; for c in l.cols[e].drain(..) { sim.phys.remove(c) } if changed.len() < 64 { changed.push((p - 0.6, p + vec3(0.6, POST + 0.6, 0.6))) } }
    }
    pub fn new(sim: &mut Sim, spots: &[LineSpot]) -> Lines {
        let mut v = Vec::with_capacity(spots.len());
        for s in spots { if s.a.distance(s.b) < 12.0 { continue } let k = v.len() as u32; let mut l = Line { a: s.a, b: s.b, len: s.a.distance(s.b), sag: sag(s.a, s.b), hp: [HP; 2], dead: false, on: s.on, cols: [vec![], vec![]] };
            for e in 0..2 { let (p, y) = if e == 0 { (l.a, l.yaw()) } else { (l.b, l.yaw() + std::f32::consts::PI) }; l.cols[e] = sim.phys.add_all(&post_shapes(), p, Quat::from_rotation_y(y), 1.0, Owner::Prop(POSTS + k * 2 + e as u32)) } v.push(l) }
        Lines { lines: v }
    }
    /// Lines within reach of a body.
    pub fn offers(&self, a: &Actor, out: &mut Vec<UseOffer>) {
        for (k, l) in self.lines.iter().enumerate() { if l.dead { continue } let p = l.at(l.along(a.mv.pos, 0.8)); if xz(p).distance_squared(xz(a.mv.pos)) > 2.55 * 2.55 || !(-0.6..2.1).contains(&(p.y - HANG - a.mv.pos.y)) { continue }
            // the strap comes down to hand height where the cable is steep, and close to whoever stands beside the post
            // whoever does not look at it still gets it, after everything they do look at: within 1.35 m the direction of view does not count
            let strap = vec3(p.x, (p.y - 1.2).min(a.mv.pos.y + 1.9), p.z); let c = a.center(); let seen = UseView::new(c, a.mv.eye(), a.mv.yaw, a.mv.pitch, pal_move::shoulder_offset(a.mv.crouch).0).score(strap, USE_REACH, 0.05).is_some();
            out.push(UseOffer { target: UseTarget { owner: UseOwner::Sandbox, id: USE + k as u32 }, pos: if seen { strap } else { c + (strap - c).clamp_length_max(1.3) }, reach: USE_REACH, bias: 0.05, hold: 0.0, title: "Cargo line", verb: "Ride", rarity: None, enabled: true }) }
    }
    pub fn attach(&self, a: &Actor, k: u32) -> Option<Ride> {
        let l = self.lines.get(k as usize).filter(|l| !l.dead)?; let s = l.nearest(a.mv.pos); let d = l.dir(s); let look = yaw_dir(a.mv.yaw);
        // from a post there is one way to go; in between, the way you look
        let f = if s < 6.0 { 1.0 } else if s > l.len - 6.0 { -1.0 } else if d.dot(look) >= 0.0 { 1.0 } else { -1.0 };
        let post = [l.a, l.b].iter().any(|p| xz(*p).distance(xz(a.mv.pos)) < 2.0); Some(Ride { hoist: if post { HOIST } else { 0.0 }, line: k, s, v: f * (a.mv.vel.dot(d) * f).clamp(1.5, TOP), t: 0.0, off: a.mv.pos - (l.at(s) - Vec3::Y * HANG) })
    }
    pub fn place(&self, r: &Ride) -> Vec3 { self.lines.get(r.line as usize).map_or(Vec3::ZERO, |l| l.at(r.s) - Vec3::Y * HANG + r.off) }
    /// One tick along the cable: up first, then away, so that the feet clear the rail of a deck. `wish` = direction the player pushes in the world. False at the end of the line.
    pub fn advance(&self, r: &mut Ride, wish: Vec3) -> bool {
        let Some(l) = self.lines.get(r.line as usize) else { return false }; let was = r.t; r.t += DT; if was < r.hoist { r.off *= ((r.hoist - r.t) / (r.hoist - was)).max(0.0); return true } r.off *= (-20.0 * DT).exp();
        let f = if r.v < 0.0 { -1.0 } else { 1.0 }; let d = l.dir(r.s) * f; let push = wish.dot(d); let cruise = (10.0 - d.y * 22.0).clamp(6.5, 15.0); let v = r.v.abs();
        let v = if push < -0.3 { v - 11.0 * DT } else { let to = if push > 0.3 { (cruise * 1.25).min(TOP) } else { cruise }; if v < to { (v + 7.0 * DT).min(to) } else { (v - 3.0 * DT).max(to) } };
        if v <= 0.0 { r.v = -f * 0.3; return true }
        let left = if f > 0.0 { l.len - END - r.s } else { r.s - END }; let v = v.min((4.0 + 24.0 * left.max(0.0)).sqrt()); r.v = f * v; r.s += f * v * DT / l.slope(r.s).length().max(0.1); left > 0.02
    }
    /// Shots at the posts, and supports that fell. True when a line came down.
    pub fn listen(&mut self, sim: &mut Sim, changed: &mut Vec<(Vec3, Vec3)>) -> bool {
        let mut any = false; let n = self.lines.len();
        for h in 0..sim.prop_hits.len() { let h = sim.prop_hits[h]; let Some(i) = h.prop.checked_sub(POSTS).map(|i| i as usize).filter(|i| *i < n * 2) else { continue }; self.lines[i / 2].hp[i % 2] -= h.dmg }
        for (k, l) in self.lines.iter_mut().enumerate() { if l.dead { continue }
            for e in 0..2 { let gone = sim.tick % 15 == 0 && sim.phase != Phase::Lobby && l.on[e].is_some_and(|o| sim.objects.get(o as usize).is_some_and(|o| !o.alive)); if gone { l.hp[e] = 0.0 } if l.hp[e] > 0.0 { continue }
                l.dead = true; any = true; let p = if e == 0 { l.a } else { l.b }; for c in l.cols[e].drain(..) { sim.phys.remove(c) } if changed.len() < 64 { changed.push((p - 0.6, p + vec3(0.6, POST + 0.6, 0.6))) }
                sim.events.push(GameEvent::Sandbox(SandboxEvent::LineSnap { line: k as u32, pos: p + Vec3::Y * POST })); break } }
        any
    }
    pub fn draw(&self, eye: Vec3, range: f32, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
        for l in &self.lines { let far = range * 5.0; let q = Quat::from_rotation_y(l.yaw());
            for e in 0..2 { let p = if e == 0 { l.a } else { l.b }; if p.distance_squared(eye) < far * far { f(if l.hp[e] > 0.0 { models::POST } else { models::POST_BROKEN }, p, if e == 0 { q } else { q * Quat::from_rotation_y(std::f32::consts::PI) }, 1.0) } }
            if l.dead { continue } let n = (l.len / 10.0).round().max(1.0); let step = l.len / n;
            for i in 0..n as i32 { let (a, b) = (l.at(i as f32 * step), l.at((i + 1) as f32 * step)); if a.distance_squared(eye) < far * far { strand(a, b, eye, f) } } }
    }
    pub(crate) fn hash(&self, u: &mut impl FnMut(u64)) { for l in &self.lines { u(l.hp[0].to_bits() as u64 | (l.hp[1].to_bits() as u64) << 32) } }
}
/// One piece of cable. The mesh is scaled as a whole, so a short piece is also a thin one: close to the eye the cable is cut into shorter pieces, or it would
/// be a black beam across the picture for a rider who looks to the right.
fn strand(a: Vec3, b: Vec3, eye: Vec3, f: &mut impl FnMut(usize, Vec3, Quat, f32)) {
    let whole = a.distance(b); let dir = (b - a).normalize_or(Vec3::Z); let mut at = 0.0;
    // the last piece reaches back over the one before it: a stub would be too thin to see
    for _ in 0..64 { if at > whole - 0.01 { return } let near = eye.distance(a + dir * (at + 0.5).min(whole)); let l = (near * 0.55).clamp(0.6, whole.max(0.6)); let from = at.min((whole - l).max(0.0)); f(models::CABLE, a + dir * from, pool::along(dir), l / 10.0); at = from + l * 0.98 }
}
pub fn post_shapes() -> [Shape; 2] { [Shape::boxy(vec3(0.0, 0.12, 0.0), vec3(0.9, 0.5, 0.9)), Shape::boxy(vec3(0.0, 1.85, 0.12), vec3(0.3, 3.7, 0.3))] }

impl Sandbox {
    /// Runs the ride of actor `i` for this tick: takes the buttons it needs, then hands the body to the move controller.
    pub(crate) fn ride_step(&mut self, sim: &mut Sim, i: usize, mut r: Ride, inp: &mut InputFrame) {
        let wish = yaw_right(inp.yaw) * inp.mv.x + yaw_dir(inp.yaw) * inp.mv.y; let drop = r.t > 0.25 && (inp.crouch_pressed || inp.use_pressed); let jump = r.t > 0.1 && inp.jump_pressed;
        inp.mv = Vec2::ZERO; inp.jump = false; inp.jump_pressed = false; inp.crouch_pressed = false; inp.sprint = false; inp.use_held = false; inp.use_pressed = false; inp.build_toggle = false; inp.build_piece = None; inp.edit_pressed = false;
        let on = self.lines.lines.get(r.line as usize).is_some_and(|l| !l.dead) && self.lines.advance(&mut r, wish); self.bodies[i].busy = Busy::Ride(r); if !on || jump || drop { self.let_go(sim, i, if jump { 5.5 } else { 0.0 }, !on); return }
        let to = self.lines.place(&r); let m = &mut sim.actors[i].mv; if r.t <= r.hoist + 1e-4 { m.pos = to } let mut v = ((to - m.pos) / DT).clamp_length_max(32.0);
        // the controller takes these back within the step: air drag and gravity
        let h = xz(v); let l = h.length(); if l > 1e-3 { v.x += h.x / l * 5.0 * DT; v.z += h.y / l * 5.0 * DT } v.y += pal_move::GRAVITY * DT * 0.5;
        m.vel = v; m.carried = true; m.grounded = false; m.coyote = 0.0; m.jump_buf = 0.0; m.crouch = false; m.fall_from = m.pos.y;
    }
    /// Tells the sim who hangs from a cable, and which way he travels: the body is drawn hanging and can be hit there. Read off `busy` in one place,
    /// so that no way of letting go can leave somebody hanging on the ground.
    pub(crate) fn hang(&self, sim: &mut Sim, i: usize) {
        let (Some(b), Some(a)) = (self.bodies.get(i), sim.actors.get_mut(i)) else { return };
        a.line = match b.busy { Busy::Ride(r) if a.alive => self.lines.lines.get(r.line as usize).filter(|l| !l.dead).map(|l| (if r.v < 0.0 { -l.dir(r.s) } else { l.dir(r.s) }, r.v.abs())), _ => None };
    }
    /// After the step: has the body followed?
    pub(crate) fn ride_check(&mut self, sim: &mut Sim, i: usize) {
        let Some(Body { busy: Busy::Ride(r), .. }) = self.bodies.get(i).copied() else { return }; let Some(l) = self.lines.lines.get(r.line as usize) else { return }; let p = sim.actors[i].mv.pos;
        if l.dead { self.let_go(sim, i, 0.0, true); return } if r.t <= r.hoist + DT * 1.5 { return }
        if p.distance(self.lines.place(&r)) > LAG { sim.events.push(GameEvent::Sandbox(SandboxEvent::LineBlocked { actor: i as u32, line: r.line, pos: p })); if let Busy::Ride(r) = &mut self.bodies[i].busy { r.v = 0.0 } self.let_go(sim, i, 0.0, true); return }
        sim.actors[i].mv.vel = l.dir(r.s) * r.v;
    }
    /// `soft`: it was not the rider's choice, so the next landing does no harm.
    pub(crate) fn let_go(&mut self, sim: &mut Sim, i: usize, up: f32, soft: bool) {
        let Busy::Ride(r) = std::mem::take(&mut self.bodies[i].busy) else { return }; let Some(l) = self.lines.lines.get(r.line as usize) else { return }; if soft { self.bodies[i].soft = SOFT } self.bodies[i].fling = grapple::FLING;
        let a = &mut sim.actors[i]; let v = l.dir(r.s) * r.v; let v = vec3(v.x, if up > 0.0 { up + (v.y * 0.25).max(-1.0) } else { (v.y * 0.5).max(-3.0) }, v.z); if a.alive { a.mv.vel = v; a.mv.fall_from = a.mv.pos.y }
        sim.events.push(GameEvent::Sandbox(SandboxEvent::LineRelease { actor: i as u32, line: r.line, pos: a.mv.pos, vel: v }));
    }
    pub fn ride(&self, id: ActorId) -> Option<RideView> {
        let Busy::Ride(r) = self.bodies.get(id as usize)?.busy else { return None }; let l = self.lines.lines.get(r.line as usize)?;
        Some(RideView { line: r.line, pos: l.at(r.s), dir: l.dir(r.s) * if r.v < 0.0 { -1.0 } else { 1.0 }, speed: r.v.abs(), sway: (r.t * 5.0).sin() * 0.28 * (-r.t * 1.4).exp() })
    }
}
