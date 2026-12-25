//! Region `kerf`: Kerfwood, The Slipway, the lobby. Area (x; z): -950..-170; -140..130. Plan: docs/REGIONS.md. This file belongs to the region's designer.
//! Kerfwood is a mill yard cut into a hill of golden larch: the yard lies at 24 m, the tree houses hang at 31 m, level with the hill behind them.
use super::{house, Bld, Fence, Roof, Use, Yard, AMBER, BLUE, CORAL, CREAM, MUSTARD, PEACH, TEAL};
use crate::out::Info;
use crate::plan::*;
use pal_core::*;

/// The Slipway with hull K 41 in the frame instead of the four small boats.
const SLIP: bool = true;
const YARD: f32 = 24.0;
/// Wheel ruts, darkened to the ochre of the yard: untinted they read as paving slabs.
const RUT: [u8; 3] = [222, 200, 162];
/// Floor of the tree houses: 7 m over the yard, a drop that costs nothing.
const DECK: f32 = 31.0;

/// Everything this region puts on the island. The Slipway comes first: the lobby stands there.
pub fn region(p: &mut Plan, seed: u64) { super::coast::slipway(p, seed); super::upland::kerfwood(p, seed) }
/// The new layout; `places::NEW_ON` switches it on. `SLIP` keeps the old yard at the Slipway while Kerfwood is new.
pub fn region_new(p: &mut Plan, seed: u64) { if SLIP { slipway(p, seed) } else { super::coast::slipway(p, seed) } kerfwood(p, seed) }

/// Top of the keel of K 41, floor of the pit under it, and the staging, 7 m over the yard.
const KEEL: f32 = 4.55;
const PIT: f32 = 1.5;
const STAGE: f32 = 11.0;
/// A boatyard cut into the hillside. One great hull stands in the frame, ribs only, and the middle of its keel is missing: that log lies on the saw in Kerfwood.
/// Lower yard at 4 m, riggers' terrace at 12 m looking down on it. Three ways through the hull: the pit below, the plank on the keel, the staging along the gunwale.
fn slipway(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "The Slipway", -625., -10., 4., 95., true, seed); s.pad(-10., 0., 46., 45., 9.); s.pad_y(72., 0., 19., 34., 9., 12.);
    s.pave(-54., -26., 30., 26., Cover::Gravel); s.pave(-54., 26., 12., 44., Cover::Dirt);
    hull(&mut s); work(&mut s);
    // the building hall stands on the south side, so that whoever comes through the gate sees the hull at the end of the yard
    s.bld(1., 26., 0, Bld::new("industrial", Use::Warehouse, 6, 4, 2, Roof::Gable).hall(2).roof_tint(0xE8643F)); s.put("crane", -20., -27., W + 0.25, Y::Ground, 1.0, WHITE);
    s.hull(24., 6., N + 0.12, 1.5, TEAL); s.hull(24.5, -3., N - 0.08, 1.15, MUSTARD); s.hull(-46., 27., W + 0.1, 1.5, CORAL);
    // timber for K 41, laid out in the order it is needed: planks, crooks, the last trunk
    for (m, x, z, y) in [("kerf/stack_a", -4., -14., 0.05f32), ("kerf/stack_a", 4.5, -14.6, 0.02), ("kerf/stack_b", -5., 9., -0.06), ("kerf/logs", 8., 8.5, 0.10), ("kerf/trestles", -9., 2.5, 0.3), ("kerf/trestles", 2., -3.5, 1.4), ("kerf/cart", -9., -9., 0.7), ("kerf/crosscut", 11., -7., 0.2), ("kerf/offcuts", -1., 3.5, 0.6), ("kerf/offcuts", -12., -14., 1.9)] { s.put(m, x, z, y, Y::Ground, 1., mesh::rgb(CREAM)) }
    s.bld(0., -34., 2, Bld::new("barn", Use::Garage, 4, 2, 1, Roof::Gable).tint(0xF2D0B0)); s.bld(23., -34., 2, Bld::new("barn", Use::Shop, 2, 3, 2, Roof::Gable).front_gable().tint(0xBFE3DE).accent(CORAL));
    s.bld(-26., 36., 0, Bld::new("cabin", Use::Warehouse, 3, 2, 1, Roof::Gable).tint(0xFFE9C4)); s.bld(25., 34., 1, Bld::new("industrial", Use::Garage, 3, 2, 1, Roof::Flat).roof_access());
    s.row("barrel", -13., 14., 1.1, 0.1, 5, 0.); s.stores(20., 14.); s.stores(-50., -34.); s.row("pallet", 14., -26.5, 1.5, 0., 4, 0.); s.prop("dumpster", 27.5, 19., E); s.prop("container_open", -44., -29., 0.12); s.loot(LootKind::Chest, -44., -29.6, 0.12); s.tint("van", 26., -12., 0.2, mesh::rgb(TEAL)); s.tint("car_pickup", 22.5, -20., E, mesh::rgb(0xECE2CE));
    s.fence("fence_chain", 5., (31., -44.), (31., 24.), &[8., 20., 45.]); s.dock(-54., -34., (-1., 0.), 6, 1, 5); s.dock(-54., 34., (-1., 0.), 8, 1, 6); docks(&mut s);
    s.street(&[(75., 34.), (75., -34.)], 2.9, Cover::Asphalt); s.home(63., -20., 3, house(1).tint(BLUE).accent(CORAL), 1.5, 5., 3., Fence::None, Yard::Workshop); s.home(62., 6., 3, house(3).tint(CREAM).roof_tint(0xC98A6A), 1.5, 5., 3., Fence::None, Yard::Veg); s.home(86., 14., 1, house(2).tint(PEACH).roof_tint(0x8FB0A8), 1.2, 5., 3., Fence::Picket, Yard::Boat);
    s.row("bench", 55.4, -30., 0., 23., 2, W); s.prop("nature/oak_b", 86., -14., 0.4); s.prop("picnic_table", 84., -21., 0.3); s.loot(LootKind::Floor, 84., -24., 0.); s.put("radio_mast", 58., 27., 0., Y::Ground, 0.55, WHITE);
}
/// Hull K 41: 34 m from post to post, nine frames and two ends over an open pit. The third piece of the keel was never delivered.
fn hull(s: &mut Site) {
    s.c = Vec2::ZERO; let (x, z) = (-659.0f32, -10.0f32); let pi = std::f32::consts::PI;
    s.pad_y(x - 3., z, 20., 2.6, 1.3, PIT); s.p.roads.push(Road { pts: vec![vec2(x + 16., z), vec2(x + 24., z)], half: 2.4, cover: Cover::Dirt, pins: vec![(vec2(x + 16., z), PIT - 0.1), (vec2(x + 24., z), 3.9)], bridges: vec![], street: true, name: "pit".into() });
    s.p.roads.push(Road { pts: vec![vec2(x - 22., z), vec2(x - 36., z)], half: 3.0, cover: Cover::Sand, pins: vec![(vec2(x - 22., z), PIT - 0.1), (vec2(x - 36., z), 0.3)], bridges: vec![], street: true, name: "ways".into() }); s.p.ramps.push((vec2(x - 24., z), vec2(x - 70., z), PIT + 0.02, -1.7));
    for i in 0..9 { s.put("kerf/rib", x - 8. + 2. * i as f32, z, 0., Y::Abs(KEEL), 1., WHITE) } for d in [-6.0f32, 6.0] { s.put("kerf/keel", x + d, z, 0., Y::Abs(KEEL), 1., WHITE) } s.put("kerf/hull_end", x + 9., z, 0., Y::Abs(KEEL), 1., WHITE); s.put("kerf/hull_end", x - 9., z, pi, Y::Abs(KEEL), 1., WHITE);
    // staging: the whole north side, a third of the south side, one bridge between them, one stair
    for i in 0..4 { s.put("kerf/staging", x - 9. + 6. * i as f32, z - 7.1, 0., Y::Abs(STAGE), 1., WHITE) } for i in 0..2 { s.put("kerf/staging", x - 9. + 6. * i as f32, z + 7.1, pi, Y::Abs(STAGE), 1., WHITE) } s.put("kerf/stair", x + 12.2, z - 7.1, pi, Y::Abs(STAGE), 1., WHITE); s.put("kerf/bridge_10", x - 7., z, W, Y::Abs(STAGE + 0.1), 1.18, WHITE);
    s.p.loot.push(LootAt { p: vec2(x, z + 0.4), kind: LootKind::Chest, yaw: 0., y: Some(PIT - 0.05) }); s.p.loot.push(LootAt { p: vec2(x - 3.4, z + 7.1), kind: LootKind::Floor, yaw: 0., y: Some(STAGE) });
    s.c = vec2(-625., -10.);
}

