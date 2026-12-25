//! The glider the player has chosen, while that part of the Locker is open: his figure hangs under it over his disc,
//! as in the match. A glider that was just chosen unfolds once. The Shop shows its wares in `sale`.
use super::camera::Shot;
use super::{Ground, Wish};
use crate::assets::Assets;
use crate::scene::{submit_actor, ActorVis};
use crate::wings::{Air, Flier, Trail};
use pal_character::OUTFIT_NAMES;
use pal_core::{math, scene::*, *};
use pal_gear::gliders;

/// The free space of the page in the interface's units, on a picture 832 units high: right of the shelf, below the
/// bar. See `pal_ui/src/lobby/locker.rs`.
const PICTURE: f32 = 832.0;
const FREE_LEFT: f32 = 664.0;
const FREE_TOP: f32 = 84.0;
const FREE_FOOT: f32 = 796.0;
const FREE_MARGIN: f32 = 34.0;
/// Pictures narrower than this show the page smaller instead of cutting it.
const NARROW: f32 = 1280.0 / PICTURE;

const FIELD_OF_VIEW: f32 = 0.42;
/// Lens above the disc, metres: far under the wing, so that its lower side is seen and the empty deck lies flat.
const EYE: f32 = 0.75;
/// Metres of the feet above the disc.
const HANG: f32 = 0.25;

/// What must fit into the free space: metres to the left and right of the middle of the disc and above it, as the lens sees wing
/// and figure when they are not turned yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    left: f32,
    right: f32,
    top: f32,
}

/// Metres below the disc that belong to the picture as well.
const FOOT: f32 = 0.08;
/// The glider everybody begins with.
const STOCK: Room = room(1.95, 1.70, 4.30);
/// The others, in the order of `pal_gear::gliders::ALL`; a test measures every one of them.
const ROOMS: [Room; 9] = [
    room(2.08, 1.83, 4.44),
    room(2.24, 1.62, 4.28),
    room(2.28, 1.87, 4.79),
    room(1.55, 1.75, 5.40),
    room(2.18, 1.74, 4.97),
    room(2.19, 2.02, 4.77),
    room(2.18, 2.11, 5.04),
    room(2.52, 1.74, 4.61),
    room(2.15, 1.65, 5.11),
];

const fn room(left: f32, right: f32, top: f32) -> Room {
    Room { left, right, top }
}

/// For the glider the player has chosen, else the one of his outfit.
fn room_of(flier: &Flier) -> Room {
    let of_outfit = || {
        let name = gliders::of_set(OUTFIT_NAMES.get(flier.outfit as usize)?)?;
        gliders::ALL.iter().position(|glider| glider.name == name)
    };
    let index = match flier.choice {
        Some(number) => (number as usize).checked_sub(1),
        None => of_outfit(),
    };
    match index.and_then(|index| ROOMS.get(index)) {
        Some(room) => *room,
        None => STOCK,
    }
}

impl Default for Room {
    fn default() -> Room {
        STOCK
    }
}

impl Room {
    fn size(&self) -> Vec2 {
        vec2(self.left + self.right, self.top + FOOT)
    }

    /// Metres of its middle above the disc.
    fn middle(&self) -> f32 {
        (self.top - FOOT) * 0.5
    }
}
/// Three quarters towards the camera, radians.
const LOOK: f32 = 0.50;
/// Seconds in which a glider unfolds, then those in which it springs a little too far and back, and how far.
const OPEN: f32 = 0.5;
const SPRING: (f32, f32) = (0.2, 0.12);
/// Leaning from side to side in the wind: radians, and how often in a second.
const SWAY: (f32, f32) = (0.07, 0.11);
/// Speed the cloth believes in, m/s.
const WIND: f32 = 10.0;

/// The canvas on the stock glider.
#[derive(Clone, Copy, Default)]
pub struct Canvas {
    /// Linear, large areas and trim.
    pub colours: [Vec4; 2],
    /// The player has put it on himself; then it counts before the glider of his outfit.
    pub chosen: bool,
}

