//! Fighting without building: what a bot does where a match with building has a wall.
//!
//! Under fire with the buffer gone it runs behind something solid, reloads and heals there, never stands on one
//! spot for long, and comes out again once the buffer is back. Start reading at [`Bot::take_cover`]. With building it
//! returns on its first line. What keeps bots from standing still or changing their mind all the time counts in both
//! modes: `keep_moving`, `committed` and `place_to_wait`.
//!
//! Cover means solid, [`HIGH`] m high and twice [`HALF_WIDTH`] m wide as the shooter sees it: the lines from his
//! eye to both sides of the body end before they get there. A single trunk is too narrow for that.
//!
//! Where a bot builds otherwise: the wall after a hit is `take_cover`; the box to heal in and the wall behind somebody
//! who flees are `find_shelter`, through `Bot::find_cover`; the ramp out of a dead end is `another_way`; wood is
//! not chopped at all; pushes over ramps are runs with a full buffer. A mate under fire gets no wall in front of
//! him: the others shoot at whoever shoots at him, as they do anyway (`Bot::loyal`).
use crate::{bot::*, build::boxed, loot::*, nav::PathService, sense::Contact};
use pal_core::{math::*, phys::Owner, *};
use pal_sim::*;
use std::f32::consts::{PI, TAU};

/// Cover hides a body up to here (metres above the feet); whoever stands behind it has to crouch.
pub const HIGH: f32 = 1.2;
/// Half of what cover has to be wide (metres).
pub const HALF_WIDTH: f32 = 0.5;
/// Under fire cover is looked for this far away (metres).
pub const REACH: f32 = 20.0;
/// Eyes of somebody standing (metres above the feet).
const EYE: f32 = 1.6;
/// Closer than this nobody runs for cover: he fights (metres).
const TOO_CLOSE: f32 = 7.0;
/// The buffer counts as spent below this share, and as back above that one.
const SPENT: f32 = 0.2;
const BACK: f32 = 0.8;
/// Directions in which things to hide behind are looked for.
const LOOKS: usize = 14;
/// So far behind the front of a thing a body fits (metres): thin walls, cars, rocks and containers.
const BEHIND: [f32; 3] = [1.1, 2.8, 4.8];
/// At most this many places are examined in one search.
const MOST_TRIED: usize = 12;
/// Pause between two searches (seconds).
const SEARCH_PAUSE: f32 = 0.6;
/// A thing that falls after fewer points of damage is poor cover: worth a detour of so many metres.
const FLIMSY: f32 = 130.0;
const FLIMSY_DETOUR: f32 = 5.0;
/// Going round something costs as much as so many metres more.
const ROUNDABOUT: f32 = 6.0;
/// A different place is at least so far from the present one (metres).
const OTHER_PLACE: f32 = 3.0;
/// A step to the side is at least so long: whoever watches the old spot does not see him (metres).
const LEAST_STEP: f32 = 2.6;
/// Nobody shoots or waits longer than this on one spot (seconds), and what one spot is (metres).
const LONGEST_STAY: f32 = 4.0;
const ONE_SPOT: f32 = 1.4;
/// Who has decided to run does so for this long (seconds).
const COMMITTED: f32 = 2.5;
/// Nowhere else to go: out of there, and no cover for so long (seconds).
const PINNED_PAUSE: f32 = 3.0;
/// Giving up on a place that was not reached by then (seconds).
const LONGEST_RUN: f32 = 6.0;
/// With so much health and shield nobody stops to heal in the middle of a fight.
const WELL_ENOUGH: f32 = 150.0;
/// How much waiting for the buffer is worth when nobody is in sight (compare `Bot::decide`).
pub(crate) const WAIT_WORTH: f32 = 0.7;

