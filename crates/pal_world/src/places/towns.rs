//! The squares and yards of today's towns (docs/REGIONS.md): one thing to remember each place by, then what people left around it. Set by hand, the same in every match.
//! Called after `sites::all` and before `footings`, so everything here makes way for doors, paths and houses like any authored prop. One function per town: switch it off when a region replaces the place.
//! Lanes of 4 m stay free. Measure with `--example town`.
use super::*;

/// The switch for everything in this file: `false` gives the towns back as they were.
pub const ON: bool = true;
pub fn dress(p: &mut Plan, _seed: u64) { port_ballast(p); if let Some(mut s) = at(p, "Port Ballast") { yard(&mut s) } }

/// Harvest, surface and solidity of `town/...` meshes (name without the prefix).
pub fn info(name: &str) -> Option<crate::out::Info> { let i = |res, hp, yield_, surface| Some(crate::out::Info { harvest: Some(Harvest { res, hp, yield_ }), surface, solid: true });
    match name { "tub" => Some(crate::out::info("clutter/bathtub")), "tub_stack" => i(Resource::Brick, 240.0, 30, Surface::Concrete), "pallet_stack" => i(Resource::Wood, 220.0, 36, Surface::Wood), "forklift" => i(Resource::Metal, 420.0, 60, Surface::Metal), _ => None } }

/// Flat marks lie 1.2 cm above level paving, long side along X.
fn mark(s: &mut Site, m: &str, x: f32, z: f32, yaw: f32, tint: [u8; 3]) { s.put(m, x, z, yaw, Y::Up(0.012), 1.0, tint) }

/// An existing place as a `Site`, without announcing it a second time.
fn at<'a>(p: &'a mut Plan, name: &str) -> Option<Site<'a>> { let c = p.pois.iter().find(|q| q.name == name)?.pos; let y = p.pads.iter().rev().find(|q| (c - q.c).abs().cmple(q.half).all()).map_or(0.0, |q| q.y + 0.1); Some(Site { p, c, y, rng: pal_core::math::Rng::new(1), name: name.into() }) }

/// The box of bathtubs. Somebody finally opened a container that nobody had collected, and nineteen tubs came out: thick at the doors, thinner toward the water, every one lying along its own ray; the dockers kept two, at the edge, with the view.
fn port_ballast(p: &mut Plan) { let Some(mut s) = at(p, "Port Ballast") else { return }; let s = &mut s;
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
    s.prop("bathtub", 9.6, 54.0, W + 0.12); s.prop("barrel", 11.0, 54.2, 0.); s.prop("bathtub", 12.4, 53.9, W - 0.1); s.prop("trash_can", 11.0, 52.4, 0.); s.prop("hand_cart", 3.6, 49.4, 2.2);
    // unpacking: empty pallets beside the doors and the sack truck that gave up
    s.prop("pallet", c.x - 3.0, c.y + 1.6, 0.3); s.put("pallet", c.x - 3.0, c.y + 1.6, 0.12, Y::Up(0.15), 1.0, WHITE); s.prop("hand_trolley", c.x + 2.4, c.y + 2.6, 2.6);
    // paint: edge line of the quay road, and an old arrow that says what the fan says
    for i in 0..9 { mark(s, "mark_lane", -36.0 + 5.0 * i as f32, 34.4, 0., WHITE) } mark(s, "mark_lane_end", 7.8, 34.4, 0., WHITE); mark(s, "mark_arrow", c.x + 0.4, c.y + 14.6, S, WHITE);
    // what ran out of the tubs and what dripped from the cranes
    mark(s, "mark_puddle", 10.9, 55.6, 0.2, WHITE); mark(s, "mark_puddle", -12.2, 47.4, 1.1, WHITE); mark(s, "mark_oil", 24.6, 47.6, 0.4, WHITE); mark(s, "mark_oil", -33.0, 47.0, 2.0, WHITE); s.prop("drain_cover", 4.0, 34.9, 0.); s.prop("rope_coil_heavy", 15.6, 54.6, 0.7);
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
