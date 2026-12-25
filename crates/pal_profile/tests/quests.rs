//! Quests: every one counts what really happens in a match, pays once, and survives the file.
use pal_core::*;
use pal_profile::*;
use pal_core::GameEvent as E;
use std::collections::BTreeSet;


/// Thursday, 24 December 2026, 06:00 UTC.
const NOW: u64 = 1_798_092_000;
const DAY: u64 = 86_400;
const ME: ActorId = 0;

/// The eleven regions side by side, 1,000 m each, four named places in each.
fn region_of(point: Vec2) -> &'static str {
    STORY.get((point.x / 1000.0).floor().max(0.0) as usize).map_or("sea", |story| story.region)
}

fn middle(region: usize) -> Vec3 {
    vec3(region as f32 * 1000.0 + 300.0, 4.0, 0.0)
}

fn places() -> Vec<Poi> {
    let place = |at: usize| Poi {
        name: format!("Place {at}"),
        pos: vec2(300.0 + 200.0 * (at % 4) as f32 + 1000.0 * (at / 4) as f32, 0.0),
        radius: 60.0,
        named: true,
    };
    (0..STORIES * 4).map(place).collect()
}

fn fresh(seed: u64) -> Profile {
    let mut profile = Profile::new(seed);
    profile.set_places(&places());
    profile.set_regions(region_of);
    profile.turn_quests(NOW);
    profile
}

const NO_BUILD: MatchMode = MatchMode { team: TeamSize::Solo, build: false };
const BUILDERS: [Metric; 10] = {
    use Metric::*;
    [Pieces, Walls, Ramps, BrickPieces, MetalPieces, Edits, Timber, Brick, Metal, WeakPoints]
};

fn day_quest(title: &str) -> &'static Quest {
    DAY_POOL.iter().chain(&FIRST_QUESTS).chain(&FIRST_STAND_IN).find(|quest| quest.title == title).expect("a quest of the day")
}

/// As at the next start of the game, and the file itself.
fn through_the_file(profile: &Profile) -> (Profile, String) {
    static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let number = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let folder = std::env::temp_dir().join(format!("pal_no_build_{}_{number}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    Store::open(&folder, 1).store.save(profile).expect("saved");
    let text = std::fs::read_dir(&folder).unwrap().filter_map(|file| std::fs::read_to_string(file.ok()?.path()).ok()).collect();
    let mut again = Store::open(&folder, 1).profile;
    again.set_places(&places());
    again.set_regions(region_of);
    let _ = std::fs::remove_dir_all(&folder);
    (again, text)
}

fn titles(profile: &Profile) -> Vec<String> {
    page(profile).day.iter().map(|row| row.title.to_string()).collect()
}

/// Everything there is to do, in the mode of the match.
fn great_match_in(profile: &mut Profile, region: usize, mode: MatchMode) -> Ledger {
    profile.begin_mode(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() }, mode);
    play_great(profile, region)
}

/// Not a beginner any more: one short match on the day before.
fn seasoned(seed: u64) -> Profile {
    let mut profile = Profile::new(seed);
    profile.set_places(&places());
    profile.set_regions(region_of);
    profile.begin(MatchInfo { local: ME, players: 50, when: NOW - DAY, ..Default::default() });
    profile.event(&E::TransportStart);
    profile.event(&E::TransportJump { actor: ME, pos: vec3(-500.0, 4.0, 0.0) });
    profile.finish(&MatchEnd { place: 50, ..Default::default() }).unwrap();
    profile.turn_quests(NOW);
    profile
}

fn walk(profile: &mut Profile, from: Vec3, to: Vec3, circle: u32) {
    let steps = (from.distance(to) / 0.8).ceil().max(1.0) as u32;
    for step in 0..=steps {
        let pos = from.lerp(to, step as f32 / steps as f32);
        profile.tick(&LocalTick { dt: 0.1, pos, mode: MoveMode::Ground, circle });
    }
}

fn stay(profile: &mut Profile, pos: Vec3, secs: u32, circle: u32) {
    for _ in 0..secs * 2 {
        profile.tick(&LocalTick { dt: 0.5, pos, mode: MoveMode::Ground, circle });
    }
}

/// A long and very good match in one region, told through the game's own events.
fn great_match(profile: &mut Profile, region: usize) -> Ledger {
    profile.begin(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() });
    play_great(profile, region)
}

