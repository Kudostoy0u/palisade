//! Party and friends in the menu: keeps the line to the lobby (pal_net::call), the list of friends on this computer, and turns both into what pal_ui/party.rs draws.
//! The server can be local (`--lobby`) or online through the packaged HTTPS discovery service. In automation without
//! `--lobby` nothing here runs: then `HudState.social.on` stays false and the menu looks as it always did.
use crate::connect::{online::Join, party_home::{button, home, together}, wake::{wake, Invitation, News}};
use pal_core::{rehearsal::Rehearsal, *};
use pal_net::{call::*, clean_name, lobby::*, road::{Place, Road}, udp::Slow, Refusal};
use std::{collections::BTreeSet, net::SocketAddr, path::{Path, PathBuf}, sync::{atomic::AtomicU64, mpsc, Arc}};

/// What the main button of the menu does.
pub enum Go { Solo, To(Join), Wait }
/// Seconds: a server usually needs this long to start; then it is given up; no word is told; a line that had been good is given up; an invitation shows; a note shows; the line is closed when nobody uses it.
const WAKE: f32 = 60.0; const HOPELESS: f32 = 240.0; const QUIET: f32 = 3.0; const DEAD: f32 = 75.0; const SENT: f32 = 20.0; const NOTE: f32 = 7.0; const UNUSED: f32 = 300.0;
const NAME: &str = "Surveyor";

/// The switch for online play: `false`, and the game knows no server, no party and no friends, whatever the files say. When enabled, the player opens the connection from the party panel.
pub const ONLINE: bool = true;

#[derive(Default)]
enum Server { /// no online play in this run
    #[default] None, /// on this machine, or one whose keys are known already
    Here(Place), /// public service built into the app
    Public, /// private invitation fallback for local development builds
    Invited(Option<Invitation>) }

#[derive(Default)]
pub struct Social { server: Server, /// where the line leads, once that is known; the match is at the same place
    place: Option<Place>, /// what the address says that starts the server
    news: Option<(mpsc::Receiver<News>, mpsc::Sender<()>)>, /// played enough: hours until it goes on, 0 = not known
    closed: Option<u32>, delay: [f32; 3], file: Option<PathBuf>, open: bool, name: String, outfit: u8, friends: Vec<(u64, String)>, typing: Option<(SocialField, String)>, note: Option<(String, bool, f32)>, copied: f32, line: Option<(Caller, Slow<Road>)>, /// ticks that are due; seconds without a first word; seconds that nobody has used the line
    acc: f32, wait: f32, idle: f32, /// the server's version does not fit, or it was given up
    down: bool, /// a number for the interface stands for the friendship at this place
    ids: Vec<u64>, sent: Vec<(u64, f32)>, /// the match this player has been let into, kept to go back to the same place
    seat: Option<(u64, Join)>, paste: Option<mpsc::Receiver<String>>, /// the clipboard, when an invitation is to be taken from it
    found: Option<mpsc::Receiver<String>>, /// writers in the chat whose lines are not shown
    // The party acknowledgement and the first chat packet can arrive in either order.
    first_line: Option<(Code, String, f32)>,
    muted: BTreeSet<u32>, /// answers instead of a server: `--friends-demo`
    demo: Option<Rehearsal>, /// what the others see beside the name; 0 = not known
    pub level: u16, /// what this player has chosen to play; a party that he opens begins with it
    pub choice: MatchMode }