/// What a bot remembers about cover. The place itself is `Bot::cover`, which the others see as taken.
#[derive(Clone, Copy, Debug, Default)]
pub struct Shelter {
    /// no new search before (sim time, seconds)
    next_search: f32,
    /// when it got to the present place
    arrived: Option<f32>,
    /// when it got behind cover at all, over all changes of place
    since: Option<f32>,
    /// time to change the place, and how often that failed in a row
    shift_at: f32,
    pinned: u32,
    /// the spot it is on, since when, and the step away from it
    spot: Vec3,
    spot_since: f32,
    aside: Option<(Vec3, f32)>,
    /// a dead end was given up; no second time before
    rerouted: f32,
    /// where he is and since when, for whatever reason (sim time), and the way out of there with its end
    stay: (Vec3, f32),
    out: Option<(Vec3, f32)>,
    /// tries to get off that spot so far
    tries: u32,
    /// last time he was running from somebody (sim time)
    fled: f32,
    /// a place with loot he could not get at, and until when he leaves everything there alone
    pub barren: Option<(Vec3, f32)>,
    /// until then he does not go where his team goes (sim time)
    pub own_way: f32,
}

/// Is somebody crouching at `feet` behind cover from `eye`?
pub fn hidden(sim: &Sim, eye: Vec3, feet: Vec3) -> bool {
    let side = xz(feet - eye).normalize_or(Vec2::X).perp() * HALF_WIDTH;
    let side = vec3(side.x, 0.0, side.y);
    [side, -side].into_iter().all(|s| !sim.phys.line_clear(eye, feet + s + Vec3::Y * HIGH, |_| false))
}

/// Healing, opening or swinging the pickaxe: reasons to stay on a spot.
fn at_work(a: &Actor) -> bool {
    matches!(a.action.kind, ActionKind::Consume | ActionKind::Open | ActionKind::Swing)
}

/// So long after running from somebody he does not turn back for the next glimpse of him (seconds).
const AFTERMATH: f32 = 6.0;

/// Who has been on one spot for so long (seconds), whatever for, first walks to a place this far away (metres).
const STANDSTILL: f32 = 8.0;
const FRESH_AIR: (f32, f32) = (9.0, 22.0);
/// So long he tries to get there (seconds); every second try goes straight there, whatever the map says.
const WALK_OFF: f32 = 4.0;
const PUSH_OFF: f32 = 2.0;

/// Loot this close to a thing that could not be reached is out of reach as well (metres).
pub const BARREN: f32 = 4.0;

/// Who cannot get to the place his team is heading for picks one of his own for this long (seconds).
const OWN_WAY: f32 = 20.0;

/// Will this fall to a few shots?
fn flimsy(sim: &Sim, thing: Owner) -> bool {
    match thing {
        Owner::Object(i) => sim.objects.get(i as usize).is_none_or(|o| o.hp < FLIMSY),
        _ => false,
    }
}

impl Bot {
    /// The buffer is not back yet: not the moment to start something. Never true with building.
    pub(crate) fn recovering(&self, w: &World) -> bool {
        w.sim.buffer(self.id).is_some_and(|(left, full)| left < full * BACK)
    }

    /// In a fight: run behind cover, wait there, come out again. True while busy with it.
    pub(crate) fn take_cover(&mut self, w: &World, paths: &mut PathService, a: &Actor, id: ActorId, c: &mut Cmd) -> bool {
        if w.sim.mode().build {
            return false;
        }
        let now = w.sim.time;
        let Some(k) = self.senses.get(id).copied() else { return false };
        if self.cover.is_none() && !(now >= self.shelter.next_search && self.wants_cover(w, a, &k) && self.choose_shelter(w, a, &k, 0.0)) {
            return false;
        }
        if self.may_come_out(w, a, &k) {
            self.leave_cover(now + SEARCH_PAUSE);
            return false;
        }
        self.stay_covered(w, paths, a, &k, c);
        true
    }

    /// Running away: behind cover and from there to the next, as long as he is a danger. False when there is none
    /// to be had, then `Bot::flee` just runs.
    pub(crate) fn lie_low(&mut self, w: &World, paths: &mut PathService, a: &Actor, id: ActorId, c: &mut Cmd) -> bool {
        if w.sim.mode().build {
            return false;
        }
        let Some(k) = self.senses.get(id).copied() else { return false };
        if self.cover.is_none() {
            self.leave_cover(0.0);
            let may = w.sim.time >= self.shelter.next_search;
            if !(may && self.choose_shelter(w, a, &k, 0.0)) {
                return false;
            }
        }
        self.stay_covered(w, paths, a, &k, c);
        true
    }

    /// No cover any more, and no search before `next_search` (sim time) at the earliest.
    fn leave_cover(&mut self, next_search: f32) {
        self.cover = None;
        let next_search = next_search.max(self.shelter.next_search);
        self.shelter = Shelter { next_search, arrived: None, since: None, pinned: 0, ..self.shelter };
    }