/// Is the player in the air instead of standing on his disc?
pub fn open(wish: &Wish) -> bool {
    wish.page == LobbyPage::Locker && wish.part == LockerPart::Glider
}

/// The camera for this part of the Locker: the whole wing fits beside the shelf. A small one is seen from nearer than a wide one.
pub fn shot(aspect: f32, room: Room) -> Shot {
    let width = PICTURE * aspect.max(NARROW);
    let free = vec2(width - FREE_MARGIN - FREE_LEFT, FREE_FOOT - FREE_TOP);
    let metres_per_unit = (room.size() / free).max_element();
    let half = (FIELD_OF_VIEW * 0.5).tan();
    // a wing that reaches further to one side moves the figure to the other
    let aside = (room.left - room.right) * 0.5 / metres_per_unit;
    let across = (FREE_LEFT + free.x * 0.5 + aside) / width;
    // the lens looks past the figure, which brings it nearer than straight ahead
    let aside = ((2.0 * across - 1.0) * width / PICTURE * half).atan();
    let distance = PICTURE * metres_per_unit / (2.0 * half * aside.cos());
    let above = (0.5 - (FREE_TOP + free.y * 0.5) / PICTURE) * 2.0 * half;
    let tilt = ((room.middle() - EYE) / distance).atan() - above.atan();
    Shot { distance, height: EYE, tilt, across, fov: FIELD_OF_VIEW }
}

/// How far open a glider is while it is still packed, see [`Air::open`].
const FOLDED: f32 = 0.42;

pub struct Flight {
    figure: ActorVis,
    pub canvas: Canvas,
    trail: Trail,
    /// Whose glider is in the picture (choice, outfit, canvas), and the seconds since it was chosen.
    shown: Option<(Option<u8>, u8, bool)>,
    room: Room,
    since: f32,
    before: Option<Mat4>,
}

impl Flight {
    pub fn new() -> Flight {
        let figure = ActorVis::lobby();
        Flight { figure, canvas: Default::default(), trail: Default::default(), shown: None, room: STOCK, since: 0.0, before: None }
    }

    pub fn dress(&mut self, wear: Wear) {
        self.figure.wear = wear;
    }

    /// What the lens has to show.
    pub fn room(&self) -> Room {
        self.room
    }

    /// `turned`: how far the player has pulled the figure round, radians.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(&mut self, assets: &Assets, ground: &Ground, wish: &Wish, turned: f32, dt: f32, time: f32, out: &mut FrameScene) {
        if !open(wish) {
            (self.shown, self.before) = (None, None);
            self.trail.end();
            return;
        }
        let flier = Flier { choice: self.figure.wear.glider, outfit: wish.outfit, bot: None, canvas: self.canvas.chosen };
        let whose = (flier.choice, flier.outfit, flier.canvas);
        if self.shown != Some(whose) {
            (self.shown, self.since, self.before) = (Some(whose), 0.0, None);
            self.trail.end();
            self.room = if assets.wings.of(flier).is_some() { room_of(&flier) } else { STOCK };
        }
        self.since += dt;

        let face = ground.yaw + LOOK + turned;
        let bank = SWAY.0 * (time * SWAY.1 * std::f32::consts::TAU).sin();
        let place = Mat4::from_translation(ground.at(0.0, 0.0, HANG)) * Mat4::from_rotation_y(face);
        let root = place * Mat4::from_rotation_z(bank);
        let input = AnimInput { mode: MoveMode::Glide, yaw: face, hold: Hold::Empty, action_t: 1.0, ..Default::default() };
        self.figure.anim.update(&input, dt.min(0.1), 0, &|_, _| 0.0);
        crate::connect::hair::comb_at_home(&mut self.figure, assets, wish.outfit, root, dt);
        submit_actor(&mut self.figure, wish.outfit, None, assets, root, root, vec4(1.0, 0.0, 0.0, 0.0), out);
        self.figure.after_draw(root);

