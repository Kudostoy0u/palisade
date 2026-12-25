//! The shop's money: a purchase is whole or did not happen, whatever the disk or the player does.
use pal_core::*;
use pal_profile::stock::STOCK;
use pal_profile::*;
use std::fs;
use std::path::PathBuf;

/// Thursday, 24 December 2026, 06:00 UTC.
const NOW: u64 = 1_798_092_000;
const BUOY: &str = "paint.glider.buoy";
const NIGHT: &str = "paint.glider.night";
const RUST: &str = "paint.glider.rust";
/// Things of the day with a stock as large as today's.
const FULL_DAY: usize = 6;
/// Belongs to rank 2.
const HARBOUR: &str = "glider.harbour";
/// A file a released version 1 wrote in every respect that matters here: 1,471 marks, a rank canvas worn.
const OLD_BODY: &str = "PALISADE SURVEY LOG 1\nseed 77\nmarks 1471\nrank 3\nmatches 4\nwins 1\nsecs 2400\n\
    shots 90\nhits 30\ncharted Port Ballast\ndraws 5\nswap 1\nunlock glider.harbour\nunlock stake.mustard\n\
    wear glider.harbour\nresult 1766500000|7|50|39|3|0|2|1|0|20|7|377|2|left|Port Ballast|Ode|Sandpiper SMG\n";

/// A folder of its own for every test, gone afterwards.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let path = std::env::temp_dir().join(format!("pal_shop_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Folder(path)
    }
    fn with(name: &str, body: &str) -> Folder {
        let folder = Folder::new(name);
        folder.write("survey.log", sealed(body).as_bytes());
        folder
    }
    fn open(&self) -> Opened {
        Store::open(&self.0, 1)
    }
    fn write(&self, name: &str, data: &[u8]) {
        fs::write(self.0.join(name), data).unwrap();
    }
    fn read(&self, name: &str) -> Vec<u8> {
        fs::read(self.0.join(name)).unwrap()
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Adds the checksum line.
fn sealed(body: &str) -> String {
    let sum = body
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325u64, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(0x100_0000_01b3));
    format!("{body}sum {sum:016x}\n")
}

/// A whole file of today with these lines in it.
fn file(lines: &str) -> String {
    format!("PALISADE SURVEY LOG {VERSION}\nseed 3\n{lines}")
}

fn start(profile: &mut Profile) {
    profile.begin(MatchInfo { local: 0, players: 50, outfit: 0, when: 1_766_500_000, ground_start: true });
}

fn play(profile: &mut Profile, place: u32) -> Ledger {
    start(profile);
    for _ in 0..600 {
        profile.tick(&LocalTick { dt: 0.5, pos: Vec3::ZERO, mode: MoveMode::Ground, circle: 1 });
    }
    profile.finish(&MatchEnd { place, ..Default::default() }).unwrap()
}

/// Money and what it was spent on, in one number that only playing may change.
fn worth(profile: &Profile) -> u32 {
    profile.chits() + STOCK.iter().filter(|row| profile.owns(row.id)).map(|row| row.price).sum::<u32>()
}

fn view(profile: &Profile) -> StoreView {
    let mut view = StoreView::default();
    profile.fill_store(NOW, &mut view);
    view
}

#[test]
fn chits_are_paid_with_the_marks() {
    let mut profile = Profile::new(5);
    let mut sum = 0;
    for place in [30, 12, 1, 44] {
        let before = profile.chits();
        let ledger = play(&mut profile, place);
        assert_eq!(profile.chits() - before, ledger.chits);
        assert!(ledger.chits.abs_diff(ledger.earned / 4) <= 1);
        sum += ledger.chits;
    }
    assert_eq!((profile.chits(), u64::from(sum)), (sum, profile.marks() / 4));
}

