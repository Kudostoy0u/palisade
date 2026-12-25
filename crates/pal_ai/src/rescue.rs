//! Knocked down (docs/ONLINE.md 11): who helps a mate up and when, what somebody on the ground does, and how opponents
//! treat him.
//!
//! The team chooses: [`Squad::choose_helpers`] sends the nearest one who may go, one per mate on the ground, and always
//! leaves somebody free to fight. The chosen bot looks at the place himself ([`Bot::on_rescue`]): nobody may see it, or
//! a wall must be possible. He breaks off as soon as somebody shoots at him. When a helper goes down as well,
//! the next one waits, and after the second nobody goes to that place any more, so a team does not queue up to be
//! shot. Every attempt has an end ([`LONGEST_ATTEMPT`]), and every bot a number of them ([`MOST_ATTEMPTS`]).
//!
//! Everything here hangs on `Actor::down`, which only exists with `Sim::downs`: in all other matches no function
//! draws a random number or changes anything.
use crate::{bot::*, build::snap, loot::mats, mates::Squad, nav::PathService, sense::*};
use pal_core::{interact::UseOwner, math::*, *};
use pal_sim::*;

/// Mates farther away than this are not fetched (metres).
const HELP_RANGE: f32 = 90.0;
/// Speed with detours that a helper counts on, to judge whether he can be there in time (metres per second).
const HELP_PACE: f32 = 3.5;
/// One attempt, way included, ends after this long (seconds).
pub const LONGEST_ATTEMPT: f32 = 26.0;
/// So often a bot tries to help the same mate during one time on the ground.
pub const MOST_ATTEMPTS: u32 = 3;
/// Nobody else goes for this long after a helper went down beside his mate (seconds).
const AFTER_LOSS: f32 = 10.0;
/// After so many helpers nobody goes to that place any more.
const MOST_LOSSES: u32 = 2;
/// A lost helper counts for every mate on the ground within this distance, himself included (metres).
const LOSS_RANGE: f32 = 30.0;
/// Nor for this long after one broke off on the way or beside him: no taking turns under fire (seconds).
const AFTER_CHANGE: f32 = 2.0;
/// Next look at a place that was watched, so that nobody set out (seconds).
const LOOK_AGAIN: f32 = 0.5;
/// Pause of a helper who was shot at, and of one who found the place watched (seconds).
const AFTER_FIRE: f32 = 4.0;
const AFTER_LOOK: f32 = 1.0;
/// An opponent counts as watching this long after he was last known, and longer once a helper was lost (seconds).
const WATCHING: f32 = 4.0;
const WATCHING_WARY: f32 = 10.0;
/// And from no farther than this (metres).
const WATCH_RANGE: f32 = 110.0;
/// Hit within this time means under fire (seconds).
const UNDER_FIRE: f32 = 1.2;
/// Whoever has less of the help left than this finishes it, even under fire (seconds).
const NEARLY_DONE: f32 = 1.0;
/// Closer than this to the mate a helper goes on although somebody sees him; farther away he deals with him first (metres).
const NEARLY_THERE: f32 = 16.0;
/// Closer than this a wall does not keep an opponent away (metres).
const WALL_FROM: f32 = 9.0;
/// Walls for one attempt, and the pause after each until it stands (seconds).
const MOST_WALLS: u32 = 3;
const WALL_PAUSE: f32 = 0.6;
/// The helper stops this far from the feet of the mate (metres; `REVIVE_REACH` is 1.5).
const BESIDE: f32 = 1.0;
/// Eyes of an opponent and chest of somebody who kneels (metres above the feet).
const EYE: f32 = 1.6;
const KNEELING: f32 = 0.9;
/// Middle of a body on the ground (metres above the feet).
const LYING_AT: f32 = 0.35;
/// Outside the circle only somebody with this much health helps, and only before this phase of the Squall.
const STORM_HEALTH: f32 = 60.0;
const STORM_PHASE: usize = 4;
/// Somebody on the ground looks for a hiding place this often (seconds), so far away (metres).
const CRAWL_PLAN: f32 = 1.5;
const CRAWL_REACH: [f32; 3] = [2.2, 4.5, 7.5];
const CRAWL_WAYS: usize = 8;
/// Two who are down lie at least this far apart (metres): nothing else keeps them out of each other.
const BODY_ROOM: f32 = 1.4;
/// Where the straight way to his mates is blocked, he tries these turns away from it (radians).
const CRAWL_ROUND: [f32; 7] = [0.0, 0.5, -0.5, 1.0, -1.0, 1.5, -1.5];
/// He lies still with a helper this near, and crawls to mates no farther than this (metres).
const LIE_STILL: f32 = 7.0;
const CRAWL_TO_MATE: f32 = 45.0;
/// Only within this distance somebody on the ground is finished (metres), by the bold ones, with nobody else about
/// (within so many metres) for this long (seconds).
const FINISH_RANGE: f32 = 24.0;
const FINISH_AGGRO: f32 = 0.35;
const NOBODY_ELSE: f32 = 3.0;
const ELSE_RANGE: f32 = 60.0;
/// Longer than this nobody tries (seconds).
const FINISH_SECS: f32 = 6.0;

