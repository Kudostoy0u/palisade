//! The client: a copy of the match, its own actor ahead of the server, everybody else a moment behind.
use crate::{ent::*, fields::Fields, input::*, snap::*, state::*, *};
use glam::*;
use pal_core::*;
use pal_living::Living;
use pal_vehicle::{wire::{seated_keys, Seen}, Vehicles};
use pal_sandbox::{Go, Sandbox, Told};
use pal_sim::{net::{BuildOp, Cmd, LOCAL}, *};
use std::collections::{BTreeSet, HashMap, VecDeque};

/// Others are shown at least this many ticks late: two snapshots, so that one may be lost.
const DELAY: f64 = 4.0;
const MAX_DELAY: f64 = 9.0;
/// Without news a body goes on for this many ticks, then stops.
const COAST: f64 = 6.0;
/// Snapshots remembered as a base for later ones.
const KEEP: usize = 64;

/// For tests, the log and the network line of the performance display.
#[derive(Clone, Debug, Default)]
pub struct Stats { pub ticks: u64, pub snapshots: u32, /// snapshots that never came or came too late
    pub lost: u32, pub bad: u32, pub down: u64, pub up: u64, /// times the past was played again, by reason
    pub replays: HashMap<&'static str, u32>, /// replays that moved the player by more than 2 cm, the sum and the largest of those moves
    pub jumps: u32, pub jump_sum: f32, pub jump_max: f32, pub placed: u32, pub refused: u32, /// ticks on which others had to be guessed
    pub guessed: u32, /// inputs that reached the server too late
    pub late: u32, pub stalled: u32, /// the last few corrections of more than 2 cm: tick, reason, metres, what we thought and what was true
    pub log: VecDeque<(u64, &'static str, f32, String)> }
struct Step { tick: u64, input: NetInput, /// a thing of the sandbox the player reached for
    used: Option<UseTarget>, after: Actor, go: Go }
struct Sent { tick: u32, global: Vec<u32>, own: Vec<u32>, bodies: Vec<(u32, Vec<u32>)>, cars: Vec<(u32, Vec<u32>)> }
struct Memory<'a>(&'a VecDeque<Sent>);
impl Bases for Memory<'_> { fn base(&self, what: u32, tick: u32) -> Option<Vec<u32>> { let s = self.0.iter().find(|s| s.tick == tick)?; Some(match what { 0 => s.global.clone(), 1 => s.own.clone(), n if n >= CARS => s.cars.iter().find(|c| c.0 == n - CARS)?.1.clone(), n => s.bodies.iter().find(|b| b.0 == n - 2)?.1.clone() }) } }
#[derive(Default)]
struct Track { at: VecDeque<(u32, Body)>, extra: f64 }

/// The client's copy of the match. The app owns it and draws it; it belongs to one `Client` as long as that lives.
pub struct Copy<'a> { pub sim: &'a mut Sim, pub living: &'a mut Living, /// made with an empty list: they all come from the server
    pub cars: &'a mut Vehicles, pub sandbox: &'a mut Sandbox }
pub struct Client {
    /// always 0; and this player's number on the server
    pub me: ActorId, pub id: ActorId, /// the tick this player lives in, ahead of the server
    pub now: u64, /// the tick the others are shown at
    pub view: f64, /// add to the drawn position of the own body; a correction fades in instead of jumping
    pub smooth: Vec3, /// news about things that are not in `Copy`: take them after each `tick`
    pub told: Vec<(Class, u32, Thing)>, pub stats: Stats,
    hist: VecDeque<Step>, sent: VecDeque<Sent>, tracks: Vec<Track>, cars: crate::cars::Tracks, last: u32, mask: u32, got: u32, started: bool, est: f64, spread: f64, early: VecDeque<(u32, i32)>, hold: u32, quiet_until: u32, since: u32,
    global: Global, /// the server's number of a piece -> ours, its shape there; and back
    pieces: HashMap<u32, (u32, u16)>, ours: HashMap<u32, u32>, unsure: Vec<(u64, BuildOp)>, seen: BTreeSet<u32>, queue: Vec<(u32, GameEvent)>, /// doors opened ahead of the server (object, tick), and the last word on each
    foreseen: Vec<(u32, u64)>, doors: HashMap<u32, DoorState> }
