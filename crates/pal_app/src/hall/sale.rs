//! What is for sale, in the lobby's 3D picture: on the Shop page the chosen thing turns over the player's disc.
//!
//! The interface decides what is shown and how far the player has turned it (`pal_ui::ShopStand`). A glider is
//! shown as it is used: the player's own figure hangs under it. A gesture is performed by the figure, to the end and
//! again after a breath; everything else is worn or held.
//! [`shot`] is the camera of the page: it keeps the thing in the space that tiles and card leave free.
use super::camera::Shot;
use super::{Ground, Wish};
use crate::assets::Assets;
use crate::scene::{lin, submit_actor, ActorVis};
use pal_core::{math, scene::*, *};
use pal_ui::ShopStand;
use std::f32::consts::{PI, TAU};

/// The free space of the page in the interface's units, on a picture 832 units high: right of the tiles, below
/// the bar, above the card with the price. See `pal_ui/src/lobby/shop.rs`.
const PICTURE: f32 = 832.0;
const FREE_LEFT: f32 = 784.0;
const FREE_MARGIN: f32 = 32.0;
const FREE_TOP: f32 = 80.0;
const FREE_FOOT: f32 = 582.0;
/// Pictures narrower than this show the page smaller instead of cutting it.
const NARROW: f32 = 1280.0 / PICTURE;

const FIELD_OF_VIEW: f32 = 0.50;
/// Lens above the disc, metres.
const EYE: f32 = 1.9;
/// Metres of the feet above the disc when the figure hangs.
const HANG: f32 = 0.40;
/// Radians per second.
const TURNING: f32 = 0.32;
/// The thing starts three quarters towards the camera, where cloth and figure both show.
const FIRST_LOOK: f32 = 0.55;
/// What is worn on the back starts from behind, and swings so far to both sides (radians): turned round it would be
/// hidden half the time.
const BACK_LOOK: f32 = PI - 0.55;
const BACK_SWING: f32 = 0.8;
/// Another choice brings the best side to the front, this fast (per second), and leaves it there for some seconds
/// before the turning goes on.
const TO_FRONT: f32 = 9.0;
const FRONT_TIME: f32 = 2.2;
/// Seconds the new thing takes to settle after another was chosen.
const ARRIVE: f32 = 0.28;
/// Seconds of the leap after buying.
const LEAP: f32 = 0.9;
/// A canvas is bought for its upper side: some seconds after it was chosen the glider dips once towards the
/// camera, so far (radians), and comes back.
const DIP: f32 = 0.80;
const DIP_FROM: f32 = 1.0;
const DIP_TIME: f32 = 3.4;
/// Seconds at ease before a gesture begins and between two performances; rounds of a repeating one.
const BREATH: f32 = 0.9;
const ROUNDS: f32 = 2.0;
/// A gesture is seen best nearly from the front, and does not turn by itself.
const GESTURE_LOOK: f32 = 0.30;
/// Metres of disc under his feet: what a gesture drives into the ground does not come out below. As in `figures`.
const DISC_THICK: f32 = 0.06;
/// Metres from the player's disc to the middle of the second piece of deck. The first one ends 4 m in front of
/// him and has the same edge; a finger's width between them keeps the edges from lying in one another.
const MORE_DECK: f32 = 8.06;

/// The chosen thing, for one frame.
#[derive(Clone, Copy)]
pub struct Sale<'a> {
    pub store: &'a StoreView,
    pub shown: ShopStand,
    /// Linear canvas and trim of the glider that the player uses now.
    pub canvas: [Vec4; 2],
    /// What he wears now.
    pub wear: Wear,
    /// Reduced motion.
    pub still: bool,
}

