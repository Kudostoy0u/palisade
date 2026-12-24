//! The home screen with a scripted pointer and with keys alone: mode picker and the places of a team.
use pal_core::{scene::Camera, *};
use pal_ui::*;

/// Pixels of a 1280 x 832 point screen at scale 2.
const SIZE: Vec2 = Vec2::new(2560.0, 1664.0);
const SCALE: f32 = 2.0;
/// Frames until everything has faded in.
const SETTLE: usize = 180;
/// The picker: left edge, middle of the row, width of one field, in points.
const PICKER: Vec2 = Vec2::new(434.0, 832.0 * 0.46 + 43.0);
const FIELD: f32 = 56.0;

struct Home {
    ui: Ui,
    hud: HudState,
    list: scene::UiDrawList,
}

impl Home {
    fn new(team: TeamSize, fill: [Fill; 3]) -> Home {
        let mode = MatchMode { team, build: true };
        let cam = Camera { pos: vec3(0.0, 1.3, 0.0), fov_y: 0.62, ..Default::default() };
        let mut hud = HudState { screen: Screen::Menu, size: SIZE, scale: SCALE, dt: 1.0 / 60.0, cam, ..Default::default() };
        hud.mouse = vec2(-9.0, -9.0);
        hud.home = HomeView::offline(mode, fill, 50, 0, 4);
        for (place, x) in hud.home.places.iter_mut().zip([1.48, 2.09, 0.96, 0.44]) {
            place.feet = Some(vec3(x, 0.0, -8.5));
        }
        let mut home = Home { ui: Ui::new().0, hud, list: Default::default() };
        for _ in 0..SETTLE {
            home.frame();
        }
        home
    }

    fn frame(&mut self) -> Vec<UiAction> {
        let actions = self.ui.frame(&self.hud, &mut self.list);
        self.hud.mouse_clicked = false;
        actions
    }

    fn click(&mut self, at: Vec2) -> Vec<UiAction> {
        self.hud.mouse = at * SCALE;
        let mut actions = self.frame();
        (self.hud.mouse_down, self.hud.mouse_clicked) = (true, true);
        actions.extend(self.frame());
        self.hud.mouse_down = false;
        actions.extend(self.frame());
        actions
    }

    fn key(&mut self, key: Nav) -> Vec<UiAction> {
        self.ui.nav(key);
        let mut actions = self.frame();
        actions.extend(self.frame());
        actions
    }

    /// Everything that can be reached by stepping through the screen, pressed once.
    fn everything_by_keys(&mut self) -> Vec<UiAction> {
        (0..40).flat_map(|_| [self.key(Nav::Next), self.key(Nav::Accept)].concat()).collect()
    }
}

fn home_acts(actions: &[UiAction]) -> Vec<HomeAct> {
    let acts = actions.iter().filter_map(|a| if let UiAction::Home(act) = a { Some(*act) } else { None });
    acts.collect()
}

#[test]
fn a_press_on_a_field_chooses_that_size() {
    for size in TeamSize::ALL {
        let other = if size == TeamSize::Solo { TeamSize::Squad } else { TeamSize::Solo };
        let mut home = Home::new(other, [Fill::Bot; 3]);
        let acts = home_acts(&home.click(PICKER + vec2(FIELD * (size as usize as f32 + 0.5), 0.0)));
        assert_eq!(acts, [HomeAct::Team(size)]);
    }
}

#[test]
fn a_press_on_the_chosen_field_changes_nothing() {
    let mut home = Home::new(TeamSize::Duo, [Fill::Bot; 3]);
    assert!(home_acts(&home.click(PICKER + vec2(FIELD * 1.5, 0.0))).is_empty());
}

/// Place 3 and 4 stand left of the player: each plate has to act for the figure above it, not for its number.
#[test]
fn a_press_on_a_plate_changes_the_figure_above_it() {
    let mut home = Home::new(TeamSize::Squad, [Fill::Bot, Fill::Bot, Fill::Bot]);
    let row = (0..1280).step_by(10).map(|x| vec2(x as f32, 0.0));
    let feet = home.hud.home.places[0].feet.and_then(|at| home.hud.cam.project(at, SIZE)).expect("in the picture");
    let mut met = Vec::new();
    for across in row {
        for act in home_acts(&home.click(vec2(across.x, feet.y / SCALE + 60.0))) {
            if let HomeAct::Fill(place, _) = act {
                met.push(place);
            }
        }
    }
    met.dedup();
    assert_eq!(met, [3, 2, 1]);
}

#[test]
fn keys_alone_reach_every_choice() {
    let mut home = Home::new(TeamSize::Squad, [Fill::Bot, Fill::Empty, Fill::Bot]);
    let actions = home.everything_by_keys();
    let acts = home_acts(&actions);
    for wanted in [
        HomeAct::Team(TeamSize::Solo),
        HomeAct::Team(TeamSize::Duo),
        HomeAct::Team(TeamSize::Trio),
        HomeAct::Fill(1, Fill::Empty),
        HomeAct::Fill(2, Fill::Bot),
        HomeAct::Fill(3, Fill::Empty),
    ] {
        assert!(acts.contains(&wanted), "{wanted:?} in {acts:?}");
    }
    for wanted in [UiAction::Play, UiAction::OpenSettings, UiAction::Quit, UiAction::NextOutfit(1)] {
        assert!(actions.contains(&wanted), "{wanted:?}");
    }
}

#[test]
fn building_is_offered_only_when_it_can_be_chosen() {
    let below = PICKER + vec2(FIELD * 3.0, 43.0 + 8.0 + 17.0);
    let mut home = Home::new(TeamSize::Solo, [Fill::Bot; 3]);
    assert!(home_acts(&home.click(below)).is_empty());
    home.hud.home.build_choice = true;
    assert_eq!(home_acts(&home.click(below)), [HomeAct::Build(false)]);
}

#[test]
fn play_is_one_press_from_the_start() {
    let mut home = Home::new(TeamSize::Squad, [Fill::Bot; 3]);
    assert!(home.key(Nav::Accept).contains(&UiAction::Play));
}

#[test]
fn odd_sizes_and_places_do_no_harm() {
    let mut home = Home::new(TeamSize::Squad, [Fill::Empty; 3]);
    for size in [vec2(320.0, 200.0), vec2(1000.0, 2000.0), vec2(5120.0, 1440.0)] {
        home.hud.size = size;
        for feet in [None, Some(Vec3::NAN), Some(vec3(0.0, 0.0, 50.0)), Some(vec3(1.0e9, 0.0, -1.0))] {
            home.hud.home.places.iter_mut().for_each(|place| place.feet = feet);
            home.frame();
            assert!(home.list.verts.iter().all(|vertex| vertex.pos.iter().all(|v| v.is_finite())));
        }
    }
}
