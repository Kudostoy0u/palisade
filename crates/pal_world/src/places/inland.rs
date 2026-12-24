//! Places in the lowlands: Carillon, Barrowmead, Windsock Field, Glasswort Co-op, Copperleaf.
use super::*;

/// Market town. Story: the bells kept the island's time until the tide clock did. Landmark: the clock tower standing free on the square.
/// Terraces of three storeys around a paved square; back lane behind; roofs are the height advantage.
pub fn carillon(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Carillon", 70., -60., 16., 110., true, seed);
    s.pad(0., 0., 93., 82., 26.); s.pave(-35., -20., 26., 26., Cover::Gravel);
    s.street(&[(-95., 30.), (95., 30.)], 3.9, Cover::Asphalt); s.street(&[(30., -85.), (30., 85.)], 3.9, Cover::Asphalt); s.street(&[(30., -46.), (-62., -46.), (-62., 30.)], 2.7, Cover::Gravel);
    // the square: tower off-centre so all four streets see it, fountain, market in two broken rows, seats under trees
    s.prop("clock_tower", -14., -6., 0.); s.prop("fountain", 10., 8., 0.);
    for (i, (x, z, y)) in [(-29., 14., E), (-29., 19.5, E), (-21., 21., N), (-15.5, 21., N), (-3., 21.5, N), (16., -13., S), (10.5, -13.5, S)].into_iter().enumerate() { s.tint("market_stall", x, z, y, mesh::rgb([CORAL, TEAL, MUSTARD, 0xF4EBD3][i % 4])) }
    for (x, z, y) in [(5.5, 8., E), (14.6, 8., W), (10., 12.6, S), (-22., -2., E), (-6., -13., S)] { s.prop("bench", x, z, y) } for (x, z) in [(-24., -13.), (20., 17.), (-3., 2.)] { s.prop("nature/birch_a", x, z, x); s.prop("planter", x + 1.9, z, W); s.prop("planter", x - 1.9, z, W) } s.stores(-26., 6.); s.stores(3., -14.); s.loot(LootKind::Chest, -14., 3.5, S); s.loot(LootKind::AmmoBox, -20.6, 18.4, 0.);
    let b = |u, w, d, h, r| Bld::new("brick", u, w, d, h, r).accent(TEAL);
    // north terrace (fronts south on the square)
    s.bld(-27.5, -28., 2, b(Use::Shop, 3, 3, 3, Roof::Flat).roof_access()); s.bld(-10., -28., 2, b(Use::Inn, 4, 3, 2, Roof::Flat).tint(0xF6E2C8).accent(AMBER)); s.bld(12.5, -28., 2, b(Use::Shop, 3, 3, 3, Roof::Flat).tint(0xFFE8D0));
    // west terrace (fronts east): gables to the street
    s.bld(-43., -12.5, 3, b(Use::Shop, 2, 3, 3, Roof::Gable).front_gable()); s.bld(-43., -2.5, 3, Bld::new("suburb", Use::Shop, 2, 3, 2, Roof::Gable).front_gable().tint(STRAW).accent(CORAL)); s.bld(-43., 10., 3, b(Use::Office, 3, 3, 3, Roof::Flat).tint(0xF0D8C0).roof_access());
    // south side of the high street
    s.bld(-50., 47., 0, b(Use::Shop, 4, 2, 2, Roof::Gable).roof_tint(0xE8A080)); s.bld(-25., 48., 0, b(Use::House, 2, 3, 3, Roof::Gable).front_gable()); s.bld(-13., 48., 0, b(Use::Shop, 3, 3, 2, Roof::Flat).tint(0xFFE8D0).accent(PLUM).roof_access()); s.bld(12., 47., 0, Bld::new("suburb", Use::Shop, 4, 2, 2, Roof::Gable).tint(ROSE).accent(TEAL));
    // east side: the bell foundry, only one of its kind, with an open yard and three unequal stacks
    s.bld(53., 0., 1, Bld::new("brick", Use::Garage, 5, 4, 2, Roof::Gable).hall(1).roof_tint(0xD0D8D8).accent(AMBER)); s.pave(65., -18., 90., 24., Cover::Dirt); s.fence_rect("wall_stone", 5., 65., -20., 90., 25., [&[], &[20.], &[], &[12.]]); for (x, z, k) in [(70., -14., 1.0f32), (74.5, -14., 0.8), (78., -14., 0.62)] { s.put("silo", x, z, 0., Y::Ground, k, mesh::rgb(0xF0C8B0)) } s.stores(72., 4.); s.stores(84., 14.); s.tint("car_pickup", 80., 2., 0.4, mesh::rgb(INK)); s.loot(LootKind::Chest, 87., -8., W);
    s.bld(48., -33., 1, b(Use::Shop, 3, 3, 2, Roof::Flat).accent(CORAL)); s.bld(49., -59., 1, b(Use::House, 4, 2, 2, Roof::Gable).tint(0xFFE8D0)); s.bld(48., 48., 0, b(Use::Shop, 3, 3, 3, Roof::Flat).roof_access()); s.bld(69., 47., 0, house(0).tint(MINT));
    // back lane: cottages with gardens, the quiet way in
    s.home(-47., -63., 2, house(1).tint(BLUE).accent(CORAL), 4.6, 6., 3., Fence::Hedge, Yard::Swings); s.home(-18., -62., 2, house(0).tint(CREAM).roof_tint(0xD8A088), 4.6, 6., 4., Fence::Picket, Yard::Veg); s.home(9., -63., 2, house(6), 4.6, 6., 3., Fence::Stone, Yard::Orchard); s.home(-77., -14., 3, house(2).tint(PEACH), 4.6, 6., 4., Fence::Picket, Yard::Picnic); s.home(-77., 50., 0, house(3).tint(CREAM), 3., 8., 4., Fence::Hedge, Yard::Hoop);
    s.home(5., 71., 1, house(5).tint(MINT), 2., 6., 4., Fence::None, Yard::Workshop); s.home(56., 72., 1, house(4).tint(STRAW).roof_tint(0x8FB0A8), 2., 6., 6., Fence::Hedge, Yard::Boat);
    s.parking(-24., 34.6, 6.5, 0., 6, E); s.parking(34.6, -14., 0., 7.0, 3, N); s.car(25.5, -62., N); s.car(-58., -20., N); s.prop("dumpster", -36., -42., N); s.stores(-52., 20.); s.prop("dumpster", 3., -41.4, 0.); s.row("trash_can", -4., 57.5, 1.1, 0., 2, 0.); s.prop("sign_road", -88., 35.5, W); s.prop("sign_road", 36., -80., N);
}