#[test]
fn the_average_is_his_own_after_some_matches() {
    let mut profile = Profile::new(5);
    let newcomer = profile.chits_a_match();
    assert!(newcomer.is_some_and(|chits| chits > 1.0));
    let mut marks = 0;
    for match_ in 1..=5 {
        assert_eq!(profile.chits_a_match(), newcomer, "before match {match_}");
        marks += play(&mut profile, 9).earned;
    }
    let own = marks as f32 / 5.0 / MARKS_PER_CHIT as f32;
    assert!(profile.chits_a_match().is_some_and(|chits| (chits - own).abs() < 0.01), "{own}");
    assert_eq!(view(&profile).per_match, profile.chits_a_match());
}

#[test]
fn at_least_eight_gestures_belong_to_everybody() {
    let sold = |emote: &Emote| STOCK.iter().any(|row| row.ware == Ware::Gesture(*emote));
    let free = Emote::ALL.iter().filter(|emote| emote.ready() && !sold(emote)).count();
    assert!(free >= 8, "{free}");
    assert!(!FIRST_WHEEL.iter().any(sold), "a new player's wheel holds only what is his");
    for row in &STOCK {
        let Ware::Gesture(emote) = row.ware else { continue };
        assert_eq!((row.id, row.name), (emote.def().id, emote.def().name));
        assert!(emote.ready() && emote.lacks_on_home().is_none(), "{}: the stand cannot show it", row.id);
    }
}

/// Every day something stands there that a newcomer can have after two matches, and it is on sale all the time.
#[test]
fn the_first_small_thing_is_two_matches_away() {
    let page = view(&Profile::new(5));
    let near = |id: &&str| page.row(id).and_then(|row| page.matches_to(row.price)).is_some_and(|matches| matches <= 2);
    assert!(page.rows.iter().any(|row| row.price > 0 && page.matches_to(row.price) == Some(1)));
    for day in 0..60 {
        let mut page = StoreView::default();
        Profile::new(5).fill_store(NOW + day * 86_400, &mut page);
        assert!(page.daily.iter().any(near), "day {day}: {:?}", page.daily);
    }
}

#[test]
fn a_purchase_survives_the_restart() {
    let folder = Folder::with("buy", OLD_BODY);
    let mut open = folder.open();
    assert_eq!(open.profile.chits(), 367);
    open.profile.buy(BUOY).unwrap();
    assert!(open.profile.take_dirty(), "a purchase asks to be saved");
    assert!(open.profile.wear_ware(BUOY));
    open.store.save(&open.profile).unwrap();
    drop(open);
    let again = folder.open();
    assert_eq!(again.note, Note::Loaded);
    assert_eq!((again.profile.chits(), again.profile.owns(BUOY)), (167, true));
    assert_eq!(again.profile.loadout().glider.map(|finish| finish.id), Some(BUOY));
}

/// The files a crash can leave behind at each step of a save, see `write` in store.rs.
#[test]
fn a_crash_at_any_point_of_the_save_leaves_both_or_neither() {
    let folder = Folder::with("crash", OLD_BODY);
    let mut open = folder.open();
    open.store.save(&open.profile).unwrap();
    let before = folder.read("survey.log");
    open.profile.buy(BUOY).unwrap();
    open.store.save(&open.profile).unwrap();
    let after = folder.read("survey.log");
    drop(open);
    let cuts = (0..=after.len()).step_by(7).chain([after.len()]);
    let mut states: Vec<Vec<(&str, Vec<u8>)>> = vec![];
    for cut in cuts {
        let part = after[..cut].to_vec();
        // while the backup is written, while the new file is written, just before the rename
        states.push(vec![("survey.log", before.clone()), ("survey.tmp-b9", before[..cut.min(before.len())].to_vec())]);
        states.push(vec![("survey.log", before.clone()), ("survey.bak", before.clone()), ("survey.tmp-9", part.clone())]);
        // a disk that lost the end of the new file although it was renamed
        states.push(vec![("survey.log", part.clone()), ("survey.bak", before.clone())]);
        states.push(vec![("survey.log", part)]);
    }
    states.push(vec![("survey.log", after), ("survey.bak", before.clone())]);
    states.push(vec![("survey.bak", before)]);
    let mut seen = [0, 0];
    for state in &states {
        let place = Folder::new("crash_state");
        state.iter().for_each(|(name, data)| place.write(name, data));
        let profile = place.open().profile;
        // a cut file without a backup may have lost the marks themselves, so only the pairing counts there
        if profile.marks() == 1471 {
            assert_eq!(worth(&profile), 367, "note after {:?}", state.iter().map(|file| (file.0, file.1.len())));
        }
        seen[usize::from(profile.owns(BUOY))] += 1;
    }
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
}

