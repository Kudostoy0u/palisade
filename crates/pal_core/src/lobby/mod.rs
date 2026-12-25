//! What the lobby shows and what a press in it asks for (docs/HOME.md). Mode and places stay in [`crate::team`],
//! friends and party in [`crate::social`]; here are the pages, the four discs and the head of the screen.
//!
//! Every view is empty by default, and an empty view shows nothing: no page invents a number.
mod locker;
mod profile;
mod quests;
mod shop;

pub use crate::stores::{StoreAct, StoreView};
pub use locker::*;
pub use profile::*;
pub use quests::*;
pub use shop::*;

use crate::{Vec3, PLACES};

/// The pages of the bar along the top, in its order.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LobbyPage {
    #[default]
    Play,
    Locker,
    Shop,
    Quests,
    Profile,
}

impl LobbyPage {
    pub const ALL: [LobbyPage; 5] =
        [LobbyPage::Play, LobbyPage::Locker, LobbyPage::Shop, LobbyPage::Quests, LobbyPage::Profile];

    pub fn title(self) -> &'static str {
        match self {
            LobbyPage::Play => "Play",
            LobbyPage::Locker => "Locker",
            LobbyPage::Shop => "Item Shop",
            LobbyPage::Quests => "Quests",
            LobbyPage::Profile => "Profile",
        }
    }

    /// The page `step` further along the bar, without going round at its ends.
    pub fn step(self, step: i32) -> LobbyPage {
        let last = Self::ALL.len() as i32 - 1;
        let at = Self::ALL.iter().position(|page| *page == self).unwrap_or(0) as i32;
        Self::ALL[at.saturating_add(step).clamp(0, last) as usize]
    }
}

/// One of the four discs. The first is the player's own.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct DiscView {
    /// Middle of the standing surface, metres. None: the scene does not stand yet, nothing is drawn there.
    pub feet: Option<Vec3>,
    /// A little above the head of whoever stands there, or of whoever could.
    pub head: Option<Vec3>,
    pub who: Option<DiscGuest>,
    /// One small line on a free disc, such as "Bot joins". Empty: none.
    pub note: String,
}

/// Somebody on a disc.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct DiscGuest {
    pub name: String,
    /// 0: not known.
    pub level: u32,
    pub ready: bool,
    /// The connection is there.
    pub here: bool,
}

/// A quest of the day in one line.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct TodayQuest {
    pub text: String,
    pub done: u32,
    pub goal: u32,
    /// Chits.
    pub reward: u32,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct LobbyView {
    /// The new lobby is switched on. False: the old home screen.
    pub on: bool,
    pub page: LobbyPage,
    /// Pages that are finished; the bar draws only these. Empty: all of them.
    pub pages: Vec<LobbyPage>,
    /// None: not known, and not shown.
    pub chits: Option<u32>,
    /// 0: not known, and not shown.
    pub level: u32,
    /// How far to the next level, 0 to 1.
    pub level_done: f32,
    /// The same as numbers: marks into this level, and what the whole level takes. [0, 0]: not known.
    pub level_marks: [u32; 2],
    pub today: Vec<TodayQuest>,
    pub discs: [DiscView; PLACES],
    pub locker: LockerView,
    pub shop: ShopView,
    /// The Item Shop: what is on sale and what the player has.
    pub store: StoreView,
    pub quests: QuestsView,
    pub profile: ProfileView,
}

/// What the player asks for in the lobby.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LobbyAct {
    Page(LobbyPage),
    /// Turns the own figure, radians, positive to the left as seen from above.
    Turn(f32),
    /// Somebody shall come onto this disc, 1 to 3.
    Invite(u8),
    Locker(LockerAct),
    Shop(ShopAct),
    /// Something was done in the Item Shop.
    Trade(StoreAct),
    Quests(QuestAct),
    Profile(ProfileAct),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_ends_at_both_sides() {
        assert_eq!(LobbyPage::Play.step(-1), LobbyPage::Play);
        assert_eq!(LobbyPage::Play.step(1), LobbyPage::Locker);
        assert_eq!(LobbyPage::Profile.step(1), LobbyPage::Profile);
        assert_eq!(LobbyPage::Quests.step(i32::MIN), LobbyPage::Play);
    }

    #[test]
    fn nothing_is_shown_until_somebody_fills_it() {
        let view = LobbyView::default();
        assert!(!view.on && view.chits.is_none() && view.level == 0 && view.today.is_empty());
        assert!(view.discs.iter().all(|disc| disc.who.is_none() && disc.feet.is_none()));
    }
}