/// The way of one plank: out of the steam box, over the bending posts, on to the hull. On the other side of the ship frames 10 to 15 lie ready, two stacks that one can kneel inside.
/// Everything stands at most 12 m from the next thing, so that nobody crosses the yard, the shore or the corner by the sail loft in the open.
fn work(s: &mut Site) {
    s.c = Vec2::ZERO; let pi = std::f32::consts::PI;
    for (m, x, z, y) in [("kerf/steam_box", -656., -24.2, pi + 0.03), ("kerf/bend_form", -671.5, -24.6, pi - 0.06), ("kerf/frame_flat", -654.5, 6., W), ("kerf/frame_flat", -673., 5.4, 0.12), ("kerf/stack_c", -676.5, 26.5, W + 0.06), ("kerf/crosscut", -664.5, 32.6, 0.15)] { s.put(m, x, z, y, Y::Ground, 1., WHITE) }
    s.put("kerf/strake", -655., -10., 0., Y::Abs(KEEL), 1., WHITE);
    // the shore north of the ways: the yard's own boats are out of the water, their nets hang beside them
    for (m, x, z, y, c) in [("quill/boat_up", -680.6, -28.5, 0.35, mesh::rgb(TEAL)), ("quill/boat_up", -680.4, -38.2, -0.2, mesh::rgb(0x4F6F96)), ("lantern/net_rack", -680.8, -33.4, W + 0.1, WHITE), ("quill/boat_up", -680.6, -52.0, 1.1, mesh::rgb(CORAL))] { s.put(m, x, z, y, Y::Tilt, 1., c) }
    // the bank between the yard fence and the houses is too steep for stacks: trunks along the slope, and the boulders that were there before the yard
    for (m, x, z, y) in [("kerf/trunks", -584., -45., W + 0.08), ("nature/rock_m_a", -582.5, -21., 0.7), ("nature/rock_m_b", -583.5, -5., 2.1), ("kerf/sledge", -602., -69., 0.2)] {
        if let Some(q) = (0..30).map(|k| vec2(x, z) + Vec2::from_angle(k as f32 * 2.4) * 0.45 * k as f32).find(|q| free_ground(s.p, *q, 4.)) { s.put(m, q.x, q.y, y, Y::Tilt, 1., WHITE) } }
    // around the yard, wherever there were only thin trunks to hide behind: a landing place at the north corner of the beach, timber at the south gate, boulders in the wood on the slope
    for (m, x, z, y, r, c) in [("quill/boat_up", -681., -83., 0.9, 3., mesh::rgb(CORAL)), ("clutter/crate_stack", -676., -77.5, 0.5, 2., WHITE), ("nature/rock_m_b", -671., -88., 0.4, 3., WHITE), ("nature/rock_l_b", -597., -99., 1.2, 4., WHITE), ("nature/rock_m_a", -610., -92., 2.6, 3., WHITE),
        ("kerf/stack_b", -628., -14., 0.1, 2.5, WHITE), ("kerf/stack_a", -616., 48., 0.3, 4., WHITE), ("nature/rock_l_a", -664., 60., 0.8, 4., WHITE), ("nature/rock_m_a", -653., 69., 1.9, 3., WHITE),
        ("nature/rock_l_b", -648., 48., 2.2, 4., WHITE), ("nature/rock_m_b", -600., 62., 0.3, 3., WHITE), ("nature/rock_l_a", -584., 48., 2.9, 4., WHITE), ("nature/rock_m_a", -566., 60., 1.1, 3., WHITE), ("nature/rock_m_b", -560., 40., 2.0, 3., WHITE)] {
        if let Some(q) = (0..30).map(|k| vec2(x, z) + Vec2::from_angle(k as f32 * 2.4) * 0.45 * k as f32).find(|q| free_ground(s.p, *q, r)) { s.put(m, q.x, q.y, y, Y::Tilt, 1., c) } }
    s.c = vec2(-625., -10.);
}

/// What lies on the two docks: something to kneel behind every 12 m, and one side always 2 m free to walk along. The decks are 5 m wide at y = `DOCK_TOP`.
fn docks(s: &mut Site) {
    const DOCK_TOP: f32 = 1.3; let c = s.c; s.c = Vec2::ZERO; let blue = mesh::rgb(0x4F6F96);
    let north = [("clutter/crate_stack", -691.2, -43.4, W, WHITE), ("clutter/barrel", -692.6, -42.3, 0.4, WHITE), ("lantern/fish_boxes", -695.0, -42.1, 0.1, WHITE), ("quill/boat_up", -699.2, -43.6, W + 0.05, mesh::rgb(CORAL)), ("clutter/rope_coil_heavy", -703.4, -42.5, 0.6, WHITE), ("clutter/crate_stack", -707.4, -43.4, W + 0.08, WHITE), ("lantern/bollard", -716.0, -42.0, 0.3, WHITE),
        ("quill/boat_up", -712.8, -49.1, 0.04, blue), ("clutter/crate_stack", -712.7, -38.4, 0.06, WHITE), ("clutter/barrel", -715.7, -37.2, 1.1, WHITE)];
    let south = [("quill/boat_up", -692.6, 22.9, W - 0.04, mesh::rgb(TEAL)), ("clutter/barrel", -697.2, 22.3, 0.2, WHITE), ("clutter/barrel", -698.0, 22.1, 1.3, WHITE), ("clutter/crate_stack", -701.6, 23.0, W, WHITE), ("lantern/fish_boxes", -705.2, 22.2, 3.0, WHITE), ("clutter/rope_coil_heavy", -707.0, 22.5, 2.1, WHITE), ("quill/boat_up", -711.0, 22.9, W + 0.06, mesh::rgb(MUSTARD)), ("clutter/crate_stack", -718.0, 23.0, W - 0.1, WHITE),
        ("quill/boat_up", -723.3, 19.0, -0.05, blue), ("clutter/crate_stack", -723.2, 29.4, 0.05, WHITE), ("clutter/barrel", -725.9, 30.7, 0.8, WHITE), ("lantern/bollard", -726.4, 27.2, 1.0, WHITE)];
    for (m, x, z, y, t) in north.into_iter().chain(south) { s.put(m, x, z, y, Y::Abs(DOCK_TOP), 1., t) }
    // two of the moored boats dry their sails, half hoisted
    for (x, z, y, t) in [(-703.0, -48.3, W + 0.04, mesh::rgb(CORAL)), (-710.5, 19.7, W + 0.12, WHITE)] { s.put("lantern/drying_sail", x, z, y, Y::Abs(-0.1), 0.8, t) }
    s.c = c;
}

