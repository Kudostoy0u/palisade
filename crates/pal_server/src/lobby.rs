//! Parties of up to four (docs/ONLINE.md, stage 4). Knows neither sockets nor clocks nor matches: the caller says who asks, what, and which second it is.
use crate::random::Source;
use pal_net::{clean_name, lobby::*};
use std::collections::BTreeMap;

/// One connection, by a number that the caller hands out and never uses twice.
pub type Who = u32;
/// Seconds after which somebody silent hands on the lead, and loses the place.
const LEAD: u64 = 15;
const KEEP: u64 = 60;
/// Wrong codes in a minute before somebody has to wait. Counted per connection: the caller has to limit new connections per address, or a stranger simply connects again.
const TRIES: u32 = 8;

struct Member { who: Who, name: String, outfit: u8, ready: bool, /// since when there is no connection
    gone: Option<u64> }
struct Group { mode: TeamSize, build: bool, leader: Who, playing: bool, members: Vec<Member> }
/// A party that sets off: these people, in this order, as one team.
#[derive(Clone, PartialEq, Debug)]
pub struct Start { pub code: Code, pub mode: TeamSize, pub build: bool, pub players: Vec<(Who, String, u8)> }

pub struct Lobby { groups: BTreeMap<Code, Group>, of: BTreeMap<Who, Code>, wrong: BTreeMap<Who, (u64, u32)>, keys: Source, most: usize, /// everybody who has to be told the new state
    pub news: Vec<Who> }
impl Lobby {
    /// `most`: people in parties at the same time.
    pub fn new(keys: Source, most: usize) -> Lobby { Lobby { groups: BTreeMap::new(), of: BTreeMap::new(), wrong: BTreeMap::new(), keys, most, news: vec![] } }
    pub fn people(&self) -> usize { self.of.len() }
    /// The state as this person sees it.
    pub fn view(&self, who: Who) -> Tell {
        let Some((code, g)) = self.of.get(&who).and_then(|c| Some((*c, self.groups.get(c)?))) else { return Tell::Alone }; let at = |w: Who| g.members.iter().position(|m| m.who == w).unwrap_or(0) as u8;
        Tell::Party(Party { code, mode: g.mode, build: g.build, playing: g.playing, leader: at(g.leader), you: at(who), friends: g.members.iter().map(|m| Friend { name: m.name.clone(), outfit: m.outfit, ready: m.ready, here: m.gone.is_none(), level: 0 }).collect() })
    }
    fn tell(&mut self, code: Code) { if let Some(g) = self.groups.get(&code) { for m in &g.members { if !self.news.contains(&m.who) { self.news.push(m.who) } } } }

