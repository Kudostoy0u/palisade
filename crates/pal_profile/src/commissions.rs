//! The commission pool and the draw. Rules for a new entry: a player doing what they would do anyway finishes it in one to three matches; it never asks for
//! hiding, waiting, losing, throwing something away, or one particular gun. Say what to do in the title and keep the joke in the note.
use crate::rules::{Metric, Metric::*};
use pal_core::math::Rng;
use std::sync::Arc;

/// A commission nobody has started after this many matches is withdrawn and replaced: nothing is lost, and nothing gets stuck.
pub const STALE: u32 = 3;
/// Commissions open at a time.
pub const SLOTS: usize = 3;
#[derive(Debug)]
pub struct Commission { pub id: &'static str, /// `{}` stands for the place name
    pub title: &'static str, pub note: &'static str, pub metric: Metric, pub target: u32, pub marks: u32, /// must be done within one match
    pub single: bool, /// may be among a new player's first three
    pub starter: bool, /// offered only once the player's lifetime average per match of this metric is at least this
    pub gate: Option<(Metric, f32)> }
const fn c(id: &'static str, title: &'static str, note: &'static str, metric: Metric, target: u32, marks: u32) -> Commission { Commission { id, title, note, metric, target, marks, single: false, starter: false, gate: None } }
impl Commission {
    const fn first(mut self) -> Self { self.starter = true; self }
    const fn one(mut self) -> Self { self.single = true; self }
    const fn gate(mut self, m: Metric, avg: f32) -> Self { self.gate = Some((m, avg)); self }
}
pub static POOL: [Commission; 33] = [
    c("chart_three", "Visit three places", "The office's bearings are eleven years old. Three fresh ones would help.", Places, 3, 120).first(),
    c("chart_six", "Visit six places", "No hurry. The coast is not going anywhere, whatever the last survey says.", Places, 6, 160).gate(Places, 2.0),
    c("chart_outing", "Visit three places in one match", "One pair of boots, three names, no going home in between.", Places, 3, 160).one().gate(Places, 1.7),
    c("new_ground", "Visit a place you have never been to", "Pick a name you have only ever read. Go and see if it is true.", NewPlaces, 1, 120).first(),
    c("named_place", "Visit {}", "Somebody set a mug down on that corner of the sheet. We need it again.", NamedPlace, 1, 140),
    c("set_down", "Land in two named places", "Rooftops count. Hedges count. The sea does not.", Landings, 2, 120).first(),
    c("lockers_five", "Open five salvage lockers", "They hum because they would like to be found.", Lockers, 5, 120).first(),
    c("lockers_twelve", "Open twelve salvage lockers", "Leave the lids up. It helps the next crew, and it annoys them.", Lockers, 12, 160).gate(Lockers, 4.0),
    c("crate", "Open a supply crate", "It comes down slowly under a striped canopy. Everyone else has seen it too.", Crates, 1, 160).gate(Circles, 2.0),
    c("out_one", "Eliminate one player", "Nothing personal. They will be back on the next Courier.", Elims, 1, 120).gate(Elims, 0.34),
    c("out_three", "Eliminate three players", "The island is large. It only feels crowded near the good salvage lockers.", Elims, 3, 160).gate(Elims, 1.0),
    c("out_close", "Eliminate a player within ten metres", "Close enough to read the lot number on their coat.", CloseElims, 1, 140).gate(CloseElims, 0.34),
    c("out_far", "Eliminate a player from beyond forty metres", "Hold your breath, allow for the drop, apologise afterwards.", FarElims, 1, 160).gate(FarElims, 0.2),
    c("damage", "Deal 250 damage", "Shots that miss are free. We are asking about the other kind.", Damage, 250, 120).gate(Damage, 84.0),
    c("damage_more", "Deal 600 damage", "Steady hands. The first shot from a rested gun goes where you look.", Damage, 600, 160).gate(Damage, 210.0),
    c("heads", "Land three headshots", "Aim a hand higher than feels polite.", HeadHits, 3, 140).gate(HeadHits, 1.0),
    c("raise", "Build twenty-five pieces", "Walls, floors, ramps, roofs. Straight is good. Quick is better.", Pieces, 25, 120).first(),
    c("raise_more", "Build ninety pieces", "By the end of this one your hands will do it without you.", Pieces, 90, 160).gate(Pieces, 30.0),
    c("ramps", "Build eight ramps", "The view is better from up there. So is the argument.", Ramps, 8, 120).first(),
    c("brickwork", "Build eight pieces in brick", "Slower to set than timber. Nobody has ever regretted the wait.", BrickPieces, 8, 120).first(),
    c("plating", "Build six pieces in metal", "Old hull plate. It kept the sea out for forty years.", MetalPieces, 6, 140).gate(Metal, 10.0),
    c("edits", "Cut openings in three pieces", "A wall is only an opinion until you put a window in it.", Edits, 3, 120).gate(Pieces, 8.0),
    c("timber", "Gather 250 wood", "Fences, crates, the odd wardrobe. If it creaks, it counts.", Timber, 250, 120).first(),
    c("bricks", "Gather 120 brick", "Chimneys come apart nicely if you start at the bottom.", Brick, 120, 120),
    c("metal", "Gather 80 metal", "The cars have not moved in years. Nobody will ask.", Metal, 80, 120),
    c("weak_points", "Hit twelve weak points", "Mark, swing, mark, swing. There is a rhythm to it once you stop thinking.", WeakPoints, 12, 120).first(),
    c("circles", "Survive three circles of the Squall", "It keeps to its timetable. So can you.", Circles, 3, 120).first(),
    c("circles_outing", "Survive three circles in one match", "Leave a minute early and it is only weather.", Circles, 3, 140).one().gate(Circles, 1.8),
    c("patch_up", "Heal yourself", "The tin says bandages. It used to say biscuits.", Heals, 1, 100).first(),
    c("cells", "Use four charge cells", "Small ones first. They only fill you halfway.", Cells, 4, 120).first(),
    c("halves", "Finish in the better half", "Half of them will not. That is all it means, and it is not nothing.", Halves, 1, 120).gate(Halves, 0.34),
    c("last_ten", "Be among the last ten", "It gets quiet towards the end. Listen for boots on boards.", Tens, 1, 160).gate(Tens, 0.25),
    c("walk", "Travel three kilometres on foot", "Roads are a suggestion. Most of ours stop at a hedge.", Metres, 3000, 120).first(),
];
pub fn commission(id: &str) -> Option<&'static Commission> { POOL.iter().find(|c| c.id == id) }

/// An open commission.
#[derive(Clone, Debug)]
pub struct Slot { pub def: &'static Commission, /// from finished matches, capped at the target
    pub progress: u32, /// matches it has been open
    pub age: u32, /// for `named_place`
    pub place: Option<Arc<str>>, pub title: Arc<str> }
impl Slot {
    pub(crate) fn new(def: &'static Commission, progress: u32, place: Option<Arc<str>>) -> Slot {
        let title = match &place { Some(p) => def.title.replace("{}", p).into(), None => def.title.into() };
        Slot { def, progress: progress.min(def.target), age: 0, place, title }
    }
}
/// What the draw may look at.
pub(crate) struct Facts<'a> { pub seed: u64, pub draw: u32, pub matches: u32, pub average: &'a dyn Fn(Metric) -> f32, /// named places on the island, and those never charted
    pub places: &'a [Arc<str>], pub unseen: &'a [Arc<str>], pub open: &'a [Slot], /// ids drawn lately
    pub recent: &'a [String] }
/// Pure function of the seed, the draw number and the log: the same log always gets the same commission.
pub(crate) fn draw(f: &Facts) -> Slot {
    let fits = |c: &&'static Commission| {
        let open = f.open.iter().any(|s| s.def.id == c.id || family(s.def.metric) == family(c.metric));
        let place = match c.metric { NamedPlace => !f.places.is_empty(), NewPlaces => f.places.is_empty() || !f.unseen.is_empty(), _ => true };
        let level = if f.matches == 0 { c.starter } else { c.gate.is_none_or(|(m, a)| (f.average)(m) >= a) };
        !open && place && level
    };
    let mut rng = Rng::new(f.seed ^ (f.draw as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let all: Vec<&'static Commission> = POOL.iter().filter(fits).collect();
    let new: Vec<_> = all.iter().copied().filter(|c| !f.recent.iter().any(|r| r == c.id)).collect();
    let from = if new.is_empty() { &all } else { &new };
    // at most two families are taken while drawing, and five more have entries without a gate, so `from` is never empty
    let def = if from.is_empty() { &POOL[0] } else { *rng.pick(from) };
    let place = (def.metric == NamedPlace).then(|| rng.pick(if f.unseen.is_empty() { f.places } else { f.unseen }).clone());
    Slot::new(def, 0, place)
}
/// The three open commissions come from three different kinds of play.
fn family(m: Metric) -> u8 {
    match m { Places | NewPlaces | NamedPlace => 0, Landings => 1, Lockers | AmmoCases | Crates => 2, Elims | CloseElims | FarElims | HeadHits | Damage => 3, Circles | Minutes | Halves | Tens => 4,
        Pieces | Walls | Ramps | BrickPieces | MetalPieces | Edits => 5, Timber | Brick | Metal | WeakPoints => 6, Heals | Cells => 7, Metres => 8 }
}
