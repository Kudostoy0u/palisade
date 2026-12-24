//! What the display shows of a team: the mates in the match ([`MateHud`]) and the places on the home
//! screen ([`HomeView`]). Who belongs together is decided in [`crate::mode`], not here.
use crate::{ActorId, Fill, MatchMode, TeamSize, Vec2, Vec3};

/// Places in the largest team, the player's own included.
pub const PLACES: usize = 4;

/// One mate during the match.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct MateHud {
    pub actor: ActorId,
    pub name: String,
    /// 0 to 3. Drawn as one to four stakes and a colour, so that it reads without the colour.
    pub place: u8,
    pub bot: bool,
    /// 0 to 100, both.
    pub health: f32,
    pub shield: f32,
    pub state: MateState,
    /// His feet, metres.
    pub pos: Vec3,
    /// His own mark on the map, metres (x, z).
    pub marker: Option<Vec2>,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum MateState {
    #[default]
    Up,
    /// On the ground; `left` = last strength, 0 to 1.
    Down { left: f32 },
    /// Being helped up; `done` = 0 to 1.
    Reviving { done: f32 },
    Out,
    /// The connection is lost, his place is kept.
    Away,
}

/// Who stands on one of the places of the home screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PlaceKind {
    #[default]
    You,
    /// `here` = false: the connection is lost.
    Friend { ready: bool, here: bool },
    Bot,
    /// Stays free on purpose: the team starts with one player less.
    Empty,
    /// Free, and a friend can be invited to it.
    Free,
}

impl PlaceKind {
    /// Somebody stands there and is drawn as a figure.
    pub fn stands(self) -> bool {
        matches!(self, PlaceKind::You | PlaceKind::Friend { .. } | PlaceKind::Bot)
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct PlaceView {
    pub kind: PlaceKind,
    /// Empty for the player himself and for places without a person.
    pub name: String,
    pub outfit: u8,
    /// Where the place is on the island, metres; the plate is drawn below it. None: no plate.
    pub feet: Option<Vec3>,
}

/// Everything the home screen shows. The default is a solo match that can start at once.
#[derive(Clone, PartialEq, Debug)]
pub struct HomeView {
    pub mode: MatchMode,
    /// Build and No Build can be chosen. False hides the switch.
    pub build_choice: bool,
    /// Solo to Squad can be chosen. False hides the picker.
    pub team_choice: bool,
    /// One entry per place of the chosen team size, the player first.
    pub places: Vec<PlaceView>,
    /// What the large button says, in capitals.
    pub play: String,
    /// False: the button is quiet and `hint` says what it waits for.
    pub can_play: bool,
    /// One line under the button.
    pub hint: String,
}

impl Default for HomeView {
    fn default() -> Self {
        HomeView::offline(MatchMode::default(), [Fill::Bot; PLACES - 1], TeamSize::Solo.most_players(), 0, 1)
    }
}

impl HomeView {
    /// The home screen of somebody who plays with bots. `fill` = the places after the player's own,
    /// `players` = the wish from the settings, `outfits` = how many there are to dress the bots in.
    pub fn offline(
        mode: MatchMode,
        fill: [Fill; PLACES - 1],
        players: u32,
        outfit: u8,
        outfits: u8,
    ) -> HomeView {
        let own = PlaceView { outfit, ..Default::default() };
        let others = fill.into_iter().take(mode.team.people() - 1).enumerate().map(|(i, fill)| PlaceView {
            kind: match fill {
                Fill::Bot => PlaceKind::Bot,
                Fill::Empty => PlaceKind::Empty,
            },
            outfit: ((u16::from(outfit) + i as u16 + 1) % u16::from(outfits.max(1))) as u8,
            ..Default::default()
        });
        let places: Vec<PlaceView> = std::iter::once(own).chain(others).collect();
        let empty = places.iter().filter(|place| !place.kind.stands()).count() as u32;
        let full = mode.players(players);
        let hint = match mode.team {
            TeamSize::Solo => format!("{full} players, no teams"),
            size => format!("{} players in {} teams", full - empty, full / size.people() as u32),
        };
        let play = format!("PLAY {}", mode.team.name().to_uppercase());
        HomeView { mode, build_choice: false, team_choice: true, places, play, can_play: true, hint }
    }

    /// Members the player's team starts with, himself included.
    pub fn own_team(&self) -> usize {
        self.places.iter().filter(|place| place.kind.stands()).count()
    }
}

/// What the player did on the home screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HomeAct {
    Team(TeamSize),
    Build(bool),
    /// Place 1 to 3; 0 is the player's own and cannot be changed.
    Fill(u8, Fill),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TeamPlan;

    const BOTS: [Fill; 3] = [Fill::Bot; 3];

    #[test]
    fn the_default_is_a_solo_match_that_can_start() {
        let home = HomeView::default();
        assert_eq!((home.play.as_str(), home.can_play, home.places.len()), ("PLAY SOLO", true, 1));
        assert_eq!(home.hint, "50 players, no teams");
    }

    #[test]
    fn a_team_shows_as_many_places_as_it_has() {
        for mode in MatchMode::ALL {
            let home = HomeView::offline(mode, BOTS, 50, 2, 4);
            assert_eq!(home.places.len(), mode.team.people());
            assert_eq!(home.own_team(), mode.team.people());
            assert_eq!(home.places.iter().filter(|p| p.kind == PlaceKind::You).count(), 1);
            let mut worn: Vec<u8> = home.places.iter().map(|p| p.outfit).collect();
            worn.sort_unstable();
            worn.dedup();
            assert_eq!(worn.len(), mode.team.people(), "four outfits dress four figures differently");
        }
    }

    #[test]
    fn the_line_counts_the_players_who_really_come() {
        let mode = MatchMode { team: TeamSize::Squad, build: true };
        let fill = [Fill::Bot, Fill::Empty, Fill::Empty];
        let home = HomeView::offline(mode, fill, 50, 0, 4);
        assert_eq!(home.hint, "46 players in 12 teams");
        let plan = TeamPlan::new(mode.team, home.own_team(), mode.players(50));
        assert_eq!((plan.actors(), plan.teams()), (46, 12));
    }

    #[test]
    fn strange_outfit_numbers_do_no_harm() {
        for (outfit, outfits) in [(0, 0), (255, 1), (255, 255), (7, 4)] {
            let mode = MatchMode { team: TeamSize::Squad, build: false };
            assert_eq!(HomeView::offline(mode, BOTS, 0, outfit, outfits).places.len(), 4);
        }
    }
}
