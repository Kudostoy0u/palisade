//! The Shop page between the player's profile and the interface. Prices, money and what belongs to whom are
//! decided in `pal_profile`; whatever is changed here is written to disk with the next frame (`Endings::fill`).
//! What somebody wears is a choice in the settings file: `connect::wardrobe`. Only colours are worn in the profile.
use crate::config::Config;
use crate::connect::{gestures, wardrobe};
use pal_audio::UiSound;
use pal_core::{Emote, StoreAct, StoreView, Ware, WareState, FIRST_WHEEL};
use pal_profile::{stock, Profile, UnlockKind};
use std::time::{SystemTime, UNIX_EPOCH};

/// Everybody has this one.
const FREE_OUTFIT: u8 = 0;

/// The goods as they stand now. What stands in front changes with the date.
pub fn view(profile: &Profile, config: &Config) -> StoreView {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let mut view = StoreView::default();
    profile.fill_store(now, &mut view);
    for row in &mut view.rows {
        if row.state == WareState::Owned && worn(config, row.ware) {
            row.state = WareState::Worn;
        }
        if row.state == WareState::Worn && matches!(row.ware, Ware::Paint(_)) && canvas_hidden(config) {
            row.state = WareState::Owned;
        }
    }
    let wheel = gestures::places(&config.prefs);
    view.gives_way = wheel[free_place(&wheel)].map(|gesture| gesture.def().name);
    view
}

/// The place of the wheel for a gesture that was bought: an empty one, or the last one with a gesture that everybody has
/// and can put back at any time.
fn free_place(wheel: &[Option<Emote>]) -> usize {
    let everybodys = |place: &Option<Emote>| place.is_some_and(|gesture| FIRST_WHEEL.contains(&gesture));
    wheel.iter().position(Option::is_none).or(wheel.iter().rposition(everybodys)).unwrap_or(0)
}

/// Puts a gesture on the wheel or takes it off. On a wheel that was full, one of the first gestures comes back.
fn put_on_wheel(config: &mut Config, gesture: Emote, on: bool) {
    let wheel = gestures::places(&config.prefs);
    if on {
        gestures::put(&mut config.prefs, free_place(&wheel), Some(gesture));
        return;
    }
    let Some(place) = wheel.iter().position(|there| *there == Some(gesture)) else { return };
    let back = FIRST_WHEEL.into_iter().find(|first| !wheel.contains(&Some(*first)));
    gestures::put(&mut config.prefs, place, back.filter(|_| !wheel.contains(&None)));
}

/// Colours are worn in the profile, everything else in the settings.
fn worn(config: &Config, ware: Ware) -> bool {
    let wear = wardrobe::wear(config);
    match ware {
        Ware::Outfit(number) => config.outfit == number,
        Ware::Pickaxe(number) => wear.pickaxe == Some(number),
        Ware::Glider(number) => wear.glider == Some(number),
        Ware::Back(number) => wear.back == Some(number),
        Ware::Gesture(gesture) => gestures::places(&config.prefs).contains(&Some(gesture)),
        Ware::OutfitColours(_) | Ware::Paint(_) => false,
    }
}

/// A canvas is drawn on the stock glider only; a chosen glider comes before it.
fn canvas_hidden(config: &Config) -> bool {
    wardrobe::wear(config).glider.is_some_and(|number| number > 0)
}

/// Puts a piece on or takes it off. False for colours.
fn put_on(config: &mut Config, ware: Ware, on: bool) -> bool {
    let choice = |number: u8| on.then_some(number);
    match ware {
        Ware::Outfit(number) => config.outfit = choice(number).unwrap_or(FREE_OUTFIT),
        Ware::Pickaxe(number) => wardrobe::choose_pickaxe(config, choice(number)),
        Ware::Glider(number) => wardrobe::choose_glider(config, choice(number)),
        Ware::Back(number) => wardrobe::choose_back(config, choice(number)),
        Ware::Gesture(gesture) => put_on_wheel(config, gesture, on),
        Ware::OutfitColours(_) | Ware::Paint(_) => return false,
    }
    true
}

/// Does what the player asked for, and says how it sounds.
pub fn act(profile: &mut Profile, config: &mut Config, act: StoreAct) -> Option<UiSound> {
    let piece = |id: &str| stock::row(id).map(|row| row.ware);
    match act {
        StoreAct::Look(id) => {
            profile.look(id);
            None
        }
        StoreAct::Buy(id) => match profile.buy(id) {
            Ok(()) => Some(UiSound::RankUp(0)),
            Err(why) => refused("bought", id, &why),
        },
        StoreAct::Return(id) => match profile.take_back(id) {
            Ok(()) => {
                if let Some(ware) = piece(id).filter(|ware| worn(config, *ware) && !profile.owns(id)) {
                    put_on(config, ware, false);
                }
                Some(UiSound::Back)
            }
            Err(why) => refused("taken back", id, &why),
        },
        StoreAct::Wear(id) => {
            // who puts on a canvas wants to fly it: the stock glider comes back, and what is on already stays on
            let canvas = stock::finish(id).filter(|finish| finish.kind == UnlockKind::Glider && profile.owns(id));
            if let Some(canvas) = canvas.filter(|_| canvas_hidden(config)) {
                wardrobe::choose_glider(config, None);
                if profile.worn(canvas) {
                    return Some(UiSound::Toggle);
                }
            }
            let own = piece(id).filter(|_| profile.owns(id));
            let changed = own.is_some_and(|ware| put_on(config, ware, !worn(config, ware))) || profile.wear_ware(id);
            changed.then_some(UiSound::Toggle)
        }
    }
}

