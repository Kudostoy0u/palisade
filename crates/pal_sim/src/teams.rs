//! Teams: who belongs together, whom a shot spares, and which team is the last one standing.
//!
//! Solo is the special case in which everybody is a team of one; no rule here changes anything then, and none
//! draws a random number. The rules (docs/ONLINE.md 11): no damage to a mate or to a mate's builds, while
//! everybody's own explosion still hurts himself, and everybody edits the team's builds. Shots, rockets and the
//! pickaxe pass through mates, as they do through people in the same vehicle: nobody blocks a mate's line of fire.
use crate::*;
use pal_core::mode::{MatchMode, TeamPlan, TeamSize};

/// Who plays with whom, and in which mode. Fixed for the whole match.
pub(crate) struct Teams {
    plan: TeamPlan,
    mode: MatchMode,
}

impl Teams {
    /// `plan` made to fit `actors`: whoever it does not name gets a team of his own.
    pub(crate) fn new(plan: &TeamPlan, mode: MatchMode, actors: usize) -> Teams {
        let mut plan = plan.clone();
        plan.team_of.truncate(actors);
        let free = plan.team_of.iter().max().map_or(0, |last| last + 1);
        let missing = actors - plan.team_of.len();
        plan.team_of.extend((0..missing as u32).map(|k| free + k));
        Teams { plan, mode }
    }

    pub(crate) fn mode(&self) -> MatchMode {
        self.mode
    }
}

impl Sim {
    /// Who belongs together. Names every actor of this match.
    pub fn plan(&self) -> &TeamPlan {
        &self.teams.plan
    }

    pub fn mode(&self) -> MatchMode {
        self.teams.mode
    }

    /// Two different people of one team.
    pub fn mates(&self, a: ActorId, b: ActorId) -> bool {
        a != b && self.teams.plan.size != TeamSize::Solo && self.teams.plan.same(a, b)
    }

    /// Teams with somebody alive.
    pub fn teams_left(&self) -> usize {
        if self.teams.plan.size == TeamSize::Solo {
            return self.alive();
        }
        let alive = self.actors.iter().filter(|a| a.alive);
        let mut teams: Vec<Option<u32>> = alive.map(|a| self.teams.plan.team(a.id)).collect();
        teams.sort_unstable();
        teams.dedup();
        teams.len()
    }

    /// Does this piece belong to `actor` or to one of his mates? Then he may edit it.
    pub(crate) fn our_piece(&self, actor: ActorId, piece: u32) -> bool {
        let owner = self.build.pieces.get(&piece).map(|p| p.owner);
        owner.is_some_and(|owner| owner == actor || self.mates(owner, actor))
    }

    /// Does `by` do no harm to this? True for the builds of his mates, not for his own. A vehicle asks before it
    /// breaks through a wall.
    pub fn spares(&self, by: Option<ActorId>, thing: Owner) -> bool {
        let Owner::Piece(id) = thing else { return false };
        let owner = self.build.pieces.get(&id).map(|p| p.owner);
        by.zip(owner).is_some_and(|(by, owner)| self.mates(by, owner))
    }

    /// Called once actor `i` is out; `before` teams stood until then. A place belongs to a team: all members get
    /// it at once when the last of them falls, and `Actor::place` is 0 until then.
    pub(crate) fn settle_places(&mut self, i: usize, before: usize) {
        let id = i as ActorId;
        if self.actors.iter().any(|a| a.alive && self.mates(a.id, id)) {
            return;
        }
        let place = before as u32;
        let players_team = i == 0 || self.mates(0, id);
        self.give_place(id, place);
        if let (Some(team), true) = (self.teams.plan.team(id), self.teams.plan.size != TeamSize::Solo) {
            self.events.push(GameEvent::TeamOut { team, place });
        }
        if players_team && place > 1 {
            self.events.push(GameEvent::MatchLost { place });
        }
        if place > 2 || self.phase == Phase::Over {
            return;
        }
        self.phase = Phase::Over;
        self.transport.active = false;
        if let Some(winner) = self.actors.iter().find(|a| a.alive).map(|a| a.id) {
            self.crown(winner);
        } else if players_team {
            self.events.push(GameEvent::MatchLost { place });
        }
    }

    fn give_place(&mut self, member: ActorId, place: u32) {
        for k in 0..self.actors.len() {
            let id = k as ActorId;
            if id == member || self.mates(id, member) {
                self.actors[k].place = place;
            }
        }
    }

    /// The team of `winner` has won. Every member gets `MatchWon`, also one who is out: `MatchWon { actor: 0 }`
    /// means "the player's team has won". Those still standing celebrate.
    fn crown(&mut self, winner: ActorId) {
        self.winner = Some(winner);
        self.give_place(winner, 1);
        for k in 0..self.actors.len() {
            let id = k as ActorId;
            if id != winner && !self.mates(id, winner) {
                continue;
            }
            let a = &mut self.actors[k];
            a.up_as_winner();
            if a.stands() {
                a.build_piece = None;
                a.placement = None;
                a.edit = None;
                a.begin(ActionKind::Celebrate, 4.0);
            }
            self.events.push(GameEvent::MatchWon { actor: id });
        }
    }
}
