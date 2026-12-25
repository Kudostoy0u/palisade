//! Pieces that are earned and never sold: gliders, pickaxes and back pieces on the level road and at the end
//! of two stories. The Locker reads the same list, so both always say the same.
//!
//! **To give a piece out, set its `ready`** as soon as a player can choose it in the Locker and see it in a
//! match. Until then nobody is told about it. Whoever is already past its level or story gets it the next time
//! the lobby opens. Keys are saved with the profile and never change.
//!
//! Rules of the Locker: what a player wears stays on, and what comes with an outfit is never locked on it.
use crate::log::Profile;
use crate::quest_pool::{CHAPTERS, STORY};
use crate::quests::{chapter_id, story_index};

/// What has to be done for a piece.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Earn {
    Level(u32),
    /// The whole story of this region, last reward taken.
    Story(&'static str),
}

#[derive(Debug)]
pub struct Piece {
    pub key: &'static str,
    /// Under which id `pal_core::ware_atlas` has its picture: those go by number.
    pub picture: &'static str,
    /// As the Locker calls it.
    pub name: &'static str,
    /// "Glider", "Pickaxe", "Back piece".
    pub kind: &'static str,
    pub earn: Earn,
    /// Can be chosen and seen in the game today.
    pub ready: bool,
}

/// Seen on a player in a match, and given out.
const fn given(key: &'static str, picture: &'static str, name: &'static str, kind: &'static str, earn: Earn) -> Piece {
    Piece { key, picture, name, kind, earn, ready: true }
}

pub static PIECES: [Piece; 8] = [
    given("back.water_gauge", "back.3", "Water Gauge", "Back piece", Earn::Level(5)),
    given("pickaxe.gaff", "pickaxe.13", "Gaff", "Pickaxe", Earn::Level(10)),
    given("glider.1", "glider.1", "Keelwing", "Glider", Earn::Level(15)),
    given("back.bird_box", "back.4", "Bird Box", "Back piece", Earn::Level(20)),
    given("pickaxe.stakemaul", "pickaxe.15", "Stakemaul", "Pickaxe", Earn::Level(25)),
    given("glider.8", "glider.8", "Snowkite", "Glider", Earn::Level(30)),
    given("glider.4", "glider.4", "Bellcanopy", "Glider", Earn::Story("city")),
    given("pickaxe.adze", "pickaxe.7", "Adze", "Pickaxe", Earn::Story("kerf")),
];

impl Piece {
    /// Where it is earned, in one line: "Comes with level 10."
    pub fn line(&self) -> String {
        match self.earn {
            Earn::Level(level) => format!("Comes with level {level}."),
            Earn::Story(region) => {
                let name = story_index(region).map_or("the island", |story| STORY[story].name);
                format!("Ends the story of {name} in the Survey Log.")
            }
        }
    }

    /// The id of the claim that brings it.
    fn claim_id(&self) -> String {
        match self.earn {
            Earn::Level(level) => format!("road.{level}"),
            Earn::Story(region) => format!("piece.{region}"),
        }
    }
}

/// The piece with this key if it has to be earned and is given out today. None: the Locker does not lock it.
pub fn earned_piece(key: &str) -> Option<&'static Piece> {
    PIECES.iter().find(|piece| piece.ready && piece.key == key)
}

/// The piece at the end of a region's story, if it is given out today.
pub(crate) fn story_piece(region: &'static str) -> Option<&'static Piece> {
    PIECES.iter().find(|piece| piece.ready && piece.earn == Earn::Story(region))
}

impl Profile {
    fn has_earned(&self, piece: &Piece) -> bool {
        match piece.earn {
            Earn::Level(level) => self.rank().rank >= level,
            Earn::Story(region) => story_index(region).is_some_and(|story| self.claimed(&chapter_id(story, CHAPTERS - 1))),
        }
    }

    /// Hands out what is earned and not yet given. True if there was something: save then.
    pub(crate) fn give_pieces(&mut self) -> bool {
        self.give(PIECES.iter().filter(|piece| piece.ready))
    }

    fn give(&mut self, pieces: impl Iterator<Item = &'static Piece>) -> bool {
        let mut given = false;
        for piece in pieces {
            if self.has_earned(piece) && !self.owns(piece.key) {
                given |= self.claim(&piece.claim_id(), 0, Some(piece.key));
            }
        }
        given
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::RANKS;
    use crate::stock::STOCK;

    fn at_level(level: u32) -> Profile {
        let mut profile = Profile::new(5);
        profile.rank_floor = level;
        profile
    }

    #[test]
    fn every_piece_has_a_place_of_its_own_and_is_not_sold() {
        for (index, piece) in PIECES.iter().enumerate() {
            assert!(PIECES[..index].iter().all(|other| other.key != piece.key && other.earn != piece.earn), "{}", piece.key);
            assert!(STOCK.iter().all(|row| row.id != piece.key), "{} is sold", piece.key);
            match piece.earn {
                Earn::Level(level) => assert!((2..=RANKS).contains(&level)),
                Earn::Story(region) => assert!(story_index(region).is_some(), "{region}"),
            }
            assert!(!piece.line().contains("the island"));
        }
    }

    #[test]
    fn a_piece_is_given_once_at_its_level_and_to_those_who_are_past_it() {
        let mut profile = at_level(9);
        assert!(profile.give(PIECES.iter()));
        assert!(profile.owns("back.water_gauge") && !profile.owns("pickaxe.gaff"));
        assert!(!profile.give(PIECES.iter()), "once");
        profile.rank_floor = RANKS;
        assert!(profile.give(PIECES.iter()));
        for piece in &PIECES {
            assert_eq!(profile.owns(piece.key), matches!(piece.earn, Earn::Level(_)), "{}", piece.key);
        }
        let story = story_index("city").unwrap();
        assert!(profile.claim(&chapter_id(story, CHAPTERS - 1), 0, None) && profile.give(PIECES.iter()));
        assert!(profile.owns("glider.4") && !profile.owns("pickaxe.adze"));
    }

    #[test]
    fn nobody_hears_of_a_piece_that_cannot_be_worn() {
        for piece in PIECES.iter().filter(|piece| !piece.ready) {
            assert!(earned_piece(piece.key).is_none());
        }
        let mut profile = at_level(RANKS);
        profile.give_pieces();
        // the highest level brings every piece of the road, but no story
        assert!(PIECES.iter().all(|piece| profile.owns(piece.key) == (piece.ready && matches!(piece.earn, Earn::Level(_)))));
    }
}
