//! Region `city`: Carillon grown into a city. Area (x; z): 0..340; -170..170. Plan: docs/REGIONS.md. This file belongs to the region's designer.
//! The ground climbs, the roofs do not: every roof stands at `LEVEL`, terraces of the tram street rise 4 m at a time, so blocks get a storey shorter
//! uphill and the roofs join into one street. Everything from `BAND` up is closed (one 5 x 16 m front per bay); below it you can go in.
use super::{AMBER, CORAL, TEAL};
use crate::building::{Bld, Roof, Use};
use crate::out::Info;
use crate::plan::*;
use pal_core::*;

/// Every roof, the coral band under it and the rail of the Four Stakes.
const LEVEL: f32 = 44.0;
/// Foot of the closed storeys.
const BAND: f32 = 28.0;
const ROSE: u32 = 0xC07A60; const BUFF: u32 = 0xDDBB8E; const PLUM: u32 = 0x94616A; const MILK: u32 = 0xEADCC0;
const NONE: &str = "";

/// Round trees (three shapes of the Nature team) in the iron grates. false = the clipped cubes of before.
const ROUND_TREES: bool = true;
/// A street tree: every third one has not been cut for two summers, no two neighbours have the same turn or height, and under some lie the cuttings.
fn tree(s: &mut Site, x: f32, z: f32, y: f32) {
    let n = ((x * 7.3).floor() + (z * 3.1).floor()).rem_euclid(97.) as usize; let grown = n % 3 == 1; let size = 0.92 + 0.04 * (n * 5 % 5) as f32;
    if ROUND_TREES {
        s.put("city/tree_grate", x, z, 0., Y::Abs(y), 1.0, WHITE);
        s.put(["nature/oak_street_a", "nature/oak_street_b", "nature/oak_street_c"][n % 3], x, z, n as f32 * 2.4, Y::Abs(y), size, WHITE);
        if n % 4 == 2 { s.put("nature/litter_leaves_a", x + 0.7, z + 0.5, n as f32, Y::Abs(y + 0.02), 0.8, WHITE) }
        return;
    }
    s.put(if grown { "city/tree_grown" } else { "city/tree_box" }, x, z, (n % 4) as f32 * W, Y::Abs(y), size, WHITE);
    if !grown && n % 4 == 2 { s.put("nature/litter_leaves_a", x + 0.7, z + 0.5, n as f32, Y::Abs(y + 0.02), 0.8, WHITE) }
}

/// Everything this region puts on the island.
pub fn region(p: &mut Plan, seed: u64) { super::inland::carillon(p, seed) }
/// The tram street slice.
#[allow(dead_code)] pub fn region_new(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "Carillon", 60., -30., 20., 110., true, seed); s.c = Vec2::ZERO; // world coordinates from here on
    ground(&mut s); street(&mut s); stakes(&mut s); print_works(&mut s); station(&mut s); river_square(&mut s); six_gardens(&mut s); riverside(&mut s); hay_meadow(&mut s); goods_yard(&mut s); allotments(&mut s); east_end(&mut s); under_the_bridge(&mut s);
    // country roads were drawn for the old town: lead them to the new streets
    for r in &mut s.p.roads { match r.name.as_str() { "bay road" => if let Some(q) = r.pts.last_mut() { *q = vec2(140., -30.) }, "north road" => { r.pts.insert(0, vec2(110., -88.)) } "russet road" => if let Some(q) = r.pts.first_mut() { *q = vec2(110., 30.) }, _ => {} } }
}

/// Terraces at 16, 20 and 24 m; only the tram street slopes, one storey in 20 m, laid as 1 m strips so the terrain follows exactly.
fn ground(s: &mut Site) {
    let mut rect = |x0: f32, z0: f32, x1: f32, z1: f32, y: f32, blend: f32| s.pad_y((x0 + x1) * 0.5, (z0 + z1) * 0.5, (x1 - x0) * 0.5, (z1 - z0) * 0.5, blend, y);
    rect(-26., -90., 40.4, 32., 16., 13.); rect(40.5, -90., 100.4, 32., 20., 13.); rect(100.5, -90., 142., 32., 24., 13.);
    for (x0, y) in [(40, 16.0f32), (100, 20.0)] { for i in 1..20 { let x = (x0 + i) as f32; rect(x - 0.45, -40.2, x + 0.45, -19.8, y + 0.2 * i as f32 - 0.12, 0.0) } }
    // the foot of the steps behind the station: level ground, or the grass cuts through the last step at a slant
    rect(32.5, 25.2, 38.5, 35.2, 16., 1.5);
    // the town steps down to the river: a terrace of houses at 15, boats and the filling station at 11; the road runs down between them. In the north the goods yard, in the south the allotments below a wall
    rect(-52.2, -82.5, -32., 36.5, 15., 5.); rect(-71., -76., -52.9, -33., 11., 8.); rect(-72., -11., -52.9, 37., 11., 8.); rect(-14., -109., 62., -90.2, 16., 8.); rect(-24., 33.2, 30., 57., 12., 8.);
    rect(147., -59., 168., -37., 26.4, 9.); rect(147., -21.5, 168., 1., 24.4, 9.);
    // under the setts the ground lies lower still, or it shows in the grooves of the rails
    for (a, b, y) in [(-19.4, 40.4, 15.86), (60.5, 100.4, 19.86), (120.5, 139.4, 23.86), (59.45, 61.5, 19.76), (119.45, 121.5, 23.76)] { let h = if b - a < 3. { 6.4 } else { 5.6 }; rect(a, -30. - h, b, -30. + h, y, 0.0) } // the last two: the setts are rounded off at the crests
    // a pave fades at its own edge and later ones only fill what is left, so the long strips across come first; the seams they leave lie under the setts
    for (a, b) in [(-25., 0.4), (40., 60.), (100., 120.)] { s.pave(a, -88., b, 30., Cover::Asphalt) } s.pave(-25., -40., 142., -20., Cover::Asphalt); s.pave(8., -77., 32., -48., Cover::Asphalt); for (a, b) in [(60., 100.), (120., 140.)] { s.pave(a, -88., b, -40., Cover::Dirt); s.pave(a, -20., b, 30., Cover::Dirt) } s.pave(0., -90., 40., -85., Cover::Gravel);
    s.p.claim("city", vec2(-74., -112.), vec2(172., 60.), false);
}
/// Surface height of the tram street.
fn grade(x: f32) -> f32 { if x < 40. { 16. } else if x < 60. { 16. + (x - 40.) * 0.2 } else if x < 100. { 20. } else if x < 120. { 20. + (x - 100.) * 0.2 } else { 24. } }
fn climbs(x: f32) -> bool { (40. ..60.).contains(&x) || (100. ..120.).contains(&x) }

fn street(s: &mut Site) {
    let abs = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32| s.put(m, x, z, yaw, Y::Abs(y), 1.0, WHITE);
    let mut x = -15.0; while x < 140. { let bend = if climbs(x) != climbs(x + 10.) { if climbs(x) { "city/street_crest0" } else { "city/street_foot0" } } else if climbs(x) != climbs(x - 10.) { if climbs(x) { "city/street_foot1" } else { "city/street_crest1" } } else if climbs(x) { "city/street_up" } else { "city/street" }; abs(s, bend, x, -30., 0., grade(x) - 0.08); x += 10. }
    let mut x = -17.5; while x < 140. { let up = climbs(x); let m = if up { "city/pavement_up" } else { "city/pavement" }; abs(s, m, x, -38., if up { 0. } else { S }, grade(x)); abs(s, m, x, -22., 0., grade(x)); x += 5. }
    // cross streets stand on the upper terrace: walls and steps where the hill leaves them, promenade behind
    for (x0, y) in [(40., 16.0f32), (100., 20.0)] { for (z, yaw, out) in [(-40., S, -1.0f32), (-20., N, 1.0)] { abs(s, "city/terrace", x0 + 5., z, yaw, y); abs(s, "city/steps", x0 + if x0 > 50. { 17. } else { 15. }, z, yaw, y);
        for i in 0..4 { abs(s, "city/pavement", x0 + 2.5 + 5. * i as f32, z + out * 2.35, if out < 0. { N } else { S }, y + 4.0) } } }
    // behind the station the lower terrace ends in a bare 4 m bank: two flights of steps instead
    for (x, y) in [(40.3, 16.0f32), (37.06, 13.75)] { abs(s, "city/steps", x, 30.2, W, y) }
    abs(s, "city/pavement", 42.35, 26.85, E, 19.98); // closes the slot between these steps, the station's corner and the last flags: a player fell in and stayed
    for (x, z, y) in [(41.05, 32.7, 16.0f32), (41.02, 30.4, 15.97)] { s.put("city/bank_fill", x, z, 0., Y::Abs(y), 1.0, WHITE) } // the flight leans out behind its top step: filled, or walkers catch their heads under it
    // the bank under the footway of the cross street ends one step before the house walls: filled, or somebody lands in the slot and stays
    for i in 0..9 { for z in [-42.8 - 5. * i as f32, -17.2 + 5. * i as f32] { s.put("city/bank_fill", 41., z, 0., Y::Abs(16.), 1.0, WHITE) } }
    // poles, trees and things to stand behind, never more than 18 m apart
    for x in [-12., 8., 28., 48., 68., 88., 126.] { for (m, z) in [("city/tram_pole_n", -36.4), ("city/tram_pole_s", -23.6), ("city/tram_wire", -30.)] { abs(s, m, x, z, 0., grade(x)) } }
    for x in [-9., 16.5, 34., 64., 74., 84., 94., 132.] { for z in [-36.9, -23.1] { tree(s, x + if z < -30. { 0. } else { 2.4 }, z, grade(x)) } }
    abs(s, "city/kiosk", 21., -37.2, S, 16.); abs(s, "city/kiosk", 78.5, -23.2, N, 20.); for (m, x, z, yaw, y, t) in [("city/tram", 31.5, -28.4, 0., 15.95, WHITE), ("clutter/car_sedan", 14.4, -34.7, E + 0.03, 15.93, mesh::rgb(CORAL)), ("clutter/car_pickup", 23.2, -25.5, W, 15.93, mesh::rgb(MILK)), ("clutter/car_sedan", 68.4, -34.6, E - 0.04, 19.93, mesh::rgb(TEAL)), ("clutter/van", 91.5, -34.5, E, 19.93, mesh::rgb(MILK)), ("clutter/bicycle", 12.2, -23.6, 0.3, 16., WHITE), ("clutter/bicycle", 13., -23.5, 0.2, 16., WHITE), ("clutter/bicycle", 13.8, -23.4, 0.25, 16., WHITE)] { s.put(m, x, z, yaw, Y::Abs(y), 1.0, t) }
    abs(s, "city/tram", 107.6, -28.4, 0., 0.0); if let Some(t) = s.p.props.last_mut() { t.y = Y::Span }
    for (m, x, z, yaw) in [("bench", 5.5, -36.7, S), ("bench", 31., -36.7, S), ("bench", 24.5, -23.2, N), ("bench", 70., -36.7, S), ("trash_can", 24., -36.6, 0.), ("mailbox", 10.6, -23.4, N), ("planter", 18., -23.3, 0.), ("planter", 38., -36.8, 0.), ("trash_can", 86., -23.3, 0.), ("planter", 91., -36.8, 0.), ("crate_stack", 13., -39.15, 0.2)] { let m = format!("clutter/{m}"); abs(s, &m, x, z, yaw, grade(x)) }
    building_site(s);
    side_streets(s);
    s.put("clutter/van", 34.5, -33.6, E + 0.12, Y::Abs(15.93), 1.0, mesh::rgb(TEAL)); s.put("clutter/car_pickup", 76., -25.6, W - 0.08, Y::Abs(19.93), 1.0, mesh::rgb(AMBER)); s.put("clutter/market_stall", 27.5, -37.6, S, Y::Abs(16.), 1.0, mesh::rgb(CORAL));
}

