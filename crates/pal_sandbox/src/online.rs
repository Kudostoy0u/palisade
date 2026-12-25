//! Matches against other people. The server runs `before`, `step` and `after` as ever; every other machine keeps a copy that decides nothing. This file
//! is what the two say to each other: a fixed list of small records, each with a counter that moves only when something happened that does not follow by
//! itself, and the part of one body that runs ahead on its owner's machine.
use crate::{grapple::SHOT, line::RIDE, *};

/// One record. What the numbers mean depends on its place in the list; nobody but this file has to know.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Told { pub num: [f32; 6], pub bits: u8 }
/// Buried caches there is room for; a machine learns of one when it comes near.
const CACHE_ROOM: usize = 40;
const TICKS: f32 = 1.0 / DT;

/// Everything that moves a body here, for running ahead and for putting it back to an earlier tick.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Go { /// only `Free`, `Ride` or `Hook`
    pub busy: Busy, soft: f32, fling: f32, wait: f32, shot: f32, loft: f32, /// seconds of running faster
    fast: f32, fire: bool }
impl Go {
    pub const SIZE: usize = 27;
    pub fn pack(&self) -> [f32; Go::SIZE] {
        let mut n = [0.0; Go::SIZE]; n[1..8].copy_from_slice(&[self.soft, self.fling, self.wait, self.shot, self.loft, self.fast, self.fire as u8 as f32]);
        match &self.busy { Busy::Ride(r) => { n[0] = 1.0; n[8..8 + RIDE].copy_from_slice(&r.pack()) } Busy::Hook(s) => { n[0] = 2.0; n[8..8 + SHOT].copy_from_slice(&s.pack()) } _ => {} } n
    }
    /// Takes any numbers whatever: they come from outside.
    pub fn unpack(n: &[f32; Go::SIZE]) -> Go {
        let n = n.map(safe); let t = |k: usize| n[k].clamp(0.0, 30.0); let mut r = [0.0; RIDE]; r.copy_from_slice(&n[8..8 + RIDE]); let mut s = [0.0; SHOT]; s.copy_from_slice(&n[8..8 + SHOT]);
        Go { busy: match n[0] as u8 { 1 => Busy::Ride(Ride::unpack(&r)), 2 => Busy::Hook(Shot::unpack(&s)), _ => Busy::Free }, soft: t(1), fling: t(2), wait: t(3), shot: t(4), loft: t(5), fast: t(6), fire: n[7] > 0.5 }
    }
    /// Close enough that nobody would see a difference.
    pub fn near(&self, o: &Go) -> bool { let (a, b) = (self.pack(), o.pack()); (0..Go::SIZE).all(|k| if k == 7 { true } else { (a[k] - b[k]).abs() < 0.02 }) }
}
/// Nothing infinite and nothing far off the island.
fn safe(v: f32) -> f32 { if v.is_finite() { v.clamp(-1e4, 1e4) } else { 0.0 } }
fn at(n: &[f32; 6], k: usize) -> Vec3 { vec3(n[k], n[k + 1], n[k + 2]) }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Part { Food, Tank, Leak, Roof, Cell, Line, Spot, Rack, Cache, Camp, Spring, Pad, /// what everybody sees of a body
    Body, /// what only its owner is told: effects and the strain on the line
    Own, /// the chart of a cache, and digging
    Chart, /// what somebody read off the Squall Table
    Seen, Trap }

