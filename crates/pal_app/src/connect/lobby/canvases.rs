//! Canvases for the glider as issued, in the Locker's row of colours. Ranks, the Item Shop and stories give them; which one is on is
//! kept by the profile, not by the settings, and only the glider as issued is sewn from canvas.
use super::goods;
use crate::{config::Config, connect::wardrobe};
use pal_core::{LockerColour, LockerPart, LockerView};
use pal_profile::{stock::STOCK, Profile, Unlock, UnlockKind, STORY, UNLOCKS};

/// The canvas everybody starts with.
const AS_MADE: LockerColour = LockerColour { name: "As Made", paint: [[0xF2, 0xE6, 0xCC], [0xEE, 0x63, 0x45]] };

/// The canvases he has: from ranks, from the shop, from stories.
fn owned(profile: &Profile) -> Vec<&'static Unlock> {
    let sold = STOCK.iter().filter_map(|row| row.finish.as_ref());
    let told = STORY.iter().map(|story| &story.canvas);
    let all = UNLOCKS.iter().chain(sold).chain(told);
    all.filter(|canvas| canvas.kind == UnlockKind::Glider && profile.owns(canvas.id)).collect()
}

/// Does he fly the glider as issued? A canvas he has put on goes before the glider of his outfit, see `wings`.
fn flies_issued(profile: &Profile, config: &Config) -> bool {
    let brings_issued = || profile.loadout().glider.is_some() || goods::glider_of(config.outfit) == 0;
    wardrobe::wear(config).glider.map_or_else(brings_issued, |glider| glider == 0)
}

/// Lays the canvases out as colours while the gliders are open; nothing if he has none, or flies another glider.
pub fn show(profile: &Profile, config: &Config, view: &mut LockerView) {
    if view.part != LockerPart::Glider || !flies_issued(profile, config) {
        return;
    }
    let owned = owned(profile);
    if owned.is_empty() {
        return;
    }
    let on = profile.loadout().glider.and_then(|on| owned.iter().position(|canvas| canvas.id == on.id));
    view.colour = on.map_or(0, |place| place as u8 + 1);
    let colour = |canvas: &&Unlock| LockerColour { name: canvas.name, paint: [canvas.main, canvas.accent] };
    view.colours = std::iter::once(AS_MADE).chain(owned.iter().map(colour)).collect();
}

/// Puts the canvas at this place of the row on; 0 takes it off.
pub fn put_on(profile: &mut Profile, place: u8) {
    match (place as usize).checked_sub(1) {
        None => profile.unequip(UnlockKind::Glider, 0),
        Some(place) => {
            if let Some(canvas) = owned(profile).get(place) {
                profile.equip(canvas.id);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::locker;
    use super::*;
    use pal_core::LockerAct;

    fn page(profile: &Profile, config: &Config) -> LockerView {
        let mut view = locker::view(config);
        show(profile, config, &mut view);
        view
    }

    fn at_the_gliders() -> (Profile, Config) {
        let (mut profile, mut config) = (Profile::new(1), Config::default());
        profile.stage_chits(5_000);
        locker::act(&mut config, LockerAct::Part(LockerPart::Glider));
        wardrobe::choose_glider(&mut config, Some(0));
        (profile, config)
    }

    #[test]
    fn a_canvas_he_has_can_be_put_on_and_taken_off() {
        let (mut profile, config) = at_the_gliders();
        assert!(page(&profile, &config).colours.is_empty(), "nothing to choose yet");
        for id in ["paint.glider.night", "paint.glider.rust"] {
            profile.buy(id).unwrap();
        }
        let shown = page(&profile, &config);
        assert_eq!(shown.colours.iter().map(|colour| colour.name).collect::<Vec<_>>(), ["As Made", "Night Sounding", "Hull Rust"]);
        for place in [2, 1, 0] {
            put_on(&mut profile, place);
            assert_eq!(page(&profile, &config).colour, place);
        }
        assert!(profile.loadout().glider.is_none());
        put_on(&mut profile, 200);
        assert!(profile.loadout().glider.is_none());
    }

    #[test]
    fn only_the_glider_as_issued_is_sewn_from_canvas() {
        let (mut profile, mut config) = at_the_gliders();
        profile.buy("paint.glider.night").unwrap();
        wardrobe::choose_glider(&mut config, Some(1));
        assert!(page(&profile, &config).colours.is_empty());
        wardrobe::choose_glider(&mut config, Some(0));
        locker::act(&mut config, LockerAct::Part(LockerPart::Trail));
        assert!(page(&profile, &config).colours.is_empty());
    }
}