impl Social {
    /// Online play is switched off: whoever presses Invite reads that friends come soon. No server, no invitation and no file, so nothing goes out.
    fn soon() -> Social { Social { server: Server::Invited(None), name: NAME.into(), ..Default::default() } }
    /// `file`: where name and friends are kept; none: nothing is read or written (automation).
    pub fn new(server: Option<Place>, name: Option<&str>, delay: [f32; 3], file: Option<PathBuf>) -> Social {
        if !ONLINE && !cfg!(test) { return Social::soon() } // the tests judge online play also in a release that has it switched off
        let own = match server { Some(a) => Server::Here(a), None if file.is_some() && !cfg!(test) && super::wake::public_url().is_some() => Server::Public, None if file.is_some() => Server::Invited(None), None => Server::None };
        let mut s = Social { server: own, delay, file, name: NAME.into(), ..Default::default() }; if let Some(b) = s.file.as_ref().and_then(|f| std::fs::read(f).ok()) { let (n, f) = parse(&b); s.friends = f; if let Server::Invited(i) = &mut s.server { *i = invitation(&b) } if let Some(n) = n { s.name = n } } if let Some(n) = name.and_then(clean_name) { s.name = n }
        // Previously every new installation used Surveyor, making lookup ambiguous.
        if matches!(s.server, Server::Public) && s.name == NAME && name.is_none() {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
            s.name = format!("Surveyor{:06}", now.subsec_nanos() % 1_000_000);
            s.save();
        }
        s
    }
    /// People and server only pretended, see [`Rehearsal`].
    pub fn rehearsal(name: Option<&str>, scene: &str) -> Social { let name = name.and_then(clean_name).unwrap_or(NAME.into()); Social { demo: Some(Rehearsal::at(&name, scene)), name, ..Default::default() } }
    pub fn on(&self) -> bool { self.demo.is_some() || !matches!(self.server, Server::None) }
    fn invited(&self) -> Option<&Invitation> { match &self.server { Server::Invited(i) => i.as_ref(), _ => None } }
    pub fn is_open(&self) -> bool { self.open }
    /// A line is open: whoever has no window must keep real time then.
    pub fn live(&self) -> bool { self.line.is_some() }
    pub fn typing(&self) -> bool { self.demo.as_ref().map_or(self.typing.is_some(), |d| d.view().typing.is_some()) }
    /// The key for the chat. False: there is nobody to write to.
    pub fn open_chat(&mut self) -> bool { let party = self.shown().is_some(); if party { self.open = false; self.act(SocialAct::Type(SocialField::Chat)) } party }
    pub fn typed(&mut self, t: &str) {
        if let Some(d) = &mut self.demo { return d.typed(t) }
        let Some((f, s)) = &mut self.typing else { return }; for c in t.chars().take(CHAT_LETTERS) { if c == '\u{8}' { s.pop(); continue }
            match f { SocialField::Code => if c.is_ascii_alphanumeric() && s.len() < CODE_LEN { s.push(c.to_ascii_uppercase()) }, SocialField::Name => if in_name(c) && s.chars().count() < 16 { s.push(c) },
                SocialField::Friend => if in_name(c) && s.chars().count() < CARD_LETTERS { s.push(c) },
                SocialField::Chat => if !c.is_control() && s.chars().count() < CHAT_LETTERS { s.push(c) } } }
    }
    fn say(&mut self, t: impl Into<String>, bad: bool) { self.note = Some((t.into(), bad, NOTE)) }
    fn save(&self) {
        let Some(f) = &self.file else { return }; if let Err(e) = crate::paths::write_atomic(f, text(&self.name, &self.friends, self.invited()).as_bytes()) { crate::warn!("online", "cannot save the list of friends: {e}"); return }
        #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; let _ = std::fs::set_permissions(f, std::fs::Permissions::from_mode(0o600)); } // whoever holds a number is that friend
    }
    fn hang_up(&mut self) { self.line = None; self.news = None; self.first_line = None }
    /// Opens the line if there is none. For the server on the internet this is what starts it: only after a wish that needs it.
    fn call(&mut self) {
        if self.line.is_some() { return }
        // asked before the address is: a server that this program cannot reach is not to be started
        if !pal_line::READY && matches!(self.server, Server::Public | Server::Invited(Some(_))) { self.down = true; self.say("This build cannot join friends over the internet yet.", true); return }
        let road = match &self.server {
            Server::None | Server::Invited(None) => return,
            Server::Here(place) => { let place = place.clone(); let road = Road::to(&place); self.place = Some(place); road }
            Server::Public | Server::Invited(Some(_)) => { self.news = Some(wake(self.invited().cloned())); self.place = None; Ok(Road::Nowhere) }
        };
        (self.wait, self.idle, self.acc, self.down, self.closed) = (0.0, 0.0, 0.0, false, None); let [d, u, l] = self.delay;
        match road { Ok(road) => self.line = Some((Caller::new(pal_net::build(), &self.name, self.outfit, self.friends.clone()), Slow::new(road, d, u, l))), Err(e) => { crate::warn!("online", "cannot reach the server: {e}"); self.down = true } }
    }
    /// What the address has answered that starts the server.
    fn hear(&mut self) {
        let Some((news, _)) = &self.news else { return };
        let news = match news.try_recv() { Ok(n) => n, Err(mpsc::TryRecvError::Empty) => return, Err(_) => News::Silent }; self.news = None;
        let trouble = match news {
            News::Ready(place) => match Road::to(&place) {
                Ok(road) => { if let Some((_, link)) = &mut self.line { link.link = road } self.place = Some(place); return }
                Err(e) => { crate::warn!("online", "cannot reach the server: {e}"); None }
            },
            News::Closed(secs) => { self.closed = Some(secs.map_or(0, |s| s.div_ceil(3600))); self.hang_up(); return }
            News::OtherBuild => Some(Refusal::Version.text()),
            News::Unknown if matches!(self.server, Server::Public) => Some("Online play is unavailable. Please try again later."),
            News::Unknown => { self.server = Server::Invited(None); Some("This invitation has ended. Ask for a new one.") }
            News::Silent => None,
        };
        self.hang_up(); self.down = true; if let Some(t) = trouble { self.say(t, true) }
    }
    /// The clipboard, after the button for it was pressed.
    fn take_invitation(&mut self) {
        let Some(found) = &self.found else { return };
        let text = match found.try_recv() { Ok(t) => t, Err(mpsc::TryRecvError::Empty) => return, Err(_) => String::new() }; self.found = None;
        match Invitation::parse(&text) {
            Some(i) => { self.hang_up(); self.server = Server::Invited(Some(i)); (self.down, self.closed) = (false, None); self.save(); self.say("The invitation is kept on this Mac.", false) }
            None => self.say("There is no invitation in the clipboard.", true),
        }
    }
    fn ask(&mut self, a: Ask) { self.call(); if let Some((c, _)) = &mut self.line { c.ask(a) } }
    fn open_party(&mut self, name: String, outfit: u8) {
        self.call();
        let mode = self.choice;
        if let Some((c, _)) = &mut self.line { c.open(name, outfit, mode) }
    }
    fn party(&self) -> Option<&Party> { match &self.line.as_ref()?.0.word.as_ref()?.tell { Tell::Party(p) => Some(p), _ => None } }
    fn key(&self) -> Option<u64> { self.line.as_ref()?.0.word.as_ref()?.go }
    fn token(&self, id: u16) -> Option<u64> { self.ids.get(id as usize).copied() }