#[test]
fn buying_says_why_not() {
    let folder = Folder::with("why", OLD_BODY);
    let mut profile = folder.open().profile;
    assert_eq!(profile.buy("paint.glider.nothing"), Err(BuyError::NotForSale));
    assert_eq!(profile.buy("glider.chart"), Err(BuyError::NotForSale), "ranks are never sold");
    assert_eq!(profile.buy(HARBOUR), Err(BuyError::NotForSale));
    assert_eq!(profile.buy(BUOY), Ok(()));
    assert_eq!(profile.buy(BUOY), Err(BuyError::AlreadyOwned));
    assert_eq!(profile.buy(NIGHT), Err(BuyError::Short(133)));
    assert_eq!((profile.chits(), profile.owns(NIGHT)), (167, false));
    start(&mut profile);
    assert_eq!(profile.buy(RUST), Err(BuyError::InMatch));
    assert_eq!(profile.take_back(BUOY), Err(ReturnError::InMatch));
}

#[test]
fn taking_back_ends_with_the_next_match() {
    let folder = Folder::with("back", OLD_BODY);
    let mut open = folder.open();
    open.profile.buy(BUOY).unwrap();
    assert!(open.profile.wear_ware(BUOY));
    open.store.save(&open.profile).unwrap();
    drop(open);
    // still possible after a restart; the standard issue comes back on
    let mut open = folder.open();
    assert_eq!(view(&open.profile).can_return, [BUOY]);
    assert_eq!(open.profile.take_back(BUOY), Ok(()));
    assert_eq!((open.profile.chits(), open.profile.loadout().glider), (367, None));
    assert_eq!(open.profile.take_back(BUOY), Err(ReturnError::NotOwned));
    // not after a match has started, and a restart does not bring it back
    open.profile.buy(BUOY).unwrap();
    open.profile.take_dirty();
    start(&mut open.profile);
    assert!(open.profile.take_dirty(), "the end of taking back asks to be saved");
    open.store.save(&open.profile).unwrap();
    drop(open);
    let Opened { mut profile, recovered, .. } = folder.open();
    assert_eq!(profile.take_back(BUOY), Err(ReturnError::TooLate));
    let cut_short = recovered.expect("the match that was under way is paid").chits;
    assert_eq!((profile.chits(), view(&profile).can_return.len()), (167 + cut_short, 0));
}

#[test]
fn old_marks_are_paid_once() {
    let folder = Folder::with("old", OLD_BODY);
    for _ in 0..10 {
        let mut open = folder.open();
        assert_eq!((open.note.clone(), open.profile.marks(), open.profile.chits()), (Note::Loaded, 1471, 367));
        assert_eq!(open.profile.loadout().glider.map(|finish| finish.id), Some(HARBOUR));
        open.store.save(&open.profile).unwrap();
    }
    let rich = Folder::with("old_rich", &OLD_BODY.replace("marks 1471", "marks 90000"));
    let mut open = rich.open();
    assert_eq!(open.profile.chits(), 1000);
    let ledger = play(&mut open.profile, 9);
    open.store.save(&open.profile).unwrap();
    assert_eq!(rich.open().profile.chits(), 1000 + ledger.chits);
}