impl Sandbox {
    fn rooms(&self) -> [(Part, usize); 17] {
        use Part::*; let n = self.bodies.len(); let t = self.fuel.tanks.len();
        [(Food, self.food.items.len()), (Tank, t), (Leak, t * 3), (Roof, self.roofs.list.len()), (Cell, self.pools.cells.len()), (Line, self.lines.lines.len()), (Spot, self.fish.spots.len()), (Rack, self.fish.racks.len()), (Cache, CACHE_ROOM), (Camp, self.fires.list.len()), (Spring, self.springs.fixed), (Pad, launch::PADS), (Body, n), (Own, n), (Chart, n), (Seen, self.table.seats()), (Trap, traps::LIMIT)]
    }
    fn part(&self, mut k: usize) -> Option<(Part, usize)> { for (p, n) in self.rooms() { if k < n { return Some((p, k)) } k -= n } None }
    /// Number of records; the same on every machine whose sites come from the same number.
    pub fn told_len(&self) -> usize { self.rooms().iter().map(|r| r.1).sum() }
    /// The server calls this once, before the first tick: from now on the counters run.
    pub fn tell(&mut self) { let n = self.told_len(); self.told = vec![(0, Told::default()); n]; for k in 0..n { if let Some((p, i)) = self.part(k) { if !matches!(p, Part::Cache) { self.told[k].1 = self.now(p, i) } } } self.told_food = self.food.version }
    /// (counter, state now). Counter 0: as it was when the match began, no need to send it.
    pub fn told(&self, k: usize) -> (u32, Told) { (self.told.get(k).map_or(0, |t| t.0), self.part(k).map_or(Told::default(), |(p, i)| self.now(p, i))) }
    /// Where a record belongs, for sending it only to people nearby. None: to everybody, however far.
    pub fn told_at(&self, sim: &Sim, k: usize) -> Option<Vec3> {
        let (p, i) = self.part(k)?; match p { Part::Food => self.food.items.get(i).map(|m| m.pos), Part::Leak => self.fuel.tanks.get(i / 3).map(|t| t.pos), Part::Cell => self.pools.cells.get(i).map(|c| c.pos), Part::Spot => self.fish.spots.get(i).map(|s| s.pos), Part::Rack => self.fish.racks.get(i).map(|s| s.pos),
            Part::Cache => self.caches.list.get(i).map(|c| c.pos), Part::Spring => self.springs.list.get(i).map(|s| s.pos), Part::Body => sim.actors.get(i).map(|a| a.mv.pos), _ => None }
    }
    /// The one person a record is for, if it is nobody else's business.
    pub fn told_only(&self, k: usize) -> Option<ActorId> { match self.part(k)? { (Part::Own | Part::Chart | Part::Seen, i) => Some(i as u32), _ => None } }

    /// The person whose body, effects or chart a record is about: a machine that numbers people differently puts it at `told_of` that person's own number.
    pub fn told_person(&self, k: usize) -> Option<ActorId> { let (p, i) = self.part(k)?; matches!(p, Part::Body | Part::Own | Part::Chart | Part::Seen).then_some(i as ActorId) }
    /// The record that says about `person` what record `k` says about somebody else. Records that are about nobody, and people who do not exist, change nothing.
    pub fn told_of(&self, k: usize, person: ActorId) -> usize { match self.told_person(k) { Some(i) if (person as usize) < self.bodies.len() => k - i as usize + person as usize, _ => k } }

