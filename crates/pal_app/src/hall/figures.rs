//! The people in the lobby: the player on his disc and friends on the others. Bots are not shown.
//!
//! [`Person::stand`] works out one frame of somebody without drawing it, so that the tests see the same
//! figures as the player does. The player turns on his disc like something on a turntable ([`Turntable`]);
//! friends walk up onto theirs.
use super::{discs, flight, Ground, Wish};
use crate::{assets::Assets, scene::*};
use pal_character::{GunRig, MenuCarry};
use pal_core::{math, scene::*, *};
use std::f32::consts::{PI, TAU};

/// Metres above a disc where the name plate belongs.
pub const PLATE_HEIGHT: f32 = 1.88;
/// Nobody stands square to the camera, and friends are turned towards the player (radians, + to the right of
/// the picture), by disc.
const TURN: [f32; PLACES] = [0.16, 0.30, -0.28, -0.36];
/// Which foot is ahead (+ left, - right) and how far, by disc: four people, not a line of soldiers.
const STANCE: [f32; PLACES] = [1.0, -0.7, 0.55, -1.0];
/// How friends stand, by disc after the player's: with empty hands.
const CARRY: [MenuCarry; PLACES - 1] = [MenuCarry::FistOnHip, MenuCarry::Behind, MenuCarry::Folded];
/// What the player holds; while he chooses a pickaxe in the Locker it is always the pickaxe.
const OWN: ItemKind = ItemKind::AssaultRifle;
/// Seconds of standing already behind them, so that no two ever shift their weight together.
const HEAD_START: [f32; PLACES] = [1.0, 3.1, 7.4, 12.2];
/// Length of a step in which that time is made up.
const CATCH_UP: f32 = 0.1;

/// A friend comes up onto his disc: seconds, and metres he walks for it.
const JOIN: f32 = 0.8;
const WALK: f32 = 1.15;
/// From this share of the time on he slows down.
const BRAKE: f32 = 0.55;
/// Seconds in which somebody appears, and in which he fades when he leaves.
const APPEAR: f32 = 0.25;
const LEAVE: f32 = 0.3;
/// Radius and height of a disc, metres.
const DISC: (f32, f32) = (0.85, 0.12);

/// How far he turns away while something for his back is being chosen in the Locker (radians).
const BACK: f32 = 2.6;

/// When the pickaxes are opened in the Locker he strikes once with the one he has and holds it up again.
/// Seconds until the blow, of one blow (as in the match), number of blows, seconds after them: until then the arms
/// still come home from the blow by themselves (0.87 s in `anim_swing`), and a new pose in between would jump.
const READY: f32 = 0.40;
const BLOW: f32 = pal_sim::SWING;
const BLOWS: f32 = 1.0;
const LOWER: f32 = 0.92;

/// Seconds until a pickaxe he puts away over his shoulder is behind his back (`CHANGE` in `anim_menu`).
const STOWING: f32 = 0.7;
/// Seconds in which what is left of it to be seen goes, and in which a pickaxe comes into his hands.
const FADE: f32 = 0.12;
/// Turned by less than this he hides what is behind his back (radians).
const FRONT: f32 = 0.2;

/// Rounds of a repeating gesture before he stands at ease again.
const ROUNDS: f32 = 3.0;

/// How far he looks round after the pointer at the edge of the picture: yaw, pitch (radians).
const GAZE: Vec2 = vec2(0.75, 0.20);
/// He follows a pointer that moved in the last seconds; what counts as moved, in half pictures.
const HEED: f32 = 4.0;
const MOVED: f32 = 0.004;
/// Turned further away than this (radians, from and to), he does not look over his shoulder.
const SHOULDER: (f32, f32) = (0.9, 1.5);

pub struct Figures {
    people: Vec<Person>,
    table: Turntable,
    pointer: Vec2,
    /// Seconds since the pointer moved.
    quiet: f32,
    /// The pickaxes are open in the Locker.
    tools: bool,
    /// What the player holds otherwise, and where hands go on it if it is a gun.
    own: ItemKind,
    grips: Option<GunRig>,
    /// Page and part of the last frame: a gesture ends when they change.
    at: (LobbyPage, LockerPart),
}

