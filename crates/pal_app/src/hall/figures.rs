//! The people in the lobby: the player on his disc and friends on the others. Bots are not shown.
//!
//! [`Person::stand`] works out one frame of somebody without drawing it, so that the tests see the same figures as the
//! player does. The player turns on his disc like something on a turntable ([`Turntable`]); friends walk up onto theirs.
use super::{discs, Ground, Wish};
use crate::{assets::Assets, scene::*};
use pal_character::MenuCarry;
use pal_core::{math, scene::*, *};
use std::f32::consts::{PI, TAU};

/// Metres above a disc where the name plate belongs.
pub const PLATE_HEIGHT: f32 = 1.88;
/// Nobody stands square to the camera, and friends are turned towards the player (radians, + to the right of the
/// picture), by disc.
const TURN: [f32; PLACES] = [0.16, 0.30, -0.28, -0.36];
/// Which foot is ahead (+ left, - right) and how far, by disc: four people, not a line of soldiers.
const STANCE: [f32; PLACES] = [1.0, -0.7, 0.55, -1.0];
/// How they stand, by disc. Only the player shows his tool.
const CARRY: [MenuCarry; PLACES] =
    [MenuCarry::Shoulder, MenuCarry::FistOnHip, MenuCarry::Behind, MenuCarry::Folded];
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
}

impl Figures {
    pub fn new(yaw: f32) -> Figures {
        let people = (0..PLACES).map(|index| Person::new(index, yaw)).collect();
        Figures { people, table: Default::default(), pointer: Vec2::ZERO, quiet: HEED }
    }

    pub fn turn(&mut self, angle: f32) {
        self.table.pull(angle);
    }

    pub fn celebrate(&mut self) {
        if let Some(own) = self.people.first_mut() {
            own.vis.anim.menu_react();
        }
    }

    pub fn draw(&mut self, assets: &Assets, ground: &Ground, wish: &Wish, dt: f32, out: &mut FrameScene) {
        self.step(ground, wish, dt);
        for person in &mut self.people {
            let held = person.tool.and_then(|item| assets.ids.items[item as usize]);
            if let Some(Shown { outfit, root, there }) = person.shown {
                submit_actor(&mut person.vis, outfit, held, assets, root, root, vec4(there, 0.0, 0.0, 0.0), out);
                person.vis.after_draw(root);
            }
        }
    }

    /// Everybody's pose for this frame.
    fn step(&mut self, ground: &Ground, wish: &Wish, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        let back = wish.page == LobbyPage::Locker && wish.part == LockerPart::Back;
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
            // on the other pages the player is alone; his friends stay where they are and only fade
            let seen = index == 0 || wish.page == LobbyPage::Play;
            person.stand(discs::middle(ground, index), ground.yaw + TURN[index], turned, outfit, seen, dt);
        }
    }
}

/// Where he looks to see the pointer (yaw, pitch against his body) when he is turned by `turned` from the camera.
/// None: it is behind him.
fn gaze(pointer: Vec2, turned: f32) -> Option<Vec2> {
    // he faces the viewer: the right side of the picture is at his left
    let yaw = pointer.x * GAZE.x - math::wrap_angle(turned);
    let near = 1.0 - math::smoothstep(SHOULDER.0, SHOULDER.1, yaw.abs());
    (near > 0.0).then(|| vec2(yaw, -pointer.y * GAZE.y) * near)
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
        let tool = own.then_some(ItemKind::Pickaxe);
        vis.anim.set_item(tool);
        vis.anim.menu_carry(CARRY[index]);
        vis.anim.menu_stance(STANCE[index]);
        vis.anim.set_menu(true);
        for _ in 0..(HEAD_START[index] / CATCH_UP) as usize {
            vis.anim.update(&at_ease(yaw + TURN[index], 0.0, tool), CATCH_UP, 0, &|_, _| 0.0);
        }
        Person { vis, tool, since: if own { JOIN } else { 0.0 }, there: own as u8 as f32, shown: None }
    }

    /// One frame at `middle`, facing `yaw` and turned by `turned` more. `outfit` None: nobody is here any more.
    /// Not `seen`: he is here, but not in this picture.
    #[allow(clippy::too_many_arguments)]
    fn stand(&mut self, middle: Vec3, yaw: f32, turned: f32, outfit: Option<u8>, seen: bool, dt: f32) {
        let on = outfit.is_some() && seen;
        self.there = math::saturate(self.there + if on { dt / APPEAR } else { -dt / LEAVE });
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
        self.vis.anim.set_menu(speed < 0.05);
        self.vis.anim.set_menu_outfit(outfit);
        // the turntable carries him: his own feet know nothing of the turn
        let steps = |x: f32, z: f32| if vec2(x, z - left).length() < DISC.0 { 0.0 } else { -DISC.1 };
        self.vis.anim.update(&at_ease(yaw, speed, self.tool), dt, 0, &steps);
        let turn = Mat4::from_rotation_y(yaw + turned);
        let root = Mat4::from_translation(middle) * turn * Mat4::from_translation(Vec3::Z * left);
        self.shown = Some(Shown { outfit, root, there: self.there });
    }
}

/// Metres that somebody who set out `since` seconds ago has left to the middle of his disc, and his speed there.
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
        hold: if tool.is_some() { Hold::Pickaxe } else { Hold::Empty },
        action_t: 1.0,
        ..Default::default()
    }
}

/// The player's disc under the mouse: it goes with the hand, swings on a little, and comes back to the front later.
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
