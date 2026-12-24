//! The camera of the lobby: one shot for each page, and gliding from one to the next.
use super::{Ground, Wish};
use pal_core::{math, scene::Camera, *};

/// A long lens from far off: friends at the back stay large, and the backdrop comes near.
const FOV: f32 = 0.2916;
const NEAR: f32 = 0.3;
/// The camera glides to the next page like a spring without overshoot (1/s): off softly, most of the way in the 0.18 s
/// in which the pages change, and at rest shortly after.
const GLIDE: f32 = 20.0;
/// The spring is worked out in steps no longer than this, seconds.
const STEP: f32 = 1.0 / 120.0;
/// Metres the camera drifts with the pointer.
const DRIFT: Vec2 = vec2(0.22, 0.10);
const DRIFT_FOLLOW: f32 = 3.0;

/// Height of the lens above the discs, metres.
pub const EYE: f32 = 1.0;
/// Metres from the lens to the player on the Play page.
pub const DISTANCE: f32 = 9.6;

/// How a page sees the player.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shot {
    /// Metres from the lens to the player.
    distance: f32,
    /// Metres of the lens above the discs.
    height: f32,
    /// Radians, negative looks down.
    tilt: f32,
    /// Where the player stands across the picture: 0 left edge, 1 right edge.
    across: f32,
}

/// The player's feet at 88 % of the picture's height, his head at 23 %. The horizon lies behind his hips, so that heads
/// stand against the sky.
const PLAY: Shot = Shot { distance: DISTANCE, height: EYE, tilt: 0.008, across: 0.5 };
const LOCKER: Shot = Shot { distance: 8.7, height: EYE, tilt: -0.003, across: 0.745 };
const SHOP: Shot = Shot { distance: 9.0, height: EYE, tilt: 0.0, across: 0.80 };
const READING: Shot = Shot { distance: 10.0, height: EYE, tilt: 0.010, across: 0.82 };

fn wanted(page: LobbyPage) -> Shot {
    match page {
        LobbyPage::Play => PLAY,
        LobbyPage::Locker => LOCKER,
        LobbyPage::Shop => SHOP,
        LobbyPage::Quests | LobbyPage::Profile => READING,
    }
}

impl Shot {
    fn numbers(self) -> Vec4 {
        vec4(self.distance, self.height, self.tilt, self.across)
    }

    fn of(numbers: Vec4) -> Shot {
        Shot { distance: numbers.x, height: numbers.y, tilt: numbers.z, across: numbers.w }
    }
}

#[derive(Default)]
pub struct Lens {
    /// None until the first frame, which starts on its goal.
    shot: Option<Shot>,
    /// How fast its numbers change, per second.
    speed: Vec4,
    drift: Vec2,
}

impl Lens {
    fn glide(&mut self, from: Shot, goal: Shot, dt: f32) -> Shot {
        let (mut now, goal) = (from.numbers(), goal.numbers());
        let dt = dt.clamp(0.0, 0.1);
        let steps = (dt / STEP).ceil().max(1.0);
        let h = dt / steps;
        for _ in 0..steps as usize {
            self.speed += ((goal - now) * GLIDE * GLIDE - self.speed * 2.0 * GLIDE) * h;
            now += self.speed * h;
        }
        Shot::of(now)
    }

