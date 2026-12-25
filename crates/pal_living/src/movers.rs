//! Big slow things that move by themselves: a harvester on its rounds, a drum that a lever turns. One system for all of them.
//!
//! The world places an ordinary object, and it is complete when it stands still. If its mesh is named in a list of [`Spec`]s, this takes it over: it turns
//! about a hinge or drives along a way, and its colliders go with it. It never touches anybody: before each tick it looks whether its next place is free,
//! and if not it stops, says so (`MoverHold`, a horn or a creak) and waits until the way has been clear for a moment. Nothing here can crush, trap or hurt.
//! Only the harvester does not wait for ever: see [`USHER`].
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
    Ring { centre: Vec2, radii: Vec2, turn: f32 },
    /// Once inwards, from where the world placed it (on the ellipse `radii`): `step` further in after every round until it is `inset` further in, then one last round, and it rests.
    /// The nearer to the middle, the rounder the ends, so that it can still turn there
    Rounds { centre: Vec2, radii: Vec2, turn: f32, step: f32, inset: Vec2 },
    /// Two of the same mesh on one rope, placed at opposite ends: when one goes up, the other comes down. `by` = from the lower to the upper place, `rest` = seconds at each end.
    /// Both ways have to be free, else both wait. What the world has put on them rides along, a locker too (`Cargo`)
    Pair { by: Vec3, rest: f32 } }
#[derive(Clone, Copy, Debug)]
pub enum Start { /// never rests
    Always,
    /// something else opens it (`Movers::signal`), once. It stands at its first stop until then
    Signal,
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
/// The one switch: what runs in a match. `&[]`: everything stays parked as the world placed it and no wheat falls.
pub const RUNNING: &[Spec] = LIST;
/// Who stands on something that moves goes with it (`take_along`).
pub const CARRY: bool = true;
/// All movers of the island, by mesh. A mesh nobody has placed or built does nothing.
pub const LIST: &[Spec] = &[
    // the great dish in the east on its drum: the lever on the gallery turns the drum's opening to the door and the bowl from the ships to the boats
    Spec { keep: Some(Keep { r: [4.7, 6.2], y: [3.9, 7.5], a: [0.0, 1.135] }), mesh: "east/drum", what: MoverKind::Drum, way: Way::Hinge { pivot: Vec3::ZERO, axis: Vec3::Y, stops: &[0.0, -0.8244] }, speed: 0.078, ahead: 0.0, start: Start::Use { at: Vec3::new(1.95, 5.7, 6.3), title: "Dish", verb: "Turn" }, parts: &[] },
    // Old Patience, the driverless harvester: round the great wheat, north on its east side, and into it, ring by ring (`harvest`). In the middle stands a locker:
    // the last strip round it is left. Wheels and reel: the top goes forward
    Spec { keep: None, mesh: "farm/patience", what: MoverKind::Harvester, way: Way::Rounds { centre: Vec2::new(-157.2, 413.5), radii: Vec2::new(48.0, 28.0), turn: 1.0, step: 5.8, inset: Vec2::new(41.0, 3.5) }, speed: 1.15, ahead: 6.0, start: Start::Always, parts: &[
        Part { mesh: "farm/patience_reel", at: Vec3::new(0.0, 1.32, -4.05), axis: Vec3::X, rate: -2.73 }, Part { mesh: "farm/patience_front", at: Vec3::new(0.0, 0.98, -0.95), axis: Vec3::X, rate: -1.0 / 0.98 }, Part { mesh: "farm/patience_rear", at: Vec3::new(0.0, 0.56, 2.75), axis: Vec3::X, rate: -1.0 / 0.56 }] },
    // Gritstone's Balance: one up, one down, the same places the world gives them (`r_quill::balance`)
    // the strong-room in the city: placed ajar, shut in a match until the bells have rung (`bells`)
    Spec { keep: None, mesh: crate::bells::DOOR, what: MoverKind::Drum, way: Way::Hinge { pivot: Vec3::ZERO, axis: Vec3::Y, stops: &[0.21, -1.69] }, speed: 0.5, ahead: 0.0, start: Start::Signal, parts: &[] },
    Spec { keep: None, mesh: "quill/balance_wagon", what: MoverKind::Wagon, way: Way::Pair { by: Vec3::new(0.0, 37.4 * 20.4 / 46.0, -37.4), rest: 12.0 }, speed: 1.6, ahead: 1.2, start: Start::Always, parts: &[] },
];
/// Something that rides on a mover: an object of the world with its own colliders, or a locker of the sim. Place and turn as seen from the mover.
#[derive(Clone, Debug)]
struct Cargo { what: Owner, mesh: Option<MeshId>, pos: Vec3, rot: Quat, scale: f32, shapes: Vec<Shape>, gone: bool }

/// It goes on after the way has been clear this long, and repeats its signal this often while it waits
const CLEAR: f32 = 1.5; const AGAIN: f32 = 6.0; /// after so many seconds of waiting the horn sounds only every half minute
const PATIENT: f32 = 20.0; /// so long the harvester waits before something that somebody built; then she leans on it, with so much force twice a second
const LEAN: f32 = 8.0; const FORCE: f32 = 30.0; /// a bot that stands in front of her steps aside after so long
const ASIDE: f32 = 1.5; /// Somebody stays in front of the harvester: after so many seconds she sounds the horn once more, `CLEAR` later she goes on all the same and moves them out of her lane, slower than a
/// walk. She drives into nobody: where there is no room to be moved to she waits as before. `f32::INFINITY`: she waits for ever
pub const USHER: f32 = 2.5; const SHOVE: f32 = 1.5; /// from this far off her reel
const TOUCH: f32 = 0.5; /// and she keeps at it until he is this far away: in a bend her tail comes back to him
const LEAVE: f32 = 1.3;
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pose { pub pos: Vec3, pub rot: Quat }
impl Pose { /// where a point goes that is fixed to the thing, from this pose to another
    pub fn carry(&self, to: &Pose, p: Vec3) -> Vec3 { to.pos + to.rot * (self.rot.inverse() * (p - self.pos)) }
    /// How the floor under `p` goes along, and how far it turns to the left.
    fn floor(&self, to: &Pose, p: Vec3) -> (Vec3, f32) { let (x, y) = (self.rot * Vec3::NEG_Z, to.rot * Vec3::NEG_Z); let turn = (-y.x).atan2(-y.z) - (-x.x).atan2(-x.z); (self.carry(to, p) - p, (turn + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI) } }
/// What a machine is doing.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Doing { /// at a stop, or parked
    #[default] Rests, /// for people or things in its way
    Waits, Drives }
/// All that a match knows about a machine beyond the world itself: with the tick it says where the machine is (`Mover::place`). It changes only when something is decided,
/// so this is what the network carries.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct MoverState { pub doing: Doing, /// how far along its way (metres, or radians of a hinge) when that began
    pub at: f32, /// the tick in which it began; may lie ahead: the brake is off, a moment later it rolls
    pub since: u32, /// the stop it goes to or rests at
    pub stop: u8, pub gone: bool }