/// A mate on the ground, as the team sees him.
#[derive(Clone, Copy, Debug)]
pub struct Rescue {
    pub mate: ActorId,
    /// the bot that is to help him
    pub helper: Option<ActorId>,
    /// since when he has been chosen (sim time, seconds)
    pub since: f32,
    /// he has set out, not only looked at the place
    pub begun: bool,
    /// helpers who went down while they were at it
    pub lost: u32,
    /// nobody goes before (sim time, seconds)
    pub not_before: f32,
}

/// What a bot remembers about helping, crawling and finishing.
#[derive(Clone, Copy, Debug, Default)]
pub struct RescueMemory {
    /// whom I am helping right now, the way there included
    pub mate: Option<ActorId>,
    /// no help before (sim time, seconds)
    not_before: f32,
    /// for whom I tried last and how often, reset when he is somebody else or went down again
    tried: Option<(ActorId, u32, u32)>,
    walls: u32,
    /// no other wall before (sim time, seconds)
    next_wall: f32,
    /// on the ground: where to, and when to think again (sim time, seconds)
    crawl: Option<Vec3>,
    next_crawl: f32,
}

/// How the place of a mate looks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    Unseen,
    /// somebody sees it from this direction (yaw, radians), a wall would hide it
    NeedsWall(f32),
    Watched,
}

/// Seconds until somebody on the ground is out by himself.
fn time_left(a: &Actor) -> f32 {
    let time = (a.downs.max(1) as usize - 1).min(BLEED_SECS.len() - 1);
    a.down.map_or(0.0, |d| d.left / LAST_STRENGTH * BLEED_SECS[time])
}

fn on_the_ground(sim: &Sim, id: ActorId) -> bool {
    sim.actors.get(id as usize).is_some_and(|a| a.alive && a.down.is_some())
}

/// He is in the storm, and it is no place to spend six seconds in.
fn lost_to_the_storm(sim: &Sim, helper: &Actor, mate: Vec3) -> bool {
    let storm = &sim.storm;
    let outside = storm.active && xz(mate).distance(storm.center) > storm.radius - 1.0;
    outside && (helper.health < STORM_HEALTH || storm.phase as usize >= STORM_PHASE)
}

impl Squad {
    /// Who helps whom. Called with the news, a few times a second.
    pub(crate) fn choose_helpers(&mut self, sim: &Sim, bots: &[Option<Bot>]) {
        if !sim.downs {
            return;
        }
        self.note_who_is_down(sim);
        let now = sim.time;
        // who is being helped keeps his helper; then people first, then whoever has the least time
        let is_bot = |id: ActorId| bots.get(id as usize).is_some_and(|b| b.is_some());
        let left = |id: ActorId| sim.actors.get(id as usize).map_or(0.0, time_left);
        self.rescues.sort_by(|a, b| {
            let first = |r: &Rescue| (r.helper.is_none(), is_bot(r.mate));
            first(a).cmp(&first(b)).then(left(a.mate).total_cmp(&left(b.mate))).then(a.mate.cmp(&b.mate))
        });
        let standing = self.members.iter().filter(|m| sim.actors.get(**m as usize).is_some_and(|a| a.stands())).count();
        let most = standing.saturating_sub(1).max(1);
        let mut busy: Vec<ActorId> = vec![];
        for k in 0..self.rescues.len() {
            let was = self.rescues[k];
            let may_go = busy.len() < most && now >= was.not_before && was.lost < MOST_LOSSES;
            let chosen = if may_go { self.helper_for(sim, bots, &was, &busy) } else { None };
            if was.helper.is_some() && chosen != was.helper {
                let pause = if was.begun { AFTER_CHANGE } else { LOOK_AGAIN };
                self.rescues[k] = Rescue { helper: None, begun: false, not_before: now + pause, ..was };
                continue;
            }
            busy.extend(chosen);
            let since = if chosen == was.helper { was.since } else { now };
            let on_it = |h: ActorId| bots.get(h as usize).and_then(|b| b.as_ref()).is_some_and(|b| b.rescue.mate == Some(was.mate));
            let begun = chosen == was.helper && was.begun || chosen.is_some_and(on_it);
            self.rescues[k] = Rescue { helper: chosen, since, begun, ..was };
        }
    }

