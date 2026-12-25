//! The squares and yards of today's towns (docs/REGIONS.md): one thing to remember each place by, then what people left around it. Set by hand, the same in every match.
//! Called after `sites::all` and before `footings`, so everything here makes way for doors, paths and houses like any authored prop. One function per town: switch it off when a region replaces the place.
//! Lanes of 4 m stay free. Measure with `--example town`.
use super::*;

/// The switch for everything in this file: `false` gives the towns back as they were.
pub const ON: bool = true;
pub fn dress(p: &mut Plan, _seed: u64) { tub_yard(p, vec2(11., 54.)); if let Some(mut s) = at(p, "Port Ballast") { yard(&mut s) } }

/// Harvest, surface and solidity of `town/...` meshes (name without the prefix).
pub fn info(name: &str) -> Option<crate::out::Info> { let i = |res, hp, yield_, surface| Some(crate::out::Info { harvest: Some(Harvest { res, hp, yield_ }), surface, solid: true });
    match name { "tub" => Some(crate::out::info("clutter/bathtub")), "tub_stack" => i(Resource::Brick, 240.0, 30, Surface::Concrete), "pallet_stack" => i(Resource::Wood, 220.0, 36, Surface::Wood), "forklift" => i(Resource::Metal, 420.0, 60, Surface::Metal),
        "screen" => i(Resource::Wood, 900.0, 90, Surface::Wood), "lorry" => i(Resource::Metal, 650.0, 90, Surface::Metal), "popcorn" => i(Resource::Wood, 120.0, 4, Surface::Fabric), "speaker" => i(Resource::Metal, 60.0, 8, Surface::Metal), "stall_board" => i(Resource::Wood, 40.0, 4, Surface::Wood), "ashore" => i(Resource::Metal, 650.0, 90, Surface::Metal), "wind_shelter" => i(Resource::Wood, 300.0, 40, Surface::Wood), "bean_boat" => i(Resource::Wood, 240.0, 34, Surface::Wood), "boot_row" | "boot_trail" => i(Resource::Wood, 40.0, 4, Surface::Fabric), "tub_seat" => Some(crate::out::info("clutter/bathtub")), "marquee" => i(Resource::Wood, 300.0, 40, Surface::Wood), "snack_hut" | "boat_shed" => i(Resource::Wood, 450.0, 60, Surface::Wood), _ => None } }

/// Flat marks lie 1.2 cm above level paving, long side along X.
fn mark(s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, tint: [u8; 3]) { s.put(m, x, z, yaw, Y::Up(0.012), 1.0, tint) }

/// An existing place as a `Site`, without announcing it a second time.
fn at<'a>(p: &'a mut Plan, name: &str) -> Option<Site<'a>> { let c = p.pois.iter().find(|q| q.name == name)?.pos; let y = p.pads.iter().rev().find(|q| (c - q.c).abs().cmple(q.half).all()).map_or(0.0, |q| q.y + 0.1); Some(Site { p, c, y, rng: pal_core::math::Rng::new(1), name: name.into() }) }

