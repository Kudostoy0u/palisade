//! Who lived here. Every building gets one household or trade out of at least six for its use: what stands in its main room, what hangs on its walls, its colours, and one odd
//! personal thing. Runs inside the furnisher (`building.rs`) with its own random stream, so that loot stays where the building's seed puts it.
//!
//! Order: [`Asm::live_in`] identity pieces, then the usual furniture, then carpets and the odd thing -> loot -> [`Asm::widen`] takes away what narrows the way from door to door
//! -> [`Asm::hang`] fills the walls. The meshes come from `pal_props/src/kit_room*.rs` and `clutter_wall.rs`; [`PIECES`] and [`HUNG`] repeat their sizes for builds without them.
use super::*;

/// Off = buildings furnished as before 24 December.
pub const ROOMS_ON: bool = true;
/// Wallpaper, tiles and panelling in every building with plastered walls, not only where `Bld::lined` asks for it.
pub const LININGS_ON: bool = true;
/// Curtains, blinds, flower boxes and lit windows as pieces of their own on every furnished house. Waits for Performance's measurement (under 0.2 ms: on);
/// `PAL_WINDOWS=1` turns them on for one run (start the game with `--no-cache` then, the island is cached).
pub const WINDOWS_ON: bool = false;
/// Half the free way that stays open between the doors of a room.
const WAY: f32 = 0.6;
/// Pieces with a part that takes the household's colour; everything else keeps the colours it was made in.
const DYED: &[&str] = &["room/cafe_set", "room/cat_basket", "room/rocking_horse", "room/trunk", "room/loom", "room/sewing_table", "room/hang_weaving"];
fn hue(n: &str, c: [u8; 3]) -> [u8; 3] { if DYED.contains(&n) { c } else { WHITE } }
/// Longest stretch of wall that may stay empty (the order says 3 m).
const EMPTY: f32 = 2.7;
/// Share of the floor under furniture after which nothing optional is added.
const FULL: f32 = 0.30;

/// name, width, height, depth of what stands or lies on the floor.
pub const PIECES: &[(&str, f32, f32, f32)] = &[
    ("room/workbench", 1.8, 1.45, 0.7), ("room/sewing_table", 1.2, 1.1, 0.96), ("room/net_frame", 2.1, 1.8, 0.6), ("room/chart_chest", 1.58, 1.08, 0.86), ("room/dentist_chair", 0.9, 2.0, 1.2), ("room/dentist_cabinet", 1.36, 1.28, 0.48), ("room/radio_desk", 1.6, 1.95, 1.0), ("room/scale_counter", 1.72, 1.5, 0.68),
    ("room/barber_chair", 0.75, 1.4, 1.0), ("room/loom", 1.7, 1.5, 1.25), ("room/easel", 1.1, 1.75, 0.75), ("room/plant_bench", 1.6, 1.3, 0.6), ("room/barrel_rack", 1.9, 1.35, 1.0), ("room/press", 1.25, 1.95, 1.05), ("room/ticket_desk", 1.8, 2.05, 0.75), ("room/letter_rack", 1.58, 2.03, 0.55), ("room/safe", 0.8, 1.3, 0.75),
    ("room/engine_stand", 1.25, 1.3, 0.95), ("room/spool_rack", 1.44, 1.9, 0.4), ("room/still", 1.45, 1.5, 0.95), ("room/honey_bench", 1.6, 1.45, 0.62), ("room/clock_bench", 1.5, 1.35, 0.98), ("room/drafting_table", 1.7, 1.2, 1.2), ("room/dough_table", 1.7, 1.05, 0.76), ("room/bike_stand", 1.75, 1.75, 0.55), ("room/sail_heap", 1.7, 0.8, 1.0), ("room/sample_case", 1.46, 1.18, 0.62), ("room/instrument_desk", 1.6, 1.3, 1.0),
    ("room/sideboard", 1.74, 1.45, 0.5), ("room/wardrobe", 1.26, 2.27, 0.62), ("room/vanity", 1.1, 1.55, 0.46), ("room/nightstand", 0.5, 0.95, 0.42), ("room/coffee_table", 1.1, 0.7, 0.6), ("room/cafe_set", 1.9, 0.95, 1.9), ("room/card_table", 1.75, 0.8, 1.75), ("room/iron_stove", 0.95, 2.2, 0.95), ("room/bunk_bed", 1.2, 1.74, 2.1),
    ("room/trunk", 1.0, 0.61, 0.56), ("room/harmonium", 1.48, 1.5, 1.0), ("room/cello", 0.6, 1.4, 0.55), ("room/gramophone", 0.6, 1.35, 0.6), ("room/book_pile", 0.65, 0.6, 0.5), ("room/fig", 0.9, 1.55, 0.9), ("room/umbrella_stand", 0.4, 0.95, 0.4), ("room/globe", 0.6, 1.07, 0.6), ("room/aquarium", 1.18, 1.29, 0.48),
    ("room/cat_basket", 0.65, 0.3, 0.65), ("room/rocking_horse", 0.4, 1.0, 1.05), ("room/toy_railway", 1.6, 0.85, 1.0), ("room/puppet_theatre", 1.12, 1.8, 0.45), ("room/diving_helmet", 0.6, 1.45, 0.5), ("room/model_ship", 1.0, 1.5, 0.42), ("room/prize_pumpkin", 0.84, 1.0, 0.8), ("room/parrot_stand", 0.6, 1.66, 0.5), ("room/doll_house", 0.9, 1.2, 0.48), ("room/telescope", 0.95, 1.5, 1.0),
    ("room/rug_runner", 0.9, 0.02, 3.1), ("room/rug_kelim", 2.8, 0.02, 1.8), ("room/rug_check", 2.3, 0.02, 1.6), ("room/rug_round", 2.1, 0.02, 2.1), ("room/rug_mat", 0.9, 0.02, 0.55)];
/// name, width, height, depth of what hangs on a wall (origin = its middle on the wall face).
pub const HUNG: &[(&str, f32, f32, f32)] = &[
    ("room/hang_net", 1.95, 0.95, 0.2), ("room/hang_tools", 1.6, 0.84, 0.09), ("room/hang_route", 1.53, 0.89, 0.05), ("room/hang_oars", 1.96, 0.69, 0.11), ("room/hang_herbs", 1.44, 0.48, 0.17), ("room/hang_keys", 0.72, 0.44, 0.06), ("room/hang_barometer", 0.3, 0.9, 0.09), ("room/hang_menu", 0.83, 1.03, 0.05), ("room/hang_rods", 1.7, 1.02, 0.15), ("room/hang_fiddles", 1.1, 0.75, 0.15),
    ("room/hang_jars", 1.5, 0.85, 0.2), ("room/hang_books", 1.6, 0.9, 0.23), ("room/hang_weaving", 1.25, 0.95, 0.06), ("room/hang_wheels", 1.40, 0.67, 0.12), ("room/hang_pennants", 1.97, 0.45, 0.05), ("room/hang_plates", 1.30, 0.42, 0.16), ("room/hang_mirror", 0.65, 0.93, 0.05), ("room/hang_sketches", 1.45, 0.83, 0.02), ("room/hang_fish", 1.15, 0.6, 0.15), ("room/hang_shelf_plants", 1.30, 0.46, 0.21),
    ("clutter/wall_pic_wide", 1.0, 0.65, 0.05), ("clutter/wall_pic_tall", 0.55, 0.75, 0.05), ("clutter/wall_pic_oval", 0.60, 0.74, 0.04), ("clutter/wall_pic_clip", 0.34, 0.34, 0.02), ("clutter/wall_pic_field", 0.8, 0.55, 0.05), ("clutter/wall_pic_birds", 0.42, 0.64, 0.03), ("clutter/wall_pic_snow", 0.7, 0.5, 0.05), ("clutter/wall_clock_round", 0.4, 0.4, 0.08), ("clutter/wall_clock_case", 0.35, 0.8, 0.15),
    ("clutter/wall_shelf_books", 1.20, 0.53, 0.24), ("clutter/wall_chart_sea", 1.25, 1.07, 0.05), ("clutter/wall_chart_plan", 0.95, 0.7, 0.05), ("clutter/wall_mirror", 0.70, 1.15, 0.17), ("clutter/wall_lamp", 0.25, 0.4, 0.25), ("clutter/wall_shelf_tins", 1.20, 0.50, 0.24), ("clutter/wall_plates", 1.0, 0.7, 0.18), ("clutter/wall_pans", 1.28, 0.62, 0.13), ("clutter/wall_coats", 1.40, 1.26, 0.25), ("clutter/wall_coats_b", 1.40, 1.26, 0.25), ("clutter/wall_hats", 0.99, 0.98, 0.21), ("clutter/wall_notices", 1.16, 0.80, 0.03), ("clutter/wall_tools", 1.4, 0.9, 0.1), ("clutter/wall_ropes", 0.91, 0.90, 0.19)];
