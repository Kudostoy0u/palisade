//! Party and friends without a server: a stand-in that answers like the real one, only faster, so that pages can be built, tested and photographed.
//! It takes the same [`SocialAct`]s and gives the same [`SocialView`] as `pal_app/src/connect/social.rs`. In the game: `--friends-demo SCENE`.
//! No randomness and no clock: the same acts and ticks give the same pictures. Owner: Online.
use crate::social::*;

/// What [`Rehearsal::at`] knows, in the order in which somebody gets there.
pub const SCENES: [&str; 12] = ["alone", "uninvited", "waking", "new", "duo", "full", "guest", "lost", "asked", "wants", "chat", "down"];

/// Seconds until the pretended people answer.
const SOON: f32 = 1.5;
const WAKE: f32 = 6.0;
const NOTE: f32 = 7.0;
const CODE: &str = "7KD-WQ3";
/// Nobody has this code, whoever types it.
const WRONG: &str = "222222";
/// People who can be invited, with outfit and level.
const PEOPLE: [(&str, u8, u16); 5] = [("Marlow", 1, 24), ("Juniper Vance", 2, 7), ("Bracken", 3, 61), ("Odessa", 1, 3), ("Wilhelmina Oxley", 2, 112)];

#[derive(Clone, Debug, PartialEq)]
enum Cue {
    Awake,
    Joins(String),
    Ready(String),
    Friends(String),
    Answers(&'static str),
}

pub struct Rehearsal {
    view: SocialView,
    cues: Vec<(f32, Cue)>,
    note: f32,
    copied: f32,
    lines: u32,
}

impl Rehearsal {
    /// Alone, with an invitation to the server and five friends.
    pub fn new(name: &str) -> Rehearsal {
        let state = [FriendState::Here, FriendState::Party(2), FriendState::Match, FriendState::Away, FriendState::Away];
        let friends = PEOPLE.iter().zip(state).enumerate().map(|(i, (p, state))| FriendView { id: i as u16, name: p.0.into(), state, sent: false });
        let view = SocialView { on: true, name: name.into(), friends: friends.collect(), ..Default::default() };
        Rehearsal { view, cues: vec![], note: 0.0, copied: 0.0, lines: 0 }
    }

    /// A state from [`SCENES`]; an unknown name gives "alone".
    pub fn at(name: &str, scene: &str) -> Rehearsal {
        let mut r = Rehearsal::new(name);
        let people = match scene {
            "new" => 0,
            "duo" | "asked" | "wants" | "chat" => 1,
            "full" | "lost" | "guest" => 3,
            _ => {
                match scene {
                    "uninvited" => r.view.line = SocialLine::Uninvited,
                    "waking" => r.wake(),
                    "down" => r.view.line = SocialLine::Down,
                    _ => {}
                }
                return r;
            }
        };
        r.view.line = SocialLine::Ready;
        r.open_party();
        for person in &PEOPLE[..people] {
            r.joins(person.0);
        }
        match scene {
            "asked" => r.view.asked = Some("Bracken".into()),
            "wants" => r.view.wants = Some("Odessa".into()),
            "chat" => {
                for (from, text) in [(1, "Rig or city?"), (0, "Rig. I bring the grappler."), (1, "Two minutes, getting tea")] {
                    r.write(from, text);
                }
            }
            _ => {}
        }
        if let Some(party) = &mut r.view.party {
            match scene {
                "full" => party.mates.iter_mut().skip(1).for_each(|m| m.ready = true),
                "lost" => party.mates[2].here = false,
                "guest" => (party.you, party.mates[0].ready) = (1, true),
                _ => {}
            }
            if scene == "guest" {
                party.mates.swap(0, 1);
            }
        }
        r
    }

    pub fn view(&self) -> &SocialView { &self.view }

