//! The Locker page between the saved state and the interface. A part appears on the page as soon as something in the
//! game obeys it: add its shelf in [`shelf`] and what a choice changes in [`choose`].
use crate::config::Config;
use pal_core::{LockerAct, LockerItem, LockerPart, LockerView, Rarity};

/// The open part is kept in the settings file, so that the Locker opens where it was left.
const OPEN: &str = "locker_part";
const TRAIL: &str = "trail";
/// By outfit number: id, sentence, rarity. Names come from pal_character.
const OUTFITS: [(&str, &str, Rarity); 7] = [
    ("outfit.0", "Surveyor. Measures the island before anybody builds on it.", Rarity::Common),
    ("outfit.1", "Reads the tide and is gone before it turns.", Rarity::Uncommon),
    ("outfit.2", "Fires the bricks that other people hide behind.", Rarity::Rare),
    ("outfit.3", "Knows about the Squall an hour before you do.", Rarity::Rare),
    ("outfit.4", "A loading machine that left the yard.", Rarity::Legendary),
    ("outfit.5", "Sounds the channel, then swims it.", Rarity::Epic),
    ("outfit.6", "Gathers what the reef gives away at low water.", Rarity::Epic),
];

pub fn view(config: &Config) -> LockerView {
    let parts: Vec<LockerPart> = LockerPart::ALL.into_iter().filter(|part| shelf(*part).len() > 1).collect();
    let open = config.prefs.extra(OPEN).and_then(|name| parts.iter().find(|part| part.title() == name));
    let part = open.copied().unwrap_or_default();
    LockerView {
        part,
        shelf: shelf(part),
        chosen: chosen(config, part),
        parts,
        backdrops_ready: 1,
        ..Default::default()
    }
}

pub fn act(config: &mut Config, act: LockerAct) {
    match act {
        LockerAct::Part(part) => config.prefs.set_extra(OPEN, part.title()),
        LockerAct::Choose(part, index) => {
            let his = shelf(part).get(index as usize).is_some_and(|item| item.earn.is_none());
            if his {
                choose(config, part, index);
            }
        }
        // neither a second backdrop nor gestures exist yet
        LockerAct::Backdrop(_) | LockerAct::Wheel { .. } => {}
    }
}

/// Everything for one part.
fn shelf(part: LockerPart) -> Vec<LockerItem> {
    match part {
        LockerPart::Outfit => outfits(pal_character::OUTFITS_READY),
        _ => Vec::new(),
    }
}

fn outfits(ready: usize) -> Vec<LockerItem> {
    let named = pal_character::OUTFIT_NAMES.iter().zip(OUTFITS);
    named
        .take(ready)
        .map(|(name, (id, line, rarity))| LockerItem { id, name, line, rarity, earn: None, colours: None })
        .collect()
}

fn chosen(config: &Config, part: LockerPart) -> Option<u8> {
    (part == LockerPart::Outfit).then_some(config.outfit)
}

fn choose(config: &mut Config, part: LockerPart, index: u8) {
    if part == LockerPart::Outfit {
        config.outfit = index;
    }
}

/// The trail behind a falling or gliding player, in the order of pal_fx. None: he has chosen none.
pub fn trail(config: &Config) -> Option<usize> {
    config.prefs.extra(TRAIL)?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_outfit_that_can_be_worn_has_its_words() {
        assert_eq!(shelf(LockerPart::Outfit).len(), pal_character::OUTFITS_READY);
        for (index, item) in outfits(OUTFITS.len()).iter().enumerate() {
            assert_eq!(item.id, format!("outfit.{index}"));
            assert!(!item.name.is_empty() && item.line.ends_with('.'));
        }
    }

    #[test]
    fn a_choice_is_worn_and_kept() {
        let mut config = Config::default();
        act(&mut config, LockerAct::Choose(LockerPart::Outfit, 2));
        let read = Config::parse(config.text().as_bytes());
        assert_eq!(view(&read).chosen, Some(2));
    }

    #[test]
    fn nothing_that_is_missing_can_be_opened_or_worn() {
        let mut config = Config::default();
        act(&mut config, LockerAct::Choose(LockerPart::Outfit, 200));
        act(&mut config, LockerAct::Choose(LockerPart::Trail, 0));
        act(&mut config, LockerAct::Part(LockerPart::Trail));
        let view = view(&config);
        assert_eq!((view.part, view.chosen), (LockerPart::Outfit, Some(0)));
        assert_eq!(view.parts, [LockerPart::Outfit]);
    }
}