/// Where the next blocks will stand: a fence with two painted pictures and stretches of plain wire, so the site shows; gaps to slip through; and behind it
/// a house at its second storey, a front that has just begun, and the bank's strong-room, which came first.
fn building_site(s: &mut Site) {
    // A and B are the two sides of one board, C is wire, _ is a gap
    let mut run = |plan: &str, x: f32, z: f32, along_z: bool, yaw: f32, y: f32| for (i, c) in plan.chars().enumerate() { let d = 2.5 + 5. * i as f32; let (x, z) = if along_z { (x, z + d) } else { (x + d, z) }; match c { 'A' => s.put("city/hoarding", x, z, yaw, Y::Abs(y), 1.0, HOARD[i % 3]), 'B' => s.put("city/hoarding", x, z, yaw + S, Y::Abs(y), 1.0, HOARD[(i + 1) % 3]), 'C' => s.put("clutter/fence_chain", x, z, yaw, Y::Abs(y), 1.0, WHITE), _ => {} } };
    run("BACC_ABC", 60., -40.2, false, S, 20.); run("ACB_CCAB", 60., -19.8, false, N, 20.);
    run("ABC_BACAB", 60.2, -85., true, W, 20.); run("BC_ACBAC", 60.2, -15., true, W, 20.);
    run("ABCA", 40., -86., false, S, 20.); run("BCAB", 40., 27., false, N, 20.); run("A__B", 100., -86., false, S, 24.); run("B__A", 100., 27., false, N, 24.);
    // the second storey is up on one side; the scaffold on the street leads into it
    let k = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32| kit(s, m, x, z, yaw, y);
    for (i, j) in [(0, 0), (1, 0), (0, 1), (1, 1)] { let (x, z) = (66.5 + 5. * i as f32, -51.5 + 5. * j as f32); k(s, "foundation", x, z, 0., 19.95); k(s, "floor", x, z, 0., 20.); if (i, j) != (1, 0) { k(s, "floor", x, z, 0., 24.) } }
    for (m, x, z, yaw, y) in [("wall_window", 66.5, -44., S, 20.), ("wall_door", 71.5, -44., S, 20.), ("wall_window2", 64., -46.5, W, 20.), ("wall", 64., -51.5, W, 20.), ("wall_door", 66.5, -54., N, 20.), ("wall_low", 71.5, -54., N, 20.), ("wall_wide", 74., -46.5, E, 20.), ("wall_window", 66.5, -44., S, 24.), ("wall_window2", 64., -46.5, W, 24.), ("wall_low", 64., -51.5, W, 24.), ("wall_low", 66.5, -54., N, 24.)] { k(s, m, x, z, yaw, y) }
    for (x, z, y) in [(64., -44., 20.), (69., -44., 20.), (74., -44., 20.), (64., -49., 20.), (64., -54., 20.), (69., -54., 20.), (74., -49., 20.), (69., -49., 20.), (64., -44., 24.), (69., -44., 24.), (64., -49., 24.)] { k(s, "corner", x, z, 0., y) }
    for y in [20., 24.] { s.put("city/fire_stair", 71.5, -42.45, S, Y::Abs(y), 1.0, WHITE) }
    // across the street the first front stands alone, with one floor behind it
    for i in 0..2 { let x = 88.5 + 5. * i as f32; k(s, "foundation", x, -12.5, 0., 19.95); k(s, "floor", x, -12.5, 0., 20.); k(s, "floor", x, -12.5, 0., 24.) } for (m, x, z, yaw, y) in [("wall_window", 88.5, -15., N, 20.), ("wall_door", 93.5, -15., N, 20.), ("wall", 96., -12.5, E, 20.), ("wall_low", 93.5, -15., N, 24.)] { k(s, m, x, z, yaw, y) } for (x, z) in [(86., -15.), (91., -15.), (96., -15.), (96., -10.), (86., -10.), (91., -10.)] { k(s, "corner", x, z, 0., 20.) }
    s.put("city/fire_stair", 88.5, -16.55, N, Y::Abs(20.), 1.0, WHITE);
    // the bank has sent its strong-room ahead: vault, counter and queue are open, walls will follow
    s.put("city/strongroom", 79., -50., S, Y::Abs(19.95), 1.0, WHITE); s.put("city/strongroom_door", STRONGROOM_HINGE.x, STRONGROOM_HINGE.z, S - 0.21, Y::Abs(STRONGROOM_HINGE.y), 1.0, WHITE);
    for (m, x, z, yaw) in [("counter", 86.4, -45.6, S), ("market_stall", 86.4, -47.4, S), ("bench", 84.6, -42.4, N), ("bench", 88.6, -42.4, N), ("planter", 83., -45.2, 0.), ("planter", 74.4, -45.6, 0.), ("cabinet", 89.4, -47.6, S)] { s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(19.95), 1.0, if m == "market_stall" { mesh::rgb(TEAL) } else { WHITE }) }
    // CRANE plot (Details lead): x 72..96, z -8..18, foot at (82, 4), ground 20.0
    for (m, x, z, yaw, y) in [("pallet", 66.2, -46.4, 0.2, 24.), ("barrel", 65.2, -48., 0., 24.), ("crate_wood", 67.2, -51.8, 0.4, 24.), ("wheelbarrow_loaded", 71., -46.8, 0.7, 20.), ("pallet", 66.6, -51., 0.1, 20.), ("crate_wood", 94., -12.4, 0.2, 24.), ("barrel", 87.6, -11.6, 0., 20.)] { s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(y), 1.0, WHITE) }
    for (k, x, z, y) in [(LootKind::Floor, 66.5, -46.4, 24.), (LootKind::Chest, 72., -52., 20.), (LootKind::Floor, 92., -12.5, 24.)] { s.p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0., y: Some(y) }) }
}
const HOARD: [[u8; 3]; 3] = [WHITE, [255, 226, 190], [214, 226, 255]];
/// The streets across the hill and the one along the river side: footways, trees, parked cars, a market and a road being mended. Cover every 12 m or so.
fn side_streets(s: &mut Site) {
    let abs = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32| s.put(m, x, z, yaw, Y::Abs(y), 1.0, WHITE);
    for (x0, y) in [(40.0f32, 20.0f32), (100., 24.)] { for i in 0..8 { let d = 5. * i as f32; for z in [-46.85 - d, -13.15 + d] { abs(s, "city/pavement", x0 + 2.35, z, E, y); abs(s, "city/pavement", x0 + 17.65, z, W, y) } }
        for z in [-81.0f32, -67.5, -54., -6.5, 7.5, 21.] { tree(s, x0 + 16.6, z, y) } }
    for i in 0..8 { let d = 5. * i as f32; for z in [-46.85 - d, -13.15 + d] { if (z - 2.5).abs() > 9. { abs(s, "city/pavement", -2.35, z, W, 16.0) } abs(s, "city/pavement", -17.65, z, E, 16.0) } }
    for z in [-82.0f32, -68., -54., -12., 16.] { tree(s, -16.6, z, 16.0) } for i in 0..9 { let d = 5. * i as f32; for z in [-42.5 - d, -17.5 + d] { abs(s, "clutter/wall_stone", -19.9, z, W, 16.0) } }
    // the carriageway of the two cross streets lies 10 cm below their footways
    let mut c = |m: &str, x: f32, z: f32, yaw: f32, y: f32, t: [u8; 3]| { let low = (z < -40. || z > -20.) && ((45.0..55.0).contains(&x) && y == 20.0 || (-15.0..-5.0).contains(&x) && y == 16.0); s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(if low { y - 0.1 } else { y }), 1.0, t) }; let (tl, am, co) = (mesh::rgb(TEAL), mesh::rgb(AMBER), mesh::rgb(CORAL));
    // north cross street: a market between the print works and the next plot
    for (m, x, z, yaw, t) in [("market_stall", 48., -78., E, co), ("market_stall", 48., -70.5, E, tl), ("market_stall", 53.6, -74., W, am), ("market_stall", 53.6, -66., W, co), ("crate_stack", 45.6, -81.5, 0.3, WHITE), ("crate_wood", 47.6, -74.3, 0.5, WHITE), ("pallet", 50.8, -69.8, 0.2, WHITE), ("barrel", 52.4, -70., 0., WHITE), ("van", 52.5, -57.5, N + 0.08, tl), ("car_sedan", 47.6, -52.2, S - 0.06, am), ("bench", 43.4, -58., E, WHITE), ("planter", 43.2, -66.8, W, WHITE), ("trash_can", 43.3, -55.6, 0., WHITE), ("planter", 43.2, -52.6, W, WHITE), ("lamp_post", 56.6, -61., W, WHITE), ("lamp_post", 56.6, -47., W, WHITE)] { c(m, x, z, yaw, 20.0, t) }
    // south cross street: rails being mended, stone and sleepers lying ready
    for (m, x, z, yaw, t) in [("barrier_road", 47.4, -5.5, 0., WHITE), ("barrier_road", 52.2, -5.3, 0.1, WHITE), ("traffic_cone", 45.4, -4., 0., WHITE), ("traffic_cone", 54.4, -4.2, 0., WHITE), ("crate_stack", 48.4, -1., 0.3, WHITE), ("wheelbarrow_loaded", 51.6, 0.4, 0.8, WHITE), ("pallet", 48., 3., 0.1, WHITE), ("container_open", 51., 9.5, 0.06, tl), ("barrel", 47., 6., 0., WHITE), ("barrier_road", 50., 15.6, 0., WHITE), ("car_sedan", 47.4, 21., N + 0.05, co), ("bench", 43.4, 12.6, E, WHITE), ("planter", 43.2, -3., W, WHITE), ("dumpster", 43.4, 20.2, E, WHITE), ("lamp_post", 56.6, 0.5, W, WHITE), ("lamp_post", 56.6, 14.5, W, WHITE)] { c(m, x, z, yaw, 20.0, t) }
    // river side: loading bays of the print works, tram queue of the station
    for (m, x, z, yaw, t) in [("van", -7.5, -67.5, N, am), ("crate_stack", -5.6, -62., 0.2, WHITE), ("pallet", -6., -58.6, 0.1, WHITE), ("dumpster", -5.8, -80., W, WHITE), ("car_sedan", -13.4, -73., S, tl), ("crate_stack", -8.4, -52., 0.5, WHITE), ("barrel", -6.6, -50.4, 0., WHITE), ("bench", -16.8, -61., W, WHITE), ("bench", -16.8, -47.5, W, WHITE), ("bench", -16.8, -5., W, WHITE), ("mailbox", -3.4, -45.5, W, WHITE), ("planter", -3.4, -14., W, WHITE), ("car_pickup", -12.6, 19.5, N, co), ("picnic_table", -3.2, 17., 0.1, WHITE), ("lamp_post", -16., -75., E, WHITE), ("lamp_post", -16., 3., E, WHITE)] { c(m, x, z, yaw, 16.0, t) }
    // the plots behind the hoardings: dug, pegged and stocked, so the roofs look down on a building site and a landing there finds cover
    for (m, x, z, yaw, t) in [("shipping_container", 92., -46.4, 0.05, tl), ("shipping_container", 88., -74., W + 0.1, co), ("container_open", 84., -58., 0.3, am), ("crate_stack", 72., -58.6, 0.2, WHITE), ("crate_stack", 68., -66., 0.7, WHITE), ("pallet", 74.4, -59.4, 0.1, WHITE), ("pallet", 79., -66., 0.4, WHITE), ("barrel", 74., -64., 0., WHITE), ("wheelbarrow_loaded", 79., -61., 0.8, WHITE), ("tent", 92., -58., W, am), ("tractor", 72., -78., 0.5, am), ("crate_wood", 94., -66., 0.2, WHITE), ("fence_wood", 80., -82., 0., WHITE), ("shipping_container", 72., -8., 0.1, am), ("container_open", 90., -6., W - 0.1, tl), ("crate_stack", 83., -3., 0.4, WHITE), ("pallet", 78., 4., 0.2, WHITE), ("tent", 68., 8., E, co), ("campfire", 74., 9., 0., WHITE), ("crate_stack", 90., 12., 0.1, WHITE), ("barrel", 84., 8., 0., WHITE), ("wheelbarrow", 82., 14., 0.6, WHITE), ("van", 72., 20., 0.4, tl), ("crate_wood", 94., 20., 0.3, WHITE)] { c(m, x, z, yaw, if m == "pallet" { 19.9 } else { 19.95 }, t) }
    // the tram street itself
    for (m, x, z, yaw, t) in [("picnic_table", 9.2, -22.6, 0.1, WHITE), ("picnic_table", 13.4, -22.9, 1.5, WHITE), ("planter", 6.6, -22.9, 0., WHITE), ("market_stall", 31.6, -22.4, N, tl), ("crate_wood", 34.4, -22.7, 0.4, WHITE), ("barrel", 9.6, -38.9, 0., WHITE), ("trash_can", 36.4, -23.2, 0., WHITE), ("car_sedan", 5.5, -26.0, W, am)] { c(m, x, z, yaw, if m == "car_sedan" { 15.93 } else { 16.0 }, t) }
    for (m, x, z, yaw, t) in [("market_stall", 88.4, -37.6, S, am), ("crate_stack", 81.6, -38.4, 0.2, WHITE), ("market_stall", 70.6, -22.4, N, co), ("barrier_road", 82., -33.6, W, WHITE), ("traffic_cone", 80.4, -34.8, 0., WHITE), ("traffic_cone", 84., -32.4, 0., WHITE)] { c(m, x, z, yaw, if z > -36. && z < -24. { 19.93 } else { 20.0 }, t) }
}