#[test]
fn a_match_cut_short_pays_its_chits_too() {
    let folder = Folder::new("cut");
    let mut open = folder.open();
    start(&mut open.profile);
    for _ in 0..600 {
        open.profile.tick(&LocalTick { dt: 0.5, pos: Vec3::ZERO, mode: MoveMode::Ground, circle: 2 });
    }
    open.store.save(&open.profile).unwrap();
    drop(open);
    let open = folder.open();
    let paid = open.recovered.as_ref().expect("the match under way").chits;
    assert!(paid > 0 && open.profile.chits() == paid);
    drop(open);
    assert_eq!(folder.open().profile.chits(), paid, "paid twice");
}

#[test]
fn a_file_of_a_later_version_keeps_what_was_bought() {
    let mut text = file("marks 4000\nchits_since 0\nown outfit.not_yet_invented|700|1\nown paint.glider.buoy|150|0\n");
    text = text.replacen(&format!("LOG {VERSION}"), "LOG 40", 1);
    let folder = Folder::with("later", &text);
    for _ in 0..3 {
        let mut open = folder.open();
        // the unknown thing is paid for, and today's price does not matter
        assert_eq!((open.profile.chits(), open.profile.owns(BUOY)), (150, true));
        assert_eq!(view(&open.profile).rows.len(), view(&Profile::new(1)).rows.len());
        open.store.save(&open.profile).unwrap();
        assert!(String::from_utf8(folder.read("survey.log")).unwrap().contains("own outfit.not_yet_invented|700|1\n"));
    }
}

#[test]
fn strange_numbers_never_go_below_zero() {
    let big = u32::MAX;
    for (lines, chits) in [
        (format!("marks 400\nchits_since 0\nown paint.glider.buoy|{big}|0\nown paint.glider.night|{big}|0\n"), 0),
        ("marks 400\nchits_since 999999999\n".into(), 100),
        ("marks 99999999999999999\nchits_since 0\n".into(), big),
        ("marks 400\nchits_since -5\nown paint.glider.buoy|-200|0\nown |5|0\nown x\nown\n".into(), 100),
        ("marks 400\nown paint.glider.buoy|60|0\nown paint.glider.buoy|60|0\n".into(), 40),
        ("chits_since 0\nown paint.glider.buoy|200|1\n".into(), 0),
    ] {
        let mut profile = Folder::with("strange", &file(&lines)).open().profile;
        assert_eq!(profile.chits(), chits, "{lines}");
        for id in [BUOY, NIGHT, RUST] {
            let _ = (profile.buy(id), profile.take_back(id), profile.wear_ware(id));
        }
        play(&mut profile, 3);
    }
}

/// Thousands of presses in any order, with restarts in between.
#[test]
fn random_presses_never_make_or_lose_money() {
    for seed in 0..12 {
        let folder = Folder::with("random", OLD_BODY);
        let mut rng = math::Rng::new(seed);
        let mut open = folder.open();
        let mut earned = 367;
        for _ in 0..400 {
            let row = &STOCK[rng.below(STOCK.len())];
            let id = row.id;
            let profile = &mut open.profile;
            match rng.below(12) {
                0..=3 => {
                    let (had, owned) = (profile.chits(), profile.owns(id));
                    let bought = profile.buy(id).is_ok();
                    assert_eq!(bought, !owned && had >= row.price, "{id} with {had}");
                    assert_eq!(had - profile.chits(), if bought { row.price } else { 0 }, "{id}");
                }
                4..=6 => {
                    let had = profile.chits();
                    let returned = profile.take_back(id).is_ok();
                    assert_eq!(profile.chits() - had, if returned { row.price } else { 0 }, "{id}");
                }
                // only colours are worn in the profile, pieces in the settings
                7 | 8 => assert_eq!(profile.wear_ware(id), profile.owns(id) && row.finish.is_some(), "{id}"),
                9 => profile.look(id),
                10 => earned += play(profile, 1 + rng.below(50) as u32).chits,
                _ => {
                    open.store.save(&open.profile).unwrap();
                    drop(open);
                    open = folder.open();
                }
            }
            assert_eq!(worth(&open.profile), earned);
            assert!(open.profile.loadout().glider.is_none_or(|finish| open.profile.owns(finish.id)));
        }
    }
}

