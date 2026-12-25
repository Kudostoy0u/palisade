//! The Quests page: three of the day, seven of the week, the Survey Log. Owner: Match endings.
//! Filled by `pal_profile`, which alone decides what is done and what is paid.

/// Where a quest stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum QuestState {
    /// A chapter whose turn has not come: it does not count yet.
    Later,
    #[default]
    Open,
    /// Done, the reward waits to be taken.
    Ready,
    Paid,
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct QuestRow {
    pub title: String,
    /// A line in the surveyor's hand; empty for quests of the day and the week.
    pub note: &'static str,
    pub done: u32,
    pub goal: u32,
    /// Chits.
    pub reward: u32,
    /// Must be done within one match.
    pub one_match: bool,
    pub state: QuestState,
}

/// The story of one region.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct StoryView {
    /// Key of the region in the world: "city", "farm", ...
    pub region: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    pub chapters: Vec<QuestRow>,
    /// What waits at the end, a glider canvas or a piece: its key, "Glider canvas" or "Pickaxe", its name,
    /// large areas and trim (sRGB), and whether the player has it.
    pub key: &'static str,
    pub kind: &'static str,
    pub canvas: &'static str,
    pub colours: [[u8; 3]; 2],
    pub have: bool,
}

impl StoryView {
    /// Chapters that are done, paid or not.
    pub fn done(&self) -> usize {
        self.chapters.iter().filter(|row| matches!(row.state, QuestState::Ready | QuestState::Paid)).count()
    }

    pub fn waiting(&self) -> bool {
        self.chapters.iter().any(|row| row.state == QuestState::Ready)
    }
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct QuestsView {
    pub day: Vec<QuestRow>,
    pub week: Vec<QuestRow>,
    /// Seconds until the next three and the next seven come.
    pub day_left: u32,
    pub week_left: u32,
    /// The three of today are the first ones of a new player: no clock runs for them.
    pub first: bool,
    pub stories: Vec<StoryView>,
}

/// A quest that was finished just now, for the line in the match.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct QuestDone {
    pub title: String,
    /// They wait on the Quests page.
    pub chits: u32,
    /// Seconds on show.
    pub age: f32,
}

/// What one match did for a quest, for the page after it.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct QuestMove {
    pub title: String,
    pub from: u32,
    pub to: u32,
    pub goal: u32,
    /// Chits that wait in the lobby if it is done.
    pub reward: u32,
}

impl QuestMove {
    pub fn is_done(&self) -> bool {
        self.to >= self.goal
    }
}

/// Which list a quest stands in.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QuestList {
    Day,
    Week,
    /// Index in [`QuestsView::stories`].
    Story(u8),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum QuestAct {
    /// Takes the reward of this row. Nothing happens unless it is [`QuestState::Ready`].
    Claim(QuestList, u8),
}