/// Hinge of the strong-room's door in the world; shut = yaw S, it stands 0.21 rad ajar (too narrow for a player) and swings out to about S - 1.9.
pub const STRONGROOM_HINGE: Vec3 = vec3(77.7, 19.95, -47.38);
/// Where loot belongs inside the strong-room: first the chest, then two more. Not in the plan's loot, because nobody reaches it before the door is open.
pub const STRONGROOM_LOOT: [Vec3; 3] = [vec3(80.7, 20.2, -51.0), vec3(77.3, 20.2, -51.2), vec3(77.2, 20.2, -49.0)];
/// The tower: our own mark, four stakes and a rail, with the tram running through it.
fn stakes(s: &mut Site) {
    let (x, z, y) = (110., -30., 20.0f32);
    let mut put = |m: &str, dx: f32, dz: f32, turn: i32, h: f32| {
        s.put(m, x + dx, z + dz, turn as f32 * W, Y::Abs(y + h), 1.0, WHITE)
    };
    // One target per face and floor. The upper passage stays open along Z.
    for (dz, base, top, rise) in [(-20., 4, 40, true), (-7.5, 0, 56, false), (7.5, 0, 32, true), (20., 4, 48, false)] {
        let stairs = dz == 20.;
        put("city/stakes", 0., dz, 0, base as f32);
        for upper in [false, true] {
            let start = if upper { 27.2 } else { base as f32 };
            let count = if upper { (top - 32) / 4 } else { (24 - base) / 4 };
            for j in 0..count {
                let h = start + 4. * j as f32;
                let hollow = stairs && !upper;
                if !hollow && (upper || j > 0) {
                    put("city/stake_floor", 0., dz, 0, h);
                }
                for sign in [-1, 1] {
                    let q = sign as f32;
                    let side = if upper && j == count - 1 || j % 2 == 1 { "city/stake_window" } else { "city/shaft" };
                    put(side, 2.3 * q, dz, -sign, h);
                    let end = if hollow && j == 0 && sign == 1 { "city/stake_door" } else { "city/stake_end" };
                    put(end, 0., dz + 2.3 * q, 1 + sign, h);
                }
            }
        }
        for sign in [-1, 1] {
            put("city/stake_passage", 2.3 * sign as f32, dz, -sign, 24.);
        }
        put(if stairs { "city/stake_landing" } else { "city/stake_deck" }, 0., dz, 0, 24.);
        put("city/stake_cap", 0., dz, if rise { 0 } else { 2 }, top as f32 - 4.8);
    }
    for j in 0..10 {
        let (dx, dz) = [(1.58, 0.), (0., -1.58), (-1.58, 0.), (0., 1.58)][j % 4];
        put("city/stake_flight", dx, 20. + dz, (j % 4) as i32, 4. + j as f32 * 2.);
    }
    for dz in [-23.75, -16.25, -13.75, -11.25, -3.75, -1.25, 1.25, 3.75, 11.25, 13.75, 16.25, 23.75] {
        put("city/stake_span", 0., dz, 0, 24.);
    }
    for (dz, beam) in [(-13.75, 21.), (-13.75, 34.6), (0., 20.6), (13.75, 19.4)] {
        put(if dz == 0. { "city/stake_long_beam" } else { "city/stake_beam" }, 0., dz, 0, beam);
        put("city/bell", 0., dz, 0, beam - 0.93);
    }
    s.put("city/lever", x + 0.35, -10.2, 0., Y::Abs(24.), 1.0, WHITE);
    s.p.loot.push(LootAt { p: vec2(x, -30. + 12.), kind: LootKind::Floor, yaw: 0., y: Some(LEVEL) });
}

/// A block built by hand from 5 m cells. `cut(i, j)` = not built (court or set-back).
struct Block { x: f32, z: f32, nx: i32, nz: i32, y: f32, cut: fn(i32, i32) -> bool, /// cells that stop at the band and carry a roof garden: the gaps in the roof line
    low: fn(i32, i32) -> bool }
/// One outside edge of a block: cell, side (0 N, 1 W, 2 S, 3 E), middle of the wall, yaw, and whether it looks into the court.
#[derive(Clone, Copy)]
struct Edge { i: i32, j: i32, side: u8, x: f32, z: f32, yaw: f32, court: bool }
impl Block {
    fn has(&self, i: i32, j: i32) -> bool { i >= 0 && j >= 0 && i < self.nx && j < self.nz && !(self.cut)(i, j) }
    fn at(&self, i: i32, j: i32) -> (f32, f32) { (self.x + 5. * i as f32 + 2.5, self.z + 5. * j as f32 + 2.5) }
    fn cells(&self) -> Vec<(i32, i32)> { (0..self.nz).flat_map(|j| (0..self.nx).map(move |i| (i, j))).filter(|c| self.has(c.0, c.1)).collect() }
    fn edges(&self) -> Vec<Edge> { let mut v = vec![]; for (i, j) in self.cells() { let (x, z) = self.at(i, j); for (side, (a, b)) in [(0, -1), (-1, 0), (0, 1), (1, 0)].into_iter().enumerate() { if self.has(i + a, j + b) { continue } let court = i + a >= 0 && j + b >= 0 && i + a < self.nx && j + b < self.nz; v.push(Edge { i, j, side: side as u8, x: x + 2.5 * a as f32, z: z + 2.5 * b as f32, yaw: side as f32 * W, court }) } } v }
    /// Grid points where the outline turns; `outer` = the convex ones away from the court.
    fn corners(&self, has: &dyn Fn(i32, i32) -> bool) -> Vec<(f32, f32, bool)> { let mut v = vec![]; for j in 0..=self.nz { for i in 0..=self.nx { let q = [has(i - 1, j - 1), has(i, j - 1), has(i - 1, j), has(i, j)]; let n = q.iter().filter(|b| **b).count(); if n == 1 || n == 3 || (n == 2 && q[0] == q[3]) { v.push((self.x + 5. * i as f32, self.z + 5. * j as f32, n == 1)) } } } v }
}
fn kit(s: &mut Site, part: &str, x: f32, z: f32, yaw: f32, y: f32) { if part != NONE { let m = if part.contains('/') { part.to_string() } else { format!("kit/brick/{part}") }; s.put(&m, x, z, yaw, Y::Abs(y), 1.0, WHITE) } }

/// What a block is made of below the band; everything above it is the same for all.
struct Look2<'a> { /// wall part for a storey of an edge ("" = open)
    wall: &'a dyn Fn(&Edge, i32) -> &'static str, /// is there a floor at the foot of this storey, and which part with which yaw
    floor: &'a dyn Fn(i32, i32, i32) -> (&'static str, f32), /// closed front of a bay and its colour
    front: &'a dyn Fn(&Edge) -> (&'static str, u32) }
fn raise(s: &mut Site, b: &Block, l: &Look2) {
    let storeys = ((BAND - b.y) / 4.).round() as i32;
    for (c, e) in b.edges().into_iter().enumerate() { for n in 0..storeys { let m = (l.wall)(&e, n); kit(s, m, e.x, e.z, e.yaw, b.y + 4. * n as f32); lived_in(s, m, c * 3 + n as usize, &e, b.y + 4. * n as f32) } if (b.low)(e.i, e.j) { if !(e.court && stair_door(b, &e)) { s.put("city/parapet", e.x, e.z, e.yaw, Y::Abs(BAND), 1.0, WHITE) } } else { let (m, c) = (l.front)(&e); s.put(m, e.x, e.z, e.yaw, Y::Abs(BAND), 1.0, mesh::rgb(c)) } }
    for (i, j) in b.cells() { let (x, z) = b.at(i, j); for n in 0..storeys { let (m, yaw) = (l.floor)(i, j, n); kit(s, m, x, z, yaw, b.y + 4. * n as f32); if n == 0 && m != NONE && (i == 0 || j == 0 || i == b.nx - 1 || j == b.nz - 1) { kit(s, "foundation", x, z, 0., b.y - 0.05) } } kit(s, "floor", x, z, 0., BAND); if (b.low)(i, j) { s.put("city/flags", x, z, 0., Y::Abs(BAND), 1.0, WHITE); continue } kit(s, "roof_flat", x, z, 0., LEVEL - 0.25);
        // the walls that look into a gap
        for (side, (a, c)) in [(0, -1), (-1, 0), (0, 1), (1, 0)].into_iter().enumerate() { if b.has(i + a, j + c) && (b.low)(i + a, j + c) { s.put("city/back", x + 2.5 * a as f32, z + 2.5 * c as f32, side as f32 * W, Y::Abs(BAND), 1.0, mesh::rgb(0xD6AE8A)) } } }
    for (x, z, _) in b.corners(&|i, j| b.has(i, j)) { for n in 0..storeys { kit(s, "corner", x, z, 0., b.y + 4. * n as f32) } } for (x, z, outer) in b.corners(&|i, j| b.has(i, j) && !(b.low)(i, j)) { if outer { s.put("city/quoin", x, z, 0., Y::Abs(BAND), 1.0, WHITE) } }
}
/// The one bay where the print works' court stair steps out onto the roof garden: no balustrade there.
fn stair_door(b: &Block, e: &Edge) -> bool { b.z < -80. && (e.i, e.j) == (4, 1) }
/// A gap in the roof line: footbridge over it at (x, z), four flights from the garden up to the roof at (sx, sz) against the wall behind `yaw`.
fn gap(s: &mut Site, x: f32, z: f32, along_x: bool, sx: f32, sz: f32, yaw: f32) { s.put("city/span", x, z, if along_x { W } else { 0. }, Y::Abs(LEVEL), 1.0, WHITE); for n in 0..4 { s.put("city/fire_stair", sx, sz, yaw, Y::Abs(BAND + 4. * n as f32), 1.0, WHITE) } }
/// Curtains, blinds, flower boxes and lit rooms in the kit's windows, so that no two neighbours are alike (`k` counts along the front and up).
fn lived_in(s: &mut Site, wall: &str, k: usize, e: &Edge, y: f32) {
    let state = match wall.split('.').next().unwrap_or("") { "wall_window" => ["curtain_wall_window_ns", "", "blind_wall_window_ns", "plant_wall_window", "lit_wall_window_ns", "", "curtain_wall_window_ns", "plant_wall_window"][k % 8], "wall_window2" => ["blind_wall_window2_ns", "", "lit_wall_window2_ns", "blind_wall_window2_ns", ""][k % 5], _ => return };
    if state.is_empty() { return } let c = [[232u8, 108, 84], [248, 238, 214], [236, 186, 92], [148, 184, 150], [92, 124, 168]][(k / 2) % 5]; s.put(&format!("kit/brick/win_{state}"), e.x, e.z, e.yaw, Y::Abs(y), 1.0, c);
}
const FLOOR: (&str, f32) = ("floor", 0.); const VOID: (&str, f32) = (NONE, 0.);