#[test]
fn the_page_shows_every_state() {
    let mut profile = Folder::with("page", OLD_BODY).open().profile;
    let page = view(&profile);
    let state = |page: &StoreView, id: &str| page.row(id).unwrap().state.clone();
    let front: Vec<_> = page.featured.iter().chain(&page.daily).copied().collect();
    assert_eq!((page.chits, page.fresh.clone()), (367, front.clone()), "new is what came in today");
    assert_eq!(state(&page, BUOY), WareState::Buy);
    assert_eq!(state(&page, HARBOUR), WareState::Worn);
    assert!(matches!(state(&page, "glider.chart"), WareState::Earned(words) if words.starts_with("Comes with level ")));
    assert!(page.rows.iter().all(|row| row.colours.is_some() == matches!(row.ware, Ware::Paint(_)) && !row.name.is_empty()));
    assert_eq!((page.featured.len(), page.daily.len(), page.change_in), (1, FULL_DAY, Some(18 * 3600)));
    assert!(front.iter().all(|id| page.row(id).map(|row| row.price) == stock::for_sale(id)));
    let looked = front[1];
    profile.look(looked);
    profile.buy(BUOY).unwrap();
    assert!(profile.wear_ware(BUOY));
    let page = view(&profile);
    let still_new: Vec<_> = front.into_iter().filter(|id| *id != looked && *id != BUOY).collect();
    assert_eq!(page.fresh, still_new);
    assert_eq!((state(&page, BUOY), state(&page, NIGHT)), (WareState::Worn, WareState::Short(133)));
    assert_eq!(state(&page, HARBOUR), WareState::Owned);
    // a second press takes it off
    assert!(profile.wear_ware(BUOY) && profile.loadout().glider.is_none());
}

#[test]
fn a_quest_pays_once() {
    let folder = Folder::with("claim", OLD_BODY);
    let mut open = folder.open();
    assert!(open.profile.claim("day.20811.crates", 40, None));
    assert!(open.profile.claim("week.2973.places", 150, Some(NIGHT)));
    assert!(open.profile.claim("story.port-ballast.1", 60, Some("outfit.not_yet_invented")));
    assert!(open.profile.take_dirty(), "a reward asks to be saved");
    open.store.save(&open.profile).unwrap();
    drop(open);
    let mut profile = folder.open().profile;
    for quest in ["day.20811.crates", "week.2973.places", "story.port-ballast.1"] {
        assert!(profile.claimed(quest) && !profile.claim(quest, 1000, Some(RUST)), "{quest}");
    }
    assert_eq!((profile.chits(), profile.owns(NIGHT), profile.owns(RUST)), (367 + 250, true, false));
    assert!(profile.owns("outfit.not_yet_invented"));
    assert_eq!(profile.buy(NIGHT), Err(BuyError::AlreadyOwned));
    assert_eq!(profile.take_back(NIGHT), Err(ReturnError::NotOwned), "a reward is no money");
    assert!(profile.wear_ware(NIGHT));
    // ids that would break the file
    for (quest, ware) in [("", None), ("a|b", None), ("a\nmarks 9", None), ("fine", Some("")), ("fine", Some("-"))] {
        assert!(!profile.claim(quest, 10, ware), "{quest:?} {ware:?}");
    }
    assert_eq!(profile.chits(), 617);
}

#[test]
fn a_reward_that_was_bought_before_can_still_be_given_back() {
    let mut profile = Folder::with("both", OLD_BODY).open().profile;
    profile.buy(BUOY).unwrap();
    assert!(profile.wear_ware(BUOY) && profile.claim("story.a", 0, Some(BUOY)));
    assert_eq!(profile.take_back(BUOY), Ok(()));
    assert_eq!((profile.chits(), profile.owns(BUOY)), (367, true));
    assert_eq!(profile.loadout().glider.map(|finish| finish.id), Some(BUOY), "still the player's, still worn");
}