    pub fn act(&mut self, a: SocialAct) {
        if let Some(d) = &mut self.demo { return d.act(a) }
        if !self.on() { return } let me = || (self.name.clone(), self.outfit); let (name, outfit) = me(); self.idle = 0.0;
        match a {
            SocialAct::Open(b) => { self.open = b; self.typing = None; if b && matches!(self.server, Server::Here(_) | Server::Public) { self.call() } }
            SocialAct::Start => self.open_party(name, outfit), SocialAct::Again => { self.hang_up(); self.call() }
            SocialAct::Invitation => if self.file.is_some() && matches!(self.server, Server::Invited(_)) { self.found = Some(pasted()) },
            SocialAct::Type(SocialField::Chat) if self.party().is_none() => {}
            SocialAct::Type(f) => { self.note = None; self.typing = Some((f, if f == SocialField::Name { name } else { String::new() })) } SocialAct::Cancel => self.typing = None,
            SocialAct::Enter => match self.typing.clone() {
                Some((SocialField::Name, s)) => match clean_name(&s) { Some(n) => { self.name = n.clone(); if let Some((c, _)) = &mut self.line { c.name = n } self.typing = None; self.save() } None => self.say(No::BadName.text(), true) },
                Some((SocialField::Chat, s)) => self.write(&s),
                Some((SocialField::Code, s)) => match Code::parse(&s) { Some(code) => self.ask(Ask::Join { code, name, outfit }), None => self.say("That is not a code. It has six letters and digits.", true) },
                Some((SocialField::Friend, s)) => self.meet(&s), None => {} },
            SocialAct::Copy => if let Some(c) = self.party().map(|p| p.code.to_string()) { copy(format!("{name} {c}")); self.copied = 2.0 },
            SocialAct::Mode(m) => if let Some(m) = TeamSize::ALL.get(m as usize) { self.ask(Ask::Mode(*m)) }, SocialAct::Ready(b) => self.ask(Ask::Ready(b)), SocialAct::Build(b) => self.ask(Ask::Build(b)),
            // while the server is still starting there is nothing to leave but the waiting
            SocialAct::Leave => if self.line.as_ref().is_some_and(|l| l.0.word.is_some()) { self.ask(Ask::Leave) } else { self.hang_up(); self.open = false },
            SocialAct::Kick(k) => self.ask(Ask::Kick(k)), SocialAct::Befriend(k) => { self.ask(Ask::Befriend(k)); if let Some(n) = self.party().and_then(|p| p.friends.get(k as usize)).map(|f| f.name.clone()) { self.say(format!("{n} has to add you as well."), false) } }
            SocialAct::Invite(i) => if let Some(t) = self.token(i) { if self.party().is_none() { self.open_party(name, outfit) } self.ask(Ask::Invite(t)); self.sent.push((t, SENT)) }, SocialAct::Join(i) => if let Some(t) = self.token(i) { self.ask(Ask::Follow(t)) },
            SocialAct::Forget(i) => if let Some(t) = self.token(i) { self.friends.retain(|f| f.0 != t); if let Some((c, _)) = &mut self.line { c.forget(t) } self.save() }, SocialAct::Answer(b) => self.ask(Ask::Answer(b)), SocialAct::AnswerFriend(b) => self.ask(Ask::Accept(b)),
            SocialAct::Phrase(n) => if let Some(line) = CHAT_PHRASES.get(n as usize) { self.speak(line); },
            SocialAct::Mute(who) => if !self.muted.remove(&who) { self.muted.insert(who); },
        }
    }
    /// Look up one online player. Keep the original party-card paste path for ambiguous names.
    fn meet(&mut self, typed: &str) {
        let (name, request) = if let Some((name, code)) = pal_net::lobby::card(typed).filter(|(n, c)| !n.is_empty() && typed.ends_with(&c.to_string())) {
            let Some(name) = clean_name(&name) else { return self.say(No::BadName.text(), true) };
            (name.clone(), Ask::Meet { code, name })
        } else {
            let Some(name) = clean_name(typed).filter(|_| typed.trim().chars().count() <= 16) else {
                return self.say("Enter a username of 2 to 16 characters.", true)
            };
            if name.to_lowercase() == self.name.to_lowercase() {
                return self.say("That’s your username. Enter a friend’s name.", true)
            }
            (name.clone(), Ask::AddName(name))
        };
        self.ask(request);
        if self.line.is_none() { return self.say("Connect before adding friends.", true) }
        self.say(format!("Request sent to {name}."), false);
        self.typing = None;
    }
    /// A line to the party. The field stays open for the next one; Enter in an empty field closes it.
    fn write(&mut self, line: &str) {
        if pal_net::chat::clean_line(line).is_none() {
            self.typing = None;
        } else if self.speak(line) {
            self.typing = Some((SocialField::Chat, String::new()));
        }
    }
    /// False: the line did not go out, and the player has been told.
    fn speak(&mut self, line: &str) -> bool {
        let Some(code) = self.party().map(|p| p.code) else { return false };
        if self.first_line.is_none() && self.line.as_ref().is_some_and(|(c, _)| !c.chat.is_open(code)) {
            if let Some(text) = pal_net::chat::clean_line(line) {
                self.first_line = Some((code, text, 8.0));
                return true
            }
        }
        let said = self.line.as_mut().is_some_and(|(c, _)| c.chat.say(code, line));
        if !said { self.say("Not sent. Wait a moment.", true) }
        said
    }
    /// The chat as the player sees it: first what the server has, then what is on its way.
    fn chat(&self) -> Vec<ChatLine> {
        let (Some(p), Some((c, _))) = (self.party(), &self.line) else { return vec![] };
        let said = c.chat.lines(p.code).filter(|l| !self.muted.contains(&l.who)).map(|l| ChatLine { id: l.id, from: l.who, name: l.name.clone(), text: l.text.clone(), own: c.chat.is_own(l), sent: true });
        let pending = self.first_line.iter().filter(|line| line.0 == p.code).map(|line| line.1.as_str());
        said.chain(c.chat.on_the_way().chain(pending).map(|text| ChatLine { name: self.name.clone(), text: text.into(), own: true, ..Default::default() })).collect()
    }
    /// Esc in the menu. True: it was meant for the panel, or for the line that is being written.
    pub fn back(&mut self) -> bool { if self.demo.is_some() { let was = self.typing(); self.act(SocialAct::Cancel); return was } if !self.open { return self.typing.take().is_some() } if self.typing.take().is_none() { self.open = false } true }
    /// Cmd-V in a field.
    pub fn paste(&mut self) { if self.typing() { self.paste = Some(pasted()) } }
    /// A match could not be entered: say why where the player is looking.
    pub fn failed(&mut self, why: &str) { if self.on() { self.open = true; self.say(why, true) } }

