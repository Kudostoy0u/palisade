//! What the pages of the lobby show in pictures and in tests: `examples/lobby.rs` draws these views, and
//! `src/lobby/small_print.rs` measures the type on them.
use pal_core::{lobby::*, rehearsal::Rehearsal, scene::*, *};

/// Eye of the lobby camera, metres, and its opening: 1.8 m of figure fill 66 % of the height.
pub const EYE: Vec3 = vec3(0.0, 1.036, 0.0);
pub const FOV: f32 = 0.577;
pub const TALL: f32 = 1.8;
/// Where the discs stand, metres.
pub const DISCS: [Vec3; PLACES] =
    [vec3(0.0, 0.0, -4.6), vec3(-1.02, 0.0, -7.0), vec3(1.12, 0.0, -7.0), vec3(2.02, 0.0, -9.2)];

pub struct Sample {
    pub name: &'static str,
    pub page: LobbyPage,
    pub mode: MatchMode,
    /// A scene of [`Rehearsal`]; empty: a build without friends.
    pub people: &'static str,
    /// Opens the page with the modes, asks "Quit?" or presses a tile.
    pub press: Option<Vec2>,
    /// Where the pointer rests, design units.
    pub pointer: Vec2,
}

pub fn samples() -> Vec<Sample> {
    let mode = |team, build| MatchMode { team, build };
    let away = vec2(-50.0, -50.0);
    let card = vec2(160.0, 620.0);
    let play = |name, mode, people, press, pointer| Sample { name, page: LobbyPage::Play, mode, people, press, pointer };
    let page = |name, page| Sample { name, page, mode: mode(TeamSize::Solo, true), people: "", press: None, pointer: away };
    vec![
        play("solo", mode(TeamSize::Solo, true), "alone", None, away),
        play("duo", mode(TeamSize::Duo, false), "duo", None, vec2(180.0, 720.0)),
        play("squad", mode(TeamSize::Squad, true), "full", None, vec2(430.0, 30.0)),
        play("asked", mode(TeamSize::Trio, true), "asked", None, away),
        play("offline", mode(TeamSize::Squad, true), "", None, away),
        play("alone", mode(TeamSize::Squad, true), "", Some(vec2(436.0, 455.0)), away),
        play("modes", mode(TeamSize::Solo, true), "", Some(card), vec2(500.0, 620.0)),
        play("quit", mode(TeamSize::Duo, true), "duo", Some(vec2(1228.0, 54.0)), vec2(730.0, 490.0)),
        page("locker", LobbyPage::Locker),
        page("wheel", LobbyPage::Locker),
        // a locked thing is pressed: the head of the page says how it is earned
        Sample { press: Some(vec2(265.0, 464.0)), ..page("names", LobbyPage::Locker) },
        page("trails", LobbyPage::Locker),
        page("quests", LobbyPage::Quests),
        page("profile", LobbyPage::Profile),
    ]
}

/// A shelf for pictures only; the application shows what exists.
fn locker(part: LockerPart) -> LockerView {
    use Rarity::*;
    let item = |id, name, line, rarity, earn| LockerItem { id, name, line, rarity, earn, colours: None };
    let outfits = vec![
        item("outfit.0", "Datum", "Surveyor. Knows where the ground begins.", Common, None),
        item("outfit.1", "Tidewright", "Repairs boats between two tides.", Uncommon, None),
        item("outfit.2", "Kilnhand", "Smells of clay and hot brick.", Rare, None),
        item("outfit.3", "Weatherglass", "Reads the Squall an hour early.", Rare, None),
        item("outfit.4", "Davit", "Lifts what others leave behind.", Legendary, None),
        item("outfit.5", "Clinker", "Walls one brick thick.", Epic, None),
        item("outfit.6", "Fetch", "Brings her own weather.", Legendary, Some("Comes with level 20")),
    ];
    let ready = Emote::ALL.into_iter().filter(|gesture| gesture.ready());
    let gestures: Vec<_> = ready.map(|gesture| gesture.def()).map(|def| item(def.id, def.name, def.line, Rare, None)).collect();
    let wheel = [Some(Emote::ALL[0].def().name), Some(Emote::ALL[1].def().name), None, None, None, None, None, None];
    let shelf = if part == LockerPart::Gestures { gestures } else { outfits };
    let parts = LockerPart::ALL.to_vec();
    LockerView { part, parts, shelf, chosen: Some(4), wheel, backdrops_ready: 1, ..Default::default() }
}

