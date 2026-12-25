//! The Locker page between the saved state and the interface. A part appears on the page as soon as something in the
//! game obeys it: add its shelf in [`shelf`], what is worn in [`worn`] and what a choice changes in [`choose`]. Names and
//! sentences are in `goods`.
use super::goods::{self, Field};
use crate::{
    config::Config,
    connect::{backs, colours, gestures, wardrobe},
    wings::GLIDERS,
};
use pal_core::{colourway, Emote, LockerAct, LockerColour, LockerPart, LockerView, BACKDROPS};
use pal_profile::{earned_piece, stock, Profile, PIECES};
use std::sync::LazyLock;

/// The open part is kept in the settings file, so that the Locker opens where it was left.
const OPEN: &str = "locker_part";
const BACKDROP: &str = "backdrop";
/// What a new player sees: the city across the water gives the figure a clear outline.
const FIRST_BACKDROP: u8 = 1;

pub fn view(config: &Config) -> LockerView {
    let parts: Vec<LockerPart> = LockerPart::ALL.into_iter().filter(|part| !shelf(config, *part).is_empty()).collect();
    let open = config.prefs.extra(OPEN).and_then(|name| parts.iter().find(|part| part.title() == name));
    let part = open.copied().unwrap_or_default();
    let shelf = shelf(config, part);
    let worn = worn(config, part);
    LockerView {
        part,
        chosen: shelf.iter().position(|(number, _)| *number == worn).map(|place| place as u8),
        shelf: shelf.into_iter().map(|(_, item)| item).collect(),
        wheel: gestures::places(&config.prefs).map(|gesture| gesture.map(|gesture| gesture.def().name)),
        colours: if part == LockerPart::Outfit { palette(config.outfit) } else { Vec::new() },
        colour: colour(config),
        parts,
        backdrop: backdrop(config),
        backdrops_ready: BACKDROPS.len() as u8,
    }
}

/// Marks what the player does not have yet, and says how it is earned. What he wears stays his, and what comes with an outfit is
/// never locked on it. A gesture that lies on his wheel stays usable; taken off, one that is for sale has to be bought.
pub fn lock(profile: &Profile, view: &mut LockerView) {
    /// The page keeps sentences for the whole run, the profile makes them anew.
    static EARNED: LazyLock<Vec<(&str, String)>> =
        LazyLock::new(|| PIECES.iter().map(|piece| (piece.key, piece.line())).collect());
    let with_outfit = matches!(view.part, LockerPart::Pickaxe | LockerPart::Back | LockerPart::Glider).then_some(0);
    for (place, item) in view.shelf.iter_mut().enumerate() {
        let place = place as u8;
        let saved = goods::saved_as(item.id);
        let on_wheel = view.part == LockerPart::Gestures && view.wheel.contains(&Some(item.name));
        if Some(place) == view.chosen || Some(place) == with_outfit || on_wheel || profile.owns(saved) {
            continue;
        }
        item.earn = if earned_piece(saved).is_some() {
            EARNED.iter().find(|(key, _)| *key == saved).map(|(_, line)| line.as_str())
        } else {
            stock::row(saved).map(|_| "In the Item Shop.")
        };
    }
}

/// Does what was pressed. The page itself offers nothing that is locked. Numbers in a press are places on the shelf.
pub fn act(config: &mut Config, act: LockerAct) {
    let number = |config: &Config, part, place: u8| shelf(config, part).get(place as usize).map(|(number, _)| *number);
    match act {
        LockerAct::Part(part) => config.prefs.set_extra(OPEN, part.title()),
        LockerAct::Choose(part, place) => {
            if let Some(number) = number(config, part, place) {
                choose(config, part, number);
            }
        }
        LockerAct::Backdrop(place) => {
            if let Some(number) = number(config, LockerPart::Backdrop, place) {
                choose(config, LockerPart::Backdrop, number);
            }
        }
        LockerAct::Colour(index) => {
            if let Some(number) = colours::offered(config.outfit).get(index as usize) {
                colours::choose(config, Some(*number));
            }
        }
        LockerAct::Wheel { place, gesture } => {
            if let Some(gesture) = self::gesture(config, gesture) {
                gestures::put(&mut config.prefs, place as usize, Some(gesture));
            }
        }
    }
}

