//! What lies on the shelves of the Locker, with names and sentences. This is the only place that has them: whoever shows a thing
//! elsewhere takes them from here. A picture belongs to an `id` (`pal_core::ware_atlas`); one that has none shows a symbol. How rare a
//! thing is stands in `pal_profile::rarity`.
use crate::connect::wardrobe;
use pal_core::{Emote, LockerItem, BACKDROPS};
use pal_gear::{backs as designs, gliders, picks};
use pal_profile::rarity;

/// One field: the number that is saved and that the game understands, None for whatever the outfit brings along; then what is shown.
/// The place on the shelf says nothing about the number.
pub type Field = (Option<u8>, LockerItem);
/// Id, name, sentence.
type Words = (&'static str, &'static str, &'static str);

fn item((id, name, line): Words) -> LockerItem {
    LockerItem { id, name, line, rarity: rarity(saved_as(id)), earn: None, colours: None }
}

/// Fields numbered from 0 in the order of the list.
fn numbered(words: impl IntoIterator<Item = Words>) -> Vec<Field> {
    words.into_iter().enumerate().map(|(number, words)| (Some(number as u8), item(words))).collect()
}

/// Under which name the profile keeps a thing. Pictures go by number, the profile by name.
pub fn saved_as(id: &str) -> &str {
    match id {
        "back.3" => "back.water_gauge",
        "back.4" => "back.bird_box",
        "pickaxe.1" | "pickaxe.1.crane" => "pickaxe.kedge",
        "pickaxe.7" => "pickaxe.adze",
        "pickaxe.13" => "pickaxe.gaff",
        "pickaxe.15" => "pickaxe.stakemaul",
        _ => id,
    }
}

/// By outfit number: id and sentence. The names come from pal_character.
const OUTFITS: [(&str, &str); pal_character::OUTFITS] = [
    ("outfit.0", "Surveyor. Measures the island before anybody builds on it."),
    ("outfit.1", "Reads the tide and is gone before it turns."),
    ("outfit.2", "Fires the bricks that other people hide behind."),
    ("outfit.3", "Knows about the Squall an hour before you do."),
    ("outfit.4", "A loading machine that left the yard."),
    ("outfit.5", "Walls one brick thick, and a fire that never goes out."),
    ("outfit.6", "Brings her own weather, even indoors."),
    ("outfit.7", "Sounds the channel, then swims it."),
    ("outfit.8", "Gathers what the reef gives away at low water."),
    ("outfit.9", "Keeps the beach safe until the last whistle."),
    ("outfit.10", "Surfs the wake of the last ferry home."),
    ("outfit.11", "Walked home along the seabed."),
    ("outfit.12", "Dives where the river slips beneath the sea."),
];
/// Weatherglass stands behind all others until his new head is baked (Director).
const LAST_OUTFIT: u8 = 3;

/// The first `ready` outfits.
pub fn outfits(ready: usize) -> Vec<Field> {
    let named = pal_character::OUTFIT_NAMES.iter().zip(OUTFITS).take(ready);
    let mut fields = numbered(named.map(|(name, (id, line))| (id, *name, line)));
    fields.sort_by_key(|(number, _)| *number == Some(LAST_OUTFIT));
    fields
}

/// The picture of what an outfit carries on its own back, by outfit number.
const OWN_BACKS: [&str; OUTFITS.len()] = [
    "back.outfit.0", "back.outfit.1", "back.outfit.2", "back.outfit.3", "back.outfit.4", "back.outfit.5", "back.outfit.6", "back.outfit.7",
    "back.outfit.8", "back.outfit.9", "back.outfit.10", "back.outfit.11", "back.outfit.12",
];

pub fn own_back(outfit: u8) -> &'static str {
    OWN_BACKS.get(outfit as usize).copied().unwrap_or_default()
}

/// What stands first on a shelf of things that an outfit brings along, with the picture of what it brings.
pub fn with_outfit(id: &'static str) -> Field {
    (None, item((id, "With the Outfit", "Whatever your outfit brings along.")))
}

