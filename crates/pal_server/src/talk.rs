//! The server's end of the chat in the menu (`pal_net::chat`): takes lines from players, puts them in order and repeats them until everybody in the party has them.
//! Holds the last lines of each party in memory while the party exists, and nothing else.
use crate::lobby::Who;
use pal_net::{chat::*, lobby::Code};
use std::collections::{BTreeMap, VecDeque};

/// Ticks until lines that nobody has confirmed are sent again.
const AGAIN: u64 = 15;

/// What one person has heard and said.
struct Ear {
    party: Option<Code>,
    turn: u32,
    /// the first line written after he came; he does not see what was said before
    first: u32,
    seen: u32,
    /// his game knows that he is in this party
    arrived: bool,
    done: u32,
    purse: Purse,
    /// when something was last sent to him; none: there is news
    sent: Option<u64>,
}

#[derive(Default)]
pub struct Talks {
    last: u32,
    parties: BTreeMap<Code, VecDeque<Line>>,
    ears: BTreeMap<Who, Ear>,
}

impl Talks {
    /// Who is there, and in which party. Called often; whoever is missing is forgotten, and so is a party without people.
    pub fn people(&mut self, all: &[(Who, Option<Code>)]) {
        self.ears.retain(|who, _| all.iter().any(|a| a.0 == *who));
        for (who, party) in all {
            let ear = self.ears.entry(*who).or_insert(Ear { party: None, turn: 0, first: 0, seen: 0, arrived: false, done: 0, purse: Purse::server(), sent: None });
            if ear.party != *party {
                *ear = Ear { party: *party, turn: ear.turn.wrapping_add(party.is_some() as u32), first: self.last + 1, seen: 0, arrived: false, sent: None, ..*ear };
            }
        }
        self.parties.retain(|code, _| all.iter().any(|a| a.1 == Some(*code)));
    }

    /// Something from this person, whose name is `name` now.
    pub fn hear(&mut self, who: Who, name: &str, talk: Talk, clock: u64) {
        let Some(ear) = self.ears.get_mut(&who) else { return };
        if talk.turn == ear.turn {
            ear.arrived = true;
            if talk.seen > ear.seen {
                ear.seen = talk.seen.min(self.last);
                // the next ones go out at once; a word that brings nothing new gets no answer, or the two would never stop
                ear.sent = ear.sent.filter(|_| ear.seen == self.last);
            }
        }
        let Some((number, text)) = talk.say else { return };
        ear.sent = None;
        if number.wrapping_sub(ear.done) as i32 <= 0 {
            return; // a repetition: he has not heard yet that it is done
        }
        ear.done = number;
        let Some(party) = ear.party.filter(|_| talk.turn == ear.turn) else { return };
        if !ear.purse.pay(clock) {
            return;
        }
        self.last += 1;
        let log = self.parties.entry(party).or_default();
        log.push_back(Line { id: self.last, who, name: name.into(), text });
        if log.len() > KEPT {
            log.pop_front();
        }
        self.ears.values_mut().filter(|e| e.party == Some(party)).for_each(|e| e.sent = None);
    }

    /// What this person has to be sent now, if anything.
    pub fn tell(&mut self, who: Who, clock: u64) -> Option<Vec<u8>> {
        let ear = self.ears.get_mut(&who)?;
        let code = ear.party?;
        let lines: Vec<Line> = self.parties.get(&code).into_iter().flatten().filter(|l| l.id > ear.seen && l.id >= ear.first).cloned().collect();
        let (news, late) = (ear.sent.is_none(), ear.sent.is_some_and(|t| clock.saturating_sub(t) >= AGAIN));
        if !news && (!late || ear.arrived && lines.is_empty()) {
            return None;
        }
        ear.sent = Some(clock);
        Some(Lines { code, turn: ear.turn, you: who, done: ear.done, lines }.write())
    }
}
