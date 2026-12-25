//! Interface sounds that follow from what the screen shows, not from a button: a named place is reached, the
//! words of a win land, something is refused.
use pal_audio::UiSound;
use pal_core::{HudState, Screen};

/// What the last frame showed.
#[derive(Default)]
pub struct UiSounds {
    /// Name of the place on the screen.
    place: Option<String>,
    /// The sentence that says why something was refused.
    refusal: Option<String>,
}

impl UiSounds {
    /// Call once a frame with what the interface drew. `refused`: a press on something that cannot be done now.
    /// `ending`: the sounds that the end of the match asks for.
    pub fn follow(
        &mut self,
        h: &HudState,
        refused: bool,
        ending: impl Iterator<Item = UiSound>,
    ) -> Vec<UiSound> {
        let won = h.ending.as_ref().is_some_and(|ending| ending.won);
        let mut sounds: Vec<UiSound> = ending
            .map(|sound| if won && sound == UiSound::RecapPlace { UiSound::WinLine } else { sound })
            .collect();

        let place = h.location.as_ref().map(|(name, _)| name.clone());
        if place.is_some() && place != self.place && h.screen == Screen::Playing {
            sounds.push(UiSound::PlaceName);
        }
        self.place = place;

        let refusal = h.social.note.as_ref().filter(|(_, wrong)| *wrong).map(|(words, _)| words.clone());
        let told = refusal.is_some() && refusal != self.refusal;
        self.refusal = refusal;
        if refused || told {
            sounds.push(UiSound::Denied);
        }
        sounds
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::Ending;
    use std::iter::empty;

    fn at(place: &str, age: f32) -> HudState {
        HudState { screen: Screen::Playing, location: Some((place.into(), age)), ..Default::default() }
    }

    fn count(sounds: &[UiSound], sound: UiSound) -> usize {
        sounds.iter().filter(|other| **other == sound).count()
    }

    #[test]
    fn a_place_is_heard_once_when_its_name_appears() {
        let mut ui = UiSounds::default();
        let mut heard = vec![];
        for (place, age) in [("Kilnmouth", 0.0), ("Kilnmouth", 0.02), ("Kilnmouth", 3.9), ("Tallow Yard", 0.0)] {
            heard.extend(ui.follow(&at(place, age), false, empty()));
        }
        heard.extend(ui.follow(&HudState { screen: Screen::Playing, ..Default::default() }, false, empty()));
        heard.extend(ui.follow(&at("Tallow Yard", 0.0), false, empty()));
        assert_eq!(count(&heard, UiSound::PlaceName), 3);
        let map = HudState { screen: Screen::Map, ..at("Kilnmouth", 0.0) };
        assert!(ui.follow(&map, false, empty()).is_empty(), "the map hides the name");
    }

    #[test]
    fn only_a_win_sounds_like_one() {
        for (won, expected) in [(true, UiSound::WinLine), (false, UiSound::RecapPlace)] {
            let state = HudState { ending: Some(Ending { won, ..Default::default() }), ..Default::default() };
            let ending = [UiSound::RecapPlace, UiSound::RecapTag].into_iter();
            let heard = UiSounds::default().follow(&state, false, ending);
            assert!(heard == [expected, UiSound::RecapTag]);
        }
    }

    #[test]
    fn a_refusal_is_heard_once() {
        let mut ui = UiSounds::default();
        let mut state = HudState { screen: Screen::Menu, ..Default::default() };
        state.social.note = Some(("Nobody has this code".into(), true));
        let heard = [ui.follow(&state, false, empty()), ui.follow(&state, false, empty())].concat();
        assert_eq!(count(&heard, UiSound::Denied), 1);
        state.social.note = Some(("Marlow is on his way".into(), false));
        assert!(ui.follow(&state, false, empty()).is_empty(), "good news is no refusal");
        assert_eq!(count(&ui.follow(&state, true, empty()), UiSound::Denied), 1);
    }
}