impl Client {
    /// `sim`: a fresh one for this island with `Welcome::actors` actors. Its loot is thrown away; the seed does not matter.
    pub fn new(sim: &mut Sim, w: Welcome) -> Client {
        for c in &mut sim.chests { c.bonded = false } sim.pickups.clear(); sim.projectiles.clear(); sim.supplies.clear(); sim.events.clear(); sim.build.keep_walls = true; sim.net.steady = true; sim.net.id = w.me; let n = sim.actors.len(); for a in &mut sim.actors { a.bot = a.id != 0; a.name.clear() }
        Client { me: 0, id: w.me, now: w.tick as u64, view: w.tick as f64, smooth: Vec3::ZERO, told: vec![], stats: Stats::default(), hist: VecDeque::with_capacity(64), sent: VecDeque::with_capacity(KEEP + 1), tracks: (0..n).map(|_| Track::default()).collect(), cars: Default::default(), last: 0, mask: 0, got: 0, started: false, est: 0.0, spread: 0.0,
            early: VecDeque::new(), hold: 0, quiet_until: 0, since: 0, global: Global::default(), pieces: HashMap::new(), ours: HashMap::new(), unsure: vec![], seen: BTreeSet::new(), queue: vec![], foreseen: vec![], doors: HashMap::new() }
    }
    /// True once the first message has come.
    pub fn started(&self) -> bool { self.started }
    /// Seconds without a word from the server.
    pub fn silence(&self) -> f32 { self.since as f32 * DT }
    /// How fast to run: ticks per 1/60 s. Keeps inputs arriving just in time.
    pub fn rate(&self) -> f64 { match self.early.iter().map(|e| e.1).min() { Some(l) if l < 1 => 1.02, Some(l) if l > 3 => 0.985, _ => 1.0 } }
    /// The newest tick of the server that has arrived.
    pub fn heard(&self) -> u32 { self.last }
    /// Ticks this client is ahead of the newest message, for the network display.
    pub fn ahead(&self) -> u64 { self.now.saturating_sub(self.last as u64) }
    /// Whether the server currently tells us where this actor is.
    pub fn visible(&self, id: ActorId) -> bool { id == self.me || self.tracks.get(id as usize).and_then(|t| t.at.back()).is_some_and(|b| self.view - (b.0 as f64) < 90.0) }
    /// Our number of a piece for the server's.
    pub fn piece(&self, server: u32) -> Option<u32> { self.pieces.get(&server).map(|p| p.0) }

