//! Gestures in a match: who may begin one, what ends it, pairs, and where the body is meanwhile.
//!
//! `InputFrame::emote` asks for a gesture. [`Sim::begin_gestures`] runs before anybody moves, [`Sim::end_gestures`] when the tick is
//! done; so whatever ends a gesture ends it in the same tick. Which gestures there are: `pal_core::emote`. Nothing here
//! touches an actor who never asked for one.
use crate::{emote_shapes, Actor, Phase, Sim, DT};
use pal_core::*;

/// Two people do a gesture for two when the second one joins within this time (seconds) and distance (metres).
const JOIN_SECS: f32 = 6.0;
const JOIN_REACH: f32 = 3.0;
/// Somebody who begins the repeating gesture of a mate this near falls into step with him, metres.
const IN_STEP: f32 = 8.0;
/// More stick than this is walking.
const STICK: f32 = 0.2;
/// The body turns back to the view this quickly after a gesture (share per second).
const TURN_BACK: f32 = 14.0;
/// Faster than the gesture walks by this much (metres a second) is a push, once this many seconds have gone by.
const PUSH: f32 = 1.5;
const COMES_TO_A_STOP: f32 = 0.25;

/// What an actor keeps about gestures. Default = none, and then nothing in the simulation looks different.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Gesture {
    /// Runs right now.
    pub now: Option<Performing>,
    /// The one before: its last moment and the seconds since. Cleared as soon as nothing of it can be seen.
    ended: Option<(EmotePose, f32)>,
    /// Body minus view, radians, while the body turns back.
    turned: f32,
}

impl Gesture {
    /// What a walking gesture puts in place of the stick.
    pub(crate) fn walk(&self) -> Option<Vec2> {
        let pose = self.now?.pose;
        let speed = pose.emote.def().speed_at(pose.t + DT);
        (speed > 0.0).then(|| vec2(0.0, speed / pal_move::RUN))
    }

    /// The body as drawn, in world axes from the feet; `usual` is where head and chest are without any gesture.
    pub(crate) fn body(&self, view: f32, usual: Carried) -> emote_shapes::Body {
        let plain = emote_shapes::Body { head: usual.0, chest: usual.1, ..Default::default() };
        let (pose, yaw) = match (self.now, self.ended) {
            (Some(p), _) => (p.pose, p.yaw),
            (None, Some((pose, _))) => (pose, view + self.turned),
            _ => return plain,
        };
        let Some(b) = emote_shapes::measured(pose) else { return plain };
        let turn = Quat::from_rotation_y(yaw);
        let b = emote_shapes::Body { head: turn * b.head, chest: turn * b.chest, hips: turn * b.hips, feet: turn * b.feet };
        match self.ended {
            Some((_, since)) if self.now.is_none() => emote_shapes::leaving(b, usual, since),
            _ => b,
        }
    }

    /// How far he is down in a crouch: `own` without a gesture.
    pub(crate) fn crouch(&self, own: f32) -> f32 {
        let down = |pose: EmotePose| if pose.emote.def().crouch { math::saturate(pose.t / 0.5) } else { 0.0 };
        match (self.now, self.ended) {
            (Some(p), _) => own.max(down(p.pose)),
            (None, Some((pose, since))) => own.max(down(pose) * emote_shapes::left_of_it(since)),
            _ => own,
        }
    }

    /// Where the body looks while the view looks at `view`.
    pub fn body_yaw(&self, view: f32) -> f32 {
        match self.now {
            Some(p) if p.pose.emote.def().speed > 0.0 => view,
            Some(p) => p.yaw,
            None => view + self.turned,
        }
    }

    /// Changes what the animation is told: the gesture, and a body that need not look where the view looks.
    pub(crate) fn show(&self, a: &Actor, input: &mut AnimInput) {
        let yaw = match self.now {
            Some(p) => p.yaw,
            None if self.turned != 0.0 => input.yaw + self.turned,
            None => return,
        };
        let (ahead, right) = (math::yaw_dir(yaw), math::yaw_right(yaw));
        input.vel_local = vec3(a.mv.vel.dot(right), a.mv.vel.y, a.mv.vel.dot(ahead));
        input.yaw = yaw;
        let Some(p) = self.now else { return };
        input.emote = Some(p.pose);
        (input.aim_pitch, input.yaw_rate, input.ads, input.sprint) = (0.0, 0.0, 0.0, false);
        input.crouch = p.pose.emote.def().crouch;
    }