/// Mixed farm on the southern plain. Story: harvest is in, nobody came for it. Landmarks: three silos and the wind-pump. The great barn's loft is the height advantage.
pub fn barrowmead(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Barrowmead", -190., 520., 8., 110., true, seed);
    s.pad(0., 0., 80., 62., 34.); s.street(&[(-82., 0.), (82., 0.)], 3.6, Cover::Gravel); s.street(&[(0., 0.), (0., 72.)], 2.8, Cover::Dirt); s.pave(-46., -14., 14., 14., Cover::Dirt); s.pave(-62., 14., -8., 44., Cover::Dirt);
    s.bld(-30., -34., 2, Bld::new("barn", Use::Barn, 6, 6, 2, Roof::Gable).front_gable().hall(3)); s.bld(-60., 28., 3, Bld::new("barn", Use::Barn, 5, 2, 1, Roof::Gable).tint(0xF6E0C8)); s.bld(-20., 34., 0, Bld::new("barn", Use::Garage, 5, 2, 1, Roof::Gable).roof_tint(0xE0C890)); s.bld(68., -24., 1, Bld::new("barn", Use::Garage, 3, 2, 1, Roof::Gable));
    s.home(34., -24., 2, Bld::new("suburb", Use::House, 4, 3, 2, Roof::Gable).front_gable().porch().tint(CREAM).roof_tint(0xC98A6A), 7., 12., 12., Fence::Picket, Yard::Orchard); s.home(38., 24., 0, house(2).tint(STRAW), 5., 10., 7., Fence::Wood, Yard::Veg);
    for (x, z, k) in [(-66., -36., 1.1f32), (-60.5, -31., 0.9), (-67., -28.5, 0.72)] { s.put("silo", x, z, 0., Y::Ground, k, WHITE) } s.put("windpump", 62., 22., 0.3, Y::Ground, 1.35, WHITE); s.prop("water_tower", 66., 46., 0.);
    s.prop("tractor", -8., -9., 0.9); s.tint("car_pickup", 6., 8.5, E, mesh::rgb(CORAL)); s.tint("tractor", -38., 24., 0.3, mesh::rgb(TEAL));
    for (x, z) in [(-44., -8.), (-41.5, -8.), (-43., -5.9), (-6., 21.), (-3.8, 20.6), (12., -12.)] { s.prop("hay_round", x, z, x) } for k in 0..3 { for i in 0..(5 - k) { s.put("hay_bale", -52. + i as f32 * 1.5 + k as f32 * 0.75, 9.5, 0., Y::Up(k as f32 * 0.64), 1.0, WHITE) } } s.stores(-14., 9.); s.stores(-2., -20.); s.loot(LootKind::Chest, -47., 7.6, S);
    s.fence_rect("fence_wood", 5., -76., 46., -11., 61., [&[30.], &[], &[], &[]]); s.fence_rect("fence_wood", 5., 12., 40., 52., 60., [&[8.], &[], &[], &[10.]]); s.row("hay_round", 20., 50., 9., 2., 3, 0.4);
    // fields around the yard: hedged, walled or open so the plain is never one texture
    for (x0, z0, x1, z1, f) in [(-88., -132., 4., -74., 1), (18., -128., 92., -72., 2), (-176., -60., -100., 42., 0), (-180., 62., -92., 124., 2), (24., 78., 112., 132., 1), (-74., 84., -18., 150., 0)] { s.pave(x0, z0, x1, z1, Cover::Field); let (a, b) = (s.w(x0 + 1., z0 + 1.), s.w(x1 - 1., z1 - 1.)); let (lo, hi) = (a.min(b), a.max(b)); let c = (lo + hi) * 0.5; let (kind, height) = [(Crop::Maize, 2.2), (Crop::Wheat, 1.5), (Crop::Barley, 1.0)][f];
        s.p.crops.push(CropField { poly: vec![lo, vec2(hi.x, lo.y), hi, vec2(lo.x, hi.y)], kind, height, rows: if f == 1 { W } else { 0.0 }, gaps: vec![(vec2(c.x, lo.y - 5.), vec2(c.x, hi.y + 5.), 1.1), (vec2(lo.x - 5., c.y), vec2(hi.x + 5., c.y), 1.1)] }); let m = ["fence_wood", "hedge", "wall_stone"][f]; s.fence_rect(m, 5., x0 - 1.5, z0 - 1.5, x1 + 1.5, z1 + 1.5, [&[22., 23., 60.], &[12., 48.], &[40., 41.], &[30.]]); let n = 3 + f; for k in 0..n { let (x, z) = (x0 + (x1 - x0) * (0.15 + 0.7 * ((k as f32 * 0.618).fract())), z0 + (z1 - z0) * (0.2 + 0.6 * ((k as f32 * 0.381 + 0.2).fract()))); s.prop("hay_round", x, z, k as f32) } if f != 1 { s.loot(LootKind::Floor, (x0 + x1) * 0.5, z0 + 6., 0.) } }
}

