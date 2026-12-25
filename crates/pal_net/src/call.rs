//! The line between a player in the menu and the lobby: wishes one way, the whole state the other way, both repeated until the other side has them.
//!
//! **Friends without accounts:** a friendship is one random number that only the two friends know; each keeps it on their own computer. Whoever connects shows the numbers they hold, and the server
//! tells two people who show the same one that the other is here. The server keeps nothing: no list, no names, nothing to search or to steal. Forgetting a number ends the friendship.
use crate::{bits::{Reader, Writer}, chat::{Chat, Lines}, lobby::*, r64, u64_, Link, Refusal, Tag, MAX_PACKET, PROTOCOL};
use pal_core::{MatchMode, TeamSize};
use std::collections::VecDeque;

/// From the player: sent four times a second while something is open, otherwise once a second.
#[derive(Clone, PartialEq, Debug)]
pub struct Call { pub build: u64, /// 0 = new here; otherwise the number from the first [`Word`], which is as good as a password
    pub session: u64, /// the last state that has arrived
    pub seen: u32, pub name: String, pub outfit: u8, pub level: u16, /// the oldest wish that has not been answered, with its number
    pub ask: Option<(u32, Ask)> }
/// To the player: everything as it is now.
#[derive(Clone, PartialEq, Debug)]
pub struct Word { pub session: u64, /// goes up with every change
    pub number: u32, /// the last wish that was dealt with, and why not if it was refused
    pub done: u32, pub no: Option<No>, /// `Party` or `Alone`
    pub tell: Tell, /// a match that waits for this player: knock with this key
    pub go: Option<u64>, /// a friend invites
    pub asked: Option<String>, /// somebody in the party wants to be friends: their place
    pub wants: Option<u8>, /// somebody from outside the party wants to be friends: his name. Answered by [`Ask::Accept`]
    pub meets: Option<String>, /// friends who are here
    pub here: Vec<(u64, Where)>, /// new friendships; repeated until the player shows them
    pub bonds: Vec<(u64, String)> }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Where { Menu, Party(u8), Match, /// at this place of the player's own party
    With(u8) }
impl Where { fn bits(self) -> u32 { match self { Where::Menu => 0, Where::Party(n) => n.clamp(1, PARTY as u8) as u32, Where::Match => 5, Where::With(k) => 6 + (k as u32).min(3) } } fn of(b: u32) -> Option<Where> { Some(match b { 0 => Where::Menu, 1..=4 => Where::Party(b as u8), 5 => Where::Match, 6..=9 => Where::With(b as u8 - 6), _ => return None }) } }
/// Most new friendships in one message.
pub const BONDS: usize = 3;

