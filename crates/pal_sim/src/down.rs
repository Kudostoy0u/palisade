//! Knocked down instead of out: down, crawl, help up, bleed out, and the end of a whole team (docs/ONLINE.md 11).
//!
//! Whoever loses the last of his health while a mate still stands goes down. He stays `alive`, on
//! `MoveMode::Ground`, with everything he carries and with [`Actor::down`] set; only crawling and doors are left
//! to him. A mate who holds Use beside him helps him up. When the last one standing of a team falls, the whole
//! team is out, so a team is never in the match with nobody on his feet.
//!
//! All of it hangs on [`Sim::downs`] and on a team of at least two: a solo match never gets past `goes_down`.
//! Start reading at [`Sim::fall`], which `hurt` calls, then `step_downs`, once a tick.
use crate::*;
use pal_core::mode::TeamSize;

/// THE switch: `true` turns the rule, the helping bots, the poses and the display on together, in every mode of
/// `DOWNS_ON`. `Sim::with_mode` applies it, so the game, the servers and the scripts always agree.
pub const DOWNS: bool = true;
/// The modes that follow it, as (team, with building). A line taken out switches that mode alone off.
/// Without building it stays off until bots get enough mates up there.
pub const DOWNS_ON: &[(TeamSize, bool)] = &[
    (TeamSize::Duo, true),
    (TeamSize::Trio, true),
    (TeamSize::Squad, true),
];

/// Last strength when somebody goes down, points. Hits and the Squall take from it like time does.
pub const LAST_STRENGTH: f32 = 100.0;
/// Seconds until it is gone by itself: the first, the second, the third and every later time.
pub const BLEED_SECS: [f32; 3] = [60.0, 40.0, 20.0];
/// Nothing hurts him for this long after he went down, seconds, and his strength does not run yet.
pub const DOWN_SAFE: f32 = 0.4;
/// Crawling, m/s.
pub const CRAWL: f32 = 1.2;
/// How long a mate holds Use, seconds.
pub const REVIVE_SECS: f32 = 6.0;
/// Between the feet of the two, metres.
pub const REVIVE_REACH: f32 = 1.5;
/// Health after being helped up. No shield.
pub const REVIVE_HEALTH: f32 = 30.0;

/// Lower than any loot, so that a mate always comes before what lies around him.
const REVIVE_BIAS: f32 = -0.6;
/// From the middle of the helper's body to the offer; `REVIVE_REACH` is checked before.
const OFFER_REACH: f32 = 2.4;
/// Added to the score of a mate he has his back to: anything else he could use there comes first.
const BEHIND_HIM: f32 = 1000.0;
/// Height of the offer over the ground, metres.
const OFFER_HEIGHT: f32 = 0.3;
/// Share of the help from which on he comes up; his hit shapes rise with him, up to crouched.
pub const RISE_FROM: f32 = 0.75;
/// The helper kneels this far from the chest of his mate, metres.
pub const KNEEL: f32 = 0.75;
/// And at most this far round from straight ahead of the mate, radians (100 degrees): at the legs the two would touch when they stand up.
const KNEEL_ROUND: f32 = 1.745;
/// Nearer to that place than this he stays where he is, metres.
const KNEEL_SLACK: f32 = 0.05;
/// He slows down over this last stretch of the way there, metres.
const KNEEL_EASE: f32 = 0.3;
/// Slower than this he lies still, m/s.
const STILL: f32 = 0.15;

/// Do people go down in this mode? Alone nobody ever does, whatever the list says.
pub fn downs_in(team: TeamSize, build: bool) -> bool {
    DOWNS && team != TeamSize::Solo && DOWNS_ON.contains(&(team, build))
}

/// Somebody who is down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Down {
    /// Last strength, `LAST_STRENGTH` to 0.
    pub left: f32,
    /// `Sim::time` when he went down.
    pub since: f32,
    /// Who gets the elimination, and what did it. None: nobody yet, so whoever finishes him does.
    pub by: Option<ActorId>,
    pub item: Option<ItemKind>,
    /// How far a mate has helped him up, 0 to 1; 0 when nobody does.
    pub helped: f32,
}

/// Somebody who helps a mate up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Help {
    pub mate: ActorId,
    /// Seconds done, up to `REVIVE_SECS`.
    pub t: f32,
    /// Where he kneels, chosen when he begins: a body on the ground turns with its player's view.
    pub at: Vec3,
}

