//! What the quests ask for. Data only; how they are drawn, counted and paid is in [`crate::quests`].
//!
//! Rules for a new entry: it counts something the game reports today (a [`Metric`]), it never asks for hiding,
//! waiting, losing or one particular gun, and it can be done in every mode. The one exception is building: such
//! an entry is marked by its metric, and at most one of a day and one of a week may be of that kind, so that
//! somebody who plays without building always has the others. The key is saved and never changes.
use crate::rules::Metric::{self, *};
use crate::unlocks::{Unlock, UnlockKind};

/// One quest of a day or a week.
#[derive(Debug)]
pub struct Quest {
    pub key: &'static str,
    pub title: &'static str,
    pub metric: Metric,
    pub goal: u32,
    /// Must be done within one match.
    pub one_match: bool,
}

const fn q(key: &'static str, title: &'static str, metric: Metric, goal: u32) -> Quest {
    Quest { key, title, metric, goal, one_match: false }
}

const fn one(key: &'static str, title: &'static str, metric: Metric, goal: u32) -> Quest {
    Quest { key, title, metric, goal, one_match: true }
}

/// Each takes one or two matches of ordinary play.
pub static DAILY: [Quest; 20] = [
    q("lockers", "Open six salvage lockers", Lockers, 6),
    one("lockers_one", "Open four salvage lockers in one match", Lockers, 4),
    q("ammo", "Open four ammo cases", AmmoCases, 4),
    q("places", "Visit four named places", Places, 4),
    one("places_one", "Visit three named places in one match", Places, 3),
    q("landing", "Land in a named place", Landings, 1),
    q("wood", "Gather 300 wood", Timber, 300),
    q("brick", "Gather 200 brick", Brick, 200),
    q("metal", "Gather 150 metal", Metal, 150),
    q("weak", "Hit ten weak points", WeakPoints, 10),
    q("damage", "Deal 200 damage to opponents", Damage, 200),
    q("elim", "Eliminate a player", Elims, 1),
    q("head", "Land two headshots", HeadHits, 2),
    q("circles", "Survive four circles of the Squall", Circles, 4),
    q("half", "Finish in the better half", Halves, 1),
    q("minutes", "Play for fifteen minutes", Minutes, 15),
    q("walk", "Walk two kilometres", Metres, 2000),
    q("cells", "Use two charge cells", Cells, 2),
    q("pieces", "Build thirty pieces", Pieces, 30),
    q("ramps", "Build ten ramps", Ramps, 10),
];

/// The first three of a new player: what everybody needs to know. All three can be done in one match.
pub static FIRST: [Quest; 3] = [
    q("first_locker", "Open a salvage locker in a match", Lockers, 1),
    q("first_wall", "Build a wall", Walls, 1),
    q("first_cell", "Fill your shield with a charge cell", Cells, 1),
];

/// In the place of "Build a wall" for a new player who begins with No Build. Its own key, so that it can never be the same as a quest that is
/// drawn later that day.
pub static FIRST_STAND_IN: [Quest; 1] = [q("first_landing", "Land in a named place", Landings, 1)];

/// Each takes a few evenings.
pub static WEEKLY: [Quest; 20] = [
    q("lockers", "Open 40 salvage lockers", Lockers, 40),
    q("crates", "Open two supply crates", Crates, 2),
    q("ammo", "Open 25 ammo cases", AmmoCases, 25),
    q("places", "Visit 25 named places", Places, 25),
    one("places_one", "Visit five named places in one match", Places, 5),
    q("landings", "Land in eight named places", Landings, 8),
    q("wood", "Gather 2,000 wood", Timber, 2000),
    q("brick", "Gather 1,200 brick", Brick, 1200),
    q("metal", "Gather 900 metal", Metal, 900),
    q("weak", "Hit 80 weak points", WeakPoints, 80),
    q("damage", "Deal 2,000 damage to opponents", Damage, 2000),
    q("elims", "Eliminate ten players", Elims, 10),
    q("close", "Eliminate three players within ten metres", CloseElims, 3),
    q("far", "Eliminate two players from beyond forty metres", FarElims, 2),
    q("heads", "Land 15 headshots", HeadHits, 15),
    q("circles", "Survive 25 circles of the Squall", Circles, 25),
    q("tens", "Be among the last ten three times", Tens, 3),
    q("minutes", "Play for two hours", Minutes, 120),
    q("walk", "Walk 15 kilometres", Metres, 15_000),
    q("pieces", "Build 250 pieces", Pieces, 250),
];

