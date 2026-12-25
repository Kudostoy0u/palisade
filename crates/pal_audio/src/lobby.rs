//! The lobby by ear: who comes and goes on the discs, pages, readiness, purchases, and how many voices its music has.
use super::*;
use pal_core::lobby::{LobbyAct, LobbyView, LockerAct, QuestAct};
use pal_core::stores::StoreAct;
use pal_core::social::SocialAct;

/// What was on the screen a frame ago.
#[derive(Default)]
pub(crate) struct Hall {
    pub(crate) on: bool,
    /// The match is being built behind a loading picture.
    pub(crate) loading: bool,
    /// Friends on the other discs: `None` nobody, else whether they are ready.
    mates: [Option<bool>; 3],
    page: usize,
    chits: Option<u32>,
}

impl Hall {
    /// The base always plays; every friend adds a voice. While a match loads everything steps far back, without stopping.
    pub(crate) fn score(&self, gains: &mut [f32; Track::N]) {
        gains[Track::Menu as usize] = if self.loading { 0.24 } else { 1.0 };
        let friends = self.mates.iter().flatten().count();
        for voice in [Track::Mate2, Track::Mate3, Track::Mate4].into_iter().take(friends) {
            gains[voice as usize] = if self.loading { 0.15 } else { 1.0 };
        }
    }

    /// Seconds to fall, seconds to rise, bars to wait for. A voice joins on a bar line, like a player who was asked in.
    pub(crate) fn turnover(&self) -> (f32, f32, f32) {
        if self.loading { (1.4, 1.4, 0.0) } else { (1.8, 1.2, 1.0) }
    }
}

/// Where each of the other discs stands in the picture: one to the left, two to the right.
const DISC_PAN: [f32; 3] = [-0.5, 0.35, 0.6];
/// What is heard from far behind the player, in the order of [`pal_core::lobby::BACKDROPS`]: field, city, lantern town, rig, heights.
const BEHIND: [Place; 5] = [Place::AirBase, Place::Town, Place::LakeTown, Place::Rig, Place::Heights];
const JOIN: [Sfx; 3] = [Sfx::DiscJoinA, Sfx::DiscJoinB, Sfx::DiscJoinC];

impl Audio {
    /// Call once a frame while no match is running, with what the lobby shows. Whoever is there at the first call is simply there.
    pub fn lobby(&mut self, view: &LobbyView) {
        if !view.on {
            self.backdrop(None);
            self.hall = Hall { loading: self.hall.loading, ..Hall::default() };
            return;
        }
        self.backdrop(BEHIND.get(view.locker.backdrop as usize).copied());
        let known = std::mem::replace(&mut self.hall.on, true);
        for k in 0..3 {
            let now = view.discs[k + 1].who.as_ref().map(|guest| guest.ready);
            let old = std::mem::replace(&mut self.hall.mates[k], now);
            let sound = match (old, now) {
                (None, Some(_)) => JOIN[k],
                (Some(_), None) => Sfx::DiscLeave,
                (Some(false), Some(true)) => Sfx::ReadyOn,
                (Some(true), Some(false)) => Sfx::ReadyOff,
                _ => continue,
            };
            if known { self.hall_sound(sound, 1.0, DISC_PAN[k]) }
        }
        let page = pal_core::lobby::LobbyPage::ALL.iter().position(|page| *page == view.page).unwrap_or(0);
        let old = std::mem::replace(&mut self.hall.page, page);
        if known && old != page { self.hall_sound(Sfx::LobbyPage, 1.0, if page > old { 0.3 } else { -0.3 }) }
        let old = std::mem::replace(&mut self.hall.chits, view.chits);
        if known && matches!((old, view.chits), (Some(old), Some(new)) if new < old) { self.hall_sound(Sfx::Bought, 1.0, 0.0) }
    }

    /// A sound of the lobby. It takes the place of the plain click that the same press asked for.
    pub(crate) fn hall_sound(&mut self, id: Sfx, gain: f32, pan: f32) {
        self.send(Cmd::Stop { tag: UI_TAG, secs: 0.004 });
        self.face.1 = true;
        self.play(id, Play { gain, pan, ..Play::default() });
        self.face.1 = false;
    }

    /// Presses whose answer cannot be seen in [`LobbyView`], or that should answer at once.
    pub(crate) fn lobby_action(&mut self, action: &UiAction) {
        let id = match action {
            UiAction::Lobby(LobbyAct::Invite(_)) | UiAction::Social(SocialAct::Invite(_) | SocialAct::Join(_)) => Sfx::DiscInvite,
            UiAction::Lobby(LobbyAct::Locker(LockerAct::Choose(..)) | LobbyAct::Trade(StoreAct::Wear(_))) => Sfx::Wear,
            // what is bought is heard when the chits go down
            UiAction::Lobby(LobbyAct::Trade(StoreAct::Look(_))) => Sfx::UiSlot,
            UiAction::Lobby(LobbyAct::Trade(StoreAct::Return(_))) => Sfx::DiscLeave,
            UiAction::Lobby(LobbyAct::Locker(LockerAct::Wheel { .. })) | UiAction::Social(SocialAct::Copy) => Sfx::UiSlot,
            UiAction::Lobby(LobbyAct::Locker(LockerAct::Backdrop(_))) => Sfx::LobbyPage,
            UiAction::Lobby(LobbyAct::Quests(QuestAct::Claim(..))) => Sfx::QuestClaim,
            UiAction::Social(SocialAct::Ready(true)) => Sfx::ReadyOn,
            UiAction::Social(SocialAct::Ready(false)) => Sfx::ReadyOff,
            UiAction::Social(SocialAct::Leave) => Sfx::DiscLeave,
            UiAction::Lobby(LobbyAct::Locker(LockerAct::Part(_))) | UiAction::Home(_) => Sfx::UiToggle,
            _ => return,
        };
        self.hall_sound(id, 1.0, 0.0);
    }
}