fn kerfwood(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "Kerfwood", -440., 55., YARD, 90., true, seed); s.c = Vec2::ZERO; // world coordinates from here on
    s.pad(-440., 64., 42., 30., 14.); s.pave(-481., 36., -399., 93., Cover::Dirt); s.p.claim("kerf", vec2(-494., -14.), vec2(-384., 128.), false); s.p.claim("kerf", vec2(-384., 26.), vec2(-372., 80.), false); s.p.claim("kerf", vec2(-494., -110.), vec2(-384., -14.), true);
    s.p.looks.push(Look { lo: vec2(-478., 42.), hi: vec2(-404., 88.), fade: 9., tint: [1.20, 1.08, 0.86], grass: 0.0 }); // sawdust
    for (x0, z0, x1, z1, f, c) in [(-468., 53., -459., 67., 4., [0.74, 0.70, 0.70]), (-457., 55., -427., 65., 2.5, [1.10, 1.08, 1.0]), (-407., 70., -390., 86., 5., [1.14, 1.12, 1.04]), (-470., 68.5, -399., 73.5, 2.0, [0.86, 0.83, 0.82]), (-440., 40., -406., 50., 6., [0.90, 0.86, 0.80])] { s.p.looks.push(Look { lo: vec2(x0, z0), hi: vec2(x1, z1), fade: f, tint: c, grass: 0.0 }) } // bark by the logs, dust by the heap, ruts between
    s.p.looks.push(Look { lo: vec2(-488., -10.), hi: vec2(-390., 122.), fade: 14., tint: [1.12, 0.97, 0.76], grass: 0.45 }); // fallen needles
    // the asphalt ends at the yard gate; beyond it there are ruts. Farm and Slipway are joined by one road that passes the mill on the west
    for r in &mut s.p.roads { match r.name.as_str() { "kerf road" => { r.pts.retain(|q| q.x > -345.); r.pts.push(vec2(-396., 64.)) } "field road" => { r.pts.retain(|q| q.y > 200.); r.pts.insert(0, vec2(-506., 150.)); r.pts.insert(0, vec2(-540., 110.)) } _ => {} } }
    s.street(&[(-396., 64.), (-412., 69.5), (-462., 71.5), (-486., 76.), (-512., 97.), (-540., 110.)], 3.0, Cover::Dirt); s.street(&[(-486., 76.), (-490., 100.), (-498., 128.), (-506., 150.)], 2.8, Cover::Dirt);
    // the way up to the hill door: graded, so that nobody slides off the bank
    s.p.roads.push(Road { pts: vec![vec2(-396., 64.), vec2(-391.5, 55.), vec2(-390.5, 45.), vec2(-392.5, 35.5)], half: 1.9, cover: Cover::Dirt, pins: vec![(vec2(-396., 64.), YARD - 0.1), (vec2(-392.5, 35.5), DECK - 0.02)], bridges: vec![], street: true, name: "hill door".into() });
    s.p.roads.push(Road { pts: vec![vec2(-407., 37.), vec2(-407.5, 29.5), vec2(-403., 24.5), vec2(-395., 28.)], half: 1.5, cover: Cover::Dirt, pins: vec![(vec2(-407., 37.), YARD - 0.1), (vec2(-395., 28.), DECK - 0.02)], bridges: vec![], street: true, name: "hill door, forest side".into() });
    trees(&mut s); mill(&mut s); stacks(&mut s); wood(&mut s); yard(&mut s);
    // the crew house: two plain log blocks under one great roof of our own
    s.bld(-476., 52., 3, Bld::new("cabin", Use::House, 2, 2, 2, Roof::Flat).finish(1).accent(AMBER)); s.bld(-476., 62., 3, Bld::new("cabin", Use::Barn, 2, 2, 1, Roof::Flat).finish(1).accent(CORAL)); s.put("kerf/crew", -475., 55., -W, Y::Abs(YARD), 1., WHITE);
    s.bld(-476., 88., 3, Bld::new("cabin", Use::Garage, 2, 2, 1, Roof::Gable).finish(0).roof_tint(0xC9A98C).accent(TEAL)); s.bld(-405., 50., 1, Bld::new("cabin", Use::Cabin, 2, 2, 1, Roof::Gable).finish(0).roof_tint(0xC9A98C).accent(CORAL)); timber(&mut s);
}
/// Turned by `yaw`: a prop's own (x, z) in the world.
fn turn(c: Vec2, yaw: f32, x: f32, z: f32) -> Vec2 { let (sn, cs) = yaw.sin_cos(); c + vec2(x * cs + z * sn, -x * sn + z * cs) }