    /// One tick: what has arrived, then this player's next input, shown at once. Events are in `sim.events`.
    pub fn tick(&mut self, w: &mut Copy, frame: &InputFrame, cmd: Option<Cmd>, link: &mut impl Link) {
        self.stats.ticks += 1; self.since = self.since.saturating_add(1);
        for _ in 0..256 { let Some(p) = link.recv() else { break }; self.stats.down += p.len() as u64; if Tag::of(&p) == Some(Tag::Snapshot) { match Snapshot::read(&p, &Memory(&self.sent), self.id) { Some(s) => self.snapshot(w, s), None => self.stats.bad += 1 } } }
        if !self.started { return }
        self.est += 1.0; let target = self.est - (2.5 + self.spread).clamp(DELAY, MAX_DELAY); let off = target - self.view; if off.abs() > 20.0 { self.view = target } else { self.view += 1.0 + (off * 0.05).clamp(-0.1, 0.1) }
        self.spread = (self.spread - 0.004).max(0.0); self.est -= 0.002;
        if self.hold > 0 { self.hold -= 1 } else if self.now as i64 - self.got as i64 >= MAX_INPUTS as i64 { self.stats.stalled += 1 } // nothing gets through: wait rather than run away
        else { self.step(w, frame, cmd) }
        self.smooth *= 0.82; if self.smooth.length_squared() < 1e-6 { self.smooth = Vec3::ZERO }
        self.global.apply(&mut w.sim, self.now); self.others(w); self.cars.show(w.sim, w.cars, self.view); w.sim.coast(); self.release(w); w.living.coast(w.sim); self.send(link); self.prompt(w); w.sandbox.coast_told(w.sim); w.sandbox.changed.clear()
    }
    /// The words for whatever the server says this player could use.
    fn prompt(&mut self, w: &mut Copy) {
        let help = w.sim.actors.get(self.me as usize).and_then(|a| match a.interact { Some(Interact::Other(t)) if t.owner == UseOwner::Sim => Some(t.id as usize), _ => None });
        let help = help.filter(|mate| *mate < w.sim.actors.len()).map(|mate| w.sim.help_offer(mate));
        let mut at_hand = vec![]; w.sandbox.offers(w.sim, self.me, &mut at_hand);
        if let Some(a) = w.sim.actors.get_mut(self.me as usize) { a.offer = match a.interact { Some(Interact::Other(t)) if t.owner == UseOwner::Sim => help, Some(Interact::Other(t)) if t.owner == UseOwner::Living => w.living.offer(t.id, a.center()), Some(Interact::Other(t)) if t.owner == UseOwner::Sandbox => at_hand.iter().find(|o| o.target == t).copied(), Some(Interact::Other(t)) if t.owner == UseOwner::Vehicle => w.cars.prompt(a.id, t.id, a.center()), _ => None } }
    }
    fn step(&mut self, w: &mut Copy, frame: &InputFrame, cmd: Option<Cmd>) {
        let cmd = cmd.map(|c| match c { Cmd::Watch(a) => Cmd::Watch(fields::swap(a as u32, self.id) as u8), c => c });
        self.now += 1; let input = NetInput { frame: *frame, cmd, behind: ((self.now as f64 - self.view) * 16.0).clamp(0.0, 1023.0) as u16 }.rounded(); let n = w.sim.net.ops.len();
        let used = w.sim.actors.get(self.me as usize).filter(|_| input.frame.use_pressed).and_then(|a| a.offer).filter(|o| o.enabled && o.target.owner == UseOwner::Sandbox).map(|o| o.target);
        let mut moved = vec![]; self.own_tick(w, self.now, &input, used, Some(&mut moved)); for o in moved { self.foreseen.retain(|f| f.0 != o); self.foreseen.push((o, self.now)) }
        self.stats.placed += w.sim.net.ops[n.min(w.sim.net.ops.len())..].iter().filter(|o| matches!(o.1, BuildOp::Placed { .. })).count() as u32;
        if let Some(a) = w.sim.actors.get(self.me as usize) { self.hist.push_back(Step { tick: self.now, input, used, after: a.clone(), go: w.sandbox.go(self.me) }) } while self.hist.len() > 90 { self.hist.pop_front(); }
    }
    /// One tick of the own body, in the server's order. `moved` takes the doors it ran into; without it the tick is run again, silently.
    fn own_tick(&self, w: &mut Copy, tick: u64, input: &NetInput, used: Option<UseTarget>, moved: Option<&mut Vec<u32>>) {
        let quiet = moved.is_none(); let me = self.me; let mut f = keys(w.sim, me, &input.frame); w.sandbox.ahead = Some(me);
        w.sim.tick = tick - 1; w.sim.time = w.sim.tick as f32 * DT; w.sandbox.foresee(w.sim, me, &mut f, quiet);
        w.sim.tick = tick; if let Some(moved) = moved { w.living.foresee(w.sim, me, &f, moved) }
        w.sim.predict(me, &f, input.cmd, tick, quiet);
        w.sim.used.clear(); w.sim.used.extend(used.map(|target| UseDone { actor: me, target })); w.sandbox.foreseen(w.sim, me, quiet); w.sim.used.clear(); w.sim.offers.clear();
    }
    fn send(&mut self, link: &mut impl Link) {
        let inputs: Vec<&Step> = self.hist.iter().filter(|s| s.tick > self.got as u64).take(MAX_INPUTS).collect(); let first = inputs.first().map_or(self.now as u32 + 1, |s| s.tick as u32);
        let p = InputPacket { ack: self.last, mask: self.mask, first, inputs: inputs.iter().map(|s| s.input).collect() }; let mut o = bits::Writer::new(); o.bits(Tag::Input as u32, 8); p.write(&mut o); let b = o.finish(); self.stats.up += b.len() as u64; link.send(&b);
    }