    /// Keeps `rescues` in step with who is on the ground, and warns the others off a place that has cost a helper.
    fn note_who_is_down(&mut self, sim: &Sim) {
        let now = sim.time;
        let place = |id: ActorId| sim.actors.get(id as usize).map_or(Vec3::ZERO, |a| a.mv.pos);
        let fell = |id: &ActorId| sim.actors.get(*id as usize).is_none_or(|a| !a.stands());
        let mut losses: Vec<Vec3> = vec![];
        for r in &mut self.rescues {
            if let Some(helper) = r.helper.filter(fell) {
                losses.push(place(helper));
                r.helper = None;
            }
        }
        for &mate in self.members.iter().filter(|m| on_the_ground(sim, **m)) {
            if self.rescues.iter().any(|r| r.mate == mate) {
                continue;
            }
            // who falls at a place that has cost helpers already is no reason to go there again
            let near = self.rescues.iter().filter(|r| place(r.mate).distance(place(mate)) < LOSS_RANGE);
            let (lost, not_before) = near.fold((0, now), |(lost, at), r| (lost.max(r.lost), r.not_before.max(at)));
            self.rescues.push(Rescue { mate, helper: None, since: now, begun: false, lost, not_before });
        }
        self.rescues.retain(|r| on_the_ground(sim, r.mate));
        for at in losses {
            for r in self.rescues.iter_mut().filter(|r| place(r.mate).distance(at) < LOSS_RANGE) {
                (r.lost, r.not_before) = (r.lost + 1, now + AFTER_LOSS);
            }
        }
    }

    /// The nearest bot that may go; the one who is on his way stays chosen. Nobody when a person sees to it already.
    fn helper_for(&self, sim: &Sim, bots: &[Option<Bot>], rescue: &Rescue, busy: &[ActorId]) -> Option<ActorId> {
        let mate = sim.actors.get(rescue.mate as usize)?;
        let by_person = |id: &ActorId| bots.get(*id as usize).is_some_and(|b| b.is_none()) && sim.reviving(*id) == Some(rescue.mate);
        if self.members.iter().any(by_person) {
            return None;
        }
        let may = |id: &ActorId| -> Option<(f32, ActorId)> {
            let a = sim.actors.get(*id as usize).filter(|a| a.stands() && a.mv.mode == MoveMode::Ground)?;
            let bot = bots.get(*id as usize)?.as_ref()?;
            let d = a.mv.pos.distance(mate.mv.pos);
            let in_time = sim.reviving(*id) == Some(mate.id) || d / HELP_PACE < time_left(mate);
            let willing = bot.rescue.may_try(mate, sim.time) && !lost_to_the_storm(sim, a, mate.mv.pos);
            (d < HELP_RANGE && in_time && willing && !busy.contains(id)).then_some((d, *id))
        };
        if let Some(h) = rescue.helper.filter(|h| may(h).is_some()) {
            return Some(h);
        }
        self.members.iter().filter_map(may).min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1))).map(|b| b.1)
    }
}

impl crate::AiDirector {
    /// The bot who is running to this player on the ground, or already kneels beside him: "NAME is coming". None as soon
    /// as he gives up, and for people: what a person has in mind is not known.
    pub fn coming_to(&self, down: ActorId) -> Option<ActorId> {
        let rescue = self.squads().of(down)?.rescues.iter().find(|r| r.mate == down)?;
        rescue.helper.filter(|h| self.bot(*h).is_some_and(|b| b.rescue.mate == Some(down)))
    }
}

