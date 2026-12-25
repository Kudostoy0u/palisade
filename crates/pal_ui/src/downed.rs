//! Down and revive on the display (docs/ONLINE.md 11): the last strength of a player who is down, the
//! ring while somebody is helped up, and the short line when a mate goes down, is back up or is out.
//!
//! The app fills [`HudState::team`] and [`HudState::down`] every frame and nothing else. What changed
//! since the last frame, and how long ago, is worked out here, so no event has to be forwarded.
//! The marks over the heads and the list of the mates are in team.rs.
//!
//! The last strength is a palisade: ten stakes, ten points each. The outermost one burns down, then
//! falls. A blow fells several at once. While a mate helps, the fence stands still.
//!
//! Here: what is remembered and what changed. The drawing is in downed/paint.rs.
mod paint;
pub(crate) use paint::{place_after, strength_on_tag};

use crate::{motion::step, *};
use pal_core::{DownView, MateHud, MateState};

const STAKES: usize = 10;
/// A mate this near to the use prompt is the one it speaks of, metres.
const PROMPT_REACH: f32 = 2.6;
/// A felled stake lies flat and is gone after this time.
const FALL: f32 = 0.55;
/// The word stands over the middle this long, then drops onto the fence.
const WORD_HOLD: f32 = 0.70;
const WORD_DROP: f32 = 0.26;
/// How long the ring takes to leave, finished or broken off.
const RING_OUT: f32 = 0.40;
const MOST_NOTICES: usize = 3;

#[derive(Clone, Copy, PartialEq, Debug)]
enum News {
    Down,
    BackUp,
    Out,
    /// The player himself stands again.
    MeBackUp,
}

impl News {
    /// Seconds from the first stroke to the start of the exit.
    fn hold(self) -> f32 {
        match self {
            News::Down => 2.6,
            News::Out => 2.0,
            News::BackUp | News::MeBackUp => 1.6,
        }
    }
    fn words(self) -> &'static str {
        match self {
            News::Down => "IS DOWN",
            News::BackUp => "IS BACK UP",
            News::Out => "IS OUT",
            News::MeBackUp => "BACK UP",
        }
    }
}

/// What just happened on the display, for the sound on the same frame. Of [`Ui::take_down`].
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DownBeat {
    /// The player on screen goes down: the word stands over the middle.
    Down,
    /// The word has dropped onto the fence, `WORD_HOLD + WORD_DROP` later.
    DownLands,
    /// A stake breaks, or several at once; this many still stand.
    StakeFalls(u8),
    /// The ring is full: he is up.
    RingCloses,
    /// The helper let go.
    RingBreaks,
    /// The player on screen stands again.
    BackUp,
    /// A mate went down.
    MateDown,
}

struct Notice {
    news: News,
    actor: Option<ActorId>,
    name: String,
    place: u8,
    age: f32,
}

/// The ring of one revive, from the first touch until it has left the screen.
struct Ring {
    caption: String,
    done: f32,
    age: f32,
    /// Seconds since it ended, and whether the player got up.
    ended: Option<(f32, bool)>,
}

/// What the display remembers between frames.
#[derive(Default)]
pub(crate) struct State {
    mates: Vec<(ActorId, MateState)>,
    notices: Vec<Notice>,
    /// The last strength as last seen; it stays while the fence leaves.
    me: Option<DownView>,
    /// The fence is there, 0 to 1.
    shown: f32,
    age: f32,
    /// Seconds since each stake fell; None = it stands.
    fell: [Option<f32>; STAKES],
    /// Seconds since the last blow that took strength.
    blow: f32,
    ring: Option<Ring>,
    beats: Vec<DownBeat>,
}

fn unit(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
}

fn mate(team: &[MateHud], actor: ActorId) -> Option<&MateHud> {
    team.iter().find(|m| m.actor == actor)
}

fn name_of(team: &[MateHud], actor: ActorId) -> String {
    match mate(team, actor) {
        Some(m) if !m.name.is_empty() => m.name.clone(),
        _ => "Your mate".into(),
    }
}

impl State {
    pub(crate) fn take_beats(&mut self) -> Vec<DownBeat> {
        std::mem::take(&mut self.beats)
    }

    /// Compares this frame with the last one. Runs on every screen, so that nothing is missed with the map open.
    pub(crate) fn tick(&mut self, h: &HudState, dt: f32) {
        if matches!(h.screen, Screen::Menu | Screen::Loading | Screen::Defeat | Screen::Victory) {
            *self = State::default();
            return;
        }
        // whoever does not ask for the beats gets only those of the last frame
        self.beats.clear();
        self.tick_mates(h);
        // the end of the whole team is one word, not a line for everybody; and who has won needs no news about getting up
        if h.ending.as_ref().is_some_and(|e| e.won || paint::team_ended(e)) {
            self.notices.clear();
        }
        self.tick_ring(h, dt);
        self.tick_me(h, dt);
        // his own "DOWN" has the screen to itself; the lines about others wait
        if !self.word_up() {
            for n in &mut self.notices {
                n.age += dt;
            }
        }
        self.notices.retain(|n| n.age < n.news.hold() + 0.25);
    }

    /// The large word still stands over the middle or falls.
    fn word_up(&self) -> bool {
        self.me.is_some() && (0.0..WORD_HOLD + WORD_DROP).contains(&self.age)
    }

