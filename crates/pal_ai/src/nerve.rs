//! How a bot takes being shot at: how far its hand is off, what it does after a hit from afar, and how long it
//! bears to sit in a box.
//!
//! A hit from afar is answered once, for some seconds: shoot back, close in from cover to cover, or run. A box is
//! for healing. Whoever sits in one without doing anything opens a window towards the enemy, and then leaves.
use crate::aim::AimCtl;
use crate::bot::*;
use crate::build::{boxed, walled};
use crate::first::FirstLook;
use crate::loot::{mats, reach};
use crate::nav::PathService;
use crate::sense::Contact;
use pal_build::*;
use pal_core::math::*;
use pal_core::*;
use pal_sim::*;

/// Hits from farther away than this are answered here, nearer ones by the normal fight (metres).
const FAR: f32 = 35.0;
/// How much the hands differ: `exp(HANDS * (0.5 - aim))` scales the error, so 0.85 has half of it, 0.15 double.
const HANDS: f32 = 1.9;
/// Speed across the view at which a target is as hard to follow as a sprinting player (m/s).
const SPRINT: f32 = 7.0;
/// Who cannot see the shooter for so long does not wait for him any longer (seconds).
const BLIND: f32 = 1.0;
/// Seconds between two boxes of the same bot.
const BOX_PAUSE: f32 = 15.0;
/// Who was hit runs, heals or closes in for so long at most, then he fires (seconds, drawn once per hit), and how
/// long he keeps at it.
const DEBT: [f32; 2] = [4.0, 7.0];
const STAND: [f32; 2] = [2.5, 4.5];
/// Only below this much health and shield together, and with nothing to heal with, may he run for good.
const SPENT: f32 = 60.0;
/// Longest time in a box without a shot, a heal or some way (seconds), and how far that way is (metres).
const QUIET: f32 = 3.0;
const AWAY: f32 = 1.8;
/// Who leaves a box after sitting in it sticks to that for so long: a way out has to be found and opened (seconds).
const OUT: f32 = 4.0;
/// The last resort: whoever did nothing at all in a box for so long opens or breaks a wall and walks out, whatever
/// else he had in mind, and gives up trying after a while (seconds).
const STUCK: f32 = 3.0;
const BREAK_OUT: f32 = 9.0;
/// Pushing against something for so long he jumps, and after so long he tries another side (seconds).
const HELD: [f32; 2] = [0.4, 1.2];
/// Less than this is no progress (metres).
const GAIN: f32 = 0.6;
/// The two cells of a wall that make a doorway.
const DOORWAY: u16 = 0b010_010;
/// Health and shield together below which a box to heal in is worth the time.
const HURT: f32 = 115.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Shoot,
    Close,
    Run,
}

/// Memory of one bot for the rules of this file. Times are match times in seconds.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Nerve {
    /// how much of the rule for the first moments applies to this bot, 0..1 (first.rs)
    pub(crate) first: f32,
    /// whom I hit last, and when
    pub(crate) struck: Option<(ActorId, f32)>,
    reply: Option<(Reply, ActorId)>,
    until: f32,
    since: f32,
    /// next cover on the way to the enemy, and when to give it up
    leap: Option<(Vec3, f32)>,
    /// peeking and shooting from the present cover until then
    pause: f32,
    wall_at: f32,
    box_at: f32,
    /// seconds without doing anything in a box, how many are bearable this time, and the place
    idle: f32,
    limit: f32,
    place: Vec3,
    peeked: bool,
    /// where it was, for how long it has done nothing there, and its shots so far (`too_quiet`)
    quiet: (Vec3, f32, u32),
    /// seconds since the target went out of sight
    lost: f32,
    /// who hit me without an answer so far, since when, and when I have to give it
    owed: Option<(ActorId, f32, f32)>,
    /// standing up to him until then, and the shot counter when it was last looked at
    stand: f32,
    shots: u32,
    /// on the way out of a box until then
    pub(crate) out: f32,
    still: Still,
}

impl Nerve {
    /// For a bot of a setting of this strength.
    pub(crate) fn new(strength: f32) -> Nerve {
        Nerve { first: crate::first::share_of(strength), ..Default::default() }
    }
}