impl Sale<'_> {
    fn row(&self) -> Option<&WareRow> {
        self.shown.id.and_then(|id| self.store.row(id))
    }

    /// The player's own things with the chosen one among them. An outfit stands there as it is issued.
    fn wear(&self) -> Wear {
        match self.row().map(|row| row.ware) {
            Some(Ware::Outfit(_) | Ware::OutfitColours(_)) => Wear::default(),
            Some(Ware::Pickaxe(number)) => Wear { pickaxe: Some(number), ..self.wear },
            Some(Ware::Glider(number)) => Wear { glider: Some(number), ..self.wear },
            Some(Ware::Back(number)) => Wear { back: Some(number), ..self.wear },
            Some(Ware::Paint(_) | Ware::Gesture(_)) | None => self.wear,
        }
    }

    /// Radians from facing the camera at which the chosen thing is seen best.
    fn best_side(&self) -> f32 {
        match self.row().map(|row| row.ware) {
            Some(Ware::Back(_)) => BACK_LOOK,
            Some(Ware::Gesture(_)) => GESTURE_LOOK,
            _ => FIRST_LOOK,
        }
    }

    fn on_the_back(&self) -> bool {
        self.row().is_some_and(|row| matches!(row.ware, Ware::Back(_)))
    }

    /// The gesture that is shown.
    fn gesture(&self) -> Option<Emote> {
        match self.row()?.ware {
            Ware::Gesture(gesture) => Some(gesture).filter(|gesture| gesture.lacks_on_home().is_none()),
            _ => None,
        }
    }

    /// Does the figure hang under this ware instead of standing on his disc?
    pub fn hangs(&self) -> bool {
        self.row().is_none_or(|row| matches!(row.ware, Ware::Glider(_) | Ware::Paint(_)))
    }
}

/// What must fit into the free space: metres wide and high, and the middle of it above the disc.
struct Room {
    size: Vec2,
    middle: f32,
}

/// The stock glider, on which canvases are shown.
const WING: Room = Room { size: vec2(4.3, 3.9), middle: HANG + 1.55 };
/// The gliders with a shape of their own stand higher; a test measures every one of them.
const OWN_WING: Room = Room { size: vec2(4.55, 5.2), middle: 2.9 };
const FIGURE: Room = Room { size: vec2(1.8, 2.3), middle: 0.98 };
/// Arms go up and to the sides.
const PERFORMER: Room = Room { size: vec2(2.3, 2.6), middle: 1.12 };

/// The camera for the Shop page.
pub fn shot(wish: &Wish) -> Shot {
    let ware = wish.sale.as_ref().and_then(|sale| sale.row()).map(|row| row.ware);
    let room = match ware {
        Some(Ware::Glider(_)) => OWN_WING,
        Some(Ware::Paint(_)) | None => WING,
        Some(Ware::Gesture(_)) => PERFORMER,
        Some(Ware::Outfit(_) | Ware::OutfitColours(_) | Ware::Pickaxe(_) | Ware::Back(_)) => FIGURE,
    };
    let width = PICTURE * wish.aspect.max(NARROW);
    let free = vec2(width - FREE_MARGIN - FREE_LEFT, FREE_FOOT - FREE_TOP);
    let metres_per_unit = (room.size / free).max_element();
    let half = (FIELD_OF_VIEW * 0.5).tan();
    let across = (FREE_LEFT + free.x * 0.5) / width;
    // the lens looks past the thing, which brings it nearer than straight ahead
    let aside = ((2.0 * across - 1.0) * width / PICTURE * half).atan();
    let distance = PICTURE * metres_per_unit / (2.0 * half * aside.cos());
    // the middle of the thing lies in the middle of the free space
    let above = (0.5 - (FREE_TOP + free.y * 0.5) / PICTURE) * 2.0 * half;
    let tilt = ((room.middle - EYE) / distance).atan() - above.atan();
    Shot { distance, height: EYE, tilt, across, fov: FIELD_OF_VIEW }
}

pub struct Stand {
    figure: ActorVis,
    turned: f32,
    /// How far the player had turned the last thing when this one was chosen.
    by_hand: f32,
    /// The chosen thing, and whether the player chose it himself.
    shown: (Option<&'static str>, bool),
    since: f32,
    /// Seconds a back piece has been swinging.
    swung: f32,
    glider: Option<Mat4>,
    /// What is heard of the gesture: its second in the first performance.
    heard: Option<(Emote, f32)>,
}

/// How the figure is drawn in this frame.
struct Pose {
    outfit: u8,
    canvas: [Vec4; 2],
    hangs: bool,
    face: f32,
    leap: f32,
    /// Radians towards the camera.
    dip: f32,
    /// One of `pal_gear::gliders`, counted from 1.
    glider: Option<u8>,
    /// The gesture for sale, and its second while it is performed.
    gesture: Option<(Emote, Option<f32>)>,
}

impl Stand {
    pub fn new() -> Stand {
        let mut figure = ActorVis::lobby();
        figure.anim.set_menu(true);
        figure.anim.set_emote_floor(Some(DISC_THICK));
        Stand { figure, turned: 0.0, by_hand: 0.0, shown: (None, false), since: 0.0, swung: 0.0, glider: None, heard: None }
    }

    /// The gesture and its second as far as it makes sounds: once each time the player chooses it.
    pub fn heard(&self) -> Option<(Emote, f32)> {
        self.heard
    }

