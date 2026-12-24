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
    let home = middle(region);
    profile.begin(MatchInfo { local: ME, players: 50, when: NOW, ..Default::default() });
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
    profile.finish(&MatchEnd { place: 2, ..Default::default() }).unwrap()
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
        let mut profile = Profile::new(3);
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
        let mut profile = Profile::new(seed);
        let mut before: Vec<String> = vec![];
        for day in 0..60 {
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
        let mut profile = fresh(seed);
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
        let mut profile = fresh(seed);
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
    let mut profile = fresh(4);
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
    let mut profile = fresh(6);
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
    for _ in 0..80 {
        stay(&mut profile, middle(1), 1, 0);
        if let Some(notice) = profile.notice().filter(|notice| notice.line.kind == LineKind::Quest) {
            told.push(notice.line.to_string());
        }
    }
    told.retain(|line| line.contains("Lanternmouth"));
    told.dedup();
    assert_eq!(told, ["Quest done: Land in Lanternmouth"]);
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
    assert!(view.road.len() == 6 && view.road.iter().all(|step| step.kind == "Glider canvas"));
    assert!(view.road[0].marks_to_go >= u64::from(view.need - view.into));
}