impl Figures {
    pub fn new(yaw: f32) -> Figures {
        let people = (0..PLACES).map(|index| Person::new(index, yaw)).collect();
        let (table, pointer, at) = (Default::default(), Vec2::ZERO, Default::default());
        Figures { people, table, pointer, quiet: HEED, tools: false, own: OWN, grips: None, at }
    }

    pub fn turn(&mut self, angle: f32) {
        self.table.pull(angle);
    }

    /// How far he is turned from the front, radians.
    pub fn turned(&self) -> f32 {
        self.table.angle
    }

    /// What the player wears besides his outfit.
    pub fn dress(&mut self, wear: Wear) {
        if let Some(own) = self.people.first_mut() {
            own.vis.wear = wear;
        }
    }

    pub fn celebrate(&mut self) {
        if let Some(own) = self.people.first_mut() {
            own.vis.anim.menu_react();
        }
    }

    pub fn draw(&mut self, assets: &Assets, ground: &Ground, wish: &Wish, dt: f32, out: &mut FrameScene) {
        self.grips = assets.ids.guns[self.own as usize].as_ref().map(|gun| gun.rig);
        self.step(ground, wish, dt);
        for (index, person) in self.people.iter_mut().enumerate() {
            if let Some(Shown { outfit, root, there }) = person.shown {
                let held = match person.tool {
                    Some(ItemKind::Pickaxe) => assets.ids.racks.pickaxe(outfit, &person.vis.wear),
                    tool => tool.and_then(|item| assets.ids.items[item as usize]),
                };
                let held = held.filter(|_| !person.vis.anim.performing());
                let fade = vec4(there, 0.0, 0.0, 0.0);
                // in the shop he hangs under the thing for sale, in the Locker under his glider: see `sale` and `flight`
                if index > 0 || wish.sale.is_none() && !flight::open(wish) {
                    crate::connect::hair::comb_at_home(&mut person.vis, assets, outfit, root, dt);
                    let first = out.instances.len();
                    submit_actor(&mut person.vis, outfit, held, assets, root, root, fade, out);
                    for (_, tool) in out.instances[first..].iter_mut().filter(|(mesh, _)| Some(*mesh) == held) {
                        tool.fx.x *= person.solid;
                    }
                }
                person.vis.after_draw(root);
            }
        }
    }

    /// The player strikes with his pickaxe, for looking at it.
    pub fn show_tool(&mut self) {
        if let Some(own) = self.people.first_mut() {
            own.striking = Some(0.0);
        }
    }

    /// The player performs a gesture on his disc; a repeating one for [`ROUNDS`], in the Locker for one. The same one again starts
    /// anew. Not one that needs more than the disc.
    pub fn perform(&mut self, emote: Emote) {
        if let Some(own) = self.people.first_mut().filter(|_| emote.ready() && emote.lacks_on_home().is_none()) {
            // a blow he has begun is finished first: his hands would jump
            own.gesture = Some((emote, -own.left_of_the_blow()));
            own.vis.anim.set_emote_floor(Some(DISC.1 * 0.5));
            own.rounds = if self.at.0 == LobbyPage::Play { ROUNDS } else { 1.0 };
        }
    }

    /// What he performs, and its second: the sounds follow it.
    pub fn performs(&self) -> Option<(Emote, f32)> {
        self.people.first().and_then(Person::performs)
    }