fn trails() -> LockerView {
    let names = [("trail.none", "Nothing"), ("trail.0", "Coral Dashes"), ("trail.1", "Crimson Seeds"), ("trail.2", "Brass Sparks"), ("trail.3", "White Streaks")];
    let rarities = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic, Rarity::Legendary];
    let item = |((id, name), rarity)| LockerItem { id, name, line: "", rarity, earn: None, colours: None };
    let shelf = names.into_iter().zip(rarities).map(item).collect();
    LockerView { part: LockerPart::Trail, shelf, chosen: Some(1), ..locker(LockerPart::Trail) }
}

/// Names that need two lines or smaller letters, free, worn and locked, and an empty choice.
fn long_names() -> LockerView {
    let item = |id, name, earn| LockerItem { id, name, line: "", rarity: Rarity::Rare, earn, colours: None };
    let shelf = vec![
        item("back.outfit.0", "With the Outfit", None),
        item("back.none", "Nothing", None),
        item("pickaxe.1.crane", "Kedge, Crane Orange", None),
        item("pickaxe.1.crane", "Kedge, Crane Orange", Some("In the Item Shop.")),
        item("glider.0", "Glider as Issued", None),
        item("glider.0", "Glider as Issued", Some("Reach rank 12")),
        item("picture.missing", "City across the water", None),
    ];
    LockerView { part: LockerPart::Back, shelf, chosen: Some(2), ..locker(LockerPart::Back) }
}

/// What the application would hand over.
pub fn view(sample: &Sample, size: Vec2) -> HudState {
    let mut state = HudState { screen: Screen::Menu, size, scale: 2.0, time: 1.7, dt: 1.0 / 60.0, ..Default::default() };
    state.cam = Camera { pos: EYE, fov_y: FOV, ..Default::default() };
    state.home = HomeView::offline(sample.mode, [Fill::Bot; PLACES - 1], 50, 0, 4);
    state.home.build_choice = true;
    if !sample.people.is_empty() {
        state.social = Rehearsal::at("Ada", sample.people).view().clone();
    }
    let quest = |text: &str, done, goal, reward| TodayQuest { text: text.into(), done, goal, reward };
    // in the sample "duo" the reward was taken already
    let mut quests = quests();
    if let (true, Some(row)) = (sample.name == "duo", quests.day.get_mut(1)) {
        row.state = QuestState::Paid;
    }
    state.lobby = LobbyView {
        on: true,
        chits: Some(1240),
        level: 12,
        level_done: 0.62,
        level_marks: [1240, 2000],
        page: sample.page,
        locker: match sample.name {
            "wheel" => locker(LockerPart::Gestures),
            "names" => long_names(),
            "trails" => trails(),
            _ => locker(LockerPart::Outfit),
        },
        today: vec![
            quest("Open 5 salvage lockers", 3, 5, 80),
            quest("Hit 3 targets beyond 100 m", 3, 3, 120),
            quest("Drive 2 km in one match", 0, 2, 60),
        ],
        quests,
        profile: profile(),
        ..Default::default()
    };
    let mates = state.social.party.as_ref().map(|party| party.mates.clone()).unwrap_or_default();
    for (index, disc) in state.lobby.discs.iter_mut().enumerate() {
        disc.feet = Some(DISCS[index]);
        disc.head = Some(DISCS[index] + vec3(0.0, TALL, 0.0));
        let guest = |mate: &MateView| DiscGuest { name: mate.name.clone(), level: mate.level.into(), ready: mate.ready, here: mate.here };
        disc.who = match mates.get(index) {
            Some(mate) => Some(guest(mate)),
            None if index == 0 => Some(DiscGuest { name: "Ada".into(), level: 12, ready: false, here: true }),
            None => None,
        };
        if disc.who.is_none() && index < sample.mode.team.people() {
            disc.note = "Bot joins".into();
        }
    }
    state
}