impl Actor {
    /// In the match and on his feet, or in a seat, in the air: everything but down or out.
    pub fn stands(&self) -> bool {
        self.alive && self.down.is_none()
    }

    /// Crouched whether he wants to or not: he crawls, or he kneels beside a mate.
    pub(crate) fn low(&self) -> bool {
        self.down.is_some() || self.helps.is_some()
    }

    /// Whatever the hands and the display were busy with is over. What he carries stays with him.
    fn drop_work(&mut self) {
        self.build_piece = None;
        self.placement = None;
        self.edit = None;
        self.strike = None;
        self.weak_point = None;
        self.action.kind = ActionKind::None;
        self.action.t = 0.0;
        self.ads = 0.0;
        self.burst = 0;
        self.fire_buf = 0.0;
        self.reload_want = false;
        self.stowed = true; // drawn again by `controls`, once the hands are free
    }

    fn drop_use(&mut self) {
        self.interact = None;
        self.interact_t = 0.0;
        self.offer = None;
        self.use_lock = false;
        self.use_open = false;
    }

    /// Up from the knees or the ground as soon as there is room over him.
    fn rise(&mut self) {
        self.mv.auto_crouch = self.mv.crouch;
    }

    /// His team has won: whoever lay on the ground or knelt beside a mate gets up, nobody needs help any more.
    pub(crate) fn up_as_winner(&mut self) {
        if !self.alive || !self.low() {
            return;
        }
        if self.down.take().is_some() {
            self.health = REVIVE_HEALTH;
            self.soft_landing = false;
        }
        self.helps = None;
        self.drop_use();
        self.rise();
    }

    fn wants_hands(&self) -> bool {
        let i = &self.input;
        i.fire || i.fire_pressed || i.reload_pressed || i.build_toggle || i.build_piece.is_some() || i.edit_pressed || i.drop_pressed
    }
}

/// The feet of the two are near enough. False for anything that is not a number.
fn beside(a: &Actor, b: &Actor) -> bool {
    a.mv.pos.distance_squared(b.mv.pos) <= REVIVE_REACH * REVIVE_REACH
}

/// Leaves only looking, crawling and the use key.
pub(crate) fn only_crawling(input: &mut InputFrame) {
    *input = InputFrame { mv: input.mv, yaw: input.yaw, pitch: input.pitch, use_held: input.use_held, use_pressed: input.use_pressed, ..Default::default() };
}

/// What somebody on the ground can still use: doors and levers, one press each. Lockers and food are holds or
/// belong to others.
pub(crate) fn within_reach(o: &UseOffer) -> bool {
    o.target.owner == UseOwner::Living && o.hold <= 0.0
}

/// How well a mate on the ground is meant by the use key, lower is better. He lies at the helper's feet, so whether the helper looks
/// up or down does not matter, only whether he faces him; and turned away he may still help, if there is nothing else to use.
pub(crate) fn help_score(view: &UseView, mate: Vec3, reach: f32, bias: f32) -> Option<f32> {
    let to = mate - view.origin;
    let level = vec3(view.look.x, 0.0, view.look.z).normalize_or(Vec3::NEG_Z);
    let along = vec2(to.x, to.z).length();
    let facing = UseView { look: (level * along + Vec3::Y * to.y).normalize_or(view.look), ..*view };
    let far = mate.distance(view.center);
    let behind = (far <= reach).then_some(BEHIND_HIM + far);
    view.score(mate, reach, bias).or_else(|| facing.score(mate, reach, bias)).or(behind)
}

/// Where somebody who comes from `from` kneels: beside the chest of the mate, on the side he comes from.
fn kneeling_place(mate: &Actor, from: Vec3) -> Vec3 {
    let (ahead, right) = (math::yaw_dir(mate.mv.yaw), math::yaw_right(mate.mv.yaw));
    let chest = mate.mv.pos + ahead * LYING.chest.0;
    let out = ((from - chest) * vec3(1.0, 0.0, 1.0)).normalize_or(right);
    if out.dot(ahead) >= KNEEL_ROUND.cos() {
        return chest + out * KNEEL;
    }
    let side = if out.dot(right) < 0.0 { -right } else { right };
    chest + (ahead * KNEEL_ROUND.cos() + side * KNEEL_ROUND.sin()) * KNEEL
}