/// Three tree houses in a row along the hill's edge. The hill door is the east end; every house has a gap over the yard.
fn trees(s: &mut Site) {
    let yaw = [0.04f32, 0.24, -0.02]; let span = [10.0f32, 15.0]; let mut c = vec2(-412., 34.5);
    let door = turn(c, yaw[0], 5.2, 0.); let mid = turn(door, yaw[0], 5., 0.); s.put("kerf/bridge_10", mid.x, mid.y, yaw[0], Y::Abs(DECK), 1., WHITE); let land = turn(door, yaw[0], 14., 0.); s.pad_y(land.x + 1.4, land.y - 2.5, 5.4, 6.0, 11.0, DECK + 0.08);
    // the bank is 7 m deep beside the bridge head: a guard rail along the edge on both sides
    for (a, b) in [(vec2(-397.05, 33.05), vec2(-399.9, 29.15)), (vec2(-396.75, 35.2), vec2(-396.45, 40.0))] { let (m, d) = ((a + b) * 0.5, b - a); s.put("kerf/guard", m.x, m.y, (-d.y).atan2(d.x), Y::Span, 1., WHITE) }
    for i in 0..3 { let y = yaw[i]; s.put("kerf/elder", c.x, c.y, y + 1.3 * i as f32, Y::Ground, 1., WHITE); s.put(if i == 1 { "kerf/deck_gate" } else { "kerf/deck" }, c.x, c.y, y, Y::Abs(DECK), 1., WHITE); s.put("kerf/house", c.x, c.y, y, Y::Abs(DECK), 1., WHITE);
        if i != 1 { let q = turn(c, y, 2.3, -2.3); s.p.loot.push(LootAt { p: q, kind: LootKind::Chest, yaw: y + S, y: Some(DECK) }); let q = turn(c, y, -4.2, -4.2); s.p.loot.push(LootAt { p: q, kind: LootKind::Floor, yaw: y, y: Some(DECK) }) }
        room(s, i, c, y);
        if i == 1 { let a = turn(c, y, 0., -5.2); s.put("kerf/gangway", a.x, a.y, y - W, Y::Abs(DECK), 1., WHITE) } // the boat builder's own way: straight onto the hill behind
        if i == 2 { let a = turn(c, y, -5.2, 0.); s.put("kerf/stair", a.x, a.y, y - 0.42, Y::Abs(DECK), 1., WHITE) }
        if i < 2 { let m = (y + yaw[i + 1]) * 0.5; let a = turn(c, y, -5.2, 0.); let b = turn(a, m, -span[i] * 0.5, 0.); s.put(if i == 0 { "kerf/bridge_10" } else { "kerf/bridge_15" }, b.x, b.y, m, Y::Abs(DECK), 1., WHITE); c = turn(turn(a, m, -span[i], 0.), yaw[i + 1], -5.2, 0.) } }
}
/// Every tree house belongs to one person: the mapper sleeps under the forest drawn by age, the boat builder has half a boat that can never leave, the cook looks over the yard.
/// The side of the trunk towards the yard (+Z) stays free to walk in the first and the last house, the side towards the hill in the middle one.
fn room(s: &mut Site, i: usize, c: Vec2, y: f32) {
    let pi = std::f32::consts::PI; let set: &[(&str, f32, f32, f32)] = match i { 0 => &[("bed", -2.0, -1.95, 0.0), ("kerf/map_wall", 2.9, 1.95, pi * 0.5), ("desk", 0.25, -2.6, pi), ("chair", 0.35, -1.95, 0.4), ("floor_lamp", -0.85, -2.7, 0.0), ("bench", 1.2, 4.2, pi)],
        1 => &[("kerf/boat_half", 0.1, 2.2, 0.0), ("counter", -2.05, -2.62, pi), ("cabinet", 2.2, -2.7, pi), ("barrel", -2.6, 2.6, 0.0), ("kerf/offcuts", 3.9, -4.0, 0.2)],
        _ => &[("stove", -2.5, -2.6, pi), ("counter", -1.2, -2.62, pi), ("counter", 0.5, 2.62, 0.0), ("bookshelf", -2.75, 1.9, -pi * 0.5), ("armchair", 1.3, 4.3, pi), ("milk_churns", -4.3, -4.2, 0.3)] };
    for &(m, x, z, a) in set { let q = turn(c, y, x, z); s.put(m, q.x, q.y, y + a, Y::Abs(DECK), 1., WHITE) }
}
/// Logs come in from the west, boards leave to the east, dust flies over the road into its heap.
fn mill(s: &mut Site) {
    let z = 60.; for i in 0..6 { s.prop("kerf/shed_bay", -454.5 + 5. * i as f32, z, 0.) } s.prop("kerf/shed_face", -457., z, 0.); s.prop("kerf/shed_end", -427., z, std::f32::consts::PI); s.prop("kerf/saw_line", -442., z, 0.);
    for (x, z, y) in [(-463.4, 56.6, 0.04), (-463.6, 63.6, -0.03), (-441.5, 47.0, 0.12)] { s.prop("kerf/logs", x, z, y) } s.prop("kerf/stack_a", -422.5, 57., 0.05); s.prop("kerf/stack_a", -421.8, 63., -0.04);
    // blower pipe: the heap is where three lengths end
    let heap = vec2(-398., 77.5); let from = vec2(-429.4, 58.6); let yaw = { let d = heap - from; (-d.y).atan2(d.x) }; s.put("kerf/dust_heap", heap.x, heap.y, yaw, Y::Ground, 1., WHITE);
    for i in 0..3 { let q = turn(heap, yaw, -7.6 - 10. * i as f32, -0.85); s.put("kerf/dust_pipe", q.x, q.y, yaw, Y::Abs(YARD), 1., WHITE) } let q = turn(heap, yaw, -34.6, -0.85); s.put("kerf/dust_riser", q.x, q.y, yaw, Y::Abs(YARD), 1., WHITE);
    s.tint("tractor", -466., 51.5, 0.8, mesh::rgb(AMBER)); s.tint("car_pickup", -409., 60.5, W + 0.1, mesh::rgb(TEAL)); s.stores(-434., 49.5); s.loot(LootKind::Chest, -450., 64.2, N); s.loot(LootKind::Floor, -432., 56., 0.); s.loot(LootKind::Chest, -394., 66.6, S);
}
/// The drying yard: three rows, two aisles of 4 m, and one straight lane (x -442) from the south edge to the saw. Full stacks, stepped ones to climb (b), one just begun (c), two that slid (d).
fn stacks(s: &mut Site) {
    let mark = [CORAL, 0xF4EBD3, AMBER, TEAL]; let pi = std::f32::consts::PI;
    let rows: [(f32, &[(f32, char, f32)]); 3] = [(77.2, &[(-463.5, 'a', 0.), (-456.2, 'a', 0.), (-447.0, 'a', pi), (-437.0, 'a', 0.), (-431.3, 'b', 0.), (-423.4, 'd', 0.), (-416.6, 'c', pi)]),
        (83.6, &[(-460.0, 'c', 0.), (-454.3, 'b', pi), (-446.8, 'a', 0.), (-437.2, 'a', pi), (-428.6, 'a', 0.), (-420.4, 'a', pi), (-414.2, 'c', 0.)]), (90.0, &[(-463.0, 'a', pi), (-455.0, 'a', 0.), (-447.2, 'd', pi), (-437.0, 'a', 0.), (-431.7, 'b', 0.), (-424.0, 'c', 0.), (-416.5, 'a', 0.)])];
    for (r, (z, row)) in rows.into_iter().enumerate() { for (i, &(x, kind, yaw)) in row.iter().enumerate() { let (j, k) = (s.rng.range(-0.04, 0.04), if kind == 'a' { s.rng.range(0.90, 1.04) } else { 1.0 }); let m = match kind { 'b' => "kerf/stack_b", 'c' => "kerf/stack_c", 'd' => "kerf/stack_d", _ => "kerf/stack_a" }; s.put(m, x, z + j * 3., yaw + j, Y::Ground, k, mesh::rgb(mark[(r + i / 2) % 4])) } }
    s.loot(LootKind::Floor, -434., 86.8, 0.); s.loot(LootKind::Floor, -457., 80.4, 0.); s.p.loot.push(LootAt { p: vec2(-430.05, 90.), kind: LootKind::Floor, yaw: 0., y: Some(YARD + 3.17) });
    // wheels go where the work goes: from the lane to the saw, along the road, from the heap
    for z in [70.0f32, 78.0, 86.0, 94.0] { s.put("kerf/ruts", -442., z, W, Y::Ground, 1., RUT) } for i in 0..6 { s.put("kerf/ruts", -412. - 8. * i as f32, 69.6 + 0.33 * i as f32, 0.04, Y::Ground, 1., RUT) }
    for (x, z) in [(-457., 65.6), (-447., 65.7), (-432., 65.5), (-427., 65.6), (-452., 54.4), (-437., 54.3), (-432., 54.4), (-444.6, 78.8), (-439.4, 84.9), (-444.5, 90.8)] { let y = s.rng.range(0., 6.28); let k = s.rng.range(0.8, 1.25); s.put("kerf/chips", x, z, y, Y::Ground, k, WHITE) }
}
/// What lies about in a working yard, and the undergrowth of the hill. Every open stretch over 12 m gets something to kneel behind.
fn yard(s: &mut Site) {
    for (x, z, y) in [(-434., 73.4, 0.3), (-448., 41.8, 1.2), (-411.5, 44.5, 0.4), (-409.5, 73.5, 2.0), (-468., 84., 0.8), (-411., 87.5, 0.2), (-426.5, 40.5, 2.4)] { s.prop("kerf/offcuts", x, z, y) }
    for (x, z, y) in [(-428., 50.5, 0.15), (-446.5, 73.6, -0.1), (-416., 74.4, 1.5)] { s.prop("kerf/trestles", x, z, y) } for (x, z, y) in [(-421., 73., 0.4), (-450.5, 86.9, 0.2), (-449., 50.8, 2.2), (-410., 81., 1.3)] { s.prop("kerf/cart", x, z, y) }
    // the north yard: whatever came down the hill waits here for the saw
    for (m, x, z, y) in [("kerf/trunks", -455.5, 45.4, 0.10f32), ("kerf/trailer", -420., 43.2, 0.32), ("kerf/sledge", -468.5, 44.6, 1.35), ("kerf/sledge", -442.2, 81.6, 1.40), ("kerf/crosscut", -433.6, 43.0, 0.12)] { s.put(m, x, z, y, Y::Ground, 1., WHITE) }
    // the way up to the hill door: a sign with a lamp at the road, another at the top, bare earth between
    s.put("kerf/waymark", -394.6, 59.6, -W, Y::Ground, 1., WHITE); s.put("kerf/waymark", -395.2, 31.2, 0., Y::Ground, 1., WHITE);
    let way = [vec2(-393.4, 61.), vec2(-391.2, 54.), vec2(-390.6, 47.), vec2(-391.6, 41.), vec2(-393.4, 36.)]; for w in way.windows(2) { for i in 0..4 { let q = w[0].lerp(w[1], i as f32 / 4.); s.pave(q.x - 1.1, q.y - 1.2, q.x + 1.1, q.y + 1.2, Cover::Dirt); s.p.looks.push(Look { lo: q - vec2(0.8, 1.0), hi: q + vec2(0.8, 1.0), fade: 0.9, tint: [0.88, 0.78, 0.68], grass: 0.0 }) } }
    s.prop("pallet", -431., 47.2, 0.3); s.prop("pallet", -415., 55., 1.1); s.prop("barrel", -458.5, 52.2, 0.); s.prop("barrel", -458.2, 53.1, 0.); s.prop("campfire", -398., 88.5, 0.); for a in 0..3 { let t = a as f32 * 1.9 + 0.5; s.put("nature/log_a", -398. + t.sin() * 2.6, 88.5 + t.cos() * 2.6, t, Y::Ground, 0.6, WHITE) }
    let hill = |s: &mut Site| vec2(s.rng.range(-484., -396.), s.rng.range(-12., 30.)); for i in 0..88 { let q = hill(s); if s.p.props.iter().any(|o| o.p.distance(q) < if o.mesh == "kerf/elder" { 2.6 } else { 1.3 }) || (q.x > -404. && q.y > 14.) { continue } let y = s.rng.range(0., 6.28); let k = s.rng.range(0.85, 1.3);
        let m = match i % 11 { 0 | 1 => "kerf/larch_b", 2 | 3 | 4 => "kerf/larch_c", 5 | 6 => "nature/fern_a", 7 => "nature/fern_b", 8 => "nature/bush_a", 9 => "nature/rock_s_a", _ => "nature/stump_a" }; s.put(m, q.x, q.y, y, Y::Ground, k, WHITE) }
    // the gold runs out into the green forest instead of stopping at a line
    for i in 0..70 { let a = s.rng.f() * 6.28; let d = 1.0 + 0.75 * s.rng.f(); let q = vec2(-440. + 58. * d * a.cos(), 50. + 72. * d * a.sin()); if q.x > -492. && q.x < -384. && q.y > -14. && q.y < 128. || s.p.roads.iter().any(|r| r.pts.windows(2).any(|w| { let u = w[1] - w[0]; let t = ((q - w[0]).dot(u) / u.length_squared().max(0.01)).clamp(0., 1.); (w[0] + u * t).distance(q) < r.half + 3.5 })) { continue } let (k, y) = (s.rng.range(0.75, 1.15), s.rng.range(0., 6.28)); s.put(if i % 4 == 0 { "kerf/larch_b" } else { "kerf/larch_a" }, q.x, q.y, y, Y::Ground, k, WHITE) }
}
/// Larches by age: the old ones on the hill, pole wood on both flanks, planted rows to the south.
fn wood(s: &mut Site) {
    for (i, (x, z)) in [(-398., 10.), (-421., 15.), (-446., 19.), (-455., 14.), (-474., 18.), (-488., 42.), (-487., 8.), (-429., -3.), (-446., -5.), (-465., -2.), (-411., -5.)].into_iter().enumerate() { s.put("kerf/elder", x, z, i as f32 * 1.9, Y::Ground, 0.92 + 0.05 * (i % 4) as f32, [255, 250 - 8 * (i % 3) as u8, 240 - 12 * (i % 3) as u8]) }
    let free = |p: Vec2| p.distance(vec2(-396., 64.)) > 8.0 && !(p.x > -485. && p.x < -396. && p.y > 32. && p.y < 95.);
    for i in 0..46 { let a = s.rng.range(0., 1.); let q = if i % 2 == 0 { vec2(s.rng.range(-494., -486.), lerp(2., 76., a)) } else { vec2(s.rng.range(-395., -385.), lerp(0., 50., a)) }; if !free(q) || q.x > -397. && q.y > 26. && q.y < 58. { continue } let (k, y) = (s.rng.range(0.8, 1.15), s.rng.range(0., 6.28)); s.put(if i % 5 < 3 { "kerf/larch_a" } else { "kerf/larch_b" }, q.x, q.y, y, Y::Ground, k, WHITE) }
    for r in 0..4 { for i in 0..17 { let q = vec2(-466. + 5. * i as f32 + 0.8 * r as f32, 99.5 + 4.6 * r as f32); if q.distance(vec2(-481., 112.)) < 7. || s.rng.f() < 0.12 { continue } let (k, y) = (s.rng.range(0.8, 1.15), s.rng.range(0., 6.28)); if r < 2 && (q.x + 442.).abs() < 4.5 { continue } /* the mouth of the lane */ s.put(if r < 3 { "kerf/larch_c" } else { "kerf/larch_b" }, q.x, q.y, y, Y::Ground, if r < 3 { k * (1.1 + 0.25 * r as f32) } else { k }, WHITE) } }
    // Name Rows: a larch for everybody born at the mill, oldest first; the last hole was dug yesterday
    { let (x, z) = (-466.0f32, 123.5f32); s.put("kerf/name_row", x + 15., z, 0., Y::Span, 1., WHITE); for (i, (m, k)) in [("larch_a", 1.12f32), ("larch_a", 0.86), ("larch_b", 1.15), ("larch_b", 0.85), ("larch_c", 2.1), ("larch_c", 1.4), ("larch_c", 0.8)].into_iter().enumerate() { s.put(&format!("kerf/{m}"), x + 5. * i as f32, z, 1.7 * i as f32, Y::Ground, k, WHITE) } s.put("kerf/name_new", x + 35., z, 0., Y::Ground, 1., WHITE); for i in 0..18 { let q = vec2(x - 2. + 2.2 * i as f32, z - 2.1 - 0.35 * (i as f32 * 0.7).sin()); s.pave(q.x - 1.3, q.y - 0.9, q.x + 1.3, q.y + 0.9, Cover::Dirt); s.p.looks.push(Look { lo: q - vec2(1.2, 0.5), hi: q + vec2(1.2, 0.5), fade: 0.7, tint: [0.90, 0.80, 0.70], grass: 0.0 }) } s.loot(LootKind::Floor, x + 32.5, z + 1.2, 0.) }
    for (x, z) in [(-411., 20.), (-428., 26.), (-444., 27.), (-464., 30.), (-458., 24.), (-386.4, 57.), (-388., 72.), (-484., 62.)] { s.prop("nature/stump_a", x, z, x) }
}
/// Timber on its way: what the mill left along its roads, on the beach and on the way south, so that nobody crosses more than 60 m without something to kneel behind.
/// Letters: a = drying boards, l = a log stack, t = whole trunks across the way, s = a loaded sledge, x = a trunk half sawn through on its trestle, b = a boat on rollers.
fn timber(s: &mut Site) {
    // thinned trunks lie along the rows of the nursery, so that they still read as rows
    for (i, x) in [-455.0f32, -437., -419., -401.].into_iter().enumerate() { s.put("kerf/trunks", x, 118.0, 0.03 * (i % 2) as f32, Y::Tilt, 0.9, WHITE) }
    s.c = Vec2::ZERO; let way: [(&str, &[(f32, f32, char)]); 14] = [
        ("below the mill", &[(-514., 112., 'l'), (-497., 102., 't'), (-492., 122., 'a'), (-478., 106., 's'), (-476., 134., 'l'), (-456., 134., 'a'), (-436., 133., 't'), (-416., 134., 'l'), (-396., 133., 's'), (-376., 124., 'l'), (-374., 106., 'a')]),
        ("behind the slipway", &[(-528., -66., 'l'), (-522., -86., 's'), (-538., -50., 't'), (-628., -104., 't'), (-616., -122., 'l')]), ("above the field", &[(-402., 196., 'l'), (-384., 206., 't')]),
        ("east of the mill", &[(-384., 84., 'x'), (-368., 74., 'l'), (-380., 60., 's'), (-364., 54., 'a'), (-376., 40., 'l'), (-358., 88., 't')]), ("above the mill", &[(-458., -10., 'l'), (-440., -26., 's'), (-420., -14., 't'), (-400., -28., 'l'), (-382., -12., 'a')]),
        ("to the mountain", &[(-430., -68., 'l'), (-412., -92., 't'), (-405., -122., 's')]), ("to the city", &[(-250., -4., 'l'), (-222., 4., 'x'), (-195., 21., 't'), (-248., -134., 't'), (-222., -160., 'l')]),
        ("north of the slipway", &[(-688., -66., 'b'), (-668., -80., 'l'), (-650., -64., 'a'), (-630., -78., 't'), (-610., -66., 'x'), (-590., -80., 'l'), (-570., -66., 'a'), (-553., -80., 's')]),
        ("the beach", &[(-672., 44., 'b'), (-690., 30., 'l'), (-692., 52., 't'), (-708., 44., 'b'), (-712., 64., 'l'), (-728., 78., 'b'), (-746., 92., 't')]),
        ("up to the station", &[(-577., -100., 'l'), (-560., -122., 't'), (-545., -150., 's')]),
        ("to the airfield", &[(-634., 60., 't'), (-632., 92., 'l'), (-638., 124., 'x'), (-641., 156., 's'), (-644., 188., 'l'), (-647., 220., 't'), (-651., 252., 'l')]),
        ("field road", &[(-498., 134., 's'), (-520., 164., 'l'), (-544., 188., 't'), (-566., 214., 'l')]),
        ("the south field", &[(-438., 200., 'l'), (-454., 224., 'a'), (-430., 238., 't'), (-448., 262., 's'), (-434., 286., 'l'), (-454., 308., 'a'), (-448., 325., 't')]),
        ("skid road to the delta", &[(-372., 92., 'l'), (-342., 107., 't'), (-309., 123., 'x'), (-277., 140., 's'), (-246., 157., 'l'), (-282., 206., 't'), (-306., 216., 'l'), (-330., 228., 'a'), (-352., 240., 'x')])];
    for (_, stops) in way { for (i, &(x, z, kind)) in stops.iter().enumerate() {
        // step aside until the place is free of roads, houses and other people's things, and never into the rows of the nursery and the Name Rows
        let Some(q) = (0..40).map(|k| vec2(x, z) + Vec2::from_angle(k as f32 * 2.4) * 0.45 * k as f32).find(|q| free_ground(s.p, *q, 5.5) && !(q.x > -474. && q.x < -380. && q.y > 92. && q.y < 129.)) else { continue };
        let y = 0.6 + 1.1 * i as f32 + s.rng.range(-0.3, 0.3); let e = turn(q, y, 3.9, if kind == 't' { 4.3 } else { 2.6 }); let mut put = |m: &str, p: Vec2, a: f32| s.put(m, p.x, p.y, a, Y::Tilt, 1., WHITE);
        match kind { 'a' => { put("kerf/stack_a", q, y); put("kerf/trestles", e, y + 1.3) } 'l' => { put("kerf/logs", q, y); put("nature/stump_a", e, y) } 't' => { put("kerf/trunks", q, y); put("kerf/offcuts", e, y + 0.8) }
            's' => { put("kerf/sledge", q, y); put("kerf/offcuts", e, y) } 'x' => { put("kerf/crosscut", q, y); put("kerf/logs", turn(q, y, 0.4, 4.2), y + 0.1); put("kerf/chips", turn(q, y, 0.3, 1.4), y) }
            _ => { s.hull(q.x, q.y, y, 1.6, [CORAL, TEAL, MUSTARD][i % 3]); let r = turn(q, y, 3.2, 0.5); s.put("kerf/trestles", r.x, r.y, y + W, Y::Tilt, 1., WHITE) } } } }
    // graded logs with their paint dots at the edge of the wood: nursery fire, crossing west of the mill and behind the sheds of the slipway; never two within 60 m
    for (x, z, y) in [(-390.5f32, 94.6f32, 0.06f32), (-517., 82., 0.9), (-612., 43., 0.35)] {
        if let Some(q) = (0..30).map(|k| vec2(x, z) + Vec2::from_angle(k as f32 * 2.4) * 0.45 * k as f32).find(|q| free_ground(s.p, *q, 4.2)) { s.put("clutter/log_stack", q.x, q.y, y, Y::Tilt, 1., WHITE) } }
    s.put("kerf/sledge", -432., 95.4, W + 0.12, Y::Tilt, 1., WHITE); // thinnings waiting on the headland, between the seasoning stacks and the first row
}
/// No house, dock or prop within `r` of `q`, and no road within `r` + 2.5 m: the road swings out beyond its points.
fn free_ground(p: &Plan, q: Vec2, r: f32) -> bool {
    p.roads.iter().all(|o| o.pts.windows(2).all(|w| { let u = w[1] - w[0]; let t = ((q - w[0]).dot(u) / u.length_squared().max(0.01)).clamp(0., 1.); (w[0] + u * t).distance(q) > o.half + r + 2.5 }))
        && p.blds.iter().all(|b| { let (lo, hi) = b.rect(); (q.clamp(lo, hi)).distance(q) > r }) && p.props.iter().all(|o| o.p.distance(q) > r)
}

