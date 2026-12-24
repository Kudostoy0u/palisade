//! The scene of the lobby (docs/HOME.md): the player on a glowing disc, three metal discs behind him, a far backdrop.
//!
//! [`Hall::draw`] builds one frame and returns its camera; [`Hall::mark`] tells the interface where the discs are.
//! What stands where is in `discs`, who stands there in `figures`, how it is seen in `camera`, its light in `light`
//! and the place behind it in `backdrop`.
mod backdrop;
mod camera;
mod discs;
mod figures;
mod light;

use crate::assets::Assets;
use pal_core::{math, scene::*, *};

/// Where the lobby stands on the island.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ground {
    /// Middle of the player's disc, on its standing surface.
    pub floor: Vec3,
    /// Where he looks: towards the camera.
    pub yaw: f32,
}

impl Ground {
    /// `right` and `back` in metres as the camera sees them, `up` from the discs' surface.
    pub fn at(&self, right: f32, back: f32, up: f32) -> Vec3 {
        // he faces the camera, so the right side of the picture is his left
        self.floor - math::yaw_right(self.yaw) * right - math::yaw_dir(self.yaw) * back + Vec3::Y * up
    }

    /// The direction the camera looks in.
    pub fn view(&self) -> f32 {
        self.yaw + std::f32::consts::PI
    }
}

/// Somebody who came onto one of the three free discs.
#[derive(Clone, Debug, PartialEq)]
pub struct Guest {
    pub outfit: u8,
    pub card: DiscGuest,
}

/// By disc, 1 to 3.
pub type Guests = [Option<Guest>; PLACES - 1];

/// What the lobby shows this frame.
pub struct Wish<'a> {
    pub page: LobbyPage,
    /// The open part of the Locker; the figure shows it off while that page is open.
    pub part: LockerPart,
    pub outfit: u8,
    /// Index in [`BACKDROPS`].
    pub backdrop: u8,
    pub guests: &'a Guests,
    /// The pointer, -1 to 1 in both directions.
    pub pointer: Vec2,
    /// Width by height of the picture.
    pub aspect: f32,
}

pub struct Hall {
    /// The place of the first backdrop, and the one that is shown.
    field: Ground,
    ground: Ground,
    /// A place on trial, see [`Hall::try_place`].
    trial: Option<Ground>,
    figures: figures::Figures,
    lens: camera::Lens,
    glow: discs::Glow,
}

impl Hall {
    /// `spot` = clear, level ground near the island's lobby point.
    pub fn new(assets: &Assets, spot: Vec3, yaw: f32) -> Hall {
        let ground = backdrop::ground(assets, spot, yaw);
        Hall { field: ground, ground, trial: None, figures: figures::Figures::new(yaw), lens: Default::default(), glow: Default::default() }
    }

    /// Shows the lobby in front of any other place, to choose backdrops (script command `outlook`).
    pub fn try_place(&mut self, eye: Vec3, yaw: f32) {
        self.trial = Some(backdrop::before(eye, yaw));
    }

    /// The player pulls his figure round, radians.
    pub fn turn(&mut self, angle: f32) {
        self.figures.turn(angle);
    }

    /// The outfit was changed.
    pub fn celebrate(&mut self) {
        self.figures.celebrate();
    }

    /// The match begins: the ring of light answers.
    pub fn pulse(&mut self) {
        self.glow.pulse();
    }

    pub fn draw(&mut self, assets: &Assets, wish: &Wish, dt: f32, time: f32, out: &mut FrameScene) -> Camera {
        let ground = self.trial.or_else(|| backdrop::outlook(wish.backdrop)).unwrap_or(self.field);
        if ground != self.ground {
            self.ground = ground;
            out.cut = true;
        }
        backdrop::draw(assets, &self.ground, wish.backdrop, time, out);
        self.glow.draw(assets, &self.ground, wish.guests, dt, time, out);
        self.figures.draw(assets, &self.ground, wish, dt, out);
        light::draw(&self.ground, wish.backdrop, self.glow.strength(time), out);
        self.lens.shot(&self.ground, wish, dt)
    }

    /// Where the discs are and who stands on them.
    pub fn mark(&self, guests: &Guests, discs: &mut [DiscView; PLACES]) {
        for (index, disc) in discs.iter_mut().enumerate() {
            let feet = discs::middle(&self.ground, index);
            disc.feet = Some(feet);
            disc.head = Some(feet + Vec3::Y * figures::PLATE_HEIGHT);
            if let Some(guest) = index.checked_sub(1).and_then(|at| guests.get(at)) {
                disc.who = guest.as_ref().map(|guest| guest.card.clone());
            }
        }
    }
}