    // ---------------- what the server says ----------------
    fn snapshot(&mut self, w: &mut Copy, s: Snapshot) {
        if self.started && s.tick <= self.last { return } self.since = 0; // an old one brings nothing that its successors do not
        if self.started { let d = (s.tick - self.last) / EVERY; self.stats.lost += d - 1; self.mask = if d >= 32 { 0 } else { self.mask << d } | if d <= 32 { 1 << (d - 1) } else { 0 }; }
        else { self.started = true; self.est = s.tick as f64; self.view = s.tick as f64 - DELAY; self.now = s.tick as u64 + 6 }
        self.last = s.tick; self.got = self.got.max(s.got); self.stats.snapshots += 1; let late = self.est - s.tick as f64; if late < 0.0 { self.est = s.tick as f64 } else { self.spread = self.spread.max(late) }
        if s.early < 0 { self.stats.late += 1 } self.pace(w, s.tick, s.early);
        let waited = w.sim.phase == Phase::Lobby; self.global = Global::unpack_for(&s.global.1, self.id); self.global.apply(&mut w.sim, self.now);
        if waited && w.sim.phase != Phase::Lobby { w.living.depart() }
        for (c, id, t) in &s.ents { self.thing(w, *c, *id, *t, s.tick) }
        for (id, _, v) in &s.bodies { if let Some(t) = self.tracks.get_mut(fields::swap(*id, self.id) as usize) { t.at.push_back((s.tick, Body::unpack_for(v, self.id))); if t.at.len() > 24 { t.at.pop_front(); } } }
        for (id, _, v) in &s.cars { self.cars.news(*id, s.tick, Seen::unpack_for(v, self.id)) }
        for (n, ago, e) in &s.events { if self.seen.insert(*n) { self.queue.push((s.tick.wrapping_sub(*ago), *e)) } } while self.seen.len() > 4096 { self.seen.pop_first(); }
        let own = Own::unpack_for(&s.own.1, self.id); self.reconcile(w, s.tick as u64, &own); self.settle(w, s.whole as u64);
        self.sent.push_back(Sent { tick: s.tick, global: s.global.1, own: s.own.1, bodies: s.bodies.into_iter().map(|b| (b.0, b.2)).collect(), cars: s.cars.into_iter().map(|c| (c.0, c.2)).collect() }); while self.sent.len() > KEEP { self.sent.pop_front(); }
    }
    /// Too late: run the missing ticks now. Far too early: wait. Small errors are left to `rate`.
    fn pace(&mut self, w: &mut Copy, tick: u32, early: i32) {
        if tick < self.quiet_until { return } self.early.push_back((tick, early)); while self.early.front().is_some_and(|e| e.0 + 60 < tick) { self.early.pop_front(); } let low = self.early.iter().map(|e| e.1).min().unwrap_or(1);
        if early < -2 { let n = (2 - early).min(20); let f = self.hist.back().map_or(InputFrame::default(), |s| s.input.held().frame); for _ in 0..n { if self.now as i64 - (self.got as i64) < MAX_INPUTS as i64 { self.step(w, &f, None) } } self.quiet_until = self.now as u32; self.early.clear() }
        else if low > 8 && self.early.len() > 8 { self.hold = (low - 3) as u32; self.quiet_until = self.now as u32 + 2; self.early.clear() }
    }
    fn thing(&mut self, w: &mut Copy, c: Class, id: u32, t: Thing, tick: u32) {
        let ahead = self.now.saturating_sub(tick as u64) as f32;
        match (c, t) {
            (Class::Player, Thing::Player(p)) => { let id = fields::swap(id, self.id); if let Some(a) = w.sim.actors.get_mut(id as usize) { a.name = p.text(); a.outfit = p.outfit; a.kills = p.kills; a.out_by = p.out_by; if id != self.me { a.bot = p.bot; a.place = p.place; a.alive = p.alive; if !p.alive { a.mv.mode = MoveMode::Dead; a.health = 0.0; a.shield = 0.0; a.down = None; a.helps = None } } } }
            (Class::Piece, Thing::Piece(p)) => self.piece_here(w, id, p, tick, ahead),
            (Class::Piece, Thing::Gone) => if let Some((l, _)) = self.pieces.remove(&id) { self.ours.remove(&l); w.sim.build.take(l, &mut w.sim.phys); },
            (Class::Chest, Thing::Chest(x)) => { w.sim.set_chest(id, x.pos, x.opened); if let Some(c) = w.sim.chests.get_mut(id as usize) { c.bonded = x.bonded } }
            (Class::Supply, Thing::Supply(x)) => w.sim.set_supply(id, Supply { id, pos: x.pos, ground_y: x.ground, landed: x.landed, opened: x.opened, hp: if x.cut { 0.0 } else { 150.0 } }),
            (Class::Object, Thing::Back) => if w.sim.return_object(id) { w.living.object_back(id) },
            (Class::Object, _) => { w.sim.remove_object(id); w.living.object_gone(id) }
            (Class::Door, Thing::Door(d)) => { self.doors.insert(id, d); if !self.foreseen.iter().any(|f| f.0 == id && f.1 > tick as u64) { w.living.set_door(w.sim, id, d.goal, d.angle, d.fast) } }
            (Class::Store, Thing::Store(x)) => w.living.set_store(id, x.done, x.gone),
            (Class::Food, Thing::Food(x)) => w.sandbox.set_told(w.sim, id as usize, &Told { num: [x.pos.x, x.pos.y, x.pos.z, 0.0, 0.0, 0.0], bits: x.gone as u8 | (x.moved as u8) << 1 }, 0.0),
            // others are shown a moment late, and so is what they do
            (Class::Record, Thing::Record(t)) => { let who = w.sandbox.told_person(id as usize).map(|p| fields::swap(p, self.id)); let k = who.map_or(id as usize, |p| w.sandbox.told_of(id as usize, p)); w.sandbox.set_told(w.sim, k, &t, if who.is_some_and(|p| p != self.me) { 0.0 } else { ahead * DT }) }
            (Class::Pickup, Thing::Pickup(p)) => { let n = Pickup { id, stack: Stack { item: p.item, rarity: p.rarity, count: p.count, mag: p.mag }, pos: p.pos, vel: p.vel, resting: p.resting }; match w.sim.pickups.iter_mut().find(|q| q.id == id) { Some(q) => *q = n, None => w.sim.pickups.push(n) } }
            (Class::Pickup, Thing::Gone) => w.sim.pickups.retain(|p| p.id != id),
            (Class::Projectile, Thing::Projectile(p)) => if !w.sim.projectiles.iter().any(|q| q.id == id) { let mine = p.owner == self.me; let mut n = Projectile { id, item: p.item, rarity: p.rarity, owner: p.owner, pos: p.pos, vel: p.vel, fuse: p.fuse, age: p.age, from: p.pos };
                // the one shown since the press becomes the real one; it is where the player saw it, or flies on to there
                if mine { if let Some(k) = w.sim.projectiles.iter().position(|q| q.id & LOCAL != 0 && q.owner == p.owner && q.item == p.item) { n.from = w.sim.projectiles.remove(k).from } if !w.sim.fly(&mut n, ahead as u32) { return } } w.sim.projectiles.push(n) },
            (Class::Projectile, Thing::Gone) => w.sim.projectiles.retain(|p| p.id != id),
            _ => self.told.push((c, id, t)),
        }
    }
    fn piece_here(&mut self, w: &mut Copy, id: u32, p: PieceState, tick: u32, ahead: f32) {
        // as strong as it is by now: building goes on
        let (max, start, secs) = pal_build::build_stats(p.res); let built = (p.built + ahead * DT / secs).min(1.0); let hp = (p.hp + (built - p.built) * max * (1.0 - start)).min(max);
        let here = w.sim.build.slots.get(&p.key).copied();
        let local = match (self.pieces.get(&id).map(|x| x.0).filter(|l| w.sim.build.pieces.contains_key(l)), here) {
            (Some(l), _) => l,
            // the one this player has seen since the press
            (None, Some(l)) if !self.ours.contains_key(&l) && p.owner == self.me && w.sim.build.pieces.get(&l).is_some_and(|q| q.res == p.res && q.rot == p.rot) => l,
            _ => { if let Some(l) = here { if let Some(s) = self.ours.remove(&l) { self.pieces.remove(&s); } } w.sim.build.insert(p.key, p.rot, p.res, p.mask, hp, built, p.owner, &mut w.sim.phys) }
        };
        self.pieces.insert(id, (local, p.mask)); self.ours.insert(local, id); let edited = w.sim.net.ops.iter().any(|(t, o)| *t > tick as u64 && matches!(o, BuildOp::Edited { piece, .. } if *piece == local));
        if !edited { w.sim.build.set_state(local, p.mask, hp, built, &mut w.sim.phys); }
    }
    /// The server's word on tick `tick`. If this client had come to the same, nothing happens; else go on from there with everything pressed since.
    fn reconcile(&mut self, w: &mut Copy, tick: u64, own: &Own) {
        while self.hist.front().is_some_and(|s| s.tick < tick) { self.hist.pop_front(); } let i = self.me as usize; if i >= w.sim.actors.len() { return } let place = w.sim.actors[i].place;
        let ours = &self.ours; let known = self.hist.front().filter(|s| s.tick == tick).map(|s| own.differs(&Own { go: s.go, ..Own::of(&s.after, tick, |l| ours.get(&l).copied().unwrap_or(l | LOCAL)) })); let was = w.sim.actors[i].mv.pos;
        if known != Some(None) {
            *self.stats.replays.entry(known.flatten().unwrap_or("no memory of it")).or_default() += 1;
            let thought = self.hist.front().filter(|s| s.tick == tick).map(|s| { let m = &s.after.mv; let r = |v: Vec3| (v * 100.0).round() / 100.0; format!("{:?} {} {:?} -> {} {:?} v {}", m.mode, r(m.pos), r(m.vel), r(own.pos), r(own.vel), own.alive) });
            let mut a = match self.hist.front() { Some(s) if s.tick == tick => s.after.clone(), _ => w.sim.actors[i].clone() }; a.alive = own.alive; let pieces = &self.pieces; own.apply(&mut a, |s| pieces.get(&s).map(|p| p.0));
            w.sim.undo_builds(tick); w.sim.actors[i] = a; w.sandbox.set_go(w.sim, self.me, &own.go); if let Some(s) = self.hist.front_mut().filter(|s| s.tick == tick) { s.after = w.sim.actors[i].clone(); s.go = own.go }
            for k in 0..self.hist.len() { let s = &self.hist[k]; let (t, inp, used) = (s.tick, s.input, s.used); if t <= tick { continue } self.own_tick(w, t, &inp, used, None); let s = &mut self.hist[k]; s.after = w.sim.actors[i].clone(); s.go = w.sandbox.go(self.me) }
            self.stats.refused += w.sim.net.pool.len() as u32; w.sim.net.pool.clear();
            let moved = was - w.sim.actors[i].mv.pos; let d = moved.length(); if d > 0.02 && known.is_some() { self.stats.log.push_back((tick, known.flatten().unwrap_or(""), d, thought.unwrap_or_default())); if self.stats.log.len() > 12 { self.stats.log.pop_front(); } self.stats.jumps += 1; self.stats.jump_sum += d; self.stats.jump_max = self.stats.jump_max.max(d) } if d < 4.0 && w.sim.actors[i].mv.mode != MoveMode::Vehicle { self.smooth += moved } else { self.smooth = Vec3::ZERO }
        }
        let now = self.now; if let Some(a) = w.sim.actors.get_mut(i) { own.tell(a, now); if let Some(Interact::Other(t)) = &mut a.interact { if t.owner == UseOwner::Sim { t.id = fields::swap(t.id, self.id) } } } // that owner's things are people
        for m in &own.mates { m.tell(w.sim) }
        // the place comes when the whole team is out, which may be long after this player
        if place == 0 && own.place > 1 { w.sim.events.push(GameEvent::MatchLost { place: own.place }) }
        let ops = &mut w.sim.net.ops; let n = ops.iter().take_while(|o| o.0 <= tick).count(); self.unsure.extend(ops.drain(..n));
    }
    /// Everything about pieces and doors up to `whole` is known: what the server has not confirmed by now it has refused.
    fn settle(&mut self, w: &mut Copy, whole: u64) {
        let doors = &self.doors; self.foreseen.retain(|&(o, t)| { if t > whole { return true }
            let d = doors.get(&o).copied().or_else(|| w.living.doors.by_object(o).map(|d| DoorState { goal: d.home, angle: d.home, fast: false })); if let Some(d) = d { w.living.set_door(w.sim, o, d.goal, d.angle, d.fast) } false });
        let mut k = 0; while k < self.unsure.len() { let (t, op) = self.unsure[k]; if t > whole { k += 1; continue } self.unsure.swap_remove(k);
            match op { BuildOp::Placed { piece } => if !self.ours.contains_key(&piece) && w.sim.build.take(piece, &mut w.sim.phys).is_some() { self.stats.refused += 1; w.sim.events.push(GameEvent::BuildDenied { actor: self.me }) },
                BuildOp::Edited { piece, .. } => { let later = self.unsure.iter().chain(&w.sim.net.ops).any(|(_, o)| matches!(o, BuildOp::Edited { piece: q, .. } if *q == piece));
                    if let Some((_, mask)) = self.ours.get(&piece).and_then(|s| self.pieces.get(s)).copied().filter(|_| !later) { if let Some(p) = w.sim.build.pieces.get(&piece) { let (hp, built) = (p.hp, p.built); if p.mask != mask { w.sim.build.set_state(piece, mask, hp, built, &mut w.sim.phys); } } } } } }
    }
    /// Everybody else, at the moment being shown.
    fn others(&mut self, w: &mut Copy) {
        for (i, t) in self.tracks.iter_mut().enumerate() {
            if i as u32 == self.me { continue } let Some(a) = w.sim.actors.get_mut(i) else { continue }; if !a.alive { continue } let n = t.at.len(); if n == 0 { continue }
            // far ones are told about less often: show them later by as much as their messages lie apart
            let gap = if n > 1 { (t.at[n - 1].0 - t.at[n - 2].0) as f64 } else { EVERY as f64 }; let want = if gap > 24.0 { 0.0 } else { (gap - EVERY as f64 * 2.0).max(0.0) }; t.extra += (want - t.extra).clamp(-0.25, 0.25); let v = self.view - t.extra;
            while t.at.len() > 2 && (t.at[1].0 as f64) <= v { t.at.pop_front(); }
            let (f, l) = (t.at[0], *t.at.get(1).unwrap_or(&t.at[0])); let b = if v >= l.0 as f64 { let over = v - l.0 as f64; if over > 0.01 && over < COAST && gap <= EVERY as f64 { self.stats.guessed += 1 } let mut b = l.1; if b.mode != MoveMode::Dead { b.pos += b.vel * over.min(COAST) as f32 * DT; } b } else if l.0 == f.0 { f.1 } else { Body::mix(&f.1, &l.1, ((v - f.0 as f64) / (l.0 - f.0) as f64).clamp(0.0, 1.0) as f32) };
            b.apply(a, v); w.sim.follow_blow(i as u32);
        }
    }
    /// Events of others come up when their bodies get there; everything about this player at once.
    fn release(&mut self, w: &mut Copy) {
        let (me, v) = (self.me, self.view); let mut k = 0; while k < self.queue.len() { let (t, e) = self.queue[k]; if (t as f64) > v && later(&e, me) && (t as f64) < v + 60.0 { k += 1; continue } self.queue.remove(k); let e = self.local(e); w.sim.events.push(e) }
    }
    fn local(&self, e: GameEvent) -> GameEvent { let p = |s: u32| self.pieces.get(&s).map_or(0, |p| p.0); match e { GameEvent::PiecePlaced { actor, piece, kind, res, pos } => GameEvent::PiecePlaced { actor, piece: p(piece), kind, res, pos }, GameEvent::PieceHit { piece, pos, res } => GameEvent::PieceHit { piece: p(piece), pos, res }, GameEvent::PieceDestroyed { piece, kind, res, pos, half } => GameEvent::PieceDestroyed { piece: p(piece), kind, res, pos, half }, e => e } }
}
/// What is left of a player's keys: seated, most of them belong to the vehicle, here as on the server.
fn keys(sim: &Sim, me: ActorId, f: &InputFrame) -> InputFrame {
    let mut k = *f;
    if let Some(a) = sim.actors.get(me as usize).filter(|a| a.mv.mode == MoveMode::Vehicle) {
        seated_keys(&mut k, a.seat.is_some_and(|s| s.role == SeatRole::Driver && s.kind == VehicleKind::Plane))
    }
    k
}
/// Does this event belong to the picture of somebody else?
fn later(e: &GameEvent, me: u32) -> bool {
    use GameEvent::*; match e { Shot { actor, .. } | Tracer { actor, .. } | Swing { actor, .. } | Footstep { actor, .. } | Jump { actor, .. } | Land { actor, .. } | ReloadStart { actor, .. } | ReloadShell { actor, .. } | ReloadEnd { actor, .. } | PumpAction { actor, .. } | Spin { actor, .. } | Swap { actor, .. } | GrenadeThrown { actor, .. }
        | ConsumeStart { actor, .. } | ConsumeEnd { actor, .. } | ConsumeCancelled { actor, .. } | GliderOpen { actor, .. } | GliderClose { actor, .. } | TransportJump { actor, .. } | HarvestHit { actor, .. } | Opened { actor, .. } | GameEvent::Pickup { actor, .. } => *actor != me, Impact { .. } | Explosion { .. } | Shockwave { .. } | GameEvent::Vehicle(_) => true, _ => false }
}
