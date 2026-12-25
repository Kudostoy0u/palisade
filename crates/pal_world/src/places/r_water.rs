//! Region `water`: Stiltmere, the river and delta. Area (x; z): -200..220; 170..950. Plan: docs/REGIONS.md. This file belongs to the region's designer.
use super::{Bld, Roof, Use, AMBER};
use crate::out::Info;
use crate::plan::*;
use pal_core::math::{lerp, Rng};
use pal_core::*;

/// What is built, piece by piece; each switch stands alone. The Low Road itself is always there when `water` is on.
/// `BARGE_ON`: the High Barge across the gorge and the Gauge House above it. `MARKET_ON`: the Floating Market. `FERRY_ON`: rope, raft and shed. `YARD_ON`: Blue Yard. `HALL_ON`: the half-sunk pump hall.
/// `VILLAGE_ON`: Stiltmere rebuilt, with its reed beds (off: today's village stands). `DELTA_ON`: Waiting Room, Lost Property, Root Vault, Last Stake.
const BAGS_ON: bool = true; const BARGE_ON: bool = true; const MARKET_ON: bool = true; const FERRY_ON: bool = true; const YARD_ON: bool = true; const HALL_ON: bool = true; const VILLAGE_ON: bool = true; const DELTA_ON: bool = false;

/// The Low Road: a towpath a hand under the river, from the dam's foot down the west side of the gorge, over the Upper Weir to the east side.
/// Its stakes stand on the channel side: walk between the stakes and the bank and you never swim.
const WEST: &[(f32, f32)] = &[(-104.5, -278.), (-107.5, -264.), (-111.5, -248.), (-114., -238.), (-117., -224.), (-117.8, -208.), (-117.5, -192.), (-115.5, -176.), (-112., -160.), (-109.5, -144.), (-109., -139.)];
/// Upper Weir: a V of wattle that opens upstream, with the basket at its point. The one crossing in the gorge.
const WEIR: &[(f32, f32)] = &[(-109., -139.), (-98., -123.), (-88., -133.)];
const EAST: &[(f32, f32)] = &[(-88., -133.), (-87.6, -120.), (-88.5, -108.), (-88.5, -96.)];
/// Depth of the path and of the weirs' sills below the water, metres.
const PATH_D: f32 = 0.24; const SILL_D: f32 = 0.14;

/// Points every `step` metres along a polyline: position, direction, distance from its start.
fn walk(pts: &[(f32, f32)], step: f32) -> Vec<(Vec2, Vec2, f32)> {
    let v: Vec<Vec2> = pts.iter().map(|q| vec2(q.0, q.1)).collect(); let (mut o, mut s0, mut next) = (vec![], 0.0f32, 0.0f32);
    for w in v.windows(2) { let l = w[0].distance(w[1]); if l < 1e-3 { continue } let u = (w[1] - w[0]) / l; while next <= s0 + l { o.push((w[0] + u * (next - s0), u, next)); next += step } s0 += l } o
}
/// Lay a drowned way: a chain of small pads, so the bed is exact under the feet, falls off within a few metres, and shows neither on the chart nor as a road.
fn drown(p: &mut Plan, pts: &[(f32, f32)], half: f32, depth: f32) { for (c, _, _) in walk(pts, half * 0.5) { p.pads.push(Pad { c, half: Vec2::splat(half), y: -depth, blend: 2.6 }) } }

/// Yaw that lays a mesh's X axis along `u`.
fn along(u: Vec2) -> f32 { (-u.y).atan2(u.x) }
fn put(p: &mut Plan, m: &str, c: Vec2, y: Y, yaw: f32) { p.props.push(Prop { mesh: m.into(), p: c, y, yaw, scale: 1.0, tint: WHITE, r: 0.0 }) }

/// Stakes, coping and cover of one stretch. `ch`: +1 when the channel lies to the right of the walking direction (in x-z, `perp`), -1 to the left.
fn furnish(p: &mut Plan, r: &mut Rng, pts: &[(f32, f32)], ch: f32, first: f32) {
    let bed = Y::Abs(-PATH_D); let len = walk(pts, 0.5).last().map_or(0.0, |w| w.2);
    for (i, (c, u, _)) in walk(pts, 8.0).into_iter().enumerate() { put(p, if i % 3 == 0 { "water/withy_b" } else { "water/withy_a" }, c + u.perp() * ch * (2.0 + r.range(-0.12, 0.12)), bed, r.range(-0.3, 0.3)) }
    for (i, (c, u, s)) in walk(pts, 4.0).into_iter().enumerate() { if s + 4.0 > len || r.chance(0.30) { continue } put(p, "water/kerb_a", c + u * 2.0 + u.perp() * ch * 1.74, bed, along(u) + if i % 2 == 0 { S } else { 0.0 } + r.range(-0.03, 0.03)) }
    // something to get behind every sixteen metres, on the bank side; nothing under the High Barge: bots keep one waypoint per 8 m square, and a blocked bed there moves it up on to the deck
    for (i, (c, u, s)) in walk(pts, 16.0).into_iter().enumerate() { let c = c + u * first; if s + first + 3.0 > len || (c.y - BARGE.0.y).abs() < 9.0 { continue } let side = -u.perp() * ch; match i % 3 {
        0 => { put(p, "water/hurdle", c + side * 2.1, bed, along(u) + 0.95 * ch); }
        1 => { put(p, "nature/rock_m_a", c + side * 2.9, Y::Up(-0.15), r.range(0.0, 6.2)); put(p, "nature/rock_s_b", c + side * 2.3 + u * 1.5, Y::Up(-0.05), r.range(0.0, 6.2)) }
        2 if i % 2 == 0 => { put(p, "clutter/boat_small", c + side * 2.7, Y::Abs(-0.30), along(u) + 1.45); }
        _ => { put(p, "nature/log_a", c + side * 2.2, Y::Up(-0.08), along(u) + 0.7); } } }
}

/// Centre of the High Barge, height of its keel there, and its heading.
const BARGE: (Vec2, f32, f32) = (vec2(-106.5, -243.0), 5.55, 0.05);
/// The barge's own frame (x east along the hull, z south, y above the keel) to the world; the pitch is the one baked into the meshes.
fn aboard(x: f32, y: f32, z: f32) -> (Vec2, f32) { let (s, c) = BARGE.2.sin_cos(); (BARGE.0 + vec2(c * x + s * z, c * z - s * x), BARGE.1 + y + x * 0.012) }

/// Shelf between a drowned way and its bank, so that nobody swims on the bank side. `ch` as in `furnish`.
fn shelf(p: &mut Plan, pts: &[(f32, f32)], ch: f32) { for (c, u, _) in walk(pts, 1.0) { p.pads.push(Pad { c: c - u.perp() * ch * 3.8, half: Vec2::splat(1.6), y: -0.58, blend: 2.4 }) } }