/// Print works: the south wing is one machine hall three storeys high behind glass, the web still threaded. Dock in the west at street level, door in the east one storey up.
fn print_works(s: &mut Site) {
    let b = Block { x: 0., z: -85., nx: 8, nz: 9, y: 16., cut: |i, j| (2..6).contains(&i) && (2..7).contains(&j), low: |i, j| (i < 2 && (3..5).contains(&j)) || (j < 2 && (3..5).contains(&i)) };
    let wall = |e: &Edge, n: i32| -> &'static str { match (e.court, e.side) {
        (false, 2) => if (1..7).contains(&e.i) { if n == 0 { "city/hall_window" } else { NONE } } else if n == 0 { "wall_door" } else { "wall_window" },
        (false, 1) => match (e.j, n) { (3, 0) | (5, 0) => "wall_wide", (1, 0) => "wall_door", (_, 0) => "wall_window", _ => "wall_window2" },
        (false, 3) => match (e.j, n) { (_, 0) => "wall", (2, 1) | (7, 1) => "wall_door", (4, 1) => "wall_wide", _ => "wall_window2" },
        (false, _) => if (e.i + n) % 2 == 0 { "wall_window" } else { "wall_window2" },
        _ => match (e.i, e.j, n) { (1, 4, 0) | (6, 4, 0) | (3, 1, 0) | (4, 7, 0) => "wall_door", (3, 7, 0) => "wall_wide", (_, _, 0) => "wall_window", _ => "wall_window2" } } };
    let floor = |i: i32, j: i32, n: i32| -> (&'static str, f32) { let hall = (1..7).contains(&i) && j >= 7; match n { 0 => FLOOR, 1 if hall && j == 8 => VOID, 2 if hall => VOID, 1 if (i, j) == (0, 3) => ("floor_stairwell", 0.), 2 if (i, j) == (7, 4) => ("floor_stairwell", 0.), _ => FLOOR } };
    let front = |e: &Edge| -> (&'static str, u32) { if e.court { return ("city/back", 0xCDA083) } match e.side { 2 => (["city/front_c", "city/front_c", "city/front_a", "city/front_b", "city/front_b", "city/front_a", "city/front_c", "city/front_c"][(e.i & 7) as usize], ROSE), 0 => ("city/front_c", ROSE), _ => (if e.j % 3 == 1 { "city/front_b" } else { "city/front_a" }, if e.j < 4 { BUFF } else { ROSE }) } };
    raise(s, &b, &Look2 { wall: &wall, floor: &floor, front: &front });
    // stairs: up to the gallery in the west wing, on to the third floor in the east
    let (x, z) = b.at(0, 3); kit(s, "stairs", x, z, 0., 16.); let (x, z) = b.at(7, 4); kit(s, "stairs", x, z, 0., 20.);
    // the hall: two presses, gallery on the court side, rolls and bales
    for x in [12.5, 27.5] { s.put("city/press", x, -42.55, 0., Y::Abs(16.), 1.0, WHITE) } 
    for i in 1..7 { for j in 7..9 { let (x, z) = b.at(i, j); s.put("city/flags", x, z, 0., Y::Abs(16.), 1.0, WHITE) } }
    let inside = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32| { let m = if m.contains('/') { m.to_string() } else { format!("clutter/{m}") }; s.put(&m, x, z, yaw, Y::Abs(y), 1.0, WHITE) };
    for (m, x, z, yaw, y) in [("crate_stack", 7., -48., 0.2, 16.), ("pallet", 20., -48.4, 0.1, 16.), ("barrel", 22.2, -48.8, 0., 16.), ("crate_wood", 32.8, -47.6, 0.4, 16.), ("desk", 3., -46., E, 16.), ("cabinet", 37., -49.3, S, 20.), ("desk", 37.2, -46., W, 20.), ("shelf_store", 2.6, -56.5, 0., 16.), ("crate_stack", 6.4, -61., 0., 16.), ("crate_wood", 7.2, -57.6, 0.5, 16.), ("bookshelf", 37., -79.2, S, 20.), ("table", 33., -80., 0.3, 20.), ("sofa", 13., -83.2, S, 20.), ("table", 22., -80., 0., 20.), ("cabinet", 5., -83.6, S, 20.), ("counter", 3.6, -42.6, W, 24.), ("counter", 36.4, -42.6, E, 24.), ("desk", 34., -66., W, 24.), ("bookshelf", 8.7, -70., E, 24.), ("crate_wood", 5., -47.3, 0.2, 20.), ("crate_stack", 11.4, -47.7, 0.1, 16.), ("pallet", 14.8, -48.6, 0.05, 16.), ("crate_wood", 14.8, -48.6, 0.1, 16.15), ("wheelbarrow_loaded", 18., -46.4, 1.2, 16.), ("barrel", 24.5, -49.5, 0., 16.), ("barrel", 23.8, -47.7, 0., 16.), ("shelf_store", 28., -49.4, S, 16.), ("desk", 25.9, -49.1, S, 16.), ("pallet", 30.8, -48.2, 0.1, 16.), ("crate_stack", 30.8, -48.2, 0.3, 16.15), ("barrel", 20., -42.2, 0., 16.), ("barrel", 20.9, -41.8, 0., 16.)] { inside(s, m, x, z, yaw, y) }
    if slopes_on() { river_slopes(s) }
    if halls_on() { halls(s) }
    // court: fire stair to the roof street, dumpsters, a tree
    for n in 0..7 { s.put("city/fire_stair", 17., -51.6, 0., Y::Abs(16. + 4. * n as f32), 1.0, WHITE) } for (m, x, z, yaw) in [("dumpster", 27.5, -52., 0.), ("crate_stack", 11.45, -73., 0.3), ("pallet", 14.6, -73.2, 0.1), ("van", 23., -66., 0.3), ("barrel", 28.6, -73.6, 0.)] { inside(s, m, x, z, yaw, if m == "pallet" { 15.9 } else { 15.95 }) } tree(s, 13., -62., 15.95);
    for n in 0..3 { s.put("city/fire_stair", 23., -73.4, S, Y::Abs(16. + 4. * n as f32), 1.0, WHITE) }
    gap(s, 7.6, -65., false, 2.7, -61.55, N); gap(s, 20., -77.2, true, 23.45, -82.3, W);
    // the corner tower and its three flights
    s.put("city/tower_step", 5., -80., 0., Y::Abs(LEVEL), 1.0, WHITE); s.put("city/fire_stair", 11.1, -80., E, Y::Abs(LEVEL), 1.0, WHITE); for n in 1..3 { s.put("city/fire_stair", 6.5, -82.2, E, Y::Abs(LEVEL + 4. * n as f32), 1.0, WHITE) }
    // roof street: pavilions break the line at both ends of the front
    for (x, z) in [(5., -45.), (35., -45.), (35., -80.)] { s.put("city/pavilion", x, z, 0., Y::Abs(LEVEL), 1.0, WHITE) } roof_things(s, &[(14., -47.5, 0.), (9.5, -46., 1.), (2.4, -72.6, 0.)]); for (m, x, z, yaw) in [("planter", 27., -81., W), ("solar_panel", 5., -56., 0.), ("solar_panel", 5., -59.5, 0.), ("bench", 19., -48.6, 0.), ("crate_wood", 15.2, -43.2, 0.4), ("picnic_table", 31.2, -47.6, 0.3), ("sofa", 18.4, -44., S), ("armchair", 21., -43.6, W), ("table", 18.4, -42.4, 0.), ("bench", 31.4, -57.4, W), ("trough", 32.4, -64.4, W), ("trough", 32.4, -67.4, W), ("farm/hen_run", 5.4, -52.4, 0.), ("washing_line", 30., -82.4, 0.), ("crate_wood", 38., -70.6, 0.3), ("crate_stack", 38.2, -74.2, 0.2), ("barrel", 31.6, -73.8, 0.)] { inside(s, m, x, z, yaw, LEVEL) }
    // two roof gardens at the band: somebody sleeps in the one, tomatoes in the other
    for (m, x, z, yaw) in [("tent", 4.6, -67.2, E), ("crate_wood", 1.6, -64.4, 0.3), ("chair", 7.6, -67.8, 2.2), ("greenhouse", 18.2, -80.4, 0.), ("planter", 16.4, -76.6, 0.), ("planter", 19., -76.6, 0.)] { inside(s, m, x, z, yaw, BAND) }
    s.put("city/kiosk", 23.6, -43., S, Y::Abs(LEVEL), 1.0, WHITE);
    // four tanks in a row; three stand on a slab, the last has no bottom and keeps the bell that is missing in the tower
    for (i, z) in [-54.0f32, -60.5, -67., -73.5].into_iter().enumerate() { s.put("city/tank", 35., z, W, Y::Abs(LEVEL), 1.0, WHITE); if i < 3 { kit(s, "floor", 35., z, 0., LEVEL + 3.35) } } s.put("city/bell", 35., -73.5, W, Y::Abs(LEVEL + 6.52), 1.0, WHITE);
    // over the tram street: the lamp crew's bridge, and an older one that ends in the air
    crossing(s); roof_cover(s, 21.5, -47., 1.);

    for (k, x, z, y) in [(LootKind::Chest, 33.5, -47.8, 16.), (LootKind::AmmoBox, 20., -49., 16.), if halls_on() { (LootKind::Chest, 5., -82.2, 16.) } else { (LootKind::Chest, 4., -80., 16.) }, (LootKind::Floor, 20., -49.4, 20.), (LootKind::AmmoBox, 30., -49.4, 20.), (LootKind::Floor, 35., -72., 20.), (LootKind::Floor, 6., -70., 24.), (LootKind::Chest, 36., -56., 24.), (LootKind::Floor, 20., -46., LEVEL), (LootKind::Chest, 35., -73.5, LEVEL), (LootKind::Floor, 20., -68., 15.95)] { s.p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0., y: Some(y) }) }
}
/// Off = the print works as it was, its locker where it stood. Waits until the street is light enough (docs/ORDERS.md).
const HALLS_ON: bool = true;
/// PAL_NO_HALLS in the environment leaves them out for one start: Performance measures both ways with the same program.
fn halls_on() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| HALLS_ON && std::env::var_os("PAL_NO_HALLS").is_none()) }
/// Ground floor of the print works behind the machine hall, each part with its trade. Every hall has cover at three heights, one lamp, and one wall of boards that a few blows open.
fn halls(s: &mut Site) {
    for (k, x, z) in [(LootKind::Floor, 17.5, -82.4), (LootKind::AmmoBox, 27.6, -76.2), (LootKind::Floor, 38.2, -62.5)] { s.p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0., y: Some(16.) }) }
    let mut put = |v: &[(&str, f32, f32, f32)]| for (m, x, z, yaw) in v { s.put(m, *x, *z, *yaw, Y::Abs(16.), 1.0, WHITE) };
    // walls across: a door and a boarded bay each
    put(&[("kit/brick/wall_door", 10., -77.5, E), ("city/hoarding", 10., -82.5, E), ("kit/brick/wall_door", 30., -82.5, E), ("city/hoarding", 30., -77.5, E)]);
    // the printers' own small theatre: a painted board for scenery, a harmonium, costumes, and never enough benches
    put(&[("city/hoarding", 5., -83.8, S), ("room/rug_kelim", 3.6, -82., 0.), ("room/rug_kelim", 6.4, -82., 0.), ("room/puppet_theatre", 1.6, -82.6, S - 0.3), ("room/harmonium", 8.6, -81.6, S + 0.5), ("room/cello", 7.4, -83., S), ("clutter/floor_lamp", 9.2, -83.4, 0.), ("room/wardrobe", 9.5, -74.2, W), ("room/ticket_desk", 7., -71.6, S),
        ("clutter/bench", 3.6, -78.8, N), ("clutter/bench", 6.8, -78.8, N), ("clutter/bench", 3.6, -76., N), ("clutter/bench", 6.8, -75.9, N + 0.06), ("clutter/bench", 3.7, -73.4, N - 0.1), ("room/book_pile", 5.2, -76., 0.4)]);
    // drawing office of the island's survey: tables at the windows, chart chests down the middle, the big chart on its easel
    put(&[("room/drafting_table", 12.4, -83., S), ("room/drafting_table", 21.6, -83., S), ("room/drafting_table", 25.4, -83., S), ("clutter/chair", 12.4, -81.7, 0.), ("clutter/chair", 21.6, -81.7, 0.2), ("clutter/chair", 25.8, -81.6, -0.4), ("clutter/bookshelf", 14.6, -79.8, 0.), ("room/chart_chest", 16.1, -79.8, 0.), ("room/chart_chest", 21.2, -79.8, S), ("clutter/bookshelf", 22.7, -79.8, S), ("room/instrument_desk", 26.6, -79.4, W),
        ("room/globe", 19.4, -79.8, 0.4), ("room/easel", 28.2, -83.4, S - 0.6), ("room/rug_runner", 17.5, -77.4, 0.), ("room/letter_rack", 12., -75.8, N), ("room/telescope", 22.6, -76., 2.4), ("clutter/floor_lamp", 19.6, -76., 0.)]);
    // bell foundry in the wing that has no window: the bell for the tower's empty beam is cast, and nobody has measured the door
    put(&[("clutter/pallet", 36.4, -61.4, 0.1), ("clutter/barrel", 38.8, -59.8, 0.), ("clutter/barrel", 39., -60.6, 0.), ("room/iron_stove", 38.9, -67.6, W), ("room/iron_stove", 38.9, -69.2, W), ("clutter/wheelbarrow", 35.6, -68.4, 0.9), ("room/engine_stand", 32., -57.6, 0.3), ("room/workbench", 39.3, -55.2, W), ("room/workbench", 39.3, -57.2, W), ("clutter/crate_stack", 32., -67.6, W), ("clutter/shelf_store", 33., -73.6, W), ("clutter/crate_wood", 36.4, -73.2, 0.4), ("clutter/crate_wood", 35.4, -56.4, 0.2), ("clutter/pallet", 36.8, -71., 0.), ("city/work_lamp", 31., -60., -0.89),
        ("room/workbench", 39.3, -80., W), ("clutter/crate_stack", 37.4, -83.4, 0.1), ("clutter/pallet", 34.6, -79., 0.2), ("clutter/barrel", 38.9, -77.2, 0.), ("clutter/barrel", 31.2, -51.6, 0.), ("clutter/crate_wood", 38.6, -52., 0.2)]);
    s.put("city/bell", 35.4, -63.6, 0.2, Y::Abs(19.02), 1.0, WHITE);
}
/// Cover for a crouching player, against the tower in the east and against the block across the street (`f` = -1 looks north, 1 south).
fn roof_cover(s: &mut Site, x: f32, z: f32, f: f32) {
    s.put("city/hoarding", x, z + f * 1.6, if f < 0. { N } else { S }, Y::Abs(LEVEL), 1.0, HOARD[0]); s.put("city/hoarding", x + 2.7, z - f * 0.7, W, Y::Abs(LEVEL), 1.0, HOARD[1])
}
/// Two ways over the tram street at roof height. The bridge is whole; the other pair stands 2 m back and leaves four metres to jump.
fn crossing(s: &mut Site) { for (x, back) in [(27.5f32, 0.0f32), (12.5, 2.0)] { s.put("city/gangway", x, -40. - back, S, Y::Abs(LEVEL), 1.0, WHITE); s.put("city/gangway", x, -20. + back, N, Y::Abs(LEVEL), 1.0, WHITE) } }
/// Chimneys, coolers and aerials: cover on the roof street.
fn roof_things(s: &mut Site, at: &[(f32, f32, f32)]) { for (n, (x, z, k)) in at.iter().enumerate() { if *k < 0.5 { kit(s, "chimney", *x, *z, 0., LEVEL); kit(s, "aerial", x + 2.6, z + 1., 0.4, LEVEL) } else { kit(s, "cooler", *x, *z, n as f32, LEVEL); kit(s, "vent_roof", x - 2.4, z + 0.6, 0., LEVEL) } } }