/// How long somebody has done nothing: no step, shot, heal, build or blow.
#[derive(Clone, Copy, Debug, Default)]
struct Still {
    seconds: f32,
    place: Vec3,
    /// rounds fired, pieces placed and edited, number of the last action
    done: (u32, u32, u32),
    /// breaking out: the wall (0..4 quarter turns), from where, since when
    way: Option<(u8, Vec3, f32)>,
    /// pushes against something without getting on (seconds), and the sides given up for that (bits)
    held: f32,
    shut: u8,
}

impl Bot {
    /// Size of the hand's error now (radians, one sigma): larger for a target that runs across the view, for a poor
    /// hand and for the first moments on a target.
    pub(crate) fn wobble(&self, w: &World, a: &Actor, k: &Contact, d: f32, look: &FirstLook) -> f32 {
        let to = (k.pos - a.mv.pos).normalize_or(Vec3::X);
        let moving = k.vel - a.mv.vel;
        let run = ((moving - to * moving.dot(to)).length() / SPRINT).min(1.3);
        let hand = (HANDS * (0.5 - self.t.aim)).exp();
        let metres = lerp(0.32, 0.84, run) * w.tune.track + d * lerp(0.0083, 0.016, run) * w.tune.sigma;
        // a near target is found at once, a far one takes its time
        let settle = lerp(1.5, 0.55, self.t.aim) * remap(d, 4.0, 16.0, 0.5, 1.0);
        let walk_on = 1.0 + 1.9 * (-look.found(self.aim.on) / settle).exp();
        let shaken = if w.sim.time - self.hit_at < 0.4 { 1.35 } else { 1.0 };
        let in_air = if a.mv.grounded { 1.0 } else { 1.4 } * if k.air { 1.25 } else { 1.0 };
        (metres / d.max(1.0) * hand * walk_on * shaken * in_air * look.error()).min(0.3)
    }

    /// Somebody who comes back into view has to be found with the sight again.
    pub(crate) fn resight(&mut self, visible: bool) {
        if !visible {
            self.nerve.lost += DT;
            return;
        }
        if self.nerve.lost > 1.0 {
            self.aim.acquire(&mut self.rng);
        }
        self.nerve.lost = 0.0;
    }

    /// Is it time to fire back at `k`, whatever else there is to do? Nobody takes hits for long without a shot.
    pub(crate) fn owes(&mut self, w: &World, a: &Actor, k: &Contact) -> bool {
        let now = w.sim.time;
        if a.shots != self.nerve.shots {
            (self.nerve.shots, self.nerve.owed) = (a.shots, None);
        }
        let other = self.nerve.owed.is_some_and(|o| o.0 != k.id && now - o.1 > 10.0);
        if now - k.hurt_me < 0.5 && now > self.nerve.stand && (self.nerve.owed.is_none() || other) {
            self.nerve.owed = Some((k.id, now, now + self.rng.range(DEBT[0], DEBT[1])));
        }
        let mine = self.nerve.reply == Some((Reply::Shoot, k.id));
        if mine && now < self.nerve.stand {
            return true;
        }
        let due = self.nerve.owed.is_some_and(|(who, _, at)| who == k.id && now > at);
        let sipping = a.action.kind == ActionKind::Consume && !k.visible;
        let spent = a.health + a.shield + a.buffer < SPENT && crate::loot::best_heal(a, false).is_none();
        if !due || sipping || spent || !(k.visible || now - k.hurt_me < 3.0) {
            return false;
        }
        self.nerve.stand = now + self.rng.range(STAND[0], STAND[1]);
        self.nerve.reply = Some((Reply::Shoot, k.id));
        (self.nerve.since, self.nerve.until) = (now, self.nerve.stand);
        true
    }