    /// Everything here answers at once except the people: they need [`SOON`].
    pub fn act(&mut self, act: SocialAct) {
        let line_needed = matches!(act, SocialAct::Start | SocialAct::Again | SocialAct::Invite(_) | SocialAct::Join(_));
        if line_needed && self.view.line != SocialLine::Ready {
            if self.view.line == SocialLine::Uninvited {
                return self.say("Playing together needs an invitation.", true);
            }
            self.wake();
        }
        match act {
            SocialAct::Open(open) => (self.view.open, self.view.typing) = (open, None),
            SocialAct::Start => self.open_party(),
            SocialAct::Again => {}
            SocialAct::Invitation => {
                self.view.line = SocialLine::Idle;
                self.say("The invitation is kept on this Mac.", false);
            }
            SocialAct::Type(field) => {
                let text = if field == SocialField::Name { self.view.name.clone() } else { String::new() };
                self.view.typing = Some((field, text));
            }
            SocialAct::Cancel => self.view.typing = None,
            SocialAct::Enter => self.enter(),
            SocialAct::Copy => self.copied = 2.0,
            SocialAct::Leave => (self.view.party, self.cues) = (None, vec![]),
            SocialAct::Invite(id) => {
                self.open_party();
                if let Some(friend) = self.view.friends.iter_mut().find(|f| f.id == id) {
                    friend.sent = true;
                    self.cues.push((SOON, Cue::Joins(friend.name.clone())));
                }
            }
            SocialAct::Join(id) => {
                if let Some(leader) = self.view.friends.iter().find(|f| f.id == id).map(|f| f.name.clone()) {
                    self.follow(&leader);
                }
            }
            SocialAct::Forget(id) => self.view.friends.retain(|f| f.id != id),
            SocialAct::Answer(yes) => {
                if let Some(leader) = self.view.asked.take().filter(|_| yes) {
                    self.follow(&leader);
                }
            }
            SocialAct::AnswerFriend(yes) => {
                if let Some(name) = self.view.wants.take().filter(|_| yes) {
                    self.befriended(&name);
                }
            }
            SocialAct::Mode(_) | SocialAct::Ready(_) | SocialAct::Build(_) | SocialAct::Kick(_) | SocialAct::Befriend(_) => self.in_party(act),
            SocialAct::Phrase(n) => {
                if let Some(text) = CHAT_PHRASES.get(n as usize) {
                    self.write(0, text);
                }
            }
            // the lines of one writer; the real game hides them, here they go for good
            SocialAct::Mute(from) => {
                if let Some(party) = &mut self.view.party {
                    party.chat.retain(|l| l.from != from);
                }
            }
        }
    }

    /// Letters from the keyboard; `\u{8}` deletes one.
    pub fn typed(&mut self, text: &str) {
        let Some((field, line)) = &mut self.view.typing else { return };
        let most = match field {
            SocialField::Code => CODE_LEN,
            SocialField::Name => 16,
            SocialField::Friend => CARD_LETTERS,
            SocialField::Chat => CHAT_LETTERS,
        };
        for c in text.chars() {
            if c == '\u{8}' {
                line.pop();
            } else if !c.is_control() && line.chars().count() < most {
                line.push(c);
            }
        }
    }

    pub fn tick(&mut self, dt: f32) {
        if let SocialLine::Waking(t, _) = &mut self.view.line {
            *t += dt;
        }
        self.note -= dt;
        if self.note <= 0.0 {
            self.view.note = None;
        }
        self.copied -= dt;
        if let Some(party) = &mut self.view.party {
            party.copied = self.copied > 0.0;
        }
        let waking = matches!(self.view.line, SocialLine::Waking(..));
        // nobody answers while the server is still starting
        let due: Vec<Cue> = self.cues.extract_if(.., |(left, cue)| {
            if !waking || *cue == Cue::Awake {
                *left -= dt;
            }
            *left <= 0.0
        }).map(|(_, cue)| cue).collect();
        for cue in due {
            self.happens(cue);
        }
    }

