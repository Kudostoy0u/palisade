//! Chits, the money of the shop, and what was bought with them.
//!
//! The balance is never stored. It is worked out from two facts that are saved anyway: the lifetime marks
//! and the list of things bought, each with the price that was paid. A purchase is therefore one line in
//! the file, there or not there: no crash can take the money and keep the thing back, or the other way
//! round, and a line lost to a damaged file gives its price back.
//!
//! Only playing earns chits: marks, and finished quests (`claims.rs`). Start reading at
//! [`Profile::chits`]; what is for sale is in [`crate::stock`].
use crate::log::Profile;
use crate::stock;
use std::sync::Arc;

/// Marks that make one chit.
pub const MARKS_PER_CHIT: u64 = 4;
/// From so many matches on, the player's own average counts.
const OWN_AVERAGE_FROM: usize = 5;
/// Chits a match brings a newcomer. Measured 24 Dec 2026, 04:51, with `cargo run --release -p pal_profile
/// --features matches --example career -- 12`: 12 matches of 50 bots, careers drawn from the weakest third of the
/// 600 seats. Median 99, mean 106, one in ten below 31. The median, because 300 chits then read "about 4 matches",
/// which nine careers in ten kept (their median was 3). Bots, not people: measure again when people have played.
const NEWCOMER_CHITS: f32 = 99.0;
/// Marks from before the shop existed are paid once, up to this many chits.
pub const OLD_MARKS_CHITS: u64 = 1000;
/// More things than this cannot be read from a file; far above what the shop will ever hold.
pub(crate) const THINGS_MAX: usize = 1024;

/// One thing that was bought. The id may be unknown to this version: it still counts as paid for.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Bought {
    pub id: Arc<str>,
    /// What was paid, whatever it costs today.
    pub price: u32,
    /// Can be given back: until the next match starts.
    pub returnable: bool,
}

/// The shop's part of a [`Profile`].
#[derive(Clone, Default, Debug)]
pub(crate) struct Purse {
    /// Lifetime marks at the moment the shop opened for this player.
    pub since: u64,
    pub bought: Vec<Bought>,
    /// Things of the stock the player has looked at.
    pub seen: Vec<Arc<str>>,
    /// Added to the balance for a picture, see [`Profile::stage_chits`]. Never saved.
    pub staged: Option<i64>,
}

/// Why nothing was bought.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BuyError {
    /// Not in the stock, or a thing that is earned and never sold.
    NotForSale,
    AlreadyOwned,
    /// This many chits are missing.
    Short(u32),
    /// Not while a match is running.
    InMatch,
}

/// Why nothing was given back.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ReturnError {
    NotOwned,
    /// A match has started since it was bought.
    TooLate,
    InMatch,
}

/// Everything ever earned, in chits, for `marks` lifetime marks when the shop opened at `since`.
fn earned(marks: u64, since: u64) -> u64 {
    let old = (since / MARKS_PER_CHIT).min(OLD_MARKS_CHITS);
    old + (marks / MARKS_PER_CHIT).saturating_sub(since / MARKS_PER_CHIT)
}

impl Profile {
    /// Chits that a match brings this player on average: his last matches, up to twenty, or for a newcomer what
    /// was measured. Rewards for quests come on top. None if his matches brought nothing.
    pub fn chits_a_match(&self) -> Option<f32> {
        let matches = self.results().len();
        if matches < OWN_AVERAGE_FROM {
            return Some(NEWCOMER_CHITS);
        }
        let marks: u64 = self.results().map(|result| u64::from(result.marks)).sum();
        (marks > 0).then(|| marks as f32 / matches as f32 / MARKS_PER_CHIT as f32)
    }

    /// What the player can spend.
    pub fn chits(&self) -> u32 {
        let left = self.balance().saturating_add(self.purse.staged.unwrap_or(0)).max(0);
        u32::try_from(left).unwrap_or(u32::MAX)
    }

    /// Earned with marks and quests, less what was spent. Below zero only after a damaged file.
    fn balance(&self) -> i64 {
        let spent = self.purse.bought.iter().fold(0u64, |sum, thing| sum + u64::from(thing.price));
        let paid = earned(self.marks, self.purse.since).saturating_add(self.claims.chits());
        i64::try_from(paid).unwrap_or(i64::MAX).saturating_sub_unsigned(spent)
    }