fn play_great(profile: &mut Profile, region: usize) -> Ledger {
    play_until_the_end(profile, region);
    profile.finish(&MatchEnd { place: 2, ..Default::default() }).unwrap()
}

fn play_until_the_end(profile: &mut Profile, region: usize) {
    let home = middle(region);
    profile.event(&E::TransportStart);
    profile.event(&E::TransportJump { actor: ME, pos: home });
    stay(profile, home, 3, 0);
    for what in [Container::Locker, Container::AmmoCase, Container::SupplyCrate] {
        for _ in 0..10 {
            profile.event(&E::Opened { actor: ME, what, best: Rarity::Common, pos: home });
        }
    }
    for res in [Resource::Wood, Resource::Brick, Resource::Metal] {
        for _ in 0..30 {
            let hit = (home, Vec3::Y, Surface::Wood);
            profile.event(&E::HarvestHit { actor: ME, pos: hit.0, nrm: hit.1, surface: hit.2, res, amount: 20, crit: true });
        }
    }
    for kind in [PieceKind::Wall, PieceKind::Ramp] {
        for _ in 0..30 {
            profile.event(&E::PiecePlaced { actor: ME, piece: 1, kind, res: Resource::Wood, pos: home });
        }
    }
    profile.event(&E::ConsumeEnd { actor: ME, item: ItemKind::ShieldSmall, pos: home });
    profile.event(&E::ConsumeEnd { actor: ME, item: ItemKind::ShieldBig, pos: home });
    for target in 1..4 {
        let dir = Vec3::X;
        profile.event(&shot(home, dir));
        profile.event(&E::Damage { target, by: Some(ME), amount: 100.0, head: true, shield: false, pos: home });
        let pos = home + Vec3::X * if target == 1 { 5.0 } else { 70.0 };
        profile.event(&E::Eliminated { actor: target, by: Some(ME), item: Some(ItemKind::Smg), pos });
    }
    walk(profile, home, home + Vec3::X * 600.0, 2);
    for _ in 0..3 {
        walk(profile, home + Vec3::X * 600.0, home, 4);
        walk(profile, home, home + Vec3::X * 600.0, 6);
    }
    stay(profile, home, 900, 8);
}

fn shot(from: Vec3, dir: Vec3) -> GameEvent {
    E::Shot { actor: ME, item: ItemKind::Smg, muzzle: from, dir }
}

fn page(profile: &Profile) -> QuestsView {
    let mut view = QuestsView::default();
    profile.fill_quests(NOW, &mut view);
    view
}

#[test]
fn the_pools_are_sound() {
    let daily = (0..400).flat_map(|day| {
        let mut profile = seasoned(3);
        profile.turn_quests(NOW + day * DAY);
        page(&profile).day.into_iter().map(|row| row.title)
    });
    assert_eq!(daily.collect::<BTreeSet<_>>().len(), 20, "every quest of the pool gets its day");
    let mut regions: Vec<_> = STORY.iter().map(|story| story.region).collect();
    regions.sort();
    regions.dedup();
    assert_eq!(regions.len(), STORIES);
    for story in &STORY {
        assert!(story.line.len() < 80 && story.name.len() < 16);
        assert_eq!(story_canvas(story.canvas.id).unwrap().name, story.canvas.name);
        for chapter in &story.chapters {
            let text = (chapter.title.len(), chapter.note.len());
            assert!(chapter.goal > 0 && text.0 < 54 && text.1 < 86 && chapter.note.ends_with('.'), "{}", chapter.title);
        }
    }
}