    fn happens(&mut self, cue: Cue) {
        match cue {
            Cue::Awake => self.view.line = SocialLine::Ready,
            Cue::Joins(name) => self.joins(&name),
            Cue::Ready(name) => {
                let mate = self.view.party.as_mut().and_then(|p| p.mates.iter_mut().find(|m| m.name == name));
                if let Some(mate) = mate {
                    mate.ready = true;
                }
            }
            Cue::Friends(name) => self.befriended(&name),
            Cue::Answers(text) => self.write(1, text),
        }
    }

    fn say(&mut self, text: &str, bad: bool) { (self.view.note, self.note) = (Some((text.into(), bad)), NOTE) }

    fn wake(&mut self) {
        if !matches!(self.view.line, SocialLine::Waking(..)) {
            self.view.line = SocialLine::Waking(0.0, WAKE);
            self.cues.push((WAKE, Cue::Awake));
        }
    }

    fn me(&self) -> MateView { MateView { name: self.view.name.clone(), here: true, level: 12, ..Default::default() } }

    fn open_party(&mut self) {
        if self.view.party.is_none() {
            let mates = vec![self.me()];
            self.view.party = Some(PartyView { code: CODE.into(), build: true, mates, ..Default::default() });
        }
    }

    /// Into the party of somebody else.
    fn follow(&mut self, leader: &str) {
        self.view.party = None;
        self.open_party();
        self.joins(leader);
        if let Some(party) = &mut self.view.party {
            party.mates.swap(0, 1);
            (party.you, party.code) = (1, "HQT-4X9".into());
        }
        self.view.typing = None;
    }

    fn joins(&mut self, name: &str) {
        let known = PEOPLE.iter().find(|p| p.0 == name);
        let friend = self.view.friends.iter().any(|f| f.name == name);
        let Some(party) = self.view.party.as_mut().filter(|p| p.mates.len() < PARTY_MAX) else { return };
        let (outfit, level) = known.map_or((0, 1), |p| (p.1, p.2));
        party.mates.push(MateView { name: name.into(), ready: false, here: true, friend, outfit, level });
        party.mode = party.mode.max(party.mates.len() as u8 - 1);
        self.view.friends.retain(|f| f.name != name);
        self.cues.push((SOON, Cue::Ready(name.into())));
    }

    fn befriended(&mut self, name: &str) {
        self.say(&format!("You and {name} are friends now."), false);
        let mate = self.view.party.as_mut().and_then(|p| p.mates.iter_mut().find(|m| m.name == name));
        if let Some(mate) = mate {
            mate.friend = true;
        } else if !self.view.friends.iter().any(|f| f.name == name) {
            let id = self.view.friends.iter().map(|f| f.id + 1).max().unwrap_or(0);
            self.view.friends.insert(0, FriendView { id, name: name.into(), state: FriendState::Here, sent: false });
        }
    }

    fn enter(&mut self) {
        let Some((field, text)) = self.view.typing.clone() else { return };
        let text = text.trim();
        let sign = |c: &char| c.is_ascii_alphanumeric();
        match field {
            SocialField::Name if text.chars().count() < 2 => self.say("Please choose a name of 2 to 16 letters.", true),
            SocialField::Name => (self.view.name, self.view.typing) = (text.into(), None),
            SocialField::Code if text.chars().filter(sign).count() != CODE_LEN => self.say("That is not a code. It has six letters and digits.", true),
            SocialField::Code if text == WRONG => self.say("No party has this code.", true),
            SocialField::Code => self.follow(PEOPLE[0].0),
            SocialField::Friend => {
                let name = text.rsplit_once(' ').map_or("", |t| t.0).trim();
                if name.is_empty() || text.ends_with(WRONG) {
                    return self.say("Nobody with this name and code is here.", true);
                }
                self.say(&format!("{name} has to say yes."), false);
                self.cues.push((SOON, Cue::Friends(name.into())));
                self.view.typing = None;
            }
            SocialField::Chat if text.is_empty() => self.view.typing = None,
            SocialField::Chat => {
                self.write(0, text);
                self.view.typing = Some((SocialField::Chat, String::new()));
                self.cues.push((SOON, Cue::Answers("On my way")));
            }
        }
    }

