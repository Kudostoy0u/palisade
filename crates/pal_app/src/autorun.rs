//! Scripted play for tests and screenshots. Input goes through the same path as a real keyboard and mouse.
//!
//! One command per line, `#` starts a comment, `;` separates commands on a line. Actions use the names in pal_input::Act.
//! ```text
//! play [transport|ground|air|poi NAME]   start a match and wait for it        wait S
//! press ACT | down ACT | up ACT | hold ACT S (does not block)                 look DYAW DPITCH [S]  (degrees; + is left/up)
//! mouse DX DY [S]   moves the mouse by DX, DY counts (right, down) within S seconds, like a hand; the whole way of a real mouse, so sensitivity, aim,
//!                   scope and build speeds act on it. Does not block; several movements and any keys may overlap. At sensitivity 1: 1000 counts = 120 degrees
//!                   in menus, where the mouse is not captured: moves the cursor by DX, DY pixels at once
//! track bot N S | track off   the hand follows bot N for S seconds: 0.2 to 0.3 s late, runs past him, comes back, never perfect. Does not block
//! go X Z [S]        the hand steers towards a point on the map; walking is the script's part (`down Forward`). Blocks until 0.7 m away, fails after S (30) seconds
//! Every press, down and hold writes a line `PRESS Wall t=24.35 effect=2`: pictures until the first change that belongs to it, `effect=none` after 30.
//!                   The lines are in the log file, with --verbose on the terminal too. Judged is the state a picture is drawn from, not the picture; a refusal that only shows a sign is `none`. Summary: "presses", "fired", "hits".
//! stick X Y S [right]   left (or right) analogue stick, -1..1, +Y = forward: walking (0 0.5 3) has no key; prompts show controller labels until the next key press. Both may be held at once
//! pad BUTTON S          a button of the controller by its place (South, West, L1, Left, R3...), down for S seconds; does not block. What it does is up to the player's settings and the screen
//! face YAW PITCH | face bot N | face object                                   until COND TIMEOUT | expect COND
//! shot NAME                                                                   screen NAME (pins it) | screen auto
//! wear back|pickaxe|glider|trail NUMBER|own    puts it on as in the Locker (own: what comes with the outfit) and opens that part; for a match do it before `play`.
//! give ITEM [RARITY] [SLOT] | res N | ammo N | hp H S | god on|off | camera indoor|walls on|off            tp X Z [METRES ABOVE THE GROUND] | shelf NAME [N] (Locker) | poi NAME | spot forest|coast|snow|town|open | near MESH_PREFIX [DIST] | near rift|trampoline|blowhole|campfire|fire_barrel [DIST] [N-TH NEAREST] | locker [DIST]
//! bot N DIST ANGLE [OUTFIT] | aim N on|off (bot N looks at the player through a scope) | freeze on|off | auto on|off                     storm DIST (negative: inside it) | storm off | storm kill | storm win
//! beat [MATE]       all opponents are eliminated, the player's team wins where it stands
//! knock on|off (the rule itself) | knock N [BY] | knock strength N PERCENT | knock help N on|off (N holds the use key), N 0 = the player
//! orbit YAW PITCH DIST [UP] [AHEAD] | orbit off | view PLACE|island BEARING DIST HEIGHT [FOV] | cam EX EY EZ TX TY TZ [FOV] | hud on|off | forts | wearboard | wearfield N HP wood|brick|metal                                   outfit N | glider N|off | watch N | lineup | supply DIST | ui ACTION | party WHAT [X] (connect/social.rs) | mark | log TEXT | quit
//! angler POWER (0..1)   fishes one whole cast by himself, with the rod in hand and his face to the water; `until fish=Wait|Bite|Reel|Land|Show S` follows it. Does not block
//! ```
//! measure NAME S (does not block: draws every frame for S seconds of play, back to back, and writes NAME.csv)   ab NAME A B [ROUNDS] | cost NAME [ROUNDS [PART..]]  (see perf.rs)   geo NAME (what a frame draws: NAME.geo.csv)
//! Conditions compare a variable: `alive<=10`, `mode=glide`, `screen=Defeat`. See `value`. `upscaler=Ours|Apple|None` and `drawn_scale` are what the renderer did in the latest frame.
//! `ui level 0..3` chooses Low, Medium, High or Ultra as the page Graphics does.
use pal_input::{Act, Btn, Family, Input, PadBtn};
use crate::{cli::Start, game::Game, hand::Player, play::*};
use pal_core::{scene::Camera, *};
use pal_sim::Phase;

