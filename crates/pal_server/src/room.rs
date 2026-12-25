//! One match on the server and the people in it. Takes inputs, decides everything, tells each seat what it may know.
use crate::{host::Host, ledger::Ledger};
use glam::*;
use pal_core::*;
use pal_net::{bits::*, ent::*, event::{self, Reach}, fields::*, input::*, snap, state::*, *};
use pal_sim::{net::{Cmd, REWIND}, *};
use crate::random::Source;
use pal_vehicle::wire::{Seen, MOST};
use std::collections::{BTreeMap, VecDeque};

/// A lost connection keeps its place for this long; a bot plays on meanwhile.
pub const RETURN: u32 = 60 * 60;
/// Without a packet for this long a connection counts as lost; a player who has just been let in is still building the island.
const SILENCE: u32 = 5 * 60; const FIRST: u32 = 45 * 60;
/// "Sent, but we do not know whether it arrived."
const UNSURE: u32 = u32::MAX;
const LOOT: f32 = 120.0;
/// Whoever is farther from a supply crate does not learn that it was opened, or he would know that somebody stands there.
const CRATE: f32 = 300.0;
/// Vehicles farther away than this are not told, metres. They are drawn to 420.
const FAR: f32 = 700.0;
/// Riding, swinging, fishing and eating is told of people this near.
const DOING: f32 = 300.0;
/// Packets one seat may send per tick before the rest is dropped.
const PACKETS: u32 = 8;

struct Record { tick: u32, global: Vec<u32>, own: Vec<u32>, bodies: Vec<(u32, Vec<u32>)>, cars: Vec<(u32, Vec<u32>)>, ents: Vec<(u32, u32)>, events: Vec<u32> }
struct Pending { seq: u32, tick: u32, sent: u32, keep: bool }
/// What this seat's player has confirmed of one thing, and what was sent last and when.
#[derive(Clone, Copy, Default)]
struct Known { have: u32, sent: u32, at: u32, listed: bool }
/// The last thing a seat was told of a vehicle, and since when it is told that.
#[derive(Clone, Default)]
struct Told { state: Vec<u32>, since: u32 }
pub struct Seat {
    pub me: ActorId, pub key: u64, pub name: String, /// somebody is connected
    pub here: bool, /// has sent something since coming in
    began: bool, /// once out: who they look at
    watch: ActorId, heard: u32, inputs: BTreeMap<u32, NetInput>, last: NetInput, got: u32, early: i32, ack: u32, rtt: f32, packets: u32,
    base: Vec<(u32, Vec<u32>)>, cars: Vec<Told>, past: VecDeque<Record>, known: Vec<Known>, due: Vec<u32>, events: Vec<Pending>, /// tests only: shots count against where others are now
    pub no_rewind: bool, /// for the report
    pub stat: SeatStat }
#[derive(Clone, Copy, Debug, Default)]
pub struct SeatStat { pub down: u64, pub up: u64, pub packets: u32, pub largest: u32, pub missed: u32, pub ticks: u32, pub crowded: u32, pub own: u64, pub bodies: u64, pub ents: u64, pub events: u64 }
struct Logged { tick: u32, bits: Bits }
pub struct Room { pub host: Host,
    pub seats: Vec<Seat>, pub ledger: Ledger, log: VecDeque<Logged>, first: u32, widths: [Vec<u8>; 4], keys: Source, /// (milliseconds are the caller's business) sizes of what was sent this tick
    pub out: Vec<(usize, Vec<u8>)>, /// tests only: time goes on and messages are sent, but nothing in the match changes
    pub still: bool, /// events of the last tick
    pub told: Vec<GameEvent> }
