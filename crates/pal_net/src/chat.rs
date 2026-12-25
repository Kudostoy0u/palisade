//! What friends write to each other in the menu: short lines, only inside a party, only in memory. Nothing is stored, and a line written to one party never gets into another.
//!
//! The player's end is [`Chat`], part of [`crate::call::Caller`]; the server's is `pal_server/src/talk.rs`. Each side repeats what the other has not confirmed yet:
//! the player his oldest line until the server has dealt with it ([`Lines::done`]), the server all lines after the last one the player has ([`Talk::seen`]).
//! The server numbers the lines, so everybody sees the same order and nothing twice.
use crate::{bits::{Reader, Writer}, lobby::{name, read_name, Code}, r64, u64_, Link, Tag, MAX_PACKET};
use std::collections::VecDeque;

/// Longest line: letters, and bytes, since one letter can take four.
pub const LETTERS: usize = 120;
pub const BYTES: usize = 480;
/// Lines the server keeps of a party, and lines a player can scroll back. The first is
/// as many as four people can write at once ([`Purse::server`]), so that nobody misses one because the line was bad.
pub const KEPT: usize = 28;
pub const SHOWN: usize = 50;
/// Lines of one's own that wait for the server at once.
const WAITING: usize = 5;
/// Ticks until something unconfirmed is sent again.
const AGAIN: u32 = 15;

/// One line of text as others may see it: no control signs, nothing that turns the direction of the text or takes no room, no towers of accents, single spaces.
/// None: nothing is left.
pub fn clean_line(text: &str) -> Option<String> {
    let mut line = String::new();
    let mut accents = 0;
    for c in text.chars().take(4 * LETTERS) {
        let c = if c.is_whitespace() { ' ' } else { c };
        if c == ' ' && (line.is_empty() || line.ends_with(' ')) || c.is_control() || hidden(c) {
            continue;
        }
        accents = if ('\u{300}'..='\u{36F}').contains(&c) { accents + 1 } else { 0 };
        if accents <= 2 {
            line.push(c);
        }
    }
    let mut line: String = line.chars().take(LETTERS).collect();
    while line.len() > BYTES || line.ends_with(' ') {
        line.pop();
    }
    (!line.is_empty()).then_some(line)
}

/// Marks that change the direction of the text around them, that take no room, or that mean nothing in one line.
fn hidden(c: char) -> bool {
    matches!(c, '\u{AD}' | '\u{61C}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}' | '\u{2060}'..='\u{206F}' | '\u{FE00}'..='\u{FE0F}' | '\u{FEFF}' | '\u{FFF0}'..='\u{FFFF}' | '\u{E0000}'..='\u{E0FFF}')
}

/// How fast somebody may write: some lines at once, then one every so many ticks.
#[derive(Clone, Copy, Debug)]
pub struct Purse {
    price: u64,
    most: u64,
    has: u64,
    at: u64,
}

impl Purse {
    pub fn player() -> Purse { Purse::new(5, 120) }
    /// A little more generous than the player's own, so that a line which its writer's game has let through is never refused.
    pub fn server() -> Purse { Purse::new(7, 100) }
    fn new(lines: u64, price: u64) -> Purse { Purse { price, most: lines * price, has: lines * price, at: 0 } }

    /// Pays for one line at this tick. False: too fast.
    pub fn pay(&mut self, tick: u64) -> bool {
        self.has = (self.has + tick.saturating_sub(self.at)).min(self.most);
        self.at = tick;
        let enough = self.has >= self.price;
        if enough {
            self.has -= self.price;
        }
        enough
    }
}

/// A line as the server has accepted it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    /// goes up through all parties of a server
    pub id: u32,
    /// the writer, for as long as he is connected; means nothing outside this server
    pub who: u32,
    pub name: String,
    pub text: String,
}

/// From the player: a line of his own and what he has read. Sent only while one of the two is news.
#[derive(Clone, Debug, PartialEq)]
pub struct Talk {
    pub session: u64,
    /// as in [`Lines::turn`]; a line for an earlier party is thrown away
    pub turn: u32,
    /// the last line that has arrived
    pub seen: u32,
    /// the oldest line that has not been dealt with, with its number
    pub say: Option<(u32, String)>,
}