/// The box of bathtubs. Somebody finally opened a container that nobody had collected, and nineteen tubs came out: thick at the doors, thinner toward the water, every one lying along its own ray; the dockers kept two, at the edge, with the view.
pub fn tub_yard(p: &mut Plan, kept: Vec2) { let Some(mut s) = at(p, "Port Ballast") else { return }; let s = &mut s;
    // burst open on the yard between the two cranes, doors to the quay; behind it 4 m of quay road stay free along the container rows
    let c = vec2(-9.0, 38.2); s.put("container_open", c.x, c.y, S, Y::Ground, 1.0, mesh::rgb(CORAL)); let q = s.w(c.x, c.y + 2.45); let y = Some(s.y + 0.07); s.p.loot.push(LootAt { p: q, kind: LootKind::Chest, yaw: S, y }); // on the container's own floor, 0.6 m inside the doors: at ground level it lies in the floor and is moved out through the wall
    // a place in the fan: degrees from straight at the water (positive = east), metres from the doors; and the yaw that lays a tub along that ray
    let ray = |deg: f32, r: f32| { let a = deg.to_radians(); (c.x + a.sin() * r, c.y + 3.3 + a.cos() * r, a - W) };
    // most of them came to rest close to the doors; the farther out, the fewer. White as ordered, a third teal, two still in red primer
    let (white, teal, primer) = (mesh::rgb(0xFBF8F2), mesh::rgb(TEAL), mesh::rgb(0xA4503C));
    // still packed: two tubs with pallets between, 1.53 m, what one hides behind; the tint is the upper tub's. The fifth went to the right, where the yard is empty
    for (deg, r, t) in [(-52.0f32, 5.2f32, white), (27.0, 5.6, teal), (-12.0, 8.4, primer), (40.0, 9.2, teal), (36.0, 14.9, white)] { let (x, z, yaw) = ray(deg, r); s.put("town/tub_stack", x, z, yaw, Y::Ground, 1.0, t) }
    // single ones: 0.6 m, to jump over; they do not hide anybody
    for (deg, r, off, t) in [(-37.0f32, 2.7f32, 0.1f32, white), (36.0, 2.8, -0.12, white), (-25.0, 5.4, 0.14, white), (56.0, 5.6, -0.1, teal), (-37.0, 8.6, 0.1, white), (13.0, 8.0, -0.12, primer), (-22.0, 12.6, 0.16, white), (12.0, 13.4, -0.2, white)] { let (x, z, yaw) = ray(deg, r); s.put("town/tub", x, z, yaw + off, Y::Ground, 1.0, t) }
    // one was tried out on the spot, with rack and towel
    let (x, z, yaw) = ray(1.0, 5.0); s.prop("bathtub", x, z, yaw + 0.05);
    // the two that were kept, side by side at the edge, a barrel for a table; and the only cart in the port, with room for exactly one more
    let (kx, kz) = (kept.x, kept.y); s.prop("bathtub", kx - 1.4, kz, W + 0.12); s.prop("barrel", kx, kz + 0.2, 0.); s.prop("bathtub", kx + 1.4, kz - 0.1, W - 0.1); s.prop("trash_can", kx, kz - 1.6, 0.); s.prop("hand_cart", 3.6, 49.4, 2.2);
    // unpacking: empty pallets beside the doors and the sack truck that gave up
    s.prop("pallet", c.x - 3.0, c.y + 1.6, 0.3); s.put("pallet", c.x - 3.0, c.y + 1.6, 0.12, Y::Up(0.15), 1.0, WHITE); s.prop("hand_trolley", c.x + 2.4, c.y + 2.6, 2.6);
    // paint: edge line of the quay road, and an old arrow that says what the fan says
    for i in 0..9 { mark(s, "mark_lane", -36.0 + 5.0 * i as f32, 34.4, 0., WHITE) } mark(s, "mark_lane_end", 7.8, 34.4, 0., WHITE); mark(s, "mark_arrow", c.x + 0.4, c.y + 14.6, S, WHITE);
    // what ran out of the tubs and what dripped from the cranes
    mark(s, "mark_puddle", kx - 0.1, kz + 1.6, 0.2, WHITE); mark(s, "mark_puddle", -12.2, 47.4, 1.1, WHITE); mark(s, "mark_oil", 24.6, 47.6, 0.4, WHITE); mark(s, "mark_oil", -33.0, 47.0, 2.0, WHITE); s.prop("drain_cover", 4.0, 34.9, 0.); s.prop("rope_coil_heavy", 15.6, 54.6, 0.7);
}
/// The rest of the yard, so that nobody crosses the asphalt without a place to go to. The day the work stopped, seen at three spots.
fn yard(s: &mut Site) {
    let (cream, rust) = (mesh::rgb(0xE9DDC3), mesh::rgb(0xA4503C));
    // east: a lane was painted to the jetty, then somebody parked a container across it; the forklift came round it too fast and lost its load
    for i in 0..5 { for x in [55.4f32, 60.6] { mark(s, "mark_lane", x, 37.0 + 5.0 * i as f32, W, WHITE) } }
    s.put("shipping_container", 58.2, 45.4, W + 0.13, Y::Ground, 1.0, cream); s.put("town/forklift", 47.6, 42.4, W + 0.22, Y::Ground, 1.0, mesh::rgb(MUSTARD)); mark(s, "mark_oil", 48.6, 42.8, 0.8, WHITE);
    s.prop("pallet", 44.4, 41.6, 0.5); s.put("crate_wood", 44.5, 41.7, 0.62, Y::Up(0.15), 1.0, WHITE); s.prop("crate_wood", 43.0, 42.9, 1.1); s.prop("crate_wood", 42.6, 40.6, 0.25);
    s.prop("town/pallet_stack", 71.6, 35.2, 0.2); s.prop("town/pallet_stack", 41.6, 51.6, 0.9); s.prop("town/pallet_stack", 9.6, 41.4, 0.35);
    // west: the post van that came for the parcels, and what was put beside it
    s.put("van", -61.6, 47.4, 0.42, Y::Ground, 1.0, WHITE); s.prop("town/pallet_stack", -58.0, 51.6, 0.5); s.prop("hand_trolley", -59.8, 52.6, 2.4); s.prop("town/pallet_stack", -50.8, 43.0, 0.05); s.prop("town/pallet_stack", -49.5, 43.2, 0.16); s.prop("crate_wood", -52.4, 43.6, 0.7);
    // in front of the offices: one bay, one car that never left; pallets behind the flat warehouse and at the foot of the slope
    mark(s, "mark_hatch", 45.6, 2.6, 0., WHITE); s.put("car_sedan", 48.4, 2.4, 0.06, Y::Ground, 1.0, rust); s.prop("town/pallet_stack", 38.6, -1.4, 0.3);
    s.prop("town/pallet_stack", 13.2, -14.6, 0.08); s.prop("town/pallet_stack", 34.6, -26.8, 1.2); s.prop("town/pallet_stack", 35.8, -27.4, 1.34); s.prop("barrel", 33.4, -26.0, 0.);
}