        let grip = root * self.figure.anim.glider_xform();
        let unfolded = math::smoothstep(0.0, OPEN, self.since);
        let spring = ((self.since - OPEN) / SPRING.0).clamp(0.0, 1.0);
        let wide = math::lerp(FOLDED, 1.0, unfolded) + SPRING.1 * (spring * std::f32::consts::PI).sin();
        let air = Air { open: wide, bank, brake: 0.0, speed: WIND, lean: 0.0, time, dt };
        if !assets.wings.show(flier, grip, air, &mut self.trail, out) {
            self.stock(assets, grip, unfolded, out);
        }
    }

    /// The glider everybody begins with; its canvas carries the player's colours.
    fn stock(&mut self, assets: &Assets, grip: Mat4, unfolded: f32, out: &mut FrameScene) {
        let Some(mesh) = assets.ids.glider else { return };
        let size = vec3(0.4 + 0.6 * unfolded, 0.5 + 0.5 * unfolded, 0.6 + 0.4 * unfolded);
        let place = grip * Mat4::from_scale(size);
        let mut wing = Instance::new(place);
        wing.prev = self.before.replace(place).unwrap_or(place);
        [wing.tint, wing.tint2] = self.canvas.colours;
        out.instances.push((mesh, wing));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hall::camera::Lens;

    /// Every glider with the figure under it lies right of the shelf and below the bar, whatever the shape of the window, and at least
    /// one of its sides comes near the edge: the picture is as large as it can be.
    #[test]
    fn the_wing_fits_beside_the_shelf() {
        assert_eq!(ROOMS.len(), gliders::ALL.len());
        let mut figure = ActorVis::lobby();
        let input = AnimInput { mode: MoveMode::Glide, hold: Hold::Empty, action_t: 1.0, ..Default::default() };
        for _ in 0..120 {
            figure.anim.update(&input, 1.0 / 60.0, 0, &|_, _| 0.0);
        }
        let ground = Ground { floor: vec3(40.0, 12.0, -90.0), yaw: 0.9 };
        let mut wrong = vec![];
        for (glider, room) in gliders::ALL.iter().zip(ROOMS) {
            let mesh = glider.asm().0;
            let mut points = vec![ground.at(0.0, 0.0, 0.0)];
            for bank in [-SWAY.0, 0.0, SWAY.0] {
                let place = Mat4::from_translation(ground.at(0.0, 0.0, HANG));
                let turned = Mat4::from_rotation_y(ground.yaw + LOOK) * Mat4::from_rotation_z(bank);
                let grip = place * turned * figure.anim.glider_xform();
                points.extend(mesh.verts.iter().map(|vertex| grip.transform_point3(vertex.p())));
            }
            for aspect in [1280.0 / 832.0, 16.0 / 9.0, 3440.0 / 1440.0] {
                let guests = [None, None, None];
                let (page, part, pointer) = (LobbyPage::Locker, LockerPart::Glider, Vec2::ZERO);
                let wish = Wish { page, part, sale: None, outfit: 0, backdrop: 0, guests: &guests, pointer, aspect };
                let mut lens = Lens::default();
                lens.wing = room;
                let camera = lens.shot(&ground, &wish, 0.016);
                let half = (camera.fov_y * 0.5).tan();
                let units = |point: &Vec3| {
                    let seen = camera.rot.inverse() * (*point - camera.pos);
                    let at = vec2(seen.x / (-seen.z * half * aspect), seen.y / (seen.z * half)) * 0.5 + 0.5;
                    at * vec2(PICTURE * aspect, PICTURE)
                };
                let (from, to) = points.iter().map(units).fold((Vec2::MAX, Vec2::MIN), |(a, b), at| (a.min(at), b.max(at)));
                let free = [from.x - FREE_LEFT, PICTURE * aspect - to.x, from.y - FREE_TOP, FREE_FOOT + 14.0 - to.y];
                let near = free[0].min(free[2]);
                println!("{:<11} {aspect:.2}: left {:.0}, right {:.0}, above {:.0}, below {:.0}", glider.name, free[0], free[1], free[2], free[3]);
                if free.iter().any(|free| *free < 4.0) || near > 60.0 {
                    wrong.push((glider.name, aspect));
                }
            }
        }
        assert!(wrong.is_empty(), "cut off or too small: {wrong:?}");
    }
}