    /// For pictures and scripted runs only: the purse shows this many chits, and buying works. From here on
    /// this profile is never saved, so nothing of it can reach a player's file.
    pub fn stage_chits(&mut self, chits: u32) {
        self.purse.staged = Some(i64::from(chits).saturating_sub(self.balance()));
    }

    pub(crate) fn is_staged(&self) -> bool {
        self.purse.staged.is_some()
    }

    /// Bought in the shop, earned with a rank, or the reward of a quest.
    pub fn enable_beta_cosmetics(&mut self) { self.beta_cosmetics = true }

    pub fn owns(&self, id: &str) -> bool {
        self.has(id) || self.beta_cosmetics && (stock::row(id).is_some() || stock::finish(id).is_some() || crate::earned_piece(id).is_some())
    }

    /// Pays for a thing of the stock. Save the profile right after it.
    pub fn buy(&mut self, id: &str) -> Result<(), BuyError> {
        if self.live.is_some() {
            return Err(BuyError::InMatch);
        }
        let row = stock::row(id).ok_or(BuyError::NotForSale)?;
        if self.owns(id) {
            return Err(BuyError::AlreadyOwned);
        }
        let missing = row.price.saturating_sub(self.chits());
        if missing > 0 {
            return Err(BuyError::Short(missing));
        }
        self.purse.bought.push(Bought { id: row.id.into(), price: row.price, returnable: true });
        self.look(id);
        self.touch();
        Ok(())
    }

    /// Gives a thing back for the price that was paid. If it is worn, the standard issue comes back.
    pub fn take_back(&mut self, id: &str) -> Result<(), ReturnError> {
        if self.live.is_some() {
            return Err(ReturnError::InMatch);
        }
        let index = self.purse.bought.iter().position(|thing| &*thing.id == id).ok_or(ReturnError::NotOwned)?;
        if !self.purse.bought[index].returnable {
            return Err(ReturnError::TooLate);
        }
        self.purse.bought.remove(index);
        // a quest may have brought the same thing since
        if let Some(finish) = stock::finish(id).filter(|finish| self.worn(finish) && !self.owns(id)) {
            self.unequip(finish.kind, finish.outfit.unwrap_or(0));
        }
        self.touch();
        Ok(())
    }

    /// Puts a thing on, or takes it off if it is on. False if the player does not have it.
    pub fn wear_ware(&mut self, id: &str) -> bool {
        match stock::finish(id).filter(|finish| self.worn(finish)) {
            Some(finish) => {
                self.unequip(finish.kind, finish.outfit.unwrap_or(0));
                true
            }
            None => self.equip(id),
        }
    }

    /// The player has seen this thing on the stand: it is no longer new.
    pub fn look(&mut self, id: &str) {
        if stock::row(id).is_some() && !self.has_seen(id) {
            self.purse.seen.push(id.into());
            self.touch();
        }
    }

    pub(crate) fn has_seen(&self, id: &str) -> bool {
        self.purse.seen.iter().any(|seen| &**seen == id)
    }

    pub(crate) fn has_bought(&self, id: &str) -> bool {
        self.purse.bought.iter().any(|thing| &*thing.id == id)
    }

    /// A match starts: what was bought before it stays bought.
    pub(crate) fn end_returns(&mut self) {
        if self.purse.bought.iter().any(|thing| thing.returnable) {
            self.purse.bought.iter_mut().for_each(|thing| thing.returnable = false);
            self.touch();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_marks_make_a_chit_and_rounding_loses_none() {
        let mut marks = 0;
        let mut paid = 0;
        for step in [1, 2, 3, 5, 7, 99, 383] {
            let before = earned(marks, 0);
            marks += step;
            paid += earned(marks, 0) - before;
        }
        assert_eq!(paid, marks / 4);
    }

    #[test]
    fn old_marks_are_paid_up_to_the_limit() {
        assert_eq!((earned(1200, 1200), earned(1203, 1203), earned(1204, 1203)), (300, 300, 301));
        assert_eq!((earned(80_000, 80_000), earned(80_400, 80_000)), (1000, 1100));
        // marks that shrank in a damaged file do not underflow
        assert_eq!(earned(0, 80_000), 1000);
    }
}

#[test]
fn beta_access_does_not_award_or_purchase_items() {
    let mut p = Profile::new(1);
    p.enable_beta_cosmetics();
    assert!(p.owns("outfit.4") && !p.has("outfit.4"));
    assert!(!p.owns("unknown"));
    assert!(p.buy("outfit.4").is_err());
}