/// Grass-roots airfield. Story: the Courier that never took off again. Landmark: the control tower. Runway east-west on the golden plateau.
pub fn windsock(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Windsock Field", -660., 345., 12., 135., true, seed);
    s.pad(-5., 0., 125., 34., 30.); s.pad(-10., -38., 80., 22., 26.); s.pave(-125., 8., 118., 28., Cover::Asphalt); s.pave(-60., -30., 52., 8., Cover::Gravel); s.street(&[(118., -15.), (70., -15.), (70., 8.)], 3.4, Cover::Asphalt);
    s.bld(-52., -42., 2, Bld::new("industrial", Use::Warehouse, 4, 4, 2, Roof::Gable).front_gable().hall(1).tint(0xFFF0D8).roof_tint(0xE8A080)); s.bld(-26., -42., 2, Bld::new("industrial", Use::Garage, 4, 4, 2, Roof::Gable).front_gable().hall(1)); s.bld(6., -40., 2, Bld::new("modern", Use::Office, 3, 2, 4, Roof::Flat).roof_access().accent(CORAL)); s.bld(32., -42., 2, Bld::new("brick", Use::Inn, 5, 2, 1, Roof::Gable).accent(AMBER)); s.bld(-86., -44., 3, house(5).tint(MINT));
    s.put("gear/courier", -20., -10., E + 0.35, Y::Ground, 1.0, WHITE); s.stores(-34., -16.); s.stores(-4., -4.); s.tint("van", 14., -14., 0.7, mesh::rgb(AMBER)); s.tint("car_pickup", 24., -22., N, mesh::rgb(TEAL)); s.parking(44., -24., 3.2, 0., 6, N); s.row("barrel", -44., -23., 1., 0., 6, 0.); s.row("traffic_cone", -110., 6.4, 20., 0., 12, 0.); s.row("traffic_cone", -110., 29.6, 20., 0., 12, 0.);
    s.fence("fence_chain", 5., (-125., 33.), (118., 33.), &[40., 122., 200.]); s.put("radio_mast", 62., -44., 0., Y::Ground, 0.7, WHITE); s.prop("container_open", -78., -14., 0.3); s.loot(LootKind::Chest, -78., -14.6, 0.3); s.prop("barrier_road", -100., 14., W); s.prop("barrier_road", -100., 21., W); s.stores(-104., 18.); s.stores(90., 18.); s.stores(40., 18.); s.hull(100., -26., 0.4, 1.3, CORAL); s.prop("gas_pump", 40., -8., S); s.prop("gas_pump", 43., -8., S);
}