/// (name, what it shows, script). The final `shot` of each is written to --out.
pub const SCENARIOS: &[(&str, &str, &str)] = &[
    ("menu", "title screen with the live character", "wait 1.2; shot out"),
    ("home_duo", "home screen, two places", "home duo; wait 2.5; shot out"),
    ("home_trio", "home screen, three places", "home trio; wait 2.5; shot out"),
    ("home_squad", "home screen, four places", "home squad; wait 2.5; shot out"),
    ("home_gap", "home screen, squad with the third place left empty", "home squad 3; wait 2.5; shot out"),
    ("settings", "settings screen", "wait 0.6; screen Settings; wait 0.6; shot out"),
    ("settings_p1", "settings, graphics", "wait 0.6; screen Settings; ui page 0; wait 0.6; shot out"),
    ("settings_p2", "settings, display", "wait 0.6; screen Settings; ui page 1; wait 0.6; shot out"),
    ("settings_p3", "settings, sound", "wait 0.6; screen Settings; ui page 2; wait 0.6; shot out"),
    ("settings_p4", "settings, mouse and keyboard", "wait 0.6; screen Settings; ui page 3; wait 0.6; shot out"),
    ("settings_p5", "settings, key bindings", "wait 0.6; screen Settings; ui page 4; wait 0.6; shot out"),
    ("settings_p6", "settings, controller", "wait 0.6; screen Settings; ui page 5; wait 0.6; shot out"),
    ("settings_p7", "settings, building", "wait 0.6; screen Settings; ui page 6; wait 0.6; shot out"),
    ("settings_p8", "settings, interface", "wait 0.6; screen Settings; ui page 7; wait 0.6; shot out"),
    ("settings_p9", "settings, accessibility", "wait 0.6; screen Settings; ui page 8; wait 0.6; shot out"),
    ("settings_p10", "settings, match", "wait 0.6; screen Settings; ui page 9; wait 0.6; shot out"),
    ("settings_listen", "waiting for a new key", "wait 0.6; screen Settings; ui page 4; ui listen 1004; wait 0.6; shot out"),
    ("settings_taken", "a key that something else uses", "wait 0.6; screen Settings; ui page 4; ui listen 1004; wait 0.1; ui key KeyF; wait 0.6; shot out"),
    ("settings_pause", "graphics page over a paused match", "play ground; wait 1.5; screen Paused; ui settings; ui page 0; wait 0.6; shot out"),
    ("loading", "loading screen", "wait 0.3; screen Loading; wait 1.0; shot out"),
    ("courier", "aboard the Courier over the island", "play transport; until phase=transport 40; wait 9; look 25 -8; wait 0.4; shot out"),
    ("skydive", "freefall over the island", "play air; hold Forward 5; look 0 -22; wait 1.6; shot out"),
    ("glide", "under the glider", "play air; look 0 -55; hold Forward 30; until mode=glide 30; look 0 38; wait 1.6; shot out"),
    ("land", "just after landing", "play air; look 0 -70; hold Forward 40; until mode=ground 40; look 0 62; wait 0.6; shot out"),
    ("town", "street in a named place", "play ground; freeze on; spot town; wait 0.8; shot out"),
    ("interior", "inside a house", "play ground; freeze on; spot interior; wait 0.8; shot out"),
    ("forest", "among trees", "play ground; freeze on; spot forest; wait 0.8; shot out"),
    ("coast", "shoreline", "play ground; freeze on; spot coast; wait 0.8; shot out"),
    ("snow", "snow biome", "play ground; freeze on; spot snow; wait 0.8; shot out"),
    ("loot", "salvage locker and floor loot", "play ground; freeze on; locker 2.2; wait 0.6; hold Use 1.2; wait 2.0; look 0 -8; wait 0.2; shot out"),
    ("harvest", "chopping a tree", "play ground; freeze on; near nature/oak 1.9; wait 0.4; press Pickaxe; hold Fire 1.55; wait 1.5; shot out"),
    ("fight", "gunfight with muzzle flash and damage numbers", "play ground; freeze on; spot open; give AssaultRifle Epic 1; ammo 300; press Slot1; wait 1.0; bot 1 11 4 3; bot 2 24 -9 5; face bot 1; wait 0.3; hold Ads 3; wait 0.35; hold Fire 0.5; wait 0.42; shot out"),
    ("build", "building in three materials", "play ground; freeze on; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 0.4; press Ramp; hold Fire 0.1; hold Forward 1.0; wait 1.0; press Material; wait 0.1; look 88 0; press Wall; hold Fire 0.1; wait 0.4; press Material; wait 0.1; look 88 0; press Wall; hold Fire 0.1; wait 0.4; look -60 -6; press Floor; wait 0.5; orbit 40 -16 13; wait 0.3; shot out"),
    ("edit", "editing a wall", "play ground; freeze on; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 1.2; press Edit; wait 0.3; hold Fire 0.15; wait 0.5; shot out"),
    ("squall", "storm wall close by", "play ground; freeze on; spot open; storm 45; wait 1.5; shot out"),
    ("supply", "supply drop under its parachute", "play ground; freeze on; spot open; supply 22; wait 1.0; shot out"),
    ("map", "full map", "play ground; freeze on; spot town; wait 0.5; press Map; wait 0.8; shot out"),
    ("inventory", "inventory screen", "play ground; freeze on; spot town; give AssaultRifle Rare 1; give PumpShotgun Epic 2; give Medkit Uncommon 3; give ShieldSmall Uncommon 4; give Sniper Legendary 5; res 240; ammo 90; wait 0.5; press Inventory; wait 0.8; shot out"),
    ("scope", "sniper scope", "play ground; freeze on; spot open; give Sniper Legendary 1; ammo 30; press Slot1; wait 1.2; bot 1 70 0 2; face bot 1; hold Ads 4; wait 0.8; shot out"),
    ("lineup", "every finished outfit holding a weapon", "play ground; freeze on; spot open; lineup; wait 1.2; shot out"),
    ("paused", "pause menu", "play ground; freeze on; spot town; wait 0.6; press Menu; wait 0.6; shot out"),
    ("defeat", "defeat screen", "play ground; spot town; freeze on; wait 0.5; storm kill; until screen=Defeat 20; wait 1.2; shot out"),
    ("victory", "victory screen", "play ground; spot open; freeze on; god on; wait 0.5; storm win; until screen=Victory 20; wait 1.2; shot out"),
    ("world_zenith", "approach to Zenith Station", "play ground; freeze on; hud off; storm off; view Zenith_Station 150 62 9; wait 1.0; shot out"),
    ("world_emberside", "approach to Emberside", "play ground; freeze on; hud off; storm off; view Emberside 200 48 2.2; wait 1.0; shot out"),
    ("world_quillhaven", "approach to Quillhaven", "play ground; freeze on; hud off; storm off; view Quillhaven 240 55 4; wait 1.0; shot out"),
    ("world_meridian", "approach to Meridian Array", "play ground; freeze on; hud off; storm off; view Meridian_Array 250 60 3; wait 1.0; shot out"),
    ("world_gritstone", "approach to Gritstone Cut", "play ground; freeze on; hud off; storm off; view Gritstone_Cut 180 58 10; wait 1.0; shot out"),
    ("world_sluicegate", "approach to Sluicegate", "play ground; freeze on; hud off; storm off; view Sluicegate 30 55 5; wait 1.0; shot out"),
    ("world_lanternmouth", "approach to Lanternmouth", "play ground; freeze on; hud off; storm off; view Lanternmouth 300 52 2.2; wait 1.0; shot out"),
    ("world_carillon", "approach to Carillon", "play ground; freeze on; hud off; storm off; view Carillon 180 55 2.2; wait 1.0; shot out"),
    ("world_kerfwood", "approach to Kerfwood", "play ground; freeze on; hud off; storm off; view Kerfwood 60 46 2.2; wait 1.0; shot out"),
    ("world_stiltmere", "approach to Stiltmere", "play ground; freeze on; hud off; storm off; view Stiltmere 300 55 3; wait 1.0; shot out"),
    ("world_copperleaf", "approach to Copperleaf", "play ground; freeze on; hud off; storm off; view Copperleaf 20 55 2.2; wait 1.0; shot out"),
    ("world_ballast", "approach to Port Ballast", "play ground; freeze on; hud off; storm off; view Port_Ballast 160 58 8; wait 1.0; shot out"),
    ("drop_courier", "the Courier with the island below", "play transport; until phase=transport 40; hud off; wait 10; orbit 40 -30 46 4; wait 0.6; shot out"),
    ("drop_island", "the whole island from the air", "play ground; freeze on; hud off; storm off; view island 200 1150 620 46; wait 1.0; shot out"),
    ("drop_freefall", "freefall towards the middle of the island", "play air; storm off; face centre -28; hold Forward 5; wait 1.8; shot out"),
    ("drop_glider", "under the glider, land ahead", "play air; storm off; face centre -60; hold Forward 30; until mode=glide 30; face centre -16; wait 1.6; shot out"),
    ("combat_rifle", "aimed rifle fire at 11 m", "play ground; freeze on; spot open; give AssaultRifle Epic 1; ammo 300; press Slot1; wait 1.0; bot 1 11 4 3; bot 2 24 -9 5; face bot 1; wait 0.3; hold Ads 3; wait 0.35; hold Fire 0.5; wait 0.42; shot out"),
    ("combat_buildfight", "two forts trading fire", "play ground; freeze on; spot open; give AssaultRifle Epic 1; ammo 300; forts; press Slot1; wait 0.9; face bot 1; hold Fire 1.2; wait 0.35; orbit 68 -13 21 2.5 10; wait 0.1; shot out"),
    ("combat_wall_outside", "the squall wall seen from safe ground 160 m away", "play ground; freeze on; spot open; storm 160; wait 2.0; shot out"),
    ("combat_wall_inside", "caught in the squall, looking back to safety", "play ground; freeze on; god on; spot open; storm -45; wait 2.0; shot out"),
    ("build_three", "one of each material", "play ground; freeze on; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 0.4; press Ramp; hold Fire 0.1; hold Forward 1.0; wait 1.0; press Material; wait 0.1; look 88 0; press Wall; hold Fire 0.1; wait 0.4; press Material; wait 0.1; look 88 0; press Wall; hold Fire 0.1; wait 0.4; look -60 -6; press Floor; wait 0.5; orbit 40 -16 13; wait 0.3; shot out"),
    ("build_hologram", "placing a wall from the shoulder", "play ground; freeze on; spot open; res 500; press Wall; wait 0.6; shot out"),
    ("build_edit", "cutting a door", "play ground; freeze on; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 1.2; press Edit; wait 0.3; hold Fire 0.15; wait 0.5; shot out"),
    ("build_forts", "finished and damaged pieces, no HUD", "play ground; freeze on; hud off; spot open; forts; wait 0.6; orbit 52 -18 27 3 10; wait 0.3; shot out"),
    ("build_wear", "wood, brick and metal walls: whole, worn, nearly gone", "play ground; freeze on; hud off; spot open; wearboard; wait 0.8; orbit 14 -4 21 6 17.5; wait 0.3; shot out"),
    ("build_wear_back", "the same nine walls from the other side", "play ground; freeze on; hud off; spot open; wearboard; wait 0.8; orbit 164 -4 21 6 17.5; wait 0.3; shot out"),
    ("wallbreak", "a rocket takes a house wall out", "play ground; freeze on; god on; spot town; near kit/brick/wall 9; give Launcher Epic 1; ammo 30; press Slot1; wait 1.0; hold Fire 0.1; wait 0.62; shot out"),
    ("collapse", "a fort loses its base and comes down", "play ground; freeze on; god on; spot open; forts; give Launcher Epic 1; ammo 30; press Slot1; wait 0.9; face bot 1; look 0 -10; hold Fire 6; wait 5.2; orbit 60 -12 20 2.5 10; wait 0.2; shot out"),
    ("room_a", "furnished room, first building", "play ground; freeze on; spot interior 0; wait 0.8; shot out"),
    ("room_b", "furnished room, second building", "play ground; freeze on; spot interior 1; wait 0.8; shot out"),
    ("room_c", "furnished room, third building", "play ground; freeze on; spot interior 2; wait 0.8; shot out"),
    ("room_loot", "an opened locker indoors", "play ground; freeze on; locker 2.2; wait 0.6; hold Use 1.2; wait 2.0; look 0 -8; wait 0.2; shot out"),
    ("backs", "every finished outfit from behind", "play ground; freeze on; hud off; spot open; lineup; orbit 180 -4 5.4 1; wait 1.2; shot out"),
    ("sandbox_food", "a windfall apple in reach, with its prompt", "play ground; freeze on; storm off; hp 55 40; food apple 1.5; wait 0.8; shot out"),
    ("sandbox_eat", "halfway through eating it", "play ground; freeze on; storm off; hp 55 40; food apple 1.5; wait 0.6; press Use; wait 0.5; shot out"),
    ("sandbox_pump", "a fuel pump, holed and about to blow", "play ground; freeze on; storm off; god on; give AssaultRifle Epic 1; ammo 300; press Slot1; pump 13; wait 0.9; hold Fire 0.6; wait 1.6; shot out"),
    ("sandbox_blast", "the fuel stop goes up", "play ground; freeze on; storm off; god on; give AssaultRifle Epic 1; ammo 300; press Slot1; pump 13; wait 0.9; hold Fire 0.6; wait 3.1; shot out"),
    ("sandbox_fire", "burning ground after the blast", "play ground; freeze on; storm off; god on; give AssaultRifle Epic 1; ammo 300; press Slot1; pump 13; wait 0.9; hold Fire 0.6; wait 5.6; shot out"),
    ("car_truck", "a parked truck with its prompt", "play ground; freeze on; storm off; spot open; car truck here; wait 1; shot out"),
    ("car_buggy", "a parked buggy with its prompt", "play ground; freeze on; storm off; spot open; car buggy here; wait 1; shot out"),
    ("car_truck_drive", "at the wheel of the truck", "play ground; freeze on; storm off; spot open; tp 100 25; face -155; car truck here; wait 1; press Use; wait 1; hold Forward 3; wait 2.6; shot out"),
    ("car_buggy_drive", "at the wheel of the buggy", "play ground; freeze on; storm off; spot open; tp 100 25; face -155; car buggy here; wait 1; press Use; wait 1; hold Forward 3; wait 2.6; shot out"),
    ("car_skiff_drive", "at the tiller of a skiff that lay at a dock", "play ground; freeze on; storm off; spot open; car skiff; wait 1; press Use; wait 1; hold Forward 3; wait 2.6; shot out"),
    ("car_truck_side", "the driver of the truck from the left", "play ground; freeze on; storm off; spot open; car truck here; wait 1; press Use; wait 1.2; orbit -90 -4 4.2; wait 0.2; shot out"),
    ("car_truck_front", "the driver of the truck from the front left", "play ground; freeze on; storm off; spot open; car truck here; wait 1; press Use; wait 1.2; orbit -145 -8 5; wait 0.2; shot out"),
    ("car_buggy_side", "the driver of the buggy from the left", "play ground; freeze on; storm off; spot open; car buggy here; wait 1; press Use; wait 1.2; orbit -90 -4 4.2; wait 0.2; shot out"),
    ("car_buggy_front", "the driver of the buggy from the front left", "play ground; freeze on; storm off; spot open; car buggy here; wait 1; press Use; wait 1.2; orbit -145 -8 5; wait 0.2; shot out"),
    ("car_buggy_out", "beside the buggy after the drive", "play ground; freeze on; storm off; spot open; car buggy here; wait 1; press Use; wait 1; hold Forward 1; wait 2; hold Jump 2; wait 2.2; press Use; wait 0.9; shot out"),
    ("strength_bar", "a damaged wood wall with its strength bar", "play ground; freeze on; storm off; spot open; res 500; press Wall; wait 0.2; hold Fire 0.1; wait 3; press Pickaxe; piece 1.5; wait 0.6; hold Fire 1.2; wait 1.35; shot out"),
    ("strength_refused", "a wall refused for want of material, with the reason", "play ground; freeze on; storm off; spot open; res 0; press Wall; wait 0.6; press Fire; wait 0.12; shot out"),
    ("search_fridge", "a fridge in reach, with its prompt", "play ground; freeze on; storm off; search fridge 1.4; wait 0.8; shot out"),
    ("search_open", "the same fridge searched and open", "play ground; freeze on; storm off; search fridge 1.4; wait 0.6; hold Use 4; wait 4.2; shot out"),
    ("swim_tread", "treading water, seen from behind", "play ground; freeze on; storm off; god on; swim 4; wait 2.5; shot out"),
    ("swim_stroke", "swimming towards the land", "play ground; freeze on; storm off; god on; swim 4; wait 1; hold Forward 3; wait 2.2; shot out"),
    ("door_closed", "a closed door in reach, with its prompt", "play ground; freeze on; storm off; tp 42.5 -74; door 1.9; wait 0.8; shot out"),
    ("door_inside", "the closed door from inside the shop", "play ground; freeze on; storm off; tp 42.5 -74; door -1.9; wait 0.8; shot out"),
    ("line_wait", "at the post of a cargo line, with its prompt", "play ground; freeze on; storm off; god on; line 0; wait 0.8; shot out"),
    ("line_ride", "riding a cargo line", "play ground; freeze on; storm off; god on; line 0; wait 0.6; press Use; wait 2.5; shot out"),
    ("door_half", "the door swinging open", "play ground; freeze on; storm off; tp 42.5 -74; door 1.9; wait 0.6; press Use; wait 0.22; shot out"),
    ("door_open", "the open door", "play ground; freeze on; storm off; tp 42.5 -74; door 1.9; wait 0.6; press Use; wait 1.6; shot out"),
    ("door_chopped", "an open door hit with the pickaxe: one leaf, not two", "play ground; freeze on; storm off; tp 42.5 -74; door 1.9; wait 0.6; press Use; wait 1.4; press Pickaxe; hold Fire 0.7; wait 0.55; shot out"),
    ("sandbox_brine", "the Glasswort brine works", "play ground; freeze on; storm off; brine 13; wait 0.8; shot out"),
];