#[derive(Clone, Debug)]
pub struct Mover { pub object: u32, state: MoverState, pub spec: Spec, shapes: Vec<Shape>, scale: f32, home: Pose, lo: Vec3, hi: Vec3, reach: f32, /// mesh, and the object of the world it was placed as
    parts: Vec<(Option<MeshId>, Option<u32>)>, /// metres along the ring at 256 even angles
    arc: Vec<f32>, /// a way that is driven once, as points `PACE` apart
    way: Vec<Vec2>, full: f32,
    /// way along the ring or angle of the hinge, now and a tick ago
    pub at: f32, was_at: f32, pub speed: f32, pub now: Pose, pub was: Pose, fixed: Pose, /// `state` once more, spelled out
    pub stop: u8, pub moving: bool, pub held: bool, /// from here on only who decides uses it. A thing in front, looked for every 8 ticks: it does not come running
    pub thing: Option<Owner>, /// seconds it has waited at a stretch
    pub stood: f32, /// she has waited long enough and goes on, whoever lies there
    pub ushers: bool, /// the same for build pieces round a hinge: an eighth of the shapes a tick
    jam: u8, clear: f32, again: f32, pub gone: bool, /// the other wagon of a pair: its place in `Movers::all`; the way from home to the other end
    mate: Option<usize>, by: Vec3, cargo: Vec<Cargo> }
