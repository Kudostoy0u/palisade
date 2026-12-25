//! Everything one server holds: the people in the menu, their parties and friendships, and the matches. Knows no sockets: packets go in with their address and come out in `out`.
//! 60 calls of [`Hall::tick`] are a second; there is no other clock.
use crate::{host::Host, island::Island, lobby::*, random::Source, room::Room, talk::Talks};
use pal_core::{MatchMode, TeamPlan};
use pal_sim::Phase;
use pal_net::{call::*, chat::Talk, lobby::*, *};
use std::{collections::BTreeMap, net::{IpAddr, SocketAddr}, sync::{mpsc, Arc}};

/// People at once, matches at once, new people per address and minute, packets per person and second.
const PEOPLE: usize = 32; pub const GAMES: usize = 6; const NEW: u32 = 24; const CALLS: u32 = 24;
/// Seconds without a word until somebody counts as gone, and until they are forgotten. Seconds a match goes on after its end, and with nobody in it.
const SILENT: u64 = 6; const FORGET: u64 = 75; const AFTER: u32 = 20; const EMPTY: u32 = 90;

struct Person { who: Who, session: u64, at: SocketAddr, name: String, outfit: u8, level: u16, heard: u64, calls: u32, done: u32, no: Option<No>, friends: Vec<u64>, bonds: Vec<(u64, String)>, /// wants to be friends with these
    likes: Vec<Who>, /// who invites, and until when
    asked: Option<(Who, u64)>, number: u32, seen: u32, last: Option<Word>, sent: u64, here: bool }
struct Game { id: u32, code: Code, players: Vec<(Who, String, u8)>, coming: Option<mpsc::Receiver<Host>>, room: Option<Room>, keys: Vec<(Who, u64)>, over: u32, empty: u32 }
/// How matches are made; tests use small ones.
#[derive(Clone, Copy, Debug)]
pub struct Plan { pub actors: u32, pub skill: f32, pub ground: bool }
pub struct Hall { island: Arc<Island>, mark: u64, build: u64, plan: Plan, keys: Source, lobby: Lobby, talks: Talks, people: Vec<Person>, games: Vec<Game>, /// matches at once
    pub most: usize, guests: BTreeMap<SocketAddr, (u32, usize, Vec<u8>)>, fresh: BTreeMap<IpAddr, u32>, next: u32, ids: u32, clock: u64, /// no new matches: the machine is not booked for much longer
    pub closing: bool, pub out: Vec<(SocketAddr, Vec<u8>)> }
impl Hall {
    pub fn new(island: Arc<Island>, mark: u64, build: u64, plan: Plan, keys: Source, codes: Source) -> Hall { Hall { island, mark, build, plan, keys, lobby: Lobby::new(codes, PEOPLE), talks: Talks::default(), people: vec![], games: vec![], most: GAMES, guests: BTreeMap::new(), fresh: BTreeMap::new(), next: 1, ids: 1, clock: 0, closing: false, out: vec![] } }
    /// People in the menu or in a match.
    pub fn people(&self) -> usize { self.people.iter().filter(|p| p.here).count().max(self.guests.len()) }
    pub fn rooms(&self) -> impl Iterator<Item = &Room> { self.games.iter().filter_map(|g| g.room.as_ref()) }
    pub fn rooms_mut(&mut self) -> impl Iterator<Item = &mut Room> { self.games.iter_mut().filter_map(|g| g.room.as_mut()) }
    fn secs(&self) -> u64 { self.clock / 60 }
    fn find(&self, who: Who) -> Option<usize> { self.people.iter().position(|p| p.who == who) }

