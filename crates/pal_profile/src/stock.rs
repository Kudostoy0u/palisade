//! What the shop has, and the page it makes of it.
//!
//! **To sell something new, add one line to [`STOCK`].** Rules: it changes looks only, it can be seen in the
//! game today, and it is not one of the sixteen rank and region sets. An id is saved with the profile and
//! never changes; a price may, because everybody keeps the price that was paid.
//!
//! Colours follow the art bible: no green that hides a player in grass, no violet, nothing darker than ink,
//! shield cyan and danger coral stay meanings.
use crate::front::{change_in, day_number, front, Front};
use crate::log::Profile;
use crate::quest_pool::STORY;
use crate::unlocks::{unlock, unlock_rank, Unlock, UnlockKind, UNLOCKS};
use pal_core::{Emote, Rarity, StoreView, Ware, WareRow, WareState};

/// Chits for glider canvas and other paint, and for one that stands out more.
pub const PAINT_PRICE: u32 = 200;
pub const RARE_PAINT_PRICE: u32 = 300;
/// Canvas that comes with a level, and canvas at the end of a story.
pub(crate) const LEVEL_CANVAS: Rarity = Rarity::Rare;
pub(crate) const STORY_CANVAS: Rarity = Rarity::Epic;
const QUAY: &str = "Canvas from the quay";
const WARDROBE: &str = "To wear and to carry";
const GESTURES: &str = "Gestures";
const RANKS: &str = "Canvas from your levels";
const RANK_LINE: &str = "Survey Office issue. Never sold.";
const STORIES: &str = "Canvas from the Survey Log";
const STORY_LINE: &str = "In the colours of the region. Never sold.";

/// One thing for sale.
#[derive(Debug)]
pub struct StockRow {
    pub id: &'static str,
    pub ware: Ware,
    pub name: &'static str,
    pub line: &'static str,
    pub set: Option<&'static str>,
    pub rarity: Rarity,
    /// Chits.
    pub price: u32,
    /// The colours it brings, if it is a paint.
    pub finish: Option<Unlock>,
}

const fn rgb(colour: u32) -> [u8; 3] {
    [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8]
}

/// Glider canvas: large areas, then trim (sRGB).
const fn canvas(id: &'static str, name: &'static str, line: &'static str, main: u32, accent: u32) -> StockRow {
    let kind = UnlockKind::Glider;
    let finish = Some(Unlock { id, kind, name, main: rgb(main), accent: rgb(accent), outfit: None });
    let ware = Ware::Paint(id);
    StockRow { id, ware, name, line, set: Some(QUAY), rarity: Rarity::Uncommon, price: PAINT_PRICE, finish }
}

/// The same with a colour that stands out more.
const fn rare(row: StockRow) -> StockRow {
    StockRow { rarity: Rarity::Rare, price: RARE_PAINT_PRICE, ..row }
}

/// Something to wear or to hold. The number in `ware` is the one of `pal_core::Wear`, the id is the piece's key.
const fn piece(id: &'static str, ware: Ware, name: &'static str, line: &'static str, look: (Rarity, u32)) -> StockRow {
    let (rarity, price) = look;
    StockRow { id, ware, name, line, set: Some(WARDROBE), rarity, price, finish: None }
}

/// A gesture. The id is the one of its row in `pal_core::EMOTES`. Never one that everybody has, and only one that a
/// figure can perform alone on his disc, so that the shop can show it.
const fn gesture(id: &'static str, emote: Emote, name: &'static str, line: &'static str, look: (Rarity, u32)) -> StockRow {
    StockRow { set: Some(GESTURES), ..piece(id, Ware::Gesture(emote), name, line, look) }
}

/// Chits for a gesture: one that somebody can have after his first or second match, and a larger one.
const SMALL: (Rarity, u32) = (Rarity::Uncommon, 90);
const LARGER: (Rarity, u32) = (Rarity::Rare, 150);

