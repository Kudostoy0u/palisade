//! The places of a team on the home screen: up to three figures beside the player's own, and the camera
//! that has them all in the picture. The scene around them (Courier, locker, light) is in `lobby.rs`.
//!
//! Every frame: [`Places::show`] says who is there, [`Places::draw`] puts them on the island,
//! [`Places::shot`] gives the camera and [`Places::mark`] tells the interface where the plates belong.
use crate::{assets::Assets, scene::*};
use pal_core::{math, scene::*, *};

/// Metres to the right in the picture and back from the player, for the second, third and fourth place.
/// Nobody stands straight in line, and nobody hides the locker's glow or a neighbour.
const BESIDE: [Vec2; PLACES - 1] = [vec2(1.00, 0.70), vec2(1.85, 0.40), vec2(2.95, 0.80)];
/// Turned a little towards the player (radians). Different for each: it also seeds the idle movements.
const TURN: [f32; PLACES - 1] = [0.10, 0.17, 0.24];
/// Seconds of standing already behind them, so that no two ever shift their weight together.
const HEAD_START: [f32; PLACES - 1] = [3.1, 7.4, 12.2];
const HEAD_START_STEP: f32 = 0.1;
/// How fast the camera follows a change of team size, per second.
const FOLLOW: f32 = 5.0;

/// Where the camera of the home screen stands, metres. `left` = how far left of the player it aims.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Shot {
    pub distance: f32,
    pub height: f32,
    pub left: f32,
}

const SOLO: Shot = Shot { distance: 4.7, height: 0.98, left: 1.05 };
const TEAM: Shot = Shot { distance: 8.2, height: 1.08, left: 0.95 };

impl Shot {
    fn toward(self, other: Shot, share: f32) -> Shot {
        Shot {
            distance: math::lerp(self.distance, other.distance, share),
            height: math::lerp(self.height, other.height, share),
            left: math::lerp(self.left, other.left, share),
        }
    }
}

#[derive(Default)]
pub struct Places {
    shown: Vec<PlaceView>,
    figures: Vec<ActorVis>,
    /// Ground under each place, the player's own first.
    feet: [Vec3; PLACES],
    /// 0 = alone, 1 = the camera of a team. Starts on its goal, moves only when the choice changes.
    wide: Option<f32>,
}

impl Places {
    /// Who stands on which place, the player first.
    pub fn show(&mut self, places: Vec<PlaceView>) {
        self.shown = places;
    }

    /// How many places the team has, the player's own included; empty ones count.
    pub fn people(&self) -> usize {
        self.shown.len()
    }

    /// Who stands beside the player: number of the place (1 to 3) and outfit. Empty places are left out.
    pub fn mates(&self) -> impl Iterator<Item = (usize, u8)> + '_ {
        let others = self.shown.iter().enumerate().skip(1);
        others.filter(|(_, place)| place.kind.stands()).map(|(index, place)| (index, place.outfit))
    }

    pub fn shot(&self) -> Shot {
        let wide = self.wide.unwrap_or(0.0);
        SOLO.toward(TEAM, wide * wide * (3.0 - 2.0 * wide))
    }

    /// `spot` = the player's feet, `yaw` = where he looks (towards the camera).
    pub fn draw(&mut self, assets: &Assets, spot: Vec3, yaw: f32, dt: f32, out: &mut FrameScene) {
        let goal = if self.people() > 1 { 1.0 } else { 0.0 };
        let wide = self.wide.get_or_insert(goal);
        *wide += (goal - *wide) * (1.0 - (-FOLLOW * dt).exp());
        self.feet = standing(assets, spot, yaw);
        while self.figures.len() < BESIDE.len() {
            self.figures.push(waiting(self.figures.len(), yaw));
        }
        let mates: Vec<(usize, u8)> = self.mates().collect();
        for (index, outfit) in mates {
            let (Some(figure), Some(turn)) = (self.figures.get_mut(index - 1), TURN.get(index - 1)) else { continue };
            let face = yaw + turn;
            let root = Mat4::from_translation(self.feet[index]) * Mat4::from_rotation_y(face);
            pose(assets, figure, outfit, root, face, dt);
            let pickaxe = assets.ids.racks.pickaxe(outfit, &figure.wear);
            crate::connect::hair::comb_at_home(figure, assets, outfit, root, dt);
            submit_actor(figure, outfit, pickaxe, assets, root, root, vec4(1.0, 0.0, 0.0, 0.0), out);
            figure.after_draw(root);
        }
    }

    /// Writes the position of every place into the view the interface gets.
    pub fn mark(&self, places: &mut [PlaceView]) {
        for (place, feet) in places.iter_mut().zip(self.feet) {
            place.feet = Some(feet);
        }
    }
}