/// Glasshouse co-operative by the hook. Story: the tomatoes went feral. Landmark: water tower over a grid of glass. Aisles between houses are the lanes.
pub fn glasswort(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Glasswort Co-op", 700., 430., 8., 90., true, seed);
    s.pad(0., 0., 60., 54., 30.); s.street(&[(-60., 0.), (56., 0.)], 3.4, Cover::Asphalt); s.street(&[(0., 0.), (0., 52.)], 3.0, Cover::Gravel); s.pave(-56., -52., 20., -8., Cover::Dirt);
    for i in 0..6 { for j in 0..3 { if (i, j) == (2, 1) || (i, j) == (4, 0) { continue } let (x, z) = (-50. + i as f32 * 9.5, -44. + j as f32 * 13.); s.prop("greenhouse", x, z, 0.); s.prop("greenhouse", x, z + 6.0, 0.); if (i + j) % 3 == 0 { s.loot(LootKind::Floor, x, z, 0.) } } } s.prop("water_tower", -31., -28., 0.); s.stores(-12., -41.); for k in 0..5 { s.prop("planter", -13. + k as f32 * 1.7, -36., 0.); s.prop("planter", -13. + k as f32 * 1.7, -33.6, 0.) }
    // open gravel ground kept free for World Systems' charge pools: 40 x 30 m centred on (785, 400), long side along x
    s.pad(85., -30., 23., 18., 14.); s.pave(65., -45., 105., -15., Cover::Gravel); s.street(&[(56., 0.), (74., -6.), (80., -14.)], 2.2, Cover::Gravel); let c = s.w(85., -30.); s.p.clear.push((c, 48.));
    s.bld(40., -30., 1, Bld::new("barn", Use::Warehouse, 4, 4, 2, Roof::Gable).front_gable().hall(1).tint(0xBFE6C8).roof_tint(0xF0F4E8)); s.bld(20., 19., 0, Bld::new("modern", Use::Shop, 4, 3, 1, Roof::Flat).roof_access().accent(AMBER)); s.home(-28., 24., 0, house(2).tint(MINT), 4.6, 14., 6., Fence::Hedge, Yard::Veg); s.bld(44., 24., 0, Bld::new("barn", Use::Garage, 3, 2, 1, Roof::Gable).tint(0xF6E0C8));
    s.tint("tractor", 26., -10., 0.4, mesh::rgb(CORAL)); s.tint("van", 8., 38., N, mesh::rgb(0xBFE6C8)); s.stores(30., -48.); s.row("crate_wood", 6., -12., 1.3, 0., 5, 0.); s.row("market_stall", 6., 8., 4.2, 0., 3, N); s.fence_rect("hedge", 5., -60., -54., 60., 54., [&[50.], &[54., 80.], &[60.], &[54., 24.]]);
}

