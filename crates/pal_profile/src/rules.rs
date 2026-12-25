//! What is counted, what it pays, and how many marks a rank costs. Every tuning number of the Survey Log is in this file.
use pal_core::{paid_place, TeamSize};
use std::{fmt, sync::Arc};

macro_rules! metrics { ($($n:ident $k:literal,)*) => {
    /// Things counted in a match and over a lifetime. Saved by key, so the order may change freely; a key may not.
    #[derive(Clone, Copy, PartialEq, Eq, Debug)] #[repr(u8)]
    pub enum Metric { $($n),* }
    pub const METRICS: usize = [$($k),*].len();
    impl Metric { pub const ALL: [Metric; METRICS] = [$(Metric::$n),*]; pub fn key(self) -> &'static str { [$($k),*][self as usize] } }
} }
metrics! {
    Places "places", NewPlaces "new_places", NamedPlace "named_place", Landings "landings", Lockers "lockers", AmmoCases "ammo_cases", Crates "crates",
    Elims "elims", CloseElims "close_elims", FarElims "far_elims", HeadHits "head_hits", Damage "damage", Circles "circles",
    Pieces "pieces", Ramps "ramps", BrickPieces "brick_pieces", MetalPieces "metal_pieces", Edits "edits",
    Timber "timber", Brick "brick", Metal "metal", WeakPoints "weak_points", Heals "heals", Cells "cells", Metres "metres", Minutes "minutes",
    Halves "halves", Tens "tens", Walls "walls",
}
pub type Tally = [u32; METRICS];

/// An elimination counts as close under this distance and as far above the other, metres.
pub const CLOSE_M: f32 = 10.0;
pub const FAR_M: f32 = 40.0;
/// Seconds on foot inside a named place before it is charted: running past a corner is not a survey.
pub const CHART_SECS: f32 = 2.0;

// ---- marks ----
pub const FIRST_ENTRY: u32 = 100;
pub const CROSSING: u32 = 10;
pub const PLACE: u32 = 40;
/// On top of PLACE, once per place in a lifetime.
pub const NEW_PLACE: u32 = 60;
pub const LOCKER: u32 = 12;
/// Lockers after this many are counted but not paid, so the best plan is never "only lockers".
pub const LOCKERS_PAID: u32 = 10;
pub const CRATE: u32 = 50;
pub const ELIM: u32 = 40;
pub const CIRCLE: u32 = 25;
pub const MINUTE: u32 = 5;
/// (count reached, marks). Thresholds rather than per piece: nobody should spam walls for marks.
pub const BUILDING: [(u32, u32); 3] = [(10, 10), (30, 15), (80, 25)];
/// Timber, brick and metal together.
pub const SALVAGE: [(u32, u32); 3] = [(150, 10), (500, 15), (1200, 25)];
/// Marks for finishing `place`th of `players`, scaled down in small matches.
pub fn placement(place: u32, players: u32) -> u32 {
    let full = match place { 0 => 20, 1 => 250, 2..=3 => 150, 4..=10 => 100, p if p * 2 <= players => 60, _ => 20 };
    (full * players.min(50) / 50).max(20)
}
/// Where a match ended: the place that is shown, out of how many, and the one that is paid.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Standing { /// among players or, in a team mode, among teams; 0 = unknown
    pub place: u32, pub of: u32, /// people who finished ahead, plus one: the same for a whole team
    pub paid: u32, pub players: u32 }
impl Standing {
    pub fn new(place: u32, players: u32, team: TeamSize) -> Standing {
        let paid = if place == 0 { 0 } else { paid_place(place, team) }; let players = players.max(paid).max(1);
        Standing { place, of: teams_of(players, team), paid, players }
    }
}
/// Teams in a match of that many players. A team with an empty place counts like any other.
pub(crate) fn teams_of(players: u32, team: TeamSize) -> u32 { players.div_ceil(team.people() as u32) }
pub fn steps_paid(steps: &[(u32, u32)], n: u32) -> u32 { steps.iter().filter(|s| n >= s.0).map(|s| s.1).sum() }

// ---- ranks ----
pub const RANKS: u32 = 40;
/// Marks past the top rank for one service bar.
pub const BAR: u32 = 2500;
const TITLES: [&str; 10] = ["Stakehand", "Chainhand", "Rodholder", "Leveller", "Sounder", "Plotter", "Draughter", "Pathfinder", "Chartmaker", "Survey Chief"];
/// Marks needed to go from `rank` to `rank + 1`.
pub fn rank_cost(rank: u32) -> u32 { if rank <= 1 { 120 } else { (850 + 50 * (rank - 2)).min(2350) } }
/// Lifetime marks at which `rank` begins.
pub fn rank_start(rank: u32) -> u64 { (1..rank.min(RANKS)).map(|r| rank_cost(r) as u64).sum() }
pub fn rank_title(rank: u32) -> &'static str { TITLES[(rank.clamp(1, RANKS) as usize - 1) / 4] }
pub fn rank_of(marks: u64) -> u32 { (2..=RANKS).take_while(|r| marks >= rank_start(*r)).count() as u32 + 1 }

// ---- earned lines ----
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LineKind { FirstEntry, Crossing, Placement, /// the same for a team: `n` is its place, `of` the number of teams
    TeamPlacement, Elimination, Place, NewPlace, Locker, Crate, /// ledger: circles outlasted
    Circle, /// in-match: the n-th circle has closed
    CircleClosed, Building, Salvage, FieldTime, Commission, /// in-match: a quest is done; its chits are taken on the Quests page
    Quest }