impl RescueMemory {
    fn may_try(&self, mate: &Actor, now: f32) -> bool {
        let tries = self.tried.filter(|t| t.0 == mate.id && t.1 == mate.downs).map_or(0, |t| t.2);
        now >= self.not_before && (tries < MOST_ATTEMPTS || self.mate == Some(mate.id))
    }

    fn begin(&mut self, mate: &Actor) {
        let tries = self.tried.filter(|t| t.0 == mate.id && t.1 == mate.downs).map_or(0, |t| t.2);
        *self = RescueMemory { mate: Some(mate.id), tried: Some((mate.id, mate.downs, tries + 1)), walls: 0, ..*self };
    }
}

// ------------------------------------------------------------------------------------------------ helping
impl Bot {
    /// Decides whether this bot is to help a mate now. True: he does, and nothing else is decided.
    pub(crate) fn on_rescue(&mut self, w: &World, paths: &mut PathService, a: &Actor) -> bool {
        if !w.sim.downs {
            return false;
        }
        let Some((mate, lost, since)) = self.my_rescue(w) else {
            self.end_rescue(w, paths, 0.0);
            return false;
        };
        let now = w.sim.time;
        let done = a.helps.map_or(0.0, |h| h.t);
        if done > REVIVE_SECS - NEARLY_DONE {
            return true;
        }
        if now - since > LONGEST_ATTEMPT {
            self.end_rescue(w, paths, AFTER_FIRE * 2.0);
            return false;
        }
        let covered = self.build.busy();
        if now - self.hit_at < UNDER_FIRE && !covered {
            self.end_rescue(w, paths, AFTER_FIRE);
            return false;
        }
        match self.place_of(w, a, mate, lost) {
            Place::Watched => {
                self.end_rescue(w, paths, AFTER_LOOK);
                false
            }
            _ => {
                if self.rescue.mate != Some(mate.id) {
                    self.rescue.begin(mate);
                    self.become_(Act::Hold, paths);
                    self.travel.stop(self.id, paths);
                    self.build.cancel();
                    (self.fight.target, self.cover) = (None, None);
                }
                true
            }
        }
    }