    /// Everybody's pose for this frame.
    fn step(&mut self, ground: &Ground, wish: &Wish, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        let tools = wish.page == LobbyPage::Locker && wish.part == LockerPart::Pickaxe;
        // in the Locker his hands are empty, so that nothing covers what he wears
        let tool = if tools { Some(ItemKind::Pickaxe) } else { Some(self.own).filter(|_| wish.page != LobbyPage::Locker) };
        if let Some(own) = self.people.first_mut() {
            // who holds the turntable sees his back as long as he likes: nobody waits for that
            let front = self.table.angle.abs() < FRONT || self.table.since < Turntable::HOLD;
            own.take(tool, self.grips, front, dt);
            if wish.page != LobbyPage::Locker {
                own.solid = 1.0;
            }
        }
        if tools && !self.tools {
            self.show_tool();
        }
        self.tools = tools;
        // he left before the blow began
        if let Some(own) = self.people.first_mut().filter(|own| !tools && own.striking.is_some_and(|t| t < READY)) {
            own.striking = None;
        }
        let at = (wish.page, wish.part);
        if at != std::mem::replace(&mut self.at, at) {
            self.people.iter_mut().for_each(|person| person.gesture = None);
        }
        // he puts his pickaxe away first: behind his back nobody is to see how it goes
        let stowed = self.people.first().is_none_or(|own| own.tool != Some(ItemKind::Pickaxe));
        let back = wish.page == LobbyPage::Locker && wish.part == LockerPart::Back && stowed;
        self.table.show(if back { BACK } else { 0.0 });
        self.table.step(dt);
        self.quiet = if wish.pointer.distance(self.pointer) > MOVED { 0.0 } else { self.quiet + dt };
        self.pointer = wish.pointer;
        let look = (self.quiet < HEED).then(|| gaze(wish.pointer, TURN[0] + self.table.angle)).flatten();
        for (index, person) in self.people.iter_mut().enumerate() {
            let guest = index.checked_sub(1).and_then(|at| wish.guests.get(at)).and_then(Option::as_ref);
            let outfit = if index == 0 { Some(wish.outfit) } else { guest.map(|guest| guest.outfit) };
            let (turned, look) = if index == 0 { (self.table.angle, look) } else { (0.0, None) };
            person.vis.anim.menu_look(look);
            // on the other pages the player is alone; his friends stay where they are and are not drawn
            let seen = index == 0 || wish.page == LobbyPage::Play;
            person.stand(discs::middle(ground, index), ground.yaw + TURN[index], turned, outfit, seen, dt);
        }
    }
}

/// Where he looks to see the pointer (yaw, pitch against his body) when he is turned by `turned` from the
/// camera. None: it is behind him.
fn gaze(pointer: Vec2, turned: f32) -> Option<Vec2> {
    // he faces the viewer: the right side of the picture is at his left
    let yaw = pointer.x * GAZE.x - math::wrap_angle(turned);
    let near = 1.0 - math::smoothstep(SHOULDER.0, SHOULDER.1, yaw.abs());
    (near > 0.0).then(|| vec2(yaw, -pointer.y * GAZE.y) * near)
}

fn carry(tool: Option<ItemKind>) -> MenuCarry {
    match tool {
        Some(gun) if gun.is_gun() => MenuCarry::Rifle,
        Some(_) => MenuCarry::Shown,
        None => MenuCarry::FistOnHip,
    }
}

/// What is drawn of somebody.
#[derive(Clone, Copy, Debug)]
struct Shown {
    outfit: u8,
    root: Mat4,
    /// 0 invisible to 1.
    there: f32,
}

struct Person {
    vis: ActorVis,
    /// What he shows; friends have empty hands.
    tool: Option<ItemKind>,
    /// Seconds since he began to put it away over his shoulder; 0 while he finishes a blow.
    stowing: Option<f32>,
    /// How much of it is to be seen: 0 nothing to 1.
    solid: f32,
    /// Seconds since he began to show his tool.
    striking: Option<f32>,
    /// The gesture he performs, and its second; before 0 it waits for the end of a blow.
    gesture: Option<(Emote, f32)>,
    /// How often a repeating one goes round.
    rounds: f32,
    /// Seconds since he set out for his disc.
    since: f32,
    /// 0 invisible to 1.
    there: f32,
    shown: Option<Shown>,
}

impl Person {
    /// The player stands there from the first picture on; the places of friends are empty.
    fn new(index: usize, yaw: f32) -> Person {
        let mut vis = ActorVis::lobby();
        let own = index == 0;
        let tool = own.then_some(OWN);
        vis.anim.set_item(tool);
        vis.anim.menu_carry(index.checked_sub(1).map_or(carry(tool), |friend| CARRY[friend]));
        vis.anim.menu_stance(STANCE[index]);
        vis.anim.set_menu(true);
        for _ in 0..(HEAD_START[index] / CATCH_UP) as usize {
            vis.anim.update(&at_ease(yaw + TURN[index], 0.0, tool), CATCH_UP, 0, &|_, _| 0.0);
        }
        let (since, there) = if own { (JOIN, 1.0) } else { (0.0, 0.0) };
        Person { vis, tool, stowing: None, solid: 1.0, striking: None, gesture: None, rounds: ROUNDS, since, there, shown: None }
    }

