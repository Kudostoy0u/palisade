//! Rewards of finished quests: each is paid once.
//!
//! A claim is one saved line with the chits and the thing it brought, and the balance counts it from there,
//! exactly like a purchase (see `chits.rs`). Daily and weekly claims would pile up for ever, so beyond
//! [`DATED_MAX`] the oldest are folded into one sum, and their days are closed: they cannot pay again.
//!
//! The fold goes by number and not by today's date. A clock that once stood on a wrong year must not close
//! the days that are really going on.
use crate::chits::{Bought, THINGS_MAX};
use crate::file::clean;
use crate::front::first_day_of_week;
use crate::log::Profile;
use std::sync::Arc;

/// Three daily and seven weekly quests make at most 28 a week, so more than two weeks stay in full.
pub(crate) const DATED_MAX: usize = 64;

#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Claim {
    pub quest: Arc<str>,
    pub chits: u32,
    pub ware: Option<Arc<str>>,
}

#[derive(Clone, Default, Debug)]
pub(crate) struct Claims {
    pub list: Vec<Claim>,
    /// Chits of the claims that were folded.
    pub folded: u64,
    /// Dated quests up to this day are over.
    pub closed: Option<u64>,
}

impl Claims {
    pub(crate) fn chits(&self) -> u64 {
        self.list.iter().fold(self.folded, |sum, claim| sum.saturating_add(u64::from(claim.chits)))
    }

    pub(crate) fn has_ware(&self, id: &str) -> bool {
        self.list.iter().any(|claim| claim.ware.as_deref() == Some(id))
    }

    pub(crate) fn has_quest(&self, quest: &str) -> bool {
        self.list.iter().any(|claim| &*claim.quest == quest)
    }

    /// Where the oldest dated claim is, if there are too many of them.
    fn surplus(&self) -> Option<(usize, u64)> {
        let dated = || self.list.iter().enumerate().filter_map(|(at, claim)| Some((at, quest_day(&claim.quest)?)));
        dated().nth(DATED_MAX).and_then(|_| dated().min_by_key(|(_, day)| *day))
    }
}

/// The day of `day.<n>.x`, the Monday of `week.<n>.x`; None for quests without a date.
fn quest_day(quest: &str) -> Option<u64> {
    let mut parts = quest.split('.');
    let (kind, number) = (parts.next()?, parts.next()?.parse().ok()?);
    match kind {
        "day" => Some(number),
        "week" => Some(first_day_of_week(number)),
        _ => None,
    }
}

/// Fits into a saved line as it is.
fn is_plain(id: &str) -> bool {
    !id.is_empty() && id != "-" && clean(id) == id
}

impl Profile {
    /// Pays a finished quest: chits, and a thing to wear if it has one. False if this quest was paid before,
    /// or if an id has characters that cannot be saved. Save the profile right after it.
    ///
    /// Ids: `day.<n>.x` and `week.<n>.x` with the numbers of [`crate::day_number`] and
    /// [`crate::week_number`]; anything else is a quest without a date and is remembered for good.
    pub fn claim(&mut self, quest_id: &str, chits: u32, ware: Option<&str>) -> bool {
        let plain = is_plain(quest_id) && ware.is_none_or(is_plain);
        if !plain || self.claimed(quest_id) || self.claims.list.len() >= THINGS_MAX {
            return false;
        }
        self.claims.list.push(Claim { quest: quest_id.into(), chits, ware: ware.map(Arc::from) });
        while let Some((at, day)) = self.claims.surplus() {
            self.fold(at, day);
        }
        self.touch();
        true
    }

    /// Was this quest paid, or is its time over?
    pub fn claimed(&self, quest_id: &str) -> bool {
        self.claims.has_quest(quest_id) || quest_day(quest_id).is_some_and(|day| Some(day) <= self.claims.closed)
    }

    /// The chits go into the sum, the thing into the list of things owned.
    fn fold(&mut self, at: usize, day: u64) {
        let claim = self.claims.list.remove(at);
        self.claims.folded = self.claims.folded.saturating_add(u64::from(claim.chits));
        self.claims.closed = self.claims.closed.max(Some(day));
        if let Some(id) = claim.ware.filter(|id| !self.has_bought(id)) {
            self.purse.bought.push(Bought { id, price: 0, returnable: false });
        }
    }
}
