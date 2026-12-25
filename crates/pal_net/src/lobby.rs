//! What a player and the lobby say to each other (docs/ONLINE.md, stage 4): party of up to four, invitation by a short code, ready, start.
//! Everything read here comes from strangers: lengths are limited, names cleaned, unknown values refused.
use crate::{bits::{Reader, Writer}, clean_name, r64, u64_};

/// Most people in a party.
pub const PARTY: usize = 4;
/// Most friends of one player: all of them fit into one packet.
pub const FRIENDS: usize = 48;
/// Letters and digits of a code: none that look or sound alike (no 0 O, 1 I L, 5 S, 8 B, U V).
const SIGNS: &[u8; 25] = b"234679ACDEFGHJKMNPQRTWXYZ";
const KINDS: u32 = 25;

/// An invitation, to be read out or typed: six signs, about 244 million possible ones.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Code(pub [u8; 6]);
impl Code {
    /// From a random number of the system.
    pub fn from_random(mut n: u64) -> Code { Code([0; 6].map(|_: u8| { let k = n % KINDS as u64; n /= KINDS as u64; SIGNS[k as usize] })) }
    /// As typed by a person: small letters, blanks and dashes do not matter.
    pub fn parse(s: &str) -> Option<Code> {
        let mut c = [0u8; 6]; let mut n = 0; for x in s.chars().take(32) { if x == ' ' || x == '-' { continue } let x = u8::try_from(x.to_ascii_uppercase()).ok()?; if n == 6 || !SIGNS.contains(&x) { return None } c[n] = x; n += 1 } (n == 6).then_some(Code(c))
    }
    pub(crate) fn write(&self, w: &mut Writer) { for x in self.0 { w.bits(SIGNS.iter().position(|s| *s == x).unwrap_or(0) as u32, 5) } }
    pub(crate) fn read(r: &mut Reader) -> Option<Code> { let mut c = [0u8; 6]; for x in &mut c { let k = r.bits(5)?; if k >= KINDS { return None } *x = SIGNS[k as usize] } Some(Code(c)) }
}
impl std::fmt::Display for Code { fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { for (k, x) in self.0.iter().enumerate() { if k == 3 { f.write_str("-")? } write!(f, "{}", *x as char)? } Ok(()) } }

/// `Marlow 7KD-WQ3`, as one player copies it and another one pastes it: the name (it may be missing) and the code at the end.
pub fn card(text: &str) -> Option<(String, Code)> {
    let text = text.trim();
    let mut signs = 0;
    let begin = text.char_indices().rev().take(12).find(|(_, c)| {
        signs += c.is_ascii_alphanumeric() as u32;
        signs == 6
    })?.0;
    let (name, code) = text.split_at(begin);
    let apart = name.is_empty() || name.ends_with([' ', ':', ',', '\n']);
    let name = name.trim_end_matches([' ', ':', ',', '\n']);
    Some((name.into(), Code::parse(code).filter(|_| apart)?))
}

/// How many play together. Its order is sent.
pub use pal_core::TeamSize;

/// From a player.
#[derive(Clone, PartialEq, Debug)]
pub enum Ask { /// a party of one's own
    Open { name: String, outfit: u8 }, Join { code: Code, name: String, outfit: u8 }, Leave, Ready(bool), /// leader only, like the next ones
    Mode(TeamSize), Kick(u8), Start, Outfit(u8), /// the friendships this player holds, see [`crate::call`]
    Friends(Vec<u64>), /// to the one in this place of the party
    Befriend(u8), /// a friend into the own party
    Invite(u64), /// into the party of a friend
    Follow(u64), /// to the last invitation
    Answer(bool), /// leader only: a match with building, or without
    Build(bool), /// asks somebody who is not in the own party to be friends: his name, and the code of his party
    Meet { code: Code, name: String }, /// to the one who asked that
    Accept(bool), /// A single unambiguous online player, without a party code.
    AddName(String) }
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum No { NoSuchCode, Full, TooManyTries, NotLeader, NotReady, NoParty, BadName, Playing, Busy, NotHere, Nobody }
impl No {
    pub const ALL: [No; 11] = [No::NoSuchCode, No::Full, No::TooManyTries, No::NotLeader, No::NotReady, No::NoParty, No::BadName, No::Playing, No::Busy, No::NotHere, No::Nobody];
    pub fn text(self) -> &'static str { match self { No::NoSuchCode => "No party has this code.", No::Full => "This party is full.", No::TooManyTries => "Too many attempts. Wait a minute.", No::NotLeader => "Only the leader can do that.", No::NotReady => "Not everybody is ready.",
        No::NoParty => "You are not in a party.", No::BadName => "Please choose a name of 2 to 16 letters.", No::Playing => "The party is in a match.", No::Busy => "The server is full. Try again later.", No::NotHere => "They are not here any more.", No::Nobody => "No unique online match. Check the name or use a party code." } }
}
#[derive(Clone, PartialEq, Debug)]
pub struct Friend { pub name: String, pub outfit: u8, pub ready: bool, /// false: connection lost, the place is kept for a while
    pub here: bool, /// 0 = not known
    pub level: u16 }