/// Quests that need building.
pub(crate) fn needs_building(metric: Metric) -> bool {
    matches!(metric, Pieces | Walls | Ramps | BrickPieces | MetalPieces | Edits)
}

/// Quests that say nothing to somebody who plays No Build: building, and gathering what one builds with.
pub(crate) fn is_for_builders(metric: Metric) -> bool {
    needs_building(metric) || matches!(metric, Timber | Brick | Metal | WeakPoints)
}

/// One step of a region's story. It counts only what is done inside the region.
#[derive(Debug)]
pub struct Chapter {
    pub title: &'static str,
    /// What the surveyor wrote in the margin.
    pub note: &'static str,
    pub metric: Metric,
    pub goal: u32,
}

const fn c(title: &'static str, metric: Metric, goal: u32, note: &'static str) -> Chapter {
    Chapter { title, note, metric, goal }
}

pub const CHAPTERS: usize = 5;

/// The story of one region: five chapters, one after the other, and a glider canvas in its colours at the end.
#[derive(Debug)]
pub struct Story {
    /// The region's key in the world and in the saved file; never changes.
    pub region: &'static str,
    pub name: &'static str,
    pub line: &'static str,
    pub chapters: [Chapter; CHAPTERS],
    pub canvas: Unlock,
}

/// Large areas, then trim (sRGB), from the region's own colours in docs/REGIONS.md.
const fn canvas(id: &'static str, name: &'static str, main: u32, accent: u32) -> Unlock {
    let (main, accent) = (rgb(main), rgb(accent));
    Unlock { id, kind: UnlockKind::Glider, name, main, accent, outfit: None }
}

const fn rgb(colour: u32) -> [u8; 3] {
    [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8]
}

pub const STORIES: usize = 11;