    /// What to do about somebody who hits me from `d` metres. None = not from afar, or long ago.
    pub(crate) fn answer(&mut self, w: &World, a: &Actor, k: &Contact, d: f32) -> Option<Reply> {
        let now = w.sim.time;
        if d < FAR {
            return None;
        }
        let strength = a.health + a.shield + a.buffer;
        if let Some((reply, who)) = self.nerve.reply {
            let too_weak = reply != Reply::Run && strength < 60.0;
            let blind = reply == Reply::Shoot && !k.visible && now - self.nerve.since.max(k.seen) > BLIND;
            if who == k.id && blind {
                // nothing to shoot at: go and get him, or get away
                let bold = self.t.aggro > 0.45 && strength > HURT;
                let next = if bold { Reply::Close } else { Reply::Run };
                self.nerve.reply = Some((next, who));
                self.nerve.until = now + self.rng.range(8.0, 14.0);
                return Some(next);
            }
            if who == k.id && now < self.nerve.until && !too_weak {
                return Some(reply);
            }
        }
        if now - k.hurt_me > 2.0 {
            return None;
        }
        let long = a.slots.iter().flatten().any(|s| s.item.def().bot.role == BotRole::Long && crate::loot::has_ammo(a, s));
        let rifle = reach(a) >= 20.0;
        let weak = saturate((HURT - strength) / 70.0);
        let shoot = match (long, rifle) {
            (true, _) => 1.5,
            (false, true) => remap(d, 60.0, 130.0, 1.1, 0.4),
            _ => 0.0,
        } * (1.0 - weak);
        let close = if rifle || reach(a) > 0.0 { self.t.aggro * remap(d, 80.0, 150.0, 1.4, 0.6) * (1.0 - weak) } else { 0.0 };
        let run = (1.0 - self.t.aggro) * 0.7 + weak * 1.5 + 0.05;
        let pick = self.rng.f() * (shoot + close + run);
        let (reply, seconds) = if pick < shoot {
            (Reply::Shoot, self.rng.range(5.0, 9.0))
        } else if pick < shoot + close {
            (Reply::Close, self.rng.range(12.0, 18.0))
        } else {
            (Reply::Run, self.rng.range(6.0, 10.0))
        };
        self.nerve.reply = Some((reply, k.id));
        self.nerve.until = now + seconds;
        self.nerve.since = now;
        (self.nerve.leap, self.nerve.pause) = (None, 0.0);
        Some(reply)
    }

    /// Sprint to the next cover towards the enemy, shoot from there for a moment, go on. False = shoot now.
    pub(crate) fn advance(&mut self, w: &World, paths: &mut PathService, a: &Actor, k: &Contact, c: &mut Cmd) -> bool {
        let now = w.sim.time;
        let enemy = k.at(now);
        let d = enemy.distance(a.mv.pos);
        if self.nerve.reply != Some((Reply::Close, k.id)) || now > self.nerve.until {
            return false;
        }
        if d < (reach(a) * 1.1).max(14.0) {
            self.nerve.reply = None;
            return false;
        }
        if now < self.nerve.pause {
            return false;
        }
        let (yaw, _) = dir_to_yaw_pitch(enemy - a.mv.pos);
        let stung = now - self.hit_at < 0.5;
        if stung && now > self.nerve.wall_at && mats(a) >= 2 && a.mv.grounded && self.rng.chance(self.t.build) {
            self.nerve.wall_at = now + lerp(6.0, 2.5, self.t.build);
            self.build.wall(yaw);
            return true;
        }
        let there = match self.nerve.leap {
            Some((p, until)) if now < until => p,
            _ => {
                let p = self.next_cover(w, a, enemy);
                self.nerve.leap = Some((p, now + 6.0));
                p
            }
        };
        if self.walk(w, paths, a, there, 0.9, c) {
            self.nerve.leap = None;
            self.nerve.pause = now + self.rng.range(0.8, 1.8);
        } else if a.mv.grounded && k.visible && self.rng.chance(0.012) {
            c.jump = true;
        }
        true
    }