/// The whole party as it is now; sent after every change, so nothing can get out of step.
#[derive(Clone, PartialEq, Debug)]
pub struct Party { pub code: Code, pub mode: TeamSize, pub build: bool, pub playing: bool, pub leader: u8, pub you: u8, pub friends: Vec<Friend> }
/// To a player.
#[derive(Clone, PartialEq, Debug)]
pub enum Tell { Party(Party), /// no longer in a party: left, sent away, or too long without a connection
    Alone, No(No), /// knock at the match with this key
    Go { key: u64 } }

pub(crate) fn name(w: &mut Writer, s: &str) { let b: Vec<u8> = s.bytes().take(64).collect(); w.bits(b.len() as u32, 7); for x in b { w.bits(x as u32, 8) } }
pub(crate) fn read_name(r: &mut Reader) -> Option<String> { let n = r.bits(7)?; if n > 64 { return None } let b: Option<Vec<u8>> = (0..n).map(|_| r.bits(8).map(|x| x as u8)).collect(); let s = String::from_utf8(b?).ok()?; (clean_name(&s)? == s).then_some(s) }
/// A level is what a player says it is: it decides nothing.
pub(crate) const LEVEL: u32 = 10;
pub(crate) fn level(w: &mut Writer, n: u16) { w.bits(n.min(999) as u32, LEVEL) }
pub(crate) fn mode(r: &mut Reader) -> Option<TeamSize> { TeamSize::ALL.get(r.bits(2)? as usize).copied() }
impl Ask {
    pub fn write(&self, w: &mut Writer) { match self {
        Ask::Open { name: n, outfit } => { w.bits(0, 4); w.bits(*outfit as u32, 8); name(w, n) } Ask::Join { code, name: n, outfit } => { w.bits(1, 4); code.write(w); w.bits(*outfit as u32, 8); name(w, n) }
        Ask::Leave => w.bits(2, 4), Ask::Ready(b) => { w.bits(3, 4); w.bit(*b) } Ask::Mode(m) => { w.bits(4, 4); w.bits(*m as u32, 2) } Ask::Kick(k) => { w.bits(5, 4); w.bits(*k as u32, 2) } Ask::Start => w.bits(6, 4), Ask::Outfit(o) => { w.bits(7, 4); w.bits(*o as u32, 8) }
        // Reserve a count above the friends limit for the name lookup extension.
        Ask::AddName(n) => { w.bits(8, 4); w.bits(63, 6); name(w, n) }
        Ask::Friends(v) => { w.bits(8, 4); w.bits(v.len().min(FRIENDS) as u32, 6); for t in v.iter().take(FRIENDS) { u64_(w, *t) } } Ask::Befriend(k) => { w.bits(9, 4); w.bits(*k as u32, 2) } Ask::Invite(t) => { w.bits(10, 4); u64_(w, *t) } Ask::Follow(t) => { w.bits(11, 4); u64_(w, *t) } Ask::Answer(b) => { w.bits(12, 4); w.bit(*b) }
        Ask::Build(b) => { w.bits(13, 4); w.bit(*b) } Ask::Meet { code, name: n } => { w.bits(14, 4); code.write(w); name(w, n) } Ask::Accept(b) => { w.bits(15, 4); w.bit(*b) } } }
    pub fn read(r: &mut Reader) -> Option<Ask> { Some(match r.bits(4)? { 0 => { let outfit = r.bits(8)? as u8; Ask::Open { name: read_name(r)?, outfit } } 1 => { let code = Code::read(r)?; let outfit = r.bits(8)? as u8; Ask::Join { code, name: read_name(r)?, outfit } }
        2 => Ask::Leave, 3 => Ask::Ready(r.bit()?), 4 => Ask::Mode(mode(r)?), 5 => Ask::Kick(r.bits(2)? as u8), 6 => Ask::Start, 7 => Ask::Outfit(r.bits(8)? as u8),
        8 => { let n = r.bits(6)? as usize; if n == 63 { return Some(Ask::AddName(read_name(r)?)) } if n > FRIENDS { return None } let v: Option<Vec<u64>> = (0..n).map(|_| r64(r)).collect(); Ask::Friends(v?) } 9 => Ask::Befriend(r.bits(2)? as u8), 10 => Ask::Invite(r64(r)?), 11 => Ask::Follow(r64(r)?), 12 => Ask::Answer(r.bit()?), 13 => Ask::Build(r.bit()?), 14 => Ask::Meet { code: Code::read(r)?, name: read_name(r)? }, _ => Ask::Accept(r.bit()?) }) }
}
impl Tell {
    pub fn write(&self, w: &mut Writer) { match self {
        Tell::Party(p) => { w.bits(0, 2); p.code.write(w); w.bits(p.mode as u32, 2); w.bit(p.build); w.bit(p.playing); w.bits(p.leader as u32, 2); w.bits(p.you as u32, 2); w.bits(p.friends.len().min(PARTY) as u32, 3); for f in p.friends.iter().take(PARTY) { w.bits(f.outfit as u32, 8); w.bit(f.ready); w.bit(f.here); level(w, f.level); name(w, &f.name) } }
        Tell::Alone => w.bits(1, 2), Tell::No(n) => { w.bits(2, 2); w.bits(*n as u32, 4) } Tell::Go { key } => { w.bits(3, 2); w.bits(*key as u32, 32); w.bits((*key >> 32) as u32, 32) } } }
    pub fn read(r: &mut Reader) -> Option<Tell> { Some(match r.bits(2)? {
        0 => { let code = Code::read(r)?; let mode = mode(r)?; let build = r.bit()?; let playing = r.bit()?; let (leader, you) = (r.bits(2)? as u8, r.bits(2)? as u8); let n = r.bits(3)? as usize; if n == 0 || n > PARTY || leader as usize >= n || you as usize >= n { return None }
            let friends: Option<Vec<Friend>> = (0..n).map(|_| { let outfit = r.bits(8)? as u8; let ready = r.bit()?; let here = r.bit()?; let level = r.bits(LEVEL)? as u16; Some(Friend { outfit, ready, here, level, name: read_name(r)? }) }).collect(); Tell::Party(Party { code, mode, build, playing, leader, you, friends: friends? }) }
        1 => Tell::Alone, 2 => Tell::No(*No::ALL.get(r.bits(4)? as usize)?), _ => Tell::Go { key: r.bits(32)? as u64 | (r.bits(32)? as u64) << 32 } }) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_is_a_name_and_a_code() {
        let read = |text: &str| card(text).map(|(name, code)| (name, code.to_string()));
        let ada = Some(("Ada of Rig".to_string(), "7KD-WQ3".to_string()));
        for text in ["Ada of Rig 7KD-WQ3", " Ada of Rig: 7kdwq3\n", "Ada of Rig\n7KD WQ3"] {
            assert_eq!(read(text), ada, "{text}");
        }
        assert_eq!(read("7KD-WQ3"), Some((String::new(), "7KD-WQ3".into())));
        for text in ["", "Ada", "Ada 7KD-WQ", "Ada7KD-WQ3", "Ada 0OO-WQ3", "\u{10400}\u{301}"] {
            assert_eq!(read(text), None, "{text}");
        }
    }
}