    /// This belongs in his hands from now on; `grips`: where they go on a gun. A blow he has begun is finished first,
    /// and a pickaxe goes behind his back before it is gone: nothing vanishes in full view. `front`:
    /// his back is not to be seen.
    fn take(&mut self, tool: Option<ItemKind>, grips: Option<GunRig>, front: bool, dt: f32) {
        if self.tool != tool && self.hidden(tool, front, dt) {
            self.tool = tool;
            self.vis.anim.set_item(tool);
            self.vis.anim.menu_swap(carry(tool));
        } else if self.tool == tool && self.stowing.take().is_some() {
            self.vis.anim.menu_carry(carry(tool));
        }
        self.vis.anim.set_gun(grips.filter(|_| self.tool.is_some_and(ItemKind::is_gun)));
        let going = self.stowing.is_some_and(|t| t > STOWING - FADE);
        self.solid = if self.tool.is_none() { 0.0 } else { math::saturate(self.solid + if going { -dt } else { dt } / FADE) };
    }

    /// Is what he holds out of sight, so that `next` can follow? See `take`.
    fn hidden(&mut self, next: Option<ItemKind>, front: bool, dt: f32) -> bool {
        let striking = self.left_of_the_blow() > 0.0;
        if self.tool != Some(ItemKind::Pickaxe) || next.is_some() || self.performs().is_some() {
            self.stowing = None;
            return !striking;
        }
        let since = self.stowing.unwrap_or(0.0) + dt;
        let since = if front { since } else { since.min(STOWING - FADE) };
        // from a blow the arms come down by themselves
        self.vis.anim.menu_carry(if striking { MenuCarry::Low } else { MenuCarry::Stow });
        self.stowing = Some(if striking { 0.0 } else { since }).filter(|t| *t < STOWING);
        self.stowing.is_none()
    }

    /// One frame at `middle`, facing `yaw` and turned by `turned` more. `outfit` None: nobody is here now.
    /// Not `seen`: he is here, but not in this picture.
    #[allow(clippy::too_many_arguments)]
    fn stand(&mut self, middle: Vec3, yaw: f32, turned: f32, outfit: Option<u8>, seen: bool, dt: f32) {
        // only who joins or leaves fades; with a page he is gone at once and back at once
        self.there = math::saturate(self.there + if outfit.is_some() { dt / APPEAR } else { -dt / LEAVE });
        if outfit.is_some() {
            self.since += dt;
        }
        if self.there <= 0.0 {
            self.shown = None;
            if outfit.is_none() {
                self.since = 0.0;
            }
            return;
        }
        let Some(outfit) = outfit.or(self.shown.map(|shown| shown.outfit)) else { return };
        let (left, speed) = way(self.since);
        let mut input = at_ease(yaw, speed, self.tool);
        let gesture = self.performs();
        self.striking = self.striking.filter(|_| gesture.is_none()).map(|t| t + dt).filter(|t| *t < READY + BLOW * BLOWS + LOWER);
        let blow = self.striking.map(|t| (t - READY) / BLOW);
        if let Some(blow) = blow.filter(|blow| (0.0..BLOWS).contains(blow)) {
            (input.action, input.action_t) = (ActionKind::Swing, blow.fract());
        }
        input.emote = gesture.map(|(emote, t)| EmotePose { emote, t, second: false });
        input.crouch = gesture.is_some_and(|(emote, _)| emote.def().crouch);
        let rounds = self.rounds;
        let end = |emote: Emote| emote.def().enter + rounds * emote.def().seconds;
        self.gesture = self.gesture.map(|(emote, t)| (emote, t + dt)).filter(|(emote, t)| !emote.def().over(*t) && *t < end(*emote));
        self.vis.anim.set_menu(speed < 0.05 && self.striking.is_none() && input.emote.is_none());
        if self.vis.anim.performing() && input.emote.is_none() {
            self.vis.anim.menu_gun_down();
        }
        self.vis.anim.set_menu_outfit(outfit);
        // the turntable carries him: his own feet know nothing of the turn
        let steps = |x: f32, z: f32| if vec2(x, z - left).length() < DISC.0 { 0.0 } else { -DISC.1 };
        self.vis.anim.update(&input, dt, 0, &steps);
        let turn = Mat4::from_rotation_y(yaw + turned);
        let root = Mat4::from_translation(middle) * turn * Mat4::from_translation(Vec3::Z * left);
        self.shown = seen.then_some(Shown { outfit, root, there: self.there });
    }