// ---------- the land behind the port ----------
/// The switch for the drive-in and the boat gardens: `false` gives the bare meadow back.
pub const MEADOWS_ON: bool = true;
/// Call it behind `sites::all`: before it, the worn tracks of the houses nearby would seek the lane and run through the seats.
pub fn meadows(p: &mut Plan, seed: u64) { if MEADOWS_ON { drive_in(p, seed); boat_gardens(p, seed) } if BOOTS_ON { odd_boots(p, seed) } }

/// "The Brake Test". A drive-in cinema on the slope behind the port, seats for cars and for bathtubs. During the showing the popcorn lorry lost its brakes at the snack hut, came down the aisle and went straight through the screen; nobody has moved since, because the picture is better now.
/// Plan coordinates: origin in the middle of the screen, audience at -Z, +X to the audience's left. The whole plan is turned so that the seats rise to the east: the screen stands in the sun and the lane runs straight into the aisle.
fn drive_in(p: &mut Plan, seed: u64) {
    p.roads.push(Road { pts: [(649.0, 574.5), (636., 575.), (612., 579.), (572., 586.), (534., 586.5), (505., 583.), (484., 584.5)].map(|q: (f32, f32)| vec2(q.0, q.1)).to_vec(), half: 1.6, cover: Cover::Gravel, pins: vec![], bridges: vec![], street: false, name: "Drive-in lane".into() });
    let mut site = Site::new(p, "Drive-in", 425., 580., 19.5, 48., false, seed); let s = &mut site; let (red, teal, sun, sky, milk) = (mesh::rgb(CORAL), mesh::rgb(TEAL), mesh::rgb(MUSTARD), mesh::rgb(0x7FA3BD), mesh::rgb(0xF4EBD3));
    s.pad(-3.0, 0.0, 6.5, 10.5, 9.0); for a in [-12.0f32, -26.0, -40.0] { let c = s.w(-a, 0.0); s.p.clear.push((c, 19.0)) }
    // the lorry's own two tracks through the grass, from the hut straight into the hole; it swerved once
    if DUG_ON { let q: Vec<Vec2> = [(58.6f32, 4.5f32), (53.0, 3.7), (48.0, 4.3), (41.0, 4.9), (32.0, 4.1), (22.0, 4.6), (12.0, 4.4), (3.6, 4.5)].iter().map(|(z, x)| vec2(425.0 + z, 580.0 + x)).collect(); trod(s.p, &q, 1.3); s.p.clear.push((vec2(479.0, 582.5), 5.0)) } // from 1.3 m on `road_wear` lays the two ruts
    let mut set = |m: &str, x: f32, z: f32, yaw: f32, y: Y, tint: [u8; 3]| s.put(m, -z, x, yaw + E, y, 1.0, tint); let g = Y::Ground;
    set("town/screen", 0.0, 0.0, N, g, WHITE); set("town/lorry", 4.5, 4.75, S + 0.03, g, sun); set("town/popcorn", 4.4, -1.9, 0.2, g, WHITE); set("town/pallet_stack", -4.6, 5.8, 0.3, g, WHITE);
    // six rows, 7 m apart; the lorry's aisle (x 2.4 .. 6.6) is swept clean. c = saloon, p = pickup turned round, its bed is the bench, v = van, t = tub, T = two tubs, s = sofa from home, . = free
    const ROWS: [&str; 6] = ["TtT Tt", ".Tc sT", "cpt c.", "c.v pc", "vc. cT", ".cp .v"]; const X: [f32; 6] = [-16.5, -9.6, -2.6, 0.0, 10.6, 17.4];
    let paint = [red, sky, milk, sun, teal, mesh::rgb(0x5C8A62), mesh::rgb(0x70808C)]; let mut n = 0usize; let mut rng = pal_core::math::Rng::new(seed ^ 0xD21_5E1);
    for (r, row) in ROWS.iter().enumerate() { for (i, what) in row.chars().enumerate() { if matches!(what, ' ' | '.') { continue } let (x, z, c) = (X[i] + rng.range(-0.4, 0.4), -9.5 - 7.0 * r as f32 + rng.range(-0.5, 0.5), paint[(n * 3 + r) % paint.len()]); n += 1;
        let yaw = (x * 0.012).clamp(-0.25, 0.25) + rng.range(-0.09, 0.09); // every seat is turned a little to the middle of the screen
        match what { 'c' => set("car_sedan", x, z, S + yaw, Y::Tilt, c), 'v' => set("van", x, z, S + yaw, Y::Tilt, c), 'p' => set("car_pickup", x, z, yaw, Y::Tilt, c), 't' => set("town/tub_seat", x, z, S + yaw, g, c),
            'T' => { set("town/tub_seat", x - 1.15, z, S + yaw + 0.10, g, c); set("town/tub_seat", x + 1.15, z + 0.1, S + yaw - 0.10, g, milk) } _ => { set("sofa", x, z, S + yaw, g, WHITE); set("floor_lamp", x - 1.5, z - 0.1, 0.4, g, WHITE); set("room/coffee_table", x + 1.65, z + 0.1, 0.1, g, WHITE); set("armchair", x + 2.75, z + 0.2, S + yaw + 0.35, g, WHITE) } }
        if !matches!(what, 't' | 's') && (i + r) % 2 == 0 { set("town/speaker", x + if i < 3 { -2.3 } else { 2.3 }, z - 0.4, S, g, WHITE) } } }
    // the snack hut at the top, where the lorry was unloading; the queue has left its tables
    for (m, x, z, yaw, c) in [("town/snack_hut", -5.4f32, -57.0f32, S, teal), ("ice_cart", -0.6, -56.6, S + 0.3, WHITE), ("trash_can", -8.4, -54.4, 0., WHITE), ("picnic_table", -11.2, -53.6, 0.2, WHITE), ("picnic_table", -15.6, -55.8, 1.3, WHITE), ("crate_stack", -8.6, -58.6, 0.1, WHITE), ("hand_trolley", -2.0, -59.6, 2.2, WHITE), ("bench", 11.8, -53.4, S, WHITE), ("trash_can", 14.0, -53.4, 0., WHITE)] { set(m, x, z, yaw, g, c) }
    // low walls hold the sides; whoever came on foot sits on them
    for (x, z0, m) in [(-24.0f32, -46.0f32, 3), (-24.0, -22.0, 2), (25.0, -40.0, 3), (25.0, -14.0, 2)] { for i in 0..m { set("wall_stone", x, z0 + 5.0 * i as f32, W, Y::Span, WHITE) } }
    s.pad_y(57.0, -5.4, 3.4, 4.0, 6.0, 23.0); s.loot(LootKind::Chest, 60.2, -5.4, E); s.loot(LootKind::Floor, 51.6, -11.2, 0.); s.loot(LootKind::Floor, -2.2, -4.4, 0.); s.loot(LootKind::Chest, -3.6, -6.0, W);
    // the queue along the lane: those who came late, and the programme at the turning
    abs(s, "town/marquee", 632.4, 569.6, 0.62, WHITE); for (m, x, z, yaw, c) in [("car_sedan", 498.5, 579.6, 1.50f32, red), ("van", 507.2, 579.8, 1.45, milk), ("car_pickup", 524.0, 581.7, 1.47, sky), ("car_sedan", 547.0, 582.9, 1.57, sun), ("car_sedan", 555.4, 582.8, 1.58, teal), ("van", 578.0, 581.4, 1.74, red), ("car_pickup", 601.0, 577.3, 1.75, milk)] { abs(s, m, x, z, yaw, c) }
    // two had enough, put the bathtubs off the trailer right there and laid the table
    abs(s, "town/tub_seat", 550.4, 576.8, W + 0.3, milk); abs(s, "town/tub_seat", 550.8, 574.8, W - 0.1, red); abs(s, "picnic_table", 555.8, 575.4, 0.3, WHITE);
    // the lorry was not alone: one tub of the last row rolled downhill to the south as well, 70 m, until the old field wall stopped it; a pickup has come to fetch it
    let c = s.c; for i in 0..5 { s.put("wall_stone", 455.0 + 5.0 * i as f32 - c.x, 656.5 - 0.5 * i as f32 - c.y, 0.1, Y::Span, 1.0, WHITE) } abs(s, "town/tub_seat", 465.6, 654.74, W + 0.1, sky); s.put("car_pickup", 472.6 - c.x, 649.4 - c.y, W + 0.5, Y::Tilt, 1.0, sun); s.loot(LootKind::Floor, 463.0 - c.x, 653.6 - c.y, 0.);
}
/// Between the two places and round them: what the people who mow and mend here have put down. Every piece hides a crouching player; no two equal ones within 40 m.
fn work_left(s: &mut Site) {
    for (m, x, z, yaw, c) in [("stone_heap", 440.0f32, 627.0f32, 0.6f32, WHITE), ("farm_trailer", 553.0, 604.0, 0.5, mesh::rgb(CORAL)), ("bale_rounds", 604.0, 549.0, 0.5, WHITE), ("log_stack", 521.0, 549.0, 1.2, WHITE), ("stone_heap", 676.0, 592.0, 2.1, WHITE), ("log_stack", 708.0, 645.0, 0.4, WHITE), ("bale_stack", 664.0, 545.0, 0.9, WHITE),
        ("farm_trailer", 711.0, 558.0, 1.25, mesh::rgb(TEAL)), ("log_stack", 765.0, 577.0, 2.6, WHITE), ("bale_rounds", 754.0, 536.0, 1.9, WHITE), ("stone_heap", 795.0, 549.0, 0.2, WHITE)] { let q = s.c; s.put(m, x - q.x, z - q.y, yaw, if m == "farm_trailer" { Y::Tilt } else { Y::Ground }, 1.0, c) }
}
/// A thing at world coordinates, for what lies along a road and not in the place itself.
fn abs(s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, tint: [u8; 3]) { let c = s.c; s.put(m, x - c.x, z - c.y, yaw, Y::Ground, 1.0, tint) }