    /// The best of a few places nearer to the enemy: out of his sight if there is one.
    fn next_cover(&mut self, w: &World, a: &Actor, enemy: Vec3) -> Vec3 {
        let phys = &w.sim.phys;
        let here = a.mv.pos;
        let ahead = (xz(enemy) - xz(here)).normalize_or(Vec2::X);
        let gap = xz(enemy).distance(xz(here));
        let mut best = (f32::MIN, xz(here) + ahead * 12.0);
        for _ in 0..14 {
            let turn = Vec2::from_angle(self.rng.range(-0.95, 0.95));
            let q = xz(here) + turn.rotate(ahead) * self.rng.range(9.0, 24.0).min((gap - 8.0).max(4.0));
            let storm = &w.sim.storm;
            if storm.active && q.distance(storm.center) > storm.radius - 5.0 {
                continue;
            }
            let Some(p) = w.nav.nearest(phys, vec3(q.x, phys.ground(q.x, q.y).max(here.y - 2.0), q.y), 1.5) else { continue };
            let hidden = !phys.line_clear(enemy + Vec3::Y * 1.5, p + Vec3::Y * 1.2, |_| false);
            let won = gap - xz(enemy).distance(xz(p));
            let score = won * 0.6 - p.distance(here) * 0.2 + if hidden { 14.0 } else { 0.0 } + self.rng.range(0.0, 2.0);
            if score > best.0 {
                best = (score, xz(p));
            }
        }
        let q = best.1;
        w.nav.nearest(phys, vec3(q.x, phys.ground(q.x, q.y), q.y), 6.0).unwrap_or(here)
    }

    /// Is this the moment for four walls? Only to heal, only when it is needed, and not again and again.
    pub(crate) fn may_box(&mut self, w: &World, a: &Actor, need: u32) -> bool {
        let now = w.sim.time;
        let hurt = a.health + a.shield + a.buffer < HURT || a.health < 60.0;
        let yes = w.sim.mode().build && hurt && now > self.nerve.box_at && mats(a) >= need && self.t.build > 0.28 && a.mv.grounded;
        if yes {
            self.nerve.box_at = now + BOX_PAUSE;
        }
        yes
    }

    /// The danger is over or out of sight: go somewhere else instead of waiting for it to come back.
    pub(crate) fn go_away(&mut self, w: &World, paths: &mut PathService, a: &Actor, from: Option<Vec3>) {
        // whatever it could not reach or pick up from in here would only bring it back
        if matches!(self.act, Act::Loot(_)) {
            self.ban(self.act, w.sim.time + 60.0);
        }
        let here = a.mv.pos;
        let goal = self
            .refuge(w)
            .or_else(|| from.and_then(|them| self.pick_away(w, here, them)))
            .or_else(|| self.pick_roam(w, here))
            .or_else(|| {
                // the last circles hold nothing to go to: a few steps towards the middle and past it
                let aside = self.rng.in_disc() * w.sim.storm.next_radius.clamp(4.0, 12.0);
                let q = w.sim.storm.next_center + aside;
                w.nav.nearest(&w.sim.phys, vec3(q.x, w.sim.phys.ground(q.x, q.y), q.y), 6.0)
            });
        self.nerve.until = w.sim.time;
        self.leave = w.sim.time + 12.0;
        self.become_(Act::Roam, paths);
        self.roam_pt = goal;
    }

    /// While the bot breaks out of its box nothing else is decided. None = it does not, or is through.
    pub(crate) fn breaking_out(&mut self, w: &World, a: &Actor) -> Option<Cmd> {
        let (side, from, since) = self.nerve.still.way?;
        let over = a.mv.pos.distance(from) > 2.6 || w.sim.time - since > BREAK_OUT;
        if over || a.last_hit_time > since {
            self.nerve.still = Still { place: a.mv.pos, ..Still::default() };
            self.build.cancel();
            self.next_plan = 0.0;
            return None;
        }
        let mut c = self.through(w, a, side);
        // something low is in the way: a jump, and if that does not help another wall
        if xz(a.mv.pos).distance(xz(self.nerve.still.place)) > GAIN {
            self.nerve.still.place = a.mv.pos;
            self.nerve.still.held = 0.0;
        } else if c.dir.length() > 0.5 {
            self.nerve.still.held += DT;
        }
        if self.nerve.still.held > HELD[0] {
            c.jump = true;
        }
        if self.nerve.still.held > HELD[1] {
            self.nerve.still.shut |= 1 << side;
            self.nerve.still.held = 0.0;
            let next = self.way_out(w, a, w.sim.time);
            self.nerve.still.way = Some((next, from, since));
            self.build.cancel();
            // the other walls fall to the axe: that needs no room to turn
            self.build.edit_fails = 1;
        }
        Some(c)
    }

