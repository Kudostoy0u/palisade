//! Places on the water: The Slipway, Lanternmouth, Port Ballast, Stiltmere.
use super::*;

/// A boatyard cut into the hillside. Story: the last hull of the season is still on the ways. Landmark: the yard crane over the building hall.
/// Lower yard at 4 m, riggers' terrace at 12 m looking down on it.
pub fn slipway(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "The Slipway", -625., -10., 4., 95., true, seed);
    s.pad(-1., 0., 36., 45., 9.); s.pad_y(72., 0., 19., 34., 9., 12.);
    s.pave(-36., -26., 30., 26., Cover::Gravel); s.pave(-36., 26., 12., 44., Cover::Dirt);
    // the ways: a timber incline from the hall doors into the bay, cut a little into the beach
    let a = s.w(-33., 0.); let e = s.w(-66., 0.); for z in [-2.5, 2.5] { let r = (s.w(-33., z), s.w(-86., z), 3.95, -1.7); s.p.ramps.push(r) } s.p.roads.push(Road { pts: vec![a, e], half: 4.2, cover: Cover::Sand, pins: vec![(a, 3.7), (e, 0.2)], bridges: vec![], street: true, name: "ways".into() });
    { let r = (s.w(-35., 17.), s.w(-76., 17.), 3.95, -0.9); s.p.ramps.push(r) }
    // building hall: nobody else has a double gable facing the sea with the ways running out of it
    s.bld(2., 0., 1, Bld::new("industrial", Use::Warehouse, 4, 6, 2, Roof::Gable).front_gable().hall(2).roof_tint(0xE8643F));
    s.put("crane", -20., -19., W + 0.25, Y::Ground, 1.0, WHITE);
    // hulls in cradles down the yard: the reason for the place
    s.hull(-22., 11.5, W, 1.7, CORAL); s.hull(-25., -8.5, W + 0.04, 1.25, 0xF4EBD3); s.hull(8., 33., N + 0.12, 1.5, TEAL); s.hull(-8., 34., N - 0.08, 1.15, MUSTARD);
    // one hull halfway down the ways, winch at the top
    { let y = lerp_y(-52., -33., -86., 3.95, -1.7); s.put("boat_small", -52., 0., W, Y::Abs(y + 0.1), 1.8, mesh::rgb(TEAL)); s.prop("barrel", -30.5, 5.2, 0.); s.prop("crate_wood", -30.4, 6.5, 0.2); s.prop("barrel", -30.5, -5.4, 0.) }
    // sheds: sail loft and paint store on the north side, chandler by the gate
    s.bld(0., -34., 2, Bld::new("barn", Use::Garage, 4, 2, 1, Roof::Gable).tint(0xF2D0B0)); s.bld(23., -34., 2, Bld::new("barn", Use::Shop, 2, 3, 2, Roof::Gable).front_gable().tint(0xBFE3DE).accent(CORAL));
    s.bld(-26., 36., 0, Bld::new("cabin", Use::Lab, 3, 2, 1, Roof::Gable).tint(0xFFE9C4)); s.bld(25., 34., 1, Bld::new("industrial", Use::Garage, 3, 2, 1, Roof::Flat).roof_access());
    // working litter with a reason: nets drying on rails, stores at doors, boats for sale at the gate
    s.fence("fence_wood", 5., (-14., 42.), (16., 42.), &[]); s.row("barrel", -13., 40.6, 1.1, 0.1, 5, 0.); s.stores(-10., -24.); s.stores(20., 22.); s.stores(-31., -34.); s.row("pallet", 14., -26.5, 1.5, 0., 4, 0.); s.prop("dumpster", 27.5, 14., E); s.prop("container_open", -30., -20., 0.12); s.loot(LootKind::Chest, -30., -20.6, 0.12); s.tint("van", 26., -12., 0.2, mesh::rgb(TEAL)); s.tint("car_pickup", 22.5, -20., E, mesh::rgb(0xECE2CE)); s.prop("traffic_cone", -34., 7., 0.); s.prop("traffic_cone", -34., -6.6, 0.);
    s.fence("fence_chain", 5., (31., -44.), (31., 24.), &[8., 20., 45.]); s.fence("wall_stone", 5., (-35., -43.5), (-35., -23.5), &[]);
    s.dock(-34., -30., (-1., 0.), 6, 1, 5); s.dock(-34., 32., (-1., 0.), 8, 1, 6);
    // riggers' terrace: three unlike houses along a lane, benches at the edge overlooking the yard
    s.street(&[(75., 34.), (75., -34.)], 2.9, Cover::Asphalt); s.home(63., -20., 3, house(1).tint(BLUE).accent(CORAL), 1.5, 5., 3., Fence::None, Yard::Workshop); s.home(62., 6., 3, house(3).tint(CREAM).roof_tint(0xC98A6A), 1.5, 5., 3., Fence::None, Yard::Veg); s.home(86., 14., 1, house(2).tint(PEACH).roof_tint(0x8FB0A8), 1.2, 5., 3., Fence::Picket, Yard::Boat);
    s.row("bench", 55.4, -30., 0., 23., 2, W); s.prop("nature/oak_b", 86., -14., 0.4); s.prop("picnic_table", 84., -21., 0.3); s.loot(LootKind::Floor, 84., -24., 0.); s.put("radio_mast", 58., 27., 0., Y::Ground, 0.55, WHITE);
}
fn lerp_y(x: f32, x0: f32, x1: f32, y0: f32, y1: f32) -> f32 { y0 + (y1 - y0) * (x - x0) / (x1 - x0) }

