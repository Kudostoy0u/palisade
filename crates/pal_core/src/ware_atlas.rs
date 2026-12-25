//! Where the picture of everything that can be worn lives in the `UiTex::Wares` sheet.
//!
//! Shared by the painter (`pal_app::ware_pictures`) and the pages that read it (Locker, Item Shop, profile).
//! Every picture is 288 x 288 on a transparent ground; the page draws its own field and rarity colour behind it.
//! People are shown from the knee up, `back.outfit.N` from behind and from the belt up; both end at the lower edge
//! of their picture: draw a picture down to the lower edge of its tile, without a gap. Everything else has its margins in the picture.
//!
//! ```ignore
//! match ware_atlas::cell("paint.glider.buoy") {
//!     Some(cell) => self.image(UiTex::Wares, place, ware_atlas::uv(cell), white),
//!     None => self.symbol(..),
//! }
//! ```
//!
//! **A new thing to wear is one new line at the end of [`WARES`]** and one line in `ware_pictures::recipe`.
//! Lines are never reordered: the baked sheet stores places, not names.
use std::sync::atomic::{AtomicU64, Ordering};

/// A tile is 277 pixels wide at 2560 x 1664; with its smaller copies the sheet takes 40 MB, 4.4 for each row.
/// Full? One more in [`ROWS`], up to 12 (the bits of [`drawn`]): old pictures keep their places and are not drawn again.
pub const CELL: u32 = 288;
pub const COLUMNS: u32 = 10;
pub const ROWS: u32 = 10;
pub const WIDTH: u32 = CELL * COLUMNS;
pub const HEIGHT: u32 = CELL * ROWS;

/// x, y, w, h in sheet pixels.
pub type Cell = [u32; 4];

/// The ids under which the profile saves what a player owns, in the order of the sheet.
pub const WARES: [&str; 93] = [
    "outfit.0", // Datum
    "outfit.1", // Tidewright
    "outfit.2", // Kilnhand
    "outfit.3", // Weatherglass
    "back.0",   // field pack
    "back.1",   // tube pack
    "back.2",   // frame pack
    "back.3",   // Water gauge
    "pickaxe.0", // salvage pick
    "pickaxe.1", // Kedge
    "glider.0",  // the glider as issued
    "glider.3",  // Eaves: the numbers are places in `pal_gear::gliders::ALL` + 1
    // canvas for the glider: sold in the shop
    "paint.glider.buoy",
    "paint.glider.night",
    "paint.glider.rust",
    "paint.glider.denim",
    "paint.glider.dawn",
    "paint.glider.zinc",
    "paint.glider.tar",
    "paint.glider.oyster",
    // canvas for the glider: comes with a rank
    "glider.harbour",
    "glider.marigold",
    "glider.tomato",
    "glider.cobalt",
    "glider.straw",
    "glider.mint",
    "glider.plum",
    "glider.chart",
    // Kedge in its other colours
    "pickaxe.1.crane",
    "outfit.4", // Davit
    "outfit.5", // Clinker
    "outfit.6", // Fetch
    // canvas for the glider: later ranks, then the stories of the regions
    "glider.rosehip",
    "glider.salt",
    "glider.sugar",
    "glider.limewash",
    "story.glider.city",
    "story.glider.lantern",
    "story.glider.farm",
    "story.glider.water",
    "story.glider.plain",
    "story.glider.quill",
    "story.glider.north",
    "story.glider.kerf",
    "story.glider.high",
    "story.glider.south",
    "story.glider.east",
    "glider.1", // Keelwing
    "glider.2", // Tatter
    "glider.4", // Bell canopy
    "glider.5", // Vane wheel
    "glider.6", // Glasshouse
    "glider.7", // Oddment
    "glider.8", // Snowkite
    "glider.9", // Pleat
    // pickaxes: the numbers are places in the wardrobe's PICKAXES (`pal_app::connect::wardrobe`)
    "pickaxe.3",  // Striker, tuning fork
    "pickaxe.4",  // Striker, caulking mallet
    "pickaxe.5",  // Mattock
    "pickaxe.6",  // Mattock, second colours; so on in pairs
    "pickaxe.7",  // Adze
    "pickaxe.8",
    "pickaxe.9",  // Icebeak
    "pickaxe.10",
    "pickaxe.11", // Conductor
    "pickaxe.12",
    "pickaxe.13", // Gaff
    "pickaxe.14",
    "pickaxe.15", // Stakemaul
    "pickaxe.16",
    "pickaxe.17", // Sieve
    "back.4", // Bird Box: from here on `pal_gear::backs::ALL`
    "back.5", // Storm Lantern
    "back.6", // Plate Camera
    "back.7", // Bundled Kite
    // what an outfit itself carries on its back: the Locker's "With the Outfit"
    "back.outfit.0", // Datum
    "back.outfit.1", // Tidewright
    "back.outfit.2", // Kilnhand
    "back.outfit.3", // Weatherglass
    "back.outfit.4", // Davit
    // empty until the outfit is released (`pal_character::OUTFITS_READY`)
    "back.outfit.5", // Clinker
    "back.outfit.6", // Fetch
    "outfit.7",      // Leadline
    "back.outfit.7",
    "outfit.8", // Dulse
    "back.outfit.8",
    "outfit.9", "back.outfit.9",
    "outfit.10", "back.outfit.10",
    "outfit.11", "back.outfit.11",
    "outfit.12", "back.outfit.12",

];
/// Second names: the wardrobe counts Kedge's other colours as a pickaxe of its own.
const SAME: [(&str, &str); 1] = [("pickaxe.2", "pickaxe.1.crane")];