    /// The mate the team sends me to, how many helpers he has cost, and since when I am on my way.
    fn my_rescue<'a>(&self, w: &World<'a>) -> Option<(&'a Actor, u32, f32)> {
        let rescue = w.squads.of(self.id)?.rescues.iter().find(|r| r.helper == Some(self.id))?;
        let mate = w.sim.actors.get(rescue.mate as usize).filter(|m| m.alive && m.down.is_some())?;
        Some((mate, rescue.lost, rescue.since))
    }

    fn end_rescue(&mut self, w: &World, paths: &mut PathService, pause: f32) {
        let now = w.sim.time;
        self.rescue.not_before = self.rescue.not_before.max(now + pause);
        if self.rescue.mate.take().is_some() {
            self.travel.stop(self.id, paths);
            self.build.cancel();
            self.plan_again();
        }
    }

    /// Who sees the place, as far as I know?
    fn place_of(&self, w: &World, a: &Actor, mate: &Actor, lost: u32) -> Place {
        let (sim, now) = (w.sim, w.sim.time);
        let watching = if lost > 0 { WATCHING_WARY } else { WATCHING };
        let place = mate.mv.pos + Vec3::Y * KNEELING;
        let way = a.mv.pos.distance(mate.mv.pos);
        let mut from: Option<(f32, f32)> = None;
        for k in self.senses.contacts.iter().filter(|k| !k.down && k.aware >= 1.0 && now - k.known < watching) {
            let eye = k.at(now) + Vec3::Y * EYE;
            let d = eye.distance(place);
            if d > WATCH_RANGE {
                continue;
            }
            if k.visible && way > NEARLY_THERE {
                return Place::Watched;
            }
            let sees = sim.phys.line_clear(eye, place, |_| false) && w.veil(eye, place) < VEIL;
            if !sees {
                continue;
            }
            let (yaw, _) = dir_to_yaw_pitch(eye - place);
            let same_side = from.is_none_or(|(first, _)| wrap_angle(snap(first) - snap(yaw)).abs() < 0.1);
            if d < WALL_FROM || lost > 0 || !same_side {
                return Place::Watched;
            }
            from = Some(from.unwrap_or((yaw, d)));
        }
        let can_build = sim.mode().build && mats(a) >= 1 && self.rescue.walls < MOST_WALLS;
        match from {
            None => Place::Unseen,
            Some((yaw, _)) if can_build => Place::NeedsWall(yaw),
            Some(_) => Place::Watched,
        }
    }

    /// Goes to the mate, puts up the wall he needs and helps him up.
    pub(crate) fn help_up(&mut self, w: &World, paths: &mut PathService, a: &Actor, c: &mut Cmd) {
        let Some((mate, lost, _)) = self.my_rescue(w) else { return };
        if self.build.tick(w.sim, a, &self.aim, self.t.build, c) {
            return;
        }
        let now = w.sim.time;
        if a.helps.is_some() {
            c.use_held = true;
            self.look_out(w, a, c);
            return;
        }
        let d = xz(mate.mv.pos - a.mv.pos).length();
        if d > REVIVE_REACH * 0.9 && !self.walk(w, paths, a, mate.mv.pos, BESIDE, c) {
            self.build.cancel(); // no ramps on the way to him
            return;
        }
        c.dir = Vec2::ZERO;
        c.sprint = false;
        let place = if now >= self.rescue.next_wall { self.place_of(w, a, mate, lost) } else { Place::Unseen };
        if let Place::NeedsWall(yaw) = place {
            self.rescue.walls += 1;
            self.rescue.next_wall = now + WALL_PAUSE;
            self.build.wall(yaw);
            self.build.tick(w.sim, a, &self.aim, self.t.build, c);
            return;
        }
        let at = mate.mv.pos + Vec3::Y * LYING_AT;
        c.look = Some(dir_to_yaw_pitch(at - a.mv.eye()));
        let offered = matches!(a.interact, Some(Interact::Other(t)) if t.owner == UseOwner::Sim && t.id == mate.id);
        c.use_held = offered;
        if !offered && d > BESIDE {
            c.dir = xz(mate.mv.pos - a.mv.pos).normalize_or_zero() * 0.5;
        }
    }

    /// Helping needs only the hands: the eyes stay on where trouble may come from.
    fn look_out(&mut self, w: &World, a: &Actor, c: &mut Cmd) {
        let now = w.sim.time;
        let known = self.senses.contacts.iter().filter(|k| !k.down).max_by(|x, y| x.known.total_cmp(&y.known));
        match known {
            Some(k) => {
                let (yaw, _) = dir_to_yaw_pitch(k.at(now) - a.mv.pos);
                c.look = Some((yaw, -0.05));
            }
            None => self.look_around(a, now, c, 1.8),
        }
    }
}

// ------------------------------------------------------------------------------------------------ on the ground
impl Bot {
    /// What a bot does that is down: out of sight if somebody is near, else towards his mates; still when one is close.
    pub(crate) fn crawl(&mut self, w: &World, a: &Actor, c: &mut Cmd) {
        let now = w.sim.time;
        if a.down.is_some_and(|d| d.helped > 0.0) {
            return;
        }
        let goal = self.rescue.crawl;
        if now >= self.rescue.next_crawl || goal.is_some_and(|p| xz(p - a.mv.pos).length() < 0.4) {
            self.rescue.next_crawl = now + CRAWL_PLAN;
            self.rescue.crawl = self.crawl_goal(w, a);
        }
        let Some(goal) = self.rescue.crawl else { return };
        let to = xz(goal - a.mv.pos);
        if to.length() > 0.4 {
            c.dir = to.normalize_or_zero();
            c.look = Some((dir_to_yaw_pitch(vec3(to.x, 0.0, to.y)).0, 0.0));
        }
    }

    fn crawl_goal(&self, w: &World, a: &Actor) -> Option<Vec3> {
        let now = w.sim.time;
        let near = |k: &&Contact| !k.down && now - k.known < WATCHING_WARY && k.pos.distance(a.mv.pos) < WATCH_RANGE;
        let eyes: Vec<Vec3> = self.senses.contacts.iter().filter(near).map(|k| k.at(now) + Vec3::Y * EYE).collect();
        let hidden = |p: Vec3, height: f32| eyes.iter().all(|e| !w.sim.phys.line_clear(*e, p + Vec3::Y * height, |_| false));
        if !eyes.is_empty() {
            // best where a helper can kneel unseen, else at least out of sight himself
            if hidden(a.mv.pos, KNEELING) && nobody_lies_at(w, a, a.mv.pos) {
                return None;
            }
            let for_two = place_to_crawl(w, a, &|p| hidden(p, KNEELING));
            if for_two.is_some() || hidden(a.mv.pos, LYING_AT) && nobody_lies_at(w, a, a.mv.pos) {
                return for_two;
            }
            return place_to_crawl(w, a, &|p| hidden(p, LYING_AT)).or_else(|| self.towards_mates(w, a));
        }
        self.towards_mates(w, a)
    }

