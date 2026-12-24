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
    /// where the lead wants to be inside the next circle, when the lead is a bot
    pub heading: Option<Vec3>,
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
            if sim.tick % TALK_EVERY == 0 {
                squad.talk(sim, bots, &is_person);
                squad.choose_focus(sim, bots);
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
        let alive = |id: &ActorId| sim.actors.get(*id as usize).is_some_and(|a| a.alive);
        let living = self.members.iter().copied().filter(alive);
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
                    let sure = bot.senses.contacts.iter().filter(|k| k.aware >= 1.0 && k.told < k.known);
                    news.extend(sure.map(|k| Sighting { enemy: k.id, by: m, pos: k.pos, err: k.err, at: k.known, since: now }));
                }
                // a person tells by what happens to him: who hits him, and whom he hits
                None => news.extend(sim.actors.iter().filter(|o| o.alive && trading_shots(me, o, now)).map(|o| {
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
        let lead = w.sim.actors.get(squad.lead as usize).filter(|a| a.alive)?;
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
        let near = mates.filter(|m| m.alive && m.mv.pos.distance(a.mv.pos) < SIDE_BY_SIDE).count();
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
            let side = lead.mv.yaw + std::f32::consts::PI + (self.rank(squad) - 2.0) * 0.9;
            let ahead = lead.mv.vel.with_y(0.0) * remap(d, 10.0, 40.0, 0.6, 2.0);
            let spot = lead.mv.pos + ahead + yaw_dir(side) * 5.0;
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
        let busy = now - a.last_hit_time < 5.0 || !taker.alive || !on_foot(taker);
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
            let taker = w.sim.actors.get(to as usize).filter(|t| t.alive && on_foot(t))?;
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
fn on_foot(a: &Actor) -> bool {
    a.mv.mode == MoveMode::Ground
}