impl Mover {
    /// What it is doing, for the network.
    pub fn state(&self) -> MoverState { self.state }
    /// Where the way ends that it is on, if it ends.
    fn goal(&self, stop: u8) -> Option<f32> { match self.spec.way { Way::Ring { .. } => None, Way::Rounds { .. } => Some(self.whole()), Way::Hinge { stops, .. } => Some(stops.get(stop as usize).copied().unwrap_or(0.0)), Way::Pair { .. } => Some(if stop == 1 { self.by.length() } else { 0.0 }) } }
    /// The rule of the way: how far along it, and how fast, in tick `tick`. Follows from the state alone, the same wherever it is asked.
    pub fn place(&self, s: &MoverState, tick: u64) -> (f32, f32) {
        if s.doing != Doing::Drives { return (s.at, 0.0) } let v = self.spec.speed; let a = v * if matches!(self.spec.way, Way::Pair { .. }) { 0.5 } else { 0.8 }; let t = tick.saturating_sub(s.since as u64) as f32 * DT;
        match self.goal(s.stop) { None => { let (d, v) = run(t, v, a, f32::INFINITY); ((s.at + d) % self.lap().max(1.0), v) } Some(goal) => { let left = goal - s.at; let (d, v) = run(t, v, a, left.abs()); if d >= left.abs() { (goal, 0.0) } else { (s.at + d * left.signum(), v) } } }
    }
    /// The state changes: from where it is, in this tick.
    fn turn_to(&mut self, doing: Doing, tick: u64) { self.state = MoverState { doing, at: self.at, since: tick as u32, ..self.state }; self.stop = self.state.stop; self.moving = doing != Doing::Rests; self.held = doing == Doing::Waits }
    fn pose(&self, at: f32, phys: &PhysWorld) -> Pose { match self.spec.way {
        Way::Pair { .. } => Pose { pos: self.home.pos + self.by.normalize_or_zero() * at, rot: self.home.rot },
        Way::Hinge { pivot, axis, .. } => { let q = Quat::from_axis_angle(axis.normalize_or(Vec3::Y), at); let rot = self.home.rot * q; Pose { pos: self.home.pos + self.home.rot * (pivot * self.scale) - rot * (pivot * self.scale), rot } }
        Way::Ring { .. } | Way::Rounds { .. } => { let on = |s: f32| self.on(s); let l = ((self.hi.z - self.lo.z) * 0.32 * self.scale).max(0.6); let w = ((self.hi.x - self.lo.x) * 0.35 * self.scale).max(0.4);
            let (f, b) = (on(at + l), on(at - l)); let g = |p: Vec2| vec3(p.x, phys.ground(p.x, p.y), p.y); let (f, b) = (g(f), g(b)); let d = (f - b).normalize_or(Vec3::NEG_Z); let side = vec3(-d.z, 0.0, d.x).normalize_or(Vec3::X); let c = on(at); let (r, k) = (g(c + side.xz() * w), g(c - side.xz() * w));
            let right = (r - k).normalize_or(side); let up = right.cross(d).normalize_or(Vec3::Y); let right = d.cross(up).normalize_or(side); Pose { pos: vec3(c.x, (f.y + b.y + r.y + k.y) * 0.25, c.y), rot: Quat::from_mat3(&glam::Mat3::from_cols(right, up, -d)) } } } }
    /// The point of a driving thing's way after so many metres.
    pub fn on(&self, s: f32) -> Vec2 { match self.spec.way { Way::Ring { centre, radii, turn } => { let a = self.angle(s) * -turn; centre + vec2(a.cos(), a.sin()) * radii } Way::Hinge { .. } | Way::Pair { .. } => self.home.pos.xz(),
        Way::Rounds { .. } => { let n = self.way.len(); let (Some(first), Some(last)) = (self.way.first(), self.way.last()) else { return self.home.pos.xz() }; if n < 2 { return *first } let k = s / PACE;
            // straight on beyond both ends
            if k <= 0.0 { return *first + (*first - self.way[1]) * -k } if k >= (n - 1) as f32 { return *last + (*last - self.way[n - 2]) * (k - (n - 1) as f32) } let i = k as usize; self.way[i].lerp(self.way[(i + 1).min(n - 1)], k - i as f32) } } }
    /// Metres between the two ends of a wagon's track, else 0.
    pub fn by_len(&self) -> f32 { self.by.length() }
    /// How long the rounds would be if nothing ended them early.
    pub fn planned(&self) -> f32 { self.full }
    /// Metres of a way that is driven once, else 0.
    pub fn whole(&self) -> f32 { self.way.len().saturating_sub(1) as f32 * PACE }
    /// Half its width, and how far its front is before its middle: the reel.
    pub fn front(&self) -> (f32, f32) { ((self.hi.x - self.lo.x) * 0.5 * self.scale, -self.lo.z * self.scale) }
    /// metres round the ring, or 0
    fn lap(&self) -> f32 { self.arc.last().copied().unwrap_or(0.0) }
    /// the angle of the ellipse after so many metres, so that it goes equally fast everywhere
    fn angle(&self, s: f32) -> f32 { let s = s.rem_euclid(self.lap().max(1.0)); let k = self.arc.partition_point(|a| *a <= s).clamp(1, self.arc.len().max(2) - 1); let (Some(a), Some(b)) = (self.arc.get(k - 1), self.arc.get(k)) else { return 0.0 }; (k as f32 - 1.0 + (s - a) / (b - a).max(1e-6)) / 256.0 * std::f32::consts::TAU }
    /// Where the next step would take it, from standing too.
    fn next(&self, tick: u64) -> f32 { let s = if self.held { MoverState { doing: Doing::Drives, at: self.at, since: tick.saturating_sub(6) as u32, ..self.state } } else { self.state }; self.place(&s, tick).0 }
    /// Drives on, waits, sets off again after a clear moment, or has arrived. `free`: may it go so far along its way? Is the way clear?
    fn onward(&mut self, clear: bool, sim: &mut Sim, free: impl Fn(&Mover, f32, &Sim) -> bool) -> bool {
        let tick = sim.tick; let next = self.next(tick); let mut ok = clear; if clear && (!self.held || self.clear >= CLEAR) { ok = next == self.at || free(self, next, sim) }
        if !ok { self.clear = 0.0; self.stood += DT; if !self.held { self.turn_to(Doing::Waits, tick) } return false }
        self.clear += DT; if self.held { self.stood += DT; if self.clear > CLEAR { self.turn_to(Doing::Drives, tick); self.tell(sim, |object, what, pos| LivingEvent::MoverStart { object, what, pos, actor: None }) } return true }
        // forgotten while it drives, not at the first centimetre: else somebody beside it could hold it up again and again
        self.stood = (self.stood.min(PATIENT) - 4.0 * DT).max(0.0); if self.goal(self.stop) == Some(next) { self.turn_to(Doing::Rests, tick); self.state.at = next; let stop = self.stop; self.tell(sim, |object, what, pos| LivingEvent::MoverRest { object, what, pos, stop }) } true
    }
    /// Horn or bell while it waits, again and again.
    fn signal(&mut self, blocked: bool, sim: &mut Sim) { self.again = (self.again - DT).max(0.0); if self.held { if self.again <= 0.0 && blocked { self.again = if self.stood > PATIENT { AGAIN * 5.0 } else { AGAIN }; self.tell(sim, |object, what, pos| LivingEvent::MoverHold { object, what, pos }) } } }
    fn tell(&self, sim: &mut Sim, e: impl FnOnce(u32, MoverKind, Vec3) -> LivingEvent) { sim.events.push(GameEvent::Living(e(self.object, self.spec.what, self.middle()))) }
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
    /// Is anybody on foot so close to her?
    fn beside(&self, sim: &Sim, off: f32) -> bool { sim.actors.iter().any(|a| self.near(a, 0.5) && !self.under(&self.now, a) && self.depth(&self.now, a, off) > 0.0) }
    /// Everybody close to her goes to the nearer side, who is before her reel along with her too, on the ground and never into anything (`pal_move::nudge`).
    fn usher(&self, sim: &mut Sim) {
        let r = self.now.rot; let go = self.spec.speed * 1.15; for i in 0..sim.actors.len() { let a = &sim.actors[i]; if !self.near(a, 0.5) || self.under(&self.now, a) || self.depth(&self.now, a, TOUCH) <= 0.0 { continue }
            let p = r.inverse() * (a.mv.pos - self.now.pos); let side = if p.x < 0.0 { -SHOVE } else { SHOVE }; let go = if p.z < self.lo.z * self.scale + 0.5 { -go } else { 0.0 }; for v in [vec3(side, 0.0, go), vec3(0.0, 0.0, go), vec3(side, 0.0, 0.0)] { if pal_move::nudge(&mut sim.actors[i].mv, (r * v).xz() * DT, &sim.phys) { break } } }
    }
    /// May a wagon go on to `next`? Nobody and nothing there, nor a step further on.
    fn track_free(&self, next: f32, sim: &Sim) -> bool {
        let dir = if self.stop == 1 { 1.0 } else { -1.0 }; let whole = self.by.length(); let far = (next + dir * self.spec.ahead).clamp(0.0, whole);
        if !self.free(&self.pose(next, &sim.phys), sim) || !self.free(&self.pose(far, &sim.phys), sim) { return false }
        // vehicles and what players built; the island itself leaves the track free
        let go = self.by.normalize_or_zero() * dir; let half = (self.hi.z - self.lo.z) * 0.5 * self.scale; let skip = |o| matches!(o, Owner::Terrain | Owner::Object(_) | Owner::Prop(_));
        !(0..6).any(|k| { let from = self.now.pos + self.now.rot * (vec3([self.lo.x + 0.15, 0.0, self.hi.x - 0.15][k % 3], if k < 3 { 1.1 } else { 2.4 }, 0.0) * self.scale); sim.phys.raycast(from, go, half + 0.6 + self.spec.ahead, skip).is_some() })
    }
    /// Somebody in the part that has to stay empty?
    fn kept(&self, sim: &Sim) -> bool { let (Some(k), Way::Hinge { pivot, .. }) = (self.spec.keep, self.spec.way) else { return false }; let i = self.home.rot.inverse(); sim.actors.iter().any(|a| self.near(a, 0.5) && { let p = i * (a.mv.pos - self.home.pos) / self.scale - pivot; let (r, y, g) = (p.xz().length(), p.y + pivot.y, p.x.atan2(p.z)); (k.r[0]..k.r[1]).contains(&r) && y + a.mv.height() > k.y[0] && y < k.y[1] && (k.a[0]..k.a[1]).contains(&g) }) }
    /// Does a build piece reach into where these shapes will be a little later? `part` of 8. Along all edges and across all faces of every box.
    fn jammed(&self, sim: &Sim, ahead: f32, part: usize) -> bool {
        let p = self.pose(self.at + ahead, &sim.phys); let k = self.scale; let not = |o| !matches!(o, Owner::Piece(_));
        self.shapes.iter().skip(part).step_by(8).any(|s| { let Shape::Box { c, h, rot } = *s else { return false }; let v = |i: usize| p.pos + p.rot * ((c + rot * (h * vec3(if i & 1 > 0 { 1.0 } else { -1.0 }, if i & 2 > 0 { 1.0 } else { -1.0 }, if i & 4 > 0 { 1.0 } else { -1.0 }))) * k);
            (0..8usize).any(|i| (i + 1..8).any(|j| { let d = (i ^ j).count_ones(); if d > 2 { return false } let (a, b) = (v(i), v(j)); let l = a.distance(b); l > 0.05 && (sim.phys.raycast(a, (b - a) / l, l, not).is_some() || sim.phys.raycast(b, (a - b) / l, l, not).is_some()) })) }) }
    /// Something solid stands on the way of the rounds from the beginning (a wall that somebody added to the field): the way ends before it. She rests there, instead of
    /// waiting with her horn for the rest of the match.
    fn ends_before_things(&mut self, sim: &Sim) {
        let mut s = 0.0; while s < self.whole() { self.now = self.pose(s, &sim.phys); if self.thing_ahead(sim).is_some() { let keep = ((s - 2.0).max(0.0) / PACE) as usize + 1; self.way.truncate(keep); break } s += 0.25 }
    }
    /// A wall, a tree, a build piece just in front of it?
    fn thing_ahead(&self, sim: &Sim) -> Option<Owner> {
        let (lo, hi) = (self.lo * self.scale, self.hi * self.scale); let d = self.now.rot * Vec3::NEG_Z; let far = self.spec.ahead.min(3.0); let skip = |o| o == Owner::Terrain || matches!(o, Owner::Object(i) if i == self.object || self.parts.iter().any(|p| p.1 == Some(i)));
        [0.6f32, 1.5].iter().find_map(|y| [lo.x + 0.1, 0.0, hi.x - 0.1].iter().find_map(|x| sim.phys.raycast(self.now.pos + self.now.rot * vec3(*x, *y, lo.z + 0.2), d, far, skip).map(|h| h.owner)))
    }
}
pub struct Movers { pub all: Vec<Mover>, /// true: who stands on a mover goes with it, see `rides`. Until pal_move does that, a mover waits, without a signal, while somebody stands on it
    pub carry: bool, shown: bool, begun: bool, woke: bool }