/// The longest words the real quests have, in every state a row can be in.
fn quests() -> QuestsView {
    use QuestState::*;
    let row = |title: &str, done, goal, reward, state, note| QuestRow { title: title.into(), note, done, goal, reward, one_match: false, state };
    let names = [
        "Carillon", "Lanternmouth", "Zenith", "The Slipway", "Kerfwood", "Quillhaven", "Copperleaf", "The Shoals",
        "Old Cut", "Saltmarsh", "Highfield",
    ];
    let story = |name: &'static str| StoryView {
        name,
        line: "One sentence about this place, as long as the longest one that there is.",
        chapters: vec![
            row(&format!("Land in {name}"), 1, 1, 60, Paid, ""),
            row(&format!("Walk one kilometre in {name}"), 1000, 1000, 80, Ready, ""),
            row(&format!("Open six salvage lockers in {name}"), 2, 6, 100, Open, "The department store kept one on every floor. Good habits outlive good shops."),
            row(&format!("Gather 300 wood in {name}"), 0, 300, 120, Later, ""),
            row(&format!("Play in {name} for 15 minutes"), 0, 15, 150, Later, ""),
        ],
        key: "story.glider.city",
        kind: "Glider canvas",
        canvas: "Carillon verdigris",
        colours: [[0x5E, 0x94, 0x86], [0xE3, 0xA0, 0x8E]],
        ..Default::default()
    };
    QuestsView {
        day: vec![
            row("Open four salvage lockers in one match", 4, 4, 120, Ready, ""),
            row("Survive four circles of the Squall", 1, 4, 80, Open, ""),
            row("Visit three named places in one match", 3, 3, 60, Paid, ""),
        ],
        week: vec![
            row("Walk twenty kilometres", 12_400, 20_000, 300, Open, ""),
            row("Deal 2,000 damage to opponents", 640, 2_000, 300, Open, ""),
            row("Finish in the better half five times", 5, 5, 300, Ready, ""),
        ],
        day_left: 62_940,
        week_left: 407_000,
        stories: names.map(story).to_vec(),
        ..Default::default()
    }
}

fn profile() -> ProfileView {
    let step = |level, name: &str, marks_to_go| RoadStep {
        level,
        key: "",
        kind: "Glider".into(),
        name: name.into(),
        colours: [[0xD9, 0x4E, 0x30], [0xF7, 0xF0, 0xE1]],
        marks_to_go,
    };
    let past = |place, eliminations, marks, line: &str| PastMatch { place, of: 50, eliminations, marks, line: line.into(), won: place == 1, ..Default::default() };
    ProfileView {
        name: "Ada".into(),
        level: 12,
        title: "Chainhand".into(),
        into: 1240,
        need: 2000,
        road: vec![
            step(13, "Tomato", 760),
            step(17, "Cobalt", 5_554),
            step(22, "Straw and cranberry", 11_000),
            step(26, "Rosehip", 16_000),
            step(27, "Snow mint", 18_000),
            step(31, "Salt blue", 25_000),
        ],
        matches: 112,
        wins: 3,
        eliminations: 1_249,
        best_place: 1,
        best_reach: 184,
        secs_played: 41_860,
        favourite: Some((ItemKind::BattleRifle, 1_103)),
        places: [10, 17],
        last: vec![
            past(1, 6, 1_285, "Quillhaven. The last one standing"),
            past(27, 1, 285, "Copperleaf. Eliminated by Gannet, Heavy Assault Rifle"),
            past(43, 0, 176, "The Slipway. Eliminated by Emeka, Bolt-Action Sniper"),
            past(15, 2, 773, "Lanternmouth. Eliminated by Cobble, Assault Rifle"),
        ],
        ..Default::default()
    }
}