    /// He is nearly out: finish it.
    fn finishing(&self, k: &Contact) -> bool {
        k.visible && k.dealt > lerp(70.0, 150.0, self.t.skill)
    }

    fn wants_cover(&self, w: &World, a: &Actor, k: &Contact) -> bool {
        let since_hit = w.sim.time - self.hit_at;
        let close = k.at(w.sim.time).distance(a.mv.pos) < TOO_CLOSE;
        if close || since_hit < self.t.react || since_hit > 2.5 || self.finishing(k) || self.urgency(w, a.mv.pos) >= 2.0 {
            return false;
        }
        let spent = w.sim.buffer(self.id).is_some_and(|(left, full)| left <= full * SPENT);
        spent || a.reloading() && k.visible
    }

    fn choose_shelter(&mut self, w: &World, a: &Actor, k: &Contact, least: f32) -> bool {
        let now = w.sim.time;
        self.shelter.next_search = now + SEARCH_PAUSE;
        self.note_spot(a.mv.pos, now);
        let least = if now - self.shelter.spot_since > LONGEST_STAY * 0.5 { OTHER_PLACE } else { least };
        self.shelter.arrived = None;
        self.cover = self.find_shelter(w, a, k.at(now) + Vec3::Y * EYE, REACH, least).map(|p| (p, now + LONGEST_RUN));
        self.cover.is_some()
    }

    fn may_come_out(&self, w: &World, a: &Actor, k: &Contact) -> bool {
        let now = w.sim.time;
        let close = k.visible && k.at(now).distance(a.mv.pos) < TOO_CLOSE;
        // the refill takes 11 s from the last hit; the bold do not wait for all of it
        let patience = lerp(13.0, 8.0, self.t.aggro);
        let waited = self.shelter.since.is_some_and(|since| now - since > patience);
        let back = !self.recovering(w) && now - self.hit_at > 1.0 && !a.reloading();
        back || close || waited || self.finishing(k) || self.urgency(w, a.mv.pos) >= 2.0
    }

    /// On the way to the chosen place, or behind it.
    fn stay_covered(&mut self, w: &World, paths: &mut PathService, a: &Actor, k: &Contact, c: &mut Cmd) {
        let now = w.sim.time;
        let Some((spot, until)) = self.cover else { return };
        let Some(arrived) = self.shelter.arrived else {
            if self.walk(w, paths, a, spot, 0.7, c) {
                self.shelter.arrived = Some(now);
                self.shelter.since = self.shelter.since.or(Some(now));
                self.shelter.shift_at = now + self.rng.range(1.2, 2.6);
            } else if now > until {
                self.leave_cover(now + SEARCH_PAUSE);
            }
            return;
        };
        let found_out = self.hit_at > arrived + 0.2 || k.visible && now - k.since > 0.6;
        if found_out {
            // from here he can hit me: another place at once, or back to shooting
            if !self.choose_shelter(w, a, k, OTHER_PLACE) {
                self.leave_cover(now + SEARCH_PAUSE);
            }
            return;
        }
        if a.health + a.shield < WELL_ENOUGH && best_heal(a, true).is_some() {
            self.become_(Act::Heal, paths);
            return;
        }
        let eye = k.at(now) + Vec3::Y * EYE;
        let (yaw, _) = dir_to_yaw_pitch(eye - a.mv.eye());
        c.look = Some((yaw, 0.0));
        c.crouch = w.sim.phys.line_clear(eye, a.mv.pos + Vec3::Y * EYE, |_| false);
        self.tidy(a, c);
        if now > self.shelter.shift_at {
            self.shift(w, a, eye);
        }
    }

    /// A few steps to the side behind the same cover, else a different one: nobody waits on one spot.
    fn shift(&mut self, w: &World, a: &Actor, eye: Vec3) {
        let now = w.sim.time;
        let place = self.sidestep(w, a, eye).or_else(|| self.find_shelter(w, a, eye, REACH, OTHER_PLACE));
        if let Some(p) = place {
            self.cover = Some((p, now + LONGEST_RUN));
            (self.shelter.arrived, self.shelter.pinned) = (None, 0);
            return;
        }
        self.shelter.shift_at = now + 0.8;
        self.shelter.pinned += 1;
        if self.shelter.pinned > 1 {
            self.leave_cover(now + PINNED_PAUSE);
        }
    }