    /// Draws the chosen thing. While the page is closed it goes back to its best side.
    pub fn draw(&mut self, assets: &Assets, ground: &Ground, wish: &Wish, dt: f32, out: &mut FrameScene) {
        more_deck(assets, ground, out);
        let Some(sale) = &wish.sale else {
            (self.turned, self.by_hand, self.shown, self.since) = (0.0, 0.0, (None, false), 0.0);
            (self.glider, self.heard) = (None, None);
            return;
        };
        let gesture = sale.gesture();
        if sale.shown.id != self.shown.0 {
            // on the shorter way round to the front, from where it stands now
            let now = self.turned + sale.shown.turn - self.by_hand;
            self.turned = if sale.still { 0.0 } else { (now + PI).rem_euclid(TAU) - PI };
            (self.since, self.swung, self.by_hand) = (0.0, 0.0, sale.shown.turn);
        } else if gesture.is_some() && sale.shown.picked && !self.shown.1 {
            // it was there before he chose it: it begins anew, and is heard
            self.since = 0.0;
        }
        self.shown = (sale.shown.id, sale.shown.picked);
        self.since += dt;
        // it stands still while the button is held
        if self.since < FRONT_TIME {
            self.turned *= (-TO_FRONT * dt).exp();
        } else if !sale.still && sale.shown.hold == 0.0 && gesture.is_none() {
            if sale.on_the_back() {
                self.swung += dt;
                self.turned = swing(self.swung);
            } else {
                self.turned += TURNING * dt;
            }
        }
        let row = sale.row();
        let hangs = sale.hangs();
        let canvas = row.filter(|_| hangs).and_then(|row| row.colours).map_or(sale.canvas, linear);
        let outfit = match row.map(|row| row.ware) {
            Some(Ware::Outfit(index)) => index,
            _ => wish.outfit,
        };
        self.figure.wear = sale.wear();
        let leap = sale.shown.bought.filter(|_| !sale.still).map_or(0.0, |age| bounce(age / LEAP));
        let face = ground.yaw + sale.best_side() + self.turned + sale.shown.turn - self.by_hand;
        let glider = match row.map(|row| row.ware) {
            Some(Ware::Glider(number)) => Some(number),
            _ => None,
        };
        let dip = if hangs && !sale.still { DIP * dip(self.since) } else { 0.0 };
        let now = gesture.map(|gesture| (gesture, performance(gesture, self.since)));
        self.heard = now.and_then(|(gesture, at)| at.filter(|(_, first)| *first && sale.shown.picked).map(|(t, _)| (gesture, t)));
        let gesture = now.map(|(gesture, at)| (gesture, at.map(|(t, _)| t)));
        self.figure(assets, ground, Pose { outfit, canvas, hangs, face, leap, dip, glider, gesture }, dt, out);
        light(ground, sale.shown.bought, dip / DIP, out);
    }

    fn figure(&mut self, assets: &Assets, ground: &Ground, pose: Pose, dt: f32, out: &mut FrameScene) {
        let Pose { outfit, hangs, face, leap, dip, gesture, .. } = pose;
        let lift = if hangs { HANG + 0.22 * leap } else { 0.0 };
        let middle = ground.at(0.0, 0.0, WING.middle);
        let towards_camera = Quat::from_axis_angle(math::yaw_right(ground.yaw), -dip);
        let dipped = Mat4::from_translation(middle) * Mat4::from_quat(towards_camera) * Mat4::from_translation(-middle);
        let root = dipped * Mat4::from_translation(ground.at(0.0, 0.0, lift)) * Mat4::from_rotation_y(face);
        let mode = if hangs { MoveMode::Glide } else { MoveMode::Ground };
        let empty = hangs || gesture.is_some();
        let hold = if empty { Hold::Empty } else { Hold::Pickaxe };
        let emote = gesture.and_then(|(emote, t)| Some(EmotePose { emote, t: t?, second: false }));
        let crouch = emote.is_some_and(|pose| pose.emote.def().crouch);
        let input =
            AnimInput { mode, yaw: face, grounded: !hangs, hold, action_t: 1.0, emote, crouch, ..Default::default() };
        self.figure.anim.set_menu(emote.is_none());
        self.figure.anim.update(&input, dt.min(0.1), 0, &|_, _| 0.0);
        let item = if empty { None } else { assets.ids.racks.pickaxe(outfit, &self.figure.wear) };
        submit_actor(&mut self.figure, outfit, item, assets, root, root, vec4(1.0, 0.0, 0.0, 0.0), out);
        self.figure.after_draw(root);
        self.wing(assets, root, pose, out);
    }

