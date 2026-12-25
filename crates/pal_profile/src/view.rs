//! Fills the snapshots pal_ui draws (`HudState::earned`, `HudState::log`).
use crate::{log::*, rules::*, unlocks::*};
use pal_core::{Earned, FinishView, LogView, QuestDone, RankStep};
use std::fmt::Write;

impl Ledger {
    /// The rank bar's whole way, one step per rank touched: fill `from..to` of `need`; if another step follows, celebrate `unlock` and start that one.
    pub fn rank_steps(&self) -> Vec<RankStep> {
        let mut out = vec![]; let mut from = self.before.into;
        for rank in self.before.rank..=self.after.rank {
            let last = rank == self.after.rank; let need = if rank == RANKS { BAR } else { rank_cost(rank) }; let to = if last { self.after.into } else { need };
            // past the top rank the bar wraps: show where it ends up
            out.push(RankStep { rank, title: String::new(), from: from.min(to), to, need, unlock: if last { String::new() } else { unlock_at(rank + 1).map_or(String::new(), full_name) } }); from = 0;
        }
        out
    }
}
fn full_name(u: &'static Unlock) -> String { format!("{}: {}", u.kind.label(), u.name) }
impl MatchResult {
    /// How it went, in one line: "Port Ballast. Eliminated by Ode, Sandpiper SMG". A match without building begins with "No Build. ".
    pub fn line(&self) -> String {
        let mut s = if self.no_build { String::from("No Build. ") } else { String::new() }; if !self.landed.is_empty() { let _ = write!(s, "{}. ", self.landed); }
        match self.ending { Fate::Won if self.team != pal_core::TeamSize::Solo => s += "Last team standing", Fate::Won => s += "Last one standing", Fate::Squall => s += "Caught by the Squall", Fate::Fall => s += "A long way down", Fate::Left => s += "Left early", Fate::Interrupted => s += "Match cut short",
            Fate::Beaten => { s += "Eliminated"; if !self.by.is_empty() { let _ = write!(s, " by {}", self.by); } if !self.with.is_empty() { let _ = write!(s, ", {}", self.with); } } }
        s
    }
}
impl Profile {
    /// The quiet in-match line. Allocates once per line, when it appears.
    pub fn fill_earned(&self, out: &mut Option<Earned>) {
        let Some(n) = self.notice().filter(|n| n.line.kind != LineKind::Quest) else { *out = None; return };
        let e = out.get_or_insert_with(Earned::default); e.text.clear(); let _ = write!(e.text, "{}", n.line); e.marks = n.line.marks; e.age = n.age;
    }
    /// The same place while it tells of a finished quest, which has a look of its own.
    pub fn fill_quest_done(&self, out: &mut Option<QuestDone>) {
        let Some(n) = self.notice().filter(|n| n.line.kind == LineKind::Quest) else { *out = None; return };
        let done = out.get_or_insert_with(QuestDone::default); done.title.clear(); done.title.push_str(n.line.name.as_deref().unwrap_or("")); done.chits = n.line.of; done.age = n.age;
    }
    /// The log page. With `last` the page of that match; without, the menu's view of where things stand. Call it when something changed, not every frame.
    /// `notice` is left alone: the app sets it once from `Note::message`.
    #[allow(clippy::needless_update)] // the UI adds fields
    pub fn fill_log(&self, last: Option<&Ledger>, out: &mut LogView) {
        let r = last.map_or_else(|| self.rank(), |l| l.before); let open = last.map_or_else(|| self.commissions().to_vec(), |l| l.commissions.to_vec());
        *out = LogView {
            lines: last.map_or(vec![], |l| l.lines.iter().map(|x| Earned { text: x.to_string(), marks: x.marks, ..Default::default() }).collect()),
            rank: format!("Level {}", r.rank), next_rank: r.next.map_or(String::new(), |u| u.name.into()), have: r.into, gained: last.map_or(0, |l| l.earned), need: r.need,
            unlock: last.map_or(String::new(), |l| l.unlocked.iter().map(|u| full_name(u)).collect::<Vec<_>>().join(", ")),
            commissions: open.iter().map(|c| { let mut v = pal_core::CommissionView::default(); (v.text, v.have, v.need) = (c.title.to_string(), c.progress, c.target); v }).collect(), notes: open.iter().map(|c| c.note.to_string()).collect(),
            steps: last.map_or(vec![], |l| l.rank_steps()), records: last.map_or(vec![], |l| l.records.clone()), notice: std::mem::take(&mut out.notice), moved: last.map_or(vec![], |l| l.moved.clone()),
            stats: self.stat_rows().into_iter().map(|(k, v)| (k.to_string(), v)).collect(), recent: self.results().map(|m| (m.place, teams_of(m.players, m.team), m.marks, m.line())).collect(),
            finishes: UNLOCKS.iter().enumerate().map(|(i, u)| FinishView { kind: u.kind.label().into(), name: u.name.into(), rank: i as u32 + 2, main: u.main, accent: u.accent, have: self.has(u.id), worn: self.worn(u), fresh: self.unseen().iter().any(|x| x.id == u.id) }).collect(),
            can_swap: self.can_set_aside(), stake: self.loadout().stake.map(|u| u.main),
            ..Default::default()
        };
    }
    /// Is it on right now? Outfit colours: on their own outfit.
    pub fn worn(&self, u: &Unlock) -> bool { let l = self.loadout(); [l.glider, l.pack, l.pick, l.stake].into_iter().chain(l.outfit).flatten().any(|x| x.id == u.id) }
    /// A click on `LogView::finishes[i]`: puts it on, or takes it off if it is on. False if it is not earned or there is no such finish.
    pub fn toggle_finish(&mut self, i: usize) -> bool {
        let Some(u) = UNLOCKS.get(i) else { return false }; if !self.worn(u) { return self.equip(u.id) } self.unequip(u.kind, u.outfit.unwrap_or(0)); true
    }
}