/// Pieces that stand free in the room; everything else has its back to a wall.
const FREE: &[&str] = &["room/dentist_chair", "room/barber_chair", "room/loom", "room/easel", "room/engine_stand", "room/drafting_table", "room/cafe_set", "room/card_table", "room/net_frame", "room/bike_stand", "room/telescope", "room/toy_railway", "clutter/table"];

const TEAL: [u8; 3] = [43, 154, 152]; const OCHRE: [u8; 3] = [224, 168, 58]; const RUST: [u8; 3] = [178, 82, 68]; const SKY: [u8; 3] = [127, 163, 189]; const PEACH: [u8; 3] = [232, 166, 132]; const PLUM: [u8; 3] = [112, 108, 142]; const SAGE: [u8; 3] = [146, 172, 118]; const SAND: [u8; 3] = [226, 208, 172];

/// One household or trade. Names without a folder live in `room/`.
struct Story { who: &'static str, dye: [[u8; 3]; 3], /// what tells the trade, most telling first
    main: &'static [&'static str], /// furniture of the main room in place of the usual one; empty = the usual furniture stands there too
    fill: &'static [&'static str], /// first choice for the walls of the main room
    wall: &'static [&'static str], /// the personal thing nobody else has
    odd: &'static str, rug: &'static str }