    pub fn packet(&mut self, from: SocketAddr, p: &[u8]) {
        match Tag::of(p) {
            Some(Tag::Call) => if let Some(c) = Call::read(p) { self.call(from, c) },
            Some(Tag::Talk) => if let Some(t) = Talk::read(p) { self.talk(t) },
            Some(Tag::Hello) => self.hello(from, p),
            Some(Tag::Input) => if let Some((g, seat, _)) = self.guests.get(&from) { if let Some(r) = self.games.iter_mut().find(|x| x.id == *g).and_then(|g| g.room.as_mut()) { r.packet(*seat, p) } },
            Some(Tag::Bye) => if let Some((g, seat, _)) = self.guests.remove(&from) { if let Some(r) = self.games.iter_mut().find(|x| x.id == g).and_then(|g| g.room.as_mut()) { r.leave(seat) } }, _ => {}
        }
    }
    /// Into a match: only with the key that was given out for a place in it.
    fn hello(&mut self, from: SocketAddr, p: &[u8]) {
        if let Some((_, _, w)) = self.guests.get(&from) { let w = w.clone(); self.out.push((from, w)); return } let Some(h) = Hello::read(p) else { return };
        let r = if h.build != self.build { Err(Refusal::Version) } else if h.island != self.mark { Err(Refusal::Island) } else if h.key == 0 { Err(Refusal::Unknown) } else { match self.games.iter_mut().find(|g| g.keys.iter().any(|k| k.1 == h.key)) { Some(g) => match &mut g.room { Some(r) => r.join(&h).map(|(s, w)| (g.id, s, w)), None => Err(Refusal::Unknown) }, None => Err(Refusal::Unknown) } };
        match r { Ok((g, seat, w)) => { self.guests.retain(|_, x| x.0 != g || x.1 != seat); let w = w.write(); self.out.push((from, w.clone())); self.guests.insert(from, (g, seat, w)); } Err(e) => self.out.push((from, vec![Tag::Refused as u8, Refusal::ALL.iter().position(|x| *x == e).unwrap_or(0) as u8])) }
    }