    /// The state of one thing as a record.
    fn now(&self, p: Part, i: usize) -> Told {
        let t = |num: [f32; 6], bits: u8| Told { num, bits }; let v = |a: Vec3, b: Vec3| [a.x, a.y, a.z, b.x, b.y, b.z]; let none = Told::default();
        match p {
            Part::Food => self.food.items.get(i).map_or(none, |m| t(if m.moved { v(m.pos, Vec3::ZERO) } else { [0.0; 6] }, m.gone as u8 | (m.moved as u8) << 1)),
            Part::Tank => self.fuel.tanks.get(i).map_or(none, |q| if q.dead { t([q.since, 0.0, 0.0, 0.0, 0.0, 0.0], 1) } else { let f = q.fuse.unwrap_or((0.0, 0.0)); t([0.0, f.0, f.1, q.serving.map_or(0.0, |s| s as f32 + 1.0), 0.0, 0.0], (q.fuse.is_some() as u8) << 1) }),
            Part::Leak => self.fuel.tanks.get(i / 3).filter(|q| i % 3 < q.leaking).map_or(none, |q| { let l = q.leaks[i % 3]; t(v(l.0, l.1), 1) }),
            Part::Roof => self.roofs.list.get(i).map_or(none, |r| { let n = r.tell(); t([n[0], n[1], n[2], 0.0, 0.0, 0.0], (n[0] >= 0.0) as u8) }),
            Part::Cell => t([0.0; 6], self.pools.cells.get(i).is_some_and(|c| c.dead) as u8),
            Part::Line => t([0.0; 6], self.lines.lines.get(i).map_or(0, |l| (l.hp[0] <= 0.0) as u8 | ((l.hp[1] <= 0.0) as u8) << 1)),
            Part::Spot => self.fish.spots.get(i).map_or(none, |s| t([if s.left == 0 { s.rest() } else { 0.0 }, 0.0, 0.0, 0.0, 0.0, 0.0], s.left)),
            Part::Rack => t([0.0; 6], self.fish.racks.get(i).map_or(0, |r| r.left)),
            Part::Cache => self.caches.list.get(i).filter(|c| c.there).map_or(none, |c| t([c.pos.x, c.pos.y, c.pos.z, c.yaw, 0.0, 0.0], 4 | c.digs.min(3))),
            Part::Camp => self.fires.list.get(i).map_or(none, |f| t([f.left, f.rest, 0.0, 0.0, 0.0, 0.0], 0)),
            Part::Spring => self.springs.list.get(i).map_or(none, |d| t([d.kick, 0.0, 0.0, 0.0, 0.0, 0.0], 0)),
            Part::Trap => self.trap_record(i),
            Part::Pad => self.springs.list.get(self.springs.fixed + i).filter(|d| !d.dead).map_or(none, |d| { let n = d.rot * Vec3::Y; let q = Quat::from_rotation_arc(Vec3::Y, n.normalize_or(Vec3::Y)).inverse() * d.rot; t([d.pos.x, d.pos.y, d.pos.z, n.x, n.z, 2.0 * q.y.atan2(q.w)], 1) }),
            Part::Body => { let Some(b) = self.bodies.get(i) else { return none }; match b.busy { Busy::Free => none, Busy::Eat { id, food, t: s } => t([id as f32, food as u8 as f32, s, 0.0, 0.0, 0.0], 1), Busy::Ride(r) => t([r.line as f32, r.s, r.v, r.t, 0.0, 0.0], 2),
                Busy::Fish(c) => { let (p, u) = c.tell(); t(if c.stage == FishStage::Fly { v(p, u) } else { [p.x, p.y, p.z, self.fish_hud(i as u32).and_then(|h| h.caught).map_or(-1.0, |k| k as u8 as f32), c.t, b.tug] }, 3 | (c.stage as u8) << 3) }
                Busy::Hook(s) => t(v(s.at, s.dir), 4 | match s.stage { Hook::Out(_) => 0, Hook::Bite(_) => 8, Hook::Over(_) => 16, Hook::Back => 24 }) } }
            Part::Own => self.bodies.get(i).map_or(none, |b| { let c = self.cast(i as u32); t([b.effect[0], b.effect[1], b.effect[2], c.map_or(0.0, |c| c.strain), c.map_or(0.0, |c| c.done), 0.0], c.is_some_and(|c| c.pulling()) as u8) }),
            Part::Seen => { let k = self.table.tell(i); t([k[0], k[1], k[2], 0.0, 0.0, 0.0], 0) }
            Part::Chart => { let (s, n) = self.caches.since(i); let c = self.caches.chart(i as u32); let p = c.unwrap_or(Vec3::ZERO); let dug = s < 1.2; t([p.x, p.y, p.z, if dug { s } else { 0.0 }, if dug { n as f32 } else { 0.0 }, 0.0], c.is_some() as u8 | (dug as u8) << 1) }
        }
    }
    /// What becomes of a record in one tick if nothing happens. The same sums as in the rules themselves, so that nothing is told that follows by itself.
    fn drift(p: Part, t: &mut Told) {
        let n = &mut t.num; match p {
            Part::Tank => if t.bits & 1 != 0 { n[0] = (n[0] + DT).min(99.0) } else if t.bits & 2 != 0 { n[1] -= DT },
            Part::Roof => roof::Roof::drift(&mut n[0]),
            Part::Spot => if t.bits == 0 { n[0] -= DT; if n[0] <= 0.0 { n[0] = 0.0; t.bits = STOCK } },
            Part::Camp => { if n[1] > 0.0 { n[1] -= DT } if n[0] > 0.0 { n[0] -= DT; if n[0] <= 0.0 { n[0] = 0.0; n[1] = fire::COLD } } }
            Part::Spring => n[0] = (n[0] - DT * 4.0).max(0.0),
            Part::Own => for e in &mut n[..3] { *e = (*e - DT).max(0.0) },
            Part::Chart => if t.bits & 2 != 0 { n[3] = (n[3] + DT).min(9.0); if n[3] >= 1.2 { n[3] = 0.0; n[4] = 0.0; t.bits &= 1 } },
            Part::Body => match t.bits & 7 { 1 => n[2] += DT, 2 => n[3] += DT, 3 if t.bits >> 3 != FishStage::Fly as u8 => { n[4] += DT; n[5] *= 0.88 } 4 if t.bits >> 3 == 0 => { let d = at(n, 3) * grapple::FLY * DT; n[0] += d.x; n[1] += d.y; n[2] += d.z } _ => {} },
            _ => {} }
    }
    /// Is what the others believe still good enough? Bodies move with the people they belong to, so only what cannot be seen from there counts.
    fn good(p: Part, w: &Told, n: &Told) -> bool {
        if w.bits != n.bits { return false } let (a, b) = (&w.num, &n.num); let far = |r: f32| at(a, 0).distance_squared(at(b, 0)) > r * r;
        match p {
            Part::Body => match n.bits & 7 { 1 => a[0] == b[0] && (a[2] - b[2]).abs() < 0.05, 2 => a[0] == b[0] && (a[2] < 0.0) == (b[2] < 0.0) && b[3] + 0.05 > a[3], 4 => !far(1.0),
                3 => { let s = n.bits >> 3; s == FishStage::Fly as u8 || a[3] == b[3] && (a[4] - b[4]).abs() < 0.05 && b[5] < a[5] + 0.1 && (s == FishStage::Charge as u8 || s == FishStage::Show as u8 || !far(0.4)) } _ => true },
            Part::Own => a[..3] == b[..3] && (a[3] - b[3]).abs() < 0.04 && (a[4] - b[4]).abs() < 0.04, _ => a == b }
    }
    /// After every tick on the server: move the counters of whatever did not go by itself.
    pub(crate) fn retell(&mut self, _sim: &Sim) {
        let mut told = std::mem::take(&mut self.told); let mut k = 0; let rooms = self.rooms();
        for (p, n) in rooms { let same = p == Part::Food && self.told_food == self.food.version; if !same { for i in 0..n { let Some((c, w)) = told.get_mut(k + i) else { break }; Self::drift(p, w); let now = self.now(p, i); if !Self::good(p, w, &now) { *w = now; *c = c.wrapping_add(1).max(1) } } } k += n }
        self.told_food = self.food.version; self.told = told;
    }

