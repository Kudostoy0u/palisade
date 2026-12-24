//! Region `city`: Carillon grown into a city. Area (x; z): 0..340; -170..170. Plan: docs/REGIONS.md. This file belongs to the region's designer.
//! The ground climbs, the roofs do not: every roof stands at `LEVEL`, terraces of the tram street rise 4 m at a time, so blocks get a storey shorter
//! uphill and the roofs join into one street. Everything from `BAND` up is closed (one 5 x 16 m front per bay); below it you can go in.
use super::{AMBER, CORAL, TEAL};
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
    ground(&mut s); street(&mut s); stakes(&mut s); print_works(&mut s); station(&mut s);
    // country roads were drawn for the old town: lead them to the new streets
    for r in &mut s.p.roads { match r.name.as_str() { "bay road" => if let Some(q) = r.pts.last_mut() { *q = vec2(140., -30.) }, "north road" => { r.pts.insert(0, vec2(110., -88.)) } "russet road" => { r.pts.insert(0, vec2(110., 30.)) } _ => {} } }
}

/// Terraces at 16, 20 and 24 m; only the tram street slopes, one storey in 20 m, laid as 1 m strips so the terrain follows exactly.
fn ground(s: &mut Site) {
    let mut rect = |x0: f32, z0: f32, x1: f32, z1: f32, y: f32, blend: f32| s.pad_y((x0 + x1) * 0.5, (z0 + z1) * 0.5, (x1 - x0) * 0.5, (z1 - z0) * 0.5, blend, y);
    rect(-26., -90., 40.4, 32., 16., 13.); rect(40.5, -90., 100.4, 32., 20., 13.); rect(100.5, -90., 142., 32., 24., 13.);
    for (x0, y) in [(40, 16.0f32), (100, 20.0)] { for i in 1..20 { let x = (x0 + i) as f32; rect(x - 0.45, -40.2, x + 0.45, -19.8, y + 0.2 * i as f32 - 0.12, 0.0) } }
    // under the setts the ground lies lower still, or it shows in the grooves of the rails
    for (a, b, y) in [(-19.4, 40.4, 15.86), (60.5, 100.4, 19.86), (120.5, 139.4, 23.86)] { rect(a, -35.6, b, -24.4, y, 0.0) }
    // a pave fades at its own edge and later ones only fill what is left, so the long strips across come first; the seams they leave lie under the setts
    for (a, b) in [(-25., 0.4), (40., 60.), (100., 120.)] { s.pave(a, -88., b, 30., Cover::Asphalt) } s.pave(-25., -40., 142., -20., Cover::Asphalt); s.pave(8., -77., 32., -48., Cover::Asphalt); for (a, b) in [(60., 100.), (120., 140.)] { s.pave(a, -88., b, -40., Cover::Dirt); s.pave(a, -20., b, 30., Cover::Dirt) } s.pave(0., -90., 40., -85., Cover::Gravel);
    s.p.claim("city", vec2(-30., -95.), vec2(145., 40.), false);
}
/// Surface height of the tram street.
fn grade(x: f32) -> f32 { if x < 40. { 16. } else if x < 60. { 16. + (x - 40.) * 0.2 } else if x < 100. { 20. } else if x < 120. { 20. + (x - 100.) * 0.2 } else { 24. } }
fn climbs(x: f32) -> bool { (40. ..60.).contains(&x) || (100. ..120.).contains(&x) }