/// The page offers only what is possible, so this is a mistake of ours or a very late press.
fn refused(what: &str, id: &str, why: &dyn std::fmt::Debug) -> Option<UiSound> {
    crate::warn!("shop", "{id} was not {what}: {why:?}");
    Some(UiSound::Denied)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::WareState;

    /// From the page to the profile and back, with everything in the stock: buy, wear, take off, wear, give back.
    #[test]
    fn a_thing_goes_through_the_shop() {
        for row in &stock::STOCK {
            let (mut profile, mut config, id) = (Profile::new(1), Config::default(), row.id);
            let state = |profile: &Profile, config: &Config| view(profile, config).row(id).map(|row| row.state.clone());
            let act = |profile: &mut Profile, config: &mut Config, deed| super::act(profile, config, deed);
            let refused = act(&mut profile, &mut config, StoreAct::Buy(id));
            assert_eq!(refused, Some(UiSound::Denied), "no chits yet");
            assert_eq!(act(&mut profile, &mut config, StoreAct::Wear(id)), None, "{id} is not his");
            profile.stage_chits(2_000);
            assert_eq!(act(&mut profile, &mut config, StoreAct::Buy(id)), Some(UiSound::RankUp(0)));
            assert_eq!(state(&profile, &config), Some(WareState::Owned));
            for worn in [WareState::Worn, WareState::Owned, WareState::Worn] {
                assert_eq!(act(&mut profile, &mut config, StoreAct::Wear(id)), Some(UiSound::Toggle));
                assert_eq!(state(&profile, &config), Some(worn), "{id}");
            }
            assert_eq!(act(&mut profile, &mut config, StoreAct::Return(id)), Some(UiSound::Back));
            assert!(!worn(&config, row.ware), "{id} is still worn");
            assert_eq!(view(&profile, &config).chits, 2_000);
        }
    }
    /// A full wheel gives up a gesture that everybody has, and gets one back. Two bought ones never push each other off.
    #[test]
    fn a_gesture_finds_its_place_on_the_wheel() {
        let (mut profile, mut config) = (Profile::new(1), Config::default());
        profile.stage_chits(2_000);
        let wheel = |config: &Config| gestures::places(&config.prefs);
        let last = FIRST_WHEEL[7];
        assert_eq!(view(&profile, &config).gives_way, Some(last.def().name));
        for id in ["level_best", "stake_it"] {
            act(&mut profile, &mut config, StoreAct::Buy(id));
            act(&mut profile, &mut config, StoreAct::Wear(id));
        }
        assert_eq!(wheel(&config)[6..], [Some(Emote::StakeIt), Some(Emote::LevelBest)]);
        act(&mut profile, &mut config, StoreAct::Wear("level_best"));
        assert!(!wheel(&config).contains(&None) && !wheel(&config).contains(&Some(Emote::LevelBest)));
        // a place the player left empty is taken first, and is empty again afterwards
        gestures::put(&mut config.prefs, 2, None);
        assert_eq!(view(&profile, &config).gives_way, None);
        act(&mut profile, &mut config, StoreAct::Wear("level_best"));
        assert_eq!(wheel(&config)[2], Some(Emote::LevelBest));
    }

    /// A canvas and a glider take turns: only what is seen in a match says that it is flown.
    #[test]
    fn the_last_thing_put_on_is_the_one_that_flies() {
        let (mut profile, mut config) = (Profile::new(1), Config::default());
        profile.stage_chits(2_000);
        let (canvas, glider) = ("paint.glider.night", "glider.3");
        for id in [canvas, glider] {
            act(&mut profile, &mut config, StoreAct::Buy(id));
        }
        for (put_on, other) in [(canvas, glider), (glider, canvas), (canvas, glider)] {
            act(&mut profile, &mut config, StoreAct::Wear(put_on));
            let page = view(&profile, &config);
            assert_eq!(page.row(put_on).map(|row| row.state.clone()), Some(WareState::Worn), "{put_on}");
            assert_eq!(page.row(other).map(|row| row.state.clone()), Some(WareState::Owned), "{other}");
        }
    }
}