#[test]
fn a_day_has_three_a_week_seven_and_nothing_twice() {
    for seed in 0..40 {
        let mut profile = seasoned(seed);
        let mut before: Vec<String> = vec![];
        for day in 1..60 {
            assert!(profile.turn_quests(NOW + day * DAY));
            assert!(!profile.turn_quests(NOW + day * DAY + 3600), "only once a day");
            let view = page(&profile);
            assert_eq!((view.day.len(), view.week.len()), (DAY_QUESTS, WEEK_QUESTS));
            let titles: Vec<String> = view.day.iter().map(|row| row.title.clone()).collect();
            assert!(titles.iter().all(|title| !before.contains(title)), "{titles:?} after {before:?}");
            for rows in [&view.day, &view.week] {
                let building = rows.iter().filter(|row| row.title.starts_with("Build")).count();
                assert!(building <= 1, "{rows:?}");
                assert!(rows.iter().all(|row| row.state == QuestState::Open && row.done == 0));
            }
            before = titles;
        }
    }
}

#[test]
fn every_quest_of_a_day_counts_in_a_match() {
    let mut open: BTreeSet<String> = BTreeSet::new();
    let mut done: BTreeSet<String> = BTreeSet::new();
    for seed in 0..60 {
        let mut profile = seasoned(seed);
        open.extend(page(&profile).day.into_iter().map(|row| row.title));
        great_match(&mut profile, seed as usize % STORIES);
        let view = page(&profile);
        done.extend(view.day.into_iter().filter(|row| row.state == QuestState::Ready).map(|row| row.title));
    }
    assert_eq!(open.len(), 20);
    assert_eq!(open.difference(&done).collect::<Vec<_>>(), Vec::<&String>::new(), "not done by a great match");
}

#[test]
fn every_quest_of_a_week_moves_in_a_match_and_can_be_done() {
    let (mut open, mut moved, mut done) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for seed in 0..60 {
        let mut profile = seasoned(seed);
        open.extend(page(&profile).week.into_iter().map(|row| row.title));
        for round in 0..40 {
            great_match(&mut profile, round % STORIES);
            for row in page(&profile).week {
                if row.done > 0 {
                    moved.insert(row.title.clone());
                }
                if row.state == QuestState::Ready {
                    done.insert(row.title);
                }
            }
        }
    }
    assert_eq!(open.len(), 20);
    // the great match visits four places; five in one match has a test of its own
    let five = "Visit five named places in one match".to_string();
    assert_eq!(open.difference(&moved).collect::<Vec<_>>(), vec![&five]);
    assert_eq!(open.difference(&done).collect::<Vec<_>>(), vec![&five]);
}

#[test]
fn five_places_in_one_match_count_only_together() {
    let titled = |row: &QuestRow| row.title == "Visit five named places in one match";
    let mut profile = (0..60).map(fresh).find(|profile| page(profile).week.iter().any(titled)).unwrap();
    let visit = |profile: &mut Profile, count: usize| {
        profile.begin(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() });
        profile.event(&E::TransportStart);
        profile.event(&E::TransportJump { actor: ME, pos: middle(0) });
        for place in places().iter().take(count) {
            stay(profile, vec3(place.pos.x, 4.0, place.pos.y), 3, 0);
        }
        profile.finish(&MatchEnd { place: 9, ..Default::default() }).unwrap();
        page(profile).week.into_iter().find(titled).unwrap()
    };
    assert_eq!(visit(&mut profile, 4).done, 0);
    assert_eq!(visit(&mut profile, 4).state, QuestState::Open, "eight in two matches are not five in one");
    assert_eq!(visit(&mut profile, 5).state, QuestState::Ready);
}

