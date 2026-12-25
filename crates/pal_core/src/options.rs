//! Settings pages as the app hands them to the interface: rows to draw and what the player asks for. The interface knows nothing about the options behind them.
//! Owner: Settings (filled by pal_app from pal_input, drawn by pal_ui/options.rs).

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OptionsView { /// names of the pages; empty = no pages, draw the old single page
    pub pages: Vec<&'static str>, pub page: usize, pub rows: Vec<OptRow>, /// the row and field waiting for a button. Everything else is inert meanwhile
    pub listening: Option<(u16, u8)>, /// a sentence for the player, e.g. why something was refused
    pub message: Option<String>, /// has to be answered before anything else
    pub question: Option<OptQuestion>, /// what was typed into the search field while it is open; `rows` are what was found
    pub search: Option<String>, /// what the picture costs right now, for the pages that change it
    pub status: String }
#[derive(Clone, Debug, PartialEq)]
pub struct OptQuestion { pub title: String, pub text: String, /// the first is the main one; the place in the list goes into `OptAction::Answer`
    pub answers: Vec<&'static str>, /// seconds until the last answer is given by itself
    pub left: Option<f32> }
#[derive(Clone, Debug, PartialEq)]
pub struct OptRow { pub id: u16, pub label: &'static str, pub help: &'static str, /// as text
    pub value: String, /// not the default: offer `OptAction::Reset`
    pub changed: bool, pub control: OptControl }
#[derive(Clone, Debug, PartialEq)]
pub enum OptControl { Heading, /// share of the way along
    Slider(f32), Switch(bool), /// the names, the chosen one, and a bit for each that this machine cannot do
    Choice(&'static [&'static str], u8, u8), /// the graphics levels as large fields; none chosen = custom. The second is the one recommended here
    Levels(Option<u8>, u8), /// names of up to two buttons, "" = none
    Keys([String; 2]) }
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum OptAction { Page(u8), /// 0..1 along a slider
    Set(u16, f32), /// one step down or up; a switch flips, a choice goes round
    Step(u16, i8), /// the n-th of a choice or level
    Choose(u16, u8), /// wait for a button for slot 0 or 1
    Listen(u16, u8), Clear(u16, u8), Reset(u16), ResetPage, ResetAll, Answer(u8), /// leave the question, stop listening
    Cancel, /// open or close the search field
    Search(bool) }

/// Something heard, as a mark round the crosshair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoundMark { /// radians clockwise from straight ahead
    pub angle: f32, /// 0..1
    pub strength: f32, /// -1 below, 0 level, 1 above
    pub level: i8, /// 0 worth knowing, 1 somebody is near, 2 danger
    pub threat: u8 }

/// Part of a hint for newcomers, read from left to right: "[Q] then [LMB] Wall".
#[derive(Clone, PartialEq, Debug)]
pub enum LessonPart {
    /// What is printed on the player's own key or button.
    Key(String),
    Text(String),
}
/// Where a newcomer without a gun should look for one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LootMark { pub pos: glam::Vec3, pub metres: f32, /// a closed locker within reach: a mark on it; else only the way there
    pub near: bool }
