//! What is played: team size, with or without building, and who belongs together.
//!
//! Start at [`MatchMode`]. The simulation, the bots and the display all ask the same [`TeamPlan`] who is a
//! mate; nobody keeps a list of their own. The order of [`TeamSize`] is saved and sent: append only.
use crate::ActorId;

/// Players in a full match of any mode, before rounding to whole teams.
const FULL_MATCH: u32 = 50;

/// How many play together.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
#[repr(u8)]
pub enum TeamSize {
    #[default]
    Solo,
    Duo,
    Trio,
    Squad,
}

impl TeamSize {
    pub const ALL: [TeamSize; 4] = [TeamSize::Solo, TeamSize::Duo, TeamSize::Trio, TeamSize::Squad];

    /// Members of a full team, 1 to 4.
    pub fn people(self) -> usize {
        self as usize + 1
    }

    /// Players in a full match: 50, 50, 48, 48.
    pub fn most_players(self) -> u32 {
        FULL_MATCH - FULL_MATCH % self.people() as u32
    }

    /// The smallest size with room for `people`. More than four do not fit anywhere and get a squad.
    pub fn for_people(people: usize) -> TeamSize {
        TeamSize::ALL.into_iter().find(|size| size.people() >= people).unwrap_or(TeamSize::Squad)
    }

    pub fn name(self) -> &'static str {
        match self {
            TeamSize::Solo => "Solo",
            TeamSize::Duo => "Duo",
            TeamSize::Trio => "Trio",
            TeamSize::Squad => "Squad",
        }
    }
}

/// The mode of a match. The default, Solo with building, is the match as it was before there were modes.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct MatchMode {
    pub team: TeamSize,
    pub build: bool,
}

impl Default for MatchMode {
    fn default() -> Self {
        MatchMode { team: TeamSize::Solo, build: true }
    }
}

impl MatchMode {
    /// Every mode, team sizes in order, with building first.
    pub const ALL: [MatchMode; 8] = [
        MatchMode { team: TeamSize::Solo, build: true },
        MatchMode { team: TeamSize::Solo, build: false },
        MatchMode { team: TeamSize::Duo, build: true },
        MatchMode { team: TeamSize::Duo, build: false },
        MatchMode { team: TeamSize::Trio, build: true },
        MatchMode { team: TeamSize::Trio, build: false },
        MatchMode { team: TeamSize::Squad, build: true },
        MatchMode { team: TeamSize::Squad, build: false },
    ];

    /// The word for the settings file and the command line, for example `squad.nobuild`. Never change one.
    pub fn key(self) -> &'static str {
        match (self.team, self.build) {
            (TeamSize::Solo, true) => "solo",
            (TeamSize::Solo, false) => "solo.nobuild",
            (TeamSize::Duo, true) => "duo",
            (TeamSize::Duo, false) => "duo.nobuild",
            (TeamSize::Trio, true) => "trio",
            (TeamSize::Trio, false) => "trio.nobuild",
            (TeamSize::Squad, true) => "squad",
            (TeamSize::Squad, false) => "squad.nobuild",
        }
    }

    pub fn parse(key: &str) -> Option<MatchMode> {
        MatchMode::ALL.into_iter().find(|mode| mode.key() == key)
    }

    /// What a match is about, in one line under the Play button; the same with and without building. `wanted` players come as
    /// whole teams, as in [`MatchMode::players`]: fifty in teams of three are 48 in 16 teams.
    pub fn goal(self, wanted: u32) -> String {
        let players = self.players(wanted);
        match self.team {
            TeamSize::Solo => format!("Be the last of {players}"),
            size => format!("Be the last of {} teams", players / size.people() as u32),
        }
    }

    /// Players for a wish of `wanted`: whole teams, at least two of them, at most a full match.
    /// Solo takes the wish as it is, so that a match alone stays exactly what it was.
    pub fn players(self, wanted: u32) -> u32 {
        let people = self.team.people() as u32;
        if people == 1 {
            return wanted;
        }
        wanted.div_ceil(people).saturating_mul(people).clamp(2 * people, self.team.most_players())
    }
}

/// What happens with a free place in the player's own team.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Fill {
    #[default]
    Bot,
    Empty,
}

/// Who belongs together, by actor id. The same number means the same team. Team 0 is the local player's.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct TeamPlan {
    /// One entry per actor. The numbers count up without a gap, members of a team stand side by side.
    pub team_of: Vec<u32>,
    pub size: TeamSize,
}

impl TeamPlan {
    /// Everybody alone: team number = actor id.
    pub fn solo(actors: usize) -> TeamPlan {
        TeamPlan { team_of: (0..actors as u32).collect(), size: TeamSize::Solo }
    }

    /// Actors `0..own` are the player's team (people first, then bots; `own` is limited to 1..=size). Every
    /// other team is full. `players` counts a match without empty places, see [`MatchMode::players`];
    /// each place left empty means one actor less. A remainder that fills no team is left out.
    pub fn new(size: TeamSize, own: usize, players: u32) -> TeamPlan {
        if size == TeamSize::Solo {
            return TeamPlan::solo(players as usize);
        }
        let people = size.people();
        let teams = players as usize / people;
        let mut team_of = vec![0; own.clamp(1, people)];
        for team in 1..teams as u32 {
            team_of.extend(std::iter::repeat_n(team, people));
        }
        TeamPlan { team_of, size }
    }

    pub fn actors(&self) -> usize {
        self.team_of.len()
    }

    /// Number of teams at the start of the match.
    pub fn teams(&self) -> usize {
        self.team_of.last().map_or(0, |last| *last as usize + 1)
    }

