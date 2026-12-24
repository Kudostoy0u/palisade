//! Fills the Profile page of the lobby (`pal_core::ProfileView`).
use crate::log::{Fate, MatchResult, Profile};
use crate::rules::{rank_start, teams_of, Metric, RANKS};
use crate::unlocks::unlock_at;
use pal_core::{ItemKind, PastMatch, ProfileView, RoadStep};

/// Stops shown ahead: the next levels that bring something the game draws.
const ROAD: usize = 6;
const LAST_MATCHES: usize = 10;

impl Profile {
    /// Everything on the page but the player's name, which stays. Call it when something changed, not every
    /// frame.
    pub fn fill_profile(&self, out: &mut ProfileView) {
        let (rank, bests) = (self.rank(), self.bests());
        *out = ProfileView {
            name: std::mem::take(&mut out.name),
            level: rank.rank,
            title: rank.title.into(),
            into: rank.into,
            need: rank.need,
            bars: rank.bars,
            road: (rank.rank + 1..=RANKS).filter_map(|level| self.step(level)).take(ROAD).collect(),
            matches: self.matches(),
            wins: self.wins(),
            eliminations: self.total(Metric::Elims),
            best_place: bests.place,
            best_eliminations: bests.elims,
            best_reach: bests.reach,
            secs_played: self.secs,
            favourite: self.favourite_gun(),
            places: [self.charted().len() as u32, self.places_known()],
            last: self.results().take(LAST_MATCHES).map(past_match).collect(),
        };
    }

    /// The gun with the most eliminations, and how many. Of two with the same number the first in the list.
    pub fn favourite_gun(&self) -> Option<(ItemKind, u32)> {
        let guns = ItemKind::ALL.iter().zip(self.guns).filter(|(item, count)| item.is_gun() && *count > 0);
        guns.rev().max_by_key(|(_, count)| *count).map(|(item, count)| (*item, count))
    }

    fn step(&self, level: u32) -> Option<RoadStep> {
        let unlock = unlock_at(level).filter(|unlock| unlock.kind.drawn())?;
        Some(RoadStep {
            level,
            kind: unlock.kind.label().into(),
            name: unlock.name.into(),
            colours: [unlock.main, unlock.accent],
            marks_to_go: rank_start(level).saturating_sub(self.marks()),
        })
    }
}

fn past_match(result: &MatchResult) -> PastMatch {
    PastMatch {
        when: result.when,
        place: result.place,
        of: teams_of(result.players, result.team),
        team: result.team,
        won: result.ending == Fate::Won,
        eliminations: result.elims,
        marks: result.marks,
        secs: result.secs,
        line: result.line(),
    }
}