/// Autumn village on a green. Story: the leaves are swept every morning; no one has seen by whom. Landmark: the great maple. Its hall has the island's only cream-and-russet front.
pub fn copperleaf(p: &mut Plan, seed: u64) { let mut s = Site::new(p, "Copperleaf", 365., 370., 16., 100., true, seed);
    s.pad(0., 0., 80., 60., 32.); s.street(&[(-80., 0.), (-34., 0.), (-22., -22.), (22., -22.), (34., 0.), (80., 0.)], 3.3, Cover::Asphalt); s.street(&[(-34., 0.), (-22., 22.), (22., 22.), (34., 0.)], 2.8, Cover::Gravel); s.street(&[(0., -22.), (0., -60.)], 3.3, Cover::Asphalt);
    s.put("nature/maple_b", 0., 0., 0.3, Y::Ground, 2.1, [255, 214, 190]); for k in 0..6 { let a = k as f32 * 1.047; s.prop("bench", a.sin() * 5.5, a.cos() * 5.5, a + S) } s.stores(-12., 9.); s.prop("statue_surveyor", 13., -8., 0.); s.prop("picnic_table", 12., 10., 0.4); s.prop("market_stall", -13., -9., S); s.loot(LootKind::Chest, 2.6, 2.4, 0.8);
    s.bld(-18., 42., 0, Bld::new("barn", Use::Office, 4, 4, 2, Roof::Gable).front_gable().tint(0xFFE9C8).roof_tint(0xC06A44).accent(CORAL)); s.bld(12., 40., 0, Bld::new("brick", Use::Inn, 4, 3, 3, Roof::Flat).roof_access().accent(AMBER)); s.bld(-24., -39., 2, Bld::new("brick", Use::Shop, 3, 3, 2, Roof::Flat).accent(MUSTARD)); s.bld(22., -38., 2, Bld::new("cabin", Use::Shop, 4, 2, 2, Roof::Gable).roof_tint(0xE09070).accent(CORAL));
    s.home(-58., -19., 2, house(0).tint(STRAW).roof_tint(0xC87850), 4.6, 11., 6., Fence::Stone, Yard::Orchard); s.home(-60., 18., 0, house(6), 4.6, 9., 6., Fence::Hedge, Yard::Swings); s.home(58., -19., 2, house(3).tint(PEACH).roof_tint(0xC87850), 4.6, 11., 6., Fence::Hedge, Yard::Workshop); s.home(58., 19., 0, house(4).tint(ROSE).roof_tint(0x9A6A70), 4.6, 10., 6., Fence::Stone, Yard::Veg);
    s.car(-44., 4.6, E); s.car(42., -4.6, W); s.row("hay_round", -36., 48., 0., 2.2, 3, 0.2);
}