/// Switch for the traffic jam on russet road. Whoever lands it calls `jam` once, behind the regions.
pub const JAM_ON: bool = true;
/// The way from Carillon to Copperleaf. A grand piano stands in the middle of the road, so everybody has got out: the first rows listen, the others have lunch.
/// Some tried to drive round it over the meadow. The movers went on without their van: a whole living room stands ready in the grass, and what they dropped marks the way.
/// The jam keeps to the right-hand side; at least 4 m of road stay free on the left.
pub fn jam(p: &mut Plan, seed: u64) {
    if !JAM_ON { return }
    let Some(line) = p.roads.iter().find(|r| r.name == "russet road").map(crate::terrain::road_line) else { return };
    let Some(start) = line.iter().position(|q| q.x > 134. && q.y > 60.) else { return }; let line = &line[start..]; // the city owns everything west of x 130
    // place and direction of travel, `m` metres down the road; `off` metres to the right of its middle
    let road = |m: f32, off: f32| { let (mut left, mut d, mut q) = (m, Vec2::X, line[0]); for w in line.windows(2) { let l = w[0].distance(w[1]); if l < 0.01 { continue } d = (w[1] - w[0]) / l; q = w[0] + d * left.min(l); if left <= l { break } left -= l } (q + vec2(-d.y, d.x) * off, d) };
    const PIANO: f32 = 168.; let heading = |d: Vec2| (-d.x).atan2(-d.y); // a car's front is -Z
    let (stage, dir) = road(PIANO, 1.6); let right = vec2(-dir.y, dir.x);
    let mut s = Site::new(p, "Piano Jam", stage.x, stage.y, 0., 60., false, seed ^ 0x71A0); s.c = Vec2::ZERO; let paint = [CORAL, TEAL, MUSTARD, CREAM, PEACH, BLUE, AMBER];
    let thing = |s: &mut Site, m: &str, q: Vec2, yaw: f32, tint: [u8; 3]| s.put(m, q.x, q.y, yaw, Y::Tilt, 1., tint);
    let car = |s: &mut Site, i: usize, q: Vec2, yaw: f32| { let c = mesh::rgb(paint[(i * 5 + 2) % 7]); match i % 7 { 2 => thing(s, "clutter/van", q, yaw, c), 4 => thing(s, "clutter/car_pickup", q, yaw, c), n => { thing(s, "clutter/car_sedan", q, yaw, c); if n != 5 { thing(s, if n % 2 == 0 { "kerf/jam_family" } else { "kerf/jam_lone" }, q, yaw, c) } } } };

    // the queue, bumper to bumper; every seventh has pulled out onto the verge to see what is going on
    for i in 0..20 { let m = PIANO - 10.5 - 7.9 * i as f32 + s.rng.range(-0.6, 0.6); if m < 0. { break } let out = i % 7 == 5; let (q, d) = road(m, if out { 5.6 } else { 2.15 + s.rng.range(-0.12, 0.12) }); s.p.claim("jam", q - 7., q + 7., false); let j = s.rng.range(-0.05, 0.05); car(&mut s, i, q, heading(d) + if out { -0.32 } else { j }) }
    // lunch beside the road, never on it
    for (i, m) in [22.0f32, 47., 71., 96., 121., 142.].into_iter().enumerate() { let (q, d) = road(m, 10.5 + (i % 2) as f32 * 1.5); s.p.claim("jam", q - 5., q + 5., false); lunch(&mut s, i, q, heading(d) + 0.4 * (i as f32 - 2.)) }

    // the reason: the piano, its stool, the van with the ramp down, and two and a half rows of listeners in the grass
    thing(&mut s, "quill/grand_piano", stage, heading(right) + 0.5, WHITE); let q = stage - dir * 1.5; thing(&mut s, "clutter/chair", q, heading(dir), WHITE); let (van, d) = road(PIANO + 9.5, 2.3); let y = heading(d) + 0.10; thing(&mut s, "clutter/van", van, y, mesh::rgb(CREAM)); thing(&mut s, "kerf/jam_ramp", van, y, mesh::rgb(CREAM)); s.p.claim("jam", stage - 14., stage + 14., false);
    for (r, n, first) in [(7.2f32, 5, 0.0f32), (9.4, 6, 0.0), (11.8, 4, 0.3)] { for i in 0..n { let a = (i as f32 - (n - 1) as f32 * 0.5) * 2.1 / r + first; let (sn, cs) = a.sin_cos(); let u = vec2(right.x * cs - right.y * sn, right.x * sn + right.y * cs); let q = stage + u * r; let m = ["clutter/chair", "clutter/armchair", "clutter/chair", "plain/deck_chair"][(i as usize + r as usize) % 4]; let j = s.rng.range(-0.12, 0.12); thing(&mut s, m, q, heading(-u) + j, mesh::rgb(paint[(i as usize * 3 + r as usize) % 7])) } }
    let at = |q: Vec2, kind, yaw| LootAt { p: q, kind, yaw, y: None }; let q = stage + right * 4.2 + dir * 1.2; s.p.loot.push(at(q, LootKind::Floor, 0.)); let q = van + right * 2.6; s.p.loot.push(at(q, LootKind::Chest, heading(right)));

    // the living room without a house, and the way there
    let (room, y) = (vec2(344., 190.), 0.35f32); s.p.claim("jam", room - 9., room + 9., false);
    for (m, x, z, a, c) in [("clutter/rug", 0.0f32, 0.0f32, 0.0f32, CORAL), ("clutter/sofa", 0., 2.3, 0., TEAL), ("clutter/armchair", -2.6, 0.6, -1.2, MUSTARD), ("clutter/armchair", 2.6, 0.5, 1.2, MUSTARD), ("clutter/tv_stand", 0., -2.8, S, CREAM), ("clutter/floor_lamp", 2.4, 2.4, 0., CREAM), ("clutter/bookshelf", -4.4, -1.0, -W, CREAM), ("clutter/bookshelf", -4.4, 1.0, -W, CREAM), ("quill/wardrobe", 4.6, -1.4, W, CREAM), ("quill/wardrobe", 3.0, 4.4, 0., CREAM), ("clutter/bookshelf", -2.4, 4.4, 0., CREAM), ("clutter/table", 4.2, 1.6, 0.1, CREAM)] { let q = turn(room, y, x, z); thing(&mut s, m, q, y + a, mesh::rgb(c)) }
    let q = turn(room, y, -1.9, -2.6); s.p.loot.push(at(q, LootKind::Chest, y + S)); let q = turn(room, y, 1.2, 0.4); s.p.loot.push(at(q, LootKind::Floor, 0.));
    let from = van - right * 9.; for (i, m) in ["quill/removal_cart", "quill/wardrobe", "clutter/sofa", "clutter/bookshelf", "clutter/fridge", "quill/wardrobe", "quill/removal_cart"].into_iter().enumerate() { let t = (i as f32 + 0.3) / 7.; let side = [2.0f32, -2.5, 1.0, 3.0, -1.5, 2.5, -1.0][i]; let e = (room - from).normalize_or(Vec2::X); let q = from.lerp(room, t) + vec2(-e.y, e.x) * side; if free_ground(s.p, q, 2.5) { thing(&mut s, m, q, heading(e) + 0.7 * i as f32, WHITE) } }

    // the rest of the meadow: those who drove round and got stuck, sheep walls, hay, more lunch
    for (i, &(x, z, kind)) in MEADOW.iter().enumerate() {
        let Some(q) = (0..40).map(|k| vec2(x, z) + Vec2::from_angle(k as f32 * 2.4) * 0.45 * k as f32).find(|q| free_ground(s.p, *q, 5.5)) else { continue }; let y = 0.8 + 1.3 * i as f32; s.p.claim("jam", q - 5., q + 5., false);
        match kind {
            'c' => { car(&mut s, i * 3 + 1, q, y); for j in 0..2 { let r = turn(q, y, 0., 7.0 + 8. * j as f32); if free_ground(s.p, r, 1.0) { thing(&mut s, "kerf/ruts", r, y + W, RUT) } } }
            'w' => { let l = 2.5; for (a, b, t) in [(l, 0., 0.), (-l, 0., 0.), (2. * l, l, W)] { let r = turn(q, y, a, b); s.put("clutter/wall_stone", r.x, r.y, y + t, Y::Span, 1., WHITE) } }
            's' => thing(&mut s, "clutter/stone_heap", q, y, WHITE), 'b' => thing(&mut s, if i % 2 == 0 { "clutter/bale_stack" } else { "clutter/bale_rounds" }, q, y, WHITE), 't' => thing(&mut s, "clutter/farm_trailer", q, y, mesh::rgb(paint[i % 7])),
            'h' => for (a, b) in [(0.0f32, 0.0f32), (1.9, 0.5), (-0.7, 2.3)] { let r = turn(q, y, a, b); thing(&mut s, "clutter/hay_round", r, y + a, WHITE) }
            // soup for the whole queue: caravan, patched sail, pennants one sees from the far side of the meadow; the open side looks north, to where nothing else stands
            'k' => { s.pad_y(q.x, q.y, 6.5, 6., 7., 18.1); /* a level place: on the bare slope poles and crates leaned */ for (m, a, b, t, c) in [("plain/caravan", 0.0f32, 3.4f32, W, CORAL), ("lantern/sail_awning", -0.4, 0.2, 0., MUSTARD), ("farm/bunting", 0.0, -3.2, 0., CREAM), ("clutter/picnic_table", -0.6, 0.0, 0., CREAM), ("clutter/picnic_table", 4.3, -1.2, 0.5, CREAM), ("clutter/crate_stack", -4.0, 0.6, W, CREAM), ("clutter/campfire", 3.4, 1.8, 0., CREAM), ("clutter/barrel", -3.8, 2.4, 0.4, CREAM), ("kerf/hamper", -2.6, -1.6, 0.3, TEAL), ("plain/deck_chair", 2.4, -2.0, 0.4, TEAL)] { let y = -0.5; let r = turn(q, y, a, b); thing(&mut s, m, r, y + t, mesh::rgb(c)) } }
            _ => lunch(&mut s, i, q, y),
        }
    }
}
/// Between Carillon and Copperleaf, x 130..400, z 0..260. c a car that got stuck, w a corner of dry-stone wall, h loose hay, b stacked bales, t a farm trailer, s a heap of field stones, p a picnic, k the kitchen that feeds the queue.
const MEADOW: &[(f32, f32, char)] = &[(158., 38., 'w'), (204., 28., 'h'), (252., 36., 'c'), (300., 30., 's'), (350., 42., 'b'), (184., 74., 'c'), (228., 78., 't'), (272., 84., 'p'), (318., 76., 'c'), (366., 88., 'w'), (222., 122., 'h'), (268., 130., 's'),
    (314., 122., 'b'), (358., 136., 'c'), (288., 172., 'c'), (384., 178., 's'), (152., 156., 'w'), (146., 204., 'h'), (190., 224., 'c'), (164., 246., 'b'), (312., 224., 't'), (376., 228., 'h'), (394., 120., 'c'), (374., 158., 'b'), (398., 148., 't'),
    (398., 204., 'w'), (372., 206., 'p'), (303., 197., 'k'), (334., 160., 'w'), (346., 240., 's'), (398., 232., 'c'), (262., 104., 'c'), (148., 8., 'h'), (172., 14., 'p'), (194., 8., 's'), (222., 12., 'c'), (246., 14., 'b'), (270., 8., 'h'), (212., 42., 'p'),
    (140., 26., 'c'), (182., 26., 't'), (236., 30., 'h'), (387., 109., 'h')];