    /// Every frame, also during a match. `free`: no match runs or is being built. Returns the match to enter now, once for each match.
    pub fn tick(&mut self, dt: f32, outfit: u8, free: bool) -> Option<Join> {
        if let Some(d) = &mut self.demo { d.tick(dt); return None }
        if !self.on() { return None } self.outfit = outfit; self.copied = (self.copied - dt).max(0.0); if let Some(n) = &mut self.note { n.2 -= dt; if n.2 <= 0.0 { self.note = None } } self.sent.retain_mut(|s| { s.1 -= dt; s.1 > 0.0 });
        self.hear(); self.take_invitation();
        if let Some(r) = &self.paste { match r.try_recv() { Ok(t) => { self.paste = None; let chat = matches!(self.typing, Some((SocialField::Chat, _))); let code = matches!(self.typing, Some((SocialField::Code, _))); let t = if chat { t.replace(['\n', '\r', '\t'], " ") } else if code { pal_net::lobby::card(&t).map_or(t.trim().replace('-', ""), |c| c.1.to_string()) } else { t.trim().into() }; if let (false, Some((_, s))) = (chat, &mut self.typing) { s.clear() } self.typed(&t) } Err(mpsc::TryRecvError::Empty) => {} Err(_) => self.paste = None } }
        let Some((c, link)) = &mut self.line else { return None }; (c.outfit, c.level) = (outfit, self.level); self.acc = (self.acc + dt * 60.0).min(6.0); while self.acc >= 1.0 { self.acc -= 1.0; c.tick(link); }
        let (friends, refused, quiet, shut, known) = (c.friends.clone(), c.refused.take(), c.silence(), c.shut, c.word.is_some());
        if let Some((code, text, left)) = self.first_line.take() {
            if matches!(c.word.as_ref().map(|w| &w.tell), Some(Tell::Party(p)) if p.code == code) {
                if c.chat.is_open(code) {
                    if !c.chat.say(code, &text) { self.say("Message not sent. Try again.", true) }
                } else if left > dt {
                    self.first_line = Some((code, text, left - dt));
                } else {
                    self.say("Chat unavailable. Try again.", true);
                }
            }
        }
        if friends != self.friends { let new = friends.iter().find(|f| !self.friends.iter().any(|o| o.0 == f.0)).map(|f| f.1.clone()); self.friends = friends; if let Some(n) = new { self.say(format!("You and {n} are friends now."), false) } self.save() }
        if let Some(n) = refused { self.say(n.text(), true); self.sent.clear() } if known { self.wait = 0.0 } else { self.wait += dt }
        if let Some(r) = shut { self.say(r.text(), true) } if shut.is_some() || self.wait > HOPELESS || known && quiet > DEAD { crate::warn!("online", "the lobby is given up after {quiet:.0} s without a word"); self.hang_up(); self.down = true; return None }
        if self.party().is_none() && matches!(self.typing, Some((SocialField::Chat, _))) { self.typing = None }
        // with the panel shut and nobody else there, nothing keeps the server awake
        if self.party().is_some() { if matches!(self.typing, Some((SocialField::Code, _))) { self.typing = None } self.idle = 0.0 } else if self.open || !free { self.idle = 0.0 } else { self.idle += dt; if self.idle > UNUSED { self.line = None; return None } }
        let key = self.key(); let Some(k) = key else { self.seat = None; return None }; if self.seat.as_ref().is_some_and(|s| s.0 == k) || !free { return None } self.open = false; self.typing = None; let j = self.join(k); self.seat = Some((k, j.clone())); Some(j)
    }
    fn join(&self, key: u64) -> Join { Join { server: self.place.clone().unwrap_or(SocketAddr::from(([127, 0, 0, 1], 0)).into()), name: self.name.clone(), key: Arc::new(AtomicU64::new(key)), line: self.delay, replay: Default::default() } }