/// In the order of the page. A piece comes in here only when a match draws it with its own surface.
pub static STOCK: [StockRow; 30] = [
    piece("outfit.4", Ware::Outfit(4), "Davit", "A loading machine that left the yard.", (Rarity::Legendary, 800)),
    piece("pickaxe.kedge", Ware::Pickaxe(1), "Kedge", "A small anchor. It holds in any ground.", (Rarity::Rare, 400)),
    piece("pickaxe.3", Ware::Pickaxe(3), "Striker", "The clapper of a harbour bell.", (Rarity::Rare, 400)),
    piece("pickaxe.5", Ware::Pickaxe(5), "Mattock", "One broad blade, no patience with walls.", (Rarity::Uncommon, 300)),
    piece("pickaxe.9", Ware::Pickaxe(9), "Icebeak", "A block in front, a cold beak behind.", (Rarity::Rare, 400)),
    piece("pickaxe.11", Ware::Pickaxe(11), "Conductor", "A lightning rod that did its duty once.", (Rarity::Epic, 500)),
    piece("pickaxe.17", Ware::Pickaxe(17), "Sieve", "Finds coins on the beach.", (Rarity::Uncommon, 300)),
    piece("glider.2", Ware::Glider(2), "Tatter", "What the storm left of a very big sail.", (Rarity::Uncommon, 400)),
    piece("glider.3", Ware::Glider(3), "Eaves", "Half a roof, chimney included.", (Rarity::Rare, 500)),
    piece("glider.5", Ware::Glider(5), "Vanewheel", "Two wind pumps, no well.", (Rarity::Rare, 500)),
    piece("glider.6", Ware::Glider(6), "Glasshouse", "Keeps tomatoes warm at four hundred metres.", (Rarity::Epic, 600)),
    piece("glider.7", Ware::Glider(7), "Deck Chair", "Folds the wrong way first.", (Rarity::Uncommon, 400)),
    piece("glider.9", Ware::Glider(9), "Pleat", "Two sails, folded with patience.", (Rarity::Uncommon, 400)),
    piece("back.1", Ware::Back(2), "Tube Pack", "The maps stay dry, whatever the Squall says.", (Rarity::Uncommon, 200)),
    piece("back.2", Ware::Back(3), "Frame Pack", "Comes back heavier than it left.", (Rarity::Uncommon, 200)),
    piece("back.5", Ware::Back(6), "Storm Lantern", "Lit once. Nobody dares to blow it out.", (Rarity::Rare, 300)),
    piece("back.6", Ware::Back(7), "Plate Camera", "Please hold still. For about a minute.", (Rarity::Rare, 300)),
    piece("back.7", Ware::Back(8), "Bundled Kite", "Twenty minutes to set up, one gust to lose.", (Rarity::Uncommon, 200)),
    gesture("level_best", Emote::LevelBest, "Level Best", "Somebody has to straighten the horizon.", LARGER),
    gesture("squall_watch", Emote::SquallWatch, "Squall Watch", "Here it comes. Nobody runs yet.", LARGER),
    gesture("stake_it", Emote::StakeIt, "Stake It", "Long, short, short, long. It holds.", SMALL),
    gesture("tides_in", Emote::TidesIn, "Tide's In", "Both boots full, and no hurry.", SMALL),
    canvas("paint.glider.buoy", "Channel Buoy", "Marks the safe way in.", 0xF3D65B, 0x8C3140),
    rare(canvas("paint.glider.night", "Night Sounding", "One lamp, forty fathoms.", 0x26345A, 0xFFB547)),
    canvas("paint.glider.rust", "Hull Rust", "Cut from a wreck, still flying.", 0x9C4A2C, 0xE6D3A8),
    canvas("paint.glider.denim", "Deckhand Denim", "Washed in salt since the first survey.", 0x5F7FA6, 0xF1E6CE),
    rare(canvas("paint.glider.dawn", "First Light", "The hour when the boats go out.", 0xF0B48C, 0x7A3F5E)),
    canvas("paint.glider.zinc", "Boathouse Roof", "Beaten flat, bent back.", 0x8D9BA3, 0xF3D65B),
    canvas("paint.glider.tar", "Tarred Rope", "Smells of the yard. Holds for ever.", 0x6B4A3A, 0xF2C48A),
    canvas("paint.glider.oyster", "Oyster Shell", "Grey outside, rose within.", 0xD6B4B6, 0x4A5568),
];