#[test]
fn every_story_can_be_played_to_its_canvas_and_only_in_its_region() {
    for region in 0..STORIES {
        let mut profile = fresh(region as u64);
        for _ in 0..30 {
            great_match(&mut profile, region);
        }
        let view = page(&profile);
        for (index, story) in view.stories.iter().enumerate() {
            let first = &story.chapters[0];
            if index == region {
                assert!(story.chapters.iter().all(|row| row.state == QuestState::Ready), "{story:?}");
            } else {
                assert!(first.done == 0 && first.state == QuestState::Open, "{}", first.title);
                assert!(story.chapters[1..].iter().all(|row| row.state == QuestState::Later));
            }
        }
        let had = profile.chits();
        let story = QuestList::Story(region as u8);
        assert!((0..5).all(|row| profile.act_on_quest(QuestAct::Claim(story, row))));
        assert_eq!(profile.chits() - had, CHAPTER_REWARD.iter().sum::<u32>());
        assert!(!(0..=255).any(|row| profile.act_on_quest(QuestAct::Claim(story, row))), "paid once");
        let view = page(&profile);
        assert!(view.stories[region].have && !view.stories[(region + 1) % STORIES].have);
    }
}

#[test]
fn a_reward_is_paid_once_and_only_when_done() {
    let mut profile = seasoned(4);
    let claims = || (0..3).map(|row| QuestAct::Claim(QuestList::Day, row)).chain((0..7).map(|row| QuestAct::Claim(QuestList::Week, row)));
    assert!(!claims().any(|act| profile.act_on_quest(act)), "nothing is done yet");
    for round in 0..40 {
        great_match(&mut profile, round % STORIES);
    }
    assert!(profile.quest_waiting());
    let (had, view) = (profile.chits(), page(&profile));
    let ready = |rows: &[QuestRow]| rows.iter().filter(|row| row.state == QuestState::Ready).count() as u32;
    let owed = ready(&view.day) * DAY_REWARD + ready(&view.week) * WEEK_REWARD;
    assert!(owed >= 2 * DAY_REWARD + 5 * WEEK_REWARD, "{owed}");
    for act in claims() {
        profile.act_on_quest(act);
    }
    assert_eq!(profile.chits() - had, owed);
    assert!(!claims().any(|act| profile.act_on_quest(act)));
    assert_eq!(profile.chits() - had, owed);
}

#[test]
fn what_was_not_taken_pays_itself_when_the_day_ends() {
    let mut profile = seasoned(6);
    great_match(&mut profile, 0);
    let (had, view) = (profile.chits(), page(&profile));
    let ready = view.day.iter().filter(|row| row.state == QuestState::Ready).count() as u32;
    assert!(ready > 0);
    // a match that began yesterday keeps yesterday's quests until it is over
    profile.begin(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() });
    assert!(!profile.turn_quests(NOW + DAY));
    assert_eq!(profile.chits(), had);
    let _ = profile.finish(&MatchEnd::default());
    assert!(profile.turn_quests(NOW + DAY));
    assert_eq!(profile.chits() - had, ready * DAY_REWARD);
    assert!(page(&profile).day.iter().all(|row| row.done == 0));
}