/// Station hall: an arcade on the street, then one glass-roofed hall in the court where the trams end.
fn station(s: &mut Site) {
    let b = Block { x: 0., z: -20., nx: 8, nz: 9, y: 16., cut: |i, j| (2..6).contains(&i) && (2..7).contains(&j), low: |i, j| (i < 2 && (4..6).contains(&j)) || (j >= 7 && (5..7).contains(&i)) };
    let track = |j: i32| (3..6).contains(&j);
    let wall = |e: &Edge, n: i32| -> &'static str { match (e.court, e.side) {
        (false, 0) => if n == 0 { "city/arcade" } else if n == 1 && (e.i == 3 || e.i == 4) { "wall_wide.b" } else { "wall_window2.b" },
        (false, 1) => match (e.j, n) { (0, 0) | (3..=5, 0) => "city/arcade", (_, 0) => "wall_window.b", _ => "wall_window2.b" },
        (false, 3) => match (e.j, n) { (_, 0) => "wall.b", (1, 1) | (6, 1) => "wall_door.b", (4, 1) => "wall_wide.b", _ => "wall_window2.b" },
        (false, _) => if n == 0 && (e.i == 1 || e.i == 6) { "wall_door.b" } else { "wall_window.b" },
        _ => match (e.side, n) { (2, 0) if e.j == 1 => "city/arcade", (3, 0) if track(e.j) => "city/arcade", (_, 0) => if e.j == 4 || e.i == 3 { "wall_door.b" } else { "wall_window2.b" }, (_, 1) if e.i == 4 && e.j == 1 => "wall_wide.b", _ => "wall_window2.b" } } };
    let floor = |i: i32, j: i32, n: i32| -> (&'static str, f32) { match n { 0 if i < 2 && track(j) => VOID, 1 if (i, j) == (7, 3) => ("floor_stairwell", 0.), 2 if (i, j) == (0, 2) => ("floor_stairwell", 0.), _ => FLOOR } };
    let front = |e: &Edge| -> (&'static str, u32) { if e.court { return ("city/back", 0xD9C39C) } match e.side { 1 if e.j == 1 => ("city/back", BUFF), 3 if e.j == 2 => ("city/back", BUFF), /* the other two fire stairs */ 0 => (["city/front_c", "city/front_c", "city/front_b", "city/front_a", "city/front_a", "city/front_b", "city/front_c", "city/front_c"][(e.i & 7) as usize], if (2..6).contains(&e.i) { MILK } else { BUFF }), 2 if e.i == 3 || e.i == 4 => ("city/back", BUFF) /* the fire stair ends here: no cornice, no balustrade */, 2 => ("city/front_a", BUFF), _ => (if e.j % 3 == 1 { "city/front_b" } else { "city/front_a" }, if e.j < 5 { BUFF } else { PLUM }) } };
    raise(s, &b, &Look2 { wall: &wall, floor: &floor, front: &front });
    let (x, z) = b.at(7, 3); kit(s, "stairs", x, z, 0., 16.); let (x, z) = b.at(0, 2); kit(s, "stairs", x, z, 0., 20.);
    for i in 0..8 { for j in 0..2 { let (x, z) = b.at(i, j); s.put("city/flags", x, z, 0., Y::Abs(16.), 1.0, WHITE) } }
    for (m, x, z, yaw, t) in [("planter", 5., -19.2, 0., WHITE), ("table", 8.4, -18.3, 0.3, WHITE), ("chair", 7.4, -18.5, E, WHITE), ("chair", 9.5, -18.1, W, WHITE), ("table", 12., -18.6, 0., WHITE), ("chair", 11., -18.5, E, WHITE), ("market_stall", 20.2, -17.6, N, mesh::rgb(CORAL)), ("crate_wood", 23.2, -18.6, 0.3, WHITE), ("barrel", 24.2, -18.8, 0., WHITE), ("bench", 28.6, -16.1, N, WHITE), ("trash_can", 30.6, -15.9, 0., WHITE), ("planter", 35., -19.2, 0., WHITE), ("shelf_store", 3., -15.6, N, WHITE), ("mailbox", 13.6, -15.7, N, WHITE), ("crate_stack", 38.2, -16.4, 0.2, WHITE)] { s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(16.02), 1.0, t) }
    // the shops of the arcade: glazed wall one bay in, the middle open to the hall
    for (i, m) in [(0, "wall_window.b"), (1, "wall_door.b"), (6, "wall_door.b"), (7, "wall_door.b")] { kit(s, m, 2.5 + 5. * i as f32, -15., 0., 16.) }
    for i in 0..5 { s.put("city/vault", 20., -7.5 + 5. * i as f32, 0., Y::Abs(BAND), 1.0, WHITE) } s.put("city/clock", 20., -20.28, N, Y::Abs(30.4), 1.0, WHITE);
    for x in [-5., 5., 15., 25.] { s.put("city/street", x, 2.5, 0., Y::Abs(15.93), 1.0, WHITE) } for i in 0..4 { let x = 12.5 + 5. * i as f32; for (z, yaw) in [(-5.5, S), (-8.2, S), (10.5, N), (13.2, N)] { s.put("city/pavement", x, z, yaw, Y::Abs(16.02), 1.0, WHITE) } }
    s.put("city/tram", 21., 4.1, 0., Y::Abs(15.95), 1.0, WHITE); s.put("city/kiosk", 26.5, -8., N, Y::Abs(16.02), 1.0, WHITE);
    for (m, x, z, yaw, y) in [("bench", 14., -8.6, 0., 16.02), ("bench", 18.5, -8.6, 0., 16.02), ("bench", 14., 13., S, 16.02), ("bench", 24., 13., S, 16.02), ("trash_can", 16.3, -8.6, 0., 16.02), ("planter", 11., -4.6, 0., 16.02), ("planter", 29., 9.4, 0., 16.02), ("counter", 3., -12.6, 0., 16.), ("shelf_store", 6.4, -11., W, 16.), ("counter", 36.5, -12.6, 0., 16.), ("shelf_store", 33., -11., E, 16.), ("crate_stack", 4., 22., 0.2, 16.), ("desk", 20., -17.8, N, 20.), ("bookshelf", 14., -10.6, S, 20.), ("sofa", 27., -10.8, S, 20.), ("table", 5., -16., 0.2, 20.), ("cabinet", 36., 23.6, S, 20.), ("desk", 20., 20., 0., 20.), ("bed", 5., 12., 0., 24.), ("crate_wood", 36., 10., 0.3, 24.)] { s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(y), 1.0, WHITE) }
    for n in 0..7 { let y = 16. + 4. * n as f32; s.put("city/fire_stair", 20., 26.55, S, Y::Abs(y), 1.0, WHITE); s.put("city/fire_stair", -1.55, -12.5, W, Y::Abs(y), 1.0, WHITE); if n > 0 { s.put("city/fire_stair", 41.55, -7.5, E, Y::Abs(y), 1.0, WHITE) } }
    gap(s, 7.6, 5., false, 2.7, 8.45, N); gap(s, 30., 17.4, true, 26.55, 22.3, E); s.put("city/tower_dome", 5., 20., 0., Y::Abs(LEVEL), 1.0, WHITE); s.put("city/fire_stair", 10.9, 20., E, Y::Abs(LEVEL), 1.0, WHITE);
    for (m, x, z, yaw) in [("hedge", 1.2, 2.6, W), ("bench", 5.4, 1.4, S), ("table", 4.6, 4.2, 0.2), ("chair", 3.4, 4.2, E), ("chair", 5.8, 4.4, W), ("tent", 32.6, 21.2, E), ("crate_wood", 29.6, 23.4, 0.3), ("planter", 31., 16.2, 0.), ("planter", 33.6, 16.2, 0.), ("planter", 28.4, 16.2, 0.), ("wheelbarrow", 29.8, 19.6, 0.7)] { s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(BAND), 1.0, WHITE) }
    for (x, z) in [(5., -15.), (35., -15.)] { s.put("city/pavilion", x, z, 0., Y::Abs(LEVEL), 1.0, WHITE) } roof_things(s, &[(6.4, -2.6, 1.), (35., 8.4, 0.)]); kit(s, "chimney", 19.6, -11.2, 0., LEVEL); s.put("city/tank", 23.4, -13.6, S, Y::Abs(LEVEL), 1.0, WHITE); kit(s, "floor", 23.4, -13.6, 0., LEVEL + 3.35); roof_cover(s, 34., -6.8, -1.); for (m, x, z, yaw) in [("picnic_table", 18., -13., 0.2), ("planter", 21.4, -16.8, 0.), ("planter", 16.6, -16.8, 0.), ("solar_panel", 34.2, -2.4, 0.), ("solar_panel", 34.2, 0.7, 0.), ("greenhouse", 20., 20.5, W), ("planter", 13.8, 23., W), ("crate_stack", 7.4, -5.6, 0.3), ("hedge", 23.2, -17.4, 0.), ("chair", 9.6, -15.4, E), ("antenna_dish", 38., 21.6, 1.2), ("hedge", 5., -8., W), ("market_stall", 26., -12.2, S), ("trough", 23.6, 22.4, 0.), ("washing_line", 35., 3.6, W)] { s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(LEVEL), 1.0, WHITE) }
    // two of the tram crew sleep up here all summer: a bed on each side of the pavilion's door, out of the way of whoever lands from the footbridge (x 10 to 15 stays free)
    for (m, x, z, yaw) in [("clutter/bed", 29.25, -18.1, W), ("clutter/bed", 29.25, -11.9, W), ("city/night_crate", 29.75, -16.85, W), ("clutter/rug", 27.2, -15., W), ("plain/deck_chair", 25.3, -17.4, S + 0.15), ("plain/deck_chair", 27.1, -17.4, S - 0.15), ("city/sun_umbrella", 26.2, -17.7, 0.), ("clutter/washing_line", 25.8, -19.1, 0.)] { s.put(m, x, z, yaw, Y::Abs(LEVEL), 1.0, WHITE) }
    for (k, x, z, y) in [(LootKind::Chest, 37., -8., 16.), (LootKind::Floor, 20., -9.5, 16.02), (LootKind::AmmoBox, 11.5, 14., 16.02), (LootKind::Floor, 4., -17.5, 16.), (LootKind::Chest, 34., 21., 16.), (LootKind::Floor, 23., -13., 20.), (LootKind::AmmoBox, 36., -4., 20.), (LootKind::Chest, 5., 5., 24.), (LootKind::Floor, 14., 21., 24.), (LootKind::Floor, 20., -15.5, LEVEL)] { s.p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0., y: Some(y) }) }
}