    /// The party as it is shown, without its chat, and whether a match waits for this player.
    fn shown(&self) -> Option<(PartyView, bool)> {
        if let Some(demo) = &self.demo { return demo.view().party.clone().map(|p| (p, false)) }
        let p = self.party()?; let here = self.line.as_ref()?.0.word.as_ref().map_or(&[][..], |w| &w.here[..]);
        let mate = |(k, f): (usize, &Friend)| MateView { name: f.name.clone(), ready: f.ready, here: f.here, friend: here.iter().any(|h| h.1 == Where::With(k as u8)), outfit: f.outfit, level: f.level };
        let mates = p.friends.iter().enumerate().map(mate).collect();
        Some((PartyView { code: p.code.to_string(), mode: p.mode as u8, build: p.build, leader: p.leader, you: p.you, playing: p.playing, copied: self.copied > 0.0, chat: vec![], mates }, self.key().is_some()))
    }
    /// The same, if the party decides about the match and not the player alone.
    fn team(&self) -> Option<(PartyView, bool)> { self.shown().filter(|(p, seat)| together(p, *seat)) }
    /// The main button was pressed.
    pub fn play(&mut self) -> Go {
        let Some((p, seat)) = self.team() else { return Go::Solo }; if !button(&p, seat).is_some_and(|b| b.can) { return Go::Wait }
        if let Some(k) = self.key() { let j = match &self.seat { Some(s) if s.0 == k => s.1.clone(), _ => self.join(k) }; self.seat = Some((k, j.clone())); return Go::To(j) }
        if p.leader != p.you { self.act(SocialAct::Ready(!p.mates.get(p.you as usize).is_some_and(|m| m.ready))) } else if self.demo.is_none() { self.ask(Ask::Start) } Go::Wait
    }
    /// The home screen: `offline` as it is without a party, else the party on its places.
    pub fn home(&self, offline: HomeView) -> HomeView { match self.team() { Some((p, seat)) => home(&p, seat, self.outfit, offline), None => offline } }
    /// A choice on the home screen. True: it belongs to the party, whose leader decides; false: the player's own.
    pub fn home_act(&mut self, act: HomeAct) -> bool {
        // alone in a party: the player's own choice, and the party has it already when somebody comes
        let Some((p, seat)) = self.shown() else { return false };
        match act { HomeAct::Team(size) => self.act(SocialAct::Mode(size as u8)), HomeAct::Build(build) => self.act(SocialAct::Build(build)), HomeAct::Fill(..) => {} } together(&p, seat)
    }
    pub fn view(&mut self) -> SocialView {
        if let Some(d) = &self.demo { return d.view().clone() }
        if !self.on() { return SocialView::default() } let c = self.line.as_ref().map(|l| &l.0); let word = c.and_then(|c| c.word.as_ref()); let here = word.map_or(&[][..], |w| &w.here[..]);
        let line = match c { None if matches!(self.server, Server::Invited(None)) => SocialLine::Uninvited, None if self.closed.is_some() => SocialLine::Closed(self.closed.unwrap_or(0)), None if self.down => SocialLine::Down, None => SocialLine::Idle, Some(c) => match (word, c.silence()) { (None, _) if self.wait < 1.5 => SocialLine::Idle, (None, _) => SocialLine::Waking(self.wait, WAKE), (Some(_), s) if s > QUIET => SocialLine::Quiet(s), _ => SocialLine::Ready } };
        let party = self.shown().map(|(p, _)| PartyView { chat: self.chat(), ..p });
        let mut friends: Vec<FriendView> = vec![]; for (t, n) in &self.friends {
            let state = match here.iter().find(|h| h.0 == *t).map(|h| h.1) { None => FriendState::Away, Some(Where::Menu) => FriendState::Here, Some(Where::Party(n)) => FriendState::Party(n), Some(Where::Match) => FriendState::Match, Some(Where::With(_)) => continue };
            let id = match self.ids.iter().position(|i| i == t) { Some(i) => i, None => { self.ids.push(*t); self.ids.len() - 1 } }; friends.push(FriendView { id: id.min(u16::MAX as usize) as u16, name: n.clone(), state, sent: self.sent.iter().any(|s| s.0 == *t) }) }
        friends.sort_by_key(|f| (f.state == FriendState::Away, f.name.to_lowercase(), f.id));
        // somebody wants to be friends: from outside first, as the server takes the answers
        let wants = word.and_then(|w| w.meets.clone().or_else(|| Some(party.as_ref()?.mates.get(w.wants? as usize)?.name.clone())));
        SocialView { on: true, open: self.open, name: self.name.clone(), line, friends, typing: self.typing.clone(), note: self.note.as_ref().map(|n| (n.0.clone(), n.1)), wants, asked: word.and_then(|w| w.asked.clone()), party }
    }
    /// For scripts: a number by name.
    pub fn value(&self, k: &str) -> Option<f32> {
        let p = self.party(); Some(match k { "lobby" => self.line.as_ref().is_some_and(|l| l.0.word.is_some()) as u32 as f32, "party" => p.map_or(0, |p| p.friends.len()) as f32, "ready" => p.map_or(0, |p| p.friends.iter().filter(|f| f.ready).count()) as f32, "friends" => self.friends.len() as f32, "friends_here" => self.line.as_ref().and_then(|l| l.0.word.as_ref()).map_or(0, |w| w.here.len()) as f32,
            "asked" => self.line.as_ref().and_then(|l| l.0.word.as_ref()).is_some_and(|w| w.asked.is_some()) as u32 as f32, "wanted" => self.line.as_ref().and_then(|l| l.0.word.as_ref()).is_some_and(|w| w.wants.is_some() || w.meets.is_some()) as u32 as f32, "mode" => p.map_or(0, |p| p.mode as u32) as f32, "build" => p.is_none_or(|p| p.build) as u32 as f32, "seat" => self.key().is_some() as u32 as f32, "chat" => self.chat().iter().filter(|l| l.sent).count() as f32, _ => return None })
    }
    /// For scripts: `party open|close|start|leave|copy|enter|again|save FILE|join FILE|type TEXT|name TEXT|say TEXT|phrase N|add NAME|mode N|build on|off|ready on|off|kick N|befriend N|invite N|follow N|answer on|off|meet FILE|accept on|off`.
    pub fn script(&mut self, what: &str, x: &str) -> Result<(), String> {
        let read = |file: &str| std::fs::read_to_string(file).map_err(|e| e.to_string());
        let n = || x.parse::<u8>().map_err(|_| format!("'{x}' is not a number")); let id = |s: &mut Social| -> Result<u16, String> { let n = n()? as usize; s.view().friends.get(n).map(|f| f.id).ok_or("no such friend".into()) };
        let a = match what { "open" => SocialAct::Open(true), "close" => SocialAct::Open(false), "start" => SocialAct::Start, "leave" => SocialAct::Leave, "copy" => SocialAct::Copy, "enter" => SocialAct::Enter, "again" => SocialAct::Again, "mode" => SocialAct::Mode(n()?), "ready" => SocialAct::Ready(x != "off"), "build" => SocialAct::Build(x != "off"), "kick" => SocialAct::Kick(n()?), "befriend" => SocialAct::Befriend(n()?), "invite" => SocialAct::Invite(id(self)?), "follow" => SocialAct::Join(id(self)?), "forget" => SocialAct::Forget(id(self)?), "answer" => SocialAct::Answer(x != "off"), "accept" => SocialAct::AnswerFriend(x != "off"),
            "save" => { let c = format!("{} {}", self.name, self.party().ok_or("not in a party")?.code); return crate::paths::write_atomic(Path::new(x), c.as_bytes()).map_err(|e| e.to_string()) }
            "join" | "type" => { let t = if what == "join" { pal_net::lobby::card(&read(x)?).ok_or("no code in the file")?.1.to_string() } else { x.into() }; self.act(SocialAct::Type(SocialField::Code)); self.typed(&t); if what == "type" { return Ok(()) } SocialAct::Enter }
            "add" => { self.act(SocialAct::Type(SocialField::Friend)); self.typed(x); SocialAct::Enter }
            "phrase" => SocialAct::Phrase(n()?),
            "meet" => { self.act(SocialAct::Type(SocialField::Friend)); self.typed(&read(x)?); SocialAct::Enter }
            "say" => { self.act(SocialAct::Type(SocialField::Chat)); self.typed(x); SocialAct::Enter }
            "name" => { self.act(SocialAct::Type(SocialField::Name)); self.typing = Some((SocialField::Name, x.into())); SocialAct::Enter } o => return Err(format!("unknown party command '{o}'")) }; self.act(a); Ok(())
    }
}
fn in_name(c: char) -> bool { c.is_alphanumeric() || " -_.'!".contains(c) }
/// The list of friends as a file: `name = Ada`, then one line for each friend: the shared number and the name they had.
fn text(name: &str, friends: &[(u64, String)], i: Option<&Invitation>) -> String { let mut s = format!("# Friends of this player. The numbers are secret: whoever has one is taken for the friend. So is the invitation.\nname = {name}\n"); if let Some(i) = i { s += &format!("invitation = {}\n", i.text()) } for (t, n) in friends { s += &format!("friend = {t:016x} {n}\n") } s }
fn invitation(b: &[u8]) -> Option<Invitation> { String::from_utf8_lossy(b.get(..b.len().min(16384)).unwrap_or(b)).lines().find_map(|l| Invitation::parse(l.strip_prefix("invitation = ")?)) }
fn parse(b: &[u8]) -> (Option<String>, Vec<(u64, String)>) {
    let s = String::from_utf8_lossy(b.get(..b.len().min(16384)).unwrap_or(b)); let (mut name, mut f) = (None, Vec::<(u64, String)>::new());
    for l in s.lines() { let Some((k, v)) = l.split_once('=') else { continue }; match k.trim() { "name" => name = clean_name(v), "friend" => { let Some((t, n)) = v.trim().split_once(' ') else { continue }; if let (Ok(t), Some(n)) = (u64::from_str_radix(t, 16), clean_name(n)) { if t != 0 && f.len() < FRIENDS && !f.iter().any(|o| o.0 == t) { f.push((t, n)) } } } _ => {} } } (name, f)
}
/// The clipboard, beside the game: neither may hold up a frame.
fn copy(t: String) { let _ = std::thread::Builder::new().name("copy".into()).spawn(move || { use crate::system::{Here, System}; Here::copy(&t) }); }
fn pasted() -> mpsc::Receiver<String> { let (tx, rx) = mpsc::channel(); let _ = std::thread::Builder::new().name("paste".into()).spawn(move || { use crate::system::{Here, System}; if let Some(t) = Here::pasted() { let _ = tx.send(t.chars().take(200).collect()); } }); rx }