impl Room {
    /// For tests: the keys follow from `keys`, the same every time.
    pub fn new(host: Host, keys: u64) -> Room { Self::with(host, Source::Test(math::Rng::new(keys))) }
    /// Whoever knows a key can take that place: a real server takes `Source::System`.
    pub fn with(mut host: Host, keys: Source) -> Room {
        host.sim.build.keep_walls = true; // a wall that has been told keeps its height, here as in every player's copy
        host.sim.net.steady = true; host.sim.net.sends_marks = true; host.sim.net.record = true; host.sim.net.view = vec![None; host.sim.actors.len()]; for a in &mut host.sim.actors { a.bot = true }
        // nobody is called Player here, not even while a bot holds the place
        if let Some(a) = host.sim.actors.first_mut() { if a.name == "Player" { a.name = "Harbour".into() } }
        host.sandbox.tell(); let ledger = Ledger::new(&host); Room { ledger, seats: vec![], log: VecDeque::new(), first: 1, widths: [Global::widths(), Own::widths(), Body::widths(), Seen::widths()], keys, out: vec![], still: false, told: vec![], host }
    }
    /// A new player takes over a bot; somebody with a key gets their own place back.
    pub fn join(&mut self, h: &Hello) -> Result<(usize, Welcome), Refusal> {
        if h.protocol != PROTOCOL { return Err(Refusal::Version) } let tick = self.host.sim.tick as u32; let n = self.host.sim.actors.len();
        let k = if let Some(k) = self.seats.iter().position(|s| h.key != 0 && s.key == h.key) { k } else {
            if self.host.sim.phase == Phase::Over { return Err(Refusal::Over) } self.place(&h.name, h.outfit)? };
        let s = &mut self.seats[k]; s.here = true; s.began = false; s.heard = tick; s.inputs.clear(); s.got = tick; s.ack = 0; s.early = 32; s.base = vec![(0, vec![]); n + 2]; s.cars.clear(); s.past.clear(); s.events.clear(); s.known.clear(); s.due.clear();
        let a = &mut self.host.sim.actors[s.me as usize]; s.last = NetInput { frame: InputFrame { yaw: a.mv.yaw, pitch: a.mv.pitch, ..Default::default() }, ..Default::default() }; a.bot = false; self.host.ai.drive(&self.host.sim, s.me, false);
        for (i, e) in self.ledger.ents.iter().enumerate() { s.known.push(Known::default()); if e.ver > 0 { s.known[i].listed = true; s.due.push(i as u32) } }
        Ok((k, Welcome { me: s.me, actors: n as u32, key: s.key, tick, sites: self.host.sites, mode: self.host.sim.mode(), own: self.host.sim.plan().members(0).count() as u8 }))
    }
    /// A place for somebody who has not come yet: a bot keeps it, and whoever knows the key takes it.
    pub fn reserve(&mut self, name: &str, outfit: u8) -> Result<u64, Refusal> { let k = self.place(name, outfit)?; Ok(self.seats[k].key) }
    fn place(&mut self, name: &str, outfit: u8) -> Result<usize, Refusal> {
        let tick = self.host.sim.tick as u32; let n = self.host.sim.actors.len(); let name = clean_name(name).ok_or(Refusal::Name)?;
        let me = (0..n as u32).find(|i| self.host.sim.actors[*i as usize].alive && !self.seats.iter().any(|s| s.me == *i)).ok_or(Refusal::Full)?; let key = self.keys.next().ok_or(Refusal::Full)? | 1;
        self.seats.push(Seat { me, key, name: name.clone(), here: false, began: false, watch: me, heard: tick, inputs: BTreeMap::new(), last: NetInput::default(), got: tick, early: 32, ack: 0, rtt: 8.0, packets: 0, base: vec![], cars: vec![], past: VecDeque::new(), known: vec![], due: vec![], events: vec![], no_rewind: false, stat: SeatStat::default() });
        let a = &mut self.host.sim.actors[me as usize]; a.name = name; a.outfit = outfit;
        Ok(self.seats.len() - 1)
    }
    /// The player has gone, on purpose or not: a bot takes the body, the place stays theirs for a minute.
    pub fn leave(&mut self, k: usize) { let Some(s) = self.seats.get_mut(k).filter(|s| s.here) else { return }; s.here = false; s.heard = self.host.sim.tick as u32; if let Some(a) = self.host.sim.actors.get_mut(s.me as usize) { a.bot = true } if let Some(v) = self.host.sim.net.view.get_mut(s.me as usize) { *v = None } self.host.ai.drive(&self.host.sim, s.me, true); }
    /// Through whose eyes this seat sees.
    pub fn eyes(&self, k: usize) -> Option<&Actor> { let s = self.seats.get(k)?; eyes(&self.host.sim, s.me, s.watch) }
    /// A packet from a seat. Whatever is wrong with it, the worst that happens is nothing.
    pub fn packet(&mut self, k: usize, p: &[u8]) {
        let now = self.host.sim.tick as u32; let Some(s) = self.seats.get_mut(k).filter(|s| s.here) else { return }; s.stat.up += p.len() as u64; s.packets += 1; if s.packets > PACKETS || p.len() > MAX_PACKET || Tag::of(p) != Some(Tag::Input) { return }
        let Some(m) = InputPacket::read(&mut Reader::new(&p[1..])) else { return }; s.heard = now; s.began = true;
        for (i, inp) in m.inputs.iter().enumerate() { let t = m.first.wrapping_add(i as u32); if t > now && t <= now + MAX_INPUTS as u32 { s.inputs.entry(t).or_insert(*inp); s.got = s.got.max(t) } }
        if m.ack == 0 || m.ack > now { return } if m.ack > s.ack { s.rtt += ((now - m.ack) as f32 - s.rtt) * 0.1; s.ack = m.ack }
        for b in 0..33u32 { if b > 0 && m.mask >> (b - 1) & 1 == 0 { continue } let Some(t) = m.ack.checked_sub(b * EVERY) else { break }; let Some(x) = s.past.iter().position(|r| r.tick == t) else { continue }; let Some(r) = s.past.remove(x) else { continue };
            let mut up = |what: usize, v: Vec<u32>| if let Some(e) = s.base.get_mut(what) { if e.0 < t { *e = (t, v) } }; up(0, r.global); up(1, r.own); for (id, v) in r.bodies { up(2 + id as usize, v) } let first = 2 + self.host.sim.actors.len(); if s.base.len() < first + s.cars.len() { s.base.resize(first + s.cars.len(), (0, vec![])) }
            for (id, v) in r.cars { if let Some(e) = s.base.get_mut(first + id as usize) { if e.0 < t { *e = (t, v) } } }
            for (e, ver) in r.ents { if let Some(n) = s.known.get_mut(e as usize) { if n.sent == ver && n.have == UNSURE { n.have = ver } } } s.events.retain(|e| r.events.binary_search(&e.seq).is_err()) }
    }
    /// One tick of the match. Packets for the seats are in `out` afterwards.
    pub fn tick(&mut self) {
        self.out.clear(); let next = self.host.sim.tick as u32 + 1; if !self.still { self.host.think() }
        for k in 0..self.seats.len() {
            let s = &mut self.seats[k]; s.packets = 0; if s.here && next.saturating_sub(s.heard) > if s.began { SILENCE } else { FIRST } { self.leave(k); continue } if !s.here { continue }
            s.stat.ticks += 1; let i = s.me as usize; while s.inputs.first_key_value().is_some_and(|x| *x.0 < next) { s.inputs.pop_first(); } s.early = s.early.min(s.got as i32 - next as i32);
            let inp = match s.inputs.remove(&next) { Some(i) => i, None => { s.stat.missed += 1; if next > s.got + 15 { s.last.frame.mv = Vec2::ZERO; s.last.frame.fire = false } s.last.held() } };
            // the player may not claim to live further in the past than their confirmations show
            let v = next as f64 - inp.behind as f64 / 16.0; let v = v.max(s.ack as f64 - 12.0).max(next as f64 - REWIND as f64); if let Some(x) = self.host.sim.net.view.get_mut(i) { *x = Some(v).filter(|_| !s.no_rewind) }
            if let Some(x) = self.host.inputs.get_mut(i) { *x = inp.frame } s.last = inp; match inp.cmd { Some(Cmd::Watch(a)) => s.watch = a as u32, Some(c) => self.host.sim.command(s.me, c), None => {} }
        }
        self.host.sim.watched = self.seats.iter().filter(|s| s.here).filter_map(|s| eyes(&self.host.sim, s.me, s.watch)).map(|a| a.id).collect();
        let from = self.host.sim.events.len(); if self.still { self.host.sim.tick += 1 } else { self.host.step() } self.listen(from.min(self.host.sim.events.len()));
        if next % EVERY == 0 { self.ledger.scan(&self.host); let l = &self.ledger; for s in &mut self.seats { s.known.resize(l.ents.len(), Known::default()); for &e in &l.news { let k = &mut s.known[e as usize]; if !k.listed { k.listed = true; s.due.push(e) } } }
            self.ledger.news.clear(); let g = Global::of(&self.host.sim).pack(); for k in 0..self.seats.len() { if self.seats[k].here { let p = self.write(k, &g); let s = &mut self.seats[k].stat; s.down += p.len() as u64; s.packets += 1; s.largest = s.largest.max(p.len() as u32); self.out.push((k, p)) } } }
    }
    /// Sort the events of this tick to whoever perceives them.
    fn listen(&mut self, from: usize) {
        let sim = &mut self.host.sim; let tick = sim.tick as u32; let ev = std::mem::take(&mut sim.events);
        for (i, e) in ev.iter().enumerate() {
            if let GameEvent::ObjectDestroyed { object, .. } = e { self.ledger.object_gone(*object, tick) } let _ = from; let reach = event::reach(e); if reach == Reach::Never { continue } let Some(bits) = event::write(e) else { continue };
            let by = sim.net.spans.iter().find(|s| (s.1..s.2).contains(&(i as u32))).map(|s| s.0); let seq = self.first + self.log.len() as u32; let mut any = false;
            for s in self.seats.iter_mut().filter(|s| s.here) { let Some(a) = eyes(sim, s.me, s.watch) else { continue }; let mine = by == Some(s.me) && event::foretold(e) || event::runner(e) == Some(s.me);
                let yes = !mine && match reach { Reach::All => true, Reach::Pair(a, b) => a == Some(s.me) || b == s.me, Reach::Near(p, r) => p.distance_squared(a.mv.pos) < r * r, Reach::Never => false }; if yes { any = true; s.events.push(Pending { seq, tick, sent: 0, keep: reach == Reach::All }) } }
            if any || !self.log.is_empty() { self.log.push_back(Logged { tick, bits }) } else { self.first += 1 }
        }
        self.told = ev; while self.log.front().is_some_and(|l| tick.saturating_sub(l.tick) > 1200) { self.log.pop_front(); self.first += 1 }
        let first = self.first; for s in &mut self.seats { s.events.retain(|e| e.seq >= first && (e.keep || tick - e.tick < 30)) }
    }
    fn write(&mut self, k: usize, global: &[u32]) -> Vec<u8> {
        let sim = &self.host.sim; let tick = sim.tick as u32; let s = &mut self.seats[k]; let me = &sim.actors[s.me as usize]; let early = std::mem::replace(&mut s.early, 32); let again = (s.rtt as u32 + 4).clamp(4, 60);
        let mut rec = Record { tick, global: global.to_vec(), own: Own { go: self.host.sandbox.go(s.me), mates: Mate::all_of(sim, s.me), ..Own::of(me, sim.tick, |p| p) }.pack(), bodies: vec![], cars: vec![], ents: vec![], events: vec![] };
        // things: what the player does not have, the nearest first, pieces before the rest
        let mut due: Vec<(u32, u32, f32, u32)> = vec![]; let l = &self.ledger; let eye = eyes(sim, s.me, s.watch).unwrap_or(me); let here = eye.mv.pos; let known = &mut s.known;
        let want = |e: &crate::ledger::Ent| if e.thing == Thing::Gone && e.class != Class::Object { 0 } else { e.ver };
        s.due.retain(|&e| { let x = &l.ents[e as usize]; let n = &mut known[e as usize]; let w = want(x); if x.class == Class::Pickup && w != 0 || n.have == w { n.listed = false; return false }
            if x.class == Class::Record { let (sb, k) = (&self.host.sandbox, x.id as usize); if sb.told_only(k).is_some_and(|a| a != s.me) { n.listed = false; return false }
                let far = if sb.told_person(k).is_some() { DOING } else { LOOT }; if sb.told_at(sim, k).is_some_and(|p| p.distance_squared(here) > far * far) { return true } }
            // opened lockers and cupboards and eaten food far away: the player learns of them on coming near, so that nobody can read from them where others are looting
            if matches!(x.thing, Thing::Supply(c) if c.opened) && x.pos.distance_squared(here) > CRATE * CRATE { return true }
            if matches!(x.class, Class::Chest | Class::Store | Class::Food) && x.pos.distance_squared(here) > LOOT * LOOT { return true }
            due.push((match x.class { Class::Player | Class::Projectile => 0, Class::Piece | Class::Object | Class::Door | Class::Record => 1, _ => 2 }, e, x.pos.distance_squared(here), w)); true });
        for &e in &l.loot { let x = &l.ents[e as usize]; let n = &known[e as usize]; let d = x.pos.distance_squared(here); let r = if n.have == 0 { LOOT } else { LOOT + 15.0 }; let w = if d < r * r { x.ver } else { 0 }; if n.have != w && !n.listed { due.push((3, e, d, w)) } }
        due.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.total_cmp(&b.2)).then(a.1.cmp(&b.1)));
        let mut whole = tick; let mut ents = Writer::new(); let room = 620 * 8;
        for (_, e, _, w) in due { let x = &l.ents[e as usize]; let kn = &mut known[e as usize]; let sent = kn.have == UNSURE && kn.sent == w && tick - kn.at < again; let full = ents.len() > room;
            if sent || full { if matches!(x.class, Class::Piece | Class::Door) { whole = whole.min(x.changed.saturating_sub(1)) } continue }
            ents.bit(true); ents.bits(x.class as u32, 4); ents.var(x.id); if w == 0 { Thing::Gone.write(&mut ents) } else { x.thing.write(&mut ents) } rec.ents.push((e, w)); *kn = Known { have: UNSURE, sent: w, at: tick, listed: kn.listed }; }
        let ents = ents.done();
        let mut w = Writer::new(); snap::head(&mut w, tick, s.got.max(tick), early.min(32), whole); let head = w.len(); let base = |what: usize| -> (u32, &[u32]) { match s.base.get(what) { Some((t, v)) if *t > 0 && (tick - t) / EVERY < 60 => ((tick - t) / EVERY, v), _ => (0, &[]) } };
        let (b, v) = base(0); snap::delta(&mut w, &self.widths[0], b, v, &rec.global); let (b, v) = base(1); snap::delta(&mut w, &self.widths[1], b, v, &rec.own); let own = w.len() - head;
        // people: near ones in every message, far ones now and then
        let look = eye.mv.eye(); let dir = math::look_dir(eye.mv.yaw, eye.mv.pitch); let turn = tick / EVERY; let mut who: Vec<(f32, u32)> = sim.actors.iter().filter(|a| a.alive && a.id != s.me && a.mv.mode != MoveMode::Transport).filter_map(|a| { let to = a.center() - look; let d = to.length(); let mate = sim.mates(s.me, a.id); if d > 600.0 && !mate { return None }
            let aimed = to.dot(dir) > d * 0.985 && d < 450.0; let hot = a.id == eye.id || me.last_hit_by == Some(a.id) && sim.time - me.last_hit_time < 5.0; /* whoever aims at him: the glint of the scope is his warning */ let threat = a.ads > 0.2 && math::look_dir(a.mv.yaw, a.mv.pitch).dot(to) < d * -0.995; let every = if d < 80.0 || aimed || hot || threat { 1 } else if d < 250.0 || mate { 3 } else { 10 }; ((turn + a.id) % every == 0).then_some((d, a.id)) }).collect();
        who.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))); let start = w.len(); let limit = MAX_PACKET * 8 - ents.len - 35; let mut cut = false; let seat = sim.actors[eye.id as usize].seat.map(|p| p.vehicle); let whole_car = self.widths[3].iter().map(|n| *n as usize + 1).sum::<usize>() + 24; let most = self.widths[2].iter().map(|n| *n as usize + 1).sum::<usize>() + 16; // a body of which nothing is known
        for (_, id) in who { if w.len() + most + if seat.is_some() { whole_car } else { 0 } > limit { cut = true; break } let v = Body::of(&sim.actors[id as usize], sim.tick).pack(); w.bit(true); w.bits(id, 8); let (b, bv) = base(2 + id as usize); snap::delta(&mut w, &self.widths[2], b, bv, &v); rec.bodies.push((id, v)) }
        w.bit(false);
        // vehicles: the one he sits in first, then the nearest; far ones now and then, and beyond FAR only that they are not here
        s.cars.resize(self.host.cars.cars.len().min(MOST), Told::default()); let first = 2 + sim.actors.len();
        let mut near: Vec<(f32, u32, bool)> = s.cars.iter().enumerate().filter_map(|(i, told)| { let c = &self.host.cars.cars[i]; let own = seat == Some(i as u32); let d = if own { 0.0 } else { c.body.pos.distance(here) }; let there = own || d < FAR;
            if !there && told.state.is_empty() { return None } let every = if d < 150.0 { 1 } else if d < 350.0 { 3 } else { 10 }; ((turn + i as u32) % every == 0).then_some((d, i as u32, there)) }).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (_, id, there) in near { let v = if there { self.host.cars.seen(id as usize).unwrap_or_default() } else { Seen::default() }.pack(); let told = &mut s.cars[id as usize]; let known = s.base.get(first + id as usize).map_or((0, &[][..]), |b| (b.0, &b.1[..]));
            if told.state != v { *told = Told { state: v.clone(), since: tick } } else if known.0 >= told.since { continue } // he has it, and nothing else has been said since
            if w.len() + whole_car > limit { cut = true; break }
            w.bit(true); w.bits(id, 8); let (b, bv) = if known.0 > 0 && (tick - known.0) / EVERY < 60 { ((tick - known.0) / EVERY, known.1) } else { (0, &[][..]) }; snap::delta(&mut w, &self.widths[3], b, bv, &v); rec.cars.push((id, v)) }
        w.bit(false); let bodies = w.len() - start; w.append(&ents); w.bit(false); let start = w.len(); let mut last = None;
        for e in &mut s.events { if e.sent > 0 && tick - e.sent < again.min(8) { continue } let Some(l) = self.log.get((e.seq - self.first) as usize) else { continue }; if w.len() + l.bits.len + 80 > MAX_PACKET * 8 { cut = true; break }
            if last.is_none() { w.bit(true); w.bits(e.seq, 32) } w.bit(true); w.var(last.map_or(0, |p| e.seq - p)); w.var(tick - l.tick); w.append(&l.bits); last = Some(e.seq); e.sent = tick; rec.events.push(e.seq) }
        w.bit(false); let t = &mut s.stat; t.crowded += cut as u32; t.own += own as u64; t.bodies += bodies as u64; t.ents += ents.len as u64; t.events += (w.len() - start) as u64;
        s.past.push_back(rec); while s.past.len() > 64 { s.past.pop_front(); } w.finish()
    }
}
/// Through whose eyes this player sees: their own, and once they are out those of whoever they watch, first the one who took them out.
/// As long as a mate lives only mates: nobody spies for his team.
fn eyes(sim: &Sim, me: ActorId, watch: ActorId) -> Option<&Actor> {
    let a = sim.actors.get(me as usize)?; if a.alive { return Some(a) } let mate = |x: &&Actor| x.alive && sim.mates(x.id, me);
    if let Some(first) = sim.actors.iter().find(mate) { return Some(sim.actors.get(watch as usize).filter(mate).unwrap_or(first)) }
    let on = |i: u32| sim.actors.get(i as usize).filter(|x| x.alive); Some(on(watch).or_else(|| a.last_hit_by.and_then(on)).unwrap_or(a))
}
