//! Big slow things that move by themselves: a harvester on its rounds, a drum that a lever turns. One system for all of them.
//!
//! The world places an ordinary object, and it is complete when it stands still. If its mesh is named in a list of [`Spec`]s, this takes it over: it turns
//! about a hinge or drives along a way, and its colliders go with it. It never touches anybody: before each tick it looks whether its next place is free,
//! and if not it stops, says so (`MoverHold`, a horn or a creak) and waits until the way has been clear for a moment. Nothing here can crush, trap or hurt.
//! Who stands on top does not count as in the way; [`Movers::rides`] says how the floor under their feet moved.
use crate::Drawn;
use pal_core::{glam::Vec3Swizzles, phys::*, *};
use pal_sim::*;

/// `pos` = middle, `vel` in m/s, `share` of its full speed 0..1; `held`: it waits for somebody, the engine idles.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MoverNoise { pub object: u32, pub what: MoverKind, pub pos: Vec3, pub vel: Vec3, pub share: f32, pub held: bool }
/// How it moves. Distances in metres, angles in radians.
#[derive(Clone, Copy, Debug)]
pub enum Way { /// about an axis through `pivot` (both in the object's space), between these angles; the first is how the world placed it
    Hinge { pivot: Vec3, axis: Vec3, stops: &'static [f32] },
    /// round and round an ellipse on the ground, `turn` = 1 left about, -1 right about. Front = -Z
    Ring { centre: Vec2, radii: Vec2, turn: f32 } }
#[derive(Clone, Copy, Debug)]
pub enum Start { /// never rests
    Always,
    /// the use key at a lever; `at` and the words of the prompt. Each use goes on to the next stop, after the last one back to the first
    Use { at: Vec3, title: &'static str, verb: &'static str } }
/// Something on it that turns while it moves: a reel, a pair of wheels. `rate` = radians per metre (way) or per radian (hinge). One mesh, one part.
/// If the world has placed it as an object of its own, so that the thing is complete without us, that object is taken over; else we draw one. Its colliders do not turn.
#[derive(Clone, Copy, Debug)]
pub struct Part { pub mesh: &'static str, pub at: Vec3, pub axis: Vec3, pub rate: f32 }
/// A thing on a hinge does not move while anybody is in this part of a ring about its axis: distance from the axis, height, and angle from +Z towards +X, all in the object's space as placed.
#[derive(Clone, Copy, Debug)]
pub struct Keep { pub r: [f32; 2], pub y: [f32; 2], pub a: [f32; 2] }
#[derive(Clone, Copy, Debug)]
pub struct Spec { pub keep: Option<Keep>, pub mesh: &'static str, pub what: MoverKind, pub way: Way, /// metres or radians per second
    pub speed: f32, /// a driving thing stops when somebody is this near in front of it
    pub ahead: f32, pub start: Start, pub parts: &'static [Part] }
/// What runs in a match. Empty for now: all of [`LIST`] stays parked as the world placed it, until pal_move carries people on a moving floor and nobody sinks into
/// the machines any more. Then this becomes `LIST` and `carry` true.
pub const RUNNING: &[Spec] = &[];
/// All movers of the island, by mesh. A mesh nobody has placed or built does nothing.
pub const LIST: &[Spec] = &[
    // the great dish in the east on its drum: the lever on the gallery turns the drum's opening to the door and the bowl from the ships to the boats
    Spec { keep: Some(Keep { r: [4.7, 6.2], y: [3.9, 7.5], a: [0.0, 1.135] }), mesh: "east/drum", what: MoverKind::Drum, way: Way::Hinge { pivot: Vec3::ZERO, axis: Vec3::Y, stops: &[0.0, -0.8244] }, speed: 0.078, ahead: 0.0, start: Start::Use { at: Vec3::new(1.95, 5.7, 6.3), title: "Dish", verb: "Turn" }, parts: &[] },
    // Old Patience, the driverless harvester: round the great wheat, north on its east side. Wheels and reel: the top goes forward
    Spec { keep: None, mesh: "farm/patience", what: MoverKind::Harvester, way: Way::Ring { centre: Vec2::new(-155.0, 414.0), radii: Vec2::new(48.0, 28.0), turn: 1.0 }, speed: 1.15, ahead: 6.0, start: Start::Always, parts: &[
        Part { mesh: "farm/patience_reel", at: Vec3::new(0.0, 1.32, -4.05), axis: Vec3::X, rate: -2.73 }, Part { mesh: "farm/patience_front", at: Vec3::new(0.0, 0.98, -0.95), axis: Vec3::X, rate: -1.0 / 0.98 }, Part { mesh: "farm/patience_rear", at: Vec3::new(0.0, 0.56, 2.75), axis: Vec3::X, rate: -1.0 / 0.56 }] },
];

/// It goes on after the way has been clear this long, and repeats its signal this often while it waits
const CLEAR: f32 = 1.5; const AGAIN: f32 = 6.0;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose { pub pos: Vec3, pub rot: Quat }
impl Pose { /// where a point goes that is fixed to the thing, from this pose to another
    pub fn carry(&self, to: &Pose, p: Vec3) -> Vec3 { to.pos + to.rot * (self.rot.inverse() * (p - self.pos)) } }
#[derive(Clone, Debug)]
pub struct Mover { pub object: u32, pub spec: Spec, shapes: Vec<Shape>, scale: f32, home: Pose, lo: Vec3, hi: Vec3, reach: f32, /// mesh, and the object of the world it was placed as
    parts: Vec<(Option<MeshId>, Option<u32>)>, /// metres along the ring at 256 even angles
    arc: Vec<f32>,
    /// way along the ring or angle of the hinge, now and a tick ago
    pub at: f32, was_at: f32, pub speed: f32, pub now: Pose, pub was: Pose, fixed: Pose, /// the stop it goes to or rests at
    pub stop: u8, pub moving: bool, pub held: bool, /// a thing in front, looked for every 8 ticks: it does not come running
    thing: bool, /// the same for build pieces round a hinge: an eighth of the shapes a tick
    jam: u8, clear: f32, again: f32, pub gone: bool }
impl Mover {
    fn pose(&self, at: f32, phys: &PhysWorld) -> Pose { match self.spec.way {
        Way::Hinge { pivot, axis, .. } => { let q = Quat::from_axis_angle(axis.normalize_or(Vec3::Y), at); let rot = self.home.rot * q; Pose { pos: self.home.pos + self.home.rot * (pivot * self.scale) - rot * (pivot * self.scale), rot } }
        Way::Ring { centre, radii, turn } => { let on = |s: f32| { let a = self.angle(s) * -turn; centre + vec2(a.cos(), a.sin()) * radii }; let l = ((self.hi.z - self.lo.z) * 0.32 * self.scale).max(0.6); let w = ((self.hi.x - self.lo.x) * 0.35 * self.scale).max(0.4);
            let (f, b) = (on(at + l), on(at - l)); let g = |p: Vec2| vec3(p.x, phys.ground(p.x, p.y), p.y); let (f, b) = (g(f), g(b)); let d = (f - b).normalize_or(Vec3::NEG_Z); let side = vec3(-d.z, 0.0, d.x).normalize_or(Vec3::X); let c = on(at); let (r, k) = (g(c + side.xz() * w), g(c - side.xz() * w));
            let right = (r - k).normalize_or(side); let up = right.cross(d).normalize_or(Vec3::Y); let right = d.cross(up).normalize_or(side); Pose { pos: vec3(c.x, (f.y + b.y + r.y + k.y) * 0.25, c.y), rot: Quat::from_mat3(&glam::Mat3::from_cols(right, up, -d)) } } } }
    /// metres round the ring, or 0
    fn lap(&self) -> f32 { self.arc.last().copied().unwrap_or(0.0) }
    /// the angle of the ellipse after so many metres, so that it goes equally fast everywhere
    fn angle(&self, s: f32) -> f32 { let s = s.rem_euclid(self.lap().max(1.0)); let k = self.arc.partition_point(|a| *a <= s).clamp(1, self.arc.len().max(2) - 1); let (Some(a), Some(b)) = (self.arc.get(k - 1), self.arc.get(k)) else { return 0.0 }; (k as f32 - 1.0 + (s - a) / (b - a).max(1e-6)) / 256.0 * std::f32::consts::TAU }
    fn ridden(&self, sim: &Sim) -> bool { sim.actors.iter().any(|a| self.near(a, 0.5) && self.under(&self.now, a)) }
    pub fn middle(&self) -> Vec3 { self.now.pos + self.now.rot * ((self.lo + self.hi) * 0.5 * self.scale) }
    fn lever(&self) -> Option<UseOffer> { let Start::Use { at, title, verb } = self.spec.start else { return None }; (!self.moving && !self.gone).then(|| UseOffer { target: UseTarget { owner: UseOwner::Living, id: self.object }, pos: self.home.pos + self.home.rot * (at * self.scale), reach: USE_REACH, bias: 0.05, hold: 0.0, title, verb, rarity: None, enabled: true }) }
    /// How deep a body would be in it. Standing on top of it is not in it.
    fn depth(&self, p: &Pose, a: &Actor, margin: f32) -> f32 { let r = pal_move::RADIUS; let i = p.rot.inverse(); let k = 1.0 / self.scale; let l = |v: Vec3| i * (v - p.pos) * k; let (x, y) = (l(a.mv.pos + Vec3::Y * r), l(a.mv.pos + Vec3::Y * (a.mv.height() - r).max(r + 0.01)));
        self.shapes.iter().filter_map(|s| capsule_shape(s, x, y, (r + margin) * k)).filter(|c| (p.rot * c.0).y < 0.7).map(|c| c.1 * self.scale).fold(0.0, f32::max) }
    fn near(&self, a: &Actor, more: f32) -> bool { a.alive && a.seat.is_none() && a.mv.pos.distance_squared(self.now.pos) < (self.reach + more + 2.0).powi(2) }
    /// Do these feet stand on it, when it is at `q`?
    fn under(&self, q: &Pose, a: &Actor) -> bool { let i = q.rot.inverse(); let (o, d) = (i * (a.mv.pos + Vec3::Y * 0.35 - q.pos) / self.scale, i * Vec3::NEG_Y); a.mv.grounded && self.shapes.iter().any(|s| ray_shape(s, o, d, 0.6 / self.scale).is_some()) }
    /// May it go from here to there? Who rides on it goes along and is not in the way.
    fn free(&self, to: &Pose, sim: &Sim) -> bool { !sim.actors.iter().any(|a| self.near(a, 0.5) && !self.under(&self.now, a) && { let d = self.depth(to, a, 0.12); d > 0.0 && d > self.depth(&self.now, a, 0.12) + 1e-4 }) }
    /// Is anybody in front of a driving thing?
    fn person_ahead(&self, sim: &Sim) -> bool {
        let (lo, hi) = (self.lo * self.scale, self.hi * self.scale); let i = self.now.rot.inverse(); let ahead = self.spec.ahead;
        sim.actors.iter().any(|a| self.near(a, ahead) && { let p = i * (a.mv.pos - self.now.pos); p.x > lo.x - 0.7 && p.x < hi.x + 0.7 && p.z < lo.z + 0.5 && p.z > lo.z - ahead && p.y > -2.5 && p.y < hi.y } && !self.under(&self.now, a))
    }
    /// Somebody in the part that has to stay empty?
    fn kept(&self, sim: &Sim) -> bool { let (Some(k), Way::Hinge { pivot, .. }) = (self.spec.keep, self.spec.way) else { return false }; let i = self.home.rot.inverse(); sim.actors.iter().any(|a| self.near(a, 0.5) && { let p = i * (a.mv.pos - self.home.pos) / self.scale - pivot; let (r, y, g) = (p.xz().length(), p.y + pivot.y, p.x.atan2(p.z)); (k.r[0]..k.r[1]).contains(&r) && y + a.mv.height() > k.y[0] && y < k.y[1] && (k.a[0]..k.a[1]).contains(&g) }) }
    /// Does a build piece reach into where these shapes will be a little later? `part` of 8. Along all edges and across all faces of every box.
    fn jammed(&self, sim: &Sim, ahead: f32, part: usize) -> bool {
        let p = self.pose(self.at + ahead, &sim.phys); let k = self.scale; let not = |o| !matches!(o, Owner::Piece(_));
        self.shapes.iter().skip(part).step_by(8).any(|s| { let Shape::Box { c, h, rot } = *s else { return false }; let v = |i: usize| p.pos + p.rot * ((c + rot * (h * vec3(if i & 1 > 0 { 1.0 } else { -1.0 }, if i & 2 > 0 { 1.0 } else { -1.0 }, if i & 4 > 0 { 1.0 } else { -1.0 }))) * k);
            (0..8usize).any(|i| (i + 1..8).any(|j| { let d = (i ^ j).count_ones(); if d > 2 { return false } let (a, b) = (v(i), v(j)); let l = a.distance(b); l > 0.05 && (sim.phys.raycast(a, (b - a) / l, l, not).is_some() || sim.phys.raycast(b, (a - b) / l, l, not).is_some()) })) }) }
    /// A wall, a tree, a build piece just in front of it?
    fn thing_ahead(&self, sim: &Sim) -> bool {
        let (lo, hi) = (self.lo * self.scale, self.hi * self.scale); let d = self.now.rot * Vec3::NEG_Z; let far = self.spec.ahead.min(3.0); let skip = |o| o == Owner::Terrain || o == Owner::Object(self.object);
        [0.6f32, 1.5].iter().any(|y| [lo.x + 0.1, 0.0, hi.x - 0.1].iter().any(|x| sim.phys.raycast(self.now.pos + self.now.rot * vec3(*x, *y, lo.z + 0.2), d, far, skip).is_some()))
    }
}
pub struct Movers { pub all: Vec<Mover>, /// true: who stands on a mover goes with it, see `rides`. Until pal_move does that, a mover waits, without a signal, while somebody stands on it
    pub carry: bool, shown: bool, begun: bool }
impl Movers {
    pub fn new(sim: &Sim, reg: &MeshRegistry, list: &[Spec]) -> Movers {
        let mut all = vec![]; for s in list { let Some(id) = reg.get(s.mesh) else { continue }; let a = reg.asset(id); if let Way::Hinge { stops, .. } = s.way { if stops.len() < 2 { continue } }
            for (i, o) in sim.world.objects.iter().enumerate().filter(|(_, o)| o.mesh == id) { let home = Pose { pos: o.pos, rot: o.rot }; let (mut lo, mut hi, mut shapes) = (a.min, a.max, a.shapes.clone()); let mut parts = vec![];
                for p in s.parts { let id = reg.get(p.mesh); let at = o.pos + o.rot * (p.at * o.scale); let own = id.and_then(|id| sim.world.objects.iter().position(|q| q.mesh == id && q.pos.distance_squared(at) < 0.5)).map(|i| i as u32); parts.push((id, own));
                    if let Some(id) = id { let q = reg.asset(id); lo = lo.min(q.min + p.at); hi = hi.max(q.max + p.at); for s in &q.shapes { let mut s = *s; match &mut s { Shape::Box { c, .. } | Shape::Sphere { c, .. } | Shape::Cyl { c, .. } => *c += p.at } shapes.push(s) } } }
                let mut arc = vec![]; if let Way::Ring { radii, .. } = s.way { let r = radii.max(Vec2::ONE); let on = |k: i32| Vec2::from_angle(k as f32 / 256.0 * std::f32::consts::TAU) * r; let mut l = 0.0; arc.push(l); for k in 1..=256 { l += on(k).distance(on(k - 1)); arc.push(l) } }
                let far = lo.abs().max(hi.abs()) * o.scale;
                let mut m = Mover { object: i as u32, spec: *s, shapes, scale: o.scale, home, lo, hi, reach: far.length(), parts, arc, at: 0.0, was_at: 0.0, speed: 0.0, now: home, was: home, fixed: home, stop: 0, moving: false, held: false, thing: false, jam: 0, clear: 0.0, again: 0.0, gone: false };
                // a driving thing starts at the point of its ring nearest to where it stands
                if let Way::Ring { .. } = s.way { let lap = m.lap(); let mut best = f32::MAX; let mut at = 0.0; for k in 0..256 { let x = lap * k as f32 / 256.0; let d = m.pose(x, &sim.phys).pos.distance_squared(o.pos); if d < best { best = d; at = x } } m.at = at; m.was_at = at; m.now = m.pose(at, &sim.phys); m.was = m.now }
                all.push(m) } }
        all.sort_by_key(|m| m.object); Movers { all, carry: false, shown: false, begun: false }
    }
    pub fn by_object(&self, object: u32) -> Option<&Mover> { self.all.binary_search_by_key(&object, |m| m.object).ok().map(|k| &self.all[k]) }
    pub fn offers(&self, a: &Actor, mut f: impl FnMut(UseOffer)) { if a.alive && a.mv.mode == MoveMode::Ground { for m in &self.all { if let Some(o) = m.lever() { if o.pos.distance_squared(a.center()) < 9.0 { f(o) } } } } }
    /// The Courier leaves: what was broken runs again from where it stood.
    pub(crate) fn restore(&mut self) { for m in &mut self.all { m.gone = false } }
    /// Somebody pulled the lever.
    pub fn pull(&mut self, sim: &mut Sim, actor: ActorId, object: u32) { let Ok(k) = self.all.binary_search_by_key(&object, |m| m.object) else { return }; let m = &mut self.all[k]; let what = m.spec.what; if m.lever().is_none() { return } let Way::Hinge { stops, .. } = m.spec.way else { return }; m.stop = (m.stop + 1) % stops.len() as u8; m.moving = true; m.held = false; m.clear = CLEAR; let pos = m.middle(); sim.events.push(GameEvent::Living(LivingEvent::MoverStart { object, what, pos, actor: Some(actor) })) }
    /// Before the sim's step, so that everybody meets it where it is.
    pub fn step(&mut self, sim: &mut Sim) {
        // from now on the body carries the colliders of its parts
        if !self.begun { self.begun = true; for i in self.all.iter().flat_map(|m| m.parts.iter().filter_map(|p| p.1)) { if let Some(o) = sim.objects.get_mut(i as usize) { for c in o.colliders.drain(..) { sim.phys.remove(c) } } } } let carry = self.carry;
        for m in self.all.iter_mut().filter(|m| !m.gone) { let (object, what) = (m.object, m.spec.what); if !sim.objects.get(object as usize).is_some_and(|o| o.alive) { m.gone = true; continue } m.was = m.now; m.was_at = m.at;
            let ring = matches!(m.spec.way, Way::Ring { .. }); if ring && !m.moving && matches!(m.spec.start, Start::Always) { m.moving = true; m.clear = CLEAR; let pos = m.middle(); sim.events.push(GameEvent::Living(LivingEvent::MoverStart { object, what, pos, actor: None })) }
            if !m.moving { continue }
            if ring && (sim.tick + object as u64) % 8 == 0 { m.thing = m.thing_ahead(sim) } let ridden = !carry && m.ridden(sim); if !ring { let part = (sim.tick % 8) as usize; let near = sim.build.pieces.values().any(|p| ((p.key.cell.as_vec3() + 0.5) * vec3(5.0, 4.0, 5.0)).distance_squared(m.home.pos) < (m.reach + 6.0).powi(2)); let way = match m.spec.way { Way::Hinge { stops, .. } => stops.get(m.stop as usize).copied().unwrap_or(0.0) - m.at, _ => 0.0 }; let hit = near && way != 0.0 && m.jammed(sim, way.clamp(-0.1, 0.1), part); m.jam = m.jam & !(1 << part) | (hit as u8) << part }
            let clear = !ridden && if ring { !(m.thing || m.person_ahead(sim)) } else { m.jam == 0 && !m.kept(sim) }; let gain = m.spec.speed * 0.8 * DT; let target = match m.spec.way { Way::Hinge { stops, .. } => stops.get(m.stop as usize).copied().unwrap_or(0.0), _ => 0.0 };
            let mut ok = clear; if clear && (!m.held || m.clear >= CLEAR) {
                m.speed = (m.speed + gain).min(m.spec.speed); let (next, end) = if ring { ((m.at + m.speed * DT) % m.lap().max(1.0), false) } else { let left = target - m.at; let v = m.speed.min((2.0 * m.spec.speed * 0.8 * left.abs()).sqrt().max(m.spec.speed * 0.06)); let d = v * DT; if left.abs() <= d { (target, true) } else { (m.at + d * left.signum(), false) } };
                let to = m.pose(next, &sim.phys); if m.free(&to, sim) { m.at = next; m.now = to; if m.held { m.held = false; let pos = m.middle(); sim.events.push(GameEvent::Living(LivingEvent::MoverStart { object, what, pos, actor: None })) } if end { m.moving = false; m.speed = 0.0; let (pos, stop) = (m.middle(), m.stop); sim.events.push(GameEvent::Living(LivingEvent::MoverRest { object, what, pos, stop })) } } else { ok = false } }
            if ok { m.clear += DT } else { m.clear = 0.0; m.speed = 0.0; if !m.held { m.held = true; m.again = 0.0 } }
            if m.held { m.again -= DT; if m.again <= 0.0 && !ok && !ridden { m.again = AGAIN; let pos = m.middle(); sim.events.push(GameEvent::Living(LivingEvent::MoverHold { object, what, pos })) } }
            // colliders follow every tick when somebody is near, else in steps nobody sees
            let off = m.now.pos.distance(m.fixed.pos) + m.now.rot.angle_between(m.fixed.rot) * m.reach; if off > 0.0 && (off > 0.25 || !m.moving || sim.actors.iter().any(|a| m.near(a, 12.0))) { m.fixed = m.now; let Some(o) = sim.objects.get_mut(object as usize) else { continue }; for c in o.colliders.drain(..) { sim.phys.remove(c) } for s in &m.shapes { o.colliders.push(sim.phys.add(s, m.now.pos, m.now.rot, m.scale, Owner::Object(object))) } }
        }
    }
    /// Who stands on something that moved in this tick: (actor, object, how far the floor under their feet went, how far it turned to the left). After `step`, before the sim's step.
    pub fn rides(&self, sim: &Sim, mut f: impl FnMut(ActorId, u32, Vec3, f32)) {
        for m in self.all.iter().filter(|m| !m.gone && m.now != m.was) { for a in &sim.actors { if !m.near(a, 0.5) || !m.under(&m.was, a) { continue } let p = a.mv.pos;
            let (x, y) = (m.was.rot * Vec3::NEG_Z, m.now.rot * Vec3::NEG_Z); let turn = (-y.x).atan2(-y.z) - (-x.x).atan2(-x.z); f(a.id, m.object, m.was.carry(&m.now, p) - p, (turn + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI) } }
    }
    /// For the running sounds, every frame: all that move or wait with the engine on. What rests at a stop is left out.
    pub fn sounds(&self, mut f: impl FnMut(MoverNoise)) { for m in self.all.iter().filter(|m| m.moving && !m.gone) { let share = if m.held { 0.0 } else { (m.speed / m.spec.speed.max(1e-3)).clamp(0.0, 1.0) }; let pos = m.middle(); let was = m.was.carry(&m.now, pos); f(MoverNoise { object: m.object, what: m.spec.what, pos, vel: (was - pos) / DT, share, held: m.held }) } }
    /// The static copies are hidden once, from then on `draw` shows them.
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { if !self.shown { self.shown = true; for m in &self.all { f(m.object, false); for p in &m.parts { if let Some(o) = p.1 { f(o, false) } } } } }
    pub fn draw(&self, eye: Vec3, range: f32, alpha: f32, mut f: impl FnMut(Drawn), mesh: impl Fn(u32) -> Option<MeshId>) { let k = alpha.clamp(0.0, 1.0); let range = range.max(600.0);
        for m in self.all.iter().filter(|m| !m.gone) { let pos = m.was.pos.lerp(m.now.pos, k); if pos.distance_squared(eye) > range * range { continue } let rot = m.was.rot.slerp(m.now.rot, k); let Some(id) = mesh(m.object) else { continue }; f(Drawn { object: m.object, mesh: id, pos, rot });
            let lap = m.lap(); let step = { let d = m.at - m.was_at; if lap > 0.0 && d < -lap * 0.5 { d + lap } else { d } }; let at = m.was_at + step * k; for (p, (id, own)) in m.spec.parts.iter().zip(&m.parts) { if let Some(id) = *id { f(Drawn { object: own.unwrap_or(m.object), mesh: id, pos: pos + rot * (p.at * m.scale), rot: rot * Quat::from_axis_angle(p.axis.normalize_or(Vec3::X), (at * p.rate) % std::f32::consts::TAU) }) } } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for m in &self.all { u(m.at.to_bits() as u64); u(m.speed.to_bits() as u64); u(m.stop as u64 | (m.moving as u64) << 8 | (m.held as u64) << 9 | (m.gone as u64) << 10) } }
}