    /// Online: what the server says he does. One that is over ends the usual way, back into his own stance.
    pub fn told(&mut self, now: Option<Performing>, view: f32) {
        if now.is_none() {
            self.end(view);
        }
        self.now = now;
    }

    fn end(&mut self, view: f32) {
        if let Some(p) = self.now.take() {
            self.ended = Some((p.pose, 0.0));
            self.turned = math::wrap_angle(p.yaw - view);
        }
    }

    /// One tick later.
    fn age(&mut self) {
        if let Some(p) = &mut self.now {
            p.pose.t += DT;
        }
        self.leave();
    }

    /// One tick further out of the one before.
    pub fn leave(&mut self) {
        if let Some((_, since)) = &mut self.ended {
            *since += DT;
            if *since >= emote_shapes::GONE {
                self.ended = None;
            }
        }
        self.turned *= (-TURN_BACK * DT).exp();
        if self.turned.abs() < 1e-3 || self.ended.is_none() {
            self.turned = 0.0;
        }
    }
}

/// Keys that mean "I want to do something else now".
fn busy_hands(i: &InputFrame, before: &InputFrame) -> bool {
    i.jump
        || i.jump_pressed
        || i.crouch_pressed
        || i.fire
        || i.fire_pressed
        || i.ads
        || i.reload_pressed
        || i.use_pressed
        || i.use_held && !before.use_held
        || i.select_slot.is_some()
        || i.slot_delta != 0
        || i.drop_pressed
        || i.build_toggle
        || i.build_piece.is_some()
        || i.edit_pressed
}

/// Something pushes him: he moves faster over the ground than his gesture walks. Whoever begins out of a run may first come to a stop.
fn pushed(a: &Actor, pose: &EmotePose) -> bool {
    let level = a.mv.vel.with_y(0.0).length();
    pose.t > COMES_TO_A_STOP && level > pose.emote.def().speed_at(pose.t) + PUSH
}

/// On his own two feet, with empty hands as far as the rules are concerned.
fn stands_free(a: &Actor) -> bool {
    let feet = a.alive && !a.low() && a.mv.mode == MoveMode::Ground && a.mv.grounded && a.mv.slide <= 0.0 && !a.mv.swimming && a.line.is_none();
    feet && a.action.kind == ActionKind::None && a.build_piece.is_none() && a.edit.is_none()
}

impl Sim {
    /// Before anybody moves: input ends gestures and begins them. In the order of the ids, so of two who ask in the same tick for one
    /// gesture for two, the lower id begins and the other joins.
    pub(crate) fn begin_gestures(&mut self, inputs: &[InputFrame]) {
        for i in 0..self.actors.len() {
            if let Some(input) = inputs.get(i) {
                self.begin_gesture(i, input);
            }
        }
    }

    /// The same for one of them, which is all that a client works out ahead of the server.
    pub(crate) fn begin_gesture(&mut self, i: usize, input: &InputFrame) {
        let a = &self.actors[i];
        if a.gesture.now.is_none() && input.emote.is_none() {
            return;
        }
        let leaves = input.mv.is_finite() && input.mv.length() > STICK || busy_hands(input, &a.input);
        if leaves {
            self.stop_gesture(i);
            return;
        }
        let view = if input.yaw.is_finite() { input.yaw } else { a.mv.yaw };
        if let Some(p) = &mut self.actors[i].gesture.now {
            if p.pose.emote.def().speed > 0.0 {
                p.yaw = view;
            }
        }
        if let Some(emote) = input.emote {
            self.start_gesture(i, emote, view);
        }
    }

    /// Somebody starts a gesture without a key: scripts and films. Follows the same rules.
    pub fn perform(&mut self, actor: ActorId, emote: Emote) {
        if let Some(view) = self.actors.get(actor as usize).map(|a| a.mv.yaw) {
            self.start_gesture(actor as usize, emote, view);
        }
    }