fn street(s: &mut Site) {
    let abs = |s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, y: f32| s.put(m, x, z, yaw, Y::Abs(y), 1.0, WHITE);
    let mut x = -15.0; while x < 140. { abs(s, if climbs(x) { "city/street_up" } else { "city/street" }, x, -30., 0., grade(x) - 0.08); x += 10. }
    let mut x = -17.5; while x < 140. { let up = climbs(x); let m = if up { "city/pavement_up" } else { "city/pavement" }; abs(s, m, x, -38., if up { 0. } else { S }, grade(x)); abs(s, m, x, -22., 0., grade(x)); x += 5. }
    // cross streets stand on the upper terrace: walls and steps where the hill leaves them, promenade behind
    for (x0, y) in [(40., 16.0f32), (100., 20.0)] { for (z, yaw, out) in [(-40., S, -1.0f32), (-20., N, 1.0)] { abs(s, "city/terrace", x0 + 5., z, yaw, y); abs(s, "city/steps", x0 + if x0 > 50. { 17. } else { 15. }, z, yaw, y);
        for i in 0..4 { abs(s, "city/pavement", x0 + 2.5 + 5. * i as f32, z + out * 2.35, if out < 0. { N } else { S }, y + 4.0) } } }
    // behind the station the lower terrace ends in a bare 4 m bank: two flights of steps instead
    for (x, y) in [(40.3, 16.0f32), (37.06, 13.75)] { abs(s, "city/steps", x, 30.2, W, y) }
    abs(s, "city/pavement", 42.35, 26.85, E, 19.98); // closes the slot between these steps, the station's corner and the last flags: a player fell in and stayed
    // poles, trees and things to stand behind, never more than 18 m apart
    for x in [-12., 8., 28., 48., 68., 88., 126.] { abs(s, "city/tram_poles", x, -30., 0., grade(x)) }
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
    s.put("city/strongroom", 79., -50., S, Y::Abs(19.95), 1.0, WHITE);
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

/// The tower: our own mark, four stakes and a rail, with the tram running through it.
fn stakes(s: &mut Site) {
    let (x, z, y) = (110., -30., 20.0f32); let mut put = |m: &str, dz: f32, yaw: f32, h: f32| s.put(m, x, z + dz, yaw, Y::Abs(y + h), 1.0, WHITE); put("city/stakes", 0., 0., 0.);
    // the closed parts of the shafts; a quarter turn hides the slits, so no two stakes are alike
    for (dz, y, turn) in [(-20.0f32, 8.0f32, 0), (-20., 16., 1), (-20., 27.2, 0), (-7.5, 0., 1), (-7.5, 8., 0), (-7.5, 16., 0), (-7.5, 27.2, 1), (-7.5, 35.2, 0), (-7.5, 43.2, 0), (7.5, 0., 0), (7.5, 8., 1), (7.5, 16., 0), (20., 27.2, 1), (20., 35.2, 0)] { put("city/shaft", dz, turn as f32 * W, y) }
    // four bells, each bolted with its headstock (0.67 m above its origin) under its own beam
    for (dz, beam) in [(-13.75f32, 20.75f32), (-13.75, 34.35), (0.0, 20.35), (13.75, 19.15)] { put("city/bell", dz, 0.0, beam - 0.68) }
    s.put("city/lever", x + 0.35, -10.2, 0., Y::Abs(24.), 1.0, WHITE);
    s.p.loot.push(LootAt { p: vec2(x, -30. + 12.), kind: LootKind::Floor, yaw: 0., y: Some(LEVEL) });
}

/// A block built by hand from 5 m cells. `cut(i, j)` = not built (court or set-back).
struct Block { x: f32, z: f32, nx: i32, nz: i32, y: f32, cut: fn(i32, i32) -> bool }
/// One outside edge of a block: cell, side (0 N, 1 W, 2 S, 3 E), middle of the wall, yaw, and whether it looks into the court.
#[derive(Clone, Copy)]
struct Edge { i: i32, j: i32, side: u8, x: f32, z: f32, yaw: f32, court: bool }
impl Block {
    fn has(&self, i: i32, j: i32) -> bool { i >= 0 && j >= 0 && i < self.nx && j < self.nz && !(self.cut)(i, j) }
    fn at(&self, i: i32, j: i32) -> (f32, f32) { (self.x + 5. * i as f32 + 2.5, self.z + 5. * j as f32 + 2.5) }
    fn cells(&self) -> Vec<(i32, i32)> { (0..self.nz).flat_map(|j| (0..self.nx).map(move |i| (i, j))).filter(|c| self.has(c.0, c.1)).collect() }
    fn edges(&self) -> Vec<Edge> { let mut v = vec![]; for (i, j) in self.cells() { let (x, z) = self.at(i, j); for (side, (a, b)) in [(0, -1), (-1, 0), (0, 1), (1, 0)].into_iter().enumerate() { if self.has(i + a, j + b) { continue } let court = i + a >= 0 && j + b >= 0 && i + a < self.nx && j + b < self.nz; v.push(Edge { i, j, side: side as u8, x: x + 2.5 * a as f32, z: z + 2.5 * b as f32, yaw: side as f32 * W, court }) } } v }
    /// Grid points where the outline turns; `outer` = the convex ones away from the court.
    fn corners(&self) -> Vec<(f32, f32, bool)> { let mut v = vec![]; for j in 0..=self.nz { for i in 0..=self.nx { let q = [self.has(i - 1, j - 1), self.has(i, j - 1), self.has(i - 1, j), self.has(i, j)]; let n = q.iter().filter(|b| **b).count(); if n == 1 || n == 3 || (n == 2 && q[0] == q[3]) { v.push((self.x + 5. * i as f32, self.z + 5. * j as f32, n == 1)) } } } v }
}
fn kit(s: &mut Site, part: &str, x: f32, z: f32, yaw: f32, y: f32) { if part != NONE { let m = if part.contains('/') { part.to_string() } else { format!("kit/brick/{part}") }; s.put(&m, x, z, yaw, Y::Abs(y), 1.0, WHITE) } }

/// What a block is made of below the band; everything above it is the same for all.
struct Look2<'a> { /// wall part for a storey of an edge ("" = open)
    wall: &'a dyn Fn(&Edge, i32) -> &'static str, /// is there a floor at the foot of this storey, and which part with which yaw
    floor: &'a dyn Fn(i32, i32, i32) -> (&'static str, f32), /// closed front of a bay and its colour
    front: &'a dyn Fn(&Edge) -> (&'static str, u32) }