#[test]
fn everything_survives_the_file_even_in_the_middle_of_a_match() {
    let folder = std::env::temp_dir().join(format!("pal_quests_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let mut opened = Store::open(&folder, 1);
    let mut profile = opened.profile;
    profile.set_places(&places());
    profile.set_regions(region_of);
    profile.turn_quests(NOW);
    great_match(&mut profile, 2);
    profile.act_on_quest(QuestAct::Claim(QuestList::Story(2), 0));
    opened.store.save(&profile).unwrap();
    let again = Store::open(&folder, 1).profile;
    assert_eq!(page(&again), page(&profile));
    assert_eq!(again.favourite_gun(), Some((ItemKind::Smg, 3)));

    // the game stops in a match: what was done until then still counts at the next start
    profile.begin(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() });
    profile.event(&E::TransportStart);
    profile.event(&E::TransportJump { actor: ME, pos: middle(5) });
    stay(&mut profile, middle(5), 70, 0);
    opened.store.save(&profile).unwrap();
    let after = Store::open(&folder, 1).profile;
    let story = &page(&after).stories[5];
    assert_eq!((story.chapters[0].state, story.done()), (QuestState::Ready, 1), "landed in Quillhaven");
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn a_finished_quest_is_told_once_in_the_match() {
    let mut profile = fresh(8);
    profile.begin(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() });
    profile.event(&E::TransportStart);
    profile.event(&E::TransportJump { actor: ME, pos: middle(1) });
    let mut told = vec![];
    let mut line = None;
    let mut seconds = 0;
    for _ in 0..80 {
        stay(&mut profile, middle(1), 1, 0);
        if let Some(notice) = profile.notice().filter(|notice| notice.line.kind == LineKind::Quest) {
            told.push(notice.line.to_string());
            profile.fill_quest_done(&mut line);
            let shown = line.as_ref().unwrap();
            if shown.title == "Land in Lanternmouth" {
                assert_eq!(shown.chits, 50);
                seconds += 1;
            }
        }
    }
    told.retain(|line| line.contains("Lanternmouth"));
    told.dedup();
    assert_eq!(told, ["Quest done: Land in Lanternmouth"]);
    assert!((2..=3).contains(&seconds), "long enough to read: {seconds} s");
}

#[test]
fn the_profile_page_is_true() {
    let mut profile = fresh(9);
    let mut view = ProfileView { name: "Mara".into(), ..Default::default() };
    profile.fill_profile(&mut view);
    assert_eq!((view.matches, view.best_place, view.favourite, view.last.len()), (0, 0, None, 0));
    for round in 0..12 {
        great_match(&mut profile, round % STORIES);
    }
    profile.fill_profile(&mut view);
    assert_eq!((view.name.as_str(), view.matches, view.eliminations, view.last.len()), ("Mara", 12, 36, 10));
    assert_eq!((view.best_place, view.best_eliminations, view.favourite), (2, 3, Some((ItemKind::Smg, 36))));
    assert!(view.road.windows(2).all(|two| two[0].marks_to_go < two[1].marks_to_go && two[0].level < two[1].level));
    assert!(view.road.len() == 6 && view.road.iter().any(|step| step.kind == "Glider canvas") && view.road.iter().any(|step| step.kind != "Glider canvas"));
    assert!(view.road[0].marks_to_go >= u64::from(view.need - view.into));
}

#[test]
fn a_new_player_begins_with_three_that_teach() {
    let titles = |profile: &Profile| page(profile).day.into_iter().map(|row| row.title).collect::<Vec<_>>();
    let mut profile = fresh(12);
    assert!(page(&profile).first);
    assert_eq!(titles(&profile), ["Open a salvage locker in a match", "Build a wall", "Fill your shield with a charge cell"]);
    profile.begin(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() });
    profile.event(&E::TransportStart);
    profile.event(&E::TransportJump { actor: ME, pos: middle(0) });
    profile.event(&E::Opened { actor: ME, what: Container::Locker, best: Rarity::Common, pos: middle(0) });
    profile.event(&E::PiecePlaced { actor: ME, piece: 1, kind: PieceKind::Ramp, res: Resource::Wood, pos: middle(0) });
    profile.finish(&MatchEnd { place: 30, ..Default::default() }).unwrap();
    let done = |profile: &Profile| page(profile).day.iter().map(|row| row.done).collect::<Vec<_>>();
    assert_eq!(done(&profile), [1, 0, 0], "a ramp is no wall");
    great_match(&mut profile, 3);
    assert_eq!(done(&profile), [1, 1, 1]);
    assert!((0..2).all(|row| profile.act_on_quest(QuestAct::Claim(QuestList::Day, row))));
    assert!(!profile.turn_quests(NOW), "one reward still waits");
    assert!(profile.act_on_quest(QuestAct::Claim(QuestList::Day, 2)));
    assert!(profile.turn_quests(NOW), "the day goes on with three of the usual ones");
    assert!(!page(&profile).first && page(&profile).day.iter().all(|row| row.done == 0));
    assert!(!profile.turn_quests(NOW));

    // whoever leaves them undone gets the usual ones tomorrow
    let mut other = fresh(13);
    great_match(&mut other, 1);
    assert!(other.turn_quests(NOW + DAY) && !page(&other).first);
}