fn gorge(p: &mut Plan) {
    let mut r = Rng::new(0x57A7E4);
    shelf(p, &WEST[..WEST.len() - 1], -1.0); shelf(p, EAST, 1.0);
    for c in [vec2(-122.2, -237.0), vec2(-125.0, -209.0)] { p.pads.push(Pad { c, half: Vec2::splat(1.2), y: -0.66, blend: 2.0 }) } // two dips beyond the shelf
    // the bed runs 0.7 m further towards the bank than the path does: the ground is a 1 m grid, and would dip under the path's edge
    for (l, ch) in [(&WEST[..WEST.len() - 1], -1.0f32), (EAST, 1.0)] { for (c, u, _) in walk(l, 0.75) { p.pads.push(Pad { c: c - u.perp() * ch * 0.7, half: Vec2::splat(1.5), y: -PATH_D, blend: 2.6 }) } }
    drown(p, WEST, 1.5, PATH_D); drown(p, EAST, 1.5, PATH_D); drown(p, WEIR, 1.3, SILL_D);
    for l in [WEST, WEIR, EAST] { for w in l.windows(2) { let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); p.claim("low road", a.min(b) - 2.3, a.max(b) + 2.3, false) } }
    if BARGE_ON { p.claim("high barge", vec2(-130.0, -284.0), vec2(-82.0, -230.0), false) } p.claim("gorge wall", vec2(-101.5, -230.0), vec2(-86.0, -192.0), false); // bare rock: no reeds growing sideways out of it
    furnish(p, &mut r, WEST, -1.0, 6.0); furnish(p, &mut r, EAST, 1.0, 11.0);
    // the Upper Weir: hurdles on the upstream edge of both arms, the basket at the point
    let sill = Y::Abs(-SILL_D); let v: Vec<Vec2> = WEIR.iter().map(|q| vec2(q.0, q.1)).collect();
    for w in v.windows(2) { let l = w[0].distance(w[1]); let u = (w[1] - w[0]) / l; let n = ((l - 3.6) / 2.5) as i32; for i in 0..n { put(p, "water/hurdle", w[0] + u * (1.8 + 2.5 * (i as f32 + 0.5) + (l - 3.6 - 2.5 * n as f32) * 0.5) - u.perp() * 1.25, sill, along(u) + r.range(-0.04, 0.04)) } posts(p, w[0], u, l, -u.perp(), sill) }
    put(p, "water/basket_hoist", v[1] + vec2(0.0, 1.5), sill, 0.06); for (c, m) in [(v[0] + vec2(-1.7, 0.8), "water/withy_b"), (v[2] + vec2(1.2, -1.9), "water/withy_b")] { put(p, m, c, sill, 0.0) }
    bank(p, v[1] + vec2(0.2, -0.4)); p.loot.push(LootAt { p: v[1] + vec2(0.2, -0.4), kind: LootKind::Floor, yaw: 0.4, y: None });
    if !BARGE_ON { return }
    // the High Barge
    for (m, x) in [("water/barge_stern", -13.0), ("water/barge_hold", 0.0), ("water/barge_bow", 13.0)] { let (c, y) = aboard(x, 0.0, 0.0); put(p, m, c, Y::Abs(y), BARGE.2) }
    for (m, x, z, yaw) in [("clutter/crate_stack", -4.6, -1.45, 0.1), ("clutter/crate_wood", -2.2, 1.55, 0.5), ("clutter/barrel", 4.3, 1.7, 0.0), ("clutter/barrel", 5.0, 1.45, 1.0), ("clutter/crate_wood", 7.4, -1.6, -0.2)] { let (c, y) = aboard(x, 0.95, z); put(p, m, c, Y::Abs(y), BARGE.2 + yaw) }
    for (kind, x, z, yaw) in [(LootKind::Chest, 11.6, -1.15, W), (LootKind::Floor, -12.0, 0.9, 0.7), (LootKind::Floor, -1.0, -0.6, 2.0)] { let (c, y) = aboard(x, 0.95, z); p.loot.push(LootAt { p: c, kind, yaw: yaw + BARGE.2, y: Some(y) }) }
    for (m, x, z, yaw) in [("nature/rock_l_a", -127.0, -239.4, 0.4), ("nature/rock_m_b", -125.6, -246.6, 2.0), ("nature/rock_l_b", -87.4, -239.9, 1.2), ("nature/rock_m_a", -88.8, -248.4, 3.0)] { put(p, m, vec2(x, z), Y::Up(-0.3), yaw) }
}

// ---------------------------------------------------------------- the Low Road, from the gorge to the sea
/// Lower gorge, along the east bank.
const LOWER: &[(f32, f32)] = &[(-88.5, -96.), (-87.5, -80.), (-87.5, -68.), (-90., -56.), (-94., -44.), (-98.5, -32.), (-102.5, -20.), (-98.5, -10.), (-92.5, 0.), (-89., 10.), (-85.5, 20.), (-83., 30.), (-78.5, 40.), (-73.5, 50.), (-71., 60.), (-65.5, 70.), (-58.5, 80.), (-51., 90.), (-44., 98.)];
/// Bell Weir: from the east bank over to the marsh.
const BELL: &[(f32, f32)] = &[(-44., 98.), (-36., 118.), (-50., 130.)];
const MARSH: &[(f32, f32)] = &[(-50., 130.), (-38., 141.), (-25., 150.5), (-15., 160.), (-6., 170.), (4., 180.), (14., 190.), (20., 203.), (25., 215.), (38., 240.), (42., 262.), (45., 279.)];
const HALL: &[(f32, f32)] = &[(45., 279.), (45., 342.)];
/// Down the west edge of the wide river, under the span bridge.
const REACH: &[(f32, f32)] = &[(45., 342.), (47., 352.), (56., 356.), (67., 356.), (78., 361.), (84., 371.), (87.5, 385.), (91.5, 400.), (102.5, 420.), (114.5, 440.), (124.5, 460.), (135.5, 480.), (144.5, 500.), (147., 511.), (147., 522.)];
/// Long Weir, to the south shore.
const LONG: &[(f32, f32)] = &[(147., 522.), (186., 540.), (219., 503.)];
const DELTA: &[(f32, f32)] = &[(147., 522.), (151., 541.), (158., 560.), (164., 585.), (170., 610.), (168., 640.), (165., 665.), (170., 695.), (176., 725.), (180., 755.), (184., 785.), (186., 803.)];
/// One chain of pads per way: 4 m of bed, 0.4 m of it more on the bank side.
fn way(p: &mut Plan, pts: &[(f32, f32)], ch: f32) { for (c, u, _) in walk(pts, 1.5) { p.pads.push(Pad { c: c - u.perp() * ch * 0.4, half: Vec2::splat(1.9), y: -PATH_D, blend: 2.4 }) } for w in pts.windows(2) { let (a, b) = (vec2(w[0].0, w[0].1), vec2(w[1].0, w[1].1)); p.claim("low road", a.min(b) - 2.3, a.max(b) + 2.3, false) } }
/// A cut through the bank, from the path up to dry land: four steps of ground. `d` points away from the water.
fn slip(p: &mut Plan, c: Vec2, d: Vec2, top: f32) { for i in 0..5 { let f = i as f32 / 4.0; p.pads.push(Pad { c: c + d * (3.0 + 1.9 * i as f32), half: Vec2::splat(1.5), y: lerp(0.15, top, f), blend: 1.8 }) } }
/// The gravel a weir has caught at its point: dry by a hand, so that what lies on it is seen from the bank.
fn bank(p: &mut Plan, c: Vec2) { p.pads.push(Pad { c, half: Vec2::splat(1.0), y: 0.12, blend: 1.4 }) }
/// Both ends of a run of wattle from `a` along `u`, `l` metres between its posts, the struts on the side `e`.
fn posts(p: &mut Plan, a: Vec2, u: Vec2, l: f32, e: Vec2, sill: Y) { let yaw = along(u) + if u.perp().dot(e) > 0.0 { 0.0 } else { S }; let n = ((l - 3.6) / 2.5) as i32; let g = (l - 2.5 * n as f32) * 0.5 - 0.10; for d in [g, l - g] { put(p, "water/weir_post", a + u * d + e * 1.25, sill, yaw) } }
/// V of hurdles with a basket at its point; opens upstream.
fn weir(p: &mut Plan, r: &mut Rng, pts: &[(f32, f32)], up: Vec2) {
    let sill = Y::Abs(-SILL_D); drown(p, pts, 1.3, SILL_D); let v: Vec<Vec2> = pts.iter().map(|q| vec2(q.0, q.1)).collect(); for w in v.windows(2) { p.claim("weir", w[0].min(w[1]) - 2.3, w[0].max(w[1]) + 2.3, false); let l = w[0].distance(w[1]); let u = (w[1] - w[0]) / l; let n = ((l - 3.6) / 2.5) as i32; let e = if u.perp().dot(up) > 0.0 { u.perp() } else { -u.perp() };
        for i in 0..n { put(p, "water/hurdle", w[0] + u * (1.8 + 2.5 * (i as f32 + 0.5) + (l - 3.6 - 2.5 * n as f32) * 0.5) + e * 1.25, sill, along(u) + r.range(-0.04, 0.04)) } posts(p, w[0], u, l, e, sill) }
    put(p, "water/basket_hoist", v[1] - up * 1.5, sill, 0.06); bank(p, v[1] + up * 0.4); p.loot.push(LootAt { p: v[1] + up * 0.4, kind: LootKind::Floor, yaw: 0.4, y: None });
}
/// Reeds stand in clumps of five to nine, on the bank side, twice as many where the way bends.
fn reeds(p: &mut Plan, r: &mut Rng, pts: &[(f32, f32)], ch: f32, step: f32, off: f32) {
    let w = walk(pts, step); for (i, (c, u, _)) in w.iter().enumerate() { if (c.y - BARGE.0.y).abs() < 11.0 && c.x < -90.0 { continue } let bend = i > 0 && w[i - 1].1.dot(*u) < 0.985; if !bend && r.chance(0.45) { continue } let q = *c - u.perp() * ch * (off + r.range(0.0, 0.9)) + *u * r.range(-2.0, 2.0);
        for k in 0..if bend { 7 + r.below(3) } else { 5 + r.below(3) } { let a = k as f32 * 2.399; let d = 0.56 * (k as f32).sqrt(); let o = *u * a.cos() * d * 1.9 + u.perp() * a.sin() * d; p.props.push(Prop { mesh: "nature/crop_reed_s".into(), p: q + o, y: Y::Up(-0.15), yaw: r.range(0.0, 6.2), scale: r.range(0.70, 0.90) * (1.18 - 0.085 * k as f32), tint: [255, 252, 236], r: 0.0 }) } }
}
/// Boats lie among the reeds, on the same side of the way: what would grow up through a hull goes.
fn clear_hulls(p: &mut Plan) {
    // centre, long axis, half length and half width with a hand's breadth to spare; the rowing boat lies along Z, the punts along X
    let hulls: Vec<(Vec2, Vec2, Vec2)> = p.props.iter().filter_map(|b| { let (z, x) = (vec2(b.yaw.sin(), b.yaw.cos()), vec2(b.yaw.cos(), -b.yaw.sin()));
        match b.mesh.as_str() { "clutter/boat_small" => Some((b.p, z, vec2(2.6, 1.2))), "water/punt_a" | "water/punt_b" => Some((b.p, x, vec2(3.4, 1.0))), _ => None } }).collect();
    p.props.retain(|q| q.mesh != "nature/crop_reed_s" || !hulls.iter().any(|(c, u, half)| { let d = q.p - *c; d.dot(*u).abs() < half.x && d.perp_dot(*u).abs() < half.y }));
}
/// Rock between the two courses at the west wall, (place, height, yaw): see `ledges`.
const GORGE_FILL: [((f32, f32), f32, f32); 1] = [((-122.9, -152.2), -1.6, -1.37)];
/// Two courses of layered rock grown into a gorge wall: the lower one wet and dark to a hand above the river, the upper one set back (`off.1` = 0: none; its top is 10 m up, so only where the land behind is as high).
fn ledges(p: &mut Plan, r: &mut Rng, pts: &[(f32, f32)], side: f32, off: (f32, f32), skip: &dyn Fn(Vec2) -> bool) {
    for (i, (c, u, _)) in walk(pts, 6.4).into_iter().enumerate() { let n = u.perp() * side; let q = c + n * (off.0 + r.range(-0.3, 0.5)); if skip(q) { continue } let yaw = (n.x).atan2(n.y); // the mesh's back (+Z) goes into the wall
        p.props.push(Prop { mesh: if i % 3 == 1 { "nature/cliff_end_a".into() } else { "nature/cliff_low_a".into() }, p: q, y: Y::Abs(-1.9 + if i % 3 == 1 { -4.6 } else { r.range(-0.5, 0.1) }), yaw: yaw + r.range(-0.12, 0.12), scale: r.range(0.98, 1.12), tint: [126, 122, 128], r: 0.0 });
        if i % 2 == 0 && off.1 > 0.0 { p.props.push(Prop { mesh: ["nature/cliff_wall_a", "nature/cliff_b", "nature/cliff_wall_b"][(i / 2) % 3].into(), p: c + n * (off.1 + r.range(-0.4, 0.6)) + u * 2.0, y: Y::Abs(1.6 + r.range(-0.5, 0.7)), yaw: yaw + r.range(-0.10, 0.10), scale: r.range(0.92, 1.05), tint: [238, 226, 214], r: 0.0 }) } }
}