    /// A place 2 to 5 m to the side that is hidden from `eye`.
    fn sidestep(&mut self, w: &World, a: &Actor, eye: Vec3) -> Option<Vec3> {
        let across = xz(a.mv.pos - eye).normalize_or(Vec2::X).perp();
        let first = if self.rng.chance(0.5) { 1.0 } else { -1.0 };
        let wide = self.rng.range(LEAST_STEP, 4.5);
        [(first, 0.0), (-first, 0.0), (first, 1.6), (-first, 1.6)].into_iter().find_map(|(side, back)| {
            let step = across * side * wide + across.perp() * -back;
            let near = w.nav.nearest(&w.sim.phys, a.mv.pos + vec3(step.x, 0.0, step.y), 0.8)?;
            let fits = near.distance(a.mv.pos) >= LEAST_STEP && hidden(w.sim, eye, near) && w.nav.line_walk(&w.sim.phys, a.mv.pos, near);
            fits.then_some(near)
        })
    }

    /// The nearest place behind cover from `eye`, `least` to `reach` metres away. None with building.
    pub(crate) fn find_shelter(&mut self, w: &World, a: &Actor, eye: Vec3, reach: f32, least: f32) -> Option<Vec3> {
        if w.sim.mode().build {
            return None;
        }
        let mut places = self.places_behind_things(w, a.mv.pos, eye, reach);
        places.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut round = None;
        for (cost, p) in places.into_iter().take(MOST_TRIED) {
            if round.is_some_and(|(least, _)| cost > least) {
                break;
            }
            let Some(p) = w.nav.nearest(&w.sim.phys, p, 1.2).filter(|p| p.distance(a.mv.pos) >= least && !self.in_the_way(w, *p) && self.is_free(w, *p) && hidden(w.sim, eye, *p)) else { continue };
            if w.nav.line_walk(&w.sim.phys, a.mv.pos, p) {
                return Some(p);
            }
            round = round.or(Some((cost + ROUNDABOUT, p)));
        }
        round.map(|(_, p)| p)
    }

    /// Places behind what stands around, each with its price in metres: the way, towards him counting double, and
    /// a detour for things that do not last.
    fn places_behind_things(&mut self, w: &World, from: Vec3, eye: Vec3, reach: f32) -> Vec<(f32, Vec3)> {
        let spin = self.rng.f() * TAU;
        let mut places = Vec::with_capacity(LOOKS * BEHIND.len());
        for k in 0..LOOKS {
            let dir = yaw_dir(spin + k as f32 * TAU / LOOKS as f32);
            let Some(hit) = w.sim.phys.raycast(from + Vec3::Y * 1.1, dir, reach, |o| o == Owner::Terrain) else { continue };
            let away = xz(hit.pos - eye).normalize_or_zero();
            let detour = if flimsy(w.sim, hit.owner) { FLIMSY_DETOUR } else { 0.0 };
            for back in BEHIND {
                let p = vec3(hit.pos.x + away.x * back, from.y, hit.pos.z + away.y * back);
                let way = p.distance(from);
                let closer = (from.distance(eye) - p.distance(eye)).max(0.0);
                if way <= reach {
                    places.push((way + closer + detour, p));
                }
            }
        }
        places
    }

    /// Inside the circle and not taken by somebody else.
    fn is_free(&self, w: &World, p: Vec3) -> bool {
        let storm = &w.sim.storm;
        let safe = !storm.active || xz(p).distance(storm.center) < storm.radius - 5.0;
        safe && !w.covers.iter().enumerate().any(|(i, c)| i != self.id as usize && c.is_some_and(|c| c.distance_squared(p) < 6.0))
    }

