//! Playing in a team: what mates tell each other and how a bot behaves towards its own people.
//!
//! [`Squads`] is the shared part, one [`Squad`] per team, refreshed by `AiDirector::think`. The `impl Bot` below holds
//! the behaviour: stay near the lead, share fights, hand items over, build cover. A bot without mates never gets past
//! the first line of any of these functions, so a solo match plays exactly as before.
//!
//! Start reading at [`Squads::update`], then `Bot::follow`.
use crate::{bot::*, build::*, loot::*, nav::PathService, sense::*};
use pal_core::{math::*, *};
use pal_sim::*;

/// Closer than this to the lead a mate does what it likes (metres).
const SLACK: f32 = 9.0;
/// The lead is on his way somewhere when faster than this (metres per second).
const ON_HIS_WAY: f32 = 3.5;
/// Loot farther than this from the lead is left alone (metres).
const LOOT_LEASH: f32 = 25.0;
/// A fight nobody forced on us is not carried farther than this from the lead (metres).
const FIGHT_LEASH: f32 = 42.0;
/// Mates count as "beside me" within this distance (metres).
const SIDE_BY_SIDE: f32 = 28.0;
/// Mates keep at least this far apart, measured between their feet (metres).
const ELBOW_ROOM: f32 = 2.0;
/// Nearer than this they would run inside one another (metres).
const TOUCH: f32 = 1.3;
/// Nobody comes nearer to the person he follows than this (metres).
const ARM_LENGTH: f32 = 2.5;
/// The picture is taken from behind the person: this far back nobody stands in it (metres).
const PICTURE: f32 = 6.0;
/// Half the width of the picture to keep clear (radians): 30 degrees and what somebody covers who has yet to step aside.
const PICTURE_HALF: f32 = 0.78;
/// Places of the followers: angle from the person's back (radians) and distance (metres), by number.
const PLACES: [(f32, f32); 4] = [(1.5, 5.0), (-1.5, 5.0), (1.05, 6.5), (-1.05, 6.5)];
/// Two things this near to one another are one errand (metres).
const SAME_ERRAND: f32 = 2.0;
/// Ticks between two rounds of telling each other what was seen.
const TALK_EVERY: u64 = 6;
/// It takes this long to tell the others about a new opponent (seconds).
const TELL_DELAY: f32 = 0.5;
/// A sighting older than this is not passed on (seconds).
const NEWS_AGE: f32 = 4.0;
/// Somebody hit this recently is under fire (seconds).
const UNDER_FIRE: f32 = 2.0;
/// Pause between two presents of the same bot (seconds).
const GIFT_PAUSE: f32 = 20.0;

/// An opponent one of us knows about.
#[derive(Clone, Copy, Debug)]
pub struct Sighting {
    pub enemy: ActorId,
    /// who reported it
    pub by: ActorId,
    pub pos: Vec3,
    /// how far off the position may be (metres)
    pub err: f32,
    /// sim time of the report (seconds)
    pub at: f32,
    /// when the team first noticed him (seconds)
    pub since: f32,
}

/// What one team knows and wants.
#[derive(Clone, Debug, Default)]
pub struct Squad {
    pub members: Vec<ActorId>,
    /// the one the others stay with: the person, else the lowest living id
    pub lead: ActorId,
    /// true when nobody but a person decides where the lead goes
    pub person: bool,
    /// newest report per opponent, sorted by id
    pub sightings: Vec<Sighting>,
    /// the opponent everybody shoots first
    pub focus: Option<ActorId>,
    /// marker set by the person: where to land and where to go
    pub wish: Option<Vec2>,
    /// what the others are on their way to or working on, with the place
    errands: Vec<(ActorId, Vec3)>,
    /// where the lead wants to be inside the next circle, when the lead is a bot
    pub heading: Option<Vec3>,
    /// mates on the ground and who helps them
    pub rescues: Vec<crate::rescue::Rescue>,
}

/// All teams of a match. Empty in solo.
#[derive(Default)]
pub struct Squads {
    /// index into `squads` per actor
    of: Vec<Option<usize>>,
    squads: Vec<Squad>,
    /// bots the others treat as a person: trials and `--autoplay`
    stand_ins: Vec<ActorId>,
}