    pub fn team(&self, actor: ActorId) -> Option<u32> {
        self.team_of.get(actor as usize).copied()
    }

    /// True for two members of one team, and for an actor and himself. False for ids outside the plan.
    pub fn same(&self, a: ActorId, b: ActorId) -> bool {
        self.team(a).is_some_and(|team| self.team(b) == Some(team))
    }

    /// Everybody in the team of `actor`, himself included, by rising id. Empty for an id outside the plan.
    pub fn members(&self, actor: ActorId) -> impl Iterator<Item = ActorId> + '_ {
        let wanted = self.team(actor);
        let all = self.team_of.iter().enumerate();
        all.filter(move |(_, team)| Some(**team) == wanted).map(|(id, _)| id as ActorId)
    }
}

/// The place to pay for: people who finished ahead, plus one. Second of twelve squads = 5. Otherwise nearly
/// every squad would be paid as "among the last ten".
pub fn paid_place(team_place: u32, size: TeamSize) -> u32 {
    team_place.saturating_sub(1) * size.people() as u32 + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line under the Play button promises as many teams as the match has, also when the wish does not divide evenly.
    #[test]
    fn the_goal_counts_the_teams_of_the_match() {
        let goal = |team, build| MatchMode { team, build }.goal(50);
        assert_eq!(goal(TeamSize::Solo, true), "Be the last of 50");
        assert_eq!(goal(TeamSize::Duo, true), "Be the last of 25 teams");
        assert_eq!(goal(TeamSize::Trio, true), "Be the last of 16 teams");
        assert_eq!(goal(TeamSize::Squad, true), "Be the last of 12 teams");
        for mode in MatchMode::ALL {
            assert_eq!(mode.goal(50), goal(mode.team, !mode.build));
            for wanted in [2, 7, 16, 47, 50] {
                let plan = TeamPlan::new(mode.team, mode.team.people(), mode.players(wanted));
                let said: String = mode.goal(wanted).chars().filter(char::is_ascii_digit).collect();
                assert_eq!(said, plan.teams().to_string(), "{mode:?} with {wanted}");
            }
        }
    }

    #[test]
    fn the_default_is_the_match_of_old() {
        let mode = MatchMode::default();
        assert_eq!((mode.team, mode.build), (TeamSize::Solo, true));
        for wanted in [0, 1, 2, 17, 50, 99] {
            assert_eq!(mode.players(wanted), wanted);
        }
    }

    #[test]
    fn a_key_gives_its_mode_back() {
        for mode in MatchMode::ALL {
            assert_eq!(MatchMode::parse(mode.key()), Some(mode));
        }
        assert_eq!(MatchMode::parse("squads"), None);
        assert_eq!(MatchMode::parse(""), None);
    }

    #[test]
    fn full_matches_have_the_promised_numbers() {
        assert_eq!(TeamSize::ALL.map(TeamSize::most_players), [50, 50, 48, 48]);
        assert_eq!(TeamSize::ALL.map(TeamSize::people), [1, 2, 3, 4]);
        assert_eq!([0, 1, 2, 3, 4, 9].map(TeamSize::for_people)[2..5], TeamSize::ALL[1..]);
        assert_eq!(TeamSize::for_people(0), TeamSize::Solo);
        assert_eq!(TeamSize::for_people(9), TeamSize::Squad);
    }

    #[test]
    fn every_size_and_number_gives_whole_teams() {
        for mode in MatchMode::ALL.into_iter().filter(|mode| mode.team != TeamSize::Solo) {
            let people = mode.team.people();
            for wanted in 0..=120 {
                let players = mode.players(wanted);
                assert_eq!(players as usize % people, 0);
                assert!(players >= 2 * people as u32 && players <= mode.team.most_players());
                for own in 1..=people {
                    let plan = TeamPlan::new(mode.team, own, players);
                    assert_eq!(plan.actors(), players as usize - (people - own));
                    assert_eq!(plan.teams(), players as usize / people);
                    assert_eq!(plan.members(0).collect::<Vec<_>>(), (0..own as ActorId).collect::<Vec<_>>());
                    let last = plan.actors() as ActorId - 1;
                    assert_eq!(plan.members(last).count(), people);
                }
            }
        }
    }

    #[test]
    fn mates_are_mates_and_strangers_are_not() {
        let squad = TeamPlan::new(TeamSize::Squad, 3, 48);
        assert!(squad.same(0, 2) && squad.same(1, 1) && squad.same(3, 6));
        assert!(!squad.same(2, 3) && !squad.same(0, 999) && !squad.same(999, 999));
        assert_eq!(squad.members(999).count(), 0);
        let solo = TeamPlan::new(TeamSize::Solo, 1, 50);
        assert_eq!(solo, TeamPlan::solo(50));
        assert!(!solo.same(0, 1));
        assert_eq!(TeamPlan::default().teams(), 0);
    }

    #[test]
    fn own_team_is_never_empty_nor_too_large() {
        assert_eq!(TeamPlan::new(TeamSize::Duo, 0, 50).members(0).count(), 1);
        assert_eq!(TeamPlan::new(TeamSize::Duo, 7, 50).members(0).count(), 2);
    }

    #[test]
    fn places_are_paid_by_people() {
        assert_eq!(paid_place(1, TeamSize::Squad), 1);
        assert_eq!(paid_place(2, TeamSize::Squad), 5);
        assert_eq!(paid_place(12, TeamSize::Squad), 45);
        assert_eq!((1..=50).map(|p| paid_place(p, TeamSize::Solo)).collect::<Vec<_>>(), (1..=50).collect::<Vec<_>>());
        assert_eq!(paid_place(0, TeamSize::Solo), 1);
    }
}