    /// The chat of a party. The answer goes to where this person's calls come from.
    fn talk(&mut self, talk: Talk) {
        let Some(p) = self.people.iter_mut().find(|p| talk.session != 0 && p.session == talk.session) else { return };
        p.calls += 1; if p.calls <= CALLS && p.here { self.talks.hear(p.who, &p.name, talk, self.clock) }
    }
    fn call(&mut self, from: SocketAddr, c: Call) {
        if c.build != self.build { self.out.push((from, vec![Tag::Refused as u8, 0])); return } let now = self.secs();
        // by the number; the first call may arrive twice before its answer does
        let known = self.people.iter().position(|p| if c.session != 0 { p.session == c.session } else { p.at == from && p.last.as_ref().is_none_or(|_| p.seen == 0) });
        let k = match known { Some(k) => k, None => {
            let n = self.fresh.entry(from.ip()).or_insert(0); if *n >= NEW || self.people.len() >= PEOPLE { return } *n += 1; let Some(session) = self.keys.next().filter(|s| *s != 0) else { return }; let who = self.next; self.next = self.next.wrapping_add(1).max(1);
            self.people.push(Person { who, session, at: from, name: c.name.clone(), outfit: c.outfit, level: c.level, heard: now, calls: 0, done: 0, no: None, friends: vec![], bonds: vec![], likes: vec![], asked: None, number: 0, seen: 0, last: None, sent: 0, here: true }); self.people.len() - 1 } };
        let p = &mut self.people[k]; p.calls += 1; if p.calls > CALLS { return } p.at = from; p.heard = now; p.name = c.name; p.outfit = c.outfit; p.level = c.level; p.seen = c.seen; let who = p.who; if !p.here { p.here = true; self.lobby.back(who, who); }
        if let Some((n, a)) = c.ask { let p = &self.people[k]; if n.wrapping_sub(p.done) as i32 > 0 { let no = self.ask(k, a, now).err(); if let Some(k) = self.find(who) { let p = &mut self.people[k]; p.done = n; p.no = no } } }
        // every call is answered, so that the player knows that the line is good
        if let Some(k) = self.find(who) { self.tell(k, true) }
    }
    fn ask(&mut self, k: usize, a: Ask, now: u64) -> Result<(), No> {
        let (who, name, outfit) = { let p = &self.people[k]; (p.who, p.name.clone(), p.outfit) };
        let holds = |s: &Self, t: u64| -> Result<usize, No> { if !s.people[k].friends.contains(&t) { return Err(No::NotHere) } s.people.iter().position(|p| p.who != who && p.here && p.friends.contains(&t)).ok_or(No::NotHere) };
        match a {
            Ask::Friends(v) => { let p = &mut self.people[k]; p.friends = v.into_iter().filter(|t| *t != 0).take(FRIENDS).collect(); let f = p.friends.clone(); p.bonds.retain(|b| !f.contains(&b.0)); Ok(()) }
            Ask::Befriend(seat) => { let other = self.lobby.mate(who, seat).ok_or(No::NotHere)?; let o = self.find(other).ok_or(No::NotHere)?; self.befriend(k, o) }
            Ask::AddName(target) => {
                self.lobby.lookup(who, now)?;
                let target = target.to_lowercase();
                let mut matches = self.people.iter().enumerate().filter(|(_, p)| {
                    p.who != who && p.here && p.name.to_lowercase() == target
                });
                let (other, _) = matches.next().ok_or(No::Nobody)?;
                // Display names aren't accounts. Never guess between two people.
                if matches.next().is_some() {
                    return Err(No::Nobody);
                }
                self.befriend(k, other)
            }
            Ask::Meet { code, name } => {
                let there = self.lobby.there(who, code, now)?;
                let named = |p: &Person| p.here && there.contains(&p.who) && p.name.to_lowercase() == name.to_lowercase();
                let o = self.people.iter().position(named).ok_or(No::Nobody)?;
                self.befriend(k, o)
            }
            Ask::Accept(yes) => {
                let o = self.outsider(k).ok_or(No::NotHere)?;
                if yes { return self.befriend(k, o) }
                self.people[o].likes.retain(|w| *w != who);
                Ok(())
            }
            Ask::Invite(t) => { let o = holds(self, t)?; let c = self.lobby.code(who).ok_or(No::NoParty)?; if self.lobby.size(c) >= PARTY { return Err(No::Full) } let p = &mut self.people[o]; if p.asked.is_none_or(|a| a.1 <= now || a.0 == who) { p.asked = Some((who, now + 60)); Ok(()) } else { Err(No::Busy) } }
            Ask::Follow(t) => { let o = holds(self, t)?; let code = self.lobby.code(self.people[o].who).ok_or(No::NotHere)?; self.lobby.ask(who, Ask::Join { code, name, outfit }, now).map(|_| ()) }
            Ask::Answer(yes) => { let Some((by, until)) = self.people[k].asked.take() else { return Err(No::NotHere) }; if !yes { return Ok(()) } if until <= now { return Err(No::NotHere) } let code = self.lobby.code(by).ok_or(No::NotHere)?; self.lobby.ask(who, Ask::Join { code, name, outfit }, now).map(|_| ()) }
            // names and outfits count as in the call that brought the wish
            Ask::Open { .. } => self.lobby.ask(who, Ask::Open { name, outfit }, now).map(|_| ()), Ask::Join { code, .. } => self.lobby.ask(who, Ask::Join { code, name, outfit }, now).map(|_| ()),
            Ask::Start => { if self.closing || self.games.len() >= self.most { return Err(No::Busy) } let Some(s) = self.lobby.ask(who, Ask::Start, now)? else { return Ok(()) }; let (Some(seed), Some(sites)) = (self.keys.next(), self.keys.next()) else { self.lobby.finished(s.code); return Err(No::Busy) };
                // two to four seconds of work: beside the running matches, not between their ticks
                let mode = MatchMode { team: s.mode, build: s.build }; let teams = TeamPlan::new(mode.team, s.players.len(), mode.players(self.plan.actors));
                let (tx, rx) = mpsc::channel(); let (island, plan) = (self.island.clone(), self.plan); let made = std::thread::Builder::new().name("new match".into()).spawn(move || { let _ = tx.send(Host::with_teams(&island, seed, sites, &teams, mode, plan.skill, plan.ground)); });
                if made.is_err() { self.lobby.finished(s.code); return Err(No::Busy) } let id = self.ids; self.ids += 1; self.games.push(Game { id, code: s.code, players: s.players, coming: Some(rx), room: None, keys: vec![], over: 0, empty: 0 }); Ok(()) }
            a => self.lobby.ask(who, a, now).map(|_| ())
        }
    }
    /// Friends only when both want it; then both get the same fresh number.
    fn befriend(&mut self, k: usize, o: usize) -> Result<(), No> {
        let [me, other] = [k, o].map(|i| &self.people[i]);
        let (my_name, other_name) = (me.name.clone(), other.name.clone());
        let (my_who, other_who) = (me.who, other.who);
        let friends = me.friends.iter().any(|t| other.friends.contains(t)) || me.bonds.iter().any(|b| other.bonds.iter().any(|c| c.0 == b.0));
        if friends {
            return Ok(());
        }
        if !other.likes.contains(&my_who) {
            let likes = &mut self.people[k].likes;
            if !likes.contains(&other_who) {
                if likes.len() >= 8 {
                    likes.remove(0);
                }
                likes.push(other_who);
            }
            return Ok(());
        }
        if [me, other].iter().any(|p| p.bonds.len() >= BONDS || p.friends.len() >= FRIENDS) {
            return Err(No::Busy);
        }
        let number = self.keys.next().filter(|t| *t != 0).ok_or(No::Busy)?;
        self.people[o].likes.retain(|w| *w != my_who);
        self.people[k].likes.retain(|w| *w != other_who);
        self.people[k].bonds.push((number, other_name));
        self.people[o].bonds.push((number, my_name));
        Ok(())
    }
    /// Who wants to be friends with this person and does not sit in the same party.
    fn outsider(&self, k: usize) -> Option<usize> {
        let who = self.people[k].who;
        let inside = |o: Who| (0..PARTY as u8).any(|i| self.lobby.mate(who, i) == Some(o));
        self.people.iter().position(|p| p.here && p.likes.contains(&who) && !inside(p.who))
    }
    /// The party as this person sees it, with the levels its people have named.
    fn party(&self, p: &Person) -> Tell {
        let mut tell = self.lobby.view(p.who);
        if let Tell::Party(party) = &mut tell {
            for (i, friend) in party.friends.iter_mut().enumerate() {
                let who = self.lobby.mate(p.who, i as u8).unwrap_or(p.who);
                friend.level = self.find(who).map_or(0, |o| self.people[o].level);
            }
        }
        tell
    }
    /// What this person may know now.
    fn word(&self, k: usize) -> Word {
        let p = &self.people[k]; let now = self.secs(); let where_ = |o: &Person| if let Some(k) = (0..PARTY as u8).find(|k| self.lobby.mate(p.who, *k) == Some(o.who)) { Where::With(k) } else if self.games.iter().any(|g| g.keys.iter().any(|x| x.0 == o.who)) { Where::Match } else if let Some(c) = self.lobby.code(o.who) { Where::Party(self.lobby.size(c) as u8) } else { Where::Menu };
        let here = p.friends.iter().filter_map(|t| self.people.iter().find(|o| o.who != p.who && o.here && o.friends.contains(t)).map(|o| (*t, where_(o)))).collect();
        let wants = (0..PARTY as u8).find(|i| self.lobby.mate(p.who, *i).is_some_and(|w| self.people.iter().any(|o| o.who == w && o.likes.contains(&p.who))));
        Word { session: p.session, number: 0, done: p.done, no: p.no, tell: self.party(p), go: self.games.iter().find_map(|g| g.keys.iter().find(|x| x.0 == p.who)).map(|x| x.1), asked: p.asked.filter(|a| a.1 > now).and_then(|a| self.find(a.0)).map(|o| self.people[o].name.clone()), wants, meets: self.outsider(k).map(|o| self.people[o].name.clone()), here, bonds: p.bonds.clone() }
    }
    fn tell(&mut self, k: usize, always: bool) {
        let mut w = self.word(k); let clock = self.clock; let p = &mut self.people[k]; w.number = p.number; if p.last.as_ref() != Some(&w) { p.number = p.number.wrapping_add(1).max(1); w.number = p.number; p.last = Some(w.clone()); p.sent = 0 }
        if always || p.seen != p.number && (p.sent == 0 || clock - p.sent >= 15) { p.sent = clock.max(1); self.out.push((p.at, w.write())) }
    }