/// What a thing costs; None if it is not sold, and then everybody may have it or it is earned.
pub fn for_sale(id: &str) -> Option<u32> {
    row(id).map(|row| row.price)
}

/// A thing for sale; None for what is only earned.
pub fn row(id: &str) -> Option<&'static StockRow> {
    STOCK.iter().find(|row| row.id == id)
}

/// Colours by id, wherever they come from: a rank or the shop.
pub fn finish(id: &str) -> Option<&'static Unlock> {
    unlock(id).or_else(|| crate::quest_pool::story_canvas(id)).or_else(|| row(id)?.finish.as_ref())
}

/// What the ranks give and the game draws today: the glider's canvas.
fn rank_canvases() -> impl Iterator<Item = &'static Unlock> {
    UNLOCKS.iter().filter(|unlock| unlock.kind == UnlockKind::Glider)
}

impl Profile {
    /// The shop page. Call it when something changed and when `change_in` has passed, not every frame.
    /// `now` in unix seconds decides only what stands in front.
    pub fn fill_store(&self, now: u64, out: &mut StoreView) {
        let chits = self.chits();
        let choices: Vec<_> = STOCK.iter().map(|row| (row.id, row.ware)).collect();
        let front = front(&choices, day_number(now));
        let for_sale = STOCK.iter().map(|row| WareRow {
            id: row.id,
            ware: row.ware,
            name: row.name.into(),
            line: row.line.into(),
            set: row.set,
            rarity: row.rarity,
            price: row.price,
            state: self.state(row.id).unwrap_or(match row.price.saturating_sub(chits) {
                0 => WareState::Buy,
                missing => WareState::Short(missing),
            }),
            colours: row.finish.as_ref().map(|finish| [finish.main, finish.accent]),
        });
        let earned = rank_canvases().map(|unlock| WareRow {
            id: unlock.id,
            ware: Ware::Paint(unlock.id),
            name: unlock.name.into(),
            line: RANK_LINE.into(),
            set: Some(RANKS),
            rarity: LEVEL_CANVAS,
            price: 0,
            state: self
                .state(unlock.id)
                .unwrap_or_else(|| WareState::Earned(format!("Comes with level {}", unlock_rank(unlock)))),
            colours: Some([unlock.main, unlock.accent]),
        });
        let stories = STORY.iter().map(|story| WareRow {
            id: story.canvas.id,
            ware: Ware::Paint(story.canvas.id),
            name: story.canvas.name.into(),
            line: STORY_LINE.into(),
            set: Some(STORIES),
            rarity: STORY_CANVAS,
            price: 0,
            state: self
                .state(story.canvas.id)
                .unwrap_or_else(|| WareState::Earned(format!("Ends the story of {}", story.name))),
            colours: Some([story.canvas.main, story.canvas.accent]),
        });
        *out = StoreView {
            chits,
            rows: for_sale.chain(earned).chain(stories).collect(),
            fresh: self.fresh(&front),
            featured: front.featured,
            daily: front.daily,
            change_in: Some(change_in(now)),
            per_match: self.chits_a_match(),
            // the wheel lies in the settings, which the app knows
            gives_way: None,
            can_return: STOCK.iter().map(|row| row.id).filter(|id| self.can_return(id)).collect(),
        };
    }