// ---------------------------------------------------------------- rooms
/// Furnish one storey by hand. x along the front, z from the front to the back, metres from the building's front corner.
fn room(p: &mut Plan, i: usize, floor: i32, v: &[(&str, f32, f32, f32)]) { let b = p.blds[i].clone(); for (m, x, z, yaw) in v { let q = b.to_world(*x, 0.0, *z); put(p, &if m.contains('/') { m.to_string() } else { format!("clutter/{m}") }, vec2(q.x, q.z), Y::Floor(floor), b.yaw() + yaw) } }
fn find(p: &mut Plan, i: usize, floor: i32, kind: LootKind, x: f32, z: f32, yaw: f32) { let b = p.blds[i].clone(); let q = b.to_world(x, 0.0, z); p.loot.push(LootAt { p: vec2(q.x, q.z), kind, yaw: yaw + b.yaw(), y: Some(b.y + 4.0 * floor as f32) }) }
fn cabin(w: i32, d: i32, h: i32, straw: u32) -> Bld { Bld::new("cabin", Use::Cabin, w, d, h, Roof::Gable).bare().tint(0xB9B4A4).accent(0x5B7399).roof_tint(straw) }
/// House of the stilt village: silver logs, dusk-blue woodwork, a deep hat of reed.
fn stilt(w: i32, d: i32, h: i32) -> Bld { Bld::new("cabin", Use::Cabin, w, d, h, Roof::Gable).tint(0xC9C4B4).accent(0x5B7399).roof_tint(0xA8955E).finish(4).roof_style("thatch") }
/// What the logs of the ten houses have been given over the years, as (finish of the kit, tint): silver, honey oil, blue lime, brown tar, moss lime.
/// Two neighbours never wear the same.
const COATS: [(u8, u32); 5] = [(4, 0xC9C4B4), (0, 0xFFFFFF), (4, 0xA7B7BC), (1, 0xFFFFFF), (4, 0xA9B79C)];
const OLD: u32 = 0xA89A6C; const FRESH: u32 = 0xD0BE7C;
fn coat(b: &mut Bld, i: usize) { let (finish, tint) = COATS[i]; b.finish = finish; b.tint = mesh::rgb(tint) }

