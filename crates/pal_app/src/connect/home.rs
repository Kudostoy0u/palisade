//! The home screen between the settings file and the interface: which mode is chosen, who fills the free
//! places, and what a press on the picker changes. Pure logic; the figures are in `lobby_places.rs`.
use crate::config::Config;
use pal_core::{Fill, HomeAct, HomeView, PLACES};

type FreePlaces = [Fill; PLACES - 1];

/// The off switch for teams: `false` hides the picker, and every match is Solo.
pub const TEAMS: bool = true;

/// The off switch for No Build: `false` hides the choice between Build and No Build.
pub const NO_BUILD: bool = true;

/// What the interface shows.
pub fn view(config: &Config) -> HomeView {
    let outfits = pal_character::OUTFITS_READY as u8;
    let players = u32::from(config.prefs.base.players);
    let home = HomeView::offline(config.mode, config.fill, players, config.outfit, outfits);
    HomeView { team_choice: TEAMS, build_choice: NO_BUILD, ..home }
}

/// A press on the home screen. Places that do not exist are ignored.
pub fn act(config: &mut Config, act: HomeAct) {
    match act {
        HomeAct::Team(team) if TEAMS => config.mode.team = team,
        HomeAct::Team(_) => {}
        HomeAct::Build(build) if NO_BUILD => config.mode.build = build,
        HomeAct::Build(_) => {}
        HomeAct::Fill(place, fill) => {
            let free = (place as usize).checked_sub(1).and_then(|index| config.fill.get_mut(index));
            if let Some(chosen) = free {
                *chosen = fill;
            }
        }
    }
}

/// `bot,empty,bot` for the settings file.
pub fn fill_text(fill: &FreePlaces) -> String {
    let words = fill.map(|place| match place {
        Fill::Bot => "bot",
        Fill::Empty => "empty",
    });
    words.join(",")
}

/// Reads [`fill_text`] back. Whatever is missing or misspelt becomes a bot.
pub fn parse_fill(text: &str) -> FreePlaces {
    let mut fill = FreePlaces::default();
    for (place, word) in fill.iter_mut().zip(text.split(',')) {
        if word.trim() == "empty" {
            *place = Fill::Empty;
        }
    }
    fill
}

#[cfg(test)]
mod tests {
    use super::*;
    use pal_core::{MatchMode, TeamSize};

    #[test]
    fn the_choice_survives_the_settings_file() {
        for mode in MatchMode::ALL {
            let fill = [Fill::Empty, Fill::Bot, Fill::Empty];
            let config = Config { mode, fill, ..Default::default() };
            let read = Config::parse(config.text().as_bytes());
            assert_eq!((read.mode, read.fill), (mode, fill));
        }
    }

    #[test]
    fn a_damaged_file_means_solo_with_bots() {
        let read = Config::parse(b"mode = squads\nplaces = nobody,,x,empty,empty");
        assert_eq!((read.mode, read.fill), (MatchMode::default(), [Fill::Bot; 3]));
        assert_eq!(parse_fill(""), [Fill::Bot; 3]);
    }

    #[test]
    fn presses_change_what_they_say_and_nothing_else() {
        let mut config = Config::default();
        act(&mut config, HomeAct::Team(TeamSize::Squad));
        act(&mut config, HomeAct::Fill(2, Fill::Empty));
        assert_eq!((config.mode.team, config.mode.build), (TeamSize::Squad, true));
        assert_eq!(config.fill, [Fill::Bot, Fill::Empty, Fill::Bot]);
        assert_eq!(view(&config).own_team(), 3);
        let before = config.clone();
        act(&mut config, HomeAct::Fill(0, Fill::Empty));
        act(&mut config, HomeAct::Fill(9, Fill::Empty));
        assert_eq!(config, before);
    }

    #[test]
    fn no_build_can_be_chosen_and_is_kept_after_a_restart() {
        let mut config = Config::default();
        assert!(view(&config).build_choice);
        for (press, build) in [(HomeAct::Build(false), false), (HomeAct::Build(true), true)] {
            act(&mut config, press);
            let restarted = Config::parse(config.text().as_bytes());
            assert_eq!((view(&config).mode.build, restarted.mode.build), (build, build));
        }
    }

    #[test]
    fn tests_and_benchmarks_play_solo() {
        let mode = MatchMode { team: TeamSize::Trio, build: false };
        let config = Config { mode, ..Default::default() }.for_automation();
        assert_eq!(config.mode, MatchMode::default());
    }
}