    /// One wish. A start comes back as `Some`: the caller opens the match and calls `finished` when it is over.
    pub fn ask(&mut self, who: Who, a: Ask, now: u64) -> Result<Option<Start>, No> {
        // whoever speaks is here again: otherwise a leader taken for lost could start a match without anybody in it
        if let Some(code) = self.of.get(&who).copied() { let gone = self.groups.get_mut(&code).and_then(|g| g.members.iter_mut().find(|m| m.who == who)).is_some_and(|m| m.gone.take().is_some()); if gone { self.tell(code) } }
        match a {
            Ask::Open { name, outfit } => { let name = clean_name(&name).ok_or(No::BadName)?; if self.of.len() >= self.most && !self.of.contains_key(&who) { return Err(No::Busy) } let code = self.fresh().ok_or(No::Busy)?; self.leave(who);
                self.groups.insert(code, Group { mode: TeamSize::Solo, build: true, leader: who, playing: false, members: vec![Member { who, name, outfit, ready: false, gone: None }] }); self.of.insert(who, code); self.tell(code) }
            Ask::Join { code, name, outfit } => { let name = clean_name(&name).ok_or(No::BadName)?; let w = self.wrong.entry(who).or_insert((now, 0)); if now.saturating_sub(w.0) >= 60 { *w = (now, 0) } if w.1 >= TRIES { return Err(No::TooManyTries) }
                let Some(g) = self.groups.get(&code) else { w.1 += 1; return Err(No::NoSuchCode) }; if self.of.get(&who) == Some(&code) { return Ok(None) } if g.members.len() >= PARTY { return Err(No::Full) } if self.of.len() >= self.most && !self.of.contains_key(&who) { return Err(No::Busy) }
                self.leave(who); let g = self.groups.get_mut(&code).ok_or(No::NoSuchCode)?; g.members.push(Member { who, name, outfit, ready: false, gone: None }); if g.members.len() > g.mode.people() { g.mode = TeamSize::for_people(g.members.len()) } self.of.insert(who, code); self.tell(code) }
            Ask::Leave => { if !self.of.contains_key(&who) { return Err(No::NoParty) } self.leave(who); self.news.push(who) }
            Ask::Ready(r) => { let (code, g) = self.mine(who)?; if let Some(m) = g.members.iter_mut().find(|m| m.who == who) { m.ready = r } self.tell(code) }
            Ask::Outfit(o) => { let (code, g) = self.mine(who)?; if let Some(m) = g.members.iter_mut().find(|m| m.who == who) { m.outfit = o } self.tell(code) }
            // a smaller mode than the party has people is not possible; whoever was ready was ready for something else
            Ask::Mode(m) => { let (code, g) = self.lead(who)?; if m.people() < g.members.len() { return Err(No::Full) } if g.mode != m { g.mode = m; for x in &mut g.members { x.ready = false } } self.tell(code) }
            Ask::Build(b) => { let (code, g) = self.lead(who)?; if g.build != b { g.build = b; for x in &mut g.members { x.ready = false } } self.tell(code) }
            Ask::Kick(k) => { let (_, g) = self.lead(who)?; let out = g.members.get(k as usize).map(|m| m.who).filter(|w| *w != who).ok_or(No::NoParty)?; self.leave(out); self.news.push(out) }
            Ask::Start => { let (code, g) = self.lead(who)?; if g.members.iter().any(|m| m.who != who && m.gone.is_none() && !m.ready) { return Err(No::NotReady) } g.playing = true;
                let s = Start { code, mode: g.mode, build: g.build, players: g.members.iter().filter(|m| m.gone.is_none()).map(|m| (m.who, m.name.clone(), m.outfit)).collect() }; self.tell(code); return Ok(Some(s)) }
            // friends are not the business of parties: see `hall`
            Ask::Friends(_) | Ask::Befriend(_) | Ask::Invite(_) | Ask::Follow(_) | Ask::Answer(_) | Ask::Meet { .. } | Ask::Accept(_) | Ask::AddName(_) => {}
        } Ok(None)
    }
    /// Everybody in the party with this code, for somebody who wants to be friends with one of them. Every question counts like a wrong code, also a good one:
    /// it is a word to a stranger.
    pub fn there(&mut self, who: Who, code: Code, now: u64) -> Result<Vec<Who>, No> {
        self.lookup(who, now)?;
        let group = self.groups.get(&code).ok_or(No::Nobody)?;
        Ok(group.members.iter().map(|m| m.who).filter(|w| *w != who).collect())
    }
    /// One shared budget for both kinds of friend request.
    pub fn lookup(&mut self, who: Who, now: u64) -> Result<(), No> {
        let tries = self.wrong.entry(who).or_insert((now, 0));
        if now.saturating_sub(tries.0) >= 60 {
            *tries = (now, 0);
        }
        if tries.1 >= TRIES {
            return Err(No::TooManyTries);
        }
        tries.1 += 1;
        Ok(())
    }
    /// The party of this person.
    pub fn code(&self, who: Who) -> Option<Code> { self.of.get(&who).copied() }
    /// Who else sits in a place of the party of this person.
    pub fn mate(&self, who: Who, place: u8) -> Option<Who> { self.groups.get(self.of.get(&who)?)?.members.get(place as usize).map(|m| m.who).filter(|w| *w != who) }
    pub fn size(&self, code: Code) -> usize { self.groups.get(&code).map_or(0, |g| g.members.len()) }
    pub fn playing(&self, code: Code) -> bool { self.groups.get(&code).is_some_and(|g| g.playing) }
    fn fresh(&mut self) -> Option<Code> { for _ in 0..16 { let c = Code::from_random(self.keys.next()?); if !self.groups.contains_key(&c) { return Some(c) } } None }
    fn mine(&mut self, who: Who) -> Result<(Code, &mut Group), No> { let code = *self.of.get(&who).ok_or(No::NoParty)?; let g = self.groups.get_mut(&code).ok_or(No::NoParty)?; if g.playing { return Err(No::Playing) } Ok((code, g)) }
    fn lead(&mut self, who: Who) -> Result<(Code, &mut Group), No> { let (c, g) = self.mine(who)?; if g.leader != who { return Err(No::NotLeader) } Ok((c, g)) }
    fn leave(&mut self, who: Who) {
        let Some(code) = self.of.remove(&who) else { return }; let Some(g) = self.groups.get_mut(&code) else { return }; g.members.retain(|m| m.who != who);
        if g.members.is_empty() { self.groups.remove(&code); return } if g.leader == who { Self::pass_on(g) } self.tell(code)
    }
    /// To whoever has been here longest and still is.
    fn pass_on(g: &mut Group) { if let Some(m) = g.members.iter().find(|m| m.gone.is_none()).or(g.members.first()) { g.leader = m.who } }
    /// The match of this party is over: everybody is back in the lobby and decides anew.
    pub fn finished(&mut self, code: Code) { if let Some(g) = self.groups.get_mut(&code) { g.playing = false; for m in &mut g.members { m.ready = false } } self.tell(code) }
    /// The connection is gone, or there again (perhaps under a new number).
    pub fn lost(&mut self, who: Who, now: u64) { if let Some(code) = self.of.get(&who).copied() { if let Some(m) = self.groups.get_mut(&code).and_then(|g| g.members.iter_mut().find(|m| m.who == who)) { if m.gone.is_none() { m.gone = Some(now); m.ready = false } } self.tell(code) } }
    pub fn back(&mut self, was: Who, is: Who) -> bool {
        if was != is && self.of.contains_key(&is) { return false } let Some(code) = self.of.get(&was).copied() else { return false }; let Some(g) = self.groups.get_mut(&code) else { return false }; let Some(m) = g.members.iter_mut().find(|m| m.who == was) else { return false };
        m.who = is; m.gone = None; if g.leader == was { g.leader = is } self.of.remove(&was); self.of.insert(is, code); self.tell(code); true
    }
    /// Once a second.
    pub fn tick(&mut self, now: u64) {
        self.wrong.retain(|_, w| now.saturating_sub(w.0) < 60); let (mut out, mut changed) = (vec![], vec![]);
        for (code, g) in &mut self.groups { for m in &g.members { if m.gone.is_some_and(|t| now.saturating_sub(t) >= KEEP) { out.push(m.who) } }
            if g.members.iter().any(|m| m.who == g.leader && m.gone.is_some_and(|t| now.saturating_sub(t) >= LEAD)) && g.members.iter().any(|m| m.gone.is_none()) { Self::pass_on(g); changed.push(*code) } }
        for w in out { self.leave(w) } for c in changed { self.tell(c) }
    }
}
