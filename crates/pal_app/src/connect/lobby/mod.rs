//! The lobby (docs/HOME.md) between the saved state, the scene in `hall` and the interface: which page is open, who
//! stands on the discs, and what a press changes. Each page has a file of its own here.
mod canvases;
mod goods;
pub(crate) mod locker;
pub mod profile;
pub mod quests;
mod shop;

use crate::{
    config::Config,
    hall::{Guest, Guests},
};
use pal_audio::UiSound;
use pal_core::{rehearsal::Rehearsal, *};
use pal_profile::Profile;

/// The switch for the new lobby: `false` shows the old home screen.
pub const HOME2: bool = true;
/// The pages in the bar. One that is not finished is left out here.
const READY: &[LobbyPage] = &[LobbyPage::Play, LobbyPage::Locker, LobbyPage::Shop, LobbyPage::Quests, LobbyPage::Profile];
/// Shows it all the same, for pictures and tests; the second one names a scene of [`Rehearsal`] with friends in it.
const TRY: &str = "PALISADE_LOBBY";
const TRY_FRIENDS: &str = "PALISADE_FRIENDS";

/// What of the lobby is not saved.
pub struct Front {
    pub on: bool,
    page: LobbyPage,
    /// Friends that are played by the computer, for pictures. As long as they are there, nobody else is heard.
    friends: Option<Rehearsal>,
    /// The real ones: what the line to the server said last, see [`Front::hear`].
    online: SocialView,
    /// Shows this backdrop instead of the chosen one, for pictures (script command `backdrop`).
    pub backdrop: Option<u8>,
}

impl Front {
    pub fn new() -> Front {
        let on = HOME2 || std::env::var_os(TRY).is_some();
        let scene = std::env::var(TRY_FRIENDS).ok().filter(|_| on);
        let friends = scene.map(|scene| Rehearsal::at("Ada", &scene));
        Front { on, page: LobbyPage::Play, friends, online: Default::default(), backdrop: None }
    }

    /// Puts friends that are played by the computer into the lobby, for pictures (script command `friends`).
    pub fn rehearse(&mut self, scene: &str) {
        self.friends = Some(Rehearsal::at("Ada", scene));
    }

    pub fn page(&self) -> LobbyPage {
        self.page
    }

    pub fn tick(&mut self, dt: f32) {
        if let Some(friends) = &mut self.friends {
            friends.tick(dt);
        }
    }

    /// Friends, party and code as the server has them now; once per picture, before [`Front::guests`].
    pub fn hear(&mut self, view: SocialView) {
        self.online = view;
    }

    fn people(&self) -> &SocialView {
        self.friends.as_ref().map_or(&self.online, Rehearsal::view)
    }

    pub fn social(&self) -> SocialView {
        self.people().clone()
    }

    /// Who stands on the three free discs: the people of the party except the player himself.
    pub fn guests(&self) -> Guests {
        let Some(party) = &self.people().party else { return Default::default() };
        // by place, not by name: two friends may have the same one
        let mut others = party.mates.iter().enumerate().filter(|(place, _)| *place != usize::from(party.you));
        std::array::from_fn(|_| others.next().map(|(_, mate)| guest(mate)))
    }

    /// The mode as the home screen shows it. The party decides: everybody in it has a place in the team.
    pub fn home(&self, config: &Config) -> HomeView {
        let people = 1 + self.guests().iter().flatten().count();
        let mut wide = config.clone();
        if config.mode.team.people() < people {
            wide.mode.team = TeamSize::ALL[people - 1];
        }
        super::home::view(&wide)
    }

    pub fn view(&self, config: &Config, home: &HomeView) -> LobbyView {
        let mut view = LobbyView { on: self.on, page: self.page, pages: READY.to_vec(), ..Default::default() };
        for (disc, place) in view.discs.iter_mut().zip(&home.places).skip(1) {
            disc.note = note(place.kind).into();
        }
        view.locker = locker::view(config);
        view.locker.backdrop = self.backdrop.unwrap_or(view.locker.backdrop);
        view
    }

    /// What depends on the saved profile: the goods, while the shop is open, and the locks of the Locker.
    pub fn shelve(&self, profile: &Profile, config: &Config, view: &mut LobbyView) {
        if self.page == LobbyPage::Shop {
            view.store = shop::view(profile, config);
        }
        if self.page == LobbyPage::Locker {
            locker::lock(profile, &mut view.locker);
            canvases::show(profile, config, &mut view.locker);
        }
    }

    /// A press in the row of colours is for the glider's canvas while the gliders are open.
    pub fn on_canvas(&self, config: &Config) -> bool {
        locker::view(config).part == LockerPart::Glider
    }

    pub fn put_on_canvas(&self, profile: &mut Profile, place: u8) {
        canvases::put_on(profile, place)
    }