/// The gesture at this place on the shelf of gestures.
pub fn gesture(config: &Config, place: u8) -> Option<Emote> {
    let (number, _) = *shelf(config, LockerPart::Gestures).get(place as usize)?;
    Emote::ALL.get(number? as usize).copied()
}

/// Everything for one part, in the order of the page.
fn shelf(config: &Config, part: LockerPart) -> Vec<Field> {
    match part {
        LockerPart::Outfit => goods::outfits(pal_character::OUTFITS_READY),
        LockerPart::Back => {
            // the page stays, also for an outfit on whose back nothing fits
            let others = if backs::fits(config.outfit) { goods::backs() } else { Vec::new() };
            [vec![goods::with_outfit(goods::own_back(config.outfit))], others].concat()
        }
        LockerPart::Pickaxe => {
            // its own paint may not be on the shelf, the tool itself is
            let mesh = |number: u8| wardrobe::PICKAXES.get(number as usize).map(|piece| piece.mesh);
            let brought = mesh(wardrobe::pickaxe_of(config.outfit));
            let tools = goods::pickaxes();
            let own = tools.iter().find(|(number, _)| number.and_then(mesh) == brought);
            [vec![goods::with_outfit(own.map_or("", |(_, tool)| tool.id))], tools].concat()
        }
        LockerPart::Glider if GLIDERS => {
            let all = goods::gliders();
            let own = all.get(goods::glider_of(config.outfit) as usize);
            [vec![goods::with_outfit(own.map_or("", |(_, glider)| glider.id))], all].concat()
        }
        LockerPart::Trail => goods::trails(),
        LockerPart::Gestures => goods::gestures(),
        LockerPart::Backdrop => goods::backdrops(),
        _ => Vec::new(),
    }
}

/// The number of what he wears; None: what the outfit brings along.
fn worn(config: &Config, part: LockerPart) -> Option<u8> {
    let wear = wardrobe::wear(config);
    match part {
        LockerPart::Outfit => Some(config.outfit),
        LockerPart::Back => wear.back,
        LockerPart::Pickaxe => wear.pickaxe,
        LockerPart::Glider => wear.glider,
        LockerPart::Trail => Some(wear.trail.unwrap_or(0)),
        LockerPart::Backdrop => Some(backdrop(config)),
        _ => None,
    }
}

/// For scripts: opens a part by its name and puts on the thing with this saved number, None for what comes with the outfit. False if
/// there is no such part or thing.
pub fn put_on(config: &mut Config, part: &str, number: Option<u8>) -> bool {
    const PARTS: [(&str, LockerPart); 4] = [
        ("back", LockerPart::Back),
        ("pickaxe", LockerPart::Pickaxe),
        ("glider", LockerPart::Glider),
        ("trail", LockerPart::Trail),
    ];
    let Some((_, part)) = PARTS.into_iter().find(|(name, _)| *name == part) else { return false };
    if !shelf(config, part).iter().any(|(there, _)| *there == number) {
        return false;
    }
    act(config, LockerAct::Part(part));
    choose(config, part, number);
    true
}

fn choose(config: &mut Config, part: LockerPart, number: Option<u8>) {
    match (part, number) {
        (LockerPart::Outfit, Some(outfit)) => config.outfit = outfit,
        (LockerPart::Back, _) => wardrobe::choose_back(config, number),
        (LockerPart::Pickaxe, _) => wardrobe::choose_pickaxe(config, number),
        (LockerPart::Glider, _) => wardrobe::choose_glider(config, number),
        (LockerPart::Trail, _) => wardrobe::choose_trail(config, number),
        (LockerPart::Backdrop, Some(place)) => config.prefs.set_extra(BACKDROP, &place.to_string()),
        _ => {}
    }
}