/// The ground under all four places.
fn standing(assets: &Assets, spot: Vec3, yaw: f32) -> [Vec3; PLACES] {
    let ground = &assets.world.terrain.hf;
    // He faces the camera, so the right side of the picture is his left.
    let (right, back) = (-math::yaw_right(yaw), -math::yaw_dir(yaw));
    let mut feet = [spot; PLACES];
    for (place, beside) in feet.iter_mut().skip(1).zip(BESIDE) {
        let at = spot + right * beside.x + back * beside.y;
        *place = vec3(at.x, ground.height(at.x, at.z), at.z);
    }
    feet
}

/// Standing still with the pickaxe, as the player's own figure does.
fn at_ease(face: f32) -> AnimInput {
    AnimInput {
        mode: MoveMode::Ground,
        yaw: face,
        aim_pitch: 0.04,
        grounded: true,
        hold: Hold::Pickaxe,
        action_t: 1.0,
        ..Default::default()
    }
}

/// A figure that has been standing there for a while.
fn waiting(index: usize, yaw: f32) -> ActorVis {
    let mut figure = ActorVis::lobby();
    figure.anim.set_menu(true);
    let steps = (HEAD_START[index] / HEAD_START_STEP) as usize;
    for _ in 0..steps {
        figure.anim.update(&at_ease(yaw + TURN[index]), HEAD_START_STEP, 0, &|_, _| 0.0);
    }
    figure
}

fn pose(assets: &Assets, figure: &mut ActorVis, outfit: u8, root: Mat4, face: f32, dt: f32) {
    let ground = &assets.world.terrain.hf;
    let inverse = root.inverse();
    let floor = |x: f32, z: f32| {
        let at = root.transform_point3(vec3(x, 0.0, z));
        inverse.transform_point3(vec3(at.x, ground.height(at.x, at.z), at.z)).y
    };
    figure.anim.set_menu_outfit(outfit);
    figure.anim.update(&at_ease(face), dt.min(0.1), 0, &floor);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alone_is_the_picture_of_old() {
        assert_eq!(Places::default().shot(), SOLO);
        assert_eq!((SOLO.distance, SOLO.height, SOLO.left), (4.7, 0.98, 1.05));
    }

    #[test]
    fn nobody_stands_inside_a_neighbour() {
        let mut all = vec![Vec2::ZERO];
        all.extend(BESIDE);
        for (index, place) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert!(place.distance(*other) > 0.9, "{place} and {other}");
            }
        }
    }

    /// Half the width of a figure with his tool, metres.
    const ELBOW_ROOM: f32 = 0.55;

    /// On the real island nothing taller than a boot stands on a place or between it and the camera, and the
    /// ground is level enough for one row of plates. Slow (it loads the world), so:
    /// `cargo test --release -p pal_app -- --ignored four_find_room --nocapture`
    #[test]
    #[ignore]
    fn four_find_room_on_the_island() {
        let options = crate::cli::Opts::default();
        let paths = crate::paths::Paths::resolve();
        let (assets, _) = crate::assets::load(&options, &paths, &Default::default()).expect("assets");
        let mut lobby = crate::lobby::Lobby::new(&assets);
        let squad = MatchMode { team: TeamSize::Squad, build: true };
        let home = HomeView::offline(squad, Default::default(), 50, 0, 4);
        lobby.places.show(home.places);
        let mut scene = FrameScene::default();
        let camera = lobby.build(&assets, 0, Vec2::ZERO, 0.016, 0.0, &mut scene);
        let ground = &assets.world.terrain.hf;
        let below = ground.height(camera.pos.x, camera.pos.z);
        println!("camera {} is {:.2} m above the ground", camera.pos, camera.pos.y - below);
        assert_eq!(scene.skinned.len(), PLACES);
        let feet = lobby.places.feet;
        for (index, place) in feet.iter().enumerate() {
            println!("place {index} at {place}, {:+.2} m to the first", place.y - feet[0].y);
            assert!((place.y - feet[0].y).abs() < 0.25);
        }
        for object in &assets.world.objects {
            let bounds = assets.reg.asset(object.mesh);
            if (bounds.max.y - bounds.min.y) * object.scale < 0.5 {
                continue;
            }
            let (min, max) = (bounds.min * object.scale, bounds.max * object.scale);
            let reach = vec2(max.x.max(-min.x), max.z.max(-min.z)).length();
            for (index, place) in feet.iter().enumerate() {
                let (from, to) = (vec2(camera.pos.x, camera.pos.z), vec2(place.x, place.z));
                let centre = vec2(object.pos.x, object.pos.z);
                let share = ((centre - from).dot(to - from) / (to - from).length_squared()).clamp(0.0, 1.0);
                let gap = centre.distance(from.lerp(to, share)) - reach;
                assert!(gap > ELBOW_ROOM, "place {index}: {} is {gap:.2} m from the view", bounds.name);
            }
        }
    }
}