/// People who make the best of it. Four settings, so that no two neighbours are alike.
fn lunch(s: &mut Site, i: usize, q: Vec2, y: f32) {
    let c = |k: usize| mesh::rgb([CORAL, TEAL, MUSTARD, CREAM][(i + k) % 4]); let mut put = |m: &str, x: f32, z: f32, a: f32, t: [u8; 3]| { let r = turn(q, y, x, z); s.put(m, r.x, r.y, y + a, Y::Tilt, 1., t) };
    match i % 4 {
        0 => { put("clutter/picnic_table", 0., 0., 0., WHITE); put("kerf/hamper", 1.8, 0.6, 0.4, c(1)); put("clutter/crate_stack", -2.6, 1.2, 0.2, WHITE) }
        1 => { put("clutter/tent", 0., 0.6, 0., c(0)); put("plain/deck_chair", 2.2, -0.8, 0.5, c(1)); put("kerf/hamper", 2.6, 0.6, 0.1, c(2)) }
        2 => { put("clutter/rug", 0., 0., 0.3, c(0)); put("plain/deck_chair", 0.2, 1.7, 0.2, c(1)); put("kerf/hamper", -1.1, 0.5, 0.8, c(2)); put("clutter/bicycle_lying", 2.2, 0.3, 1.0, c(3)); put("clutter/crate_stack", -2.4, -1.4, 0.7, WHITE) }
        _ => { put("plain/caravan", 0., 1.4, W, c(1)); put("plain/deck_chair", -1.0, -1.6, 0.2, c(0)); put("plain/deck_chair", 0.6, -1.7, -0.3, c(2)); put("kerf/hamper", -0.2, -1.6, 0., c(3)) }
    }
}

