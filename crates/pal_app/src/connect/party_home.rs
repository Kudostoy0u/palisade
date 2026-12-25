//! The home screen of a party: who stands on which place, what the main button says and what it waits for. Pure logic over [`PartyView`], the same for the
//! real server (`social.rs`) and for the stand-in (`pal_core::rehearsal`).
use pal_core::*;

/// The main button: its word in capitals, whether it answers, and the line under it (empty: the usual one).
pub struct Button {
    pub play: String,
    pub can: bool,
    pub hint: String,
}

/// A party decides together as soon as there is somebody else in it. Alone in his own party the player plays as without one:
/// a match of one person needs no server.
pub fn together(party: &PartyView, seat: bool) -> bool { party.mates.len() > 1 || party.playing || seat }

/// `seat`: a match waits for this player, to go in or to come back.
pub fn button(party: &PartyView, seat: bool) -> Option<Button> {
    let me = party.mates.get(party.you as usize)?;
    let leader = party.mates.get(party.leader as usize).map_or("the leader", |m| m.name.as_str());
    let button = |play: &str, can: bool, hint: String| Some(Button { play: play.into(), can, hint });
    let start = format!("PLAY {}", mode(party).team.name().to_uppercase());
    if seat {
        return button("BACK IN", true, "Your match is still running".into());
    }
    if party.playing {
        return button(&start, false, "Getting the match ready".into());
    }
    if party.leader != party.you {
        return match me.ready {
            true => button("NOT READY", true, format!("Waiting for {leader} to start")),
            false => button("READY", true, format!("{leader} starts when everybody is ready")),
        };
    }
    let late = |(i, m): &(usize, &MateView)| *i != party.leader as usize && m.here && !m.ready;
    let late: Vec<&MateView> = party.mates.iter().enumerate().filter(late).map(|x| x.1).collect();
    match late[..] {
        [] => button(&start, true, String::new()),
        [one] => button(&start, false, format!("Waiting for {}", one.name)),
        _ => button(&start, false, format!("Waiting for {} players", late.len())),
    }
}

fn mode(party: &PartyView) -> MatchMode {
    let team = TeamSize::ALL.get(party.mode as usize).copied().unwrap_or(TeamSize::Solo);
    MatchMode { team, build: party.build }
}

/// `offline` as it is without a party, with the party on its places. A free place starts empty: the team is smaller by one then.
pub fn home(party: &PartyView, seat: bool, outfit: u8, offline: HomeView) -> HomeView {
    let Some(button) = button(party, seat) else { return offline };
    let mode = mode(party);
    let full = mode.team.most_players();
    let choices = (offline.build_choice, offline.team_choice);
    let mut home = HomeView::offline(mode, [Fill::Empty; PLACES - 1], full, outfit, 1);
    (home.build_choice, home.team_choice) = choices;
    let mates = party.mates.iter().enumerate().filter(|(i, _)| *i != party.you as usize).map(|x| x.1);
    let mut others = mates.map(|m| PlaceView { kind: PlaceKind::Friend { ready: m.ready, here: m.here }, name: m.name.clone(), outfit: m.outfit, feet: None });
    for place in home.places.iter_mut().skip(1) {
        *place = others.next().unwrap_or(PlaceView { kind: PlaceKind::Free, ..Default::default() });
    }
    home.hint = if button.hint.is_empty() { mode.goal(full) } else { button.hint };
    (home.play, home.can_play) = (button.play, button.can);
    home
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two people in a squad, two places stay empty.
    fn two(ready: bool) -> PartyView {
        let mate = |name: &str, ready| MateView { name: name.into(), ready, here: true, ..Default::default() };
        PartyView { mode: 3, build: true, mates: vec![mate("Ada", false), mate("Bo", ready)], ..Default::default() }
    }

    #[test]
    fn the_goal_counts_the_teams_of_the_match_also_with_empty_places() {
        let offline = HomeView::default;
        let view = home(&two(true), false, 0, offline());
        let plan = TeamPlan::new(TeamSize::Squad, view.own_team(), view.mode.players(50));
        assert_eq!((view.own_team(), plan.actors(), plan.teams()), (2, 46, 12));
        assert_eq!((view.can_play, view.hint), (true, "Be the last of 12 teams".into()));
        // what he waits for is said before the goal
        let view = home(&two(false), false, 0, offline());
        assert_eq!((view.can_play, view.hint), (false, "Waiting for Bo".into()));
    }
}