    fn start_gesture(&mut self, i: usize, emote: Emote, view: f32) {
        let a = &self.actors[i];
        let def = emote.def();
        if !emote.ready() || !stands_free(a) || a.mv.crouch && !def.crouch {
            return;
        }
        self.stop_gesture(i);
        let me = self.actors[i].mv.pos;
        let first = if def.pair { self.waiting_for(i, emote) } else { None };
        // one tick is added at the end of this one: the first picture shows second 0
        let begin = |second, yaw, mate| Performing { pose: EmotePose { emote, t: -DT, second }, yaw, mate };
        if let Some(f) = first {
            let to = self.actors[f].mv.pos - me;
            let yaw = (-to.x).atan2(-to.z);
            // on a client the mate is the server's business
            let mate = if self.ghost() { None } else { self.actors.get_mut(f) };
            if let Some(m) = mate {
                m.gesture.now = Some(begin(false, math::wrap_angle(yaw + std::f32::consts::PI), Some(i as ActorId)));
            }
            self.actors[i].gesture.now = Some(begin(true, yaw, Some(f as ActorId)));
        } else {
            let mut mine = begin(false, view, None);
            mine.pose.t = self.in_step(i, emote).unwrap_or(mine.pose.t);
            self.actors[i].gesture.now = Some(mine);
        }
        self.events.push(GameEvent::EmoteStart { actor: i as ActorId, emote, pos: me });
    }

    /// The gesture of the nearest mate (before the match: of anybody) that one could join, for the key that repeats the last one.
    pub fn gesture_near(&self, actor: ActorId) -> Option<Emote> {
        let me = self.actors.get(actor as usize)?;
        let apart = |a: &Actor| a.mv.pos.distance(me.mv.pos);
        let near = self.actors.iter().filter(|a| a.id != me.id && apart(a) < IN_STEP && self.friends(a, me));
        let near = near.filter_map(|a| Some((apart(a), a.gesture.now?)));
        // a pair that is complete has no place for a third
        let near = near.filter(|(_, p)| !p.pose.emote.def().pair || p.mate.is_none());
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, p)| p.pose.emote)
    }

    /// Mates, and before the match everybody.
    fn friends(&self, a: &Actor, b: &Actor) -> bool {
        self.phase == Phase::Lobby || self.mates(a.id, b.id)
    }

    /// The second a repeating gesture has to begin at to be in step with the nearest mate who performs it. He skips the beginning.
    fn in_step(&self, i: usize, emote: Emote) -> Option<f32> {
        let me = &self.actors[i];
        let def = emote.def();
        let same = |a: &&Actor| a.id != me.id && self.friends(a, me) && a.mv.pos.distance(me.mv.pos) < IN_STEP;
        let others = self.actors.iter().filter(same).filter_map(|a| Some((a.mv.pos.distance(me.mv.pos), a.gesture.now?.pose)));
        let others = others.filter(|(_, p)| def.loops && p.emote == emote && p.t > def.enter);
        others.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, p)| def.phase(p.t))
    }

    /// Somebody of his own team (before the match: anybody) who began this gesture for two just now and is still alone with it.
    fn waiting_for(&self, i: usize, emote: Emote) -> Option<usize> {
        let me = &self.actors[i];
        self.actors.iter().position(|a| {
            let alone = a.gesture.now.is_some_and(|p| p.pose.emote == emote && p.mate.is_none() && p.pose.t < JOIN_SECS);
            let apart = a.mv.pos.distance(me.mv.pos);
            alone && a.id != me.id && self.friends(a, me) && (0.5..JOIN_REACH).contains(&apart)
        })
    }

    fn stop_gesture(&mut self, i: usize) {
        let a = &mut self.actors[i];
        if a.gesture.now.is_some() {
            a.gesture.end(a.mv.yaw);
            self.events.push(GameEvent::EmoteStop { actor: i as ActorId });
        }
    }

    /// For one of them, see `end_gestures`.
    pub(crate) fn end_gesture(&mut self, i: usize) {
        let time = self.time;
        let a = &mut self.actors[i];
        if a.gesture == Gesture::default() {
            return;
        }
        a.gesture.age();
        let Some(p) = a.gesture.now else { return };
        if !stands_free(a) || pushed(a, &p.pose) || a.last_damage_time > time - 1.5 * DT || p.pose.emote.def().over(p.pose.t) {
            self.stop_gesture(i);
        }
    }

    /// When the tick is done (cars and the sandbox hurt between two ticks, that counts too): time goes on, and a hit, a push, a fall, an action, a car, elimination or its own end stops a gesture.
    pub(crate) fn end_gestures(&mut self) {
        for i in 0..self.actors.len() {
            self.end_gesture(i);
        }
        // whoever is left alone by his mate stops too, in the same tick
        for i in 0..self.actors.len() {
            let Some(mate) = self.actors[i].gesture.now.and_then(|p| p.mate) else { continue };
            let there = self.actors.get(mate as usize).and_then(|m| m.gesture.now);
            if there.is_none_or(|m| m.mate != Some(i as ActorId)) {
                self.stop_gesture(i);
            }
        }
    }
}