/// To the player: what has been written since the last line he has, as much as fits.
#[derive(Clone, Debug, PartialEq)]
pub struct Lines {
    pub code: Code,
    /// goes up whenever this player comes into a party, also into the same one again
    pub turn: u32,
    /// the player's own number in [`Line::who`]
    pub you: u32,
    /// the last line of his own that was dealt with
    pub done: u32,
    pub lines: Vec<Line>,
}

fn text(w: &mut Writer, line: &str) {
    let bytes = line.as_bytes();
    let n = bytes.len().min(BYTES);
    w.bits(n as u32, 9);
    bytes[..n].iter().for_each(|b| w.bits(*b as u32, 8));
}

fn read_text(r: &mut Reader) -> Option<String> {
    let n = r.bits(9)? as usize;
    if n > BYTES {
        return None;
    }
    let bytes: Option<Vec<u8>> = (0..n).map(|_| r.bits(8).map(|b| b as u8)).collect();
    let line = String::from_utf8(bytes?).ok()?;
    (clean_line(&line)? == line).then_some(line)
}

impl Talk {
    pub fn write(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.bits(Tag::Talk as u32, 8);
        u64_(&mut w, self.session);
        w.bits(self.turn, 32);
        w.bits(self.seen, 32);
        w.bit(self.say.is_some());
        if let Some((number, line)) = &self.say {
            w.bits(*number, 32);
            text(&mut w, line);
        }
        w.finish()
    }

    pub fn read(packet: &[u8]) -> Option<Talk> {
        let mut r = Reader::new(packet);
        if packet.len() > MAX_PACKET || r.bits(8)? != Tag::Talk as u32 {
            return None;
        }
        let (session, turn, seen) = (r64(&mut r)?, r.bits(32)?, r.bits(32)?);
        let say = if r.bit()? { Some((r.bits(32)?, read_text(&mut r)?)) } else { None };
        Some(Talk { session, turn, seen, say })
    }
}

impl Lines {
    /// A packet with as many of the lines as fit, the oldest first. The others follow when these are confirmed.
    pub fn write(&self) -> Vec<u8> {
        let mut w = Writer::new();
        w.bits(Tag::Lines as u32, 8);
        self.code.write(&mut w);
        w.bits(self.turn, 32);
        w.bits(self.you, 32);
        w.bits(self.done, 32);
        for line in &self.lines {
            let mut one = Writer::new();
            one.bit(true);
            one.bits(line.id, 32);
            one.bits(line.who, 32);
            name(&mut one, &line.name);
            text(&mut one, &line.text);
            let one = one.done();
            if w.len() + one.len + 1 > MAX_PACKET * 8 {
                break;
            }
            w.append(&one);
        }
        w.bit(false);
        w.finish()
    }

    pub fn read(packet: &[u8]) -> Option<Lines> {
        let mut r = Reader::new(packet);
        if packet.len() > MAX_PACKET || r.bits(8)? != Tag::Lines as u32 {
            return None;
        }
        let (code, turn, you, done) = (Code::read(&mut r)?, r.bits(32)?, r.bits(32)?, r.bits(32)?);
        let mut lines = vec![];
        while r.bit()? {
            if lines.len() == KEPT {
                return None;
            }
            lines.push(Line { id: r.bits(32)?, who: r.bits(32)?, name: read_name(&mut r)?, text: read_text(&mut r)? });
        }
        Some(Lines { code, turn, you, done, lines })
    }
}

/// The player's end.
pub struct Chat {
    code: Option<Code>,
    turn: u32,
    you: u32,
    lines: VecDeque<Line>,
    /// the last line that has arrived in this turn
    seen: u32,
    /// lines of the player's own that the server has not dealt with, with their numbers
    own: VecDeque<(u32, String)>,
    number: u32,
    purse: Purse,
    clock: u64,
    wait: u32,
    /// the server has to hear how far we have read
    confirm: bool,
}

impl Default for Chat {
    fn default() -> Chat {
        Chat { code: None, turn: 0, you: 0, lines: VecDeque::new(), seen: 0, own: VecDeque::new(), number: 0, purse: Purse::player(), clock: 0, wait: 0, confirm: false }
    }
}

impl Chat {
    /// Writes a line to this party. False: too fast, nothing to write, or the server has not opened the chat of this party yet; the text should stay where it was typed.
    pub fn say(&mut self, party: Code, line: &str) -> bool {
        let Some(line) = clean_line(line) else { return false };
        if self.code != Some(party) || self.own.len() >= WAITING || !self.purse.pay(self.clock) {
            return false;
        }
        self.number = self.number.wrapping_add(1);
        self.own.push_back((self.number, line));
        true
    }