/// Volumes of somebody who is down: lying, and towards crouched over the last part of being helped up.
pub(crate) fn shapes(a: &Actor, down: &Down) -> HitShapes {
    let low = lying_shapes(a);
    let t = math::saturate((down.helped - RISE_FROM) / (1.0 - RISE_FROM));
    if t <= 0.0 {
        return low;
    }
    let high = combat::upright_shapes(a);
    let part = |k: usize| {
        let (l, h) = (low.body[k], high.body[k]);
        (l.0.lerp(h.0, t), l.1.lerp(h.1, t), math::lerp(l.2, h.2, t))
    };
    HitShapes { head: low.head.lerp(high.head, t), head_r: math::lerp(low.head_r, high.head_r, t), body: [part(0), part(1)] }
}

/// Volumes of a body on the ground: head and chest ahead of the feet's point, legs behind it, along the slope.
pub(crate) fn lying_shapes(a: &Actor) -> HitShapes {
    let up = if a.mv.grounded && a.mv.ground_nrm.y > 0.5 { a.mv.ground_nrm } else { Vec3::Y };
    let ahead = math::yaw_dir(a.mv.yaw);
    let ahead = (ahead - up * ahead.dot(up)).normalize_or(ahead);
    let at = |(forward, height): (f32, f32)| a.mv.pos + ahead * forward + up * height;
    let (chest, hips, feet) = (at(LYING.chest), at(LYING.hips), at(LYING.feet));
    HitShapes { head: at(LYING.head), head_r: LYING.head_r, body: [(hips, chest, LYING.trunk_r), (feet, hips, LYING.legs_r)] }
}

impl Sim {
    /// Nothing left of his health: down if a mate stands, else out, and with him the mates who are down.
    pub(crate) fn fall(&mut self, i: usize, by: Option<usize>, item: Option<ItemKind>) {
        if self.goes_down(i) {
            self.go_down(i, by, item);
            return;
        }
        self.eliminate(i, by, item);
        self.end_team_of(i);
    }

    fn goes_down(&self, i: usize) -> bool {
        self.downs && self.actors[i].down.is_none() && self.mate_stands(i)
    }

    fn mate_stands(&self, i: usize) -> bool {
        self.plan().size != TeamSize::Solo && self.actors.iter().any(|a| a.stands() && self.mates(a.id, i as ActorId))
    }

    fn go_down(&mut self, i: usize, by: Option<usize>, item: Option<ItemKind>) {
        self.stop_helping(i);
        let by = self.credit(i, by);
        let since = self.time;
        let a = &mut self.actors[i];
        let was_gliding = a.mv.mode == MoveMode::Glide;
        a.health = 0.0;
        a.shield = 0.0;
        a.buffer = 0.0;
        a.mv.slide = 0.0; // the way he has left he goes on the ground, as a crouched body does
        a.mv.slide_buf = 0.0;
        a.downs += 1;
        a.down = Some(Down { left: LAST_STRENGTH, since, by, item, helped: 0.0 });
        a.drop_work();
        a.drop_use();
        // out of the seat and off the line; pal_vehicle and pal_sandbox let go of him when they see `down`
        a.line = None;
        a.seat = None;
        a.mv.mode = MoveMode::Ground;
        a.soft_landing = true;
        let (actor, pos) = (i as ActorId, a.mv.pos);
        if was_gliding {
            self.events.push(GameEvent::GliderClose { actor, pos });
        }
        self.events.push(GameEvent::Down { actor, by, item, pos });
    }

    /// Whoever is down when nobody of his team stands any more is out as well.
    fn end_team_of(&mut self, i: usize) {
        if self.mate_stands(i) {
            return;
        }
        for k in 0..self.actors.len() {
            if self.actors[k].alive && self.actors[k].down.is_some() && self.mates(k as ActorId, i as ActorId) {
                self.finish(k, None, None);
            }
        }
    }

    /// Somebody who is down is out. The elimination belongs to whoever brought him down, else to `by`.
    fn finish(&mut self, i: usize, by: Option<usize>, item: Option<ItemKind>) {
        self.stop_help_for(i);
        // `down` stays set until he is out: what lays the body down wants to know that it lies there already
        let Some(down) = self.actors[i].down else { return };
        match down.by {
            Some(first) => self.eliminate(i, Some(first as usize), down.item),
            None => self.eliminate(i, by, item.or(down.item)),
        }
        self.actors[i].down = None;
    }