    /// Where to wait and until when: hidden from whoever is near, never the same spot twice.
    pub(crate) fn place_to_wait(&mut self, w: &World, a: &Actor) -> (Vec3, f32) {
        let now = w.sim.time;
        let eye = self.threat(a, now, 80.0).map(|k| k.at(now) + Vec3::Y * EYE);
        let place = match eye {
            Some(eye) if hidden(w.sim, eye, a.mv.pos) => self.sidestep(w, a, eye),
            Some(eye) => self.find_cover(w, a, Some(eye), 14.0).filter(|p| p.distance(a.mv.pos) >= LEAST_STEP),
            None => self.find_cover(w, a, None, 14.0).filter(|p| p.distance(a.mv.pos) >= LEAST_STEP),
        };
        let any = Vec2::from_angle(self.rng.f() * TAU);
        let place = place.or_else(|| self.step_away(w, a, any));
        (place.unwrap_or(a.mv.pos), now + self.rng.range(2.5, 5.0))
    }

    /// A place some metres from here with a free way to it, best in direction `dir`.
    fn step_away(&mut self, w: &World, a: &Actor, dir: Vec2) -> Option<Vec3> {
        let long = self.rng.range(LEAST_STEP, 4.5);
        [0.0, PI, 0.8, -0.8, 2.3, -2.3].into_iter().find_map(|turn| {
            let step = Vec2::from_angle(turn).rotate(dir) * long;
            let near = w.nav.nearest(&w.sim.phys, a.mv.pos + vec3(step.x, 0.0, step.y), 0.8)?;
            (near.distance(a.mv.pos) > ONE_SPOT * 1.2 && w.nav.line_walk(&w.sim.phys, a.mv.pos, near)).then_some(near)
        })
    }

    /// Whatever it is busy with: after [`LONGEST_STAY`] on one spot some steps to the side, still looking where it
    /// looked. Not while it heals, opens or breaks something, and not in a box, where `nerve::restless` decides.
    pub(crate) fn keep_moving(&mut self, w: &World, a: &Actor, c: &mut Cmd) {
        let sheltered = !w.sim.mode().build && self.cover.is_some() && matches!(self.act, Act::Fight(_) | Act::Flee(_));
        if matches!(self.act, Act::Flee(_)) {
            self.shelter.fled = w.sim.time;
        }
        if sheltered || w.sim.phase != Phase::Playing || self.raid.is_some() {
            return;
        }
        let (now, p) = (w.sim.time, a.mv.pos);
        if let Some((to, until)) = self.shelter.aside {
            if now < until && p.distance(to) > 0.5 && !at_work(a) {
                c.dir = xz(to - p).normalize_or_zero();
                c.crouch = false;
                return;
            }
            (self.shelter.aside, self.shelter.spot, self.shelter.spot_since) = (None, p, now);
        }
        self.note_spot(p, now);
        if at_work(a) || self.build.busy() || boxed(w.sim, a) {
            self.shelter.spot_since = self.shelter.spot_since.max(now - LONGEST_STAY * 0.5);
            return;
        }
        if now - self.shelter.spot_since > LONGEST_STAY {
            let across = xz(yaw_dir(a.mv.yaw)).perp();
            self.shelter.aside = self.step_away(w, a, across).map(|to| (to, now + 2.0));
            // nowhere to go: look again a little later
            self.shelter.spot_since = now - LONGEST_STAY + SEARCH_PAUSE;
        }
    }

    fn note_spot(&mut self, p: Vec3, now: f32) {
        if p.distance(self.shelter.spot) > ONE_SPOT {
            (self.shelter.spot, self.shelter.spot_since) = (p, now);
        }
    }

    /// Running from somebody or to the next circle: no new idea for some seconds, unless somebody hits or comes
    /// close. Somebody who is seen, lost and seen again would otherwise turn it round several times a second.
    pub(crate) fn committed(&self, w: &World, a: &Actor) -> bool {
        let now = w.sim.time;
        let hurry = self.urgency(w, a.mv.pos);
        let busy = match self.act {
            Act::Flee(_) => hurry < 1.5,
            Act::Rotate => hurry >= 1.0,
            Act::Roam => (now < self.leave || now < self.shelter.fled + AFTERMATH) && hurry < 1.0 && self.roam_pt.is_some(),
            _ => false,
        };
        let near = |k: &Contact| k.visible && k.at(now).distance(a.mv.pos) < TOO_CLOSE;
        busy && self.act_t < COMMITTED && now - self.hit_at > 0.3 && !self.senses.contacts.iter().any(near)
    }