/// One bit per place: the loaded sheet really has a picture there.
static SHOWN: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// The place of a picture, whether it has been drawn or not. For the painter and for tests.
pub fn place(id: &str) -> Option<Cell> {
    index(id).map(at)
}

/// The picture of a ware, or `None` while there is none: the page then draws its symbol.
pub fn cell(id: &str) -> Option<Cell> {
    index(id).filter(|i| SHOWN[i / 64].load(Ordering::Relaxed) >> (i % 64) & 1 == 1).map(at)
}

/// u0, v0, u1, v1; one pixel inside the cell, because people reach the edge and their neighbour must not shine in.
pub fn uv(cell: Cell) -> [f32; 4] {
    let (w, h) = (WIDTH as f32, HEIGHT as f32);
    let [x, y, cw, ch] = cell.map(|v| v as f32);
    [(x + 1.0) / w, (y + 1.0) / h, (x + cw - 1.0) / w, (y + ch - 1.0) / h]
}

/// The app says which places of the loaded sheet hold a picture, once at start.
pub fn set_shown(bits: u128) {
    SHOWN[0].store(bits as u64, Ordering::Relaxed);
    SHOWN[1].store((bits >> 64) as u64, Ordering::Relaxed);
}

/// The bits for [`set_shown`]: a place counts if it holds something solid.
pub fn drawn(pixels: &[[u8; 4]]) -> u128 {
    let solid = |cell: Cell| {
        let [x, y, w, h] = cell.map(|v| v as usize);
        (y..y + h).any(|row| {
            let start = row * WIDTH as usize + x;
            pixels.get(start..start + w).is_some_and(|line| line.iter().any(|p| p[3] > 200))
        })
    };
    (0..WARES.len()).filter(|i| solid(at(*i))).fold(0, |bits, i| bits | 1 << i)
}

fn index(id: &str) -> Option<usize> {
    let id = SAME.iter().find(|(other, _)| *other == id).map_or(id, |(_, ware)| ware);
    WARES.iter().position(|ware| !id.is_empty() && *ware == id)
}

fn at(index: usize) -> Cell {
    let i = index as u32;
    [i % COLUMNS * CELL, i / COLUMNS * CELL, CELL, CELL]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_ware_has_a_place_of_its_own() {
        assert!(WARES.len() <= (COLUMNS * ROWS) as usize && WARES.len() <= 128);
        for (i, id) in WARES.iter().enumerate().filter(|(_, id)| !id.is_empty()) {
            assert_eq!(index(id), Some(i), "{id} is there twice");
            let [x, y, w, h] = at(i);
            assert!(x + w <= WIDTH && y + h <= HEIGHT, "{id}");
        }
        assert!(SAME.iter().all(|(other, ware)| place(other).is_some() && !WARES.contains(other) && WARES.contains(ware)));
        assert_eq!(place(""), None);
        assert_eq!(place("paint.glider.nothing"), None);
    }

    #[test]
    fn only_drawn_places_are_shown() {
        let mut pixels = vec![[0u8; 4]; (WIDTH * HEIGHT) as usize];
        let [x, y, ..] = place("outfit.2").unwrap();
        pixels[((y + 40) * WIDTH + x + 40) as usize] = [9, 9, 9, 255];
        assert_eq!(drawn(&pixels), 1 << 2);
        assert_eq!(drawn(&[]), 0);
        set_shown(drawn(&pixels));
        assert!(cell("outfit.2").is_some() && cell("outfit.1").is_none());
        set_shown(1 << (WARES.len() - 1)); // beyond the first 64
        assert!(cell(WARES[WARES.len() - 1]).is_some() && cell("outfit.2").is_none());
        set_shown(0);
    }
}