impl Movers {
    pub fn new(sim: &Sim, reg: &MeshRegistry, list: &[Spec]) -> Movers {
        let mut all = vec![]; for s in list { let Some(id) = reg.get(s.mesh) else { continue }; let a = reg.asset(id); if let Way::Hinge { stops, .. } = s.way { if stops.len() < 2 { continue } }
            for (i, o) in sim.world.objects.iter().enumerate().filter(|(_, o)| o.mesh == id) { let home = Pose { pos: o.pos, rot: o.rot }; let (mut lo, mut hi, mut shapes) = (a.min, a.max, a.shapes.clone()); let mut parts = vec![];
                for p in s.parts { let id = reg.get(p.mesh); let at = o.pos + o.rot * (p.at * o.scale); let own = id.and_then(|id| sim.world.objects.iter().position(|q| q.mesh == id && q.pos.distance_squared(at) < 0.5)).map(|i| i as u32); parts.push((id, own));
                    if let Some(id) = id { let q = reg.asset(id); lo = lo.min(q.min + p.at); hi = hi.max(q.max + p.at); for s in &q.shapes { let mut s = *s; match &mut s { Shape::Box { c, .. } | Shape::Sphere { c, .. } | Shape::Cyl { c, .. } => *c += p.at } shapes.push(s) } } }
                let mut arc = vec![]; if let Way::Ring { radii, .. } = s.way { let r = radii.max(Vec2::ONE); let on = |k: i32| Vec2::from_angle(k as f32 / 256.0 * std::f32::consts::TAU) * r; let mut l = 0.0; arc.push(l); for k in 1..=256 { l += on(k).distance(on(k - 1)); arc.push(l) } }
                let far = lo.abs().max(hi.abs()) * o.scale; let way = if let Way::Rounds { centre, radii, turn, step, inset } = s.way { {
                    // she steers round what stands in the field: cleared stones, a rick, a wall
                    let wide = (lo.x.abs().max(hi.x.abs())) * o.scale + BESIDE; let own = |k: usize| k == i || parts.iter().any(|p: &(Option<MeshId>, Option<u32>)| p.1 == Some(k as u32)); let mut things: Vec<(Vec2, f32)> = vec![];
                    for (k, q) in sim.world.objects.iter().enumerate() { let d = (q.pos.xz() - centre).abs(); if own(k) || d.x > radii.x + 16.0 || d.y > radii.y + 16.0 || sim.objects.get(k).is_none_or(|s| s.colliders.is_empty()) { continue } let b = reg.asset(q.mesh); let r = b.min.xz().abs().max(b.max.xz().abs()).length() * q.scale; if b.max.y * q.scale < 0.4 || r > 12.0 { continue }
                        // stones of one heap count as one thing
                        if let Some(t) = things.iter_mut().find(|t| t.0.distance(q.pos.xz()) < 2.5) { let c = (t.0 + q.pos.xz()) * 0.5; t.1 = (t.1 + t.0.distance(c)).max(r + q.pos.xz().distance(c)); t.0 = c } else { things.push((q.pos.xz(), r)) } }
                    for t in &mut things { t.1 += wide } around(rounds(o.pos.xz(), centre, radii, turn, step, inset), centre, &things) } } else { vec![] };
                let mut m = Mover { object: i as u32, spec: *s, shapes, scale: o.scale, home, lo, hi, reach: far.length(), parts, arc, way, full: 0.0, at: 0.0, was_at: 0.0, state: MoverState::default(), speed: 0.0, now: home, was: home, fixed: home, stop: 0, moving: false, held: false, thing: None, stood: 0.0, ushers: false, jam: 0, clear: 0.0, again: 0.0, gone: false, mate: None, by: Vec3::ZERO, cargo: vec![] };
                // a driving thing starts at the point of its ring nearest to where it stands
                if let Way::Ring { .. } = s.way { let lap = m.lap(); let mut best = f32::MAX; let mut at = 0.0; for k in 0..256 { let x = lap * k as f32 / 256.0; let d = m.pose(x, &sim.phys).pos.distance_squared(o.pos); if d < best { best = d; at = x } } m.at = at; m.was_at = at; m.now = m.pose(at, &sim.phys); m.was = m.now } if let Way::Rounds { .. } = s.way { m.full = m.whole(); m.ends_before_things(sim); m.now = m.pose(0.0, &sim.phys); m.was = m.now }
                if let (Start::Signal, Way::Hinge { stops, .. }) = (s.start, s.way) { m.at = stops.first().copied().unwrap_or(0.0); m.was_at = m.at; m.now = m.pose(m.at, &sim.phys); m.was = m.now } m.state.at = m.at;
                all.push(m) } }
        all.sort_by_key(|m| m.object); pair_up(&mut all); for m in &mut all { if m.mate.is_some() { m.load(sim, reg) } } all.retain(|m| m.mate.is_some() || !matches!(m.spec.way, Way::Pair { .. })); pair_up(&mut all); Movers { all, carry: CARRY, shown: false, begun: false, woke: false }
    }
    pub fn by_object(&self, object: u32) -> Option<&Mover> { self.all.binary_search_by_key(&object, |m| m.object).ok().map(|k| &self.all[k]) }
    pub fn offers(&self, a: &Actor, mut f: impl FnMut(UseOffer)) { if a.alive && a.mv.mode == MoveMode::Ground { for m in &self.all { if let Some(o) = m.lever() { if o.pos.distance_squared(a.center()) < 9.0 { f(o) } } } } }
    /// The Courier leaves: what was broken runs again from where it stood.
    pub(crate) fn restore(&mut self) { for m in &mut self.all { m.gone = false; m.state.gone = false; for c in &mut m.cargo { c.gone = false } } }
    /// For scripts: puts what drives its way once (the harvester) so many metres along it.
    pub fn jump(&mut self, at: f32, phys: &PhysWorld) -> Option<Pose> { let m = self.all.iter_mut().find(|m| m.whole() > 0.0)?; let at = at.clamp(0.0, m.whole()); let p = m.pose(at, phys); m.at = at; m.was_at = at; m.now = p; m.was = p; m.turn_to(Doing::Rests, 0); Some(p) }
    /// Something elsewhere sets it off: on to its last stop.
    pub fn signal(&mut self, sim: &mut Sim, object: u32) { let Ok(k) = self.all.binary_search_by_key(&object, |m| m.object) else { return }; let m = &mut self.all[k]; let Way::Hinge { stops, .. } = m.spec.way else { return }; if m.gone || m.moving { return } m.state.stop = stops.len().saturating_sub(1) as u8; m.turn_to(Doing::Drives, sim.tick); let (what, pos) = (m.spec.what, m.middle()); sim.events.push(GameEvent::Living(LivingEvent::MoverStart { object, what, pos, actor: None })) }
    /// Somebody pulled the lever.
    pub fn pull(&mut self, sim: &mut Sim, actor: ActorId, object: u32) { let Ok(k) = self.all.binary_search_by_key(&object, |m| m.object) else { return }; if sim.phase == Phase::Lobby { return } let m = &mut self.all[k]; let what = m.spec.what; if m.lever().is_none() { return } let Way::Hinge { stops, .. } = m.spec.way else { return }; m.state.stop = (m.stop + 1) % stops.len() as u8; m.turn_to(Doing::Drives, sim.tick); let pos = m.middle(); sim.events.push(GameEvent::Living(LivingEvent::MoverStart { object, what, pos, actor: Some(actor) })) }
    /// Before the sim's step, so that everybody meets it where it is. While everybody waits for the Courier nothing drives: the island is the same afterwards as without the wait.
    pub fn step(&mut self, sim: &mut Sim) { if sim.phase == Phase::Lobby { return } self.decide(sim); self.go_on(sim) }
    /// Everything that is up to somebody: who sets off, who waits for whom, who has arrived. Only where the match is run; it changes states and tells events, `go_on` moves.
    pub fn decide(&mut self, sim: &mut Sim) {
        let tick = sim.tick; if !self.woke { self.woke = true; for m in &mut self.all { m.state.since = tick as u32 } }
        for m in &mut self.all { if !m.gone && !sim.objects.get(m.object as usize).is_some_and(|o| o.alive) { m.gone = true; m.turn_to(Doing::Rests, tick); m.state.gone = true } }
        for k in 0..self.all.len() { if let Some(j) = self.all[k].mate.filter(|j| *j > k) { self.pair(sim, k, j) } } let carry = self.carry;
        for m in self.all.iter_mut().filter(|m| !m.gone && m.mate.is_none()) {
            let ring = !matches!(m.spec.way, Way::Hinge { .. }); let done = matches!(m.spec.way, Way::Rounds { .. }) && m.at >= m.whole(); if ring && !m.moving && !done && matches!(m.spec.start, Start::Always) { m.turn_to(Doing::Drives, tick); m.tell(sim, |object, what, pos| LivingEvent::MoverStart { object, what, pos, actor: None }) }
            if !m.moving { continue }
            if ring && (tick + m.object as u64) % 8 == 0 { m.thing = m.thing_ahead(sim) } let ridden = !carry && m.ridden(sim); if !ring { let part = (tick % 8) as usize; let near = sim.build.pieces.values().any(|p| ((p.key.cell.as_vec3() + 0.5) * vec3(5.0, 4.0, 5.0)).distance_squared(m.home.pos) < (m.reach + 6.0).powi(2)); let way = m.goal(m.stop).unwrap_or(0.0) - m.at; let hit = near && way != 0.0 && m.jammed(sim, way.clamp(-0.1, 0.1), part); m.jam = m.jam & !(1 << part) | (hit as u8) << part }
            let ahead = ring && m.person_ahead(sim); if matches!(m.spec.what, MoverKind::Harvester) { let was = m.ushers; m.ushers = (ahead || (was || m.held) && m.beside(sim, if was { LEAVE } else { TOUCH })) && m.thing.is_none() && !ridden && (was || m.held && m.stood > USHER); if m.ushers { if !was && m.again < AGAIN - USHER * 0.9 { m.again = AGAIN; m.tell(sim, |object, what, pos| LivingEvent::MoverHold { object, what, pos }) } m.usher(sim) } }
            let clear = !ridden && if ring { !(m.thing.is_some() || ahead && !m.ushers) } else { m.jam == 0 && !m.kept(sim) }; let ok = m.onward(clear, sim, |m, at, sim| m.free(&m.pose(at, &sim.phys), sim));
            if !ok { if let (MoverKind::Harvester, Some(o @ Owner::Piece(_)), true) = (m.spec.what, m.thing, m.stood > LEAN && tick % 30 == 0) { let p = m.now.pos + m.now.rot * vec3(0.0, 1.0, m.lo.z * m.scale); sim.harm_solid(o, FORCE, p) } }
            m.signal(!ok && !ridden, sim);
        }
    }
    /// Two wagons on one rope do the same at the same time. `at` = metres from where the world placed it, the same for both.
    fn pair(&mut self, sim: &mut Sim, k: usize, j: usize) {
        let Way::Pair { rest, .. } = self.all[k].spec.way else { return }; let both = [k, j]; let tick = sim.tick;
        // a wagon is broken: the rope is loose, the other one stays where it is
        if both.iter().any(|i| self.all[*i].gone) { for i in both { if self.all[i].moving { self.all[i].turn_to(Doing::Rests, tick) } } return }
        if !self.all[k].moving { if tick.saturating_sub(self.all[k].state.since as u64) as f32 * DT < rest { return }
            // the brake comes off with a clank, a moment later they roll
            for i in both { let m = &mut self.all[i]; m.state.stop ^= 1; m.turn_to(Doing::Drives, tick); m.state.since += (CLEAR / DT) as u32; m.tell(sim, |object, what, pos| LivingEvent::MoverStart { object, what, pos, actor: None }) } return }
        let carry = self.carry; let clear = both.iter().all(|i| { let m = &self.all[*i]; let next = m.next(tick); (carry || !m.ridden(sim)) && m.track_free(next, sim) }); for i in both { let ok = self.all[i].onward(clear, sim, |_, _, _| true); self.all[i].signal(!ok, sim) }
    }
    /// Moves everything to where its state puts it in this tick, with colliders, lockers and what lies on it. Server and client both.
    pub fn go_on(&mut self, sim: &mut Sim) {
        // from now on the body carries the colliders of its parts
        if !self.begun { self.begun = true; for i in self.all.iter().flat_map(|m| m.parts.iter().filter_map(|p| p.1)) { if let Some(o) = sim.objects.get_mut(i as usize) { for c in o.colliders.drain(..) { sim.phys.remove(c) } } } for m in self.all.iter_mut().filter(|m| matches!(m.spec.start, Start::Signal)) { m.fixed = m.now; m.solid(sim) } }
        for m in self.all.iter_mut().filter(|m| !m.gone) {
            m.was = m.now; m.was_at = m.at; let (at, speed) = m.place(&m.state, sim.tick); m.speed = speed; if at != m.at { m.at = at; m.now = m.pose(at, &sim.phys); m.haul(sim) }
            // colliders follow every tick when somebody is near, else in steps nobody sees
            let off = m.now.pos.distance(m.fixed.pos) + m.now.rot.angle_between(m.fixed.rot) * m.reach; if off > 0.0 && (off > 0.25 || !m.moving || sim.actors.iter().any(|a| m.near(a, 12.0))) { m.fixed = m.now; m.solid(sim) }
        }
    }
    /// Client: what machine `k` of `all` does, as the server has it. If it stands somewhere else than we thought, it goes there at once, with its colliders and whoever stands on
    /// it. No events, nothing is decided.
    pub fn set_state(&mut self, sim: &mut Sim, k: usize, state: MoverState) {
        self.woke = true; let Some(m) = self.all.get_mut(k) else { return }; if m.state == state || !state.at.is_finite() { return } m.state = state; m.stop = state.stop; m.moving = state.doing != Doing::Rests; m.held = state.doing == Doing::Waits; m.gone = state.gone; if m.gone { return }
        let (at, speed) = m.place(&m.state, sim.tick); m.speed = speed; if at == m.at { return } let to = m.pose(at, &sim.phys); let on: Vec<usize> = (0..sim.actors.len()).filter(|i| sim.actors.get(*i).is_some_and(|a| m.near(a, 0.5) && m.under(&m.now, a))).collect();
        for i in on { if let Some(a) = sim.actors.get_mut(i) { a.mv.pos = m.now.carry(&to, a.mv.pos) } } m.was = m.now; m.now = to; m.at = at; m.haul(sim); m.fixed = to; m.solid(sim); m.was = to; m.was_at = at;
    }
    /// Who stands on something that moved in this tick: (actor, object, how far the floor under their feet went, how far it turned to the left). After `step`, before the sim's step.
    pub fn rides(&self, sim: &Sim, mut f: impl FnMut(ActorId, u32, Vec3, f32)) { for a in &sim.actors { if let Some((o, by, turn)) = self.ride(a) { f(a.id, o, by, turn) } } }
    fn ride(&self, a: &Actor) -> Option<(u32, Vec3, f32)> { let m = self.all.iter().find(|m| !m.gone && m.now != m.was && m.near(a, 0.5) && m.under(&m.was, a))?; let (by, turn) = m.was.floor(&m.now, a.mv.pos); Some((m.object, by, turn)) }
    /// Client, when it plays a tick again: how the floor under `a` moves in tick `tick`, wherever the machine is drawn now. (metres, radians to the left)
    pub fn floor(&self, sim: &Sim, a: &Actor, tick: u64) -> Option<(Vec3, f32)> {
        self.all.iter().filter(|m| m.moving && !m.gone && m.near(a, 1.5)).find_map(|m| { let (x, y) = (m.place(&m.state, tick.saturating_sub(1)).0, m.place(&m.state, tick).0); if x == y { return None } let (x, y) = (m.pose(x, &sim.phys), m.pose(y, &sim.phys)); m.under(&x, a).then(|| x.floor(&y, a.mv.pos)) })
    }
    /// The way out, to the nearer side: for somebody in front of a harvester that waits or close beside her, and at any time for somebody in the pocket between her reel and her wheels
    /// (who pushes against her there sets her free for moments, so how long she stood says nothing). Not for riders: they stand higher.
    pub fn aside(&self, sim: &Sim, a: &Actor) -> Option<Vec3> {
        self.all.iter().filter(|m| m.moving && !m.gone && matches!(m.spec.what, MoverKind::Harvester) && m.near(a, m.spec.ahead + 2.0)).find_map(|m| {
            let p = m.now.rot.inverse() * (a.mv.pos - m.now.pos); let (lo, hi) = (m.lo * m.scale, m.hi * m.scale); if p.x < lo.x - 0.9 || p.x > hi.x + 0.9 { return None }
            let front = m.held && m.stood > ASIDE && p.z < lo.z * 0.3 && p.z > lo.z - m.spec.ahead - 2.0 && p.y.abs() < 2.5; let pocket = p.z > lo.z + 0.3 && p.z < lo.z * 0.3 + 0.5 && p.y.abs() < 1.0;
            // beside her body, where she would take somebody along in a bend
            let flank = m.held && m.stood > ASIDE && p.z >= lo.z * 0.3 && p.z < hi.z + 0.6 && p.x.abs() < 2.4 && p.y.abs() < 1.0;
            if !(front || pocket || flank) { return None }
            // to the nearer side; if something stands there, away from her instead: forward of the reel, back along her body
            let out = vec3(if p.x < 0.0 { -1.0 } else { 1.0 }, 0.0, 0.0); let ways = [out, if front { Vec3::NEG_Z } else if flank { Vec3::Z } else { -out }, if front { -out } else { out }].map(|d| m.now.rot * d);
            let open = |d: &Vec3| [0.5, 1.2].iter().all(|h| sim.phys.raycast(a.mv.pos + Vec3::Y * *h, *d, pal_move::RADIUS + 0.45, |_| false).is_none_or(|t| t.nrm.y > 0.7)); Some(ways.into_iter().find(open).unwrap_or(ways[0])) })
    }
    /// Tells pal_move how the floor under everybody's feet moved in this tick. After `step`, before the sim's step.
    pub fn take_along(&self, sim: &mut Sim) { if !self.carry || self.all.is_empty() { return } for a in &mut sim.actors { if let Some((_, by, turn)) = self.ride(a) { a.mv.floor_by += by; a.mv.floor_turn += turn } } }
    /// For the running sounds, every frame: all that move or wait with the engine on. What rests at a stop is left out.
    pub fn sounds(&self, mut f: impl FnMut(MoverNoise)) { for m in self.all.iter().filter(|m| m.moving && !m.gone) { let share = if m.held { 0.0 } else { (m.speed / m.spec.speed.max(1e-3)).clamp(0.0, 1.0) }; let pos = m.middle(); let was = m.was.carry(&m.now, pos); f(MoverNoise { object: m.object, what: m.spec.what, pos, vel: (was - pos) / DT, share, held: m.held }) } }
    /// The static copies are hidden once, from then on `draw` shows them.
    pub fn drain_visible(&mut self, mut f: impl FnMut(u32, bool)) { if !self.shown { self.shown = true; for m in &self.all { f(m.object, false); for p in &m.parts { if let Some(o) = p.1 { f(o, false) } } for c in &m.cargo { if let Owner::Object(o) = c.what { f(o, false) } } } } }
    pub fn draw(&self, eye: Vec3, range: f32, alpha: f32, mut f: impl FnMut(Drawn), mesh: impl Fn(u32) -> Option<MeshId>) { let k = alpha.clamp(0.0, 1.0); let range = range.max(600.0);
        for m in self.all.iter().filter(|m| !m.gone) { let pos = m.was.pos.lerp(m.now.pos, k); if pos.distance_squared(eye) > range * range { continue } let rot = m.was.rot.slerp(m.now.rot, k); let Some(id) = mesh(m.object) else { continue }; f(Drawn::new(m.object, id, pos, rot)); for c in m.cargo.iter().filter(|c| !c.gone) { if let (Owner::Object(o), Some(id)) = (c.what, c.mesh) { f(Drawn::new(o, id, pos + rot * c.pos, rot * c.rot)) } }
            let lap = m.lap(); let step = { let d = m.at - m.was_at; if lap > 0.0 && d < -lap * 0.5 { d + lap } else { d } }; let at = m.was_at + step * k; for (p, (id, own)) in m.spec.parts.iter().zip(&m.parts) { if let Some(id) = *id { f(Drawn::new(own.unwrap_or(m.object), id, pos + rot * (p.at * m.scale), rot * Quat::from_axis_angle(p.axis.normalize_or(Vec3::X), (at * p.rate) % std::f32::consts::TAU))) } } }
    }
    pub fn hash(&self, u: &mut impl FnMut(u64)) { for m in &self.all { u(m.at.to_bits() as u64); u(m.speed.to_bits() as u64); u(m.stop as u64 | (m.moving as u64) << 8 | (m.held as u64) << 9 | (m.gone as u64) << 10) } }
}
/// From standing over a way of `way` metres, at most `v` fast, gaining and losing `a` a second: (metres, metres a second) after `t` seconds.
fn run(t: f32, v: f32, a: f32, way: f32) -> (f32, f32) {
    if way < 1e-5 { return (way.max(0.0), 0.0) } let top = v.min((way * a).sqrt()); let up = top / a; let ramp = top * up * 0.5; let on = ((way - ramp * 2.0) / top).max(0.0);
    if t < up { (0.5 * a * t * t, a * t) } else if t < up + on { (ramp + top * (t - up), top) } else { let left = up * 2.0 + on - t; if left > 0.0 { (way - 0.5 * a * left * left, a * left) } else { (way, 0.0) } }
}
/// Finds the two ends of every rope: two of the same mesh, one `by` above the other. The lower one goes up first.
fn pair_up(all: &mut [Mover]) {
    for k in 0..all.len() { all[k].mate = None; let Way::Pair { by, .. } = all[k].spec.way else { continue }; let here = all[k].home.pos; let other = |m: &Mover, d: Vec3| { let e = m.home.pos - here - d; e.y.abs() < 1.0 && e.xz().length() < 8.0 };
        let mesh = all[k].spec.mesh; let found = all.iter().enumerate().filter(|(i, m)| *i != k && m.spec.mesh == mesh).find_map(|(i, m)| if other(m, by) { Some((i, by)) } else if other(m, -by) { Some((i, -by)) } else { None }); if let Some((i, by)) = found { let m = &mut all[k]; m.mate = Some(i); m.by = by } }
}
impl Mover {
    /// What the world has put on it, when the match begins.
    fn load(&mut self, sim: &Sim, reg: &MeshRegistry) {
        let (lo, hi) = (self.lo * self.scale, self.hi * self.scale); let (home, i) = (self.home, self.home.rot.inverse()); let on = |p: Vec3| { let q = i * (p - home.pos); (q.x > lo.x && q.x < hi.x && q.z > lo.z.max(-hi.z - 0.1) && q.z < hi.z + 0.1 && q.y > 0.9 && q.y < hi.y + 2.0).then_some(q) };
        for (k, o) in sim.world.objects.iter().enumerate() { if k as u32 == self.object { continue } let Some(pos) = on(o.pos) else { continue }; let a = reg.asset(o.mesh); if (a.max - a.min).max_element() * o.scale > 6.0 { continue } let rot = i * o.rot;
            for s in &a.shapes { self.shapes.push(set_on(s, pos / self.scale, rot, o.scale / self.scale)) } self.cargo.push(Cargo { what: Owner::Object(k as u32), mesh: Some(o.mesh), pos, rot, scale: o.scale, shapes: a.shapes.clone(), gone: false }) }
        for c in &sim.chests { if let Some(pos) = on(c.pos) { self.cargo.push(Cargo { what: Owner::Prop(c.id), mesh: None, pos, rot: i * Quat::from_rotation_y(c.yaw), scale: 1.0, shapes: vec![], gone: false }) } }
        self.reach += 1.5;
    }
    /// Lockers and loose things on the deck go along. The locker keeps its own colliders, the sim moves them.
    fn haul(&mut self, sim: &mut Sim) {
        if self.mate.is_none() { return }
        let by = self.now.pos - self.was.pos; let i = self.was.rot.inverse(); let (lo, hi) = (self.lo * self.scale, self.hi * self.scale); for c in &self.cargo { if let Owner::Prop(id) = c.what { sim.shift_chest(id, by) } }
        for p in sim.pickups.iter_mut().filter(|p| p.pos.distance_squared(self.was.pos) < 36.0) { let q = i * (p.pos - self.was.pos); if q.x > lo.x && q.x < hi.x && q.z > lo.z && q.z < hi.z && q.y > 1.4 && q.y < 4.5 { p.pos += by } }
    }
    /// Its colliders and those of its cargo, to where it is now.
    fn solid(&mut self, sim: &mut Sim) {
        let n = self.shapes.len() - self.cargo.iter().map(|c| c.shapes.len()).sum::<usize>(); if let Some(o) = sim.objects.get_mut(self.object as usize) { for c in o.colliders.drain(..) { sim.phys.remove(c) } for s in self.shapes.iter().take(n) { o.colliders.push(sim.phys.add(s, self.now.pos, self.now.rot, self.scale, Owner::Object(self.object))) } }
        for c in self.cargo.iter_mut().filter(|c| !c.gone) { let Owner::Object(id) = c.what else { continue }; let Some(o) = sim.objects.get_mut(id as usize) else { continue }; if !o.alive { c.gone = true; continue } for x in o.colliders.drain(..) { sim.phys.remove(x) } let (p, q) = (self.now.pos + self.now.rot * c.pos, self.now.rot * c.rot); for s in &c.shapes { o.colliders.push(sim.phys.add(s, p, q, c.scale, Owner::Object(id))) } }
    }
}
/// A collider of something that stands at `pos`, turned by `rot`, `k` times as large.
fn set_on(s: &Shape, pos: Vec3, rot: Quat, k: f32) -> Shape { let at = |c: Vec3| pos + rot * (c * k); match *s { Shape::Box { c, h, rot: q } => Shape::Box { c: at(c), h: h * k, rot: rot * q }, Shape::Sphere { c, r } => Shape::Sphere { c: at(c), r: r * k }, Shape::Cyl { c, r, h } => Shape::Cyl { c: at(c), r: r * k, h: h * k } } }
/// Metres between two points of a way that is driven once.
pub const PACE: f32 = 0.5;
/// Room she leaves between her side and a thing she drives round
const BESIDE: f32 = 0.7; /// so many metres before a thing she begins to steer, and as many after it she is back on her way
const SWING: f32 = 16.0;
/// The same way, led past `things` (middle, distance to keep) on the side it passes them anyway.
fn around(way: Vec<Vec2>, centre: Vec2, things: &[(Vec2, f32)]) -> Vec<Vec2> {
    let n = way.len(); if n < 3 { return way } let mut by = vec![Vec2::ZERO; n]; let m = (SWING / PACE) as isize;
    for &(q, keep) in things { for k in 0..n { let Some(&p) = way.get(k) else { break }; let d = p.distance(q); let (a, b) = (way[k.saturating_sub(1)], way[(k + 1).min(n - 1)]); if d >= keep || k > 0 && a.distance(q) <= d || b.distance(q) < d { continue }
        let along = (b - a).normalize_or(Vec2::X); let mut out = along.perp(); let side = (p - q).dot(out); if if side.abs() > 0.05 { side < 0.0 } else { (p - centre).dot(out) < 0.0 } { out = -out }
        for j in -m..=m { let Some(i) = k.checked_add_signed(j).filter(|i| *i < n) else { continue }; let c = (j as f32 / m as f32 * std::f32::consts::FRAC_PI_2).cos(); let v = out * ((keep - d) * c * c); if v.length_squared() > by[i].length_squared() { by[i] = v } } } }
    // even steps again
    let mut new = vec![way[0]]; let mut last = way[0]; let mut left = PACE; for (p, v) in way.iter().zip(&by).skip(1) { let p = *p + *v; let mut d = last.distance(p); while d >= left { last = last.lerp(p, left / d); new.push(last); d = last.distance(p); left = PACE } left -= d; last = p } new
}
/// The way of [`Way::Rounds`] from `from`: an ellipse that shrinks as it is driven and becomes a long hole with round ends.
fn rounds(from: Vec2, centre: Vec2, radii: Vec2, turn: f32, step: f32, inset: Vec2) -> Vec<Vec2> {
    const TAU: f32 = std::f32::consts::TAU; let radii = radii.max(Vec2::splat(2.0)); let inset = inset.clamp(Vec2::ZERO, radii - 1.0); let step = step.max(0.5); let turn = if turn < 0.0 { -1.0 } else { 1.0 };
    let start = { let d = from - centre; d.y.atan2(d.x) }; let closing = (inset.max_element() / step).max(1e-3); let turns = closing + 1.0;
    let at = |n: f32| { let a = start - turn * n * TAU; let u = Vec2::from_angle(a); let share = (n / closing).min(1.0); let e = radii - inset * share; let oval = e.x * e.y / vec2(e.y * u.x, e.x * u.y).length().max(1e-4);
        // a long hole of the same size, lying or standing: distance from its middle to its edge in the direction `u`
        let r = e.min_element(); let l = e - r; let v = u.abs(); let (side, end) = (if v.y > 1e-4 { vec2(v.x / v.y * r, r) } else { Vec2::splat(f32::MAX) }, if v.x > 1e-4 { vec2(r, v.y / v.x * r) } else { Vec2::splat(f32::MAX) });
        let hole = if l.x > 0.0 && side.x <= l.x { side.length() } else if l.y > 0.0 && end.y <= l.y { end.length() } else { let b = v.dot(l); b + (b * b - l.length_squared() + r * r).max(0.0).sqrt() };
        let t = (share * 1.5).clamp(0.0, 1.0); centre + u * (oval + (hole - oval) * t * t * (3.0 - 2.0 * t)) };
    let n = (turns * 4000.0) as usize; let mut way = vec![at(0.0)]; let mut last = way[0]; let mut left = PACE;
    for k in 1..=n { let p = at(k as f32 / 4000.0); let mut d = last.distance(p); while d >= left { last = last.lerp(p, left / d); way.push(last); d = last.distance(p); left = PACE } left -= d; last = p } way
}