/// Two years of quests, with one evening on which the clock stood in the year 2090.
#[test]
fn old_claims_are_folded_and_never_pay_again() {
    let folder = Folder::new("fold");
    let mut open = folder.open();
    let (mut chits, mut ids) = (0, vec![]);
    let claim = |open: &mut Opened, id: String, ids: &mut Vec<String>| {
        assert!(open.profile.claim(&id, 10, (id == "day.20811.0").then_some(RUST)), "{id}");
        ids.push(id);
        10
    };
    for day in 20_808u64..20_808 + 730 {
        for quest in 0..3 {
            chits += claim(&mut open, format!("day.{day}.{quest}"), &mut ids);
        }
        if day % 7 == 2 {
            for quest in 0..7 {
                chits += claim(&mut open, format!("week.{}.{quest}", (day + 3) / 7), &mut ids);
            }
        }
        if day == 21_000 {
            chits += claim(&mut open, "day.43900.0".into(), &mut ids);
        }
        if day % 50 == 0 {
            open.store.save(&open.profile).unwrap();
            drop(open);
            open = folder.open();
        }
        assert_eq!(open.profile.chits(), chits);
    }
    open.store.save(&open.profile).unwrap();
    let text = String::from_utf8(folder.read("survey.log")).unwrap();
    assert!(text.lines().filter(|line| line.starts_with("claim ")).count() <= 64, "{}", text.len());
    drop(open);
    let mut profile = folder.open().profile;
    assert!(ids.iter().all(|id| !profile.claim(id, 10, None)));
    assert_eq!((profile.chits(), profile.owns(RUST)), (chits, true));
}

/// Cut anywhere: a quest is paid and closed, or neither.
#[test]
fn a_damaged_claim_is_whole_or_not_there() {
    let folder = Folder::with("claim_cut", OLD_BODY);
    let mut open = folder.open();
    assert!(open.profile.claim("day.20811.crates", 45, Some(NIGHT)));
    open.store.save(&open.profile).unwrap();
    drop(open);
    let text = folder.read("survey.log");
    let from = text.windows(6).position(|part| part == b"claim ").unwrap();
    for cut in from..=text.len() {
        let place = Folder::new("claim_cut_state");
        place.write("survey.log", &text[..cut]);
        let mut profile = place.open().profile;
        let (chits, claimed) = (profile.chits(), profile.claimed("day.20811.crates"));
        assert_eq!(chits, if claimed { 412 } else { 367 }, "cut at {cut} of {}", text.len());
        assert_eq!(profile.claim("day.20811.crates", 45, None), !claimed);
    }
    for line in ["claim x|-5|-", "claim |5|-", "claim x|5", "claim", "claimed_chits -3", "claims_closed -1", "claims_closed x"] {
        let profile = Folder::with("claim_odd", &file(&format!("marks 400\nchits_since 0\n{line}\n"))).open().profile;
        assert_eq!((profile.chits(), profile.claimed("day.20811.crates")), (100, false), "{line}");
    }
    let rich = file(&format!("marks 4\nclaimed_chits {}\nclaim a|{}|-\n", u64::MAX, u32::MAX));
    assert_eq!(Folder::with("claim_rich", &rich).open().profile.chits(), u32::MAX);
}

#[test]
fn a_staged_purse_is_for_pictures_only() {
    let folder = Folder::with("staged", OLD_BODY);
    let mut open = folder.open();
    open.store.save(&open.profile).unwrap();
    let before = folder.read("survey.log");
    open.profile.stage_chits(5000);
    assert_eq!(open.profile.chits(), 5000);
    open.profile.buy(BUOY).unwrap();
    assert_eq!(open.profile.chits(), 4800);
    assert!(!open.profile.take_dirty() && open.store.save(&open.profile).is_err());
    open.profile.stage_chits(120);
    assert!(matches!(view(&open.profile).row(RUST).unwrap().state, WareState::Short(80)));
    drop(open);
    assert_eq!(folder.read("survey.log"), before);
}
