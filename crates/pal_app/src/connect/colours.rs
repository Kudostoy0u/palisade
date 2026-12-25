//! Colourways between the settings file, the actors and the picture. The colours themselves are in `pal_core::colourway`.
//! Every outfit remembers its own choice, so that a change of clothes does not lose it.
use super::wardrobe::save_number;
use crate::config::Config;
use pal_core::{colourway, Wear};
use pal_sim::Actor;

/// Off: everybody wears the outfits in the colours they were made in, and the Locker offers no others. Needs `recolour` in the shader
/// for meshes: without it the number would pick a texture layer that is not there.
pub const ON: bool = true;
/// Off: only the player wears the colours he chose, the bots wear their outfits as they were made.
const BOTS: bool = true;
/// Outfit and number, as in [`Wear::colours`], of colours that Head of look has not released.
const NOT_YET: [(u8, u8); 0] = [];

fn setting(outfit: u8) -> String {
    format!("colours_{outfit}")
}

/// The numbers that can be chosen for an outfit, 0 for the colours it was made in; empty if there is no choice.
pub fn offered(outfit: u8) -> Vec<u8> {
    let ways = colourway::ways(outfit).len() as u8;
    if !ON || ways == 0 {
        return Vec::new();
    }
    (0..=ways).filter(|number| !NOT_YET.contains(&(outfit, *number))).collect()
}

/// The player's colours for the outfit he wears, for [`Wear::colours`].
pub fn chosen(config: &Config) -> Option<u8> {
    let number = config.prefs.extra(&setting(config.outfit))?.parse().ok()?;
    (number > 0 && number as usize <= colourway::ways(config.outfit).len() && !NOT_YET.contains(&(config.outfit, number))).then_some(number)
}

pub fn choose(config: &mut Config, colours: Option<u8>) {
    save_number(config, &setting(config.outfit), colours);
}

/// `Instance.fx.y` of a person.
pub fn code(outfit: u8, wear: &Wear) -> f32 {
    if !ON {
        return 0.0;
    }
    let outfit = outfit % pal_character::OUTFITS_READY as u8;
    colourway::code(outfit, wear.colours.and_then(|number| number.checked_sub(1)), wear.person)
}

/// Gives the bots colours and faces, the same in every run with this seed. The first actor is the
/// player, dressed already; the first `team` actors keep what they wore in the lobby.
pub fn dress_bots(actors: &mut [Actor], team: usize, seed: u64) {
    if !BOTS {
        return;
    }
    let outfits: Vec<u8> = actors.iter().map(|actor| actor.outfit % pal_character::OUTFITS_READY as u8).collect();
    let own = actors.first().and_then(|player| player.wear.colours).unwrap_or(0);
    let colours = colourway::crowd(&outfits, own, seed);
    for ((actor, outfit), colours) in actors.iter_mut().zip(outfits).zip(colours).skip(team.max(1)) {
        actor.wear.colours = Some(colours);
        actor.wear.person = colourway::person(seed ^ ((actor.id as u64) << 20), outfit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connect::wardrobe;

    #[test]
    fn every_outfit_remembers_its_colours() {
        let mut config = Config::default();
        config.outfit = 1;
        choose(&mut config, Some(2));
        config.outfit = 3;
        choose(&mut config, Some(5));
        let mut read = Config::parse(config.text().as_bytes());
        assert_eq!(wardrobe::wear(&read).colours, Some(5));
        read.outfit = 1;
        assert_eq!(wardrobe::wear(&read).colours, Some(2));
        read.outfit = 2;
        assert_eq!(wardrobe::wear(&read).colours, None);
    }

    #[test]
    fn as_made_is_drawn_as_before() {
        for outfit in 0..=u8::MAX {
            assert_eq!(code(outfit, &Wear::default()), 0.0);
            assert_eq!(code(outfit, &Wear { colours: Some(0), ..Default::default() }), 0.0);
            // a number from a newer game
            assert_eq!(code(outfit, &Wear { colours: Some(200), ..Default::default() }), 0.0);
        }
    }
}