    /// Everything written in this party, the oldest first, if it is still the one that the lines belong to.
    pub fn lines(&self, party: Code) -> impl Iterator<Item = &Line> {
        self.lines.iter().filter(move |_| self.code == Some(party))
    }

    /// The server has opened the chat of this party: a line can be written.
    pub fn is_open(&self, party: Code) -> bool { self.code == Some(party) }

    /// Lines of the player's own that are still on their way.
    pub fn on_the_way(&self) -> impl Iterator<Item = &str> { self.own.iter().map(|o| o.1.as_str()) }

    pub fn is_own(&self, line: &Line) -> bool { line.who == self.you }

    /// Another server, or another party.
    fn begin(&mut self, turn: u32) {
        *self = Chat { turn, purse: self.purse, clock: self.clock, number: self.number, ..Chat::default() };
    }

    /// The server does not know us any more: what was written there is gone.
    pub(crate) fn new_server(&mut self) { self.begin(0) }

    pub(crate) fn hear(&mut self, news: Lines) {
        if news.turn < self.turn {
            return; // from the party before, late
        }
        if news.turn > self.turn {
            self.begin(news.turn);
        }
        (self.code, self.you, self.confirm) = (Some(news.code), news.you, true);
        while self.own.front().is_some_and(|o| news.done.wrapping_sub(o.0) as i32 >= 0) {
            self.own.pop_front();
        }
        for line in news.lines {
            if line.id > self.seen {
                self.seen = line.id;
                self.lines.push_back(line);
            }
        }
        while self.lines.len() > SHOWN {
            self.lines.pop_front();
        }
        self.wait = 0;
    }

    /// 60 times a second.
    pub(crate) fn tick(&mut self, session: u64, link: &mut impl Link) {
        self.clock += 1;
        self.wait = self.wait.saturating_sub(1);
        if self.wait > 0 || self.turn == 0 || !self.confirm && self.own.is_empty() {
            return;
        }
        link.send(&Talk { session, turn: self.turn, seen: self.seen, say: self.own.front().cloned() }.write());
        (self.wait, self.confirm) = (AGAIN, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_text_that_harms_nobody() {
        assert_eq!(clean_line("  Meet  at\tthe\nrig!  ").as_deref(), Some("Meet at the rig!"));
        assert_eq!(clean_line("a\u{202E}b\u{200B}c\u{7}d\u{2066}e\u{FEFF}").as_deref(), Some("abcde"));
        assert_eq!(clean_line(&format!("o{}k", "\u{301}".repeat(50))).as_deref(), Some("o\u{301}\u{301}k"));
        assert_eq!(clean_line("\u{200B} \u{202A}\n"), None);
        for text in ["x".repeat(5000), "\u{10400}".repeat(5000), "a b ".repeat(500)] {
            let line = clean_line(&text).unwrap();
            assert!(line.chars().count() <= LETTERS && line.len() <= BYTES);
            assert_eq!(clean_line(&line).as_deref(), Some(line.as_str()), "clean stays clean");
        }
    }

    #[test]
    fn five_at_once_then_one_every_two_seconds() {
        let mut purse = Purse::player();
        assert_eq!((0..9).filter(|_| purse.pay(0)).count(), 5);
        assert!(!purse.pay(119) && purse.pay(120) && !purse.pay(121));
        assert_eq!((0..9).filter(|_| purse.pay(100_000)).count(), 5);
    }

    #[test]
    fn packets_survive_and_never_grow_too_large() {
        let line = |id| Line { id, who: u32::MAX, name: "\u{10400}".repeat(16), text: "\u{10400}".repeat(LETTERS) };
        let all = Lines { code: Code::from_random(5), turn: 3, you: 9, done: 2, lines: (0..KEPT as u32).map(line).collect() };
        let packet = all.write();
        assert!(packet.len() <= MAX_PACKET, "{}", packet.len());
        let read = Lines::read(&packet).unwrap();
        assert!(!read.lines.is_empty() && read.lines[..] == all.lines[..read.lines.len()]);
        let talk = Talk { session: u64::MAX, turn: 3, seen: 7, say: Some((8, "\u{10400}".repeat(LETTERS))) };
        assert_eq!(Talk::read(&talk.write()), Some(talk));
    }
}