impl Squads {
    /// `team_of[actor]`: same number = same team. Teams of one are left out.
    pub fn new(team_of: &[u32]) -> Squads {
        let mut squads: Vec<(u32, Squad)> = vec![];
        for (id, team) in team_of.iter().enumerate() {
            let id = id as ActorId;
            match squads.iter_mut().find(|s| s.0 == *team) {
                Some(s) => s.1.members.push(id),
                None => squads.push((*team, Squad { members: vec![id], lead: id, ..Default::default() })),
            }
        }
        let squads: Vec<Squad> = squads.into_iter().map(|s| s.1).filter(|s| s.members.len() > 1).collect();
        let mut of = vec![None; team_of.len()];
        for (i, squad) in squads.iter().enumerate() {
            for &m in &squad.members {
                of[m as usize] = Some(i);
            }
        }
        Squads { of, squads, stand_ins: vec![] }
    }

    pub fn of(&self, id: ActorId) -> Option<&Squad> {
        self.squads.get((*self.of.get(id as usize)?)?)
    }

    pub fn all(&self) -> &[Squad] {
        &self.squads
    }

    pub fn same(&self, a: ActorId, b: ActorId) -> bool {
        a == b || self.of(a).is_some_and(|s| s.members.contains(&b))
    }

    pub fn set_wish(&mut self, id: ActorId, wish: Option<Vec2>) {
        let squad = self.of.get(id as usize).copied().flatten();
        if let Some(squad) = squad.and_then(|i| self.squads.get_mut(i)) {
            squad.wish = wish.filter(|w| w.is_finite());
        }
    }

    /// From now on the others treat this bot as a person.
    pub fn stand_in(&mut self, id: ActorId) {
        self.stand_ins.push(id);
    }

    /// Everybody this actor must never treat as an opponent.
    pub fn friends(&self, id: ActorId) -> Vec<ActorId> {
        let members = self.of(id).map_or(&[][..], |s| &s.members);
        members.iter().copied().filter(|m| *m != id).collect()
    }

    /// Once per tick, before the bots think: new lead if the old one is out, news, common target.
    pub(crate) fn update(&mut self, sim: &Sim, bots: &[Option<Bot>]) {
        let stand_ins = &self.stand_ins;
        let is_person = |id: ActorId| stand_ins.contains(&id) || bots.get(id as usize).is_some_and(|b| b.is_none());
        for squad in &mut self.squads {
            squad.choose_lead(sim, bots, &is_person);
            let errand = |id: &ActorId| {
                let act = bots.get(*id as usize)?.as_ref()?.act;
                Some((*id, errand_place(sim, act)?))
            };
            squad.errands = squad.members.iter().filter_map(errand).collect();
            if sim.tick % TALK_EVERY == 0 {
                squad.talk(sim, bots, &is_person);
                squad.choose_focus(sim, bots);
                squad.choose_helpers(sim, bots);
            }
        }
    }

    /// Is a living mate within `r` metres of `at`? Asked before a grenade is thrown.
    pub fn close_to(&self, sim: &Sim, id: ActorId, at: Vec3, r: f32) -> bool {
        let Some(squad) = self.of(id) else { return false };
        let others = squad.members.iter().filter(|m| **m != id).filter_map(|m| sim.actors.get(*m as usize));
        others.filter(|m| m.alive).any(|m| m.mv.pos.distance(at) < r)
    }

    /// Is a living mate between `eye` and a target `dist` metres away in direction `dir`?
    pub fn in_line(&self, sim: &Sim, id: ActorId, eye: Vec3, dir: Vec3, dist: f32) -> bool {
        let Some(squad) = self.of(id) else { return false };
        let others = squad.members.iter().filter(|m| **m != id).filter_map(|m| sim.actors.get(*m as usize));
        others.filter(|m| m.alive).any(|m| {
            let to = m.center() - eye;
            let along = to.dot(dir);
            along > 0.3 && along < dist && (to - dir * along).length() < 0.75
        })
    }
}