    /// What the player did in the shop, and how it sounds.
    pub fn trade(&self, profile: &mut Profile, config: &mut Config, act: StoreAct) -> Option<UiSound> {
        shop::act(profile, config, act)
    }

    /// What comes back is meant for the line to the server.
    pub fn act(&mut self, config: &mut Config, act: LobbyAct) -> Option<SocialAct> {
        match act {
            LobbyAct::Page(page) => self.page = page,
            LobbyAct::Invite(_) => return self.social_act(SocialAct::Open(true)),
            LobbyAct::Locker(act) => locker::act(config, act),
            LobbyAct::Profile(act) => profile::act(act),
            // the scene's own and the saved profile's, see `Game::ui_action`
            LobbyAct::Turn(_) | LobbyAct::Shop(_) | LobbyAct::Trade(_) | LobbyAct::Quests(_) => {}
        }
        None
    }

    /// The friends of a rehearsal answer here; everything else comes back, for the line to the server.
    pub fn social_act(&mut self, act: SocialAct) -> Option<SocialAct> {
        let Some(friends) = &mut self.friends else { return Some(act) };
        friends.act(act);
        None
    }
}

impl Default for Front {
    fn default() -> Self {
        Front::new()
    }
}

fn guest(mate: &MateView) -> Guest {
    let card = DiscGuest { name: mate.name.clone(), level: mate.level.into(), ready: mate.ready, here: mate.here };
    Guest { outfit: mate.outfit, card }
}

/// The small line on a disc without a person.
fn note(kind: PlaceKind) -> &'static str {
    match kind {
        PlaceKind::Bot => "Bot joins",
        PlaceKind::Empty => "Stays empty",
        PlaceKind::You | PlaceKind::Friend { .. } | PlaceKind::Free => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn front(scene: &str) -> Front {
        Front { on: true, page: LobbyPage::Play, friends: Some(Rehearsal::at("Ada", scene)), online: Default::default(), backdrop: None }
    }

    #[test]
    fn a_full_party_fills_three_discs_and_never_shows_oneself_twice() {
        let guests = front("full").guests();
        assert!(guests.iter().all(|guest| guest.as_ref().is_some_and(|guest| guest.card.name != "Ada")), "{guests:?}");
        assert!(front("alone").guests().iter().all(Option::is_none));
    }

    /// The names of the pictures come from a script; whoever has no friends sees an honest empty list.
    #[test]
    fn a_new_player_sees_nobody_invented() {
        let front = Front::new();
        assert!(front.friends.is_none() && front.guests().iter().all(Option::is_none));
        let people = front.social();
        assert!(people.friends.is_empty() && people.party.is_none(), "{people:?}");
    }

    #[test]
    fn real_friends_stand_on_the_discs_and_get_what_is_pressed() {
        let mate = |name: &str| MateView { name: name.into(), here: true, ..Default::default() };
        let party = PartyView { you: 1, mates: vec![mate("Ada"), mate("Ada"), mate("Bo")], ..Default::default() };
        let mut front = Front { friends: None, ..front("alone") };
        assert!(front.guests().iter().all(Option::is_none), "nobody has said anything yet");
        front.hear(SocialView { on: true, party: Some(party), ..Default::default() });
        let names = front.guests().map(|guest| guest.map(|guest| guest.card.name));
        assert_eq!(names, [Some("Ada".to_string()), Some("Bo".to_string()), None], "a namesake is not the player");
        assert_eq!(front.act(&mut Config::default(), LobbyAct::Invite(2)), Some(SocialAct::Open(true)));
        assert_eq!(front.social_act(SocialAct::Leave), Some(SocialAct::Leave));
    }

    #[test]
    fn free_discs_say_what_happens_there() {
        let config = Config { fill: [Fill::Bot, Fill::Empty, Fill::Bot], ..Default::default() };
        let mode = MatchMode { team: TeamSize::Trio, build: true };
        let home = HomeView::offline(mode, config.fill, 50, 0, 4);
        let view = front("alone").view(&config, &home);
        assert_eq!(view.discs.map(|disc| disc.note), ["", "Bot joins", "Stays empty", ""]);
    }

    /// The chosen mode decides what the three tasks of the day ask for: "Build a wall" goes with No Build and comes back with Build.
    #[test]
    fn no_task_of_the_day_asks_for_building_in_no_build() {
        let mut endings = crate::ending::Endings::new(std::path::Path::new("."), false, &[]);
        let mut tasks = |building| {
            let mut view = LobbyView::default();
            endings.lobby(&mut view, "Ada", building);
            view.today.iter().map(|task| task.text.to_string()).collect::<Vec<_>>()
        };
        let (with, without) = (tasks(true), tasks(false));
        assert_eq!((with.len(), without.len()), (3, 3));
        assert!(with.iter().any(|task| task == "Build a wall"), "{with:?}");
        assert!(!without.iter().any(|task| task.contains("Build") || task.contains("wall")), "{without:?}");
        assert_eq!(tasks(true), with);
    }
}