#[cfg(test)]
mod t { use super::*;
    fn s() -> Social { Social::new(Some(SocketAddr::from(([127, 0, 0, 1], 9)).into()), Some("Ada"), [0.0; 3], None) }
    #[test] fn the_file_survives_damage() {
        let f = vec![(7, "Bo".to_string()), (u64::MAX, "Wilhelmina Oxley".into())]; assert_eq!(parse(text("Ada", &f, None).as_bytes()), (Some("Ada".into()), f)); let (n, f) = parse(b"name = \x01\nfriend = 0 Bo\nfriend = zz Bo\nfriend = 5\nfriend=5 Bo\nfriend=5 Again\n\xff\xfe=\n====\nname =    Eve   Smith  "); assert_eq!((n.as_deref(), f), (Some("Eve Smith"), vec![(5, "Bo".into())]));
        let many: String = (1..200).map(|i| format!("friend = {i:x} Bo\n")).collect(); assert_eq!(parse(many.as_bytes()).1.len(), FRIENDS); parse(&[0xff; 40000]);
    }
    #[test] fn switched_off_the_window_opens_and_nothing_goes_out() {
        let mut s = Social::soon();
        s.act(SocialAct::Open(true));
        assert!(s.on() && s.is_open() && s.view().line == SocialLine::Uninvited);
        for a in [SocialAct::Invitation, SocialAct::Start, SocialAct::Invite(0), SocialAct::Join(0), SocialAct::Type(SocialField::Code)] { s.act(a) }
        s.typed("ABC123"); s.act(SocialAct::Enter);
        for _ in 0..200 { assert!(s.tick(0.02, 0, true).is_none()) }
        assert!(!s.live() && s.news.is_none() && s.found.is_none() && matches!(s.server, Server::Invited(None)) && matches!(s.play(), Go::Solo));
    }
    #[test] fn without_a_lobby_nothing_happens() { let mut s = Social::new(None, None, [0.0; 3], None); s.act(SocialAct::Open(true)); s.act(SocialAct::Start); assert!(s.tick(0.1, 0, true).is_none() && !s.live() && !s.back() && s.view() == SocialView::default() && matches!(s.play(), Go::Solo)) }
    #[test] fn without_an_invitation_the_server_is_never_asked_for() {
        let mut s = Social::new(None, None, [0.0; 3], Some("/nowhere/friends".into())); s.act(SocialAct::Open(true)); assert_eq!(s.view().line, SocialLine::Uninvited); s.act(SocialAct::Start); s.tick(0.1, 0, true); assert!(!s.live() && s.news.is_none());
        // with one, only a wish that needs the server asks for it
        let i = Invitation::parse(&format!("abcdefghijkl.{}", "a".repeat(44))).unwrap(); assert_eq!(invitation(text("Ada", &[], Some(&i)).as_bytes()), Some(i.clone())); s.server = Server::Invited(Some(i)); s.act(SocialAct::Open(false)); s.act(SocialAct::Open(true)); assert!(s.news.is_none() && !s.live()); assert_eq!(s.view().line, SocialLine::Idle);
    }
    #[test] fn the_answers_of_the_address_reach_the_player() {
        for (news, line) in [(News::Closed(Some(7000)), SocialLine::Closed(2)), (News::Closed(None), SocialLine::Closed(0)), (News::Silent, SocialLine::Down), (News::OtherBuild, SocialLine::Down), (News::Unknown, SocialLine::Uninvited)] {
            let mut s = s(); s.server = Server::Invited(Invitation::parse(&format!("abcdefghijkl.{}", "a".repeat(44)))); s.line = Some((Caller::new(1, "Ada", 0, vec![]), Slow::new(Road::Nowhere, 0.0, 0.0, 0.0))); let (tx, rx) = mpsc::channel(); s.news = Some((rx, mpsc::channel().0)); s.tick(0.1, 0, true); assert!(s.live()); tx.send(news).unwrap(); s.tick(0.1, 0, true); assert_eq!(s.view().line, line); assert!(!s.live() && matches!(s.play(), Go::Solo));
        }
    }
    #[test] fn username_requests_are_sent_without_a_party() {
        let mut social = s();
        social.script("add", "Ada").unwrap();
        assert!(social.view().note.unwrap().1 && !social.live());
        social.script("add", "Parker").unwrap();
        assert!(social.live() && !social.typing() && social.party().is_none());
        assert!(!social.view().note.unwrap().1);
    }
    #[test] fn fields_take_only_what_fits() {
        let mut s = s(); s.act(SocialAct::Open(true)); s.typed("ignored"); assert!(!s.typing()); s.act(SocialAct::Type(SocialField::Code)); s.typed("7kd-wq3xyz\u{8}\u{7f}\n"); assert_eq!(s.typing.as_ref().unwrap().1, "7KDWQ"); s.act(SocialAct::Enter); assert!(s.view().note.unwrap().1);
        s.act(SocialAct::Type(SocialField::Name)); for _ in 0..30 { s.typed("\u{8}") } s.typed("\u{f700}Ju\tniper <b>Vance and more"); s.act(SocialAct::Enter); assert_eq!(s.view().name, "Juniper bVance a"); s.act(SocialAct::Type(SocialField::Name)); assert!(s.back() && s.is_open() && s.back() && !s.is_open() && !s.back());
    }
    #[test] fn a_server_that_never_answers_is_given_up() { let mut s = s(); s.act(SocialAct::Open(true)); assert_eq!(s.view().line, SocialLine::Idle); for _ in 0..200 { s.tick(0.02, 0, true); } assert!(matches!(s.view().line, SocialLine::Waking(..))); for _ in 0..2500 { s.tick(0.1, 0, true); } assert_eq!(s.view().line, SocialLine::Down); assert!(!s.live() && matches!(s.play(), Go::Solo)); s.act(SocialAct::Again); assert!(s.live()); s.act(SocialAct::Leave); assert!(!s.live() && !s.is_open()) }

    /// Three in a squad; `you` is this player's place, the first one leads.
    fn squad(you: u8, ready: [bool; 3]) -> Social {
        let friend = |name: &str, outfit: u8, ready: bool| Friend { name: name.into(), outfit, ready, here: true, level: 0 };
        let friends = vec![friend("Ada", 3, ready[0]), friend("Bo", 1, ready[1]), friend("Cy", 2, ready[2])];
        let party = Party { code: Code::from_random(5), mode: TeamSize::Squad, build: true, playing: false, leader: 0, you, friends };
        let word = Word { session: 1, number: 1, done: 0, no: None, tell: Tell::Party(party), go: None, asked: None, wants: None, meets: None, here: vec![], bonds: vec![] };
        let mut s = s();
        s.act(SocialAct::Open(true));
        if let Some((caller, _)) = &mut s.line { caller.word = Some(word) }
        s
    }
    #[test]
    fn a_phrase_waits_for_the_chat_stream_but_never_follows_a_player_out() {
        let mut s = squad(1, [false; 3]);
        s.act(SocialAct::Phrase(0));
        assert_eq!(s.chat().len(), 1);
        assert!(!s.chat()[0].sent);
        s.tick(0.01, 0, true);
        assert!(s.first_line.is_some());
        s.hang_up();
        assert!(s.first_line.is_none());
    }
    fn offline() -> HomeView { HomeView::offline(MatchMode::default(), [Fill::Bot; PLACES - 1], 50, 0, 4) }

    #[test] fn a_party_stands_on_the_home_screen() {
        let home = squad(1, [true, false, true]).home(offline());
        let who: Vec<(&str, u8)> = home.places.iter().skip(1).map(|p| (p.name.as_str(), p.outfit)).collect();
        assert_eq!((home.places[0].kind, &who[..]), (PlaceKind::You, &[("Ada", 3), ("Cy", 2), ("", 0)][..]));
        assert_eq!((home.places[2].kind, home.places[3].kind), (PlaceKind::Friend { ready: true, here: true }, PlaceKind::Free));
        assert_eq!((home.play.as_str(), home.can_play, home.hint.as_str()), ("READY", true, "Ada starts when everybody is ready"));
    }
    #[test] fn the_leader_starts_when_everybody_is_ready() {
        let home = squad(0, [false, false, true]).home(offline());
        assert_eq!((home.play.as_str(), home.can_play, home.hint.as_str()), ("PLAY SQUAD", false, "Waiting for Bo"));
        let home = squad(0, [false, true, true]).home(offline());
        assert_eq!((home.can_play, home.hint.as_str()), (true, "Be the last of 12 teams"));
        // the line promises as many teams as the match of the server has
        assert_eq!(TeamPlan::new(TeamSize::Squad, 3, MatchMode { team: TeamSize::Squad, build: true }.players(50)).teams(), 12);
    }
    #[test] fn the_stand_in_plays_the_same_home_screen() {
        for scene in pal_core::rehearsal::SCENES {
            let mut s = Social::rehearsal(Some("Ada"), scene);
            let home = s.home(offline());
            assert_eq!(home != offline(), matches!(scene, "duo" | "full" | "guest" | "lost" | "asked" | "wants" | "chat"), "{scene}");
            assert!(s.on() && !s.live() && s.view().on);
            assert!(!matches!(s.play(), Go::To(_)));
        }
        assert_eq!(Social::rehearsal(None, "guest").home(offline()).play, "NOT READY");
    }
    #[test] fn alone_in_a_party_the_player_needs_no_server() {
        let mut s = Social::rehearsal(None, "new");
        assert!(matches!(s.play(), Go::Solo) && s.home(offline()) == offline());
        assert!(!s.home_act(HomeAct::Team(TeamSize::Squad)), "his own choice as well");
        assert_eq!(s.view().party.unwrap().mode, 3);
    }
    #[test] fn without_a_party_the_home_screen_is_the_players_own() {
        let mut s = s();
        assert_eq!(s.home(offline()), offline());
        assert!(!s.home_act(HomeAct::Team(TeamSize::Duo)));
        assert!(squad(0, [true; 3]).home_act(HomeAct::Team(TeamSize::Duo)));
    }
}