// ---------------------------------------------------------------- Stiltmere and the Pump Hall
fn village(p: &mut Plan, seed: u64) {
    let mut s = Site::new(p, "Stiltmere", -30., 270., 4., 90., true, seed);
    for (x0, z0, x1, z1) in [(-1, -9, 1, 10), (-11, -1, 9, 1), (-4, -4, 4, 3), (-12, -8, -7, -3), (-11, -4, -9, 0), (4, -9, 10, -3), (7, -4, 9, 0), (-10, 3, -4, 9), (-5, 5, 0, 7), (3, 4, 9, 9), (0, 6, 4, 8), (9, 6, 12, 7), /* the lanes */ (-5, 4, 0, 8), (1, 3, 4, 6), (-4, -9, -1, -4), (1, -9, 4, -4), (-7, -7, -4, -6), (-4, 3, 0, 4) /* planks in front of every door, back doors too */] { let (a, b) = (s.w(x0 as f32 * 5., z0 as f32 * 5.), s.w(x1 as f32 * 5., z1 as f32 * 5.)); s.p.decks.push((a, b)) }
    // five households: the Thatcher, the Count Room, the Net Loft, the Oar Maker and the Sounding Room
    let nest = s.bld(-47.5, -30., 3, stilt(3, 2, 1).bare()); let count = s.bld(37.5, -32.5, 2, stilt(4, 2, 2).bare()); let nets = s.bld(-37.5, 30., 3, stilt(3, 2, 2).bare()); let oars = s.bld(32.5, 32.5, 1, stilt(3, 2, 1).bare()); let sound = s.bld(-7.5, -12.5, 2, stilt(3, 2, 2).bare());
    // four along the north-south walk, so that it is a lane and not a pier, and the Smoke House on the square; these furnish themselves
    let more = [s.bld(-10., 30., 3, stilt(2, 2, 1)), s.bld(10., 22.5, 1, stilt(3, 2, 2)), s.bld(-10., -30., 3, stilt(2, 2, 1)), s.bld(10., -32.5, 1, stilt(3, 2, 2)), s.bld(-15., 10., 0, stilt(2, 2, 1))]; for (i, k) in more.into_iter().enumerate() { s.p.blds[k].seed = 0x5721 + i as u64; s.p.blds[k].loot = 0.6; coat(&mut s.p.blds[k], [3, 2, 0, 4, 1][i]) }
    for (i, k) in [nest, count, nets, oars, sound].into_iter().enumerate() { s.p.blds[k].seed = 0x5711 + i as u64; coat(&mut s.p.blds[k], [2, 1, 4, 3, 0][i]) }
    s.put("windpump", 15., -15., 0.4, Y::Abs(4.0), 1.25, mesh::rgb(AMBER));
    for (x, z, y) in [(2.5, 52.5, N), (-57.5, 2.5, E), (47.5, 2.5, W), (-2.5, -47.5, S), (-62.5, -22.5, E) /* where the track from the north-west arrives (BASICS 137) */] { s.put("kit/cabin/stairs", x, z, y, Y::Abs(0.0), 1.0, WHITE); s.pad_y(x, z, 3.0, 3.0, 5., 0.55) }
    // the open well east of the wind pump: from the rail one looks down on the water, and whoever falls in walks up the flight on its east side
    for x in [22.5f32, 27.5, 32.5] { for z in [-15.2f32, -4.8] { s.put("water/deck_rail", x, z, 0.0, Y::Abs(4.0), 1.0, WHITE) } } for (x, z) in [(19.8f32, -12.5f32), (19.8, -7.5), (35.2, -12.5)] { s.put("water/deck_rail", x, z, E, Y::Abs(4.0), 1.0, WHITE) }
    s.put("kit/cabin/stairs", 32.5, -7.5, E, Y::Abs(0.0), 1.0, WHITE); s.put("water/stair_foot", 30.1, -7.5, 0.0, Y::Abs(0.0), 1.0, WHITE);
    // what the square gathers round: a punt being caulked, across the way from the walk to the tables
    s.put("water/punt_caulked", -1.5, 5.5, 0.35, Y::Abs(4.0), 1.0, WHITE);
    // life on the decks
    for (m, x, z, y) in [("picnic_table", 8., 8., 0.3f32), ("barrel", 17., 6.4, 0.), ("barrel", 17.8, 5.8, 0.4), ("crate_wood", -17.5, -8., 0.2), ("crate_wood", 46., -18., 0.1), ("barrel", -37., -20., 0.), ("bench", 41., 41., S), ("crate_stack", -23., 41., 0.), ("floor_lamp", -8., 11., 0.), ("floor_lamp", 12., -3., 0.), ("crate_stack", 22., -42., 0.), ("bench", -44., -17.5, 0.0), ("crate_wood", -21., 23.4, 0.4), ("barrel", -20.2, 22.4, 0.0), ("crate_stack", 18.8, 27.6, 1.57), ("chair", 3.4, -38., 0.4)] { s.put(m, x, z, y, Y::Abs(4.0), 1.0, WHITE) } s.put("water/punt_a", 21.4, 42.8, 0.05, Y::Abs(4.18), 1.0, WHITE);
    for (x, z) in [(13., 8.), (-52., -17.), (44., -20.), (-45., 40.4), (22., 38.2)] { let q = s.w(x, z); s.p.loot.push(LootAt { p: q, kind: LootKind::Floor, yaw: 0., y: Some(4.0) }) }
    // nets to dry, sheaves for the Thatcher, washing, and stalls on the square: something at eye height wherever one looks along a lane
    for (m, x, z, y) in [("water/net_frame", -26., 30., E), ("water/net_frame", -31., 19., 0.1), ("water/net_frame", -40., 42.8, 0.0), ("water/net_frame", 40.6, 28., E), ("water/net_frame", 40.6, 35., E), ("water/net_frame", 29., -41.2, 0.0), ("water/net_frame", 39., -41.2, 0.0), ("water/dye_frame", 31., 42.8, 0.0), ("water/dye_frame", 34., -19., 0.0), ("water/dye_frame", -40.4, -24., E), ("water/dye_frame", -18., 37.8, 0.0), ("water/dye_frame", 10., -22., 0.05), ("water/dye_frame", -49.6, -17.2, 0.0),
        ("water/stook", -39.4, -32., 0.0), ("water/stook", -40.6, -34.2, 0.7), ("water/stook", -57.6, -30., 1.6), ("water/stook", -57.4, -33., 1.4), ("water/stook", -17.8, -36., 0.3), ("water/stook", -3.8, 41.6, 1.2), ("water/stook", 18.4, 36.8, 0.5), ("water/stook", -17.6, -22., 1.0),
        ("market_stall", 10.6, 12.9, 0.0), ("market_stall", 17.6, 11.2, W), ("market_stall", -17.4, -17.6, 0.0), ("market_stall", 23.8, -17.4, 0.0), ("bench", 3.8, 10.4, W), ("bench", -3.9, -22.6, E), ("floor_lamp", 4.2, -24., 0.0), ("floor_lamp", -4.2, 24., 0.0), ("floor_lamp", 4.2, 44., 0.0)] { s.put(m, x, z, y, Y::Abs(4.0), 1.0, WHITE) }
    // the edge one sees from the river: awnings of old sail over the morning's catch, cloth and nets at the rail, and boats below that dry their sails above it
    const SAIL: [u32; 4] = [0xEE6345, 0xF2C45A, 0x5F83B4, 0xF4EFE4];
    for (i, (x, z, y)) in [(52.4f32, 32.5f32, 0.0f32), (46.6, -40.6, 0.0), (-46.0, 17.6, 0.0), (6.4, -8.2, W), (-15.0, 0.2, 0.0)].into_iter().enumerate() { s.put("lantern/sail_awning", x, z, y, Y::Abs(4.0), 1.0, mesh::rgb(SAIL[i % 4])); s.put("lantern/fish_boxes", x - 0.7, z + 0.2, y + 0.2, Y::Abs(4.0), 1.0, WHITE); s.put("barrel", x + 1.2, z + 0.5, 0.4, Y::Abs(4.0), 1.0, WHITE) }
    for (m, x, z, y) in [("water/dye_frame", 48.8, -21., E), ("water/net_frame", 23.2, -31., E), ("washing_line", 42.6, 22.4, 0.0), ("washing_line", 22.4, -21., E), ("washing_line", 4.0, -31., E), ("washing_line", -4.0, 27.4, E), ("farm/bunting", -3., 4.6, 0.3), ("farm/bunting", 28.6, -17.2, 0.0)] { s.put(m, x, z, y, Y::Abs(4.0), 1.0, WHITE) }
    for (i, (x, z, y, h)) in [(55.0f32, 25.0f32, 0.3f32, 0.0f32), (66.0, -32.0, 1.4, -0.06), (64.0, 33.0, 1.2, -0.06), (58.0, -41.0, 0.2, -0.06), (50.6, 8.0, 0.5, 0.0)].into_iter().enumerate() { if i == 2 { s.put("water/punt_a", x, z, y, Y::Abs(h), 1.0, WHITE); continue } // an awning and a sail do not go into one boat
        s.put("water/punt_b", x, z, y, Y::Abs(h), 1.0, WHITE); s.put("lantern/drying_sail", x, z, y + E, Y::Abs(h + 0.12), 0.85, mesh::rgb(SAIL[i % 4])) } // the sail stands along the hull, its ropes end in the boat
    // sheaves stacked for the Thatcher, dyed cloth over the walk, boats below
    for (m, x, z, y) in [("water/punt_b", 22., 47., 0.8f32), ("water/punt_a", 26.5, 8.6, 0.2), ("water/punt_b", -66., 12., 1.2), ("boat_small", -22., 22., 0.4)] { s.put(m, x, z, y, Y::Abs(0.02), 1.0, WHITE) }
    let p = &mut *s.p;
    room(p, nest, 0, &[("bed", 1.4, 8.4, 0.0), ("rug", 3.6, 6.2, 0.2), ("stove", 0.8, 5.4, -1.57), ("table", 7.4, 8.6, 0.0), ("chair", 6.6, 7.6, 3.3), ("chair", 8.4, 7.7, 2.9), ("crate_stack", 13.6, 8.9, 0.0), ("bookshelf", 14.6, 5.6, 1.57), ("bench", 12.6, 1.0, 3.14), ("floor_lamp", 3.0, 9.2, 0.0), ("barrel", 11.6, 9.2, 0.0)]); find(p, nest, 0, LootKind::Chest, 4.6, 9.0, 0.0); find(p, nest, 0, LootKind::Floor, 9.6, 5.0, 0.4);
    room(p, count, 0, &[("table", 4.2, 6.4, 0.0), ("chair", 3.4, 5.4, 3.2), ("chair", 5.0, 5.4, 3.0), ("chair", 4.2, 7.4, 0.1), ("stove", 0.8, 8.6, -1.57), ("cabinet", 2.6, 9.5, 0.0), ("cabinet", 4.0, 9.5, 0.0), ("armchair", 1.2, 1.4, 3.6), ("crate_wood", 18.9, 8.9, 0.1), ("barrel", 17.8, 9.2, 0.0), ("bench", 18.9, 3.4, 1.57)]); find(p, count, 0, LootKind::Floor, 6.6, 6.6, 1.0);
    room(p, count, 1, &[("desk", 1.0, 3.0, -1.57), ("chair", 2.0, 3.0, 1.57), ("desk", 1.0, 6.8, -1.57), ("chair", 2.0, 6.8, 1.4), ("bookshelf", 3.4, 9.6, 0.0), ("bookshelf", 4.7, 9.6, 0.0), ("bookshelf", 6.0, 9.6, 0.0), ("floor_lamp", 0.7, 5.0, 0.0), ("rug", 4.6, 5.0, 0.1), ("armchair", 5.4, 3.0, 2.2), ("cabinet", 19.4, 6.6, 1.57)]); find(p, count, 1, LootKind::Chest, 7.6, 9.2, 0.0);
    room(p, nets, 0, &[("shelf_store", 2.0, 9.3, 0.0), ("shelf_store", 4.8, 9.3, 0.0), ("barrel", 0.8, 6.6, 0.0), ("barrel", 0.8, 5.9, 0.6), ("table", 3.4, 5.0, 0.4), ("bench", 3.4, 3.8, 3.5), ("crate_stack", 13.6, 9.0, 0.0), ("crate_wood", 14.2, 6.8, 0.3), ("stove", 14.4, 4.6, 1.57)]); find(p, nets, 0, LootKind::Floor, 6.4, 6.4, 0.8);
    room(p, nets, 1, &[("bed", 1.4, 8.4, 0.0), ("bed", 3.8, 8.4, 0.0), ("rug", 2.6, 6.2, 0.0), ("cabinet", 5.4, 9.5, 0.0), ("chair", 0.8, 5.4, -1.2), ("floor_lamp", 2.6, 9.3, 0.0), ("desk", 14.1, 7.4, 1.57), ("chair", 13.1, 7.4, -1.4)]); find(p, nets, 1, LootKind::Floor, 5.6, 5.4, 0.2);
    room(p, oars, 0, &[("table", 3.4, 7.8, 0.0), ("bench", 3.4, 9.2, 0.0), ("shelf_store", 0.8, 5.2, -1.57), ("crate_stack", 7.6, 9.0, 0.0), ("stove", 14.4, 8.8, 1.57), ("armchair", 13.2, 6.6, 1.9), ("rug", 12.4, 7.8, 0.3), ("bed", 11.2, 8.4, 0.0), ("barrel", 0.8, 9.2, 0.0), ("nature/log_a", 6.0, 5.6, 0.2)]); find(p, oars, 0, LootKind::Floor, 5.4, 7.0, 0.3);
    room(p, sound, 0, &[("table", 3.2, 6.6, 0.0), ("chair", 2.2, 6.6, -1.5), ("chair", 4.4, 6.5, 1.6), ("cabinet", 1.6, 9.5, 0.0), ("bookshelf", 3.2, 9.6, 0.0), ("barrel", 0.8, 4.4, 0.0), ("armchair", 13.6, 8.6, 0.8), ("rug", 12.6, 7.4, 0.1), ("floor_lamp", 14.4, 9.3, 0.0)]); find(p, sound, 0, LootKind::Floor, 5.8, 8.2, 0.3);
    room(p, sound, 1, &[("bed", 1.4, 8.4, 0.0), ("desk", 4.4, 9.3, 0.0), ("chair", 4.4, 8.3, 3.1), ("rug", 3.4, 6.2, 0.0), ("bookshelf", 0.5, 5.0, -1.57), ("armchair", 13.6, 8.6, 0.7)]); find(p, sound, 1, LootKind::Floor, 5.4, 7.6, 0.9);
}
/// Five pumps, five wheels, five cowls; a sixth cowl on the same roof line, and no sixth pump to be found inside.
const HX: f32 = 45.0;
fn pump_hall(p: &mut Plan) {
    for d in [-8.25f32, 8.25] { p.pads.push(Pad { c: vec2(HX + d, 310.), half: vec2(8.3, 32.0), y: -PATH_D, blend: 3.0 }) } /* two halves: a pad more than 24 m wide pulls the land around it for hundreds of metres */ for z in [288.0f32, 299., 310., 321., 332.] { p.pads.push(Pad { c: vec2(53.0, z), half: vec2(1.6, 4.4), y: -4.6, blend: 0.8 }); put(p, "water/wheel", vec2(53.0, z), Y::Abs(0.0), 0.0) }
    p.claim("pump hall", vec2(20.0, 270.0), vec2(66.0, 354.0), false);
    for i in 0..6 { put(p, "water/hall_bay", vec2(HX, 285.0 + 10.0 * i as f32), Y::Abs(0.0), 0.0) } put(p, "water/hall_end", vec2(HX, 280.0), Y::Abs(0.0), N); put(p, "water/hall_end", vec2(HX, 340.0), Y::Abs(0.0), S);
    for i in 0..6 { put(p, "water/cowl", vec2(HX + 6.6, 288.0 + 11.0 * i as f32), Y::Abs(if i == 5 { 5.24 } else { 15.9 }), W) }
    put(p, "water/hall_room", vec2(HX + 8.0, 344.5), Y::Abs(0.0), 0.0); p.loot.push(LootAt { p: vec2(HX + 9.2, 342.4), kind: LootKind::Chest, yaw: 0.0, y: Some(0.12) }); p.loot.push(LootAt { p: vec2(HX + 10.4, 345.6), kind: LootKind::Floor, yaw: 0.6, y: Some(0.12) });
    // the gantry at deck height, and what the pump men left on it
    p.decks.push((vec2(30.0, 280.0), vec2(35.0, 340.0))); for z in [287.5f32, 332.5] { put(p, "kit/cabin/stairs", vec2(37.5, z), Y::Abs(0.0), W); put(p, "water/stair_foot", vec2(39.9, z), Y::Abs(0.0), 0.0) }
    for (m, x, z, y, yaw) in [("clutter/desk", 31.7, 293.0, 4.0, 1.57f32), ("clutter/chair", 32.8, 293.2, 4.0, -1.4), ("clutter/cabinet", 31.4, 296.4, 4.0, 1.57), ("clutter/crate_stack", 32.0, 312.6, 4.0, 1.5), ("clutter/barrel", 33.9, 318.4, 4.0, 0.0), ("clutter/shelf_store", 31.8, 324.0, 4.0, 1.57), ("clutter/bench", 31.6, 337.6, 4.0, 1.57), ("clutter/floor_lamp", 31.3, 291.2, 4.0, 0.0),
        ("clutter/crate_wood", 48.6, 293.6, -PATH_D, 0.3), ("clutter/crate_stack", 41.0, 304.6, -PATH_D, 1.4), ("clutter/barrel", 49.0, 304.8, -PATH_D, 0.0), ("clutter/crate_stack", 48.8, 315.6, -PATH_D, 0.2), ("water/hurdle", 41.2, 320.4, -PATH_D, 1.3), ("clutter/barrel", 40.6, 296.0, -PATH_D, 0.1), ("clutter/barrel", 48.6, 326.6, -PATH_D, 0.4), ("water/punt_b", 39.4, 312.0, -0.08, 1.5)] { put(p, m, vec2(x, z), Y::Abs(y), yaw) }
    p.loot.push(LootAt { p: vec2(32.4, 334.4), kind: LootKind::Chest, yaw: E, y: Some(4.0) }); p.loot.push(LootAt { p: vec2(32.6, 299.0), kind: LootKind::Floor, yaw: 0.3, y: Some(4.0) }); p.loot.push(LootAt { p: vec2(33.4, 308.0), kind: LootKind::Floor, yaw: 0.0, y: Some(4.0) });
}