fn raise(s: &mut Site, b: &Block, l: &Look2) {
    let storeys = ((BAND - b.y) / 4.).round() as i32;
    for (c, e) in b.edges().into_iter().enumerate() { for n in 0..storeys { let m = (l.wall)(&e, n); kit(s, m, e.x, e.z, e.yaw, b.y + 4. * n as f32); lived_in(s, m, c * 3 + n as usize, &e, b.y + 4. * n as f32) } let (m, c) = (l.front)(&e); s.put(m, e.x, e.z, e.yaw, Y::Abs(BAND), 1.0, mesh::rgb(c)) }
    for (i, j) in b.cells() { let (x, z) = b.at(i, j); for n in 0..storeys { let (m, yaw) = (l.floor)(i, j, n); kit(s, m, x, z, yaw, b.y + 4. * n as f32); if n == 0 && m != NONE && (i == 0 || j == 0 || i == b.nx - 1 || j == b.nz - 1) { kit(s, "foundation", x, z, 0., b.y - 0.05) } } kit(s, "floor", x, z, 0., BAND); kit(s, "roof_flat", x, z, 0., LEVEL - 0.25) }
    for (x, z, outer) in b.corners() { for n in 0..storeys { kit(s, "corner", x, z, 0., b.y + 4. * n as f32) } if outer { s.put("city/quoin", x, z, 0., Y::Abs(BAND), 1.0, WHITE) } }
}
/// Curtains, blinds, flower boxes and lit rooms in the kit's windows, so that no two neighbours are alike (`k` counts along the front and up).
fn lived_in(s: &mut Site, wall: &str, k: usize, e: &Edge, y: f32) {
    let state = match wall.split('.').next().unwrap_or("") { "wall_window" => ["curtain_wall_window_ns", "", "blind_wall_window_ns", "plant_wall_window", "lit_wall_window_ns", "", "curtain_wall_window_ns", "plant_wall_window"][k % 8], "wall_window2" => ["blind_wall_window2_ns", "", "lit_wall_window2_ns", "blind_wall_window2_ns", ""][k % 5], _ => return };
    if state.is_empty() { return } let c = [[232u8, 108, 84], [248, 238, 214], [236, 186, 92], [148, 184, 150], [92, 124, 168]][(k / 2) % 5]; s.put(&format!("kit/brick/win_{state}"), e.x, e.z, e.yaw, Y::Abs(y), 1.0, c);
}
const FLOOR: (&str, f32) = ("floor", 0.); const VOID: (&str, f32) = (NONE, 0.);