    /// A hit on somebody who is down: straight at his last strength. True when it counted.
    pub(crate) fn hurt_down(&mut self, i: usize, by: Option<usize>, amount: f32, head: bool, pos: Vec3, item: Option<ItemKind>) -> bool {
        let time = self.time;
        let a = &mut self.actors[i];
        let Some(down) = a.down.as_mut().filter(|d| time - d.since >= DOWN_SAFE) else { return false };
        let taken = amount.min(down.left);
        down.left -= taken;
        let gone = down.left < 0.01;
        a.last_damage_time = time;
        let by = by.filter(|b| *b != i);
        if let Some(b) = by {
            a.last_hit_by = Some(b as ActorId);
            a.last_hit_time = time;
            self.actors[b].damage_dealt += taken;
        }
        self.events.push(GameEvent::Damage { target: i as ActorId, by: by.map(|b| b as ActorId), amount: taken, head, shield: false, pos });
        if gone {
            self.finish(i, by, item);
        }
        true
    }

    // ---------------- helping up ----------------
    /// Whom this one is helping up now.
    pub fn reviving(&self, id: ActorId) -> Option<ActorId> {
        self.actors.get(id as usize)?.helps.map(|h| h.mate)
    }

    fn helper_of(&self, i: usize) -> Option<usize> {
        self.actors.iter().position(|a| a.helps.is_some_and(|h| h.mate as usize == i))
    }

    pub(crate) fn may_help(&self, i: usize, mate: usize) -> bool {
        let (Some(a), Some(m)) = (self.actors.get(i), self.actors.get(mate)) else { return false };
        let on_foot = a.stands() && a.mv.mode == MoveMode::Ground;
        let taken = self.helper_of(mate).is_some_and(|h| h != i);
        on_foot && m.alive && m.down.is_some() && self.mates(a.id, m.id) && !taken && beside(a, m)
    }

    /// Before anybody acts: everybody who could help somebody up is offered it, through the one use key.
    pub(crate) fn offer_help(&mut self) {
        if !self.downs {
            return;
        }
        for m in 0..self.actors.len() {
            if !self.actors[m].alive || self.actors[m].down.is_none() {
                continue;
            }
            for i in 0..self.actors.len() {
                if self.may_help(i, m) {
                    self.offers.push((i as ActorId, self.help_offer(m)));
                }
            }
        }
    }

    pub fn help_offer(&self, mate: usize) -> UseOffer {
        UseOffer {
            target: UseTarget { owner: UseOwner::Sim, id: mate as u32 },
            pos: self.actors[mate].mv.pos + Vec3::Y * OFFER_HEIGHT,
            reach: OFFER_REACH,
            bias: REVIVE_BIAS,
            hold: REVIVE_SECS,
            title: "Team mate",
            verb: "Help up",
            rarity: None,
            enabled: true,
        }
    }

    /// The use key went down on a mate who is down.
    pub(crate) fn start_helping(&mut self, i: usize, mate: ActorId) {
        if !self.may_help(i, mate as usize) || self.actors[i].wants_hands() {
            return;
        }
        let at = kneeling_place(&self.actors[mate as usize], self.actors[i].mv.pos);
        let a = &mut self.actors[i];
        a.drop_work();
        a.interact_t = 0.0;
        a.helps = Some(Help { mate, t: 0.0, at });
        self.events.push(GameEvent::ReviveStarted { actor: mate, by: i as ActorId });
    }

    /// Does he still help? Letting go, going away or using his hands for anything else ends it; a hit does not.
    /// Called when it is his turn to act: false gives him his hands back in the same tick.
    pub(crate) fn keeps_helping(&mut self, i: usize) -> bool {
        let Some(help) = self.actors[i].helps else { return false };
        let a = &self.actors[i];
        let holds = (a.input.use_held || a.input.use_pressed) && !a.wants_hands();
        if holds && self.phase != Phase::Over && self.may_help(i, help.mate as usize) {
            return true;
        }
        self.stop_helping(i);
        false
    }

    /// `i` stops helping, for whatever reason. A key that is still down does not start anything new.
    fn stop_helping(&mut self, i: usize) {
        let a = &mut self.actors[i];
        let Some(help) = a.helps.take() else { return };
        a.drop_use();
        a.use_lock = true;
        a.rise();
        if let Some(d) = self.actors.get_mut(help.mate as usize).and_then(|m| m.down.as_mut()) {
            d.helped = 0.0;
        }
        self.events.push(GameEvent::ReviveStopped { actor: help.mate });
    }

