//! The shop as the interface shows it. What things cost and who owns them is decided in `pal_profile`,
//! which fills a [`StoreView`]; the interface answers with a [`StoreAct`].
//!
//! Everything here changes looks only. Things are paid for in chits, and chits come from playing: there is
//! no other way to get them, and there never will be.

use crate::game::Rarity;

/// What a row stands for. Appending a variant is fine; `Gesture(Emote)` joins when the gestures land.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ware {
    /// Index into `pal_character::OUTFIT_NAMES`.
    Outfit(u8),
    /// Second colours of an outfit, by the id of the finish.
    OutfitColours(&'static str),
    Pickaxe(u8),
    Glider(u8),
    Back(u8),
    /// Colours for something the player already carries, by the id of the finish.
    Paint(&'static str),
}

/// How a row stands with this player.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum WareState {
    /// Can be bought now.
    #[default]
    Buy,
    /// This many chits are missing.
    Short(u32),
    Owned,
    /// Owned and in use.
    Worn,
    /// Never sold: the words say how it is earned, "Comes with rank 12".
    Earned(String),
}

impl WareState {
    /// The player has it, worn or not.
    pub fn have(&self) -> bool {
        matches!(self, WareState::Owned | WareState::Worn)
    }
}

/// One line of the stock list.
#[derive(Clone, PartialEq, Debug)]
pub struct WareRow {
    /// Saved with the profile; never changes once a thing was sold.
    pub id: &'static str,
    pub ware: Ware,
    pub name: String,
    /// One sentence about it.
    pub line: String,
    /// Things that belong together carry the same name.
    pub set: Option<&'static str>,
    /// Chits; 0 for what cannot be bought.
    pub price: u32,
    pub state: WareState,
    /// Colour of its field, as with things found in a match. Says nothing about the price.
    pub rarity: Rarity,
    /// sRGB, large areas and trim: the small picture in the row, and what the 3D stand paints with.
    pub colours: Option<[[u8; 3]; 2]>,
}

/// Everything the shop page shows. The default is an empty shop.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct StoreView {
    /// What the player has to spend.
    pub chits: u32,
    /// In the order of the list.
    pub rows: Vec<WareRow>,
    /// Ids the player has not looked at yet.
    pub fresh: Vec<&'static str>,
    /// Ids that can still be given back for the full price.
    pub can_return: Vec<&'static str>,
    /// Ids shown large this week. Standing in front changes neither the price nor whether it can be bought.
    pub featured: Vec<&'static str>,
    /// Ids shown in front today.
    pub daily: Vec<&'static str>,
    /// Seconds until others stand in front; None if that never changes.
    pub change_in: Option<u32>,
}

impl StoreView {
    pub fn row(&self, id: &str) -> Option<&WareRow> {
        self.rows.iter().find(|row| row.id == id)
    }
}

/// What the player did in the shop, by the id of the thing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StoreAct {
    /// It is on the stand now.
    Look(&'static str),
    Buy(&'static str),
    Return(&'static str),
    /// Puts it on, or takes it off if it is on.
    Wear(&'static str),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_is_found_by_its_id() {
        let row = WareRow {
            id: "paint.a",
            ware: Ware::Paint("paint.a"),
            name: "A".into(),
            line: String::new(),
            set: None,
            price: 200,
            state: WareState::Short(40),
            rarity: Rarity::Uncommon,
            colours: None,
        };
        let view = StoreView { rows: vec![row.clone()], ..Default::default() };
        assert_eq!(view.row("paint.a"), Some(&row));
        assert_eq!(view.row("paint.b"), None);
        assert!(!row.state.have() && WareState::Worn.have() && WareState::Owned.have());
    }
}