/// Print works: the south wing is one machine hall three storeys high behind glass, the web still threaded. Dock in the west at street level, door in the east one storey up.
fn print_works(s: &mut Site) {
    let b = Block { x: 0., z: -85., nx: 8, nz: 9, y: 16., cut: |i, j| (2..6).contains(&i) && (2..7).contains(&j) };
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
    // court: fire stair to the roof street, dumpsters, a tree
    for n in 0..7 { s.put("city/fire_stair", 17., -51.6, 0., Y::Abs(16. + 4. * n as f32), 1.0, WHITE) } for (m, x, z, yaw) in [("dumpster", 27.5, -52., 0.), ("crate_stack", 11.45, -73., 0.3), ("pallet", 14.6, -73.2, 0.1), ("van", 23., -66., 0.3), ("barrel", 28.6, -73.6, 0.)] { inside(s, m, x, z, yaw, if m == "pallet" { 15.9 } else { 15.95 }) } tree(s, 13., -62., 15.95);
    for n in 0..7 { s.put("city/fire_stair", 23., -73.4, S, Y::Abs(16. + 4. * n as f32), 1.0, WHITE) }
    // roof street: pavilions break the line at both ends of the front
    for (x, z) in [(5., -45.), (35., -45.), (35., -80.)] { s.put("city/pavilion", x, z, 0., Y::Abs(LEVEL), 1.0, WHITE) } roof_things(s, &[(14., -47.5, 0.), (9.5, -46., 1.), (5., -66., 0.)]); for (m, x, z, yaw) in [("greenhouse", 20., -80.5, W), ("planter", 13., -81., W), ("planter", 13., -78., W), ("planter", 27., -81., W), ("solar_panel", 5., -56., 0.), ("solar_panel", 5., -59.5, 0.), ("bench", 19., -48.6, 0.), ("crate_wood", 15.2, -43.2, 0.4), ("picnic_table", 31.2, -47.6, 0.3), ("sofa", 18.4, -44., S), ("armchair", 21., -43.6, W), ("table", 18.4, -42.4, 0.), ("tent", 5., -72., E), ("bench", 31.4, -57.4, W), ("trough", 32.4, -64.4, W), ("trough", 32.4, -67.4, W), ("farm/hen_run", 5.4, -52.4, 0.), ("washing_line", 30., -82.4, 0.), ("crate_wood", 38., -70.6, 0.3), ("crate_stack", 38.2, -74.2, 0.2), ("barrel", 31.6, -73.8, 0.)] { inside(s, m, x, z, yaw, LEVEL) }
    s.put("city/kiosk", 23.6, -43., S, Y::Abs(LEVEL), 1.0, WHITE);
    // four tanks in a row; three stand on a slab, the last has no bottom and keeps the bell that is missing in the tower
    for (i, z) in [-54.0f32, -60.5, -67., -73.5].into_iter().enumerate() { s.put("city/tank", 35., z, W, Y::Abs(LEVEL), 1.0, WHITE); if i < 3 { kit(s, "floor", 35., z, 0., LEVEL + 3.35) } } s.put("city/bell", 35., -73.5, W, Y::Abs(LEVEL + 6.52), 1.0, WHITE);
    // over the tram street: the lamp crew's bridge, and an older one that ends in the air
    crossing(s); roof_cover(s, 21.5, -47., 1.);

    for (k, x, z, y) in [(LootKind::Chest, 33.5, -47.8, 16.), (LootKind::AmmoBox, 20., -49., 16.), (LootKind::Chest, 4., -80., 16.), (LootKind::Floor, 20., -47.5, 20.), (LootKind::AmmoBox, 30., -47.5, 20.), (LootKind::Floor, 35., -72., 20.), (LootKind::Floor, 6., -70., 24.), (LootKind::Chest, 36., -56., 24.), (LootKind::Floor, 20., -46., LEVEL), (LootKind::Chest, 35., -73.5, LEVEL), (LootKind::Floor, 20., -68., 15.95)] { s.p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0., y: Some(y) }) }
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
    let b = Block { x: 0., z: -20., nx: 8, nz: 9, y: 16., cut: |i, j| (2..6).contains(&i) && (2..7).contains(&j) };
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
    for (i, m) in [(0, "wall_window2.b"), (1, "wall_door.b"), (6, "wall_door.b"), (7, "wall_window2.b")] { kit(s, m, 2.5 + 5. * i as f32, -15., 0., 16.) }
    for i in 0..5 { s.put("city/vault", 20., -7.5 + 5. * i as f32, 0., Y::Abs(BAND), 1.0, WHITE) } s.put("city/clock", 20., -20.28, N, Y::Abs(30.4), 1.0, WHITE);
    for x in [-5., 5., 15., 25.] { s.put("city/street", x, 2.5, 0., Y::Abs(15.93), 1.0, WHITE) } for i in 0..4 { let x = 12.5 + 5. * i as f32; for (z, yaw) in [(-5.5, S), (-8.2, S), (10.5, N), (13.2, N)] { s.put("city/pavement", x, z, yaw, Y::Abs(16.02), 1.0, WHITE) } }
    s.put("city/tram", 21., 4.1, 0., Y::Abs(15.95), 1.0, WHITE); s.put("city/kiosk", 26.5, -8., N, Y::Abs(16.02), 1.0, WHITE);
    for (m, x, z, yaw, y) in [("bench", 14., -8.6, 0., 16.02), ("bench", 18.5, -8.6, 0., 16.02), ("bench", 14., 13., S, 16.02), ("bench", 24., 13., S, 16.02), ("trash_can", 16.3, -8.6, 0., 16.02), ("planter", 11., -4.6, 0., 16.02), ("planter", 29., 9.4, 0., 16.02), ("counter", 3., -12.6, 0., 16.), ("shelf_store", 6.4, -11., W, 16.), ("counter", 36.5, -12.6, 0., 16.), ("shelf_store", 33., -11., E, 16.), ("crate_stack", 4., 22., 0.2, 16.), ("desk", 20., -17.8, N, 20.), ("bookshelf", 14., -10.6, S, 20.), ("sofa", 27., -10.8, S, 20.), ("table", 5., -16., 0.2, 20.), ("cabinet", 36., 23.6, S, 20.), ("desk", 20., 20., 0., 20.), ("bed", 5., 12., 0., 24.), ("crate_wood", 36., 10., 0.3, 24.)] { s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(y), 1.0, WHITE) }
    for n in 0..7 { let y = 16. + 4. * n as f32; s.put("city/fire_stair", 20., 26.55, S, Y::Abs(y), 1.0, WHITE); s.put("city/fire_stair", -1.55, -12.5, W, Y::Abs(y), 1.0, WHITE); if n > 0 { s.put("city/fire_stair", 41.55, -7.5, E, Y::Abs(y), 1.0, WHITE) } }
    for (x, z) in [(5., -15.), (35., -15.), (5., 20.)] { s.put("city/pavilion", x, z, 0., Y::Abs(LEVEL), 1.0, WHITE) } roof_things(s, &[(5., 2., 1.), (35., 8.4, 0.)]); kit(s, "chimney", 19.6, -11.2, 0., LEVEL); s.put("city/tank", 23.4, -13.6, S, Y::Abs(LEVEL), 1.0, WHITE); kit(s, "floor", 23.4, -13.6, 0., LEVEL + 3.35); roof_cover(s, 34., -6.8, -1.); for (m, x, z, yaw) in [("picnic_table", 18., -13., 0.2), ("planter", 21.4, -16.8, 0.), ("planter", 16.6, -16.8, 0.), ("solar_panel", 34.2, -2.4, 0.), ("solar_panel", 34.2, 0.7, 0.), ("greenhouse", 20., 20.5, W), ("planter", 13., 20., W), ("crate_stack", 5., -5., 0.3), ("bench", 31.4, -16.6, 0.), ("hedge", 23.2, -17.4, 0.), ("bed", 12.5, -12.6, 0.), ("bed", 14.2, -12.4, 0.12), ("chair", 9.6, -15.4, E), ("antenna_dish", 38., 21.6, 1.2), ("tent", 35., 17., E), ("hedge", 5., -8., W), ("hedge", 5., 10., W), ("market_stall", 26., -12.2, S), ("crate_wood", 31., 21.6, 0.3), ("planter", 26.4, 18.2, 0.), ("planter", 26.4, 20., 0.), ("planter", 26.4, 21.8, 0.), ("trough", 23.8, 17.9, 0.), ("wheelbarrow", 28.4, 20., 0.7), ("washing_line", 35., 3.6, W), ("bench", 9.2, 6.4, E), ("table", 6.8, 14.2, 0.2), ("chair", 5.6, 14.2, E), ("chair", 8., 14.4, W)] { s.put(&format!("clutter/{m}"), x, z, yaw, Y::Abs(LEVEL), 1.0, WHITE) }
    for (k, x, z, y) in [(LootKind::Chest, 37., -8., 16.), (LootKind::Floor, 20., -9.5, 16.02), (LootKind::AmmoBox, 11.5, 14., 16.02), (LootKind::Floor, 4., -17.5, 16.), (LootKind::Chest, 34., 21., 16.), (LootKind::Floor, 23., -13., 20.), (LootKind::AmmoBox, 36., -4., 20.), (LootKind::Chest, 5., 5., 24.), (LootKind::Floor, 14., 21., 24.), (LootKind::Floor, 20., -15.5, LEVEL)] { s.p.loot.push(LootAt { p: vec2(x, z), kind: k, yaw: 0., y: Some(y) }) }
}