const MENUS: &[&str] = &["menu", "settings", "loading", "paused", "map", "inventory", "defeat", "victory"];
/// Scenarios named by a comma list of names and groups. Groups: world, drop, combat, builds, rooms, menus, all.
pub fn select(spec: &str) -> Result<Vec<&'static (&'static str, &'static str, &'static str)>, String> {
    let mut v = vec![]; let exact = |w: &str| SCENARIOS.iter().any(|x| x.0 == w);
    for w in spec.split(',').filter(|w| !w.is_empty()) {
        let hits: Vec<_> = SCENARIOS.iter().filter(|s| if exact(w) { s.0 == w } else { match w { "all" => true, "menus" => MENUS.contains(&s.0), _ => s.0.strip_prefix(w.trim_end_matches('s')).is_some_and(|r| r.starts_with('_')) } }).collect();
        if hits.is_empty() { return Err(format!("unknown scenario '{w}'; try --headless-shot list")) } for h in hits { if !v.iter().any(|x: &&(&str, &str, &str)| x.0 == h.0) { v.push(h) } }
    }
    if v.is_empty() { Err("no scenario given".into()) } else { Ok(v) }
}
pub struct Runner { player: Player, sticks: [(Vec2, f32); 2], pad: Vec<(PadBtn, f32)>, cmds: Vec<(usize, Vec<String>)>, pc: usize, wait: f32, until: Option<(String, f32)>, turn: Option<(Vec2, f32)>, holds: Vec<(Act, f32)>, taps: Vec<Act>, orbit: Option<(f32, f32, f32, Vec3)>, view: Option<Camera>, gate: Option<crate::gate::GateCam>, mark: Vec3, t: f32, pub shot: Option<String>, /// name, next picture, pictures left
    film: Option<(String, u32, u32)>, angler: Option<crate::angler::Angler>, /// name and seconds left
    pub measure: Option<(String, f32)>, /// `blind on` / `blind off`: with `--film` nothing is drawn between pictures, the match runs as always.
    /// Switch it off two seconds before `film`: shadows and the history of the picture need them.
    pub blind: bool, pub job: Option<crate::perf::Job>, pub geo: Option<String>, pub failures: Vec<String>, pub done: bool, pub shots: Vec<String>, checks: u32 }