impl Call {
    /// Padded: whoever calls sends more than a first answer brings, so that nobody can use the server against somebody else.
    pub fn write(&self) -> Vec<u8> { let mut w = Writer::new(); w.bits(Tag::Call as u32, 8); w.bits(PROTOCOL, 32); u64_(&mut w, self.build); u64_(&mut w, self.session); w.bits(self.seen, 32); w.bits(self.outfit as u32, 8); level(&mut w, self.level); name(&mut w, &self.name); w.bit(self.ask.is_some()); if let Some((n, a)) = &self.ask { w.bits(*n, 32); a.write(&mut w) } let mut v = w.finish(); v.resize(v.len().max(200), 0); v }
    pub fn read(p: &[u8]) -> Option<Call> { if p.len() < 200 || p.len() > MAX_PACKET { return None } let mut r = Reader::new(p); if r.bits(8)? != Tag::Call as u32 || r.bits(32)? != PROTOCOL { return None } let (build, session) = (r64(&mut r)?, r64(&mut r)?); let seen = r.bits(32)?; let outfit = r.bits(8)? as u8; let level = r.bits(LEVEL)? as u16; let name = read_name(&mut r)?; let ask = if r.bit()? { Some((r.bits(32)?, Ask::read(&mut r)?)) } else { None }; Some(Call { build, session, seen, name, outfit, level, ask }) }
}
impl Word {
    pub fn write(&self) -> Vec<u8> {
        let mut w = Writer::new(); w.bits(Tag::Word as u32, 8); u64_(&mut w, self.session); w.bits(self.number, 32); w.bits(self.done, 32); w.bit(self.no.is_some()); if let Some(n) = self.no { w.bits(n as u32, 4) } self.tell.write(&mut w);
        w.bit(self.go.is_some()); if let Some(k) = self.go { u64_(&mut w, k) } w.bit(self.asked.is_some()); if let Some(a) = &self.asked { name(&mut w, a) } w.bit(self.wants.is_some()); if let Some(k) = self.wants { w.bits(k as u32, 2) } w.bit(self.meets.is_some()); if let Some(m) = &self.meets { name(&mut w, m) }
        w.bits(self.here.len().min(FRIENDS) as u32, 6); for (t, s) in self.here.iter().take(FRIENDS) { u64_(&mut w, *t); w.bits(s.bits(), 4) } w.bits(self.bonds.len().min(BONDS) as u32, 2); for (t, n) in self.bonds.iter().take(BONDS) { u64_(&mut w, *t); name(&mut w, n) } w.finish()
    }
    pub fn read(p: &[u8]) -> Option<Word> {
        if p.len() > MAX_PACKET { return None } let mut r = Reader::new(p); let r = &mut r; if r.bits(8)? != Tag::Word as u32 { return None } let session = r64(r)?; let (number, done) = (r.bits(32)?, r.bits(32)?); let no = if r.bit()? { Some(*No::ALL.get(r.bits(4)? as usize)?) } else { None }; let tell = Tell::read(r)?; if !matches!(tell, Tell::Party(_) | Tell::Alone) { return None }
        let go = if r.bit()? { Some(r64(r)?) } else { None }; let asked = if r.bit()? { Some(read_name(r)?) } else { None }; let wants = if r.bit()? { Some(r.bits(2)? as u8) } else { None }; let meets = if r.bit()? { Some(read_name(r)?) } else { None }; let n = r.bits(6)? as usize; if n > FRIENDS { return None } let here: Option<Vec<_>> = (0..n).map(|_| Some((r64(r)?, Where::of(r.bits(4)?)?))).collect();
        let n = r.bits(2)?; let bonds: Option<Vec<_>> = (0..n).map(|_| Some((r64(r)?, read_name(r)?))).collect(); Some(Word { session, number, done, no, tell, go, asked, wants, meets, here: here?, bonds: bonds? })
    }
}

/// The player's end of the line. Call [`Caller::tick`] 60 times a second; everything to show is in `word`.
pub struct Caller { pub name: String, pub outfit: u8, /// 0 = not known
    pub level: u16, build: u64, session: u64, asks: VecDeque<(u32, Ask)>, last: u32, wait: u32, silence: u32, /// as last told; none before the first answer
    pub word: Option<Word>, /// why the last wish was refused, until the next one
    pub refused: Option<No>, /// this server does not talk to this game
    pub shut: Option<Refusal>, /// friendships this player holds, with the name the other one had. The caller of this keeps them on disk
    pub friends: Vec<(u64, String)>, /// what the party writes to each other
    pub chat: Chat, told: bool, /// what a party that is being opened shall play; the server begins every party as Solo with building
    wish: Option<MatchMode> }