    pub fn shot(&mut self, ground: &Ground, wish: &Wish, dt: f32) -> Camera {
        let goal = wanted(wish.page);
        let shot = self.shot.map_or(goal, |shot| self.glide(shot, goal, dt));
        self.shot = Some(shot);
        self.drift = self.drift.lerp(wish.pointer, 1.0 - (-DRIFT_FOLLOW * dt).exp());
        let drift = self.drift * DRIFT;
        let pos = ground.at(drift.x, -shot.distance, shot.height - drift.y);
        // it keeps the player where he is while it drifts; positive yaw turns left
        let sideways = (drift.x / shot.distance).atan();
        let aside = ((2.0 * shot.across - 1.0) * wish.aspect * (FOV * 0.5).tan()).atan();
        let rot = math::look_rot(ground.view() + aside + sideways, shot.tilt + drift.y / shot.distance);
        Camera { pos, rot, fov_y: FOV, near: NEAR }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hall::discs;

    const GROUND: Ground = Ground { floor: vec3(40.0, 12.0, -90.0), yaw: 0.9 };
    /// The game's own window and a wide screen.
    const ASPECTS: [f32; 2] = [1.54, 16.0 / 9.0];

    /// Share of the picture from the left and from the top.
    fn seen(camera: &Camera, aspect: f32, point: Vec3) -> Vec2 {
        let local = camera.rot.inverse() * (point - camera.pos);
        let half = (camera.fov_y * 0.5).tan();
        vec2(local.x / (-local.z * half * aspect), local.y / (local.z * half)) * 0.5 + 0.5
    }

    fn camera(page: LobbyPage, aspect: f32) -> Camera {
        let guests = [None, None, None];
        let wish = Wish { page, part: LockerPart::Outfit, outfit: 0, backdrop: 0, guests: &guests, pointer: Vec2::ZERO, aspect };
        Lens::default().shot(&GROUND, &wish, 0.016)
    }

    #[test]
    fn the_player_stands_front_and_centre() {
        for aspect in ASPECTS {
            let camera = camera(LobbyPage::Play, aspect);
            let feet = seen(&camera, aspect, GROUND.floor);
            let head = seen(&camera, aspect, GROUND.at(0.0, 0.0, 1.85));
            assert!((feet.x - 0.5).abs() < 0.005 && (0.85..0.91).contains(&feet.y), "{feet}");
            assert!((0.62..0.68).contains(&(feet.y - head.y)), "{feet} {head}");
        }
    }

    #[test]
    fn four_people_stand_beside_each_other() {
        /// Half the width of somebody who holds something, metres.
        const HALF: f32 = 0.27;
        for aspect in ASPECTS {
            let camera = camera(LobbyPage::Play, aspect);
            let side = math::yaw_right(GROUND.yaw) * HALF;
            let edge = |index: usize, side: Vec3| seen(&camera, aspect, discs::middle(&GROUND, index) + side).x;
            let mut spans: Vec<_> = (0..PLACES).map(|index| (edge(index, side), edge(index, -side))).collect();
            spans.sort_by(|a, b| a.0.total_cmp(&b.0));
            assert!(spans.windows(2).all(|two| two[0].1 <= two[1].0), "somebody is covered: {spans:?}");
            assert!(spans[0].0 > 0.25 && spans[PLACES - 1].1 < 0.82, "under the panels: {spans:?}");
        }
    }

    #[test]
    fn the_camera_glides_and_does_not_swing_over() {
        for dt in [1.0 / 144.0, 1.0 / 60.0, 1.0 / 20.0] {
            let mut lens = Lens::default();
            lens.shot = Some(PLAY);
            let (mut now, mut time) = (PLAY, 0.0);
            let whole = LOCKER.across - PLAY.across;
            while time < 0.6 {
                let next = lens.glide(now, LOCKER, dt);
                assert!(next.across >= now.across - 1e-6 && next.across < LOCKER.across + 0.01 * whole, "{dt}: {next:?}");
                (now, time) = (next, time + dt);
                if time < 0.18 + dt && time >= 0.18 {
                    assert!((now.across - PLAY.across) / whole > 0.75, "{dt}: too slow, {now:?}");
                }
            }
            assert!((now.across - LOCKER.across).abs() < 0.002, "{dt}: {now:?}");
        }
    }

    #[test]
    fn other_pages_leave_room_on_the_left() {
        for page in [LobbyPage::Locker, LobbyPage::Shop, LobbyPage::Quests, LobbyPage::Profile] {
            let x = seen(&camera(page, 1.54), 1.54, GROUND.floor).x;
            assert!((0.72..0.86).contains(&x), "{page:?} {x}");
        }
    }
}