    /// On every other machine: record `k` as the server had it `late` seconds ago. Any numbers may come in.
    pub fn set_told(&mut self, sim: &mut Sim, k: usize, t: &Told, late: f32) {
        let Some((p, i)) = self.part(k) else { return }; let mut t = Told { num: t.num.map(safe), bits: t.bits }; let ticks = (safe(late).clamp(0.0, 2.0) * TICKS).round() as u32; for _ in 0..ticks { Self::drift(p, &mut t) } let n = &t.num; let on = |b: u8| t.bits & b != 0; let secs = |v: f32, max: f32| v.clamp(0.0, max); let ch = &mut self.changed;
        match p {
            Part::Food => self.food.hear(i, on(1), on(2).then(|| at(n, 0))),
            Part::Tank => self.fuel.hear(sim, i, on(1).then(|| secs(n[0], 99.0)), on(2).then(|| { let d = n[2].clamp(0.1, 10.0); (secs(n[1], d), d) }), (n[3] >= 1.0).then(|| n[3] as VehicleId - 1), ch),
            Part::Leak => if on(1) { self.fuel.hear_leak(i / 3, i % 3, at(n, 0).clamp_length_max(3.0), at(n, 3).normalize_or(Vec3::Y), ticks as f32 * DT) },
            Part::Roof => if on(1) { self.roofs.hear(sim, i, [secs(n[0], 60.0), n[1], n[2]], ch) },
            Part::Cell => if on(1) { self.pools.hear(sim, i, ch) },
            Part::Line => self.lines.hear(sim, i, t.bits, ch),
            Part::Spot => if let Some(s) = self.fish.spots.get_mut(i) { s.hear(t.bits, n[0]) },
            Part::Rack => if let Some(r) = self.fish.racks.get_mut(i) { r.left = t.bits.min(RODS) },
            Part::Cache => if on(4) { self.caches.hear(sim, i, at(n, 0), n[3], t.bits & 3) },
            Part::Camp => if let Some(f) = self.fires.list.get_mut(i) { f.left = secs(n[0], fire::BURN); f.rest = secs(n[1], fire::COLD) },
            Part::Spring => if let Some(d) = self.springs.list.get_mut(i) { d.kick = saturate(n[0]) },
            Part::Trap => self.hear_trap(i, at(n, 0), at(n, 3), t.bits),
            Part::Pad => { let up = vec3(n[3], 0.0, n[4]).clamp_length_max(0.6); let up = vec3(up.x, (1.0 - up.length_squared()).sqrt(), up.z); self.springs.hear(sim, i, on(1).then(|| (at(n, 0), Quat::from_rotation_arc(Vec3::Y, up.normalize_or(Vec3::Y)) * Quat::from_rotation_y(n[5]))), ch) }
            Part::Body => self.hear_body(i, &t),
            Part::Own => { let e = [secs(n[0], 60.0), secs(n[1], 60.0), secs(n[2], 60.0)]; if let Some(a) = sim.actors.get_mut(i) { self.affect(a, i, e) } if let Some(Busy::Fish(c)) = self.bodies.get_mut(i).map(|b| &mut b.busy) { c.hear(saturate(n[3]), saturate(n[4]), on(1)) } }
            Part::Seen => self.table.hear(i, [n[0], n[1], n[2]]),
            Part::Chart => self.caches.hear_chart(i, on(1).then(|| at(n, 0)), if on(2) { secs(n[3], 9.0) } else { 9.0 }, n[4].clamp(0.0, 3.0) as u8),
        }
    }
    fn hear_body(&mut self, i: usize, t: &Told) {
        let n = &t.num; let mine = self.ahead == Some(i as u32); let Some(b) = self.bodies.get_mut(i) else { return }; let moves = matches!(b.busy, Busy::Ride(_) | Busy::Hook(_));
        let new = match t.bits & 7 {
            1 => Food::ALL.get(n[1].max(0.0) as usize).map_or(Busy::Free, |f| Busy::Eat { id: n[0].max(0.0) as u32, food: *f, t: n[2].clamp(0.0, 3.0) }),
            2 => { let k = n[0].max(0.0) as u32; if self.lines.lines.get(k as usize).is_none() { return } let mut r = [0.0; RIDE]; r[1] = k as f32; r[2] = n[1]; r[3] = n[2]; r[4] = n[3]; Busy::Ride(Ride::unpack(&r)) }
            3 => { use FishStage::*; let s = [Charge, Fly, Wait, Bite, Reel, Land, Show][(t.bits >> 3).min(6) as usize]; let p = at(n, 0); if s == Fly { Busy::Fish(Cast::heard(s, p, at(n, 3).clamp_length_max(30.0), 0.0, None)) } else {
                let item = if n[3] >= 0.0 { ItemKind::ALL.get(n[3] as usize).copied() } else { None }; b.tug = saturate(n[5]); let mut c = Cast::heard(s, p, Vec3::ZERO, n[4].clamp(0.0, 60.0), item); if let Busy::Fish(o) = b.busy { c.hear(o.strain, o.done, o.pulling()); if s == Reel { c.pos = if o.pos.distance_squared(p) < 9.0 { o.pos } else { p }; c.lead(p) } } Busy::Fish(c) } }
            4 => { let mut s = [0.0; SHOT]; s[0] = (t.bits >> 3).min(3) as f32; s[1] = 60.0; s[4..10].copy_from_slice(n); Busy::Hook(Shot::unpack(&s)) }
            _ => Busy::Free };
        // one's own body runs ahead: on a line or on the hook only `set_go` puts it right
        if mine && (matches!(new, Busy::Ride(_) | Busy::Hook(_)) || moves && new == Busy::Free) { if !moves { b.busy = Busy::Free } return } b.busy = new;
    }
    /// On every other machine, once a tick after its own step: fires, leaks, alarms, falling roofs, trolleys and lures move on for the eye and the ear.
    /// Hurts nobody, decides nothing, uses no luck and says nothing.
    pub fn coast_told(&mut self, sim: &mut Sim) {
        self.time = sim.time; self.fish.step(); self.fuel.coast(); self.roofs.coast(sim, &mut self.changed); self.pools.coast(sim); self.caches.coast(); self.springs.coast(); self.fires.coast(); self.table.coast(sim); self.aside(sim);
        for i in 0..self.bodies.len().min(sim.actors.len()) { let mine = self.ahead == Some(i as u32); let mut e = self.bodies[i].effect; if e != [0.0; 3] { for (k, t) in e.iter_mut().enumerate() { if !(mine && k == 0) { *t = (*t - DT).max(0.0) } } if !sim.actors[i].alive { e = [0.0; 3] } self.affect(&mut sim.actors[i], i, e) }
            let a = &sim.actors[i]; let b = &mut self.bodies[i]; b.tip = None; b.hand = None; b.about = Some(rod_tip(&a.mv, a.mv.yaw)); b.feet = a.mv.pos; b.tug *= 0.88; if !a.alive { b.busy = Busy::Free }
            match &mut b.busy { Busy::Eat { food, t, .. } => *t = (*t + DT).min(rule(*food).secs), Busy::Fish(c) => c.coast(sim, a), Busy::Ride(r) if !mine => { r.t += DT; if let Some(l) = self.lines.lines.get(r.line as usize).filter(|l| !l.dead) { let s = l.nearest(a.mv.pos); let v = a.mv.vel.dot(l.dir(s)); r.s = s; if v.abs() > 0.5 { r.v = v.clamp(-TOP, TOP) } } else { b.busy = Busy::Free } } Busy::Hook(s) if !mine => if !s.coast() { b.busy = Busy::Free }, _ => {} }
            self.hang(sim, i) }
    }