/// One earned line. `to_string()` is the wording, `marks` goes beside it: "Charted Port Ballast" "+40". Cloning does not allocate.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Line { pub kind: LineKind, /// how many, or the place for Placement
    pub n: u32, /// players for Placement, waiting chits for Quest
    pub of: u32, pub marks: u32, /// place or commission title
    pub name: Option<Arc<str>> }
impl Line {
    pub fn new(kind: LineKind, n: u32, marks: u32) -> Line { Line { kind, n, of: 0, marks, name: None } }
    pub fn named(kind: LineKind, name: Arc<str>, marks: u32) -> Line { Line { kind, n: 1, of: 0, marks, name: Some(name) } }
    /// A quest is done, and so many chits wait on the Quests page.
    pub fn quest(name: Arc<str>, chits: u32) -> Line { Line { of: chits, ..Line::named(LineKind::Quest, name, 0) } }
    /// Seconds in the match's quiet line. A finished quest is news and has a reward to read.
    pub fn secs(&self) -> f32 { if self.kind == LineKind::Quest { QUEST_SECS } else { NOTICE_SECS } }
}
impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        use LineKind::*; let n = self.n; let name = self.name.as_deref().unwrap_or("");
        match self.kind {
            FirstEntry => f.write_str("Your first match"), Crossing => f.write_str("Jumped from the Courier"),
            Placement | TeamPlacement if n == 0 => f.write_str("Match cut short"), TeamPlacement if n == 1 => f.write_str("Last team standing"), TeamPlacement => write!(f, "Finished {} of {} teams", Ordinal(n), self.of), Placement if n == 1 => f.write_str("Last one standing"),
            Placement => write!(f, "Finished {} of {}", Ordinal(n), self.of),
            Elimination if n == 1 => f.write_str("Eliminated 1 player"), Elimination => write!(f, "Eliminated {n} players"),
            Place if n == 1 && !name.is_empty() => write!(f, "Visited {name}"), Place => write!(f, "Visited {n} place{}", s(n)),
            NewPlace if n == 1 && !name.is_empty() => write!(f, "First visit to {name}"), NewPlace => write!(f, "{n} places you had never visited"),
            Locker if n == 1 => f.write_str("Opened a salvage locker"), Locker => write!(f, "Opened {n} salvage lockers"),
            Crate if n == 1 => f.write_str("Opened a supply crate"), Crate => write!(f, "Opened {n} supply crates"),
            Circle => write!(f, "Survived {n} circle{} of the Squall", s(n)), CircleClosed => write!(f, "Survived the {} circle of the Squall", ORD.get(n.wrapping_sub(1) as usize).unwrap_or(&"last")),
            Building => write!(f, "Built {n} pieces"), Salvage => write!(f, "Gathered {n} materials"),
            FieldTime => write!(f, "Played for {n} minute{}", s(n)), Commission => write!(f, "Task done: {name}"), Quest => write!(f, "Quest done: {name}"),
        }
    }
}
const ORD: [&str; 8] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth"];
fn s(n: u32) -> &'static str { if n == 1 { "" } else { "s" } }
/// 1st, 2nd, 3rd, 11th...
pub struct Ordinal(pub u32);
impl fmt::Display for Ordinal { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { let n = self.0; write!(f, "{n}{}", match (n % 10, n % 100) { (_, 11..=13) => "th", (1, _) => "st", (2, _) => "nd", (3, _) => "rd", _ => "th" }) } }

/// The one quiet line on screen during a match, and the few waiting behind it. Lines of a kind that arrive together become one ("Opened 3 salvage lockers +36").
#[derive(Clone, Debug, Default)]
pub(crate) struct Notices { pub shown: Option<Notice>, wait: std::collections::VecDeque<Line> }
#[derive(Clone, Debug)]
pub struct Notice { pub line: Line, /// seconds on screen
    pub age: f32 }
/// How long a line stays, fades included.
pub const NOTICE_SECS: f32 = 1.2;
pub const QUEST_SECS: f32 = 3.0;
const WAITING: usize = 4;
impl Notices {
    pub fn reset(&mut self) { self.shown = None; self.wait.clear(); self.wait.reserve(WAITING); }
    pub fn push(&mut self, l: Line) {
        use LineKind::*;
        if matches!(l.kind, Locker | Crate | Elimination) {
            // joining a line that is about to leave would hide the news
            let old = match self.wait.iter_mut().find(|w| w.kind == l.kind) { Some(w) => Some(w), None => self.shown.as_mut().filter(|x| x.line.kind == l.kind && x.age < NOTICE_SECS * 0.75).map(|x| { x.age = x.age.min(0.2); &mut x.line }) };
            if let Some(o) = old { o.n += l.n; o.marks += l.marks; return }
        }
        if self.shown.is_none() { self.shown = Some(Notice { line: l, age: 0.0 }) }
        // Falling behind: a late line is noise, and the ledger has them all. Only a finished commission pushes in.
        else if self.wait.len() < WAITING { self.wait.push_back(l) } else if matches!(l.kind, Commission | Quest) { self.wait.pop_front(); self.wait.push_back(l) }
    }
    pub fn update(&mut self, dt: f32) {
        if let Some(n) = &mut self.shown { n.age += dt; if n.age >= n.line.secs() { self.shown = None } }
        if self.shown.is_none() { self.shown = self.wait.pop_front().map(|line| Notice { line, age: 0.0 }) }
    }
}
