//! The Locker page: what the player wears and carries. Owner: Wardrobe.
//!
//! The application fills one shelf, that of the open part. What is not on the shelf does not exist for the player:
//! the page shows no empty fields and no promises.
use crate::Rarity;

/// Backdrops of the lobby, in the order of docs/HOME.md.
pub const BACKDROPS: [&str; 5] = ["Shoals Field", "City Across the Water", "Lanternmouth", "Salvage Rig", "High Camp"];
/// Places on the gesture wheel, clockwise from the top.
pub const WHEEL_PLACES: usize = 8;

/// What can be chosen in the Locker, in the order of the page.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LockerPart {
    #[default]
    Outfit,
    Back,
    Pickaxe,
    Glider,
    Trail,
    Gestures,
    Backdrop,
}

impl LockerPart {
    pub const ALL: [LockerPart; 7] = [
        LockerPart::Outfit,
        LockerPart::Back,
        LockerPart::Pickaxe,
        LockerPart::Glider,
        LockerPart::Trail,
        LockerPart::Gestures,
        LockerPart::Backdrop,
    ];

    pub fn title(self) -> &'static str {
        match self {
            LockerPart::Outfit => "Outfit",
            LockerPart::Back => "Back",
            LockerPart::Pickaxe => "Pickaxe",
            LockerPart::Glider => "Glider",
            LockerPart::Trail => "Trail",
            LockerPart::Gestures => "Gestures",
            LockerPart::Backdrop => "Backdrop",
        }
    }
}

/// One field on the shelf.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LockerItem {
    /// The id under which the thing is saved and its picture is found, such as "outfit.4".
    pub id: &'static str,
    pub name: &'static str,
    /// One sentence about it.
    pub line: &'static str,
    /// Colour of its field.
    pub rarity: Rarity,
    /// How it is earned, while the player does not have it. None: it is his.
    pub earn: Option<&'static str>,
    /// sRGB, large areas and trim, for things that are only a colour.
    pub colours: Option<[[u8; 3]; 2]>,
}

/// One set of colours of an outfit.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct LockerColour {
    pub name: &'static str,
    /// sRGB, large areas and second colour.
    pub paint: [[u8; 3]; 2],
}

#[derive(Clone, PartialEq, Debug, Default)]
pub struct LockerView {
    /// The open part; the figure shows it off.
    pub part: LockerPart,
    /// Parts in which there is something to choose.
    pub parts: Vec<LockerPart>,
    /// Everything for the open part.
    pub shelf: Vec<LockerItem>,
    /// What is worn, as an index in `shelf`.
    pub chosen: Option<u8>,
    /// The colours of the outfit he wears, those it was made in first; empty for every other part.
    pub colours: Vec<LockerColour>,
    /// Index in `colours`.
    pub colour: u8,
    /// The names on the gesture wheel; None: the place is free.
    pub wheel: [Option<&'static str>; WHEEL_PLACES],
    /// Index in [`BACKDROPS`].
    pub backdrop: u8,
    /// How many of [`BACKDROPS`] can be chosen today, from the first on.
    pub backdrops_ready: u8,
}

/// What a press on the page asks for. Anything out of range, or not the player's yet, changes nothing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum LockerAct {
    Part(LockerPart),
    /// Wear this one, an index in the shelf of the part.
    Choose(LockerPart, u8),
    /// Put a gesture, an index in the shelf of gestures, on this place of the wheel.
    Wheel { place: u8, gesture: u8 },
    /// Stand in front of this one, an index in the shelf of backdrops.
    Backdrop(u8),
    /// Wear the outfit in these colours, an index in `LockerView::colours`.
    Colour(u8),
}