impl Squad {
    fn choose_lead(&mut self, sim: &Sim, bots: &[Option<Bot>], is_person: &dyn Fn(ActorId) -> bool) {
        let stands = |id: &ActorId| sim.actors.get(*id as usize).is_some_and(|a| a.stands());
        let living = self.members.iter().copied().filter(stands);
        // false sorts before true: people first, then the lowest id
        let Some(lead) = living.min_by_key(|id| (!is_person(*id), *id)) else { return };
        self.lead = lead;
        self.person = is_person(lead);
        self.heading = bots.get(lead as usize).and_then(|b| b.as_ref()).and_then(|b| b.zone_goal());
    }

    /// Collect the newest report of every opponent.
    fn talk(&mut self, sim: &Sim, bots: &[Option<Bot>], is_person: &dyn Fn(ActorId) -> bool) {
        let now = sim.time;
        let mut news: Vec<Sighting> = vec![];
        for &m in &self.members {
            let Some(me) = sim.actors.get(m as usize).filter(|a| a.alive) else { continue };
            match bots.get(m as usize).and_then(|b| b.as_ref()).filter(|_| !is_person(m)) {
                Some(bot) => {
                    let sure = bot.senses.contacts.iter().filter(|k| k.aware >= 1.0 && k.told < k.known && !k.down);
                    news.extend(sure.map(|k| Sighting { enemy: k.id, by: m, pos: k.pos, err: k.err, at: k.known, since: now }));
                }
                // a person tells by what happens to him: who hits him, and whom he hits
                None => news.extend(sim.actors.iter().filter(|o| o.stands() && trading_shots(me, o, now)).map(|o| {
                    Sighting { enemy: o.id, by: m, pos: o.mv.pos, err: 2.0, at: now, since: now }
                })),
            }
        }
        news.retain(|s| {
            let standing = sim.actors.get(s.enemy as usize).is_some_and(|a| a.alive);
            now - s.at < NEWS_AGE && standing && !self.members.contains(&s.enemy)
        });
        news.sort_by(|a, b| a.enemy.cmp(&b.enemy).then(b.at.total_cmp(&a.at)).then(a.by.cmp(&b.by)));
        news.dedup_by_key(|s| s.enemy);
        for s in &mut news {
            if let Some(old) = self.sightings.iter().find(|o| o.enemy == s.enemy) {
                s.since = old.since;
            }
        }
        self.sightings = news;
    }

    /// Shoot first at whoever hurts us, is hurt already, or has most of us on him.
    fn choose_focus(&mut self, sim: &Sim, bots: &[Option<Bot>]) {
        let now = sim.time;
        let Some(lead) = sim.actors.get(self.lead as usize) else { return };
        let worth = |s: &Sighting| -> f32 {
            let Some(enemy) = sim.actors.get(s.enemy as usize) else { return 0.0 };
            let mut v = 20.0 / (20.0 + s.pos.distance(lead.mv.pos));
            for &m in &self.members {
                let Some(mate) = sim.actors.get(m as usize) else { continue };
                if mate.last_hit_by == Some(s.enemy) && now - mate.last_hit_time < UNDER_FIRE * 2.0 {
                    v += if m == self.lead { 1.0 } else { 0.5 };
                }
                if enemy.last_hit_by == Some(m) && now - enemy.last_hit_time < UNDER_FIRE * 2.0 {
                    v += if m == self.lead { 1.0 } else { 0.5 };
                }
                let target = bots.get(m as usize).and_then(|b| b.as_ref()).and_then(|b| b.fight.target);
                v += if target == Some(s.enemy) { 0.3 } else { 0.0 };
            }
            v + if self.focus == Some(s.enemy) { 0.4 } else { 0.0 }
        };
        self.focus = self.sightings.iter().map(|s| (worth(s), s.enemy)).max_by(|a, b| a.0.total_cmp(&b.0)).map(|b| b.1);
    }
}

/// Did one of the two hit the other a moment ago?
fn trading_shots(a: &Actor, b: &Actor, now: f32) -> bool {
    let hit = |by: &Actor, who: &Actor| who.last_hit_by == Some(by.id) && now - who.last_hit_time < UNDER_FIRE;
    a.id != b.id && (hit(a, b) || hit(b, a))
}

/// Something to hand over: which slot, to whom, until when we try.
#[derive(Clone, Copy, Debug)]
pub struct Gift {
    slot: u8,
    to: ActorId,
    until: f32,
}

