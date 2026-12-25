//! People do not stand in one another (the rule itself: `pal_move::apart`).
use super::*;

impl Sim {
    /// After everybody has walked: whoever stands too near somebody is moved aside a little. Not in vehicles, in the air, in the water, nor anybody who is down.
    /// Not in the lobby either: there people stand where they like, and nobody keeps anybody from anything.
    pub(crate) fn keep_apart(&mut self) {
        if self.phase == Phase::Lobby { return }
        let who: Vec<_> = self.actors.iter().map(|a| (a.alive && a.down.is_none() && a.mv.mode == MoveMode::Ground && a.mv.grounded && !a.mv.swimming)
            .then_some(pal_move::Stander { pos: a.mv.pos, vel: a.mv.vel, player: !a.bot })).collect();
        let mut by = vec![]; pal_move::apart(&who, DT, &mut by);
        for (a, by) in self.actors.iter_mut().zip(by) { pal_move::nudge(&mut a.mv, by, &self.phys); }
    }
}