/// Loose things on the ground, tinted: (mesh, x, z, yaw, colour).
type Thing = (&'static str, f32, f32, f32, u32);
fn lay(s: &mut Site, v: &[Thing]) { for (m, x, z, yaw, c) in v { s.put(m, *x, *z, *yaw, if m.starts_with("car_") || *m == "van" { Y::Tilt } else { Y::Ground }, 1.0, mesh::rgb(*c)) } }
const PLAIN: u32 = 0xFFFFFF;
fn crop(s: &mut Site, x0: f32, z0: f32, x1: f32, z1: f32, kind: Crop, height: f32, rows: f32) { s.p.crops.push(CropField { poly: vec![vec2(x0, z0), vec2(x1, z0), vec2(x1, z1), vec2(x0, z1)], kind, height, rows, gaps: vec![] }) }

/// The square between the town and the terrace: bays painted on the asphalt, most of them taken, bins at the wall.
fn river_square(s: &mut Site) {
    for (z0, n) in [(-86.5f32, 3), (6.5, 6)] { for i in 0..=n { let z = z0 + 3. * i as f32; s.put("clutter/mark_lane", -12.4, z, 0., Y::Abs(15.905), 1.0, WHITE) } }
    lay(s, &[("car_sedan", -12.4, -85., W + 0.03, CORAL), ("car_pickup", -12.2, -79., E, MILK), ("car_sedan", -12.6, 8., E - 0.04, TEAL), ("van", -12.3, 11., W, MILK), ("car_sedan", -12.5, 17., W + 0.05, AMBER), ("dumpster", -5.4, 27.6, N, PLAIN), ("trash_can", -7.4, 27.8, 0., PLAIN), ("trash_can", -8.2, 27.6, 0.4, PLAIN), ("bicycle", -15.9, 21.6, 0.2, PLAIN), ("traffic_cone", -9.4, 14.2, 0., PLAIN)]);
}

/// Six houses on the terrace above the river, and six owners you know by their gardens (north to south): the boat builder, the beekeeper, the cook, the goalkeeper, the sunflower grower, the laundry.
fn six_gardens(s: &mut Site) {
    let row = |w: i32, st: i32, style: &'static str, tint: u32, roof: u32| Bld::new(style, Use::House, w, 2, st, Roof::Gable).tint(tint).roof_tint(roof);
    for (z, b) in [(-72.5f32, row(3, 3, "brick", 0xF3C9A2, 0xD88868).upper("suburb")), (-55., row(2, 2, "suburb", 0xF6D6B8, 0x9FC0A8)), (-40., row(2, 3, "brick", 0xE9B39C, 0xE0A070)), (-5., row(2, 2, "suburb", 0xF2EAD6, 0xD88868)), (12.5, row(3, 3, "brick", 0xF6DCA0, 0xC8A088).upper("suburb")), (30., row(2, 2, "suburb", 0xCFE0C4, 0xE0A070))] { s.bld(-37.5, z, 3, b); s.prop("mailbox", -29.2, z + 2.2, W); s.prop("trash_can", -31.6, z - 4.2, 0.) }
    s.pave(-28.6, -82., -25., 36., Cover::Asphalt); for z in [-62.5f32, -47.5, 2.5, 22.5] { s.pave(-42., z - 1.9, -28., z + 1.9, Cover::Gravel) }
    // wall to the river, balustrade on top; two flights of steps through it
    for z in [-77.0f32, -67., -57., -47., -37., -8., 2., 12., 22., 32.] { s.put(if z == -37. || z == 2. { "city/steps" } else { "city/terrace" }, -52.5, z, W, Y::Abs(11.), 1.0, WHITE) }
    // front gardens to the lane, party fences behind
    s.fence("fence_picket", 2.5, (-29.6, -82.), (-29.6, -34.), &[9.5, 19.5, 27., 34.5, 42.]); s.fence("fence_picket", 2.5, (-29.6, -12.), (-29.6, 35.), &[7., 14.5, 24.5, 34.5, 42.]);
    for (z, m) in [(-82.2f32, "hedge"), (-62.5, "fence_wood"), (-47.5 - 3.4, "hedge"), (-33.4, "hedge"), (-12.2, "hedge"), (3.4 + 2.5, "fence_wood"), (22.5, "hedge"), (36.2, "hedge")] { s.fence(m, 5., (-50.6, z), (-43., z), &[]); }
    lay(s, &[("car_sedan", -34.6, -62.5, E, TEAL), ("van", -35., 22.5, W, AMBER), ("bicycle", -31.4, 2.6, 0.4, PLAIN), ("planter", -31.2, -36.6, W, PLAIN), ("planter", -31.2, -43.4, W, PLAIN), ("bench", -31.4, 9., E, PLAIN), ("lamp_post", -24.8, -66., W, PLAIN), ("lamp_post", -24.8, -46., W, PLAIN), ("lamp_post", -24.8, 0., W, PLAIN), ("lamp_post", -24.8, 26., W, PLAIN),
        // the boat builder: the hull is finished and does not fit through the gap between the houses
        ("desk", -44., -78., E, PLAIN), ("crate_wood", -44.2, -75.4, 0.3, PLAIN), ("barrel", -49.6, -80.4, 0., PLAIN), ("nature/log_a", -48.2, -65.6, 0.1, PLAIN), ("nature/log_a", -48.4, -64.8, 0.06, PLAIN),
        // the beekeeper: four hives in lavender, one chair at a safe distance
        ("beehive", -49.4, -60.4, E, 0xFFF2D8), ("beehive", -49.4, -58.4, E, 0xBFE0DC), ("beehive", -49.4, -56.4, E, 0xF6C8B4), ("beehive", -49.4, -54.4, E, 0xFFF2D8), ("chair", -44., -52.6, W, PLAIN),
        // the cook: one long table and never the same chairs
        ("farm/bunting", -46.4, -36.8, W + 0.1, PLAIN), ("barrel", -43.4, -34.8, 0., PLAIN), ("planter", -50.2, -45.4, 0., PLAIN), ("campfire", -49.8, -34.9, 0., PLAIN),
        // the goalkeeper: a net across the lawn, a hoop on the wall, and the bicycle left in the neighbour's sunflowers
        ("basketball_hoop", -49.6, -6., E, PLAIN), ("bicycle", -46.6, 7.4, 0.6, PLAIN), ("bench", -43.2, -9., W, PLAIN), ("beach_net", -47., -2., 0., PLAIN),
        // the sunflower grower keeps a watchman with a better hat than his own
        ("scarecrow", -48.6, 13.4, E, PLAIN), ("wheelbarrow", -43.8, 7.6, 0.8, PLAIN), ("barrel", -43.4, 20.4, 0., PLAIN),
        // the laundry: the whole terrace hangs here on Mondays
        ("washing_line", -47., 26.2, 0.04, PLAIN), ("washing_line", -47., 29.6, -0.03, PLAIN), ("washing_line", -47., 33., 0.05, PLAIN), ("bathtub", -43.6, 27.8, W, PLAIN), ("trough", -49.8, 24.6, 0., PLAIN)]);
    s.hull(-47.2, -72.6, N + 0.06, 1.2, CORAL); s.put("farm/supper_table", -46.8, -40.4, W, Y::Ground, 0.8, WHITE); for (z, y) in [(-42.4f32, 0.2f32), (-39.4, -0.3)] { s.prop("chair", -48.9, z, E + y) }
    crop(s, -50.8, -61.6, -48.2, -53., Crop::Lavender, 0.6, 0.); crop(s, -50.6, 7., -47.2, 12., Crop::Sunflower, 1.9, 0.); crop(s, -50.6, 15., -47.2, 20.6, Crop::Sunflower, 2.3, 0.);
    // the poster wall greets who comes over the bridge
    for i in 0..3 { s.put("city/hoarding", -47.4 + 5. * i as f32, -32.4 , S + if i == 1 { S } else { 0. }, Y::Abs(15.), 1.0, HOARD[i as usize]) } s.put("city/kiosk", -45.6, -15.4, N, Y::Ground, 1.0, WHITE); s.prop("bench", -40.6, -16.6, N); s.prop("lamp_post", -37.8, -17.4, N);
    // a low wall keeps the gardens off the road
    s.fence("wall_stone", 5., (-36.4, -19.4), (-26.2, -22.4), &[]); s.fence("wall_stone", 5., (-33.6, -33.4), (-28.6, -34.4), &[]);
    for (x, z) in [(-30.8f32, -84.5f32), (-29.8, 38.)] { s.prop("nature/oak_b", x, z, 0.7) }
    for (k, x, z) in [(LootKind::Floor, -49., -79.), (LootKind::Chest, -43.8, 32.), (LootKind::Floor, -48., -4.)] { s.loot(k, x, z, 0.) }
}

/// Down at the river: the ferryman's two boat yards north of the road, south of it a filling station. A car has been pushed up to eight metres before the pump; the driver sits beside it.
fn riverside(s: &mut Site) {
    let cabin = |c: u32, r: u32| Bld::new("cabin", Use::Cabin, 2, 2, 1, Roof::Gable).tint(c).roof_tint(r).porch(); s.bld(-60., -50., 1, cabin(BUFF, 0x9FC0A8)); s.bld(-60., -65., 1, cabin(0xF0D8B8, 0xD88868));
    s.pave(-57.6, -74., -53.6, -20., Cover::Gravel); s.hull(-68., -41., N + 0.1, 1.3, 0xF4EBD3); s.hull(-67.6, -70., W + 0.2, 1.1, TEAL);
    lay(s, &[("boat_small", -69.4, -52., 0.5, AMBER), ("desk", -64.4, -42.4, W, PLAIN), ("barrel", -65., -38., 0., PLAIN), ("barrel", -64.4, -38.8, 0., PLAIN), ("pallet", -66., -56.6, 0.3, PLAIN), ("crate_stack", -64., -56., 0.2, PLAIN), ("picnic_table", -68.4, -60.4, 0.2, PLAIN), ("rope_coil_heavy", -63.8, -73., 0., PLAIN), ("washing_line", -61., -57.6, 0., PLAIN), ("car_pickup", -55.6, -61., N, CORAL), ("lamp_post", -58.2, -34.4, W, PLAIN)]);
    s.fence("fence_wood", 5., (-71., -75.5), (-54., -75.5), &[]); s.fence("farm/fence_rail", 5., (-71.4, -75.), (-71.4, -34.), &[7.5, 22.5, 32.5]);
    // filling station
    s.pave(-72., -11., -53., 9., Cover::Asphalt); s.pave(-57.6, -22., -53.4, -10., Cover::Asphalt); s.pave(-57.6, 9., -53.4, 36., Cover::Gravel);
    lay(s, &[("gas_canopy", -63., -1., W, PLAIN), ("gas_pump", -65.4, -1., W, PLAIN), ("gas_pump", -60.6, -1., E, PLAIN), ("car_sedan", -56.2, -7.4, S - 0.5, AMBER), ("traffic_cone", -54.6, -10., 0., PLAIN), ("chair", -54.4, -6.6, W, PLAIN), ("dumpster", -70.4, 19.4, E, PLAIN), ("trash_can", -57.6, 7.4, 0., PLAIN), ("billboard", -69.6, -13., W - 0.3, PLAIN), ("van", -69., 3.6, N, MILK), ("crate_stack", -54.6, 31., 0.2, PLAIN), ("barrel", -56., 21.4, 0., PLAIN), ("barrel", -56.6, 22.2, 0., PLAIN), ("car_pickup", -69.6, 27.5, E, TEAL), ("pallet", -69.6, 34., 0.2, PLAIN), ("lamp_post", -71., -8., E, PLAIN)]);
    // whoever comes off the bridge finds a wall end, a cart or a hedge on both sides, and a finger post where the lanes leave the road
    s.fence("wall_stone", 5., (-77., -26.), (-62., -27.2), &[]); s.fence("wall_stone", 5., (-77., -14.4), (-62., -15.8), &[]); s.fence("hedge", 5., (-52.6, -28.6), (-47.6, -29.6), &[]);
    lay(s, &[("farm/hay_cart", -66.4, -31., 0.5, PLAIN), ("hand_cart", -60.4, -12.6, 1.9, PLAIN), ("barrel", -61.6, -29.6, 0., PLAIN), ("finger_post", -58.9, -27.2, 0.3, PLAIN), ("sign_road", -52.6, -16.4, E, PLAIN), ("lamp_post", -58.8, -15.2, N, PLAIN)]);
    s.bld(-62.5, 15., 0, Bld::new("modern", Use::Shop, 3, 2, 1, Roof::Flat).roof_access().accent(CORAL)); s.bld(-62.5, 30., 1, Bld::new("industrial", Use::Garage, 2, 2, 1, Roof::Shed).tint(0xE6DCC8).accent(TEAL));
    s.fence("fence_wood", 5., (-72., 37.), (-54., 37.), &[]);
    for (k, x, z) in [(LootKind::Floor, -66.6, -48.), (LootKind::Chest, -62., -73.), (LootKind::AmmoBox, -58., 5.6), (LootKind::Floor, -70., 31.)] { s.loot(k, x, z, 0.) }
}

/// Hay meadow north of the log houses, baled this morning. One bale got away: it rolled down the slope, through the wall, and lies at the water's side of the gap.
fn hay_meadow(s: &mut Site) {
    crop(s, -54., -107., -20., -86.6, Crop::Stubble, 0.16, 0.2);
    s.fence("wall_stone", 5., (-56.4, -109.), (-56.4, -79.), &[17.5]); s.fence("wall_stone", 5., (-55., -109.6), (-25., -109.6), &[17.5]); s.fence("wall_stone", 5., (-18., -88.), (-18., -78.), &[]);
    lay(s, &[("hay_round", -73.6, -91.2, 1.2, PLAIN), ("hay_round", -45., -95.4, 0.3, PLAIN), ("hay_round", -50.4, -104., 0.1, PLAIN), ("hay_round", -38., -100.6, 0.4, PLAIN), ("hay_round", -26.6, -104.4, 0.2, PLAIN), ("hay_round", -51.6, -93., 0.2, PLAIN), ("hay_round", -44.2, -94., 0.5, PLAIN), ("hay_round", -32.4, -91.6, 0.1, PLAIN), ("hay_round", -21.4, -96.4, 0.3, PLAIN),
        ("hay_round", -52.8, -84.2, 0.2, PLAIN), ("hay_round", -38.6, -83.4, 0.4, PLAIN), ("bale_stack", -50., -83.6, 0.1, PLAIN), ("trough", -20.4, -83., 0., PLAIN)]);
    s.loot(LootKind::Floor, -48., -86.6, 0.); s.loot(LootKind::AmmoBox, -34.6, -90.4, 0.);
}

/// Goods yard behind the print works: paper rolls come in, packed sheets go out. One shed, containers, a wire fence towards the hills.
fn goods_yard(s: &mut Site) {
    s.pave(-13., -108., 61., -90., Cover::Gravel); s.bld(5., -100., 2, Bld::new("industrial", Use::Warehouse, 4, 2, 1, Roof::Shed).tint(0xE8D8C0).accent(CORAL)); s.bld(52.5, -100., 2, Bld::new("brick", Use::Warehouse, 3, 2, 2, Roof::Gable).tint(0xF0DCC4).roof_tint(0xC8A088));
    lay(s, &[("shipping_container", 22., -104., W, TEAL), ("shipping_container", 29., -104.2, W + 0.02, AMBER), ("container_open", 25., -98.4, W - 0.04, CORAL), ("shipping_container", 37.6, -101., 0.03, MILK), ("crate_stack", 18.6, -94.4, 0.2, PLAIN), ("crate_stack", 32., -94., 0.6, PLAIN), ("pallet", 28.4, -93.6, 0.1, PLAIN), ("barrel", -7.4, -99., 0., PLAIN), ("barrel", -7.8, -98., 0., PLAIN), ("hand_trolley", 16.4, -97., 0.4, PLAIN), ("van", 12., -92.4, W, AMBER), ("car_pickup", 42., -94., E + 0.1, TEAL), ("lamp_post", -11.4, -92., E, PLAIN), ("lamp_post", 33.6, -91.6, S, PLAIN), ("north/brick_stack", 40.4, -107., 0., PLAIN), ("north/brick_stack", 42.4, -107., 0.05, PLAIN)]);
    s.fence("fence_chain", 5., (-13., -109.), (62., -109.), &[17.5, 52.5]); s.fence("fence_chain", 5., (-13.4, -109.), (-13.4, -91.), &[]); s.fence("fence_chain", 5., (62., -109.), (62., -91.), &[]);
    for x in [46., 56.] { s.put("city/terrace", x, -90., N, Y::Abs(16.), 1.0, WHITE) }
    for (k, x, z) in [(LootKind::Chest, 25., -101.6), (LootKind::Floor, -9., -104.)] { s.loot(k, x, z, 0.) }
}

/// Where the line ends: the tram shed south of the street, three houses in a row north of it, and two homes along the bay road.
fn east_end(s: &mut Site) {
    s.bld(132.5, 5., 0, Bld::new("brick", Use::Warehouse, 3, 4, 2, Roof::Gable).tint(0xE8B8A0).roof_tint(0xE0A070)); s.put("city/street", 132.5, -12., W, Y::Abs(23.93), 1.0, WHITE); s.put("city/tram", 132.5 + 1.6, -12.2, W, Y::Abs(23.95), 1.0, WHITE);
    let row = |w: i32, st: i32, style: &'static str, tint: u32, roof: u32| Bld::new(style, Use::House, w, 2, st, Roof::Gable).tint(tint).roof_tint(roof);
    s.bld(130., -50., 1, row(2, 3, "brick", 0xF6DCA0, 0xD88868).upper("suburb")); s.bld(130., -62.5, 1, row(3, 2, "suburb", 0xE9B39C, 0x9FC0A8)); s.bld(130., -77.5, 1, row(2, 2, "brick", 0xF3E0C4, 0xE0A070));
    s.home(157., -48., 2, super::house(3).tint(0xF3C9A2), 1.2, 5., 5., super::Fence::Picket, super::Yard::Swings); s.home(157., -11., 0, super::house(0).tint(0xF2EAD6), 1.2, 5., 5., super::Fence::Hedge, super::Yard::Hoop);
    lay(s, &[("lamp_post", 121.4, -17.6, N, PLAIN), ("crate_stack", 123.2, -7., 0.2, PLAIN), ("barrel", 122.6, -3., 0., PLAIN), ("barrel", 122.8, -2., 0., PLAIN), ("pallet", 122.8, 5., 0.1, PLAIN), ("bench", 128., -17.6, N, PLAIN), ("dumpster", 122.4, 13., E, PLAIN), ("car_sedan", 139.4, -56., N, AMBER), ("washing_line", 139., -66., W, PLAIN), ("picnic_table", 139., -75., 0.2, PLAIN), ("billboard", 146., -40.6, E - 0.3, PLAIN), ("car_pickup", 130., 21., W, TEAL), ("crate_stack", 136.4, 20., 0.4, PLAIN)]);
    s.fence("fence_wood", 5., (142., -87.), (142., -42.), &[22.5]); s.fence("hedge", 5., (142., -17.), (142., 28.), &[27.5]);
    for (k, x, z) in [(LootKind::Floor, 138.6, -70.), (LootKind::AmmoBox, 123., 9.)] { s.loot(k, x, z, 0.) }
}

/// Allotments below the wall behind the station. The hens have got out of the first plot and eaten their way through the second; the scarecrow of the third has gone to fetch them.
fn allotments(s: &mut Site) {
    for i in 0..5 { let x = -19. + 10. * i as f32; s.put(if i == 2 { "city/steps" } else { "city/terrace" }, x, 32.6, S, Y::Abs(12.), 1.0, WHITE) }
    s.pave(0., 25., 32., 32.4, Cover::Gravel); s.pave(-1., 34., 3., 56., Cover::Dirt); s.fence("hedge", 5., (-24., 56.6), (30., 56.6), &[25.]); s.fence("farm/fence_rail", 5., (-24.4, 34.), (-24.4, 56.), &[]); s.fence("farm/fence_rail", 5., (30., 34.), (30., 56.), &[12.5]); s.fence("fence_wood", 5., (-23., 46.), (-3., 46.), &[12.5]); s.fence("fence_wood", 5., (5., 46.), (29., 46.), &[7.5]);
    crop(s, -14., 37.6, -3., 45., Crop::Stubble, 0.3, 0.); crop(s, -22.6, 47.4, -12., 55.4, Crop::Maize, 2.0, 0.); crop(s, 6., 37.6, 15.6, 45., Crop::Lavender, 0.6, W); crop(s, 18., 47.4, 28.6, 55.4, Crop::Sunflower, 2.1, W); crop(s, 6., 47.4, 14., 55.4, Crop::Poppy, 0.7, 0.);
    lay(s, &[("farm/hen_run", -20., 39.6, 0.1, PLAIN), ("farm/hens", -13.2, 42., 0.6, PLAIN), ("farm/hens", -7., 40.6, 2., PLAIN), ("farm/hens", 1.2, 43., 1.2, PLAIN), ("scarecrow", 3.6, 39.8, 2.4, PLAIN), ("greenhouse", 22.6, 40.6, 0., PLAIN), ("planter", 18., 38.4, 0., PLAIN), ("planter", 18., 41., 0., PLAIN), ("wheelbarrow_loaded", 3.8, 49., 0.7, PLAIN), ("trough", -3.6, 48.4, W, PLAIN), ("bench", -7.4, 53.8, N, PLAIN), ("barrel", -10., 47.2, 0., PLAIN), ("barrel", 27.6, 38., 0., PLAIN), ("picnic_table", 16.4, 51.4, 0.2, PLAIN), ("nature/oak_b", -6., 51., 0.4, PLAIN)]);
    s.put("farm/lean_to", 23.6, 45., N, Y::Ground, 0.8, WHITE); for (k, x, z) in [(LootKind::Floor, 25.6, 42.8), (LootKind::Chest, -21.4, 44.)] { s.loot(k, x, z, 0.) }
}

/// What a road bridge of `clutter/bridge_segment` needs so that nobody drives past it or into the end of its rails: `a`, `b` = middle of the deck's ends, 60 or 80 m apart, `deck` = its height.
/// Guide beams along both rails, walls at both ends that lead in from the verge, guard stones along the bank from there on: 1.55 m apart, too narrow for a car, wide enough for
/// somebody who walks down to the water. `rise` = the ground 8 m before each end over the deck (-1, 0 or 1 m), `stones` = which ones (first, last) stand right and left of
/// who looks away from the bridge at `a`, then at `b`; the first may be left out where a wall stands already.
pub(super) fn road_bridge(s: &mut Site, a: (f32, f32), b: (f32, f32), deck: f32, rise: [i32; 2], stones: [[(usize, usize); 2]; 2]) {
    let d = (b.0 - a.0, b.1 - a.1); let l = d.0.hypot(d.1); let yaw = d.0.atan2(d.1); // one beam as long as the bridge, because a car that leans on it catches at every joint
    s.put(if l < 70. { "city/bridge_guide" } else { "city/bridge_guide_long" }, (a.0 + b.0) * 0.5, (a.1 + b.1) * 0.5, yaw, Y::Abs(deck), 1.0, WHITE);
    for (k, (at, yaw)) in [(a, yaw), (b, yaw + S)].into_iter().enumerate() {
        s.put(["city/bridge_wing_down", "city/bridge_wing", "city/bridge_wing_up"][(rise[k] + 1).clamp(0, 2) as usize], at.0, at.1, yaw, Y::Abs(deck), 1.0, WHITE); let (sn, cs) = yaw.sin_cos(); let bend = if rise[k] < 0 { -1.25 } else { 0.0 }; // `wing` in region_city.rs has the same
        for (e, (first, last)) in [1.0f32, -1.0].into_iter().zip(stones[k]) { for i in first..=last { let (x, z) = (e * (4.6 + 1.55 * i as f32) + bend, -8.9 - 0.2 * i as f32); s.put("city/guard_stone", at.0 + x * cs + z * sn, at.1 - x * sn + z * cs, yaw, Y::Ground, 1.0, WHITE) } } }
}

/// The river ledge below the bridge deck, and both heads of the bridge: the road is 6.8 m wide, the bridge 5.6 m between its rails.
fn under_the_bridge(s: &mut Site) {
    road_bridge(s, (-140., -20.), (-80., -20.), 11., [-1, 1], [[(1, 12), (1, 9)], [(2, 10), (2, 6)]]);
    // two heaps of old bridge stone on the ledge under the deck: without them the bots take the ledge for the road, and the bridge is cut for every car they drive
    lay(s, &[("stone_heap", -94.6, -20.2, 0.4, PLAIN), ("stone_heap", -92.9, -18.4, 1.9, PLAIN)]);
}

/// Off = the bare banks north and south of the bridge.
const SLOPES_ON: bool = true;
/// PAL_NO_SLOPES in the environment leaves them out for one start, so that both can be measured with the same program.
fn slopes_on() -> bool { static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new(); *ON.get_or_init(|| SLOPES_ON && std::env::var_os("PAL_NO_SLOPES").is_none()) }
/// City bank beside the bridge. North, below the two log houses: a stair to a landing stage, the way up for whoever comes out of the water, and kitchen gardens on dry-stone terraces,
/// cover one above the other. South, below the filling station: three beds against the foot of the bank, and bushes. A bed's `x` is its back edge, `y` its soil, the wall faces the river.
fn river_slopes(s: &mut Site) {
    s.put("city/bank_stair", -74., -47., W, Y::Abs(10.93), 1.0, WHITE);
    for (x, z, y, beans) in [(-73.2, -51.3, 9.6, false), (-73.2, -56.4, 8.7, true), (-73.2, -61.5, 10.1, false), (-77.4, -51.3, 7.3, true), (-77.4, -56.4, 6.35, false), (-77.4, -61.5, 7.8, true), (-81.6, -51.3, 4.1, false), (-81.6, -56.4, 3.3, false), (-76.4, 3.6, 3.3, false), (-76.4, 8.7, 3.7, true), (-76.4, 13.8, 4.3, false)] {
        s.put(if beans { "city/bank_beans" } else { "city/bank_bed" }, x, z, W, Y::Abs(y), 1.0, WHITE) }
    lay(s, &[("nature/bush_a", -85.4, -57.4, 0.4, PLAIN), ("nature/bush_b", -83.6, -62.6, 1.9, PLAIN), ("nature/bush_a", -84.6, -42.6, 2.6, PLAIN), ("nature/bush_c", -79.6, -41.8, 0.9, PLAIN), ("nature/bush_b", -80., 0.4, 0.2, PLAIN), ("nature/bush_a", -81.2, 6.4, 1.4, PLAIN), ("nature/bush_c", -80.4, 17.8, 2.2, PLAIN), ("nature/bush_b", -78.8, 20.8, 0.8, PLAIN),
        ("washing_line", -69.8, -63.4, 0.1, PLAIN), ("wheelbarrow", -71.4, -49.8, 0.8, PLAIN), ("barrel", -72., -44.8, 0., PLAIN)]);
    s.p.loot.push(LootAt { p: vec2(-89.6, -46.), kind: LootKind::Floor, yaw: 0., y: Some(0.55) });
}

/// Harvest, surface and solidity of this region's own meshes (`city/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    use Surface as F; let i = |h: Option<(Resource, f32, u16)>, surface, solid| Some(Info { harvest: h.map(|(res, hp, yield_)| Harvest { res, hp, yield_ }), surface, solid });
    match name { "stakes" => i(Some((Resource::Brick, 600.0, 45)), F::Brick, true),
        "shaft" | "stake_window" | "stake_door" | "stake_end" | "stake_passage" | "stake_cap" | "stake_floor" =>
            i(Some((Resource::Brick, 250.0, 12)), F::Brick, true),
        "stake_flight" | "stake_landing" | "stake_span" | "stake_deck" => i(Some((Resource::Wood, 170.0, 12)), F::Wood, true),
        "stake_beam" | "stake_long_beam" => i(Some((Resource::Metal, 300.0, 20)), F::Metal, true),
        "front_a" | "front_b" | "front_c" | "back" | "quoin" | "tower_step" => i(Some((Resource::Brick, 650.0, 55)), F::Brick, true), "terrace" | "steps" | "street" | "street_up" | "street_foot0" | "street_foot1" | "street_crest0" | "street_crest1" | "tower_dome" | "parapet" | "pavement" | "pavement_up" | "arcade" | "hall_window" => i(None, F::Concrete, true), "bank_fill" => i(None, F::Concrete, true), "pavilion" | "vault" | "fire_stair" | "gangway" | "span" | "tank" | "lever" => i(None, F::Metal, true), "strongroom" => i(None, F::Concrete, true), "strongroom_door" => i(None, F::Metal, true), "bell" => i(Some((Resource::Metal, 300.0, 30)), F::Metal, true),
        "tram" => i(Some((Resource::Metal, 900.0, 90)), F::Metal, true), "press" => i(Some((Resource::Metal, 1200.0, 110)), F::Metal, true), "hoarding" => i(Some((Resource::Wood, 140.0, 18)), F::Wood, true), "tram_pole_n" | "tram_pole_s" => i(Some((Resource::Metal, 160.0, 10)), F::Metal, true), "tram_wire" => i(None, F::Metal, false), "work_lamp" => i(Some((Resource::Metal, 40.0, 5)), F::Metal, true), "tree_grate" => i(None, F::Metal, false), "tree_box" | "tree_grown" => i(Some((Resource::Wood, 200.0, 40)), F::Wood, true), "kiosk" => i(Some((Resource::Wood, 220.0, 30)), F::Wood, true), "clock" => i(None, F::Metal, false), "bridge_wing" | "bridge_wing_up" | "bridge_wing_down" | "bank_stair" | "bank_bed" | "bank_beans" | "guard_stone" => i(None, F::Concrete, true), "bridge_guide" | "bridge_guide_long" => i(None, F::Metal, true), "flags" => i(None, F::Concrete, false), _ => None }
}