    fn standing(&self) -> u8 {
        self.fell.iter().filter(|f| f.is_none()).count() as u8
    }

    fn say(&mut self, news: News, actor: Option<ActorId>, name: String, place: u8) {
        // one line per person: "is down" gives way to "is back up"
        self.notices.retain(|n| n.actor != actor);
        if self.notices.len() >= MOST_NOTICES {
            self.notices.remove(0);
        }
        self.notices.push(Notice { news, actor, name, place, age: 0.0 });
    }

    fn tick_mates(&mut self, h: &HudState) {
        let team = &h.team;
        let fallen = |s: MateState| matches!(s, MateState::Down { .. } | MateState::Reviving { .. });
        for m in team {
            let before = self.mates.iter().find(|(a, _)| *a == m.actor).map(|(_, s)| *s);
            let Some(before) = before.filter(|s| *s != MateState::Away) else { continue };
            let news = match m.state {
                s if fallen(s) && !fallen(before) => News::Down,
                MateState::Up if fallen(before) => News::BackUp,
                MateState::Out if before != MateState::Out => News::Out,
                _ => continue,
            };
            // whoever is being watched has the large word and the fence already
            let watched = h.spectating.as_ref().is_some_and(|name| *name == m.name);
            if news == News::Down && watched {
                continue;
            }
            if news == News::Down {
                self.beats.push(DownBeat::MateDown);
            }
            self.say(news, Some(m.actor), name_of(team, m.actor), m.place);
        }
        self.mates.clear();
        self.mates.extend(team.iter().map(|m| (m.actor, m.state)));
    }

    fn tick_ring(&mut self, h: &HudState, dt: f32) {
        let now = running(h);
        match (&mut self.ring, now) {
            (Some(r), Some((caption, done))) if r.ended.is_none() => {
                r.age += dt;
                r.caption = caption;
                r.done = done;
            }
            (ring, Some((caption, done))) => *ring = Some(Ring { caption, done, age: 0.0, ended: None }),
            (Some(r), None) => match &mut r.ended {
                Some((t, _)) => *t += dt,
                // the last frame before the end shows nearly the whole ring
                None => {
                    let full = r.done > 0.96;
                    r.ended = Some((0.0, full));
                    self.beats.push(if full { DownBeat::RingCloses } else { DownBeat::RingBreaks });
                }
            },
            (None, None) => {}
        }
        if self.ring.as_ref().is_some_and(|r| r.ended.is_some_and(|(t, _)| t > RING_OUT)) {
            self.ring = None;
        }
    }

    fn tick_me(&mut self, h: &HudState, dt: f32) {
        let me = h.down;
        let was_down = self.shown > 0.0 && self.me.is_some();
        step(&mut self.shown, me.is_some(), 0.22, dt);
        self.blow += dt;
        let Some(mut now) = me else {
            let stands = h.health > 0.0 && h.spectating.is_none() && h.ending.is_none();
            if was_down && self.age >= 0.0 && stands {
                self.say(News::MeBackUp, None, String::new(), 0);
                self.beats.push(DownBeat::BackUp);
            }
            // from here on the fence only leaves
            self.age = -1.0;
            if self.shown <= 0.0 {
                self.me = None;
            }
            return;
        };
        now.left = unit(now.left);
        now.done = unit(now.done);
        if self.age < 0.0 || self.me.is_none() {
            // down again: a new fence, with what is missing already on the ground
            self.age = 0.0;
            self.blow = 9.0;
            self.fell = std::array::from_fn(|i| (now.left * STAKES as f32 <= i as f32).then_some(FALL));
            self.beats.push(DownBeat::Down);
        } else {
            let lands = WORD_HOLD + WORD_DROP;
            if self.age < lands && self.age + dt >= lands && !h.settings.reduced_motion {
                self.beats.push(DownBeat::DownLands);
            }
            self.age += dt;
            let stood = self.standing();
            if self.me.is_some_and(|m| m.left - now.left > 0.03) {
                self.blow = 0.0;
            }
            for (i, fell) in self.fell.iter_mut().enumerate() {
                let stands = now.left * STAKES as f32 > i as f32;
                *fell = if stands { None } else { Some(fell.map_or(0.0, |t| t + dt)) };
            }
            if self.standing() < stood {
                self.beats.push(DownBeat::StakeFalls(self.standing()));
            }
        }
        self.me = Some(now);
    }
}

/// The revive the player takes part in, on either side: what to write under the ring, and how far it is.
fn running(h: &HudState) -> Option<(String, f32)> {
    if let Some(me) = h.down {
        let helper = me.reviver?;
        let whom = h.spectating.as_deref().unwrap_or("you");
        return Some((format!("{} is helping {whom} up", name_of(&h.team, helper)), unit(me.done)));
    }
    // he is helping himself when the use key is running and the mate at that place is getting up
    let prompt = h.prompt.as_ref().filter(|p| p.progress > 0.0)?;
    let near = |m: &&MateHud| m.pos.distance(prompt.pos) < PROMPT_REACH;
    h.team.iter().filter(near).find_map(|m| match m.state {
        MateState::Reviving { done } => Some((format!("Helping {} up", name_of(&h.team, m.actor)), unit(done))),
        _ => None,
    })
}