    /// A line in the chat, by the player (0) or by the first of the others (1).
    fn write(&mut self, from: u32, text: &str) {
        let Some(party) = &mut self.view.party else { return };
        let other = party.mates.iter().enumerate().find(|(i, _)| *i != party.you as usize).map(|(_, m)| m.name.clone());
        let name = if from == 0 { self.view.name.clone() } else { other.unwrap_or_default() };
        self.lines += 1;
        party.chat.push(ChatLine { id: self.lines, from, name, text: text.into(), own: from == 0, sent: true });
    }

    fn in_party(&mut self, act: SocialAct) {
        let Some(party) = &mut self.view.party else { return };
        let leads = party.leader == party.you;
        match act {
            SocialAct::Mode(mode) if leads && mode as usize + 1 >= party.mates.len() => party.mode = mode.min(3),
            SocialAct::Build(build) if leads => party.build = build,
            SocialAct::Mode(_) | SocialAct::Build(_) | SocialAct::Kick(_) if !leads => self.say("Only the leader can do that.", true),
            SocialAct::Ready(ready) => {
                if let Some(me) = party.mates.get_mut(party.you as usize) {
                    me.ready = ready;
                }
            }
            SocialAct::Kick(place) if place != party.you && (place as usize) < party.mates.len() => {
                party.mates.remove(place as usize);
            }
            SocialAct::Befriend(place) => {
                if let Some(mate) = party.mates.get(place as usize).filter(|m| !m.friend) {
                    self.cues.push((SOON, Cue::Friends(mate.name.clone())));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait(r: &mut Rehearsal, seconds: f32) { (0..(seconds * 10.0) as u32).for_each(|_| r.tick(0.1)) }

    #[test]
    fn a_whole_evening() {
        let mut r = Rehearsal::new("Ada");
        r.act(SocialAct::Invite(0));
        assert!(matches!(r.view().line, SocialLine::Waking(..)) && r.view().friends[0].sent);
        wait(&mut r, WAKE + 2.0 * SOON + 0.5);
        let party = r.view().party.clone().unwrap();
        assert_eq!((party.mates.len(), party.mates[1].name.as_str(), party.mates[1].ready, party.mode), (2, "Marlow", true, 1));
        r.act(SocialAct::Type(SocialField::Friend));
        r.typed("Tamsin 4QX-79T");
        r.act(SocialAct::Enter);
        wait(&mut r, SOON + 0.2);
        assert_eq!(r.view().friends[0].name, "Tamsin");
        r.act(SocialAct::Kick(1));
        assert_eq!(r.view().party.as_ref().unwrap().mates.len(), 1);
        r.act(SocialAct::Leave);
        assert!(r.view().party.is_none());
    }

    #[test]
    fn no_act_in_no_scene_breaks_anything() {
        use SocialAct::*;
        let acts = [Open(true), Start, Type(SocialField::Code), Enter, Type(SocialField::Friend), Enter, Type(SocialField::Name), Enter, Type(SocialField::Chat), Enter, Cancel, Copy, Mode(9), Ready(true), Kick(9), Kick(1),
            Befriend(9), Befriend(1), Invite(1), Invite(99), Join(1), Join(99), Forget(1), Answer(true), Again, Build(false), Invitation, Mute(1), Phrase(3), Phrase(99), AnswerFriend(true), Leave];
        for scene in SCENES {
            for act in acts {
                let mut r = Rehearsal::at("Ada", scene);
                r.act(act);
                r.typed("2\u{8}222222 x");
                r.act(Enter);
                wait(&mut r, 9.0);
                assert!(r.view().party.as_ref().is_none_or(|p| (p.you as usize) < p.mates.len() && p.mates.len() <= PARTY_MAX), "{scene} {act:?}");
            }
        }
    }
}