impl Runner {
    pub fn new(src: &str) -> Runner {
        let cmds = src.lines().enumerate().flat_map(|(n, l)| l.split('#').next().unwrap_or("").split(';').map(move |c| (n + 1, c.split_whitespace().map(String::from).collect::<Vec<_>>())).collect::<Vec<_>>()).filter(|c| !c.1.is_empty()).collect();
        Runner { player: Player::default(), sticks: [(Vec2::ZERO, 0.0); 2], pad: vec![], cmds, pc: 0, wait: 0.0, until: None, turn: None, holds: vec![], taps: vec![], orbit: None, view: None, gate: None, mark: Vec3::ZERO, t: 0.0, shot: None, film: None, angler: None, measure: None, blind: false, job: None, geo: None, failures: vec![], done: false, shots: vec![], checks: 0 }
    }
    pub fn needs_renderer(&self) -> bool { self.cmds.iter().any(|c| matches!(c.1[0].as_str(), "shot" | "film" | "measure" | "ab" | "cost" | "geo")) }
    pub fn summary(&self) -> String { format!("{{\"commands\":{},\"checks\":{},\"failures\":[{}],\"shots\":[{}],\"seconds\":{:.2},{}}}", self.cmds.len(), self.checks, self.failures.iter().map(|f| format!("\"{}\"", crate::log::esc(f))).collect::<Vec<_>>().join(","), self.shots.iter().map(|f| format!("\"{}\"", crate::log::esc(f))).collect::<Vec<_>>().join(","), self.t, self.player.json()) }
    fn fail(&mut self, line: usize, m: String) { let s = format!("line {line}: {m}"); crate::error!("script", "{s}"); self.failures.push(s) }