use pal_core::math::lerp;

/// Harvest, surface and solidity of this region's own meshes (`kerf/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    let i = |h: Option<(Resource, f32, u16)>, surface, solid| Some(Info { harvest: h.map(|(res, hp, yield_)| Harvest { res, hp, yield_ }), surface, solid }); let w = Resource::Wood;
    match name { "crew" | "elder" | "deck" | "deck_gate" | "gangway" | "guard" | "house" | "bridge_10" | "bridge_15" | "rib" | "strake" | "keel" | "hull_end" | "staging" | "stair" | "shed_bay" | "shed_end" | "shed_face" => i(None, Surface::Wood, true), "saw_line" | "dust_pipe" | "dust_riser" => i(None, Surface::Metal, true), "dust_heap" => i(None, Surface::Sand, true),
        "ruts" | "chips" | "name_row" | "map_wall" => i(None, Surface::Wood, false), "trailer" => i(None, Surface::Metal, true),
        "hamper" => i(Some((w, 40.0, 6)), Surface::Wood, true), "jam_family" | "jam_lone" => i(Some((w, 60.0, 10)), Surface::Metal, true), "jam_ramp" => i(None, Surface::Wood, true),
        "larch_a" => i(Some((w, 250.0, 50)), Surface::Wood, true), "larch_b" => i(Some((w, 140.0, 25)), Surface::Wood, true), "larch_c" => i(Some((w, 40.0, 8)), Surface::Foliage, false), "stack_a" | "stack_b" | "stack_c" | "stack_d" | "logs" | "trunks" | "sledge" | "frame_flat" | "bend_form" | "steam_box" => i(Some((w, 500.0, 80)), Surface::Wood, true), _ => None }
}

// MOVERS (none built yet; everything stands finished without them)
// saw line: mesh kerf/saw_line at (-442, 24, 60), axis x. Trigger: use at the lever (-450.8, 64). States: still, sawing. The blade frame goes up and down 0.4 m, the carriage
//   (-8.6..-2.2 m along x) creeps 5 m in 20 s and runs back in 8 s. Announced by the flywheels turning for 2 s first. Rule: the carriage waits for whoever stands in its way.