/// "Keel Gardens". The boats that no longer float were carried up from the cove, turned over and made into sheds; beans climb over them. Five round one green, every door towards the table in the middle, and one more on its way.
fn boat_gardens(p: &mut Plan, seed: u64) {
    let mut site = Site::new(p, "Keel Gardens", 735., 600., 5.8, 30., false, seed); let s = &mut site; let (red, teal, sun, sky, milk) = (mesh::rgb(CORAL), mesh::rgb(TEAL), mesh::rgb(MUSTARD), mesh::rgb(0x7FA3BD), mesh::rgb(0xF4EBD3));
    // place, level of its floor, colour; the door (-Z) looks to the green
    for (x, z, y, c) in [(-13.5f32, -6.5f32, 7.2f32, teal), (-3.5, -13.0, 5.6, milk), (10.5, -11.0, 5.2, red), (15.5, 2.5, 6.2, sky), (-10.5, 9.0, 7.6, sun)] { let yaw = x.atan2(z); s.pad_y(x, z, 3.0, 3.0, 5.0, y); s.put("town/boat_shed", x, z, yaw, Y::Ground, 1.0, c); let q = s.w(x, z); s.p.clear.push((q, 6.0)) }
    // the green: one table, one fire, washing between two sheds
    s.prop("picnic_table", 0.6, 0.4, 0.4); s.prop("campfire", 3.8, 3.4, 0.); s.prop("armchair", 5.6, 5.0, -2.4); s.prop("bench", 1.6, 5.6, 0.3); s.prop("washing_line", 4.0, -14.6, 0.1); s.prop("wheelbarrow", 3.8, 13.6, 0.9); s.prop("scarecrow", 9.0, 13.5, 0.4); s.prop("barrel", -10.2, -8.2, 0.);
    // beds behind the sheds, each with its own path
    if DUG_ON { dug(s) } else { for (x, z, yaw) in [(6.5f32, 11.0f32, 0.0f32), (6.5, 14.0, 0.0), (11.6, 11.0, 0.0), (11.6, 14.0, 0.0), (-4.6, 13.6, 0.2), (-19.4, -2.0, W), (-19.4, 3.4, W)] { s.prop("lantern/garden_bed", x, z, yaw) } }
    for (x, z, yaw) in [(0.0f32, 19.0f32, 0.05f32), (5.0, 19.3, 0.05), (10.0, 19.5, 0.02), (21.5, 9.0, W), (21.5, 14.0, W)] { s.put("wall_stone", x, z, yaw, Y::Span, 1.0, WHITE) }
    s.loot(LootKind::Chest, 1.4, -7.2, 0.); s.loot(LootKind::Floor, 1.6, 1.8, 0.); s.loot(LootKind::Floor, 8.0, -6.0, 0.);
    // towards the cove: the next one, still on its trestles, and the one after that, which does not know yet
    s.put("lantern/hull_upturned", 37.0, -2.0, 0.5, Y::Ground, 1.0, WHITE); s.prop("log_pile", 40.6, -9.0, 0.2); s.prop("hand_cart", 33.0, 8.6, 2.0); s.put("boat_small", 45.0, -26.0, 1.2, Y::Tilt, 1.0, sky); for i in 0..3 { s.put("wall_stone", 40.5 + 0.6 * i as f32, 9.0 + 5.0 * i as f32, W + 0.12, Y::Span, 1.0, WHITE) } s.loot(LootKind::Floor, 38.0, -5.6, 0.);
    // north: the nursery. A rowing boat full of straw, and the scarecrow is its captain; bees and a greenhouse beside it
    s.put("boat_small", 4.0, -42.0, 1.35, Y::Ground, 1.0, red); s.put("scarecrow", 4.0, -42.0, 2.6, Y::Up(0.16), 1.0, WHITE); s.prop("hay_bale", 6.4, -39.6, 0.5); s.pad_y(18.0, -40.0, 4.0, 4.0, 5.0, 6.95); s.prop("greenhouse", 18.0, -40.0, 0.1); for (x, z) in [(19.68f32, -42.8f32), (15.8, -42.41)] { s.put("barrel", x, z, 0.4, Y::Up(0.02), 1.0, sky) } // rain barrels in the two corners in front of the benches, where a walker got wedged
    for (x, z) in [(26.4f32, -43.0f32), (28.2, -42.4), (30.0, -42.8)] { s.prop("beehive", x, z, S) } for i in 0..5 { s.put("wall_stone", 2.0 + 5.0 * i as f32, -47.5, 0.04, Y::Span, 1.0, WHITE) } s.loot(LootKind::Floor, 12.0, -41.0, 0.);
    // west: the stall by the road, money goes into the tin; nobody minds it
    s.prop("market_stall", -30.6, 17.0, W); s.prop("town/stall_board", -30.6, 17.0, W); s.prop("crate_stack", -28.0, 20.6, 0.3); s.prop("wheelbarrow_loaded", -30.0, 12.6, 1.0); s.prop("bicycle", -27.6, 14.2, 0.8); for i in 0..3 { s.put("wall_stone", -28.0 + 5.0 * i as f32, 41.0 + 0.3 * i as f32, -0.06, Y::Span, 1.0, WHITE) }
    work_left(s);
    // south, over the port: the harbour watcher's tent
    s.prop("tent", -3.0, 78.0, 2.2); s.prop("campfire", -7.0, 81.0, 0.); s.prop("bench", -10.0, 82.2, 1.0); s.loot(LootKind::Floor, -5.6, 76.4, 0.);
}