    /// Counts how long the bot has done nothing in its box; when it is too long, it breaks out.
    pub(crate) fn count_still(&mut self, w: &World, a: &Actor) {
        let now = w.sim.time;
        let done = (a.shots, self.build.placed + self.build.edits, if a.action.kind == ActionKind::Swing { a.action.seq as u32 } else { self.nerve.still.done.2 });
        let healing = a.action.kind == ActionKind::Consume || a.reloading();
        let still = &mut self.nerve.still;
        if healing || done != still.done || a.mv.pos.distance(still.place) > 0.8 || !boxed(w.sim, a) {
            *still = Still { place: a.mv.pos, done, ..Still::default() };
            return;
        }
        still.seconds += DT;
        if still.seconds > STUCK {
            let side = self.way_out(w, a, now);
            self.nerve.still.way = Some((side, a.mv.pos, now));
            self.build.cancel();
            self.build.edit_fails = 0;
        }
    }

    /// The side of the box to leave by: an own wall that opens at once, open ground behind it, away from the enemy.
    fn way_out(&self, w: &World, a: &Actor, now: f32) -> u8 {
        let chest = a.mv.pos + Vec3::Y * 1.1;
        let enemy = self.threat(a, now, 130.0).map(|k| (k.pos - a.mv.pos).normalize_or(Vec3::Y));
        let worth = |side: &u8| {
            let dir = yaw_dir(*side as f32 * std::f32::consts::FRAC_PI_2);
            let own = self.own_wall(w, a, *side).is_some();
            let free = w.sim.phys.line_clear(chest, chest + dir * 6.0, |o| matches!(o, phys::Owner::Piece(_)));
            let towards = enemy.map_or(0.0, |e| e.dot(dir));
            let open = self.doorway(w, a, *side);
            4.0 * f32::from(u8::from(open)) + f32::from(u8::from(own)) + 2.0 * f32::from(u8::from(free)) - towards * 0.8
        };
        let shut = self.nerve.still.shut;
        (0u8..4).filter(|side| shut & (1 << side) == 0).max_by(|x, y| worth(x).total_cmp(&worth(y))).unwrap_or(0)
    }

    /// Has the wall on that side a doorway already?
    fn doorway(&self, w: &World, a: &Actor, side: u8) -> bool {
        let wall = walled(w.sim, a, side as f32 * std::f32::consts::FRAC_PI_2);
        wall.and_then(|id| w.sim.build.pieces.get(&id)).is_some_and(|p| p.mask & DOORWAY == DOORWAY)
    }

    /// The wall on that side if it can be opened by its owner or a mate and has no opening yet.
    fn own_wall(&self, w: &World, a: &Actor, side: u8) -> Option<u32> {
        let id = walled(w.sim, a, side as f32 * std::f32::consts::FRAC_PI_2)?;
        let ours = w.sim.build.pieces.get(&id).is_some_and(|p| p.mask == 0 && (p.owner == a.id || w.squads.same(a.id, p.owner)));
        ours.then_some(id)
    }

    /// Opens or breaks the wall on that side and walks through.
    fn through(&mut self, w: &World, a: &Actor, side: u8) -> Cmd {
        let yaw = side as f32 * std::f32::consts::FRAC_PI_2;
        let dir = yaw_dir(yaw);
        let mut c = Cmd { look: Some((yaw, 0.0)), ..Cmd::default() };
        if self.build.tick(w.sim, a, &self.aim, self.t.build, &mut c) {
            return c;
        }
        // first to the middle of the cell: the doorway is hardly wider than two shoulders
        let cell = cell_of(a.mv.pos + Vec3::Y * 0.35);
        let middle = vec2(cell.x as f32 + 0.5, cell.z as f32 + 0.5) * GRID;
        let across = vec2(-dir.z, dir.x);
        let aside = (middle - xz(a.mv.pos)).dot(across);
        if aside.abs() > 0.2 && self.nerve.still.shut == 0 {
            c.dir = across * aside.signum();
            return c;
        }
        // whatever stands in the way at the height of the knees or the chest
        let blocked = [0.5, 1.2, 1.7].into_iter().find_map(|up| w.sim.phys.raycast(a.mv.pos + Vec3::Y * up, dir, 4.0, |_| false));
        let Some(hit) = blocked else {
            c.dir = vec2(dir.x, dir.z);
            c.sprint = true;
            return c;
        };
        if let Some(wall) = self.own_wall(w, a, side).filter(|_| self.build.edit_fails == 0) {
            self.build.open(wall, true);
            return c;
        }
        if hit.t > 1.4 {
            c.dir = vec2(dir.x, dir.z);
        }
        self.dig(w, a, crate::travel::Dig { at: hit.pos, owner: hit.owner, mask: 0 }, &mut c);
        c
    }