    /// One 60th of a second: all matches, then whoever has to be told something.
    pub fn tick(&mut self) {
        self.clock += 1; let now = self.secs(); if self.clock % 60 == 0 { for p in &mut self.people { p.calls = 0 } if now % 60 == 0 { self.fresh.clear() }
            for k in 0..self.people.len() { let p = &mut self.people[k]; if p.here && now.saturating_sub(p.heard) >= SILENT && !self.guests.values().any(|g| self.games.iter().any(|x| x.id == g.0 && x.room.as_ref().and_then(|r| r.seats.get(g.1)).is_some_and(|s| x.keys.iter().any(|y| y.0 == p.who && y.1 == s.key)))) { p.here = false; let w = p.who; self.lobby.lost(w, now) } }
            self.lobby.tick(now); let l = &self.lobby; self.people.retain(|p| p.here || now.saturating_sub(p.heard) < FORGET || l.code(p.who).is_some()); let all: Vec<Who> = self.people.iter().map(|p| p.who).collect(); for p in &mut self.people { p.likes.retain(|w| all.contains(w)); if p.asked.is_some_and(|a| a.1 <= now || !all.contains(&a.0)) { p.asked = None } } }
        for g in &mut self.games {
            if let Some(rx) = &g.coming { match rx.try_recv() { Ok(h) => { let mut r = Room::with(h, match &self.keys { Source::System => Source::System, Source::Test(r) => Source::Test(r.clone()) }); for (w, name, outfit) in &g.players { if let Ok(k) = r.reserve(name, *outfit) { g.keys.push((*w, k)) } } g.room = Some(r); g.coming = None } Err(mpsc::TryRecvError::Empty) => {} Err(_) => { g.coming = None; g.over = u32::MAX } } }
            let Some(r) = &mut g.room else { continue }; r.tick(); for (k, p) in r.out.drain(..) { if let Some((a, _)) = self.guests.iter().find(|x| x.1.0 == g.id && x.1.1 == k) { self.out.push((*a, p)) } }
            if r.host.sim.phase == Phase::Over { g.over += 1 } g.empty = if r.seats.iter().any(|s| s.here) { 0 } else { g.empty + 1 };
        }
        let mut k = 0; while k < self.games.len() { let g = &self.games[k]; if g.over > AFTER * 60 || g.empty > EMPTY * 60 { let g = self.games.remove(k); self.guests.retain(|_, x| x.0 != g.id); self.lobby.finished(g.code) } else { k += 1 } }
        self.guests.retain(|_, x| self.games.iter().any(|g| g.id == x.0 && g.room.as_ref().and_then(|r| r.seats.get(x.1)).is_some_and(|s| s.here)));
        self.lobby.news.clear(); if self.clock % 6 == 0 { for k in 0..self.people.len() { if self.people[k].here { self.tell(k, false) } }
            let all: Vec<_> = self.people.iter().map(|p| (p.who, self.lobby.code(p.who))).collect(); self.talks.people(&all); for p in self.people.iter().filter(|p| p.here) { if let Some(l) = self.talks.tell(p.who, self.clock) { self.out.push((p.at, l)) } } }
    }
}