    fn performs(&self) -> Option<(Emote, f32)> {
        self.gesture.filter(|(_, t)| *t >= 0.0)
    }

    /// Seconds until the blow he has begun is over and his arms are home from it.
    fn left_of_the_blow(&self) -> f32 {
        self.striking.filter(|t| *t >= READY).map_or(0.0, |t| (READY + BLOW * BLOWS + LOWER - t).max(0.0))
    }
}

/// Metres that somebody who set out `since` seconds ago has left to the middle of his disc, and his speed.
fn way(since: f32) -> (f32, f32) {
    let share = math::saturate(since / JOIN);
    let late = math::saturate((share - BRAKE) / (1.0 - BRAKE));
    // full speed up to BRAKE, then down to nothing along a smoothstep; `whole` = what both parts add up to
    let whole = BRAKE + (1.0 - BRAKE) * 0.5;
    let gone = share.min(BRAKE) + (1.0 - BRAKE) * (late - late.powi(3) + late.powi(4) * 0.5);
    let speed = WALK / (JOIN * whole) * (1.0 - math::smoothstep(0.0, 1.0, late));
    (WALK * (1.0 - gone / whole), speed)
}

fn at_ease(face: f32, speed: f32, tool: Option<ItemKind>) -> AnimInput {
    AnimInput {
        mode: MoveMode::Ground,
        vel_local: vec3(0.0, 0.0, speed),
        yaw: face,
        aim_pitch: 0.02,
        grounded: true,
        hold: tool.map_or(Hold::Empty, |tool| tool.def().hold),
        action_t: 1.0,
        ..Default::default()
    }
}

/// The player's disc under the mouse: it goes with the hand, swings on a little, and comes back later.
#[derive(Default)]
struct Turntable {
    /// Radians from the front, -PI to PI.
    angle: f32,
    /// Radians per second.
    speed: f32,
    /// Pulled since the last frame, radians.
    pulled: f32,
    /// Seconds since he was last pulled.
    since: f32,
    /// The angle he comes back to.
    rest: f32,
}

impl Turntable {
    /// Seconds until he turns back to the front, and how fast that goes (1/s).
    const HOLD: f32 = 6.0;
    const HOME: f32 = 3.2;
    /// How fast the swing dies (1/s), and the most it may be (rad/s).
    const FRICTION: f32 = 5.0;
    const TOP: f32 = 5.0;
    /// How fast the measured speed follows the hand (1/s): one jerky event is no throw.
    const TRUST: f32 = 18.0;

    fn pull(&mut self, angle: f32) {
        if angle.is_finite() {
            self.pulled += angle.clamp(-PI, PI);
        }
    }

    /// From now on this side is the front; a new one is shown at once.
    fn show(&mut self, rest: f32) {
        if rest != self.rest {
            self.rest = rest;
            self.since = Self::HOLD;
        }
    }

    fn step(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        if self.pulled != 0.0 {
            let hand = (self.pulled / dt).clamp(-Self::TOP, Self::TOP);
            self.speed += (hand - self.speed) * (1.0 - (-Self::TRUST * dt).exp());
            self.angle += std::mem::take(&mut self.pulled);
            self.since = 0.0;
        } else {
            self.since += dt;
            if self.since > Self::HOLD {
                // a spring without overshoot, the short way round
                let away = math::wrap_angle(self.angle - self.rest);
                self.speed += (-Self::HOME * Self::HOME * away - 2.0 * Self::HOME * self.speed) * dt;
            } else {
                self.speed *= (-Self::FRICTION * dt).exp();
            }
            self.angle += self.speed * dt;
        }
        self.angle = (self.angle + PI).rem_euclid(TAU) - PI;
    }
}

#[cfg(test)]
#[path = "figures_tests.rs"]
mod tests;