/// By the key in `wardrobe::PICKAXES`, in the order of the shelf. The number in the id is the place in that list, so that the picture is
/// found. The second paint of a tool belongs to an outfit and is not offered before that outfit is.
const PICKAXES: [(&str, &str); 11] = [
    ("stock", "pickaxe.0"),
    ("kedge", "pickaxe.1"),
    ("kedge_crane", "pickaxe.1.crane"),
    ("mattock", "pickaxe.5"),
    ("gaff", "pickaxe.13"),
    ("sieve", "pickaxe.17"),
    ("striker", "pickaxe.3"),
    ("icebeak", "pickaxe.9"),
    ("stakemaul", "pickaxe.15"),
    ("adze", "pickaxe.7"),
    ("conductor", "pickaxe.11"),
];

/// Every pickaxe that can be chosen today, with its number in `wardrobe::PICKAXES`.
pub fn pickaxes() -> Vec<Field> {
    let known = |(key, id): (&str, &'static str)| {
        let number = wardrobe::numbered(key)?;
        let (name, line) = match key {
            "stock" => ("Salvage Pick", "Older than most of the island's roofs."),
            "kedge" => ("Kedge", "An anchor that holds on to whatever it hits."),
            "kedge_crane" => ("Orange Kedge", "The same anchor, painted so that nobody walks into it."),
            _ => picks::find(wardrobe::PICKAXES[number as usize].mesh).map(|pick| (pick.title, pick.line))?,
        };
        Some((Some(number), item((id, name, line))))
    };
    PICKAXES.into_iter().filter_map(known).collect()
}

/// An empty back, then in the order of `backs::BACKS`; the rest are `pal_gear::backs::ALL` with their own words.
const BACKS: [Words; 5] = [
    ("back.none", "Nothing", "Travels light."),
    ("back.0", "Field Pack", "A roll for the night and room for the rest."),
    ("back.1", "Tube Pack", "The maps stay dry, whatever the Squall says."),
    ("back.2", "Frame Pack", "Comes back heavier than it left."),
    ("back.3", "Water Gauge", "The water in the glass is your shield. Only you see how much is left."),
];

const DESIGNS: [&str; 4] = ["back.4", "back.5", "back.6", "back.7"];

pub fn backs() -> Vec<Field> {
    let designs = DESIGNS.into_iter().zip(designs::ALL).map(|(id, back)| (id, back.title, back.line));
    numbered(BACKS.into_iter().chain(designs))
}

/// The glider as issued, then `pal_gear::gliders::ALL`.
const GLIDERS: [&str; 10] = [
    "glider.0", "glider.1", "glider.2", "glider.3", "glider.4", "glider.5", "glider.6", "glider.7", "glider.8", "glider.9",
];

pub fn gliders() -> Vec<Field> {
    let issued = ("Glider as Issued", "One sail, two hands. Your canvases go on this one.");
    let named = gliders::ALL.iter().map(|glider| (glider.title(), glider.line()));
    let words = std::iter::once(issued).chain(named).zip(GLIDERS);
    numbered(words.map(|((name, line), id)| (id, name, line)))
}

/// Number of the glider that an outfit brings along.
pub fn glider_of(outfit: u8) -> u8 {
    let name = pal_character::OUTFIT_NAMES.get(outfit as usize).copied().unwrap_or_default();
    let own = gliders::of_set(name).and_then(|own| gliders::ALL.iter().position(|glider| glider.name == own));
    own.map_or(0, |place| place as u8 + 1)
}

/// No trail, then in the order of pal_fx.
const TRAILS: [Words; 5] = [
    ("trail.none", "Nothing", "Falls without a trace."),
    ("trail.0", "Coral Dashes", "Marked on the chart all the way down."),
    ("trail.1", "Crimson Seeds", "Something may grow where you land."),
    ("trail.2", "Brass Sparks", "Like a grinder on an old hull."),
    ("trail.3", "White Streaks", "The Squall leaves the same ones."),
];