#[test]
fn the_page_after_a_match_says_what_moved() {
    let mut profile = seasoned(14);
    let before = page(&profile);
    let ledger = great_match(&mut profile, 4);
    let after = page(&profile);
    let rows = |view: &QuestsView| view.day.iter().chain(&view.week).cloned().collect::<Vec<_>>();
    let expected = rows(&before).iter().zip(rows(&after)).filter(|(old, new)| new.done > old.done).count() + 1;
    assert_eq!(ledger.moved.len(), expected, "and the story of Windsock Field");
    for quest in &ledger.moved {
        assert!(quest.from < quest.to && quest.to <= quest.goal && quest.reward > 0, "{quest:?}");
    }
    let open = ledger.moved.iter().position(|quest| !quest.is_done()).unwrap_or(ledger.moved.len());
    assert!(open > 0 && ledger.moved[open..].iter().all(|quest| !quest.is_done()), "finished ones first");
    let mut log = LogView::default();
    profile.fill_log(Some(&ledger), &mut log);
    assert_eq!(log.moved, ledger.moved);
}

#[test]
fn without_building_no_quest_of_the_day_asks_for_it() {
    let mut replaced = 0;
    for seed in 0..400 {
        let mut profile = if seed % 8 == 0 { fresh(seed) } else { seasoned(seed) };
        let before = titles(&profile);
        profile.without_building(true);
        let after = titles(&profile);
        let metrics: BTreeSet<usize> = after.iter().map(|title| day_quest(title).metric as usize).collect();
        assert_eq!((after.len(), metrics.len()), (3, 3), "{after:?}");
        assert!(after.iter().all(|title| !BUILDERS.contains(&day_quest(title).metric)), "{after:?}");
        for (old, new) in before.iter().zip(&after) {
            let builders = BUILDERS.contains(&day_quest(old).metric);
            assert_eq!(builders, old != new, "{old} became {new}");
            replaced += builders as u32;
        }
        assert_eq!(profile.today().iter().map(|quest| quest.text.to_string()).collect::<Vec<_>>(), after);
        if seed % 16 == 0 {
            let (mut again, _) = through_the_file(&profile);
            again.without_building(true);
            assert_eq!(titles(&again), after, "the same after a new start");
        }
        let mut again = profile.clone();
        again.turn_quests(NOW + 3600);
        assert_eq!(titles(&again), after, "the same for the whole day");
        profile.without_building(false);
        assert_eq!(titles(&profile), before);
    }
    assert!(replaced > 100, "{replaced}");
}

/// Switching to and fro: three rewards a day, never four, and what is done stays to be taken.
#[test]
fn a_place_of_the_day_pays_once_in_both_modes() {
    for seed in 0..60 {
        for start in [MatchMode::default(), NO_BUILD] {
            let mut profile = seasoned(seed);
            let mut paid = 0;
            for turn in 0..6 {
                let mode = if turn % 2 == 0 { start } else { MatchMode { build: !start.build, ..start } };
                profile.without_building(!mode.build);
                great_match_in(&mut profile, 3, mode);
                profile.without_building(turn % 3 == 0);
                for row in 0..3 {
                    paid += profile.act_on_quest(QuestAct::Claim(QuestList::Day, row)) as u32;
                }
            }
            assert_eq!(paid, 3, "seed {seed}");
            for on in [true, false] {
                profile.without_building(on);
                assert!(page(&profile).day.iter().all(|row| row.state == QuestState::Paid), "seed {seed}: {:?}", page(&profile).day);
            }
        }
    }
}