/// Old quayside town on the north shore of the bay. Story: every boat home used to be counted from the quay. Landmark: the light on the cape and the harbour lamp at the pier head.
/// Quay at 4 m, Captains' Row on a terrace at 12 m.
pub fn lanternmouth(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Lanternmouth", 560., -75., 4., 110., true, seed);
    s.pad(0., 13., 86., 63., 2.5); s.pad(0., -20., 86., 30., 16.); s.pad_y(-4., -90., 66., 22., 13., 12.);
    // streets: High Street, the quay, three cross lanes; the bank road climbs to the terrace on the east
    s.street(&[(-86., -15.), (86., -15.)], 3.8, Cover::Asphalt); s.pave(-86., 44., 86., 75., Cover::Gravel); s.street(&[(-52., -15.), (-52., 44.)], 2.6, Cover::Gravel); s.street(&[(5., -15.), (5., 44.)], 3.2, Cover::Asphalt); s.street(&[(62., -15.), (62., 44.)], 2.6, Cover::Gravel); s.street(&[(-68., -88.), (60., -88.)], 2.9, Cover::Asphalt);
    // seaward terrace, fronts on the quay: brick, gables and flats alternating, one plastered blue
    let sh = |w, d, h, r| Bld::new("brick", Use::Shop, w, d, h, r).accent(TEAL);
    s.bld(-40., 35., 2, sh(3, 3, 3, Roof::Flat).roof_access()); s.bld(-25., 35., 2, Bld::new("suburb", Use::Shop, 3, 2, 2, Roof::Gable).tint(BLUE).accent(TEAL)); s.bld(-9., 33., 2, Bld::new("brick", Use::Inn, 3, 4, 2, Roof::Flat).tint(0xF6E2C8).accent(AMBER));
    s.bld(18., 35., 2, Bld::new("brick", Use::Shop, 2, 3, 3, Roof::Gable).front_gable().accent(CORAL)); s.bld(28., 35., 2, Bld::new("suburb", Use::Shop, 2, 3, 2, Roof::Gable).front_gable().tint(STRAW).accent(TEAL)); s.bld(43., 35., 2, sh(4, 2, 2, Roof::Gable));
    // landward side of the block, fronts on High Street
    s.bld(-37., -1., 0, sh(4, 2, 2, Roof::Gable).roof_tint(0xE8A080)); s.bld(-9., 0., 0, sh(3, 3, 2, Roof::Flat)); s.bld(20., 0., 0, sh(3, 3, 3, Roof::Flat).tint(0xF0D8C0).roof_access()); s.bld(42., -1., 0, Bld::new("suburb", Use::Shop, 4, 2, 2, Roof::Gable).tint(ROSE).accent(INK_CLOTH));
    // courtyards between the rows
    s.prop("nature/oak_b", -34., 17.5, 0.6); s.prop("bench", -30., 17., W); s.prop("planter", -38., 15., 0.); s.prop("market_stall", 30., 17., S); s.stores(45., 17.); s.prop("picnic_table", -44., 19., 0.2); s.loot(LootKind::Chest, 38., 19.5, 0.); s.loot(LootKind::Floor, -20., 20., 0.);
    // north side of High Street: fish hall (nobody else has one) and three small houses under the bank
    s.bld(-62., -31., 2, Bld::new("suburb", Use::House, 3, 2, 2, Roof::Gable).tint(MINT)); s.bld(-28., -32., 2, Bld::new("industrial", Use::Shop, 5, 4, 2, Roof::Gable).hall(1).tint(0xFFF0D8).roof_tint(0x9ED0CC).accent(CORAL)); s.bld(18., -31., 2, house(6).accent(AMBER)); s.bld(38., -31., 2, house(0).tint(CREAM)); s.bld(74., -31., 2, house(4).tint(BLUE).roof_tint(0xC98A6A));
    // quay life
    for (x, r) in [(-70., 0.1f32), (-20., 0.0), (22., -0.05), (50., 0.08)] { s.tint("market_stall", x, 50.5, r + S, mesh::rgb([TEAL, CORAL, MUSTARD, 0xF4EBD3][(x.abs() as usize / 20) % 4])) } for i in 0..9 { let x = -78. + i as f32 * 19.5; s.prop("dock_post", x, 73.6, 0.); if i % 2 == 0 { s.prop("bench", x + 6., 70.8, S) } }
    s.stores(-80., 62.); s.stores(66., 60.); s.stores(-6., 66.); s.hull(-63., 63., E + 0.15, 1.35, 0xF4EBD3); s.hull(75., 52., N, 1.2, CORAL); s.row("barrel", 32., 68., 1.0, 0., 4, 0.); s.row("crate_wood", -40., 67., 1.25, 0.1, 4, 0.1); s.put("crane", 80., 66., S + 0.3, Y::Ground, 0.62, WHITE); s.prop("statue_surveyor", 5., 60., S); s.parking(-46., 60., 3.1, 0., 5, N); s.car(10., -4., N); s.car(70., -18.5, E); s.car(-75., -11.6, W); s.car(28., -18.4, W);
    s.dock(-58., 70., (0., 1.), 8, 1, 6); s.dock(5., 70., (0., 1.), 12, 2, 8); s.dock(56., 70., (0., 1.), 7, 1, 5);
    // the second quay stairs down to the sand, west end
    // Captains' Row: four proud houses, all looking over the roofs to the bay
    s.home(-54., -99., 2, house(7).tint(0xFFFFFF).accent(AMBER), 1.5, 3., 3., Fence::None, Yard::Picnic); s.home(-26., -98., 2, house(4).tint(CREAM).roof_tint(0x9FB8D8).accent(CORAL), 2., 3., 3., Fence::Picket, Yard::Orchard); s.home(4., -98., 2, house(1).tint(PEACH), 3., 3., 3., Fence::Hedge, Yard::Swings); s.home(32., -98., 2, house(3).tint(BLUE), 2., 3., 3., Fence::Picket, Yard::Veg);
    s.fence("wall_stone", 5., (-66., -76.5), (54., -76.5), &[30., 82.]); s.row("bench", -40., -79., 32., 0., 3, S); s.prop("sign_road", -82., -9.6, W);
}
/// The great light itself: on the east cape, end of Lantern Lane, seen from half the island.
pub fn cape_light(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Cape Light", 815., -220., 24., 34., false, seed); s.pad(0., 0., 20., 16., 14.); s.pave(-19., -15., 12., 15., Cover::Gravel); s.prop("lighthouse", 9., 0., 0.); s.bld(-9., -6., 2, Bld::new("brick", Use::House, 3, 2, 1, Roof::Gable).tint(0xF4EBD3)); s.fence("wall_stone", 5., (-19., 15.5), (16., 15.5), &[8.]); s.prop("bench", 4., 11., S); s.stores(-14., 8.); s.loot(LootKind::Chest, 13.5, 6., W); s.car(-15., 2., E) }

/// Container port on reclaimed ground. Story: one ship's worth of cargo never collected. Landmarks: two quay cranes. Yard at 4 m, office bank at 12 m.
pub fn port_ballast(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Port Ballast", 610., 705., 4., 110., true, seed);
    s.pad(0., 10., 78., 50., 3.); s.pad(0., -20., 78., 20., 12.); s.pad_y(10., -76., 62., 15., 13., 12.); s.pave(-78., -40., 78., 60., Cover::Asphalt); s.street(&[(62., -72.), (-50., -72.)], 3.4, Cover::Asphalt);
    s.put("crane", -34., 50., S, Y::Ground, 1.05, WHITE); s.put("crane", 26., 50., S - 0.2, Y::Ground, 1.05, WHITE);
    s.containers(-62., 4., &["3320123", "2310232"], 6.6); s.containers(-30., 4., &["1203321", "2302110"], 6.6); s.containers(8., 4., &["2331022", "1120332"], 6.6); s.containers(-62., 26., &["12302", "00121"], 6.6); s.containers(-20., 27., &["210332"], 6.6); s.containers(16., 27., &["3310"], 6.6); s.containers(46., 28., &["12023"], 6.6);
    s.bld(-46., -24., 2, Bld::new("industrial", Use::Warehouse, 6, 4, 2, Roof::Gable).hall(1).tint(0xFFFFFF)); s.bld(-4., -25., 2, Bld::new("industrial", Use::Warehouse, 4, 4, 2, Roof::Flat).hall(2).roof_access().tint(0xFFE2C4).accent(MUSTARD)); s.bld(55., -18., 1, Bld::new("industrial", Use::Garage, 5, 3, 1, Roof::Flat).roof_access().tint(0xD8B0C8)); s.bld(58., 16., 1, Bld::new("brick", Use::Office, 3, 2, 2, Roof::Flat).accent(CORAL));
    s.bld(-22., -84., 2, Bld::new("modern", Use::Office, 4, 3, 3, Roof::Flat).roof_access().accent(AMBER)); s.bld(14., -84., 2, Bld::new("brick", Use::Inn, 4, 2, 2, Roof::Gable).accent(TEAL)); s.bld(44., -85., 2, Bld::new("industrial", Use::Shop, 3, 2, 1, Roof::Flat).accent(CORAL));
    s.fence("fence_chain", 5., (-52., -61.), (68., -61.), &[24., 60., 112.]); s.parking(-20., -66., 3.2, 0., 9, N); s.tint("van", 28., -10., 0.2, mesh::rgb(MUSTARD)); s.tint("car_pickup", 22., -32., E, mesh::rgb(CORAL)); s.tint("van", -70., -6., N, WHITE); s.stores(-20., -4.); s.stores(36., 6.); s.stores(-70., 46.); s.stores(70., 44.); s.stores(4., 44.); s.row("barrier_road", -60., 57., 7., 0., 18, 0.); s.row("barrel", 40., -4., 1., 0., 5, 0.); s.prop("dumpster", 26., -14., 0.); s.row("lamp_post", -74., 38., 37., 0., 5, S); s.prop("gas_pump", 44., -52., S); s.prop("gas_pump", 47., -52., N); s.dock(-66., 56., (0., 1.), 5, 1, 4); s.dock(64., 56., (0., 1.), 6, 1, 4);
}

/// Cabins on stilts over the reed flats. Story: bird counters who never came down. Landmark: the wind-pump on the high deck. Decks at 4 m, creeks below: two levels everywhere.
pub fn stiltmere(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Stiltmere", -30., 270., 4., 90., true, seed);
    let deck = |s: &mut Site, x0: i32, z0: i32, x1: i32, z1: i32| { let (a, b) = (s.w(x0 as f32 * 5., z0 as f32 * 5.), s.w(x1 as f32 * 5., z1 as f32 * 5.)); s.p.decks.push((a, b)) };
    // boardwalk cross, squares and cabin platforms (cells of the build grid; overlaps are merged when placed)
    deck(&mut s, -1, -9, 1, 10); deck(&mut s, -11, -1, 9, 1); deck(&mut s, -4, -4, 4, 3); deck(&mut s, -12, -8, -7, -3); deck(&mut s, -11, -4, -9, 0); deck(&mut s, 4, -9, 10, -3); deck(&mut s, 7, -4, 9, 0); deck(&mut s, -10, 3, -4, 9); deck(&mut s, -5, 5, 0, 7); deck(&mut s, 3, 4, 9, 9); deck(&mut s, 0, 6, 4, 8);
    let c = |w, d, h| Bld::new("cabin", Use::Cabin, w, d, h, Roof::Gable);
    s.bld(-47.5, -30., 3, c(3, 2, 1).tint(0xFFE9C4).roof_tint(0x9FC0A8)); s.bld(37.5, -32.5, 2, c(4, 2, 2).roof_tint(0xE0A070)); s.bld(-37.5, 30., 3, c(3, 2, 2).tint(0xF0D8B8)); s.bld(32.5, 32.5, 1, c(3, 2, 1).roof_tint(0x9FC0A8)); s.bld(-7.5, -12.5, 2, Bld::new("cabin", Use::Lab, 3, 2, 2, Roof::Gable).front_gable().accent(AMBER));
    s.put("windpump", 15., -15., 0.4, Y::Abs(4.0), 1.25, mesh::rgb(AMBER));
    for (x, z, y) in [(2.5, 52.5, N), (-57.5, 2.5, E), (47.5, 2.5, W), (-2.5, -47.5, S)] { s.put("kit/cabin/stairs", x, z, y, Y::Abs(0.0), 1.0, WHITE); s.pad_y(x, z, 3.0, 3.0, 5., 0.55) }
    for (m, x, z, y) in [("picnic_table", 8., 8., 0.3f32), ("bench", -17., 10., S), ("barrel", 17., 8., 0.), ("crate_wood", -17.5, -8., 0.2), ("crate_wood", 46., -18., 0.1), ("barrel", -37., -20., 0.), ("bench", 41., 41., S), ("crate_stack", -23., 41., 0.), ("floor_lamp", -8., 11., 0.), ("floor_lamp", 12., -3., 0.), ("crate_stack", 22., -42., 0.)] { s.put(m, x, z, y, Y::Abs(4.0), 1.0, WHITE) }
    for (x, z) in [(18., 11.), (-52., -17.), (44., -20.), (-45., 41.), (20., 40.)] { let q = s.w(x, z); s.p.loot.push(LootAt { p: q, kind: LootKind::Floor, yaw: 0., y: Some(4.0) }) } let q = s.w(-56., -36.); s.p.loot.push(LootAt { p: q, kind: LootKind::Chest, yaw: E, y: Some(4.0) });
    for (x, z, y) in [(-22., 22., 0.4f32), (52., -8., 0.1), (-66., 12., 1.2), (20., 58., 0.8)] { s.put("boat_small", x, z, y, Y::Abs(-0.1), 1.0, mesh::rgb(MUSTARD)) }
}