    /// What came to the front today or this week and has not been looked at.
    fn fresh(&self, front: &Front) -> Vec<&'static str> {
        let in_front = front.featured.iter().chain(&front.daily);
        in_front.copied().filter(|id| !self.has_seen(id) && !self.owns(id)).collect()
    }

    /// None: the player does not have it.
    fn state(&self, id: &str) -> Option<WareState> {
        let worn = finish(id).is_some_and(|finish| self.worn(finish));
        self.owns(id).then_some(if worn { WareState::Worn } else { WareState::Owned })
    }

    fn can_return(&self, id: &str) -> bool {
        self.live.is_none() && self.purse.bought.iter().any(|thing| &*thing.id == id && thing.returnable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CIE L*a*b*, so that distances mean what the eye sees.
    fn lab(colour: [u8; 3]) -> [f32; 3] {
        let [r, g, b] = colour.map(|c| {
            let c = f32::from(c) / 255.0;
            if c <= 0.040_45 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        });
        let f = |t: f32| if t > 0.008_856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
        let x = f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505);
        let y = f(0.2126 * r + 0.7152 * g + 0.0722 * b);
        let z = f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089);
        [116.0 * y - 16.0, 500.0 * (x - y), 200.0 * (y - z)]
    }

    fn distance(a: [u8; 3], b: [u8; 3]) -> f32 {
        let (a, b) = (lab(a), lab(b));
        (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt()
    }

    #[test]
    fn ids_are_unique_and_every_thing_is_complete() {
        for (index, row) in STOCK.iter().enumerate() {
            assert!(!row.name.is_empty() && !row.line.is_empty() && row.price > 0, "{}", row.id);
            assert!(row.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || ".-_".contains(c)), "{}", row.id);
            assert!(unlock(row.id).is_none(), "{} is a rank's id", row.id);
            assert!(STOCK[index + 1..].iter().all(|other| other.id != row.id && other.name != row.name));
            assert!(row.finish.as_ref().is_none_or(|finish| finish.id == row.id && finish.name == row.name));
        }
    }

    /// What ends a story looks like nothing else: another canvas, or at least clearly another trim.
    #[test]
    fn story_canvases_are_told_apart() {
        let stories: Vec<&Unlock> = STORY.iter().map(|story| &story.canvas).collect();
        let others: Vec<&Unlock> = rank_canvases().chain(STOCK.iter().filter_map(|row| row.finish.as_ref())).collect();
        for (index, one) in stories.iter().enumerate() {
            assert!(distance(one.main, one.accent) > 25.0, "{}: trim does not show", one.name);
            for other in stories[index + 1..].iter().chain(&others) {
                let (canvas, trim) = (distance(one.main, other.main), distance(one.accent, other.accent));
                assert!(canvas > 16.0 || canvas > 11.0 && trim > 30.0, "{} and {}: {canvas:.1}", one.name, other.name);
            }
        }
    }

    /// The nearest pair anywhere in the list, and to the canvas everybody starts with.
    #[test]
    fn canvases_are_told_apart() {
        const STANDARD: ([u8; 3], &str) = ([0xF2, 0xE6, 0xCC], "standard issue");
        let sold: Vec<_> = STOCK.iter().filter_map(|row| row.finish.as_ref()).map(|f| (f.main, f.name)).collect();
        let others: Vec<_> = rank_canvases().map(|u| (u.main, u.name)).chain([STANDARD]).collect();
        for (index, (colour, name)) in sold.iter().enumerate() {
            for (other, other_name) in sold[index + 1..].iter().chain(&others) {
                let gap = distance(*colour, *other);
                assert!(gap > 16.0, "{name} and {other_name}: {gap:.1}");
            }
        }
        for finish in STOCK.iter().filter_map(|row| row.finish.as_ref()) {
            assert!(distance(finish.main, finish.accent) > 35.0, "{}: trim does not show", finish.name);
        }
    }

    #[test]
    fn colours_keep_the_rules_of_the_art_bible() {
        let ink = lab([0x26, 0x34, 0x5A])[0];
        for finish in STOCK.iter().filter_map(|row| row.finish.as_ref()) {
            let [light, a, b] = lab(finish.main);
            assert!(light >= ink - 0.5, "{} is darker than ink", finish.name);
            let hue = b.atan2(a).to_degrees().rem_euclid(360.0);
            let coloured = a.hypot(b) > 14.0;
            assert!(!coloured || !(105.0..=200.0).contains(&hue), "{} is green, hue {hue:.0}", finish.name);
            assert!(!coloured || !(295.0..=335.0).contains(&hue), "{} is violet, hue {hue:.0}", finish.name);
            for (meaning, name) in [([0x58, 0xD6, 0xE8], "shield"), ([0xFF, 0x6B, 0x4A], "danger")] {
                assert!(distance(finish.main, meaning) > 25.0, "{} looks like {name}", finish.name);
            }
        }
    }
}
