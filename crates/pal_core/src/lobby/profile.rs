//! The Profile page: level road, numbers of all matches, name card. Owner: Match endings.
//! Filled by `pal_profile` from the saved log; the name comes from the application.
use crate::{ItemKind, TeamSize};

/// One level still to come and what it brings.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct RoadStep {
    pub level: u32,
    /// The key of the thing, as the Locker and the pictures know it.
    pub key: &'static str,
    /// "Glider canvas", "Pack", ...
    pub kind: String,
    pub name: String,
    /// sRGB, large areas and trim.
    pub colours: [[u8; 3]; 2],
    /// Marks missing from now until this level.
    pub marks_to_go: u64,
}

/// One finished match.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct PastMatch {
    /// Unix seconds.
    pub when: u64,
    /// The player's, or the team's in a team mode; 0 if the match was cut short.
    pub place: u32,
    /// Out of this many players or teams.
    pub of: u32,
    pub team: TeamSize,
    pub won: bool,
    pub eliminations: u32,
    pub marks: u32,
    pub secs: u32,
    /// "Port Ballast. Eliminated by Ode, Sandpiper SMG"
    pub line: String,
}

/// Everything on the Profile page. The default is a player who has not played yet.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct ProfileView {
    pub name: String,
    pub level: u32,
    /// The Survey Office's word for the level.
    pub title: String,
    /// Marks into this level, and what the whole level takes.
    pub into: u32,
    pub need: u32,
    /// Service bars past the top level.
    pub bars: u32,
    /// The next levels, nearest first; empty at the top.
    pub road: Vec<RoadStep>,
    pub matches: u32,
    pub wins: u32,
    pub eliminations: u64,
    /// Best place in a match alone; 0 = none yet.
    pub best_place: u32,
    /// Most eliminations in one match.
    pub best_eliminations: u32,
    /// Farthest elimination, metres.
    pub best_reach: u32,
    pub secs_played: u64,
    /// The gun with the most eliminations, and how many.
    pub favourite: Option<(ItemKind, u32)>,
    /// Named places visited, and how many the island has (0: not known).
    pub places: [u32; 2],
    /// Newest first, at most ten.
    pub last: Vec<PastMatch>,
}

/// The page only shows; nothing on it can be pressed yet.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ProfileAct {}