#[allow(clippy::too_many_arguments)]
const fn st(who: &'static str, dye: [[u8; 3]; 3], main: &'static [&'static str], fill: &'static [&'static str], wall: &'static [&'static str], odd: &'static str, rug: &'static str) -> Story { Story { who, dye, main, fill, wall, odd, rug } }
const HOUSE: &[Story] = &[
    st("net mender", [TEAL, SAND, RUST], &["net_frame", "sail_heap"], &[], &["hang_net", "hang_oars", "hang_fish"], "model_ship", "rug_kelim"), st("chart maker", [SAGE, OCHRE, PLUM], &["chart_chest", "drafting_table"], &[], &["clutter/wall_chart_sea", "hang_barometer", "hang_sketches"], "globe", "rug_kelim"),
    st("clock mender", [PLUM, OCHRE, RUST], &["clock_bench"], &[], &["clutter/wall_clock_case", "clutter/wall_clock_round", "clutter/wall_lamp"], "toy_railway", "rug_round"), st("beekeeper", [OCHRE, SAGE, SAND], &["honey_bench"], &[], &["hang_jars", "hang_herbs"], "prize_pumpkin", "rug_check"),
    st("music teacher", [RUST, PLUM, OCHRE], &["harmonium", "cello"], &[], &["hang_fiddles", "clutter/wall_pic_wide"], "gramophone", "rug_kelim"), st("retired diver", [SKY, RUST, SAND], &["aquarium", "sample_case"], &[], &["hang_oars", "clutter/wall_chart_sea", "hang_fish"], "diving_helmet", "rug_round"),
    st("seamstress", [PEACH, TEAL, OCHRE], &["sewing_table", "spool_rack"], &[], &["hang_weaving", "hang_mirror"], "cat_basket", "rug_check"), st("botanist", [SAGE, PEACH, TEAL], &["plant_bench", "fig"], &[], &["hang_shelf_plants", "hang_herbs", "hang_sketches"], "parrot_stand", "rug_kelim"),
    st("radio amateur", [SKY, OCHRE, SAGE], &["radio_desk"], &[], &["clutter/wall_chart_plan", "hang_books"], "telescope", "rug_check"), st("puppet maker", [RUST, SAGE, SKY], &["workbench", "puppet_theatre"], &[], &["hang_tools", "hang_pennants"], "doll_house", "rug_round"),
    st("big family", [OCHRE, SKY, PEACH], &["sideboard", "toy_railway"], &[], &["hang_pennants", "clutter/wall_coats_b", "clutter/wall_pic_clip"], "rocking_horse", "rug_round"), st("bookbinder", [PLUM, SAND, SAGE], &["press", "book_pile"], &[], &["hang_books", "clutter/wall_shelf_books"], "cat_basket", "rug_kelim")];
const SHOP: &[Story] = &[
    st("grocer", [SAGE, OCHRE, SAND], &["scale_counter"], &[], &["hang_jars", "clutter/wall_shelf_tins", "hang_menu"], "cat_basket", "rug_mat"), st("bakery", [PEACH, SAND, SKY], &["dough_table", "scale_counter", "iron_stove"], &["clutter/shelf_store", "cafe_set", "clutter/counter"], &["hang_menu", "hang_plates", "clutter/wall_pans"], "gramophone", "rug_check"),
    st("chandlery", [TEAL, RUST, SAND], &["net_frame", "sail_heap", "barrel_rack"], &["clutter/shelf_store", "spool_rack", "clutter/crate_wood"], &["hang_net", "hang_oars", "clutter/wall_ropes", "hang_rods"], "parrot_stand", "rug_runner"), st("barber", [RUST, SKY, SAND], &["barber_chair", "vanity", "barber_chair"], &["clutter/bench", "clutter/cabinet", "vanity", "umbrella_stand"], &["hang_mirror", "clutter/wall_mirror", "clutter/wall_hats"], "aquarium", "rug_check"),
    st("dentist", [SKY, SAND, SAGE], &["dentist_chair", "dentist_cabinet"], &["clutter/bench", "clutter/cabinet", "coffee_table", "clutter/sink", "fig"], &["clutter/wall_clock_round", "hang_mirror", "hang_shelf_plants"], "toy_railway", "rug_round"), st("bookshop", [PLUM, OCHRE, SAGE], &["book_pile", "globe", "press"], &["clutter/bookshelf", "clutter/bookshelf", "clutter/armchair", "clutter/bookshelf", "clutter/table"], &["hang_books", "clutter/wall_shelf_books", "clutter/wall_lamp"], "cat_basket", "rug_kelim"),
    st("radio repair", [SKY, SAGE, OCHRE], &["radio_desk", "workbench"], &["clutter/shelf_store", "gramophone", "clutter/cabinet"], &["hang_tools", "clutter/wall_chart_plan", "clutter/wall_clock_round"], "gramophone", "rug_mat"), st("florist", [SAGE, PEACH, OCHRE], &["plant_bench", "fig", "plant_bench"], &["clutter/planter", "fig", "clutter/shelf_store", "scale_counter"], &["hang_shelf_plants", "hang_herbs"], "parrot_stand", "rug_round")];
const OFFICE: &[Story] = &[
    st("tram office", [RUST, SAND, TEAL], &["ticket_desk", "letter_rack"], &[], &["hang_route", "clutter/wall_clock_round", "hang_keys"], "toy_railway", "rug_runner"), st("chart room", [TEAL, OCHRE, PLUM], &["chart_chest", "drafting_table", "globe"], &[], &["clutter/wall_chart_sea", "hang_barometer", "clutter/wall_chart_plan"], "model_ship", "rug_kelim"),
    st("post sorting", [OCHRE, RUST, SKY], &["letter_rack", "scale_counter"], &[], &["hang_route", "clutter/wall_notices", "hang_keys"], "cat_basket", "rug_mat"), st("newspaper", [PLUM, RUST, SAND], &["press", "letter_rack"], &[], &["hang_sketches", "clutter/wall_notices", "clutter/wall_clock_case"], "gramophone", "rug_check"),
    st("harbour authority", [SKY, TEAL, SAND], &["ticket_desk", "safe", "telescope"], &[], &["hang_barometer", "hang_oars", "clutter/wall_chart_sea"], "diving_helmet", "rug_kelim"), st("assay office", [SAGE, OCHRE, RUST], &["sample_case", "safe", "scale_counter"], &[], &["hang_jars", "clutter/wall_chart_plan"], "aquarium", "rug_round"),
    st("architects", [PEACH, SKY, PLUM], &["drafting_table", "chart_chest"], &[], &["hang_sketches", "clutter/wall_chart_plan", "hang_books"], "doll_house", "rug_check")];
const CABIN: &[Story] = &[
    st("bird watcher", [SAGE, SKY, OCHRE], &["telescope", "sample_case"], &[], &["clutter/wall_pic_birds", "hang_sketches"], "parrot_stand", "rug_kelim"), st("net loft", [TEAL, SAND, RUST], &["net_frame", "sail_heap"], &[], &["hang_net", "hang_oars", "clutter/wall_ropes"], "model_ship", "rug_mat"),
    st("ranger", [RUST, SAGE, SAND], &["radio_desk", "iron_stove"], &[], &["clutter/wall_chart_plan", "clutter/wall_hats", "hang_keys"], "cat_basket", "rug_kelim"), st("distiller", [OCHRE, RUST, SAGE], &["still", "barrel_rack"], &[], &["hang_jars", "hang_herbs"], "gramophone", "rug_check"),
    st("painter", [PEACH, SKY, OCHRE], &["easel", "trunk"], &[], &["hang_sketches", "clutter/wall_pic_wide"], "fig", "rug_round"), st("prospector", [OCHRE, PLUM, SAND], &["sample_case", "workbench"], &[], &["clutter/wall_tools", "hang_jars"], "safe", "rug_check"),
    st("angler", [SKY, RUST, SAGE], &["iron_stove", "trunk"], &[], &["hang_rods", "hang_fish"], "model_ship", "rug_runner"), st("weaver", [RUST, TEAL, OCHRE], &["loom", "spool_rack"], &[], &["hang_weaving", "hang_shelf_plants"], "cat_basket", "rug_kelim")];
const GARAGE: &[Story] = &[
    st("car workshop", [RUST, SKY, SAND], &["workbench", "engine_stand"], &[], &["hang_tools", "hang_wheels"], "gramophone", ""), st("boat engines", [TEAL, SAND, RUST], &["engine_stand", "workbench", "barrel_rack"], &[], &["hang_oars", "hang_tools", "clutter/wall_ropes"], "diving_helmet", ""),
    st("bicycle shop", [OCHRE, TEAL, SAND], &["bike_stand", "workbench", "bike_stand"], &[], &["hang_wheels", "hang_tools", "hang_pennants"], "rocking_horse", ""), st("sign painter", [PEACH, SKY, OCHRE], &["easel", "drafting_table", "workbench"], &[], &["hang_sketches", "hang_pennants"], "puppet_theatre", ""),
    st("carpenter", [SAGE, SAND, RUST], &["workbench", "workbench", "sideboard"], &[], &["hang_tools", "clutter/wall_tools"], "doll_house", ""), st("inventor", [PLUM, OCHRE, TEAL], &["clock_bench", "engine_stand", "radio_desk"], &[], &["clutter/wall_chart_plan", "hang_wheels", "hang_sketches"], "telescope", "")];
const DEPOT: &[Story] = &[
    st("net loft", [TEAL, RUST, SAND], &["net_frame", "net_frame", "sail_heap"], &[], &["hang_net", "hang_oars", "clutter/wall_ropes"], "model_ship", ""), st("sail store", [SAND, SKY, RUST], &["sail_heap", "sewing_table", "sail_heap"], &[], &["clutter/wall_ropes", "hang_pennants"], "cat_basket", ""),
    st("salvage sorting", [OCHRE, PLUM, TEAL], &["engine_stand", "workbench", "safe"], &[], &["hang_tools", "hang_wheels", "clutter/wall_notices"], "diving_helmet", ""), st("cooperage", [RUST, SAND, SAGE], &["barrel_rack", "workbench", "barrel_rack"], &[], &["clutter/wall_tools", "hang_tools"], "still", ""),
    st("parcel hub", [OCHRE, SKY, RUST], &["letter_rack", "scale_counter", "ticket_desk"], &[], &["hang_route", "clutter/wall_notices", "hang_keys"], "bike_stand", ""), st("cloth store", [PLUM, TEAL, PEACH], &["spool_rack", "loom", "spool_rack"], &[], &["hang_weaving", "clutter/wall_notices"], "rocking_horse", "")];
const BARN: &[Story] = &[
    st("hay and tack", [RUST, SAND, SAGE], &["workbench", "trunk"], &[], &["clutter/wall_ropes", "clutter/wall_hats"], "rocking_horse", ""), st("cider press", [SAGE, OCHRE, RUST], &["barrel_rack", "press"], &[], &["hang_herbs", "clutter/wall_tools"], "gramophone", ""),
    st("honey barn", [OCHRE, SAND, SAGE], &["honey_bench", "honey_bench"], &[], &["hang_jars", "hang_herbs"], "prize_pumpkin", ""), st("weaving barn", [PEACH, TEAL, RUST], &["loom", "spool_rack"], &[], &["hang_weaving", "hang_weaving"], "cat_basket", ""),
    st("still house", [RUST, OCHRE, PLUM], &["still", "barrel_rack"], &[], &["hang_jars", "clutter/wall_tools"], "cello", ""), st("seed store", [SAGE, PEACH, SAND], &["plant_bench", "sample_case"], &[], &["hang_shelf_plants", "hang_herbs"], "prize_pumpkin", "")];
const LAB: &[Story] = &[
    st("water station", [SKY, TEAL, SAND], &["instrument_desk", "aquarium"], &["clutter/cabinet", "instrument_desk", "clutter/shelf_store", "clutter/sink"], &["hang_jars", "clutter/wall_chart_sea"], "diving_helmet", ""), st("weather station", [SKY, OCHRE, SAND], &["instrument_desk", "radio_desk", "chart_chest"], &["clutter/desk", "clutter/cabinet", "letter_rack", "clutter/table"], &["hang_barometer", "clutter/wall_chart_plan"], "telescope", ""),
    st("instrument makers", [PLUM, OCHRE, SKY], &["clock_bench", "workbench"], &["instrument_desk", "clutter/cabinet", "drafting_table", "clutter/shelf_store"], &["hang_tools", "clutter/wall_clock_round"], "globe", ""), st("botanical lab", [SAGE, PEACH, TEAL], &["plant_bench", "instrument_desk", "fig"], &["plant_bench", "clutter/sink", "clutter/cabinet", "fig"], &["hang_shelf_plants", "hang_jars"], "parrot_stand", ""),
    st("geology", [OCHRE, RUST, SAND], &["sample_case", "instrument_desk", "sample_case"], &["clutter/cabinet", "chart_chest", "clutter/desk", "clutter/crate_wood"], &["clutter/wall_chart_plan", "hang_jars"], "safe", ""), st("dental school", [SKY, SAND, PEACH], &["dentist_chair", "dentist_cabinet", "dentist_chair"], &["dentist_cabinet", "clutter/cabinet", "clutter/bench", "clutter/sink"], &["clutter/wall_clock_round", "hang_mirror"], "aquarium", "")];
const INN: &[Story] = &[
    st("music tavern", [RUST, OCHRE, PLUM], &["harmonium", "cafe_set", "cello"], &[], &["hang_fiddles", "hang_menu"], "gramophone", "rug_kelim"), st("dining room", [PEACH, SAGE, SAND], &["cafe_set", "sideboard", "cafe_set"], &[], &["hang_menu", "hang_plates", "clutter/wall_plates"], "aquarium", "rug_kelim"),
    st("card room", [SAGE, RUST, OCHRE], &["card_table", "card_table", "iron_stove"], &[], &["clutter/wall_clock_case", "clutter/wall_lamp", "hang_mirror"], "parrot_stand", "rug_round"), st("fishermen's inn", [TEAL, SAND, RUST], &["barrel_rack", "cafe_set", "iron_stove"], &[], &["hang_fish", "hang_net", "hang_rods"], "model_ship", "rug_runner"),
    st("travellers' inn", [SKY, PEACH, OCHRE], &["trunk", "cafe_set", "globe"], &[], &["hang_route", "hang_keys", "hang_pennants"], "bike_stand", "rug_kelim"), st("reading room", [PLUM, SAND, SAGE], &["book_pile", "globe", "cafe_set"], &[], &["hang_books", "clutter/wall_shelf_books", "clutter/wall_lamp"], "cat_basket", "rug_round")];

fn stories(u: Use) -> &'static [Story] { match u { Use::House => HOUSE, Use::Shop => SHOP, Use::Office => OFFICE, Use::Cabin => CABIN, Use::Garage => GARAGE, Use::Warehouse => DEPOT, Use::Barn => BARN, Use::Lab => LAB, Use::Inn => INN, Use::Ruin => &[] } }
/// Kinds of room that can carry the trade, best first.
fn stage(u: Use) -> &'static [Room] { use Room::*; match u { Use::House => &[Living, Office, Hall, Bed], Use::Shop => &[Shop], Use::Office => &[Office, Lounge], Use::Cabin => &[Cabin], Use::Garage => &[Work], Use::Warehouse => &[Depot], Use::Barn => &[Barn], Use::Lab => &[Lab], Use::Inn => &[Lounge], Use::Ruin => &[] } }
/// Usual things on the walls of a room, for whoever lives there.
fn pool(k: Room) -> &'static [&'static str] { use Room::*; match k {
    Bed => &["clutter/wall_pic_wide", "clutter/wall_pic_oval", "clutter/wall_pic_tall", "clutter/wall_shelf_books", "hang_mirror", "clutter/wall_pic_birds", "clutter/wall_clock_round", "clutter/wall_pic_snow", "hang_pennants"], Living | Lounge => &["clutter/wall_pic_wide", "clutter/wall_shelf_books", "clutter/wall_clock_case", "clutter/wall_pic_field", "hang_shelf_plants", "clutter/wall_lamp", "clutter/wall_pic_snow", "hang_weaving", "clutter/wall_pic_tall", "clutter/wall_pic_oval"],
    Kitchen => &["clutter/wall_pans", "clutter/wall_plates", "clutter/wall_shelf_tins", "hang_plates", "hang_herbs", "hang_jars", "clutter/wall_clock_round"], Hall => &["clutter/wall_coats", "hang_mirror", "clutter/wall_hats", "hang_keys", "clutter/wall_pic_tall", "hang_barometer", "clutter/wall_lamp", "clutter/wall_pic_field", "clutter/wall_coats_b"], Bath => &["hang_mirror", "clutter/wall_shelf_tins", "clutter/wall_pic_clip", "hang_shelf_plants"],
    Shop => &["clutter/wall_notices", "clutter/wall_shelf_tins", "hang_menu", "clutter/wall_clock_round", "hang_plates", "clutter/wall_pic_field"], Office | Lab => &["clutter/wall_chart_plan", "clutter/wall_notices", "clutter/wall_shelf_books", "clutter/wall_clock_round", "hang_books", "clutter/wall_lamp", "clutter/wall_pic_wide", "clutter/wall_chart_sea"],
    Cabin => &["clutter/wall_hats", "clutter/wall_pans", "clutter/wall_pic_field", "clutter/wall_ropes", "hang_herbs", "clutter/wall_coats", "clutter/wall_shelf_books"], Storage | Work | Depot | Barn => &["clutter/wall_tools", "clutter/wall_ropes", "clutter/wall_notices", "hang_tools", "clutter/wall_hats", "hang_wheels"], Ruin | Roof => &[] } }
/// A second look for a room that has space left after the usual furniture.
fn extra(k: Room) -> &'static [&'static str] { use Room::*; match k { Bed => &["wardrobe", "nightstand", "vanity", "trunk"], Living => &["sideboard", "coffee_table", "iron_stove", "fig"], Kitchen => &["sideboard", "iron_stove"], Hall => &["umbrella_stand", "trunk", "fig"], Lounge => &["cafe_set", "iron_stove", "sideboard", "fig"], Office => &["safe", "letter_rack", "fig"], _ => &[] } }

/// Full name, width, height and depth.
type Piece = (&'static str, f32, f32, f32);
/// Full name and size of a piece.
fn piece(n: &str) -> Option<&'static Piece> {
    static BY_NAME: std::sync::OnceLock<HashMap<&'static str, &'static Piece>> = std::sync::OnceLock::new();
    BY_NAME.get_or_init(|| { let mut m = HashMap::new(); for p in PIECES.iter().chain(HUNG).chain(super::PIECES) { m.entry(p.0).or_insert(p); if let Some(short) = p.0.strip_prefix("room/") { m.entry(short).or_insert(p); } } m }).get(n).copied() }
/// Where something may hang on a wall panel, measured from its middle; the kit's `hangs()` says the same (see the test).
fn free(style: &str, e: E, bay: bool) -> Vec<(f32, f32)> { let cut: Vec<f32> = match e { E::Wall | E::Party => vec![], E::Win | E::Win2 if bay => return vec![], E::Win => vec![windows(style)[0].0 + 0.27], E::Win2 => vec![windows(style)[1].0 + 0.27], E::Door => vec![0.95], E::Wide => vec![1.95], _ => return vec![] };
    let mut v = match cut.first() { None => vec![(-2.28, 2.28)], Some(h) => vec![(-2.28, -h), (*h, 2.28)] }; if style == "barn" { v = v.into_iter().flat_map(|(a, b)| [(a, b.min(-1.4)), (a.max(-1.1), b.min(1.1)), (a.max(1.4), b)]).collect() } v.retain(|s| s.1 - s.0 > 0.3); v }
/// Lowest and highest point for something on the wall: above the chair rail, below the picture rail.
fn band(style: &str) -> (f32, f32) { match style { "suburb" => (1.05, 2.36), "brick" => (1.2, 2.36), "modern" => (0.15, 2.36), "barn" => (1.2, 2.56), "industrial" => (1.61, 2.6), _ => (0.24, 2.36) } }
/// Wall face of the room, in front of the panel's middle plane.
fn face(style: &str, e: E, ext: bool, lined: bool) -> f32 { (if ext && e != E::Party { 0.125 } else { 0.075 }) + if lined && matches!(style, "suburb" | "brick" | "modern") { 0.006 } else { 0.0 } }

/// A straight wall of one room: `n` panels from cell `c` along `tv(q)`; `u` counts metres from the middle of the first panel.
struct Line { c: (i32, i32), q: u8, n: i32 }
/// Middle of the cell behind a panel, the panel's face towards the room, and where on it something may hang.
struct Panel { mid: Vec2, face: f32, free: Vec<(f32, f32)> }
/// A line as [`Asm::hang`] works on it. Kept up to date while things are hung.
/// `busy`: stretches from..to taken by openings, furniture and what hangs, each with the height it reaches, in order of `from`.
struct Wall { line: Line, from: Vec2, panels: Vec<Panel>, busy: Vec<(f32, f32, f32)> }
impl Wall {
    fn end(&self) -> f32 { self.line.n as f32 * 5.0 - 2.5 }
    /// Longest stretch that is empty at eye height: its middle and length.
    fn gap(&self) -> (f32, f32) { let end = self.end(); let mut at = -2.5f32; let mut best = (0.0, 0.0f32); for (a, b) in self.busy.iter().filter(|b| b.2 > 1.4).map(|b| (b.0, b.1)).chain([(end, end)]) { if a - at > best.1 { best = ((a + at) * 0.5, a - at) } at = at.max(b) } best }
}

impl Asm<'_> {
    pub(super) fn is_lined(&self) -> bool { self.b.lined || ROOMS_ON && LININGS_ON && !self.b.bare }
    fn story(&self) -> Option<&'static Story> { let v = stories(self.b.usage); if v.is_empty() { None } else { v.get((Rng::new(self.b.seed ^ 0x5703_1E5).below(v.len())).min(v.len() - 1)) } }
    /// Whose place this is, for tools and tests.
    pub(super) fn tenant(&self) -> &'static str { self.story().map_or("", |s| s.who) }
    /// Furnish all rooms; returns how many points of each room must stay connected before loot adds its own.
    pub(super) fn live_in(&mut self) -> Vec<Vec<usize>> {
        let mut own = Rng::new(self.b.seed ^ 0x2007_5E75); std::mem::swap(&mut own, &mut self.rng); let Some(st) = self.story() else { return vec![] }; self.cloth = st.dye;
        let mut main: Vec<(usize, usize, usize)> = vec![]; for f in 0..self.fl.len() { if self.fl[f].s >= self.b.storeys { continue } for r in 0..self.fl[f].rooms.len() { if let Some(k) = stage(self.b.usage).iter().position(|k| *k == self.fl[f].rooms[r].kind) { main.push((k, f, r)) } } } main.sort(); let main: Vec<(usize, usize)> = main.into_iter().map(|m| (m.1, m.2)).collect();
        // a household spreads its things over the house, a trade fills its room
        if self.b.usage == Use::House { for (i, n) in st.main.iter().enumerate() { for k in 0..main.len() { let (f, r) = main[(i + k) % main.len()]; if self.set(f, r, n) { break } } } }
        else { for &(f, r) in &main { let n = self.fl[f].rooms[r].cells.len(); let k = st.main.len().min(1 + n) * if n > 8 { 2 } else { 1 }; for i in 0..k { self.set(f, r, st.main[i % st.main.len()]); } } }
        std::mem::swap(&mut own, &mut self.rng);
        for f in 0..self.fl.len() { for r in 0..self.fl[f].rooms.len() { if st.fill.is_empty() || !main.contains(&(f, r)) { self.furnish(f, r); continue }
            if self.fl[f].rooms[r].kind == Room::Shop { let front = self.cell_mid(self.front, 0); self.till(f, r, front, if matches!(st.who, "grocer" | "bakery") { "clutter/counter" } else { "room/sample_case" }) } let n = self.fl[f].rooms[r].cells.len(); for i in 0..(n * 2).clamp(st.fill.len(), st.fill.len() * 3) { if self.crowd(f, r) > FULL { break } self.set(f, r, st.fill[i % st.fill.len()]); } } }
        std::mem::swap(&mut own, &mut self.rng);
        for f in 0..self.fl.len() { for r in 0..self.fl[f].rooms.len() { let k = self.fl[f].rooms[r].kind; let v = extra(k); if v.is_empty() || self.fl[f].s >= self.b.storeys { continue } let at = self.rng.below(v.len()); for i in 0..2 { if self.crowd(f, r) < FULL * 0.8 { self.set(f, r, v[(at + i) % v.len()]); } }
            // carpets lie under what stands there
            let rug = if k == Room::Hall { "rug_runner" } else if main.contains(&(f, r)) || k == Room::Bed { st.rug } else { "" }; if !rug.is_empty() && !self.items.iter().any(|i| (i.fl, i.room) == (f, r) && i.name.contains("rug")) { self.lay(f, r, rug) } } }
        let any: Vec<(usize, usize)> = main.iter().copied().chain((0..self.fl.len()).filter(|f| self.fl[*f].s < self.b.storeys).flat_map(|f| (0..self.fl[f].rooms.len()).map(move |r| (f, r)))).collect(); for (f, r) in any { if self.set(f, r, st.odd) { break } }
        std::mem::swap(&mut own, &mut self.rng); self.fl.iter().map(|f| f.rooms.iter().map(|r| r.must.len()).collect()).collect() }
    /// Share of a room's floor that is taken.
    fn crowd(&self, f: usize, r: usize) -> f32 { self.items.iter().filter(|i| (i.fl, i.room) == (f, r) && i.solid).map(|i| { let s = i.r.hi - i.r.lo; s.x * s.y }).sum::<f32>() / (self.fl[f].rooms[r].cells.len().max(1) as f32 * 21.0) }
    /// Put one piece where it belongs: free in the room, or with its back to a wall and out of the window.
    fn set(&mut self, f: usize, r: usize, n: &str) -> bool { let Some(p) = piece(n) else { return false }; if self.fl[f].rooms.get(r).is_none() { return false } let tint = hue(p.0, self.cloth[0]); if FREE.contains(&p.0) { let done = self.loose(f, r, p.0, 0.35); if done { if let Some(i) = self.items.last_mut().filter(|i| i.name == p.0) { i.tint = tint } } return done } self.against(f, r, p.0, Opt { tint, ..O }, |s, _| -(s.win as u8 as f32) - s.end * 0.15).is_some() }
    fn lay(&mut self, f: usize, r: usize, n: &str) { let Some(p) = piece(n) else { return }; let tint = self.cloth[2]; let mut at: Vec<Vec2> = self.items.iter().filter(|i| (i.fl, i.room) == (f, r) && FREE.contains(&i.name) && i.y == 0.0).map(|i| i.r.mid()).collect(); at.extend(self.centres(f, r).into_iter().take(10)); for at in at { for q in 0..2u8 { if self.put(f, r, p.0, at, q, 0.0, Opt { tint, solid: false, ..O }).is_some() { return } } } }

    /// Something different in about every second window, so that a street of one style does not look rolled out.
    pub(super) fn window_states(&mut self) {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); if self.b.bare || !*ON.get_or_init(|| WINDOWS_ON || std::env::var_os("PAL_WINDOWS").is_some()) { return } let b = self.b;
        for s in 0..b.storeys { for q in 0..4u8 { for i in 0..side_len(b, q) { let e = self.ext[s as usize][q as usize][i as usize]; let part = match e { E::Win if s == 0 && q == 0 && self.bay == Some(i) => "wall_bay", E::Win => "wall_window", E::Win2 => "wall_window2", _ => continue }; let k = Rng::new(b.seed ^ (s as u64 * 977 + q as u64 * 131 + i as u64 * 17 + 5)).below(8); let style = self.style(s);
            let state = match (style, part) { ("industrial", _) => ["blind", "", "lit", "", "", "blind", "", ""][k], ("brick", "wall_window2") | (_, "wall_bay") => ["blind", "", "lit", "", "blind", "", "", ""][k], _ => ["curtain", "", "plant", "lit", "", "plant", "", "blind"][k] }; if state.is_empty() { continue }
            let tint = if state == "plant" { WHITE } else { self.cloth[(k + s as usize) % 3] }; let ns = if state == "plant" { "" } else { "_ns" }; self.on(s, &format!("win_{state}_{part}{ns}"), q, i, tint) } } } }

    // ------------------------------------------------------------ the way through
    /// Take away furniture until a way of 1.2 m joins all doors and stairs of every room.
    pub(super) fn widen(&mut self, doors: &[Vec<usize>]) {
        let (gw, gh) = self.gdim(); for f in 0..self.fl.len() { for r in 0..self.fl[f].rooms.len() { let must: Vec<Vec2> = self.fl[f].rooms[r].must.iter().take(doors.get(f).and_then(|d| d.get(r)).copied().unwrap_or(0)).copied().collect(); if must.len() < 2 { continue }
            let mut g = vec![1u16; (gw * gh) as usize]; for &(x, z) in &self.fl[f].rooms[r].cells { let m = self.cell_mid(x, z); mark_rect(&mut g, gw, gh, R::new(m - 2.5, m + 2.5), -1) }
            for &(x, z) in &self.fl[f].rooms[r].cells { let c = self.cell_mid(x, z); for q in 0..4u8 { let e = self.fl[f].edge[self.at(x, z)][q as usize]; let (n, t) = (nv(q), tv(q)); let line = c + n * 2.5; let mut m = |a: f32, b: f32| mark_rect(&mut g, gw, gh, R::new(line + t * a, line + t * b - n * (0.13 + WAY)), 1); match e { E::Open => {} E::Door => { m(-2.5, -0.65); m(0.65, 2.5) } E::Wide => { m(-2.5, -1.6); m(1.6, 2.5) } _ => m(-2.5, 2.5) } } }
            let s = self.fl[f].s; for l in [self.stair(s), self.well(s)].into_iter().flatten() { let c = self.cell_mid(l.x, l.z); let (n, t) = (nv(l.dir), tv(l.dir)); mark_rect(&mut g, gw, gh, R::new(c + t * (1.0 + CLEAR) - n * 2.45, c - t * (1.0 + CLEAR) + n * 2.45), 1) }
            let near = |g: &[u16], p: Vec2| -> Option<usize> { let (i, j) = ((p.x / RES) as i32, (p.y / RES) as i32); (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))).filter(|(a, b)| (0..gw).contains(&(i + a)) && (0..gh).contains(&(j + b))).map(|(a, b)| (a * a + b * b, ((j + b) * gw + i + a) as usize)).filter(|k| g[k.1] == 0).min().map(|k| k.1) };
            // the first door or stair that cannot be reached; stops walking as soon as all of them are
            let flood = |g: &[u16]| -> Option<Vec2> { let Some(a) = must.first().and_then(|p| near(g, *p)) else { return must.first().copied() }; let ends: Vec<Option<usize>> = must.iter().map(|p| near(g, *p)).collect(); let goals: Vec<usize> = ends.iter().flatten().copied().collect(); let seen = walk(gw, gh, a, if goals.len() == ends.len() { &goals } else { &[] }, |n, _, _| g[n] == 0)?; must.iter().zip(&ends).find(|(_, e)| e.is_none_or(|k| !seen[k])).map(|m| *m.0) };
            if flood(&g).is_some() { continue } /* the empty shell is tighter than that: stairs in a narrow hall */
            let solid = |i: &Item| (i.fl, i.room) == (f, r) && i.solid && i.y == 0.0; for i in self.items.iter().filter(|i| solid(i)) { mark_rect(&mut g, gw, gh, i.r.grow(WAY), 1) }
            for _ in 0..40 { let Some(p) = flood(&g) else { break }; let mut pick: Option<(f32, usize)> = None; for k in (0..self.items.len()).rev() { let i = &self.items[k]; if !solid(i) || i.loot.is_some() { continue } let a = i.r.grow(WAY); mark_rect(&mut g, gw, gh, a, -1); let done = flood(&g).is_none(); mark_rect(&mut g, gw, gh, a, 1); let d = if done { -1.0 } else { p.distance(p.clamp(i.r.lo, i.r.hi)) }; if pick.is_none_or(|b| d < b.0) { pick = Some((d, k)) } if done { break } }
                let Some((_, k)) = pick else { break }; let a = self.items[k].r; mark_rect(&mut g, gw, gh, a.grow(WAY), -1); mark_rect(&mut self.fl[f].grid, gw, gh, a.grow(CLEAR), -1); self.items.remove(k); self.items.retain(|i| !((i.fl, i.room) == (f, r) && i.y > 0.0 && a.has(i.p))) } } } }

    /// Of two stacks of crates near each other one shows its other side (BASICS 161: twins left and right of the stairs, in two rooms that open into each other). So this goes
    /// by floor, each stack against the nearest one before it. It turns about the middle of its place, so nothing else has to move.
    pub(super) fn turn_twins(&mut self) {
        for f in 0..self.fl.len() { let mut done: Vec<(Vec2, bool)> = vec![]; for i in self.items.iter_mut().filter(|i| i.fl == f && i.name == "clutter/crate_stack") {
            let m = i.r.mid(); let turn = done.iter().min_by(|a, b| a.0.distance_squared(m).total_cmp(&b.0.distance_squared(m))).is_some_and(|near| !near.1); done.push((m, turn)); if turn { i.p = m * 2.0 - i.p; i.yaw += 2.0 * FRAC_PI_2 } } } }

    // ------------------------------------------------------------ walls
    fn lines(&self, f: usize, r: usize) -> Vec<Line> { let fl = &self.fl[f]; let ok = |x: i32, z: i32, q: u8| self.inside(x, z) && fl.room[self.at(x, z)] == r as i16 && wallish(fl.edge[self.at(x, z)][q as usize]); let mut v = vec![]; for &c in &fl.rooms[r].cells { for q in 0..4u8 { let t = tv(q); let (dx, dz) = (t.x as i32, t.y as i32); let joined = |x: i32, z: i32, x2: i32, z2: i32| ok(x2, z2, q) && fl.edge[self.at(x, z)][side_of(vec2((x2 - x) as f32, (z2 - z) as f32))] == E::Open; if !ok(c.0, c.1, q) || joined(c.0, c.1, c.0 - dx, c.1 - dz) { continue } let mut n = 1; while joined(c.0 + dx * (n - 1), c.1 + dz * (n - 1), c.0 + dx * n, c.1 + dz * n) { n += 1 } v.push(Line { c, q, n }) } } v }
    /// One wall of a room with everything that takes up space on it.
    fn wall(&self, f: usize, r: usize, l: Line) -> Wall {
        let fl = &self.fl[f]; let style = self.style(fl.s); let win = windows(style); let t = tv(l.q); let v = DV[l.q as usize & 3]; let mut w = Wall { from: self.cell_mid(l.c.0, l.c.1) + nv(l.q) * 2.5, panels: vec![], busy: vec![], line: l };
        for k in 0..w.line.n { let (x, z) = (w.line.c.0 + t.x as i32 * k, w.line.c.1 + t.y as i32 * k); let e = fl.edge[self.at(x, z)][w.line.q as usize]; let m = k as f32 * 5.0; if let Some(h) = match e { E::Win => Some(win[0].0), E::Win2 => Some(win[1].0), E::Door => Some(0.8), E::Wide => Some(1.75), _ => None } { w.busy.push((m - h, m + h, f32::INFINITY)) }
            let ext = !self.inside(x + v.0, z + v.1); let bay = ext && fl.s == 0 && w.line.q == 0 && self.bay == Some(x); w.panels.push(Panel { mid: self.cell_mid(x, z), face: face(style, e, ext, self.is_lined()), free: free(style, e, bay) }) }
        w.busy.sort_by(|a, b| a.0.total_cmp(&b.0)); for i in self.items.iter().filter(|i| (i.fl, i.room) == (f, r)) { self.note(&mut w, i) } w }
    /// Enter `i` in the wall's list if it stands against it or hangs on it.
    fn note(&self, w: &mut Wall, i: &Item) {
        let (n, t) = (nv(w.line.q), tv(w.line.q)); let mid = i.r.mid() - w.from; let half = (i.r.hi - i.r.lo) * 0.5; let deep = -mid.dot(n) - half.dot(n.abs()); if deep > 0.45 || deep < -0.4 || i.name.contains("rug") { return }
        let (u, h) = (mid.dot(t), half.dot(t.abs())); if u + h < -2.5 || u - h > w.end() { return }
        let hangs = i.y > 0.0 && i.loot.is_none() && i.p.distance(i.r.mid()) < 0.5; let top = if hangs { f32::INFINITY } else { i.y + self.dims.of(i.name).1.y }; let at = w.busy.partition_point(|b| b.0 <= u - h); w.busy.insert(at, (u - h, u + h, top)) }
    /// Things on the walls: first what the trade needs, then the room's usual ones, until no straight wall is empty for longer than [`EMPTY`]. Nothing repeats in a building while there is a choice.
    pub(super) fn hang(&mut self) {
        let Some(st) = self.story() else { return }; let mut own = Rng::new(self.b.seed ^ 0x3A27_11); let mut used: HashMap<&'static str, u32> = HashMap::new();
        for f in 0..self.fl.len() { if self.fl[f].s >= self.b.storeys { continue } for r in 0..self.fl[f].rooms.len() {
            let k = self.fl[f].rooms[r].kind; let mine = stage(self.b.usage).contains(&k) && k != Room::Bed; let mut list: Vec<&'static Piece> = if mine { st.wall } else { &[] }.iter().chain(pool(k)).filter_map(|n| piece(n)).collect(); if list.is_empty() { continue } if !mine { let n = own.below(list.len()); list.rotate_left(n) }
            // how often each piece of the list hangs in the building already
            let mut seen: Vec<u32> = list.iter().map(|p| used.get(p.0).copied().unwrap_or(0)).collect(); let count = |seen: &mut Vec<u32>, p: &Piece| for (n, q) in seen.iter_mut().zip(&list) { if q.0 == p.0 { *n += 1 } };
            let mut walls: Vec<Wall> = self.lines(f, r).into_iter().map(|l| self.wall(f, r, l)).collect(); let mut dead: Vec<(usize, i32)> = vec![]; let homely = matches!(k, Room::Living | Room::Bed | Room::Kitchen | Room::Hall | Room::Lounge | Room::Cabin | Room::Office | Room::Shop | Room::Lab); let mut n = 0;
            for _ in 0..24 { let Some((len, mid, i)) = walls.iter().enumerate().map(|(i, w)| { let g = w.gap(); (g.1, g.0, i) }).filter(|g| !dead.contains(&(g.2, (g.1 * 4.0) as i32))).max_by(|a, b| a.0.total_cmp(&b.0)) else { break }; if len < if !homely { EMPTY } else if n < 2 { 1.2 } else { 2.1 } { break }
                let mut order: Vec<(u32, usize)> = seen.iter().copied().zip(0..).collect(); order.sort_unstable(); let mut hit = false; let shift = own.range(-0.3, 0.3);
                for (_, j) in order { let p = list[j]; if p.1 > len - 0.2 { continue } if let Some(u) = self.nail(f, r, &mut walls, i, p, mid, shift, len) { count(&mut seen, p); hit = true; n += 1;
                    // a small companion makes a group of it
                    if homely && own.chance(0.45) { let small = list.iter().zip(&seen).find(|(s, n)| s.1 < 0.7 && s.0 != p.0 && **n == 0).map(|s| *s.0); if let Some(s) = small { let side = if own.chance(0.5) { 1.0 } else { -1.0 }; let u = u + side * (p.1 * 0.5 + 0.16 + s.1 * 0.5); if self.nail(f, r, &mut walls, i, s, u, 0.0, s.1 + 0.02).is_some() { count(&mut seen, s) } } } break } }
                if !hit { dead.push((i, (mid * 4.0) as i32)) } }
            for (p, n) in list.iter().zip(&seen) { if *n > 0 { used.insert(p.0, *n); } } } } }
    /// Hang `p` near `mid` on wall `i` of the room if panel, trim and furniture leave room; returns where. (A lamp on a desk may stand a hand high in front of a picture.)
    #[allow(clippy::too_many_arguments)]
    fn nail(&mut self, f: usize, r: usize, walls: &mut [Wall], i: usize, p: &Piece, mid: f32, shift: f32, len: f32) -> Option<f32> {
        let (y0, y1) = band(self.style(self.fl[f].s)); if p.2 > y1 - y0 + 0.05 { return None } let y = 1.68f32.clamp((y0 + p.2 * 0.5).min(y1 - p.2 * 0.5), y1 - p.2 * 0.5); let w = &walls[i]; let q = w.line.q; let t = tv(q); let low = y - p.2 * 0.5 + 0.12; let room = ((len - p.1) * 0.5).max(0.0); let h = p.1 * 0.5;
        let tries = std::iter::once(shift).chain((0..=(room / 0.35).ceil() as i32).flat_map(|k| [k as f32 * 0.35, k as f32 * -0.35])); let (u, at) = tries.map(|d| mid + d.clamp(-room, room)).find_map(|u| { let k = ((u + 2.5) / 5.0).floor(); if k < 0.0 { return None } let a = w.panels.get(k as usize)?; let m = u - k * 5.0;
            if !a.free.iter().any(|a| m - h >= a.0 - 1e-3 && m + h <= a.1 + 1e-3) || w.busy.iter().any(|b| b.2 > low && b.0 < u + h + 0.05 && b.1 > u - h - 0.05) { return None } Some((u, a.mid + nv(q) * (2.5 - a.face) + t * m)) })?;
        let half = (t * h).abs() + nv(q).abs() * 0.02; let new = Item { name: p.0, fl: f, room: r, p: at, y, yaw: ((q + 2) & 3) as f32 * FRAC_PI_2, tint: hue(p.0, self.cloth[1]), r: R { lo: at - half, hi: at + half }, solid: false, loot: None }; for w in walls.iter_mut() { self.note(w, &new) } self.items.push(new); Some(u) }
}