    fn towards_mates(&self, w: &World, a: &Actor) -> Option<Vec3> {
        let squad = w.squads.of(self.id)?;
        let standing = squad.members.iter().filter_map(|m| w.sim.actors.get(*m as usize)).filter(|m| m.stands());
        let distance = |m: &Actor| m.mv.pos.distance(a.mv.pos);
        let mate = standing.min_by(|x, y| distance(x).total_cmp(&distance(y)))?;
        if !(LIE_STILL..CRAWL_TO_MATE).contains(&distance(mate)) {
            return None;
        }
        let (yaw, _) = dir_to_yaw_pitch(mate.mv.pos - a.mv.pos);
        CRAWL_ROUND.into_iter().find_map(|turn| within_a_crawl(w, a, yaw_dir(yaw + turn) * CRAWL_REACH[0]))
    }
}

/// The nearest place around him that he can crawl to in a straight line and that is `good`.
fn place_to_crawl(w: &World, a: &Actor, good: &dyn Fn(Vec3) -> bool) -> Option<Vec3> {
    let turn = std::f32::consts::TAU / CRAWL_WAYS as f32;
    let all = CRAWL_REACH.into_iter().flat_map(|r| (0..CRAWL_WAYS).map(move |k| yaw_dir(a.mv.yaw + k as f32 * turn) * r));
    all.filter_map(|step| within_a_crawl(w, a, step)).find(|p| good(*p))
}

/// The place `step` away from him, if the straight way there is free.
fn within_a_crawl(w: &World, a: &Actor, step: Vec3) -> Option<Vec3> {
    let p = w.nav.nearest(&w.sim.phys, a.mv.pos + step, 0.8)?;
    (nobody_lies_at(w, a, p) && w.nav.line_walk(&w.sim.phys, a.mv.pos, p)).then_some(p)
}

fn nobody_lies_at(w: &World, a: &Actor, place: Vec3) -> bool {
    !w.sim.actors.iter().any(|o| o.id != a.id && o.alive && o.down.is_some() && o.mv.pos.distance(place) < BODY_ROOM)
}

// ------------------------------------------------------------------------------------------------ opponents
impl Bot {
    /// Somebody who lies there and is worth a few shots: close, in sight, nobody else about, and nobody of my team is nearer.
    pub(crate) fn to_finish(&self, w: &World, a: &Actor) -> Option<ActorId> {
        let now = w.sim.time;
        if !w.sim.downs || self.t.aggro < FINISH_AGGRO || now - self.hit_at < NOBODY_ELSE {
            return None;
        }
        let other = |k: &Contact| !k.down && now - k.known < NOBODY_ELSE && k.pos.distance(a.mv.pos) < ELSE_RANGE;
        if self.senses.contacts.iter().any(other) {
            return None;
        }
        let d = |k: &Contact| k.pos.distance(a.mv.pos);
        let tired = |k: &Contact| self.act == Act::Fight(k.id) && self.act_t > FINISH_SECS || self.banned(Act::Fight(k.id));
        let lying = self.senses.contacts.iter().filter(|k| k.down && k.visible && d(k) < FINISH_RANGE && !tired(k));
        let nearest = lying.min_by(|x, y| d(x).total_cmp(&d(y)))?;
        let mates = w.squads.of(self.id).map_or(&[][..], |s| &s.members);
        let nearer = |m: &Actor| m.id != self.id && m.stands() && (m.mv.pos.distance(nearest.pos), m.id) < (d(nearest), self.id);
        let left_to_me = !mates.iter().filter_map(|m| w.sim.actors.get(*m as usize)).any(nearer);
        left_to_me.then_some(nearest.id)
    }

    /// Finishing somebody has taken too long: leave him.
    pub(crate) fn leave_him(&mut self, w: &World) {
        if let Act::Fight(id) = self.act {
            if self.act_t > FINISH_SECS && self.senses.get(id).is_some_and(|k| k.down) {
                self.ban(Act::Fight(id), w.sim.time + 30.0);
            }
        }
    }
}