/// The colours an outfit was made in, then its colourways; nothing if there are none.
fn palette(outfit: u8) -> Vec<LockerColour> {
    let Some(cloth) = colourway::cloth(outfit) else { return Vec::new() };
    let colour = |number: u8| match number.checked_sub(1).and_then(|way| cloth.ways.get(way as usize)) {
        Some(way) => LockerColour { name: way.name, paint: [way.to[0], way.to[1]] },
        None => LockerColour { name: "As Made", paint: [cloth.from[0], cloth.from[1]] },
    };
    colours::offered(outfit).into_iter().map(colour).collect()
}

/// The place of the worn colours in [`palette`].
fn colour(config: &Config) -> u8 {
    let worn = colours::chosen(config).unwrap_or(0);
    colours::offered(config.outfit).iter().position(|number| *number == worn).unwrap_or(0) as u8
}

/// The chosen place behind the player; [`FIRST_BACKDROP`] if the file names none or one that is not there.
fn backdrop(config: &Config) -> u8 {
    let saved: Option<u8> = config.prefs.extra(BACKDROP).and_then(|number| number.parse().ok());
    saved.filter(|saved| goods::backdrops().iter().any(|(number, _)| *number == Some(*saved))).unwrap_or(FIRST_BACKDROP)
}

/// The trail behind a falling or gliding player, in the order of pal_fx. None: he has chosen none. The settings count from 1, see
/// [`pal_core::Wear`].
pub fn trail(config: &Config) -> Option<usize> {
    wardrobe::wear(config).trail?.checked_sub(1).map(usize::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(config: &Config) -> Config {
        Config::parse(config.text().as_bytes())
    }

    #[test]
    fn a_new_player_sees_every_page_whatever_he_wears() {
        use LockerPart::*;
        for outfit in 0..pal_character::OUTFITS_READY as u8 {
            let mut config = Config { outfit, ..Default::default() };
            for part in [Outfit, Back, Pickaxe, Glider, Gestures, Backdrop] {
                act(&mut config, LockerAct::Part(part));
                let mut view = view(&config);
                lock(&Profile::new(1), &mut view);
                assert!(view.parts.contains(&part) && view.part == part && !view.shelf.is_empty(), "{outfit}: {part:?}");
                assert!(part == Gestures || view.chosen.is_some(), "{outfit}: nothing worn in {part:?}");
            }
        }
    }

    /// Leadline, Dulse and whoever else waits for a yes: no way leads to them, whatever number a file, a friend or a script names.
    /// The bots: `nobody_wears_an_outfit_that_is_not_offered` in `connect::teams`.
    #[test]
    fn nobody_reaches_an_outfit_that_waits_for_its_yes() {
        use pal_character::{OUTFITS_READY, OUTFIT_NAMES, WAITING};
        use pal_profile::{stock::STOCK, PIECES};
        let mut meshes = pal_core::MeshRegistry::new();
        pal_character::register(&mut meshes);
        let shape = |slot: usize| meshes.asset(meshes.id(&format!("outfit/{slot}"))).lods[0].verts.len();
        let shipped = crate::assets::content_files(1);
        for name in WAITING {
            let slot = OUTFIT_NAMES.iter().position(|known| known == name).expect(name);
            assert!(slot >= OUTFITS_READY, "{name} is offered");
            let mut config = Config::default();
            assert!(view(&config).shelf.iter().all(|item| item.name != *name), "{name} stands in the Locker");
            for place in 0..=u8::MAX {
                act(&mut config, LockerAct::Choose(LockerPart::Outfit, place));
                assert_ne!(config.outfit as usize, slot, "{name} can be put on");
            }
            assert_ne!(Config::parse(format!("outfit = {slot}").as_bytes()).outfit as usize, slot, "{name} comes out of the settings");
            assert!(!matches!(crate::gate::subject(name), Some(crate::gate::Subject::Outfit(_))), "{name} has a gate picture");
            assert!(STOCK.iter().all(|row| row.name != *name && row.id != format!("outfit.{slot}")), "{name} is for sale");
            assert!(PIECES.iter().all(|piece| piece.name != *name), "{name} is a reward");
            assert_eq!(shape(slot), shape(0), "a friend who sends {slot} is drawn as {name}");
            assert!(!shipped.iter().any(|file| file.starts_with(&format!("hero_outfit_{slot}_"))), "the surfaces of {name} are shipped");
        }
    }

    /// The settings keep a number. These five may never change places, or a player finds somebody else in his Locker.
    #[test]
    fn a_saved_outfit_stays_the_same_person() {
        for (number, name) in ["Datum", "Tidewright", "Kilnhand", "Weatherglass", "Davit"].iter().enumerate() {
            let config = Config::parse(format!("outfit = {number}").as_bytes());
            let page = view(&config);
            let worn = page.chosen.expect(name);
            assert_eq!((page.shelf[worn as usize].name, pal_character::OUTFIT_NAMES[number]), (*name, *name));
        }
    }

    #[test]
    fn an_outfit_is_worn_and_kept_wherever_it_stands() {
        let mut config = Config::default();
        for (place, item) in view(&config).shelf.iter().enumerate() {
            act(&mut config, LockerAct::Choose(LockerPart::Outfit, place as u8));
            let read = saved(&config);
            assert_eq!((view(&read).chosen, format!("outfit.{}", read.outfit)), (Some(place as u8), item.id.to_string()));
        }
    }

    #[test]
    fn a_pickaxe_is_worn_until_the_one_of_the_outfit_comes_back() {
        let mut config = Config::default();
        act(&mut config, LockerAct::Part(LockerPart::Pickaxe));
        assert_eq!(view(&config).chosen, Some(0));
        for (place, (number, _)) in goods::pickaxes().into_iter().enumerate() {
            act(&mut config, LockerAct::Choose(LockerPart::Pickaxe, place as u8 + 1));
            let read = saved(&config);
            assert_eq!((view(&read).chosen, wardrobe::wear(&read).pickaxe), (Some(place as u8 + 1), number));
        }
        act(&mut config, LockerAct::Choose(LockerPart::Pickaxe, 0));
        assert_eq!(wardrobe::wear(&config).pickaxe, None);
    }

    #[test]
    fn a_back_piece_has_the_number_of_the_game() {
        let mut config = Config::default();
        act(&mut config, LockerAct::Part(LockerPart::Back));
        for (place, name) in [(1, "Nothing"), (5, "Water Gauge")] {
            act(&mut config, LockerAct::Choose(LockerPart::Back, place));
            let view = view(&saved(&config));
            assert_eq!((view.shelf[place as usize].name, view.chosen), (name, Some(place)));
            assert_eq!(wardrobe::wear(&config).back, Some(place - 1));
        }
    }

    #[test]
    fn a_glider_has_the_number_of_the_game() {
        let mut config = Config::default();
        act(&mut config, LockerAct::Part(LockerPart::Glider));
        act(&mut config, LockerAct::Choose(LockerPart::Glider, 4));
        let view = view(&saved(&config));
        assert_eq!((view.chosen, view.shelf[4].id, wardrobe::wear(&config).glider), (Some(4), "glider.3", Some(3)));
    }

    #[test]
    fn a_gesture_goes_to_its_place_and_is_never_on_the_wheel_twice() {
        let mut config = Config::default();
        act(&mut config, LockerAct::Part(LockerPart::Gestures));
        let before = view(&config);
        let moved = before.shelf.iter().position(|item| Some(item.name) == before.wheel[2]).expect("on the wheel") as u8;
        act(&mut config, LockerAct::Wheel { place: 5, gesture: moved });
        let mut after = before.wheel;
        (after[2], after[5]) = (None, before.wheel[2]);
        assert_eq!(view(&saved(&config)).wheel, after);
        act(&mut config, LockerAct::Wheel { place: 99, gesture: moved });
        act(&mut config, LockerAct::Wheel { place: 1, gesture: 200 });
        assert_eq!(view(&config).wheel, after);
    }

    #[test]
    fn colours_belong_to_the_outfit() {
        if !colours::ON {
            return;
        }
        let mut config = Config { outfit: 1, ..Default::default() };
        act(&mut config, LockerAct::Colour(3));
        act(&mut config, LockerAct::Colour(200));
        assert_eq!((view(&config).colour, wardrobe::wear(&config).colours), (3, Some(3)));
        act(&mut config, LockerAct::Choose(LockerPart::Outfit, 2));
        assert_eq!(view(&config).colour, 0);
    }

    #[test]
    fn beta_offers_all_colours_and_ignores_invalid_saves() {
        if !colours::ON {
            return;
        }
        let mut config = Config { outfit: 3, ..Default::default() };
        let names: Vec<_> = view(&config).colours.iter().map(|colour| colour.name).collect();
        assert_eq!(names.len(), 1 + pal_core::colourway::ways(3).len());
        act(&mut config, LockerAct::Colour(1));
        assert_eq!((view(&config).colour, wardrobe::wear(&config).colours), (1, Some(1)));
        colours::choose(&mut config, Some(255));
        assert_eq!((view(&config).colour, wardrobe::wear(&config).colours), (0, None));
    }

    #[test]
    fn the_first_trail_is_number_nought_of_the_effects() {
        let mut config = Config::default();
        assert_eq!(trail(&config), None);
        choose(&mut config, LockerPart::Trail, Some(1));
        assert_eq!(trail(&saved(&config)), Some(0));
        choose(&mut config, LockerPart::Trail, Some(0));
        assert_eq!(trail(&config), None);
    }

    #[test]
    fn only_what_is_missing_is_locked() {
        let mut view = LockerView { part: LockerPart::Back, chosen: Some(2), ..Default::default() };
        let for_sale = stock::STOCK.first().map_or("", |row| row.id);
        view.shelf = [for_sale, "back.0", for_sale, for_sale].map(|id| goods::with_outfit(id).1).to_vec();
        lock(&Profile::new(1), &mut view);
        let locked: Vec<bool> = view.shelf.iter().map(|item| item.earn.is_some()).collect();
        assert_eq!(locked, [false, false, false, true]);
    }

    /// The page offers nothing that is locked, so what is locked here cannot be put on the wheel.
    #[test]
    fn a_gesture_for_sale_is_locked_unless_it_is_on_the_wheel() {
        let mut config = Config::default();
        act(&mut config, LockerAct::Part(LockerPart::Gestures));
        let locked = |config: &Config, profile: &Profile, name: &str| {
            let mut view = view(config);
            lock(profile, &mut view);
            view.shelf.iter().find(|item| item.name == name).expect("on the shelf").earn
        };
        let mut profile = Profile::new(1);
        let (sold, name) = (Emote::LevelBest, Emote::LevelBest.def().name);
        assert_eq!(locked(&config, &profile, name), Some("In the Item Shop."));
        assert!(pal_core::FIRST_WHEEL.iter().all(|gesture| locked(&config, &profile, gesture.def().name).is_none()));
        // he had it before it was for sale
        gestures::put(&mut config.prefs, 4, Some(sold));
        assert_eq!(locked(&config, &profile, name), None);
        gestures::put(&mut config.prefs, 4, None);
        assert!(locked(&config, &profile, name).is_some());
        profile.stage_chits(2_000);
        profile.buy(sold.def().id).expect("affordable");
        assert_eq!(locked(&config, &profile, name), None);
    }

    #[test]
    fn a_backdrop_is_kept_and_a_wrong_one_is_not() {
        let mut config = Config::default();
        assert_eq!(view(&config).backdrop, FIRST_BACKDROP);
        act(&mut config, LockerAct::Part(LockerPart::Backdrop));
        let place = view(&config).shelf.iter().position(|item| item.id == "backdrop.3").expect("the rig") as u8;
        act(&mut config, LockerAct::Backdrop(place));
        act(&mut config, LockerAct::Backdrop(9));
        let view = view(&saved(&config));
        assert_eq!((view.backdrop, view.chosen), (3, Some(place)));
    }

    #[test]
    fn nothing_that_is_missing_can_be_worn() {
        let mut config = Config::default();
        act(&mut config, LockerAct::Choose(LockerPart::Outfit, 200));
        act(&mut config, LockerAct::Choose(LockerPart::Backdrop, 200));
        let view = view(&config);
        assert_eq!((view.part, view.chosen, view.backdrop), (LockerPart::Outfit, Some(0), FIRST_BACKDROP));
    }
}