/// Progress of both is kept while the other one stands there, also in the file, and only the one for the mode of the match counts.
#[test]
fn both_quests_of_a_place_keep_their_progress() {
    let seed = (0..500).find(|seed| titles(&seasoned(*seed)).iter().any(|title| title == "Build thirty pieces")).expect("a day with building");
    let mut profile = seasoned(seed);
    let place = titles(&profile).iter().position(|title| title == "Build thirty pieces").unwrap();
    let wall = E::PiecePlaced { actor: ME, piece: 1, kind: PieceKind::Wall, res: Resource::Wood, pos: middle(0) };
    let build = |profile: &mut Profile, mode: MatchMode| {
        profile.begin_mode(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() }, mode);
        profile.event(&E::TransportStart);
        profile.event(&E::TransportJump { actor: ME, pos: vec3(-500.0, 4.0, 0.0) });
        (0..7).for_each(|_| profile.event(&wall));
        let ledger = profile.finish(&MatchEnd { place: 40, ..Default::default() }).unwrap();
        ledger.moved.iter().any(|quest| &*quest.title == "Build thirty pieces")
    };
    assert!(build(&mut profile, MatchMode::default()));
    assert_eq!(page(&profile).day[place].done, 7);
    assert!(!build(&mut profile, NO_BUILD), "in No Build it does not count");
    profile.without_building(true);
    assert_ne!(titles(&profile)[place], "Build thirty pieces");
    let (mut again, _) = through_the_file(&profile);
    again.without_building(false);
    assert_eq!((page(&again).day[place].done, titles(&again)[place].as_str()), (7, "Build thirty pieces"));
}

#[test]
fn the_match_list_says_no_build() {
    let mut profile = fresh(3);
    great_match_in(&mut profile, 0, NO_BUILD);
    great_match_in(&mut profile, 0, MatchMode { team: TeamSize::Trio, build: false });
    great_match_in(&mut profile, 0, MatchMode { team: TeamSize::Trio, build: true });
    great_match_in(&mut profile, 0, MatchMode::default());
    let (again, _) = through_the_file(&profile);
    let list: Vec<_> = again.results().map(|result| (result.team, result.line().starts_with("No Build. "))).collect();
    use TeamSize::*;
    assert_eq!(list, [(Solo, false), (Trio, false), (Trio, true), (Solo, true)]);
}

/// A newcomer who only plays No Build gets his next three as well.
#[test]
fn a_new_player_without_building_is_not_stuck() {
    let mut profile = fresh(3);
    profile.without_building(true);
    assert_eq!(titles(&profile), ["Open a salvage locker in a match", "Land in a named place", "Fill your shield with a charge cell"]);
    assert!(page(&profile).first);
    great_match_in(&mut profile, 0, NO_BUILD);
    for row in 0..3 {
        assert!(profile.act_on_quest(QuestAct::Claim(QuestList::Day, row)), "{row}");
    }
    assert!(profile.turn_quests(NOW + 60));
    assert!(!page(&profile).first);
    let next = page(&profile).day;
    assert!(next.iter().all(|row| row.state == QuestState::Open && !BUILDERS.contains(&day_quest(&row.title).metric)), "{next:?}");
    assert!(!profile.turn_quests(NOW + 120), "only once a day");
}

/// The stand-in's own progress is in the file; as long as it has none, the file is what older versions write. A match without building that was
/// cut short counts as one.
#[test]
fn stand_ins_and_a_match_cut_short_survive_the_file() {
    let seed = (0..500).find(|seed| titles(&seasoned(*seed)).iter().any(|title| title == "Build thirty pieces")).expect("a day with building");
    let mut profile = seasoned(seed);
    let place = titles(&profile).iter().position(|title| title == "Build thirty pieces").unwrap();
    profile.without_building(true);
    let stand_in = titles(&profile)[place].clone();
    assert!(!through_the_file(&profile).1.contains("stand_ins"));
    profile.begin_mode(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() }, NO_BUILD);
    play_until_the_end(&mut profile, 3);
    let (mut again, file) = through_the_file(&profile);
    assert!(file.contains("now_no_build"));
    again.without_building(true);
    let row = &page(&again).day[place];
    assert_eq!((&*row.title, row.state), (stand_in.as_str(), QuestState::Ready));
    let (mut third, file) = through_the_file(&again);
    assert!(file.contains("quest_day_stand_ins"));
    third.without_building(false);
    assert_eq!(&*page(&third).day[place].title, stand_in, "done holds the place in both modes");
    assert!(third.act_on_quest(QuestAct::Claim(QuestList::Day, place as u8)));
}