/// Reed beds round Stiltmere. Lanes a cart wide run from the stairs to the pools; the bed west of the houses hides the Stook Clock.
fn beds(p: &mut Plan, r: &mut Rng) {
    let q = |x: f32, z: f32| vec2(x, z); let mut bed = |v: Vec<Vec2>, h: f32, gaps: Vec<(Vec2, Vec2, f32)>| p.crops.push(CropField { poly: v, kind: Crop::Reed, height: h, rows: 0.3, gaps });
    bed(vec![q(-135., 205.), q(-90., 200.), q(-86., 300.), q(-130., 305.)], 2.5, vec![(q(-88., 272.5), q(-105., 255.), 1.7), (q(-105., 255.), q(-134., 240.), 1.7), (q(-105., 255.), q(-104., 206.), 1.7), (q(-99., 228.), q(-96., 248.), 2.6), (q(-105., 255.), q(-112., 303.), 1.7), (q(-105.1, 255.), q(-104.9, 255.), 6.5)]);
    bed(vec![q(-28., 170.), q(-8., 184.), q(8., 214.), q(-40., 218.)], 2.3, vec![(q(-32.5, 219.), q(-14., 176.), 1.7), (q(7., 205.), q(-36., 200.), 1.6)]);
    bed(vec![q(-24., 328.), q(18., 322.), q(26., 352.), q(-10., 366.), q(-34., 350.)], 2.4, vec![(q(-27.5, 325.), q(6., 362.), 1.7), (q(24., 338.), q(-30., 344.), 1.7)]);
    bed(vec![q(-72., 316.), q(-44., 320.), q(-46., 352.), q(-78., 346.)], 2.4, vec![(q(-60., 317.), q(-58., 351.), 1.7)]);
    // the Stook Clock: twelve sheaves in a ring, a pole for a hand; the shadow falls on the stook where the locker is buried behind
    let c = q(-105., 255.); for i in 0..12 { let a = i as f32 / 12.0 * std::f32::consts::TAU; let d = q(a.sin(), -a.cos()); for k in 0..3 { let b = k as f32 * 2.1 + a; p.props.push(Prop { mesh: "nature/crop_reed_s".into(), p: c + d * 5.0 + q(b.cos(), b.sin()) * 0.28, y: Y::Up(-0.05), yaw: b, scale: 1.0, tint: [255, 236, 190], r: 0.0 }) } } put(p, "water/withy_b", c, Y::Up(0.4), 0.0); p.loot.push(LootAt { p: q(-76.0, 303.0), kind: LootKind::Floor, yaw: 0.8, y: Some(4.0) }); let _ = r.f();
}