/// Harvest, surface and solidity of this region's own meshes (`city/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    use Surface as F; let i = |h: Option<(Resource, f32, u16)>, surface, solid| Some(Info { harvest: h.map(|(res, hp, yield_)| Harvest { res, hp, yield_ }), surface, solid });
    match name { "stakes" | "shaft" | "front_a" | "front_b" | "front_c" | "back" | "quoin" => i(None, F::Brick, true), "terrace" | "steps" | "street" | "street_up" | "pavement" | "pavement_up" | "arcade" | "hall_window" => i(None, F::Concrete, true), "pavilion" | "vault" | "fire_stair" | "gangway" | "tank" | "lever" => i(None, F::Metal, true), "strongroom" => i(None, F::Concrete, true), "bell" => i(None, F::Metal, true),
        "tram" => i(Some((Resource::Metal, 900.0, 90)), F::Metal, true), "press" => i(Some((Resource::Metal, 1200.0, 110)), F::Metal, true), "hoarding" => i(Some((Resource::Wood, 140.0, 18)), F::Wood, true), "tram_poles" => i(Some((Resource::Metal, 160.0, 20)), F::Metal, true), "tree_grate" => i(None, F::Metal, false), "tree_box" | "tree_grown" => i(Some((Resource::Wood, 200.0, 40)), F::Wood, true), "kiosk" => i(Some((Resource::Wood, 220.0, 30)), F::Wood, true), "clock" => i(None, F::Metal, false), "flags" => i(None, F::Concrete, false), _ => None }
}