    /// Nothing leads on and there is no ramp to build: another goal. With building the ramp follows.
    pub(crate) fn another_way(&mut self, w: &World, paths: &mut PathService) {
        let now = w.sim.time;
        if w.sim.mode().build || now < self.shelter.rerouted {
            return;
        }
        self.shelter.rerouted = now + 6.0;
        self.give_up(w, paths);
    }

    /// This goal cannot be reached from here: another one of the same kind, or something else to do.
    pub(crate) fn give_up(&mut self, w: &World, paths: &mut PathService) {
        self.travel.stop(self.id, paths);
        match self.act {
            Act::Rotate => (self.zone_pt, self.shelter.own_way) = (None, w.sim.time + OWN_WAY),
            Act::Fight(_) | Act::Flee(_) | Act::Heal => self.cover = None,
            act => self.out_of_reach(act, w.sim.time),
        }
    }

    /// The last resort against standing around: activities that keep undoing each other, a hollow without a path, a job
    /// that never starts. True while he is on his way out and does nothing else.
    pub(crate) fn walk_off(&mut self, w: &World, paths: &mut PathService, a: &Actor, c: &mut Cmd) -> bool {
        let (now, p) = (w.sim.time, a.mv.pos);
        let near = |k: &Contact| k.visible && k.at(now).distance(p) < TOO_CLOSE * 2.0;
        let needed = self.senses.contacts.iter().any(near) || now - self.hit_at < 1.0;
        let busy = needed || matches!(self.act, Act::Fight(_)) || matches!(a.action.kind, ActionKind::Consume | ActionKind::Open);
        if busy || p.distance(self.shelter.stay.0) > ONE_SPOT {
            (self.shelter.stay, self.shelter.tries) = ((p, now), 0);
        }
        if needed || self.shelter.out.is_some_and(|(to, until)| now > until || p.distance(to) < 1.5) {
            self.shelter.out = None;
        }
        // still on the same spot after one try: at once another one
        if self.shelter.out.is_none() && now - self.shelter.stay.1 > STANDSTILL {
            let way = Vec2::from_angle(self.rng.f() * TAU) * self.rng.range(FRESH_AIR.0, FRESH_AIR.1);
            let to = [1.0, -1.0].into_iter().find_map(|side| w.nav.nearest(&w.sim.phys, p + vec3(way.x, 0.0, way.y) * side, 6.0));
            // no place on the map at all, as in the water under a cliff: push off at once
            self.shelter.tries += if to.is_none() && self.shelter.tries % 2 == 0 { 2 } else { 1 };
            let to = to.unwrap_or(p + vec3(way.x, 0.0, way.y));
            self.shelter.out = Some((to, now + if self.shelter.tries % 2 == 0 { PUSH_OFF } else { WALK_OFF }));
            self.build.cancel();
            self.travel.stop(self.id, paths);
        }
        let Some((to, _)) = self.shelter.out else { return false };
        // a door in his own wall, or a ramp
        if self.build.tick(w.sim, a, &self.aim, self.t.build, c) {
            return true;
        }
        // the map says there is no way: push and jump in that direction all the same
        if self.shelter.tries > 0 && self.shelter.tries % 2 == 0 {
            (c.dir, c.jump, c.sprint) = (xz(to - p).normalize_or_zero(), a.mv.grounded, true);
            self.look_along(w, a, c.dir, c);
            return true;
        }
        let k = self.travel.go(w.sim, w.nav, paths, &mut self.rng, a, to, 1.0);
        (c.dir, c.jump, c.sprint) = (k.dir, k.jump, true);
        match k.dig {
            Some(d) => self.dig(w, a, d, c),
            None => self.look_along(w, a, k.dir, c),
        }
        if k.ramp && mats(a) > 0 {
            let (yaw, _) = dir_to_yaw_pitch(vec3(to.x - p.x, 0.0, to.z - p.z));
            self.build.ramp(yaw);
        }
        true
    }

    /// He cannot get there. Loot: nothing else at that place for a while. A stroll: soon another one, somewhere else.
    pub(crate) fn out_of_reach(&mut self, act: Act, now: f32) {
        let pause = if act == Act::Roam { 2.0 } else { 45.0 };
        if matches!(act, Act::Loot(_)) {
            self.shelter.barren = Some((self.travel.goal(), now + pause));
        }
        self.roam_pt = None;
        self.ban(act, now + pause);
    }
}