/// The memory a bot has of its dealings with mates.
#[derive(Clone, Copy, Debug, Default)]
pub struct Manners {
    gift: Option<Gift>,
    /// no other present before this time
    next_gift: f32,
    /// what lies there is a present, hands off: place, until
    given: Option<(Vec3, f32)>,
    /// no other wall for the lead before this time
    next_wall: f32,
    /// where I am going to join the lead, and where he was when I chose it
    join: Option<(Vec3, Vec3)>,
}

/// What `giver` can spare that `taker` lacks: the slot (1..=5).
pub fn present(giver: &Actor, taker: &Actor) -> Option<u8> {
    let has = |a: &Actor, role: BotRole| a.slots.iter().flatten().any(|s| s.item.def().bot.role == role);
    let slot_of = |role: BotRole| {
        giver.slots.iter().position(|s| s.is_some_and(|s| s.item.def().bot.role == role)).map(|i| i as u8 + 1)
    };
    if !armed(taker) {
        let guns = giver.slots.iter().enumerate().filter_map(|(i, s)| s.filter(|s| has_ammo(giver, s) && s.mag > 0).map(|s| (i, s)));
        let mut guns: Vec<(usize, f32)> = guns.map(|(i, s)| (i, item_value(&s))).collect();
        guns.sort_by(|a, b| a.1.total_cmp(&b.1));
        if guns.len() > 1 {
            return Some(guns[0].0 as u8 + 1);
        }
    }
    if taker.health < 60.0 && giver.health > 75.0 && !has(taker, BotRole::Health) {
        return slot_of(BotRole::Health);
    }
    if taker.shield < 50.0 && giver.shield > 60.0 && !has(taker, BotRole::Shield) {
        return slot_of(BotRole::Shield);
    }
    None
}