    /// In a box for `QUIET` seconds without a shot, a heal or `AWAY` metres of way. Pacing up and down or
    /// building at something that comes to nothing does not count as doing something.
    fn too_quiet(&mut self, w: &World, a: &Actor) -> bool {
        let shot = a.shots != self.nerve.quiet.2;
        if shot || a.action.kind == ActionKind::Consume || a.mv.pos.distance(self.nerve.quiet.0) > AWAY || !boxed(w.sim, a) {
            self.nerve.quiet = (a.mv.pos, 0.0, a.shots);
            return false;
        }
        self.nerve.quiet.1 += DT;
        let long = self.nerve.quiet.1 > QUIET;
        if long {
            self.nerve.quiet.1 = 0.0;
        }
        long
    }

    /// Nobody sits in a box doing nothing: a window towards the enemy first, then out.
    pub(crate) fn restless(&mut self, w: &World, paths: &mut PathService, a: &Actor, c: &Cmd) {
        let now = w.sim.time;
        if self.too_quiet(w, a) {
            self.build.cancel();
            self.go_away(w, paths, a, self.threat(a, now, 130.0).map(|k| k.pos));
            self.nerve.out = now + OUT;
            return;
        }
        let working = self.build.busy() || c.fire || c.use_held || a.reloading() || a.action.kind == ActionKind::Consume;
        if working || a.mv.pos.distance(self.nerve.place) > 0.8 || !boxed(w.sim, a) {
            self.nerve.place = a.mv.pos;
            self.nerve.idle = 0.0;
            if (self.nerve.peeked || self.build.edit_fails > 0) && !working && !boxed(w.sim, a) {
                (self.nerve.peeked, self.build.edit_fails) = (false, 0);
            }
            return;
        }
        if self.nerve.idle == 0.0 {
            self.nerve.limit = self.rng.range(0.9, 2.0);
        }
        self.nerve.idle += DT;
        if self.nerve.idle < self.nerve.limit {
            return;
        }
        self.nerve.idle = 0.0;
        let enemy = self.threat(a, now, 130.0);
        let fit = a.health + a.shield + a.buffer > 70.0 && reach(a) > 0.0;
        if let Some(k) = enemy.filter(|_| fit && !self.nerve.peeked) {
            self.nerve.peeked = true;
            let (yaw, _) = dir_to_yaw_pitch(k.pos - a.mv.pos);
            let mine = |p: &u32| w.sim.build.pieces.get(p).is_some_and(|p| p.owner == a.id && p.mask == 0);
            if let Some(wall) = walled(w.sim, a, yaw).filter(mine) {
                self.take_on(w, k.id);
                self.become_(Act::Fight(k.id), paths);
                self.build.open(wall, false);
                return;
            }
        }
        self.go_away(w, paths, a, enemy.map(|k| k.pos));
        self.nerve.out = now + OUT;
    }

    /// How long the present activity has lasted (seconds), for trials.
    pub fn act_seconds(&self) -> f32 {
        self.act_t
    }

    /// Turn to a new opponent.
    pub(crate) fn take_on(&mut self, w: &World, enemy: ActorId) {
        if self.fight.target != Some(enemy) {
            self.fight.engage(enemy, w.sim.time, self.t.react, &mut self.rng);
            self.aim.acquire(&mut self.rng);
        }
    }
}

impl AimCtl {
    /// New target: the first guess lies clearly to one side of it, and the hand walks on from there.
    pub fn acquire(&mut self, rng: &mut Rng) {
        let side = if rng.chance(0.5) { 1.0 } else { -1.0 };
        self.start(vec2(side * rng.range(1.3, 2.2), rng.range(-0.7, 0.9)));
    }
}