pub fn trails() -> Vec<Field> {
    numbered(TRAILS)
}

/// Every finished gesture under its place in [`Emote::ALL`].
pub fn gestures() -> Vec<Field> {
    let ready = Emote::ALL.into_iter().filter(|gesture| gesture.ready());
    ready.map(|gesture| (Some(gesture as u8), item((gesture.def().id, gesture.def().name, gesture.def().line)))).collect()
}

/// By place in [`BACKDROPS`]: id and sentence.
const PLACES: [(&str, &str); BACKDROPS.len()] = [
    ("backdrop.0", "The meadow where the Courier waits."),
    ("backdrop.1", "Carillon at dusk, far enough away to be quiet."),
    (LANTERNMOUTH, "Lanterns over the roofs, after the sun is gone."),
    ("backdrop.3", "Steel on stilts, a long way from land."),
    ("backdrop.4", "Thin air, old snow, and markers all the way up."),
];
const LANTERNMOUTH: &str = "backdrop.2";

/// The places that are built. In front of an old Lanternmouth one would see the field.
pub fn backdrops() -> Vec<Field> {
    let named = BACKDROPS.iter().zip(PLACES).map(|(name, (id, line))| (id, *name, line));
    let mut fields = numbered(named);
    fields.retain(|(_, place)| place.id != LANTERNMOUTH || pal_world::places::NEW_ON.contains(&"lantern"));
    fields
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::connect::backs;

    #[test]
    fn everything_has_a_name_and_a_sentence() {
        assert!(OUTFITS.len() >= pal_character::OUTFITS_READY && pickaxes().len() >= 3);
        for (number, outfit) in outfits(OUTFITS.len()) {
            assert_eq!(Some(outfit.id.to_string()), number.map(|number| format!("outfit.{number}")));
        }
        let shelves = [outfits(OUTFITS.len()), pickaxes(), backs(), gliders(), trails(), gestures(), backdrops()];
        for (_, thing) in shelves.concat() {
            assert!(!thing.name.is_empty() && !thing.line.is_empty(), "{thing:?}");
        }
    }

    #[test]
    fn every_name_is_whole_and_readable_on_its_tile() {
        const SMALLEST: f32 = 14.0;
        let (font, _) = pal_ui::font::build();
        let first = with_outfit(own_back(0));
        let shelves = [vec![first], outfits(OUTFITS.len()), pickaxes(), backs(), gliders(), trails(), gestures(), backdrops()];
        for (_, thing) in shelves.concat() {
            for marked in [false, true] {
                let (size, lines) = pal_ui::locker_name(&font, thing.name, marked);
                assert!(size >= SMALLEST, "{}: {size} in {} lines", thing.name, lines.len());
                assert_eq!(lines.join(" "), thing.name);
            }
        }
    }

    #[test]
    fn weatherglass_is_last_and_keeps_his_number() {
        let numbers: Vec<_> = outfits(5).into_iter().map(|(number, _)| number).collect();
        assert_eq!(numbers, [0, 1, 2, 4, 3].map(Some));
    }

    #[test]
    fn the_shelves_count_like_the_game() {
        assert_eq!(super::backs().len(), 1 + backs::BACKS.len());
        assert_eq!(gliders().len(), 1 + gliders::ALL.len());
        for outfit in 0..pal_character::OUTFITS_READY as u8 {
            assert!((glider_of(outfit) as usize) < gliders().len());
        }
    }

    #[test]
    fn earned_pickaxes_are_found_under_the_name_in_the_profile() {
        let tools = pickaxes();
        for piece in pal_profile::PIECES.iter().filter(|piece| piece.kind == "Pickaxe") {
            let tool = tools.iter().find(|(_, tool)| saved_as(tool.id) == piece.key);
            assert_eq!(tool.map(|(_, tool)| tool.name), Some(piece.name));
        }
    }
}