    /// The part of a body that `foresee` moves.
    pub fn go(&self, id: ActorId) -> Go { self.bodies.get(id as usize).map_or(Go::default(), |b| Go { busy: match b.busy { Busy::Ride(_) | Busy::Hook(_) => b.busy, _ => Busy::Free }, soft: b.soft, fling: b.fling, wait: b.wait, shot: b.shot, loft: b.loft, fast: b.effect[0], fire: b.fire }) }
    /// Back to an earlier tick, or to what the server says.
    pub fn set_go(&mut self, sim: &mut Sim, id: ActorId, g: &Go) {
        let i = id as usize; let (Some(b), Some(a)) = (self.bodies.get_mut(i), sim.actors.get_mut(i)) else { return }; if matches!(g.busy, Busy::Ride(_) | Busy::Hook(_)) || matches!(b.busy, Busy::Ride(_) | Busy::Hook(_)) { b.busy = g.busy }
        b.soft = g.soft; b.fling = g.fling; b.wait = g.wait; b.shot = g.shot; b.loft = g.loft; b.fire = g.fire; let e = [g.fast, b.effect[1], b.effect[2]]; self.affect(a, i, e); self.hang(sim, i)
    }
    /// What `before` does for one person, on that person's machine, right before the body is moved: rides, swings, throws, and the buttons that hands busy
    /// with something else do not have. `quiet` for ticks run again: no events. `sim.tick` and `sim.time` have to be those of the tick.
    pub fn foresee(&mut self, sim: &mut Sim, id: ActorId, input: &mut InputFrame, quiet: bool) {
        let i = id as usize; if i >= self.bodies.len() || i >= sim.actors.len() { return } let n = sim.events.len(); self.ghost = true; self.act(sim, i, input); self.leaves(sim, i); self.ghost = false; self.hang(sim, i); if quiet { sim.events.truncate(n) }
    }
    /// Right after the body was moved. A cargo line that `sim.used` names is taken at once; every other use waits for the server.
    pub fn foreseen(&mut self, sim: &mut Sim, id: ActorId, quiet: bool) {
        let i = id as usize; if i >= self.bodies.len() || i >= sim.actors.len() { return } let n = sim.events.len(); let free = self.bodies[i].busy == Busy::Free && sim.actors[i].alive;
        if let Some(k) = sim.used.iter().filter(|d| free && d.actor == id && d.target.owner == UseOwner::Sandbox && d.target.id < RACK).find_map(|d| d.target.id.checked_sub(USE)) { self.grab(sim, i, k) }
        self.ride_check(sim, i); let mut e = self.bodies[i].effect; if e[0] > 0.0 { e[0] = (e[0] - DT).max(0.0); self.affect(&mut sim.actors[i], i, e) } if quiet { sim.events.truncate(n) }
    }
}