// ---------- the beach west of the port ----------
/// The switch for the beach of the left boots: `false` gives the bare sand back.
pub const BOOTS_ON: bool = true;
/// "Odd Boots". A container came ashore, lot 1 of 2, all left boots. Somebody has set them out in rows, a place kept free beside each one, and waits in a wind shelter for lot 2. The only right boot on this beach stands behind his back and has flowers in it.
fn odd_boots(p: &mut Plan, seed: u64) {
    let mut site = Site::new(p, "Odd Boots", 310., 770., 1.0, 34., false, seed); let s = &mut site;
    let c = s.w(1.0, 6.0); s.p.clear.push((c, 17.0));
    // the container points from the sea to the rows; its boots mark the way
    s.put("town/ashore", -15.0, 17.0, -1.02, Y::Ground, 1.0, mesh::rgb(0x3E8E8A)); s.put("town/boot_trail", -8.4, 12.4, 0.55, Y::Span, 1.0, WHITE); s.put("town/boot_trail", -3.6, 9.4, 0.50, Y::Span, 1.0, WHITE);
    for (i, c) in [CORAL, MUSTARD, TEAL, 0xF4EBD3, 0x34466E].into_iter().enumerate() { let d = 1.15 * (i as f32 - 2.0); s.put("town/boot_row", 3.0 + 0.66 * d, 6.0 - 0.755 * d, -0.718, Y::Span, 1.0, mesh::rgb(c)) }
    s.put("town/wind_shelter", 10.0, -2.0, 2.424, Y::Ground, 1.0, WHITE); s.prop("campfire", 6.6, -1.2, 0.); s.loot(LootKind::Chest, 12.2, -3.4, -0.718);
    // what the sea and he have piled up; the view between them stays open
    s.prop("town/pallet_stack", -5.0, -11.0, 0.4); s.prop("log_stack", -34.0, 16.0, 0.9); s.prop("log_stack", 22.0, 8.0, 2.2); s.put("lantern/hull_upturned", 27.0, -15.0, 0.7, Y::Ground, 1.0, WHITE); s.prop("town/pallet_stack", 31.0, -36.0, 1.2); s.prop("nature/rock_l_a", -26.0, -4.0, 0.8);
    s.prop("nature/log_a", 13.0, 14.0, 0.5); s.prop("nature/log_a", -17.0, 3.0, 2.3); s.prop("crate_wood", -9.6, 17.4, 0.5); s.prop("pallet", 7.6, 3.4, 0.9);
    s.loot(LootKind::Floor, -3.2, -9.0, 0.); s.loot(LootKind::Floor, 24.4, -12.0, 0.); s.loot(LootKind::Floor, -31.4, 14.6, 0.);
}