// ---------------------------------------------------------------- along the way
/// What belongs to the road itself: the lure, the toll keeper's shelf, the ringer's benches and the cuts up to dry land.
fn roadside(p: &mut Plan) {
    let q = |x: f32, z: f32| vec2(x, z);
    // the lure in the gorge: a punt drawn across the edge of the path, its lamp still burning
    put(p, "water/punt_b", q(-114.6, -186.0), Y::Abs(-0.12), 1.95);
    // Toll Shelf, under the Kerf's bridge: a ledge cut for the toll keeper
    for (x, z, y) in [(-97.8, -20.0, 0.15f32), (-96.2, -20.0, 0.75), (-94.4, -19.0, 1.4), (-92.8, -17.0, 2.0)] { p.pads.push(Pad { c: q(x, z), half: q(1.5, 2.0), y, blend: 1.4 }) } p.pads.push(Pad { c: q(-90.0, -13.0), half: q(3.4, 4.6), y: 2.4, blend: 1.4 }); p.claim("toll shelf", q(-100., -26.), q(-84., -6.), false);
    for (m, x, z, yaw) in [("clutter/market_stall", -88.8, -13.6, 1.57f32), ("clutter/bench", -89.4, -9.6, 0.2), ("clutter/crate_stack", -88.2, -17.0, 1.5), ("water/withy_b", -93.2, -10.6, 0.0)] { put(p, m, q(x, z), Y::Ground, yaw) } p.loot.push(LootAt { p: q(-89.6, -11.2), kind: LootKind::Floor, yaw: 0.4, y: None });
    // Bell Weir's ringer keeps a bench on each bank
    for (m, x, z, yaw) in [("clutter/bench", -40.6, 93.4, 0.9f32), ("clutter/crate_wood", -53.6, 134.6, 0.3), ("nature/log_a", -55.4, 131.0, 1.0)] { put(p, m, q(x, z), Y::Ground, yaw) } slip(p, q(-45.5, 97.0), q(0.74, -0.67), 2.6); slip(p, q(-50.5, 131.0), q(-0.62, 0.78), 1.6);
    slip(p, q(88.0, 387.0), q(-0.97, 0.24), 3.0); slip(p, q(145.0, 501.0), q(-0.91, 0.41), 3.2);
}
/// Where somebody once kept the river out: one short wall of sandbags each, with what was left lying beside it. Cover on open banks, never two within sight of each other.
fn flood_line(p: &mut Plan) {
    let q = |x: f32, z: f32| vec2(x, z);
    for (m, x, z, yaw) in [("sandbags", 99.4, 258.6, W - 0.1), // the lone house on the east bank, opposite Stiltmere
        ("sandbags", -36.4, 84.6, W + 0.2), ("crate_wood", -34.4, 86.2, 0.5), // the ringer of Bell Weir, against the pond he rings for
        ("sandbags", 102.4, 453.4, E - 0.15), ("barrel", 100.8, 455.2, 0.0f32)] /* the ferryman, west bank */ { put(p, &format!("clutter/{m}"), q(x, z), Y::Ground, yaw) }
    for (x, z) in [(101.2, 258.4), (-34.2, 84.2)] { p.loot.push(LootAt { p: q(x, z), kind: LootKind::Floor, yaw: 0.4, y: None }) }
}
/// Gauge House, on the gorge rim above the barge.
fn gauge(p: &mut Plan, seed: u64) {
    let q = |x: f32, z: f32| vec2(x, z);
    { let mut s = Site::new(p, "Gauge House", -70., -262., 22., 14., false, seed); s.pad(2.5, -0.5, 7., 9.5, 5.); let b = s.bld(2.5, -0.5, 1, cabin(3, 2, 2, OLD)); /* three bays: a staircase needs foot, flight and head in one line */ s.p.blds[b].seed = 0x6A06; let p = &mut *s.p; p.claim("gauge house", q(-80., -274.), q(-58., -251.), true); room(p, b, 0, &[("table", 1.6, 8.0, 0.0), ("chair", 1.6, 7.0, 3.1), ("cabinet", 3.4, 9.5, 0.0), ("barrel", 0.8, 5.2, 0.0), ("stove", 14.4, 8.8, 1.57), ("bench", 14.4, 5.4, 1.57)]); room(p, b, 1, &[("desk", 1.0, 3.0, -1.57), ("chair", 2.0, 3.0, 1.5), ("bed", 1.4, 8.4, 0.0), ("floor_lamp", 0.7, 5.0, 0.0), ("bookshelf", 3.4, 9.6, 0.0)]); find(p, b, 1, LootKind::Chest, 5.4, 9.0, 0.0); find(p, b, 0, LootKind::Floor, 4.4, 5.8, 0.2) }
}
/// The places beside the way: Blue Yard, Floating Market, ferry.
fn wayside(p: &mut Plan, seed: u64) {
    // Blue Yard: the dyers' field. Lines of cloth, each paler than the last, and vats between them
    if YARD_ON { blue_yard(p, seed) }
    if MARKET_ON { market(p) } if FERRY_ON { ferry(p) }
}
/// Blue Yard, on the gentle bank below Bell Weir: the dyer's cabin, three vats sunk in ground that has turned blue, frames of cloth and lengths of it laid down to the water.
/// Somebody walked off with blue feet, and what he carried lies where the steps end.
fn blue_yard(p: &mut Plan, seed: u64) {
    let q = |x: f32, z: f32| vec2(x, z); let mut s = Site::new(p, "Blue Yard", -85., 150., 3.0, 24., false, seed); s.pad(-4., -1., 11.5, 11.5, 5.); let b = s.bld(-7.5, -7.5, 1, cabin(3, 2, 1, FRESH).tint(0x7F93B4)); s.p.blds[b].seed = 0xB1;
    let p = &mut *s.p; p.claim("blue yard", q(-104., 135.), q(-54., 164.), true);
    room(p, b, 0, &[("barrel", 0.8, 9.2, 0.0), ("barrel", 1.6, 9.2, 0.4), ("shelf_store", 4.0, 9.3, 0.0), ("table", 7.4, 7.6, 0.0), ("chair", 7.4, 8.6, 0.0), ("stove", 14.4, 8.8, 1.57), ("bed", 12.0, 8.4, 0.0), ("crate_wood", 0.9, 5.4, 0.2)]); find(p, b, 0, LootKind::Chest, 9.4, 9.0, 0.0);
    put(p, "water/dye_ground", q(-88.0, 155.2), Y::Ground, 0.3); for (m, x, z, yaw) in [("water/dye_vat_a", -89.6f32, 153.4f32, 0.4f32), ("water/dye_vat_b", -86.0, 154.6, 2.2), ("water/dye_vat_a", -88.8, 157.2, 4.0)] { put(p, m, q(x, z), Y::Ground, yaw) }
    for (i, (x, z, yaw)) in [(-75.0f32, 139.5f32, 1.25f32), (-71.5, 146.0, 1.45), (-76.0, 152.5, 1.3), (-68.0, 152.0, 1.6), (-72.5, 159.0, 1.4), (-62.5, 147.5, 1.75)].into_iter().enumerate() { put(p, "water/dye_frame", q(x, z), Y::Ground, yaw); if i % 2 == 0 { for k in 0..3 { put(p, "clutter/barrel", q(x - 0.6 + 0.65 * k as f32, z + 3.4 + 0.75 * (k % 2) as f32), Y::Ground, k as f32) } } }
    for (i, z) in [137.6f32, 139.6, 142.2].into_iter().enumerate() { for j in 0..9 - i % 2 { put(p, "water/dye_run", q(-69.0 + 0.98 * j as f32, z + 0.05 * j as f32), Y::Tilt, 1.57) } }
    // no grass on the dyed ground, under the cloth and where he walked
    let mut bare = |lo: Vec2, hi: Vec2, fade: f32, tint: [f32; 3]| p.looks.push(Look { lo, hi, fade, tint, grass: 0.0 }); bare(q(-91.8, 151.8), q(-84.2, 158.6), 1.6, [0.74, 0.86, 1.45]); bare(q(-69.6, 136.8), q(-60.6, 143.4), 0.8, [1.04, 1.0, 0.90]);
    let steps = [(-84.4, 157.4), (-80.0, 161.2), (-74.0, 163.6), (-67.0, 166.0), (-61.0, 170.4)]; for (c, _, _) in walk(&steps, 1.3) { bare(c - 0.5, c + 0.5, 0.9, [1.02, 1.0, 0.97]) }
    for (i, (c, u, _)) in walk(&steps, 2.6).into_iter().enumerate() { put(p, if i < 5 { "water/dye_prints_a" } else { "water/dye_prints_b" }, c, Y::Tilt, along(u) - 1.57) }
    p.loot.push(LootAt { p: q(-66.0, 144.6), kind: LootKind::Floor, yaw: 0.0, y: None }); p.loot.push(LootAt { p: q(-60.0, 171.4), kind: LootKind::Floor, yaw: 0.9, y: None });
}
fn market(p: &mut Plan) {
    let q = |x: f32, z: f32| vec2(x, z);
    // Floating Market: nine punts moored in the bay beside the path, close enough to step from one to the next
    p.pads.push(Pad { c: q(16.0, 219.0), half: q(8.0, 8.0), y: -0.62, blend: 3.0 }); p.claim("market", q(4., 206.), q(30., 232.), false);
    for (i, (x, z, yaw)) in [(20.0f32, 211.0f32, 0.9f32), (18.4, 215.4, 0.75), (14.8, 211.4, 0.95), (23.6, 220.6, 1.05), (20.4, 224.0, 0.85), (15.6, 219.4, 0.70), (12.2, 215.8, 0.90), (16.2, 226.8, 1.1), (11.0, 222.6, 0.8)].into_iter().enumerate() { put(p, if i % 3 == 2 { "water/punt_b" } else { "water/punt_a" }, q(x, z), Y::Abs(if i == 0 { -0.08 } else { 0.0 }), yaw) } for (x, z) in [(17.0f32, 213.4f32), (19.6, 219.8), (13.6, 224.4)] { put(p, "water/withy_a", q(x, z), Y::Abs(-0.6), 0.0) } p.loot.push(LootAt { p: q(17.45, 224.35), kind: LootKind::Floor, yaw: 0.0, y: Some(0.46) }); p.loot.push(LootAt { p: q(13.9, 213.65), kind: LootKind::Floor, yaw: 0.0, y: Some(0.46) });
}
fn ferry(p: &mut Plan) {
    let q = |x: f32, z: f32| vec2(x, z);
    // the Ferry: rope, raft, and the ferryman's shed on the west bank
    put(p, "water/ferry_rope", q(147.0, 446.0), Y::Abs(0.0), 0.0); put(p, "water/ferry", q(122.4, 446.0 + 1.92), Y::Abs(0.0), 0.0); slip(p, q(116.0, 443.0), q(-0.9, 0.44), 1.9); p.pads.push(Pad { c: q(182.0, 446.0), half: q(2.4, 2.4), y: -0.1, blend: 2.0 }); p.claim("ferry", q(98., 436.), q(120., 456.), true); p.claim("ferry", q(176., 438.), q(190., 454.), true);
    for (m, x, z, yaw) in [("clutter/bench", 107.6, 446.4, 1.57f32), ("clutter/crate_stack", 105.0, 440.4, 0.4), ("clutter/barrel", 106.6, 441.6, 0.0), ("clutter/crate_wood", 185.6, 442.0, 0.3), ("clutter/bench", 186.0, 447.4, -1.57)] { put(p, m, q(x, z), Y::Ground, yaw) } p.loot.push(LootAt { p: q(103.6, 443.4), kind: LootKind::Floor, yaw: 0.0, y: None }); p.loot.push(LootAt { p: q(121.0, 447.2), kind: LootKind::Floor, yaw: 0.0, y: Some(0.42) });
}