    /// The name of the next picture while `film NAME SECONDS` runs (60 a second); the script goes on meanwhile.
    pub fn film_next(&mut self) -> Option<String> { let f = self.film.as_mut()?; let n = format!("{}_{:04}", f.0, f.1); f.1 += 1; f.2 = f.2.saturating_sub(1); if f.2 == 0 { self.film = None } Some(n) }

    /// Call before `Game::frame`. Runs commands until one needs time to pass.
    pub fn step(&mut self, g: &mut Game, input: &mut Input, dt: f32) { self.player.see(g, dt); self.advance(g, input, dt); self.player.steer(g, input, dt) }
    fn advance(&mut self, g: &mut Game, input: &mut Input, dt: f32) {
        if self.angler.as_mut().is_some_and(|a| !a.step(g, input)) { self.angler = None }
        self.t += dt; if let Some(m) = &mut self.measure { m.1 -= dt; if m.1 <= 0.0 { self.measure = None } } for a in self.taps.drain(..) { input.release(a) }
        if self.sticks.iter().any(|s| s.1 > 0.0) {
            for s in &mut self.sticks { s.1 -= dt; if s.1 <= 0.0 { *s = (Vec2::ZERO, 0.0) } }
            input.sticks(self.sticks[0].0, self.sticks[1].0, Family::Letters)
        }
        self.pad.retain_mut(|h| { h.1 -= dt; if h.1 <= 0.0 { input.button(Btn::Pad(h.0), false); false } else { true } });
        self.holds.retain_mut(|h| { h.1 -= dt; if h.1 <= 0.0 { input.release(h.0); false } else { true } });
        if let Some((rate, left)) = &mut self.turn { let k = dt.min(*left); if let Some(m) = &mut g.m { m.yaw += rate.x * k; m.pitch = (m.pitch + rate.y * k).clamp(-1.5, 1.5) } *left -= dt; if *left <= 0.0 { self.turn = None } }
        match self.player.arrived(g, dt) { Some(Ok(false)) => return, Some(Err(e)) => { let l = self.line(); self.fail(l, format!("go: {e}")) } _ => {} }
        if let Some((c, left)) = &mut self.until { *left -= dt; let (c, left) = (c.clone(), *left); match test(g, &c, self.mark) { Ok(true) => self.until = None, Ok(false) if left > 0.0 => return, Ok(false) => { let l = self.line(); self.fail(l, format!("timed out waiting for {c}; is {}", describe(g, &c, self.mark))); self.until = None } Err(e) => { let l = self.line(); self.fail(l, e); self.until = None } } }
        self.wait -= dt; if self.wait > 1e-4 { self.aim_camera(g); return }
        while self.wait <= 1e-4 && self.until.is_none() && !self.player.going() && self.shot.is_none() && self.job.is_none() && self.geo.is_none() {
            let Some((line, c)) = self.cmds.get(self.pc).cloned() else { self.done = true; break }; self.pc += 1; self.wait = 0.0;
            if let Err(e) = self.exec(g, input, &c) { self.fail(line, format!("{}: {e}", c.join(" "))) }
            if self.done { break }
        }
        self.aim_camera(g);
    }
    fn line(&self) -> usize { self.cmds.get(self.pc.saturating_sub(1)).map_or(0, |c| c.0) }
    fn aim_camera(&self, g: &mut Game) {
        g.cam_override = self.gate.and_then(|c| c.camera(g)).or(self.view).or_else(|| { let (yaw, pitch, dist, off) = self.orbit?; let m = g.m.as_ref()?; let c = m.pose(0).vis + off; let d = math::look_dir(yaw, pitch); let free = m.sim.phys.raycast(c, -d, dist, |o| matches!(o, phys::Owner::Piece(_))).map_or(dist, |h| (h.t - 0.3).max(1.0)); Some(Camera { pos: c - d * free, rot: math::look_rot(yaw, pitch), fov_y: 0.85, near: 0.08 }) });
    }
    fn exec(&mut self, g: &mut Game, input: &mut Input, c: &[String]) -> Result<(), String> {
        let a = Args(c);
        match a.s(0) {
            "wait" => self.wait = a.num(1)?, "log" => crate::info!("script", "{}", c[1..].join(" ")), "quit" => self.done = true,
            "mouse" if g.screen != Screen::Playing => input.mouse += vec2(a.num(1)?, a.num(2)?),
            // a press of the left button at X Y, in pixels of the picture
            "click" if g.screen != Screen::Playing => { input.mouse = vec2(a.num(1)?, a.num(2)?); input.ui_clicked = true }
            "mouse" | "track" | "go" => self.player.command(g, &a)?,
            "press" => { let k = a.act(1)?; self.player.press(g, k, self.t); input.press(k); self.taps.push(k) } "down" => { let k = a.act(1)?; self.player.press(g, k, self.t); input.press(k) } "up" => input.release(a.act(1)?),
            "hold" => { let (k, t) = (a.act(1)?, a.num(2)?); self.player.press(g, k, self.t); input.press(k); self.holds.retain(|h| h.0 != k); self.holds.push((k, t)) }
            "stick" => self.sticks[(a.s(4) == "right") as usize] = (vec2(a.num(1)?, a.num(2)?).clamp_length_max(1.0), a.num(3)?),
            "pad" => {
                let (Some(Btn::Pad(b)), t) = (Btn::parse_pad(a.s(1)), a.num(2)?) else { return Err("unknown controller button (South, East, West, North, L1, R1, L2, R2, L3, R3, Up, Down, Left, Right, Menu, View)".into()) };
                input.pad_button(b, true, std::time::Instant::now(), Family::Letters); self.pad.retain(|h| h.0 != b); self.pad.push((b, t))
            }
            "look" => { let d = vec2(a.num(1)?.to_radians(), a.num(2)?.to_radians()); let t = a.opt(3, 0.0)?; let m = g.m.as_mut().ok_or("needs a running match")?; if t > 0.0 { self.turn = Some((d / t, t)) } else { m.yaw += d.x; m.pitch = (m.pitch + d.y).clamp(-1.5, 1.5) } }
            "until" => { let t = a.opt(2, 30.0)?; test(g, a.s(1), self.mark)?; self.until = Some((a.s(1).into(), t)) }
            "expect" => { self.checks += 1; if !test(g, a.s(1), self.mark)? { return Err(format!("is {}", describe(g, a.s(1), self.mark))) } }
            "angler" => self.angler = Some(crate::angler::Angler::new(a.num(1)?)),
            "mark" => self.mark = g.m.as_ref().ok_or("needs a running match")?.me().mv.pos,
            "orbit" => self.orbit = if a.s(1) == "off" { None } else { let y = g.m.as_ref().map_or(0.0, |m| m.yaw); Some((y + a.num(1)?.to_radians(), a.num(2)?.to_radians(), a.num(3)?, Vec3::Y * a.opt(4, 1.2)? + math::yaw_dir(y) * a.opt(5, 0.0)?)) },
            "cam" => {
                let (e, t) = (vec3(a.num(1)?, a.num(2)?, a.num(3)?), vec3(a.num(4)?, a.num(5)?, a.num(6)?)); let d = (t - e).try_normalize().ok_or("cam: eye and target are the same point")?; let (y, x) = pal_core::math::dir_to_yaw_pitch(d);
                self.view = Some(Camera { pos: e, rot: pal_core::math::look_rot(y, x), fov_y: a.opt(7, 55.0)?.clamp(5.0, 120.0).to_radians(), near: 0.08 }) }
            "view" => self.view = if a.s(1) == "off" { None } else { Some(crate::cheats::viewpoint(g.m.as_ref().ok_or("needs a running match")?, &a)?) }, "hud" => g.no_hud = !a.on(1),
            "party" => g.social.script(a.s(1), a.s(2))?,
            "gate" | "gatecam" | "gateface" => crate::gate::run(g, &a, &mut self.gate)?,
            "reel" => {
                use winit::keyboard::KeyCode as K;
                let k=match a.s(1){
                    "library"=>K::KeyR,"up"=>K::ArrowUp,"down"=>K::ArrowDown,"watch"=>K::Enter,
                    "camera"=>K::KeyC,"hide"=>K::KeyH,"pause"=>K::Space,"back"=>K::ArrowLeft,
                    "forward"=>K::ArrowRight,"exit"=>K::Escape,_=>return Err("unknown reel command".into())
                };
                if !g.reel_key(k,false,input){return Err("replay control unavailable".into())}
                g.poll_start(true,input);
                if a.s(1)=="watch" && g.m.as_ref().is_none_or(|m|m.playback.is_none()){return Err("no recording loaded".into())}
            }
            "shot" => self.shot = Some(a.s(1).into()),
            "blind" => self.blind = a.s(1) == "on",
            "film" => { if !g.opts.film { return Err("needs the option --film".into()) } self.film = Some((a.s(1).into(), 0, (a.num(2)?.max(0.0) * 60.0).round() as u32)).filter(|f| f.2 > 0) } "measure" => self.measure = Some((a.s(1).into(), a.num(2)?)),
            "geo" => self.geo = Some(a.s(1).into()),
            "ab" => self.job = Some(crate::perf::Job { name: a.s(1).into(), pairs: vec![("nothing".into(), a.num(2)? as u32, a.num(2)? as u32), (format!("{}->{}", a.s(2), a.s(3)), a.num(2)? as u32, a.num(3)? as u32)], rounds: a.opt(4, 8.0)? as usize }),
            "cost" => self.job = Some(crate::perf::Job { name: a.s(1).into(), pairs: std::iter::once(("nothing".to_string(), 0, 0)).chain(crate::gfx::PARTS.iter().enumerate().filter(|(_, p)| a.0.len() < 4 || a.0[3..].iter().any(|w| w == *p)).map(|(i, p)| (p.to_string(), 0, 1u32 << i))).collect(), rounds: a.opt(2, 4.0)? as usize }),
            "ui" => { let u = match a.s(1) { "play" => UiAction::Play, "menu" => UiAction::QuitToMenu, "resume" => UiAction::Resume, "back" => UiAction::Back, "settings" => UiAction::OpenSettings, "outfit" => UiAction::NextOutfit(1), "page" => UiAction::Opt(OptAction::Page(a.num(2)? as u8)), "step" => UiAction::Opt(OptAction::Step(a.num(2)? as u16, a.num(3)? as i8)), "listen" => UiAction::Opt(OptAction::Listen(a.num(2)? as u16, 0)), "answer" => UiAction::Opt(OptAction::Answer(a.num(2)? as u8)), "level" => UiAction::Opt(OptAction::Choose(0, a.num(2)? as u8)), "key" => { let b = pal_input::Btn::key(a.s(2)).ok_or("unknown key")?; input.button(b, true); input.button(b, false); return Ok(()) } "quit" => UiAction::Quit, "drop" => UiAction::DropSlot(a.num(2)? as u8), "swap" => UiAction::SwapSlots(a.num(2)? as u8, a.num(3)? as u8), o => return Err(format!("unknown ui action '{o}'")) }; g.ui_action(u, input); if a.s(1) == "play" { g.poll_start(true, input) } }
            "play" => {
                g.opts.start = match a.s(1) { "" | "transport" => Start::Transport, "ground" => Start::Ground, "air" => Start::Air, "poi" => Start::Poi(c[2..].join(" ")), o => return Err(format!("unknown start '{o}'")) };
                g.start_match(input); g.poll_start(true, input); if g.m.is_none() { return Err(g.error.clone().unwrap_or("match did not start".into())) }
            }
            "screen" => if a.s(1) == "auto" { g.pinned = false } else {
                const ALL: [Screen; 9] = [Screen::Menu, Screen::Settings, Screen::Loading, Screen::Playing, Screen::Paused, Screen::Map, Screen::Inventory, Screen::Defeat, Screen::Victory];
                g.pinned = true; let k = ALL.into_iter().find(|x| format!("{x:?}").eq_ignore_ascii_case(a.s(1))).ok_or("unknown screen")?; g.go(k, input) }
            "guide" => g.guide.rehearse(a.on(1)),
            "note" => g.ui.note = Some(pal_ui::Note::after_crash(&c[1..].join(" "))),
            "home" => {
                g.cfg.mode = MatchMode::parse(a.s(1)).ok_or("unknown mode (solo, duo, trio, squad, each also with .nobuild)")?;
                g.cfg.fill = std::array::from_fn(|i| if c[2..].iter().any(|n| n.parse() == Ok(i + 2)) { Fill::Empty } else { Fill::Bot });
            }
            "menugesture" => { let n = a.s(1); if !g.lobby.gesture(n) { return Err(format!("unknown gesture '{n}' (shift_weight, look_round, check_tool, straighten, react)")) } }
            "outlook" => { let (eye, yaw) = (vec3(a.num(1)?, a.num(2)?, a.num(3)?), a.num(4)?); if let Some(hall) = &mut g.hall { hall.try_place(eye, yaw) } }
            "friends" => g.front.rehearse(a.s(1)),
            "backdrop" => g.front.backdrop = Some(a.num(1)? as u8),
            // for pictures of the shop; from then on this profile is never written to disk
            "chits" => g.ending.profile_mut().stage_chits(a.num(1)? as u32),
            "page" => { let Some(page) = LobbyPage::ALL.into_iter().find(|p| p.title().to_lowercase().ends_with(a.s(1))) else { return Err("unknown page (play, locker, shop, quests, profile)".into()) }; g.front.act(&mut g.cfg, LobbyAct::Page(page)); }
            // the page Play with the choice of a mode open
            "modes" => {
                g.front.act(&mut g.cfg, LobbyAct::Page(LobbyPage::Play));
                g.ui.open_modes();
            }
            // `shelf pickaxe 3`: opens the Locker at this shelf and wears the fourth thing on it; without a number it only opens
            "shelf" => {
                let Some(part) = LockerPart::ALL.into_iter().find(|part| part.title().eq_ignore_ascii_case(a.s(1))) else { return Err("unknown shelf (outfit, back, pickaxe, glider, trail, gestures, backdrop)".into()) };
                g.front.act(&mut g.cfg, LobbyAct::Page(LobbyPage::Locker)); g.front.act(&mut g.cfg, LobbyAct::Locker(LockerAct::Part(part)));
                if c.len() > 2 { let n = a.num(2)? as u8; g.front.act(&mut g.cfg, LobbyAct::Locker(if part == LockerPart::Backdrop { LockerAct::Backdrop(n) } else { LockerAct::Choose(part, n) })); }
            }
            "wear" => { let number = if a.s(2) == "own" { None } else { Some(a.num(2)? as u8) }; if !crate::connect::lobby::locker::put_on(&mut g.cfg, a.s(1), number) { return Err("wear back|pickaxe|glider|trail NUMBER|own".into()) } }
            "outfit" => { g.cfg.outfit = a.num(1)? as u8 % pal_character::OUTFITS_READY as u8; if let Some(m) = &mut g.m { m.sim.actors[0].outfit = g.cfg.outfit } }
            "watch" => { let n = a.num(1)? as usize; let m = g.m.as_mut().ok_or("needs a running match")?; if n >= m.sim.actors.len() { return Err("no such actor".into()) } m.set_view(n as ActorId) }
            "glider" => g.stage.try_glider = if a.s(1) == "off" { None } else { Some(a.num(1)? as u8) },
            "lineup" => { let y = g.m.as_ref().ok_or("needs a running match")?.yaw; crate::cheats::run(g, &a)?; self.orbit = Some((y, -0.06, 8.6, Vec3::Y)) }
            _ => crate::cheats::run(g, &a)?,
        }
        Ok(())
    }
}
/// Positional arguments of one command.
pub struct Args<'a>(pub &'a [String]);
impl<'a> Args<'a> {
    pub fn s(&self, i: usize) -> &'a str { self.0.get(i).map(|s| s.as_str()).unwrap_or("") }
    pub fn num(&self, i: usize) -> Result<f32, String> { self.s(i).parse::<f32>().ok().filter(|v| v.is_finite()).ok_or(format!("argument {i} '{}' is not a number", self.s(i))) }
    pub fn opt(&self, i: usize, d: f32) -> Result<f32, String> { if self.s(i).is_empty() { Ok(d) } else { self.num(i) } }
    pub fn act(&self, i: usize) -> Result<Act, String> { Act::parse(self.s(i)).ok_or(format!("unknown action '{}'", self.s(i))) }
    pub fn on(&self, i: usize) -> bool { self.s(i) != "off" }
}
enum Val { N(f32), S(String) }
/// Everything a script can check.
fn value(g: &Game, name: &str, mark: Vec3) -> Option<Val> {
    use Val::*; if name == "screen" { return Some(S(format!("{:?}", g.screen))) } if let Some(n) = g.social.value(name).filter(|_| name != "mode" || g.screen == Screen::Menu) { return Some(N(n)) } if name == "matches" { return Some(N(g.matches_played as f32)) } if name == "memory" { return Some(N(crate::threads::rss_mb())) }
    if name == "upscaler" { return Some(S(g.drawn.map_or("None", |d| if d.apple_upscaler { "Apple" } else { "Ours" }).into())) } if name == "drawn_scale" { return Some(N(g.drawn.map_or(0.0, |d| d.scale))) }
    let m = g.m.as_ref()?; let a = m.me(); let flag = |b: bool| N(b as u32 as f32); let ph = |p: Phase| format!("{p:?}");
    Some(match name {
        "lesson" => S(g.guide.showing().map_or("None".into(), |l| format!("{l:?}"))), "phase" => S(ph(m.sim.phase)), "mode" => S(format!("{:?}", a.mv.mode)), "held" => S(a.held().map_or("Nothing".into(), |k| format!("{k:?}"))), "action" => S(format!("{:?}", a.action.kind)), "piece" => S(a.build_piece.map_or("None".into(), |p| format!("{p:?}"))),
        "gesture" => S(a.gesture.now.map_or("None".into(), |p| p.pose.emote.def().id.into())),
        // on a server: the newest tick that this program has heard of, the same moment in every program of that match
        "server" => N(m.net.as_ref()?.client.heard() as f32), "riding" => flag(m.extra.sandbox.as_ref().is_some_and(|s| s.sb.ride(ME).is_some())), "hooked" => flag(m.extra.sandbox.as_ref().is_some_and(|s| s.sb.hooked(ME).is_some())),
        "alive" => N(m.sim.alive() as f32), "living" => flag(a.alive), "down" => flag(a.down.is_some()), "won" => flag(m.won_for.is_some()), "kills" => N(a.kills as f32), "health" => N(a.health), "shield" => N(a.shield), "time" => N(m.sim.time), "pieces" => N(m.sim.build.pieces.len() as f32), "slot" => N(a.selected as f32),
        "wood" => N(a.res[0] as f32), "brick" => N(a.res[1] as f32), "metal" => N(a.res[2] as f32), "shots" => N(a.shots as f32), "hits" => N(a.hits as f32), "mag" => N(a.held_stack().map_or(0.0, |s| s.mag as f32)), "damage" => N(a.damage_dealt), "speed" => N(vec2(a.mv.vel.x, a.mv.vel.z).length()), "height" => N(a.mv.pos.y - m.sim.phys.ground(a.mv.pos.x, a.mv.pos.z)),
        // small things of the living world: lamps shot out, birds hit
        "fish" => S(m.extra.sandbox.as_ref().and_then(|l| l.sb.cast(ME)).map_or("None".into(), |c| format!("{:?}", c.stage))), "hook" => flag(m.extra.sandbox.as_ref().is_some_and(|l| l.sb.hooked(ME).is_some())), "ride" => flag(m.extra.sandbox.as_ref().is_some_and(|l| l.sb.ride(ME).is_some())),
        "dark_lamps" => N(m.extra.living.as_ref().map_or(0, |l| l.live.lamps.out.len()) as f32), "lost_birds" => N(m.extra.living.as_ref().map_or(0, |l| l.live.animals.lost()) as f32),
        "yaw" => N(m.yaw.to_degrees()), "pitch" => N(m.pitch.to_degrees()), "moved" => N(a.mv.pos.distance(mark)), "grounded" => flag(a.mv.grounded), "crouch" => flag(a.mv.crouch), "ads" => N(a.ads), "editing" => flag(a.edit.is_some()), "items" => N(a.slots.iter().flatten().count() as f32), "dropped" => N(m.dropped_ticks as f32), "storm" => N(m.sim.storm.phase as f32), "spectating" => flag(m.view_of != ME), "opened" => N(m.sim.chests.iter().filter(|c| c.opened).count() as f32), "pickups" => N(m.sim.pickups.len() as f32), "destroyed" => N(m.sim.objects.iter().enumerate().filter(|(i, o)| !o.alive && !m.extra.sandbox.as_ref().is_some_and(|s| s.hidden.contains(&(*i as u32)))).count() as f32), /* the pumps the sandbox took over are not broken */ "seed" => N(m.cfg.seed as f32),
        _ => return None })
}
fn split(c: &str) -> Option<(&str, &str, &str)> { for op in ["<=", ">=", "!=", "=", "<", ">"] { if let Some(i) = c.find(op) { return Some((&c[..i], op, &c[i + op.len()..])) } } None }
fn test(g: &Game, c: &str, mark: Vec3) -> Result<bool, String> {
    let (k, op, want) = split(c).unwrap_or((c, ">", "0")); let Some(v) = value(g, k, mark) else { return if g.m.is_none() { Ok(false) } else { Err(format!("unknown variable '{k}'")) } };
    match v {
        Val::S(s) => { let e = s.eq_ignore_ascii_case(want); match op { "=" => Ok(e), "!=" => Ok(!e), _ => Err(format!("'{k}' is text; use = or !=")) } }
        Val::N(n) => { let w: f32 = want.parse().map_err(|_| format!("'{want}' is not a number"))?; Ok(match op { "<=" => n <= w, ">=" => n >= w, "<" => n < w, ">" => n > w, "!=" => (n - w).abs() > 1e-3, _ => (n - w).abs() <= 1e-3 }) }
    }
}
fn describe(g: &Game, c: &str, mark: Vec3) -> String { match value(g, split(c).map_or(c, |s| s.0), mark) { Some(Val::N(n)) => format!("{n:.2}"), Some(Val::S(s)) => s, None => "no match".into() } }
#[cfg(test)]
mod t { use super::*;
    #[test] fn parsing() { let r = Runner::new("wait 1; press Jump # hi\n\n# note\nshot a"); assert_eq!(r.cmds.len(), 3); assert_eq!(r.cmds[2].0, 4); assert!(r.needs_renderer()); assert_eq!(split("alive<=10"), Some(("alive", "<=", "10"))); assert_eq!(split("mode=Glide"), Some(("mode", "=", "Glide"))) }
    #[test] fn groups() { let n = |s: &str| select(s).unwrap().len(); assert_eq!((n("world"), n("drop"), n("combat"), n("builds"), n("rooms"), n("build"), n("menu,menus")), (12, 4, 4, 6, 4, 1, 8)); assert!(select("nope").is_err()) }
    #[test] fn scenarios_are_well_formed() { let mut names = std::collections::HashSet::new(); for (n, d, s) in SCENARIOS { assert!(names.insert(n) && !d.is_empty()); let r = Runner::new(s); assert_eq!(r.cmds.last().unwrap().1, ["shot", "out"], "{n}"); for (_, c) in &r.cmds { if matches!(c[0].as_str(), "press" | "hold" | "down") { assert!(Act::parse(&c[1]).is_some(), "{n}: {}", c[1]) } } } } }