    /// What helping does to the stick, in the frame of the view. The helper goes to his place beside the chest unless
    /// he steers himself; his view is never turned. Whoever is being helped lies still.
    pub(crate) fn help_steers(&self, i: usize, input: &InputFrame) -> Vec2 {
        let a = &self.actors[i];
        if a.down.is_some_and(|d| d.helped > 0.0) {
            return Vec2::ZERO;
        }
        let Some(help) = a.helps else { return input.mv };
        if input.mv.length_squared() > 0.01 {
            return input.mv;
        }
        let way = (help.at - a.mv.pos) * vec3(1.0, 0.0, 1.0);
        if way.length() < KNEEL_SLACK {
            return Vec2::ZERO;
        }
        let push = way.normalize_or_zero() * (way.length() / KNEEL_EASE).min(1.0);
        vec2(push.dot(math::yaw_right(input.yaw)), push.dot(math::yaw_dir(input.yaw)))
    }

    fn stop_help_for(&mut self, i: usize) {
        if let Some(h) = self.helper_of(i) {
            self.stop_helping(h);
        }
    }

    /// Once a tick, after everybody has acted: strength runs out, or a mate gets on with helping.
    pub(crate) fn step_downs(&mut self) {
        if !self.downs || self.phase == Phase::Over {
            return;
        }
        for i in 0..self.actors.len() {
            let Some(down) = self.actors[i].down.filter(|_| self.actors[i].alive) else { continue };
            match self.helper_of(i) {
                Some(helper) => self.help_on(i, helper),
                None if self.time - down.since >= DOWN_SAFE => self.bleed(i),
                None => {}
            }
            if self.phase == Phase::Over {
                return;
            }
        }
    }

    fn bleed(&mut self, i: usize) {
        let a = &mut self.actors[i];
        let time = (a.downs.max(1) as usize - 1).min(BLEED_SECS.len() - 1);
        let Some(down) = a.down.as_mut() else { return };
        down.left -= LAST_STRENGTH / BLEED_SECS[time] * DT;
        if down.left < 0.01 {
            self.finish(i, None, None);
        }
    }

    fn help_on(&mut self, i: usize, helper: usize) {
        let h = &mut self.actors[helper];
        let Some(help) = h.helps.as_mut() else { return };
        help.t += DT;
        let (t, share) = (help.t, (help.t / REVIVE_SECS).min(1.0));
        h.interact_t = share;
        if let Some(d) = self.actors[i].down.as_mut() {
            d.helped = share;
        }
        let h = &mut self.actors[helper];
        if t < REVIVE_SECS - 1e-3 {
            return;
        }
        h.helps = None;
        h.drop_use();
        h.use_lock = true;
        h.rise();
        let a = &mut self.actors[i];
        a.down = None;
        a.health = REVIVE_HEALTH;
        a.soft_landing = false;
        a.rise();
        let (actor, by, pos) = (i as ActorId, helper as ActorId, a.mv.pos);
        self.events.push(GameEvent::Revived { actor, by, pos });
    }

    // ---------------- what others see of it ----------------
    pub fn down_view(&self, id: ActorId) -> Option<DownView> {
        let a = self.actors.get(id as usize).filter(|a| a.alive)?;
        let down = a.down?;
        let helper = self.helper_of(id as usize);
        let done = helper.and_then(|h| self.actors[h].helps).map_or(0.0, |h| math::saturate(h.t / REVIVE_SECS));
        Some(DownView { left: math::saturate(down.left / LAST_STRENGTH), times: a.downs, by: down.by, reviver: helper.map(|h| h as ActorId), done })
    }

    pub(crate) fn down_pose(&self, a: &Actor) -> Option<DownPose> {
        if let Some(help) = a.helps {
            return Some(DownPose::Reviving { t: math::saturate(help.t / REVIVE_SECS) });
        }
        let view = self.down_view(a.id)?;
        Some(if view.reviver.is_some() {
            DownPose::Revived { t: view.done }
        } else if vec2(a.mv.vel.x, a.mv.vel.z).length() > STILL {
            DownPose::Crawling
        } else {
            DownPose::Lying
        })
    }
}