pub static STORY: [Story; STORIES] = [
    Story {
        region: "city",
        name: "Carillon",
        line: "The bells still ring on the hour. Nobody is paid to ring them.",
        chapters: [
            c("Land in Carillon", Landings, 1, "Any roof will do. The tram stopped running before the maps did."),
            c("Open five salvage lockers in Carillon", Lockers, 5, "The department store kept one on every floor. Good habits outlive good shops."),
            c("Gather 300 brick in Carillon", Brick, 300, "Rose brick, fired north of here. Every piece carries the kiln's thumbprint."),
            c("Deal 150 damage in Carillon", Damage, 150, "Someone else wants the bell tower. Explain politely that it is on our sheet."),
            c("Play in Carillon for 15 minutes", Minutes, 15, "Four bells, then a fifth that is not in the inventory. Write that down."),
        ],
        canvas: canvas("story.glider.city", "Carillon verdigris", 0x5E9486, 0xE3A08E),
    },
    Story {
        region: "lantern",
        name: "Lanternmouth",
        line: "A harbour that never learned to go to bed.",
        chapters: [
            c("Land in Lanternmouth", Landings, 1, "Come in low over the mast. The keeper sets his clock by us."),
            c("Walk one kilometre in Lanternmouth", Metres, 1000, "The lanes were laid by people carrying things. Follow the wear in the slate."),
            c("Open six salvage lockers in Lanternmouth", Lockers, 6, "The market closed in a hurry. The lockers did not."),
            c("Gather 300 wood in Lanternmouth", Timber, 300, "Tea chests, mostly. You can still tell which was which."),
            c("Play in Lanternmouth for 15 minutes", Minutes, 15, "Every lantern has a name on it. We have copied all but one."),
        ],
        canvas: canvas("story.glider.lantern", "Harbour lantern", 0xE2703A, 0x2A2450),
    },
    Story {
        region: "farm",
        name: "Barrowmead",
        line: "Wheat to the shoulder and nobody left to cut it.",
        chapters: [
            c("Land in Barrowmead", Landings, 1, "The barns are softer than they look. The scarecrows are not."),
            c("Gather 400 wood in Barrowmead", Timber, 400, "Fences first. Whatever they kept in has long since left."),
            c("Walk two kilometres in Barrowmead", Metres, 2000, "The old field lines are off by a furrow. Walk them and count."),
            c("Open six salvage lockers in Barrowmead", Lockers, 6, "One of them was used for eggs. Do not ask how we know."),
            c("Hit twenty weak points in Barrowmead", WeakPoints, 20, "The mill answers when you knock in the right place."),
        ],
        canvas: canvas("story.glider.farm", "Threshing day", 0xDDB04C, 0x8C3140),
    },
    Story {
        region: "water",
        name: "Stiltmere",
        line: "The houses stand on legs because the river does not keep appointments.",
        chapters: [
            c("Land in Stiltmere", Landings, 1, "Aim for boards. The lilies are a rumour."),
            c("Open four salvage lockers in Stiltmere", Lockers, 4, "Dry inside. Somebody waxed the hinges and never signed for it."),
            c("Walk 1,500 metres in Stiltmere", Metres, 1500, "Count the planks that answer back. We had forty-one."),
            c("Gather 300 wood in Stiltmere", Timber, 300, "Silver timber, older than the bridge. It floats, and so will your argument."),
            c("Play in Stiltmere for 15 minutes", Minutes, 15, "The pump hall is lower than last year. Or the river is taller."),
        ],
        canvas: canvas("story.glider.water", "Low water", 0x3C6A74, 0xF0D9A6),
    },
    Story {
        region: "plain",
        name: "Windsock Field",
        line: "Flat enough to land on, open enough to regret it.",
        chapters: [
            c("Land at Windsock Field", Landings, 1, "Into the wind, please. The sock is not a decoration."),
            c("Open four salvage lockers at Windsock Field", Lockers, 4, "The hangar crew labelled everything except the doors."),
            c("Gather 200 metal at Windsock Field", Metal, 200, "Most of an aeroplane is air. We want the rest."),
            c("Walk two kilometres at Windsock Field", Metres, 2000, "The fair is packed up, the ground remembers the wheel."),
            c("Play at Windsock Field for 15 minutes", Minutes, 15, "Someone still mows the strip. We leave them a sandwich."),
        ],
        canvas: canvas("story.glider.plain", "Lavender hem", 0xA79AC0, 0xE4573D),
    },
    Story {
        region: "quill",
        name: "Quillhaven",
        line: "Warm colours on cold water, and good handwriting on every door.",
        chapters: [
            c("Land in Quillhaven", Landings, 1, "The jetty is shorter than drawn. Our mistake, corrected in pencil."),
            c("Open five salvage lockers in Quillhaven", Lockers, 5, "Each had a letter inside, addressed to whoever came next."),
            c("Gather 300 wood in Quillhaven", Timber, 300, "Boathouse doors. The boats went first."),
            c("Walk 1,500 metres in Quillhaven", Metres, 1500, "Once round the lake shore, keeping your boots dry if you can."),
            c("Play in Quillhaven for 15 minutes", Minutes, 15, "The last page of the harbour book is blank. We think that is the point."),
        ],
        canvas: canvas("story.glider.quill", "Letter red", 0xA62F3E, 0xF2C0A2),
    },
    Story {
        region: "north",
        name: "Emberside",
        line: "The kilns went out years ago. The ground has not noticed.",
        chapters: [
            c("Visit two named places around Emberside", Places, 2, "The pit, the dam, the kilns. Pick two, the third will find you."),
            c("Gather 400 brick around Emberside", Brick, 400, "Seconds and spoils. The good ones are standing in Carillon."),
            c("Open five salvage lockers around Emberside", Lockers, 5, "Shift lockers. One still holds a tin cup and half a joke."),
            c("Hit twenty weak points around Emberside", WeakPoints, 20, "Cut stone tells you where it wants to part. Listen, then swing."),
            c("Play around Emberside for 15 minutes", Minutes, 15, "At low water the drowned tower shows its clock. It is right twice a day."),
        ],
        canvas: canvas("story.glider.north", "Kiln glow", 0x3E3A3C, 0xF58A3A),
    },
    Story {
        region: "kerf",
        name: "Kerfwood",
        line: "Tall trees, short tempers, very sharp saws.",
        chapters: [
            c("Land in Kerfwood", Landings, 1, "Between the trunks, not through them."),
            c("Gather 500 wood in Kerfwood", Timber, 500, "They kept the best logs for a job that never came. This is the job."),
            c("Open four salvage lockers in Kerfwood", Lockers, 4, "Hung from a branch, out of reach of the bears. There were no bears."),
            c("Hit twenty weak points in Kerfwood", WeakPoints, 20, "A tree has one opinion about where it falls. Ask before you swing."),
            c("Walk two kilometres in Kerfwood", Metres, 2000, "The flume comes out at the mill, or did. Follow it and mark the end."),
        ],
        canvas: canvas("story.glider.kerf", "Sawdust and pitch", 0xCFA878, 0x3B2A22),
    },
    Story {
        region: "high",
        name: "Zenith",
        line: "The highest point on the chart and the coldest cup of tea.",
        chapters: [
            c("Land on the heights of Zenith", Landings, 1, "Snow is kind to knees and cruel to socks."),
            c("Open four salvage lockers on the heights", Lockers, 4, "Frozen shut, all of them. Knock twice, then stop being polite."),
            c("Walk two kilometres on the heights", Metres, 2000, "The cable car is quicker. The cable car is not the survey."),
            c("Gather 200 metal on the heights", Metal, 200, "Bunker doors. Whatever they kept out has moved on."),
            c("Play on the heights for 15 minutes", Minutes, 15, "On a clear day you can see every mistake we ever drew."),
        ],
        canvas: canvas("story.glider.high", "Summit pole", 0xDCE6EC, 0xEE6345),
    },
    Story {
        region: "south",
        name: "Port Ballast",
        line: "Red leaves on one side, rust on the other, a ship in between.",
        chapters: [
            c("Visit two named places in the south", Places, 2, "Copperleaf for the cider, Glasswort for the heat, the port for the work."),
            c("Gather 300 metal in the south", Metal, 300, "Containers. We are asked not to say how many were full."),
            c("Open six salvage lockers in the south", Lockers, 6, "The harbour master numbered them. He began at three."),
            c("Deal 150 damage in the south", Damage, 150, "Dock rules: whoever holds the crane keeps the quay."),
            c("Play in the south for 15 minutes", Minutes, 15, "The ship's bell reads another name. We have written both."),
        ],
        canvas: canvas("story.glider.south", "Copper leaf", 0xC07A46, 0x7FD0C2),
    },
    Story {
        region: "east",
        name: "Meridian",
        line: "The great dish turns to follow something. Nobody told it what.",
        chapters: [
            c("Land around Meridian", Landings, 1, "Not in the dish. It is cleaner than it is comfortable."),
            c("Open five salvage lockers around Meridian", Lockers, 5, "Listening posts, all of them. The lockers have nothing to say."),
            c("Walk two kilometres around Meridian", Metres, 2000, "Round the lagoon with the water on your left. It should end where it began."),
            c("Gather 250 metal around Meridian", Metal, 250, "Masts, cable, one very large bolt. The bolt was important."),
            c("Play around Meridian for 15 minutes", Minutes, 15, "At dusk the dish stops for a minute. So do we."),
        ],
        canvas: canvas("story.glider.east", "Lagoon morning", 0x86D3CB, 0xD9664E),
    },
];

/// The canvas a story ends with.
pub fn story_canvas(id: &str) -> Option<&'static Unlock> {
    STORY.iter().map(|story| &story.canvas).find(|canvas| canvas.id == id)
}