    fn wing(&mut self, assets: &Assets, root: Mat4, pose: Pose, out: &mut FrameScene) {
        // a glider for sale is a mesh of its own, a canvas is shown on the stock glider
        let own = pose.glider.and_then(|number| pal_gear::gliders::ALL.get(usize::from(number).checked_sub(1)?));
        let mesh = own.and_then(|glider| assets.reg.get(glider.whole)).or(assets.ids.glider);
        let Some(mesh) = mesh.filter(|_| pose.hangs) else {
            self.glider = None;
            return;
        };
        // another canvas is shaken out: it starts a little folded and fills
        let filled = math::smoothstep(0.0, 1.0, (self.since / ARRIVE).min(1.0));
        let open = vec3(0.86 + 0.14 * filled, 0.70 + 0.30 * filled + 0.10 * pose.leap, 0.90 + 0.10 * filled);
        let place = root * self.figure.anim.glider_xform() * Mat4::from_scale(open);
        let mut wing = Instance::new(place);
        wing.prev = self.glider.unwrap_or(place);
        if own.is_none() {
            [wing.tint, wing.tint2] = pose.canvas;
        }
        self.glider = Some(place);
        out.instances.push((mesh, wing));
    }
}

/// The deck goes on under the camera. The lens of this page stands high and far off and would look past the front
/// edge; the other pages see too little of the floor to show this piece. It is always there, so that nothing
/// appears while the camera glides.
fn more_deck(assets: &Assets, ground: &Ground, out: &mut FrameScene) {
    if let Some(stage) = assets.reg.get("lobby/stage") {
        let turned = Mat4::from_rotation_y(ground.yaw + std::f32::consts::PI);
        let place = Mat4::from_translation(ground.at(0.0, -MORE_DECK, 0.0)) * turned;
        out.instances.push((stage, Instance::new(place)));
    }
}

/// How far a back piece has swung from its best side, radians. It sets out as fast as everything else turns.
fn swing(seconds: f32) -> f32 {
    BACK_SWING * (seconds * TURNING / BACK_SWING).sin()
}

/// The second of a gesture `since` seconds after it was chosen, and whether this is the first performance. None: he
/// stands at ease before it and between two.
fn performance(gesture: Emote, since: f32) -> Option<(f32, bool)> {
    let def = gesture.def();
    let long = def.enter + def.seconds * if def.loops { ROUNDS } else { 1.0 };
    let whole = BREATH + long;
    let t = since.max(0.0) % whole - BREATH;
    (t >= 0.0).then_some((t, since < whole))
}

/// From 0 to 1 and back, once.
fn dip(since: f32) -> f32 {
    let share = ((since - DIP_FROM) / DIP_TIME).clamp(0.0, 1.0);
    math::smoothstep(0.0, 0.35, share) * (1.0 - math::smoothstep(0.65, 1.0, share))
}

/// A warm lamp in front, so that the side towards the player is never the dark one; brighter after buying,
/// weaker while the canvas dips (0 to 1) and comes close to it.
fn light(ground: &Ground, bought: Option<f32>, dipped: f32, out: &mut FrameScene) {
    let glow = bought.map_or(0.0, |age| (1.0 - age / LEAP).clamp(0.0, 1.0));
    let color = vec3(1.0, 0.84, 0.64) * (2.0 + 2.5 * glow) * (1.0 - 0.8 * dipped);
    out.lights.push(PointLight { pos: ground.at(1.4, -2.8, 2.6), radius: 5.5, color });
}

/// Up, down, and a smaller one after it; 0 at both ends.
fn bounce(share: f32) -> f32 {
    let share = share.clamp(0.0, 1.0);
    (share * TAU).sin().abs() * (1.0 - share).powi(2) * 1.6
}

fn linear([main, trim]: [[u8; 3]; 2]) -> [Vec4; 2] {
    [lin(main), lin(trim)].map(|colour| colour.extend(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hall::camera::Lens;

    #[test]
    fn the_leap_starts_and_ends_on_the_disc() {
        assert!(bounce(0.0).abs() < 1e-3 && bounce(1.0).abs() < 1e-3 && bounce(9.0).abs() < 1e-3);
        assert!((0..100).all(|step| (0.0..=1.6).contains(&bounce(step as f32 / 99.0))));
    }

    /// A pack for sale is never hidden by the one who wears it.
    #[test]
    fn a_back_piece_stays_in_sight() {
        for step in 0..600 {
            let from_behind = BACK_LOOK + swing(step as f32 * 0.1) - PI;
            assert!(from_behind.abs() < 80.0_f32.to_radians(), "{from_behind}");
        }
    }

    /// Each gesture for sale is played to its end, then he stands at ease, then it comes again without a sound.
    #[test]
    fn a_gesture_is_performed_to_the_end_and_again() {
        for row in &pal_profile::stock::STOCK {
            let Ware::Gesture(gesture) = row.ware else { continue };
            let def = gesture.def();
            let long = def.enter + def.seconds * if def.loops { ROUNDS } else { 1.0 };
            assert_eq!(performance(gesture, BREATH * 0.5), None, "{}", row.id);
            let (last, first) = performance(gesture, BREATH + long - 0.01).expect("still performing");
            assert!(first && last > long - 0.02, "{}: ends at {last} of {long}", row.id);
            assert_eq!(performance(gesture, BREATH + long + BREATH * 0.5), None, "{}", row.id);
            assert!(performance(gesture, 2.0 * BREATH + long + 1.0).is_some_and(|(_, first)| !first), "{}", row.id);
        }
    }

    #[test]
    fn the_glider_dips_once() {
        assert!(dip(0.0) == 0.0 && dip(DIP_FROM + DIP_TIME) == 0.0 && dip(60.0) == 0.0);
        assert!((dip(DIP_FROM + DIP_TIME * 0.5) - 1.0).abs() < 1e-3);
    }

    /// Between bar and card, right of the tiles, whatever the shape of the window. The camera looks past the
    /// thing at an angle, which makes its outer side a little wider: that much of the margin may go.
    #[test]
    fn the_thing_hangs_in_the_free_space() {
        let ground = Ground { floor: vec3(40.0, 12.0, -90.0), yaw: 0.9 };
        for aspect in [1280.0 / 832.0, 16.0 / 9.0, 3440.0 / 1440.0] {
            let guests = [None, None, None];
            let (page, part, pointer) = (LobbyPage::Shop, LockerPart::Outfit, Vec2::ZERO);
            let (sale, guests) = (None, &guests);
            let wish = Wish { page, part, sale, outfit: 0, backdrop: 0, guests, pointer, aspect };
            let camera = Lens::default().shot(&ground, &wish, 0.016);
            let half = (camera.fov_y * 0.5).tan();
            let units = |right: f32, up: f32| {
                let seen = camera.rot.inverse() * (ground.at(right, 0.0, WING.middle + up) - camera.pos);
                let at = vec2(seen.x / (-seen.z * half * aspect), seen.y / (seen.z * half)) * 0.5 + 0.5;
                at * vec2(PICTURE * aspect, PICTURE)
            };
            let half = WING.size * 0.5;
            let (from, to) = (units(-half.x, half.y), units(half.x, -half.y));
            assert!(from.x > FREE_LEFT - 12.0 && to.x < PICTURE * aspect - FREE_MARGIN + 20.0, "{from} {to}");
            assert!(from.y > FREE_TOP - 12.0 && to.y < FREE_FOOT + 12.0, "{from} {to}");
        }
    }

    /// The camera leaves room for every glider while it turns once round, with the figure that hangs under it.
    #[test]
    fn every_glider_stays_in_the_picture() {
        let mut figure = ActorVis::lobby();
        figure.anim.set_menu(true);
        let input = AnimInput { mode: MoveMode::Glide, hold: Hold::Empty, action_t: 1.0, ..Default::default() };
        for _ in 0..120 {
            figure.anim.update(&input, 1.0 / 60.0, 0, &|_, _| 0.0);
        }
        let place = Mat4::from_translation(vec3(0.0, HANG, 0.0)) * figure.anim.glider_xform();
        let half = OWN_WING.size * 0.5;
        let (low, high) = (OWN_WING.middle - half.y, OWN_WING.middle + half.y);
        let mut outside = Vec::new();
        for glider in pal_gear::gliders::ALL {
            let mesh = glider.asm().0;
            let points = || mesh.verts.iter().map(|vertex| place.transform_point3(vertex.p()));
            let top = points().map(|p| p.y).fold(0.0, f32::max);
            let reach = points().map(|p| p.x.hypot(p.z)).fold(0.0, f32::max);
            if top > high || reach > half.x {
                outside.push((glider.name, top, reach));
            }
        }
        assert!(low < HANG && outside.is_empty(), "cut off: {outside:?}");
    }
}