// ---------------------------------------------------------------- the delta
fn delta(p: &mut Plan, r: &mut Rng, seed: u64) {
    let q = |x: f32, z: f32| vec2(x, z);
    // Waiting Room: a ferry shelter whose chairs were all washed to one side
    p.pads.push(Pad { c: q(176.0, 590.0), half: q(5.0, 4.6), y: 0.35, blend: 3.5 }); put(p, "clutter/market_stall", q(177.6, 591.6), Y::Ground, 1.57); for i in 0..9 { let (a, b) = (i % 3, i / 3); p.props.push(Prop { mesh: "clutter/chair".into(), p: q(173.6 + 0.62 * a as f32 + 0.2 * b as f32, 587.4 + 0.5 * b as f32), y: Y::Up(0.42 * b as f32), yaw: r.range(0.0, 6.2), scale: 1.0, tint: WHITE, r: 0.0 }) } put(p, "clutter/bench", q(174.0, 592.8), Y::Ground, 0.3); p.loot.push(LootAt { p: q(176.4, 588.0), kind: LootKind::Floor, yaw: 0.0, y: None });
    // Lost Property: the flood's own collection, sorted, tagged and never collected; the sandbags at the door faced the wrong way
    if BAGS_ON { put(p, "clutter/sandbags", q(156.4, 646.4), Y::Ground, E) }
    { let mut s = Site::new(p, "Lost Property", 150., 650., 0.9, 40., false, seed); s.pad(-2.5, 0., 9., 8., 4.); let b = s.bld(-2.5, 0., 3, cabin(3, 2, 1, OLD)); s.p.blds[b].seed = 0x1057; let p = &mut *s.p; p.claim("lost property", q(118., 612.), q(196., 688.), false);
        room(p, b, 0, &[("desk", 7.4, 4.8, 0.0), ("chair", 7.4, 5.9, 0.0), ("shelf_store", 2.0, 9.3, 0.0), ("shelf_store", 4.8, 9.3, 0.0), ("shelf_store", 13.0, 9.3, 0.0), ("bookshelf", 0.5, 6.4, -1.57), ("crate_stack", 13.6, 6.4, 1.57), ("armchair", 1.4, 3.8, 3.9), ("floor_lamp", 9.0, 9.3, 0.0)]); find(p, b, 0, LootKind::Chest, 9.9, 8.8, 0.0); find(p, b, 0, LootKind::Floor, 5.6, 6.2, 0.0);
        for (m, x, z, yaw) in [("water/strand_tram", 160.5f32, 633.0f32, 2.45f32), ("water/strand_lantern", 176.0, 654.0, 0.5), ("water/strand_gondola", 160.0, 668.0, -0.6), ("water/strand_cabin", 178.0, 670.0, 0.9), ("water/strand_gondola", 182.4, 636.0, 2.2), ("water/strand_lantern", 136.0, 670.0, 2.6), ("water/strand_cabin", 131.0, 634.0, -1.9)] { put(p, m, q(x, z), Y::Ground, yaw) }
        for (m, x, z, yaw) in [("clutter/bed", 169.0f32, 646.0f32, 0.5f32), ("clutter/armchair", 171.6, 647.4, 2.4), ("clutter/floor_lamp", 167.4, 646.2, 0.0), ("clutter/bookshelf", 154.4, 661.8, 0.7), ("clutter/wheelbarrow", 159.4, 655.4, 2.0), ("clutter/picnic_table", 143.6, 662.6, 0.4), ("clutter/barrel", 157.2, 641.8, 0.0), ("clutter/crate_stack", 147.0, 638.0, 0.8), ("clutter/stove", 170.4, 662.8, 1.0), ("clutter/desk", 185.0, 652.0, -1.2), ("clutter/boat_small", 140.4, 646.0, 1.1), ("clutter/crate_wood", 165.4, 656.6, 0.3)] { put(p, m, q(x, z), Y::Tilt, yaw) }
        for (x, z) in [(163.0, 638.6), (174.0, 651.4), (157.8, 665.4), (179.6, 667.0), (134.4, 636.6), (138.4, 667.4)] { p.loot.push(LootAt { p: q(x, z), kind: LootKind::Floor, yaw: 0.0, y: None }) } }
    // stilt trees on the strands, the Root Vault among them
    put(p, "water/root_vault", q(118.0, 706.0), Y::Up(0.0), 0.5); p.claim("root vault", q(106., 694.), q(130., 718.), false); p.loot.push(LootAt { p: q(117.6, 706.2), kind: LootKind::Chest, yaw: 1.0, y: None });
    for (x, z) in [(131.0, 598.0), (126.0, 612.0), (139.0, 604.0), (128.0, 588.0), (178.0, 612.0), (189.0, 622.0), (122.0, 652.0), (124.0, 668.0), (131.0, 690.0), (104.0, 700.0), (108.0, 716.0), (130.0, 716.0), (120.0, 726.0), (148.0, 700.0), (156.0, 716.0), (150.0, 734.0), (164.0, 742.0), (190.0, 700.0), (194.0, 726.0), (168.0, 772.0), (196.0, 762.0), (172.0, 792.0)] { p.props.push(Prop { mesh: "water/stilt_tree".into(), p: q(x, z), y: Y::Up(0.1), yaw: r.range(0.0, 6.2), scale: r.range(0.85, 1.3), tint: WHITE, r: 0.0 }) }
    for (m, x, z, yaw) in [("water/punt_b", 173.6f32, 700.0f32, 1.2f32), ("nature/log_a", 172.0, 716.0, 0.4), ("water/hurdle", 173.0, 734.0, 1.2), ("nature/log_a", 178.0, 748.0, 1.1), ("water/punt_a", 184.8, 768.0, 1.5), ("clutter/crate_stack", 181.6, 779.0, 0.3)] { put(p, m, q(x, z), Y::Ground, yaw) } for (x, z) in [(176.0, 703.0), (187.6, 772.0)] { p.loot.push(LootAt { p: q(x, z), kind: LootKind::Floor, yaw: 0.0, y: None }) }
    // the Last Stake
    p.pads.push(Pad { c: q(186.0, 807.0), half: q(3.4, 3.4), y: 0.12, blend: 2.6 }); put(p, "water/last_stake", q(186.0, 807.6), Y::Up(0.0), 0.0); put(p, "clutter/bench", q(183.4, 806.6), Y::Ground, 1.57); p.loot.push(LootAt { p: q(188.2, 806.4), kind: LootKind::Floor, yaw: 0.0, y: None }); p.claim("last stake", q(176., 796.), q(196., 816.), false);
}