impl Caller {
    pub fn new(build: u64, name: &str, outfit: u8, friends: Vec<(u64, String)>) -> Caller { Caller { name: name.into(), outfit, level: 0, build, session: 0, asks: VecDeque::new(), last: 0, wait: 0, silence: 0, word: None, refused: None, shut: None, friends, chat: Chat::default(), told: false, wish: None } }
    /// A wish; they are carried out one after the other.
    pub fn ask(&mut self, a: Ask) { if self.asks.len() < 16 { self.refused = None; self.last = self.last.wrapping_add(1); self.asks.push_back((self.last, a)); if self.asks.len() == 1 { self.wait = 0 } } }
    /// Opens a party that plays `mode`, or as many as have joined by then if that is more.
    pub fn open(&mut self, name: String, outfit: u8, mode: MatchMode) {
        self.ask(Ask::Open { name, outfit });
        self.wish = Some(mode);
    }
    /// The party stands: tell the server what it shall play.
    fn choose(&mut self) {
        if self.asks.iter().any(|a| matches!(a.1, Ask::Open { .. })) { return }
        let Some(wish) = self.wish.take() else { return };
        let Some(Tell::Party(party)) = self.word.as_ref().map(|w| &w.tell) else { return };
        if party.you != party.leader { return }
        let team = if wish.team.people() < party.friends.len() { TeamSize::for_people(party.friends.len()) } else { wish.team };
        let (other_team, other_build) = (team != party.mode, wish.build != party.build);
        if other_team { self.ask(Ask::Mode(team)) }
        if other_build { self.ask(Ask::Build(wish.build)) }
    }
    pub fn forget(&mut self, t: u64) { self.friends.retain(|f| f.0 != t); self.told = false }
    /// Seconds without a word.
    pub fn silence(&self) -> f32 { self.silence as f32 / 60.0 }
    pub fn waiting(&self) -> bool { !self.asks.is_empty() }
    /// True when something has changed.
    pub fn tick(&mut self, link: &mut impl Link) -> bool {
        let mut new = false; self.silence = self.silence.saturating_add(1);
        for _ in 0..64 { let Some(p) = link.recv() else { break }; if let [t, k] = p[..] { if t == Tag::Refused as u8 && self.word.is_none() { self.shut = Refusal::ALL.get(k as usize).copied() } } if Tag::of(&p) == Some(Tag::Lines) { if let Some(l) = Lines::read(&p) { self.chat.hear(l); new = true } continue } let Some(w) = Word::read(&p) else { continue }; self.shut = None; self.silence = 0;
            // another number: the server has started again or has given us up. Then it knows nothing of us, not our friends either
            if w.session != self.session { self.session = w.session; self.told = false; self.word = None; self.wait = 0; self.chat.new_server() } if self.word.as_ref().is_some_and(|o| w.number.wrapping_sub(o.number) as i32 <= 0) { continue }
            while self.asks.front().is_some_and(|a| w.done.wrapping_sub(a.0) as i32 >= 0) { let a = self.asks.pop_front(); if a.is_some_and(|a| a.0 == w.done) { self.refused = w.no } self.wait = 0 }
            for (t, n) in &w.bonds { if !self.friends.iter().any(|f| f.0 == *t) && self.friends.len() < FRIENDS { self.friends.push((*t, n.clone())); self.told = false } }
            // friends are listed under the name they go by today
            if let Tell::Party(p) = &w.tell { for (t, s) in &w.here { if let (Where::With(k), Some(f)) = (s, self.friends.iter_mut().find(|f| f.0 == *t)) { if let Some(m) = p.friends.get(*k as usize).filter(|m| m.name != f.1) { f.1 = m.name.clone() } } } } self.word = Some(w); new = true; self.choose() }
        if !self.told && self.session != 0 && self.asks.len() < 16 { self.told = true; self.last = self.last.wrapping_add(1); let a = Ask::Friends(self.friends.iter().map(|f| f.0).collect()); self.asks.push_back((self.last, a)); self.wait = 0 }
        if self.wait == 0 { self.wait = if self.asks.is_empty() && self.session != 0 { 60 } else { 15 }; let seen = self.word.as_ref().map_or(0, |w| w.number); let ask = self.asks.front().filter(|_| self.session != 0).cloned(); link.send(&Call { build: self.build, session: self.session, seen, name: self.name.clone(), outfit: self.outfit, level: self.level, ask }.write()) } self.wait -= 1; if self.session != 0 { self.chat.tick(self.session, link) } new
    }
}