impl Bot {
    /// The team this bot follows somebody in: `None` in solo and for the lead.
    fn led<'a>(&self, w: &World<'a>) -> Option<(&'a Squad, &'a Actor)> {
        let squad = w.squads.of(self.id).filter(|s| s.lead != self.id)?;
        let lead = w.sim.actors.get(squad.lead as usize).filter(|a| a.stands())?;
        Some((squad, lead))
    }

    /// My number in the team, so that mates spread out instead of standing in one place.
    fn rank(&self, squad: &Squad) -> f32 {
        squad.members.iter().position(|m| *m == self.id).unwrap_or(0) as f32
    }

    /// Small services that go before the job in hand: a wall for the lead, a present. True while busy with one.
    pub(crate) fn serve(&mut self, w: &World, paths: &mut PathService, a: &Actor, c: &mut Cmd) -> bool {
        if w.squads.of(self.id).is_none() || self.build.busy() {
            return false;
        }
        let covering = !matches!(self.act, Act::Flee(_) | Act::Heal) && self.cover_lead(w, paths, a, c);
        let calm = !matches!(self.act, Act::Fight(_) | Act::Flee(_) | Act::Heal);
        covering || calm && self.give(w, paths, a, c)
    }

    /// Two of a team on the same way run side by side, not inside one another.
    pub(crate) fn elbow_room(&self, w: &World, a: &Actor, c: &mut Cmd) {
        let Some(squad) = w.squads.of(self.id) else { return };
        if c.use_held || self.build.busy() {
            return;
        }
        let way = c.dir.normalize_or_zero();
        let mut push = self.clear_view(w, a, squad, way);
        let (mut touch, mut wait) = (false, false);
        let person = squad.person.then_some(squad.lead);
        for mate in squad.members.iter().filter(|m| **m != self.id && Some(**m) != person).filter_map(|m| w.sim.actors.get(*m as usize)) {
            let gap = xz(a.mv.pos - mate.mv.pos);
            let d = gap.length();
            if !on_foot(mate) || d >= ELBOW_ROOM || (a.mv.pos.y - mate.mv.pos.y).abs() > 1.2 {
                continue;
            }
            // the one with the higher number goes right when the place itself does not say who goes where
            let right = if self.id > mate.id { 1.0 } else { -1.0 };
            let away = if d > 0.1 { gap / d } else { vec2(right, 0.0) };
            let aside = away - way * away.dot(way);
            let aside = match (way == Vec2::ZERO, aside.length() > 0.25) {
                (true, _) => away,
                (false, true) => aside.normalize(),
                (false, false) => vec2(-way.y, way.x) * right,
            };
            // inside one another is worse than in the picture
            let weight = if d < TOUCH { remap(d, 0.7, TOUCH, 4.0, 1.5) } else { remap(d, TOUCH, ELBOW_ROOM, 1.0, 0.25) };
            push += aside * weight;
            touch |= d < TOUCH;
            wait |= d < TOUCH && self.id > mate.id && way.dot(gap) < 0.0;
        }
        if push.length() < 0.05 {
            return;
        }
        // against a wall or at an edge: along it instead of into it, and only if there is room
        let step = push.clamp_length_max(1.0);
        let touch = touch || push.length() > 1.5;
        let room = |s: &Vec2| w.nav.line_walk(&w.sim.phys, a.mv.pos, a.mv.pos + vec3(s.x, 0.0, s.y) * 0.8);
        if let Some(step) = [step, step.perp(), -step.perp()].into_iter().find(room) {
            // nearly inside one another: apart first, the way comes second
            let way = if touch { c.dir * 0.35 } else { c.dir };
            c.dir = (way + step).clamp_length_max(1.0);
        } else if wait {
            // no room aside: the one with the higher number lets the other go first
            c.dir = Vec2::ZERO;
        }
    }

    /// Which way out when I am at the person's elbow or in the picture between his camera and him; zero if I am not.
    fn clear_view(&self, w: &World, a: &Actor, squad: &Squad, way: Vec2) -> Vec2 {
        let Some(lead) = w.sim.actors.get(squad.lead as usize) else { return Vec2::ZERO };
        if !squad.person || squad.lead == self.id || !on_foot(lead) || (a.mv.pos.y - lead.mv.pos.y).abs() > 2.5 {
            return Vec2::ZERO;
        }
        let gap = xz(a.mv.pos - lead.mv.pos);
        let d = gap.length();
        let back = -xz(yaw_dir(lead.mv.yaw));
        // left or right of the line behind him; exactly on it the number decides
        let side = vec2(-back.y, back.x);
        let which = if gap.dot(side).abs() > 0.1 { gap.dot(side).signum() } else if self.id % 2 == 0 { 1.0 } else { -1.0 };
        let mut out = Vec2::ZERO;
        if d < PICTURE && gap.dot(back) > d * PICTURE_HALF.cos() {
            out += side * which * 2.0;
        }
        if d < ARM_LENGTH {
            let away = if d > 0.1 { gap / d } else { side * which };
            out += away * remap(d, 1.0, ARM_LENGTH, 1.5, 0.4);
            // round him, not through him
            if way.dot(-away) > 0.3 {
                let tangent = vec2(-away.y, away.x);
                let turn = if tangent.dot(way).abs() > 0.1 { tangent.dot(way).signum() } else { which };
                out += tangent * turn * 0.8;
            }
        }
        out
    }

    /// Is this place too near to the person, in his picture, or where a mate stands already?
    pub(crate) fn in_the_way(&self, w: &World, at: Vec3) -> bool {
        let Some(squad) = w.squads.of(self.id) else { return false };
        let others = squad.members.iter().filter(|m| **m != self.id).filter_map(|m| w.sim.actors.get(*m as usize));
        others.filter(|m| m.alive && on_foot(m)).any(|m| {
            let gap = xz(at - m.mv.pos);
            let d = gap.length();
            if !squad.person || m.id != squad.lead {
                return d < ELBOW_ROOM;
            }
            let back = -xz(yaw_dir(m.mv.yaw));
            d < ARM_LENGTH || d < PICTURE && gap.dot(back) > d * PICTURE_HALF.cos()
        })
    }

    /// Take in what the others have seen.
    pub(crate) fn hear_mates(&mut self, w: &World) {
        let Some(squad) = w.squads.of(self.id) else { return };
        for news in squad.sightings.iter().filter(|s| s.by != self.id && w.sim.time - s.since >= TELL_DELAY) {
            self.senses.told(news);
        }
    }

    /// Fight for the team: the common target, and whoever shoots at one of us close by.
    pub(crate) fn loyal(&self, w: &World, enemy: ActorId) -> bool {
        let Some(squad) = w.squads.of(self.id) else { return false };
        let (sim, me) = (w.sim, &w.sim.actors[self.id as usize]);
        squad.members.iter().filter_map(|m| sim.actors.get(*m as usize)).any(|mate| {
            let close = mate.alive && mate.mv.pos.distance(me.mv.pos) < SIDE_BY_SIDE * 1.8;
            let fired_on = mate.last_hit_by == Some(enemy) && sim.time - mate.last_hit_time < UNDER_FIRE * 3.0;
            close && (fired_on || squad.focus == Some(enemy) && trading_shots(mate, &sim.actors[enemy as usize], sim.time))
        })
    }

    /// Extra weight of an opponent when choosing whom to deal with.
    pub(crate) fn focus_bonus(&self, w: &World, enemy: ActorId) -> f32 {
        if w.squads.of(self.id).is_some_and(|s| s.focus == Some(enemy)) { 0.45 } else { 0.0 }
    }

    /// Mates beside me make me bolder, about as much as half a shield each.
    pub(crate) fn backing(&self, w: &World, a: &Actor) -> f32 {
        let Some(squad) = w.squads.of(self.id) else { return 0.0 };
        let mates = squad.members.iter().filter(|m| **m != self.id).filter_map(|m| w.sim.actors.get(*m as usize));
        let near = mates.filter(|m| m.stands() && m.mv.pos.distance(a.mv.pos) < SIDE_BY_SIDE).count();
        near.min(3) as f32 * 0.15
    }

    /// May I start or keep up a fight here that nobody forced on me?
    pub(crate) fn on_leash(&self, w: &World, a: &Actor) -> bool {
        self.led(w).is_none_or(|(_, lead)| !on_foot(lead) || lead.mv.pos.distance(a.mv.pos) < FIGHT_LEASH)
    }

    /// Loot that is ours to take: near the lead, not under a person's nose, not a present.
    pub(crate) fn may_take(&self, w: &World, at: Vec3) -> bool {
        if self.manners.given.is_some_and(|(p, until)| w.sim.time < until && p.distance(at) < 4.0) {
            return false;
        }
        // two on the way to the same thing run inside one another: the one with the lower number keeps it
        let mine = |s: &Squad| s.errands.iter().any(|(id, p)| *id == self.id && p.distance(at) < 0.5);
        let theirs = |s: &Squad| s.errands.iter().any(|(id, p)| *id != self.id && p.distance(at) < SAME_ERRAND && (*id < self.id || !mine(s)));
        if w.squads.of(self.id).is_some_and(theirs) {
            return false;
        }
        let Some((squad, lead)) = self.led(w) else { return true };
        let d = lead.mv.pos.distance(at);
        // while he runs, only what lies on our way to him
        let leash = if lead.mv.vel.length() > ON_HIS_WAY { LOOT_LEASH * 0.6 } else { LOOT_LEASH };
        !on_foot(lead) || d < leash && !(squad.person && d < 5.0)
    }

    /// Is a mate already working on this thing?
    pub(crate) fn taken(&self, w: &World, at: Vec3) -> bool {
        let Some(squad) = w.squads.of(self.id) else { return false };
        let others = squad.members.iter().filter(|m| **m != self.id).filter_map(|m| w.sim.actors.get(*m as usize));
        others.filter(|m| m.alive && m.selected == 0).any(|m| m.mv.pos.distance(at) < 4.0)
    }

    /// Where to go to stay with the lead and how much it matters, on the scale of `decide`.
    pub(crate) fn follow(&mut self, w: &World, a: &Actor) -> Option<(f32, Vec3)> {
        let (squad, lead) = self.led(w)?;
        let d = lead.mv.pos.distance(a.mv.pos);
        if !on_foot(lead) || d < SLACK {
            return None;
        }
        // a new place only when he has really moved on: every new place costs a new path
        let stale = |(_, was): &(Vec3, Vec3)| was.distance(lead.mv.pos) > (d * 0.25).clamp(3.0, 10.0);
        let join = self.manners.join.filter(|j| !stale(j)).unwrap_or_else(|| {
            let (turn, far) = PLACES[(self.rank(squad) as usize).saturating_sub(1) % PLACES.len()];
            let side = lead.mv.yaw + std::f32::consts::PI + turn;
            let ahead = lead.mv.vel.with_y(0.0) * remap(d, 10.0, 40.0, 0.6, 2.0);
            let spot = lead.mv.pos + ahead + yaw_dir(side) * far;
            (w.nav.nearest(&w.sim.phys, spot, 4.0).unwrap_or(lead.mv.pos), lead.mv.pos)
        });
        self.manners.join = Some(join);
        let spot = join.0;
        let hurry = if lead.mv.vel.length() > ON_HIS_WAY { 0.35 } else { 0.0 };
        Some((remap(d, SLACK, 22.0, 0.25, 1.0) + remap(d, 25.0, 40.0, 0.0, 0.8) + hurry, spot))
    }

    /// Who avoids somebody goes to the lead, not to the other end of the town.
    pub(crate) fn refuge(&self, w: &World) -> Option<Vec3> {
        let (squad, lead) = self.led(w).filter(|(_, lead)| on_foot(lead))?;
        let spot = lead.mv.pos + yaw_dir(self.rank(squad) * 2.1) * 4.0;
        Some(w.nav.nearest(&w.sim.phys, spot, 4.0).unwrap_or(lead.mv.pos))
    }

    /// Followers of a person wait longer for him before they run for the circle alone.
    pub(crate) fn patience(&self, w: &World) -> f32 {
        self.led(w).filter(|(squad, lead)| squad.person && on_foot(lead)).map_or(0.0, |_| 0.45)
    }

    /// The lead's place in the next circle, a few steps aside.
    pub(crate) fn team_zone(&self, w: &World) -> Option<Vec3> {
        let (squad, _) = self.led(w)?;
        let goal = squad.heading? + yaw_dir(self.rank(squad) * 2.1) * 4.0;
        w.nav.nearest(&w.sim.phys, goal, 4.0)
    }

    /// Jump right after a person, and land where he lands or where his marker is.
    pub(crate) fn drop_with(&self, w: &World) -> Option<(bool, Vec3)> {
        let (squad, lead) = self.led(w).filter(|(squad, _)| squad.person)?;
        let rank = self.rank(squad);
        let gone = lead.mv.mode != MoveMode::Transport;
        let base = match squad.wish {
            Some(p) if !on_foot(lead) => vec3(p.x, w.sim.phys.ground(p.x, p.y), p.y),
            _ if on_foot(lead) => lead.mv.pos,
            _ => lead.mv.pos + lead.mv.vel.with_y(0.0) * 2.0,
        };
        let away = lead.mv.pos.distance(w.sim.actors[self.id as usize].mv.pos);
        Some((gone && away > 12.0 + rank * 9.0, base + yaw_dir(rank * 2.1) * (4.0 + rank)))
    }

    /// Hand something over. Returns true while busy with it.
    pub(crate) fn give(&mut self, w: &World, paths: &mut PathService, a: &Actor, c: &mut Cmd) -> bool {
        let now = w.sim.time;
        if self.manners.gift.is_none() && now >= self.manners.next_gift {
            self.manners.next_gift = now + 1.0;
            self.manners.gift = self.think_of_present(w, a);
        }
        let Some(gift) = self.manners.gift else { return false };
        let taker = &w.sim.actors[gift.to as usize];
        let busy = now - a.last_hit_time < 5.0 || !taker.stands() || !on_foot(taker);
        if now > gift.until || busy || present(a, taker) != Some(gift.slot) {
            self.manners.gift = None;
            return false;
        }
        if taker.mv.pos.distance(a.mv.pos) > 3.2 {
            self.walk(w, paths, a, taker.mv.pos, 2.6, c);
            return true;
        }
        let (yaw, _) = dir_to_yaw_pitch(taker.mv.pos - a.mv.pos);
        c.look = Some((yaw, -0.3));
        c.dir = Vec2::ZERO;
        c.sprint = false;
        if a.selected != gift.slot || a.build_piece.is_some() {
            c.select = Some(gift.slot);
        } else if self.aim.off(yaw, -0.3) < 0.25 {
            c.drop = true;
            let at = a.mv.pos + yaw_dir(yaw) * 2.5;
            self.manners = Manners { gift: None, next_gift: now + GIFT_PAUSE, given: Some((at, now + 25.0)), ..self.manners };
        }
        true
    }

    fn think_of_present(&self, w: &World, a: &Actor) -> Option<Gift> {
        let squad = w.squads.of(self.id)?;
        let danger = self.senses.contacts.iter().any(|k| w.sim.time - k.known < 6.0 && k.pos.distance(a.mv.pos) < 60.0);
        if danger {
            return None;
        }
        // the lead first, then the others in order
        let order = std::iter::once(squad.lead).chain(squad.members.iter().copied().filter(|m| *m != squad.lead));
        order.filter(|m| *m != self.id).find_map(|to| {
            let taker = w.sim.actors.get(to as usize).filter(|t| t.stands() && on_foot(t))?;
            let near = taker.mv.pos.distance(a.mv.pos) < 16.0 && taker.mv.vel.length() < 4.0;
            let slot = present(a, taker).filter(|_| near)?;
            Some(Gift { slot, to, until: w.sim.time + 9.0 })
        })
    }

    /// The lead is under fire or healing in the open: step in front of him and put up a wall. True while busy with it.
    pub(crate) fn cover_lead(&mut self, w: &World, paths: &mut PathService, a: &Actor, c: &mut Cmd) -> bool {
        let now = w.sim.time;
        let Some((_, lead)) = self.led(w) else { return false };
        let d = lead.mv.pos.distance(a.mv.pos);
        if now < self.manners.next_wall || !on_foot(lead) || d > 13.0 || mats(a) < 2 || self.t.build < 0.2 {
            return false;
        }
        let Some(threat) = self.threat_to(w, lead) else { return false };
        let (from_him, from_me) = (threat.distance(lead.mv.pos), threat.distance(a.mv.pos));
        let (yaw, _) = dir_to_yaw_pitch(threat - lead.mv.pos);
        if from_him < 9.0 || from_me < 8.0 || walled(w.sim, lead, yaw).is_some() {
            return false;
        }
        let same_cell = pal_build::cell_of(a.mv.pos + Vec3::Y * 0.35) == pal_build::cell_of(lead.mv.pos + Vec3::Y * 0.35);
        if same_cell && a.mv.grounded {
            self.build.wall(yaw);
            self.manners.next_wall = now + lerp(6.0, 2.5, self.t.build);
            return self.build.tick(w.sim, a, &self.aim, self.t.build, c);
        }
        self.walk(w, paths, a, lead.mv.pos + yaw_dir(yaw) * 1.0, 0.8, c);
        true
    }

    /// Who endangers the lead right now, as far as I know.
    fn threat_to(&self, w: &World, lead: &Actor) -> Option<Vec3> {
        let now = w.sim.time;
        let healing = lead.action.kind == ActionKind::Consume;
        let known = |id: ActorId| self.senses.get(id).filter(|k| now - k.known < 5.0).map(|k| k.at(now));
        if now - lead.last_hit_time < UNDER_FIRE {
            return lead.last_hit_by.and_then(known);
        }
        let near = |k: &&Contact| now - k.known < 5.0 && k.pos.distance(lead.mv.pos) < 60.0;
        let closest = |a: &&Contact, b: &&Contact| a.pos.distance(lead.mv.pos).total_cmp(&b.pos.distance(lead.mv.pos));
        self.senses.contacts.iter().filter(near).min_by(closest).filter(|_| healing).map(|k| k.at(now))
    }
}

/// Walking, running, swimming: not flying in and not in a vehicle.
/// Where somebody has to go for this, if it is a thing only one can do.
fn errand_place(sim: &Sim, act: Act) -> Option<Vec3> {
    match act {
        Act::Harvest(o) => sim.world.objects.get(o as usize).map(|o| o.pos),
        Act::Loot(Thing::Chest(c)) => sim.chests.get(c as usize).map(|c| c.pos),
        Act::Loot(Thing::Pickup(p)) => sim.pickups.iter().find(|q| q.id == p).map(|q| q.pos),
        _ => None,
    }
}

fn on_foot(a: &Actor) -> bool {
    a.mv.mode == MoveMode::Ground
}
