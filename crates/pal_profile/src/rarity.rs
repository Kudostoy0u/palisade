//! How rare a thing is, in one place for the whole game: shop, Locker and pictures ask [`rarity`].
//!
//! What is for sale has its rarity in its line of [`stock::STOCK`]; everything else stands in `NOT_FOR_SALE` below.
//! To put a thing up for sale, move its rarity from here into its stock line: a test finds things that are in both.
use crate::stock;
use crate::unlocks::unlock;
use pal_core::Rarity;

/// By the id under which the profile keeps a thing.
static NOT_FOR_SALE: [(&str, Rarity); 23] = [
    ("outfit.0", Rarity::Common),
    ("outfit.1", Rarity::Uncommon),
    ("outfit.2", Rarity::Rare),
    ("outfit.3", Rarity::Rare),
    ("outfit.5", Rarity::Epic),
    ("outfit.6", Rarity::Legendary),
    ("outfit.7", Rarity::Epic),
    ("outfit.8", Rarity::Epic),
    ("pickaxe.0", Rarity::Common),
    ("pickaxe.adze", Rarity::Epic),
    ("pickaxe.gaff", Rarity::Uncommon),
    ("pickaxe.stakemaul", Rarity::Rare),
    ("glider.0", Rarity::Common),
    ("glider.1", Rarity::Rare),
    ("glider.4", Rarity::Epic),
    ("glider.8", Rarity::Rare),
    ("back.0", Rarity::Common),
    ("back.water_gauge", Rarity::Epic),
    ("back.bird_box", Rarity::Epic),
    ("trail.0", Rarity::Uncommon),
    ("trail.1", Rarity::Rare),
    ("trail.2", Rarity::Epic),
    ("trail.3", Rarity::Rare),
];

/// The rarity of anything that can be worn, by the id under which the profile keeps it: "outfit.4",
/// "pickaxe.kedge", "glider.3", "back.water_gauge", a canvas. [`Rarity::Common`] for an id nobody has graded.
pub fn rarity(id: &str) -> Rarity {
    graded(id).unwrap_or(Rarity::Common)
}

fn graded(id: &str) -> Option<Rarity> {
    if let Some(row) = stock::row(id) {
        return Some(row.rarity);
    }
    if unlock(id).is_some() {
        return Some(stock::LEVEL_CANVAS);
    }
    if crate::quest_pool::story_canvas(id).is_some() {
        return Some(stock::STORY_CANVAS);
    }
    NOT_FOR_SALE.iter().find(|(known, _)| *known == id).map(|(_, rarity)| *rarity)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pieces::PIECES;

    #[test]
    fn everything_has_one_rarity_in_one_place() {
        for (index, (id, _)) in NOT_FOR_SALE.iter().enumerate() {
            assert!(stock::row(id).is_none(), "{id} is for sale: its rarity belongs into the stock alone");
            assert!(NOT_FOR_SALE[index + 1..].iter().all(|(other, _)| other != id), "{id} is there twice");
        }
        for id in stock::STOCK.iter().map(|row| row.id).chain(PIECES.iter().map(|piece| piece.key)) {
            assert!(graded(id).is_some(), "{id} has no rarity");
        }
        assert_eq!((rarity("outfit.4"), rarity("glider.harbour")), (Rarity::Legendary, Rarity::Rare));
        assert_eq!(rarity("outfit.not_yet_invented"), Rarity::Common);
    }
}