#[cfg(test)]
mod tests {
    use super::*;
    const USES: [(Use, &str); 9] = [(Use::House, "suburb"), (Use::Shop, "brick"), (Use::Office, "modern"), (Use::Cabin, "cabin"), (Use::Garage, "industrial"), (Use::Warehouse, "industrial"), (Use::Barn, "barn"), (Use::Lab, "modern"), (Use::Inn, "brick")];
    fn each(mut f: impl FnMut(&Asm, u64)) { let mut reg = MeshRegistry::new(); crate::proxy::fill(&mut reg); let out = Out::new(&reg); let dims = Dims::new(&out); for i in 0..360u64 { let (u, s) = USES[i as usize % 9]; let g = i / 9; let b = Bld { seed: i * 131 + 7, y: 20.0, ..Bld::new(s, u, 2 + (g % 3) as i32, 2 + (g / 3 % 3) as i32, 1 + (g / 9 % 2) as i32, Roof::Flat) }; let party = Party::new(std::slice::from_ref(&b)); let mut a = Asm::new(0, &b, &dims, &party); a.run(); f(&a, i) } }
    #[test] fn six_households_per_use_and_all_pieces_known() { for (u, _) in USES { let v = stories(u); assert!(v.len() >= 6, "{u:?}"); let mut odd: Vec<_> = v.iter().map(|s| s.who).collect(); odd.sort(); odd.dedup(); assert_eq!(odd.len(), v.len()); for s in v { for n in s.main.iter().chain(s.fill).chain(s.wall).chain([&s.odd]).chain((!s.rug.is_empty()).then_some(&s.rug)) { assert!(piece(n).is_some(), "{} wants {n}", s.who) } } } for k in [Room::Living, Room::Kitchen, Room::Bed, Room::Bath, Room::Hall, Room::Shop, Room::Storage, Room::Office, Room::Work, Room::Lab, Room::Lounge, Room::Barn, Room::Depot, Room::Cabin] { for n in pool(k).iter().chain(extra(k)) { assert!(piece(n).is_some(), "{k:?} wants {n}") } } }
    /// The order of 24 December: nobody stands in front of an empty wall, and every place shows its trade.
    #[test] fn walls_are_dressed_and_trades_show() { let (mut walls, mut bare, mut long, mut told, mut odd, mut hung, mut n) = (0, 0, vec![], 0, 0, 0, 0); each(|a, i| { n += 1; let st = a.story().unwrap(); let has = |x: &str| piece(x).is_some_and(|p| a.items.iter().any(|i| i.name == p.0)); told += st.main.iter().any(|m| has(m)) as i32; odd += has(st.odd) as i32; hung += a.items.iter().filter(|i| HUNG.iter().any(|h| h.0 == i.name)).count();
            for f in 0..a.fl.len() { if a.fl[f].s >= a.b.storeys { continue } for r in 0..a.fl[f].rooms.len() { for l in a.lines(f, r) { walls += 1; let g = a.wall(f, r, l).gap(); if g.1 > 3.0 { bare += 1; if long.len() < 12 { long.push(format!("{i} {:?} {:?} {:.1} m", a.b.usage, a.fl[f].rooms[r].kind, g.1)) } } } } } });
        println!("{n} buildings: trade seen in {told}, odd thing in {odd}, {:.1} things on the walls each, {bare} of {walls} walls empty for over 3 m {long:?}", hung as f32 / n as f32); assert!(told * 100 >= n * 97 && odd * 100 >= n * 90); assert!(bare * 100 <= walls * 2) }
    /// What hangs keeps clear of openings, furniture and each other.
    #[test] fn nothing_hangs_in_something() { each(|a, i| { let h: Vec<(&Item, &(&str, f32, f32, f32))> = a.items.iter().filter_map(|x| HUNG.iter().find(|h| h.0 == x.name).map(|h| (x, h))).collect(); for (k, (x, p)) in h.iter().enumerate() { assert!(x.y - p.2 * 0.5 > 0.1 && x.y + p.2 * 0.5 < 2.7, "{i} {}", x.name); for (y, _) in &h[..k] { assert!(x.fl != y.fl || !x.r.hits(&y.r), "{i}: {} in {}", x.name, y.name) } for s in a.items.iter().filter(|s| s.solid && (s.fl, s.room) == (x.fl, x.room) && s.y == 0.0 && a.dims.of(s.name).1.y > x.y - p.2 * 0.5 + 0.13) { assert!(!s.r.hits(&x.r.grow(0.04)), "{i}: {} at {} {:?} behind {} {:?}", x.name, x.p, (x.r.lo, x.r.hi), s.name, (s.r.lo, s.r.hi, s.yaw)) } } }) }
    /// A stack of crates shows another side than the nearest one placed before it on that floor, and it keeps its place.
    #[test] fn stacks_of_crates_are_no_twins() { let mut reg = MeshRegistry::new(); crate::proxy::fill(&mut reg); let out = Out::new(&reg); let dims = Dims::new(&out); let mut turned = 0;
        for i in 0..90u64 { let (u, s) = USES[i as usize % 9]; let b = Bld { seed: i * 77 + 1, y: 20.0, ..Bld::new(s, u, 4, 3, 2, Roof::Flat) }; let party = Party::new(std::slice::from_ref(&b)); let mut a = Asm::new(0, &b, &dims, &party); a.pick_lane(); a.facade(); a.upgrades(); a.levels(); a.live_in(); let before: Vec<f32> = a.items.iter().map(|q| q.yaw).collect(); a.turn_twins();
            for f in 0..a.fl.len() { let mut seen: Vec<(Vec2, bool)> = vec![]; for (q, old) in a.items.iter().zip(&before).filter(|(q, _)| q.fl == f && q.name == "clutter/crate_stack") { let (m, round) = (q.r.mid(), (q.yaw - old).abs() > 3.0); let near = seen.iter().min_by(|a, b| a.0.distance(m).total_cmp(&b.0.distance(m))); assert!(near.is_none_or(|n| n.1 != round), "{i}: twins at {m}"); seen.push((m, round)); turned += round as i32;
                let now = a.foot(q.name, q.p, q.yaw); assert!(now.lo.distance(q.r.lo) < 0.01 && now.hi.distance(q.r.hi) < 0.01, "{i}: left its place") } } }
        assert!(turned > 20, "{turned}") }
    /// Checked on the finished house: the hole of the stairwell part against the carpets as they lie.
    #[test] fn no_carpet_hangs_over_the_stairs() { let mut reg = MeshRegistry::new(); crate::proxy::fill(&mut reg); let mut seen = 0;
        for i in 0..270u64 { let (u, s) = USES[i as usize % 9]; let mut out = Out::new(&reg); assemble_info(&[Bld { seed: i * 77 + 1, y: 20.0, ..Bld::new(s, u, 3 + (i / 9 % 2) as i32, 2 + (i / 18 % 3) as i32, 3, Roof::Flat) }], &mut out); let name = |o: &WorldObject| reg.asset(o.mesh).name.as_str();
            for w in out.objs.iter().filter(|o| name(o).ends_with("/floor_stairwell")) { for o in out.objs.iter().filter(|o| name(o).contains("rug") && (o.pos.y - w.pos.y).abs() < 0.3) { seen += 1; let a = reg.asset(o.mesh); let hole = (0..=8).any(|x| (0..=8).any(|z| { let q = vec3(a.min.x + (a.max.x - a.min.x) * x as f32 / 8.0, 0.0, a.min.z + (a.max.z - a.min.z) * z as f32 / 8.0); let q = w.rot.inverse() * (o.pos + o.rot * q * o.scale - w.pos); q.x.abs() < 1.19 && q.z.abs() < 2.29 })); assert!(!hole, "{i} {u:?}: {} over the stairs", name(o)) } } }
        assert!(seen > 50, "{seen}") }
    /// Between a tall piece and a lamp post in front of it a walker who comes from above would be held.
    #[test] fn no_lamp_stands_before_a_shelf() { let mut lamps = 0; each(|a, i| for l in a.items.iter().filter(|l| l.name == "clutter/floor_lamp") { lamps += 1; for s in a.items.iter().filter(|s| s.fl == l.fl && s.solid && s.y == 0.0 && s.name != l.name && a.dims.of(s.name).1.y > 1.6) {
        let d = Quat::from_rotation_y(-s.yaw) * vec3(l.r.mid().x - s.r.mid().x, 0.0, l.r.mid().y - s.r.mid().y); let h = a.dims.of(s.name).1; assert!(d.x.abs() > h.x + 0.4 || d.z > 0.0 || -d.z > h.z + 0.9, "{i}: lamp at {} before {} at {}", l.p, s.name, s.p) } }); assert!(lamps > 40, "{lamps}") }
    /// 1.2 m from door to door. The check is the same flood as in `widen`, so it is asked whether a second pass would still remove something.
    #[test] fn the_way_through_is_wide() { let mut reg = MeshRegistry::new(); crate::proxy::fill(&mut reg); let out = Out::new(&reg); let dims = Dims::new(&out); for i in 0..180u64 { let (u, s) = USES[i as usize % 9]; let b = Bld { seed: i * 77 + 1, y: 20.0, ..Bld::new(s, u, 3, 2 + (i / 9 % 3) as i32, 2, Roof::Flat) }; let party = Party::new(std::slice::from_ref(&b)); let mut a = Asm::new(0, &b, &dims, &party); a.pick_lane(); a.facade(); a.upgrades(); a.levels(); let d = a.live_in(); a.place_loot(); a.widen(&d); let n = a.items.len(); a.widen(&d); assert_eq!(n, a.items.len(), "{i} {u:?}") } }
    #[cfg(feature = "props")]
    #[test] fn sizes_and_wall_spaces_agree_with_the_kit() { let mut reg = MeshRegistry::new(); pal_props::register(&mut reg); let mut bad = vec![]; for (hung, p) in PIECES.iter().map(|p| (false, p)).chain(HUNG.iter().map(|p| (true, p))) { let Some(i) = reg.get(p.0) else { bad.push(format!("no mesh {}", p.0)); continue }; let a = reg.asset(i); let d = a.max - a.min; if DYED.contains(&p.0) != a.lods[0].verts.iter().any(|v| v.flags & 1 != 0) && !p.0.contains("rug_") { bad.push(format!("{}: is it dyed or not?", p.0)) } if hung && ((d.x - p.1).abs() > 0.12 || (d.y - p.2).abs() > 0.12 || !a.shapes.is_empty()) || !hung && (d.x - p.1).abs().max((d.z - p.3).abs()) > 0.35 { bad.push(format!("(\"{}\", {:.2}, {:.2}, {:.2}), // was {:?}", p.0, d.x, d.y, d.z, (p.1, p.2, p.3))) } }
        for style in STYLES { for (e, part) in [(E::Wall, "wall"), (E::Win, "wall_window"), (E::Win2, "wall_window2"), (E::Door, "wall_door"), (E::Wide, "wall_wide"), (E::Party, "inner_wall")] { let hs = pal_props::kit::hangs(style, part); let (y0, y1) = band(style); for (a, b) in free(style, e, false) { let m = (a + b) * 0.5; if !hs.iter().any(|h| (h.pos.x - m).abs() + (b - a) * 0.5 <= h.w * 0.5 + 0.03 && h.pos.y - h.h * 0.5 <= y0 + 0.01 && h.pos.y + h.h * 0.5 >= y1 - 0.01 && (h.pos.z.abs() - face(style, e, true, true)).abs() < 0.002) { bad.push(format!("{style} {part}: {a:.2}..{b:.2} is not free in the kit, face {:.3}: {hs:?}", face(style, e, true, true))) } } } } assert!(bad.is_empty(), "{bad:#?}") }
}