/// One drowned road from the dam to the sea, and those of its places that are switched on.
pub fn region_new(p: &mut Plan, seed: u64) {
    let mut r = Rng::new(0x10D0AC); gorge(p);
    for (l, ch) in [(LOWER, 1.0f32), (MARSH, -1.0), (HALL, -1.0), (REACH, -1.0), (DELTA, -1.0)] { way(p, l, ch) }
    shelf(p, LOWER, 1.0); shelf(p, &REACH[5..], -1.0);
    for (l, ch, first) in [(LOWER, 1.0f32, 5.0f32), (MARSH, -1.0, 7.0), (REACH, -1.0, 9.0), (DELTA, -1.0, 12.0)] { furnish(p, &mut r, l, ch, first) }
    if !HALL_ON { furnish(p, &mut r, HALL, -1.0, 7.0) }
    weir(p, &mut r, BELL, vec2(-0.75, -0.66)); weir(p, &mut r, LONG, vec2(-0.55, -0.83));
    let none = |_: Vec2| false; let barge = |q: Vec2| (q.y - BARGE.0.y).abs() < 9.0; ledges(p, &mut r, &WEST[1..], 1.0, (8.4, 12.6), &barge);
    ledges(p, &mut r, &[(-88.5, -262.), (-91.5, -232.), (-93.5, -200.), (-91., -172.), (-88., -150.), (-85.5, -138.)], -1.0, (2.2, 6.6), &barge); ledges(p, &mut r, &[(-88., -128.), (-87.6, -118.), (-88.5, -100.), (-87.5, -72.), (-94., -44.), (-98.5, -32.)], -1.0, (6.6, 0.0), &none); ledges(p, &mut r, &[(-94., -4.), (-89., 10.), (-83., 30.)], -1.0, (6.0, 0.0), &none);
    // where the wall steps back behind the ledges a gap of 1 to 2 m stayed open that nobody found out of: rock grown in up to the height of the lower course
    for (q, y, yaw) in GORGE_FILL { p.props.push(Prop { mesh: "nature/cliff_low_a".into(), p: vec2(q.0, q.1), y: Y::Abs(y), yaw, scale: 1.0, tint: [126, 122, 128], r: 0.0 }) }
    reeds(p, &mut r, WEST, -1.0, 9.0, 2.7); reeds(p, &mut r, EAST, 1.0, 9.0, 2.7); reeds(p, &mut r, LOWER, 1.0, 11.0, 2.8); reeds(p, &mut r, MARSH, -1.0, 8.0, 2.9); reeds(p, &mut r, REACH, -1.0, 11.0, 2.9); reeds(p, &mut r, &DELTA[..5], -1.0, 12.0, 3.0);
    roadside(p); if BARGE_ON { gauge(p, seed) } wayside(p, seed); if HALL_ON { pump_hall(p) }
    if VILLAGE_ON { beds(p, &mut r); village(p, seed) } else { super::coast::stiltmere(p, seed) }
    if DELTA_ON { delta(p, &mut r, seed) } if BAGS_ON { flood_line(p) } clear_hulls(p);
}
/// The places as they stood before; `places::NEW_ON` decides which of the two the game builds.
pub fn region(p: &mut Plan, seed: u64) { super::coast::stiltmere(p, seed) }
// MOVERS (each complete standing still; none may crush: a mover that meets a body stops, or carries it)
// water/wheel        turns about its own X axis at (53, 0, 288|299|310|321|332): one turn in 24 s, always; people are pushed off, never hurt; the sixth handle in the sealed room stops or starts all five.
// water/ferry        slides along X from (122.4, 0, 447.9) to (178.0, 0, 447.9) and back, 28 s each way; states: west, crossing, east; trigger: use the bell on board or either bank bench; carries whoever stands on its deck.
// water/basket_hoist the basket sinks 1.2 m and rises again in 3 s when the crank is used, and is empty the second time.
// water/cowl         turns about Y by up to 0.5 rad with the wind, 20 s; the sixth never turns.
// VEHICLE boat 122 452 1.57 beside the ferry: the way down to the delta. VEHICLE boat 188 800 0.0 end of the road: the way out to sea. VEHICLE car 64 404 0.3 above the span bridge: the way inland.
/// Harvest, surface and solidity of this region's own meshes (`water/...`, name without the prefix). None = breakable wood of middling strength.
pub fn info(name: &str) -> Option<Info> {
    let wood = |hp: f32, yield_: u16| Some(Info { harvest: Some(Harvest { res: Resource::Wood, hp, yield_ }), surface: Surface::Wood, solid: true });
    match name { "withy_a" | "withy_b" => wood(40.0, 6), "hurdle" | "dye_frame" | "net_frame" | "stook" => wood(110.0, 16), "basket_hoist" | "weir_post" => wood(200.0, 30), "kerb_a" | "dye_vat_a" | "dye_vat_b" | "hall_bay" | "hall_end" | "hall_room" => Some(Info { harvest: None, surface: Surface::Rock, solid: true }),
        "punt_a" | "punt_b" | "punt_caulked" => wood(180.0, 26), "stilt_tree" => wood(260.0, 34), "wheel" | "cowl" => Some(Info { harvest: None, surface: Surface::Metal, solid: true }), "strand_tram" | "strand_cabin" => Some(Info { harvest: Some(Harvest { res: Resource::Metal, hp: 320.0, yield_: 40 }), surface: Surface::Metal, solid: true }),
        "dye_ground" | "dye_run" | "dye_prints_a" | "dye_prints_b" => Some(Info { harvest: None, surface: Surface::Dirt, solid: false }), "ferry" | "ferry_rope" | "root_vault" | "last_stake" => Some(Info { harvest: None, surface: Surface::Wood, solid: true }), n if n.starts_with("barge_") => Some(Info { harvest: None, surface: Surface::Wood, solid: true }), _ => None }
}
