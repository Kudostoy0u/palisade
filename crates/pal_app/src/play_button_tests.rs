//! From the Play button to the finished match with a real `Game`, on a small flat island: how strong the opponents of a player's first matches are.
use super::*;

/// An island with five places and nothing on it; art that is missing is not drawn.
fn assets() -> Assets {
    let mut reg = MeshRegistry::new(); reg.add("post", mesh::bbox(Vec3::ONE, 0.1, 1), vec![]);
    let pois = (0..5).map(|i| Poi { name: format!("P{i}"), pos: Vec2::from_angle(i as f32 * 1.3) * 300.0, radius: 70.0, named: true }).collect();
    let terrain = Terrain { hf: phys::HeightField::flat(65, 32.0, 5.0), splat_a: vec![], splat_b: vec![], tint: vec![] };
    let world = WorldData { terrain, objects: vec![], loot: vec![], pois, water: vec![], map: Image::new(1, 1), lobby: vec3(0.0, 5.0, 0.0) };
    let hair = crate::connect::hair::Heads::new(&mut reg, &mut []);
    Assets { closet: crate::connect::closet::Closet::new(&mut [], vec![]), cape: None, hair, wing: None, wings: crate::wings::Wings::new(&reg), panes: std::sync::Arc::new(crate::ending::panes(&reg)), lanterns: vec![], ids: crate::assets::Ids::new(&reg), reg: reg.into(), world: world.into() }
}
/// The game as somebody starts it, without sound; the folder is his profile.
fn game(profile: &std::path::Path, opts: Opts) -> Game {
    let dir = |n: &str| { let d = profile.join(n); std::fs::create_dir_all(&d).unwrap(); d };
    let paths = Paths { support: dir("support"), cache: dir("cache"), logs: dir("logs") };
    let cfg = Config::load(&paths.settings());
    Game::new(Opts { mute: true, ..opts }, cfg, paths, assets(), Ui::new().0, Fx::new().0)
}
fn new_profile(name: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pal_play_button_{name}_{}", std::process::id()));
    assert!(!d.exists(), "a left-over profile: {}", d.display()); d
}
/// Press Play, wait behind the veil and the loading screen, land, and go back to the menu. The strength the match was created with.
fn one_match(g: &mut Game) -> f32 {
    let input = &mut Input::with(g.cfg.prefs.clone());
    g.ui_action(UiAction::Play, input);
    // building a match takes a second alone and far longer beside all the other tests
    for _ in 0..60_000 { if g.m.is_some() { break } g.transitions(0.05, input); g.poll_start(false, input); std::thread::sleep(std::time::Duration::from_millis(2)) }
    let m = g.m.as_mut().unwrap_or_else(|| panic!("no match: {:?}", g.error)); let skill = m.cfg.skill;
    m.sim.phase = pal_sim::Phase::Playing; m.sim.actors[ME as usize].mv.mode = MoveMode::Ground; m.view_of = ME;
    g.guide.update(m, true, 0.1);
    g.ui_action(UiAction::QuitToMenu, input);
    for _ in 0..100 { g.transitions(0.05, input) }
    assert!(g.m.is_none() && g.screen == Screen::Menu); skill
}
#[test] fn a_newcomer_who_presses_play_meets_weaker_opponents_three_times() {
    let mut g = game(&new_profile("one_evening"), Opts::default());
    assert!(!g.automated() && !g.opts.skill_given && g.opts.seed.is_none(), "nobody but a player");
    assert_eq!([0; 4].map(|_| one_match(&mut g)), [0.2, 0.2, 0.3, 0.5]);
}
#[test] fn a_script_in_his_place_gets_the_same() {
    let script = |as_player: bool| Opts { autoplay: true, as_player, no_window: true, ..Opts::default() };
    let (profile, measured) = (new_profile("as_player"), new_profile("measured"));
    assert_eq!([0; 4].map(|_| one_match(&mut game(&profile, script(true)))), [0.2, 0.2, 0.3, 0.5]);
    assert_eq!([0; 2].map(|_| one_match(&mut game(&measured, script(false)))), [0.5; 2]);
}
#[test] fn the_count_survives_closing_the_game() {
    let profile = new_profile("four_evenings");
    assert_eq!([0; 4].map(|_| one_match(&mut game(&profile, Opts::default()))), [0.2, 0.2, 0.3, 0.5]);
}
