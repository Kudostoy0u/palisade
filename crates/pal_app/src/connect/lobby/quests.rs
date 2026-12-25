//! The Quests page between the saved Survey Log and the interface. The day and the week come from the clock of
//! the computer, here and nowhere in the simulation.
use pal_core::{QuestAct, QuestsView, TodayQuest};
use pal_profile::Profile;

/// Call it once a frame while no match runs: draws new quests when the day or the week has ended. True: save.
pub fn turn(profile: &mut Profile, now: u64) -> bool {
    profile.turn_quests(now)
}

pub fn view(profile: &Profile, now: u64) -> QuestsView {
    let mut view = QuestsView::default();
    profile.fill_quests(now, &mut view);
    view
}

/// The three of the day for the Play page.
pub fn today(profile: &Profile) -> Vec<TodayQuest> {
    profile.today()
}

/// True if a reward was paid: play the sound and save.
pub fn act(profile: &mut Profile, act: QuestAct) -> bool {
    profile.act_on_quest(act)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Start;
    use crate::play::{Match, MatchCfg, ME};
    use pal_core::scene::UiDrawList;
    use pal_core::*;
    use pal_profile::{LocalTick, MatchEnd, MatchInfo, Metric, STORY};
    use pal_ui::{soft::*, Ui};
    use pal_world::places::region_of;

    const NOW: u64 = 1_798_092_000;
    /// Matches in the log of the pictures.
    const MATCHES: u64 = 12;

    fn assets() -> crate::assets::Assets {
        crate::assets::load(&Default::default(), &crate::paths::Paths::resolve(), &Default::default()).expect("assets").0
    }

    /// What the level road promises lies on the Locker's shelves under the same name and with the same picture.
    #[test]
    fn earned_pieces_are_the_same_in_profile_and_locker() {
        use crate::connect::lobby::goods;
        let shelves = [goods::backs(), goods::pickaxes(), goods::gliders()].concat();
        for piece in &pal_profile::PIECES {
            let found = shelves.iter().find(|(_, item)| goods::saved_as(item.id) == piece.key);
            assert_eq!(found.map(|(_, item)| (item.id, item.name)), Some((piece.picture, piece.name)));
            assert!(ware_atlas::place(piece.picture).is_some(), "{} has no picture", piece.key);
        }
    }

    /// Every chapter can be done on the island as it is: enough lockers and named places inside the region.
    #[test]
    #[ignore] // builds the whole island
    fn every_region_has_what_its_story_asks_for() {
        let world = assets().world;
        for story in &STORY {
            let named = world.pois.iter().filter(|poi| poi.named && region_of(poi.pos) == story.region);
            let named: Vec<_> = named.map(|poi| poi.name.as_str()).collect();
            let inside = |spot: &&LootSpot| region_of(vec2(spot.pos.x, spot.pos.z)) == story.region;
            let lockers = world.loot.iter().filter(inside).filter(|spot| spot.kind == LootKind::Chest).count() as u32;
            println!("{:<8} {:<14} {lockers:>4} lockers, places: {}", story.region, story.name, named.join(", "));
            for chapter in &story.chapters {
                let there = match chapter.metric {
                    Metric::Lockers => lockers >= chapter.goal * 2,
                    Metric::Places => named.len() as u32 >= chapter.goal,
                    Metric::Landings => !named.is_empty(),
                    _ => true,
                };
                assert!(there, "{}: {}", story.name, chapter.title);
            }
        }
    }

    enum Step {
        Event(GameEvent),
        Tick(LocalTick),
    }

    struct Played {
        info: MatchInfo,
        mode: MatchMode,
        steps: Vec<Step>,
        place: u32,
        by: String,
        with: &'static str,
        stats: [u32; 2],
    }

    /// One whole match on the real island; the computer plays the player's part.
    fn play(assets: &crate::assets::Assets, round: u64) -> Played {
        let (seed, start) = (700 + round, Start::Transport);
        let mode = MatchMode { team: TeamSize::Solo, build: true };
        let plan = TeamPlan::new(mode.team, 1, 50);
        let lineup = crate::connect::teams::Lineup { plan, outfits: vec![] };
        let cfg = MatchCfg { seed, lineup, mode, skill: 0.9, start, autoplay: true, outfit: 0, time_scale: 1.0, realtime: false, join: None };
        let mut game = Match::new(&crate::play::Assets2::from(assets), cfg);
        let (mut input, settings) = (pal_input::Input::new(), Settings::default());
        let (mut steps, mut by, mut with) = (vec![], String::new(), "");
        let when = NOW - (MATCHES - round) * 1500;
        let info = MatchInfo { local: ME, players: game.sim.actors.len() as u32, outfit: 0, when, ground_start: false };
        while game.sim.phase != pal_sim::Phase::Over && game.sim.time < 1500.0 {
            let mut events = vec![];
            game.advance(1.0 / 30.0, &mut input, pal_input::Gate::None, &settings, &mut events);
            for event in &events {
                if let GameEvent::Eliminated { actor: ME, by: Some(id), item, .. } = event {
                    by = game.sim.actors[*id as usize].name.clone();
                    with = item.map_or("", |item| item.def().name);
                }
            }
            steps.extend(events.into_iter().map(Step::Event));
            let me = &game.sim.actors[ME as usize];
            if !me.alive {
                break;
            }
            steps.push(Step::Tick(LocalTick { dt: 1.0 / 30.0, pos: me.mv.pos, mode: me.mv.mode, circle: game.sim.storm.phase as _ }));
        }
        let me = &game.sim.actors[ME as usize];
        let place = if me.alive { game.sim.alive() as u32 } else { me.place };
        Played { info, mode, steps, place, by, with, stats: [me.shots as u32, me.hits as u32] }
    }

    /// Twelve real matches, told to the log, then the pages as the interface draws them.
    /// PNG files in `shots/pal_app/lobby_quests_*.png`.
    #[test]
    #[ignore] // minutes of matches
    fn real_pages() {
        let assets = assets();
        let all: Vec<Played> = std::thread::scope(|scope| {
            let jobs: Vec<_> = (0..MATCHES).map(|round| scope.spawn({ let assets = &assets; move || play(assets, round) })).collect();
            jobs.into_iter().map(|job| job.join().expect("a match")).collect()
        });
        let mut profile = Profile::new(11);
        profile.set_places(&assets.world.pois);
        profile.set_regions(region_of);
        profile.turn_quests(NOW);
        let mut best: Option<pal_profile::Ledger> = None;
        for game in &all {
            profile.begin_mode(game.info, game.mode);
            for step in &game.steps {
                match step {
                    Step::Event(event) => profile.event(event),
                    Step::Tick(tick) => profile.tick(tick),
                }
            }
            let end = MatchEnd { place: game.place, shots: game.stats[0], hits: game.stats[1], by: &game.by, with: game.with };
            let ledger = profile.finish(&end).expect("a counted match");
            println!("{} {} marks, {} chits, {} quests moved", ledger.result.line(), ledger.earned, ledger.chits, ledger.moved.len());
            if best.as_ref().is_none_or(|best| ledger.moved.len() > best.moved.len()) {
                best = Some(ledger);
            }
        }
        let quests = view(&profile, NOW);
        for row in quests.day.iter().chain(&quests.week) {
            println!("{:<52} {:>6} / {:<6} {:?}", row.title, row.done, row.goal, row.state);
        }
        assert!(quests.week.iter().filter(|row| row.done > 0).count() >= 5, "twelve matches move the week");
        assert!(quests.stories.iter().map(StoryView::done).sum::<usize>() >= 3, "and tell a few stories");
        // the same log for pictures in the engine: PALISADE_LOG=<this folder>
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../shots/pal_app/played");
        let mut opened = pal_profile::Store::open(&folder, NOW);
        opened.store.save(&profile).expect("the log is written");
        draw(&profile, &assets, best.as_ref());
    }

    fn draw(profile: &Profile, assets: &crate::assets::Assets, ledger: Option<&pal_profile::Ledger>) {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let (_, atlas) = Ui::new();
        let items = crate::item_icons::atlas(&assets.reg, None);
        pal_ui::draw::measure_items(&items.px, items.w);
        let font = Some((atlas.font.0, atlas.font.1, atlas.font.2.as_slice()));
        let textures = SoftTex { font, icons: Some(&atlas.icons), items: Some(&items), map: Some(&assets.world.map) };
        let _ = std::fs::create_dir_all(root.join("shots/pal_app"));
        let rank = profile.rank();
        for (shape, size, scale) in [("3x2", vec2(2560.0, 1664.0), 2.0), ("16x9", vec2(2560.0, 1440.0), 2.0), ("small", vec2(1280.0, 832.0), 1.0)] {
            for (name, page) in [("quests", LobbyPage::Quests), ("profile", LobbyPage::Profile), ("claim", LobbyPage::Quests), ("after", LobbyPage::Play), ("line", LobbyPage::Play)] {
                let mut state = HudState { screen: Screen::Menu, size, scale, time: 1.7, dt: 1.0 / 60.0, ..Default::default() };
                state.lobby = LobbyView {
                    on: true,
                    page,
                    chits: Some(profile.chits()),
                    level: rank.rank,
                    level_done: rank.into as f32 / rank.need.max(1) as f32,
                    level_marks: [rank.into, rank.need],
                    quests: view(profile, NOW),
                    profile: super::super::profile::view(profile, "Ada"),
                    ..Default::default()
                };
                let (mut ui, _) = Ui::new();
                ui.new_items = true;
                ui.set_pois(&assets.world.pois);
                let mut list = UiDrawList::default();
                let unit = Ui::unit(size, scale);
                state.mouse = vec2(-90.0, -90.0);
                if name == "line" {
                    // in the match, a moment after a quest was finished
                    state.lobby = LobbyView::default();
                    state.screen = Screen::Playing;
                    state.health = 74.0;
                    state.shield = 50.0;
                    state.log.quest_done = Some(QuestDone { title: "Walk one kilometre in Lanternmouth".into(), chits: 75, age: 0.9 });
                }
                if name == "after" {
                    // the page after a match, open at its quests
                    state.lobby = LobbyView::default();
                    state.screen = Screen::Defeat;
                    state.place = ledger.map_or(0, |ledger| ledger.result.place);
                    profile.fill_log(ledger, &mut state.log);
                    ui.frame(&state, &mut list);
                    ui.turn_recap(3);
                }
                for _ in 0..90 {
                    ui.frame(&state, &mut list);
                }
                if name == "claim" {
                    claim(&mut ui, &mut state, &mut list, unit, &mut profile.clone());
                }
                let mut picture = backdrop(size);
                composite(&mut picture, &list, &textures);
                let path = root.join(format!("shots/pal_app/lobby_{name}_{shape}.png"));
                picture.save_png(&path).expect("a picture");
            }
        }
    }

    /// Presses the first "Take" of the page and lets a third of a second pass.
    fn claim(ui: &mut Ui, state: &mut HudState, list: &mut UiDrawList, unit: f32, profile: &mut Profile) {
        let ready = |rows: &[QuestRow]| rows.iter().position(|row| row.state == QuestState::Ready);
        let y = match (ready(&state.lobby.quests.day), ready(&state.lobby.quests.week)) {
            (Some(row), _) => 80.0 + 42.0 + 68.0 * row as f32 + 30.0,
            (_, Some(row)) => 80.0 + 42.0 + 204.0 + 16.0 + 42.0 + 54.0 * row as f32 + 24.0,
            _ => return,
        };
        state.mouse = vec2(32.0 + 374.0 - 50.0, y) * unit;
        let mut asked = false;
        for frame in 0..34 {
            state.mouse_down = frame == 1;
            for action in ui.frame(state, list) {
                if let UiAction::Lobby(LobbyAct::Quests(wish)) = action {
                    asked |= act(profile, wish);
                    state.lobby.quests = view(profile, NOW);
                    state.lobby.chits = Some(profile.chits());
                }
            }
        }
        assert!(asked, "the button asks for the reward");
    }

    /// A plain evening: this picture judges the page, not the scene.
    fn backdrop(size: Vec2) -> Image {
        let mut image = Image::new(size.x as u32, size.y as u32);
        for (index, pixel) in image.px.iter_mut().enumerate() {
            let y = (index as f32 / size.x).floor() / size.y;
            let tone = |top: f32, foot: f32| (top + (foot - top) * y) as u8;
            *pixel = [tone(94.0, 196.0), tone(128.0, 168.0), tone(178.0, 150.0), 255];
        }
        image
    }
}