/// The switch for the paths, the beds between the sheds and the tracks in the cinema's grass: `false` gives back the beds behind the sheds and the untouched meadow.
pub const DUG_ON: bool = true;
fn trod(p: &mut Plan, pts: &[Vec2], half: f32) { p.paths.push(Road { pts: pts.to_vec(), half, cover: Cover::Dirt, pins: vec![], bridges: vec![], street: false, name: "trodden".into() }) }
/// What a year of living there has done to the ground of Keel Gardens: a wheel of paths from door to door and to the table, short grass, and between the sheds the beds behind low fences. Three old rowing boats full of earth stand on the green; each hides a crouching player.
fn dug(s: &mut Site) {
    let c = s.c; let w = |q: (f32, f32)| vec2(c.x + q.0, c.y + q.1);
    for (pts, half) in [(&[(-10.3f32, -4.9f32), (-6.4, -7.5), (-2.6, -9.5), (2.8, -9.6), (8.0, -8.4), (10.6, -3.4), (11.9, 1.9), (9.3, 7.2), (2.6, 9.3), (-4.0, 8.9), (-7.8, 6.7), (-9.4, 1.0), (-10.3, -4.9)][..], 0.62f32), // from door to door
        (&[(-10.3, -4.9), (-2.4, -0.9)], 0.55), (&[(-2.6, -9.5), (-0.2, -2.4)], 0.55), (&[(8.0, -8.4), (2.6, -1.6)], 0.55), (&[(11.9, 1.9), (3.2, 0.7)], 0.55), (&[(-7.8, 6.7), (-1.6, 1.9)], 0.55), // to the table
        (&[(-6.4, -7.5), (-7.8, -12.6), (-5.4, -22.0), (-0.6, -31.0), (1.2, -37.2)], 0.6), (&[(10.6, -3.4), (17.0, -5.2), (26.0, -4.8), (33.0, -3.2)], 0.6), (&[(-9.4, 1.0), (-17.0, 1.4), (-22.0, 6.6), (-25.0, 13.6), (-27.4, 17.2)], 0.6), (&[(-4.0, 8.9), (-4.8, 14.0), (-5.2, 21.0), (-8.0, 36.0), (-5.4, 54.0), (-5.6, 73.0)], 0.55)] { let q: Vec<Vec2> = pts.iter().map(|q| w(*q)).collect(); trod(s.p, &q, half) }
    let mut short = |x0: f32, z0: f32, x1: f32, z1: f32, fade: f32, grass: f32| s.p.looks.push(Look { lo: w((x0, z0)), hi: w((x1, z1)), fade, tint: [1.06, 1.02, 0.90], grass });
    short(-9.0, -7.5, 10.0, 8.5, 5.0, 0.30); for (x, z) in [(-13.5f32, -6.5f32), (-3.5, -13.0), (10.5, -11.0), (15.5, 2.5), (-10.5, 9.0)] { short(x - 3.4, z - 3.4, x + 3.4, z + 3.4, 3.0, 0.35) } short(-1.0, 11.0, 13.4, 16.4, 2.5, 0.35); s.p.clear.push((w((0.0, 0.0)), 20.0));
    for (x, z, yaw, tint) in [(-4.5f32, -5.0f32, 2.30f32, CORAL), (7.2, -2.6, 0.38, TEAL), (-2.6, 6.0, 1.24, MUSTARD)] { s.put("town/bean_boat", x, z, yaw, Y::Ground, 1.0, mesh::rgb(tint)) }
    for (x, z, yaw) in [(-12.0f32, -9.6f32, -0.449f32), (-11.0, -11.6, -0.449), (16.1, -0.8, -0.16), (12.9, -8.7, 0.809), (14.4, -7.1, 0.809), (-14.9, -3.4, -0.449), (-15.9, -1.4, -0.449), (-12.7, 6.4, 0.709), (-14.2, 4.6, 0.709), (0.9, 12.4, 0.0), (0.9, 15.2, 0.0), (6.5, 12.0, 0.0), (6.5, 15.0, 0.0), (11.6, 12.0, 0.0), (11.6, 15.0, 0.0)] { s.prop("lantern/garden_bed", x, z, yaw) }
    // low fences at the back of the beds, fronts outwards; the paths leave through the gaps
    for (a, d, n) in [((-16.6f32, -8.6f32), (0.636f32, -0.772f32), 3), ((13.4, -13.6), (0.72, 0.694), 3), ((19.6, -2.6), (-0.07, 0.998), 2), ((-13.6, 11.6), (-0.594, -0.804), 3), ((-19.0, -0.6), (0.30, -0.954), 3)] { for i in 0..n { let t = 2.5 * i as f32 + 1.25; s.put("fence_picket", a.0 + d.0 * t, a.1 + d.1 * t, (-d.1).atan2(d.0), Y::Span, 1.0, WHITE) } }
}
